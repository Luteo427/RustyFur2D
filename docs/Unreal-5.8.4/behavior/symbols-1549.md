# Записи 1548001–1549000

[По модулям](README.md) · [Предыдущий том](symbols-1548.md) · [Следующий том](symbols-1550.md)

<a id="sym-1548001"></a>

## FVoxelizeVolumePS::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 338 · prototype

```
FVoxelizeVolumePS::DECLARE_INLINE_TYPE_LAYOUT(FVoxelizeVolumePS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1548002"></a>

## FVoxelizeVolumePS::FVoxelizeVolumePS

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 340 · prototype

```
FVoxelizeVolumePS::FVoxelizeVolumePS()
```

Явное объявление · строки 340–340

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548003"></a>

## FVoxelizeVolumePS::FVoxelizeVolumePS

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 341 · function

```
FVoxelizeVolumePS::FVoxelizeVolumePS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 341–343

```
342 Инициализирует — : FMeshMaterialShader(Initializer)
343 Пустое тело функции.
```

<a id="sym-1548004"></a>

## FVoxelizeVolumePS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 345 · function

```
bool FVoxelizeVolumePS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 345–349

```
347 Возвращает DoesPlatformSupportVolumetricFogVoxelization(Parameters.Platform) && Parameters.MaterialParameters.MaterialDomain == MD_Volume
```

<a id="sym-1548005"></a>

## TVoxelizeVolumePS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 355 · prototype

```
TVoxelizeVolumePS::DECLARE_SHADER_TYPE(TVoxelizeVolumePS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548006"></a>

## TVoxelizeVolumePS::TVoxelizeVolumePS

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 360 · prototype

```
TVoxelizeVolumePS::TVoxelizeVolumePS()
```

Явное объявление · строки 360–360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548007"></a>

## TVoxelizeVolumePS::TVoxelizeVolumePS

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 361 · function

```
TVoxelizeVolumePS::TVoxelizeVolumePS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 361–363

```
361 Инициализирует — : Super(Initializer)
363 Пустое тело функции.
```

<a id="sym-1548008"></a>

## TVoxelizeVolumePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 367 · function

```
void TVoxelizeVolumePS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 367–380

```
369 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
371 Если (Mode == VMode_Primitive_Sphere)
373   Вызывает OutEnvironment.SetDefine(TEXT("VOXELIZE_SHAPE_MODE"), TEXT("PRIMITIVE_SPHERE_MODE"))
375 Иначе
375   Если (Mode == VMode_Object_Box)
377     Вызывает OutEnvironment.SetDefine(TEXT("VOXELIZE_SHAPE_MODE"), TEXT("OBJECT_BOX_MODE"))
379 Вызывает OutEnvironment.SetDefine(TEXT("CLOUD_LAYER_PIXEL_SHADER"), TEXT("1"))
```

<a id="sym-1548009"></a>

## FVoxelizeVolumeMeshProcessor::FVoxelizeVolumeMeshProcessor

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 389 · prototype

```
FVoxelizeVolumeMeshProcessor::FVoxelizeVolumeMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FViewInfo * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548015)

<a id="sym-1548010"></a>

## FVoxelizeVolumeMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 391 · prototype

```
void FVoxelizeVolumeMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,int32 NumVoxelizationPasses,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548016)

<a id="sym-1548011"></a>

## FVoxelizeVolumeMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 393 · function

```
void FVoxelizeVolumeMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

AST · строки 393–396

```
395 Вызывает checkf(false, TEXT("Default AddMeshBatch can't be used as rendering requires extra parameters per pass."))
```

<a id="sym-1548012"></a>

## FVoxelizeVolumeMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 398 · prototype

```
void FVoxelizeVolumeMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548020)

<a id="sym-1548013"></a>

## FVoxelizeVolumeMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 401 · prototype

```
bool FVoxelizeVolumeMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,int32 NumVoxelizationPasses)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548018)

<a id="sym-1548014"></a>

## FVoxelizeVolumeMeshProcessor::Process

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 409 · prototype

```
bool FVoxelizeVolumeMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,int32 NumVoxelizationPasses,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548019)

<a id="sym-1548015"></a>

## FVoxelizeVolumeMeshProcessor::FVoxelizeVolumeMeshProcessor

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 424 · function

```
FVoxelizeVolumeMeshProcessor::FVoxelizeVolumeMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FViewInfo * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 424–431

```
425 Инициализирует — : FMeshPassProcessor(VoxelizeVolumePassName, Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext)
427 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendState< CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI())
430 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
```

<a id="sym-1548016"></a>

## FVoxelizeVolumeMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 433 · function

```
void FVoxelizeVolumeMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,int32 NumVoxelizationPasses,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy)
```

AST · строки 433–449

```
435 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
436 Цикл с условием — while (MaterialRenderProxy)
438   Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
439   Если (Material)
441     Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material, NumVoxelizationPasses))
443       Выходит из ближайшего цикла или switch — break;
447   Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1548017"></a>

## GetVoxelizeVolumePassShaders

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 451 · function

```
bool GetVoxelizeVolumePassShaders(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,ERHIFeatureLevel::Type FeatureLevel,bool bUsePrimitiveSphere,TShaderRef<FVoxelizeVolumeVS> & VertexShader,TShaderRef<FVoxelizeVolumeGS> & GeometryShader,TShaderRef<FVoxelizeVolumePS> & PixelShader)
```

AST · строки 451–494

```
460 Объявляет — FMaterialShaderTypes ShaderTypes;
461 Если (bUsePrimitiveSphere)
463   Вызывает ShaderTypes.AddShaderType<TVoxelizeVolumeVS<VMode_Primitive_Sphere>>()
464   Если (RHISupportsGeometryShaders(GShaderPlatformForFeatureLevel[FeatureLevel]))
466     Вызывает ShaderTypes.AddShaderType<TVoxelizeVolumeGS<VMode_Primitive_Sphere>>()
468   Вызывает ShaderTypes.AddShaderType<TVoxelizeVolumePS<VMode_Primitive_Sphere>>()
470 Иначе
472   Вызывает ShaderTypes.AddShaderType<TVoxelizeVolumeVS<VMode_Object_Box>>()
473   Если (RHISupportsGeometryShaders(GShaderPlatformForFeatureLevel[FeatureLevel]))
475     Вызывает ShaderTypes.AddShaderType<TVoxelizeVolumeGS<VMode_Object_Box>>()
477   Вызывает ShaderTypes.AddShaderType<TVoxelizeVolumePS<VMode_Object_Box>>()
480 Объявляет — FMaterialShaders Shaders;
481 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
483   Возвращает false
486 Вызывает Shaders.TryGetVertexShader(VertexShader)
487 Если (RHISupportsGeometryShaders(GShaderPlatformForFeatureLevel[FeatureLevel]))
489   Вызывает Shaders.TryGetGeometryShader(GeometryShader)
491 Вызывает Shaders.TryGetPixelShader(PixelShader)
493 Возвращает true
```

<a id="sym-1548018"></a>

## FVoxelizeVolumeMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 496 · function

```
bool FVoxelizeVolumeMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,int32 NumVoxelizationPasses)
```

AST · строки 496–510

```
505 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
506 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
507 Объявляет — const ERasterizerCullMode MeshCullMode = CM_None;
509 Возвращает Process(MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, Material, NumVoxelizationPasses, MeshFillMode, MeshCullMode)
```

<a id="sym-1548019"></a>

## FVoxelizeVolumeMeshProcessor::Process

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 512 · function

```
bool FVoxelizeVolumeMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,int32 NumVoxelizationPasses,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 512–567

```
522 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
523 Объявляет — const bool bUsePrimitiveSphere = VertexFactory != GQuadMeshVertexFactory;
525 Объявляет — TMeshProcessorShaders< FVoxelizeVolumeVS, FVoxelizeVolumePS, FVoxelizeVolumeGS> PassShaders;
529 Если (!GetVoxelizeVolumePassShaders( MaterialResource, VertexFactory->GetType(), FeatureLevel, bUsePrimitiveSphere, PassShaders.VertexShader, PassShaders.GeometryShader, PassShaders.PixelShader))
538   Возвращает false
541 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(PassShaders.VertexShader, PassShaders.PixelShader);
543 Цикл — for (int32 VoxelizationPassIndex = 0; VoxelizationPassIndex < NumVoxelizationPasses; VoxelizationPassIndex++)
545   Если (GVolumetricFogVoxelizationShowOnlyPassIndex < 0 || GVolumetricFogVoxelizationShowOnlyPassIndex == VoxelizationPassIndex)
547     Объявляет — FVoxelizeVolumeShaderElementData ShaderElementData(VoxelizationPassIndex);
548     Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, -1, true)
550     Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, PassDrawRenderState, PassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
566 Возвращает true
```

<a id="sym-1548020"></a>

## FVoxelizeVolumeMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 569 · function

```
void FVoxelizeVolumeMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 569–632

```
576 Если (Material.GetMaterialDomain() != MD_Volume)
578   Завершает вызов без значения
581 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(PreCacheParams);
582 Объявляет — ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
583 Объявляет — ERasterizerCullMode MeshCullMode = CM_None;
585 Объявляет — FRDGTextureDesc VolumeDesc = GetVolumetricFogRDGTextureDesc(FIntVector(0));
587 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
588 Записывает в RenderTargetsInfo.NumSamples значение 1
589 Вызывает AddRenderTargetInfo(VolumeDesc.Format, VolumeDesc.Flags, RenderTargetsInfo)
591 Объявляет — static const auto CVarVolumetrixFogEmissive = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VolumetricFog.Emissive"));
592 Объявляет — const bool bUseEmissive = (!CVarVolumetrixFogEmissive) || (CVarVolumetrixFogEmissive->GetInt() > 0);
593 Если (bUseEmissive)
595   Вызывает AddRenderTargetInfo(VolumeDesc.Format, VolumeDesc.Flags, RenderTargetsInfo)
598 Объявляет — const auto AddPSOInitializer = [&](bool bUsePrimitiveSphere) { TMeshProcessorShaders< FVoxelizeVolumeVS, FVoxelizeVolumePS, FVoxelizeVolumeGS> PassShaders; if (!GetVoxelizeVolumePassShaders( Material, VertexFactoryData.VertexFactoryType, FeatureLevel, bUsePrimitiveSphere, PassShaders.VertexShader, PassShaders.GeometryShader, PassShaders.PixelShader)) { return; } AddGraphicsPipelineStateInitializer( VertexFactoryData, Material, PassDrawRenderState, RenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers); };
630 Вызывает AddPSOInitializer(true /*bUsePrimitiveSphere*/)
631 Вызывает AddPSOInitializer(false /*bUsePrimitiveSphere*/)
```

<a id="sym-1548021"></a>

## FVoxelizeVolumeMeshProcessor::CollectPSOInitializers::__anonad4633cb0102

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 599 · function

```
FVoxelizeVolumeMeshProcessor::CollectPSOInitializers::__anonad4633cb0102(bool bUsePrimitiveSphere)
```

Лямбда AST · строки 599–628

```
598 Захват лямбды — [&]
600 Объявляет — TMeshProcessorShaders< FVoxelizeVolumeVS, FVoxelizeVolumePS, FVoxelizeVolumeGS> PassShaders;
604 Если (!GetVoxelizeVolumePassShaders( Material, VertexFactoryData.VertexFactoryType, FeatureLevel, bUsePrimitiveSphere, PassShaders.VertexShader, PassShaders.GeometryShader, PassShaders.PixelShader))
613   Завершает вызов без значения
616 Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, Material, PassDrawRenderState, RenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
```

<a id="sym-1548022"></a>

## CreatePSOCollectorVoxelizeVolume

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 634 · function

```
IPSOCollector * CreatePSOCollectorVoxelizeVolume(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 634–637

```
636 Возвращает new FVoxelizeVolumeMeshProcessor(nullptr, FeatureLevel, nullptr, nullptr)
```

<a id="sym-1548023"></a>

## VoxelizeVolumePrimitive

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 640 · function

```
void VoxelizeVolumePrimitive(FVoxelizeVolumeMeshProcessor & PassMeshProcessor,const FViewInfo & View,FIntVector VolumetricFogViewGridSize,FVector GridZParams,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMeshBatch & OriginalMesh)
```

AST · строки 640–687

```
647 Объявляет — const FMaterialRenderProxy* MaterialProxy = OriginalMesh.MaterialRenderProxy;
648 Объявляет — const FMaterial& Material = OriginalMesh.MaterialRenderProxy->GetMaterialWithFallback(View.GetFeatureLevel(), MaterialProxy);
650 Если (Material.GetMaterialDomain() == MD_Volume)
652   Объявляет — FMeshBatch LocalQuadMesh;
656   Объявляет — const bool bOverrideWithQuadMesh = !OriginalMesh.VertexFactory->RendersPrimitivesAsCameraFacingSprites();
658   Если (bOverrideWithQuadMesh)
660     Записывает в LocalQuadMesh.VertexFactory значение GQuadMeshVertexFactory
661     Записывает в LocalQuadMesh.MaterialRenderProxy значение MaterialProxy
662     Записывает в LocalQuadMesh.Elements[0].IndexBuffer значение &GQuadMeshIndexBuffer
663     Записывает в LocalQuadMesh.Elements[0].PrimitiveUniformBuffer значение OriginalMesh.Elements[0].PrimitiveUniformBuffer
664     Записывает в LocalQuadMesh.Elements[0].FirstIndex значение 0
665     Записывает в LocalQuadMesh.Elements[0].NumPrimitives значение 2
666     Записывает в LocalQuadMesh.Elements[0].MinVertexIndex значение 0
667     Записывает в LocalQuadMesh.Elements[0].MaxVertexIndex значение 3
670   Объявляет — const FMeshBatch& Mesh = bOverrideWithQuadMesh ? LocalQuadMesh : OriginalMesh;
672   Объявляет — FBoxSphereBounds Bounds = PrimitiveSceneProxy->GetBounds();
674   Объявляет — float BoundsCenterDepth = View.ViewMatrices.GetWorldToView().TransformPosition(Bounds.Origin).Z;
675   Объявляет — int32 NearSlice = ComputeZSliceFromDepth(BoundsCenterDepth - Bounds.SphereRadius, GridZParams);
676   Объявляет — int32 FarSlice = ComputeZSliceFromDepth(BoundsCenterDepth + Bounds.SphereRadius, GridZParams);
678   Записывает в NearSlice значение FMath::Clamp(NearSlice, 0, VolumetricFogViewGridSize.Z - 1)
679   Записывает в FarSlice значение FMath::Clamp(FarSlice, 0, VolumetricFogViewGridSize.Z - 1)
681   Объявляет — const int32 NumSlices = FarSlice - NearSlice + 1;
682   Объявляет — const int32 NumVoxelizationPasses = FMath::DivideAndRoundUp(NumSlices, GetVoxelizationSlicesPerPass(View.GetShaderPlatform()));
684   Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
685   Вызывает PassMeshProcessor.AddMeshBatch(Mesh, DefaultBatchElementMask, NumVoxelizationPasses, PrimitiveSceneProxy)
```

<a id="sym-1548024"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 690 · function

```
FVoxelizeVolumePassParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FViewShaderParameters,View)
```

Границы Ctags · строки 690–798

```
706 Если (View.VolumetricMeshBatches.Num() > 0 && DoesPlatformSupportVolumetricFogVoxelization(View.GetShaderPlatform()))
708   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "VolumetricFog::VoxelizePrimitives")
710   Объявляет — const FVector2D Jitter( IntegrationData.FrameJitterOffsetValues[0].X / VolumetricFogViewGridSize.X, IntegrationData.FrameJitterOffsetValues[0].Y / VolumetricFogViewGridSize.Y);
714   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FVoxelizeVolumePassParameters>();
715   Записывает в PassParameters->Pass значение CreateVoxelizeVolumePassUniformBuffer(GraphBuilder, View, IntegrationData, Jitter, Scene->GetVolumetricCloudSceneInfo())
716   Записывает в PassParameters->InstanceCulling значение FInstanceCullingContext::CreateDummyInstanceCullingUniformBuffer(GraphBuilder)
717   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(IntegrationData.VBufferA, ERenderTargetLoadAction::ELoad)
718   Если (bVoxelizeEmissive)
720     Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(IntegrationData.VBufferB, ERenderTargetLoadAction::ELoad)
724   Объявляет — FViewUniformShaderParameters ViewVoxelizeParameters = *View.CachedViewUniformShaderParameters;
727   Вызывает View.SetupViewRectUniformBufferParameters( ViewVoxelizeParameters, FIntPoint(VolumetricFogViewGridSize.X, VolumetricFogViewGridSize.Y), FIntRect(0, 0, VolumetricFogViewGridSize.X, VolumetricFogViewGridSize.Y), View.ViewMatrices, View.PrevViewInfo.ViewMatrices )
735   Записывает в PassParameters->View.View значение TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(ViewVoxelizeParameters, UniformBuffer_SingleFrame)
735   Операция — ;
736   Записывает в PassParameters->View.InstancedView значение View.GetInstancedViewUniformBuffer()
738   Записывает в PassParameters->Scene значение GetSceneUniforms().GetBuffer(GraphBuilder)
740   Если (!GQuadMeshVertexFactory || GQuadMeshVertexFactory->HasIncompatibleFeatureLevel(View.GetFeatureLevel()))
742     Если (GQuadMeshVertexFactory)
744       Вызывает GQuadMeshVertexFactory->ReleaseResource()
745       Операция — delete GQuadMeshVertexFactory
747     Записывает в GQuadMeshVertexFactory значение new FQuadMeshVertexFactory(View.GetFeatureLevel())
748     Вызывает GQuadMeshVertexBuffer.UpdateRHI(GraphBuilder.RHICmdList)
749     Вызывает GQuadMeshVertexFactory->InitResource(GraphBuilder.RHICmdList)
753   Объявляет — const FIntRect ViewRect(0, 0, VolumetricFogViewGridSize.X, VolumetricFogViewGridSize.Y);
755   Вызывает AddDrawDynamicMeshPass(GraphBuilder, RDG_EVENT_NAME("VoxelizeVolumePrimitives"), PassParameters, View, ViewRect, [&View, VolumetricFogDistance, VolumetricFogViewGridSize, GridZParams](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FVoxelizeVolumeMeshProcessor PassMeshProcessor( View.Family->Scene->GetRenderScene(), View.GetFeatureLevel(), &View, DynamicMeshPassContext); const bool bShouldRenderHeterogeneousVolumes = ShouldRenderHeterogeneousVolumesForView(View); for (int32 MeshBatchIndex = 0; MeshBatchIndex < View.VolumetricMeshBatches.Num(); ++MeshBatchIndex) { // Skip volumes flagged as rendered with HeterogenousVolumes const FMeshBatch* Mesh = View.VolumetricMeshBatches[MeshBatchIndex].Mesh; const FPrimitiveSceneProxy* PrimitiveSceneProxy = View.VolumetricMeshBatches[MeshBatchIndex].Proxy; if (ShouldRenderMeshBatchWithHeterogeneousVolumes(Mesh, PrimitiveSceneProxy, View.GetFeatureLevel())) { continue; } const FPrimitiveSceneInfo* PrimitiveSceneInfo = PrimitiveSceneProxy->GetPrimitiveSceneInfo(); const FBoxSphereBounds Bounds = PrimitiveSceneProxy->GetBounds(); if ((View.ViewMatrices.GetViewOrigin() - Bounds.Origin).SizeSquared() < (VolumetricFogDistance + Bounds.SphereRadius) * (VolumetricFogDistance + Bounds.SphereRadius)) { VoxelizeVolumePrimitive(PassMeshProcessor, View, VolumetricFogViewGridSize, GridZParams, PrimitiveSceneProxy, *Mesh); } } }, // Force off instanced stereo. // With instanced stereo on, primitives were being drawn to the left eye twice, thickening the fog more in the // left eye. It seemed better to force off instanced stereo anyway because of cache coherency in the 3d grids, // which are per-eye (far away in cache). The engine is already instancing across slices, which should be nearby // in cache). // // It may be a tradeoff where small primitives do better with instancing (their texture lookups stay cached) // and large ones covering lots of the voxel grid do worse (grid writes use up too much cache?), and could be // decided based on bounds? GPUs presumably may have separate caches for read-only data in a way that changes // this tradeoff as well. true /*bForceInstanceStereoOff*/)
```

<a id="sym-1548025"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anonad4633cb0202

Source/Runtime/Renderer/Private/VolumetricFogVoxelization.cpp, строка 757 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anonad4633cb0202(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 757–784

```
756 Захват лямбды — [&View, VolumetricFogDistance, VolumetricFogViewGridSize, GridZParams]
758 Объявляет — FVoxelizeVolumeMeshProcessor PassMeshProcessor( View.Family->Scene->GetRenderScene(), View.GetFeatureLevel(), &View, DynamicMeshPassContext);
764 Объявляет — const bool bShouldRenderHeterogeneousVolumes = ShouldRenderHeterogeneousVolumesForView(View);
766 Цикл — for (int32 MeshBatchIndex = 0; MeshBatchIndex < View.VolumetricMeshBatches.Num(); ++MeshBatchIndex)
769   Объявляет — const FMeshBatch* Mesh = View.VolumetricMeshBatches[MeshBatchIndex].Mesh;
770   Объявляет — const FPrimitiveSceneProxy* PrimitiveSceneProxy = View.VolumetricMeshBatches[MeshBatchIndex].Proxy;
771   Если (ShouldRenderMeshBatchWithHeterogeneousVolumes(Mesh, PrimitiveSceneProxy, View.GetFeatureLevel()))
773     Переходит к следующей итерации — continue;
776   Объявляет — const FPrimitiveSceneInfo* PrimitiveSceneInfo = PrimitiveSceneProxy->GetPrimitiveSceneInfo();
777   Объявляет — const FBoxSphereBounds Bounds = PrimitiveSceneProxy->GetBounds();
779   Если ((View.ViewMatrices.GetViewOrigin() - Bounds.Origin).SizeSquared() < (VolumetricFogDistance + Bounds.SphereRadius) * (VolumetricFogDistance + Bounds.SphereRadius))
781     Вызывает VoxelizeVolumePrimitive(PassMeshProcessor, View, VolumetricFogViewGridSize, GridZParams, PrimitiveSceneProxy, *Mesh)
```

<a id="sym-1548026"></a>

## GetUvNoiseSampleAcceptanceWeight

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 77 · function

```
float GetUvNoiseSampleAcceptanceWeight()
```

AST · строки 77–80

```
79 Возвращает FMath::Max(0.0f, CVarVolumetricRenderTargetUvNoiseSampleAcceptanceWeight.GetValueOnRenderThread())
```

<a id="sym-1548027"></a>

## GetMinimumDistanceKmToDisableDisoclusion

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 82 · function

```
float GetMinimumDistanceKmToDisableDisoclusion()
```

AST · строки 82–85

```
84 Возвращает FMath::Max(0.0f, CVarVolumetricRenderTargetMinimumDistanceKmToDisableDisoclusion.GetValueOnRenderThread())
84 Операция — ;
```

<a id="sym-1548028"></a>

## ShouldPipelineCompileVolumetricRenderTargetShaders

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 87 · function

```
bool ShouldPipelineCompileVolumetricRenderTargetShaders(EShaderPlatform ShaderPlatform)
```

AST · строки 87–90

```
89 Возвращает GetMaxSupportedFeatureLevel(ShaderPlatform) >= ERHIFeatureLevel::SM5
```

<a id="sym-1548029"></a>

## ShouldViewRenderVolumetricCloudRenderTarget

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 92 · function

```
bool ShouldViewRenderVolumetricCloudRenderTarget(const FViewInfo & ViewInfo)
```

AST · строки 92–96

```
94 Возвращает CVarVolumetricRenderTarget.GetValueOnRenderThread() && ShouldPipelineCompileVolumetricRenderTargetShaders(ViewInfo.GetShaderPlatform()) && (ViewInfo.ViewState != nullptr) && !ViewInfo.bIsReflectionCapture && ViewInfo.IsPerspectiveProjection()
```

<a id="sym-1548030"></a>

## IsVolumetricRenderTargetEnabled

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 98 · function

```
bool IsVolumetricRenderTargetEnabled()
```

AST · строки 98–101

```
100 Возвращает CVarVolumetricRenderTarget.GetValueOnRenderThread() > 0
```

<a id="sym-1548031"></a>

## IsVolumetricRenderTargetAsyncCompute

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 103 · function

```
bool IsVolumetricRenderTargetAsyncCompute()
```

AST · строки 103–110

```
106 Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VolumetricCloud.DisableCompute"));
107 Объявляет — const bool bCloudComputePathDisabled = CVar && CVar->GetInt() > 1;
109 Возвращает GSupportsEfficientAsyncCompute && CVarVolumetricRenderTargetPreferAsyncCompute.GetValueOnRenderThread() > 0 && !bCloudComputePathDisabled
```

<a id="sym-1548032"></a>

## ShouldViewComposeVolumetricRenderTarget

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 112 · function

```
bool ShouldViewComposeVolumetricRenderTarget(const FViewInfo & ViewInfo,bool bComposeCameraIntersectingWater=false)
```

AST · строки 112–119

```
117 Объявляет — const bool bComposeCameraIntersectingWaterRelevant = (ViewInfo.WaterIntersection == EViewWaterIntersection::PossiblyIntersectingWater) && !ViewInfo.IsUnderwater();
118 Возвращает ShouldViewRenderVolumetricCloudRenderTarget(ViewInfo) && (!bComposeCameraIntersectingWater || bComposeCameraIntersectingWaterRelevant)
```

<a id="sym-1548033"></a>

## GetMainDownsampleFactor

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 121 · function

```
uint32 GetMainDownsampleFactor(int32 Mode)
```

AST · строки 121–135

```
123 Выбор ветви — switch (Mode)
125   Ветка 0
126     Возвращает 2
127   Ветка 1
128   Ветка 2
129     Возвращает 1
130   Ветка 3
131     Возвращает 1
133 Вызывает check(false)
134 Возвращает 2
```

<a id="sym-1548034"></a>

## GetTraceDownsampleFactor

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 137 · function

```
uint32 GetTraceDownsampleFactor(int32 Mode)
```

AST · строки 137–152

```
139 Выбор ветви — switch (Mode)
141   Ветка 0
142     Возвращает 2
143   Ветка 1
144     Возвращает 2
145   Ветка 2
146     Возвращает 4
147   Ветка 3
148     Возвращает 1
150 Вызывает check(false)
151 Возвращает 2
```

<a id="sym-1548035"></a>

## GetTextureSafeUvCoordBound

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 154 · function

```
void GetTextureSafeUvCoordBound(const FIntPoint & TextureViewRect,FRDGTextureRef Texture,FUintVector4 & TextureValidCoordRect,FVector4f & TextureValidUvRect,FVector2f & UVScale)
```

AST · строки 154–168

```
156 Объявляет — FIntVector TexSize = Texture->Desc.GetSize();
157 Записывает в UVScale.X значение (float)TextureViewRect.X / (float)TexSize.X
158 Записывает в UVScale.Y значение (float)TextureViewRect.Y / (float)TexSize.Y
160 Записывает в TextureValidCoordRect.X значение 0
161 Записывает в TextureValidCoordRect.Y значение 0
162 Записывает в TextureValidCoordRect.Z значение TextureViewRect.X - 1
163 Записывает в TextureValidCoordRect.W значение TextureViewRect.Y - 1
164 Записывает в TextureValidUvRect.X значение 0.51f / float(TexSize.X)
165 Записывает в TextureValidUvRect.Y значение 0.51f / float(TexSize.Y)
166 Записывает в TextureValidUvRect.Z значение (float(TextureViewRect.X) - 0.51f) / float(TexSize.X)
167 Записывает в TextureValidUvRect.W значение (float(TextureViewRect.Y) - 0.51f) / float(TexSize.Y)
```

<a id="sym-1548036"></a>

## AnyViewRequiresProcessing

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 170 · function

```
bool AnyViewRequiresProcessing(TArrayView<FViewInfo> Views,bool bComposeCameraIntersectingWater=false)
```

AST · строки 170–179

```
172 Объявляет — bool bAnyViewRequiresProcessing = false;
173 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
175   Объявляет — FViewInfo& ViewInfo = Views[ViewIndex];
176   Обновляет bAnyViewRequiresProcessing операцией |= с ShouldViewComposeVolumetricRenderTarget(ViewInfo, bComposeCameraIntersectingWater)
178 Возвращает bAnyViewRequiresProcessing
```

<a id="sym-1548037"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 181 · prototype

```
DECLARE_GPU_STAT(VolCloudReconstruction)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1548038"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 182 · prototype

```
DECLARE_GPU_STAT(VolCloudComposeOverScene)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1548039"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 183 · prototype

```
DECLARE_GPU_STAT(VolCloudComposeUnderSLW)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1548040"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 184 · prototype

```
DECLARE_GPU_STAT(VolCloudComposeForVis)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1548041"></a>

## FVolumetricRenderTargetViewStateData::FVolumetricRenderTargetViewStateData

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 190 · function

```
FVolumetricRenderTargetViewStateData::FVolumetricRenderTargetViewStateData()
```

AST · строки 190–215

```
191 Инициализирует — : VolumetricReconstructRTDownsampleFactor(0) , VolumetricTracingRTDownsampleFactor(0) , CurrentRT(1) , bFirstTimeUsed(true) , bHistoryValid(false) , bHoldoutValid(false) , bValid(false) , PreViewExposure(1.0f) , StartTracingDistance(0.0f) , FrameId(0) , NoiseFrameIndex(0) , NoiseFrameIndexModPattern(0) , CurrentPixelOffset(FIntPoint::ZeroValue) , FullResolution(FIntPoint::ZeroValue) , VolumetricReconstructRTResolution(FIntPoint::ZeroValue) , VolumetricTracingRTResolution(FIntPoint::ZeroValue) , VolumetricTracingViewRect(FIntPoint::ZeroValue) , Mode(0) , UpsamplingMode(0)
211 Цикл — for (uint32 i = 0; i < kRenderTargetCount; ++i)
213   Записывает в VolumetricReconstructViewRect[i] значение FIntPoint::ZeroValue
```

<a id="sym-1548042"></a>

## FVolumetricRenderTargetViewStateData::~FVolumetricRenderTargetViewStateData

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 217 · function

```
FVolumetricRenderTargetViewStateData::~FVolumetricRenderTargetViewStateData()
```

AST · строки 217–219

```
218 Пустое тело функции.
```

<a id="sym-1548043"></a>

## FVolumetricRenderTargetViewStateData::Initialise

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 221 · function

```
void FVolumetricRenderTargetViewStateData::Initialise(FIntPoint & TextureResolutionIn,FIntPoint & ViewRectResolutionIn,int32 InMode,int32 InUpsamplingMode,bool bCameraCut)
```

AST · строки 221–331

```
228 Объявляет — FIntPoint TextureResolutionInCopy(TextureResolutionIn);
229 Если (CVarVolumetricRenderTargetViewRect.GetValueOnAnyThread() == 0)
231   Записывает в TextureResolutionInCopy значение ViewRectResolutionIn
235 Записывает в Mode значение FMath::Clamp(InMode, 0, 3)
236 Записывает в UpsamplingMode значение Mode == 2 || Mode == 3 ? 2 : FMath::Clamp(InUpsamplingMode, 0, 4)
238 Записывает в bHoldoutValid значение false
240 Записывает в bValid значение TextureResolutionInCopy.X > 0 && TextureResolutionInCopy.Y > 0
241 Если (!bValid)
243   Вызывает UE_LOGF(LogRenderer, Warning, "Warning: A viewport of resolution 0x0 was specified - VolumetricCloud not rendered.")
244   Завершает вызов без значения
247 Если (bFirstTimeUsed || bCameraCut)
249   Записывает в bFirstTimeUsed значение false
250   Записывает в bHistoryValid значение false
251   Записывает в PreViewExposure значение 1.0f
252   Записывает в StartTracingDistance значение 0.0f
253   Записывает в FrameId значение 0
254   Записывает в NoiseFrameIndex значение 0
255   Записывает в NoiseFrameIndexModPattern значение 0
256   Записывает в CurrentPixelOffset значение FIntPoint::ZeroValue
260 Записывает в CurrentRT значение 1 - CurrentRT
261 Объявляет — const uint32 PreviousRT = 1 - CurrentRT;
265 Если (FullResolution != TextureResolutionInCopy || GetMainDownsampleFactor(Mode) != VolumetricReconstructRTDownsampleFactor || GetTraceDownsampleFactor(Mode) != VolumetricTracingRTDownsampleFactor)
267   Записывает в VolumetricReconstructRTDownsampleFactor значение GetMainDownsampleFactor(Mode)
268   Записывает в VolumetricTracingRTDownsampleFactor значение GetTraceDownsampleFactor(Mode)
270   Записывает в FullResolution значение TextureResolutionInCopy
271   Записывает в VolumetricReconstructRTResolution значение FIntPoint::DivideAndRoundUp(FullResolution, VolumetricReconstructRTDownsampleFactor)
272   Записывает в VolumetricTracingRTResolution значение FIntPoint::DivideAndRoundUp(VolumetricReconstructRTResolution, VolumetricTracingRTDownsampleFactor)
275   Вызывает VolumetricTracingRT.SafeRelease()
276   Вызывает VolumetricSecondaryTracingRT.SafeRelease()
277   Вызывает VolumetricTracingRTDepth.SafeRelease()
280 Записывает в VolumetricReconstructViewRect[CurrentRT] значение FIntPoint::DivideAndRoundUp(ViewRectResolutionIn, VolumetricReconstructRTDownsampleFactor)
281 Записывает в VolumetricTracingViewRect значение FIntPoint::DivideAndRoundUp(VolumetricReconstructViewRect[CurrentRT], VolumetricTracingRTDownsampleFactor)
283 Объявляет — FIntVector CurrentTargetResVec = VolumetricReconstructRT[CurrentRT].IsValid() ? VolumetricReconstructRT[CurrentRT]->GetDesc().GetSize() : FIntVector::ZeroValue;
284 Объявляет — FIntPoint CurrentTargetRes = FIntPoint::DivideAndRoundUp(FullResolution, VolumetricReconstructRTDownsampleFactor);
285 Если (VolumetricReconstructRT[CurrentRT].IsValid() && FIntPoint(CurrentTargetResVec.X, CurrentTargetResVec.Y) != CurrentTargetRes)
288   Вызывает VolumetricReconstructRT[CurrentRT].SafeRelease()
289   Вызывает VolumetricReconstructSecondaryRT[CurrentRT].SafeRelease()
290   Вызывает VolumetricReconstructRTDepth[CurrentRT].SafeRelease()
291   Вызывает VolumetricReconstructRTForCloudOnTranslucent.SafeRelease()
298 Записывает в bHistoryValid значение !bCameraCut && VolumetricReconstructRT[PreviousRT].IsValid()
300 Обновляет NoiseFrameIndex операцией += с FrameId == 0 ? 1 : 0
301 Записывает в NoiseFrameIndexModPattern значение NoiseFrameIndex % (VolumetricTracingRTDownsampleFactor * VolumetricTracingRTDownsampleFactor)
303 Операция — FrameId++
304 Записывает в FrameId значение FrameId % (VolumetricTracingRTDownsampleFactor * VolumetricTracingRTDownsampleFactor)
306 Если (VolumetricTracingRTDownsampleFactor == 2)
308   Объявляет — static int32 OrderDithering2x2[4] = { 0, 2, 3, 1 };
309   Объявляет — int32 LocalFrameId = OrderDithering2x2[FrameId];
310   Записывает в CurrentPixelOffset значение FIntPoint(LocalFrameId % VolumetricTracingRTDownsampleFactor, LocalFrameId / VolumetricTracingRTDownsampleFactor)
312 Иначе
312   Если (VolumetricTracingRTDownsampleFactor == 4)
314     Объявляет — static int32 OrderDithering4x4[16] = { 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 };
315     Объявляет — int32 LocalFrameId = OrderDithering4x4[FrameId];
316     Записывает в CurrentPixelOffset значение FIntPoint(LocalFrameId % VolumetricTracingRTDownsampleFactor, LocalFrameId / VolumetricTracingRTDownsampleFactor)
318   Иначе
321     Записывает в CurrentPixelOffset значение FIntPoint(FrameId % VolumetricTracingRTDownsampleFactor, FrameId / VolumetricTracingRTDownsampleFactor)
325 Если (Mode == 1 || Mode == 3)
328   Записывает в CurrentPixelOffset значение FIntPoint::ZeroValue
```

<a id="sym-1548044"></a>

## FVolumetricRenderTargetViewStateData::Reset

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 333 · function

```
void FVolumetricRenderTargetViewStateData::Reset()
```

AST · строки 333–360

```
335 Записывает в bFirstTimeUsed значение false
336 Записывает в bHistoryValid значение false
337 Записывает в bHoldoutValid значение false
338 Записывает в bValid значение false
339 Записывает в PreViewExposure значение 1.0f
340 Записывает в StartTracingDistance значение 0.0f
341 Записывает в FrameId значение 0
342 Записывает в NoiseFrameIndex значение 0
343 Записывает в NoiseFrameIndexModPattern значение 0
344 Записывает в CurrentPixelOffset значение FIntPoint::ZeroValue
345 Записывает в CurrentRT значение 0
346 Записывает в Mode значение 0
347 Записывает в UpsamplingMode значение 0
350 Вызывает VolumetricTracingRT.SafeRelease()
351 Вызывает VolumetricSecondaryTracingRT.SafeRelease()
352 Вызывает VolumetricTracingRTDepth.SafeRelease()
353 Цикл — for(uint32 i = 0 ; i < kRenderTargetCount; ++i)
355   Вызывает VolumetricReconstructRT[i].SafeRelease()
356   Вызывает VolumetricReconstructSecondaryRT[i].SafeRelease()
357   Вызывает VolumetricReconstructRTDepth[i].SafeRelease()
359 Вызывает VolumetricReconstructRTForCloudOnTranslucent.SafeRelease()
```

<a id="sym-1548045"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 362 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRT(FRDGBuilder & GraphBuilder)
```

AST · строки 362–375

```
364 Вызывает check(FullResolution != FIntPoint::ZeroValue)
366 Если (!VolumetricTracingRT.IsValid())
368   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( VolumetricTracingRTResolution, PF_FloatRGBA, FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)), TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV, false);
371   Вызывает GRenderTargetPool.FindFreeElement(GraphBuilder.RHICmdList, Desc, VolumetricTracingRT, TEXT("VolumetricRenderTarget.Tracing"))
374 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricTracingRT)
```

<a id="sym-1548046"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricSecondaryTracingRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 377 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricSecondaryTracingRT(FRDGBuilder & GraphBuilder)
```

AST · строки 377–390

```
379 Вызывает check(FullResolution != FIntPoint::ZeroValue)
381 Если (!VolumetricSecondaryTracingRT.IsValid())
383   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( VolumetricTracingRTResolution, PF_FloatRGBA, FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)), TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV, false);
386   Вызывает GRenderTargetPool.FindFreeElement(GraphBuilder.RHICmdList, Desc, VolumetricSecondaryTracingRT, TEXT("VolumetricRenderTarget.SecondaryTracing"))
389 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricSecondaryTracingRT)
```

<a id="sym-1548047"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRTDepth

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 392 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRTDepth(FRDGBuilder & GraphBuilder)
```

AST · строки 392–407

```
394 Вызывает check(FullResolution != FIntPoint::ZeroValue)
396 Если (!VolumetricTracingRTDepth.IsValid())
398   Объявляет — EPixelFormat DepthDataFormat = Mode == 0 ? PF_FloatRGBA : PF_G16R16F;
400   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( VolumetricTracingRTResolution, DepthDataFormat, FClearValueBinding(FLinearColor(63000.0f, 63000.0f, 63000.0f, 63000.0f)), TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV, false);
403   Вызывает GRenderTargetPool.FindFreeElement(GraphBuilder.RHICmdList, Desc, VolumetricTracingRTDepth, TEXT("VolumetricRenderTarget.TracingDepth"))
406 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricTracingRTDepth)
```

<a id="sym-1548048"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRTHoldout

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 409 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRTHoldout(FRDGBuilder & GraphBuilder)
```

AST · строки 409–422

```
411 Вызывает check(FullResolution != FIntPoint::ZeroValue)
413 Если (!VolumetricTracingRTHoldout.IsValid())
415   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( VolumetricTracingRTResolution, PF_R16F, FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)), TexCreate_None, TexCreate_ShaderResource | TexCreate_UAV, false);
418   Вызывает GRenderTargetPool.FindFreeElement(GraphBuilder.RHICmdList, Desc, VolumetricTracingRTHoldout, TEXT("VolumetricRenderTarget.TracingHoldOut"))
420 Записывает в bHoldoutValid значение true
421 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricTracingRTHoldout)
```

<a id="sym-1548049"></a>

## FVolumetricRenderTargetViewStateData::GetVolumetricTracingUVScale

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 424 · function

```
FVector2f FVolumetricRenderTargetViewStateData::GetVolumetricTracingUVScale() const
```

AST · строки 424–428

```
426 Возвращает FVector2f(float(VolumetricTracingViewRect.X) / float(VolumetricTracingRTResolution.X), float(VolumetricTracingViewRect.Y) / float(VolumetricTracingRTResolution.Y))
```

<a id="sym-1548050"></a>

## FVolumetricRenderTargetViewStateData::GetVolumetricTracingUVMax

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 430 · function

```
FVector2f FVolumetricRenderTargetViewStateData::GetVolumetricTracingUVMax() const
```

AST · строки 430–441

```
432 Объявляет — const FVector2f TracingViewRect = FVector2f(GetCurrentVolumetricTracingViewRect());
433 Объявляет — const FVector2f UVScale = GetVolumetricTracingUVScale();
436 Объявляет — const FVector2f UVMax = UVScale * FVector2f( (float(TracingViewRect.X) - 0.51f) / TracingViewRect.X, (float(TracingViewRect.Y) - 0.51f) / TracingViewRect.Y);
440 Возвращает UVMax
```

<a id="sym-1548051"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricReconstructRTForCloudOnTranslucent

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 443 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricReconstructRTForCloudOnTranslucent(FRDGBuilder & GraphBuilder)
```

AST · строки 443–456

```
445 Вызывает check(VolumetricReconstructRTResolution != FIntPoint::ZeroValue)
447 Если (!VolumetricReconstructRTForCloudOnTranslucent.IsValid())
449   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( VolumetricReconstructRTResolution, PF_FloatRGBA, FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)), TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable, false);
452   Вызывает GRenderTargetPool.FindFreeElement(GraphBuilder.RHICmdList, Desc, VolumetricReconstructRTForCloudOnTranslucent, TEXT("VolumetricRenderTarget.Reconstruct.WithFog"))
455 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricReconstructRTForCloudOnTranslucent)
```

<a id="sym-1548052"></a>

## FVolumetricRenderTargetViewStateData::GetVolumetricReconstructRTForCloudOnTranslucent

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 458 · function

```
TRefCountPtr<IPooledRenderTarget> FVolumetricRenderTargetViewStateData::GetVolumetricReconstructRTForCloudOnTranslucent()
```

AST · строки 458–461

```
460 Возвращает VolumetricReconstructRTForCloudOnTranslucent
```

<a id="sym-1548053"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 463 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRT(FRDGBuilder & GraphBuilder)
```

AST · строки 463–466

```
465 Возвращает VolumetricReconstructRT[CurrentRT].IsValid() ? GraphBuilder.RegisterExternalTexture(VolumetricReconstructRT[CurrentRT]) : nullptr
```

<a id="sym-1548054"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructSecondaryRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 468 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructSecondaryRT(FRDGBuilder & GraphBuilder)
```

AST · строки 468–471

```
470 Возвращает VolumetricReconstructSecondaryRT[CurrentRT].IsValid() ? GraphBuilder.RegisterExternalTexture(VolumetricReconstructSecondaryRT[CurrentRT]) : nullptr
```

<a id="sym-1548055"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 473 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructRT(FRDGBuilder & GraphBuilder)
```

AST · строки 473–486

```
475 Вызывает check(VolumetricReconstructRTResolution != FIntPoint::ZeroValue)
477 Если (!VolumetricReconstructRT[CurrentRT].IsValid())
479   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( VolumetricReconstructRTResolution, PF_FloatRGBA, FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)), TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable, false);
482   Вызывает GRenderTargetPool.FindFreeElement(GraphBuilder.RHICmdList, Desc, VolumetricReconstructRT[CurrentRT], TEXT("VolumetricRenderTarget.Reconstruct"))
485 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricReconstructRT[CurrentRT])
```

<a id="sym-1548056"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructSecondaryRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 488 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructSecondaryRT(FRDGBuilder & GraphBuilder)
```

AST · строки 488–501

```
490 Вызывает check(VolumetricReconstructRTResolution != FIntPoint::ZeroValue)
492 Если (!VolumetricReconstructSecondaryRT[CurrentRT].IsValid())
494   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( VolumetricReconstructRTResolution, PF_FloatRGBA, FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)), TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable, false);
497   Вызывает GRenderTargetPool.FindFreeElement(GraphBuilder.RHICmdList, Desc, VolumetricReconstructSecondaryRT[CurrentRT], TEXT("VolumetricRenderTarget.Reconstruct"))
500 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricReconstructSecondaryRT[CurrentRT])
```

<a id="sym-1548057"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructRTDepth

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 504 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructRTDepth(FRDGBuilder & GraphBuilder)
```

AST · строки 504–517

```
506 Вызывает check(VolumetricReconstructRTResolution != FIntPoint::ZeroValue)
508 Если (!VolumetricReconstructRTDepth[CurrentRT].IsValid())
510   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( VolumetricReconstructRTResolution, PF_FloatRGBA, FClearValueBinding(FLinearColor(63000.0f, 63000.0f, 63000.0f, 63000.0f)), TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable, false);
513   Вызывает GRenderTargetPool.FindFreeElement(GraphBuilder.RHICmdList, Desc, VolumetricReconstructRTDepth[CurrentRT], TEXT("VolumetricRenderTarget.ReconstructDepth"))
516 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricReconstructRTDepth[CurrentRT])
```

<a id="sym-1548058"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 519 · function

```
TRefCountPtr<IPooledRenderTarget> FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRT()
```

Возвращает результат индексирования VolumetricReconstructRT значением CurrentRT. Проверка допустимости индекса внутри оператора [] зависит от типа VolumetricReconstructRT.

AST · строки 519–522

```
521 Возвращает VolumetricReconstructRT[CurrentRT]
```

<a id="sym-1548059"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructSecondaryRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 523 · function

```
TRefCountPtr<IPooledRenderTarget> FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructSecondaryRT()
```

Возвращает результат индексирования VolumetricReconstructSecondaryRT значением CurrentRT. Проверка допустимости индекса внутри оператора [] зависит от типа VolumetricReconstructSecondaryRT.

AST · строки 523–526

```
525 Возвращает VolumetricReconstructSecondaryRT[CurrentRT]
```

<a id="sym-1548060"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRTDepth

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 527 · function

```
TRefCountPtr<IPooledRenderTarget> FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRTDepth()
```

Возвращает результат индексирования VolumetricReconstructRTDepth значением CurrentRT. Проверка допустимости индекса внутри оператора [] зависит от типа VolumetricReconstructRTDepth.

AST · строки 527–530

```
529 Возвращает VolumetricReconstructRTDepth[CurrentRT]
```

<a id="sym-1548061"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructViewRect

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 532 · function

```
const FIntPoint & FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructViewRect() const
```

Возвращает результат индексирования VolumetricReconstructViewRect значением CurrentRT. Проверка допустимости индекса внутри оператора [] зависит от типа VolumetricReconstructViewRect.

Границы Ctags · строки 532–535

```
534 Возвращает VolumetricReconstructViewRect[CurrentRT]
```

<a id="sym-1548062"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructUVScale

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 537 · function

```
FVector2f FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructUVScale() const
```

AST · строки 537–541

```
539 Возвращает FVector2f(float(VolumetricReconstructViewRect[CurrentRT].X) / float(VolumetricReconstructRTResolution.X), float(VolumetricReconstructViewRect[CurrentRT].Y) / float(VolumetricReconstructRTResolution.Y))
```

<a id="sym-1548063"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructUVMax

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 543 · function

```
FVector2f FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructUVMax() const
```

AST · строки 543–554

```
545 Объявляет — const FVector2f ReconstructViewRect = FVector2f(GetDstVolumetricReconstructViewRect());
546 Объявляет — const FVector2f UVScale = GetDstVolumetricReconstructUVScale();
549 Объявляет — const FVector2f UVMax = UVScale * FVector2f( (float(ReconstructViewRect.X) - 0.51f) / ReconstructViewRect.X, (float(ReconstructViewRect.Y) - 0.51f) / ReconstructViewRect.Y);
553 Возвращает UVMax
```

<a id="sym-1548064"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 556 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructRT(FRDGBuilder & GraphBuilder)
```

AST · строки 556–562

```
558 Вызывает check(VolumetricReconstructRTResolution != FIntPoint::ZeroValue)
560 Вызывает check(VolumetricReconstructRT[1u - CurrentRT].IsValid())
561 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricReconstructRT[1u - CurrentRT])
```

<a id="sym-1548065"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructSecondaryRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 564 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructSecondaryRT(FRDGBuilder & GraphBuilder)
```

AST · строки 564–570

```
566 Вызывает check(VolumetricReconstructRTResolution != FIntPoint::ZeroValue)
568 Вызывает check(VolumetricReconstructSecondaryRT[1u - CurrentRT].IsValid())
569 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricReconstructSecondaryRT[1u - CurrentRT])
```

<a id="sym-1548066"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructRTDepth

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 572 · function

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructRTDepth(FRDGBuilder & GraphBuilder)
```

AST · строки 572–578

```
574 Вызывает check(VolumetricReconstructRTResolution != FIntPoint::ZeroValue)
576 Вызывает check(VolumetricReconstructRT[1u - CurrentRT].IsValid())
577 Возвращает GraphBuilder.RegisterExternalTexture(VolumetricReconstructRTDepth[1u - CurrentRT])
```

<a id="sym-1548067"></a>

## FVolumetricRenderTargetViewStateData::GetSrcVolumetricReconstructViewRect

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 580 · function

```
const FIntPoint & FVolumetricRenderTargetViewStateData::GetSrcVolumetricReconstructViewRect() const
```

Границы Ctags · строки 580–583

```
582 Возвращает VolumetricReconstructViewRect[1u - CurrentRT]
```

<a id="sym-1548068"></a>

## GetVolumetricBufferResolutionScale

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 585 · function

```
float GetVolumetricBufferResolutionScale(uint32 VRTMode)
```

AST · строки 585–592

```
587 Если (VRTMode == 2)
589   Возвращает FMath::Clamp(CVarVolumetricRenderTargetScale.GetValueOnAnyThread(), 0.1f, 1.0f)
591 Возвращает 1.0f
```

<a id="sym-1548069"></a>

## FVolumetricRenderTargetViewStateData::GetTracingCoordToZbufferCoordScaleBias

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 594 · function

```
FUintVector4 FVolumetricRenderTargetViewStateData::GetTracingCoordToZbufferCoordScaleBias() const
```

AST · строки 594–612

```
596 Объявляет — uint32 InvRenderTargetScale = (uint32)FMath::RoundToInt(1.0f / GetVolumetricBufferResolutionScale(Mode));
598 Если (Mode == 2 || Mode == 3)
601   Объявляет — const uint32 CombinedDownsampleFactor = InvRenderTargetScale * VolumetricReconstructRTDownsampleFactor * VolumetricTracingRTDownsampleFactor;
602   Возвращает FUintVector4(CombinedDownsampleFactor, CombinedDownsampleFactor, // Scale is the combined downsample factor CurrentPixelOffset.X * VolumetricReconstructRTDownsampleFactor, CurrentPixelOffset.Y * VolumetricReconstructRTDownsampleFactor)
607 Объявляет — const uint32 SourceDepthBufferRTDownsampleFactor = 2;
608 Объявляет — const uint32 CombinedDownsampleFactor = InvRenderTargetScale * VolumetricReconstructRTDownsampleFactor * VolumetricTracingRTDownsampleFactor / SourceDepthBufferRTDownsampleFactor;
609 Возвращает FUintVector4( CombinedDownsampleFactor, CombinedDownsampleFactor, // Scale is the combined downsample factor CurrentPixelOffset.X * VolumetricReconstructRTDownsampleFactor / VolumetricReconstructRTDownsampleFactor, // Each sample will then sample from full res according to reconstructed RT offset times its downsample factor CurrentPixelOffset.Y * VolumetricReconstructRTDownsampleFactor / VolumetricReconstructRTDownsampleFactor)
```

<a id="sym-1548070"></a>

## FVolumetricRenderTargetViewStateData::GetTracingCoordToFullResPixelCoordScaleBias

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 614 · function

```
FUintVector4 FVolumetricRenderTargetViewStateData::GetTracingCoordToFullResPixelCoordScaleBias() const
```

AST · строки 614–622

```
616 Объявляет — uint32 InvRenderTargetScale = (uint32)FMath::RoundToInt(1.0f / GetVolumetricBufferResolutionScale(Mode));
619 Объявляет — const uint32 CombinedDownsampleFactor = InvRenderTargetScale * VolumetricReconstructRTDownsampleFactor * VolumetricTracingRTDownsampleFactor;
620 Возвращает FUintVector4(CombinedDownsampleFactor, CombinedDownsampleFactor, // Scale is the combined downsample factor CurrentPixelOffset.X * VolumetricReconstructRTDownsampleFactor, CurrentPixelOffset.Y * VolumetricReconstructRTDownsampleFactor)
```

<a id="sym-1548071"></a>

## ComputeVolumetricBufferResolution

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 629 · function

```
FIntPoint ComputeVolumetricBufferResolution(const FIntPoint & InViewRect,int32 VRTMode)
```

AST · строки 629–636

```
631 Объявляет — FIntPoint OutViewRect = InViewRect;
632 Объявляет — const float VolumetricRenderTargetScale = GetVolumetricBufferResolutionScale(VRTMode);
633 Записывает в OutViewRect.X значение FMath::RoundToInt((float)OutViewRect.X * VolumetricRenderTargetScale)
634 Записывает в OutViewRect.Y значение FMath::RoundToInt((float)OutViewRect.Y * VolumetricRenderTargetScale)
635 Возвращает OutViewRect
```

<a id="sym-1548072"></a>

## InitVolumetricRenderTargetForViews

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 638 · function

```
void InitVolumetricRenderTargetForViews(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,const FMinimalSceneTextures & SceneTextures)
```

AST · строки 638–706

```
640 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
642   Объявляет — FViewInfo& ViewInfo = Views[ViewIndex];
643   Если (!ShouldViewRenderVolumetricCloudRenderTarget(ViewInfo))
645     Переходит к следующей итерации — continue;
647   Объявляет — FVolumetricRenderTargetViewStateData& VolumetricCloudRT = ViewInfo.ViewState->VolumetricCloudRenderTarget;
650   Объявляет — const bool bCameraCut = ViewInfo.bCameraCut || ViewInfo.bForceCameraVisibilityReset || ViewInfo.bPrevTransformsReset;
652   Объявляет — int32 VRTMode = FMath::Clamp(CVarVolumetricRenderTargetMode.GetValueOnRenderThread(), 0, 3);
654   Объявляет — FIntPoint SceneTexturesExtent = ComputeVolumetricBufferResolution(SceneTextures.Config.Extent, VRTMode);
655   Объявляет — FIntPoint ViewRect = ComputeVolumetricBufferResolution(ViewInfo.ViewRect.Size(), VRTMode);
657   Ветка препроцессора — #if !UE_BUILD_SHIPPING
658     Если (CVarVolumetricRenderTargetSimulateNullResolution.GetValueOnRenderThread() > 0.0f)
660       Записывает в SceneTexturesExtent значение ViewRect = FIntPoint::ZeroValue
664   Вызывает VolumetricCloudRT.Initialise( // TODO this is going to reallocate a buffer each time dynamic resolution scaling is applied SceneTexturesExtent, ViewRect, VRTMode, CVarVolumetricRenderTargetUpsamplingMode.GetValueOnAnyThread(), bCameraCut)
671   Если (!VolumetricCloudRT.IsValid())
673     Переходит к следующей итерации — continue;
676   Объявляет — FViewUniformShaderParameters ViewVolumetricCloudRTParameters = *ViewInfo.CachedViewUniformShaderParameters;
678   Объявляет — const FIntPoint& VolumetricTracingResolution = VolumetricCloudRT.GetCurrentVolumetricTracingRTResolution();
679   Объявляет — const FIntPoint& VolumetricReconstructViewRect = VolumetricCloudRT.GetDstVolumetricReconstructViewRect();
680   Объявляет — const FIntPoint& VolumetricTracingViewRect = VolumetricCloudRT.GetCurrentVolumetricTracingViewRect();
681   Объявляет — const FIntPoint& CurrentPixelOffset = VolumetricCloudRT.GetCurrentTracingPixelOffset();
682   Объявляет — const uint32 VolumetricReconstructRTDownSample = VolumetricCloudRT.GetVolumetricReconstructRTDownsampleFactor();
683   Объявляет — const uint32 VolumetricTracingRTDownSample = VolumetricCloudRT.GetVolumetricTracingRTDownsampleFactor();
687   Объявляет — FViewMatrices ViewMatrices = ViewInfo.ViewMatrices;
688   Вызывает ViewMatrices.HackRemoveTemporalAAProjectionJitter()
691   Объявляет — FVector2D CenterCoord = FVector2D(VolumetricReconstructRTDownSample / 2.0f);
692   Объявляет — FVector2D TargetCoord = FVector2D(CurrentPixelOffset) + FVector2D(0.5f, 0.5f);
693   Объявляет — FVector2D OffsetCoord = (TargetCoord - CenterCoord) * (FVector2D(-2.0f, 2.0f) / FVector2D(VolumetricReconstructViewRect));
694   Вызывает ViewMatrices.HackAddTemporalAAProjectionJitter(OffsetCoord)
696   Вызывает ViewInfo.SetupViewRectUniformBufferParameters( ViewVolumetricCloudRTParameters, VolumetricTracingResolution, FIntRect(0, 0, VolumetricTracingViewRect.X, VolumetricTracingViewRect.Y), ViewMatrices, ViewInfo.PrevViewInfo.ViewMatrices // This could also be changed if needed )
704   Записывает в ViewInfo.VolumetricRenderTargetViewUniformBuffer значение TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(ViewVolumetricCloudRTParameters, UniformBuffer_SingleFrame)
```

<a id="sym-1548073"></a>

## ResetVolumetricRenderTargetForViews

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 708 · function

```
void ResetVolumetricRenderTargetForViews(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views)
```

AST · строки 708–719

```
710 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
712   Объявляет — FViewInfo& ViewInfo = Views[ViewIndex];
713   Если (ViewInfo.ViewState)
715     Объявляет — FVolumetricRenderTargetViewStateData& VolumetricCloudRT = ViewInfo.ViewState->VolumetricCloudRenderTarget;
716     Вызывает VolumetricCloudRT.Reset()
```

<a id="sym-1548074"></a>

## FReconstructVolumetricRenderTargetPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 725 · prototype

```
FReconstructVolumetricRenderTargetPS::DECLARE_GLOBAL_SHADER(FReconstructVolumetricRenderTargetPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1548075"></a>

## FReconstructVolumetricRenderTargetPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 726 · prototype

```
FReconstructVolumetricRenderTargetPS::SHADER_USE_PARAMETER_STRUCT(FReconstructVolumetricRenderTargetPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1548076"></a>

## FReconstructVolumetricRenderTargetPS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 736 · function

```
FParameters, FReconstructVolumetricRenderTargetPS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,ViewUniformBuffer)
```

Границы Ctags · строки 736–770

```
769 Возвращает PermutationVector
```

<a id="sym-1548077"></a>

## FReconstructVolumetricRenderTargetPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 772 · function

```
bool FReconstructVolumetricRenderTargetPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldPipelineCompileVolumetricRenderTargetShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–775

```
774 Возвращает ShouldPipelineCompileVolumetricRenderTargetShaders(Parameters.Platform)
```

<a id="sym-1548078"></a>

## FReconstructVolumetricRenderTargetPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 777 · function

```
void FReconstructVolumetricRenderTargetPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 777–781

```
779 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
780 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_RECONSTRUCT_VOLUMETRICRT"), TEXT("1"))
```

<a id="sym-1548079"></a>

## ReconstructVolumetricRenderTarget

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 788 · function

```
void ReconstructVolumetricRenderTarget(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,FRDGTextureRef SceneDepthTexture,FRDGTextureRef HalfResolutionDepthCheckerboardMinMaxTexture,bool bWaitFinishFence)
```

AST · строки 788–922

```
795 Если (!AnyViewRequiresProcessing(Views))
797   Завершает вызов без значения
800 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VolCloudReconstruction, "VolCloudReconstruction")
801 Вызывает SCOPED_NAMED_EVENT(VolCloudReconstruction, FColor::Emerald)
803 Объявляет — const FRDGSystemTextures& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
805 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
807   Объявляет — FViewInfo& ViewInfo = Views[ViewIndex];
808   Если (!ShouldViewComposeVolumetricRenderTarget(ViewInfo))
810     Переходит к следующей итерации — continue;
813   Объявляет — FVolumetricRenderTargetViewStateData& VolumetricCloudRT = ViewInfo.ViewState->VolumetricCloudRenderTarget;
815   Если (!VolumetricCloudRT.IsValid())
817     Переходит к следующей итерации — continue;
820   Если (VolumetricCloudRT.GetMode() == 1 || VolumetricCloudRT.GetMode() == 3)
825     Переходит к следующей итерации — continue;
827   Объявляет — const bool bShouldVolumetricCloudsApplyFogDuringUpsamplingForCloudOnTranslucent = ShouldVolumetricCloudsApplyFogDuringUpsamplingForCloudOnTranslucent(ViewInfo);
829   Объявляет — FRDGTextureRef DstVolumetric = VolumetricCloudRT.GetOrCreateDstVolumetricReconstructRT(GraphBuilder);
830   Объявляет — FRDGTextureRef DstVolumetricSecondary = VolumetricCloudRT.GetOrCreateDstVolumetricReconstructSecondaryRT(GraphBuilder);
831   Объявляет — FRDGTextureRef DstVolumetricDepth = VolumetricCloudRT.GetOrCreateDstVolumetricReconstructRTDepth(GraphBuilder);
832   Объявляет — FRDGTextureRef SrcTracingVolumetric = VolumetricCloudRT.GetOrCreateVolumetricTracingRT(GraphBuilder);
833   Объявляет — FRDGTextureRef SrcSecondaryTracingVolumetric = VolumetricCloudRT.GetOrCreateVolumetricSecondaryTracingRT(GraphBuilder);
834   Объявляет — FRDGTextureRef SrcTracingVolumetricDepth = VolumetricCloudRT.GetOrCreateVolumetricTracingRTDepth(GraphBuilder);
835   Объявляет — FRDGTextureRef PreviousFrameVolumetricTexture = VolumetricCloudRT.GetHistoryValid() ? VolumetricCloudRT.GetOrCreateSrcVolumetricReconstructRT(GraphBuilder) : SystemTextures.Black;
836   Объявляет — FRDGTextureRef PreviousFrameVolumetricSecondaryTexture = VolumetricCloudRT.GetHistoryValid() ? VolumetricCloudRT.GetOrCreateSrcVolumetricReconstructSecondaryRT(GraphBuilder) : SystemTextures.Black;
837   Объявляет — FRDGTextureRef PreviousFrameVolumetricDepthTexture = VolumetricCloudRT.GetHistoryValid() ? VolumetricCloudRT.GetOrCreateSrcVolumetricReconstructRTDepth(GraphBuilder) : SystemTextures.Black;
839   Объявляет — const uint32 TracingVolumetricCloudRTDownSample = VolumetricCloudRT.GetVolumetricTracingRTDownsampleFactor();
841   Объявляет — const bool bMinMaxDepth = ShouldVolumetricCloudTraceWithMinMaxDepth(ViewInfo);
843   Объявляет — FReconstructVolumetricRenderTargetPS::FPermutationDomain PermutationVector;
844   Вызывает PermutationVector.Set<FReconstructVolumetricRenderTargetPS::FHistoryAvailable>(VolumetricCloudRT.GetHistoryValid())
845   Вызывает PermutationVector.Set<FReconstructVolumetricRenderTargetPS::FReprojectionBoxConstraint>(CVarVolumetricRenderTargetReprojectionBoxConstraint.GetValueOnAnyThread() > 0)
846   Вызывает PermutationVector.Set<FReconstructVolumetricRenderTargetPS::FCloudMinAndMaxDepth>(bMinMaxDepth)
847   Вызывает PermutationVector.Set<FReconstructVolumetricRenderTargetPS::FApplyFog>(bShouldVolumetricCloudsApplyFogDuringUpsamplingForCloudOnTranslucent && ShouldRenderFog(*ViewInfo.Family))
848   Вызывает PermutationVector.Set<FReconstructVolumetricRenderTargetPS::FApplyLocalFogVolume>(bShouldVolumetricCloudsApplyFogDuringUpsamplingForCloudOnTranslucent && ViewInfo.LocalFogVolumeViewData.GPUInstanceCount > 0)
849   Объявляет — TShaderMapRef<FReconstructVolumetricRenderTargetPS> PixelShader(ViewInfo.ShaderMap, PermutationVector);
851   Объявляет — FReconstructVolumetricRenderTargetPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FReconstructVolumetricRenderTargetPS::FParameters>();
852   Записывает в PassParameters->ViewUniformBuffer значение ViewInfo.VolumetricRenderTargetViewUniformBuffer
853   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(DstVolumetric, ERenderTargetLoadAction::ENoAction)
854   Если (bMinMaxDepth)
856     Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(DstVolumetricSecondary, ERenderTargetLoadAction::ENoAction)
857     Записывает в PassParameters->RenderTargets[2] значение FRenderTargetBinding(DstVolumetricDepth, ERenderTargetLoadAction::ENoAction)
858     Если (bShouldVolumetricCloudsApplyFogDuringUpsamplingForCloudOnTranslucent)
860       Записывает в PassParameters->RenderTargets[3] значение FRenderTargetBinding(VolumetricCloudRT.GetOrCreateVolumetricReconstructRTForCloudOnTranslucent(GraphBuilder), ERenderTargetLoadAction::ENoAction)
863   Иначе
865     Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(DstVolumetricDepth, ERenderTargetLoadAction::ENoAction)
866     Если (bShouldVolumetricCloudsApplyFogDuringUpsamplingForCloudOnTranslucent)
868       Записывает в PassParameters->RenderTargets[2] значение FRenderTargetBinding(VolumetricCloudRT.GetOrCreateVolumetricReconstructRTForCloudOnTranslucent(GraphBuilder), ERenderTargetLoadAction::ENoAction)
871   Записывает в PassParameters->TracingVolumetricTexture значение SrcTracingVolumetric
872   Записывает в PassParameters->SecondaryTracingVolumetricTexture значение SrcSecondaryTracingVolumetric
873   Записывает в PassParameters->TracingVolumetricDepthTexture значение SrcTracingVolumetricDepth
874   Записывает в PassParameters->PreviousFrameVolumetricTexture значение PreviousFrameVolumetricTexture
875   Записывает в PassParameters->PreviousFrameVolumetricSecondaryTexture значение PreviousFrameVolumetricSecondaryTexture
876   Записывает в PassParameters->PreviousFrameVolumetricDepthTexture значение PreviousFrameVolumetricDepthTexture
877   Записывает в PassParameters->LinearTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
878   Записывает в PassParameters->CurrentTracingPixelOffset значение VolumetricCloudRT.GetCurrentTracingPixelOffset()
879   Записывает в PassParameters->ViewViewRectMin значение ViewInfo.ViewRect.Min / GetMainDownsampleFactor(VolumetricCloudRT.GetMode())
880   Записывает в PassParameters->DownSampleFactor значение TracingVolumetricCloudRTDownSample
881   Записывает в PassParameters->VolumetricRenderTargetMode значение VolumetricCloudRT.GetMode()
882   Записывает в PassParameters->HalfResDepthTexture значение (VolumetricCloudRT.GetMode() == 0 || VolumetricCloudRT.GetMode() == 3) ? HalfResolutionDepthCheckerboardMinMaxTexture : SceneDepthTexture
883   Записывает в PassParameters->MinimumDistanceKmToEnableReprojection значение FMath::Max(0.0f, CVarVolumetricRenderTargetMinimumDistanceKmToEnableReprojection.GetValueOnRenderThread())
884   Записывает в PassParameters->MinimumDistanceKmToDisableDisoclusion значение GetMinimumDistanceKmToDisableDisoclusion()
885   Записывает в PassParameters->HistoryPreExposureCorrection значение ViewInfo.PreExposure / VolumetricCloudRT.GetPrevViewExposure()
887   Записывает в PassParameters->SourceViewRectMin значение ViewInfo.ViewRect.Min
888   Записывает в PassParameters->SourceViewRectSize значение ViewInfo.ViewRect.Size()
890   Если (bShouldVolumetricCloudsApplyFogDuringUpsamplingForCloudOnTranslucent)
892     Записывает в PassParameters->FogStruct значение CreateFogUniformBuffer(GraphBuilder, ViewInfo)
893     Записывает в PassParameters->LFV значение ViewInfo.LocalFogVolumeViewData.UniformParametersStruct
896   Объявляет — const bool bVisualizeConservativeDensity = ShouldViewVisualizeVolumetricCloudConservativeDensity(ViewInfo, ViewInfo.Family->EngineShowFlags);
897   Записывает в PassParameters->HalfResDepthTexture значение bVisualizeConservativeDensity ? SystemTextures.Black : ((VolumetricCloudRT.GetMode() == 0 || VolumetricCloudRT.GetMode() == 3) ? HalfResolutionDepthCheckerboardMinMaxTexture : SceneDepthTexture)
903   Объявляет — const FIntPoint CurrentVolumetricTracingViewRect = VolumetricCloudRT.GetCurrentVolumetricTracingViewRect();
904   Объявляет — const FIntPoint SrcVolumetricReconstructViewRect = VolumetricCloudRT.GetSrcVolumetricReconstructViewRect();
906   Вызывает GetTextureSafeUvCoordBound(CurrentVolumetricTracingViewRect, SrcTracingVolumetric, PassParameters->TracingVolumetricTextureValidCoordRect, PassParameters->TracingVolumetricTextureValidUvRect, PassParameters->TracingVolumetricTextureUVScale)
907   Вызывает GetTextureSafeUvCoordBound(SrcVolumetricReconstructViewRect, PreviousFrameVolumetricTexture, PassParameters->PreviousFrameVolumetricTextureValidCoordRect, PassParameters->PreviousFrameVolumetricTextureValidUvRect, PassParameters->PreviousFrameVolumetricTextureUVScale)
909   Объявляет — FIntPoint DstVolumetricSize = VolumetricCloudRT.GetDstVolumetricReconstructViewRect();
910   Объявляет — FVector2D DstVolumetricTextureSize = FVector2D(float(DstVolumetricSize.X), float(DstVolumetricSize.Y));
911   Объявляет — FVector2D PreviousVolumetricTextureSize = FVector2D(float(PreviousFrameVolumetricTexture->Desc.GetSize().X), float(PreviousFrameVolumetricTexture->Desc.GetSize().Y));
912   Записывает в PassParameters->DstVolumetricTextureSizeAndInvSize значение FVector4f(DstVolumetricTextureSize.X, DstVolumetricTextureSize.Y, 1.0f / DstVolumetricTextureSize.X, 1.0f / DstVolumetricTextureSize.Y)
913   Записывает в PassParameters->PreviousVolumetricTextureSizeAndInvSize значение FVector4f(PreviousVolumetricTextureSize.X, PreviousVolumetricTextureSize.Y, 1.0f / PreviousVolumetricTextureSize.X, 1.0f / PreviousVolumetricTextureSize.Y)
915   Вызывает FPixelShaderUtils::AddFullscreenPass<FReconstructVolumetricRenderTargetPS>( GraphBuilder, ViewInfo.ShaderMap, RDG_EVENT_NAME("VolumetricReconstruct"), PixelShader, PassParameters, FIntRect(0, 0, DstVolumetricSize.X, DstVolumetricSize.Y))
919   Вызывает VolumetricCloudRT.PostRenderUpdate(ViewInfo.PreExposure)
```

<a id="sym-1548080"></a>

## FComposeVolumetricRTOverScenePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 928 · prototype

```
FComposeVolumetricRTOverScenePS::DECLARE_GLOBAL_SHADER(FComposeVolumetricRTOverScenePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1548081"></a>

## FComposeVolumetricRTOverScenePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 929 · prototype

```
FComposeVolumetricRTOverScenePS::SHADER_USE_PARAMETER_STRUCT(FComposeVolumetricRTOverScenePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1548082"></a>

## FComposeVolumetricRTOverScenePS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 941 · function

```
FParameters, FComposeVolumetricRTOverScenePS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,ViewUniformBuffer)
```

Границы Ctags · строки 941–971

```
970 Возвращает PermutationVector
```

<a id="sym-1548083"></a>

## FComposeVolumetricRTOverScenePS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 973 · function

```
bool FComposeVolumetricRTOverScenePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 973–984

```
975 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
977 Если ((!IsForwardShadingEnabled(Parameters.Platform) || !RHISupportsMSAA(Parameters.Platform)) && PermutationVector.Get<FMSAASampleCount>() > 1)
980   Возвращает false
983 Возвращает ShouldPipelineCompileVolumetricRenderTargetShaders(Parameters.Platform)
```

<a id="sym-1548084"></a>

## FComposeVolumetricRTOverScenePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 986 · function

```
void FComposeVolumetricRTOverScenePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 986–990

```
988 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
989 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_COMPOSE_VOLUMETRICRT"), TEXT("1"))
```

<a id="sym-1548085"></a>

## GetCompositionFullResolutionToVolumetricBufferResolutionScale

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 997 · function

```
FVector2f GetCompositionFullResolutionToVolumetricBufferResolutionScale(uint32 VRTMode)
```

AST · строки 997–1004

```
999 Если (VRTMode == 1)
1001   Возвращает FVector2f(0.5f, 2.0f)
1003 Возвращает FVector2f(1.0f / float(GetMainDownsampleFactor(VRTMode)), float(GetMainDownsampleFactor(VRTMode)))
```

<a id="sym-1548086"></a>

## GetCompositionCloudTextures

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1006 · function

```
void GetCompositionCloudTextures(uint32 VRTMode,FVolumetricRenderTargetViewStateData & VolumetricCloudRT,FRDGBuilder & GraphBuilder,FRDGTextureRef & VolumetricTexture,FRDGTextureRef & VolumetricSecondaryTexture,FRDGTextureRef & VolumetricDepthTexture,FIntPoint & VolumetricViewRect)
```

AST · строки 1006–1026

```
1009 Если (VRTMode == 1 || VRTMode == 3)
1014   Записывает в VolumetricTexture значение VolumetricCloudRT.GetOrCreateVolumetricTracingRT(GraphBuilder)
1015   Записывает в VolumetricSecondaryTexture значение GSystemTextures.GetBlackAlphaOneDummy(GraphBuilder)
1016   Записывает в VolumetricDepthTexture значение VolumetricCloudRT.GetOrCreateVolumetricTracingRTDepth(GraphBuilder)
1017   Записывает в VolumetricViewRect значение VolumetricCloudRT.GetCurrentVolumetricTracingViewRect()
1019 Иначе
1021   Записывает в VolumetricTexture значение VolumetricCloudRT.GetOrCreateDstVolumetricReconstructRT(GraphBuilder)
1022   Записывает в VolumetricSecondaryTexture значение VRTMode == 0 ? VolumetricCloudRT.GetOrCreateDstVolumetricReconstructSecondaryRT(GraphBuilder) : GSystemTextures.GetBlackAlphaOneDummy(GraphBuilder)
1023   Записывает в VolumetricDepthTexture значение VolumetricCloudRT.GetOrCreateDstVolumetricReconstructRTDepth(GraphBuilder)
1024   Записывает в VolumetricViewRect значение VolumetricCloudRT.GetDstVolumetricReconstructViewRect()
```

<a id="sym-1548087"></a>

## GetCompositionUpsamplingMode

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1028 · function

```
int32 GetCompositionUpsamplingMode(uint32 VRTMode,int32 UpsamplingMode)
```

AST · строки 1028–1031

```
1030 Возвращает UpsamplingMode == 3 && (VRTMode == 1 || VRTMode == 2 || VRTMode == 3) ? 2 : UpsamplingMode
```

<a id="sym-1548088"></a>

## ComposeVolumetricRenderTargetOverScene

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1033 · function

```
void ComposeVolumetricRenderTargetOverScene(FRDGBuilder & GraphBuilder,const FScene * Scene,TArrayView<FViewInfo> Views,FRDGTextureRef SceneColorTexture,FRDGTextureRef SceneDepthTexture,bool bComposeWithWater,const FSceneWithoutWaterTextures & WaterPassData,const FMinimalSceneTextures & SceneTextures,TArray<FFogSeparateCompositionViewResources> * FogSeparateCompositionViewResources)
```

AST · строки 1033–1203

```
1044 Если (!Scene || !AnyViewRequiresProcessing(Views))
1046   Завершает вызов без значения
1049 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VolCloudComposeOverScene, "VolCloudComposeOverScene")
1050 Вызывает SCOPED_NAMED_EVENT(VolCloudComposeOverScene, FColor::Emerald)
1052 Объявляет — FRHIBlendState* PreMultipliedColorTransmittanceBlend;
1053 Объявляет — const bool bSupportsAlpha = IsPostProcessingWithAlphaChannelSupported();
1054 Если (bSupportsAlpha)
1058   Записывает в PreMultipliedColorTransmittanceBlend значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_SourceAlpha>::GetRHI()
1060 Иначе
1062   Записывает в PreMultipliedColorTransmittanceBlend значение TStaticBlendState<CW_RGB, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
1065 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1067   Объявляет — FViewInfo& ViewInfo = Views[ViewIndex];
1068   Если (!ShouldViewRenderVolumetricCloudRenderTarget(ViewInfo))
1070     Переходит к следующей итерации — continue;
1072   Если (ViewInfo.CachedViewUniformShaderParameters->RenderingReflectionCaptureMask == 0 && !IsVolumetricCloudRenderedInMain(ViewInfo.CachedViewUniformShaderParameters->EnvironmentComponentsFlags))
1074     Переходит к следующей итерации — continue;
1077   Объявляет — FVolumetricRenderTargetViewStateData& VolumetricCloudRT = ViewInfo.ViewState->VolumetricCloudRenderTarget;
1079   Если (!VolumetricCloudRT.IsValid())
1081     Переходит к следующей итерации — continue;
1085   Объявляет — const uint32 VRTMode = VolumetricCloudRT.GetMode();
1086   Объявляет — int32 UpsamplingMode = GetCompositionUpsamplingMode(VRTMode, VolumetricCloudRT.GetUpsamplingMode());
1087   Объявляет — const bool bMinMaxDepth = ShouldVolumetricCloudTraceWithMinMaxDepth(ViewInfo);
1089   Объявляет — FRDGTextureRef VolumetricTexture = nullptr;
1090   Объявляет — FRDGTextureRef VolumetricSecondaryTexture = nullptr;
1091   Объявляет — FRDGTextureRef VolumetricDepthTexture = nullptr;
1092   Объявляет — FIntPoint VolumetricViewRect(FIntPoint::ZeroValue);
1093   Вызывает GetCompositionCloudTextures(VRTMode, VolumetricCloudRT, GraphBuilder, VolumetricTexture, VolumetricSecondaryTexture, VolumetricDepthTexture, VolumetricViewRect)
1096   Вызывает check(SceneDepthTexture->Desc.NumSamples <= 8)
1098   Объявляет — const bool bForwardShading = IsForwardShadingEnabled(ViewInfo.GetShaderPlatform());
1099   Вызывает check(bForwardShading || (!bForwardShading && SceneDepthTexture->Desc.NumSamples==1))
1101   Объявляет — const bool bShouldVolumetricCloudsApplyFogDuringUpsampling = ShouldVolumetricCloudsApplyFogDuringUpsampling(ViewInfo);
1104   Вызывает check(!FogSeparateCompositionViewResources || FogSeparateCompositionViewResources->Num() > ViewIndex)
1105   Объявляет — const bool bApplyFogSeparateComposition = FogSeparateCompositionViewResources && (*FogSeparateCompositionViewResources)[ViewIndex].FogSeparateCompositionTexture0 != nullptr && (*FogSeparateCompositionViewResources)[ViewIndex].FogSeparateCompositionTexture1 != nullptr;
1108   Объявляет — FRDGTextureRef SceneSeparateColorTextureOverride = bApplyFogSeparateComposition ? (*FogSeparateCompositionViewResources)[ViewIndex].FogSeparateCompositionTexture0 : nullptr;
1110   Объявляет — FComposeVolumetricRTOverScenePS::FPermutationDomain PermutationVector;
1111   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FUpsamplingMode>(UpsamplingMode)
1112   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FRenderUnderWaterBuffer>(0)
1113   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FRenderCameraComposeWithWater>((bComposeWithWater && ViewInfo.IsUnderwater()) ? 1 : 0)
1114   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FMSAASampleCount>(SceneDepthTexture->Desc.NumSamples)
1115   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FApplyFog>(bShouldVolumetricCloudsApplyFogDuringUpsampling && (ViewInfo.Family->Scene->HasAnyExponentialHeightFog() || ViewInfo.LocalFogVolumeViewData.GPUInstanceCount > 0) && ShouldRenderFog(*ViewInfo.Family))
1116   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FApplyLocalFogVolume>(bShouldVolumetricCloudsApplyFogDuringUpsampling && ViewInfo.LocalFogVolumeViewData.GPUInstanceCount > 0)
1117   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FMinMaxDepthAvailable>(bMinMaxDepth)
1118   Объявляет — TShaderMapRef<FComposeVolumetricRTOverScenePS> PixelShader(ViewInfo.ShaderMap, PermutationVector);
1120   Объявляет — FComposeVolumetricRTOverScenePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComposeVolumetricRTOverScenePS::FParameters>();
1121   Записывает в PassParameters->ViewUniformBuffer значение ViewInfo.ViewUniformBuffer
1122   Если (SceneSeparateColorTextureOverride)
1124     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneSeparateColorTextureOverride, ERenderTargetLoadAction::ELoad)
1125     Записывает в PassParameters->ViewSeparateFogDepthOriginOffset значение FVector2f(ViewInfo.ViewRect.Min)
1127   Иначе
1129     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneColorTexture, ERenderTargetLoadAction::ELoad)
1130     Записывает в PassParameters->ViewSeparateFogDepthOriginOffset значение FVector2f(0.0f, 0.0f)
1132   Записывает в PassParameters->MSAADepthTexture значение SceneDepthTexture
1133   Записывает в PassParameters->VolumetricTexture значение VolumetricTexture
1134   Записывает в PassParameters->VolumetricSecondaryTexture значение bMinMaxDepth ? VolumetricSecondaryTexture : VolumetricTexture
1135   Записывает в PassParameters->VolumetricDepthTexture значение VolumetricDepthTexture
1136   Записывает в PassParameters->LinearTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1137   Записывает в PassParameters->UvOffsetSampleAcceptanceWeight значение GetUvNoiseSampleAcceptanceWeight()
1138   Записывает в PassParameters->MinimumDistanceKmToDisableDisoclusion значение GetMinimumDistanceKmToDisableDisoclusion()
1139   Записывает в PassParameters->FullResolutionToVolumetricBufferResolutionScale значение GetCompositionFullResolutionToVolumetricBufferResolutionScale(VRTMode) * GetVolumetricBufferResolutionScale(VRTMode)
1140   Записывает в PassParameters->SceneTextures значение SceneTextures.UniformBuffer
1141   Записывает в PassParameters->Substrate значение Substrate::BindSubstrateGlobalUniformParameters(ViewInfo)
1142   Записывает в PassParameters->OutputAlphaHoldout значение 0
1143   Записывает в PassParameters->ForwardShadingEnable значение bForwardShading ? 1 : 0
1144   Записывает в PassParameters->VolumeTracingStartDistanceFromCamera значение VolumetricCloudRT.GetStartTracingDistance()
1145   Объявляет — FVector2f DummyUVScale;
1146   Вызывает GetTextureSafeUvCoordBound(VolumetricViewRect, PassParameters->VolumetricTexture, PassParameters->VolumetricTextureValidCoordRect, PassParameters->VolumetricTextureValidUvRect, DummyUVScale)
1148   Записывает в PassParameters->WaterLinearDepthTexture значение WaterPassData.DepthTexture
1149   Записывает в PassParameters->WaterLinearDepthSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1150   Если (bComposeWithWater)
1152     Объявляет — const FSceneWithoutWaterTextures::FView& WaterPassViewData = WaterPassData.Views[ViewIndex];
1153     Записывает в PassParameters->FullResolutionToWaterBufferScale значение FVector2f(1.0f / WaterPassData.RefractionDownsampleFactor, WaterPassData.RefractionDownsampleFactor)
1154     Записывает в PassParameters->SceneWithoutSingleLayerWaterViewRect значение FVector4f(WaterPassViewData.ViewRect.Min.X, WaterPassViewData.ViewRect.Min.Y, WaterPassViewData.ViewRect.Max.X, WaterPassViewData.ViewRect.Max.Y)
1158   Объявляет — FVector2D VolumetricTextureSize = FVector2D(float(VolumetricTexture->Desc.GetSize().X), float(VolumetricTexture->Desc.GetSize().Y));
1159   Записывает в PassParameters->VolumetricTextureSizeAndInvSize значение FVector4f(VolumetricTextureSize.X, VolumetricTextureSize.Y, 1.0f / VolumetricTextureSize.X, 1.0f / VolumetricTextureSize.Y)
1161   Записывает в PassParameters->FogStruct значение CreateFogUniformBuffer(GraphBuilder, ViewInfo)
1162   Записывает в PassParameters->LFV значение ViewInfo.LocalFogVolumeViewData.UniformParametersStruct
1164   Если (SceneSeparateColorTextureOverride)
1166     Объявляет — FRHIBlendState* AlphaBlendMode = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_SourceAlpha>::GetRHI();
1168     Объявляет — FIntRect SceneSeparateColorRect = ViewInfo.ViewRect;
1169     Обновляет SceneSeparateColorRect операцией -= с ViewInfo.ViewRect.Min
1171     Вызывает FPixelShaderUtils::AddFullscreenPass<FComposeVolumetricRTOverScenePS>( GraphBuilder, ViewInfo.ShaderMap, RDG_EVENT_NAME("VolumetricComposeCloudOverScene"), PixelShader, PassParameters, SceneSeparateColorRect, AlphaBlendMode)
1175   Иначе
1177     Вызывает FPixelShaderUtils::AddFullscreenPass<FComposeVolumetricRTOverScenePS>( GraphBuilder, ViewInfo.ShaderMap, RDG_EVENT_NAME("VolumetricComposeCloudOverScene"), PixelShader, PassParameters, ViewInfo.ViewRect, PreMultipliedColorTransmittanceBlend)
1182   Если (bSupportsAlpha && VolumetricCloudRT.GetHoldoutValid() && !SceneSeparateColorTextureOverride)
1184     Вызывает check(VRTMode == 3)
1187     Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FApplyFog>(0)
1188     Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FApplyLocalFogVolume>(0)
1189     Объявляет — TShaderMapRef<FComposeVolumetricRTOverScenePS> HoldoutPixelShader(ViewInfo.ShaderMap, PermutationVector);
1191     Объявляет — FComposeVolumetricRTOverScenePS::FParameters* HoldoutPassParameters = GraphBuilder.AllocParameters<FComposeVolumetricRTOverScenePS::FParameters>();
1192     Записывает в *HoldoutPassParameters значение *PassParameters
1193     Записывает в HoldoutPassParameters->VolumetricTexture значение VolumetricCloudRT.GetOrCreateVolumetricTracingRTHoldout(GraphBuilder)
1194     Записывает в HoldoutPassParameters->OutputAlphaHoldout значение 1
1196     Объявляет — FRHIBlendState* AddAlphaBlendMode = TStaticBlendState<CW_ALPHA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI();
1198     Вызывает FPixelShaderUtils::AddFullscreenPass<FComposeVolumetricRTOverScenePS>( GraphBuilder, ViewInfo.ShaderMap, RDG_EVENT_NAME("VolumetricComposeHoldoutOverScene"), HoldoutPixelShader, HoldoutPassParameters, ViewInfo.ViewRect, AddAlphaBlendMode)
```

<a id="sym-1548089"></a>

## ComposeVolumetricRenderTargetOverSceneUnderWater

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1207 · function

```
void ComposeVolumetricRenderTargetOverSceneUnderWater(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,const FSceneWithoutWaterTextures & WaterPassData,const FMinimalSceneTextures & SceneTextures)
```

AST · строки 1207–1299

```
1213 Если (!AnyViewRequiresProcessing(Views, true /*bComposeCameraIntersectingWater*/))
1215   Завершает вызов без значения
1218 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VolCloudComposeUnderSLW, "VolCloudComposeUnderSLW")
1219 Вызывает SCOPED_NAMED_EVENT(VolCloudComposeUnderSLW, FColor::Emerald)
1221 Объявляет — FRHIBlendState* PreMultipliedColorTransmittanceBlend = TStaticBlendState<CW_RGB, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI();
1223 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1225   Объявляет — FViewInfo& ViewInfo = Views[ViewIndex];
1226   Если (!ShouldViewComposeVolumetricRenderTarget(ViewInfo, true /*bComposeCameraIntersectingWater*/) || !ViewInfo.ShouldRenderView())
1228     Переходит к следующей итерации — continue;
1231   Объявляет — const FSceneWithoutWaterTextures::FView& WaterPassViewData = WaterPassData.Views[ViewIndex];
1232   Объявляет — FVolumetricRenderTargetViewStateData& VolumetricCloudRT = ViewInfo.ViewState->VolumetricCloudRenderTarget;
1234   Если (!VolumetricCloudRT.IsValid())
1236     Переходит к следующей итерации — continue;
1240   Объявляет — const uint32 VRTMode = VolumetricCloudRT.GetMode();
1241   Объявляет — int32 UpsamplingMode = GetCompositionUpsamplingMode(VRTMode, VolumetricCloudRT.GetUpsamplingMode());
1242   Объявляет — const bool bMinMaxDepth = ShouldVolumetricCloudTraceWithMinMaxDepth(ViewInfo);
1244   Объявляет — const bool bShouldVolumetricCloudsApplyFogDuringUpsampling = ShouldVolumetricCloudsApplyFogDuringUpsampling(ViewInfo);
1246   Объявляет — FRDGTextureRef VolumetricTexture = nullptr;
1247   Объявляет — FRDGTextureRef VolumetricSecondaryTexture = nullptr;
1248   Объявляет — FRDGTextureRef VolumetricDepthTexture = nullptr;
1249   Объявляет — FIntPoint VolumetricViewRect(FIntPoint::ZeroValue);
1250   Вызывает GetCompositionCloudTextures(VRTMode, VolumetricCloudRT, GraphBuilder, VolumetricTexture, VolumetricSecondaryTexture, VolumetricDepthTexture, VolumetricViewRect)
1252   Объявляет — FComposeVolumetricRTOverScenePS::FPermutationDomain PermutationVector;
1253   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FUpsamplingMode>(UpsamplingMode)
1254   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FRenderUnderWaterBuffer>(1)
1255   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FRenderCameraComposeWithWater>(0)
1256   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FMSAASampleCount>(1)
1257   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FApplyFog>(bShouldVolumetricCloudsApplyFogDuringUpsampling && (ViewInfo.Family->Scene->HasAnyExponentialHeightFog() || ViewInfo.LocalFogVolumeViewData.GPUInstanceCount > 0) && ShouldRenderFog(*ViewInfo.Family))
1258   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FApplyLocalFogVolume>(bShouldVolumetricCloudsApplyFogDuringUpsampling && ViewInfo.LocalFogVolumeViewData.GPUInstanceCount > 0)
1259   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FMinMaxDepthAvailable>(bMinMaxDepth)
1260   Объявляет — TShaderMapRef<FComposeVolumetricRTOverScenePS> PixelShader(ViewInfo.ShaderMap, PermutationVector);
1262   Объявляет — FComposeVolumetricRTOverScenePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComposeVolumetricRTOverScenePS::FParameters>();
1263   Записывает в PassParameters->ViewUniformBuffer значение ViewInfo.ViewUniformBuffer
1264   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(WaterPassData.ColorTexture, ERenderTargetLoadAction::ELoad)
1265   Записывает в PassParameters->VolumetricTexture значение VolumetricTexture
1266   Записывает в PassParameters->VolumetricSecondaryTexture значение bMinMaxDepth ? VolumetricSecondaryTexture : VolumetricTexture
1267   Записывает в PassParameters->VolumetricDepthTexture значение VolumetricDepthTexture
1268   Записывает в PassParameters->WaterLinearDepthTexture значение WaterPassData.DepthTexture
1269   Записывает в PassParameters->LinearTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1270   Записывает в PassParameters->WaterLinearDepthSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1271   Записывает в PassParameters->UvOffsetSampleAcceptanceWeight значение GetUvNoiseSampleAcceptanceWeight()
1272   Записывает в PassParameters->MinimumDistanceKmToDisableDisoclusion значение GetMinimumDistanceKmToDisableDisoclusion()
1273   Записывает в PassParameters->FullResolutionToVolumetricBufferResolutionScale значение GetCompositionFullResolutionToVolumetricBufferResolutionScale(VRTMode) * GetVolumetricBufferResolutionScale(VRTMode)
1274   Записывает в PassParameters->FullResolutionToWaterBufferScale значение FVector2f(1.0f / WaterPassData.RefractionDownsampleFactor, WaterPassData.RefractionDownsampleFactor)
1275   Записывает в PassParameters->SceneWithoutSingleLayerWaterViewRect значение FVector4f(WaterPassViewData.ViewRect.Min.X, WaterPassViewData.ViewRect.Min.Y, WaterPassViewData.ViewRect.Max.X, WaterPassViewData.ViewRect.Max.Y)
1277   Записывает в PassParameters->SceneTextures значение SceneTextures.UniformBuffer
1278   Записывает в PassParameters->Substrate значение Substrate::BindSubstrateGlobalUniformParameters(ViewInfo)
1279   Записывает в PassParameters->OutputAlphaHoldout значение 0
1280   Записывает в PassParameters->ForwardShadingEnable значение 0
1281   Записывает в PassParameters->VolumeTracingStartDistanceFromCamera значение VolumetricCloudRT.GetStartTracingDistance()
1283   Если (bShouldVolumetricCloudsApplyFogDuringUpsampling)
1285     Записывает в PassParameters->FogStruct значение CreateFogUniformBuffer(GraphBuilder, ViewInfo)
1286     Записывает в PassParameters->LFV значение ViewInfo.LocalFogVolumeViewData.UniformParametersStruct
1289   Объявляет — FVector2f DummyUVScale;
1290   Вызывает GetTextureSafeUvCoordBound(VolumetricViewRect, PassParameters->VolumetricTexture, PassParameters->VolumetricTextureValidCoordRect, PassParameters->VolumetricTextureValidUvRect, DummyUVScale)
1292   Объявляет — FVector2D VolumetricTextureSize = FVector2D(float(VolumetricTexture->Desc.GetSize().X), float(VolumetricTexture->Desc.GetSize().Y));
1293   Записывает в PassParameters->VolumetricTextureSizeAndInvSize значение FVector4f(VolumetricTextureSize.X, VolumetricTextureSize.Y, 1.0f / VolumetricTextureSize.X, 1.0f / VolumetricTextureSize.Y)
1295   Вызывает FPixelShaderUtils::AddFullscreenPass<FComposeVolumetricRTOverScenePS>( GraphBuilder, ViewInfo.ShaderMap, RDG_EVENT_NAME("SLW::VolumetricComposeOverScene"), PixelShader, PassParameters, WaterPassViewData.ViewRect, PreMultipliedColorTransmittanceBlend)
```

<a id="sym-1548090"></a>

## ComposeVolumetricRenderTargetOverSceneForVisualization

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1303 · function

```
void ComposeVolumetricRenderTargetOverSceneForVisualization(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,FRDGTextureRef SceneColorTexture,const FMinimalSceneTextures & SceneTextures)
```

AST · строки 1303–1376

```
1309 Если (!AnyViewRequiresProcessing(Views))
1311   Завершает вызов без значения
1314 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VolCloudComposeForVis, "VolCloudComposeForVis")
1315 Вызывает SCOPED_NAMED_EVENT(VolCloudComposeForVis, FColor::Emerald)
1317 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1319   Объявляет — FViewInfo& ViewInfo = Views[ViewIndex];
1320   Если (!ShouldViewRenderVolumetricCloudRenderTarget(ViewInfo))
1322     Переходит к следующей итерации — continue;
1324   Объявляет — FVolumetricRenderTargetViewStateData& VolumetricCloudRT = ViewInfo.ViewState->VolumetricCloudRenderTarget;
1326   Если (!VolumetricCloudRT.IsValid())
1328     Переходит к следующей итерации — continue;
1332   Объявляет — const uint32 VRTMode = VolumetricCloudRT.GetMode();
1333   Объявляет — int32 UpsamplingMode = GetCompositionUpsamplingMode(VRTMode, VolumetricCloudRT.GetUpsamplingMode());
1334   Объявляет — const bool bMinMaxDepth = ShouldVolumetricCloudTraceWithMinMaxDepth(ViewInfo);
1336   Объявляет — FRDGTextureRef VolumetricTexture = nullptr;
1337   Объявляет — FRDGTextureRef VolumetricSecondaryTexture = nullptr;
1338   Объявляет — FRDGTextureRef VolumetricDepthTexture = nullptr;
1339   Объявляет — FIntPoint VolumetricViewRect(FIntPoint::ZeroValue);
1340   Вызывает GetCompositionCloudTextures(VRTMode, VolumetricCloudRT, GraphBuilder, VolumetricTexture, VolumetricSecondaryTexture, VolumetricDepthTexture, VolumetricViewRect)
1342   Объявляет — FComposeVolumetricRTOverScenePS::FPermutationDomain PermutationVector;
1343   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FUpsamplingMode>(0)
1344   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FRenderUnderWaterBuffer>(0)
1345   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FRenderCameraComposeWithWater>(0)
1346   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FMSAASampleCount>(1)
1347   Вызывает PermutationVector.Set<FComposeVolumetricRTOverScenePS::FMinMaxDepthAvailable>(bMinMaxDepth)
1348   Объявляет — TShaderMapRef<FComposeVolumetricRTOverScenePS> PixelShader(ViewInfo.ShaderMap, PermutationVector);
1350   Объявляет — FComposeVolumetricRTOverScenePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComposeVolumetricRTOverScenePS::FParameters>();
1351   Записывает в PassParameters->ViewUniformBuffer значение ViewInfo.ViewUniformBuffer
1352   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneColorTexture, ERenderTargetLoadAction::ELoad)
1353   Записывает в PassParameters->VolumetricTexture значение VolumetricTexture
1354   Записывает в PassParameters->VolumetricSecondaryTexture значение bMinMaxDepth ? VolumetricSecondaryTexture : VolumetricTexture
1355   Записывает в PassParameters->VolumetricDepthTexture значение VolumetricDepthTexture
1356   Записывает в PassParameters->LinearTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1357   Записывает в PassParameters->UvOffsetSampleAcceptanceWeight значение GetUvNoiseSampleAcceptanceWeight()
1358   Записывает в PassParameters->MinimumDistanceKmToDisableDisoclusion значение GetMinimumDistanceKmToDisableDisoclusion()
1359   Записывает в PassParameters->FullResolutionToVolumetricBufferResolutionScale значение GetCompositionFullResolutionToVolumetricBufferResolutionScale(VRTMode) * GetVolumetricBufferResolutionScale(VRTMode)
1360   Записывает в PassParameters->SceneTextures значение SceneTextures.UniformBuffer
1361   Записывает в PassParameters->Substrate значение Substrate::BindSubstrateGlobalUniformParameters(ViewInfo)
1362   Записывает в PassParameters->OutputAlphaHoldout значение 0
1363   Записывает в PassParameters->ForwardShadingEnable значение 0
1364   Записывает в PassParameters->VolumeTracingStartDistanceFromCamera значение VolumetricCloudRT.GetStartTracingDistance()
1364   Операция — ;
1365   Объявляет — FVector2f DummyUVScale;
1366   Вызывает GetTextureSafeUvCoordBound(VolumetricViewRect, PassParameters->VolumetricTexture, PassParameters->VolumetricTextureValidCoordRect, PassParameters->VolumetricTextureValidUvRect, DummyUVScale)
1368   Записывает в PassParameters->WaterLinearDepthTexture значение GSystemTextures.GetBlackDummy(GraphBuilder)
1370   Объявляет — FVector2D VolumetricTextureSize = FVector2D(float(VolumetricTexture->Desc.GetSize().X), float(VolumetricTexture->Desc.GetSize().Y));
1371   Записывает в PassParameters->VolumetricTextureSizeAndInvSize значение FVector4f(VolumetricTextureSize.X, VolumetricTextureSize.Y, 1.0f / VolumetricTextureSize.X, 1.0f / VolumetricTextureSize.Y)
1373   Вызывает FPixelShaderUtils::AddFullscreenPass<FComposeVolumetricRTOverScenePS>( GraphBuilder, ViewInfo.ShaderMap, RDG_EVENT_NAME("VolumetricComposeOverSceneForVisualization"), PixelShader, PassParameters, ViewInfo.ViewRect)
```

<a id="sym-1548091"></a>

## FTemporalRenderTargetState::FTemporalRenderTargetState

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1382 · function

```
FTemporalRenderTargetState::FTemporalRenderTargetState()
```

AST · строки 1382–1390

```
1383 Инициализирует — : CurrentRT(1) , FrameId(0) , bFirstTimeUsed(true) , bHistoryValid(false) , Resolution(FIntPoint::ZeroValue) , Format(PF_MAX)
1389 Пустое тело функции.
```

<a id="sym-1548092"></a>

## FTemporalRenderTargetState::~FTemporalRenderTargetState

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1392 · function

```
FTemporalRenderTargetState::~FTemporalRenderTargetState()
```

AST · строки 1392–1394

```
1393 Пустое тело функции.
```

<a id="sym-1548093"></a>

## FTemporalRenderTargetState::Initialise

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1396 · function

```
void FTemporalRenderTargetState::Initialise(const FIntPoint & ResolutionIn,EPixelFormat FormatIn)
```

AST · строки 1396–1424

```
1400 Если (bFirstTimeUsed)
1402   Записывает в bFirstTimeUsed значение false
1403   Записывает в bHistoryValid значение false
1404   Записывает в FrameId значение 0
1407 Записывает в CurrentRT значение 1 - CurrentRT
1408 Объявляет — const uint32 PreviousRT = 1 - CurrentRT;
1410 Объявляет — FIntVector ResolutionVector = FIntVector(ResolutionIn.X, ResolutionIn.Y, 0);
1411 Цикл — for (int32 i = 0; i < kRenderTargetCount; ++i)
1413   Если (RenderTargets[i].IsValid() && (RenderTargets[i]->GetDesc().GetSize() != ResolutionVector || Format != FormatIn))
1416     Вызывает RenderTargets[i].SafeRelease()
1419 Записывает в Resolution значение ResolutionIn
1420 Записывает в Format значение FormatIn
1423 Записывает в bHistoryValid значение RenderTargets[PreviousRT].IsValid()
```

<a id="sym-1548094"></a>

## FTemporalRenderTargetState::GetOrCreateCurrentRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1426 · function

```
FRDGTextureRef FTemporalRenderTargetState::GetOrCreateCurrentRT(FRDGBuilder & GraphBuilder)
```

AST · строки 1426–1439

```
1428 Вызывает check(Resolution.X > 0 && Resolution.Y > 0)
1430 Если (RenderTargets[CurrentRT].IsValid())
1432   Возвращает GraphBuilder.RegisterExternalTexture(RenderTargets[CurrentRT])
1435 Объявляет — FRDGTextureRef RDGTexture = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D(Resolution, Format, FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)), TexCreate_ShaderResource | TexCreate_UAV | TexCreate_RenderTargetable), TEXT("VolumetricRenderTarget.GeneralTemporalTexture"));
1438 Возвращает RDGTexture
```

<a id="sym-1548095"></a>

## FTemporalRenderTargetState::ExtractCurrentRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1440 · function

```
void FTemporalRenderTargetState::ExtractCurrentRT(FRDGBuilder & GraphBuilder,FRDGTextureRef RDGTexture)
```

AST · строки 1440–1445

```
1442 Вызывает check(Resolution.X > 0 && Resolution.Y > 0)
1444 Записывает в RenderTargets[CurrentRT] значение GraphBuilder.ConvertToExternalTexture(RDGTexture)
```

<a id="sym-1548096"></a>

## FTemporalRenderTargetState::GetOrCreatePreviousRT

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1447 · function

```
FRDGTextureRef FTemporalRenderTargetState::GetOrCreatePreviousRT(FRDGBuilder & GraphBuilder)
```

AST · строки 1447–1454

```
1449 Вызывает check(Resolution.X > 0 && Resolution.Y > 0)
1450 Объявляет — const uint32 PreviousRT = 1u - CurrentRT;
1451 Вызывает check(RenderTargets[PreviousRT].IsValid())
1453 Возвращает GraphBuilder.RegisterExternalTexture(RenderTargets[PreviousRT])
```

<a id="sym-1548097"></a>

## FTemporalRenderTargetState::Reset

Source/Runtime/Renderer/Private/VolumetricRenderTarget.cpp, строка 1456 · function

```
void FTemporalRenderTargetState::Reset()
```

AST · строки 1456–1467

```
1458 Записывает в bFirstTimeUsed значение false
1459 Записывает в bHistoryValid значение false
1460 Записывает в FrameId значение 0
1461 Цикл — for (int32 i = 0; i < kRenderTargetCount; ++i)
1463   Вызывает RenderTargets[i].SafeRelease()
1465 Записывает в Resolution значение FIntPoint::ZeroValue
1466 Записывает в Format значение PF_MAX
```

<a id="sym-1548098"></a>

## InitVolumetricRenderTargetForViews

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 21 · prototype

```
void InitVolumetricRenderTargetForViews(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,const FMinimalSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548072)

<a id="sym-1548099"></a>

## ResetVolumetricRenderTargetForViews

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 22 · prototype

```
void ResetVolumetricRenderTargetForViews(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548073)

<a id="sym-1548100"></a>

## ReconstructVolumetricRenderTarget

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 24 · prototype

```
void ReconstructVolumetricRenderTarget(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,FRDGTextureRef SceneDepthTexture,FRDGTextureRef HalfResolutionDepthCheckerboardMinMaxTexture,bool bWaitFinishFence)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548079)

<a id="sym-1548101"></a>

## ComposeVolumetricRenderTargetOverScene

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 31 · prototype

```
void ComposeVolumetricRenderTargetOverScene(FRDGBuilder & GraphBuilder,const FScene * Scene,TArrayView<FViewInfo> Views,FRDGTextureRef SceneColorTexture,FRDGTextureRef SceneDepthResolveTexture,bool bShouldRenderSingleLayerWater,const FSceneWithoutWaterTextures & WaterPassData,const FMinimalSceneTextures & SceneTextures,TArray<FFogSeparateCompositionViewResources> * FogSeparateCompositionViewResources=nullptr)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548088)

<a id="sym-1548102"></a>

## ComposeVolumetricRenderTargetOverSceneUnderWater

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 42 · prototype

```
void ComposeVolumetricRenderTargetOverSceneUnderWater(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,const FSceneWithoutWaterTextures & WaterPassData,const FMinimalSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548089)

<a id="sym-1548103"></a>

## ComposeVolumetricRenderTargetOverSceneForVisualization

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 48 · prototype

```
void ComposeVolumetricRenderTargetOverSceneForVisualization(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,FRDGTextureRef SceneColorTexture,const FMinimalSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548090)

<a id="sym-1548104"></a>

## ShouldViewRenderVolumetricCloudRenderTarget

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 54 · prototype

```
bool ShouldViewRenderVolumetricCloudRenderTarget(const FViewInfo & ViewInfo)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548029)

<a id="sym-1548105"></a>

## IsVolumetricRenderTargetEnabled

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 55 · prototype

```
bool IsVolumetricRenderTargetEnabled()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548030)

<a id="sym-1548106"></a>

## IsVolumetricRenderTargetAsyncCompute

Source/Runtime/Renderer/Private/VolumetricRenderTarget.h, строка 56 · prototype

```
bool IsVolumetricRenderTargetAsyncCompute()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548031)

<a id="sym-1548107"></a>

## FVolumetricRenderTargetViewStateData::FVolumetricRenderTargetViewStateData

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 21 · prototype

```
FVolumetricRenderTargetViewStateData::FVolumetricRenderTargetViewStateData()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548041)

<a id="sym-1548108"></a>

## FVolumetricRenderTargetViewStateData::~FVolumetricRenderTargetViewStateData

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 22 · prototype

```
FVolumetricRenderTargetViewStateData::~FVolumetricRenderTargetViewStateData()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548042)

<a id="sym-1548109"></a>

## FVolumetricRenderTargetViewStateData::Initialise

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 24 · prototype

```
void FVolumetricRenderTargetViewStateData::Initialise(FIntPoint & TextureResolutionIn,FIntPoint & ViewRectResolutionIn,int32 Mode,int32 UpsamplingMode,bool bCameraCut)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548043)

<a id="sym-1548110"></a>

## FVolumetricRenderTargetViewStateData::Reset

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 31 · prototype

```
void FVolumetricRenderTargetViewStateData::Reset()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548044)

<a id="sym-1548111"></a>

## FVolumetricRenderTargetViewStateData::PostRenderUpdate

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 33 · function

```
void FVolumetricRenderTargetViewStateData::PostRenderUpdate(float ViewExposure)
```

Выполняет присваивание PreViewExposure из ViewExposure. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в PreViewExposure значение ViewExposure
```

<a id="sym-1548112"></a>

## FVolumetricRenderTargetViewStateData::GetPrevViewExposure

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 38 · function

```
float FVolumetricRenderTargetViewStateData::GetPrevViewExposure() const
```

AST · строки 38–41

```
40 Возвращает PreViewExposure
```

<a id="sym-1548113"></a>

## FVolumetricRenderTargetViewStateData::SetStartTracingDistance

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 43 · function

```
void FVolumetricRenderTargetViewStateData::SetStartTracingDistance(float InStartTracingDistance)
```

Выполняет присваивание StartTracingDistance из InStartTracingDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в StartTracingDistance значение InStartTracingDistance
```

<a id="sym-1548114"></a>

## FVolumetricRenderTargetViewStateData::GetStartTracingDistance

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 47 · function

```
float FVolumetricRenderTargetViewStateData::GetStartTracingDistance() const
```

AST · строки 47–50

```
49 Возвращает StartTracingDistance
```

<a id="sym-1548115"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 52 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548045)

<a id="sym-1548116"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricSecondaryTracingRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 53 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricSecondaryTracingRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548046)

<a id="sym-1548117"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRTDepth

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 54 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRTDepth(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548047)

<a id="sym-1548118"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRTHoldout

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 55 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricTracingRTHoldout(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548048)

<a id="sym-1548119"></a>

## FVolumetricRenderTargetViewStateData::GetVolumetricTracingUVScale

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 56 · prototype

```
FVector2f FVolumetricRenderTargetViewStateData::GetVolumetricTracingUVScale() const
```

[Разбор связанной реализации](symbols-1549.md#sym-1548049)

<a id="sym-1548120"></a>

## FVolumetricRenderTargetViewStateData::GetVolumetricTracingUVMax

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 57 · prototype

```
FVector2f FVolumetricRenderTargetViewStateData::GetVolumetricTracingUVMax() const
```

[Разбор связанной реализации](symbols-1549.md#sym-1548050)

<a id="sym-1548121"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricReconstructRTForCloudOnTranslucent

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 59 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateVolumetricReconstructRTForCloudOnTranslucent(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548051)

<a id="sym-1548122"></a>

## FVolumetricRenderTargetViewStateData::GetVolumetricReconstructRTForCloudOnTranslucent

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 60 · prototype

```
TRefCountPtr<IPooledRenderTarget> FVolumetricRenderTargetViewStateData::GetVolumetricReconstructRTForCloudOnTranslucent()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548052)

<a id="sym-1548123"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 62 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548053)

<a id="sym-1548124"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructSecondaryRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 63 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructSecondaryRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548054)

<a id="sym-1548125"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 64 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548055)

<a id="sym-1548126"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructSecondaryRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 65 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructSecondaryRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548056)

<a id="sym-1548127"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructRTDepth

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 66 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateDstVolumetricReconstructRTDepth(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548057)

<a id="sym-1548128"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructViewRect

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 67 · prototype

```
const FIntPoint & FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructViewRect() const
```

[Разбор связанной реализации](symbols-1549.md#sym-1548061)

<a id="sym-1548129"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructUVScale

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 68 · prototype

```
FVector2f FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructUVScale() const
```

[Разбор связанной реализации](symbols-1549.md#sym-1548062)

<a id="sym-1548130"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructUVMax

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 69 · prototype

```
FVector2f FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructUVMax() const
```

[Разбор связанной реализации](symbols-1549.md#sym-1548063)

<a id="sym-1548131"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 71 · prototype

```
TRefCountPtr<IPooledRenderTarget> FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRT()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548058)

<a id="sym-1548132"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructSecondaryRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 72 · prototype

```
TRefCountPtr<IPooledRenderTarget> FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructSecondaryRT()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548059)

<a id="sym-1548133"></a>

## FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRTDepth

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 73 · prototype

```
TRefCountPtr<IPooledRenderTarget> FVolumetricRenderTargetViewStateData::GetDstVolumetricReconstructRTDepth()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548060)

<a id="sym-1548134"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 75 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548064)

<a id="sym-1548135"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructSecondaryRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 76 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructSecondaryRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548065)

<a id="sym-1548136"></a>

## FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructRTDepth

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 77 · prototype

```
FRDGTextureRef FVolumetricRenderTargetViewStateData::GetOrCreateSrcVolumetricReconstructRTDepth(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548066)

<a id="sym-1548137"></a>

## FVolumetricRenderTargetViewStateData::GetSrcVolumetricReconstructViewRect

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 78 · prototype

```
const FIntPoint & FVolumetricRenderTargetViewStateData::GetSrcVolumetricReconstructViewRect() const
```

[Разбор связанной реализации](symbols-1549.md#sym-1548067)

<a id="sym-1548138"></a>

## FVolumetricRenderTargetViewStateData::IsValid

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 80 · function

```
bool FVolumetricRenderTargetViewStateData::IsValid() const
```

AST · строки 80–80

```
80 Возвращает bValid
```

<a id="sym-1548139"></a>

## FVolumetricRenderTargetViewStateData::GetHistoryValid

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 82 · function

```
bool FVolumetricRenderTargetViewStateData::GetHistoryValid() const
```

AST · строки 82–82

```
82 Возвращает bHistoryValid
```

<a id="sym-1548140"></a>

## FVolumetricRenderTargetViewStateData::GetHoldoutValid

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 83 · function

```
bool FVolumetricRenderTargetViewStateData::GetHoldoutValid() const
```

AST · строки 83–83

```
83 Возвращает bHoldoutValid
```

<a id="sym-1548141"></a>

## FVolumetricRenderTargetViewStateData::GetCurrentVolumetricReconstructRTResolution

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 84 · function

```
const FIntPoint & FVolumetricRenderTargetViewStateData::GetCurrentVolumetricReconstructRTResolution() const
```

Границы Ctags · строки 84–84

```
84 Возвращает VolumetricReconstructRTResolution
```

<a id="sym-1548142"></a>

## FVolumetricRenderTargetViewStateData::GetCurrentVolumetricTracingRTResolution

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 85 · function

```
const FIntPoint & FVolumetricRenderTargetViewStateData::GetCurrentVolumetricTracingRTResolution() const
```

Границы Ctags · строки 85–85

```
85 Возвращает VolumetricTracingRTResolution
```

<a id="sym-1548143"></a>

## FVolumetricRenderTargetViewStateData::GetCurrentVolumetricTracingViewRect

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 86 · function

```
const FIntPoint & FVolumetricRenderTargetViewStateData::GetCurrentVolumetricTracingViewRect() const
```

Границы Ctags · строки 86–86

```
86 Возвращает VolumetricTracingViewRect
```

<a id="sym-1548144"></a>

## FVolumetricRenderTargetViewStateData::GetCurrentTracingPixelOffset

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 87 · function

```
const FIntPoint & FVolumetricRenderTargetViewStateData::GetCurrentTracingPixelOffset() const
```

Границы Ctags · строки 87–87

```
87 Возвращает CurrentPixelOffset
```

<a id="sym-1548145"></a>

## FVolumetricRenderTargetViewStateData::GetNoiseFrameIndexModPattern

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 88 · function

```
const uint32 FVolumetricRenderTargetViewStateData::GetNoiseFrameIndexModPattern() const
```

AST · строки 88–88

```
88 Возвращает NoiseFrameIndexModPattern
```

<a id="sym-1548146"></a>

## FVolumetricRenderTargetViewStateData::GetVolumetricReconstructRTDownsampleFactor

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 90 · function

```
const uint32 FVolumetricRenderTargetViewStateData::GetVolumetricReconstructRTDownsampleFactor() const
```

AST · строки 90–90

```
90 Возвращает VolumetricReconstructRTDownsampleFactor
```

<a id="sym-1548147"></a>

## FVolumetricRenderTargetViewStateData::GetVolumetricTracingRTDownsampleFactor

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 91 · function

```
const uint32 FVolumetricRenderTargetViewStateData::GetVolumetricTracingRTDownsampleFactor() const
```

AST · строки 91–91

```
91 Возвращает VolumetricTracingRTDownsampleFactor
```

<a id="sym-1548148"></a>

## FVolumetricRenderTargetViewStateData::GetTracingCoordToZbufferCoordScaleBias

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 93 · prototype

```
FUintVector4 FVolumetricRenderTargetViewStateData::GetTracingCoordToZbufferCoordScaleBias() const
```

[Разбор связанной реализации](symbols-1549.md#sym-1548069)

<a id="sym-1548149"></a>

## FVolumetricRenderTargetViewStateData::GetTracingCoordToFullResPixelCoordScaleBias

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 94 · prototype

```
FUintVector4 FVolumetricRenderTargetViewStateData::GetTracingCoordToFullResPixelCoordScaleBias() const
```

[Разбор связанной реализации](symbols-1549.md#sym-1548070)

<a id="sym-1548150"></a>

## FVolumetricRenderTargetViewStateData::GetMode

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 96 · function

```
int32 FVolumetricRenderTargetViewStateData::GetMode() const
```

AST · строки 96–96

```
96 Возвращает Mode
```

<a id="sym-1548151"></a>

## FVolumetricRenderTargetViewStateData::GetUpsamplingMode

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 97 · function

```
int32 FVolumetricRenderTargetViewStateData::GetUpsamplingMode() const
```

AST · строки 97–97

```
97 Возвращает UpsamplingMode
```

<a id="sym-1548152"></a>

## FVolumetricRenderTargetViewStateData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 99 · prototype

```
uint64 FVolumetricRenderTargetViewStateData::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542848)

<a id="sym-1548153"></a>

## FTemporalRenderTargetState::FTemporalRenderTargetState

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 147 · prototype

```
FTemporalRenderTargetState::FTemporalRenderTargetState()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548091)

<a id="sym-1548154"></a>

## FTemporalRenderTargetState::~FTemporalRenderTargetState

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 148 · prototype

```
FTemporalRenderTargetState::~FTemporalRenderTargetState()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548092)

<a id="sym-1548155"></a>

## FTemporalRenderTargetState::Initialise

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 150 · prototype

```
void FTemporalRenderTargetState::Initialise(const FIntPoint & ResolutionIn,EPixelFormat FormatIn)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548093)

<a id="sym-1548156"></a>

## FTemporalRenderTargetState::GetOrCreateCurrentRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 152 · prototype

```
FRDGTextureRef FTemporalRenderTargetState::GetOrCreateCurrentRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548094)

<a id="sym-1548157"></a>

## FTemporalRenderTargetState::ExtractCurrentRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 153 · prototype

```
void FTemporalRenderTargetState::ExtractCurrentRT(FRDGBuilder & GraphBuilder,FRDGTextureRef RDGRT)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548095)

<a id="sym-1548158"></a>

## FTemporalRenderTargetState::GetOrCreatePreviousRT

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 155 · prototype

```
FRDGTextureRef FTemporalRenderTargetState::GetOrCreatePreviousRT(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548096)

<a id="sym-1548159"></a>

## FTemporalRenderTargetState::GetHistoryValid

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 157 · function

```
bool FTemporalRenderTargetState::GetHistoryValid() const
```

AST · строки 157–157

```
157 Возвращает bHistoryValid
```

<a id="sym-1548160"></a>

## FTemporalRenderTargetState::CurrentIsValid

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 159 · function

```
bool FTemporalRenderTargetState::CurrentIsValid() const
```

AST · строки 159–159

```
159 Возвращает RenderTargets[CurrentRT].IsValid()
```

<a id="sym-1548161"></a>

## FTemporalRenderTargetState::CurrentRenderTarget

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 160 · function

```
TRefCountPtr<IPooledRenderTarget> FTemporalRenderTargetState::CurrentRenderTarget() const
```

Возвращает результат индексирования RenderTargets значением CurrentRT. Проверка допустимости индекса внутри оператора [] зависит от типа RenderTargets.

AST · строки 160–160

```
160 Возвращает RenderTargets[CurrentRT]
```

<a id="sym-1548162"></a>

## FTemporalRenderTargetState::GetCurrentIndex

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 162 · function

```
uint32 FTemporalRenderTargetState::GetCurrentIndex()
```

AST · строки 162–162

```
162 Возвращает CurrentRT
```

<a id="sym-1548163"></a>

## FTemporalRenderTargetState::GetPreviousIndex

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 163 · function

```
uint32 FTemporalRenderTargetState::GetPreviousIndex()
```

AST · строки 163–163

```
163 Возвращает 1 - CurrentRT
```

<a id="sym-1548164"></a>

## FTemporalRenderTargetState::Reset

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 165 · prototype

```
void FTemporalRenderTargetState::Reset()
```

[Разбор связанной реализации](symbols-1549.md#sym-1548097)

<a id="sym-1548165"></a>

## FTemporalRenderTargetState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/VolumetricRenderTargetViewStateData.h, строка 167 · prototype

```
uint64 FTemporalRenderTargetState::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542849)

<a id="sym-1548166"></a>

## DECLARE_GPU_DRAWCALL_STAT

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 16 · prototype

```
DECLARE_GPU_DRAWCALL_STAT(WaterInfoTexture)
```

[Одноимённые определения макроса](macros.md#macro-316)

<a id="sym-1548167"></a>

## FWaterInfoTextureMergePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 51 · prototype

```
FWaterInfoTextureMergePS::DECLARE_GLOBAL_SHADER(FWaterInfoTextureMergePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1548168"></a>

## FWaterInfoTextureMergePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 52 · prototype

```
FWaterInfoTextureMergePS::SHADER_USE_PARAMETER_STRUCT(FWaterInfoTextureMergePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1548169"></a>

## FWaterInfoTextureMergePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 76 · function

```
void FWaterInfoTextureMergePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 76–81

```
78 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
79 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
80 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PermutationVector.Get<FEnable128BitRT>() ? PF_A32B32G32R32F : PF_FloatRGBA)
```

<a id="sym-1548170"></a>

## FWaterInfoTextureBlurPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 89 · prototype

```
FWaterInfoTextureBlurPS::DECLARE_GLOBAL_SHADER(FWaterInfoTextureBlurPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1548171"></a>

## FWaterInfoTextureBlurPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 90 · prototype

```
FWaterInfoTextureBlurPS::SHADER_USE_PARAMETER_STRUCT(FWaterInfoTextureBlurPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1548172"></a>

## FWaterInfoTextureBlurPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 107 · function

```
void FWaterInfoTextureBlurPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 107–112

```
109 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
110 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
111 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PermutationVector.Get<FEnable128BitRT>() ? PF_A32B32G32R32F : PF_FloatRGBA)
```

<a id="sym-1548173"></a>

## FWaterInfoTexturePassMeshProcessor::FWaterInfoTexturePassMeshProcessor

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 124 · prototype

```
FWaterInfoTexturePassMeshProcessor::FWaterInfoTexturePassMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext,bool bIsMobile)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548177)

<a id="sym-1548174"></a>

## FWaterInfoTexturePassMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 126 · prototype

```
void FWaterInfoTexturePassMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548178)

<a id="sym-1548175"></a>

## FWaterInfoTexturePassMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 127 · prototype

```
void FWaterInfoTexturePassMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548179)

<a id="sym-1548176"></a>

## FWaterInfoTexturePassMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 130 · prototype

```
bool FWaterInfoTexturePassMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548180)

<a id="sym-1548177"></a>

## FWaterInfoTexturePassMeshProcessor::FWaterInfoTexturePassMeshProcessor

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 143 · function

```
FWaterInfoTexturePassMeshProcessor::FWaterInfoTexturePassMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext,bool bIsMobile)
```

AST · строки 143–154

```
144 Инициализирует — : FMeshPassProcessor(EMeshPass::WaterInfoTexturePass, Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext), bIsMobile(bIsMobile)
147 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
148 Вызывает PassDrawRenderState.SetDepthStencilAccess(FExclusiveDepthStencil::DepthWrite_StencilNop)
149 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
153 Вызывает MaterialAllowList.Add(TEXT("DrawWaterInfo"))
```

<a id="sym-1548178"></a>

## FWaterInfoTexturePassMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 156 · function

```
void FWaterInfoTexturePassMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 156–177

```
158 Если (!MeshBatch.bUseForMaterial)
160   Завершает вызов без значения
163 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
164 Цикл с условием — while (MaterialRenderProxy)
166   Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
167   Если (Material && MaterialAllowList.Contains(Material->GetAssetName()))
169     Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material))
171       Выходит из ближайшего цикла или switch — break;
175   Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1548179"></a>

## FWaterInfoTexturePassMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 179 · function

```
void FWaterInfoTexturePassMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 179–265

```
184 Если (Material.GetShadingModels().IsUnlit() && Material.GetMaterialDomain() == MD_Surface && !Material.IsSky() && MaterialAllowList.Contains(Material.GetAssetName()))
187   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(PreCacheParams);
188   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
189   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
192   Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
193   Записывает в RenderTargetsInfo.NumSamples значение 1
194   Вызывает AddRenderTargetInfo(PF_FloatRGBA, TexCreate_RenderTargetable | TexCreate_ShaderResource, RenderTargetsInfo)
195   Вызывает SetupDepthStencilInfo(PF_DepthStencil, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop, RenderTargetsInfo)
197   Если (!bIsMobile)
200     Объявляет — TMeshProcessorShaders< TBasePassVertexShaderPolicyParamType<FUniformLightMapPolicy>, TBasePassPixelShaderPolicyParamType<FUniformLightMapPolicy>> PassShaders;
203     Если (!GetBasePassShaders<FUniformLightMapPolicy>( Material, VertexFactoryData.VertexFactoryType, FUniformLightMapPolicy(LMP_NO_LIGHTMAP), FeatureLevel, false, // 128bit false, // bIsDebug GBL_Default, // Currently only Nanite supports non-default layout nullptr, // Mesh Shader &PassShaders.VertexShader, &PassShaders.PixelShader ))
216       Завершает вызов без значения
219     Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, Material, PassDrawRenderState, RenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
232   Иначе
234     Объявляет — TMeshProcessorShaders< TMobileBasePassVSPolicyParamType<FUniformLightMapPolicy>, TMobileBasePassPSPolicyParamType<FUniformLightMapPolicy>> PassShaders;
238     Объявляет — FMaterialShaderTypes ShaderTypes;
239     Вызывает ShaderTypes.AddShaderType<TMobileBasePassVS<TUniformLightMapPolicy<LMP_NO_LIGHTMAP>>>()
240     Вызывает ShaderTypes.AddShaderType<TMobileBasePassPS<TUniformLightMapPolicy<LMP_NO_LIGHTMAP>, LOCAL_LIGHTS_DISABLED>>()
241     Объявляет — FMaterialShaders Shaders;
242     Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryData.VertexFactoryType, Shaders))
244       Завершает вызов без значения
247     Вызывает Shaders.TryGetVertexShader(PassShaders.VertexShader)
248     Вызывает Shaders.TryGetPixelShader(PassShaders.PixelShader)
250     Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, Material, PassDrawRenderState, RenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
```

<a id="sym-1548180"></a>

## FWaterInfoTexturePassMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 267 · function

```
bool FWaterInfoTexturePassMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

AST · строки 267–364

```
272 Если (Material.GetShadingModels().IsUnlit() && Material.GetMaterialDomain() == MD_Surface && !Material.IsSky())
274   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
275   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
276   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
278   Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
280   Если (!bIsMobile)
282     Объявляет — TMeshProcessorShaders< TBasePassVertexShaderPolicyParamType<FUniformLightMapPolicy>, TBasePassPixelShaderPolicyParamType<FUniformLightMapPolicy>> PassShaders;
286     Если (!GetBasePassShaders<FUniformLightMapPolicy>( Material, VertexFactory->GetType(), FUniformLightMapPolicy(LMP_NO_LIGHTMAP), FeatureLevel, false, // 128bit false, // bIsDebug GBL_Default, // Currently only Nanite uses non-default layout nullptr, // Mesh Shader &PassShaders.VertexShader, &PassShaders.PixelShader ))
299       Возвращает false
302     Объявляет — FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(PassShaders.VertexShader, PassShaders.PixelShader);
304     Объявляет — TBasePassShaderElementData<FUniformLightMapPolicy> ShaderElementData(MeshBatch.LCI);
305     Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, true)
307     Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, Material, PassDrawRenderState, PassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
321   Иначе
323     Объявляет — TMeshProcessorShaders< TMobileBasePassVSPolicyParamType<FUniformLightMapPolicy>, TMobileBasePassPSPolicyParamType<FUniformLightMapPolicy>> PassShaders;
327     Объявляет — FMaterialShaderTypes ShaderTypes;
328     Вызывает ShaderTypes.AddShaderType<TMobileBasePassVS<TUniformLightMapPolicy<LMP_NO_LIGHTMAP>>>()
329     Вызывает ShaderTypes.AddShaderType<TMobileBasePassPS<TUniformLightMapPolicy<LMP_NO_LIGHTMAP>, LOCAL_LIGHTS_DISABLED>>()
330     Объявляет — FMaterialShaders Shaders;
331     Если (!Material.TryGetShaders(ShaderTypes, VertexFactory->GetType(), Shaders))
333       Возвращает false
336     Вызывает Shaders.TryGetVertexShader(PassShaders.VertexShader)
337     Вызывает Shaders.TryGetPixelShader(PassShaders.PixelShader)
339     Объявляет — FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(PassShaders.VertexShader, PassShaders.PixelShader);
341     Объявляет — TMobileBasePassShaderElementData<FUniformLightMapPolicy> ShaderElementData(MeshBatch.LCI, false);
342     Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
344     Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, Material, PassDrawRenderState, PassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
360   Возвращает true
363 Возвращает false
```

<a id="sym-1548181"></a>

## CreateWaterInfoTexturePassMeshProcessor

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 366 · function

```
FMeshPassProcessor * CreateWaterInfoTexturePassMeshProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 366–369

```
368 Возвращает new FWaterInfoTexturePassMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext, false)
```

<a id="sym-1548182"></a>

## CreateWaterInfoTexturePassMeshProcessorMobile

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 371 · function

```
FMeshPassProcessor * CreateWaterInfoTexturePassMeshProcessorMobile(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 371–374

```
373 Возвращает new FWaterInfoTexturePassMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext, true)
```

<a id="sym-1548183"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 376 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(WaterInfoTexturePass,CreateWaterInfoTexturePassMeshProcessor,EShadingPath::Deferred,EMeshPass::WaterInfoTexturePass,EMeshPassFlags::CachedMeshCommands)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1548184"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 377 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(MobileWaterInfoTexturePass,CreateWaterInfoTexturePassMeshProcessorMobile,EShadingPath::Mobile,EMeshPass::WaterInfoTexturePass,EMeshPassFlags::CachedMeshCommands)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1548185"></a>

## FWaterInfoTextureDepthPassMeshProcessor::FWaterInfoTextureDepthPassMeshProcessor

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 388 · prototype

```
FWaterInfoTextureDepthPassMeshProcessor::FWaterInfoTextureDepthPassMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548191)

<a id="sym-1548186"></a>

## FWaterInfoTextureDepthPassMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 390 · prototype

```
void FWaterInfoTextureDepthPassMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548192)

<a id="sym-1548187"></a>

## FWaterInfoTextureDepthPassMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 391 · prototype

```
void FWaterInfoTextureDepthPassMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548195)

<a id="sym-1548188"></a>

## FWaterInfoTextureDepthPassMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 394 · prototype

```
bool FWaterInfoTextureDepthPassMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548193)

<a id="sym-1548189"></a>

## FWaterInfoTextureDepthPassMeshProcessor::Process

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 403 · prototype

```
bool FWaterInfoTextureDepthPassMeshProcessor::Process(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548194)

<a id="sym-1548190"></a>

## FWaterInfoTextureDepthPassMeshProcessor::CollectPSOInitializersInternal

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 414 · prototype

```
void FWaterInfoTextureDepthPassMeshProcessor::CollectPSOInitializersInternal(const FSceneTexturesConfig & SceneTexturesConfig,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548196)

<a id="sym-1548191"></a>

## FWaterInfoTextureDepthPassMeshProcessor::FWaterInfoTextureDepthPassMeshProcessor

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 426 · function

```
FWaterInfoTextureDepthPassMeshProcessor::FWaterInfoTextureDepthPassMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 426–432

```
427 Инициализирует — : FMeshPassProcessor(EMeshPass::WaterInfoTextureDepthPass, Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext)
429 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendState<CW_NONE>::GetRHI())
430 Вызывает PassDrawRenderState.SetDepthStencilAccess(FExclusiveDepthStencil::DepthWrite_StencilNop)
431 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
```

<a id="sym-1548192"></a>

## FWaterInfoTextureDepthPassMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 434 · function

```
void FWaterInfoTextureDepthPassMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 434–450

```
436 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
437 Цикл с условием — while (MaterialRenderProxy)
439   Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
440   Если (Material)
442     Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material))
444       Выходит из ближайшего цикла или switch — break;
448   Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1548193"></a>

## FWaterInfoTextureDepthPassMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 452 · function

```
bool FWaterInfoTextureDepthPassMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

AST · строки 452–497

```
460 Если (MeshBatch.bUseForWaterInfoTextureDepth && Material.GetMaterialDomain() == MD_Surface && !IsTranslucentBlendMode(Material))
463   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
464   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
465   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
466   Объявляет — const bool bVFTypeSupportsNullPixelShader = MeshBatch.VertexFactory->SupportsNullPixelShader();
467   Объявляет — const bool bEvaluateWPO = Material.MaterialModifiesMeshPosition_RenderThread() && (!ShouldOptimizedWPOAffectNonNaniteShaderSelection() || PrimitiveSceneProxy->EvaluateWorldPositionOffset());
469   Если (IsOpaqueBlendMode(Material) && MeshBatch.VertexFactory->SupportsPositionOnlyStream() && !bEvaluateWPO && Material.WritesEveryPixel(false, bVFTypeSupportsNullPixelShader))
474     Объявляет — const FMaterialRenderProxy& DefaultProxy = *UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy();
475     Объявляет — const FMaterial& DefaultMaterial = *DefaultProxy.GetMaterialNoFallback(FeatureLevel);
476     Возвращает Process<true>(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, DefaultProxy, DefaultMaterial, MeshFillMode, MeshCullMode)
478   Иначе
480     Объявляет — const bool bMaterialMasked = !Material.WritesEveryPixel(false, bVFTypeSupportsNullPixelShader);
481     Объявляет — const FMaterialRenderProxy* EffectiveMaterialRenderProxy = &MaterialRenderProxy;
482     Объявляет — const FMaterial* EffectiveMaterial = &Material;
484     Если (!bMaterialMasked && !bEvaluateWPO)
487       Записывает в EffectiveMaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
488       Записывает в EffectiveMaterial значение EffectiveMaterialRenderProxy->GetMaterialNoFallback(FeatureLevel)
489       Вызывает check(EffectiveMaterial)
492     Возвращает Process<false>(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *EffectiveMaterialRenderProxy, *EffectiveMaterial, MeshFillMode, MeshCullMode)
496 Возвращает true
```

<a id="sym-1548194"></a>

## FWaterInfoTextureDepthPassMeshProcessor::Process

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 500 · function

```
bool FWaterInfoTextureDepthPassMeshProcessor::Process(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 500–546

```
510 Объявляет — TMeshProcessorShaders<TDepthOnlyVS<bPositionOnly>, FDepthOnlyPS> DepthPassShaders;
511 Объявляет — FShaderPipelineRef ShaderPipeline;
513 Если (!GetDepthPassShaders<bPositionOnly>( MaterialResource, MeshBatch.VertexFactory->GetType(), FeatureLevel, MaterialResource.MaterialUsesPixelDepthOffset_GameThread(), DepthPassShaders.VertexShader, DepthPassShaders.PixelShader, ShaderPipeline))
522   Возвращает false
525 Объявляет — FMeshMaterialShaderElementData ShaderElementData;
526 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, true)
528 Объявляет — const bool bIsMasked = IsMaskedBlendMode(MaterialResource);
529 Объявляет — FMeshDrawCommandSortKey SortKey = CalculateDepthPassMeshStaticSortKey(bIsMasked, DepthPassShaders.VertexShader.GetShader(), DepthPassShaders.PixelShader.GetShader());
531 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, PassDrawRenderState, DepthPassShaders, MeshFillMode, MeshCullMode, SortKey, bPositionOnly ? EMeshPassFeatures::PositionOnly : EMeshPassFeatures::Default, ShaderElementData)
545 Возвращает true
```

<a id="sym-1548195"></a>

## FWaterInfoTextureDepthPassMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 548 · function

```
void FWaterInfoTextureDepthPassMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 548–593

```
551 Если (!UPSOPrecacheSettingsManager::GetSettings().bWaterInfoDepth)
553   Завершает вызов без значения
557 Если (Material.GetMaterialDomain() == MD_Surface && !IsTranslucentBlendMode(Material))
560   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(PreCacheParams);
561   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
562   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
563   Объявляет — const bool bSupportPositionOnlyStream = VertexFactoryData.VertexFactoryType->SupportsPositionOnly();
564   Объявляет — const bool bVFTypeSupportsNullPixelShader = VertexFactoryData.VertexFactoryType->SupportsNullPixelShader();
566   Если (IsOpaqueBlendMode(Material) && bSupportPositionOnlyStream && !Material.MaterialModifiesMeshPosition_GameThread() && Material.WritesEveryPixel(false, bVFTypeSupportsNullPixelShader))
571     Объявляет — EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
572     Объявляет — const FMaterial* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface)->GetMaterialResource(SceneTexturesConfig.ShaderPlatform, ActiveQualityLevel);
573     Вызывает check(DefaultMaterial)
575     Вызывает CollectPSOInitializersInternal<true>(SceneTexturesConfig, VertexFactoryData, *DefaultMaterial, MeshFillMode, MeshCullMode, PreCacheParams, PSOInitializers)
577   Иначе
579     Объявляет — const bool bMaterialMasked = !Material.WritesEveryPixel(false, bVFTypeSupportsNullPixelShader);
580     Объявляет — const FMaterial* EffectiveMaterial = &Material;
582     Если (!bMaterialMasked && !Material.MaterialModifiesMeshPosition_GameThread())
585       Объявляет — EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
586       Записывает в EffectiveMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)->GetMaterialResource(SceneTexturesConfig.ShaderPlatform, ActiveQualityLevel)
587       Вызывает check(EffectiveMaterial)
590     Вызывает CollectPSOInitializersInternal<false>(SceneTexturesConfig, VertexFactoryData, *EffectiveMaterial, MeshFillMode, MeshCullMode, PreCacheParams, PSOInitializers)
```

<a id="sym-1548196"></a>

## FWaterInfoTextureDepthPassMeshProcessor::CollectPSOInitializersInternal

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 596 · function

```
void FWaterInfoTextureDepthPassMeshProcessor::CollectPSOInitializersInternal(const FSceneTexturesConfig & SceneTexturesConfig,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 596–637

```
605 Объявляет — TMeshProcessorShaders<TDepthOnlyVS<bPositionOnly>, FDepthOnlyPS> DepthPassShaders;
606 Объявляет — FShaderPipelineRef ShaderPipeline;
608 Если (!GetDepthPassShaders<bPositionOnly>( MaterialResource, VertexFactoryData.VertexFactoryType, FeatureLevel, MaterialResource.MaterialUsesPixelDepthOffset_GameThread(), DepthPassShaders.VertexShader, DepthPassShaders.PixelShader, ShaderPipeline))
617   Завершает вызов без значения
620 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
621 Записывает в RenderTargetsInfo.NumSamples значение 1
622 Вызывает SetupDepthStencilInfo(PF_DepthStencil, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop, RenderTargetsInfo)
625 Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, MaterialResource, PassDrawRenderState, RenderTargetsInfo, DepthPassShaders, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, bPositionOnly ? EMeshPassFeatures::PositionOnly : EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
```

<a id="sym-1548197"></a>

## CreateWaterInfoTextureDepthPassMeshProcessor

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 639 · function

```
FMeshPassProcessor * CreateWaterInfoTextureDepthPassMeshProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 639–642

```
641 Возвращает new FWaterInfoTextureDepthPassMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext)
```

<a id="sym-1548198"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 644 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(WaterInfoTextureDepthPass,CreateWaterInfoTextureDepthPassMeshProcessor,EShadingPath::Deferred,EMeshPass::WaterInfoTextureDepthPass,EMeshPassFlags::CachedMeshCommands)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1548199"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 645 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(MobileWaterInfoTextureDepthPass,CreateWaterInfoTextureDepthPassMeshProcessor,EShadingPath::Mobile,EMeshPass::WaterInfoTextureDepthPass,EMeshPassFlags::CachedMeshCommands)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1548200"></a>

## FWaterInfoTextureDraws::FWaterInfoTextureDraws

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 673 · prototype

```
FWaterInfoTextureDraws::FWaterInfoTextureDraws()
```

Явное объявление · строки 673–673

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548201"></a>

## FWaterInfoTextureDraws::FWaterInfoTextureDraws

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 674 · function

```
FWaterInfoTextureDraws::FWaterInfoTextureDraws(EMeshPass::Type InMeshPass,const TSet<FPrimitiveComponentId> * InComponentIDsToDraw,uint32 InPrimitiveInstanceIndex)
```

AST · строки 674–676

```
675 Инициализирует — : MeshPass(InMeshPass), ComponentIDsToDraw(InComponentIDsToDraw), PrimitiveInstanceIndex(InPrimitiveInstanceIndex)
676 Пустое тело функции.
```

<a id="sym-1548202"></a>

## AddWaterInfoTextureDraws

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 679 · function

```
void AddWaterInfoTextureDraws(const FScene * Scene,const TArrayView<FWaterInfoTextureDraws> & PassDrawLists)
```

AST · строки 679–782

```
681 Объявляет — const int32 NumDrawLists = PassDrawLists.Num();
682 Объявляет — TArray<uint32, TInlineAllocator<3>> MaxVisibleMeshDrawCommands;
683 Вызывает MaxVisibleMeshDrawCommands.SetNum(NumDrawLists)
686 Перебор — for (const FPrimitiveSceneInfo* PrimitiveSceneInfo : Scene->Primitives)
688   Если (PrimitiveSceneInfo && !PrimitiveSceneInfo->Proxy->IsNaniteMesh())
690     Цикл — for (int32 DrawListIdx = 0; DrawListIdx < NumDrawLists; ++DrawListIdx)
692       Если (PassDrawLists[DrawListIdx].ComponentIDsToDraw->Contains(PrimitiveSceneInfo->PrimitiveComponentId))
694         Обновляет MaxVisibleMeshDrawCommands[DrawListIdx] операцией += с PrimitiveSceneInfo->StaticMeshRelevances.Num()
700 Цикл — for (int32 DrawListIdx = 0; DrawListIdx < NumDrawLists; ++DrawListIdx)
702   Вызывает PassDrawLists[DrawListIdx].InstanceRuns.Reserve(2 * MaxVisibleMeshDrawCommands[DrawListIdx])
706 Перебор — for (const FPrimitiveSceneInfo* PrimitiveSceneInfo : Scene->Primitives)
708   Если (PrimitiveSceneInfo && !PrimitiveSceneInfo->Proxy->IsNaniteMesh())
710     Цикл — for (int32 DrawListIdx = 0; DrawListIdx < NumDrawLists; ++DrawListIdx)
712       Объявляет — const EWaterInfoTextureMeshPass PassType = static_cast<EWaterInfoTextureMeshPass>(DrawListIdx);
713       Объявляет — FWaterInfoTextureDraws& Draws = PassDrawLists[DrawListIdx];
714       Если (Draws.ComponentIDsToDraw->Contains(PrimitiveSceneInfo->PrimitiveComponentId))
716         Объявляет — FMeshDrawCommandPrimitiveIdInfo IdInfo(PrimitiveSceneInfo->GetMDCIdInfo());
718         Цикл — for (int32 MeshIndex = 0; MeshIndex < PrimitiveSceneInfo->StaticMeshRelevances.Num(); MeshIndex++)
720           Объявляет — const FStaticMeshBatchRelevance& StaticMeshRelevance = PrimitiveSceneInfo->StaticMeshRelevances[MeshIndex];
721           Объявляет — const FStaticMeshBatch& StaticMesh = PrimitiveSceneInfo->StaticMeshes[MeshIndex];
723           Объявляет — const bool bUseInDepthPass = (PassType == EWaterInfoTextureMeshPass::TerrainDepth || PassType == EWaterInfoTextureMeshPass::DilatedWaterBodyDepth) && StaticMeshRelevance.bUseForWaterInfoTextureDepth;
724           Объявляет — const bool bUseInColorPass = (PassType == EWaterInfoTextureMeshPass::WaterBody) && StaticMeshRelevance.bUseForMaterial;
726           Если ((bUseInDepthPass || bUseInColorPass) && StaticMeshRelevance.GetLODIndex() == 0)
728             Объявляет — const int32 StaticMeshCommandInfoIndex = StaticMeshRelevance.GetStaticMeshCommandInfoIndex(Draws.MeshPass);
729             Если (StaticMeshCommandInfoIndex >= 0)
731               Объявляет — const FCachedMeshDrawCommandInfo& CachedMeshDrawCommand = PrimitiveSceneInfo->StaticMeshCommandInfos[StaticMeshCommandInfoIndex];
732               Объявляет — const FCachedPassMeshDrawList& SceneDrawList = Scene->CachedDrawLists[Draws.MeshPass];
734               Объявляет — const FMeshDrawCommand* MeshDrawCommand = nullptr;
735               Если (CachedMeshDrawCommand.StateBucketId >= 0)
737                 Записывает в MeshDrawCommand значение &Scene->CachedMeshDrawCommandStateBuckets[Draws.MeshPass].GetByElementId(CachedMeshDrawCommand.StateBucketId).Key
739               Иначе
741                 Записывает в MeshDrawCommand значение &SceneDrawList.MeshDrawCommands[CachedMeshDrawCommand.CommandIndex]
744               Объявляет — const uint32* InstanceRunArray = nullptr;
745               Объявляет — uint32 NumInstanceRuns = 0;
747               Если (MeshDrawCommand->NumInstances > 1 && Draws.PrimitiveInstanceIndex >= 0)
751                 Вызывает ensure(Draws.InstanceRuns.Num() + 2 <= Draws.InstanceRuns.Max())
752                 Записывает в InstanceRunArray значение Draws.InstanceRuns.GetData() + Draws.InstanceRuns.Num()
753                 Записывает в NumInstanceRuns значение 1
755                 Вызывает Draws.InstanceRuns.Add(Draws.PrimitiveInstanceIndex)
756                 Вызывает Draws.InstanceRuns.Add(Draws.PrimitiveInstanceIndex)
759               Объявляет — FVisibleMeshDrawCommand NewVisibleMeshDrawCommand;
761               Вызывает NewVisibleMeshDrawCommand.Setup( MeshDrawCommand, IdInfo, CachedMeshDrawCommand.StateBucketId, CachedMeshDrawCommand.MeshFillMode, CachedMeshDrawCommand.MeshCullMode, CachedMeshDrawCommand.Flags, CachedMeshDrawCommand.SortKey, CachedMeshDrawCommand.CullingPayload, EMeshDrawCommandCullingPayloadFlags::NoScreenSizeCull, InstanceRunArray, NumInstanceRuns)
774               Вызывает Draws.VisibleMeshCommands.Add(NewVisibleMeshDrawCommand)
```

<a id="sym-1548203"></a>

## RenderWaterInfoTexture

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 784 · function

```
void RenderWaterInfoTexture(FRDGBuilder & GraphBuilder,FSceneRenderer & SceneRenderer,const FScene * Scene)
```

AST · строки 784–1051

```
790 Объявляет — bool bAnyWaterInfoTextureUpdates = false;
791 Перебор — for (const FViewInfo& View : SceneRenderer.Views)
793   Записывает в bAnyWaterInfoTextureUpdates значение bAnyWaterInfoTextureUpdates || !View.WaterInfoTextureRenderingParams.IsEmpty()
796 Если (!bAnyWaterInfoTextureUpdates)
798   Завершает вызов без значения
801 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaterInfo::RenderWaterInfoTexture)
802 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, WaterInfoTexture, "WaterInfoTexture")
804 Объявляет — int32 RenderCaptureNextWaterInfoDraws = CVarRenderCaptureNextWaterInfoDraws.GetValueOnRenderThread();
805 Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture((RenderCaptureNextWaterInfoDraws != 0), GraphBuilder, TEXT("RenderWaterInfo"));
806 Если (RenderCaptureNextWaterInfoDraws != 0)
808   Записывает в RenderCaptureNextWaterInfoDraws значение FMath::Max(0, RenderCaptureNextWaterInfoDraws - 1)
809   Вызывает CVarRenderCaptureNextWaterInfoDraws->SetWithCurrentPriority(RenderCaptureNextWaterInfoDraws)
813 Объявляет — TArray<FRDGViewableResource*, TInlineAllocator<4>> OutputTextures;
816 Перебор — for (const FViewInfo& View : SceneRenderer.Views)
818   Перебор — for (const FViewInfo::FWaterInfoTextureRenderingParams& RenderingParams : View.WaterInfoTextureRenderingParams)
820     Объявляет — const FIntPoint TextureSize = RenderingParams.RenderTarget->GetSizeXY();
821     Объявляет — const FIntRect Viewport(0, 0, TextureSize.X, TextureSize.Y);
823     Объявляет — FViewInfo& WaterView = *View.CreateSnapshot();
825     Записывает в WaterView.ViewState значение nullptr
826     Записывает в WaterView.DynamicPrimitiveCollector значение FGPUScenePrimitiveCollector(&SceneRenderer.GetGPUSceneDynamicContext())
827     Записывает в WaterView.StereoPass значение EStereoscopicPass::eSSP_FULL
828     Записывает в WaterView.DrawDynamicFlags значение EDrawDynamicFlags::ForceLowestLOD
829     Записывает в WaterView.MaterialTextureMipBias значение 0
830     Записывает в WaterView.PreExposure значение 1.0f
831     Записывает в WaterView.ViewRect значение Viewport
833     Записывает в WaterView.CachedViewUniformShaderParameters значение MakeUnique<FViewUniformShaderParameters>()
834     Объявляет — FBox VolumeBounds[TVC_MAX];
835     Вызывает WaterView.SetupUniformBufferParameters(VolumeBounds, TVC_MAX, *WaterView.CachedViewUniformShaderParameters)
837     Вызывает WaterView.UpdateProjectionMatrix(RenderingParams.ProjectionMatrix)
839     Объявляет — FViewMatrices::FMinimalInitializer Initializer;
840     Записывает в Initializer.ViewRotationMatrix значение RenderingParams.ViewRotationMatrix
841     Записывает в Initializer.ViewOrigin значение RenderingParams.ViewLocation
842     Записывает в Initializer.ProjectionMatrix значение RenderingParams.ProjectionMatrix
843     Записывает в Initializer.ConstrainedViewRect значение Viewport
844     Записывает в WaterView.ViewMatrices значение FViewMatrices(Initializer)
846     Вызывает WaterView.SetupCommonViewUniformBufferParameters( *WaterView.CachedViewUniformShaderParameters, TextureSize, 1, Initializer.ConstrainedViewRect, WaterView.ViewMatrices, WaterView.ViewMatrices)
854     Вызывает WaterView.CreateViewUniformBuffers(*WaterView.CachedViewUniformShaderParameters)
857     Объявляет — const FTextureRHIRef OutputRenderTarget = RenderingParams.RenderTarget->GetRenderTargetTexture();
858     Объявляет — FRDGTexture* OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputRenderTarget, TEXT("WaterInfo.OutputTexture")));
859     Вызывает GraphBuilder.UseInternalAccessMode(OutputTexture)
861     Объявляет — FRDGTextureDesc TerrainDepthBufferDesc = FRDGTextureDesc::Create2D(TextureSize, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
862     Объявляет — FRDGTexture* TerrainDepthBuffer = GraphBuilder.CreateTexture(TerrainDepthBufferDesc, TEXT("WaterInfo.TerrainDepthTexture"));
864     Объявляет — FRDGTextureDesc WaterInfoTextureDesc = FRDGTextureDesc::Create2D(TextureSize, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
865     Объявляет — FRDGTexture* WaterInfoColorTexture = GraphBuilder.CreateTexture(WaterInfoTextureDesc, TEXT("WaterInfo.ColorTexture"));
867     Объявляет — FRDGTextureDesc WaterInfoDepthBufferDesc = FRDGTextureDesc::Create2D(TextureSize, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
868     Объявляет — FRDGTexture* WaterInfoDepthBuffer = GraphBuilder.CreateTexture(WaterInfoDepthBufferDesc, TEXT("WaterInfo.DepthTexture"));
870     Объявляет — FRDGTextureDesc DilatedDepthBufferDesc = FRDGTextureDesc::Create2D(TextureSize, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
871     Объявляет — FRDGTexture* DilatedDepthBuffer = GraphBuilder.CreateTexture(DilatedDepthBufferDesc, TEXT("WaterInfo.DilatedDepthTexture"));
873     Объявляет — FRDGTextureDesc MergedTextureDesc = FRDGTextureDesc::Create2D(TextureSize, OutputTexture->Desc.Format, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
874     Объявляет — FRDGTexture* MergedTexture = GraphBuilder.CreateTexture(MergedTextureDesc, TEXT("WaterInfo.MergedTexture"));
876     Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(WaterView.GetFeatureLevel());
878     Объявляет — TStaticArray<FWaterInfoTextureDraws, static_cast<int32>(EWaterInfoTextureMeshPass::Num)> PassDraws;
879     Записывает в PassDraws[static_cast<int32>(EWaterInfoTextureMeshPass::TerrainDepth)] значение FWaterInfoTextureDraws(EMeshPass::WaterInfoTextureDepthPass, &RenderingParams.TerrainComponentIds, 0)
880     Записывает в PassDraws[static_cast<int32>(EWaterInfoTextureMeshPass::DilatedWaterBodyDepth)] значение FWaterInfoTextureDraws(EMeshPass::WaterInfoTextureDepthPass, &RenderingParams.DilatedWaterBodyComponentIds, 0)
881     Записывает в PassDraws[static_cast<int32>(EWaterInfoTextureMeshPass::WaterBody)] значение FWaterInfoTextureDraws(EMeshPass::WaterInfoTexturePass, &RenderingParams.WaterBodyComponentIds, 0)
883     Вызывает AddWaterInfoTextureDraws(Scene, PassDraws)
886     Цикл — for (int32 PassIdx = 0; PassIdx < 3; ++PassIdx)
888       Если (Scene->GPUScene.IsEnabled())
890         Объявляет — int32 MaxInstances = 0;
891         Объявляет — int32 VisibleMeshDrawCommandsNum = 0;
892         Объявляет — int32 NewPassVisibleMeshDrawCommandsNum = 0;
894         Записывает в PassDraws[PassIdx].InstanceCullingContext значение GraphBuilder.AllocObject<FInstanceCullingContext>(TEXT("WaterInfoTexture"), WaterView.GetShaderPlatform(), nullptr, TArrayView<const int32>(&WaterView.SceneRendererPrimaryViewId, 1), nullptr)
896         Вызывает PassDraws[PassIdx].InstanceCullingContext->SetupDrawCommands(PassDraws[PassIdx].VisibleMeshCommands, false, Scene, MaxInstances, VisibleMeshDrawCommandsNum, NewPassVisibleMeshDrawCommandsNum)
898         Вызывает ensure(VisibleMeshDrawCommandsNum == PassDraws[PassIdx].VisibleMeshCommands.Num())
900         Вызывает PassDraws[PassIdx].InstanceCullingContext->BuildRenderingCommands(GraphBuilder, Scene->GPUScene, WaterView.DynamicPrimitiveCollector.GetInstanceSceneDataOffset(), WaterView.DynamicPrimitiveCollector.NumInstances(), PassDraws[PassIdx].InstanceCullingResult)
903       Записывает в PassDraws[PassIdx].InstanceCullingResult.Parameters.Scene значение SceneRenderer.GetSceneUniforms().GetBuffer(GraphBuilder)
907     Цикл — for (uint32 PassIndex = 0; PassIndex < static_cast<int32>(EWaterInfoTextureMeshPass::Num); ++PassIndex)
909       Объявляет — const EWaterInfoTextureMeshPass PassType = static_cast<EWaterInfoTextureMeshPass>(PassIndex);
912       Если (PassType == EWaterInfoTextureMeshPass::TerrainDepth || PassType == EWaterInfoTextureMeshPass::DilatedWaterBodyDepth)
914         Объявляет — const bool bIsTerrainDepthPass = PassType == EWaterInfoTextureMeshPass::TerrainDepth;
915         Объявляет — FWaterInfoTextureDepthPassParameters* PassParameters = GraphBuilder.AllocParameters<FWaterInfoTextureDepthPassParameters>();
916         Записывает в PassParameters->View значение WaterView.GetShaderParameters()
917         Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(bIsTerrainDepthPass ? TerrainDepthBuffer : DilatedDepthBuffer, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop)
918         Вызывает PassDraws[PassIndex].InstanceCullingResult.GetDrawParameters(PassParameters->InstanceCullingDrawParams)
920         Вызывает GraphBuilder.AddPass( bIsTerrainDepthPass ? RDG_EVENT_NAME("WaterInfoTexture(Terrain)") : RDG_EVENT_NAME("WaterInfoTexture(DilatedWaterBodies)"), PassParameters, ERDGPassFlags::Raster, [MeshDrawCmds = MoveTemp(PassDraws[PassIndex].VisibleMeshCommands), Scene = Scene, Viewport, PassParameters, InstanceCullingContext = PassDraws[PassIndex].InstanceCullingContext](FRHICommandList& RHICmdList) { QUICK_SCOPE_CYCLE_COUNTER(MeshPass); RHICmdList.SetViewport(Viewport.Min.X, Viewport.Min.Y, 0.0f, Viewport.Max.X, Viewport.Max.Y, 1.0f); FGraphicsMinimalPipelineStateSet PipelineStateSet; if (Scene->GPUScene.IsEnabled()) { InstanceCullingContext->SubmitDrawCommands(MeshDrawCmds, PipelineStateSet, GetMeshDrawCommandOverrideArgs(PassParameters->InstanceCullingDrawParams), 0, MeshDrawCmds.Num(), 1, RHICmdList); } else { FMeshDrawCommandSceneArgs SceneArgs; SubmitMeshDrawCommandsRange(MeshDrawCmds, PipelineStateSet, SceneArgs, FInstanceCullingContext::GetInstanceIdBufferStride(Scene->GetShaderPlatform()), false, 0, MeshDrawCmds.Num(), 1, RHICmdList); } })
942       Иначе
942         Если (PassType == EWaterInfoTextureMeshPass::WaterBody)
944           Объявляет — FWaterInfoTexturePassParameters* PassParameters = GraphBuilder.AllocParameters<FWaterInfoTexturePassParameters>();
945           Записывает в PassParameters->View значение WaterView.GetShaderParameters()
946           Записывает в PassParameters->RenderTargets значение GetRenderTargetBindings(ERenderTargetLoadAction::EClear, MakeArrayView(&WaterInfoColorTexture, 1))
947           Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(WaterInfoDepthBuffer, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop)
948           Вызывает PassDraws[PassIndex].InstanceCullingResult.GetDrawParameters(PassParameters->InstanceCullingDrawParams)
950           Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("WaterInfoTexture(WaterBodies)"), PassParameters, ERDGPassFlags::Raster, [MeshDrawCmds = MoveTemp(PassDraws[PassIndex].VisibleMeshCommands), Scene = Scene, Viewport, PassParameters, InstanceCullingContext = PassDraws[PassIndex].InstanceCullingContext](FRHICommandList& RHICmdList) { QUICK_SCOPE_CYCLE_COUNTER(MeshPass); RHICmdList.SetViewport(Viewport.Min.X, Viewport.Min.Y, 0.0f, Viewport.Max.X, Viewport.Max.Y, 1.0f); FGraphicsMinimalPipelineStateSet PipelineStateSet; if (Scene->GPUScene.IsEnabled()) { InstanceCullingContext->SubmitDrawCommands(MeshDrawCmds, PipelineStateSet, GetMeshDrawCommandOverrideArgs(PassParameters->InstanceCullingDrawParams), 0, MeshDrawCmds.Num(), 1, RHICmdList); } else { FMeshDrawCommandSceneArgs SceneArgs; SubmitMeshDrawCommandsRange(MeshDrawCmds, PipelineStateSet, SceneArgs, FInstanceCullingContext::GetInstanceIdBufferStride(Scene->GetShaderPlatform()), false, 0, MeshDrawCmds.Num(), 1, RHICmdList); } })
977     Объявляет — FWaterInfoTextureMergePS::FPermutationDomain PixelPermutationVector;
980     Вызывает PixelPermutationVector.Set<FWaterInfoTextureMergePS::FEnable128BitRT>(OutputTexture->Desc.Format == PF_A32B32G32R32F)
981     Объявляет — TShaderMapRef<FWaterInfoTextureMergePS> PixelShader(ShaderMap, PixelPermutationVector);
983     Объявляет — FWaterInfoTextureMergePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterInfoTextureMergePS::FParameters>();
984     Записывает в PassParameters->View значение WaterView.GetShaderParameters()
985     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(MergedTexture, ERenderTargetLoadAction::ENoAction)
986     Записывает в PassParameters->SceneTextures значение GetSceneTextureShaderParameters(WaterView)
987     Записывает в PassParameters->GroundDepthTexture значение TerrainDepthBuffer
988     Записывает в PassParameters->GroundDepthTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
989     Записывает в PassParameters->WaterBodyTexture значение WaterInfoColorTexture
990     Записывает в PassParameters->WaterBodyTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
991     Записывает в PassParameters->WaterBodyDepthTexture значение WaterInfoDepthBuffer
992     Записывает в PassParameters->WaterBodyDepthTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
993     Записывает в PassParameters->DilatedWaterBodyDepthTexture значение DilatedDepthBuffer
994     Записывает в PassParameters->DilatedWaterBodyDepthTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
995     Записывает в PassParameters->CaptureZ значение RenderingParams.CaptureZ
996     Записывает в PassParameters->WaterHeightExtents значение RenderingParams.WaterHeightExtents
997     Записывает в PassParameters->GroundZMin значение RenderingParams.GroundZMin
998     Записывает в PassParameters->DilationOverwriteMinimumDistance значение CVarWaterInfoDilationOverwriteMinimumDistance.GetValueOnRenderThread()
999     Записывает в PassParameters->UndergroundDilationDepthOffset значение CVarWaterInfoUndergroundDilationDepthOffset.GetValueOnRenderThread()
1001     Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("WaterInfoTextureMerge"), PixelShader, PassParameters, Viewport)
1012     Объявляет — FWaterInfoTextureBlurPS::FPermutationDomain PixelPermutationVector;
1015     Вызывает PixelPermutationVector.Set<FWaterInfoTextureBlurPS::FEnable128BitRT>(OutputTexture->Desc.Format == PF_A32B32G32R32F)
1016     Объявляет — TShaderMapRef<FWaterInfoTextureBlurPS> PixelShader(ShaderMap, PixelPermutationVector);
1018     Объявляет — FWaterInfoTextureBlurPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterInfoTextureBlurPS::FParameters>();
1019     Записывает в PassParameters->View значение WaterView.GetShaderParameters()
1020     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ENoAction, 0, RenderingParams.RenderTargetArrayLayer)
1021     Записывает в PassParameters->SceneTextures значение GetSceneTextureShaderParameters(WaterView)
1022     Записывает в PassParameters->WaterInfoTexture значение MergedTexture
1023     Записывает в PassParameters->WaterZMin значение RenderingParams.WaterHeightExtents.X
1024     Записывает в PassParameters->WaterZMax значение RenderingParams.WaterHeightExtents.Y
1025     Записывает в PassParameters->GroundZMin значение RenderingParams.GroundZMin
1026     Записывает в PassParameters->CaptureZ значение RenderingParams.CaptureZ
1027     Записывает в PassParameters->BlurRadius значение RenderingParams.VelocityBlurRadius
1029     Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("WaterInfoTextureBlur"), PixelShader, PassParameters, Viewport)
1039     Вызывает OutputTextures.AddUnique(OutputTexture)
1044 Вызывает GraphBuilder.UseExternalAccessMode(OutputTextures, ERHIAccess::SRVMask)
1047 Перебор — for (FViewInfo& View : SceneRenderer.Views)
1049   Вызывает View.WaterInfoTextureRenderingParams.Reset()
```

<a id="sym-1548204"></a>

## RenderWaterInfoTexture::__anondcacfa970102

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 926 · function

```
RenderWaterInfoTexture::__anondcacfa970102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 926–940

```
924 Захват лямбды — [MeshDrawCmds = MoveTemp(PassDraws[PassIndex].VisibleMeshCommands), Scene = Scene, Viewport, PassParameters, InstanceCullingContext = PassDraws[PassIndex].InstanceCullingContext]
927 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MeshPass)
929 Вызывает RHICmdList.SetViewport(Viewport.Min.X, Viewport.Min.Y, 0.0f, Viewport.Max.X, Viewport.Max.Y, 1.0f)
930 Объявляет — FGraphicsMinimalPipelineStateSet PipelineStateSet;
931 Если (Scene->GPUScene.IsEnabled())
933   Вызывает InstanceCullingContext->SubmitDrawCommands(MeshDrawCmds, PipelineStateSet, GetMeshDrawCommandOverrideArgs(PassParameters->InstanceCullingDrawParams), 0, MeshDrawCmds.Num(), 1, RHICmdList)
935 Иначе
937   Объявляет — FMeshDrawCommandSceneArgs SceneArgs;
938   Вызывает SubmitMeshDrawCommandsRange(MeshDrawCmds, PipelineStateSet, SceneArgs, FInstanceCullingContext::GetInstanceIdBufferStride(Scene->GetShaderPlatform()), false, 0, MeshDrawCmds.Num(), 1, RHICmdList)
```

<a id="sym-1548205"></a>

## RenderWaterInfoTexture::__anondcacfa970202

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.cpp, строка 956 · function

```
RenderWaterInfoTexture::__anondcacfa970202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 956–970

```
954 Захват лямбды — [MeshDrawCmds = MoveTemp(PassDraws[PassIndex].VisibleMeshCommands), Scene = Scene, Viewport, PassParameters, InstanceCullingContext = PassDraws[PassIndex].InstanceCullingContext]
957 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MeshPass)
959 Вызывает RHICmdList.SetViewport(Viewport.Min.X, Viewport.Min.Y, 0.0f, Viewport.Max.X, Viewport.Max.Y, 1.0f)
960 Объявляет — FGraphicsMinimalPipelineStateSet PipelineStateSet;
961 Если (Scene->GPUScene.IsEnabled())
963   Вызывает InstanceCullingContext->SubmitDrawCommands(MeshDrawCmds, PipelineStateSet, GetMeshDrawCommandOverrideArgs(PassParameters->InstanceCullingDrawParams), 0, MeshDrawCmds.Num(), 1, RHICmdList)
965 Иначе
967   Объявляет — FMeshDrawCommandSceneArgs SceneArgs;
968   Вызывает SubmitMeshDrawCommandsRange(MeshDrawCmds, PipelineStateSet, SceneArgs, FInstanceCullingContext::GetInstanceIdBufferStride(Scene->GetShaderPlatform()), false, 0, MeshDrawCmds.Num(), 1, RHICmdList)
```

<a id="sym-1548206"></a>

## RenderWaterInfoTexture

Source/Runtime/Renderer/Private/WaterInfoTextureRendering.h, строка 10 · prototype

```
void RenderWaterInfoTexture(FRDGBuilder & GraphBuilder,FSceneRenderer & SceneRenderer,const FScene * Scene)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548203)

<a id="sym-1548207"></a>

## ResolveColorWideInternal2

Source/Runtime/Renderer/Private/WideCustomResolveShaders.cpp, строка 44 · function

```
void ResolveColorWideInternal2(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,const ERHIFeatureLevel::Type CurrentFeatureLevel,const FTextureRHIRef & SrcTexture,FRHIShaderResourceView * FmaskSRV,const FIntPoint & SrcOrigin,FRHIBuffer * DummyVB)
```

AST · строки 44–69

```
53 Объявляет — auto ShaderMap = GetGlobalShaderMap(CurrentFeatureLevel);
55 Объявляет — TShaderMapRef<FWideCustomResolveVS> VertexShader(ShaderMap);
56 Объявляет — TShaderMapRef<FWideCustomResolvePS<MSAA, Width, UseFMask>> PixelShader(ShaderMap);
58 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
59 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
60 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
61 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
63 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
65 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, SrcTexture, FmaskSRV, SrcOrigin)
67 Вызывает RHICmdList.SetStreamSource(0, DummyVB, 0)
68 Вызывает RHICmdList.DrawPrimitive(0, 1, 1)
```

<a id="sym-1548208"></a>

## ResolveColorWideInternal

Source/Runtime/Renderer/Private/WideCustomResolveShaders.cpp, строка 72 · function

```
void ResolveColorWideInternal(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,const ERHIFeatureLevel::Type CurrentFeatureLevel,const FTextureRHIRef & SrcTexture,FRHIShaderResourceView * FmaskSRV,const FIntPoint & SrcOrigin,int32 WideFilterWidth,FRHIBuffer * DummyVB)
```

AST · строки 72–89

```
82 Выбор ветви — switch (WideFilterWidth)
84   Ветка 0
84     Вызывает ResolveColorWideInternal2<0, MSAA, UseFMask>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, DummyVB)
84     Выходит из ближайшего цикла или switch — break;
85   Ветка 1
85     Вызывает ResolveColorWideInternal2<1, MSAA, UseFMask>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, DummyVB)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка 2
86     Вызывает ResolveColorWideInternal2<2, MSAA, UseFMask>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, DummyVB)
86     Выходит из ближайшего цикла или switch — break;
87   Ветка 3
87     Вызывает ResolveColorWideInternal2<3, MSAA, UseFMask>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, DummyVB)
87     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1548209"></a>

## ResolveFilterWide

Source/Runtime/Renderer/Private/WideCustomResolveShaders.cpp, строка 91 · function

```
void ResolveFilterWide(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,const ERHIFeatureLevel::Type CurrentFeatureLevel,const FTextureRHIRef & SrcTexture,FRHIShaderResourceView * FmaskSRV,const FIntPoint & SrcOrigin,int32 NumSamples,int32 WideFilterWidth,FRHIBuffer * DummyVB)
```

AST · строки 91–150

```
102 Если (FmaskSRV)
104   Если (NumSamples <= 1)
106     Вызывает ResolveColorWideInternal2<1, 0, true>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, DummyVB)
108   Иначе
108     Если (NumSamples == 2)
110       Вызывает ResolveColorWideInternal<2, true>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, WideFilterWidth, DummyVB)
112     Иначе
112       Если (NumSamples == 4)
114         Вызывает ResolveColorWideInternal<4, true>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, WideFilterWidth, DummyVB)
116       Иначе
116         Если (NumSamples == 8)
118           Вызывает ResolveColorWideInternal<8, true>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, WideFilterWidth, DummyVB)
120         Иначе
123           Вызывает check(0)
126 Иначе
128   Если (NumSamples <= 1)
130     Вызывает ResolveColorWideInternal2<1, 0, false>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, DummyVB)
132   Иначе
132     Если (NumSamples == 2)
134       Вызывает ResolveColorWideInternal<2, false>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, WideFilterWidth, DummyVB)
136     Иначе
136       Если (NumSamples == 4)
138         Вызывает ResolveColorWideInternal<4, false>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, WideFilterWidth, DummyVB)
140       Иначе
140         Если (NumSamples == 8)
142           Вызывает ResolveColorWideInternal<8, false>(RHICmdList, GraphicsPSOInit, CurrentFeatureLevel, SrcTexture, FmaskSRV, SrcOrigin, WideFilterWidth, DummyVB)
144         Иначе
147           Вызывает check(0)
```

<a id="sym-1548210"></a>

## FWideCustomResolveVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 14 · prototype

```
FWideCustomResolveVS::DECLARE_SHADER_TYPE(FWideCustomResolveVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548211"></a>

## FWideCustomResolveVS::FWideCustomResolveVS

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 16 · function

```
FWideCustomResolveVS::FWideCustomResolveVS()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1548212"></a>

## FWideCustomResolveVS::FWideCustomResolveVS

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 17 · function

```
FWideCustomResolveVS::FWideCustomResolveVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 17–20

```
18 Инициализирует — : FGlobalShader( Initializer )
19 Пустое тело функции.
```

<a id="sym-1548213"></a>

## FWideCustomResolveVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 22 · function

```
bool FWideCustomResolveVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1548214"></a>

## FWideCustomResolvePS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 31 · prototype

```
FWideCustomResolvePS::DECLARE_SHADER_TYPE(FWideCustomResolvePS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548215"></a>

## FWideCustomResolvePS::FWideCustomResolvePS

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 33 · function

```
FWideCustomResolvePS::FWideCustomResolvePS()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1548216"></a>

## FWideCustomResolvePS::FWideCustomResolvePS

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 34 · function

```
FWideCustomResolvePS::FWideCustomResolvePS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 34–46

```
35 Инициализирует — : FGlobalShader( Initializer )
37 Операция — static_assert(Width >= 0 && Width <= 3, "Invalid width");
38 Операция — static_assert(MSAASampleCount == 0 || MSAASampleCount == 2 || MSAASampleCount == 4 || MSAASampleCount == 8, "Invalid sample count");
40 Вызывает Tex.Bind(Initializer.ParameterMap, TEXT("Tex"), SPF_Mandatory)
41 Если (MSAASampleCount > 0)
43   Вызывает FMaskTex.Bind(Initializer.ParameterMap, TEXT("FMaskTex"), SPF_Optional)
45 Вызывает ResolveOrigin.Bind(Initializer.ParameterMap, TEXT("ResolveOrigin"))
```

<a id="sym-1548217"></a>

## FWideCustomResolvePS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 48 · function

```
bool FWideCustomResolvePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1548218"></a>

## FWideCustomResolvePS::SetParameters

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 53 · function

```
void FWideCustomResolvePS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHITexture * Texture2DMS,FRHIShaderResourceView * FmaskSRV,FIntPoint Origin)
```

AST · строки 53–61

```
55 Вызывает SetTextureParameter(BatchedParameters, Tex, Texture2DMS)
56 Если (MSAASampleCount > 0)
58   Вызывает SetSRVParameter(BatchedParameters, FMaskTex, FmaskSRV)
60 Вызывает SetShaderValue(BatchedParameters, ResolveOrigin, FVector2f(Origin))
```

<a id="sym-1548219"></a>

## FWideCustomResolvePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 63 · function

```
void FWideCustomResolvePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 63–69

```
65 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
66 Вызывает OutEnvironment.SetDefine(TEXT("WIDE_RESOLVE_WIDTH"), Width)
67 Вызывает OutEnvironment.SetDefine(TEXT("MSAA_SAMPLE_COUNT"), MSAASampleCount)
68 Вызывает OutEnvironment.SetDefine(TEXT("USE_FMASK"), UseFMask)
```

<a id="sym-1548220"></a>

## FWideCustomResolvePS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 72 · prototype

```
FWideCustomResolvePS::LAYOUT_FIELD(FShaderResourceParameter,Tex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548221"></a>

## FWideCustomResolvePS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 73 · prototype

```
FWideCustomResolvePS::LAYOUT_FIELD(FShaderResourceParameter,FMaskTex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548222"></a>

## FWideCustomResolvePS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 74 · prototype

```
FWideCustomResolvePS::LAYOUT_FIELD(FShaderParameter,ResolveOrigin)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548223"></a>

## ResolveFilterWide

Source/Runtime/Renderer/Private/WideCustomResolveShaders.h, строка 77 · prototype

```
void ResolveFilterWide(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,const ERHIFeatureLevel::Type CurrentFeatureLevel,const FTextureRHIRef & SrcTexture,FRHIShaderResourceView * FmaskSRV,const FIntPoint & SrcOrigin,int32 NumSamples,int32 WideFilterWidth,FRHIBuffer * DummyVB)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548209)

<a id="sym-1548224"></a>

## IComputeSystem::~IComputeSystem

Source/Runtime/Renderer/Public/ComputeSystemInterface.h, строка 21 · prototype

```
IComputeSystem::~IComputeSystem()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548225"></a>

## IComputeSystem::CreateWorkers

Source/Runtime/Renderer/Public/ComputeSystemInterface.h, строка 24 · prototype

```
void IComputeSystem::CreateWorkers(FSceneInterface const * InScene,TArray<IComputeTaskWorker * > & OutWorkers)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548226"></a>

## IComputeSystem::DestroyWorkers

Source/Runtime/Renderer/Public/ComputeSystemInterface.h, строка 27 · prototype

```
void IComputeSystem::DestroyWorkers(FSceneInterface const * InScene,TArray<IComputeTaskWorker * > & InOutWorkers)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548227"></a>

## ComputeSystemInterface::RegisterSystem

Source/Runtime/Renderer/Public/ComputeSystemInterface.h, строка 33 · prototype

```
void ComputeSystemInterface::RegisterSystem(IComputeSystem * InSystem)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528275)

Комментарий исходника

```
Register a system that can provide a compute work scheduler for every scene.
```

<a id="sym-1548228"></a>

## ComputeSystemInterface::UnregisterSystem

Source/Runtime/Renderer/Public/ComputeSystemInterface.h, строка 36 · prototype

```
void ComputeSystemInterface::UnregisterSystem(IComputeSystem * InSystem)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528276)

Комментарий исходника

```
Unregister a system that provides compute workers.
```

<a id="sym-1548229"></a>

## ComputeSystemInterface::CreateWorkers

Source/Runtime/Renderer/Public/ComputeSystemInterface.h, строка 39 · prototype

```
void ComputeSystemInterface::CreateWorkers(FSceneInterface const * InScene,TArray<IComputeTaskWorker * > & OutSchedulers)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528277)

Комментарий исходника

```
Create compute workers for all registered systems.
```

<a id="sym-1548230"></a>

## ComputeSystemInterface::DestroyWorkers

Source/Runtime/Renderer/Public/ComputeSystemInterface.h, строка 42 · prototype

```
void ComputeSystemInterface::DestroyWorkers(FSceneInterface const * InScene,TArray<IComputeTaskWorker * > & InOutSchedulers)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528278)

Комментарий исходника

```
Destroy compute workers from all registered systems.
```

<a id="sym-1548231"></a>

## UE::FXRenderingUtils::ConvertViewArray

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 40 · prototype

```
TConstStridedView<FSceneView> UE::FXRenderingUtils::ConvertViewArray(TConstArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529423)

<a id="sym-1548232"></a>

## UE::FXRenderingUtils::GetRawViewRectUnsafe

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 41 · prototype

```
FIntRect UE::FXRenderingUtils::GetRawViewRectUnsafe(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529424)

<a id="sym-1548233"></a>

## UE::FXRenderingUtils::CanMaterialRenderBeforeFXPostOpaque

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 43 · prototype

```
bool UE::FXRenderingUtils::CanMaterialRenderBeforeFXPostOpaque(const FSceneViewFamily & ViewFamily,const FPrimitiveSceneProxy & SceneProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529425)

<a id="sym-1548234"></a>

## UE::FXRenderingUtils::GetGlobalDistanceFieldParameterData

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 45 · prototype

```
const FGlobalDistanceFieldParameterData * UE::FXRenderingUtils::GetGlobalDistanceFieldParameterData(TConstStridedView<FSceneView> Views)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529426)

<a id="sym-1548235"></a>

## UE::FXRenderingUtils::GetSceneVelocityTexture

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 46 · prototype

```
FRDGTextureRef UE::FXRenderingUtils::GetSceneVelocityTexture(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529427)

<a id="sym-1548236"></a>

## UE::FXRenderingUtils::GetOrCreateSceneTextureUniformBuffer

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 48 · prototype

```
TRDGUniformBufferRef<FSceneTextureUniformParameters> UE::FXRenderingUtils::GetOrCreateSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,ERHIFeatureLevel::Type FeatureLevel,ESceneTextureSetupMode SetupMode=ESceneTextureSetupMode::All)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529428)

<a id="sym-1548237"></a>

## UE::FXRenderingUtils::GetOrCreateMobileSceneTextureUniformBuffer

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 54 · prototype

```
TRDGUniformBufferRef<FMobileSceneTextureUniformParameters> UE::FXRenderingUtils::GetOrCreateMobileSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,EMobileSceneTextureSetupMode SetupMode=EMobileSceneTextureSetupMode::All)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529429)

<a id="sym-1548238"></a>

## UE::FXRenderingUtils::GetSubstratePublicGlobalUniformBuffer

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 59 · prototype

```
TRDGUniformBufferRef<FSubstratePublicGlobalUniformParameters> UE::FXRenderingUtils::GetSubstratePublicGlobalUniformBuffer(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529430)

<a id="sym-1548239"></a>

## UE::FXRenderingUtils::DistanceFields::GetObjectBufferParametersMetadata

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 65 · prototype

```
const FShaderParametersMetadata * UE::FXRenderingUtils::DistanceFields::GetObjectBufferParametersMetadata()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529431)

<a id="sym-1548240"></a>

## UE::FXRenderingUtils::DistanceFields::GetAtlasParametersMetadata

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 66 · prototype

```
const FShaderParametersMetadata * UE::FXRenderingUtils::DistanceFields::GetAtlasParametersMetadata()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529432)

<a id="sym-1548241"></a>

## UE::FXRenderingUtils::DistanceFields::HasDataToBind

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 68 · prototype

```
bool UE::FXRenderingUtils::DistanceFields::HasDataToBind(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529434)

<a id="sym-1548242"></a>

## UE::FXRenderingUtils::DistanceFields::SetupObjectBufferParameters

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 70 · prototype

```
void UE::FXRenderingUtils::DistanceFields::SetupObjectBufferParameters(FRDGBuilder & GraphBuilder,uint8 * DestinationData,const FSceneView * View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529435)

<a id="sym-1548243"></a>

## UE::FXRenderingUtils::DistanceFields::SetupAtlasParameters

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 71 · prototype

```
void UE::FXRenderingUtils::DistanceFields::SetupAtlasParameters(FRDGBuilder & GraphBuilder,uint8 * DestinationData,const FSceneView * View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529438)

<a id="sym-1548244"></a>

## UE::FXRenderingUtils::CreateSceneUniformBuffer

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 77 · prototype

```
FSceneUniformBuffer & UE::FXRenderingUtils::CreateSceneUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529439)

Комментарий исходника

```
Creates a minimal Scene Uniform buffer for the given Scene, allocated using the FRDGBuilder (making it safe to keep reference).
```

<a id="sym-1548245"></a>

## UE::FXRenderingUtils::GetSceneUniformBuffer

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 81 · prototype

```
TRDGUniformBufferRef<FSceneUniformParameters> UE::FXRenderingUtils::GetSceneUniformBuffer(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniformBuffer)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529440)

Комментарий исходника

```
Get the RDG uniform buffer from the FSceneUniformBuffer (not exposed in public API).
```

<a id="sym-1548246"></a>

## UE::FXRenderingUtils::RayTracing::HasRayTracingScene

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 86 · prototype

```
bool UE::FXRenderingUtils::RayTracing::HasRayTracingScene(const FSceneInterface & Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529441)

<a id="sym-1548247"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingScene

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 87 · prototype

```
FRHIRayTracingScene * UE::FXRenderingUtils::RayTracing::GetRayTracingScene(const FSceneInterface & Scene,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529442)

<a id="sym-1548248"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingSceneView

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 88 · prototype

```
FRHIShaderResourceView * UE::FXRenderingUtils::RayTracing::GetRayTracingSceneView(FRHICommandListBase & RHICmdList,const FSceneInterface & Scene,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529444)

<a id="sym-1548249"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingSceneViewRDG

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 89 · prototype

```
FRDGBufferSRVRef UE::FXRenderingUtils::RayTracing::GetRayTracingSceneViewRDG(const FSceneInterface & Scene,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529445)

<a id="sym-1548250"></a>

## UE::FXRenderingUtils::RayTracing::GetInlineRayTracingBindingDataBuffer

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 91 · prototype

```
FRHIShaderResourceView * UE::FXRenderingUtils::RayTracing::GetInlineRayTracingBindingDataBuffer(const FSceneInterface & Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529443)

<a id="sym-1548251"></a>

## UE::FXRenderingUtils::RayTracing::HasRayTracingScene

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 94 · function

```
bool UE::FXRenderingUtils::RayTracing::HasRayTracingScene(const FSceneInterface * Scene)
```

Возвращает результат HasRayTracingScene с аргументами *Scene. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает HasRayTracingScene(*Scene)
```

<a id="sym-1548252"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingScene

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 100 · function

```
FRHIRayTracingScene * UE::FXRenderingUtils::RayTracing::GetRayTracingScene(const FSceneInterface * Scene)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 100–103

```
102 Возвращает nullptr
```

<a id="sym-1548253"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingSceneView

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 106 · function

```
FRHIShaderResourceView * UE::FXRenderingUtils::RayTracing::GetRayTracingSceneView(FRHICommandListBase & RHICmdList,const FSceneInterface * Scene)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 106–109

```
108 Возвращает nullptr
```

<a id="sym-1548254"></a>

## UE::FXRenderingUtils::RayTracing::CreateShaderBindingTable

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 111 · prototype

```
FShaderBindingTableRHIRef UE::FXRenderingUtils::RayTracing::CreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FSceneInterface * Scene,uint32 LocalBindingDataSize)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529446)

<a id="sym-1548255"></a>

## UE::FXRenderingUtils::RayTracing::GetVisibleRayTracingShaderBindings

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 112 · prototype

```
TConstArrayView<FRayTracingShaderBindingData> UE::FXRenderingUtils::RayTracing::GetVisibleRayTracingShaderBindings(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529447)

<a id="sym-1548256"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingMeshCommands

Source/Runtime/Renderer/Public/FXRenderingUtils.h, строка 113 · prototype

```
const FRayTracingMeshCommandStorage * UE::FXRenderingUtils::RayTracing::GetRayTracingMeshCommands(const FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529448)

<a id="sym-1548257"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 87 · prototype

```
DECLARE_DELEGATE_TwoParams(FGPUSceneWriteDelegateImpl,FRDGBuilder &,const FGPUSceneWriteDelegateParams &)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FGPUSceneWriteDelegateImpl,FRDGBuilder &,const FGPUSceneWriteDelegateParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1548258"></a>

## FGPUSceneWriteDelegate::FGPUSceneWriteDelegate

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 96 · prototype

```
FGPUSceneWriteDelegate::FGPUSceneWriteDelegate()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548259"></a>

## FGPUSceneWriteDelegate::FGPUSceneWriteDelegate

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 97 · prototype

```
FGPUSceneWriteDelegate::FGPUSceneWriteDelegate(FGPUSceneWriteDelegate &&)
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548260"></a>

## FGPUSceneWriteDelegate::operator =

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 98 · prototype

```
FGPUSceneWriteDelegate & FGPUSceneWriteDelegate::operator =(FGPUSceneWriteDelegate &&)
```

Явное объявление · строки 98–98

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1548261"></a>

## FGPUSceneWriteDelegate::FGPUSceneWriteDelegate

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 99 · prototype

```
FGPUSceneWriteDelegate::FGPUSceneWriteDelegate(FGPUSceneWriteDelegateImpl && GPUSceneWriteDelegateImpl)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529851)

<a id="sym-1548262"></a>

## FGPUSceneWriteDelegate::CreateLambda

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 105 · function

```
FGPUSceneWriteDelegateRef FGPUSceneWriteDelegate::CreateLambda(FMeshElementCollector * MeshElementCollector,LambdaType && Lambda)
```

AST · строки 105–108

```
107 Возвращает CreateInternal(MeshElementCollector, FGPUSceneWriteDelegateImpl::CreateLambda(MoveTemp(Lambda)))
```

<a id="sym-1548263"></a>

## FGPUSceneWriteDelegate::CreateLambda

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 113 · function

```
FGPUSceneWriteDelegate FGPUSceneWriteDelegate::CreateLambda(LambdaType && Lambda)
```

AST · строки 113–116

```
115 Возвращает FGPUSceneWriteDelegate(FGPUSceneWriteDelegateImpl::CreateLambda(MoveTemp(Lambda)))
```

<a id="sym-1548264"></a>

## FGPUSceneWriteDelegate::Execute

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 120 · prototype

```
void FGPUSceneWriteDelegate::Execute(FRDGBuilder & GraphBuilder,const FGPUSceneWriteDelegateParams & Params) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529852)

<a id="sym-1548265"></a>

## FGPUSceneWriteDelegate::IsBound

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 124 · function

```
bool FGPUSceneWriteDelegate::IsBound() const
```

Возвращает результат Delegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает Delegate.IsBound()
```

<a id="sym-1548266"></a>

## FGPUSceneWriteDelegate::CreateInternal

Source/Runtime/Renderer/Public/GPUSceneWriter.h, строка 127 · prototype

```
FGPUSceneWriteDelegateRef FGPUSceneWriteDelegate::CreateInternal(FMeshElementCollector * MeshElementCollector,FGPUSceneWriteDelegateImpl && DelegateImpl)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529853)

<a id="sym-1548267"></a>

## FGlobalDistanceFieldParameterData::FGlobalDistanceFieldParameterData

Source/Runtime/Renderer/Public/GlobalDistanceFieldParameters.h, строка 23 · function

```
FGlobalDistanceFieldParameterData::FGlobalDistanceFieldParameterData()
```

AST · строки 23–26

```
25 Вызывает FPlatformMemory::Memzero(this, sizeof(FGlobalDistanceFieldParameterData))
```

<a id="sym-1548268"></a>

## SHADER_PARAMETER_TEXTURE

Source/Runtime/Renderer/Public/GlobalDistanceFieldParameters.h, строка 49 · prototype

```
FGlobalDistanceFieldParameters2, SHADER_PARAMETER_TEXTURE(Texture3D,GlobalDistanceFieldPageAtlasTexture)
```

[Одноимённые определения макроса](macros.md#macro-1791)

<a id="sym-1548269"></a>

## SetupGlobalDistanceFieldParameters_Minimal

Source/Runtime/Renderer/Public/GlobalDistanceFieldParameters.h, строка 78 · function

```
FGlobalDistanceFieldParameters2 SetupGlobalDistanceFieldParameters_Minimal(const FGlobalDistanceFieldParameterData & ParameterData)
```

AST · строки 78–105

```
80 Объявляет — FGlobalDistanceFieldParameters2 ShaderParameters{};
82 Записывает в ShaderParameters.GlobalDistanceFieldPageAtlasTexture значение ParameterData.PageAtlasTexture ? ParameterData.PageAtlasTexture : GBlackVolumeTexture->TextureRHI.GetReference()
83 Записывает в ShaderParameters.GlobalDistanceFieldPageTableTexture значение ParameterData.PageTableTexture ? ParameterData.PageTableTexture : GBlackUintVolumeTexture->TextureRHI.GetReference()
84 Записывает в ShaderParameters.GlobalDistanceFieldMipTexture значение ParameterData.MipTexture ? ParameterData.MipTexture : GBlackVolumeTexture->TextureRHI.GetReference()
86 Цикл — for (int32 Index = 0; Index < GlobalDistanceField::MaxClipmaps; Index++)
88   Записывает в ShaderParameters.GlobalVolumeTranslatedCenterAndExtent[Index] значение ParameterData.TranslatedCenterAndExtent[Index]
89   Записывает в ShaderParameters.GlobalVolumeTranslatedWorldToUVAddAndMul[Index] значение ParameterData.TranslatedWorldToUVAddAndMul[Index]
90   Записывает в ShaderParameters.GlobalDistanceFieldMipTranslatedWorldToUVScale[Index] значение ParameterData.MipTranslatedWorldToUVScale[Index]
91   Записывает в ShaderParameters.GlobalDistanceFieldMipTranslatedWorldToUVBias[Index] значение ParameterData.MipTranslatedWorldToUVBias[Index]
94 Записывает в ShaderParameters.GlobalDistanceFieldMipFactor значение ParameterData.MipFactor
95 Записывает в ShaderParameters.GlobalDistanceFieldMipTransition значение ParameterData.MipTransition
96 Записывает в ShaderParameters.GlobalDistanceFieldClipmapSizeInPages значение ParameterData.ClipmapSizeInPages
97 Записывает в ShaderParameters.GlobalDistanceFieldInvPageAtlasSize значение (FVector3f)ParameterData.InvPageAtlasSize
98 Записывает в ShaderParameters.GlobalDistanceFieldInvCoverageAtlasSize значение (FVector3f)ParameterData.InvCoverageAtlasSize
99 Записывает в ShaderParameters.GlobalVolumeDimension значение ParameterData.GlobalDFResolution
100 Записывает в ShaderParameters.GlobalVolumeTexelSize значение 1.0f / ParameterData.GlobalDFResolution
101 Записывает в ShaderParameters.MaxGlobalDFAOConeDistance значение ParameterData.MaxDFAOConeDistance
102 Записывает в ShaderParameters.NumGlobalSDFClipmaps значение ParameterData.NumGlobalSDFClipmaps
104 Возвращает ShaderParameters
```

<a id="sym-1548270"></a>

## FGlobalDistanceFieldParameters::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Public/GlobalDistanceFieldParameters.h, строка 109 · prototype

```
FGlobalDistanceFieldParameters::DECLARE_INLINE_TYPE_LAYOUT(FGlobalDistanceFieldParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1548271"></a>

## FGlobalDistanceFieldParameters::Bind

Source/Runtime/Renderer/Public/GlobalDistanceFieldParameters.h, строка 111 · function

```
void FGlobalDistanceFieldParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 111–128

```
113 Вызывает GlobalDistanceFieldPageAtlasTexture.Bind(ParameterMap, TEXT("GlobalDistanceFieldPageAtlasTexture"))
114 Вызывает GlobalDistanceFieldPageTableTexture.Bind(ParameterMap, TEXT("GlobalDistanceFieldPageTableTexture"))
115 Вызывает GlobalDistanceFieldMipTexture.Bind(ParameterMap, TEXT("GlobalDistanceFieldMipTexture"))
116 Вызывает GlobalDistanceFieldMipFactor.Bind(ParameterMap, TEXT("GlobalDistanceFieldMipFactor"))
117 Вызывает GlobalDistanceFieldMipTransition.Bind(ParameterMap, TEXT("GlobalDistanceFieldMipTransition"))
118 Вызывает GlobalVolumeTranslatedCenterAndExtent.Bind(ParameterMap, TEXT("GlobalVolumeTranslatedCenterAndExtent"))
119 Вызывает GlobalVolumeTranslatedWorldToUVAddAndMul.Bind(ParameterMap, TEXT("GlobalVolumeTranslatedWorldToUVAddAndMul"))
120 Вызывает GlobalDistanceFieldMipTranslatedWorldToUVScale.Bind(ParameterMap, TEXT("GlobalDistanceFieldMipTranslatedWorldToUVScale"))
121 Вызывает GlobalDistanceFieldMipTranslatedWorldToUVBias.Bind(ParameterMap, TEXT("GlobalDistanceFieldMipTranslatedWorldToUVBias"))
122 Вызывает GlobalDistanceFieldClipmapSizeInPages.Bind(ParameterMap, TEXT("GlobalDistanceFieldClipmapSizeInPages"))
123 Вызывает GlobalDistanceFieldInvPageAtlasSize.Bind(ParameterMap, TEXT("GlobalDistanceFieldInvPageAtlasSize"))
124 Вызывает GlobalVolumeDimension.Bind(ParameterMap,TEXT("GlobalVolumeDimension"))
125 Вызывает GlobalVolumeTexelSize.Bind(ParameterMap,TEXT("GlobalVolumeTexelSize"))
126 Вызывает MaxGlobalDFAOConeDistance.Bind(ParameterMap,TEXT("MaxGlobalDFAOConeDistance"))
127 Вызывает NumGlobalSDFClipmaps.Bind(ParameterMap,TEXT("NumGlobalSDFClipmaps"))
```

<a id="sym-1548272"></a>

## FGlobalDistanceFieldParameters::IsBound

Source/Runtime/Renderer/Public/GlobalDistanceFieldParameters.h, строка 130 · function

```
bool FGlobalDistanceFieldParameters::IsBound() const
```

AST · строки 130–133

```
132 Возвращает GlobalVolumeTranslatedCenterAndExtent.IsBound() || GlobalVolumeTranslatedWorldToUVAddAndMul.IsBound()
```

<a id="sym-1548273"></a>

## operator <<

Source/Runtime/Renderer/Public/GlobalDistanceFieldParameters.h, строка 135 · function

```
FArchive & operator <<(FArchive & Ar,FGlobalDistanceFieldParameters & Parameters)
```

Границы Ctags · строки 135–153

```
137 Операция — Ar << Parameters.GlobalDistanceFieldPageAtlasTexture
138 Операция — Ar << Parameters.GlobalDistanceFieldPageTableTexture
139 Операция — Ar << Parameters.GlobalDistanceFieldMipTexture
140 Операция — Ar << Parameters.GlobalVolumeTranslatedCenterAndExtent
141 Операция — Ar << Parameters.GlobalVolumeTranslatedWorldToUVAddAndMul
142 Операция — Ar << Parameters.GlobalDistanceFieldMipTranslatedWorldToUVScale
143 Операция — Ar << Parameters.GlobalDistanceFieldMipTranslatedWorldToUVBias
144 Операция — Ar << Parameters.GlobalDistanceFieldMipFactor
145 Операция — Ar << Parameters.GlobalDistanceFieldMipTransition
146 Операция — Ar << Parameters.GlobalDistanceFieldClipmapSizeInPages
147 Операция — Ar << Parameters.GlobalDistanceFieldInvPageAtlasSize
148 Операция — Ar << Parameters.GlobalVolumeDimension
149 Операция — Ar << Parameters.GlobalVolumeTexelSize
150 Операция — Ar << Parameters.MaxGlobalDFAOConeDistance
151 Операция — Ar << Parameters.NumGlobalSDFClipmaps
152 Возвращает Ar
```

<a id="sym-1548274"></a>

## FGlobalDistanceFieldParameters::Set

Source/Runtime/Renderer/Public/GlobalDistanceFieldParameters.h, строка 156 · function

```
void FGlobalDistanceFieldParameters::Set(FRHICommandList & RHICmdList,const ShaderRHIParamRef ShaderRHI,const FGlobalDistanceFieldParameterData & ParameterData) const
```

AST · строки 156–181

```
158 Если (IsBound())
160   Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
162   Вызывает SetTextureParameter(BatchedParameters, GlobalDistanceFieldPageAtlasTexture, ParameterData.PageAtlasTexture ? ParameterData.PageAtlasTexture : GBlackVolumeTexture->TextureRHI.GetReference())
163   Вызывает SetTextureParameter(BatchedParameters, GlobalDistanceFieldPageTableTexture, ParameterData.PageTableTexture ? ParameterData.PageTableTexture : GBlackUintVolumeTexture->TextureRHI.GetReference())
164   Вызывает SetTextureParameter(BatchedParameters, GlobalDistanceFieldMipTexture, ParameterData.MipTexture ? ParameterData.MipTexture : GBlackVolumeTexture->TextureRHI.GetReference())
166   Вызывает SetShaderValueArray(BatchedParameters, GlobalVolumeTranslatedCenterAndExtent, ParameterData.TranslatedCenterAndExtent, GlobalDistanceField::MaxClipmaps)
167   Вызывает SetShaderValueArray(BatchedParameters, GlobalVolumeTranslatedWorldToUVAddAndMul, ParameterData.TranslatedWorldToUVAddAndMul, GlobalDistanceField::MaxClipmaps)
168   Вызывает SetShaderValueArray(BatchedParameters, GlobalDistanceFieldMipTranslatedWorldToUVScale, ParameterData.MipTranslatedWorldToUVScale, GlobalDistanceField::MaxClipmaps)
169   Вызывает SetShaderValueArray(BatchedParameters, GlobalDistanceFieldMipTranslatedWorldToUVBias, ParameterData.MipTranslatedWorldToUVBias, GlobalDistanceField::MaxClipmaps)
170   Вызывает SetShaderValue(BatchedParameters, GlobalDistanceFieldMipFactor, ParameterData.MipFactor)
171   Вызывает SetShaderValue(BatchedParameters, GlobalDistanceFieldMipTransition, ParameterData.MipTransition)
172   Вызывает SetShaderValue(BatchedParameters, GlobalDistanceFieldClipmapSizeInPages, ParameterData.ClipmapSizeInPages)
173   Вызывает SetShaderValue(BatchedParameters, GlobalDistanceFieldInvPageAtlasSize, (FVector3f)ParameterData.InvPageAtlasSize)
174   Вызывает SetShaderValue(BatchedParameters, GlobalVolumeDimension, ParameterData.GlobalDFResolution)
175   Вызывает SetShaderValue(BatchedParameters, GlobalVolumeTexelSize, 1.0f / ParameterData.GlobalDFResolution)
176   Вызывает SetShaderValue(BatchedParameters, MaxGlobalDFAOConeDistance, ParameterData.MaxDFAOConeDistance)
177   Вызывает SetShaderValue(BatchedParameters, NumGlobalSDFClipmaps, ParameterData.NumGlobalSDFClipmaps)
179   Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, BatchedParameters)
```

<a id="sym-1548275"></a>

## FGlobalDistanceFieldReadback::DECLARE_DELEGATE

Source/Runtime/Renderer/Public/GlobalDistanceFieldReadback.h, строка 14 · prototype

```
FGlobalDistanceFieldReadback::DECLARE_DELEGATE(FCompleteDelegate)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1548276"></a>

## RequestGlobalDistanceFieldReadback

Source/Runtime/Renderer/Public/GlobalDistanceFieldReadback.h, строка 28 · prototype

```
void RequestGlobalDistanceFieldReadback(FGlobalDistanceFieldReadback * Readback)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529992)

Комментарий исходника

```
Retrieves the GPU data of a global distance field clipmap for access by the CPU

@note: Currently only works with the highest res clipmap on the first updated view in the frame
```

<a id="sym-1548277"></a>

## RequestGlobalDistanceFieldReadback_GameThread

Source/Runtime/Renderer/Public/GlobalDistanceFieldReadback.h, строка 30 · prototype

```
void RequestGlobalDistanceFieldReadback_GameThread(FGlobalDistanceFieldReadback * Readback)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529993)

<a id="sym-1548278"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 160 · prototype

```
ENUM_CLASS_FLAGS(ERDGImportedBufferFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548279"></a>

## FRDGExternalBuffer::Release

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 168 · prototype

```
void FRDGExternalBuffer::Release()
```

[Разбор связанной реализации](symbols-1531.md#sym-1530361)

<a id="sym-1548280"></a>

## Register

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 178 · prototype

```
FRDGImportedBuffer Register(FRDGBuilder & GraphBuilder,const FRDGExternalBuffer & In,ERDGImportedBufferFlags Flags,ERDGUnorderedAccessViewFlags UAVFlags=ERDGUnorderedAccessViewFlags::None)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530362)

<a id="sym-1548281"></a>

## RegisterAsSRV

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 179 · prototype

```
FRDGBufferSRVRef RegisterAsSRV(FRDGBuilder & GraphBuilder,const FRDGExternalBuffer & In)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530363)

<a id="sym-1548282"></a>

## RegisterAsUAV

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 180 · prototype

```
FRDGBufferUAVRef RegisterAsUAV(FRDGBuilder & GraphBuilder,const FRDGExternalBuffer & In,ERDGUnorderedAccessViewFlags Flags=ERDGUnorderedAccessViewFlags::None)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530364)

<a id="sym-1548283"></a>

## AddTransitionPass

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 182 · prototype

```
void AddTransitionPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,EShaderPlatform InPlatform,const TArray<FRDGBufferSRVRef> & Transitions)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1374](symbols-1531.md#sym-1530959)

<a id="sym-1548284"></a>

## FHairStrandsInstance::~FHairStrandsInstance

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 236 · prototype

```
FHairStrandsInstance::~FHairStrandsInstance()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548285"></a>

## FHairStrandsInstance::GetBounds

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 238 · prototype

```
const FBoxSphereBounds & FHairStrandsInstance::GetBounds() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548286"></a>

## FHairStrandsInstance::GetLocalBounds

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 239 · prototype

```
const FBoxSphereBounds & FHairStrandsInstance::GetLocalBounds() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548287"></a>

## FHairStrandsInstance::GetHairData

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 240 · function

```
const FHairGroupPublicData * FHairStrandsInstance::GetHairData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 240–240

```
240 Возвращает nullptr
```

<a id="sym-1548288"></a>

## FHairStrandsInstance::GetHairGeometry

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 241 · function

```
const EHairGeometryType FHairStrandsInstance::GetHairGeometry() const
```

AST · строки 241–241

```
241 Возвращает EHairGeometryType::NoneGeometry
```

<a id="sym-1548289"></a>

## FHairGroupPublicData::FHairGroupPublicData

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 248 · prototype

```
FHairGroupPublicData::FHairGroupPublicData(uint32 InGroupIndex,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530378)

<a id="sym-1548290"></a>

## FHairGroupPublicData::GetGroupIndex

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 250 · function

```
uint32 FHairGroupPublicData::GetGroupIndex() const
```

AST · строки 250–250

```
250 Возвращает GroupIndex
```

<a id="sym-1548291"></a>

## FHairGroupPublicData::GetDrawIndirectRasterComputeBuffer

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 252 · function

```
FRDGExternalBuffer & FHairGroupPublicData::GetDrawIndirectRasterComputeBuffer()
```

Границы Ctags · строки 252–252

```
252 Возвращает Culling->DrawIndirectRasterComputeBuffer
```

<a id="sym-1548292"></a>

## FHairGroupPublicData::GetDrawIndirectRasterComputeBuffer

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 253 · function

```
const FRDGExternalBuffer & FHairGroupPublicData::GetDrawIndirectRasterComputeBuffer() const
```

Границы Ctags · строки 253–253

```
253 Возвращает Culling->DrawIndirectRasterComputeBuffer
```

<a id="sym-1548293"></a>

## FHairGroupPublicData::GetDrawIndirectBuffer

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 254 · function

```
FRDGExternalBuffer & FHairGroupPublicData::GetDrawIndirectBuffer()
```

Границы Ctags · строки 254–254

```
254 Возвращает Culling->DrawIndirectBuffer
```

<a id="sym-1548294"></a>

## FHairGroupPublicData::GetCulledCurveBuffer

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 256 · function

```
const FRDGExternalBuffer & FHairGroupPublicData::GetCulledCurveBuffer() const
```

Границы Ctags · строки 256–256

```
256 Возвращает Culling->CulledCurveBuffer
```

<a id="sym-1548295"></a>

## FHairGroupPublicData::GetCulledVertexIdBuffer

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 257 · function

```
const FRDGExternalBuffer & FHairGroupPublicData::GetCulledVertexIdBuffer() const
```

Границы Ctags · строки 257–257

```
257 Возвращает Culling->CulledVertexIdBuffer
```

<a id="sym-1548296"></a>

## FHairGroupPublicData::GetCulledCurveBuffer

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 259 · function

```
FRDGExternalBuffer & FHairGroupPublicData::GetCulledCurveBuffer()
```

Границы Ctags · строки 259–259

```
259 Возвращает Culling->CulledCurveBuffer
```

<a id="sym-1548297"></a>

## FHairGroupPublicData::GetCulledVertexIdBuffer

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 260 · function

```
FRDGExternalBuffer & FHairGroupPublicData::GetCulledVertexIdBuffer()
```

Границы Ctags · строки 260–260

```
260 Возвращает Culling->CulledVertexIdBuffer
```

<a id="sym-1548298"></a>

## FHairGroupPublicData::GetCullingResultAvailable

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 262 · function

```
bool FHairGroupPublicData::GetCullingResultAvailable() const
```

AST · строки 262–262

```
262 Возвращает Culling->bCullingResultAvailable
```

<a id="sym-1548299"></a>

## FHairGroupPublicData::SetCullingResultAvailable

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 263 · function

```
void FHairGroupPublicData::SetCullingResultAvailable(bool b)
```

Выполняет присваивание Culling->bCullingResultAvailable из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–263

```
263 Записывает в Culling->bCullingResultAvailable значение b
```

<a id="sym-1548300"></a>

## FHairGroupPublicData::SupportVoxelization

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 265 · function

```
void FHairGroupPublicData::SupportVoxelization(bool InVoxelize)
```

Выполняет присваивание bSupportVoxelization из InVoxelize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 265–265

```
265 Записывает в bSupportVoxelization значение InVoxelize
```

<a id="sym-1548301"></a>

## FHairGroupPublicData::DoesSupportVoxelization

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 266 · function

```
bool FHairGroupPublicData::DoesSupportVoxelization() const
```

AST · строки 266–266

```
266 Возвращает bSupportVoxelization
```

<a id="sym-1548302"></a>

## FHairGroupPublicData::SetLODGeometryTypes

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 268 · function

```
void FHairGroupPublicData::SetLODGeometryTypes(const TArray<EHairGeometryType> & InTypes)
```

Выполняет присваивание LODGeometryTypes из InTypes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–268

```
268 Записывает в LODGeometryTypes значение InTypes
```

<a id="sym-1548303"></a>

## FHairGroupPublicData::GetLODGeometryTypes

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 269 · function

```
const TArray<EHairGeometryType> & FHairGroupPublicData::GetLODGeometryTypes() const
```

Границы Ctags · строки 269–269

```
269 Возвращает LODGeometryTypes
```

<a id="sym-1548304"></a>

## FHairGroupPublicData::SetLODVisibilities

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 271 · function

```
void FHairGroupPublicData::SetLODVisibilities(const TArray<bool> & InLODVisibility)
```

Выполняет присваивание LODVisibilities из InLODVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–271

```
271 Записывает в LODVisibilities значение InLODVisibility
```

<a id="sym-1548305"></a>

## FHairGroupPublicData::GetLODVisibilities

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 272 · function

```
const TArray<bool> & FHairGroupPublicData::GetLODVisibilities() const
```

Границы Ctags · строки 272–272

```
272 Возвращает LODVisibilities
```

<a id="sym-1548306"></a>

## FHairGroupPublicData::IsVisible

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 274 · function

```
bool FHairGroupPublicData::IsVisible(int32 InLODIndex) const
```

AST · строки 274–277

```
276 Возвращает LODVisibilities.IsValidIndex(InLODIndex) ? LODVisibilities[InLODIndex] : false
```

<a id="sym-1548307"></a>

## FHairGroupPublicData::GetGeometryType

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 279 · function

```
EHairGeometryType FHairGroupPublicData::GetGeometryType(int32 InLODIndex) const
```

AST · строки 279–282

```
281 Возвращает LODGeometryTypes.IsValidIndex(InLODIndex) ? LODGeometryTypes[InLODIndex] : EHairGeometryType::NoneGeometry
```

<a id="sym-1548308"></a>

## FHairGroupPublicData::GetBindingType

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 284 · function

```
EHairBindingType FHairGroupPublicData::GetBindingType(int32 InLODIndex) const
```

AST · строки 284–287

```
286 Возвращает BindingTypes.IsValidIndex(InLODIndex) ? BindingTypes[InLODIndex] :EHairBindingType::NoneBinding
```

<a id="sym-1548309"></a>

## FHairGroupPublicData::IsSimulationEnable

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 289 · function

```
bool FHairGroupPublicData::IsSimulationEnable(int32 InLODIndex) const
```

AST · строки 289–292

```
291 Возвращает LODSimulations.IsValidIndex(InLODIndex) ? LODSimulations[InLODIndex] : false
```

<a id="sym-1548310"></a>

## FHairGroupPublicData::IsGlobalInterpolationEnable

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 294 · function

```
bool FHairGroupPublicData::IsGlobalInterpolationEnable(int32 InLODIndex) const
```

AST · строки 294–297

```
296 Возвращает LODGlobalInterpolations.IsValidIndex(InLODIndex) ? LODGlobalInterpolations[InLODIndex] : false
```

<a id="sym-1548311"></a>

## FHairGroupPublicData::SetLODScreenSizes

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 299 · function

```
void FHairGroupPublicData::SetLODScreenSizes(const TArray<float> & ScreenSizes)
```

Выполняет присваивание LODScreenSizes из ScreenSizes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–299

```
299 Записывает в LODScreenSizes значение ScreenSizes
```

<a id="sym-1548312"></a>

## FHairGroupPublicData::GetLODScreenSizes

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 300 · function

```
const TArray<float> & FHairGroupPublicData::GetLODScreenSizes() const
```

Границы Ctags · строки 300–300

```
300 Возвращает LODScreenSizes
```

<a id="sym-1548313"></a>

## FHairGroupPublicData::SetLODBias

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 302 · function

```
void FHairGroupPublicData::SetLODBias(float InLODBias)
```

Выполняет присваивание LODBias из InLODBias. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 302–302

```
302 Записывает в LODBias значение InLODBias
```

<a id="sym-1548314"></a>

## FHairGroupPublicData::GetLODBias

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 303 · function

```
float FHairGroupPublicData::GetLODBias() const
```

AST · строки 303–303

```
303 Возвращает LODBias
```

<a id="sym-1548315"></a>

## FHairGroupPublicData::SetLODIndex

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 305 · function

```
void FHairGroupPublicData::SetLODIndex(float InLODIndex)
```

Выполняет присваивание LODIndex из InLODIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–305

```
305 Записывает в LODIndex значение InLODIndex
```

<a id="sym-1548316"></a>

## FHairGroupPublicData::GetLODIndex

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 306 · function

```
float FHairGroupPublicData::GetLODIndex() const
```

AST · строки 306–306

```
306 Возвращает LODIndex
```

<a id="sym-1548317"></a>

## FHairGroupPublicData::GetIntLODIndex

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 307 · function

```
int32 FHairGroupPublicData::GetIntLODIndex() const
```

AST · строки 307–307

```
307 Возвращает FMath::Max(0, FMath::FloorToInt(LODIndex))
```

<a id="sym-1548318"></a>

## FHairGroupPublicData::SetMeshLODIndex

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 309 · function

```
void FHairGroupPublicData::SetMeshLODIndex(float InMeshLODIndex)
```

Выполняет присваивание MeshLODIndex из InMeshLODIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–309

```
309 Записывает в MeshLODIndex значение InMeshLODIndex
```

<a id="sym-1548319"></a>

## FHairGroupPublicData::GetMeshLODIndex

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 310 · function

```
float FHairGroupPublicData::GetMeshLODIndex() const
```

AST · строки 310–310

```
310 Возвращает MeshLODIndex
```

<a id="sym-1548320"></a>

## FHairGroupPublicData::SetLODVisibility

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 312 · function

```
void FHairGroupPublicData::SetLODVisibility(bool bVisible)
```

Выполняет присваивание bLODVisibility из bVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–312

```
312 Записывает в bLODVisibility значение bVisible
```

<a id="sym-1548321"></a>

## FHairGroupPublicData::GetLODVisibility

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 313 · function

```
bool FHairGroupPublicData::GetLODVisibility() const
```

AST · строки 313–313

```
313 Возвращает bLODVisibility
```

<a id="sym-1548322"></a>

## FHairGroupPublicData::GetActiveStrandsPointCount

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 316 · prototype

```
uint32 FHairGroupPublicData::GetActiveStrandsPointCount(bool bPrevious=false) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530385)

Комментарий исходника

```
Return the number of active point/curve for strand geometry
```

<a id="sym-1548323"></a>

## FHairGroupPublicData::GetActiveStrandsCurveCount

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 317 · prototype

```
uint32 FHairGroupPublicData::GetActiveStrandsCurveCount(bool bPrevious=false) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530386)

<a id="sym-1548324"></a>

## FHairGroupPublicData::GetActiveStrandsCoverageScale

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 318 · prototype

```
float FHairGroupPublicData::GetActiveStrandsCoverageScale() const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530387)

<a id="sym-1548325"></a>

## FHairGroupPublicData::GetActiveStrandsRadiusScale

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 319 · prototype

```
float FHairGroupPublicData::GetActiveStrandsRadiusScale() const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530388)

<a id="sym-1548326"></a>

## FHairTransientResources::GetClusterOffset

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 455 · function

```
uint32 FHairTransientResources::GetClusterOffset(uint32 InRegisterIndex) const
```

AST · строки 455–455

```
455 Возвращает ClusterAABBOffetAndCounts.IsValidIndex(InRegisterIndex) ? ClusterAABBOffetAndCounts[InRegisterIndex].X : 0u
```

<a id="sym-1548327"></a>

## FHairTransientResources::GetClusterCount

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 456 · function

```
uint32 FHairTransientResources::GetClusterCount(uint32 InRegisterIndex) const
```

AST · строки 456–456

```
456 Возвращает ClusterAABBOffetAndCounts.IsValidIndex(InRegisterIndex) ? ClusterAABBOffetAndCounts[InRegisterIndex].Y : 0u
```

<a id="sym-1548328"></a>

## FHairTransientResources::IsClusterAABBValid

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 457 · function

```
bool FHairTransientResources::IsClusterAABBValid(uint32 InRegisterIndex) const
```

AST · строки 457–457

```
457 Возвращает GetClusterCount(InRegisterIndex) > 0
```

<a id="sym-1548329"></a>

## FHairTransientResources::GetTranslatedWorldOffsetCorrection

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 464 · prototype

```
FVector3f FHairTransientResources::GetTranslatedWorldOffsetCorrection(const FViewInfo & View) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530371)

<a id="sym-1548330"></a>

## FHairTransientResources::GetMeshLODData

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 478 · function

```
const FCachedGeometry & FHairTransientResources::GetMeshLODData(uint32 InRegisteredIndex,bool bSim) const
```

Границы Ctags · строки 478–478

```
478 Если (bSim)
478   Вызывает check(SimMeshDatas.IsValidIndex(InRegisteredIndex))
478   Возвращает SimMeshDatas[InRegisteredIndex]
478 Иначе
478   Вызывает check(RenMeshDatas.IsValidIndex(InRegisteredIndex))
478   Возвращает RenMeshDatas[InRegisteredIndex]
```

<a id="sym-1548331"></a>

## FHairInstanceCullingResults::InitVisibility

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 506 · prototype

```
void FHairInstanceCullingResults::InitVisibility(uint32 InstanceCount)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530372)

<a id="sym-1548332"></a>

## FHairInstanceCullingResults::Add

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 507 · prototype

```
void FHairInstanceCullingResults::Add(const FViewInfo & View,const FHairStrandsInstance & Instance,EHairInstanceVisibilityType Flag)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530373)

<a id="sym-1548333"></a>

## FHairInstanceCullingResults::IsVisibleInAnyViews

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 508 · prototype

```
bool FHairInstanceCullingResults::IsVisibleInAnyViews(const FHairStrandsInstance & Instance) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530377)

<a id="sym-1548334"></a>

## FHairInstanceCullingResults::Is

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 509 · prototype

```
bool FHairInstanceCullingResults::Is(const FViewInfo & View,const FHairStrandsInstance & Instance,EHairInstanceVisibilityType Flag) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530376)

<a id="sym-1548335"></a>

## FHairInstanceCullingResults::Is

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 510 · prototype

```
EHairInstanceVisibilityType FHairInstanceCullingResults::Is(const FViewInfo & View,const FHairStrandsInstance & Instance) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530374)

<a id="sym-1548336"></a>

## FHairInstanceCullingResults::Is

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 511 · prototype

```
EHairInstanceVisibilityType FHairInstanceCullingResults::Is(const FSceneView & View,const FHairStrandsInstance & Instance) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530375)

<a id="sym-1548337"></a>

## GetPointPerCurveDispatchInfo

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 530 · prototype

```
FPointPerCurveDispatchInfo GetPointPerCurveDispatchInfo(uint32 InAssetMaxPointPerCurve,uint32 InAssetCurveCount,uint32 InGroupSize)
```

Комментарий исходника

```
Compute the dispatch information for pass dispatching work per curve
```

<a id="sym-1548338"></a>

## IsHairStrandsSupported

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 543 · prototype

```
bool IsHairStrandsSupported(EHairStrandsShaderType Type,EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530366)

<a id="sym-1548339"></a>

## IsHairStrandsEnabled

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 544 · prototype

```
bool IsHairStrandsEnabled(EHairStrandsShaderType Type,EShaderPlatform Platform=EShaderPlatform::SP_NumPlatforms)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530367)

<a id="sym-1548340"></a>

## IsHairRayTracingEnabled

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 546 · prototype

```
bool IsHairRayTracingEnabled()
```

[Разбор связанной реализации](symbols-1531.md#sym-1530365)

<a id="sym-1548341"></a>

## IsHairStrandsSimulationEnable

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 549 · prototype

```
bool IsHairStrandsSimulationEnable()
```

[Разбор связанной реализации](symbols-1531.md#sym-1530369)

Комментарий исходника

```
Return true if hair simulation is enabled.
```

<a id="sym-1548342"></a>

## IsHairStrandsBindingEnable

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 552 · prototype

```
bool IsHairStrandsBindingEnable()
```

[Разбор связанной реализации](symbols-1531.md#sym-1530368)

Комментарий исходника

```
Return true if hair binding is enabled (i.e., hair can be attached to skeletal mesh)
```

<a id="sym-1548343"></a>

## IsHairStrandContinuousDecimationReorderingEnabled

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 555 · prototype

```
bool IsHairStrandContinuousDecimationReorderingEnabled()
```

[Разбор связанной реализации](symbols-1531.md#sym-1530381)

Комментарий исходника

```
Return true if strand reordering for compute raster continuous LOD is enabled
```

<a id="sym-1548344"></a>

## IsHairVisibilityComputeRasterContinuousLODEnabled

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 558 · prototype

```
bool IsHairVisibilityComputeRasterContinuousLODEnabled()
```

[Разбор связанной реализации](symbols-1531.md#sym-1530384)

Комментарий исходника

```
Return true if continuous LOD is enabled - implies computer raster and continuous decimation reordering is true
```

<a id="sym-1548345"></a>

## IsHairStrandsLinearSweptSpheresEnabled

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 561 · prototype

```
bool IsHairStrandsLinearSweptSpheresEnabled()
```

[Разбор связанной реализации](symbols-1531.md#sym-1530370)

Комментарий исходника

```
Return true if Linear Swept Spheres enabled for hair strands
```

<a id="sym-1548346"></a>

## TransitBufferToReadable

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 566 · prototype

```
void TransitBufferToReadable(FRDGBuilder & GraphBuilder,FBufferTransitionQueue & BuffersToTransit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1548347"></a>

## GetHairCoverage

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 569 · prototype

```
float GetHairCoverage(uint32 HairCount,float AverageHairRadius)
```

Комментарий исходника

```
Return the hair coverage for a certain hair count and normalized avg hair radius (i.e, [0..1])
```

<a id="sym-1548348"></a>

## GetHairAvgRadius

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 572 · prototype

```
float GetHairAvgRadius(uint32 InCount,float InCoverage)
```

Комментарий исходника

```
Return the average hair normalized radius for a given hair count and a given coverage value
```

<a id="sym-1548349"></a>

## FHairStrandsBookmarkParameters::HasInstances

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 609 · function

```
bool FHairStrandsBookmarkParameters::HasInstances() const
```

AST · строки 609–609

```
609 Возвращает Instances != nullptr && Instances->Num() > 0
```

<a id="sym-1548350"></a>

## RegisterBookmarkFunction

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 613 · prototype

```
void RegisterBookmarkFunction(THairStrandsBookmarkFunction Bookmark)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530389)

<a id="sym-1548351"></a>

## FRenderCurveResourceData::Serialize

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 632 · function

```
void FRenderCurveResourceData::Serialize(FArchive & Ar,UObject * Owner)
```

AST · строки 632–638

```
634 Операция — Ar << Header.Id
635 Операция — Ar << Header.ClusterCount
636 Операция — Ar << Header.MaxClusterStrideInBytes
637 Вызывает Data.BulkData.Serialize(Ar, Owner, 0/*ChunkIndex*/, false /*bAttemptFileMapping*/)
```

<a id="sym-1548352"></a>

## IsRenderCurveEnabled

Source/Runtime/Renderer/Public/HairStrandsInterface.h, строка 641 · prototype

```
bool IsRenderCurveEnabled()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 74](symbols-1531.md#sym-1530965)

<a id="sym-1548353"></a>

## FHdrCustomResolveVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 24 · prototype

```
FHdrCustomResolveVS::DECLARE_SHADER_TYPE(FHdrCustomResolveVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548354"></a>

## FHdrCustomResolveVS::FHdrCustomResolveVS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 26 · function

```
FHdrCustomResolveVS::FHdrCustomResolveVS()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1548355"></a>

## FHdrCustomResolveVS::FHdrCustomResolveVS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 27 · function

```
FHdrCustomResolveVS::FHdrCustomResolveVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 27–30

```
28 Инициализирует — : FGlobalShader( Initializer )
29 Пустое тело функции.
```

<a id="sym-1548356"></a>

## FHdrCustomResolveArrayVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 35 · prototype

```
FHdrCustomResolveArrayVS::DECLARE_SHADER_TYPE(FHdrCustomResolveArrayVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548357"></a>

## FHdrCustomResolveArrayVS::FHdrCustomResolveArrayVS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 37 · function

```
FHdrCustomResolveArrayVS::FHdrCustomResolveArrayVS()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1548358"></a>

## FHdrCustomResolveArrayVS::FHdrCustomResolveArrayVS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 38 · function

```
FHdrCustomResolveArrayVS::FHdrCustomResolveArrayVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 38–41

```
39 Инициализирует — : FHdrCustomResolveVS(Initializer)
40 Пустое тело функции.
```

<a id="sym-1548359"></a>

## FHdrCustomResolveArrayVS::ShouldCompilePermutation

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 43 · function

```
bool FHdrCustomResolveArrayVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 43–51

```
45 Если (FHdrCustomResolveVS::ShouldCompilePermutation(Parameters))
47   Объявляет — UE::StereoRenderUtils::FStereoShaderAspects Aspects(Parameters.Platform);
48   Возвращает Aspects.IsMobileMultiViewEnabled()
50 Возвращает false
```

<a id="sym-1548360"></a>

## FHdrCustomResolveArrayVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 53 · function

```
void FHdrCustomResolveArrayVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 53–57

```
55 Вызывает FHdrCustomResolveVS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
56 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_TEXTUREARRAY"), 1)
```

<a id="sym-1548361"></a>

## FHdrCustomResolve2xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 64 · prototype

```
FHdrCustomResolve2xPS::DECLARE_SHADER_TYPE(FHdrCustomResolve2xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548362"></a>

## FHdrCustomResolve2xPS::FHdrCustomResolve2xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 66 · function

```
FHdrCustomResolve2xPS::FHdrCustomResolve2xPS()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1548363"></a>

## FHdrCustomResolve2xPS::FHdrCustomResolve2xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 67 · function

```
FHdrCustomResolve2xPS::FHdrCustomResolve2xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 67–71

```
68 Инициализирует — : FGlobalShader( Initializer )
70 Вызывает Tex.Bind(Initializer.ParameterMap, TEXT("Tex"), SPF_Mandatory)
```

<a id="sym-1548364"></a>

## FHdrCustomResolve2xPS::SetParameters

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 73 · function

```
void FHdrCustomResolve2xPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHITexture * Texture2DMS)
```

Передаёт управление SetTextureParameter с аргументами BatchedParameters, Tex, Texture2DMS. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает SetTextureParameter(BatchedParameters, Tex, Texture2DMS)
```

<a id="sym-1548365"></a>

## FHdrCustomResolve2xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 78 · function

```
void FHdrCustomResolve2xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 78–82

```
80 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
81 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_2X"), 1)
```

<a id="sym-1548366"></a>

## FHdrCustomResolve2xPS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 85 · prototype

```
FHdrCustomResolve2xPS::LAYOUT_FIELD(FShaderResourceParameter,Tex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548367"></a>

## FHdrCustomResolve4xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 90 · prototype

```
FHdrCustomResolve4xPS::DECLARE_SHADER_TYPE(FHdrCustomResolve4xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548368"></a>

## FHdrCustomResolve4xPS::FHdrCustomResolve4xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 92 · function

```
FHdrCustomResolve4xPS::FHdrCustomResolve4xPS()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1548369"></a>

## FHdrCustomResolve4xPS::FHdrCustomResolve4xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 93 · function

```
FHdrCustomResolve4xPS::FHdrCustomResolve4xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 93–96

```
94 Инициализирует — : FHdrCustomResolve2xPS( Initializer )
95 Пустое тело функции.
```

<a id="sym-1548370"></a>

## FHdrCustomResolve4xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 98 · function

```
void FHdrCustomResolve4xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 98–103

```
101 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
102 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_4X"), 1)
```

<a id="sym-1548371"></a>

## FHdrCustomResolve8xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 109 · prototype

```
FHdrCustomResolve8xPS::DECLARE_SHADER_TYPE(FHdrCustomResolve8xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548372"></a>

## FHdrCustomResolve8xPS::FHdrCustomResolve8xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 111 · function

```
FHdrCustomResolve8xPS::FHdrCustomResolve8xPS()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1548373"></a>

## FHdrCustomResolve8xPS::FHdrCustomResolve8xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 112 · function

```
FHdrCustomResolve8xPS::FHdrCustomResolve8xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 112–115

```
113 Инициализирует — : FHdrCustomResolve2xPS( Initializer )
114 Пустое тело функции.
```

<a id="sym-1548374"></a>

## FHdrCustomResolve8xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 117 · function

```
void FHdrCustomResolve8xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 117–122

```
120 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
121 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_8X"), 1)
```

<a id="sym-1548375"></a>

## FHdrCustomResolveArray2xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 129 · prototype

```
FHdrCustomResolveArray2xPS::DECLARE_SHADER_TYPE(FHdrCustomResolveArray2xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548376"></a>

## FHdrCustomResolveArray2xPS::FHdrCustomResolveArray2xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 131 · function

```
FHdrCustomResolveArray2xPS::FHdrCustomResolveArray2xPS()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1548377"></a>

## FHdrCustomResolveArray2xPS::FHdrCustomResolveArray2xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 132 · function

```
FHdrCustomResolveArray2xPS::FHdrCustomResolveArray2xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 132–135

```
133 Инициализирует — : FHdrCustomResolve2xPS(Initializer)
134 Пустое тело функции.
```

<a id="sym-1548378"></a>

## FHdrCustomResolveArray2xPS::ShouldCompilePermutation

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 137 · function

```
bool FHdrCustomResolveArray2xPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 137–145

```
139 Если (FHdrCustomResolve2xPS::ShouldCompilePermutation(Parameters))
141   Объявляет — UE::StereoRenderUtils::FStereoShaderAspects Aspects(Parameters.Platform);
142   Возвращает Aspects.IsMobileMultiViewEnabled()
144 Возвращает false
```

<a id="sym-1548379"></a>

## FHdrCustomResolveArray2xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 147 · function

```
void FHdrCustomResolveArray2xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 147–151

```
149 Вызывает FHdrCustomResolve2xPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
150 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_TEXTUREARRAY"), 1)
```

<a id="sym-1548380"></a>

## FHdrCustomResolveArray4xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 156 · prototype

```
FHdrCustomResolveArray4xPS::DECLARE_SHADER_TYPE(FHdrCustomResolveArray4xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548381"></a>

## FHdrCustomResolveArray4xPS::FHdrCustomResolveArray4xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 158 · function

```
FHdrCustomResolveArray4xPS::FHdrCustomResolveArray4xPS()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1548382"></a>

## FHdrCustomResolveArray4xPS::FHdrCustomResolveArray4xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 159 · function

```
FHdrCustomResolveArray4xPS::FHdrCustomResolveArray4xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 159–162

```
160 Инициализирует — : FHdrCustomResolveArray2xPS(Initializer)
161 Пустое тело функции.
```

<a id="sym-1548383"></a>

## FHdrCustomResolveArray4xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 164 · function

```
void FHdrCustomResolveArray4xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 164–170

```
167 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
168 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_4X"), 1)
169 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_TEXTUREARRAY"), 1)
```

<a id="sym-1548384"></a>

## FHdrCustomResolveArray8xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 176 · prototype

```
FHdrCustomResolveArray8xPS::DECLARE_SHADER_TYPE(FHdrCustomResolveArray8xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548385"></a>

## FHdrCustomResolveArray8xPS::FHdrCustomResolveArray8xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 178 · function

```
FHdrCustomResolveArray8xPS::FHdrCustomResolveArray8xPS()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1548386"></a>

## FHdrCustomResolveArray8xPS::FHdrCustomResolveArray8xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 179 · function

```
FHdrCustomResolveArray8xPS::FHdrCustomResolveArray8xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 179–182

```
180 Инициализирует — : FHdrCustomResolveArray2xPS(Initializer)
181 Пустое тело функции.
```

<a id="sym-1548387"></a>

## FHdrCustomResolveArray8xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 184 · function

```
void FHdrCustomResolveArray8xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 184–190

```
187 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
188 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_8X"), 1)
189 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_TEXTUREARRAY"), 1)
```

<a id="sym-1548388"></a>

## FHdrCustomResolveFMask2xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 197 · prototype

```
FHdrCustomResolveFMask2xPS::DECLARE_SHADER_TYPE(FHdrCustomResolveFMask2xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548389"></a>

## FHdrCustomResolveFMask2xPS::FHdrCustomResolveFMask2xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 199 · function

```
FHdrCustomResolveFMask2xPS::FHdrCustomResolveFMask2xPS()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1548390"></a>

## FHdrCustomResolveFMask2xPS::FHdrCustomResolveFMask2xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 200 · function

```
FHdrCustomResolveFMask2xPS::FHdrCustomResolveFMask2xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 200–205

```
201 Инициализирует — : FGlobalShader(Initializer)
203 Вызывает Tex.Bind(Initializer.ParameterMap, TEXT("Tex"), SPF_Mandatory)
204 Вызывает FMaskTex.Bind(Initializer.ParameterMap, TEXT("FMaskTex"), SPF_Optional)
```

<a id="sym-1548391"></a>

## FHdrCustomResolveFMask2xPS::SetParameters

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 207 · function

```
void FHdrCustomResolveFMask2xPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHITexture * Texture2DMS,FRHIShaderResourceView * FMaskSRV)
```

AST · строки 207–211

```
209 Вызывает SetTextureParameter(BatchedParameters, Tex, Texture2DMS)
210 Вызывает SetSRVParameter(BatchedParameters, FMaskTex, FMaskSRV)
```

<a id="sym-1548392"></a>

## FHdrCustomResolveFMask2xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 213 · function

```
void FHdrCustomResolveFMask2xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 213–218

```
215 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
216 Вызывает OutEnvironment.SetDefine(TEXT("HDR_RESOLVE_NUM_SAMPLES"), 2)
217 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_USES_FMASK"), 1)
```

<a id="sym-1548393"></a>

## FHdrCustomResolveFMask2xPS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 221 · prototype

```
FHdrCustomResolveFMask2xPS::LAYOUT_FIELD(FShaderResourceParameter,Tex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548394"></a>

## FHdrCustomResolveFMask2xPS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 222 · prototype

```
FHdrCustomResolveFMask2xPS::LAYOUT_FIELD(FShaderResourceParameter,FMaskTex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548395"></a>

## FHdrCustomResolveFMask4xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 227 · prototype

```
FHdrCustomResolveFMask4xPS::DECLARE_SHADER_TYPE(FHdrCustomResolveFMask4xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548396"></a>

## FHdrCustomResolveFMask4xPS::FHdrCustomResolveFMask4xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 229 · function

```
FHdrCustomResolveFMask4xPS::FHdrCustomResolveFMask4xPS()
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-1548397"></a>

## FHdrCustomResolveFMask4xPS::FHdrCustomResolveFMask4xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 230 · function

```
FHdrCustomResolveFMask4xPS::FHdrCustomResolveFMask4xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 230–235

```
231 Инициализирует — : FGlobalShader(Initializer)
233 Вызывает Tex.Bind(Initializer.ParameterMap, TEXT("Tex"), SPF_Mandatory)
234 Вызывает FMaskTex.Bind(Initializer.ParameterMap, TEXT("FMaskTex"), SPF_Optional)
```

<a id="sym-1548398"></a>

## FHdrCustomResolveFMask4xPS::SetParameters

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 237 · function

```
void FHdrCustomResolveFMask4xPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHITexture * Texture2DMS,FRHIShaderResourceView * FMaskSRV)
```

AST · строки 237–241

```
239 Вызывает SetTextureParameter(BatchedParameters, Tex, Texture2DMS)
240 Вызывает SetSRVParameter(BatchedParameters, FMaskTex, FMaskSRV)
```

<a id="sym-1548399"></a>

## FHdrCustomResolveFMask4xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 243 · function

```
void FHdrCustomResolveFMask4xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 243–248

```
245 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
246 Вызывает OutEnvironment.SetDefine(TEXT("HDR_RESOLVE_NUM_SAMPLES"), 4)
247 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_USES_FMASK"), 1)
```

<a id="sym-1548400"></a>

## FHdrCustomResolveFMask4xPS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 251 · prototype

```
FHdrCustomResolveFMask4xPS::LAYOUT_FIELD(FShaderResourceParameter,Tex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548401"></a>

## FHdrCustomResolveFMask4xPS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 252 · prototype

```
FHdrCustomResolveFMask4xPS::LAYOUT_FIELD(FShaderResourceParameter,FMaskTex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548402"></a>

## FHdrCustomResolveFMask8xPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 258 · prototype

```
FHdrCustomResolveFMask8xPS::DECLARE_SHADER_TYPE(FHdrCustomResolveFMask8xPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1548403"></a>

## FHdrCustomResolveFMask8xPS::FHdrCustomResolveFMask8xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 260 · function

```
FHdrCustomResolveFMask8xPS::FHdrCustomResolveFMask8xPS()
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-1548404"></a>

## FHdrCustomResolveFMask8xPS::FHdrCustomResolveFMask8xPS

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 261 · function

```
FHdrCustomResolveFMask8xPS::FHdrCustomResolveFMask8xPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 261–266

```
262 Инициализирует — : FGlobalShader(Initializer)
264 Вызывает Tex.Bind(Initializer.ParameterMap, TEXT("Tex"), SPF_Mandatory)
265 Вызывает FMaskTex.Bind(Initializer.ParameterMap, TEXT("FMaskTex"), SPF_Optional)
```

<a id="sym-1548405"></a>

## FHdrCustomResolveFMask8xPS::SetParameters

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 268 · function

```
void FHdrCustomResolveFMask8xPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHITexture * Texture2DMS,FRHIShaderResourceView * FMaskSRV)
```

AST · строки 268–272

```
270 Вызывает SetTextureParameter(BatchedParameters, Tex, Texture2DMS)
271 Вызывает SetSRVParameter(BatchedParameters, FMaskTex, FMaskSRV)
```

<a id="sym-1548406"></a>

## FHdrCustomResolveFMask8xPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 274 · function

```
void FHdrCustomResolveFMask8xPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 274–279

```
276 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
277 Вызывает OutEnvironment.SetDefine(TEXT("HDR_RESOLVE_NUM_SAMPLES"), 8)
278 Вызывает OutEnvironment.SetDefine(TEXT("HDR_CUSTOM_RESOLVE_USES_FMASK"), 1)
```

<a id="sym-1548407"></a>

## FHdrCustomResolveFMask8xPS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 282 · prototype

```
FHdrCustomResolveFMask8xPS::LAYOUT_FIELD(FShaderResourceParameter,Tex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548408"></a>

## FHdrCustomResolveFMask8xPS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/HdrCustomResolveShaders.h, строка 283 · prototype

```
FHdrCustomResolveFMask8xPS::LAYOUT_FIELD(FShaderResourceParameter,FMaskTex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548409"></a>

## SHADER_PARAMETER_RDG_BUFFER_SRV

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 24 · prototype

```
SHADER_PARAMETER_RDG_BUFFER_SRV(StructuredBuffer<uint>,InstanceIdsBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-1548410"></a>

## FInstanceCullingContext::GetInstanceIdBufferStride

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 94 · prototype

```
uint32 FInstanceCullingContext::GetInstanceIdBufferStride(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531965)

<a id="sym-1548411"></a>

## FInstanceCullingContext::GetStaticUniformBufferSlot

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 95 · prototype

```
FUniformBufferStaticSlot FInstanceCullingContext::GetStaticUniformBufferSlot(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531963)

<a id="sym-1548412"></a>

## FInstanceCullingContext::FInstanceCullingContext

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 97 · function

```
FInstanceCullingContext::FInstanceCullingContext()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1548413"></a>

## FInstanceCullingContext::FInstanceCullingContext

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 104 · prototype

```
FInstanceCullingContext::FInstanceCullingContext(const TCHAR * PassName,EShaderPlatform ShaderPlatform,FInstanceCullingManager * InInstanceCullingManager,TArrayView<const int32> InViewIds,const TRefCountPtr<IPooledRenderTarget> & InPrevHZB,EInstanceCullingMode InInstanceCullingMode=EInstanceCullingMode::Normal,EInstanceCullingFlags InFlags=EInstanceCullingFlags::None,EBatchProcessingMode InSingleInstanceProcessingMode=EBatchProcessingMode::UnCulled,FSceneCullingRendererHierarchicalCullingQuery * InCullingQuery=nullptr)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531968)

Комментарий исходника

```
Create an instance culling context to process draw commands that can be culled using GPU-Scene.
@param InPrevHZB if non-null enables HZB-occlusion culling for the context (if r.InstanceCulling.OcclusionCull is enabled),
                 NOTE: only one PrevHZB target is allowed accross all passes currently, so either must be atlased or otherwise the same.
```

<a id="sym-1548414"></a>

## FInstanceCullingContext::~FInstanceCullingContext

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 115 · prototype

```
FInstanceCullingContext::~FInstanceCullingContext()
```

[Разбор связанной реализации](symbols-1532.md#sym-1531971)

<a id="sym-1548415"></a>

## FInstanceCullingContext::CreateDummyInstanceCullingUniformBuffer

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 117 · prototype

```
const TRDGUniformBufferRef<FInstanceCullingGlobalUniforms> FInstanceCullingContext::CreateDummyInstanceCullingUniformBuffer(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531992)

<a id="sym-1548416"></a>

## FInstanceCullingContext::IsGPUCullingEnabled

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 119 · prototype

```
bool FInstanceCullingContext::IsGPUCullingEnabled()
```

[Разбор связанной реализации](symbols-1532.md#sym-1531969)

<a id="sym-1548417"></a>

## FInstanceCullingContext::IsOcclusionCullingEnabled

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 120 · prototype

```
bool FInstanceCullingContext::IsOcclusionCullingEnabled()
```

[Разбор связанной реализации](symbols-1532.md#sym-1531970)

<a id="sym-1548418"></a>

## FInstanceCullingContext::ResetCommands

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 125 · prototype

```
void FInstanceCullingContext::ResetCommands(int32 MaxNumCommands)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531972)

Комментарий исходника

```
Call to empty out the culling commands & other culling data.
```

<a id="sym-1548419"></a>

## FInstanceCullingContext::IsEnabled

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 127 · function

```
bool FInstanceCullingContext::IsEnabled() const
```

AST · строки 127–127

```
127 Возвращает bIsEnabled
```

<a id="sym-1548420"></a>

## FInstanceCullingContext::IsInstanceOrderPreservationEnabled

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 129 · prototype

```
bool FInstanceCullingContext::IsInstanceOrderPreservationEnabled() const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531973)

<a id="sym-1548421"></a>

## FInstanceCullingContext::AddInstancesToDrawCommand

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 135 · prototype

```
void FInstanceCullingContext::AddInstancesToDrawCommand(uint32 IndirectArgsOffset,int32 InstanceDataOffset,uint32 RunOffset,uint32 NumInstances,EInstanceFlags InstanceFlags)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531978)

Комментарий исходника

```
Add command to cull a range of instances for the given mesh draw command index.
Multiple commands may add to the same slot, ordering is not preserved.
```

<a id="sym-1548422"></a>

## FInstanceCullingContext::AddInstancesToDrawCommand

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 136 · prototype

```
void FInstanceCullingContext::AddInstancesToDrawCommand(uint32 IndirectArgsOffset,int32 InstanceDataOffset,uint32 RunOffset,uint32 NumInstances,EInstanceFlags InstanceFlags,uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531979)

<a id="sym-1548423"></a>

## FInstanceCullingContext::AddInstanceRunsToDrawCommand

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 142 · prototype

```
void FInstanceCullingContext::AddInstanceRunsToDrawCommand(uint32 IndirectArgsOffset,int32 InstanceDataOffset,const uint32 * Runs,uint32 NumRuns,EInstanceFlags InstanceFlags,uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531980)

Комментарий исходника

```
Command that is executed in the per-view, post-cull pass to gather up the instances belonging to this primitive.
Multiple commands may add to the same slot, ordering is not preserved.
```

<a id="sym-1548424"></a>

## FInstanceCullingContext::AllocateIndirectArgs

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 148 · prototype

```
uint32 FInstanceCullingContext::AllocateIndirectArgs(const FMeshDrawCommand * MeshDrawCommand)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531974)

Комментарий исходника

```
Allocate space for indirect draw call argumens for a given MeshDrawCommand and initialize with draw command data.
TODO: support cached pre-allocated commands.
```

<a id="sym-1548425"></a>

## FInstanceCullingContext::StepInstanceDataOffsetBytes

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 153 · prototype

```
uint32 FInstanceCullingContext::StepInstanceDataOffsetBytes(uint32 NumStepDraws) const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531966)

Комментарий исходника

```
Computes instance data byte offset for a next draw command taking into account platform specifics
```

<a id="sym-1548426"></a>

## FInstanceCullingContext::GetInstanceIdNumElements

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 154 · prototype

```
uint32 FInstanceCullingContext::GetInstanceIdNumElements() const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531967)

<a id="sym-1548427"></a>

## FInstanceCullingContext::BeginAsyncSetup

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 164 · prototype

```
void FInstanceCullingContext::BeginAsyncSetup(SyncPrerequisitesFuncType && InSyncPrerequisitesFunc)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531975)

Комментарий исходника

```
Set up the context to track an async setup process, or some deferred setup work.
The supplied function should do two things, apart from any other processing needed.
  1. wait for the async setup task
  2. Call SetDynamicPrimitiveInstanceOffsets (unless that is achieved somehow else).
```

<a id="sym-1548428"></a>

## FInstanceCullingContext::WaitForSetupTask

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 169 · prototype

```
void FInstanceCullingContext::WaitForSetupTask()
```

[Разбор связанной реализации](symbols-1532.md#sym-1531976)

Комментарий исходника

```
Calls the sync function passed tp BeginAsyncSetup to ensure the setup processing is completed.
```

<a id="sym-1548429"></a>

## FInstanceCullingContext::SetDynamicPrimitiveInstanceOffsets

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 173 · prototype

```
void FInstanceCullingContext::SetDynamicPrimitiveInstanceOffsets(int32 InDynamicInstanceIdOffset,int32 InDynamicInstanceIdNum)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531977)

<a id="sym-1548430"></a>

## FInstanceCullingContext::BuildRenderingCommands

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 178 · prototype

```
void FInstanceCullingContext::BuildRenderingCommands(FRDGBuilder & GraphBuilder,const FGPUScene & GPUScene,int32 InDynamicInstanceIdOffset,int32 InDynamicInstanceIdNum,FInstanceCullingResult & Results)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531997)

Комментарий исходника

```
This version is never deferred, nor async, calling BeginAsyncSetup before this is an error.
```

<a id="sym-1548431"></a>

## FInstanceCullingContext::BuildRenderingCommands

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 191 · prototype

```
void FInstanceCullingContext::BuildRenderingCommands(FRDGBuilder & GraphBuilder,const FGPUScene & GPUScene,FInstanceCullingDrawParams * InstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531998)

Комментарий исходника

```
This BuildRenderingCommands operation may be deferred and merged into a global pass when possible.
Note: InstanceCullingDrawParams is captured by the deferred culling passes and must therefore have a RDG-lifetime.
If BeginAsyncSetup has been called prior to this, the WaitForSetupTask is deferred as long as possible. 
If BeginAsyncSetup was not called, then SetDynamicPrimitiveInstanceOffsets must be called before this.
```

<a id="sym-1548432"></a>

## FInstanceCullingContext::HasCullingCommands

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 196 · prototype

```
bool FInstanceCullingContext::HasCullingCommands() const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531999)

Комментарий исходника

```
Returns true if there are any instances in this context needing to be rendered. Must not be called before WaitForSetupTask if BeginAsyncSetup was called.
```

<a id="sym-1548433"></a>

## FInstanceCullingContext::GetInstanceCullingMode

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 198 · function

```
EInstanceCullingMode FInstanceCullingContext::GetInstanceCullingMode() const
```

AST · строки 198–198

```
198 Возвращает InstanceCullingMode
```

<a id="sym-1548434"></a>

## FInstanceCullingContext::CreateDeferredContext

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 205 · prototype

```
FInstanceCullingDeferredContext * FInstanceCullingContext::CreateDeferredContext(FRDGBuilder & GraphBuilder,const FGPUScene & GPUScene,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532004)

Комментарий исходника

```
Add a batched BuildRenderingCommands pass. Each batch represents a BuildRenderingCommands call from a mesh pass.
Batches are collected as we walk through the main render setup and are executed when RDG Execute or Drain is called.
This implicitly ends the deferred context, so if Drain is used, it should be paired with a new call to BeginDeferredCulling.
```

<a id="sym-1548435"></a>

## FInstanceCullingContext::SetDeferredContextCullingParams

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 210 · prototype

```
void FInstanceCullingContext::SetDeferredContextCullingParams(const FInstanceCullingDeferredContext & DeferredContext,FInstanceCullingDrawParams & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532007)

<a id="sym-1548436"></a>

## FInstanceCullingContext::AddClearIndirectArgInstanceCountPass

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 215 · prototype

```
void FInstanceCullingContext::AddClearIndirectArgInstanceCountPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,FRDGBufferRef DrawIndirectArgsBuffer,TFunction<int32 ()> NumIndirectArgsCallback=TFunction<int32 ()> ())
```

[Разбор связанной реализации](symbols-1533.md#sym-1532011)

Комментарий исходника

```
Helper function to add a pass to zero the instance count in the indirect args.
```

<a id="sym-1548437"></a>

## FInstanceCullingContext::SetupDrawCommands

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 217 · prototype

```
void FInstanceCullingContext::SetupDrawCommands(FMeshCommandOneFrameArray & VisibleMeshDrawCommandsInOut,bool bCompactIdenticalCommands,const FScene * Scene,int32 & MaxInstancesOut,int32 & VisibleMeshDrawCommandsNumOut,int32 & NewPassVisibleMeshDrawCommandsNumOut)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532014)

<a id="sym-1548438"></a>

## FInstanceCullingContext::SubmitDrawCommands

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 226 · prototype

```
void FInstanceCullingContext::SubmitDrawCommands(const FMeshCommandOneFrameArray & VisibleMeshDrawCommands,const FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,const FMeshDrawCommandOverrideArgs & OverrideArgs,int32 StartIndex,int32 NumMeshDrawCommands,uint32 InstanceFactor,FRHICommandList & RHICmdList) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532015)

<a id="sym-1548439"></a>

## FInstanceCullingContext::BuildRenderingCommandsInternal

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 261 · prototype

```
void FInstanceCullingContext::BuildRenderingCommandsInternal(FRDGBuilder & GraphBuilder,const FGPUScene & GPUScene,EAsyncProcessingMode AsyncProcessingMode,FInstanceCullingDrawParams * InstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1532.md#sym-1532000)

<a id="sym-1548440"></a>

## FInstanceCullingContext::FPayloadData::FPayloadData

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 284 · prototype

```
FInstanceCullingContext::FPayloadData::FPayloadData()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548441"></a>

## FInstanceCullingContext::FPayloadData::FPayloadData

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 285 · function

```
FInstanceCullingContext::FPayloadData::FPayloadData(bool bInDynamicInstanceDataOffset,uint32 InIndirectArgsIndex,uint32 InInstanceDataOffset,uint32 InRunInstanceOffset,uint32 InCompactionDataIndex)
```

AST · строки 285–297

```
291 Инициализирует — : bDynamicInstanceDataOffset_IndirectArgsIndex(InIndirectArgsIndex | (bInDynamicInstanceDataOffset ? (1u << 31u) : 0u)) , InstanceDataOffset(InInstanceDataOffset) , RunInstanceOffset(InRunInstanceOffset) , CompactionDataIndex(InCompactionDataIndex)
296 Вызывает checkSlow(InIndirectArgsIndex < (1u << 31u))
```

<a id="sym-1548442"></a>

## FInstanceCullingContext::FCompactionData::FCompactionData

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 310 · prototype

```
FInstanceCullingContext::FCompactionData::FCompactionData()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548443"></a>

## FInstanceCullingContext::FCompactionData::FCompactionData

Source/Runtime/Renderer/Public/InstanceCulling/InstanceCullingContext.h, строка 311 · function

```
FInstanceCullingContext::FCompactionData::FCompactionData(uint32 InNumInstances,uint32 InNumViews,uint32 InBlockOffset,uint32 InIndirectArgsIndex,uint32 InSrcInstanceIdOffset,uint32 InDestInstanceIdOffset)
```

AST · строки 311–326

```
318 Инициализирует — : NumInstances_NumViews(InNumViews | (InNumInstances << NumViewBits)) , BlockOffset(InBlockOffset) , IndirectArgsIndex(InIndirectArgsIndex) , SrcInstanceIdOffset(InSrcInstanceIdOffset) , DestInstanceIdOffset(InDestInstanceIdOffset)
324 Вызывает checkSlow(InNumViews < (1u << NumViewBits))
325 Вызывает checkSlow(InNumInstances < (1u << (32 - NumViewBits)))
```

<a id="sym-1548444"></a>

## FDebugUniformExpressionSet::DECLARE_TYPE_LAYOUT

Source/Runtime/Renderer/Public/MaterialShader.h, строка 27 · prototype

```
FDebugUniformExpressionSet::DECLARE_TYPE_LAYOUT(FDebugUniformExpressionSet,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1548445"></a>

## FDebugUniformExpressionSet::FDebugUniformExpressionSet

Source/Runtime/Renderer/Public/MaterialShader.h, строка 29 · prototype

```
FDebugUniformExpressionSet::FDebugUniformExpressionSet()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543476)

<a id="sym-1548446"></a>

## FDebugUniformExpressionSet::FDebugUniformExpressionSet

Source/Runtime/Renderer/Public/MaterialShader.h, строка 31 · prototype

```
FDebugUniformExpressionSet::FDebugUniformExpressionSet(const FUniformExpressionSet & InUniformExpressionSet)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543477)

<a id="sym-1548447"></a>

## FDebugUniformExpressionSet::InitFromExpressionSet

Source/Runtime/Renderer/Public/MaterialShader.h, строка 34 · prototype

```
void FDebugUniformExpressionSet::InitFromExpressionSet(const FUniformExpressionSet & InUniformExpressionSet)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543478)

Комментарий исходника

```
Initialize from a uniform expression set.
```

<a id="sym-1548448"></a>

## FDebugUniformExpressionSet::Matches

Source/Runtime/Renderer/Public/MaterialShader.h, строка 37 · prototype

```
bool FDebugUniformExpressionSet::Matches(const FUniformExpressionSet & InUniformExpressionSet) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543479)

Комментарий исходника

```
Returns true if the number of uniform expressions matches those with which the debug set was initialized.
```

<a id="sym-1548449"></a>

## FDebugUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Renderer/Public/MaterialShader.h, строка 40 · prototype

```
FDebugUniformExpressionSet::LAYOUT_FIELD(int32,NumPreshaders)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The number of each type of expression contained in the set.
```

<a id="sym-1548450"></a>

## FDebugUniformExpressionSet::LAYOUT_ARRAY

Source/Runtime/Renderer/Public/MaterialShader.h, строка 41 · prototype

```
FDebugUniformExpressionSet::LAYOUT_ARRAY(int32,NumTextureExpressions,NumMaterialTextureParameterTypes)
```

[Одноимённые определения макроса](macros.md#macro-1506)

<a id="sym-1548451"></a>

## FMaterialShaderPermutationParameters::FMaterialShaderPermutationParameters

Source/Runtime/Renderer/Public/MaterialShader.h, строка 48 · function

```
FMaterialShaderPermutationParameters::FMaterialShaderPermutationParameters(EShaderPlatform InPlatform,const FMaterialShaderParameters & InMaterialParameters,int32 InPermutationId,EShaderPermutationFlags InFlags)
```

AST · строки 48–51

```
49 Инициализирует — : FShaderPermutationParameters(InPlatform, InPermutationId, InFlags) , MaterialParameters(InMaterialParameters)
51 Пустое тело функции.
```

<a id="sym-1548452"></a>

## FMaterialShader::FMaterialShader

Source/Runtime/Renderer/Public/MaterialShader.h, строка 64 · prototype

```
FMaterialShader::FMaterialShader()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543480)

<a id="sym-1548453"></a>

## FMaterialShader::FMaterialShader

Source/Runtime/Renderer/Public/MaterialShader.h, строка 66 · prototype

```
FMaterialShader::FMaterialShader(const FMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543481)

<a id="sym-1548454"></a>

## FMaterialShader::GetParameterCollectionBuffer

Source/Runtime/Renderer/Public/MaterialShader.h, строка 68 · prototype

```
FRHIUniformBuffer * FMaterialShader::GetParameterCollectionBuffer(const FGuid & Id,const FSceneInterface * SceneInterface) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543482)

<a id="sym-1548455"></a>

## FMaterialShader::SetViewParameters

Source/Runtime/Renderer/Public/MaterialShader.h, строка 70 · prototype

```
void FMaterialShader::SetViewParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543485)

<a id="sym-1548456"></a>

## FMaterialShader::SetViewParameters

Source/Runtime/Renderer/Public/MaterialShader.h, строка 73 · function

```
void FMaterialShader::SetViewParameters(TRHICommandList & RHICmdList,const ShaderRHIParamRef ShaderRHI,const FSceneView & View,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer)
```

AST · строки 73–78

```
75 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
76 Вызывает SetViewParameters(BatchedParameters, View, ViewUniformBuffer)
77 Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, BatchedParameters)
```

<a id="sym-1548457"></a>

## FMaterialShader::SetParameters

Source/Runtime/Renderer/Public/MaterialShader.h, строка 81 · prototype

```
void FMaterialShader::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial & Material,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543486)

Комментарий исходника

```
Sets pixel parameters that are material specific but not FMeshBatch specific.
```

<a id="sym-1548458"></a>

## FMaterialShader::SetParameters

Source/Runtime/Renderer/Public/MaterialShader.h, строка 88 · prototype

```
void FMaterialShader::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial & Material,const FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543488)

Комментарий исходника

```
Sets pixel parameters that are material specific but not FMeshBatch specific.
```

<a id="sym-1548459"></a>

## FMaterialShader::SetParameters

Source/Runtime/Renderer/Public/MaterialShader.h, строка 96 · function

```
void FMaterialShader::SetParameters(TRHICommandList & RHICmdList,TRHIShader * ShaderRHI,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial & Material,const FSceneView & View)
```

AST · строки 96–106

```
103 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
104 Вызывает SetParameters(BatchedParameters, MaterialRenderProxy, Material, View)
105 Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, BatchedParameters)
```

<a id="sym-1548460"></a>

## FMaterialShader::GetShaderBindings

Source/Runtime/Renderer/Public/MaterialShader.h, строка 108 · prototype

```
void FMaterialShader::GetShaderBindings(const FSceneInterface * Scene,ERHIFeatureLevel::Type FeatureLevel,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543489)

<a id="sym-1548461"></a>

## FMaterialShader::VerifyExpressionAndShaderMaps

Source/Runtime/Renderer/Public/MaterialShader.h, строка 117 · prototype

```
void FMaterialShader::VerifyExpressionAndShaderMaps(const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial & Material,const FUniformExpressionCache * UniformExpressionCache) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543484)

<a id="sym-1548462"></a>

## FMaterialShader::LAYOUT_FIELD

Source/Runtime/Renderer/Public/MaterialShader.h, строка 120 · prototype

```
FMaterialShader::LAYOUT_FIELD(TMemoryImageArray<FShaderUniformBufferParameter>,ParameterCollectionUniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548463"></a>

## FMaterialShader::LAYOUT_FIELD

Source/Runtime/Renderer/Public/MaterialShader.h, строка 122 · prototype

```
FMaterialShader::LAYOUT_FIELD(FShaderUniformBufferParameter,MaterialUniformBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548464"></a>

## FMaterialShader::LAYOUT_FIELD

Source/Runtime/Renderer/Public/MaterialShader.h, строка 123 · prototype

```
FMaterialShader::LAYOUT_FIELD(FShaderUniformBufferParameter,MaterialUniformBufferVS)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548465"></a>

## FMaterialShader::LAYOUT_FIELD

Source/Runtime/Renderer/Public/MaterialShader.h, строка 127 · prototype

```
FMaterialShader::LAYOUT_FIELD(FShaderResourceParameter,VTFeedbackBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Only needed to avoid unbound parameter error
This texture is bound as an UAV (RWTexture) and so it must be bound together with any RT. So it actually bound but not as part of the material
```

<a id="sym-1548466"></a>

## FMaterialShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Renderer/Public/MaterialShader.h, строка 130 · prototype

```
FMaterialShader::LAYOUT_FIELD_EDITORONLY(FDebugUniformExpressionSet,DebugUniformExpressionSet)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1548467"></a>

## FMaterialShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Renderer/Public/MaterialShader.h, строка 131 · prototype

```
FMaterialShader::LAYOUT_FIELD_EDITORONLY(FRHIUniformBufferLayoutInitializer,DebugUniformExpressionUBLayout)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1548468"></a>

## FMaterialShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Renderer/Public/MaterialShader.h, строка 132 · prototype

```
FMaterialShader::LAYOUT_FIELD_EDITORONLY(FMemoryImageString,DebugDescription)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1548469"></a>

## FMeshDrawShaderBindingsLayout::FMeshDrawShaderBindingsLayout

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 24 · function

```
FMeshDrawShaderBindingsLayout::FMeshDrawShaderBindingsLayout(const TShaderRef<FShader> & Shader)
```

AST · строки 24–28

```
25 Инициализирует — : ParameterMapInfo(Shader->ParameterMapInfo)
27 Вызывает check(Shader.IsValid())
```

<a id="sym-1548470"></a>

## FMeshDrawShaderBindingsLayout::GetParameterMapInfo

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 31 · function

```
const FShaderParameterMapInfo & FMeshDrawShaderBindingsLayout::GetParameterMapInfo()
```

Границы Ctags · строки 31–34

```
33 Возвращает ParameterMapInfo
```

<a id="sym-1548471"></a>

## FMeshDrawShaderBindingsLayout::operator ==

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 37 · function

```
bool FMeshDrawShaderBindingsLayout::operator ==(const FMeshDrawShaderBindingsLayout & Rhs) const
```

AST · строки 37–42

```
41 Возвращает &ParameterMapInfo == &Rhs.ParameterMapInfo
```

<a id="sym-1548472"></a>

## FMeshDrawShaderBindingsLayout::GetLooseDataSizeBytes

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 44 · function

```
uint32 FMeshDrawShaderBindingsLayout::GetLooseDataSizeBytes() const
```

AST · строки 44–52

```
46 Объявляет — uint32 DataSize = 0;
47 Перебор — for (const FShaderLooseParameterBufferInfo& Info : ParameterMapInfo.LooseParameterBuffers)
49   Обновляет DataSize операцией += с Info.Size
51 Возвращает DataSize
```

<a id="sym-1548473"></a>

## FMeshDrawShaderBindingsLayout::GetDataSizeBytes

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 54 · function

```
uint32 FMeshDrawShaderBindingsLayout::GetDataSizeBytes() const
```

AST · строки 54–68

```
56 Объявляет — uint32 DataSize = sizeof(void*) * (ParameterMapInfo.UniformBuffers.Num() + ParameterMapInfo.TextureSamplers.Num() + ParameterMapInfo.SRVs.Num());
62 Обновляет DataSize операцией += с FMath::DivideAndRoundUp(ParameterMapInfo.SRVs.Num(), 8)
64 Обновляет DataSize операцией += с GetLooseDataSizeBytes()
67 Возвращает Align(DataSize, sizeof(void*))
```

<a id="sym-1548474"></a>

## FMeshDrawShaderBindingsLayout::GetUniformBufferOffset

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 73 · function

```
uint32 FMeshDrawShaderBindingsLayout::GetUniformBufferOffset() const
```

AST · строки 73–76

```
75 Возвращает 0
```

<a id="sym-1548475"></a>

## FMeshDrawShaderBindingsLayout::GetSamplerOffset

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 78 · function

```
uint32 FMeshDrawShaderBindingsLayout::GetSamplerOffset() const
```

AST · строки 78–81

```
80 Возвращает ParameterMapInfo.UniformBuffers.Num() * sizeof(FRHIUniformBuffer*)
```

<a id="sym-1548476"></a>

## FMeshDrawShaderBindingsLayout::GetSRVOffset

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 83 · function

```
uint32 FMeshDrawShaderBindingsLayout::GetSRVOffset() const
```

AST · строки 83–87

```
85 Возвращает GetSamplerOffset() + ParameterMapInfo.TextureSamplers.Num() * sizeof(FRHISamplerState*)
```

<a id="sym-1548477"></a>

## FMeshDrawShaderBindingsLayout::GetSRVTypeOffset

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 89 · function

```
uint32 FMeshDrawShaderBindingsLayout::GetSRVTypeOffset() const
```

AST · строки 89–93

```
91 Возвращает GetSRVOffset() + ParameterMapInfo.SRVs.Num() * sizeof(FRHIShaderResourceView*)
```

<a id="sym-1548478"></a>

## FMeshDrawShaderBindingsLayout::GetLooseDataOffset

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 95 · function

```
uint32 FMeshDrawShaderBindingsLayout::GetLooseDataOffset() const
```

AST · строки 95–99

```
97 Возвращает GetSRVTypeOffset() + FMath::DivideAndRoundUp(ParameterMapInfo.SRVs.Num(), 8)
```

<a id="sym-1548479"></a>

## FMeshDrawSingleShaderBindings::FMeshDrawSingleShaderBindings

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 108 · function

```
FMeshDrawSingleShaderBindings::FMeshDrawSingleShaderBindings(const FMeshDrawShaderBindingsLayout & InLayout,uint8 * InData)
```

AST · строки 108–112

```
108 Инициализирует — : FMeshDrawShaderBindingsLayout(InLayout)
111 Записывает в Data значение InData
```

<a id="sym-1548480"></a>

## FMeshDrawSingleShaderBindings::Add

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 115 · function

```
void FMeshDrawSingleShaderBindings::Add(const TShaderUniformBufferParameter<UniformBufferStructType> & Parameter,const TUniformBufferRef<UniformBufferStructType> & Value)
```

AST · строки 115–124

```
117 Вызывает checkfSlow(Parameter.IsInitialized(), TEXT("Parameter was not serialized"))
119 Если (Parameter.IsBound())
121   Вызывает checkf(Value.GetReference(), TEXT("Attempted to set null uniform buffer for type %s"), UniformBufferStructType::FTypeInfo::GetStructMetadata()->GetStructTypeName())
122   Вызывает WriteBindingUniformBuffer(Value.GetReference(), Parameter.GetBaseIndex())
```

<a id="sym-1548481"></a>

## FMeshDrawSingleShaderBindings::Add

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 127 · function

```
void FMeshDrawSingleShaderBindings::Add(const TShaderUniformBufferParameter<UniformBufferStructType> & Parameter,const TUniformBuffer<UniformBufferStructType> & Value)
```

AST · строки 127–136

```
129 Вызывает checkfSlow(Parameter.IsInitialized(), TEXT("Parameter was not serialized"))
131 Если (Parameter.IsBound())
133   Вызывает checkf(Value.GetUniformBufferRHI(), TEXT("Attempted to set null uniform buffer for type %s"), UniformBufferStructType::FTypeInfo::GetStructMetadata()->GetStructTypeName())
134   Вызывает WriteBindingUniformBuffer(Value.GetUniformBufferRHI(), Parameter.GetBaseIndex())
```

<a id="sym-1548482"></a>

## FMeshDrawSingleShaderBindings::Add

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 138 · function

```
void FMeshDrawSingleShaderBindings::Add(const FShaderUniformBufferParameter & Parameter,const FRHIUniformBuffer * Value)
```

AST · строки 138–147

```
140 Вызывает checkfSlow(Parameter.IsInitialized(), TEXT("Parameter was not serialized"))
142 Если (Parameter.IsBound())
144   Вызывает checkf(Value, TEXT("Attempted to set null uniform buffer"))
145   Вызывает WriteBindingUniformBuffer(Value, Parameter.GetBaseIndex())
```

<a id="sym-1548483"></a>

## FMeshDrawSingleShaderBindings::Add

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 149 · function

```
void FMeshDrawSingleShaderBindings::Add(FShaderResourceParameter Parameter,FRHIShaderResourceView * Value)
```

AST · строки 149–158

```
151 Вызывает checkfSlow(Parameter.IsInitialized(), TEXT("Parameter was not serialized"))
153 Если (Parameter.IsBound())
155   Вызывает checkf(Value, TEXT("Attempted to set null SRV on slot %u"), Parameter.GetBaseIndex())
156   Вызывает WriteBindingSRV(Value, Parameter.GetBaseIndex())
```

<a id="sym-1548484"></a>

## FMeshDrawSingleShaderBindings::Add

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 160 · function

```
void FMeshDrawSingleShaderBindings::Add(FShaderResourceParameter SamplerParameter,FRHISamplerState * SamplerStateRHI)
```

AST · строки 160–169

```
162 Вызывает checkfSlow(SamplerParameter.IsInitialized(), TEXT("Parameter was not serialized"))
164 Если (SamplerParameter.IsBound())
166   Вызывает checkf(SamplerStateRHI, TEXT("Attempted to set null Sampler on slot %u"), SamplerParameter.GetBaseIndex())
167   Вызывает WriteBindingSampler(SamplerStateRHI, SamplerParameter.GetBaseIndex())
```

<a id="sym-1548485"></a>

## FMeshDrawSingleShaderBindings::Add

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 171 · function

```
void FMeshDrawSingleShaderBindings::Add(FShaderResourceParameter TextureParameter,FRHITexture * TextureRHI)
```

AST · строки 171–180

```
173 Вызывает checkfSlow(TextureParameter.IsInitialized(), TEXT("Parameter was not serialized"))
175 Если (TextureParameter.IsBound())
177   Вызывает checkf(TextureRHI, TEXT("Attempted to set null Texture on slot %u"), TextureParameter.GetBaseIndex())
178   Вызывает WriteBindingTexture(TextureRHI, TextureParameter.GetBaseIndex())
```

<a id="sym-1548486"></a>

## FMeshDrawSingleShaderBindings::AddTexture

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 182 · function

```
void FMeshDrawSingleShaderBindings::AddTexture(FShaderResourceParameter TextureParameter,FShaderResourceParameter SamplerParameter,FRHISamplerState * SamplerStateRHI,FRHITexture * TextureRHI)
```

AST · строки 182–190

```
188 Вызывает Add(TextureParameter, TextureRHI)
189 Вызывает Add(SamplerParameter, SamplerStateRHI)
```

<a id="sym-1548487"></a>

## FMeshDrawSingleShaderBindings::Add

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 193 · function

```
void FMeshDrawSingleShaderBindings::Add(FShaderParameter Parameter,const ParameterType & Value)
```

AST с фрагментами · строки 193–239

```
195 Операция — static_assert(!TIsUECoreVariant<ParameterType, double>::Value, "FMeshDrawSingleShaderBindings cannot Add double core variants! Switch to float variant.");
196 Операция — static_assert(!TIsUECoreVariant<typename std::remove_pointer<typename TDecay<ParameterType>::Type>::type, double>::Value, "FMeshDrawSingleShaderBindings cannot Add double core variants! Switch to float variant.");
197 Операция — static_assert(!TIsPointer<ParameterType>::Value, "Passing by pointer is not valid.");
198 Вызывает checkfSlow(Parameter.IsInitialized(), TEXT("Parameter was not serialized"))
200 Если (Parameter.IsBound())
202   Объявляет — bool bFoundParameter = false;
203   Объявляет — uint8* LooseDataOffset = GetLooseDataStart();
205   Объявляет — TArrayView<const FShaderLooseParameterBufferInfo> LooseParameterBuffers(ParameterMapInfo.LooseParameterBuffers);
206   Цикл — for (int32 LooseBufferIndex = 0; LooseBufferIndex < LooseParameterBuffers.Num(); LooseBufferIndex++)
208     Объявляет — const FShaderLooseParameterBufferInfo& LooseParameterBuffer = LooseParameterBuffers[LooseBufferIndex];
210     Если (LooseParameterBuffer.BaseIndex == Parameter.GetBufferIndex())
212       Объявляет — TArrayView<const FShaderLooseParameterInfo> Parameters(LooseParameterBuffer.Parameters);
213       Цикл — for (int32 LooseParameterIndex = 0; LooseParameterIndex < Parameters.Num(); LooseParameterIndex++)
215         Объявляет — const FShaderLooseParameterInfo LooseParameter = Parameters[LooseParameterIndex];
217         Если (Parameter.GetBaseIndex() == LooseParameter.BaseIndex)
219           Вызывает checkSlow(Parameter.GetNumBytes() == LooseParameter.Size)
220           Вызывает ensureMsgf(sizeof(ParameterType) == Parameter.GetNumBytes(), TEXT("Size mismatch between the value being set and the size the shader requires.  Setting %" SIZE_T_FMT " bytes on loose parameter at BaseIndex %u, which requires %u bytes.  This can cause GPU hangs, depending on usage."), sizeof(ParameterType), Parameter.GetBaseIndex(), Parameter.GetNumBytes())
221           Объявляет — const int32 NumBytesToSet = FMath::Min<int32>(sizeof(ParameterType), Parameter.GetNumBytes());
222           Вызывает FMemory::Memcpy(LooseDataOffset, &Value, NumBytesToSet)
223           Объявляет — const int32 NumBytesToClear = FMath::Min<int32>(0, Parameter.GetNumBytes() - NumBytesToSet);
224           Вызывает FMemory::Memset(LooseDataOffset + NumBytesToSet, 0x00, NumBytesToClear)
225           Записывает в bFoundParameter значение true
226           Выходит из ближайшего цикла или switch — break;
229         Обновляет LooseDataOffset операцией += с LooseParameter.Size
231       Выходит из ближайшего цикла или switch — break;
234     Обновляет LooseDataOffset операцией += с LooseParameterBuffer.Size
237   Вызывает checkfSlow(bFoundParameter, TEXT("Attempted to set loose parameter at BaseIndex %u, Size %u which was never in the shader's parameter map."), Parameter.GetBaseIndex(), Parameter.GetNumBytes())
```

<a id="sym-1548488"></a>

## FMeshDrawSingleShaderBindings::GetUniformBufferStart

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 244 · function

```
const FRHIUniformBuffer ** FMeshDrawSingleShaderBindings::GetUniformBufferStart() const
```

AST · строки 244–247

```
246 Возвращает (const FRHIUniformBuffer**)(Data + GetUniformBufferOffset())
```

<a id="sym-1548489"></a>

## FMeshDrawSingleShaderBindings::GetSamplerStart

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 249 · function

```
FRHISamplerState ** FMeshDrawSingleShaderBindings::GetSamplerStart() const
```

AST · строки 249–253

```
251 Объявляет — uint8* SamplerDataStart = Data + GetSamplerOffset();
252 Возвращает (FRHISamplerState**)SamplerDataStart
```

<a id="sym-1548490"></a>

## FMeshDrawSingleShaderBindings::GetSRVStart

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 255 · function

```
FRHIResource ** FMeshDrawSingleShaderBindings::GetSRVStart() const
```

AST · строки 255–260

```
257 Объявляет — uint8* SRVDataStart = Data + GetSRVOffset();
258 Вызывает checkfSlow(Align(*SRVDataStart, sizeof(void*)) == *SRVDataStart, TEXT("FMeshDrawSingleShaderBindings should have been laid out so that stored pointers are aligned"))
259 Возвращает (FRHIResource**)SRVDataStart
```

<a id="sym-1548491"></a>

## FMeshDrawSingleShaderBindings::GetSRVTypeStart

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 262 · function

```
uint8 * FMeshDrawSingleShaderBindings::GetSRVTypeStart() const
```

AST · строки 262–266

```
264 Объявляет — uint8* SRVTypeDataStart = Data + GetSRVTypeOffset();
265 Возвращает SRVTypeDataStart
```

<a id="sym-1548492"></a>

## FMeshDrawSingleShaderBindings::GetLooseDataStart

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 268 · function

```
uint8 * FMeshDrawSingleShaderBindings::GetLooseDataStart() const
```

AST · строки 268–272

```
270 Объявляет — uint8* LooseDataStart = Data + GetLooseDataOffset();
271 Возвращает LooseDataStart
```

<a id="sym-1548493"></a>

## FMeshDrawSingleShaderBindings::FindSortedArrayBaseIndex

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 275 · function

```
int FMeshDrawSingleShaderBindings::FindSortedArrayBaseIndex(const TConstArrayView<ElementType> & Array,uint32 BaseIndex)
```

AST · строки 275–304

```
277 Объявляет — int Index = 0;
278 Объявляет — int Size = Array.Num();
281 Цикл с условием — while (Size > 8)
283   Объявляет — const int LeftoverSize = Size % 2;
284   Записывает в Size значение Size / 2
286   Объявляет — const int CheckIndex = Index + Size;
287   Объявляет — const int IndexIfLess = CheckIndex + LeftoverSize;
289   Записывает в Index значение Array[CheckIndex].BaseIndex < BaseIndex ? IndexIfLess : Index
293 Объявляет — const int ArrayEnd = FMath::Min(Index + Size + 1, Array.Num());
294 Цикл с условием — while (Index < ArrayEnd)
296   Если (Array[Index].BaseIndex == BaseIndex)
298     Возвращает Index
300   Операция — Index++
303 Возвращает -1
```

<a id="sym-1548494"></a>

## FMeshDrawSingleShaderBindings::WriteBindingUniformBuffer

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 306 · function

```
void FMeshDrawSingleShaderBindings::WriteBindingUniformBuffer(const FRHIUniformBuffer * Value,uint32 BaseIndex)
```

AST · строки 306–315

```
308 Объявляет — int32 FoundIndex = FindSortedArrayBaseIndex(MakeArrayView(ParameterMapInfo.UniformBuffers), BaseIndex);
309 Если (FoundIndex >= 0)
311   Записывает в GetUniformBufferStart()[FoundIndex] значение Value
314 Вызывает checkfSlow(FoundIndex >= 0, TEXT("Attempted to set a uniform buffer at BaseIndex %u which was never in the shader's parameter map."), BaseIndex)
```

<a id="sym-1548495"></a>

## FMeshDrawSingleShaderBindings::WriteBindingSampler

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 317 · function

```
void FMeshDrawSingleShaderBindings::WriteBindingSampler(FRHISamplerState * Value,uint32 BaseIndex)
```

AST · строки 317–326

```
319 Объявляет — int32 FoundIndex = FindSortedArrayBaseIndex(MakeArrayView(ParameterMapInfo.TextureSamplers), BaseIndex);
320 Если (FoundIndex >= 0)
322   Записывает в GetSamplerStart()[FoundIndex] значение Value
325 Вызывает checkfSlow(FoundIndex >= 0, TEXT("Attempted to set a texture sampler at BaseIndex %u which was never in the shader's parameter map."), BaseIndex)
```

<a id="sym-1548496"></a>

## FMeshDrawSingleShaderBindings::WriteBindingSRV

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 328 · function

```
void FMeshDrawSingleShaderBindings::WriteBindingSRV(FRHIShaderResourceView * Value,uint32 BaseIndex)
```

AST · строки 328–340

```
330 Объявляет — int32 FoundIndex = FindSortedArrayBaseIndex(MakeArrayView(ParameterMapInfo.SRVs), BaseIndex);
331 Если (FoundIndex >= 0)
333   Объявляет — uint32 TypeByteIndex = FoundIndex / 8;
334   Объявляет — uint32 TypeBitIndex = FoundIndex % 8;
335   Обновляет GetSRVTypeStart()[TypeByteIndex] операцией |= с 1 << TypeBitIndex
336   Записывает в GetSRVStart()[FoundIndex] значение Value
339 Вызывает checkfSlow(FoundIndex >= 0, TEXT("Attempted to set SRV at BaseIndex %u which was never in the shader's parameter map."), BaseIndex)
```

<a id="sym-1548497"></a>

## FMeshDrawSingleShaderBindings::WriteBindingTexture

Source/Runtime/Renderer/Public/MeshDrawShaderBindings.h, строка 342 · function

```
void FMeshDrawSingleShaderBindings::WriteBindingTexture(FRHITexture * Value,uint32 BaseIndex)
```

AST · строки 342–351

```
344 Объявляет — int32 FoundIndex = FindSortedArrayBaseIndex(MakeArrayView(ParameterMapInfo.SRVs), BaseIndex);
345 Если (FoundIndex >= 0)
347   Записывает в GetSRVStart()[FoundIndex] значение Value
350 Вызывает checkfSlow(FoundIndex >= 0, TEXT("Attempted to set Texture at BaseIndex %u which was never in the shader's parameter map."), BaseIndex)
```

<a id="sym-1548498"></a>

## GetMeshEdgesViewSettings

Source/Runtime/Renderer/Public/MeshEdges.h, строка 20 · prototype

```
const FMeshEdgesViewSettings & GetMeshEdgesViewSettings(const FSceneView & View)
```

Комментарий исходника

```
Retrieve settings for how MeshEdges should be rendered for the specified view.
The returned object reference is owned by the ViewFamily and may be invalidated
when the number of views changes. Do not cache.
```

<a id="sym-1548499"></a>

## GetMeshEdgesViewSettings

Source/Runtime/Renderer/Public/MeshEdges.h, строка 21 · prototype

```
FMeshEdgesViewSettings & GetMeshEdgesViewSettings(FSceneView & View)
```

Реализация для этой записи пока не установлена.

<a id="sym-1548500"></a>

## FMeshEdgesViewFamilySettings::__anon8dabdaf70102

Source/Runtime/Renderer/Public/MeshEdges.h, строка 25 · function

```
FMeshEdgesViewFamilySettings::__anon8dabdaf70102(auto&)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Пустое тело функции.
```

<a id="sym-1548501"></a>

## GetMeshEdgesViewFamilySettings

Source/Runtime/Renderer/Public/MeshEdges.h, строка 28 · prototype

```
const FMeshEdgesViewFamilySettings & GetMeshEdgesViewFamilySettings(const FSceneViewFamily & ViewFamily)
```

Реализация для этой записи пока не установлена.

<a id="sym-1548502"></a>

## GetMeshEdgesViewFamilySettings

Source/Runtime/Renderer/Public/MeshEdges.h, строка 29 · prototype

```
FMeshEdgesViewFamilySettings & GetMeshEdgesViewFamilySettings(FSceneViewFamily & ViewFamily)
```

Реализация для этой записи пока не установлена.

<a id="sym-1548503"></a>

## FMeshMaterialShaderElementData::InitializeMeshMaterialData

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 27 · prototype

```
void FMeshMaterialShaderElementData::InitializeMeshMaterialData()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543473)

<a id="sym-1548504"></a>

## FMeshMaterialShaderElementData::InitializeMeshMaterialData

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 28 · prototype

```
void FMeshMaterialShaderElementData::InitializeMeshMaterialData(const FSceneView * SceneView,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMeshBatch & RESTRICT MeshBatch,int32 StaticMeshId,bool bAllowStencilDither)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543475)

<a id="sym-1548505"></a>

## FMeshMaterialShaderElementData::InitializeMeshMaterialData

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 29 · prototype

```
void FMeshMaterialShaderElementData::InitializeMeshMaterialData(const FSceneView * SceneView,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,bool bDitheredLODTransition,bool bAllowStencilDither)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543474)

<a id="sym-1548506"></a>

## FMeshMaterialShaderPermutationParameters::FMeshMaterialShaderPermutationParameters

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 37 · function

```
FMeshMaterialShaderPermutationParameters::FMeshMaterialShaderPermutationParameters(EShaderPlatform InPlatform,const FMaterialShaderParameters & InMaterialParameters,const FVertexFactoryType * InVertexFactoryType,int32 InPermutationId,EShaderPermutationFlags InFlags)
```

AST · строки 37–40

```
38 Инициализирует — : FMaterialShaderPermutationParameters(InPlatform, InMaterialParameters, InPermutationId, InFlags) , VertexFactoryType(InVertexFactoryType)
40 Пустое тело функции.
```

<a id="sym-1548507"></a>

## FVertexFactoryShaderPermutationParameters::FVertexFactoryShaderPermutationParameters

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 51 · function

```
FVertexFactoryShaderPermutationParameters::FVertexFactoryShaderPermutationParameters(EShaderPlatform InPlatform,const FMaterialShaderParameters & InMaterialParameters,const FVertexFactoryType * InVertexFactoryType,const FShaderType * InShaderType,EShaderPermutationFlags InFlags)
```

AST · строки 51–63

```
58 Инициализирует — : ShaderType(InShaderType) , VertexFactoryType(InVertexFactoryType) , MaterialParameters(InMaterialParameters) , Platform(InPlatform) , Flags(InFlags)
63 Пустое тело функции.
```

<a id="sym-1548508"></a>

## FMeshMaterialShader::FMeshMaterialShader

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 74 · function

```
FMeshMaterialShader::FMeshMaterialShader()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1548509"></a>

## FMeshMaterialShader::FMeshMaterialShader

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 76 · prototype

```
FMeshMaterialShader::FMeshMaterialShader(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543490)

<a id="sym-1548510"></a>

## FMeshMaterialShader::GetShaderBindings

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 78 · prototype

```
void FMeshMaterialShader::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FMeshMaterialShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543491)

<a id="sym-1548511"></a>

## FMeshMaterialShader::GetElementShaderBindings

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 87 · prototype

```
void FMeshMaterialShader::GetElementShaderBindings(const FShaderMapPointerTable & PointerTable,const FScene * Scene,const FSceneView * ViewIfDynamicMeshCommand,const FVertexFactory * VertexFactory,const EVertexInputStreamType InputStreamType,const FStaticFeatureLevel FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMeshBatch & MeshBatch,const FMeshBatchElement & BatchElement,const FMeshMaterialShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543492)

<a id="sym-1548512"></a>

## FMeshMaterialShader::GetElementShaderBindings

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 102 · function

```
void FMeshMaterialShader::GetElementShaderBindings(const TShaderRefBase<ShaderType,PointerTableType> & Shader,const FScene * Scene,const FSceneView * ViewIfDynamicMeshCommand,const FVertexFactory * VertexFactory,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMeshBatch & MeshBatch,const FMeshBatchElement & BatchElement,const ShaderElementDataType & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams)
```

AST · строки 102–116

```
115 Вызывает Shader->GetElementShaderBindings(Shader.GetPointerTable(), Scene, ViewIfDynamicMeshCommand, VertexFactory, InputStreamType, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, ShaderBindings, VertexStreams)
```

<a id="sym-1548513"></a>

## FMeshMaterialShader::WriteFrozenVertexFactoryParameters

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 119 · prototype

```
void FMeshMaterialShader::WriteFrozenVertexFactoryParameters(FMemoryImageWriter & Writer,const TMemoryImagePtr<FVertexFactoryShaderParameters> & InVertexFactoryParameters) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543493)

<a id="sym-1548514"></a>

## FMeshMaterialShader::LAYOUT_FIELD_WITH_WRITER

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 120 · prototype

```
FMeshMaterialShader::LAYOUT_FIELD_WITH_WRITER(TMemoryImagePtr<FVertexFactoryShaderParameters>,VertexFactoryParameters,WriteFrozenVertexFactoryParameters)
```

[Одноимённые определения макроса](macros.md#macro-1511)

<a id="sym-1548515"></a>

## FMeshMaterialShader::LAYOUT_FIELD

Source/Runtime/Renderer/Public/MeshMaterialShader.h, строка 123 · prototype

```
FMeshMaterialShader::LAYOUT_FIELD(FShaderUniformBufferParameter,PassUniformBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1548516"></a>

## GetMeshPassName

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 114 · function

```
const TCHAR * GetMeshPassName(EMeshPass::Type MeshPass)
```

AST · строки 114–173

```
116 Выбор ветви — switch (MeshPass)
118   Ветка EMeshPass::DepthPass
118     Возвращает TEXT("DepthPass")
119   Ветка EMeshPass::SecondStageDepthPass
119     Возвращает TEXT("SecondStageDepthPass")
120   Ветка EMeshPass::BasePass
120     Возвращает TEXT("BasePass")
121   Ветка EMeshPass::AnisotropyPass
121     Возвращает TEXT("AnisotropyPass")
122   Ветка EMeshPass::SkyPass
122     Возвращает TEXT("SkyPass")
123   Ветка EMeshPass::SingleLayerWaterPass
123     Возвращает TEXT("SingleLayerWaterPass")
124   Ветка EMeshPass::SingleLayerWaterDepthPrepass
124     Возвращает TEXT("SingleLayerWaterDepthPrepass")
125   Ветка EMeshPass::CSMShadowDepth
125     Возвращает TEXT("CSMShadowDepth")
126   Ветка EMeshPass::VSMShadowDepth
126     Возвращает TEXT("VSMShadowDepth")
127   Ветка EMeshPass::OnePassPointLightShadowDepth
127     Возвращает TEXT("OnePassPointLightShadowDepth")
128   Ветка EMeshPass::Distortion
128     Возвращает TEXT("Distortion")
129   Ветка EMeshPass::Velocity
129     Возвращает TEXT("Velocity")
130   Ветка EMeshPass::TranslucentVelocity
130     Возвращает TEXT("TranslucentVelocity")
131   Ветка EMeshPass::TranslucentVelocityClippedDepth
131     Возвращает TEXT("TranslucentVelocityClippedDepth")
132   Ветка EMeshPass::TranslucencyStandard
132     Возвращает TEXT("TranslucencyStandard")
133   Ветка EMeshPass::TranslucencyStandardModulate
133     Возвращает TEXT("TranslucencyStandardModulate")
134   Ветка EMeshPass::TranslucencyAfterDOF
134     Возвращает TEXT("TranslucencyAfterDOF")
135   Ветка EMeshPass::TranslucencyAfterDOFModulate
135     Возвращает TEXT("TranslucencyAfterDOFModulate")
136   Ветка EMeshPass::TranslucencyAfterMotionBlur
136     Возвращает TEXT("TranslucencyAfterMotionBlur")
137   Ветка EMeshPass::TranslucencyHoldout
137     Возвращает TEXT("TranslucencyHoldout")
138   Ветка EMeshPass::TranslucencyAll
138     Возвращает TEXT("TranslucencyAll")
139   Ветка EMeshPass::LightmapDensity
139     Возвращает TEXT("LightmapDensity")
140   Ветка EMeshPass::DebugViewMode
140     Возвращает TEXT("DebugViewMode")
141   Ветка EMeshPass::CustomDepth
141     Возвращает TEXT("CustomDepth")
142   Ветка EMeshPass::MobileBasePassCSM
142     Возвращает TEXT("MobileBasePassCSM")
143   Ветка EMeshPass::VirtualTexture
143     Возвращает TEXT("VirtualTexture")
144   Ветка EMeshPass::LumenCardCapture
144     Возвращает TEXT("LumenCardCapture")
145   Ветка EMeshPass::LumenCardNanite
145     Возвращает TEXT("LumenCardNanite")
146   Ветка EMeshPass::LumenTranslucencyRadianceCacheMark
146     Возвращает TEXT("LumenTranslucencyRadianceCacheMark")
147   Ветка EMeshPass::FrontLayerTranslucencyGBuffer
147     Возвращает TEXT("FrontLayerTranslucencyGBuffer")
148   Ветка EMeshPass::DitheredLODFadingOutMaskPass
148     Возвращает TEXT("DitheredLODFadingOutMaskPass")
149   Ветка EMeshPass::NaniteMeshPass
149     Возвращает TEXT("NaniteMeshPass")
150   Ветка EMeshPass::MeshDecal_DBuffer
150     Возвращает TEXT("MeshDecal_DBuffer")
151   Ветка EMeshPass::MeshDecal_SceneColorAndGBuffer
151     Возвращает TEXT("MeshDecal_SceneColorAndGBuffer")
152   Ветка EMeshPass::MeshDecal_SceneColorAndGBufferNoNormal
152     Возвращает TEXT("MeshDecal_SceneColorAndGBufferNoNormal")
153   Ветка EMeshPass::MeshDecal_SceneColor
153     Возвращает TEXT("MeshDecal_SceneColor")
154   Ветка EMeshPass::MeshDecal_AmbientOcclusion
154     Возвращает TEXT("MeshDecal_AmbientOcclusion")
155   Ветка EMeshPass::WaterInfoTextureDepthPass
155     Возвращает TEXT("WaterInfoTextureDepthPass")
156   Ветка EMeshPass::WaterInfoTexturePass
156     Возвращает TEXT("WaterInfoTexturePass")
157   Ветка препроцессора — #if WITH_EDITOR
158     Ветка EMeshPass::HitProxy
158       Возвращает TEXT("HitProxy")
159     Ветка EMeshPass::HitProxyOpaqueOnly
159       Возвращает TEXT("HitProxyOpaqueOnly")
160     Ветка EMeshPass::EditorLevelInstance
160       Возвращает TEXT("EditorLevelInstance")
161     Ветка EMeshPass::EditorSelection
161       Возвращает TEXT("EditorSelection")
165 Ветка препроцессора — #if WITH_EDITOR
166   Операция — static_assert(EMeshPass::Num == 39 + 4, "Need to update switch(MeshPass) after changing EMeshPass");
167   Ветка препроцессора — #else
168     Операция — static_assert(EMeshPass::Num == 39, "Need to update switch(MeshPass) after changing EMeshPass");
171 Вызывает checkf(0, TEXT("Missing case for EMeshPass %u"), (uint32)MeshPass)
172 Возвращает nullptr
```

<a id="sym-1548517"></a>

## FMeshPassMask::FMeshPassMask

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 179 · function

```
FMeshPassMask::FMeshPassMask()
```

AST · строки 179–182

```
180 Инициализирует — : Data(0)
181 Пустое тело функции.
```

<a id="sym-1548518"></a>

## FMeshPassMask::Set

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 184 · function

```
void FMeshPassMask::Set(EMeshPass::Type Pass)
```

AST · строки 184–187

```
186 Обновляет Data операцией |= с (uint64(1) << Pass)
```

<a id="sym-1548519"></a>

## FMeshPassMask::Get

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 189 · function

```
bool FMeshPassMask::Get(EMeshPass::Type Pass) const
```

AST · строки 189–192

```
191 Возвращает !!(Data & (uint64(1) << Pass))
```

<a id="sym-1548520"></a>

## FMeshPassMask::SkipEmpty

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 194 · function

```
EMeshPass::Type FMeshPassMask::SkipEmpty(EMeshPass::Type Pass) const
```

AST · строки 194–198

```
196 Объявляет — uint64 Mask = 0xFFffFFffFFffFFffULL << Pass;
197 Возвращает EMeshPass::Type(FMath::Min<uint64>(EMeshPass::Num, FMath::CountTrailingZeros64(Data & Mask)))
```

<a id="sym-1548521"></a>

## FMeshPassMask::GetNum

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 200 · function

```
int FMeshPassMask::GetNum()
```

Возвращает результат FMath::CountBits64 с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает FMath::CountBits64(Data)
```

<a id="sym-1548522"></a>

## FMeshPassMask::AppendTo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 205 · function

```
void FMeshPassMask::AppendTo(FMeshPassMask & Mask) const
```

AST · строки 205–208

```
207 Обновляет Mask.Data операцией |= с Data
```

<a id="sym-1548523"></a>

## FMeshPassMask::Reset

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 210 · function

```
void FMeshPassMask::Reset()
```

Выполняет присваивание Data из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в Data значение 0
```

<a id="sym-1548524"></a>

## FMeshPassMask::IsEmpty

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 215 · function

```
bool FMeshPassMask::IsEmpty() const
```

Результат определяет оператор == для левого операнда Data и правого операнда 0.

AST · строки 215–218

```
217 Возвращает Data == 0
```

<a id="sym-1548525"></a>

## FMinimalBoundShaderStateInput::FMinimalBoundShaderStateInput

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 225 · function

```
FMinimalBoundShaderStateInput::FMinimalBoundShaderStateInput()
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1548526"></a>

## FMinimalBoundShaderStateInput::FMinimalBoundShaderStateInput

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 227 · function

```
FMinimalBoundShaderStateInput::FMinimalBoundShaderStateInput(const FMinimalBoundShaderStateInput & Other)
```

AST · строки 227–254

```
228 Инициализирует — : VertexDeclarationRHI(Other.VertexDeclarationRHI) , CachedVertexShader(Other.CachedVertexShader.load(std::memory_order_relaxed)) , CachedPixelShader(Other.CachedPixelShader) , bAllShaderAreLoaded(Other.bAllShaderAreLoaded) #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS , CachedGeometryShader(Other.CachedGeometryShader) #endif #if PLATFORM_SUPPORTS_MESH_SHADERS , CachedMeshShader(Other.CachedMeshShader) #endif , VertexShaderResource(Other.VertexShaderResource) , PixelShaderResource(Other.PixelShaderResource) #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS , GeometryShaderResource(Other.GeometryShaderResource) #endif #if PLATFORM_SUPPORTS_MESH_SHADERS , MeshShaderResource(Other.MeshShaderResource) #endif , VertexShaderIndex(Other.VertexShaderIndex) , PixelShaderIndex(Other.PixelShaderIndex) #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS , GeometryShaderIndex(Other.GeometryShaderIndex) #endif #if PLATFORM_SUPPORTS_MESH_SHADERS , MeshShaderIndex(Other.MeshShaderIndex)
254 Пустое тело функции.
```

<a id="sym-1548527"></a>

## FMinimalBoundShaderStateInput::AsBoundShaderState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 256 · function

```
FBoundShaderStateInput FMinimalBoundShaderStateInput::AsBoundShaderState(bool bRequired=true) const
```

AST с фрагментами · строки 256–302

```
258 Объявляет — bool bLocalAllShaderAreLoaded = true;
259 Объявляет — bool bCanSkipShader = AllowSkipUnloadedShaders();
260 Объявляет — const bool bShaderRequired = bRequired && !bCanSkipShader;
262 Объявляет — auto GetShaderResource = [&bLocalAllShaderAreLoaded](FRHIShader* Shader) -> FRHIShader* { if (Shader == nullptr) { bLocalAllShaderAreLoaded &= false; } return Shader; };
270 Объявляет — FRHIVertexShader* LocalCachedVertexShader = CachedVertexShader.load(std::memory_order_acquire);
271 Если (!LocalCachedVertexShader || !bAllShaderAreLoaded)
273   Записывает в CachedPixelShader значение PixelShaderResource ? static_cast<FRHIPixelShader*>(GetShaderResource(PixelShaderResource->GetShader(PixelShaderIndex, bShaderRequired))) : nullptr
274   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
275     Записывает в CachedGeometryShader значение GeometryShaderResource ? static_cast<FRHIGeometryShader*>(GetShaderResource(GeometryShaderResource->GetShader(GeometryShaderIndex, bShaderRequired))) : nullptr
277   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
278     Записывает в CachedMeshShader значение MeshShaderResource ? static_cast<FRHIMeshShader*>(GetShaderResource(MeshShaderResource->GetShader(MeshShaderIndex, bShaderRequired))) : nullptr
280   Записывает в LocalCachedVertexShader значение VertexShaderResource ? static_cast<FRHIVertexShader*>(GetShaderResource(VertexShaderResource->GetShader(VertexShaderIndex, bShaderRequired))) : nullptr
282   Записывает в bAllShaderAreLoaded значение bLocalAllShaderAreLoaded
283   Вызывает CachedVertexShader.store(LocalCachedVertexShader, std::memory_order_release)
286 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
287   Если (CachedMeshShader)
289     Возвращает FBoundShaderStateInput(CachedMeshShader, nullptr, CachedPixelShader)
291   Фрагмент с неоднозначным синтаксисом — else
294 Возвращает FBoundShaderStateInput(VertexDeclarationRHI , LocalCachedVertexShader , CachedPixelShader #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS , CachedGeometryShader #endif )
```

<a id="sym-1548528"></a>

## FMinimalBoundShaderStateInput::AsBoundShaderState::__anonf464ac660102

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 262 · function

```
FRHIShader * FMinimalBoundShaderStateInput::AsBoundShaderState::__anonf464ac660102(FRHIShader* Shader)
```

Лямбда AST · строки 262–268

```
262 Захват лямбды — [&bLocalAllShaderAreLoaded]
263 Если (Shader == nullptr)
265   Обновляет bLocalAllShaderAreLoaded операцией &= с false
267 Возвращает Shader
```

<a id="sym-1548529"></a>

## FMinimalBoundShaderStateInput::AllowSkipUnloadedShaders

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 304 · prototype

```
bool FMinimalBoundShaderStateInput::AllowSkipUnloadedShaders() const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535569)

<a id="sym-1548530"></a>

## FMinimalBoundShaderStateInput::IsShaderAllLoaded

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 306 · function

```
bool FMinimalBoundShaderStateInput::IsShaderAllLoaded() const
```

AST · строки 306–306

```
306 Возвращает bAllShaderAreLoaded
```

<a id="sym-1548531"></a>

## FMinimalBoundShaderStateInput::ForceShaderReload

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 308 · function

```
void FMinimalBoundShaderStateInput::ForceShaderReload() const
```

AST · строки 308–326

```
310 Объявляет — FRHIVertexShader* LocalCachedVertexShader = CachedVertexShader.load(std::memory_order_acquire);
311 Если (!LocalCachedVertexShader || !bAllShaderAreLoaded)
313   Записывает в CachedPixelShader значение PixelShaderResource ? static_cast<FRHIPixelShader*>(PixelShaderResource->GetShader(PixelShaderIndex)) : nullptr
314   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
315     Записывает в CachedGeometryShader значение GeometryShaderResource ? static_cast<FRHIGeometryShader*>(GeometryShaderResource->GetShader(GeometryShaderIndex)) : nullptr
317   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
318     Записывает в CachedMeshShader значение MeshShaderResource ? static_cast<FRHIMeshShader*>(MeshShaderResource->GetShader(MeshShaderIndex)) : nullptr
320   Записывает в LocalCachedVertexShader значение VertexShaderResource ? static_cast<FRHIVertexShader*>(VertexShaderResource->GetShader(VertexShaderIndex)) : nullptr
322   Записывает в bAllShaderAreLoaded значение true
324   Вызывает CachedVertexShader.store(LocalCachedVertexShader, std::memory_order_release)
```

<a id="sym-1548532"></a>

## FMinimalBoundShaderStateInput::LazilyInitShaders

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 328 · function

```
void FMinimalBoundShaderStateInput::LazilyInitShaders() const
```

Передаёт управление AsBoundShaderState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает AsBoundShaderState()
```

<a id="sym-1548533"></a>

## FMinimalBoundShaderStateInput::NeedsShaderInitialisation

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 333 · function

```
bool FMinimalBoundShaderStateInput::NeedsShaderInitialisation() const
```

AST · строки 333–356

```
335 Если (VertexShaderResource && !VertexShaderResource->HasShader(VertexShaderIndex))
337   Возвращает true
339 Если (PixelShaderResource && !PixelShaderResource->HasShader(PixelShaderIndex))
341   Возвращает true
343 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
344   Если (GeometryShaderResource && !GeometryShaderResource->HasShader(GeometryShaderIndex))
346     Возвращает true
349 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
350   Если (MeshShaderResource && !MeshShaderResource->HasShader(MeshShaderIndex))
352     Возвращает true
355 Возвращает false
```

<a id="sym-1548534"></a>

## FGraphicsMinimalPipelineStateInitializer::FGraphicsMinimalPipelineStateInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 399 · function

```
FGraphicsMinimalPipelineStateInitializer::FGraphicsMinimalPipelineStateInitializer()
```

AST · строки 399–404

```
400 Инициализирует — : BlendState(nullptr) , RasterizerState(nullptr) , DepthStencilState(nullptr) , PrimitiveType(PT_Num)
404 Пустое тело функции.
```

<a id="sym-1548535"></a>

## FGraphicsMinimalPipelineStateInitializer::FGraphicsMinimalPipelineStateInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 406 · function

```
FGraphicsMinimalPipelineStateInitializer::FGraphicsMinimalPipelineStateInitializer(FMinimalBoundShaderStateInput InBoundShaderState,FRHIBlendState * InBlendState,FRHIRasterizerState * InRasterizerState,FRHIDepthStencilState * InDepthStencilState,EPrimitiveType InPrimitiveType)
```

AST · строки 406–419

```
413 Инициализирует — : BoundShaderState(InBoundShaderState) , BlendState(InBlendState) , RasterizerState(InRasterizerState) , DepthStencilState(InDepthStencilState) , PrimitiveType(InPrimitiveType)
418 Пустое тело функции.
```

<a id="sym-1548536"></a>

## FGraphicsMinimalPipelineStateInitializer::FGraphicsMinimalPipelineStateInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 421 · function

```
FGraphicsMinimalPipelineStateInitializer::FGraphicsMinimalPipelineStateInitializer(const FGraphicsMinimalPipelineStateInitializer & InMinimalState)
```

AST · строки 421–433

```
422 Инициализирует — : BoundShaderState(InMinimalState.BoundShaderState) , BlendState(InMinimalState.BlendState) , RasterizerState(InMinimalState.RasterizerState) , DepthStencilState(InMinimalState.DepthStencilState) , bDepthBounds(InMinimalState.bDepthBounds) , bAllowVariableRateShading(InMinimalState.bAllowVariableRateShading) , DrawShadingRate(InMinimalState.DrawShadingRate) , PrimitiveType(InMinimalState.PrimitiveType) , StatePrecachePSOHash(InMinimalState.StatePrecachePSOHash) , PSOPrecacheState(InMinimalState.PSOPrecacheState)
432 Пустое тело функции.
```

<a id="sym-1548537"></a>

## FGraphicsMinimalPipelineStateInitializer::SetupBoundShaderState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 435 · prototype

```
void FGraphicsMinimalPipelineStateInitializer::SetupBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,const FMeshProcessorShaders & Shaders)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535570)

<a id="sym-1548538"></a>

## FGraphicsMinimalPipelineStateInitializer::ComputeStatePrecachePSOHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 437 · prototype

```
void FGraphicsMinimalPipelineStateInitializer::ComputeStatePrecachePSOHash()
```

[Разбор связанной реализации](symbols-1536.md#sym-1535571)

<a id="sym-1548539"></a>

## FGraphicsMinimalPipelineStateInitializer::AsGraphicsPipelineStateInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 439 · function

```
FGraphicsPipelineStateInitializer FGraphicsMinimalPipelineStateInitializer::AsGraphicsPipelineStateInitializer(bool bRequired=true) const
```

AST · строки 439–476

```
441 Объявляет — FGraphicsPipelineStateInitializer result( BoundShaderState.AsBoundShaderState(bRequired) , BlendState , RasterizerState , DepthStencilState , PrimitiveType , 0 , FGraphicsPipelineStateInitializer::TRenderTargetFormats(InPlace, PF_Unknown) , FGraphicsPipelineStateInitializer::TRenderTargetFlags(InPlace, TexCreate_None) , PF_Unknown , TexCreate_None , ERenderTargetLoadAction::ENoAction , ERenderTargetStoreAction::ENoAction , ERenderTargetLoadAction::ENoAction , ERenderTargetStoreAction::ENoAction , FExclusiveDepthStencil::DepthNop , 0 , ESubpassHint::None , 0 , EConservativeRasterization::Disabled , 0 , bDepthBounds , 0 , false , bAllowVariableRateShading , DrawShadingRate );
469 Если (PipelineStateCache::IsPSOPrecachingEnabled() )
471   Вызывает checkSlow(StatePrecachePSOHash == 0 || RHIComputeStatePrecachePSOHash(result) == StatePrecachePSOHash)
472   Записывает в result.StatePrecachePSOHash значение StatePrecachePSOHash == 0 ? RHIComputeStatePrecachePSOHash(result) : StatePrecachePSOHash
475 Возвращает result
```

<a id="sym-1548540"></a>

## FGraphicsMinimalPipelineStateInitializer::operator ==

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 478 · function

```
bool FGraphicsMinimalPipelineStateInitializer::operator ==(const FGraphicsMinimalPipelineStateInitializer & rhs) const
```

AST с фрагментами · строки 478–501

```
480 Если (BoundShaderState.VertexDeclarationRHI != rhs.BoundShaderState.VertexDeclarationRHI || BoundShaderState.VertexShaderResource != rhs.BoundShaderState.VertexShaderResource || BoundShaderState.PixelShaderResource != rhs.BoundShaderState.PixelShaderResource || BoundShaderState.VertexShaderIndex != rhs.BoundShaderState.VertexShaderIndex || BoundShaderState.PixelShaderIndex != rhs.BoundShaderState.PixelShaderIndex || #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS BoundShaderState.GeometryShaderResource != rhs.BoundShaderState.GeometryShaderResource || BoundShaderState.GeometryShaderIndex != rhs.BoundShaderState.GeometryShaderIndex || #endif BlendState != rhs.BlendState || RasterizerState != rhs.RasterizerState || DepthStencilState != rhs.DepthStencilState || bDepthBounds != rhs.bDepthBounds || bAllowVariableRateShading != rhs.bAllowVariableRateShading || DrawShadingRate != rhs.DrawShadingRate || PrimitiveType != rhs.PrimitiveType)
497   Возвращает false
500 Возвращает true
```

<a id="sym-1548541"></a>

## FGraphicsMinimalPipelineStateInitializer::operator !=

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 503 · function

```
bool FGraphicsMinimalPipelineStateInitializer::operator !=(const FGraphicsMinimalPipelineStateInitializer & rhs) const
```

AST · строки 503–506

```
505 Возвращает !(*this == rhs)
```

<a id="sym-1548542"></a>

## GetTypeHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 508 · function

```
uint32 GetTypeHash(const FGraphicsMinimalPipelineStateInitializer & Initializer)
```

AST · строки 508–524

```
511 Объявляет — struct FHashKey { uint32 VertexDeclaration; uint32 VertexShader; uint32 PixelShader; uint32 RasterizerState; } HashKey;
518 Записывает в HashKey.VertexDeclaration значение PointerHash(Initializer.BoundShaderState.VertexDeclarationRHI)
519 Записывает в HashKey.VertexShader значение GetTypeHash(Initializer.BoundShaderState.VertexShaderIndex)
520 Записывает в HashKey.PixelShader значение GetTypeHash(Initializer.BoundShaderState.PixelShaderIndex)
521 Записывает в HashKey.RasterizerState значение PointerHash(Initializer.RasterizerState)
523 Возвращает uint32(CityHash64((const char*)&HashKey, sizeof(FHashKey)))
```

<a id="sym-1548543"></a>

## FGraphicsMinimalPipelineStateInitializer::operator <

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 537 · function

```
bool FGraphicsMinimalPipelineStateInitializer::operator <(const FGraphicsMinimalPipelineStateInitializer & rhs) const
```

AST с фрагментами · строки 537–560

```
539 Операция — #define COMPARE_OP <
541 Вызывает COMPARE_FIELD_BEGIN(BoundShaderState.VertexDeclarationRHI)
542 Вызывает COMPARE_FIELD(BoundShaderState.VertexShaderIndex)
543 Вызывает COMPARE_FIELD(BoundShaderState.PixelShaderIndex)
544 Вызывает COMPARE_FIELD(BoundShaderState.VertexShaderResource)
545 Вызывает COMPARE_FIELD(BoundShaderState.PixelShaderResource)
546 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
547   Вызывает COMPARE_FIELD(BoundShaderState.GeometryShaderIndex)
548   Вызывает COMPARE_FIELD(BoundShaderState.GeometryShaderResource)
550 Вызывает COMPARE_FIELD(BlendState)
551 Вызывает COMPARE_FIELD(RasterizerState)
552 Вызывает COMPARE_FIELD(DepthStencilState)
553 Вызывает COMPARE_FIELD(bDepthBounds)
554 Вызывает COMPARE_FIELD(bAllowVariableRateShading)
555 Вызывает COMPARE_FIELD(DrawShadingRate)
556 Вызывает COMPARE_FIELD(PrimitiveType)
557 Операция — COMPARE_FIELD_END
559 Операция — #undef COMPARE_OP
```

<a id="sym-1548544"></a>

## FGraphicsMinimalPipelineStateInitializer::operator >

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 562 · function

```
bool FGraphicsMinimalPipelineStateInitializer::operator >(const FGraphicsMinimalPipelineStateInitializer & rhs) const
```

AST с фрагментами · строки 562–585

```
564 Операция — #define COMPARE_OP >
566 Вызывает COMPARE_FIELD_BEGIN(BoundShaderState.VertexDeclarationRHI)
567 Вызывает COMPARE_FIELD(BoundShaderState.VertexShaderIndex)
568 Вызывает COMPARE_FIELD(BoundShaderState.PixelShaderIndex)
569 Вызывает COMPARE_FIELD(BoundShaderState.VertexShaderResource)
570 Вызывает COMPARE_FIELD(BoundShaderState.PixelShaderResource)
571 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
572   Вызывает COMPARE_FIELD(BoundShaderState.GeometryShaderIndex)
573   Вызывает COMPARE_FIELD(BoundShaderState.GeometryShaderResource)
575 Вызывает COMPARE_FIELD(BlendState)
576 Вызывает COMPARE_FIELD(RasterizerState)
577 Вызывает COMPARE_FIELD(DepthStencilState)
578 Вызывает COMPARE_FIELD(bDepthBounds)
579 Вызывает COMPARE_FIELD(bAllowVariableRateShading)
580 Вызывает COMPARE_FIELD(DrawShadingRate)
581 Вызывает COMPARE_FIELD(PrimitiveType)
582 Операция — COMPARE_FIELD_END
584 Операция — #undef COMPARE_OP
```

<a id="sym-1548545"></a>

## FGraphicsMinimalPipelineStateId::GetId

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 622 · function

```
uint32 FGraphicsMinimalPipelineStateId::GetId() const
```

AST · строки 622–626

```
624 Вызывает checkSlow(IsValid())
625 Возвращает PackedId
```

<a id="sym-1548546"></a>

## FGraphicsMinimalPipelineStateId::IsValid

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 628 · function

```
bool FGraphicsMinimalPipelineStateId::IsValid() const
```

Результат определяет оператор != для левого операнда bValid и правого операнда 0.

AST · строки 628–631

```
630 Возвращает bValid != 0
```

<a id="sym-1548547"></a>

## FGraphicsMinimalPipelineStateId::operator ==

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 634 · function

```
bool FGraphicsMinimalPipelineStateId::operator ==(const FGraphicsMinimalPipelineStateId & rhs) const
```

Результат определяет оператор == для левого операнда PackedId и правого операнда rhs.PackedId.

AST · строки 634–637

```
636 Возвращает PackedId == rhs.PackedId
```

<a id="sym-1548548"></a>

## FGraphicsMinimalPipelineStateId::operator !=

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 639 · function

```
bool FGraphicsMinimalPipelineStateId::operator !=(const FGraphicsMinimalPipelineStateId & rhs) const
```

AST · строки 639–642

```
641 Возвращает !(*this == rhs)
```

<a id="sym-1548549"></a>

## FGraphicsMinimalPipelineStateId::GetPipelineState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 644 · function

```
const FGraphicsMinimalPipelineStateInitializer & FGraphicsMinimalPipelineStateId::GetPipelineState(const FGraphicsMinimalPipelineStateSet & InPipelineSet) const
```

Границы Ctags · строки 644–659

```
646 Если (bComesFromLocalPipelineStateSet)
648   Возвращает InPipelineSet.GetByElementId(SetElementIndex)
652 Объявляет — FRWScopeLock ReadLock(PersistentIdTableLock, SLT_ReadOnly);
653 Объявляет — const auto& Result = PersistentIdTable.GetByElementId(SetElementIndex);
654 Ветка препроцессора — #if MESH_DRAW_COMMAND_DEBUG_DATA
655   Вызывает checkf(Result.Value.RefNum && Result.Value.DebugSalt == DebugSalt, TEXT("Pipeline state ID used after release.  Call 'AddRefPersistentId' to ensure pipeline state doesn't get released while in use."))
657 Возвращает Result.Key
```

<a id="sym-1548550"></a>

## FGraphicsMinimalPipelineStateId::InitializePersistentIds

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 661 · prototype

```
void FGraphicsMinimalPipelineStateId::InitializePersistentIds()
```

[Разбор связанной реализации](symbols-1536.md#sym-1535557)

<a id="sym-1548551"></a>

## FGraphicsMinimalPipelineStateId::GetPersistentId

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 665 · prototype

```
FGraphicsMinimalPipelineStateId FGraphicsMinimalPipelineStateId::GetPersistentId(const FGraphicsMinimalPipelineStateInitializer & InPipelineState)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535556)

Комментарий исходника

```
Get a ref counted persistent pipeline id, which needs to manually released.
```

<a id="sym-1548552"></a>

## FGraphicsMinimalPipelineStateId::RemovePersistentId

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 670 · prototype

```
void FGraphicsMinimalPipelineStateId::RemovePersistentId(FGraphicsMinimalPipelineStateId Id)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535558)

Комментарий исходника

```
Removes a persistent pipeline Id from the global persistent Id table.
```

<a id="sym-1548553"></a>

## FGraphicsMinimalPipelineStateId::GetPipelineStateId

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 675 · prototype

```
FGraphicsMinimalPipelineStateId FGraphicsMinimalPipelineStateId::GetPipelineStateId(const FGraphicsMinimalPipelineStateInitializer & InPipelineState,FGraphicsMinimalPipelineStateSet & InOutPassSet,bool & NeedsShaderInitialisation)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535560)

Комментарий исходника

```
Get a pipeline state id in this order: global persistent Id table. If not found, will lookup in PassSet argument. If not found in PassSet argument, create a blank pipeline set id and add it PassSet argument
```

<a id="sym-1548554"></a>

## FGraphicsMinimalPipelineStateId::GetLocalPipelineIdTableSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 677 · function

```
int32 FGraphicsMinimalPipelineStateId::GetLocalPipelineIdTableSize()
```

AST · строки 677–684

```
679 Ветка препроцессора — #if MESH_DRAW_COMMAND_DEBUG_DATA
680   Возвращает LocalPipelineIdTableSize
681   Ветка препроцессора — #else
682     Возвращает 0
```

<a id="sym-1548555"></a>

## FGraphicsMinimalPipelineStateId::ResetLocalPipelineIdTableSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 685 · prototype

```
void FGraphicsMinimalPipelineStateId::ResetLocalPipelineIdTableSize()
```

[Разбор связанной реализации](symbols-1536.md#sym-1535561)

<a id="sym-1548556"></a>

## FGraphicsMinimalPipelineStateId::AddSizeToLocalPipelineIdTableSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 686 · prototype

```
void FGraphicsMinimalPipelineStateId::AddSizeToLocalPipelineIdTableSize(SIZE_T Size)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535562)

<a id="sym-1548557"></a>

## FGraphicsMinimalPipelineStateId::GetPersistentIdTableSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 688 · function

```
SIZE_T FGraphicsMinimalPipelineStateId::GetPersistentIdTableSize()
```

AST · строки 688–692

```
690 Объявляет — FRWScopeLock ReadLock(PersistentIdTableLock, SLT_ReadOnly);
691 Возвращает PersistentIdTable.GetAllocatedSize()
```

<a id="sym-1548558"></a>

## FGraphicsMinimalPipelineStateId::GetPersistentIdNum

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 693 · function

```
int32 FGraphicsMinimalPipelineStateId::GetPersistentIdNum()
```

AST · строки 693–697

```
695 Объявляет — FRWScopeLock ReadLock(PersistentIdTableLock, SLT_ReadOnly);
696 Возвращает PersistentIdTable.Num()
```

<a id="sym-1548559"></a>

## FGraphicsMinimalPipelineStateId::FreezeIdTable

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 705 · prototype

```
void FGraphicsMinimalPipelineStateId::FreezeIdTable(bool bEnable)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535559)

Комментарий исходника

```
When ID table is frozen, items with a zero ref count aren't actually released, so if the same item gets used again,
its ID doesn't change.  Useful when re-creating draw commands in the middle of the frame, where you want to prevent
existing pipeline state IDs from changing, which may be referenced by in flight tasks.  Unfreezing the table will
clean up anything with a zero ref count.
```

<a id="sym-1548560"></a>

## FGraphicsMinimalPipelineStateId::FRefCountedGraphicsMinimalPipelineState::FRefCountedGraphicsMinimalPipelineState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 722 · function

```
FGraphicsMinimalPipelineStateId::FRefCountedGraphicsMinimalPipelineState::FRefCountedGraphicsMinimalPipelineState()
```

AST · строки 722–727

```
722 Инициализирует — : RefNum(0)
724 Ветка препроцессора — #if MESH_DRAW_COMMAND_DEBUG_DATA
725   Записывает в DebugSalt значение DebugSaltAllocationIndex++
```

<a id="sym-1548561"></a>

## FGraphicsMinimalPipelineStateId::FRefCountedGraphicsMinimalPipelineState::FRefCountedGraphicsMinimalPipelineState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 729 · function

```
FGraphicsMinimalPipelineStateId::FRefCountedGraphicsMinimalPipelineState::FRefCountedGraphicsMinimalPipelineState(const FRefCountedGraphicsMinimalPipelineState && Other)
```

AST · строки 729–735

```
729 Инициализирует — : RefNum(Other.RefNum.load())
732 Ветка препроцессора — #if MESH_DRAW_COMMAND_DEBUG_DATA
733   Записывает в DebugSalt значение Other.DebugSalt
```

<a id="sym-1548562"></a>

## FMeshProcessorShaders::GetShader

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 780 · function

```
TShaderRef<FShader> FMeshProcessorShaders::GetShader(EShaderFrequency Frequency) const
```

AST · строки 780–820

```
782 Если (Frequency == SF_Vertex)
784   Возвращает VertexShader
786 Если (Frequency == SF_Mesh)
788   Возвращает MeshShader
790 Если (Frequency == SF_Pixel)
792   Возвращает PixelShader
794 Если (Frequency == SF_Geometry)
796   Возвращает GeometryShader
798 Если (Frequency == SF_Compute)
800   Возвращает ComputeShader
802 Если (Frequency == SF_WorkGraphComputeNode)
804   Возвращает WorkGraphShader
806 Ветка препроцессора — #if RHI_RAYTRACING
807   Если (Frequency == SF_RayHitGroup || Frequency == SF_RayCallable || Frequency == SF_RayMiss)
809     Если (RayTracingShader.IsValid() && Frequency != RayTracingShader->GetFrequency())
811       Вызывает checkf(0, TEXT("Requested raytracing shader frequency (%d) doesn't match assigned shader frequency (%d)."), Frequency, RayTracingShader->GetFrequency())
812       Возвращает TShaderRef<FShader>()
814     Возвращает RayTracingShader
818 Вызывает checkf(0, TEXT("Unhandled shader frequency"))
819 Возвращает TShaderRef<FShader>()
```

<a id="sym-1548563"></a>

## FMeshProcessorShaders::GetValidShaders

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 822 · function

```
TArray<TShaderRef<FShader>,TInlineAllocator<3>> FMeshProcessorShaders::GetValidShaders() const
```

AST · строки 822–852

```
824 Объявляет — TArray<TShaderRef<FShader>, TInlineAllocator<3>> Shaders;
825 Если (VertexShader.IsValid())
827   Вызывает Shaders.Add(VertexShader)
829 Если (MeshShader.IsValid())
831   Вызывает Shaders.Add(MeshShader)
833 Если (PixelShader.IsValid())
835   Вызывает Shaders.Add(PixelShader)
837 Если (GeometryShader.IsValid())
839   Вызывает Shaders.Add(GeometryShader)
841 Если (ComputeShader.IsValid())
843   Вызывает Shaders.Add(ComputeShader)
845 Ветка препроцессора — #if RHI_RAYTRACING
846   Если (RayTracingShader.IsValid())
848     Вызывает Shaders.Add(RayTracingShader)
851 Возвращает Shaders
```

<a id="sym-1548564"></a>

## FMeshDrawCommandStateCache::FMeshDrawCommandStateCache

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 914 · function

```
FMeshDrawCommandStateCache::FMeshDrawCommandStateCache()
```

AST · строки 914–919

```
917 Записывает в PipelineId значение -1
918 Записывает в StencilRef значение -1
```

<a id="sym-1548565"></a>

## FMeshDrawCommandStateCache::SetPipelineState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 921 · function

```
void FMeshDrawCommandStateCache::SetPipelineState(int32 NewPipelineId)
```

AST с фрагментами · строки 921–944

```
923 Записывает в PipelineId значение NewPipelineId
924 Записывает в StencilRef значение -1
927 Цикл — for (int32 VertexStreamIndex = 0; VertexStreamIndex < UE_ARRAY_COUNT(VertexStreams); ++VertexStreamIndex)
929   Записывает в VertexStreams[VertexStreamIndex].VertexBuffer значение nullptr
933 Цикл — for (int32 FrequencyIndex = 0; FrequencyIndex < UE_ARRAY_COUNT(ShaderBindings); FrequencyIndex++)
935   Операция — FShaderBindingState& RESTRICT ShaderBinding = ShaderBindings[FrequencyIndex]
937   Цикл — for (int32 SlotIndex = 0; SlotIndex <= ShaderBinding.MaxUniformBufferUsed; SlotIndex++)
939     Записывает в ShaderBinding.UniformBuffers[SlotIndex] значение nullptr
942   Записывает в ShaderBinding.MaxUniformBufferUsed значение -1
```

<a id="sym-1548566"></a>

## FMeshDrawCommandStateCache::InvalidateUniformBuffer

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 946 · function

```
void FMeshDrawCommandStateCache::InvalidateUniformBuffer(const FRHIUniformBuffer * UniformBuffer)
```

AST · строки 946–959

```
948 Цикл — for (int32 FrequencyIndex = 0; FrequencyIndex < UE_ARRAY_COUNT(ShaderBindings); FrequencyIndex++)
950   Объявляет — FShaderBindingState& ShaderBinding = ShaderBindings[FrequencyIndex];
951   Цикл — for (int32 SlotIndex = 0; SlotIndex <= ShaderBinding.MaxUniformBufferUsed; SlotIndex++)
953     Если (ShaderBinding.UniformBuffers[SlotIndex] == UniformBuffer)
955       Записывает в ShaderBinding.UniformBuffers[SlotIndex] значение nullptr
```

<a id="sym-1548567"></a>

## FMeshDrawShaderBindings::FMeshDrawShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 969 · function

```
FMeshDrawShaderBindings::FMeshDrawShaderBindings()
```

AST · строки 969–972

```
971 Операция — static_assert(sizeof(ShaderFrequencyBits) * 8 > SF_NumFrequencies, "Please increase ShaderFrequencyBits size");
```

<a id="sym-1548568"></a>

## FMeshDrawShaderBindings::FMeshDrawShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 974 · function

```
FMeshDrawShaderBindings::FMeshDrawShaderBindings(FMeshDrawShaderBindings && Other)
```

AST · строки 974–993

```
976 Если (!UsesInlineStorage())
978   Операция — delete[] Data.GetHeapData()
980 Записывает в Size значение Other.Size
981 Записывает в ShaderFrequencyBits значение Other.ShaderFrequencyBits
982 Записывает в ShaderLayouts значение MoveTemp(Other.ShaderLayouts)
983 Если (Other.UsesInlineStorage())
985   Записывает в Data значение MoveTemp(Other.Data)
987 Иначе
989   Вызывает Data.SetHeapData(Other.Data.GetHeapData())
990   Вызывает Other.Data.SetHeapData(nullptr)
992 Записывает в Other.Size значение 0
```

<a id="sym-1548569"></a>

## FMeshDrawShaderBindings::FMeshDrawShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 995 · function

```
FMeshDrawShaderBindings::FMeshDrawShaderBindings(const FMeshDrawShaderBindings & Other)
```

Передаёт управление CopyFrom с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 995–998

```
997 Вызывает CopyFrom(Other)
```

<a id="sym-1548570"></a>

## FMeshDrawShaderBindings::~FMeshDrawShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1000 · prototype

```
FMeshDrawShaderBindings::~FMeshDrawShaderBindings()
```

[Разбор связанной реализации](symbols-1536.md#sym-1535563)

<a id="sym-1548571"></a>

## FMeshDrawShaderBindings::operator =

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1002 · function

```
FMeshDrawShaderBindings & FMeshDrawShaderBindings::operator =(const FMeshDrawShaderBindings & Other)
```

Границы Ctags · строки 1002–1006

```
1004 Вызывает CopyFrom(Other)
1005 Возвращает *this
```

<a id="sym-1548572"></a>

## FMeshDrawShaderBindings::operator =

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1008 · function

```
FMeshDrawShaderBindings & FMeshDrawShaderBindings::operator =(FMeshDrawShaderBindings && Other)
```

Границы Ctags · строки 1008–1028

```
1010 Если (!UsesInlineStorage())
1012   Операция — delete[] Data.GetHeapData()
1014 Записывает в Size значение Other.Size
1015 Записывает в ShaderFrequencyBits значение Other.ShaderFrequencyBits
1016 Записывает в ShaderLayouts значение MoveTemp(Other.ShaderLayouts)
1017 Если (Other.UsesInlineStorage())
1019   Записывает в Data значение MoveTemp(Other.Data)
1021 Иначе
1023   Вызывает Data.SetHeapData(Other.Data.GetHeapData())
1024   Вызывает Other.Data.SetHeapData(nullptr)
1026 Записывает в Other.Size значение 0
1027 Возвращает *this
```

<a id="sym-1548573"></a>

## FMeshDrawShaderBindings::Initialize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1031 · prototype

```
void FMeshDrawShaderBindings::Initialize(const FMeshProcessorShaders & Shaders)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535564)

Комментарий исходника

```
Allocates space for the bindings of all shaders.
```

<a id="sym-1548574"></a>

## FMeshDrawShaderBindings::Initialize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1032 · prototype

```
void FMeshDrawShaderBindings::Initialize(const TShaderRef<FShader> & Shader)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535565)

<a id="sym-1548575"></a>

## FMeshDrawShaderBindings::Finalize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1035 · prototype

```
void FMeshDrawShaderBindings::Finalize(const FMeshProcessorShaders * ShadersForDebugging)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535566)

Комментарий исходника

```
Called once binding setup is complete.
```

<a id="sym-1548576"></a>

## FMeshDrawShaderBindings::GetSingleShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1037 · function

```
FMeshDrawSingleShaderBindings FMeshDrawShaderBindings::GetSingleShaderBindings(EShaderFrequency Frequency,int32 & DataOffset)
```

AST · строки 1037–1058

```
1039 Объявляет — int FrequencyIndex = FPlatformMath::CountBits(ShaderFrequencyBits & ((1 << (Frequency + 1)) - 1)) - 1;
1041 Ветка препроцессора — #if DO_CHECK && !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
1042   Объявляет — int32 CheckedDataOffset = 0;
1043   Цикл — for (int32 BindingIndex = 0; BindingIndex < FrequencyIndex; BindingIndex++)
1045     Обновляет CheckedDataOffset операцией += с ShaderLayouts[BindingIndex].GetDataSizeBytes()
1047   Вызывает checkf(CheckedDataOffset == DataOffset, TEXT("GetSingleShaderBindings was not called in the order of ShaderFrequencies"))
1049 Если (FrequencyIndex >= 0)
1051   Объявляет — int32 StartDataOffset = DataOffset;
1052   Обновляет DataOffset операцией += с ShaderLayouts[FrequencyIndex].GetDataSizeBytes()
1053   Возвращает FMeshDrawSingleShaderBindings(ShaderLayouts[FrequencyIndex], GetData() + StartDataOffset)
1056 Вызывает checkf(0, TEXT("Invalid shader binding frequency requested"))
1057 Возвращает FMeshDrawSingleShaderBindings(FMeshDrawShaderBindingsLayout(TShaderRef<FShader>()), nullptr)
```

<a id="sym-1548577"></a>

## FMeshDrawShaderBindings::GetSingleShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1060 · function

```
FMeshDrawSingleShaderBindings FMeshDrawShaderBindings::GetSingleShaderBindings(EShaderFrequency Frequency)
```

AST · строки 1060–1064

```
1062 Объявляет — int32 DataOffset = 0;
1063 Возвращает GetSingleShaderBindings(Frequency, DataOffset)
```

<a id="sym-1548578"></a>

## FMeshDrawShaderBindings::SetOnCommandList

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1067 · prototype

```
void FMeshDrawShaderBindings::SetOnCommandList(FRHICommandList & RHICmdList,const FBoundShaderStateInput & Shaders,class FShaderBindingState * StateCacheShaderBindings) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535573)

Комментарий исходника

```
Set shader bindings on the commandlist, filtered by state cache.
```

<a id="sym-1548579"></a>

## FMeshDrawShaderBindings::SetParameters

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1069 · prototype

```
void FMeshDrawShaderBindings::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,class FShaderBindingState * StateCacheShaderBindings=nullptr) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535574)

<a id="sym-1548580"></a>

## FMeshDrawShaderBindings::SetOnCommandList

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1070 · prototype

```
void FMeshDrawShaderBindings::SetOnCommandList(FRHIComputeCommandList & RHICmdList,FRHIComputeShader * Shader,class FShaderBindingState * StateCacheShaderBindings=nullptr) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535575)

<a id="sym-1548581"></a>

## FMeshDrawShaderBindings::SetRayTracingShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1073 · prototype

```
FRayTracingLocalShaderBindings * FMeshDrawShaderBindings::SetRayTracingShaderBindings(FRayTracingLocalShaderBindingWriter * BindingWriter,uint32 ShaderIndexInPipeline,uint32 RecordIndex,uint32 UserData,ERayTracingLocalShaderBindingType BindingType) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535553)

<a id="sym-1548582"></a>

## FMeshDrawShaderBindings::SetRayTracingShaderBindingsForHitGroup

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1074 · prototype

```
FRayTracingLocalShaderBindings * FMeshDrawShaderBindings::SetRayTracingShaderBindingsForHitGroup(FRayTracingLocalShaderBindingWriter * BindingWriter,uint32 RecordIndex,const FRHIRayTracingGeometry * Geometry,uint32 GeometrySegmentIndex,uint32 HitGroupIndexInPipeline,ERayTracingLocalShaderBindingType BindingType) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535554)

<a id="sym-1548583"></a>

## FMeshDrawShaderBindings::SetRayTracingShaderBindingsForMissShader

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1077 · prototype

```
void FMeshDrawShaderBindings::SetRayTracingShaderBindingsForMissShader(FRHICommandList & RHICmdList,FRHIShaderBindingTable * SBT,uint32 RecordIndex,FRayTracingPipelineState * Pipeline,uint32 ShaderIndexInPipeline) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535555)

Комментарий исходника

```
TODO: should these move to a binding writer too? should we introduce a different class to do these bindings since they aren't mesh related? rename this class entirely?
```

<a id="sym-1548584"></a>

## FMeshDrawShaderBindings::MatchesForDynamicInstancing

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1081 · prototype

```
bool FMeshDrawShaderBindings::MatchesForDynamicInstancing(const FMeshDrawShaderBindings & Rhs) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535576)

Комментарий исходника

```
Returns whether this set of shader bindings can be merged into an instanced draw call with another.
```

<a id="sym-1548585"></a>

## FMeshDrawShaderBindings::GetDynamicInstancingHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1083 · prototype

```
uint32 FMeshDrawShaderBindings::GetDynamicInstancingHash() const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535577)

<a id="sym-1548586"></a>

## FMeshDrawShaderBindings::GetAllocatedSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1085 · function

```
SIZE_T FMeshDrawShaderBindings::GetAllocatedSize() const
```

AST · строки 1085–1094

```
1087 Объявляет — SIZE_T Bytes = ShaderLayouts.GetAllocatedSize();
1088 Если (!UsesInlineStorage())
1090   Обновляет Bytes операцией += с Size
1093 Возвращает Bytes
```

<a id="sym-1548587"></a>

## FMeshDrawShaderBindings::GetShaderFrequencies

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1096 · function

```
void FMeshDrawShaderBindings::GetShaderFrequencies(TArray<EShaderFrequency,TInlineAllocator<SF_NumFrequencies>> & OutShaderFrequencies) const
```

AST · строки 1096–1107

```
1098 Вызывает OutShaderFrequencies.Empty(ShaderLayouts.Num())
1100 Цикл — for (int32 BindingIndex = 0; BindingIndex < SF_NumFrequencies; BindingIndex++)
1102   Если ((ShaderFrequencyBits & (1 << BindingIndex)) != 0)
1104     Вызывает OutShaderFrequencies.Add(EShaderFrequency(BindingIndex))
```

<a id="sym-1548588"></a>

## FMeshDrawShaderBindings::GetDataSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1109 · function

```
int32 FMeshDrawShaderBindings::GetDataSize() const
```

AST · строки 1109–1109

```
1109 Возвращает Size
```

<a id="sym-1548589"></a>

## FMeshDrawShaderBindings::FData::GetHeapData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1116 · function

```
uint8 * FMeshDrawShaderBindings::FData::GetHeapData()
```

Возвращает результат индексирования InlineStorage значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа InlineStorage.

AST · строки 1116–1119

```
1118 Возвращает InlineStorage[0]
```

<a id="sym-1548590"></a>

## FMeshDrawShaderBindings::FData::GetHeapData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1120 · function

```
const uint8 * FMeshDrawShaderBindings::FData::GetHeapData() const
```

Возвращает результат индексирования InlineStorage значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа InlineStorage.

AST · строки 1120–1123

```
1122 Возвращает InlineStorage[0]
```

<a id="sym-1548591"></a>

## FMeshDrawShaderBindings::FData::SetHeapData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1124 · function

```
void FMeshDrawShaderBindings::FData::SetHeapData(uint8 * HeapData)
```

AST · строки 1124–1127

```
1126 Записывает в InlineStorage[0] значение HeapData
```

<a id="sym-1548592"></a>

## FMeshDrawShaderBindings::Allocate

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1132 · function

```
void FMeshDrawShaderBindings::Allocate(uint16 InSize)
```

AST · строки 1132–1142

```
1134 Вызывает check(Size == 0 && Data.GetHeapData() == nullptr)
1136 Записывает в Size значение InSize
1138 Если (InSize > sizeof(FData))
1140   Вызывает Data.SetHeapData(new uint8[InSize])
```

<a id="sym-1548593"></a>

## FMeshDrawShaderBindings::AllocateZeroed

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1144 · function

```
void FMeshDrawShaderBindings::AllocateZeroed(uint16 InSize)
```

AST · строки 1144–1155

```
1146 Вызывает Allocate(InSize)
1149 Вызывает check(Size == InSize)
1151 Если (!UsesInlineStorage())
1153   Вызывает FPlatformMemory::Memzero(GetData(), InSize)
```

<a id="sym-1548594"></a>

## FMeshDrawShaderBindings::UsesInlineStorage

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1157 · function

```
bool FMeshDrawShaderBindings::UsesInlineStorage() const
```

AST · строки 1157–1160

```
1159 Возвращает Size <= sizeof(FData)
```

<a id="sym-1548595"></a>

## FMeshDrawShaderBindings::GetData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1162 · function

```
uint8 * FMeshDrawShaderBindings::GetData()
```

AST · строки 1162–1165

```
1164 Возвращает UsesInlineStorage() ? reinterpret_cast<uint8*>(&Data.InlineStorage[0]) : Data.GetHeapData()
```

<a id="sym-1548596"></a>

## FMeshDrawShaderBindings::GetData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1167 · function

```
const uint8 * FMeshDrawShaderBindings::GetData() const
```

AST · строки 1167–1170

```
1169 Возвращает UsesInlineStorage() ? reinterpret_cast<const uint8*>(&Data.InlineStorage[0]) : Data.GetHeapData()
```

<a id="sym-1548597"></a>

## FMeshDrawShaderBindings::CopyFrom

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1172 · prototype

```
void FMeshDrawShaderBindings::CopyFrom(const FMeshDrawShaderBindings & Other)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535567)

<a id="sym-1548598"></a>

## FMeshDrawShaderBindings::Release

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1174 · prototype

```
void FMeshDrawShaderBindings::Release()
```

[Разбор связанной реализации](symbols-1536.md#sym-1535568)

<a id="sym-1548599"></a>

## FReadOnlyMeshDrawSingleShaderBindings::SetShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1180 · prototype

```
void FReadOnlyMeshDrawSingleShaderBindings::SetShaderBindings(FRHIBatchedShaderParameters & BatchedParameters,const class FReadOnlyMeshDrawSingleShaderBindings & RESTRICT SingleShaderBindings,FShaderBindingState & RESTRICT ShaderBindingState)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535551)

<a id="sym-1548600"></a>

## FReadOnlyMeshDrawSingleShaderBindings::SetShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1185 · prototype

```
void FReadOnlyMeshDrawSingleShaderBindings::SetShaderBindings(FRHIBatchedShaderParameters & BatchedParameters,const class FReadOnlyMeshDrawSingleShaderBindings & RESTRICT SingleShaderBindings)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535552)

<a id="sym-1548601"></a>

## FReadOnlyMeshDrawSingleShaderBindings::FReadOnlyMeshDrawSingleShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1189 · function

```
FReadOnlyMeshDrawSingleShaderBindings::FReadOnlyMeshDrawSingleShaderBindings(const FMeshDrawSingleShaderBindings & Bindings)
```

AST · строки 1189–1193

```
1189 Инициализирует — : FMeshDrawShaderBindingsLayout(Bindings)
1192 Записывает в Data значение Bindings.Data
```

<a id="sym-1548602"></a>

## FReadOnlyMeshDrawSingleShaderBindings::FReadOnlyMeshDrawSingleShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1195 · function

```
FReadOnlyMeshDrawSingleShaderBindings::FReadOnlyMeshDrawSingleShaderBindings(const FMeshDrawShaderBindingsLayout & InLayout,const uint8 * InData)
```

AST · строки 1195–1199

```
1195 Инициализирует — : FMeshDrawShaderBindingsLayout(InLayout)
1198 Записывает в Data значение InData
```

<a id="sym-1548603"></a>

## FReadOnlyMeshDrawSingleShaderBindings::GetUniformBufferStart

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1201 · function

```
FRHIUniformBuffer * const * FReadOnlyMeshDrawSingleShaderBindings::GetUniformBufferStart() const
```

AST · строки 1201–1204

```
1203 Возвращает (FRHIUniformBuffer**)(Data + GetUniformBufferOffset())
```

<a id="sym-1548604"></a>

## FReadOnlyMeshDrawSingleShaderBindings::GetSamplerStart

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1206 · function

```
FRHISamplerState ** FReadOnlyMeshDrawSingleShaderBindings::GetSamplerStart() const
```

AST · строки 1206–1210

```
1208 Объявляет — const uint8* SamplerDataStart = Data + GetSamplerOffset();
1209 Возвращает (FRHISamplerState**)SamplerDataStart
```

<a id="sym-1548605"></a>

## FReadOnlyMeshDrawSingleShaderBindings::GetSRVStart

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1212 · function

```
FRHIResource ** FReadOnlyMeshDrawSingleShaderBindings::GetSRVStart() const
```

AST · строки 1212–1216

```
1214 Объявляет — const uint8* SRVDataStart = Data + GetSRVOffset();
1215 Возвращает (FRHIResource**)SRVDataStart
```

<a id="sym-1548606"></a>

## FReadOnlyMeshDrawSingleShaderBindings::GetSRVTypeStart

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1218 · function

```
const uint8 * FReadOnlyMeshDrawSingleShaderBindings::GetSRVTypeStart() const
```

AST · строки 1218–1222

```
1220 Объявляет — const uint8* SRVTypeDataStart = Data + GetSRVTypeOffset();
1221 Возвращает SRVTypeDataStart
```

<a id="sym-1548607"></a>

## FReadOnlyMeshDrawSingleShaderBindings::GetLooseDataStart

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1224 · function

```
const uint8 * FReadOnlyMeshDrawSingleShaderBindings::GetLooseDataStart() const
```

AST · строки 1224–1228

```
1226 Объявляет — const uint8* LooseDataStart = Data + GetLooseDataOffset();
1227 Возвращает LooseDataStart
```

<a id="sym-1548608"></a>

## FMeshDrawCommandOverrideArgs::FMeshDrawCommandOverrideArgs

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1243 · function

```
FMeshDrawCommandOverrideArgs::FMeshDrawCommandOverrideArgs()
```

AST · строки 1243–1250

```
1245 Записывает в InstanceBuffer значение nullptr
1246 Записывает в IndirectArgsBuffer значение nullptr
1247 Записывает в InstanceCullingStaticUB значение nullptr
1248 Записывает в InstanceDataByteOffset значение 0u
1249 Записывает в IndirectArgsByteOffset значение 0u
```

<a id="sym-1548609"></a>

## FMeshDrawCommandSceneArgs::FMeshDrawCommandSceneArgs

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1262 · function

```
FMeshDrawCommandSceneArgs::FMeshDrawCommandSceneArgs()
```

AST · строки 1262–1269

```
1264 Записывает в PrimitiveIdsBuffer значение nullptr
1265 Записывает в IndirectArgsBuffer значение nullptr
1266 Записывает в PrimitiveIdOffset значение 0u
1267 Записывает в IndirectArgsByteOffset значение 0u
1268 Записывает в BatchedPrimitiveSlot значение MAX_UNIFORM_BUFFER_STATIC_SLOTS
```

<a id="sym-1548610"></a>

## FMeshDrawCommand::FMeshDrawCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1327 · function

```
FMeshDrawCommand::FMeshDrawCommand()
```

AST · строки 1327–1327

```
1327 Пустое тело функции.
```

<a id="sym-1548611"></a>

## FMeshDrawCommand::FMeshDrawCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1328 · prototype

```
FMeshDrawCommand::FMeshDrawCommand(FMeshDrawCommand && Other)
```

Явное объявление · строки 1328–1328

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548612"></a>

## FMeshDrawCommand::FMeshDrawCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1329 · prototype

```
FMeshDrawCommand::FMeshDrawCommand(const FMeshDrawCommand & Other)
```

Явное объявление · строки 1329–1329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548613"></a>

## FMeshDrawCommand::operator =

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1330 · prototype

```
FMeshDrawCommand & FMeshDrawCommand::operator =(const FMeshDrawCommand & Other)
```

Явное объявление · строки 1330–1330

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1548614"></a>

## FMeshDrawCommand::operator =

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1331 · prototype

```
FMeshDrawCommand & FMeshDrawCommand::operator =(FMeshDrawCommand && Other)
```

Явное объявление · строки 1331–1331

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1548615"></a>

## FMeshDrawCommand::MatchesForDynamicInstancing

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1333 · function

```
bool FMeshDrawCommand::MatchesForDynamicInstancing(const FMeshDrawCommand & Rhs) const
```

AST · строки 1333–1346

```
1335 Возвращает CachedPipelineId == Rhs.CachedPipelineId && StencilRef == Rhs.StencilRef && ShaderBindings.MatchesForDynamicInstancing(Rhs.ShaderBindings) && VertexStreams == Rhs.VertexStreams && PrimitiveIdStreamIndex == Rhs.PrimitiveIdStreamIndex && IndexBuffer == Rhs.IndexBuffer && FirstIndex == Rhs.FirstIndex && NumPrimitives == Rhs.NumPrimitives && NumInstances == Rhs.NumInstances && ((NumPrimitives > 0 && VertexParams.BaseVertexIndex == Rhs.VertexParams.BaseVertexIndex && VertexParams.NumVertices == Rhs.VertexParams.NumVertices) || (NumPrimitives == 0 && IndirectArgs.Buffer == Rhs.IndirectArgs.Buffer && IndirectArgs.Offset == Rhs.IndirectArgs.Offset))
```

<a id="sym-1548616"></a>

## FMeshDrawCommand::GetDynamicInstancingHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1348 · function

```
uint32 FMeshDrawCommand::GetDynamicInstancingHash() const
```

AST · строки 1348–1410

```
1351 Объявляет — struct FHashKey { uint32 IndexBuffer; uint32 VertexBuffers = 0; uint32 VertexStreams = 0; uint32 PipelineId; uint32 DynamicInstancingHash; uint32 FirstIndex; uint32 NumPrimitives; uint32 NumInstances; uint32 IndirectArgsBufferOrBaseVertexIndex; uint32 NumVertices; uint32 StencilRefAndPrimitiveIdStreamIndex; static inline uint32 PointerHash(const void* Key) { // Ignoring the lower 4 bits since they are likely zero anyway. // Higher bits are more significant in 64 bit builds. return static_cast<uint32>(reinterpret_cast<UPTRINT>(Key) >> 4); }; static inline uint32 HashCombine(uint32 A, uint32 B) { return A ^ (B + 0x9e3779b9 + (A << 6) + (A >> 2)); } } HashKey;
1378 Записывает в HashKey.PipelineId значение CachedPipelineId.GetId()
1379 Записывает в HashKey.StencilRefAndPrimitiveIdStreamIndex значение StencilRef | (PrimitiveIdStreamIndex << 8)
1380 Записывает в HashKey.DynamicInstancingHash значение ShaderBindings.GetDynamicInstancingHash()
1382 Цикл — for (int index = 0; index < VertexStreams.Num(); index++)
1384   Объявляет — const FVertexInputStream& VertexInputStream = VertexStreams[index];
1385   Объявляет — const uint32 StreamIndex = VertexInputStream.StreamIndex;
1386   Объявляет — const uint32 Offset = VertexInputStream.Offset;
1388   Объявляет — uint32 Packed = (StreamIndex << 28) | Offset;
1389   Записывает в HashKey.VertexStreams значение FHashKey::HashCombine(HashKey.VertexStreams, Packed)
1390   Записывает в HashKey.VertexBuffers значение FHashKey::HashCombine(HashKey.VertexBuffers, FHashKey::PointerHash(VertexInputStream.Pointer))
1393 Записывает в HashKey.IndexBuffer значение FHashKey::PointerHash(IndexBuffer)
1394 Записывает в HashKey.FirstIndex значение FirstIndex
1395 Записывает в HashKey.NumPrimitives значение NumPrimitives
1396 Записывает в HashKey.NumInstances значение NumInstances
1398 Если (NumPrimitives > 0)
1400   Записывает в HashKey.IndirectArgsBufferOrBaseVertexIndex значение VertexParams.BaseVertexIndex
1401   Записывает в HashKey.NumVertices значение VertexParams.NumVertices
1403 Иначе
1405   Записывает в HashKey.IndirectArgsBufferOrBaseVertexIndex значение FHashKey::PointerHash(IndirectArgs.Buffer)
1406   Записывает в HashKey.NumVertices значение IndirectArgs.Offset
1409 Возвращает uint32(CityHash64((char*)&HashKey, sizeof(FHashKey)))
```

<a id="sym-1548617"></a>

## FMeshDrawCommand::GetDynamicInstancingHash::FHashKey::PointerHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1365 · function

```
uint32 FMeshDrawCommand::GetDynamicInstancingHash::FHashKey::PointerHash(const void * Key)
```

AST · строки 1365–1370

```
1369 Возвращает static_cast<uint32>(reinterpret_cast<UPTRINT>(Key) >> 4)
```

<a id="sym-1548618"></a>

## FMeshDrawCommand::GetDynamicInstancingHash::FHashKey::HashCombine

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1372 · function

```
uint32 FMeshDrawCommand::GetDynamicInstancingHash::FHashKey::HashCombine(uint32 A,uint32 B)
```

AST · строки 1372–1375

```
1374 Возвращает A ^ (B + 0x9e3779b9 + (A << 6) + (A >> 2))
```

<a id="sym-1548619"></a>

## FMeshDrawCommand::InitializeShaderBindings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1413 · function

```
void FMeshDrawCommand::InitializeShaderBindings(const FMeshProcessorShaders & Shaders)
```

Передаёт управление ShaderBindings.Initialize с аргументами Shaders. Сам вызов записан как отдельная инструкция.

AST · строки 1413–1416

```
1415 Вызывает ShaderBindings.Initialize(Shaders)
```

<a id="sym-1548620"></a>

## FMeshDrawCommand::SetStencilRef

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1418 · function

```
void FMeshDrawCommand::SetStencilRef(uint32 InStencilRef)
```

AST · строки 1418–1423

```
1420 Записывает в StencilRef значение static_cast<uint8>(InStencilRef)
1422 Вызывает checkSlow((uint32)StencilRef == InStencilRef)
```

<a id="sym-1548621"></a>

## FMeshDrawCommand::SetDrawParametersAndFinalize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1426 · prototype

```
void FMeshDrawCommand::SetDrawParametersAndFinalize(const FMeshBatch & MeshBatch,int32 BatchElementIndex,FGraphicsMinimalPipelineStateId PipelineId,const FMeshProcessorShaders * ShadersForDebugging)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535572)

Комментарий исходника

```
Called when the mesh draw command is complete.
```

<a id="sym-1548622"></a>

## FMeshDrawCommand::Finalize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1432 · function

```
void FMeshDrawCommand::Finalize(FGraphicsMinimalPipelineStateId PipelineId,const FMeshProcessorShaders * ShadersForDebugging)
```

AST · строки 1432–1436

```
1434 Записывает в CachedPipelineId значение PipelineId
1435 Вызывает ShaderBindings.Finalize(ShadersForDebugging)
```

<a id="sym-1548623"></a>

## FMeshDrawCommand::SubmitDrawBegin

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1442 · prototype

```
bool FMeshDrawCommand::SubmitDrawBegin(const FMeshDrawCommand & RESTRICT MeshDrawCommand,const FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,const FMeshDrawCommandSceneArgs & SceneArgs,uint32 InstanceFactor,FRHICommandList & RHICmdList,FMeshDrawCommandStateCache & RESTRICT StateCache,bool bAllowSkipDrawCommand)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535581)

Комментарий исходника

```
Submits the state and shader bindings to the RHI command list, but does not invoke the draw. 	 
If function returns false, then draw can be skipped because the PSO used by the draw command is not compiled yet (still precaching)
```

<a id="sym-1548624"></a>

## FMeshDrawCommand::SubmitDrawEnd

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1452 · prototype

```
void FMeshDrawCommand::SubmitDrawEnd(const FMeshDrawCommand & MeshDrawCommand,const FMeshDrawCommandSceneArgs & SceneArgs,uint32 InstanceFactor,FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535582)

Комментарий исходника

```
Submits just the draw primitive portion of the draw command.
```

<a id="sym-1548625"></a>

## FMeshDrawCommand::SubmitDrawIndirectBegin

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1458 · prototype

```
bool FMeshDrawCommand::SubmitDrawIndirectBegin(const FMeshDrawCommand & RESTRICT MeshDrawCommand,const FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,const FMeshDrawCommandSceneArgs & SceneArgs,uint32 InstanceFactor,FRHICommandList & RHICmdList,FMeshDrawCommandStateCache & RESTRICT StateCache,bool bAllowSkipDrawCommand)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535583)

Комментарий исходника

```
Submits the state and shader bindings to the RHI command list, but does not invoke the draw indirect. 
If function returns false, then draw will be skipped because PSO used by the draw command is not compiled yet (still precaching)
```

<a id="sym-1548626"></a>

## FMeshDrawCommand::SubmitDrawIndirectEnd

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1468 · prototype

```
void FMeshDrawCommand::SubmitDrawIndirectEnd(const FMeshDrawCommand & MeshDrawCommand,const FMeshDrawCommandSceneArgs & SceneArgs,uint32 InstanceFactor,FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535584)

Комментарий исходника

```
Submits just the draw indirect primitive portion of the draw command.
```

<a id="sym-1548627"></a>

## FMeshDrawCommand::SubmitDraw

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1471 · prototype

```
bool FMeshDrawCommand::SubmitDraw(const FMeshDrawCommand & RESTRICT MeshDrawCommand,const FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,const FMeshDrawCommandSceneArgs & SceneArgs,uint32 InstanceFactor,FRHICommandList & CommandList,class FMeshDrawCommandStateCache & RESTRICT StateCache)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535585)

Комментарий исходника

```
Submits commands to the RHI Commandlist to draw the MeshDrawCommand.
```

<a id="sym-1548628"></a>

## FMeshDrawCommand::GetPipelineStateSortingKey

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1480 · prototype

```
uint64 FMeshDrawCommand::GetPipelineStateSortingKey(FRHICommandList & RHICmdList,const FGraphicsPipelineRenderTargetsInfo & RenderTargetsInfo) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535588)

Комментарий исходника

```
Returns the pipeline state sort key, which can be used for sorting material draws to reduce context switches.
```

<a id="sym-1548629"></a>

## FMeshDrawCommand::GetPipelineStateSortingKey

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1483 · prototype

```
uint64 FMeshDrawCommand::GetPipelineStateSortingKey(const FGraphicsPipelineRenderTargetsInfo & RenderTargetsInfo) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535589)

Комментарий исходника

```
Returns the pipeline state sort key, which can be used for sorting material draws to reduce context switches. This variant will not attempt to create a PSO if it doesn't exist yet and will just return the fallback.
```

<a id="sym-1548630"></a>

## GetTypeHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1485 · function

```
FORCENOINLINE uint32 GetTypeHash(const FMeshDrawCommand & Other)
```

Возвращает результат Other.CachedPipelineId.GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1485–1488

```
1487 Возвращает Other.CachedPipelineId.GetId()
```

<a id="sym-1548631"></a>

## FMeshDrawCommand::SetDebugData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1490 · prototype

```
void FMeshDrawCommand::SetDebugData(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterial * Material,const FMaterialRenderProxy * MaterialRenderProxy,const FMeshProcessorShaders & UntypedShaders,const FVertexFactory * VertexFactory,const FMeshBatch & MeshBatch,int32 PSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535590)

<a id="sym-1548632"></a>

## FMeshDrawCommand::SetDebugData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1492 · function

```
void FMeshDrawCommand::SetDebugData(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterial * Material,const FMaterialRenderProxy * MaterialRenderProxy,const FMeshProcessorShaders & UntypedShaders,const FVertexFactory * VertexFactory,const FMeshBatch & MeshBatch,int32 PSOCollectorIndex)
```

AST · строки 1492–1492

```
1492 Пустое тело функции.
```

<a id="sym-1548633"></a>

## FMeshDrawCommand::GetAllocatedSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1495 · function

```
SIZE_T FMeshDrawCommand::GetAllocatedSize() const
```

AST · строки 1495–1498

```
1497 Возвращает ShaderBindings.GetAllocatedSize() + VertexStreams.GetAllocatedSize()
```

<a id="sym-1548634"></a>

## FMeshDrawCommand::GetDebugDataSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1500 · function

```
SIZE_T FMeshDrawCommand::GetDebugDataSize() const
```

AST · строки 1500–1507

```
1502 Ветка препроцессора — #if MESH_DRAW_COMMAND_DEBUG_DATA
1503   Возвращает sizeof(DebugData)
1504   Ветка препроцессора — #else
1505     Возвращает 0
```

<a id="sym-1548635"></a>

## FMeshDrawCommand::ClearDebugPrimitiveSceneProxy

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1510 · function

```
void FMeshDrawCommand::ClearDebugPrimitiveSceneProxy() const
```

Выполняет присваивание DebugData.PrimitiveSceneProxyIfNotUsingStateBuckets из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1510–1513

```
1512 Записывает в DebugData.PrimitiveSceneProxyIfNotUsingStateBuckets значение nullptr
```

<a id="sym-1548636"></a>

## FMeshDrawCommand::GetDebugData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1515 · function

```
const FMeshDrawCommandDebugData & FMeshDrawCommand::GetDebugData() const
```

Границы Ctags · строки 1515–1518

```
1517 Возвращает DebugData
```

<a id="sym-1548637"></a>

## FMeshDrawCommand::SetStatsData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1527 · prototype

```
void FMeshDrawCommand::SetStatsData(const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535591)

<a id="sym-1548638"></a>

## FMeshDrawCommand::GetStatsData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1528 · prototype

```
void FMeshDrawCommand::GetStatsData(FVisibleMeshDrawCommandStatsData & OutVisibleStatsData) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535592)

<a id="sym-1548639"></a>

## FMeshDrawCommand::SetStatsData

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1531 · function

```
void FMeshDrawCommand::SetStatsData(const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

AST · строки 1531–1531

```
1531 Пустое тело функции.
```

<a id="sym-1548640"></a>

## FMeshDrawCommandSortKey::operator !=

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1565 · function

```
bool FMeshDrawCommandSortKey::operator !=(FMeshDrawCommandSortKey B) const
```

Результат определяет оператор != для левого операнда PackedData и правого операнда B.PackedData.

AST · строки 1565–1568

```
1567 Возвращает PackedData != B.PackedData
```

<a id="sym-1548641"></a>

## FMeshDrawCommandSortKey::operator <

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1570 · function

```
bool FMeshDrawCommandSortKey::operator <(FMeshDrawCommandSortKey B) const
```

Результат определяет оператор < для левого операнда PackedData и правого операнда B.PackedData.

AST · строки 1570–1573

```
1572 Возвращает PackedData < B.PackedData
```

<a id="sym-1548642"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1607 · prototype

```
ENUM_CLASS_FLAGS(EFVisibleMeshDrawCommandFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548643"></a>

## uint32

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1608 · prototype

```
static_assert (<(1U<<uint32 (EFVisibleMeshDrawCommandFlags::NumBits)),"EFVisibleMeshDrawCommandFlags::NumBits too small to represent all flags in EFVisibleMeshDrawCommandFlags.") uint32(EFVisibleMeshDrawCommandFlags::All)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 435](symbols-1530.md#sym-1529540) · [строка 94](symbols-1531.md#sym-1530179) · [строка 26](symbols-1531.md#sym-1530548) · [строка 33](symbols-1531.md#sym-1530549)

<a id="sym-1548644"></a>

## FPersistentPrimitiveIndex::IsValid

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1615 · function

```
bool FPersistentPrimitiveIndex::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 1615–1615

```
1615 Возвращает Index != INDEX_NONE
```

<a id="sym-1548645"></a>

## FPersistentPrimitiveIndex::operator ==

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1618 · function

```
bool FPersistentPrimitiveIndex::operator ==(FPersistentPrimitiveIndex B) const
```

Результат определяет оператор == для левого операнда Index и правого операнда B.Index.

AST · строки 1618–1621

```
1620 Возвращает Index == B.Index
```

<a id="sym-1548646"></a>

## GetTypeHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1623 · function

```
uint32 GetTypeHash(FPersistentPrimitiveIndex PersistentPrimitiveIndex)
```

Возвращает результат GetTypeHash с аргументами PersistentPrimitiveIndex.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1623–1626

```
1625 Возвращает GetTypeHash(PersistentPrimitiveIndex.Index)
```

<a id="sym-1548647"></a>

## FMeshDrawCommandPrimitiveIdInfo::FMeshDrawCommandPrimitiveIdInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1634 · function

```
FMeshDrawCommandPrimitiveIdInfo::FMeshDrawCommandPrimitiveIdInfo()
```

Границы Ctags · строки 1634–1634

```
1634 Пустое тело функции.
```

<a id="sym-1548648"></a>

## FMeshDrawCommandPrimitiveIdInfo::FMeshDrawCommandPrimitiveIdInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1637 · function

```
FMeshDrawCommandPrimitiveIdInfo::FMeshDrawCommandPrimitiveIdInfo(int32 InScenePrimitiveId,FPersistentPrimitiveIndex InDrawPrimitiveId,int32 InInstanceSceneDataOffset)
```

Границы Ctags · строки 1637–1643

```
1642 Пустое тело функции.
```

<a id="sym-1548649"></a>

## FMeshDrawCommandPrimitiveIdInfo::FMeshDrawCommandPrimitiveIdInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1647 · function

```
FMeshDrawCommandPrimitiveIdInfo::FMeshDrawCommandPrimitiveIdInfo(int32 InDrawPrimitiveId,int32 InScenePrimitiveId,int32 InInstanceSceneDataOffset)
```

Границы Ctags · строки 1647–1653

```
1652 Пустое тело функции.
```

<a id="sym-1548650"></a>

## FMeshDrawCommandCullingPayload::PackScreenSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1688 · function

```
uint32 FMeshDrawCommandCullingPayload::PackScreenSize(float ScreenSize)
```

AST · строки 1688–1693

```
1690 Объявляет — constexpr float MaxExpressibleValue = (float)(0x1FFFU) / (float)(1 << 10);
1691 Записывает в ScreenSize значение FMath::Clamp(ScreenSize, 0.f, MaxExpressibleValue)
1692 Возвращает (uint32)(ScreenSize * (1 << 10)) & 0x1FFF
```

<a id="sym-1548651"></a>

## FMeshDrawCommandCullingPayload::UnpackScreenSize

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1695 · function

```
float FMeshDrawCommandCullingPayload::UnpackScreenSize(uint32 PackedScreenSize)
```

AST · строки 1695–1698

```
1697 Возвращает (float)(PackedScreenSize & 0x1FFFU) / (float)(1 << 10)
```

<a id="sym-1548652"></a>

## CreateCullingPayload

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1701 · function

```
FMeshDrawCommandCullingPayload CreateCullingPayload(FMeshBatch const & MeshBatch,FMeshBatchElement const & MeshBatchElement)
```

AST · строки 1701–1709

```
1703 Объявляет — FMeshDrawCommandCullingPayload CullingPayload;
1704 Записывает в CullingPayload.LodIndex значение MeshBatch.LODIndex
1705 Записывает в CullingPayload.MinScreenSize значение FMeshDrawCommandCullingPayload::PackScreenSize(MeshBatchElement.MinScreenSize)
1706 Записывает в CullingPayload.MaxScreenSize значение FMeshDrawCommandCullingPayload::PackScreenSize(MeshBatchElement.MaxScreenSize)
1707 Записывает в CullingPayload.DynamicMeshBoundsIndex значение MeshBatch.DynamicMeshBoundsIndex
1708 Возвращает CullingPayload
```

<a id="sym-1548653"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1724 · prototype

```
ENUM_CLASS_FLAGS(EMeshDrawCommandCullingPayloadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548654"></a>

## uint32

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1725 · prototype

```
static_assert (<(1U<<uint32 (EMeshDrawCommandCullingPayloadFlags::NumBits)),"EMeshDrawCommandCullingPayloadFlags::NumBits too small to represent all flags in EMeshDrawCommandCullingPayloadFlags.") uint32(EMeshDrawCommandCullingPayloadFlags::All)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 435](symbols-1530.md#sym-1529540) · [строка 94](symbols-1531.md#sym-1530179) · [строка 26](symbols-1531.md#sym-1530548) · [строка 33](symbols-1531.md#sym-1530549)

<a id="sym-1548655"></a>

## FMeshPassDrawListContext::~FMeshPassDrawListContext

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1733 · prototype

```
FMeshPassDrawListContext::~FMeshPassDrawListContext()
```

Явное объявление · строки 1733–1733

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548656"></a>

## FMeshPassDrawListContext::AddCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1735 · prototype

```
FMeshDrawCommand & FMeshPassDrawListContext::AddCommand(FMeshDrawCommand & Initializer,uint32 NumElements)
```

Явное объявление · строки 1735–1735

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548657"></a>

## FMeshPassDrawListContext::FinalizeCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1737 · prototype

```
void FMeshPassDrawListContext::FinalizeCommand(const FMeshBatch & MeshBatch,int32 BatchElementIndex,const FMeshDrawCommandPrimitiveIdInfo & IdInfo,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,FMeshDrawCommandSortKey SortKey,EFVisibleMeshDrawCommandFlags Flags,const FGraphicsMinimalPipelineStateInitializer & PipelineState,const FMeshProcessorShaders * ShadersForDebugging,FMeshDrawCommand & MeshDrawCommand)
```

Явное объявление · строки 1737–1737

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548658"></a>

## FVisibleMeshDrawCommand::Setup

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1768 · function

```
void FVisibleMeshDrawCommand::Setup(const FMeshDrawCommand * InMeshDrawCommand,const FMeshDrawCommandPrimitiveIdInfo & InPrimitiveIdInfo,int32 InStateBucketId,ERasterizerFillMode InMeshFillMode,ERasterizerCullMode InMeshCullMode,EFVisibleMeshDrawCommandFlags InFlags,FMeshDrawCommandSortKey InSortKey,FMeshDrawCommandCullingPayload InCullingPayload,EMeshDrawCommandCullingPayloadFlags InCullingPayloadFlags,const uint32 * InRunArray=nullptr,int32 InNumRuns=0)
```

AST · строки 1768–1793

```
1781 Записывает в MeshDrawCommand значение InMeshDrawCommand
1782 Записывает в PrimitiveIdInfo значение InPrimitiveIdInfo
1783 Записывает в PrimitiveIdBufferOffset значение -1
1784 Записывает в StateBucketId значение InStateBucketId
1785 Записывает в MeshFillMode значение InMeshFillMode
1786 Записывает в MeshCullMode значение InMeshCullMode
1787 Записывает в SortKey значение InSortKey
1788 Записывает в Flags значение InFlags
1789 Записывает в CullingPayload значение InCullingPayload
1790 Записывает в CullingPayloadFlags значение InCullingPayloadFlags
1791 Записывает в RunArray значение InRunArray
1792 Записывает в NumRuns значение InNumRuns
```

<a id="sym-1548659"></a>

## FCompareFMeshDrawCommands::operator () 

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1828 · function

```
bool FCompareFMeshDrawCommands::operator () (const FVisibleMeshDrawCommand & A,const FVisibleMeshDrawCommand & B) const
```

AST · строки 1828–1843

```
1831 Если (A.SortKey != B.SortKey)
1833   Возвращает A.SortKey < B.SortKey
1837 Если (A.StateBucketId != B.StateBucketId)
1839   Возвращает A.StateBucketId < B.StateBucketId
1842 Возвращает false
```

<a id="sym-1548660"></a>

## FDynamicPassMeshDrawListContext::FDynamicPassMeshDrawListContext

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1860 · function

```
FDynamicPassMeshDrawListContext::FDynamicPassMeshDrawListContext(FDynamicMeshDrawCommandStorage & InDrawListStorage,FMeshCommandOneFrameArray & InDrawList,FGraphicsMinimalPipelineStateSet & InPipelineStateSet,bool & InNeedsShaderInitialisation)
```

AST · строки 1860–1871

```
1866 Инициализирует — : DrawListStorage(InDrawListStorage), DrawList(InDrawList), GraphicsMinimalPipelineStateSet(InPipelineStateSet), NeedsShaderInitialisation(InNeedsShaderInitialisation)
1871 Пустое тело функции.
```

<a id="sym-1548661"></a>

## FDynamicPassMeshDrawListContext::AddCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1873 · function

```
FMeshDrawCommand & FDynamicPassMeshDrawListContext::AddCommand(FMeshDrawCommand & Initializer,uint32 NumElements)
```

Границы Ctags · строки 1873–1878

```
1875 Объявляет — const int32 Index = DrawListStorage.MeshDrawCommands.AddElement(Initializer);
1876 Объявляет — FMeshDrawCommand& NewCommand = DrawListStorage.MeshDrawCommands[Index];
1877 Возвращает NewCommand
```

<a id="sym-1548662"></a>

## FDynamicPassMeshDrawListContext::FinalizeCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1880 · function

```
void FDynamicPassMeshDrawListContext::FinalizeCommand(const FMeshBatch & MeshBatch,int32 BatchElementIndex,const FMeshDrawCommandPrimitiveIdInfo & IdInfo,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,FMeshDrawCommandSortKey SortKey,EFVisibleMeshDrawCommandFlags Flags,const FGraphicsMinimalPipelineStateInitializer & PipelineState,const FMeshProcessorShaders * ShadersForDebugging,FMeshDrawCommand & MeshDrawCommand)
```

AST · строки 1880–1907

```
1892 Объявляет — FGraphicsMinimalPipelineStateId PipelineId = FGraphicsMinimalPipelineStateId::GetPipelineStateId(PipelineState, GraphicsMinimalPipelineStateSet, NeedsShaderInitialisation);
1894 Вызывает MeshDrawCommand.SetDrawParametersAndFinalize(MeshBatch, BatchElementIndex, PipelineId, ShadersForDebugging)
1896 Объявляет — FVisibleMeshDrawCommand NewVisibleMeshDrawCommand;
1899 Объявляет — const FMeshBatchElement& MeshBatchElement = MeshBatch.Elements[BatchElementIndex];
1900 Вызывает NewVisibleMeshDrawCommand.Setup(&MeshDrawCommand, IdInfo, -1, MeshFillMode, MeshCullMode, Flags, SortKey, CreateCullingPayload(MeshBatch, MeshBatchElement), EMeshDrawCommandCullingPayloadFlags::NoScreenSizeCull, MeshBatchElement.bIsInstanceRuns ? MeshBatchElement.InstanceRuns : nullptr, MeshBatchElement.bIsInstanceRuns ? MeshBatchElement.NumInstances : 0 )
1906 Вызывает DrawList.Add(NewVisibleMeshDrawCommand)
```

<a id="sym-1548663"></a>

## FDynamicPassMeshDrawListContext::AddVisibleMeshDrawCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1912 · function

```
void FDynamicPassMeshDrawListContext::AddVisibleMeshDrawCommand(const FVisibleMeshDrawCommand & VisibleMeshDrawCommand)
```

Передаёт управление DrawList.Add с аргументами VisibleMeshDrawCommand. Сам вызов записан как отдельная инструкция.

AST · строки 1912–1915

```
1914 Вызывает DrawList.Add(VisibleMeshDrawCommand)
```

<a id="sym-1548664"></a>

## FCachedMeshDrawCommandInfo::FCachedMeshDrawCommandInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1935 · function

```
FCachedMeshDrawCommandInfo::FCachedMeshDrawCommandInfo()
```

AST · строки 1935–1936

```
1935 Инициализирует — : FCachedMeshDrawCommandInfo(EMeshPass::Num)
1936 Пустое тело функции.
```

<a id="sym-1548665"></a>

## FCachedMeshDrawCommandInfo::FCachedMeshDrawCommandInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1938 · function

```
FCachedMeshDrawCommandInfo::FCachedMeshDrawCommandInfo(EMeshPass::Type InMeshPass)
```

AST · строки 1938–1946

```
1938 Инициализирует — : SortKey(FMeshDrawCommandSortKey::Default), CommandIndex(INDEX_NONE), StateBucketId(INDEX_NONE), MeshPass(InMeshPass), MeshFillMode(ERasterizerFillMode_Num), MeshCullMode(ERasterizerCullMode_Num), Flags(EFVisibleMeshDrawCommandFlags::Default)
1946 Пустое тело функции.
```

<a id="sym-1548666"></a>

## FCachedPassMeshDrawList::FCachedPassMeshDrawList

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1977 · function

```
FCachedPassMeshDrawList::FCachedPassMeshDrawList()
```

AST · строки 1977–1979

```
1977 Инициализирует — : LowestFreeIndexSearchStart(0)
1979 Пустое тело функции.
```

<a id="sym-1548667"></a>

## FMeshDrawCommandCount::FMeshDrawCommandCount

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1988 · function

```
FMeshDrawCommandCount::FMeshDrawCommandCount()
```

AST · строки 1988–1992

```
1988 Инициализирует — : Num(0)
1990 Пустое тело функции.
```

<a id="sym-1548668"></a>

## FMeshDrawCommandCount::FMeshDrawCommandCount

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 1994 · function

```
FMeshDrawCommandCount::FMeshDrawCommandCount(FMeshDrawCommandCount && Other)
```

AST · строки 1994–1998

```
1994 Инициализирует — : Num(Other.Num.load())
1996 Пустое тело функции.
```

<a id="sym-1548669"></a>

## MeshDrawCommandKeyFuncs::Matches

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2008 · function

```
bool MeshDrawCommandKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Возвращает результат A.MatchesForDynamicInstancing с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2008–2011

```
2010 Возвращает A.MatchesForDynamicInstancing(B)
```

<a id="sym-1548670"></a>

## MeshDrawCommandKeyFuncs::GetKeyHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2014 · function

```
uint32 MeshDrawCommandKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат Key.GetDynamicInstancingHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2014–2017

```
2016 Возвращает Key.GetDynamicInstancingHash()
```

<a id="sym-1548671"></a>

## FCachedPassMeshDrawListContext::FMeshPassScope::FMeshPassScope

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2028 · prototype

```
FCachedPassMeshDrawListContext::FMeshPassScope::FMeshPassScope(const FMeshPassScope &)
```

Явное объявление · строки 2028–2028

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1548672"></a>

## FCachedPassMeshDrawListContext::FMeshPassScope::operator =

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2029 · prototype

```
FMeshPassScope & FCachedPassMeshDrawListContext::FMeshPassScope::operator =(const FMeshPassScope &)
```

Явное объявление · строки 2029–2029

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1548673"></a>

## FCachedPassMeshDrawListContext::FMeshPassScope::FMeshPassScope

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2031 · function

```
FCachedPassMeshDrawListContext::FMeshPassScope::FMeshPassScope(FCachedPassMeshDrawListContext & InContext,EMeshPass::Type MeshPass)
```

AST · строки 2031–2035

```
2032 Инициализирует — : Context(InContext)
2034 Вызывает Context.BeginMeshPass(MeshPass)
```

<a id="sym-1548674"></a>

## FCachedPassMeshDrawListContext::FMeshPassScope::~FMeshPassScope

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2037 · function

```
FCachedPassMeshDrawListContext::FMeshPassScope::~FMeshPassScope()
```

Передаёт управление Context.EndMeshPass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2037–2040

```
2039 Вызывает Context.EndMeshPass()
```

<a id="sym-1548675"></a>

## FCachedPassMeshDrawListContext::FCachedPassMeshDrawListContext

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2046 · prototype

```
FCachedPassMeshDrawListContext::FCachedPassMeshDrawListContext(FScene & InScene)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535610)

<a id="sym-1548676"></a>

## FCachedPassMeshDrawListContext::ReserveMemoryForCommands

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2048 · function

```
void FCachedPassMeshDrawListContext::ReserveMemoryForCommands(int32 MaxCommandsExpected)
```

Границы Ctags · строки 2048–2048

```
2048 Пустое тело функции.
```

<a id="sym-1548677"></a>

## FCachedPassMeshDrawListContext::AddCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2049 · prototype

```
FMeshDrawCommand & FCachedPassMeshDrawListContext::AddCommand(FMeshDrawCommand & Initializer,uint32 NumElements)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535611)

<a id="sym-1548678"></a>

## FCachedPassMeshDrawListContext::BeginMeshPass

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2051 · prototype

```
void FCachedPassMeshDrawListContext::BeginMeshPass(EMeshPass::Type MeshPass)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535612)

<a id="sym-1548679"></a>

## FCachedPassMeshDrawListContext::EndMeshPass

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2052 · prototype

```
void FCachedPassMeshDrawListContext::EndMeshPass()
```

[Разбор связанной реализации](symbols-1536.md#sym-1535613)

<a id="sym-1548680"></a>

## FCachedPassMeshDrawListContext::BeginMesh

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2054 · prototype

```
void FCachedPassMeshDrawListContext::BeginMesh(int32 SceneInfoIndex,int32 MeshIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1548681"></a>

## FCachedPassMeshDrawListContext::EndMesh

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2055 · prototype

```
void FCachedPassMeshDrawListContext::EndMesh()
```

Реализация для этой записи пока не установлена.

<a id="sym-1548682"></a>

## FCachedPassMeshDrawListContext::GetCommandInfoAndReset

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2057 · prototype

```
FCachedMeshDrawCommandInfo FCachedPassMeshDrawListContext::GetCommandInfoAndReset()
```

[Разбор связанной реализации](symbols-1536.md#sym-1535614)

<a id="sym-1548683"></a>

## FCachedPassMeshDrawListContext::HasAnyLooseParameterBuffers

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2058 · function

```
bool FCachedPassMeshDrawListContext::HasAnyLooseParameterBuffers() const
```

AST · строки 2058–2058

```
2058 Возвращает bAnyLooseParameterBuffers
```

<a id="sym-1548684"></a>

## FCachedPassMeshDrawListContext::FinalizeCommandCommon

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2061 · prototype

```
void FCachedPassMeshDrawListContext::FinalizeCommandCommon(const FMeshBatch & MeshBatch,int32 BatchElementIndex,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,FMeshDrawCommandSortKey SortKey,EFVisibleMeshDrawCommandFlags Flags,const FGraphicsMinimalPipelineStateInitializer & PipelineState,const FMeshProcessorShaders * ShadersForDebugging,FMeshDrawCommand & MeshDrawCommand)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535615)

<a id="sym-1548685"></a>

## FCachedPassMeshDrawListContextImmediate::FCachedPassMeshDrawListContextImmediate

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2083 · function

```
FCachedPassMeshDrawListContextImmediate::FCachedPassMeshDrawListContextImmediate(FScene & InScene)
```

AST · строки 2083–2083

```
2083 Инициализирует — : FCachedPassMeshDrawListContext(InScene)
2083 Пустое тело функции.
```

<a id="sym-1548686"></a>

## FCachedPassMeshDrawListContextImmediate::FinalizeCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2085 · prototype

```
void FCachedPassMeshDrawListContextImmediate::FinalizeCommand(const FMeshBatch & MeshBatch,int32 BatchElementIndex,const FMeshDrawCommandPrimitiveIdInfo & IdInfo,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,FMeshDrawCommandSortKey SortKey,EFVisibleMeshDrawCommandFlags Flags,const FGraphicsMinimalPipelineStateInitializer & PipelineState,const FMeshProcessorShaders * ShadersForDebugging,FMeshDrawCommand & MeshDrawCommand)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535616)

<a id="sym-1548687"></a>

## FCachedPassMeshDrawListContextDeferred::FCachedPassMeshDrawListContextDeferred

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2101 · function

```
FCachedPassMeshDrawListContextDeferred::FCachedPassMeshDrawListContextDeferred(FScene & InScene)
```

AST · строки 2101–2101

```
2101 Инициализирует — : FCachedPassMeshDrawListContext(InScene)
2101 Пустое тело функции.
```

<a id="sym-1548688"></a>

## FCachedPassMeshDrawListContextDeferred::ReserveMemoryForCommands

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2103 · function

```
void FCachedPassMeshDrawListContextDeferred::ReserveMemoryForCommands(int32 MaxCommandsExpected)
```

AST · строки 2103–2113

```
2105 Если (LIKELY(MaxCommandsExpected))
2107   Вызывает DeferredCommands.Reserve(MaxCommandsExpected)
2108   Если (LIKELY(bUseGPUScene))
2110     Вызывает DeferredCommandHashes.Reserve(DeferredCommands.Max())
```

<a id="sym-1548689"></a>

## FCachedPassMeshDrawListContextDeferred::FinalizeCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2115 · prototype

```
void FCachedPassMeshDrawListContextDeferred::FinalizeCommand(const FMeshBatch & MeshBatch,int32 BatchElementIndex,const FMeshDrawCommandPrimitiveIdInfo & IdInfo,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,FMeshDrawCommandSortKey SortKey,EFVisibleMeshDrawCommandFlags Flags,const FGraphicsMinimalPipelineStateInitializer & PipelineState,const FMeshProcessorShaders * ShadersForDebugging,FMeshDrawCommand & MeshDrawCommand)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535617)

<a id="sym-1548690"></a>

## FCachedPassMeshDrawListContextDeferred::DeferredFinalizeMeshDrawCommands

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2127 · prototype

```
void FCachedPassMeshDrawListContextDeferred::DeferredFinalizeMeshDrawCommands(const TArrayView<FPrimitiveSceneInfo * > & SceneInfos,int32 Start,int32 End)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535618)

<a id="sym-1548691"></a>

## TMeshProcessorShaders::TMeshProcessorShaders

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2148 · prototype

```
TMeshProcessorShaders::TMeshProcessorShaders()
```

Явное объявление · строки 2148–2148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548692"></a>

## TMeshProcessorShaders::GetUntypedShaders

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2150 · function

```
FMeshProcessorShaders TMeshProcessorShaders::GetUntypedShaders() const
```

AST с фрагментами · строки 2150–2163

```
2152 Объявляет — FMeshProcessorShaders Shaders;
2153 Записывает в Shaders.VertexShader значение VertexShader
2154 Записывает в Shaders.PixelShader значение PixelShader
2155 Записывает в Shaders.GeometryShader значение GeometryShader
2156 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Shaders.ComputeShader = ComputeShader;
2158 Ветка препроцессора — #if RHI_RAYTRACING
2159   Записывает в Shaders.RayTracingShader значение RayTracingShader
2161 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Shaders;
```

<a id="sym-1548693"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2172 · prototype

```
ENUM_CLASS_FLAGS(EMeshPassFeatures)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548694"></a>

## FMeshPassProcessorRenderState::FMeshPassProcessorRenderState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2179 · prototype

```
FMeshPassProcessorRenderState::FMeshPassProcessorRenderState()
```

Явное объявление · строки 2179–2179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548695"></a>

## FMeshPassProcessorRenderState::FMeshPassProcessorRenderState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2180 · prototype

```
FMeshPassProcessorRenderState::FMeshPassProcessorRenderState(const FMeshPassProcessorRenderState & DrawRenderState)
```

Явное объявление · строки 2180–2180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548696"></a>

## FMeshPassProcessorRenderState::~FMeshPassProcessorRenderState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2181 · prototype

```
FMeshPassProcessorRenderState::~FMeshPassProcessorRenderState()
```

Явное объявление · строки 2181–2181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548697"></a>

## FMeshPassProcessorRenderState::SetBlendState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2184 · function

```
void FMeshPassProcessorRenderState::SetBlendState(FRHIBlendState * InBlendState)
```

Выполняет присваивание BlendState из InBlendState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2184–2187

```
2186 Записывает в BlendState значение InBlendState
```

<a id="sym-1548698"></a>

## FMeshPassProcessorRenderState::GetBlendState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2189 · function

```
FRHIBlendState * FMeshPassProcessorRenderState::GetBlendState() const
```

AST · строки 2189–2192

```
2191 Возвращает BlendState
```

<a id="sym-1548699"></a>

## FMeshPassProcessorRenderState::SetDepthStencilState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2194 · function

```
void FMeshPassProcessorRenderState::SetDepthStencilState(FRHIDepthStencilState * InDepthStencilState)
```

AST · строки 2194–2198

```
2196 Записывает в DepthStencilState значение InDepthStencilState
2197 Записывает в StencilRef значение 0
```

<a id="sym-1548700"></a>

## FMeshPassProcessorRenderState::SetStencilRef

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2200 · function

```
void FMeshPassProcessorRenderState::SetStencilRef(uint32 InStencilRef)
```

Выполняет присваивание StencilRef из InStencilRef. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2200–2203

```
2202 Записывает в StencilRef значение InStencilRef
```

<a id="sym-1548701"></a>

## FMeshPassProcessorRenderState::GetDepthStencilState

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2205 · function

```
FRHIDepthStencilState * FMeshPassProcessorRenderState::GetDepthStencilState() const
```

AST · строки 2205–2208

```
2207 Возвращает DepthStencilState
```

<a id="sym-1548702"></a>

## FMeshPassProcessorRenderState::SetDepthStencilAccess

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2210 · function

```
void FMeshPassProcessorRenderState::SetDepthStencilAccess(FExclusiveDepthStencil::Type InDepthStencilAccess)
```

Выполняет присваивание DepthStencilAccess из InDepthStencilAccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2210–2213

```
2212 Записывает в DepthStencilAccess значение InDepthStencilAccess
```

<a id="sym-1548703"></a>

## FMeshPassProcessorRenderState::GetDepthStencilAccess

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2215 · function

```
FExclusiveDepthStencil::Type FMeshPassProcessorRenderState::GetDepthStencilAccess() const
```

Границы Ctags · строки 2215–2218

```
2217 Возвращает DepthStencilAccess
```

<a id="sym-1548704"></a>

## FMeshPassProcessorRenderState::GetStencilRef

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2220 · function

```
uint32 FMeshPassProcessorRenderState::GetStencilRef() const
```

AST · строки 2220–2223

```
2222 Возвращает StencilRef
```

<a id="sym-1548705"></a>

## FMeshPassProcessorRenderState::ApplyToPSO

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2225 · function

```
void FMeshPassProcessorRenderState::ApplyToPSO(FGraphicsPipelineStateInitializer & GraphicsPSOInit) const
```

AST · строки 2225–2229

```
2227 Записывает в GraphicsPSOInit.BlendState значение BlendState
2228 Записывает в GraphicsPSOInit.DepthStencilState значение DepthStencilState
```

<a id="sym-1548706"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2253 · prototype

```
ENUM_CLASS_FLAGS(EDrawingPolicyOverrideFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548707"></a>

## FMeshPassProcessor::FMeshPassProcessor

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2269 · function

```
FMeshPassProcessor::FMeshPassProcessor(const FScene * InScene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2269–2270

```
2269 Инициализирует — : FMeshPassProcessor(EMeshPass::Num, InScene, InFeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext)
2270 Пустое тело функции.
```

<a id="sym-1548708"></a>

## FMeshPassProcessor::FMeshPassProcessor

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2272 · prototype

```
FMeshPassProcessor::FMeshPassProcessor(EMeshPass::Type InMeshPassType,const FScene * InScene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535600)

<a id="sym-1548709"></a>

## FMeshPassProcessor::FMeshPassProcessor

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2273 · prototype

```
FMeshPassProcessor::FMeshPassProcessor(const TCHAR * InMeshPassName,const FScene * InScene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535601)

<a id="sym-1548710"></a>

## FMeshPassProcessor::~FMeshPassProcessor

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2275 · prototype

```
FMeshPassProcessor::~FMeshPassProcessor()
```

Явное объявление · строки 2275–2275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548711"></a>

## FMeshPassProcessor::SetDrawListContext

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2277 · function

```
void FMeshPassProcessor::SetDrawListContext(FMeshPassDrawListContext * InDrawListContext)
```

Выполняет присваивание DrawListContext из InDrawListContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2277–2280

```
2279 Записывает в DrawListContext значение InDrawListContext
```

<a id="sym-1548712"></a>

## FMeshPassProcessor::AddMeshBatch

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2284 · prototype

```
void FMeshPassProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

Явное объявление · строки 2284–2284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548713"></a>

## FMeshPassProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2287 · function

```
void FMeshPassProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 2287–2287

```
2287 Пустое тело функции.
```

<a id="sym-1548714"></a>

## FMeshPassProcessor::InverseCullMode

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2289 · function

```
ERasterizerCullMode FMeshPassProcessor::InverseCullMode(ERasterizerCullMode CullMode)
```

AST · строки 2289–2292

```
2291 Возвращает CullMode == CM_None ? CM_None : (CullMode == CM_CCW ? CM_CW : CM_CCW)
```

<a id="sym-1548715"></a>

## FMeshPassProcessor::ComputeMeshOverrideSettings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2300 · prototype

```
FMeshDrawingPolicyOverrideSettings FMeshPassProcessor::ComputeMeshOverrideSettings(const FPSOPrecacheParams & PrecachePSOParams)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535602)

<a id="sym-1548716"></a>

## FMeshPassProcessor::ComputeMeshOverrideSettings

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2301 · prototype

```
FMeshDrawingPolicyOverrideSettings FMeshPassProcessor::ComputeMeshOverrideSettings(const FMeshBatch & Mesh)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535603)

<a id="sym-1548717"></a>

## FMeshPassProcessor::ComputeMeshFillMode

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2303 · prototype

```
ERasterizerFillMode FMeshPassProcessor::ComputeMeshFillMode(const FMaterial & InMaterialResource,const FMeshDrawingPolicyOverrideSettings & InOverrideSettings)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535604)

<a id="sym-1548718"></a>

## FMeshPassProcessor::ComputeMeshCullMode

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2304 · prototype

```
ERasterizerCullMode FMeshPassProcessor::ComputeMeshCullMode(const FMaterial & InMaterialResource,const FMeshDrawingPolicyOverrideSettings & InOverrideSettings)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535605)

<a id="sym-1548719"></a>

## FMeshPassProcessor::BuildMeshDrawCommands

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2307 · prototype

```
void FMeshPassProcessor::BuildMeshDrawCommands(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,const FMeshPassProcessorRenderState & RESTRICT DrawRenderState,const PassShadersType & PassShaders,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,FMeshDrawCommandSortKey SortKey,EMeshPassFeatures MeshPassFeatures,const ShaderElementDataType & ShaderElementData)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548751)

<a id="sym-1548720"></a>

## FMeshPassProcessor::AddGraphicsPipelineStateInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2322 · prototype

```
void FMeshPassProcessor::AddGraphicsPipelineStateInitializer(const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FMaterial & RESTRICT MaterialResource,const FMeshPassProcessorRenderState & RESTRICT DrawRenderState,const FGraphicsPipelineRenderTargetsInfo & RESTRICT RenderTargetsInfo,const PassShadersType & PassShaders,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,EMeshPassFeatures MeshPassFeatures,bool bRequired,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548752)

<a id="sym-1548721"></a>

## FMeshPassProcessor::AddGraphicsPipelineStateInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2336 · prototype

```
void FMeshPassProcessor::AddGraphicsPipelineStateInitializer(const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FMaterial & RESTRICT MaterialResource,const FMeshPassProcessorRenderState & RESTRICT DrawRenderState,const FGraphicsPipelineRenderTargetsInfo & RESTRICT RenderTargetsInfo,const PassShadersType & PassShaders,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,EMeshPassFeatures MeshPassFeatures,ESubpassHint SubpassHint,uint8 SubpassIndex,bool bRequired,int32 PSOCollectorIndex,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1549.md#sym-1548753)

<a id="sym-1548722"></a>

## FMeshPassProcessor::GetDrawCommandPrimitiveId

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2353 · prototype

```
FMeshDrawCommandPrimitiveIdInfo FMeshPassProcessor::GetDrawCommandPrimitiveId(const FPrimitiveSceneInfo * RESTRICT PrimitiveSceneInfo,const FMeshBatchElement & BatchElement) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535606)

<a id="sym-1548723"></a>

## FMeshPassProcessor::ShouldSkipMeshDrawCommand

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2357 · prototype

```
bool FMeshPassProcessor::ShouldSkipMeshDrawCommand(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535607)

<a id="sym-1548724"></a>

## FMeshPassProcessor::PipelineVariableRateShadingEnabled

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2362 · prototype

```
bool FMeshPassProcessor::PipelineVariableRateShadingEnabled() const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535608)

<a id="sym-1548725"></a>

## FMeshPassProcessor::HardwareVariableRateShadingSupportedByScene

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2363 · prototype

```
bool FMeshPassProcessor::HardwareVariableRateShadingSupportedByScene() const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535609)

<a id="sym-1548726"></a>

## PSOCollectorStats::GetShadersOnlyInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2373 · prototype

```
FGraphicsMinimalPipelineStateInitializer PSOCollectorStats::GetShadersOnlyInitializer(const FGraphicsMinimalPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535623)

Комментарий исходника

```
Create a shaders-only initializer where all state except for shaders is removed from the given initializer.
```

<a id="sym-1548727"></a>

## PSOCollectorStats::PatchMinimalPipelineStateToCheck

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2378 · prototype

```
FGraphicsMinimalPipelineStateInitializer PSOCollectorStats::PatchMinimalPipelineStateToCheck(const FGraphicsMinimalPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535624)

Комментарий исходника

```
Apply a custom mask to the given initializer removing some state.
```

<a id="sym-1548728"></a>

## PSOCollectorStats::GetPSOPrecacheHash

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2383 · prototype

```
uint64 PSOCollectorStats::GetPSOPrecacheHash(const FGraphicsMinimalPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535625)

Комментарий исходника

```
Compute the hash of a minimal graphics PSO initializer to be used by PSO precaching validation.
```

<a id="sym-1548729"></a>

## PSOCollectorStats::CheckShaderOnlyStateInCache

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2388 · prototype

```
void PSOCollectorStats::CheckShaderOnlyStateInCache(const FGraphicsMinimalPipelineStateInitializer & Initializer,const FMaterial & Material,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 PSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535626)

Комментарий исходника

```
Check if ShaderOnly PSO is precached and if not log information
```

<a id="sym-1548730"></a>

## PSOCollectorStats::CheckMinimalPipelineStateInCache

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2393 · prototype

```
void PSOCollectorStats::CheckMinimalPipelineStateInCache(const FGraphicsMinimalPipelineStateInitializer & Initializer,const FMaterial & Material,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 PSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535627)

Комментарий исходника

```
Check if minimal graphics PSO is precached and if not log information
```

<a id="sym-1548731"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2407 · prototype

```
ENUM_CLASS_FLAGS(EMeshPassFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548732"></a>

## FPassProcessorManager::CreateMeshPassProcessor

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2413 · function

```
FMeshPassProcessor * FPassProcessorManager::CreateMeshPassProcessor(EShadingPath ShadingPath,EMeshPass::Type PassType,ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2413–2426

```
2415 Вызывает check(ShadingPath < EShadingPath::Num&& PassType < EMeshPass::Num)
2416 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
2417 Вызывает checkf(JumpTable[ShadingPathIdx][PassType] || DeprecatedJumpTable[ShadingPathIdx][PassType], TEXT("Pass type %u create function was never registered for shading path %u.  Use a FRegisterPassProcessorCreateFunction to register a create function for this enum value."), (uint32)PassType, ShadingPathIdx)
2418 Если (JumpTable[ShadingPathIdx][PassType])
2420   Возвращает JumpTable[ShadingPathIdx][PassType](FeatureLevel, Scene, InViewIfDynamicMeshCommand, InDrawListContext)
2422 Иначе
2424   Возвращает DeprecatedJumpTable[ShadingPathIdx][PassType](Scene, InViewIfDynamicMeshCommand, InDrawListContext)
```

<a id="sym-1548733"></a>

## FPassProcessorManager::GetPassFlags

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2428 · function

```
EMeshPassFlags FPassProcessorManager::GetPassFlags(EShadingPath ShadingPath,EMeshPass::Type PassType)
```

AST · строки 2428–2433

```
2430 Вызывает check(ShadingPath < EShadingPath::Num && PassType < EMeshPass::Num)
2431 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
2432 Возвращает Flags[ShadingPathIdx][PassType]
```

<a id="sym-1548734"></a>

## FPassProcessorManager::GetPSOCollectorIndex

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2435 · function

```
int32 FPassProcessorManager::GetPSOCollectorIndex(EShadingPath ShadingPath,EMeshPass::Type PassType)
```

AST · строки 2435–2445

```
2437 Если (PassType == EMeshPass::Num)
2439   Возвращает INDEX_NONE
2442 Вызывает check(ShadingPath < EShadingPath::Num)
2443 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
2444 Возвращает PSOCollectorIndex[ShadingPathIdx][PassType]
```

<a id="sym-1548735"></a>

## FPassProcessorManager::SetPassFlags

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2448 · prototype

```
void FPassProcessorManager::SetPassFlags(EShadingPath ShadingPath,EMeshPass::Type PassType,EMeshPassFlags NewFlags)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535619)

Комментарий исходника

```
Only call on the game thread. Heavy weight. Flush rendering commands and recreate all component render states.
```

<a id="sym-1548736"></a>

## FRegisterPassProcessorCreateFunction::FRegisterPassProcessorCreateFunction

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2461 · function

```
FRegisterPassProcessorCreateFunction::FRegisterPassProcessorCreateFunction(PassProcessorCreateFunction CreateFunction,EShadingPath InShadingPath,EMeshPass::Type InPassType,EMeshPassFlags PassFlags,int32 PSOCollectorIndex=INDEX_NONE)
```

AST · строки 2461–2469

```
2462 Инициализирует — : ShadingPath(InShadingPath) , PassType(InPassType)
2465 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
2466 Записывает в FPassProcessorManager::JumpTable[ShadingPathIdx][PassType] значение CreateFunction
2467 Записывает в FPassProcessorManager::Flags[ShadingPathIdx][PassType] значение PassFlags
2468 Записывает в FPassProcessorManager::PSOCollectorIndex[ShadingPathIdx][PassType] значение PSOCollectorIndex
```

<a id="sym-1548737"></a>

## FRegisterPassProcessorCreateFunction::~FRegisterPassProcessorCreateFunction

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2471 · function

```
FRegisterPassProcessorCreateFunction::~FRegisterPassProcessorCreateFunction()
```

AST · строки 2471–2477

```
2473 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
2474 Записывает в FPassProcessorManager::JumpTable[ShadingPathIdx][PassType] значение nullptr
2475 Записывает в FPassProcessorManager::Flags[ShadingPathIdx][PassType] значение EMeshPassFlags::None
2476 Записывает в FPassProcessorManager::PSOCollectorIndex[ShadingPathIdx][PassType] значение INDEX_NONE
```

<a id="sym-1548738"></a>

## SubmitMeshDrawCommands

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2494 · prototype

```
void SubmitMeshDrawCommands(const FMeshCommandOneFrameArray & VisibleMeshDrawCommands,const FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,const FMeshDrawCommandSceneArgs & SceneArgs,uint32 PrimitiveIdBufferStride,bool bDynamicInstancing,uint32 InstanceFactor,FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535593)

<a id="sym-1548739"></a>

## SubmitMeshDrawCommandsRange

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2503 · prototype

```
void SubmitMeshDrawCommandsRange(const FMeshCommandOneFrameArray & VisibleMeshDrawCommands,const FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,const FMeshDrawCommandSceneArgs & SceneArgs,uint32 PrimitiveIdBufferStride,bool bDynamicInstancing,int32 StartIndex,int32 NumMeshDrawCommands,uint32 InstanceFactor,FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535594)

<a id="sym-1548740"></a>

## ApplyViewOverridesToMeshDrawCommands

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2514 · prototype

```
void ApplyViewOverridesToMeshDrawCommands(const FSceneView & View,FMeshCommandOneFrameArray & VisibleMeshDrawCommands,FDynamicMeshDrawCommandStorage & DynamicMeshDrawCommandStorage,FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,bool & NeedsShaderInitialisation)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535595)

<a id="sym-1548741"></a>

## DrawDynamicMeshPassPrivate

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2521 · prototype

```
void DrawDynamicMeshPassPrivate(const FSceneView & View,FRHICommandList & RHICmdList,FMeshCommandOneFrameArray & VisibleMeshDrawCommands,FDynamicMeshDrawCommandStorage & DynamicMeshDrawCommandStorage,FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,bool & InNeedsShaderInitialisation,uint32 InstanceFactor)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535598)

<a id="sym-1548742"></a>

## CalculateMeshStaticSortKey

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2530 · prototype

```
FMeshDrawCommandSortKey CalculateMeshStaticSortKey(const FMeshMaterialShader * VertexShader,const FMeshMaterialShader * PixelShader)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535599)

<a id="sym-1548743"></a>

## AddRenderTargetInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2532 · prototype

```
void AddRenderTargetInfo(EPixelFormat PixelFormat,ETextureCreateFlags CreateFlags,FGraphicsPipelineRenderTargetsInfo & RenderTargetsInfo)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535620)

<a id="sym-1548744"></a>

## SetupDepthStencilInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2533 · prototype

```
void SetupDepthStencilInfo(EPixelFormat DepthStencilFormat,ETextureCreateFlags DepthStencilCreateFlags,ERenderTargetLoadAction DepthTargetLoadAction,ERenderTargetLoadAction StencilTargetLoadAction,FExclusiveDepthStencil DepthStencilAccess,FGraphicsPipelineRenderTargetsInfo & RenderTargetsInfo)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535621)

<a id="sym-1548745"></a>

## SetupGBufferRenderTargetInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2534 · prototype

```
void SetupGBufferRenderTargetInfo(const FSceneTexturesConfig & SceneTexturesConfig,FGraphicsPipelineRenderTargetsInfo & RenderTargetsInfo,bool bSetupDepthStencil,EGBufferLayout Layout=GBL_Default)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535622)

<a id="sym-1548746"></a>

## ApplyTargetsInfo

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2535 · prototype

```
void ApplyTargetsInfo(FGraphicsPipelineStateInitializer & GraphicsPSOInit,const FGraphicsPipelineRenderTargetsInfo & RenderTargetsInfo)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535586)

<a id="sym-1548747"></a>

## GetSubpassHint

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2536 · prototype

```
ESubpassHint GetSubpassHint(const FStaticShaderPlatform Platform,bool bIsUsingGBuffers,bool bMultiViewRendering,uint32 NumSamples)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535587)

<a id="sym-1548748"></a>

## CalculateMeshStaticSortKey

Source/Runtime/Renderer/Public/MeshPassProcessor.h, строка 2538 · function

```
FMeshDrawCommandSortKey CalculateMeshStaticSortKey(const TShaderRef<FMeshMaterialShader> & VertexShader,const TShaderRef<FMeshMaterialShader> & PixelShader)
```

AST · строки 2538–2541

```
2540 Возвращает CalculateMeshStaticSortKey(VertexShader.GetShader(), PixelShader.GetShader())
```

<a id="sym-1548749"></a>

## GetShadingRateFromMaterial

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 19 · function

```
EVRSShadingRate GetShadingRateFromMaterial(EMaterialShadingRate MaterialShadingRate)
```

AST · строки 19–47

```
21 Выбор ветви — switch (MaterialShadingRate)
23   Ветка MSR_1x1
24     Возвращает EVRSShadingRate::VRSSR_1x1
25   Ветка MSR_1x2
26     Возвращает EVRSShadingRate::VRSSR_1x2
27   Ветка MSR_2x1
28     Возвращает EVRSShadingRate::VRSSR_2x1
29   Ветка MSR_2x2
30     Возвращает EVRSShadingRate::VRSSR_2x2
33 Если (GRHISupportsLargerVariableRateShadingSizes)
35   Выбор ветви — switch (MaterialShadingRate)
37     Ветка MSR_4x2
38       Возвращает EVRSShadingRate::VRSSR_4x2
39     Ветка MSR_2x4
40       Возвращает EVRSShadingRate::VRSSR_2x4
41     Ветка MSR_4x4
42       Возвращает EVRSShadingRate::VRSSR_4x4
46 Возвращает EVRSShadingRate::VRSSR_1x1
```

<a id="sym-1548750"></a>

## ShouldMaterialAllowHardwareVariableRateShading

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 49 · function

```
bool ShouldMaterialAllowHardwareVariableRateShading(const FMaterial & RESTRICT MaterialResource,bool bUsesPixelDepthOffset)
```

AST · строки 49–54

```
51 Возвращает MaterialResource.IsVariableRateShadingAllowed() && !MaterialResource.IsMasked() // When using pixel discard, coarse shading causes the whole block to get discarded resulting in noticeable artifacts && !bUsesPixelDepthOffset
```

<a id="sym-1548751"></a>

## FMeshPassProcessor::BuildMeshDrawCommands

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 57 · function

```
void FMeshPassProcessor::BuildMeshDrawCommands(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,const FMeshPassProcessorRenderState & RESTRICT DrawRenderState,const PassShadersType & PassShaders,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,FMeshDrawCommandSortKey SortKey,EMeshPassFeatures MeshPassFeatures,const ShaderElementDataType & ShaderElementData)
```

AST с фрагментами · строки 57–214

```
71 Объявляет — const FVertexFactory* RESTRICT VertexFactory = MeshBatch.VertexFactory;
72 Объявляет — const FPrimitiveSceneInfo* RESTRICT PrimitiveSceneInfo = PrimitiveSceneProxy ? PrimitiveSceneProxy->GetPrimitiveSceneInfo() : nullptr;
74 Объявляет — FMeshDrawCommand SharedMeshDrawCommand;
75 Объявляет — EFVisibleMeshDrawCommandFlags SharedFlags = EFVisibleMeshDrawCommandFlags::Default;
77 Если (MaterialResource.MaterialUsesWorldPositionOffset_RenderThread())
79   Обновляет SharedFlags операцией |= с EFVisibleMeshDrawCommandFlags::MaterialUsesWorldPositionOffset
81   Если (MaterialResource.ShouldAlwaysEvaluateWorldPositionOffset())
83     Обновляет SharedFlags операцией |= с EFVisibleMeshDrawCommandFlags::MaterialAlwaysEvaluatesWorldPositionOffset
87 Вызывает SharedMeshDrawCommand.SetStencilRef(DrawRenderState.GetStencilRef())
88 Записывает в SharedMeshDrawCommand.PrimitiveType значение (EPrimitiveType)MeshBatch.Type
90 Объявляет — FGraphicsMinimalPipelineStateInitializer PipelineState;
91 Записывает в PipelineState.PrimitiveType значение (EPrimitiveType)MeshBatch.Type
93 Объявляет — EVertexInputStreamType InputStreamType = EVertexInputStreamType::Default;
94 Если ((MeshPassFeatures & EMeshPassFeatures::PositionOnly) != EMeshPassFeatures::Default)
94   Записывает в InputStreamType значение EVertexInputStreamType::PositionOnly
95 Если ((MeshPassFeatures & EMeshPassFeatures::PositionAndNormalOnly) != EMeshPassFeatures::Default)
95   Записывает в InputStreamType значение EVertexInputStreamType::PositionAndNormalOnly
97 Вызывает check(VertexFactory && VertexFactory->IsInitialized())
98 Объявляет — FRHIVertexDeclaration* VertexDeclaration = VertexFactory->GetDeclaration(InputStreamType);
100 Вызывает check(!VertexFactory->NeedsDeclaration() || VertexDeclaration)
102 Объявляет — const FMeshProcessorShaders MeshProcessorShaders = PassShaders.GetUntypedShaders();
103 Вызывает PipelineState.SetupBoundShaderState(VertexDeclaration, MeshProcessorShaders)
105 Вызывает SharedMeshDrawCommand.InitializeShaderBindings(MeshProcessorShaders)
107 Записывает в PipelineState.RasterizerState значение GetStaticRasterizerState<true>(MeshFillMode, MeshCullMode)
109 Вызывает check(DrawRenderState.GetDepthStencilState())
110 Вызывает check(DrawRenderState.GetBlendState())
112 Записывает в PipelineState.BlendState значение DrawRenderState.GetBlendState()
113 Записывает в PipelineState.DepthStencilState значение DrawRenderState.GetDepthStencilState()
114 Записывает в PipelineState.DrawShadingRate значение PipelineVariableRateShadingEnabled() ? GetShadingRateFromMaterial(MaterialResource.GetShadingRate()) : VRSSR_1x1
115 Записывает в PipelineState.bAllowVariableRateShading значение ShouldMaterialAllowHardwareVariableRateShading(MaterialResource, MaterialResource.MaterialUsesPixelDepthOffset_RenderThread()) && HardwareVariableRateShadingSupportedByScene()
118 Если (PipelineStateCache::IsPSOPrecachingEnabled())
120   Вызывает PipelineState.ComputeStatePrecachePSOHash()
123 Вызывает check(VertexFactory && VertexFactory->IsInitialized())
124 Вызывает VertexFactory->GetStreams(FeatureLevel, InputStreamType, SharedMeshDrawCommand.VertexStreams)
126 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
127   Если (PSOCollectorStats::IsFullPrecachingValidationEnabled())
129     Вызывает PSOCollectorStats::CheckShaderOnlyStateInCache(PipelineState, MaterialResource, VertexFactory->GetType(), PrimitiveSceneProxy, PSOCollectorIndex)
130     Вызывает PSOCollectorStats::CheckMinimalPipelineStateInCache(PipelineState, MaterialResource, VertexFactory->GetType(), PrimitiveSceneProxy, PSOCollectorIndex)
134 Записывает в SharedMeshDrawCommand.PrimitiveIdStreamIndex значение static_cast<int8>(VertexFactory->GetPrimitiveIdStreamIndex(FeatureLevel, InputStreamType))
136 Если (SharedMeshDrawCommand.PrimitiveIdStreamIndex != INDEX_NONE)
138   Обновляет SharedFlags операцией |= с EFVisibleMeshDrawCommandFlags::HasPrimitiveIdStreamIndex
141 Объявляет — int32 DataOffset = 0;
142 Если (PassShaders.VertexShader.IsValid())
144   Объявляет — FMeshDrawSingleShaderBindings ShaderBindings = SharedMeshDrawCommand.ShaderBindings.GetSingleShaderBindings(SF_Vertex, DataOffset);
145   Вызывает PassShaders.VertexShader->GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, ShaderElementData, ShaderBindings)
148 Если (PassShaders.PixelShader.IsValid())
150   Объявляет — FMeshDrawSingleShaderBindings ShaderBindings = SharedMeshDrawCommand.ShaderBindings.GetSingleShaderBindings(SF_Pixel, DataOffset);
151   Вызывает PassShaders.PixelShader->GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, ShaderElementData, ShaderBindings)
154 Если (PassShaders.GeometryShader.IsValid())
156   Объявляет — FMeshDrawSingleShaderBindings ShaderBindings = SharedMeshDrawCommand.ShaderBindings.GetSingleShaderBindings(SF_Geometry, DataOffset);
157   Вызывает PassShaders.GeometryShader->GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, ShaderElementData, ShaderBindings)
160 Вызывает SharedMeshDrawCommand.SetDebugData(PrimitiveSceneProxy, &MaterialResource, &MaterialRenderProxy, MeshProcessorShaders, VertexFactory, MeshBatch, PSOCollectorIndex)
161 Вызывает SharedMeshDrawCommand.SetStatsData(PrimitiveSceneProxy)
163 Объявляет — const int32 NumElements = ShouldSkipMeshDrawCommand(MeshBatch, PrimitiveSceneProxy) ? 0 : MeshBatch.Elements.Num();
165 Цикл — for (int32 BatchElementIndex = 0; BatchElementIndex < NumElements; BatchElementIndex++)
167   Если ((1ull << BatchElementIndex) & BatchElementMask)
169     Объявляет — const FMeshBatchElement& BatchElement = MeshBatch.Elements[BatchElementIndex];
170     Объявляет — FMeshDrawCommand& MeshDrawCommand = DrawListContext->AddCommand(SharedMeshDrawCommand, NumElements);
172     Объявляет — EFVisibleMeshDrawCommandFlags Flags = SharedFlags;
173     Если (BatchElement.bForceInstanceCulling)
175       Обновляет Flags операцией |= с EFVisibleMeshDrawCommandFlags::ForceInstanceCulling
177     Если (BatchElement.bPreserveInstanceOrder)
180       Если (ensureMsgf(FeatureLevel > ERHIFeatureLevel::ES3_1, TEXT("FMeshBatchElement::bPreserveInstanceOrder is currently only supported on non-mobile platforms.")))
182         Обновляет Flags операцией |= с EFVisibleMeshDrawCommandFlags::PreserveInstanceOrder
185     Если (BatchElement.bFetchInstanceCountFromScene)
187       Обновляет Flags операцией |= с EFVisibleMeshDrawCommandFlags::FetchInstanceCountFromScene
190     Записывает в DataOffset значение 0
191     Если (PassShaders.VertexShader.IsValid())
193       Объявляет — FMeshDrawSingleShaderBindings VertexShaderBindings = MeshDrawCommand.ShaderBindings.GetSingleShaderBindings(SF_Vertex, DataOffset);
194       Вызывает FMeshMaterialShader::GetElementShaderBindings(PassShaders.VertexShader, Scene, ViewIfDynamicMeshCommand, VertexFactory, InputStreamType, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, VertexShaderBindings, MeshDrawCommand.VertexStreams)
197     Если (PassShaders.PixelShader.IsValid())
199       Объявляет — FMeshDrawSingleShaderBindings PixelShaderBindings = MeshDrawCommand.ShaderBindings.GetSingleShaderBindings(SF_Pixel, DataOffset);
200       Вызывает FMeshMaterialShader::GetElementShaderBindings(PassShaders.PixelShader, Scene, ViewIfDynamicMeshCommand, VertexFactory, EVertexInputStreamType::Default, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, PixelShaderBindings, MeshDrawCommand.VertexStreams)
203     Если (PassShaders.GeometryShader.IsValid())
205       Объявляет — FMeshDrawSingleShaderBindings GeometryShaderBindings = MeshDrawCommand.ShaderBindings.GetSingleShaderBindings(SF_Geometry, DataOffset);
206       Вызывает FMeshMaterialShader::GetElementShaderBindings(PassShaders.GeometryShader, Scene, ViewIfDynamicMeshCommand, VertexFactory, EVertexInputStreamType::Default, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, GeometryShaderBindings, MeshDrawCommand.VertexStreams)
209     Объявляет — FMeshDrawCommandPrimitiveIdInfo IdInfo = GetDrawCommandPrimitiveId(PrimitiveSceneInfo, BatchElement);
211     Вызывает DrawListContext->FinalizeCommand(MeshBatch, BatchElementIndex, IdInfo, MeshFillMode, MeshCullMode, SortKey, Flags, PipelineState, &MeshProcessorShaders, MeshDrawCommand)
```

<a id="sym-1548752"></a>

## FMeshPassProcessor::AddGraphicsPipelineStateInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 217 · function

```
void FMeshPassProcessor::AddGraphicsPipelineStateInitializer(const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FMaterial & RESTRICT MaterialResource,const FMeshPassProcessorRenderState & RESTRICT DrawRenderState,const FGraphicsPipelineRenderTargetsInfo & RESTRICT RenderTargetsInfo,const PassShadersType & PassShaders,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,EMeshPassFeatures MeshPassFeatures,bool bRequired,TArray<FPSOPrecacheData> & PSOInitializers)
```

Передаёт управление AddGraphicsPipelineStateInitializer с аргументами  VertexFactoryData, MaterialResource, DrawRenderState, RenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, PrimitiveType, MeshPassFeatures, ESubpassHint::None, 0, bRequired, PSOCollectorIndex, PSOInitializers. Сам вызов записан как отдельная инструкция.

AST · строки 217–245

```
230 Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, MaterialResource, DrawRenderState, RenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, PrimitiveType, MeshPassFeatures, ESubpassHint::None, 0, bRequired, PSOCollectorIndex, PSOInitializers)
```

<a id="sym-1548753"></a>

## FMeshPassProcessor::AddGraphicsPipelineStateInitializer

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 248 · function

```
void FMeshPassProcessor::AddGraphicsPipelineStateInitializer(const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FMaterial & RESTRICT MaterialResource,const FMeshPassProcessorRenderState & RESTRICT DrawRenderState,const FGraphicsPipelineRenderTargetsInfo & RESTRICT RenderTargetsInfo,const PassShadersType & PassShaders,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,EMeshPassFeatures MeshPassFeatures,ESubpassHint SubpassHint,uint8 SubpassIndex,bool bRequired,int32 InPSOCollectorIndex,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 248–348

```
264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshPassProcessor::AddGraphicsPipelineStateInitializer)
266 Объявляет — FPSOPrecacheData PSOPrecacheData;
268 Если (IsPSOShaderPreloadingEnabled())
270   Вызывает PSOPrecacheData.ShaderPreloadData.Shaders.Append(PassShaders.GetUntypedShaders().GetValidShaders())
272 Иначе
274   Объявляет — FGraphicsMinimalPipelineStateInitializer MinimalPipelineStateInitializer;
275   Записывает в MinimalPipelineStateInitializer.PrimitiveType значение PrimitiveType
277   Объявляет — EVertexInputStreamType InputStreamType = EVertexInputStreamType::Default;
278   Если ((MeshPassFeatures & EMeshPassFeatures::PositionOnly) != EMeshPassFeatures::Default)
278     Записывает в InputStreamType значение EVertexInputStreamType::PositionOnly
279   Если ((MeshPassFeatures & EMeshPassFeatures::PositionAndNormalOnly) != EMeshPassFeatures::Default)
279     Записывает в InputStreamType значение EVertexInputStreamType::PositionAndNormalOnly
281   Объявляет — FRHIVertexDeclaration* VertexDeclaration = nullptr;
282   Если (InputStreamType == EVertexInputStreamType::Default && VertexFactoryData.CustomDefaultVertexDeclaration)
284     Записывает в VertexDeclaration значение VertexFactoryData.CustomDefaultVertexDeclaration
286   Иначе
288     Объявляет — FVertexDeclarationElementList Elements;
289     Вызывает VertexFactoryData.VertexFactoryType->GetShaderPSOPrecacheVertexFetchElements(InputStreamType, Elements)
290     Записывает в VertexDeclaration значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
292   Вызывает check(VertexDeclaration)
294   Вызывает MinimalPipelineStateInitializer.SetupBoundShaderState(VertexDeclaration, PassShaders.GetUntypedShaders())
295   Записывает в MinimalPipelineStateInitializer.RasterizerState значение GetStaticRasterizerState<true>(MeshFillMode, MeshCullMode)
297   Вызывает check(DrawRenderState.GetDepthStencilState())
298   Вызывает check(DrawRenderState.GetBlendState())
300   Записывает в MinimalPipelineStateInitializer.BlendState значение DrawRenderState.GetBlendState()
301   Записывает в MinimalPipelineStateInitializer.DepthStencilState значение DrawRenderState.GetDepthStencilState()
302   Записывает в MinimalPipelineStateInitializer.DrawShadingRate значение GetShadingRateFromMaterial(MaterialResource.GetShadingRate())
303   Записывает в MinimalPipelineStateInitializer.bAllowVariableRateShading значение ShouldMaterialAllowHardwareVariableRateShading(MaterialResource, MaterialResource.MaterialUsesPixelDepthOffset_GameThread()) && HardwareVariableRateShadingSupportedByPlatform(GMaxRHIShaderPlatform)
312   Объявляет — FGraphicsPipelineStateInitializer PipelineStateInitializer = MinimalPipelineStateInitializer.AsGraphicsPipelineStateInitializer(/*false*/);
314   Если (!MinimalPipelineStateInitializer.BoundShaderState.IsShaderAllLoaded())
316     Завершает вызов без значения
318   Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
319     Если (PSOCollectorStats::IsFullPrecachingValidationEnabled())
321       Записывает в MinimalPipelineStateInitializer.StatePrecachePSOHash значение PipelineStateInitializer.StatePrecachePSOHash
322       Объявляет — FGraphicsMinimalPipelineStateInitializer ShadersOnlyInitializer = PSOCollectorStats::GetShadersOnlyInitializer(MinimalPipelineStateInitializer);
323       Вызывает PSOCollectorStats::GetShadersOnlyPSOPrecacheStatsCollector().AddStateToCache(EPSOPrecacheType::MeshPass, ShadersOnlyInitializer, PSOCollectorStats::GetPSOPrecacheHash, &MaterialResource, InPSOCollectorIndex, VertexFactoryData.VertexFactoryType)
324       Объявляет — FGraphicsMinimalPipelineStateInitializer PatchedMinimalInitializer = PSOCollectorStats::PatchMinimalPipelineStateToCheck(MinimalPipelineStateInitializer);
325       Вызывает PSOCollectorStats::GetMinimalPSOPrecacheStatsCollector().AddStateToCache(EPSOPrecacheType::MeshPass, PatchedMinimalInitializer, PSOCollectorStats::GetPSOPrecacheHash, &MaterialResource, InPSOCollectorIndex, VertexFactoryData.VertexFactoryType)
329   Вызывает ApplyTargetsInfo(PipelineStateInitializer, RenderTargetsInfo)
330   Записывает в PipelineStateInitializer.SubpassHint значение SubpassHint
331   Записывает в PipelineStateInitializer.SubpassIndex значение SubpassIndex
332   Записывает в PSOPrecacheData.GraphicsPSOInitializer значение PipelineStateInitializer
335 Записывает в PSOPrecacheData.bRequired значение bRequired
336 Записывает в PSOPrecacheData.Type значение FPSOPrecacheData::EType::Graphics
337 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
338   Записывает в PSOPrecacheData.ResourceName значение MaterialResource.GetAssetName()
339   Записывает в PSOPrecacheData.PSOCollectorIndex значение InPSOCollectorIndex
340   Записывает в PSOPrecacheData.VertexFactoryType значение VertexFactoryData.VertexFactoryType
341   Если (PSOCollectorStats::IsFullPrecachingValidationEnabled())
343     Записывает в PSOPrecacheData.bDefaultMaterial значение MaterialResource.IsDefaultMaterial()
344     Вызывает ConditionalBreakOnPSOPrecacheShader(PSOPrecacheData.GraphicsPSOInitializer)
347 Вызывает PSOInitializers.Add(MoveTemp(PSOPrecacheData))
```

<a id="sym-1548754"></a>

## DrawDynamicMeshPass

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 356 · function

```
void DrawDynamicMeshPass(const FSceneView & View,FRHICommandList & RHICmdList,const LambdaType & BuildPassProcessorLambda,bool bForceStereoInstancingOff=false)
```

AST · строки 356–370

```
358 Объявляет — FDynamicMeshDrawCommandStorage DynamicMeshDrawCommandStorage;
359 Объявляет — FMeshCommandOneFrameArray VisibleMeshDrawCommands;
360 Объявляет — FGraphicsMinimalPipelineStateSet GraphicsMinimalPipelineStateSet;
361 Объявляет — bool NeedsShaderInitialisation;
363 Объявляет — FDynamicPassMeshDrawListContext DynamicMeshPassContext(DynamicMeshDrawCommandStorage, VisibleMeshDrawCommands, GraphicsMinimalPipelineStateSet, NeedsShaderInitialisation);
365 Вызывает BuildPassProcessorLambda(&DynamicMeshPassContext)
368 Объявляет — const uint32 InstanceFactor = (!bForceStereoInstancingOff && View.IsInstancedStereo() && IStereoRendering::IsAPrimaryView(View)) ? 2 : 1;
369 Вызывает DrawDynamicMeshPassPrivate(View, RHICmdList, VisibleMeshDrawCommands, DynamicMeshDrawCommandStorage, GraphicsMinimalPipelineStateSet, NeedsShaderInitialisation, InstanceFactor)
```

<a id="sym-1548755"></a>

## AddDrawDynamicMeshPass

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 373 · function

```
void AddDrawDynamicMeshPass(FRDGBuilder & GraphBuilder,FRDGEventName && EventName,const ParameterStructType * PassParameters,const FSceneView & View,FIntRect ViewportRect,const LambdaType & BuildPassProcessorLambda,bool bForceStereoInstancingOff=false,bool bForceParallelSetupOff=false)
```

AST · строки 373–384

```
383 Вызывает AddDrawDynamicMeshPass(GraphBuilder, MoveTemp(EventName), PassParameters, View, ViewportRect, ViewportRect, BuildPassProcessorLambda, bForceStereoInstancingOff, bForceParallelSetupOff)
```

<a id="sym-1548756"></a>

## AddDrawDynamicMeshPass

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 387 · function

```
void AddDrawDynamicMeshPass(FRDGBuilder & GraphBuilder,FRDGEventName && EventName,const ParameterStructType * PassParameters,const FSceneView & View,FIntRect ViewportRect,FIntRect ScissorRect,const LambdaType & BuildPassProcessorLambda,bool bForceStereoInstancingOff=false,bool bForceParallelSetupOff=false)
```

AST · строки 387–433

```
399 Объявляет — const uint32 InstanceFactor = (!bForceStereoInstancingOff && View.IsInstancedStereo() && IStereoRendering::IsAPrimaryView(View)) ? 2 : 1;
401 Операция — struct FContext { FDynamicMeshDrawCommandStorage DynamicMeshDrawCommandStorage; FMeshCommandOneFrameArray VisibleMeshDrawCommands; FGraphicsMinimalPipelineStateSet GraphicsMinimalPipelineStateSet; bool NeedsShaderInitialisation; }
409 Объявляет — FContext& Context = *GraphBuilder.AllocObject<FContext>();
411 Вызывает GraphBuilder.AddSetupTask([&Context, BuildPassProcessorLambda] { TRACE_CPUPROFILER_EVENT_SCOPE(SetupDynamicMeshPass); FDynamicPassMeshDrawListContext DynamicMeshPassContext(Context.DynamicMeshDrawCommandStorage, Context.VisibleMeshDrawCommands, Context.GraphicsMinimalPipelineStateSet, Context.NeedsShaderInitialisation); BuildPassProcessorLambda(&DynamicMeshPassContext); }, !bForceParallelSetupOff)
419 Вызывает GraphBuilder.AddPass( MoveTemp(EventName), PassParameters, ERDGPassFlags::Raster, [&Context, &View, ViewportRect, ScissorRect, InstanceFactor](FRDGAsyncTask, FRHICommandList& RHICmdList) { TRACE_CPUPROFILER_EVENT_SCOPE(SetupDynamicMeshPass); RHICmdList.SetViewport(ViewportRect.Min.X, ViewportRect.Min.Y, 0.0f, ViewportRect.Max.X, ViewportRect.Max.Y, 1.0f); if (ScissorRect.Area() > 0) { RHICmdList.SetScissorRect(true, ScissorRect.Min.X, ScissorRect.Min.Y, ScissorRect.Max.X, ScissorRect.Max.Y); } DrawDynamicMeshPassPrivate(View, RHICmdList, Context.VisibleMeshDrawCommands, Context.DynamicMeshDrawCommandStorage, Context.GraphicsMinimalPipelineStateSet, Context.NeedsShaderInitialisation, InstanceFactor); })
```

<a id="sym-1548757"></a>

## AddDrawDynamicMeshPass::__anona04170c10102

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 412 · function

```
AddDrawDynamicMeshPass::__anona04170c10102
```

Лямбда AST · строки 412–417

```
411 Захват лямбды — [&Context, BuildPassProcessorLambda]
413 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupDynamicMeshPass)
414 Объявляет — FDynamicPassMeshDrawListContext DynamicMeshPassContext(Context.DynamicMeshDrawCommandStorage, Context.VisibleMeshDrawCommands, Context.GraphicsMinimalPipelineStateSet, Context.NeedsShaderInitialisation);
415 Вызывает BuildPassProcessorLambda(&DynamicMeshPassContext)
```

<a id="sym-1548758"></a>

## AddDrawDynamicMeshPass::__anona04170c10202

Source/Runtime/Renderer/Public/MeshPassProcessor.inl, строка 424 · function

```
AddDrawDynamicMeshPass::__anona04170c10202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 424–432

```
423 Захват лямбды — [&Context, &View, ViewportRect, ScissorRect, InstanceFactor]
425 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupDynamicMeshPass)
426 Вызывает RHICmdList.SetViewport(ViewportRect.Min.X, ViewportRect.Min.Y, 0.0f, ViewportRect.Max.X, ViewportRect.Max.Y, 1.0f)
427 Если (ScissorRect.Area() > 0)
429   Вызывает RHICmdList.SetScissorRect(true, ScissorRect.Min.X, ScissorRect.Min.Y, ScissorRect.Max.X, ScissorRect.Max.Y)
431 Вызывает DrawDynamicMeshPassPrivate(View, RHICmdList, Context.VisibleMeshDrawCommands, Context.DynamicMeshDrawCommandStorage, Context.GraphicsMinimalPipelineStateSet, Context.NeedsShaderInitialisation, InstanceFactor)
```

<a id="sym-1548759"></a>

## UE::MeshPassUtils::Private::PrepareDispatch

Source/Runtime/Renderer/Public/MeshPassUtils.h, строка 14 · function

```
void UE::MeshPassUtils::Private::PrepareDispatch(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const FMeshDrawShaderBindings & ShaderBindings,const typename TShaderClass::FParameters & PassParameters)
```

AST · строки 14–28

```
20 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
22 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
23 Вызывает ShaderBindings.SetParameters(BatchedParameters)
24 Вызывает SetShaderParameters(BatchedParameters, ComputeShader, PassParameters)
26 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
27 Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, BatchedParameters)
```

<a id="sym-1548760"></a>

## UE::MeshPassUtils::Private::AfterDispatch

Source/Runtime/Renderer/Public/MeshPassUtils.h, строка 31 · function

```
void UE::MeshPassUtils::Private::AfterDispatch(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader)
```

AST · строки 31–34

```
33 Вызывает UnsetShaderUAVs(RHICmdList, ComputeShader, ComputeShader.GetComputeShader())
```

<a id="sym-1548761"></a>

## UE::MeshPassUtils::Dispatch

Source/Runtime/Renderer/Public/MeshPassUtils.h, строка 39 · function

```
void UE::MeshPassUtils::Dispatch(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const FMeshDrawShaderBindings & ShaderBindings,const typename TShaderClass::FParameters & PassParameters,FIntVector GroupCount)
```

AST · строки 39–51

```
46 Вызывает FComputeShaderUtils::ValidateGroupCount(GroupCount)
48 Вызывает Private::PrepareDispatch(RHICmdList, ComputeShader, ShaderBindings, PassParameters)
49 Вызывает RHICmdList.DispatchComputeShader(GroupCount.X, GroupCount.Y, GroupCount.Z)
50 Вызывает Private::AfterDispatch(RHICmdList, ComputeShader)
```

<a id="sym-1548762"></a>

## UE::MeshPassUtils::DispatchIndirect

Source/Runtime/Renderer/Public/MeshPassUtils.h, строка 55 · function

```
void UE::MeshPassUtils::DispatchIndirect(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const FMeshDrawShaderBindings & ShaderBindings,const typename TShaderClass::FParameters & PassParameters,FRHIBuffer * IndirectArgsBuffer,uint32 IndirectArgOffset)
```

AST · строки 55–68

```
63 Вызывает FComputeShaderUtils::ValidateIndirectArgsBuffer(IndirectArgsBuffer->GetSize(), IndirectArgOffset)
65 Вызывает Private::PrepareDispatch(RHICmdList, ComputeShader, ShaderBindings, PassParameters)
66 Вызывает RHICmdList.DispatchIndirectComputeShader(IndirectArgsBuffer, IndirectArgOffset)
67 Вызывает Private::AfterDispatch(RHICmdList, ComputeShader)
```

<a id="sym-1548763"></a>

## UE::MeshPassUtils::SetupComputeBindings

Source/Runtime/Renderer/Public/MeshPassUtils.h, строка 71 · function

```
void UE::MeshPassUtils::SetupComputeBindings(const TShaderRef<TShaderClass> & Shader,const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TShaderElementData & ShaderElementData,FMeshDrawShaderBindings & ShaderBindings)
```

AST · строки 71–103

```
82 Объявляет — FMeshProcessorShaders MeshProcessorShaders;
84 Объявляет — EShaderFrequency Frequency = Shader->GetFrequency();
85 Если (Frequency == SF_Compute)
87   Записывает в MeshProcessorShaders.ComputeShader значение Shader
89 Иначе
89   Если (Frequency == SF_WorkGraphComputeNode)
91     Записывает в MeshProcessorShaders.WorkGraphShader значение Shader
94 Вызывает ShaderBindings.Initialize(MeshProcessorShaders)
96 Если (Shader.IsValid())
98   Объявляет — FMeshDrawSingleShaderBindings SingleShaderBindings = ShaderBindings.GetSingleShaderBindings(Frequency);
99   Вызывает Shader->GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, SingleShaderBindings)
102 Вызывает ShaderBindings.Finalize(&MeshProcessorShaders)
```

<a id="sym-1548764"></a>

## UE::MeshPassUtils::SetupComputeBindings

Source/Runtime/Renderer/Public/MeshPassUtils.h, строка 106 · function

```
void UE::MeshPassUtils::SetupComputeBindings(const TShaderRef<TShaderClass> & Shader,const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,FMeshDrawShaderBindings & ShaderBindings)
```

AST · строки 106–120

```
116 Объявляет — FMeshMaterialShaderElementData ShaderElementData;
117 Вызывает ShaderElementData.InitializeMeshMaterialData()
119 Вызывает SetupComputeBindings(Shader, Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
```

<a id="sym-1548765"></a>

## UE::Renderer::Private::IPathTracingDenoiser::~IPathTracingDenoiser

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 33 · prototype

```
UE::Renderer::Private::IPathTracingDenoiser::~IPathTracingDenoiser()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548766"></a>

## UE::Renderer::Private::IPathTracingDenoiser::NeedTextureCreateExtraFlags

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 35 · function

```
bool UE::Renderer::Private::IPathTracingDenoiser::NeedTextureCreateExtraFlags() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-1548767"></a>

## UE::Renderer::Private::IPathTracingDenoiser::AddPasses

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 38 · prototype

```
void UE::Renderer::Private::IPathTracingDenoiser::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548768"></a>

## UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::IHistory::~IHistory

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 50 · prototype

```
UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::IHistory::~IHistory()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548769"></a>

## UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::IHistory::GetDebugName

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 55 · prototype

```
const TCHAR * UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::IHistory::GetDebugName() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548770"></a>

## UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::~IPathTracingSpatialTemporalDenoiser

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 93 · prototype

```
UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::~IPathTracingSpatialTemporalDenoiser()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548771"></a>

## UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::GetDebugName

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 96 · prototype

```
const TCHAR * UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::GetDebugName() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548772"></a>

## UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::NeedTextureCreateExtraFlags

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 98 · function

```
bool UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::NeedTextureCreateExtraFlags() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-1548773"></a>

## UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::NeedVarianceTexture

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 100 · function

```
bool UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::NeedVarianceTexture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-1548774"></a>

## UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::AddPasses

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 103 · prototype

```
FOutputs UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548775"></a>

## UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::AddMotionVectorPass

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 106 · prototype

```
void UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser::AddMotionVectorPass(FRDGBuilder & GraphBuilder,const FSceneView & View,const FMotionVectorInputs & Inputs) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548776"></a>

## RegisterSpatialDenoiser

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 112 · prototype

```
void RegisterSpatialDenoiser(TUniquePtr<UE::Renderer::Private::IPathTracingDenoiser> PathTracingDenoiser,FString Name)
```

Комментарий исходника

```
Register a spatial denoiser
```

<a id="sym-1548777"></a>

## RegisterSpatialTemporalDenoiser

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 115 · prototype

```
void RegisterSpatialTemporalDenoiser(TUniquePtr<UE::Renderer::Private::IPathTracingSpatialTemporalDenoiser> PathTracingDenoiser,FString Name)
```

Комментарий исходника

```
Register a spatial temporal denoiser
```

<a id="sym-1548778"></a>

## UnregisterDenoiser

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 118 · prototype

```
void UnregisterDenoiser(FString Name)
```

Комментарий исходника

```
Unregister all denoisers with the name Name
```

<a id="sym-1548779"></a>

## HasTemporalDenoiser

Source/Runtime/Renderer/Public/PathTracingDenoiser.h, строка 121 · prototype

```
bool HasTemporalDenoiser()
```

Комментарий исходника

```
Return true if there is any temporal denoiser plugin registered
```

<a id="sym-1548780"></a>

## UE::Renderer::PostProcess::SetDrawRectangleParameters

Source/Runtime/Renderer/Public/PostProcess/DrawRectangle.h, строка 19 · prototype

```
void UE::Renderer::PostProcess::SetDrawRectangleParameters(FRHIBatchedShaderParameters & BatchedParameters,const FShader * VertexShader,float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint TargetSize,FIntPoint TextureSize)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538820)

<a id="sym-1548781"></a>

## UE::Renderer::PostProcess::SetDrawRectangleParameters

Source/Runtime/Renderer/Public/PostProcess/DrawRectangle.h, строка 33 · prototype

```
void UE::Renderer::PostProcess::SetDrawRectangleParameters(FRHIBatchedShaderParameters & BatchedParameters,const FShader * VertexShader,const FIntPoint & ViewSize)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538821)

<a id="sym-1548782"></a>

## UE::Renderer::PostProcess::SetDrawRectangleParameters

Source/Runtime/Renderer/Public/PostProcess/DrawRectangle.h, строка 34 · prototype

```
void UE::Renderer::PostProcess::SetDrawRectangleParameters(FRHIBatchedShaderParameters & BatchedParameters,const FShader * VertexShader,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538822)

<a id="sym-1548783"></a>

## UE::Renderer::PostProcess::DrawRectangle

Source/Runtime/Renderer/Public/PostProcess/DrawRectangle.h, строка 53 · prototype

```
void UE::Renderer::PostProcess::DrawRectangle(FRHICommandList & RHICmdList,const TShaderRef<FShader> & VertexShader,float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint TargetSize,FIntPoint TextureSize,EDrawRectangleFlags Flags=EDRF_Default,uint32 InstanceCount=1)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538828)

Комментарий исходника

```
Draws a quad with the given vertex positions and UVs in denormalized pixel/texel coordinates.
The platform-dependent mapping from pixels to texels is done automatically.
Note that the positions are affected by the current viewport.
NOTE: DrawRectangle should be used in the vertex shader to calculate the correct position and uv for vertices.
NOTE2: Assumes previously set PSO has PrimitiveType = PT_TriangleList

X, Y							Position in screen pixels of the top left corner of the quad
SizeX, SizeY					Size in screen pixels of the quad
U, V							Position in texels of the top left corner of the quad's UV's
SizeU, SizeV					Size in texels of the quad's UV's
TargetSizeX, TargetSizeY		Size in screen pixels of the target surface
TextureSize                  Size in texels of the source texture
VertexShader					The vertex shader used for rendering
Flags						see EDrawRectangleFlags
InstanceCount				Number of instances of rectangle
```

<a id="sym-1548784"></a>

## UE::Renderer::PostProcess::DrawRectangle

Source/Runtime/Renderer/Public/PostProcess/DrawRectangle.h, строка 70 · prototype

```
void UE::Renderer::PostProcess::DrawRectangle(FRHICommandList & RHICmdList,const TShaderRef<FShader> & VertexShader,const FSceneView & View,EDrawRectangleFlags Flags=EDRF_Default,uint32 InstanceCount=1)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538829)

<a id="sym-1548785"></a>

## UE::Renderer::PostProcess::DrawPostProcessPass

Source/Runtime/Renderer/Public/PostProcess/DrawRectangle.h, строка 79 · prototype

```
void UE::Renderer::PostProcess::DrawPostProcessPass(FRHICommandList & RHICmdList,const TShaderRef<FShader> & VertexShader,float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint TargetSize,FIntPoint TextureSize,int32 StereoViewIndex,bool bHasCustomMesh,EDrawRectangleFlags Flags=EDRF_Default)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538830)

Комментарий исходника

```
NOTE: Assumes previously set PSO has PrimitiveType = PT_TriangleList
```

<a id="sym-1548786"></a>

## AddDefaultHMDDistortionPass

Source/Runtime/Renderer/Public/PostProcess/PostProcessHMD.h, строка 27 · prototype

```
FScreenPassTexture AddDefaultHMDDistortionPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FHMDDistortionInputs & Inputs)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538109)

<a id="sym-1548787"></a>

## AddHMDDistortionPass

Source/Runtime/Renderer/Public/PostProcess/PostProcessHMD.h, строка 29 · prototype

```
FScreenPassTexture AddHMDDistortionPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FHMDDistortionInputs & Inputs)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538111)

<a id="sym-1548788"></a>

## FPostProcessMaterialInputs::FPostProcessMaterialInputs

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 51 · function

```
FPostProcessMaterialInputs::FPostProcessMaterialInputs()
```

Передаёт управление FMemory::Memset с аргументами bUserSceneTexturesSet, 0. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает FMemory::Memset(bUserSceneTexturesSet, 0)
```

<a id="sym-1548789"></a>

## FPostProcessMaterialInputs::SetInput

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 56 · function

```
void FPostProcessMaterialInputs::SetInput(FRDGBuilder & GraphBuilder,EPostProcessMaterialInput Input,FScreenPassTexture Texture)
```

AST · строки 56–59

```
58 Вызывает SetInput(Input, FScreenPassTextureSlice::CreateFromScreenPassTexture(GraphBuilder, Texture))
```

<a id="sym-1548790"></a>

## FPostProcessMaterialInputs::SetInput

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 61 · function

```
void FPostProcessMaterialInputs::SetInput(EPostProcessMaterialInput Input,FScreenPassTextureSlice Texture)
```

AST · строки 61–66

```
63 Вызывает check((uint32)Input < kPostProcessMaterialInputCountMax)
65 Записывает в Textures[(uint32)Input] значение Texture
```

<a id="sym-1548791"></a>

## FPostProcessMaterialInputs::SetUserSceneTextureInput

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 68 · function

```
void FPostProcessMaterialInputs::SetUserSceneTextureInput(EPostProcessMaterialInput Input,FScreenPassTextureSlice Texture)
```

AST · строки 68–74

```
70 Вызывает check((uint32)Input < kPostProcessMaterialInputCountMax)
72 Записывает в UserSceneTextures[(uint32)Input] значение Texture
73 Записывает в bUserSceneTexturesSet[(uint32)Input] значение true
```

<a id="sym-1548792"></a>

## FPostProcessMaterialInputs::GetInput

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 76 · function

```
FScreenPassTextureSlice FPostProcessMaterialInputs::GetInput(EPostProcessMaterialInput Input) const
```

AST · строки 76–79

```
78 Возвращает bUserSceneTexturesSet[(uint32)Input] ? UserSceneTextures[(uint32)Input] : Textures[(uint32)Input]
```

<a id="sym-1548793"></a>

## FPostProcessMaterialInputs::GetSceneColorOutput

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 81 · function

```
FScreenPassTextureSlice FPostProcessMaterialInputs::GetSceneColorOutput(EBlendableLocation BlendableLocation) const
```

AST · строки 81–84

```
83 Возвращает Textures[(uint32)(BlendableLocation == BL_TranslucencyAfterDOF ? EPostProcessMaterialInput::SeparateTranslucency : EPostProcessMaterialInput::SceneColor)]
```

<a id="sym-1548794"></a>

## FPostProcessMaterialInputs::SetPathTracingInput

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 86 · function

```
void FPostProcessMaterialInputs::SetPathTracingInput(EPathTracingPostProcessMaterialInput Input,FScreenPassTexture Texture)
```

AST · строки 86–89

```
88 Записывает в PathTracingTextures[(uint32)Input] значение Texture
```

<a id="sym-1548795"></a>

## FPostProcessMaterialInputs::GetPathTracingInput

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 91 · function

```
FScreenPassTexture FPostProcessMaterialInputs::GetPathTracingInput(EPathTracingPostProcessMaterialInput Input) const
```

AST · строки 91–94

```
93 Возвращает PathTracingTextures[(uint32)Input]
```

<a id="sym-1548796"></a>

## FPostProcessMaterialInputs::Validate

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 96 · function

```
void FPostProcessMaterialInputs::Validate() const
```

AST · строки 96–116

```
98 Вызывает ValidateInputExists(EPostProcessMaterialInput::SceneColor)
106 Если (OutputFormat != PF_Unknown)
108   Вызывает check(OverrideOutput.Texture == nullptr)
110 Если (OverrideOutput.Texture)
112   Вызывает check(OutputFormat == PF_Unknown)
115 Вызывает check(SceneTextures.SceneTextures || SceneTextures.MobileSceneTextures)
```

<a id="sym-1548797"></a>

## FPostProcessMaterialInputs::ValidateInputExists

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 118 · function

```
void FPostProcessMaterialInputs::ValidateInputExists(EPostProcessMaterialInput Input) const
```

AST · строки 118–121

```
120 Вызывает check(Textures[(int32)Input].IsValid())
```

<a id="sym-1548798"></a>

## FPostProcessMaterialInputs::ReturnUntouchedSceneColorForPostProcessing

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 126 · prototype

```
FScreenPassTexture FPostProcessMaterialInputs::ReturnUntouchedSceneColorForPostProcessing(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1539.md#sym-1538230)

Комментарий исходника

```
Returns the input scene color as a 2D texture output. This WILL perform a GPU copy if the override output is active or the input scene color was a 2D texture array slice.
```

<a id="sym-1548799"></a>

## AddPostProcessMaterialPass

Source/Runtime/Renderer/Public/PostProcess/PostProcessMaterialInputs.h, строка 191 · prototype

```
FScreenPassTexture AddPostProcessMaterialPass(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const UMaterialInterface * MaterialInterface)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1311](symbols-1539.md#sym-1538224) · [строка 3058](symbols-1539.md#sym-1538784)

<a id="sym-1548800"></a>

## FIndirectLightingCacheAllocation::FIndirectLightingCacheAllocation

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 65 · function

```
FIndirectLightingCacheAllocation::FIndirectLightingCacheAllocation()
```

AST · строки 65–92

```
65 Инициализирует — : Add(FVector(0, 0, 0)), Scale(FVector(0, 0, 0)), MinUV(FVector(0, 0, 0)), MaxUV(FVector(0, 0, 0)), MinTexel(FIntVector(-1, -1, -1)), AllocationTexelSize(0), TargetPosition(FVector(0, 0, 0)), TargetDirectionalShadowing(1), TargetSkyBentNormal(FVector4f(0, 0, 1, 1)), SingleSamplePosition(FVector(0, 0, 0)), CurrentDirectionalShadowing(1), CurrentSkyBentNormal(FVector4f(0, 0, 1, 1)), bHasEverUpdatedSingleSample(false), bPointSample(true), bIsDirty(false), bUnbuiltPreview(false)
83 Цикл — for (int32 VectorIndex = 0; VectorIndex < 3; VectorIndex++) // RGB
85   Записывает в TargetSamplePacked0[VectorIndex] значение FVector4f(0, 0, 0, 0)
86   Записывает в SingleSamplePacked0[VectorIndex] значение FVector4f(0, 0, 0, 0)
87   Записывает в TargetSamplePacked1[VectorIndex] значение FVector4f(0, 0, 0, 0)
88   Записывает в SingleSamplePacked1[VectorIndex] значение FVector4f(0, 0, 0, 0)
90 Записывает в TargetSamplePacked2 значение FVector4f(0, 0, 0, 0)
91 Записывает в SingleSamplePacked2 значение FVector4f(0, 0, 0, 0)
```

<a id="sym-1548801"></a>

## FIndirectLightingCacheAllocation::SetDirty

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 151 · function

```
void FIndirectLightingCacheAllocation::SetDirty()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в bIsDirty значение true
```

<a id="sym-1548802"></a>

## FIndirectLightingCacheAllocation::IsValid

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 156 · function

```
bool FIndirectLightingCacheAllocation::IsValid() const
```

AST · строки 156–159

```
158 Возвращает MinTexel.X >= 0 && MinTexel.Y >= 0 && MinTexel.Z >= 0 && AllocationTexelSize > 0
```

<a id="sym-1548803"></a>

## FIndirectLightingCacheAllocation::SetParameters

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 161 · function

```
void FIndirectLightingCacheAllocation::SetParameters(FIntVector InMinTexel,int32 InAllocationTexelSize,FVector InScale,FVector InAdd,FVector InMinUV,FVector InMaxUV,bool bInPointSample,bool bInUnbuiltPreview)
```

AST · строки 161–173

```
163 Вызывает checkf(InAllocationTexelSize > 1 || bInPointSample, TEXT("%i, %i"), InAllocationTexelSize, bInPointSample ? 1 : 0)
164 Записывает в Add значение InAdd
165 Записывает в Scale значение InScale
166 Записывает в MinUV значение InMinUV
167 Записывает в MaxUV значение InMaxUV
168 Записывает в MinTexel значение InMinTexel
169 Записывает в AllocationTexelSize значение InAllocationTexelSize
170 Записывает в bIsDirty значение false
171 Записывает в bPointSample значение bInPointSample
172 Записывает в bUnbuiltPreview значение bInUnbuiltPreview
```

<a id="sym-1548804"></a>

## FPrimitiveFlagsCompact::FPrimitiveFlagsCompact

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 200 · prototype

```
FPrimitiveFlagsCompact::FPrimitiveFlagsCompact(const FPrimitiveSceneProxy * Proxy)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539088)

<a id="sym-1548805"></a>

## FPrimitiveSceneInfoCompact::FPrimitiveSceneInfoCompact

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 217 · prototype

```
FPrimitiveSceneInfoCompact::FPrimitiveSceneInfoCompact(FPrimitiveSceneInfo * InPrimitiveSceneInfo)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539089)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1548806"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 264 · prototype

```
ENUM_CLASS_FLAGS(EUpdateStaticMeshFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548807"></a>

## FPrimitiveSceneInfo::FPrimitiveSceneInfo

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 370 · prototype

```
FPrimitiveSceneInfo::FPrimitiveSceneInfo(UPrimitiveComponent * InPrimitive,FScene * InScene)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539094)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1548808"></a>

## FPrimitiveSceneInfo::FPrimitiveSceneInfo

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 371 · prototype

```
FPrimitiveSceneInfo::FPrimitiveSceneInfo(FPrimitiveSceneDesc * InPrimitiveSceneDesc,FScene * InScene)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539095)

<a id="sym-1548809"></a>

## FPrimitiveSceneInfo::~FPrimitiveSceneInfo

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 374 · prototype

```
FPrimitiveSceneInfo::~FPrimitiveSceneInfo()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539096)

Комментарий исходника

```
Destructor.
```

<a id="sym-1548810"></a>

## FPrimitiveSceneInfo::AddToScene

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 377 · prototype

```
void FPrimitiveSceneInfo::AddToScene(FScene * Scene,TArrayView<FPrimitiveSceneInfo * > SceneInfos)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539132)

Комментарий исходника

```
Adds the primitive to the scene.
```

<a id="sym-1548811"></a>

## FPrimitiveSceneInfo::RemoveFromScene

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 380 · prototype

```
void FPrimitiveSceneInfo::RemoveFromScene(bool bUpdateStaticDrawLists)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539134)

Комментарий исходника

```
Removes the primitive from the scene.
```

<a id="sym-1548812"></a>

## FPrimitiveSceneInfo::AllocateGPUSceneInstances

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 383 · prototype

```
void FPrimitiveSceneInfo::AllocateGPUSceneInstances(FScene * Scene,const TArrayView<FPrimitiveSceneInfo * > & SceneInfos)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539129)

Комментарий исходника

```
Allocate/Free slots for instance data in GPU-Scene
```

<a id="sym-1548813"></a>

## FPrimitiveSceneInfo::FreeGPUSceneInstances

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 384 · prototype

```
void FPrimitiveSceneInfo::FreeGPUSceneInstances()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539130)

<a id="sym-1548814"></a>

## FPrimitiveSceneInfo::NeedsIndirectLightingCacheBufferUpdate

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 387 · function

```
bool FPrimitiveSceneInfo::NeedsIndirectLightingCacheBufferUpdate()
```

AST · строки 387–390

```
389 Возвращает bIndirectLightingCacheBufferDirty
```

<a id="sym-1548815"></a>

## FPrimitiveSceneInfo::UpdateStaticMeshes

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 393 · prototype

```
void FPrimitiveSceneInfo::UpdateStaticMeshes(FScene * Scene,TArrayView<FPrimitiveSceneInfo * > SceneInfos,EUpdateStaticMeshFlags UpdateFlags,bool bReAddToDrawLists=true)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539135)

Комментарий исходника

```
Updates the primitive's static meshes in the scene.
```

<a id="sym-1548816"></a>

## FPrimitiveSceneInfo::RequestStaticMeshUpdate

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 396 · prototype

```
void FPrimitiveSceneInfo::RequestStaticMeshUpdate()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539137)

Комментарий исходника

```
Sets a flag to update the primitive's static meshes before it is next rendered.
```

<a id="sym-1548817"></a>

## FPrimitiveSceneInfo::RequestUniformBufferUpdate

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 399 · prototype

```
bool FPrimitiveSceneInfo::RequestUniformBufferUpdate()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539138)

Комментарий исходника

```
Sets a flag to update the primitive's uniform buffer before it is next rendered.
```

<a id="sym-1548818"></a>

## FPrimitiveSceneInfo::AddStaticMeshes

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 402 · prototype

```
void FPrimitiveSceneInfo::AddStaticMeshes(FRHICommandListBase & RHICmdList,FScene * Scene,TArrayView<FPrimitiveSceneInfo * > SceneInfos,bool bCacheMeshDrawCommands=true)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539125)

Комментарий исходника

```
Adds the primitive's static meshes to the scene.
```

<a id="sym-1548819"></a>

## FPrimitiveSceneInfo::RemoveStaticMeshes

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 405 · prototype

```
void FPrimitiveSceneInfo::RemoveStaticMeshes()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539133)

Комментарий исходника

```
Removes the primitive's static meshes from the scene.
```

<a id="sym-1548820"></a>

## FPrimitiveSceneInfo::LinkLODParentComponent

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 408 · prototype

```
void FPrimitiveSceneInfo::LinkLODParentComponent()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539142)

Комментарий исходника

```
Set LOD Parent primitive information to the scene.
```

<a id="sym-1548821"></a>

## FPrimitiveSceneInfo::UnlinkLODParentComponent

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 411 · prototype

```
void FPrimitiveSceneInfo::UnlinkLODParentComponent()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539143)

Комментарий исходника

```
clear LOD parent primitive information from the scene.
```

<a id="sym-1548822"></a>

## FPrimitiveSceneInfo::LinkAttachmentGroup

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 414 · prototype

```
void FPrimitiveSceneInfo::LinkAttachmentGroup()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539144)

Комментарий исходника

```
Adds the primitive to the scene's attachment groups.
```

<a id="sym-1548823"></a>

## FPrimitiveSceneInfo::UnlinkAttachmentGroup

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 417 · prototype

```
void FPrimitiveSceneInfo::UnlinkAttachmentGroup()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539145)

Комментарий исходника

```
Removes the primitive from the scene's attachment groups.
```

<a id="sym-1548824"></a>

## FPrimitiveSceneInfo::RequestGPUSceneUpdate

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 420 · prototype

```
bool FPrimitiveSceneInfo::RequestGPUSceneUpdate(EPrimitiveDirtyState PrimitiveDirtyState=EPrimitiveDirtyState::ChangedAll)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539146)

Комментарий исходника

```
Adds a request to update GPU scene representation.
```

<a id="sym-1548825"></a>

## FPrimitiveSceneInfo::MarkGPUStateDirty

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 423 · function

```
void FPrimitiveSceneInfo::MarkGPUStateDirty(EPrimitiveDirtyState PrimitiveDirtyState=EPrimitiveDirtyState::ChangedAll)
```

AST · строки 423–427

```
425 Вызывает RequestUniformBufferUpdate()
426 Вызывает RequestGPUSceneUpdate(PrimitiveDirtyState)
```

<a id="sym-1548826"></a>

## FPrimitiveSceneInfo::RefreshNaniteRasterBins

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 430 · prototype

```
void FPrimitiveSceneInfo::RefreshNaniteRasterBins()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539147)

Комментарий исходника

```
Refreshes a primitive's references to raster bins. To be called after changes that might have invalidated them.
```

<a id="sym-1548827"></a>

## FPrimitiveSceneInfo::UpdateOcclusionFlags

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 433 · prototype

```
void FPrimitiveSceneInfo::UpdateOcclusionFlags()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539131)

Комментарий исходника

```
Update the occlusion flags for this primitive.
```

<a id="sym-1548828"></a>

## FPrimitiveSceneInfo::GatherLightingAttachmentGroupPrimitives

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 439 · prototype

```
void FPrimitiveSceneInfo::GatherLightingAttachmentGroupPrimitives(TArray<FPrimitiveSceneInfo *,SceneRenderingAllocator> & OutChildSceneInfos)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539148)

Комментарий исходника

```
Builds an array of all primitive scene info's in this primitive's attachment group. 
This only works on potential parents (!LightingAttachmentRoot.IsValid()) and will include the current primitive in the output array.
```

<a id="sym-1548829"></a>

## FPrimitiveSceneInfo::GatherLightingAttachmentGroupPrimitives

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 440 · prototype

```
void FPrimitiveSceneInfo::GatherLightingAttachmentGroupPrimitives(TArray<const FPrimitiveSceneInfo *,SceneRenderingAllocator> & OutChildSceneInfos) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539150)

<a id="sym-1548830"></a>

## FPrimitiveSceneInfo::GetAttachmentGroupBounds

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 446 · prototype

```
FBoxSphereBounds FPrimitiveSceneInfo::GetAttachmentGroupBounds() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539151)

Комментарий исходника

```
Builds a cumulative bounding box of this primitive and all the primitives in the same attachment group. 
This only works on potential parents (!LightingAttachmentRoot.IsValid()).
```

<a id="sym-1548831"></a>

## FPrimitiveSceneInfo::GetMemoryFootprint

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 449 · prototype

```
uint32 FPrimitiveSceneInfo::GetMemoryFootprint()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539152)

Комментарий исходника

```
Size this class uses in bytes
```

<a id="sym-1548832"></a>

## FPrimitiveSceneInfo::GetIndex

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 456 · function

```
int32 FPrimitiveSceneInfo::GetIndex() const
```

AST · строки 456–456

```
456 Возвращает PackedIndex
```

<a id="sym-1548833"></a>

## FPrimitiveSceneInfo::GetIndexAddress

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 461 · function

```
const int32 * FPrimitiveSceneInfo::GetIndexAddress() const
```

Применяет унарный оператор & к PackedIndex и возвращает результат.

AST · строки 461–461

```
461 Возвращает &PackedIndex
```

<a id="sym-1548834"></a>

## FPrimitiveSceneInfo::IsIndexValid

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 464 · function

```
bool FPrimitiveSceneInfo::IsIndexValid() const
```

AST · строки 464–464

```
464 Возвращает PackedIndex != INDEX_NONE && PackedIndex != MAX_int32
```

<a id="sym-1548835"></a>

## FPrimitiveSceneInfo::GetPersistentIndex

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 476 · function

```
FPersistentPrimitiveIndex FPrimitiveSceneInfo::GetPersistentIndex() const
```

AST · строки 476–476

```
476 Возвращает PersistentIndex
```

<a id="sym-1548836"></a>

## FPrimitiveSceneInfo::ApplyWorldOffset

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 483 · prototype

```
void FPrimitiveSceneInfo::ApplyWorldOffset(FRHICommandListBase & RHICmdList,FVector InOffset)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539153)

Комментарий исходника

```
Shifts primitive position and all relevant data by an arbitrary delta.
Called on world origin changes
@param InOffset - The delta to shift by
```

<a id="sym-1548837"></a>

## FPrimitiveSceneInfo::MarkIndirectLightingCacheBufferDirty

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 485 · function

```
void FPrimitiveSceneInfo::MarkIndirectLightingCacheBufferDirty()
```

AST · строки 485–491

```
487 Если (!bIndirectLightingCacheBufferDirty)
489   Записывает в bIndirectLightingCacheBufferDirty значение true
```

<a id="sym-1548838"></a>

## FPrimitiveSceneInfo::UpdateIndirectLightingCacheBuffer

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 493 · prototype

```
void FPrimitiveSceneInfo::UpdateIndirectLightingCacheBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539155)

<a id="sym-1548839"></a>

## FPrimitiveSceneInfo::GetStaticMeshesLODRange

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 496 · prototype

```
void FPrimitiveSceneInfo::GetStaticMeshesLODRange(int8 & OutMinLOD,int8 & OutMaxLOD) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539156)

Комментарий исходника

```
Will output the LOD ranges of the static meshes used with this primitive.
```

<a id="sym-1548840"></a>

## FPrimitiveSceneInfo::GetMeshBatch

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 499 · prototype

```
const FMeshBatch * FPrimitiveSceneInfo::GetMeshBatch(int8 InLODIndex) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539157)

Комментарий исходника

```
Will output the FMeshBatch associated with the specified LODIndex.
```

<a id="sym-1548841"></a>

## FPrimitiveSceneInfo::GetInstanceSceneDataOffset

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 501 · function

```
int32 FPrimitiveSceneInfo::GetInstanceSceneDataOffset() const
```

AST · строки 501–501

```
501 Возвращает InstanceSceneDataOffset
```

<a id="sym-1548842"></a>

## FPrimitiveSceneInfo::GetNumInstanceSceneDataEntries

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 502 · function

```
int32 FPrimitiveSceneInfo::GetNumInstanceSceneDataEntries() const
```

AST · строки 502–502

```
502 Возвращает NumInstanceSceneDataEntries
```

<a id="sym-1548843"></a>

## FPrimitiveSceneInfo::GetInstancePayloadDataOffset

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 504 · function

```
int32 FPrimitiveSceneInfo::GetInstancePayloadDataOffset() const
```

AST · строки 504–504

```
504 Возвращает InstancePayloadDataOffset
```

<a id="sym-1548844"></a>

## FPrimitiveSceneInfo::GetInstancePayloadDataStride

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 505 · function

```
int32 FPrimitiveSceneInfo::GetInstancePayloadDataStride() const
```

AST · строки 505–505

```
505 Возвращает InstancePayloadDataStride
```

<a id="sym-1548845"></a>

## FPrimitiveSceneInfo::GetLightmapDataOffset

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 507 · function

```
int32 FPrimitiveSceneInfo::GetLightmapDataOffset() const
```

AST · строки 507–507

```
507 Возвращает LightmapDataOffset
```

<a id="sym-1548846"></a>

## FPrimitiveSceneInfo::GetNumLightmapDataEntries

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 508 · function

```
int32 FPrimitiveSceneInfo::GetNumLightmapDataEntries() const
```

AST · строки 508–508

```
508 Возвращает NumLightmapDataEntries
```

<a id="sym-1548847"></a>

## FPrimitiveSceneInfo::NeedsReflectionCaptureUpdate

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 511 · prototype

```
bool FPrimitiveSceneInfo::NeedsReflectionCaptureUpdate() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539158)

Комментарий исходника

```
Returns whether the primitive needs to call CacheReflectionCaptures.
```

<a id="sym-1548848"></a>

## FPrimitiveSceneInfo::CacheReflectionCaptures

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 514 · prototype

```
bool FPrimitiveSceneInfo::CacheReflectionCaptures()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539159)

Комментарий исходника

```
Cache per-primitive reflection captures used for mobile/forward rendering.  Returns true if the cached reflection captures changed.
```

<a id="sym-1548849"></a>

## FPrimitiveSceneInfo::RemoveCachedReflectionCapture

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 517 · prototype

```
void FPrimitiveSceneInfo::RemoveCachedReflectionCapture(const FReflectionCaptureProxy * ChangedProxy=nullptr)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539160)

Комментарий исходника

```
Nulls out the cached per-primitive reflection capture, if it matches ChangedProxy or ChangedProxy is null.
```

<a id="sym-1548850"></a>

## FPrimitiveSceneInfo::RemoveCachedPlanarReflection

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 520 · prototype

```
void FPrimitiveSceneInfo::RemoveCachedPlanarReflection(const FPlanarReflectionSceneProxy * ChangedProxy=nullptr)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539161)

Комментарий исходника

```
Nulls out the cached per-primitive planar reflection, if it matches ChangedProxy or ChangedProxy is null.
```

<a id="sym-1548851"></a>

## FPrimitiveSceneInfo::UpdateComponentLastRenderTime

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 523 · prototype

```
void FPrimitiveSceneInfo::UpdateComponentLastRenderTime(float CurrentWorldTime,bool bUpdateLastRenderTimeOnScreen)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539162)

Комментарий исходника

```
Helper function for writing out to the last render times to the game thread
```

<a id="sym-1548852"></a>

## FPrimitiveSceneInfo::UpdateStaticLightingBuffer

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 526 · prototype

```
int32 FPrimitiveSceneInfo::UpdateStaticLightingBuffer()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539128)

Комментарий исходника

```
Updates static lighting uniform buffer, returns the number of entries needed for GPUScene
```

<a id="sym-1548853"></a>

## FPrimitiveSceneInfo::GetRuntimeVirtualTextureLodInfo

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 529 · function

```
FPrimitiveRuntimeVirtualTextureLodInfo const & FPrimitiveSceneInfo::GetRuntimeVirtualTextureLodInfo() const
```

Границы Ctags · строки 529–529

```
529 Возвращает RuntimeVirtualTextureLodInfo
```

<a id="sym-1548854"></a>

## FPrimitiveSceneInfo::FlushRuntimeVirtualTexture

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 532 · prototype

```
void FPrimitiveSceneInfo::FlushRuntimeVirtualTexture()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539141)

Комментарий исходника

```
Mark the runtime virtual textures covered by this primitive as dirty.
```

<a id="sym-1548855"></a>

## FPrimitiveSceneInfo::UpdateCachedRaytracingData

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 535 · prototype

```
void FPrimitiveSceneInfo::UpdateCachedRaytracingData(FScene * Scene,const TArrayView<FPrimitiveSceneInfo * > & SceneInfos)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539136)

<a id="sym-1548856"></a>

## FPrimitiveSceneInfo::IsCachedRayTracingGeometryValid

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 537 · prototype

```
bool FPrimitiveSceneInfo::IsCachedRayTracingGeometryValid(int8 LODIndex,int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539097)

<a id="sym-1548857"></a>

## FPrimitiveSceneInfo::IsCachedRayTracingGeometryValid

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 540 · function

```
bool FPrimitiveSceneInfo::IsCachedRayTracingGeometryValid(int8 LODIndex) const
```

Возвращает результат IsCachedRayTracingGeometryValid с аргументами LODIndex, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает IsCachedRayTracingGeometryValid(LODIndex, 0)
```

<a id="sym-1548858"></a>

## FPrimitiveSceneInfo::GetStaticRayTracingGeometry

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 546 · prototype

```
const FRayTracingGeometry * FPrimitiveSceneInfo::GetStaticRayTracingGeometry(int8 LODIndex) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539101)

<a id="sym-1548859"></a>

## FPrimitiveSceneInfo::GetValidStaticRayTracingGeometry

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 548 · prototype

```
const FRayTracingGeometry * FPrimitiveSceneInfo::GetValidStaticRayTracingGeometry(int8 & InOutLODIndex) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539102)

<a id="sym-1548860"></a>

## FPrimitiveSceneInfo::GetStaticRayTracingGeometryNum

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 550 · function

```
int32 FPrimitiveSceneInfo::GetStaticRayTracingGeometryNum() const
```

Возвращает результат RayTracingLODData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–550

```
550 Возвращает RayTracingLODData.Num()
```

<a id="sym-1548861"></a>

## FPrimitiveSceneInfo::GetCachedRayTracingGeometry

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 553 · function

```
const FRayTracingGeometry * FPrimitiveSceneInfo::GetCachedRayTracingGeometry() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 553–553

```
553 Возвращает nullptr
```

<a id="sym-1548862"></a>

## FPrimitiveSceneInfo::GetFullnameForDebuggingOnly

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 557 · prototype

```
FString FPrimitiveSceneInfo::GetFullnameForDebuggingOnly() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539164)

Комментарий исходника

```
Return primitive fullname (for debugging only).
```

<a id="sym-1548863"></a>

## FPrimitiveSceneInfo::GetOwnerActorNameOrLabelForDebuggingOnly

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 559 · prototype

```
FString FPrimitiveSceneInfo::GetOwnerActorNameOrLabelForDebuggingOnly() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539165)

Комментарий исходника

```
Return primitive Owner actor name (for debugging only).
```

<a id="sym-1548864"></a>

## FPrimitiveSceneInfo::ShouldCacheShadowAsStatic

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 561 · function

```
bool FPrimitiveSceneInfo::ShouldCacheShadowAsStatic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 561–564

```
563 Возвращает false
```

<a id="sym-1548865"></a>

## FPrimitiveSceneInfo::GetMDCIdInfo

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 566 · function

```
FMeshDrawCommandPrimitiveIdInfo FPrimitiveSceneInfo::GetMDCIdInfo() const
```

Возвращает результат FMeshDrawCommandPrimitiveIdInfo с аргументами PackedIndex, PersistentIndex, InstanceSceneDataOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–566

```
566 Возвращает FMeshDrawCommandPrimitiveIdInfo(PackedIndex, PersistentIndex, InstanceSceneDataOffset)
```

<a id="sym-1548866"></a>

## FPrimitiveSceneInfo::GetComponentForDebugOnly

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 568 · prototype

```
UPrimitiveComponent * FPrimitiveSceneInfo::GetComponentForDebugOnly() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539166)

<a id="sym-1548867"></a>

## FPrimitiveSceneInfo::GetComponentInterfaceForDebugOnly

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 569 · prototype

```
IPrimitiveComponent * FPrimitiveSceneInfo::GetComponentInterfaceForDebugOnly() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539167)

<a id="sym-1548868"></a>

## FPrimitiveSceneInfo::HasInstanceDataBuffers

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 571 · function

```
bool FPrimitiveSceneInfo::HasInstanceDataBuffers() const
```

Результат определяет оператор != для левого операнда InstanceSceneDataBuffersInternal и правого операнда nullptr.

AST · строки 571–571

```
571 Возвращает InstanceSceneDataBuffersInternal != nullptr
```

<a id="sym-1548869"></a>

## FPrimitiveSceneInfo::GetInstanceSceneDataBuffers

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 576 · prototype

```
const FInstanceSceneDataBuffers * FPrimitiveSceneInfo::GetInstanceSceneDataBuffers() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539139)

Комментарий исходника

```
Waits for (potential) instance update to produce the data, to avoid a sync, use GetInstanceDataHeader().
```

<a id="sym-1548870"></a>

## FPrimitiveSceneInfo::GetInstanceDataHeader

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 582 · prototype

```
FInstanceDataBufferHeader FPrimitiveSceneInfo::GetInstanceDataHeader() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539140)

Комментарий исходника

```
Returns the updated header data in the InstanceDataUpdateTaskInfo without blocking. 
For a primitive without instances, it returns a header with an instance count of one.
```

<a id="sym-1548871"></a>

## FPrimitiveSceneInfo::GetSceneData

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 585 · function

```
const FPrimitiveSceneInfoData * FPrimitiveSceneInfo::GetSceneData() const
```

AST · строки 585–585

```
585 Возвращает SceneData
```

<a id="sym-1548872"></a>

## FPrimitiveSceneInfo::FPrimitiveSceneInfo

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 589 · prototype

```
FPrimitiveSceneInfo::FPrimitiveSceneInfo(const FPrimitiveSceneInfoAdapter & InAdapter,FScene * InScene)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539093)

<a id="sym-1548873"></a>

## FPrimitiveSceneInfo::GetRayTracingLODDataNum

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 714 · function

```
uint32 FPrimitiveSceneInfo::GetRayTracingLODDataNum() const
```

Возвращает результат RayTracingLODData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–717

```
716 Возвращает RayTracingLODData.Num()
```

<a id="sym-1548874"></a>

## FPrimitiveSceneInfo::GetRayTracingLODData

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 719 · function

```
const FRayTracingLODData & FPrimitiveSceneInfo::GetRayTracingLODData(uint32 Index) const
```

Возвращает результат индексирования RayTracingLODData значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа RayTracingLODData.

Границы Ctags · строки 719–722

```
721 Возвращает RayTracingLODData[Index]
```

<a id="sym-1548875"></a>

## FPrimitiveSceneInfo::GetCachedRayTracingInstance

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 725 · function

```
const FRayTracingGeometryInstance FPrimitiveSceneInfo::GetCachedRayTracingInstance() const
```

AST · строки 725–728

```
727 Возвращает {}
```

<a id="sym-1548876"></a>

## FPrimitiveSceneInfo::GetMainRayTracingInstanceIndex

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 731 · function

```
const uint32 FPrimitiveSceneInfo::GetMainRayTracingInstanceIndex() const
```

AST · строки 731–739

```
733 Если (RayTracingLODData.IsEmpty() || RayTracingLODData[0].Instances.IsEmpty())
735   Возвращает UINT32_MAX
738 Возвращает RayTracingLODData[0].Instances[0].RayTracingInstanceIndexMain
```

<a id="sym-1548877"></a>

## FPrimitiveSceneInfo::GetDecalRayTracingInstanceIndex

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 742 · function

```
const uint32 FPrimitiveSceneInfo::GetDecalRayTracingInstanceIndex() const
```

AST · строки 742–750

```
744 Если (RayTracingLODData.IsEmpty() || RayTracingLODData[0].Instances.IsEmpty())
746   Возвращает UINT32_MAX
749 Возвращает RayTracingLODData[0].Instances[0].RayTracingInstanceIndexDecal
```

<a id="sym-1548878"></a>

## FPrimitiveSceneInfo::SetRayTracingLODData

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 753 · function

```
void FPrimitiveSceneInfo::SetRayTracingLODData(TArray<FRayTracingLODData> LODData)
```

AST · строки 753–756

```
755 Записывает в RayTracingLODData значение MoveTemp(LODData)
```

<a id="sym-1548879"></a>

## FPrimitiveSceneInfo::SetCachedRayTracingInstanceGeometryRHI

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 758 · prototype

```
void FPrimitiveSceneInfo::SetCachedRayTracingInstanceGeometryRHI(FRHIRayTracingGeometry * GeometryRHI,uint32 SegmentCount)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539121)

<a id="sym-1548880"></a>

## FPrimitiveSceneInfo::SetCachedRayTracingInstanceGeometryRHI

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 761 · function

```
void FPrimitiveSceneInfo::SetCachedRayTracingInstanceGeometryRHI(FRHIRayTracingGeometry * GeometryRHI)
```

AST · строки 761–764

```
763 Вызывает SetCachedRayTracingInstanceGeometryRHI(GeometryRHI, GeometryRHI->GetInitializer().Segments.Num())
```

<a id="sym-1548881"></a>

## FPrimitiveSceneInfo::UpdateCachedRayTracingInstanceMaskAndFlags

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 767 · function

```
void FPrimitiveSceneInfo::UpdateCachedRayTracingInstanceMaskAndFlags(FRayTracingMaskAndFlags & InstanceMaskAndFlags)
```

AST · строки 767–767

```
767 Пустое тело функции.
```

<a id="sym-1548882"></a>

## FPrimitiveSceneInfo::AllocateRayTracingSBT

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 771 · prototype

```
void FPrimitiveSceneInfo::AllocateRayTracingSBT(FRayTracingInstanceData & InstanceData,const FRHIRayTracingGeometry * CachedRayTracingInstanceGeometryRHI,uint32 CachedRayTracingInstanceSegmentCount)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539098)

<a id="sym-1548883"></a>

## FPrimitiveSceneInfo::CacheRayTracingShaderBindingData

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 773 · prototype

```
void FPrimitiveSceneInfo::CacheRayTracingShaderBindingData(FRayTracingInstanceData & InstanceData,const FRHIRayTracingGeometry * CachedRayTracingInstanceGeometryRHI)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539099)

<a id="sym-1548884"></a>

## FPrimitiveSceneInfo::CacheRayTracingInstance

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 774 · prototype

```
void FPrimitiveSceneInfo::CacheRayTracingInstance(FRayTracingInstanceData & InstanceData,FRayTracingGeometryInstance Instance)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539100)

<a id="sym-1548885"></a>

## FPrimitiveSceneInfo::UpdateIndirectLightingCacheBuffer

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 806 · prototype

```
void FPrimitiveSceneInfo::UpdateIndirectLightingCacheBuffer(FRHICommandListBase & RHICmdList,const class FIndirectLightingCache * LightingCache,const class FIndirectLightingCacheAllocation * LightingAllocation,FVector VolumetricLightmapLookupPosition,uint32 SceneFrameNumber,class FVolumetricLightmapSceneData * VolumetricLightmapSceneData)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539154)

<a id="sym-1548886"></a>

## FPrimitiveSceneInfo::CacheMeshDrawCommands

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 815 · prototype

```
void FPrimitiveSceneInfo::CacheMeshDrawCommands(FScene * Scene,TArrayView<FPrimitiveSceneInfo * > SceneInfos)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539103)

Комментарий исходника

```
Creates cached mesh draw commands for all meshes.
```

<a id="sym-1548887"></a>

## FPrimitiveSceneInfo::RemoveCachedMeshDrawCommands

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 818 · prototype

```
void FPrimitiveSceneInfo::RemoveCachedMeshDrawCommands()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539106)

Комментарий исходника

```
Removes cached mesh draw commands for all meshes.
```

<a id="sym-1548888"></a>

## FPrimitiveSceneInfo::CacheNaniteMaterialBins

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 821 · prototype

```
void FPrimitiveSceneInfo::CacheNaniteMaterialBins(FScene * Scene,const TArrayView<FPrimitiveSceneInfo * > & SceneInfos)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539108)

Комментарий исходника

```
Constructs Nanite raster and shading bin information for unique material instances found within the scene.
```

<a id="sym-1548889"></a>

## FPrimitiveSceneInfo::RemoveCachedNaniteMaterialBins

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 824 · prototype

```
void FPrimitiveSceneInfo::RemoveCachedNaniteMaterialBins()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539111)

Комментарий исходника

```
Removes Nanite raster and shading bin information from the scene.
```

<a id="sym-1548890"></a>

## FPrimitiveSceneInfo::CacheRayTracingPrimitives

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 828 · prototype

```
void FPrimitiveSceneInfo::CacheRayTracingPrimitives(FScene * Scene,const TArrayView<FPrimitiveSceneInfo * > & SceneInfos)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539117)

Комментарий исходника

```
Creates cached ray tracing representations for all meshes.
```

<a id="sym-1548891"></a>

## FPrimitiveSceneInfo::RemoveCachedRayTracingPrimitives

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 831 · prototype

```
void FPrimitiveSceneInfo::RemoveCachedRayTracingPrimitives()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539122)

Комментарий исходника

```
Removes cached ray tracing representations for all meshes.
```

<a id="sym-1548892"></a>

## FPrimitiveSceneInfo::SetupCachedRayTracingInstance

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 833 · prototype

```
void FPrimitiveSceneInfo::SetupCachedRayTracingInstance(FPrimitiveSceneInfo * SceneInfo,const FRayTracingInstance & RayTracingInstance,FRayTracingGeometryInstance & OutCachedRayTracingInstance,uint32 & OutSegmentCount)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539120)

<a id="sym-1548893"></a>

## FPrimitiveSceneInfo::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 837 · prototype

```
FPrimitiveSceneInfo::DECLARE_MULTICAST_DELEGATE(FPrimitiveSceneInfoEvent)
```

Явное объявление · строки 837–837

```
Объявляет многоадресный делегат. Аргументы объявления — (FPrimitiveSceneInfoEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1548894"></a>

## FPrimitiveOctreeSemantics::GetBoundingBox

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 852 · function

```
const FCompactBoxSphereBounds & FPrimitiveOctreeSemantics::GetBoundingBox(const FPrimitiveSceneInfoCompact & PrimitiveSceneInfoCompact)
```

Границы Ctags · строки 852–855

```
854 Возвращает PrimitiveSceneInfoCompact.Bounds
```

<a id="sym-1548895"></a>

## FPrimitiveOctreeSemantics::AreElementsEqual

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 857 · function

```
bool FPrimitiveOctreeSemantics::AreElementsEqual(const FPrimitiveSceneInfoCompact & A,const FPrimitiveSceneInfoCompact & B)
```

Результат определяет оператор == для левого операнда A.PrimitiveSceneInfo и правого операнда B.PrimitiveSceneInfo.

AST · строки 857–860

```
859 Возвращает A.PrimitiveSceneInfo == B.PrimitiveSceneInfo
```

<a id="sym-1548896"></a>

## FPrimitiveOctreeSemantics::SetElementId

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 862 · function

```
void FPrimitiveOctreeSemantics::SetElementId(const FPrimitiveSceneInfoCompact & Element,FOctreeElementId2 Id)
```

AST · строки 862–866

```
864 Записывает в Element.PrimitiveSceneInfo->OctreeId значение Id
865 Вызывает SetOctreeNodeIndex(Element, Id)
```

<a id="sym-1548897"></a>

## FPrimitiveOctreeSemantics::ApplyOffset

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 868 · function

```
void FPrimitiveOctreeSemantics::ApplyOffset(FPrimitiveSceneInfoCompact & Element,FVector Offset)
```

AST · строки 868–871

```
870 Обновляет Element.Bounds.Origin операцией += с Offset
```

<a id="sym-1548898"></a>

## FPrimitiveOctreeSemantics::SetOctreeNodeIndex

Source/Runtime/Renderer/Public/PrimitiveSceneInfo.h, строка 873 · prototype

```
void FPrimitiveOctreeSemantics::SetOctreeNodeIndex(const FPrimitiveSceneInfoCompact & Element,FOctreeElementId2 Id)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539163)

<a id="sym-1548899"></a>

## FRayTracingDynamicGeometryUpdateManager::FRayTracingDynamicGeometryUpdateManager

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 29 · prototype

```
FRayTracingDynamicGeometryUpdateManager::FRayTracingDynamicGeometryUpdateManager()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539453)

<a id="sym-1548900"></a>

## FRayTracingDynamicGeometryUpdateManager::~FRayTracingDynamicGeometryUpdateManager

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 30 · prototype

```
FRayTracingDynamicGeometryUpdateManager::~FRayTracingDynamicGeometryUpdateManager()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539454)

<a id="sym-1548901"></a>

## FRayTracingDynamicGeometryUpdateManager::AddDynamicGeometryToUpdate

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 33 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::AddDynamicGeometryToUpdate(FRHICommandListBase & RHICmdList,const FScene * Scene,const FSceneView * View,const FPrimitiveSceneProxy * PrimitiveSceneProxy,FRayTracingDynamicGeometryUpdateParams Params,uint32 PrimitiveId)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539459)

Комментарий исходника

```
Add dynamic geometry to update including CS shader to deform the vertices
```

<a id="sym-1548902"></a>

## FRayTracingDynamicGeometryUpdateManager::BeginUpdate

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 43 · prototype

```
int64 FRayTracingDynamicGeometryUpdateManager::BeginUpdate()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539456)

Комментарий исходника

```
Starts an update batch and returns the current shared buffer generation ID which is used for validation.
```

<a id="sym-1548903"></a>

## FRayTracingDynamicGeometryUpdateManager::ScheduleUpdates

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 45 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::ScheduleUpdates(FRDGBuilder & GraphBuilder,bool bUseTracingFeedback)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539468)

<a id="sym-1548904"></a>

## FRayTracingDynamicGeometryUpdateManager::AddDynamicGeometryUpdatePass

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 48 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::AddDynamicGeometryUpdatePass(FRDGBuilder & GraphBuilder,ERDGPassFlags ComputePassFlags,const TRDGUniformBufferRef<FSceneUniformParameters> & SceneUB,ERHIPipeline ResourceAccessPipelines,FRDGBufferRef & OutDynamicGeometryScratchBuffer)
```

Комментарий исходника

```
Add RDG pass which will dispatch all dynamic geometry vertex updates and then request BLAS build and update for all pending requests
```

<a id="sym-1548905"></a>

## FRayTracingDynamicGeometryUpdateManager::AddDynamicGeometryUpdatePass

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 56 · function

```
void FRayTracingDynamicGeometryUpdateManager::AddDynamicGeometryUpdatePass(FRDGBuilder & GraphBuilder,ERDGPassFlags ComputePassFlags,const TRDGUniformBufferRef<FSceneUniformParameters> & SceneUB,bool bUseTracingFeedback,ERHIPipeline ResourceAccessPipelines,FRDGBufferRef & OutDynamicGeometryScratchBuffer)
```

AST · строки 56–67

```
64 Вызывает ScheduleUpdates(GraphBuilder, bUseTracingFeedback)
66 Вызывает AddDynamicGeometryUpdatePass(GraphBuilder, ComputePassFlags, SceneUB, ResourceAccessPipelines, OutDynamicGeometryScratchBuffer)
```

<a id="sym-1548906"></a>

## FRayTracingDynamicGeometryUpdateManager::Clear

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 70 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::Clear()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539455)

Комментарий исходника

```
Clears the working arrays to not hold any references.
```

<a id="sym-1548907"></a>

## FRayTracingDynamicGeometryUpdateManager::DispatchUpdates

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 87 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::DispatchUpdates(FRHICommandList & RHICmdList,TConstArrayView<FMeshComputeDispatchCommand> DispatchCommands,ERHIPipeline SrcResourceAccessPipelines=ERHIPipeline::Graphics,ERHIPipeline DstResourceAccessPipelines=ERHIPipeline::Graphics)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539473)

<a id="sym-1548908"></a>

## FRayTracingDynamicGeometryUpdateManager::EndUpdate

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 89 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::EndUpdate()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539475)

<a id="sym-1548909"></a>

## FRayTracingDynamicGeometryUpdateManager::ClassifyRequests

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 91 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::ClassifyRequests(bool bUseTracingFeedback,bool bVertexBufferRequired)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539462)

<a id="sym-1548910"></a>

## FRayTracingDynamicGeometryUpdateManager::AddRequestsToBuildList

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 92 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::AddRequestsToBuildList(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539466)

<a id="sym-1548911"></a>

## FRayTracingDynamicGeometryUpdateManager::AddDispatchCommands

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 94 · prototype

```
void FRayTracingDynamicGeometryUpdateManager::AddDispatchCommands(FRHICommandListBase & RHICmdList,const FScene * Scene,const FSceneView * View,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FRayTracingDynamicGeometryUpdateParams & Params,uint32 PrimitiveId,FRWBuffer * RWBuffer,uint32 VertexBufferOffset,TArray<FMeshComputeDispatchCommand,SceneRenderingAllocator> & OutDispatchCommands)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539461)

<a id="sym-1548912"></a>

## FRayTracingDynamicGeometryUpdateManager::AllocateSharedBuffer

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 105 · prototype

```
FRWBuffer * FRayTracingDynamicGeometryUpdateManager::AllocateSharedBuffer(FRHICommandListBase & RHICmdList,uint32 VertexBufferSize,uint32 & OutVertexBufferOffset)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539460)

<a id="sym-1548913"></a>

## FRayTracingDynamicGeometryUpdateManager::FindVertexPositionBuffer

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 123 · prototype

```
FSharedBuffer * FRayTracingDynamicGeometryUpdateManager::FindVertexPositionBuffer(FRHIBuffer * Buffer) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539457)

<a id="sym-1548914"></a>

## FRayTracingDynamicGeometryUpdateManager::PinSharedBuffer

Source/Runtime/Renderer/Public/RayTracingDynamicGeometryUpdateManager.h, строка 124 · prototype

```
bool FRayTracingDynamicGeometryUpdateManager::PinSharedBuffer(FRayTracingGeometry & Geometry)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539458)

<a id="sym-1548915"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/RayTracingGeometryInstance.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingInstanceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548916"></a>

## FRayTracingInstance::OwnsMaterials

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 38 · function

```
bool FRayTracingInstance::OwnsMaterials() const
```

AST · строки 38–41

```
40 Возвращает Materials.Num() != 0
```

<a id="sym-1548917"></a>

## FRayTracingInstance::GetMaterials

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 43 · function

```
TConstArrayView<FMeshBatch> FRayTracingInstance::GetMaterials() const
```

AST · строки 43–55

```
45 Если (OwnsMaterials())
47   Вызывает check(MaterialsView.Num() == 0)
48   Возвращает TConstArrayView<FMeshBatch>(Materials)
50 Иначе
52   Вызывает check(Materials.Num() == 0)
53   Возвращает MaterialsView
```

<a id="sym-1548918"></a>

## FRayTracingInstance::OwnsPrimitiveInstanceIndices

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 81 · function

```
bool FRayTracingInstance::OwnsPrimitiveInstanceIndices() const
```

AST · строки 81–84

```
83 Возвращает PrimitiveInstanceIndices.Num() != 0
```

<a id="sym-1548919"></a>

## FRayTracingInstance::GetPrimitiveInstanceIndices

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 86 · function

```
TConstArrayView<uint32> FRayTracingInstance::GetPrimitiveInstanceIndices() const
```

AST · строки 86–98

```
88 Если (OwnsPrimitiveInstanceIndices())
90   Вызывает check(PrimitiveInstanceIndicesView.Num() == 0)
91   Возвращает TConstArrayView<uint32>(PrimitiveInstanceIndices)
93 Иначе
95   Вызывает check(PrimitiveInstanceIndices.Num() == 0)
96   Возвращает PrimitiveInstanceIndicesView
```

<a id="sym-1548920"></a>

## FRayTracingInstance::OwnsTransforms

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 106 · function

```
bool FRayTracingInstance::OwnsTransforms() const
```

AST · строки 106–109

```
108 Возвращает InstanceTransforms.Num() != 0
```

<a id="sym-1548921"></a>

## FRayTracingInstance::GetTransforms

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 111 · function

```
TConstArrayView<FMatrix> FRayTracingInstance::GetTransforms() const
```

AST · строки 111–123

```
113 Если (OwnsTransforms())
115   Вызывает check(InstanceTransformsView.Num() == 0)
116   Возвращает TConstArrayView<FMatrix>(InstanceTransforms)
118 Иначе
120   Вызывает check(InstanceTransforms.Num() == 0)
121   Возвращает InstanceTransformsView
```

<a id="sym-1548922"></a>

## FRayTracingInstance::FRayTracingInstance

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 127 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRayTracingInstance::FRayTracingInstance()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548923"></a>

## FRayTracingInstance::FRayTracingInstance

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 128 · prototype

```
FRayTracingInstance::FRayTracingInstance(const FRayTracingInstance &)
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548924"></a>

## FRayTracingInstance::operator =

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 129 · prototype

```
FRayTracingInstance & FRayTracingInstance::operator =(const FRayTracingInstance &)
```

Явное объявление · строки 129–129

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1548925"></a>

## FRayTracingInstance::FRayTracingInstance

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 130 · prototype

```
FRayTracingInstance::FRayTracingInstance(FRayTracingInstance &&)
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548926"></a>

## FRayTracingInstance::operator =

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 131 · prototype

```
FRayTracingInstance & FRayTracingInstance::operator =(FRayTracingInstance &&)
```

Явное объявление · строки 131–131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1548927"></a>

## FRayTracingInstance::~FRayTracingInstance

Source/Runtime/Renderer/Public/RayTracingInstance.h, строка 132 · prototype

```
FRayTracingInstance::~FRayTracingInstance()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548928"></a>

## FRayTracingInstanceBufferBuilder::Init

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 34 · prototype

```
void FRayTracingInstanceBufferBuilder::Init(TConstArrayView<FRayTracingGeometryInstance> InInstances,FVector InPreViewTranslation)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539488)

<a id="sym-1548929"></a>

## FRayTracingInstanceBufferBuilder::Init

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 35 · prototype

```
void FRayTracingInstanceBufferBuilder::Init(FRayTracingInstanceBufferBuilderInitializer Initializer)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539489)

<a id="sym-1548930"></a>

## FRayTracingInstanceBufferBuilder::FillRayTracingInstanceUploadBuffer

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 37 · prototype

```
void FRayTracingInstanceBufferBuilder::FillRayTracingInstanceUploadBuffer(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539490)

<a id="sym-1548931"></a>

## FRayTracingInstanceBufferBuilder::FillAccelerationStructureAddressesBuffer

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 38 · prototype

```
void FRayTracingInstanceBufferBuilder::FillAccelerationStructureAddressesBuffer(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539491)

<a id="sym-1548932"></a>

## FRayTracingInstanceBufferBuilder::BuildRayTracingInstanceBuffer

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 41 · prototype

```
void FRayTracingInstanceBufferBuilder::BuildRayTracingInstanceBuffer(FRHICommandList & RHICmdList,const FGPUScene * GPUScene,const FRayTracingCullingParameters * CullingParameters,FRHIUnorderedAccessView * InstancesUAV,FRHIUnorderedAccessView * HitGroupContributionsUAV,uint32 MaxNumInstances,bool bCompactOutput,FRHIUnorderedAccessView * OutputStatsUAV,uint32 OutputStatsOffset,FRHIUnorderedAccessView * InstanceExtraDataUAV)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539492)

<a id="sym-1548933"></a>

## FRayTracingInstanceBufferBuilder::BuildRayTracingInstanceBuffer

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 53 · prototype

```
void FRayTracingInstanceBufferBuilder::BuildRayTracingInstanceBuffer(FRHICommandList & RHICmdList,const FGPUScene * GPUScene,const FGPUSceneResourceParametersRHI * GPUSceneParameters,const FRayTracingCullingParameters * CullingParameters,FRHIUnorderedAccessView * InstancesUAV,FRHIUnorderedAccessView * HitGroupContributionsUAV,uint32 MaxNumInstances,FRHIShaderResourceView * NaniteBLASDataSRV,bool bCompactOutput,FRHIUnorderedAccessView * OutputStatsUAV,uint32 OutputStatsOffset,FRHIUnorderedAccessView * InstanceExtraDataUAV)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539493)

<a id="sym-1548934"></a>

## FRayTracingInstanceBufferBuilder::GetMaxNumInstances

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 67 · function

```
uint32 FRayTracingInstanceBufferBuilder::GetMaxNumInstances() const
```

AST · строки 67–67

```
67 Возвращает Data.NumNativeGPUSceneInstances + Data.NumNativeCPUInstances
```

<a id="sym-1548935"></a>

## FRayTracingInstanceBufferBuilder::GetReferencedGeometries

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 69 · function

```
TConstArrayView<FRHIRayTracingGeometry * > FRayTracingInstanceBufferBuilder::GetReferencedGeometries() const
```

AST · строки 69–69

```
69 Возвращает Data.ReferencedGeometries
```

<a id="sym-1548936"></a>

## FRayTracingInstanceBufferBuilder::GetInstanceGeometryIndices

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 70 · function

```
TConstArrayView<uint32> FRayTracingInstanceBufferBuilder::GetInstanceGeometryIndices() const
```

AST · строки 70–70

```
70 Возвращает Data.InstanceGeometryIndices
```

<a id="sym-1548937"></a>

## FRayTracingInstanceBufferBuilder::GetBaseInstancePrefixSum

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 71 · function

```
TConstArrayView<uint32> FRayTracingInstanceBufferBuilder::GetBaseInstancePrefixSum() const
```

AST · строки 71–71

```
71 Возвращает Data.BaseInstancePrefixSum
```

<a id="sym-1548938"></a>

## FRayTracingInstanceBufferBuilder::BuildRayTracingSceneInitializationData

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 104 · prototype

```
void FRayTracingInstanceBufferBuilder::BuildRayTracingSceneInitializationData()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539477)

<a id="sym-1548939"></a>

## FRayTracingInstanceBufferBuilder::FillRayTracingInstanceUploadBuffer

Source/Runtime/Renderer/Public/RayTracingInstanceBufferUtil.h, строка 106 · prototype

```
void FRayTracingInstanceBufferBuilder::FillRayTracingInstanceUploadBuffer(FVector PreViewTranslation,TConstArrayView<FRayTracingGeometryInstance> Instances,const TBitArray<> & VisibleInstances,bool bUseLightingChannels,bool bForceOpaque,bool bDisableTriangleCull,TConstArrayView<uint32> InstanceGeometryIndices,TConstArrayView<uint32> BaseUploadBufferOffsets,TConstArrayView<uint32> BaseInstancePrefixSum,TConstArrayView<FInstanceGroupEntryRef> InstanceGroupEntryRefs,uint32 NumGPUInstanceGroups,uint32 NumCPUInstanceGroups,uint32 NumGPUInstanceDescriptors,uint32 NumCPUInstanceDescriptors,TArrayView<FRayTracingInstanceGroup> OutInstanceGroupUploadData,TArrayView<FRayTracingInstanceDescriptor> OutInstanceUploadData,TArrayView<FVector4f> OutTransformData)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539479)

<a id="sym-1548940"></a>

## FRayTracingCachedMeshCommandFlags::FRayTracingCachedMeshCommandFlags

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 18 · function

```
FRayTracingCachedMeshCommandFlags::FRayTracingCachedMeshCommandFlags()
```

AST · строки 18–31

```
20 Записывает в Data значение 0
22 Записывает в bAllSegmentsOpaque значение true
23 Записывает в bAllSegmentsCastShadow значение true
24 Записывает в bAnySegmentsCastShadow значение false
25 Записывает в bAnySegmentsDecal значение false
26 Записывает в bAllSegmentsDecal значение true
27 Записывает в bTwoSided значение false
28 Записывает в bIsSky значение false
29 Записывает в bAllSegmentsTranslucent значение true
30 Записывает в bAllSegmentsReverseCulling значение true
```

<a id="sym-1548941"></a>

## FRayTracingCachedMeshCommandFlags::operator ==

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 33 · function

```
bool FRayTracingCachedMeshCommandFlags::operator ==(const FRayTracingCachedMeshCommandFlags & Other) const
```

AST · строки 33–37

```
35 Возвращает CachedMeshCommandHash == Other.CachedMeshCommandHash && Data == Other.Data
```

<a id="sym-1548942"></a>

## FRayTracingCachedMeshCommandFlags::operator !=

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 39 · function

```
bool FRayTracingCachedMeshCommandFlags::operator !=(const FRayTracingCachedMeshCommandFlags & Other) const
```

AST · строки 39–42

```
41 Возвращает !(*this == Other)
```

<a id="sym-1548943"></a>

## GetTypeHash

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 44 · function

```
uint32 GetTypeHash(const FRayTracingCachedMeshCommandFlags & Key)
```

AST · строки 44–47

```
46 Возвращает HashCombine(GetTypeHash(Key.CachedMeshCommandHash), Key.Data)
```

<a id="sym-1548944"></a>

## FRayTracingMeshCommand::SetRayTracingShaderBindingsForHitGroup

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 90 · prototype

```
void FRayTracingMeshCommand::SetRayTracingShaderBindingsForHitGroup(FRayTracingLocalShaderBindingWriter * BindingWriter,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,FRHIUniformBuffer * SceneUniformBuffer,FRHIUniformBuffer * NaniteUniformBuffer,uint32 RecordIndex,const FRHIRayTracingGeometry * RayTracingGeometry,uint32 SegmentIndex,uint32 HitGroupIndexInPipeline,ERayTracingLocalShaderBindingType BindingType) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539644)

<a id="sym-1548945"></a>

## FRayTracingMeshCommand::SetShader

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 102 · prototype

```
void FRayTracingMeshCommand::SetShader(const TShaderRef<FShader> & Shader)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539645)

Комментарий исходника

```
Sets ray hit group shaders on the mesh command and allocates room for the shader bindings.
```

<a id="sym-1548946"></a>

## FRayTracingMeshCommand::IsUsingNaniteRayTracing

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 104 · prototype

```
bool FRayTracingMeshCommand::IsUsingNaniteRayTracing() const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539646)

<a id="sym-1548947"></a>

## FRayTracingMeshCommand::UpdateFlags

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 106 · prototype

```
void FRayTracingMeshCommand::UpdateFlags(FRayTracingCachedMeshCommandFlags & Flags) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539647)

<a id="sym-1548948"></a>

## FRayTracingMeshCommand::HasGlobalUniformBufferBindings

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 108 · function

```
bool FRayTracingMeshCommand::HasGlobalUniformBufferBindings() const
```

AST · строки 108–113

```
110 Возвращает ViewUniformBufferParameter.IsBound() || SceneUniformBufferParameter.IsBound() || NaniteUniformBufferParameter.IsBound()
```

<a id="sym-1548949"></a>

## FRayTracingMeshCommandStorage::Allocate

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 124 · function

```
int32 FRayTracingMeshCommandStorage::Allocate(int32 Num)
```

AST · строки 124–138

```
126 Объявляет — const int32 StartOffset = Allocator.Allocate(Num);
129 Объявляет — const int32 MaxSize = Allocator.GetMaxSize();
131 Если (MaxSize > Array.Num())
133   Вызывает Array.SetNum(MaxSize)
137 Возвращает StartOffset
```

<a id="sym-1548950"></a>

## FRayTracingMeshCommandStorage::Free

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 140 · function

```
void FRayTracingMeshCommandStorage::Free(int32 StartOffset,int32 Num)
```

Передаёт управление Allocator.Free с аргументами StartOffset, Num. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает Allocator.Free(StartOffset, Num)
```

<a id="sym-1548951"></a>

## FRayTracingMeshCommandStorage::operator []

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 145 · function

```
FRayTracingMeshCommand & FRayTracingMeshCommandStorage::operator [](int32 Index)
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

Границы Ctags · строки 145–148

```
147 Возвращает Array[Index]
```

<a id="sym-1548952"></a>

## FRayTracingMeshCommandStorage::operator []

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 150 · function

```
const FRayTracingMeshCommand & FRayTracingMeshCommandStorage::operator [](int32 Index) const
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

Границы Ctags · строки 150–153

```
152 Возвращает Array[Index]
```

<a id="sym-1548953"></a>

## FRayTracingMeshCommandStorage::IsEmpty

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 155 · function

```
bool FRayTracingMeshCommandStorage::IsEmpty() const
```

AST · строки 155–158

```
157 Возвращает Allocator.GetSparselyAllocatedSize() == 0
```

<a id="sym-1548954"></a>

## FRayTracingShaderBindingData::FRayTracingShaderBindingData

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 170 · function

```
FRayTracingShaderBindingData::FRayTracingShaderBindingData(const FRayTracingMeshCommand * InRayTracingMeshCommand,const FRHIRayTracingGeometry * InRayTracingGeometry,bool bInDynamicRayTracingGeometry,uint32 InSBTRecordIndex,ERayTracingLocalShaderBindingType InBindingType,bool bInHidden)
```

AST · строки 170–185

```
177 Инициализирует — : RayTracingMeshCommand(InRayTracingMeshCommand) , RayTracingGeometry(InRayTracingGeometry) , RayTracingMeshCommandIndex(INDEX_NONE) , SBTRecordIndex(InSBTRecordIndex) , BindingType(InBindingType) , bHidden(bInHidden) , bDynamicRayTracingGeometry(bInDynamicRayTracingGeometry)
184 Пустое тело функции.
```

<a id="sym-1548955"></a>

## FRayTracingShaderBindingData::FRayTracingShaderBindingData

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 188 · function

```
FRayTracingShaderBindingData::FRayTracingShaderBindingData(const FRayTracingMeshCommand * InRayTracingMeshCommand,const FRHIRayTracingGeometry * InRayTracingGeometry,uint32 InSBTRecordIndex,ERayTracingLocalShaderBindingType InBindingType,bool bInHidden)
```

AST · строки 188–196

```
194 Инициализирует — : FRayTracingShaderBindingData(InRayTracingMeshCommand, InRayTracingGeometry, InRayTracingGeometry->GetInitializer().bAllowUpdate, InSBTRecordIndex, InBindingType, bInHidden)
195 Пустое тело функции.
```

<a id="sym-1548956"></a>

## FRayTracingShaderBindingData::FRayTracingShaderBindingData

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 198 · function

```
FRayTracingShaderBindingData::FRayTracingShaderBindingData(uint32 InRayTracingMeshCommandIndex,const FRHIRayTracingGeometry * InRayTracingGeometry,bool bInDynamicRayTracingGeometry,uint32 InSBTRecordIndex,ERayTracingLocalShaderBindingType InBindingType,bool bInHidden)
```

AST · строки 198–213

```
205 Инициализирует — : RayTracingMeshCommand(nullptr) , RayTracingGeometry(InRayTracingGeometry) , RayTracingMeshCommandIndex(InRayTracingMeshCommandIndex) , SBTRecordIndex(InSBTRecordIndex) , BindingType(InBindingType) , bHidden(bInHidden) , bDynamicRayTracingGeometry(bInDynamicRayTracingGeometry)
212 Пустое тело функции.
```

<a id="sym-1548957"></a>

## FRayTracingShaderBindingData::FRayTracingShaderBindingData

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 216 · function

```
FRayTracingShaderBindingData::FRayTracingShaderBindingData(uint32 InRayTracingMeshCommandIndex,const FRHIRayTracingGeometry * InRayTracingGeometry,uint32 InSBTRecordIndex,ERayTracingLocalShaderBindingType InBindingType,bool bInHidden)
```

AST · строки 216–224

```
222 Инициализирует — : FRayTracingShaderBindingData(InRayTracingMeshCommandIndex, InRayTracingGeometry, InRayTracingGeometry->GetInitializer().bAllowUpdate, InSBTRecordIndex, InBindingType, bInHidden)
223 Пустое тело функции.
```

<a id="sym-1548958"></a>

## FRayTracingShaderBindingData::GetRayTracingMeshCommand

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 226 · function

```
const FRayTracingMeshCommand & FRayTracingShaderBindingData::GetRayTracingMeshCommand(const FRayTracingMeshCommandStorage & Storage) const
```

Границы Ctags · строки 226–229

```
228 Возвращает RayTracingMeshCommand ? *RayTracingMeshCommand : Storage[RayTracingMeshCommandIndex]
```

<a id="sym-1548959"></a>

## FRayTracingShaderBindingData::FRayTracingShaderBindingData

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 240 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRayTracingShaderBindingData::FRayTracingShaderBindingData(const FRayTracingShaderBindingData &)
```

Явное объявление · строки 240–240

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548960"></a>

## FRayTracingShaderBindingData::operator =

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 241 · prototype

```
FRayTracingShaderBindingData & FRayTracingShaderBindingData::operator =(const FRayTracingShaderBindingData &)
```

Явное объявление · строки 241–241

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1548961"></a>

## FRayTracingShaderBindingData::FRayTracingShaderBindingData

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 242 · prototype

```
FRayTracingShaderBindingData::FRayTracingShaderBindingData(FRayTracingShaderBindingData &&)
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548962"></a>

## FRayTracingShaderBindingData::operator =

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 243 · prototype

```
FRayTracingShaderBindingData & FRayTracingShaderBindingData::operator =(FRayTracingShaderBindingData &&)
```

Явное объявление · строки 243–243

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1548963"></a>

## FRayTracingMeshCommandContext::~FRayTracingMeshCommandContext

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 260 · prototype

```
FRayTracingMeshCommandContext::~FRayTracingMeshCommandContext()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1548964"></a>

## FRayTracingMeshCommandContext::AddCommand

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 262 · prototype

```
FRayTracingMeshCommand & FRayTracingMeshCommandContext::AddCommand(const FRayTracingMeshCommand & Initializer)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548965"></a>

## FRayTracingMeshCommandContext::FinalizeCommand

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 264 · prototype

```
void FRayTracingMeshCommandContext::FinalizeCommand(FRayTracingMeshCommand & RayTracingMeshCommand)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1548966"></a>

## FCachedRayTracingMeshCommandContext::FCachedRayTracingMeshCommandContext

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 277 · function

```
FCachedRayTracingMeshCommandContext::FCachedRayTracingMeshCommandContext(T & InDrawListStorage)
```

AST · строки 277–277

```
277 Инициализирует — : DrawListStorage(InDrawListStorage)
277 Пустое тело функции.
```

<a id="sym-1548967"></a>

## FCachedRayTracingMeshCommandContext::AddCommand

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 279 · function

```
FRayTracingMeshCommand & FCachedRayTracingMeshCommandContext::AddCommand(const FRayTracingMeshCommand & Initializer)
```

Границы Ctags · строки 279–283

```
281 Записывает в CommandIndex значение DrawListStorage.Add(Initializer)
282 Возвращает DrawListStorage[CommandIndex]
```

<a id="sym-1548968"></a>

## FCachedRayTracingMeshCommandContext::FinalizeCommand

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 285 · function

```
void FCachedRayTracingMeshCommandContext::FinalizeCommand(FRayTracingMeshCommand & RayTracingMeshCommand)
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1548969"></a>

## FDynamicRayTracingMeshCommandContext::FDynamicRayTracingMeshCommandContext

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 296 · function

```
FDynamicRayTracingMeshCommandContext::FDynamicRayTracingMeshCommandContext(FDynamicRayTracingMeshCommandStorage & InDynamicCommandStorage,FRayTracingShaderBindingDataOneFrameArray & InShaderBindings,const FRHIRayTracingGeometry * InRayTracingGeometry,uint32 InGeometrySegmentIndex,bool bInDynamicRayTracingGeometry,FRayTracingSBTAllocation * InSBTAllocation)
```

AST · строки 296–311

```
305 Инициализирует — : DynamicCommandStorage(InDynamicCommandStorage) , ShaderBindings(InShaderBindings) , RayTracingGeometry(InRayTracingGeometry) , GeometrySegmentIndex(InGeometrySegmentIndex) , bDynamicRayTracingGeometry(bInDynamicRayTracingGeometry) , SBTAllocation(InSBTAllocation)
311 Пустое тело функции.
```

<a id="sym-1548970"></a>

## FDynamicRayTracingMeshCommandContext::FDynamicRayTracingMeshCommandContext

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 314 · function

```
FDynamicRayTracingMeshCommandContext::FDynamicRayTracingMeshCommandContext(FDynamicRayTracingMeshCommandStorage & InDynamicCommandStorage,FRayTracingShaderBindingDataOneFrameArray & InShaderBindings,const FRHIRayTracingGeometry * InRayTracingGeometry,uint32 InGeometrySegmentIndex,FRayTracingSBTAllocation * InSBTAllocation)
```

AST · строки 314–323

```
321 Инициализирует — : FDynamicRayTracingMeshCommandContext(InDynamicCommandStorage, InShaderBindings, InRayTracingGeometry, InGeometrySegmentIndex, InRayTracingGeometry->GetInitializer().bAllowUpdate, InSBTAllocation)
322 Пустое тело функции.
```

<a id="sym-1548971"></a>

## FDynamicRayTracingMeshCommandContext::AddCommand

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 325 · function

```
FRayTracingMeshCommand & FDynamicRayTracingMeshCommandContext::AddCommand(const FRayTracingMeshCommand & Initializer)
```

Границы Ctags · строки 325–331

```
327 Объявляет — const int32 Index = DynamicCommandStorage.AddElement(Initializer);
328 Объявляет — FRayTracingMeshCommand& NewCommand = DynamicCommandStorage[Index];
329 Записывает в NewCommand.GeometrySegmentIndex значение GeometrySegmentIndex
330 Возвращает NewCommand
```

<a id="sym-1548972"></a>

## FDynamicRayTracingMeshCommandContext::FinalizeCommand

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 333 · prototype

```
void FDynamicRayTracingMeshCommandContext::FinalizeCommand(FRayTracingMeshCommand & RayTracingMeshCommand)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539643)

<a id="sym-1548973"></a>

## FRayTracingShaderCommand::SetRayTracingShaderBindings

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 355 · prototype

```
void FRayTracingShaderCommand::SetRayTracingShaderBindings(FRayTracingLocalShaderBindingWriter * BindingWriter,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,FRHIUniformBuffer * SceneUniformBuffer,FRHIUniformBuffer * NaniteUniformBuffer,uint32 ShaderIndexInPipeline,uint32 ShaderSlot) const
```

[Разбор связанной реализации](symbols-1540.md#sym-1539648)

<a id="sym-1548974"></a>

## FRayTracingShaderCommand::SetShader

Source/Runtime/Renderer/Public/RayTracingMeshDrawCommands.h, строка 364 · prototype

```
void FRayTracingShaderCommand::SetShader(const TShaderRef<FShader> & Shader)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539649)

Комментарий исходника

```
Sets ray tracing shader on the command and allocates room for the shader bindings.
```

<a id="sym-1548975"></a>

## RayTracing::GetShaderBindingLayout

Source/Runtime/Renderer/Public/RayTracingShaderBindingLayout.h, строка 18 · prototype

```
const FShaderBindingLayout * RayTracing::GetShaderBindingLayout(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539199)

Комментарий исходника

```
Get shader resource table desc used for all raytracing shaders which is shared between all shaders in the RTPSO
```

<a id="sym-1548976"></a>

## RayTracing::BindStaticUniformBufferBindings

Source/Runtime/Renderer/Public/RayTracingShaderBindingLayout.h, строка 21 · prototype

```
TOptional<FScopedUniformBufferStaticBindings> RayTracing::BindStaticUniformBufferBindings(const FViewInfo & View,FRHIUniformBuffer * SceneUniformBuffer,FRHIUniformBuffer * NaniteRayTracingUniformBuffer,FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539200)

Комментарий исходника

```
Setup the runtime static uniform buffer bindings on the command list if enabled
```

<a id="sym-1548977"></a>

## RectLightAtlas::FAtlasTextureInvalidationScope::FAtlasTextureInvalidationScope

Source/Runtime/Renderer/Public/RectLightTexture.h, строка 16 · prototype

```
RectLightAtlas::FAtlasTextureInvalidationScope::FAtlasTextureInvalidationScope(const UTexture * In)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540009)

<a id="sym-1548978"></a>

## RectLightAtlas::FAtlasTextureInvalidationScope::~FAtlasTextureInvalidationScope

Source/Runtime/Renderer/Public/RectLightTexture.h, строка 17 · prototype

```
RectLightAtlas::FAtlasTextureInvalidationScope::~FAtlasTextureInvalidationScope()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540010)

<a id="sym-1548979"></a>

## RectLightAtlas::FAtlasTextureInvalidationScope::FAtlasTextureInvalidationScope

Source/Runtime/Renderer/Public/RectLightTexture.h, строка 18 · prototype

```
RectLightAtlas::FAtlasTextureInvalidationScope::FAtlasTextureInvalidationScope(const FAtlasTextureInvalidationScope &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1548980"></a>

## RectLightAtlas::FAtlasTextureInvalidationScope::operator =

Source/Runtime/Renderer/Public/RectLightTexture.h, строка 19 · prototype

```
FAtlasTextureInvalidationScope & RectLightAtlas::FAtlasTextureInvalidationScope::operator =(const FAtlasTextureInvalidationScope &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1548981"></a>

## FRenderTargetWriteMask::Decode

Source/Runtime/Renderer/Public/RendererUtils.h, строка 27 · prototype

```
void FRenderTargetWriteMask::Decode(FRHICommandListImmediate & RHICmdList,FGlobalShaderMap * ShaderMap,TArrayView<IPooledRenderTarget * const> InRenderTargets,TRefCountPtr<IPooledRenderTarget> & OutRTWriteMask,ETextureCreateFlags RTWriteMaskFastVRamConfig,const TCHAR * RTWriteMaskDebugName)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540841)

<a id="sym-1548982"></a>

## FRenderTargetWriteMask::Decode

Source/Runtime/Renderer/Public/RendererUtils.h, строка 35 · prototype

```
void FRenderTargetWriteMask::Decode(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,TArrayView<FRDGTextureRef const> InRenderTargets,FRDGTextureRef & OutRTWriteMask,ETextureCreateFlags RTWriteMaskFastVRamConfig,const TCHAR * RTWriteMaskDebugName)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540842)

<a id="sym-1548983"></a>

## FDepthBounds::CalculateNearFarDepthExcludingSky

Source/Runtime/Renderer/Public/RendererUtils.h, строка 54 · prototype

```
FDepthBoundsValues FDepthBounds::CalculateNearFarDepthExcludingSky()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540844)

<a id="sym-1548984"></a>

## Substrate::GetPublicGlobalUniformBuffer

Source/Runtime/Renderer/Public/RendererUtils.h, строка 63 · prototype

```
TRDGUniformBufferRef<FSubstratePublicGlobalUniformParameters> Substrate::GetPublicGlobalUniformBuffer(FRDGBuilder & GraphBuilder,FScene & Scene)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540845)

<a id="sym-1548985"></a>

## Substrate::GetPublicGlobalUniformBuffer

Source/Runtime/Renderer/Public/RendererUtils.h, строка 65 · prototype

```
TRDGUniformBufferRef<FSubstratePublicGlobalUniformParameters> Substrate::GetPublicGlobalUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540846)

<a id="sym-1548986"></a>

## Nanite::GetPublicGlobalRayTracingUniformBuffer

Source/Runtime/Renderer/Public/RendererUtils.h, строка 73 · prototype

```
TRDGUniformBufferRef<FNaniteRayTracingUniformParameters> Nanite::GetPublicGlobalRayTracingUniformBuffer()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540847)

<a id="sym-1548987"></a>

## CopySceneCaptureComponentToTarget

Source/Runtime/Renderer/Public/SceneCaptureRendering.h, строка 17 · prototype

```
void CopySceneCaptureComponentToTarget(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef ViewFamilyTexture,FRDGTextureRef ViewFamilyDepthTexture,const FSceneViewFamily & ViewFamily,const TArray<const FViewInfo * > & Views)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540876)

<a id="sym-1548988"></a>

## CopySceneCaptureComponentToTarget

Source/Runtime/Renderer/Public/SceneCaptureRendering.h, строка 25 · prototype

```
void CopySceneCaptureComponentToTarget(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef ViewFamilyTexture,FRDGTextureRef ViewFamilyDepthTexture,const FSceneViewFamily & ViewFamily,TConstArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540875)

<a id="sym-1548989"></a>

## CopySceneCaptureComponentToTarget

Source/Runtime/Renderer/Public/SceneCaptureRendering.h, строка 33 · prototype

```
void CopySceneCaptureComponentToTarget(FRDGBuilder & GraphBuilder,FRDGTextureRef ViewFamilyTexture,FRDGTextureRef ViewFamilyDepthTexture,const FSceneViewFamily & ViewFamily,TConstStridedView<FSceneView> Views)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540878)

<a id="sym-1548990"></a>

## CopySceneCaptureComponentToTarget

Source/Runtime/Renderer/Public/SceneCaptureRendering.h, строка 41 · prototype

```
void CopySceneCaptureComponentToTarget(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef ViewFamilyTexture,const FSceneViewFamily & ViewFamily,const TArray<const FViewInfo * > & Views)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540879)

<a id="sym-1548991"></a>

## CopySceneCaptureComponentToTarget

Source/Runtime/Renderer/Public/SceneCaptureRendering.h, строка 48 · prototype

```
void CopySceneCaptureComponentToTarget(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef ViewFamilyTexture,const FSceneViewFamily & ViewFamily,TConstArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540880)

<a id="sym-1548992"></a>

## CopySceneCaptureComponentToTarget

Source/Runtime/Renderer/Public/SceneCaptureRendering.h, строка 55 · prototype

```
void CopySceneCaptureComponentToTarget(FRDGBuilder & GraphBuilder,FRDGTextureRef ViewFamilyTexture,const FSceneViewFamily & ViewFamily,TConstStridedView<FSceneView> Views)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540881)

<a id="sym-1548993"></a>

## GetSceneTexture

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 42 · prototype

```
FRDGTextureRef GetSceneTexture(const FSceneTextures & SceneTextures,ESceneTexture InSceneTexture)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542718)

<a id="sym-1548994"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 62 · prototype

```
ENUM_CLASS_FLAGS(ESceneTextureSetupMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548995"></a>

## SetupSceneTextureUniformParameters

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 65 · prototype

```
void SetupSceneTextureUniformParameters(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,ERHIFeatureLevel::Type FeatureLevel,ESceneTextureSetupMode SetupMode,FSceneTextureUniformParameters & OutParameters)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542719)

Комментарий исходника

```
Fills the shader parameter struct.
```

<a id="sym-1548996"></a>

## CreateSceneTextureUniformBuffer

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 73 · prototype

```
TRDGUniformBufferRef<FSceneTextureUniformParameters> CreateSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,ERHIFeatureLevel::Type FeatureLevel,ESceneTextureSetupMode SetupMode=ESceneTextureSetupMode::All)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542720)

Комментарий исходника

```
Returns RDG scene texture uniform buffer.
```

<a id="sym-1548997"></a>

## CreateSceneTextureUniformBuffer

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 80 · prototype

```
TRDGUniformBufferRef<FSceneTextureUniformParameters> CreateSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneView & View,ESceneTextureSetupMode SetupMode=ESceneTextureSetupMode::All)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542721)

Комментарий исходника

```
Returns RDG scene texture uniform buffer for a specified View.
```

<a id="sym-1548998"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 100 · prototype

```
ENUM_CLASS_FLAGS(EMobileSceneTextureSetupMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1548999"></a>

## SetupMobileSceneTextureUniformParameters

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 103 · prototype

```
void SetupMobileSceneTextureUniformParameters(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,EMobileSceneTextureSetupMode SetupMode,FMobileSceneTextureUniformParameters & SceneTextureParameters)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542723)

Комментарий исходника

```
Fills the scene texture uniform buffer struct.
```

<a id="sym-1549000"></a>

## CreateMobileSceneTextureUniformBuffer

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 110 · prototype

```
TRDGUniformBufferRef<FMobileSceneTextureUniformParameters> CreateMobileSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,EMobileSceneTextureSetupMode SetupMode=EMobileSceneTextureSetupMode::All)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542724)

Комментарий исходника

```
Creates the RDG mobile scene texture uniform buffer.
```


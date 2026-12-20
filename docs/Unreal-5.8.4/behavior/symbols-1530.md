# Записи 1529001–1530000

[По модулям](README.md) · [Предыдущий том](symbols-1529.md) · [Следующий том](symbols-1531.md)

<a id="sym-1529001"></a>

## ShouldRenderDistanceFieldAO

Source/Runtime/Renderer/Private/DistanceFieldLightingShared.h, строка 159 · prototype

```
bool ShouldRenderDistanceFieldAO(TConstArrayView<FViewInfo> Views,const FEngineShowFlags & EngineShowFlags,bool bAnyViewHasGIMethodSupportingDFAO)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528937)

<a id="sym-1529002"></a>

## SupportsDistanceFieldAO

Source/Runtime/Renderer/Private/DistanceFieldLightingShared.h, строка 161 · prototype

```
bool SupportsDistanceFieldAO(ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528927)

<a id="sym-1529003"></a>

## ShouldRenderDistanceFieldLighting

Source/Runtime/Renderer/Private/DistanceFieldLightingShared.h, строка 163 · prototype

```
bool ShouldRenderDistanceFieldLighting(const FDistanceFieldSceneData & SceneData,TConstArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528934)

<a id="sym-1529004"></a>

## FCullObjectsForViewCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 42 · prototype

```
FCullObjectsForViewCS::DECLARE_GLOBAL_SHADER(FCullObjectsForViewCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529005"></a>

## FCullObjectsForViewCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 43 · prototype

```
FCullObjectsForViewCS::SHADER_USE_PARAMETER_STRUCT(FCullObjectsForViewCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529006"></a>

## FCullObjectsForViewCS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 47 · function

```
FParameters, FCullObjectsForViewCS::SHADER_PARAMETER_STRUCT_INCLUDE(FDistanceFieldCulledObjectBufferParameters,CulledObjectBufferParameters)
```

Возвращает результат ShouldCompileDistanceFieldAOShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–61

```
60 Возвращает ShouldCompileDistanceFieldAOShaders(Parameters.Platform)
```

<a id="sym-1529007"></a>

## FCullObjectsForViewCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 63 · function

```
void FCullObjectsForViewCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 63–67

```
65 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters,OutEnvironment)
66 Вызывает OutEnvironment.SetDefine(TEXT("UPDATEOBJECTS_THREADGROUP_SIZE"), UpdateObjectsGroupSize)
```

<a id="sym-1529008"></a>

## CullObjectsToView

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 72 · function

```
void CullObjectsToView(FRDGBuilder & GraphBuilder,const FScene & Scene,const FViewInfo & View,const FDistanceFieldAOParameters & Parameters,FDistanceFieldCulledObjectBufferParameters & CulledObjectBufferParameters)
```

AST · строки 72–107

```
74 Вызывает AddClearUAVPass(GraphBuilder, CulledObjectBufferParameters.RWObjectIndirectArguments, 0)
77 Объявляет — const int32 NumObjectsInBuffer = Scene.DistanceFieldSceneData.NumObjectsInBuffer;
79 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FCullObjectsForViewCS::FParameters>();
81 Записывает в PassParameters->CulledObjectBufferParameters значение CulledObjectBufferParameters
82 Записывает в PassParameters->ObjectBufferParameters значение DistanceField::SetupObjectBufferParameters(GraphBuilder, Scene.DistanceFieldSceneData)
84 Записывает в PassParameters->View значение View.ViewUniformBuffer
85 Записывает в PassParameters->NumConvexHullPlanes значение View.ViewFrustum.Planes.Num()
87 Цикл — for (int32 i = 0; i < View.ViewFrustum.Planes.Num(); i++)
89   Объявляет — const FPlane4f Plane(View.ViewFrustum.Planes[i].TranslateBy(View.ViewMatrices.GetPreViewTranslation()));
90   Записывает в PassParameters->ViewFrustumConvexHull[i] значение FVector4f(FVector3f(Plane), Plane.W)
93 Записывает в PassParameters->ObjectBoundingGeometryIndexCount значение StencilingGeometry::GLowPolyStencilSphereIndexBuffer.GetIndexCount()
94 Записывает в PassParameters->AOObjectMaxDistance значение Parameters.ObjectMaxOcclusionDistance
95 Записывает в PassParameters->AOMaxViewDistance значение GetMaxAOViewDistance()
97 Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FCullObjectsForViewCS>();
98 Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCountWrapped(NumObjectsInBuffer, UpdateObjectsGroupSize);
100 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ObjectFrustumCulling"), ComputeShader, PassParameters, GroupCount)
```

<a id="sym-1529009"></a>

## FBuildTileConesCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 113 · prototype

```
FBuildTileConesCS::DECLARE_GLOBAL_SHADER(FBuildTileConesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529010"></a>

## FBuildTileConesCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 114 · prototype

```
FBuildTileConesCS::SHADER_USE_PARAMETER_STRUCT(FBuildTileConesCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529011"></a>

## FBuildTileConesCS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 117 · function

```
FParameters, FBuildTileConesCS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Возвращает результат ShouldCompileDistanceFieldAOShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–131

```
130 Возвращает ShouldCompileDistanceFieldAOShaders(Parameters.Platform)
```

<a id="sym-1529012"></a>

## FBuildTileConesCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 133 · function

```
void FBuildTileConesCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 133–142

```
135 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters,OutEnvironment)
136 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), GDistanceFieldAOTileSizeX)
137 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEY"), GDistanceFieldAOTileSizeY)
138 Вызывает OutEnvironment.SetDefine(TEXT("DOWNSAMPLE_FACTOR"), GAODownsampleFactor)
141 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_StandardOptimization)
```

<a id="sym-1529013"></a>

## FObjectCullVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 151 · prototype

```
FObjectCullVS::DECLARE_GLOBAL_SHADER(FObjectCullVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529014"></a>

## FObjectCullVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 152 · prototype

```
FObjectCullVS::SHADER_USE_PARAMETER_STRUCT(FObjectCullVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529015"></a>

## FObjectCullVS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 155 · function

```
FParameters, FObjectCullVS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Возвращает результат ShouldCompileDistanceFieldAOShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 155–166

```
165 Возвращает ShouldCompileDistanceFieldAOShaders(Parameters.Platform)
```

<a id="sym-1529016"></a>

## FObjectCullPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 174 · prototype

```
FObjectCullPS::DECLARE_GLOBAL_SHADER(FObjectCullPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529017"></a>

## FObjectCullPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 175 · prototype

```
FObjectCullPS::SHADER_USE_PARAMETER_STRUCT(FObjectCullPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529018"></a>

## FObjectCullPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 190 · function

```
bool FObjectCullPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldAOShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает ShouldCompileDistanceFieldAOShaders(Parameters.Platform)
```

<a id="sym-1529019"></a>

## FObjectCullPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 195 · function

```
void FObjectCullPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 195–201

```
197 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
198 Вызывает TileIntersectionModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
200 Вызывает OutEnvironment.SetDefine(TEXT("DOWNSAMPLE_FACTOR"), GAODownsampleFactor)
```

<a id="sym-1529020"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 207 · prototype

```
FObjectCullParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FObjectCullVS::FParameters,VS)
```

[Одноимённые определения макроса](macros.md#macro-1789)

<a id="sym-1529021"></a>

## FComputeCulledTilesStartOffsetCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 219 · prototype

```
FComputeCulledTilesStartOffsetCS::DECLARE_GLOBAL_SHADER(FComputeCulledTilesStartOffsetCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529022"></a>

## FComputeCulledTilesStartOffsetCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 220 · prototype

```
FComputeCulledTilesStartOffsetCS::SHADER_USE_PARAMETER_STRUCT(FComputeCulledTilesStartOffsetCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529023"></a>

## FComputeCulledTilesStartOffsetCS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 225 · function

```
FParameters, FComputeCulledTilesStartOffsetCS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Возвращает результат ShouldCompileDistanceFieldAOShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 225–235

```
234 Возвращает ShouldCompileDistanceFieldAOShaders(Parameters.Platform)
```

<a id="sym-1529024"></a>

## FComputeCulledTilesStartOffsetCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 237 · function

```
void FComputeCulledTilesStartOffsetCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 237–243

```
239 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters,OutEnvironment)
240 Вызывает TileIntersectionModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
242 Вызывает OutEnvironment.SetDefine(TEXT("COMPUTE_START_OFFSET_GROUP_SIZE"), ComputeStartOffsetGroupSize)
```

<a id="sym-1529025"></a>

## ScatterTilesToObjects

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 248 · function

```
void ScatterTilesToObjects(FRDGBuilder & GraphBuilder,bool bCountingPass,const FViewInfo & View,const FDistanceFieldSceneData & DistanceFieldSceneData,FIntPoint TileListGroupSize,const FDistanceFieldAOParameters & Parameters,FRDGBufferRef ObjectIndirectArguments,const FDistanceFieldCulledObjectBufferParameters & CulledObjectBufferParameters,const FTileIntersectionParameters & TileIntersectionParameters,const FSceneTextures & SceneTextures)
```

AST · строки 248–336

```
260 Объявляет — FDistanceFieldObjectBufferParameters DistanceFieldObjectBuffers = DistanceField::SetupObjectBufferParameters(GraphBuilder, DistanceFieldSceneData);
262 Объявляет — FObjectCullPS::FPermutationDomain PermutationVector;
263 Вызывает PermutationVector.Set<FObjectCullPS::FCountingPass>(bCountingPass)
265 Объявляет — auto VertexShader = View.ShaderMap->GetShader<FObjectCullVS>();
266 Объявляет — auto PixelShader = View.ShaderMap->GetShader<FObjectCullPS>(PermutationVector);
268 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FObjectCullParameters>();
269 Записывает в PassParameters->VS.View значение GetShaderBinding(View.ViewUniformBuffer)
270 Записывает в PassParameters->VS.DistanceFieldObjectBuffers значение DistanceFieldObjectBuffers
271 Записывает в PassParameters->VS.DistanceFieldCulledObjectBuffers значение CulledObjectBufferParameters
272 Записывает в PassParameters->VS.DistanceFieldAtlas значение DistanceField::SetupAtlasParameters(GraphBuilder, DistanceFieldSceneData)
273 Записывает в PassParameters->VS.AOParameters значение DistanceField::SetupAOShaderParameters(Parameters)
276 Объявляет — const int32 NumRings = StencilingGeometry::GLowPolyStencilSphereVertexBuffer.GetNumRings();
277 Объявляет — const float RadiansPerRingSegment = PI / (float)NumRings;
280 Записывает в PassParameters->VS.ConservativeRadiusScale значение 1.0f / FMath::Cos(RadiansPerRingSegment)
283 Записывает в PassParameters->PS.View значение GetShaderBinding(View.ViewUniformBuffer)
284 Записывает в PassParameters->PS.TileIntersectionParameters значение TileIntersectionParameters
285 Записывает в PassParameters->PS.DistanceFieldObjectBuffers значение DistanceFieldObjectBuffers
286 Записывает в PassParameters->PS.DistanceFieldCulledObjectBuffers значение CulledObjectBufferParameters
287 Записывает в PassParameters->PS.DistanceFieldAtlas значение DistanceField::SetupAtlasParameters(GraphBuilder, DistanceFieldSceneData)
288 Записывает в PassParameters->PS.AOParameters значение DistanceField::SetupAOShaderParameters(Parameters)
289 Записывает в PassParameters->PS.NumGroups значение FVector2f(TileListGroupSize.X, TileListGroupSize.Y)
291 Записывает в PassParameters->SceneTextures значение SceneTextures.GetSceneTextureShaderParameters(View.FeatureLevel)
292 Записывает в PassParameters->ObjectIndirectArguments значение ObjectIndirectArguments
294 Если (GRHIRequiresRenderTargetForPixelShaderUAVs)
296   Объявляет — FRDGTextureDesc DummyDesc = FRDGTextureDesc::Create2D(TileListGroupSize, PF_B8G8R8A8, FClearValueBinding::Black, TexCreate_RenderTargetable);
297   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(GraphBuilder.CreateTexture(DummyDesc, TEXT("Dummy")), ERenderTargetLoadAction::ENoAction)
300 Вызывает ClearUnusedGraphResources(VertexShader, &PassParameters->VS)
301 Вызывает ClearUnusedGraphResources(PixelShader, &PassParameters->PS)
303 Вызывает GraphBuilder.AddPass( bCountingPass ? RDG_EVENT_NAME("CountTileObjectIntersections") : RDG_EVENT_NAME("CullTilesToObjects"), PassParameters, ERDGPassFlags::Raster, [PassParameters, VertexShader, PixelShader, &View, TileListGroupSize, ObjectIndirectArguments](FRDGAsyncTask, FRHICommandList& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); RHICmdList.SetViewport(0, 0, 0.0f, TileListGroupSize.X, TileListGroupSize.Y, 1.0f); // Render backfaces since camera may intersect GraphicsPSOInit.RasterizerState = View.bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector4(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS); RHICmdList.SetStreamSource(0, StencilingGeometry::GLowPolyStencilSphereVertexBuffer.VertexBufferRHI, 0); RHICmdList.DrawIndexedPrimitiveIndirect( StencilingGeometry::GLowPolyStencilSphereIndexBuffer.IndexBufferRHI, ObjectIndirectArguments->GetIndirectRHICallBuffer(), 0); })
```

<a id="sym-1529026"></a>

## ScatterTilesToObjects::__anonc7798bad0102

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 308 · function

```
ScatterTilesToObjects::__anonc7798bad0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 308–335

```
307 Захват лямбды — [PassParameters, VertexShader, PixelShader, &View, TileListGroupSize, ObjectIndirectArguments]
309 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
310 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
312 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, TileListGroupSize.X, TileListGroupSize.Y, 1.0f)
315 Записывает в GraphicsPSOInit.RasterizerState значение View.bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI()
316 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
317 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
318 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
320 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
321 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
322 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
324 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
326 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
327 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
329 Вызывает RHICmdList.SetStreamSource(0, StencilingGeometry::GLowPolyStencilSphereVertexBuffer.VertexBufferRHI, 0)
331 Вызывает RHICmdList.DrawIndexedPrimitiveIndirect( StencilingGeometry::GLowPolyStencilSphereIndexBuffer.IndexBufferRHI, ObjectIndirectArguments->GetIndirectRHICallBuffer(), 0)
```

<a id="sym-1529027"></a>

## GetTileListGroupSizeForView

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 338 · function

```
FIntPoint GetTileListGroupSizeForView(const FViewInfo & View)
```

AST · строки 338–344

```
340 Объявляет — const FIntPoint AOViewSize = View.ViewRect.Size() / GAODownsampleFactor;
341 Возвращает FIntPoint( FMath::DivideAndRoundUp(FMath::Max(AOViewSize.X, 1), GDistanceFieldAOTileSizeX), FMath::DivideAndRoundUp(FMath::Max(AOViewSize.Y, 1), GDistanceFieldAOTileSizeY))
```

<a id="sym-1529028"></a>

## BuildTileObjectLists

Source/Runtime/Renderer/Private/DistanceFieldObjectCulling.cpp, строка 346 · function

```
void BuildTileObjectLists(FRDGBuilder & GraphBuilder,const FScene & Scene,const FViewInfo & View,const FSceneTextures & SceneTextures,FRDGBufferRef ObjectIndirectArguments,const FDistanceFieldCulledObjectBufferParameters & CulledObjectBufferParameters,FTileIntersectionParameters TileIntersectionParameters,FRDGTextureRef DistanceFieldNormal,const FDistanceFieldAOParameters & Parameters)
```

AST · строки 346–413

```
357 Вызывает ensure(GAOScatterTileCulling)
359 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "BuildTileList")
360 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
362 Объявляет — const FIntPoint TileListGroupSize = GetTileListGroupSizeForView(View);
365 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FBuildTileConesCS::FParameters>();
366 Записывает в PassParameters->View значение View.ViewUniformBuffer
367 Записывает в PassParameters->RWTileConeAxisAndCos значение TileIntersectionParameters.RWTileConeAxisAndCos
368 Записывает в PassParameters->RWTileConeDepthRanges значение TileIntersectionParameters.RWTileConeDepthRanges
369 Записывает в PassParameters->SceneTextures значение SceneTextures.GetSceneTextureShaderParameters(View.FeatureLevel)
370 Записывает в PassParameters->DistanceFieldNormalTexture значение DistanceFieldNormal
371 Записывает в PassParameters->DistanceFieldNormalSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
372 Записывает в PassParameters->AOParameters значение DistanceField::SetupAOShaderParameters(Parameters)
373 Записывает в PassParameters->NumGroups значение FVector2f(TileListGroupSize.X, TileListGroupSize.Y)
375 Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FBuildTileConesCS>();
377 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("BuildTileCones"), ComputeShader, PassParameters, FIntVector(TileListGroupSize.X, TileListGroupSize.Y, 1))
381 Вызывает AddClearUAVPass(GraphBuilder, TileIntersectionParameters.RWNumCulledTilesArray, 0)
384 Вызывает AddClearUAVPass(GraphBuilder, TileIntersectionParameters.RWObjectTilesIndirectArguments, 0)
387 Вызывает ScatterTilesToObjects(GraphBuilder, true, View, Scene.DistanceFieldSceneData, TileListGroupSize, Parameters, ObjectIndirectArguments, CulledObjectBufferParameters, TileIntersectionParameters, SceneTextures)
390 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FComputeCulledTilesStartOffsetCS::FParameters>();
391 Записывает в PassParameters->View значение View.ViewUniformBuffer
392 Записывает в PassParameters->TileIntersectionParameters значение TileIntersectionParameters
393 Записывает в PassParameters->DistanceFieldCulledObjectBuffers значение CulledObjectBufferParameters
394 Записывает в PassParameters->DistanceFieldAtlas значение DistanceField::SetupAtlasParameters(GraphBuilder, Scene.DistanceFieldSceneData)
395 Записывает в PassParameters->SceneTextures значение SceneTextures.GetSceneTextureShaderParameters(View.FeatureLevel)
397 Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FComputeCulledTilesStartOffsetCS>();
398 Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCountWrapped(Scene.DistanceFieldSceneData.NumObjectsInBuffer, ComputeStartOffsetGroupSize);
400 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ComputeStartOffsets"), ComputeShader, PassParameters, GroupCount)
409 Вызывает AddClearUAVPass(GraphBuilder, TileIntersectionParameters.RWNumCulledTilesArray, 0)
412 Вызывает ScatterTilesToObjects(GraphBuilder, false, View, Scene.DistanceFieldSceneData, TileListGroupSize, Parameters, ObjectIndirectArguments, CulledObjectBufferParameters, TileIntersectionParameters, SceneTextures)
```

<a id="sym-1529029"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 29 · prototype

```
DECLARE_GPU_STAT(DistanceFields)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1529030"></a>

## __anonde188f1c0102

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 55 · function

```
__anonde188f1c0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — []
56 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1529031"></a>

## __anonde188f1c0202

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 67 · function

```
__anonde188f1c0202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — []
68 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1529032"></a>

## LLM_DEFINE_TAG

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 78 · prototype

```
LLM_DEFINE_TAG(DistanceFields,NAME_None,NAME_None,GET_STATFNAME (STAT_DistanceFieldsLLM),GET_STATFNAME (STAT_DistanceFieldsSummaryLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1529033"></a>

## DistanceField::SetupObjectBufferParameters

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 81 · function

```
FDistanceFieldObjectBufferParameters DistanceField::SetupObjectBufferParameters(FRDGBuilder & GraphBuilder,const FDistanceFieldSceneData & DistanceFieldSceneData)
```

AST · строки 81–113

```
83 Объявляет — FDistanceFieldObjectBufferParameters ObjectBufferParameters;
85 Записывает в ObjectBufferParameters.NumSceneObjects значение DistanceFieldSceneData.NumObjectsInBuffer
86 Записывает в ObjectBufferParameters.NumSceneHeightfieldObjects значение DistanceFieldSceneData.HeightFieldObjectBuffers ? DistanceFieldSceneData.HeightfieldPrimitives.Num() : 0
88 Если (ObjectBufferParameters.NumSceneObjects > 0)
90   Вызывает check(DistanceFieldSceneData.GetCurrentObjectBuffers())
91   Записывает в ObjectBufferParameters.SceneObjectBounds значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(DistanceFieldSceneData.GetCurrentObjectBuffers()->Bounds))
92   Записывает в ObjectBufferParameters.SceneObjectData значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(DistanceFieldSceneData.GetCurrentObjectBuffers()->Data))
94 Иначе
96   Записывает в ObjectBufferParameters.SceneObjectBounds значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f)))
97   Записывает в ObjectBufferParameters.SceneObjectData значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f)))
100 Если (ObjectBufferParameters.NumSceneHeightfieldObjects > 0)
102   Вызывает check(DistanceFieldSceneData.GetHeightFieldObjectBuffers())
103   Записывает в ObjectBufferParameters.SceneHeightfieldObjectBounds значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(DistanceFieldSceneData.GetHeightFieldObjectBuffers()->Bounds))
104   Записывает в ObjectBufferParameters.SceneHeightfieldObjectData значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(DistanceFieldSceneData.GetHeightFieldObjectBuffers()->Data))
106 Иначе
108   Записывает в ObjectBufferParameters.SceneHeightfieldObjectBounds значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f)))
109   Записывает в ObjectBufferParameters.SceneHeightfieldObjectData значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f)))
112 Возвращает ObjectBufferParameters
```

<a id="sym-1529034"></a>

## DistanceField::SetupAtlasParameters

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 115 · function

```
FDistanceFieldAtlasParameters DistanceField::SetupAtlasParameters(FRDGBuilder & GraphBuilder,const FDistanceFieldSceneData & DistanceFieldSceneData)
```

AST · строки 115–175

```
117 Объявляет — FDistanceFieldAtlasParameters SceneParameters;
119 Если (DistanceFieldSceneData.DistanceFieldBrickVolumeTexture)
121   Записывает в SceneParameters.SceneDistanceFieldAssetData значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(DistanceFieldSceneData.AssetDataBuffer))
123   Если (GDistanceFieldOffsetDataStructure == 0 || GDistanceFieldOffsetDataStructure == 1)
125     Если (DistanceFieldSceneData.IndirectionTable)
127       Объявляет — FRDGBufferSRV* IndirectTableSRV = GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(DistanceFieldSceneData.IndirectionTable));
129       Если (GDistanceFieldOffsetDataStructure == 0)
131         Записывает в SceneParameters.DistanceFieldIndirectionTable значение IndirectTableSRV
133       Иначе
135         Записывает в SceneParameters.DistanceFieldIndirection2Table значение IndirectTableSRV
139   Иначе
139     Если (DistanceFieldSceneData.IndirectionAtlas)
141       Записывает в SceneParameters.DistanceFieldIndirectionAtlas значение GraphBuilder.RegisterExternalTexture(DistanceFieldSceneData.IndirectionAtlas)
144   Записывает в SceneParameters.DistanceFieldBrickTexture значение GraphBuilder.RegisterExternalTexture(DistanceFieldSceneData.DistanceFieldBrickVolumeTexture)
145   Записывает в SceneParameters.DistanceFieldSampler значение TStaticSamplerState<SF_Bilinear,AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
147   Записывает в SceneParameters.DistanceFieldBrickSize значение FVector3f(DistanceField::BrickSize)
148   Записывает в SceneParameters.DistanceFieldUniqueDataBrickSize значение FVector3f(DistanceField::UniqueDataBrickSize)
149   Записывает в SceneParameters.DistanceFieldBrickAtlasSizeInBricks значение DistanceFieldSceneData.BrickTextureDimensionsInBricks
150   Записывает в SceneParameters.DistanceFieldBrickAtlasMask значение DistanceFieldSceneData.BrickTextureDimensionsInBricks - FIntVector(1)
151   Записывает в SceneParameters.DistanceFieldBrickAtlasSizeLog2 значение FIntVector( FMath::FloorLog2(DistanceFieldSceneData.BrickTextureDimensionsInBricks.X), FMath::FloorLog2(DistanceFieldSceneData.BrickTextureDimensionsInBricks.Y), FMath::FloorLog2(DistanceFieldSceneData.BrickTextureDimensionsInBricks.Z))
155   Записывает в SceneParameters.DistanceFieldBrickAtlasTexelSize значение FVector3f(1.0f) / FVector3f(DistanceFieldSceneData.BrickTextureDimensionsInBricks * DistanceField::BrickSize)
157   Записывает в SceneParameters.DistanceFieldBrickAtlasHalfTexelSize значение 0.5f * SceneParameters.DistanceFieldBrickAtlasTexelSize
158   Записывает в SceneParameters.DistanceFieldUniqueDataBrickSizeInAtlasTexels значение SceneParameters.DistanceFieldUniqueDataBrickSize * SceneParameters.DistanceFieldBrickAtlasTexelSize
160   Записывает в SceneParameters.DistanceFieldBrickOffsetToAtlasUVScale значение GDistanceFieldOffsetDataStructure == 0 ? SceneParameters.DistanceFieldBrickSize * SceneParameters.DistanceFieldBrickAtlasTexelSize : SceneParameters.DistanceFieldBrickSize * SceneParameters.DistanceFieldBrickAtlasTexelSize * (DistanceField::MaxIndirectionDimension - 1)
164 Иначе
166   Записывает в SceneParameters.SceneDistanceFieldAssetData значение nullptr
167   Записывает в SceneParameters.DistanceFieldIndirectionTable значение nullptr
168   Записывает в SceneParameters.DistanceFieldIndirection2Table значение nullptr
169   Записывает в SceneParameters.DistanceFieldIndirectionAtlas значение nullptr
170   Записывает в SceneParameters.DistanceFieldBrickTexture значение nullptr
171   Записывает в SceneParameters.DistanceFieldSampler значение nullptr
174 Возвращает SceneParameters
```

<a id="sym-1529035"></a>

## PartitionUpdateRangesDFO

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 191 · function

```
int32 PartitionUpdateRangesDFO(FParallelUpdateRangesDFO & Ranges,int32 ItemCount,bool bAllowParallel)
```

AST · строки 191–213

```
193 Если (ItemCount < 256 || !bAllowParallel)
195   Записывает в Ranges.Range[0].ItemStart значение 0
196   Записывает в Ranges.Range[0].ItemCount значение ItemCount
197   Возвращает 1
200 Объявляет — const int32 RangeCount = Align(ItemCount, 4) >> 2;
202 Записывает в Ranges.Range[0].ItemCount значение RangeCount
203 Записывает в Ranges.Range[1].ItemCount значение RangeCount
204 Записывает в Ranges.Range[2].ItemCount значение RangeCount
206 Записывает в Ranges.Range[0].ItemStart значение 0
207 Записывает в Ranges.Range[1].ItemStart значение RangeCount
208 Записывает в Ranges.Range[2].ItemStart значение RangeCount * 2
209 Записывает в Ranges.Range[3].ItemStart значение RangeCount * 3
210 Записывает в Ranges.Range[3].ItemCount значение ItemCount - Ranges.Range[3].ItemStart
212 Возвращает Ranges.Range[3].ItemCount > 0 ? 4 : 3
```

<a id="sym-1529036"></a>

## AddModifiedBounds

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 215 · function

```
void AddModifiedBounds(FDistanceFieldSceneData & DistanceFieldSceneData,FGlobalDFCacheType CacheType,const FBox & Bounds)
```

AST · строки 215–218

```
217 Вызывает DistanceFieldSceneData.PrimitiveModifiedBounds[CacheType].Add(Bounds)
```

<a id="sym-1529037"></a>

## RemoveDistanceFieldInstance

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 220 · function

```
void RemoveDistanceFieldInstance(int32 RemoveIndex,FDistanceFieldSceneData & DistanceFieldSceneData)
```

AST · строки 220–242

```
222 Операция — --DistanceFieldSceneData.NumObjectsInBuffer
224 Если (RemoveIndex < DistanceFieldSceneData.NumObjectsInBuffer)
226   Объявляет — const int32 MoveFromIndex = DistanceFieldSceneData.NumObjectsInBuffer;
228   Объявляет — FPrimitiveAndInstance& PrimitiveAndInstanceBeingMoved = DistanceFieldSceneData.PrimitiveInstanceMapping[MoveFromIndex];
231   Вызывает check(PrimitiveAndInstanceBeingMoved.Primitive && PrimitiveAndInstanceBeingMoved.Primitive->DistanceFieldInstanceIndices.Num() > 0)
232   Записывает в PrimitiveAndInstanceBeingMoved.Primitive->DistanceFieldInstanceIndices[PrimitiveAndInstanceBeingMoved.InstanceIndex] значение RemoveIndex
235 Вызывает DistanceFieldSceneData.PrimitiveInstanceMapping.RemoveAtSwap(RemoveIndex, EAllowShrinking::No)
237 Если (!DistanceFieldSceneData.IndicesToUpdateInObjectBuffersSet.Contains(RemoveIndex))
239   Вызывает DistanceFieldSceneData.IndicesToUpdateInObjectBuffers.Add(RemoveIndex)
240   Вызывает DistanceFieldSceneData.IndicesToUpdateInObjectBuffersSet.Add(RemoveIndex)
```

<a id="sym-1529038"></a>

## ProcessDistanceFieldObjectRemoves

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 244 · function

```
void ProcessDistanceFieldObjectRemoves(FDistanceFieldSceneData & DistanceFieldSceneData,TArray<FSetElementId> & DistanceFieldAssetRemoves)
```

AST · строки 244–301

```
246 Если (DistanceFieldSceneData.PendingRemoveOperations.Num() > 0)
248   Объявляет — TArray<int32, SceneRenderingAllocator> PendingRemoveOperations;
250   Цикл — for (int32 RemoveIndex = 0; RemoveIndex < DistanceFieldSceneData.PendingRemoveOperations.Num(); RemoveIndex++)
252     Объявляет — const FPrimitiveRemoveInfo& PrimitiveRemoveInfo = DistanceFieldSceneData.PendingRemoveOperations[RemoveIndex];
254     Объявляет — FSetElementId AssetSetId = DistanceFieldSceneData.AssetStateArray.FindId(PrimitiveRemoveInfo.DistanceFieldData);
255     Объявляет — FDistanceFieldAssetState& AssetState = DistanceFieldSceneData.AssetStateArray[AssetSetId];
256     Операция — AssetState.RefCount--
258     Если (AssetState.RefCount == 0)
260       Вызывает DistanceFieldAssetRemoves.Add(AssetSetId)
264     Объявляет — const FPrimitiveSceneInfo* Primitive = PrimitiveRemoveInfo.Primitive;
265     Объявляет — const TArray<int32, TInlineAllocator<1>>& DistanceFieldInstanceIndices = PrimitiveRemoveInfo.DistanceFieldInstanceIndices;
267     Цикл — for (int32 RemoveInstanceIndex = 0; RemoveInstanceIndex < DistanceFieldInstanceIndices.Num(); RemoveInstanceIndex++)
269       Объявляет — const int32 InstanceIndex = DistanceFieldInstanceIndices[RemoveInstanceIndex];
272       Если (InstanceIndex >= 0)
275         Объявляет — FGlobalDFCacheType CacheType = PrimitiveRemoveInfo.bOftenMoving ? GDF_Full : GDF_MostlyStatic;
276         Вызывает AddModifiedBounds(DistanceFieldSceneData, CacheType, DistanceFieldSceneData.PrimitiveInstanceMapping[InstanceIndex].GetWorldBounds())
279         Вызывает PendingRemoveOperations.Add(InstanceIndex)
284   Вызывает DistanceFieldSceneData.PendingRemoveOperations.Reset()
286   Если (PendingRemoveOperations.Num() > 0)
288     Вызывает check(DistanceFieldSceneData.NumObjectsInBuffer >= PendingRemoveOperations.Num())
291     Вызывает PendingRemoveOperations.Sort(TGreater<int32>())
293     Перебор — for (int32 RemoveIndex : PendingRemoveOperations)
295       Вызывает RemoveDistanceFieldInstance(RemoveIndex, DistanceFieldSceneData)
298     Вызывает PendingRemoveOperations.Reset()
```

<a id="sym-1529039"></a>

## LogDistanceFieldUpdate

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 303 · function

```
void LogDistanceFieldUpdate(FPrimitiveSceneInfo const * PrimitiveSceneInfo,float BoundingRadius,bool bIsAddOperation)
```

AST · строки 303–318

```
305 Объявляет — extern int32 GGlobalDistanceFieldDebugLogModifiedPrimitives;
307 Если (GGlobalDistanceFieldDebugLogModifiedPrimitives == 1 || (GGlobalDistanceFieldDebugLogModifiedPrimitives == 2 && !PrimitiveSceneInfo->Proxy->IsOftenMoving()))
310   Вызывает UE_LOGF(LogDistanceField, Log, "Global Distance Field %ls primitive %ls %ls %ls bounding radius %.1f", PrimitiveSceneInfo->Proxy->IsOftenMoving() ? TEXT("Movable") : TEXT("CACHED"), (bIsAddOperation ? TEXT("add") : TEXT("update")), *PrimitiveSceneInfo->Proxy->GetOwnerName().ToString(), *PrimitiveSceneInfo->Proxy->GetResourceName().ToString(), BoundingRadius)
```

<a id="sym-1529040"></a>

## ProcessPrimitiveUpdate

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 321 · function

```
void ProcessPrimitiveUpdate(bool bIsAddOperation,FDistanceFieldSceneData & DistanceFieldSceneData,FPrimitiveSceneInfo * PrimitiveSceneInfo,TArray<FMatrix> & InstanceLocalToWorldTmpStorage,TArray<FDistanceFieldAssetMipId> & DistanceFieldAssetAdds,TArray<FSetElementId> & DistanceFieldAssetRemoves)
```

AST · строки 321–487

```
329 Объявляет — const FPrimitiveSceneProxy* Proxy = PrimitiveSceneInfo->Proxy;
331 Вызывает InstanceLocalToWorldTmpStorage.Reset()
333 Объявляет — const FDistanceFieldVolumeData* DistanceFieldData = nullptr;
334 Объявляет — float SelfShadowBias;
335 Вызывает Proxy->GetDistanceFieldAtlasData(DistanceFieldData, SelfShadowBias)
337 Объявляет — TConstArrayView<FMatrix> InstanceLocalToWorldTransforms;
338 Объявляет — const FInstanceSceneDataBuffers *InstanceData = PrimitiveSceneInfo->GetInstanceSceneDataBuffers();
339 Если (InstanceData)
342   Вызывает check(!InstanceData->IsInstanceDataGPUOnly())
344   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceData->GetNumInstances(); ++InstanceIndex)
346     Вызывает InstanceLocalToWorldTmpStorage.Add(InstanceData->GetInstanceToWorld(InstanceIndex))
348   Записывает в InstanceLocalToWorldTransforms значение InstanceLocalToWorldTmpStorage
350 Иначе
352   Записывает в InstanceLocalToWorldTransforms значение MakeArrayView(&Proxy->GetLocalToWorld(), 1)
355 Если (DistanceFieldData && DistanceFieldData->IsValid() && InstanceLocalToWorldTransforms.Num() > 0)
357   Объявляет — const float BoundingRadius = Proxy->GetBounds().SphereRadius;
358   Объявляет — const FGlobalDFCacheType CacheType = Proxy->IsOftenMoving() ? GDF_Full : GDF_MostlyStatic;
361   Если (InstanceLocalToWorldTransforms.Num() > 1 || BoundingRadius < GMeshDistanceFieldsMaxObjectBoundingRadius)
363     Если (bIsAddOperation)
365       Вызывает PrimitiveSceneInfo->DistanceFieldInstanceIndices.Empty(InstanceLocalToWorldTransforms.Num())
366       Вызывает PrimitiveSceneInfo->DistanceFieldInstanceIndices.AddZeroed(InstanceLocalToWorldTransforms.Num())
368       Объявляет — FSetElementId AddSetId = DistanceFieldSceneData.AssetStateArray.FindId(DistanceFieldData);
370       Если (AddSetId.IsValidId())
372         Объявляет — FDistanceFieldAssetState& AssetState = DistanceFieldSceneData.AssetStateArray[AddSetId];
373         Операция — AssetState.RefCount++
375         Если (AssetState.RefCount == 1)
377           Вызывает DistanceFieldAssetRemoves.Remove(AddSetId)
380       Иначе
382         Объявляет — FDistanceFieldAssetState NewAssetState;
383         Записывает в NewAssetState.RefCount значение 1
384         Записывает в NewAssetState.BuiltData значение DistanceFieldData
385         Объявляет — FSetElementId AssetSetId = DistanceFieldSceneData.AssetStateArray.Add(NewAssetState);
386         Вызывает DistanceFieldAssetAdds.Add(FDistanceFieldAssetMipId(AssetSetId))
390     Цикл — for (int32 TransformIndex = 0; TransformIndex < InstanceLocalToWorldTransforms.Num(); TransformIndex++)
392       Объявляет — const int32 bNewInstance = bIsAddOperation || (PrimitiveSceneInfo->DistanceFieldInstanceIndices[TransformIndex] == -1);
394       Объявляет — const bool bInstanceCountOverflow = bNewInstance && (DistanceFieldSceneData.NumObjectsInBuffer + 1 > MAX_INSTANCE_ID);
396       Объявляет — static bool bWarnOnce = true;
397       Если (bInstanceCountOverflow && bWarnOnce)
399         Записывает в bWarnOnce значение false
400         Вызывает UE_LOGF(LogDistanceField, Warning, "Max instance count in Distance Field Scene reached. New instances might not be represented.")
403       Объявляет — const FMatrix LocalToWorld = InstanceLocalToWorldTransforms[TransformIndex];
405       Объявляет — const FMatrix::FReal MinScale = LocalToWorld.GetMinimumAxisScale();
408       Если (MinScale < 0.0001f || bInstanceCountOverflow)
410         Если (!bNewInstance)
413           Объявляет — const int32 RemoveIndex = PrimitiveSceneInfo->DistanceFieldInstanceIndices[TransformIndex];
414           Вызывает RemoveDistanceFieldInstance(RemoveIndex, DistanceFieldSceneData)
417         Записывает в PrimitiveSceneInfo->DistanceFieldInstanceIndices[TransformIndex] значение -1
418         Переходит к следующей итерации — continue;
421       Объявляет — uint32 UploadIndex;
423       Если (bNewInstance)
425         Записывает в UploadIndex значение DistanceFieldSceneData.NumObjectsInBuffer
426         Операция — ++DistanceFieldSceneData.NumObjectsInBuffer
428       Иначе
430         Записывает в UploadIndex значение PrimitiveSceneInfo->DistanceFieldInstanceIndices[TransformIndex]
433       Если (!DistanceFieldSceneData.IndicesToUpdateInObjectBuffersSet.Contains(UploadIndex))
435         Вызывает DistanceFieldSceneData.IndicesToUpdateInObjectBuffers.Add(UploadIndex)
436         Вызывает DistanceFieldSceneData.IndicesToUpdateInObjectBuffersSet.Add(UploadIndex)
439       Объявляет — const FBox WorldBounds = ((FBox)DistanceFieldData->LocalSpaceMeshBounds).TransformBy(LocalToWorld);
441       Если (bNewInstance)
443         Объявляет — const int32 MappingIndex = DistanceFieldSceneData.PrimitiveInstanceMapping.Add(FPrimitiveAndInstance(LocalToWorld, WorldBounds, PrimitiveSceneInfo, TransformIndex));
444         Записывает в PrimitiveSceneInfo->DistanceFieldInstanceIndices[TransformIndex] значение UploadIndex
446         Вызывает AddModifiedBounds(DistanceFieldSceneData, CacheType, WorldBounds)
447         Вызывает LogDistanceFieldUpdate(PrimitiveSceneInfo, BoundingRadius, bIsAddOperation)
449       Иначе
451         Объявляет — const int32 InstanceIndex = PrimitiveSceneInfo->DistanceFieldInstanceIndices[TransformIndex];
452         Вызывает check(InstanceIndex >= 0)
454         Объявляет — FPrimitiveAndInstance& Mapping = DistanceFieldSceneData.PrimitiveInstanceMapping[InstanceIndex];
456         Объявляет — const FMatrix PrevLocalToWorld = Mapping.GetLocalToWorld();
457         Объявляет — const FBox PrevWorldBounds = Mapping.GetWorldBounds();
460         Если (!PrevWorldBounds.GetExtent().Equals(WorldBounds.GetExtent(), 0.01f) || !PrevLocalToWorld.Equals(LocalToWorld, 0.01f))
464           Объявляет — const FBox MergedBounds = PrevWorldBounds + WorldBounds;
465           Объявляет — const FVector MergedExtentIncrease = MergedBounds.GetExtent() - PrevWorldBounds.GetExtent() - WorldBounds.GetExtent();
466           Если (MergedExtentIncrease.GetMax() < 100.0f)
468             Вызывает AddModifiedBounds(DistanceFieldSceneData, CacheType, MergedBounds)
470           Иначе
472             Вызывает AddModifiedBounds(DistanceFieldSceneData, CacheType, PrevWorldBounds)
473             Вызывает AddModifiedBounds(DistanceFieldSceneData, CacheType, WorldBounds)
475           Вызывает LogDistanceFieldUpdate(PrimitiveSceneInfo, BoundingRadius, bIsAddOperation)
477           Вызывает Mapping.SetTransformAndBounds(LocalToWorld, WorldBounds)
482   Иначе
484     Вызывает UE_LOGF(LogDistanceField,Verbose,"Primitive %ls %ls excluded due to huge bounding radius %f", *Proxy->GetOwnerName().ToString(), *Proxy->GetResourceName().ToString(), BoundingRadius)
```

<a id="sym-1529041"></a>

## FDistanceFieldSceneData::UpdateDistanceFieldObjectBuffers

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 491 · function

```
void FDistanceFieldSceneData::UpdateDistanceFieldObjectBuffers(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,FScene * Scene,TArray<FDistanceFieldAssetMipId> & DistanceFieldAssetAdds,TArray<FSetElementId> & DistanceFieldAssetRemoves)
```

AST · строки 491–749

```
499 Вызывает check(GraphBuilder.RHICmdList.GetGPUMask() == FRHIGPUMask::All())
501 Объявляет — const bool bExecuteInParallel = GDFParallelUpdate != 0 && FApp::ShouldUseThreadingForPerformance();
503 Если (HasPendingOperations() || HasPendingUploads())
505   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateDistanceFieldObjectBuffers)
506   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "UpdateDistanceFieldObjectBuffers")
508   Если (ObjectBuffers == nullptr)
510     Записывает в ObjectBuffers значение new FDistanceFieldObjectBuffers()
515   Вызывает ProcessDistanceFieldObjectRemoves(*this, DistanceFieldAssetRemoves)
517   Если ((PendingAddOperations.Num() > 0 || PendingUpdateOperations.Num() > 0) && GDFReverseAtlasAllocationOrder == GDFPreviousReverseAtlasAllocationOrder)
519     Объявляет — TArray<FMatrix> InstanceLocalToPrimitiveTransforms;
520     Объявляет — int32 OriginalNumObjects = NumObjectsInBuffer;
521     Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : PendingAddOperations)
523       Вызывает ProcessPrimitiveUpdate( true, *this, PrimitiveSceneInfo, InstanceLocalToPrimitiveTransforms, DistanceFieldAssetAdds, DistanceFieldAssetRemoves)
532     Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : PendingUpdateOperations)
534       Вызывает ProcessPrimitiveUpdate( false, *this, PrimitiveSceneInfo, InstanceLocalToPrimitiveTransforms, DistanceFieldAssetAdds, DistanceFieldAssetRemoves)
543     Вызывает PendingAddOperations.Reset()
544     Вызывает PendingUpdateOperations.Reset()
547   Записывает в GDFPreviousReverseAtlasAllocationOrder значение GDFReverseAtlasAllocationOrder
550   Если (HasPendingUploads())
552     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UploadDistanceFieldObjectDataAndBounds)
555     Вызывает check(NumObjectsInBuffer <= MAX_INSTANCE_ID)
557     Объявляет — const uint32 NumDFObjectsRoundedUp = FMath::RoundUpToPowerOfTwo(NumObjectsInBuffer);
559     Объявляет — const uint32 DFObjectDataNumBytes = NumDFObjectsRoundedUp * GDistanceFieldObjectDataStride * sizeof(FVector4f);
560     Объявляет — FRDGBuffer* DFObjectDataBuffer = ResizeStructuredBufferIfNeeded(GraphBuilder, ObjectBuffers->Data, DFObjectDataNumBytes, TEXT("DistanceFields.DFObjectData"));
562     Объявляет — const uint32 DFObjectBoundsNumBytes = NumDFObjectsRoundedUp * GDistanceFieldObjectBoundsStride * sizeof(FVector4f);
563     Объявляет — FRDGBuffer* DFObjectBoundsBuffer = ResizeStructuredBufferIfNeeded(GraphBuilder, ObjectBuffers->Bounds, DFObjectBoundsNumBytes, TEXT("DistanceFields.DFObjectBounds"));
568     Объявляет — static const int32 MAX_NUM_DISTANCE_FIELD_OBJECT_UPLOADS = (2 << 20);
570     Вызывает check(IndicesToUpdateInObjectBuffers.Num() == IndicesToUpdateInObjectBuffersSet.Num())
572     Объявляет — const int32 NumDFObjectUploads = FMath::Min(IndicesToUpdateInObjectBuffers.Num(), MAX_NUM_DISTANCE_FIELD_OBJECT_UPLOADS);
574     Объявляет — static FCriticalSection DFUpdateCS;
576     Если (NumDFObjectUploads > 0)
578       Вызывает UploadDistanceFieldDataBuffer.Init(GraphBuilder, NumDFObjectUploads, GDistanceFieldObjectDataStride * sizeof(FVector4f), true, TEXT("DistanceFields.DFObjectDataUploadBuffer"))
579       Вызывает UploadDistanceFieldBoundsBuffer.Init(GraphBuilder, NumDFObjectUploads, GDistanceFieldObjectBoundsStride * sizeof(FVector4f), true, TEXT("DistanceFields.DFObjectBoundsUploadBuffer"))
581       Объявляет — const TScenePrimitiveArray<FPrimitiveBounds>& PrimitiveBounds = Scene->PrimitiveBounds;
583       Объявляет — FParallelUpdateRangesDFO ParallelRanges;
585       Объявляет — int32 RangeCount = PartitionUpdateRangesDFO(ParallelRanges, NumDFObjectUploads, bExecuteInParallel);
587       Вызывает ParallelFor(RangeCount, [this, &ParallelRanges, &PrimitiveBounds, RangeCount](int32 RangeIndex) { for (int32 ItemIndex = ParallelRanges.Range[RangeIndex].ItemStart; ItemIndex < ParallelRanges.Range[RangeIndex].ItemStart + ParallelRanges.Range[RangeIndex].ItemCount; ++ItemIndex) { const int32 Index = IndicesToUpdateInObjectBuffers[ItemIndex]; checkf(Index >= 0, TEXT("Invalid instances should've been skipped in ProcessPrimitiveUpdate(...)")); if (Index < PrimitiveInstanceMapping.Num()) { const FPrimitiveAndInstance& PrimAndInst = PrimitiveInstanceMapping[Index]; const FPrimitiveSceneProxy* PrimitiveSceneProxy = PrimAndInst.Primitive->Proxy; if (RangeCount > 1) { DFUpdateCS.Lock(); } FVector4f* UploadObjectData = (FVector4f*)UploadDistanceFieldDataBuffer.Add_GetRef(Index); FVector4f* UploadObjectBounds = (FVector4f*)UploadDistanceFieldBoundsBuffer.Add_GetRef(Index); if (RangeCount > 1) { DFUpdateCS.Unlock(); } const FDistanceFieldVolumeData* DistanceFieldData = nullptr; float SelfShadowBias; PrimitiveSceneProxy->GetDistanceFieldAtlasData(DistanceFieldData, SelfShadowBias); const FBox3f LocalSpaceMeshBounds = DistanceFieldData->LocalSpaceMeshBounds; // Uniformly scale our Volume space to lie within [-1, 1] at the max extent // This is mirrored in the SDF encoding const FBox3f::FReal LocalToVolumeScale = 1.0f / LocalSpaceMeshBounds.GetExtent().GetMax(); const FDFVector3 WorldPosition(PrimAndInst.Origin + FVector(PrimAndInst.WorldBoundsRelativeToOrigin.GetCenter())); FMatrix44f LocalToRelativeWorld = FDFMatrix::MakeToRelativeWorldMatrix(WorldPosition.High, PrimAndInst.GetLocalToWorld()).M; FMatrix44f RelativeWorldToLocal = FMatrix44f(LocalToRelativeWorld.InverseFast()); { const FVector3f BoundsExtent = PrimAndInst.WorldBoundsRelativeToOrigin.GetExtent(); const FVector4f ObjectBoundingSphere(WorldPosition.Low, BoundsExtent.Size()); UploadObjectBounds[0] = WorldPosition.High; UploadObjectBounds[1] = ObjectBoundingSphere; const FGlobalDFCacheType CacheType = PrimitiveSceneProxy->IsOftenMoving() ? GDF_Full : GDF_MostlyStatic; const bool bOftenMoving = CacheType == GDF_Full; const bool bCastShadow = PrimitiveSceneProxy->CastsDynamicShadow(); const bool bIsNaniteMesh = PrimitiveSceneProxy->IsNaniteMesh(); const bool bEmissiveLightSource = PrimitiveSceneProxy->IsEmissiveLightSource(); const bool bVisible = PrimitiveSceneProxy->IsDrawnInGame(); // Distance field object can be invisible in main view, but cast shadows const bool bAffectIndirectLightingWhileHidden = PrimitiveSceneProxy->AffectsIndirectLightingWhileHidden(); uint32 Flags = 0; Flags |= bOftenMoving ? 1u : 0; Flags |= bCastShadow ? 2u : 0; Flags |= bIsNaniteMesh ? 4u : 0; Flags |= bEmissiveLightSource ? 8u : 0; Flags |= bVisible ? 16u : 0; Flags |= bAffectIndirectLightingWhileHidden ? 32u : 0; FVector4f ObjectWorldExtentAndFlags(BoundsExtent, 0.0f); ObjectWorldExtentAndFlags.W = *(const float*)&Flags; UploadObjectBounds[2] = ObjectWorldExtentAndFlags; } const FMatrix44f VolumeToRelativeWorld = FScaleMatrix44f(1.0f / LocalToVolumeScale) * FTranslationMatrix44f(LocalSpaceMeshBounds.GetCenter()) * LocalToRelativeWorld; const FMatrix44f RelativeWorldToVolume = RelativeWorldToLocal * FTranslationMatrix44f(-LocalSpaceMeshBounds.GetCenter()) * FScaleMatrix44f(LocalToVolumeScale); UploadObjectData[0] = WorldPosition.High; const FMatrix44f WorldToVolumeT = RelativeWorldToVolume.GetTransposed(); // WorldToVolumeT UploadObjectData[1] = (*(FVector4f*)&WorldToVolumeT.M[0]); UploadObjectData[2] = (*(FVector4f*)&WorldToVolumeT.M[1]); UploadObjectData[3] = (*(FVector4f*)&WorldToVolumeT.M[2]); const FVector3f VolumePositionExtent = LocalSpaceMeshBounds.GetExtent() * LocalToVolumeScale; // Minimal surface bias which increases chance that ray hit will a surface located between two texels float ExpandSurfaceDistance = (GMeshSDFSurfaceBiasExpand * VolumePositionExtent / FVector3f(DistanceFieldData->Mips[0].IndirectionDimensions * DistanceField::UniqueDataBrickSize)).Size(); const float WSign = DistanceFieldData->bMostlyTwoSided ? -1 : 1; UploadObjectData[4] = FVector4f(VolumePositionExtent, WSign * ExpandSurfaceDistance); const int32 PrimIdx = PrimAndInst.Primitive->GetIndex(); const FPrimitiveBounds& PrimBounds = PrimitiveBounds[PrimIdx]; float MinDrawDist2 = FMath::Square(PrimBounds.MinDrawDistance); // For IEEE compatible machines, float operations goes to inf if overflow // In this case, it will effectively disable max draw distance culling float MaxDrawDist = FMath::Max(PrimBounds.MaxCullDistance, 0.f) * GetCachedScalabilityCVars().ViewDistanceScale; const uint32 GPUSceneInstanceIndex = PrimitiveSceneProxy->SupportsInstanceDataBuffer() ? PrimAndInst.Primitive->GetInstanceSceneDataOffset() + PrimAndInst.InstanceIndex : PrimAndInst.Primitive->GetInstanceSceneDataOffset(); // Bypass NaN checks in FVector4f ctor FVector4f Vector4; Vector4.X = MinDrawDist2; Vector4.Y = MaxDrawDist * MaxDrawDist; Vector4.Z = SelfShadowBias; Vector4.W = *(const float*)&GPUSceneInstanceIndex; UploadObjectData[5] = Vector4; const FMatrix44f VolumeToWorldT = VolumeToRelativeWorld.GetTransposed(); UploadObjectData[6] = *(FVector4f*)&VolumeToWorldT.M[0]; UploadObjectData[7] = *(FVector4f*)&VolumeToWorldT.M[1]; UploadObjectData[8] = *(FVector4f*)&VolumeToWorldT.M[2]; FVector4f FloatVector8(FVector3f(VolumeToRelativeWorld.GetScaleVector()), 0.0f); // Bypass NaN checks in FVector4f ctor FSetElementId AssetStateSetId = AssetStateArray.FindId(DistanceFieldData); check(AssetStateSetId.IsValidId()); const int32 AssetStateInt = AssetStateSetId.AsInteger(); FloatVector8.W = *(const float*)&AssetStateInt; UploadObjectData[9] = FloatVector8; } } }, RangeCount == 1 )
713       Вызывает UploadDistanceFieldDataBuffer.ResourceUploadTo(GraphBuilder, DFObjectDataBuffer)
714       Вызывает UploadDistanceFieldBoundsBuffer.ResourceUploadTo(GraphBuilder, DFObjectBoundsBuffer)
716       Вызывает ExternalAccessQueue.Add(DFObjectDataBuffer, ERHIAccess::SRVMask, ERHIPipeline::All)
717       Вызывает ExternalAccessQueue.Add(DFObjectBoundsBuffer, ERHIAccess::SRVMask, ERHIPipeline::All)
719       Вызывает IndicesToUpdateInObjectBuffersSet.Reset()
721       Если (IndicesToUpdateInObjectBuffers.Num() > NumDFObjectUploads)
725         Вызывает IndicesToUpdateInObjectBuffers.RemoveAt(0, NumDFObjectUploads, EAllowShrinking::Yes)
727         Перебор — for (int32 Index : IndicesToUpdateInObjectBuffers)
729           Вызывает IndicesToUpdateInObjectBuffersSet.Add(Index)
732         Вызывает check(IndicesToUpdateInObjectBuffers.Num() == IndicesToUpdateInObjectBuffersSet.Num())
734       Иначе
736         Вызывает IndicesToUpdateInObjectBuffers.Reset()
741   Вызывает check(NumObjectsInBuffer == PrimitiveInstanceMapping.Num())
743   Если (bVerifySceneIntegrity)
745     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateObjectData_VerifyIntegrity)
746     Вызывает VerifyIntegrity()
```

<a id="sym-1529042"></a>

## FDistanceFieldSceneData::UpdateDistanceFieldObjectBuffers::__anonde188f1c0302

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 589 · function

```
FDistanceFieldSceneData::UpdateDistanceFieldObjectBuffers::__anonde188f1c0302(int32 RangeIndex)
```

Лямбда AST · строки 589–709

```
588 Захват лямбды — [this, &ParallelRanges, &PrimitiveBounds, RangeCount]
590 Цикл — for (int32 ItemIndex = ParallelRanges.Range[RangeIndex].ItemStart; ItemIndex < ParallelRanges.Range[RangeIndex].ItemStart + ParallelRanges.Range[RangeIndex].ItemCount; ++ItemIndex)
592   Объявляет — const int32 Index = IndicesToUpdateInObjectBuffers[ItemIndex];
593   Вызывает checkf(Index >= 0, TEXT("Invalid instances should've been skipped in ProcessPrimitiveUpdate(...)"))
595   Если (Index < PrimitiveInstanceMapping.Num())
597     Объявляет — const FPrimitiveAndInstance& PrimAndInst = PrimitiveInstanceMapping[Index];
598     Объявляет — const FPrimitiveSceneProxy* PrimitiveSceneProxy = PrimAndInst.Primitive->Proxy;
600     Если (RangeCount > 1)
602       Вызывает DFUpdateCS.Lock()
605     Объявляет — FVector4f* UploadObjectData = (FVector4f*)UploadDistanceFieldDataBuffer.Add_GetRef(Index);
606     Объявляет — FVector4f* UploadObjectBounds = (FVector4f*)UploadDistanceFieldBoundsBuffer.Add_GetRef(Index);
608     Если (RangeCount > 1)
610       Вызывает DFUpdateCS.Unlock()
613     Объявляет — const FDistanceFieldVolumeData* DistanceFieldData = nullptr;
614     Объявляет — float SelfShadowBias;
615     Вызывает PrimitiveSceneProxy->GetDistanceFieldAtlasData(DistanceFieldData, SelfShadowBias)
617     Объявляет — const FBox3f LocalSpaceMeshBounds = DistanceFieldData->LocalSpaceMeshBounds;
621     Объявляет — const FBox3f::FReal LocalToVolumeScale = 1.0f / LocalSpaceMeshBounds.GetExtent().GetMax();
623     Объявляет — const FDFVector3 WorldPosition(PrimAndInst.Origin + FVector(PrimAndInst.WorldBoundsRelativeToOrigin.GetCenter()));
625     Объявляет — FMatrix44f LocalToRelativeWorld = FDFMatrix::MakeToRelativeWorldMatrix(WorldPosition.High, PrimAndInst.GetLocalToWorld()).M;
626     Объявляет — FMatrix44f RelativeWorldToLocal = FMatrix44f(LocalToRelativeWorld.InverseFast());
629     Объявляет — const FVector3f BoundsExtent = PrimAndInst.WorldBoundsRelativeToOrigin.GetExtent();
630     Объявляет — const FVector4f ObjectBoundingSphere(WorldPosition.Low, BoundsExtent.Size());
632     Записывает в UploadObjectBounds[0] значение WorldPosition.High
633     Записывает в UploadObjectBounds[1] значение ObjectBoundingSphere
635     Объявляет — const FGlobalDFCacheType CacheType = PrimitiveSceneProxy->IsOftenMoving() ? GDF_Full : GDF_MostlyStatic;
636     Объявляет — const bool bOftenMoving = CacheType == GDF_Full;
637     Объявляет — const bool bCastShadow = PrimitiveSceneProxy->CastsDynamicShadow();
638     Объявляет — const bool bIsNaniteMesh = PrimitiveSceneProxy->IsNaniteMesh();
639     Объявляет — const bool bEmissiveLightSource = PrimitiveSceneProxy->IsEmissiveLightSource();
640     Объявляет — const bool bVisible = PrimitiveSceneProxy->IsDrawnInGame();
641     Объявляет — const bool bAffectIndirectLightingWhileHidden = PrimitiveSceneProxy->AffectsIndirectLightingWhileHidden();
643     Объявляет — uint32 Flags = 0;
644     Обновляет Flags операцией |= с bOftenMoving ? 1u : 0
645     Обновляет Flags операцией |= с bCastShadow ? 2u : 0
646     Обновляет Flags операцией |= с bIsNaniteMesh ? 4u : 0
647     Обновляет Flags операцией |= с bEmissiveLightSource ? 8u : 0
648     Обновляет Flags операцией |= с bVisible ? 16u : 0
649     Обновляет Flags операцией |= с bAffectIndirectLightingWhileHidden ? 32u : 0
651     Объявляет — FVector4f ObjectWorldExtentAndFlags(BoundsExtent, 0.0f);
652     Записывает в ObjectWorldExtentAndFlags.W значение *(const float*)&Flags
653     Записывает в UploadObjectBounds[2] значение ObjectWorldExtentAndFlags
656     Объявляет — const FMatrix44f VolumeToRelativeWorld = FScaleMatrix44f(1.0f / LocalToVolumeScale) * FTranslationMatrix44f(LocalSpaceMeshBounds.GetCenter()) * LocalToRelativeWorld;
657     Объявляет — const FMatrix44f RelativeWorldToVolume = RelativeWorldToLocal * FTranslationMatrix44f(-LocalSpaceMeshBounds.GetCenter()) * FScaleMatrix44f(LocalToVolumeScale);
659     Записывает в UploadObjectData[0] значение WorldPosition.High
660     Объявляет — const FMatrix44f WorldToVolumeT = RelativeWorldToVolume.GetTransposed();
662     Записывает в UploadObjectData[1] значение (*(FVector4f*)&WorldToVolumeT.M[0])
663     Записывает в UploadObjectData[2] значение (*(FVector4f*)&WorldToVolumeT.M[1])
664     Записывает в UploadObjectData[3] значение (*(FVector4f*)&WorldToVolumeT.M[2])
666     Объявляет — const FVector3f VolumePositionExtent = LocalSpaceMeshBounds.GetExtent() * LocalToVolumeScale;
669     Объявляет — float ExpandSurfaceDistance = (GMeshSDFSurfaceBiasExpand * VolumePositionExtent / FVector3f(DistanceFieldData->Mips[0].IndirectionDimensions * DistanceField::UniqueDataBrickSize)).Size();
671     Объявляет — const float WSign = DistanceFieldData->bMostlyTwoSided ? -1 : 1;
672     Записывает в UploadObjectData[4] значение FVector4f(VolumePositionExtent, WSign * ExpandSurfaceDistance)
674     Объявляет — const int32 PrimIdx = PrimAndInst.Primitive->GetIndex();
675     Объявляет — const FPrimitiveBounds& PrimBounds = PrimitiveBounds[PrimIdx];
676     Объявляет — float MinDrawDist2 = FMath::Square(PrimBounds.MinDrawDistance);
679     Объявляет — float MaxDrawDist = FMath::Max(PrimBounds.MaxCullDistance, 0.f) * GetCachedScalabilityCVars().ViewDistanceScale;
681     Объявляет — const uint32 GPUSceneInstanceIndex = PrimitiveSceneProxy->SupportsInstanceDataBuffer() ? PrimAndInst.Primitive->GetInstanceSceneDataOffset() + PrimAndInst.InstanceIndex : PrimAndInst.Primitive->GetInstanceSceneDataOffset();
686     Объявляет — FVector4f Vector4;
687     Записывает в Vector4.X значение MinDrawDist2
688     Записывает в Vector4.Y значение MaxDrawDist * MaxDrawDist
689     Записывает в Vector4.Z значение SelfShadowBias
690     Записывает в Vector4.W значение *(const float*)&GPUSceneInstanceIndex
691     Записывает в UploadObjectData[5] значение Vector4
693     Объявляет — const FMatrix44f VolumeToWorldT = VolumeToRelativeWorld.GetTransposed();
694     Записывает в UploadObjectData[6] значение *(FVector4f*)&VolumeToWorldT.M[0]
695     Записывает в UploadObjectData[7] значение *(FVector4f*)&VolumeToWorldT.M[1]
696     Записывает в UploadObjectData[8] значение *(FVector4f*)&VolumeToWorldT.M[2]
698     Объявляет — FVector4f FloatVector8(FVector3f(VolumeToRelativeWorld.GetScaleVector()), 0.0f);
701     Объявляет — FSetElementId AssetStateSetId = AssetStateArray.FindId(DistanceFieldData);
702     Вызывает check(AssetStateSetId.IsValidId())
703     Объявляет — const int32 AssetStateInt = AssetStateSetId.AsInteger();
704     Записывает в FloatVector8.W значение *(const float*)&AssetStateInt
706     Записывает в UploadObjectData[9] значение FloatVector8
```

<a id="sym-1529043"></a>

## UpdateGlobalHeightFieldObjectBuffers

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 751 · function

```
void UpdateGlobalHeightFieldObjectBuffers(FRDGBuilder & GraphBuilder,const TArray<uint32> & IndicesToUpdateInHeightFieldObjectBuffers,FDistanceFieldSceneData & DistanceFieldSceneData)
```

AST · строки 751–893

```
754 Вызывает check(GraphBuilder.RHICmdList.GetGPUMask() == FRHIGPUMask::All())
756 Вызывает check(DistanceFieldSceneData.PendingHeightFieldAddOps.IsEmpty())
757 Вызывает check(DistanceFieldSceneData.PendingHeightFieldRemoveOps.IsEmpty())
759 Объявляет — bool bUpdateAllEntries = false;
761 Если (!DistanceFieldSceneData.HeightFieldObjectBuffers)
763   Записывает в DistanceFieldSceneData.HeightFieldObjectBuffers значение new FDistanceFieldObjectBuffers()
765   Записывает в bUpdateAllEntries значение true
768 Если (DistanceFieldSceneData.HeightFieldAtlasGeneration != GHeightFieldTextureAtlas.GetGeneration() || DistanceFieldSceneData.HFVisibilityAtlasGenerattion != GHFVisibilityTextureAtlas.GetGeneration())
771   Записывает в DistanceFieldSceneData.HeightFieldAtlasGeneration значение GHeightFieldTextureAtlas.GetGeneration()
772   Записывает в DistanceFieldSceneData.HFVisibilityAtlasGenerattion значение GHFVisibilityTextureAtlas.GetGeneration()
774   Записывает в bUpdateAllEntries значение true
777 Объявляет — const uint32 NumHeightFieldObjects = DistanceFieldSceneData.HeightfieldPrimitives.Num();
778 Объявляет — const uint32 NumHeightFieldObjectUploads = bUpdateAllEntries ? NumHeightFieldObjects : IndicesToUpdateInHeightFieldObjectBuffers.Num();
779 Вызывает check(NumHeightFieldObjectUploads <= NumHeightFieldObjects)
781 Если (NumHeightFieldObjectUploads > 0)
783   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateHeightFieldSceneObjectData)
784   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "UpdateHeightFieldSceneObjectData")
788   Объявляет — FDistanceFieldObjectBuffers*& ObjectBuffers = DistanceFieldSceneData.HeightFieldObjectBuffers;
790   Объявляет — const uint32 HeighFieldObjectDataNumFloat4s = FMath::RoundUpToPowerOfTwo(NumHeightFieldObjects * GHeightFieldObjectDataStride);
791   Объявляет — const uint32 HeighFieldObjectDataNumBytes = HeighFieldObjectDataNumFloat4s * sizeof(FVector4f);
792   Объявляет — FRDGBuffer* HeightfieldObjectDataBuffer = ResizeStructuredBufferIfNeeded(GraphBuilder, ObjectBuffers->Data, HeighFieldObjectDataNumBytes, TEXT("HeighFieldObjectData"));
794   Объявляет — const uint32 HeighFieldObjectBoundsNumFloat4s = FMath::RoundUpToPowerOfTwo(NumHeightFieldObjects * GHeightFieldObjectBoundsStride);
795   Объявляет — const uint32 HeighFieldObjectBoundsNumBytes = HeighFieldObjectBoundsNumFloat4s * sizeof(FVector4f);
796   Объявляет — FRDGBuffer* HeightfieldObjectBoundsBuffer = ResizeStructuredBufferIfNeeded(GraphBuilder, ObjectBuffers->Bounds, HeighFieldObjectBoundsNumBytes, TEXT("HeighFieldObjectBounds"));
798   Вызывает DistanceFieldSceneData.UploadHeightFieldDataBuffer.Init(GraphBuilder, NumHeightFieldObjectUploads, GHeightFieldObjectDataStride * sizeof(FVector4f), true, TEXT("HeighFieldObjectDataUploadBuffer"))
799   Вызывает DistanceFieldSceneData.UploadHeightFieldBoundsBuffer.Init(GraphBuilder, NumHeightFieldObjectUploads, GHeightFieldObjectBoundsStride * sizeof(FVector4f), true, TEXT("HeighFieldObjectBoundsUploadBuffer"))
801   Цикл — for (uint32 Index = 0; Index < NumHeightFieldObjectUploads; ++Index)
803     Объявляет — const uint32 PrimitiveIndex = bUpdateAllEntries ? Index : IndicesToUpdateInHeightFieldObjectBuffers[Index];
804     Вызывает check(PrimitiveIndex < (uint32)DistanceFieldSceneData.HeightfieldPrimitives.Num())
806     Объявляет — FPrimitiveSceneInfo* Primitive = DistanceFieldSceneData.HeightfieldPrimitives[PrimitiveIndex];
808     Объявляет — FVector4f* UploadObjectData = (FVector4f*)DistanceFieldSceneData.UploadHeightFieldDataBuffer.Add_GetRef(PrimitiveIndex);
809     Объявляет — FVector4f* UploadObjectBounds = (FVector4f*)DistanceFieldSceneData.UploadHeightFieldBoundsBuffer.Add_GetRef(PrimitiveIndex);
811     Объявляет — UTexture2D* HeightNormalTexture;
812     Объявляет — UTexture2D* VisibilityTexture;
813     Объявляет — FHeightfieldComponentDescription HeightFieldCompDesc(Primitive->Proxy->GetLocalToWorld(), Primitive->GetInstanceSceneDataOffset());
814     Вызывает Primitive->Proxy->GetHeightfieldRepresentation(HeightNormalTexture, VisibilityTexture, HeightFieldCompDesc)
816     Объявляет — const bool bInAtlas = HeightNormalTexture && (GHeightFieldTextureAtlas.GetAllocationHandle(HeightNormalTexture) != INDEX_NONE);
819     Объявляет — const FBoxSphereBounds& Bounds = Primitive->Proxy->GetBounds();
820     Объявляет — const FBox BoxBound = Bounds.GetBox();
822     Объявляет — const FDFVector3 AbsoluteWorldPosition(BoxBound.GetCenter());
824     Объявляет — const FVector4f ObjectBoundingSphere(AbsoluteWorldPosition.Low, Bounds.SphereRadius);
826     Объявляет — uint32 Flags = 0;
827     Обновляет Flags операцией |= с bInAtlas ? 1u : 0
829     Объявляет — FVector4f BoxBoundExtentAndFlags((FVector3f)BoxBound.GetExtent(), 0.0f);
830     Записывает в BoxBoundExtentAndFlags.W значение *(const float*)&Flags
832     Записывает в UploadObjectBounds[0] значение AbsoluteWorldPosition.High
833     Записывает в UploadObjectBounds[1] значение ObjectBoundingSphere
834     Записывает в UploadObjectBounds[2] значение BoxBoundExtentAndFlags
837     Объявляет — const FMatrix& LocalToWorld = HeightFieldCompDesc.LocalToWorld;
838     Вызывает check(LocalToWorld.GetMaximumAxisScale() > 0.f)
840     Объявляет — const FDFVector3 WorldPosition(LocalToWorld.GetOrigin());
843     Объявляет — FMatrix LocalToRelativeWorld = FDFMatrix::MakeToRelativeWorldMatrixDouble(FVector(WorldPosition.High), LocalToWorld);
845     Записывает в UploadObjectData[0] значение WorldPosition.High
847     Объявляет — const FMatrix44f WorldToLocalT = FMatrix44f(LocalToRelativeWorld.Inverse().GetTransposed());
848     Записывает в UploadObjectData[1] значение *(const FVector4f*)&WorldToLocalT.M[0]
849     Записывает в UploadObjectData[2] значение *(const FVector4f*)&WorldToLocalT.M[1]
850     Записывает в UploadObjectData[3] значение *(const FVector4f*)&WorldToLocalT.M[2]
852     Объявляет — const FIntRect& HeightFieldRect = HeightFieldCompDesc.HeightfieldRect;
853     Объявляет — const float WorldToLocalScale = FMath::Min3( WorldToLocalT.GetColumn(0).Size(), WorldToLocalT.GetColumn(1).Size(), WorldToLocalT.GetColumn(2).Size());
857     Записывает в UploadObjectData[4] значение FVector4f(HeightFieldRect.Width(), HeightFieldRect.Height(), WorldToLocalScale, 0.f)
859     Объявляет — FVector4f HeightUVScaleBias(ForceInitToZero);
860     Если (HeightNormalTexture)
862       Объявляет — const uint32 HeightNormalTextureHandle = GHeightFieldTextureAtlas.GetAllocationHandle(HeightNormalTexture);
863       Если (HeightNormalTextureHandle != INDEX_NONE)
865         Объявляет — const FVector4f HeightFieldScaleBias = HeightFieldCompDesc.HeightfieldScaleBias;
866         Вызывает check(HeightFieldScaleBias.Y >= 0.f && HeightFieldScaleBias.Z >= 0.f && HeightFieldScaleBias.W >= 0.f)
868         Объявляет — const FVector4f ScaleBias = GHeightFieldTextureAtlas.GetAllocationScaleBias(HeightNormalTextureHandle);
869         Вызывает HeightUVScaleBias.Set(FMath::Abs(HeightFieldScaleBias.X) * ScaleBias.X, HeightFieldScaleBias.Y * ScaleBias.Y, HeightFieldScaleBias.Z * ScaleBias.X + ScaleBias.Z, HeightFieldScaleBias.W * ScaleBias.Y + ScaleBias.W)
875     Записывает в UploadObjectData[5] значение HeightUVScaleBias
877     Объявляет — FVector4f VisUVScaleBias(ForceInitToZero);
878     Если (VisibilityTexture)
880       Объявляет — const uint32 VisHandle = GHFVisibilityTextureAtlas.GetAllocationHandle(VisibilityTexture);
881       Если (VisHandle != INDEX_NONE)
883         Объявляет — const FVector4f ScaleBias = GHFVisibilityTextureAtlas.GetAllocationScaleBias(VisHandle);
884         Записывает в VisUVScaleBias значение FVector4f(1.f / HeightFieldRect.Width() * ScaleBias.X, 1.f / HeightFieldRect.Height() * ScaleBias.Y, ScaleBias.Z, ScaleBias.W)
887     Записывает в UploadObjectData[6] значение VisUVScaleBias
890   Вызывает DistanceFieldSceneData.UploadHeightFieldDataBuffer.ResourceUploadTo(GraphBuilder, HeightfieldObjectDataBuffer)
891   Вызывает DistanceFieldSceneData.UploadHeightFieldBoundsBuffer.ResourceUploadTo(GraphBuilder, HeightfieldObjectBoundsBuffer)
```

<a id="sym-1529044"></a>

## ProcessPendingHeightFieldPrimitiveAddAndRemoveOps

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 895 · function

```
void ProcessPendingHeightFieldPrimitiveAddAndRemoveOps(FScene * Scene,TArray<uint32> & IndicesToUpdateInHeightFieldObjectBuffers)
```

AST · строки 895–974

```
897 Объявляет — FDistanceFieldSceneData& SceneData = Scene->DistanceFieldSceneData;
899 Если (SceneData.HeightFieldObjectBuffers)
902   Вызывает IndicesToUpdateInHeightFieldObjectBuffers.Reserve(SceneData.PendingHeightFieldAddOps.Num() + SceneData.PendingHeightFieldRemoveOps.Num())
905 Вызывает check(SceneData.PendingHeightFieldRemoveOps.Num() <= SceneData.HeightfieldPrimitives.Num())
910 Объявляет — TArray<int32, SceneRenderingAllocator> PendingRemoveIndices;
911 Цикл — for (int32 Idx = 0; Idx < SceneData.PendingHeightFieldRemoveOps.Num(); ++Idx)
913   Объявляет — const FHeightFieldPrimitiveRemoveInfo& RemoveInfo = SceneData.PendingHeightFieldRemoveOps[Idx];
915   Вызывает checkf(RemoveInfo.DistanceFieldInstanceIndices.Num() == 1, TEXT("Heightfield primitives should only have one distance field instance"))
916   Вызывает PendingRemoveIndices.Add(RemoveInfo.DistanceFieldInstanceIndices[0])
918   Объявляет — const FGlobalDFCacheType CacheType = RemoveInfo.bOftenMoving ? GDF_Full : GDF_MostlyStatic;
919   Вызывает AddModifiedBounds(SceneData, CacheType, RemoveInfo.WorldBounds)
922 Вызывает SceneData.PendingHeightFieldRemoveOps.Reset()
925 Вызывает PendingRemoveIndices.Sort(TGreater<int32>())
927 Объявляет — const int32 HeightfieldPrimitivesSizeAfterRemoves = SceneData.HeightfieldPrimitives.Num() - PendingRemoveIndices.Num();
928 Вызывает check(HeightfieldPrimitivesSizeAfterRemoves >= 0)
931 Перебор — for (int32 RemoveIndex : PendingRemoveIndices)
933   Объявляет — const int32 MoveFromIndex = SceneData.HeightfieldPrimitives.Num() - 1;
934   Объявляет — FPrimitiveSceneInfo* PrimitiveBeingMoved = SceneData.HeightfieldPrimitives[MoveFromIndex];
936   Если (RemoveIndex != MoveFromIndex)
939     Вызывает checkf(PrimitiveBeingMoved && PrimitiveBeingMoved->DistanceFieldInstanceIndices.Num() == 1, TEXT("Heightfield primitives should only have one distance field instance"))
940     Записывает в PrimitiveBeingMoved->DistanceFieldInstanceIndices[0] значение RemoveIndex
943     Если (SceneData.HeightFieldObjectBuffers && RemoveIndex < HeightfieldPrimitivesSizeAfterRemoves)
945       Вызывает IndicesToUpdateInHeightFieldObjectBuffers.Add(RemoveIndex)
949   Вызывает SceneData.HeightfieldPrimitives.RemoveAtSwap(RemoveIndex)
952 Вызывает PendingRemoveIndices.Reset()
956 Перебор — for (FPrimitiveSceneInfo* Primitive : SceneData.PendingHeightFieldAddOps)
958   Вызывает check(Primitive->DistanceFieldInstanceIndices.IsEmpty())
960   Объявляет — const int32 AddIndex = SceneData.HeightfieldPrimitives.Add(Primitive);
961   Вызывает Primitive->DistanceFieldInstanceIndices.Add(AddIndex)
963   Если (SceneData.HeightFieldObjectBuffers)
965     Вызывает IndicesToUpdateInHeightFieldObjectBuffers.Add(AddIndex)
968   Объявляет — const FGlobalDFCacheType CacheType = Primitive->Proxy->IsOftenMoving() ? GDF_Full : GDF_MostlyStatic;
969   Объявляет — const FBoxSphereBounds& Bounds = Primitive->Proxy->GetBounds();
970   Вызывает AddModifiedBounds(SceneData, CacheType, Bounds.GetBox())
973 Вызывает SceneData.PendingHeightFieldAddOps.Reset()
```

<a id="sym-1529045"></a>

## PrepareDistanceFieldScene

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 976 · function

```
void PrepareDistanceFieldScene(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,const FSceneRenderUpdateInputs & SceneUpdateInputs)
```

AST · строки 976–1053

```
978 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, PrepareDistanceFieldScene)
979 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneRenderer::PrepareDistanceFieldScene)
980 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PrepareDistanceFieldScene)
981 Вызывает LLM_SCOPE_BYTAG(DistanceFields)
982 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
983 Вызывает RDG_RHI_EVENT_SCOPE_STAT(GraphBuilder, DistanceFields, "DistanceFields")
985 Объявляет — extern bool ShouldPrepareDistanceFieldScene(const FSceneRenderUpdateInputs & SceneUpdateInputs);
986 Объявляет — extern bool ShouldPrepareGlobalDistanceField(const FSceneRenderer*);
987 Объявляет — extern bool ShouldPrepareHeightFieldScene(const FSceneRenderUpdateInputs& SceneUpdateInputs);
989 Объявляет — const bool bShouldPrepareHeightFieldScene = ShouldPrepareHeightFieldScene(SceneUpdateInputs);
990 Объявляет — const bool bShouldPrepareDistanceFieldScene = ShouldPrepareDistanceFieldScene(SceneUpdateInputs);
992 Если (!bShouldPrepareDistanceFieldScene && !bShouldPrepareHeightFieldScene)
994   Завершает вызов без значения
997 Объявляет — FScene* Scene = SceneUpdateInputs.Scene;
998 Объявляет — FDistanceFieldSceneData& DistanceFieldSceneData = Scene->DistanceFieldSceneData;
1000 Объявляет — TArray<uint32> IndicesToUpdateInHeightFieldObjectBuffers;
1002 Вызывает ProcessPendingHeightFieldPrimitiveAddAndRemoveOps(Scene, IndicesToUpdateInHeightFieldObjectBuffers)
1004 Если (bShouldPrepareHeightFieldScene)
1006   Объявляет — extern int32 GHFShadowQuality;
1007   Если (GHFShadowQuality > 2)
1009     Вызывает GHFVisibilityTextureAtlas.UpdateAllocations(GraphBuilder, SceneUpdateInputs.FeatureLevel)
1011   Вызывает GHeightFieldTextureAtlas.UpdateAllocations(GraphBuilder, SceneUpdateInputs.FeatureLevel)
1013   Вызывает UpdateGlobalHeightFieldObjectBuffers(GraphBuilder, IndicesToUpdateInHeightFieldObjectBuffers, DistanceFieldSceneData)
1015 Иначе
1015   Если (DistanceFieldSceneData.HeightFieldObjectBuffers)
1018     Операция — delete DistanceFieldSceneData.HeightFieldObjectBuffers
1019     Записывает в DistanceFieldSceneData.HeightFieldObjectBuffers значение nullptr
1020     Записывает в DistanceFieldSceneData.HeightFieldAtlasGeneration значение 0
1021     Записывает в DistanceFieldSceneData.HFVisibilityAtlasGenerattion значение 0
1024 Если (bShouldPrepareDistanceFieldScene)
1026   Объявляет — TArray<FDistanceFieldAssetMipId> DistanceFieldAssetAdds;
1027   Объявляет — TArray<FSetElementId> DistanceFieldAssetRemoves;
1028   Вызывает DistanceFieldSceneData.UpdateDistanceFieldObjectBuffers(GraphBuilder, ExternalAccessQueue, Scene, DistanceFieldAssetAdds, DistanceFieldAssetRemoves)
1030   Вызывает DistanceFieldSceneData.UpdateDistanceFieldAtlas(GraphBuilder, ExternalAccessQueue, SceneUpdateInputs, DistanceFieldAssetAdds, DistanceFieldAssetRemoves)
1032   Вызывает SceneUpdateInputs.ForEachView([&] (const FSceneRenderer* Renderer, FViewInfo& View) { if (ShouldPrepareGlobalDistanceField(Renderer)) { RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask); float OcclusionMaxDistance = Scene->DefaultMaxDistanceFieldOcclusionDistance; // Use the skylight's max distance if there is one if (Scene->SkyLight && Scene->SkyLight->bCastShadows && !Scene->SkyLight->bWantsStaticShadowing) { OcclusionMaxDistance = Scene->SkyLight->OcclusionMaxDistance; } const bool bUseLumenGlobalDistanceFieldSettings = Renderer->IsLumenEnabled(View) && Lumen::IsUsingGlobalSDF(*View.Family); UpdateGlobalDistanceFieldVolume(GraphBuilder, ExternalAccessQueue, View, Scene, OcclusionMaxDistance, bUseLumenGlobalDistanceFieldSettings, View.GlobalDistanceFieldInfo); } return true; })
```

<a id="sym-1529046"></a>

## PrepareDistanceFieldScene::__anonde188f1c0402

Source/Runtime/Renderer/Private/DistanceFieldObjectManagement.cpp, строка 1033 · function

```
PrepareDistanceFieldScene::__anonde188f1c0402(const FSceneRenderer* Renderer, FViewInfo& View)
```

Лямбда AST · строки 1033–1051

```
1032 Захват лямбды — [&]
1034 Если (ShouldPrepareGlobalDistanceField(Renderer))
1036   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
1038   Объявляет — float OcclusionMaxDistance = Scene->DefaultMaxDistanceFieldOcclusionDistance;
1041   Если (Scene->SkyLight && Scene->SkyLight->bCastShadows && !Scene->SkyLight->bWantsStaticShadowing)
1043     Записывает в OcclusionMaxDistance значение Scene->SkyLight->OcclusionMaxDistance
1046   Объявляет — const bool bUseLumenGlobalDistanceFieldSettings = Renderer->IsLumenEnabled(View) && Lumen::IsUsingGlobalSDF(*View.Family);
1048   Вызывает UpdateGlobalDistanceFieldVolume(GraphBuilder, ExternalAccessQueue, View, Scene, OcclusionMaxDistance, bUseLumenGlobalDistanceFieldSettings, View.GlobalDistanceFieldInfo)
1050 Возвращает true
```

<a id="sym-1529047"></a>

## GetBufferSizeForConeTracing

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 55 · function

```
FIntPoint GetBufferSizeForConeTracing(const FViewInfo & View)
```

AST · строки 55–59

```
57 Объявляет — const FIntPoint ConeTracingBufferSize = FIntPoint::DivideAndRoundDown(GetBufferSizeForAO(View), GConeTraceDownsampleFactor);
58 Возвращает FIntPoint(FMath::Max(ConeTracingBufferSize.X, 1), FMath::Max(ConeTracingBufferSize.Y, 1))
```

<a id="sym-1529048"></a>

## DistanceFieldAOUseHistory

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 70 · prototype

```
bool DistanceFieldAOUseHistory(const FViewInfo & View)
```

Реализация для этой записи пока не установлена.

<a id="sym-1529049"></a>

## ShouldCompileDFScreenGridLightingShaders

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 72 · function

```
bool ShouldCompileDFScreenGridLightingShaders(EShaderPlatform ShaderPlatform)
```

Возвращает результат ShouldCompileDistanceFieldAOShaders с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает ShouldCompileDistanceFieldAOShaders(ShaderPlatform)
```

<a id="sym-1529050"></a>

## GetJitterOffset

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 77 · function

```
FVector2f GetJitterOffset(const FViewInfo & View)
```

AST · строки 77–85

```
79 Если (GAOUseJitter && DistanceFieldAOUseHistory(View))
81   Возвращает JitterOffsets[View.GetDistanceFieldTemporalSampleIndex()] * GConeTraceDownsampleFactor
84 Возвращает FVector2f(0, 0)
```

<a id="sym-1529051"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 89 · function

```
SHADER_PARAMETER(float,BentNormalNormalizeFactor)
```

Границы Ctags · строки 89–117

```
94 Объявляет — TArray<FVector, TInlineAllocator<9> > SampleDirections;
95 Вызывает GetSpacedVectors(FrameNumber, SampleDirections)
97 Объявляет — FVector UnoccludedVector(0);
98 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumConeSampleDirections; SampleIndex++)
100   Обновляет UnoccludedVector операцией += с SampleDirections[SampleIndex]
106 Объявляет — const float ConeSampleAverageSize = (UnoccludedVector / NumConeSampleDirections).Size();
108 Объявляет — FAOSampleParameters ShaderParameters;
109 Записывает в ShaderParameters.BentNormalNormalizeFactor значение ConeSampleAverageSize ? 1.0f / ConeSampleAverageSize : 0.f
111 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumConeSampleDirections; SampleIndex++)
113   Записывает в ShaderParameters.SampleDirections[SampleIndex] значение FVector3f(SampleDirections[SampleIndex])
116 Возвращает ShaderParameters
```

<a id="sym-1529052"></a>

## SHADER_PARAMETER_RDG_TEXTURE

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 120 · function

```
FScreenGridParameters, SHADER_PARAMETER_RDG_TEXTURE(Texture2D,DistanceFieldNormalTexture)
```

Границы Ctags · строки 120–137

```
128 Объявляет — const FIntPoint DownsampledBufferSize = GetBufferSizeForAO(View);
130 Объявляет — FScreenGridParameters ShaderParameters;
131 Записывает в ShaderParameters.DistanceFieldNormalTexture значение DistanceFieldNormal
132 Записывает в ShaderParameters.DistanceFieldNormalSampler значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
133 Записывает в ShaderParameters.BaseLevelTexelSize значение FVector2f(1.0f / DownsampledBufferSize.X, 1.0f / DownsampledBufferSize.Y)
134 Записывает в ShaderParameters.JitterOffset значение GetJitterOffset(View)
136 Возвращает ShaderParameters
```

<a id="sym-1529053"></a>

## FConeTraceScreenGridObjectOcclusionCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 142 · prototype

```
FConeTraceScreenGridObjectOcclusionCS::DECLARE_GLOBAL_SHADER(FConeTraceScreenGridObjectOcclusionCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529054"></a>

## FConeTraceScreenGridObjectOcclusionCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 143 · prototype

```
FConeTraceScreenGridObjectOcclusionCS::SHADER_USE_PARAMETER_STRUCT(FConeTraceScreenGridObjectOcclusionCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529055"></a>

## FConeTraceScreenGridObjectOcclusionCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 165 · function

```
bool FConeTraceScreenGridObjectOcclusionCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDFScreenGridLightingShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает ShouldCompileDFScreenGridLightingShaders(Parameters.Platform)
```

<a id="sym-1529056"></a>

## FConeTraceScreenGridObjectOcclusionCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 170 · function

```
void FConeTraceScreenGridObjectOcclusionCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 170–177

```
172 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
173 Вызывает TileIntersectionModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
176 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_StandardOptimization)
```

<a id="sym-1529057"></a>

## FConeTraceScreenGridGlobalOcclusionCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 187 · prototype

```
FConeTraceScreenGridGlobalOcclusionCS::DECLARE_GLOBAL_SHADER(FConeTraceScreenGridGlobalOcclusionCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529058"></a>

## FConeTraceScreenGridGlobalOcclusionCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 188 · prototype

```
FConeTraceScreenGridGlobalOcclusionCS::SHADER_USE_PARAMETER_STRUCT(FConeTraceScreenGridGlobalOcclusionCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529059"></a>

## FConeTraceScreenGridGlobalOcclusionCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 208 · function

```
bool FConeTraceScreenGridGlobalOcclusionCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDFScreenGridLightingShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает ShouldCompileDFScreenGridLightingShaders(Parameters.Platform)
```

<a id="sym-1529060"></a>

## FConeTraceScreenGridGlobalOcclusionCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 213 · function

```
void FConeTraceScreenGridGlobalOcclusionCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 213–223

```
215 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters,OutEnvironment)
216 Вызывает OutEnvironment.SetDefine(TEXT("CONE_TRACE_GLOBAL_DISPATCH_SIZEX"), GConeTraceGlobalDFTileSize)
217 Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_VISIBILITY_DIRECTLY"), TEXT("1"))
218 Вызывает OutEnvironment.SetDefine(TEXT("TRACE_DOWNSAMPLE_FACTOR"), GConeTraceDownsampleFactor)
219 Вызывает OutEnvironment.SetDefine(TEXT("USE_GLOBAL_DISTANCE_FIELD"), TEXT("1"))
222 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_StandardOptimization)
```

<a id="sym-1529061"></a>

## FCombineConeVisibilityCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 233 · prototype

```
FCombineConeVisibilityCS::DECLARE_GLOBAL_SHADER(FCombineConeVisibilityCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529062"></a>

## FCombineConeVisibilityCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 234 · prototype

```
FCombineConeVisibilityCS::SHADER_USE_PARAMETER_STRUCT(FCombineConeVisibilityCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529063"></a>

## FCombineConeVisibilityCS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 237 · function

```
FParameters, FCombineConeVisibilityCS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Возвращает результат ShouldCompileDFScreenGridLightingShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–249

```
248 Возвращает ShouldCompileDFScreenGridLightingShaders(Parameters.Platform)
```

<a id="sym-1529064"></a>

## FCombineConeVisibilityCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 251 · function

```
void FCombineConeVisibilityCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 251–268

```
253 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters,OutEnvironment)
254 Вызывает OutEnvironment.SetDefine(TEXT("COMBINE_CONES_SIZEX"), GCombineConesSizeX)
255 Вызывает OutEnvironment.SetDefine(TEXT("TRACE_DOWNSAMPLE_FACTOR"), GConeTraceDownsampleFactor)
257 Если (IsMobilePlatform(Parameters.Platform) && !IsMobileDeferredShadingEnabled(Parameters.Platform))
259   Вызывает OutEnvironment.SetDefine(TEXT("ROTATE_WITH_TANGENT"), 0)
261 Иначе
263   Вызывает OutEnvironment.SetDefine(TEXT("ROTATE_WITH_TANGENT"), 1)
267 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_StandardOptimization)
```

<a id="sym-1529065"></a>

## PostProcessBentNormalAOScreenGrid

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 273 · function

```
void PostProcessBentNormalAOScreenGrid(FRDGBuilder & GraphBuilder,const FDistanceFieldAOParameters & Parameters,const FViewInfo & View,const FSceneTextures & SceneTextures,FRDGTextureRef VelocityTexture,FRDGTextureRef BentNormalInterpolation,FRDGTextureRef DistanceFieldNormal,FRDGTextureRef & BentNormalOutput)
```

AST · строки 273–299

```
283 Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
284 Объявляет — FIntRect* DistanceFieldAOHistoryViewRect = ViewState ? &ViewState->DistanceFieldAOHistoryViewRect : nullptr;
285 Объявляет — TRefCountPtr<IPooledRenderTarget>* BentNormalHistoryState = ViewState ? &ViewState->DistanceFieldAOHistoryRT : NULL;
287 Вызывает UpdateHistory( GraphBuilder, View, TEXT("DistanceFieldAOHistory"), SceneTextures, VelocityTexture, DistanceFieldNormal, BentNormalInterpolation, DistanceFieldAOHistoryViewRect, BentNormalHistoryState, BentNormalOutput, Parameters)
```

<a id="sym-1529066"></a>

## FSceneRenderer::RenderDistanceFieldAOScreenGrid

Source/Runtime/Renderer/Private/DistanceFieldScreenGridLighting.cpp, строка 301 · function

```
void FSceneRenderer::RenderDistanceFieldAOScreenGrid(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures,const FViewInfo & View,const FDistanceFieldCulledObjectBufferParameters & CulledObjectBufferParameters,FRDGBufferRef ObjectTilesIndirectArguments,const FTileIntersectionParameters & TileIntersectionParameters,const FDistanceFieldAOParameters & Parameters,FRDGTextureRef DistanceFieldNormal,FRDGTextureRef & OutDynamicBentNormalAO)
```

AST · строки 301–436

```
312 Объявляет — const bool bUseGlobalDistanceField = UseGlobalDistanceField(Parameters) && Scene->DistanceFieldSceneData.NumObjectsInBuffer > 0;
313 Объявляет — const bool bUseObjectDistanceField = UseAOObjectDistanceField();
315 Объявляет — const FIntPoint ConeTraceBufferSize = GetBufferSizeForConeTracing(View);
316 Объявляет — const FIntPoint TileListGroupSize = GetTileListGroupSizeForView(View);
318 Объявляет — FAOScreenGridParameters AOScreenGridParameters;
321 Записывает в AOScreenGridParameters.ScreenGridConeVisibilitySize значение ConeTraceBufferSize
325 Объявляет — FRDGBufferRef ScreenGridConeVisibility = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), NumConeSampleDirections * ConeTraceBufferSize.X * ConeTraceBufferSize.Y), TEXT("ScreenGridConeVisibility"));
326 Записывает в AOScreenGridParameters.RWScreenGridConeVisibility значение GraphBuilder.CreateUAV(ScreenGridConeVisibility, PF_R32_UINT)
327 Записывает в AOScreenGridParameters.ScreenGridConeVisibility значение GraphBuilder.CreateSRV(ScreenGridConeVisibility, PF_R32_UINT)
330 Объявляет — float ConeVisibilityClearValue = 1.0f;
331 Вызывает AddClearUAVPass(GraphBuilder, AOScreenGridParameters.RWScreenGridConeVisibility, *(uint32*)&ConeVisibilityClearValue)
333 Объявляет — const FDistanceFieldSceneData& DistanceFieldSceneData = Scene->DistanceFieldSceneData;
337 Если (bUseGlobalDistanceField)
339   Вызывает check(View.GlobalDistanceFieldInfo.Clipmaps.Num() > 0)
341   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FConeTraceScreenGridGlobalOcclusionCS::FParameters>();
342   Записывает в PassParameters->View значение View.ViewUniformBuffer
343   Записывает в PassParameters->DistanceFieldCulledObjectBuffers значение CulledObjectBufferParameters
344   Записывает в PassParameters->DistanceFieldAtlas значение DistanceField::SetupAtlasParameters(GraphBuilder, DistanceFieldSceneData)
345   Записывает в PassParameters->AOScreenGridParameters значение AOScreenGridParameters
346   Записывает в PassParameters->AOParameters значение DistanceField::SetupAOShaderParameters(Parameters)
347   Записывает в PassParameters->ScreenGridParameters значение SetupScreenGridParameters(View, DistanceFieldNormal)
348   Записывает в PassParameters->GlobalDistanceFieldParameters значение SetupGlobalDistanceFieldParameters(View.GlobalDistanceFieldInfo.ParameterData)
349   Записывает в PassParameters->AOSampleParameters значение SetupAOSampleParameters(View.Family->FrameNumber)
350   Записывает в PassParameters->TileConeDepthRanges значение TileIntersectionParameters.TileConeDepthRanges
351   Записывает в PassParameters->SceneTextures значение SceneTextures.GetSceneTextureShaderParameters(View.FeatureLevel)
351   Операция — ;
352   Записывает в PassParameters->TileListGroupSize значение TileListGroupSize
353   Записывает в PassParameters->TanConeHalfAngle значение FMath::Tan(GAOConeHalfAngle)
355   Объявляет — FConeTraceScreenGridGlobalOcclusionCS::FPermutationDomain PermutationVector;
356   Вызывает PermutationVector.Set<FConeTraceScreenGridGlobalOcclusionCS::FConeTraceObjects>(bUseObjectDistanceField)
358   Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FConeTraceScreenGridGlobalOcclusionCS>(PermutationVector);
360   Объявляет — const uint32 GroupSizeX = FMath::DivideAndRoundUp(ConeTraceBufferSize.X, GConeTraceGlobalDFTileSize);
361   Объявляет — const uint32 GroupSizeY = FMath::DivideAndRoundUp(ConeTraceBufferSize.Y, GConeTraceGlobalDFTileSize);
363   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("ConeTraceGlobal"), ComputeShader, PassParameters, FIntVector(GroupSizeX, GroupSizeY, 1))
366 Если (bUseObjectDistanceField)
368   Вызывает check(!bUseGlobalDistanceField || View.GlobalDistanceFieldInfo.Clipmaps.Num() > 0)
370   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FConeTraceScreenGridObjectOcclusionCS::FParameters>();
371   Записывает в PassParameters->View значение View.ViewUniformBuffer
372   Записывает в PassParameters->DistanceFieldObjectBuffers значение DistanceField::SetupObjectBufferParameters(GraphBuilder, DistanceFieldSceneData)
373   Записывает в PassParameters->DistanceFieldCulledObjectBuffers значение CulledObjectBufferParameters
374   Записывает в PassParameters->DistanceFieldAtlas значение DistanceField::SetupAtlasParameters(GraphBuilder, DistanceFieldSceneData)
375   Записывает в PassParameters->TileIntersectionParameters значение TileIntersectionParameters
376   Записывает в PassParameters->AOScreenGridParameters значение AOScreenGridParameters
377   Записывает в PassParameters->AOParameters значение DistanceField::SetupAOShaderParameters(Parameters)
378   Записывает в PassParameters->ScreenGridParameters значение SetupScreenGridParameters(View, DistanceFieldNormal)
379   Если (bUseGlobalDistanceField)
381     Записывает в PassParameters->GlobalDistanceFieldParameters значение SetupGlobalDistanceFieldParameters(View.GlobalDistanceFieldInfo.ParameterData)
383   Записывает в PassParameters->AOSampleParameters значение SetupAOSampleParameters(View.Family->FrameNumber)
384   Записывает в PassParameters->SceneTextures значение SceneTextures.GetSceneTextureShaderParameters(View.FeatureLevel)
384   Операция — ;
385   Записывает в PassParameters->TanConeHalfAngle значение FMath::Tan(GAOConeHalfAngle)
386   Записывает в PassParameters->ObjectTilesIndirectArguments значение ObjectTilesIndirectArguments
388   Объявляет — FConeTraceScreenGridObjectOcclusionCS::FPermutationDomain PermutationVector;
389   Вызывает PermutationVector.Set<FConeTraceScreenGridObjectOcclusionCS::FUseGlobalDistanceField>(bUseGlobalDistanceField)
390   Вызывает PermutationVector.Set<FConeTraceScreenGridObjectOcclusionCS::FTraverseMips>(GDistanceFieldAOTraverseMips != 0)
392   Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FConeTraceScreenGridObjectOcclusionCS>(PermutationVector);
394   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("ConeTraceObjects"), ComputeShader, PassParameters, ObjectTilesIndirectArguments, 0)
397 Объявляет — FRDGTextureRef DownsampledBentNormal = nullptr;
400 Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(ConeTraceBufferSize, PF_FloatRGBA, FClearValueBinding::None, GFastVRamConfig.DistanceFieldAODownsampledBentNormal | TexCreate_RenderTargetable | TexCreate_UAV | TexCreate_ShaderResource);
401 Записывает в DownsampledBentNormal значение GraphBuilder.CreateTexture(Desc, TEXT("DownsampledBentNormal"))
405 Объявляет — const uint32 GroupSizeX = FMath::DivideAndRoundUp(ConeTraceBufferSize.X, GCombineConesSizeX);
406 Объявляет — const uint32 GroupSizeY = FMath::DivideAndRoundUp(ConeTraceBufferSize.Y, GCombineConesSizeX);
408 Объявляет — const FIntPoint DFNormalBufferSize = GetBufferSizeForAO(View);
409 Объявляет — const FVector2f DFNormalBufferUVMaxValue( (View.ViewRect.Width() / GAODownsampleFactor - 0.5f) / DFNormalBufferSize.X, (View.ViewRect.Height() / GAODownsampleFactor - 0.5f) / DFNormalBufferSize.Y);
413 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FCombineConeVisibilityCS::FParameters>();
414 Записывает в PassParameters->View значение View.ViewUniformBuffer
415 Записывает в PassParameters->AOScreenGridParameters значение AOScreenGridParameters
416 Записывает в PassParameters->ScreenGridParameters значение SetupScreenGridParameters(View, DistanceFieldNormal)
417 Записывает в PassParameters->AOSampleParameters значение SetupAOSampleParameters(View.Family->FrameNumber)
418 Записывает в PassParameters->RWDistanceFieldBentNormal значение GraphBuilder.CreateUAV(DownsampledBentNormal)
419 Записывает в PassParameters->ConeBufferMax значение FIntPoint(ConeTraceBufferSize.X - 1, ConeTraceBufferSize.Y - 1)
420 Записывает в PassParameters->DFNormalBufferUVMax значение DFNormalBufferUVMaxValue
422 Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FCombineConeVisibilityCS>();
424 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("CombineCones"), ComputeShader, PassParameters, FIntVector(GroupSizeX, GroupSizeY, 1))
427 Вызывает PostProcessBentNormalAOScreenGrid( GraphBuilder, Parameters, View, SceneTextures, SceneTextures.Velocity, DownsampledBentNormal, DistanceFieldNormal, OutDynamicBentNormalAO)
```

<a id="sym-1529067"></a>

## GetDFShadowDownsampleFactor

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 148 · function

```
int32 GetDFShadowDownsampleFactor()
```

Выбирает возвращаемое выражение по условию GFullResolutionDFShadowing. При истинном условии вычисляется 1, при ложном — GAODownsampleFactor.

AST · строки 148–151

```
150 Возвращает GFullResolutionDFShadowing ? 1 : GAODownsampleFactor
```

<a id="sym-1529068"></a>

## GetBufferSizeForDFShadows

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 153 · function

```
FIntPoint GetBufferSizeForDFShadows(const FViewInfo & View)
```

AST · строки 153–157

```
156 Возвращает FIntPoint::DivideAndRoundDown(View.GetSceneTexturesConfig().Extent, GetDFShadowDownsampleFactor())
```

<a id="sym-1529069"></a>

## GetScissorRectForDFShadows

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 159 · function

```
FIntRect GetScissorRectForDFShadows(FIntRect ScissorRect)
```

AST · строки 159–163

```
162 Возвращает ScissorRect / GetDFShadowDownsampleFactor()
```

<a id="sym-1529070"></a>

## FCullObjectsForShadowCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 169 · prototype

```
FCullObjectsForShadowCS::DECLARE_GLOBAL_SHADER(FCullObjectsForShadowCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529071"></a>

## FCullObjectsForShadowCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 170 · prototype

```
FCullObjectsForShadowCS::SHADER_USE_PARAMETER_STRUCT(FCullObjectsForShadowCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529072"></a>

## FCullObjectsForShadowCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 189 · function

```
bool FCullObjectsForShadowCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529073"></a>

## FCullObjectsForShadowCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 194 · function

```
void FCullObjectsForShadowCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 194–198

```
196 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters,OutEnvironment)
197 Вызывает OutEnvironment.SetDefine(TEXT("UPDATEOBJECTS_THREADGROUP_SIZE"), UpdateObjectsGroupSize)
```

<a id="sym-1529074"></a>

## FShadowObjectCullVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 205 · prototype

```
FShadowObjectCullVS::DECLARE_GLOBAL_SHADER(FShadowObjectCullVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529075"></a>

## FShadowObjectCullVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 206 · prototype

```
FShadowObjectCullVS::SHADER_USE_PARAMETER_STRUCT(FShadowObjectCullVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529076"></a>

## FShadowObjectCullVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 219 · function

```
bool FShadowObjectCullVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529077"></a>

## FShadowObjectCullPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 229 · prototype

```
FShadowObjectCullPS::DECLARE_GLOBAL_SHADER(FShadowObjectCullPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529078"></a>

## FShadowObjectCullPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 230 · prototype

```
FShadowObjectCullPS::SHADER_USE_PARAMETER_STRUCT(FShadowObjectCullPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529079"></a>

## FShadowObjectCullPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 246 · function

```
bool FShadowObjectCullPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 246–256

```
248 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
249 Если (!PermutationVector.Get<FCompactCulledObjects>() && PermutationVector.Get<FCountingPass>())
252   Возвращает false
255 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529080"></a>

## FShadowObjectCullPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 258 · function

```
void FShadowObjectCullPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters,OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters,OutEnvironment)
```

<a id="sym-1529081"></a>

## GetDFShadowQuality

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 280 · function

```
int32 GetDFShadowQuality()
```

Возвращает результат FMath::Clamp с аргументами GDFShadowQuality, 0, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает FMath::Clamp(GDFShadowQuality, 0, 3)
```

<a id="sym-1529082"></a>

## GetHFShadowQuality

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 285 · function

```
int32 GetHFShadowQuality()
```

Возвращает результат FMath::Clamp с аргументами GHFShadowQuality, 0, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает FMath::Clamp(GHFShadowQuality, 0, 3)
```

<a id="sym-1529083"></a>

## FDistanceFieldShadowingCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 292 · prototype

```
FDistanceFieldShadowingCS::DECLARE_GLOBAL_SHADER(FDistanceFieldShadowingCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529084"></a>

## FDistanceFieldShadowingCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 293 · prototype

```
FDistanceFieldShadowingCS::SHADER_USE_PARAMETER_STRUCT(FDistanceFieldShadowingCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529085"></a>

## FDistanceFieldShadowingCS::RemapPermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 333 · function

```
FPermutationDomain FDistanceFieldShadowingCS::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 333–342

```
335 Если (PermutationVector.Get<FCullingType>() != DFS_DirectionalLightScatterTileCulling)
338   Вызывает PermutationVector.Set<FCompactCulledObjects>(false)
341 Возвращает PermutationVector
```

<a id="sym-1529086"></a>

## FDistanceFieldShadowingCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 344 · function

```
bool FDistanceFieldShadowingCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 344–353

```
346 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
347 Если (RemapPermutation(PermutationVector) != PermutationVector)
349   Возвращает false
352 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529087"></a>

## FDistanceFieldShadowingCS::ShouldPrecachePermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 355 · function

```
EShaderPermutationPrecacheRequest FDistanceFieldShadowingCS::ShouldPrecachePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 355–378

```
357 Объявляет — FPermutationDomain PermutationVector = RemapPermutation(FPermutationDomain(Parameters.PermutationId));
359 Объявляет — EDistanceFieldPrimitiveType PrimitiveType = (EDistanceFieldPrimitiveType)PermutationVector.Get<FPrimitiveType>();
360 Объявляет — const int32 DFShadowQuality = (PrimitiveType == DFPT_HeightField ? GetHFShadowQuality() : GetDFShadowQuality()) - 1;
361 Если (PermutationVector.Get<FShadowQuality>() != DFShadowQuality)
363   Возвращает EShaderPermutationPrecacheRequest::NotUsed
366 Объявляет — extern int32 GDistanceFieldOffsetDataStructure;
367 Если (PermutationVector.Get<FOffsetDataStructure>() != GDistanceFieldOffsetDataStructure)
369   Возвращает EShaderPermutationPrecacheRequest::NotUsed
372 Если (PermutationVector.Get<FCompactCulledObjects>() != (GDFShadowCompactCulledObjects != 0 && (PermutationVector.Get<FCullingType>() == DFS_DirectionalLightScatterTileCulling)))
374   Возвращает EShaderPermutationPrecacheRequest::NotUsed
377 Возвращает EShaderPermutationPrecacheRequest::Precached
```

<a id="sym-1529088"></a>

## FDistanceFieldShadowingCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 380 · function

```
void FDistanceFieldShadowingCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 380–386

```
382 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), GDistanceFieldShadowTileSizeX)
383 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEY"), GDistanceFieldShadowTileSizeY)
384 Вызывает OutEnvironment.SetDefine(TEXT("FORCE_DEPTH_TEXTURE_READS"), 1)
385 Вызывает OutEnvironment.SetDefine(TEXT("PLATFORM_SUPPORTS_TYPED_UAV_LOAD"), (int32)RHISupports4ComponentUAVReadWrite(Parameters.Platform))
```

<a id="sym-1529089"></a>

## FDistanceFieldShadowingUpsamplePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 393 · prototype

```
FDistanceFieldShadowingUpsamplePS::DECLARE_GLOBAL_SHADER(FDistanceFieldShadowingUpsamplePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529090"></a>

## FDistanceFieldShadowingUpsamplePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 394 · prototype

```
FDistanceFieldShadowingUpsamplePS::SHADER_USE_PARAMETER_STRUCT(FDistanceFieldShadowingUpsamplePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529091"></a>

## FDistanceFieldShadowingUpsamplePS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 416 · function

```
bool FDistanceFieldShadowingUpsamplePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529092"></a>

## FDistanceFieldShadowingUpsamplePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 421 · function

```
void FDistanceFieldShadowingUpsamplePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 421–425

```
423 Вызывает OutEnvironment.SetDefine(TEXT("UPSAMPLE_PASS"), 1)
424 Вызывает OutEnvironment.SetDefine(TEXT("FORCE_DEPTH_TEXTURE_READS"), 1)
```

<a id="sym-1529093"></a>

## UseShadowIndirectDraw

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 431 · function

```
bool UseShadowIndirectDraw(EShaderPlatform ShaderPlatform)
```

AST · строки 431–436

```
433 Возвращает IsFeatureLevelSupported(ShaderPlatform, ERHIFeatureLevel::SM5) && !IsVulkanMobilePlatform(ShaderPlatform) && FDataDrivenShaderPlatformInfo::GetSupportsManualVertexFetch(ShaderPlatform)
```

<a id="sym-1529094"></a>

## FShadowTileVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 440 · prototype

```
FShadowTileVS::DECLARE_GLOBAL_SHADER(FShadowTileVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529095"></a>

## FShadowTileVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 441 · prototype

```
FShadowTileVS::SHADER_USE_PARAMETER_STRUCT(FShadowTileVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529096"></a>

## FShadowTileVS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 447 · function

```
FParameters, FShadowTileVS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,ViewUniformBuffer)
```

Границы Ctags · строки 447–454

```
453 Возвращает 8
```

<a id="sym-1529097"></a>

## FShadowTileVS::RemapPermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 456 · function

```
FPermutationDomain FShadowTileVS::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 456–459

```
458 Возвращает PermutationVector
```

<a id="sym-1529098"></a>

## FShadowTileVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 461 · function

```
bool FShadowTileVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 461–464

```
463 Возвращает UseShadowIndirectDraw(Parameters.Platform) && ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529099"></a>

## FShadowTileVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 466 · function

```
void FShadowTileVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 466–471

```
468 Вызывает OutEnvironment.SetDefine(TEXT("SHADOW_TILE_VS"), 1)
469 Вызывает OutEnvironment.SetDefine(TEXT("WORK_TILE_SIZE"), GetTileSize())
470 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1529100"></a>

## FComputeCulledObjectStartOffsetCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 481 · prototype

```
FComputeCulledObjectStartOffsetCS::DECLARE_GLOBAL_SHADER(FComputeCulledObjectStartOffsetCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529101"></a>

## FComputeCulledObjectStartOffsetCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 482 · prototype

```
FComputeCulledObjectStartOffsetCS::SHADER_USE_PARAMETER_STRUCT(FComputeCulledObjectStartOffsetCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529102"></a>

## FComputeCulledObjectStartOffsetCS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 485 · function

```
FParameters, FComputeCulledObjectStartOffsetCS::SHADER_PARAMETER_STRUCT_INCLUDE(FLightTileIntersectionParameters,LightTileIntersectionParameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 485–491

```
490 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529103"></a>

## FComputeCulledObjectStartOffsetCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 493 · function

```
void FComputeCulledObjectStartOffsetCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 493–497

```
495 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters,OutEnvironment)
496 Вызывает OutEnvironment.SetDefine(TEXT("COMPUTE_START_OFFSET_GROUP_SIZE"), ComputeCulledObjectStartOffsetGroupSize)
```

<a id="sym-1529104"></a>

## ScatterObjectsToShadowTiles

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 502 · function

```
void ScatterObjectsToShadowTiles(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FMatrix & WorldToShadowValue,float ShadowBoundingRadius,bool bCountingPass,EDistanceFieldPrimitiveType PrimitiveType,FIntPoint LightTileDimensions,FRDGBufferRef ObjectIndirectArguments,const FDistanceFieldObjectBufferParameters & ObjectBufferParameters,const FDistanceFieldCulledObjectBufferParameters & CulledObjectBufferParameters,const FLightTileIntersectionParameters & LightTileIntersectionParameters)
```

AST · строки 502–589

```
516 Объявляет — FShadowMeshSDFObjectCull* PassParameters = GraphBuilder.AllocParameters<FShadowMeshSDFObjectCull>();
518 Если (GRHIRequiresRenderTargetForPixelShaderUAVs)
520   Объявляет — FRDGTextureDesc DummyDesc = FRDGTextureDesc::Create2D(LightTileDimensions, PF_B8G8R8A8, FClearValueBinding::Black, TexCreate_RenderTargetable);
521   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(GraphBuilder.CreateTexture(DummyDesc, TEXT("Dummy")), ERenderTargetLoadAction::ENoAction)
524 Объявляет — const float MinExpandRadiusValue = (PrimitiveType == DFPT_HeightField ? 0.87f : 1.414f) * ShadowBoundingRadius / FMath::Min(LightTileDimensions.X, LightTileDimensions.Y);
526 Записывает в PassParameters->VS.View значение GetShaderBinding(View.ViewUniformBuffer)
527 Записывает в PassParameters->VS.ObjectBufferParameters значение ObjectBufferParameters
528 Записывает в PassParameters->VS.CulledObjectBufferParameters значение CulledObjectBufferParameters
529 Записывает в PassParameters->VS.TranslatedWorldToShadow значение FMatrix44f(FTranslationMatrix(-View.ViewMatrices.GetPreViewTranslation()) * WorldToShadowValue)
530 Записывает в PassParameters->VS.MinExpandRadius значение MinExpandRadiusValue
531 Записывает в PassParameters->PS.View значение GetShaderBinding(View.ViewUniformBuffer)
532 Записывает в PassParameters->PS.ObjectBufferParameters значение ObjectBufferParameters
533 Записывает в PassParameters->PS.CulledObjectBufferParameters значение CulledObjectBufferParameters
534 Записывает в PassParameters->PS.LightTileIntersectionParameters значение LightTileIntersectionParameters
535 Записывает в PassParameters->PS.TranslatedWorldToShadow значение FMatrix44f(FTranslationMatrix(-View.ViewMatrices.GetPreViewTranslation()) * WorldToShadowValue)
536 Записывает в PassParameters->PS.ObjectExpandScale значение PrimitiveType == DFPT_HeightField ? 0.f : WorldToShadowValue.GetMaximumAxisScale()
538 Записывает в PassParameters->MeshSDFIndirectArgs значение ObjectIndirectArguments
540 Объявляет — FShadowObjectCullVS::FPermutationDomain VSPermutationVector;
541 Вызывает VSPermutationVector.Set< FShadowObjectCullVS::FPrimitiveType >(PrimitiveType)
542 Объявляет — auto VertexShader = View.ShaderMap->GetShader< FShadowObjectCullVS >(VSPermutationVector);
544 Объявляет — FShadowObjectCullPS::FPermutationDomain PermutationVector;
545 Вызывает PermutationVector.Set< FShadowObjectCullPS::FPrimitiveType >(PrimitiveType)
546 Вызывает PermutationVector.Set< FShadowObjectCullPS::FCountingPass >(bCountingPass)
547 Вызывает PermutationVector.Set<FShadowObjectCullPS::FCompactCulledObjects>(GDFShadowCompactCulledObjects != 0)
548 Объявляет — auto PixelShader = View.ShaderMap->GetShader< FShadowObjectCullPS >(PermutationVector);
550 Объявляет — const bool bReverseCulling = View.bReverseCulling;
552 Вызывает ClearUnusedGraphResources(VertexShader, &PassParameters->VS)
553 Вызывает ClearUnusedGraphResources(PixelShader, &PassParameters->PS)
555 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ScatterMeshSDFsToLightGrid %ux%u", LightTileDimensions.X, LightTileDimensions.Y), PassParameters, ERDGPassFlags::Raster, [LightTileDimensions, bReverseCulling, VertexShader, PixelShader, PassParameters](FRDGAsyncTask, FRHICommandList& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); RHICmdList.SetViewport(0, 0, 0.0f, LightTileDimensions.X, LightTileDimensions.Y, 1.0f); // Render backfaces since camera may intersect GraphicsPSOInit.RasterizerState = bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector4(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS); RHICmdList.SetStreamSource(0, GetUnitCubeVertexBuffer(), 0); RHICmdList.DrawIndexedPrimitiveIndirect( GetUnitCubeIndexBuffer(), PassParameters->MeshSDFIndirectArgs->GetIndirectRHICallBuffer(), 0); })
```

<a id="sym-1529105"></a>

## ScatterObjectsToShadowTiles::__anondb8365cc0102

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 560 · function

```
ScatterObjectsToShadowTiles::__anondb8365cc0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 560–587

```
559 Захват лямбды — [LightTileDimensions, bReverseCulling, VertexShader, PixelShader, PassParameters]
561 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
562 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
564 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, LightTileDimensions.X, LightTileDimensions.Y, 1.0f)
567 Записывает в GraphicsPSOInit.RasterizerState значение bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI()
568 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
569 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
570 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
572 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
573 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
574 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
576 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
578 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
579 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
581 Вызывает RHICmdList.SetStreamSource(0, GetUnitCubeVertexBuffer(), 0)
583 Вызывает RHICmdList.DrawIndexedPrimitiveIndirect( GetUnitCubeIndexBuffer(), PassParameters->MeshSDFIndirectArgs->GetIndirectRHICallBuffer(), 0)
```

<a id="sym-1529106"></a>

## AllocateDistanceFieldCulledObjectBuffers

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 591 · function

```
void AllocateDistanceFieldCulledObjectBuffers(FRDGBuilder & GraphBuilder,uint32 MaxObjects,FRDGBufferRef & OutObjectIndirectArguments,FDistanceFieldCulledObjectBufferParameters & OutParameters)
```

AST · строки 591–606

```
597 Вызывает check(MaxObjects > 0)
598 Записывает в OutObjectIndirectArguments значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc<FRHIDrawIndexedIndirectParameters>(), TEXT("DistanceField.ObjectIndirectArguments"))
599 Объявляет — FRDGBufferRef ObjectIndices = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), MaxObjects), TEXT("DistanceField.ObjectIndices"));
601 Записывает в OutParameters.RWObjectIndirectArguments значение GraphBuilder.CreateUAV(OutObjectIndirectArguments, PF_R32_UINT)
602 Записывает в OutParameters.RWCulledObjectIndices значение GraphBuilder.CreateUAV(ObjectIndices)
604 Записывает в OutParameters.ObjectIndirectArguments значение GraphBuilder.CreateSRV(OutObjectIndirectArguments, PF_R32_UINT)
605 Записывает в OutParameters.CulledObjectIndices значение GraphBuilder.CreateSRV(ObjectIndices)
```

<a id="sym-1529107"></a>

## CullDistanceFieldObjectsForLight

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 608 · function

```
void CullDistanceFieldObjectsForLight(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FLightSceneProxy * LightSceneProxy,EDistanceFieldPrimitiveType PrimitiveType,const FMatrix & WorldToShadowValue,int32 NumPlanes,const FPlane * PlaneData,const FVector & PrePlaneTranslation,const FVector4f & ShadowBoundingSphere,float ShadowBoundingRadius,bool bCullingForDirectShadowing,bool bCullHeighfieldsNotInAtlas,const FDistanceFieldObjectBufferParameters & ObjectBufferParameters,FDistanceFieldCulledObjectBufferParameters & CulledObjectBufferParameters,FLightTileIntersectionParameters & LightTileIntersectionParameters)
```

AST · строки 608–748

```
625 Объявляет — const bool bIsHeightfield = PrimitiveType == DFPT_HeightField;
626 Объявляет — const FScene* Scene = (const FScene*)(View.Family->Scene);
627 Объявляет — FRDGBufferRef ObjectIndirectArguments = nullptr;
629 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "CullDistanceFieldObjectsForLight %s", PrimitiveType == DFPT_SignedDistanceField ? TEXT("MeshSDF") : TEXT("Heightfield"))
631 Объявляет — const int32 NumObjectsInBuffer = bIsHeightfield ? ObjectBufferParameters.NumSceneHeightfieldObjects : ObjectBufferParameters.NumSceneObjects;
633 Вызывает AllocateDistanceFieldCulledObjectBuffers( GraphBuilder, FMath::DivideAndRoundUp(NumObjectsInBuffer, 256) * 256, ObjectIndirectArguments, CulledObjectBufferParameters)
639 Вызывает AddClearUAVPass(GraphBuilder, CulledObjectBufferParameters.RWObjectIndirectArguments, 0)
641 Вызывает ensureMsgf(NumPlanes <= MAX_NUM_SHADOW_CONVEX_HULL_PLANES, TEXT("NumPlanes (%d) is expected to be less or equal to %d."), NumPlanes, MAX_NUM_SHADOW_CONVEX_HULL_PLANES)
642 Записывает в NumPlanes значение FMath::Clamp(NumPlanes, 0, MAX_NUM_SHADOW_CONVEX_HULL_PLANES)
645 Объявляет — FCullObjectsForShadowCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCullObjectsForShadowCS::FParameters>();
647 Записывает в PassParameters->View значение View.ViewUniformBuffer
648 Записывает в PassParameters->ObjectBufferParameters значение ObjectBufferParameters
649 Записывает в PassParameters->CulledObjectBufferParameters значение CulledObjectBufferParameters
650 Записывает в PassParameters->ObjectBoundingGeometryIndexCount значение UE_ARRAY_COUNT(GCubeIndices)
651 Записывает в PassParameters->TranslatedWorldToShadow значение FMatrix44f(FTranslationMatrix(-View.ViewMatrices.GetPreViewTranslation()) * WorldToShadowValue)
652 Записывает в PassParameters->NumShadowHullPlanes значение NumPlanes
653 Записывает в PassParameters->ShadowBoundingSphere значение ShadowBoundingSphere
655 Записывает в PassParameters->bDrawNaniteMeshes значение !(LightSceneProxy->UseVirtualShadowMaps() && LightSceneProxy->GetLightType() == LightType_Directional) || !bCullingForDirectShadowing
656 Записывает в PassParameters->bCullHeighfieldsNotInAtlas значение bCullHeighfieldsNotInAtlas
658 Цикл — for (int32 Index = 0; Index < NumPlanes; ++Index)
661   Объявляет — const FPlane4f Plane(PlaneData[Index].TranslateBy(View.ViewMatrices.GetPreViewTranslation() - PrePlaneTranslation));
662   Записывает в PassParameters->ShadowConvexHull[Index] значение FVector4f(FVector3f(Plane), Plane.W)
665 Объявляет — FCullObjectsForShadowCS::FPermutationDomain PermutationVector;
666 Вызывает PermutationVector.Set< FCullObjectsForShadowCS::FPrimitiveType >(PrimitiveType)
667 Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FCullObjectsForShadowCS>(PermutationVector);
669 Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCountWrapped(NumObjectsInBuffer, UpdateObjectsGroupSize);
671 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CullMeshSDFObjectsToFrustum"), ComputeShader, PassParameters, GroupCount)
679 Если (LightSceneProxy->GetLightType() == LightType_Directional && GShadowScatterTileCulling)
682   Объявляет — const float LightTiles = FMath::Min(ShadowBoundingRadius / GShadowCullTileWorldSize + 1.0f, 256.0f);
683   Объявляет — FIntPoint LightTileDimensions(Align(FMath::TruncToInt(LightTiles), 64), Align(FMath::TruncToInt(LightTiles), 64));
685   Объявляет — const bool b16BitObjectIndices = Scene->DistanceFieldSceneData.CanUse16BitObjectIndices();
687   Объявляет — FRDGBufferRef ShadowTileNumCulledObjects = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), LightTileDimensions.X * LightTileDimensions.Y), TEXT("ShadowTileNumCulledObjects"));
688   Записывает в LightTileIntersectionParameters.RWShadowTileNumCulledObjects значение GraphBuilder.CreateUAV(ShadowTileNumCulledObjects, PF_R32_UINT)
689   Записывает в LightTileIntersectionParameters.ShadowTileNumCulledObjects значение GraphBuilder.CreateSRV(ShadowTileNumCulledObjects, PF_R32_UINT)
691   Объявляет — const uint32 MaxNumObjectsPerTile = bIsHeightfield ? GAverageHeightFieldObjectsPerShadowCullTile : GAverageObjectsPerShadowCullTile;
692   Объявляет — FRDGBufferRef ShadowTileArrayData = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(b16BitObjectIndices ? sizeof(uint16) : sizeof(uint32), MaxNumObjectsPerTile * LightTileDimensions.X * LightTileDimensions.Y), TEXT("ShadowTileArrayData"));
693   Записывает в LightTileIntersectionParameters.RWShadowTileArrayData значение GraphBuilder.CreateUAV(ShadowTileArrayData, b16BitObjectIndices ? PF_R16_UINT : PF_R32_UINT)
694   Записывает в LightTileIntersectionParameters.ShadowTileArrayData значение GraphBuilder.CreateSRV(ShadowTileArrayData, b16BitObjectIndices ? PF_R16_UINT : PF_R32_UINT)
695   Записывает в LightTileIntersectionParameters.ShadowTileListGroupSize значение LightTileDimensions
696   Записывает в LightTileIntersectionParameters.ShadowMaxObjectsPerTile значение MaxNumObjectsPerTile
698   Если (GDFShadowCompactCulledObjects != 0)
700     Объявляет — FRDGBufferRef ShadowTileStartOffsets = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), LightTileDimensions.X * LightTileDimensions.Y), TEXT("ShadowTileStartOffsets"));
701     Записывает в LightTileIntersectionParameters.RWShadowTileStartOffsets значение GraphBuilder.CreateUAV(ShadowTileStartOffsets, PF_R32_UINT)
702     Записывает в LightTileIntersectionParameters.ShadowTileStartOffsets значение GraphBuilder.CreateSRV(ShadowTileStartOffsets, PF_R32_UINT)
704     Объявляет — FRDGBufferRef NextStartOffset = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), 1), TEXT("ShadowNextStartOffset"));
705     Записывает в LightTileIntersectionParameters.RWNextStartOffset значение GraphBuilder.CreateUAV(NextStartOffset, PF_R32_UINT)
706     Записывает в LightTileIntersectionParameters.NextStartOffset значение GraphBuilder.CreateSRV(NextStartOffset, PF_R32_UINT)
709     Вызывает AddClearUAVPass(GraphBuilder, LightTileIntersectionParameters.RWShadowTileNumCulledObjects, 0)
712     Вызывает ScatterObjectsToShadowTiles(GraphBuilder, View, WorldToShadowValue, ShadowBoundingRadius, true, PrimitiveType, LightTileDimensions, ObjectIndirectArguments, ObjectBufferParameters, CulledObjectBufferParameters, LightTileIntersectionParameters)
714     Вызывает AddClearUAVPass(GraphBuilder, LightTileIntersectionParameters.RWNextStartOffset, 0)
718     Объявляет — FComputeCulledObjectStartOffsetCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComputeCulledObjectStartOffsetCS::FParameters>();
720     Записывает в PassParameters->LightTileIntersectionParameters значение LightTileIntersectionParameters
721     Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FComputeCulledObjectStartOffsetCS>();
722     Объявляет — uint32 GroupSizeX = FMath::DivideAndRoundUp<int32>(LightTileDimensions.X, ComputeCulledObjectStartOffsetGroupSize);
723     Объявляет — uint32 GroupSizeY = FMath::DivideAndRoundUp<int32>(LightTileDimensions.Y, ComputeCulledObjectStartOffsetGroupSize);
725     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ComputeCulledObjectStartOffset"), ComputeShader, PassParameters, FIntVector(GroupSizeX, GroupSizeY, 1))
733   Иначе
735     Записывает в LightTileIntersectionParameters.RWShadowTileStartOffsets значение nullptr
736     Записывает в LightTileIntersectionParameters.ShadowTileStartOffsets значение nullptr
738     Записывает в LightTileIntersectionParameters.RWNextStartOffset значение nullptr
739     Записывает в LightTileIntersectionParameters.NextStartOffset значение nullptr
743   Вызывает AddClearUAVPass(GraphBuilder, LightTileIntersectionParameters.RWShadowTileNumCulledObjects, 0)
746   Вызывает ScatterObjectsToShadowTiles(GraphBuilder, View, WorldToShadowValue, ShadowBoundingRadius, false, PrimitiveType, LightTileDimensions, ObjectIndirectArguments, ObjectBufferParameters, CulledObjectBufferParameters, LightTileIntersectionParameters)
```

<a id="sym-1529108"></a>

## SupportsDistanceFieldShadows

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 750 · function

```
bool SupportsDistanceFieldShadows(ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform)
```

AST · строки 750–755

```
752 Возвращает GDistanceFieldShadowing && GetDFShadowQuality() > 0 && ShouldCompileDistanceFieldShaders(ShaderPlatform)
```

<a id="sym-1529109"></a>

## SupportsHeightFieldShadows

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 757 · function

```
bool SupportsHeightFieldShadows(ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform)
```

AST · строки 757–763

```
759 Возвращает GHeightFieldShadowing && GetHFShadowQuality() > 0 && FeatureLevel >= ERHIFeatureLevel::SM5 && ShouldCompileDistanceFieldShaders(ShaderPlatform)
```

<a id="sym-1529110"></a>

## ShouldPrepareForDistanceFieldShadows

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 765 · function

```
bool ShouldPrepareForDistanceFieldShadows(const FSceneRenderUpdateInputs & SceneUpdateInputs)
```

AST · строки 765–774

```
767 Если (!SceneUpdateInputs.HasAnyShowFlags([] (const FEngineShowFlags& EngineShowFlags) { return EngineShowFlags.DynamicShadows && EngineShowFlags.RayTracedDistanceFieldShadows; }) || !SupportsDistanceFieldShadows(SceneUpdateInputs.FeatureLevel, SceneUpdateInputs.ShaderPlatform))
770   Возвращает false
773 Возвращает true
```

<a id="sym-1529111"></a>

## ShouldPrepareForDistanceFieldShadows::__anondb8365cc0202

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 767 · function

```
ShouldPrepareForDistanceFieldShadows::__anondb8365cc0202(const FEngineShowFlags& EngineShowFlags)
```

Лямбда AST · строки 767–767

```
767 Захват лямбды — []
767 Возвращает EngineShowFlags.DynamicShadows && EngineShowFlags.RayTracedDistanceFieldShadows
```

<a id="sym-1529112"></a>

## ShouldPrepareHeightFieldScene

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 776 · function

```
bool ShouldPrepareHeightFieldScene(const FSceneRenderUpdateInputs & SceneUpdateInputs)
```

AST · строки 776–780

```
778 Возвращает SceneUpdateInputs.HasAnyShowFlags([](const FEngineShowFlags& ShowFlags) { return ShowFlags.DynamicShadows && !ShowFlags.PathTracing; }) && SupportsHeightFieldShadows(SceneUpdateInputs.FeatureLevel, SceneUpdateInputs.ShaderPlatform)
```

<a id="sym-1529113"></a>

## ShouldPrepareHeightFieldScene::__anondb8365cc0302

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 778 · function

```
ShouldPrepareHeightFieldScene::__anondb8365cc0302(const FEngineShowFlags& ShowFlags)
```

Лямбда AST · строки 778–778

```
778 Захват лямбды — []
778 Возвращает ShowFlags.DynamicShadows && !ShowFlags.PathTracing
```

<a id="sym-1529114"></a>

## GetDistanceFieldShadowRange

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 782 · function

```
void GetDistanceFieldShadowRange(const FProjectedShadowInfo * ProjectedShadowInfo,EDistanceFieldPrimitiveType PrimitiveType,float & OutMinDepth,float & OutMaxDepth)
```

AST · строки 782–796

```
784 Если (ProjectedShadowInfo->bDirectionalLight)
786   Записывает в OutMinDepth значение ProjectedShadowInfo->CascadeSettings.SplitNear - ProjectedShadowInfo->CascadeSettings.SplitNearFadeRegion
787   Записывает в OutMaxDepth значение ProjectedShadowInfo->CascadeSettings.SplitFar
789 Иначе
791   Вызывает check(PrimitiveType != DFPT_HeightField)
793   Записывает в OutMinDepth значение 0.0f
794   Записывает в OutMaxDepth значение HALF_WORLD_MAX
```

<a id="sym-1529115"></a>

## RayTraceShadows

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 798 · function

```
void RayTraceShadows(FRDGBuilder & GraphBuilder,bool bAsyncCompute,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef OutputTexture,const FViewInfo & View,const FIntRect & ScissorRect,const FIntRect & DownsampledScissorRect,const FDistanceFieldSceneData & DistanceFieldSceneData,const FProjectedShadowInfo * ProjectedShadowInfo,EDistanceFieldPrimitiveType PrimitiveType,bool bHasPrevOutput,FRDGTextureRef PrevOutputTexture,const FDistanceFieldObjectBufferParameters & ObjectBufferParameters,const FDistanceFieldCulledObjectBufferParameters & CulledObjectBufferParameters,const FLightTileIntersectionParameters & LightTileIntersectionParameters)
```

AST · строки 798–909

```
815 Объявляет — const int32 DFShadowQuality = (PrimitiveType == DFPT_HeightField ? GetHFShadowQuality() : GetDFShadowQuality()) - 1;
816 Вызывает check(DFShadowQuality >= 0)
818 Объявляет — EDistanceFieldShadowingType DistanceFieldShadowingType;
820 Если (ProjectedShadowInfo->bDirectionalLight && GShadowScatterTileCulling)
822   Записывает в DistanceFieldShadowingType значение DFS_DirectionalLightScatterTileCulling
824 Иначе
824   Если (ProjectedShadowInfo->bDirectionalLight)
826     Записывает в DistanceFieldShadowingType значение DFS_DirectionalLightTiledCulling
828   Иначе
830     Записывает в DistanceFieldShadowingType значение DFS_PointLightTiledCulling
833 Вызывает check(DistanceFieldShadowingType != DFS_PointLightTiledCulling || PrimitiveType != DFPT_HeightField)
835 Объявляет — FHeightFieldAtlasParameters HeightFieldAtlasParameters;
836 Записывает в HeightFieldAtlasParameters.HeightFieldTexture значение GHeightFieldTextureAtlas.GetAtlasTexture(GraphBuilder)
837 Записывает в HeightFieldAtlasParameters.HFVisibilityTexture значение GHFVisibilityTextureAtlas.GetAtlasTexture(GraphBuilder)
840 Объявляет — FDistanceFieldShadowingCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FDistanceFieldShadowingCS::FParameters>();
842 Записывает в PassParameters->RWShadowFactors значение GraphBuilder.CreateUAV(OutputTexture)
843 Записывает в PassParameters->View значение View.ViewUniformBuffer
844 Записывает в PassParameters->SceneTextures значение SceneTextures.GetSceneTextureShaderParameters(View.GetFeatureLevel())
846 Объявляет — const FLightSceneProxy& LightProxy = *(ProjectedShadowInfo->GetLightSceneInfo().Proxy);
847 Объявляет — FLightRenderParameters LightParameters;
848 Вызывает LightProxy.GetLightShaderParameters(LightParameters)
850 Записывает в PassParameters->LightDirection значение LightParameters.Direction
851 Записывает в PassParameters->LightTranslatedPositionAndInvRadius значение FVector4f(FVector3f(LightParameters.WorldPosition + View.ViewMatrices.GetPreViewTranslation()), LightParameters.InvRadius)
853 Записывает в PassParameters->LightSourceRadius значение LightParameters.SourceRadius == 0 ? 20 : FMath::Clamp(LightParameters.SourceRadius, .001f, 1.0f / (4 * LightParameters.InvRadius))
854 Записывает в PassParameters->RayStartOffsetDepthScale значение LightProxy.GetRayStartOffsetDepthScale()
856 Объявляет — const bool bHeightfield = PrimitiveType == DFPT_HeightField;
857 Объявляет — const float MaxLightAngle = bHeightfield ? 45.0f : 5.0f;
858 Объявляет — const float MinLightAngle = bHeightfield ? FMath::Min(GMinDirectionalLightAngleForRTHF, MaxLightAngle) : 0.001f;
859 Объявляет — const float LightSourceAngle = FMath::Clamp(LightProxy.GetLightSourceAngle(), MinLightAngle, MaxLightAngle) * PI / 180.0f;
860 Записывает в PassParameters->TanLightAngleAndNormalThreshold значение FVector3f(FMath::Tan(LightSourceAngle), FMath::Cos(PI / 2 + LightSourceAngle), LightProxy.GetTraceDistance())
861 Записывает в PassParameters->ScissorRectMinAndSize значение FIntRect(ScissorRect.Min, ScissorRect.Size())
862 Записывает в PassParameters->ObjectBufferParameters значение ObjectBufferParameters
863 Записывает в PassParameters->CulledObjectBufferParameters значение CulledObjectBufferParameters
864 Записывает в PassParameters->LightTileIntersectionParameters значение LightTileIntersectionParameters
865 Записывает в PassParameters->DistanceFieldAtlasParameters значение DistanceField::SetupAtlasParameters(GraphBuilder, DistanceFieldSceneData)
866 Записывает в PassParameters->HeightFieldAtlasParameters значение HeightFieldAtlasParameters
867 Записывает в PassParameters->TranslatedWorldToShadow значение FMatrix44f(FTranslationMatrix(ProjectedShadowInfo->PreShadowTranslation - View.ViewMatrices.GetPreViewTranslation()) * FMatrix(ProjectedShadowInfo->TranslatedWorldToClipInnerMatrix))
868 Записывает в PassParameters->TwoSidedMeshDistanceBiasScale значение GDFShadowTwoSidedMeshDistanceBiasScale
869 Записывает в PassParameters->Substrate значение Substrate::BindSubstrateGlobalUniformParameters(View)
871 Вызывает GetDistanceFieldShadowRange(ProjectedShadowInfo, PrimitiveType, PassParameters->MinDepth, PassParameters->MaxDepth)
873 Записывает в PassParameters->DownsampleFactor значение GetDFShadowDownsampleFactor()
874 Объявляет — const FIntPoint OutputBufferSize = OutputTexture->Desc.Extent;
875 Записывает в PassParameters->InvOutputBufferSize значение FVector2f(1.f / OutputBufferSize.X, 1.f / OutputBufferSize.Y)
876 Записывает в PassParameters->ShadowFactorsTexture значение PrevOutputTexture
877 Записывает в PassParameters->ShadowFactorsSampler значение TStaticSamplerState<>::GetRHI()
878 Записывает в PassParameters->ScreenToView значение FMatrix44f(View.ViewMatrices.GetScreenToClipMatrix() * View.ViewMatrices.GetClipToTranslatedWorld() * View.ViewMatrices.GetOverriddenTranslatedViewMatrix())
882 Объявляет — FDistanceFieldShadowingCS::FPermutationDomain PermutationVector;
883 Вызывает PermutationVector.Set<FDistanceFieldShadowingCS::FCullingType>((uint32)DistanceFieldShadowingType)
884 Вызывает PermutationVector.Set<FDistanceFieldShadowingCS::FShadowQuality>(DFShadowQuality)
885 Вызывает PermutationVector.Set<FDistanceFieldShadowingCS::FPrimitiveType>(PrimitiveType)
886 Вызывает PermutationVector.Set<FDistanceFieldShadowingCS::FHasPreviousOutput>(bHasPrevOutput)
887 Объявляет — extern int32 GDistanceFieldOffsetDataStructure;
888 Вызывает PermutationVector.Set<FDistanceFieldShadowingCS::FOffsetDataStructure>(GDistanceFieldOffsetDataStructure)
889 Вызывает PermutationVector.Set<FDistanceFieldShadowingCS::FCompactCulledObjects>(GDFShadowCompactCulledObjects != 0)
890 Вызывает PermutationVector.Set<FDistanceFieldShadowingCS::FCullingSubSampleDepth>(GDFShadowCullingSubsampleDepth)
891 Вызывает PermutationVector.Set<FDistanceFieldShadowingCS::FStereoRendering>(GEngine && GEngine->IsStereoscopic3D())
893 Записывает в PermutationVector значение FDistanceFieldShadowingCS::RemapPermutation(PermutationVector)
895 Объявляет — auto ComputeShader = View.ShaderMap->GetShader< FDistanceFieldShadowingCS >(PermutationVector);
897 Объявляет — uint32 GroupSizeX = FMath::DivideAndRoundUp(DownsampledScissorRect.Size().X, GDistanceFieldShadowTileSizeX);
898 Объявляет — uint32 GroupSizeY = FMath::DivideAndRoundUp(DownsampledScissorRect.Size().Y, GDistanceFieldShadowTileSizeY);
899 Записывает в PassParameters->NumGroups значение FVector2f(GroupSizeX, GroupSizeY)
901 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("DistanceFieldShadowing %ux%u", GroupSizeX * GDistanceFieldShadowTileSizeX, GroupSizeY * GDistanceFieldShadowTileSizeY), bAsyncCompute ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute, ComputeShader, PassParameters, FIntVector(GroupSizeX, GroupSizeY, 1))
```

<a id="sym-1529116"></a>

## FProjectedShadowInfo::RenderRayTracedDistanceFieldProjection

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 911 · function

```
FScreenPassTexture FProjectedShadowInfo::RenderRayTracedDistanceFieldProjection(FRDGBuilder & GraphBuilder,bool bAsyncCompute,const FMinimalSceneTextures & SceneTextures,const FViewInfo & View,const FIntRect & ScissorRect)
```

AST · строки 911–1113

```
918 Объявляет — DistanceFieldShadowViewGPUData& SDFShadowViewGPUData = CachedDistanceFieldShadowViewGPUData.FindOrAdd(&View);
920 Объявляет — FIntRect DownsampledScissorRect = GetScissorRectForDFShadows(ScissorRect);
923 Записывает в DownsampledScissorRect значение DownsampledScissorRect - DownsampledScissorRect.Min
925 Если (SDFShadowViewGPUData.RayTracedShadowsTexture)
928   Возвращает FScreenPassTexture(SDFShadowViewGPUData.RayTracedShadowsTexture, DownsampledScissorRect)
931 Если (DownsampledScissorRect.Area() <= 0)
934   Возвращает FScreenPassTexture()
937 Объявляет — const bool bDFShadowSupported = SupportsDistanceFieldShadows(View.GetFeatureLevel(), View.GetShaderPlatform());
938 Объявляет — const bool bHFShadowSupported = SupportsHeightFieldShadows(View.GetFeatureLevel(), View.GetShaderPlatform());
939 Объявляет — const FScene* Scene = (const FScene*)(View.Family->Scene);
941 Если (bDFShadowSupported && View.Family->EngineShowFlags.RayTracedDistanceFieldShadows)
943   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BeginRenderRayTracedDistanceFieldShadows)
944   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "BeginRayTracedDistanceFieldShadow")
946   Если (Scene->DistanceFieldSceneData.NumObjectsInBuffer > 0)
948     Вызывает ensure(!Scene->DistanceFieldSceneData.HasPendingOperations())
950     Объявляет — FDistanceFieldObjectBufferParameters ObjectBufferParameters = DistanceField::SetupObjectBufferParameters(GraphBuilder, Scene->DistanceFieldSceneData);
952     Если (SDFShadowViewGPUData.SDFCulledObjectBufferParameters == nullptr)
954       Объявляет — int32 NumPlanes = 0;
955       Объявляет — const FPlane* PlaneData = NULL;
956       Объявляет — FVector4f ShadowBoundingSphere = FVector4f::Zero();
957       Объявляет — FVector PrePlaneTranslation = FVector::ZeroVector;
959       Если (bDirectionalLight)
961         Записывает в NumPlanes значение CascadeSettings.ShadowBoundsAccurate.Planes.Num()
962         Записывает в PlaneData значение CascadeSettings.ShadowBoundsAccurate.Planes.GetData()
964       Иначе
964         Если (IsWholeScenePointLightShadow())
966           Записывает в ShadowBoundingSphere значение FVector4f(FVector3f(ShadowBounds.Center + View.ViewMatrices.GetPreViewTranslation()), ShadowBounds.W)
968         Иначе
970           Записывает в NumPlanes значение CasterOuterFrustum.Planes.Num()
971           Записывает в PlaneData значение CasterOuterFrustum.Planes.GetData()
972           Записывает в PrePlaneTranslation значение PreShadowTranslation
975       Объявляет — const FMatrix WorldToShadowValue = FTranslationMatrix(PreShadowTranslation) * FMatrix(TranslatedWorldToClipInnerMatrix);
977       Записывает в SDFShadowViewGPUData.SDFCulledObjectBufferParameters значение GraphBuilder.AllocObject<FDistanceFieldCulledObjectBufferParameters>()
978       Записывает в SDFShadowViewGPUData.SDFLightTileIntersectionParameters значение GraphBuilder.AllocObject<FLightTileIntersectionParameters>()
980       Объявляет — const bool bCullingForDirectShadowing = true;
981       Объявляет — const bool bCullHeighfieldsNotInAtlas = false;
983       Вызывает CullDistanceFieldObjectsForLight( GraphBuilder, View, LightSceneInfo->Proxy, DFPT_SignedDistanceField, WorldToShadowValue, NumPlanes, PlaneData, PrePlaneTranslation, ShadowBoundingSphere, ShadowBounds.W, bCullingForDirectShadowing, bCullHeighfieldsNotInAtlas, ObjectBufferParameters, *SDFShadowViewGPUData.SDFCulledObjectBufferParameters, *SDFShadowViewGPUData.SDFLightTileIntersectionParameters )
1003     Объявляет — const FIntPoint BufferSize = GetBufferSizeForDFShadows(View);
1004     Объявляет — FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(BufferSize, PF_G16R16F, FClearValueBinding::None, TexCreate_UAV | TexCreate_ShaderResource));
1005     Обновляет Desc.Flags операцией |= с GFastVRamConfig.DistanceFieldShadows
1006     Записывает в SDFShadowViewGPUData.RayTracedShadowsTexture значение GraphBuilder.CreateTexture(Desc, TEXT("RayTracedShadows"))
1009     Вызывает RayTraceShadows( GraphBuilder, bAsyncCompute, SceneTextures, SDFShadowViewGPUData.RayTracedShadowsTexture, View, ScissorRect, DownsampledScissorRect, Scene->DistanceFieldSceneData, this, DFPT_SignedDistanceField, false, nullptr, ObjectBufferParameters, *SDFShadowViewGPUData.SDFCulledObjectBufferParameters, *SDFShadowViewGPUData.SDFLightTileIntersectionParameters)
1028 Если (bDirectionalLight && View.Family->EngineShowFlags.RayTracedDistanceFieldShadows && GHeightFieldTextureAtlas.HasAtlasTexture() && Scene->DistanceFieldSceneData.HeightFieldObjectBuffers && Scene->DistanceFieldSceneData.HeightfieldPrimitives.Num() > 0 && bHFShadowSupported)
1035   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BeginRenderRayTracedHeightFieldShadows)
1036   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "BeginRenderRayTracedHeightFieldShadows")
1038   Вызывает check(!Scene->DistanceFieldSceneData.HasPendingHeightFieldOperations())
1040   Объявляет — FDistanceFieldObjectBufferParameters ObjectBufferParameters = DistanceField::SetupObjectBufferParameters(GraphBuilder, Scene->DistanceFieldSceneData);
1042   Если (SDFShadowViewGPUData.HeightFieldCulledObjectBufferParameters == nullptr)
1044     Объявляет — const int32 NumPlanes = CascadeSettings.ShadowBoundsAccurate.Planes.Num();
1045     Объявляет — const FPlane* PlaneData = CascadeSettings.ShadowBoundsAccurate.Planes.GetData();
1046     Объявляет — FVector PrePlaneTranslation = FVector::ZeroVector;
1047     Объявляет — const FVector4f ShadowBoundingSphere = FVector4f::Zero();
1048     Объявляет — const FMatrix WorldToShadowValue = FTranslationMatrix(PreShadowTranslation) * FMatrix(TranslatedWorldToClipInnerMatrix);
1050     Записывает в SDFShadowViewGPUData.HeightFieldCulledObjectBufferParameters значение GraphBuilder.AllocObject<FDistanceFieldCulledObjectBufferParameters>()
1051     Записывает в SDFShadowViewGPUData.HeightFieldLightTileIntersectionParameters значение GraphBuilder.AllocObject<FLightTileIntersectionParameters>()
1053     Объявляет — const bool bCullingForDirectShadowing = true;
1054     Объявляет — const bool bCullHeighfieldsNotInAtlas = true;
1056     Вызывает CullDistanceFieldObjectsForLight( GraphBuilder, View, LightSceneInfo->Proxy, DFPT_HeightField, WorldToShadowValue, NumPlanes, PlaneData, PrePlaneTranslation, ShadowBoundingSphere, ShadowBounds.W, bCullingForDirectShadowing, bCullHeighfieldsNotInAtlas, ObjectBufferParameters, *SDFShadowViewGPUData.HeightFieldCulledObjectBufferParameters, *SDFShadowViewGPUData.HeightFieldLightTileIntersectionParameters )
1076   Объявляет — const bool bHasPrevOutput = !!SDFShadowViewGPUData.RayTracedShadowsTexture;
1078   Объявляет — FRDGTextureRef PrevOutputTexture = nullptr;
1080   Если (!RHISupports4ComponentUAVReadWrite(View.GetShaderPlatform()))
1082     Записывает в PrevOutputTexture значение SDFShadowViewGPUData.RayTracedShadowsTexture
1083     Записывает в SDFShadowViewGPUData.RayTracedShadowsTexture значение nullptr
1086   Если (!SDFShadowViewGPUData.RayTracedShadowsTexture)
1088     Объявляет — const FIntPoint BufferSize = GetBufferSizeForDFShadows(View);
1089     Объявляет — FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(BufferSize, PF_G16R16F, FClearValueBinding::None, TexCreate_UAV | TexCreate_ShaderResource));
1090     Обновляет Desc.Flags операцией |= с GFastVRamConfig.DistanceFieldShadows
1091     Записывает в SDFShadowViewGPUData.RayTracedShadowsTexture значение GraphBuilder.CreateTexture(Desc, TEXT("RayTracedShadows"))
1094   Вызывает RayTraceShadows( GraphBuilder, bAsyncCompute, SceneTextures, SDFShadowViewGPUData.RayTracedShadowsTexture, View, ScissorRect, DownsampledScissorRect, Scene->DistanceFieldSceneData, this, DFPT_HeightField, bHasPrevOutput, PrevOutputTexture, ObjectBufferParameters, *SDFShadowViewGPUData.HeightFieldCulledObjectBufferParameters, *SDFShadowViewGPUData.HeightFieldLightTileIntersectionParameters)
1112 Возвращает FScreenPassTexture(SDFShadowViewGPUData.RayTracedShadowsTexture, DownsampledScissorRect)
```

<a id="sym-1529117"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 1116 · function

```
FDistanceFieldShadowingUpsample, SHADER_PARAMETER_STRUCT_INCLUDE(FDistanceFieldShadowingUpsamplePS::FParameters,PS)
```

Границы Ctags · строки 1116–1292

```
1133 Вызывает check(ScissorRect.Area() > 0)
1134 Объявляет — const bool bRunTiled = UseShadowIndirectDraw(View.GetShaderPlatform()) && TiledShadowRendering != nullptr;
1136 Объявляет — FScreenPassTexture RayTracedShadowsTexture = RenderRayTracedDistanceFieldProjection(GraphBuilder, false, SceneTextures, View, ScissorRect);
1138 Если (RayTracedShadowsTexture.IsValid())
1140   Объявляет — const FVector2f RayTracedShadowsTextureExtent(RayTracedShadowsTexture.Texture->Desc.Extent);
1141   Объявляет — const FVector2f RayTracedShadowsTextureExtentInverse(1.0f / RayTracedShadowsTextureExtent.X, 1.0f / RayTracedShadowsTextureExtent.Y);
1142   Объявляет — const FVector2f RayTracedShadowsTextureViewportMax(RayTracedShadowsTexture.ViewRect.Max);
1144   Объявляет — FDistanceFieldShadowingUpsample* PassParameters = GraphBuilder.AllocParameters<FDistanceFieldShadowingUpsample>();
1145   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(ScreenShadowMaskTexture, GetLoadActionIfProduced(ScreenShadowMaskTexture, ERenderTargetLoadAction::EClear))
1146   Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneTextures.Depth.Target, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilRead)
1148   Записывает в PassParameters->PS.View значение GetShaderBinding(View.ViewUniformBuffer)
1149   Записывает в PassParameters->PS.SceneTextures значение SceneTextures.GetSceneTextureShaderParameters(View.GetFeatureLevel())
1150   Записывает в PassParameters->PS.ShadowFactorsTexture значение RayTracedShadowsTexture.Texture
1151   Записывает в PassParameters->PS.ShadowFactorsSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1152   Записывает в PassParameters->PS.ScissorRectMinAndSize значение FIntRect(ScissorRect.Min, ScissorRect.Size())
1153   Записывает в PassParameters->PS.ShadowFactorsUVBilinearMax значение (RayTracedShadowsTextureViewportMax - 0.5f) * RayTracedShadowsTextureExtentInverse
1154   Записывает в PassParameters->PS.OneOverDownsampleFactor значение 1.0f / GetDFShadowDownsampleFactor()
1155   Записывает в PassParameters->PS.ShadowFadeFraction значение FadeAlphas[ViewIndex]
1157   Вызывает GetDistanceFieldShadowRange(this, DFPT_SignedDistanceField, PassParameters->PS.MinDepth, PassParameters->PS.MaxDepth)
1159   Если (bDirectionalLight && CascadeSettings.FadePlaneLength > 0)
1161     Записывает в PassParameters->PS.FadePlaneOffset значение CascadeSettings.FadePlaneOffset
1162     Записывает в PassParameters->PS.InvFadePlaneLength значение 1.0f / FMath::Max(CascadeSettings.FadePlaneLength, .00001f)
1164   Иначе
1166     Записывает в PassParameters->PS.FadePlaneOffset значение 0.0f
1167     Записывает в PassParameters->PS.InvFadePlaneLength значение 0.0f
1170   Если (bDirectionalLight && CascadeSettings.SplitNearFadeRegion > 0)
1172     Записывает в PassParameters->PS.NearFadePlaneOffset значение CascadeSettings.SplitNear - CascadeSettings.SplitNearFadeRegion
1173     Записывает в PassParameters->PS.InvNearFadePlaneLength значение 1.0f / FMath::Max(CascadeSettings.SplitNearFadeRegion, .00001f)
1175   Иначе
1177     Записывает в PassParameters->PS.NearFadePlaneOffset значение -1.0f
1178     Записывает в PassParameters->PS.InvNearFadePlaneLength значение 1.0f
1181   Если (bRunTiled)
1183     Записывает в PassParameters->IndirectDrawParameter значение TiledShadowRendering->DrawIndirectParametersBuffer
1184     Записывает в PassParameters->VS.ViewUniformBuffer значение GetShaderBinding(View.ViewUniformBuffer)
1185     Записывает в PassParameters->VS.TileListData значение TiledShadowRendering->TileListDataBufferSRV
1188   Объявляет — FDistanceFieldShadowingUpsamplePS::FPermutationDomain PermutationVector;
1189   Вызывает PermutationVector.Set< FDistanceFieldShadowingUpsamplePS::FUpsample >(GetDFShadowDownsampleFactor() != 1)
1190   Объявляет — auto PixelShader = View.ShaderMap->GetShader< FDistanceFieldShadowingUpsamplePS >(PermutationVector);
1192   Объявляет — const bool bReverseCulling = View.bReverseCulling;
1194   Вызывает ClearUnusedGraphResources(PixelShader, &PassParameters->PS)
1196   Если (bRunTiled)
1198     Вызывает check(TiledShadowRendering->TileSize == FShadowTileVS::GetTileSize())
1200     Объявляет — FShadowTileVS::FPermutationDomain VSPermutationVector;
1201     Вызывает VSPermutationVector.Set<FShadowTileVS::FTileType>(TiledShadowRendering->TileType == FTiledShadowRendering::ETileType::Tile16bits ? 0 : 1)
1202     Объявляет — auto VertexShader = View.ShaderMap->GetShader<FShadowTileVS>(VSPermutationVector);
1203     Вызывает ClearUnusedGraphResources(VertexShader, &PassParameters->VS)
1205     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("TiledUpsample"), PassParameters, ERDGPassFlags::Raster, [this, &View, VertexShader, PixelShader, ScissorRect, bProjectingForForwardShading, PassParameters, bForceRGBModulation](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(ScissorRect.Min.X, ScissorRect.Min.Y, 0.0f, ScissorRect.Max.X, ScissorRect.Max.Y, 1.0f); RHICmdList.SetScissorRect(true, ScissorRect.Min.X, ScissorRect.Min.Y, ScissorRect.Max.X, ScissorRect.Max.Y); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); if (bForceRGBModulation) { // This has the shadow contribution modulate all the channels, e.g. used for water rendering to apply distance field shadow on the main light RGB luminance for the updated depth buffer with water in it. GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_Zero, BF_SourceColor, BO_Add, BF_Zero, BF_One>::GetRHI();; } else { GraphicsPSOInit.BlendState = GetBlendStateForProjection(bProjectingForForwardShading, false); } GraphicsPSOInit.bDepthBounds = bDirectionalLight; GraphicsPSOInit.PrimitiveType = GRHISupportsRectTopology ? PT_RectList : PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); //@todo - depth bounds test for local lights if (bDirectionalLight) { SetDepthBoundsTest(RHICmdList, CascadeSettings.SplitNear - CascadeSettings.SplitNearFadeRegion, CascadeSettings.SplitFar, View.ViewMatrices.GetViewToClip()); } PassParameters->IndirectDrawParameter->MarkResourceAsUsed(); RHICmdList.DrawPrimitiveIndirect(PassParameters->IndirectDrawParameter->GetIndirectRHICallBuffer(), 0); RHICmdList.SetScissorRect(false, 0, 0, 0, 0); })
1251   Иначе
1253     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("Upsample"), PassParameters, ERDGPassFlags::Raster, [this, &View, PixelShader, ScissorRect, bProjectingForForwardShading, PassParameters, bForceRGBModulation](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(ScissorRect.Min.X, ScissorRect.Min.Y, 0.0f, ScissorRect.Max.X, ScissorRect.Max.Y, 1.0f); RHICmdList.SetScissorRect(true, ScissorRect.Min.X, ScissorRect.Min.Y, ScissorRect.Max.X, ScissorRect.Max.Y); FGraphicsPipelineStateInitializer GraphicsPSOInit; FPixelShaderUtils::InitFullscreenPipelineState(RHICmdList, View.ShaderMap, PixelShader, GraphicsPSOInit); if (bForceRGBModulation) { // This has the shadow contribution modulate all the channels, e.g. used for water rendering to apply distance field shadow on the main light RGB luminance for the updated depth buffer with water in it. GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_Zero, BF_SourceColor, BO_Add, BF_Zero, BF_One>::GetRHI();; } else { GraphicsPSOInit.BlendState = GetBlendStateForProjection(bProjectingForForwardShading, false); } GraphicsPSOInit.bDepthBounds = bDirectionalLight; GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS); //@todo - depth bounds test for local lights if (bDirectionalLight) { SetDepthBoundsTest(RHICmdList, CascadeSettings.SplitNear - CascadeSettings.SplitNearFadeRegion, CascadeSettings.SplitFar, View.ViewMatrices.GetViewToClip()); } FPixelShaderUtils::DrawFullscreenTriangle(RHICmdList); RHICmdList.SetScissorRect(false, 0, 0, 0, 0); })
```

<a id="sym-1529118"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anondb8365cc0402

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 1210 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anondb8365cc0402(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1210–1249

```
1209 Захват лямбды — [this, &View, VertexShader, PixelShader, ScissorRect, bProjectingForForwardShading, PassParameters, bForceRGBModulation]
1211 Вызывает RHICmdList.SetViewport(ScissorRect.Min.X, ScissorRect.Min.Y, 0.0f, ScissorRect.Max.X, ScissorRect.Max.Y, 1.0f)
1212 Вызывает RHICmdList.SetScissorRect(true, ScissorRect.Min.X, ScissorRect.Min.Y, ScissorRect.Max.X, ScissorRect.Max.Y)
1214 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1215 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1216 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
1217 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
1219 Если (bForceRGBModulation)
1222   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_Zero, BF_SourceColor, BO_Add, BF_Zero, BF_One>::GetRHI()
1222   Операция — ;
1224 Иначе
1226   Записывает в GraphicsPSOInit.BlendState значение GetBlendStateForProjection(bProjectingForForwardShading, false)
1228 Записывает в GraphicsPSOInit.bDepthBounds значение bDirectionalLight
1230 Записывает в GraphicsPSOInit.PrimitiveType значение GRHISupportsRectTopology ? PT_RectList : PT_TriangleList
1231 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
1232 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1233 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1234 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1236 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
1237 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
1240 Если (bDirectionalLight)
1242   Вызывает SetDepthBoundsTest(RHICmdList, CascadeSettings.SplitNear - CascadeSettings.SplitNearFadeRegion, CascadeSettings.SplitFar, View.ViewMatrices.GetViewToClip())
1245 Вызывает PassParameters->IndirectDrawParameter->MarkResourceAsUsed()
1246 Вызывает RHICmdList.DrawPrimitiveIndirect(PassParameters->IndirectDrawParameter->GetIndirectRHICallBuffer(), 0)
1248 Вызывает RHICmdList.SetScissorRect(false, 0, 0, 0, 0)
```

<a id="sym-1529119"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anondb8365cc0502

Source/Runtime/Renderer/Private/DistanceFieldShadowing.cpp, строка 1258 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anondb8365cc0502(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1258–1289

```
1257 Захват лямбды — [this, &View, PixelShader, ScissorRect, bProjectingForForwardShading, PassParameters, bForceRGBModulation]
1259 Вызывает RHICmdList.SetViewport(ScissorRect.Min.X, ScissorRect.Min.Y, 0.0f, ScissorRect.Max.X, ScissorRect.Max.Y, 1.0f)
1260 Вызывает RHICmdList.SetScissorRect(true, ScissorRect.Min.X, ScissorRect.Min.Y, ScissorRect.Max.X, ScissorRect.Max.Y)
1262 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1263 Вызывает FPixelShaderUtils::InitFullscreenPipelineState(RHICmdList, View.ShaderMap, PixelShader, GraphicsPSOInit)
1265 Если (bForceRGBModulation)
1268   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_Zero, BF_SourceColor, BO_Add, BF_Zero, BF_One>::GetRHI()
1268   Операция — ;
1270 Иначе
1272   Записывает в GraphicsPSOInit.BlendState значение GetBlendStateForProjection(bProjectingForForwardShading, false)
1274 Записывает в GraphicsPSOInit.bDepthBounds значение bDirectionalLight
1276 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1277 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1279 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
1282 Если (bDirectionalLight)
1284   Вызывает SetDepthBoundsTest(RHICmdList, CascadeSettings.SplitNear - CascadeSettings.SplitNearFadeRegion, CascadeSettings.SplitFar, View.ViewMatrices.GetViewToClip())
1287 Вызывает FPixelShaderUtils::DrawFullscreenTriangle(RHICmdList)
1288 Вызывает RHICmdList.SetScissorRect(false, 0, 0, 0, 0)
```

<a id="sym-1529120"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 28 · prototype

```
CSV_DEFINE_CATEGORY(DistanceField,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1529121"></a>

## FCopyDistanceFieldAtlasCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 118 · function

```
bool FCopyDistanceFieldAtlasCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529122"></a>

## FCopyDistanceFieldAtlasCS::GetGroupSize

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 123 · function

```
int32 FCopyDistanceFieldAtlasCS::GetGroupSize()
```

AST · строки 123–126

```
125 Возвращает 4
```

<a id="sym-1529123"></a>

## FCopyDistanceFieldAtlasCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 128 · function

```
void FCopyDistanceFieldAtlasCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 128–132

```
130 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
131 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529124"></a>

## FScatterUploadDistanceFieldAtlasCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 153 · function

```
bool FScatterUploadDistanceFieldAtlasCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529125"></a>

## FScatterUploadDistanceFieldAtlasCS::GetGroupSize

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 158 · function

```
int32 FScatterUploadDistanceFieldAtlasCS::GetGroupSize()
```

AST · строки 158–161

```
160 Возвращает 4
```

<a id="sym-1529126"></a>

## FScatterUploadDistanceFieldAtlasCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 163 · function

```
void FScatterUploadDistanceFieldAtlasCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 163–167

```
165 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
166 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529127"></a>

## FScatterUploadDistanceFieldIndirectionAtlasCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 187 · function

```
bool FScatterUploadDistanceFieldIndirectionAtlasCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529128"></a>

## FScatterUploadDistanceFieldIndirectionAtlasCS::GetGroupSize

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 192 · function

```
int32 FScatterUploadDistanceFieldIndirectionAtlasCS::GetGroupSize()
```

AST · строки 192–195

```
194 Возвращает 64
```

<a id="sym-1529129"></a>

## FScatterUploadDistanceFieldIndirectionAtlasCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 197 · function

```
void FScatterUploadDistanceFieldIndirectionAtlasCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 197–201

```
199 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
200 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529130"></a>

## FCopyDistanceFieldIndirectionAtlasCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 222 · function

```
bool FCopyDistanceFieldIndirectionAtlasCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529131"></a>

## FCopyDistanceFieldIndirectionAtlasCS::GetGroupSize

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 227 · function

```
int32 FCopyDistanceFieldIndirectionAtlasCS::GetGroupSize()
```

AST · строки 227–230

```
229 Возвращает 64
```

<a id="sym-1529132"></a>

## FCopyDistanceFieldIndirectionAtlasCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 232 · function

```
void FCopyDistanceFieldIndirectionAtlasCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 232–236

```
234 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
235 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529133"></a>

## FComputeDistanceFieldAssetWantedMipsCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 261 · function

```
bool FComputeDistanceFieldAssetWantedMipsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529134"></a>

## FComputeDistanceFieldAssetWantedMipsCS::GetGroupSize

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 266 · function

```
int32 FComputeDistanceFieldAssetWantedMipsCS::GetGroupSize()
```

AST · строки 266–269

```
268 Возвращает 64
```

<a id="sym-1529135"></a>

## FComputeDistanceFieldAssetWantedMipsCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 271 · function

```
void FComputeDistanceFieldAssetWantedMipsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 271–275

```
273 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
274 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529136"></a>

## FGenerateDistanceFieldAssetStreamingRequestsCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 297 · function

```
bool FGenerateDistanceFieldAssetStreamingRequestsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileDistanceFieldShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1529137"></a>

## FGenerateDistanceFieldAssetStreamingRequestsCS::GetGroupSize

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 302 · function

```
int32 FGenerateDistanceFieldAssetStreamingRequestsCS::GetGroupSize()
```

AST · строки 302–305

```
304 Возвращает 64
```

<a id="sym-1529138"></a>

## FGenerateDistanceFieldAssetStreamingRequestsCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 307 · function

```
void FGenerateDistanceFieldAssetStreamingRequestsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 307–311

```
309 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
310 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529139"></a>

## GetBrickCoordinate

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 318 · function

```
FIntVector GetBrickCoordinate(int32 BrickIndex,FIntVector BrickAtlasSize)
```

AST · строки 318–324

```
320 Возвращает FIntVector( BrickIndex % BrickAtlasSize.X, (BrickIndex / BrickAtlasSize.X) % BrickAtlasSize.Y, BrickIndex / (BrickAtlasSize.X * BrickAtlasSize.Y))
```

<a id="sym-1529140"></a>

## FDistanceFieldAtlasUpload::FDistanceFieldAtlasUpload

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 338 · function

```
FDistanceFieldAtlasUpload::FDistanceFieldAtlasUpload(FReadBuffer & InBrickUploadCoordinatesBuffer,FReadBuffer & InBrickUploadDataBuffer)
```

AST · строки 338–343

```
340 Инициализирует — : BrickUploadCoordinatesBuffer(InBrickUploadCoordinatesBuffer), BrickUploadDataBuffer(InBrickUploadDataBuffer)
343 Пустое тело функции.
```

<a id="sym-1529141"></a>

## FDistanceFieldAtlasUpload::Allocate

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 345 · function

```
void FDistanceFieldAtlasUpload::Allocate(FRHICommandListBase & RHICmdList,uint32 NumBrickUploads,uint32 BrickSize)
```

AST · строки 345–366

```
347 Объявляет — const uint32 NumCoordElements = FMath::RoundUpToPowerOfTwo(NumBrickUploads);
348 Объявляет — const uint32 CoordNumBytesPerElement = GPixelFormats[PF_R32G32B32A32_UINT].BlockBytes;
350 Записывает в NumBrickUploadCoordinatesBytes значение NumCoordElements * CoordNumBytesPerElement
352 Если (BrickUploadCoordinatesBuffer.NumBytes < NumBrickUploadCoordinatesBytes)
354   Вызывает BrickUploadCoordinatesBuffer.Initialize(RHICmdList, TEXT("DistanceFields.BrickUploadCoordinatesBuffer"), CoordNumBytesPerElement, NumCoordElements, PF_R32G32B32A32_UINT, BUF_Volatile)
357 Объявляет — const uint32 NumBrickDataElements = FMath::RoundUpToPowerOfTwo(NumBrickUploads) * BrickSize * BrickSize * BrickSize;
358 Объявляет — const uint32 BrickDataNumBytesPerElement = GPixelFormats[DistanceField::DistanceFieldFormat].BlockBytes;
360 Записывает в NumBrickUploadDataBytes значение NumBrickDataElements * BrickDataNumBytesPerElement
362 Если (BrickUploadDataBuffer.NumBytes < NumBrickUploadDataBytes || BrickUploadDataBuffer.NumBytes > 2 * NumBrickUploadDataBytes)
364   Вызывает BrickUploadDataBuffer.Initialize(RHICmdList, TEXT("DistanceFields.BrickUploadDataBuffer"), BrickDataNumBytesPerElement, NumBrickDataElements, DistanceField::DistanceFieldFormat, BUF_Volatile)
```

<a id="sym-1529142"></a>

## FDistanceFieldAtlasUpload::Lock

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 368 · function

```
void FDistanceFieldAtlasUpload::Lock(FRHICommandListBase & RHICmdList)
```

AST · строки 368–379

```
370 Если (NumBrickUploadCoordinatesBytes != 0)
372   Записывает в BrickUploadCoordinatesPtr значение (FIntVector4*)RHICmdList.LockBuffer(BrickUploadCoordinatesBuffer.Buffer, 0, NumBrickUploadCoordinatesBytes, RLM_WriteOnly)
375 Если (NumBrickUploadDataBytes != 0)
377   Записывает в BrickUploadDataPtr значение (uint8*)RHICmdList.LockBuffer(BrickUploadDataBuffer.Buffer, 0, NumBrickUploadDataBytes, RLM_WriteOnly)
```

<a id="sym-1529143"></a>

## FDistanceFieldAtlasUpload::Unlock

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 381 · function

```
void FDistanceFieldAtlasUpload::Unlock(FRHICommandListBase & RHICmdList)
```

AST · строки 381–392

```
383 Если (BrickUploadCoordinatesPtr)
385   Вызывает RHICmdList.UnlockBuffer(BrickUploadCoordinatesBuffer.Buffer)
388 Если (BrickUploadDataPtr)
390   Вызывает RHICmdList.UnlockBuffer(BrickUploadDataBuffer.Buffer)
```

<a id="sym-1529144"></a>

## FDistanceFieldIndirectionAtlasUpload::FDistanceFieldIndirectionAtlasUpload

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 407 · function

```
FDistanceFieldIndirectionAtlasUpload::FDistanceFieldIndirectionAtlasUpload(FReadBuffer & InIndirectionUploadIndicesBuffer,FReadBuffer & InIndirectionUploadDataBuffer)
```

AST · строки 407–412

```
409 Инициализирует — : IndirectionUploadIndicesBuffer(InIndirectionUploadIndicesBuffer), IndirectionUploadDataBuffer(InIndirectionUploadDataBuffer)
412 Пустое тело функции.
```

<a id="sym-1529145"></a>

## FDistanceFieldIndirectionAtlasUpload::Allocate

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 414 · function

```
void FDistanceFieldIndirectionAtlasUpload::Allocate(FRHICommandListBase & RHICmdList,uint32 NumIndirectionUploads)
```

AST · строки 414–431

```
416 Объявляет — const uint32 NumElements = FMath::RoundUpToPowerOfTwo(NumIndirectionUploads);
418 Записывает в NumIndirectionUploadIndicesBytes значение NumElements * sizeof(uint32)
420 Если (IndirectionUploadIndicesBuffer.NumBytes < NumIndirectionUploadIndicesBytes)
422   Вызывает IndirectionUploadIndicesBuffer.Initialize(RHICmdList, TEXT("DistanceFields.IndirectionUploadIndicesBuffer"), sizeof(uint32), NumElements, PF_R32_UINT, BUF_Volatile)
425 Записывает в NumIndirectionUploadDataBytes значение NumElements * sizeof(FVector4f)
427 Если (IndirectionUploadDataBuffer.NumBytes < NumIndirectionUploadDataBytes)
429   Вызывает IndirectionUploadDataBuffer.Initialize(RHICmdList, TEXT("DistanceFields.IndirectionUploadDataBuffer"), sizeof(FVector4f), NumElements, PF_A32B32G32R32F, BUF_Volatile)
```

<a id="sym-1529146"></a>

## FDistanceFieldIndirectionAtlasUpload::Lock

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 433 · function

```
void FDistanceFieldIndirectionAtlasUpload::Lock(FRHICommandListBase & RHICmdList)
```

AST · строки 433–444

```
435 Если (NumIndirectionUploadIndicesBytes != 0)
437   Записывает в IndirectionUploadIndicesPtr значение (uint32*)RHICmdList.LockBuffer(IndirectionUploadIndicesBuffer.Buffer, 0, NumIndirectionUploadIndicesBytes, RLM_WriteOnly)
440 Если (NumIndirectionUploadDataBytes != 0)
442   Записывает в IndirectionUploadDataPtr значение (FVector4f*)RHICmdList.LockBuffer(IndirectionUploadDataBuffer.Buffer, 0, NumIndirectionUploadDataBytes, RLM_WriteOnly)
```

<a id="sym-1529147"></a>

## FDistanceFieldIndirectionAtlasUpload::Unlock

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 446 · function

```
void FDistanceFieldIndirectionAtlasUpload::Unlock(FRHICommandListBase & RHICmdList) const
```

AST · строки 446–457

```
448 Если (IndirectionUploadIndicesPtr)
450   Вызывает RHICmdList.UnlockBuffer(IndirectionUploadIndicesBuffer.Buffer)
453 Если (IndirectionUploadDataPtr)
455   Вызывает RHICmdList.UnlockBuffer(IndirectionUploadDataBuffer.Buffer)
```

<a id="sym-1529148"></a>

## FDistanceFieldBlockAllocator::Allocate

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 460 · function

```
void FDistanceFieldBlockAllocator::Allocate(int32 NumBlocks,TArray<int32,TInlineAllocator<4>> & OutBlocks)
```

AST · строки 460–484

```
462 Вызывает OutBlocks.Empty(NumBlocks)
463 Вызывает OutBlocks.AddUninitialized(NumBlocks)
465 Объявляет — const int32 NumFree = FMath::Min(NumBlocks, FreeBlocks.Num());
467 Если (NumFree > 0)
469   Цикл — for (int32 i = 0; i < NumFree; i++)
471     Записывает в OutBlocks[i] значение FreeBlocks[FreeBlocks.Num() - i - 1]
474   Вызывает FreeBlocks.RemoveAt(FreeBlocks.Num() - NumFree, NumFree, EAllowShrinking::No)
477 Объявляет — const int32 NumRemaining = NumBlocks - NumFree;
479 Цикл — for (int32 i = 0; i < NumRemaining; i++)
481   Записывает в OutBlocks[i + NumFree] значение MaxNumBlocks + i
483 Обновляет MaxNumBlocks операцией += с NumRemaining
```

<a id="sym-1529149"></a>

## FDistanceFieldBlockAllocator::Free

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 486 · function

```
void FDistanceFieldBlockAllocator::Free(const TArray<int32,TInlineAllocator<4>> & ElementRange)
```

Передаёт управление FreeBlocks.Append с аргументами ElementRange. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает FreeBlocks.Append(ElementRange)
```

<a id="sym-1529150"></a>

## FDistanceFieldAsyncUpdateParameters::FDistanceFieldAsyncUpdateParameters

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 516 · function

```
FDistanceFieldAsyncUpdateParameters::FDistanceFieldAsyncUpdateParameters(FReadBuffer & InBrickUploadCoordinatesBuffer,FReadBuffer & InBrickUploadDataBuffer,FReadBuffer & InIndirectionUploadIndicesBuffer,FReadBuffer & InIndirectionUploadDataBuffer)
```

AST · строки 516–523

```
521 Инициализирует — : AtlasUpload(InBrickUploadCoordinatesBuffer, InBrickUploadDataBuffer) , IndirectionAtlasUpload(InIndirectionUploadIndicesBuffer, InIndirectionUploadDataBuffer)
523 Пустое тело функции.
```

<a id="sym-1529151"></a>

## FDistanceFieldAsyncUpdateParameters::Lock

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 525 · function

```
void FDistanceFieldAsyncUpdateParameters::Lock(FRHICommandListBase & RHICmdList)
```

AST · строки 525–534

```
527 Вызывает AtlasUpload.Lock(RHICmdList)
528 Вызывает IndirectionAtlasUpload.Lock(RHICmdList)
530 Если (IndirectionTableUploader)
532   Вызывает IndirectionTableUploader->Lock(RHICmdList)
```

<a id="sym-1529152"></a>

## FDistanceFieldAsyncUpdateParameters::Unlock

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 536 · function

```
void FDistanceFieldAsyncUpdateParameters::Unlock(FRHICommandListBase & RHICmdList)
```

AST · строки 536–545

```
538 Вызывает AtlasUpload.Unlock(RHICmdList)
539 Вызывает IndirectionAtlasUpload.Unlock(RHICmdList)
541 Если (IndirectionTableUploader)
543   Вызывает IndirectionTableUploader->Unlock(RHICmdList)
```

<a id="sym-1529153"></a>

## FDistanceFieldSceneData::FDistanceFieldSceneData

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 559 · prototype

```
FDistanceFieldSceneData::FDistanceFieldSceneData(FDistanceFieldSceneData &&)
```

Явное объявление · строки 559–559

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1529154"></a>

## FDistanceFieldSceneData::FDistanceFieldSceneData

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 561 · function

```
FDistanceFieldSceneData::FDistanceFieldSceneData(EShaderPlatform ShaderPlatform)
```

AST · строки 561–575

```
562 Инициализирует — : NumObjectsInBuffer(0) , IndirectionAtlasLayout(8, 8, 8, 512, 512, 512, false, true, false) , HeightFieldAtlasGeneration(0) , HFVisibilityAtlasGenerattion(0)
567 Записывает в ObjectBuffers значение nullptr
568 Записывает в HeightFieldObjectBuffers значение nullptr
570 Записывает в bTrackAllPrimitives значение ShouldAllPrimitivesHaveDistanceField(ShaderPlatform)
572 Записывает в bCanUse16BitObjectIndices значение RHISupportsBufferLoadTypeConversion(ShaderPlatform)
574 Вызывает StreamingRequestReadbackBuffers.AddZeroed(MaxStreamingReadbackBuffers)
```

<a id="sym-1529155"></a>

## FDistanceFieldSceneData::~FDistanceFieldSceneData

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 577 · function

```
FDistanceFieldSceneData::~FDistanceFieldSceneData()
```

AST · строки 577–581

```
579 Операция — delete ObjectBuffers
580 Операция — delete HeightFieldObjectBuffers
```

<a id="sym-1529156"></a>

## FDistanceFieldSceneData::AsyncUpdate

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 583 · function

```
void FDistanceFieldSceneData::AsyncUpdate(FRHICommandListBase & RHICmdList,FDistanceFieldAsyncUpdateParameters & UpdateParameters)
```

AST с фрагментами · строки 583–765

```
585 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDistanceFieldSceneData_AsyncUpdate)
586 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldSceneData::AsyncUpdate)
588 Объявляет — const uint32 BrickSizeBytes = GPixelFormats[DistanceField::DistanceFieldFormat].BlockBytes * DistanceField::BrickSize * DistanceField::BrickSize * DistanceField::BrickSize;
589 Объявляет — const FIntVector IndirectionTextureSize = IndirectionAtlas ? IndirectionAtlas->GetDesc().GetSize() : FIntVector::ZeroValue;
590 Объявляет — const float InvMaxIndirectionDimensionMinusOne = 1.f / (DistanceField::MaxIndirectionDimension - 1);
592 Объявляет — int32 BrickUploadIndex = 0;
593 Объявляет — int32 IndirectionUploadIndex = 0;
595 Вызывает UpdateParameters.Lock(RHICmdList)
597 Перебор — for (FDistanceFieldReadRequest ReadRequest : UpdateParameters.ReadRequestsToUpload)
599   Объявляет — const FDistanceFieldAssetState& AssetState = AssetStateArray[ReadRequest.AssetSetId];
600   Объявляет — const int32 ReversedMipIndex = ReadRequest.ReversedMipIndex;
601   Объявляет — const FDistanceFieldAssetMipState& MipState = AssetState.ReversedMips[ReversedMipIndex];
602   Объявляет — const int32 MipIndex = AssetState.BuiltData->Mips.Num() - ReversedMipIndex - 1;
603   Объявляет — const FSparseDistanceFieldMip& MipBuiltData = AssetState.BuiltData->Mips[MipIndex];
605   Объявляет — const uint8* BulkDataReadPtr = ReadRequest.BulkData ? ReadRequest.ReadOutputDataPtr : ReadRequest.AlwaysLoadedDataPtr;
607   Ветка препроцессора — #if WITH_EDITOR
608     Если (ReadRequest.BulkData)
610       Вызывает check((ReadRequest.BulkData->IsBulkDataLoaded() ||ReadRequest.BulkData->CanLoadFromDisk()) && ReadRequest.BulkData->GetBulkDataSize() > 0)
611       Записывает в BulkDataReadPtr значение (const uint8*)ReadRequest.BulkData->LockReadOnly() + ReadRequest.BulkOffset
614   Объявляет — const int32 NumIndirectionEntries = MipBuiltData.IndirectionDimensions.X * MipBuiltData.IndirectionDimensions.Y * MipBuiltData.IndirectionDimensions.Z;
615   Объявляет — const uint32 ExpectedBulkSize = NumIndirectionEntries * sizeof(uint32) + ReadRequest.NumDistanceFieldBricks * BrickSizeBytes;
617   Вызывает check(ReadRequest.BuiltDataId == AssetState.BuiltData->GetId())
618   Вызывает checkf(ReadRequest.BulkSize == ExpectedBulkSize, TEXT("Bulk size mismatch: BulkSize %u, ExpectedSize %u, NumIndirectionEntries %u, NumBricks %u, ReversedMip %u"), ReadRequest.BulkSize, ExpectedBulkSize, NumIndirectionEntries, ReadRequest.NumDistanceFieldBricks, ReversedMipIndex)
626   Объявляет — const uint32* SourceIndirectionTable = (const uint32*)BulkDataReadPtr;
627   Объявляет — const int32* RESTRICT GlobalBlockOffsets = MipState.AllocatedBlocks.GetData();
629   Объявляет — uint32* DestIndirectionTable = nullptr;
630   Объявляет — FVector4f* DestIndirection2Table = nullptr;
631   Если (GDistanceFieldOffsetDataStructure == 0)
633     Записывает в DestIndirectionTable значение (uint32*)UpdateParameters.IndirectionTableUploader->Add_GetRef(MipState.IndirectionTableOffset, NumIndirectionEntries)
635   Иначе
635     Если (GDistanceFieldOffsetDataStructure == 1)
637       Записывает в DestIndirection2Table значение (FVector4f*)UpdateParameters.IndirectionTableUploader->Add_GetRef(MipState.IndirectionTableOffset, NumIndirectionEntries)
641   Цикл — for (int32 i = 0; i < NumIndirectionEntries; i++)
643     Объявляет — const uint32 BrickIndex = SourceIndirectionTable[i];
644     Объявляет — uint32 GlobalBrickIndex = DistanceField::InvalidBrickIndex;
645     Объявляет — FVector4f BrickOffset(0, 0, 0, 0);
647     Если (BrickIndex != DistanceField::InvalidBrickIndex)
649       Объявляет — const int32 BlockIndex = BrickIndex / GDistanceFieldBlockAllocatorSizeInBricks;
651       Если (BlockIndex < MipState.AllocatedBlocks.Num())
653         Записывает в GlobalBrickIndex значение BrickIndex % GDistanceFieldBlockAllocatorSizeInBricks + GlobalBlockOffsets[BlockIndex] * GDistanceFieldBlockAllocatorSizeInBricks
655         Объявляет — const FIntVector BrickTextureCoordinate = GetBrickCoordinate(GlobalBrickIndex, BrickTextureDimensionsInBricks);
656         Записывает в BrickOffset.X значение BrickTextureCoordinate.X * InvMaxIndirectionDimensionMinusOne
657         Записывает в BrickOffset.Y значение BrickTextureCoordinate.Y * InvMaxIndirectionDimensionMinusOne
658         Записывает в BrickOffset.Z значение BrickTextureCoordinate.Z * InvMaxIndirectionDimensionMinusOne
659         Записывает в BrickOffset.W значение 1.0f
663     Если (GDistanceFieldOffsetDataStructure == 0)
665       Записывает в DestIndirectionTable[i] значение GlobalBrickIndex
667     Иначе
667       Если (GDistanceFieldOffsetDataStructure == 1)
670         Если (DestIndirection2Table)
672           Записывает в DestIndirection2Table[i] значение BrickOffset
675       Иначе
675         Если (GDistanceFieldOffsetDataStructure == 2)
677           Объявляет — const FIntVector IndirectionCoord = FIntVector( i % MipState.IndirectionDimensions.X, i / MipState.IndirectionDimensions.X % MipState.IndirectionDimensions.Y, i / (MipState.IndirectionDimensions.X * MipState.IndirectionDimensions.Y));
681           Объявляет — const FIntVector IndirectionAtlasPosition = MipState.IndirectionAtlasOffset + IndirectionCoord;
682           Объявляет — const uint32 IndirectionIndex = IndirectionAtlasPosition.X + IndirectionTextureSize.X * (IndirectionAtlasPosition.Y + IndirectionTextureSize.Y * IndirectionAtlasPosition.Z);
684           Записывает в UpdateParameters.IndirectionAtlasUpload.IndirectionUploadIndicesPtr[IndirectionUploadIndex] значение IndirectionIndex
685           Записывает в UpdateParameters.IndirectionAtlasUpload.IndirectionUploadDataPtr[IndirectionUploadIndex] значение BrickOffset
687           Операция — ++IndirectionUploadIndex
691   Вызывает check(MipState.NumBricks == ReadRequest.NumDistanceFieldBricks)
692   Объявляет — const uint8* DistanceFieldBrickDataPtr = BulkDataReadPtr + NumIndirectionEntries * sizeof(uint32);
693   Объявляет — const SIZE_T DistanceFieldBrickDataSizeBytes = ReadRequest.NumDistanceFieldBricks * BrickSizeBytes;
694   Вызывает FMemory::Memcpy(UpdateParameters.AtlasUpload.BrickUploadDataPtr + BrickUploadIndex * BrickSizeBytes, DistanceFieldBrickDataPtr, DistanceFieldBrickDataSizeBytes)
696   Цикл — for (int32 BrickIndex = 0; BrickIndex < MipState.NumBricks; BrickIndex++)
698     Объявляет — const int32 GlobalBrickIndex = BrickIndex % GDistanceFieldBlockAllocatorSizeInBricks + GlobalBlockOffsets[BrickIndex / GDistanceFieldBlockAllocatorSizeInBricks] * GDistanceFieldBlockAllocatorSizeInBricks;
699     Объявляет — const FIntVector BrickTextureCoordinate = GetBrickCoordinate(GlobalBrickIndex, BrickTextureDimensionsInBricks);
700     Записывает в UpdateParameters.AtlasUpload.BrickUploadCoordinatesPtr[BrickUploadIndex + BrickIndex] значение FIntVector4(BrickTextureCoordinate.X, BrickTextureCoordinate.Y, BrickTextureCoordinate.Z, 0)
703   Ветка препроцессора — #if WITH_EDITOR
704     Если (ReadRequest.BulkData)
706       Вызывает ReadRequest.BulkData->Unlock()
710   Обновляет BrickUploadIndex операцией += с MipState.NumBricks
713 Ветка препроцессора — #if !WITH_EDITOR
715   Перебор — for (FDistanceFieldReadRequest ReadRequest : UpdateParameters.ReadRequestsToCleanUp)
717     Если (ReadRequest.AsyncRequest)
719       Вызывает check(ReadRequest.AsyncRequest->PollCompletion())
720       Операция — delete ReadRequest.AsyncRequest
721       Операция — delete ReadRequest.AsyncHandle
723     Иначе
725       Вызывает check(ReadRequest.Request.Status().IsCompleted())
728     Вызывает FMemory::Free(ReadRequest.ReadOutputDataPtr)
731   Объявляет — FIoBatch Batch;
733   Перебор — for (FDistanceFieldReadRequest& ReadRequest : UpdateParameters.NewReadRequests)
735     Вызывает check(ReadRequest.BulkSize > 0)
736     Записывает в ReadRequest.ReadOutputDataPtr значение (uint8*)FMemory::Malloc(ReadRequest.BulkSize)
737     Объявляет — const bool bIODispatcher = ReadRequest.BulkData->IsUsingIODispatcher();
739     Если (bIODispatcher)
741       Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG("DistanceField")
744       Объявляет — FIoChunkId ChunkID = ReadRequest.BulkData->CreateChunkId();
745       Объявляет — FIoReadOptions ReadOptions;
746       Вызывает ReadOptions.SetRange(ReadRequest.BulkData->GetBulkDataOffsetInFile() + ReadRequest.BulkOffset, ReadRequest.BulkSize)
747       Вызывает ReadOptions.SetTargetVa(ReadRequest.ReadOutputDataPtr)
748       Записывает в ReadRequest.Request значение Batch.Read(ChunkID, ReadOptions, IoDispatcherPriority_Low)
750     Иначе
753       Записывает в ReadRequest.AsyncHandle значение ReadRequest.BulkData->OpenAsyncReadHandle()
754       Записывает в ReadRequest.AsyncRequest значение ReadRequest.AsyncHandle->ReadRequest(ReadRequest.BulkData->GetBulkDataOffsetInFile() + ReadRequest.BulkOffset, ReadRequest.BulkSize, AIOP_Low, nullptr, ReadRequest.ReadOutputDataPtr)
758   Вызывает Batch.Issue()
762 Вызывает ReadRequests.Append(UpdateParameters.NewReadRequests)
764 Вызывает UpdateParameters.Unlock(RHICmdList)
```

<a id="sym-1529157"></a>

## AssetHasOutstandingRequest

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 767 · function

```
bool AssetHasOutstandingRequest(FSetElementId AssetSetId,const TArray<FDistanceFieldReadRequest> & ReadRequests)
```

AST · строки 767–778

```
769 Перебор — for (const FDistanceFieldReadRequest& ReadRequest : ReadRequests)
771   Если (ReadRequest.AssetSetId == AssetSetId)
773     Возвращает true
777 Возвращает false
```

<a id="sym-1529158"></a>

## FDistanceFieldSceneData::ProcessStreamingRequestsFromGPU

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 780 · function

```
void FDistanceFieldSceneData::ProcessStreamingRequestsFromGPU(TArray<FDistanceFieldReadRequest> & NewReadRequests,TArray<FDistanceFieldAssetMipId> & AssetDataUploads)
```

AST · строки 780–904

```
784 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DistanceFieldProcessStreamingRequests)
785 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DistanceFieldProcessStreamingRequests)
787 Объявляет — FRHIGPUBufferReadback* LatestReadbackBuffer = nullptr;
791 Цикл с условием — while (ReadbackBuffersNumPending > 0)
793   Объявляет — uint32 Index = (ReadbackBuffersWriteIndex + MaxStreamingReadbackBuffers - ReadbackBuffersNumPending) % MaxStreamingReadbackBuffers;
794   Если (StreamingRequestReadbackBuffers[Index]->IsReady())
796     Операция — ReadbackBuffersNumPending--
797     Записывает в LatestReadbackBuffer значение StreamingRequestReadbackBuffers[Index]
799   Иначе
801     Выходит из ближайшего цикла или switch — break;
806 Объявляет — const int32 BrickAtlasSizeXYInBricks = CVarBrickAtlasSizeXYInBricks.GetValueOnRenderThread();
807 Объявляет — const int32 NumBricksBeforeDroppingMips = FMath::Max((CVarMaxAtlasDepthInBricks.GetValueOnRenderThread() - 1) * BrickAtlasSizeXYInBricks * BrickAtlasSizeXYInBricks, 0);
808 Объявляет — int32 NumAllocatedDistanceFieldBricks = DistanceFieldAtlasBlockAllocator.GetAllocatedSize() * GDistanceFieldBlockAllocatorSizeInBricks;
810 Перебор — for (const FDistanceFieldReadRequest& ReadRequest : ReadRequests)
813   Обновляет NumAllocatedDistanceFieldBricks операцией += с ReadRequest.NumDistanceFieldBricks
816 Если (LatestReadbackBuffer)
818   Объявляет — const uint32* LatestReadbackBufferPtr = (const uint32*)LatestReadbackBuffer->Lock((MaxStreamingRequests * 2 + 1) * sizeof(uint32));
820   Объявляет — const uint32 NumStreamingRequests = FMath::Min<uint32>(LatestReadbackBufferPtr[0], MaxStreamingRequests);
823   Цикл — for (int32 PassIndex = 0; PassIndex < 2; PassIndex++)
825     Объявляет — const bool bFirstPass = PassIndex == 0;
827     Цикл — for (uint32 StreamingRequestIndex = 0; StreamingRequestIndex < NumStreamingRequests; StreamingRequestIndex++)
829       Объявляет — const int32 AssetIndex = LatestReadbackBufferPtr[1 + StreamingRequestIndex * 2 + 0];
830       Объявляет — const FSetElementId AssetSetId = FSetElementId::FromInteger(AssetIndex);
832       Если (AssetStateArray.IsValidId(AssetSetId))
834         Объявляет — FDistanceFieldAssetState& AssetState = AssetStateArray[AssetSetId];
836         Объявляет — const int32 WantedNumMips = LatestReadbackBufferPtr[1 + StreamingRequestIndex * 2 + 1];
837         Вызывает check(WantedNumMips <= DistanceField::NumMips && WantedNumMips <= AssetState.BuiltData->Mips.Num())
838         Записывает в AssetState.WantedNumMips значение WantedNumMips
840         Если (WantedNumMips < AssetState.ReversedMips.Num() && bFirstPass)
842           Вызывает check(AssetState.ReversedMips.Num() > 1)
843           Объявляет — const FDistanceFieldAssetMipState MipState = AssetState.ReversedMips.Pop();
845           Если (GDistanceFieldOffsetDataStructure == 0 || GDistanceFieldOffsetDataStructure == 1)
847             Вызывает IndirectionTableAllocator.Free(MipState.IndirectionTableOffset, MipState.IndirectionDimensions.X * MipState.IndirectionDimensions.Y * MipState.IndirectionDimensions.Z)
849           Иначе
851             Вызывает IndirectionAtlasLayout.RemoveElement(MipState.IndirectionAtlasOffset.X, MipState.IndirectionAtlasOffset.Y, MipState.IndirectionAtlasOffset.Z, MipState.IndirectionDimensions.X, MipState.IndirectionDimensions.Y, MipState.IndirectionDimensions.Z)
855           Если (MipState.NumBricks > 0)
857             Вызывает check(MipState.AllocatedBlocks.Num() > 0)
858             Вызывает DistanceFieldAtlasBlockAllocator.Free(MipState.AllocatedBlocks)
862           Вызывает AssetDataUploads.Add(FDistanceFieldAssetMipId(AssetSetId, 0))
864         Иначе
864           Если (WantedNumMips > AssetState.ReversedMips.Num())
866             Объявляет — const int32 ReversedMipIndexToAdd = AssetState.ReversedMips.Num();
868             Объявляет — const bool bAllowedToAllocateMipBricks = NumAllocatedDistanceFieldBricks <= NumBricksBeforeDroppingMips;
870             Объявляет — const bool bShouldProcessThisPass = ((bFirstPass && ReversedMipIndexToAdd < DistanceField::NumMips - 1) || (!bFirstPass && ReversedMipIndexToAdd == DistanceField::NumMips - 1));
872             Если (bAllowedToAllocateMipBricks && bShouldProcessThisPass // Only allow one IO request in flight for a given asset && !AssetHasOutstandingRequest(AssetSetId, ReadRequests))
877               Объявляет — const int32 MipIndexToAdd = AssetState.BuiltData->Mips.Num() - ReversedMipIndexToAdd - 1;
878               Объявляет — const FSparseDistanceFieldMip& MipBuiltData = AssetState.BuiltData->Mips[MipIndexToAdd];
881               Если (MipBuiltData.BulkSize > 0)
883                 Объявляет — FDistanceFieldReadRequest ReadRequest;
884                 Записывает в ReadRequest.AssetSetId значение AssetSetId
885                 Записывает в ReadRequest.BuiltDataId значение AssetState.BuiltData->GetId()
886                 Записывает в ReadRequest.ReversedMipIndex значение ReversedMipIndexToAdd
887                 Записывает в ReadRequest.NumDistanceFieldBricks значение MipBuiltData.NumDistanceFieldBricks
888                 Записывает в ReadRequest.BulkData значение &AssetState.BuiltData->StreamableMips
889                 Записывает в ReadRequest.BulkOffset значение MipBuiltData.BulkOffset
890                 Записывает в ReadRequest.BulkSize значение MipBuiltData.BulkSize
891                 Вызывает check(ReadRequest.BulkSize > 0)
892                 Вызывает NewReadRequests.Add(MoveTemp(ReadRequest))
894                 Обновляет NumAllocatedDistanceFieldBricks операцией += с MipBuiltData.NumDistanceFieldBricks
902   Вызывает LatestReadbackBuffer->Unlock()
```

<a id="sym-1529159"></a>

## FDistanceFieldSceneData::ProcessReadRequests

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 906 · function

```
void FDistanceFieldSceneData::ProcessReadRequests(TArray<FDistanceFieldAssetMipId> & AssetDataUploads,TArray<FDistanceFieldAssetMipId> & DistanceFieldAssetMipAdds,TArray<FDistanceFieldReadRequest> & ReadRequestsToUpload,TArray<FDistanceFieldReadRequest> & ReadRequestsToCleanUp)
```

AST · строки 906–987

```
912 Объявляет — const uint32 BrickSizeBytes = GPixelFormats[DistanceField::DistanceFieldFormat].BlockBytes * DistanceField::BrickSize * DistanceField::BrickSize * DistanceField::BrickSize;
913 Объявляет — const SIZE_T TextureUploadLimitBytes = (SIZE_T)CVarTextureUploadLimitKBytes.GetValueOnRenderThread() * 1024;
915 Объявляет — SIZE_T TextureUploadBytes = 0;
919 Перебор — for (FDistanceFieldAssetMipId AssetMipAdd : DistanceFieldAssetMipAdds)
921   Объявляет — const FDistanceFieldAssetState& AssetState = AssetStateArray[AssetMipAdd.AssetId];
922   Объявляет — const int32 ReversedMipIndex = AssetMipAdd.ReversedMipIndex;
923   Вызывает check(ReversedMipIndex == 0)
924   Объявляет — const int32 MipIndex = AssetState.BuiltData->Mips.Num() - ReversedMipIndex - 1;
925   Объявляет — const FSparseDistanceFieldMip& MipBuiltData = AssetState.BuiltData->Mips[MipIndex];
926   Обновляет TextureUploadBytes операцией += с MipBuiltData.NumDistanceFieldBricks * BrickSizeBytes
928   Объявляет — FDistanceFieldReadRequest NewReadRequest;
929   Записывает в NewReadRequest.AssetSetId значение AssetMipAdd.AssetId
930   Записывает в NewReadRequest.BuiltDataId значение AssetState.BuiltData->GetId()
931   Записывает в NewReadRequest.ReversedMipIndex значение AssetMipAdd.ReversedMipIndex
932   Записывает в NewReadRequest.NumDistanceFieldBricks значение MipBuiltData.NumDistanceFieldBricks
933   Записывает в NewReadRequest.AlwaysLoadedDataPtr значение AssetState.BuiltData->AlwaysLoadedMip.GetData()
934   Записывает в NewReadRequest.BulkSize значение AssetState.BuiltData->AlwaysLoadedMip.Num()
935   Вызывает ReadRequestsToUpload.Add(MoveTemp(NewReadRequest))
938 Цикл — for (int32 RequestIndex = 0; RequestIndex < ReadRequests.Num(); RequestIndex++)
940   Объявляет — const FDistanceFieldReadRequest ReadRequest = ReadRequests[RequestIndex];
942   Объявляет — bool bReady = true;
944   Ветка препроцессора — #if !WITH_EDITOR
945     Если (ReadRequest.AsyncRequest)
947       Записывает в bReady значение bReady && ReadRequest.AsyncRequest->PollCompletion()
949     Иначе
951       Записывает в bReady значение bReady && ReadRequest.Request.Status().IsCompleted()
955   Если (bReady)
957     Вызывает ReadRequests.RemoveAtSwap(RequestIndex)
958     Операция — RequestIndex--
960     Если (AssetStateArray.IsValidId(ReadRequest.AssetSetId) // Prevent attempting to upload after a different asset has been allocated at the same index && ReadRequest.BuiltDataId == AssetStateArray[ReadRequest.AssetSetId].BuiltData->GetId() // Shader requires sequential reversed mips starting from 0, skip upload if the IO request got out of sync with the streaming feedback requests && ReadRequest.ReversedMipIndex == AssetStateArray[ReadRequest.AssetSetId].ReversedMips.Num())
966       Обновляет TextureUploadBytes операцией += с ReadRequest.NumDistanceFieldBricks * BrickSizeBytes
968       Вызывает DistanceFieldAssetMipAdds.Add(FDistanceFieldAssetMipId(ReadRequest.AssetSetId, ReadRequest.ReversedMipIndex))
970       Вызывает AssetDataUploads.Add(FDistanceFieldAssetMipId(ReadRequest.AssetSetId, 0))
971       Вызывает ReadRequestsToUpload.Add(ReadRequest)
974     Вызывает ReadRequestsToCleanUp.Add(ReadRequest)
979   Если (TextureUploadBytes >= TextureUploadLimitBytes)
981     Выходит из ближайшего цикла или switch — break;
986 Вызывает AssetDataUploads.Append(DistanceFieldAssetMipAdds)
```

<a id="sym-1529160"></a>

## FDistanceFieldSceneData::ResizeBrickAtlasIfNeeded

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 989 · function

```
FRDGTexture * FDistanceFieldSceneData::ResizeBrickAtlasIfNeeded(FRDGBuilder & GraphBuilder,FGlobalShaderMap * GlobalShaderMap)
```

AST · строки 989–1044

```
992 Вызывает check(GraphBuilder.RHICmdList.GetGPUMask() == FRHIGPUMask::All())
994 Объявляет — const int32 BrickAtlasSizeXYInBricks = CVarBrickAtlasSizeXYInBricks.GetValueOnRenderThread();
995 Объявляет — int32 DesiredZSizeInBricks = FMath::DivideAndRoundUp(DistanceFieldAtlasBlockAllocator.GetMaxSize() * GDistanceFieldBlockAllocatorSizeInBricks, BrickAtlasSizeXYInBricks * BrickAtlasSizeXYInBricks);
997 Если (DesiredZSizeInBricks <= CVarMaxAtlasDepthInBricks.GetValueOnRenderThread())
999   Записывает в DesiredZSizeInBricks значение FMath::RoundUpToPowerOfTwo(DesiredZSizeInBricks)
1001 Иначе
1003   Записывает в DesiredZSizeInBricks значение FMath::DivideAndRoundUp(DesiredZSizeInBricks, 4) * 4
1006 Объявляет — const FIntVector DesiredBrickTextureDimensionsInBricks = FIntVector(BrickAtlasSizeXYInBricks, BrickAtlasSizeXYInBricks, DesiredZSizeInBricks);
1007 Объявляет — const bool bResizeAtlasEveryFrame = CVarResizeAtlasEveryFrame.GetValueOnRenderThread() != 0;
1009 Если (!DistanceFieldBrickVolumeTexture || DistanceFieldBrickVolumeTexture->GetDesc().GetSize() != DesiredBrickTextureDimensionsInBricks * DistanceField::BrickSize || bResizeAtlasEveryFrame)
1013   Объявляет — const FRDGTextureDesc BrickVolumeTextureDesc = FRDGTextureDesc::Create3D( DesiredBrickTextureDimensionsInBricks * DistanceField::BrickSize, DistanceField::DistanceFieldFormat, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_UAV | TexCreate_3DTiling);
1019   Объявляет — FRDGTextureRef DistanceFieldBrickVolumeTextureRDG = GraphBuilder.CreateTexture(BrickVolumeTextureDesc, TEXT("DistanceFields.DistanceFieldBrickTexture"));
1021   Если (DistanceFieldBrickVolumeTexture)
1023     Объявляет — FCopyDistanceFieldAtlasCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCopyDistanceFieldAtlasCS::FParameters>();
1025     Записывает в PassParameters->RWDistanceFieldBrickAtlas значение GraphBuilder.CreateUAV(DistanceFieldBrickVolumeTextureRDG)
1026     Записывает в PassParameters->DistanceFieldAtlas значение DistanceField::SetupAtlasParameters(GraphBuilder, *this)
1028     Объявляет — auto ComputeShader = GlobalShaderMap->GetShader<FCopyDistanceFieldAtlasCS>();
1030     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CopyDistanceFieldAtlas"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DistanceFieldBrickVolumeTexture->GetDesc().GetSize(), FCopyDistanceFieldAtlasCS::GetGroupSize()))
1038   Записывает в BrickTextureDimensionsInBricks значение DesiredBrickTextureDimensionsInBricks
1039   Записывает в DistanceFieldBrickVolumeTexture значение GraphBuilder.ConvertToExternalTexture(DistanceFieldBrickVolumeTextureRDG)
1040   Возвращает DistanceFieldBrickVolumeTextureRDG
1043 Возвращает GraphBuilder.RegisterExternalTexture(DistanceFieldBrickVolumeTexture)
```

<a id="sym-1529161"></a>

## CalculateDesiredSize

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1046 · function

```
FIntVector CalculateDesiredSize(FIntVector CurrentSize,FIntVector RequiredSize)
```

AST · строки 1046–1070

```
1048 Объявляет — FIntVector DesiredSize = CurrentSize;
1050 Записывает в DesiredSize.X значение FMath::Max(DesiredSize.X, MinIndirectionAtlasSizeXYZ)
1051 Записывает в DesiredSize.Y значение FMath::Max(DesiredSize.Y, MinIndirectionAtlasSizeXYZ)
1052 Записывает в DesiredSize.Z значение FMath::Max(DesiredSize.Z, MinIndirectionAtlasSizeXYZ)
1054 Цикл с условием — while (DesiredSize.X < RequiredSize.X)
1056   Обновляет DesiredSize.X операцией *= с IndirectionAtlasGrowMult
1059 Цикл с условием — while (DesiredSize.Y < RequiredSize.Y)
1061   Обновляет DesiredSize.Y операцией *= с IndirectionAtlasGrowMult
1064 Цикл с условием — while (DesiredSize.Z < RequiredSize.Z)
1066   Обновляет DesiredSize.Z операцией *= с IndirectionAtlasGrowMult
1069 Возвращает DesiredSize
```

<a id="sym-1529162"></a>

## FDistanceFieldSceneData::ResizeIndirectionAtlasIfNeeded

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1072 · function

```
bool FDistanceFieldSceneData::ResizeIndirectionAtlasIfNeeded(FRDGBuilder & GraphBuilder,FGlobalShaderMap * GlobalShaderMap,FRDGTexture * & OutTexture)
```

AST · строки 1072–1155

```
1075 Вызывает check(GraphBuilder.RHICmdList.GetGPUMask() == FRHIGPUMask::All())
1077 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ResizeIndirectionAtlasIfNeeded)
1078 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldSceneData::ResizeIndirectionAtlasIfNeeded)
1080 Объявляет — const FIntVector CurrentSize = IndirectionAtlas ? IndirectionAtlas->GetDesc().GetSize() : FIntVector::ZeroValue;
1081 Объявляет — FIntVector DesiredSize = CalculateDesiredSize(CurrentSize, IndirectionAtlasLayout.GetSize());
1082 Объявляет — const bool bDefragment = (CurrentSize != DesiredSize) && CVarDefragmentIndirectionAtlas.GetValueOnRenderThread() != 0;
1083 Объявляет — TArray<FDistanceFieldAssetMipRelocation> Relocations;
1085 Если (bDefragment)
1087   Вызывает CSV_EVENT(DistanceField, TEXT("DefragmentIndirectionAtlas"))
1089   Вызывает DefragmentIndirectionAtlas(FIntVector(MinIndirectionAtlasSizeXYZ), Relocations)
1090   Записывает в DesiredSize значение CalculateDesiredSize(CurrentSize, IndirectionAtlasLayout.GetSize())
1092 Иначе
1092   Если (CurrentSize != DesiredSize)
1094     Цикл — for (TSparseSet<FDistanceFieldAssetState, TFDistanceFieldAssetStateFuncs>::TConstIterator It(AssetStateArray); It; ++It)
1096       Объявляет — const FDistanceFieldAssetState& AssetState = *It;
1097       Цикл — for (int32 ReversedMipIndex = 0; ReversedMipIndex < AssetState.ReversedMips.Num(); ReversedMipIndex++)
1099         Объявляет — const FDistanceFieldAssetMipState& MipState = AssetState.ReversedMips[ReversedMipIndex];
1100         Вызывает Relocations.Add(FDistanceFieldAssetMipRelocation(MipState.IndirectionDimensions, MipState.IndirectionAtlasOffset, MipState.IndirectionAtlasOffset))
1105 Если (!IndirectionAtlas || (CurrentSize != DesiredSize) || !Relocations.IsEmpty())
1107   Объявляет — const FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create3D( DesiredSize, PF_A2B10G10R10, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_UAV | TexCreate_3DTiling);
1112   Объявляет — FRDGTextureRef NewIndirectAtlasRDG = GraphBuilder.CreateTexture(TextureDesc, TEXT("DistanceFields.DistanceFieldIndirectionAtlas"));
1113   Вызывает check(NewIndirectAtlasRDG)
1115   Если (IndirectionAtlas)
1117     Объявляет — TShaderMapRef<FCopyDistanceFieldIndirectionAtlasCS> ComputeShader(GlobalShaderMap);
1119     Объявляет — FRDGTexture* OldIndirectAtlasRDG = GraphBuilder.RegisterExternalTexture(IndirectionAtlas);
1121     Объявляет — FRDGTextureUAV* NewIndirectAtlasUAV = GraphBuilder.CreateUAV(NewIndirectAtlasRDG, ERDGUnorderedAccessViewFlags::SkipBarrier);
1123     Цикл — for (int32 RelocationIndex = 0; RelocationIndex < Relocations.Num(); ++RelocationIndex)
1125       Объявляет — const FDistanceFieldAssetMipRelocation& Relocation = Relocations[RelocationIndex];
1127       Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FCopyDistanceFieldIndirectionAtlasCS::FParameters>();
1128       Записывает в PassParameters->RWIndirectionAtlas значение NewIndirectAtlasUAV
1129       Записывает в PassParameters->DistanceFieldIndirectionAtlas значение OldIndirectAtlasRDG
1130       Записывает в PassParameters->IndirectionDimensions значение Relocation.IndirectionDimensions
1131       Записывает в PassParameters->SrcPosition значение Relocation.SrcPosition
1132       Записывает в PassParameters->DstPosition значение Relocation.DstPosition
1133       Записывает в PassParameters->NumAssets значение 1
1135       Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CopyDistanceFieldIndirectionAtlas (Index %d)", RelocationIndex), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount( Relocation.IndirectionDimensions.X * Relocation.IndirectionDimensions.Y * Relocation.IndirectionDimensions.Z, FCopyDistanceFieldIndirectionAtlasCS::GetGroupSize()))
1146   Записывает в IndirectionAtlas значение GraphBuilder.ConvertToExternalTexture(NewIndirectAtlasRDG)
1147   Записывает в OutTexture значение NewIndirectAtlasRDG
1149   Вызывает UE_LOGF(LogDistanceField, Log, "New indirection table size: %ls (%ls required)", *IndirectionAtlas->GetDesc().GetSize().ToString(), *IndirectionAtlasLayout.GetSize().ToString())
1150   Возвращает true
1153 Записывает в OutTexture значение GraphBuilder.RegisterExternalTexture(IndirectionAtlas)
1154 Возвращает false
```

<a id="sym-1529163"></a>

## FDistanceFieldSceneData::DefragmentIndirectionAtlas

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1157 · function

```
void FDistanceFieldSceneData::DefragmentIndirectionAtlas(FIntVector MinSize,TArray<FDistanceFieldAssetMipRelocation> & Relocations)
```

AST · строки 1157–1203

```
1159 Операция — struct FEntry { FSetElementId AssetSetId; uint32 ReversedMipIndex; SIZE_T Size; }
1165 Объявляет — TArray<FEntry> Entries;
1167 Цикл — for (TSparseSet<FDistanceFieldAssetState, TFDistanceFieldAssetStateFuncs>::TConstIterator It(AssetStateArray); It; ++It)
1169   Объявляет — const FDistanceFieldAssetState& AssetState = *It;
1170   Цикл — for (int32 ReversedMipIndex = 0; ReversedMipIndex < AssetState.ReversedMips.Num(); ReversedMipIndex++)
1172     Объявляет — const FDistanceFieldAssetMipState& MipState = AssetState.ReversedMips[ReversedMipIndex];
1173     Объявляет — FEntry Entry;
1174     Записывает в Entry.AssetSetId значение It.GetId()
1175     Записывает в Entry.ReversedMipIndex значение ReversedMipIndex
1176     Записывает в Entry.Size значение MipState.IndirectionDimensions.X * MipState.IndirectionDimensions.Y * MipState.IndirectionDimensions.Z
1177     Вызывает Entries.Add(Entry)
1181 Операция — struct FMeshDistanceFieldSorter { bool operator()(const FEntry& A, const FEntry& B) const { return A.Size > B.Size; } }
1188 Вызывает Entries.Sort(FMeshDistanceFieldSorter())
1190 Объявляет — const int32 MaxIndirectionAtlasSizeXYZ = CVarMaxIndirectionAtlasSizeXYZ.GetValueOnRenderThread();
1191 Записывает в IndirectionAtlasLayout значение FTextureLayout3d(MinSize.X, MinSize.Y, MinSize.Z, MaxIndirectionAtlasSizeXYZ, MaxIndirectionAtlasSizeXYZ, MaxIndirectionAtlasSizeXYZ, false, false)
1193 Цикл — for (int32 EntryIndex = 0; EntryIndex < Entries.Num(); EntryIndex++)
1195   Объявляет — const FEntry& Entry = Entries[EntryIndex];
1196   Объявляет — const FDistanceFieldAssetState& AssetState = AssetStateArray[Entry.AssetSetId];
1197   Объявляет — const FDistanceFieldAssetMipState& MipState = AssetState.ReversedMips[Entry.ReversedMipIndex];
1198   Объявляет — FIntVector PrevPosition = MipState.IndirectionAtlasOffset;
1199   Вызывает IndirectionAtlasLayout.AddElement((uint32&)MipState.IndirectionAtlasOffset.X, (uint32&)MipState.IndirectionAtlasOffset.Y, (uint32&)MipState.IndirectionAtlasOffset.Z, MipState.IndirectionDimensions.X, MipState.IndirectionDimensions.Y, MipState.IndirectionDimensions.Z)
1201   Вызывает Relocations.Add(FDistanceFieldAssetMipRelocation(MipState.IndirectionDimensions, PrevPosition, MipState.IndirectionAtlasOffset))
```

<a id="sym-1529164"></a>

## FDistanceFieldSceneData::DefragmentIndirectionAtlas::FMeshDistanceFieldSorter::operator ()

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1183 · function

```
bool FDistanceFieldSceneData::DefragmentIndirectionAtlas::FMeshDistanceFieldSorter::operator ()(const FEntry & A,const FEntry & B) const
```

Результат определяет оператор > для левого операнда A.Size и правого операнда B.Size.

AST · строки 1183–1186

```
1185 Возвращает A.Size > B.Size
```

<a id="sym-1529165"></a>

## FDistanceFieldSceneData::GenerateStreamingRequests

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1205 · function

```
void FDistanceFieldSceneData::GenerateStreamingRequests(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs & SceneUpdateInputs)
```

AST · строки 1205–1292

```
1208 Если (ReadbackBuffersNumPending < MaxStreamingReadbackBuffers && NumObjectsInBuffer > 0)
1210   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
1212   Если (!StreamingRequestReadbackBuffers[ReadbackBuffersWriteIndex])
1214     Объявляет — FRHIGPUBufferReadback* GPUBufferReadback = new FRHIGPUBufferReadback(TEXT("DistanceFields.StreamingRequestReadBack"));
1215     Записывает в StreamingRequestReadbackBuffers[ReadbackBuffersWriteIndex] значение GPUBufferReadback
1218   Объявляет — const uint32 NumAssets = AssetStateArray.GetMaxIndex();
1219   Объявляет — FRDGBufferDesc WantedNumMipsDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), FMath::RoundUpToPowerOfTwo(NumAssets));
1220   Объявляет — FRDGBufferRef WantedNumMips = GraphBuilder.CreateBuffer(WantedNumMipsDesc, TEXT("DistanceFields.DistanceFieldAssetWantedNumMips"));
1223   Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(FRDGBufferUAVDesc(WantedNumMips)), 1)
1225   Объявляет — FRDGBufferDesc StreamingRequestsDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), MaxStreamingRequests * 2 + 1);
1226   Записывает в StreamingRequestsDesc.Usage значение EBufferUsageFlags(StreamingRequestsDesc.Usage | BUF_SourceCopy)
1227   Объявляет — FRDGBufferRef StreamingRequestsBuffer = GraphBuilder.CreateBuffer(StreamingRequestsDesc, TEXT("DistanceFields.DistanceFieldStreamingRequests"));
1229   Вызывает SceneUpdateInputs.ForEachView([&] (const FSceneRenderer* Renderer, const FViewInfo& View) { const bool bLumenEnabled = Renderer->IsLumenEnabled(View); FDFVector3 PreViewTranslation(View.ViewMatrices.GetPreViewTranslation()); FComputeDistanceFieldAssetWantedMipsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComputeDistanceFieldAssetWantedMipsCS::FParameters>(); checkf(DistanceField::NumMips == 3, TEXT("Shader needs to be updated")); PassParameters->RWDistanceFieldAssetWantedNumMips = GraphBuilder.CreateUAV(WantedNumMips); PassParameters->RWDistanceFieldAssetStreamingRequests = GraphBuilder.CreateUAV(StreamingRequestsBuffer); PassParameters->DistanceFieldObjectBuffers = DistanceField::SetupObjectBufferParameters(GraphBuilder, *this); PassParameters->DebugForceNumMips = FMath::Clamp(CVarDebugForceNumMips.GetValueOnRenderThread(), 0, DistanceField::NumMips); extern int32 GAOGlobalDistanceFieldNumClipmaps; // Request Mesh SDF mips based off of the Global SDF clipmaps PassParameters->Mip1WorldTranslatedCenter = FVector3f(View.ViewMatrices.GetViewOrigin() + View.ViewMatrices.GetPreViewTranslation()); PassParameters->Mip1WorldExtent = FVector3f(GlobalDistanceField::GetClipmapExtent(GAOGlobalDistanceFieldNumClipmaps - 1, SceneUpdateInputs.Scene, bLumenEnabled)); PassParameters->Mip2WorldTranslatedCenter = FVector3f(View.ViewMatrices.GetViewOrigin() + View.ViewMatrices.GetPreViewTranslation()); PassParameters->Mip2WorldExtent = FVector3f(GlobalDistanceField::GetClipmapExtent(FMath::Max<int32>(GAOGlobalDistanceFieldNumClipmaps / 2 - 1, 0), SceneUpdateInputs.Scene, bLumenEnabled)); PassParameters->PreViewTranslationHigh = PreViewTranslation.High; PassParameters->PreViewTranslationLow = PreViewTranslation.Low; auto ComputeShader = SceneUpdateInputs.GlobalShaderMap->GetShader<FComputeDistanceFieldAssetWantedMipsCS>(); FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ComputeWantedMips"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(NumObjectsInBuffer, FComputeDistanceFieldAssetWantedMipsCS::GetGroupSize())); return true; })
1263   Объявляет — FGenerateDistanceFieldAssetStreamingRequestsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGenerateDistanceFieldAssetStreamingRequestsCS::FParameters>();
1264   Записывает в PassParameters->RWDistanceFieldAssetStreamingRequests значение GraphBuilder.CreateUAV(StreamingRequestsBuffer)
1265   Записывает в PassParameters->DistanceFieldAssetWantedNumMips значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(WantedNumMips))
1266   Записывает в PassParameters->DistanceFieldObjectBuffers значение DistanceField::SetupObjectBufferParameters(GraphBuilder, *this)
1267   Записывает в PassParameters->DistanceFieldAtlasParameters значение DistanceField::SetupAtlasParameters(GraphBuilder, *this)
1268   Записывает в PassParameters->NumDistanceFieldAssets значение NumAssets
1269   Записывает в PassParameters->MaxNumStreamingRequests значение MaxStreamingRequests
1271   Объявляет — auto ComputeShader = SceneUpdateInputs.GlobalShaderMap->GetShader<FGenerateDistanceFieldAssetStreamingRequestsCS>();
1273   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GenerateStreamingRequests"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(NumAssets, FGenerateDistanceFieldAssetStreamingRequestsCS::GetGroupSize()))
1281   Объявляет — FRHIGPUBufferReadback* ReadbackBuffer = StreamingRequestReadbackBuffers[ReadbackBuffersWriteIndex];
1283   Вызывает AddReadbackBufferPass(GraphBuilder, RDG_EVENT_NAME("DistanceFieldAssetReadback"), StreamingRequestsBuffer, [ReadbackBuffer, StreamingRequestsBuffer](FRDGAsyncTask, FRHICommandList& RHICmdList) { ReadbackBuffer->EnqueueCopy(RHICmdList, StreamingRequestsBuffer->GetRHI(), 0u); })
1289   Записывает в ReadbackBuffersWriteIndex значение (ReadbackBuffersWriteIndex + 1u) % MaxStreamingReadbackBuffers
1290   Записывает в ReadbackBuffersNumPending значение FMath::Min(ReadbackBuffersNumPending + 1u, MaxStreamingReadbackBuffers)
```

<a id="sym-1529166"></a>

## FDistanceFieldSceneData::GenerateStreamingRequests::__anon6cbde1f20102

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1230 · function

```
FDistanceFieldSceneData::GenerateStreamingRequests::__anon6cbde1f20102(const FSceneRenderer* Renderer, const FViewInfo& View)
```

Лямбда AST · строки 1230–1260

```
1229 Захват лямбды — [&]
1231 Объявляет — const bool bLumenEnabled = Renderer->IsLumenEnabled(View);
1233 Объявляет — FDFVector3 PreViewTranslation(View.ViewMatrices.GetPreViewTranslation());
1235 Объявляет — FComputeDistanceFieldAssetWantedMipsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComputeDistanceFieldAssetWantedMipsCS::FParameters>();
1236 Вызывает checkf(DistanceField::NumMips == 3, TEXT("Shader needs to be updated"))
1237 Записывает в PassParameters->RWDistanceFieldAssetWantedNumMips значение GraphBuilder.CreateUAV(WantedNumMips)
1238 Записывает в PassParameters->RWDistanceFieldAssetStreamingRequests значение GraphBuilder.CreateUAV(StreamingRequestsBuffer)
1239 Записывает в PassParameters->DistanceFieldObjectBuffers значение DistanceField::SetupObjectBufferParameters(GraphBuilder, *this)
1240 Записывает в PassParameters->DebugForceNumMips значение FMath::Clamp(CVarDebugForceNumMips.GetValueOnRenderThread(), 0, DistanceField::NumMips)
1241 Объявляет — extern int32 GAOGlobalDistanceFieldNumClipmaps;
1243 Записывает в PassParameters->Mip1WorldTranslatedCenter значение FVector3f(View.ViewMatrices.GetViewOrigin() + View.ViewMatrices.GetPreViewTranslation())
1244 Записывает в PassParameters->Mip1WorldExtent значение FVector3f(GlobalDistanceField::GetClipmapExtent(GAOGlobalDistanceFieldNumClipmaps - 1, SceneUpdateInputs.Scene, bLumenEnabled))
1245 Записывает в PassParameters->Mip2WorldTranslatedCenter значение FVector3f(View.ViewMatrices.GetViewOrigin() + View.ViewMatrices.GetPreViewTranslation())
1246 Записывает в PassParameters->Mip2WorldExtent значение FVector3f(GlobalDistanceField::GetClipmapExtent(FMath::Max<int32>(GAOGlobalDistanceFieldNumClipmaps / 2 - 1, 0), SceneUpdateInputs.Scene, bLumenEnabled))
1247 Записывает в PassParameters->PreViewTranslationHigh значение PreViewTranslation.High
1248 Записывает в PassParameters->PreViewTranslationLow значение PreViewTranslation.Low
1250 Объявляет — auto ComputeShader = SceneUpdateInputs.GlobalShaderMap->GetShader<FComputeDistanceFieldAssetWantedMipsCS>();
1252 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ComputeWantedMips"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(NumObjectsInBuffer, FComputeDistanceFieldAssetWantedMipsCS::GetGroupSize()))
1259 Возвращает true
```

<a id="sym-1529167"></a>

## FDistanceFieldSceneData::GenerateStreamingRequests::__anon6cbde1f20202

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1285 · function

```
FDistanceFieldSceneData::GenerateStreamingRequests::__anon6cbde1f20202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1285–1287

```
1284 Захват лямбды — [ReadbackBuffer, StreamingRequestsBuffer]
1286 Вызывает ReadbackBuffer->EnqueueCopy(RHICmdList, StreamingRequestsBuffer->GetRHI(), 0u)
```

<a id="sym-1529168"></a>

## EncodeAssetData

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1294 · function

```
void EncodeAssetData(const FDistanceFieldAssetState & AssetState,const int32 ReversedMipIndex,FVector4f * OutAssetData)
```

AST · строки 1294–1343

```
1296 Объявляет — const FDistanceFieldAssetMipState& MipState = AssetState.ReversedMips[ReversedMipIndex];
1297 Объявляет — const int32 MipIndex = AssetState.BuiltData->Mips.Num() - ReversedMipIndex - 1;
1298 Объявляет — const FSparseDistanceFieldMip& MipBuiltData = AssetState.BuiltData->Mips[MipIndex];
1299 Объявляет — const FVector2f DistanceFieldToVolumeScaleBias = MipBuiltData.DistanceFieldToVolumeScaleBias;
1300 Объявляет — const int32 NumMips = AssetState.ReversedMips.Num();
1302 Вызывает check(NumMips <= DistanceField::NumMips)
1303 Вызывает check(DistanceField::NumMips < 4)
1304 Вызывает check(MipBuiltData.IndirectionDimensions.X < DistanceField::MaxIndirectionDimension && MipBuiltData.IndirectionDimensions.Y < DistanceField::MaxIndirectionDimension && MipBuiltData.IndirectionDimensions.Z < DistanceField::MaxIndirectionDimension)
1308 Объявляет — uint32 IntVector0[4] = { (uint32)MipBuiltData.IndirectionDimensions.X | (uint32)(MipBuiltData.IndirectionDimensions.Y << 10) | (uint32)(MipBuiltData.IndirectionDimensions.Z << 20) | (uint32)(NumMips << 30), (uint32)MipState.IndirectionTableOffset, 0, 0 };
1317 Объявляет — FVector4f FloatVector0;
1318 Записывает в FloatVector0.X значение *(const float*)&IntVector0[0]
1319 Записывает в FloatVector0.Y значение *(const float*)&IntVector0[1]
1320 Записывает в FloatVector0.Z значение *(const float*)&IntVector0[2]
1321 Записывает в FloatVector0.W значение *(const float*)&IntVector0[3]
1323 Объявляет — FVector4f VolumeToIndirectionScale = FVector4f(MipBuiltData.VolumeToVirtualUVScale, DistanceFieldToVolumeScaleBias.X);
1324 Обновляет VolumeToIndirectionScale.X операцией *= с MipBuiltData.IndirectionDimensions.X
1325 Обновляет VolumeToIndirectionScale.Y операцией *= с MipBuiltData.IndirectionDimensions.Y
1326 Обновляет VolumeToIndirectionScale.Z операцией *= с MipBuiltData.IndirectionDimensions.Z
1328 Объявляет — FVector4f VolumeToIndirectionAdd = FVector4f(MipBuiltData.VolumeToVirtualUVAdd, DistanceFieldToVolumeScaleBias.Y);
1329 Обновляет VolumeToIndirectionAdd.X операцией *= с MipBuiltData.IndirectionDimensions.X
1330 Обновляет VolumeToIndirectionAdd.Y операцией *= с MipBuiltData.IndirectionDimensions.Y
1331 Обновляет VolumeToIndirectionAdd.Z операцией *= с MipBuiltData.IndirectionDimensions.Z
1333 Если (GDistanceFieldOffsetDataStructure != 0)
1335   Обновляет VolumeToIndirectionAdd.X операцией += с MipState.IndirectionAtlasOffset.X
1336   Обновляет VolumeToIndirectionAdd.Y операцией += с MipState.IndirectionAtlasOffset.Y
1337   Обновляет VolumeToIndirectionAdd.Z операцией += с MipState.IndirectionAtlasOffset.Z
1340 Записывает в OutAssetData[0] значение FloatVector0
1341 Записывает в OutAssetData[1] значение VolumeToIndirectionScale
1342 Записывает в OutAssetData[2] значение VolumeToIndirectionAdd
```

<a id="sym-1529169"></a>

## FDistanceFieldSceneData::UploadAssetData

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1345 · function

```
void FDistanceFieldSceneData::UploadAssetData(FRDGBuilder & GraphBuilder,const TArray<FDistanceFieldAssetMipId> & AssetDataUploads,FRDGBuffer * AssetDataBufferRDG)
```

AST · строки 1345–1377

```
1347 Если (AssetDataUploads.IsEmpty())
1349   Завершает вызов без значения
1353 Вызывает check(GraphBuilder.RHICmdList.GetGPUMask() == FRHIGPUMask::All())
1355 Вызывает AssetDataUploadBuffer.Init(GraphBuilder, AssetDataUploads.Num(), AssetDataMipStrideFloat4s * sizeof(FVector4f), true, TEXT("DistanceFields.DFAssetDataAssetDataUploadBuffer"))
1357 Перебор — for (FDistanceFieldAssetMipId AssetMipUpload : AssetDataUploads)
1359   Объявляет — const int32 ReversedMipIndex = AssetMipUpload.ReversedMipIndex;
1360   Объявляет — FVector4f* UploadAssetData = (FVector4f*)AssetDataUploadBuffer.Add_GetRef(AssetMipUpload.AssetId.AsInteger() * DistanceField::NumMips + ReversedMipIndex);
1362   Если (AssetStateArray.IsValidId(AssetMipUpload.AssetId))
1364     Объявляет — const FDistanceFieldAssetState& AssetState = AssetStateArray[AssetMipUpload.AssetId];
1365     Вызывает EncodeAssetData(AssetState, ReversedMipIndex, UploadAssetData)
1367   Иначе
1370     Записывает в UploadAssetData[0] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
1371     Записывает в UploadAssetData[1] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
1372     Записывает в UploadAssetData[2] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
1376 Вызывает AssetDataUploadBuffer.ResourceUploadTo(GraphBuilder, AssetDataBufferRDG)
```

<a id="sym-1529170"></a>

## FDistanceFieldSceneData::UploadAllAssetData

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1379 · function

```
void FDistanceFieldSceneData::UploadAllAssetData(FRDGBuilder & GraphBuilder,FRDGBuffer * AssetDataBufferRDG)
```

AST · строки 1379–1417

```
1381 Объявляет — uint32 NumUploads = AssetStateArray.Num() * DistanceField::NumMips;
1382 Если (NumUploads == 0)
1384   Завершает вызов без значения
1388 Вызывает check(GraphBuilder.RHICmdList.GetGPUMask() == FRHIGPUMask::All())
1390 Вызывает AssetDataUploadBuffer.Init(GraphBuilder, NumUploads, AssetDataMipStrideFloat4s * sizeof(FVector4f), true, TEXT("DistanceFields.DFAssetDataUploadBuffer"))
1392 Цикл — for (TSparseSet<FDistanceFieldAssetState, TFDistanceFieldAssetStateFuncs>::TConstIterator It(AssetStateArray); It; ++It)
1394   Объявляет — const FDistanceFieldAssetState& AssetState = *It;
1395   Объявляет — const FSetElementId AssetId = It.GetId();
1397   Если (AssetStateArray.IsValidId(AssetId))
1399     Цикл — for (int32 ReversedMipIndex = 0; ReversedMipIndex < AssetState.ReversedMips.Num(); ReversedMipIndex++)
1402       Объявляет — FVector4f* UploadAssetData = (FVector4f*)AssetDataUploadBuffer.Add_GetRef(AssetId.AsInteger() * DistanceField::NumMips + ReversedMipIndex);
1403       Вызывает EncodeAssetData(AssetStateArray[AssetId], ReversedMipIndex, UploadAssetData)
1406   Иначе
1408     Объявляет — FVector4f* UploadAssetData = (FVector4f*)AssetDataUploadBuffer.Add_GetRef(AssetId.AsInteger() * DistanceField::NumMips);
1410     Записывает в UploadAssetData[0] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
1411     Записывает в UploadAssetData[1] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
1412     Записывает в UploadAssetData[2] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
1416 Вызывает AssetDataUploadBuffer.ResourceUploadTo(GraphBuilder, AssetDataBufferRDG)
```

<a id="sym-1529171"></a>

## FDistanceFieldSceneData::UpdateDistanceFieldAtlas

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1419 · function

```
void FDistanceFieldSceneData::UpdateDistanceFieldAtlas(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,const FSceneRenderUpdateInputs & SceneUpdateInputs,TArray<FDistanceFieldAssetMipId> & DistanceFieldAssetMipAdds,TArray<FSetElementId> & DistanceFieldAssetRemoves)
```

AST · строки 1419–1691

```
1426 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateDistanceFieldAtlas)
1427 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldSceneData::UpdateDistanceFieldAtlas)
1428 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "UpdateDistanceFieldAtlas")
1431 Вызывает check(GraphBuilder.RHICmdList.GetGPUMask() == FRHIGPUMask::All())
1433 Объявляет — TArray<FDistanceFieldAssetMipId> AssetDataUploads;
1435 Перебор — for (FSetElementId AssetSetId : DistanceFieldAssetRemoves)
1437   Объявляет — const FDistanceFieldAssetState& AssetState = AssetStateArray[AssetSetId];
1438   Вызывает check(AssetState.RefCount == 0)
1440   Перебор — for (const FDistanceFieldAssetMipState& MipState : AssetState.ReversedMips)
1442     Если (GDistanceFieldOffsetDataStructure == 0 || GDistanceFieldOffsetDataStructure == 1)
1444       Вызывает IndirectionTableAllocator.Free(MipState.IndirectionTableOffset, MipState.IndirectionDimensions.X * MipState.IndirectionDimensions.Y * MipState.IndirectionDimensions.Z)
1446     Иначе
1448       Вызывает IndirectionAtlasLayout.RemoveElement(MipState.IndirectionAtlasOffset.X, MipState.IndirectionAtlasOffset.Y, MipState.IndirectionAtlasOffset.Z, MipState.IndirectionDimensions.X, MipState.IndirectionDimensions.Y, MipState.IndirectionDimensions.Z)
1452     Если (MipState.NumBricks > 0)
1454       Вызывает check(MipState.AllocatedBlocks.Num() > 0)
1455       Вызывает DistanceFieldAtlasBlockAllocator.Free(MipState.AllocatedBlocks)
1460   Вызывает AssetDataUploads.Add(FDistanceFieldAssetMipId(AssetSetId, 0))
1462   Вызывает AssetStateArray.Remove(AssetSetId)
1465 Объявляет — TArray<FDistanceFieldReadRequest> NewReadRequests;
1467 Вызывает ProcessStreamingRequestsFromGPU(NewReadRequests, AssetDataUploads)
1469 Объявляет — TArray<FDistanceFieldReadRequest> ReadRequestsToUpload;
1470 Объявляет — TArray<FDistanceFieldReadRequest> ReadRequestsToCleanUp;
1472 Вызывает ProcessReadRequests(AssetDataUploads, DistanceFieldAssetMipAdds, ReadRequestsToUpload, ReadRequestsToCleanUp)
1474 Объявляет — int32 NumIndirectionTableAdds = 0;
1475 Объявляет — int32 NumBrickUploads = 0;
1478 Цикл — for (int32 MipAddIndex = 0; MipAddIndex < DistanceFieldAssetMipAdds.Num(); MipAddIndex++)
1480   Объявляет — const int32 Index = GDFReverseAtlasAllocationOrder ? DistanceFieldAssetMipAdds.Num() - MipAddIndex - 1 : MipAddIndex;
1481   Объявляет — FSetElementId AssetSetId = DistanceFieldAssetMipAdds[Index].AssetId;
1482   Объявляет — FDistanceFieldAssetState& AssetState = AssetStateArray[AssetSetId];
1484   Объявляет — const int32 ReversedMipIndex = DistanceFieldAssetMipAdds[Index].ReversedMipIndex;
1487   Вызывает check(ReversedMipIndex == AssetState.ReversedMips.Num())
1489   Объявляет — const int32 MipIndex = AssetState.BuiltData->Mips.Num() - ReversedMipIndex - 1;
1490   Объявляет — const FSparseDistanceFieldMip& MipBuiltData = AssetState.BuiltData->Mips[MipIndex];
1491   Объявляет — FDistanceFieldAssetMipState NewMipState;
1492   Записывает в NewMipState.NumBricks значение MipBuiltData.NumDistanceFieldBricks
1493   Вызывает DistanceFieldAtlasBlockAllocator.Allocate(FMath::DivideAndRoundUp(MipBuiltData.NumDistanceFieldBricks, GDistanceFieldBlockAllocatorSizeInBricks), NewMipState.AllocatedBlocks)
1494   Записывает в NewMipState.IndirectionDimensions значение MipBuiltData.IndirectionDimensions
1495   Объявляет — const int32 NumIndirectionEntries = NewMipState.IndirectionDimensions.X * NewMipState.IndirectionDimensions.Y * NewMipState.IndirectionDimensions.Z;
1497   Если (GDistanceFieldOffsetDataStructure == 0 || GDistanceFieldOffsetDataStructure == 1)
1499     Записывает в NewMipState.IndirectionTableOffset значение IndirectionTableAllocator.Allocate(NumIndirectionEntries)
1501   Иначе
1503     Вызывает IndirectionAtlasLayout.AddElement((uint32&)NewMipState.IndirectionAtlasOffset.X, (uint32&)NewMipState.IndirectionAtlasOffset.Y, (uint32&)NewMipState.IndirectionAtlasOffset.Z, NewMipState.IndirectionDimensions.X, NewMipState.IndirectionDimensions.Y, NewMipState.IndirectionDimensions.Z)
1507   Вызывает AssetState.ReversedMips.Add(MoveTemp(NewMipState))
1509   Обновляет NumIndirectionTableAdds операцией += с NumIndirectionEntries
1510   Обновляет NumBrickUploads операцией += с MipBuiltData.NumDistanceFieldBricks
1514 Объявляет — FRDGTextureRef DistanceFieldBrickVolumeTextureRDG = ResizeBrickAtlasIfNeeded(GraphBuilder, SceneUpdateInputs.GlobalShaderMap);
1516 Объявляет — const uint32 NumAssets = AssetStateArray.GetMaxIndex();
1517 Объявляет — const int32 AssetDataStrideFloat4s = DistanceField::NumMips * AssetDataMipStrideFloat4s;
1519 Объявляет — bool bIndirectionAtlasResized = false;
1521 Объявляет — const uint32 AssetDataSizeBytes = FMath::RoundUpToPowerOfTwo(NumAssets) * AssetDataStrideFloat4s * sizeof(FVector4f);
1522 Объявляет — FRDGBuffer* AssetDataBufferRDG = ResizeStructuredBufferIfNeeded(GraphBuilder, AssetDataBuffer, AssetDataSizeBytes, TEXT("DistanceFields.AssetData"));
1524 Объявляет — FRDGBuffer* IndirectionTableRDG = nullptr;
1525 Объявляет — FRDGTexture* IndirectionAtlasRDG = nullptr;
1527 Если (GDistanceFieldOffsetDataStructure == 0)
1529   Объявляет — const uint32 IndirectionTableSizeBytes = FMath::Max<uint32>(FMath::RoundUpToPowerOfTwo(IndirectionTableAllocator.GetMaxSize()) * sizeof(uint32), 16);
1530   Записывает в IndirectionTableRDG значение ResizeByteAddressBufferIfNeeded(GraphBuilder, IndirectionTable, IndirectionTableSizeBytes, TEXT("DistanceFields.IndirectionTable.Uint"))
1532 Иначе
1532   Если (GDistanceFieldOffsetDataStructure == 1)
1534     Объявляет — const uint32 Indirection2TableNumElements = FMath::Max<uint32>(FMath::RoundUpToPowerOfTwo(IndirectionTableAllocator.GetMaxSize()), 16);
1535     Записывает в IndirectionTableRDG значение ResizeBufferIfNeeded(GraphBuilder, IndirectionTable, PF_A2B10G10R10, Indirection2TableNumElements, TEXT("DistanceFields.IndirectionTable.Float"))
1537   Иначе
1539     Записывает в bIndirectionAtlasResized значение ResizeIndirectionAtlasIfNeeded(GraphBuilder, SceneUpdateInputs.GlobalShaderMap, IndirectionAtlasRDG)
1543 Объявляет — const FIntVector AtlasDimensions = BrickTextureDimensionsInBricks * DistanceField::BrickSize;
1544 Объявляет — const SIZE_T AtlasSizeBytes = AtlasDimensions.X * AtlasDimensions.Y * AtlasDimensions.Z * GPixelFormats[DistanceField::DistanceFieldFormat].BlockBytes;
1545 Объявляет — const SIZE_T IndirectionTableBytes = TryGetSize(IndirectionTable);
1547 Объявляет — const FIntVector IndirectionAtlasSize = IndirectionAtlas ? IndirectionAtlas->GetDesc().GetSize() : FIntVector::ZeroValue;
1548 Объявляет — const SIZE_T IndirectionTextureBytes = IndirectionAtlasSize.X * IndirectionAtlasSize.Y * IndirectionAtlasSize.Z * GPixelFormats[PF_A2B10G10R10].BlockBytes;
1550 Объявляет — float AtlasSizeMB = float(AtlasSizeBytes) / (1024.0f * 1024.0f);
1551 Объявляет — float IndirectionTableSizeMB = float(IndirectionTableBytes) / (1024.0f * 1024.0f);
1552 Объявляет — float IndirectionAtlasSizeMB = float(IndirectionTextureBytes) / (1024.0f * 1024.0f);
1553 Вызывает CSV_CUSTOM_STAT(DistanceField, AtlasMB, AtlasSizeMB, ECsvCustomStatOp::Set)
1554 Вызывает CSV_CUSTOM_STAT(DistanceField, IndirectionTableMB, IndirectionTableSizeMB, ECsvCustomStatOp::Set)
1555 Вызывает CSV_CUSTOM_STAT(DistanceField, IndirectionAtlasMB, IndirectionAtlasSizeMB, ECsvCustomStatOp::Set)
1559 Объявляет — FDistanceFieldAsyncUpdateParameters& UpdateParameters = *GraphBuilder.AllocObject<FDistanceFieldAsyncUpdateParameters>(BrickUploadCoordinatesBuffer, BrickUploadDataBuffer, IndirectionUploadIndicesBuffer, IndirectionUploadDataBuffer);
1560 Записывает в UpdateParameters.DistanceFieldSceneData значение this
1562 Объявляет — FDistanceFieldIndirectionAtlasUpload& IndirectionAtlasUpload = UpdateParameters.IndirectionAtlasUpload;
1563 Объявляет — FDistanceFieldAtlasUpload& AtlasUpload = UpdateParameters.AtlasUpload;
1565 Вызывает check(ReadRequestsToUpload.Num() == 0 && NumIndirectionTableAdds == 0 || ReadRequestsToUpload.Num() > 0 && NumIndirectionTableAdds > 0)
1567 Если (NumIndirectionTableAdds > 0)
1570   Если (GDistanceFieldOffsetDataStructure == 0)
1572     Записывает в UpdateParameters.IndirectionTableUploader значение IndirectionTableUploadBuffer.Begin(GraphBuilder, IndirectionTableRDG, NumIndirectionTableAdds, sizeof(uint32), TEXT("DistanceFields.IndirectionTableUploadBuffer.Uint"))
1574   Иначе
1574     Если (GDistanceFieldOffsetDataStructure == 1)
1576       Записывает в UpdateParameters.IndirectionTableUploader значение IndirectionTableUploadBuffer.Begin(GraphBuilder, IndirectionTableRDG, NumIndirectionTableAdds, sizeof(FVector4f), TEXT("DistanceFields.IndirectionFloatUploadBuffer.Float"))
1578     Иначе
1581       Вызывает IndirectionAtlasUpload.Allocate(GraphBuilder.RHICmdList, NumIndirectionTableAdds)
1585 Если (NumBrickUploads > 0)
1588   Вызывает AtlasUpload.Allocate(GraphBuilder.RHICmdList, NumBrickUploads, DistanceField::BrickSize)
1593 Записывает в bHasPendingStreaming значение (ReadRequests.Num() + NewReadRequests.Num()) > 0
1595 Если (NewReadRequests.Num() || ReadRequestsToUpload.Num() || ReadRequestsToCleanUp.Num())
1597   Записывает в UpdateParameters.NewReadRequests значение MoveTemp(NewReadRequests)
1598   Записывает в UpdateParameters.ReadRequestsToUpload значение MoveTemp(ReadRequestsToUpload)
1599   Записывает в UpdateParameters.ReadRequestsToCleanUp значение MoveTemp(ReadRequestsToCleanUp)
1601   Вызывает GraphBuilder.AddCommandListSetupTask([this, &UpdateParameters] (FRHICommandListBase& RHICmdList) { AsyncUpdate(RHICmdList, UpdateParameters); })
1607 Если (NumBrickUploads > 0 || NumIndirectionTableAdds > 0)
1609   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_WaitOnDistanceFieldStreamingUpdate)
1610   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitOnDistanceFieldStreamingUpdate)
1612   Если (NumIndirectionTableAdds > 0)
1614     Если (GDistanceFieldOffsetDataStructure == 0 || GDistanceFieldOffsetDataStructure == 1)
1616       Вызывает IndirectionTableUploadBuffer.End(GraphBuilder, UpdateParameters.IndirectionTableUploader)
1617       Вызывает ExternalAccessQueue.Add(IndirectionTableRDG, ERHIAccess::SRVMask, ERHIPipeline::All)
1619     Иначе
1621       Объявляет — TShaderMapRef<FScatterUploadDistanceFieldIndirectionAtlasCS> ComputeShader(SceneUpdateInputs.GlobalShaderMap);
1623       Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FScatterUploadDistanceFieldIndirectionAtlasCS::FParameters>();
1624       Записывает в PassParameters->RWIndirectionAtlas значение GraphBuilder.CreateUAV(IndirectionAtlasRDG)
1625       Записывает в PassParameters->IndirectionUploadIndices значение IndirectionAtlasUpload.IndirectionUploadIndicesBuffer.SRV
1626       Записывает в PassParameters->IndirectionUploadData значение IndirectionAtlasUpload.IndirectionUploadDataBuffer.SRV
1627       Записывает в PassParameters->IndirectionAtlasSize значение IndirectionAtlasRDG->Desc.GetSize()
1628       Записывает в PassParameters->NumIndirectionUploads значение NumIndirectionTableAdds
1630       Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ScatterUploadDistanceFieldIndirectionAtlas"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(NumIndirectionTableAdds, FScatterUploadDistanceFieldIndirectionAtlasCS::GetGroupSize()))
1637       Вызывает ExternalAccessQueue.Add(IndirectionAtlasRDG, ERHIAccess::SRVMask)
1642 Если (NumBrickUploads > 0)
1645   Объявляет — const int32 MaxBrickUploadsPerPass = (int32)FMath::Min<int64>((int64)GRHIMaxDispatchThreadGroupsPerDimension.Z * FScatterUploadDistanceFieldAtlasCS::GetGroupSize() / DistanceField::BrickSize, MAX_int32);
1647   Цикл — for (int32 StartBrickIndex = 0; StartBrickIndex < NumBrickUploads; StartBrickIndex += MaxBrickUploadsPerPass)
1649     Объявляет — const int32 NumBrickUploadsThisPass = FMath::Min(MaxBrickUploadsPerPass, NumBrickUploads - StartBrickIndex);
1650     Объявляет — FScatterUploadDistanceFieldAtlasCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FScatterUploadDistanceFieldAtlasCS::FParameters>();
1652     Записывает в PassParameters->RWDistanceFieldBrickAtlas значение GraphBuilder.CreateUAV(DistanceFieldBrickVolumeTextureRDG)
1653     Записывает в PassParameters->BrickUploadCoordinates значение AtlasUpload.BrickUploadCoordinatesBuffer.SRV
1654     Записывает в PassParameters->BrickUploadData значение AtlasUpload.BrickUploadDataBuffer.SRV
1655     Записывает в PassParameters->StartBrickIndex значение StartBrickIndex
1656     Записывает в PassParameters->NumBrickUploads значение NumBrickUploadsThisPass
1657     Записывает в PassParameters->BrickSize значение DistanceField::BrickSize
1659     Объявляет — auto ComputeShader = SceneUpdateInputs.GlobalShaderMap->GetShader<FScatterUploadDistanceFieldAtlasCS>();
1661     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ScatterUploadDistanceFieldAtlas"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(FIntVector(DistanceField::BrickSize, DistanceField::BrickSize, NumBrickUploadsThisPass * DistanceField::BrickSize), FScatterUploadDistanceFieldAtlasCS::GetGroupSize()))
1671 Если (bIndirectionAtlasResized)
1673   Вызывает UploadAllAssetData(GraphBuilder, AssetDataBufferRDG)
1675 Иначе
1677   Вызывает UploadAssetData(GraphBuilder, AssetDataUploads, AssetDataBufferRDG)
1680 Вызывает GenerateStreamingRequests(GraphBuilder, SceneUpdateInputs)
1682 Если (GDistanceFieldAtlasLogStats)
1684   Объявляет — const bool bDumpAssetStats = GDistanceFieldAtlasLogStats > 1;
1685   Вызывает ListMeshDistanceFields(bDumpAssetStats)
1686   Записывает в GDistanceFieldAtlasLogStats значение 0
1689 Вызывает ExternalAccessQueue.Add(DistanceFieldBrickVolumeTextureRDG, ERHIAccess::SRVMask, ERHIPipeline::All)
1690 Вызывает ExternalAccessQueue.Add(AssetDataBufferRDG, ERHIAccess::SRVMask, ERHIPipeline::All)
```

<a id="sym-1529172"></a>

## FDistanceFieldSceneData::UpdateDistanceFieldAtlas::__anon6cbde1f20302

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1602 · function

```
FDistanceFieldSceneData::UpdateDistanceFieldAtlas::__anon6cbde1f20302(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1602–1604

```
1601 Захват лямбды — [this, &UpdateParameters]
1603 Вызывает AsyncUpdate(RHICmdList, UpdateParameters)
```

<a id="sym-1529173"></a>

## FDistanceFieldSceneData::ListMeshDistanceFields

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1693 · function

```
void FDistanceFieldSceneData::ListMeshDistanceFields(bool bDumpAssetStats) const
```

AST · строки 1693–1808

```
1695 Объявляет — SIZE_T BlockAllocatorWasteBytes = 0;
1697 Операция — struct FMeshDistanceFieldStats { int32 LoadedMips; int32 WantedMips; SIZE_T BrickMemoryBytes; SIZE_T IndirectionMemoryBytes; FIntVector Resolution; FName AssetName; }
1707 Операция — struct FMipStats { SIZE_T BrickMemoryBytes; SIZE_T IndirectionMemoryBytes; }
1713 Объявляет — TArray<FMeshDistanceFieldStats> AssetStats;
1714 Объявляет — TArray<FMipStats> MipStats;
1715 Вызывает MipStats.AddZeroed(DistanceField::NumMips)
1717 Объявляет — const uint32 BrickSizeBytes = GPixelFormats[DistanceField::DistanceFieldFormat].BlockBytes * DistanceField::BrickSize * DistanceField::BrickSize * DistanceField::BrickSize;
1719 Цикл — for (TSparseSet<FDistanceFieldAssetState, TFDistanceFieldAssetStateFuncs>::TConstIterator It(AssetStateArray); It; ++It)
1721   Объявляет — const FDistanceFieldAssetState& AssetState = *It;
1723   Объявляет — FMeshDistanceFieldStats Stats;
1724   Записывает в Stats.Resolution значение AssetState.BuiltData->Mips[0].IndirectionDimensions * DistanceField::UniqueDataBrickSize
1725   Записывает в Stats.BrickMemoryBytes значение 0
1726   Записывает в Stats.IndirectionMemoryBytes значение 0
1727   Записывает в Stats.AssetName значение AssetState.BuiltData->AssetName
1728   Записывает в Stats.LoadedMips значение AssetState.ReversedMips.Num()
1729   Записывает в Stats.WantedMips значение AssetState.WantedNumMips
1731   Цикл — for (int32 ReversedMipIndex = 0; ReversedMipIndex < AssetState.ReversedMips.Num(); ReversedMipIndex++)
1733     Объявляет — const FDistanceFieldAssetMipState& MipState = AssetState.ReversedMips[ReversedMipIndex];
1734     Объявляет — const SIZE_T MipBrickBytes = MipState.NumBricks * BrickSizeBytes;
1736     Обновляет BlockAllocatorWasteBytes операцией += с MipState.AllocatedBlocks.Num() * GDistanceFieldBlockAllocatorSizeInBricks * BrickSizeBytes - MipBrickBytes
1737     Обновляет MipStats[ReversedMipIndex].BrickMemoryBytes операцией += с MipBrickBytes
1738     Обновляет Stats.BrickMemoryBytes операцией += с MipBrickBytes
1740     Объявляет — const SIZE_T MipIndirectionBytes = MipState.IndirectionDimensions.X * MipState.IndirectionDimensions.Y * MipState.IndirectionDimensions.Z * sizeof(uint32);
1741     Обновляет MipStats[ReversedMipIndex].IndirectionMemoryBytes операцией += с MipIndirectionBytes
1742     Обновляет Stats.IndirectionMemoryBytes операцией += с MipIndirectionBytes
1745   Вызывает AssetStats.Add(Stats)
1748 Операция — struct FMeshDistanceFieldStatsSorter { bool operator()( const FMeshDistanceFieldStats& A, const FMeshDistanceFieldStats& B ) const { return A.BrickMemoryBytes > B.BrickMemoryBytes; } }
1756 Вызывает AssetStats.Sort(FMeshDistanceFieldStatsSorter())
1758 Объявляет — const FIntVector AtlasDimensions = BrickTextureDimensionsInBricks * DistanceField::BrickSize;
1759 Объявляет — const SIZE_T AtlasSizeBytes = AtlasDimensions.X * AtlasDimensions.Y * AtlasDimensions.Z * GPixelFormats[DistanceField::DistanceFieldFormat].BlockBytes;
1760 Объявляет — const SIZE_T AtlasUsedBytes = DistanceFieldAtlasBlockAllocator.GetAllocatedSize() * GDistanceFieldBlockAllocatorSizeInBricks * BrickSizeBytes;
1761 Объявляет — const float BlockAllocatorWasteMb = BlockAllocatorWasteBytes / 1024.0f / 1024.0f;
1762 Объявляет — const SIZE_T IndirectionTableBytes = TryGetSize(IndirectionTable);
1763 Объявляет — const FIntVector IndirectionAtlasSize = IndirectionAtlas ? IndirectionAtlas->GetDesc().GetSize() : FIntVector::ZeroValue;
1764 Объявляет — const SIZE_T IndirectionTextureBytes = IndirectionAtlasSize.X * IndirectionAtlasSize.Y * IndirectionAtlasSize.Z * GPixelFormats[PF_A2B10G10R10].BlockBytes;
1765 Объявляет — const int32 BrickAtlasSizeXYInBricks = CVarBrickAtlasSizeXYInBricks.GetValueOnRenderThread();
1766 Объявляет — const float MaxAtlasSizeMb = CVarMaxAtlasDepthInBricks.GetValueOnRenderThread() * BrickAtlasSizeXYInBricks * BrickAtlasSizeXYInBricks * BrickSizeBytes / 1024.0f / 1024.0f;
1768 Вызывает UE_LOGF(LogDistanceField, Log, "Mesh Distance Field Atlas %ux%ux%u = %.1fMb (%.1fMb target max), with %.1fMb free, %.1fMb block allocator waste, Indirection Table %.1fMb, Indirection Texture %.1fMb", AtlasDimensions.X, AtlasDimensions.Y, AtlasDimensions.Z, AtlasSizeBytes / 1024.0f / 1024.0f, MaxAtlasSizeMb, (AtlasSizeBytes - AtlasUsedBytes) / 1024.0f / 1024.0f, BlockAllocatorWasteMb, IndirectionTableBytes / 1024.0f / 1024.0f, IndirectionTextureBytes / 1024.0f / 1024.0f)
1780 Цикл — for (int32 ReversedMipIndex = 0; ReversedMipIndex < DistanceField::NumMips; ReversedMipIndex++)
1782   Вызывает UE_LOGF(LogDistanceField, Log, "   Bricks at Mip%u: %.1fMb, %.1f%%", ReversedMipIndex, MipStats[ReversedMipIndex].BrickMemoryBytes / 1024.0f / 1024.0f, 100.0f * MipStats[ReversedMipIndex].BrickMemoryBytes / (float)AtlasUsedBytes)
1788 Если (bDumpAssetStats)
1790   Вызывает UE_LOGF(LogDistanceField, Log, "")
1791   Вызывает UE_LOGF(LogDistanceField, Log, "Dumping mesh distance fields for %u mesh assets", AssetStats.Num())
1792   Вызывает UE_LOGF(LogDistanceField, Log, "   Memory Mb, Loaded Mips / Wanted Mips, Mip0 Resolution, Asset Name")
1794   Цикл — for (int32 EntryIndex = 0; EntryIndex < AssetStats.Num(); EntryIndex++)
1796     Объявляет — const FMeshDistanceFieldStats& MeshStats = AssetStats[EntryIndex];
1798     Вызывает UE_LOGF(LogDistanceField, Log, "   %.2fMb, %u%ls, %dx%dx%d, %ls", (MeshStats.BrickMemoryBytes + MeshStats.IndirectionMemoryBytes) / 1024.0f / 1024.0f, MeshStats.LoadedMips, MeshStats.LoadedMips == MeshStats.WantedMips ? TEXT("") : *FString::Printf(TEXT(" / %u"), MeshStats.WantedMips), MeshStats.Resolution.X, MeshStats.Resolution.Y, MeshStats.Resolution.Z, *MeshStats.AssetName.ToString())
```

<a id="sym-1529174"></a>

## FDistanceFieldSceneData::ListMeshDistanceFields::FMeshDistanceFieldStatsSorter::operator ()

Source/Runtime/Renderer/Private/DistanceFieldStreaming.cpp, строка 1750 · function

```
bool FDistanceFieldSceneData::ListMeshDistanceFields::FMeshDistanceFieldStatsSorter::operator ()(const FMeshDistanceFieldStats & A,const FMeshDistanceFieldStats & B) const
```

Результат определяет оператор > для левого операнда A.BrickMemoryBytes и правого операнда B.BrickMemoryBytes.

AST · строки 1750–1753

```
1752 Возвращает A.BrickMemoryBytes > B.BrickMemoryBytes
```

<a id="sym-1529175"></a>

## FVisualizeMeshDistanceFieldCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 32 · prototype

```
FVisualizeMeshDistanceFieldCS::DECLARE_GLOBAL_SHADER(FVisualizeMeshDistanceFieldCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529176"></a>

## FVisualizeMeshDistanceFieldCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 33 · prototype

```
FVisualizeMeshDistanceFieldCS::SHADER_USE_PARAMETER_STRUCT(FVisualizeMeshDistanceFieldCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529177"></a>

## FVisualizeMeshDistanceFieldCS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 43 · function

```
FParameters, FVisualizeMeshDistanceFieldCS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 43–67

```
59 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
61 Если (!PermutationVector.Get<FCoverageBasedExpand>() && PermutationVector.Get<FSimpleCoverageBasedExpand>())
63   Возвращает false
66 Возвращает ShouldCompileDistanceFieldAOShaders(Parameters.Platform)
```

<a id="sym-1529178"></a>

## FVisualizeMeshDistanceFieldCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 69 · function

```
void FVisualizeMeshDistanceFieldCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 69–74

```
71 Вызывает OutEnvironment.SetDefine(TEXT("DOWNSAMPLE_FACTOR"), GAODownsampleFactor)
72 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), GDistanceFieldAOTileSizeX)
73 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEY"), GDistanceFieldAOTileSizeY)
```

<a id="sym-1529179"></a>

## FVisualizeDistanceFieldUpsamplePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 82 · prototype

```
FVisualizeDistanceFieldUpsamplePS::DECLARE_GLOBAL_SHADER(FVisualizeDistanceFieldUpsamplePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529180"></a>

## FVisualizeDistanceFieldUpsamplePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 83 · prototype

```
FVisualizeDistanceFieldUpsamplePS::SHADER_USE_PARAMETER_STRUCT(FVisualizeDistanceFieldUpsamplePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529181"></a>

## FVisualizeDistanceFieldUpsamplePS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 86 · function

```
FParameters, FVisualizeDistanceFieldUpsamplePS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Возвращает результат ShouldCompileDistanceFieldAOShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–95

```
94 Возвращает ShouldCompileDistanceFieldAOShaders(Parameters.Platform)
```

<a id="sym-1529182"></a>

## FVisualizeDistanceFieldUpsamplePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 97 · function

```
void FVisualizeDistanceFieldUpsamplePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 97–100

```
99 Вызывает OutEnvironment.SetDefine(TEXT("DOWNSAMPLE_FACTOR"), GAODownsampleFactor)
```

<a id="sym-1529183"></a>

## FSceneRenderer::RenderMeshDistanceFieldVisualization

Source/Runtime/Renderer/Private/DistanceFieldVisualization.cpp, строка 105 · function

```
void FSceneRenderer::RenderMeshDistanceFieldVisualization(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures)
```

AST · строки 105–201

```
107 Объявляет — const bool bVisualizeGlobalDistanceField = ViewFamily.EngineShowFlags.VisualizeGlobalDistanceField;
108 Объявляет — const bool bVisualizeMeshDistanceFields = ViewFamily.EngineShowFlags.VisualizeMeshDistanceFields && (Scene->DistanceFieldSceneData.NumObjectsInBuffer > 0) && !bVisualizeGlobalDistanceField;
112 Если (!DoesPlatformSupportDistanceFields(ShaderPlatform) || !IsUsingDistanceFields(ShaderPlatform) || !(bVisualizeGlobalDistanceField || bVisualizeMeshDistanceFields))
116   Завершает вызов без значения
119 Вызывает check(!Scene->DistanceFieldSceneData.HasPendingOperations())
121 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AOIssueGPUWork)
123 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "VisualizeMeshDistanceFields")
125 Объявляет — FRDGTextureRef VisualizeResultTexture = nullptr;
127 Объявляет — const FViewInfo& FirstView = Views[0];
128 Объявляет — const FIntPoint BufferSize = GetBufferSizeForAO(FirstView);
129 Объявляет — const FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(BufferSize, PF_FloatRGBA, FClearValueBinding::None, TexCreate_UAV));
130 Записывает в VisualizeResultTexture значение GraphBuilder.CreateTexture(Desc, TEXT("VisualizeDistanceField"))
133 Объявляет — const FDistanceFieldAOParameters DFAOParameters = FDistanceFieldAOParameters(Scene->DefaultMaxDistanceFieldOcclusionDistance);
135 Перебор — for (const FViewInfo& View : Views)
137   Объявляет — FRDGBufferRef ObjectIndirectArguments = nullptr;
138   Объявляет — FDistanceFieldCulledObjectBufferParameters CulledObjectBufferParameters;
140   Если (bVisualizeMeshDistanceFields)
142     Вызывает AllocateDistanceFieldCulledObjectBuffers( GraphBuilder, FMath::DivideAndRoundUp(Scene->DistanceFieldSceneData.NumObjectsInBuffer, 256) * 256, ObjectIndirectArguments, CulledObjectBufferParameters)
148     Вызывает CullObjectsToView(GraphBuilder, *Scene, View, DFAOParameters, CulledObjectBufferParameters)
151   Объявляет — uint32 GroupSizeX = FMath::DivideAndRoundUp(View.ViewRect.Size().X / GAODownsampleFactor, GDistanceFieldAOTileSizeX);
152   Объявляет — uint32 GroupSizeY = FMath::DivideAndRoundUp(View.ViewRect.Size().Y / GAODownsampleFactor, GDistanceFieldAOTileSizeY);
154   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
156   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FVisualizeMeshDistanceFieldCS::FParameters>();
157   Записывает в PassParameters->View значение View.ViewUniformBuffer
158   Записывает в PassParameters->ForwardLightStruct значение View.ForwardLightingResources.ForwardLightUniformBuffer
159   Записывает в PassParameters->ReflectionStruct значение CreateReflectionUniformBuffer(GraphBuilder, View)
160   Записывает в PassParameters->DistanceFieldObjectBuffers значение DistanceField::SetupObjectBufferParameters(GraphBuilder, Scene->DistanceFieldSceneData)
161   Записывает в PassParameters->DistanceFieldCulledObjectBuffers значение CulledObjectBufferParameters
162   Записывает в PassParameters->DistanceFieldAtlas значение DistanceField::SetupAtlasParameters(GraphBuilder, Scene->DistanceFieldSceneData)
163   Записывает в PassParameters->AOParameters значение DistanceField::SetupAOShaderParameters(DFAOParameters)
164   Записывает в PassParameters->GlobalDistanceFieldParameters значение SetupGlobalDistanceFieldParameters(View.GlobalDistanceFieldInfo.ParameterData)
165   Записывает в PassParameters->NumGroups значение FVector2f(GroupSizeX, GroupSizeY)
166   Записывает в PassParameters->SceneTextures значение SceneTextures.UniformBuffer
167   Записывает в PassParameters->MobileSceneTextures значение SceneTextures.MobileUniformBuffer
168   Записывает в PassParameters->RWVisualizeMeshDistanceFields значение GraphBuilder.CreateUAV(VisualizeResultTexture)
170   Объявляет — FVisualizeMeshDistanceFieldCS::FPermutationDomain PermutationVector;
171   Вызывает PermutationVector.Set<FVisualizeMeshDistanceFieldCS::FUseGlobalDistanceFieldDim>(bVisualizeGlobalDistanceField)
172   Вызывает PermutationVector.Set<FVisualizeMeshDistanceFieldCS::FMonochromeVisualizationDim>(GDistanceFieldsVisualizeMonochrome != 0)
173   Вызывает PermutationVector.Set<FVisualizeMeshDistanceFieldCS::FCoverageBasedExpand>(IsLumenEnabled(View))
174   Вызывает PermutationVector.Set<FVisualizeMeshDistanceFieldCS::FSimpleCoverageBasedExpand>(IsLumenEnabled(View) && Lumen::UseGlobalSDFSimpleCoverageBasedExpand())
175   Объявляет — extern int32 GDistanceFieldOffsetDataStructure;
176   Вызывает PermutationVector.Set<FVisualizeMeshDistanceFieldCS::FOffsetDataStructure>(GDistanceFieldOffsetDataStructure)
178   Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FVisualizeMeshDistanceFieldCS>(PermutationVector);
180   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("VisualizeMeshDistanceFieldCS"), ComputeShader, PassParameters, FIntVector(GroupSizeX, GroupSizeY, 1))
183 Перебор — for (const FViewInfo& View : Views)
185   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
187   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FVisualizeDistanceFieldUpsamplePS::FParameters>();
188   Записывает в PassParameters->View значение View.ViewUniformBuffer
189   Записывает в PassParameters->VisualizeDistanceFieldTexture значение VisualizeResultTexture
190   Записывает в PassParameters->VisualizeDistanceFieldSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
191   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneTextures.Color.Target, ERenderTargetLoadAction::ELoad)
192   Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneTextures.Depth.Target, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilRead)
194   Объявляет — const FScreenPassTextureViewport InputViewport(VisualizeResultTexture, GetDownscaledRect(View.ViewRect, GAODownsampleFactor));
195   Объявляет — const FScreenPassTextureViewport OutputViewport(SceneTextures.Color.Target, View.ViewRect);
197   Объявляет — auto PixelShader = View.ShaderMap->GetShader<FVisualizeDistanceFieldUpsamplePS>();
199   Вызывает AddDrawScreenPass(GraphBuilder, {}, View, OutputViewport, InputViewport, PixelShader, PassParameters)
```

<a id="sym-1529184"></a>

## DEFINE_GPU_DRAWCALL_STAT

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 69 · prototype

```
DEFINE_GPU_DRAWCALL_STAT(Distortion)
```

[Одноимённые определения макроса](macros.md#macro-405)

<a id="sym-1529185"></a>

## SHADER_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 128 · prototype

```
FDistortionPassUniformParameters, SHADER_PARAMETER_STRUCT(FSceneTextureUniformParameters,SceneTextures)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-1529186"></a>

## GetRefractionOffsetQuality

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 138 · function

```
uint32 GetRefractionOffsetQuality(EShaderPlatform InPlatform)
```

AST · строки 138–142

```
140 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarRefractionOffsetQualityPlatform(TEXT("r.Refraction.OffsetQuality"));
141 Возвращает CVarRefractionOffsetQualityPlatform.Get(InPlatform)
```

<a id="sym-1529187"></a>

## GetGlobalRefractionQuality

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 144 · function

```
int32 GetGlobalRefractionQuality()
```

AST · строки 144–148

```
146 Объявляет — static const auto ICVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RefractionQuality"));
147 Возвращает ICVar->GetValueOnAnyThread()
```

<a id="sym-1529188"></a>

## FSceneRenderer::GetRefractionQuality

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 150 · function

```
int32 FSceneRenderer::GetRefractionQuality(const FSceneViewFamily & ViewFamily)
```

AST · строки 150–153

```
152 Возвращает ViewFamily.EngineShowFlags.Refraction ? GetGlobalRefractionQuality() : 0
```

<a id="sym-1529189"></a>

## SetupDistortionParams

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 155 · function

```
void SetupDistortionParams(FVector4f & DistortionParams,const FViewInfo & View)
```

AST · строки 155–172

```
157 Объявляет — float Ratio = View.UnscaledViewRect.Width() / (float)View.UnscaledViewRect.Height();
158 Записывает в DistortionParams.X значение View.ViewMatrices.GetViewToClip().M[0][0]
159 Записывает в DistortionParams.Y значение Ratio
160 Записывает в DistortionParams.Z значение (float)View.UnscaledViewRect.Width()
161 Записывает в DistortionParams.W значение (float)View.UnscaledViewRect.Height()
164 Если (View.bIsSinglePassStereo)
166   Объявляет — const FSceneView* InstancedView = View.GetInstancedView();
167   Если (InstancedView)
169     Записывает в DistortionParams.Y значение InstancedView->ViewMatrices.GetViewToClip().M[0][0]
```

<a id="sym-1529190"></a>

## CreateDistortionPassUniformBuffer

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 174 · function

```
TRDGUniformBufferRef<FDistortionPassUniformParameters> CreateDistortionPassUniformBuffer(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

AST · строки 174–185

```
176 Объявляет — auto* Parameters = GraphBuilder.AllocParameters<FDistortionPassUniformParameters>();
177 Вызывает SetupSceneTextureUniformParameters(GraphBuilder, View.GetSceneTexturesChecked(), View.FeatureLevel, ESceneTextureSetupMode::All, Parameters->SceneTextures)
178 Вызывает SetupDistortionParams(Parameters->DistortionParams, View)
179 Вызывает Substrate::BindSubstrateForwardPasslUniformParameters(GraphBuilder, View, Parameters->Substrate)
180 Записывает в Parameters->AVSM значение HeterogeneousVolumes::GetAdaptiveVolumetricCameraMapParameters(GraphBuilder, View.ViewState)
181 Записывает в Parameters->UseAVSM значение CVarRefractionUseAVSM.GetValueOnRenderThread() != 0
182 Записывает в Parameters->TransmittanceThreshold значение FMath::Clamp(CVarRefractionTransmittanceThreshold.GetValueOnRenderThread(), 0.0, 1.0)
184 Возвращает GraphBuilder.CreateUniformBuffer(Parameters)
```

<a id="sym-1529191"></a>

## GetSubstrateEnabledUseRoughRefraction

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 187 · function

```
bool GetSubstrateEnabledUseRoughRefraction()
```

AST · строки 187–190

```
189 Возвращает Substrate::IsSubstrateEnabled() && !CVarDisableDistortion.GetValueOnAnyThread() && CVarRefractionBlur.GetValueOnAnyThread() > 0
```

<a id="sym-1529192"></a>

## FDistortionScreenPS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 201 · function

```
FParameters, FDistortionScreenPS::SHADER_PARAMETER_STRUCT_INCLUDE(FViewShaderParameters,View)
```

Границы Ctags · строки 201–234

```
232 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
233 Возвращает !PermutationVector.Get<FUseMSAADim>() || IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1529193"></a>

## FDistortionScreenPS::FDistortionScreenPS

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 236 · prototype

```
FDistortionScreenPS::FDistortionScreenPS()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1529194"></a>

## FDistortionScreenPS::FDistortionScreenPS

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 237 · function

```
FDistortionScreenPS::FDistortionScreenPS(const FGlobalShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 237–239

```
238 Инициализирует — : FGlobalShader(Initializer)
239 Пустое тело функции.
```

<a id="sym-1529195"></a>

## FDistortionApplyScreenPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 246 · prototype

```
FDistortionApplyScreenPS::DECLARE_GLOBAL_SHADER(FDistortionApplyScreenPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529196"></a>

## FDistortionApplyScreenPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 247 · prototype

```
FDistortionApplyScreenPS::SHADER_USE_PARAMETER_STRUCT(FDistortionApplyScreenPS,FDistortionScreenPS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529197"></a>

## FDistortionMergeScreenPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 256 · prototype

```
FDistortionMergeScreenPS::DECLARE_GLOBAL_SHADER(FDistortionMergeScreenPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529198"></a>

## FDistortionMergeScreenPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 257 · prototype

```
FDistortionMergeScreenPS::SHADER_USE_PARAMETER_STRUCT(FDistortionMergeScreenPS,FDistortionScreenPS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529199"></a>

## FDistortionMeshVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 265 · prototype

```
FDistortionMeshVS::DECLARE_SHADER_TYPE(FDistortionMeshVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1529200"></a>

## FDistortionMeshVS::FDistortionMeshVS

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 267 · prototype

```
FDistortionMeshVS::FDistortionMeshVS()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1529201"></a>

## FDistortionMeshVS::FDistortionMeshVS

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 269 · function

```
FDistortionMeshVS::FDistortionMeshVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 269–272

```
270 Инициализирует — : FMeshMaterialShader(Initializer)
271 Пустое тело функции.
```

<a id="sym-1529202"></a>

## FDistortionMeshVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 274 · function

```
bool FDistortionMeshVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 274–277

```
276 Возвращает IsTranslucentBlendMode(Parameters.MaterialParameters) && Parameters.MaterialParameters.bIsDistorted
```

<a id="sym-1529203"></a>

## FDistortionMeshPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 283 · prototype

```
FDistortionMeshPS::DECLARE_SHADER_TYPE(FDistortionMeshPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1529204"></a>

## FDistortionMeshPS::FDistortionMeshPS

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 285 · prototype

```
FDistortionMeshPS::FDistortionMeshPS()
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1529205"></a>

## FDistortionMeshPS::FDistortionMeshPS

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 287 · function

```
FDistortionMeshPS::FDistortionMeshPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 287–290

```
288 Инициализирует — : FMeshMaterialShader(Initializer)
289 Пустое тело функции.
```

<a id="sym-1529206"></a>

## FDistortionMeshPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 292 · function

```
bool FDistortionMeshPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 292–295

```
294 Возвращает IsTranslucentBlendMode(Parameters.MaterialParameters) && Parameters.MaterialParameters.bIsDistorted
```

<a id="sym-1529207"></a>

## FDistortionMeshPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 297 · function

```
void FDistortionMeshPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 297–304

```
299 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
302 Вызывает OutEnvironment.SetDefine(TEXT("MATERIAL_SHOULD_DISABLE_DEPTH_TEST"), Parameters.MaterialParameters.bShouldDisableDepthTest ? 1 : 0)
303 Вызывает OutEnvironment.SetDefine(TEXT("ADAPTIVE_VOLUMETRIC_SHADOW_MAP"), !IsMobilePlatform(Parameters.Platform) && ShouldCompositeHeterogeneousVolumesWithTranslucency())
```

<a id="sym-1529208"></a>

## FDeferredShadingSceneRenderer::ShouldRenderDistortion

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 310 · function

```
bool FDeferredShadingSceneRenderer::ShouldRenderDistortion() const
```

AST · строки 310–330

```
312 Объявляет — static const auto DisableDistortionCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DisableDistortion"));
313 Объявляет — const bool bAllowDistortion = DisableDistortionCVar->GetValueOnAnyThread() != 1;
315 Если (GetRefractionQuality(ViewFamily) <= 0 || !bAllowDistortion)
317   Возвращает false
320 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
322   Объявляет — const FViewInfo& View = Views[ViewIndex];
324   Если (View.bHasDistortionPrimitives && View.ShouldRenderView() && HasAnyDraw(View.ParallelMeshDrawCommandPasses[EMeshPass::Distortion]))
326     Возвращает true
329 Возвращает false
```

<a id="sym-1529209"></a>

## FCopySceneColorTexturePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 344 · prototype

```
FCopySceneColorTexturePS::DECLARE_GLOBAL_SHADER(FCopySceneColorTexturePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529210"></a>

## FCopySceneColorTexturePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 345 · prototype

```
FCopySceneColorTexturePS::SHADER_USE_PARAMETER_STRUCT(FCopySceneColorTexturePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529211"></a>

## FCopySceneColorTexturePS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 348 · function

```
FParameters, FCopySceneColorTexturePS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 348–360

```
359 Возвращает true
```

<a id="sym-1529212"></a>

## FCopySceneColorTexturePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 361 · function

```
void FCopySceneColorTexturePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 361–365

```
363 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
364 Вызывает OutEnvironment.SetDefine(TEXT("COPYSCENECOLORDEPTHTEXTUREPS"), 1)
```

<a id="sym-1529213"></a>

## AddCopySceneColorDepthPass

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 370 · function

```
void AddCopySceneColorDepthPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureRef SceneColorTexture,FRDGTextureRef SceneDepthTexture,FRDGTextureRef SceneColorCopyTexture,FRDGTextureRef SceneDepthCopyTexture)
```

AST · строки 370–396

```
372 Объявляет — const FScreenPassTextureViewport Viewport(SceneColorCopyTexture, View.ViewRect);
374 Объявляет — TShaderMapRef<FScreenVS> VertexShader(View.ShaderMap);
375 Объявляет — TShaderMapRef<FCopySceneColorTexturePS> PixelShader(View.ShaderMap);
377 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FCopySceneColorTexturePS::FParameters>();
378 Записывает в PassParameters->View значение View.ViewUniformBuffer
379 Записывает в PassParameters->SceneColorTexture значение SceneColorTexture
380 Записывает в PassParameters->SceneDepthTexture значение SceneDepthTexture
381 Записывает в PassParameters->SceneColorSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
382 Записывает в PassParameters->SceneDepthSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
383 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneColorCopyTexture, ERenderTargetLoadAction::ENoAction)
384 Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(SceneDepthCopyTexture, ERenderTargetLoadAction::ENoAction)
385 Записывает в PassParameters->MaxExposedLuminance значение FMath::Max(0.0f, CVarRefractionBlurMaxExposedLuminance.GetValueOnRenderThread())
388 Объявляет — FIntRect ViewRect;
389 Записывает в ViewRect.Min значение FIntPoint(0, 0)
390 Записывает в ViewRect.Max значение FIntPoint(View.ViewRect.Width(), View.ViewRect.Height())
392 Объявляет — const FScreenPassTextureViewport InputViewport(SceneColorTexture, ViewRect);
393 Объявляет — const FScreenPassTextureViewport OutputViewport(SceneColorCopyTexture);
395 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("Distortion::CopySceneColorDepth"), View, InputViewport, OutputViewport, VertexShader, PixelShader, PassParameters)
```

<a id="sym-1529214"></a>

## FDownsampleSceneColorCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 402 · prototype

```
FDownsampleSceneColorCS::DECLARE_GLOBAL_SHADER(FDownsampleSceneColorCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529215"></a>

## FDownsampleSceneColorCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 403 · prototype

```
FDownsampleSceneColorCS::SHADER_USE_PARAMETER_STRUCT(FDownsampleSceneColorCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529216"></a>

## FDownsampleSceneColorCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 418 · function

```
bool FDownsampleSceneColorCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 418–418

```
418 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-1529217"></a>

## FDownsampleSceneColorCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 419 · function

```
void FDownsampleSceneColorCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 419–424

```
421 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
422 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
423 Вызывает OutEnvironment.SetDefine(TEXT("DOWNSAMPLECOLORCS"), 1)
```

<a id="sym-1529218"></a>

## AddDownsampleSceneColorPass

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 428 · function

```
void AddDownsampleSceneColorPass(FRDGBuilder & GraphBuilder,FDownsampleSceneColorCS::FParameters * PassParameters,const FViewInfo & View)
```

AST · строки 428–440

```
430 Объявляет — FIntVector NumGroups = FIntVector::DivideAndRoundUp( FIntVector(PassParameters->DstMipResolution.X, PassParameters->DstMipResolution.Y, 1), FIntVector(FDownsampleSceneColorCS::ThreadGroupSize, FDownsampleSceneColorCS::ThreadGroupSize, 1));
434 Объявляет — FDownsampleSceneColorCS::FPermutationDomain PermutationVector;
435 Объявляет — TShaderMapRef<FDownsampleSceneColorCS> ComputeShader(View.ShaderMap, PermutationVector);
438 Вызывает ClearUnusedGraphResources(ComputeShader, PassParameters)
439 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("DistoMipGen"), ComputeShader, PassParameters, NumGroups)
```

<a id="sym-1529219"></a>

## FGaussianFiltering::NormalDistributionUnscaled

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 448 · function

```
float FGaussianFiltering::NormalDistributionUnscaled(float X,float Sigma)
```

AST · строки 448–455

```
450 Объявляет — const float DX = FMath::Abs(X);
453 Объявляет — const float Gaussian = FMath::Exp(-0.5f * FMath::Square(DX / Sigma));
454 Возвращает Gaussian
```

<a id="sym-1529220"></a>

## FGaussianFiltering::Compute1DGaussianFilterKernel

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 459 · function

```
uint32 FGaussianFiltering::Compute1DGaussianFilterKernel(FVector2D * OutOffsetAndWeight,uint32 SampleCountRadius,uint32 MaxSampleCountRadius,float Sigma)
```

AST · строки 459–493

```
461 Объявляет — const float IntegerSampleCountRadius = FMath::Clamp<float>(SampleCountRadius, 1, MaxSampleCountRadius);
463 Объявляет — uint32 SampleCount = 0;
464 Объявляет — float WeightSum = 0.0f;
466 Цикл — for (int32 SampleIndex = -IntegerSampleCountRadius; SampleIndex <= IntegerSampleCountRadius; SampleIndex += 2)
468   Объявляет — float Weight0 = NormalDistributionUnscaled(SampleIndex, Sigma);
469   Объявляет — float Weight1 = 0.0f;
473   Если (SampleIndex != IntegerSampleCountRadius)
475     Записывает в Weight1 значение NormalDistributionUnscaled(SampleIndex + 1, Sigma)
478   Объявляет — const float TotalWeight = Weight0 + Weight1;
479   Записывает в OutOffsetAndWeight[SampleCount].X значение SampleIndex + (Weight1 / TotalWeight)
480   Записывает в OutOffsetAndWeight[SampleCount].Y значение TotalWeight
481   Обновляет WeightSum операцией += с TotalWeight
482   Операция — SampleCount++
486 Объявляет — const float WeightSumInverse = 1.0f / WeightSum;
487 Цикл — for (uint32 SampleIndex = 0; SampleIndex < SampleCount; ++SampleIndex)
489   Обновляет OutOffsetAndWeight[SampleIndex].Y операцией *= с WeightSumInverse
492 Возвращает SampleCount
```

<a id="sym-1529221"></a>

## FFilterSceneColorCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 502 · prototype

```
FFilterSceneColorCS::DECLARE_GLOBAL_SHADER(FFilterSceneColorCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529222"></a>

## FFilterSceneColorCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 503 · prototype

```
FFilterSceneColorCS::SHADER_USE_PARAMETER_STRUCT(FFilterSceneColorCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529223"></a>

## FFilterSceneColorCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 521 · function

```
bool FFilterSceneColorCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 521–521

```
521 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-1529224"></a>

## FFilterSceneColorCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 522 · function

```
void FFilterSceneColorCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 522–527

```
524 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
525 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
526 Вызывает OutEnvironment.SetDefine(TEXT("FILTERCOLORCS"), 1)
```

<a id="sym-1529225"></a>

## AddFilterSceneColorPass

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 531 · function

```
void AddFilterSceneColorPass(FRDGBuilder & GraphBuilder,FFilterSceneColorCS::FParameters * PassParameters,const FViewInfo & View)
```

AST · строки 531–543

```
533 Объявляет — FIntVector NumGroups = FIntVector::DivideAndRoundUp( FIntVector(PassParameters->DstMipResolution.X, PassParameters->DstMipResolution.Y, 1), FIntVector(FFilterSceneColorCS::ThreadGroupSize, FFilterSceneColorCS::ThreadGroupSize, 1));
537 Объявляет — FFilterSceneColorCS::FPermutationDomain PermutationVector;
538 Объявляет — TShaderMapRef<FFilterSceneColorCS> ComputeShader(View.ShaderMap, PermutationVector);
541 Вызывает ClearUnusedGraphResources(ComputeShader, PassParameters)
542 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("FilterMipGen"), ComputeShader, PassParameters, NumGroups)
```

<a id="sym-1529226"></a>

## FDeferredShadingSceneRenderer::RenderDistortion

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 547 · function

```
void FDeferredShadingSceneRenderer::RenderDistortion(FRDGBuilder & GraphBuilder,FRDGTextureRef SceneColorTexture,FRDGTextureRef SceneDepthTexture,FRDGTextureRef SceneVelocityTexture,FTranslucencyPassResourcesMap & TranslucencyResourceMap)
```

AST · строки 547–1001

```
554 Вызывает check(SceneDepthTexture)
555 Вызывает check(SceneColorTexture)
557 Если (!ShouldRenderDistortion())
559   Завершает вызов без значения
562 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSceneRenderer_RenderDistortion)
563 Вызывает SCOPED_NAMED_EVENT(RenderDistortion, FColor::Emerald)
564 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, Distortion, "Distortion")
566 Объявляет — const FDepthStencilBinding StencilReadBinding(SceneDepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilRead);
567 Объявляет — FDepthStencilBinding StencilWriteBinding(SceneDepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite);
569 Объявляет — FRDGTextureRef DistortionTexture = nullptr;
570 Объявляет — FRDGTextureRef RefractionVarianceCoverage = nullptr;
571 Объявляет — FRDGTextureRef RefractionClosestDepthMeter = nullptr;
572 Объявляет — FRDGTextureRef TempSceneColorMipchainTexture = nullptr;
573 Объявляет — FRDGTextureRef TempSceneDepthMeterMipchainTexture = nullptr;
574 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
576 Объявляет — const float FilterSampleCountRadius = 5.0f;
577 Объявляет — const float FilterSigmaPixel = 2.0f;
581 Объявляет — TArray<FRDGTextureRef> ViewsSceneColorMipchain;
582 Объявляет — TArray<FRDGTextureRef> ViewsSceneDepthMeterMipchain;
583 Вызывает ViewsSceneColorMipchain.SetNum(Views.Num())
584 Вызывает ViewsSceneDepthMeterMipchain.SetNum(Views.Num())
585 Объявляет — const bool bUseRoughRefraction = GetSubstrateEnabledUseRoughRefraction();
586 Если (bUseRoughRefraction)
588   Объявляет — FVector2D OffsetAndWeight[MAX_FILTER_SAMPLE_COUNT];
589   Объявляет — uint32 SampleCount = FGaussianFiltering::Compute1DGaussianFilterKernel(OffsetAndWeight, FilterSampleCountRadius, MAX_FILTER_SAMPLE_COUNT_RADIUS, FilterSigmaPixel);
591   Цикл — for (int32 ViewIndex = 0, Num = Views.Num(); ViewIndex < Num; ++ViewIndex)
593     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "Rough Refraction View%d", ViewIndex)
595     Объявляет — const FViewInfo& View = Views[ViewIndex];
596     Объявляет — const FIntPoint SceneColorMip0Resolution = View.ViewRect.Size();
599     Объявляет — const int32 MipCount = FMath::Max((int32)1, (int32)FMath::CeilLogTwo(FMath::Min(SceneColorMip0Resolution.X, SceneColorMip0Resolution.Y)));
601     Объявляет — FRDGTextureDesc SceneColorMipchainDesc = FRDGTextureDesc::Create2D(SceneColorMip0Resolution, PF_FloatR11G11B10, FClearValueBinding::None, TexCreate_TargetArraySlicesIndependently | TexCreate_ShaderResource | TexCreate_UAV | TexCreate_RenderTargetable, MipCount);
603     Объявляет — FRDGTextureRef SceneColorMipchainTexture = GraphBuilder.CreateTexture(SceneColorMipchainDesc, TEXT("SceneColorMipchain"));
604     Записывает в ViewsSceneColorMipchain[ViewIndex] значение SceneColorMipchainTexture
606     Объявляет — FRDGTextureDesc SceneDepthMeterMipchainDesc = SceneColorMipchainDesc;
607     Записывает в SceneDepthMeterMipchainDesc.Format значение PF_R16F
608     Объявляет — FRDGTextureRef SceneDepthMeterMipchainTexture = GraphBuilder.CreateTexture(SceneDepthMeterMipchainDesc, TEXT("SceneDepthMeterMipchain"));
609     Записывает в ViewsSceneDepthMeterMipchain[ViewIndex] значение SceneDepthMeterMipchainTexture
611     Если (!TempSceneColorMipchainTexture || TempSceneColorMipchainTexture->Desc.Extent != SceneColorMipchainTexture->Desc.Extent)
614       Записывает в TempSceneColorMipchainTexture значение GraphBuilder.CreateTexture(SceneColorMipchainDesc, TEXT("TempSceneColorMipchain"))
615       Записывает в TempSceneDepthMeterMipchainTexture значение GraphBuilder.CreateTexture(SceneDepthMeterMipchainDesc, TEXT("TempSceneDepthMeterMipchain"))
620     Объявляет — FRDGTextureRef TAASceneColorTexture = SceneColorTexture;
621     Если (View.ViewState && CVarRefractionBlurTemporalAA.GetValueOnRenderThread() > 0)
623       Объявляет — FTAAPassParameters TAASettings(View);
624       Записывает в TAASettings.SceneDepthTexture значение SceneDepthTexture
627       Записывает в TAASettings.SceneVelocityTexture значение GetIfProduced(SceneVelocityTexture, GraphBuilder.RegisterExternalTexture(GSystemTextures.BlackDummy))
628       Записывает в TAASettings.Pass значение ETAAPassConfig::Main
629       Записывает в TAASettings.SceneColorInput значение TAASceneColorTexture
630       Записывает в TAASettings.bOutputRenderTargetable значение true
632       Объявляет — FTAAOutputs TAAOutputs = AddTemporalAAPass( GraphBuilder, View, TAASettings, View.PrevViewInfo.RoughRefractionHistory, &View.ViewState->PrevFrameViewInfo.RoughRefractionHistory);
639       Записывает в TAASceneColorTexture значение TAAOutputs.SceneColor
644     Вызывает AddCopySceneColorDepthPass(GraphBuilder, View, TAASceneColorTexture, SceneDepthTexture, SceneColorMipchainTexture, SceneDepthMeterMipchainTexture)
650     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "SceneColorMipChain")
652     Объявляет — FIntPoint SrcMipResolution = SceneColorMip0Resolution;
653     Объявляет — FIntPoint DstMipResolution = SceneColorMip0Resolution / 2;
654     Цикл — for (int32 DstMipIndex = 1; DstMipIndex < MipCount; DstMipIndex++)
656       Объявляет — FDownsampleSceneColorCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FDownsampleSceneColorCS::FParameters>();
657       Записывает в PassParameters->SrcMipResolution значение SrcMipResolution
658       Записывает в PassParameters->DstMipResolution значение DstMipResolution
659       Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
661       Записывает в PassParameters->SourceTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SceneColorMipchainTexture, DstMipIndex - 1))
662       Записывает в PassParameters->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SceneColorMipchainTexture, DstMipIndex))
663       Вызывает AddDownsampleSceneColorPass(GraphBuilder, PassParameters, View)
665       Объявляет — FDownsampleSceneColorCS::FParameters* PassParametersDepth = GraphBuilder.AllocParameters<FDownsampleSceneColorCS::FParameters>();
666       Записывает в *PassParametersDepth значение *PassParameters
667       Записывает в PassParametersDepth->SourceTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SceneDepthMeterMipchainTexture, DstMipIndex - 1))
668       Записывает в PassParametersDepth->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SceneDepthMeterMipchainTexture, DstMipIndex))
669       Вызывает AddDownsampleSceneColorPass(GraphBuilder, PassParametersDepth, View)
671       Записывает в SrcMipResolution значение DstMipResolution
672       Записывает в DstMipResolution значение DstMipResolution / 2
679     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "SceneColorDepthMipHBlur")
681     Объявляет — FIntPoint SrcMipResolution = SceneColorMip0Resolution;
682     Объявляет — FIntPoint DstMipResolution = SceneColorMip0Resolution / 2;
683     Цикл — for (int32 MipIndex = 1; MipIndex < MipCount; MipIndex++)
685       Объявляет — const FVector2D InverseFilterTextureExtent(1.0f / static_cast<float>(DstMipResolution.X), 1.0f / static_cast<float>(DstMipResolution.Y));
687       Объявляет — FFilterSceneColorCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FFilterSceneColorCS::FParameters>();
688       Записывает в PassParameters->SrcMipResolution значение SrcMipResolution
689       Записывает в PassParameters->DstMipResolution значение DstMipResolution
690       Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
691       Записывает в PassParameters->SampleCount значение SampleCount
692       Записывает в PassParameters->BlurDirection значение FVector4f(1.0f, 0.0f, 0.0f, 0.0f)
694       Цикл — for (uint32 i = 0; i < SampleCount; ++i)
696         Записывает в PassParameters->SampleOffsetsWeights[i] значение FVector4f(InverseFilterTextureExtent.X * OffsetAndWeight[i].X, OffsetAndWeight[i].Y)
699       Записывает в PassParameters->SourceTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SceneColorMipchainTexture, MipIndex))
700       Записывает в PassParameters->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(TempSceneColorMipchainTexture, MipIndex))
701       Вызывает AddFilterSceneColorPass(GraphBuilder, PassParameters, View)
703       Объявляет — FFilterSceneColorCS::FParameters* PassParametersDepth = GraphBuilder.AllocParameters<FFilterSceneColorCS::FParameters>();
704       Записывает в *PassParametersDepth значение *PassParameters
705       Записывает в PassParametersDepth->SourceTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SceneDepthMeterMipchainTexture, MipIndex))
706       Записывает в PassParametersDepth->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(TempSceneDepthMeterMipchainTexture, MipIndex))
707       Вызывает AddFilterSceneColorPass(GraphBuilder, PassParametersDepth, View)
709       Записывает в SrcMipResolution значение DstMipResolution
710       Записывает в DstMipResolution значение DstMipResolution / 2
717     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "SceneColorMipVBlur")
719     Объявляет — FIntPoint SrcMipResolution = SceneColorMip0Resolution;
720     Объявляет — FIntPoint DstMipResolution = SceneColorMip0Resolution / 2;
721     Цикл — for (int32 MipIndex = 1; MipIndex < MipCount; MipIndex++)
723       Объявляет — const FVector2D InverseFilterTextureExtent(1.0f / static_cast<float>(DstMipResolution.X), 1.0f / static_cast<float>(DstMipResolution.Y));
725       Объявляет — FFilterSceneColorCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FFilterSceneColorCS::FParameters>();
726       Записывает в PassParameters->SrcMipResolution значение SrcMipResolution
727       Записывает в PassParameters->DstMipResolution значение DstMipResolution
728       Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
729       Записывает в PassParameters->SampleCount значение SampleCount
730       Записывает в PassParameters->BlurDirection значение FVector4f(0.0f, 1.0f, 0.0f, 0.0f)
732       Цикл — for (uint32 i = 0; i < SampleCount; ++i)
734         Записывает в PassParameters->SampleOffsetsWeights[i] значение FVector4f(InverseFilterTextureExtent.Y * OffsetAndWeight[i].X, OffsetAndWeight[i].Y)
737       Записывает в PassParameters->SourceTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(TempSceneColorMipchainTexture, MipIndex))
738       Записывает в PassParameters->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SceneColorMipchainTexture, MipIndex))
739       Вызывает AddFilterSceneColorPass(GraphBuilder, PassParameters, View)
741       Объявляет — FFilterSceneColorCS::FParameters* PassParametersDepth = GraphBuilder.AllocParameters<FFilterSceneColorCS::FParameters>();
742       Записывает в *PassParametersDepth значение *PassParameters
743       Записывает в PassParametersDepth->SourceTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(TempSceneDepthMeterMipchainTexture, MipIndex))
744       Записывает в PassParametersDepth->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SceneDepthMeterMipchainTexture, MipIndex))
745       Вызывает AddFilterSceneColorPass(GraphBuilder, PassParametersDepth, View)
747       Записывает в SrcMipResolution значение DstMipResolution
748       Записывает в DstMipResolution значение DstMipResolution / 2
760 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSceneRenderer_RenderDistortion_Accumulate)
768 Записывает в DistortionTexture значение GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( SceneDepthTexture->Desc.Extent, GetRefractionOffsetQuality(ShaderPlatform) > 0 ? PF_FloatRGBA : PF_B8G8R8A8, FClearValueBinding::Transparent, GFastVRamConfig.Distortion | TexCreate_RenderTargetable | TexCreate_ShaderResource, 1, SceneDepthTexture->Desc.NumSamples), TEXT("Distortion"))
778 Если (bUseRoughRefraction)
781   Записывает в RefractionVarianceCoverage значение GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( SceneDepthTexture->Desc.Extent, PF_G16R16F, FClearValueBinding::Black, GFastVRamConfig.Distortion | TexCreate_RenderTargetable | TexCreate_ShaderResource, 1, SceneDepthTexture->Desc.NumSamples), TEXT("RefractionVarianceCoverage"))
790   Записывает в RefractionClosestDepthMeter значение GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( SceneDepthTexture->Desc.Extent, PF_R16F, FClearValueBinding(FLinearColor(65504.0f, 1.0f, 1.0f, 1.0f)), // Max 16bits float depth GFastVRamConfig.Distortion | TexCreate_RenderTargetable | TexCreate_ShaderResource, 1, SceneDepthTexture->Desc.NumSamples), TEXT("RefractionClosestDepthMeter"))
801 Объявляет — ERenderTargetLoadAction LoadAction = ERenderTargetLoadAction::EClear;
803 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
805   Объявляет — FViewInfo& View = Views[ViewIndex];
806   Объявляет — const ETranslucencyView TranslucencyView = GetTranslucencyView(View);
808   Если (!View.ShouldRenderView() && !EnumHasAnyFlags(TranslucencyView, ETranslucencyView::RayTracing))
810     Переходит к следующей итерации — continue;
813   Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::Distortion])
815     Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
816     Вызывает View.BeginRenderView()
818     Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FDistortionPassParameters>();
819     Записывает в PassParameters->View значение View.GetShaderParameters()
820     Записывает в PassParameters->Pass значение CreateDistortionPassUniformBuffer(GraphBuilder, View)
821     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(DistortionTexture, LoadAction)
822     Если (bUseRoughRefraction)
824       Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(RefractionVarianceCoverage, LoadAction)
825       Записывает в PassParameters->RenderTargets[2] значение FRenderTargetBinding(RefractionClosestDepthMeter, LoadAction)
827     Записывает в PassParameters->RenderTargets.DepthStencil значение StencilWriteBinding
829     Вызывает Pass->BuildRenderingCommands(GraphBuilder, Scene->GPUScene, PassParameters->InstanceCullingDrawParams)
831     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("Distortion::Accumulate View%d", ViewIndex), PassParameters, ERDGPassFlags::Raster, [&View, Pass, PassParameters](FRDGAsyncTask, FRHICommandList& RHICmdList) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FSceneRender_RenderDistortion_Accumulate_Meshes); SetStereoViewport(RHICmdList, View); Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams); })
842     Записывает в LoadAction значение ERenderTargetLoadAction::ELoad
846 Если (LoadAction == ERenderTargetLoadAction::EClear)
848   Вызывает AddClearRenderTargetPass(GraphBuilder, DistortionTexture)
852 Объявляет — FRDGTextureDesc DistortedSceneColorDesc = SceneColorTexture->Desc;
855 Вызывает EnumAddFlags(DistortedSceneColorDesc.Flags, TexCreate_NoFastClear)
856 Вызывает EnumRemoveFlags(DistortedSceneColorDesc.Flags, TexCreate_FastVRAM)
858 Объявляет — FRDGTextureRef DistortionSceneColorTexture = GraphBuilder.CreateTexture(DistortedSceneColorDesc, TEXT("DistortedSceneColor"));
860 Объявляет — FDistortionScreenPS::FParameters CommonParameters;
861 Записывает в CommonParameters.DistortionMSAATexture значение DistortionTexture
862 Записывает в CommonParameters.DistortionTexture значение DistortionTexture
863 Если (bUseRoughRefraction)
865   Записывает в CommonParameters.RefractionVarianceCoverageMSAATexture значение RefractionVarianceCoverage
866   Записывает в CommonParameters.RefractionVarianceCoverageTexture значение RefractionVarianceCoverage
867   Записывает в CommonParameters.RefractionClosestDepthMeterMSAATexture значение RefractionClosestDepthMeter
868   Записывает в CommonParameters.RefractionClosestDepthMeterTexture значение RefractionClosestDepthMeter
869   Объявляет — FBlueNoise BlueNoise = GetBlueNoiseGlobalParameters();
870   Записывает в CommonParameters.BlueNoise значение CreateUniformBufferImmediate(BlueNoise, EUniformBufferUsage::UniformBuffer_SingleDraw)
872 Записывает в CommonParameters.SceneColorTextureSampler значение bUseRoughRefraction ? TStaticSamplerState<SF_Trilinear>::GetRHI() : TStaticSamplerState<>::GetRHI()
873 Записывает в CommonParameters.SceneDepthMeterTextureSampler значение bUseRoughRefraction ? TStaticSamplerState<SF_Trilinear>::GetRHI() : TStaticSamplerState<>::GetRHI()
874 Записывает в CommonParameters.DistortionTextureSampler значение TStaticSamplerState<>::GetRHI()
875 Записывает в CommonParameters.RefractionVarianceCoverageSampler значение TStaticSamplerState<>::GetRHI()
876 Записывает в CommonParameters.RefractionClosestDepthMeterSampler значение TStaticSamplerState<>::GetRHI()
877 Записывает в CommonParameters.StandardTranslucentColorAlphaTextureSampler значение TStaticSamplerState<>::GetRHI()
878 Записывает в CommonParameters.StandardTranslucentTransmittanceTextureSampler значение TStaticSamplerState<>::GetRHI()
879 Записывает в CommonParameters.StandardDevInPixelForMip0 значение FilterSigmaPixel
880 Записывает в CommonParameters.BlurDitheringScaleFactor значение FMath::Clamp(CVarRefractionBlurDitheringScaleFactor.GetValueOnRenderThread(), 0.0f, 1.0f)
882 Объявляет — const bool bAllowStandardTranslucencySeparated = ViewFamily.AllowStandardTranslucencySeparated();
883 Объявляет — FDistortionScreenPS::FPermutationDomain PermutationVector;
884 Вызывает PermutationVector.Set<FDistortionScreenPS::FUseMSAADim>(SceneColorTexture->Desc.NumSamples > 1)
885 Вызывает PermutationVector.Set<FDistortionScreenPS::FUseRoughRefractionDim>(bUseRoughRefraction)
886 Вызывает PermutationVector.Set<FDistortionScreenPS::FCompositedStandardTranslucentDim>(bAllowStandardTranslucencySeparated)
888 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(ShaderMap);
889 Объявляет — TShaderMapRef<FDistortionApplyScreenPS> ApplyPixelShader(ShaderMap, PermutationVector);
890 Объявляет — TShaderMapRef<FDistortionMergeScreenPS> MergePixelShader(ShaderMap, PermutationVector);
892 Объявляет — FScreenPassPipelineState PipelineState(VertexShader, {});
893 Объявляет — FScreenPassTextureViewport Viewport(SceneColorTexture);
895 Объявляет — auto GetViewRefractionMaxMipLevel = [](const FViewInfo& View, float StandardDevInPixelForMip0) { float MaxStandardDeviationInScreenRatio = FMath::Clamp(CVarRefractionBlurMaxStandardDeviationInScreenPercent.GetValueOnRenderThread() / 100.0f, 0.0f, 1.0f); float MaxStandardDevInPixel = MaxStandardDeviationInScreenRatio * View.ViewRect.Width(); float MaxMipLevel = FMath::Loge(MaxStandardDevInPixel / StandardDevInPixelForMip0) / FMath::Loge(2.0f); // This formula is explained in DistortApplyScreenPS.usf. return MaxMipLevel; };
905 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSceneRenderer_RenderDistortion_Apply)
906 Записывает в CommonParameters.SceneColorMSAATexture значение SceneColorTexture
907 Записывает в CommonParameters.SceneColorTexture значение SceneColorTexture
908 Записывает в CommonParameters.RenderTargets.DepthStencil значение StencilReadBinding
909 Записывает в PipelineState.PixelShader значение ApplyPixelShader
912 Записывает в PipelineState.DepthStencilState значение TStaticDepthStencilState< false, CF_Always, true, CF_Equal, SO_Keep, SO_Keep, SO_Keep, false, CF_Always, SO_Keep, SO_Keep, SO_Keep, DISTORTION_STENCIL_MASK_BIT, DISTORTION_STENCIL_MASK_BIT>::GetRHI()
917 Записывает в PipelineState.StencilRef значение DISTORTION_STENCIL_MASK_BIT
919 Объявляет — ERenderTargetLoadAction LoadAction = ERenderTargetLoadAction::ENoAction;
921 Цикл — for (int32 ViewIndex = 0, Num = Views.Num(); ViewIndex < Num; ++ViewIndex)
923   Объявляет — const FViewInfo& View = Views[ViewIndex];
924   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
925   Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
927   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FDistortionScreenPS::FParameters>();
928   Записывает в *PassParameters значение CommonParameters
929   Если (bUseRoughRefraction)
931     Записывает в PassParameters->SceneColorMSAATexture значение ViewsSceneColorMipchain[ViewIndex]
932     Записывает в PassParameters->SceneColorTexture значение ViewsSceneColorMipchain[ViewIndex]
933     Записывает в PassParameters->SceneDepthMeterMSAATexture значение ViewsSceneDepthMeterMipchain[ViewIndex]
934     Записывает в PassParameters->SceneDepthMeterTexture значение ViewsSceneDepthMeterMipchain[ViewIndex]
935     Записывает в PassParameters->RefractionMaxMipLevel значение GetViewRefractionMaxMipLevel(View, PassParameters->StandardDevInPixelForMip0)
937   Записывает в PassParameters->View значение View.GetShaderParameters()
938   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(DistortionSceneColorTexture, LoadAction)
940   Записывает в Viewport.Rect значение View.ViewRect
942   Вызывает ClearUnusedGraphResources(ApplyPixelShader, PassParameters)
943   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("Distortion::Apply View%d", ViewIndex), FScreenPassViewInfo(View, 1), Viewport, Viewport, PipelineState, PassParameters, [ApplyPixelShader, PassParameters](FRHICommandList& RHICmdList) { SetShaderParameters(RHICmdList, ApplyPixelShader, ApplyPixelShader.GetPixelShader(), *PassParameters); })
949   Записывает в LoadAction значение ERenderTargetLoadAction::ELoad
955 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSceneRenderer_RenderDistortion_Merge)
956 Записывает в CommonParameters.SceneColorMSAATexture значение DistortionSceneColorTexture
957 Записывает в CommonParameters.SceneColorTexture значение DistortionSceneColorTexture
958 Записывает в CommonParameters.RenderTargets.DepthStencil значение StencilWriteBinding
959 Записывает в PipelineState.PixelShader значение MergePixelShader
962 Записывает в PipelineState.DepthStencilState значение TStaticDepthStencilState< false, CF_Always, true, CF_Equal, SO_Keep, SO_Keep, SO_Zero, false, CF_Always, SO_Keep, SO_Keep, SO_Keep, DISTORTION_STENCIL_MASK_BIT, DISTORTION_STENCIL_MASK_BIT>::GetRHI()
967 Записывает в PipelineState.StencilRef значение DISTORTION_STENCIL_MASK_BIT
970 Если (IsPrimitiveAlphaHoldoutEnabledForAnyView(Views))
972   Записывает в PipelineState.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_Zero, BF_One>::GetRHI()
975 Цикл — for (int32 ViewIndex = 0, Num = Views.Num(); ViewIndex < Num; ++ViewIndex)
977   Объявляет — const FViewInfo& View = Views[ViewIndex];
978   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
980   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FDistortionScreenPS::FParameters>();
981   Записывает в *PassParameters значение CommonParameters
982   Записывает в PassParameters->View значение View.GetShaderParameters()
983   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneColorTexture, ERenderTargetLoadAction::ELoad)
986   Объявляет — FTranslucencyPassResources& TranslucencyPassResources = TranslucencyResourceMap.Get(ViewIndex, ETranslucencyPass::TPT_TranslucencyStandard);
987   Записывает в PassParameters->StandardTranslucentColorAlphaTexture значение TranslucencyPassResources.GetColorForRead(GraphBuilder)
988   Записывает в PassParameters->StandardTranslucentColorAlphaMSAATexture значение TranslucencyPassResources.ColorTexture.Target
989   Записывает в PassParameters->StandardTranslucentTransmittanceTexture значение TranslucencyPassResources.GetColorModulateForRead(GraphBuilder)
990   Записывает в PassParameters->StandardTranslucentTransmittanceMSAATexture значение TranslucencyPassResources.ColorModulateTexture.Target
991   Записывает в Viewport.Rect значение View.ViewRect
993   Вызывает ClearUnusedGraphResources(MergePixelShader, PassParameters)
994   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("Distortion::Merge View%d", ViewIndex), FScreenPassViewInfo(View, 1), Viewport, Viewport, PipelineState, PassParameters, [MergePixelShader, PassParameters](FRHICommandList& RHICmdList) { SetShaderParameters(RHICmdList, MergePixelShader, MergePixelShader.GetPixelShader(), *PassParameters); })
```

<a id="sym-1529227"></a>

## FDeferredShadingSceneRenderer::RenderDistortion::__anona12888e60102

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 836 · function

```
FDeferredShadingSceneRenderer::RenderDistortion::__anona12888e60102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 836–840

```
835 Захват лямбды — [&View, Pass, PassParameters]
837 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSceneRender_RenderDistortion_Accumulate_Meshes)
838 Вызывает SetStereoViewport(RHICmdList, View)
839 Вызывает Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1529228"></a>

## FDeferredShadingSceneRenderer::RenderDistortion::__anona12888e60202

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 896 · function

```
FDeferredShadingSceneRenderer::RenderDistortion::__anona12888e60202(const FViewInfo& View, float StandardDevInPixelForMip0)
```

Лямбда AST · строки 896–901

```
895 Захват лямбды — []
897 Объявляет — float MaxStandardDeviationInScreenRatio = FMath::Clamp(CVarRefractionBlurMaxStandardDeviationInScreenPercent.GetValueOnRenderThread() / 100.0f, 0.0f, 1.0f);
898 Объявляет — float MaxStandardDevInPixel = MaxStandardDeviationInScreenRatio * View.ViewRect.Width();
899 Объявляет — float MaxMipLevel = FMath::Loge(MaxStandardDevInPixel / StandardDevInPixelForMip0) / FMath::Loge(2.0f);
900 Возвращает MaxMipLevel
```

<a id="sym-1529229"></a>

## FDeferredShadingSceneRenderer::RenderDistortion::__anona12888e60302

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 945 · function

```
FDeferredShadingSceneRenderer::RenderDistortion::__anona12888e60302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 945–947

```
944 Захват лямбды — [ApplyPixelShader, PassParameters]
946 Вызывает SetShaderParameters(RHICmdList, ApplyPixelShader, ApplyPixelShader.GetPixelShader(), *PassParameters)
```

<a id="sym-1529230"></a>

## FDeferredShadingSceneRenderer::RenderDistortion::__anona12888e60402

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 996 · function

```
FDeferredShadingSceneRenderer::RenderDistortion::__anona12888e60402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 996–998

```
995 Захват лямбды — [MergePixelShader, PassParameters]
997 Вызывает SetShaderParameters(RHICmdList, MergePixelShader, MergePixelShader.GetPixelShader(), *PassParameters)
```

<a id="sym-1529231"></a>

## GetDistortionPassShaders

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1003 · function

```
bool GetDistortionPassShaders(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,ERHIFeatureLevel::Type FeatureLevel,TShaderRef<FDistortionMeshVS> & VertexShader,TShaderRef<FDistortionMeshPS> & PixelShader)
```

AST · строки 1003–1023

```
1010 Объявляет — FMaterialShaderTypes ShaderTypes;
1011 Вызывает ShaderTypes.AddShaderType<FDistortionMeshVS>()
1012 Вызывает ShaderTypes.AddShaderType<FDistortionMeshPS>()
1014 Объявляет — FMaterialShaders Shaders;
1015 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
1017   Возвращает false
1020 Вызывает Shaders.TryGetVertexShader(VertexShader)
1021 Вызывает Shaders.TryGetPixelShader(PixelShader)
1022 Возвращает true
```

<a id="sym-1529232"></a>

## FDistortionMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1025 · function

```
void FDistortionMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 1025–1044

```
1027 Если (MeshBatch.bUseForMaterial)
1029   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
1030   Цикл с условием — while (MaterialRenderProxy)
1032     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
1033     Если (Material)
1035       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material))
1037         Выходит из ближайшего цикла или switch — break;
1041     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1529233"></a>

## ShouldDraw

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1046 · function

```
bool ShouldDraw(const FMaterial & Material)
```

AST · строки 1046–1052

```
1048 Возвращает (GetGlobalRefractionQuality() > 0 && IsTranslucentBlendMode(Material) && ShouldIncludeDomainInMeshPass(Material.GetMaterialDomain()) && Material.IsDistorted())
```

<a id="sym-1529234"></a>

## FDistortionMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1054 · function

```
void FDistortionMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 1054–1101

```
1056 Если (!ShouldDraw(Material))
1058   Завершает вызов без значения
1061 Объявляет — TMeshProcessorShaders< FDistortionMeshVS, FDistortionMeshPS> DistortionPassShaders;
1064 Если (!GetDistortionPassShaders( Material, VertexFactoryData.VertexFactoryType, FeatureLevel, DistortionPassShaders.VertexShader, DistortionPassShaders.PixelShader))
1071   Завершает вызов без значения
1074 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(PreCacheParams);
1075 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
1076 Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
1078 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
1079 Записывает в RenderTargetsInfo.NumSamples значение 1
1080 Вызывает AddRenderTargetInfo(GetRefractionOffsetQuality(SceneTexturesConfig.ShaderPlatform) > 0 ? PF_FloatRGBA : PF_B8G8R8A8, GFastVRamConfig.Distortion | TexCreate_RenderTargetable | TexCreate_ShaderResource, RenderTargetsInfo)
1081 Если (GetSubstrateEnabledUseRoughRefraction())
1083   Вызывает AddRenderTargetInfo(PF_R16F, GFastVRamConfig.Distortion | TexCreate_RenderTargetable | TexCreate_ShaderResource, RenderTargetsInfo)
1085 Объявляет — ETextureCreateFlags DepthStencilCreateFlags = SceneTexturesConfig.DepthCreateFlags;
1086 Вызывает SetupDepthStencilInfo(PF_DepthStencil, DepthStencilCreateFlags, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite, RenderTargetsInfo)
1089 Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, Material, PassDrawRenderState, RenderTargetsInfo, DistortionPassShaders, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
```

<a id="sym-1529235"></a>

## FDistortionMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1103 · function

```
bool FDistortionMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

AST · строки 1103–1123

```
1111 Объявляет — bool bResult = true;
1112 Если (ShouldDraw(Material) && (!PrimitiveSceneProxy || PrimitiveSceneProxy->ShouldRenderInMainPass()))
1115   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
1116   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
1117   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
1119   Записывает в bResult значение Process(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, MaterialRenderProxy, Material, MeshFillMode, MeshCullMode)
1122 Возвращает bResult
```

<a id="sym-1529236"></a>

## FDistortionMeshProcessor::Process

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1125 · function

```
bool FDistortionMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 1125–1173

```
1135 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
1137 Объявляет — TMeshProcessorShaders< FDistortionMeshVS, FDistortionMeshPS> DistortionPassShaders;
1141 Если (!GetDistortionPassShaders( MaterialResource, VertexFactory->GetType(), FeatureLevel, DistortionPassShaders.VertexShader, DistortionPassShaders.PixelShader))
1148   Возвращает false
1151 Объявляет — FMeshMaterialShaderElementData ShaderElementData;
1152 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
1154 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(DistortionPassShaders.VertexShader, DistortionPassShaders.PixelShader);
1156 Объявляет — const bool bDisableDepthTest = MaterialResource.ShouldDisableDepthTest();
1158 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, bDisableDepthTest ? PassDrawRenderStateNoDepthTest : PassDrawRenderState, DistortionPassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
1172 Возвращает true
```

<a id="sym-1529237"></a>

## FDistortionMeshProcessor::FDistortionMeshProcessor

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1175 · function

```
FDistortionMeshProcessor::FDistortionMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InPassDrawRenderState,const FMeshPassProcessorRenderState & InDistortionPassStateNoDepthTest,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1175–1185

```
1182 Инициализирует — : FMeshPassProcessor(EMeshPass::Distortion, Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext) , PassDrawRenderState(InPassDrawRenderState) , PassDrawRenderStateNoDepthTest(InDistortionPassStateNoDepthTest)
1185 Пустое тело функции.
```

<a id="sym-1529238"></a>

## CreateDistortionPassProcessor

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1187 · function

```
FMeshPassProcessor * CreateDistortionPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1187–1221

```
1189 Объявляет — FMeshPassProcessorRenderState DistortionPassState;
1192 Вызывает DistortionPassState.SetDepthStencilState(TStaticDepthStencilState< false, CF_DepthNearOrEqual, true, CF_Always, SO_Keep, SO_Keep, SO_Replace, false, CF_Always, SO_Keep, SO_Keep, SO_Keep, DISTORTION_STENCIL_MASK_BIT, DISTORTION_STENCIL_MASK_BIT>::GetRHI())
1198 Вызывает DistortionPassState.SetStencilRef(DISTORTION_STENCIL_MASK_BIT)
1200 Если (GetSubstrateEnabledUseRoughRefraction())
1202   Вызывает DistortionPassState.SetBlendState(TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RED, BO_Min, BF_One, BF_One, BO_Min, BF_One, BF_One>::GetRHI())
1206 Иначе
1209   Вызывает DistortionPassState.SetBlendState(TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI())
1212 Объявляет — FMeshPassProcessorRenderState DistortionPassStateNoDepthTest = DistortionPassState;
1213 Вызывает DistortionPassStateNoDepthTest.SetDepthStencilState(TStaticDepthStencilState< false, CF_Always, true, CF_Always, SO_Keep, SO_Keep, SO_Replace, false, CF_Always, SO_Keep, SO_Keep, SO_Keep, DISTORTION_STENCIL_MASK_BIT, DISTORTION_STENCIL_MASK_BIT>::GetRHI())
1218 Вызывает DistortionPassStateNoDepthTest.SetStencilRef(DISTORTION_STENCIL_MASK_BIT)
1220 Возвращает new FDistortionMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, DistortionPassState, DistortionPassStateNoDepthTest, InDrawListContext)
```

<a id="sym-1529239"></a>

## CreateMobileDistortionPassProcessor

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1223 · function

```
FMeshPassProcessor * CreateMobileDistortionPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1223–1248

```
1225 Если (IsMobileDistortionBeforeTranslucency())
1227   Возвращает CreateDistortionPassProcessor(FeatureLevel, Scene, InViewIfDynamicMeshCommand, InDrawListContext)
1229 Иначе
1231   Объявляет — FMeshPassProcessorRenderState DistortionPassState;
1233   Вызывает DistortionPassState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
1235   Если (GetSubstrateEnabledUseRoughRefraction())
1237     Вызывает DistortionPassState.SetBlendState(TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RED, BO_Min, BF_One, BF_One, BO_Min, BF_One, BF_One>::GetRHI())
1241   Иначе
1244     Вызывает DistortionPassState.SetBlendState(TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI())
1246   Возвращает new FDistortionMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, DistortionPassState, DistortionPassState, InDrawListContext)
```

<a id="sym-1529240"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1250 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(DistortionPass,CreateDistortionPassProcessor,EShadingPath::Deferred,EMeshPass::Distortion,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1529241"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/DistortionRendering.cpp, строка 1251 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(MobileDistortionPass,CreateMobileDistortionPassProcessor,EShadingPath::Mobile,EMeshPass::Distortion,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1529242"></a>

## DECLARE_GPU_DRAWCALL_STAT_EXTERN

Source/Runtime/Renderer/Private/DistortionRendering.h, строка 23 · prototype

```
DECLARE_GPU_DRAWCALL_STAT_EXTERN(Distortion)
```

[Одноимённые определения макроса](macros.md#macro-317)

<a id="sym-1529243"></a>

## SetupDistortionParams

Source/Runtime/Renderer/Private/DistortionRendering.h, строка 25 · prototype

```
void SetupDistortionParams(FVector4f & DistortionParams,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529189)

<a id="sym-1529244"></a>

## FDistortionMeshProcessor::FDistortionMeshProcessor

Source/Runtime/Renderer/Private/DistortionRendering.h, строка 31 · prototype

```
FDistortionMeshProcessor::FDistortionMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InPassDrawRenderState,const FMeshPassProcessorRenderState & InDistortionPassStateNoDepthTest,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529237)

<a id="sym-1529245"></a>

## FDistortionMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/DistortionRendering.h, строка 39 · prototype

```
void FDistortionMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529232)

<a id="sym-1529246"></a>

## FDistortionMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/DistortionRendering.h, строка 40 · prototype

```
void FDistortionMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529234)

<a id="sym-1529247"></a>

## FDistortionMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/DistortionRendering.h, строка 46 · prototype

```
bool FDistortionMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529235)

<a id="sym-1529248"></a>

## FDistortionMeshProcessor::Process

Source/Runtime/Renderer/Private/DistortionRendering.h, строка 54 · prototype

```
bool FDistortionMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529236)

<a id="sym-1529249"></a>

## FMortonArray::FMortonArray

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 7 · function

```
FMortonArray::FMortonArray(const TArray<FBounds3f> & InBounds)
```

AST · строки 7–41

```
8 Инициализирует — : Bounds( InBounds )
10 Объявляет — TArray< FSortPair > Unsorted;
11 Вызывает Unsorted.AddUninitialized( Bounds.Num() )
12 Вызывает Sorted.AddUninitialized( Bounds.Num() )
14 Объявляет — FBounds3f TotalBounds;
15 Цикл — for( int i = 0; i < Bounds.Num(); i++ )
17   Обновляет TotalBounds операцией += с Bounds[i].Min + Bounds[i].Max
20 Объявляет — FVector3f Scale = FVector3f( 1.0f ) / ( TotalBounds.Max - TotalBounds.Min );
21 Объявляет — FVector3f Bias = -TotalBounds.Min / ( TotalBounds.Max - TotalBounds.Min );
23 Цикл — for( int i = 0; i < Bounds.Num(); i++ )
25   Объявляет — FVector3f CenterLocal = ( Bounds[i].Min + Bounds[i].Max ) * Scale + Bias;
27   Объявляет — uint32 Morton;
28   Записывает в Morton значение FMath::MortonCode3( CenterLocal.X * 1023 )
29   Обновляет Morton операцией |= с FMath::MortonCode3( CenterLocal.Y * 1023 ) << 1
30   Обновляет Morton операцией |= с FMath::MortonCode3( CenterLocal.Z * 1023 ) << 2
32   Записывает в Unsorted[i].Code значение Morton
33   Записывает в Unsorted[i].Index значение i
36 Вызывает RadixSort32( Sorted.GetData(), Unsorted.GetData(), Unsorted.Num(), [&]( FSortPair Pair ) { return Pair.Code; } )
```

<a id="sym-1529250"></a>

## FMortonArray::FMortonArray::__anonf96f9a9e0102

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 38 · function

```
FMortonArray::FMortonArray::__anonf96f9a9e0102( FSortPair Pair )
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&]
39 Возвращает Pair.Code
```

<a id="sym-1529251"></a>

## FMortonArray::RegenerateCodes

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 43 · function

```
void FMortonArray::RegenerateCodes(const FRange & Range)
```

AST · строки 43–70

```
45 Объявляет — FBounds3f TotalBounds;
46 Цикл — for( int32 i = Range.Begin; i < Range.End; i++ )
48   Объявляет — uint32 Index = Sorted[i].Index;
49   Обновляет TotalBounds операцией += с Bounds[ Index ].Min + Bounds[ Index ].Max
52 Объявляет — FVector3f Scale = FVector3f( 1.0f ) / ( TotalBounds.Max - TotalBounds.Min );
53 Объявляет — FVector3f Bias = -TotalBounds.Min / ( TotalBounds.Max - TotalBounds.Min );
55 Цикл — for( int32 i = Range.Begin; i < Range.End; i++ )
57   Объявляет — uint32 Index = Sorted[i].Index;
59   Объявляет — FVector3f CenterLocal = ( Bounds[ Index ].Min + Bounds[ Index ].Max ) * Scale + Bias;
61   Объявляет — uint32 Morton;
62   Записывает в Morton значение FMath::MortonCode3( CenterLocal.X * 1023 )
63   Обновляет Morton операцией |= с FMath::MortonCode3( CenterLocal.Y * 1023 ) << 1
64   Обновляет Morton операцией |= с FMath::MortonCode3( CenterLocal.Z * 1023 ) << 2
66   Записывает в Sorted[i].Code значение Morton
69 Вызывает Algo::Sort(MakeArrayView(&Sorted[Range.Begin], Range.End - Range.Begin))
```

<a id="sym-1529252"></a>

## RandomVector

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 73 · function

```
FVector3f RandomVector(float Min,float Max)
```

AST · строки 73–80

```
75 Объявляет — FVector3f V;
76 Записывает в V.X значение FMath::RandRange( Min, Max )
77 Записывает в V.Y значение FMath::RandRange( Min, Max )
78 Записывает в V.Z значение FMath::RandRange( Min, Max )
79 Возвращает V
```

<a id="sym-1529253"></a>

## RandomBounds

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 82 · function

```
FBounds3f RandomBounds(float CenterMin,float CenterMax,float ExtentMin,float ExtentMax)
```

AST · строки 82–87

```
84 Объявляет — FVector3f Center = RandomVector( CenterMin, CenterMax );
85 Объявляет — FVector3f Extent = RandomVector( ExtentMin, ExtentMax );
86 Возвращает FBounds3f( { Center - Extent, Center + Extent } )
```

<a id="sym-1529254"></a>

## RandomBVH

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 90 · function

```
void RandomBVH(float CenterMin,float CenterMax,float ExtentMin,float ExtentMax,uint32 Num,FDynamicBVH<MaxChildren> & BVH)
```

AST · строки 90–96

```
92 Цикл — for( uint32 i = 0; i < Num; i++ )
94   Вызывает BVH.Add( RandomBounds( CenterMin, CenterMax, ExtentMin, ExtentMax ), i )
```

<a id="sym-1529255"></a>

## TestBVH_ZeroToZero

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 98 · function

```
void TestBVH_ZeroToZero()
```

AST · строки 98–122

```
100 Вызывает FMath::RandInit( 17 )
102 Объявляет — FDynamicBVH<4> BVH;
104 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
106 Вызывает RandomBVH( -64.0f, 64.0f, 1.0f, 4.0f, 65536, BVH )
108 Объявляет — uint32 Num = BVH.GetNumLeaves();
109 Объявляет — uint32 Time1 = FPlatformTime::Cycles();
111 Объявляет — float Cost = BVH.GetTotalCost();
113 Цикл — for( uint32 i = 0; i < Num; i++ )
115   Вызывает BVH.Remove(i)
118 Объявляет — uint32 Time2 = FPlatformTime::Cycles();
119 Вызывает GLog->Logf( TEXT("TestBVH_ZeroToZero add [%.2fms]"), FPlatformTime::ToMilliseconds( Time1 - Time0 ) )
120 Вызывает GLog->Logf( TEXT("TestBVH_ZeroToZero cost %.2f"), Cost )
121 Вызывает GLog->Logf( TEXT("TestBVH_ZeroToZero remove [%.2fms]"), FPlatformTime::ToMilliseconds( Time2 - Time1 ) )
```

<a id="sym-1529256"></a>

## TestBVH_AddRemove

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 124 · function

```
void TestBVH_AddRemove()
```

AST · строки 124–147

```
126 Вызывает FMath::RandInit( 17 )
128 Объявляет — FDynamicBVH<4> BVH;
129 Вызывает RandomBVH( -64.0f, 64.0f, 1.0f, 4.0f, 8192, BVH )
131 Объявляет — uint32 Num = BVH.GetNumLeaves();
132 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
134 Записывает в BVH.NumTested значение 0
136 Цикл — for( int i = 0; i < 65536; i++ )
138   Вызывает BVH.Add( RandomBounds( -64.0f, 64.0f, 1.0f, 4.0f ), Num )
139   Вызывает BVH.Remove( Num )
142 Объявляет — uint32 Time1 = FPlatformTime::Cycles();
143 Вызывает GLog->Logf( TEXT("TestBVH_AddRemove [%.2fms]"), FPlatformTime::ToMilliseconds( Time1 - Time0 ) )
144 Вызывает GLog->Logf( TEXT("TestBVH_AddRemove tested %.2f"), (float)BVH.NumTested / 65536.0f )
146 Вызывает BVH.Check()
```

<a id="sym-1529257"></a>

## TestBVH_AddRemoveOverlapped

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 149 · function

```
void TestBVH_AddRemoveOverlapped()
```

AST · строки 149–172

```
151 Вызывает FMath::RandInit( 17 )
153 Объявляет — FDynamicBVH<4> BVH;
154 Вызывает RandomBVH( -64.0f, 64.0f, 16.0f, 64.0f, 8192, BVH )
156 Объявляет — uint32 Num = BVH.GetNumLeaves();
157 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
159 Записывает в BVH.NumTested значение 0
161 Цикл — for( int i = 0; i < 65536; i++ )
163   Вызывает BVH.Add( RandomBounds( -64.0f, 64.0f, 16.0f, 64.0f ), Num )
164   Вызывает BVH.Remove( Num )
167 Объявляет — uint32 Time1 = FPlatformTime::Cycles();
168 Вызывает GLog->Logf( TEXT("TestBVH_AddRemoveOverlapped [%.2fms]"), FPlatformTime::ToMilliseconds( Time1 - Time0 ) )
169 Вызывает GLog->Logf( TEXT("TestBVH_AddRemoveOverlapped tested %.2f"), (float)BVH.NumTested / 65536.0f )
171 Вызывает BVH.Check()
```

<a id="sym-1529258"></a>

## TestBVH_BatchAddRemove

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 174 · function

```
void TestBVH_BatchAddRemove()
```

AST · строки 174–197

```
176 Вызывает FMath::RandInit( 17 )
178 Объявляет — FDynamicBVH<4> BVH;
179 Вызывает RandomBVH( -64.0f, 64.0f, 1.0f, 4.0f, 8192, BVH )
181 Объявляет — uint32 Num = BVH.GetNumLeaves();
182 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
184 Цикл — for( int i = 0; i < 256; i++ )
186   Цикл — for( int j = 0; j < 256; j++ )
187     Вызывает BVH.Add( RandomBounds( -64.0f, 64.0f, 1.0f, 4.0f ), Num + j )
189   Цикл — for( int j = 0; j < 256; j++ )
190     Вызывает BVH.Remove( Num + j )
193 Объявляет — uint32 Time1 = FPlatformTime::Cycles();
194 Вызывает GLog->Logf( TEXT("TestBVH_BatchAddRemove [%.2fms]"), FPlatformTime::ToMilliseconds( Time1 - Time0 ) )
196 Вызывает BVH.Check()
```

<a id="sym-1529259"></a>

## TestBVH_UpdateTeleport

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 199 · function

```
void TestBVH_UpdateTeleport()
```

AST · строки 199–219

```
201 Вызывает FMath::RandInit( 17 )
203 Объявляет — FDynamicBVH<4> BVH;
204 Вызывает RandomBVH( -64.0f, 64.0f, 1.0f, 4.0f, 8192, BVH )
206 Объявляет — uint32 Num = BVH.GetNumLeaves();
207 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
209 Цикл — for( int i = 0; i < 65536; i++ )
211   Объявляет — uint32 Index = FMath::Rand() % Num;
212   Вызывает BVH.Update( RandomBounds( -64.0f, 64.0f, 1.0f, 4.0f ), Index )
215 Объявляет — uint32 Time1 = FPlatformTime::Cycles();
216 Вызывает GLog->Logf( TEXT("TestBVH_UpdateTeleport [%.2fms]"), FPlatformTime::ToMilliseconds( Time1 - Time0 ) )
218 Вызывает BVH.Check()
```

<a id="sym-1529260"></a>

## TestBVH_UpdateJitter

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 221 · function

```
void TestBVH_UpdateJitter()
```

AST · строки 221–247

```
223 Вызывает FMath::RandInit( 17 )
225 Объявляет — FDynamicBVH<4> BVH;
226 Вызывает RandomBVH( -64.0f, 64.0f, 1.0f, 4.0f, 8192, BVH )
228 Объявляет — uint32 Num = BVH.GetNumLeaves();
229 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
231 Цикл — for( int i = 0; i < 65536; i++ )
233   Объявляет — uint32 Index = FMath::Rand() % Num;
235   Объявляет — FBounds3f Bounds = BVH.GetBounds( Index );
236   Объявляет — FVector3f Jitter = RandomVector( -0.01f, 0.01f );
237   Обновляет Bounds.Min операцией += с Jitter
238   Обновляет Bounds.Max операцией += с Jitter
240   Вызывает BVH.Update( Bounds, Index )
243 Объявляет — uint32 Time1 = FPlatformTime::Cycles();
244 Вызывает GLog->Logf( TEXT("TestBVH_UpdateJitter [%.2fms]"), FPlatformTime::ToMilliseconds( Time1 - Time0 ) )
246 Вызывает BVH.Check()
```

<a id="sym-1529261"></a>

## TestBVH_Ordered

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 249 · function

```
void TestBVH_Ordered()
```

AST · строки 249–288

```
251 Объявляет — FBounds3f UnitBounds;
252 Записывает в UnitBounds.Min значение FVector3f::ZeroVector
253 Записывает в UnitBounds.Max значение FVector3f::OneVector
255 Объявляет — FDynamicBVH<4> BVH;
257 Цикл — for( uint32 i = 0; i < 8192; i++ )
259   Объявляет — FBounds3f Bounds = UnitBounds;
260   Обновляет Bounds.Min.X операцией += с (float)i
261   Обновляет Bounds.Max.X операцией += с (float)i
262   Вызывает BVH.Add( Bounds, i )
265 Вызывает GLog->Logf( TEXT("TestBVH_Ordered cost %.2f"), BVH.GetTotalCost() )
267 Объявляет — uint32 Num = BVH.GetNumLeaves();
269 Цикл — for( int i = 0; i < 1024; i++ )
271   Объявляет — uint32 Index = FMath::Rand() % Num;
272   Объявляет — FBounds3f Bounds = BVH.GetBounds( Index );
273   Вызывает BVH.Update( Bounds, Index )
277 Вызывает GLog->Logf( TEXT("TestBVH_Ordered cost after %.2f"), BVH.GetTotalCost() )
279 Цикл — for( int i = 0; i < 65536; i++ )
281   Объявляет — uint32 Index = FMath::Rand() % Num;
282   Объявляет — FBounds3f Bounds = BVH.GetBounds( Index );
283   Вызывает BVH.Update( Bounds, Index )
287 Вызывает GLog->Logf( TEXT("TestBVH_Ordered cost after %.2f"), BVH.GetTotalCost() )
```

<a id="sym-1529262"></a>

## TestBVH_Optimize

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 290 · function

```
void TestBVH_Optimize()
```

AST · строки 290–320

```
292 Вызывает FMath::RandInit( 17 )
294 Объявляет — FDynamicBVH<4> BVH;
295 Вызывает RandomBVH( -64.0f, 64.0f, 1.0f, 4.0f, 8192, BVH )
297 Вызывает GLog->Logf( TEXT("TestBVH_Optimize cost before %.2f"), BVH.GetTotalCost() )
299 Объявляет — uint32 Num = BVH.GetNumLeaves();
301 Цикл — for( int i = 0; i < 1024; i++ )
303   Объявляет — uint32 Index = FMath::Rand() % Num;
304   Объявляет — FBounds3f Bounds = BVH.GetBounds( Index );
305   Вызывает BVH.Update( Bounds, Index )
309 Вызывает GLog->Logf( TEXT("TestBVH_Optimize cost after %.2f"), BVH.GetTotalCost() )
311 Цикл — for( int i = 0; i < 65536; i++ )
313   Объявляет — uint32 Index = FMath::Rand() % Num;
314   Объявляет — FBounds3f Bounds = BVH.GetBounds( Index );
315   Вызывает BVH.Update( Bounds, Index )
319 Вызывает GLog->Logf( TEXT("TestBVH_Optimize cost after %.2f"), BVH.GetTotalCost() )
```

<a id="sym-1529263"></a>

## TestBVH_Build

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 322 · function

```
void TestBVH_Build()
```

AST · строки 322–344

```
324 Вызывает FMath::RandInit( 17 )
326 Объявляет — FDynamicBVH<4> BVH;
328 Объявляет — uint32 Num = 65536;
330 Объявляет — TArray< FBounds3f > BoundsArray;
331 Вызывает BoundsArray.AddUninitialized( Num )
333 Цикл — for( uint32 i = 0; i < Num; i++ )
334   Записывает в BoundsArray[i] значение RandomBounds( -64.0f, 64.0f, 1.0f, 4.0f )
336 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
338 Вызывает BVH.Build( BoundsArray, 0 )
340 Объявляет — uint32 Time1 = FPlatformTime::Cycles();
342 Вызывает GLog->Logf( TEXT("TestBVH_Build [%.2fms]"), FPlatformTime::ToMilliseconds( Time1 - Time0 ) )
343 Вызывает GLog->Logf( TEXT("TestBVH_Build cost %.2f"), BVH.GetTotalCost() )
```

<a id="sym-1529264"></a>

## FTestBVH::RunTest

Source/Runtime/Renderer/Private/DynamicBVH.cpp, строка 347 · function

```
bool FTestBVH::RunTest(const FString & Parameters)
```

AST · строки 347–360

```
349 Вызывает TestBVH_ZeroToZero()
350 Вызывает TestBVH_AddRemove()
351 Вызывает TestBVH_AddRemoveOverlapped()
352 Вызывает TestBVH_BatchAddRemove()
353 Вызывает TestBVH_UpdateTeleport()
354 Вызывает TestBVH_UpdateJitter()
355 Вызывает TestBVH_Ordered()
356 Вызывает TestBVH_Optimize()
357 Вызывает TestBVH_Build()
359 Возвращает true
```

<a id="sym-1529265"></a>

## FSurfaceAreaHeuristic::operator ()

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 11 · function

```
float FSurfaceAreaHeuristic::operator ()(const FBounds3f & Bounds) const
```

AST · строки 11–15

```
13 Объявляет — FVector3f Extent = Bounds.Max - Bounds.Min;
14 Возвращает Extent.X * Extent.Y + Extent.X * Extent.Z + Extent.Y * Extent.Z
```

<a id="sym-1529266"></a>

## FIgnoreDirty::Num

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 20 · function

```
int32 FIgnoreDirty::Num() const
```

AST · строки 20–20

```
20 Возвращает 0
```

<a id="sym-1529267"></a>

## FIgnoreDirty::Add

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 21 · function

```
void FIgnoreDirty::Add(uint32 Index)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1529268"></a>

## FIgnoreDirty::Mark

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 22 · function

```
void FIgnoreDirty::Mark(uint32 Index)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1529269"></a>

## FIgnoreDirty::ForAll

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 25 · function

```
void FIgnoreDirty::ForAll(const FFuncType & Func)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1529270"></a>

## FTrackDirty::Num

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 33 · function

```
int32 FTrackDirty::Num() const
```

Возвращает результат DirtyNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает DirtyNodes.Num()
```

<a id="sym-1529271"></a>

## FTrackDirty::Add

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 35 · function

```
void FTrackDirty::Add(uint32 Index)
```

AST · строки 35–39

```
37 Вызывает NodeIsDirty.Add( true )
38 Вызывает DirtyNodes.Add( Index )
```

<a id="sym-1529272"></a>

## FTrackDirty::Mark

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 41 · function

```
void FTrackDirty::Mark(uint32 Index)
```

AST · строки 41–48

```
43 Если ( !NodeIsDirty[ Index ] )
45   Записывает в NodeIsDirty[ Index ] значение true
46   Вызывает DirtyNodes.Add( Index )
```

<a id="sym-1529273"></a>

## FTrackDirty::ForAll

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 51 · function

```
void FTrackDirty::ForAll(const FFuncType & Func)
```

AST · строки 51–59

```
53 Перебор — for( uint32 Index : DirtyNodes )
55   Вызывает Func( Index )
56   Записывает в NodeIsDirty[ Index ] значение false
58 Вызывает DirtyNodes.Reset()
```

<a id="sym-1529274"></a>

## FSingleRoot::FRoot::ToRelative

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 69 · function

```
const FVector3f & FSingleRoot::FRoot::ToRelative(const FVector3f & Position) const
```

Границы Ctags · строки 69–69

```
69 Возвращает Position
```

<a id="sym-1529275"></a>

## FSingleRoot::FRoot::ToRelative

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 70 · function

```
const FBounds3f & FSingleRoot::FRoot::ToRelative(const FBounds3f & Other) const
```

Границы Ctags · строки 70–70

```
70 Возвращает Other
```

<a id="sym-1529276"></a>

## FSingleRoot::FRoot::ToAbsolute

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 71 · function

```
const FBounds3f & FSingleRoot::FRoot::ToAbsolute(const FBounds3f & Other) const
```

Границы Ctags · строки 71–71

```
71 Возвращает Other
```

<a id="sym-1529277"></a>

## FSingleRoot::FindOrAdd

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 75 · function

```
FRoot & FSingleRoot::FindOrAdd(const FBounds3f & Bounds)
```

Границы Ctags · строки 75–75

```
75 Возвращает Root
```

<a id="sym-1529278"></a>

## FSingleRoot::FindChecked

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 76 · function

```
FRoot & FSingleRoot::FindChecked(uint32 RootFirstChild)
```

Границы Ctags · строки 76–76

```
76 Возвращает Root
```

<a id="sym-1529279"></a>

## FSingleRoot::Remove

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 77 · function

```
void FSingleRoot::Remove(uint32 RootFirstChild)
```

AST · строки 77–77

```
77 Записывает в Root.FirstChild значение ~0u
```

<a id="sym-1529280"></a>

## FSingleRoot::ForAll

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 80 · function

```
void FSingleRoot::ForAll(const FFuncType & Func) const
```

Передаёт управление Func с аргументами  Root . Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Func( Root )
```

<a id="sym-1529281"></a>

## FRootForest::FRoot::ToRelative

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 96 · function

```
FVector3f FRootForest::FRoot::ToRelative(const UE::Math::TVector<T> & Position) const
```

Возвращает результат FVector3f с аргументами  Position - Offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FVector3f( Position - Offset )
```

<a id="sym-1529282"></a>

## FRootForest::FRoot::ToRelative

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 102 · function

```
FBounds3f FRootForest::FRoot::ToRelative(const TBounds<T> & Other) const
```

Возвращает результат Other.ToRelative с аргументами  Offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Other.ToRelative( Offset )
```

<a id="sym-1529283"></a>

## FRootForest::FRoot::ToAbsolute

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 107 · function

```
FBounds3d FRootForest::FRoot::ToAbsolute(const FBounds3f & Other) const
```

Возвращает результат Other.ToAbsolute с аргументами  Offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Other.ToAbsolute( Offset )
```

<a id="sym-1529284"></a>

## FRootForest::FindOrAdd

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 115 · function

```
FRoot & FRootForest::FindOrAdd(const TBounds<T> & Bounds)
```

Границы Ctags · строки 115–139

```
117 Объявляет — constexpr double TileSize = 1024.0 * 1024.0;
119 Объявляет — UE::Math::TVector<T> RootOffset = Bounds.GetCenter() / TileSize;
120 Записывает в RootOffset.X значение FMath::RoundToZero( RootOffset.X )
121 Записывает в RootOffset.Y значение FMath::RoundToZero( RootOffset.Y )
122 Записывает в RootOffset.Z значение FMath::RoundToZero( RootOffset.Z )
123 Обновляет RootOffset операцией *= с TileSize
125 Объявляет — FRoot* Root = Roots.FindByPredicate( [ &RootOffset ]( FRoot& Root ) { return Root.Offset == RootOffset; } );
131 Если ( Root == nullptr )
133   Записывает в Root значение &Roots.AddDefaulted_GetRef()
134   Записывает в Root->Offset значение RootOffset
135   Записывает в Root->FirstChild значение ~0u
138 Возвращает *Root
```

<a id="sym-1529285"></a>

## FRootForest::FindOrAdd::__anon03fd84430102

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 127 · function

```
FRootForest::FindOrAdd::__anon03fd84430102( FRoot& Root )
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [ &RootOffset ]
128 Возвращает Root.Offset == RootOffset
```

<a id="sym-1529286"></a>

## FRootForest::FindChecked

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 141 · function

```
FRoot & FRootForest::FindChecked(uint32 RootFirstChild)
```

Границы Ctags · строки 141–150

```
143 Объявляет — FRoot* Root = Roots.FindByPredicate( [ RootFirstChild ]( FRoot& Root ) { return Root.FirstChild == RootFirstChild; } );
148 Вызывает check( Root )
149 Возвращает *Root
```

<a id="sym-1529287"></a>

## FRootForest::FindChecked::__anon03fd84430202

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 145 · function

```
FRootForest::FindChecked::__anon03fd84430202( FRoot& Root )
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [ RootFirstChild ]
146 Возвращает Root.FirstChild == RootFirstChild
```

<a id="sym-1529288"></a>

## FRootForest::Remove

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 152 · function

```
void FRootForest::Remove(uint32 RootFirstChild)
```

AST · строки 152–160

```
154 Вызывает Roots.RemoveAllSwap( [ RootFirstChild ]( FRoot& Root ) { return Root.FirstChild == RootFirstChild; }, EAllowShrinking::No)
```

<a id="sym-1529289"></a>

## FRootForest::Remove::__anon03fd84430302

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 156 · function

```
FRootForest::Remove::__anon03fd84430302( FRoot& Root )
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [ RootFirstChild ]
157 Возвращает Root.FirstChild == RootFirstChild
```

<a id="sym-1529290"></a>

## FRootForest::ForAll

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 163 · function

```
void FRootForest::ForAll(const FFuncType & Func) const
```

AST · строки 163–169

```
165 Перебор — for( const FRoot& Root : Roots )
167   Вызывает Func( Root )
```

<a id="sym-1529291"></a>

## ConstLog2

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 172 · function

```
uint32 ConstLog2(uint32 x)
```

AST · строки 172–175

```
174 Возвращает ( x < 2 ) ? 0 : 1 + ConstLog2( x / 2 )
```

<a id="sym-1529292"></a>

## FLowestCostList::Reset

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 182 · function

```
void FLowestCostList::Reset()
```

AST · строки 182–187

```
184 Записывает в CandidateHead значение 0
185 Вызывает Candidates.Reset()
186 Записывает в NumZeros значение 0
```

<a id="sym-1529293"></a>

## FLowestCostList::Add

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 189 · function

```
void FLowestCostList::Add(float NodeCost,uint32 NodeIndex)
```

AST · строки 189–199

```
191 Если ( NodeCost < UE_KINDA_SMALL_NUMBER && NumZeros < MaxZeros )
193   Записывает в ZeroCostNodes[ NumZeros++ ] значение NodeIndex
195 Иначе
197   Вызывает Candidates.Add( FCandidate( NodeCost, NodeIndex ) )
```

<a id="sym-1529294"></a>

## FLowestCostList::GetNext

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 201 · function

```
bool FLowestCostList::GetNext(float BestCost,float & NodeCost,uint32 & NodeIndex)
```

AST · строки 201–237

```
203 Если ( NumZeros )
205   Записывает в NodeIndex значение ZeroCostNodes[ --NumZeros ]
207 Иначе
210   Объявляет — int32 Num = Candidates.Num();
211   Цикл с условием — while( CandidateHead < Num && Candidates[ CandidateHead ].Key >= BestCost )
212     Операция — CandidateHead++
213   Если ( CandidateHead == Num )
214     Возвращает false
217   Объявляет — float SmallestCost = Candidates[ CandidateHead ].Key;
218   Объявляет — int32 SmallestIndex = CandidateHead;
219   Цикл — for( int32 i = CandidateHead + 1; i < Num; i++ )
221     Объявляет — float Cost = Candidates[i].Key;
222     Если ( Cost < SmallestCost )
224       Записывает в SmallestCost значение Cost
225       Записывает в SmallestIndex значение i
230   Записывает в NodeCost значение SmallestCost
231   Записывает в NodeIndex значение Candidates[ SmallestIndex ].Value
233   Вызывает Candidates.RemoveAtSwap( SmallestIndex, EAllowShrinking::No)
236 Возвращает true
```

<a id="sym-1529295"></a>

## FDynamicBVH::FDynamicBVH

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 264 · prototype

```
FDynamicBVH::FDynamicBVH()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529336)

<a id="sym-1529296"></a>

## FDynamicBVH::GetNumNodes

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 266 · function

```
int32 FDynamicBVH::GetNumNodes() const
```

Возвращает результат Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает Nodes.Num()
```

<a id="sym-1529297"></a>

## FDynamicBVH::GetNumLeaves

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 267 · function

```
int32 FDynamicBVH::GetNumLeaves() const
```

Возвращает результат Leaves.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает Leaves.Num()
```

<a id="sym-1529298"></a>

## FDynamicBVH::GetNumDirty

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 268 · function

```
int32 FDynamicBVH::GetNumDirty() const
```

Возвращает результат DirtyPolicy.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает DirtyPolicy.Num()
```

<a id="sym-1529299"></a>

## FDynamicBVH::Add

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 271 · prototype

```
void FDynamicBVH::Add(const TBounds<T> & Bounds,uint32 Index)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529337)

<a id="sym-1529300"></a>

## FDynamicBVH::Update

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 273 · prototype

```
void FDynamicBVH::Update(const TBounds<T> & Bounds,uint32 Index)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529338)

<a id="sym-1529301"></a>

## FDynamicBVH::Remove

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 274 · prototype

```
void FDynamicBVH::Remove(uint32 Index)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529339)

<a id="sym-1529302"></a>

## FDynamicBVH::IsPresent

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 276 · function

```
bool FDynamicBVH::IsPresent(uint32 Index) const
```

AST · строки 276–276

```
276 Возвращает Index < (uint32)Leaves.Num() && Leaves[ Index ] != ~0u
```

<a id="sym-1529303"></a>

## FDynamicBVH::AddDefaulted

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 277 · function

```
void FDynamicBVH::AddDefaulted()
```

Передаёт управление Leaves.Add с аргументами  ~0u . Сам вызов записан как отдельная инструкция.

AST · строки 277–277

```
277 Вызывает Leaves.Add( ~0u )
```

<a id="sym-1529304"></a>

## FDynamicBVH::SwapIndexes

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 278 · prototype

```
void FDynamicBVH::SwapIndexes(uint32 Index0,uint32 Index1)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529340)

<a id="sym-1529305"></a>

## FDynamicBVH::Build

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 280 · prototype

```
void FDynamicBVH::Build(const TArray<FBounds3f> & BoundsArray,uint32 FirstIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529367)

<a id="sym-1529306"></a>

## FDynamicBVH::ForAll

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 283 · prototype

```
void FDynamicBVH::ForAll(const TBounds<T> & Bounds,const FFuncType & Func) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529352)

<a id="sym-1529307"></a>

## FDynamicBVH::ForAll

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 285 · prototype

```
void FDynamicBVH::ForAll(const FPredicate & Predicate,const FFuncType & Func) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529354)

<a id="sym-1529308"></a>

## FDynamicBVH::ForAllDirty

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 287 · prototype

```
void FDynamicBVH::ForAllDirty(const FFuncType & Func)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529356)

<a id="sym-1529309"></a>

## FDynamicBVH::FindClosest

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 290 · prototype

```
uint32 FDynamicBVH::FindClosest(const UE::Math::TVector<T> & Position,const FFuncType & LeafDistSqr)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529358)

<a id="sym-1529310"></a>

## FDynamicBVH::GetBounds

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 293 · function

```
const FBounds3f & FDynamicBVH::GetBounds(uint32 Index) const
```

Границы Ctags · строки 293–298

```
295 Вызывает check( Leaves[ Index ] != ~0u )
296 Объявляет — uint32 NodeIndex = Leaves[ Index ];
297 Возвращает GetNode( NodeIndex ).GetBounds( NodeIndex )
```

<a id="sym-1529311"></a>

## FDynamicBVH::GetTotalCost

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 300 · function

```
float FDynamicBVH::GetTotalCost() const
```

AST · строки 300–313

```
302 Объявляет — float TotalCost = 0.0f;
303 Перебор — for( auto& Node : Nodes )
305   Цикл — for( uint32 i = 0; i < Node.NumChildren; i++ )
307     Если ( ( Node.ChildIndexes[i] & 1 ) == 0 )
308       Обновляет TotalCost операцией += с CostMetric( Node.ChildBounds[i] )
312 Возвращает TotalCost
```

<a id="sym-1529312"></a>

## FDynamicBVH::Check

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 315 · function

```
bool FDynamicBVH::Check() const
```

AST · строки 315–326

```
317 Цикл — for( int32 i = 0; i < Nodes.Num(); i++ )
319   Цикл — for( uint32 j = 0; j < Nodes[i].NumChildren; j++ )
321     Вызывает CheckNode( (i << IndexShift) | j )
325 Возвращает true
```

<a id="sym-1529313"></a>

## FDynamicBVH::FNode::GetFirstChild

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 343 · function

```
uint32 FDynamicBVH::FNode::GetFirstChild(uint32 NodeIndex) const
```

AST · строки 343–343

```
343 Возвращает ChildIndexes[ NodeIndex & ChildMask ]
```

<a id="sym-1529314"></a>

## FDynamicBVH::FNode::GetBounds

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 344 · function

```
const FBounds3f & FDynamicBVH::FNode::GetBounds(uint32 NodeIndex) const
```

Границы Ctags · строки 344–344

```
344 Возвращает ChildBounds[ NodeIndex & ChildMask ]
```

<a id="sym-1529315"></a>

## FDynamicBVH::FNode::IsRoot

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 346 · function

```
bool FDynamicBVH::FNode::IsRoot() const
```

AST · строки 346–346

```
346 Возвращает ParentIndex == ~0u
```

<a id="sym-1529316"></a>

## FDynamicBVH::FNode::IsLeaf

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 347 · function

```
bool FDynamicBVH::FNode::IsLeaf(uint32 NodeIndex) const
```

AST · строки 347–347

```
347 Возвращает GetFirstChild( NodeIndex ) & 1
```

<a id="sym-1529317"></a>

## FDynamicBVH::FNode::IsFull

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 348 · function

```
bool FDynamicBVH::FNode::IsFull() const
```

Результат определяет оператор == для левого операнда NumChildren и правого операнда MaxChildren.

AST · строки 348–348

```
348 Возвращает NumChildren == MaxChildren
```

<a id="sym-1529318"></a>

## FDynamicBVH::FNode::UnionBounds

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 350 · function

```
FBounds3f FDynamicBVH::FNode::UnionBounds() const
```

AST · строки 350–358

```
352 Объявляет — FBounds3f Bounds;
353 Цикл — for( uint32 i = 0; i < NumChildren; i++ )
355   Обновляет Bounds операцией += с ChildBounds[i]
357 Возвращает Bounds
```

<a id="sym-1529319"></a>

## FDynamicBVH::GetNode

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 368 · function

```
FNode & FDynamicBVH::GetNode(uint32 NodeIndex)
```

Границы Ctags · строки 368–368

```
368 Возвращает Nodes[ NodeIndex >> IndexShift ]
```

<a id="sym-1529320"></a>

## FDynamicBVH::GetNode

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 369 · function

```
const FNode & FDynamicBVH::GetNode(uint32 NodeIndex) const
```

Границы Ctags · строки 369–369

```
369 Возвращает Nodes[ NodeIndex >> IndexShift ]
```

<a id="sym-1529321"></a>

## FDynamicBVH::MarkDirty

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 371 · function

```
void FDynamicBVH::MarkDirty(uint32 NodeIndex)
```

Передаёт управление DirtyPolicy.Mark с аргументами  NodeIndex >> IndexShift . Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает DirtyPolicy.Mark( NodeIndex >> IndexShift )
```

<a id="sym-1529322"></a>

## FDynamicBVH::Set

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 376 · function

```
void FDynamicBVH::Set(uint32 NodeIndex,const FBounds3f & Bounds,uint32 FirstChild)
```

AST · строки 376–380

```
378 Записывает в GetNode( NodeIndex ).ChildBounds[ NodeIndex & ChildMask ] значение Bounds
379 Вызывает SetFirstChild( NodeIndex, FirstChild )
```

<a id="sym-1529323"></a>

## FDynamicBVH::SetBounds

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 382 · function

```
void FDynamicBVH::SetBounds(uint32 NodeIndex,const FBounds3f & Bounds)
```

AST · строки 382–386

```
384 Записывает в GetNode( NodeIndex ).ChildBounds[ NodeIndex & ChildMask ] значение Bounds
385 Вызывает MarkDirty( NodeIndex )
```

<a id="sym-1529324"></a>

## FDynamicBVH::SetFirstChild

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 388 · function

```
void FDynamicBVH::SetFirstChild(uint32 NodeIndex,uint32 FirstChild)
```

AST · строки 388–402

```
390 Записывает в GetNode( NodeIndex ).ChildIndexes[ NodeIndex & ChildMask ] значение FirstChild
391 Вызывает MarkDirty( NodeIndex )
393 Если ( FirstChild & 1 )
395   Записывает в Leaves[ FirstChild >> 1 ] значение NodeIndex
397 Иначе
399   Записывает в GetNode( FirstChild ).ParentIndex значение NodeIndex
400   Вызывает MarkDirty( FirstChild )
```

<a id="sym-1529325"></a>

## FDynamicBVH::FindBestInsertion_BranchAndBound

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 404 · prototype

```
uint32 FDynamicBVH::FindBestInsertion_BranchAndBound(uint32 NodeIndex,const FBounds3f & RESTRICT Bounds)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529341)

<a id="sym-1529326"></a>

## FDynamicBVH::FindBestInsertion_Greedy

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 405 · prototype

```
uint32 FDynamicBVH::FindBestInsertion_Greedy(uint32 NodeIndex,const FBounds3f & RESTRICT Bounds)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529342)

<a id="sym-1529327"></a>

## FDynamicBVH::Insert

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 407 · prototype

```
uint32 FDynamicBVH::Insert(FRoot & RESTRICT Root,const FBounds3f & RESTRICT Bounds,uint32 NodeIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529343)

<a id="sym-1529328"></a>

## FDynamicBVH::Extract

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 408 · prototype

```
void FDynamicBVH::Extract(uint32 NodeIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529344)

<a id="sym-1529329"></a>

## FDynamicBVH::RemoveAndSwap

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 409 · prototype

```
void FDynamicBVH::RemoveAndSwap(uint32 NodeIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529345)

<a id="sym-1529330"></a>

## FDynamicBVH::RecursivePromoteChild

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 410 · prototype

```
bool FDynamicBVH::RecursivePromoteChild(uint32 NodeIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529346)

<a id="sym-1529331"></a>

## FDynamicBVH::PromoteChild

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 411 · prototype

```
uint32 FDynamicBVH::PromoteChild(uint32 NodeIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529347)

<a id="sym-1529332"></a>

## FDynamicBVH::Rotate

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 412 · prototype

```
void FDynamicBVH::Rotate(uint32 NodeIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529348)

<a id="sym-1529333"></a>

## FDynamicBVH::AllocNode

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 414 · prototype

```
uint32 FDynamicBVH::AllocNode()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529349)

<a id="sym-1529334"></a>

## FDynamicBVH::FreeNode

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 415 · prototype

```
void FDynamicBVH::FreeNode(uint32 NodeIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529350)

<a id="sym-1529335"></a>

## FDynamicBVH::CheckNode

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 417 · prototype

```
void FDynamicBVH::CheckNode(uint32 NodeIndex) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529351)

<a id="sym-1529336"></a>

## FDynamicBVH::FDynamicBVH

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 421 · function

```
FDynamicBVH::FDynamicBVH()
```

AST · строки 421–425

```
423 Операция — static_assert( MaxChildren > 1, "Must at least be binary tree." );
424 Операция — static_assert( ( MaxChildren & (MaxChildren - 1) ) == 0, "MaxChildren must be power of 2" );
```

<a id="sym-1529337"></a>

## FDynamicBVH::Add

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 429 · function

```
void FDynamicBVH::Add(const TBounds<T> & Bounds,uint32 Index)
```

AST · строки 429–451

```
431 Если ( Index >= (uint32)Leaves.Num() )
433   Объявляет — int32 Count = Index + 1 - Leaves.Num();
434   Объявляет — int32 First = Leaves.AddUninitialized( Count );
435   Вызывает FMemory::Memset( &Leaves[ First ], 0xff, Count * sizeof( uint32 ) )
438 Объявляет — FRoot& Root = Roots.FindOrAdd( Bounds );
440 Если ( Root.FirstChild == ~0u )
442   Записывает в Root.FirstChild значение AllocNode()
443   Записывает в GetNode( Root.FirstChild ).ParentIndex значение ~0u
444   Записывает в GetNode( Root.FirstChild ).NumChildren значение 0
447 Вызывает check( Leaves[ Index ] == ~0u )
448 Записывает в Leaves[ Index ] значение Insert( Root, Root.ToRelative( Bounds ), ( Index << 1 ) | 1 )
```

<a id="sym-1529338"></a>

## FDynamicBVH::Update

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 455 · function

```
void FDynamicBVH::Update(const TBounds<T> & Bounds,uint32 Index)
```

AST · строки 455–459

```
457 Вызывает Remove( Index )
458 Вызывает Add( Bounds, Index )
```

<a id="sym-1529339"></a>

## FDynamicBVH::Remove

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 462 · function

```
void FDynamicBVH::Remove(uint32 Index)
```

AST · строки 462–469

```
464 Вызывает check( Leaves[ Index ] != ~0u )
465 Вызывает check( GetNode( Leaves[ Index ] ).GetFirstChild( Leaves[ Index ] ) == ( (Index << 1) | 1 ) )
467 Вызывает Extract( Leaves[ Index ] )
468 Записывает в Leaves[ Index ] значение ~0u
```

<a id="sym-1529340"></a>

## FDynamicBVH::SwapIndexes

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 472 · function

```
void FDynamicBVH::SwapIndexes(uint32 Index0,uint32 Index1)
```

AST · строки 472–490

```
474 Вызывает Swap( Leaves[ Index0 ], Leaves[ Index1 ] )
476 Объявляет — uint32 NodeIndex0 = Leaves[ Index0 ];
477 Объявляет — uint32 NodeIndex1 = Leaves[ Index1 ];
479 Если ( NodeIndex0 != ~0u )
481   Записывает в GetNode( NodeIndex0 ).ChildIndexes[ NodeIndex0 & ChildMask ] значение (Index0 << 1) | 1
482   Вызывает MarkDirty( NodeIndex0 )
485 Если ( NodeIndex1 != ~0u )
487   Записывает в GetNode( NodeIndex1 ).ChildIndexes[ NodeIndex1 & ChildMask ] значение (Index1 << 1) | 1
488   Вызывает MarkDirty( NodeIndex1 )
```

<a id="sym-1529341"></a>

## FDynamicBVH::FindBestInsertion_BranchAndBound

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 493 · function

```
uint32 FDynamicBVH::FindBestInsertion_BranchAndBound(uint32 NodeIndex,const FBounds3f & RESTRICT Bounds)
```

AST с фрагментами · строки 493–573

```
499 Объявляет — float MinAddedCost = MaxChildren > 2 ? 0.0f : CostMetric( Bounds );
502 Объявляет — float BestCost = MAX_flt;
503 Объявляет — uint32 BestIndex = 0;
505 Вызывает Candidates.Reset()
507 Объявляет — float InducedCost = 0.0f;
509 Цикл с условием — while( true )
511   Объявляет — const FNode& RESTRICT Node = GetNode( NodeIndex );
512   Операция — NumTested++
514   Если ( Node.IsFull() )
516     Цикл — for( uint32 i = 0; i < Node.NumChildren; i += 4 )
518       Объявляет — FVector4f TotalCost;
519       Объявляет — FVector4f ChildCost;
520       Объявляет — constexpr uint32 Four = MaxChildren < 4 ? MaxChildren : 4;
521       Цикл — for( uint32 j = 0; j < Four; j++ )
523         Объявляет — const FBounds3f& RESTRICT NodeBounds = Node.ChildBounds[ i + j ];
525         Объявляет — float DirectCost = CostMetric( Bounds + NodeBounds );
527         Записывает в TotalCost[j] значение InducedCost + DirectCost
529         Записывает в ChildCost[j] значение TotalCost[j] - CostMetric( NodeBounds )
532       Цикл — for( uint32 j = 0; j < 4 && i + j < Node.NumChildren; j++ )
534         Если ( ChildCost[j] < BestCost )
536           Если ( TotalCost[j] < BestCost )
538             Записывает в BestCost значение TotalCost[j]
539             Записывает в BestIndex значение NodeIndex + i + j
542           Объявляет — uint32 FirstChild = Node.ChildIndexes[ i + j ];
543           Объявляет — bool bIsLeaf = FirstChild & 1;
544           Если ( !bIsLeaf )
546             Вызывает Candidates.Add( ChildCost[j], FirstChild )
552   Иначе
555     Если ( InducedCost < BestCost )
558       Возвращает Node.ParentIndex
562   Если ( !Candidates.GetNext( BestCost, InducedCost, NodeIndex ) )
563     Выходит из ближайшего цикла или switch — break;
565   Если ( InducedCost + MinAddedCost >= BestCost )
568     Выходит из ближайшего цикла или switch — break;
572 Возвращает BestIndex
```

<a id="sym-1529342"></a>

## FDynamicBVH::FindBestInsertion_Greedy

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 576 · function

```
uint32 FDynamicBVH::FindBestInsertion_Greedy(uint32 NodeIndex,const FBounds3f & RESTRICT Bounds)
```

AST с фрагментами · строки 576–661

```
579 Объявляет — float MinAddedCost = MaxChildren > 2 ? 0.0f : CostMetric( Bounds );
582 Объявляет — float BestCost = MAX_flt;
583 Объявляет — uint32 BestIndex = 0;
585 Объявляет — float InducedCost = 0.0f;
587 Тело цикла — do
589   Операция — FNode& RESTRICT Node = GetNode( NodeIndex )
590   Операция — NumTested++
592   Если ( Node.IsFull() )
594     Объявляет — float BestChildDist = MAX_flt;
595     Объявляет — uint32 BestChildIndex = 0;
597     Цикл — for( uint32 i = 0; i < Node.NumChildren; i += 4 )
599       Объявляет — FVector4f Dist;
600       Объявляет — constexpr uint32 Four = MaxChildren < 4 ? MaxChildren : 4;
601       Цикл — for( uint32 j = 0; j < Four; j++ )
603         Объявляет — const FBounds3f& RESTRICT NodeBounds = Node.ChildBounds[ i + j ];
605         Объявляет — FVector3f Delta = ( Bounds.Min - NodeBounds.Min ) + ( Bounds.Max - NodeBounds.Max );
606         Записывает в Delta значение Delta.GetAbs()
607         Записывает в Dist[j] значение Delta.X + Delta.Y + Delta.Z
610       Цикл — for( uint32 j = 0; j < 4 && i + j < Node.NumChildren; j++ )
612         Если ( Dist[j] < BestChildDist )
614           Записывает в BestChildDist значение Dist[j]
615           Записывает в BestChildIndex значение i + j
620     Объявляет — const FBounds3f& RESTRICT ClosestBounds = Node.ChildBounds[ BestChildIndex ];
622     Объявляет — float DirectCost = CostMetric( Bounds + ClosestBounds );
624     Объявляет — float TotalCost = InducedCost + DirectCost;
626     Объявляет — float ChildCost = TotalCost - CostMetric( ClosestBounds );
628     Если ( ChildCost >= BestCost )
629       Выходит из ближайшего цикла или switch — break;
631     Если ( TotalCost < BestCost )
633       Записывает в BestCost значение TotalCost
634       Записывает в BestIndex значение NodeIndex + BestChildIndex
637     Объявляет — uint32 FirstChild = Node.ChildIndexes[ BestChildIndex ];
638     Объявляет — bool bIsLeaf = FirstChild & 1;
639     Если ( bIsLeaf )
640       Выходит из ближайшего цикла или switch — break;
642     Записывает в InducedCost значение ChildCost
643     Записывает в NodeIndex значение FirstChild
645   Иначе
649     Возвращает Node.ParentIndex
652   Если ( InducedCost + MinAddedCost >= BestCost )
655     Выходит из ближайшего цикла или switch — break;
587 Условие продолжения — ( NodeIndex != ~0u )
660 Возвращает BestIndex
```

<a id="sym-1529343"></a>

## FDynamicBVH::Insert

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 664 · function

```
uint32 FDynamicBVH::Insert(FRoot & RESTRICT Root,const FBounds3f & RESTRICT Bounds,uint32 Index)
```

Границы Ctags · строки 664–723

```
666 Объявляет — FNode& RootNode = GetNode( Root.FirstChild );
667 Если ( !RootNode.IsFull() )
669   Объявляет — uint32 NodeIndex = Root.FirstChild + RootNode.NumChildren++;
670   Вызывает Set( NodeIndex, Bounds, Index )
671   Обновляет Root.Bounds операцией += с Bounds
672   Возвращает NodeIndex
676 Объявляет — uint32 BestIndex = FindBestInsertion_Greedy( Root.FirstChild, Bounds );
679 Объявляет — uint32 NodeIndex = GetNode( BestIndex ).GetFirstChild( BestIndex );
680 Объявляет — bool bIsLeaf = NodeIndex & 1;
681 Объявляет — bool bAddLevel = bIsLeaf || GetNode( NodeIndex ).IsFull();
682 Если ( bAddLevel )
685   Объявляет — uint32 NewNodeIndex = AllocNode();
686   Объявляет — FNode& NewNode = GetNode( NewNodeIndex );
688   Записывает в NewNode.NumChildren значение 1
689   Вызывает Set( NewNodeIndex, GetNode( BestIndex ).GetBounds( BestIndex ), GetNode( BestIndex ).GetFirstChild( BestIndex ) )
693   Вызывает SetFirstChild( BestIndex, NewNodeIndex )
695   Вызывает checkSlow( NewNode.ParentIndex == BestIndex )
696   Вызывает checkSlow( NewNode.ChildIndexes[0] == NodeIndex )
698   Записывает в NodeIndex значение NewNodeIndex
701 Объявляет — FNode& Children = GetNode( NodeIndex );
704 Обновляет NodeIndex операцией |= с Children.NumChildren++
705 Вызывает Set( NodeIndex, Bounds, Index )
708 Объявляет — FBounds3f PathBounds = Bounds;
709 Объявляет — uint32 PathIndex = BestIndex;
710 Цикл с условием — while( PathIndex != ~0u )
712   Объявляет — FNode& PathNode = GetNode( PathIndex );
713   Вызывает SetBounds( PathIndex, PathNode.GetBounds( PathIndex ) + PathBounds )
715   Вызывает Rotate( PathIndex )
717   Записывает в PathBounds значение PathNode.GetBounds( PathIndex )
718   Записывает в PathIndex значение PathNode.ParentIndex
720 Обновляет Root.Bounds операцией += с PathBounds
722 Возвращает NodeIndex
```

<a id="sym-1529344"></a>

## FDynamicBVH::Extract

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 726 · function

```
void FDynamicBVH::Extract(uint32 NodeIndex)
```

AST · строки 726–766

```
728 Объявляет — FNode& Node = GetNode( NodeIndex );
729 Вызывает check( Node.IsRoot() || Node.NumChildren > 1 )
731 Вызывает RemoveAndSwap( NodeIndex )
734 Объявляет — FBounds3f PathBounds = Node.UnionBounds();
735 Объявляет — uint32 PathIndex = Node.ParentIndex;
736 Объявляет — uint32 RootIndex = NodeIndex;
737 Цикл с условием — while( PathIndex != ~0u )
739   Записывает в RootIndex значение PathIndex
741   Вызывает SetBounds( PathIndex, PathBounds )
743   Объявляет — FNode& PathNode = GetNode( PathIndex );
744   Записывает в PathBounds значение PathNode.UnionBounds()
745   Записывает в PathIndex значение PathNode.ParentIndex
747 Записывает в Roots.FindChecked( RootIndex & ~ChildMask ).Bounds значение PathBounds
749 Если ( !Node.IsRoot() && Node.NumChildren == 1 )
751   Вызывает Set( Node.ParentIndex, Node.ChildBounds[0], Node.ChildIndexes[0] )
755   Вызывает FreeNode( NodeIndex )
757 Иначе
757   Если ( Node.IsRoot() && Node.NumChildren == 0 )
759     Вызывает Roots.Remove( NodeIndex & ~ChildMask )
760     Вызывает FreeNode( NodeIndex )
762   Иначе
764     Вызывает RecursivePromoteChild( NodeIndex )
```

<a id="sym-1529345"></a>

## FDynamicBVH::RemoveAndSwap

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 769 · function

```
void FDynamicBVH::RemoveAndSwap(uint32 NodeIndex)
```

AST · строки 769–781

```
771 Объявляет — FNode& Node = GetNode( NodeIndex );
773 Объявляет — uint32 LastChild = --Node.NumChildren;
774 Если ( ( NodeIndex & ChildMask ) < LastChild )
777   Вызывает Set( NodeIndex, Node.GetBounds( LastChild ), Node.GetFirstChild( LastChild ) )
```

<a id="sym-1529346"></a>

## FDynamicBVH::RecursivePromoteChild

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 786 · function

```
bool FDynamicBVH::RecursivePromoteChild(uint32 NodeIndex)
```

AST · строки 786–819

```
788 Объявляет — bool bPromoted = false;
790 Тело цикла — do
792   Объявляет — FNode& PathNode = GetNode( NodeIndex );
795   Объявляет — float BestCost = 0.0f;
796   Объявляет — uint32 BestIndex = ~0u;
797   Цикл — for( uint32 i = 0; i < PathNode.NumChildren; i++ )
799     Если ( !PathNode.IsLeaf(i) )
801       Объявляет — float Cost = CostMetric( PathNode.ChildBounds[i] );
802       Если ( Cost > BestCost )
804         Записывает в BestCost значение Cost
805         Записывает в BestIndex значение ( NodeIndex & ~ChildMask ) | i
810   Если ( BestIndex == ~0u )
811     Выходит из ближайшего цикла или switch — break;
813   Записывает в NodeIndex значение PromoteChild( BestIndex )
814   Записывает в bPromoted значение true
790 Условие продолжения — ( NodeIndex != ~0u )
818 Возвращает bPromoted
```

<a id="sym-1529347"></a>

## FDynamicBVH::PromoteChild

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 822 · function

```
uint32 FDynamicBVH::PromoteChild(uint32 NodeIndex)
```

AST · строки 822–896

```
824 Объявляет — FNode& Node = GetNode( NodeIndex );
825 Вызывает check( !Node.IsLeaf( NodeIndex ) )
826 Вызывает check( Node.NumChildren < MaxChildren )
828 Объявляет — uint32 FirstChild = Node.GetFirstChild( NodeIndex );
829 Объявляет — FNode& Children = GetNode( FirstChild );
831 Объявляет — FBounds3f Excluded[ MaxChildren ];
834 Объявляет — FBounds3f Forward;
835 Объявляет — FBounds3f Back;
836 Цикл — for( uint32 i = 0; i < Children.NumChildren; i++ )
838   Объявляет — uint32 j = Children.NumChildren - 1 - i;
840   Обновляет Excluded[i] операцией += с Forward
841   Обновляет Excluded[j] операцией += с Back
843   Обновляет Forward операцией += с Children.ChildBounds[i]
844   Обновляет Back операцией += с Children.ChildBounds[j]
847 Объявляет — float BestCost = MAX_flt;
848 Объявляет — uint32 BestIndex = ~0u;
850 Цикл — for( uint32 i = 0; i < Children.NumChildren; i++ )
852   Объявляет — float Cost = CostMetric( Excluded[i] );
853   Если ( Cost < BestCost )
855     Записывает в BestCost значение Cost
856     Записывает в BestIndex значение FirstChild | i
863 Вызывает CA_SUPPRESS(6385)
864 Вызывает SetBounds( NodeIndex, Excluded[ BestIndex & ChildMask ] )
867 Объявляет — uint32 SiblingIndex = ( NodeIndex & ~ChildMask ) | Node.NumChildren;
868 Вызывает Set( SiblingIndex, Children.GetBounds( BestIndex ), Children.GetFirstChild( BestIndex ) )
871 Операция — Node.NumChildren++
874 Объявляет — uint32 LastChild = --Children.NumChildren;
875 Если ( Children.NumChildren == 1 )
877   Объявляет — uint32 OtherChild = ~BestIndex & 1;
879   Вызывает Set( NodeIndex, Children.ChildBounds[ OtherChild ], Children.ChildIndexes[ OtherChild ] )
884   Вызывает FreeNode( BestIndex )
885   Записывает в BestIndex значение ~0u
887 Иначе
887   Если ( ( BestIndex & ChildMask ) != LastChild )
890     Вызывает Set( BestIndex, Children.GetBounds( LastChild ), Children.GetFirstChild( LastChild ) )
895 Возвращает BestIndex
```

<a id="sym-1529348"></a>

## FDynamicBVH::Rotate

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 899 · function

```
void FDynamicBVH::Rotate(uint32 NodeIndex)
```

AST · строки 899–940

```
901 Объявляет — FNode& Node = GetNode( NodeIndex );
903 Если ( Node.IsRoot() )
904   Завершает вызов без значения
906 Объявляет — FBounds3f ExcludedBounds;
907 Цикл — for( uint32 i = 0; i < Node.NumChildren; i++ )
909   Если ( i != (NodeIndex & ChildMask) )
910     Обновляет ExcludedBounds операцией += с Node.ChildBounds[i]
913 Объявляет — FNode& ParentNode = GetNode( Node.ParentIndex );
915 Объявляет — float BestCost = CostMetric( ParentNode.GetBounds( Node.ParentIndex ) );
916 Объявляет — uint32 BestIndex = ~0u;
917 Цикл — for( uint32 i = 0; i < ParentNode.NumChildren; i++ )
919   Если ( i != (Node.ParentIndex & ChildMask) )
922     Объявляет — float Cost = CostMetric( ExcludedBounds + ParentNode.ChildBounds[i] );
923     Если ( Cost < BestCost )
925       Записывает в BestCost значение Cost
926       Записывает в BestIndex значение ( Node.ParentIndex & ~ChildMask ) | i
931 Если ( BestIndex != ~0u )
934   Объявляет — FBounds3f Bounds = Node.GetBounds( NodeIndex );
935   Объявляет — uint32 FirstChild = Node.GetFirstChild( NodeIndex );
937   Вызывает Set( NodeIndex, ParentNode.GetBounds( BestIndex ), ParentNode.GetFirstChild( BestIndex ) )
938   Вызывает Set( BestIndex, Bounds, FirstChild )
```

<a id="sym-1529349"></a>

## FDynamicBVH::AllocNode

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 943 · function

```
uint32 FDynamicBVH::AllocNode()
```

AST · строки 943–958

```
945 Если ( FreeHead != ~0u )
947   Объявляет — uint32 NodeIndex = FreeHead;
948   Объявляет — uint32& NextIndex = GetNode( NodeIndex ).ParentIndex;
949   Записывает в FreeHead значение NextIndex
950   Записывает в NextIndex значение ~0u
951   Возвращает NodeIndex
953 Иначе
955   Вызывает DirtyPolicy.Add( Nodes.Num() )
956   Возвращает Nodes.AddUninitialized() << IndexShift
```

<a id="sym-1529350"></a>

## FDynamicBVH::FreeNode

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 961 · function

```
void FDynamicBVH::FreeNode(uint32 NodeIndex)
```

AST · строки 961–967

```
964 Записывает в GetNode( NodeIndex ).ParentIndex значение FreeHead
965 Записывает в GetNode( NodeIndex ).NumChildren значение 0
966 Записывает в FreeHead значение NodeIndex & ~ChildMask
```

<a id="sym-1529351"></a>

## FDynamicBVH::CheckNode

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 970 · function

```
void FDynamicBVH::CheckNode(uint32 NodeIndex) const
```

AST · строки 970–997

```
972 Объявляет — const FNode& Node = GetNode( NodeIndex );
974 Вызывает check( ( NodeIndex & ChildMask ) < Node.NumChildren )
976 Если ( !Node.IsRoot() )
978   Вызывает check( Node.NumChildren > 1 )
979   Вызывает check( GetNode( Node.ParentIndex ).GetFirstChild( Node.ParentIndex ) == ( NodeIndex & ~ChildMask ) )
982 Объявляет — uint32 FirstChild = Node.GetFirstChild( NodeIndex );
983 Если ( FirstChild & 1 )
985   Вызывает check( Leaves[ FirstChild >> 1 ] == NodeIndex )
987 Иначе
989   Вызывает check( ( FirstChild & ChildMask ) == 0 )
991   Объявляет — const FNode& Children = GetNode( FirstChild );
992   Цикл — for( uint32 i = 0; i < Children.NumChildren; i++ )
994     Вызывает check( Children.ParentIndex == NodeIndex )
```

<a id="sym-1529352"></a>

## FDynamicBVH::ForAll

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1001 · function

```
void FDynamicBVH::ForAll(const TBounds<T> & Bounds,const FFuncType & Func) const
```

AST с фрагментами · строки 1001–1043

```
1003 Объявляет — TArray< uint32, TInlineAllocator<256> > Stack;
1005 Вызывает Roots.ForAll( [ this, &Stack, &Bounds, &Func ]( const FRoot& Root ) { FBounds3f RelativeBounds = Root.ToRelative( Bounds ); if( !RelativeBounds.Intersect( Root.Bounds ) ) return; uint32 NodeIndex = Root.FirstChild; while( true ) { const FNode& RESTRICT Node = GetNode( NodeIndex ); for( uint32 i = 0; i < Node.NumChildren; i++ ) { // TODO detect fully contained and stop intersection testing. if( RelativeBounds.Intersect( Node.ChildBounds[i] ) ) { uint32 FirstChild = Node.ChildIndexes[i]; if( FirstChild & 1 ) { // Leaf Func( FirstChild >> 1 ); } else { Stack.Push( FirstChild ); } } } if( Stack.Num() == 0 ) break; NodeIndex = Stack.Pop( EAllowShrinking::No ); } } )
```

<a id="sym-1529353"></a>

## FDynamicBVH::ForAll::__anon03fd84430402

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1007 · function

```
FDynamicBVH::ForAll::__anon03fd84430402( const FRoot& Root )
```

Лямбда AST с фрагментами · строки 1007–1042

```
1006 Захват лямбды — [ this, &Stack, &Bounds, &Func ]
1008 Объявляет — FBounds3f RelativeBounds = Root.ToRelative( Bounds );
1010 Если ( !RelativeBounds.Intersect( Root.Bounds ) )
1011   Завершает вызов без значения
1013 Объявляет — uint32 NodeIndex = Root.FirstChild;
1015 Цикл с условием — while( true )
1017   Объявляет — const FNode& RESTRICT Node = GetNode( NodeIndex );
1019   Цикл — for( uint32 i = 0; i < Node.NumChildren; i++ )
1022     Если ( RelativeBounds.Intersect( Node.ChildBounds[i] ) )
1024       Объявляет — uint32 FirstChild = Node.ChildIndexes[i];
1025       Если ( FirstChild & 1 )
1028         Вызывает Func( FirstChild >> 1 )
1030       Иначе
1032         Вызывает Stack.Push( FirstChild )
1037   Если ( Stack.Num() == 0 )
1038     Выходит из ближайшего цикла или switch — break;
1040   Записывает в NodeIndex значение Stack.Pop( EAllowShrinking::No )
```

<a id="sym-1529354"></a>

## FDynamicBVH::ForAll

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1047 · function

```
void FDynamicBVH::ForAll(const FPredicate & Predicate,const FFuncType & Func) const
```

AST с фрагментами · строки 1047–1086

```
1049 Объявляет — TArray< uint32, TInlineAllocator<256> > Stack;
1051 Вызывает Roots.ForAll( [ this, &Stack, &Predicate, &Func ]( const FRoot& Root ) { if( !Predicate( Root.ToAbsolute( Root.Bounds ) ) ) return; uint32 NodeIndex = Root.FirstChild; while( true ) { const FNode& RESTRICT Node = GetNode( NodeIndex ); for( uint32 i = 0; i < Node.NumChildren; i++ ) { if( Predicate( Root.ToAbsolute( Node.ChildBounds[i] ) ) ) { uint32 FirstChild = Node.ChildIndexes[i]; if( FirstChild & 1 ) { // Leaf Func( FirstChild >> 1 ); } else { Stack.Push( FirstChild ); } } } if( Stack.Num() == 0 ) break; NodeIndex = Stack.Pop( EAllowShrinking::No ); } } )
```

<a id="sym-1529355"></a>

## FDynamicBVH::ForAll::__anon03fd84430502

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1053 · function

```
FDynamicBVH::ForAll::__anon03fd84430502( const FRoot& Root )
```

Лямбда AST с фрагментами · строки 1053–1085

```
1052 Захват лямбды — [ this, &Stack, &Predicate, &Func ]
1054 Если ( !Predicate( Root.ToAbsolute( Root.Bounds ) ) )
1055   Завершает вызов без значения
1057 Объявляет — uint32 NodeIndex = Root.FirstChild;
1059 Цикл с условием — while( true )
1061   Объявляет — const FNode& RESTRICT Node = GetNode( NodeIndex );
1063   Цикл — for( uint32 i = 0; i < Node.NumChildren; i++ )
1065     Если ( Predicate( Root.ToAbsolute( Node.ChildBounds[i] ) ) )
1067       Объявляет — uint32 FirstChild = Node.ChildIndexes[i];
1068       Если ( FirstChild & 1 )
1071         Вызывает Func( FirstChild >> 1 )
1073       Иначе
1075         Вызывает Stack.Push( FirstChild )
1080   Если ( Stack.Num() == 0 )
1081     Выходит из ближайшего цикла или switch — break;
1083   Записывает в NodeIndex значение Stack.Pop( EAllowShrinking::No )
```

<a id="sym-1529356"></a>

## FDynamicBVH::ForAllDirty

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1090 · function

```
void FDynamicBVH::ForAllDirty(const FFuncType & Func)
```

AST · строки 1090–1098

```
1092 Вызывает DirtyPolicy.ForAll( [&]( uint32 Index ) { Func( Index, GetNode( Index << IndexShift ) ); } )
```

<a id="sym-1529357"></a>

## FDynamicBVH::ForAllDirty::__anon03fd84430602

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1094 · function

```
FDynamicBVH::ForAllDirty::__anon03fd84430602( uint32 Index )
```

Лямбда AST · строки 1094–1096

```
1093 Захват лямбды — [&]
1095 Вызывает Func( Index, GetNode( Index << IndexShift ) )
```

<a id="sym-1529358"></a>

## FDynamicBVH::FindClosest

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1102 · function

```
uint32 FDynamicBVH::FindClosest(const UE::Math::TVector<T> & Position,const FFuncType & LeafDistSqr)
```

AST с фрагментами · строки 1102–1161

```
1104 Объявляет — float ClosestDistSqr = MAX_flt;
1105 Объявляет — uint32 ClosestIndex = ~0u;
1107 Вызывает Candidates.Reset()
1109 Вызывает Roots.ForAll( [ this, &Position, &LeafDistSqr, &ClosestDistSqr, &ClosestIndex ]( const FRoot& Root ) { FVector3f RelativePosition = Root.ToRelative( Position ); float NodeDistSqr = Root.Bounds.DistSqr( RelativePosition ); uint32 NodeIndex = Root.FirstChild; while( NodeDistSqr < ClosestDistSqr ) { const FNode& RESTRICT Node = GetNode( NodeIndex ); for( uint32 i = 0; i < Node.NumChildren; i += 4 ) { FVector4f ChildDistSqr; constexpr uint32 Four = MaxChildren < 4 ? MaxChildren : 4; for( uint32 j = 0; j < Four; j++ ) { const FBounds3f& RESTRICT NodeBounds = Node.ChildBounds[ i + j ]; ChildDistSqr[j] = NodeBounds.DistSqr( RelativePosition ); } for( uint32 j = 0; j < 4 && i + j < Node.NumChildren; j++ ) { if( ChildDistSqr[j] < ClosestDistSqr ) { uint32 FirstChild = Node.ChildIndexes[ i + j ]; if( FirstChild & 1 ) { uint32 Index = FirstChild >> 1; float DistSqr = LeafDistSqr( Position, Index ); if( DistSqr < ClosestDistSqr ) { ClosestDistSqr = DistSqr; ClosestIndex = Index; } } else { Candidates.Add( ChildDistSqr[j], FirstChild ); } } } } if( !Candidates.GetNext( ClosestDistSqr, NodeDistSqr, NodeIndex ) ) break; } } )
1160 Возвращает ClosestIndex
```

<a id="sym-1529359"></a>

## FDynamicBVH::FindClosest::__anon03fd84430702

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1111 · function

```
FDynamicBVH::FindClosest::__anon03fd84430702( const FRoot& Root )
```

Лямбда AST с фрагментами · строки 1111–1158

```
1110 Захват лямбды — [ this, &Position, &LeafDistSqr, &ClosestDistSqr, &ClosestIndex ]
1112 Объявляет — FVector3f RelativePosition = Root.ToRelative( Position );
1114 Объявляет — float NodeDistSqr = Root.Bounds.DistSqr( RelativePosition );
1115 Объявляет — uint32 NodeIndex = Root.FirstChild;
1117 Цикл с условием — while( NodeDistSqr < ClosestDistSqr )
1119   Объявляет — const FNode& RESTRICT Node = GetNode( NodeIndex );
1121   Цикл — for( uint32 i = 0; i < Node.NumChildren; i += 4 )
1123     Объявляет — FVector4f ChildDistSqr;
1124     Объявляет — constexpr uint32 Four = MaxChildren < 4 ? MaxChildren : 4;
1125     Цикл — for( uint32 j = 0; j < Four; j++ )
1127       Объявляет — const FBounds3f& RESTRICT NodeBounds = Node.ChildBounds[ i + j ];
1129       Записывает в ChildDistSqr[j] значение NodeBounds.DistSqr( RelativePosition )
1132     Цикл — for( uint32 j = 0; j < 4 && i + j < Node.NumChildren; j++ )
1134       Если ( ChildDistSqr[j] < ClosestDistSqr )
1136         Объявляет — uint32 FirstChild = Node.ChildIndexes[ i + j ];
1137         Если ( FirstChild & 1 )
1139           Объявляет — uint32 Index = FirstChild >> 1;
1140           Объявляет — float DistSqr = LeafDistSqr( Position, Index );
1141           Если ( DistSqr < ClosestDistSqr )
1143             Записывает в ClosestDistSqr значение DistSqr
1144             Записывает в ClosestIndex значение Index
1147         Иначе
1149           Вызывает Candidates.Add( ChildDistSqr[j], FirstChild )
1155   Если ( !Candidates.GetNext( ClosestDistSqr, NodeDistSqr, NodeIndex ) )
1156     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1529360"></a>

## FMortonArray::FRange::Num

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1171 · function

```
int32 FMortonArray::FRange::Num() const
```

AST · строки 1171–1171

```
1171 Возвращает End - Begin
```

<a id="sym-1529361"></a>

## FMortonArray::FMortonArray

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1175 · prototype

```
FMortonArray::FMortonArray(const TArray<FBounds3f> & InBounds)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529249)

<a id="sym-1529362"></a>

## FMortonArray::GetIndex

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1177 · function

```
uint32 FMortonArray::GetIndex(int32 i) const
```

AST · строки 1177–1177

```
1177 Возвращает Sorted[i].Index
```

<a id="sym-1529363"></a>

## FMortonArray::Split

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1178 · prototype

```
uint32 FMortonArray::Split(const FRange & Range)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529366)

<a id="sym-1529364"></a>

## FMortonArray::RegenerateCodes

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1181 · prototype

```
void FMortonArray::RegenerateCodes(const FRange & Range)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529251)

<a id="sym-1529365"></a>

## FMortonArray::FSortPair::operator <

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1188 · function

```
bool FMortonArray::FSortPair::operator <(const FSortPair & Other) const
```

Результат определяет оператор < для левого операнда Code и правого операнда Other.Code.

AST · строки 1188–1188

```
1188 Возвращает Code < Other.Code
```

<a id="sym-1529366"></a>

## FMortonArray::Split

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1195 · function

```
uint32 FMortonArray::Split(const FRange & Range)
```

AST · строки 1195–1227

```
1197 Объявляет — uint32 Code0 = Sorted[ Range.Begin ].Code;
1198 Объявляет — uint32 Code1 = Sorted[ Range.End - 1 ].Code;
1199 Объявляет — uint32 Diff = Code0 ^ Code1;
1200 Если ( Diff == 0 )
1202   Вызывает RegenerateCodes( Range )
1204   Записывает в Code0 значение Sorted[ Range.Begin ].Code
1205   Записывает в Code1 значение Sorted[ Range.End - 1 ].Code
1206   Записывает в Diff значение Code0 ^ Code1
1208   Если ( Diff == 0 )
1209     Возвращает ( Range.Begin + Range.End ) >> 1
1212 Объявляет — uint32 HighestBitDiff = FMath::FloorLog2( Diff );
1213 Объявляет — uint32 Mask = 1 << HighestBitDiff;
1215 Объявляет — int32 Min = Range.Begin;
1216 Объявляет — int32 Max = Range.End;
1217 Цикл с условием — while( Min + 1 != Max )
1219   Объявляет — int32 Mid = ( Min + Max ) >> 1;
1220   Если ( Sorted[ Mid ].Code & Mask )
1221     Записывает в Max значение Mid
1222   Иначе
1223     Записывает в Min значение Mid
1226 Возвращает Max
```

<a id="sym-1529367"></a>

## FDynamicBVH::Build

Source/Runtime/Renderer/Private/DynamicBVH.h, строка 1230 · function

```
void FDynamicBVH::Build(const TArray<FBounds3f> & BoundsArray,uint32 FirstIndex)
```

AST · строки 1230–1377

```
1232 Если ( FirstIndex + BoundsArray.Num() > (uint32)Leaves.Num() )
1234   Объявляет — int32 Count = FirstIndex + BoundsArray.Num() - Leaves.Num();
1235   Объявляет — int32 First = Leaves.AddUninitialized( Count );
1236   Вызывает FMemory::Memset( &Leaves[ First ], 0xff, Count * sizeof( uint32 ) )
1239 Объявляет — FMortonArray MortonArray( BoundsArray );
1241 Операция — using FRange = FMortonArray::FRange;
1244 Объявляет — FRoot& Root = Roots.FindOrAdd( FBounds3f( { FVector3f::ZeroVector, FVector3f::ZeroVector } ) );
1245 Записывает в Root.FirstChild значение 0
1247 Операция — struct FCreateNode { uint32 ParentIndex; FRange Range; }
1252 Объявляет — TArray< FCreateNode, TInlineAllocator<32> > Stack;
1254 Объявляет — uint32 ParentIndex = ~0u;
1255 Объявляет — FRange Range = { 0, BoundsArray.Num() };
1257 Цикл с условием — while( true )
1259   Объявляет — uint32 NodeIndex = AllocNode();
1260   Объявляет — FNode& Node = GetNode( NodeIndex );
1262   Записывает в Node.ParentIndex значение ParentIndex
1263   Если ( ParentIndex != ~0u )
1264     Вызывает SetFirstChild( ParentIndex, NodeIndex )
1266   Вызывает check( Range.Begin < Range.End )
1268   Объявляет — int32 NumLeaves = Range.Num();
1269   Если ( NumLeaves <= MaxChildren )
1271     Записывает в Node.NumChildren значение NumLeaves
1272     Цикл — for( int32 i = 0; i < NumLeaves; i++ )
1274       Объявляет — uint32 Index = MortonArray.GetIndex( Range.Begin + i );
1275       Вызывает Set( NodeIndex + i, BoundsArray[ Index ], ( ( FirstIndex + Index ) << 1 ) | 1 )
1279     Объявляет — FBounds3f PathBounds = Node.UnionBounds();
1280     Объявляет — uint32 PathIndex = Node.ParentIndex;
1281     Цикл с условием — while( PathIndex != ~0u )
1283       Вызывает SetBounds( PathIndex, PathBounds )
1286       Если ( PathIndex & ChildMask )
1287         Выходит из ближайшего цикла или switch — break;
1289       Объявляет — FNode& PathNode = GetNode( PathIndex );
1290       Записывает в PathBounds значение PathNode.UnionBounds()
1291       Записывает в PathIndex значение PathNode.ParentIndex
1295     Если ( Stack.Num() == 0 )
1296       Выходит из ближайшего цикла или switch — break;
1298     Записывает в ParentIndex значение Stack.Last().ParentIndex
1299     Записывает в Range значение Stack.Last().Range
1301     Вызывает Stack.Pop( EAllowShrinking::No )
1303   Иначе
1305     Объявляет — FRange Children[ MaxChildren ];
1306     Записывает в Children[0] значение Range
1308     Объявляет — int32 NumChildren = 1;
1309     Объявляет — int32 SplitIndex = 0;
1310     Тело цикла — do
1312       Объявляет — FRange Child = Children[ SplitIndex ];
1314       Объявляет — uint32 Middle = MortonArray.Split( Child );
1315       Вызывает check( Middle != Child.Begin )
1316       Вызывает check( Middle != Child.End )
1318       Записывает в Children[ SplitIndex ].Begin значение Child.Begin
1319       Записывает в Children[ SplitIndex ].End значение Middle
1320       Записывает в Children[ NumChildren ].Begin значение Middle
1321       Записывает в Children[ NumChildren ].End значение Child.End
1322       Операция — NumChildren++
1324       Объявляет — int32 LargestNum = 0;
1325       Объявляет — int32 LargestIndex = -1;
1326       Цикл — for( int32 i = 0; i < NumChildren; i++ )
1328         Объявляет — int32 Num = Children[i].Num();
1329         Если ( Num <= MaxChildren )
1330           Переходит к следующей итерации — continue;
1332         Если ( Num > LargestNum )
1334           Записывает в LargestNum значение Num
1335           Записывает в LargestIndex значение i
1339       Записывает в SplitIndex значение LargestIndex
1310     Условие продолжения — ( NumChildren < MaxChildren && SplitIndex >= 0 )
1343     Записывает в Node.NumChildren значение NumChildren
1346     Цикл — for( int32 Front = 0, Back = NumChildren - 1; Front < Back; )
1348       Если ( Children[ Front ].Num() == 1 )
1349         Вызывает Swap( Children[ Front ], Children[ Back-- ] )
1350       Иначе
1351         Операция — Front++
1354     Записывает в NumLeaves значение 0
1355     Цикл — for( int32 i = NumChildren - 1; i >= 0; i-- )
1357       Объявляет — bool bIsLeaf = Children[i].Num() == 1;
1358       Если ( !bIsLeaf )
1359         Выходит из ближайшего цикла или switch — break;
1360       Операция — NumLeaves++
1362       Объявляет — uint32 Index = MortonArray.GetIndex( Children[i].Begin );
1363       Вызывает Set( NodeIndex + i, BoundsArray[ Index ], ( ( FirstIndex + Index ) << 1 ) | 1 )
1365     Вызывает check( NumLeaves < NumChildren )
1367     Объявляет — int32 Last = NumChildren - NumLeaves - 1;
1368     Цикл — for( int32 i = 0; i < Last; i++ )
1370       Вызывает Stack.Push( { NodeIndex + i, Children[i] } )
1373     Записывает в ParentIndex значение NodeIndex + Last
1374     Записывает в Range значение Children[ Last ]
```

<a id="sym-1529368"></a>

## FViewElementPDI::FViewElementPDI

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 20 · prototype

```
FViewElementPDI::FViewElementPDI(FViewInfo * InViewInfo,FHitProxyConsumer * InHitProxyConsumer,FGPUScenePrimitiveCollector * InDynamicPrimitiveCollector)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529379)

<a id="sym-1529369"></a>

## FViewElementPDI::IsHitTesting

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 23 · prototype

```
bool FViewElementPDI::IsHitTesting()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529380)

Комментарий исходника

```
FPrimitiveDrawInterface interface.
```

<a id="sym-1529370"></a>

## FViewElementPDI::SetHitProxy

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 24 · prototype

```
void FViewElementPDI::SetHitProxy(HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529381)

<a id="sym-1529371"></a>

## FViewElementPDI::RegisterDynamicResource

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 25 · prototype

```
void FViewElementPDI::RegisterDynamicResource(FDynamicPrimitiveResource * DynamicResource)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529382)

<a id="sym-1529372"></a>

## FViewElementPDI::AddReserveLines

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 26 · prototype

```
void FViewElementPDI::AddReserveLines(uint8 DepthPriorityGroup,int32 NumLines,bool bDepthBiased=false,bool bThickLines=false)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529386)

<a id="sym-1529373"></a>

## FViewElementPDI::DrawSprite

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 27 · prototype

```
void FViewElementPDI::DrawSprite(const FVector & Position,float SizeX,float SizeY,const FTexture * Sprite,const FLinearColor & Color,uint8 DepthPriorityGroup,float U,float UL,float V,float VL,uint8 BlendMode=SE_BLEND_Masked,float OpacityMaskRefVal=.5f)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529385)

<a id="sym-1529374"></a>

## FViewElementPDI::DrawLine

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 42 · prototype

```
void FViewElementPDI::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529387)

<a id="sym-1529375"></a>

## FViewElementPDI::DrawTranslucentLine

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 51 · prototype

```
void FViewElementPDI::DrawTranslucentLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529388)

<a id="sym-1529376"></a>

## FViewElementPDI::DrawPoint

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 60 · prototype

```
void FViewElementPDI::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriorityGroup)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529389)

<a id="sym-1529377"></a>

## FViewElementPDI::DrawMesh

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 66 · prototype

```
int32 FViewElementPDI::DrawMesh(const FMeshBatch & Mesh)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529391)

<a id="sym-1529378"></a>

## FViewElementPDI::GetElements

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.h, строка 75 · prototype

```
FBatchedElements & FViewElementPDI::GetElements(uint8 DepthPriorityGroup) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529384)

Комментарий исходника

```
Depending of the DPG we return a different FBatchedElement instance.
```

<a id="sym-1529379"></a>

## FViewElementPDI::FViewElementPDI

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 31 · function

```
FViewElementPDI::FViewElementPDI(FViewInfo * InViewInfo,FHitProxyConsumer * InHitProxyConsumer,FGPUScenePrimitiveCollector * InDynamicPrimitiveCollector)
```

AST · строки 31–36

```
31 Инициализирует — : FPrimitiveDrawInterface(InViewInfo), ViewInfo(InViewInfo), HitProxyConsumer(InHitProxyConsumer), DynamicPrimitiveCollector(InDynamicPrimitiveCollector)
36 Пустое тело функции.
```

<a id="sym-1529380"></a>

## FViewElementPDI::IsHitTesting

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 38 · function

```
bool FViewElementPDI::IsHitTesting()
```

Результат определяет оператор != для левого операнда HitProxyConsumer и правого операнда NULL.

AST · строки 38–41

```
40 Возвращает HitProxyConsumer != NULL
```

<a id="sym-1529381"></a>

## FViewElementPDI::SetHitProxy

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 42 · function

```
void FViewElementPDI::SetHitProxy(HHitProxy * HitProxy)
```

AST · строки 42–52

```
45 Записывает в CurrentHitProxy значение HitProxy
47 Если (HitProxyConsumer && HitProxy)
50   Вызывает HitProxyConsumer->AddHitProxy(HitProxy)
```

<a id="sym-1529382"></a>

## FViewElementPDI::RegisterDynamicResource

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 54 · function

```
void FViewElementPDI::RegisterDynamicResource(FDynamicPrimitiveResource * DynamicResource)
```

AST · строки 54–72

```
56 Если (IsInGameThread())
59   Объявляет — FViewInfo* InViewInfo = ViewInfo;
60   Вызывает ENQUEUE_RENDER_COMMAND(AddViewInfoDynamicResource)( [InViewInfo, DynamicResource](FRHICommandListImmediate& RHICmdList) { InViewInfo->DynamicResources.Add(DynamicResource); DynamicResource->InitPrimitiveResource(RHICmdList); })
67 Иначе
69   Вызывает ViewInfo->DynamicResources.Add(DynamicResource)
70   Вызывает DynamicResource->InitPrimitiveResource(FRHICommandListImmediate::Get())
```

<a id="sym-1529383"></a>

## FViewElementPDI::RegisterDynamicResource::__anon07be36c30102

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 62 · function

```
FViewElementPDI::RegisterDynamicResource::__anon07be36c30102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [InViewInfo, DynamicResource]
63 Вызывает InViewInfo->DynamicResources.Add(DynamicResource)
64 Вызывает DynamicResource->InitPrimitiveResource(RHICmdList)
```

<a id="sym-1529384"></a>

## FViewElementPDI::GetElements

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 74 · function

```
FBatchedElements & FViewElementPDI::GetElements(uint8 DepthPriorityGroup) const
```

Выбирает возвращаемое выражение по условию DepthPriorityGroup. При истинном условии вычисляется ViewInfo->TopBatchedViewElements, при ложном — ViewInfo->BatchedViewElements.

Границы Ctags · строки 74–77

```
76 Возвращает DepthPriorityGroup ? ViewInfo->TopBatchedViewElements : ViewInfo->BatchedViewElements
```

<a id="sym-1529385"></a>

## FViewElementPDI::DrawSprite

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 79 · function

```
void FViewElementPDI::DrawSprite(const FVector & Position,float SizeX,float SizeY,const FTexture * Sprite,const FLinearColor & Color,uint8 DepthPriorityGroup,float U,float UL,float V,float VL,uint8 BlendMode,float OpacityMaskRefVal)
```

AST · строки 79–107

```
94 Объявляет — FBatchedElements &Elements = GetElements(DepthPriorityGroup);
96 Вызывает Elements.AddSprite( Position, SizeX, SizeY, Sprite, Color, CurrentHitProxy ? CurrentHitProxy->Id : FHitProxyId(), U, UL, V, VL, BlendMode, OpacityMaskRefVal )
```

<a id="sym-1529386"></a>

## FViewElementPDI::AddReserveLines

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 109 · function

```
void FViewElementPDI::AddReserveLines(uint8 DepthPriorityGroup,int32 NumLines,bool bDepthBiased,bool bThickLines)
```

AST · строки 109–114

```
111 Объявляет — FBatchedElements& Elements = GetElements(DepthPriorityGroup);
113 Вызывает Elements.AddReserveLines(NumLines, bDepthBiased, bThickLines)
```

<a id="sym-1529387"></a>

## FViewElementPDI::DrawLine

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 116 · function

```
void FViewElementPDI::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 116–137

```
126 Объявляет — FBatchedElements &Elements = GetElements(DepthPriorityGroup);
128 Вызывает Elements.AddLine( Start, End, Color, CurrentHitProxy ? CurrentHitProxy->Id : FHitProxyId(), Thickness, DepthBias, bScreenSpace )
```

<a id="sym-1529388"></a>

## FViewElementPDI::DrawTranslucentLine

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 139 · function

```
void FViewElementPDI::DrawTranslucentLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 139–160

```
149 Объявляет — FBatchedElements& Elements = GetElements(DepthPriorityGroup);
151 Вызывает Elements.AddTranslucentLine( Start, End, Color, CurrentHitProxy ? CurrentHitProxy->Id : FHitProxyId(), Thickness, DepthBias, bScreenSpace )
```

<a id="sym-1529389"></a>

## FViewElementPDI::DrawPoint

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 162 · function

```
void FViewElementPDI::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriorityGroup)
```

AST · строки 162–186

```
169 Объявляет — float ScaledPointSize = PointSize;
171 Объявляет — bool bIsPerspective = (ViewInfo->ViewMatrices.GetViewToClip().M[3][3] < 1.0f) ? true : false;
172 Если ( !bIsPerspective )
174   Объявляет — const float ZoomFactor = FMath::Min<float>(View->ViewMatrices.GetViewToClip().M[0][0], View->ViewMatrices.GetViewToClip().M[1][1]);
175   Записывает в ScaledPointSize значение ScaledPointSize / ZoomFactor
178 Объявляет — FBatchedElements &Elements = GetElements(DepthPriorityGroup);
180 Вызывает Elements.AddPoint( Position, ScaledPointSize, Color, CurrentHitProxy ? CurrentHitProxy->Id : FHitProxyId() )
```

<a id="sym-1529390"></a>

## MeshBatchHasPrimitives

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 188 · function

```
bool MeshBatchHasPrimitives(const FMeshBatch & Mesh)
```

AST · строки 188–198

```
190 Объявляет — bool bHasPrimitives = true;
191 Объявляет — const int32 NumElements = Mesh.Elements.Num();
192 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
194   Объявляет — const FMeshBatchElement& Element = Mesh.Elements[ElementIndex];
195   Записывает в bHasPrimitives значение bHasPrimitives && Element.NumPrimitives > 0 && Element.NumInstances > 0
197 Возвращает bHasPrimitives
```

<a id="sym-1529391"></a>

## FViewElementPDI::DrawMesh

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 200 · function

```
int32 FViewElementPDI::DrawMesh(const FMeshBatch & Mesh)
```

AST · строки 200–272

```
203 Вызывает check(DynamicPrimitiveCollector)
205 Если (ensure(MeshBatchHasPrimitives(Mesh)))
208   Обновляет ViewInfo->bHasTranslucentViewMeshElements операцией |= с true
210   Объявляет — uint8 DPGIndex = Mesh.DepthPriorityGroup;
213   Объявляет — TIndirectArray<FMeshBatch, SceneRenderingAllocator>& ViewMeshElementList = ( ( DPGIndex == SDPG_Foreground ) ? ViewInfo->TopViewMeshElements : ViewInfo->ViewMeshElements );
215   Объявляет — FMeshBatch* NewMesh = new FMeshBatch(Mesh);
216   Вызывает ViewMeshElementList.Add(NewMesh)
217   Если ( CurrentHitProxy != nullptr )
219     Записывает в NewMesh->BatchHitProxyId значение CurrentHitProxy->Id
223   Объявляет — ERHIFeatureLevel::Type FeatureLevel = ViewInfo->GetFeatureLevel();
224   Объявляет — EShaderPlatform ShaderPlatform = ViewInfo->GetShaderPlatform();
225   Вызывает ENQUEUE_RENDER_COMMAND(FCopyDynamicPrimitiveShaderData)( [NewMesh, DynamicPrimitiveCollectorForRT = DynamicPrimitiveCollector, FeatureLevel, ShaderPlatform](FRHICommandListImmediate& RHICmdList) { const bool bPrimitiveShaderDataComesFromSceneBuffer = NewMesh->VertexFactory->GetPrimitiveIdStreamIndex(FeatureLevel, EVertexInputStreamType::Default) >= 0; for (int32 ElementIndex = 0; ElementIndex < NewMesh->Elements.Num(); ElementIndex++) { FMeshBatchElement& MeshElement = NewMesh->Elements[ElementIndex]; if (bPrimitiveShaderDataComesFromSceneBuffer) { checkf(!NewMesh->Elements[ElementIndex].PrimitiveUniformBuffer, TEXT("FMeshBatch was assigned a PrimitiveUniformBuffer even though Vertex Factory %s fetches primitive shader data through a Scene buffer.  The assigned PrimitiveUniformBuffer cannot be respected.  Use PrimitiveUniformBufferResource instead for dynamic primitive data, or leave both null to get FPrimitiveSceneProxy->UniformBuffer."), NewMesh->VertexFactory->GetType()->GetName()); } checkf(bPrimitiveShaderDataComesFromSceneBuffer || NewMesh->Elements[ElementIndex].PrimitiveUniformBufferResource != NULL, TEXT("FMeshBatch was not properly setup.  The primitive uniform buffer must be specified.")); } // If we are maintaining primitive scene data on the GPU, copy the primitive uniform buffer data to a unified array so it can be uploaded later if (UseGPUScene(ShaderPlatform) && bPrimitiveShaderDataComesFromSceneBuffer) { for (int32 Index = 0; Index < NewMesh->Elements.Num(); ++Index) { FMeshBatchElement& Element = NewMesh->Elements[Index]; const TUniformBuffer<FPrimitiveUniformShaderParameters>* PrimitiveUniformBufferResource = Element.PrimitiveUniformBufferResource; if (PrimitiveUniformBufferResource) { Element.PrimitiveIdMode = PrimID_DynamicPrimitiveShaderData; DynamicPrimitiveCollectorForRT->Add( Element.DynamicPrimitiveData, *reinterpret_cast<const FPrimitiveUniformShaderParameters*>(PrimitiveUniformBufferResource->GetContents()), Element.NumInstances, Element.DynamicPrimitiveIndex, Element.DynamicPrimitiveInstanceSceneDataOffset); } } } NewMesh->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(FeatureLevel); })
269   Возвращает 1
271 Возвращает 0
```

<a id="sym-1529392"></a>

## FViewElementPDI::DrawMesh::__anon07be36c30202

Source/Runtime/Renderer/Private/DynamicPrimitiveDrawing.inl, строка 227 · function

```
FViewElementPDI::DrawMesh::__anon07be36c30202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 227–266

```
226 Захват лямбды — [NewMesh, DynamicPrimitiveCollectorForRT = DynamicPrimitiveCollector, FeatureLevel, ShaderPlatform]
228 Объявляет — const bool bPrimitiveShaderDataComesFromSceneBuffer = NewMesh->VertexFactory->GetPrimitiveIdStreamIndex(FeatureLevel, EVertexInputStreamType::Default) >= 0;
230 Цикл — for (int32 ElementIndex = 0; ElementIndex < NewMesh->Elements.Num(); ElementIndex++)
232   Объявляет — FMeshBatchElement& MeshElement = NewMesh->Elements[ElementIndex];
234   Если (bPrimitiveShaderDataComesFromSceneBuffer)
236     Вызывает checkf(!NewMesh->Elements[ElementIndex].PrimitiveUniformBuffer, TEXT("FMeshBatch was assigned a PrimitiveUniformBuffer even though Vertex Factory %s fetches primitive shader data through a Scene buffer.  The assigned PrimitiveUniformBuffer cannot be respected.  Use PrimitiveUniformBufferResource instead for dynamic primitive data, or leave both null to get FPrimitiveSceneProxy->UniformBuffer."), NewMesh->VertexFactory->GetType()->GetName())
240   Вызывает checkf(bPrimitiveShaderDataComesFromSceneBuffer || NewMesh->Elements[ElementIndex].PrimitiveUniformBufferResource != NULL, TEXT("FMeshBatch was not properly setup.  The primitive uniform buffer must be specified."))
245 Если (UseGPUScene(ShaderPlatform) && bPrimitiveShaderDataComesFromSceneBuffer)
247   Цикл — for (int32 Index = 0; Index < NewMesh->Elements.Num(); ++Index)
249     Объявляет — FMeshBatchElement& Element = NewMesh->Elements[Index];
250     Объявляет — const TUniformBuffer<FPrimitiveUniformShaderParameters>* PrimitiveUniformBufferResource = Element.PrimitiveUniformBufferResource;
252     Если (PrimitiveUniformBufferResource)
254       Записывает в Element.PrimitiveIdMode значение PrimID_DynamicPrimitiveShaderData
255       Вызывает DynamicPrimitiveCollectorForRT->Add( Element.DynamicPrimitiveData, *reinterpret_cast<const FPrimitiveUniformShaderParameters*>(PrimitiveUniformBufferResource->GetContents()), Element.NumInstances, Element.DynamicPrimitiveIndex, Element.DynamicPrimitiveInstanceSceneDataOffset)
265 Вызывает NewMesh->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(FeatureLevel)
```

<a id="sym-1529393"></a>

## FDynamicShadowMapChannelBindingHelper::DisableChannel

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.cpp, строка 8 · function

```
void FDynamicShadowMapChannelBindingHelper::DisableChannel(int32 ChannelIndex)
```

AST · строки 8–16

```
10 Если (IsChannelEnabled(ChannelIndex))
12   Записывает в Channels[ChannelIndex].bIsAvailable значение false
13   Вызывает Channels[ChannelIndex].Lights.Empty()
14   Операция — --AvailableChannelCount
```

<a id="sym-1529394"></a>

## FDynamicShadowMapChannelBindingHelper::DisableAllOtherChannels

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.cpp, строка 19 · function

```
void FDynamicShadowMapChannelBindingHelper::DisableAllOtherChannels(int32 EnabledChannelIndex)
```

AST · строки 19–28

```
21 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CHANNEL_COUNT; ++ChannelIndex)
23   Если (ChannelIndex != EnabledChannelIndex)
25     Вызывает DisableChannel(ChannelIndex)
```

<a id="sym-1529395"></a>

## FDynamicShadowMapChannelBindingHelper::UpdateAvailableChannels

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.cpp, строка 31 · function

```
void FDynamicShadowMapChannelBindingHelper::UpdateAvailableChannels(const FSceneLightInfoArray & Lights,FLightSceneInfo * LightInfo)
```

AST · строки 31–71

```
33 Объявляет — const int32 LightPriority = LightInfo ? GetPriority(LightInfo) : INDEX_NONE;
34 Если (LightPriority != INDEX_NONE)
36   Объявляет — const FSphere LightBounds = LightInfo->Proxy->GetBoundingSphere();
37   Перебор — for (const FLightSceneInfoCompact LightSceneInfoCompact : Lights)
39     Объявляет — FLightSceneInfo* OtherLightInfo = LightSceneInfoCompact.LightSceneInfo;
40     Если (OtherLightInfo && (OtherLightInfo->Proxy->CastsDynamicShadow() || OtherLightInfo->Proxy->GetLightFunctionMaterial()) && OtherLightInfo != LightInfo)
42       Объявляет — const int32 OtherLightChannel = OtherLightInfo->GetDynamicShadowMapChannel();
43       Если (OtherLightChannel != INDEX_NONE && IsChannelEnabled(OtherLightChannel))
45         Объявляет — const int32 OtherLightPiority = GetPriority(OtherLightInfo);
47         Если (OtherLightPiority != INDEX_NONE && (LightPriority < STATIC_SHADOWING_PRIORITY || OtherLightPiority < STATIC_SHADOWING_PRIORITY) && OtherLightInfo->Proxy->AffectsBounds(LightBounds))
49           Если (OtherLightPiority < LightPriority)
52             Вызывает AddLight(OtherLightChannel, OtherLightInfo)
54           Иначе
56             Вызывает DisableChannel(OtherLightChannel)
57             Если (!HasAnyChannelEnabled())
59               Выходит из ближайшего цикла или switch — break;
67 Иначе
69   Вызывает DisableAllOtherChannels(INDEX_NONE)
```

<a id="sym-1529396"></a>

## FDynamicShadowMapChannelBindingHelper::GetBestAvailableChannel

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.cpp, строка 73 · function

```
int32 FDynamicShadowMapChannelBindingHelper::GetBestAvailableChannel() const
```

AST · строки 73–96

```
75 Объявляет — int32 BestIndex = INDEX_NONE;
76 Если (HasAnyChannelEnabled())
79   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CHANNEL_COUNT; ++ChannelIndex)
81     Если (Channels[ChannelIndex].bIsAvailable)
83       Если (BestIndex == INDEX_NONE)
85         Записывает в BestIndex значение ChannelIndex
88       Иначе
88         Если (Channels[BestIndex].Lights.Num() > Channels[ChannelIndex].Lights.Num())
90           Записывает в BestIndex значение ChannelIndex
95 Возвращает BestIndex
```

<a id="sym-1529397"></a>

## FDynamicShadowMapChannelBindingHelper::SortLightByPriority

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.cpp, строка 99 · function

```
void FDynamicShadowMapChannelBindingHelper::SortLightByPriority(int32 ChannelIndex)
```

AST · строки 99–107

```
101 Вызывает check(ChannelIndex >= 0 && ChannelIndex < CHANNEL_COUNT)
103 Вызывает Channels[ChannelIndex].Lights.Sort([](const FLightSceneInfo& A, const FLightSceneInfo& B) { return GetPriority(&A) >= GetPriority(&B); })
```

<a id="sym-1529398"></a>

## FDynamicShadowMapChannelBindingHelper::SortLightByPriority::__anon726b71160102

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.cpp, строка 104 · function

```
FDynamicShadowMapChannelBindingHelper::SortLightByPriority::__anon726b71160102(const FLightSceneInfo& A, const FLightSceneInfo& B)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — []
105 Возвращает GetPriority(&A) >= GetPriority(&B)
```

<a id="sym-1529399"></a>

## FDynamicShadowMapChannelBindingHelper::GetPriority

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.cpp, строка 109 · function

```
int32 FDynamicShadowMapChannelBindingHelper::GetPriority(const FLightSceneInfo * Light)
```

AST · строки 109–129

```
111 Вызывает check(Light)
112 Объявляет — const FLightSceneProxy* Proxy = Light->Proxy;
113 Если (Proxy && (Proxy->CastsDynamicShadow() || Proxy->GetLightFunctionMaterial()))
115   Если (Proxy->HasStaticShadowing())
117     Возвращает STATIC_SHADOWING_PRIORITY
119   Иначе
119     Если (Proxy->GetLightType() == LightType_Directional)
121       Возвращает 1
123     Иначе
125       Возвращает 0
128 Возвращает INDEX_NONE
```

<a id="sym-1529400"></a>

## FDynamicShadowMapChannelBindingHelper::FDynamicShadowMapChannelBindingHelper

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 25 · function

```
FDynamicShadowMapChannelBindingHelper::FDynamicShadowMapChannelBindingHelper()
```

AST · строки 25–25

```
25 Инициализирует — : AvailableChannelCount(CHANNEL_COUNT)
25 Пустое тело функции.
```

<a id="sym-1529401"></a>

## FDynamicShadowMapChannelBindingHelper::IsChannelEnabled

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 27 · function

```
bool FDynamicShadowMapChannelBindingHelper::IsChannelEnabled(int32 ChannelIndex)
```

AST · строки 27–31

```
29 Вызывает check(ChannelIndex >= 0 && ChannelIndex < CHANNEL_COUNT)
30 Возвращает Channels[ChannelIndex].bIsAvailable
```

<a id="sym-1529402"></a>

## FDynamicShadowMapChannelBindingHelper::HasAnyChannelEnabled

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 33 · function

```
bool FDynamicShadowMapChannelBindingHelper::HasAnyChannelEnabled() const
```

Результат определяет оператор > для левого операнда AvailableChannelCount и правого операнда 0.

AST · строки 33–36

```
35 Возвращает AvailableChannelCount > 0
```

<a id="sym-1529403"></a>

## FDynamicShadowMapChannelBindingHelper::GetLights

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 38 · function

```
const TArray<FLightSceneInfo *,TInlineAllocator<8>> & FDynamicShadowMapChannelBindingHelper::GetLights(int32 ChannelIndex) const
```

Границы Ctags · строки 38–42

```
40 Вызывает check(ChannelIndex >= 0 && ChannelIndex < CHANNEL_COUNT)
41 Возвращает Channels[ChannelIndex].Lights
```

<a id="sym-1529404"></a>

## FDynamicShadowMapChannelBindingHelper::DisableChannel

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 44 · prototype

```
void FDynamicShadowMapChannelBindingHelper::DisableChannel(int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529393)

<a id="sym-1529405"></a>

## FDynamicShadowMapChannelBindingHelper::DisableAllOtherChannels

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 45 · prototype

```
void FDynamicShadowMapChannelBindingHelper::DisableAllOtherChannels(int32 EnabledChannelIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529394)

<a id="sym-1529406"></a>

## FDynamicShadowMapChannelBindingHelper::UpdateAvailableChannels

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 48 · prototype

```
void FDynamicShadowMapChannelBindingHelper::UpdateAvailableChannels(const FSceneLightInfoArray & Lights,FLightSceneInfo * LightInfo)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529395)

Комментарий исходника

```
Update channel usage based on the current enabled channels. Channels with light of MaxPriority or more will be disabled.
```

<a id="sym-1529407"></a>

## FDynamicShadowMapChannelBindingHelper::GetBestAvailableChannel

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 50 · prototype

```
int32 FDynamicShadowMapChannelBindingHelper::GetBestAvailableChannel() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529396)

<a id="sym-1529408"></a>

## FDynamicShadowMapChannelBindingHelper::SortLightByPriority

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 52 · prototype

```
void FDynamicShadowMapChannelBindingHelper::SortLightByPriority(int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529397)

<a id="sym-1529409"></a>

## FDynamicShadowMapChannelBindingHelper::FChannelInfo::FChannelInfo

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 58 · function

```
FDynamicShadowMapChannelBindingHelper::FChannelInfo::FChannelInfo()
```

AST · строки 58–58

```
58 Инициализирует — : bIsAvailable(true)
58 Пустое тело функции.
```

<a id="sym-1529410"></a>

## FDynamicShadowMapChannelBindingHelper::AddLight

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 68 · function

```
void FDynamicShadowMapChannelBindingHelper::AddLight(int32 ChannelIndex,FLightSceneInfo * Light)
```

AST · строки 68–72

```
70 Вызывает check(IsChannelEnabled(ChannelIndex) && Light)
71 Вызывает Channels[ChannelIndex].Lights.Add(Light)
```

<a id="sym-1529411"></a>

## FDynamicShadowMapChannelBindingHelper::GetPriority

Source/Runtime/Renderer/Private/DynamicShadowMapChannelBindingHelper.h, строка 79 · prototype

```
int32 FDynamicShadowMapChannelBindingHelper::GetPriority(const FLightSceneInfo * Light)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529399)

Комментарий исходника

```
Returns the priority value used when assigning DynamicShadowMapChannel. 
High priority lights punt low priority light in the assignement logic.
@return The assignment priority, or INDEX_NONE if this light does not cast dynamic (or preview) shadows.
```

<a id="sym-1529412"></a>

## DEFINE_GPU_STAT

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.cpp, строка 31 · prototype

```
DEFINE_GPU_STAT(EditorPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-406)

<a id="sym-1529413"></a>

## FEditorPrimitivesBasePassMeshProcessor::FEditorPrimitivesBasePassMeshProcessor

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.cpp, строка 33 · function

```
FEditorPrimitivesBasePassMeshProcessor::FEditorPrimitivesBasePassMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InDrawRenderState,bool bInTranslucentBasePass,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 33–37

```
34 Инициализирует — : FMeshPassProcessor(EMeshPass::Num, Scene, InFeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext) , PassDrawRenderState(InDrawRenderState) , bTranslucentBasePass(bInTranslucentBasePass)
37 Пустое тело функции.
```

<a id="sym-1529414"></a>

## FEditorPrimitivesBasePassMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.cpp, строка 39 · function

```
void FEditorPrimitivesBasePassMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 39–58

```
41 Если (MeshBatch.bUseForMaterial)
43   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
44   Цикл с условием — while (MaterialRenderProxy)
46     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
47     Если (Material && Material->GetRenderingThreadShaderMap())
49       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material))
51         Выходит из ближайшего цикла или switch — break;
55     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1529415"></a>

## FEditorPrimitivesBasePassMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.cpp, строка 60 · function

```
bool FEditorPrimitivesBasePassMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

AST · строки 60–79

```
62 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(Material);
64 Объявляет — bool bResult = true;
65 Если (bIsTranslucent == bTranslucentBasePass && (!PrimitiveSceneProxy || PrimitiveSceneProxy->ShouldRenderInMainPass()) && ShouldIncludeDomainInMeshPass(Material.GetMaterialDomain()))
69   Если (GetFeatureLevelShadingPath(FeatureLevel) == EShadingPath::Mobile)
71     Записывает в bResult значение ProcessMobileShadingPath(MeshBatch, BatchElementMask, Material, MaterialRenderProxy, PrimitiveSceneProxy, StaticMeshId)
73   Иначе
75     Записывает в bResult значение ProcessDeferredShadingPath(MeshBatch, BatchElementMask, Material, MaterialRenderProxy, PrimitiveSceneProxy, StaticMeshId)
78 Возвращает bResult
```

<a id="sym-1529416"></a>

## FEditorPrimitivesBasePassMeshProcessor::ProcessDeferredShadingPath

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.cpp, строка 81 · function

```
bool FEditorPrimitivesBasePassMeshProcessor::ProcessDeferredShadingPath(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FMaterial & Material,const FMaterialRenderProxy & MaterialRenderProxy,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 81–140

```
83 Объявляет — FUniformLightMapPolicy NoLightmapPolicy(LMP_NO_LIGHTMAP);
84 Операция — typedef FUniformLightMapPolicy LightMapPolicyType;
86 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
88 Объявляет — TMeshProcessorShaders< TBasePassVertexShaderPolicyParamType<LightMapPolicyType>, TBasePassPixelShaderPolicyParamType<LightMapPolicyType>> BasePassShaders;
92 Если (!GetBasePassShaders<LightMapPolicyType>( Material, VertexFactory->GetType(), NoLightmapPolicy, FeatureLevel, false, // 128bit false, // bIsDebug GBL_Default, nullptr, // Mesh Shader &BasePassShaders.VertexShader, &BasePassShaders.PixelShader ))
105   Возвращает false
108 Объявляет — FMeshPassProcessorRenderState DrawRenderState(PassDrawRenderState);
110 Если (bTranslucentBasePass)
112   Объявляет — extern void SetTranslucentRenderState(FMeshPassProcessorRenderState& DrawRenderState, const FMaterial& Material, const EShaderPlatform Platform, ETranslucencyPass::Type InTranslucencyPassType);
113   Вызывает SetTranslucentRenderState(DrawRenderState, Material, Scene->GetShaderPlatform(), ETranslucencyPass::TPT_TranslucencyStandard)
116 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
117 Объявляет — ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
118 Объявляет — ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
120 Объявляет — TBasePassShaderElementData<LightMapPolicyType> ShaderElementData(nullptr);
121 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
123 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(BasePassShaders.VertexShader, BasePassShaders.PixelShader);
125 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, Material, DrawRenderState, BasePassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
139 Возвращает true
```

<a id="sym-1529417"></a>

## FEditorPrimitivesBasePassMeshProcessor::ProcessMobileShadingPath

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.cpp, строка 142 · function

```
bool FEditorPrimitivesBasePassMeshProcessor::ProcessMobileShadingPath(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FMaterial & Material,const FMaterialRenderProxy & MaterialRenderProxy,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 142–196

```
144 Объявляет — FUniformLightMapPolicy NoLightmapPolicy(LMP_NO_LIGHTMAP);
145 Операция — typedef FUniformLightMapPolicy LightMapPolicyType;
147 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
148 Объявляет — const EMobileLocalLightSetting LocalLightSetting = EMobileLocalLightSetting::LOCAL_LIGHTS_DISABLED;
150 Объявляет — TMeshProcessorShaders< TMobileBasePassVSPolicyParamType<LightMapPolicyType>, TMobileBasePassPSPolicyParamType<LightMapPolicyType>> BasePassShaders;
154 Если (!MobileBasePass::GetShaders( NoLightmapPolicy, LocalLightSetting, Material, VertexFactory->GetType(), BasePassShaders.VertexShader, BasePassShaders.PixelShader))
162   Возвращает false
165 Объявляет — FMeshPassProcessorRenderState DrawRenderState(PassDrawRenderState);
167 Если (bTranslucentBasePass)
169   Вызывает MobileBasePass::SetTranslucentRenderState(DrawRenderState, Material, Material.GetShadingModels())
172 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
173 Объявляет — ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
174 Объявляет — ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
176 Объявляет — TMobileBasePassShaderElementData<LightMapPolicyType> ShaderElementData(nullptr, false);
177 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
179 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(BasePassShaders.VertexShader, BasePassShaders.PixelShader);
181 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, Material, DrawRenderState, BasePassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
195 Возвращает true
```

<a id="sym-1529418"></a>

## FEditorPrimitivesBasePassMeshProcessor::FEditorPrimitivesBasePassMeshProcessor

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.h, строка 14 · prototype

```
FEditorPrimitivesBasePassMeshProcessor::FEditorPrimitivesBasePassMeshProcessor(const FScene * InScene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InDrawRenderState,bool bTranslucentBasePass,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529413)

<a id="sym-1529419"></a>

## FEditorPrimitivesBasePassMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.h, строка 16 · prototype

```
void FEditorPrimitivesBasePassMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529414)

<a id="sym-1529420"></a>

## FEditorPrimitivesBasePassMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.h, строка 22 · prototype

```
bool FEditorPrimitivesBasePassMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529415)

<a id="sym-1529421"></a>

## FEditorPrimitivesBasePassMeshProcessor::ProcessDeferredShadingPath

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.h, строка 24 · prototype

```
bool FEditorPrimitivesBasePassMeshProcessor::ProcessDeferredShadingPath(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FMaterial & Material,const FMaterialRenderProxy & MaterialRenderProxy,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 StaticMeshId)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529416)

<a id="sym-1529422"></a>

## FEditorPrimitivesBasePassMeshProcessor::ProcessMobileShadingPath

Source/Runtime/Renderer/Private/EditorPrimitivesRendering.h, строка 25 · prototype

```
bool FEditorPrimitivesBasePassMeshProcessor::ProcessMobileShadingPath(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FMaterial & Material,const FMaterialRenderProxy & MaterialRenderProxy,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 StaticMeshId)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529417)

<a id="sym-1529423"></a>

## UE::FXRenderingUtils::ConvertViewArray

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 47 · function

```
TConstStridedView<FSceneView> UE::FXRenderingUtils::ConvertViewArray(TConstArrayView<FViewInfo> Views)
```

Границы Ctags · строки 47–50

```
49 Возвращает MakeStridedViewOfBase<const FSceneView>(Views)
```

<a id="sym-1529424"></a>

## UE::FXRenderingUtils::GetRawViewRectUnsafe

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 52 · function

```
FIntRect UE::FXRenderingUtils::GetRawViewRectUnsafe(const FSceneView & View)
```

Границы Ctags · строки 52–56

```
54 Вызывает check(View.bIsViewInfo)
55 Возвращает static_cast<const FViewInfo&>(View).ViewRect
```

<a id="sym-1529425"></a>

## UE::FXRenderingUtils::CanMaterialRenderBeforeFXPostOpaque

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 58 · function

```
bool UE::FXRenderingUtils::CanMaterialRenderBeforeFXPostOpaque(const FSceneViewFamily & ViewFamily,const FPrimitiveSceneProxy & SceneProxy,const FMaterial & Material)
```

Границы Ctags · строки 58–80

```
64 Если (!IsTranslucentBlendMode(Material) || Material.GetMaterialDomain() != MD_Surface || (SceneProxy.ShouldRenderCustomDepth() && Material.IsTranslucencyWritingCustomDepth()))
66   Возвращает true
71 Объявляет — const FScene* Scene = SceneProxy.GetScene().GetRenderScene();
72 Если (Scene && (CanMaterialRenderInLumenTranslucencyRadianceCacheMarkPass(*Scene, ViewFamily, SceneProxy, Material) || CanMaterialRenderInFrontLayerTranslucencyGBufferPass(*Scene, ViewFamily, SceneProxy, Material)))
76   Возвращает true
79 Возвращает false
```

<a id="sym-1529426"></a>

## UE::FXRenderingUtils::GetGlobalDistanceFieldParameterData

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 82 · function

```
const FGlobalDistanceFieldParameterData * UE::FXRenderingUtils::GetGlobalDistanceFieldParameterData(TConstStridedView<FSceneView> Views)
```

Границы Ctags · строки 82–85

```
84 Возвращает Views.Num() > 0 ? &static_cast<const FViewInfo&>(Views[0]).GlobalDistanceFieldInfo.ParameterData : nullptr
```

<a id="sym-1529427"></a>

## UE::FXRenderingUtils::GetSceneVelocityTexture

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 87 · function

```
FRDGTextureRef UE::FXRenderingUtils::GetSceneVelocityTexture(const FSceneView & View)
```

Границы Ctags · строки 87–92

```
89 Объявляет — const FViewFamilyInfo* ViewFamily = static_cast<const FViewFamilyInfo*>(View.Family);
90 Объявляет — const FSceneTextures* SceneTextures = ViewFamily ? ViewFamily->GetSceneTexturesChecked() : nullptr;
91 Возвращает SceneTextures ? SceneTextures->Velocity : nullptr
```

<a id="sym-1529428"></a>

## UE::FXRenderingUtils::GetOrCreateSceneTextureUniformBuffer

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 94 · function

```
TRDGUniformBufferRef<FSceneTextureUniformParameters> UE::FXRenderingUtils::GetOrCreateSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,ERHIFeatureLevel::Type FeatureLevel,ESceneTextureSetupMode SetupMode)
```

Границы Ctags · строки 94–122

```
100 Объявляет — TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTexturesUniformParams = nullptr;
102 Объявляет — const FViewInfo* View = Views.Num() > 0 ? static_cast<const FViewInfo*>(&Views[0]) : nullptr;
103 Если (View)
105   Объявляет — const FViewFamilyInfo& ViewFamily = *static_cast<const FViewFamilyInfo*>(View->Family);
107   Если (!HasRayTracedOverlay(ViewFamily))
109     Если (const FSceneTextures* SceneTextures = ViewFamily.GetSceneTexturesChecked())
111       Записывает в SceneTexturesUniformParams значение SceneTextures->UniformBuffer
116 Если (SceneTexturesUniformParams == nullptr)
118   Записывает в SceneTexturesUniformParams значение CreateSceneTextureUniformBuffer(GraphBuilder, nullptr, FeatureLevel, SetupMode)
121 Возвращает SceneTexturesUniformParams
```

<a id="sym-1529429"></a>

## UE::FXRenderingUtils::GetOrCreateMobileSceneTextureUniformBuffer

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 124 · function

```
TRDGUniformBufferRef<FMobileSceneTextureUniformParameters> UE::FXRenderingUtils::GetOrCreateMobileSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,EMobileSceneTextureSetupMode SetupMode)
```

Границы Ctags · строки 124–143

```
129 Объявляет — TRDGUniformBufferRef<FMobileSceneTextureUniformParameters> MobileSceneTexturesUniformParams = nullptr;
131 Объявляет — const FViewInfo* View = Views.Num() > 0 ? static_cast<const FViewInfo*>(&Views[0]) : nullptr;
132 Если (const FSceneTextures* SceneTextures = View ? static_cast<const FViewFamilyInfo*>(View->Family)->GetSceneTexturesChecked() : nullptr)
134   Записывает в MobileSceneTexturesUniformParams значение SceneTextures->MobileUniformBuffer
137 Если (MobileSceneTexturesUniformParams == nullptr)
139   Записывает в MobileSceneTexturesUniformParams значение CreateMobileSceneTextureUniformBuffer(GraphBuilder, nullptr, SetupMode)
142 Возвращает MobileSceneTexturesUniformParams
```

<a id="sym-1529430"></a>

## UE::FXRenderingUtils::GetSubstratePublicGlobalUniformBuffer

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 145 · function

```
TRDGUniformBufferRef<FSubstratePublicGlobalUniformParameters> UE::FXRenderingUtils::GetSubstratePublicGlobalUniformBuffer(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views)
```

Границы Ctags · строки 145–151

```
149 Объявляет — const FSceneTextures* SceneTextures = Views.Num() > 0 ? static_cast<const FViewInfo*>(&Views[0])->GetSceneTexturesChecked() : nullptr;
150 Возвращает ::Substrate::CreatePublicGlobalUniformBuffer(GraphBuilder, SceneTextures ? SceneTextures->SubstrateSceneData.Get() : nullptr)
```

<a id="sym-1529431"></a>

## UE::FXRenderingUtils::DistanceFields::GetObjectBufferParametersMetadata

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 153 · function

```
const FShaderParametersMetadata * UE::FXRenderingUtils::DistanceFields::GetObjectBufferParametersMetadata()
```

Границы Ctags · строки 153–156

```
155 Возвращает TShaderParameterStructTypeInfo<FDistanceFieldObjectBufferParameters>::GetStructMetadata()
```

<a id="sym-1529432"></a>

## UE::FXRenderingUtils::DistanceFields::GetAtlasParametersMetadata

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 158 · function

```
const FShaderParametersMetadata * UE::FXRenderingUtils::DistanceFields::GetAtlasParametersMetadata()
```

Границы Ctags · строки 158–161

```
160 Возвращает TShaderParameterStructTypeInfo<FDistanceFieldAtlasParameters>::GetStructMetadata()
```

<a id="sym-1529433"></a>

## GetDistanceFieldSceneData

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 163 · function

```
const FDistanceFieldSceneData * GetDistanceFieldSceneData(const FSceneView & View)
```

AST · строки 163–168

```
165 Объявляет — FSceneInterface* SceneInterface = View.Family && View.Family->Scene ? View.Family->Scene : nullptr;
166 Объявляет — const FScene* Scene = SceneInterface ? SceneInterface->GetRenderScene() : nullptr;
167 Возвращает Scene ? &Scene->DistanceFieldSceneData : nullptr
```

<a id="sym-1529434"></a>

## UE::FXRenderingUtils::DistanceFields::HasDataToBind

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 170 · function

```
bool UE::FXRenderingUtils::DistanceFields::HasDataToBind(const FSceneView & View)
```

Границы Ctags · строки 170–173

```
172 Возвращает GetDistanceFieldSceneData(View) != nullptr
```

<a id="sym-1529435"></a>

## UE::FXRenderingUtils::DistanceFields::SetupObjectBufferParameters

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 175 · function

```
void UE::FXRenderingUtils::DistanceFields::SetupObjectBufferParameters(FRDGBuilder & GraphBuilder,uint8 * DestinationData,const FSceneView * View)
```

Границы Ctags · строки 175–197

```
177 Если (FDistanceFieldObjectBufferParameters* ObjectBufferParameters = reinterpret_cast<FDistanceFieldObjectBufferParameters*>(DestinationData))
179   Объявляет — const FDistanceFieldSceneData* DistanceFieldSceneData = View ? GetDistanceFieldSceneData(*View) : nullptr;
181   Если (DistanceFieldSceneData && DistanceFieldSceneData->NumObjectsInBuffer > 0)
183     Записывает в *ObjectBufferParameters значение DistanceField::SetupObjectBufferParameters(GraphBuilder, *DistanceFieldSceneData)
185   Иначе
187     Объявляет — FRDGBufferSRVRef DefaultVector4 = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f))));
189     Записывает в ObjectBufferParameters->SceneObjectBounds значение DefaultVector4
190     Записывает в ObjectBufferParameters->SceneObjectData значение DefaultVector4
191     Записывает в ObjectBufferParameters->NumSceneObjects значение 0
192     Записывает в ObjectBufferParameters->SceneHeightfieldObjectBounds значение DefaultVector4
193     Записывает в ObjectBufferParameters->SceneHeightfieldObjectData значение DefaultVector4
194     Записывает в ObjectBufferParameters->NumSceneHeightfieldObjects значение 0
```

<a id="sym-1529436"></a>

## FDFDummyByteAddress::InitRHI

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 204 · function

```
void FDFDummyByteAddress::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 204–217

```
206 Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), 1);
207 Записывает в BufferDesc.Usage значение BUF_Static | BUF_ShaderResource | BUF_ByteAddressBuffer
209 Объявляет — const FRHIBufferCreateDesc BufferCreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("FDFDummyByteAddress"), BufferDesc.GetSize(), BufferDesc.BytesPerElement) .AddUsage(BufferDesc.Usage) .DetermineInitialState();
214 Объявляет — FBufferRHIRef RHIBuffer = UE::RHIResourceUtils::CreateBufferZeroed(RHICmdList, BufferCreateDesc);
216 Записывает в PooledBuffer значение new FRDGPooledBuffer(RHICmdList, RHIBuffer, BufferDesc, BufferDesc.NumElements, BufferCreateDesc.DebugName)
```

<a id="sym-1529437"></a>

## FDFDummyByteAddress::ReleaseRHI

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 219 · function

```
void FDFDummyByteAddress::ReleaseRHI()
```

Передаёт управление PooledBuffer.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает PooledBuffer.SafeRelease()
```

<a id="sym-1529438"></a>

## UE::FXRenderingUtils::DistanceFields::SetupAtlasParameters

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 227 · function

```
void UE::FXRenderingUtils::DistanceFields::SetupAtlasParameters(FRDGBuilder & GraphBuilder,uint8 * DestinationData,const FSceneView * View)
```

Границы Ctags · строки 227–261

```
229 Если (FDistanceFieldAtlasParameters* AtlasParameters = reinterpret_cast<FDistanceFieldAtlasParameters*>(DestinationData))
231   Объявляет — const FDistanceFieldSceneData* DistanceFieldSceneData = View ? GetDistanceFieldSceneData(*View) : nullptr;
233   Если (DistanceFieldSceneData && DistanceFieldSceneData->NumObjectsInBuffer > 0)
235     Записывает в *AtlasParameters значение DistanceField::SetupAtlasParameters(GraphBuilder, *DistanceFieldSceneData)
237   Иначе
239     Объявляет — FRDGBufferSRVRef DefaultVector4 = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f))));
240     Объявляет — FRDGBufferSRVRef DefaultUInt32 = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GraphBuilder.RegisterExternalBuffer(GDFDummyByteAddress.PooledBuffer, ERDGBufferFlags::SkipTracking)));
242     Объявляет — const FRDGSystemTextures& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
244     Записывает в AtlasParameters->SceneDistanceFieldAssetData значение DefaultVector4
245     Записывает в AtlasParameters->DistanceFieldIndirectionTable значение DefaultUInt32
246     Записывает в AtlasParameters->DistanceFieldIndirection2Table значение DefaultVector4
247     Записывает в AtlasParameters->DistanceFieldIndirectionAtlas значение SystemTextures.VolumetricBlack
248     Записывает в AtlasParameters->DistanceFieldBrickTexture значение SystemTextures.VolumetricBlack
249     Записывает в AtlasParameters->DistanceFieldSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
250     Записывает в AtlasParameters->DistanceFieldBrickSize значение FVector3f::ZeroVector
251     Записывает в AtlasParameters->DistanceFieldUniqueDataBrickSize значение FVector3f::ZeroVector
252     Записывает в AtlasParameters->DistanceFieldBrickAtlasSizeInBricks значение FIntVector::ZeroValue
253     Записывает в AtlasParameters->DistanceFieldBrickAtlasMask значение FIntVector::ZeroValue
254     Записывает в AtlasParameters->DistanceFieldBrickAtlasSizeLog2 значение FIntVector::ZeroValue
255     Записывает в AtlasParameters->DistanceFieldBrickAtlasTexelSize значение FVector3f::ZeroVector
256     Записывает в AtlasParameters->DistanceFieldBrickAtlasHalfTexelSize значение FVector3f::ZeroVector
257     Записывает в AtlasParameters->DistanceFieldBrickOffsetToAtlasUVScale значение FVector3f::ZeroVector
258     Записывает в AtlasParameters->DistanceFieldUniqueDataBrickSizeInAtlasTexels значение FVector3f::ZeroVector
```

<a id="sym-1529439"></a>

## UE::FXRenderingUtils::CreateSceneUniformBuffer

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 263 · function

```
FSceneUniformBuffer & UE::FXRenderingUtils::CreateSceneUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneInterface * InScene)
```

Границы Ctags · строки 263–271

```
265 Объявляет — FSceneUniformBuffer *Result = GraphBuilder.AllocObject<FSceneUniformBuffer>();
266 Если (const FScene* Scene = InScene->GetRenderScene())
268   Вызывает Scene->GPUScene.FillSceneUniformBuffer(GraphBuilder, *Result)
270 Возвращает *Result
```

<a id="sym-1529440"></a>

## UE::FXRenderingUtils::GetSceneUniformBuffer

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 273 · function

```
TRDGUniformBufferRef<FSceneUniformParameters> UE::FXRenderingUtils::GetSceneUniformBuffer(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniformBuffer)
```

Возвращает результат SceneUniformBuffer.GetBuffer с аргументами GraphBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 273–276

```
275 Возвращает SceneUniformBuffer.GetBuffer(GraphBuilder)
```

<a id="sym-1529441"></a>

## UE::FXRenderingUtils::RayTracing::HasRayTracingScene

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 280 · function

```
bool UE::FXRenderingUtils::RayTracing::HasRayTracingScene(const FSceneInterface & InScene)
```

Границы Ctags · строки 280–288

```
282 Если (const FScene* Scene = InScene.GetRenderScene())
284   Возвращает Scene->RayTracingScene.IsCreated()
287 Возвращает false
```

<a id="sym-1529442"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingScene

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 290 · function

```
FRHIRayTracingScene * UE::FXRenderingUtils::RayTracing::GetRayTracingScene(const FSceneInterface & InScene,const FSceneView & InView)
```

Границы Ctags · строки 290–300

```
292 Если (const FScene* Scene = InScene.GetRenderScene())
294   Вызывает check(InView.bIsViewInfo)
295   Объявляет — const FViewInfo& View = static_cast<const FViewInfo&>(InView);
296   Возвращает View.GetRayTracingSceneChecked(ERayTracingSceneLayer::Base)
299 Возвращает nullptr
```

<a id="sym-1529443"></a>

## UE::FXRenderingUtils::RayTracing::GetInlineRayTracingBindingDataBuffer

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 302 · function

```
FRHIShaderResourceView * UE::FXRenderingUtils::RayTracing::GetInlineRayTracingBindingDataBuffer(const FSceneInterface & InScene)
```

Границы Ctags · строки 302–311

```
304 Объявляет — FRHIShaderResourceView *InlineRayTracingBindingDataBufferSRV = nullptr;
305 Если (const FScene* Scene = InScene.GetRenderScene())
307   Записывает в InlineRayTracingBindingDataBufferSRV значение Scene->RayTracingSBT.GetPersistentInlineBindingDataBufferSRV(Scene->RayTracingPersistentSBTState.InlineSBT.ID)
310 Возвращает InlineRayTracingBindingDataBufferSRV
```

<a id="sym-1529444"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingSceneView

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 313 · function

```
FRHIShaderResourceView * UE::FXRenderingUtils::RayTracing::GetRayTracingSceneView(FRHICommandListBase & RHICmdList,const FSceneInterface & InScene,const FSceneView & InView)
```

Границы Ctags · строки 313–323

```
315 Если (const FScene* Scene = InScene.GetRenderScene())
317   Вызывает check(InView.bIsViewInfo)
318   Объявляет — const FViewInfo& View = static_cast<const FViewInfo&>(InView);
319   Возвращает Scene->RayTracingScene.CreateLayerViewRHI(RHICmdList, ERayTracingSceneLayer::Base, View.GetRayTracingSceneViewHandle())
322 Возвращает nullptr
```

<a id="sym-1529445"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingSceneViewRDG

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 325 · function

```
FRDGBufferSRVRef UE::FXRenderingUtils::RayTracing::GetRayTracingSceneViewRDG(const FSceneInterface & InScene,const FSceneView & InView)
```

Границы Ctags · строки 325–334

```
327 Если (const FScene* Scene = InScene.GetRenderScene())
329   Объявляет — const FViewInfo& View = static_cast<const FViewInfo&>(InView);
330   Возвращает Scene->RayTracingScene.GetLayerView(ERayTracingSceneLayer::Base, View.GetRayTracingSceneViewHandle())
333 Возвращает nullptr
```

<a id="sym-1529446"></a>

## UE::FXRenderingUtils::RayTracing::CreateShaderBindingTable

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 336 · function

```
FShaderBindingTableRHIRef UE::FXRenderingUtils::RayTracing::CreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FSceneInterface * InScene,uint32 LocalBindingDataSize)
```

Границы Ctags · строки 336–344

```
338 Если (const FScene* Scene = InScene->GetRenderScene())
340   Возвращает Scene->RayTracingSBT.AllocateTransientRHI(RHICmdList, ERayTracingShaderBindingMode::RTPSO, ERayTracingHitGroupIndexingMode::Allow, LocalBindingDataSize)
343 Возвращает nullptr
```

<a id="sym-1529447"></a>

## UE::FXRenderingUtils::RayTracing::GetVisibleRayTracingShaderBindings

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 346 · function

```
TConstArrayView<FRayTracingShaderBindingData> UE::FXRenderingUtils::RayTracing::GetVisibleRayTracingShaderBindings(const FSceneView & View)
```

Границы Ctags · строки 346–349

```
348 Возвращает static_cast<const FViewInfo&>(View).VisibleRayTracingShaderBindings
```

<a id="sym-1529448"></a>

## UE::FXRenderingUtils::RayTracing::GetRayTracingMeshCommands

Source/Runtime/Renderer/Private/FXRenderingUtils.cpp, строка 351 · function

```
const FRayTracingMeshCommandStorage * UE::FXRenderingUtils::RayTracing::GetRayTracingMeshCommands(const FSceneInterface * InScene)
```

Границы Ctags · строки 351–359

```
353 Если (const FScene* Scene = InScene->GetRenderScene())
355   Возвращает &Scene->CachedRayTracingMeshCommands
358 Возвращает nullptr
```

<a id="sym-1529449"></a>

## IMPLEMENT_SCENE_EXTENSION

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 8 · prototype

```
IMPLEMENT_SCENE_EXTENSION(FFirstPersonSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-665)

<a id="sym-1529450"></a>

## FFirstPersonSceneExtension::ShouldCreateExtension

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 10 · function

```
bool FFirstPersonSceneExtension::ShouldCreateExtension(FScene & Scene)
```

AST · строки 10–15

```
14 Возвращает HasFirstPersonGBufferBit(GetFeatureLevelShaderPlatform(Scene.GetFeatureLevel()))
```

<a id="sym-1529451"></a>

## FFirstPersonSceneExtension::CreateUpdater

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 17 · function

```
ISceneExtensionUpdater * FFirstPersonSceneExtension::CreateUpdater()
```

AST · строки 17–20

```
19 Возвращает new FUpdater(*this)
```

<a id="sym-1529452"></a>

## FFirstPersonSceneExtension::CreateRenderer

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 22 · function

```
ISceneExtensionRenderer * FFirstPersonSceneExtension::CreateRenderer(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags)
```

AST · строки 22–25

```
24 Возвращает new FFirstPersonSceneExtensionRenderer(InSceneRenderer, *this)
```

<a id="sym-1529453"></a>

## FFirstPersonSceneExtension::GetFirstPersonPrimitives

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 27 · function

```
const TArray<FPrimitiveSceneInfo * > & FFirstPersonSceneExtension::GetFirstPersonPrimitives() const
```

Границы Ctags · строки 27–30

```
29 Возвращает FirstPersonPrimitives
```

<a id="sym-1529454"></a>

## FFirstPersonSceneExtension::GetWorldSpaceRepresentationPrimitives

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 32 · function

```
const TArray<FPrimitiveSceneInfo * > & FFirstPersonSceneExtension::GetWorldSpaceRepresentationPrimitives() const
```

Границы Ctags · строки 32–35

```
34 Возвращает WorldSpaceRepresentationPrimitives
```

<a id="sym-1529455"></a>

## FFirstPersonSceneExtension::FUpdater::PreSceneUpdate

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 37 · function

```
void FFirstPersonSceneExtension::FUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

Границы Ctags · строки 37–51

```
40 Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : ChangeSet.RemovedPrimitiveSceneInfos)
42   Если (PrimitiveSceneInfo->Proxy->IsFirstPerson())
44     Вызывает SceneExtension.FirstPersonPrimitives.RemoveSwap(PrimitiveSceneInfo)
46   Иначе
46     Если (PrimitiveSceneInfo->Proxy->IsFirstPersonWorldSpaceRepresentation())
48       Вызывает SceneExtension.WorldSpaceRepresentationPrimitives.RemoveSwap(PrimitiveSceneInfo)
```

<a id="sym-1529456"></a>

## FFirstPersonSceneExtension::FUpdater::PostSceneUpdate

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 53 · function

```
void FFirstPersonSceneExtension::FUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

Границы Ctags · строки 53–68

```
56 Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : ChangeSet.AddedPrimitiveSceneInfos)
58   Объявляет — const FPrimitiveSceneProxy* Proxy = PrimitiveSceneInfo->Proxy;
59   Если (Proxy->IsFirstPerson())
61     Вызывает SceneExtension.FirstPersonPrimitives.Add(PrimitiveSceneInfo)
63   Иначе
63     Если (Proxy->IsFirstPersonWorldSpaceRepresentation())
65       Вызывает SceneExtension.WorldSpaceRepresentationPrimitives.Add(PrimitiveSceneInfo)
```

<a id="sym-1529457"></a>

## FFirstPersonSceneExtensionRenderer::UpdateViewData

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 70 · function

```
void FFirstPersonSceneExtensionRenderer::UpdateViewData(FRDGBuilder & GraphBuilder,const FRendererViewDataManager & ViewDataManager)
```

AST · строки 70–129

```
73 Объявляет — auto SafeBoundsUnion = [](const FBoxSphereBounds& ExistingBounds, const FBoxSphereBounds& NewBounds) { const bool bValidExistingBounds = ExistingBounds.SphereRadius != 0.0f; return bValidExistingBounds ? ExistingBounds + NewBounds : NewBounds; };
83 Объявляет — const bool bHasWorldSpaceRepresentationPrimitives = !SceneExtension.GetWorldSpaceRepresentationPrimitives().IsEmpty();
84 Объявляет — FBoxSphereBounds WorldSpaceRepresentationBounds = FBoxSphereBounds(ForceInit);
85 Перебор — for (const FPrimitiveSceneInfo* PrimitiveSceneInfo : SceneExtension.GetWorldSpaceRepresentationPrimitives())
87   Объявляет — const FPrimitiveSceneProxy* Proxy = PrimitiveSceneInfo->Proxy;
88   Объявляет — const FBoxSphereBounds Bounds = Proxy->GetBounds();
89   Записывает в WorldSpaceRepresentationBounds значение SafeBoundsUnion(WorldSpaceRepresentationBounds, Bounds)
92 Объявляет — TConstArrayView<FViewInfo*> Views = ViewDataManager.GetRegisteredPrimaryViews();
93 Объявляет — const int32 NumViews = Views.Num();
94 Вызывает ViewBoundsArray.Reset(NumViews)
97 Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
99   Вызывает check(ViewIndex == Views[ViewIndex]->SceneRendererPrimaryViewId)
100   Объявляет — FFirstPersonViewBounds& ViewBounds = ViewBoundsArray.AddDefaulted_GetRef();
101   Записывает в ViewBounds.bHasFirstPersonPrimitives значение false
102   Записывает в ViewBounds.FirstPersonBounds значение FBoxSphereBounds(ForceInit)
104   Записывает в ViewBounds.bHasFirstPersonWorldSpaceRepresentationPrimitives значение bHasWorldSpaceRepresentationPrimitives
105   Записывает в ViewBounds.WorldSpaceRepresentationBounds значение WorldSpaceRepresentationBounds
109 Перебор — for (const FPrimitiveSceneInfo* PrimitiveSceneInfo : SceneExtension.GetFirstPersonPrimitives())
111   Объявляет — const FPrimitiveSceneProxy* Proxy = PrimitiveSceneInfo->Proxy;
112   Объявляет — const FBoxSphereBounds Bounds = Proxy->GetBounds();
113   Объявляет — const int32 PrimitiveIndex = PrimitiveSceneInfo->GetIndex();
115   Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
117     Объявляет — const FViewInfo& View = *Views[ViewIndex];
118     Если (View.PrimitiveVisibilityMap[PrimitiveIndex])
121       Объявляет — const FBoxSphereBounds ConservativeBounds = Bounds.TransformBy(View.ViewMatrices.GetWorldToFirstPerson()) + Bounds;
123       Объявляет — FFirstPersonViewBounds& ViewBounds = ViewBoundsArray[ViewIndex];
124       Записывает в ViewBounds.FirstPersonBounds значение SafeBoundsUnion(ViewBounds.FirstPersonBounds, ConservativeBounds)
125       Записывает в ViewBounds.bHasFirstPersonPrimitives значение true
```

<a id="sym-1529458"></a>

## FFirstPersonSceneExtensionRenderer::UpdateViewData::__anoncd3b06430102

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 74 · function

```
FFirstPersonSceneExtensionRenderer::UpdateViewData::__anoncd3b06430102(const FBoxSphereBounds& ExistingBounds, const FBoxSphereBounds& NewBounds)
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — []
75 Объявляет — const bool bValidExistingBounds = ExistingBounds.SphereRadius != 0.0f;
76 Возвращает bValidExistingBounds ? ExistingBounds + NewBounds : NewBounds
```

<a id="sym-1529459"></a>

## FFirstPersonSceneExtensionRenderer::GetFirstPersonViewBounds

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.cpp, строка 131 · function

```
FFirstPersonViewBounds FFirstPersonSceneExtensionRenderer::GetFirstPersonViewBounds(const FViewInfo & ViewInfo) const
```

AST · строки 131–138

```
133 Если (ViewBoundsArray.IsValidIndex(ViewInfo.SceneRendererPrimaryViewId))
135   Возвращает ViewBoundsArray[ViewInfo.SceneRendererPrimaryViewId]
137 Возвращает FFirstPersonViewBounds()
```

<a id="sym-1529460"></a>

## FFirstPersonSceneExtension::ShouldCreateExtension

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 36 · prototype

```
bool FFirstPersonSceneExtension::ShouldCreateExtension(FScene & Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529450)

<a id="sym-1529461"></a>

## FFirstPersonSceneExtension::CreateUpdater

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 39 · prototype

```
ISceneExtensionUpdater * FFirstPersonSceneExtension::CreateUpdater()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529451)

Комментарий исходника

```
~ Begin ISceneExtension Interface.
```

<a id="sym-1529462"></a>

## FFirstPersonSceneExtension::CreateRenderer

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 40 · prototype

```
ISceneExtensionRenderer * FFirstPersonSceneExtension::CreateRenderer(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529452)

<a id="sym-1529463"></a>

## FFirstPersonSceneExtension::GetFirstPersonPrimitives

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 43 · prototype

```
const TArray<FPrimitiveSceneInfo * > & FFirstPersonSceneExtension::GetFirstPersonPrimitives() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529453)

<a id="sym-1529464"></a>

## FFirstPersonSceneExtension::GetWorldSpaceRepresentationPrimitives

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 44 · prototype

```
const TArray<FPrimitiveSceneInfo * > & FFirstPersonSceneExtension::GetWorldSpaceRepresentationPrimitives() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529454)

<a id="sym-1529465"></a>

## FFirstPersonSceneExtension::FUpdater::DECLARE_SCENE_EXTENSION_UPDATER

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 51 · prototype

```
FFirstPersonSceneExtension::FUpdater::DECLARE_SCENE_EXTENSION_UPDATER(FUpdater,FFirstPersonSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-362)

<a id="sym-1529466"></a>

## FFirstPersonSceneExtension::FUpdater::FUpdater

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 53 · function

```
FFirstPersonSceneExtension::FUpdater::FUpdater(FFirstPersonSceneExtension & InSceneExtension)
```

AST · строки 53–53

```
53 Инициализирует — : SceneExtension(InSceneExtension)
53 Пустое тело функции.
```

<a id="sym-1529467"></a>

## FFirstPersonSceneExtension::FUpdater::PreSceneUpdate

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 56 · prototype

```
void FFirstPersonSceneExtension::FUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529455)

Комментарий исходника

```
~ Begin ISceneExtensionUpdater Interface.
```

<a id="sym-1529468"></a>

## FFirstPersonSceneExtension::FUpdater::PostSceneUpdate

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 57 · prototype

```
void FFirstPersonSceneExtension::FUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529456)

<a id="sym-1529469"></a>

## FFirstPersonSceneExtensionRenderer::DECLARE_SCENE_EXTENSION_RENDERER

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 71 · prototype

```
FFirstPersonSceneExtensionRenderer::DECLARE_SCENE_EXTENSION_RENDERER(FRenderer,FFirstPersonSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-361)

<a id="sym-1529470"></a>

## FFirstPersonSceneExtensionRenderer::FFirstPersonSceneExtensionRenderer

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 73 · function

```
FFirstPersonSceneExtensionRenderer::FFirstPersonSceneExtensionRenderer(FSceneRendererBase & InSceneRenderer,FFirstPersonSceneExtension & InSceneExtension)
```

AST · строки 73–75

```
74 Инициализирует — : ISceneExtensionRenderer(InSceneRenderer), SceneExtension(InSceneExtension)
74 Пустое тело функции.
```

<a id="sym-1529471"></a>

## FFirstPersonSceneExtensionRenderer::UpdateViewData

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 78 · prototype

```
void FFirstPersonSceneExtensionRenderer::UpdateViewData(FRDGBuilder & GraphBuilder,const FRendererViewDataManager & ViewDataManager)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529457)

Комментарий исходника

```
~ Begin ISceneExtensionRenderer Interface.
```

<a id="sym-1529472"></a>

## FFirstPersonSceneExtensionRenderer::GetFirstPersonViewBounds

Source/Runtime/Renderer/Private/FirstPersonSceneExtension.h, строка 81 · prototype

```
FFirstPersonViewBounds FFirstPersonSceneExtensionRenderer::GetFirstPersonViewBounds(const FViewInfo & ViewInfo) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529459)

<a id="sym-1529473"></a>

## DECLARE_GPU_DRAWCALL_STAT

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 22 · prototype

```
DECLARE_GPU_DRAWCALL_STAT(Fog)
```

[Одноимённые определения макроса](macros.md#macro-316)

<a id="sym-1529474"></a>

## PlatformUsesBasicFogFeatures

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 71 · function

```
bool PlatformUsesBasicFogFeatures(EShaderPlatform ShaderPlatform)
```

AST · строки 71–75

```
74 Возвращает IsMobilePlatform(ShaderPlatform) && CVarMobilePixelFogQuality.GetValueOnAnyThread() == 0
```

<a id="sym-1529475"></a>

## SetupDummyExponentialHeightFogUniformParameters

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 87 · function

```
void SetupDummyExponentialHeightFogUniformParameters(FFogUniformParameters & OutParameters)
```

AST · строки 87–94

```
89 Вызывает FMemory::Memzero(OutParameters)
90 Записывает в OutParameters.InscatteringLightDirection.W значение -1
91 Записывает в OutParameters.DirectionalInscatteringColor.W значение -1
92 Записывает в OutParameters.FogInscatteringColorCubemap значение GBlackTextureCube->TextureRHI
93 Записывает в OutParameters.FogInscatteringColorSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
```

<a id="sym-1529476"></a>

## IsSkyLightCaptureAffectsHeightFogTextureEnabled

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 97 · function

```
FTextureRHIRef IsSkyLightCaptureAffectsHeightFogTextureEnabled(const FViewInfo & View)
```

AST · строки 97–129

```
99 Объявляет — FTextureRHIRef SkyLightTextureResource = nullptr;
101 Объявляет — const FScene* Scene = View.Family->Scene ? View.Family->Scene->GetRenderScene() : nullptr;
102 Если (Scene && Scene->HasAnyExponentialHeightFog())
104   Объявляет — const FExponentialHeightFogSceneInfo& HFog = Scene->ExponentialFogs[0];
106   Объявляет — const bool bApplySkyLight = View.Family->EngineShowFlags.SkyLighting;
107   Если (bApplySkyLight && Scene && Scene->SkyLight && SupportsSkyLightCaptureAffectsHeightFogInScattering(View.GetShaderPlatform()) && HFog.SkyLightCaptureAffectsHeightFogStrength > 0.0f )
111     Если ((Scene->SkyLight->ProcessedTexture || Scene->CanSampleSkyLightRealTimeCaptureData()) && bApplySkyLight)
114       Объявляет — const FSkyLightSceneProxy& SkyLight = *Scene->SkyLight;
116       Если (Scene->CanSampleSkyLightRealTimeCaptureData())
119         Записывает в SkyLightTextureResource значение Scene->ConvolvedSkyRenderTarget[Scene->ConvolvedSkyRenderTargetReadyIndex]->GetRHI()
121       Иначе
121         Если (SkyLight.ProcessedTexture)
123           Записывает в SkyLightTextureResource значение SkyLight.ProcessedTexture->TextureRHI
128 Возвращает SkyLightTextureResource
```

<a id="sym-1529477"></a>

## SetupFogUniformParameters

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 131 · function

```
void SetupFogUniformParameters(FRDGBuilder & GraphBuilder,const FViewInfo & View,FFogUniformParameters & OutParameters,bool bForRealtimeSkyCapture)
```

AST · строки 131–220

```
134 Объявляет — const FScene* Scene = View.Family->Scene ? View.Family->Scene->GetRenderScene() : nullptr;
135 Если (bForRealtimeSkyCapture && Scene && Scene->HasAnyExponentialHeightFog() && !Scene->ExponentialFogs[0].bVisibleInRealTimeSkyCaptures)
138   Вызывает SetupDummyExponentialHeightFogUniformParameters(OutParameters)
140 Иначе
142   Записывает в OutParameters.SkyLightCaptureAffectsHeightFogStrength значение 0.0f
143   Записывает в OutParameters.SkyLightCaptureAffectsHeightFogRoughness значение 0.0f
144   Записывает в OutParameters.SkyLightCaptureAffectsHeightFogMipCount значение 0.0f
146   Объявляет — FTextureRHIRef SkyLightTextureResource = IsSkyLightCaptureAffectsHeightFogTextureEnabled(View);
147   Если (Scene && SkyLightTextureResource != nullptr)
149     Объявляет — const FExponentialHeightFogSceneInfo& HFog = Scene->ExponentialFogs[0];
151     Записывает в OutParameters.SkyLightCaptureAffectsHeightFogStrength значение HFog.SkyLightCaptureAffectsHeightFogStrength
152     Записывает в OutParameters.SkyLightCaptureAffectsHeightFogRoughness значение HFog.SkyLightCaptureAffectsHeightFogRoughness
154     Объявляет — const int32 CubemapWidth = SkyLightTextureResource->GetDesc().Extent.X;
155     Объявляет — const float SkyMipCount = FMath::Log2(static_cast<float>(CubemapWidth)) + 1.0f;
156     Записывает в OutParameters.SkyLightCaptureAffectsHeightFogMipCount значение SkyMipCount
158   Иначе
158     Если (View.FogInscatteringColorCubemap)
160       Записывает в SkyLightTextureResource значение View.FogInscatteringColorCubemap->GetResource()->GetTextureRHI()
162     Иначе
164       Записывает в SkyLightTextureResource значение GWhiteTextureCube->GetTextureRHI()
167   Записывает в OutParameters.ExponentialFogParameters значение View.ExponentialFogParameters
168   Записывает в OutParameters.ExponentialFogColorParameter значение FVector4f(View.ExponentialFogColor, 1.0f - View.FogMaxOpacity)
169   Записывает в OutParameters.ExponentialFogParameters2 значение View.ExponentialFogParameters2
170   Записывает в OutParameters.ExponentialFogParameters3 значение View.ExponentialFogParameters3
171   Если (OutParameters.SkyLightCaptureAffectsHeightFogStrength > 0.0f)
173     Записывает в OutParameters.ExponentialFogParameters3.Z значение 0.0f
175   Записывает в OutParameters.SkyAtmosphereAmbientContributionColorScale значение View.SkyAtmosphereAmbientContributionColorScale
176   Записывает в OutParameters.SinCosInscatteringColorCubemapRotation значение View.SinCosInscatteringColorCubemapRotation
177   Записывает в OutParameters.FogInscatteringTextureParameters значение (FVector3f)View.FogInscatteringTextureParameters
178   Записывает в OutParameters.InscatteringLightDirection значение (FVector3f)View.InscatteringLightDirection
179   Записывает в OutParameters.InscatteringLightDirection.W значение View.bUseDirectionalInscattering ? FMath::Max(0.f, View.DirectionalInscatteringStartDistance) : -1.f
180   Записывает в OutParameters.DirectionalInscatteringColor значение FVector4f(FVector3f(View.DirectionalInscatteringColor), FMath::Clamp(View.DirectionalInscatteringExponent, 0.000001f, 1000.0f))
181   Записывает в OutParameters.FogInscatteringColorCubemap значение SkyLightTextureResource
182   Записывает в OutParameters.FogInscatteringColorSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
183   Записывает в OutParameters.EndDistance значение View.FogEndDistance
188 Если (View.VolumetricFogResources.IntegratedLightScatteringTexture)
190   Записывает в OutParameters.IntegratedLightScattering значение View.VolumetricFogResources.IntegratedLightScatteringTexture
191   Записывает в OutParameters.ApplyVolumetricFog значение 1.0f
193 Иначе
195   Объявляет — const FRDGSystemTextures& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
196   Записывает в OutParameters.IntegratedLightScattering значение SystemTextures.VolumetricBlackAlphaOne
197   Записывает в OutParameters.ApplyVolumetricFog значение 0.0f
199 Записывает в OutParameters.IntegratedLightScatteringSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
200 Записывает в OutParameters.VolumetricFogStartDistance значение View.VolumetricFogStartDistance
201 Записывает в OutParameters.VolumetricFogNearFadeInDistanceInv значение View.VolumetricFogNearFadeInDistanceInv
202 Записывает в OutParameters.VolumetricFogPhaseG значение View.VolumetricFogPhaseG
203 Записывает в OutParameters.VolumetricFogAlbedo значение View.VolumetricFogAlbedo
206 Записывает в OutParameters.EnableFSSS значение 0.0f
207 Записывает в OutParameters.FSSSSceneColorScatteringAmountScale значение 0.0f
208 Записывает в OutParameters.FSSSSceneColorScatteringAmountPower значение 1.0f
209 Записывает в OutParameters.FSSSSpreadScale значение 0.0f
210 Записывает в OutParameters.FSSSBlurControl значение 0.0f
211 Если (Scene && Scene->HasAnyExponentialHeightFog())
213   Объявляет — const FExponentialHeightFogSceneInfo& HFog = Scene->ExponentialFogs[0];
214   Записывает в OutParameters.EnableFSSS значение !HFog.bEnableFSSS ? 0.0f : 1.0f
215   Записывает в OutParameters.FSSSSceneColorScatteringAmountScale значение !HFog.bEnableFSSS ? 0.0f : HFog.FSSSSceneColorScatteringAmountScale
216   Записывает в OutParameters.FSSSSceneColorScatteringAmountPower значение !HFog.bEnableFSSS ? 1.0f : HFog.FSSSSceneColorScatteringAmountPower
217   Записывает в OutParameters.FSSSSpreadScale значение !HFog.bEnableFSSS ? 0.0f : HFog.FSSSSpreadScale
218   Записывает в OutParameters.FSSSBlurControl значение !HFog.bEnableFSSS ? 0.0f : HFog.FSSSBlurControl
```

<a id="sym-1529478"></a>

## CreateFogUniformBuffer

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 222 · function

```
TRDGUniformBufferRef<FFogUniformParameters> CreateFogUniformBuffer(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

AST · строки 222–227

```
224 Объявляет — auto* FogStruct = GraphBuilder.AllocParameters<FFogUniformParameters>();
225 Вызывает SetupFogUniformParameters(GraphBuilder, View, *FogStruct)
226 Возвращает GraphBuilder.CreateUniformBuffer(FogStruct)
```

<a id="sym-1529479"></a>

## FHeightFogVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 232 · prototype

```
FHeightFogVS::DECLARE_GLOBAL_SHADER(FHeightFogVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529480"></a>

## FHeightFogVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 233 · prototype

```
FHeightFogVS::SHADER_USE_PARAMETER_STRUCT(FHeightFogVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529481"></a>

## FHeightFogVS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 236 · function

```
FParameters, FHeightFogVS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,ViewUniformBuffer)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 236–242

```
241 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1529482"></a>

## FExponentialHeightFogPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 278 · prototype

```
FExponentialHeightFogPS::DECLARE_GLOBAL_SHADER(FExponentialHeightFogPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529483"></a>

## FExponentialHeightFogPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 279 · prototype

```
FExponentialHeightFogPS::SHADER_USE_PARAMETER_STRUCT(FExponentialHeightFogPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529484"></a>

## FExponentialHeightFogPS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 284 · function

```
FParameters, FExponentialHeightFogPS::SHADER_PARAMETER_STRUCT_INCLUDE(FExpFogCommonParameters,FogCommon)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 284–290

```
289 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1529485"></a>

## FRenderSeparateCompositionTexturesCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 298 · prototype

```
FRenderSeparateCompositionTexturesCS::DECLARE_GLOBAL_SHADER(FRenderSeparateCompositionTexturesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529486"></a>

## FRenderSeparateCompositionTexturesCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 299 · prototype

```
FRenderSeparateCompositionTexturesCS::SHADER_USE_PARAMETER_STRUCT(FRenderSeparateCompositionTexturesCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529487"></a>

## FRenderSeparateCompositionTexturesCS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 304 · prototype

```
FParameters, FRenderSeparateCompositionTexturesCS::SHADER_PARAMETER_STRUCT_INCLUDE(FExpFogCommonParameters,FogCommon)
```

[Одноимённые определения макроса](macros.md#macro-1789)

<a id="sym-1529488"></a>

## FRenderSeparateCompositionTexturesCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 318 · function

```
bool FRenderSeparateCompositionTexturesCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1529489"></a>

## FRenderSeparateCompositionTexturesCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 323 · function

```
void FRenderSeparateCompositionTexturesCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 323–327

```
325 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
326 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-1529490"></a>

## FFogVertexDeclaration::~FFogVertexDeclaration

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 339 · function

```
FFogVertexDeclaration::~FFogVertexDeclaration()
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-1529491"></a>

## FFogVertexDeclaration::InitRHI

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 341 · function

```
void FFogVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 341–346

```
343 Объявляет — FVertexDeclarationElementList Elements;
344 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float2, 0, sizeof(FVector2f)))
345 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1529492"></a>

## FFogVertexDeclaration::ReleaseRHI

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 348 · function

```
void FFogVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1529493"></a>

## FSceneRenderer::InitFogConstants

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 357 · function

```
void FSceneRenderer::InitFogConstants()
```

AST · строки 357–457

```
359 Объявляет — const bool bExpFogMatchesVolumetricFog = DoesProjectSupportExpFogMatchesVolumetricFog();
361 Цикл — for(int32 ViewIndex = 0;ViewIndex < Views.Num();ViewIndex++)
363   Объявляет — FViewInfo& View = Views[ViewIndex];
366   Если (ShouldRenderFog(*View.Family))
368     Если (Scene->ExponentialFogs.Num() > 0)
370       Объявляет — const FExponentialHeightFogSceneInfo& FogInfo = Scene->ExponentialFogs[0];
371       Объявляет — float CollapsedFogParameter[FExponentialHeightFogSceneInfo::NumFogs];
372       Объявляет — float MaxObserverHeightDifference = 65536.0f;
373       Объявляет — float MaxObserverHeight = FLT_MAX;
374       Объявляет — const bool bSimpleFog = PlatformUsesBasicFogFeatures(View.GetShaderPlatform());
376       Объявляет — const bool bUsingOrthoHeightAdjustment = !View.IsPerspectiveProjection() && CVarOrthoFogHeightAdjustment.GetValueOnRenderThread();
377       Если (bUsingOrthoHeightAdjustment)
379         Объявляет — FVector ViewForward = View.ViewMatrices.GetWorldToView().GetColumn(2);
380         Записывает в MaxObserverHeightDifference значение FMath::Max(View.ViewMatrices.GetViewOrigin().Z, View.ViewMatrices.GetCameraToViewTarget().Length() * FMath::Abs(ViewForward.Z))
383       Цикл — for (int i = 0; i < FExponentialHeightFogSceneInfo::NumFogs; i++)
386         Если (FogInfo.FogData[i].Density > 0.0f)
388           Записывает в MaxObserverHeight значение FMath::Min(MaxObserverHeight, FogInfo.FogData[i].Height + MaxObserverHeightDifference)
393       Объявляет — const float ObserverHeight = bUsingOrthoHeightAdjustment ? MaxObserverHeight : FMath::Min<float>(View.ViewMatrices.GetViewOrigin().Z, MaxObserverHeight);
395       Цикл — for (int i = 0; i < FExponentialHeightFogSceneInfo::NumFogs; i++)
397         Объявляет — const float CollapsedFogParameterPower = FMath::Clamp( -FogInfo.FogData[i].HeightFalloff * (ObserverHeight - FogInfo.FogData[i].Height), -126.f + 1.f, // min and max exponent values for IEEE floating points (http://en.wikipedia.org/wiki/IEEE_floating_point) +127.f - 1.f );
403         Записывает в CollapsedFogParameter[i] значение FogInfo.FogData[i].Density * FMath::Pow(2.0f, CollapsedFogParameterPower)
406       Записывает в View.ExponentialFogParameters значение FVector4f(CollapsedFogParameter[0], FogInfo.FogData[0].HeightFalloff, MaxObserverHeight, FogInfo.StartDistance)
407       Если (!bSimpleFog)
409         Записывает в View.ExponentialFogParameters2 значение FVector4f(CollapsedFogParameter[1], FogInfo.FogData[1].HeightFalloff, FogInfo.FogData[1].Density, FogInfo.FogData[1].Height)
411       Записывает в View.ExponentialFogColor значение FVector3f(FogInfo.FogColor.R, FogInfo.FogColor.G, FogInfo.FogColor.B)
412       Записывает в View.FogMaxOpacity значение FogInfo.FogMaxOpacity
413       Записывает в View.ExponentialFogParameters3 значение FVector4f(FogInfo.FogData[0].Density, FogInfo.FogData[0].Height, FogInfo.InscatteringColorCubemap ? 1.0f : 0.0f, FogInfo.FogCutoffDistance)
414       Записывает в View.SinCosInscatteringColorCubemapRotation значение FVector2f(FMath::Sin(FogInfo.InscatteringColorCubemapAngle), FMath::Cos(FogInfo.InscatteringColorCubemapAngle))
415       Записывает в View.FogInscatteringColorCubemap значение FogInfo.InscatteringColorCubemap
416       Объявляет — const float InvRange = 1.0f / FMath::Max(FogInfo.FullyDirectionalInscatteringColorDistance - FogInfo.NonDirectionalInscatteringColorDistance, .00001f);
417       Объявляет — float NumMips = 1.0f;
419       Записывает в View.FogEndDistance значение FogInfo.EndDistance
420       Записывает в View.SkyAtmosphereAmbientContributionColorScale значение FogInfo.SkyAtmosphereAmbientContributionColorScale
422       Если (FogInfo.InscatteringColorCubemap)
424         Записывает в NumMips значение FogInfo.InscatteringColorCubemap->GetNumMips()
427       Записывает в View.FogInscatteringTextureParameters значение FVector(InvRange, -FogInfo.NonDirectionalInscatteringColorDistance * InvRange, NumMips)
429       Записывает в View.DirectionalInscatteringExponent значение FogInfo.DirectionalInscatteringExponent
430       Записывает в View.DirectionalInscatteringStartDistance значение FogInfo.DirectionalInscatteringStartDistance
431       Записывает в View.InscatteringLightDirection значение FVector(0)
432       Объявляет — FLightSceneInfo* SunLight = Scene->AtmosphereLights[0] ? Scene->AtmosphereLights[0] : Scene->SimpleDirectionalLight;
433       Если (SunLight)
435         Записывает в View.InscatteringLightDirection значение -SunLight->Proxy->GetDirection()
436         Записывает в View.DirectionalInscatteringColor значение FogInfo.DirectionalInscatteringColor * SunLight->Proxy->GetColor().GetLuminance()
438       Записывает в View.bUseDirectionalInscattering значение !bSimpleFog && SunLight != nullptr
439       Записывает в View.bEnableVolumetricFog значение FogInfo.bEnableVolumetricFog
440       Записывает в View.VolumetricFogStartDistance значение FogInfo.VolumetricFogStartDistance
441       Записывает в View.VolumetricFogNearFadeInDistanceInv значение FogInfo.VolumetricFogNearFadeInDistance > 0.0f ? (1.0f / FogInfo.VolumetricFogNearFadeInDistance) : 100000000.0f
442       Записывает в View.VolumetricFogPhaseG значение FogInfo.VolumetricFogScatteringDistribution
444       Записывает в View.VolumetricFogAlbedo значение FVector3f::Zero()
445       Если (bExpFogMatchesVolumetricFog)
448         Записывает в View.DirectionalInscatteringStartDistance значение 0.0f
449         Записывает в View.DirectionalInscatteringExponent значение 1.0f
450         Записывает в View.ExponentialFogColor значение FVector3f(FogInfo.VolumetricFogEmissive)
451         Записывает в View.VolumetricFogAlbedo значение FVector3f(FogInfo.VolumetricFogAlbedo)
452         Записывает в View.DirectionalInscatteringColor значение FLinearColor::Black
```

<a id="sym-1529494"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 460 · function

```
FFogPassParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FHeightFogVS::FParameters,VS)
```

Границы Ctags · строки 460–495

```
475 Объявляет — extern int32 GVolumetricFogGridPixelSize;
477 Записывает в OutFogCommon.ViewUniformBuffer значение GetShaderBinding(View.ViewUniformBuffer)
478 Записывает в OutFogCommon.FogUniformBuffer значение FogUniformBuffer
479 Записывает в OutFogCommon.LFV значение View.LocalFogVolumeViewData.UniformParametersStruct
480 Записывает в OutFogCommon.OcclusionTexture значение LightShaftOcclusionTexture != nullptr ? LightShaftOcclusionTexture : GSystemTextures.GetWhiteDummy(GraphBuilder)
481 Записывает в OutFogCommon.OcclusionSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
482 Записывает в OutFogCommon.WaterDepthTexture значение GSystemTextures.GetDepthDummy(GraphBuilder)
483 Записывает в OutFogCommon.WaterDepthSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
484 Записывает в OutFogCommon.OcclusionTextureMinMaxUV значение FVector4f(LightShaftParameters.UVViewportBilinearMin, LightShaftParameters.UVViewportBilinearMax)
485 Записывает в OutFogCommon.WaterDepthTextureMinMaxUV значение FVector4f::Zero()
486 Записывает в OutFogCommon.UpsampleJitterMultiplier значение CVarUpsampleJitterMultiplier.GetValueOnRenderThread() * GVolumetricFogGridPixelSize
487 Записывает в OutFogCommon.bOnlyOnRenderedOpaque значение View.bFogOnlyOnRenderedOpaque
488 Записывает в OutFogCommon.bUseWaterDepthTexture значение false
489 Записывает в OutFogCommon.bPropagateAlpha значение IsPostProcessingWithAlphaChannelSupported()
491 Записывает в OutFogCommon.SrcCloudDepthTexture значение GSystemTextures.GetWhiteDummy(GraphBuilder)
492 Записывает в OutFogCommon.SrcCloudDepthSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
493 Записывает в OutFogCommon.SrcCloudViewTexture значение GSystemTextures.GetWhiteDummy(GraphBuilder)
494 Записывает в OutFogCommon.SrcCloudViewSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
```

<a id="sym-1529495"></a>

## CreateDefaultFogPassParameters

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 497 · function

```
FFogPassParameters * CreateDefaultFogPassParameters(FRDGBuilder & GraphBuilder,const FViewInfo & View,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTexturesUniformbuffer,TRDGUniformBufferRef<FFogUniformParameters> & FogUniformBuffer,FRDGTextureRef LightShaftOcclusionTexture,const FScreenPassTextureViewportParameters & LightShaftParameters)
```

AST · строки 497–518

```
505 Объявляет — FFogPassParameters* PassParameters = GraphBuilder.AllocParameters<FFogPassParameters>();
506 Записывает в PassParameters->SceneTextures значение SceneTexturesUniformbuffer
507 Записывает в PassParameters->VS.ViewUniformBuffer значение GetShaderBinding(View.ViewUniformBuffer)
509 Вызывает CreateDefaultCommonFogPassParameters( GraphBuilder, View, FogUniformBuffer, LightShaftOcclusionTexture, LightShaftParameters, PassParameters->PS.FogCommon)
517 Возвращает PassParameters
```

<a id="sym-1529496"></a>

## ShouldRenderFogForView

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 520 · function

```
bool ShouldRenderFogForView(const FScene * Scene,const FViewInfo & View)
```

AST · строки 520–531

```
524 Объявляет — const bool bViewIsReflectionCapture = View.bIsReflectionCapture;
525 Объявляет — bool bFogRendersInReflectionCapture = true;
526 Если (Scene && Scene->HasAnyExponentialHeightFog())
528   Записывает в bFogRendersInReflectionCapture значение Scene->ExponentialFogs[0].bVisibleInReflectionCaptures
530 Возвращает !bViewIsReflectionCapture || bFogRendersInReflectionCapture
```

<a id="sym-1529497"></a>

## RenderViewFog

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 533 · function

```
void RenderViewFog(FRHICommandList & RHICmdList,const FViewInfo & View,FIntRect ViewRect,FFogPassParameters * PassParameters,bool bShouldRenderVolumetricFog,bool bFogComposeLocalFogVolumes,bool bSampleFogOnClouds=false,bool bEnableBlending=true)
```

AST · строки 533–635

```
543 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
544 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
545 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
547 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
548 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
549 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
551 Если (bEnableBlending)
553   Объявляет — const bool bSupportsAlpha = IsPostProcessingWithAlphaChannelSupported();
554   Если (bSupportsAlpha)
557     Если (IsExponentialFogHoldout(View.CachedViewUniformShaderParameters->EnvironmentComponentsFlags) && View.CachedViewUniformShaderParameters->bPrimitiveAlphaHoldoutEnabled)
561       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI()
563     Иначе
566       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_InverseSourceAlpha>::GetRHI()
569   Иначе
572     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB, BO_Add, BF_One, BF_SourceAlpha>::GetRHI()
575 Иначе
577   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
580 Объявляет — TShaderMapRef<FHeightFogVS> VertexShader(View.ShaderMap);
581 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFogVertexDeclaration.VertexDeclarationRHI
582 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
584 Объявляет — const bool bUseFogInscatteringColorCubemap = View.FogInscatteringColorCubemap != nullptr && !IsSkyLightCaptureAffectsHeightFogTextureEnabled(View);
585 Объявляет — FExponentialHeightFogPS::FPermutationDomain PsPermutationVector;
586 Вызывает PsPermutationVector.Set<FSupportFogInScatteringTexture>(bUseFogInscatteringColorCubemap)
587 Вызывает PsPermutationVector.Set<FSupportFogDirectionalLightInScattering>(!bUseFogInscatteringColorCubemap && View.bUseDirectionalInscattering)
588 Вызывает PsPermutationVector.Set<FSupportVolumetricFog>(bShouldRenderVolumetricFog)
589 Вызывает PsPermutationVector.Set<FSupportLocalFogVolume>(bFogComposeLocalFogVolumes)
590 Вызывает PsPermutationVector.Set<FSampleFogOnClouds>(bSampleFogOnClouds)
593 Объявляет — int VolumetricFogFilteringQuality = View.CachedViewUniformShaderParameters->RenderingReflectionCaptureMask == 0.0f ? CVarVolumetricFogFilteringQuality.GetValueOnAnyThread() : 0;
594 Вызывает PsPermutationVector.Set<FVolumetricFogFilteringQuality>(FMath::Clamp(VolumetricFogFilteringQuality, 0, 2))
596 Объявляет — TShaderMapRef<FExponentialHeightFogPS> PixelShader(View.ShaderMap, PsPermutationVector);
597 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
600 Записывает в GraphicsPSOInit.bDepthBounds значение GSupportsDepthBoundsTest && CVarFogUseDepthBounds.GetValueOnAnyThread() && !bSampleFogOnClouds
601 Если (GraphicsPSOInit.bDepthBounds)
603   Объявляет — float FogStartDistance = GetViewFogCommonStartDistance(View, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes);
614   Объявляет — FMatrix InvProjectionMatrix = View.ViewMatrices.GetClipToView();
615   Объявляет — FVector ViewSpaceCorner = InvProjectionMatrix.TransformFVector4(FVector4(1, 1, 1, 1));
616   Объявляет — float Ratio = ViewSpaceCorner.Z / ViewSpaceCorner.Size();
617   Объявляет — FVector ViewSpaceStartFogPoint(0.0f, 0.0f, FogStartDistance * Ratio);
618   Объявляет — FVector4f ClipSpaceMaxDistance = (FVector4f)View.ViewMatrices.GetViewToClip().TransformPosition(ViewSpaceStartFogPoint);
619   Объявляет — float FogClipSpaceZ = ClipSpaceMaxDistance.Z / ClipSpaceMaxDistance.W;
620   Записывает в FogClipSpaceZ значение FMath::Clamp(FogClipSpaceZ, 0.f, 1.f)
621   Вызывает RHICmdList.SetDepthBounds(0.0f, FogClipSpaceZ)
624 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
626 Вызывает ClearUnusedGraphResources(VertexShader, &PassParameters->VS)
627 Вызывает ClearUnusedGraphResources(PixelShader, &PassParameters->PS)
629 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
630 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
633 Вызывает RHICmdList.SetStreamSource(0, GScreenSpaceVertexBuffer.VertexBufferRHI, 0)
634 Вызывает RHICmdList.DrawIndexedPrimitive(GTwoTrianglesIndexBuffer.IndexBufferRHI, 0, 0, 4, 0, 2, 1)
```

<a id="sym-1529498"></a>

## RenderFogOnClouds

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 637 · function

```
void RenderFogOnClouds(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,FRDGTextureRef SrcCloudDepth,FRDGTextureRef SrcCloudView,FRDGTextureRef DstCloudView,const bool bShouldRenderVolumetricFog,const bool bUseVolumetricRenderTarget)
```

AST · строки 637–686

```
647 Если (Scene->ExponentialFogs.Num() > 0 && ShouldRenderFogForView(Scene, View))
649   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, Fog, "ExponentialHeightFog on Clouds")
650   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
652   Объявляет — TRDGUniformBufferRef<FFogUniformParameters> FogUniformBuffer = CreateFogUniformBuffer(GraphBuilder, View);
655   Объявляет — const FScreenPassTextureViewportParameters LightShaftParameters;
657   Объявляет — const bool bFogComposeLocalFogVolumes = false;
659   Объявляет — FFogPassParameters* PassParameters = CreateDefaultFogPassParameters( GraphBuilder, View, CreateSceneTextureUniformBuffer(GraphBuilder,View, ESceneTextureSetupMode::None), FogUniformBuffer, nullptr /*LightShaftOcclusionTexture*/, LightShaftParameters);
665   Записывает в PassParameters->VS.ViewUniformBuffer значение GetShaderBinding(bUseVolumetricRenderTarget ? View.VolumetricRenderTargetViewUniformBuffer : View.ViewUniformBuffer)
666   Записывает в PassParameters->PS.FogCommon.ViewUniformBuffer значение GetShaderBinding(bUseVolumetricRenderTarget ? View.VolumetricRenderTargetViewUniformBuffer : View.ViewUniformBuffer)
667   Записывает в PassParameters->PS.FogCommon.bOnlyOnRenderedOpaque значение false
669   Записывает в PassParameters->PS.FogCommon.SrcCloudDepthTexture значение SrcCloudDepth
670   Записывает в PassParameters->PS.FogCommon.SrcCloudViewTexture значение SrcCloudView
672   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(DstCloudView, ERenderTargetLoadAction::ENoAction)
676   Объявляет — const bool bEnableBlending = !bUseVolumetricRenderTarget;
678   Объявляет — FIntRect ViewRect(0, 0, SrcCloudView->Desc.Extent.X, SrcCloudView->Desc.Extent.Y);
679   Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("Fog"), PassParameters, ERDGPassFlags::Raster, [&View, ViewRect, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes, bEnableBlending](FRDGAsyncTask, FRHICommandList& RHICmdList) { const bool bSampleFogOnClouds = true; RenderViewFog(RHICmdList, View, ViewRect, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes, bSampleFogOnClouds, bEnableBlending); })
```

<a id="sym-1529499"></a>

## RenderFogOnClouds::__anone3338c330102

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 681 · function

```
RenderFogOnClouds::__anone3338c330102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 681–684

```
680 Захват лямбды — [&View, ViewRect, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes, bEnableBlending]
682 Объявляет — const bool bSampleFogOnClouds = true;
683 Вызывает RenderViewFog(RHICmdList, View, ViewRect, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes, bSampleFogOnClouds, bEnableBlending)
```

<a id="sym-1529500"></a>

## FDeferredShadingSceneRenderer::RenderFog

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 688 · function

```
void FDeferredShadingSceneRenderer::RenderFog(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef LightShaftOcclusionTexture,bool bFogComposeLocalFogVolumes)
```

AST · строки 688–730

```
694 Если (ShouldRenderDeferredFog(Scene))
696   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, Fog, "ExponentialHeightFog")
698   Объявляет — const bool bShouldRenderVolumetricFog = ShouldRenderVolumetricFog();
700   Цикл — for(int32 ViewIndex = 0;ViewIndex < Views.Num();ViewIndex++)
702     Объявляет — const FViewInfo& View = Views[ViewIndex];
704     Объявляет — const bool bShouldRenderFogForView = ShouldRenderFogForView(Scene, View);
705     Если (!bShouldRenderFogForView)
707       Переходит к следующей итерации — continue;
710     Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, bShouldRenderFogForView && Views.Num() > 1, "View%d", ViewIndex)
711     Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
713     Объявляет — TRDGUniformBufferRef<FFogUniformParameters> FogUniformBuffer = CreateFogUniformBuffer(GraphBuilder, View);
715     Объявляет — const FScreenPassTextureViewport SceneViewport(SceneTextures.Config.Extent, View.ViewRect);
716     Объявляет — const FScreenPassTextureViewport OutputViewport(GetDownscaledViewport(SceneViewport, GetLightShaftDownsampleFactor()));
717     Объявляет — const FScreenPassTextureViewportParameters LightShaftParameters = GetScreenPassTextureViewportParameters(OutputViewport);
719     Объявляет — FFogPassParameters* PassParameters = CreateDefaultFogPassParameters(GraphBuilder, View, SceneTextures.UniformBuffer, FogUniformBuffer, LightShaftOcclusionTexture, LightShaftParameters);
720     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneTextures.Color.Target, ERenderTargetLoadAction::ELoad)
721     Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneTextures.Depth.Target, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite)
723     Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("Fog"), PassParameters, ERDGPassFlags::Raster, [this, &View, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes](FRDGAsyncTask, FRHICommandList& RHICmdList) { RenderViewFog(RHICmdList, View, View.ViewRect, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes); })
```

<a id="sym-1529501"></a>

## FDeferredShadingSceneRenderer::RenderFog::__anone3338c330202

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 725 · function

```
FDeferredShadingSceneRenderer::RenderFog::__anone3338c330202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 725–727

```
724 Захват лямбды — [this, &View, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes]
726 Вызывает RenderViewFog(RHICmdList, View, View.ViewRect, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes)
```

<a id="sym-1529502"></a>

## FDeferredShadingSceneRenderer::RenderFogSeparateCompositionTextures

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 732 · function

```
void FDeferredShadingSceneRenderer::RenderFogSeparateCompositionTextures(FRDGBuilder & GraphBuilder,FSceneTextures & SceneTextures,TArray<FFogSeparateCompositionViewResources> & FogSeparateCompositionViewResources,FRDGTextureRef LightShaftOcclusionTexture,bool bFogComposeLocalFogVolumes,const bool bRenderSkyAtmosphereInLayer)
```

AST · строки 732–822

```
740 Если (ShouldRenderDeferredFog(Scene))
742   Вызывает check(bFogComposeLocalFogVolumes == true)
743   Вызывает check(SceneTextures.DitheredHalfResDepth)
745   Объявляет — const bool bShouldRenderVolumetricFog = ShouldRenderVolumetricFog();
746   Объявляет — const bool bSceneRequestsFSSS = SceneRequestsFSSS(Scene);
748   Цикл — for(int32 ViewIndex = 0;ViewIndex < Views.Num();ViewIndex++)
750     Объявляет — const FViewInfo& View = Views[ViewIndex];
752     Объявляет — const bool bShouldRenderFogForView = ShouldRenderFogForView(Scene, View);
753     Если (!bShouldRenderFogForView)
755       Переходит к следующей итерации — continue;
758     Объявляет — FFogSeparateCompositionViewResources& FogSeparateCompositionViewResourcesIt = FogSeparateCompositionViewResources[ViewIndex];
759     Вызывает FogSeparateCompositionAllocateResources(GraphBuilder, FogSeparateCompositionViewResourcesIt, View, Scene)
760     Объявляет — const FIntPoint FogViewExtent = FogSeparateCompositionViewResourcesIt.ViewRect.Size();
762     Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, bShouldRenderFogForView && Views.Num() > 1, "View%d - %dx%d", ViewIndex, FogViewExtent.X, FogViewExtent.Y)
763     Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
766     Объявляет — TRDGUniformBufferRef<FFogUniformParameters> FogUniformBuffer = CreateFogUniformBuffer(GraphBuilder, View);
768     Объявляет — const FScreenPassTextureViewport SceneViewport(SceneTextures.Config.Extent, View.ViewRect);
769     Объявляет — const FScreenPassTextureViewport OutputViewport(GetDownscaledViewport(SceneViewport, GetLightShaftDownsampleFactor()));
770     Объявляет — const FScreenPassTextureViewportParameters LightShaftParameters = GetScreenPassTextureViewportParameters(OutputViewport);
772     Объявляет — FRenderSeparateCompositionTexturesCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FRenderSeparateCompositionTexturesCS::FParameters>();
774     Вызывает CreateDefaultCommonFogPassParameters( GraphBuilder, View, FogUniformBuffer, LightShaftOcclusionTexture, LightShaftParameters, PassParameters->FogCommon)
782     Записывает в PassParameters->FogSeparateCompositionDepth значение FogSeparateCompositionViewResourcesIt.ResolutionDivider == 2 ? SceneTextures.DitheredHalfResDepth : SceneTextures.Depth.Resolve
783     Записывает в PassParameters->FogTexture0UAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(FogSeparateCompositionViewResourcesIt.FogSeparateCompositionTexture0))
784     Записывает в PassParameters->FogTexture1UAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(FogSeparateCompositionViewResourcesIt.FogSeparateCompositionTexture1))
785     Записывает в PassParameters->InputSceneColorTexture значение SceneTextures.Color.Target
786     Записывает в PassParameters->InputSceneColorTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
787     Записывает в PassParameters->FogSeparateCompositionViewResolution значение FVector2f(FogViewExtent.X, FogViewExtent.Y)
788     Записывает в PassParameters->FogSeparateCompositionViewRectMin значение FVector2f(FogSeparateCompositionViewResourcesIt.ViewRect.Min.X, FogSeparateCompositionViewResourcesIt.ViewRect.Min.Y)
789     Записывает в PassParameters->FogSeparateCompositionResolutionDivider значение float(FogSeparateCompositionViewResourcesIt.ResolutionDivider)
790     Объявляет — FIntVector NumGroups = FIntVector::DivideAndRoundUp(FIntVector(FogViewExtent.X, FogViewExtent.Y, 1), FIntVector(FRenderSeparateCompositionTexturesCS::ThreadGroupSize, FRenderSeparateCompositionTexturesCS::ThreadGroupSize, 1));
792     Операция — using FPermutationDomain = TShaderPermutationDomain<FSupportFogInScatteringTexture, FVolumetricFogFilteringQuality, FSupportFogDirectionalLightInScattering, FSupportVolumetricFog, FSupportLocalFogVolume, FSampleSkyAtmosphereOnOpaque>;
794     Объявляет — const bool bUseFogInscatteringColorCubemap = View.FogInscatteringColorCubemap != nullptr;
795     Объявляет — FRenderSeparateCompositionTexturesCS::FPermutationDomain PermutationVector;
796     Вызывает PermutationVector.Set<FSupportFogInScatteringTexture>(bUseFogInscatteringColorCubemap)
798     Объявляет — int VolumetricFogFilteringQuality = View.CachedViewUniformShaderParameters->RenderingReflectionCaptureMask == 0.0f ? CVarVolumetricFogFilteringQuality.GetValueOnAnyThread() : 0;
799     Вызывает PermutationVector.Set<FVolumetricFogFilteringQuality>(FMath::Clamp(VolumetricFogFilteringQuality, 0, 2))
801     Вызывает PermutationVector.Set<FSupportFogDirectionalLightInScattering>(!bUseFogInscatteringColorCubemap && View.bUseDirectionalInscattering)
802     Вызывает PermutationVector.Set<FSupportVolumetricFog>(bShouldRenderVolumetricFog)
803     Вызывает PermutationVector.Set<FSupportLocalFogVolume>(bFogComposeLocalFogVolumes)
804     Вызывает PermutationVector.Set<FSampleSkyAtmosphereOnOpaque>(bRenderSkyAtmosphereInLayer)
805     Объявляет — TShaderMapRef<FRenderSeparateCompositionTexturesCS> ComputeShader(GetGlobalShaderMap(FeatureLevel), PermutationVector);
807     Объявляет — ERDGPassFlags PassFlag = ERDGPassFlags::Compute;
810     Вызывает ClearUnusedGraphResources(ComputeShader, PassParameters)
811     Вызывает GraphBuilder.AddPass( Forward<FRDGEventName>(RDG_EVENT_NAME("Fog::RenderSeparateCompositionTextures")), PassParameters, PassFlag, [PassParameters, ComputeShader, NumGroups](FRDGAsyncTask, FRHICommandList& RHICmdList) { FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *PassParameters, NumGroups); })
```

<a id="sym-1529503"></a>

## FDeferredShadingSceneRenderer::RenderFogSeparateCompositionTextures::__anone3338c330302

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 816 · function

```
FDeferredShadingSceneRenderer::RenderFogSeparateCompositionTextures::__anone3338c330302(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 816–818

```
815 Захват лямбды — [PassParameters, ComputeShader, NumGroups]
817 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *PassParameters, NumGroups)
```

<a id="sym-1529504"></a>

## FDeferredShadingSceneRenderer::RenderFogScreenSpaceScatteringMipChain

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 824 · function

```
void FDeferredShadingSceneRenderer::RenderFogScreenSpaceScatteringMipChain(FRDGBuilder & GraphBuilder,FSceneTextures & SceneTextures,TArray<FFogSeparateCompositionViewResources> & FogSeparateCompositionViewResources)
```

AST · строки 824–892

```
829 Если (ShouldRenderDeferredFog(Scene))
831   Объявляет — const bool bShouldRenderVolumetricFog = ShouldRenderVolumetricFog();
832   Объявляет — const bool bSceneRequestsFSSS = SceneRequestsFSSS(Scene);
834   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
836     Объявляет — const FViewInfo& View = Views[ViewIndex];
838     Объявляет — const bool bShouldRenderFogForView = ShouldRenderFogForView(Scene, View);
839     Если (!bShouldRenderFogForView)
841       Переходит к следующей итерации — continue;
844     Объявляет — FFogSeparateCompositionViewResources& FogSeparateCompositionViewResourcesIt = FogSeparateCompositionViewResources[ViewIndex];
846     Объявляет — bool bMip1HasBeenGenerated = false;
847     Если (bSceneRequestsFSSS && FogSeparateCompositionViewResourcesIt.FogSeparateCompositionTexture0 && View.ViewState && CVarFogScreenSpaceScatteringTAA.GetValueOnRenderThread() > 0)
849       Объявляет — FTAAPassParameters TAASettings(View);
850       Записывает в TAASettings.SceneDepthTexture значение SceneTextures.Depth.Resolve
853       Записывает в TAASettings.SceneVelocityTexture значение GraphBuilder.RegisterExternalTexture(GSystemTextures.BlackDummy)
854       Записывает в TAASettings.Pass значение ETAAPassConfig::Main
855       Записывает в TAASettings.SceneColorInput значение FogSeparateCompositionViewResourcesIt.FogSeparateCompositionTexture0
856       Записывает в TAASettings.Quality значение ETAAQuality::Low
857       Записывает в TAASettings.bOutputRenderTargetable значение true
858       Записывает в TAASettings.bDownsample значение true
859       Записывает в TAASettings.DownsampleRenderTarget значение FogSeparateCompositionViewResourcesIt.FogSeparateCompositionTexture0
860       Записывает в TAASettings.DownsampleRenderTargetMipLevel значение 1
861       Записывает в TAASettings.CoCBilateralFilterStrength значение 0.0f
864       Записывает в TAASettings.InputViewRect значение View.ViewRect - View.ViewRect.Min
865       Записывает в TAASettings.OutputViewRect значение View.ViewRect - View.ViewRect.Min
867       Объявляет — FTAAOutputs TAAOutputs = AddTemporalAAPass( GraphBuilder, View, TAASettings, View.PrevViewInfo.FSSSHistory, &View.ViewState->PrevFrameViewInfo.FSSSHistory);
874       Записывает в bMip1HasBeenGenerated значение true
878     Если (bSceneRequestsFSSS && FogSeparateCompositionViewResourcesIt.FogSeparateCompositionTexture0)
881       Объявляет — const FExponentialHeightFogSceneInfo& HFog = Scene->ExponentialFogs[0];
882       Объявляет — FFogSSSBlurMipChainParameters BlurMipChainParameters;
883       Записывает в BlurMipChainParameters.TextureWithMipChain значение FogSeparateCompositionViewResourcesIt.FogSeparateCompositionTexture0
884       Записывает в BlurMipChainParameters.UpsampleBlurFactor значение HFog.FSSSBlurControl
885       Записывает в BlurMipChainParameters.GaussianBlurScale значение View.CachedViewUniformShaderParameters->ViewResolutionFraction
886       Записывает в BlurMipChainParameters.bMip1HasBeenGenerated значение bMip1HasBeenGenerated
888       Записывает в FogSeparateCompositionViewResourcesIt.FogSeparateCompositionTexture0 значение GenerateFSSSBlurMipChain(GraphBuilder, BlurMipChainParameters)
```

<a id="sym-1529505"></a>

## FDeferredShadingSceneRenderer::RenderUnderWaterFog

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 894 · function

```
void FDeferredShadingSceneRenderer::RenderUnderWaterFog(FRDGBuilder & GraphBuilder,const FSceneWithoutWaterTextures & SceneWithoutWaterTextures,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTexturesWithDepth)
```

AST · строки 894–946

```
899 Если (ShouldRenderDeferredFog(Scene))
901   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, Fog, "SLW::ExponentialHeightFog")
903   Объявляет — FRDGTextureRef WaterDepthTexture = SceneWithoutWaterTextures.DepthTexture;
904   Вызывает check(WaterDepthTexture)
906   Объявляет — const bool bShouldRenderVolumetricFog = ShouldRenderVolumetricFog();
908   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
910     Объявляет — const FViewInfo& View = Views[ViewIndex];
912     Объявляет — const bool bShouldRenderFogForView = ShouldRenderFogForView(Scene, View);
913     Если (!bShouldRenderFogForView)
915       Переходит к следующей итерации — continue;
918     Если (View.IsUnderwater() || CVarUnderwaterFogWhenCameraIsAboveWater.GetValueOnRenderThread())
920       Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
921       Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
923       Объявляет — const auto& SceneWithoutWaterView = SceneWithoutWaterTextures.Views[ViewIndex];
925       Объявляет — TRDGUniformBufferRef<FFogUniformParameters> FogUniformBuffer = CreateFogUniformBuffer(GraphBuilder, View);
928       Объявляет — FRDGTextureRef LightShaftOcclusionTexture = nullptr;
929       Объявляет — FScreenPassTextureViewportParameters LightShaftParameters = GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(FIntRect(0, 0, 1, 1)));
931       Объявляет — FFogPassParameters* PassParameters = CreateDefaultFogPassParameters(GraphBuilder, View, SceneTexturesWithDepth, FogUniformBuffer, LightShaftOcclusionTexture, LightShaftParameters);
932       Записывает в PassParameters->PS.FogCommon.WaterDepthTexture значение WaterDepthTexture
933       Записывает в PassParameters->PS.FogCommon.bUseWaterDepthTexture значение true
934       Записывает в PassParameters->PS.FogCommon.WaterDepthTextureMinMaxUV значение SceneWithoutWaterView.MinMaxUV
935       Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneWithoutWaterTextures.ColorTexture, ERenderTargetLoadAction::ELoad)
938       Объявляет — const bool bFogComposeLocalFogVolumes = ShouldRenderLocalFogVolume(Scene, ViewFamily);
939       Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("FogBehindWater"), PassParameters, ERDGPassFlags::Raster, [this, &View, SceneWithoutWaterView, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes](FRDGAsyncTask, FRHICommandList& RHICmdList) { RenderViewFog(RHICmdList, View, SceneWithoutWaterView.ViewRect, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes); })
```

<a id="sym-1529506"></a>

## FDeferredShadingSceneRenderer::RenderUnderWaterFog::__anone3338c330402

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 940 · function

```
FDeferredShadingSceneRenderer::RenderUnderWaterFog::__anone3338c330402(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 940–942

```
939 Захват лямбды — [this, &View, SceneWithoutWaterView, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes]
941 Вызывает RenderViewFog(RHICmdList, View, SceneWithoutWaterView.ViewRect, PassParameters, bShouldRenderVolumetricFog, bFogComposeLocalFogVolumes)
```

<a id="sym-1529507"></a>

## ShouldRenderFog

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 948 · function

```
bool ShouldRenderFog(const FSceneViewFamily & Family)
```

AST · строки 948–958

```
950 Объявляет — const FEngineShowFlags EngineShowFlags = Family.EngineShowFlags;
952 Возвращает EngineShowFlags.Fog && EngineShowFlags.Materials && !Family.UseDebugViewPS() && CVarFog.GetValueOnRenderThread() == 1 && !EngineShowFlags.StationaryLightOverlap && !EngineShowFlags.LightMapDensity
```

<a id="sym-1529508"></a>

## ShouldRenderDeferredFog

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 960 · function

```
bool ShouldRenderDeferredFog(const FScene * Scene)
```

AST · строки 960–965

```
962 Возвращает Scene && Scene->ExponentialFogs.Num() > 0 // Fog must be done in the base pass for MSAA to work && !IsForwardShadingEnabled(Scene->GetShaderPlatform())
```

<a id="sym-1529509"></a>

## GetFogDefaultStartDistance

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 967 · function

```
float GetFogDefaultStartDistance()
```

AST · строки 967–970

```
969 Возвращает 30.0f
```

<a id="sym-1529510"></a>

## GetViewFogCommonStartDistance

Source/Runtime/Renderer/Private/FogRendering.cpp, строка 972 · function

```
float GetViewFogCommonStartDistance(const FViewInfo & View,bool bShouldRenderVolumetricFog,bool bShouldRenderLocalFogVolumes)
```

AST · строки 972–990

```
974 Объявляет — float ExpFogStartDistance = View.ExponentialFogParameters.W;
975 Объявляет — float VolFogStartDistance = bShouldRenderVolumetricFog ? View.VolumetricFogStartDistance : ExpFogStartDistance;
979 Объявляет — float FogCommonStartDistance = FMath::Min(ExpFogStartDistance, VolFogStartDistance);
981 Если (bShouldRenderLocalFogVolumes)
983   Объявляет — const float LocalFogVolumeStartDistance = GetLocalFogVolumeViewStartDistance(View);
984   Записывает в FogCommonStartDistance значение FMath::Min(LocalFogVolumeStartDistance, FogCommonStartDistance)
987 Записывает в FogCommonStartDistance значение FMath::Max(GetFogDefaultStartDistance(), FogCommonStartDistance)
989 Возвращает FogCommonStartDistance
```

<a id="sym-1529511"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Private/FogRendering.h, строка 17 · prototype

```
FFogUniformParameters, SHADER_PARAMETER(FVector4f,ExponentialFogParameters)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1529512"></a>

## CreateFogUniformBuffer

Source/Runtime/Renderer/Private/FogRendering.h, строка 47 · prototype

```
TRDGUniformBufferRef<FFogUniformParameters> CreateFogUniformBuffer(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529478)

<a id="sym-1529513"></a>

## ShouldRenderFog

Source/Runtime/Renderer/Private/FogRendering.h, строка 49 · prototype

```
bool ShouldRenderFog(const FSceneViewFamily & Family)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529507)

<a id="sym-1529514"></a>

## ShouldRenderDeferredFog

Source/Runtime/Renderer/Private/FogRendering.h, строка 50 · prototype

```
bool ShouldRenderDeferredFog(const FScene * Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529508)

<a id="sym-1529515"></a>

## GetViewFogCommonStartDistance

Source/Runtime/Renderer/Private/FogRendering.h, строка 52 · prototype

```
float GetViewFogCommonStartDistance(const FViewInfo & View,bool bShouldRenderVolumetricFog,bool bShouldRenderLocalFogVolumes)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529510)

<a id="sym-1529516"></a>

## GetFogDefaultStartDistance

Source/Runtime/Renderer/Private/FogRendering.h, строка 53 · prototype

```
float GetFogDefaultStartDistance()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529509)

<a id="sym-1529517"></a>

## RenderFogOnClouds

Source/Runtime/Renderer/Private/FogRendering.h, строка 55 · prototype

```
void RenderFogOnClouds(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,FRDGTextureRef SrcCloudDepth,FRDGTextureRef SrcCloudView,FRDGTextureRef DstCloudView,const bool bShouldRenderVolumetricFog,const bool bUseVolumetricRenderTarget)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529498)

<a id="sym-1529518"></a>

## GetFogSeparateCompositionSceneColorTransmittanceFormat

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 39 · function

```
EPixelFormat GetFogSeparateCompositionSceneColorTransmittanceFormat()
```

AST · строки 39–42

```
41 Возвращает PF_FloatRGBA
```

<a id="sym-1529519"></a>

## DoesPlatformSupportFSSS

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 44 · function

```
bool DoesPlatformSupportFSSS()
```

AST · строки 44–51

```
47 Объявляет — EPixelFormat PixelFormat = GetFogSeparateCompositionSceneColorTransmittanceFormat();
48 Объявляет — const static bool bFormatSupported = GPixelFormats[PixelFormat].Supported && UE::PixelFormat::HasCapabilities(PixelFormat, EPixelFormatCapabilities::TextureFilterable | EPixelFormatCapabilities::UAV);
49 Объявляет — const static bool bFormatTypedLoadSupported = bFormatSupported && UE::PixelFormat::HasCapabilities(PixelFormat, EPixelFormatCapabilities::TypedUAVLoad);
50 Возвращает bFormatTypedLoadSupported
```

<a id="sym-1529520"></a>

## SceneRequestsFSSS

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 53 · function

```
bool SceneRequestsFSSS(const FScene * Scene)
```

AST · строки 53–67

```
55 Если (!DoesPlatformSupportFSSS())
57   Возвращает false
60 Если (Scene && Scene->HasAnyExponentialHeightFog() && CVarFogScreenSpaceScattering.GetValueOnAnyThread() > 0)
62   Объявляет — const FExponentialHeightFogSceneInfo& FogInfo = Scene->ExponentialFogs[0];
63   Возвращает FogInfo.bEnableFSSS
66 Возвращает false
```

<a id="sym-1529521"></a>

## ShouldRenderFogUsingSeparateComposition

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 69 · function

```
bool ShouldRenderFogUsingSeparateComposition(const FScene * Scene)
```

AST · строки 69–77

```
71 Объявляет — const bool SceneRequestFSSS = SceneRequestsFSSS(Scene);
73 Объявляет — const int32 CVarValue = CVarFogSeparateComposition.GetValueOnAnyThread();
76 Возвращает CVarValue == 1 || (CVarValue == -1 && SceneRequestFSSS)
```

<a id="sym-1529522"></a>

## ShouldRenderFogUsingSeparateCompositionHalfRes

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 79 · function

```
bool ShouldRenderFogUsingSeparateCompositionHalfRes()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–83

```
81 Возвращает false
```

<a id="sym-1529523"></a>

## CanRenderFogScreenSpaceScattering

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 85 · function

```
bool CanRenderFogScreenSpaceScattering()
```

AST · строки 85–93

```
89 Объявляет — EPixelFormat PixelFormat = GetFogSeparateCompositionSceneColorTransmittanceFormat();
90 Объявляет — const bool bFormatSupported = GPixelFormats[PixelFormat].Supported && UE::PixelFormat::HasCapabilities(PixelFormat, EPixelFormatCapabilities::TextureFilterable | EPixelFormatCapabilities::UAV);
91 Объявляет — const bool bFormatTypedLoadSupported = bFormatSupported && UE::PixelFormat::HasCapabilities(PixelFormat, EPixelFormatCapabilities::TypedUAVLoad);
92 Возвращает bFormatTypedLoadSupported
```

<a id="sym-1529524"></a>

## FSSSDownsampleSceneColorCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 100 · prototype

```
FSSSDownsampleSceneColorCS::DECLARE_GLOBAL_SHADER(FSSSDownsampleSceneColorCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529525"></a>

## FSSSDownsampleSceneColorCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 101 · prototype

```
FSSSDownsampleSceneColorCS::SHADER_USE_PARAMETER_STRUCT(FSSSDownsampleSceneColorCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529526"></a>

## FSSSDownsampleSceneColorCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 118 · function

```
bool FSSSDownsampleSceneColorCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 118–118

```
118 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-1529527"></a>

## FSSSDownsampleSceneColorCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 119 · function

```
void FSSSDownsampleSceneColorCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 119–124

```
121 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
122 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
123 Вызывает OutEnvironment.SetDefine(TEXT("DOWNSAMPLECOLORCS"), 1)
```

<a id="sym-1529528"></a>

## AddDownsampleSceneColorPass

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 128 · function

```
void AddDownsampleSceneColorPass(FRDGBuilder & GraphBuilder,FSSSDownsampleSceneColorCS::FParameters * PassParameters,bool bSSFS=false)
```

AST · строки 128–141

```
130 Объявляет — FIntVector NumGroups = FIntVector::DivideAndRoundUp( FIntVector(PassParameters->DstMipResolution.X, PassParameters->DstMipResolution.Y, 1), FIntVector(FSSSDownsampleSceneColorCS::ThreadGroupSize, FSSSDownsampleSceneColorCS::ThreadGroupSize, 1));
134 Объявляет — FSSSDownsampleSceneColorCS::FPermutationDomain PermutationVector;
135 Объявляет — TShaderMapRef<FSSSDownsampleSceneColorCS> ComputeShader(GetGlobalShaderMap(GMaxRHIShaderPlatform), PermutationVector);
138 Вызывает ClearUnusedGraphResources(ComputeShader, PassParameters)
139 Вызывает check(PassParameters->OutTextureMipColor)
140 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("FSSS::MipGen - MipLevel%d", PassParameters->OutTextureMipColor->Desc.MipLevel), ComputeShader, PassParameters, NumGroups)
```

<a id="sym-1529529"></a>

## FSSSUpsampleSceneColorCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 157 · prototype

```
FSSSUpsampleSceneColorCS::DECLARE_GLOBAL_SHADER(FSSSUpsampleSceneColorCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529530"></a>

## FSSSUpsampleSceneColorCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 158 · prototype

```
FSSSUpsampleSceneColorCS::SHADER_USE_PARAMETER_STRUCT(FSSSUpsampleSceneColorCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529531"></a>

## FSSSUpsampleSceneColorCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 181 · function

```
bool FSSSUpsampleSceneColorCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 181–181

```
181 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-1529532"></a>

## FSSSUpsampleSceneColorCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 182 · function

```
void FSSSUpsampleSceneColorCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 182–189

```
184 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
185 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
186 Вызывает OutEnvironment.SetDefine(TEXT("UPSAMPLECOLORCS"), 1)
188 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-1529533"></a>

## AddUpsampleSceneColorPass

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 193 · function

```
void AddUpsampleSceneColorPass(FRDGBuilder & GraphBuilder,FSSSUpsampleSceneColorCS::FParameters * PassParameters,uint8 UpsamplingMode)
```

AST · строки 193–215

```
195 Объявляет — FIntVector NumGroups = FIntVector::DivideAndRoundUp( FIntVector(PassParameters->SourceTextureToFilterMipResolution.X, PassParameters->SourceTextureToFilterMipResolution.Y, 1), FIntVector(FSSSUpsampleSceneColorCS::ThreadGroupSize, FSSSUpsampleSceneColorCS::ThreadGroupSize, 1));
199 Объявляет — FSSSUpsampleSceneColorCS::FPermutationDomain PermutationVector;
200 Вызывает PermutationVector.Set<FSSSUpsampleSceneColorCS::FUpsampleMode>(UpsamplingMode)
201 Объявляет — TShaderMapRef<FSSSUpsampleSceneColorCS> ComputeShader(GetGlobalShaderMap(GMaxRHIShaderPlatform), PermutationVector);
204 Вызывает ClearUnusedGraphResources(ComputeShader, PassParameters)
205 Вызывает check(PassParameters->OutTextureMipColor)
206 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("FSSS::%s - MipLevel%d", UpsamplingMode == PERMUTATION_UPSAMPLE_MODE_FILTER_AND_BLEND ? TEXT("FilterAndBlend") : (UpsamplingMode == PERMUTATION_UPSAMPLE_MODE_COPY_ONLY ? TEXT("CopyOnly") : (UpsamplingMode == PERMUTATION_UPSAMPLE_MODE_FILTER_ONLY ? TEXT("FilterOnly") : (UpsamplingMode == PERMUTATION_UPSAMPLE_MODE_BLEND_ONLY ? TEXT("BlendOnly") : TEXT("UNKOWN PASS NAME")))), PassParameters->OutTextureMipColor->Desc.MipLevel), ComputeShader, PassParameters, NumGroups)
```

<a id="sym-1529534"></a>

## GenerateFSSSBlurMipChain

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 221 · function

```
FRDGTextureRef GenerateFSSSBlurMipChain(FRDGBuilder & GraphBuilder,FFogSSSBlurMipChainParameters & Parameters)
```

AST · строки 221–364

```
223 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "FSSS::GenerateMipChain")
225 Объявляет — FRDGTextureRef SourceTexture = Parameters.TextureWithMipChain;
226 Вызывает check(SourceTexture)
227 Объявляет — const uint32 MipCount = SourceTexture->Desc.NumMips;
228 Вызывает check(MipCount <= 32)
229 Объявляет — FIntPoint MipResolutions[32];
232 Объявляет — FIntPoint DstMipResolution = FIntPoint::ZeroValue;
233 Объявляет — FIntPoint SrcMipResolution = FIntPoint(SourceTexture->Desc.GetSize().X, SourceTexture->Desc.GetSize().Y);
235 Если (Parameters.bMip1HasBeenGenerated)
237   Записывает в DstMipResolution значение FIntPoint(FMath::Max(SrcMipResolution.X / 2, 1), FMath::Max(SrcMipResolution.Y / 2, 1))
238   Записывает в MipResolutions[0] значение SrcMipResolution
239   Записывает в SrcMipResolution значение DstMipResolution
242 Цикл — for (uint32 DstMipLevel = Parameters.bMip1HasBeenGenerated ? 2 : 1; DstMipLevel < MipCount; ++DstMipLevel)
244   Объявляет — const uint32 SrcMipLevel = DstMipLevel - 1;
245   Записывает в DstMipResolution значение FIntPoint(FMath::Max(SrcMipResolution.X / 2, 1), FMath::Max(SrcMipResolution.Y / 2, 1))
247   Объявляет — FSSSDownsampleSceneColorCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSSSDownsampleSceneColorCS::FParameters>();
248   Записывает в PassParameters->SrcMipLevel значение SrcMipLevel
249   Записывает в PassParameters->SrcMipResolution значение SrcMipResolution
250   Записывает в PassParameters->DstMipResolution значение DstMipResolution
251   Записывает в PassParameters->GaussianBlurScale значение Parameters.GaussianBlurScale
252   Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
254   Записывает в PassParameters->SourceTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, SrcMipLevel))
255   Записывает в PassParameters->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SourceTexture, DstMipLevel))
256   Объявляет — const bool bSSFS = true;
257   Вызывает AddDownsampleSceneColorPass(GraphBuilder, PassParameters, bSSFS)
259   Записывает в MipResolutions[SrcMipLevel] значение SrcMipResolution
260   Записывает в SrcMipResolution значение DstMipResolution
262 Записывает в MipResolutions[MipCount - 1] значение SrcMipResolution
266 Объявляет — FRDGTextureDesc TextureDesc = SourceTexture->Desc;
267 Обновляет TextureDesc.Flags операцией |= с ETextureCreateFlags::UAV
268 Записывает в TextureDesc.ClearValue значение FClearValueBinding::None
269 Объявляет — FRDGTextureRef DestinationTextureWithMipChain = GraphBuilder.CreateTexture(TextureDesc, TEXT("FSSSBlurredMipChain"));
272 Операция — #define OPTIMISED_FSSS_FILTERING 1
273 Ветка препроцессора — #if OPTIMISED_FSSS_FILTERING
278   Цикл — for (uint32 DstMipLevel = 1; DstMipLevel < MipCount; ++DstMipLevel)
280     Объявляет — FIntPoint SourceTextureToFilterMipResolution = MipResolutions[DstMipLevel];
282     Объявляет — FSSSUpsampleSceneColorCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSSSUpsampleSceneColorCS::FParameters>();
283     Записывает в PassParameters->SourceTextureToFilterMipResolution значение SourceTextureToFilterMipResolution
284     Записывает в PassParameters->SourceTextureToFilterMipResolutionInv значение FVector2f::One() / FVector2f(SourceTextureToFilterMipResolution)
285     Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
286     Записывает в PassParameters->GaussianBlurScale значение Parameters.GaussianBlurScale
287     Записывает в PassParameters->UpsampleBlurFactor значение Parameters.UpsampleBlurFactor
288     Записывает в PassParameters->BlurMaxExposedLuminance значение FMath::Max(0.1f, CVarFogScreenSpaceScatteringMaxExposedLuminance.GetValueOnAnyThread())
290     Записывает в PassParameters->SourceTextureToFilter значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, DstMipLevel))
291     Записывает в PassParameters->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(DestinationTextureWithMipChain, DstMipLevel), ERDGUnorderedAccessViewFlags::SkipBarrier)
293     Вызывает AddUpsampleSceneColorPass(GraphBuilder, PassParameters, PERMUTATION_UPSAMPLE_MODE_FILTER_ONLY)
298   Объявляет — const uint32 LastMipId = MipCount - 1;
299   Цикл — for (uint32 DstMipLevel = 1; DstMipLevel < LastMipId; ++DstMipLevel)
301     Объявляет — FIntPoint SourceTextureToFilterMipResolution = MipResolutions[DstMipLevel];
303     Объявляет — FSSSUpsampleSceneColorCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSSSUpsampleSceneColorCS::FParameters>();
304     Записывает в PassParameters->SourceTextureToFilterMipResolution значение SourceTextureToFilterMipResolution
305     Записывает в PassParameters->SourceTextureToFilterMipResolutionInv значение FVector2f::One() / FVector2f(SourceTextureToFilterMipResolution)
306     Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
307     Записывает в PassParameters->GaussianBlurScale значение Parameters.GaussianBlurScale
308     Записывает в PassParameters->UpsampleBlurFactor значение Parameters.UpsampleBlurFactor
309     Записывает в PassParameters->BlurMaxExposedLuminance значение FMath::Max(0.1f, CVarFogScreenSpaceScatteringMaxExposedLuminance.GetValueOnAnyThread())
311     Записывает в PassParameters->SourceTextureToFilter значение nullptr
313     Записывает в PassParameters->SourceTextureToBlend значение DestinationTextureWithMipChain
314     Записывает в PassParameters->MipLeveltoBlend0 значение DstMipLevel
315     Записывает в PassParameters->MipLeveltoBlend1 значение DstMipLevel+1
317     Записывает в PassParameters->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SourceTexture, DstMipLevel), ERDGUnorderedAccessViewFlags::SkipBarrier)
319     Вызывает AddUpsampleSceneColorPass(GraphBuilder, PassParameters, PERMUTATION_UPSAMPLE_MODE_BLEND_ONLY)
322   Возвращает SourceTexture
324   Ветка препроцессора — #else
329     Объявляет — const int32 LastMipId = MipCount - 1;
330     Цикл — for (int32 DstMipLevel = LastMipId; DstMipLevel >= 0; --DstMipLevel)
332       Объявляет — const int32 SrcMipLevel = DstMipLevel + 1;
333       Объявляет — FIntPoint SourceTextureToFilterMipResolution = MipResolutions[DstMipLevel];
335       Объявляет — FSSSUpsampleSceneColorCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSSSUpsampleSceneColorCS::FParameters>();
336       Записывает в PassParameters->SourceTextureToFilterMipResolution значение SourceTextureToFilterMipResolution
337       Записывает в PassParameters->SourceTextureToFilterMipResolutionInv значение FVector2f::One() / FVector2f(SourceTextureToFilterMipResolution)
338       Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
339       Записывает в PassParameters->GaussianBlurScale значение Parameters.GaussianBlurScale
340       Записывает в PassParameters->UpsampleBlurFactor значение Parameters.UpsampleBlurFactor
341       Записывает в PassParameters->BlurMaxExposedLuminance значение FMath::Max(0.1f, CVarFogScreenSpaceScatteringMaxExposedLuminance.GetValueOnAnyThread())
343       Если (DstMipLevel == LastMipId)
346         Записывает в PassParameters->SourceTextureToBlendSRV значение GraphBuilder.CreateSRV(GSystemTextures.GetBlackDummy(GraphBuilder))
348       Иначе
350         Записывает в PassParameters->SourceTextureToBlendSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel( DestinationTextureWithMipChain, SrcMipLevel))
353       Записывает в PassParameters->SourceTextureToFilter значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel( SourceTexture, DstMipLevel))
354       Записывает в PassParameters->OutTextureMipColor значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc( DestinationTextureWithMipChain, DstMipLevel))
358       Объявляет — const uint8 UpsamplingMode = DstMipLevel == LastMipId || (DstMipLevel == 0) ? PERMUTATION_UPSAMPLE_MODE_COPY_ONLY : PERMUTATION_UPSAMPLE_MODE_FILTER_AND_BLEND;
359       Вызывает AddUpsampleSceneColorPass(GraphBuilder, PassParameters, UpsamplingMode)
362     Возвращает DestinationTextureWithMipChain
```

<a id="sym-1529535"></a>

## GetDefaultFSSSGlobalParameters

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 372 · function

```
TRDGUniformBufferRef<FSSSGlobalParameters> GetDefaultFSSSGlobalParameters(FRDGBuilder & GraphBuilder)
```

AST · строки 372–388

```
374 Объявляет — FSSSGlobalParameters* FSSSGlobals = GraphBuilder.AllocParameters<FSSSGlobalParameters>();
376 Записывает в FSSSGlobals->HalfResDepthMinMaxCoord значение FIntVector4::ZeroValue
377 Записывает в FSSSGlobals->TexelCoordToUVs значение FVector2f::One()
378 Записывает в FSSSGlobals->FullResToFogResScale значение 1.0f
379 Записывает в FSSSGlobals->FSSSSpreadScale значение 1.0f
380 Записывает в FSSSGlobals->FSSSMaxMip значение 1.0f
382 Записывает в FSSSGlobals->FogSeparateCompositionTexture0 значение GSystemTextures.GetBlackAlphaOneDummy(GraphBuilder)
383 Записывает в FSSSGlobals->FogSeparateCompositionTexture1 значение GSystemTextures.GetWhiteDummy(GraphBuilder)
384 Записывает в FSSSGlobals->FogSeparateCompositionTexture0Sampler значение TStaticSamplerState<SF_Trilinear>::GetRHI()
385 Записывает в FSSSGlobals->FogSeparateCompositionTexture1Sampler значение TStaticSamplerState<SF_Trilinear>::GetRHI()
387 Возвращает GraphBuilder.CreateUniformBuffer(FSSSGlobals)
```

<a id="sym-1529536"></a>

## FUpsampleHalfResTexturePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 393 · prototype

```
FUpsampleHalfResTexturePS::DECLARE_GLOBAL_SHADER(FUpsampleHalfResTexturePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529537"></a>

## FUpsampleHalfResTexturePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 394 · prototype

```
FUpsampleHalfResTexturePS::SHADER_USE_PARAMETER_STRUCT(FUpsampleHalfResTexturePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529538"></a>

## FUpsampleHalfResTexturePS::SHADER_PARAMETER_RDG_UNIFORM_BUFFER

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 400 · function

```
FParameters, FUpsampleHalfResTexturePS::SHADER_PARAMETER_RDG_UNIFORM_BUFFER(FSSSGlobalParameters,FSSSGlobals)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 400–415

```
414 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1529539"></a>

## FUpsampleHalfResTexturePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 417 · function

```
void FUpsampleHalfResTexturePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 417–421

```
419 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
420 Вызывает OutEnvironment.SetDefine(TEXT("HALFRESOLUTIONUPSAMPLERPS"), 1)
```

<a id="sym-1529540"></a>

## GetViewBlurMipChainMipCount

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 430 · function

```
uint32 GetViewBlurMipChainMipCount(const FIntPoint TextureMip0Resolution)
```

AST · строки 430–436

```
433 Объявляет — const int32 MipCount = FMath::Max((int32)1, (int32)FMath::CeilLogTwo(FMath::Max((int32)1, FMath::Min(TextureMip0Resolution.X, TextureMip0Resolution.Y))));
434 Вызывает check(MipCount >= 1)
435 Возвращает uint32(MipCount)
```

<a id="sym-1529541"></a>

## FogSeparateCompositionAllocateResources

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 438 · function

```
void FogSeparateCompositionAllocateResources(FRDGBuilder & GraphBuilder,FFogSeparateCompositionViewResources & FogSeparateCompositionViewResources,const class FViewInfo & View,const FScene * Scene)
```

AST · строки 438–457

```
444 Записывает в FogSeparateCompositionViewResources.ResolutionDivider значение ShouldRenderFogUsingSeparateCompositionHalfRes() ? 2 : 1
446 Записывает в FogSeparateCompositionViewResources.ViewRect значение GetDownscaledRect(View.ViewRect, FIntPoint(FogSeparateCompositionViewResources.ResolutionDivider, FogSeparateCompositionViewResources.ResolutionDivider))
447 Объявляет — const FIntPoint FogViewExtent = FogSeparateCompositionViewResources.ViewRect.Size();
449 Объявляет — const bool bSceneRequestsFSSS = SceneRequestsFSSS(Scene);
450 Объявляет — const uint32 MipCount = bSceneRequestsFSSS ? GetViewBlurMipChainMipCount(FogViewExtent) : 1;
452 Объявляет — EPixelFormat SceneColorTransmittanceFormat = GetFogSeparateCompositionSceneColorTransmittanceFormat();
453 Объявляет — const FRDGTextureDesc FogSeparateCompositionDesc = FRDGTextureDesc::Create2D(FogViewExtent, SceneColorTransmittanceFormat, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_UAV | TexCreate_RenderTargetable, MipCount);
454 Объявляет — const FRDGTextureDesc FogSeparateComposition2Desc = FRDGTextureDesc::Create2D(FogViewExtent, PF_G16R16F, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_UAV | TexCreate_RenderTargetable);
455 Записывает в FogSeparateCompositionViewResources.FogSeparateCompositionTexture0 значение GraphBuilder.CreateTexture(FogSeparateCompositionDesc, TEXT("FogSeparateComposition"))
456 Записывает в FogSeparateCompositionViewResources.FogSeparateCompositionTexture1 значение GraphBuilder.CreateTexture(FogSeparateComposition2Desc, TEXT("FogSeparateComposition2"))
```

<a id="sym-1529542"></a>

## UpsampleFogSeparateCompositionTextureForView

Source/Runtime/Renderer/Private/FogSeparateComposition.cpp, строка 462 · function

```
void UpsampleFogSeparateCompositionTextureForView(FRDGBuilder & GraphBuilder,FSceneTextures & SceneTextures,FFogSeparateCompositionViewResources & FogSeparateCompositionViewResources,FViewInfo & View,const FScene * Scene)
```

AST · строки 462–537

```
469 Объявляет — const bool bShouldRenderFogForView = FogSeparateCompositionViewResources.FogSeparateCompositionTexture0 != nullptr && FogSeparateCompositionViewResources.FogSeparateCompositionTexture1 != nullptr;
470 Если (!bShouldRenderFogForView)
472   Завершает вызов без значения
475 Объявляет — const int32 ResolutionDivider = FogSeparateCompositionViewResources.ResolutionDivider;
476 Вызывает check(ResolutionDivider == 1 || ResolutionDivider == 2)
478 Вызывает check(Scene && Scene->ExponentialFogs.Num() > 0)
479 Объявляет — const FExponentialHeightFogSceneInfo& FogInfo = Scene->ExponentialFogs[0];
481 Объявляет — FIntRect HalfResViewRect = GetDownscaledRect(View.ViewRect, FIntPoint(ResolutionDivider, ResolutionDivider));
482 Объявляет — FScreenPassTextureViewport HalfResViewport = FScreenPassTextureViewport(SceneTextures.DitheredHalfResDepth, HalfResViewRect);
483 Объявляет — FScreenPassTextureViewport FullResViewport = FScreenPassTextureViewport(SceneTextures.Color.Target, View.ViewRect);
485 Объявляет — const FVector2f HalfResExtentInv = FVector2f(1.0f, 1.0f) / FVector2f(HalfResViewport.Extent);
487 Объявляет — FScreenTransform SvPositionToViewportUV = FScreenTransform::SvPositionToViewportUV(FullResViewport.Rect);
489 Объявляет — FUpsampleHalfResTexturePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FUpsampleHalfResTexturePS::FParameters>();
491 Объявляет — const FVector2f SourceTextureResolution = FVector2f(FogSeparateCompositionViewResources.FogSeparateCompositionTexture0->Desc.Extent.X, FogSeparateCompositionViewResources.FogSeparateCompositionTexture0->Desc.Extent.Y);
492 Объявляет — const bool bSceneRequestsFSSS = SceneRequestsFSSS(Scene);
495 Объявляет — FSSSGlobalParameters* FSSSGlobals = GraphBuilder.AllocParameters<FSSSGlobalParameters>();
496 Записывает в FSSSGlobals->HalfResDepthMinMaxCoord значение FIntVector4(HalfResViewRect.Min.X, HalfResViewRect.Min.Y, HalfResViewRect.Max.X, HalfResViewRect.Max.Y)
498 Объявляет — const FVector2f TextureFullResolution = FVector2f(FogSeparateCompositionViewResources.FogSeparateCompositionTexture0->Desc.Extent);
499 Объявляет — const FVector2f TextureViewResolution = FVector2f(View.ViewRect.Size());
500 Объявляет — const FVector2f ResolutionRatio = TextureViewResolution / TextureFullResolution;
501 Объявляет — const FVector2f TexelSize = FVector2f::One() / TextureFullResolution;
502 Записывает в FSSSGlobals->TexelCoordToUVs значение ResolutionRatio * TexelSize
504 Записывает в FSSSGlobals->FullResToFogResScale значение 1.0f / float(ResolutionDivider)
505 Записывает в FSSSGlobals->FSSSSpreadScale значение bSceneRequestsFSSS ? FogInfo.FSSSSpreadScale : 0.0f
506 Записывает в FSSSGlobals->FSSSMaxMip значение FogSeparateCompositionViewResources.FogSeparateCompositionTexture0->Desc.NumMips - 1.0f
507 Записывает в FSSSGlobals->FogSeparateCompositionTexture0 значение FogSeparateCompositionViewResources.FogSeparateCompositionTexture0
508 Записывает в FSSSGlobals->FogSeparateCompositionTexture1 значение FogSeparateCompositionViewResources.FogSeparateCompositionTexture1
509 Записывает в FSSSGlobals->FogSeparateCompositionTexture0Sampler значение TStaticSamplerState<SF_Trilinear>::GetRHI()
510 Записывает в FSSSGlobals->FogSeparateCompositionTexture1Sampler значение TStaticSamplerState<SF_Trilinear>::GetRHI()
512 Записывает в FogSeparateCompositionViewResources.FSSSGlobalsUniformBuffer значение GraphBuilder.CreateUniformBuffer(FSSSGlobals)
513 Записывает в PassParameters->FSSSGlobals значение FogSeparateCompositionViewResources.FSSSGlobalsUniformBuffer
515 Записывает в PassParameters->HalfResDepthTexture значение SceneTextures.DitheredHalfResDepth
516 Записывает в PassParameters->HalfResDepthSampler значение TStaticSamplerState<SF_Point>::GetRHI()
517 Записывает в PassParameters->FullResDepthTexture значение SceneTextures.Depth.Resolve
518 Записывает в PassParameters->FullResDepthSampler значение TStaticSamplerState<SF_Point>::GetRHI()
520 Записывает в PassParameters->ViewUniformBuffer значение View.ViewUniformBuffer
522 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneTextures.Color.Target, ERenderTargetLoadAction::ELoad)
524 Объявляет — FRHIBlendState* BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI();
526 Объявляет — FUpsampleHalfResTexturePS::FPermutationDomain PermutationVector;
527 Вызывает PermutationVector.Set<FUpsampleHalfResTexturePS::FUpsampleFullResolution>(ResolutionDivider == 1)
528 Объявляет — TShaderMapRef<FUpsampleHalfResTexturePS> PixelShader(View.ShaderMap, PermutationVector);
529 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, View.ShaderMap, RDG_EVENT_NAME("Fog::UpsampleSeparateCompositionTextures"), PixelShader, PassParameters, View.ViewRect, BlendState)
```

<a id="sym-1529543"></a>

## GenerateFSSSBlurMipChain

Source/Runtime/Renderer/Private/FogSeparateComposition.h, строка 26 · prototype

```
FRDGTextureRef GenerateFSSSBlurMipChain(FRDGBuilder & GraphBuilder,FFogSSSBlurMipChainParameters & Parameters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529534)

<a id="sym-1529544"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Private/FogSeparateComposition.h, строка 30 · prototype

```
FSSSGlobalParameters, SHADER_PARAMETER(FIntVector4,HalfResDepthMinMaxCoord)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1529545"></a>

## ShouldRenderFogUsingSeparateComposition

Source/Runtime/Renderer/Private/FogSeparateComposition.h, строка 62 · prototype

```
bool ShouldRenderFogUsingSeparateComposition(const class FScene * Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529521)

<a id="sym-1529546"></a>

## SceneRequestsFSSS

Source/Runtime/Renderer/Private/FogSeparateComposition.h, строка 66 · prototype

```
bool SceneRequestsFSSS(const FScene * Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529520)

Комментарий исходника

```
Maybe scene requests FSSS (Fog Screen Space Scattering) to be enabled, but that will only happen when ShouldRenderFogUsingSeparateComposition is true, as FSSS is only achievable when rendering fog in separate textures.
```

<a id="sym-1529547"></a>

## FogSeparateCompositionAllocateResources

Source/Runtime/Renderer/Private/FogSeparateComposition.h, строка 68 · prototype

```
void FogSeparateCompositionAllocateResources(FRDGBuilder & GraphBuilder,FFogSeparateCompositionViewResources & FogSeparateCompositionViewResources,const class FViewInfo & View,const class FScene * Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529541)

<a id="sym-1529548"></a>

## UpsampleFogSeparateCompositionTextureForView

Source/Runtime/Renderer/Private/FogSeparateComposition.h, строка 74 · prototype

```
void UpsampleFogSeparateCompositionTextureForView(FRDGBuilder & GraphBuilder,struct FSceneTextures & SceneTextures,FFogSeparateCompositionViewResources & FogSeparateCompositionViewResources,class FViewInfo & View,const class FScene * Scene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529542)

<a id="sym-1529549"></a>

## DECLARE_GPU_DRAWCALL_STAT

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 18 · prototype

```
DECLARE_GPU_DRAWCALL_STAT(FrontLayerTranslucencyGBuffer)
```

[Одноимённые определения макроса](macros.md#macro-316)

<a id="sym-1529550"></a>

## IsVSMTranslucentHighQualityEnabled

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 66 · prototype

```
bool IsVSMTranslucentHighQualityEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1529551"></a>

## Lumen::UseFrontLayerTranslucencyReflections

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 70 · function

```
bool Lumen::UseFrontLayerTranslucencyReflections(const FViewInfo & View)
```

AST · строки 70–75

```
72 Возвращает (View.FinalPostProcessSettings.LumenFrontLayerTranslucencyReflections || GLumenFrontLayerTranslucencyReflectionsEnabled) && GLumenFrontLayerTranslucencyReflectionsAllowed != 0 && View.Family->EngineShowFlags.LumenReflections
```

<a id="sym-1529552"></a>

## __anon717dd4ba0111::ShouldRenderInFrontLayerTranslucencyGBufferPass

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 80 · function

```
bool __anon717dd4ba0111::ShouldRenderInFrontLayerTranslucencyGBufferPass(bool bShouldRenderInMainPass,const FMaterial & Material)
```

AST · строки 80–86

```
82 Возвращает bShouldRenderInMainPass && ShouldIncludeDomainInMeshPass(Material.GetMaterialDomain()) && Material.IsTranslucencyWritingFrontLayerTransparency() && !Material.IsTranslucencyAfterMotionBlurEnabled()
```

<a id="sym-1529553"></a>

## __anon717dd4ba0111::GetFrontLayerTranslucencyGBufferAFormat

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 88 · function

```
EPixelFormat __anon717dd4ba0111::GetFrontLayerTranslucencyGBufferAFormat()
```

AST · строки 88–91

```
90 Возвращает PF_A16B16G16R16
```

<a id="sym-1529554"></a>

## __anon717dd4ba0111::GetFrontLayerTranslucencyGBufferBFormat

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 93 · function

```
EPixelFormat __anon717dd4ba0111::GetFrontLayerTranslucencyGBufferBFormat()
```

AST · строки 93–96

```
95 Возвращает PF_B8G8R8A8
```

<a id="sym-1529555"></a>

## __anon717dd4ba0111::GetFrontLayerTranslucencyGBufferCFormat

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 98 · function

```
EPixelFormat __anon717dd4ba0111::GetFrontLayerTranslucencyGBufferCFormat()
```

AST · строки 98–101

```
100 Возвращает PF_R8G8
```

<a id="sym-1529556"></a>

## ShouldRenderFrontLayerTranslucency

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 104 · function

```
bool ShouldRenderFrontLayerTranslucency(const FViewInfo & View)
```

AST · строки 104–111

```
106 Возвращает (ShouldRenderLumenReflections(View) && Lumen::UseFrontLayerTranslucencyReflections(View)) || RayTracedTranslucency::IsEnabled(View) || MegaLights::UseFrontLayerTranslucencyDirectLighting(View) // TODO: Should check if VSM is actually enabled for this view || IsVSMTranslucentHighQualityEnabled()
```

<a id="sym-1529557"></a>

## FFrontLayerTranslucencyClearGBufferPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 115 · prototype

```
FFrontLayerTranslucencyClearGBufferPS::DECLARE_GLOBAL_SHADER(FFrontLayerTranslucencyClearGBufferPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529558"></a>

## FFrontLayerTranslucencyClearGBufferPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 116 · prototype

```
FFrontLayerTranslucencyClearGBufferPS::SHADER_USE_PARAMETER_STRUCT(FFrontLayerTranslucencyClearGBufferPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529559"></a>

## FFrontLayerTranslucencyClearGBufferPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 126 · function

```
bool FFrontLayerTranslucencyClearGBufferPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 126–130

```
128 Возвращает DoesPlatformSupportLumenGI(Parameters.Platform) || ShouldCompileMegaLightsShaders(Parameters.Platform)
```

<a id="sym-1529560"></a>

## FFrontLayerTranslucencyClearGBufferPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 132 · function

```
void FFrontLayerTranslucencyClearGBufferPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 132–143

```
134 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
136 Объявляет — const bool bMegaLightsSupported = ShouldCompileMegaLightsShaders(Parameters.Platform);
138 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, GetFrontLayerTranslucencyGBufferAFormat())
139 Если (bMegaLightsSupported)
141   Вызывает OutEnvironment.SetRenderTargetOutputFormat(1, GetFrontLayerTranslucencyGBufferBFormat())
```

<a id="sym-1529561"></a>

## SHADER_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 150 · prototype

```
FFrontLayerTranslucencyGBufferPassUniformParameters, SHADER_PARAMETER_STRUCT(FSceneTextureUniformParameters,SceneTextures)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-1529562"></a>

## FFrontLayerTranslucencyGBufferVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 159 · prototype

```
FFrontLayerTranslucencyGBufferVS::DECLARE_SHADER_TYPE(FFrontLayerTranslucencyGBufferVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1529563"></a>

## FFrontLayerTranslucencyGBufferVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 163 · function

```
bool FFrontLayerTranslucencyGBufferVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 163–166

```
165 Возвращает DoesPlatformSupportLumenGI(Parameters.Platform) && IsTranslucentBlendMode(Parameters.MaterialParameters) && Parameters.MaterialParameters.bIsTranslucencySurface
```

<a id="sym-1529564"></a>

## FFrontLayerTranslucencyGBufferVS::FFrontLayerTranslucencyGBufferVS

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 168 · function

```
FFrontLayerTranslucencyGBufferVS::FFrontLayerTranslucencyGBufferVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 168–170

```
169 Инициализирует — : FMeshMaterialShader(Initializer)
170 Пустое тело функции.
```

<a id="sym-1529565"></a>

## FFrontLayerTranslucencyGBufferVS::FFrontLayerTranslucencyGBufferVS

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 172 · prototype

```
FFrontLayerTranslucencyGBufferVS::FFrontLayerTranslucencyGBufferVS()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1529566"></a>

## FFrontLayerTranslucencyGBufferPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 180 · prototype

```
FFrontLayerTranslucencyGBufferPS::DECLARE_SHADER_TYPE(FFrontLayerTranslucencyGBufferPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1529567"></a>

## FFrontLayerTranslucencyGBufferPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 183 · function

```
bool FFrontLayerTranslucencyGBufferPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 183–186

```
185 Возвращает DoesPlatformSupportLumenGI(Parameters.Platform) && IsTranslucentBlendMode(Parameters.MaterialParameters) && Parameters.MaterialParameters.bIsTranslucencySurface
```

<a id="sym-1529568"></a>

## FFrontLayerTranslucencyGBufferPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 188 · function

```
void FFrontLayerTranslucencyGBufferPS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 188–202

```
190 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
192 Объявляет — const bool bMegaLightsSupported = ShouldCompileMegaLightsShaders(Parameters.Platform);
194 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, GetFrontLayerTranslucencyGBufferAFormat())
195 Если (bMegaLightsSupported)
197   Вызывает OutEnvironment.SetRenderTargetOutputFormat(1, GetFrontLayerTranslucencyGBufferBFormat())
198   Вызывает OutEnvironment.SetRenderTargetOutputFormat(2, GetFrontLayerTranslucencyGBufferCFormat())
201 Вызывает OutEnvironment.SetDefine(TEXT("FRONT_LAYER_TILE_SIZE"), FRONT_LAYER_TILE_SIZE)
```

<a id="sym-1529569"></a>

## FFrontLayerTranslucencyGBufferPS::FFrontLayerTranslucencyGBufferPS

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 204 · function

```
FFrontLayerTranslucencyGBufferPS::FFrontLayerTranslucencyGBufferPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 204–206

```
205 Инициализирует — : FMeshMaterialShader(Initializer)
206 Пустое тело функции.
```

<a id="sym-1529570"></a>

## FFrontLayerTranslucencyGBufferPS::FFrontLayerTranslucencyGBufferPS

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 208 · prototype

```
FFrontLayerTranslucencyGBufferPS::FFrontLayerTranslucencyGBufferPS()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1529571"></a>

## FFrontLayerTranslucencyGBufferMeshProcessor::FFrontLayerTranslucencyGBufferMeshProcessor

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 217 · prototype

```
FFrontLayerTranslucencyGBufferMeshProcessor::FFrontLayerTranslucencyGBufferMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InPassDrawRenderState,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529579)

<a id="sym-1529572"></a>

## FFrontLayerTranslucencyGBufferMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 219 · prototype

```
void FFrontLayerTranslucencyGBufferMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529576)

<a id="sym-1529573"></a>

## FFrontLayerTranslucencyGBufferMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 220 · prototype

```
void FFrontLayerTranslucencyGBufferMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529578)

<a id="sym-1529574"></a>

## GetFrontLayerTranslucencyGBufferShaders

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 225 · function

```
bool GetFrontLayerTranslucencyGBufferShaders(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,TShaderRef<FFrontLayerTranslucencyGBufferVS> & VertexShader,TShaderRef<FFrontLayerTranslucencyGBufferPS> & PixelShader)
```

AST · строки 225–244

```
231 Объявляет — FMaterialShaderTypes ShaderTypes;
232 Вызывает ShaderTypes.AddShaderType<FFrontLayerTranslucencyGBufferVS>()
233 Вызывает ShaderTypes.AddShaderType<FFrontLayerTranslucencyGBufferPS>()
235 Объявляет — FMaterialShaders Shaders;
236 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
238   Возвращает false
241 Вызывает Shaders.TryGetVertexShader(VertexShader)
242 Вызывает Shaders.TryGetPixelShader(PixelShader)
243 Возвращает true
```

<a id="sym-1529575"></a>

## CanMaterialRenderInFrontLayerTranslucencyGBufferPass

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 246 · function

```
bool CanMaterialRenderInFrontLayerTranslucencyGBufferPass(const FScene & Scene,const FSceneViewFamily & ViewFamily,const FPrimitiveSceneProxy & PrimitiveSceneProxy,const FMaterial & Material)
```

AST · строки 246–257

```
252 Объявляет — const FSceneView* View = ViewFamily.Views[0];
253 Вызывает check(View)
254 Вызывает checkSlow(View->bIsViewInfo)
256 Возвращает ShouldRenderFrontLayerTranslucency(*(const FViewInfo*)View) && ShouldRenderInFrontLayerTranslucencyGBufferPass(PrimitiveSceneProxy.ShouldRenderInMainPass(), Material)
```

<a id="sym-1529576"></a>

## FFrontLayerTranslucencyGBufferMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 259 · function

```
void FFrontLayerTranslucencyGBufferMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST с фрагментами · строки 259–328

```
261 Вызывает checkSlow(!ViewIfDynamicMeshCommand || ViewIfDynamicMeshCommand->bIsViewInfo)
263 Если (MeshBatch.bUseForMaterial && PrimitiveSceneProxy && ViewIfDynamicMeshCommand)
265   Вызывает check(ShouldRenderFrontLayerTranslucency(*(const FViewInfo*)ViewIfDynamicMeshCommand))
267   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
268   Цикл с условием — while (MaterialRenderProxy)
270     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
271     Если (Material)
273       Объявляет — auto TryAddMeshBatch = [this](const FMeshBatch& RESTRICT MeshBatch, uint64 BatchElementMask, const FPrimitiveSceneProxy* RESTRICT PrimitiveSceneProxy, int32 StaticMeshId, const FMaterialRenderProxy& MaterialRenderProxy, const FMaterial& Material) -> bool { if (ShouldRenderInFrontLayerTranslucencyGBufferPass(PrimitiveSceneProxy->ShouldRenderInMainPass(), Material)) { const FVertexFactory* VertexFactory = MeshBatch.VertexFactory; FVertexFactoryType* VertexFactoryType = VertexFactory->GetType(); TMeshProcessorShaders< FFrontLayerTranslucencyGBufferVS, FFrontLayerTranslucencyGBufferPS> PassShaders; if (!GetFrontLayerTranslucencyGBufferShaders( Material, VertexFactory->GetType(), PassShaders.VertexShader, PassShaders.PixelShader)) { return false; } FMeshMaterialShaderElementData ShaderElementData; ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false); const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch); const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings); const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings); const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(PassShaders.VertexShader, PassShaders.PixelShader); BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, Material, PassDrawRenderState, PassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData); } return true; };
319       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material))
321         Выходит из ближайшего цикла или switch — break;
325     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1529577"></a>

## FFrontLayerTranslucencyGBufferMeshProcessor::AddMeshBatch::__anon717dd4ba0202

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 274 · function

```
bool FFrontLayerTranslucencyGBufferMeshProcessor::AddMeshBatch::__anon717dd4ba0202(const FMeshBatch& RESTRICT MeshBatch, uint64 BatchElementMask, const FPrimitiveSceneProxy* RESTRICT PrimitiveSceneProxy, int32 StaticMeshId, const FMaterialRenderProxy& MaterialRenderProxy, const FMaterial& Material)
```

Лямбда AST · строки 274–317

```
273 Захват лямбды — [this]
275 Если (ShouldRenderInFrontLayerTranslucencyGBufferPass(PrimitiveSceneProxy->ShouldRenderInMainPass(), Material))
277   Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
278   Объявляет — FVertexFactoryType* VertexFactoryType = VertexFactory->GetType();
280   Объявляет — TMeshProcessorShaders< FFrontLayerTranslucencyGBufferVS, FFrontLayerTranslucencyGBufferPS> PassShaders;
284   Если (!GetFrontLayerTranslucencyGBufferShaders( Material, VertexFactory->GetType(), PassShaders.VertexShader, PassShaders.PixelShader))
290     Возвращает false
293   Объявляет — FMeshMaterialShaderElementData ShaderElementData;
294   Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
296   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
297   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
298   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
299   Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(PassShaders.VertexShader, PassShaders.PixelShader);
301   Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, Material, PassDrawRenderState, PassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
316 Возвращает true
```

<a id="sym-1529578"></a>

## FFrontLayerTranslucencyGBufferMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 330 · function

```
void FFrontLayerTranslucencyGBufferMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 330–380

```
332 Если (PreCacheParams.bRenderInMainPass && !ShouldRenderInFrontLayerTranslucencyGBufferPass(PreCacheParams.bRenderInMainPass, Material))
334   Завершает вызов без значения
337 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(PreCacheParams);
338 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
339 Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
341 Объявляет — TMeshProcessorShaders< FFrontLayerTranslucencyGBufferVS, FFrontLayerTranslucencyGBufferPS> PassShaders;
345 Если (!GetFrontLayerTranslucencyGBufferShaders( Material, VertexFactoryData.VertexFactoryType, PassShaders.VertexShader, PassShaders.PixelShader))
351   Завершает вызов без значения
354 Объявляет — const bool bMegaLightsSupported = ShouldCompileMegaLightsShaders(SceneTexturesConfig.ShaderPlatform);
356 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
357 Записывает в RenderTargetsInfo.NumSamples значение 1
358 Вызывает AddRenderTargetInfo(GetFrontLayerTranslucencyGBufferAFormat(), TexCreate_ShaderResource | TexCreate_RenderTargetable, RenderTargetsInfo)
359 Если (bMegaLightsSupported)
361   Вызывает AddRenderTargetInfo(GetFrontLayerTranslucencyGBufferBFormat(), TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_SRGB, RenderTargetsInfo)
362   Вызывает AddRenderTargetInfo(GetFrontLayerTranslucencyGBufferCFormat(), TexCreate_ShaderResource | TexCreate_RenderTargetable, RenderTargetsInfo)
364 Объявляет — ETextureCreateFlags DepthStencilCreateFlags = SceneTexturesConfig.DepthCreateFlags;
365 Вызывает SetupDepthStencilInfo(PF_DepthStencil, DepthStencilCreateFlags, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop, RenderTargetsInfo)
368 Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, Material, PassDrawRenderState, RenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
```

<a id="sym-1529579"></a>

## FFrontLayerTranslucencyGBufferMeshProcessor::FFrontLayerTranslucencyGBufferMeshProcessor

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 382 · function

```
FFrontLayerTranslucencyGBufferMeshProcessor::FFrontLayerTranslucencyGBufferMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InPassDrawRenderState,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 382–385

```
383 Инициализирует — : FMeshPassProcessor(EMeshPass::FrontLayerTranslucencyGBuffer, Scene, InFeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext) , PassDrawRenderState(InPassDrawRenderState)
385 Пустое тело функции.
```

<a id="sym-1529580"></a>

## CreateFrontLayerTranslucencyGBufferPassProcessor

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 387 · function

```
FMeshPassProcessor * CreateFrontLayerTranslucencyGBufferPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 387–396

```
389 Объявляет — FMeshPassProcessorRenderState PassState;
391 Вызывает PassState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
393 Вызывает PassState.SetBlendState(TStaticBlendState<>::GetRHI())
395 Возвращает new FFrontLayerTranslucencyGBufferMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassState, InDrawListContext)
```

<a id="sym-1529581"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 398 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(FrontLayerTranslucencyGBufferPass,CreateFrontLayerTranslucencyGBufferPassProcessor,EShadingPath::Deferred,EMeshPass::FrontLayerTranslucencyGBuffer,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1529582"></a>

## FBuildFrontLayerTileListCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 410 · function

```
FBuildFrontLayerTileListCS FBuildFrontLayerTileListCS::SHADER_USE_PARAMETER_STRUCT(FBuildFrontLayerTileListCS,FGlobalShader)
```

Границы Ctags · строки 410–423

```
422 Возвращает 8
```

<a id="sym-1529583"></a>

## FBuildFrontLayerTileListCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 425 · function

```
bool FBuildFrontLayerTileListCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileMegaLightsShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает ShouldCompileMegaLightsShaders(Parameters.Platform)
```

<a id="sym-1529584"></a>

## FBuildFrontLayerTileListCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 430 · function

```
void FBuildFrontLayerTileListCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 430–434

```
432 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
433 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529585"></a>

## FInitFrontLayerTileIndirectArgsCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 442 · function

```
FInitFrontLayerTileIndirectArgsCS FInitFrontLayerTileIndirectArgsCS::SHADER_USE_PARAMETER_STRUCT(FInitFrontLayerTileIndirectArgsCS,FGlobalShader)
```

Возвращает результат ShouldCompileMegaLightsShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 442–452

```
451 Возвращает ShouldCompileMegaLightsShaders(Parameters.Platform)
```

<a id="sym-1529586"></a>

## BuildMegaLightsTileList

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 457 · function

```
void BuildMegaLightsTileList(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureRef SharedTileMask,FMegaLightsTileList & OutTileList)
```

AST · строки 457–514

```
463 Вызывает checkf((View.ViewRect.Min.X % FRONT_LAYER_TILE_SIZE) == 0 && (View.ViewRect.Min.Y % FRONT_LAYER_TILE_SIZE) == 0, TEXT("Viewport rect must be %d-pixel aligned."), FRONT_LAYER_TILE_SIZE)
465 Объявляет — const FIntPoint TileViewRectMin = FIntPoint::DivideAndRoundDown(View.ViewRect.Min, FRONT_LAYER_TILE_SIZE);
466 Объявляет — const FIntPoint TileViewRectMax = FIntPoint::DivideAndRoundUp(View.ViewRect.Max, FRONT_LAYER_TILE_SIZE);
467 Объявляет — const FIntPoint TileViewRectSize = TileViewRectMax - TileViewRectMin;
468 Объявляет — const int32 MaxTiles = TileViewRectSize.X * TileViewRectSize.Y;
470 Записывает в OutTileList.TileAllocator значение GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), 1), TEXT("FrontLayerTranslucency.MegaLightsTileAllocator"))
474 Записывает в OutTileList.TileData значение GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), MaxTiles), TEXT("FrontLayerTranslucency.MegaLightsTileData"))
478 Записывает в OutTileList.TileIndirectArgs значение GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateIndirectDesc<FRHIDispatchIndirectParameters>(1), TEXT("FrontLayerTranslucency.MegaLightsTileIndirectArgs"))
482 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(OutTileList.TileAllocator), 0u)
485 Объявляет — FBuildFrontLayerTileListCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FBuildFrontLayerTileListCS::FParameters>();
486 Записывает в PassParameters->FrontLayerTileMask значение SharedTileMask
487 Записывает в PassParameters->RWTileAllocator значение GraphBuilder.CreateUAV(OutTileList.TileAllocator)
488 Записывает в PassParameters->RWTileData значение GraphBuilder.CreateUAV(OutTileList.TileData)
489 Записывает в PassParameters->TileViewRectMin значение TileViewRectMin
490 Записывает в PassParameters->TileViewRectSize значение TileViewRectSize
492 Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FBuildFrontLayerTileListCS>();
493 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("BuildFrontLayerMegaLightsTileList"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TileViewRectSize, FBuildFrontLayerTileListCS::GetGroupSize()))
502 Объявляет — FInitFrontLayerTileIndirectArgsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FInitFrontLayerTileIndirectArgsCS::FParameters>();
503 Записывает в PassParameters->TileAllocator значение GraphBuilder.CreateSRV(OutTileList.TileAllocator)
504 Записывает в PassParameters->RWTileIndirectArgs значение GraphBuilder.CreateUAV(OutTileList.TileIndirectArgs)
506 Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FInitFrontLayerTileIndirectArgsCS>();
507 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("InitFrontLayerMegaLightsTileIndirectArgs"), ComputeShader, PassParameters, FIntVector(1, 1, 1))
```

<a id="sym-1529587"></a>

## RenderFrontLayerTranslucencyGBuffer

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 518 · function

```
void RenderFrontLayerTranslucencyGBuffer(FRDGBuilder & GraphBuilder,const FSceneRenderer & SceneRenderer,FViewInfo & View,const FSceneTextures & SceneTextures,const FFrontLayerTranslucencyData & FrontLayerTranslucencyData,bool bOutputExtendedGBuffer)
```

AST · строки 518–626

```
528 Объявляет — const EMeshPass::Type MeshPass = EMeshPass::FrontLayerTranslucencyGBuffer;
529 Объявляет — const float ViewportScale = 1.0f;
530 Объявляет — FIntRect GBufferViewRect = GetScaledRect(View.ViewRect, ViewportScale);
531 Объявляет — auto* Pass = View.ParallelMeshDrawCommandPasses[MeshPass];
533 Если (!Pass)
535   Завершает вызов без значения
538 Вызывает checkf((GBufferViewRect.Min.X % FRONT_LAYER_TILE_SIZE) == 0 && (GBufferViewRect.Min.Y % FRONT_LAYER_TILE_SIZE) == 0, TEXT("Viewport rect must be %d-pixel aligned."), FRONT_LAYER_TILE_SIZE)
540 Объявляет — const bool bMegaLightsSupported = ShouldCompileMegaLightsShaders(SceneRenderer.ShaderPlatform);
542 Вызывает View.BeginRenderView()
544 Объявляет — FFrontLayerTranslucencyGBufferPassParameters* PassParameters = GraphBuilder.AllocParameters<FFrontLayerTranslucencyGBufferPassParameters>();
546 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(FrontLayerTranslucencyData.GBufferA, ERenderTargetLoadAction::ELoad, 0)
547 Если (bMegaLightsSupported)
549   Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(FrontLayerTranslucencyData.GBufferB, ERenderTargetLoadAction::ELoad, 0)
550   Записывает в PassParameters->RenderTargets[2] значение FRenderTargetBinding(FrontLayerTranslucencyData.GBufferC, ERenderTargetLoadAction::ELoad, 0)
552 Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(FrontLayerTranslucencyData.SceneDepth, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthWrite_StencilNop)
555 Объявляет — FViewUniformShaderParameters DownsampledTranslucencyViewParameters = *View.CachedViewUniformShaderParameters;
557 Объявляет — FViewMatrices ViewMatrices = View.ViewMatrices;
558 Объявляет — FViewMatrices PrevViewMatrices = View.PrevViewInfo.ViewMatrices;
561 Вызывает View.SetupViewRectUniformBufferParameters( DownsampledTranslucencyViewParameters, SceneTextures.Config.Extent, GBufferViewRect, ViewMatrices, PrevViewMatrices)
568 Записывает в PassParameters->View.View значение TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(DownsampledTranslucencyViewParameters, UniformBuffer_SingleFrame)
570 Если (View.bShouldBindInstancedViewUB)
572   Объявляет — FInstancedViewUniformShaderParameters LocalInstancedViewUniformShaderParameters;
573   Вызывает InstancedViewParametersUtils::CopyIntoInstancedViewParameters(LocalInstancedViewUniformShaderParameters, DownsampledTranslucencyViewParameters, 0)
575   Если (const FViewInfo* InstancedView = View.GetInstancedView())
577     Вызывает InstancedView->SetupViewRectUniformBufferParameters( DownsampledTranslucencyViewParameters, SceneTextures.Config.Extent, GetScaledRect(InstancedView->ViewRect, ViewportScale), ViewMatrices, PrevViewMatrices)
584     Вызывает InstancedViewParametersUtils::CopyIntoInstancedViewParameters(LocalInstancedViewUniformShaderParameters, DownsampledTranslucencyViewParameters, 1)
587   Записывает в PassParameters->View.InstancedView значение TUniformBufferRef<FInstancedViewUniformShaderParameters>::CreateUniformBufferImmediate( reinterpret_cast<const FInstancedViewUniformShaderParameters&>(LocalInstancedViewUniformShaderParameters), UniformBuffer_SingleFrame)
594 Объявляет — FFrontLayerTranslucencyGBufferPassUniformParameters& GBufferPassParameters = *GraphBuilder.AllocParameters<FFrontLayerTranslucencyGBufferPassUniformParameters>();
595 Вызывает SetupSceneTextureUniformParameters(GraphBuilder, &SceneTextures, View.FeatureLevel, ESceneTextureSetupMode::All, GBufferPassParameters.SceneTextures)
596 Записывает в GBufferPassParameters.OutputExtendedGBuffer значение bOutputExtendedGBuffer ? 1 : 0
600 Объявляет — FRDGTextureUAVRef TileMaskUAV = (bOutputExtendedGBuffer && FrontLayerTranslucencyData.MegaLightsTileMask) ? GraphBuilder.CreateUAV(FrontLayerTranslucencyData.MegaLightsTileMask) : nullptr;
603 Если (!TileMaskUAV)
605   Объявляет — FRDGTextureRef PlaceholderTileMask = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D(FIntPoint(1, 1), PF_R8_UINT, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_UAV), TEXT("FrontLayerTranslucency.MegaLightsTileMask.Placeholder"));
608   Записывает в TileMaskUAV значение GraphBuilder.CreateUAV(PlaceholderTileMask)
610 Записывает в GBufferPassParameters.RWMegaLightsTileMask значение TileMaskUAV
612 Записывает в PassParameters->GBufferPass значение GraphBuilder.CreateUniformBuffer(&GBufferPassParameters)
615 Вызывает Pass->BuildRenderingCommands(GraphBuilder, SceneRenderer.Scene->GPUScene, PassParameters->InstanceCullingDrawParams)
617 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("TranslucencyGBuffer"), PassParameters, ERDGPassFlags::Raster, [&View, Pass, &SceneRenderer, MeshPass, PassParameters, ViewportScale, GBufferViewRect](FRDGAsyncTask, FRHICommandList& RHICmdList) { FSceneRenderer::SetStereoViewport(RHICmdList, View, ViewportScale); Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams); })
```

<a id="sym-1529588"></a>

## RenderFrontLayerTranslucencyGBuffer::__anon717dd4ba0302

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 622 · function

```
RenderFrontLayerTranslucencyGBuffer::__anon717dd4ba0302(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 622–625

```
621 Захват лямбды — [&View, Pass, &SceneRenderer, MeshPass, PassParameters, ViewportScale, GBufferViewRect]
623 Вызывает FSceneRenderer::SetStereoViewport(RHICmdList, View, ViewportScale)
624 Вызывает Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1529589"></a>

## FDeferredShadingSceneRenderer::IsLumenFrontLayerTranslucencyEnabled

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 628 · function

```
bool FDeferredShadingSceneRenderer::IsLumenFrontLayerTranslucencyEnabled(const FViewInfo & View) const
```

AST · строки 628–634

```
630 Возвращает View.ParallelMeshDrawCommandPasses[EMeshPass::FrontLayerTranslucencyGBuffer] != nullptr && ((GetViewPipelineState(View).ReflectionsMethod == EReflectionsMethod::Lumen && Lumen::UseFrontLayerTranslucencyReflections(View)) || RayTracedTranslucency::IsEnabled(View))
```

<a id="sym-1529590"></a>

## FDeferredShadingSceneRenderer::IsMegaLightsFrontLayerTranslucencyEnabled

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 636 · function

```
bool FDeferredShadingSceneRenderer::IsMegaLightsFrontLayerTranslucencyEnabled(const FViewInfo & View) const
```

AST · строки 636–640

```
638 Возвращает View.ParallelMeshDrawCommandPasses[EMeshPass::FrontLayerTranslucencyGBuffer] != nullptr && MegaLights::UseFrontLayerTranslucencyDirectLighting(View)
```

<a id="sym-1529591"></a>

## IsFrontLayerHistoryValid

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 642 · function

```
bool IsFrontLayerHistoryValid(const FViewInfo & View)
```

AST · строки 642–648

```
644 Возвращает View.ViewState && View.ViewState->PrevFrameNumber == View.ViewState->StochasticLighting.HistoryFrameIndex && View.ViewState->StochasticLighting.FrontLayerTranslucencyDepthHistory != nullptr && View.ViewState->StochasticLighting.FrontLayerTranslucencyNormalHistory != nullptr
```

<a id="sym-1529592"></a>

## FDeferredShadingSceneRenderer::RenderFrontLayerTranslucency

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 650 · function

```
FFrontLayerTranslucencyData FDeferredShadingSceneRenderer::RenderFrontLayerTranslucency(FRDGBuilder & GraphBuilder,TArray<FViewInfo> & InViews,const FSceneTextures & SceneTextures,const TSharedPtr<FMegaLightsFrameTemporaries> & MegaLightsFrameTemporaries,bool bRenderOnlyForVSMPageMarking)
```

AST · строки 650–850

```
663 Объявляет — uint32 bNeedFrontLayerData = 0;
664 Если (bRenderOnlyForVSMPageMarking)
666   Если (IsVSMTranslucentHighQualityEnabled())
672     Объявляет — bool bValidHistory = false;
673     Объявляет — bool bWillLumenOrMegaLightsRenderFrontLayer = false;
674     Объявляет — bool bAnyViewHasFrontLayerDraws = false;
675     Перебор — for (FViewInfo& View : InViews)
677       Записывает в bValidHistory значение bValidHistory || IsFrontLayerHistoryValid(View)
678       Обновляет bWillLumenOrMegaLightsRenderFrontLayer операцией |= с IsLumenFrontLayerTranslucencyEnabled(View) || IsMegaLightsFrontLayerTranslucencyEnabled(View)
679       Обновляет bAnyViewHasFrontLayerDraws операцией |= с View.ParallelMeshDrawCommandPasses[EMeshPass::FrontLayerTranslucencyGBuffer] != nullptr
682     Если (bAnyViewHasFrontLayerDraws && !bValidHistory && !bWillLumenOrMegaLightsRenderFrontLayer)
684       Записывает в bNeedFrontLayerData значение 2
688 Иначе
691   Перебор — for (const FViewInfo& View : InViews)
693     Если (IsLumenFrontLayerTranslucencyEnabled(View) || IsMegaLightsFrontLayerTranslucencyEnabled(View))
695       Записывает в bNeedFrontLayerData значение 1
696       Выходит из ближайшего цикла или switch — break;
701 Объявляет — FFrontLayerTranslucencyData Out;
702 Если (bNeedFrontLayerData > 0)
704   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FrontLayerTranslucencyGBuffer, "FrontLayerTranslucencyGBuffer")
706   Ветка препроцессора — #if DO_CHECK
707     Объявляет — bool bAnyViewRendersPass = false;
708     Перебор — for (const FViewInfo& View : InViews)
710       Если (View.ParallelMeshDrawCommandPasses[EMeshPass::FrontLayerTranslucencyGBuffer] != nullptr)
712         Записывает в bAnyViewRendersPass значение true
713         Выходит из ближайшего цикла или switch — break;
717     Вызывает ensureMsgf(bAnyViewRendersPass, TEXT("FrontLayerTranslucencyGBuffer resources should only be created if any view will render in this pass."))
720   Объявляет — const bool bMegaLightsSupported = ShouldCompileMegaLightsShaders(ShaderPlatform);
725   Объявляет — EPixelFormat PixelFormat = GetFrontLayerTranslucencyGBufferAFormat();
726   Объявляет — FRDGTextureDesc TextureDesc(FRDGTextureDesc::Create2D(SceneTextures.Config.Extent, PixelFormat, FClearValueBinding::Transparent, TexCreate_ShaderResource | TexCreate_RenderTargetable));
727   Записывает в Out.GBufferA значение GraphBuilder.CreateTexture(TextureDesc, TEXT("FrontLayerTranslucency.GBufferA"))
730   Если (bMegaLightsSupported)
733     Объявляет — EPixelFormat PixelFormat = GetFrontLayerTranslucencyGBufferBFormat();
734     Объявляет — FRDGTextureDesc TextureDesc(FRDGTextureDesc::Create2D(SceneTextures.Config.Extent, PixelFormat, FClearValueBinding::Transparent, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_SRGB));
735     Записывает в Out.GBufferB значение GraphBuilder.CreateTexture(TextureDesc, TEXT("FrontLayerTranslucency.GBufferB"))
739     Объявляет — EPixelFormat PixelFormat = GetFrontLayerTranslucencyGBufferCFormat();
740     Объявляет — FRDGTextureDesc TextureDesc(FRDGTextureDesc::Create2D(SceneTextures.Config.Extent, PixelFormat, FClearValueBinding::Transparent, TexCreate_ShaderResource | TexCreate_RenderTargetable));
741     Записывает в Out.GBufferC значение GraphBuilder.CreateTexture(TextureDesc, TEXT("FrontLayerTranslucency.GBufferC"))
744     Если (CVarFrontLayerTranslucencyIndirectDispatch.GetValueOnRenderThread())
746       Объявляет — const FIntPoint TileGridSize = FIntPoint::DivideAndRoundUp(SceneTextures.Config.Extent, FRONT_LAYER_TILE_SIZE);
747       Объявляет — FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create2D(TileGridSize, PF_R8_UINT, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_UAV);
748       Записывает в Out.MegaLightsTileMask значение GraphBuilder.CreateTexture(TextureDesc, TEXT("FrontLayerTranslucency.MegaLightsTileMask"))
750       Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(Out.MegaLightsTileMask), 0u)
754   Записывает в Out.SceneDepth значение GraphBuilder.CreateTexture(SceneTextures.Depth.Target->Desc, TEXT("FrontLayerTranslucency.SceneDepth"))
759   Объявляет — TArray<FIntRect, SceneRenderingAllocator>& ViewRectsToClear = GraphBuilder.AllocArray<FIntRect>();
760   Вызывает ViewRectsToClear.Reserve(InViews.Num())
762   Перебор — for (const FViewInfo& View : InViews)
764     Если (bNeedFrontLayerData > 1 || IsLumenFrontLayerTranslucencyEnabled(View) || IsMegaLightsFrontLayerTranslucencyEnabled(View))
766       Вызывает ViewRectsToClear.Add(View.ViewRect)
770   Если (!ViewRectsToClear.IsEmpty())
772     Объявляет — const FGlobalShaderMap* GlobalShaderMap = InViews[0].ShaderMap;
777     Объявляет — FFrontLayerTranslucencyClearGBufferPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FFrontLayerTranslucencyClearGBufferPS::FParameters>();
778     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(Out.GBufferA, ERenderTargetLoadAction::ENoAction, 0)
779     Если (bMegaLightsSupported)
781       Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(Out.GBufferB, ERenderTargetLoadAction::ENoAction, 0)
783     Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(Out.SceneDepth, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop)
784     Записывает в PassParameters->SceneTexturesStruct значение SceneTextures.UniformBuffer
786     Объявляет — auto PixelShader = GlobalShaderMap->GetShader<FFrontLayerTranslucencyClearGBufferPS>();
788     Вызывает ClearUnusedGraphResources(PixelShader, PassParameters)
791     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearTranslucencyGBuffer"), PassParameters, ERDGPassFlags::Raster, [PassParameters, GlobalShaderMap, PixelShader, &ViewRectsToClear](FRDGAsyncTask, FRHICommandList& RHICmdList) { for (const FIntRect& ViewRect : ViewRectsToClear) { FPixelShaderUtils::DrawFullscreenPixelShader( RHICmdList, GlobalShaderMap, PixelShader, *PassParameters, ViewRect, TStaticBlendState<>::GetRHI(), TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(), TStaticDepthStencilState<true, CF_Always>::GetRHI()); } })
814   Перебор — for (FViewInfo& View : InViews)
816     Объявляет — const bool bIsLumenFrontLayerTranslucencyEnabled = IsLumenFrontLayerTranslucencyEnabled(View);
817     Объявляет — const bool bIsMegaLightsFrontLayerTranslucencyEnabled = IsMegaLightsFrontLayerTranslucencyEnabled(View);
818     Объявляет — const bool bViewNeedFrontLayer = bNeedFrontLayerData > 1 || bIsLumenFrontLayerTranslucencyEnabled || bIsMegaLightsFrontLayerTranslucencyEnabled;
820     Если (bViewNeedFrontLayer)
822       Объявляет — const bool bOutputExtendedGBuffer = bIsMegaLightsFrontLayerTranslucencyEnabled;
823       Вызывает RenderFrontLayerTranslucencyGBuffer(GraphBuilder, *this, View, SceneTextures, Out, bOutputExtendedGBuffer)
826     Записывает в View.FrontLayerTranslucency.GBufferA значение Out.GBufferA
827     Записывает в View.FrontLayerTranslucency.GBufferB значение Out.GBufferB
828     Записывает в View.FrontLayerTranslucency.GBufferC значение Out.GBufferC
829     Записывает в View.FrontLayerTranslucency.SceneDepth значение Out.SceneDepth
831     Записывает в View.FrontLayerTranslucency.RelativeDepthThreshold значение CVarFrontLayerTranslucencyDepthThreshold.GetValueOnRenderThread()
835   Если (Out.MegaLightsTileMask)
837     Вызывает Out.PerViewMegaLightsTileLists.SetNum(InViews.Num())
838     Цикл — for (int32 ViewIndex = 0; ViewIndex < InViews.Num(); ++ViewIndex)
840       Объявляет — const FViewInfo& View = InViews[ViewIndex];
841       Объявляет — const bool bIsMegaLightsFrontLayerEnabled = IsMegaLightsFrontLayerTranslucencyEnabled(View);
842       Если (bIsMegaLightsFrontLayerEnabled)
844         Вызывает BuildMegaLightsTileList(GraphBuilder, View, Out.MegaLightsTileMask, Out.PerViewMegaLightsTileLists[ViewIndex])
849 Возвращает Out
```

<a id="sym-1529593"></a>

## FDeferredShadingSceneRenderer::RenderFrontLayerTranslucency::__anon717dd4ba0402

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 796 · function

```
FDeferredShadingSceneRenderer::RenderFrontLayerTranslucency::__anon717dd4ba0402(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 796–809

```
795 Захват лямбды — [PassParameters, GlobalShaderMap, PixelShader, &ViewRectsToClear]
797 Перебор — for (const FIntRect& ViewRect : ViewRectsToClear)
799   Вызывает FPixelShaderUtils::DrawFullscreenPixelShader( RHICmdList, GlobalShaderMap, PixelShader, *PassParameters, ViewRect, TStaticBlendState<>::GetRHI(), TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(), TStaticDepthStencilState<true, CF_Always>::GetRHI())
```

<a id="sym-1529594"></a>

## FDeferredShadingSceneRenderer::RenderLumenFrontLayerTranslucencyReflections

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 852 · function

```
void FDeferredShadingSceneRenderer::RenderLumenFrontLayerTranslucencyReflections(FRDGBuilder & GraphBuilder,FViewInfo & View,const FSceneTextures & SceneTextures,FLumenSceneFrameTemporaries & LumenFrameTemporaries,const FFrontLayerTranslucencyData & FrontLayerTranslucencyData)
```

AST · строки 852–890

```
859 Если (!RayTracedTranslucency::IsEnabled(View))
861   Вызывает check(FrontLayerTranslucencyData.IsValid())
863   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "LumenFrontLayerTranslucencyReflections")
865   Объявляет — FLumenMeshSDFGridParameters MeshSDFGridParameters;
866   Объявляет — LumenRadianceCache::FRadianceCacheInterpolationParameters RadianceCacheParameters;
868   Объявляет — FLumenReflectionsConfig LumenReflectionsConfig;
869   Записывает в LumenReflectionsConfig.FrontLayerTranslucencyData значение &FrontLayerTranslucencyData
871   Объявляет — FRDGTextureRef ReflectionTexture = RenderLumenReflections( GraphBuilder, View, SceneTextures, LumenFrameTemporaries, MeshSDFGridParameters, RadianceCacheParameters, ELumenReflectionPass::FrontLayerTranslucency, LumenReflectionsConfig, ERDGPassFlags::Compute);
882   Записывает в View.FrontLayerTranslucency.bReflectionEnabled значение true
883   Записывает в View.FrontLayerTranslucency.Reflection значение ReflectionTexture
885   Объявляет — extern float GetLumenReflectionSpecularScale();
886   Объявляет — extern float GetLumenReflectionContrast();
887   Записывает в View.FrontLayerTranslucency.SpecularScale значение GetLumenReflectionSpecularScale()
888   Записывает в View.FrontLayerTranslucency.Contrast значение GetLumenReflectionContrast()
```

<a id="sym-1529595"></a>

## GetFrontLayerTranslucencyGBufferParameters

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 892 · function

```
FFrontLayerTranslucencyGBufferParameters GetFrontLayerTranslucencyGBufferParameters(const FFrontLayerTranslucencyData & FrontLayerTranslucencyData)
```

AST · строки 892–901

```
894 Объявляет — FFrontLayerTranslucencyGBufferParameters Parameters;
895 Записывает в Parameters.FrontLayerTranslucencySceneDepth значение FrontLayerTranslucencyData.SceneDepth
896 Записывает в Parameters.FrontLayerTranslucencyGBufferA значение FrontLayerTranslucencyData.GBufferA
897 Записывает в Parameters.FrontLayerTranslucencyGBufferB значение FrontLayerTranslucencyData.GBufferB
898 Записывает в Parameters.FrontLayerTranslucencyGBufferC значение FrontLayerTranslucencyData.GBufferC
900 Возвращает Parameters
```

<a id="sym-1529596"></a>

## GetFrontLayerTranslucencyParameters

Source/Runtime/Renderer/Private/FrontLayerTranslucency.cpp, строка 903 · function

```
FFrontLayerTranslucencyParameters GetFrontLayerTranslucencyParameters(FRDGBuilder & GraphBuilder,const FFrontLayerTranslucency & FrontLayerTranslucency)
```

AST · строки 903–923

```
908 Объявляет — FFrontLayerTranslucencyParameters Parameters;
909 Записывает в Parameters.ReflectionEnabled значение FrontLayerTranslucency.bReflectionEnabled ? 1 : 0
910 Записывает в Parameters.DirectLightingEnabled значение FrontLayerTranslucency.bDirectLightingEnabled ? 1 : 0
911 Записывает в Parameters.SpecularOnly значение FrontLayerTranslucency.bSpecularOnly ? 1 : 0
912 Записывает в Parameters.RelativeDepthThreshold значение FrontLayerTranslucency.RelativeDepthThreshold
913 Записывает в Parameters.Reflection значение OrBlack2DArrayIfNull(GraphBuilder, FrontLayerTranslucency.Reflection)
914 Записывает в Parameters.DirectLighting значение OrBlack2DArrayIfNull(GraphBuilder, FrontLayerTranslucency.DirectLighting)
915 Записывает в Parameters.GBufferA значение OrBlack2DIfNull(GraphBuilder, FrontLayerTranslucency.GBufferA)
916 Записывает в Parameters.GBufferB значение OrBlack2DIfNull(GraphBuilder, FrontLayerTranslucency.GBufferB)
917 Записывает в Parameters.GBufferC значение OrBlack2DIfNull(GraphBuilder, FrontLayerTranslucency.GBufferC)
918 Записывает в Parameters.SceneDepth значение OrBlack2DIfNull(GraphBuilder, FrontLayerTranslucency.SceneDepth)
919 Записывает в Parameters.SpecularScale значение FrontLayerTranslucency.SpecularScale
920 Записывает в Parameters.Contrast значение FrontLayerTranslucency.Contrast
922 Возвращает Parameters
```

<a id="sym-1529597"></a>

## FFrontLayerTranslucencyData::IsValid

Source/Runtime/Renderer/Private/FrontLayerTranslucency.h, строка 24 · function

```
bool FFrontLayerTranslucencyData::IsValid() const
```

Результат определяет оператор != для левого операнда SceneDepth и правого операнда nullptr.

AST · строки 24–24

```
24 Возвращает SceneDepth != nullptr
```

<a id="sym-1529598"></a>

## SHADER_PARAMETER_RDG_TEXTURE

Source/Runtime/Renderer/Private/FrontLayerTranslucency.h, строка 41 · prototype

```
FFrontLayerTranslucencyGBufferParameters, SHADER_PARAMETER_RDG_TEXTURE(Texture2D,FrontLayerTranslucencyGBufferA)
```

[Одноимённые определения макроса](macros.md#macro-1782)

<a id="sym-1529599"></a>

## SHADER_PARAMETER_RDG_TEXTURE

Source/Runtime/Renderer/Private/FrontLayerTranslucency.h, строка 68 · prototype

```
FFrontLayerTranslucencyParameters, SHADER_PARAMETER_RDG_TEXTURE(Texture2DArray,Reflection)
```

[Одноимённые определения макроса](macros.md#macro-1782)

<a id="sym-1529600"></a>

## CanMaterialRenderInFrontLayerTranslucencyGBufferPass

Source/Runtime/Renderer/Private/FrontLayerTranslucency.h, строка 87 · prototype

```
bool CanMaterialRenderInFrontLayerTranslucencyGBufferPass(const FScene & Scene,const FSceneViewFamily & ViewFamily,const FPrimitiveSceneProxy & PrimitiveSceneProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529575)

<a id="sym-1529601"></a>

## ShouldRenderFrontLayerTranslucency

Source/Runtime/Renderer/Private/FrontLayerTranslucency.h, строка 93 · prototype

```
bool ShouldRenderFrontLayerTranslucency(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529556)

<a id="sym-1529602"></a>

## Froxel::MakeSharedParameters

Source/Runtime/Renderer/Private/Froxel/Froxel.cpp, строка 11 · function

```
FSharedParameters Froxel::MakeSharedParameters(const FViewInfo & View)
```

AST · строки 11–73

```
13 Объявляет — const float FroxelTileSize = float(FRenderer::TileSize);
15 Объявляет — FVector2f ViewSize = FVector2f(View.ViewRect.Size());
18 Объявляет — const float DepthStretchFactor = 1.0f;
20 Объявляет — const FMatrix& ViewToClip = View.ViewMatrices.GetViewToClip();
22 Объявляет — FVector2f AbsClipTileSize = FVector2f(FroxelTileSize * 2.0f) / ViewSize;
23 Объявляет — FVector2f ProjScaleXY = FVector2f(static_cast<float>(ViewToClip.M[0][0]), static_cast<float>(ViewToClip.M[1][1]));
24 Объявляет — FVector2f RadiusXY = AbsClipTileSize / ProjScaleXY;
25 Объявляет — float RadiusScreen = FMath::Min(RadiusXY.X, RadiusXY.Y) * DepthStretchFactor;
28 Объявляет — const bool bIsOrtho = !View.ViewMatrices.IsPerspectiveProjection();
30 Объявляет — const float FroxelNear = static_cast<float>(ViewToClip.M[3][3] - ViewToClip.M[3][2]) / (ViewToClip.M[2][2] - ViewToClip.M[2][3]);
31 Объявляет — float FarPlane = FroxelNear - 1.0f / static_cast<float>(ViewToClip.M[2][2]);
33 Объявляет — float DepthScale = ViewToClip.M[2][3] * RadiusScreen;
34 Объявляет — FSharedParameters FroxelParameters;
35 Записывает в FroxelParameters.FroxelNear значение FroxelNear
36 Записывает в FroxelParameters.FroxelDepthScale1 значение DepthScale + 1.0f
37 Записывает в FroxelParameters.FroxelRecNearScale значение 1.0f / FroxelNear
38 Записывает в FroxelParameters.FroxelRecLog2DepthScale1 значение 1.0f / FMath::Log2(1.0f + DepthScale)
39 Записывает в FroxelParameters.FroxelRadius значение RadiusScreen
40 Записывает в FroxelParameters.FroxelInvRadius значение 1.0f / RadiusScreen
41 Записывает в FroxelParameters.bFroxelIsOrtho значение bIsOrtho
44 Записывает в FroxelParameters.FroxelArgsStride значение FRenderer::ArgsStride
45 Записывает в FroxelParameters.FroxelArgsOffset значение 0
47 Если (bIsOrtho)
49   Записывает в FroxelParameters.FroxelViewToClipTransformScale значение ViewToClip.M[2][2]
50   Записывает в FroxelParameters.FroxelClipToViewTransformScale значение 1.0f / ViewToClip.M[2][2]
51   Записывает в FroxelParameters.FroxelClipToViewTransformBias значение -ViewToClip.M[3][2] / ViewToClip.M[2][2]
53 Иначе
55   Записывает в FroxelParameters.FroxelViewToClipTransformScale значение ViewToClip.M[3][2]
56   Записывает в FroxelParameters.FroxelClipToViewTransformScale значение 1.0f / ViewToClip.M[3][2]
57   Записывает в FroxelParameters.FroxelClipToViewTransformBias значение -ViewToClip.M[2][2] / ViewToClip.M[3][2]
60 Объявляет — const FVector2f ClipTileSize = FVector2f(AbsClipTileSize.X, -AbsClipTileSize.Y);
61 Объявляет — const FVector2f ClipSpaceMin = FVector2f(-1.0f, 1.0f);
63 Объявляет — const FMatrix& ClipToView = View.ViewMatrices.GetClipToView();
64 Объявляет — const FVector2f ClipToViewScale = FVector2f(ClipToView.M[0][0], ClipToView.M[1][1]);
65 Объявляет — FVector2f FroxelToViewScale = ClipTileSize * ClipToViewScale;
66 Объявляет — FVector2f FroxelToViewBias = ClipSpaceMin * ClipToViewScale;
67 Записывает в FroxelParameters.FroxelToViewScaleBias значение FVector4f(FroxelToViewScale, FroxelToViewBias)
69 Записывает в FroxelParameters.FroxelToClipScaleBias значение FVector4f(ClipTileSize, ClipSpaceMin)
70 Записывает в FroxelParameters.FroxelClipToViewScale значение ClipToViewScale
72 Возвращает FroxelParameters
```

<a id="sym-1529603"></a>

## Froxel::FRenderer::FRenderer

Source/Runtime/Renderer/Private/Froxel/Froxel.cpp, строка 75 · function

```
Froxel::FRenderer::FRenderer(bool bIsEnabled,FRDGBuilder & GraphBuilder,const TArray<FViewInfo> & InViews)
```

AST · строки 75–95

```
77 Если (!bIsEnabled)
79   Завершает вызов без значения
82 Перебор — for (const FViewInfo& View : InViews)
84   Объявляет — FSharedParameters FroxelParameters = MakeSharedParameters(View);
87   Объявляет — int32 MaxNumFroxels = View.ViewRect.Area();
88   Объявляет — FRDGBuffer* FroxelsRDG = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(FPackedFroxel), MaxNumFroxels), TEXT("r.Froxels"));
90   Объявляет — FRDGBuffer* FroxelArgsRDG = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc(4), TEXT("r.FroxelArgs"));
91   Вызывает AddClearIndirectDispatchArgs1DPass(GraphBuilder, View.GetFeatureLevel(), FroxelArgsRDG, 1u, ArgsStride)
93   Вызывает Views.Emplace(FViewData{this, FroxelsRDG, FroxelArgsRDG, FroxelParameters})
```

<a id="sym-1529604"></a>

## Froxel::FViewData::GetBuilderParameters

Source/Runtime/Renderer/Private/Froxel/Froxel.cpp, строка 97 · function

```
FBuilderParameters Froxel::FViewData::GetBuilderParameters(FRDGBuilder & GraphBuilder) const
```

AST · строки 97–104

```
99 Объявляет — FBuilderParameters BuilderParameters;
100 Записывает в BuilderParameters.FroxelParameters значение SharedParameters
101 Записывает в BuilderParameters.OutFroxels значение GraphBuilder.CreateUAV(FroxelsRDG)
102 Записывает в BuilderParameters.OutFroxelArgs значение GraphBuilder.CreateUAV(FroxelArgsRDG)
103 Возвращает BuilderParameters
```

<a id="sym-1529605"></a>

## Froxel::FViewData::GetShaderParameters

Source/Runtime/Renderer/Private/Froxel/Froxel.cpp, строка 106 · function

```
FParameters Froxel::FViewData::GetShaderParameters(FRDGBuilder & GraphBuilder) const
```

AST · строки 106–113

```
108 Объявляет — FParameters Parameters;
109 Записывает в Parameters.FroxelParameters значение SharedParameters
110 Записывает в Parameters.Froxels значение GraphBuilder.CreateSRV(FroxelsRDG)
111 Записывает в Parameters.FroxelArgs значение GraphBuilder.CreateSRV(FroxelArgsRDG)
112 Возвращает Parameters
```

<a id="sym-1529606"></a>

## Froxel::SHADER_PARAMETER

Source/Runtime/Renderer/Private/Froxel/Froxel.h, строка 20 · prototype

```
FSharedParameters, Froxel::SHADER_PARAMETER(FVector4f,FroxelToViewScaleBias)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1529607"></a>

## Froxel::FViewData::GetBuilderParameters

Source/Runtime/Renderer/Private/Froxel/Froxel.h, строка 62 · prototype

```
FBuilderParameters Froxel::FViewData::GetBuilderParameters(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529604)

<a id="sym-1529608"></a>

## Froxel::FViewData::GetShaderParameters

Source/Runtime/Renderer/Private/Froxel/Froxel.h, строка 64 · prototype

```
FParameters Froxel::FViewData::GetShaderParameters(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529605)

<a id="sym-1529609"></a>

## Froxel::FRenderer::FRenderer

Source/Runtime/Renderer/Private/Froxel/Froxel.h, строка 77 · function

```
Froxel::FRenderer::FRenderer()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1529610"></a>

## Froxel::FRenderer::FRenderer

Source/Runtime/Renderer/Private/Froxel/Froxel.h, строка 78 · prototype

```
Froxel::FRenderer::FRenderer(bool bIsEnabled,FRDGBuilder & GraphBuilder,const TArray<FViewInfo> & Views)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529603)

<a id="sym-1529611"></a>

## Froxel::FRenderer::GetView

Source/Runtime/Renderer/Private/Froxel/Froxel.h, строка 80 · function

```
const FViewData * Froxel::FRenderer::GetView(int32 ViewIndex) const
```

AST · строки 80–80

```
80 Возвращает Views.IsValidIndex(ViewIndex) ? &Views[ViewIndex] : nullptr
```

<a id="sym-1529612"></a>

## Froxel::FRenderer::IsEnabled

Source/Runtime/Renderer/Private/Froxel/Froxel.h, строка 82 · function

```
bool Froxel::FRenderer::IsEnabled() const
```

AST · строки 82–82

```
82 Возвращает !Views.IsEmpty()
```

<a id="sym-1529613"></a>

## GetFroxelGridUVMaxForSampling

Source/Runtime/Renderer/Private/Froxel/FroxelGridUtils.cpp, строка 6 · function

```
FVector2f GetFroxelGridUVMaxForSampling(const FVector2f & ViewRectSize,FIntVector ResourceGridSize,int32 ResourceGridPixelSize)
```

AST · строки 6–11

```
8 Объявляет — float ViewRectSizeXSafe = FMath::DivideAndRoundUp<int32>(int32(ViewRectSize.X), ResourceGridPixelSize) * ResourceGridPixelSize - (ResourceGridPixelSize / 2 + 1);
9 Объявляет — float ViewRectSizeYSafe = FMath::DivideAndRoundUp<int32>(int32(ViewRectSize.Y), ResourceGridPixelSize) * ResourceGridPixelSize - (ResourceGridPixelSize / 2 + 1);
10 Возвращает FVector2f(ViewRectSizeXSafe, ViewRectSizeYSafe) / (FVector2f(ResourceGridSize.X, ResourceGridSize.Y) * ResourceGridPixelSize)
```

<a id="sym-1529614"></a>

## GetFroxelGridPrevUVMaxForTemporalBlend

Source/Runtime/Renderer/Private/Froxel/FroxelGridUtils.cpp, строка 13 · function

```
FVector2f GetFroxelGridPrevUVMaxForTemporalBlend(const FVector2f & ViewRectSize,FIntVector ResourceGridSize,int32 ResourceGridPixelSize)
```

AST · строки 13–18

```
15 Объявляет — float ViewRectSizeXSafe = FMath::DivideAndRoundUp<int32>(int32(ViewRectSize.X), ResourceGridPixelSize) * ResourceGridPixelSize;
16 Объявляет — float ViewRectSizeYSafe = FMath::DivideAndRoundUp<int32>(int32(ViewRectSize.Y), ResourceGridPixelSize) * ResourceGridPixelSize;
17 Возвращает FVector2f(ViewRectSizeXSafe, ViewRectSizeYSafe) / (FVector2f(ResourceGridSize.X, ResourceGridSize.Y) * ResourceGridPixelSize)
```

<a id="sym-1529615"></a>

## GetFroxelGridSize

Source/Runtime/Renderer/Private/Froxel/FroxelGridUtils.cpp, строка 20 · function

```
FIntVector GetFroxelGridSize(const FIntPoint & TargetResolution,int32 & InOutGridPixelSize,int32 GridSizeZ)
```

AST · строки 20–31

```
22 Объявляет — FIntPoint GridSizeXY = FIntPoint::DivideAndRoundUp(TargetResolution, InOutGridPixelSize);
23 Если (GridSizeXY.X > GMaxVolumeTextureDimensions || GridSizeXY.Y > GMaxVolumeTextureDimensions)
25   Объявляет — float PixelSizeX = (float)TargetResolution.X / GMaxVolumeTextureDimensions;
26   Объявляет — float PixelSizeY = (float)TargetResolution.Y / GMaxVolumeTextureDimensions;
27   Записывает в InOutGridPixelSize значение FMath::Max(FMath::CeilToInt(PixelSizeX), FMath::CeilToInt(PixelSizeY))
28   Записывает в GridSizeXY значение FIntPoint::DivideAndRoundUp(TargetResolution, InOutGridPixelSize)
30 Возвращает FIntVector(GridSizeXY.X, GridSizeXY.Y, GridSizeZ)
```

<a id="sym-1529616"></a>

## GetFroxelGridUVMaxForSampling

Source/Runtime/Renderer/Private/Froxel/FroxelGridUtils.h, строка 7 · prototype

```
FVector2f GetFroxelGridUVMaxForSampling(const FVector2f & ViewRectSize,FIntVector ResourceGridSize,int32 ResourceGridPixelSize)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529613)

<a id="sym-1529617"></a>

## GetFroxelGridPrevUVMaxForTemporalBlend

Source/Runtime/Renderer/Private/Froxel/FroxelGridUtils.h, строка 8 · prototype

```
FVector2f GetFroxelGridPrevUVMaxForTemporalBlend(const FVector2f & ViewRectSize,FIntVector ResourceGridSize,int32 ResourceGridPixelSize)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529614)

<a id="sym-1529618"></a>

## GetFroxelGridSize

Source/Runtime/Renderer/Private/Froxel/FroxelGridUtils.h, строка 10 · prototype

```
FIntVector GetFroxelGridSize(const FIntPoint & TargetResolution,int32 & InOutGridPixelSize,int32 GridSizeZ)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529615)

<a id="sym-1529619"></a>

## FPostProcessBenchmarkPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 38 · prototype

```
FPostProcessBenchmarkPS::DECLARE_SHADER_TYPE(FPostProcessBenchmarkPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1529620"></a>

## FPostProcessBenchmarkPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 40 · function

```
bool FPostProcessBenchmarkPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 40–43

```
42 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) || Parameters.Platform == SP_PCD3D_ES3_1
```

<a id="sym-1529621"></a>

## FPostProcessBenchmarkPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 45 · function

```
void FPostProcessBenchmarkPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 45–49

```
47 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
48 Вызывает OutEnvironment.SetDefine(TEXT("PS_METHOD"), PsMethod)
```

<a id="sym-1529622"></a>

## FPostProcessBenchmarkPS::FPostProcessBenchmarkPS

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 52 · function

```
FPostProcessBenchmarkPS::FPostProcessBenchmarkPS()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1529623"></a>

## FPostProcessBenchmarkPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 55 · prototype

```
FPostProcessBenchmarkPS::LAYOUT_FIELD(FShaderResourceParameter,InputTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1529624"></a>

## FPostProcessBenchmarkPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 56 · prototype

```
FPostProcessBenchmarkPS::LAYOUT_FIELD(FShaderResourceParameter,InputTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1529625"></a>

## FPostProcessBenchmarkPS::FPostProcessBenchmarkPS

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 59 · function

```
FPostProcessBenchmarkPS::FPostProcessBenchmarkPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 59–64

```
60 Инициализирует — : FGlobalShader(Initializer)
62 Вызывает InputTexture.Bind(Initializer.ParameterMap,TEXT("InputTexture"))
63 Вызывает InputTextureSampler.Bind(Initializer.ParameterMap,TEXT("InputTextureSampler"))
```

<a id="sym-1529626"></a>

## FPostProcessBenchmarkPS::SetParameters

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 66 · function

```
void FPostProcessBenchmarkPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,TRefCountPtr<IPooledRenderTarget> & Src)
```

AST · строки 66–71

```
68 Вызывает FGlobalShader::SetParameters<FViewUniformShaderParameters>(BatchedParameters, View.ViewUniformBuffer)
70 Вызывает SetTextureParameter(BatchedParameters, InputTexture, InputTextureSampler, TStaticSamplerState<>::GetRHI(), Src->GetRHI())
```

<a id="sym-1529627"></a>

## FPostProcessBenchmarkPS::GetSourceFilename

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 73 · function

```
const TCHAR * FPostProcessBenchmarkPS::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Engine/Private/GPUBenchmark.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает TEXT("/Engine/Private/GPUBenchmark.usf")
```

<a id="sym-1529628"></a>

## FPostProcessBenchmarkPS::GetFunctionName

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 78 · function

```
const TCHAR * FPostProcessBenchmarkPS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "MainPS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает TEXT("MainPS")
```

<a id="sym-1529629"></a>

## FPostProcessBenchmarkVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 96 · prototype

```
FPostProcessBenchmarkVS::DECLARE_SHADER_TYPE(FPostProcessBenchmarkVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1529630"></a>

## FPostProcessBenchmarkVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 99 · function

```
bool FPostProcessBenchmarkVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–102

```
101 Возвращает true
```

<a id="sym-1529631"></a>

## FPostProcessBenchmarkVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 104 · function

```
void FPostProcessBenchmarkVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 104–108

```
106 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
107 Вызывает OutEnvironment.SetDefine(TEXT("VS_METHOD"), VsMethod)
```

<a id="sym-1529632"></a>

## FPostProcessBenchmarkVS::FPostProcessBenchmarkVS

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 111 · function

```
FPostProcessBenchmarkVS::FPostProcessBenchmarkVS()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1529633"></a>

## FPostProcessBenchmarkVS::FPostProcessBenchmarkVS

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 114 · function

```
FPostProcessBenchmarkVS::FPostProcessBenchmarkVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 114–117

```
114 Инициализирует — : FGlobalShader(Initializer)
116 Пустое тело функции.
```

<a id="sym-1529634"></a>

## FPostProcessBenchmarkVS::SetParameters

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 119 · function

```
void FPostProcessBenchmarkVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View)
```

AST · строки 119–122

```
121 Вызывает FGlobalShader::SetParameters<FViewUniformShaderParameters>(BatchedParameters, View.ViewUniformBuffer)
```

<a id="sym-1529635"></a>

## FBenchmarkVertex::FBenchmarkVertex

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 141 · function

```
FBenchmarkVertex::FBenchmarkVertex(uint32 VertexID)
```

AST · строки 141–147

```
142 Инициализирует — : Arg0(VertexID, 0.0f, 0.0f, 0.0f) , Arg1() , Arg2() , Arg3() , Arg4()
147 Пустое тело функции.
```

<a id="sym-1529636"></a>

## FVertexThroughputDeclaration::InitRHI

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 154 · function

```
void FVertexThroughputDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 154–166

```
156 Объявляет — FVertexDeclarationElementList Elements = { { 0, 0 * sizeof(FVector4f), VET_Float4, 0, sizeof(FBenchmarkVertex) }, { 0, 1 * sizeof(FVector4f), VET_Float4, 1, sizeof(FBenchmarkVertex) }, { 0, 2 * sizeof(FVector4f), VET_Float4, 2, sizeof(FBenchmarkVertex) }, { 0, 3 * sizeof(FVector4f), VET_Float4, 3, sizeof(FBenchmarkVertex) }, { 0, 4 * sizeof(FVector4f), VET_Float4, 4, sizeof(FBenchmarkVertex) }, };
165 Записывает в DeclRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1529637"></a>

## FVertexThroughputDeclaration::ReleaseRHI

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 168 · function

```
void FVertexThroughputDeclaration::ReleaseRHI()
```

Выполняет присваивание DeclRHI из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в DeclRHI значение nullptr
```

<a id="sym-1529638"></a>

## RunBenchmarkShader

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 177 · function

```
void RunBenchmarkShader(FRHICommandList & RHICmdList,FRHIBuffer * VertexThroughputBuffer,const FSceneView & View,TRefCountPtr<IPooledRenderTarget> & Src,float WorkScale)
```

AST · строки 177–252

```
179 Объявляет — auto ShaderMap = GetGlobalShaderMap(View.GetFeatureLevel());
181 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
182 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
183 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
184 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
185 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
187 Объявляет — TShaderMapRef<FPostProcessBenchmarkVS<VsMethod>> VertexShader(ShaderMap);
188 Объявляет — TShaderMapRef<FPostProcessBenchmarkPS<PsMethod>> PixelShader(ShaderMap);
190 Объявляет — bool bVertexTest = VsMethod != 0;
191 Объявляет — FRHIVertexDeclaration* VertexDeclaration = bVertexTest ? GVertexThroughputDeclaration.DeclRHI : GFilterVertexDeclaration.VertexDeclarationRHI;
195 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение VertexDeclaration
196 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
197 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
198 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
200 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
202 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, View, Src)
203 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, View)
205 Если (bVertexTest)
209   Объявляет — uint32 TotalNumPrimitives = FMath::CeilToInt(GBenchmarkPrimitives * WorkScale);
210   Объявляет — uint32 TotalNumVertices = TotalNumPrimitives * 3;
212   Цикл с условием — while (TotalNumVertices != 0)
214     Объявляет — uint32 VerticesThisPass = FMath::Min(TotalNumVertices, GBenchmarkVertices);
215     Объявляет — uint32 PrimitivesThisPass = VerticesThisPass / 3;
217     Вызывает RHICmdList.SetStreamSource(0, VertexThroughputBuffer, 0)
219     Вызывает RHICmdList.DrawPrimitive(0, PrimitivesThisPass, 1)
221     Обновляет TotalNumVertices операцией -= с VerticesThisPass
224 Иначе
229   Объявляет — float TotalHeight = GBenchmarkResolution * WorkScale;
232   Объявляет — uint32 PassCount = (uint32)FMath::CeilToFloat(TotalHeight / GBenchmarkResolution);
234   Цикл — for (uint32 i = 0; i < PassCount; ++i)
236     Объявляет — float Top = i * GBenchmarkResolution;
237     Объявляет — float Bottom = FMath::Min(Top + GBenchmarkResolution, TotalHeight);
238     Объявляет — float LocalHeight = Bottom - Top;
240     Вызывает DrawRectangle( RHICmdList, 0, 0, GBenchmarkResolution, LocalHeight, 0, 0, GBenchmarkResolution, LocalHeight, FIntPoint(GBenchmarkResolution, GBenchmarkResolution), FIntPoint(GBenchmarkResolution, GBenchmarkResolution), VertexShader, EDRF_Default)
```

<a id="sym-1529639"></a>

## RunBenchmarkShader

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 254 · function

```
void RunBenchmarkShader(FRHICommandListImmediate & RHICmdList,FRHIBuffer * VertexThroughputBuffer,const FSceneView & View,uint32 MethodId,TRefCountPtr<IPooledRenderTarget> & Src,float WorkScale)
```

AST · строки 254–270

```
256 Вызывает SCOPED_DRAW_EVENTF(RHICmdList, Benchmark, TEXT("Benchmark Method:%d"), MethodId)
258 Выбор ветви — switch(MethodId)
260   Ветка 0
260     Вызывает RunBenchmarkShader<0, 0>(RHICmdList, VertexThroughputBuffer, View, Src, WorkScale)
260     Завершает вызов без значения
261   Ветка 1
261     Вызывает RunBenchmarkShader<0, 1>(RHICmdList, VertexThroughputBuffer, View, Src, WorkScale)
261     Завершает вызов без значения
262   Ветка 2
262     Вызывает RunBenchmarkShader<0, 2>(RHICmdList, VertexThroughputBuffer, View, Src, WorkScale)
262     Завершает вызов без значения
263   Ветка 3
263     Вызывает RunBenchmarkShader<0, 3>(RHICmdList, VertexThroughputBuffer, View, Src, WorkScale)
263     Завершает вызов без значения
264   Ветка 4
264     Вызывает RunBenchmarkShader<0, 4>(RHICmdList, VertexThroughputBuffer, View, Src, WorkScale)
264     Завершает вызов без значения
265   Ветка 5
265     Вызывает RunBenchmarkShader<1, 5>(RHICmdList, VertexThroughputBuffer, View, Src, WorkScale)
265     Завершает вызов без значения
266   Ветка 6
266     Вызывает RunBenchmarkShader<2, 5>(RHICmdList, nullptr, View, Src, WorkScale)
266     Завершает вызов без значения
267   Ветка default
268     Вызывает check(0)
```

<a id="sym-1529640"></a>

## FTimingSeries::Init

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 278 · function

```
void FTimingSeries::Init(uint32 ArraySize)
```

AST · строки 278–283

```
280 Вызывает check(ArraySize > 0)
282 Вызывает TimingValues.AddZeroed(ArraySize)
```

<a id="sym-1529641"></a>

## FTimingSeries::SetEntry

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 286 · function

```
void FTimingSeries::SetEntry(uint32 Index,float TimingValue)
```

AST · строки 286–291

```
288 Вызывает check(Index < (uint32)TimingValues.Num())
290 Записывает в TimingValues[Index] значение TimingValue
```

<a id="sym-1529642"></a>

## FTimingSeries::GetEntry

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 294 · function

```
float FTimingSeries::GetEntry(uint32 Index) const
```

AST · строки 294–299

```
296 Вызывает check(Index < (uint32)TimingValues.Num())
298 Возвращает TimingValues[Index]
```

<a id="sym-1529643"></a>

## FTimingSeries::ComputeValue

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 302 · function

```
float FTimingSeries::ComputeValue(float & OutConfidence) const
```

AST · строки 302–349

```
304 Объявляет — float Ret = 0.0f;
306 Объявляет — TArray<float> SortedValues;
309 Объявляет — uint32 StartIndex = TimingValues.Num() / 3;
311 Цикл — for(uint32 Index = StartIndex; Index < (uint32)TimingValues.Num(); ++Index)
313   Вызывает SortedValues.Add(TimingValues[Index])
315 Вызывает SortedValues.Sort()
318 Записывает в OutConfidence значение 0.0f
320 Объявляет — uint32 Passes = 10;
323 Цикл — for(uint32 Pass = 0; Pass < Passes; ++Pass)
326   Объявляет — float Alpha = (Pass + 1) / (float)Passes;
328   Объявляет — int32 MidIndex = SortedValues.Num() / 2;
329   Объявляет — int32 FromIndex = (int32)FMath::Lerp(MidIndex, 0, Alpha);
330   Объявляет — int32 ToIndex = (int32)FMath::Lerp(MidIndex, SortedValues.Num(), Alpha);
332   Объявляет — float Delta = 0.0f;
333   Объявляет — float Confidence = 0.0f;
335   Объявляет — float TimingValue = ComputeTimingFromSortedRange(FromIndex, ToIndex, SortedValues, Delta, Confidence);
338   Если (Pass > 0 && Delta > TimingValue * 0.5f)
341     Выходит из ближайшего цикла или switch — break;
344   Записывает в OutConfidence значение Confidence
345   Записывает в Ret значение TimingValue
348 Возвращает Ret
```

<a id="sym-1529644"></a>

## FTimingSeries::ComputeTimingFromSortedRange

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 357 · function

```
float FTimingSeries::ComputeTimingFromSortedRange(int32 FromIndex,int32 ToIndex,const TArray<float> & SortedValues,float & OutDelta,float & OutConfidence)
```

AST · строки 357–390

```
359 Объявляет — float ValidSum = 0;
360 Объявляет — uint32 ValidCount = 0;
361 Объявляет — float Min = FLT_MAX;
362 Объявляет — float Max = -FLT_MAX;
364 Цикл — for(int32 Index = FromIndex; Index < ToIndex; ++Index)
366   Объявляет — float Value = SortedValues[Index];
368   Записывает в Min значение FMath::Min(Min, Value)
369   Записывает в Max значение FMath::Max(Max, Value)
371   Обновляет ValidSum операцией += с Value
372   Операция — ++ValidCount
376 Если (ValidCount)
378   Записывает в OutDelta значение (Max - Min) * 0.5f
380   Записывает в OutConfidence значение 100.0f * ValidCount / (float)SortedValues.Num()
382   Возвращает ValidSum / ValidCount
384 Иначе
386   Записывает в OutDelta значение 0.0f
387   Записывает в OutConfidence значение 0.0f
388   Возвращает 0.0f
```

<a id="sym-1529645"></a>

## RendererGPUBenchmark

Source/Runtime/Renderer/Private/GPUBenchmark.cpp, строка 395 · function

```
void RendererGPUBenchmark(FRHICommandListImmediate & RHICmdList,FSynthBenchmarkResults & InOut,const FSceneView & View,float WorkScale,bool bDebugOut)
```

AST · строки 395–637

```
397 Вызывает check(IsInRenderingThread())
399 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
400 Вызывает MeasureLongGPUTaskExecutionTime(RHICmdList)
401 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
403 Объявляет — TArray<FBenchmarkVertex> Vertices;
404 Вызывает Vertices.Reserve(GBenchmarkVertices)
405 Цикл — for (uint32 Index = 0; Index < GBenchmarkVertices; ++Index)
407   Вызывает Vertices.Emplace(Index)
410 Объявляет — FBufferRHIRef VertexBuffer = UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("RendererGPUBenchmark"), EBufferUsageFlags::Static, MakeConstArrayView(Vertices));
413 Объявляет — TRefCountPtr<IPooledRenderTarget> RTItems[2];
415 Объявляет — FPooledRenderTargetDesc Desc(FPooledRenderTargetDesc::Create2DDesc(FIntPoint(GBenchmarkResolution, GBenchmarkResolution), PF_B8G8R8A8, FClearValueBinding::None, TexCreate_None, TexCreate_RenderTargetable | TexCreate_ShaderResource, false));
417 Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, Desc, RTItems[0], TEXT("Benchmark0"))
418 Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, Desc, RTItems[1], TEXT("Benchmark1"))
423 Объявляет — const uint32 IterationCount = 70;
424 Объявляет — const uint32 MethodCount = UE_ARRAY_COUNT(InOut.GPUStats);
426 Операция — enum class EMethodType { Vertex, Pixel }
432 Операция — struct FBenchmarkMethod { const TCHAR* Desc; float IndexNormalizedTime; const TCHAR* ValueType; float Weight; EMethodType Type; }
441 Объявляет — const FBenchmarkMethod Methods[] = { // e.g. on NV670: Method3 (mostly fill rate )-> 26GP/s (seems realistic) // reference: http://en.wikipedia.org/wiki/Comparison_of_Nvidia_graphics_processing_units theoretical: 29.3G/s { TEXT("ALUHeavyNoise"), 1.0f / 4.601f, TEXT("s/GigaPix"), 1.0f, EMethodType::Pixel }, { TEXT("TexHeavy"), 1.0f / 7.447f, TEXT("s/GigaPix"), 0.1f, EMethodType::Pixel }, { TEXT("DepTexHeavy"), 1.0f / 3.847f, TEXT("s/GigaPix"), 0.1f, EMethodType::Pixel }, { TEXT("FillOnly"), 1.0f / 25.463f, TEXT("s/GigaPix"), 3.0f, EMethodType::Pixel }, { TEXT("Bandwidth"), 1.0f / 1.072f, TEXT("s/GigaPix"), 1.0f, EMethodType::Pixel }, { TEXT("VertThroughPut1"), 1.0f / 1.537f, TEXT("s/GigaVert"), 0.0f, EMethodType::Vertex }, // TODO: Set weights { TEXT("VertThroughPut2"), 1.0f / 1.767f, TEXT("s/GigaVert"), 0.0f, EMethodType::Vertex }, // TODO: Set weights };
454 Операция — static_assert(UE_ARRAY_COUNT(Methods) == UE_ARRAY_COUNT(InOut.GPUStats), "Benchmark methods descriptor array lengths should match.");
457 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Methods); ++Index)
459   Объявляет — auto& Method = Methods[Index];
460   Записывает в InOut.GPUStats[Index] значение FSynthBenchmarkStat(Method.Desc, Method.IndexNormalizedTime, Method.ValueType, Method.Weight)
464 Объявляет — uint32 DestRTIndex = 0;
466 Если (!GSupportsTimestampRenderQueries)
468   Ветка препроцессора — #if !PLATFORM_MAC
469     Вызывает UE_LOGF(LogSynthBenchmark, Warning, "GPU driver does not support timer queries.")
471     Ветка препроцессора — #else
473       Объявляет — FTextureMemoryStats MemStats;
474       Вызывает RHIGetTextureMemoryStats(MemStats)
476       Объявляет — float PerfScale = 1.0f;
477       Если (MemStats.TotalGraphicsMemory < (2ll * 1024ll * 1024ll * 1024ll))
480         Записывает в PerfScale значение 6.2f
482       Иначе
482         Если (MemStats.TotalGraphicsMemory < (3ll * 1024ll * 1024ll * 1024ll))
485           Записывает в PerfScale значение 3.0f
488       Цикл — for (int32 Index = 0; Index < MethodCount; ++Index)
490         Объявляет — FSynthBenchmarkStat& Stat = InOut.GPUStats[Index];
491         Вызывает Stat.SetMeasuredTime(FTimeSample(PerfScale, PerfScale * Methods[Index].IndexNormalizedTime))
494   Завершает вызов без значения
497 Объявляет — const uint32 TimerSampleCount = IterationCount * MethodCount + 1;
498 Объявляет — FRenderQueryPoolRHIRef TimerQueryPool = RHICreateRenderQueryPool(RQT_AbsoluteTime, TimerSampleCount * 2);
499 Объявляет — FRHIPooledRenderQuery TimerQueries[TimerSampleCount];
500 Объявляет — float LocalWorkScale[IterationCount];
502 Цикл — for (uint32 i = 0; i < TimerSampleCount; ++i)
504   Записывает в TimerQueries[i] значение TimerQueryPool->AllocateQuery()
507 Вызывает IssueScalableLongGPUTask(RHICmdList, -1)
508 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
511 Объявляет — FTimingSeries TimingSeries[MethodCount];
513 Объявляет — uint64 TotalTimes[MethodCount];
515 Цикл — for(uint32 MethodIterator = 0; MethodIterator < MethodCount; ++MethodIterator)
517   Записывает в TotalTimes[MethodIterator] значение 0
518   Вызывает TimingSeries[MethodIterator].Init(IterationCount)
521 Вызывает RHICmdList.EndRenderQuery(TimerQueries[0].GetQuery())
523 Вызывает SCOPED_DRAW_EVENTF(RHICmdList, Benchmark, TEXT("Scale:%f"), WorkScale)
526 Цикл — for(uint32 Iteration = 0; Iteration < IterationCount; ++Iteration)
528   Если (Iteration % 10 == 0)
530     Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
532   Вызывает SCOPED_DRAW_EVENTF(RHICmdList, Benchmark, TEXT("Iteration:%d"), Iteration)
534   Цикл — for(uint32 MethodIterator = 0; MethodIterator < MethodCount; ++MethodIterator)
538     Объявляет — uint32 MethodId = MethodIterator;
540     Объявляет — uint32 QueryIndex = 1 + Iteration * MethodCount + MethodId;
543     Объявляет — const uint32 SrcRTIndex = 1 - DestRTIndex;
545     Вызывает GVisualizeTexture.SetCheckPoint(RHICmdList, RTItems[DestRTIndex])
548     Записывает в LocalWorkScale[Iteration] значение (Iteration / 10.f + 1.f) * WorkScale
550     Объявляет — FRHIRenderPassInfo RPInfo(RTItems[DestRTIndex]->GetRHI(), ERenderTargetActions::Load_Store);
551     Вызывает RHICmdList.Transition(FRHITransitionInfo(RTItems[DestRTIndex]->GetRHI(), ERHIAccess::Unknown, ERHIAccess::RTV))
552     Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("GPUBenchmark"))
554     Вызывает RunBenchmarkShader(RHICmdList, VertexBuffer, View, MethodId, RTItems[SrcRTIndex], LocalWorkScale[Iteration])
556     Вызывает RHICmdList.EndRenderPass()
557     Вызывает RHICmdList.Transition(FRHITransitionInfo(RTItems[DestRTIndex]->GetRHI(), ERHIAccess::RTV, ERHIAccess::SRVMask))
559     Вызывает RHICmdList.EndRenderQuery(TimerQueries[QueryIndex].GetQuery())
562     Записывает в DestRTIndex значение 1 - DestRTIndex
567 Объявляет — uint64 OldAbsTime = 0;
569 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
570 Вызывает RHIGetRenderQueryResult(TimerQueries[0].GetQuery(), OldAbsTime, true)
572 Цикл — for(uint32 Iteration = 0; Iteration < IterationCount; ++Iteration)
574   Если (Iteration % 10 == 0)
576     Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
579   Объявляет — uint32 Results[MethodCount];
581   Цикл — for(uint32 MethodId = 0; MethodId < MethodCount; ++MethodId)
583     Объявляет — uint32 QueryIndex = 1 + Iteration * MethodCount + MethodId;
585     Объявляет — uint64 AbsTime;
586     Вызывает RHIGetRenderQueryResult(TimerQueries[QueryIndex].GetQuery(), AbsTime, true)
588     Объявляет — uint64 RelTime = FMath::Max(AbsTime - OldAbsTime, 1ull);
590     Обновляет TotalTimes[MethodId] операцией += с RelTime
591     Записывает в Results[MethodId] значение RelTime
593     Записывает в OldAbsTime значение AbsTime
596   Цикл — for(uint32 MethodId = 0; MethodId < MethodCount; ++MethodId)
598     Объявляет — float TimeInSec = Results[MethodId] / 1000000.0f;
600     Если (Methods[MethodId].Type == EMethodType::Vertex)
603       Объявляет — float SamplesInGVert = LocalWorkScale[Iteration] * GBenchmarkVertices / 1000000000.0f;
604       Вызывает TimingSeries[MethodId].SetEntry(Iteration, TimeInSec / SamplesInGVert)
606     Иначе
608       Вызывает check(Methods[MethodId].Type == EMethodType::Pixel)
611       Объявляет — float SamplesInGPix = LocalWorkScale[Iteration] * GBenchmarkResolution * GBenchmarkResolution / 1000000000.0f;
614       Вызывает TimingSeries[MethodId].SetEntry(Iteration, TimeInSec / SamplesInGPix)
619 Если (GSupportsTimestampRenderQueries)
621   Цикл — for(uint32 MethodId = 0; MethodId < MethodCount; ++MethodId)
623     Объявляет — float Confidence = 0.0f;
625     Объявляет — float NormalizedTime = TimingSeries[MethodId].ComputeValue(Confidence);
627     Если (Confidence > 0)
629       Объявляет — FTimeSample TimeSample(TotalTimes[MethodId] / 1000000.0f, NormalizedTime);
631       Вызывает InOut.GPUStats[MethodId].SetMeasuredTime(TimeSample, Confidence)
```

<a id="sym-1529646"></a>

## RendererGPUBenchmark

Source/Runtime/Renderer/Private/GPUBenchmark.h, строка 17 · prototype

```
void RendererGPUBenchmark(FRHICommandListImmediate & RHICmdList,FSynthBenchmarkResults & InOut,const FSceneView & View,float WorkScale,bool bDebugOut=false)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529645)

Комментарий исходника

```
@param >0, WorkScale 10 for normal precision and runtime of less than a second
@param bDebugOut has no effect in shipping
```

<a id="sym-1529647"></a>

## ShouldCompileFullGPUFFT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 11 · function

```
bool ShouldCompileFullGPUFFT(EShaderPlatform Platform)
```

AST · строки 11–14

```
13 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsFFTBloom(Platform) && !FDataDrivenShaderPlatformInfo::GetIsConsole(Platform)
```

<a id="sym-1529648"></a>

## ShouldCompileGroupSharedGPUFFT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 16 · function

```
bool ShouldCompileGroupSharedGPUFFT(EShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsFFTBloom с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsFFTBloom(Platform)
```

<a id="sym-1529649"></a>

## GPUFFT::MaxScanLineLength

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 21 · function

```
uint32 GPUFFT::MaxScanLineLength()
```

AST · строки 21–24

```
23 Возвращает 4096
```

<a id="sym-1529650"></a>

## GPUFFT::IsHorizontal

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 26 · function

```
bool GPUFFT::IsHorizontal(const FFT_XFORM_TYPE & XFormType)
```

AST · строки 26–29

```
28 Возвращает (XFormType == FFT_XFORM_TYPE::FORWARD_HORIZONTAL || XFormType == FFT_XFORM_TYPE::INVERSE_HORIZONTAL)
```

<a id="sym-1529651"></a>

## GPUFFT::IsForward

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 30 · function

```
bool GPUFFT::IsForward(const FFT_XFORM_TYPE & XFormType)
```

AST · строки 30–33

```
32 Возвращает (XFormType == FFT_XFORM_TYPE::FORWARD_HORIZONTAL || XFormType == FFT_XFORM_TYPE::FORWARD_VERTICAL)
```

<a id="sym-1529652"></a>

## GPUFFT::FFTDescription::FFTDescription

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 35 · function

```
GPUFFT::FFTDescription::FFTDescription(const GPUFFT::FFT_XFORM_TYPE & XForm,const FIntPoint & XFormExtent)
```

Границы Ctags · строки 35–48

```
38 Если (GPUFFT::IsHorizontal(XFormType))
40   Записывает в SignalLength значение XFormExtent.X
41   Записывает в NumScanLines значение XFormExtent.Y
43 Иначе
45   Записывает в SignalLength значение XFormExtent.Y
46   Записывает в NumScanLines значение XFormExtent.X
```

<a id="sym-1529653"></a>

## GPUFFT::FFTDescription::TransformExtent

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 50 · function

```
FIntPoint GPUFFT::FFTDescription::TransformExtent() const
```

Границы Ctags · строки 50–56

```
52 Объявляет — const bool bIsHornizontal = GPUFFT::IsHorizontal(XFormType);
54 Объявляет — FIntPoint Extent = (bIsHornizontal) ? FIntPoint(SignalLength, NumScanLines) : FIntPoint(NumScanLines, SignalLength);
55 Возвращает Extent
```

<a id="sym-1529654"></a>

## GPUFFT::FFTDescription::IsHorizontal

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 58 · function

```
bool GPUFFT::FFTDescription::IsHorizontal() const
```

Возвращает результат GPUFFT::IsHorizontal с аргументами XFormType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–61

```
60 Возвращает GPUFFT::IsHorizontal(XFormType)
```

<a id="sym-1529655"></a>

## GPUFFT::FFTDescription::IsForward

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 63 · function

```
bool GPUFFT::FFTDescription::IsForward() const
```

Возвращает результат GPUFFT::IsForward с аргументами XFormType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–66

```
65 Возвращает GPUFFT::IsForward(XFormType)
```

<a id="sym-1529656"></a>

## GPUFFT::FFTDescription::FFT_TypeName

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 68 · function

```
const TCHAR * GPUFFT::FFTDescription::FFT_TypeName() const
```

Границы Ctags · строки 68–76

```
70 Если (XFormType == FFT_XFORM_TYPE::FORWARD_HORIZONTAL)
70   Возвращает TEXT("Forward Horizontal")
71 Если (XFormType == FFT_XFORM_TYPE::INVERSE_HORIZONTAL)
71   Возвращает TEXT("Inverse Horizontal")
72 Если (XFormType == FFT_XFORM_TYPE::FORWARD_VERTICAL)
72   Возвращает TEXT("Forward Vertical")
73 Если (XFormType == FFT_XFORM_TYPE::INVERSE_VERTICAL)
73   Возвращает TEXT("Inverse Vertical")
74 Вызывает unimplemented()
75 Возвращает TEXT("Error")
```

<a id="sym-1529657"></a>

## GPUFFT::BitEncode

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 83 · function

```
uint32 GPUFFT::BitEncode(const GPUFFT::FFT_XFORM_TYPE & XFormType)
```

AST · строки 83–94

```
86 Объявляет — uint32 BitEncodedValue = GPUFFT::IsHorizontal(XFormType) ? 1 : 0;
88 Если (GPUFFT::IsForward(XFormType))
90   Обновляет BitEncodedValue операцией |= с 2
92 Возвращает BitEncodedValue
```

<a id="sym-1529658"></a>

## GPUFFT::BitSize

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 99 · function

```
uint32 GPUFFT::BitSize(uint32 N)
```

AST · строки 99–107

```
101 Объявляет — uint32 Result = 0;
102 Цикл с условием — while (N > 0)
103   Записывает в N значение N >> 1
104   Операция — Result++
106 Возвращает Result
```

<a id="sym-1529659"></a>

## GPUFFT::GetFactors

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 113 · function

```
TArray<uint32> GPUFFT::GetFactors(const uint32 PowTwoLength,const uint32 PowTwoBase)
```

AST · строки 113–138

```
115 Объявляет — TArray<uint32> FactorList;
118 Если (!FMath::IsPowerOfTwo(PowTwoLength) || !FMath::IsPowerOfTwo(PowTwoBase))
118   Возвращает FactorList
120 Объявляет — const uint32 LogTwoLength = BitSize(PowTwoLength) - 1;
121 Объявляет — const uint32 LogTwoBase = BitSize(PowTwoBase) - 1;
123 Объявляет — const uint32 RemainderPower = LogTwoLength % LogTwoBase;
124 Объявляет — const uint32 BasePower = LogTwoLength / LogTwoBase;
126 Цикл — for (uint32 idx = 0; idx < BasePower; idx++)
128   Вызывает FactorList.Add(PowTwoBase)
131 Если (RemainderPower != 0)
133   Объявляет — uint32 Factor = 1 << RemainderPower;
134   Вызывает FactorList.Add(Factor)
137 Возвращает FactorList
```

<a id="sym-1529660"></a>

## GPUFFT::SwapContents

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 141 · function

```
void GPUFFT::SwapContents(FRDGTextureRef & TmpBuffer,FRDGTextureRef & DstBuffer)
```

AST · строки 141–147

```
144 Объявляет — FRDGTextureRef TmpDst = DstBuffer;
145 Записывает в DstBuffer значение TmpBuffer
146 Записывает в TmpBuffer значение TmpDst
```

<a id="sym-1529661"></a>

## __anon6307f32b0111::FFFTShader::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 158 · function

```
bool __anon6307f32b0111::FFFTShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileFullGPUFFT с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает ShouldCompileFullGPUFFT(Parameters.Platform)
```

<a id="sym-1529662"></a>

## __anon6307f32b0111::FFFTShader::FFFTShader

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 163 · prototype

```
__anon6307f32b0111::FFFTShader::FFFTShader()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1529663"></a>

## __anon6307f32b0111::FFFTShader::FFFTShader

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 164 · function

```
__anon6307f32b0111::FFFTShader::FFFTShader(const CompiledShaderInitializerType & Initializer)
```

AST · строки 164–166

```
165 Инициализирует — : FGlobalShader(Initializer)
166 Пустое тело функции.
```

<a id="sym-1529664"></a>

## __anon6307f32b0111::FReorderFFTPassCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 171 · prototype

```
__anon6307f32b0111::FReorderFFTPassCS::DECLARE_GLOBAL_SHADER(FReorderFFTPassCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529665"></a>

## __anon6307f32b0111::FReorderFFTPassCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 172 · prototype

```
__anon6307f32b0111::FReorderFFTPassCS::SHADER_USE_PARAMETER_STRUCT(FReorderFFTPassCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529666"></a>

## __anon6307f32b0111::FReorderFFTPassCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 175 · function

```
FParameters, __anon6307f32b0111::FReorderFFTPassCS::SHADER_PARAMETER(FIntRect,SrcRect)
```

Границы Ctags · строки 175–189

```
187 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
188 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_REORDER_FFT_PASS"), 1)
```

<a id="sym-1529667"></a>

## __anon6307f32b0111::FGroupShardSubFFTPassCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 195 · prototype

```
__anon6307f32b0111::FGroupShardSubFFTPassCS::DECLARE_GLOBAL_SHADER(FGroupShardSubFFTPassCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529668"></a>

## __anon6307f32b0111::FGroupShardSubFFTPassCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 196 · prototype

```
__anon6307f32b0111::FGroupShardSubFFTPassCS::SHADER_USE_PARAMETER_STRUCT(FGroupShardSubFFTPassCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529669"></a>

## __anon6307f32b0111::FGroupShardSubFFTPassCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 199 · function

```
FParameters, __anon6307f32b0111::FGroupShardSubFFTPassCS::SHADER_PARAMETER(FIntRect,SrcWindow)
```

Границы Ctags · строки 199–208

```
208 Возвращает 2048
```

<a id="sym-1529670"></a>

## __anon6307f32b0111::FGroupShardSubFFTPassCS::Radix

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 209 · function

```
uint32 __anon6307f32b0111::FGroupShardSubFFTPassCS::Radix()
```

AST · строки 209–209

```
209 Возвращает 2
```

<a id="sym-1529671"></a>

## __anon6307f32b0111::FGroupShardSubFFTPassCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 211 · function

```
void __anon6307f32b0111::FGroupShardSubFFTPassCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 211–217

```
213 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
214 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_GROUP_SHARED_SUB_COMPLEX_FFT"), 1)
215 Вызывает OutEnvironment.SetDefine(TEXT("SCAN_LINE_LENGTH"), FGroupShardSubFFTPassCS::SubPassLength())
216 Вызывает OutEnvironment.SetDefine(TEXT("RADIX"), FGroupShardSubFFTPassCS::Radix())
```

<a id="sym-1529672"></a>

## __anon6307f32b0111::FComplexFFTPassCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 222 · prototype

```
__anon6307f32b0111::FComplexFFTPassCS::DECLARE_GLOBAL_SHADER(FComplexFFTPassCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529673"></a>

## __anon6307f32b0111::FComplexFFTPassCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 223 · prototype

```
__anon6307f32b0111::FComplexFFTPassCS::SHADER_USE_PARAMETER_STRUCT(FComplexFFTPassCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529674"></a>

## __anon6307f32b0111::FComplexFFTPassCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 226 · function

```
FParameters, __anon6307f32b0111::FComplexFFTPassCS::SHADER_PARAMETER(FIntRect,SrcRect)
```

Границы Ctags · строки 226–241

```
239 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
240 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_COMPLEX_FFT_PASS"), 1)
```

<a id="sym-1529675"></a>

## __anon6307f32b0111::FPackTwoForOneFFTPassCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 247 · prototype

```
__anon6307f32b0111::FPackTwoForOneFFTPassCS::DECLARE_GLOBAL_SHADER(FPackTwoForOneFFTPassCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529676"></a>

## __anon6307f32b0111::FPackTwoForOneFFTPassCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 248 · prototype

```
__anon6307f32b0111::FPackTwoForOneFFTPassCS::SHADER_USE_PARAMETER_STRUCT(FPackTwoForOneFFTPassCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529677"></a>

## __anon6307f32b0111::FPackTwoForOneFFTPassCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 251 · function

```
FParameters, __anon6307f32b0111::FPackTwoForOneFFTPassCS::SHADER_PARAMETER(FIntRect,DstRect)
```

Границы Ctags · строки 251–262

```
260 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
261 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_PACK_TWOFORONE_FFT_PASS"), 1)
```

<a id="sym-1529678"></a>

## __anon6307f32b0111::FCopyWindowCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 267 · prototype

```
__anon6307f32b0111::FCopyWindowCS::DECLARE_GLOBAL_SHADER(FCopyWindowCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529679"></a>

## __anon6307f32b0111::FCopyWindowCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 268 · prototype

```
__anon6307f32b0111::FCopyWindowCS::SHADER_USE_PARAMETER_STRUCT(FCopyWindowCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529680"></a>

## __anon6307f32b0111::FCopyWindowCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 271 · function

```
FParameters, __anon6307f32b0111::FCopyWindowCS::SHADER_PARAMETER(FIntRect,SrcRect)
```

Возвращает результат FIntPoint с аргументами 1, 32. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 271–279

```
279 Возвращает FIntPoint(1, 32)
```

<a id="sym-1529681"></a>

## __anon6307f32b0111::FCopyWindowCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 281 · function

```
void __anon6307f32b0111::FCopyWindowCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 281–287

```
283 Вызывает FFFTShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
284 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_COPY_WINDOW"), 1)
285 Вызывает OutEnvironment.SetDefine(TEXT("X_THREAD_COUNT"), ThreadCount().X)
286 Вызывает OutEnvironment.SetDefine(TEXT("Y_THREAD_COUNT"), ThreadCount().Y)
```

<a id="sym-1529682"></a>

## __anon6307f32b0111::FComplexMultiplyImagesCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 292 · prototype

```
__anon6307f32b0111::FComplexMultiplyImagesCS::DECLARE_GLOBAL_SHADER(FComplexMultiplyImagesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529683"></a>

## __anon6307f32b0111::FComplexMultiplyImagesCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 293 · prototype

```
__anon6307f32b0111::FComplexMultiplyImagesCS::SHADER_USE_PARAMETER_STRUCT(FComplexMultiplyImagesCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529684"></a>

## __anon6307f32b0111::FComplexMultiplyImagesCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 296 · function

```
FParameters, __anon6307f32b0111::FComplexMultiplyImagesCS::SHADER_PARAMETER(FIntRect,SrcRect)
```

Границы Ctags · строки 296–308

```
306 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
307 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_COMPLEX_MULTIPLY_IMAGES"), 1)
```

<a id="sym-1529685"></a>

## __anon6307f32b0111::FGSComplexTransformCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 313 · prototype

```
__anon6307f32b0111::FGSComplexTransformCS::DECLARE_GLOBAL_SHADER(FGSComplexTransformCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529686"></a>

## __anon6307f32b0111::FGSComplexTransformCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 314 · prototype

```
__anon6307f32b0111::FGSComplexTransformCS::SHADER_USE_PARAMETER_STRUCT(FGSComplexTransformCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529687"></a>

## __anon6307f32b0111::FGSComplexTransformCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 319 · function

```
FParameters, __anon6307f32b0111::FGSComplexTransformCS::SHADER_PARAMETER(FIntPoint,SrcRectMin)
```

Возвращает результат ShouldCompileGroupSharedGPUFFT с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 319–333

```
332 Возвращает ShouldCompileGroupSharedGPUFFT(Parameters.Platform)
```

<a id="sym-1529688"></a>

## __anon6307f32b0111::FGSComplexTransformCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 335 · function

```
void __anon6307f32b0111::FGSComplexTransformCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 335–346

```
337 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
338 Объявляет — int32 PowRadixSignalLength = PermutationVector.Get<FPowRadixSignalLengthDim>();
340 Вызывает FFFTShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
341 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_GROUP_SHARED_COMPLEX_FFT"), 1)
342 Если (PowRadixSignalLength > 8)
344   Вызывает OutEnvironment.SetDefine(TEXT("MIXED_RADIX"), 1)
```

<a id="sym-1529689"></a>

## __anon6307f32b0111::FGSTwoForOneTransformCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 351 · prototype

```
__anon6307f32b0111::FGSTwoForOneTransformCS::DECLARE_GLOBAL_SHADER(FGSTwoForOneTransformCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529690"></a>

## __anon6307f32b0111::FGSTwoForOneTransformCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 352 · prototype

```
__anon6307f32b0111::FGSTwoForOneTransformCS::SHADER_USE_PARAMETER_STRUCT(FGSTwoForOneTransformCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529691"></a>

## __anon6307f32b0111::FGSTwoForOneTransformCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 357 · function

```
FParameters, __anon6307f32b0111::FGSTwoForOneTransformCS::SHADER_PARAMETER(FIntPoint,SrcRectMin)
```

Возвращает результат ShouldCompileGroupSharedGPUFFT с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 357–372

```
371 Возвращает ShouldCompileGroupSharedGPUFFT(Parameters.Platform)
```

<a id="sym-1529692"></a>

## __anon6307f32b0111::FGSTwoForOneTransformCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 374 · function

```
void __anon6307f32b0111::FGSTwoForOneTransformCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 374–385

```
376 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
377 Объявляет — int32 PowRadixSignalLength = PermutationVector.Get<FPowRadixSignalLengthDim>();
379 Вызывает FFFTShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
380 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_GROUP_SHARED_TWO_FOR_ONE_FFT"), 1)
381 Если (PowRadixSignalLength > 8)
383   Вызывает OutEnvironment.SetDefine(TEXT("MIXED_RADIX"), 1)
```

<a id="sym-1529693"></a>

## __anon6307f32b0111::FGSConvolutionWithTextureCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 390 · prototype

```
__anon6307f32b0111::FGSConvolutionWithTextureCS::DECLARE_GLOBAL_SHADER(FGSConvolutionWithTextureCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529694"></a>

## __anon6307f32b0111::FGSConvolutionWithTextureCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 391 · prototype

```
__anon6307f32b0111::FGSConvolutionWithTextureCS::SHADER_USE_PARAMETER_STRUCT(FGSConvolutionWithTextureCS,FFFTShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529695"></a>

## __anon6307f32b0111::FGSConvolutionWithTextureCS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 396 · function

```
FParameters, __anon6307f32b0111::FGSConvolutionWithTextureCS::SHADER_PARAMETER(FIntPoint,SrcRectMin)
```

Возвращает результат ShouldCompileGroupSharedGPUFFT с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 396–409

```
408 Возвращает ShouldCompileGroupSharedGPUFFT(Parameters.Platform)
```

<a id="sym-1529696"></a>

## __anon6307f32b0111::FGSConvolutionWithTextureCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 411 · function

```
void __anon6307f32b0111::FGSConvolutionWithTextureCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 411–422

```
413 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
414 Объявляет — int32 PowRadixSignalLength = PermutationVector.Get<FPowRadixSignalLengthDim>();
416 Вызывает FFFTShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
417 Вызывает OutEnvironment.SetDefine(TEXT("INCLUDE_GROUP_SHARED_CONVOLUTION_WITH_TEXTURE"), 1)
418 Если (PowRadixSignalLength > 8)
420   Вызывает OutEnvironment.SetDefine(TEXT("MIXED_RADIX"), 1)
```

<a id="sym-1529697"></a>

## __anon6307f32b0111::DispatchReorderFFTPassCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 451 · function

```
void __anon6307f32b0111::DispatchReorderFFTPassCS(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const GPUFFT::FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture,const FIntRect & DstWindow,const bool bScrubNaNs=false)
```

AST · строки 451–491

```
460 Объявляет — const uint32 Radix = 2;
462 Объявляет — uint32 TransformLength = FFTDesc.SignalLength;
465 Объявляет — uint32 PowTwoSubLengthCount = TransformLength / FGroupShardSubFFTPassCS::SubPassLength();
467 Объявляет — FReorderFFTPassCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FReorderFFTPassCS::FParameters>();
468 Записывает в PassParameters->SrcRect значение SrcWindow
469 Записывает в PassParameters->DstRect значение DstWindow
471 Записывает в PassParameters->TransformType значение GPUFFT::BitEncode(FFTDesc.XFormType)
472 Если (bScrubNaNs)
474   Обновляет PassParameters->TransformType операцией |= с 4
477 Записывает в PassParameters->LogTwoLength значение GPUFFT::BitSize(FFTDesc.SignalLength) - 1
478 Записывает в PassParameters->BitCount значение GPUFFT::BitSize(PowTwoSubLengthCount) - 1
480 Записывает в PassParameters->SrcSRV значение SrcTexture
481 Записывает в PassParameters->DstUAV значение GraphBuilder.CreateUAV(DstTexture)
483 Объявляет — TShaderMapRef<FReorderFFTPassCS> ComputeShader(ShaderMap);
484 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT Multipass: Complex %s Reorder pass of size %d", FFTDesc.FFT_TypeName(), TransformLength), FFTDesc.ComputePassFlags, ComputeShader, PassParameters, FIntVector(1, 1, TransformLength / Radix))
```

<a id="sym-1529698"></a>

## __anon6307f32b0111::DispatchGSSubComplexFFTPassCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 505 · function

```
void __anon6307f32b0111::DispatchGSSubComplexFFTPassCS(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const GPUFFT::FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture)
```

AST · строки 505–547

```
512 Объявляет — const uint32 TransformLength = FFTDesc.SignalLength;
514 Объявляет — const uint32 NumSubRegions = TransformLength / FGroupShardSubFFTPassCS::SubPassLength();
517 Объявляет — FIntRect SubPassWindow = SrcWindow;
518 Если (FFTDesc.IsHorizontal())
520   Записывает в SubPassWindow.Max.X значение SubPassWindow.Min.X + FGroupShardSubFFTPassCS::SubPassLength()
522 Иначе
524   Записывает в SubPassWindow.Max.Y значение SubPassWindow.Min.Y + FGroupShardSubFFTPassCS::SubPassLength()
527 Объявляет — const uint32 NumSignals = FFTDesc.IsHorizontal() ? SubPassWindow.Size().Y : SubPassWindow.Size().X;
529 Объявляет — FGroupShardSubFFTPassCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGroupShardSubFFTPassCS::FParameters>();
530 Записывает в PassParameters->SrcWindow значение SrcWindow
531 Записывает в PassParameters->TransformType значение GPUFFT::BitEncode(FFTDesc.XFormType)
532 Записывает в PassParameters->TransformLength значение TransformLength
533 Записывает в PassParameters->NumSubRegions значение NumSubRegions
535 Записывает в PassParameters->SrcTexture значение SrcTexture
536 Записывает в PassParameters->DstTexture значение GraphBuilder.CreateUAV(DstTexture)
538 Объявляет — TShaderMapRef<FGroupShardSubFFTPassCS> ComputeShader(ShaderMap);
539 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT Multipass: %d GS Subpasses Complex %s of size %d", NumSubRegions, FFTDesc.FFT_TypeName(), FGroupShardSubFFTPassCS::SubPassLength()), FFTDesc.ComputePassFlags, ComputeShader, PassParameters, FIntVector(1, 1, NumSignals))
```

<a id="sym-1529699"></a>

## __anon6307f32b0111::DispatchComplexFFTPassCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 561 · function

```
void __anon6307f32b0111::DispatchComplexFFTPassCS(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const GPUFFT::FFTDescription & FFTDesc,const uint32 PassLength,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGBufferRef DstPostFilterParameters,FRDGTextureRef DstTexture)
```

AST · строки 561–601

```
571 Объявляет — const uint32 Radix = 2;
573 Объявляет — const uint32 TransformLength = FFTDesc.SignalLength;
576 Объявляет — uint32 TransformTypeValue = GPUFFT::BitEncode(FFTDesc.XFormType);
577 Если (!DstPostFilterParameters)
579   Записывает в DstPostFilterParameters значение GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f), FVector4f(1.0f, 1.0f, 1.0f, 1.0f))
582 Объявляет — FComplexFFTPassCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComplexFFTPassCS::FParameters>();
583 Записывает в PassParameters->SrcRect значение SrcWindow
584 Записывает в PassParameters->DstRect значение FIntRect(FIntPoint(0, 0), FFTDesc.TransformExtent())
585 Записывает в PassParameters->TransformType значение TransformTypeValue
586 Записывает в PassParameters->PowTwoLength значение PassLength
587 Записывает в PassParameters->BitCount значение GPUFFT::BitSize(TransformLength)
589 Записывает в PassParameters->SrcSRV значение SrcTexture
590 Записывает в PassParameters->DstPostFilterParameters значение GraphBuilder.CreateSRV(DstPostFilterParameters)
591 Записывает в PassParameters->DstUAV значение GraphBuilder.CreateUAV(DstTexture)
593 Объявляет — TShaderMapRef<FComplexFFTPassCS> ComputeShader(ShaderMap);
594 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT Multipass: Pass %d of Complex %s of size %d", PassLength, FFTDesc.FFT_TypeName(), TransformLength), FFTDesc.ComputePassFlags, ComputeShader, PassParameters, FIntVector(1, 1, TransformLength / Radix))
```

<a id="sym-1529700"></a>

## __anon6307f32b0111::DispatchPackTwoForOneFFTPassCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 618 · function

```
void __anon6307f32b0111::DispatchPackTwoForOneFFTPassCS(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const GPUFFT::FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,FRDGTextureRef DstTexture)
```

AST · строки 618–658

```
625 Объявляет — const uint32 TransformLength = FFTDesc.SignalLength;
628 Объявляет — const uint32 RealTransformLength = ( TransformLength / 2 ) + 1;
631 Объявляет — const uint32 ResultingLength = (FFTDesc.IsForward()) ? 2 * RealTransformLength : TransformLength;
633 Объявляет — FIntPoint DstExtent = FFTDesc.TransformExtent();
634 Если (FFTDesc.IsHorizontal())
636   Записывает в DstExtent.X значение ResultingLength
638 Иначе
640   Записывает в DstExtent.Y значение ResultingLength
643 Объявляет — FPackTwoForOneFFTPassCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FPackTwoForOneFFTPassCS::FParameters>();
644 Записывает в PassParameters->DstRect значение FIntRect(FIntPoint(0, 0), DstExtent)
645 Записывает в PassParameters->TransformType значение GPUFFT::BitEncode(FFTDesc.XFormType)
647 Записывает в PassParameters->SrcSRV значение SrcTexture
648 Записывает в PassParameters->DstUAV значение GraphBuilder.CreateUAV(DstTexture)
650 Объявляет — TShaderMapRef<FPackTwoForOneFFTPassCS> ComputeShader(ShaderMap);
651 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT Multipass: TwoForOne Combine/split result of %s of size %d", FFTDesc.FFT_TypeName(), TransformLength), FFTDesc.ComputePassFlags, ComputeShader, PassParameters, FIntVector(1, 1, RealTransformLength))
```

<a id="sym-1529701"></a>

## __anon6307f32b0111::DispatchCopyWindowCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 675 · function

```
void __anon6307f32b0111::DispatchCopyWindowCS(FRDGBuilder & GraphBuilder,ERDGPassFlags ComputePassFlags,const FGlobalShaderMap * ShaderMap,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture,const FIntRect & DstWindow,const GPUFFT::FPreFilter & PreFilter=GPUFFT::FPreFilter (TNumericLimits<float>::Max (),TNumericLimits<float>::Lowest (),0.f))
```

AST · строки 675–699

```
683 Объявляет — FCopyWindowCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCopyWindowCS::FParameters>();
684 Записывает в PassParameters->SrcRect значение SrcWindow
685 Записывает в PassParameters->DstRect значение DstWindow
686 Записывает в PassParameters->BrightPixelGain значение PreFilter
688 Записывает в PassParameters->SrcSRV значение SrcTexture
689 Записывает в PassParameters->DstUAV значение GraphBuilder.CreateUAV(DstTexture)
691 Объявляет — TShaderMapRef<FCopyWindowCS> ComputeShader(ShaderMap);
692 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT Multipass: Copy Subwindow"), ComputePassFlags, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DstWindow.Size(), FCopyWindowCS::ThreadCount()))
```

<a id="sym-1529702"></a>

## __anon6307f32b0111::DispatchComplexMultiplyImagesCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 729 · function

```
void __anon6307f32b0111::DispatchComplexMultiplyImagesCS(FRDGBuilder & GraphBuilder,ERDGPassFlags ComputePassFlags,const FGlobalShaderMap * ShaderMap,const bool bHorizontalScanlines,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef KnlTexure,FRDGTextureRef DstTexture)
```

AST · строки 729–761

```
739 Объявляет — const FIntPoint DstExtent = SrcWindow.Size();
742 Объявляет — const uint32 NumScanLines = (bHorizontalScanlines) ? DstExtent.Y : DstExtent.X;
743 Объявляет — const uint32 SignalLength = (!bHorizontalScanlines) ? DstExtent.Y : DstExtent.X;
745 Объявляет — FComplexMultiplyImagesCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComplexMultiplyImagesCS::FParameters>();
746 Записывает в PassParameters->SrcRect значение SrcWindow
747 Записывает в PassParameters->DataLayout значение (bHorizontalScanlines) ? 1 : 0
749 Записывает в PassParameters->SrcSRV значение SrcTexture
750 Записывает в PassParameters->KnlSRV значение KnlTexure
751 Записывает в PassParameters->DstUAV значение GraphBuilder.CreateUAV(DstTexture)
753 Объявляет — TShaderMapRef<FComplexMultiplyImagesCS> ComputeShader(ShaderMap);
754 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT Multipass: Convolution in freq-space"), ComputePassFlags, ComputeShader, PassParameters, FIntVector(1, 1, NumScanLines))
```

<a id="sym-1529703"></a>

## __anon6307f32b0111::DispatchGSComplexFFTCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 775 · function

```
void __anon6307f32b0111::DispatchGSComplexFFTCS(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const GPUFFT::FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcRect,FRDGTextureRef DstTexture)
```

AST · строки 775–820

```
782 Объявляет — const uint32 TransformLength = FFTDesc.SignalLength;
783 Объявляет — const FIntPoint DstExtent = FFTDesc.TransformExtent();
786 Объявляет — const uint32 NumSignals = FFTDesc.IsHorizontal() ? SrcRect.Size().Y : SrcRect.Size().X;
788 Объявляет — FGSComplexTransformCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGSComplexTransformCS::FParameters>();
789 Записывает в PassParameters->SrcRectMin значение SrcRect.Min
790 Записывает в PassParameters->SrcRectMax значение SrcRect.Max
791 Записывает в PassParameters->DstExtent значение DstExtent
792 Записывает в PassParameters->DstRect значение FIntRect(FIntPoint(0, 0), DstExtent)
793 Записывает в PassParameters->BrightPixelGain значение GPUFFT::FPreFilter(TNumericLimits<float>::Max(), TNumericLimits<float>::Lowest(), 0.f)
796 Записывает в PassParameters->TransformType значение GPUFFT::BitEncode(FFTDesc.XFormType)
799 Если (PassParameters->BrightPixelGain.Component(0) < PassParameters->BrightPixelGain.Component(1))
802   Обновляет PassParameters->TransformType операцией |= с 4
806 Записывает в PassParameters->SrcTexture значение SrcTexture
807 Записывает в PassParameters->DstTexture значение GraphBuilder.CreateUAV(DstTexture)
809 Объявляет — FGSComplexTransformCS::FPermutationDomain PermutationVector;
810 Вызывает PermutationVector.Set<FPowRadixSignalLengthDim>(TransformLength)
812 Объявляет — TShaderMapRef<FGSComplexTransformCS> ComputeShader(ShaderMap, PermutationVector);
813 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT: Complex %s of size %d", FFTDesc.FFT_TypeName(), TransformLength), FFTDesc.ComputePassFlags, ComputeShader, PassParameters, FIntVector(1, 1, NumSignals))
```

<a id="sym-1529704"></a>

## __anon6307f32b0111::DispatchGSTwoForOneFFTCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 838 · function

```
void __anon6307f32b0111::DispatchGSTwoForOneFFTCS(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const GPUFFT::FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcRect,FRDGTextureRef DstTexture,const FIntRect & DstRect,const GPUFFT::FPreFilter & PreFilter,FRDGBufferRef DstPostFilterParameters)
```

AST · строки 838–890

```
847 Объявляет — const uint32 TransformLength = FFTDesc.SignalLength;
850 Объявляет — const uint32 NumScanLines = (FFTDesc.IsHorizontal()) ? SrcRect.Size().Y : SrcRect.Size().X;
852 Если (!DstPostFilterParameters)
854   Записывает в DstPostFilterParameters значение GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f), FVector4f(1.0f, 1.0f, 1.0f, 1.0f))
857 Объявляет — FGSTwoForOneTransformCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGSTwoForOneTransformCS::FParameters>();
858 Записывает в PassParameters->SrcRectMin значение SrcRect.Min
859 Записывает в PassParameters->SrcRectMax значение SrcRect.Max
860 Записывает в PassParameters->DstExtent значение DstRect.Size()
861 Записывает в PassParameters->DstRect значение DstRect
862 Записывает в PassParameters->BrightPixelGain значение PreFilter
865 Записывает в PassParameters->TransformType значение GPUFFT::BitEncode(FFTDesc.XFormType)
868 Если (PassParameters->BrightPixelGain.Component(0) < PassParameters->BrightPixelGain.Component(1))
871   Обновляет PassParameters->TransformType операцией |= с 4
875 Записывает в PassParameters->SrcTexture значение SrcTexture
876 Записывает в PassParameters->DstPostFilterParameters значение GraphBuilder.CreateSRV(DstPostFilterParameters)
877 Записывает в PassParameters->DstTexture значение GraphBuilder.CreateUAV(DstTexture)
879 Объявляет — FGSTwoForOneTransformCS::FPermutationDomain PermutationVector;
880 Вызывает PermutationVector.Set<FPowRadixSignalLengthDim>(TransformLength)
882 Объявляет — TShaderMapRef<FGSTwoForOneTransformCS> ComputeShader(ShaderMap, PermutationVector);
883 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT: Two-For-One %s of size %d of buffer %d x %d", FFTDesc.FFT_TypeName(), TransformLength, SrcRect.Size().X, SrcRect.Size().Y), FFTDesc.ComputePassFlags, ComputeShader, PassParameters, FIntVector(1, 1, NumScanLines))
```

<a id="sym-1529705"></a>

## __anon6307f32b0111::DispatchGSConvolutionWithTextureCS

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 905 · function

```
void __anon6307f32b0111::DispatchGSConvolutionWithTextureCS(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const GPUFFT::FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcRect,FRDGTextureRef PreTransformedKernel,FRDGTextureRef DstTexture)
```

AST · строки 905–950

```
913 Объявляет — const uint32 SignalLength = FFTDesc.SignalLength;
914 Объявляет — const bool bIsHornizontal = FFTDesc.IsHorizontal();
916 Объявляет — const FIntPoint& SrcRectSize = SrcRect.Size();
919 Объявляет — const uint32 NumSignals = (bIsHornizontal) ? SrcRectSize.Y : SrcRectSize.X;
921 Объявляет — FGSConvolutionWithTextureCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGSConvolutionWithTextureCS::FParameters>();
922 Записывает в PassParameters->SrcRectMin значение SrcRect.Min
923 Записывает в PassParameters->SrcRectMax значение SrcRect.Max
924 Записывает в PassParameters->DstExtent значение SrcRect.Size()
926 Записывает в PassParameters->TransformType значение GPUFFT::BitEncode(FFTDesc.XFormType)
928 Объявляет — const bool bUseAlpha = true;
929 Если (bUseAlpha)
931   Обновляет PassParameters->TransformType операцией |= с 8
935 Записывает в PassParameters->SrcTexture значение SrcTexture
936 Записывает в PassParameters->FilterTexture значение PreTransformedKernel
937 Записывает в PassParameters->DstTexture значение GraphBuilder.CreateUAV(DstTexture)
939 Объявляет — FGSConvolutionWithTextureCS::FPermutationDomain PermutationVector;
940 Вызывает PermutationVector.Set<FPowRadixSignalLengthDim>(SignalLength)
942 Объявляет — TShaderMapRef<FGSConvolutionWithTextureCS> ComputeShader(ShaderMap, PermutationVector);
943 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FFT: Apply %s Transform, Multiply Texture, and InverseTransform size %d of buffer %d x %d", FFTDesc.FFT_TypeName(), SignalLength, SrcRectSize.X, SrcRectSize.Y), FFTDesc.ComputePassFlags, ComputeShader, PassParameters, FIntVector(1, 1, NumSignals))
```

<a id="sym-1529706"></a>

## __anon6307f32b0111::FitsInGroupSharedMemory

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 952 · function

```
bool __anon6307f32b0111::FitsInGroupSharedMemory(const uint32 & Length)
```

AST · строки 952–956

```
954 Объявляет — const bool bFitsInGroupSharedMemory = !(GPUFFT::MaxScanLineLength() < Length);
955 Возвращает bFitsInGroupSharedMemory
```

<a id="sym-1529707"></a>

## __anon6307f32b0111::FitsInGroupSharedMemory

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 958 · function

```
bool __anon6307f32b0111::FitsInGroupSharedMemory(const GPUFFT::FFTDescription & FFTDesc)
```

Возвращает результат FitsInGroupSharedMemory с аргументами FFTDesc.SignalLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–961

```
960 Возвращает FitsInGroupSharedMemory(FFTDesc.SignalLength)
```

<a id="sym-1529708"></a>

## GPUFFT::CopyImage2D

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 967 · function

```
void GPUFFT::CopyImage2D(FRDGBuilder & GraphBuilder,ERDGPassFlags ComputePassFlags,const FGlobalShaderMap * ShaderMap,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture,const FIntRect & DstWindow,const FPreFilter & PreFilter)
```

Передаёт управление DispatchCopyWindowCS с аргументами GraphBuilder, ComputePassFlags, ShaderMap, SrcTexture, SrcWindow, DstTexture, DstWindow, PreFilter. Сам вызов записан как отдельная инструкция.

AST · строки 967–976

```
975 Вызывает DispatchCopyWindowCS(GraphBuilder, ComputePassFlags, ShaderMap, SrcTexture, SrcWindow, DstTexture, DstWindow, PreFilter)
```

<a id="sym-1529709"></a>

## GPUFFT::ComplexFFTImage1D::MultiPass

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 978 · function

```
void GPUFFT::ComplexFFTImage1D::MultiPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture,FRDGBufferRef PostFilterParameters,const bool bScrubNaNs)
```

Границы Ctags · строки 978–1092

```
987 Если (FitsInGroupSharedMemory(FFTDesc))
989   Возвращает DispatchGSComplexFFTCS( GraphBuilder, ShaderMap, FFTDesc, SrcTexture, SrcWindow, DstTexture)
996 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "ComplexFFTImage1D")
998 Объявляет — const uint32 TransformLength = FFTDesc.SignalLength;
999 Объявляет — const FFT_XFORM_TYPE XFormType = FFTDesc.XFormType;
1003 Вызывает check(FMath::IsPowerOfTwo(TransformLength))
1006 Объявляет — const uint32 Log2TransformLength = BitSize(TransformLength) - 1;
1008 Объявляет — FIntPoint DstExtent = FFTDesc.TransformExtent();
1010 Объявляет — const FIntRect XFormWindow(FIntPoint(0, 0), DstExtent);
1014 Ветка препроцессора — #if 0
1016   Вызывает DispatchComplexFFTPassCS(Context, FFTDesc, 1, SrcTexture, Window, Targets.DstTarget().UAV, bScrubNaNs)
1018   Цикл — for (uint32 Ns = 2; Ns < TransformLength; Ns *= 2)
1020     Вызывает Targets.Swap()
1022     Объявляет — auto HasValidTargets = [&Targets, &DstExtent]()->bool { // Verify that the buffers being used are big enough. Note that we are checking the "src" buffer, but due // to the double buffering we will end up testing both buffers. FIntPoint SrcBufferSize = Targets.SrcTarget().ShaderResourceTexture->GetTexture2D()->GetSizeXY(); bool Fits = !(SrcBufferSize.X < DstExtent.X) && !(SrcBufferSize.Y < DstExtent.Y); return Fits; };
1031     Вызывает checkf(HasValidTargets(), TEXT("FFT: Allocated Buffers too small."))
1033     Вызывает DispatchComplexFFTPassCS(Context, FFTDesc, Ns, Targets.SrcTarget().ShaderResourceTexture, XFormWindow, Targets.DstTarget().UAV)
1038   Если (Log2TransformLength % 2 == 0)
1040     Вызывает SwapContents(TmpBuffer, DstBuffer)
1048 Объявляет — FRDGTextureDesc SpectralDesc = FFTDesc.IsForward() ? DstTexture->Desc : SrcTexture->Desc.Texture->Desc;
1051 Объявляет — FRDGTextureRef SpectralTexture = GraphBuilder.CreateTexture(SpectralDesc, TEXT("FFT.Spectral"));
1052 Вызывает DispatchReorderFFTPassCS( GraphBuilder, ShaderMap, FFTDesc, /* SrcTexture = */ SrcTexture, SrcWindow, /* DstTexture = */ SpectralTexture, XFormWindow)
1057 Объявляет — FRDGTextureRef PrevSpectralTexture = GraphBuilder.CreateTexture(SpectralDesc, TEXT("FFT.Spectral"));
1058 Вызывает DispatchGSSubComplexFFTPassCS( GraphBuilder, ShaderMap, FFTDesc, /* SrcTexture = */ GraphBuilder.CreateSRV(FRDGTextureSRVDesc(SpectralTexture)), XFormWindow, /* DstTexture = */ PrevSpectralTexture)
1063 Цикл — for (uint32 Ns = FGroupShardSubFFTPassCS::SubPassLength(); Ns < TransformLength; Ns *= 2)
1065   Объявляет — FRDGTextureRef OpDstTexture;
1066   Объявляет — FRDGBufferRef DstPostFilterParameters = nullptr;
1067   Если (Ns * 2 < TransformLength)
1069     Объявляет — FIntPoint SrcBufferSize = PrevSpectralTexture->Desc.Extent;
1070     Вызывает checkf(!(SrcBufferSize.X < DstExtent.X) && !(SrcBufferSize.Y < DstExtent.Y), TEXT("FFT: Allocated Buffers too small."))
1072     Записывает в OpDstTexture значение GraphBuilder.CreateTexture(SpectralDesc, TEXT("FFT.Spectral"))
1074   Иначе
1076     Записывает в OpDstTexture значение DstTexture
1077     Записывает в DstPostFilterParameters значение PostFilterParameters
1080   Вызывает DispatchComplexFFTPassCS( GraphBuilder, ShaderMap, FFTDesc, Ns, /* SrcTexture = */ GraphBuilder.CreateSRV(FRDGTextureSRVDesc(PrevSpectralTexture)), XFormWindow, /* DstPostFilterParameters = */ DstPostFilterParameters, /* DstTexture = */ OpDstTexture)
1087   Записывает в PrevSpectralTexture значение OpDstTexture
1090 Вызывает check(PrevSpectralTexture == DstTexture)
```

<a id="sym-1529710"></a>

## GPUFFT::TwoForOneRealFFTImage1D::MultiPass

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 1094 · function

```
void GPUFFT::TwoForOneRealFFTImage1D::MultiPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture,const FIntRect & DstWindow,const FPreFilter & PreFilter,FRDGBufferRef PostFilterParameters)
```

Границы Ctags · строки 1094–1172

```
1103 Если (FitsInGroupSharedMemory(FFTDesc))
1105   Вызывает DispatchGSTwoForOneFFTCS( GraphBuilder, ShaderMap, FFTDesc, SrcTexture, SrcWindow, DstTexture, DstWindow, PreFilter, PostFilterParameters)
1112 Иначе
1112   Если (FFTDesc.IsForward())
1114     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "TwoForOneRealFFTImage1D(Forward)")
1117     Если (IsActive(PreFilter))
1119       Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( SrcTexture->Desc.Texture->Desc.Extent, SrcTexture->Desc.Texture->Desc.Format, FClearValueBinding::None, TexCreate_ShaderResource | TexCreate_UAV);
1125       Объявляет — FRDGTextureRef PreFilteredTexture = GraphBuilder.CreateTexture(Desc, TEXT("FFT.PreFilter"));
1127       Вызывает CopyImage2D( GraphBuilder, FFTDesc.ComputePassFlags, ShaderMap, /* SrcTexture = */ SrcTexture, SrcWindow, /* DstTexture = */ PreFilteredTexture, SrcWindow, PreFilter)
1133       Записывает в SrcTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc(PreFilteredTexture))
1136     Объявляет — FRDGTextureRef SpectralTexture = GraphBuilder.CreateTexture(DstTexture->Desc, TEXT("FFT.Spectral"));
1137     Вызывает ComplexFFTImage1D::MultiPass( GraphBuilder, ShaderMap, FFTDesc, /* SrcTexture = */ SrcTexture, SrcWindow, /* DstTexture = */ SpectralTexture, /* PostFilterParameters = */ nullptr, /* bScrubNaNs = */ true)
1145     Вызывает ensure(DstWindow.Min == FIntPoint::ZeroValue)
1146     Вызывает DispatchPackTwoForOneFFTPassCS( GraphBuilder, ShaderMap, FFTDesc, /* SrcTexture = */ GraphBuilder.CreateSRV(FRDGTextureSRVDesc(SpectralTexture)), /* DstTexture = */ DstTexture)
1151   Иначе
1153     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "TwoForOneRealFFTImage1D(Inverse)")
1156     Объявляет — FRDGTextureRef SpectralTexture = GraphBuilder.CreateTexture(SrcTexture->Desc.Texture->Desc, TEXT("FFT.Spectral"));
1157     Вызывает ensure(SrcWindow.Min == FIntPoint::ZeroValue)
1158     Вызывает DispatchPackTwoForOneFFTPassCS( GraphBuilder, ShaderMap, FFTDesc, /* SrcTexture = */ SrcTexture, /* DstTexture = */ SpectralTexture)
1164     Вызывает ensure(DstWindow.Min == FIntPoint::ZeroValue)
1165     Вызывает ComplexFFTImage1D::MultiPass( GraphBuilder, ShaderMap, FFTDesc, /* SrcTexture = */ GraphBuilder.CreateSRV(FRDGTextureSRVDesc(SpectralTexture)), SrcWindow, /* DstTexture = */ DstTexture, /* PostFilterParameters = */ PostFilterParameters, /* bScrubNaNs = */ false)
```

<a id="sym-1529711"></a>

## GPUFFT::FFTImage2D

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 1174 · function

```
void GPUFFT::FFTImage2D(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const FIntPoint & FrequencySize,bool bHorizontalFirst,FRDGTextureSRVRef SrcTexture,const FIntRect & ROIRect,FRDGTextureRef DstTexture)
```

AST · строки 1174–1215

```
1181 Объявляет — using GPUFFT::FFTDescription;
1184 Объявляет — const FIntRect FFTResultRect = ROIRect;
1185 Объявляет — const FIntPoint ImageSpaceExtent = ROIRect.Size();
1188 Объявляет — FFTDescription TwoForOneFFTDesc = (bHorizontalFirst) ? FFTDescription(FFT_XFORM_TYPE::FORWARD_HORIZONTAL, FrequencySize) : FFTDescription(FFT_XFORM_TYPE::FORWARD_VERTICAL, FrequencySize);
1189 Объявляет — FFTDescription ComplexFFTDesc = (bHorizontalFirst) ? FFTDescription(FFT_XFORM_TYPE::FORWARD_VERTICAL, FrequencySize) : FFTDescription(FFT_XFORM_TYPE::FORWARD_HORIZONTAL, FrequencySize);
1193 Объявляет — const uint32 FrequencyPadding = 2;
1195 Обновляет ComplexFFTDesc.NumScanLines операцией += с FrequencyPadding
1198 Объявляет — const FIntPoint TmpExent = (bHorizontalFirst) ? FIntPoint(FrequencySize.X + FrequencyPadding, ImageSpaceExtent.Y) : FIntPoint(ImageSpaceExtent.X, FrequencySize.Y + FrequencyPadding);
1200 Объявляет — const FIntRect TmpRect = FIntRect(FIntPoint(0, 0), TmpExent);
1203 Объявляет — FRDGTextureRef TempTexture = GraphBuilder.CreateTexture(DstTexture->Desc, DstTexture->Name);
1204 Вызывает TwoForOneRealFFTImage1D::MultiPass( GraphBuilder, ShaderMap, TwoForOneFFTDesc, SrcTexture, ROIRect, TempTexture, TmpRect)
1210 Вызывает ComplexFFTImage1D::MultiPass( GraphBuilder, ShaderMap, ComplexFFTDesc, GraphBuilder.CreateSRV(FRDGTextureSRVDesc(TempTexture)), TmpRect, DstTexture)
```

<a id="sym-1529712"></a>

## GPUFFT::ConvolutionWithTextureImage1D::MultiPass

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 1217 · function

```
void GPUFFT::ConvolutionWithTextureImage1D::MultiPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef TransformedKernel,FRDGTextureRef DstTexture)
```

Границы Ctags · строки 1217–1263

```
1225 Если (FitsInGroupSharedMemory(FFTDesc))
1227   Вызывает DispatchGSConvolutionWithTextureCS( GraphBuilder, ShaderMap, FFTDesc, SrcTexture, SrcWindow, TransformedKernel, DstTexture)
1231 Иначе
1233   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "ConvolutionWithTextureImage1D")
1236   Объявляет — const FIntPoint TargetExtent = FFTDesc.TransformExtent();
1237   Объявляет — const FIntRect TargetRect(FIntPoint(0, 0), TargetExtent);
1240   Объявляет — FRDGTextureRef SpectralTexture0 = GraphBuilder.CreateTexture(SrcTexture->Desc.Texture->Desc, TEXT("FFT.Spectral"));
1241   Вызывает ComplexFFTImage1D::MultiPass( GraphBuilder, ShaderMap, FFTDesc, /* SrcTexture = */ SrcTexture, SrcWindow, /* DstTexture = */ SpectralTexture0)
1247   Объявляет — FRDGTextureRef SpectralTexture1 = GraphBuilder.CreateTexture(SrcTexture->Desc.Texture->Desc, TEXT("FFT.Spectral"));
1248   Вызывает DispatchComplexMultiplyImagesCS( GraphBuilder, FFTDesc.ComputePassFlags, ShaderMap, FFTDesc.IsHorizontal(), /* SrcTexture = */ GraphBuilder.CreateSRV(FRDGTextureSRVDesc(SpectralTexture0)), TargetRect, TransformedKernel, /* DstTexture = */ SpectralTexture1)
1255   Объявляет — FFTDescription InvFFTDesc = FFTDesc;
1256   Записывает в InvFFTDesc.XFormType значение GetInverseOfXForm(FFTDesc.XFormType)
1258   Вызывает ComplexFFTImage1D::MultiPass( GraphBuilder, ShaderMap, InvFFTDesc, /* SrcTexture = */ GraphBuilder.CreateSRV(FRDGTextureSRVDesc(SpectralTexture1)), TargetRect, /* DstTexture = */ DstTexture)
```

<a id="sym-1529713"></a>

## GPUFFT::Convolution2DBufferSize

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 1265 · function

```
FIntPoint GPUFFT::Convolution2DBufferSize(const FIntPoint & FrequencySize,const bool bHorizontalFirst,const FIntPoint & ROIExtent)
```

AST · строки 1265–1297

```
1267 Объявляет — using GPUFFT::FFTDescription;
1268 Объявляет — using GPUFFT::FFT_XFORM_TYPE;
1270 Объявляет — FFTDescription TwoForOneFFTDesc;
1271 Записывает в TwoForOneFFTDesc.XFormType значение bHorizontalFirst ? FFT_XFORM_TYPE::FORWARD_HORIZONTAL : FFT_XFORM_TYPE::FORWARD_VERTICAL
1272 Записывает в TwoForOneFFTDesc.SignalLength значение bHorizontalFirst ? FrequencySize.X : FrequencySize.Y
1273 Записывает в TwoForOneFFTDesc.NumScanLines значение (bHorizontalFirst) ? ROIExtent.Y : ROIExtent.X
1276 Объявляет — FFTDescription ConvolutionFFTDesc;
1277 Записывает в ConvolutionFFTDesc.XFormType значение bHorizontalFirst ? FFT_XFORM_TYPE::FORWARD_VERTICAL : FFT_XFORM_TYPE::FORWARD_HORIZONTAL
1278 Записывает в ConvolutionFFTDesc.SignalLength значение bHorizontalFirst ? FrequencySize.Y : FrequencySize.X
1279 Записывает в ConvolutionFFTDesc.NumScanLines значение TwoForOneFFTDesc.SignalLength + 2
1281 Объявляет — FFTDescription TwoForOneIvnFFTDesc = TwoForOneFFTDesc;
1282 Записывает в TwoForOneIvnFFTDesc.XFormType значение GetInverseOfXForm(TwoForOneFFTDesc.XFormType)
1283 Объявляет — FIntPoint BufferSize;
1285 Если (FitsInGroupSharedMemory(ConvolutionFFTDesc))
1287   Объявляет — FFTDescription TmpDesc = TwoForOneFFTDesc;
1288   Обновляет TmpDesc.SignalLength операцией += с 2
1289   Записывает в BufferSize значение TmpDesc.TransformExtent()
1291 Иначе
1294   Записывает в BufferSize значение ConvolutionFFTDesc.TransformExtent()
1296 Возвращает BufferSize
```

<a id="sym-1529714"></a>

## CreateFrequencyDesc

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 1299 · function

```
FRDGTextureDesc CreateFrequencyDesc(const FIntPoint & FrequencySize,const bool bHorizontalFirst,const FIntPoint & SrcExtent)
```

AST · строки 1299–1309

```
1301 Объявляет — const FIntPoint FrequencyExtent = GPUFFT::Convolution2DBufferSize( FrequencySize, bHorizontalFirst, SrcExtent);
1304 Возвращает FRDGTextureDesc::Create2D( FrequencyExtent, GPUFFT::PixelFormat(), FClearValueBinding::None, TexCreate_ShaderResource | TexCreate_UAV)
```

<a id="sym-1529715"></a>

## GPUFFT::ConvolutionWithTextureImage2D

Source/Runtime/Renderer/Private/GPUFastFourierTransform.cpp, строка 1311 · function

```
void GPUFFT::ConvolutionWithTextureImage2D(FRDGBuilder & GraphBuilder,ERDGPassFlags ComputePassFlags,const FGlobalShaderMap * ShaderMap,const FIntPoint & FrequencySize,bool bHorizontalFirst,FRDGTextureRef TransformedKernel,FRDGTextureSRVRef SrcTexture,const FIntRect & ROIRect,FRDGTextureRef DstTexture,const FIntRect & DstRect,const FPreFilter & PreFilter,FRDGBufferRef PostFilterParameters,ETextureCreateFlags AdditionalTextureCreateFlags)
```

AST · строки 1311–1387

```
1323 Объявляет — FRDGTextureDesc SpectralDesc = CreateFrequencyDesc(FrequencySize, bHorizontalFirst, ROIRect.Size());
1324 Обновляет SpectralDesc.Flags операцией |= с AdditionalTextureCreateFlags
1327 Объявляет — const FIntRect FFTResultRect = ROIRect;
1328 Объявляет — const FIntPoint ROISize = ROIRect.Size();
1331 Объявляет — FFTDescription TwoForOneFFTDesc;
1332 Записывает в TwoForOneFFTDesc.XFormType значение bHorizontalFirst ? FFT_XFORM_TYPE::FORWARD_HORIZONTAL : FFT_XFORM_TYPE::FORWARD_VERTICAL
1333 Записывает в TwoForOneFFTDesc.SignalLength значение bHorizontalFirst ? FrequencySize.X : FrequencySize.Y
1334 Записывает в TwoForOneFFTDesc.NumScanLines значение (bHorizontalFirst) ? ROISize.Y : ROISize.X
1335 Записывает в TwoForOneFFTDesc.ComputePassFlags значение ComputePassFlags
1338 Объявляет — FIntRect SpectralOutputRect;
1340 Объявляет — FFTDescription TmpDesc = TwoForOneFFTDesc;
1341 Обновляет TmpDesc.SignalLength операцией += с 2
1342 Записывает в SpectralOutputRect значение FIntRect(FIntPoint(0, 0), TmpDesc.TransformExtent())
1345 Объявляет — FFTDescription ConvolutionFFTDesc;
1346 Записывает в ConvolutionFFTDesc.XFormType значение bHorizontalFirst ? FFT_XFORM_TYPE::FORWARD_VERTICAL : FFT_XFORM_TYPE::FORWARD_HORIZONTAL
1347 Записывает в ConvolutionFFTDesc.SignalLength значение bHorizontalFirst ? FrequencySize.Y : FrequencySize.X
1348 Записывает в ConvolutionFFTDesc.NumScanLines значение TwoForOneFFTDesc.SignalLength + 2
1349 Записывает в ConvolutionFFTDesc.ComputePassFlags значение ComputePassFlags
1351 Объявляет — FFTDescription TwoForOneIvnFFTDesc = TwoForOneFFTDesc;
1352 Записывает в TwoForOneIvnFFTDesc.XFormType значение GetInverseOfXForm(TwoForOneFFTDesc.XFormType)
1353 Записывает в TwoForOneIvnFFTDesc.ComputePassFlags значение ComputePassFlags
1359 Объявляет — FRDGTextureRef TwoForOneFFTOutput = GraphBuilder.CreateTexture(SpectralDesc, TEXT("FFT.TwoForOne"));
1360 Вызывает TwoForOneRealFFTImage1D::MultiPass( GraphBuilder, ShaderMap, TwoForOneFFTDesc, SrcTexture, ROIRect, TwoForOneFFTOutput, SpectralOutputRect, PreFilter, /* PostFilterParameters = */ nullptr)
1369 Объявляет — FRDGTextureRef ConvolutionOutput = GraphBuilder.CreateTexture(SpectralDesc, TEXT("FFT.Convolution"));
1370 Вызывает ConvolutionWithTextureImage1D::MultiPass( GraphBuilder, ShaderMap, ConvolutionFFTDesc, GraphBuilder.CreateSRV(FRDGTextureSRVDesc(TwoForOneFFTOutput)), SpectralOutputRect, TransformedKernel, ConvolutionOutput)
1380 Вызывает TwoForOneRealFFTImage1D::MultiPass( GraphBuilder, ShaderMap, TwoForOneIvnFFTDesc, GraphBuilder.CreateSRV(FRDGTextureSRVDesc(ConvolutionOutput)), SpectralOutputRect, DstTexture, DstRect, PreFilter, PostFilterParameters)
```

<a id="sym-1529716"></a>

## GPUFFT::GetInverseOfXForm

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 37 · function

```
FFT_XFORM_TYPE GPUFFT::GetInverseOfXForm(const FFT_XFORM_TYPE & XForm)
```

AST · строки 37–40

```
39 Возвращает static_cast<FFT_XFORM_TYPE> ((static_cast<int> (XForm) + 2) % 4)
```

<a id="sym-1529717"></a>

## GPUFFT::IsHorizontal

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 45 · prototype

```
bool GPUFFT::IsHorizontal(const FFT_XFORM_TYPE & XFormType)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529650)

Комментарий исходника

```
The direction of the associated transform type
```

<a id="sym-1529718"></a>

## GPUFFT::IsForward

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 50 · prototype

```
bool GPUFFT::IsForward(const FFT_XFORM_TYPE & XFormType)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529651)

Комментарий исходника

```
To determine if the transform is inverse or forward
```

<a id="sym-1529719"></a>

## GPUFFT::FFTDescription::FFTDescription

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 58 · prototype

```
GPUFFT::FFTDescription::FFTDescription(const FFT_XFORM_TYPE & XForm,const FIntPoint & XFormExtent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1529720"></a>

## GPUFFT::FFTDescription::FFTDescription

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 59 · function

```
GPUFFT::FFTDescription::FFTDescription()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1529721"></a>

## GPUFFT::FFTDescription::TransformExtent

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 62 · prototype

```
FIntPoint GPUFFT::FFTDescription::TransformExtent() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529653)

Комментарий исходника

```
The Transform extent used to construct the description
```

<a id="sym-1529722"></a>

## GPUFFT::FFTDescription::IsHorizontal

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 63 · prototype

```
bool GPUFFT::FFTDescription::IsHorizontal() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529654)

<a id="sym-1529723"></a>

## GPUFFT::FFTDescription::IsForward

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 64 · prototype

```
bool GPUFFT::FFTDescription::IsForward() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529655)

<a id="sym-1529724"></a>

## GPUFFT::FFTDescription::FFT_TypeName

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 65 · prototype

```
const TCHAR * GPUFFT::FFTDescription::FFT_TypeName() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529656)

<a id="sym-1529725"></a>

## GPUFFT::MaxScanLineLength

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 79 · prototype

```
uint32 GPUFFT::MaxScanLineLength()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529649)

Комментарий исходника

```
The largest power of two length scan line that can
be FFT'd with group shared memory.  Larger sizes require
a much slower (@todo) code path
```

<a id="sym-1529726"></a>

## GPUFFT::PixelFormat

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 84 · function

```
EPixelFormat GPUFFT::PixelFormat()
```

AST · строки 84–84

```
84 Возвращает PF_A32B32G32R32F
```

<a id="sym-1529727"></a>

## GPUFFT::IsActive

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 99 · function

```
bool GPUFFT::IsActive(const FPreFilter & Filter)
```

AST · строки 99–99

```
99 Возвращает (Filter.X < Filter.Y)
```

<a id="sym-1529728"></a>

## GPUFFT::ComplexFFTImage1D::MultiPass

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 129 · prototype

```
void GPUFFT::ComplexFFTImage1D::MultiPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture,FRDGBufferRef PostFilterParameters=nullptr,const bool bScrubNaNs=false)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529709)

Комментарий исходника

```
One Dimensional Fast Fourier Transform of two signals in a two dimensional buffer.
The each scanline of the float4 buffer is interpreted as two complex signals (x+iy and z + iw).

On input a scanline (lenght N) contains 2 interlaced signals float4(r,g,b,a) = {z_n, q_n}.
where z_n = r_n + i g_n  and q_n = b_n + i a_n

On output a scanline will be N  elements long with the following data layout
Entries k = [0,     N-1] hold  float4(Z_k, Q_k)
where the array {Z_k} is the transform of the signal {z_n}

@param Context     - RHI and ShadersMap
@param FFTDesc     - Defines the scanline direction and count and transform type
@param SrcWindow   - Location of the data in the SrcTexture to be transformed. Zero values pad
                     the data to fit the  FFTDesc TrasformExtent.
@param SrcTexture  - The two dimensional float4 input buffer to transform
@param DstBuffer   - The buffer to be populated by the result of the transform.
@param TmpBuffer   - A temporary buffer used when ping-ponging between iterations.
@param bScrubNaNs  - A flag to replace NaNs and negative values with zero.
                     This is for use when reading in real data as the first step in two-for-one multipass
@return            - True on success. Will only fail if the scanline length is not a power of two.
                    Not required to fit in group shared memory.

NB: This function does not transition resources.  That must be done by the calling scope.
```

<a id="sym-1529729"></a>

## GPUFFT::TwoForOneRealFFTImage1D::MultiPass

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 179 · prototype

```
void GPUFFT::TwoForOneRealFFTImage1D::MultiPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture,const FIntRect & DstWindow,const FPreFilter & PreFilter=FPreFilter (TNumericLimits<float>::Max (),TNumericLimits<float>::Lowest (),0.f),FRDGBufferRef PostFilterParameters=nullptr)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529710)

Комментарий исходника

```
One Dimensional Fast Fourier Transform of four real signals (rgba) in a two dimensional buffer.
The each scanline of the float4 buffer is interpreted four distinct real signals.

On input a scanline (lenght N) contains 4 interlaced signals {r_n, g_n, b_n, a_n}.
On output a scanline will be N + 2 elements long with the following data layout
Entries i = [0,     N/2] hold  float4(R_i, B_i).
Entries i = [N/2+1, N-1] hold  float4(G_i, A_i)
Entries i = N            hold  float4(G_N/2, A_N/2)
Entry   i = N + 1        hold  float4(G_0, A_0)

Here R_k, G_k ,B_k, A_k are complex (float2) values representing the transforms of the real signals r,g,b,a

Note: Due to the fact that r,g,b,a are real signals, R_0, B_0, G_0, A_0 are real values.
and will equal the sum of the signals , i.e. R_0 = sum(r_i, i=0..N-1).

Note if {x_n} is a real signal of length N, then the transfromed signal has the symmetry X_k = ComplexConjugate(X_{N-k})

@param Context    - RHI and ShadersMap
@param FFTDesc    - Defines the scanline direction and power-of-two length and transform type
@param SrcWindow  - Location of the data in the SrcTexture to be transformed. Zero values pad
                    the data to fit the  FFTDesc TrasformExtent.
@param SrcTexture - The two dimensional float4 input buffer to transform

@param DstBuffer  - The buffer to be populated by the result of the transform.
@param TmpBuffer  - A temporary target used in the multi-pass to ping-pong data.
@param PreFilter  - Values use to boost the intensity of any pixels.  Default value deactivates prefilter
                    The prefilter is only applied in the forward direction.

@return           - True on success.  Will only fail if the buffer is too large for supported transform method.

Requirements: On a forward transform, the DstBuffer must accommodate Context.SignalLength + 2 in the transform direction.
              On inverse transform the DstBuffer must accommodate Context.SignalLength in the transform direction.
NB: This function does not transition resources.  That must be done by the calling scope
```

<a id="sym-1529730"></a>

## GPUFFT::ConvolutionWithTextureImage1D::MultiPass

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 226 · prototype

```
void GPUFFT::ConvolutionWithTextureImage1D::MultiPass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const FFTDescription & FFTDesc,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef TransformedKernel,FRDGTextureRef DstTexture)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529712)

Комментарий исходника

```
One Dimensional convolution against a pre-convolved texture: does two complex signals at once.

The each scanline of the float4 buffer is interpreted as two complex signals (x+iy and z + iw).

------------------Breakdown of the convolution------------------------------------
On input:  Each scanline (length N) of the SrcTexture contains 2 interlaced signals
float4(a,b,c,d) = {z_n, q_n}  where z_n = a_n + i b_n  and q_n = c_n + i d_n

           Each scanline (length N) of the TransformedKernel contains 2 interlaced, pre-transformed
           signals  float4( TK1, TK2)

This function transforms the Src scanline to give two interlaced frequency signals float4(Z_k, Q_k)

The convolution is affected as a multiplication in frequency space:
      float4( ComplexMult(Z_k, TK1_k), ComplexMult(Q_k, TK2_k))

And inverse transform is applied to bring the result back to the input space.
---------------------------------------------------------------------------------


@param Context    - RHI and ShadersMap
@param FFTDesc    - Defines the scanline direction and count and transform type
@param TransformedKernel - A texture that contains a transformed convolution kernel.
@param SrcTexture - The two dimensional float4 input buffer to transform
@param SrcWindow  - Location of the data in the SrcTexture to be transformed. Zero values pad
                    the data to fit the  FFTDesc TrasformExtent.
@param DstBuffer  - The buffer to be populated by the result of the transform.
@param TmpBuffer  - A temporary buffer used in the multi-pass formulation.

@return           - True on success.  Will only fail if the buffer is too large for supported transform method

NB: This function does not transition resources.  That must be done by the calling scope.
```

<a id="sym-1529731"></a>

## GPUFFT::FFTImage2D

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 252 · prototype

```
void GPUFFT::FFTImage2D(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,const FIntPoint & FrequencySize,bool bHorizontalFirst,FRDGTextureSRVRef SrcTexture,const FIntRect & ROIRect,FRDGTextureRef ResultTexture)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529711)

Комментарий исходника

```
Two Dimensional transform of an image

@param FrequencySize     - The nominal count of frequencies in both directions.
@param bHornizontalFirst - Defines the data layout of the 2d transform in spectral space.

@param ROIRect     - The Region Of Interest: Defines the src data in the SrcTexture and the location of the result in the ResultUAV
@param SrcTexture  - Input float4 Image.  Each channel is a seperate signal to be convolved with the corresponding channel in the Kernel
@param ResultBuffer   - UAV buffer that will hold the result.
@param TmpBuffer0 - Temp float4 buffer with pixelformat PF_A32B32G32R32F

NB: TmpBuffers must be (bHorizontalFirst) ? FIntPoint(FrequencySize .X + 2, ROIRect.Size().Y) : FIntPoint(ROIRect.Size().X, FrequencySize .Y + 2);

NB: This function does not transition resources on the Src or Target.  That must be done by the calling scope.
```

<a id="sym-1529732"></a>

## GPUFFT::ConvolutionWithTextureImage2D

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 285 · prototype

```
void GPUFFT::ConvolutionWithTextureImage2D(FRDGBuilder & GraphBuilder,ERDGPassFlags ComputePassFlags,const FGlobalShaderMap * ShaderMap,const FIntPoint & FrequencySize,bool bHorizontalFirst,FRDGTextureRef TransformedKernel,FRDGTextureSRVRef SrcTexture,const FIntRect & ROIRect,FRDGTextureRef DstTexture,const FIntRect & DstRect,const FPreFilter & PreFilter,FRDGBufferRef PostFilterParameters,ETextureCreateFlags AdditionalTextureCreateFlags)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529715)

Комментарий исходника

```
Two Dimensional convolution of an image with a pre-convolved kernel.

@param FrequencySize     - The nominal count of frequencies in both directions.
@param bHornizontalFirst - Defines the data layout of the 2d transform in spectral space.
@param TransformedKernel - The result of a two dimensional transform of the kernel.  Note, the transform order in constructing the 
                           TransformedKernel (e.g. bHorizontal first) must match the call here to have compatible data layout. 
@param ROIRect     - The Region Of Interest: Defines the src data in the SrcTexture and the location of the result in the ResultUAV
@param SrcTexture  - Input float4 Image.  Each channel is a seperate signal to be convolved with the corresponding channel in the Kernel
@param ResultUAV   - UAV buffer that will hold the result.
@param TmpBuffer0 - Temp float4 buffer with pixelformat PF_A32B32G32R32F 
@param TmpBuffer1 - Temp float4 buffer with pixelformat PF_A32B32G32R32F

NB: The TransformedKernel should have the same frequencies and layout as transforming the SrcTexture in two dimensions 
    ie. FrequencySize + (bHorizontalFirst) ? FIntPoint(2, 0) : (0, 2);

NB: both TmpBuffers must be (bHorizontalFirst) ? FIntPoint(FrequencySize .X + 2, ROIRect.Size().Y) : FIntPoint(ROIRect.Size().X, FrequencySize .Y + 2);

NB: This function does not transition resources on the Src or Target.  That must be done by the calling scope.

The Src and Dst textures can be re-used as the tmp buffers (Dst->TmpBuffer0, Src->TmpBuffer1) provided they are large enough.
```

<a id="sym-1529733"></a>

## GPUFFT::Convolution2DBufferSize

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 298 · prototype

```
FIntPoint GPUFFT::Convolution2DBufferSize(const FIntPoint & FrequencySize,const bool bHorizontalFirst,const FIntPoint & SrcExtent)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529713)

<a id="sym-1529734"></a>

## GPUFFT::CopyImage2D

Source/Runtime/Renderer/Private/GPUFastFourierTransform.h, строка 316 · prototype

```
void GPUFFT::CopyImage2D(FRDGBuilder & GraphBuilder,ERDGPassFlags ComputePassFlags,const FGlobalShaderMap * ShaderMap,FRDGTextureSRVRef SrcTexture,const FIntRect & SrcWindow,FRDGTextureRef DstTexture,const FIntRect & DstWindow,const FPreFilter & PreFilter=FPreFilter (TNumericLimits<float>::Max (),TNumericLimits<float>::Lowest (),0.f))
```

[Разбор связанной реализации](symbols-1530.md#sym-1529708)

Комментарий исходника

```
Copy a float4 image and possibly amplify the intensity of select pixels.  

@param Context    - RHI and ShadersMap
@param SrcWindow  - Location of the data in the SrcTexture to be copied.
@param SrcTexture - The two dimensional float4 input buffer to transform
@param DstWindow  - Window that images will be copied.
@param DstUVA     - The destination buffer
@param PreFilter  - Values use to boost the intensity of any pixels.  Default value deactivates prefilter

Data in the SrcWindow is copied into the DstWindow with no-rescaling. If the SrcWindow
is smaller then the DstWindow, zeros will pad the result.  If the SrcWindow is larger 
then the DstWindow, data will be lost.

NB: This function does not transition resources.  That must be done by the calling scope.
```

<a id="sym-1529735"></a>

## PlatformSupportsFeedbackCompaction

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.cpp, строка 7 · function

```
bool PlatformSupportsFeedbackCompaction(EShaderPlatform Platform)
```

AST · строки 7–11

```
10 Возвращает DoesPlatformSupportLumenGI(Platform) || UseVirtualTexturing(Platform)
```

<a id="sym-1529736"></a>

## FBuildFeedbackHashTableIndirectArgsCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.cpp, строка 13 · function

```
bool FBuildFeedbackHashTableIndirectArgsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат PlatformSupportsFeedbackCompaction с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает PlatformSupportsFeedbackCompaction(Parameters.Platform)
```

<a id="sym-1529737"></a>

## FBuildFeedbackHashTableIndirectArgsCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.cpp, строка 18 · function

```
void FBuildFeedbackHashTableIndirectArgsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 18–22

```
20 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
21 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), 1)
```

<a id="sym-1529738"></a>

## FBuildFeedbackHashTableCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.cpp, строка 26 · function

```
bool FBuildFeedbackHashTableCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат PlatformSupportsFeedbackCompaction с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает PlatformSupportsFeedbackCompaction(Parameters.Platform)
```

<a id="sym-1529739"></a>

## FBuildFeedbackHashTableCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.cpp, строка 31 · function

```
void FBuildFeedbackHashTableCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 31–35

```
33 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
34 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529740"></a>

## FCompactFeedbackHashTableCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.cpp, строка 39 · function

```
bool FCompactFeedbackHashTableCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат PlatformSupportsFeedbackCompaction с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает PlatformSupportsFeedbackCompaction(Parameters.Platform)
```

<a id="sym-1529741"></a>

## FCompactFeedbackHashTableCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.cpp, строка 44 · function

```
void FCompactFeedbackHashTableCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 44–48

```
46 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
47 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GetGroupSize())
```

<a id="sym-1529742"></a>

## FBuildFeedbackHashTableIndirectArgsCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 11 · prototype

```
FBuildFeedbackHashTableIndirectArgsCS::DECLARE_GLOBAL_SHADER(FBuildFeedbackHashTableIndirectArgsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529743"></a>

## FBuildFeedbackHashTableIndirectArgsCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 12 · prototype

```
FBuildFeedbackHashTableIndirectArgsCS::SHADER_USE_PARAMETER_STRUCT(FBuildFeedbackHashTableIndirectArgsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529744"></a>

## FBuildFeedbackHashTableIndirectArgsCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 24 · prototype

```
bool FBuildFeedbackHashTableIndirectArgsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529736)

<a id="sym-1529745"></a>

## FBuildFeedbackHashTableIndirectArgsCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 25 · prototype

```
void FBuildFeedbackHashTableIndirectArgsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529737)

<a id="sym-1529746"></a>

## FBuildFeedbackHashTableCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 32 · prototype

```
FBuildFeedbackHashTableCS FBuildFeedbackHashTableCS::SHADER_USE_PARAMETER_STRUCT(FBuildFeedbackHashTableCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529747"></a>

## FBuildFeedbackHashTableCS::GetGroupSize

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 49 · function

```
uint32 FBuildFeedbackHashTableCS::GetGroupSize()
```

AST · строки 49–49

```
49 Возвращает 64
```

<a id="sym-1529748"></a>

## FBuildFeedbackHashTableCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 50 · prototype

```
bool FBuildFeedbackHashTableCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529738)

<a id="sym-1529749"></a>

## FBuildFeedbackHashTableCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 51 · prototype

```
void FBuildFeedbackHashTableCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529739)

<a id="sym-1529750"></a>

## FCompactFeedbackHashTableCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 58 · prototype

```
FCompactFeedbackHashTableCS FCompactFeedbackHashTableCS::SHADER_USE_PARAMETER_STRUCT(FCompactFeedbackHashTableCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529751"></a>

## FCompactFeedbackHashTableCS::GetGroupSize

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 76 · function

```
uint32 FCompactFeedbackHashTableCS::GetGroupSize()
```

AST · строки 76–76

```
76 Возвращает 64
```

<a id="sym-1529752"></a>

## FCompactFeedbackHashTableCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 77 · prototype

```
bool FCompactFeedbackHashTableCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529740)

<a id="sym-1529753"></a>

## FCompactFeedbackHashTableCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUFeedbackCompaction.h, строка 78 · prototype

```
void FCompactFeedbackHashTableCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529741)

<a id="sym-1529754"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 48 · prototype

```
CSV_DEFINE_CATEGORY(GPUScene,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

Комментарий исходника

```
Defaults to being disabled, enable using the command line argument: -CsvCategory GPUScene
```

<a id="sym-1529755"></a>

## DEFINE_GPU_STAT

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 50 · prototype

```
DEFINE_GPU_STAT(GPUSceneUpdate)
```

[Одноимённые определения макроса](macros.md#macro-406)

<a id="sym-1529756"></a>

## ConstructDefault

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 54 · function

```
void ConstructDefault(FGPUSceneResourceParameters & GPUScene,FRDGBuilder & GraphBuilder)
```

AST · строки 54–70

```
56 Объявляет — FRDGBufferRef DummyBufferVec4 = GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f));
57 Записывает в GPUScene.GPUSceneInstanceSceneData значение GraphBuilder.CreateSRV(DummyBufferVec4)
58 Записывает в GPUScene.GPUSceneInstancePayloadData значение GraphBuilder.CreateSRV(DummyBufferVec4)
59 Записывает в GPUScene.GPUScenePrimitiveSceneData значение GraphBuilder.CreateSRV(DummyBufferVec4)
60 Записывает в GPUScene.GPUSceneLightmapData значение GraphBuilder.CreateSRV(DummyBufferVec4)
61 Объявляет — FRDGBufferRef DummyBufferLight = GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FLightSceneData));
62 Записывает в GPUScene.GPUSceneLightData значение GraphBuilder.CreateSRV(DummyBufferLight)
63 Записывает в GPUScene.CommonParameters.GPUSceneFrameNumber значение 0u
64 Записывает в GPUScene.CommonParameters.GPUSceneMaxAllocatedInstanceId значение 0
65 Записывает в GPUScene.CommonParameters.GPUSceneMaxPersistentPrimitiveIndex значение 0
66 Записывает в GPUScene.CommonParameters.GPUSceneNumLightmapDataItems значение 0
67 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeLog2 значение 0u
68 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeMask значение 0u
69 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileStride значение 0u
```

<a id="sym-1529757"></a>

## IMPLEMENT_SCENE_UB_STRUCT

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 72 · prototype

```
IMPLEMENT_SCENE_UB_STRUCT(FGPUSceneResourceParameters,GPUScene,ConstructDefault)
```

[Одноимённые определения макроса](macros.md#macro-666)

<a id="sym-1529758"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 75 · prototype

```
FGPUSceneWriterUniformParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FGPUSceneCommonParameters,CommonParameters)
```

[Одноимённые определения макроса](macros.md#macro-1789)

<a id="sym-1529759"></a>

## LLM_DEFINE_TAG

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 166 · prototype

```
LLM_DEFINE_TAG(GPUScene,NAME_None,NAME_None,GET_STATFNAME (STAT_GPUSceneLLM),GET_STATFNAME (STAT_GPUSceneSummaryLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1529760"></a>

## PartitionUpdateRanges

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 180 · function

```
int32 PartitionUpdateRanges(FParallelUpdateRanges & Ranges,int32 ItemCount,bool bAllowParallel)
```

AST · строки 180–202

```
182 Если (ItemCount < 256 || !bAllowParallel)
184   Записывает в Ranges.Range[0].ItemStart значение 0
185   Записывает в Ranges.Range[0].ItemCount значение ItemCount
186   Возвращает 1
189 Объявляет — const int32 RangeCount = Align(ItemCount, 4) >> 2;
191 Записывает в Ranges.Range[0].ItemCount значение RangeCount
192 Записывает в Ranges.Range[1].ItemCount значение RangeCount
193 Записывает в Ranges.Range[2].ItemCount значение RangeCount
195 Записывает в Ranges.Range[0].ItemStart значение 0
196 Записывает в Ranges.Range[1].ItemStart значение RangeCount
197 Записывает в Ranges.Range[2].ItemStart значение RangeCount * 2
198 Записывает в Ranges.Range[3].ItemStart значение RangeCount * 3
199 Записывает в Ranges.Range[3].ItemCount значение ItemCount - Ranges.Range[3].ItemStart
201 Возвращает Ranges.Range[3].ItemCount > 0 ? 4 : 3
```

<a id="sym-1529761"></a>

## UE::Renderer::Private::PackInstanceDataFlags

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 206 · function

```
FORCEINLINE_GPUSCENE uint32 UE::Renderer::Private::PackInstanceDataFlags(FInstanceDataFlags Flags)
```

AST · строки 206–222

```
208 Объявляет — uint32 PackedFlags = 0x0;
209 Обновляет PackedFlags операцией |= с Flags.bHasPerInstanceRandom ? INSTANCE_SCENE_DATA_FLAG_HAS_RANDOM : 0u
210 Обновляет PackedFlags операцией |= с Flags.bHasPerInstanceCustomData ? INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA : 0u
211 Обновляет PackedFlags операцией |= с Flags.bHasPerInstanceDynamicData ? INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA : 0u
212 Обновляет PackedFlags операцией |= с Flags.bHasPerInstanceSkinningData ? INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA : 0u
213 Обновляет PackedFlags операцией |= с Flags.bHasPerInstanceLMSMUVBias ? INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS : 0u
214 Обновляет PackedFlags операцией |= с Flags.bHasPerInstanceHierarchyOffset ? INSTANCE_SCENE_DATA_FLAG_HAS_HIERARCHY_OFFSET : 0u
215 Обновляет PackedFlags операцией |= с Flags.bHasPerInstanceLocalBounds ? INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS : 0u
216 Обновляет PackedFlags операцией |= с Flags.bHasPerInstancePayloadExtension ? INSTANCE_SCENE_DATA_FLAG_HAS_PAYLOAD_EXTENSION : 0u
217 Ветка препроцессора — #if WITH_EDITOR
218   Обновляет PackedFlags операцией |= с Flags.bHasPerInstanceEditorData ? INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA : 0u
221 Возвращает PackedFlags
```

<a id="sym-1529762"></a>

## FGPUScenePrimitiveCollector::Add

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 225 · function

```
void FGPUScenePrimitiveCollector::Add(const FMeshBatchDynamicPrimitiveData * MeshBatchData,const FPrimitiveUniformShaderParameters & PrimitiveShaderParams,uint32 NumInstances,uint32 & OutPrimitiveIndex,uint32 & OutInstanceSceneDataOffset)
```

AST · строки 225–271

```
232 Вызывает check(GPUSceneDynamicContext != nullptr)
233 Вызывает check(!bCommitted)
237 Если (UploadData == nullptr)
239   Записывает в UploadData значение AllocateUploadData()
242 Объявляет — const int32 PrimitiveIndex = UploadData->PrimitiveData.Num();
243 Объявляет — FPrimitiveData& PrimitiveData = UploadData->PrimitiveData.AddDefaulted_GetRef();
245 Если (MeshBatchData != nullptr)
248   Вызывает MeshBatchData->Validate(NumInstances)
249   Записывает в PrimitiveData.SourceData значение *MeshBatchData
252 Объявляет — const int32 PayloadFloat4Stride = PrimitiveData.SourceData.GetPayloadFloat4Stride();
254 Записывает в PrimitiveData.ShaderParams значение &PrimitiveShaderParams
255 Записывает в PrimitiveData.NumInstances значение NumInstances
256 Записывает в PrimitiveData.LocalInstanceSceneDataOffset значение UploadData->TotalInstanceCount
257 Записывает в PrimitiveData.LocalPayloadDataOffset значение PayloadFloat4Stride > 0 ? UploadData->InstancePayloadDataFloat4Count : INDEX_NONE
259 Обновляет UploadData->TotalInstanceCount операцией += с NumInstances
260 Обновляет UploadData->InstancePayloadDataFloat4Count операцией += с PayloadFloat4Stride * NumInstances
262 Если (PrimitiveData.SourceData.DataWriterGPU.IsBound())
265   Вызывает UploadData->GPUWritePrimitives.Add(PrimitiveIndex)
269 Записывает в OutPrimitiveIndex значение PrimitiveIndex
270 Записывает в OutInstanceSceneDataOffset значение PrimitiveData.LocalInstanceSceneDataOffset
```

<a id="sym-1529763"></a>

## FGPUScenePrimitiveCollector::GetPrimitiveShaderParameters

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 273 · function

```
const FPrimitiveUniformShaderParameters * FGPUScenePrimitiveCollector::GetPrimitiveShaderParameters(int32 DrawPrimitiveId) const
```

AST · строки 273–284

```
275 Если (UploadData != nullptr && (DrawPrimitiveId & GPrimIDDynamicFlag) != 0)
277   Объявляет — int32 DynamicPrimitiveIndex = DrawPrimitiveId & (~GPrimIDDynamicFlag);
278   Если (UploadData->PrimitiveData.IsValidIndex(DynamicPrimitiveIndex))
280     Возвращает UploadData->PrimitiveData[DynamicPrimitiveIndex].ShaderParams
283 Возвращает nullptr
```

<a id="sym-1529764"></a>

## FGPUScenePrimitiveCollector::CheckPrimitiveProcessed

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 288 · function

```
void FGPUScenePrimitiveCollector::CheckPrimitiveProcessed(uint32 PrimitiveIndex,const FGPUScene & GPUScene) const
```

AST · строки 288–307

```
290 Вызывает checkf(UploadData != nullptr && bCommitted, TEXT("Dynamic Primitive index %u has not been fully processed. The collector hasn't collected anything or hasn't been uploaded."), PrimitiveIndex)
292 Если (UploadData != nullptr)
294   Вызывает checkf(PrimitiveIndex < uint32(UploadData->PrimitiveData.Num()), TEXT("Dynamic Primitive index %u has not been fully processed. The specified index is out of range [0,%d)."), PrimitiveIndex, UploadData->PrimitiveData.Num())
297   Объявляет — const FMeshBatchDynamicPrimitiveData& SourceData = UploadData->PrimitiveData[PrimitiveIndex].SourceData;
298   Если (!SourceData.DataWriterGPU.IsBound() || SourceData.DataWriterGPUPass == EGPUSceneGPUWritePass::None)
300     Завершает вызов без значения
305 Объявляет — const uint32 PrimitiveId = GetPrimitiveIdRange().GetLowerBoundValue() + PrimitiveIndex;
306 Вызывает checkf(!GPUScene.HasPendingGPUWrite(PrimitiveId), TEXT("Dynamic Primitive index %u has not been fully processed. The GPU scene still has a pending deferred write for the primitive, it has not been fully processed yet."), PrimitiveIndex)
```

<a id="sym-1529765"></a>

## FGPUScenePrimitiveCollector::Commit

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 311 · function

```
void FGPUScenePrimitiveCollector::Commit()
```

AST · строки 311–319

```
313 Вызывает ensure(!bCommitted)
314 Если (UploadData)
316   Записывает в PrimitiveIdRange значение GPUSceneDynamicContext->GPUScene.CommitPrimitiveCollector(*this)
318 Записывает в bCommitted значение true
```

<a id="sym-1529766"></a>

## FGPUScenePrimitiveCollector::AllocateUploadData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 321 · function

```
FGPUScenePrimitiveCollector::FUploadData * FGPUScenePrimitiveCollector::AllocateUploadData()
```

Возвращает результат GPUSceneDynamicContext->AllocateDynamicPrimitiveData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает GPUSceneDynamicContext->AllocateDynamicPrimitiveData()
```

<a id="sym-1529767"></a>

## ValidateInstanceUploadInfo

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 347 · function

```
void ValidateInstanceUploadInfo(const FInstanceUploadInfo & UploadInfo,FRDGBuffer * InstancePayloadDataBuffer)
```

AST · строки 347–412

```
349 Объявляет — const bool bHasRandomID = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_RANDOM) != 0u;
350 Объявляет — const bool bHasCustomData = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA) != 0u;
351 Объявляет — const bool bHasDynamicData = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA) != 0u;
352 Объявляет — const bool bHasLightShadowUVBias = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS) != 0u;
353 Объявляет — const bool bHasSkinningData = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA) != 0u;
354 Объявляет — const bool bHasHierarchyOffset = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_HIERARCHY_OFFSET) != 0u;
355 Объявляет — const bool bHasLocalBounds = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS) != 0u;
356 Объявляет — const bool bHasPayloadExtension = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_PAYLOAD_EXTENSION) != 0u;
357 Ветка препроцессора — #if WITH_EDITOR
358   Объявляет — const bool bHasEditorData = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA) != 0u;
361 Вызывает check(!bHasRandomID || UploadInfo.InstanceRandomID.Num() == UploadInfo.NumInstances)
362 Вызывает check(UploadInfo.InstanceLightShadowUVBias.Num() == (bHasLightShadowUVBias ? UploadInfo.NumInstances : 0))
363 Вызывает check(UploadInfo.InstanceSkinningData.Num() == (bHasSkinningData ? UploadInfo.NumInstances : 0))
364 Вызывает check(UploadInfo.InstanceHierarchyOffset.Num() == (bHasHierarchyOffset ? UploadInfo.NumInstances : 0))
365 Ветка препроцессора — #if WITH_EDITOR
366   Вызывает check(UploadInfo.InstanceEditorData.Num() == (bHasEditorData ? UploadInfo.NumInstances : 0))
369 Если (bHasCustomData)
372   Вызывает check(UploadInfo.InstanceCustomDataCount * UploadInfo.NumInstances == UploadInfo.InstanceCustomData.Num())
374 Иначе
376   Вызывает check(UploadInfo.InstanceCustomDataCount == 0)
379 Если (bHasPayloadExtension)
381   Вызывает check(UploadInfo.InstancePayloadExtensionCount > 0)
382   Вызывает check(UploadInfo.InstancePayloadExtensionCount <= PRIMITIVE_SCENE_DATA_MAX_PAYLOAD_EXTENSION_SIZE)
383   Вызывает check(UploadInfo.InstancePayloadExtensionCount * UploadInfo.NumInstances == UploadInfo.InstancePayloadExtension.Num())
385 Иначе
387   Вызывает check(UploadInfo.InstancePayloadExtensionCount == 0 && UploadInfo.InstancePayloadExtension.Num() == 0)
390 Если (UploadInfo.InstanceSceneDataBuffers != nullptr)
392   Если (UploadInfo.InstanceSceneDataBuffers->GetNumInstances() > 0 && !ensure(UploadInfo.InstanceSceneDataBuffers->GetPrimitiveToRelativeWorld().Equals(UploadInfo.PrimitiveToWorld)))
394     Вызывает UE_LOGF(LogTemp, Warning, "Mismatched Primitive transform! primitive ID %d", UploadInfo.PrimitiveID)
396   Вызывает check(UploadInfo.InstanceSceneDataBuffers->GetReadView().InstanceToPrimitiveRelative.Num() == UploadInfo.NumInstances)
399   Вызывает check(UploadInfo.InstanceSceneDataBuffers->GetReadView().PrevInstanceToPrimitiveRelative.Num() == (bHasDynamicData ? UploadInfo.NumInstances : 0))
401 Иначе
403   Вызывает check(UploadInfo.InstanceDynamicData.Num() == (bHasDynamicData ? UploadInfo.NumInstances : 0))
404   Вызывает check(UploadInfo.NumInstances == UploadInfo.PrimitiveInstances.Num() || UploadInfo.NumInstances == 1 && UploadInfo.PrimitiveInstances.IsEmpty())
407 Если (UploadInfo.PrimitiveSceneInfo)
409   Вызывает check(UploadInfo.PrimitiveSceneInfo->GetNumInstanceSceneDataEntries() == UploadInfo.NumInstances)
```

<a id="sym-1529768"></a>

## ValidateInstanceUploadInfo

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 414 · function

```
void ValidateInstanceUploadInfo(const FInstanceUploadInfo &,FRDGBuffer *)
```

AST · строки 414–414

```
414 Пустое тело функции.
```

<a id="sym-1529769"></a>

## FUploadDataSourceAdapterScenePrimitives::FUploadDataSourceAdapterScenePrimitives

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 432 · function

```
FUploadDataSourceAdapterScenePrimitives::FUploadDataSourceAdapterScenePrimitives(FScene & InScene,uint32 InSceneFrameNumber,TArray<FPersistentPrimitiveIndex> InPrimitivesToUpdate,TArray<EPrimitiveDirtyState> InPrimitiveDirtyState)
```

AST · строки 432–437

```
433 Инициализирует — : Scene(InScene) , SceneFrameNumber(InSceneFrameNumber) , PrimitivesToUpdate(MoveTemp(InPrimitivesToUpdate)) , PrimitiveDirtyState(MoveTemp(InPrimitiveDirtyState))
437 Пустое тело функции.
```

<a id="sym-1529770"></a>

## FUploadDataSourceAdapterScenePrimitives::NumPrimitivesToUpload

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 442 · function

```
FORCEINLINE_GPUSCENE int32 FUploadDataSourceAdapterScenePrimitives::NumPrimitivesToUpload() const
```

Возвращает результат PrimitivesToUpdate.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает PrimitivesToUpdate.Num()
```

<a id="sym-1529771"></a>

## FUploadDataSourceAdapterScenePrimitives::GetItemPrimitiveIds

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 447 · function

```
FORCEINLINE_GPUSCENE TArrayView<const uint32> FUploadDataSourceAdapterScenePrimitives::GetItemPrimitiveIds() const
```

AST · строки 447–450

```
449 Возвращает TArrayView<const uint32>(reinterpret_cast<const uint32 *>(PrimitivesToUpdate.GetData()), PrimitivesToUpdate.Num())
```

<a id="sym-1529772"></a>

## FUploadDataSourceAdapterScenePrimitives::GetPrimitiveInfoHeader

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 456 · function

```
FORCEINLINE_GPUSCENE void FUploadDataSourceAdapterScenePrimitives::GetPrimitiveInfoHeader(int32 ItemIndex,FPrimitiveUploadInfoHeader & PrimitiveUploadInfo) const
```

AST с фрагментами · строки 456–484

```
458 Объявляет — const FPersistentPrimitiveIndex PersistentPrimitiveIndex = PrimitivesToUpdate[ItemIndex];
459 Объявляет — const int32 PrimitiveID = Scene.GetPrimitiveIndex(PersistentPrimitiveIndex);
460 Вызывает check(Scene.PrimitiveSceneProxies.IsValidIndex(PrimitiveID))
462 Объявляет — const FPrimitiveSceneProxy* RESTRICT PrimitiveSceneProxy = Scene.PrimitiveSceneProxies[PrimitiveID];
463 Объявляет — const FPrimitiveSceneInfo* RESTRICT PrimitiveSceneInfo = PrimitiveSceneProxy->GetPrimitiveSceneInfo();
465 Записывает в PrimitiveUploadInfo.PrimitiveID значение uint32(PersistentPrimitiveIndex.Index)
466 Записывает в PrimitiveUploadInfo.LightmapUploadCount значение PrimitiveSceneInfo->GetNumLightmapDataEntries()
467 Записывает в PrimitiveUploadInfo.NaniteSceneProxy значение PrimitiveSceneProxy->IsNaniteMesh() ? static_cast<const Nanite::FSceneProxyBase*>(PrimitiveSceneProxy) : nullptr
468 Записывает в PrimitiveUploadInfo.PrimitiveSceneInfo значение PrimitiveSceneInfo
470 Записывает в PrimitiveUploadInfo.InstancePayloadDataOffset значение PrimitiveSceneInfo->GetInstancePayloadDataOffset()
471 Записывает в PrimitiveUploadInfo.InstancePayloadDataStride значение PrimitiveSceneInfo->GetInstancePayloadDataStride()
473 Записывает в PrimitiveUploadInfo.InstanceSceneDataOffset значение PrimitiveSceneInfo->GetInstanceSceneDataOffset()
475 Если (PrimitiveSceneProxy->IsInstanceDataGPUOnly())
477   Записывает в PrimitiveUploadInfo.NumInstanceUploads значение 0
479 Иначе
481   Записывает в PrimitiveUploadInfo.NumInstanceUploads значение PrimitiveSceneInfo->GetNumInstanceSceneDataEntries()
483 Вызывает check(PrimitiveUploadInfo.NumInstanceUploads == 0 || PrimitiveUploadInfo.InstanceSceneDataOffset >= 0)
```

<a id="sym-1529773"></a>

## FUploadDataSourceAdapterScenePrimitives::GetPrimitiveShaderData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 490 · function

```
FORCEINLINE_GPUSCENE void FUploadDataSourceAdapterScenePrimitives::GetPrimitiveShaderData(int32 ItemIndex,FVector4f * RESTRICT OutData) const
```

AST с фрагментами · строки 490–499

```
492 Объявляет — const FPersistentPrimitiveIndex PersistentPrimitiveIndex = PrimitivesToUpdate[ItemIndex];
493 Объявляет — const int32 PrimitiveID = Scene.GetPrimitiveIndex(PersistentPrimitiveIndex);
494 Если (ensure(Scene.PrimitiveSceneProxies.IsValidIndex(PrimitiveID)))
496   Объявляет — const FPrimitiveSceneProxy* RESTRICT PrimitiveSceneProxy = Scene.PrimitiveSceneProxies[PrimitiveID];
497   Вызывает FPrimitiveSceneShaderData::BuildDataFromProxy(PrimitiveSceneProxy, OutData)
```

<a id="sym-1529774"></a>

## FUploadDataSourceAdapterScenePrimitives::GetInstanceInfo

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 501 · function

```
FORCEINLINE_GPUSCENE void FUploadDataSourceAdapterScenePrimitives::GetInstanceInfo(int32 ItemIndex,FInstanceUploadInfo & InstanceUploadInfo) const
```

AST · строки 501–511

```
503 Объявляет — const FPersistentPrimitiveIndex PersistentPrimitiveIndex = PrimitivesToUpdate[ItemIndex];
504 Объявляет — const int32 PrimitiveID = Scene.GetPrimitiveIndex(PersistentPrimitiveIndex);
506 Вызывает check(Scene.PrimitiveSceneProxies.IsValidIndex(PrimitiveID))
507 Вызывает check(PrimitiveDirtyState[PersistentPrimitiveIndex.Index] != EPrimitiveDirtyState::Removed)
509 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = Scene.PrimitiveSceneProxies[PrimitiveID];
510 Вызывает InstanceUploadInfo.SetPrimitiveData(PrimitiveSceneProxy, PersistentPrimitiveIndex, SceneFrameNumber)
```

<a id="sym-1529775"></a>

## FUploadDataSourceAdapterScenePrimitives::GetLightMapInfo

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 513 · function

```
FORCEINLINE_GPUSCENE bool FUploadDataSourceAdapterScenePrimitives::GetLightMapInfo(int32 ItemIndex,FLightMapUploadInfo & UploadInfo) const
```

AST · строки 513–528

```
515 Объявляет — const FPersistentPrimitiveIndex PersistentPrimitiveIndex = PrimitivesToUpdate[ItemIndex];
516 Объявляет — const int32 PrimitiveID = Scene.GetPrimitiveIndex(PersistentPrimitiveIndex);
517 Если (Scene.PrimitiveSceneProxies.IsValidIndex(PrimitiveID))
519   Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = Scene.PrimitiveSceneProxies[PrimitiveID];
521   Вызывает PrimitiveSceneProxy->GetLCIs(UploadInfo.LCIs)
522   Вызывает check(UploadInfo.LCIs.Num() == PrimitiveSceneProxy->GetPrimitiveSceneInfo()->GetNumLightmapDataEntries())
523   Записывает в UploadInfo.LightmapDataOffset значение PrimitiveSceneProxy->GetPrimitiveSceneInfo()->GetLightmapDataOffset()
524   Возвращает true
527 Возвращает false
```

<a id="sym-1529776"></a>

## FGPUScene::SetEnabled

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 536 · function

```
void FGPUScene::SetEnabled(EShaderPlatform InShaderPlatform)
```

AST · строки 536–540

```
538 Записывает в ShaderPlatform значение InShaderPlatform
539 Записывает в bIsEnabled значение UseGPUScene(ShaderPlatform)
```

<a id="sym-1529777"></a>

## FGPUScene::FGPUScene

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 542 · function

```
FGPUScene::FGPUScene(FScene & InScene)
```

AST · строки 542–601

```
543 Инициализирует — : bUpdateAllPrimitives(false) , InstancePayloadDataAllocator(CVarGPUSceneUseGrowOnlyAllocationPolicy.GetValueOnAnyThread() != 0) , LightmapDataAllocator(CVarGPUSceneUseGrowOnlyAllocationPolicy.GetValueOnAnyThread() != 0) , LightDataBuffer(InitialBufferSize, TEXT("GPUScene.LightData")) , Scene(InScene) , InstanceSceneDataAllocator(CVarGPUSceneUseGrowOnlyAllocationPolicy.GetValueOnAnyThread() != 0)
550 Ветка препроцессора — #if !UE_BUILD_SHIPPING
551   Записывает в ScreenMessageDelegate значение FRendererOnScreenNotification::Get().AddLambda([this](TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages) { if (MaxInstancesDuringPrevUpdate >= MAX_INSTANCE_ID) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("GPU-Scene Instance data overflow detected, reduce instance count to avoid rendering artifacts")))); OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("  Max allocated ID %d, max instance buffer size: %dM"), MaxInstancesDuringPrevUpdate, MAX_INSTANCE_ID >> 20))); if (!bLoggedInstanceOverflow ) { UE_LOGF(LogRenderer, Warning, "GPU-Scene Instance data overflow detected, reduce instance count to avoid rendering artifacts.\n" " Max allocated ID %d (%0.3fM), instance buffer size: %dM", MaxInstancesDuringPrevUpdate, double(MaxInstancesDuringPrevUpdate) / (1024.0 * 1024.0), MAX_INSTANCE_ID >> 20); bLoggedInstanceOverflow = true; } } else { bLoggedInstanceOverflow = false; } if (InstancePayloadDataSizeReserveUnclamped >= uint64(MaxPayloadBufferSizeInFloat4)) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("GPU-Scene Payload data overflow detected, reduce instance count and/or e.g, use of custom data to avoid rendering artifacts and potentially crashes (depending on the use of payload data)")))); OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("  Buffer size requested %dM, max instance buffer size (in float4s): %lldM"), uint32(InstancePayloadDataSizeReserveUnclamped >> 20), MaxPayloadBufferSizeInFloat4 >> 20))); if (!bLoggedPayloadBufferOverflow ) { UE_LOGF(LogRenderer, Warning, "GPU-Scene Payload data overflow detected, reduce instance count and/or e.g, use of custom data to avoid rendering artifacts and potentially crashes (depending on the use of payload data).\n" " Attempted allocation (POT) %dM, instance buffer size: %lldM", uint32(InstancePayloadDataSizeReserveUnclamped >> 20), MaxPayloadBufferSizeInFloat4 >> 20); bLoggedPayloadBufferOverflow = true; } } else { bLoggedPayloadBufferOverflow = false; } if (NumGPULights < MaxLightsDuringPrevUpdate) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("GPU-Scene Light data overflow detected, reduce light count to avoid rendering artifacts")))); OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("  Max allocated ID %d, light buffer capacity: %d"), MaxLightsDuringPrevUpdate, NumGPULights))); if (!bLoggedLightOverflow) { UE_LOGF(LogRenderer, Warning, "GPU-Scene Light data overflow detected, reduce light count to avoid rendering artifacts.\n" " Max allocated ID %d, light buffer capacity: %d", MaxLightsDuringPrevUpdate, NumGPULights); bLoggedLightOverflow = true; } } else { bLoggedLightOverflow = false; } })
```

<a id="sym-1529778"></a>

## FGPUScene::FGPUScene::__anon24b99bb30102

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 552 · function

```
FGPUScene::FGPUScene::__anon24b99bb30102(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages)
```

Лямбда AST · строки 552–599

```
551 Захват лямбды — [this]
553 Если (MaxInstancesDuringPrevUpdate >= MAX_INSTANCE_ID)
555   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("GPU-Scene Instance data overflow detected, reduce instance count to avoid rendering artifacts"))))
556   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("  Max allocated ID %d, max instance buffer size: %dM"), MaxInstancesDuringPrevUpdate, MAX_INSTANCE_ID >> 20)))
557   Если (!bLoggedInstanceOverflow )
559     Вызывает UE_LOGF(LogRenderer, Warning, "GPU-Scene Instance data overflow detected, reduce instance count to avoid rendering artifacts.\n" " Max allocated ID %d (%0.3fM), instance buffer size: %dM", MaxInstancesDuringPrevUpdate, double(MaxInstancesDuringPrevUpdate) / (1024.0 * 1024.0), MAX_INSTANCE_ID >> 20)
561     Записывает в bLoggedInstanceOverflow значение true
564 Иначе
566   Записывает в bLoggedInstanceOverflow значение false
569 Если (InstancePayloadDataSizeReserveUnclamped >= uint64(MaxPayloadBufferSizeInFloat4))
571   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("GPU-Scene Payload data overflow detected, reduce instance count and/or e.g, use of custom data to avoid rendering artifacts and potentially crashes (depending on the use of payload data)"))))
572   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("  Buffer size requested %dM, max instance buffer size (in float4s): %lldM"), uint32(InstancePayloadDataSizeReserveUnclamped >> 20), MaxPayloadBufferSizeInFloat4 >> 20)))
573   Если (!bLoggedPayloadBufferOverflow )
575     Вызывает UE_LOGF(LogRenderer, Warning, "GPU-Scene Payload data overflow detected, reduce instance count and/or e.g, use of custom data to avoid rendering artifacts and potentially crashes (depending on the use of payload data).\n" " Attempted allocation (POT) %dM, instance buffer size: %lldM", uint32(InstancePayloadDataSizeReserveUnclamped >> 20), MaxPayloadBufferSizeInFloat4 >> 20)
577     Записывает в bLoggedPayloadBufferOverflow значение true
580 Иначе
582   Записывает в bLoggedPayloadBufferOverflow значение false
584 Если (NumGPULights < MaxLightsDuringPrevUpdate)
586   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("GPU-Scene Light data overflow detected, reduce light count to avoid rendering artifacts"))))
587   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(FString::Printf(TEXT("  Max allocated ID %d, light buffer capacity: %d"), MaxLightsDuringPrevUpdate, NumGPULights)))
588   Если (!bLoggedLightOverflow)
590     Вызывает UE_LOGF(LogRenderer, Warning, "GPU-Scene Light data overflow detected, reduce light count to avoid rendering artifacts.\n" " Max allocated ID %d, light buffer capacity: %d", MaxLightsDuringPrevUpdate, NumGPULights)
592     Записывает в bLoggedLightOverflow значение true
595 Иначе
597   Записывает в bLoggedLightOverflow значение false
```

<a id="sym-1529779"></a>

## FGPUScene::~FGPUScene

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 604 · function

```
FGPUScene::~FGPUScene()
```

AST · строки 604–609

```
606 Ветка препроцессора — #if !UE_BUILD_SHIPPING
607   Вызывает FRendererOnScreenNotification::Get().Remove(ScreenMessageDelegate)
```

<a id="sym-1529780"></a>

## FGPUScene::BeginRender

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 611 · function

```
void FGPUScene::BeginRender(FRDGBuilder & GraphBuilder,FGPUSceneDynamicContext & GPUSceneDynamicContext)
```

AST · строки 611–629

```
613 Вызывает ensure(!bInBeginEndBlock)
614 Вызывает ensure(CurrentDynamicContext == nullptr)
616 Записывает в LastDeferredGPUWritePass значение EGPUSceneGPUWritePass::None
617 Записывает в CurrentDynamicContext значение &GPUSceneDynamicContext
618 Записывает в bInBeginEndBlock значение true
619 Вызывает check(!CachedRegisteredBuffers.IsValid())
620 Если (bIsEnabled)
623   Вызывает check(DynamicPrimitivesOffset == Scene.GetMaxPersistentPrimitiveIndex())
625   Записывает в DynamicPrimitivesOffset значение Scene.GetMaxPersistentPrimitiveIndex()
627   Записывает в CachedRegisteredBuffers значение RegisterBuffers(GraphBuilder)
```

<a id="sym-1529781"></a>

## FGPUScene::EndRender

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 631 · function

```
void FGPUScene::EndRender()
```

AST · строки 631–648

```
633 Вызывает ensure(bInBeginEndBlock)
634 Вызывает ensure(CurrentDynamicContext != nullptr)
637 Записывает в PrevDynamicPrimitivesMaxSize значение DynamicPrimitivesOffset
640 Записывает в PrevDynamicPrimitivePayloadMaxSize значение InstancePayloadDataAllocator.GetMaxSize()
641 Записывает в PrevDynamicPrimitiveInstanceMaxSize значение InstanceSceneDataAllocator.GetMaxSize()
644 Записывает в DynamicPrimitivesOffset значение Scene.GetMaxPersistentPrimitiveIndex()
645 Записывает в bInBeginEndBlock значение false
646 Записывает в CurrentDynamicContext значение nullptr
647 Записывает в CachedRegisteredBuffers значение {}
```

<a id="sym-1529782"></a>

## FGPUScene::UpdateGPULights

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 650 · function

```
void FGPUScene::UpdateGPULights(FRDGBuilder & GraphBuilder,const UE::Tasks::FTask & PrerequisiteTask,const FLightSceneChangeSet & LightsPostUpdateData)
```

AST · строки 650–737

```
652 Ветка препроцессора — #if !UE_BUILD_SHIPPING
653   Записывает в MaxLightsDuringPrevUpdate значение uint32(Scene.Lights.GetMaxIndex())
657 Записывает в NumGPULights значение FMath::Min(int32(MAX_LIGHT_ID), Scene.Lights.GetMaxIndex())
659 Ветка препроцессора — #if DO_CHECK
660   Вызывает LightDataArray.SetNum(NumGPULights)
663 Объявляет — auto* LightDataUploader = TAsyncByteAddressBufferScatterUploader<FLightSceneData>::Allocate(GraphBuilder, LightsPostUpdateData.SceneLightInfoUpdates.NumCommands());
665 Объявляет — const bool bAsyncSetup = CVarGPUSceneLightsAsyncSetup.GetValueOnRenderThread() != 0;
667 Записывает в LightDataSetupTask значение GraphBuilder.AddSetupTask([this, LightDataUploader, ChangeSet = LightsPostUpdateData] { SCOPED_NAMED_EVENT(UpdateGPUScene_Lights, FColor::Green); const bool bAllowStaticLighting = IsStaticLightingAllowed(); const uint32 Flags = RenderRectLightsAsSpotLights(FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform)) ? ELightShaderParameterFlags::RectAsSpotLight : 0u; ChangeSet.SceneLightInfoUpdates.ForEachCommand(ESceneUpdateCommandFilter::AddedUpdated, [&](const FUpdateLightCommand& UpdateLightCommand) { FLightSceneId Index = UpdateLightCommand.GetSceneInfo()->Id; if (!ensureMsgf(Index.GetIndex() < NumGPULights, TEXT("Index is out-of-range. Either Light Id = %d is incorrect or MAX_LIGHT_ID was exceeded."), Index.GetIndex())) { return; } const FLightSceneInfoCompact& LightInfoCompact = Scene.Lights[Index]; FLightSceneData LightData; InitLightData(LightInfoCompact, bAllowStaticLighting, Flags, LightData); LightDataUploader->Add(LightData, Index.GetIndex()); #if DO_CHECK LightDataArray[Index.GetIndex()] = LightData; #endif }); #if DO_CHECK for (int32 Index = 0; Index < NumGPULights; ++Index) { FLightSceneData LightData; FLightSceneId PersistentLightSceneId { Index }; if (Scene.Lights.IsValidIndex(PersistentLightSceneId)) { const FLightSceneInfoCompact& LightInfoCompact = Scene.Lights[PersistentLightSceneId]; InitLightData(LightInfoCompact, bAllowStaticLighting, Flags, LightData); ensureMsgf(FMemory::Memcmp(&LightData, &LightDataArray[Index], sizeof(LightData)) == 0, TEXT("Data for Id = %d in GPU Scene Lights is stale."), Index); } else { LightData.WorldPosition = FDFVector3{}; LightData.InvRadius = 0.0f; } LightDataArray[Index] = LightData; } #endif }, MakeArrayView({PrerequisiteTask, LightDataSetupTask}), // chain with previous setup task to prevent race condition accessing LightDataArray UE::Tasks::ETaskPriority::Normal, bAsyncSetup)
722 Если (!LightsPostUpdateData.SceneLightInfoUpdates.IsEmpty())
724   Если (bAsyncSetup)
726     Вызывает LightDataUploader->ResizeAndUploadToAsync(GraphBuilder, LightDataBuffer, NumGPULights)
728   Иначе
730     Вызывает LightDataUploader->ResizeAndUploadTo(GraphBuilder, LightDataBuffer, NumGPULights)
733 Иначе
735   Вызывает LightDataBuffer.ResizeBufferIfNeeded(GraphBuilder, NumGPULights)
```

<a id="sym-1529783"></a>

## FGPUScene::UpdateGPULights::__anon24b99bb30202

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 668 · function

```
FGPUScene::UpdateGPULights::__anon24b99bb30202
```

Лямбда AST · строки 668–717

```
667 Захват лямбды — [this, LightDataUploader, ChangeSet = LightsPostUpdateData]
669 Вызывает SCOPED_NAMED_EVENT(UpdateGPUScene_Lights, FColor::Green)
670 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
671 Объявляет — const uint32 Flags = RenderRectLightsAsSpotLights(FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform)) ? ELightShaderParameterFlags::RectAsSpotLight : 0u;
673 Вызывает ChangeSet.SceneLightInfoUpdates.ForEachCommand(ESceneUpdateCommandFilter::AddedUpdated, [&](const FUpdateLightCommand& UpdateLightCommand) { FLightSceneId Index = UpdateLightCommand.GetSceneInfo()->Id; if (!ensureMsgf(Index.GetIndex() < NumGPULights, TEXT("Index is out-of-range. Either Light Id = %d is incorrect or MAX_LIGHT_ID was exceeded."), Index.GetIndex())) { return; } const FLightSceneInfoCompact& LightInfoCompact = Scene.Lights[Index]; FLightSceneData LightData; InitLightData(LightInfoCompact, bAllowStaticLighting, Flags, LightData); LightDataUploader->Add(LightData, Index.GetIndex()); #if DO_CHECK LightDataArray[Index.GetIndex()] = LightData; #endif })
694 Ветка препроцессора — #if DO_CHECK
695   Цикл — for (int32 Index = 0; Index < NumGPULights; ++Index)
697     Объявляет — FLightSceneData LightData;
699     Объявляет — FLightSceneId PersistentLightSceneId { Index };
700     Если (Scene.Lights.IsValidIndex(PersistentLightSceneId))
702       Объявляет — const FLightSceneInfoCompact& LightInfoCompact = Scene.Lights[PersistentLightSceneId];
704       Вызывает InitLightData(LightInfoCompact, bAllowStaticLighting, Flags, LightData)
706       Вызывает ensureMsgf(FMemory::Memcmp(&LightData, &LightDataArray[Index], sizeof(LightData)) == 0, TEXT("Data for Id = %d in GPU Scene Lights is stale."), Index)
708     Иначе
710       Записывает в LightData.WorldPosition значение FDFVector3{}
711       Записывает в LightData.InvRadius значение 0.0f
714     Записывает в LightDataArray[Index] значение LightData
```

<a id="sym-1529784"></a>

## FGPUScene::UpdateGPULights::__anon24b99bb30202::__anon24b99bb30302

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 674 · function

```
FGPUScene::UpdateGPULights::__anon24b99bb30202::__anon24b99bb30302(const FUpdateLightCommand& UpdateLightCommand)
```

Лямбда AST · строки 674–692

```
673 Захват лямбды — [&]
675 Объявляет — FLightSceneId Index = UpdateLightCommand.GetSceneInfo()->Id;
677 Если (!ensureMsgf(Index.GetIndex() < NumGPULights, TEXT("Index is out-of-range. Either Light Id = %d is incorrect or MAX_LIGHT_ID was exceeded."), Index.GetIndex()))
679   Завершает вызов без значения
682 Объявляет — const FLightSceneInfoCompact& LightInfoCompact = Scene.Lights[Index];
684 Объявляет — FLightSceneData LightData;
685 Вызывает InitLightData(LightInfoCompact, bAllowStaticLighting, Flags, LightData)
687 Вызывает LightDataUploader->Add(LightData, Index.GetIndex())
689 Ветка препроцессора — #if DO_CHECK
690   Записывает в LightDataArray[Index.GetIndex()] значение LightData
```

<a id="sym-1529785"></a>

## FGPUScene::InitLightData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 739 · function

```
void FGPUScene::InitLightData(const FLightSceneInfoCompact & LightInfoCompact,bool bAllowStaticLighting,uint32 LightShaderParameterFlags,FLightSceneData & DataOut)
```

AST · строки 739–767

```
741 Объявляет — const FLightSceneInfo& LightInfo = *LightInfoCompact.LightSceneInfo;
742 Объявляет — const FLightSceneProxy& LightProxy = *LightInfo.Proxy;
744 Объявляет — FLightRenderParameters LightParams;
745 Вызывает LightProxy.GetLightShaderParameters(LightParams, LightShaderParameterFlags)
747 Если (LightProxy.IsInverseSquared())
749   Записывает в LightParams.FalloffExponent значение 0
753 Записывает в DataOut.WorldPosition значение FDFVector3{ LightParams.WorldPosition }
754 Записывает в DataOut.InvRadius значение LightParams.InvRadius
755 Записывает в DataOut.FalloffExponent значение LightParams.FalloffExponent
756 Записывает в DataOut.Direction значение LightParams.Direction
757 Записывает в DataOut.SpecularScale значение LightParams.SpecularScale
758 Записывает в DataOut.DiffuseScale значение LightParams.DiffuseScale
759 Записывает в DataOut.Tangent значение LightParams.Tangent
760 Записывает в DataOut.SourceRadius значение LightParams.SourceRadius
761 Записывает в DataOut.SpotAngles значение LightParams.SpotAngles
762 Записывает в DataOut.SoftSourceRadius значение LightParams.SoftSourceRadius
763 Записывает в DataOut.SourceLength значение LightParams.SourceLength
764 Записывает в DataOut.RectLightBarnCosAngle значение LightParams.RectLightBarnCosAngle
765 Записывает в DataOut.RectLightBarnLength значение LightParams.RectLightBarnLength
766 Записывает в DataOut.InverseExposureBlend значение LightParams.InverseExposureBlend
```

<a id="sym-1529786"></a>

## FGPUScene::UpdateInternal

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 769 · function

```
void FGPUScene::UpdateInternal(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,const UE::Tasks::FTask & UpdateTaskPrerequisites,const FUpdateFromComputeCommands & UpdatesFromCompute,FSceneExtensionsUpdaters & SceneExtensionsUpdaters)
```

AST с фрагментами · строки 769–934

```
771 Вызывает LLM_SCOPE_BYTAG(GPUScene)
773 Вызывает check(bIsEnabled == UseGPUScene(Scene.GetShaderPlatform()))
775 Вызывает check(DynamicPrimitivesOffset >= Scene.Primitives.Num())
777 Вызывает CSV_CUSTOM_STAT(GPUScene, InstanceAllocMaxSize, InstanceSceneDataAllocator.GetMaxSize(), ECsvCustomStatOp::Set)
778 Вызывает CSV_CUSTOM_STAT(GPUScene, InstanceAllocUsedSize, InstanceSceneDataAllocator.GetSparselyAllocatedSize(), ECsvCustomStatOp::Set)
780 Вызывает CSV_CUSTOM_STAT(GPUScene, InstancePayloadAllocMaxSize, InstancePayloadDataAllocator.GetMaxSize(), ECsvCustomStatOp::Set)
781 Вызывает CSV_CUSTOM_STAT(GPUScene, InstancePayloadAllocUsedSize, InstancePayloadDataAllocator.GetSparselyAllocatedSize(), ECsvCustomStatOp::Set)
783 Вызывает CSV_CUSTOM_STAT(GPUScene, LightmapDataAllocMaxSize, LightmapDataAllocator.GetMaxSize(), ECsvCustomStatOp::Set)
784 Вызывает CSV_CUSTOM_STAT(GPUScene, LightmapDataAllocUsedSize, LightmapDataAllocator.GetSparselyAllocatedSize(), ECsvCustomStatOp::Set)
786 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GPUScene.Update")
789 Вызывает CSV_CUSTOM_STAT_GLOBAL(GPUSceneInstanceCount, float(InstanceSceneDataAllocator.GetSparselyAllocatedSize()), ECsvCustomStatOp::Set)
791 Ветка препроцессора — #if !UE_BUILD_SHIPPING
792   Записывает в MaxInstancesDuringPrevUpdate значение uint32(InstanceSceneDataAllocator.GetMaxSize())
795 Если (CVarGPUSceneViewDistanceScaleWorkaround.GetValueOnRenderThread())
797   Если (GetCachedScalabilityCVars().ViewDistanceScale != TrackedViewDistanceScle)
799     Записывает в bUpdateAllPrimitives значение true
801   Записывает в TrackedViewDistanceScle значение GetCachedScalabilityCVars().ViewDistanceScale
803 Иначе
805   Записывает в TrackedViewDistanceScle значение -1.0f
808 Объявляет — bool bPrevUseTiledInstanceDataLayout = bUseTiledInstanceDataLayout;
809 Записывает в bUseTiledInstanceDataLayout значение CVarGPUSceneInstanceDataTileSizeLog2.GetValueOnRenderThread() >= 0 && GRHIGlobals.ReservedResources.Supported
810 Объявляет — int32 NewTileSizeLog2 = FMath::Max(0, CVarGPUSceneInstanceDataTileSizeLog2.GetValueOnRenderThread());
812 Если (bPrevUseTiledInstanceDataLayout != bUseTiledInstanceDataLayout)
816   Вызывает InstanceSceneDataBuffer.SafeRelease()
819   Записывает в bUpdateAllPrimitives значение true
823 Если (bUseTiledInstanceDataLayout && (NewTileSizeLog2 != InstanceDataTileSizeLog2))
825   Записывает в InstanceDataTileSizeLog2 значение NewTileSizeLog2
826   Записывает в bUpdateAllPrimitives значение true
830 Если (bUseTiledInstanceDataLayout && !InstanceSceneDataBuffer.IsValid())
833   Объявляет — const uint64 MaxSizeInBytes = uint64(2048) << 20;
834   Объявляет — FRDGBufferDesc InstanceDataBufferDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(FVector4f), uint32(MaxSizeInBytes / sizeof(FVector4f)));
835   Обновляет InstanceDataBufferDesc.Usage операцией |= с EBufferUsageFlags::ReservedResource
836   Записывает в InstanceSceneDataBuffer значение AllocatePooledBuffer(InstanceDataBufferDesc, TEXT("GPUScene.InstanceSceneData"))
839 Если ((CVarGPUSceneUploadEveryFrame.GetValueOnRenderThread() != 0) || bUpdateAllPrimitives)
841   Вызывает PrimitivesToUpdate.Reset()
842   Вызывает ResizeDirtyState(Scene.GetMaxPersistentPrimitiveIndex())
843   Вызывает InstanceRangesToClear.Reset(Scene.Primitives.Num())
844   Перебор — for (FPrimitiveSceneInfo *PrimitiveSceneInfo : Scene.Primitives)
846     Обновляет PrimitiveDirtyState[PrimitiveSceneInfo->GetPersistentIndex().Index] операцией |= с EPrimitiveDirtyState::ChangedAll
847     Вызывает PrimitivesToUpdate.Add(PrimitiveSceneInfo->GetPersistentIndex())
848     Вызывает InstanceRangesToClear.Add(FInstanceRange{ PrimitiveSceneInfo->GetPersistentIndex(), (uint32)PrimitiveSceneInfo->GetInstanceSceneDataOffset(), (uint32)PrimitiveSceneInfo->GetNumInstanceSceneDataEntries() })
854   Записывает в bUpdateAllPrimitives значение false
858 Записывает в SceneFrameNumber значение Scene.GetFrameNumber()
861 Цикл — for (int32 Index = 0; Index < PrimitivesToUpdate.Num();)
863   Объявляет — const FPersistentPrimitiveIndex PersistentPrimitiveIndex = PrimitivesToUpdate[Index];
864   Если (!PrimitiveDirtyState.IsValidIndex(PersistentPrimitiveIndex.Index))
866     Вызывает PrimitivesToUpdate.RemoveAtSwap(Index, EAllowShrinking::No)
868   Иначе
871     Если (EnumHasAnyFlags(PrimitiveDirtyState[PersistentPrimitiveIndex.Index], EPrimitiveDirtyState::Removed) && !EnumHasAnyFlags(PrimitiveDirtyState[PersistentPrimitiveIndex.Index], EPrimitiveDirtyState::Added))
874       Вызывает PrimitivesToUpdate.RemoveAtSwap(Index, EAllowShrinking::No)
876     Иначе
879       Вызывает check(Scene.GetPrimitiveIndex(PersistentPrimitiveIndex) != INDEX_NONE)
880       Операция — ++Index
885 Объявляет — FUploadDataSourceAdapterScenePrimitives& Adapter = *GraphBuilder.AllocObject<FUploadDataSourceAdapterScenePrimitives>(Scene, SceneFrameNumber, MoveTemp(PrimitivesToUpdate), MoveTemp(PrimitiveDirtyState));
887 Объявляет — FRegisteredBuffers BufferState = UpdateBufferAllocations(GraphBuilder);
890 Вызывает AddClearInstancesPass(GraphBuilder, Scene.InstanceCullingOcclusionQueryRenderer)
893 Вызывает PrimitivesToUpdate.Reset()
894 Вызывает PrimitiveDirtyState.Init(EPrimitiveDirtyState::None, PrimitiveDirtyState.Num())
897 Вызывает SCOPED_NAMED_EVENT(UpdateGPUScene, FColor::Green)
898 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateGPUScene)
899 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateGPUSceneTime)
901 Вызывает UploadGeneral<FUploadDataSourceAdapterScenePrimitives>(GraphBuilder, BufferState, &ExternalAccessQueue, Adapter, UpdateTaskPrerequisites)
905 Объявляет — auto SkinningUpdater = SceneExtensionsUpdaters.GetUpdaterPtr<FSkinningSceneExtension::FUpdater>();
907 Если (!UpdatesFromCompute.IsEmpty() || SkinningUpdater)
909   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "UpdateGPUScene UpdateInstancesFromCompute")
911   Объявляет — FGPUSceneWriteDelegateParams Params;
912   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Params.GPUSceneWriterUB = GetWriteParameters(GraphBuilder, &Params.GPUWriteParams);
914   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
929   Если (SkinningUpdater)
931     Вызывает SkinningUpdater->ResolveAttachments(GraphBuilder, Params)
```

<a id="sym-1529787"></a>

## FGPUScene::UpdateBufferAllocations

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 936 · function

```
FGPUScene::FRegisteredBuffers FGPUScene::UpdateBufferAllocations(FRDGBuilder & GraphBuilder)
```

AST · строки 936–1028

```
938 Вызывает LLM_SCOPE_BYTAG(GPUScene)
940 Вызывает check(bIsEnabled == UseGPUScene(Scene.GetShaderPlatform()))
942 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
944 Объявляет — FRegisteredBuffers BufferState;
946 Объявляет — bool bUseReservedResources = CVarGPUSceneUseReservedResources.GetValueOnRenderThread() && GRHIGlobals.ReservedResources.Supported;
948 Объявляет — auto AllocOrResizeBufferIfNeeded = [bUseReservedResources](FRDGBuilder& GraphBuilder, TRefCountPtr<FRDGPooledBuffer>& Buffer, uint32 NumBytes, const TCHAR* DebugName) { if (bUseReservedResources && !Buffer.IsValid()) { constexpr uint64 ReservedAllocationSize = uint64(2048) << 20; const uint32 BytesPerElement = 16; FRDGBufferDesc BufferDescReserved = FRDGBufferDesc::CreateStructuredDesc(BytesPerElement, uint32(ReservedAllocationSize / uint64(BytesPerElement))); BufferDescReserved.Usage |= EBufferUsageFlags::ReservedResource; Buffer = AllocatePooledBuffer(BufferDescReserved, DebugName); } return ResizeStructuredBufferIfNeeded(GraphBuilder, Buffer, NumBytes, DebugName); };
962 Объявляет — const uint32 SizeReserve = FMath::RoundUpToPowerOfTwo(FMath::Max(PrevDynamicPrimitivesMaxSize, FMath::Max(DynamicPrimitivesOffset, InitialBufferSize)));
963 Записывает в BufferState.PrimitiveBuffer значение AllocOrResizeBufferIfNeeded(GraphBuilder, PrimitiveBuffer, SizeReserve * sizeof(FPrimitiveSceneShaderData::Data), TEXT("GPUScene.PrimitiveData"))
966 Объявляет — const uint32 ClampedMaxInstanceId = FMath::Min(MAX_INSTANCE_ID, uint32(FMath::Max(PrevDynamicPrimitiveInstanceMaxSize, FMath::Max(InstanceSceneDataAllocator.GetMaxSize(), InitialBufferSize))));
969 Если (!bUseTiledInstanceDataLayout)
972   Объявляет — const uint32 InstanceSceneDataSizeReserve = FMath::RoundUpToPowerOfTwo(ClampedMaxInstanceId);
974   Объявляет — FResizeResourceSOAParams ResizeParams;
975   Записывает в ResizeParams.NumBytes значение InstanceSceneDataSizeReserve * FInstanceSceneShaderData::GetEffectiveNumBytes()
976   Записывает в ResizeParams.NumArrays значение FInstanceSceneShaderData::GetDataStrideInFloat4s()
978   Записывает в BufferState.InstanceSceneDataBuffer значение ResizeStructuredBufferSOAIfNeeded(GraphBuilder, InstanceSceneDataBuffer, ResizeParams, TEXT("GPUScene.InstanceSceneData"))
979   Вызывает check(FMath::IsPowerOfTwo(InstanceSceneDataSizeReserve))
980   Записывает в InstanceDataTileSizeLog2 значение FMath::FloorLog2(InstanceSceneDataSizeReserve)
982 Иначе
985   Объявляет — const uint32 TileSizeInBytes = sizeof(FVector4f) * GetInstanceDataTileStride();
986   Объявляет — const uint32 NumTiles = FMath::DivideAndRoundUp(ClampedMaxInstanceId, GetInstanceDataTileSize());
989   Объявляет — const uint32 AllocationStrideInBytes = 16u << 20;
990   Объявляет — const uint32 InstanceSceneDataSizeReserve = FMath::DivideAndRoundUp(NumTiles * TileSizeInBytes, AllocationStrideInBytes) * AllocationStrideInBytes;
991   Записывает в BufferState.InstanceSceneDataBuffer значение ResizeStructuredBufferIfNeeded(GraphBuilder, InstanceSceneDataBuffer, InstanceSceneDataSizeReserve, TEXT("GPUScene.InstanceSceneData"))
994 Объявляет — const uint32 PayloadFloat4Count = FMath::Max(PrevDynamicPrimitivePayloadMaxSize, FMath::Max(InstancePayloadDataAllocator.GetMaxSize(), InitialBufferSize));
995 Записывает в InstancePayloadDataSizeReserveUnclamped значение FMath::RoundUpToPowerOfTwo(uint64(PayloadFloat4Count))
996 Объявляет — uint32 InstancePayloadDataSizeReserve = uint32(InstancePayloadDataSizeReserveUnclamped * sizeof(FVector4f));
998 Если (InstancePayloadDataSizeReserveUnclamped > MaxPayloadBufferSizeInFloat4)
1000   Записывает в InstancePayloadDataSizeReserve значение MaxPayloadBufferSizeInFloat4 * sizeof(FVector4f)
1002 Записывает в BufferState.InstancePayloadDataBuffer значение AllocOrResizeBufferIfNeeded(GraphBuilder, InstancePayloadDataBuffer, InstancePayloadDataSizeReserve, TEXT("GPUScene.InstancePayloadData"))
1004 Объявляет — const uint32 LightMapDataBufferSize = FMath::RoundUpToPowerOfTwo(FMath::Max(LightmapDataAllocator.GetMaxSize(), InitialBufferSize));
1005 Записывает в BufferState.LightmapDataBuffer значение AllocOrResizeBufferIfNeeded(GraphBuilder, LightmapDataBuffer, LightMapDataBufferSize * sizeof(FLightmapSceneShaderData::Data), TEXT("GPUScene.LightmapData"))
1007 Записывает в BufferState.LightDataBuffer значение GraphBuilder.RegisterExternalBuffer(LightDataBuffer.GetPooledBuffer())
1010 Записывает в CommonParameters.GPUSceneInstanceDataTileSizeLog2 значение GetInstanceDataTileSizeLog2()
1011 Записывает в CommonParameters.GPUSceneInstanceDataTileSizeMask значение GetInstanceDataTileSizeMask()
1012 Записывает в CommonParameters.GPUSceneInstanceDataTileStride значение GetInstanceDataTileStride()
1013 Записывает в CommonParameters.GPUSceneFrameNumber значение GetSceneFrameNumber()
1014 Записывает в CommonParameters.GPUSceneMaxAllocatedInstanceId значение InstanceSceneDataAllocator.GetMaxSize()
1015 Записывает в CommonParameters.GPUSceneMaxPersistentPrimitiveIndex значение Scene.GetMaxPersistentPrimitiveIndex()
1016 Записывает в CommonParameters.GPUSceneNumLightmapDataItems значение GetNumLightmapDataItems()
1018 Если (bInBeginEndBlock)
1020   Записывает в CachedRegisteredBuffers значение BufferState
1022 Иначе
1024   Вызывает check(!CachedRegisteredBuffers.IsValid())
1027 Возвращает BufferState
```

<a id="sym-1529788"></a>

## FGPUScene::UpdateBufferAllocations::__anon24b99bb30402

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 949 · function

```
FGPUScene::UpdateBufferAllocations::__anon24b99bb30402(FRDGBuilder& GraphBuilder, TRefCountPtr<FRDGPooledBuffer>& Buffer, uint32 NumBytes, const TCHAR* DebugName)
```

Лямбда AST · строки 949–959

```
948 Захват лямбды — [bUseReservedResources]
950 Если (bUseReservedResources && !Buffer.IsValid())
952   Объявляет — constexpr uint64 ReservedAllocationSize = uint64(2048) << 20;
953   Объявляет — const uint32 BytesPerElement = 16;
954   Объявляет — FRDGBufferDesc BufferDescReserved = FRDGBufferDesc::CreateStructuredDesc(BytesPerElement, uint32(ReservedAllocationSize / uint64(BytesPerElement)));
955   Обновляет BufferDescReserved.Usage операцией |= с EBufferUsageFlags::ReservedResource
956   Записывает в Buffer значение AllocatePooledBuffer(BufferDescReserved, DebugName)
958 Возвращает ResizeStructuredBufferIfNeeded(GraphBuilder, Buffer, NumBytes, DebugName)
```

<a id="sym-1529789"></a>

## FGPUScene::RegisterBuffers

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1031 · function

```
FGPUScene::FRegisteredBuffers FGPUScene::RegisterBuffers(FRDGBuilder & GraphBuilder) const
```

AST · строки 1031–1042

```
1033 Объявляет — FRegisteredBuffers Result;
1035 Записывает в Result.PrimitiveBuffer значение GraphBuilder.RegisterExternalBuffer(PrimitiveBuffer)
1036 Записывает в Result.InstanceSceneDataBuffer значение GraphBuilder.RegisterExternalBuffer(InstanceSceneDataBuffer)
1037 Записывает в Result.InstancePayloadDataBuffer значение GraphBuilder.RegisterExternalBuffer(InstancePayloadDataBuffer)
1038 Записывает в Result.LightmapDataBuffer значение GraphBuilder.RegisterExternalBuffer(LightmapDataBuffer)
1039 Записывает в Result.LightDataBuffer значение GraphBuilder.RegisterExternalBuffer(LightDataBuffer.GetPooledBuffer())
1041 Возвращает Result
```

<a id="sym-1529790"></a>

## FInstanceBatcher::FInstanceBatcher

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1081 · function

```
FInstanceBatcher::FInstanceBatcher(bool bExecuteInParallel,int32 NumPrimitiveDataUploads)
```

AST · строки 1081–1096

```
1083 Если (bExecuteInParallel)
1085   Записывает в MaxItems значение 64
1086   Записывает в MaxCost значение MaxItems * 2
1088 Иначе
1091   Записывает в MaxItems значение MAX_int32
1092   Записывает в MaxCost значение MAX_int32
1093   Вызывает UpdateBatchItems.Reserve(NumPrimitiveDataUploads)
1095 Записывает в CurrentBatch значение &UpdateBatches.AddDefaulted_GetRef()
```

<a id="sym-1529791"></a>

## FInstanceBatcher::QueueInstances

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1098 · function

```
void FInstanceBatcher::QueueInstances(const FPrimitiveUploadInfoHeader & UploadInfo,int32 ItemIndex,const FPrimitiveItemInfo & PrimitiveItemInfo)
```

AST · строки 1098–1128

```
1100 Записывает в PerPrimitiveItemInfo[ItemIndex] значение PrimitiveItemInfo
1101 Объявляет — const int32 NumInstances = UploadInfo.NumInstanceUploads;
1102 Объявляет — int32 InstancesAdded = 0;
1103 Цикл с условием — while (InstancesAdded < NumInstances)
1109   Объявляет — int32 MaxInstancesThisBatch = MaxCost - CurrentBatchCost - 1;
1111   Если (MaxInstancesThisBatch > 0)
1113     Объявляет — const int NumInstancesThisItem = FMath::Min(MaxInstancesThisBatch, NumInstances - InstancesAdded);
1114     Вызывает UpdateBatchItems.Add(FInstanceUploadBatch::FItem{ ItemIndex, InstancesAdded, NumInstancesThisItem })
1115     Обновляет CurrentBatch->NumItems операцией += с 1
1116     Обновляет InstancesAdded операцией += с NumInstancesThisItem
1117     Обновляет CurrentBatchCost операцией += с NumInstancesThisItem + 1
1121   Если (MaxInstancesThisBatch <= 0 || CurrentBatchCost > MaxCost - 1 || CurrentBatch->NumItems >= MaxItems)
1123     Записывает в CurrentBatchCost значение 0
1124     Записывает в CurrentBatch значение &UpdateBatches.AddDefaulted_GetRef()
1125     Записывает в CurrentBatch->FirstItem значение UpdateBatchItems.Num()
```

<a id="sym-1529792"></a>

## __anon24b99bb30511::FGPUSceneUploadTaskContext::CalcInstanceDataIndex

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1150 · function

```
FORCEINLINE_GPUSCENE uint32 __anon24b99bb30511::FGPUSceneUploadTaskContext::CalcInstanceDataIndex(uint32 InstanceId,uint32 ArrayIndex)
```

AST · строки 1150–1155

```
1152 Объявляет — uint32 TileId = InstanceId >> InstanceDataTileSizeLog2;
1153 Объявляет — uint32 IdInTile = InstanceId & InstanceDataTileSizeMask;
1154 Возвращает InstanceDataTileStride * TileId + (ArrayIndex << InstanceDataTileSizeLog2) + IdInTile
```

<a id="sym-1529793"></a>

## FGPUScene::UploadGeneral

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1161 · function

```
void FGPUScene::UploadGeneral(FRDGBuilder & GraphBuilder,const FRegisteredBuffers & BufferState,FRDGExternalAccessQueue * ExternalAccessQueue,const FUploadDataSourceAdapter & UploadDataSourceAdapter,const UE::Tasks::FTask & PrerequisiteTask)
```

AST · строки 1161–1444

```
1163 Вызывает LLM_SCOPE_BYTAG(GPUScene)
1165 Вызывает ensure(bIsEnabled == UseGPUScene(Scene.GetShaderPlatform()))
1167 Объявляет — const int32 NumPrimitiveDataUploads = UploadDataSourceAdapter.NumPrimitivesToUpload();
1169 Если (!NumPrimitiveDataUploads)
1171   Завершает вызов без значения
1174 Объявляет — const int32 ParallelExecuteThreshold = FApp::ShouldUseThreadingForPerformance() ? CVarGPUSceneParallelUpdate.GetValueOnRenderThread() : 0;
1176 Вызывает SCOPED_NAMED_EVENT(UpdateGPUScene, FColor::Green)
1178 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
1179 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "UpdateGPUScene NumPrimitiveDataUploads %u", NumPrimitiveDataUploads)
1181 Объявляет — FGPUSceneUploadTaskContext& TaskContext = *GraphBuilder.AllocObject<FGPUSceneUploadTaskContext>();
1183 Записывает в TaskContext.NumPrimitiveDataUploads значение NumPrimitiveDataUploads
1184 Записывает в TaskContext.InstanceDataTileSizeLog2 значение GetInstanceDataTileSizeLog2()
1185 Записывает в TaskContext.InstanceDataTileSizeMask значение GetInstanceDataTileSizeMask()
1186 Записывает в TaskContext.InstanceDataTileStride значение GetInstanceDataTileStride()
1187 Вызывает TaskContext.PrimitiveUploadInfos.SetNumUninitialized(NumPrimitiveDataUploads)
1190 Объявляет — const uint32 MaxInstancePayloadOffset = InstancePayloadDataBuffer->Desc.NumElements;
1192 Цикл — for (int32 ItemIndex = 0; ItemIndex < NumPrimitiveDataUploads; ++ItemIndex)
1194   Объявляет — FPrimitiveUploadInfoHeader UploadInfo;
1195   Вызывает UploadDataSourceAdapter.GetPrimitiveInfoHeader(ItemIndex, UploadInfo)
1197   Если (UploadInfo.InstanceSceneDataOffset + UploadInfo.NumInstanceUploads >= int32(MAX_INSTANCE_ID))
1200     Записывает в UploadInfo.NumInstanceUploads значение FMath::Max(0, int32(MAX_INSTANCE_ID) - UploadInfo.InstanceSceneDataOffset)
1203   Записывает в UploadInfo.NumPayloadUploadInstances значение UploadInfo.InstancePayloadDataStride ? UploadInfo.NumInstanceUploads : 0
1205   Объявляет — int32 PayloadSpaceLeft = FMath::Max(int32(0), int32(MaxInstancePayloadOffset) - int32(UploadInfo.InstancePayloadDataOffset));
1207   Если (UploadInfo.NumPayloadUploadInstances * UploadInfo.InstancePayloadDataStride > PayloadSpaceLeft)
1209     Записывает в UploadInfo.NumPayloadUploadInstances значение PayloadSpaceLeft / UploadInfo.InstancePayloadDataStride
1211   Обновляет TaskContext.NumLightmapDataUploads операцией += с UploadInfo.LightmapUploadCount
1212   Обновляет TaskContext.NumInstanceSceneDataUploads операцией += с UploadInfo.NumInstanceUploads
1213   Обновляет TaskContext.NumInstancePayloadDataUploads операцией += с UploadInfo.NumPayloadUploadInstances * UploadInfo.InstancePayloadDataStride
1215   Записывает в TaskContext.PrimitiveUploadInfos[ItemIndex] значение UploadInfo
1218 Записывает в TaskContext.PrimitiveUploader значение PrimitiveUploadBuffer.Begin(GraphBuilder, BufferState.PrimitiveBuffer, UploadDataSourceAdapter.GetItemPrimitiveIds().Num(), sizeof(FPrimitiveSceneShaderData::Data), TEXT("PrimitiveUploadBuffer"))
1220 Если (TaskContext.NumInstancePayloadDataUploads > 0)
1222   Записывает в TaskContext.InstancePayloadUploader значение InstancePayloadUploadBuffer.BeginPreSized(GraphBuilder, BufferState.InstancePayloadDataBuffer, TaskContext.NumInstancePayloadDataUploads, sizeof(FVector4f), TEXT("InstancePayloadUploadBuffer"))
1225 Если (TaskContext.NumInstanceSceneDataUploads > 0)
1227   Записывает в TaskContext.InstanceSceneUploader значение InstanceSceneUploadBuffer.BeginPreSized(GraphBuilder, BufferState.InstanceSceneDataBuffer, TaskContext.NumInstanceSceneDataUploads * FInstanceSceneShaderData::GetDataStrideInFloat4s(), sizeof(FVector4f), TEXT("InstanceSceneUploadBuffer"))
1230 Если (TaskContext.NumLightmapDataUploads > 0)
1232   Записывает в TaskContext.LightmapUploader значение LightmapUploadBuffer.Begin(GraphBuilder, BufferState.LightmapDataBuffer, TaskContext.NumLightmapDataUploads, sizeof(FLightmapSceneShaderData::Data), TEXT("LightmapUploadBuffer"))
1235 Объявляет — const bool bExecuteInParallel = ParallelExecuteThreshold > 0 && (TaskContext.NumInstancePayloadDataUploads > ParallelExecuteThreshold || TaskContext.NumPrimitiveDataUploads > ParallelExecuteThreshold);
1237 Вызывает GraphBuilder.AddCommandListSetupTask([&TaskContext, &UploadDataSourceAdapter, bExecuteInParallel, FeatureLevel = FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform)](FRHICommandListBase& RHICmdList) { SCOPED_NAMED_EVENT(UpdateGPUScene_Primitives, FColor::Green); LockIfValid(RHICmdList, TaskContext.PrimitiveUploader); LockIfValid(RHICmdList, TaskContext.InstancePayloadUploader); LockIfValid(RHICmdList, TaskContext.InstanceSceneUploader); LockIfValid(RHICmdList, TaskContext.LightmapUploader); FInstanceBatcher InstanceUpdates(bExecuteInParallel, TaskContext.NumPrimitiveDataUploads); { SCOPED_NAMED_EVENT(Primitives, FColor::Green); InstanceUpdates.PerPrimitiveItemInfo.SetNumUninitialized(TaskContext.NumPrimitiveDataUploads); // Recalculated to determine offsets. int32 NumInstanceSceneDataUploads = 0; int32 NumInstancePayloadDataUploads = 0; for (int32 ItemIndex = 0; ItemIndex < TaskContext.NumPrimitiveDataUploads; ++ItemIndex) { const FPrimitiveUploadInfoHeader& UploadInfo = TaskContext.PrimitiveUploadInfos[ItemIndex]; FInstanceBatcher::FPrimitiveItemInfo PrimitiveItemInfo; PrimitiveItemInfo.InstanceSceneDataUploadOffset = NumInstanceSceneDataUploads; PrimitiveItemInfo.InstancePayloadDataUploadOffset = NumInstancePayloadDataUploads; InstanceUpdates.QueueInstances(UploadInfo, ItemIndex, PrimitiveItemInfo); NumInstanceSceneDataUploads += UploadInfo.NumInstanceUploads; NumInstancePayloadDataUploads += UploadInfo.NumPayloadUploadInstances * UploadInfo.InstancePayloadDataStride; } TaskContext.PrimitiveUploader->Add(UploadDataSourceAdapter.GetItemPrimitiveIds()); ParallelForTemplate(TEXT("GPUScene Upload Primitives Task"), TaskContext.NumPrimitiveDataUploads, 1, [&TaskContext, &UploadDataSourceAdapter](int32 ItemIndex) { FTaskTagScope TaskTagScope(ETaskTag::EParallelRenderingThread); FVector4f* DstData = static_cast<FVector4f*>(TaskContext.PrimitiveUploader->GetRef(ItemIndex)); UploadDataSourceAdapter.GetPrimitiveShaderData(ItemIndex, DstData); }, bExecuteInParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread); } if (TaskContext.NumInstanceSceneDataUploads > 0 && !InstanceUpdates.UpdateBatches.IsEmpty()) { SCOPED_NAMED_EVENT(Instances, FColor::Green); ParallelForTemplate(TEXT("GPUScene Upload Instances Task"), InstanceUpdates.UpdateBatches.Num(), 1, [&TaskContext, &InstanceUpdates, &UploadDataSourceAdapter](int32 BatchIndex) { const FInstanceUploadBatch Batch = InstanceUpdates.UpdateBatches[BatchIndex]; const uint32 InstanceDataStrideInFloat4s = FInstanceSceneShaderData::GetDataStrideInFloat4s(); const bool bSupportsCompressedTransforms = FInstanceSceneShaderData::SupportsCompressedTransforms(); for (int32 BatchItemIndex = 0; BatchItemIndex < Batch.NumItems; ++BatchItemIndex) { const FInstanceUploadBatch::FItem Item = InstanceUpdates.UpdateBatchItems[Batch.FirstItem + BatchItemIndex]; const int32 ItemIndex = Item.ItemIndex; FInstanceUploadInfo UploadInfo; UploadDataSourceAdapter.GetInstanceInfo(ItemIndex, UploadInfo); ValidateInstanceUploadInfo(UploadInfo, TaskContext.InstancePayloadUploader ? GetAsBuffer(TaskContext.InstancePayloadUploader->GetDstResource()) : nullptr); FInstanceBatcher::FPrimitiveItemInfo PrimitiveItemInfo = InstanceUpdates.PerPrimitiveItemInfo[ItemIndex]; FPrimitiveUploadInfoHeader PrimitiveHeader = TaskContext.PrimitiveUploadInfos[ItemIndex]; check(TaskContext.NumInstancePayloadDataUploads > 0 || UploadInfo.InstancePayloadDataStride == 0); // Sanity check for (int32 BatchInstanceIndex = 0; BatchInstanceIndex < Item.NumInstances; ++BatchInstanceIndex) { int32 InstanceIndex = Item.FirstInstance + BatchInstanceIndex; // Directly embedded in instance scene data const float RandomID = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_RANDOM) ? UploadInfo.InstanceRandomID[InstanceIndex] : 0.0f; FInstanceSceneShaderData InstanceSceneData; if (UploadInfo.InstanceSceneDataBuffers != nullptr) { InstanceSceneData.BuildInternal( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, UploadInfo.InstanceSceneDataBuffers->GetInstanceToPrimitiveRelative(InstanceIndex), !UploadInfo.bIsPrimitiveForceHidden && UploadInfo.InstanceSceneDataBuffers->GetInstanceVisible(InstanceIndex), bSupportsCompressedTransforms ); } else if (UploadInfo.PrimitiveInstances.IsEmpty()) { // This path should only be taken for uninstanced primitives check(UploadInfo.NumInstances == 1 && InstanceIndex == 0); InstanceSceneData.BuildInternal( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, UploadInfo.PrimitiveToWorld, !UploadInfo.bIsPrimitiveForceHidden, bSupportsCompressedTransforms ); } else { const FInstanceSceneData& SceneData = UploadInfo.PrimitiveInstances[InstanceIndex]; InstanceSceneData.Build( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, SceneData.LocalToPrimitive, UploadInfo.PrimitiveToWorld, !UploadInfo.bIsPrimitiveForceHidden ); } const uint32 UploadInstanceItemOffset = (PrimitiveItemInfo.InstanceSceneDataUploadOffset + InstanceIndex) * InstanceDataStrideInFloat4s; for (uint32 RefIndex = 0; RefIndex < InstanceDataStrideInFloat4s; ++RefIndex) { uint32 ScatterOffset = TaskContext.CalcInstanceDataIndex(PrimitiveHeader.InstanceSceneDataOffset + InstanceIndex, RefIndex); FVector4f* DstVector = static_cast<FVector4f*>(TaskContext.InstanceSceneUploader->Set_GetRef(UploadInstanceItemOffset + RefIndex, ScatterOffset)); *DstVector = InstanceSceneData.Data[RefIndex]; } // Skip uploading if overflowing the buffer if (InstanceIndex < PrimitiveHeader.NumPayloadUploadInstances) { const uint32 UploadPayloadItemOffset = PrimitiveItemInfo.InstancePayloadDataUploadOffset + InstanceIndex * UploadInfo.InstancePayloadDataStride; int32 PayloadDataStart = UploadInfo.InstancePayloadDataOffset + (InstanceIndex * UploadInfo.InstancePayloadDataStride); FVector4f* DstPayloadData = static_cast<FVector4f*>(TaskContext.InstancePayloadUploader->Set_GetRef(UploadPayloadItemOffset, PayloadDataStart, UploadInfo.InstancePayloadDataStride)); TArrayView<FVector4f> InstancePayloadData = TArrayView<FVector4f>(DstPayloadData, UploadInfo.InstancePayloadDataStride); UploadInfo.WritePayloadData(InstancePayloadData, InstanceIndex); } } } }, bExecuteInParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread); } if (TaskContext.LightmapUploader) { for (int32 ItemIndex = 0; ItemIndex < TaskContext.NumPrimitiveDataUploads; ++ItemIndex) { FLightMapUploadInfo UploadInfo; if (UploadDataSourceAdapter.GetLightMapInfo(ItemIndex, UploadInfo)) { for (int32 LCIIndex = 0; LCIIndex < UploadInfo.LCIs.Num(); LCIIndex++) { FLightmapSceneShaderData LightmapSceneData(UploadInfo.LCIs[LCIIndex], FeatureLevel); TaskContext.LightmapUploader->Add(UploadInfo.LightmapDataOffset + LCIIndex, &LightmapSceneData.Data[0]); } } } } UnlockIfValid(RHICmdList, TaskContext.PrimitiveUploader); UnlockIfValid(RHICmdList, TaskContext.InstancePayloadUploader); UnlockIfValid(RHICmdList, TaskContext.InstanceSceneUploader); UnlockIfValid(RHICmdList, TaskContext.LightmapUploader); }, PrerequisiteTask)
1407 Вызывает PrimitiveUploadBuffer.End(GraphBuilder, TaskContext.PrimitiveUploader)
1409 Если (TaskContext.InstancePayloadUploader)
1411   Вызывает InstancePayloadUploadBuffer.End(GraphBuilder, TaskContext.InstancePayloadUploader)
1414 Если (TaskContext.InstanceSceneUploader)
1416   Вызывает InstanceSceneUploadBuffer.End(GraphBuilder, TaskContext.InstanceSceneUploader)
1419 Если (TaskContext.LightmapUploader)
1421   Вызывает LightmapUploadBuffer.End(GraphBuilder, TaskContext.LightmapUploader)
1424 Объявляет — const uint32 MaxPooledSize = uint32(CVarGPUSceneMaxPooledUploadBufferSize.GetValueOnRenderThread());
1425 Если (PrimitiveUploadBuffer.GetNumBytes() > MaxPooledSize)
1427   Вызывает PrimitiveUploadBuffer.Release()
1430 Если (InstanceSceneUploadBuffer.GetNumBytes() > MaxPooledSize)
1432   Вызывает InstanceSceneUploadBuffer.Release()
1435 Если (InstancePayloadUploadBuffer.GetNumBytes() > MaxPooledSize)
1437   Вызывает InstancePayloadUploadBuffer.Release()
1440 Если (LightmapUploadBuffer.GetNumBytes() > MaxPooledSize)
1442   Вызывает LightmapUploadBuffer.Release()
```

<a id="sym-1529794"></a>

## FGPUScene::UploadGeneral::__anon24b99bb30602

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1238 · function

```
FGPUScene::UploadGeneral::__anon24b99bb30602(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1238–1405

```
1237 Захват лямбды — [&TaskContext, &UploadDataSourceAdapter, bExecuteInParallel, FeatureLevel = FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform)]
1239 Вызывает SCOPED_NAMED_EVENT(UpdateGPUScene_Primitives, FColor::Green)
1241 Вызывает LockIfValid(RHICmdList, TaskContext.PrimitiveUploader)
1242 Вызывает LockIfValid(RHICmdList, TaskContext.InstancePayloadUploader)
1243 Вызывает LockIfValid(RHICmdList, TaskContext.InstanceSceneUploader)
1244 Вызывает LockIfValid(RHICmdList, TaskContext.LightmapUploader)
1246 Объявляет — FInstanceBatcher InstanceUpdates(bExecuteInParallel, TaskContext.NumPrimitiveDataUploads);
1249 Вызывает SCOPED_NAMED_EVENT(Primitives, FColor::Green)
1251 Вызывает InstanceUpdates.PerPrimitiveItemInfo.SetNumUninitialized(TaskContext.NumPrimitiveDataUploads)
1254 Объявляет — int32 NumInstanceSceneDataUploads = 0;
1255 Объявляет — int32 NumInstancePayloadDataUploads = 0;
1257 Цикл — for (int32 ItemIndex = 0; ItemIndex < TaskContext.NumPrimitiveDataUploads; ++ItemIndex)
1259   Объявляет — const FPrimitiveUploadInfoHeader& UploadInfo = TaskContext.PrimitiveUploadInfos[ItemIndex];
1261   Объявляет — FInstanceBatcher::FPrimitiveItemInfo PrimitiveItemInfo;
1262   Записывает в PrimitiveItemInfo.InstanceSceneDataUploadOffset значение NumInstanceSceneDataUploads
1263   Записывает в PrimitiveItemInfo.InstancePayloadDataUploadOffset значение NumInstancePayloadDataUploads
1264   Вызывает InstanceUpdates.QueueInstances(UploadInfo, ItemIndex, PrimitiveItemInfo)
1266   Обновляет NumInstanceSceneDataUploads операцией += с UploadInfo.NumInstanceUploads
1267   Обновляет NumInstancePayloadDataUploads операцией += с UploadInfo.NumPayloadUploadInstances * UploadInfo.InstancePayloadDataStride
1270 Вызывает TaskContext.PrimitiveUploader->Add(UploadDataSourceAdapter.GetItemPrimitiveIds())
1272 Вызывает ParallelForTemplate(TEXT("GPUScene Upload Primitives Task"), TaskContext.NumPrimitiveDataUploads, 1, [&TaskContext, &UploadDataSourceAdapter](int32 ItemIndex) { FTaskTagScope TaskTagScope(ETaskTag::EParallelRenderingThread); FVector4f* DstData = static_cast<FVector4f*>(TaskContext.PrimitiveUploader->GetRef(ItemIndex)); UploadDataSourceAdapter.GetPrimitiveShaderData(ItemIndex, DstData); }, bExecuteInParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
1282 Если (TaskContext.NumInstanceSceneDataUploads > 0 && !InstanceUpdates.UpdateBatches.IsEmpty())
1284   Вызывает SCOPED_NAMED_EVENT(Instances, FColor::Green)
1286   Вызывает ParallelForTemplate(TEXT("GPUScene Upload Instances Task"), InstanceUpdates.UpdateBatches.Num(), 1, [&TaskContext, &InstanceUpdates, &UploadDataSourceAdapter](int32 BatchIndex) { const FInstanceUploadBatch Batch = InstanceUpdates.UpdateBatches[BatchIndex]; const uint32 InstanceDataStrideInFloat4s = FInstanceSceneShaderData::GetDataStrideInFloat4s(); const bool bSupportsCompressedTransforms = FInstanceSceneShaderData::SupportsCompressedTransforms(); for (int32 BatchItemIndex = 0; BatchItemIndex < Batch.NumItems; ++BatchItemIndex) { const FInstanceUploadBatch::FItem Item = InstanceUpdates.UpdateBatchItems[Batch.FirstItem + BatchItemIndex]; const int32 ItemIndex = Item.ItemIndex; FInstanceUploadInfo UploadInfo; UploadDataSourceAdapter.GetInstanceInfo(ItemIndex, UploadInfo); ValidateInstanceUploadInfo(UploadInfo, TaskContext.InstancePayloadUploader ? GetAsBuffer(TaskContext.InstancePayloadUploader->GetDstResource()) : nullptr); FInstanceBatcher::FPrimitiveItemInfo PrimitiveItemInfo = InstanceUpdates.PerPrimitiveItemInfo[ItemIndex]; FPrimitiveUploadInfoHeader PrimitiveHeader = TaskContext.PrimitiveUploadInfos[ItemIndex]; check(TaskContext.NumInstancePayloadDataUploads > 0 || UploadInfo.InstancePayloadDataStride == 0); // Sanity check for (int32 BatchInstanceIndex = 0; BatchInstanceIndex < Item.NumInstances; ++BatchInstanceIndex) { int32 InstanceIndex = Item.FirstInstance + BatchInstanceIndex; // Directly embedded in instance scene data const float RandomID = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_RANDOM) ? UploadInfo.InstanceRandomID[InstanceIndex] : 0.0f; FInstanceSceneShaderData InstanceSceneData; if (UploadInfo.InstanceSceneDataBuffers != nullptr) { InstanceSceneData.BuildInternal( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, UploadInfo.InstanceSceneDataBuffers->GetInstanceToPrimitiveRelative(InstanceIndex), !UploadInfo.bIsPrimitiveForceHidden && UploadInfo.InstanceSceneDataBuffers->GetInstanceVisible(InstanceIndex), bSupportsCompressedTransforms ); } else if (UploadInfo.PrimitiveInstances.IsEmpty()) { // This path should only be taken for uninstanced primitives check(UploadInfo.NumInstances == 1 && InstanceIndex == 0); InstanceSceneData.BuildInternal( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, UploadInfo.PrimitiveToWorld, !UploadInfo.bIsPrimitiveForceHidden, bSupportsCompressedTransforms ); } else { const FInstanceSceneData& SceneData = UploadInfo.PrimitiveInstances[InstanceIndex]; InstanceSceneData.Build( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, SceneData.LocalToPrimitive, UploadInfo.PrimitiveToWorld, !UploadInfo.bIsPrimitiveForceHidden ); } const uint32 UploadInstanceItemOffset = (PrimitiveItemInfo.InstanceSceneDataUploadOffset + InstanceIndex) * InstanceDataStrideInFloat4s; for (uint32 RefIndex = 0; RefIndex < InstanceDataStrideInFloat4s; ++RefIndex) { uint32 ScatterOffset = TaskContext.CalcInstanceDataIndex(PrimitiveHeader.InstanceSceneDataOffset + InstanceIndex, RefIndex); FVector4f* DstVector = static_cast<FVector4f*>(TaskContext.InstanceSceneUploader->Set_GetRef(UploadInstanceItemOffset + RefIndex, ScatterOffset)); *DstVector = InstanceSceneData.Data[RefIndex]; } // Skip uploading if overflowing the buffer if (InstanceIndex < PrimitiveHeader.NumPayloadUploadInstances) { const uint32 UploadPayloadItemOffset = PrimitiveItemInfo.InstancePayloadDataUploadOffset + InstanceIndex * UploadInfo.InstancePayloadDataStride; int32 PayloadDataStart = UploadInfo.InstancePayloadDataOffset + (InstanceIndex * UploadInfo.InstancePayloadDataStride); FVector4f* DstPayloadData = static_cast<FVector4f*>(TaskContext.InstancePayloadUploader->Set_GetRef(UploadPayloadItemOffset, PayloadDataStart, UploadInfo.InstancePayloadDataStride)); TArrayView<FVector4f> InstancePayloadData = TArrayView<FVector4f>(DstPayloadData, UploadInfo.InstancePayloadDataStride); UploadInfo.WritePayloadData(InstancePayloadData, InstanceIndex); } } } }, bExecuteInParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
1384 Если (TaskContext.LightmapUploader)
1386   Цикл — for (int32 ItemIndex = 0; ItemIndex < TaskContext.NumPrimitiveDataUploads; ++ItemIndex)
1388     Объявляет — FLightMapUploadInfo UploadInfo;
1389     Если (UploadDataSourceAdapter.GetLightMapInfo(ItemIndex, UploadInfo))
1391       Цикл — for (int32 LCIIndex = 0; LCIIndex < UploadInfo.LCIs.Num(); LCIIndex++)
1393         Объявляет — FLightmapSceneShaderData LightmapSceneData(UploadInfo.LCIs[LCIIndex], FeatureLevel);
1394         Вызывает TaskContext.LightmapUploader->Add(UploadInfo.LightmapDataOffset + LCIIndex, &LightmapSceneData.Data[0])
1400 Вызывает UnlockIfValid(RHICmdList, TaskContext.PrimitiveUploader)
1401 Вызывает UnlockIfValid(RHICmdList, TaskContext.InstancePayloadUploader)
1402 Вызывает UnlockIfValid(RHICmdList, TaskContext.InstanceSceneUploader)
1403 Вызывает UnlockIfValid(RHICmdList, TaskContext.LightmapUploader)
```

<a id="sym-1529795"></a>

## FGPUScene::UploadGeneral::__anon24b99bb30602::__anon24b99bb30702

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1273 · function

```
FGPUScene::UploadGeneral::__anon24b99bb30602::__anon24b99bb30702(int32 ItemIndex)
```

Лямбда AST · строки 1273–1279

```
1272 Захват лямбды — [&TaskContext, &UploadDataSourceAdapter]
1274 Объявляет — FTaskTagScope TaskTagScope(ETaskTag::EParallelRenderingThread);
1276 Объявляет — FVector4f* DstData = static_cast<FVector4f*>(TaskContext.PrimitiveUploader->GetRef(ItemIndex));
1277 Вызывает UploadDataSourceAdapter.GetPrimitiveShaderData(ItemIndex, DstData)
```

<a id="sym-1529796"></a>

## FGPUScene::UploadGeneral::__anon24b99bb30602::__anon24b99bb30802

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1287 · function

```
FGPUScene::UploadGeneral::__anon24b99bb30602::__anon24b99bb30802(int32 BatchIndex)
```

Лямбда AST · строки 1287–1381

```
1286 Захват лямбды — [&TaskContext, &InstanceUpdates, &UploadDataSourceAdapter]
1288 Объявляет — const FInstanceUploadBatch Batch = InstanceUpdates.UpdateBatches[BatchIndex];
1289 Объявляет — const uint32 InstanceDataStrideInFloat4s = FInstanceSceneShaderData::GetDataStrideInFloat4s();
1290 Объявляет — const bool bSupportsCompressedTransforms = FInstanceSceneShaderData::SupportsCompressedTransforms();
1292 Цикл — for (int32 BatchItemIndex = 0; BatchItemIndex < Batch.NumItems; ++BatchItemIndex)
1294   Объявляет — const FInstanceUploadBatch::FItem Item = InstanceUpdates.UpdateBatchItems[Batch.FirstItem + BatchItemIndex];
1296   Объявляет — const int32 ItemIndex = Item.ItemIndex;
1297   Объявляет — FInstanceUploadInfo UploadInfo;
1298   Вызывает UploadDataSourceAdapter.GetInstanceInfo(ItemIndex, UploadInfo)
1299   Вызывает ValidateInstanceUploadInfo(UploadInfo, TaskContext.InstancePayloadUploader ? GetAsBuffer(TaskContext.InstancePayloadUploader->GetDstResource()) : nullptr)
1300   Объявляет — FInstanceBatcher::FPrimitiveItemInfo PrimitiveItemInfo = InstanceUpdates.PerPrimitiveItemInfo[ItemIndex];
1301   Объявляет — FPrimitiveUploadInfoHeader PrimitiveHeader = TaskContext.PrimitiveUploadInfos[ItemIndex];
1303   Вызывает check(TaskContext.NumInstancePayloadDataUploads > 0 || UploadInfo.InstancePayloadDataStride == 0)
1305   Цикл — for (int32 BatchInstanceIndex = 0; BatchInstanceIndex < Item.NumInstances; ++BatchInstanceIndex)
1307     Объявляет — int32 InstanceIndex = Item.FirstInstance + BatchInstanceIndex;
1310     Объявляет — const float RandomID = (UploadInfo.InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_RANDOM) ? UploadInfo.InstanceRandomID[InstanceIndex] : 0.0f;
1312     Объявляет — FInstanceSceneShaderData InstanceSceneData;
1313     Если (UploadInfo.InstanceSceneDataBuffers != nullptr)
1315       Вызывает InstanceSceneData.BuildInternal( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, UploadInfo.InstanceSceneDataBuffers->GetInstanceToPrimitiveRelative(InstanceIndex), !UploadInfo.bIsPrimitiveForceHidden && UploadInfo.InstanceSceneDataBuffers->GetInstanceVisible(InstanceIndex), bSupportsCompressedTransforms )
1327     Иначе
1327       Если (UploadInfo.PrimitiveInstances.IsEmpty())
1330         Вызывает check(UploadInfo.NumInstances == 1 && InstanceIndex == 0)
1331         Вызывает InstanceSceneData.BuildInternal( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, UploadInfo.PrimitiveToWorld, !UploadInfo.bIsPrimitiveForceHidden, bSupportsCompressedTransforms )
1343       Иначе
1345         Объявляет — const FInstanceSceneData& SceneData = UploadInfo.PrimitiveInstances[InstanceIndex];
1346         Вызывает InstanceSceneData.Build( UploadInfo.PrimitiveID, InstanceIndex, UploadInfo.InstanceFlags, UploadInfo.LastUpdateSceneFrameNumber, UploadInfo.InstanceCustomDataCount, RandomID, SceneData.LocalToPrimitive, UploadInfo.PrimitiveToWorld, !UploadInfo.bIsPrimitiveForceHidden )
1358     Объявляет — const uint32 UploadInstanceItemOffset = (PrimitiveItemInfo.InstanceSceneDataUploadOffset + InstanceIndex) * InstanceDataStrideInFloat4s;
1360     Цикл — for (uint32 RefIndex = 0; RefIndex < InstanceDataStrideInFloat4s; ++RefIndex)
1362       Объявляет — uint32 ScatterOffset = TaskContext.CalcInstanceDataIndex(PrimitiveHeader.InstanceSceneDataOffset + InstanceIndex, RefIndex);
1363       Объявляет — FVector4f* DstVector = static_cast<FVector4f*>(TaskContext.InstanceSceneUploader->Set_GetRef(UploadInstanceItemOffset + RefIndex, ScatterOffset));
1364       Записывает в *DstVector значение InstanceSceneData.Data[RefIndex]
1368     Если (InstanceIndex < PrimitiveHeader.NumPayloadUploadInstances)
1370       Объявляет — const uint32 UploadPayloadItemOffset = PrimitiveItemInfo.InstancePayloadDataUploadOffset + InstanceIndex * UploadInfo.InstancePayloadDataStride;
1372       Объявляет — int32 PayloadDataStart = UploadInfo.InstancePayloadDataOffset + (InstanceIndex * UploadInfo.InstancePayloadDataStride);
1373       Объявляет — FVector4f* DstPayloadData = static_cast<FVector4f*>(TaskContext.InstancePayloadUploader->Set_GetRef(UploadPayloadItemOffset, PayloadDataStart, UploadInfo.InstancePayloadDataStride));
1374       Объявляет — TArrayView<FVector4f> InstancePayloadData = TArrayView<FVector4f>(DstPayloadData, UploadInfo.InstancePayloadDataStride);
1376       Вызывает UploadInfo.WritePayloadData(InstancePayloadData, InstanceIndex)
```

<a id="sym-1529797"></a>

## FUploadDataSourceAdapterDynamicPrimitives::FUploadDataSourceAdapterDynamicPrimitives

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1448 · function

```
FUploadDataSourceAdapterDynamicPrimitives::FUploadDataSourceAdapterDynamicPrimitives(const TArray<FGPUScenePrimitiveCollector::FPrimitiveData,TInlineAllocator<8>> & InPrimitiveData,int32 InPrimitiveIDStartOffset,int32 InInstanceIDStartOffset,int32 InPayloadStartOffset,uint32 InSceneFrameNumber)
```

AST · строки 1448–1466

```
1454 Инициализирует — : PrimitiveData(InPrimitiveData) , PrimitiveIDStartOffset(InPrimitiveIDStartOffset) , InstanceIDStartOffset(InInstanceIDStartOffset) , PayloadStartOffset(InPayloadStartOffset) , SceneFrameNumber(InSceneFrameNumber)
1461 Вызывает PrimitivesIds.SetNumUninitialized(PrimitiveData.Num())
1462 Цикл — for (int32 Index = 0; Index < PrimitivesIds.Num(); ++Index)
1464   Записывает в PrimitivesIds[Index] значение uint32(PrimitiveIDStartOffset + Index)
```

<a id="sym-1529798"></a>

## FUploadDataSourceAdapterDynamicPrimitives::NumPrimitivesToUpload

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1468 · function

```
int32 FUploadDataSourceAdapterDynamicPrimitives::NumPrimitivesToUpload() const
```

Возвращает результат PrimitiveData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1468–1471

```
1470 Возвращает PrimitiveData.Num()
```

<a id="sym-1529799"></a>

## FUploadDataSourceAdapterDynamicPrimitives::GetItemPrimitiveIds

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1474 · function

```
FORCEINLINE_GPUSCENE TArrayView<const uint32> FUploadDataSourceAdapterDynamicPrimitives::GetItemPrimitiveIds() const
```

AST · строки 1474–1477

```
1476 Возвращает TArrayView<const uint32>(PrimitivesIds.GetData(), PrimitivesIds.Num())
```

<a id="sym-1529800"></a>

## FUploadDataSourceAdapterDynamicPrimitives::GetPrimitiveInfoHeader

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1480 · function

```
FORCEINLINE_GPUSCENE void FUploadDataSourceAdapterDynamicPrimitives::GetPrimitiveInfoHeader(int32 ItemIndex,FPrimitiveUploadInfoHeader & PrimitiveUploadInfo) const
```

AST · строки 1480–1512

```
1482 Записывает в PrimitiveUploadInfo.LightmapUploadCount значение 0
1483 Записывает в PrimitiveUploadInfo.NaniteSceneProxy значение nullptr
1484 Записывает в PrimitiveUploadInfo.PrimitiveSceneInfo значение nullptr
1486 Вызывает check(ItemIndex < PrimitiveData.Num())
1488 Записывает в PrimitiveUploadInfo.PrimitiveID значение PrimitiveIDStartOffset + ItemIndex
1490 Объявляет — const FGPUScenePrimitiveCollector::FPrimitiveData& PrimData = PrimitiveData[ItemIndex];
1491 Записывает в PrimitiveUploadInfo.NumInstanceUploads значение PrimData.NumInstances
1492 Если (PrimData.LocalPayloadDataOffset != INDEX_NONE)
1494   Записывает в PrimitiveUploadInfo.InstancePayloadDataOffset значение PayloadStartOffset + PrimData.LocalPayloadDataOffset
1495   Записывает в PrimitiveUploadInfo.InstancePayloadDataStride значение PrimData.SourceData.GetPayloadFloat4Stride()
1497 Иначе
1499   Записывает в PrimitiveUploadInfo.InstancePayloadDataOffset значение INDEX_NONE
1500   Записывает в PrimitiveUploadInfo.InstancePayloadDataStride значение 0
1502 Записывает в PrimitiveUploadInfo.InstanceSceneDataOffset значение InstanceIDStartOffset + PrimData.LocalInstanceSceneDataOffset
1503 Если (PrimData.SourceData.DataWriterGPU.IsBound())
1506   Записывает в PrimitiveUploadInfo.NumInstanceUploads значение PrimData.SourceData.InstanceSceneData.Num()
1507   Если (PrimData.SourceData.InstanceCustomData.Num() == 0)
1509     Записывает в PrimitiveUploadInfo.InstancePayloadDataStride значение 0
```

<a id="sym-1529801"></a>

## FUploadDataSourceAdapterDynamicPrimitives::GetPrimitiveShaderData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1514 · function

```
FORCEINLINE_GPUSCENE void FUploadDataSourceAdapterDynamicPrimitives::GetPrimitiveShaderData(int32 ItemIndex,FVector4f * RESTRICT OutData) const
```

AST · строки 1514–1533

```
1517 Объявляет — const FGPUScenePrimitiveCollector::FPrimitiveData& PrimData = PrimitiveData[ItemIndex];
1518 Объявляет — FPrimitiveUniformShaderParameters Tmp = *PrimData.ShaderParams;
1519 Записывает в Tmp.InstanceSceneDataOffset значение InstanceIDStartOffset + PrimData.LocalInstanceSceneDataOffset
1520 Записывает в Tmp.NumInstanceSceneDataEntries значение PrimData.NumInstances
1521 Если (PrimData.LocalPayloadDataOffset != INDEX_NONE)
1523   Записывает в Tmp.InstancePayloadDataOffset значение PayloadStartOffset + PrimData.LocalPayloadDataOffset
1524   Записывает в Tmp.InstancePayloadDataStride значение PrimData.SourceData.GetPayloadFloat4Stride()
1526 Иначе
1528   Записывает в Tmp.InstancePayloadDataOffset значение INDEX_NONE
1529   Записывает в Tmp.InstancePayloadDataStride значение 0
1532 Вызывает FPrimitiveSceneShaderData::Setup(Tmp, OutData)
```

<a id="sym-1529802"></a>

## FUploadDataSourceAdapterDynamicPrimitives::GetInstanceInfo

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1535 · function

```
FORCEINLINE_GPUSCENE bool FUploadDataSourceAdapterDynamicPrimitives::GetInstanceInfo(int32 ItemIndex,FInstanceUploadInfo & InstanceUploadInfo) const
```

AST · строки 1535–1571

```
1537 Если (ItemIndex < PrimitiveData.Num())
1539   Объявляет — const FGPUScenePrimitiveCollector::FPrimitiveData& PrimData = PrimitiveData[ItemIndex];
1540   Объявляет — const FPrimitiveUniformShaderParameters& ShaderParams = *PrimData.ShaderParams;
1542   Записывает в InstanceUploadInfo.PrimitiveID значение PrimitiveIDStartOffset + ItemIndex
1543   Записывает в InstanceUploadInfo.PrimitiveToWorld значение ShaderParams.LocalToRelativeWorld
1544   Записывает в InstanceUploadInfo.PrevPrimitiveToWorld значение ShaderParams.PreviousLocalToRelativeWorld
1545   Записывает в InstanceUploadInfo.InstancePayloadDataOffset значение PrimData.LocalPayloadDataOffset == INDEX_NONE ? INDEX_NONE : PayloadStartOffset + PrimData.LocalPayloadDataOffset
1546   Записывает в InstanceUploadInfo.InstancePayloadDataStride значение PrimData.SourceData.GetPayloadFloat4Stride()
1547   Записывает в InstanceUploadInfo.InstanceCustomDataCount значение PrimData.SourceData.NumInstanceCustomDataFloats
1548   Записывает в InstanceUploadInfo.InstanceFlags значение PrimData.SourceData.PayloadDataFlags
1549   Записывает в InstanceUploadInfo.PrimitiveInstances значение PrimData.SourceData.InstanceSceneData
1550   Записывает в InstanceUploadInfo.InstanceDynamicData значение PrimData.SourceData.InstanceDynamicData
1551   Записывает в InstanceUploadInfo.InstanceLocalBounds значение PrimData.SourceData.InstanceLocalBounds
1552   Записывает в InstanceUploadInfo.InstanceCustomData значение PrimData.SourceData.InstanceCustomData
1553   Записывает в InstanceUploadInfo.InstanceRandomID значение TConstArrayView<float>()
1554   Записывает в InstanceUploadInfo.InstanceHierarchyOffset значение TConstArrayView<uint32>()
1555   Записывает в InstanceUploadInfo.InstanceLightShadowUVBias значение TConstArrayView<FVector4f>()
1556   Ветка препроцессора — #if WITH_EDITOR
1557     Записывает в InstanceUploadInfo.InstanceEditorData значение TConstArrayView<uint32>()
1559   Записывает в InstanceUploadInfo.NumInstances значение PrimData.SourceData.InstanceSceneData.Num()
1560   Записывает в InstanceUploadInfo.bIsPrimitiveForceHidden значение false
1562   Если (InstanceUploadInfo.PrimitiveInstances.Num() == 0)
1564     Записывает в InstanceUploadInfo.NumInstances значение 1
1567   Возвращает true
1570 Возвращает false
```

<a id="sym-1529803"></a>

## FUploadDataSourceAdapterDynamicPrimitives::GetLightMapInfo

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1573 · function

```
FORCEINLINE_GPUSCENE bool FUploadDataSourceAdapterDynamicPrimitives::GetLightMapInfo(int32 ItemIndex,FLightMapUploadInfo & UploadInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1573–1576

```
1575 Возвращает false
```

<a id="sym-1529804"></a>

## FGPUScene::UploadDynamicPrimitiveShaderDataForViewInternal

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1586 · function

```
void FGPUScene::UploadDynamicPrimitiveShaderDataForViewInternal(FRDGBuilder & GraphBuilder,FViewInfo & View,bool bRayTracing,UE::Renderer::Private::IShadowInvalidatingInstances * ShadowInvalidatingInstances)
```

AST с фрагментами · строки 1586–1714

```
1588 Вызывает LLM_SCOPE_BYTAG(GPUScene)
1590 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GPUScene.UploadDynamicPrimitiveShaderDataForView")
1591 Вызывает SCOPED_NAMED_EVENT(FGPUScene_UploadDynamicPrimitiveShaderDataForView, FColor::Green)
1593 Вызывает ensure(bInBeginEndBlock)
1594 Вызывает ensure(DynamicPrimitivesOffset >= Scene.GetMaxPersistentPrimitiveIndex())
1596 Объявляет — FGPUScenePrimitiveCollector& Collector = bRayTracing ? View.RayTracingDynamicPrimitiveCollector : View.DynamicPrimitiveCollector;
1600 Если (!Collector.bCommitted)
1602   Вызывает Collector.Commit()
1605 Объявляет — const int32 NumPrimitiveDataUploads = Collector.Num();
1606 Вызывает ensure(Collector.GetPrimitiveIdRange().Size<int32>() == NumPrimitiveDataUploads)
1609 Вызывает ensure(Collector.UploadData == nullptr || CurrentDynamicContext->DymamicPrimitiveUploadData.Find(Collector.UploadData) != INDEX_NONE)
1612 Объявляет — const bool bNeedsUpload = Collector.UploadData != nullptr && NumPrimitiveDataUploads > 0 && !Collector.UploadData->bIsUploaded;
1613 Если (bNeedsUpload)
1615   Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, UploadDynamicPrimitiveShaderData)
1616   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UploadDynamicPrimitiveShaderData)
1618   Записывает в Collector.UploadData->bIsUploaded значение true
1620   Объявляет — const int32 UploadIdStart = Collector.GetPrimitiveIdRange().GetLowerBoundValue();
1621   Объявляет — const int32 InstanceIdStart = Collector.UploadData->InstanceSceneDataOffset;
1622   Вызывает ensure(UploadIdStart < DynamicPrimitivesOffset)
1623   Вызывает ensure(InstanceIdStart != INDEX_NONE)
1625   Если (ShadowInvalidatingInstances)
1629     Перебор — for (const FGPUScenePrimitiveCollector::FPrimitiveData& PrimitiveData : Collector.UploadData->PrimitiveData)
1631       Вызывает check(PrimitiveData.LocalInstanceSceneDataOffset != INDEX_NONE)
1632       Вызывает ShadowInvalidatingInstances->AddInstanceRange(FPersistentPrimitiveIndex(), PrimitiveData.LocalInstanceSceneDataOffset + uint32(InstanceIdStart), PrimitiveData.NumInstances)
1637   Объявляет — FUploadDataSourceAdapterDynamicPrimitives& UploadAdapter = *GraphBuilder.AllocObject<FUploadDataSourceAdapterDynamicPrimitives>( Collector.UploadData->PrimitiveData, UploadIdStart, InstanceIdStart, Collector.UploadData->InstancePayloadDataOffset, SceneFrameNumber);
1644   Объявляет — FRegisteredBuffers BufferState = UpdateBufferAllocations(GraphBuilder);
1647   Вызывает AddClearInstancesPass(GraphBuilder, Scene.InstanceCullingOcclusionQueryRenderer)
1649   Вызывает UploadGeneral<FUploadDataSourceAdapterDynamicPrimitives>(GraphBuilder, BufferState, nullptr, UploadAdapter, UE::Tasks::FTask{})
1652 Объявляет — FSceneUniformBuffer& SceneUniforms = View.GetSceneUniforms();
1653 Вызывает FillSceneUniformBuffer(GraphBuilder, SceneUniforms)
1656 Если (bNeedsUpload)
1658   Объявляет — const uint32 PrimitiveIdStart = Collector.GetPrimitiveIdRange().GetLowerBoundValue();
1659   Объявляет — const uint32 InstanceIdStart = Collector.UploadData->InstanceSceneDataOffset;
1662   Объявляет — TArray<uint32, SceneRenderingAllocator> ImmediateWrites;
1663   Вызывает ImmediateWrites.Reserve(Collector.UploadData->GPUWritePrimitives.Num())
1664   Перебор — for (uint32 PrimitiveIndex : Collector.UploadData->GPUWritePrimitives)
1666     Объявляет — const FGPUScenePrimitiveCollector::FPrimitiveData& PrimData = Collector.UploadData->PrimitiveData[PrimitiveIndex];
1667     Объявляет — const EGPUSceneGPUWritePass GPUWritePass = PrimData.SourceData.DataWriterGPUPass;
1670     Если (GPUWritePass == EGPUSceneGPUWritePass::None || GPUWritePass <= LastDeferredGPUWritePass)
1672       Вызывает ImmediateWrites.Add(PrimitiveIndex)
1674     Иначе
1677       Объявляет — FDeferredGPUWrite DeferredWrite;
1678       Записывает в DeferredWrite.DataWriterGPU значение PrimData.SourceData.DataWriterGPU
1679       Записывает в DeferredWrite.ViewId значение View.SceneRendererPrimaryViewId
1680       Записывает в DeferredWrite.PrimitiveId значение PrimitiveIdStart + PrimitiveIndex
1681       Записывает в DeferredWrite.InstanceSceneDataOffset значение InstanceIdStart + PrimData.LocalInstanceSceneDataOffset
1682       Записывает в DeferredWrite.NumCustomDataFloats значение PrimData.SourceData.NumInstanceCustomDataFloats
1683       Записывает в DeferredWrite.PackedInstanceSceneDataFlags значение PrimData.SourceData.PayloadDataFlags
1685       Объявляет — uint32 PassIndex = uint32(PrimData.SourceData.DataWriterGPUPass);
1686       Вызывает DeferredGPUWritePassDelegates[PassIndex].Add(DeferredWrite)
1690   Если (ImmediateWrites.Num() > 0)
1693     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GPU Writer Delegates")
1695     Объявляет — FGPUSceneWriteDelegateParams Params;
1696     Записывает в Params.View значение &View
1697     Записывает в Params.GPUWritePass значение EGPUSceneGPUWritePass::None
1698     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Params.GPUSceneWriterUB = GetWriteParameters(GraphBuilder, &Params.GPUWriteParams);
1700     Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1529805"></a>

## FGPUScene::FillSceneUniformBuffer

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1716 · function

```
bool FGPUScene::FillSceneUniformBuffer(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUB) const
```

AST · строки 1716–1732

```
1718 Если (!bIsEnabled)
1720   Возвращает false
1723 Если (PrimitiveBuffer != nullptr)
1725   Возвращает SceneUB.Set(SceneUB::GPUScene, GetShaderParameters(GraphBuilder))
1727 Иначе
1730   Возвращает false
```

<a id="sym-1529806"></a>

## FGPUScene::GetShaderParameters

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1734 · function

```
FGPUSceneResourceParameters FGPUScene::GetShaderParameters(FRDGBuilder & GraphBuilder) const
```

AST · строки 1734–1753

```
1736 Объявляет — FRegisteredBuffers BufferState = CachedRegisteredBuffers;
1738 Если (!BufferState.IsValid())
1740   Записывает в BufferState значение RegisterBuffers(GraphBuilder)
1743 Объявляет — FGPUSceneResourceParameters TmpParameters;
1744 Записывает в TmpParameters.CommonParameters значение GetCommonParameters()
1746 Записывает в TmpParameters.GPUSceneInstanceSceneData значение GraphBuilder.CreateSRV(BufferState.InstanceSceneDataBuffer)
1747 Записывает в TmpParameters.GPUSceneInstancePayloadData значение GraphBuilder.CreateSRV(BufferState.InstancePayloadDataBuffer)
1748 Записывает в TmpParameters.GPUScenePrimitiveSceneData значение GraphBuilder.CreateSRV(BufferState.PrimitiveBuffer)
1749 Записывает в TmpParameters.GPUSceneLightmapData значение GraphBuilder.CreateSRV(BufferState.LightmapDataBuffer)
1750 Записывает в TmpParameters.GPUSceneLightData значение GraphBuilder.CreateSRV(BufferState.LightDataBuffer)
1752 Возвращает TmpParameters
```

<a id="sym-1529807"></a>

## FGPUScene::AddPrimitiveToUpdate

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1755 · function

```
void FGPUScene::AddPrimitiveToUpdate(FPersistentPrimitiveIndex PersistentPrimitiveIndex,EPrimitiveDirtyState DirtyState)
```

AST · строки 1755–1779

```
1757 Вызывает LLM_SCOPE_BYTAG(GPUScene)
1759 Если (bIsEnabled && PersistentPrimitiveIndex.IsValid())
1761   Вызывает ResizeDirtyState(PersistentPrimitiveIndex.Index + 1)
1764   Если (PrimitiveDirtyState[PersistentPrimitiveIndex.Index] == EPrimitiveDirtyState::None)
1766     Вызывает PrimitivesToUpdate.Add(PersistentPrimitiveIndex)
1769   Объявляет — EPrimitiveDirtyState NewState = PrimitiveDirtyState[PersistentPrimitiveIndex.Index] | DirtyState;
1773   Если (EnumHasAnyFlags(DirtyState, EPrimitiveDirtyState::Removed))
1775     Вызывает EnumRemoveFlags(NewState, EPrimitiveDirtyState::Added)
1777   Записывает в PrimitiveDirtyState[PersistentPrimitiveIndex.Index] значение NewState
```

<a id="sym-1529808"></a>

## FGPUScene::Update

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1782 · function

```
void FGPUScene::Update(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,const FUpdateFromComputeCommands & UpdatesFromCompute,const UE::Tasks::FTask & UpdateTaskPrerequisites,FSceneExtensionsUpdaters & SceneExtensionsUpdaters)
```

AST · строки 1782–1797

```
1784 Если (!bIsEnabled)
1786   Завершает вызов без значения
1789 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
1791 Вызывает ensure(!bInBeginEndBlock)
1794 Записывает в DynamicPrimitivesOffset значение Scene.GetMaxPersistentPrimitiveIndex()
1796 Вызывает UpdateInternal(GraphBuilder, ExternalAccessQueue, UpdateTaskPrerequisites, UpdatesFromCompute, SceneExtensionsUpdaters)
```

<a id="sym-1529809"></a>

## FGPUScene::UploadDynamicPrimitiveShaderDataForView

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1799 · function

```
void FGPUScene::UploadDynamicPrimitiveShaderDataForView(FRDGBuilder & GraphBuilder,FViewInfo & View,bool bRayTracing,UE::Renderer::Private::IShadowInvalidatingInstances * ShadowInvalidatingInstances)
```

AST · строки 1799–1807

```
1801 Если (bIsEnabled)
1803   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
1805   Вызывает UploadDynamicPrimitiveShaderDataForViewInternal(GraphBuilder, View, bRayTracing, ShadowInvalidatingInstances)
```

<a id="sym-1529810"></a>

## AddOrMergeInstanceRange

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1810 · function

```
void AddOrMergeInstanceRange(TArray<FGPUSceneInstanceRange> & Output,FGPUSceneInstanceRange Range)
```

AST · строки 1810–1823

```
1812 Если (!Output.IsEmpty())
1814   Объявляет — FGPUSceneInstanceRange& Last = Output.Last();
1815   Если (Range.InstanceSceneDataOffset == (Last.InstanceSceneDataOffset + Last.NumInstanceSceneDataEntries) && Range.Primitive == Last.Primitive)
1818     Обновляет Last.NumInstanceSceneDataEntries операцией += с Range.NumInstanceSceneDataEntries
1819     Завершает вызов без значения
1822 Вызывает Output.Add(Range)
```

<a id="sym-1529811"></a>

## FGPUScene::AllocateInstanceSceneDataSlots

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1825 · function

```
int32 FGPUScene::AllocateInstanceSceneDataSlots(FPersistentPrimitiveIndex PersistentPrimitiveIndex,int32 NumInstanceSceneDataEntries)
```

AST · строки 1825–1843

```
1827 Вызывает LLM_SCOPE_BYTAG(GPUScene)
1829 Если (bIsEnabled)
1831   Если (NumInstanceSceneDataEntries > 0)
1833     Объявляет — const int32 InstanceSceneDataOffset = InstanceSceneDataAllocator.Allocate(NumInstanceSceneDataEntries);
1834     Вызывает AddOrMergeInstanceRange(InstanceRangesToClear, FInstanceRange{ PersistentPrimitiveIndex, uint32(InstanceSceneDataOffset), uint32(NumInstanceSceneDataEntries) })
1835     Ветка препроцессора — #if LOG_INSTANCE_ALLOCATIONS
1836       Вызывает UE_LOGF(LogTemp, Warning, "AllocateInstanceSceneDataSlots: [%6d,%6d)", InstanceSceneDataOffset, InstanceSceneDataOffset + NumInstanceSceneDataEntries)
1839     Возвращает InstanceSceneDataOffset
1842 Возвращает INDEX_NONE
```

<a id="sym-1529812"></a>

## FGPUScene::FreeInstanceSceneDataSlots

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1846 · function

```
void FGPUScene::FreeInstanceSceneDataSlots(int32 InstanceSceneDataOffset,int32 NumInstanceSceneDataEntries)
```

AST · строки 1846–1858

```
1848 Вызывает LLM_SCOPE_BYTAG(GPUScene)
1850 Если (bIsEnabled)
1852   Вызывает InstanceSceneDataAllocator.Free(InstanceSceneDataOffset, NumInstanceSceneDataEntries)
1853   Вызывает AddOrMergeInstanceRange(InstanceRangesToClear, FInstanceRange{ {}, uint32(InstanceSceneDataOffset), uint32(NumInstanceSceneDataEntries) })
1854   Ветка препроцессора — #if LOG_INSTANCE_ALLOCATIONS
1855     Вызывает UE_LOGF(LogTemp, Warning, "FreeInstanceSceneDataSlots: [%6d,%6d)", InstanceSceneDataOffset, InstanceSceneDataOffset + NumInstanceSceneDataEntries)
```

<a id="sym-1529813"></a>

## FGPUScene::AllocateInstancePayloadDataSlots

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1860 · function

```
int32 FGPUScene::AllocateInstancePayloadDataSlots(int32 NumInstancePayloadFloat4Entries)
```

AST · строки 1860–1873

```
1862 Вызывает LLM_SCOPE_BYTAG(GPUScene)
1864 Если (bIsEnabled)
1866   Если (NumInstancePayloadFloat4Entries > 0)
1868     Объявляет — int32 InstancePayloadDataOffset = InstancePayloadDataAllocator.Allocate(NumInstancePayloadFloat4Entries);
1869     Возвращает InstancePayloadDataOffset
1872 Возвращает INDEX_NONE
```

<a id="sym-1529814"></a>

## FGPUScene::FreeInstancePayloadDataSlots

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1875 · function

```
void FGPUScene::FreeInstancePayloadDataSlots(int32 InstancePayloadDataOffset,int32 NumInstancePayloadFloat4Entries)
```

AST · строки 1875–1883

```
1877 Вызывает LLM_SCOPE_BYTAG(GPUScene)
1879 Если (bIsEnabled)
1881   Вызывает InstancePayloadDataAllocator.Free(InstancePayloadDataOffset, NumInstancePayloadFloat4Entries)
```

<a id="sym-1529815"></a>

## FGPUScene::GetInstanceIdUpperBoundGPU

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1885 · function

```
uint32 FGPUScene::GetInstanceIdUpperBoundGPU() const
```

AST · строки 1885–1888

```
1887 Возвращает FMath::Min( uint32(InstanceSceneDataAllocator.GetMaxSize()), MAX_INSTANCE_ID)
```

<a id="sym-1529816"></a>

## FGPUSceneDebugRenderCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1900 · prototype

```
FGPUSceneDebugRenderCS::DECLARE_GLOBAL_SHADER(FGPUSceneDebugRenderCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529817"></a>

## FGPUSceneDebugRenderCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1901 · prototype

```
FGPUSceneDebugRenderCS::SHADER_USE_PARAMETER_STRUCT(FGPUSceneDebugRenderCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529818"></a>

## FGPUSceneDebugRenderCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1922 · function

```
bool FGPUSceneDebugRenderCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1922–1925

```
1924 Возвращает UseGPUScene(Parameters.Platform) && ShaderPrint::IsSupported(Parameters.Platform)
1924 Операция — ;
```

<a id="sym-1529819"></a>

## FGPUSceneDebugRenderCS::ShouldPrecachePermutation

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1927 · function

```
EShaderPermutationPrecacheRequest FGPUSceneDebugRenderCS::ShouldPrecachePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1927–1930

```
1929 Возвращает EShaderPermutationPrecacheRequest::NotPrecached
```

<a id="sym-1529820"></a>

## FGPUSceneDebugRenderCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1932 · function

```
void FGPUSceneDebugRenderCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1932–1941

```
1934 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1936 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
1937 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_PER_GROUP"), NumThreadsPerGroup)
1940 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_Debug)
```

<a id="sym-1529821"></a>

## FGPUScene::DebugRender

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 1946 · function

```
void FGPUScene::DebugRender(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniformBuffer,FViewInfo & View)
```

AST · строки 1946–2053

```
1948 Объявляет — int32 DebugMode = CVarGPUSceneDebugMode.GetValueOnRenderThread();
1949 Если (DebugMode > 0)
1952   Вызывает ShaderPrint::SetEnabled(true)
1954   Объявляет — int32 NumInstances = InstanceSceneDataAllocator.GetMaxSize();
1955   Если (ShaderPrint::IsEnabled(View.ShaderPrintData) && NumInstances > 0)
1958     Вызывает ShaderPrint::RequestSpaceForLines(NumInstances * 12)
1960     Объявляет — FRDGBufferRef DrawCounterBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(4, 1), TEXT("GPUScene.DebugCounter"));
1961     Объявляет — FRDGBufferUAVRef DrawCounterUAV = GraphBuilder.CreateUAV(DrawCounterBuffer, PF_R32_UINT);
1962     Вызывает AddClearUAVPass(GraphBuilder, DrawCounterUAV, 0u)
1964     Объявляет — const uint32 MaxPrimitiveNameCount = 128u;
1965     Вызывает check(sizeof(FPrimitiveSceneDebugNameInfo) == 8)
1966     Объявляет — TArray<FPrimitiveSceneDebugNameInfo> SelectedNameInfos;
1967     Объявляет — TArray<uint8> SelectedNames;
1968     Вызывает SelectedNames.Reserve(MaxPrimitiveNameCount * 30u)
1970     Объявляет — uint32 SelectedCount = 0;
1971     Объявляет — TArray<uint32> SelectedPrimitiveFlags;
1972     Объявляет — const int32 BitsPerWord = (sizeof(uint32) * 8U);
1973     Вызывает SelectedPrimitiveFlags.Init(0U, FMath::DivideAndRoundUp(Scene.GetMaxPersistentPrimitiveIndex(), BitsPerWord))
1974     Цикл — for (int32 PackedIndex = 0; PackedIndex < Scene.PrimitiveSceneProxies.Num(); ++PackedIndex)
1976       Если (Scene.PrimitiveSceneProxies[PackedIndex]->IsSelected())
1978         Объявляет — FPrimitiveSceneInfo* PrimitiveSceneInfo = Scene.Primitives[PackedIndex];
1979         Объявляет — FPersistentPrimitiveIndex PersistentPrimitiveIndex = PrimitiveSceneInfo->GetPersistentIndex();
1981         Обновляет SelectedPrimitiveFlags[PersistentPrimitiveIndex.Index / BitsPerWord] операцией |= с 1U << uint32(PersistentPrimitiveIndex.Index % BitsPerWord)
1984         Если (SelectedNameInfos.Num() < MaxPrimitiveNameCount)
1986           Объявляет — const FString OwnerName = PrimitiveSceneInfo->GetFullnameForDebuggingOnly();
1987           Объявляет — const uint32 NameOffset = SelectedNames.Num();
1988           Объявляет — const uint32 NameLength = OwnerName.Len();
1989           Перебор — for (TCHAR C : OwnerName)
1991             Вызывает SelectedNames.Add(uint8(C))
1994           Объявляет — FPrimitiveSceneDebugNameInfo& NameInfo = SelectedNameInfos.AddDefaulted_GetRef();
1995           Записывает в NameInfo.PrimitiveID значение PersistentPrimitiveIndex.Index
1996           Записывает в NameInfo.Length значение NameLength
1997           Записывает в NameInfo.Offset значение NameOffset
1998           Операция — ++SelectedCount
2003     Если (SelectedNameInfos.IsEmpty())
2005       Объявляет — FPrimitiveSceneDebugNameInfo& NameInfo = SelectedNameInfos.AddDefaulted_GetRef();
2006       Записывает в NameInfo.PrimitiveID значение ~0
2007       Записывает в NameInfo.Length значение 4
2008       Записывает в NameInfo.Offset значение 0
2009       Вызывает SelectedNames.Add(uint8('N'))
2010       Вызывает SelectedNames.Add(uint8('o'))
2011       Вызывает SelectedNames.Add(uint8('n'))
2012       Вызывает SelectedNames.Add(uint8('e'))
2016     Вызывает ShaderPrint::RequestSpaceForCharacters(SelectedNames.Num() + SelectedCount * 48u)
2018     Объявляет — FRDGBufferRef SelectedPrimitiveNames = CreateVertexBuffer(GraphBuilder, TEXT("GPUScene.Debug.SelectedPrimitiveNames"), FRDGBufferDesc::CreateBufferDesc(1, SelectedNames.Num()), SelectedNames.GetData(), SelectedNames.Num());
2019     Объявляет — FRDGBufferRef SelectedPrimitiveNameInfos = CreateStructuredBuffer(GraphBuilder, TEXT("GPUScene.Debug.SelectedPrimitiveNameInfos"), SelectedNameInfos);
2020     Объявляет — FRDGBufferRef SelectedPrimitiveFlagsRDG = CreateStructuredBuffer(GraphBuilder, TEXT("GPUScene.Debug.SelectedPrimitiveFlags"), SelectedPrimitiveFlags);
2022     Объявляет — FGPUSceneDebugRenderCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGPUSceneDebugRenderCS::FParameters>();
2023     Вызывает ShaderPrint::SetParameters(GraphBuilder, View.ShaderPrintData, PassParameters->ShaderPrintUniformBuffer)
2024     Записывает в PassParameters->Scene значение SceneUniformBuffer.GetBuffer(GraphBuilder)
2025     Записывает в PassParameters->bDrawUpdatedOnly значение DebugMode == 3
2026     Записывает в PassParameters->bDrawAll значение DebugMode != 2
2027     Записывает в PassParameters->SelectedNameInfoCount значение SelectedCount
2028     Записывает в PassParameters->SelectedNameCharacterCount значение SelectedCount > 0 ? SelectedNames.Num() : 0
2029     Записывает в PassParameters->SelectedPrimitiveFlags значение GraphBuilder.CreateSRV(SelectedPrimitiveFlagsRDG)
2030     Записывает в PassParameters->SelectedPrimitiveNameInfos значение GraphBuilder.CreateSRV(SelectedPrimitiveNameInfos)
2031     Записывает в PassParameters->SelectedPrimitiveNames значение GraphBuilder.CreateSRV(SelectedPrimitiveNames, PF_R8_UINT)
2032     Записывает в PassParameters->DrawRange значение CVarGPUSceneDebugDrawRange.GetValueOnRenderThread()
2033     Записывает в PassParameters->RWDrawCounter значение DrawCounterUAV
2035     Объявляет — FVector PickingRayStart(ForceInit);
2036     Объявляет — FVector PickingRayDir(ForceInit);
2037     Вызывает View.DeprojectFVector2D(View.CursorPos, PickingRayStart, PickingRayDir)
2039     Записывает в PassParameters->PickingRayStart значение (FVector3f)PickingRayStart
2040     Записывает в PassParameters->PickingRayEnd значение FVector3f(PickingRayStart + PickingRayDir * WORLD_MAX)
2042     Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FGPUSceneDebugRenderCS>();
2044     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GPUScene::DebugRender"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(NumInstances, FGPUSceneDebugRenderCS::NumThreadsPerGroup) )
```

<a id="sym-1529822"></a>

## FGPUScene::ConsolidateInstanceDataAllocations

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2055 · function

```
void FGPUScene::ConsolidateInstanceDataAllocations()
```

AST · строки 2055–2063

```
2057 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ConsolidateInstanceDataAllocations)
2059 Вызывает InstanceSceneDataAllocator.Consolidate()
2060 Вызывает InstancePayloadDataAllocator.Consolidate()
2061 Вызывает LightmapDataAllocator.Consolidate()
2062 Вызывает SCOPED_NAMED_EVENT(FGPUScene_EndDeferAllocatorMerges, FColor::Green)
```

<a id="sym-1529823"></a>

## FGPUScene::CommitPrimitiveCollector

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2066 · function

```
TRange<int32> FGPUScene::CommitPrimitiveCollector(FGPUScenePrimitiveCollector & PrimitiveCollector)
```

AST · строки 2066–2081

```
2068 Вызывает ensure(bInBeginEndBlock)
2069 Вызывает ensure(CurrentDynamicContext != nullptr)
2072 Вызывает ensure(CurrentDynamicContext == nullptr || CurrentDynamicContext->DymamicPrimitiveUploadData.Find(PrimitiveCollector.UploadData) != INDEX_NONE)
2074 Объявляет — int32 StartOffset = DynamicPrimitivesOffset;
2075 Обновляет DynamicPrimitivesOffset операцией += с PrimitiveCollector.Num()
2077 Записывает в PrimitiveCollector.UploadData->InstanceSceneDataOffset значение AllocateInstanceSceneDataSlots({}, PrimitiveCollector.NumInstances())
2078 Записывает в PrimitiveCollector.UploadData->InstancePayloadDataOffset значение AllocateInstancePayloadDataSlots(PrimitiveCollector.NumPayloadDataSlots())
2080 Возвращает TRange<int32>(StartOffset, DynamicPrimitivesOffset)
```

<a id="sym-1529824"></a>

## FGPUScene::ExecuteDeferredGPUWritePass

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2084 · function

```
bool FGPUScene::ExecuteDeferredGPUWritePass(FRDGBuilder & GraphBuilder,TArray<FViewInfo> & Views,EGPUSceneGPUWritePass GPUWritePass)
```

AST с фрагментами · строки 2084–2130

```
2086 Вызывает check(GPUWritePass != EGPUSceneGPUWritePass::None && GPUWritePass < EGPUSceneGPUWritePass::Num)
2087 Вызывает check(LastDeferredGPUWritePass < GPUWritePass)
2089 Если (!bIsEnabled)
2091   Возвращает false
2094 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
2097 Записывает в LastDeferredGPUWritePass значение GPUWritePass
2099 Объявляет — const uint32 PassIndex = uint32(GPUWritePass);
2100 Если (DeferredGPUWritePassDelegates[PassIndex].Num() == 0)
2103   Возвращает false
2106 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GPUScene.DeferredGPUWrites - Pass %u", uint32(GPUWritePass))
2108 Объявляет — FGPUSceneWriteDelegateParams Params;
2109 Записывает в Params.GPUWritePass значение GPUWritePass
2110 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Params.GPUSceneWriterUB = GetWriteParameters(GraphBuilder, &Params.GPUWriteParams);
2112 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2128 Вызывает DeferredGPUWritePassDelegates[PassIndex].Reset()
2129 Возвращает true
```

<a id="sym-1529825"></a>

## FGPUScene::ExecuteDeferredGPUWritePass::__anon24b99bb30902

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2116 · function

```
FGPUScene::ExecuteDeferredGPUWritePass::__anon24b99bb30902(const FViewInfo& V)
```

Лямбда AST · строки 2116–2116

```
2116 Захват лямбды — [&DeferredWrite]
2116 Возвращает V.SceneRendererPrimaryViewId == DeferredWrite.ViewId
```

<a id="sym-1529826"></a>

## FGPUScene::HasPendingGPUWrite

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2133 · function

```
bool FGPUScene::HasPendingGPUWrite(uint32 PrimitiveId) const
```

AST · строки 2133–2148

```
2135 Цикл — for (uint32 PassIndex = uint32(LastDeferredGPUWritePass) + 1; PassIndex < uint32(EGPUSceneGPUWritePass::Num); ++PassIndex) //-V1008 Disable single-iteration loop warning as this is by design in case EGPUSceneGPUWritePass is extended later.
2137   Если (DeferredGPUWritePassDelegates[PassIndex].FindByPredicate( [PrimitiveId](const FDeferredGPUWrite& Write) { return Write.PrimitiveId == PrimitiveId; }))
2143     Возвращает true
2147 Возвращает false
```

<a id="sym-1529827"></a>

## FGPUScene::HasPendingGPUWrite::__anon24b99bb30a02

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2139 · function

```
FGPUScene::HasPendingGPUWrite::__anon24b99bb30a02(const FDeferredGPUWrite& Write)
```

Лямбда AST · строки 2139–2141

```
2138 Захват лямбды — [PrimitiveId]
2140 Возвращает Write.PrimitiveId == PrimitiveId
```

<a id="sym-1529828"></a>

## FGPUScene::OnPreSceneUpdate

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2150 · function

```
void FGPUScene::OnPreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ScenePreUpdateData)
```

AST · строки 2150–2157

```
2152 Вызывает ScenePreUpdateData.PrimitiveUpdates.ForEachUpdateCommand(ESceneUpdateCommandFilter::Updated | ESceneUpdateCommandFilter::Deleted, EPrimitiveUpdateDirtyFlags::GPUState, [&](const FPrimitiveUpdateCommand& Cmd) { AddPrimitiveToUpdate(Cmd.GetPersistentId(), Cmd.IsDelete() ? EPrimitiveDirtyState::Removed : EPrimitiveDirtyState::ChangedAll ); })
```

<a id="sym-1529829"></a>

## FGPUScene::OnPreSceneUpdate::__anon24b99bb30b02

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2154 · function

```
FGPUScene::OnPreSceneUpdate::__anon24b99bb30b02(const FPrimitiveUpdateCommand& Cmd)
```

Лямбда AST · строки 2154–2156

```
2153 Захват лямбды — [&]
2155 Вызывает AddPrimitiveToUpdate(Cmd.GetPersistentId(), Cmd.IsDelete() ? EPrimitiveDirtyState::Removed : EPrimitiveDirtyState::ChangedAll )
```

<a id="sym-1529830"></a>

## FGPUScene::OnPostSceneUpdate

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2159 · function

```
void FGPUScene::OnPostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ScenePostUpdateData)
```

AST · строки 2159–2165

```
2161 Перебор — for (FPersistentPrimitiveIndex PersistentPrimitiveIndex : ScenePostUpdateData.AddedPrimitiveIds)
2163   Вызывает AddPrimitiveToUpdate(PersistentPrimitiveIndex, EPrimitiveDirtyState::AddedMask)
```

<a id="sym-1529831"></a>

## FGPUScene::OnPostLightSceneInfoUpdate

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2167 · function

```
void FGPUScene::OnPostLightSceneInfoUpdate(FRDGBuilder & GraphBuilder,const FLightSceneChangeSet & LightsPostUpdateData)
```

Передаёт управление UpdateGPULights с аргументами GraphBuilder, UE::Tasks::FTask{}, LightsPostUpdateData. Сам вызов записан как отдельная инструкция.

AST · строки 2167–2170

```
2169 Вызывает UpdateGPULights(GraphBuilder, UE::Tasks::FTask{}, LightsPostUpdateData)
```

<a id="sym-1529832"></a>

## FGPUScene::GetAllocatedSize

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2172 · function

```
SIZE_T FGPUScene::GetAllocatedSize() const
```

AST · строки 2172–2178

```
2174 Возвращает PrimitivesToUpdate.GetAllocatedSize() + InstanceRangesToClear.GetAllocatedSize() + PrimitiveDirtyState.GetAllocatedSize() + DeferredGPUWritePassDelegates[uint32(EGPUSceneGPUWritePass::PostOpaqueRendering)].GetAllocatedSize()
```

<a id="sym-1529833"></a>

## FGPUScene::GetShaderParametersRHI

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2180 · function

```
FGPUSceneResourceParametersRHI FGPUScene::GetShaderParametersRHI() const
```

AST · строки 2180–2192

```
2182 Объявляет — FGPUSceneResourceParametersRHI Result;
2183 Записывает в Result.CommonParameters значение GetCommonParameters()
2185 Записывает в Result.GPUSceneInstanceSceneData значение InstanceSceneDataBuffer->GetSRV()
2186 Записывает в Result.GPUSceneInstancePayloadData значение InstancePayloadDataBuffer->GetSRV()
2187 Записывает в Result.GPUScenePrimitiveSceneData значение PrimitiveBuffer->GetSRV()
2188 Записывает в Result.GPUSceneLightmapData значение LightmapDataBuffer->GetSRV()
2189 Записывает в Result.GPUSceneLightData значение LightDataBuffer.GetPooledBuffer()->GetSRV()
2191 Возвращает Result
```

<a id="sym-1529834"></a>

## FGPUScene::GetCommonParameters

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2194 · function

```
FGPUSceneCommonParameters FGPUScene::GetCommonParameters() const
```

AST · строки 2194–2197

```
2196 Возвращает CommonParameters
```

<a id="sym-1529835"></a>

## FGPUSceneDynamicContext::~FGPUSceneDynamicContext

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2199 · function

```
FGPUSceneDynamicContext::~FGPUSceneDynamicContext()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2199–2202

```
2201 Вызывает Release()
```

<a id="sym-1529836"></a>

## FGPUSceneDynamicContext::Release

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2204 · function

```
void FGPUSceneDynamicContext::Release()
```

AST · строки 2204–2219

```
2206 Перебор — for (auto UploadData : DymamicPrimitiveUploadData)
2208   Если (UploadData->InstanceSceneDataOffset != INDEX_NONE)
2210     Вызывает GPUScene.FreeInstanceSceneDataSlots(UploadData->InstanceSceneDataOffset, UploadData->TotalInstanceCount)
2212   Если (UploadData->InstancePayloadDataOffset != INDEX_NONE)
2214     Вызывает GPUScene.FreeInstancePayloadDataSlots(UploadData->InstancePayloadDataOffset, UploadData->InstancePayloadDataFloat4Count)
2216   Операция — delete UploadData
2218 Вызывает DymamicPrimitiveUploadData.Empty()
```

<a id="sym-1529837"></a>

## FGPUSceneDynamicContext::AllocateDynamicPrimitiveData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2221 · function

```
FGPUScenePrimitiveCollector::FUploadData * FGPUSceneDynamicContext::AllocateDynamicPrimitiveData()
```

AST · строки 2221–2229

```
2223 Вызывает LLM_SCOPE_BYTAG(GPUScene)
2225 Объявляет — FGPUScenePrimitiveCollector::FUploadData* UploadData = new FGPUScenePrimitiveCollector::FUploadData;
2226 Объявляет — UE::TScopeLock ScopeLock(DymamicPrimitiveUploadDataMutex);
2227 Вызывает DymamicPrimitiveUploadData.Add(UploadData)
2228 Возвращает UploadData
```

<a id="sym-1529838"></a>

## FGPUScene::GetWriteParameters

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2231 · function

```
TRDGUniformBufferRef<FGPUSceneWriterUniformParameters> FGPUScene::GetWriteParameters(FRDGBuilder & GraphBuilder,FGPUSceneWriterParameters * LegacyParameters,bool bSkipBarriers)
```

AST · строки 2231–2263

```
2233 Объявляет — FRegisteredBuffers BufferState = CachedRegisteredBuffers;
2235 Если (!BufferState.IsValid())
2237   Записывает в BufferState значение RegisterBuffers(GraphBuilder)
2239 Объявляет — FGPUSceneWriterUniformParameters* UBParams = GraphBuilder.AllocParameters<FGPUSceneWriterUniformParameters>();
2240 Записывает в UBParams->CommonParameters значение CommonParameters
2241 Записывает в UBParams->GPUSceneInstanceSceneDataRW значение GraphBuilder.CreateUAV(BufferState.InstanceSceneDataBuffer, bSkipBarriers ? ERDGUnorderedAccessViewFlags::SkipBarrier : ERDGUnorderedAccessViewFlags::None)
2242 Записывает в UBParams->GPUSceneInstancePayloadDataRW значение GraphBuilder.CreateUAV(BufferState.InstancePayloadDataBuffer, bSkipBarriers ? ERDGUnorderedAccessViewFlags::SkipBarrier : ERDGUnorderedAccessViewFlags::None)
2243 Записывает в UBParams->GPUScenePrimitiveSceneDataRW значение GraphBuilder.CreateUAV(BufferState.PrimitiveBuffer, bSkipBarriers ? ERDGUnorderedAccessViewFlags::SkipBarrier : ERDGUnorderedAccessViewFlags::None)
2244 Объявляет — TRDGUniformBufferRef<FGPUSceneWriterUniformParameters> Result = GraphBuilder.CreateUniformBuffer(UBParams);
2246 Если (LegacyParameters != nullptr)
2249   Записывает в LegacyParameters->GPUSceneInstanceSceneDataSOAStride значение 1u << InstanceDataTileSizeLog2
2250   Записывает в LegacyParameters->GPUSceneNumAllocatedInstances значение UBParams->CommonParameters.GPUSceneMaxAllocatedInstanceId
2251   Записывает в LegacyParameters->GPUSceneNumAllocatedPrimitives значение UBParams->CommonParameters.GPUSceneMaxPersistentPrimitiveIndex
2252   Записывает в LegacyParameters->GPUSceneInstanceSceneDataRW значение UBParams->GPUSceneInstanceSceneDataRW
2253   Записывает в LegacyParameters->GPUSceneInstancePayloadDataRW значение UBParams->GPUSceneInstancePayloadDataRW
2254   Записывает в LegacyParameters->GPUScenePrimitiveSceneDataRW значение UBParams->GPUScenePrimitiveSceneDataRW
2255   Записывает в LegacyParameters->GPUSceneWriterUB значение Result
2256   Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
2257     Записывает в LegacyParameters->CommonParameters значение CommonParameters
2258     Ветка препроцессора — #else
2259       Записывает в LegacyParameters->GPUSceneFrameNumber значение UBParams->CommonParameters.GPUSceneFrameNumber
2262 Возвращает Result
```

<a id="sym-1529839"></a>

## FGPUScene::GetInstanceDataTileSizeMask

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2265 · function

```
uint32 FGPUScene::GetInstanceDataTileSizeMask() const
```

AST · строки 2265–2268

```
2267 Возвращает (1u << InstanceDataTileSizeLog2) - 1u
```

<a id="sym-1529840"></a>

## FGPUScene::GetInstanceDataTileStride

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2270 · function

```
uint32 FGPUScene::GetInstanceDataTileStride() const
```

AST · строки 2270–2273

```
2272 Возвращает FInstanceSceneShaderData::GetDataStrideInFloat4s() << InstanceDataTileSizeLog2
```

<a id="sym-1529841"></a>

## FGPUSceneSetInstancePrimitiveIdCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2277 · prototype

```
FGPUSceneSetInstancePrimitiveIdCS::DECLARE_GLOBAL_SHADER(FGPUSceneSetInstancePrimitiveIdCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529842"></a>

## FGPUSceneSetInstancePrimitiveIdCS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2281 · prototype

```
FParameters, FGPUSceneSetInstancePrimitiveIdCS::SHADER_PARAMETER_STRUCT_INCLUDE(FGPUScene::FInstanceGPULoadBalancer::FShaderParameters,BatcherParameters)
```

[Одноимённые определения макроса](macros.md#macro-1789)

<a id="sym-1529843"></a>

## FGPUSceneSetInstancePrimitiveIdCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2292 · function

```
bool FGPUSceneSetInstancePrimitiveIdCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат UseGPUScene с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2292–2295

```
2294 Возвращает UseGPUScene(Parameters.Platform)
```

<a id="sym-1529844"></a>

## FGPUSceneSetInstancePrimitiveIdCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2297 · function

```
void FGPUSceneSetInstancePrimitiveIdCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 2297–2304

```
2299 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
2301 Вызывает FGPUScene::FInstanceGPULoadBalancer::SetShaderDefines(OutEnvironment)
2303 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
```

<a id="sym-1529845"></a>

## FGPUScene::AddUpdatePrimitiveIdsPass

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2309 · function

```
void FGPUScene::AddUpdatePrimitiveIdsPass(FRDGBuilder & GraphBuilder,FInstanceGPULoadBalancer & IdOnlyUpdateItems)
```

AST с фрагментами · строки 2309–2334

```
2311 Если (!IdOnlyUpdateItems.IsEmpty())
2313   Объявляет — FGPUSceneSetInstancePrimitiveIdCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGPUSceneSetInstancePrimitiveIdCS::FParameters>();
2315   Вызывает IdOnlyUpdateItems.Upload(GraphBuilder).GetShaderParameters(GraphBuilder, PassParameters->BatcherParameters)
2317   Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
2318     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetWriteParameters(GraphBuilder, &PassParameters->GPUSceneWriterParameters, false);
2320     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2321     Ветка препроцессора — #else
2322       Записывает в PassParameters->GPUSceneWriterUB значение GetWriteParameters(GraphBuilder, nullptr, false)
2324   Объявляет — auto ComputeShader = GetGlobalShaderMap(ShaderPlatform)->GetShader<FGPUSceneSetInstancePrimitiveIdCS>();
2326   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GPUScene::SetInstancePrimitiveIdCS"), ComputeShader, PassParameters, IdOnlyUpdateItems.GetWrappedCsGroupCount() )
```

<a id="sym-1529846"></a>

## FBatchedPrimitiveShaderData::FBatchedPrimitiveShaderData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2336 · function

```
FBatchedPrimitiveShaderData::FBatchedPrimitiveShaderData(const FPrimitiveSceneProxy * Proxy)
```

AST · строки 2336–2342

```
2337 Инициализирует — : Data(InPlace, NoInit)
2339 Объявляет — FPrimitiveUniformShaderParametersBuilder Builder = FPrimitiveUniformShaderParametersBuilder{};
2340 Вызывает Proxy->BuildUniformShaderParameters(Builder)
2341 Вызывает Setup(Builder.Build())
```

<a id="sym-1529847"></a>

## FBatchedPrimitiveShaderData::Emplace

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2344 · function

```
void FBatchedPrimitiveShaderData::Emplace(FBatchedPrimitiveShaderData * Dest,const FPrimitiveUniformShaderParameters & ShaderParams)
```

AST · строки 2344–2347

```
2346 Операция — new (Dest) FBatchedPrimitiveShaderData(ShaderParams)
```

<a id="sym-1529848"></a>

## FBatchedPrimitiveShaderData::Emplace

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2349 · function

```
void FBatchedPrimitiveShaderData::Emplace(FBatchedPrimitiveShaderData * Dest,const FPrimitiveSceneProxy * Proxy)
```

AST · строки 2349–2352

```
2351 Операция — new (Dest) FBatchedPrimitiveShaderData(Proxy)
```

<a id="sym-1529849"></a>

## FBatchedPrimitiveShaderData::Setup

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2354 · function

```
void FBatchedPrimitiveShaderData::Setup(const FPrimitiveUniformShaderParameters & PrimitiveUniformShaderParameters)
```

AST · строки 2354–2462

```
2357 Объявляет — int32 i = 0;
2359 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
2360 Если (bAllowStaticLighting)
2362   Объявляет — FVector4f LightMapUVScaleBias = FVector4f(1, 1, 0, 0);
2363   Объявляет — FVector4f ShadowMapUVScaleBias = FVector4f(1, 1, 0, 0);
2364   Объявляет — uint32 LightMapDataIdx = 0;
2367   Записывает в Data[i+0] значение LightMapUVScaleBias
2368   Записывает в Data[i+1] значение ShadowMapUVScaleBias
2369   Записывает в Data[i+2] значение FVector4f(FMath::AsFloat(LightMapDataIdx), 0.f, 0.f, 0.f)
2370   Обновляет i операцией += с 3
2375 Записывает в Data[i].X значение PrimitiveUniformShaderParameters.PositionHigh.X
2376 Записывает в Data[i].Y значение PrimitiveUniformShaderParameters.PositionHigh.Y
2377 Записывает в Data[i].Z значение PrimitiveUniformShaderParameters.PositionHigh.Z
2378 Записывает в Data[i].W значение FMath::AsFloat(PrimitiveUniformShaderParameters.Flags)
2379 Обновляет i операцией += с 1
2384 Объявляет — FMatrix44f LocalToRelativeWorldTranspose = PrimitiveUniformShaderParameters.LocalToRelativeWorld.GetTransposed();
2385 Записывает в Data[i+0] значение *(const FVector4f*)&LocalToRelativeWorldTranspose.M[0][0]
2386 Записывает в Data[i+1] значение *(const FVector4f*)&LocalToRelativeWorldTranspose.M[1][0]
2387 Записывает в Data[i+2] значение *(const FVector4f*)&LocalToRelativeWorldTranspose.M[2][0]
2388 Обновляет i операцией += с 3
2393 Записывает в Data[i+0] значение FVector4f(PrimitiveUniformShaderParameters.InvNonUniformScale, 0.0f)
2394 Обновляет i операцией += с 1
2399 Записывает в Data[i+0] значение PrimitiveUniformShaderParameters.ObjectWorldPositionHighAndRadius
2400 Записывает в Data[i+1] значение FVector4f(PrimitiveUniformShaderParameters.ObjectWorldPositionLow, 0.0f)
2401 Обновляет i операцией += с 2
2406 Записывает в Data[i+0] значение FVector4f(PrimitiveUniformShaderParameters.ActorWorldPositionHigh, 0.0f)
2407 Записывает в Data[i+1] значение FVector4f(PrimitiveUniformShaderParameters.ActorWorldPositionLow, 0.0f)
2408 Обновляет i операцией += с 2
2413 Записывает в Data[i+0] значение FVector4f(PrimitiveUniformShaderParameters.ObjectOrientation, PrimitiveUniformShaderParameters.ObjectBoundsX)
2414 Обновляет i операцией += с 1
2419 Записывает в Data[i+0] значение FVector4f(PrimitiveUniformShaderParameters.LocalObjectBoundsMin, PrimitiveUniformShaderParameters.ObjectBoundsY)
2420 Обновляет i операцией += с 1
2425 Записывает в Data[i+0] значение FVector4f(PrimitiveUniformShaderParameters.LocalObjectBoundsMax, PrimitiveUniformShaderParameters.ObjectBoundsZ)
2426 Обновляет i операцией += с 1
2431 Объявляет — FMatrix44f RelativeWorldToLocalTranspose = PrimitiveUniformShaderParameters.RelativeWorldToLocal.GetTransposed();
2432 Записывает в Data[i+0] значение *(const FVector4f*)&RelativeWorldToLocalTranspose.M[0][0]
2433 Записывает в Data[i+1] значение *(const FVector4f*)&RelativeWorldToLocalTranspose.M[1][0]
2434 Записывает в Data[i+2] значение *(const FVector4f*)&RelativeWorldToLocalTranspose.M[2][0]
2435 Обновляет i операцией += с 3
2440 Объявляет — FMatrix44f PreviousLocalToRelativeWorldTranspose = PrimitiveUniformShaderParameters.PreviousLocalToRelativeWorld.GetTransposed();
2441 Записывает в Data[i+0] значение *(const FVector4f*)&PreviousLocalToRelativeWorldTranspose.M[0][0]
2442 Записывает в Data[i+1] значение *(const FVector4f*)&PreviousLocalToRelativeWorldTranspose.M[1][0]
2443 Записывает в Data[i+2] значение *(const FVector4f*)&PreviousLocalToRelativeWorldTranspose.M[2][0]
2444 Обновляет i операцией += с 3
2449 Объявляет — FMatrix44f PreviousRelativeWorldToLocalTranspose = PrimitiveUniformShaderParameters.PreviousRelativeWorldToLocal.GetTransposed();
2450 Записывает в Data[i+0] значение *(const FVector4f*)&PreviousRelativeWorldToLocalTranspose.M[0][0]
2451 Записывает в Data[i+1] значение *(const FVector4f*)&PreviousRelativeWorldToLocalTranspose.M[1][0]
2452 Записывает в Data[i+2] значение *(const FVector4f*)&PreviousRelativeWorldToLocalTranspose.M[2][0]
2453 Обновляет i операцией += с 3
2457 Объявляет — int32 NumCustomData = FMath::Min<int32>(FCustomPrimitiveData::NumCustomPrimitiveDataFloat4s, DataStrideInFloat4s - i);
2458 Цикл — for (int32 DataIndex = 0; DataIndex < NumCustomData; ++DataIndex)
2460   Записывает в Data[i + DataIndex] значение PrimitiveUniformShaderParameters.CustomPrimitiveData[DataIndex]
```

<a id="sym-1529850"></a>

## FGPUScene::AddClearInstancesPass

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2464 · function

```
void FGPUScene::AddClearInstancesPass(FRDGBuilder & GraphBuilder,FInstanceCullingOcclusionQueryRenderer * OcclusionQueryRenderer)
```

AST · строки 2464–2514

```
2467 Объявляет — FInstanceGPULoadBalancer ClearIdData;
2468 Объявляет — FInstanceGPULoadBalancer InitializeIdData;
2469 Ветка препроцессора — #if LOG_INSTANCE_ALLOCATIONS
2470   Объявляет — FString ClearRangesStr;
2471   Объявляет — FString InitializeRangesStr;
2473 Перебор — for (FInstanceRange Range : InstanceRangesToClear)
2476   Объявляет — int32 RangeEnd = FMath::Min(int32(Range.InstanceSceneDataOffset + Range.NumInstanceSceneDataEntries), int32(GetInstanceIdUpperBoundGPU()));
2478   Записывает в Range.NumInstanceSceneDataEntries значение uint32(FMath::Max(0, RangeEnd - int32(Range.InstanceSceneDataOffset)))
2480   Если (Range.NumInstanceSceneDataEntries > 0u)
2482     Объявляет — const uint32 PrimitiveID = (Range.Primitive.Index != INDEX_NONE) ? uint32(Range.Primitive.Index) : INVALID_PRIMITIVE_ID;
2484     Если (PrimitiveID == INVALID_PRIMITIVE_ID)
2486       Вызывает ClearIdData.Add(Range.InstanceSceneDataOffset, Range.NumInstanceSceneDataEntries, PrimitiveID)
2487       Ветка препроцессора — #if LOG_INSTANCE_ALLOCATIONS
2488         Вызывает ClearRangesStr.Appendf(TEXT("[%6d, %6d), "), Range.InstanceSceneDataOffset, Range.InstanceSceneDataOffset + Range.NumInstanceSceneDataEntries)
2491     Иначе
2493       Вызывает InitializeIdData.Add(Range.InstanceSceneDataOffset, Range.NumInstanceSceneDataEntries, PrimitiveID)
2494       Ветка препроцессора — #if LOG_INSTANCE_ALLOCATIONS
2495         Вызывает InitializeRangesStr.Appendf(TEXT("[%6d, %6d), "), Range.InstanceSceneDataOffset, Range.InstanceSceneDataOffset + Range.NumInstanceSceneDataEntries)
2501 Если (OcclusionQueryRenderer)
2504   Вызывает OcclusionQueryRenderer->MarkInstancesVisible(GraphBuilder, InstanceRangesToClear)
2507 Ветка препроцессора — #if LOG_INSTANCE_ALLOCATIONS
2508   Вызывает UE_LOGF(LogTemp, Warning, "AddClearInstancesPass(ClearIdData): \n%s", *ClearRangesStr)
2509   Вызывает UE_LOGF(LogTemp, Warning, "AddClearInstancesPass(InitializeIdData): \n%s", *InitializeRangesStr)
2511 Вызывает AddUpdatePrimitiveIdsPass(GraphBuilder, ClearIdData)
2512 Вызывает AddUpdatePrimitiveIdsPass(GraphBuilder, InitializeIdData)
2513 Вызывает InstanceRangesToClear.Empty()
```

<a id="sym-1529851"></a>

## FGPUSceneWriteDelegate::FGPUSceneWriteDelegate

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2516 · function

```
FGPUSceneWriteDelegate::FGPUSceneWriteDelegate(FGPUSceneWriteDelegateImpl && GPUSceneWriteDelegateImpl)
```

AST · строки 2516–2519

```
2517 Инициализирует — : Delegate(MoveTemp(GPUSceneWriteDelegateImpl))
2518 Пустое тело функции.
```

<a id="sym-1529852"></a>

## FGPUSceneWriteDelegate::Execute

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2521 · function

```
void FGPUSceneWriteDelegate::Execute(FRDGBuilder & GraphBuilder,const FGPUSceneWriteDelegateParams & Params) const
```

AST · строки 2521–2525

```
2523 Вызывает check(Delegate.IsBound())
2524 Вызывает Delegate.Execute(GraphBuilder, Params)
```

<a id="sym-1529853"></a>

## FGPUSceneWriteDelegate::CreateInternal

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2527 · function

```
FGPUSceneWriteDelegateRef FGPUSceneWriteDelegate::CreateInternal(FMeshElementCollector * MeshElementCollector,FGPUSceneWriteDelegateImpl && DelegateImpl)
```

AST · строки 2527–2532

```
2529 Объявляет — FGPUSceneWriteDelegateRef Result;
2530 Записывает в Result.GPUSceneWriteDelegate значение &MeshElementCollector->AllocateOneFrameResource<FGPUSceneWriteDelegate>(MoveTemp(DelegateImpl))
2531 Возвращает Result
```

<a id="sym-1529854"></a>

## FInstanceUploadInfo::SetPrimitiveData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2534 · function

```
void FInstanceUploadInfo::SetPrimitiveData(FPrimitiveSceneProxy * InPrimitiveSceneProxy,const FPersistentPrimitiveIndex & PrimitiveIndex,uint32 SceneFrameNumber)
```

AST · строки 2534–2567

```
2536 Объявляет — const FPrimitiveSceneInfo* LocalPrimitiveSceneInfo = InPrimitiveSceneProxy->GetPrimitiveSceneInfo();
2537 Ветка препроцессора — #if DO_CHECK
2538   Записывает в PrimitiveSceneInfo значение LocalPrimitiveSceneInfo
2541 Записывает в InstancePayloadDataOffset значение LocalPrimitiveSceneInfo->GetInstancePayloadDataOffset()
2542 Записывает в InstancePayloadDataStride значение LocalPrimitiveSceneInfo->GetInstancePayloadDataStride()
2543 Записывает в LastUpdateSceneFrameNumber значение SceneFrameNumber
2544 Записывает в PrimitiveID значение PrimitiveIndex.Index
2547 Записывает в bIsPrimitiveForceHidden значение InPrimitiveSceneProxy->IsNaniteMesh() && InPrimitiveSceneProxy->IsForceHidden()
2549 Объявляет — const FInstanceSceneDataBuffers* InstanceSceneDataBuffersPtr = LocalPrimitiveSceneInfo->GetInstanceSceneDataBuffers();
2550 Вызывает SetInstancePayloadData(InstanceSceneDataBuffersPtr)
2552 Ветка препроцессора — #if DO_CHECK
2553   Объявляет — const bool bSetPrimitiveToWorld = true;
2554   Ветка препроцессора — #else
2555     Объявляет — const bool bSetPrimitiveToWorld = !InstanceSceneDataBuffers;
2561 Если (bSetPrimitiveToWorld)
2563   Объявляет — const FMatrix LocalToWorld = InPrimitiveSceneProxy->GetLocalToWorld();
2564   Объявляет — const FDFVector3 AbsoluteOrigin(LocalToWorld.GetOrigin());
2565   Записывает в PrimitiveToWorld значение FDFMatrix::MakeToRelativeWorldMatrix(AbsoluteOrigin.High, LocalToWorld).M
```

<a id="sym-1529855"></a>

## FInstanceUploadInfo::SetInstancePayloadData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2569 · function

```
void FInstanceUploadInfo::SetInstancePayloadData(const FInstanceSceneDataBuffers * InInstanceSceneDataBuffers)
```

AST · строки 2569–2635

```
2571 Записывает в InstanceSceneDataBuffers значение InInstanceSceneDataBuffers
2572 Если (InstanceSceneDataBuffers)
2574   Объявляет — const FInstanceSceneDataBuffers::FReadView ReadView = InstanceSceneDataBuffers->GetReadView();
2575   Записывает в NumInstances значение InstanceSceneDataBuffers->GetNumInstances()
2576   Записывает в InstanceFlags значение UE::Renderer::Private::PackInstanceDataFlags(ReadView.Flags)
2577   Записывает в InstanceLightShadowUVBias значение ReadView.InstanceLightShadowUVBias
2578   Записывает в InstanceCustomData значение ReadView.InstanceCustomData
2579   Записывает в InstanceRandomID значение ReadView.InstanceRandomIDs
2580   Записывает в InstanceSkinningData значение ReadView.InstanceSkinningData
2581   Записывает в InstanceHierarchyOffset значение ReadView.InstanceHierarchyOffset
2582   Записывает в InstancePayloadExtension значение ReadView.InstancePayloadExtension
2583   Записывает в InstanceLocalBounds значение ReadView.InstanceLocalBounds
2584   Ветка препроцессора — #if WITH_EDITOR
2585     Записывает в InstanceEditorData значение ReadView.InstanceEditorData
2588 Иначе
2590   Записывает в InstanceFlags значение 0u
2591   Вызывает check(InstancePayloadDataOffset == INDEX_NONE && InstancePayloadDataStride == 0)
2594   Записывает в PrimitiveInstances значение TConstArrayView<FInstanceSceneData>()
2595   Записывает в InstanceDynamicData значение TConstArrayView<FInstanceDynamicData>()
2597   Ветка препроцессора — #if 0
2600     Объявляет — bool bHasPrecomputedVolumetricLightmap{};
2601     Объявляет — bool bOutputVelocity{};
2602     Объявляет — int32 SingleCaptureIndex{};
2604     Объявляет — FMatrix PreviousLocalToWorld;
2605     Вызывает Scene.GetPrimitiveUniformShaderParameters_RenderThread(PrimitiveSceneInfo, bHasPrecomputedVolumetricLightmap, PreviousLocalToWorld, SingleCaptureIndex, bOutputVelocity)
2606     Записывает в PrevPrimitiveToWorld значение FDFMatrix::MakeClampedToRelativeWorldMatrix(AbsoluteOrigin.High, PreviousLocalToWorld).M
2609   Записывает в InstanceLightShadowUVBias значение TConstArrayView<FVector4f>()
2610   Записывает в InstanceCustomData значение TConstArrayView<float>()
2611   Записывает в InstanceRandomID значение TConstArrayView<float>()
2612   Записывает в InstanceSkinningData значение TConstArrayView<uint32>()
2613   Записывает в InstanceHierarchyOffset значение TConstArrayView<uint32>()
2614   Записывает в InstancePayloadExtension значение TConstArrayView<FVector4f>()
2615   Записывает в NumInstances значение 1
2616   Ветка препроцессора — #if WITH_EDITOR
2617     Записывает в InstanceEditorData значение TConstArrayView<uint32>()
2621 Записывает в InstancePayloadExtensionCount значение 0
2622 Если (InstancePayloadExtension.Num() > 0)
2624   Записывает в InstancePayloadExtensionCount значение InstancePayloadExtension.Num() / NumInstances
2627 Записывает в InstanceCustomDataCount значение 0
2628 Если (InstanceCustomData.Num() > 0)
2630   Записывает в InstanceCustomDataCount значение InstanceCustomData.Num() / NumInstances
2634 Вызывает check(NumInstances > 0)
```

<a id="sym-1529856"></a>

## FInstanceUploadInfo::CalculatePayloadStrideFloat4

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2637 · function

```
uint32 FInstanceUploadInfo::CalculatePayloadStrideFloat4() const
```

AST · строки 2637–2685

```
2639 Объявляет — const bool bSupportsCompressedTransforms = FInstanceSceneShaderData::SupportsCompressedTransforms();
2640 Объявляет — int32 PayloadPosition = 0;
2642 Если (InstanceFlags & (INSTANCE_SCENE_DATA_FLAG_HAS_HIERARCHY_OFFSET | INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS | INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA))
2644   Обновляет PayloadPosition операцией += с (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS) ? 2 : 1
2647 Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA)
2649   Если (bSupportsCompressedTransforms)
2651     Обновляет PayloadPosition операцией += с 2
2653   Иначе
2655     Обновляет PayloadPosition операцией += с 3
2659 Ветка препроцессора — #if WITH_EDITOR
2660   Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA)
2662     Вызывает check(InstanceEditorData.Num() == NumInstances)
2663     Обновляет PayloadPosition операцией += с 1
2668 Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS)
2670   Вызывает check(InstanceLightShadowUVBias.Num() == NumInstances)
2671   Обновляет PayloadPosition операцией += с 1
2674 Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_PAYLOAD_EXTENSION)
2676   Вызывает check(InstancePayloadExtension.Num() / InstancePayloadExtensionCount == NumInstances)
2677   Обновляет PayloadPosition операцией += с InstancePayloadExtensionCount
2680 Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA && InstanceCustomDataCount > 0)
2682   Обновляет PayloadPosition операцией += с FMath::DivideAndRoundUp(InstanceCustomDataCount, 4)
2684 Возвращает PayloadPosition
```

<a id="sym-1529857"></a>

## FInstanceUploadInfo::WritePayloadData

Source/Runtime/Renderer/Private/GPUScene.cpp, строка 2687 · function

```
void FInstanceUploadInfo::WritePayloadData(TArrayView<FVector4f> InstancePayloadData,int32 InstanceIndex)
```

AST · строки 2687–2782

```
2689 Объявляет — const bool bSupportsCompressedTransforms = FInstanceSceneShaderData::SupportsCompressedTransforms();
2690 Объявляет — int32 PayloadPosition = 0;
2692 Если (InstanceFlags & (INSTANCE_SCENE_DATA_FLAG_HAS_HIERARCHY_OFFSET | INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS | INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA))
2694   Объявляет — const uint32 InstanceHierarchyOffsetValue = (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_HIERARCHY_OFFSET) ? InstanceHierarchyOffset[InstanceIndex] : 0;
2695   Записывает в InstancePayloadData[PayloadPosition].X значение *(const float*)&InstanceHierarchyOffsetValue
2697   Объявляет — const uint32 InstanceSkinningDataValue = (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA) ? InstanceSkinningData[InstanceIndex] : 0;
2698   Записывает в InstancePayloadData[PayloadPosition].Y значение *(const float*)&InstanceSkinningDataValue
2700   Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS)
2702     Вызывает check(InstanceLocalBounds.Num() == NumInstances)
2703     Объявляет — const FRenderBounds& InstanceLocalBoundsValue = InstanceLocalBounds[InstanceIndex];
2704     Объявляет — const FVector3f BoundsOrigin = InstanceLocalBoundsValue.GetCenter();
2705     Объявляет — const FVector3f BoundsExtent = InstanceLocalBoundsValue.GetExtent();
2707     Записывает в InstancePayloadData[PayloadPosition + 0].Z значение *(const float*)&BoundsOrigin.X
2708     Записывает в InstancePayloadData[PayloadPosition + 0].W значение *(const float*)&BoundsOrigin.Y
2710     Записывает в InstancePayloadData[PayloadPosition + 1].X значение *(const float*)&BoundsOrigin.Z
2711     Записывает в InstancePayloadData[PayloadPosition + 1].Y значение *(const float*)&BoundsExtent.X
2712     Записывает в InstancePayloadData[PayloadPosition + 1].Z значение *(const float*)&BoundsExtent.Y
2713     Записывает в InstancePayloadData[PayloadPosition + 1].W значение *(const float*)&BoundsExtent.Z
2716   Обновляет PayloadPosition операцией += с (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS) ? 2 : 1
2719 Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA)
2721   Объявляет — const FRenderTransform PrevLocalToWorld = InstanceSceneDataBuffers != nullptr ? InstanceSceneDataBuffers->GetPrevInstanceToPrimitiveRelative(InstanceIndex) : InstanceDynamicData[InstanceIndex].ComputePrevLocalToWorld(PrevPrimitiveToWorld);
2725   Если (bSupportsCompressedTransforms)
2727     Вызывает check(PayloadPosition + 1 < InstancePayloadData.Num())
2728     Объявляет — FCompressedTransform CompressedPrevLocalToWorld(PrevLocalToWorld);
2729     Записывает в InstancePayloadData[PayloadPosition + 0] значение *(const FVector4f*)&CompressedPrevLocalToWorld.Rotation[0]
2730     Записывает в InstancePayloadData[PayloadPosition + 1] значение *(const FVector3f*)&CompressedPrevLocalToWorld.Translation
2731     Обновляет PayloadPosition операцией += с 2
2733   Иначе
2736     Вызывает check(PayloadPosition + 2 < InstancePayloadData.Num())
2737     Вызывает PrevLocalToWorld.To3x4MatrixTranspose((float*)&InstancePayloadData[PayloadPosition])
2738     Обновляет PayloadPosition операцией += с 3
2742 Ветка препроцессора — #if WITH_EDITOR
2743   Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA)
2745     Вызывает check(InstanceEditorData.Num() == NumInstances)
2746     Записывает в InstancePayloadData[PayloadPosition].X значение *(const float*)&InstanceEditorData[InstanceIndex]
2747     Записывает в InstancePayloadData[PayloadPosition].Y значение 0.0f
2748     Записывает в InstancePayloadData[PayloadPosition].Z значение 0.0f
2749     Записывает в InstancePayloadData[PayloadPosition].W значение 0.0f
2750     Обновляет PayloadPosition операцией += с 1
2755 Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS)
2757   Вызывает check(InstanceLightShadowUVBias.Num() == NumInstances)
2758   Записывает в InstancePayloadData[PayloadPosition] значение InstanceLightShadowUVBias[InstanceIndex]
2759   Обновляет PayloadPosition операцией += с 1
2762 Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_PAYLOAD_EXTENSION)
2764   Вызывает check(InstancePayloadExtension.Num() / InstancePayloadExtensionCount == NumInstances)
2765   Объявляет — const int32 SrcOffset = InstanceIndex * InstancePayloadExtensionCount;
2766   Цикл — for (int32 Idx = 0; Idx < InstancePayloadExtensionCount; ++Idx)
2768     Записывает в InstancePayloadData[PayloadPosition++] значение InstancePayloadExtension[SrcOffset + Idx]
2772 Если (InstanceFlags & INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA && InstanceCustomDataCount > 0)
2774   Вызывает check((PayloadPosition + FMath::DivideAndRoundUp(InstanceCustomDataCount, 4)) <= InstancePayloadData.Num())
2775   Объявляет — const float* CustomDataGetPtr = &InstanceCustomData[(InstanceIndex * InstanceCustomDataCount)];
2776   Объявляет — float* CustomDataPutPtr = (float*)&InstancePayloadData[PayloadPosition];
2777   Цикл — for (uint32 FloatIndex = 0; FloatIndex < uint32(InstanceCustomDataCount); ++FloatIndex)
2779     Записывает в CustomDataPutPtr[FloatIndex] значение CustomDataGetPtr[FloatIndex]
```

<a id="sym-1529858"></a>

## FGPUScenePrimitiveCollector::FGPUScenePrimitiveCollector

Source/Runtime/Renderer/Private/GPUScene.h, строка 84 · function

```
FGPUScenePrimitiveCollector::FGPUScenePrimitiveCollector(FGPUSceneDynamicContext * InGPUSceneDynamicContext=nullptr)
```

AST · строки 84–86

```
84 Инициализирует — : GPUSceneDynamicContext(InGPUSceneDynamicContext)
86 Пустое тело функции.
```

<a id="sym-1529859"></a>

## FGPUScenePrimitiveCollector::Add

Source/Runtime/Renderer/Private/GPUScene.h, строка 93 · prototype

```
void FGPUScenePrimitiveCollector::Add(const FMeshBatchDynamicPrimitiveData * MeshBatchData,const FPrimitiveUniformShaderParameters & PrimitiveShaderParams,uint32 NumInstances,uint32 & OutPrimitiveIndex,uint32 & OutInstanceSceneDataOffset)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529762)

Комментарий исходника

```
Add data for a primitive with a number of instances.
May be called outside (before) a FGPUScene::Begin/EndRender block.
Note: needs to be virtual to prevent a linker error
```

<a id="sym-1529860"></a>

## FGPUScenePrimitiveCollector::Commit

Source/Runtime/Renderer/Private/GPUScene.h, строка 105 · prototype

```
void FGPUScenePrimitiveCollector::Commit()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529765)

Комментарий исходника

```
Allocates the range in GPUScene and queues the data for upload. 
After this is called no more calls to Add are allowed.
Only allowed inside a FGPUScene::Begin/EndRender block.
```

<a id="sym-1529861"></a>

## FGPUScenePrimitiveCollector::GetPrimitiveIdRange

Source/Runtime/Renderer/Private/GPUScene.h, строка 110 · function

```
const TRange<int32> & FGPUScenePrimitiveCollector::GetPrimitiveIdRange() const
```

Границы Ctags · строки 110–114

```
112 Вызывает check(bCommitted || UploadData == nullptr)
113 Возвращает PrimitiveIdRange
```

<a id="sym-1529862"></a>

## FGPUScenePrimitiveCollector::GetInstanceSceneDataOffset

Source/Runtime/Renderer/Private/GPUScene.h, строка 116 · function

```
int32 FGPUScenePrimitiveCollector::GetInstanceSceneDataOffset() const
```

AST · строки 116–121

```
118 Вызывает check(bCommitted || UploadData == nullptr)
120 Возвращает UploadData != nullptr ? UploadData->InstanceSceneDataOffset : 0
```

<a id="sym-1529863"></a>

## FGPUScenePrimitiveCollector::GetInstancePayloadDataOffset

Source/Runtime/Renderer/Private/GPUScene.h, строка 123 · function

```
int32 FGPUScenePrimitiveCollector::GetInstancePayloadDataOffset() const
```

AST · строки 123–128

```
125 Вызывает check(bCommitted || UploadData == nullptr)
127 Возвращает UploadData != nullptr ? UploadData->InstancePayloadDataOffset : 0
```

<a id="sym-1529864"></a>

## FGPUScenePrimitiveCollector::Num

Source/Runtime/Renderer/Private/GPUScene.h, строка 130 · function

```
int32 FGPUScenePrimitiveCollector::Num() const
```

AST · строки 130–130

```
130 Возвращает UploadData != nullptr ? UploadData->PrimitiveData.Num() : 0
```

<a id="sym-1529865"></a>

## FGPUScenePrimitiveCollector::NumInstances

Source/Runtime/Renderer/Private/GPUScene.h, строка 131 · function

```
int32 FGPUScenePrimitiveCollector::NumInstances() const
```

AST · строки 131–131

```
131 Возвращает UploadData != nullptr ? UploadData->TotalInstanceCount : 0
```

<a id="sym-1529866"></a>

## FGPUScenePrimitiveCollector::NumPayloadDataSlots

Source/Runtime/Renderer/Private/GPUScene.h, строка 132 · function

```
int32 FGPUScenePrimitiveCollector::NumPayloadDataSlots() const
```

AST · строки 132–132

```
132 Возвращает UploadData != nullptr ? UploadData->InstancePayloadDataFloat4Count : 0
```

<a id="sym-1529867"></a>

## FGPUScenePrimitiveCollector::GetPrimitiveShaderParameters

Source/Runtime/Renderer/Private/GPUScene.h, строка 133 · prototype

```
const FPrimitiveUniformShaderParameters * FGPUScenePrimitiveCollector::GetPrimitiveShaderParameters(int32 PrimitiveId) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529763)

<a id="sym-1529868"></a>

## FGPUScenePrimitiveCollector::CheckPrimitiveProcessed

Source/Runtime/Renderer/Private/GPUScene.h, строка 139 · prototype

```
void FGPUScenePrimitiveCollector::CheckPrimitiveProcessed(uint32 PrimitiveIndex,const FGPUScene & GPUScene) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529764)

Комментарий исходника

```
Determines if the specified primitive has been sufficiently processed and its data can be read
```

<a id="sym-1529869"></a>

## FGPUScenePrimitiveCollector::AllocateUploadData

Source/Runtime/Renderer/Private/GPUScene.h, строка 169 · prototype

```
FUploadData * FGPUScenePrimitiveCollector::AllocateUploadData()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529766)

<a id="sym-1529870"></a>

## FGPUSceneDynamicContext::FGPUSceneDynamicContext

Source/Runtime/Renderer/Private/GPUScene.h, строка 190 · function

```
FGPUSceneDynamicContext::FGPUSceneDynamicContext(FGPUScene & InGPUScene)
```

AST · строки 190–190

```
190 Инициализирует — : GPUScene(InGPUScene)
190 Пустое тело функции.
```

<a id="sym-1529871"></a>

## FGPUSceneDynamicContext::~FGPUSceneDynamicContext

Source/Runtime/Renderer/Private/GPUScene.h, строка 191 · prototype

```
FGPUSceneDynamicContext::~FGPUSceneDynamicContext()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529835)

<a id="sym-1529872"></a>

## FGPUSceneDynamicContext::Release

Source/Runtime/Renderer/Private/GPUScene.h, строка 193 · prototype

```
void FGPUSceneDynamicContext::Release()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529836)

<a id="sym-1529873"></a>

## FGPUSceneDynamicContext::AllocateDynamicPrimitiveData

Source/Runtime/Renderer/Private/GPUScene.h, строка 199 · prototype

```
FGPUScenePrimitiveCollector::FUploadData * FGPUSceneDynamicContext::AllocateDynamicPrimitiveData()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529837)

<a id="sym-1529874"></a>

## FGPUSceneInstanceRange::FGPUSceneInstanceRange

Source/Runtime/Renderer/Private/GPUScene.h, строка 207 · function

```
FGPUSceneInstanceRange::FGPUSceneInstanceRange(FPersistentPrimitiveIndex InPrimitive,uint32 InInstanceSceneDataOffset,uint32 InNumInstanceSceneDataEntries)
```

AST · строки 207–211

```
208 Инициализирует — : Primitive(InPrimitive) , InstanceSceneDataOffset(InInstanceSceneDataOffset) , NumInstanceSceneDataEntries(InNumInstanceSceneDataEntries)
211 Пустое тело функции.
```

<a id="sym-1529875"></a>

## FGPUScene::FGPUScene

Source/Runtime/Renderer/Private/GPUScene.h, строка 221 · prototype

```
FGPUScene::FGPUScene(FScene & InScene)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529777)

<a id="sym-1529876"></a>

## FGPUScene::~FGPUScene

Source/Runtime/Renderer/Private/GPUScene.h, строка 222 · prototype

```
FGPUScene::~FGPUScene()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529779)

<a id="sym-1529877"></a>

## FGPUScene::SetEnabled

Source/Runtime/Renderer/Private/GPUScene.h, строка 226 · prototype

```
void FGPUScene::SetEnabled(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529776)

<a id="sym-1529878"></a>

## FGPUScene::IsEnabled

Source/Runtime/Renderer/Private/GPUScene.h, строка 227 · function

```
bool FGPUScene::IsEnabled() const
```

AST · строки 227–227

```
227 Возвращает bIsEnabled
```

<a id="sym-1529879"></a>

## FGPUScene::BeginRender

Source/Runtime/Renderer/Private/GPUScene.h, строка 233 · prototype

```
void FGPUScene::BeginRender(FRDGBuilder & GraphBuilder,FGPUSceneDynamicContext & GPUSceneDynamicContext)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529780)

Комментарий исходника

```
Call at start of rendering (but after scene primitives are updated) to let GPU-Scene record scene primitive count 
and prepare for dynamic primitive allocations.
Scene may be NULL which means there are zero scene primitives (but there may be dynamic ones added later).
```

<a id="sym-1529880"></a>

## FGPUScene::IsRendering

Source/Runtime/Renderer/Private/GPUScene.h, строка 234 · function

```
bool FGPUScene::IsRendering() const
```

AST · строки 234–234

```
234 Возвращает bInBeginEndBlock
```

<a id="sym-1529881"></a>

## FGPUScene::EndRender

Source/Runtime/Renderer/Private/GPUScene.h, строка 235 · prototype

```
void FGPUScene::EndRender()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529781)

<a id="sym-1529882"></a>

## FGPUScene::GetShaderPlatform

Source/Runtime/Renderer/Private/GPUScene.h, строка 237 · function

```
EShaderPlatform FGPUScene::GetShaderPlatform() const
```

AST · строки 237–237

```
237 Возвращает ShaderPlatform
```

<a id="sym-1529883"></a>

## FGPUScene::AllocateInstanceSceneDataSlots

Source/Runtime/Renderer/Private/GPUScene.h, строка 244 · prototype

```
int32 FGPUScene::AllocateInstanceSceneDataSlots(FPersistentPrimitiveIndex PersistentPrimitiveIndex,int32 NumInstanceSceneDataEntries)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529811)

Комментарий исходника

```
Allocates a range of space in the instance scene data buffer for the required number of instances, 
returns the offset to the first instance or INDEX_NONE if either the allocation failed or NumInstanceSceneDataEntries was zero.
Marks the instances as requiring update (actual update is handled later).
```

<a id="sym-1529884"></a>

## FGPUScene::FreeInstanceSceneDataSlots

Source/Runtime/Renderer/Private/GPUScene.h, строка 249 · prototype

```
void FGPUScene::FreeInstanceSceneDataSlots(int32 InstanceSceneDataOffset,int32 NumInstanceSceneDataEntries)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529812)

Комментарий исходника

```
Free the instance data slots for reuse.
```

<a id="sym-1529885"></a>

## FGPUScene::AllocateInstancePayloadDataSlots

Source/Runtime/Renderer/Private/GPUScene.h, строка 251 · prototype

```
int32 FGPUScene::AllocateInstancePayloadDataSlots(int32 NumInstancePayloadFloat4Entries)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529813)

<a id="sym-1529886"></a>

## FGPUScene::FreeInstancePayloadDataSlots

Source/Runtime/Renderer/Private/GPUScene.h, строка 252 · prototype

```
void FGPUScene::FreeInstancePayloadDataSlots(int32 InstancePayloadDataOffset,int32 NumInstancePayloadFloat4Entries)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529814)

<a id="sym-1529887"></a>

## FGPUScene::UploadDynamicPrimitiveShaderDataForView

Source/Runtime/Renderer/Private/GPUScene.h, строка 257 · prototype

```
void FGPUScene::UploadDynamicPrimitiveShaderDataForView(FRDGBuilder & GraphBuilder,FViewInfo & View,bool bRayTracing=false,UE::Renderer::Private::IShadowInvalidatingInstances * ShadowInvalidatingInstances=nullptr)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529809)

Комментарий исходника

```
Upload primitives from View.DynamicPrimitiveCollector.
```

<a id="sym-1529888"></a>

## FGPUScene::FillSceneUniformBuffer

Source/Runtime/Renderer/Private/GPUScene.h, строка 262 · prototype

```
bool FGPUScene::FillSceneUniformBuffer(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUB) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529805)

Комментарий исходника

```
Modifies the GPUScene specific scene UB parameters to the current versions. Returns true if any of the parameters changed.
```

<a id="sym-1529889"></a>

## FGPUScene::Update

Source/Runtime/Renderer/Private/GPUScene.h, строка 267 · prototype

```
void FGPUScene::Update(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,const FUpdateFromComputeCommands & UpdatesFromCompute,const UE::Tasks::FTask & UpdateTaskPrerequisites,FSceneExtensionsUpdaters & SceneExtensionsUpdaters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529808)

Комментарий исходника

```
Pull all pending updates from Scene and upload primitive & instance data.
```

<a id="sym-1529890"></a>

## FGPUScene::AddPrimitiveToUpdate

Source/Runtime/Renderer/Private/GPUScene.h, строка 273 · prototype

```
void FGPUScene::AddPrimitiveToUpdate(FPersistentPrimitiveIndex PersistentPrimitiveIndex,EPrimitiveDirtyState DirtyState=EPrimitiveDirtyState::ChangedAll)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529807)

Комментарий исходника

```
Queue the given primitive for upload to GPU at next call to Update.
May be called multiple times, dirty-flags are cumulative.
```

<a id="sym-1529891"></a>

## FGPUScene::GetPrimitiveDirtyState

Source/Runtime/Renderer/Private/GPUScene.h, строка 275 · function

```
EPrimitiveDirtyState FGPUScene::GetPrimitiveDirtyState(FPersistentPrimitiveIndex PersistentPrimitiveIndex) const
```

AST · строки 275–282

```
277 Если (!PrimitiveDirtyState.IsValidIndex(PersistentPrimitiveIndex.Index))
279   Возвращает EPrimitiveDirtyState::None
281 Возвращает PrimitiveDirtyState[PersistentPrimitiveIndex.Index]
```

<a id="sym-1529892"></a>

## FGPUScene::GetSceneFrameNumber

Source/Runtime/Renderer/Private/GPUScene.h, строка 284 · function

```
uint32 FGPUScene::GetSceneFrameNumber() const
```

AST · строки 284–284

```
284 Возвращает SceneFrameNumber
```

<a id="sym-1529893"></a>

## FGPUScene::GetNumInstances

Source/Runtime/Renderer/Private/GPUScene.h, строка 286 · function

```
int32 FGPUScene::GetNumInstances() const
```

Возвращает результат InstanceSceneDataAllocator.GetMaxSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает InstanceSceneDataAllocator.GetMaxSize()
```

<a id="sym-1529894"></a>

## FGPUScene::GetNumPrimitives

Source/Runtime/Renderer/Private/GPUScene.h, строка 287 · function

```
int32 FGPUScene::GetNumPrimitives() const
```

AST · строки 287–287

```
287 Возвращает DynamicPrimitivesOffset
```

<a id="sym-1529895"></a>

## FGPUScene::GetMaxLightId

Source/Runtime/Renderer/Private/GPUScene.h, строка 288 · function

```
int32 FGPUScene::GetMaxLightId() const
```

AST · строки 288–288

```
288 Возвращает NumGPULights
```

<a id="sym-1529896"></a>

## FGPUScene::GetNumLightmapDataItems

Source/Runtime/Renderer/Private/GPUScene.h, строка 289 · function

```
int32 FGPUScene::GetNumLightmapDataItems() const
```

Возвращает результат LightmapDataAllocator.GetMaxSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает LightmapDataAllocator.GetMaxSize()
```

<a id="sym-1529897"></a>

## FGPUScene::GetCurrentDynamicContext

Source/Runtime/Renderer/Private/GPUScene.h, строка 290 · function

```
FGPUSceneDynamicContext * FGPUScene::GetCurrentDynamicContext() const
```

AST · строки 290–290

```
290 Возвращает CurrentDynamicContext
```

<a id="sym-1529898"></a>

## FGPUScene::GetInstanceIdUpperBoundGPU

Source/Runtime/Renderer/Private/GPUScene.h, строка 295 · prototype

```
uint32 FGPUScene::GetInstanceIdUpperBoundGPU() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529815)

Комментарий исходника

```
Returns the highest instance ID that is represented in the GPU scene (which may be lower than the host allocated IDs due to various limits)
Never larger than MAX_INSTANCE_ID, see Engine\Shaders\Shared\SceneDefinitions.h
```

<a id="sym-1529899"></a>

## FGPUScene::GetInstanceSceneDataAllocator

Source/Runtime/Renderer/Private/GPUScene.h, строка 297 · function

```
const FSpanAllocator & FGPUScene::GetInstanceSceneDataAllocator() const
```

Границы Ctags · строки 297–297

```
297 Возвращает InstanceSceneDataAllocator
```

<a id="sym-1529900"></a>

## FGPUScene::GetShaderParameters

Source/Runtime/Renderer/Private/GPUScene.h, строка 302 · prototype

```
FGPUSceneResourceParameters FGPUScene::GetShaderParameters(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529806)

Комментарий исходника

```
Return the GPU scene resource
```

<a id="sym-1529901"></a>

## FGPUScene::DebugRender

Source/Runtime/Renderer/Private/GPUScene.h, строка 308 · prototype

```
void FGPUScene::DebugRender(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniformBuffer,FViewInfo & View)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529821)

Комментарий исходника

```
Draw GPU-Scene debug info, such as bounding boxes. Call once per view at some point in the frame after GPU scene has been updated fully.
What is drawn is controlled by the CVar: r.GPUScene.DebugMode. Enabling this cvar causes ShaderDraw to be being active (if supported).
```

<a id="sym-1529902"></a>

## FGPUScene::ConsolidateInstanceDataAllocations

Source/Runtime/Renderer/Private/GPUScene.h, строка 313 · prototype

```
void FGPUScene::ConsolidateInstanceDataAllocations()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529822)

Комментарий исходника

```
Manually trigger an allocator consolidate (will otherwise be done when an item is allocated).
```

<a id="sym-1529903"></a>

## FGPUScene::ExecuteDeferredGPUWritePass

Source/Runtime/Renderer/Private/GPUScene.h, строка 318 · prototype

```
bool FGPUScene::ExecuteDeferredGPUWritePass(FRDGBuilder & GraphBuilder,TArray<FViewInfo> & Views,EGPUSceneGPUWritePass Pass)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529824)

Комментарий исходника

```
Executes GPUScene writes that were deferred until a later point in scene rendering
```

<a id="sym-1529904"></a>

## FGPUScene::HasPendingGPUWrite

Source/Runtime/Renderer/Private/GPUScene.h, строка 321 · prototype

```
bool FGPUScene::HasPendingGPUWrite(uint32 PrimitiveId) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529826)

Комментарий исходника

```
Returns whether or not a GPU Write is pending for the specified primitive
```

<a id="sym-1529905"></a>

## FGPUScene::OnPreSceneUpdate

Source/Runtime/Renderer/Private/GPUScene.h, строка 326 · prototype

```
void FGPUScene::OnPreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ScenePreUpdateData)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529828)

Комментарий исходника

```
Called by FScene::UpdateAllPrimimitiveSceneInfos before the scene is udated.
```

<a id="sym-1529906"></a>

## FGPUScene::OnPostSceneUpdate

Source/Runtime/Renderer/Private/GPUScene.h, строка 331 · prototype

```
void FGPUScene::OnPostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ScenePostUpdateData)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529830)

Комментарий исходника

```
Called by FScene::UpdateAllPrimimitiveSceneInfos after the scene is udated.
```

<a id="sym-1529907"></a>

## FGPUScene::OnPostLightSceneInfoUpdate

Source/Runtime/Renderer/Private/GPUScene.h, строка 335 · prototype

```
void FGPUScene::OnPostLightSceneInfoUpdate(FRDGBuilder & OnPostLightSceneInfoUpdate,const FLightSceneChangeSet & LightsPostUpdateData)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529831)

<a id="sym-1529908"></a>

## FGPUScene::GetScene

Source/Runtime/Renderer/Private/GPUScene.h, строка 359 · function

```
const FScene & FGPUScene::GetScene() const
```

Границы Ctags · строки 359–359

```
359 Возвращает Scene
```

<a id="sym-1529909"></a>

## FGPUScene::GetAllocatedSize

Source/Runtime/Renderer/Private/GPUScene.h, строка 361 · prototype

```
SIZE_T FGPUScene::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529832)

<a id="sym-1529910"></a>

## FGPUScene::GetShaderParametersRHI

Source/Runtime/Renderer/Private/GPUScene.h, строка 363 · prototype

```
FGPUSceneResourceParametersRHI FGPUScene::GetShaderParametersRHI() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529833)

<a id="sym-1529911"></a>

## FGPUScene::GetWriteParameters

Source/Runtime/Renderer/Private/GPUScene.h, строка 369 · prototype

```
TRDGUniformBufferRef<FGPUSceneWriterUniformParameters> FGPUScene::GetWriteParameters(FRDGBuilder & GraphBuilder,FGPUSceneWriterParameters * LegacyParameters=nullptr,bool bSkipBarriers=true)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529838)

Комментарий исходника

```
Fills in the FGPUSceneWriterParameters to use for read/write access to the GPU Scene.
```

<a id="sym-1529912"></a>

## FGPUScene::GetInstanceDataTileSizeLog2

Source/Runtime/Renderer/Private/GPUScene.h, строка 377 · function

```
uint32 FGPUScene::GetInstanceDataTileSizeLog2() const
```

AST · строки 377–377

```
377 Возвращает InstanceDataTileSizeLog2
```

<a id="sym-1529913"></a>

## FGPUScene::GetInstanceDataTileSize

Source/Runtime/Renderer/Private/GPUScene.h, строка 378 · function

```
uint32 FGPUScene::GetInstanceDataTileSize() const
```

AST · строки 378–378

```
378 Возвращает 1u << InstanceDataTileSizeLog2
```

<a id="sym-1529914"></a>

## FGPUScene::GetInstanceDataTileSizeMask

Source/Runtime/Renderer/Private/GPUScene.h, строка 379 · prototype

```
uint32 FGPUScene::GetInstanceDataTileSizeMask() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529839)

<a id="sym-1529915"></a>

## FGPUScene::GetInstanceDataTileStride

Source/Runtime/Renderer/Private/GPUScene.h, строка 380 · prototype

```
uint32 FGPUScene::GetInstanceDataTileStride() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529840)

<a id="sym-1529916"></a>

## FGPUScene::GetCommonParameters

Source/Runtime/Renderer/Private/GPUScene.h, строка 394 · prototype

```
FGPUSceneCommonParameters FGPUScene::GetCommonParameters() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529834)

<a id="sym-1529917"></a>

## FGPUScene::FRegisteredBuffers::IsValid

Source/Runtime/Renderer/Private/GPUScene.h, строка 403 · function

```
bool FGPUScene::FRegisteredBuffers::IsValid() const
```

Результат определяет оператор != для левого операнда PrimitiveBuffer и правого операнда nullptr.

AST · строки 403–403

```
403 Возвращает PrimitiveBuffer != nullptr
```

<a id="sym-1529918"></a>

## FGPUScene::ResizeDirtyState

Source/Runtime/Renderer/Private/GPUScene.h, строка 417 · function

```
void FGPUScene::ResizeDirtyState(int32 NewSizeIn)
```

AST · строки 417–425

```
419 Если (IsEnabled() && NewSizeIn > PrimitiveDirtyState.Num())
421   Объявляет — const int32 NewSize = Align(NewSizeIn, 64);
422   Операция — static_assert(static_cast<uint32>(EPrimitiveDirtyState::None) == 0U, "Using AddZeroed to ensure efficent add, requires None == 0");
423   Вызывает PrimitiveDirtyState.AddZeroed(NewSize - PrimitiveDirtyState.Num())
```

<a id="sym-1529919"></a>

## FGPUScene::CommitPrimitiveCollector

Source/Runtime/Renderer/Private/GPUScene.h, строка 450 · prototype

```
TRange<int32> FGPUScene::CommitPrimitiveCollector(FGPUScenePrimitiveCollector & PrimitiveCollector)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529823)

<a id="sym-1529920"></a>

## FGPUScene::UpdateBufferAllocations

Source/Runtime/Renderer/Private/GPUScene.h, строка 473 · prototype

```
FRegisteredBuffers FGPUScene::UpdateBufferAllocations(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529787)

<a id="sym-1529921"></a>

## FGPUScene::RegisterBuffers

Source/Runtime/Renderer/Private/GPUScene.h, строка 478 · prototype

```
FRegisteredBuffers FGPUScene::RegisterBuffers(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529789)

Комментарий исходника

```
Register the external buffers with the graphbuilder.
```

<a id="sym-1529922"></a>

## FGPUScene::UploadGeneral

Source/Runtime/Renderer/Private/GPUScene.h, строка 485 · prototype

```
void FGPUScene::UploadGeneral(FRDGBuilder & GraphBuilder,const FRegisteredBuffers & BufferState,FRDGExternalAccessQueue * ExternalAccessQueue,const FUploadDataSourceAdapter & UploadDataSourceAdapter,const UE::Tasks::FTask & PrerequisiteTask)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529793)

Комментарий исходника

```
Generalized upload that uses an adapter to abstract the data souce. Enables uploading scene primitives & dynamic primitives using a single path.
@parameter Scene may be null, as it is only needed for the Nanite material table update (which is coupled to the Scene at the moment).
```

<a id="sym-1529923"></a>

## FGPUScene::UpdateGPULights

Source/Runtime/Renderer/Private/GPUScene.h, строка 490 · prototype

```
void FGPUScene::UpdateGPULights(FRDGBuilder & GraphBuilder,const UE::Tasks::FTask & PrerequisiteTask,const FLightSceneChangeSet & LightsPostUpdateData)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529782)

Комментарий исходника

```
Upload scene light data to gpu
```

<a id="sym-1529924"></a>

## FGPUScene::InitLightData

Source/Runtime/Renderer/Private/GPUScene.h, строка 492 · prototype

```
void FGPUScene::InitLightData(const FLightSceneInfoCompact & LightInfoCompact,bool bAllowStaticLighting,uint32 LightShaderParameterFlags,FLightSceneData & DataOut)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529785)

<a id="sym-1529925"></a>

## FGPUScene::UploadDynamicPrimitiveShaderDataForViewInternal

Source/Runtime/Renderer/Private/GPUScene.h, строка 494 · prototype

```
void FGPUScene::UploadDynamicPrimitiveShaderDataForViewInternal(FRDGBuilder & GraphBuilder,FViewInfo & View,bool bRayTracing,UE::Renderer::Private::IShadowInvalidatingInstances * ShadowInvalidatingInstances)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529804)

<a id="sym-1529926"></a>

## FGPUScene::UpdateInternal

Source/Runtime/Renderer/Private/GPUScene.h, строка 496 · prototype

```
void FGPUScene::UpdateInternal(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,const UE::Tasks::FTask & UpdateTaskPrerequisites,const FUpdateFromComputeCommands & UpdatesFromCompute,FSceneExtensionsUpdaters & SceneExtensionsUpdaters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529786)

<a id="sym-1529927"></a>

## FGPUScene::AddUpdatePrimitiveIdsPass

Source/Runtime/Renderer/Private/GPUScene.h, строка 498 · prototype

```
void FGPUScene::AddUpdatePrimitiveIdsPass(FRDGBuilder & GraphBuilder,FInstanceGPULoadBalancer & IdOnlyUpdateItems)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529845)

<a id="sym-1529928"></a>

## FGPUScene::AddClearInstancesPass

Source/Runtime/Renderer/Private/GPUScene.h, строка 500 · prototype

```
void FGPUScene::AddClearInstancesPass(FRDGBuilder & GraphBuilder,FInstanceCullingOcclusionQueryRenderer * OcclusionQueryRenderer=nullptr)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529850)

<a id="sym-1529929"></a>

## FGPUSceneScopeBeginEndHelper::FGPUSceneScopeBeginEndHelper

Source/Runtime/Renderer/Private/GPUScene.h, строка 519 · function

```
FGPUSceneScopeBeginEndHelper::FGPUSceneScopeBeginEndHelper(FRDGBuilder & GraphBuilder,FGPUScene & InGPUScene,FGPUSceneDynamicContext & GPUSceneDynamicContext)
```

AST · строки 519–523

```
519 Инициализирует — : GPUScene(InGPUScene)
522 Вызывает GPUScene.BeginRender(GraphBuilder, GPUSceneDynamicContext)
```

<a id="sym-1529930"></a>

## FGPUSceneScopeBeginEndHelper::~FGPUSceneScopeBeginEndHelper

Source/Runtime/Renderer/Private/GPUScene.h, строка 525 · function

```
FGPUSceneScopeBeginEndHelper::~FGPUSceneScopeBeginEndHelper()
```

Передаёт управление GPUScene.EndRender без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 525–528

```
527 Вызывает GPUScene.EndRender()
```

<a id="sym-1529931"></a>

## FGPUSceneScopeBeginEndHelper::FGPUSceneScopeBeginEndHelper

Source/Runtime/Renderer/Private/GPUScene.h, строка 531 · prototype

```
FGPUSceneScopeBeginEndHelper::FGPUSceneScopeBeginEndHelper()
```

Явное объявление · строки 531–531

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1529932"></a>

## FGPUSceneScopeBeginEndHelper::FGPUSceneScopeBeginEndHelper

Source/Runtime/Renderer/Private/GPUScene.h, строка 532 · prototype

```
FGPUSceneScopeBeginEndHelper::FGPUSceneScopeBeginEndHelper(const FGPUSceneScopeBeginEndHelper &)
```

Явное объявление · строки 532–532

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1529933"></a>

## FBatchedPrimitiveShaderData::FBatchedPrimitiveShaderData

Source/Runtime/Renderer/Private/GPUScene.h, строка 542 · function

```
FBatchedPrimitiveShaderData::FBatchedPrimitiveShaderData()
```

AST · строки 542–546

```
543 Инициализирует — : Data(InPlace, NoInit)
545 Вызывает Setup(GetIdentityPrimitiveParameters())
```

<a id="sym-1529934"></a>

## FBatchedPrimitiveShaderData::FBatchedPrimitiveShaderData

Source/Runtime/Renderer/Private/GPUScene.h, строка 548 · function

```
FBatchedPrimitiveShaderData::FBatchedPrimitiveShaderData(const FPrimitiveUniformShaderParameters & PrimitiveUniformShaderParameters)
```

AST · строки 548–552

```
549 Инициализирует — : Data(InPlace, NoInit)
551 Вызывает Setup(PrimitiveUniformShaderParameters)
```

<a id="sym-1529935"></a>

## FBatchedPrimitiveShaderData::FBatchedPrimitiveShaderData

Source/Runtime/Renderer/Private/GPUScene.h, строка 554 · prototype

```
FBatchedPrimitiveShaderData::FBatchedPrimitiveShaderData(const FPrimitiveSceneProxy * Proxy)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529846)

<a id="sym-1529936"></a>

## FBatchedPrimitiveShaderData::Emplace

Source/Runtime/Renderer/Private/GPUScene.h, строка 556 · prototype

```
void FBatchedPrimitiveShaderData::Emplace(FBatchedPrimitiveShaderData * Dest,const FPrimitiveUniformShaderParameters & ShaderParams)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529847)

<a id="sym-1529937"></a>

## FBatchedPrimitiveShaderData::Emplace

Source/Runtime/Renderer/Private/GPUScene.h, строка 557 · prototype

```
void FBatchedPrimitiveShaderData::Emplace(FBatchedPrimitiveShaderData * Dest,const FPrimitiveSceneProxy * Proxy)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529848)

<a id="sym-1529938"></a>

## FBatchedPrimitiveShaderData::Setup

Source/Runtime/Renderer/Private/GPUScene.h, строка 560 · prototype

```
void FBatchedPrimitiveShaderData::Setup(const FPrimitiveUniformShaderParameters & PrimitiveUniformShaderParameters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529849)

<a id="sym-1529939"></a>

## FInstanceUploadInfo::SetPrimitiveData

Source/Runtime/Renderer/Private/GPUScene.h, строка 601 · prototype

```
void FInstanceUploadInfo::SetPrimitiveData(FPrimitiveSceneProxy * InPrimitiveSceneProxy,const FPersistentPrimitiveIndex & PrimitiveIndex,uint32 SceneFrameNumber)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529854)

<a id="sym-1529940"></a>

## FInstanceUploadInfo::SetInstancePayloadData

Source/Runtime/Renderer/Private/GPUScene.h, строка 602 · prototype

```
void FInstanceUploadInfo::SetInstancePayloadData(const FInstanceSceneDataBuffers * InInstanceSceneDataBuffers)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529855)

<a id="sym-1529941"></a>

## FInstanceUploadInfo::WritePayloadData

Source/Runtime/Renderer/Private/GPUScene.h, строка 603 · prototype

```
void FInstanceUploadInfo::WritePayloadData(TArrayView<FVector4f> InstancePayloadData,int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529857)

<a id="sym-1529942"></a>

## FInstanceUploadInfo::CalculatePayloadStrideFloat4

Source/Runtime/Renderer/Private/GPUScene.h, строка 604 · prototype

```
uint32 FInstanceUploadInfo::CalculatePayloadStrideFloat4() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529856)

<a id="sym-1529943"></a>

## FGPUWorkGroupLoadBalancer::GetParametersAsync

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.cpp, строка 6 · function

```
void FGPUWorkGroupLoadBalancer::GetParametersAsync(FRDGBuilder & GraphBuilder,FShaderParameters & OutShaderParameters)
```

AST · строки 6–20

```
8 Объявляет — FRDGBufferRef WorkGroupInfosRDG = CreateStructuredBuffer(GraphBuilder, TEXT("GPUWorkGroupLoadBalancer.WorkGroupInfos"), [this]() -> auto& { return WorkGroupInfos; });
12 Объявляет — FRDGBufferRef ItemsRDG = CreateStructuredBuffer(GraphBuilder, TEXT("GPUWorkGroupLoadBalancer.Items"), [this]() -> auto& { return Items; });
16 Записывает в OutShaderParameters.WorkGroupInfoBuffer значение GraphBuilder.CreateSRV(WorkGroupInfosRDG)
17 Записывает в OutShaderParameters.ItemBuffer значение GraphBuilder.CreateSRV(ItemsRDG)
18 Записывает в OutShaderParameters.NumWorkGroupInfos значение ~0u
19 Записывает в OutShaderParameters.NumItems значение ~0u
```

<a id="sym-1529944"></a>

## FGPUWorkGroupLoadBalancer::GetParametersAsync::__anon0e00200d0102

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.cpp, строка 9 · function

```
auto & FGPUWorkGroupLoadBalancer::GetParametersAsync::__anon0e00200d0102()
```

Лямбда AST · строки 9–11

```
8 Захват лямбды — [this]
10 Возвращает WorkGroupInfos
```

<a id="sym-1529945"></a>

## FGPUWorkGroupLoadBalancer::GetParametersAsync::__anon0e00200d0202

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.cpp, строка 13 · function

```
auto & FGPUWorkGroupLoadBalancer::GetParametersAsync::__anon0e00200d0202()
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — [this]
14 Возвращает Items
```

<a id="sym-1529946"></a>

## FGPUWorkGroupLoadBalancer::FinalizeParametersAsync

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.cpp, строка 22 · function

```
void FGPUWorkGroupLoadBalancer::FinalizeParametersAsync(FShaderParameters & OutShaderParameters)
```

AST · строки 22–27

```
24 Вызывает check(CurrentWorkGroupNumItems == 0)
25 Записывает в OutShaderParameters.NumWorkGroupInfos значение WorkGroupInfos.Num()
26 Записывает в OutShaderParameters.NumItems значение Items.Num()
```

<a id="sym-1529947"></a>

## FGPUWorkGroupLoadBalancer::GetWrappedCsGroupCount

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.cpp, строка 29 · function

```
FIntVector FGPUWorkGroupLoadBalancer::GetWrappedCsGroupCount() const
```

AST · строки 29–32

```
31 Возвращает FComputeShaderUtils::GetGroupCountWrapped(WorkGroupInfos.Num())
```

<a id="sym-1529948"></a>

## FGPUWorkGroupLoadBalancer::SetShaderDefines

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.cpp, строка 34 · function

```
void FGPUWorkGroupLoadBalancer::SetShaderDefines(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 34–42

```
36 Вызывает OutEnvironment.SetDefine(TEXT("WGLB_ENABLE"), 1)
37 Вызывает OutEnvironment.SetDefine(TEXT("WGLB_NUM_THREADS_PER_GROUP"), ThreadGroupSize)
38 Вызывает OutEnvironment.SetDefine(TEXT("WGLB_NUM_ITEM_BITS"), NumItemBits)
39 Вызывает OutEnvironment.SetDefine(TEXT("WGLB_NUM_ITEM_MASK"), NumItemMask)
40 Вызывает OutEnvironment.SetDefine(TEXT("WGLB_PREFIX_BITS"), PrefixBits)
41 Вызывает OutEnvironment.SetDefine(TEXT("WGLB_PREFIX_BIT_MASK"), PrefixBitMask)
```

<a id="sym-1529949"></a>

## FGPUWorkGroupLoadBalancer::PackWorkGroupInfo

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 38 · function

```
FWorkGroupInfo FGPUWorkGroupLoadBalancer::PackWorkGroupInfo(uint32 FirstItem,uint32 NumItems,uint32 Payload,uint32 CarryOverStartOffset,uint64 WorkGroupWorkBoundary)
```

AST · строки 38–45

```
40 Вызывает checkSlow(NumItems > 0)
41 Вызывает checkSlow(NumItems - 1 < (1U << NumItemBits))
42 Вызывает checkSlow(FirstItem < (1U << (32U - NumItemBits)))
44 Возвращает FWorkGroupInfo{ { uint32(WorkGroupWorkBoundary), uint32(WorkGroupWorkBoundary >> 32u) }, FirstItem, NumItems, CarryOverStartOffset, Payload }
```

<a id="sym-1529950"></a>

## FGPUWorkGroupLoadBalancer::PackItem

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 56 · function

```
FPackedItem FGPUWorkGroupLoadBalancer::PackItem(bool bHasCarryOver,uint32 NumChildren,uint32 Payload,uint32 BatchPrefixSum)
```

AST · строки 56–69

```
58 Вызывает checkSlow(NumChildren > 0)
59 Вызывает checkSlow(NumChildren - 1 < (1U << NumItemBits))
61 Вызывает checkSlow(BatchPrefixSum < (1U << PrefixBits))
63 Вызывает checkSlow(Payload < (1U << PayLoadBits))
64 Объявляет — uint32 Packed = (bHasCarryOver ? 1u : 0u) | ((NumChildren - 1u) << 1u) | (BatchPrefixSum << (1u + NumItemBits)) | (Payload << (1u + NumItemBits + PrefixBits));
68 Возвращает FPackedItem { Packed }
```

<a id="sym-1529951"></a>

## FGPUWorkGroupLoadBalancer::SHADER_PARAMETER_RDG_BUFFER_SRV

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 72 · function

```
FShaderParameters, FGPUWorkGroupLoadBalancer::SHADER_PARAMETER_RDG_BUFFER_SRV(StructuredBuffer<FWorkGroupInfo>,WorkGroupInfoBuffer)
```

Границы Ctags · строки 72–82

```
80 Вызывает WorkGroupInfos.Empty(NumBatches)
81 Вызывает Items.Empty(NumItems)
```

<a id="sym-1529952"></a>

## FGPUWorkGroupLoadBalancer::Add

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 88 · function

```
void FGPUWorkGroupLoadBalancer::Add(PayloadGeneratorType & PayloadGenerator,uint32 NumChildren)
```

AST · строки 88–118

```
90 Объявляет — uint32 NumAdded = 0u;
91 Цикл с условием — while (NumAdded < NumChildren)
93   Объявляет — uint32 MaxChildrenThisBatch = ThreadGroupSize - CurrentWorkGroupPrefixSum;
95   Если (MaxChildrenThisBatch > 0)
97     Объявляет — const uint32 NumChildrenThisItem = FMath::Min(MaxChildrenThisBatch, NumChildren - NumAdded);
99     Вызывает Items.Add(PackItem(NumAdded != 0u, NumChildrenThisItem, PayloadGenerator.GetItemPayload(), CurrentWorkGroupPrefixSum))
100     Обновляет CurrentWorkGroupNumItems операцией += с 1U
101     Обновляет NumAdded операцией += с NumChildrenThisItem
102     Обновляет CurrentWorkGroupPrefixSum операцией += с NumChildrenThisItem
103     Обновляет CurrentWorkGroupWorkBoundary операцией |= с 1ull << (CurrentWorkGroupPrefixSum - 1u)
107   Если (MaxChildrenThisBatch <= 0U || CurrentWorkGroupPrefixSum >= ThreadGroupSize)
109     Вызывает WorkGroupInfos.Add(PackWorkGroupInfo(CurrentWorkGroupFirstItem, CurrentWorkGroupNumItems, PayloadGenerator.GetWorkGroupPayload(), CurrentWorkGroupCarryOver, CurrentWorkGroupWorkBoundary))
110     Записывает в CurrentWorkGroupFirstItem значение uint32(Items.Num())
111     Записывает в CurrentWorkGroupPrefixSum значение 0u
112     Записывает в CurrentWorkGroupNumItems значение 0U
113     Записывает в CurrentWorkGroupCarryOver значение NumAdded
114     Записывает в CurrentWorkGroupWorkBoundary значение 0ull
117 Обновляет TotalChildren операцией += с NumAdded
```

<a id="sym-1529953"></a>

## FGPUWorkGroupLoadBalancer::IsEmpty

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 120 · function

```
bool FGPUWorkGroupLoadBalancer::IsEmpty() const
```

Возвращает результат Items.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Items.IsEmpty()
```

<a id="sym-1529954"></a>

## FGPUWorkGroupLoadBalancer::FinalizeBatches

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 129 · function

```
void FGPUWorkGroupLoadBalancer::FinalizeBatches(PayloadGeneratorType & PayloadGenerator)
```

AST · строки 129–136

```
131 Если (CurrentWorkGroupNumItems != 0)
133   Вызывает WorkGroupInfos.Add(PackWorkGroupInfo(CurrentWorkGroupFirstItem, CurrentWorkGroupNumItems, PayloadGenerator.GetWorkGroupPayload(), CurrentWorkGroupCarryOver, CurrentWorkGroupWorkBoundary))
134   Записывает в CurrentWorkGroupNumItems значение 0
```

<a id="sym-1529955"></a>

## FGPUWorkGroupLoadBalancer::GetParametersAsync

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 138 · prototype

```
void FGPUWorkGroupLoadBalancer::GetParametersAsync(FRDGBuilder & GraphBuilder,FShaderParameters & OutShaderParameters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529943)

<a id="sym-1529956"></a>

## FGPUWorkGroupLoadBalancer::FinalizeParametersAsync

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 140 · prototype

```
void FGPUWorkGroupLoadBalancer::FinalizeParametersAsync(FShaderParameters & OutShaderParameters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529946)

<a id="sym-1529957"></a>

## FGPUWorkGroupLoadBalancer::GetWrappedCsGroupCount

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 146 · prototype

```
FIntVector FGPUWorkGroupLoadBalancer::GetWrappedCsGroupCount() const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529947)

Комментарий исходника

```
Returns a 3D group count that is large enough to generate one group per batch using FComputeShaderUtils::GetGroupCountWrapped.
Use GetUnWrappedDispatchGroupId in the shader to retrieve the linear index.
```

<a id="sym-1529958"></a>

## FGPUWorkGroupLoadBalancer::SetShaderDefines

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 152 · prototype

```
void FGPUWorkGroupLoadBalancer::SetShaderDefines(FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529948)

Комментарий исходника

```
Publish constants to a shader implementing a kernel using the load balancer.
Call from ModifyCompilationEnvironment
```

<a id="sym-1529959"></a>

## FGPUWorkGroupLoadBalancer::GetTotalChildren

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 154 · function

```
uint32 FGPUWorkGroupLoadBalancer::GetTotalChildren() const
```

AST · строки 154–154

```
154 Возвращает TotalChildren
```

<a id="sym-1529960"></a>

## TGPUWorkGroupLoadBalancer::ReserveStorage

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 179 · function

```
void TGPUWorkGroupLoadBalancer::ReserveStorage(int32 NumBatches,int32 NumItems,int32 NumParents)
```

AST · строки 179–183

```
181 Вызывает FGPUWorkGroupLoadBalancer::ReserveStorage(NumBatches, NumItems)
182 Вызывает ParentInfos.Empty(NumParents)
```

<a id="sym-1529961"></a>

## TGPUWorkGroupLoadBalancer::Add

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 188 · function

```
void TGPUWorkGroupLoadBalancer::Add(FParentInfo && ParentInfo,uint32 NumChildren)
```

AST · строки 188–193

```
190 Записывает в PayloadGenerator.ParentItemOffset значение uint32(ParentInfos.Num())
191 Вызывает ParentInfos.Emplace(MoveTemp(ParentInfo))
192 Вызывает FGPUWorkGroupLoadBalancer::Add(PayloadGenerator, NumChildren)
```

<a id="sym-1529962"></a>

## TGPUWorkGroupLoadBalancer::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 196 · function

```
FShaderParameters, TGPUWorkGroupLoadBalancer::SHADER_PARAMETER_STRUCT_INCLUDE(FGPUWorkGroupLoadBalancer::FShaderParameters,BaseParameters)
```

Границы Ctags · строки 196–208

```
203 Вызывает FGPUWorkGroupLoadBalancer::GetParametersAsync(GraphBuilder, OutShaderParameters.BaseParameters)
205 Объявляет — FRDGBufferRef ParentInfosRDG = CreateStructuredBuffer(GraphBuilder, TEXT("GPUWorkGroupLoadBalancer.ParentInfos"), [&]() -> auto& { return ParentInfos; });
206 Записывает в OutShaderParameters.ParentInfoBuffer значение GraphBuilder.CreateSRV(ParentInfosRDG)
207 Записывает в OutShaderParameters.NumParentInfos значение ~0u
```

<a id="sym-1529963"></a>

## TGPUWorkGroupLoadBalancer::SHADER_PARAMETER_STRUCT_INCLUDE::__anon6e7fe1f20102

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 205 · function

```
auto & TGPUWorkGroupLoadBalancer::SHADER_PARAMETER_STRUCT_INCLUDE::__anon6e7fe1f20102()
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [&]
205 Возвращает ParentInfos
```

<a id="sym-1529964"></a>

## TGPUWorkGroupLoadBalancer::FinalizeParametersAsync

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 210 · function

```
void TGPUWorkGroupLoadBalancer::FinalizeParametersAsync(FShaderParameters & OutShaderParameters)
```

AST · строки 210–214

```
212 Вызывает FGPUWorkGroupLoadBalancer::FinalizeParametersAsync(OutShaderParameters.BaseParameters)
213 Записывает в OutShaderParameters.NumParentInfos значение ParentInfos.Num()
```

<a id="sym-1529965"></a>

## TGPUWorkGroupLoadBalancer::FinalizeBatches

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 219 · function

```
void TGPUWorkGroupLoadBalancer::FinalizeBatches()
```

Передаёт управление FGPUWorkGroupLoadBalancer::FinalizeBatches с аргументами PayloadGenerator. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает FGPUWorkGroupLoadBalancer::FinalizeBatches(PayloadGenerator)
```

<a id="sym-1529966"></a>

## TGPUWorkGroupLoadBalancer::FPayloadGenerator::GetItemPayload

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 230 · function

```
uint32 TGPUWorkGroupLoadBalancer::FPayloadGenerator::GetItemPayload() const
```

AST · строки 230–233

```
232 Возвращает ParentItemOffset - CurrentWorkGroupFirstParentItem
```

<a id="sym-1529967"></a>

## TGPUWorkGroupLoadBalancer::FPayloadGenerator::GetWorkGroupPayload

Source/Runtime/Renderer/Private/GPUWorkGroupLoadBalancer.h, строка 235 · function

```
uint32 TGPUWorkGroupLoadBalancer::FPayloadGenerator::GetWorkGroupPayload()
```

AST · строки 235–240

```
237 Объявляет — uint32 Tmp = CurrentWorkGroupFirstParentItem;
238 Записывает в CurrentWorkGroupFirstParentItem значение ParentItemOffset
239 Возвращает Tmp
```

<a id="sym-1529968"></a>

## FGenerateConservativeDepthBufferCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/GenerateConservativeDepthBuffer.cpp, строка 13 · prototype

```
FGenerateConservativeDepthBufferCS::DECLARE_GLOBAL_SHADER(FGenerateConservativeDepthBufferCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1529969"></a>

## FGenerateConservativeDepthBufferCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/GenerateConservativeDepthBuffer.cpp, строка 14 · prototype

```
FGenerateConservativeDepthBufferCS::SHADER_USE_PARAMETER_STRUCT(FGenerateConservativeDepthBufferCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1529970"></a>

## FGenerateConservativeDepthBufferCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/GenerateConservativeDepthBuffer.cpp, строка 27 · function

```
void FGenerateConservativeDepthBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1529971"></a>

## AddGenerateConservativeDepthBufferPass

Source/Runtime/Renderer/Private/GenerateConservativeDepthBuffer.cpp, строка 37 · function

```
void AddGenerateConservativeDepthBufferPass(FViewInfo & View,FRDGBuilder & GraphBuilder,FRDGTextureRef ConservativeDepthTexture,FIntPoint ConservativeDepthFillSize,int32 DestinationPixelSizeAtFullRes)
```

AST · строки 37–61

```
39 Если (View.HZB)
41   Объявляет — FGenerateConservativeDepthBufferCS::FPermutationDomain Permutation;
42   Объявляет — TShaderMapRef<FGenerateConservativeDepthBufferCS> ComputeShader(GetGlobalShaderMap(View.GetFeatureLevel()), Permutation);
44   Объявляет — FGenerateConservativeDepthBufferCS::FParameters* Parameters = GraphBuilder.AllocParameters<FGenerateConservativeDepthBufferCS::FParameters>();
45   Записывает в Parameters->ViewUniformBuffer значение View.ViewUniformBuffer
46   Записывает в Parameters->ConservativeDepthTextureUAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(ConservativeDepthTexture))
47   Записывает в Parameters->ConservativeDepthFillSize значение ConservativeDepthFillSize
48   Записывает в Parameters->DestinationPixelSizeAtFullRes значение DestinationPixelSizeAtFullRes
49   Записывает в Parameters->HZBParameters значение GetHZBParameters(GraphBuilder, View, EHZBType::FurthestHZB)
51   Объявляет — const FIntVector DispatchCount = FIntVector::DivideAndRoundUp(FIntVector(ConservativeDepthFillSize.X, ConservativeDepthFillSize.Y, 1), FIntVector(8, 8, 1));
52   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GenerateConservativeDepthBuffer"), ComputeShader, Parameters, DispatchCount)
56 Иначе
59   Вызывает AddClearRenderTargetPass(GraphBuilder, ConservativeDepthTexture, FLinearColor::Black)
```

<a id="sym-1529972"></a>

## AddGenerateConservativeDepthBufferPass

Source/Runtime/Renderer/Private/GenerateConservativeDepthBuffer.h, строка 15 · prototype

```
void AddGenerateConservativeDepthBufferPass(FViewInfo & View,FRDGBuilder & GraphBuilder,FRDGTextureRef ConservativeDepthTexture,FIntPoint ConservativeDepthFillSize,int32 DestinationPixelSizeAtFullRes)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529971)

<a id="sym-1529973"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 61 · prototype

```
DECLARE_GPU_STAT(GlobalDistanceFieldUpdate)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1529974"></a>

## UseGlobalDistanceField

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 339 · function

```
bool UseGlobalDistanceField()
```

Результат определяет оператор != для левого операнда GAOGlobalDistanceField и правого операнда 0.

AST · строки 339–342

```
341 Возвращает GAOGlobalDistanceField != 0
```

<a id="sym-1529975"></a>

## UseGlobalDistanceField

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 344 · function

```
bool UseGlobalDistanceField(const FDistanceFieldAOParameters & Parameters)
```

AST · строки 344–347

```
346 Возвращает UseGlobalDistanceField() && Parameters.GlobalMaxOcclusionDistance > 0
```

<a id="sym-1529976"></a>

## SupportsGlobalDistanceFieldCoverage

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 349 · function

```
bool SupportsGlobalDistanceFieldCoverage(EShaderPlatform Platform)
```

Возвращает результат RHISupportsVolumeTextureAtomics с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает RHISupportsVolumeTextureAtomics(Platform)
```

<a id="sym-1529977"></a>

## SetupGlobalDistanceFieldParameters

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 354 · function

```
FGlobalDistanceFieldParameters2 SetupGlobalDistanceFieldParameters(const FGlobalDistanceFieldParameterData & ParameterData)
```

AST · строки 354–391

```
356 Объявляет — FGlobalDistanceFieldParameters2 ShaderParameters;
358 Записывает в ShaderParameters.GlobalDistanceFieldPageAtlasTexture значение OrBlack3DIfNull(ParameterData.PageAtlasTexture)
359 Записывает в ShaderParameters.GlobalDistanceFieldCoverageAtlasTexture значение OrBlack3DIfNull(ParameterData.CoverageAtlasTexture)
360 Записывает в ShaderParameters.GlobalDistanceFieldPageTableTexture значение OrBlack3DUintIfNull(ParameterData.PageTableTexture)
361 Записывает в ShaderParameters.GlobalDistanceFieldMipTexture значение OrBlack3DIfNull(ParameterData.MipTexture)
363 Цикл — for (int32 Index = 0; Index < GlobalDistanceField::MaxClipmaps; Index++)
365   Записывает в ShaderParameters.GlobalVolumeTranslatedCenterAndExtent[Index] значение ParameterData.TranslatedCenterAndExtent[Index]
366   Записывает в ShaderParameters.GlobalVolumeTranslatedWorldToUVAddAndMul[Index] значение ParameterData.TranslatedWorldToUVAddAndMul[Index]
367   Записывает в ShaderParameters.GlobalDistanceFieldMipTranslatedWorldToUVScale[Index] значение ParameterData.MipTranslatedWorldToUVScale[Index]
368   Записывает в ShaderParameters.GlobalDistanceFieldMipTranslatedWorldToUVBias[Index] значение ParameterData.MipTranslatedWorldToUVBias[Index]
371 Записывает в ShaderParameters.GlobalDistanceFieldMipFactor значение ParameterData.MipFactor
372 Записывает в ShaderParameters.GlobalDistanceFieldMipTransition значение ParameterData.MipTransition
373 Записывает в ShaderParameters.GlobalDistanceFieldClipmapSizeInPages значение ParameterData.ClipmapSizeInPages
374 Записывает в ShaderParameters.GlobalDistanceFieldInvPageAtlasSize значение (FVector3f)ParameterData.InvPageAtlasSize
375 Записывает в ShaderParameters.GlobalDistanceFieldInvCoverageAtlasSize значение (FVector3f)ParameterData.InvCoverageAtlasSize
376 Записывает в ShaderParameters.GlobalVolumeDimension значение ParameterData.GlobalDFResolution
377 Записывает в ShaderParameters.GlobalVolumeTexelSize значение 1.0f / ParameterData.GlobalDFResolution
378 Записывает в ShaderParameters.MaxGlobalDFAOConeDistance значение ParameterData.MaxDFAOConeDistance
379 Записывает в ShaderParameters.NumGlobalSDFClipmaps значение ParameterData.NumGlobalSDFClipmaps
381 Записывает в ShaderParameters.CoveredExpandSurfaceScale значение GLumenSceneGlobalSDFCoveredExpandSurfaceScale
382 Записывает в ShaderParameters.NotCoveredExpandSurfaceScale значение GLumenSceneGlobalSDFNotCoveredExpandSurfaceScale
383 Записывает в ShaderParameters.NotCoveredMinStepScale значение GLumenSceneGlobalSDFNotCoveredMinStepScale
384 Записывает в ShaderParameters.DitheredTransparencyStepThreshold значение GLumenSceneGlobalSDFDitheredTransparencyStepThreshold
385 Записывает в ShaderParameters.DitheredTransparencyTraceThreshold значение GLumenSceneGlobalSDFDitheredTransparencyTraceThreshold
386 Записывает в ShaderParameters.GlobalDistanceFieldCoverageAtlasTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
387 Записывает в ShaderParameters.GlobalDistanceFieldPageAtlasTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
388 Записывает в ShaderParameters.GlobalDistanceFieldMipTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
390 Возвращает ShaderParameters
```

<a id="sym-1529978"></a>

## GetRecaptureReasonString

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 393 · function

```
const TCHAR * GetRecaptureReasonString(EGlobalSDFFullRecaptureReason Reason)
```

AST · строки 393–410

```
395 Выбор ветви — switch (Reason)
397   Ветка EGlobalSDFFullRecaptureReason::None
398     Возвращает TEXT("")
399   Ветка EGlobalSDFFullRecaptureReason::TooManyUpdateBounds
400     Возвращает TEXT("FULL UPDATE: TooManyUpdateBounds")
401   Ветка EGlobalSDFFullRecaptureReason::HeightfieldStreaming
402     Возвращает TEXT("FULL UPDATE: HeightfieldStreaming")
403   Ветка EGlobalSDFFullRecaptureReason::MeshSDFStreaming
404     Возвращает TEXT("FULL UPDATE: MeshSDFStreaming")
405   Ветка EGlobalSDFFullRecaptureReason::NoViewState
406     Возвращает TEXT("FULL UPDATE: NoViewState")
407   Ветка default
408     Возвращает nullptr
```

<a id="sym-1529979"></a>

## GetMinMeshSDFRadius

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 412 · function

```
float GetMinMeshSDFRadius(float VoxelWorldSize)
```

AST · строки 412–418

```
414 Объявляет — float MinRadius = GAOGlobalDistanceFieldMinMeshSDFRadius * (GAOGlobalDistanceFieldFastCameraMode ? 10.0f : 1.0f);
415 Объявляет — float MinVoxelRadius = GAOGlobalDistanceFieldMinMeshSDFRadiusInVoxels * VoxelWorldSize * (GAOGlobalDistanceFieldFastCameraMode ? 5.0f : 1.0f);
417 Возвращает FMath::Max(MinRadius, MinVoxelRadius)
```

<a id="sym-1529980"></a>

## GetNumClipmapUpdatesPerFrame

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 420 · function

```
int32 GetNumClipmapUpdatesPerFrame()
```

Выбирает возвращаемое выражение по условию GAOGlobalDistanceFieldFastCameraMode. При истинном условии вычисляется 1, при ложном — GAOGlobalDistanceFieldClipmapUpdatesPerFrame.

AST · строки 420–423

```
422 Возвращает GAOGlobalDistanceFieldFastCameraMode ? 1 : GAOGlobalDistanceFieldClipmapUpdatesPerFrame
```

<a id="sym-1529981"></a>

## GlobalDistanceField::GetNumGlobalDistanceFieldClipmaps

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 425 · function

```
int32 GlobalDistanceField::GetNumGlobalDistanceFieldClipmaps(bool bLumenEnabled,float LumenSceneViewDistance)
```

AST · строки 425–446

```
427 Объявляет — int32 WantedClipmaps = GAOGlobalDistanceFieldNumClipmaps;
429 Если (bLumenEnabled)
431   Если (GlobalDistanceField::GetClipmapExtent(WantedClipmaps + 1, nullptr, true) <= LumenSceneViewDistance)
433     Обновляет WantedClipmaps операцией += с 2
435   Иначе
435     Если (GlobalDistanceField::GetClipmapExtent(WantedClipmaps, nullptr, true) <= LumenSceneViewDistance)
437       Обновляет WantedClipmaps операцией += с 1
441 Если (GAOGlobalDistanceFieldFastCameraMode)
443   Операция — WantedClipmaps++
445 Возвращает FMath::Clamp<int32>(WantedClipmaps, 0, GlobalDistanceField::MaxClipmaps)
```

<a id="sym-1529982"></a>

## GlobalDistanceField::GetClipmapResolution

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 466 · function

```
int32 GlobalDistanceField::GetClipmapResolution(bool bLumenEnabled)
```

AST · строки 466–476

```
468 Объявляет — int32 DFResolution = GAOGlobalDFResolution;
470 Если (bLumenEnabled)
472   Записывает в DFResolution значение Lumen::GetGlobalDFResolution()
475 Возвращает FMath::DivideAndRoundUp(DFResolution, 4 * GGlobalDistanceFieldPageResolution) * 4 * GGlobalDistanceFieldPageResolution
```

<a id="sym-1529983"></a>

## GlobalDistanceField::GetMipFactor

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 478 · function

```
int32 GlobalDistanceField::GetMipFactor()
```

Возвращает результат FMath::Clamp с аргументами GAOGlobalDistanceFieldMipFactor, 1, 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает FMath::Clamp(GAOGlobalDistanceFieldMipFactor, 1, 8)
```

<a id="sym-1529984"></a>

## GlobalDistanceField::GetClipmapMipResolution

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 483 · function

```
int32 GlobalDistanceField::GetClipmapMipResolution(bool bLumenEnabled)
```

AST · строки 483–486

```
485 Возвращает FMath::DivideAndRoundUp(GlobalDistanceField::GetClipmapResolution(bLumenEnabled), GetMipFactor())
```

<a id="sym-1529985"></a>

## GlobalDistanceField::GetClipmapExtent

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 488 · function

```
float GlobalDistanceField::GetClipmapExtent(int32 ClipmapIndex,const FScene * Scene,bool bLumenEnabled)
```

AST · строки 488–499

```
490 Если (bLumenEnabled)
492   Возвращает Lumen::GetGlobalDFClipmapExtent(ClipmapIndex)
494 Иначе
496   Объявляет — const float InnerClipmapDistance = Scene->GlobalDistanceFieldViewDistance / FMath::Pow(GAOGlobalDFClipmapDistanceExponent, 3);
497   Возвращает InnerClipmapDistance * FMath::Pow(GAOGlobalDFClipmapDistanceExponent, ClipmapIndex)
```

<a id="sym-1529986"></a>

## GlobalDistanceField::GetPageTableClipmapResolution

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 501 · function

```
uint32 GlobalDistanceField::GetPageTableClipmapResolution(bool bLumenEnabled)
```

AST · строки 501–504

```
503 Возвращает FMath::DivideAndRoundUp(GlobalDistanceField::GetClipmapResolution(bLumenEnabled), GGlobalDistanceFieldPageResolution)
```

<a id="sym-1529987"></a>

## GlobalDistanceField::GetPageTableTextureResolution

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 506 · function

```
FIntVector GlobalDistanceField::GetPageTableTextureResolution(bool bLumenEnabled,float LumenSceneViewDistance)
```

AST · строки 506–517

```
508 Объявляет — const int32 NumClipmaps = GetNumGlobalDistanceFieldClipmaps(bLumenEnabled, LumenSceneViewDistance);
509 Объявляет — const uint32 PageTableClipmapResolution = GetPageTableClipmapResolution(bLumenEnabled);
511 Объявляет — const FIntVector PageTableTextureResolution = FIntVector( PageTableClipmapResolution, PageTableClipmapResolution, PageTableClipmapResolution * NumClipmaps);
516 Возвращает PageTableTextureResolution
```

<a id="sym-1529988"></a>

## GlobalDistanceField::GetPageAtlasSizeInPages

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 519 · function

```
FIntVector GlobalDistanceField::GetPageAtlasSizeInPages(bool bLumenEnabled,float LumenSceneViewDistance)
```

AST · строки 519–536

```
521 Объявляет — const FIntVector PageTableTextureResolution = GetPageTableTextureResolution(bLumenEnabled, LumenSceneViewDistance);
523 Объявляет — const int32 RequiredNumberOfPages = FMath::CeilToInt( PageTableTextureResolution.X * PageTableTextureResolution.Y * PageTableTextureResolution.Z * (GAOGlobalDistanceFieldCacheMostlyStaticSeparately ? 2 : 1) * FMath::Clamp(GGlobalDistanceFieldOccupancyRatio, 0.1f, 1.0f));
528 Объявляет — const int32 RequiredNumberOfPagesInZ = FMath::DivideAndRoundUp(RequiredNumberOfPages, GlobalDistanceField::PageAtlasSizeInPagesX * GlobalDistanceField::PageAtlasSizeInPagesY);
530 Объявляет — const FIntVector PageAtlasTextureSizeInPages = FIntVector( GlobalDistanceField::PageAtlasSizeInPagesX, GlobalDistanceField::PageAtlasSizeInPagesY, RequiredNumberOfPagesInZ);
535 Возвращает PageAtlasTextureSizeInPages
```

<a id="sym-1529989"></a>

## GlobalDistanceField::GetPageAtlasSize

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 538 · function

```
FIntVector GlobalDistanceField::GetPageAtlasSize(bool bLumenEnabled,float LumenSceneViewDistance)
```

AST · строки 538–542

```
540 Объявляет — const FIntVector PageAtlasTextureSizeInPages = GlobalDistanceField::GetPageAtlasSizeInPages(bLumenEnabled, LumenSceneViewDistance);
541 Возвращает PageAtlasTextureSizeInPages * GGlobalDistanceFieldPageResolutionInAtlas
```

<a id="sym-1529990"></a>

## GlobalDistanceField::GetCoverageAtlasSize

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 544 · function

```
FIntVector GlobalDistanceField::GetCoverageAtlasSize(bool bLumenEnabled,float LumenSceneViewDistance)
```

AST · строки 544–548

```
546 Объявляет — const FIntVector PageAtlasTextureSizeInPages = GlobalDistanceField::GetPageAtlasSizeInPages(bLumenEnabled, LumenSceneViewDistance);
547 Возвращает PageAtlasTextureSizeInPages * GGlobalDistanceFieldCoveragePageResolutionInAtlas
```

<a id="sym-1529991"></a>

## GlobalDistanceField::GetMaxPageNum

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 550 · function

```
int32 GlobalDistanceField::GetMaxPageNum(bool bLumenEnabled,float LumenSceneViewDistance)
```

AST · строки 550–555

```
552 Объявляет — const FIntVector PageAtlasTextureSizeInPages = GlobalDistanceField::GetPageAtlasSizeInPages(bLumenEnabled, LumenSceneViewDistance);
553 Объявляет — int32 MaxPageNum = PageAtlasTextureSizeInPages.X * PageAtlasTextureSizeInPages.Y * PageAtlasTextureSizeInPages.Z;
554 Возвращает MaxPageNum
```

<a id="sym-1529992"></a>

## RequestGlobalDistanceFieldReadback

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 560 · function

```
void RequestGlobalDistanceFieldReadback(FGlobalDistanceFieldReadback * Readback)
```

AST · строки 560–568

```
562 Если (ensure(GDFReadbackRequest == nullptr))
564   Вызывает ensure(Readback->ReadbackComplete.IsBound())
565   Вызывает ensure(Readback->CallbackThread != ENamedThreads::UnusedAnchor)
566   Записывает в GDFReadbackRequest значение Readback
```

<a id="sym-1529993"></a>

## RequestGlobalDistanceFieldReadback_GameThread

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 570 · function

```
void RequestGlobalDistanceFieldReadback_GameThread(FGlobalDistanceFieldReadback * Readback)
```

AST · строки 570–576

```
572 Вызывает ENQUEUE_RENDER_COMMAND(RequestGlobalDistanceFieldReadback)( [Readback](FRHICommandListImmediate& RHICmdList) { RequestGlobalDistanceFieldReadback(Readback); })
```

<a id="sym-1529994"></a>

## RequestGlobalDistanceFieldReadback_GameThread::__anone02a49f90102

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 573 · function

```
RequestGlobalDistanceFieldReadback_GameThread::__anone02a49f90102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 573–575

```
573 Захват лямбды — [Readback]
574 Вызывает RequestGlobalDistanceFieldReadback(Readback)
```

<a id="sym-1529995"></a>

## FGlobalDistanceFieldInfo::UpdateParameterData

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 578 · function

```
void FGlobalDistanceFieldInfo::UpdateParameterData(float MaxOcclusionDistance,bool bLumenEnabled,float LumenSceneViewDistance,FVector PreViewTranslation)
```

AST · строки 578–683

```
580 Записывает в ParameterData.PageTableTexture значение nullptr
581 Записывает в ParameterData.PageAtlasTexture значение nullptr
582 Записывает в ParameterData.PageObjectGridBuffer значение nullptr
583 Записывает в ParameterData.CoverageAtlasTexture значение nullptr
584 Записывает в ParameterData.MipTexture значение nullptr
585 Записывает в ParameterData.MaxPageNum значение GlobalDistanceField::GetMaxPageNum(bLumenEnabled, LumenSceneViewDistance)
587 Если (Clipmaps.Num() > 0)
589   Если (PageAtlasTexture)
591     Записывает в ParameterData.PageAtlasTexture значение PageAtlasTexture->GetRHI()
594   Если (CoverageAtlasTexture)
596     Записывает в ParameterData.CoverageAtlasTexture значение CoverageAtlasTexture->GetRHI()
599   Если (PageObjectGridBuffer)
601     Записывает в ParameterData.PageObjectGridBuffer значение PageObjectGridBuffer
604   Если (PageTableCombinedTexture)
606     Вызывает ensureMsgf(GAOGlobalDistanceFieldCacheMostlyStaticSeparately, TEXT("PageTableCombinedTexture should only be allocated when caching mostly static objects separately."))
607     Записывает в ParameterData.PageTableTexture значение PageTableCombinedTexture->GetRHI()
609   Иначе
609     Если (PageTableLayerTextures[GDF_Full])
611       Вызывает ensureMsgf(!GAOGlobalDistanceFieldCacheMostlyStaticSeparately, TEXT("PageTableCombinedTexture should be allocated when caching mostly static objects separately."))
612       Записывает в ParameterData.PageTableTexture значение PageTableLayerTextures[GDF_Full]->GetRHI()
615   Объявляет — FIntVector MipTextureResolution(1, 1, 1);
616   Если (MipTexture)
618     Записывает в ParameterData.MipTexture значение MipTexture->GetRHI()
619     Записывает в MipTextureResolution.X значение MipTexture->GetDesc().Extent.X
620     Записывает в MipTextureResolution.Y значение MipTexture->GetDesc().Extent.Y
621     Записывает в MipTextureResolution.Z значение MipTexture->GetDesc().Depth
624   Цикл — for (int32 ClipmapIndex = 0; ClipmapIndex < GlobalDistanceField::MaxClipmaps; ClipmapIndex++)
626     Если (ClipmapIndex < Clipmaps.Num())
628       Объявляет — const FGlobalDistanceFieldClipmap& Clipmap = Clipmaps[ClipmapIndex];
630       Объявляет — const FBox TranslatedBounds = Clipmap.Bounds.ShiftBy(PreViewTranslation);
632       Записывает в ParameterData.TranslatedCenterAndExtent[ClipmapIndex] значение FVector4f((FVector3f)TranslatedBounds.GetCenter(), TranslatedBounds.GetExtent().X)
637       Объявляет — const FVector TranslatedWorldToUVAdd = (Clipmap.ScrollOffset - TranslatedBounds.GetCenter()) / TranslatedBounds.GetSize().X + FVector(.5f);
638       Записывает в ParameterData.TranslatedWorldToUVAddAndMul[ClipmapIndex] значение FVector4f((FVector3f)TranslatedWorldToUVAdd, 1.0f / TranslatedBounds.GetSize().X)
640       Записывает в ParameterData.MipTranslatedWorldToUVScale[ClipmapIndex] значение FVector3f(FVector(1.0f) / TranslatedBounds.GetSize())
641       Записывает в ParameterData.MipTranslatedWorldToUVBias[ClipmapIndex] значение FVector3f((-TranslatedBounds.Min) / TranslatedBounds.GetSize())
643       Записывает в ParameterData.MipTranslatedWorldToUVScale[ClipmapIndex].Z значение ParameterData.MipTranslatedWorldToUVScale[ClipmapIndex].Z / Clipmaps.Num()
644       Записывает в ParameterData.MipTranslatedWorldToUVBias[ClipmapIndex].Z значение (ParameterData.MipTranslatedWorldToUVBias[ClipmapIndex].Z + ClipmapIndex) / Clipmaps.Num()
647       Объявляет — const int32 ClipmapMipResolution = GlobalDistanceField::GetClipmapMipResolution(bLumenEnabled);
648       Объявляет — const float MipUVMinZ = (ClipmapIndex * ClipmapMipResolution + 0.5f) / MipTextureResolution.Z;
649       Объявляет — const float MipUVMaxZ = (ClipmapIndex * ClipmapMipResolution + ClipmapMipResolution - 0.5f) / MipTextureResolution.Z;
650       Записывает в ParameterData.MipTranslatedWorldToUVScale[ClipmapIndex].W значение MipUVMinZ
651       Записывает в ParameterData.MipTranslatedWorldToUVBias[ClipmapIndex].W значение MipUVMaxZ
653     Иначе
655       Записывает в ParameterData.TranslatedCenterAndExtent[ClipmapIndex] значение FVector4f(0)
656       Записывает в ParameterData.TranslatedWorldToUVAddAndMul[ClipmapIndex] значение FVector4f(0)
657       Записывает в ParameterData.MipTranslatedWorldToUVScale[ClipmapIndex] значение FVector4f(0)
658       Записывает в ParameterData.MipTranslatedWorldToUVBias[ClipmapIndex] значение FVector4f(0)
662   Записывает в ParameterData.MipFactor значение GlobalDistanceField::GetMipFactor()
663   Записывает в ParameterData.MipTransition значение (GGlobalDistanceFieldInfluenceRangeInVoxels + ParameterData.MipFactor / GGlobalDistanceFieldInfluenceRangeInVoxels) / (2.0f * GGlobalDistanceFieldInfluenceRangeInVoxels)
664   Записывает в ParameterData.ClipmapSizeInPages значение GlobalDistanceField::GetPageTableTextureResolution(bLumenEnabled, LumenSceneViewDistance).X
665   Записывает в ParameterData.InvPageAtlasSize значение FVector(1.0f) / FVector(GlobalDistanceField::GetPageAtlasSize(bLumenEnabled, LumenSceneViewDistance))
666   Записывает в ParameterData.InvCoverageAtlasSize значение FVector(1.0f) / FVector(GlobalDistanceField::GetCoverageAtlasSize(bLumenEnabled, LumenSceneViewDistance))
667   Записывает в ParameterData.GlobalDFResolution значение GlobalDistanceField::GetClipmapResolution(bLumenEnabled)
669   Объявляет — extern float GAOConeHalfAngle;
670   Объявляет — const float MaxClipmapSizeX = Clipmaps[Clipmaps.Num() - 1].Bounds.GetSize().X;
671   Объявляет — const float MaxClipmapVoxelSize = MaxClipmapSizeX / GlobalDistanceField::GetClipmapResolution(bLumenEnabled);
672   Объявляет — float MaxClipmapInfluenceRadius = GGlobalDistanceFieldInfluenceRangeInVoxels * MaxClipmapVoxelSize;
673   Объявляет — const float GlobalMaxSphereQueryRadius = FMath::Min(MaxOcclusionDistance / (1.0f + FMath::Tan(GAOConeHalfAngle)), MaxClipmapInfluenceRadius);
674   Записывает в ParameterData.MaxDFAOConeDistance значение GlobalMaxSphereQueryRadius
675   Записывает в ParameterData.NumGlobalSDFClipmaps значение Clipmaps.Num()
677 Иначе
679   Вызывает FPlatformMemory::Memzero(&ParameterData, sizeof(ParameterData))
682 Записывает в bInitialized значение true
```

<a id="sym-1529996"></a>

## AddUpdateBoundsForAxis

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 686 · function

```
void AddUpdateBoundsForAxis(FInt64Vector MovementInPages,const FBox & ClipmapBounds,float ClipmapPageSize,int32 ComponentIndex,TArray<FClipmapUpdateBounds,TInlineAllocator<64>> & UpdateBounds)
```

AST · строки 686–710

```
692 Объявляет — FBox AxisUpdateBounds = ClipmapBounds;
694 Если (MovementInPages[ComponentIndex] > 0)
697   Записывает в AxisUpdateBounds.Min[ComponentIndex] значение FMath::Max(ClipmapBounds.Max[ComponentIndex] - MovementInPages[ComponentIndex] * ClipmapPageSize, ClipmapBounds.Min[ComponentIndex])
699 Иначе
699   Если (MovementInPages[ComponentIndex] < 0)
702     Записывает в AxisUpdateBounds.Max[ComponentIndex] значение FMath::Min(ClipmapBounds.Min[ComponentIndex] - MovementInPages[ComponentIndex] * ClipmapPageSize, ClipmapBounds.Max[ComponentIndex])
705 Если (FMath::Abs(MovementInPages[ComponentIndex]) > 0)
707   Объявляет — const FVector CellCenterAndBilinearFootprintBias = FVector((1.0f - 0.5f) * ClipmapPageSize);
708   Вызывает UpdateBounds.Add(FClipmapUpdateBounds(AxisUpdateBounds.GetCenter(), AxisUpdateBounds.GetExtent() + CellCenterAndBilinearFootprintBias, false))
```

<a id="sym-1529997"></a>

## GetUpdateFrequencyForClipmap

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 712 · function

```
void GetUpdateFrequencyForClipmap(int32 ClipmapIndex,int32 NumClipmaps,int32 & OutFrequency,int32 & OutPhase)
```

AST · строки 712–741

```
714 Объявляет — const int32 NumClipmapUpdatesPerFrame = GAOGlobalDistanceFieldStaggeredUpdates ? FMath::Min(GetNumClipmapUpdatesPerFrame(), NumClipmaps) : NumClipmaps;
716 Если (ClipmapIndex < NumClipmapUpdatesPerFrame - 1)
719   Записывает в OutFrequency значение 1
720   Записывает в OutPhase значение 0
721   Завершает вызов без значения
726 Объявляет — const int32 RemIndex = ClipmapIndex - (NumClipmapUpdatesPerFrame - 1);
728 Если (ClipmapIndex == NumClipmaps - 1)
731   Записывает в OutFrequency значение 1 << RemIndex
733 Иначе
736   Записывает в OutFrequency значение 2 << RemIndex
740 Записывает в OutPhase значение (1 << RemIndex) - 1
```

<a id="sym-1529998"></a>

## ShouldUpdateClipmapThisFrame

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 744 · function

```
bool ShouldUpdateClipmapThisFrame(int32 ClipmapIndex,int32 NumClipmaps,int32 GlobalDistanceFieldUpdateIndex)
```

AST · строки 744–751

```
746 Объявляет — int32 Frequency;
747 Объявляет — int32 Phase;
748 Вызывает GetUpdateFrequencyForClipmap(ClipmapIndex, NumClipmaps, Frequency, Phase)
750 Возвращает GlobalDistanceFieldUpdateIndex % Frequency == Phase
```

<a id="sym-1529999"></a>

## ClampCameraVelocityOffset

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 753 · function

```
FVector ClampCameraVelocityOffset(FVector CameraVelocityOffset,int32 ClipmapIndex,const FScene * Scene,bool bLumenEnabled)
```

AST · строки 753–763

```
756 Объявляет — const float ClipmapExtent = GlobalDistanceField::GetClipmapExtent(ClipmapIndex, Scene, bLumenEnabled);
757 Объявляет — const float MaxCameraDriftFraction = .75f;
758 Записывает в CameraVelocityOffset.X значение FMath::Clamp<float>(CameraVelocityOffset.X, -ClipmapExtent * MaxCameraDriftFraction, ClipmapExtent * MaxCameraDriftFraction)
759 Записывает в CameraVelocityOffset.Y значение FMath::Clamp<float>(CameraVelocityOffset.Y, -ClipmapExtent * MaxCameraDriftFraction, ClipmapExtent * MaxCameraDriftFraction)
760 Записывает в CameraVelocityOffset.Z значение FMath::Clamp<float>(CameraVelocityOffset.Z, -ClipmapExtent * MaxCameraDriftFraction, ClipmapExtent * MaxCameraDriftFraction)
762 Возвращает CameraVelocityOffset
```

<a id="sym-1530000"></a>

## UpdateGlobalDistanceFieldViewOrigin

Source/Runtime/Renderer/Private/GlobalDistanceField.cpp, строка 765 · function

```
void UpdateGlobalDistanceFieldViewOrigin(const FViewInfo & View,bool bLumenEnabled)
```

AST · строки 765–792

```
768 Если (View.ViewState && (View.ViewState->GlobalDistanceFieldData->bFirstFrame || View.ViewState->GlobalDistanceFieldData->UpdateFrame != View.Family->FrameNumber))
770   Объявляет — FVector& CameraVelocityOffset = View.ViewState->GlobalDistanceFieldData->CameraVelocityOffset;
772   Если (GAOGlobalDistanceFieldFastCameraMode != 0)
774     Объявляет — const FVector CameraVelocity = View.ViewMatrices.GetViewOrigin() - View.PrevViewInfo.ViewMatrices.GetViewOrigin();
776     Записывает в CameraVelocityOffset значение CameraVelocityOffset * FMath::Pow(GAOGlobalDistanceFieldCameraPositionVelocityOffsetDecay, View.Family->Time.GetDeltaWorldTimeSeconds()) + CameraVelocity
778     Объявляет — const FScene* Scene = (const FScene*)View.Family->Scene;
779     Объявляет — const int32 NumClipmaps = GlobalDistanceField::GetNumGlobalDistanceFieldClipmaps(bLumenEnabled, View.FinalPostProcessSettings.LumenSceneViewDistance);
781     Если (Scene && NumClipmaps > 0)
784       Записывает в CameraVelocityOffset значение ClampCameraVelocityOffset(CameraVelocityOffset, NumClipmaps - 1, Scene, bLumenEnabled)
787   Иначе
789     Записывает в CameraVelocityOffset значение FVector(0.0f, 0.0f, 0.0f)
```


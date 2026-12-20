# Записи 1333001–1334000

[По модулям](README.md) · [Предыдущий том](symbols-1333.md) · [Следующий том](symbols-1335.md)

<a id="sym-1333001"></a>

## FHLSLMaterialTranslator::FindOrAddMaterialTagStack

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 7960 · function

```
FHLSLMaterialTranslator::FMaterialCacheTag & FHLSLMaterialTranslator::FindOrAddMaterialTagStack(const FMaterialCacheTagLayout & Layout)
```

Границы Ctags · строки 7960–7978

```
7962 Если (FMaterialCacheTag* Tag = MaterialCacheTags.Find(Layout.Guid))
7964   Возвращает *Tag
7968 Объявляет — FMaterialCacheTag& Tag = MaterialCacheTags.Add(Layout.Guid);
7969 Записывает в Tag.Layers значение Layout.Layers
7970 Записывает в Tag.StackIndex значение MaterialCompilationOutput.UniformExpressionSet.MaterialCacheTagStacks.Num()
7973 Объявляет — FMaterialCacheTagStack& TagStack = MaterialCompilationOutput.UniformExpressionSet.MaterialCacheTagStacks.Emplace_GetRef();
7974 Записывает в TagStack.TagGuid значение Layout.Guid
7975 Записывает в TagStack.ShaderFrequencyMask значение 0
7977 Возвращает Tag
```

<a id="sym-1333002"></a>

## FHLSLMaterialTranslator::MaterialCacheTextureDescriptor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 7980 · function

```
int32 FHLSLMaterialTranslator::MaterialCacheTextureDescriptor(const FMaterialCacheTagLayout & Layout,int32 PrimitiveIDIndex,uint32 LayerIndex)
```

AST · строки 7980–8000

```
7982 Объявляет — FAddUniformExpressionScope Scope(this);
7983 Объявляет — FMaterialCacheTag& Tag = FindOrAddMaterialTagStack(Layout);
7986 Объявляет — FString OverloadArgument = PrimitiveIDIndex == INDEX_NONE ? TEXT("Parameters.PrimitiveId") : GetParameterCode(PrimitiveIDIndex);
7990 Объявляет — int32 CodeIndex = AddInlinedCodeChunkZeroDeriv( MCT_TextureMaterialCache, TEXT("%s.MaterialCacheTagBuffer_%u[GetMaterialCacheTagOffset(GetPrimitiveData(%s))]"), GetCurrentMaterialUniformBufferName(), Tag.StackIndex, *OverloadArgument );
7997 Объявляет — FMaterialUniformExpressionTexture* Uniform = new FMaterialUniformExpressionTexture(CodeIndex, LayerIndex, 0, SAMPLERTYPE_Color);
7998 Вызывает Uniform->SetMaterialCacheTagIndex(Tag.StackIndex)
7999 Возвращает AddUniformExpression(Scope, Uniform, MCT_TextureMaterialCache, TEXT(""))
```

<a id="sym-1333003"></a>

## FHLSLMaterialTranslator::SampleMaterialCache

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8002 · function

```
int32 FHLSLMaterialTranslator::SampleMaterialCache(const FMaterialCacheTagLayout & Layout,int32 PrimitiveIDIndex,int32 TexCoordIndex)
```

AST · строки 8002–8037

```
8004 Объявляет — FString ParameterStack;
8007 Цикл — for (int32 i = 0; i < Layout.Layers.Num(); i++)
8009   Объявляет — int32 Layer = TextureSample( MaterialCacheTextureDescriptor(Layout, PrimitiveIDIndex, i), TexCoordIndex, SAMPLERTYPE_LinearColor, INDEX_NONE, INDEX_NONE, TMVM_None, SSM_FromTextureAsset, TGM_None, INDEX_NONE, false, false, true );
8024   Если (i != 0)
8026     Обновляет ParameterStack операцией += с TEXT(", ")
8029   Обновляет ParameterStack операцией += с GetParameterCode(Layer)
8032 Объявляет — FMaterialCacheTag& Tag = FindOrAddMaterialTagStack(Layout);
8035 Объявляет — FString TypeName = FString::Printf(TEXT("FMaterialCacheABuffer_%d"), Tag.StackIndex);
8036 Возвращает AddCodeChunkInner(MCT_MaterialCacheABuffer, *TypeName, EDerivativeStatus::NotAware, false, TEXT("UnpackMaterialCacheABuffer_%d(%s)"), Tag.StackIndex, *ParameterStack)
```

<a id="sym-1333004"></a>

## FHLSLMaterialTranslator::TextureDecalMipmapLevel

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8039 · function

```
int32 FHLSLMaterialTranslator::TextureDecalMipmapLevel(int32 TextureSizeInput)
```

AST · строки 8039–8061

```
8041 Если (Material->GetMaterialDomain() != MD_DeferredDecal)
8043   Возвращает Errorf(TEXT("Decal mipmap level only available in the decal material domain."))
8046 Объявляет — EMaterialValueType TextureSizeType = GetParameterType(TextureSizeInput);
8048 Если (TextureSizeType != MCT_Float2)
8050   Вызывает Errorf(TEXT("Unmatching conversion %s -> float2"), DescribeType(TextureSizeType))
8051   Возвращает INDEX_NONE
8054 Объявляет — FString TextureSize = CoerceParameter(TextureSizeInput, MCT_Float2);
8056 Возвращает AddCodeChunk( MCT_Float1, TEXT("ComputeDecalMipmapLevel(Parameters,%s)"), *TextureSize )
```

<a id="sym-1333005"></a>

## FHLSLMaterialTranslator::TextureDecalDerivative

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8063 · function

```
int32 FHLSLMaterialTranslator::TextureDecalDerivative(bool bDDY)
```

AST · строки 8063–8074

```
8065 Если (Material->GetMaterialDomain() != MD_DeferredDecal)
8067   Возвращает Errorf(TEXT("Decal derivatives only available in the decal material domain."))
8070 Возвращает AddCodeChunk( MCT_Float2, bDDY ? TEXT("ComputeDecalDDY(Parameters)") : TEXT("ComputeDecalDDX(Parameters)") )
```

<a id="sym-1333006"></a>

## FHLSLMaterialTranslator::DecalColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8076 · function

```
int32 FHLSLMaterialTranslator::DecalColor()
```

AST · строки 8076–8079

```
8078 Возвращает AddExternalCodeChunk(TEXT("DecalColor"))
```

<a id="sym-1333007"></a>

## FHLSLMaterialTranslator::DecalLifetimeOpacity

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8081 · function

```
int32 FHLSLMaterialTranslator::DecalLifetimeOpacity()
```

AST · строки 8081–8084

```
8083 Возвращает AddExternalCodeChunk(TEXT("DecalLifetimeOpacity"))
```

<a id="sym-1333008"></a>

## FHLSLMaterialTranslator::PixelDepth

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8086 · function

```
int32 FHLSLMaterialTranslator::PixelDepth()
```

AST · строки 8086–8103

```
8088 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Compute && ShaderFrequency != SF_Vertex)
8090   Возвращает Errorf(TEXT("Invalid node used in hull/domain shader input!"))
8093 Объявляет — FString FiniteCode = "GetPixelDepth(Parameters)";
8094 Если (IsAnalyticDerivEnabled())
8096   Объявляет — FString AnalyticCode = DerivativeAutogen.ConstructDeriv(TEXT("Parameters.ScreenPosition.w"), TEXT("Parameters.ScreenPosition_DDX.w"), TEXT("Parameters.ScreenPosition_DDY.w"), EDerivativeType::Float1);
8097   Возвращает AddCodeChunkInnerDeriv(*FiniteCode, *AnalyticCode, MCT_Float, false, EDerivativeStatus::Valid)
8099 Иначе
8101   Возвращает AddInlinedCodeChunk(MCT_Float, *FiniteCode)
```

<a id="sym-1333009"></a>

## FHLSLMaterialTranslator::GetScreenAlignedUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8106 · function

```
int32 FHLSLMaterialTranslator::GetScreenAlignedUV(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

AST · строки 8106–8125

```
8108 Если (bUseOffset)
8110   Возвращает AddCodeChunk(MCT_Float2, TEXT("CalcScreenUVFromOffsetFraction(GetScreenPosition(Parameters), %s)"), *GetParameterCode(Offset))
8112 Иначе
8112   Если (ViewportUV != INDEX_NONE)
8114     Объявляет — int32 BufferUV = AddCodeChunk(MCT_Float2, TEXT("MaterialFloat2(ViewportUVToBufferUV(%s))"), *CoerceParameter(ViewportUV, MCT_Float2));
8116     Объявляет — EMaterialDomain MaterialDomain = Material->GetMaterialDomain();
8117     Объявляет — int32 Min = AddInlinedCodeChunkZeroDeriv(MCT_Float2, MaterialDomain == MD_Surface ? TEXT("ResolvedView.BufferBilinearUVMinMax.xy") : TEXT("View.BufferBilinearUVMinMax.xy"));
8118     Объявляет — int32 Max = AddInlinedCodeChunkZeroDeriv(MCT_Float2, MaterialDomain == MD_Surface ? TEXT("ResolvedView.BufferBilinearUVMinMax.zw") : TEXT("View.BufferBilinearUVMinMax.zw"));
8119     Возвращает Clamp(BufferUV, Min, Max)
8121   Иначе
8123     Возвращает AddInlinedCodeChunk(MCT_Float2, TEXT("ScreenAlignedPosition(GetScreenPosition(Parameters))"))
```

<a id="sym-1333010"></a>

## FHLSLMaterialTranslator::SceneDepth

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8127 · function

```
int32 FHLSLMaterialTranslator::SceneDepth(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

AST · строки 8127–8157

```
8129 Если (ShaderFrequency == SF_Vertex && IsMobilePlatform(Platform) && (MobileAllowFramebufferFetch(Platform) && !MobileUsesFullDepthPrepass(Platform)))
8133   Возвращает Errorf(TEXT("Cannot read scene depth from the vertex shader with the Mobile feature level"))
8136 Если (Material->IsTranslucencyWritingVelocity())
8138   Возвращает Errorf(TEXT("Translucenct material with 'Output Velocity' enabled will write to depth buffer, therefore cannot read from depth buffer at the same time."))
8141 Если (Offset == INDEX_NONE && bUseOffset)
8143   Возвращает INDEX_NONE
8146 Записывает в bUsesSceneDepth значение true
8147 Вызывает AddEstimatedTextureSample()
8149 Объявляет — FString UserDepthCode("CalcSceneDepth(%s)");
8150 Объявляет — int32 TexCoordCode = GetScreenAlignedUV(Offset, ViewportUV, bUseOffset);
8152 Возвращает AddCodeChunk( MCT_Float, *UserDepthCode, *GetParameterCode(TexCoordCode) )
```

<a id="sym-1333011"></a>

## FHLSLMaterialTranslator::SceneTextureLookup

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8160 · function

```
int32 FHLSLMaterialTranslator::SceneTextureLookup(int32 ViewportUV,uint32 InSceneTextureId,bool bFiltered,bool bClamped,bool bUnused)
```

AST · строки 8160–8248

```
8162 Объявляет — ESceneTextureId SceneTextureId = (ESceneTextureId)InSceneTextureId;
8165 Объявляет — const bool bHasSingleLayerWaterSM = GetMaterialShadingModels().HasShadingModel(MSM_SingleLayerWater);
8166 Если (bHasSingleLayerWaterSM && SceneTextureId != PPI_CustomDepth && SceneTextureId != PPI_CustomStencil)
8168   Возвращает Error(TEXT("Only custom depth and custom stencil can be sampled with SceneTexture when used with the Single Layer Water shading model."))
8171 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Vertex)
8174   Возвращает NonPixelShaderExpressionError()
8177 Если (SceneTextureId == PPI_DecalMask)
8179   Возвращает Error(TEXT("Decal Mask bit was moved from GBuffer to the Stencil Buffer for performance optimisation so therefore no longer available."))
8182 Вызывает UseSceneTextureId(SceneTextureId, true)
8184 Если (bUnused)
8189   Возвращает Constant4(0.0f, 0.0f, 0.0f, 0.0f)
8192 Объявляет — FString SceneTextureIdString = UE::MaterialTranslatorUtils::SceneTextureIdToHLSLString(SceneTextureId);
8194 Объявляет — int32 BufferUV;
8195 Если (ViewportUV != INDEX_NONE)
8197   Записывает в BufferUV значение AddCodeChunk(MCT_Float2, TEXT("ClampSceneTextureUV(ViewportUVToSceneTextureUV(%s, %s), %s)"), *CoerceParameter(ViewportUV, MCT_Float2), *SceneTextureIdString, *SceneTextureIdString)
8201 Иначе
8203   Если (bClamped)
8205     Записывает в BufferUV значение AddInlinedCodeChunk(MCT_Float2, TEXT("ClampSceneTextureUV(GetDefaultSceneTextureUV(Parameters, %s), %s)"), *SceneTextureIdString, *SceneTextureIdString)
8207   Иначе
8209     Записывает в BufferUV значение AddInlinedCodeChunk(MCT_Float2, TEXT("GetDefaultSceneTextureUV(Parameters, %s)"), *SceneTextureIdString)
8213 Вызывает AddEstimatedTextureSample()
8215 Объявляет — int32 LookUp = INDEX_NONE;
8217 Если (FeatureLevel >= ERHIFeatureLevel::SM5)
8219   Записывает в LookUp значение AddCodeChunk( MCT_Float4, TEXT("SceneTextureLookup(%s, %s, %s)"), *CoerceParameter(BufferUV, MCT_Float2), *SceneTextureIdString, bFiltered ? TEXT("true") : TEXT("false") )
8225 Иначе
8227   Записывает в LookUp значение AddCodeChunk(MCT_Float4, TEXT("MobileSceneTextureLookup(Parameters, %s, %s)"), *SceneTextureIdString, *CoerceParameter(BufferUV, MCT_Float2))
8235 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateTranslatorData.SubstrateCompilationContext[SubstrateTranslatorData.CurrentSubstrateCompilationContext];
8235 Операция — ;
8236 Записывает в SubstrateCtx.SubstrateMaterialComplexity.bIsSimple значение false
8237 Записывает в SubstrateCtx.SubstrateMaterialComplexity.bIsSingle значение false
8239 Если (((SceneTextureId >= PPI_PostProcessInput0 && SceneTextureId <= PPI_PostProcessInput6) || (SceneTextureId >= PPI_UserSceneTexture0 && SceneTextureId <= PPI_UserSceneTexture6)) && Material->GetMaterialDomain() == MD_PostProcess && Material->GetBlendableLocation() != BL_SceneColorAfterTonemapping && !Material->GetDisablePreExposureScale())
8242   Возвращает AddInlinedCodeChunk(MCT_Float4, TEXT("(float4(View.OneOverPreExposure.xxx, 1) * %s)"), *CoerceParameter(LookUp, MCT_Float4))
8244 Иначе
8246   Возвращает LookUp
```

<a id="sym-1333012"></a>

## FHLSLMaterialTranslator::GetSceneTextureViewSize

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8250 · function

```
int32 FHLSLMaterialTranslator::GetSceneTextureViewSize(int32 SceneTextureId,bool InvProperty)
```

AST · строки 8250–8259

```
8252 Объявляет — FString SceneTextureIdString = UE::MaterialTranslatorUtils::SceneTextureIdToHLSLString((ESceneTextureId)SceneTextureId);
8254 Если (InvProperty)
8256   Возвращает AddCodeChunkZeroDeriv(MCT_Float2, TEXT("GetSceneTextureViewSize(%s).zw"), *SceneTextureIdString)
8258 Возвращает AddCodeChunkZeroDeriv(MCT_Float2, TEXT("GetSceneTextureViewSize(%s).xy"), *SceneTextureIdString)
```

<a id="sym-1333013"></a>

## FHLSLMaterialTranslator::UseSceneTextureId

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8262 · function

```
void FHLSLMaterialTranslator::UseSceneTextureId(ESceneTextureId SceneTextureId,bool bTextureLookup)
```

AST · строки 8262–8353

```
8264 Записывает в MaterialCompilationOutput.bNeedsSceneTextures значение true
8265 Вызывает MaterialCompilationOutput.SetIsSceneTextureUsed(SceneTextureId)
8267 Если (Material->GetMaterialDomain() == MD_DeferredDecal)
8269   Объявляет — const bool bSceneTextureSupportsDecal = SceneTextureId == PPI_SceneDepth || SceneTextureId == PPI_WorldNormal || SceneTextureId == PPI_CustomDepth || SceneTextureId == PPI_CustomStencil;
8270   Если (!bSceneTextureSupportsDecal)
8273     Вызывает Errorf(TEXT("Decals can only access SceneDepth, CustomDepth, CustomStencil, and WorldNormal."))
8276   Если (SceneTextureId == PPI_WorldNormal && IsMobilePlatform(Platform) && !IsMobileDeferredShadingEnabled(Platform))
8278     Вызывает Errorf(TEXT("Decals can only access WorldNormal when deferred shading is used."))
8281   Если (SceneTextureId == PPI_WorldNormal && Material->HasNormalConnected() && !IsUsingDBuffers(Platform))
8285     Вызывает Errorf(TEXT("Decals that read WorldNormal cannot output to normal at the same time. Enable DBuffer to support this."))
8289 Если (SceneTextureId == PPI_SceneColor && Material->GetMaterialDomain() != MD_Surface)
8291   Если (Material->GetMaterialDomain() == MD_PostProcess)
8293     Вызывает Errorf(TEXT("SceneColor lookups are only available when MaterialDomain = Surface. PostProcessMaterials should use the SceneTexture PostProcessInput0."))
8295   Иначе
8297     Вызывает Errorf(TEXT("SceneColor lookups are only available when MaterialDomain = Surface."))
8301 Если (bTextureLookup)
8303   Записывает в bNeedsSceneTexturePostProcessInputs значение bNeedsSceneTexturePostProcessInputs || ((SceneTextureId >= PPI_PostProcessInput0 && SceneTextureId <= PPI_PostProcessInput6) || (SceneTextureId >= PPI_UserSceneTexture0 && SceneTextureId <= PPI_UserSceneTexture6) || SceneTextureId == PPI_Velocity || SceneTextureId == PPI_SceneColor)
8311 Если (SceneTextureId == PPI_SceneDepth && bTextureLookup)
8313   Записывает в bUsesSceneDepth значение true
8316 Объявляет — const bool bNeedsGBuffer = MaterialCompilationOutput.NeedsGBuffer();
8318 Если (bNeedsGBuffer)
8320   Объявляет — const bool bMobilePlatform = IsMobilePlatform(Platform);
8322   Если ((bMobilePlatform && !IsMobileDeferredShadingEnabled(Platform)) || (!bMobilePlatform && IsForwardShadingEnabled(Platform)))
8325     Вызывает Errorf(TEXT("GBuffer scene textures not available with forward shading (platform id %d)."), Platform)
8329   Если (bMobilePlatform && (!IsMobileDeferredShadingEnabled(Platform) || MobileAllowFramebufferFetch(Platform)))
8331     Если (Material->GetMaterialDomain() == MD_PostProcess)
8333       Вызывает Errorf(TEXT("GBuffer scene textures not available in post-processing with mobile shading (platform id %d)."), Platform)
8336     Если (Material->IsMobileSeparateTranslucencyEnabled())
8338       Вызывает Errorf(TEXT("GBuffer scene textures not available for separate translucency with mobile shading (platform id %d)."), Platform)
8343 Если (SceneTextureId == PPI_Velocity)
8345   Если (Material->GetMaterialDomain() != MD_PostProcess)
8347     Вызывает Errorf(TEXT("Velocity scene textures are only available in post process materials."))
```

<a id="sym-1333014"></a>

## FHLSLMaterialTranslator::SceneColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8355 · function

```
int32 FHLSLMaterialTranslator::SceneColor(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

AST · строки 8355–8386

```
8357 Если (Offset == INDEX_NONE && bUseOffset)
8359   Возвращает INDEX_NONE
8362 Если (ShaderFrequency != SF_Pixel)
8364   Возвращает NonPixelShaderExpressionError()
8367 Если (Material->GetMaterialDomain() != MD_Surface)
8369   Вызывает Errorf(TEXT("SceneColor lookups are only available when MaterialDomain = Surface."))
8372 Если (IsMobilePlatform(Platform) && !IsMobileDeferredShadingEnabled(Platform))
8374   Вызывает Errorf(TEXT("SceneColor lookups are only available when deferred shading is used"))
8377 Вызывает MaterialCompilationOutput.SetIsSceneTextureUsed(PPI_SceneColor)
8378 Вызывает AddEstimatedTextureSample()
8380 Объявляет — int32 ScreenUVCode = GetScreenAlignedUV(Offset, ViewportUV, bUseOffset);
8381 Возвращает AddCodeChunk( MCT_Float4, TEXT("DecodeSceneColorAndAlpharForMaterialNode(%s)"), *GetParameterCode(ScreenUVCode) )
```

<a id="sym-1333015"></a>

## FHLSLMaterialTranslator::DBufferTextureLookup

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8388 · function

```
int32 FHLSLMaterialTranslator::DBufferTextureLookup(int32 ViewportUV,uint32 DBufferTextureIndex)
```

AST · строки 8388–8412

```
8390 Если (Material->GetMaterialDomain() != MD_Surface || IsTranslucentBlendMode(Material->GetBlendMode()))
8392   Вызывает Errorf(TEXT("DBuffer scene textures are only available on opaque or masked surfaces."))
8395 Объявляет — int32 BufferUV = INDEX_NONE;
8396 Если (ViewportUV != INDEX_NONE)
8398   Записывает в BufferUV значение AddCodeChunk(MCT_Float2, TEXT("ClampSceneTextureUV(ViewportUVToBufferUV(%s), 0)"), *CoerceParameter(ViewportUV, MCT_Float2))
8400 Иначе
8402   Записывает в BufferUV значение AddInlinedCodeChunk(MCT_Float2, TEXT("GetDefaultSceneTextureUV(Parameters, 0)"))
8405 Вызывает MaterialCompilationOutput.SetIsDBufferTextureUsed(DBufferTextureIndex)
8408 Вызывает MaterialCompilationOutput.SetIsDBufferTextureLookupUsed(true)
8409 Вызывает AddEstimatedTextureSample()
8411 Возвращает AddCodeChunk(MCT_Float4, TEXT("MaterialExpressionDBufferTextureLookup(Parameters, %s, %d)"), *CoerceParameter(BufferUV, MCT_Float2), (int)DBufferTextureIndex)
```

<a id="sym-1333016"></a>

## FHLSLMaterialTranslator::PathTracingBufferTextureLookup

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8414 · function

```
int32 FHLSLMaterialTranslator::PathTracingBufferTextureLookup(int32 ViewportUV,uint32 PathTracingBufferTextureIndex)
```

AST · строки 8414–8435

```
8416 Если (Material->GetMaterialDomain() != MD_PostProcess)
8418   Вызывает Errorf(TEXT("Path tracing buffer textures are only available on post process material."))
8421 Объявляет — int32 BufferUV = INDEX_NONE;
8422 Если (ViewportUV != INDEX_NONE)
8424   Записывает в BufferUV значение ViewportUV
8426 Иначе
8428   Записывает в BufferUV значение AddInlinedCodeChunk(MCT_Float2, TEXT("GetDefaultPathTracingBufferTextureUV(Parameters, 0)"))
8431 Вызывает MaterialCompilationOutput.SetIsPathTracingBufferTextureUsed(PathTracingBufferTextureIndex)
8432 Вызывает AddEstimatedTextureSample()
8434 Возвращает AddCodeChunk(MCT_Float4, TEXT("MaterialExpressionPathTracingBufferTextureLookup(Parameters, %s, %d)"), *CoerceParameter(BufferUV, MCT_Float2), (int)PathTracingBufferTextureIndex)
```

<a id="sym-1333017"></a>

## FHLSLMaterialTranslator::Switch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8437 · function

```
int32 FHLSLMaterialTranslator::Switch(int32 SwitchValueInput,int32 DefaultInput,TArray<int32> & CompiledInputs)
```

AST · строки 8437–8538

```
8439 Если (SwitchValueInput == INDEX_NONE)
8441   Возвращает INDEX_NONE
8444 Если (DefaultInput == INDEX_NONE)
8446   Возвращает INDEX_NONE
8449 Если (CompiledInputs.Num() == 0)
8451   Возвращает INDEX_NONE
8454 Перебор — for (int32 Input : CompiledInputs)
8456   Если (Input == INDEX_NONE)
8458     Возвращает INDEX_NONE
8465 Объявляет — FMaterialUniformExpression* ExpressionSwitchValue = GetParameterUniformExpression(SwitchValueInput);
8466 Объявляет — EMaterialValueType SwitchValueType = GetParameterType(SwitchValueInput);
8467 Если (SwitchValueType == MCT_Float && ExpressionSwitchValue && ExpressionSwitchValue->IsConstant())
8469   Объявляет — FLinearColor Value;
8470   Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
8471   Вызывает ExpressionSwitchValue->GetNumberValue(DummyContext, Value)
8473   Цикл — for (int32 InputIndex = 0; InputIndex < CompiledInputs.Num(); ++InputIndex)
8475     Если (Value.R >= InputIndex && Value.R < InputIndex + 1)
8477       Возвращает CompiledInputs[InputIndex]
8480   Возвращает DefaultInput
8483 Объявляет — EMaterialValueType ResultType = GetParameterType(CompiledInputs[0]);
8484 Перебор — for (int32 Input : CompiledInputs)
8486   Записывает в ResultType значение GetArithmeticResultType(ResultType, GetParameterType(Input))
8489 Объявляет — FString SwitchCode;
8490 Объявляет — FString SwitchValueParameter = CoerceParameter(SwitchValueInput, MCT_Float);
8491 Объявляет — FString DefaultParameter = CoerceParameter(DefaultInput, ResultType);
8508 Ветка препроцессора — #if 1
8511   Цикл — for (int32 InputIndex = 0; InputIndex < CompiledInputs.Num(); ++InputIndex)
8513     Объявляет — FString InputParameter = CoerceParameter(CompiledInputs[InputIndex], ResultType);
8514     Обновляет SwitchCode операцией += с FString::Printf(TEXT("step(%f, floor(%s) + 0.5f) * step(floor(%s) + 0.5f, %f) * %s +"), float(InputIndex), *SwitchValueParameter, // If greater than the lower bound *SwitchValueParameter, float(InputIndex) + 1.0f, // and less than the upper bound parameters *InputParameter)
8519   Обновляет SwitchCode операцией += с FString::Printf(TEXT("(step(floor(%s) + 0.5f, %f) + step(%f, floor(%s) + 0.5f)) * %s"), *SwitchValueParameter, float(0), // If less than Zero, float(CompiledInputs.Num()), *SwitchValueParameter, // and greater than number of inputs, *DefaultParameter)
8523   Возвращает AddCodeChunk(ResultType, *SwitchCode)
8524   Ветка препроцессора — #else
8525     Объявляет — int32 ReturnValue = AddCodeChunk(ResultType, TEXT("0"));
8526     Объявляет — FString ReturnParameter = CoerceParameter(ReturnValue, ResultType);
8528     Обновляет SwitchCode операцией += с FString::Printf(TEXT("switch(%s){"), *SwitchValueParameter)
8529     Цикл — for (int32 InputIndex = 0; InputIndex < CompiledInputs.Num(); ++InputIndex)
8531       Объявляет — FString InputParameter = CoerceParameter(CompiledInputs[InputIndex], ResultType);
8532       Обновляет SwitchCode операцией += с FString::Printf(TEXT("case %d: %s = %s; break;"), InputIndex, *ReturnParameter, *InputParameter)
8534     Обновляет SwitchCode операцией += с FString::Printf(TEXT("default: %s = %s; }"), *ReturnParameter, *DefaultParameter)
8536     Возвращает AddCodeChunkInner(MCT_VoidStatement, EDerivativeStatus::NotAware, true, *SwitchCode)
```

<a id="sym-1333018"></a>

## FHLSLMaterialTranslator::Texture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8540 · function

```
int32 FHLSLMaterialTranslator::Texture(UTexture * InTexture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource,ETextureMipValueMode MipValueMode)
```

AST · строки 8540–8568

```
8542 Объявляет — EMaterialValueType ShaderType = InTexture->GetMaterialType();
8543 Записывает в TextureReferenceIndex значение Material->GetMatDefaultTextureIdx(InTexture)
8545 Ветка препроцессора — #if DO_CHECK
8547   Если (TextureReferenceIndex == INDEX_NONE)
8549     Объявляет — const TArray<TObjectPtr<UObject>>& ReferencedTextures = Material->GetMatDefaultTextures();
8550     Вызывает UE_LOGF(LogMaterial, Error, "Compiler->Texture() failed to find texture '%ls' in referenced list of size '%i':", *InTexture->GetName(), ReferencedTextures.Num())
8551     Цикл — for (int32 i = 0; i < ReferencedTextures.Num(); ++i)
8553       Вызывает UE_LOGF(LogMaterial, Error, "%i: '%ls'", i, ReferencedTextures[i] ? *ReferencedTextures[i]->GetName() : TEXT("nullptr"))
8557 Вызывает checkf(TextureReferenceIndex != INDEX_NONE, TEXT("Material expression called Compiler->Texture() without implementing UMaterialExpression::GetReferencedTexture properly"))
8559 Объявляет — const bool bVirtualTexturesEnabeled = UseVirtualTexturing(Platform);
8560 Объявляет — bool bVirtual = ShaderType == MCT_TextureVirtual;
8561 Если (bVirtualTexturesEnabeled == false && ShaderType == MCT_TextureVirtual)
8563   Записывает в bVirtual значение false
8564   Записывает в ShaderType значение MCT_Texture2D
8566 Объявляет — FAddUniformExpressionScope Scope(this);
8567 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionTexture(TextureReferenceIndex, SamplerType, SamplerSource, bVirtual),ShaderType,TEXT(""))
```

<a id="sym-1333019"></a>

## FHLSLMaterialTranslator::TextureParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8570 · function

```
int32 FHLSLMaterialTranslator::TextureParameter(FName ParameterName,UTexture * InDefaultValue,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource)
```

AST · строки 8570–8603

```
8572 Объявляет — UTexture* DefaultValue = InDefaultValue;
8575 Объявляет — FMaterialParameterMetadata Meta;
8576 Если (GetParameterOverrideValueForCurrentFunction(EMaterialParameterType::Texture, ParameterName, Meta))
8578   Записывает в DefaultValue значение Meta.Value.Texture
8581 Объявляет — EMaterialValueType ShaderType = DefaultValue->GetMaterialType();
8582 Записывает в TextureReferenceIndex значение Material->GetMatDefaultTextureIdx(DefaultValue)
8583 Если (TextureReferenceIndex == INDEX_NONE)
8585   Объявляет — FString TextureName;
8586   Вызывает DefaultValue->GetName(TextureName)
8587   Вызывает Errorf(TEXT("Could not resolve referenced texture '%s'."), *TextureName)
8588   Возвращает INDEX_NONE
8591 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
8592 Записывает в ParameterInfo.Name значение ParameterName
8594 Объявляет — const bool bVirtualTexturesEnabled = UseVirtualTexturing(Platform);
8595 Объявляет — bool bVirtual = ShaderType == MCT_TextureVirtual;
8596 Если (bVirtualTexturesEnabled == false && ShaderType == MCT_TextureVirtual)
8598   Записывает в bVirtual значение false
8599   Записывает в ShaderType значение MCT_Texture2D
8601 Объявляет — FAddUniformExpressionScope Scope(this);
8602 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionTextureParameter(ParameterInfo, TextureReferenceIndex, SamplerType, SamplerSource, bVirtual),ShaderType,TEXT(""))
```

<a id="sym-1333020"></a>

## FHLSLMaterialTranslator::TextureCollection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8605 · function

```
int32 FHLSLMaterialTranslator::TextureCollection(UTextureCollection * InTextureCollection,int32 & TextureCollectionReferenceIndex)
```

AST · строки 8605–8617

```
8607 Записывает в TextureCollectionReferenceIndex значение Material->GetReferencedTextureCollections().Find(InTextureCollection)
8608 Если (TextureCollectionReferenceIndex < 0)
8610   Возвращает INDEX_NONE
8613 Объявляет — const bool bIsVirtualCollection = InTextureCollection->IsVirtualCollection();
8615 Объявляет — FAddUniformExpressionScope Scope(this);
8616 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionTextureCollection(TextureCollectionReferenceIndex, UINT32_MAX, bIsVirtualCollection), MCT_TextureCollection, TEXT(""))
```

<a id="sym-1333021"></a>

## FHLSLMaterialTranslator::TextureCollectionParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8619 · function

```
int32 FHLSLMaterialTranslator::TextureCollectionParameter(FName ParameterName,UTextureCollection * InDefaultValue,int32 & TextureCollectionReferenceIndex)
```

AST · строки 8619–8646

```
8621 Объявляет — UTextureCollection* DefaultValue = InDefaultValue;
8624 Объявляет — FMaterialParameterMetadata Meta;
8625 Если (GetParameterOverrideValueForCurrentFunction(EMaterialParameterType::TextureCollection, ParameterName, Meta))
8627   Записывает в DefaultValue значение Meta.Value.TextureCollection
8630 Записывает в TextureCollectionReferenceIndex значение Material->GetReferencedTextureCollections().Find(DefaultValue)
8631 Если (TextureCollectionReferenceIndex == INDEX_NONE)
8633   Объявляет — FString TextureCollectionName;
8634   Вызывает DefaultValue->GetName(TextureCollectionName)
8635   Вызывает Errorf(TEXT("Could not resolve referenced texture collection '%s'."), *TextureCollectionName)
8636   Возвращает INDEX_NONE
8639 Объявляет — const bool bIsVirtualCollection = InDefaultValue->IsVirtualCollection();
8641 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
8642 Записывает в ParameterInfo.Name значение ParameterName
8644 Объявляет — FAddUniformExpressionScope Scope(this);
8645 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionTextureCollectionParameter(ParameterInfo, TextureCollectionReferenceIndex, UINT32_MAX, bIsVirtualCollection), MCT_TextureCollection, TEXT(""))
```

<a id="sym-1333022"></a>

## FHLSLMaterialTranslator::TextureCollectionCount

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8648 · function

```
int32 FHLSLMaterialTranslator::TextureCollectionCount(int32 InTextureCollectionCodeIndex)
```

AST · строки 8648–8684

```
8650 Если (ErrorUnlessFeatureLevelSupported(ERHIFeatureLevel::SM6) == INDEX_NONE)
8652   Возвращает INDEX_NONE
8655 Объявляет — const EMaterialValueType TextureType = GetParameterType(InTextureCollectionCodeIndex);
8656 Если (TextureType != MCT_TextureCollection)
8658   Возвращает Errorf(TEXT("TextureCollectionCount only available for Texture Collections, not %s"), DescribeType(TextureType))
8661 Объявляет — FMaterialUniformExpressionTextureCollection* TextureCollectionExpression = GetParameterUniformExpression(InTextureCollectionCodeIndex)->GetTextureCollectionUniformExpression();
8662 Если (!TextureCollectionExpression)
8664   Возвращает Errorf(TEXT("Expected a texture collection expression"))
8667 Если (TextureCollectionExpression->IsVirtualCollection())
8670   Вызывает AccessUniformExpression(InTextureCollectionCodeIndex)
8672   Возвращает AddCodeChunk( EMaterialValueType(MCT_UInt1), TEXT("GetIndirectVirtualTextureCount(GetIndirectVirtualTextureUniform(%s))"), *GetIndirectVirtualTextureUniformParameters(GetCurrentMaterialUniformBufferName(), TextureCollectionExpression->GetTextureCollectionTypePrefixIndex()) )
8679 Возвращает AddCodeChunk( EMaterialValueType(MCT_UInt1), TEXT("GetCountFromResourceCollection(%s)"), *GetParameterCode(InTextureCollectionCodeIndex) )
```

<a id="sym-1333023"></a>

## FHLSLMaterialTranslator::VirtualTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8686 · function

```
int32 FHLSLMaterialTranslator::VirtualTexture(URuntimeVirtualTexture * InTexture,int32 TextureLayerIndex,int32 PageTableLayerIndex,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

AST · строки 8686–8698

```
8688 Если (!UseVirtualTexturing(Platform))
8690   Возвращает INDEX_NONE
8693 Записывает в TextureReferenceIndex значение Material->GetMatDefaultTextureIdx(InTexture)
8694 Вызывает checkf(TextureReferenceIndex != INDEX_NONE, TEXT("Material expression called Compiler->VirtualTexture() without implementing UMaterialExpression::GetReferencedTexture properly"))
8696 Объявляет — FAddUniformExpressionScope Scope(this);
8697 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionTexture(TextureReferenceIndex, TextureLayerIndex, PageTableLayerIndex, SamplerType), MCT_TextureVirtual, TEXT(""))
```

<a id="sym-1333024"></a>

## FHLSLMaterialTranslator::VirtualTextureParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8700 · function

```
int32 FHLSLMaterialTranslator::VirtualTextureParameter(FName ParameterName,URuntimeVirtualTexture * InDefaultValue,int32 TextureLayerIndex,int32 PageTableLayerIndex,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

AST · строки 8700–8724

```
8702 Если (!UseVirtualTexturing(Platform))
8704   Возвращает INDEX_NONE
8707 Объявляет — URuntimeVirtualTexture* DefaultValue = InDefaultValue;
8710 Объявляет — FMaterialParameterMetadata Meta;
8711 Если (GetParameterOverrideValueForCurrentFunction(EMaterialParameterType::RuntimeVirtualTexture, ParameterName, Meta))
8713   Записывает в DefaultValue значение Meta.Value.RuntimeVirtualTexture
8716 Записывает в TextureReferenceIndex значение Material->GetMatDefaultTextureIdx(DefaultValue)
8717 Вызывает checkf(TextureReferenceIndex != INDEX_NONE, TEXT("Material expression called Compiler->VirtualTexture() without implementing UMaterialExpression::GetReferencedTexture properly"))
8719 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
8720 Записывает в ParameterInfo.Name значение ParameterName
8722 Объявляет — FAddUniformExpressionScope Scope(this);
8723 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionTextureParameter(ParameterInfo, TextureReferenceIndex, TextureLayerIndex, PageTableLayerIndex, SamplerType), MCT_TextureVirtual, TEXT(""))
```

<a id="sym-1333025"></a>

## FHLSLMaterialTranslator::VirtualTextureUniform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8726 · function

```
int32 FHLSLMaterialTranslator::VirtualTextureUniform(int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

AST · строки 8726–8730

```
8728 Объявляет — FAddUniformExpressionScope Scope(this);
8729 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionRuntimeVirtualTextureUniform(TextureIndex, VectorIndex), GetMaterialValueType(Type), TEXT(""))
```

<a id="sym-1333026"></a>

## FHLSLMaterialTranslator::VirtualTextureUniform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8732 · function

```
int32 FHLSLMaterialTranslator::VirtualTextureUniform(FName ParameterName,int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

AST · строки 8732–8739

```
8734 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
8735 Записывает в ParameterInfo.Name значение ParameterName
8737 Объявляет — FAddUniformExpressionScope Scope(this);
8738 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionRuntimeVirtualTextureUniform(ParameterInfo, TextureIndex, VectorIndex), GetMaterialValueType(Type), TEXT(""))
```

<a id="sym-1333027"></a>

## FHLSLMaterialTranslator::VirtualTextureWorldToUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8741 · function

```
int32 FHLSLMaterialTranslator::VirtualTextureWorldToUV(int32 WorldPositionIndex,int32 P0,int32 P1,int32 P2,EPositionOrigin PositionOrigin)
```

AST · строки 8741–8776

```
8743 Если (!UseVirtualTexturing(Platform) || WorldPositionIndex == INDEX_NONE || P0 == INDEX_NONE || P1 == INDEX_NONE || P2 == INDEX_NONE)
8745   Возвращает INDEX_NONE
8748 Объявляет — const EDerivativeStatus WorldPositionDerivStatus = GetDerivativeStatus(WorldPositionIndex);
8750 Объявляет — EMaterialValueType WorldPositionType = (EMaterialValueType)0;
8751 Выбор ветви — switch (PositionOrigin)
8753   Ветка EPositionOrigin::Absolute
8753     Записывает в WorldPositionType значение MCT_LWCVector3
8753     Выходит из ближайшего цикла или switch — break;
8754   Ветка EPositionOrigin::CameraRelative
8754     Записывает в WorldPositionType значение MCT_Float3
8754     Выходит из ближайшего цикла или switch — break;
8755   Ветка default
8755     Вызывает checkNoEntry()
8757 Объявляет — FString CodeFinite = FString::Printf(TEXT("VirtualTextureWorldToUV(%s, %s, %s, %s)"), *CoerceParameter(WorldPositionIndex, WorldPositionType), *GetParameterCode(P0), *GetParameterCode(P1), *GetParameterCode(P2));
8758 Если (IsAnalyticDerivEnabled() && IsDerivativeValid(WorldPositionDerivStatus))
8760   Если (WorldPositionDerivStatus == EDerivativeStatus::Valid)
8762     Записывает в WorldPositionIndex значение ValidCast(WorldPositionIndex, WorldPositionType)
8763     Объявляет — FString WorldPositionDeriv = GetParameterCodeDeriv(WorldPositionIndex, CompiledPDV_Analytic);
8764     Объявляет — FString CodeAnalytic = FString::Printf(TEXT("VirtualTextureWorldToUVDeriv(%s, %s, %s, %s)"), *WorldPositionDeriv, *GetParameterCode(P0), *GetParameterCode(P1), *GetParameterCode(P2));
8765     Возвращает AddCodeChunkInnerDeriv(*CodeFinite, *CodeAnalytic, MCT_Float2, false, EDerivativeStatus::Valid)
8767   Иначе
8769     Возвращает AddInlinedCodeChunkZeroDeriv(MCT_Float2, *CodeFinite)
8772 Иначе
8774   Возвращает AddInlinedCodeChunk(MCT_Float2, *CodeFinite)
```

<a id="sym-1333028"></a>

## FHLSLMaterialTranslator::VirtualTextureUnpack

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8778 · function

```
int32 FHLSLMaterialTranslator::VirtualTextureUnpack(int32 CodeIndex0,int32 CodeIndex1,int32 CodeIndex2,int32 P0,EVirtualTextureUnpackType UnpackType)
```

AST · строки 8778–8826

```
8780 Если (UnpackType == EVirtualTextureUnpackType::BaseColorYCoCg)
8782   Объявляет — FString SampleCode("VirtualTextureUnpackBaseColorYCoCg(%s)");
8783   Возвращает CodeIndex0 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float3, *SampleCode, *GetParameterCode(CodeIndex0))
8785 Иначе
8785   Если (UnpackType == EVirtualTextureUnpackType::NormalBC3)
8787     Объявляет — FString SampleCode("VirtualTextureUnpackNormalBC3(%s)");
8788     Возвращает CodeIndex1 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float3, *SampleCode, *GetParameterCode(CodeIndex1))
8790   Иначе
8790     Если (UnpackType == EVirtualTextureUnpackType::NormalBC5)
8792       Объявляет — FString SampleCode("VirtualTextureUnpackNormalBC5(%s)");
8793       Возвращает CodeIndex1 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float3, *SampleCode, *GetParameterCode(CodeIndex1))
8795     Иначе
8795       Если (UnpackType == EVirtualTextureUnpackType::NormalBC3BC3)
8797         Объявляет — FString SampleCode("VirtualTextureUnpackNormalBC3BC3(%s, %s)");
8798         Возвращает CodeIndex0 == INDEX_NONE || CodeIndex1 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float3, *SampleCode, *GetParameterCode(CodeIndex0), *GetParameterCode(CodeIndex1))
8800       Иначе
8800         Если (UnpackType == EVirtualTextureUnpackType::NormalBC5BC1)
8802           Объявляет — FString SampleCode("VirtualTextureUnpackNormalBC5BC1(%s, %s)");
8803           Возвращает CodeIndex1 == INDEX_NONE || CodeIndex2 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float3, *SampleCode, *GetParameterCode(CodeIndex1), *GetParameterCode(CodeIndex2))
8805         Иначе
8805           Если (UnpackType == EVirtualTextureUnpackType::HeightR16)
8807             Объявляет — FString SampleCode("VirtualTextureUnpackHeight(%s, %s)");
8808             Возвращает CodeIndex0 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float, *SampleCode, *GetParameterCode(CodeIndex0), *GetParameterCode(P0))
8810           Иначе
8810             Если (UnpackType == EVirtualTextureUnpackType::DisplacementR16)
8812               Объявляет — FString SampleCode("%s.r");
8813               Возвращает CodeIndex0 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float, *SampleCode, *GetParameterCode(CodeIndex0))
8815             Иначе
8815               Если (UnpackType == EVirtualTextureUnpackType::NormalBGR565)
8817                 Объявляет — FString SampleCode("VirtualTextureUnpackNormalBGR565(%s)");
8818                 Возвращает CodeIndex1 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float3, *SampleCode, *GetParameterCode(CodeIndex1))
8820 Если (UnpackType == EVirtualTextureUnpackType::BaseColorSRGB)
8822   Объявляет — FString SampleCode("VirtualTextureUnpackBaseColorSRGB(%s)");
8823   Возвращает CodeIndex0 == INDEX_NONE ? INDEX_NONE : AddCodeChunk(MCT_Float3, *SampleCode, *GetParameterCode(CodeIndex0))
8825 Возвращает CodeIndex0
```

<a id="sym-1333029"></a>

## FHLSLMaterialTranslator::VirtualTextureCustomData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8828 · function

```
int32 FHLSLMaterialTranslator::VirtualTextureCustomData()
```

AST · строки 8828–8837

```
8830 Если (bIsInRuntimeVirtualTextureOutput)
8833   Возвращает AddInlinedCodeChunkZeroDeriv(MCT_Float4, TEXT("GetRuntimeVirtualTextureCustomData()"))
8836 Возвращает Constant4(0, 0, 0, 0)
```

<a id="sym-1333030"></a>

## FHLSLMaterialTranslator::ExternalTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8839 · function

```
int32 FHLSLMaterialTranslator::ExternalTexture(const FGuid & ExternalTextureGuid)
```

AST · строки 8839–8850

```
8841 Объявляет — bool bOnlyInPixelShader = GetFeatureLevel() < ERHIFeatureLevel::SM5;
8843 Если (bOnlyInPixelShader && ShaderFrequency != SF_Pixel)
8845   Возвращает NonPixelShaderExpressionError()
8848 Объявляет — FAddUniformExpressionScope Scope(this);
8849 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExternalTexture(ExternalTextureGuid), MCT_TextureExternal, TEXT(""))
```

<a id="sym-1333031"></a>

## FHLSLMaterialTranslator::ExternalTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8852 · function

```
int32 FHLSLMaterialTranslator::ExternalTexture(UTexture * InTexture,int32 & TextureReferenceIndex)
```

AST · строки 8852–8866

```
8854 Объявляет — bool bOnlyInPixelShader = GetFeatureLevel() < ERHIFeatureLevel::SM5;
8856 Если (bOnlyInPixelShader && ShaderFrequency != SF_Pixel)
8858   Возвращает NonPixelShaderExpressionError()
8861 Записывает в TextureReferenceIndex значение Material->GetMatDefaultTextureIdx(InTexture)
8862 Вызывает checkf(TextureReferenceIndex != INDEX_NONE, TEXT("Material expression called Compiler->ExternalTexture() without implementing UMaterialExpression::GetReferencedTexture properly"))
8864 Объявляет — FAddUniformExpressionScope Scope(this);
8865 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExternalTexture(TextureReferenceIndex), MCT_TextureExternal, TEXT(""))
```

<a id="sym-1333032"></a>

## FHLSLMaterialTranslator::ExternalTextureParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8868 · function

```
int32 FHLSLMaterialTranslator::ExternalTextureParameter(FName ParameterName,UTexture * DefaultValue,int32 & TextureReferenceIndex)
```

AST · строки 8868–8881

```
8870 Объявляет — bool bOnlyInPixelShader = GetFeatureLevel() < ERHIFeatureLevel::SM5;
8872 Если (bOnlyInPixelShader && ShaderFrequency != SF_Pixel)
8874   Возвращает NonPixelShaderExpressionError()
8877 Записывает в TextureReferenceIndex значение Material->GetMatDefaultTextureIdx(DefaultValue)
8878 Вызывает checkf(TextureReferenceIndex != INDEX_NONE, TEXT("Material expression called Compiler->ExternalTextureParameter() without implementing UMaterialExpression::GetReferencedTexture properly"))
8879 Объявляет — FAddUniformExpressionScope Scope(this);
8880 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExternalTextureParameter(ParameterName, TextureReferenceIndex), MCT_TextureExternal, TEXT(""))
```

<a id="sym-1333033"></a>

## FHLSLMaterialTranslator::ExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8883 · function

```
int32 FHLSLMaterialTranslator::ExternalTextureCoordinateScaleRotation(int32 TextureReferenceIndex,TOptional<FName> ParameterName)
```

AST · строки 8883–8887

```
8885 Объявляет — FAddUniformExpressionScope Scope(this);
8886 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExternalTextureCoordinateScaleRotation(TextureReferenceIndex, ParameterName), MCT_Float4, TEXT(""))
```

<a id="sym-1333034"></a>

## FHLSLMaterialTranslator::ExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8888 · function

```
int32 FHLSLMaterialTranslator::ExternalTextureCoordinateScaleRotation(const FGuid & ExternalTextureGuid)
```

AST · строки 8888–8892

```
8890 Объявляет — FAddUniformExpressionScope Scope(this);
8891 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExternalTextureCoordinateScaleRotation(ExternalTextureGuid), MCT_Float4, TEXT(""))
```

<a id="sym-1333035"></a>

## FHLSLMaterialTranslator::ExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8893 · function

```
int32 FHLSLMaterialTranslator::ExternalTextureCoordinateOffset(int32 TextureReferenceIndex,TOptional<FName> ParameterName)
```

AST · строки 8893–8897

```
8895 Объявляет — FAddUniformExpressionScope Scope(this);
8896 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExternalTextureCoordinateOffset(TextureReferenceIndex, ParameterName), MCT_Float2, TEXT(""))
```

<a id="sym-1333036"></a>

## FHLSLMaterialTranslator::ExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8898 · function

```
int32 FHLSLMaterialTranslator::ExternalTextureCoordinateOffset(const FGuid & ExternalTextureGuid)
```

AST · строки 8898–8902

```
8900 Объявляет — FAddUniformExpressionScope Scope(this);
8901 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExternalTextureCoordinateOffset(ExternalTextureGuid), MCT_Float2, TEXT(""))
```

<a id="sym-1333037"></a>

## FHLSLMaterialTranslator::GetReferencedTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8904 · function

```
UObject * FHLSLMaterialTranslator::GetReferencedTexture(int32 Index)
```

Возвращает результат Material->GetMatDefaultTextureAtIdx с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8904–8907

```
8906 Возвращает Material->GetMatDefaultTextureAtIdx(Index)
```

<a id="sym-1333038"></a>

## FHLSLMaterialTranslator::GetReferencedTextureCollection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8909 · function

```
UTextureCollection * FHLSLMaterialTranslator::GetReferencedTextureCollection(int32 Index)
```

AST · строки 8909–8912

```
8911 Возвращает Material->GetReferencedTextureCollections()[Index]
```

<a id="sym-1333039"></a>

## FHLSLMaterialTranslator::StaticBool

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8914 · function

```
int32 FHLSLMaterialTranslator::StaticBool(bool bValue)
```

AST · строки 8914–8917

```
8916 Возвращает AddInlinedCodeChunk(MCT_StaticBool,(bValue ? TEXT("true") : TEXT("false")))
```

<a id="sym-1333040"></a>

## FHLSLMaterialTranslator::DynamicBoolParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8919 · function

```
int32 FHLSLMaterialTranslator::DynamicBoolParameter(FName ParameterName,bool bDefaultValue)
```

AST · строки 8919–8945

```
8922 Объявляет — bool bValue = bDefaultValue;
8924 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
8925 Записывает в ParameterInfo.Name значение ParameterName
8927 Объявляет — const UE::Shader::EValueType ValueType = GetShaderValueType(EMaterialParameterType::StaticSwitch);
8928 Объявляет — UE::Shader::FValue DefaultValue(bValue);
8930 Объявляет — const uint32* PrevDefaultOffset = DefaultUniformValues.Find(DefaultValue);
8931 Объявляет — uint32 DefaultOffset;
8932 Если (PrevDefaultOffset)
8934   Записывает в DefaultOffset значение *PrevDefaultOffset
8936 Иначе
8938   Записывает в DefaultOffset значение MaterialCompilationOutput.UniformExpressionSet.AddDefaultParameterValue(DefaultValue)
8939   Вызывает DefaultUniformValues.Add(DefaultValue, DefaultOffset)
8942 Объявляет — FAddUniformExpressionScope Scope(this);
8943 Объявляет — const int32 ParameterIndex = MaterialCompilationOutput.UniformExpressionSet.FindOrAddNumericParameter(EMaterialParameterType::StaticSwitch, ParameterInfo, DefaultOffset);
8944 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionStaticBoolParameter(ParameterInfo, ParameterIndex), MCT_Bool, TEXT(""))
```

<a id="sym-1333041"></a>

## FHLSLMaterialTranslator::StaticBoolParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8947 · function

```
int32 FHLSLMaterialTranslator::StaticBoolParameter(FName ParameterName,bool bDefaultValue)
```

AST · строки 8947–8965

```
8950 Объявляет — bool bValue = bDefaultValue;
8952 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
8953 Записывает в ParameterInfo.Name значение ParameterName
8955 Перебор — for (const FStaticSwitchParameter& Parameter : StaticParameters.StaticSwitchParameters)
8957   Если (Parameter.ParameterInfo == ParameterInfo)
8959     Записывает в bValue значение Parameter.Value
8960     Выходит из ближайшего цикла или switch — break;
8964 Возвращает StaticBool(bValue)
```

<a id="sym-1333042"></a>

## FHLSLMaterialTranslator::StaticComponentMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8967 · function

```
int32 FHLSLMaterialTranslator::StaticComponentMask(int32 Vector,FName ParameterName,bool bDefaultR,bool bDefaultG,bool bDefaultB,bool bDefaultA)
```

AST · строки 8967–8991

```
8970 Объявляет — bool bValueR = bDefaultR;
8971 Объявляет — bool bValueG = bDefaultG;
8972 Объявляет — bool bValueB = bDefaultB;
8973 Объявляет — bool bValueA = bDefaultA;
8975 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
8976 Записывает в ParameterInfo.Name значение ParameterName
8978 Перебор — for (const FStaticComponentMaskParameter& Parameter : StaticParameters.EditorOnly.StaticComponentMaskParameters)
8980   Если (Parameter.ParameterInfo == ParameterInfo)
8982     Записывает в bValueR значение Parameter.R
8983     Записывает в bValueG значение Parameter.G
8984     Записывает в bValueB значение Parameter.B
8985     Записывает в bValueA значение Parameter.A
8986     Выходит из ближайшего цикла или switch — break;
8990 Возвращает ComponentMask(Vector,bValueR,bValueG,bValueB,bValueA)
```

<a id="sym-1333043"></a>

## FHLSLMaterialTranslator::GetMaterialLayers

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8993 · function

```
const FMaterialLayersFunctions * FHLSLMaterialTranslator::GetMaterialLayers()
```

AST · строки 8993–8996

```
8995 Возвращает StaticParameters.bHasMaterialLayers ? &CachedMaterialLayers : nullptr
```

<a id="sym-1333044"></a>

## FHLSLMaterialTranslator::FeedbackMaterialLayersInstancedGraphFromCompilation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 8998 · function

```
void FHLSLMaterialTranslator::FeedbackMaterialLayersInstancedGraphFromCompilation(const FMaterialLayersFunctions * InLayers)
```

AST · строки 8998–9007

```
9000 Если (InLayers && StaticParameters.bHasMaterialLayers)
9002   Если (Material)
9004     Вызывает Material->FeedbackMaterialLayersInstancedGraphFromCompilation(InLayers)
```

<a id="sym-1333045"></a>

## FHLSLMaterialTranslator::GetStaticBoolValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9009 · function

```
bool FHLSLMaterialTranslator::GetStaticBoolValue(int32 BoolIndex,bool & bSucceeded)
```

AST · строки 9009–9030

```
9011 Записывает в bSucceeded значение true
9012 Если (BoolIndex == INDEX_NONE)
9014   Записывает в bSucceeded значение false
9015   Возвращает false
9018 Если (GetParameterType(BoolIndex) != MCT_StaticBool)
9020   Вызывает Errorf(TEXT("Failed to cast %s input to static bool type"), DescribeType(GetParameterType(BoolIndex)))
9021   Записывает в bSucceeded значение false
9022   Возвращает false
9025 Если (GetParameterCode(BoolIndex).Contains(TEXT("true")))
9027   Возвращает true
9029 Возвращает false
```

<a id="sym-1333046"></a>

## FHLSLMaterialTranslator::StaticTerrainLayerWeight

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9032 · function

```
int32 FHLSLMaterialTranslator::StaticTerrainLayerWeight(FName LayerName,int32 Default,bool bTextureArray)
```

AST · строки 9032–9104

```
9035 Объявляет — int32 WeightmapCode = INDEX_NONE;
9036 Объявляет — int32 NumWeightmapParameters = 0;
9037 Цикл — for(int32 ParameterIndex = 0;ParameterIndex < StaticParameters.EditorOnly.TerrainLayerWeightParameters.Num(); ++ParameterIndex)
9039   Объявляет — const FStaticTerrainLayerWeightParameter& Parameter = StaticParameters.EditorOnly.TerrainLayerWeightParameters[ParameterIndex];
9041   Если (Parameter.LayerName != LayerName)
9043     Переходит к следующей итерации — continue;
9046   Объявляет — int32 WeightmapIndex = Parameter.WeightmapIndex;
9048   Если (WeightmapIndex == INDEX_NONE)
9050     Переходит к следующей итерации — continue;
9053   Объявляет — FMaterialParameterInfo GlobalParameterInfo;
9054   Вызывает PushParameterOwner(GlobalParameterInfo)
9056   Объявляет — int32 UVIndex = TextureCoordinate(3, false, false);
9057   Объявляет — constexpr EMaterialSamplerType SamplerType = SAMPLERTYPE_Masks;
9058   Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
9059   Объявляет — int32 SampleCodeIndex = 0;
9061   Если (bTextureArray)
9063     Объявляет — int32 TextureArrayCodeIndex = TextureParameter(TEXT("WeightmapArray"), GEngine->WeightMapArrayPlaceholderTexture, TextureReferenceIndex, SamplerType);
9064     Объявляет — int32 ConstantSliceIndex = Constant(WeightmapIndex);
9065     Объявляет — int32 UVWIndex = AppendVector(UVIndex, ConstantSliceIndex);
9066     Записывает в SampleCodeIndex значение TextureSample(TextureArrayCodeIndex, UVWIndex, SamplerType, /*MipValue0Index = */INDEX_NONE, /*MipValue1Index = */INDEX_NONE, /*MipValueMode = */TMVM_None, /*SamplerSource = */SSM_TerrainWeightmapGroupSettings)
9068   Иначе
9070     Объявляет — FString WeightmapName = FString::Printf(TEXT("Weightmap%d"), WeightmapIndex);
9071     Объявляет — int32 TextureCodeIndex = TextureParameter(FName(*WeightmapName), GEngine->WeightMapPlaceholderTexture, TextureReferenceIndex, SamplerType);
9072     Записывает в SampleCodeIndex значение TextureSample(TextureCodeIndex, UVIndex, SamplerType, /*MipValue0Index = */INDEX_NONE, /*MipValue1Index = */INDEX_NONE, /*MipValueMode = */TMVM_None, /*SamplerSource = */SSM_TerrainWeightmapGroupSettings)
9075   Объявляет — FString LayerMaskName = FString::Printf(TEXT("LayerMask_%s"), *Parameter.LayerName.ToString());
9076   Объявляет — int32 CurrentWeightmapCode = Dot(SampleCodeIndex, VectorParameter(FName(*LayerMaskName), FLinearColor(1.f, 0.f, 0.f, 0.f)));
9078   Если (WeightmapCode == INDEX_NONE)
9080     Записывает в WeightmapCode значение CurrentWeightmapCode
9082   Иначе
9084     Записывает в WeightmapCode значение Add(WeightmapCode, CurrentWeightmapCode)
9087   Вызывает PopParameterOwner()
9088   Операция — ++NumWeightmapParameters
9091 Если ((NumWeightmapParameters == 0) && Material->IsPreview())
9093   Возвращает Default
9095 Иначе
9097   Если (NumWeightmapParameters > 1)
9099     Записывает в WeightmapCode значение Clamp(WeightmapCode, Constant(0.0), Constant(1.0))
9102   Возвращает WeightmapCode
```

<a id="sym-1333047"></a>

## FHLSLMaterialTranslator::ExternalCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9106 · function

```
int32 FHLSLMaterialTranslator::ExternalCode(const FMaterialExternalCodeDeclaration & InExternalCode)
```

Возвращает результат AddExternalCodeChunk с аргументами InExternalCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9106–9109

```
9108 Возвращает AddExternalCodeChunk(InExternalCode)
```

<a id="sym-1333048"></a>

## FHLSLMaterialTranslator::FontSignedDistanceData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9111 · function

```
int32 FHLSLMaterialTranslator::FontSignedDistanceData()
```

AST · строки 9111–9114

```
9113 Возвращает AddExternalCodeChunk(TEXT("FontSignedDistanceData"))
```

<a id="sym-1333049"></a>

## FHLSLMaterialTranslator::VertexColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9116 · function

```
int32 FHLSLMaterialTranslator::VertexColor()
```

AST · строки 9116–9130

```
9118 Обновляет bUsesVertexColor операцией |= с (ShaderFrequency != SF_Vertex)
9120 Объявляет — FString FiniteCode = "Parameters.VertexColor";
9121 Если (IsAnalyticDerivEnabled())
9123   Объявляет — FString AnalyticCode = DerivativeAutogen.ConstructDeriv(FiniteCode, TEXT("Parameters.VertexColor_DDX"), TEXT("Parameters.VertexColor_DDY"), EDerivativeType::Float4);
9124   Возвращает AddCodeChunkInnerDeriv(*FiniteCode, *AnalyticCode, MCT_Float4, false, EDerivativeStatus::Valid)
9126 Иначе
9128   Возвращает AddInlinedCodeChunk(MCT_Float4, *FiniteCode)
```

<a id="sym-1333050"></a>

## FHLSLMaterialTranslator::MeshPaintTextureCoordinateIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9132 · function

```
int32 FHLSLMaterialTranslator::MeshPaintTextureCoordinateIndex()
```

AST · строки 9132–9135

```
9134 Возвращает AddExternalCodeChunk(TEXT("MeshPaintTextureCoordinateIndex"))
```

<a id="sym-1333051"></a>

## FHLSLMaterialTranslator::MeshPaintTextureDescriptor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9137 · function

```
int32 FHLSLMaterialTranslator::MeshPaintTextureDescriptor()
```

AST · строки 9137–9140

```
9139 Возвращает AddExternalCodeChunk(TEXT("MeshPaintTextureDescriptor"))
```

<a id="sym-1333052"></a>

## FHLSLMaterialTranslator::MeshPaintTextureReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9142 · function

```
int32 FHLSLMaterialTranslator::MeshPaintTextureReplace(int32 Invalid,int32 Valid)
```

AST · строки 9142–9145

```
9144 Возвращает GenericSwitch(TEXT("GetMeshPaintTextureDescriptorIsValid(GetPrimitiveData(Parameters))"), Valid, Invalid)
```

<a id="sym-1333053"></a>

## FHLSLMaterialTranslator::PreSkinnedPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9147 · function

```
int32 FHLSLMaterialTranslator::PreSkinnedPosition()
```

AST · строки 9147–9150

```
9149 Возвращает AddExternalCodeChunk(TEXT("PreSkinnedPosition"))
```

<a id="sym-1333054"></a>

## FHLSLMaterialTranslator::PreSkinnedNormal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9152 · function

```
int32 FHLSLMaterialTranslator::PreSkinnedNormal()
```

AST · строки 9152–9155

```
9154 Возвращает AddExternalCodeChunk(TEXT("PreSkinnedNormal"))
```

<a id="sym-1333055"></a>

## FHLSLMaterialTranslator::VertexInterpolator

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9157 · function

```
int32 FHLSLMaterialTranslator::VertexInterpolator(uint32 InterpolatorIndex)
```

AST · строки 9157–9237

```
9159 Если (ShaderFrequency != SF_Pixel)
9161   Возвращает Errorf(TEXT("Custom interpolator outputs only available in pixel shaders."))
9164 Объявляет — UMaterialExpressionVertexInterpolator** InterpolatorPtr = CustomVertexInterpolators.FindByPredicate([InterpolatorIndex](const UMaterialExpressionVertexInterpolator* Item) { return Item && Item->InterpolatorIndex == InterpolatorIndex; });
9165 Если (InterpolatorPtr == nullptr)
9167   Возвращает Errorf(TEXT("Invalid custom interpolator index."))
9170 Записывает в MaterialCompilationOutput.bUsesVertexInterpolator значение true
9172 Объявляет — UMaterialExpressionVertexInterpolator* Interpolator = *InterpolatorPtr;
9173 Вызывает check(Interpolator->InterpolatorIndex == InterpolatorIndex)
9174 Вызывает check(Interpolator->InterpolatedType & MCT_Float)
9177 Объявляет — int32 InterpolatorSize = 0;
9178 Выбор ветви — switch (Interpolator->InterpolatedType)
9180   Ветка MCT_Float4
9180     Записывает в InterpolatorSize значение 4
9180     Выходит из ближайшего цикла или switch — break;
9181   Ветка MCT_Float3
9181     Записывает в InterpolatorSize значение 3
9181     Выходит из ближайшего цикла или switch — break;
9182   Ветка MCT_Float2
9182     Записывает в InterpolatorSize значение 2
9182     Выходит из ближайшего цикла или switch — break;
9183   Ветка default
9183     Записывает в InterpolatorSize значение 1
9184 Операция — ;
9186 Если (Interpolator->InterpolatorOffset == INDEX_NONE)
9188   Записывает в Interpolator->InterpolatorOffset значение CurrentCustomVertexInterpolatorOffset
9189   Обновляет CurrentCustomVertexInterpolatorOffset операцией += с InterpolatorSize
9191 Вызывает check(CurrentCustomVertexInterpolatorOffset != INDEX_NONE && Interpolator->InterpolatorOffset < CurrentCustomVertexInterpolatorOffset)
9194 Объявляет — const TCHAR* TypeName = HLSLTypeString(Interpolator->InterpolatedType);
9195 Объявляет — const TCHAR* Swizzle[2] = { TEXT("x"), TEXT("y") };
9196 Объявляет — const int32 Offset = Interpolator->InterpolatorOffset;
9199 Объявляет — FString ValueCode = FString::Printf(TEXT("%s(Parameters.TexCoords[VERTEX_INTERPOLATOR_%i_TEXCOORDS_X].%s"), TypeName, InterpolatorIndex, Swizzle[Offset%2]);
9200 Объявляет — FString DDXCode = FString::Printf(TEXT("%s(Parameters.TexCoords_DDX[VERTEX_INTERPOLATOR_%i_TEXCOORDS_X].%s"), TypeName, InterpolatorIndex, Swizzle[Offset%2]);
9201 Объявляет — FString DDYCode = FString::Printf(TEXT("%s(Parameters.TexCoords_DDY[VERTEX_INTERPOLATOR_%i_TEXCOORDS_X].%s"), TypeName, InterpolatorIndex, Swizzle[Offset%2]);
9202 Если (InterpolatorSize >= 2)
9204   Обновляет ValueCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords[VERTEX_INTERPOLATOR_%i_TEXCOORDS_Y].%s"), InterpolatorIndex, Swizzle[(Offset+1)%2])
9205   Обновляет DDXCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords_DDX[VERTEX_INTERPOLATOR_%i_TEXCOORDS_Y].%s"), InterpolatorIndex, Swizzle[(Offset+1)%2])
9206   Обновляет DDYCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords_DDY[VERTEX_INTERPOLATOR_%i_TEXCOORDS_Y].%s"), InterpolatorIndex, Swizzle[(Offset+1)%2])
9208   Если (InterpolatorSize >= 3)
9210     Обновляет ValueCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords[VERTEX_INTERPOLATOR_%i_TEXCOORDS_Z].%s"), InterpolatorIndex, Swizzle[(Offset+2)%2])
9211     Обновляет DDXCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords_DDX[VERTEX_INTERPOLATOR_%i_TEXCOORDS_Z].%s"), InterpolatorIndex, Swizzle[(Offset+2)%2])
9212     Обновляет DDYCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords_DDY[VERTEX_INTERPOLATOR_%i_TEXCOORDS_Z].%s"), InterpolatorIndex, Swizzle[(Offset+2)%2])
9214     Если (InterpolatorSize >= 4)
9216       Вызывает check(InterpolatorSize == 4)
9217       Обновляет ValueCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords[VERTEX_INTERPOLATOR_%i_TEXCOORDS_W].%s"), InterpolatorIndex, Swizzle[(Offset+3)%2])
9218       Обновляет DDXCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords_DDX[VERTEX_INTERPOLATOR_%i_TEXCOORDS_W].%s"), InterpolatorIndex, Swizzle[(Offset+3)%2])
9219       Обновляет DDYCode операцией += с FString::Printf(TEXT(", Parameters.TexCoords_DDY[VERTEX_INTERPOLATOR_%i_TEXCOORDS_W].%s"), InterpolatorIndex, Swizzle[(Offset+3)%2])
9224 Вызывает ValueCode.Append(TEXT(")"))
9225 Вызывает DDXCode.Append(TEXT(")"))
9226 Вызывает DDYCode.Append(TEXT(")"))
9228 Если (IsAnalyticDerivEnabled())
9230   Объявляет — FString AnalyticCode = DerivativeAutogen.ConstructDeriv(*ValueCode, *DDXCode, *DDYCode, GetDerivType(Interpolator->InterpolatedType));
9231   Возвращает AddCodeChunkInnerDeriv(*ValueCode, *AnalyticCode, Interpolator->InterpolatedType, false, EDerivativeStatus::Valid)
9233 Иначе
9235   Возвращает AddCodeChunk(Interpolator->InterpolatedType, *ValueCode)
```

<a id="sym-1333056"></a>

## FHLSLMaterialTranslator::VertexInterpolator::__anon261259150c02

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9164 · function

```
FHLSLMaterialTranslator::VertexInterpolator::__anon261259150c02(const UMaterialExpressionVertexInterpolator* Item)
```

Лямбда AST · строки 9164–9164

```
9164 Захват лямбды — [InterpolatorIndex]
9164 Возвращает Item && Item->InterpolatorIndex == InterpolatorIndex
```

<a id="sym-1333057"></a>

## FHLSLMaterialTranslator::CoerceConstantType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9239 · function

```
bool FHLSLMaterialTranslator::CoerceConstantType(FLinearColor SourceValue,EMaterialValueType SourceType,EMaterialValueType DestType,FLinearColor & OutResult)
```

AST · строки 9239–9248

```
9241 Объявляет — EMaterialCastFlags CastFlags = EMaterialCastFlags::ReplicateScalar;
9242 Если (DestType == MCT_Float || DestType == MCT_Float1 || DestType == MCT_LWCScalar)
9245   Обновляет CastFlags операцией |= с EMaterialCastFlags::AllowTruncate
9247 Возвращает CastConstantType(SourceValue, SourceType, DestType, CastFlags, OutResult)
```

<a id="sym-1333058"></a>

## FHLSLMaterialTranslator::CastConstantType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9250 · function

```
bool FHLSLMaterialTranslator::CastConstantType(FLinearColor SourceValue,EMaterialValueType SourceType,EMaterialValueType DestType,EMaterialCastFlags Flags,FLinearColor & OutResult)
```

AST · строки 9250–9307

```
9252 Объявляет — const bool bAllowTruncate = EnumHasAnyFlags(Flags, EMaterialCastFlags::AllowTruncate);
9253 Объявляет — const bool bAllowAppendZeroes = EnumHasAnyFlags(Flags, EMaterialCastFlags::AllowAppendZeroes);
9254 Объявляет — bool bReplicateScalar = EnumHasAnyFlags(Flags, EMaterialCastFlags::ReplicateScalar);
9257 Записывает в SourceType значение MakeNonLWCType(SourceType)
9258 Записывает в DestType значение MakeNonLWCType(DestType)
9261 Записывает в OutResult значение SourceValue
9263 Если (SourceType == DestType)
9265   Возвращает true
9267 Иначе
9267   Если (IsFloatNumericType(SourceType) && IsFloatNumericType(DestType))
9269     Объявляет — const uint32 NumSourceComponents = GetNumComponents(SourceType);
9270     Объявляет — const uint32 NumDestComponents = GetNumComponents(DestType);
9271     Если (NumSourceComponents != 1)
9273       Записывает в bReplicateScalar значение false
9275     Если (!bReplicateScalar && !bAllowAppendZeroes && NumDestComponents > NumSourceComponents)
9277       Вызывает Errorf(TEXT("Cannot cast from smaller type %s to larger type %s."), DescribeType(SourceType), DescribeType(DestType))
9278       Возвращает false
9280     Если (!bReplicateScalar && !bAllowTruncate && NumDestComponents < NumSourceComponents)
9282       Вызывает Errorf(TEXT("Cannot cast from larger type %s to smaller type %s."), DescribeType(SourceType), DescribeType(DestType))
9283       Возвращает false
9286     Объявляет — FString Result;
9287     Объявляет — uint32 NumComponents = 0u;
9288     Если (NumSourceComponents == NumDestComponents)
9290       Возвращает true
9292     Иначе
9292       Если (bReplicateScalar)
9294         Записывает в OutResult значение GetTypeMaskedValue(DestType, FLinearColor(SourceValue.R, SourceValue.R, SourceValue.R, SourceValue.R), nullptr)
9295         Возвращает true
9297       Иначе
9299         Записывает в OutResult значение GetTypeMaskedValue(DestType, SourceValue, nullptr)
9300         Возвращает true
9305 Вызывает Errorf(TEXT("Cannot cast between non-numeric types %s to %s."), DescribeType(SourceType), DescribeType(DestType))
9306 Возвращает false
```

<a id="sym-1333059"></a>

## FHLSLMaterialTranslator::GetConstParameterValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9309 · function

```
bool FHLSLMaterialTranslator::GetConstParameterValue(FMaterialUniformExpression * Expression,FLinearColor & OutConstValue)
```

AST · строки 9309–9319

```
9311 Если (Expression == nullptr || !Expression->IsConstant())
9313   Возвращает false
9316 Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
9317 Вызывает Expression->GetNumberValue(DummyContext, OutConstValue)
9318 Возвращает true
```

<a id="sym-1333060"></a>

## FHLSLMaterialTranslator::GetTypeMaskedValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9321 · function

```
FLinearColor FHLSLMaterialTranslator::GetTypeMaskedValue(EMaterialValueType Type,FLinearColor ConstValue,bool * OutSuccess)
```

AST · строки 9321–9354

```
9323 Объявляет — bool bValid = true;
9324 Объявляет — FLinearColor OutValue = ConstValue;
9325 Выбор ветви — switch (Type)
9327   Ветка MCT_Float
9328   Ветка MCT_Float1
9329   Ветка MCT_LWCScalar
9330     Записывает в OutValue значение FLinearColor(ConstValue.R, 0.0f, 0.0f, 0.0f)
9331     Выходит из ближайшего цикла или switch — break;
9332   Ветка MCT_Float2
9333   Ветка MCT_LWCVector2
9334     Записывает в OutValue значение FLinearColor(ConstValue.R, ConstValue.G, 0.0f, 0.0f)
9335     Выходит из ближайшего цикла или switch — break;
9336   Ветка MCT_Float3
9337   Ветка MCT_LWCVector3
9338     Записывает в OutValue значение FLinearColor(ConstValue.R, ConstValue.G, ConstValue.B, 0.0f)
9339     Выходит из ближайшего цикла или switch — break;
9340   Ветка MCT_Float4
9341   Ветка MCT_LWCVector4
9342     Записывает в OutValue значение ConstValue
9343     Выходит из ближайшего цикла или switch — break;
9344   Ветка default
9345     Записывает в bValid значение false
9348 Если (OutSuccess)
9350   Записывает в *OutSuccess значение bValid
9353 Возвращает OutValue
```

<a id="sym-1333061"></a>

## FHLSLMaterialTranslator::GetConstMaskedParameterValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9356 · function

```
bool FHLSLMaterialTranslator::GetConstMaskedParameterValue(EMaterialValueType Type,FMaterialUniformExpression * Expression,FLinearColor & OutConstValue)
```

AST · строки 9356–9371

```
9358 Если (Expression == nullptr || !Expression->IsConstant())
9360   Возвращает false
9363 Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
9365 Объявляет — FLinearColor ConstantValue;
9366 Вызывает Expression->GetNumberValue(DummyContext, ConstantValue)
9368 Объявляет — bool bValid;
9369 Записывает в OutConstValue значение GetTypeMaskedValue(Type, ConstantValue, &bValid)
9370 Возвращает bValid
```

<a id="sym-1333062"></a>

## FHLSLMaterialTranslator::LWCCastIfNeccessary

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9373 · function

```
int32 FHLSLMaterialTranslator::LWCCastIfNeccessary(EMaterialValueType ResultType,int32 ResultCode)
```

AST · строки 9373–9394

```
9375 Если (!IsNumericType(ResultType))
9377   Возвращает Error(TEXT("LWCCastIfNeccessary Cannot cast non numeric type"))
9380 Объявляет — EMaterialValueType CurrentType = GetType(ResultCode);
9381 Если (CurrentType == ResultType)
9383   Возвращает ResultCode
9386 Объявляет — EMaterialValueType ResultNonLWCType = MakeNonLWCType(ResultType);
9387 Объявляет — EMaterialValueType CurrentNonLWCType = MakeNonLWCType(CurrentType);
9389 Если (ResultNonLWCType == CurrentNonLWCType || ResultNonLWCType == MCT_Float || CurrentNonLWCType == MCT_Float)
9391   Возвращает ForceCast(ResultCode, ResultType)
9393 Возвращает Error(TEXT("LWCCastIfNeccessary can only cast between LWC and Non LWC types.  Current result has a different number of components than requested type"))
```

<a id="sym-1333063"></a>

## FHLSLMaterialTranslator::ConstResultValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9396 · function

```
int32 FHLSLMaterialTranslator::ConstResultValue(EMaterialValueType Type,FLinearColor ConstantValue)
```

AST · строки 9396–9421

```
9398 Объявляет — EMaterialValueType NonLWCType = MakeNonLWCType(Type);
9399 Объявляет — int32 Result;
9400 Выбор ветви — switch (NonLWCType)
9402   Ветка MCT_Float
9403   Ветка MCT_Float1
9404     Записывает в Result значение Constant(ConstantValue.R)
9405     Выходит из ближайшего цикла или switch — break;
9406   Ветка MCT_Float2
9407     Записывает в Result значение Constant2(ConstantValue.R, ConstantValue.G)
9408     Выходит из ближайшего цикла или switch — break;
9409   Ветка MCT_Float3
9410     Записывает в Result значение Constant3(ConstantValue.R, ConstantValue.G, ConstantValue.B)
9411     Выходит из ближайшего цикла или switch — break;
9412   Ветка MCT_Float4
9413     Записывает в Result значение Constant4(ConstantValue.R, ConstantValue.G, ConstantValue.B, ConstantValue.A)
9414     Выходит из ближайшего цикла или switch — break;
9415   Ветка default
9417     Возвращает INDEX_NONE
9420 Возвращает LWCCastIfNeccessary(Type, Result)
```

<a id="sym-1333064"></a>

## FHLSLMaterialTranslator::ConstResultValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9423 · function

```
int32 FHLSLMaterialTranslator::ConstResultValue(EMaterialValueType Type,float ConstantValue)
```

AST · строки 9423–9426

```
9425 Возвращает ConstResultValue(Type, FLinearColor(ConstantValue, ConstantValue, ConstantValue, ConstantValue))
```

<a id="sym-1333065"></a>

## FHLSLMaterialTranslator::ConstArithmeticResultValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9428 · function

```
int32 FHLSLMaterialTranslator::ConstArithmeticResultValue(int LeftEpression,int RightExpression,FLinearColor ConstantValue)
```

AST · строки 9428–9435

```
9430 Вызывает check(LeftEpression != INDEX_NONE)
9431 Вызывает check(RightExpression != INDEX_NONE)
9433 Объявляет — EMaterialValueType ResultType = GetArithmeticResultType(LeftEpression, RightExpression);
9434 Возвращает ConstResultValue(ResultType, ConstantValue)
```

<a id="sym-1333066"></a>

## FHLSLMaterialTranslator::ConstArithmeticResultValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9437 · function

```
int32 FHLSLMaterialTranslator::ConstArithmeticResultValue(int LeftEpression,int RightExpression,float ConstantValue)
```

AST · строки 9437–9444

```
9439 Вызывает check(LeftEpression != INDEX_NONE)
9440 Вызывает check(RightExpression != INDEX_NONE)
9442 Объявляет — EMaterialValueType ResultType = GetArithmeticResultType(LeftEpression, RightExpression);
9443 Возвращает ConstResultValue(ResultType, ConstantValue)
```

<a id="sym-1333067"></a>

## FHLSLMaterialTranslator::IsExpressionConstantValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9446 · function

```
bool FHLSLMaterialTranslator::IsExpressionConstantValue(int Code,float ConstantValue)
```

AST · строки 9446–9484

```
9448 Вызывает check(Code != INDEX_NONE)
9450 Объявляет — FLinearColor Value;
9451 Объявляет — FMaterialUniformExpression* Expression = GetParameterUniformExpression(Code);
9452 Если (GetConstParameterValue(Expression, Value))
9454   Объявляет — EMaterialValueType CodeType = (*CurrentScopeChunks)[Code].Type;
9455   Объявляет — int64_t ConstantValueInt = (int64_t)ConstantValue;
9457   Выбор ветви — switch (CodeType)
9459     Ветка MCT_Float
9460     Ветка MCT_Float1
9461       Возвращает Value.R == ConstantValue
9462     Ветка MCT_Float2
9463       Возвращает Value.R == ConstantValue && Value.G == ConstantValue
9464     Ветка MCT_Float3
9465       Возвращает Value.R == ConstantValue && Value.G == ConstantValue && Value.B == ConstantValue
9466     Ветка MCT_Float4
9467       Возвращает Value.R == ConstantValue && Value.G == ConstantValue && Value.B == ConstantValue && Value.A == ConstantValue
9468     Ветка MCT_Bool
9469     Ветка MCT_UInt
9470     Ветка MCT_UInt1
9471       Возвращает (int64_t)Value.R == ConstantValueInt
9472     Ветка MCT_UInt2
9473       Возвращает (int64_t)Value.R == ConstantValueInt && (int64_t)Value.G == ConstantValueInt
9474     Ветка MCT_UInt3
9475       Возвращает (int64_t)Value.R == ConstantValueInt && (int64_t)Value.G == ConstantValueInt && (int64_t)Value.B == ConstantValueInt
9476     Ветка MCT_UInt4
9477       Возвращает (int64_t)Value.R == ConstantValueInt && (int64_t)Value.G == ConstantValueInt && (int64_t)Value.B == ConstantValueInt && (int64_t)Value.A == ConstantValueInt
9478     Ветка default
9479       Возвращает false
9483 Возвращает false
```

<a id="sym-1333068"></a>

## FHLSLMaterialTranslator::Add

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9486 · function

```
int32 FHLSLMaterialTranslator::Add(int32 A,int32 B)
```

AST · строки 9486–9520

```
9488 Если (A == INDEX_NONE || B == INDEX_NONE)
9490   Возвращает INDEX_NONE
9493 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
9494 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(B);
9495 Объявляет — const EMaterialValueType ResultType = GetArithmeticResultType(A, B);
9496 Если (ExpressionA && ExpressionB)
9498   Объявляет — FAddUniformExpressionScope Scope(this);
9499   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(GetParameterUniformExpression(A), GetParameterUniformExpression(B), FMO_Add), ResultType, TEXT("(%s + %s)"), *GetParameterCode(A), *GetParameterCode(B))
9501 Иначе
9503   Если (IsAnalyticDerivEnabled())
9505     Возвращает DerivativeAutogen.GenerateExpressionFunc2(*this, FMaterialDerivativeAutogen::EFunc2::Add, A, B)
9507   Иначе
9509     Если (ResultType & MCT_LWCType)
9511       Вызывает AddLWCFuncUsage(ELWCFunctionKind::Add)
9512       Возвращает AddCodeChunk(ResultType, TEXT("WSAdd(%s, %s)"), *GetParameterCode(A), *GetParameterCode(B))
9514     Иначе
9516       Возвращает AddCodeChunk(ResultType, TEXT("(%s + %s)"), *GetParameterCode(A), *GetParameterCode(B))
```

<a id="sym-1333069"></a>

## FHLSLMaterialTranslator::Sub

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9522 · function

```
int32 FHLSLMaterialTranslator::Sub(int32 A,int32 B)
```

AST · строки 9522–9574

```
9524 Если (A == INDEX_NONE || B == INDEX_NONE)
9526   Возвращает INDEX_NONE
9529 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
9530 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(B);
9531 Объявляет — const EMaterialValueType ResultType = GetArithmeticResultType(A, B);
9532 Если (ExpressionA && ExpressionB)
9534   Объявляет — FAddUniformExpressionScope Scope(this);
9535   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(GetParameterUniformExpression(A), GetParameterUniformExpression(B), FMO_Sub), ResultType, TEXT("(%s - %s)"), *GetParameterCode(A), *GetParameterCode(B))
9537 Иначе
9539   Объявляет — int32 ResultCode = INDEX_NONE;
9541   Если (IsAnalyticDerivEnabled())
9543     Записывает в ResultCode значение DerivativeAutogen.GenerateExpressionFunc2(*this, FMaterialDerivativeAutogen::EFunc2::Sub, A, B)
9545   Иначе
9547     Если (ResultType & MCT_LWCType)
9549       Вызывает AddLWCFuncUsage(ELWCFunctionKind::Subtract)
9550       Записывает в ResultCode значение AddCodeChunk(ResultType, TEXT("WSSubtract(%s, %s)"), *GetParameterCode(A), *GetParameterCode(B))
9552     Иначе
9554       Записывает в ResultCode значение AddCodeChunk(ResultType, TEXT("(%s - %s)"), *GetParameterCode(A), *GetParameterCode(B))
9559   Объявляет — const EMaterialValueType AType = GetParameterType(A);
9560   Объявляет — const EMaterialValueType BType = GetParameterType(B);
9562   Объявляет — const bool bTruncateToFloat = (AType == BType) && IsLWCType(AType) && IsLWCType(BType);
9563   Если (bTruncateToFloat)
9565     Объявляет — const bool bAllowLWCTruncate = UE::MaterialTranslatorUtils::GetLWCTruncateMode() == 2;
9566     Если (bAllowLWCTruncate)
9568       Возвращает TruncateLWC(ResultCode)
9572   Возвращает ResultCode
```

<a id="sym-1333070"></a>

## FHLSLMaterialTranslator::Mul

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9576 · function

```
int32 FHLSLMaterialTranslator::Mul(int32 A,int32 B)
```

AST · строки 9576–9646

```
9578 Если (A == INDEX_NONE || B == INDEX_NONE)
9580   Возвращает INDEX_NONE
9583 Объявляет — const EMaterialValueType ResultType = GetArithmeticResultType(A, B);
9585 Если (ResultType == MCT_Unknown)
9587   Возвращает INDEX_NONE
9590 Объявляет — int32 ConstOneReturnValue = INDEX_NONE;
9593 Если (IsExpressionConstantValue(A, 0.0f) || IsExpressionConstantValue(B, 0.0f))
9595   Возвращает ConstArithmeticResultValue(A, B, 0.0)
9597 Иначе
9597   Если (IsExpressionConstantValue(A, 1.0f))
9599     Записывает в ConstOneReturnValue значение B
9601   Иначе
9601     Если (IsExpressionConstantValue(B, 1.0f))
9603       Записывает в ConstOneReturnValue значение A
9606 Если (ConstOneReturnValue != INDEX_NONE)
9608   Объявляет — int32 Return = ConstOneReturnValue;
9610   Цикл с условием — while (GetNumComponents(GetParameterType(Return)) < GetNumComponents(ResultType))
9612     Записывает в Return значение AppendVector(Return, ConstOneReturnValue)
9614   Возвращает LWCCastIfNeccessary(ResultType, Return)
9618 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
9619 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(B);
9620 Если (ExpressionA && ExpressionB)
9622   Если (ExpressionA->IsConstant() && ExpressionB->IsConstant())
9624     Объявляет — FLinearColor ValueA, ValueB;
9625     Вызывает GetConstParameterValue(ExpressionA, ValueA)
9626     Вызывает GetConstParameterValue(ExpressionB, ValueB)
9628     Объявляет — FLinearColor ConstantValue = ValueA * ValueB;
9629     Возвращает ConstResultValue(ResultType, ConstantValue)
9632   Объявляет — FAddUniformExpressionScope Scope(this);
9633   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(ExpressionA, ExpressionB, FMO_Mul),GetArithmeticResultType(A,B),TEXT("(%s * %s)"),*GetParameterCode(A),*GetParameterCode(B))
9635 Иначе
9637   Если (IsAnalyticDerivEnabled())
9639     Возвращает DerivativeAutogen.GenerateExpressionFunc2(*this,FMaterialDerivativeAutogen::EFunc2::Mul,A,B)
9641   Иначе
9643     Возвращает AddCodeChunk(GetArithmeticResultType(A,B),TEXT("(%s * %s)"),*GetParameterCode(A),*GetParameterCode(B))
```

<a id="sym-1333071"></a>

## FHLSLMaterialTranslator::Div

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9648 · function

```
int32 FHLSLMaterialTranslator::Div(int32 A,int32 B)
```

AST · строки 9648–9713

```
9650 Если (A == INDEX_NONE || B == INDEX_NONE)
9652   Возвращает INDEX_NONE
9655 Объявляет — const EMaterialValueType ResultType = GetArithmeticResultType(A, B);
9657 Если (IsExpressionConstantValue(A, 0.0f))
9659   Возвращает ConstArithmeticResultValue(A, B, 0.0)
9661 Иначе
9661   Если (IsExpressionConstantValue(B, 1.0f))
9663     Объявляет — int32 Return = A;
9665     Цикл с условием — while (GetNumComponents(GetParameterType(Return)) < GetNumComponents(ResultType))
9667       Записывает в Return значение AppendVector(Return, A)
9669     Возвращает LWCCastIfNeccessary(ResultType, Return)
9672 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
9673 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(B);
9674 Если (ExpressionA && ExpressionB)
9677   Если (ExpressionA->IsConstant() && ExpressionB->IsConstant() && !IsExpressionConstantValue(B, 0.0f))
9679     Объявляет — FLinearColor ValueA, ValueB;
9680     Вызывает GetConstParameterValue(ExpressionA, ValueA)
9681     Вызывает GetConstParameterValue(ExpressionB, ValueB)
9683     Объявляет — FLinearColor ConstantValue = ValueA / ValueB;
9684     Возвращает ConstResultValue(ResultType, ConstantValue)
9687   Объявляет — FAddUniformExpressionScope Scope(this);
9688   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(ExpressionA, ExpressionB, FMO_Div), GetArithmeticResultType(A, B), TEXT("(%s / %s)"), *GetParameterCode(A), *GetParameterCode(B))
9690 Иначе
9690   Если (ExpressionB && !ExpressionB->IsConstant())
9694     Объявляет — int32 RcpB;
9697     Объявляет — FAddUniformExpressionScope Scope(this);
9698     Записывает в RcpB значение AddUniformExpression(Scope, new FMaterialUniformExpressionRcp(ExpressionB), GetParameterType(B), TEXT("rcp(%s)"), *GetParameterCode(B))
9700     Возвращает Mul(A, RcpB)
9702   Иначе
9704     Если (IsAnalyticDerivEnabled())
9706       Возвращает DerivativeAutogen.GenerateExpressionFunc2(*this, FMaterialDerivativeAutogen::EFunc2::Div, A, B)
9708     Иначе
9710       Возвращает AddCodeChunk(GetArithmeticResultType(A, B), TEXT("(%s / %s)"), *GetParameterCode(A), *GetParameterCode(B))
```

<a id="sym-1333072"></a>

## FHLSLMaterialTranslator::Dot

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9715 · function

```
int32 FHLSLMaterialTranslator::Dot(int32 A,int32 B)
```

AST · строки 9715–9779

```
9717 Если (A == INDEX_NONE || B == INDEX_NONE)
9719   Возвращает INDEX_NONE
9722 Объявляет — EMaterialValueType TypeA = GetParameterType(A);
9723 Объявляет — EMaterialValueType TypeB = GetParameterType(B);
9725 Если (IsExpressionConstantValue(A, 0.0f) || IsExpressionConstantValue(B, 0.0f))
9727   Объявляет — EMaterialValueType ResultType = (IsLWCType(TypeA) || IsLWCType(TypeB)) ? MCT_LWCScalar : MCT_Float;
9728   Возвращает LWCCastIfNeccessary(ResultType, Constant(0.0f))
9731 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
9732 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(B);
9733 Если (ExpressionA && ExpressionB)
9735   Объявляет — FAddUniformExpressionScope Scope(this);
9736   Если (TypeA == MCT_Float && TypeB == MCT_Float)
9738     Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(ExpressionA,ExpressionB,FMO_Mul),MCT_Float,TEXT("(%s * %s)"),*GetParameterCode(A),*GetParameterCode(B))
9740   Иначе
9742     Если (TypeA == TypeB)
9744       Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(ExpressionA,ExpressionB,FMO_Dot,TypeA),MCT_Float,TEXT("dot(%s,%s)"),*GetParameterCode(A),*GetParameterCode(B))
9746     Иначе
9749       Если (TypeA == MCT_Float || (TypeB != MCT_Float && GetNumComponents(TypeA) > GetNumComponents(TypeB)))
9751         Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(ExpressionA,ExpressionB,FMO_Dot,TypeB),MCT_Float,TEXT("dot(%s,%s)"),*CoerceParameter(A, TypeB),*GetParameterCode(B))
9753       Иначе
9755         Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(ExpressionA,ExpressionB,FMO_Dot,TypeA),MCT_Float,TEXT("dot(%s,%s)"),*GetParameterCode(A),*CoerceParameter(B, TypeA))
9760 Иначе
9762   Если (IsAnalyticDerivEnabled())
9764     Возвращает DerivativeAutogen.GenerateExpressionFunc2(*this, FMaterialDerivativeAutogen::EFunc2::Dot, A, B)
9766   Иначе
9769     Если (TypeA == MCT_Float || (TypeB != MCT_Float && GetNumComponents(TypeA) > GetNumComponents(TypeB)))
9771       Возвращает AddCodeChunk(MCT_Float,TEXT("dot(%s, %s)"), *CoerceParameter(A, TypeB), *GetParameterCode(B))
9773     Иначе
9775       Возвращает AddCodeChunk(MCT_Float,TEXT("dot(%s, %s)"), *GetParameterCode(A), *CoerceParameter(B, TypeA))
```

<a id="sym-1333073"></a>

## FHLSLMaterialTranslator::Cross

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9781 · function

```
int32 FHLSLMaterialTranslator::Cross(int32 A,int32 B)
```

AST · строки 9781–9817

```
9783 Если (A == INDEX_NONE || B == INDEX_NONE)
9785   Возвращает INDEX_NONE
9787 Объявляет — EMaterialValueType ResultType = GetArithmeticResultType(A, B);
9789 Объявляет — int ComponentCount = GetNumComponents(ResultType);
9790 Объявляет — bool bIsValid = ComponentCount != 2 && ComponentCount != 1;
9792 Если (bIsValid && (IsExpressionConstantValue(A, 0.0f) || IsExpressionConstantValue(B, 0.0f)))
9794   Возвращает ConstArithmeticResultValue(A, B, 0.0f)
9797 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
9798 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(B);
9799 Если (ExpressionA && ExpressionB)
9801   Если (!bIsValid)
9803     Возвращает Errorf(TEXT("Cross product requires 3-component vector input."))
9806   Объявляет — FAddUniformExpressionScope Scope(this);
9807   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionFoldedMath(GetParameterUniformExpression(A),GetParameterUniformExpression(B),FMO_Cross,ResultType),MCT_Float3,TEXT("cross(%s,%s)"),*GetParameterCode(A),*GetParameterCode(B))
9809 Иначе
9809   Если (IsAnalyticDerivEnabled())
9811     Возвращает DerivativeAutogen.GenerateExpressionFunc2(*this, FMaterialDerivativeAutogen::EFunc2::Cross, A, B)
9813   Иначе
9815     Возвращает AddCodeChunk(MCT_Float3, TEXT("cross(%s,%s)"), *CoerceParameter(A, MCT_Float3), *CoerceParameter(B, MCT_Float3))
```

<a id="sym-1333074"></a>

## FHLSLMaterialTranslator::Power

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9819 · function

```
int32 FHLSLMaterialTranslator::Power(int32 Base,int32 Exponent)
```

AST · строки 9819–9888

```
9821 Если (Base == INDEX_NONE || Exponent == INDEX_NONE)
9823   Возвращает INDEX_NONE
9826 Объявляет — FMaterialUniformExpression* ExponentExpression = GetParameterUniformExpression(Exponent);
9827 Объявляет — FMaterialUniformExpression* BaseExpression = GetParameterUniformExpression(Base);
9832 Если (ExponentExpression && ExponentExpression->IsConstant())
9836   Если (GetArithmeticResultType(Base, Exponent) == MCT_Unknown)
9838     Возвращает INDEX_NONE
9841   Объявляет — int32 ConstantResult = INDEX_NONE;
9842   Если (IsExpressionConstantValue(Exponent, 1.0f))
9844     Записывает в ConstantResult значение Base
9846   Иначе
9846     Если (IsExpressionConstantValue(Exponent, 0.0f))
9848       Записывает в ConstantResult значение Constant(1.0f)
9850     Иначе
9850       Если (IsExpressionConstantValue(Base, 0.0f))
9852         Записывает в ConstantResult значение Constant(0.0f)
9855   Если (ConstantResult != INDEX_NONE)
9857     Объявляет — EMaterialValueType ConstResultType = GetParameterType(Base);
9858     Объявляет — int32 Return = ConstantResult;
9860     Цикл с условием — while (GetNumComponents(GetParameterType(Return)) < GetNumComponents(ConstResultType))
9862       Записывает в Return значение AppendVector(Return, ConstantResult)
9865     Если (GetNumComponents(GetParameterType(Return)) < GetNumComponents(ConstResultType))
9867       Объявляет — int32 NumChannels = GetNumComponents(ConstResultType);
9868       Записывает в Return значение ComponentMask(Return, true, NumChannels > 1, NumChannels > 2, NumChannels > 3)
9871     Возвращает LWCCastIfNeccessary(ConstResultType, Return)
9879 Если (IsAnalyticDerivEnabled())
9881   Возвращает DerivativeAutogen.GenerateExpressionFunc2(*this,FMaterialDerivativeAutogen::EFunc2::PowPositiveClamped,Base,Exponent)
9883 Иначе
9886   Возвращает AddCodeChunk(GetParameterType(Base),TEXT("PositiveClampedPow(%s,%s)"),*GetParameterCode(Base),*CoerceParameter(Exponent,MCT_Float))
```

<a id="sym-1333075"></a>

## FHLSLMaterialTranslator::Exponential

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9890 · function

```
int32 FHLSLMaterialTranslator::Exponential(int32 X)
```

AST · строки 9890–9910

```
9892 Если (X == INDEX_NONE)
9894   Возвращает INDEX_NONE
9897 Если (GetParameterUniformExpression(X))
9899   Объявляет — FAddUniformExpressionScope Scope(this);
9900   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExponential(GetParameterUniformExpression(X)), GetParameterType(X), TEXT("exp(%s)"), *GetParameterCode(X))
9902 Иначе
9902   Если (IsAnalyticDerivEnabled())
9904     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this, FMaterialDerivativeAutogen::EFunc1::Exp, X)
9906   Иначе
9908     Возвращает AddCodeChunk(GetParameterType(X), TEXT("exp(%s)"), *GetParameterCode(X))
```

<a id="sym-1333076"></a>

## FHLSLMaterialTranslator::Exponential2

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9912 · function

```
int32 FHLSLMaterialTranslator::Exponential2(int32 X)
```

AST · строки 9912–9932

```
9914 Если (X == INDEX_NONE)
9916   Возвращает INDEX_NONE
9919 Если (GetParameterUniformExpression(X))
9921   Объявляет — FAddUniformExpressionScope Scope(this);
9922   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionExponential2(GetParameterUniformExpression(X)), GetParameterType(X), TEXT("exp2(%s)"), *GetParameterCode(X))
9924 Иначе
9924   Если (IsAnalyticDerivEnabled())
9926     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this, FMaterialDerivativeAutogen::EFunc1::Exp2, X)
9928   Иначе
9930     Возвращает AddCodeChunk(GetParameterType(X), TEXT("exp2(%s)"), *GetParameterCode(X))
```

<a id="sym-1333077"></a>

## FHLSLMaterialTranslator::Logarithm

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9934 · function

```
int32 FHLSLMaterialTranslator::Logarithm(int32 X)
```

AST · строки 9934–9954

```
9936 Если (X == INDEX_NONE)
9938   Возвращает INDEX_NONE
9941 Если (GetParameterUniformExpression(X))
9943   Объявляет — FAddUniformExpressionScope Scope(this);
9944   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionLogarithm(GetParameterUniformExpression(X)), GetParameterType(X), TEXT("log(%s)"), *GetParameterCode(X))
9946 Иначе
9946   Если (IsAnalyticDerivEnabled())
9948     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this, FMaterialDerivativeAutogen::EFunc1::Log, X)
9950   Иначе
9952     Возвращает AddCodeChunk(GetParameterType(X), TEXT("log(%s)"), *GetParameterCode(X))
```

<a id="sym-1333078"></a>

## FHLSLMaterialTranslator::Logarithm2

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9956 · function

```
int32 FHLSLMaterialTranslator::Logarithm2(int32 X)
```

AST · строки 9956–9976

```
9958 Если (X == INDEX_NONE)
9960   Возвращает INDEX_NONE
9963 Если (GetParameterUniformExpression(X))
9965   Объявляет — FAddUniformExpressionScope Scope(this);
9966   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionLogarithm2(GetParameterUniformExpression(X)),GetParameterType(X),TEXT("log2(%s)"),*GetParameterCode(X))
9968 Иначе
9968   Если (IsAnalyticDerivEnabled())
9970     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this, FMaterialDerivativeAutogen::EFunc1::Log2, X)
9972   Иначе
9974     Возвращает AddCodeChunk(GetParameterType(X), TEXT("log2(%s)"), *GetParameterCode(X))
```

<a id="sym-1333079"></a>

## FHLSLMaterialTranslator::Logarithm10

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 9978 · function

```
int32 FHLSLMaterialTranslator::Logarithm10(int32 X)
```

AST · строки 9978–9998

```
9980 Если (X == INDEX_NONE)
9982   Возвращает INDEX_NONE
9985 Если (GetParameterUniformExpression(X))
9987   Объявляет — FAddUniformExpressionScope Scope(this);
9988   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionLogarithm10(GetParameterUniformExpression(X)),GetParameterType(X),TEXT("log10(%s)"),*GetParameterCode(X))
9990 Иначе
9990   Если (IsAnalyticDerivEnabled())
9992     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this, FMaterialDerivativeAutogen::EFunc1::Log10, X)
9994   Иначе
9996     Возвращает AddCodeChunk(GetParameterType(X), TEXT("log10(%s)"), *GetParameterCode(X))
```

<a id="sym-1333080"></a>

## FHLSLMaterialTranslator::SquareRoot

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10000 · function

```
int32 FHLSLMaterialTranslator::SquareRoot(int32 X)
```

AST · строки 10000–10023

```
10002 Если (X == INDEX_NONE)
10004   Возвращает INDEX_NONE
10007 Если (GetParameterUniformExpression(X))
10009   Объявляет — FAddUniformExpressionScope Scope(this);
10010   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionSquareRoot(GetParameterUniformExpression(X)),GetParameterType(X),TEXT("sqrt(%s)"),*GetParameterCode(X))
10012 Иначе
10014   Если (IsAnalyticDerivEnabled())
10016     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this,FMaterialDerivativeAutogen::EFunc1::Sqrt,X)
10018   Иначе
10020     Возвращает AddCodeChunk(GetParameterType(X),TEXT("sqrt(%s)"),*GetParameterCode(X))
```

<a id="sym-1333081"></a>

## FHLSLMaterialTranslator::Length

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10025 · function

```
int32 FHLSLMaterialTranslator::Length(int32 X)
```

AST · строки 10025–10048

```
10027 Если (X == INDEX_NONE)
10029   Возвращает INDEX_NONE
10032 Если (GetParameterUniformExpression(X))
10034   Объявляет — FAddUniformExpressionScope Scope(this);
10035   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionLength(GetParameterUniformExpression(X), GetParameterType(X)), MCT_Float, TEXT("length(%s)"), *GetParameterCode(X))
10037 Иначе
10039   Если (IsAnalyticDerivEnabled())
10041     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this, FMaterialDerivativeAutogen::EFunc1::Length, X)
10043   Иначе
10045     Возвращает AddCodeChunk(MCT_Float, TEXT("length(%s)"), *GetParameterCode(X))
```

<a id="sym-1333082"></a>

## FHLSLMaterialTranslator::Normalize

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10050 · function

```
int32 FHLSLMaterialTranslator::Normalize(int32 X)
```

AST · строки 10050–10075

```
10052 Если (X == INDEX_NONE)
10054   Возвращает INDEX_NONE
10057 Объявляет — const EMaterialValueType ResultType = MakeNonLWCType(GetParameterType(X));
10059 Если (GetParameterUniformExpression(X))
10061   Объявляет — FAddUniformExpressionScope Scope(this);
10062   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionNormalize(GetParameterUniformExpression(X)), ResultType, TEXT("normalize(%s)"), *GetParameterCode(X))
10064 Иначе
10066   Если (IsAnalyticDerivEnabled())
10068     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this, FMaterialDerivativeAutogen::EFunc1::Normalize, X)
10070   Иначе
10072     Возвращает AddCodeChunk(ResultType, TEXT("normalize(%s)"), *GetParameterCode(X))
```

<a id="sym-1333083"></a>

## FHLSLMaterialTranslator::Step

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10077 · function

```
int32 FHLSLMaterialTranslator::Step(int32 Y,int32 X)
```

AST · строки 10077–10141

```
10079 Если (X == INDEX_NONE || Y == INDEX_NONE)
10081   Возвращает INDEX_NONE
10084 Объявляет — FMaterialUniformExpression* ExpressionX = GetParameterUniformExpression(X);
10085 Объявляет — FMaterialUniformExpression* ExpressionY = GetParameterUniformExpression(Y);
10087 Объявляет — EMaterialValueType ResultType = GetArithmeticResultType(X, Y);
10090 Если (ExpressionX && ExpressionY)
10093   Если (ExpressionX == ExpressionY)
10095     Объявляет — const int32 EqualResult = 1.0f;
10096     Возвращает ConstResultValue(ResultType, EqualResult)
10099   Если (ExpressionX->IsConstant() && ExpressionY->IsConstant())
10101     Объявляет — FLinearColor ValueX, ValueY;
10102     Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
10103     Вызывает ExpressionX->GetNumberValue(DummyContext, ValueX)
10104     Вызывает ExpressionY->GetNumberValue(DummyContext, ValueY)
10106     Объявляет — float Red = ValueX.R >= ValueY.R ? 1 : 0;
10107     Если (ResultType == MCT_Float || ResultType == MCT_Float1)
10109       Возвращает Constant(Red)
10112     Объявляет — float Green = ValueX.G >= ValueY.G ? 1 : 0;
10113     Если (ResultType == MCT_Float2)
10115       Возвращает Constant2(Red, Green)
10118     Объявляет — float Blue = ValueX.B >= ValueY.B ? 1 : 0;
10119     Если (ResultType == MCT_Float3)
10121       Возвращает Constant3(Red, Green, Blue)
10124     Объявляет — float Alpha = ValueX.A >= ValueY.A ? 1 : 0;
10125     Если (ResultType == MCT_Float4)
10127       Возвращает Constant4(Red, Green, Blue, Alpha)
10132 Если (IsLWCType(ResultType))
10134   Вызывает AddLWCFuncUsage(ELWCFunctionKind::Other)
10135   Возвращает AddCodeChunkZeroDeriv(MakeNonLWCType(ResultType), TEXT("WSStep(%s,%s)"), *CoerceParameter(Y, ResultType), *CoerceParameter(X, ResultType))
10137 Иначе
10139   Возвращает AddCodeChunkZeroDeriv(ResultType, TEXT("step(%s,%s)"), *CoerceParameter(Y, ResultType), *CoerceParameter(X, ResultType))
```

<a id="sym-1333084"></a>

## FHLSLMaterialTranslator::SmoothStep

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10143 · function

```
int32 FHLSLMaterialTranslator::SmoothStep(int32 X,int32 Y,int32 A)
```

AST · строки 10143–10262

```
10145 Если (X == INDEX_NONE || Y == INDEX_NONE || A == INDEX_NONE)
10147   Возвращает INDEX_NONE
10150 Объявляет — FMaterialUniformExpression* ExpressionX = GetParameterUniformExpression(X);
10151 Объявляет — FMaterialUniformExpression* ExpressionY = GetParameterUniformExpression(Y);
10152 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
10153 Объявляет — bool bExpressionsAreEqual = false;
10166 Объявляет — EMaterialValueType ResultType = GetArithmeticResultType(X, Y);
10167 Записывает в ResultType значение GetArithmeticResultType(ResultType, GetParameterType(A))
10172 Объявляет — float EqualResult = 0.0f;
10174 Если (Y == A)
10176   Записывает в bExpressionsAreEqual значение true
10177   Записывает в EqualResult значение 1.0f
10181 Если (X == A)
10183   Записывает в bExpressionsAreEqual значение true
10184   Записывает в EqualResult значение 0.0f
10187 Если (bExpressionsAreEqual)
10189   Возвращает ConstResultValue(ResultType, EqualResult)
10194 Если (X == Y)
10196   Записывает в bExpressionsAreEqual значение true
10198 Иначе
10198   Если (ExpressionX && ExpressionY)
10200     Если (ExpressionX->IsConstant() && ExpressionY->IsConstant() && (*CurrentScopeChunks)[X].Type == (*CurrentScopeChunks)[Y].Type)
10202       Объявляет — FLinearColor ValueX, ValueY;
10203       Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
10204       Вызывает ExpressionX->GetNumberValue(DummyContext, ValueX)
10205       Вызывает ExpressionY->GetNumberValue(DummyContext, ValueY)
10207       Если (ValueX == ValueY)
10209         Записывает в bExpressionsAreEqual значение true
10214 Если (bExpressionsAreEqual)
10216   Возвращает Step(X, A)
10220 Если (ExpressionX && ExpressionY && ExpressionA && ExpressionX->IsConstant() && ExpressionY->IsConstant() && ExpressionA->IsConstant())
10222   Объявляет — FLinearColor ValueX, ValueY, ValueA;
10223   Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
10224   Вызывает ExpressionX->GetNumberValue(DummyContext, ValueX)
10225   Вызывает ExpressionY->GetNumberValue(DummyContext, ValueY)
10226   Вызывает ExpressionA->GetNumberValue(DummyContext, ValueA)
10228   Объявляет — float Red = FMath::SmoothStep(ValueX.R, ValueY.R, ValueA.R);
10229   Если (ResultType == MCT_Float || ResultType == MCT_Float1)
10231     Возвращает Constant(Red)
10234   Объявляет — float Green = FMath::SmoothStep(ValueX.G, ValueY.G, ValueA.G);
10235   Если (ResultType == MCT_Float2)
10237     Возвращает Constant2(Red, Green)
10240   Объявляет — float Blue = FMath::SmoothStep(ValueX.B, ValueY.B, ValueA.B);
10241   Если (ResultType == MCT_Float3)
10243     Возвращает Constant3(Red, Green, Blue)
10246   Объявляет — float Alpha = FMath::SmoothStep(ValueX.A, ValueY.A, ValueA.A);
10247   Если (ResultType == MCT_Float4)
10249     Возвращает Constant4(Red, Green, Blue, Alpha)
10253 Если (IsLWCType(ResultType))
10255   Вызывает AddLWCFuncUsage(ELWCFunctionKind::Other)
10256   Возвращает AddCodeChunk(MakeNonLWCType(ResultType), TEXT("WSSmoothStepDemote(%s,%s,%s)"), *CoerceParameter(X, ResultType), *CoerceParameter(Y, ResultType), *CoerceParameter(A, ResultType))
10258 Иначе
10260   Возвращает AddCodeChunk(ResultType, TEXT("smoothstep(%s,%s,%s)"), *CoerceParameter(X, ResultType), *CoerceParameter(Y, ResultType), *CoerceParameter(A, ResultType))
```

<a id="sym-1333085"></a>

## FHLSLMaterialTranslator::InvLerp

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10264 · function

```
int32 FHLSLMaterialTranslator::InvLerp(int32 X,int32 Y,int32 A)
```

AST · строки 10264–10365

```
10266 Если (X == INDEX_NONE || Y == INDEX_NONE || A == INDEX_NONE)
10268   Возвращает INDEX_NONE
10271 Объявляет — FMaterialUniformExpression* ExpressionX = GetParameterUniformExpression(X);
10272 Объявляет — FMaterialUniformExpression* ExpressionY = GetParameterUniformExpression(Y);
10273 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
10274 Объявляет — bool bExpressionsAreEqual = false;
10276 Объявляет — EMaterialValueType ResultType = GetParameterType(A);
10281 Объявляет — float EqualResult = 0.0f;
10283 Если (Y == A)
10285   Записывает в bExpressionsAreEqual значение true
10286   Записывает в EqualResult значение 1.0
10290 Если (X == A)
10292   Записывает в bExpressionsAreEqual значение true
10293   Записывает в EqualResult значение 0.0f
10296 Если (bExpressionsAreEqual)
10298   Возвращает ConstResultValue(ResultType, EqualResult)
10302 Если (X == Y)
10304   Записывает в bExpressionsAreEqual значение true
10306 Иначе
10306   Если (ExpressionX && ExpressionY)
10308     Если (ExpressionX->IsConstant() && ExpressionY->IsConstant() && (*CurrentScopeChunks)[X].Type == (*CurrentScopeChunks)[Y].Type)
10310       Объявляет — FLinearColor ValueX, ValueY;
10311       Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
10312       Вызывает ExpressionX->GetNumberValue(DummyContext, ValueX)
10313       Вызывает ExpressionY->GetNumberValue(DummyContext, ValueY)
10315       Если (ValueX == ValueY)
10317         Записывает в bExpressionsAreEqual значение true
10322 Если (bExpressionsAreEqual)
10324   Вызывает Error(TEXT("Div by Zero: InvLerp A == B."))
10328 Если (ExpressionX && ExpressionY && ExpressionA && ExpressionX->IsConstant() && ExpressionY->IsConstant() && ExpressionA->IsConstant())
10330   Объявляет — FLinearColor ValueX, ValueY, ValueA;
10331   Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
10332   Вызывает ExpressionX->GetNumberValue(DummyContext, ValueX)
10333   Вызывает ExpressionY->GetNumberValue(DummyContext, ValueY)
10334   Вызывает ExpressionA->GetNumberValue(DummyContext, ValueA)
10336   Объявляет — float Red = FMath::GetRangePct(ValueX.R, ValueY.R, ValueA.R);
10337   Если (ResultType == MCT_Float || ResultType == MCT_Float1)
10339     Возвращает Constant(Red)
10342   Объявляет — float Green = FMath::GetRangePct(ValueX.G, ValueY.G, ValueA.G);
10343   Если (ResultType == MCT_Float2)
10345     Возвращает Constant2(Red, Green)
10348   Объявляет — float Blue = FMath::GetRangePct(ValueX.B, ValueY.B, ValueA.B);
10349   Если (ResultType == MCT_Float3)
10351     Возвращает Constant3(Red, Green, Blue)
10354   Объявляет — float Alpha = FMath::GetRangePct(ValueX.A, ValueY.A, ValueA.A);
10355   Если (ResultType == MCT_Float4)
10357     Возвращает Constant4(Red, Green, Blue, Alpha)
10361 Объявляет — int32 Numerator = Sub(A, X);
10362 Объявляет — int32 Denominator = Sub(Y, X);
10364 Возвращает Div(Numerator, Denominator)
```

<a id="sym-1333086"></a>

## FHLSLMaterialTranslator::Lerp

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10367 · function

```
int32 FHLSLMaterialTranslator::Lerp(int32 X,int32 Y,int32 A)
```

AST · строки 10367–10476

```
10369 Если (X == INDEX_NONE || Y == INDEX_NONE || A == INDEX_NONE)
10371   Возвращает INDEX_NONE
10374 Объявляет — FMaterialUniformExpression* ExpressionX = GetParameterUniformExpression(X);
10375 Объявляет — FMaterialUniformExpression* ExpressionY = GetParameterUniformExpression(Y);
10376 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
10377 Объявляет — bool bExpressionsAreEqual = false;
10380 Если (X == Y)
10382   Записывает в bExpressionsAreEqual значение true
10384 Иначе
10384   Если (ExpressionX && ExpressionY)
10386     Если (ExpressionX->IsConstant() && ExpressionY->IsConstant() && (*CurrentScopeChunks)[X].Type == (*CurrentScopeChunks)[Y].Type)
10388       Объявляет — FLinearColor ValueX, ValueY;
10389       Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
10390       Вызывает ExpressionX->GetNumberValue(DummyContext, ValueX)
10391       Вызывает ExpressionY->GetNumberValue(DummyContext, ValueY)
10393       Если (ValueX == ValueY)
10395         Записывает в bExpressionsAreEqual значение true
10400 Если (bExpressionsAreEqual)
10402   Возвращает X
10405 Объявляет — EMaterialValueType ResultType = GetArithmeticResultType(X,Y);
10406 Объявляет — EMaterialValueType AlphaType = (*CurrentScopeChunks)[A].Type;
10408 Если (!IsPrimitiveType(AlphaType))
10410   Вызывает Errorf(TEXT("Lerp alpha argument is not primitive (it is '%s' instead)"), DescribeType(AlphaType))
10411   Возвращает INDEX_NONE
10414 Если ((AlphaType & MCT_Float) != 0 && ExpressionA && ExpressionA->IsConstant())
10417   Объявляет — FLinearColor AlphaValue;
10418   Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
10419   Вызывает ExpressionA->GetNumberValue(DummyContext, AlphaValue)
10421   Объявляет — const EMaterialValueType ResultFloatType = MakeNonLWCType(ResultType);
10422   Объявляет — const EMaterialValueType AlphaCastType = (ResultFloatType == AlphaType) ? ResultFloatType : MCT_Float1;
10424   Если (!CastConstantType(AlphaValue, AlphaCastType, ResultFloatType, EMaterialCastFlags::ReplicateScalar | EMaterialCastFlags::AllowTruncate, AlphaValue))
10426     Возвращает INDEX_NONE
10430   Записывает в AlphaValue значение GetTypeMaskedValue(ResultFloatType, AlphaValue, nullptr)
10431   Если (AlphaCastType == MCT_Float1 && ResultFloatType != MCT_Float1)
10433     Записывает в AlphaValue значение GetTypeMaskedValue(ResultFloatType, FLinearColor(AlphaValue.R, AlphaValue.R, AlphaValue.R, AlphaValue.R), nullptr)
10436   Объявляет — const FLinearColor ZeroValue = GetTypeMaskedValue(ResultFloatType, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), nullptr);
10437   Объявляет — const FLinearColor OneValue = GetTypeMaskedValue(ResultFloatType, FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), nullptr);
10439   Если (AlphaValue == ZeroValue)
10441     Возвращает X
10443   Иначе
10443     Если (AlphaValue == OneValue)
10445       Возвращает Y
10449   Если ((ResultType & MCT_Float) != 0 && ExpressionX && ExpressionY && ExpressionX->IsConstant() && ExpressionY->IsConstant())
10451     Объявляет — FLinearColor ValueX, ValueY;
10453     Вызывает ExpressionX->GetNumberValue(DummyContext, ValueX)
10454     Вызывает ExpressionY->GetNumberValue(DummyContext, ValueY)
10455     Если (!CastConstantType(ValueX, (*CurrentScopeChunks)[X].Type, ResultType, EMaterialCastFlags::ReplicateScalar, ValueX))
10457       Возвращает INDEX_NONE
10459     Если (!CastConstantType(ValueY, (*CurrentScopeChunks)[Y].Type, ResultType, EMaterialCastFlags::ReplicateScalar, ValueY))
10461       Возвращает INDEX_NONE
10463     Объявляет — FLinearColor ConstLerp = FMath::Lerp(ValueX, ValueY, AlphaValue);
10464     Возвращает ConstResultValue(ResultType, ConstLerp)
10468 Если (IsAnalyticDerivEnabled())
10470   Возвращает DerivativeAutogen.GenerateLerpFunc(*this, X, Y, A)
10472 Иначе
10474   Возвращает AddCodeChunk(ResultType,TEXT("lerp(%s, %s, %s)"),*CoerceParameter(X,ResultType),*CoerceParameter(Y,ResultType),*CoerceParameter(A,AlphaType))
```

<a id="sym-1333087"></a>

## FHLSLMaterialTranslator::Min

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10478 · function

```
int32 FHLSLMaterialTranslator::Min(int32 A,int32 B)
```

AST · строки 10478–10523

```
10480 Если (A == INDEX_NONE || B == INDEX_NONE)
10482   Возвращает INDEX_NONE
10485 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
10486 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(B);
10488 Если (ExpressionA && ExpressionB)
10490   Объявляет — FLinearColor ValueA, ValueB;
10491   Если (GetConstParameterValue(ExpressionA, ValueA) && GetConstParameterValue(ExpressionB, ValueB))
10493     Объявляет — EMaterialValueType TypeA = GetParameterType(A);
10494     Объявляет — EMaterialValueType TypeB = GetParameterType(B);
10495     Объявляет — FLinearColor Result;
10496     Если (!CoerceConstantType(ValueB, TypeB, TypeA, ValueB))
10498       Возвращает INDEX_NONE
10501     Записывает в Result.R значение FMath::Min(ValueA.R, ValueB.R)
10502     Записывает в Result.G значение FMath::Min(ValueA.G, ValueB.G)
10503     Записывает в Result.B значение FMath::Min(ValueA.B, ValueB.B)
10504     Записывает в Result.A значение FMath::Min(ValueA.A, ValueB.A)
10506     Возвращает ConstResultValue(TypeA, Result)
10509   Объявляет — FAddUniformExpressionScope Scope(this);
10510   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionMin(ExpressionA, ExpressionB),GetParameterType(A),TEXT("min(%s,%s)"),*GetParameterCode(A),*CoerceParameter(B,GetParameterType(A)))
10512 Иначе
10514   Если (IsAnalyticDerivEnabled())
10516     Возвращает DerivativeAutogen.GenerateExpressionFunc2(*this,FMaterialDerivativeAutogen::EFunc2::Min,A,B)
10518   Иначе
10520     Возвращает AddCodeChunk(GetParameterType(A),TEXT("min(%s,%s)"),*GetParameterCode(A),*CoerceParameter(B,GetParameterType(A)))
```

<a id="sym-1333088"></a>

## FHLSLMaterialTranslator::Max

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10525 · function

```
int32 FHLSLMaterialTranslator::Max(int32 A,int32 B)
```

AST · строки 10525–10570

```
10527 Если (A == INDEX_NONE || B == INDEX_NONE)
10529   Возвращает INDEX_NONE
10532 Объявляет — FMaterialUniformExpression* ExpressionA = GetParameterUniformExpression(A);
10533 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(B);
10535 Если (ExpressionA && ExpressionB)
10537   Объявляет — FLinearColor ValueA, ValueB;
10538   Если (GetConstParameterValue(ExpressionA, ValueA) && GetConstParameterValue(ExpressionB, ValueB))
10540     Объявляет — EMaterialValueType TypeA = GetParameterType(A);
10541     Объявляет — EMaterialValueType TypeB = GetParameterType(B);
10542     Объявляет — FLinearColor Result;
10543     Если (!CoerceConstantType(ValueB, TypeB, TypeA, ValueB))
10545       Возвращает INDEX_NONE
10548     Записывает в Result.R значение FMath::Max(ValueA.R, ValueB.R)
10549     Записывает в Result.G значение FMath::Max(ValueA.G, ValueB.G)
10550     Записывает в Result.B значение FMath::Max(ValueA.B, ValueB.B)
10551     Записывает в Result.A значение FMath::Max(ValueA.A, ValueB.A)
10553     Возвращает ConstResultValue(TypeA, Result)
10556   Объявляет — FAddUniformExpressionScope Scope(this);
10557   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionMax(ExpressionA, ExpressionB),GetParameterType(A),TEXT("max(%s,%s)"),*GetParameterCode(A),*CoerceParameter(B,GetParameterType(A)))
10559 Иначе
10561   Если (IsAnalyticDerivEnabled())
10563     Возвращает DerivativeAutogen.GenerateExpressionFunc2(*this,FMaterialDerivativeAutogen::EFunc2::Max,A,B)
10565   Иначе
10567     Возвращает AddCodeChunk(GetParameterType(A),TEXT("max(%s,%s)"),*GetParameterCode(A),*CoerceParameter(B,GetParameterType(A)))
```

<a id="sym-1333089"></a>

## FHLSLMaterialTranslator::Clamp

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10572 · function

```
int32 FHLSLMaterialTranslator::Clamp(int32 X,int32 A,int32 B)
```

AST · строки 10572–10622

```
10574 Если (X == INDEX_NONE || A == INDEX_NONE || B == INDEX_NONE)
10576   Возвращает INDEX_NONE
10579 Объявляет — FMaterialUniformExpression* UniformA = GetParameterUniformExpression(A);
10580 Объявляет — FMaterialUniformExpression* UniformB = GetParameterUniformExpression(B);
10581 Объявляет — FMaterialUniformExpression* UniformX = GetParameterUniformExpression(X);
10583 Объявляет — FLinearColor ValueA, ValueB, ValueX;
10584 Объявляет — bool AIsConst = GetConstParameterValue(UniformA, ValueA);
10585 Объявляет — bool BIsConst = GetConstParameterValue(UniformB, ValueB);
10586 Объявляет — bool XIsConst = GetConstParameterValue(UniformX, ValueX);
10588 Если ((AIsConst || BIsConst) && XIsConst)
10592   Объявляет — int32 AResult = Max(X, A);
10593   Возвращает Min(AResult, B)
10595 Иначе
10595   Если (AIsConst && BIsConst)
10598     Если (ValueA == FLinearColor(0.0f, 0.0f, 0.0f, 0.0f) && ValueB == FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
10600       Возвращает Saturate(X)
10604 Если (UniformX && UniformA && UniformB)
10606   Объявляет — FAddUniformExpressionScope Scope(this);
10607   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionClamp(UniformX, UniformA, UniformB), GetParameterType(X), TEXT("min(max(%s,%s),%s)"), *GetParameterCode(X), *CoerceParameter(A, GetParameterType(X)), *CoerceParameter(B, GetParameterType(X)))
10610 Если (IsAnalyticDerivEnabled())
10614   Объявляет — int32 MaxXA = DerivativeAutogen.GenerateExpressionFunc2(*this, FMaterialDerivativeAutogen::EFunc2::Max, X, A);
10615   Объявляет — int32 Result = DerivativeAutogen.GenerateExpressionFunc2(*this, FMaterialDerivativeAutogen::EFunc2::Min, MaxXA, B);
10616   Возвращает Result
10618 Иначе
10620   Возвращает AddCodeChunk(GetParameterType(X), TEXT("min(max(%s,%s),%s)"), *GetParameterCode(X), *CoerceParameter(A, GetParameterType(X)), *CoerceParameter(B, GetParameterType(X)))
```

<a id="sym-1333090"></a>

## FHLSLMaterialTranslator::Saturate

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10624 · function

```
int32 FHLSLMaterialTranslator::Saturate(int32 X)
```

AST · строки 10624–10658

```
10626 Если (X == INDEX_NONE)
10628   Возвращает INDEX_NONE
10631 Объявляет — FMaterialUniformExpression* UniformX = GetParameterUniformExpression(X);
10632 Объявляет — FLinearColor ValueX;
10634 Если (GetConstParameterValue(UniformX, ValueX))
10638   Объявляет — int32 AResult = Max(X, Constant(0.0f));
10639   Возвращает Min(AResult, Constant(1.0f))
10642 Если (UniformX)
10644   Объявляет — FAddUniformExpressionScope Scope(this);
10645   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionSaturate(UniformX),GetParameterType(X),TEXT("saturate(%s)"),*GetParameterCode(X))
10647 Иначе
10649   Если (IsAnalyticDerivEnabled())
10651     Возвращает DerivativeAutogen.GenerateExpressionFunc1(*this,FMaterialDerivativeAutogen::EFunc1::Saturate,X)
10653   Иначе
10655     Возвращает AddCodeChunk(GetParameterType(X),TEXT("saturate(%s)"),*GetParameterCode(X))
```

<a id="sym-1333091"></a>

## ComponentMaskLWC

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10660 · function

```
FString ComponentMaskLWC(const FString & SourceString,EMaterialValueType SourceType,EMaterialValueType ResultType,bool R,bool G,bool B,bool A)
```

AST · строки 10660–10706

```
10662 Объявляет — const TCHAR* ComponentAccess[] = { TEXT("WSGetX"), TEXT("WSGetY"), TEXT("WSGetZ"), TEXT("WSGetW"), };
10670 Объявляет — bool bNeedClosingParen = false;
10671 Объявляет — bool bNeedComma = false;
10672 Объявляет — FString Result;
10673 Если (ResultType != MCT_LWCScalar)
10675   Записывает в Result значение TEXT("MakeWSVector(")
10676   Записывает в bNeedClosingParen значение true
10678 Если (R)
10680   Обновляет Result операцией += с FString::Printf(TEXT("%s(%s)"), ComponentAccess[0], *SourceString)
10681   Записывает в bNeedComma значение true
10683 Если (G)
10685   Если (bNeedComma)
10685     Обновляет Result операцией += с TEXT(", ")
10686   Обновляет Result операцией += с FString::Printf(TEXT("%s(%s)"), ComponentAccess[SourceType == MCT_LWCScalar ? 0 : 1], *SourceString)
10687   Записывает в bNeedComma значение true
10689 Если (B)
10691   Если (bNeedComma)
10691     Обновляет Result операцией += с TEXT(", ")
10692   Обновляет Result операцией += с FString::Printf(TEXT("%s(%s)"), ComponentAccess[SourceType == MCT_LWCScalar ? 0 : 2], *SourceString)
10693   Записывает в bNeedComma значение true
10695 Если (A)
10697   Если (bNeedComma)
10697     Обновляет Result операцией += с TEXT(", ")
10698   Обновляет Result операцией += с FString::Printf(TEXT("%s(%s)"), ComponentAccess[SourceType == MCT_LWCScalar ? 0 : 3], *SourceString)
10699   Записывает в bNeedComma значение true
10701 Если (bNeedClosingParen)
10703   Обновляет Result операцией += с TEXT(")")
10705 Возвращает Result
```

<a id="sym-1333092"></a>

## FHLSLMaterialTranslator::VectorComponent

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10708 · function

```
int32 FHLSLMaterialTranslator::VectorComponent(int32 Vector,int32 Component)
```

AST · строки 10708–10728

```
10710 Если ((Vector == INDEX_NONE) || (Component == INDEX_NONE))
10712   Возвращает INDEX_NONE
10714 Объявляет — EMaterialValueType VectorType = GetParameterType(Vector);
10715 Объявляет — EMaterialValueType ComponentType = GetParameterType(Component);
10716 Если (!(VectorType & (MCT_Float2 | MCT_Float3 | MCT_Float4 | MCT_UInt2 | MCT_UInt3 | MCT_UInt4)))
10718   Возвращает Errorf(TEXT("Vector type is invalid (%s: %s) for VectorComponent instruction"), *GetParameterCode(Vector), DescribeType(VectorType))
10720 Если (!(ComponentType & (MCT_Float1 | MCT_UInt1)))
10722   Возвращает Errorf(TEXT("Component type is invalid (%s: %s) for VectorComponent instruction"), *GetParameterCode(Component), DescribeType(ComponentType))
10725 Объявляет — EMaterialValueType ResultType = (VectorType & MCT_Float ? MCT_Float1 : MCT_UInt1);
10727 Возвращает AddCodeChunk(ResultType, TEXT("%s[int(%s)]"), *GetParameterCode(Vector), *GetParameterCode(Component))
```

<a id="sym-1333093"></a>

## FHLSLMaterialTranslator::BitfieldExtract

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10730 · function

```
int32 FHLSLMaterialTranslator::BitfieldExtract(int32 Value,int32 BitOffset,int32 BitCount)
```

AST · строки 10730–10767

```
10732 Если ((Value == INDEX_NONE) || (BitOffset == INDEX_NONE) || (BitCount == INDEX_NONE))
10734   Возвращает INDEX_NONE
10736 Объявляет — EMaterialValueType ValueType = GetParameterType(Value);
10737 Объявляет — EMaterialValueType BitOffsetType = GetParameterType(BitOffset);
10738 Объявляет — EMaterialValueType BitCountType = GetParameterType(BitCount);
10739 Если (!(ValueType & (MCT_Float1 | MCT_UInt1)))
10741   Возвращает Errorf(TEXT("Value type is invalid (%s: %s) for BitfieldExtract instruction"), *GetParameterCode(Value), DescribeType(ValueType))
10743 Если (!(BitOffsetType & (MCT_Float1 | MCT_UInt1)))
10745   Возвращает Errorf(TEXT("BitOffset type is invalid (%s: %s) for BitfieldExtract instruction"), *GetParameterCode(BitOffset), DescribeType(BitOffsetType))
10747 Если (!(BitCountType & (MCT_Float1 | MCT_UInt1)))
10749   Возвращает Errorf(TEXT("BitCount type is invalid (%s: %s) for BitfieldExtract instruction"), *GetParameterCode(BitCount), DescribeType(BitCountType))
10752 Объявляет — int32 Mask_IDX = AddCodeChunk(MCT_UInt1, TEXT("~(0xffffffff << uint(%s))"), *GetParameterCode(BitCount));
10754 Объявляет — int32 IntValue_IDX = Value;
10755 Если (ValueType & MCT_Float1)
10757   Записывает в IntValue_IDX значение AddCodeChunk(MCT_UInt1, TEXT("asuint(%s)"), *GetParameterCode(Value))
10760 Объявляет — int32 IntBitOffset_IDX = BitOffset;
10761 Если (BitOffsetType & MCT_Float1)
10763   Записывает в IntBitOffset_IDX значение AddCodeChunk(MCT_UInt1, TEXT("uint(%s)"), *GetParameterCode(BitOffset))
10766 Возвращает AddCodeChunk(MCT_UInt1, TEXT("(%s >> %s) & %s"), *GetParameterCode(IntValue_IDX), *GetParameterCode(IntBitOffset_IDX), *GetParameterCode(Mask_IDX))
```

<a id="sym-1333094"></a>

## FHLSLMaterialTranslator::ComponentMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10769 · function

```
int32 FHLSLMaterialTranslator::ComponentMask(int32 Vector,bool R,bool G,bool B,bool A)
```

AST · строки 10769–10881

```
10771 Если (Vector == INDEX_NONE)
10773   Возвращает INDEX_NONE
10776 Объявляет — EMaterialValueType VectorType = GetParameterType(Vector);
10777 Объявляет — uint32 NumValidComponents = 0u;
10778 Если (VectorType & MCT_Float4)
10778   Записывает в NumValidComponents значение 4u
10779 Иначе
10779   Если (VectorType & MCT_Float3)
10779     Записывает в NumValidComponents значение 3u
10780   Иначе
10780     Если (VectorType & MCT_Float2)
10780       Записывает в NumValidComponents значение 2u
10781     Иначе
10781       Если (VectorType & MCT_Float1)
10781         Записывает в NumValidComponents значение 1u
10782       Иначе
10782         Если (VectorType == MCT_LWCScalar)
10782           Записывает в NumValidComponents значение 4u
10783         Иначе
10783           Если (VectorType == MCT_LWCVector2)
10783             Записывает в NumValidComponents значение 2u
10784           Иначе
10784             Если (VectorType == MCT_LWCVector3)
10784               Записывает в NumValidComponents значение 3u
10785             Иначе
10785               Если (VectorType == MCT_LWCVector4)
10785                 Записывает в NumValidComponents значение 4u
10787 Если ( (A && NumValidComponents < 4u) || (B && NumValidComponents < 3u) || (G && NumValidComponents < 2u) || (R && NumValidComponents < 1u))
10792   Возвращает Errorf(TEXT("Not enough components in (%s: %s) for component mask %u%u%u%u"),*GetParameterCode(Vector),DescribeType(VectorType),R,G,B,A)
10795 Объявляет — const bool bIsLWC = (VectorType & MCT_LWCType);
10796 Объявляет — EMaterialValueType ResultType;
10797 Выбор ветви — switch((R ? 1 : 0) + (G ? 1 : 0) + (B ? 1 : 0) + (A ? 1 : 0))
10799   Ветка 1
10799     Записывает в ResultType значение bIsLWC ? MCT_LWCScalar : MCT_Float
10799     Выходит из ближайшего цикла или switch — break;
10800   Ветка 2
10800     Записывает в ResultType значение bIsLWC ? MCT_LWCVector2 : MCT_Float2
10800     Выходит из ближайшего цикла или switch — break;
10801   Ветка 3
10801     Записывает в ResultType значение bIsLWC ? MCT_LWCVector3 : MCT_Float3
10801     Выходит из ближайшего цикла или switch — break;
10802   Ветка 4
10802     Записывает в ResultType значение bIsLWC ? MCT_LWCVector4 : MCT_Float4
10802     Выходит из ближайшего цикла или switch — break;
10803   Ветка default
10804     Возвращает Errorf(TEXT("Couldn't determine result type of component mask %u%u%u%u"),R,G,B,A)
10805 Операция — ;
10807 Объявляет — FString MaskString = FString::Printf(TEXT("%s%s%s%s"), R ? TEXT("r") : TEXT(""), // If VectorType is set to MCT_Float/MCT_LWCScalar which means it could be any of the float types, assume it is a float1 G ? ((VectorType == MCT_Float || VectorType == MCT_LWCScalar) ? TEXT("r") : TEXT("g")) : TEXT(""), B ? ((VectorType == MCT_Float || VectorType == MCT_LWCScalar) ? TEXT("r") : TEXT("b")) : TEXT(""), A ? ((VectorType == MCT_Float || VectorType == MCT_LWCScalar) ? TEXT("r") : TEXT("a")) : TEXT("") );
10815 Объявляет — auto* Expression = GetParameterUniformExpression(Vector);
10816 Если (Expression)
10818   Объявляет — int8 Mask[4] = {-1, -1, -1, -1};
10819   Цикл — for (int32 Index = 0; Index < MaskString.Len(); ++Index)
10821     Записывает в Mask[Index] значение SwizzleComponentToIndex(MaskString[Index])
10823   Объявляет — FAddUniformExpressionScope Scope(this);
10824   Возвращает AddUniformExpression( Scope, new FMaterialUniformExpressionComponentSwizzle(Expression, Mask[0], Mask[1], Mask[2], Mask[3]), ResultType, TEXT("%s.%s"), *GetParameterCode(Vector), *MaskString )
10834 Объявляет — FString SourceString = GetParameterCode(Vector);
10836 Объявляет — const EDerivativeStatus VectorDerivStatus = GetDerivativeStatus(Vector);
10837 Объявляет — FString CodeFinite;
10838 Если (bIsLWC)
10840   Записывает в CodeFinite значение ComponentMaskLWC(SourceString, VectorType, ResultType, R, G, B, A)
10842 Иначе
10844   Записывает в CodeFinite значение FString::Printf(TEXT("%s.%s"), *SourceString, *MaskString)
10847 Если (IsAnalyticDerivEnabled() && IsDerivativeValid(VectorDerivStatus))
10849   Объявляет — const FString VectorDeriv = GetParameterCodeDeriv(Vector, CompiledPDV_Analytic);
10851   Объявляет — FString CodeAnalytic;
10852   Если (VectorDerivStatus == EDerivativeStatus::Valid)
10854     Объявляет — FString ValueDeriv;
10855     Если (bIsLWC)
10857       Записывает в ValueDeriv значение ComponentMaskLWC(VectorDeriv + TEXT(".Value"), VectorType, ResultType, R, G, B, A)
10859     Иначе
10861       Записывает в ValueDeriv значение FString::Printf(TEXT("%s.Value.%s"), *VectorDeriv, *MaskString)
10864     Записывает в CodeAnalytic значение DerivativeAutogen.ConstructDeriv( ValueDeriv, FString::Printf(TEXT("%s.Ddx.%s"), *VectorDeriv, *MaskString), FString::Printf(TEXT("%s.Ddy.%s"), *VectorDeriv, *MaskString), GetDerivType(ResultType))
10870     Возвращает AddCodeChunkInnerDeriv(*CodeFinite, *CodeAnalytic, ResultType, false, EDerivativeStatus::Valid)
10872   Иначе
10874     Возвращает AddInlinedCodeChunkZeroDeriv(ResultType, *CodeFinite)
10877 Иначе
10879   Возвращает AddInlinedCodeChunk(ResultType, *CodeFinite)
```

<a id="sym-1333095"></a>

## FHLSLMaterialTranslator::AppendVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10883 · function

```
int32 FHLSLMaterialTranslator::AppendVector(int32 A,int32 B)
```

AST · строки 10883–10962

```
10885 Если (A == INDEX_NONE || B == INDEX_NONE)
10887   Возвращает INDEX_NONE
10890 Объявляет — const EMaterialValueType TypeA = GetParameterType(A);
10891 Объявляет — const EMaterialValueType TypeB = GetParameterType(B);
10892 Объявляет — const bool bIsLWC = IsLWCType(TypeA) || IsLWCType(TypeB);
10893 Объявляет — const int32 NumComponentsA = GetNumComponents(TypeA);
10894 Объявляет — const int32 NumComponentsB = GetNumComponents(TypeB);
10895 Объявляет — const int32 NumResultComponents = NumComponentsA + NumComponentsB;
10896 Если (NumResultComponents > 4)
10898   Возвращает Errorf(TEXT("Can't append %s to %s"), DescribeType(TypeA), DescribeType(TypeB))
10901 Объявляет — const EMaterialValueType ResultType = bIsLWC ? GetLWCVectorType(NumResultComponents) : GetVectorType(NumResultComponents);
10903 Если (GetParameterUniformExpression(A) && GetParameterUniformExpression(B))
10905   Объявляет — FAddUniformExpressionScope Scope(this);
10906   Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionAppendVector(GetParameterUniformExpression(A),GetParameterUniformExpression(B),GetNumComponents(GetParameterType(A))),ResultType,TEXT("MaterialFloat%u(%s,%s)"),NumResultComponents,*GetParameterCode(A),*GetParameterCode(B))
10908 Иначе
10910   Объявляет — FString FiniteCode;
10911   Если (bIsLWC)
10913     Вызывает AddLWCFuncUsage(ELWCFunctionKind::Promote, 2)
10914     Вызывает AddLWCFuncUsage(ELWCFunctionKind::Constructor)
10915     Записывает в FiniteCode значение FString::Printf(TEXT("MakeWSVector(WSPromote(%s),WSPromote(%s))"), *GetParameterCode(A), *GetParameterCode(B))
10917   Иначе
10919     Записывает в FiniteCode значение FString::Printf(TEXT("MaterialFloat%u(%s,%s)"), NumResultComponents, *GetParameterCode(A), *GetParameterCode(B))
10922   Объявляет — const EDerivativeStatus ADerivativeStatus = GetDerivativeStatus(A);
10923   Объявляет — const EDerivativeStatus BDerivativeStatus = GetDerivativeStatus(B);
10924   Если (IsAnalyticDerivEnabled() && IsDerivativeValid(ADerivativeStatus) && IsDerivativeValid(BDerivativeStatus))
10926     Если (ADerivativeStatus == EDerivativeStatus::Zero && BDerivativeStatus == EDerivativeStatus::Zero)
10928       Возвращает AddInlinedCodeChunkZeroDeriv(ResultType, *FiniteCode)
10930     Иначе
10932       Объявляет — FString A_DDX = GetFloatZeroVector(NumComponentsA);
10933       Объявляет — FString A_DDY = GetFloatZeroVector(NumComponentsA);
10934       Объявляет — FString B_DDX = GetFloatZeroVector(NumComponentsB);
10935       Объявляет — FString B_DDY = GetFloatZeroVector(NumComponentsB);
10937       Если (ADerivativeStatus == EDerivativeStatus::Valid)
10939         Объявляет — FString Deriv = *GetParameterCodeDeriv(A, CompiledPDV_Analytic);
10940         Записывает в A_DDX значение Deriv + TEXT(".Ddx")
10941         Записывает в A_DDY значение Deriv + TEXT(".Ddy")
10944       Если (BDerivativeStatus == EDerivativeStatus::Valid)
10946         Объявляет — FString Deriv = *GetParameterCodeDeriv(B, CompiledPDV_Analytic);
10947         Записывает в B_DDX значение Deriv + TEXT(".Ddx")
10948         Записывает в B_DDY значение Deriv + TEXT(".Ddy")
10951       Объявляет — FString DDXCode = FString::Printf(TEXT("MaterialFloat%u(%s, %s)"), NumResultComponents, *A_DDX, *B_DDX);
10952       Объявляет — FString DDYCode = FString::Printf(TEXT("MaterialFloat%u(%s, %s)"), NumResultComponents, *A_DDY, *B_DDY);
10953       Объявляет — FString AnalyticCode = DerivativeAutogen.ConstructDeriv(FiniteCode, *DDXCode, *DDYCode, GetDerivType(ResultType));
10954       Возвращает AddCodeChunkInnerDeriv(*FiniteCode, *AnalyticCode, ResultType, false, EDerivativeStatus::Valid)
10957   Иначе
10959     Возвращает AddInlinedCodeChunk(ResultType, *FiniteCode)
```

<a id="sym-1333096"></a>

## FHLSLMaterialTranslator::HsvToRgb

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10964 · function

```
int32 FHLSLMaterialTranslator::HsvToRgb(int32 X)
```

AST · строки 10964–10997

```
10966 Если (X == INDEX_NONE)
10968   Возвращает INDEX_NONE
10971 Объявляет — FString HSV = CreateSymbolName(TEXT("HSV"));
10972 Объявляет — FString H = CreateSymbolName(TEXT("H"));
10973 Объявляет — FString R = CreateSymbolName(TEXT("R"));
10974 Объявляет — FString G = CreateSymbolName(TEXT("G"));
10975 Объявляет — FString B = CreateSymbolName(TEXT("B"));
10976 Объявляет — FString RGB = CreateSymbolName(TEXT("RGB"));
10978 Объявляет — EMaterialValueType ValueType = GetType(X);
10979 Объявляет — FString Type = HLSLTypeString(ValueType);
10980 Объявляет — FString CodeStr{ Type + TEXT(" ") + HSV + TEXT(" = %s; ") + TEXT("float ") + H + TEXT(" = ") + HSV + TEXT(".r; ") + TEXT("float ") + R + TEXT(" = abs(") + H + TEXT(" * 6 - 3) - 1; ") + TEXT("float ") + G + TEXT(" = 2 - abs(") + H + TEXT(" * 6 - 2); ") + TEXT("float ") + B + TEXT(" = 2 - abs(") + H + TEXT(" * 6 - 4); ") + TEXT("float3 ") + RGB + TEXT(" = saturate(float3(") + R + TEXT(",") + G + TEXT(",") + B + TEXT(")); ") };
10987 Объявляет — FString Code{ TEXT("((") + RGB + TEXT(" - 1) * ") + HSV + TEXT(".y + 1) * ") + HSV + TEXT(".z") };
10990 Если (ValueType == EMaterialValueType::MCT_Float4)
10992   Записывает в Code значение Type + TEXT("(") + Code + TEXT(", ") + HSV + TEXT(".w);")
10995 Вызывает AddInlinedCodeChunk(EMaterialValueType::MCT_VoidStatement, *CodeStr, *GetParameterCode(X))
10996 Возвращает AddCodeChunk(GetParameterType(X), *Code)
```

<a id="sym-1333097"></a>

## FHLSLMaterialTranslator::RgbToHsv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 10999 · function

```
int32 FHLSLMaterialTranslator::RgbToHsv(int32 X)
```

AST · строки 10999–11036

```
11001 Если (X == INDEX_NONE)
11003   Возвращает INDEX_NONE
11006 Объявляет — FString RGB = CreateSymbolName(TEXT("RGB"));
11007 Объявляет — FString P = CreateSymbolName(TEXT("P"));
11008 Объявляет — FString Q = CreateSymbolName(TEXT("Q"));
11009 Объявляет — FString Chroma = CreateSymbolName(TEXT("Chroma"));
11010 Объявляет — FString Hue = CreateSymbolName(TEXT("Hue"));
11011 Объявляет — FString HCV = CreateSymbolName(TEXT("HCV"));
11012 Объявляет — FString S = CreateSymbolName(TEXT("s"));
11014 Объявляет — EMaterialValueType ValueType = GetType(X);
11016 Объявляет — FString Type = HLSLTypeString(ValueType);
11017 Объявляет — FString CodeStr{ Type + TEXT(" ") + RGB + TEXT("= %s;") + TEXT("float4 ") + P + TEXT(" = (") + RGB + TEXT(".g < ") + RGB + TEXT(".b) ? float4(") + RGB + TEXT(".bg, -1.0f, 2.0f / 3.0f) : float4(") + RGB + TEXT(".gb, 0.0f, -1.0f / 3.0f); ") + TEXT("float4 ") + Q + TEXT(" = (") + RGB + TEXT(".r < ") + P + TEXT(".x) ? float4(") + P + TEXT(".xyw, ") + RGB + TEXT(".r)	: float4(") + RGB + TEXT(".r, ") + P + TEXT(".yzx);") + TEXT("float ") + Chroma + TEXT("= ") + Q + TEXT(".x - min(") + Q + TEXT(".w, ") + Q + TEXT(".y);") + TEXT("float ") + Hue + TEXT(" = abs((") + Q + TEXT(".w - ") + Q + TEXT(".y) / (6.0f * ") + Chroma + TEXT(" + 1e-10f) + ") + Q + TEXT(".z);") + TEXT("float3 ") + HCV + TEXT(" = float3(") + Hue + TEXT(", ") + Chroma + TEXT(", ") + Q + TEXT(".x);") + TEXT("float ") + S + TEXT(" = ") + HCV + TEXT(".y / (") + HCV + TEXT(".z + 1e-10f);") };
11025 Объявляет — FString Code{ Type + TEXT("(") + HCV + TEXT(".x, ") + S + TEXT(", ") + HCV + TEXT(".z") };
11027 Если (ValueType == EMaterialValueType::MCT_Float4)
11029   Обновляет Code операцией += с TEXT(",") + RGB + TEXT(".w")
11032 Обновляет Code операцией += с TEXT(");")
11034 Вызывает AddInlinedCodeChunk(EMaterialValueType::MCT_VoidStatement, *CodeStr, *GetParameterCode(X))
11035 Возвращает AddCodeChunk(GetParameterType(X), *Code)
```

<a id="sym-1333098"></a>

## MultiplyMatrix

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11038 · function

```
FString MultiplyMatrix(const TCHAR * Vector,const TCHAR * Matrix,int AWComponent)
```

AST · строки 11038–11048

```
11040 Если (AWComponent)
11042   Возвращает FString::Printf(TEXT("mul(MaterialFloat4(%s, 1.0f), %s).xyz"), Vector, Matrix)
11044 Иначе
11046   Возвращает FString::Printf(TEXT("mul(%s, (MaterialFloat3x3)(%s))"), Vector, Matrix)
```

<a id="sym-1333099"></a>

## MultiplyTranslatedMatrix

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11050 · function

```
FString MultiplyTranslatedMatrix(const TCHAR * Vector,const TCHAR * MatrixPreTranslation,int AWComponent,bool bCompilingPreviousFrame)
```

AST · строки 11050–11067

```
11052 Если (AWComponent)
11054   Если (bCompilingPreviousFrame)
11056     Возвращает FString::Printf(TEXT("mul(MaterialFloat4(%s, 1.0f), DFFastToTranslatedWorld(%s, ResolvedView.PrevPreViewTranslation)).xyz"), Vector, MatrixPreTranslation)
11058   Иначе
11060     Возвращает FString::Printf(TEXT("mul(MaterialFloat4(%s, 1.0f), DFFastToTranslatedWorld(%s, ResolvedView.PreViewTranslation)).xyz"), Vector, MatrixPreTranslation)
11063 Иначе
11065   Возвращает FString::Printf(TEXT("mul(%s, DFToFloat3x3(%s))"), Vector, MatrixPreTranslation)
```

<a id="sym-1333100"></a>

## MultiplyTransposeMatrix

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11069 · function

```
FString MultiplyTransposeMatrix(const TCHAR * Matrix,const TCHAR * Vector,int AWComponent)
```

AST · строки 11069–11079

```
11071 Если (AWComponent)
11073   Возвращает FString::Printf(TEXT("mul(%s, MaterialFloat4(%s, 1.0f)).xyz"), Matrix, Vector)
11075 Иначе
11077   Возвращает FString::Printf(TEXT("mul((MaterialFloat3x3)(%s), %s)"), Matrix, Vector)
```

<a id="sym-1333101"></a>

## LWCMultiplyMatrix

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11081 · function

```
FString LWCMultiplyMatrix(const TCHAR * Vector,const TCHAR * Matrix,int AWComponent,bool Demote)
```

AST · строки 11081–11091

```
11083 Если (AWComponent)
11085   Возвращает FString::Printf(TEXT("WSMultiply%s(%s, %s)"), Demote ? TEXT("Demote") : TEXT(""), Vector, Matrix)
11087 Иначе
11089   Возвращает FString::Printf(TEXT("WSMultiplyVector(%s, %s)"), Vector, Matrix)
```

<a id="sym-1333102"></a>

## FHLSLMaterialTranslator::TransformBase

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11093 · function

```
int32 FHLSLMaterialTranslator::TransformBase(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A,int AWComponent)
```

AST · строки 11093–11498

```
11095 Если (A == INDEX_NONE)
11098   Возвращает INDEX_NONE
11101 Объявляет — const EMaterialValueType SourceType = GetParameterType(A);
11102 Объявляет — const bool bIsPositionTransform = AWComponent != 0;
11105 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Compute && ShaderFrequency != SF_Vertex)
11107   Возвращает NonPixelShaderExpressionError()
11110 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Compute && ShaderFrequency != SF_Vertex)
11112   Если ((SourceCoordBasis == MCB_Local || DestCoordBasis == MCB_Local))
11114     Возвращает Errorf(TEXT("Local space is only supported for vertex, compute or pixel shader"))
11118 Если (bIsPositionTransform && (SourceCoordBasis == MCB_Tangent || DestCoordBasis == MCB_Tangent))
11120   Возвращает Errorf(TEXT("Tangent basis not available for position transformations"))
11123 Если (SourceCoordBasis == MCB_FirstPerson && DestCoordBasis != MCB_FirstPerson)
11125   Возвращает Errorf(TEXT("Transforming from First Person Space is not supported"))
11130 Объявляет — const uint32 NumInputComponents = GetNumComponents(SourceType);
11131 Если (NumInputComponents == 1u && SourceCoordBasis == MCB_Tangent)
11133   Записывает в A значение AppendVector(Constant2(0, 0), A)
11135 Иначе
11135   Если (NumInputComponents < 3u)
11137     Возвращает Errorf(TEXT("input must be a 3-component vector (current: %s: %s) or a scalar (if source is Tangent)"), *GetParameterCode(A), DescribeType(SourceType))
11141 Если (SourceCoordBasis == DestCoordBasis)
11144   Возвращает A
11147 Объявляет — FString CodeStr;
11148 Объявляет — FString CodeDerivStr;
11149 Объявляет — EMaterialCommonBasis IntermediaryBasis = MCB_World;
11151 Выбор ветви — switch (SourceCoordBasis)
11153   Ветка MCB_Tangent
11155     Вызывает check(!bIsPositionTransform)
11156     Если (DestCoordBasis == MCB_World)
11158       Записывает в CodeStr значение TEXT("mul(<A>, Parameters.TangentToWorld)")
11159       Записывает в CodeDerivStr значение TEXT("mul(<A>, Parameters.TangentToWorld)")
11162     Выходит из ближайшего цикла или switch — break;
11164   Ветка MCB_Local
11166     Если (DestCoordBasis == MCB_World)
11168       Если (bIsPositionTransform)
11168         Вызывает AddLWCFuncUsage(ELWCFunctionKind::MultiplyVectorMatrix)
11169       Записывает в CodeStr значение TEXT("TransformLocal<TO><PREV>World(Parameters, <A>)")
11170       Записывает в CodeDerivStr значение TEXT("TransformLocal<TO><PREV>World(Parameters, <A>)")
11172     Иначе
11172       Если (DestCoordBasis == MCB_TranslatedWorld)
11174         Если (bIsPositionTransform)
11176           Записывает в CodeStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Get<PREV>LocalToWorldDF(Parameters)"), AWComponent, bCompilingPreviousFrame)
11177           Записывает в CodeDerivStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Get<PREV>LocalToWorldDF(Parameters)"), 0, bCompilingPreviousFrame)
11180       Иначе
11180         Если (DestCoordBasis == MCB_PeriodicWorld || DestCoordBasis == MCB_FirstPerson)
11182           Записывает в IntermediaryBasis значение MCB_TranslatedWorld
11185     Выходит из ближайшего цикла или switch — break;
11187   Ветка MCB_TranslatedWorld
11189     Если (DestCoordBasis == MCB_World)
11191       Если (bIsPositionTransform)
11193         Вызывает AddLWCFuncUsage(ELWCFunctionKind::Subtract)
11194         Записывает в CodeStr значение TEXT("WSSubtract(<A>, Get<PREV>PreViewTranslation(Parameters))")
11196       Иначе
11198         Записывает в CodeStr значение TEXT("<A>")
11200       Записывает в CodeDerivStr значение TEXT("<A>")
11202     Иначе
11202       Если (DestCoordBasis == MCB_Camera)
11204         Записывает в CodeStr значение MultiplyMatrix(TEXT("<A>"), TEXT("ResolvedView.<PREV>TranslatedWorldToCameraView"), AWComponent)
11205         Записывает в CodeDerivStr значение MultiplyMatrix(TEXT("<A>"), TEXT("ResolvedView.<PREV>TranslatedWorldToCameraView"), 0)
11207       Иначе
11207         Если (DestCoordBasis == MCB_View)
11209           Записывает в CodeStr значение MultiplyMatrix(TEXT("<A>"), TEXT("ResolvedView.<PREV>TranslatedWorldToView"), AWComponent)
11210           Записывает в CodeDerivStr значение MultiplyMatrix(TEXT("<A>"), TEXT("ResolvedView.<PREV>TranslatedWorldToView"), 0)
11212         Иначе
11212           Если (DestCoordBasis == MCB_Tangent)
11214             Записывает в CodeStr значение MultiplyTransposeMatrix(TEXT("Parameters.TangentToWorld"), TEXT("<A>"), AWComponent)
11215             Записывает в CodeDerivStr значение MultiplyTransposeMatrix(TEXT("Parameters.TangentToWorld"), TEXT("<A>"), 0)
11217           Иначе
11217             Если (DestCoordBasis == MCB_Local)
11219               Объявляет — const EMaterialDomain Domain = (const EMaterialDomain)Material->GetMaterialDomain();
11221               Если (Domain != MD_Surface && Domain != MD_Volume)
11223                 Вызывает Errorf(TEXT("This transformation is only supported in the 'Surface' material domain."))
11224                 Возвращает INDEX_NONE
11230               Записывает в CodeStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Get<PREV>WorldToLocalDF(Parameters)"), AWComponent, bCompilingPreviousFrame)
11231               Записывает в CodeDerivStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Get<PREV>WorldToLocalDF(Parameters)"), 0, bCompilingPreviousFrame)
11233             Иначе
11233               Если (DestCoordBasis == MCB_MeshParticle)
11235                 Записывает в CodeStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Parameters.Particle.WorldToParticle"), AWComponent, bCompilingPreviousFrame)
11236                 Записывает в CodeDerivStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Parameters.Particle.WorldToParticle"), 0, bCompilingPreviousFrame)
11237                 Записывает в bUsesParticleWorldToLocal значение true
11239               Иначе
11239                 Если (DestCoordBasis == MCB_Instance)
11241                   Записывает в CodeStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("GetWorldToInstanceDF(Parameters)"), AWComponent, bCompilingPreviousFrame)
11242                   Записывает в CodeDerivStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("GetWorldToInstanceDF(Parameters)"), 0, bCompilingPreviousFrame)
11243                   Обновляет bUsesInstanceWorldToLocalPS операцией |= с ShaderFrequency == SF_Pixel
11245                 Иначе
11245                   Если (DestCoordBasis == MCB_PeriodicWorld)
11247                     Если (Parameters.PeriodicWorldTileSizeIndex == INDEX_NONE)
11249                       Возвращает Errorf(TEXT("Missing periodic world tile size"))
11251                     Объявляет — int32 PeriodicWorldOrigin = CalculatePeriodicWorldPositionOrigin(Parameters.PeriodicWorldTileSizeIndex);
11252                     Записывает в CodeStr значение FString::Printf(TEXT("(<A> - (%s))"), *GetParameterCode(PeriodicWorldOrigin))
11253                     Записывает в CodeDerivStr значение TEXT("<A>")
11255                   Иначе
11255                     Если (DestCoordBasis == MCB_FirstPerson)
11257                       Если (Parameters.FirstPersonInterpolationAlphaIndex == INDEX_NONE)
11259                         Возвращает Errorf(TEXT("Missing first person interpolation alpha"))
11261                       Объявляет — int32 LerpAlphaFloat1Index = ForceCast(Parameters.FirstPersonInterpolationAlphaIndex, MCT_Float1);
11262                       Объявляет — int32 LerpAlphaClampedIndex = Saturate(LerpAlphaFloat1Index);
11263                       Записывает в CodeStr значение FString::Printf(TEXT("TransformTo<PREVIOUS>FirstPerson(<A>, %s)"), *GetParameterCode(LerpAlphaClampedIndex))
11264                       Записывает в CodeDerivStr значение CodeStr
11267     Выходит из ближайшего цикла или switch — break;
11269   Ветка MCB_World
11271     Если (DestCoordBasis == MCB_Tangent)
11273       Записывает в CodeStr значение MultiplyTransposeMatrix(TEXT("Parameters.TangentToWorld"), TEXT("<A>"), AWComponent)
11274       Записывает в CodeDerivStr значение MultiplyTransposeMatrix(TEXT("Parameters.TangentToWorld"), TEXT("<A>"), 0)
11276     Иначе
11276       Если (DestCoordBasis == MCB_Local)
11278         Объявляет — const EMaterialDomain Domain = (const EMaterialDomain)Material->GetMaterialDomain();
11280         Если (Domain != MD_Surface && Domain != MD_Volume)
11283           Вызывает Errorf(TEXT("This transformation is only supported in the 'Surface' material domain."))
11284           Возвращает INDEX_NONE
11288         Если (bIsPositionTransform)
11288           Вызывает AddLWCFuncUsage(ELWCFunctionKind::MultiplyVectorMatrix)
11289         Записывает в CodeStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("Get<PREV>WorldToLocal(Parameters)"), AWComponent, true)
11290         Записывает в CodeDerivStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("Get<PREV>WorldToLocal(Parameters)"), 0, true)
11292       Иначе
11292         Если (DestCoordBasis == MCB_TranslatedWorld)
11294           Если (bIsPositionTransform)
11296             Вызывает AddLWCFuncUsage(ELWCFunctionKind::Add)
11297             Записывает в CodeStr значение TEXT("WSAddDemote(<A>, Get<PREV>PreViewTranslation(Parameters))")
11299           Иначе
11301             Записывает в CodeStr значение TEXT("<A>")
11303           Записывает в CodeDerivStr значение TEXT("<A>")
11305         Иначе
11305           Если (DestCoordBasis == MCB_MeshParticle)
11307             Если (bIsPositionTransform)
11307               Вызывает AddLWCFuncUsage(ELWCFunctionKind::MultiplyVectorMatrix)
11308             Записывает в CodeStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("GetWorldToParticle(Parameters)"), AWComponent, true)
11309             Записывает в CodeDerivStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("GetWorldToParticle(Parameters)"), 0, true)
11310             Записывает в bUsesParticleWorldToLocal значение true
11312           Иначе
11312             Если (DestCoordBasis == MCB_Instance)
11314               Если (bIsPositionTransform)
11314                 Вызывает AddLWCFuncUsage(ELWCFunctionKind::MultiplyVectorMatrix)
11315               Записывает в CodeStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("GetWorldToInstance(Parameters)"), AWComponent, true)
11316               Записывает в CodeDerivStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("GetWorldToInstance(Parameters)"), 0, true)
11317               Обновляет bUsesInstanceWorldToLocalPS операцией |= с ShaderFrequency == SF_Pixel
11321     Записывает в IntermediaryBasis значение MCB_TranslatedWorld
11322     Выходит из ближайшего цикла или switch — break;
11324   Ветка MCB_Camera
11326     Если (DestCoordBasis == MCB_TranslatedWorld)
11328       Записывает в CodeStr значение MultiplyMatrix(TEXT("<A>"), TEXT("ResolvedView.<PREV>CameraViewToTranslatedWorld"), AWComponent)
11329       Записывает в CodeDerivStr значение MultiplyMatrix(TEXT("<A>"), TEXT("ResolvedView.<PREV>CameraViewToTranslatedWorld"), 0)
11332     Записывает в IntermediaryBasis значение MCB_TranslatedWorld
11333     Выходит из ближайшего цикла или switch — break;
11335   Ветка MCB_View
11337     Если (DestCoordBasis == MCB_TranslatedWorld)
11339       Записывает в CodeStr значение MultiplyMatrix(TEXT("<A>"), TEXT("ResolvedView.<PREV>ViewToTranslatedWorld"), AWComponent)
11340       Записывает в CodeDerivStr значение MultiplyMatrix(TEXT("<A>"), TEXT("ResolvedView.<PREV>ViewToTranslatedWorld"), 0)
11343     Записывает в IntermediaryBasis значение MCB_TranslatedWorld
11344     Выходит из ближайшего цикла или switch — break;
11346   Ветка MCB_MeshParticle
11348     Если (DestCoordBasis == MCB_World)
11350       Если (bIsPositionTransform)
11350         Вызывает AddLWCFuncUsage(ELWCFunctionKind::MultiplyVectorMatrix)
11351       Записывает в CodeStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("GetParticleToWorld(Parameters)"), AWComponent, false)
11352       Записывает в CodeDerivStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("GetParticleToWorld(Parameters)"), 0, false)
11353       Записывает в bUsesParticleLocalToWorld значение true
11355     Иначе
11355       Если (DestCoordBasis == MCB_TranslatedWorld)
11357         Записывает в CodeStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Parameters.Particle.ParticleToWorld"), AWComponent, bCompilingPreviousFrame)
11358         Записывает в CodeDerivStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Parameters.Particle.ParticleToWorld"), 0, bCompilingPreviousFrame)
11359         Записывает в bUsesParticleLocalToWorld значение true
11361       Иначе
11361         Если (DestCoordBasis == MCB_PeriodicWorld || DestCoordBasis == MCB_FirstPerson)
11363           Записывает в IntermediaryBasis значение MCB_TranslatedWorld
11366     Выходит из ближайшего цикла или switch — break;
11368   Ветка MCB_Instance
11370     Если (DestCoordBasis == MCB_World)
11372       Если (bIsPositionTransform)
11372         Вызывает AddLWCFuncUsage(ELWCFunctionKind::MultiplyVectorMatrix)
11373       Записывает в CodeStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("Get<PREV>InstanceToWorld(Parameters)"), AWComponent, false)
11374       Записывает в CodeDerivStr значение LWCMultiplyMatrix(TEXT("<A>"), TEXT("Get<PREV>InstanceToWorld(Parameters)"), 0, false)
11375       Обновляет bUsesInstanceLocalToWorldPS операцией |= с ShaderFrequency == SF_Pixel
11377     Иначе
11377       Если (DestCoordBasis == MCB_TranslatedWorld)
11379         Записывает в CodeStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Get<PREV>InstanceToWorldDF(Parameters)"), AWComponent, bCompilingPreviousFrame)
11380         Записывает в CodeDerivStr значение MultiplyTranslatedMatrix(TEXT("<A>"), TEXT("Get<PREV>InstanceToWorldDF(Parameters)"), 0, bCompilingPreviousFrame)
11381         Обновляет bUsesInstanceLocalToWorldPS операцией |= с ShaderFrequency == SF_Pixel
11383       Иначе
11383         Если (DestCoordBasis == MCB_PeriodicWorld || DestCoordBasis == MCB_FirstPerson)
11385           Записывает в IntermediaryBasis значение MCB_TranslatedWorld
11388     Выходит из ближайшего цикла или switch — break;
11390   Ветка MCB_PeriodicWorld
11392     Если (DestCoordBasis == MCB_TranslatedWorld)
11394       Если (Parameters.PeriodicWorldTileSizeIndex == INDEX_NONE)
11396         Возвращает Errorf(TEXT("Missing periodic world tile size"))
11398       Объявляет — int32 PeriodicWorldOrigin = CalculatePeriodicWorldPositionOrigin(Parameters.PeriodicWorldTileSizeIndex);
11399       Записывает в CodeStr значение FString::Printf(TEXT("(<A> + (%s))"), *GetParameterCode(PeriodicWorldOrigin))
11400       Записывает в CodeDerivStr значение TEXT("<A>")
11404     Записывает в IntermediaryBasis значение MCB_TranslatedWorld
11405     Выходит из ближайшего цикла или switch — break;
11407   Ветка MCB_FirstPerson
11409     Вызывает checkNoEntry()
11410     Выходит из ближайшего цикла или switch — break;
11413   Ветка default
11414     Вызывает check(0)
11415     Выходит из ближайшего цикла или switch — break;
11418 Если (CodeStr.IsEmpty())
11421   Вызывает check(IntermediaryBasis != SourceCoordBasis)
11422   Вызывает check(IntermediaryBasis != DestCoordBasis)
11425   Объявляет — const int32 IntermediaryA = TransformBase(SourceCoordBasis, IntermediaryBasis, Parameters, A, AWComponent);
11427   Возвращает TransformBase(IntermediaryBasis, DestCoordBasis, Parameters, IntermediaryA, AWComponent)
11430 Если (bIsPositionTransform)
11432   Вызывает CodeStr.ReplaceInline(TEXT("<TO>"),TEXT("PositionTo"))
11434 Иначе
11436   Вызывает CodeStr.ReplaceInline(TEXT("<TO>"),TEXT("VectorTo"))
11438 Вызывает CodeDerivStr.ReplaceInline(TEXT("<TO>"), TEXT("VectorTo"))
11440 Если (bCompilingPreviousFrame)
11442   Вызывает CodeStr.ReplaceInline(TEXT("<PREV>"),TEXT("Prev"))
11443   Вызывает CodeStr.ReplaceInline(TEXT("<PREVIOUS>"), TEXT("Previous"))
11444   Вызывает CodeDerivStr.ReplaceInline(TEXT("<PREV>"), TEXT("Prev"))
11445   Вызывает CodeDerivStr.ReplaceInline(TEXT("<PREVIOUS>"), TEXT("Previous"))
11447 Иначе
11449   Вызывает CodeStr.ReplaceInline(TEXT("<PREV>"),TEXT(""))
11450   Вызывает CodeStr.ReplaceInline(TEXT("<PREVIOUS>"), TEXT(""))
11451   Вызывает CodeDerivStr.ReplaceInline(TEXT("<PREV>"), TEXT(""))
11452   Вызывает CodeDerivStr.ReplaceInline(TEXT("<PREVIOUS>"), TEXT(""))
11455 Объявляет — int32 CastA = A;
11456 Если (SourceCoordBasis == MCB_World && AWComponent)
11458   Записывает в CastA значение ValidCast(CastA, MCT_LWCVector3)
11460 Иначе
11462   Записывает в CastA значение ValidCast(CastA, MCT_Float3)
11465 Вызывает CodeStr.ReplaceInline(TEXT("<A>"), *GetParameterCode(CastA))
11467 Если (ShaderFrequency != SF_Vertex && (DestCoordBasis == MCB_Tangent || SourceCoordBasis == MCB_Tangent))
11469   Записывает в bUsesTransformVector значение true
11472 Объявляет — const EMaterialValueType ResultType = (DestCoordBasis == MCB_World && AWComponent) ? MCT_LWCVector3 : MCT_Float3;
11473 Объявляет — const EDerivativeStatus ADerivStatus = GetDerivativeStatus(CastA);
11475 Объявляет — int32 Result;
11476 Если (IsAnalyticDerivEnabled() && IsDerivativeValid(ADerivStatus))
11478   Если (ADerivStatus == EDerivativeStatus::Valid)
11480     Объявляет — FString CastADeriv = GetParameterCodeDeriv(CastA, CompiledPDV_Analytic);
11481     Объявляет — FString CodeAnalytic = DerivativeAutogen.ConstructDeriv( CodeStr, CodeDerivStr.Replace(TEXT("<A>"), *(CastADeriv + TEXT(".Ddx"))), CodeDerivStr.Replace(TEXT("<A>"), *(CastADeriv + TEXT(".Ddy"))), GetDerivType(ResultType));
11485     Записывает в Result значение AddCodeChunkInnerDeriv(*CodeStr, *CodeAnalytic, ResultType, false, EDerivativeStatus::Valid)
11487   Иначе
11489     Записывает в Result значение AddCodeChunkZeroDeriv(ResultType, *CodeStr)
11492 Иначе
11494   Записывает в Result значение AddCodeChunk(ResultType, *CodeStr)
11497 Возвращает CastToNonLWCIfDisabled(Result)
```

<a id="sym-1333103"></a>

## FHLSLMaterialTranslator::TransformVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11500 · function

```
int32 FHLSLMaterialTranslator::TransformVector(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

Возвращает результат TransformBase с аргументами SourceCoordBasis, DestCoordBasis, Parameters, A, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11500–11503

```
11502 Возвращает TransformBase(SourceCoordBasis, DestCoordBasis, Parameters, A, 0)
```

<a id="sym-1333104"></a>

## FHLSLMaterialTranslator::TransformPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11505 · function

```
int32 FHLSLMaterialTranslator::TransformPosition(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

Возвращает результат TransformBase с аргументами SourceCoordBasis, DestCoordBasis, Parameters, A, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11505–11508

```
11507 Возвращает TransformBase(SourceCoordBasis, DestCoordBasis, Parameters, A, 1)
```

<a id="sym-1333105"></a>

## FHLSLMaterialTranslator::CalculatePeriodicWorldPositionOrigin

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11510 · function

```
int32 FHLSLMaterialTranslator::CalculatePeriodicWorldPositionOrigin(int TileScaleIndex)
```

AST · строки 11510–11519

```
11513 Объявляет — FString PeriodicWorldOrigin = CreateSymbolName(TEXT("PeriodicWorldOrigin"));
11514 Объявляет — FString FuncName = IsConstFloatOfPow2Expression(TileScaleIndex) ? TEXT("GetPeriodicWorldOrigin_Pow2") : TEXT("GetPeriodicWorldOrigin");
11515 Объявляет — FString Code = FString::Format(TEXT("	float3 {0} = {1}({2});{3}"), { PeriodicWorldOrigin, FuncName, *GetParameterCode(TileScaleIndex), HLSL_LINE_TERMINATOR });
11517 Вызывает AddInlinedCodeChunk(EMaterialValueType::MCT_VoidStatement, *Code)
11518 Возвращает AddCodeChunk(MCT_Float3, *PeriodicWorldOrigin)
```

<a id="sym-1333106"></a>

## FHLSLMaterialTranslator::TransformNormalFromRequestedBasisToWorld

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11521 · function

```
int32 FHLSLMaterialTranslator::TransformNormalFromRequestedBasisToWorld(int32 NormalCodeChunk)
```

AST · строки 11521–11531

```
11525 Если (IsTangentSpaceNormal())
11528   Возвращает AddCodeChunk(MCT_Float3, TEXT("TransformTangentNormalToWorld(Parameters.TangentToWorld, %s)"), *GetParameterCode(NormalCodeChunk))
11530 Возвращает Normalize(NormalCodeChunk)
```

<a id="sym-1333107"></a>

## FHLSLMaterialTranslator::DynamicParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11533 · function

```
int32 FHLSLMaterialTranslator::DynamicParameter(FLinearColor & DefaultValue,uint32 ParameterIndex)
```

AST · строки 11533–11549

```
11535 Если (ShaderFrequency != SF_Vertex && ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Compute)
11537   Возвращает NonVertexOrPixelShaderExpressionError()
11540 Обновляет DynamicParticleParameterMask операцией |= с (1 << ParameterIndex)
11542 Объявляет — int32 Default = Constant4(DefaultValue.R, DefaultValue.G, DefaultValue.B, DefaultValue.A);
11543 Возвращает AddInlinedCodeChunkZeroDeriv( MCT_Float4, TEXT("GetDynamicParameter(Parameters.Particle, %s, %u)"), *GetParameterCode(Default), ParameterIndex )
```

<a id="sym-1333108"></a>

## FHLSLMaterialTranslator::LightmapUVs

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11551 · function

```
int32 FHLSLMaterialTranslator::LightmapUVs()
```

AST · строки 11551–11578

```
11553 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Compute)
11555   Возвращает NonPixelShaderExpressionError()
11558 Если (ErrorUnlessFeatureLevelSupported(ERHIFeatureLevel::SM5) == INDEX_NONE)
11560   Возвращает INDEX_NONE
11563 Записывает в bUsesLightmapUVs значение true
11565 Объявляет — const TCHAR* FiniteCode = TEXT("GetLightmapUVs(Parameters)");
11566 Если (IsAnalyticDerivEnabled())
11568   Объявляет — FString AnalyticCode = DerivativeAutogen.ConstructDeriv( FiniteCode, TEXT("GetLightmapUVs_DDX(Parameters)"), TEXT("GetLightmapUVs_DDY(Parameters)"), EDerivativeType::Float2);
11572   Возвращает AddCodeChunkInnerDeriv(FiniteCode, *AnalyticCode, MCT_Float2, false, EDerivativeStatus::Valid)
11574 Иначе
11576   Возвращает AddCodeChunk(MCT_Float2, FiniteCode)
```

<a id="sym-1333109"></a>

## FHLSLMaterialTranslator::PrecomputedAOMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11580 · function

```
int32 FHLSLMaterialTranslator::PrecomputedAOMask()
```

AST · строки 11580–11601

```
11582 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Compute)
11584   Возвращает NonPixelShaderExpressionError()
11587 Если (ErrorUnlessFeatureLevelSupported(ERHIFeatureLevel::SM5) == INDEX_NONE)
11589   Возвращает INDEX_NONE
11592 Записывает в bUsesAOMaterialMask значение true
11594 Объявляет — int32 ResultIdx = INDEX_NONE;
11595 Объявляет — FString CodeChunk = FString::Printf(TEXT("Parameters.AOMaterialMask"));
11596 Записывает в ResultIdx значение AddCodeChunk( MCT_Float, *CodeChunk )
11600 Возвращает ResultIdx
```

<a id="sym-1333110"></a>

## FHLSLMaterialTranslator::GenericSwitch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11603 · function

```
int32 FHLSLMaterialTranslator::GenericSwitch(const TCHAR * SwitchExpressionText,int32 IfTrue,int32 IfFalse)
```

AST · строки 11603–11650

```
11605 Если (IfTrue == INDEX_NONE || IfFalse == INDEX_NONE)
11607   Возвращает INDEX_NONE
11611 Если (IfTrue == IfFalse)
11613   Возвращает IfTrue
11616 Объявляет — FMaterialUniformExpression* IfTrueExpression = GetParameterUniformExpression(IfTrue);
11617 Объявляет — FMaterialUniformExpression* IfFalseExpression = GetParameterUniformExpression(IfFalse);
11618 Если (IfTrueExpression && IfFalseExpression && IfTrueExpression->IsConstant() && IfFalseExpression->IsConstant())
11623   Объявляет — FMaterialRenderContext DummyContext(nullptr, *Material, nullptr);
11624   Объявляет — FLinearColor IfTrueValue;
11625   Объявляет — FLinearColor IfFalseValue;
11626   Вызывает IfTrueExpression->GetNumberValue(DummyContext, IfTrueValue)
11627   Вызывает IfFalseExpression->GetNumberValue(DummyContext, IfFalseValue)
11628   Если (IfTrueValue == IfFalseValue)
11632     Возвращает IfTrue
11637 Объявляет — const EMaterialValueType ResultType = GetArithmeticResultType(IfTrue, IfFalse);
11638 Объявляет — const FString IfTrueCode = CoerceParameter(IfTrue, ResultType);
11639 Объявляет — const FString IfFalseCode = CoerceParameter(IfFalse, ResultType);
11641 Если (IsLWCType(ResultType))
11643   Вызывает AddLWCFuncUsage(ELWCFunctionKind::Other)
11644   Возвращает AddCodeChunk(ResultType, TEXT("WSSelect(%s, %s, %s)"), SwitchExpressionText, *IfTrueCode, *IfFalseCode)
11646 Иначе
11648   Возвращает AddCodeChunk(ResultType, TEXT("(%s ? (%s) : (%s))"), SwitchExpressionText, *IfTrueCode, *IfFalseCode)
```

<a id="sym-1333111"></a>

## FHLSLMaterialTranslator::IsConstFloatOfPow2Expression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11652 · function

```
bool FHLSLMaterialTranslator::IsConstFloatOfPow2Expression(int32 ExpCode)
```

AST · строки 11652–11663

```
11654 Объявляет — FMaterialUniformExpression* ExpressionB = GetParameterUniformExpression(ExpCode);
11655 Объявляет — FLinearColor ValueB;
11656 Объявляет — bool bIsPow2 = false;
11657 Если (ExpressionB && GetConstParameterValue(ExpressionB, ValueB))
11659   Объявляет — auto IsFloatPowerOfTwo = [](float Value) { return ((*reinterpret_cast<int*>(&Value)) & 0x007FFFFF) == 0; };
11660   Записывает в bIsPow2 значение IsFloatPowerOfTwo(ValueB.R) && IsFloatPowerOfTwo(ValueB.G) && IsFloatPowerOfTwo(ValueB.B) && IsFloatPowerOfTwo(ValueB.A)
11662 Возвращает bIsPow2
```

<a id="sym-1333112"></a>

## FHLSLMaterialTranslator::IsConstFloatOfPow2Expression::__anon261259150d02

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11659 · function

```
FHLSLMaterialTranslator::IsConstFloatOfPow2Expression::__anon261259150d02(float Value)
```

Лямбда AST · строки 11659–11659

```
11659 Захват лямбды — []
11659 Возвращает ((*reinterpret_cast<int*>(&Value)) & 0x007FFFFF) == 0
```

<a id="sym-1333113"></a>

## FHLSLMaterialTranslator::GIReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11665 · function

```
int32 FHLSLMaterialTranslator::GIReplace(int32 Direct,int32 StaticIndirect,int32 DynamicIndirect)
```

AST · строки 11665–11668

```
11667 Возвращает GenericSwitch(TEXT("GetGIReplaceState()"), DynamicIndirect, Direct)
```

<a id="sym-1333114"></a>

## FHLSLMaterialTranslator::ShadowReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11670 · function

```
int32 FHLSLMaterialTranslator::ShadowReplace(int32 Default,int32 Shadow)
```

AST · строки 11670–11673

```
11672 Возвращает GenericSwitch(TEXT("GetShadowReplaceState()"), Shadow, Default)
```

<a id="sym-1333115"></a>

## FHLSLMaterialTranslator::NaniteReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11675 · function

```
int32 FHLSLMaterialTranslator::NaniteReplace(int32 Default,int32 Nanite)
```

AST · строки 11675–11678

```
11677 Возвращает GenericSwitch(TEXT("GetNaniteReplaceState()"), Nanite, Default)
```

<a id="sym-1333116"></a>

## FHLSLMaterialTranslator::MaterialCache

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11680 · function

```
int32 FHLSLMaterialTranslator::MaterialCache(int32 Default,int32 MaterialCache)
```

AST · строки 11680–11683

```
11682 Возвращает GenericSwitch(TEXT("GetMaterialCacheState()"), MaterialCache, Default)
```

<a id="sym-1333117"></a>

## FHLSLMaterialTranslator::ReflectionCapturePassSwitch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11685 · function

```
int32 FHLSLMaterialTranslator::ReflectionCapturePassSwitch(int32 Default,int32 Reflection)
```

AST · строки 11685–11688

```
11687 Возвращает GenericSwitch(TEXT("GetReflectionCapturePassSwitchState()"), Reflection, Default)
```

<a id="sym-1333118"></a>

## FHLSLMaterialTranslator::RayTracingQualitySwitchReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11690 · function

```
int32 FHLSLMaterialTranslator::RayTracingQualitySwitchReplace(int32 Normal,int32 RayTraced)
```

AST · строки 11690–11693

```
11692 Возвращает GenericSwitch(TEXT("GetRayTracingQualitySwitch()"), RayTraced, Normal)
```

<a id="sym-1333119"></a>

## FHLSLMaterialTranslator::PathTracingQualitySwitchReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11695 · function

```
int32 FHLSLMaterialTranslator::PathTracingQualitySwitchReplace(int32 Normal,int32 PathTraced)
```

AST · строки 11695–11698

```
11697 Возвращает GenericSwitch(TEXT("GetPathTracingQualitySwitch()"), PathTraced, Normal)
```

<a id="sym-1333120"></a>

## FHLSLMaterialTranslator::PathTracingRayTypeSwitch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11700 · function

```
int32 FHLSLMaterialTranslator::PathTracingRayTypeSwitch(int32 Main,int32 Shadow,int32 IndirectDiffuse,int32 IndirectSpecular,int32 IndirectVolume)
```

AST · строки 11700–11709

```
11704 Объявляет — int32 TmpA = GenericSwitch(TEXT("GetPathTracingIsShadow()") , Shadow == INDEX_NONE ? Main : Shadow , Main);
11705 Объявляет — int32 TmpB = GenericSwitch(TEXT("GetPathTracingIsIndirectDiffuse()") , IndirectDiffuse == INDEX_NONE ? Main : IndirectDiffuse , TmpA);
11706 Объявляет — int32 TmpC = GenericSwitch(TEXT("GetPathTracingIsIndirectSpecular()"), IndirectSpecular == INDEX_NONE ? Main : IndirectSpecular, TmpB);
11707 Объявляет — int32 TmpD = GenericSwitch(TEXT("GetPathTracingIsIndirectVolume()") , IndirectVolume == INDEX_NONE ? Main : IndirectVolume , TmpC);
11708 Возвращает TmpD
```

<a id="sym-1333121"></a>

## FHLSLMaterialTranslator::LightmassReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11711 · function

```
int32 FHLSLMaterialTranslator::LightmassReplace(int32 Realtime,int32 Lightmass)
```

AST · строки 11711–11714

```
11713 Возвращает GenericSwitch(TEXT("GetLightmassReplaceState()"), Lightmass, Realtime)
```

<a id="sym-1333122"></a>

## FHLSLMaterialTranslator::ObjectOrientation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11716 · function

```
int32 FHLSLMaterialTranslator::ObjectOrientation()
```

AST · строки 11716–11719

```
11718 Возвращает AddInlinedCodeChunkZeroDeriv(MCT_Float3,TEXT("GetObjectOrientation(Parameters)"))
```

<a id="sym-1333123"></a>

## FHLSLMaterialTranslator::RotateAboutAxis

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11721 · function

```
int32 FHLSLMaterialTranslator::RotateAboutAxis(int32 NormalizedRotationAxisAndAngleIndex,int32 PositionOnAxisIndex,int32 PositionIndex)
```

AST · строки 11721–11742

```
11723 Если (NormalizedRotationAxisAndAngleIndex == INDEX_NONE || PositionOnAxisIndex == INDEX_NONE || PositionIndex == INDEX_NONE)
11727   Возвращает INDEX_NONE
11729 Иначе
11731   Объявляет — const EMaterialValueType PositionOnAxisType = GetParameterType(PositionOnAxisIndex);
11732   Объявляет — const EMaterialValueType PositionType = GetParameterType(PositionIndex);
11733   Объявляет — const EMaterialValueType InputType = IsLWCType(PositionOnAxisType) || IsLWCType(PositionType) ? MCT_LWCVector3 : MCT_Float3;
11734   Возвращает AddCodeChunk( MCT_Float3, TEXT("RotateAboutAxis(%s,%s,%s)"), *CoerceParameter(NormalizedRotationAxisAndAngleIndex,MCT_Float4), *CoerceParameter(PositionOnAxisIndex, InputType), *CoerceParameter(PositionIndex, InputType) )
```

<a id="sym-1333124"></a>

## FHLSLMaterialTranslator::TwoSidedSign

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11744 · function

```
int32 FHLSLMaterialTranslator::TwoSidedSign()
```

AST · строки 11744–11747

```
11746 Возвращает AddExternalCodeChunk(TEXT("TwoSidedSign"))
```

<a id="sym-1333125"></a>

## FHLSLMaterialTranslator::VertexNormal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11749 · function

```
int32 FHLSLMaterialTranslator::VertexNormal()
```

AST · строки 11749–11767

```
11751 Если (ShaderFrequency != SF_Vertex)
11753   Записывает в bUsesTransformVector значение true
11756 Объявляет — FString FiniteCode = FString("Parameters.TangentToWorld[2]");
11758 Если (IsAnalyticDerivEnabled() && ShaderFrequency != SF_Vertex)
11760   Объявляет — FString AnalyticCode = DerivativeAutogen.ConstructDeriv(FiniteCode, TEXT("Parameters.WorldGeoNormal_DDX"), TEXT("Parameters.WorldGeoNormal_DDY"), EDerivativeType::Float3);
11761   Возвращает AddCodeChunkInnerDeriv(*FiniteCode, *AnalyticCode, MCT_Float3, false, EDerivativeStatus::Valid)
11763 Иначе
11765   Возвращает AddInlinedCodeChunk(MCT_Float3, *FiniteCode)
```

<a id="sym-1333126"></a>

## FHLSLMaterialTranslator::VertexTangent

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11769 · function

```
int32 FHLSLMaterialTranslator::VertexTangent()
```

AST · строки 11769–11776

```
11771 Если (ShaderFrequency != SF_Vertex)
11773   Записывает в bUsesTransformVector значение true
11775 Возвращает AddExternalCodeChunk(TEXT("VertexTangent"))
```

<a id="sym-1333127"></a>

## FHLSLMaterialTranslator::PixelNormalWS

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11778 · function

```
int32 FHLSLMaterialTranslator::PixelNormalWS()
```

AST · строки 11778–11798

```
11780 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Compute)
11782   Возвращает NonPixelShaderExpressionError()
11784 Если (MaterialProperty == MP_Normal)
11786   Возвращает Errorf(TEXT("Invalid node PixelNormalWS used for Normal input."))
11788 Объявляет — const bool bIsStrictValidation = EnumHasAnyFlags(Material->GetMaterialTranslateValidationFlags(), EMaterialTranslateValidationFlags::Strict_RuntimeVirtualTexture);
11789 Если (bIsStrictValidation && bIsInRuntimeVirtualTextureOutput && bUsesVirtualTextureSampleForNormalProperty)
11791   Возвращает Errorf(TEXT("PixelNormalWS samples Virtual Textures and so is not allowed during Runtime Virtual Texture Output."))
11793 Если (ShaderFrequency != SF_Vertex)
11795   Записывает в bUsesTransformVector значение true
11797 Возвращает AddInlinedCodeChunk(MCT_Float3,TEXT("Parameters.WorldNormal"))
```

<a id="sym-1333128"></a>

## FHLSLMaterialTranslator::IsFirstPerson

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11800 · function

```
int32 FHLSLMaterialTranslator::IsFirstPerson()
```

AST · строки 11800–11803

```
11802 Возвращает AddExternalCodeChunk(TEXT("IsFirstPerson"))
```

<a id="sym-1333129"></a>

## FHLSLMaterialTranslator::Derivative

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11805 · function

```
int32 FHLSLMaterialTranslator::Derivative(int32 A,EDervativeComponent Component)
```

AST · строки 11805–11885

```
11807 Если (A == INDEX_NONE)
11809   Возвращает INDEX_NONE
11812 Если (ShaderFrequency == SF_Compute)
11815   Возвращает AddInlinedCodeChunk(MCT_Float, TEXT("0"))
11818 Если (ShaderFrequency != SF_Pixel)
11820   Возвращает NonPixelShaderExpressionError()
11823 Записывает в bUsesExplicitDerivatives значение true
11825 Объявляет — const FDerivInfo ADerivInfo = GetDerivInfo(A);
11826 Объявляет — const EMaterialValueType ResultType = MakeNonLWCType(ADerivInfo.Type);
11827 Объявляет — const bool bIsLWCType = IsLWCType(ADerivInfo.Type);
11828 Объявляет — const TCHAR* FunctionName = bIsLWCType ? TEXT("WSDd") : TEXT("DD");
11829 Объявляет — const TCHAR* FunctionNamePostfix = bIsLWCType ? TEXT("Demote") : TEXT("");
11832 Объявляет — const TCHAR* ComponentLowerCase = TEXT("");
11833 Объявляет — const TCHAR* ComponentUpperCase = TEXT("");
11834 Выбор ветви — switch (Component)
11836   Ветка EDervativeComponent::X
11837     Записывает в ComponentLowerCase значение TEXT("x")
11838     Записывает в ComponentUpperCase значение TEXT("X")
11839     Выходит из ближайшего цикла или switch — break;
11840   Ветка EDervativeComponent::Y
11841     Записывает в ComponentLowerCase значение TEXT("y")
11842     Записывает в ComponentUpperCase значение TEXT("Y")
11843     Выходит из ближайшего цикла или switch — break;
11844   Ветка default
11845     Вызывает checkNoEntry()
11846     Выходит из ближайшего цикла или switch — break;
11849 Если (bIsLWCType)
11851   Вызывает AddLWCFuncUsage(ELWCFunctionKind::Other)
11855 Объявляет — const EMaterialValueType ParameterType = GetParameterType(A);
11856 Объявляет — const TCHAR* CastType = TEXT("");
11858 Выбор ветви — switch (ParameterType)
11860   Ветка MCT_Float1
11860   Ветка MCT_Float
11860     Записывает в CastType значение TEXT("(float)")
11860     Выходит из ближайшего цикла или switch — break;
11861   Ветка MCT_Float2
11861     Записывает в CastType значение TEXT("(float2)")
11861     Выходит из ближайшего цикла или switch — break;
11862   Ветка MCT_Float3
11862     Записывает в CastType значение TEXT("(float3)")
11862     Выходит из ближайшего цикла или switch — break;
11863   Ветка MCT_Float4
11863     Записывает в CastType значение TEXT("(float4)")
11863     Выходит из ближайшего цикла или switch — break;
11866 Объявляет — const FString FiniteCode = FString::Printf(TEXT("%s%s%s(%s%s)"), FunctionName, bIsLWCType ? ComponentLowerCase : ComponentUpperCase, FunctionNamePostfix, CastType, *GetParameterCode(A));
11868 Если (IsAnalyticDerivEnabled() && ADerivInfo.DerivativeStatus == EDerivativeStatus::Valid)
11870   Объявляет — FString ADeriv = GetParameterCodeDeriv(A, CompiledPDV_Analytic);
11872   Объявляет — FString AnalyticCode = DerivativeAutogen.ConstructDeriv( FString::Printf(TEXT("%s.Dd%s"), *ADeriv, ComponentLowerCase), FString::Printf(TEXT("DD%s(%s.Ddx)"), ComponentUpperCase, *ADeriv), FString::Printf(TEXT("DD%s(%s.Ddy)"), ComponentUpperCase, *ADeriv), MakeNonLWCType(ADerivInfo.DerivType) );
11879   Возвращает AddCodeChunkInnerDeriv(*FiniteCode, *AnalyticCode, ResultType, false, EDerivativeStatus::Valid)
11881 Иначе
11883   Возвращает AddCodeChunkInnerDeriv(*FiniteCode, ResultType, false, (ADerivInfo.DerivativeStatus == EDerivativeStatus::Zero) ? EDerivativeStatus::Zero : EDerivativeStatus::NotValid)
```

<a id="sym-1333130"></a>

## FHLSLMaterialTranslator::DDX

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11887 · function

```
int32 FHLSLMaterialTranslator::DDX(int32 A)
```

Возвращает результат Derivative с аргументами A, EDervativeComponent::X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11887–11890

```
11889 Возвращает Derivative(A, EDervativeComponent::X)
```

<a id="sym-1333131"></a>

## FHLSLMaterialTranslator::DDY

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11892 · function

```
int32 FHLSLMaterialTranslator::DDY(int32 A)
```

Возвращает результат Derivative с аргументами A, EDervativeComponent::Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11892–11895

```
11894 Возвращает Derivative(A, EDervativeComponent::Y)
```

<a id="sym-1333132"></a>

## FHLSLMaterialTranslator::AntialiasedTextureMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11897 · function

```
int32 FHLSLMaterialTranslator::AntialiasedTextureMask(int32 Tex,int32 UV,float Threshold,uint8 Channel)
```

AST · строки 11897–11920

```
11899 Если (ErrorUnlessFeatureLevelSupported(ERHIFeatureLevel::SM5) == INDEX_NONE)
11901   Возвращает INDEX_NONE
11904 Если (Tex == INDEX_NONE || UV == INDEX_NONE)
11906   Возвращает INDEX_NONE
11909 Объявляет — int32 ThresholdConst = Constant(Threshold);
11910 Объявляет — int32 ChannelConst = Constant(Channel);
11911 Объявляет — FString TextureName = CoerceParameter(Tex, GetParameterType(Tex));
11913 Возвращает AddCodeChunk(MCT_Float, TEXT("AntialiasedTextureMask(%s,%sSampler,%s,%s,%s)"), *GetParameterCode(Tex), *TextureName, *GetParameterCode(UV), *GetParameterCode(ThresholdConst), *GetParameterCode(ChannelConst))
```

<a id="sym-1333133"></a>

## FHLSLMaterialTranslator::DepthOfFieldFunction

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11922 · function

```
int32 FHLSLMaterialTranslator::DepthOfFieldFunction(int32 Depth,int32 FunctionValueIndex)
```

AST · строки 11922–11932

```
11924 Если (Depth == INDEX_NONE)
11926   Возвращает INDEX_NONE
11929 Возвращает AddCodeChunk(MCT_Float, TEXT("MaterialExpressionDepthOfFieldFunction(%s, %d)"), *GetParameterCode(Depth), FunctionValueIndex)
```

<a id="sym-1333134"></a>

## FHLSLMaterialTranslator::PostVolumeUserFlagTestFunction

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11934 · function

```
int32 FHLSLMaterialTranslator::PostVolumeUserFlagTestFunction(int32 Input)
```

AST · строки 11934–11944

```
11936 Если (Input == INDEX_NONE)
11938   Возвращает INDEX_NONE
11941 Возвращает AddCodeChunk(MCT_Float, TEXT("PostVolumeUserFlagTest(%s)"), *GetParameterCode(Input))
```

<a id="sym-1333135"></a>

## FHLSLMaterialTranslator::Sobol

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11946 · function

```
int32 FHLSLMaterialTranslator::Sobol(int32 Cell,int32 Index,int32 Seed)
```

AST · строки 11946–11956

```
11948 Вызывает AddEstimatedTextureSample(2)
11950 Возвращает AddCodeChunk(MCT_Float2, TEXT("floor(%s) + float2(SobolIndex(SobolPixel(uint2(%s)), uint(%s)) ^ uint2(%s * 0x10000) & 0xffff) / 0x10000"), *GetParameterCode(Cell), *GetParameterCode(Cell), *GetParameterCode(Index), *GetParameterCode(Seed))
```

<a id="sym-1333136"></a>

## FHLSLMaterialTranslator::TemporalSobol

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11958 · function

```
int32 FHLSLMaterialTranslator::TemporalSobol(int32 Index,int32 Seed)
```

AST · строки 11958–11966

```
11960 Вызывает AddEstimatedTextureSample(2)
11962 Возвращает AddCodeChunk(MCT_Float2, TEXT("float2(SobolIndex(SobolPixel(uint2(Parameters.SvPosition.xy)), uint(View.StateFrameIndexMod8 + 8 * %s)) ^ uint2(%s * 0x10000) & 0xffff) / 0x10000"), *GetParameterCode(Index), *GetParameterCode(Seed))
```

<a id="sym-1333137"></a>

## FHLSLMaterialTranslator::Noise

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 11968 · function

```
int32 FHLSLMaterialTranslator::Noise(int32 Position,EPositionOrigin PositionOrigin,float Scale,int32 Quality,uint8 NoiseFunction,bool bTurbulence,int32 Levels,float OutputMin,float OutputMax,float LevelScale,int32 FilterWidth,bool bTiling,uint32 RepeatSize)
```

AST · строки 11968–12016

```
11970 Если (Position == INDEX_NONE || FilterWidth == INDEX_NONE)
11972   Возвращает INDEX_NONE
11975 Если (NoiseFunction == NOISEFUNCTION_SimplexTex || NoiseFunction == NOISEFUNCTION_GradientTex || NoiseFunction == NOISEFUNCTION_GradientTex3D)
11979   Вызывает AddEstimatedTextureSample()
11983 Записывает в Levels значение FMath::Clamp(Levels, 1, 10)
11985 Объявляет — int32 ScaleConst = Constant(Scale);
11986 Объявляет — int32 QualityConst = Constant(Quality);
11987 Объявляет — int32 NoiseFunctionConst = Constant(NoiseFunction);
11988 Объявляет — int32 TurbulenceConst = Constant(bTurbulence);
11989 Объявляет — int32 LevelsConst = Constant(Levels);
11990 Объявляет — int32 OutputMinConst = Constant(OutputMin);
11991 Объявляет — int32 OutputMaxConst = Constant(OutputMax);
11992 Объявляет — int32 LevelScaleConst = Constant(LevelScale);
11993 Объявляет — int32 TilingConst = Constant(bTiling);
11994 Объявляет — int32 RepeatSizeConst = Constant(RepeatSize);
11996 Если (PositionOrigin == EPositionOrigin::CameraRelative)
11999   Записывает в Position значение TransformPosition(MCB_TranslatedWorld, MCB_World, Position)
12002 Возвращает AddCodeChunk(MCT_Float, TEXT("MaterialExpressionNoise(%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s)"), *GetParameterCode(Position), *GetParameterCode(ScaleConst), *GetParameterCode(QualityConst), *GetParameterCode(NoiseFunctionConst), *GetParameterCode(TurbulenceConst), *GetParameterCode(LevelsConst), *GetParameterCode(OutputMinConst), *GetParameterCode(OutputMaxConst), *GetParameterCode(LevelScaleConst), *GetParameterCode(FilterWidth), *GetParameterCode(TilingConst), *GetParameterCode(RepeatSizeConst))
```

<a id="sym-1333138"></a>

## FHLSLMaterialTranslator::VectorNoise

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12018 · function

```
int32 FHLSLMaterialTranslator::VectorNoise(int32 Position,EPositionOrigin PositionOrigin,int32 Quality,uint8 NoiseFunction,bool bTiling,uint32 TileSize)
```

AST · строки 12018–12056

```
12020 Если (Position == INDEX_NONE)
12022   Возвращает INDEX_NONE
12025 Если (PositionOrigin == EPositionOrigin::CameraRelative)
12028   Записывает в Position значение TransformPosition(MCB_TranslatedWorld, MCB_World, Position)
12031 Объявляет — int32 QualityConst = Constant(Quality);
12032 Объявляет — int32 NoiseFunctionConst = Constant(NoiseFunction);
12033 Объявляет — int32 TilingConst = Constant(bTiling);
12034 Объявляет — int32 TileSizeConst = Constant(TileSize);
12036 Если (NoiseFunction == VNF_GradientALU || NoiseFunction == VNF_VoronoiALU)
12038   Возвращает AddCodeChunk(MCT_Float4, TEXT("MaterialExpressionVectorNoise(%s,%s,%s,%s,%s)"), *CoerceParameter(Position, MCT_Float3), // LWC_TODO - maybe possible/useful to add LWC-aware noise functions *GetParameterCode(QualityConst), *GetParameterCode(NoiseFunctionConst), *GetParameterCode(TilingConst), *GetParameterCode(TileSizeConst))
12046 Иначе
12048   Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionVectorNoise(%s,%s,%s,%s,%s).xyz"), *CoerceParameter(Position, MCT_Float3), *GetParameterCode(QualityConst), *GetParameterCode(NoiseFunctionConst), *GetParameterCode(TilingConst), *GetParameterCode(TileSizeConst))
```

<a id="sym-1333139"></a>

## FHLSLMaterialTranslator::ScalarBlueNoise

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12058 · function

```
int32 FHLSLMaterialTranslator::ScalarBlueNoise()
```

AST · строки 12058–12068

```
12060 Если (Material->GetMaterialDomain() != EMaterialDomain::MD_Surface)
12062   Вызывает Errorf(TEXT("ScalarBlueNoise node can only be used within Surface domain materials %s (asset: %s).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
12065 Вызывает AddEstimatedTextureSample(1)
12067 Возвращает AddCodeChunk(MCT_Float1, TEXT("ViewScalarBlueNoise(GetPixelPosition(Parameters), View.StateFrameIndex)"))
```

<a id="sym-1333140"></a>

## FHLSLMaterialTranslator::BlackBody

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12070 · function

```
int32 FHLSLMaterialTranslator::BlackBody(int32 Temp)
```

AST · строки 12070–12078

```
12072 Если ( Temp == INDEX_NONE )
12074   Возвращает INDEX_NONE
12077 Возвращает AddCodeChunk( MCT_Float3, TEXT("MaterialExpressionBlackBody(%s)"), *GetParameterCode(Temp) )
```

<a id="sym-1333141"></a>

## FHLSLMaterialTranslator::GetHairUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12080 · function

```
int32 FHLSLMaterialTranslator::GetHairUV()
```

AST · строки 12080–12083

```
12082 Возвращает AddCodeChunk(MCT_Float2, TEXT("MaterialExpressionGetHairUV(Parameters)"))
```

<a id="sym-1333142"></a>

## FHLSLMaterialTranslator::GetHairDimensions

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12085 · function

```
int32 FHLSLMaterialTranslator::GetHairDimensions()
```

AST · строки 12085–12088

```
12087 Возвращает AddCodeChunk(MCT_Float2, TEXT("MaterialExpressionGetHairDimensions(Parameters)"))
```

<a id="sym-1333143"></a>

## FHLSLMaterialTranslator::GetHairSeed

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12090 · function

```
int32 FHLSLMaterialTranslator::GetHairSeed()
```

AST · строки 12090–12093

```
12092 Возвращает AddCodeChunk(MCT_Float1, TEXT("MaterialExpressionGetHairSeed(Parameters)"))
```

<a id="sym-1333144"></a>

## FHLSLMaterialTranslator::GetHairClumpID

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12095 · function

```
int32 FHLSLMaterialTranslator::GetHairClumpID()
```

AST · строки 12095–12098

```
12097 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionGetHairClumpID(Parameters)"))
```

<a id="sym-1333145"></a>

## FHLSLMaterialTranslator::GetHairTangent

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12100 · function

```
int32 FHLSLMaterialTranslator::GetHairTangent(bool bUseTangentSpace)
```

AST · строки 12100–12103

```
12102 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionGetHairTangent(Parameters, %s)"), bUseTangentSpace ? TEXT("true") : TEXT("false"))
```

<a id="sym-1333146"></a>

## FHLSLMaterialTranslator::GetHairRootUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12105 · function

```
int32 FHLSLMaterialTranslator::GetHairRootUV()
```

AST · строки 12105–12108

```
12107 Возвращает AddCodeChunk(MCT_Float2, TEXT("MaterialExpressionGetHairRootUV(Parameters)"))
```

<a id="sym-1333147"></a>

## FHLSLMaterialTranslator::GetHairBaseColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12110 · function

```
int32 FHLSLMaterialTranslator::GetHairBaseColor()
```

AST · строки 12110–12113

```
12112 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionGetHairBaseColor(Parameters)"))
```

<a id="sym-1333148"></a>

## FHLSLMaterialTranslator::GetHairRoughness

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12115 · function

```
int32 FHLSLMaterialTranslator::GetHairRoughness()
```

AST · строки 12115–12118

```
12117 Возвращает AddCodeChunk(MCT_Float1, TEXT("MaterialExpressionGetHairRoughness(Parameters)"))
```

<a id="sym-1333149"></a>

## FHLSLMaterialTranslator::GetHairAO

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12120 · function

```
int32 FHLSLMaterialTranslator::GetHairAO()
```

AST · строки 12120–12123

```
12122 Возвращает AddCodeChunk(MCT_Float1, TEXT("MaterialExpressionGetHairAO(Parameters)"))
```

<a id="sym-1333150"></a>

## FHLSLMaterialTranslator::GetHairDepth

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12125 · function

```
int32 FHLSLMaterialTranslator::GetHairDepth()
```

AST · строки 12125–12128

```
12127 Возвращает AddCodeChunk(MCT_Float1, TEXT("MaterialExpressionGetHairDepth(Parameters)"))
```

<a id="sym-1333151"></a>

## FHLSLMaterialTranslator::GetHairCoverage

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12130 · function

```
int32 FHLSLMaterialTranslator::GetHairCoverage()
```

AST · строки 12130–12133

```
12132 Возвращает AddCodeChunk(MCT_Float1, TEXT("MaterialExpressionGetHairCoverage(Parameters)"))
```

<a id="sym-1333152"></a>

## FHLSLMaterialTranslator::GetHairAuxilaryData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12135 · function

```
int32 FHLSLMaterialTranslator::GetHairAuxilaryData()
```

AST · строки 12135–12138

```
12137 Возвращает AddCodeChunk(MCT_Float4, TEXT("MaterialExpressionGetHairAuxilaryData(Parameters)"))
```

<a id="sym-1333153"></a>

## FHLSLMaterialTranslator::GetHairAtlasUVs

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12140 · function

```
int32 FHLSLMaterialTranslator::GetHairAtlasUVs()
```

AST · строки 12140–12143

```
12142 Возвращает AddCodeChunk(MCT_Float2, TEXT("MaterialExpressionGetAtlasUVs(Parameters)"))
```

<a id="sym-1333154"></a>

## FHLSLMaterialTranslator::GetHairGroupIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12145 · function

```
int32 FHLSLMaterialTranslator::GetHairGroupIndex()
```

AST · строки 12145–12148

```
12147 Возвращает AddCodeChunk(MCT_Float1, TEXT("MaterialExpressionGetHairGroupIndex(Parameters)"))
```

<a id="sym-1333155"></a>

## FHLSLMaterialTranslator::GetHairColorFromMelanin

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12150 · function

```
int32 FHLSLMaterialTranslator::GetHairColorFromMelanin(int32 Melanin,int32 Redness,int32 DyeColor)
```

AST · строки 12150–12167

```
12152 Если (Melanin == INDEX_NONE)
12154   Возвращает INDEX_NONE
12157 Если (Redness == INDEX_NONE)
12159   Возвращает INDEX_NONE
12162 Если (DyeColor == INDEX_NONE)
12164   Возвращает INDEX_NONE
12166 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionGetHairColorFromMelanin(%s, %s, %s)"), *GetParameterCode(Melanin), *GetParameterCode(Redness), *GetParameterCode(DyeColor))
```

<a id="sym-1333156"></a>

## FHLSLMaterialTranslator::DistanceToNearestSurface

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12169 · function

```
int32 FHLSLMaterialTranslator::DistanceToNearestSurface(int32 PositionArg,EPositionOrigin PositionOrigin)
```

AST · строки 12169–12184

```
12171 Если (ErrorUnlessPlatformSupports(FDataDrivenShaderPlatformInfo::GetSupportsDistanceFields, TEXT("DistanceField")) == INDEX_NONE)
12173   Возвращает INDEX_NONE
12176 Если (PositionArg == INDEX_NONE)
12178   Возвращает INDEX_NONE
12181 Записывает в MaterialCompilationOutput.bUsesGlobalDistanceField значение true
12183 Возвращает AddCodeChunk(MCT_Float, TEXT("GetDistanceToNearestSurfaceGlobal(%s)"), *GetWorldPositionOrDefault(PositionArg, PositionOrigin))
```

<a id="sym-1333157"></a>

## FHLSLMaterialTranslator::DistanceFieldGradient

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12186 · function

```
int32 FHLSLMaterialTranslator::DistanceFieldGradient(int32 PositionArg,EPositionOrigin PositionOrigin)
```

AST · строки 12186–12201

```
12188 Если (ErrorUnlessPlatformSupports(FDataDrivenShaderPlatformInfo::GetSupportsDistanceFields, TEXT("DistanceField")) == INDEX_NONE)
12190   Возвращает INDEX_NONE
12193 Если (PositionArg == INDEX_NONE)
12195   Возвращает INDEX_NONE
12198 Записывает в MaterialCompilationOutput.bUsesGlobalDistanceField значение true
12200 Возвращает AddCodeChunk(MCT_Float3, TEXT("GetDistanceFieldGradientGlobal(%s)"), *GetWorldPositionOrDefault(PositionArg, PositionOrigin))
```

<a id="sym-1333158"></a>

## FHLSLMaterialTranslator::DistanceFieldApproxAO

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12203 · function

```
int32 FHLSLMaterialTranslator::DistanceFieldApproxAO(int32 PositionArg,EPositionOrigin PositionOrigin,int32 NormalArg,int32 BaseDistanceArg,int32 RadiusArg,uint32 NumSteps,float StepScale)
```

AST · строки 12203–12265

```
12205 Если (ErrorUnlessPlatformSupports(FDataDrivenShaderPlatformInfo::GetSupportsDistanceFields, TEXT("DistanceField")) == INDEX_NONE)
12207   Возвращает INDEX_NONE
12210 Если (PositionArg == INDEX_NONE)
12212   Возвращает INDEX_NONE
12215 Если (NormalArg == INDEX_NONE)
12217   Возвращает INDEX_NONE
12220 Если (BaseDistanceArg == INDEX_NONE)
12222   Возвращает INDEX_NONE
12225 Если (RadiusArg == INDEX_NONE)
12227   Возвращает INDEX_NONE
12230 Записывает в MaterialCompilationOutput.bUsesGlobalDistanceField значение true
12232 Записывает в NumSteps значение FMath::Clamp(NumSteps, 1, 4)
12233 Записывает в StepScale значение FMath::Max(StepScale, 1.0f)
12235 Объявляет — const int32 NumStepsConst = Constant(NumSteps);
12236 Объявляет — const int32 NumStepsMinus1Const = Constant(NumSteps - 1);
12237 Объявляет — const int32 StepScaleConst = Constant(StepScale);
12239 Объявляет — int32 StepDistance;
12240 Объявляет — int32 DistanceBias;
12241 Объявляет — int32 MaxDistance;
12243 Если (NumSteps == 1)
12245   Записывает в StepDistance значение Constant(0)
12246   Записывает в DistanceBias значение BaseDistanceArg
12247   Записывает в MaxDistance значение BaseDistanceArg
12249 Иначе
12251   Записывает в StepDistance значение Div(Sub(RadiusArg, BaseDistanceArg), Sub(Power(StepScaleConst, NumStepsMinus1Const), Constant(1)))
12252   Записывает в DistanceBias значение Sub(BaseDistanceArg, StepDistance)
12253   Записывает в MaxDistance значение RadiusArg
12256 Возвращает AddCodeChunk(MCT_Float, TEXT("CalculateDistanceFieldApproxAO(%s, %s, %s, %s, %s, %s, %s)"), *GetWorldPositionOrDefault(PositionArg, PositionOrigin), *CoerceParameter(NormalArg, MCT_Float3), *GetParameterCode(NumStepsConst), *CoerceParameter(StepDistance, MCT_Float), *GetParameterCode(StepScaleConst), *CoerceParameter(DistanceBias, MCT_Float), *CoerceParameter(MaxDistance, MCT_Float))
```

<a id="sym-1333159"></a>

## FHLSLMaterialTranslator::ProcessPhysicsField

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12267 · function

```
int32 FHLSLMaterialTranslator::ProcessPhysicsField(int32 PositionArg,EPositionOrigin PositionOrigin,const int32 OutputType,const int32 TargetIndex,const bool bSampleField)
```

AST · строки 12267–12323

```
12269 Если (FeatureLevel == ERHIFeatureLevel::ES3_1)
12272   Если (OutputType == EFieldOutputType::Field_Output_Vector)
12274     Возвращает Constant3(0.0f, 0.0f, 0.0f)
12276   Иначе
12276     Если (OutputType == EFieldOutputType::Field_Output_Scalar || OutputType == EFieldOutputType::Field_Output_Integer)
12278       Возвращает Constant(0.0f)
12282 Если (ErrorUnlessFeatureLevelSupported(ERHIFeatureLevel::SM5) == INDEX_NONE)
12284   Возвращает INDEX_NONE
12287 Если (PositionArg == INDEX_NONE)
12289   Возвращает INDEX_NONE
12292 Если (TargetIndex == INDEX_NONE)
12294   Возвращает INDEX_NONE
12297 Если (PositionOrigin == EPositionOrigin::CameraRelative)
12300   Записывает в PositionArg значение TransformPosition(MCB_TranslatedWorld, MCB_World, PositionArg)
12304 Если (OutputType == EFieldOutputType::Field_Output_Vector)
12306   Возвращает bSampleField ? AddCodeChunk(MCT_Float3, TEXT("MatPhysicsField_SamplePhysicsVectorField(%s,%d)"), *CoerceParameter(PositionArg, MCT_Float3), static_cast<uint8>(TargetIndex)) : AddCodeChunk(MCT_Float3, TEXT("MatPhysicsField_EvalPhysicsVectorField(%s,%d)"), *CoerceParameter(PositionArg, MCT_Float3), static_cast<uint8>(TargetIndex))
12309 Иначе
12309   Если (OutputType == EFieldOutputType::Field_Output_Scalar)
12311     Возвращает bSampleField ? AddCodeChunk(MCT_Float, TEXT("MatPhysicsField_SamplePhysicsScalarField(%s,%d)"), *CoerceParameter(PositionArg, MCT_Float3), static_cast<uint8>(TargetIndex)) : AddCodeChunk(MCT_Float, TEXT("MatPhysicsField_EvalPhysicsScalarField(%s,%d)"), *CoerceParameter(PositionArg, MCT_Float3), static_cast<uint8>(TargetIndex))
12314   Иначе
12314     Если (OutputType == EFieldOutputType::Field_Output_Integer)
12316       Возвращает bSampleField ? AddCodeChunk(MCT_Float, TEXT("MatPhysicsField_SamplePhysicsIntegerField(%s,%d)"), *CoerceParameter(PositionArg, MCT_Float3), static_cast<uint8>(TargetIndex)) : AddCodeChunk(MCT_Float, TEXT("MatPhysicsField_EvalPhysicsIntegerField(%s,%d)"), *CoerceParameter(PositionArg, MCT_Float3), static_cast<uint8>(TargetIndex))
12319     Иначе
12321       Возвращает INDEX_NONE
```

<a id="sym-1333160"></a>

## FHLSLMaterialTranslator::AtmosphericFogColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12325 · function

```
int32 FHLSLMaterialTranslator::AtmosphericFogColor(int32 WorldPosition,EPositionOrigin PositionOrigin)
```

Возвращает результат SkyAtmosphereAerialPerspective с аргументами WorldPosition, PositionOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12325–12328

```
12327 Возвращает SkyAtmosphereAerialPerspective(WorldPosition, PositionOrigin)
```

<a id="sym-1333161"></a>

## FHLSLMaterialTranslator::AtmosphericLightVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12330 · function

```
int32 FHLSLMaterialTranslator::AtmosphericLightVector()
```

AST · строки 12330–12333

```
12332 Возвращает AddExternalCodeChunk(TEXT("AtmosphericLightVector"))
```

<a id="sym-1333162"></a>

## FHLSLMaterialTranslator::AtmosphericLightColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12335 · function

```
int32 FHLSLMaterialTranslator::AtmosphericLightColor()
```

AST · строки 12335–12338

```
12337 Возвращает AddExternalCodeChunk(TEXT("AtmosphericLightColor"))
```

<a id="sym-1333163"></a>

## FHLSLMaterialTranslator::SkyAtmosphereLightIlluminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12340 · function

```
int32 FHLSLMaterialTranslator::SkyAtmosphereLightIlluminance(int32 WorldPosition,EPositionOrigin PositionOrigin,int32 LightIndex)
```

AST · строки 12340–12345

```
12342 Записывает в bUsesSkyAtmosphere значение true
12343 Объявляет — FString WorldPosCode = GetWorldPositionOrDefault(WorldPosition, PositionOrigin);
12344 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionSkyAtmosphereLightIlluminance(Parameters, %s, %d)"), *WorldPosCode, LightIndex)
```

<a id="sym-1333164"></a>

## FHLSLMaterialTranslator::SkyAtmosphereLightIlluminanceOnGround

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12347 · function

```
int32 FHLSLMaterialTranslator::SkyAtmosphereLightIlluminanceOnGround(int32 LightIndex)
```

AST · строки 12347–12351

```
12349 Записывает в bUsesSkyAtmosphere значение true
12350 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionSkyAtmosphereLightIlluminanceOnGround(Parameters, %d)"), LightIndex)
```

<a id="sym-1333165"></a>

## FHLSLMaterialTranslator::SkyAtmosphereLightDirection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12353 · function

```
int32 FHLSLMaterialTranslator::SkyAtmosphereLightDirection(int32 LightIndex)
```

AST · строки 12353–12357

```
12355 Записывает в bUsesSkyAtmosphere значение true
12356 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionSkyAtmosphereLightDirection(Parameters, %d)"), LightIndex)
```

<a id="sym-1333166"></a>

## FHLSLMaterialTranslator::SkyAtmosphereLightDiskLuminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12359 · function

```
int32 FHLSLMaterialTranslator::SkyAtmosphereLightDiskLuminance(int32 LightIndex,int32 OverrideAtmosphereLightDiscCosHalfApexAngle)
```

AST · строки 12359–12364

```
12361 Записывает в bUsesSkyAtmosphere значение true
12362 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionSkyAtmosphereLightDiskLuminance(Parameters, %d, %s)"), LightIndex, OverrideAtmosphereLightDiscCosHalfApexAngle == INDEX_NONE ? *GetParameterCode(Constant(-1.0f)) : *GetParameterCode(OverrideAtmosphereLightDiscCosHalfApexAngle))
```

<a id="sym-1333167"></a>

## FHLSLMaterialTranslator::SkyAtmosphereViewLuminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12366 · function

```
int32 FHLSLMaterialTranslator::SkyAtmosphereViewLuminance(int32 WorldDirectionOverrideCodeChunk)
```

AST · строки 12366–12380

```
12368 Если (WorldDirectionOverrideCodeChunk == INDEX_NONE)
12370   Объявляет — const int32 CameraVectorCode = CameraVector();
12371   Если (CameraVectorCode == INDEX_NONE)
12373     Возвращает INDEX_NONE
12375   Записывает в WorldDirectionOverrideCodeChunk значение Mul(Constant3(-1.0f, -1.0f, -1.0f), CameraVectorCode)
12378 Записывает в bUsesSkyAtmosphere значение true
12379 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionSkyAtmosphereViewLuminance(Parameters, %s)"), *GetParameterCode(WorldDirectionOverrideCodeChunk))
```

<a id="sym-1333168"></a>

## FHLSLMaterialTranslator::SkyAtmosphereAerialPerspective

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12382 · function

```
int32 FHLSLMaterialTranslator::SkyAtmosphereAerialPerspective(int32 WorldPosition,EPositionOrigin PositionOrigin)
```

AST · строки 12382–12387

```
12384 Записывает в bUsesSkyAtmosphere значение true
12385 Объявляет — FString WorldPosCode = GetWorldPositionOrDefault(WorldPosition, PositionOrigin);
12386 Возвращает AddCodeChunk(MCT_Float4, TEXT("MaterialExpressionSkyAtmosphereAerialPerspective(Parameters, %s)"), *WorldPosCode)
```

<a id="sym-1333169"></a>

## FHLSLMaterialTranslator::SkyAtmosphereDistantLightScatteredLuminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12389 · function

```
int32 FHLSLMaterialTranslator::SkyAtmosphereDistantLightScatteredLuminance()
```

AST · строки 12389–12393

```
12391 Записывает в bUsesSkyAtmosphere значение true
12392 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionSkyAtmosphereDistantLightScatteredLuminance(Parameters)"))
```

<a id="sym-1333170"></a>

## FHLSLMaterialTranslator::SkyLightEnvMapSample

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12395 · function

```
int32 FHLSLMaterialTranslator::SkyLightEnvMapSample(int32 DirectionCodeChunk,int32 RoughnessCodeChunk)
```

AST · строки 12395–12412

```
12397 Если (DirectionCodeChunk == INDEX_NONE || RoughnessCodeChunk == INDEX_NONE)
12399   Возвращает INDEX_NONE
12402 Если (Material->GetMaterialDomain() != MD_Surface)
12404   Возвращает Errorf(TEXT("The SkyLightEnvMapSample node can only be used when material Domain is set to Surface."))
12406 Если (Material->IsSky())
12408   Вызывает UE_LOGF(LogMaterial, Warning, "Using SkyLightEnvMapSample from a IsSky material can result in visual artifact. For instance, if the previous frame capture was super bright, it might leak onto a new frame, e.g. transtion from menu to game.")
12411 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionSkyLightEnvMapSample(%s, %s)"), *GetParameterCode(DirectionCodeChunk), *GetParameterCode(RoughnessCodeChunk))
```

<a id="sym-1333171"></a>

## FHLSLMaterialTranslator::MainDirectionalLightIlluminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12414 · function

```
int32 FHLSLMaterialTranslator::MainDirectionalLightIlluminance()
```

AST · строки 12414–12417

```
12416 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionMainDirectionalLightIlluminance()"))
```

<a id="sym-1333172"></a>

## FHLSLMaterialTranslator::MainDirectionalLightDirection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12419 · function

```
int32 FHLSLMaterialTranslator::MainDirectionalLightDirection()
```

AST · строки 12419–12422

```
12421 Возвращает AddCodeChunk(MCT_Float3, TEXT("MaterialExpressionMainDirectionalLightDirection()"))
```

<a id="sym-1333173"></a>

## FHLSLMaterialTranslator::SceneDepthWithoutWater

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12424 · function

```
int32 FHLSLMaterialTranslator::SceneDepthWithoutWater(int32 Offset,int32 ViewportUV,bool bUseOffset,float FallbackDepth)
```

AST · строки 12424–12471

```
12426 Если (ShaderFrequency == SF_Vertex)
12430   Возвращает Errorf(TEXT("Cannot read scene depth without water from the vertex shader."))
12433 Объявляет — const EMaterialDomain MaterialDomain = Material->GetMaterialDomain();
12435 Если (MaterialDomain != MD_PostProcess)
12437   Если (!Material->GetShadingModels().HasShadingModel(MSM_SingleLayerWater))
12439     Возвращает Errorf(TEXT("Can only read scene depth below water when material Shading Model is Single Layer Water or when material Domain is PostProcess."))
12442   Если (MaterialDomain != MD_Surface)
12444     Возвращает Errorf(TEXT("Can only read scene depth below water when material Domain is set to Surface or PostProcess."))
12447   Если (IsTranslucentBlendMode(Material->GetBlendMode()))
12449     Возвращает Errorf(TEXT("Can only read scene depth below water when material Blend Mode isn't translucent."))
12453 Если (Offset == INDEX_NONE && bUseOffset)
12455   Возвращает INDEX_NONE
12458 Вызывает AddEstimatedTextureSample()
12460 Объявляет — const FString UserDepthCode("MaterialExpressionSceneDepthWithoutWater(%s, %s)");
12461 Объявляет — const FString FallbackString(FString::SanitizeFloat(FallbackDepth));
12462 Объявляет — const int32 TexCoordCode = GetScreenAlignedUV(Offset, ViewportUV, bUseOffset);
12465 Возвращает AddCodeChunk( MCT_Float, *UserDepthCode, *GetParameterCode(TexCoordCode), *FallbackString )
```

<a id="sym-1333174"></a>

## FHLSLMaterialTranslator::GetCloudSampleAltitude

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12473 · function

```
int32 FHLSLMaterialTranslator::GetCloudSampleAltitude()
```

AST · строки 12473–12476

```
12475 Возвращает AddExternalCodeChunk(TEXT("GetCloudSampleAltitude"))
```

<a id="sym-1333175"></a>

## FHLSLMaterialTranslator::GetCloudSampleAltitudeInLayer

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12478 · function

```
int32 FHLSLMaterialTranslator::GetCloudSampleAltitudeInLayer()
```

AST · строки 12478–12481

```
12480 Возвращает AddExternalCodeChunk(TEXT("GetCloudSampleAltitudeInLayer"))
```

<a id="sym-1333176"></a>

## FHLSLMaterialTranslator::GetCloudSampleNormAltitudeInLayer

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12483 · function

```
int32 FHLSLMaterialTranslator::GetCloudSampleNormAltitudeInLayer()
```

AST · строки 12483–12486

```
12485 Возвращает AddExternalCodeChunk(TEXT("GetCloudSampleNormAltitudeInLayer"))
```

<a id="sym-1333177"></a>

## FHLSLMaterialTranslator::GetCloudSampleShadowSampleDistance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12488 · function

```
int32 FHLSLMaterialTranslator::GetCloudSampleShadowSampleDistance()
```

AST · строки 12488–12491

```
12490 Возвращает AddExternalCodeChunk(TEXT("GetCloudSampleShadowSampleDistance"))
```

<a id="sym-1333178"></a>

## FHLSLMaterialTranslator::GetVolumeSampleConservativeDensity

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12493 · function

```
int32 FHLSLMaterialTranslator::GetVolumeSampleConservativeDensity()
```

AST · строки 12493–12496

```
12495 Возвращает AddExternalCodeChunk(TEXT("GetVolumeSampleConservativeDensity"))
```

<a id="sym-1333179"></a>

## FHLSLMaterialTranslator::GetCloudEmptySpaceSkippingSphereCenterWorldPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12498 · function

```
int32 FHLSLMaterialTranslator::GetCloudEmptySpaceSkippingSphereCenterWorldPosition()
```

AST · строки 12498–12501

```
12500 Возвращает AddExternalCodeChunk(TEXT("GetCloudEmptySpaceSkippingSphereCenterWorldPosition"))
```

<a id="sym-1333180"></a>

## FHLSLMaterialTranslator::GetCloudEmptySpaceSkippingSphereRadius

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12503 · function

```
int32 FHLSLMaterialTranslator::GetCloudEmptySpaceSkippingSphereRadius()
```

AST · строки 12503–12506

```
12505 Возвращает AddExternalCodeChunk(TEXT("GetCloudEmptySpaceSkippingSphereRadius"))
```

<a id="sym-1333181"></a>

## FHLSLMaterialTranslator::CustomPrimitiveData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12508 · function

```
int32 FHLSLMaterialTranslator::CustomPrimitiveData(int32 OutputIndex,EMaterialValueType Type)
```

AST · строки 12508–12552

```
12510 Вызывает check(OutputIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloats)
12512 Объявляет — const int32 NumComponents = GetNumComponents(Type);
12514 Объявляет — FString HlslCode;
12517 Если (NumComponents > 1)
12519   Вызывает HlslCode.Append(FString::Printf(TEXT("float%d("), NumComponents))
12522 Цикл — for (int i = 0; i < NumComponents; i++)
12524   Объявляет — const int32 CurrentOutputIndex = OutputIndex + i;
12527   Если (CurrentOutputIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloats)
12529     Объявляет — const int32 CustomDataIndex = CurrentOutputIndex / 4;
12530     Объявляет — const int32 ElementIndex = CurrentOutputIndex % 4;
12532     Вызывает HlslCode.Append(FString::Printf(TEXT("GetPrimitiveData(Parameters).CustomPrimitiveData[%d][%d]"), CustomDataIndex, ElementIndex))
12534   Иначе
12536     Вызывает HlslCode.Append(TEXT("0.0f"))
12539   Если (i+1 < NumComponents)
12541     Вызывает HlslCode.Append(", ")
12546 Если (NumComponents > 1)
12548   Вызывает HlslCode.AppendChar(')')
12551 Возвращает AddCodeChunkZeroDeriv(Type, TEXT("%s"), *HlslCode)
```

<a id="sym-1333182"></a>

## FHLSLMaterialTranslator::ShadingModel

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12554 · function

```
int32 FHLSLMaterialTranslator::ShadingModel(EMaterialShadingModel InSelectedShadingModel)
```

AST · строки 12554–12568

```
12557 Объявляет — uint32 PlatformShadingModelsMask = GetPlatformShadingModelsMask(Platform);
12558 Если ((PlatformShadingModelsMask & (1u << (uint32)InSelectedShadingModel)) == 0)
12560   Записывает в InSelectedShadingModel значение MSM_DefaultLit
12563 Если (InSelectedShadingModel < MSM_NUM)
12565   Вызывает ShadingModelsFromCompilation.AddShadingModel(InSelectedShadingModel)
12567 Возвращает AddInlinedCodeChunk(MCT_ShadingModel, TEXT("%d"), InSelectedShadingModel)
```

<a id="sym-1333183"></a>

## FHLSLMaterialTranslator::DefaultMaterialAttributes

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12570 · function

```
int32 FHLSLMaterialTranslator::DefaultMaterialAttributes()
```

AST · строки 12570–12595

```
12573 Объявляет — int32 Attributes = AddCodeChunk(MCT_MaterialAttributes, TEXT("(FMaterialAttributes)0"));
12574 Объявляет — FString AttributesStr = CoerceParameter(Attributes, MCT_MaterialAttributes);
12577 Перебор — for (FGuid AttributeGUID : FMaterialAttributeDefinitionMap::GetOrderedVisibleAttributeList())
12579   Если (FMaterialAttributeDefinitionMap::GetValueType(AttributeGUID) == MCT_Substrate)
12581     Переходит к следующей итерации — continue;
12584   Если (FMaterialAttributeDefinitionMap::GetShaderFrequency(AttributeGUID) != ShaderFrequency)
12586     Переходит к следующей итерации — continue;
12589   Объявляет — const FString PropertyName = FMaterialAttributeDefinitionMap::GetAttributeName(AttributeGUID);
12590   Объявляет — const int32 Default = FMaterialAttributeDefinitionMap::CompileDefaultExpression(this, AttributeGUID);
12591   Записывает в Attributes значение AddCodeChunk(MCT_MaterialAttributes, TEXT("FMaterialAttributes_Set%s(%s, %s)"), *PropertyName, *GetParameterCode(Attributes), *GetParameterCode(Default))
12594 Возвращает Attributes
```

<a id="sym-1333184"></a>

## FHLSLMaterialTranslator::SetMaterialAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12597 · function

```
int32 FHLSLMaterialTranslator::SetMaterialAttribute(int32 MaterialAttributes,int32 Value,const FGuid & AttributeID)
```

AST · строки 12597–12652

```
12599 Объявляет — const EMaterialProperty Property = FMaterialAttributeDefinitionMap::GetProperty(AttributeID);
12600 Объявляет — const FString PropertyName = FMaterialAttributeDefinitionMap::GetAttributeName(AttributeID);
12601 Объявляет — const EMaterialValueType PropertyType = FMaterialAttributeDefinitionMap::GetValueType(AttributeID);
12602 Объявляет — const EShaderFrequency Frequency = FMaterialAttributeDefinitionMap::GetShaderFrequency(AttributeID);
12604 Если (MaterialAttributes == INDEX_NONE || GetParameterType(MaterialAttributes) != MCT_MaterialAttributes)
12607   Возвращает Error(TEXT("Expected MaterialAttributes"))
12610 Если (Frequency != ShaderFrequency)
12612   Возвращает Errorf(TEXT("Can't set material attribute %s from shader stage %d"), *PropertyName, ShaderFrequency)
12615 Объявляет — const int32 CastValue = ValidCast(Value, PropertyType);
12616 Объявляет — FMaterialUniformExpression* UniformExpression = GetParameterUniformExpression(CastValue);
12617 Объявляет — bool bSetDefaultValue = false;
12618 Если (UniformExpression && UniformExpression->IsConstant())
12620   Объявляет — FMaterialRenderContext Context(nullptr, *Material, nullptr);
12621   Объявляет — FLinearColor ConstantValue(ForceInitToZero);
12622   Вызывает UniformExpression->GetNumberValue(Context, ConstantValue)
12623   Объявляет — const FVector4f DefaultValue = FMaterialAttributeDefinitionMap::GetDefaultValue(AttributeID);
12624   Записывает в bSetDefaultValue значение (ConstantValue == FLinearColor(DefaultValue))
12627 Объявляет — uint64 AttributeMask = GetParameterMaterialAttributeMask(MaterialAttributes);
12628 Если (bSetDefaultValue)
12630   Если (!(AttributeMask & (1ull << Property)))
12633     Возвращает MaterialAttributes
12636   Обновляет AttributeMask операцией &= с ~(1ull << Property)
12638 Иначе
12641   Обновляет AttributeMask операцией |= с (1ull << Property)
12644 Объявляет — const int32 Result = AddCodeChunk(MCT_MaterialAttributes, TEXT("FMaterialAttributes_Set%s(%s, %s)"), *PropertyName, *GetParameterCode(MaterialAttributes), *GetParameterCode(CastValue));
12649 Вызывает SetParameterMaterialAttributes(Result, AttributeMask)
12651 Возвращает Result
```

<a id="sym-1333185"></a>

## FHLSLMaterialTranslator::BeginScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12654 · function

```
int32 FHLSLMaterialTranslator::BeginScope()
```

AST · строки 12654–12659

```
12656 Объявляет — const int32 Result = AddCodeChunk(MCT_VoidStatement, TEXT(""));
12657 Вызывает ScopeStack.Add(Result)
12658 Возвращает Result
```

<a id="sym-1333186"></a>

## FHLSLMaterialTranslator::BeginScope_If

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12661 · function

```
int32 FHLSLMaterialTranslator::BeginScope_If(int32 Condition)
```

AST · строки 12661–12673

```
12663 Объявляет — const int32 ConditionAsFloat = ForceCast(Condition, MCT_Float1);
12664 Если (ConditionAsFloat == INDEX_NONE)
12666   Возвращает INDEX_NONE
12669 Объявляет — const int32 Result = AddCodeChunk(MCT_VoidStatement, TEXT("if (%s != 0.0f)"), *GetParameterCode(ConditionAsFloat));
12670 Вызывает ScopeStack.Add(Result)
12672 Возвращает Result
```

<a id="sym-1333187"></a>

## FHLSLMaterialTranslator::BeginScope_Else

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12675 · function

```
int32 FHLSLMaterialTranslator::BeginScope_Else()
```

AST · строки 12675–12681

```
12677 Объявляет — const int32 Result = AddCodeChunk(MCT_VoidStatement, TEXT("else"));
12678 Вызывает ScopeStack.Add(Result)
12680 Возвращает Result
```

<a id="sym-1333188"></a>

## FHLSLMaterialTranslator::BeginScope_For

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12683 · function

```
int32 FHLSLMaterialTranslator::BeginScope_For(const UMaterialExpression * Expression,int32 StartIndex,int32 EndIndex,int32 IndexStep)
```

AST · строки 12683–12703

```
12685 Объявляет — const int32 StartIndexAsFloat = ForceCast(StartIndex, MCT_Float1);
12686 Объявляет — const int32 EndIndexAsFloat = ForceCast(EndIndex, MCT_Float1);
12687 Объявляет — const int32 IndexStepAsFloat = ForceCast(IndexStep, MCT_Float1);
12688 Если (StartIndexAsFloat == INDEX_NONE || EndIndexAsFloat == INDEX_NONE || IndexStepAsFloat == INDEX_NONE)
12690   Возвращает INDEX_NONE
12693 Объявляет — const int32 LoopIndex = NumForLoops[ShaderFrequency]++;
12694 Вызывает check(!ForLoopMap[ShaderFrequency].Contains(Expression))
12695 Вызывает ForLoopMap[ShaderFrequency].Add(Expression, LoopIndex)
12697 Объявляет — const int32 Result = AddCodeChunk(MCT_VoidStatement, TEXT("for (float ForLoopCounter%d = %s; ForLoopCounter%d < %s; ForLoopCounter%d += %s)"), LoopIndex, *GetParameterCode(StartIndexAsFloat), LoopIndex, *GetParameterCode(EndIndexAsFloat), LoopIndex, *GetParameterCode(IndexStepAsFloat));
12701 Вызывает ScopeStack.Add(Result)
12702 Возвращает Result
```

<a id="sym-1333189"></a>

## FHLSLMaterialTranslator::EndScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12705 · function

```
int32 FHLSLMaterialTranslator::EndScope()
```

Возвращает результат ScopeStack.Pop с аргументами EAllowShrinking::No. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12705–12708

```
12707 Возвращает ScopeStack.Pop(EAllowShrinking::No)
```

<a id="sym-1333190"></a>

## FHLSLMaterialTranslator::ForLoopIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12710 · function

```
int32 FHLSLMaterialTranslator::ForLoopIndex(const UMaterialExpression * Expression)
```

AST · строки 12710–12718

```
12712 Объявляет — const int32* Result = ForLoopMap[ShaderFrequency].Find(Expression);
12713 Если (Result)
12715   Возвращает AddInlinedCodeChunk(MCT_Float1, TEXT("ForLoopCounter%d"), *Result)
12717 Возвращает Error(TEXT("Expression is not a for-loop"))
```

<a id="sym-1333191"></a>

## FHLSLMaterialTranslator::ReturnMaterialAttributes

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12720 · function

```
int32 FHLSLMaterialTranslator::ReturnMaterialAttributes(int32 MaterialAttributes)
```

AST · строки 12720–12732

```
12722 Если (MaterialAttributes == INDEX_NONE || GetParameterType(MaterialAttributes) != MCT_MaterialAttributes)
12725   Возвращает Error(TEXT("Expected MaterialAttributes"))
12728 Объявляет — const uint64 AttributeMask = GetParameterMaterialAttributeMask(MaterialAttributes);
12729 Обновляет MaterialAttributesReturned[ShaderFrequency] операцией |= с AttributeMask
12731 Возвращает AddCodeChunk(MCT_VoidStatement, TEXT("return %s;"), *GetParameterCode(MaterialAttributes))
```

<a id="sym-1333192"></a>

## FHLSLMaterialTranslator::SetLocal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12734 · function

```
int32 FHLSLMaterialTranslator::SetLocal(const FName & LocalName,int32 Value)
```

AST · строки 12734–12755

```
12736 Объявляет — const int32 ValueAsFloat = ForceCast(Value, MCT_Float1);
12737 Если (ValueAsFloat == INDEX_NONE)
12739   Возвращает INDEX_NONE
12742 Объявляет — FMaterialLocalVariableEntry& Entry = LocalVariables[ShaderFrequency].FindOrAdd(LocalName);
12743 Если (Entry.DeclarationCodeIndex == INDEX_NONE)
12745   Записывает в Entry.Name значение LocalName.ToString()
12746   Записывает в Entry.DeclarationCodeIndex значение AddCodeChunk(MCT_VoidStatement, TEXT("float %s = %s;"), *Entry.Name, *GetParameterCode(ValueAsFloat))
12747   Возвращает Entry.DeclarationCodeIndex
12749 Иначе
12752   Вызывает AddCodeChunkToCurrentScope(Entry.DeclarationCodeIndex)
12753   Возвращает AddCodeChunk(MCT_VoidStatement, TEXT("%s = %s;"), *Entry.Name, *GetParameterCode(ValueAsFloat))
```

<a id="sym-1333193"></a>

## FHLSLMaterialTranslator::GetLocal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12757 · function

```
int32 FHLSLMaterialTranslator::GetLocal(const FName & LocalName)
```

AST · строки 12757–12768

```
12759 Объявляет — const FMaterialLocalVariableEntry* Entry = LocalVariables[ShaderFrequency].Find(LocalName);
12760 Если (!Entry)
12762   Возвращает Errorf(TEXT("Local %s used before being set"), *LocalName.ToString())
12766 Вызывает AddCodeChunkToCurrentScope(Entry->DeclarationCodeIndex)
12767 Возвращает AddInlinedCodeChunk(MCT_Float1, TEXT("%s"), *Entry->Name)
```

<a id="sym-1333194"></a>

## FHLSLMaterialTranslator::NeuralOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12770 · function

```
int32 FHLSLMaterialTranslator::NeuralOutput(int32 ViewportUV,uint32 NeuralIndexType)
```

AST · строки 12770–12809

```
12772 Если (Material->GetMaterialDomain() != MD_PostProcess)
12774   Вызывает Errorf(TEXT("NNE Output Node are only available on post process material."))
12777 Вызывает AddEstimatedTextureSample()
12778 Записывает в MaterialCompilationOutput.bUsedWithNeuralNetworks значение true
12780 Если (NeuralIndexType == 0)
12782   Если (ViewportUV == INDEX_NONE)
12784     Записывает в ViewportUV значение AddInlinedCodeChunk(MCT_Float2, TEXT("GetViewportUV(Parameters)"))
12787   Возвращает AddCodeChunk(MCT_Float4, TEXT("NeuralTextureOutput(Parameters,%s)"), *CoerceParameter(ViewportUV, MCT_Float2))
12790 Иначе
12790   Если (NeuralIndexType == 1)
12792     Объявляет — int32 BufferIndex = INDEX_NONE;
12794     Если (ViewportUV == INDEX_NONE)
12796       Записывает в ViewportUV значение AddInlinedCodeChunk(MCT_Float2, TEXT("GetViewportUV(Parameters)"))
12797       Записывает в BufferIndex значение AppendVector(Constant2(0.0f, 0.0f), ViewportUV)
12799     Иначе
12801       Записывает в BufferIndex значение ViewportUV
12804     Возвращает AddCodeChunk(MCT_Float4, TEXT("NeuralBufferOutput(Parameters,%s)"), *CoerceParameter(BufferIndex, MCT_Float4))
12808 Возвращает INDEX_NONE
```

<a id="sym-1333195"></a>

## FHLSLMaterialTranslator::SubstrateCompilationRegisterOperator

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12811 · function

```
FSubstrateOperator & FHLSLMaterialTranslator::SubstrateCompilationRegisterOperator(int32 OperatorType,FGuid SubstrateExpressionGuid,FGuid ChildMaterialExpressionGuid,UMaterialExpression * Parent,FGuid SubstrateParentExpressionGuid,bool bUseParameterBlending)
```

Возвращает результат SubstrateTranslatorData.SubstrateCompilationRegisterOperator с аргументами OperatorType, SubstrateExpressionGuid, ChildMaterialExpressionGuid, Parent, SubstrateParentExpressionGuid, bUseParameterBlending. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12811–12814

```
12813 Возвращает SubstrateTranslatorData.SubstrateCompilationRegisterOperator(OperatorType, SubstrateExpressionGuid, ChildMaterialExpressionGuid, Parent, SubstrateParentExpressionGuid, bUseParameterBlending)
```

<a id="sym-1333196"></a>

## FHLSLMaterialTranslator::SubstrateCompilationGetOperator

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12816 · function

```
FSubstrateOperator & FHLSLMaterialTranslator::SubstrateCompilationGetOperator(FGuid SubstrateExpressionGuid)
```

Возвращает результат SubstrateTranslatorData.SubstrateCompilationGetOperator с аргументами SubstrateExpressionGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12816–12819

```
12818 Возвращает SubstrateTranslatorData.SubstrateCompilationGetOperator(SubstrateExpressionGuid)
```

<a id="sym-1333197"></a>

## FHLSLMaterialTranslator::SubstrateCompilationGetOperatorFromIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12821 · function

```
FSubstrateOperator * FHLSLMaterialTranslator::SubstrateCompilationGetOperatorFromIndex(int32 OperatorIndex)
```

Возвращает результат SubstrateTranslatorData.SubstrateCompilationGetOperatorFromIndex с аргументами OperatorIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12821–12824

```
12823 Возвращает SubstrateTranslatorData.SubstrateCompilationGetOperatorFromIndex(OperatorIndex)
```

<a id="sym-1333198"></a>

## FHLSLMaterialTranslator::SubstrateCompilationInfoRegisterSharedLocalBasis

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12826 · function

```
FSubstrateRegisteredSharedLocalBasis FHLSLMaterialTranslator::SubstrateCompilationInfoRegisterSharedLocalBasis(int32 NormalCodeChunk)
```

AST · строки 12826–12852

```
12830 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateTranslatorData.SubstrateCompilationContext[SubstrateTranslatorData.CurrentSubstrateCompilationContext];
12831 Вызывает check(NormalCodeChunk != INDEX_NONE)
12832 Вызывает check(SubstrateCtx.NextFreeSubstrateShaderNormalIndex < 255)
12834 Объявляет — FSubstrateRegisteredSharedLocalBasis SubstrateRegisteredSharedLocalBasis;
12835 Записывает в SubstrateRegisteredSharedLocalBasis.NormalCodeChunk значение NormalCodeChunk
12836 Записывает в SubstrateRegisteredSharedLocalBasis.NormalCodeChunkHash значение GetParameterHash(NormalCodeChunk)
12837 Записывает в SubstrateRegisteredSharedLocalBasis.TangentCodeChunk значение INDEX_NONE
12838 Записывает в SubstrateRegisteredSharedLocalBasis.TangentCodeChunkHash значение GetParameterHash(INDEX_NONE)
12839 Записывает в SubstrateRegisteredSharedLocalBasis.GraphSharedLocalBasisIndex значение SubstrateCtx.NextFreeSubstrateShaderNormalIndex++
12843 Объявляет — TArray<FSubstrateSharedLocalBasesInfo*> NormalInfos;
12844 Вызывает SubstrateCtx.CodeChunkToSubstrateSharedLocalBasis.MultiFindPointer(SubstrateRegisteredSharedLocalBasis.NormalCodeChunkHash, NormalInfos)
12845 Если (NormalInfos.Num() == 0)
12847   Вызывает SubstrateCtx.CodeChunkToSubstrateSharedLocalBasis.Add(SubstrateRegisteredSharedLocalBasis.NormalCodeChunkHash, { SubstrateRegisteredSharedLocalBasis, *GetParameterCode(SubstrateRegisteredSharedLocalBasis.NormalCodeChunk), FString() })
12848   Возвращает SubstrateRegisteredSharedLocalBasis
12851 Возвращает NormalInfos[0]->SharedData
```

<a id="sym-1333199"></a>

## FHLSLMaterialTranslator::SubstrateCompilationInfoRegisterSharedLocalBasis

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12854 · function

```
FSubstrateRegisteredSharedLocalBasis FHLSLMaterialTranslator::SubstrateCompilationInfoRegisterSharedLocalBasis(int32 NormalCodeChunk,int32 TangentCodeChunk)
```

AST · строки 12854–12893

```
12858 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateTranslatorData.SubstrateCompilationContext[SubstrateTranslatorData.CurrentSubstrateCompilationContext];
12859 Вызывает check(NormalCodeChunk != INDEX_NONE)
12860 Вызывает check(SubstrateCtx.NextFreeSubstrateShaderNormalIndex < 255)
12863 Объявляет — FSubstrateRegisteredSharedLocalBasis SubstrateRegisteredSharedLocalBasis;
12864 Записывает в SubstrateRegisteredSharedLocalBasis.NormalCodeChunk значение NormalCodeChunk
12865 Записывает в SubstrateRegisteredSharedLocalBasis.NormalCodeChunkHash значение GetParameterHash(NormalCodeChunk)
12866 Записывает в SubstrateRegisteredSharedLocalBasis.TangentCodeChunk значение TangentCodeChunk
12867 Записывает в SubstrateRegisteredSharedLocalBasis.TangentCodeChunkHash значение GetParameterHash(TangentCodeChunk)
12868 Записывает в SubstrateRegisteredSharedLocalBasis.GraphSharedLocalBasisIndex значение SubstrateCtx.NextFreeSubstrateShaderNormalIndex++
12871 Объявляет — TArray<FSubstrateSharedLocalBasesInfo*> NormalInfos;
12872 Вызывает SubstrateCtx.CodeChunkToSubstrateSharedLocalBasis.MultiFindPointer(SubstrateRegisteredSharedLocalBasis.NormalCodeChunkHash, NormalInfos)
12873 Перебор — for (FSubstrateSharedLocalBasesInfo* NormalInfo : NormalInfos)
12877   Если (SubstrateRegisteredSharedLocalBasis.TangentCodeChunkHash == NormalInfo->SharedData.TangentCodeChunk)
12879     Возвращает NormalInfo->SharedData
12881   Иначе
12881     Если (NormalInfo->SharedData.TangentCodeChunk == INDEX_NONE)
12883       Записывает в NormalInfo->SharedData.TangentCodeChunk значение TangentCodeChunk
12884       Записывает в NormalInfo->SharedData.TangentCodeChunkHash значение SubstrateRegisteredSharedLocalBasis.TangentCodeChunkHash
12885       Записывает в NormalInfo->TangentCode значение *GetParameterCode(TangentCodeChunk)
12886       Возвращает NormalInfo->SharedData
12891 Вызывает SubstrateCtx.CodeChunkToSubstrateSharedLocalBasis.Add(SubstrateRegisteredSharedLocalBasis.NormalCodeChunkHash, { SubstrateRegisteredSharedLocalBasis, *GetParameterCode(SubstrateRegisteredSharedLocalBasis.NormalCodeChunk), *GetParameterCode(SubstrateRegisteredSharedLocalBasis.TangentCodeChunk) })
12892 Возвращает SubstrateRegisteredSharedLocalBasis
```

<a id="sym-1333200"></a>

## FHLSLMaterialTranslator::GetSubstrateSharedLocalBasisIndexMacro

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12895 · function

```
FString FHLSLMaterialTranslator::GetSubstrateSharedLocalBasisIndexMacro(const FSubstrateRegisteredSharedLocalBasis & SharedLocalBasis)
```

Возвращает результат Substrate::GetSubstrateSharedLocalBasisIndexMacroInner с аргументами SharedLocalBasis, SubstrateTranslatorData.CurrentSubstrateCompilationContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12895–12898

```
12897 Возвращает Substrate::GetSubstrateSharedLocalBasisIndexMacroInner(SharedLocalBasis, SubstrateTranslatorData.CurrentSubstrateCompilationContext)
```

<a id="sym-1333201"></a>

## FHLSLMaterialTranslator::SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12900 · function

```
int32 FHLSLMaterialTranslator::SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 ACodeChunk,int32 BCodeChunk)
```

AST · строки 12900–12907

```
12902 Если (ACodeChunk == INDEX_NONE || BCodeChunk == INDEX_NONE)
12904   Возвращает INDEX_NONE
12906 Возвращает AddCodeChunk(MCT_Float, TEXT("AddParameterBlendingBSDFCoverageToNormalMix(%s, %s)"), *GetParameterCode(ACodeChunk), *GetParameterCode(BCodeChunk))
```

<a id="sym-1333202"></a>

## FHLSLMaterialTranslator::SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12909 · function

```
int32 FHLSLMaterialTranslator::SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 TopCodeChunk)
```

AST · строки 12909–12916

```
12911 Если (TopCodeChunk == INDEX_NONE)
12913   Возвращает INDEX_NONE
12915 Возвращает AddCodeChunk(MCT_Float, TEXT("VerticalLayeringParameterBlendingBSDFCoverageToNormalMix(%s)"), *GetParameterCode(TopCodeChunk))
```

<a id="sym-1333203"></a>

## FHLSLMaterialTranslator::SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12918 · function

```
int32 FHLSLMaterialTranslator::SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 BackgroundCodeChunk,int32 ForegroundCodeChunk,int32 HorizontalMixCodeChunk)
```

AST · строки 12918–12925

```
12920 Если (BackgroundCodeChunk == INDEX_NONE || ForegroundCodeChunk == INDEX_NONE || HorizontalMixCodeChunk == INDEX_NONE)
12922   Возвращает INDEX_NONE
12924 Возвращает AddCodeChunk(MCT_Float, TEXT("HorizontalMixingParameterBlendingBSDFCoverageToNormalMix(%s, %s, %s)"), *GetParameterCode(BackgroundCodeChunk), *GetParameterCode(ForegroundCodeChunk), *GetParameterCode(HorizontalMixCodeChunk))
```

<a id="sym-1333204"></a>

## FHLSLMaterialTranslator::SubstrateCreateAndRegisterNullMaterial

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12927 · function

```
int32 FHLSLMaterialTranslator::SubstrateCreateAndRegisterNullMaterial()
```

AST · строки 12927–12931

```
12929 Объявляет — int32 OutputCodeChunk = AddInlinedCodeChunk(MCT_Substrate, TEXT("GetInitialisedSubstrateData()"));
12930 Возвращает OutputCodeChunk
```

<a id="sym-1333205"></a>

## FHLSLMaterialTranslator::SubstrateGetCastParameterCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12933 · function

```
FString FHLSLMaterialTranslator::SubstrateGetCastParameterCode(int32 Index,EMaterialValueType DestType)
```

AST · строки 12933–12944

```
12935 Объявляет — const int32 CastParameter = ForceCast(Index, DestType);
12938 Если (CastParameter == INDEX_NONE)
12940   Возвращает FString()
12943 Возвращает GetParameterCode(CastParameter)
```

<a id="sym-1333206"></a>

## FHLSLMaterialTranslator::SubstrateGetCastParameterCodeWithDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12946 · function

```
FString FHLSLMaterialTranslator::SubstrateGetCastParameterCodeWithDeriv(int32 Index,EMaterialValueType DestType)
```

AST · строки 12946–12957

```
12948 Объявляет — int32 CastParameter = ForceCast(Index, DestType);
12949 Если (IsAnalyticDerivEnabled())
12951   Возвращает GetParameterCodeDeriv(CastParameter, CompiledPDV_Analytic)
12953 Иначе
12955   Возвращает GetParameterCode(CastParameter)
```

<a id="sym-1333207"></a>

## FHLSLMaterialTranslator::SubstrateSlabBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 12959 · function

```
int32 FHLSLMaterialTranslator::SubstrateSlabBSDF(int32 DiffuseAlbedo,int32 F0,int32 F90,int32 Roughness,int32 Anisotropy,int32 SSSProfileId,int32 SSSMFP,int32 SSSMFPScale,int32 SSSPhaseAniso,int32 SSSType,int32 EmissiveColor,int32 SecondRoughness,int32 SecondRoughnessWeight,int32 SecondRoughnessAsSimpleClearCoat,int32 ClearCoatBottomNormal,int32 FuzzAmount,int32 FuzzColor,int32 FuzzRoughness,int32 Thickness,int32 GlintValue,int32 GlintUV,int32 SpecularProfileId,bool bIsAtTheBottomOfTopology,int32 Normal,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

AST с фрагментами · строки 12959–13122

```
12973 Объявляет — const FString NormalCode = GetParameterCode(Normal);
12974 Объявляет — const FString TangentCode = Tangent != INDEX_NONE ? *GetParameterCode(Tangent) : TEXT("NONE");
12975 Объявляет — const FString ThicknessCode = GetParameterCode(Thickness);
12976 Объявляет — const bool bIsThinSurface = Material->IsThinSurface();
12978 Объявляет — int32 ClearCoatUseSecondNormal = Constant(ClearCoatBottomNormal != Normal ? 1.0f : 0.0f);
12980 Если (PromoteToOperator)
12982   Если (PromoteToOperator->Index == INDEX_NONE || PromoteToOperator->BSDFIndex == INDEX_NONE)
12984     Вызывает Errorf(TEXT("Invalid SubstrateSlabBSDF operator and BSDF indices during promotion in Material %s (asset: %s).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
12985     Возвращает INDEX_NONE
12988   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(GetSubstrateSlabBSDF(Parameters.SubstratePixelFootprint,\n\
				/*Normal*/                           %s,\n\
				/*DiffuseAlbedo*/                    %s,\n\
				/*F0*/                               %s,\n\
				/*F90*/                              %s,\n\
				/*Roughness*/                        %s,\n\
				/*Anisotropy*/                       %s,\n\
				/*SSSProfileId*/                     ExtractSubsurfaceProfileInt(%s),\n\
				/*bSupportDefaultSSSProfile*/		 false,\n\
				/*SSSMFP*/                           %s,\n\
				/*SSSMFPScale*/                      %s,\n\
				/*SSSPhaseAniso*/                    %s,\n\
				/*SSSType*/                          %s,\n\
				/*EmissiveColor*/                    %s,\n\
				/*SecondRoughness*/                  %s,\n\
				/*SecondRoughnessWeight*/            %s,\n\
				/*SecondRoughnessAsSimpleClearCoat*/ %s,\n\
				/*ClearCoatUseSecondNormal*/         %s,\n\
				/*ClearCoatBottomNormal*/            %s,\n\
				/*FuzzAmount*/                       %s,\n\
				/*FuzzColor*/                        %s,\n\
				/*FuzzRoughness*/                    %s,\n\
				/*GlintValue*/                       %s,\n\
				/*GlintUV*/                          %s,\n\
				/*SpecularProfileId*/                %s,\n\
				/*Thickness*/                        %s,\n\
				/*IsThin*/                           %s,\n\
				/*IsAtBottom*/                       %s,\n\
				/*LocalBasisIndex*/                  %s,\n\
				Parameters.%s.Types)\n\
				 /* Normal = %s ; Tangent = %s ; Thickness = %s */, %u, %u, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *SubstrateGetCastParameterCode(Normal, MCT_Float3), *SubstrateGetCastParameterCode(DiffuseAlbedo, MCT_Float3), *SubstrateGetCastParameterCode(F0, MCT_Float3), *SubstrateGetCastParameterCode(F90, MCT_Float3), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(Anisotropy, MCT_Float), *SubstrateGetCastParameterCode(SSSProfileId, MCT_Float), *SubstrateGetCastParameterCode(SSSMFP, MCT_Float3), *SubstrateGetCastParameterCode(SSSMFPScale, MCT_Float), *SubstrateGetCastParameterCode(SSSPhaseAniso, MCT_Float), *SubstrateGetCastParameterCode(SSSType, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(SecondRoughness, MCT_Float), *SubstrateGetCastParameterCode(SecondRoughnessWeight, MCT_Float), *SubstrateGetCastParameterCode(SecondRoughnessAsSimpleClearCoat, MCT_Float), *SubstrateGetCastParameterCode(ClearCoatUseSecondNormal,MCT_Float), *SubstrateGetCastParameterCode(ClearCoatBottomNormal, MCT_Float3), *SubstrateGetCastParameterCode(FuzzAmount, MCT_Float), *SubstrateGetCastParameterCode(FuzzColor, MCT_Float3), *SubstrateGetCastParameterCode(FuzzRoughness, MCT_Float1), *SubstrateGetCastParameterCode(GlintValue, MCT_Float), *SubstrateGetCastParameterCodeWithDeriv(GlintUV, MCT_Float2), *SubstrateGetCastParameterCode(SpecularProfileId, MCT_Float), *SubstrateGetCastParameterCode(Thickness, MCT_Float), bIsThinSurface ? TEXT("true") : TEXT("false"), bIsAtTheBottomOfTopology ? TEXT("true") : TEXT("false"), *SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *NormalCode, *TangentCode, *ThicknessCode, PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0 )
13059 Возвращает AddCodeChunk( MCT_Substrate, TEXT("GetSubstrateSlabBSDF(Parameters.SubstratePixelFootprint,\n\
			/*Normal*/                           %s,\n\
			/*DiffuseAlbedo*/                    %s,\n\
			/*F0*/                               %s,\n\
			/*F90*/                              %s,\n\
			/*Roughness*/                        %s,\n\
			/*Anisotropy*/                       %s,\n\
			/*SSSProfileId*/                     ExtractSubsurfaceProfileInt(%s),\n\
			/*bSupportDefaultSSSProfile*/		 false,\n\
			/*SSSMFP*/                           %s,\n\
			/*SSSMFPScale*/                      %s,\n\
			/*SSSPhaseAniso*/                    %s,\n\
			/*SSSType*/                          %s,\n\
			/*EmissiveColor*/                    %s,\n\
			/*SecondRoughness*/                  %s,\n\
			/*SecondRoughnessWeight*/            %s,\n\
			/*SecondRoughnessAsSimpleClearCoat*/ %s,\n\
			/*ClearCoatUseSecondNormal*/         %s,\n\
			/*ClearCoatBottomNormal*/            %s,\n\
			/*FuzzAmount*/                       %s,\n\
			/*FuzzColor*/                        %s,\n\
			/*FuzzRoughness*/                    %s,\n\
			/*GlintValue*/                       %s,\n\
			/*GlintUV*/                          %s,\n\
			/*SpecularProfileId*/                %s,\n\
			/*Thickness*/                        %s,\n\
			/*IsThin*/                           %s,\n\
			/*IsAtBottom*/                       %s,\n\
			/*LocalBasisIndex*/                  %s,\n\
			Parameters.%s.Types) /* Normal = %s ; Tangent = %s ; Thickness = %s */"), *SubstrateGetCastParameterCode(Normal, MCT_Float3), *SubstrateGetCastParameterCode(DiffuseAlbedo, MCT_Float3), *SubstrateGetCastParameterCode(F0, MCT_Float3), *SubstrateGetCastParameterCode(F90, MCT_Float3), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(Anisotropy, MCT_Float), *SubstrateGetCastParameterCode(SSSProfileId, MCT_Float), *SubstrateGetCastParameterCode(SSSMFP, MCT_Float3), *SubstrateGetCastParameterCode(SSSMFPScale, MCT_Float), *SubstrateGetCastParameterCode(SSSPhaseAniso, MCT_Float), *SubstrateGetCastParameterCode(SSSType, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(SecondRoughness, MCT_Float), *SubstrateGetCastParameterCode(SecondRoughnessWeight, MCT_Float), *SubstrateGetCastParameterCode(SecondRoughnessAsSimpleClearCoat, MCT_Float), *SubstrateGetCastParameterCode(Constant(0.0f), MCT_Float), *SubstrateGetCastParameterCode(Constant3(0.0f, 0.0f, 0.0f), MCT_Float3), *SubstrateGetCastParameterCode(FuzzAmount, MCT_Float), *SubstrateGetCastParameterCode(FuzzColor, MCT_Float3), *SubstrateGetCastParameterCode(FuzzRoughness, MCT_Float1), *SubstrateGetCastParameterCode(GlintValue, MCT_Float), *SubstrateGetCastParameterCodeWithDeriv(GlintUV, MCT_Float2), *SubstrateGetCastParameterCode(SpecularProfileId, MCT_Float), *SubstrateGetCastParameterCode(Thickness, MCT_Float), bIsThinSurface ? TEXT("true") : TEXT("false"), bIsAtTheBottomOfTopology ? TEXT("true") : TEXT("false"), *SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *NormalCode, *TangentCode, *ThicknessCode )
```

<a id="sym-1333208"></a>

## FHLSLMaterialTranslator::SubstrateConversionFromLegacy

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13124 · function

```
int32 FHLSLMaterialTranslator::SubstrateConversionFromLegacy(bool bHasDynamicShadingModels,int32 BaseColor,int32 Specular,int32 Metallic,int32 Roughness,int32 Anisotropy,int32 SubSurfaceColor,int32 SubSurfaceProfileId,int32 ClearCoat,int32 ClearCoatRoughness,int32 EmissiveColor,int32 Opacity,int32 ThinTranslucentTransmittanceColor,int32 ThinTranslucentSurfaceCoverage,int32 WaterScatteringCoefficients,int32 WaterAbsorptionCoefficients,int32 WaterPhaseG,int32 ColorScaleBehindWater,int32 InShadingModel,int32 Normal,int32 Tangent,const FString & SharedLocalBasisIndexMacro,int32 ClearCoat_Normal,int32 ClearCoat_Tangent,const FString & ClearCoat_SharedLocalBasisIndexMacro,int32 CustomTangent_Tangent,FSubstrateOperator * PromoteToOperator)
```

AST с фрагментами · строки 13124–13321

```
13141 Если (Normal == INDEX_NONE)
13143   Вызывает Errorf(TEXT("SubstrateConversionFromLegacy requires a valid normal input in Material %s (asset: %s).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
13144   Возвращает INDEX_NONE
13146 Если (ClearCoat_Normal == INDEX_NONE)
13148   Вызывает Errorf(TEXT("SubstrateConversionFromLegacy requires a valid clear coat normal input in Material %s (asset: %s).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
13149   Возвращает INDEX_NONE
13151 Объявляет — const FString NormalCode = GetParameterCode(Normal);
13152 Объявляет — const FString TangentCode = Tangent != INDEX_NONE ? *GetParameterCode(Tangent) : TEXT("NONE");
13153 Объявляет — const int32 RawTangent = Tangent != INDEX_NONE ? Tangent : Normal;
13155 Объявляет — const FString ClearCoat_NormalCode = GetParameterCode(ClearCoat_Normal);
13156 Объявляет — const FString ClearCoat_TangentCode = Tangent != INDEX_NONE ? *GetParameterCode(ClearCoat_Tangent) : TEXT("NONE");
13158 Объявляет — UMaterial* BaseMaterial = Material->GetMaterialInterface()->GetBaseMaterial();
13160 Объявляет — UMaterialInterface* BaseMaterialInterface = static_cast<UMaterialInterface*>(BaseMaterial);
13161 Объявляет — UMaterialInterface* MaterialInterface = Material->GetMaterialInterface();
13162 Если (BaseMaterial && (BaseMaterialInterface != MaterialInterface))
13164   Объявляет — FMaterialShadingModelField BaseMaterialShadingModels = BaseMaterial->GetShadingModels();
13165   Объявляет — FMaterialShadingModelField MaterialShadingModels = Material->GetShadingModels();
13169   Если (MaterialShadingModels.IsValid() && MaterialShadingModels.CountShadingModels()==1 && MaterialShadingModels != BaseMaterialShadingModels)
13171     Записывает в bHasDynamicShadingModels значение false
13172     Записывает в InShadingModel значение ShadingModel(MaterialShadingModels.GetFirstShadingModel())
13176 Если (InShadingModel == INDEX_NONE)
13178   Вызывает Errorf(TEXT("SubstrateConversionFromLegacy requires a valid shading model input in Material %s (asset: %s).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
13179   Возвращает INDEX_NONE
13182 Если (PromoteToOperator)
13184   Если (PromoteToOperator->Index == INDEX_NONE || PromoteToOperator->BSDFIndex == INDEX_NONE)
13186     Вызывает Errorf(TEXT("Invalid SubstrateSlabBSDF operator and BSDF indices during promotion in Material %s (asset: %s).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
13187     Возвращает INDEX_NONE
13190   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(SubstrateConvertLegacyMaterial%s(Parameters.SubstratePixelFootprint,\n\
				/*BaseColor*/                         %s,\n\
				/*Specular*/                          %s,\n\
				/*Metallic*/                          %s,\n\
				/*Roughness*/                         %s,\n\
				/*Anisotropy*/                        %s,\n\
				/*SubSurfaceColor*/                   %s,\n\
				/*SubSurfaceProfileId*/               ExtractSubsurfaceProfileInt(%s),\n\
				/*ClearCoat*/                         %s,\n\
				/*ClearCoatRoughness*/                %s,\n\
				/*EmissiveColor*/                     %s,\n\
				/*Opacity*/                           %s,\n\
				/*ThinTranslucentTransmittanceColor*/ %s,\n\
				/*ThinTranslucentSurfaceCoverage*/    %s,\n\
				/*WaterScatteringCoefficients*/       %s,\n\
				/*WaterAbsorptionCoefficients*/       %s,\n\
				/*WaterPhaseG*/                       %s,\n\
				/*ColorScaleBehindWater*/             %s,\n\
				/*InShadingModel*/                    %s,\n\
				/*Normal*/                            %s,\n\
				/*Tangent*/                           %s,\n\
				/*ClearCoat_Normal*/                  %s,\n\
				/*CustomTangent_Tangent*/             %s,\n\
				/*LocalBasisIndex*/                   %s,\n\
				/*ClearCoat_SharedLocalBasisIndex*/   %s,\n\
				Parameters.%s.Types)\n\
				/* Normal = %s ; Tangent = %s ; ClearCoat_Normal = %s ; ClearCoat_Tangent = %s */, %u, %u, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), bHasDynamicShadingModels ? TEXT("Dynamic") : TEXT("Static"), *SubstrateGetCastParameterCode(BaseColor, MCT_Float3), *SubstrateGetCastParameterCode(Specular, MCT_Float), *SubstrateGetCastParameterCode(Metallic, MCT_Float), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(Anisotropy, MCT_Float), *SubstrateGetCastParameterCode(SubSurfaceColor, MCT_Float3), *SubstrateGetCastParameterCode(SubSurfaceProfileId, MCT_Float), *SubstrateGetCastParameterCode(ClearCoat, MCT_Float), *SubstrateGetCastParameterCode(ClearCoatRoughness, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(Opacity, MCT_Float), *SubstrateGetCastParameterCode(ThinTranslucentTransmittanceColor, MCT_Float3), *SubstrateGetCastParameterCode(ThinTranslucentSurfaceCoverage, MCT_Float1), *SubstrateGetCastParameterCode(WaterScatteringCoefficients, MCT_Float3), *SubstrateGetCastParameterCode(WaterAbsorptionCoefficients, MCT_Float3), *SubstrateGetCastParameterCode(WaterPhaseG, MCT_Float), *SubstrateGetCastParameterCode(ColorScaleBehindWater, MCT_Float3), *GetParameterCode(InShadingModel), // Raw access to Normal/Tangent/ClearCoatNormal/CustomTangent for conversion purpose *SubstrateGetCastParameterCode(Normal, MCT_Float3), *SubstrateGetCastParameterCode(RawTangent, MCT_Float3), *SubstrateGetCastParameterCode(ClearCoat_Normal, MCT_Float3), *SubstrateGetCastParameterCode(CustomTangent_Tangent, MCT_Float3), *SharedLocalBasisIndexMacro, *ClearCoat_SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), // Regular normal basis *NormalCode, *TangentCode, // Clear coat bottom layer normal basis *ClearCoat_NormalCode, *ClearCoat_TangentCode, PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0 )
13259 Возвращает AddCodeChunk( MCT_Substrate, TEXT("SubstrateConvertLegacyMaterial%s(Parameters.SubstratePixelFootprint,\n\
			/*BaseColor*/                         %s,\n\
			/*Specular*/                          %s,\n\
			/*Metallic*/                          %s,\n\
			/*Roughness*/                         %s,\n\
			/*Anisotropy*/                        %s,\n\
			/*SubSurfaceColor*/                   %s,\n\
			/*SubSurfaceProfileId*/               ExtractSubsurfaceProfileInt(%s),\n\
			/*ClearCoat*/                         %s,\n\
			/*ClearCoatRoughness*/                %s,\n\
			/*EmissiveColor*/                     %s,\n\
			/*Opacity*/                           %s,\n\
			/*ThinTranslucentTransmittanceColor*/ %s,\n\
			/*ThinTranslucentSurfaceCoverage*/    %s,\n\
			/*WaterScatteringCoefficients*/       %s,\n\
			/*WaterAbsorptionCoefficients*/       %s,\n\
			/*WaterPhaseG*/                       %s,\n\
			/*ColorScaleBehindWater*/             %s,\n\
			/*InShadingModel*/                    %s,\n\
			/*Normal*/                            %s,\n\
			/*Tangent*/                           %s,\n\
			/*ClearCoat_Normal*/                  %s,\n\
			/*CustomTangent_Tangent*/             %s,\n\
			/*LocalBasisIndex*/                   %s,\n\
			/*ClearCoat_SharedLocalBasisIndex*/   %s,\n\
			Parameters.%s.Types)\n\
			/* Normal = %s ; Tangent = %s ; ClearCoat_Normal = %s ; ClearCoat_Tangent = %s */"), bHasDynamicShadingModels ? TEXT("Dynamic") : TEXT("Static"), *SubstrateGetCastParameterCode(BaseColor, MCT_Float3), *SubstrateGetCastParameterCode(Specular, MCT_Float), *SubstrateGetCastParameterCode(Metallic, MCT_Float), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(Anisotropy, MCT_Float), *SubstrateGetCastParameterCode(SubSurfaceColor, MCT_Float3), *SubstrateGetCastParameterCode(SubSurfaceProfileId, MCT_Float), *SubstrateGetCastParameterCode(ClearCoat, MCT_Float), *SubstrateGetCastParameterCode(ClearCoatRoughness, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(Opacity, MCT_Float), *SubstrateGetCastParameterCode(ThinTranslucentTransmittanceColor, MCT_Float3), *SubstrateGetCastParameterCode(ThinTranslucentSurfaceCoverage, MCT_Float1), *SubstrateGetCastParameterCode(WaterScatteringCoefficients, MCT_Float3), *SubstrateGetCastParameterCode(WaterAbsorptionCoefficients, MCT_Float3), *SubstrateGetCastParameterCode(WaterPhaseG, MCT_Float), *SubstrateGetCastParameterCode(ColorScaleBehindWater, MCT_Float3), *GetParameterCode(InShadingModel), // Raw access to Normal/Tangent/ClearCoatNormal/CustomTangent for conversion purpose *SubstrateGetCastParameterCode(Normal, MCT_Float3), *SubstrateGetCastParameterCode(RawTangent, MCT_Float3), *SubstrateGetCastParameterCode(ClearCoat_Normal, MCT_Float3), *SubstrateGetCastParameterCode(CustomTangent_Tangent, MCT_Float3), *SharedLocalBasisIndexMacro, *ClearCoat_SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), // Regular normal basis *NormalCode, *TangentCode, // Clear coat bottom layer normal basis *ClearCoat_NormalCode, *ClearCoat_TangentCode )
```

<a id="sym-1333209"></a>

## FHLSLMaterialTranslator::SubstrateVolumetricFogCloudBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13323 · function

```
int32 FHLSLMaterialTranslator::SubstrateVolumetricFogCloudBSDF(int32 Albedo,int32 Extinction,int32 EmissiveColor,int32 AmbientOcclusion,bool bEmissiveOnly)
```

AST · строки 13323–13360

```
13328 Объявляет — UMaterial* BaseMaterial = Material->GetMaterialInterface()->GetBaseMaterial();
13330 Объявляет — UMaterialInterface* BaseMaterialInterface = static_cast<UMaterialInterface*>(BaseMaterial);
13331 Объявляет — UMaterialInterface* MaterialInterface = Material->GetMaterialInterface();
13332 Если (BaseMaterial && (BaseMaterialInterface != MaterialInterface))
13334   Объявляет — FMaterialShadingModelField BaseMaterialShadingModels = BaseMaterial->GetShadingModels();
13335   Объявляет — FMaterialShadingModelField MaterialShadingModels = Material->GetShadingModels();
13339   Если (MaterialShadingModels.IsValid() && MaterialShadingModels.CountShadingModels() == 1 && MaterialShadingModels != BaseMaterialShadingModels)
13342     Записывает в bEmissiveOnly значение MaterialShadingModels.GetFirstShadingModel() == MSM_Unlit ? true : false
13347 Если (bEmissiveOnly)
13349   Записывает в Albedo значение Extinction = Constant3(0.0f, 0.0f, 0.0f)
13350   Записывает в AmbientOcclusion значение Constant(1.0f)
13353 Возвращает AddCodeChunk( MCT_Substrate, TEXT("GetSubstrateVolumeFogCloudBSDF(%s, %s, %s, %s)"), *SubstrateGetCastParameterCode(Albedo, MCT_Float3), *SubstrateGetCastParameterCode(Extinction, MCT_Float3), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(AmbientOcclusion, MCT_Float) )
```

<a id="sym-1333210"></a>

## FHLSLMaterialTranslator::SubstrateUnlitBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13362 · function

```
int32 FHLSLMaterialTranslator::SubstrateUnlitBSDF(int32 EmissiveColor,int32 TransmittanceColor,int32 Normal,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13362–13388

```
13364 Объявляет — const FString EmissiveColorCode = SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3);
13365 Объявляет — const FString TransmittanceColorCode = SubstrateGetCastParameterCode(TransmittanceColor, MCT_Float3);
13366 Объявляет — const FString NormalCode = SubstrateGetCastParameterCode(Normal, MCT_Float3);
13368 Если (PromoteToOperator)
13370   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(GetSubstrateUnlitBSDF(%s, %s, %s), %u, %u, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *EmissiveColorCode, *TransmittanceColorCode, *NormalCode, PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0)
13382 Возвращает AddCodeChunk( MCT_Substrate, TEXT("GetSubstrateUnlitBSDF(%s, %s, %s)"), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(TransmittanceColor, MCT_Float3), *SubstrateGetCastParameterCode(Normal, MCT_Float3) )
```

<a id="sym-1333211"></a>

## FHLSLMaterialTranslator::SubstrateUIBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13390 · function

```
int32 FHLSLMaterialTranslator::SubstrateUIBSDF(int32 EmissiveColor,int32 Opacity,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13390–13410

```
13392 Если (PromoteToOperator)
13394   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(SubstrateCreateUIMaterial(%s, %s), %u, %u, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(Opacity, MCT_Float1), PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0)
13405 Возвращает AddCodeChunk( MCT_Substrate, TEXT("SubstrateCreateUIMaterial(%s, %s)"), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(Opacity, MCT_Float1) )
```

<a id="sym-1333212"></a>

## FHLSLMaterialTranslator::SubstrateHairBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13412 · function

```
int32 FHLSLMaterialTranslator::SubstrateHairBSDF(int32 BaseColor,int32 Scatter,int32 Specular,int32 Roughness,int32 Backlit,int32 EmissiveColor,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13412–13444

```
13414 Если (PromoteToOperator)
13416   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(GetSubstrateHairBSDF(%s, %s, %s, %s, %s, %s, false/*bComplexTransmittance*/, %s), %u, %u, %u, %u) /* Tangent:%s */"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *SubstrateGetCastParameterCode(BaseColor, MCT_Float3), *SubstrateGetCastParameterCode(Scatter, MCT_Float), *SubstrateGetCastParameterCode(Specular, MCT_Float), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(Backlit, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SharedLocalBasisIndexMacro, PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0, *GetParameterCode(Tangent) )
13434 Возвращает AddCodeChunk( MCT_Substrate, TEXT("GetSubstrateHairBSDF(%s, %s, %s, %s, %s, %s, false/*bComplexTransmittance*/, %s)"), *SubstrateGetCastParameterCode(BaseColor, MCT_Float3), *SubstrateGetCastParameterCode(Scatter, MCT_Float), *SubstrateGetCastParameterCode(Specular, MCT_Float), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(Backlit, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SharedLocalBasisIndexMacro )
```

<a id="sym-1333213"></a>

## FHLSLMaterialTranslator::SubstrateEyeBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13446 · function

```
int32 FHLSLMaterialTranslator::SubstrateEyeBSDF(int32 DiffuseAlbedo,int32 Roughness,int32 IrisMask,int32 IrisDistance,int32 IrisNormal,int32 IrisPlaneNormal,int32 SSSProfileId,int32 EmissiveColor,int32 CorneaNormal,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13446–13483

```
13448 Если (PromoteToOperator)
13450   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(GetSubstrateEyeBSDF(%s, %s, %s, %s, %s, %s, ExtractSubsurfaceProfileInt(%s), %s, %s), %u, %u, %u, %u) /* Cornea:%s Iris:%s */"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *SubstrateGetCastParameterCode(DiffuseAlbedo, MCT_Float3), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(IrisMask, MCT_Float), *SubstrateGetCastParameterCode(IrisDistance, MCT_Float), *SubstrateGetCastParameterCode(IrisNormal, MCT_Float3), *SubstrateGetCastParameterCode(IrisPlaneNormal, MCT_Float3), *SubstrateGetCastParameterCode(SSSProfileId, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SharedLocalBasisIndexMacro, PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0, *GetParameterCode(CorneaNormal), *GetParameterCode(IrisNormal) )
13471 Возвращает AddCodeChunk( MCT_Substrate, TEXT("GetSubstrateEyeBSDF(%s, %s, %s, %s, %s, %s, ExtractSubsurfaceProfileInt(%s), %s, %s)"), *SubstrateGetCastParameterCode(DiffuseAlbedo, MCT_Float3), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(IrisMask, MCT_Float), *SubstrateGetCastParameterCode(IrisDistance, MCT_Float), *SubstrateGetCastParameterCode(IrisNormal, MCT_Float3), *SubstrateGetCastParameterCode(IrisPlaneNormal, MCT_Float3), *SubstrateGetCastParameterCode(SSSProfileId, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SharedLocalBasisIndexMacro )
```

<a id="sym-1333214"></a>

## FHLSLMaterialTranslator::SubstrateSingleLayerWaterBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13485 · function

```
int32 FHLSLMaterialTranslator::SubstrateSingleLayerWaterBSDF(int32 BaseColor,int32 Metallic,int32 Specular,int32 Roughness,int32 EmissiveColor,int32 TopMaterialOpacity,int32 WaterAlbedo,int32 WaterExtinction,int32 WaterPhaseG,int32 ColorScaleBehindWater,int32 Normal,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13485–13510

```
13490 Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(GetSubstrateSingleLayerWaterBSDF(%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s), %u, %u, %u, %u) /* Normal:%s */"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *SubstrateGetCastParameterCode(BaseColor, MCT_Float3), *SubstrateGetCastParameterCode(Metallic, MCT_Float), *SubstrateGetCastParameterCode(Specular, MCT_Float), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(TopMaterialOpacity, MCT_Float), *SubstrateGetCastParameterCode(WaterAlbedo, MCT_Float3), *SubstrateGetCastParameterCode(WaterExtinction, MCT_Float3), *SubstrateGetCastParameterCode(WaterPhaseG, MCT_Float), *SubstrateGetCastParameterCode(ColorScaleBehindWater, MCT_Float3), *SharedLocalBasisIndexMacro, PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0, *GetParameterCode(Normal) )
```

<a id="sym-1333215"></a>

## FHLSLMaterialTranslator::SubstrateToonBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13512 · function

```
int32 FHLSLMaterialTranslator::SubstrateToonBSDF(int32 ToonProfileId,int32 BaseColor,int32 Metallic,int32 Specular,int32 Roughness,int32 EmissiveColor,int32 Normal,int32 PatternUVs,int32 Anisotropy,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13512–13564

```
13520 Если (ToonProfileId <= INDEX_NONE)
13522   Вызывает Errorf(TEXT("Substrate error: invalid Toon profile specified (asset: %s [%s]: ).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
13523   Возвращает INDEX_NONE
13526 Если (PromoteToOperator)
13528   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(GetSubstrateToonBSDF(%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, Parameters.%s.Types), %u, %u, %u, %u) /* Normal:%s */"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *SubstrateGetCastParameterCode(ToonProfileId, MCT_Float), *SubstrateGetCastParameterCode(BaseColor, MCT_Float3), *SubstrateGetCastParameterCode(Metallic, MCT_Float), *SubstrateGetCastParameterCode(Specular, MCT_Float), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(PatternUVs, MCT_Float2), *SubstrateGetCastParameterCode(Anisotropy, MCT_Float), *SubstrateGetCastParameterCode(Tangent, MCT_Float3), *SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0, *GetParameterCode(Normal) )
13550 Возвращает AddCodeChunk( MCT_Substrate, TEXT("GetSubstrateToonBSDF(%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, Parameters.%s.Types)"), *SubstrateGetCastParameterCode(ToonProfileId, MCT_Float), *SubstrateGetCastParameterCode(BaseColor, MCT_Float3), *SubstrateGetCastParameterCode(Metallic, MCT_Float), *SubstrateGetCastParameterCode(Specular, MCT_Float), *SubstrateGetCastParameterCode(Roughness, MCT_Float), *SubstrateGetCastParameterCode(EmissiveColor, MCT_Float3), *SubstrateGetCastParameterCode(PatternUVs, MCT_Float2), *SubstrateGetCastParameterCode(Anisotropy, MCT_Float), *SubstrateGetCastParameterCode(Tangent, MCT_Float3), *SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext) )
```

<a id="sym-1333216"></a>

## FHLSLMaterialTranslator::SubstrateHorizontalMixing

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13566 · function

```
int32 FHLSLMaterialTranslator::SubstrateHorizontalMixing(int32 Background,int32 Foreground,int32 Mix,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

AST · строки 13566–13581

```
13568 Если (Foreground == INDEX_NONE || Background == INDEX_NONE || Mix == INDEX_NONE)
13570   Возвращает INDEX_NONE
13572 Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.SubstrateHorizontalMixing(%s, %s, %s, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(Background), *GetParameterCode(Foreground), *GetParameterCode(Mix), OperatorIndex, MaxDistanceFromLeaves )
```

<a id="sym-1333217"></a>

## FHLSLMaterialTranslator::SubstrateHorizontalMixingParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13583 · function

```
int32 FHLSLMaterialTranslator::SubstrateHorizontalMixingParameterBlending(int32 Background,int32 Foreground,int32 HorizontalMixCodeChunk,int32 NormalMixCodeChunk,const FString & SharedLocalBasisIndexMacro,int32 BackgroundBSDFNormalCodeChunk,int32 ForegroundBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13583–13633

```
13586 Если (Foreground == INDEX_NONE || Background == INDEX_NONE || HorizontalMixCodeChunk == INDEX_NONE || NormalMixCodeChunk == INDEX_NONE)
13588   Возвращает INDEX_NONE
13591 Объявляет — const int32 CameraVectorCode = CameraVector();
13592 Если (CameraVectorCode == INDEX_NONE)
13594   Возвращает INDEX_NONE
13597 Объявляет — const int32 BackgroundNoV = Saturate(Dot(BackgroundBSDFNormalCodeChunk, CameraVectorCode));
13598 Объявляет — const int32 ForegroundNoV = Saturate(Dot(ForegroundBSDFNormalCodeChunk, CameraVectorCode));
13600 Если (PromoteToOperator)
13602   Вызывает check(PromoteToOperator->Index != INDEX_NONE)
13603   Вызывает check(PromoteToOperator->BSDFIndex != INDEX_NONE)
13604   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(SubstrateHorizontalMixingParameterBlending(%s, %s, %s, %s, %s, Parameters.%s.Types, %s, %s), %u, %u, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(Background), *GetParameterCode(Foreground), *GetParameterCode(HorizontalMixCodeChunk), *GetParameterCode(NormalMixCodeChunk), *SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(BackgroundNoV), *GetParameterCode(ForegroundNoV), PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0 )
13622 Возвращает AddCodeChunk( MCT_Substrate, TEXT("SubstrateHorizontalMixingParameterBlending(%s, %s, %s, %s, %s, Parameters.%s.Types, %s, %s)"), *GetParameterCode(Background), *GetParameterCode(Foreground), *GetParameterCode(HorizontalMixCodeChunk), *GetParameterCode(NormalMixCodeChunk), *SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(BackgroundNoV), *GetParameterCode(ForegroundNoV) )
```

<a id="sym-1333218"></a>

## FHLSLMaterialTranslator::SubstrateVerticalLayering

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13635 · function

```
int32 FHLSLMaterialTranslator::SubstrateVerticalLayering(int32 Top,int32 Base,int32 Thickness,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

AST · строки 13635–13651

```
13637 Если (Top == INDEX_NONE || Base == INDEX_NONE)
13639   Возвращает INDEX_NONE
13641 Объявляет — const FString ThicknessCode = Thickness != INDEX_NONE ? GetParameterCode(Thickness) : TEXT("NONE");
13641 Операция — ;
13642 Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.SubstrateVerticalLayering(%s, %s, %u, %u) /* Thickness = %s */"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(Top), *GetParameterCode(Base), OperatorIndex, MaxDistanceFromLeaves, *ThicknessCode )
```

<a id="sym-1333219"></a>

## FHLSLMaterialTranslator::SubstrateVerticalLayeringParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13653 · function

```
int32 FHLSLMaterialTranslator::SubstrateVerticalLayeringParameterBlending(int32 Top,int32 Base,int32 Thickness,const FString & SharedLocalBasisIndexMacro,int32 TopBSDFNormalCodeChunk,int32 BaseBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13653–13700

```
13655 Если (Top == INDEX_NONE || Base == INDEX_NONE)
13657   Возвращает INDEX_NONE
13660 Объявляет — const FString ThicknessCode = Thickness != INDEX_NONE ? GetParameterCode(Thickness) : TEXT("NONE");
13662 Объявляет — const int32 CameraVectorCode = CameraVector();
13663 Если (CameraVectorCode == INDEX_NONE)
13665   Возвращает INDEX_NONE
13668 Объявляет — const int32 TopNoV = Saturate(Dot(TopBSDFNormalCodeChunk, CameraVectorCode));
13669 Объявляет — const int32 BaseNoV = Saturate(Dot(BaseBSDFNormalCodeChunk, CameraVectorCode));
13671 Если (PromoteToOperator)
13673   Вызывает check(PromoteToOperator->Index != INDEX_NONE)
13674   Вызывает check(PromoteToOperator->BSDFIndex != INDEX_NONE)
13675   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(SubstrateVerticalLayeringParameterBlending(%s, %s, %s, %s, %s), %u, %u, %u, %u) /* Thickness = %s */"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(Top), *GetParameterCode(Base), *SharedLocalBasisIndexMacro, *GetParameterCode(TopNoV), *GetParameterCode(BaseNoV), PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0, *ThicknessCode )
13691 Возвращает AddCodeChunk( MCT_Substrate, TEXT("SubstrateVerticalLayeringParameterBlending(%s, %s, %s, %s, %s) /* Thickness = %s */"), *GetParameterCode(Top), *GetParameterCode(Base), *SharedLocalBasisIndexMacro, *GetParameterCode(TopNoV), *GetParameterCode(BaseNoV), *ThicknessCode )
```

<a id="sym-1333220"></a>

## FHLSLMaterialTranslator::SubstrateAdd

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13702 · function

```
int32 FHLSLMaterialTranslator::SubstrateAdd(int32 A,int32 B,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

AST · строки 13702–13716

```
13704 Если (A == INDEX_NONE || B == INDEX_NONE)
13706   Возвращает INDEX_NONE
13708 Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.SubstrateAdd(%s, %s, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(A), *GetParameterCode(B), OperatorIndex, MaxDistanceFromLeaves )
```

<a id="sym-1333221"></a>

## FHLSLMaterialTranslator::SubstrateAddParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13718 · function

```
int32 FHLSLMaterialTranslator::SubstrateAddParameterBlending(int32 A,int32 B,int32 AMixWeight,const FString & SharedLocalBasisIndexMacro,int32 ABSDFNormalCodeChunk,int32 BBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13718–13763

```
13720 Если (A == INDEX_NONE || B == INDEX_NONE)
13722   Возвращает INDEX_NONE
13725 Объявляет — const int32 CameraVectorCode = CameraVector();
13726 Если (CameraVectorCode == INDEX_NONE)
13728   Возвращает INDEX_NONE
13731 Объявляет — const int32 ANoV = Saturate(Dot(ABSDFNormalCodeChunk, CameraVectorCode));
13732 Объявляет — const int32 BNoV = Saturate(Dot(BBSDFNormalCodeChunk, CameraVectorCode));
13734 Если (PromoteToOperator)
13736   Вызывает check(PromoteToOperator->Index != INDEX_NONE)
13737   Вызывает check(PromoteToOperator->BSDFIndex != INDEX_NONE)
13738   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(SubstrateAddParameterBlending(%s, %s, %s, %s, %s, %s), %u, %u, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(A), *GetParameterCode(B), *GetParameterCode(AMixWeight), *SharedLocalBasisIndexMacro, *GetParameterCode(ANoV), *GetParameterCode(BNoV), PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0 )
13754 Возвращает AddCodeChunk( MCT_Substrate, TEXT("SubstrateAddParameterBlending(%s, %s, %s, %s, %s, %s)"), *GetParameterCode(A), *GetParameterCode(B), *GetParameterCode(AMixWeight), *SharedLocalBasisIndexMacro, *GetParameterCode(ANoV), *GetParameterCode(BNoV) )
```

<a id="sym-1333222"></a>

## FHLSLMaterialTranslator::SubstrateWeight

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13765 · function

```
int32 FHLSLMaterialTranslator::SubstrateWeight(int32 A,int32 Weight,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

AST · строки 13765–13779

```
13767 Если (A == INDEX_NONE || Weight == INDEX_NONE)
13769   Возвращает INDEX_NONE
13771 Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.SubstrateWeight(%s, %s, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(A), *GetParameterCode(Weight), OperatorIndex, MaxDistanceFromLeaves )
```

<a id="sym-1333223"></a>

## FHLSLMaterialTranslator::SubstrateWeightParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13781 · function

```
int32 FHLSLMaterialTranslator::SubstrateWeightParameterBlending(int32 A,int32 Weight,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13781–13809

```
13783 Если (A == INDEX_NONE || Weight == INDEX_NONE)
13785   Возвращает INDEX_NONE
13788 Если (PromoteToOperator)
13790   Вызывает check(PromoteToOperator->Index != INDEX_NONE)
13791   Вызывает check(PromoteToOperator->BSDFIndex != INDEX_NONE)
13792   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(SubstrateWeightParameterBlending(%s, %s), %u, %u, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(A), *GetParameterCode(Weight), PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0 )
13804 Возвращает AddCodeChunk( MCT_Substrate, TEXT("SubstrateWeightParameterBlending(%s, %s)"), *GetParameterCode(A), *GetParameterCode(Weight) )
```

<a id="sym-1333224"></a>

## FHLSLMaterialTranslator::SubstrateSelectParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13811 · function

```
int32 FHLSLMaterialTranslator::SubstrateSelectParameterBlending(int32 A,int32 B,int32 SelectValue,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

AST · строки 13811–13845

```
13813 Если (A == INDEX_NONE || B == INDEX_NONE || SelectValue == INDEX_NONE)
13815   Возвращает INDEX_NONE
13818 Если (PromoteToOperator)
13820   Вызывает check(PromoteToOperator->Index != INDEX_NONE)
13821   Вызывает check(PromoteToOperator->BSDFIndex != INDEX_NONE)
13822   Возвращает AddCodeChunk( MCT_Substrate, TEXT("Parameters.%s.PromoteParameterBlendedBSDFToOperator(SubstrateSelectParameterBlending(%s, %s, %s, %s, Parameters.%s.Types), %u, %u, %u, %u)"), *Substrate::GetParametersSubstrateTreeName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), *GetParameterCode(A), *GetParameterCode(B), *GetParameterCode(SelectValue), *SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext), PromoteToOperator->Index, PromoteToOperator->BSDFIndex, PromoteToOperator->LayerDepth, PromoteToOperator->bIsBottom ? 1 : 0 )
13837 Возвращает AddCodeChunk( MCT_Substrate, TEXT("SubstrateSelectParameterBlending(%s, %s, %s, %s, Parameters.%s.Types)"), *GetParameterCode(A), *GetParameterCode(B), *GetParameterCode(SelectValue), *SharedLocalBasisIndexMacro, *Substrate::GetParametersSharedLocalBasesName(SubstrateTranslatorData.CurrentSubstrateCompilationContext) )
```

<a id="sym-1333225"></a>

## FHLSLMaterialTranslator::SubstrateTransmittanceToMFP

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13847 · function

```
int32 FHLSLMaterialTranslator::SubstrateTransmittanceToMFP(int32 TransmittanceColor,int32 DesiredThickness,int32 OutputIndex)
```

AST · строки 13847–13870

```
13849 Если (OutputIndex == INDEX_NONE)
13851   Возвращает INDEX_NONE
13854 Объявляет — const int32 DefaultThicknessCodechunk = AddInlinedCodeChunk(MCT_Float1, TEXT("%f"), SUBSTRATE_LAYER_DEFAULT_THICKNESS_CM);
13855 Выбор ветви — switch (OutputIndex)
13857   Ветка 0
13858     Возвращает AddCodeChunk(MCT_Float3, // For the math to be valid, input to TransmittanceToMeanFreePath must be in meter. // Then the output needs to be is converted to centimeters. TEXT("(TransmittanceToMeanFreePath(%s, %s * CENTIMETER_TO_METER) * METER_TO_CENTIMETER)"), *GetParameterCode(TransmittanceColor), *GetParameterCode(DesiredThickness == INDEX_NONE ? DefaultThicknessCodechunk : DesiredThickness))
13864   Ветка 1
13867     Возвращает DesiredThickness == INDEX_NONE ? DefaultThicknessCodechunk : DesiredThickness
13869 Возвращает INDEX_NONE
```

<a id="sym-1333226"></a>

## FHLSLMaterialTranslator::SubstrateMetalnessToDiffuseAlbedoF0

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13872 · function

```
int32 FHLSLMaterialTranslator::SubstrateMetalnessToDiffuseAlbedoF0(int32 BaseColor,int32 Specular,int32 Metallic,int32 OutputIndex)
```

AST · строки 13872–13894

```
13874 Если (OutputIndex == INDEX_NONE)
13876   Возвращает INDEX_NONE
13879 Выбор ветви — switch (OutputIndex)
13881   Ветка 0
13882     Возвращает AddCodeChunk(MCT_Float3, TEXT("ComputeDiffuseAlbedo(%s, saturate(%s))"), *GetParameterCode(BaseColor), *GetParameterCode(Metallic))
13886   Ветка 1
13887     Возвращает AddCodeChunk(MCT_Float3, TEXT("ComputeF0(%s, %s, saturate(%s))"), *GetParameterCode(Specular), *GetParameterCode(BaseColor), *GetParameterCode(Metallic))
13893 Возвращает INDEX_NONE
```

<a id="sym-1333227"></a>

## FHLSLMaterialTranslator::SubstrateHazinessToSecondaryRoughness

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13896 · function

```
int32 FHLSLMaterialTranslator::SubstrateHazinessToSecondaryRoughness(int32 BaseRoughness,int32 Haziness,int32 OutputIndex)
```

AST · строки 13896–13916

```
13898 Если (OutputIndex == INDEX_NONE)
13900   Возвращает INDEX_NONE
13903 Выбор ветви — switch (OutputIndex)
13905   Ветка 0
13906     Возвращает AddCodeChunk(MCT_Float1, TEXT("SubstrateComputeHazeRoughness(saturate(%s))"), *GetParameterCode(BaseRoughness))
13909   Ветка 1
13910     Возвращает AddCodeChunk(MCT_Float1, TEXT("SubstrateComputeHazeWeight(saturate(%s), saturate(%s))"), *GetParameterCode(BaseRoughness), *GetParameterCode(Haziness))
13915 Возвращает INDEX_NONE
```

<a id="sym-1333228"></a>

## FHLSLMaterialTranslator::SubstrateThinFilm

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13918 · function

```
int32 FHLSLMaterialTranslator::SubstrateThinFilm(int32 NormalCodeChunk,int32 SpecularColorCodeChunk,int32 EdgeSpecularColorCodeChunk,int32 ThicknessCodeChunk,int32 IORCodeChunk,int32 OutputIndex)
```

AST · строки 13918–13945

```
13920 Если (NormalCodeChunk == INDEX_NONE || SpecularColorCodeChunk == INDEX_NONE || EdgeSpecularColorCodeChunk == INDEX_NONE || ThicknessCodeChunk == INDEX_NONE || IORCodeChunk == INDEX_NONE)
13923   Вызывает Errorf(TEXT("Substrate error: one of SubstrateThinFilm node input is invalid (asset: %s).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
13924   Возвращает INDEX_NONE
13926 Если (OutputIndex < 0 || OutputIndex > 1)
13928   Вызывает Errorf(TEXT("Substrate error: SubstrateThinFilm output index is invalid (asset: %s).\r\n"), *Material->GetDebugName(), *Material->GetAssetPath().ToString())
13929   Возвращает INDEX_NONE
13931 Объявляет — const int32 CameraVectorCode = CameraVector();
13932 Если (CameraVectorCode == INDEX_NONE)
13934   Возвращает INDEX_NONE
13936 Возвращает AddCodeChunk( MCT_Float3, TEXT("SubstrateGetThinFilmF0F90(%s, %s, %s, %s, %s)%s"), *GetParameterCode(Dot(NormalCodeChunk, CameraVectorCode)), *GetParameterCode(SpecularColorCodeChunk), *GetParameterCode(EdgeSpecularColorCodeChunk), *GetParameterCode(ThicknessCodeChunk), *GetParameterCode(IORCodeChunk), OutputIndex == 0 ? TEXT(".F0") : TEXT(".F90") )
```

<a id="sym-1333229"></a>

## FHLSLMaterialTranslator::SubstrateCompilePreview

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13947 · function

```
int32 FHLSLMaterialTranslator::SubstrateCompilePreview(int32 SubstrateDataCodeChunk)
```

AST · строки 13947–13959

```
13949 Если (SubstrateDataCodeChunk == INDEX_NONE)
13951   Возвращает INDEX_NONE
13957 Объявляет — int32 PreviewCodeChunk = AddCodeChunk(MCT_Float3, TEXT("%s.PreviewColor"), *GetParameterCode(SubstrateDataCodeChunk));
13958 Возвращает PreviewCodeChunk
```

<a id="sym-1333230"></a>

## FHLSLMaterialTranslator::SubstrateSkipsOpacityEvaluation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13961 · function

```
bool FHLSLMaterialTranslator::SubstrateSkipsOpacityEvaluation()
```

AST · строки 13961–13971

```
13963 Возвращает !IsTranslucentBlendMode(*Material) && GetSubstrateMaterialExportType() == ESubstrateMaterialExport::SME_None // We never skip when exporting information && Material->GetShadingModels().CountShadingModels() == 1 && !Material->GetShadingModels().HasShadingModel(MSM_SingleLayerWater) && !Material->GetShadingModels().HasShadingModel(MSM_Subsurface) && !Material->GetShadingModels().HasShadingModel(MSM_SubsurfaceProfile) && !Material->GetShadingModels().HasShadingModel(MSM_TwoSidedFoliage) && !Material->GetShadingModels().HasShadingModel(MSM_PreintegratedSkin)
```

<a id="sym-1333231"></a>

## FHLSLMaterialTranslator::SubstrateTreeStackPush

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13973 · function

```
FGuid FHLSLMaterialTranslator::SubstrateTreeStackPush(UMaterialExpression * Expression,uint32 InputIndex)
```

Возвращает результат SubstrateTranslatorData.SubstrateTreeStackPush с аргументами Expression, InputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13973–13976

```
13975 Возвращает SubstrateTranslatorData.SubstrateTreeStackPush(Expression, InputIndex)
```

<a id="sym-1333232"></a>

## FHLSLMaterialTranslator::SubstrateTreeStackGetPathUniqueId

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13978 · function

```
FGuid FHLSLMaterialTranslator::SubstrateTreeStackGetPathUniqueId()
```

Возвращает результат SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13978–13981

```
13980 Возвращает SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId()
```

<a id="sym-1333233"></a>

## FHLSLMaterialTranslator::SubstrateTreeStackGetParentPathUniqueId

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13983 · function

```
FGuid FHLSLMaterialTranslator::SubstrateTreeStackGetParentPathUniqueId()
```

Возвращает результат SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13983–13986

```
13985 Возвращает SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId()
```

<a id="sym-1333234"></a>

## FHLSLMaterialTranslator::SubstrateTreeStackPop

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13988 · function

```
void FHLSLMaterialTranslator::SubstrateTreeStackPop()
```

Передаёт управление SubstrateTranslatorData.SubstrateTreeStackPop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13988–13991

```
13990 Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
```

<a id="sym-1333235"></a>

## FHLSLMaterialTranslator::GetSubstrateTreeOutOfStackDepthOccurred

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13993 · function

```
bool FHLSLMaterialTranslator::GetSubstrateTreeOutOfStackDepthOccurred()
```

Возвращает результат SubstrateTranslatorData.GetSubstrateTreeOutOfStackDepthOccurred без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13993–13996

```
13995 Возвращает SubstrateTranslatorData.GetSubstrateTreeOutOfStackDepthOccurred()
```

<a id="sym-1333236"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackGetThicknessIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 13998 · function

```
int32 FHLSLMaterialTranslator::SubstrateThicknessStackGetThicknessIndex()
```

Возвращает результат SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13998–14001

```
14000 Возвращает SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
```

<a id="sym-1333237"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackGetThicknessCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14003 · function

```
int32 FHLSLMaterialTranslator::SubstrateThicknessStackGetThicknessCode(int32 Index)
```

AST · строки 14003–14039

```
14005 Объявляет — FSubstrateTranslatorDataInterface::FSubstrateThicknessExpression* ThicknessExpression = SubstrateTranslatorData.SubstrateThicknessStackGetExpression(Index);
14007 Объявляет — int32 OutCode = INDEX_NONE;
14008 Если (ThicknessExpression == nullptr)
14010   Вызывает UE_LOGF(LogMaterial, Error, " SubstrateThichkness: %i could not be found)", Index)
14012 Иначе
14012   Если (ThicknessExpression->ExpressionInput)
14014     Объявляет — FExpressionInput* ExpressionInput = ThicknessExpression->ExpressionInput;
14015     Записывает в OutCode значение ExpressionInput->GetTracedInput().Expression ? ExpressionInput->Compile(this) : Constant(SUBSTRATE_LAYER_DEFAULT_THICKNESS_CM)
14016     Объявляет — EMaterialValueType Type = GetType(OutCode);
14017     Если (IsLWCType(Type))
14019       Записывает в Type значение MakeNonLWCType(Type)
14020       Записывает в OutCode значение ValidCast(OutCode, Type)
14023   Иначе
14023     Если (ThicknessExpression->MaterialInput)
14025       Объявляет — FScalarMaterialInput* MaterialInput = ThicknessExpression->MaterialInput;
14026       Записывает в OutCode значение MaterialInput->UseConstant ? Constant(MaterialInput->Constant) : Constant(SUBSTRATE_LAYER_DEFAULT_THICKNESS_CM)
14027       Объявляет — EMaterialValueType Type = GetType(OutCode);
14028       Если (IsLWCType(Type))
14030         Записывает в Type значение MakeNonLWCType(Type)
14031         Записывает в OutCode значение ValidCast(OutCode, Type)
14034 Если (OutCode == INDEX_NONE)
14036   Записывает в OutCode значение Constant(SUBSTRATE_LAYER_DEFAULT_THICKNESS_CM)
14038 Возвращает OutCode
```

<a id="sym-1333238"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackPush

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14041 · function

```
int32 FHLSLMaterialTranslator::SubstrateThicknessStackPush(UMaterialExpression * Expression,FScalarMaterialInput * Input)
```

Возвращает результат SubstrateTranslatorData.SubstrateThicknessStackPush с аргументами Expression, Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14041–14044

```
14043 Возвращает SubstrateTranslatorData.SubstrateThicknessStackPush(Expression, Input)
```

<a id="sym-1333239"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackPush

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14046 · function

```
int32 FHLSLMaterialTranslator::SubstrateThicknessStackPush(UMaterialExpression * Expression,FExpressionInput * Input)
```

Возвращает результат SubstrateTranslatorData.SubstrateThicknessStackPush с аргументами Expression, Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14046–14049

```
14048 Возвращает SubstrateTranslatorData.SubstrateThicknessStackPush(Expression, Input)
```

<a id="sym-1333240"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackPop

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14051 · function

```
void FHLSLMaterialTranslator::SubstrateThicknessStackPop()
```

Передаёт управление SubstrateTranslatorData.SubstrateThicknessStackPop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14051–14054

```
14053 Вызывает SubstrateTranslatorData.SubstrateThicknessStackPop()
```

<a id="sym-1333241"></a>

## FHLSLMaterialTranslator::GetSubstrateTranslatorData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14056 · function

```
struct:FSubstrateTranslatorDataInterface & FHLSLMaterialTranslator::GetSubstrateTranslatorData()
```

Границы Ctags · строки 14056–14059

```
14058 Возвращает SubstrateTranslatorData
```

<a id="sym-1333242"></a>

## FHLSLMaterialTranslator::MapARPassthroughCameraUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14061 · function

```
int32 FHLSLMaterialTranslator::MapARPassthroughCameraUV(int32 UV)
```

AST · строки 14061–14073

```
14063 Если (UV == INDEX_NONE)
14065   Возвращает INDEX_NONE
14068 Объявляет — int32 UVPair0 = AddInlinedCodeChunkZeroDeriv(MCT_Float4, TEXT("ResolvedView.XRPassthroughCameraUVs[0]"));
14069 Объявляет — int32 UVPair1 = AddInlinedCodeChunkZeroDeriv(MCT_Float4, TEXT("ResolvedView.XRPassthroughCameraUVs[1]"));
14071 Объявляет — int32 ULerp = Lerp(UVPair0, UVPair1, ComponentMask(UV, 1, 0, 0, 0));
14072 Возвращает Lerp(ComponentMask(ULerp, 1, 1, 0, 0), ComponentMask(ULerp, 0, 0, 1, 1), ComponentMask(UV, 0, 1, 0, 0))
```

<a id="sym-1333243"></a>

## FHLSLMaterialTranslator::AccessMaterialAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14075 · function

```
int32 FHLSLMaterialTranslator::AccessMaterialAttribute(int32 CodeIndex,const FGuid & AttributeID)
```

AST · строки 14075–14086

```
14077 Вызывает check(GetParameterType(CodeIndex) == MCT_MaterialAttributes)
14079 Объявляет — const FString AttributeName = FMaterialAttributeDefinitionMap::GetAttributeName(AttributeID);
14080 Объявляет — const EMaterialValueType AttributeType = FMaterialAttributeDefinitionMap::GetValueType(AttributeID);
14081 Возвращает AddInlinedCodeChunk( AttributeType, TEXT("%s.%s"), *GetParameterCode(CodeIndex), *AttributeName)
```

<a id="sym-1333244"></a>

## FHLSLMaterialTranslator::CustomExpression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14088 · function

```
int32 FHLSLMaterialTranslator::CustomExpression(class UMaterialExpressionCustom * Custom,int32 OutputIndex,TArray<int32> & CompiledInputs)
```

AST · строки 14088–14431

```
14090 Объявляет — const FMaterialCustomExpressionEntry* CustomEntry = nullptr;
14091 Перебор — for (const FMaterialCustomExpressionEntry& Entry : CustomExpressions)
14093   Если (Entry.Expression == Custom && Entry.ScopeID == CurrentScopeID)
14096     Объявляет — bool bInputsMatch = true;
14097     Цикл — for(int32 InputIndex = 0; InputIndex < CompiledInputs.Num(); ++InputIndex)
14099       Объявляет — const uint64 InputHash = GetParameterHash(CompiledInputs[InputIndex]);
14100       Если (Entry.InputHash[InputIndex] != InputHash)
14102         Записывает в bInputsMatch значение false
14103         Выходит из ближайшего цикла или switch — break;
14107     Если (bInputsMatch)
14109       Записывает в CustomEntry значение &Entry
14110       Выходит из ближайшего цикла или switch — break;
14115 Если (!CustomEntry)
14117   Объявляет — FString OutputTypeString;
14118   Объявляет — EMaterialValueType OutputType;
14119   Выбор ветви — switch (Custom->OutputType)
14121     Ветка CMOT_Float2
14122       Записывает в OutputType значение MCT_Float2
14123       Записывает в OutputTypeString значение TEXT("MaterialFloat2")
14124       Выходит из ближайшего цикла или switch — break;
14125     Ветка CMOT_Float3
14126       Записывает в OutputType значение MCT_Float3
14127       Записывает в OutputTypeString значение TEXT("MaterialFloat3")
14128       Выходит из ближайшего цикла или switch — break;
14129     Ветка CMOT_Float4
14130       Записывает в OutputType значение MCT_Float4
14131       Записывает в OutputTypeString значение TEXT("MaterialFloat4")
14132       Выходит из ближайшего цикла или switch — break;
14133     Ветка CMOT_MaterialAttributes
14134       Записывает в OutputType значение MCT_MaterialAttributes
14135       Записывает в OutputTypeString значение TEXT("FMaterialAttributes")
14136       Выходит из ближайшего цикла или switch — break;
14137     Ветка default
14138       Записывает в OutputType значение MCT_Float
14139       Записывает в OutputTypeString значение TEXT("MaterialFloat")
14140       Выходит из ближайшего цикла или switch — break;
14144   Объявляет — FString InputParamDecl;
14145   Вызывает check(Custom->Inputs.Num() == CompiledInputs.Num())
14146   Цикл — for (int32 i = 0; i < Custom->Inputs.Num(); i++)
14149     Если (Custom->Inputs[i].InputName.IsNone())
14151       Переходит к следующей итерации — continue;
14153     Обновляет InputParamDecl операцией += с TEXT(",")
14154     Объявляет — const FString InputNameStr = Custom->Inputs[i].InputName.ToString();
14155     Выбор ветви — switch (GetParameterType(CompiledInputs[i]))
14157       Ветка MCT_Float
14158       Ветка MCT_Float1
14159         Обновляет InputParamDecl операцией += с TEXT("MaterialFloat ")
14160         Обновляет InputParamDecl операцией += с InputNameStr
14161         Выходит из ближайшего цикла или switch — break;
14162       Ветка MCT_Float2
14163         Обновляет InputParamDecl операцией += с TEXT("MaterialFloat2 ")
14164         Обновляет InputParamDecl операцией += с InputNameStr
14165         Выходит из ближайшего цикла или switch — break;
14166       Ветка MCT_Float3
14167         Обновляет InputParamDecl операцией += с TEXT("MaterialFloat3 ")
14168         Обновляет InputParamDecl операцией += с InputNameStr
14169         Выходит из ближайшего цикла или switch — break;
14170       Ветка MCT_Float4
14171         Обновляет InputParamDecl операцией += с TEXT("MaterialFloat4 ")
14172         Обновляет InputParamDecl операцией += с InputNameStr
14173         Выходит из ближайшего цикла или switch — break;
14174       Ветка MCT_LWCScalar
14175         Обновляет InputParamDecl операцией += с TEXT("float ")
14176         Обновляет InputParamDecl операцией += с InputNameStr
14177         Обновляет InputParamDecl операцией += с TEXT(", FWSScalar LWC")
14178         Обновляет InputParamDecl операцией += с InputNameStr
14179         Выходит из ближайшего цикла или switch — break;
14180       Ветка MCT_LWCVector2
14181         Обновляет InputParamDecl операцией += с TEXT("float2 ")
14182         Обновляет InputParamDecl операцией += с InputNameStr
14183         Обновляет InputParamDecl операцией += с TEXT(", FWSVector2 LWC")
14184         Обновляет InputParamDecl операцией += с InputNameStr
14185         Выходит из ближайшего цикла или switch — break;
14186       Ветка MCT_LWCVector3
14187         Обновляет InputParamDecl операцией += с TEXT("float3 ")
14188         Обновляет InputParamDecl операцией += с InputNameStr
14189         Обновляет InputParamDecl операцией += с TEXT(", FWSVector3 LWC")
14190         Обновляет InputParamDecl операцией += с InputNameStr
14191         Выходит из ближайшего цикла или switch — break;
14192       Ветка MCT_LWCVector4
14193         Обновляет InputParamDecl операцией += с TEXT("float4 ")
14194         Обновляет InputParamDecl операцией += с InputNameStr
14195         Обновляет InputParamDecl операцией += с TEXT(", FWSVector4 LWC")
14196         Обновляет InputParamDecl операцией += с InputNameStr
14197         Выходит из ближайшего цикла или switch — break;
14198       Ветка MCT_Texture2D
14199         Обновляет InputParamDecl операцией += с TEXT("Texture2D ")
14200         Обновляет InputParamDecl операцией += с InputNameStr
14201         Обновляет InputParamDecl операцией += с TEXT(", SamplerState ")
14202         Обновляет InputParamDecl операцией += с InputNameStr
14203         Обновляет InputParamDecl операцией += с TEXT("Sampler ")
14204         Выходит из ближайшего цикла или switch — break;
14205       Ветка MCT_TextureCube
14206         Обновляет InputParamDecl операцией += с TEXT("TextureCube ")
14207         Обновляет InputParamDecl операцией += с InputNameStr
14208         Обновляет InputParamDecl операцией += с TEXT(", SamplerState ")
14209         Обновляет InputParamDecl операцией += с InputNameStr
14210         Обновляет InputParamDecl операцией += с TEXT("Sampler ")
14211         Выходит из ближайшего цикла или switch — break;
14212       Ветка MCT_Texture2DArray
14213         Обновляет InputParamDecl операцией += с TEXT("Texture2DArray ")
14214         Обновляет InputParamDecl операцией += с InputNameStr
14215         Обновляет InputParamDecl операцией += с TEXT(", SamplerState ")
14216         Обновляет InputParamDecl операцией += с InputNameStr
14217         Обновляет InputParamDecl операцией += с TEXT("Sampler ")
14218         Выходит из ближайшего цикла или switch — break;
14219       Ветка MCT_TextureCubeArray
14220         Обновляет InputParamDecl операцией += с TEXT("TextureCubeArray ")
14221         Обновляет InputParamDecl операцией += с InputNameStr
14222         Обновляет InputParamDecl операцией += с TEXT(", SamplerState ")
14223         Обновляет InputParamDecl операцией += с InputNameStr
14224         Обновляет InputParamDecl операцией += с TEXT("Sampler ")
14225         Выходит из ближайшего цикла или switch — break;
14226       Ветка MCT_TextureExternal
14227         Обновляет InputParamDecl операцией += с TEXT("TextureExternal ")
14228         Обновляет InputParamDecl операцией += с InputNameStr
14229         Обновляет InputParamDecl операцией += с TEXT(", SamplerState ")
14230         Обновляет InputParamDecl операцией += с InputNameStr
14231         Обновляет InputParamDecl операцией += с TEXT("Sampler ")
14232         Выходит из ближайшего цикла или switch — break;
14233       Ветка MCT_VolumeTexture
14234         Обновляет InputParamDecl операцией += с TEXT("Texture3D ")
14235         Обновляет InputParamDecl операцией += с InputNameStr
14236         Обновляет InputParamDecl операцией += с TEXT(", SamplerState ")
14237         Обновляет InputParamDecl операцией += с InputNameStr
14238         Обновляет InputParamDecl операцией += с TEXT("Sampler ")
14239         Выходит из ближайшего цикла или switch — break;
14240       Ветка MCT_TextureCollection
14241         Обновляет InputParamDecl операцией += с TEXT("FResourceCollection ")
14242         Обновляет InputParamDecl операцией += с InputNameStr
14243         Выходит из ближайшего цикла или switch — break;
14244       Ветка default
14245         Возвращает Errorf(TEXT("Bad type %s for %s input %s"), DescribeType(GetParameterType(CompiledInputs[i])), *Custom->Description, *InputNameStr)
14249   Перебор — for (const FCustomOutput& CustomOutput : Custom->AdditionalOutputs)
14251     Если (CustomOutput.OutputName.IsNone())
14253       Переходит к следующей итерации — continue;
14256     Обновляет InputParamDecl операцией += с TEXT(", inout ")
14257     Объявляет — const FString OutputNameStr = CustomOutput.OutputName.ToString();
14258     Выбор ветви — switch (CustomOutput.OutputType)
14260       Ветка CMOT_Float1
14261         Обновляет InputParamDecl операцией += с TEXT("MaterialFloat ")
14262         Обновляет InputParamDecl операцией += с OutputNameStr
14263         Выходит из ближайшего цикла или switch — break;
14264       Ветка CMOT_Float2
14265         Обновляет InputParamDecl операцией += с TEXT("MaterialFloat2 ")
14266         Обновляет InputParamDecl операцией += с OutputNameStr
14267         Выходит из ближайшего цикла или switch — break;
14268       Ветка CMOT_Float3
14269         Обновляет InputParamDecl операцией += с TEXT("MaterialFloat3 ")
14270         Обновляет InputParamDecl операцией += с OutputNameStr
14271         Выходит из ближайшего цикла или switch — break;
14272       Ветка CMOT_Float4
14273         Обновляет InputParamDecl операцией += с TEXT("MaterialFloat4 ")
14274         Обновляет InputParamDecl операцией += с OutputNameStr
14275         Выходит из ближайшего цикла или switch — break;
14276       Ветка CMOT_MaterialAttributes
14277         Обновляет InputParamDecl операцией += с TEXT("FMaterialAttributes ")
14278         Обновляет InputParamDecl операцией += с OutputNameStr
14279         Выходит из ближайшего цикла или switch — break;
14280       Ветка default
14281         Возвращает Errorf(TEXT("Bad type %d for %s output %s"), static_cast<int32>(CustomOutput.OutputType.GetValue()), *Custom->Description, *OutputNameStr)
14285   Объявляет — int32 CustomExpressionIndex = CustomExpressions.Num();
14286   Объявляет — FString Code = Custom->Code;
14289   Если (Custom->HasPixelDiscard())
14291     Записывает в MaterialCompilationOutput.bUsesCustomHLSLPixelDiscard значение true
14294   Если (!Code.Contains(TEXT("return")))
14296     Записывает в Code значение FString("return ") + Code + TEXT(";")
14298   Вызывает Code.ReplaceInline(TEXT("\r\n"), TEXT("\n"), ESearchCase::CaseSensitive)
14300   Объявляет — TArray<int8> SceneTextureInfoIgnored;
14301   Объявляет — FString ModifiedCode = UE::MaterialTranslatorUtils::CustomExpressionSceneTextureInputFixup(Custom, *Code, SceneTextureInfoIgnored);
14302   Если (!ModifiedCode.IsEmpty())
14304     Записывает в Code значение ModifiedCode
14307   Объявляет — FString ParametersType = ShaderFrequency == SF_Vertex ? TEXT("Vertex") : TEXT("Pixel");
14309   Объявляет — FMaterialCustomExpressionEntry& Entry = CustomExpressions.AddDefaulted_GetRef();
14310   Записывает в CustomEntry значение &Entry
14311   Записывает в Entry.Expression значение Custom
14312   Записывает в Entry.ScopeID значение CurrentScopeID
14313   Вызывает Entry.InputHash.Empty(CompiledInputs.Num())
14314   Цикл — for (int32 InputIndex = 0; InputIndex < CompiledInputs.Num(); ++InputIndex)
14316     Объявляет — const uint64 InputHash = GetParameterHash(CompiledInputs[InputIndex]);
14317     Вызывает Entry.InputHash.Add(InputHash)
14320   Перебор — for (FCustomDefine DefineEntry : Custom->AdditionalDefines)
14322     Объявляет — FString DefineStatement = TEXT("#ifndef ") + DefineEntry.DefineName + HLSL_LINE_TERMINATOR;
14323     Обновляет DefineStatement операцией += с TEXT("#define ") + DefineEntry.DefineName + TEXT(" ") + DefineEntry.DefineValue + HLSL_LINE_TERMINATOR
14324     Обновляет DefineStatement операцией += с TEXT("#endif//") + DefineEntry.DefineName + HLSL_LINE_TERMINATOR
14326     Обновляет Entry.Implementation операцией += с DefineStatement
14329   Перебор — for (FString IncludeFile : Custom->IncludeFilePaths)
14331     Объявляет — FString IncludeStatement = "#include ";
14332     Обновляет IncludeStatement операцией += с TEXT("\"")
14333     Обновляет IncludeStatement операцией += с IncludeFile
14334     Обновляет IncludeStatement операцией += с TEXT("\"")
14335     Обновляет IncludeStatement операцией += с HLSL_LINE_TERMINATOR
14337     Обновляет Entry.Implementation операцией += с IncludeStatement
14340   Обновляет Entry.Implementation операцией += с FString::Printf(TEXT("%s CustomExpression%d(FMaterial%sParameters Parameters%s)\n{\n%s\n}\n"), *OutputTypeString, CustomExpressionIndex, *ParametersType, *InputParamDecl, *Code)
14341   Объявляет — const uint64 ImplementationHash = CityHash64((char*)*Entry.Implementation, Entry.Implementation.Len() * sizeof(TCHAR));
14343   Вызывает Entry.OutputCodeIndex.Empty(Custom->AdditionalOutputs.Num() + 1)
14344   Вызывает Entry.OutputCodeIndex.Add(INDEX_NONE)
14347   Перебор — for (const FCustomOutput& CustomOutput : Custom->AdditionalOutputs)
14349     Если (CustomOutput.OutputName.IsNone())
14351       Переходит к следующей итерации — continue;
14355     Объявляет — const FString OutputName = CustomOutput.OutputName.ToString();
14356     Объявляет — const uint64 BaseHash = CityHash64WithSeed((char*)*OutputName, OutputName.Len() * sizeof(TCHAR), ImplementationHash);
14358     Объявляет — int32 OutputCode = INDEX_NONE;
14359     Выбор ветви — switch (CustomOutput.OutputType)
14361       Ветка CMOT_Float1
14361         Записывает в OutputCode значение AddCodeChunkWithHash(BaseHash, MCT_Float, TEXT("0.0f"))
14361         Выходит из ближайшего цикла или switch — break;
14362       Ветка CMOT_Float2
14362         Записывает в OutputCode значение AddCodeChunkWithHash(BaseHash, MCT_Float2, TEXT("MaterialFloat2(0.0f, 0.0f)"))
14362         Выходит из ближайшего цикла или switch — break;
14363       Ветка CMOT_Float3
14363         Записывает в OutputCode значение AddCodeChunkWithHash(BaseHash, MCT_Float3, TEXT("MaterialFloat3(0.0f, 0.0f, 0.0f)"))
14363         Выходит из ближайшего цикла или switch — break;
14364       Ветка CMOT_Float4
14364         Записывает в OutputCode значение AddCodeChunkWithHash(BaseHash, MCT_Float4, TEXT("MaterialFloat4(0.0f, 0.0f, 0.0f, 0.0f)"))
14364         Выходит из ближайшего цикла или switch — break;
14365       Ветка CMOT_MaterialAttributes
14365         Записывает в OutputCode значение AddCodeChunkWithHash(BaseHash, MCT_MaterialAttributes, TEXT("(FMaterialAttributes)0.0f"))
14365         Выходит из ближайшего цикла или switch — break;
14366       Ветка default
14366         Вызывает checkNoEntry()
14366         Выходит из ближайшего цикла или switch — break;
14368     Вызывает Entry.OutputCodeIndex.Add(OutputCode)
14372   Объявляет — FString CodeChunk = FString::Printf(TEXT("CustomExpression%d(Parameters"), CustomExpressionIndex);
14373   Цикл — for (int32 i = 0; i < CompiledInputs.Num(); i++)
14376     Если (Custom->Inputs[i].InputName.IsNone())
14378       Переходит к следующей итерации — continue;
14381     Объявляет — FString ParamCode = GetParameterCode(CompiledInputs[i]);
14382     Объявляет — EMaterialValueType ParamType = GetParameterType(CompiledInputs[i]);
14384     Обновляет CodeChunk операцией += с TEXT(",")
14385     Если (ParamType & MCT_LWCType)
14389       Вызывает AddLWCFuncUsage(ELWCFunctionKind::Demote)
14390       Обновляет CodeChunk операцией += с TEXT("WSDemote(")
14391       Обновляет CodeChunk операцией += с *ParamCode
14392       Обновляет CodeChunk операцией += с TEXT("),")
14394     Обновляет CodeChunk операцией += с *ParamCode
14395     Если (ParamType == MCT_Texture2D || ParamType == MCT_TextureCube || ParamType == MCT_TextureCubeArray || ParamType == MCT_Texture2DArray || ParamType == MCT_TextureExternal || ParamType == MCT_VolumeTexture)
14397       Обновляет CodeChunk операцией += с TEXT(",")
14398       Обновляет CodeChunk операцией += с *ParamCode
14399       Обновляет CodeChunk операцией += с TEXT("Sampler")
14403   Цикл — for (int32 i = 1; i < Entry.OutputCodeIndex.Num(); ++i)
14405     Объявляет — FString ParamCode = GetParameterCode(Entry.OutputCodeIndex[i]);
14406     Обновляет CodeChunk операцией += с TEXT(",")
14407     Обновляет CodeChunk операцией += с *ParamCode
14410   Обновляет CodeChunk операцией += с TEXT(")")
14413   Записывает в Entry.OutputCodeIndex[0] значение AddCodeChunk( OutputType, *CodeChunk )
14419 Вызывает check(CustomEntry)
14420 Если (!CustomEntry->OutputCodeIndex.IsValidIndex(OutputIndex))
14422   Возвращает Errorf(TEXT("Invalid custom expression OutputIndex %d"), OutputIndex)
14425 Объявляет — int32 Result = CustomEntry->OutputCodeIndex[OutputIndex];
14426 Если (Custom->IsResultMaterialAttributes(OutputIndex))
14428   Записывает в Result значение AccessMaterialAttribute(Result, GetMaterialAttribute())
14430 Возвращает Result
```

<a id="sym-1333245"></a>

## FHLSLMaterialTranslator::CustomOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14433 · function

```
int32 FHLSLMaterialTranslator::CustomOutput(const FString & CustomOutputName,const FString & OutputTypeString,const FString & FunctionName,int32 OutputIndex,int32 OutputCode,EMaterialCustomOutputFlags Flags)
```

AST · строки 14433–14568

```
14435 Если (!EnumHasAnyFlags(Flags, EMaterialCustomOutputFlags::AllowAttributeConnection) && MaterialProperty != MP_MAX)
14437   Возвращает Errorf(TEXT("A Custom Output node should not be attached to the %s material property"), *FMaterialAttributeDefinitionMap::GetAttributeName(MaterialProperty))
14440 Если (OutputCode == INDEX_NONE)
14442   Возвращает INDEX_NONE
14445 Объявляет — EMaterialValueType OutputType = GetParameterType(OutputCode);
14446 Если (!IsFloatNumericType(OutputType) && OutputType != MCT_MaterialAttributes && OutputType != MCT_MaterialCacheABuffer)
14448   Возвращает Errorf(TEXT("Bad type %s for %s"), DescribeType(OutputType), *CustomOutputName)
14451 Объявляет — FString Definitions;
14452 Объявляет — FString Body;
14455 Объявляет — const bool bShouldEmitAnalyticDefinition = IsAnalyticDerivEnabled() && Material->HasMaterialCacheOutput();
14458 Объявляет — FString DefinitionsAnalytic;
14459 Объявляет — FString BodyAnalytic;
14462 Если ((*CurrentScopeChunks)[OutputCode].UniformExpression && !(*CurrentScopeChunks)[OutputCode].UniformExpression->IsConstant())
14464   Записывает в Body значение GetParameterCode(OutputCode)
14466 Иначе
14468   Вызывает GetFixedParameterCode(OutputCode, *CurrentScopeChunks, Definitions, Body, CompiledPDV_FiniteDifferences)
14470   Если (bShouldEmitAnalyticDefinition)
14472     Вызывает GetFixedParameterCode(OutputCode, *CurrentScopeChunks, DefinitionsAnalytic, BodyAnalytic, CompiledPDV_Analytic)
14476 Объявляет — const FString FunctionNameBase = FString::Printf(TEXT("%s%d%s"), *FunctionName, OutputIndex, bCompilingPreviousFrame ? TEXT("Prev") : TEXT(""));
14478 Объявляет — const TCHAR* NonLWSTypeStr = HLSLTypeString(MakeNonLWCType(OutputType));
14479 Объявляет — const TCHAR* LWSTypeStr = HLSLTypeString(MakeLWCType(OutputType));
14482 Объявляет — const TCHAR* ParameterQualifierStr = ShaderFrequency == SF_Vertex ? TEXT("const") : TEXT("inout");
14483 Объявляет — const TCHAR* ShaderFrequencyStr = ShaderFrequency == SF_Vertex ? TEXT("Vertex") : TEXT("Pixel");
14488 Объявляет — FString ImplementationCodeFinite = FString::Printf(TEXT("#define HAVE_%s 1\n%s %s%s(%s FMaterial%sParameters Parameters)\n{\n%s return %s;\n}\n"), *FunctionNameBase, *OutputTypeString, *FunctionNameBase, IsLWCType(OutputType) ? TEXT("_LWC") : TEXT(""), ParameterQualifierStr, ShaderFrequencyStr, *Definitions, *Body);
14497 Если (IsLWCType(OutputType))
14500   Вызывает AddLWCFuncUsage(ELWCFunctionKind::Demote)
14501   Обновляет ImplementationCodeFinite операцией += с FString::Printf(TEXT("%s %s(%s FMaterial%sParameters Parameters) { return WSDemote(%s_LWC(Parameters)); }\n"), NonLWSTypeStr, *FunctionNameBase, ParameterQualifierStr, ShaderFrequencyStr, *FunctionNameBase)
14508 Иначе
14511   Вызывает AddLWCFuncUsage(ELWCFunctionKind::Promote)
14512   Обновляет ImplementationCodeFinite операцией += с FString::Printf(TEXT("%s %s_LWC(%s FMaterial%sParameters Parameters) { return WSPromote(%s(Parameters)); }\n"), LWSTypeStr, *FunctionNameBase, ParameterQualifierStr, ShaderFrequencyStr, *FunctionNameBase)
14520 Вызывает DerivativeVariations[CompiledPDV_FiniteDifferences].CustomOutputImplementations.Add(ImplementationCodeFinite)
14522 Если (bShouldEmitAnalyticDefinition)
14525   Объявляет — static const TCHAR* Header = TEXT("#define DERIV_BASE_VALUE(_X) _X.Value\n");
14526   Объявляет — static const TCHAR* Footer = TEXT("#undef  DERIV_BASE_VALUE(_X)\n#define DERIV_BASE_VALUE(_X) _X\n");
14528   Объявляет — FString ImplementationCodeAnalytic = FString::Printf( TEXT("%s%s %s%d_Analytic(%s FMaterial%sParameters Parameters)\n{\n%s return %s;\n}\n%s"), Header, *OutputTypeString, *FunctionName, OutputIndex, ParameterQualifierStr, ShaderFrequencyStr, *DefinitionsAnalytic, *BodyAnalytic, Footer );
14540   Если (IsLWCType(OutputType))
14543     Вызывает AddLWCFuncUsage(ELWCFunctionKind::Demote)
14544     Обновляет ImplementationCodeAnalytic операцией += с FString::Printf(TEXT("%s %s_Analytic(%s FMaterial%sParameters Parameters) { return WSDemote(%s_LWC_Analytic(Parameters)); }\n"), NonLWSTypeStr, *FunctionNameBase, ParameterQualifierStr, ShaderFrequencyStr, *FunctionNameBase )
14551   Иначе
14554     Вызывает AddLWCFuncUsage(ELWCFunctionKind::Promote)
14555     Обновляет ImplementationCodeAnalytic операцией += с FString::Printf(TEXT("%s %s_LWC_Analytic(%s FMaterial%sParameters Parameters) { return WSPromote(%s_Analytic(Parameters)); }\n"), LWSTypeStr, *FunctionNameBase, ParameterQualifierStr, ShaderFrequencyStr, *FunctionNameBase )
14563   Вызывает DerivativeVariations[CompiledPDV_Analytic].CustomOutputImplementations.Add(ImplementationCodeAnalytic)
14567 Возвращает INDEX_NONE
```

<a id="sym-1333246"></a>

## FHLSLMaterialTranslator::CustomOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14570 · function

```
int32 FHLSLMaterialTranslator::CustomOutput(class UMaterialExpressionCustomOutput * Custom,int32 OutputIndex,int32 OutputCode,EMaterialCustomOutputFlags Flags)
```

AST · строки 14570–14578

```
14572 Если (OutputCode == INDEX_NONE)
14574   Возвращает INDEX_NONE
14577 Возвращает CustomOutput(Custom->GetDescription(), HLSLTypeString(GetParameterType(OutputCode)), Custom->GetFunctionName(), OutputIndex, OutputCode, Flags)
```

<a id="sym-1333247"></a>

## FHLSLMaterialTranslator::PushRuntimeVirtualTextureOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14580 · function

```
int32 FHLSLMaterialTranslator::PushRuntimeVirtualTextureOutput()
```

AST · строки 14580–14585

```
14582 Записывает в bIsInRuntimeVirtualTextureOutput значение true
14584 Возвращает INDEX_NONE
```

<a id="sym-1333248"></a>

## FHLSLMaterialTranslator::PopRuntimeVirtualTextureOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14587 · function

```
int32 FHLSLMaterialTranslator::PopRuntimeVirtualTextureOutput(uint8 AttributeMask)
```

AST · строки 14587–14594

```
14589 Записывает в bIsInRuntimeVirtualTextureOutput значение false
14590 Обновляет MaterialCompilationOutput.bHasRuntimeVirtualTextureOutputNode операцией |= с AttributeMask != 0
14591 Обновляет MaterialCompilationOutput.RuntimeVirtualTextureOutputAttributeMask операцией |= с AttributeMask
14593 Возвращает INDEX_NONE
```

<a id="sym-1333249"></a>

## FHLSLMaterialTranslator::IsInRuntimeVirtualTextureOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14596 · function

```
bool FHLSLMaterialTranslator::IsInRuntimeVirtualTextureOutput() const
```

AST · строки 14596–14599

```
14598 Возвращает bIsInRuntimeVirtualTextureOutput
```

<a id="sym-1333250"></a>

## FHLSLMaterialTranslator::PerInstanceRandom

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14606 · function

```
int32 FHLSLMaterialTranslator::PerInstanceRandom()
```

AST · строки 14606–14617

```
14608 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Vertex && ShaderFrequency != SF_RayHitGroup)
14610   Возвращает NonVertexOrPixelShaderExpressionError()
14612 Иначе
14614   Обновляет bUsesPerInstanceRandomPS операцией |= с (ShaderFrequency == SF_Pixel)
14615   Возвращает AddInlinedCodeChunkZeroDeriv(MCT_Float, TEXT("GetPerInstanceRandom(Parameters)"))
```

<a id="sym-1333251"></a>

## FHLSLMaterialTranslator::PerInstanceFadeAmount

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14624 · function

```
int32 FHLSLMaterialTranslator::PerInstanceFadeAmount()
```

AST · строки 14624–14635

```
14626 Если (ShaderFrequency != SF_Pixel && ShaderFrequency != SF_Vertex)
14628   Возвращает NonVertexOrPixelShaderExpressionError()
14630 Иначе
14632   Записывает в bUsesPerInstanceFadeAmount значение true
14633   Возвращает AddInlinedCodeChunkZeroDeriv(MCT_Float, TEXT("GetPerInstanceFadeAmount(Parameters)"))
```

<a id="sym-1333252"></a>

## FHLSLMaterialTranslator::PerInstanceCustomData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14643 · function

```
int32 FHLSLMaterialTranslator::PerInstanceCustomData(int32 DataIndex,int32 DefaultValueIndex)
```

AST · строки 14643–14653

```
14645 Если (DefaultValueIndex == INDEX_NONE)
14647   Возвращает INDEX_NONE
14651 Записывает в MaterialCompilationOutput.bUsesPerInstanceCustomData значение true
14652 Возвращает AddInlinedCodeChunkZeroDeriv(MCT_Float, TEXT("GetPerInstanceCustomData(Parameters, %d, %s)"), DataIndex, *GetParameterCode(DefaultValueIndex))
```

<a id="sym-1333253"></a>

## FHLSLMaterialTranslator::PerInstanceCustomData3Vector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14661 · function

```
int32 FHLSLMaterialTranslator::PerInstanceCustomData3Vector(int32 DataIndex,int32 DefaultValueIndex)
```

AST · строки 14661–14671

```
14663 Если (DefaultValueIndex == INDEX_NONE)
14665   Возвращает INDEX_NONE
14669 Записывает в MaterialCompilationOutput.bUsesPerInstanceCustomData значение true
14670 Возвращает AddInlinedCodeChunkZeroDeriv(MCT_Float3, TEXT("GetPerInstanceCustomData3Vector(Parameters, %d, %s)"), DataIndex, *GetParameterCode(DefaultValueIndex))
```

<a id="sym-1333254"></a>

## FHLSLMaterialTranslator::RotateScaleOffsetTexCoords

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14678 · function

```
int32 FHLSLMaterialTranslator::RotateScaleOffsetTexCoords(int32 TexCoordCodeIndex,int32 RotationScale,int32 Offset)
```

AST · строки 14678–14692

```
14680 Если (IsAnalyticDerivEnabled())
14682   Возвращает DerivativeAutogen.GenerateRotateScaleOffsetTexCoordsFunc(*this, TexCoordCodeIndex, RotationScale, Offset)
14684 Иначе
14686   Возвращает AddCodeChunk(MCT_Float2, TEXT("RotateScaleOffsetTexCoords(%s, %s, %s.xy)"), *GetParameterCode(TexCoordCodeIndex), *GetParameterCode(RotationScale), *GetParameterCode(Offset))
```

<a id="sym-1333255"></a>

## FHLSLMaterialTranslator::SpeedTree

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14699 · function

```
int32 FHLSLMaterialTranslator::SpeedTree(int32 GeometryArg,int32 WindArg,int32 LODArg,float BillboardThreshold,bool bAccurateWindVelocities,bool bExtraBend,int32 ExtraBendArg)
```

AST · строки 14699–14720

```
14701 Если (Material && Material->IsUsedWithSkeletalMesh())
14703   Возвращает Error(TEXT("SpeedTree node not currently supported for Skeletal Meshes, please disable usage flag."))
14706 Если (ShaderFrequency != SF_Vertex)
14708   Возвращает NonVertexShaderExpressionError()
14710 Иначе
14712   Записывает в bUsesSpeedTree значение true
14714   Вызывает AllocateSlot(AllocatedUserVertexTexCoords, 2, 6)
14717   Объявляет — const bool bEnablePreviousFrameInformation = bCompilingPreviousFrame && bAccurateWindVelocities;
14718   Возвращает AddCodeChunk(MCT_Float3, TEXT("GetSpeedTreeVertexOffset(Parameters, %s, %s, %s, %g, %s, %s, %s)"), *GetParameterCode(GeometryArg), *GetParameterCode(WindArg), *GetParameterCode(LODArg), BillboardThreshold, bEnablePreviousFrameInformation ? TEXT("true") : TEXT("false"), bExtraBend ? TEXT("true") : TEXT("false"), *GetParameterCode(ExtraBendArg, TEXT("float3(0,0,0)")))
```

<a id="sym-1333256"></a>

## FHLSLMaterialTranslator::EyeAdaptation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14723 · function

```
int32 FHLSLMaterialTranslator::EyeAdaptation()
```

AST · строки 14723–14728

```
14725 Записывает в MaterialCompilationOutput.bUsesEyeAdaptation значение true
14727 Возвращает AddExternalCodeChunk(TEXT("EyeAdaptation"))
```

<a id="sym-1333257"></a>

## FHLSLMaterialTranslator::EyeAdaptationInverse

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14731 · function

```
int32 FHLSLMaterialTranslator::EyeAdaptationInverse(int32 LightValueArg,int32 AlphaArg)
```

AST · строки 14731–14764

```
14733 Если (ShaderFrequency != SF_Pixel)
14735   Возвращает NonPixelShaderExpressionError()
14738 Если (LightValueArg == INDEX_NONE || AlphaArg == INDEX_NONE)
14740   Возвращает INDEX_NONE
14743 Объявляет — const EMaterialValueType LightValueType = GetParameterType(LightValueArg);
14744 Объявляет — const EMaterialValueType ResultType = LightValueType;
14746 Если (!IsFloatNumericType(LightValueType))
14748   Вызывает Errorf(TEXT("EyeAdaptationInverse expects a float numeric type for LightValue"))
14749   Возвращает INDEX_NONE
14752 Если (GetParameterType(AlphaArg) != MCT_Float)
14754   Вызывает Errorf(TEXT("EyeAdaptationInverse expects a float type for Alpha"))
14755   Возвращает INDEX_NONE
14758 Записывает в MaterialCompilationOutput.bUsesEyeAdaptation значение true
14760 Объявляет — int32 Multiplier = AddInlinedCodeChunk(MCT_Float, TEXT("EyeAdaptationInverseLookup(%s)"), *GetParameterCode(AlphaArg));
14763 Возвращает Mul(LightValueArg, Multiplier)
```

<a id="sym-1333258"></a>

## FHLSLMaterialTranslator::CheckPrimitivePropertyCompatibity

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14766 · function

```
const bool FHLSLMaterialTranslator::CheckPrimitivePropertyCompatibity(const TCHAR * ExpressionName)
```

AST · строки 14766–14776

```
14768 Объявляет — const EMaterialDomain Domain = Material->GetMaterialDomain();
14769 Если (Domain == MD_Surface || Domain == MD_Volume)
14771   Возвращает true
14774 Вызывает Errorf(TEXT("Material expression '%s' is only compatible with Surface or Volume materials."), ExpressionName)
14775 Возвращает false
```

<a id="sym-1333259"></a>

## FHLSLMaterialTranslator::GetPrimitiveProperty

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14780 · function

```
int32 FHLSLMaterialTranslator::GetPrimitiveProperty(EMaterialValueType Type,const TCHAR * ExpressionName,const TCHAR * HLSLName)
```

AST · строки 14780–14788

```
14782 Если (!CheckPrimitivePropertyCompatibity(ExpressionName))
14784   Возвращает INDEX_NONE
14787 Возвращает AddInlinedCodeChunkZeroDeriv(Type, TEXT("GetPrimitiveData(Parameters).%s"), HLSLName)
```

<a id="sym-1333260"></a>

## FHLSLMaterialTranslator::IsCurrentlyCompilingForPreviousFrame

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14791 · function

```
bool FHLSLMaterialTranslator::IsCurrentlyCompilingForPreviousFrame() const
```

AST · строки 14791–14794

```
14793 Возвращает bCompilingPreviousFrame
```

<a id="sym-1333261"></a>

## FHLSLMaterialTranslator::IsDevelopmentFeatureEnabled

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14796 · function

```
bool FHLSLMaterialTranslator::IsDevelopmentFeatureEnabled(const FName & FeatureName) const
```

AST · строки 14796–14799

```
14798 Возвращает UE::MaterialTranslatorUtils::IsDevelopmentFeatureEnabled(FeatureName, Platform, Material->GetMaterialInterface()->GetMaterial())
```

<a id="sym-1333262"></a>

## FHLSLMaterialTranslator::PrepareEnvironmentDefines

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 14801 · function

```
void FHLSLMaterialTranslator::PrepareEnvironmentDefines()
```

AST · строки 14801–15017

```
14803 Объявляет — EShaderPlatform InPlatform = GetShaderPlatform();
14804 Записывает в *EnvironmentDefines значение {}
14806 Объявляет — bool bMaterialRequestsDualSourceBlending = false;
14808 Записывает в EnvironmentDefines->bNeedsParticlePosition значение bNeedsParticlePosition || Material->ShouldGenerateSphericalParticleNormals() || bUsesSphericalParticleOpacity
14809 Записывает в EnvironmentDefines->bNeedsParticleVelocity значение bNeedsParticleVelocity || Material->IsUsedWithNiagaraMeshParticles()
14810 Записывает в EnvironmentDefines->bUseDynamicParameters значение bool(DynamicParticleParameterMask)
14811 Записывает в EnvironmentDefines->DynamicParametersMask значение DynamicParticleParameterMask
14812 Записывает в EnvironmentDefines->bNeedsParticleTime значение bNeedsParticleTime
14813 Записывает в EnvironmentDefines->bUsesParticleMotionBlur значение bUsesParticleMotionBlur
14814 Записывает в EnvironmentDefines->bNeedsParticleRandom значение bNeedsParticleRandom
14815 Записывает в EnvironmentDefines->bSphericalParticleOpacity значение bUsesSphericalParticleOpacity
14816 Записывает в EnvironmentDefines->bUseParticleSubUVs значение bUsesParticleSubUVs
14817 Записывает в EnvironmentDefines->bLightmapUVAccess значение bUsesLightmapUVs
14818 Записывает в EnvironmentDefines->bUsesAOMaterialMask значение bUsesAOMaterialMask
14819 Записывает в EnvironmentDefines->bUsesSpeedtree значение bUsesSpeedTree
14820 Записывает в EnvironmentDefines->bNeedsWorldPositionExcludingShaderOffsets значение bNeedsWorldPositionExcludingShaderOffsets
14821 Записывает в EnvironmentDefines->bNeedsParticleSize значение bNeedsParticleSize
14822 Записывает в EnvironmentDefines->bNeedsParticleSpriteRotation значение bNeedsParticleSpriteRotation
14823 Записывает в EnvironmentDefines->bNeedsSceneTextures значение MaterialCompilationOutput.bNeedsSceneTextures
14824 Записывает в EnvironmentDefines->bAlphaPropagatePostProcessInput0 значение Material->GetMaterialDomain() == MD_PostProcess && !Material->GetBlendableOutputAlpha() && MaterialCompilationOutput.IsSceneTextureUsed(PPI_PostProcessInput0)
14825 Записывает в EnvironmentDefines->bAlphaPropagateUserSceneTexture значение Material->GetMaterialDomain() == MD_PostProcess && !Material->GetBlendableOutputAlpha() && !MaterialCompilationOutput.UserSceneTextureInputs.IsEmpty()
14826 Записывает в EnvironmentDefines->UsedSceneTextures значение MaterialCompilationOutput.UsedSceneTextures
14827 Записывает в EnvironmentDefines->bUsesEyeAdaptation значение MaterialCompilationOutput.bUsesEyeAdaptation
14828 Записывает в EnvironmentDefines->bVirtualTextureOutput значение MaterialCompilationOutput.bHasRuntimeVirtualTextureOutputNode
14829 Записывает в EnvironmentDefines->bUsesPerInstanceCustomData значение MaterialCompilationOutput.bUsesPerInstanceCustomData && (Material->IsUsedWithInstancedStaticMeshes() || Material->IsUsedWithInstancedSkinnedMesh())
14830 Записывает в EnvironmentDefines->bUsesPerInstanceRandomPS значение bUsesPerInstanceRandomPS && (Material->IsUsedWithInstancedStaticMeshes() || Material->IsUsedWithInstancedSkinnedMesh())
14831 Записывает в EnvironmentDefines->bUsesPerInstanceFadeAmount значение bUsesPerInstanceFadeAmount && Material->IsUsedWithInstancedStaticMeshes()
14832 Записывает в EnvironmentDefines->bUsesVertexInterpolator значение MaterialCompilationOutput.bUsesVertexInterpolator
14833 Записывает в EnvironmentDefines->bUsesSkyAtmosphere значение bUsesSkyAtmosphere
14834 Записывает в EnvironmentDefines->bUsesVertexColor значение bUsesVertexColor
14835 Записывает в EnvironmentDefines->bUsesParticleColor значение bUsesParticleColor
14836 Записывает в EnvironmentDefines->bUsesParticleLocalToWorld значение bUsesParticleLocalToWorld
14837 Записывает в EnvironmentDefines->bUsesParticleWorldToLocal значение bUsesParticleWorldToLocal
14838 Записывает в EnvironmentDefines->bUsesInstanceLocalToWorldPS значение bUsesInstanceLocalToWorldPS
14839 Записывает в EnvironmentDefines->bUsesInstanceWorldToLocalPS значение bUsesInstanceWorldToLocalPS
14840 Записывает в EnvironmentDefines->bUsesTransformVector значение bUsesTransformVector
14841 Записывает в EnvironmentDefines->bUsesPixelDepthOffset значение bUsesPixelDepthOffset
14844 Записывает в EnvironmentDefines->bUsesWorldPositionOffset значение (bUsesWorldPositionOffset != 0)
14845 Записывает в EnvironmentDefines->bUsesDisplacement значение (bUsesDisplacement != 0)
14846 Записывает в EnvironmentDefines->bUsesEmissiveColor значение bUsesEmissiveColor
14848 Записывает в EnvironmentDefines->bUsesDistortion значение Material->IsDistorted()
14849 Записывает в EnvironmentDefines->bUsesExplicitDerivatives значение bUsesExplicitDerivatives
14850 Записывает в EnvironmentDefines->bUsesFirstPersonInterpolation значение bUsesFirstPersonInterpolation
14851 Записывает в EnvironmentDefines->bMaterialEnableTranslucencyFogging значение Material->ShouldApplyFogging()
14852 Записывает в EnvironmentDefines->bMaterialEnableTranslucencyCloudFogging значение Material->ShouldApplyCloudFogging()
14853 Записывает в EnvironmentDefines->bMaterialIsSky значение Material->IsSky()
14854 Записывает в EnvironmentDefines->bMaterialComputeFogPerPixel значение Material->ComputeFogPerPixel()
14855 Записывает в EnvironmentDefines->bMaterialFullyRough значение bIsFullyRough || Material->IsFullyRough()
14856 Записывает в EnvironmentDefines->bMaterialUsesAnisotropy значение (bUsesAnisotropy || EnumHasAnyFlags(MaterialCompilationOutput.SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::Anisotropy)) && FDataDrivenShaderPlatformInfo::GetSupportsAnisotropicMaterials(InPlatform)
14857 Записывает в EnvironmentDefines->bMaterialUsesSpecularProfile значение EnumHasAnyFlags(MaterialCompilationOutput.SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::SpecularProfile) && Substrate::IsSpecularProfileEnabled(InPlatform)
14858 Записывает в EnvironmentDefines->MaterialDecalReadMask значение MaterialCompilationOutput.UsedDBufferTextures
14859 Записывает в EnvironmentDefines->bMaterialUsesDecalLookup значение MaterialCompilationOutput.bUsesDBufferTextureLookup
14860 Записывает в EnvironmentDefines->MaterialPathTracingBufferRead значение MaterialCompilationOutput.UsedPathTracingBufferTextures
14861 Записывает в EnvironmentDefines->MaterialNeuralPostProcess значение (MaterialCompilationOutput.bUsedWithNeuralNetworks || Material->IsUsedWithNeuralNetworks()) && Material->IsPostProcessMaterial()
14862 Записывает в EnvironmentDefines->PixelDepthOffsetMode значение Material->GetPixelDepthOffsetMode()
14863 Записывает в EnvironmentDefines->NumCustomizedUVs значение Material->GetNumCustomizedUVs()
14864 Записывает в EnvironmentDefines->bMaterialEnableTranslucentLocalLightShadow значение Material->AllowTranslucentLocalLightShadow()
14865 Записывает в EnvironmentDefines->bMaterialEnableTranslucentHighQualityLocalLightShadow значение Material->GetTranslucentLocalLightShadowQuality() > 0
14866 Записывает в EnvironmentDefines->bMaterialEnableTranslucentHighQualityDirectionalLightShadow значение Material->GetTranslucentDirectionalLightShadowQuality() > 0
14869 Записывает в EnvironmentDefines->NumVirtualTextureSamples значение VTStacks.Num()
14872 Объявляет — uint32 NumVirtualTextureFeedbackRequests = 0;
14873 Цикл — for (int i = 0; i < VTStacks.Num(); ++i)
14875   Если (VTStacks[i].SampleInfo.bGenerateFeedback)
14877     Операция — ++NumVirtualTextureFeedbackRequests
14880 Записывает в EnvironmentDefines->NumVirtualTextureFeedbackRequests значение NumVirtualTextureFeedbackRequests
14881 Записывает в EnvironmentDefines->bMaterialVirtualTextureFeedback значение NumVirtualTextureFeedbackRequests > 0
14884 Вызывает EnvironmentDefines->VirtualPageTypes.SetNumUninitialized(VTStacks.Num())
14885 Цикл — for (int i = 0; i < VTStacks.Num(); ++i)
14887   Объявляет — const FMaterialVirtualTextureStack& Stack = MaterialCompilationOutput.UniformExpressionSet.VTStacks[i];
14888   Записывает в EnvironmentDefines->VirtualPageTypes[i] значение FEnvironmentDefines::LOCAL_TABLE0
14889   Если (Stack.GetNumLayers() > 4u)
14891     Обновляет EnvironmentDefines->VirtualPageTypes[i] операцией |= с FEnvironmentDefines::LOCAL_TABLE1
14893   Если (VTStacks[i].SampleInfo.bAdaptive)
14895     Обновляет EnvironmentDefines->VirtualPageTypes[i] операцией |= с FEnvironmentDefines::LOCAL_ADAPTIVE_INDIRECTION
14897   Если (VTStacks[i].SampleInfo.bMeshPaint)
14899     Обновляет EnvironmentDefines->VirtualPageTypes[i] операцией |= с FEnvironmentDefines::TABLE_MESH_PAINT
14901   Если (VTStacks[i].SampleInfo.bMaterialCache)
14903     Обновляет EnvironmentDefines->VirtualPageTypes[i] операцией |= с FEnvironmentDefines::TABLE_MATERIAL_CACHE
14905   Если (VTStacks[i].SampleInfo.bCollection)
14907     Обновляет EnvironmentDefines->VirtualPageTypes[i] операцией |= с FEnvironmentDefines::TABLE_COLLECTION
14915 Объявляет — FMaterialShadingModelField ShadingModels = GetCompiledShadingModels();
14917 Вызывает ensure(ShadingModels.IsValid())
14920 Объявляет — const bool bSingleLayerWaterUsesSimpleShading = FDataDrivenShaderPlatformInfo::GetWaterUsesSimpleForwardShading(InPlatform) && IsForwardShadingEnabled(InPlatform);
14922 Записывает в EnvironmentDefines->bSingleLayerWaterShadingQuality значение (ShadingModels.HasShadingModel(MSM_SingleLayerWater) && bSingleLayerWaterUsesSimpleShading)
14924 Если (ShadingModels.IsLit())
14926   Записывает в EnvironmentDefines->bShadingModelsIsLit значение true
14928   Объявляет — int NumSetMaterials = 0;
14930   Цикл — for (int i = 0; i < MSM_NUM; ++i)
14932     Если (ShadingModels.HasShadingModel((EMaterialShadingModel)i))
14934       Обновляет EnvironmentDefines->MaterialShadingModelEnabled операцией |= с 1 << i
14935       Операция — ++NumSetMaterials
14939   Записывает в EnvironmentDefines->bMaterialSubsurfaceProfileUseCurvature значение ShadingModels.HasShadingModel(MSM_SubsurfaceProfile) && bUsesCurvature
14940   Записывает в EnvironmentDefines->bMaterialShadingModelEyeUseCurvature значение ShadingModels.HasShadingModel(MSM_Eye) && bUsesCurvature
14941   Записывает в EnvironmentDefines->bDisableForwardLocalLights значение ShadingModels.HasShadingModel(MSM_SingleLayerWater) && FDataDrivenShaderPlatformInfo::GetRequiresDisableForwardLocalLights(Platform)
14943   Объявляет — const bool bIsWaterDistanceFieldShadowEnabled = IsWaterDistanceFieldShadowEnabled(InPlatform);
14944   Объявляет — const bool bIsWaterVSMFilteringEnabled = IsWaterVirtualShadowMapFilteringEnabled(InPlatform);
14945   Записывает в EnvironmentDefines->bSingleLayerWaterSeparatedMainLight значение (ShadingModels.HasShadingModel(MSM_SingleLayerWater) && (bIsWaterDistanceFieldShadowEnabled || bIsWaterVSMFilteringEnabled))
14946   Записывает в EnvironmentDefines->bMaterialSingleShadingModel значение (NumSetMaterials == 1)
14948   Вызывает ensure(NumSetMaterials != 0)
14949   Если (NumSetMaterials == 0)
14952     Вызывает UE_LOGF(LogMaterial, Warning, "Unknown material shading model(s). Setting to MSM_DefaultLit")
14953     Обновляет EnvironmentDefines->MaterialShadingModelEnabled операцией |= с 1 << MSM_DefaultLit
14956 Иначе
14959   Записывает в EnvironmentDefines->bMaterialSingleShadingModel значение true
14960   Обновляет EnvironmentDefines->MaterialShadingModelEnabled операцией |= с 1 << MSM_Unlit
14963 Если (Material->GetMaterialDomain() == MD_Volume)
14965   Объявляет — TArray<const UMaterialExpressionVolumetricAdvancedMaterialOutput*> VolumetricAdvancedExpressions;
14966   Вызывает Material->GetMaterialInterface()->GetMaterial()->GetAllExpressionsOfType(VolumetricAdvancedExpressions)
14967   Если (VolumetricAdvancedExpressions.Num() > 0)
14969     Если (VolumetricAdvancedExpressions.Num() > 1)
14971       Вызывает UE_LOGF(LogMaterial, Fatal, "Only a single UMaterialExpressionVolumetricAdvancedMaterialOutput node is supported.")
14974     Записывает в EnvironmentDefines->bMaterialVolumetricAdvanced значение true
14976     Объявляет — const UMaterialExpressionVolumetricAdvancedMaterialOutput* VolumetricAdvancedNode = VolumetricAdvancedExpressions[0];
14977     Записывает в EnvironmentDefines->bMaterialVolumetricAdvancedPhasePerSample значение VolumetricAdvancedNode->GetEvaluatePhaseOncePerSample()
14979     Записывает в EnvironmentDefines->bMaterialVolumetricAdvancedGreyscaleMaterial значение VolumetricAdvancedNode->bGrayScaleMaterial
14980     Записывает в EnvironmentDefines->bMaterialVolumetricAdvancedRaymarchVolumeShadow значение VolumetricAdvancedNode->bRayMarchVolumeShadow
14981     Записывает в EnvironmentDefines->bMaterialVolumetricAdvancedClampMultiscatteringContribution значение VolumetricAdvancedNode->bClampMultiScatteringContribution
14982     Записывает в EnvironmentDefines->MaterialVolumetricAdvancedMultiscatteringOctaveCount значение VolumetricAdvancedNode->GetMultiScatteringApproximationOctaveCount()
14983     Записывает в EnvironmentDefines->bMaterialVolumetricAdvancedConservativeDensity значение VolumetricAdvancedNode->ConservativeDensity.IsConnected()
14984     Записывает в EnvironmentDefines->bMaterialVolumetricAdvancedOverrideAmbientOcclusion значение Material->HasAmbientOcclusionConnected() || SubstrateTranslatorData.bSubstrateWritesAmbientOcclusion
14985     Записывает в EnvironmentDefines->bMaterialVolumetricAdvancedAdvancedGroundContribution значение VolumetricAdvancedNode->bGroundContribution
14988   Объявляет — TArray<const UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput*> EmptySpaceSkippingOutputExpressions;
14989   Вызывает Material->GetMaterialInterface()->GetMaterial()->GetAllExpressionsOfType(EmptySpaceSkippingOutputExpressions)
14990   Если (EmptySpaceSkippingOutputExpressions.Num() > 0)
14992     Если (VolumetricAdvancedExpressions.Num() > 1)
14994       Вызывает UE_LOGF(LogMaterial, Fatal, "Only a single UMaterialExpressionEmptySpaceSkippingOutput node is supported.")
14996     Записывает в EnvironmentDefines->bMaterialVolumetricCloudEmptySpaceSkippingOutput значение true
15001 Обновляет bMaterialRequestsDualSourceBlending операцией |= с SubstrateTranslatorData.bMaterialIsSubstrate && Material->GetBlendMode() == EBlendMode::BLEND_TranslucentColoredTransmittance
15004 Записывает в EnvironmentDefines->bDualSourceColorBlendingEnabled значение Material->IsDualBlendingEnabled()
15007 Объявляет — FString DescriptionStringCommentForDebug;
15008 Вызывает SubstrateTranslatorData.GenerateMaterialCompilationOutputAndDefines( bOpacityPropertyIsUsed, (int32)GetSubstrateMaterialExportType(), (int32)GetSubstrateMaterialExportContext(), (int32)GetSubstrateMaterialExportLegacyBlendMode(), DescriptionStringCommentForDebug, EnvironmentDefines.Get() ? &EnvironmentDefines.Get()->SubstrateDefines : nullptr)
15013 Обновляет ResourcesString операцией += с DescriptionStringCommentForDebug
15015 Записывает в EnvironmentDefines->bTextureSampleDebug значение IsDebugTextureSampleEnabled()
15016 Записывает в EnvironmentDefines->ParameterCollections значение ParameterCollections
```

<a id="sym-1333263"></a>

## FHLSLMaterialTranslator::AsyncQueryDDC

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15019 · function

```
void FHLSLMaterialTranslator::AsyncQueryDDC(UE::DerivedData::FRequestOwner & DDCRequestOwner,FSharedBuffer & EnvironmentDefinesBuffer)
```

AST с фрагментами · строки 15019–15077

```
15023 Объявляет — UE::DerivedData::FCacheKey CacheKey{ MaterialTranslationDDCBucket, DDCKeyHash };
15024 Объявляет — UE::DerivedData::FCacheGetRequest Request;
15025 Записывает в Request.Name значение Material->GetMaterialInterface()->GetName()
15026 Записывает в Request.Key значение CacheKey
15027 Записывает в Request.Policy значение UE::DerivedData::ECachePolicy::Default
15029 Вызывает UE::DerivedData::GetCache().Get( { Request }, DDCRequestOwner, [&](UE::DerivedData::FCacheGetResponse&& Response) { // If the request was't canceled it means it came back with an answer. Mark the query complete.
			if (Response.Status != UE::DerivedData::EStatus::Canceled)
			{
				DDCQueryCompleted = true;
			}

			// If the status isn't Ok, the request either missed or was canceled. if (Response.Status != UE::DerivedData::EStatus::Ok) { return; } // Try fetching the translation results from the DDC using the generated key hash FSharedBuffer MaterialCompilationOutputBuffer = Response.Record.GetValue(MaterialCompilationOutputId).GetData().Decompress(); FSharedBuffer TranslationResultsBuffer = Response.Record.GetValue(MaterialResultsOutputId).GetData().Decompress(); EnvironmentDefinesBuffer = Response.Record.GetValue(EnvironmentDefinesId).GetData().Decompress(); // Load the results if we hit the cache. if (MaterialCompilationOutputBuffer.IsNull() || TranslationResultsBuffer.IsNull() || EnvironmentDefinesBuffer.IsNull()) { return; } STAT(double SerializeTime = FPlatformTime::Seconds()); // Read the material compilation output FShaderMapPointerTable PointerTable; FPlatformTypeLayoutParameters LayoutParams; LayoutParams.InitializeForPlatform(GetTargetPlatform()); FMemoryReaderView MaterialCompilationOutputReader{ TArrayView<uint8>{ (uint8*)MaterialCompilationOutputBuffer.GetData(), (int)MaterialCompilationOutputBuffer.GetSize() } }; FMemoryImageObject LoadedContent = FMemoryImageResult::LoadFromArchive(MaterialCompilationOutputReader, StaticGetTypeLayoutDesc<FMaterialCompilationOutput>(), &PointerTable, LayoutParams); DDCMaterialCompilationOutput = *(FMaterialCompilationOutput*)LoadedContent.Object; // Read the array of material string parameters FMemoryReaderView ResultsMemoryReader{ TArrayView<uint8>{ (uint8*)TranslationResultsBuffer.GetData(), (int)TranslationResultsBuffer.GetSize() } }; ResultsMemoryReader << MaterialSourceTemplateParams; STAT(DDCRequestSerializeTime = FPlatformTime::Seconds() - SerializeTime); // The DDC request hit the cache and usable data was retrieved from it. DDCQueryHit = true; } )
```

<a id="sym-1333264"></a>

## FHLSLMaterialTranslator::AsyncQueryDDC::__anon261259150e02

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15033 · function

```
FHLSLMaterialTranslator::AsyncQueryDDC::__anon261259150e02(UE::DerivedData::FCacheGetResponse&& Response)
```

Лямбда AST с фрагментами · строки 15033–15075

```
15032 Захват лямбды — [&]
15035 Если (Response.Status != UE::DerivedData::EStatus::Canceled)
15037   Записывает в DDCQueryCompleted значение true
15041 Если (Response.Status != UE::DerivedData::EStatus::Ok)
15043   Завершает вызов без значения
15047 Объявляет — FSharedBuffer MaterialCompilationOutputBuffer = Response.Record.GetValue(MaterialCompilationOutputId).GetData().Decompress();
15048 Объявляет — FSharedBuffer TranslationResultsBuffer = Response.Record.GetValue(MaterialResultsOutputId).GetData().Decompress();
15049 Записывает в EnvironmentDefinesBuffer значение Response.Record.GetValue(EnvironmentDefinesId).GetData().Decompress()
15052 Если (MaterialCompilationOutputBuffer.IsNull() || TranslationResultsBuffer.IsNull() || EnvironmentDefinesBuffer.IsNull())
15054   Завершает вызов без значения
15057 Фрагмент с неоднозначным синтаксисом — STAT(double SerializeTime = FPlatformTime::Seconds())
15057 Операция — ;
15060 Объявляет — FShaderMapPointerTable PointerTable;
15061 Объявляет — FPlatformTypeLayoutParameters LayoutParams;
15062 Вызывает LayoutParams.InitializeForPlatform(GetTargetPlatform())
15063 Объявляет — FMemoryReaderView MaterialCompilationOutputReader{ TArrayView<uint8>{ (uint8*)MaterialCompilationOutputBuffer.GetData(), (int)MaterialCompilationOutputBuffer.GetSize() } };
15064 Объявляет — FMemoryImageObject LoadedContent = FMemoryImageResult::LoadFromArchive(MaterialCompilationOutputReader, StaticGetTypeLayoutDesc<FMaterialCompilationOutput>(), &PointerTable, LayoutParams);
15065 Записывает в DDCMaterialCompilationOutput значение *(FMaterialCompilationOutput*)LoadedContent.Object
15068 Объявляет — FMemoryReaderView ResultsMemoryReader{ TArrayView<uint8>{ (uint8*)TranslationResultsBuffer.GetData(), (int)TranslationResultsBuffer.GetSize() } };
15069 Операция — ResultsMemoryReader << MaterialSourceTemplateParams
15071 Вызывает STAT(DDCRequestSerializeTime = FPlatformTime::Seconds() - SerializeTime)
15074 Записывает в DDCQueryHit значение true
```

<a id="sym-1333265"></a>

## FHLSLMaterialTranslator::PushResultsToDDC

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15079 · function

```
void FHLSLMaterialTranslator::PushResultsToDDC()
```

AST · строки 15079–15118

```
15081 Объявляет — UE::DerivedData::FCacheKey CacheKey{ MaterialTranslationDDCBucket, DDCKeyHash };
15082 Объявляет — UE::DerivedData::FCacheRecordBuilder RecordBuilder{ CacheKey };
15085 Объявляет — FBufferArchive MaterialCompilationOutputBuffer;
15086 Объявляет — FShaderMapPointerTable PointerTable;
15088 Объявляет — FMemoryImage MemoryImage;
15089 Записывает в MemoryImage.PrevPointerTable значение &PointerTable
15090 Записывает в MemoryImage.PointerTable значение &PointerTable
15091 Вызывает MemoryImage.TargetLayoutParameters.InitializeForArchive(MaterialCompilationOutputBuffer)
15093 Объявляет — FMemoryImageWriter Writer(MemoryImage);
15094 Вызывает Writer.WriteRootObject(&MaterialCompilationOutput, StaticGetTypeLayoutDesc<FMaterialCompilationOutput>())
15096 Объявляет — FMemoryImageResult MemoryImageResult;
15097 Вызывает MemoryImage.Flatten(MemoryImageResult, true)
15098 Вызывает MemoryImageResult.SaveToArchive(MaterialCompilationOutputBuffer)
15099 Вызывает RecordBuilder.AddValue(MaterialCompilationOutputId, FSharedBuffer::MakeView(MaterialCompilationOutputBuffer.GetData(), MaterialCompilationOutputBuffer.Num()))
15102 Объявляет — FBufferArchive ResultsBuffer;
15103 Операция — ResultsBuffer << MaterialSourceTemplateParams
15104 Вызывает RecordBuilder.AddValue(MaterialResultsOutputId, FSharedBuffer::MakeView(ResultsBuffer.GetData(), ResultsBuffer.Num()))
15107 Объявляет — FBufferArchive EnvironmentDefinesBuffer;
15108 Объявляет — FObjectAndNameAsStringProxyArchive EnvironmentDefinesBufferProxy{ EnvironmentDefinesBuffer, true };
15109 Вызывает EnvironmentDefines->Serialize(EnvironmentDefinesBufferProxy)
15110 Вызывает RecordBuilder.AddValue(EnvironmentDefinesId, FSharedBuffer::MakeView(EnvironmentDefinesBuffer.GetData(), EnvironmentDefinesBuffer.Num()))
15113 Объявляет — UE::DerivedData::FRequestOwner RequestOwner{ UE::DerivedData::EPriority::Normal };
15114 Объявляет — UE::DerivedData::ECachePolicy Policy = UE::DerivedData::ECachePolicy::Default;
15115 Объявляет — UE::DerivedData::FCachePutRequest Request{ { Material->GetMaterialInterface()->GetName() }, RecordBuilder.Build(), Policy };
15116 Вызывает UE::DerivedData::GetCache().Put({ Request }, RequestOwner)
15117 Вызывает RequestOwner.KeepAlive()
```

<a id="sym-1333266"></a>

## GetSwizzleFromOffset

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15120 · function

```
FString GetSwizzleFromOffset(const FMaterialCacheLayer & Layer,EMaterialCacheAttribute Attribute,bool bIsStore)
```

AST · строки 15120–15149

```
15122 Объявляет — uint8 Offset = GetMaterialCacheLayerAttributeSwizzleOffset(Layer, Attribute, bIsStore);
15123 Объявляет — uint8 ComponentCount = GetMaterialCacheAttributeComponentCount(Attribute, bIsStore);
15125 Объявляет — FString Swizzle;
15126 Цикл — for (uint8 i = 0; i < ComponentCount; i++)
15128   Выбор ветви — switch (Offset++)
15130     Ветка default
15131       Вызывает checkf(false, TEXT("Invalid offset"))
15132       Возвращает Swizzle
15133     Ветка 0
15134       Обновляет Swizzle операцией += с TEXT("x")
15135       Выходит из ближайшего цикла или switch — break;
15136     Ветка 1
15137       Обновляет Swizzle операцией += с TEXT("y")
15138       Выходит из ближайшего цикла или switch — break;
15139     Ветка 2
15140       Обновляет Swizzle операцией += с TEXT("z")
15141       Выходит из ближайшего цикла или switch — break;
15142     Ветка 3
15143       Обновляет Swizzle операцией += с TEXT("w")
15144       Выходит из ближайшего цикла или switch — break;
15148 Возвращает Swizzle
```

<a id="sym-1333267"></a>

## FHLSLMaterialTranslator::GenerateMaterialCacheSource

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15151 · function

```
void FHLSLMaterialTranslator::GenerateMaterialCacheSource()
```

AST · строки 15151–15699

```
15154 Объявляет — FString GeneratedTypes;
15155 Объявляет — FString GeneratedCommon;
15156 Объявляет — FString GeneratedPass;
15159 Если (!Material->SamplesMaterialCache() && !Material->IsDefaultMaterial())
15161   Вызывает MaterialSourceTemplateParams.Add({ TEXT("material_cache_types"), GeneratedTypes })
15162   Вызывает MaterialSourceTemplateParams.Add({ TEXT("material_cache_common"), GeneratedCommon })
15163   Вызывает MaterialSourceTemplateParams.Add({ TEXT("material_cache_pass"), GeneratedPass })
15164   Завершает вызов без значения
15169 Если (MaterialCacheTags.IsEmpty())
15171   Объявляет — FMaterialCacheTag Tag;
15172   Вызывает PackMaterialCacheAttributeLayers(DefaultMaterialCacheAttributes, Tag.Layers)
15173   Вызывает MaterialCacheTags.Add(FGuid(), Tag)
15177 Перебор — for (auto&& [Guid, Tag] : MaterialCacheTags)
15180   Объявляет — FString Postfix = FString::Printf(TEXT("%d"), Tag.StackIndex);
15185   Обновляет GeneratedTypes операцией += с FString::Printf(TEXT("struct FMaterialCacheABuffer_%s\n"), *Postfix)
15186   Обновляет GeneratedTypes операцией += с TEXT("{\n")
15188   Обновляет GeneratedTypes операцией += с TEXT("\tfloat Weight;\n")
15189   Обновляет GeneratedTypes операцией += с TEXT("\tbool Clipped;\n")
15192   Объявляет — uint32 LocalCounter = 0;
15195   Цикл — for (int32 i = 0; i < Tag.Layers.Num(); i++)
15197     Объявляет — const FMaterialCacheLayer& Layer = Tag.Layers[i];
15199     Перебор — for (EMaterialCacheAttribute Attribute : Layer.Attributes)
15201       Обновляет GeneratedTypes операцией += с FString::Printf( TEXT("\tfloat%u %s;\n"), GetMaterialCacheAttributeComponentCount(Attribute, false), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(Attribute), LocalCounter++) )
15209   Обновляет GeneratedTypes операцией += с TEXT("};\n\n")
15215   Обновляет GeneratedCommon операцией += с FString::Printf(TEXT("FMaterialCacheABuffer_%s DefaultMaterialCacheABuffer_%s()\n"), *Postfix, *Postfix)
15216   Обновляет GeneratedCommon операцией += с TEXT("{\n")
15217   Обновляет GeneratedCommon операцией += с FString::Printf(TEXT("\tFMaterialCacheABuffer_%s ABuffer = (FMaterialCacheABuffer_%s)0;\n"), *Postfix, *Postfix)
15218   Обновляет GeneratedCommon операцией += с TEXT("\tABuffer.Weight = 1.0f;\n")
15221   Объявляет — uint32 LocalCounter = 0;
15223   Цикл — for (int32 i = 0; i < Tag.Layers.Num(); i++)
15225     Объявляет — const FMaterialCacheLayer& Layer = Tag.Layers[i];
15227     Перебор — for (EMaterialCacheAttribute Attribute : Layer.Attributes)
15229       Объявляет — FString DefaultValue;
15231       Если (Attribute == EMaterialCacheAttribute::Normal)
15233         Записывает в DefaultValue значение TEXT("float3(0, 0, 1)")
15237       Если (DefaultValue.IsEmpty())
15239         Операция — LocalCounter++
15240         Переходит к следующей итерации — continue;
15243       Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = %s;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(Attribute), LocalCounter++), *DefaultValue )
15251   Обновляет GeneratedCommon операцией += с TEXT("\treturn ABuffer;\n")
15252   Обновляет GeneratedCommon операцией += с TEXT("}\n\n")
15258   Объявляет — FString ParameterStack;
15262   Цикл — for (int32 i = 0; i < Tag.Layers.Num(); i++)
15264     Если (i != 0)
15266       Обновляет ParameterStack операцией += с TEXT(", ")
15269     Обновляет ParameterStack операцией += с FString::Printf(TEXT("float4 Layer%i"), i)
15272   Обновляет GeneratedCommon операцией += с FString::Printf(TEXT("FMaterialCacheABuffer_%s UnpackMaterialCacheABuffer_%s(%s)\n"), *Postfix, *Postfix, *ParameterStack)
15273   Обновляет GeneratedCommon операцией += с TEXT("{\n")
15274   Обновляет GeneratedCommon операцией += с FString::Printf(TEXT("\tFMaterialCacheABuffer_%s ABuffer = (FMaterialCacheABuffer_%s)0;\n"), *Postfix, *Postfix)
15277   Объявляет — uint32 LocalCounter = 0;
15279   Цикл — for (int32 i = 0; i < Tag.Layers.Num(); i++)
15281     Объявляет — const FMaterialCacheLayer& Layer = Tag.Layers[i];
15284     Если (Layer.bYCoCg)
15286       Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = VirtualTextureUnpackBaseColorYCoCg(Layer%i.xyzw);\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(Layer.Attributes[0]), LocalCounter++), i )
15292       Вызывает check(Layer.Attributes.Num() == 1)
15293       Переходит к следующей итерации — continue;
15296     Если (Layer.Identity == EMaterialCacheAttributeIdentity::None)
15298       Перебор — for (EMaterialCacheAttribute Attribute : Layer.Attributes)
15300         Объявляет — FString Value = FString::Printf(TEXT("Layer%i.%s"), i, *GetSwizzleFromOffset(Layer, Attribute, true));
15302         Выбор ветви — switch (Attribute)
15304           Ветка default
15305             Выходит из ближайшего цикла или switch — break;
15306           Ветка EMaterialCacheAttribute::Normal
15307             Записывает в Value значение FString::Printf(TEXT("OctahedronToUnitVector(%s * 2.0f - 1.0f)"), *Value)
15308             Выходит из ближайшего цикла или switch — break;
15311         Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = %s;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(Attribute), LocalCounter++), *Value )
15318     Иначе
15320       Выбор ветви — switch (Layer.Identity)
15322         Ветка default
15324           Вызывает checkNoEntry()
15325           Выходит из ближайшего цикла или switch — break;
15327         Ветка EMaterialCacheAttributeIdentity::BaseColorRoughness
15329           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.xyz;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::BaseColor), LocalCounter++), i )
15335           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.w;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Roughness), LocalCounter++), i )
15340           Выходит из ближайшего цикла или switch — break;
15342         Ветка EMaterialCacheAttributeIdentity::NormalSpecularOpacity
15344           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = OctahedronToUnitVector(Layer%i.xy * 2.0f - 1.0f);\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Normal), LocalCounter++), i )
15350           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.z;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Specular), LocalCounter++), i )
15356           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.w;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Opacity), LocalCounter++), i )
15361           Выходит из ближайшего цикла или switch — break;
15363         Ветка EMaterialCacheAttributeIdentity::SpecularRoughnessMetallicOpacity
15365           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.x;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Specular), LocalCounter++), i )
15371           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.y;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Roughness), LocalCounter++), i )
15377           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.z;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Metallic), LocalCounter++), i )
15383           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.w;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Opacity), LocalCounter++), i )
15388           Выходит из ближайшего цикла или switch — break;
15390         Ветка EMaterialCacheAttributeIdentity::MetallicWorldPositionOffset
15392           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.x;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Metallic), LocalCounter++), i )
15398           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.yzw;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::WorldPosition), LocalCounter++), i )
15403           Выходит из ближайшего цикла или switch — break;
15405         Ветка EMaterialCacheAttributeIdentity::RoughnessMetallic
15407           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.x;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Roughness), LocalCounter++), i )
15413           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.y;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Metallic), LocalCounter++), i )
15418           Выходит из ближайшего цикла или switch — break;
15420         Ветка EMaterialCacheAttributeIdentity::Displacement
15422           Обновляет GeneratedCommon операцией += с FString::Printf( TEXT("\tABuffer.%s = Layer%i.x;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Displacement), LocalCounter++), i )
15427           Выходит из ближайшего цикла или switch — break;
15433   Обновляет GeneratedCommon операцией += с TEXT("\treturn ABuffer;\n")
15434   Обновляет GeneratedCommon операцией += с TEXT("}\n\n")
15440   Обновляет GeneratedPass операцией += с FString::Printf(TEXT("FMaterialCacheABuffer_%s GetABufferFromMaterialInputs_%s(in FPixelMaterialInputs PixelMaterialInputs)\n"), *Postfix, *Postfix)
15441   Обновляет GeneratedPass операцией += с TEXT("{\n")
15443   Обновляет GeneratedPass операцией += с FString::Printf(TEXT("\tFMaterialCacheABuffer_%s ABuffer = (FMaterialCacheABuffer_%s)0;\n"), *Postfix, *Postfix)
15444   Обновляет GeneratedPass операцией += с TEXT("\tABuffer.Weight = 1.0f;\n")
15447   Объявляет — uint32 LocalCounter = 0;
15449   Цикл — for (int32 i = 0; i < Tag.Layers.Num(); i++)
15451     Объявляет — const FMaterialCacheLayer& Layer = Tag.Layers[i];
15453     Перебор — for (EMaterialCacheAttribute Attribute : Layer.Attributes)
15455       Объявляет — FString Value;
15456       Выбор ветви — switch (Attribute)
15458         Ветка EMaterialCacheAttribute::BaseColor
15459           Записывает в Value значение TEXT("saturate(PixelMaterialInputs.BaseColor)")
15460           Выходит из ближайшего цикла или switch — break;
15461         Ветка EMaterialCacheAttribute::Normal
15462           Записывает в Value значение TEXT("normalize(PixelMaterialInputs.Normal)")
15463           Выходит из ближайшего цикла или switch — break;
15464         Ветка EMaterialCacheAttribute::Roughness
15465           Записывает в Value значение TEXT("saturate(PixelMaterialInputs.Roughness)")
15466           Выходит из ближайшего цикла или switch — break;
15467         Ветка EMaterialCacheAttribute::Specular
15468           Записывает в Value значение TEXT("saturate(PixelMaterialInputs.Specular)")
15469           Выходит из ближайшего цикла или switch — break;
15470         Ветка EMaterialCacheAttribute::Metallic
15471           Записывает в Value значение TEXT("saturate(PixelMaterialInputs.Metallic)")
15472           Выходит из ближайшего цикла или switch — break;
15473         Ветка EMaterialCacheAttribute::Displacement
15474           Записывает в Value значение TEXT("saturate(PixelMaterialInputs.Displacement)")
15475           Выходит из ближайшего цикла или switch — break;
15476         Ветка EMaterialCacheAttribute::Opacity
15477         Ветка EMaterialCacheAttribute::WorldPosition
15478         Ветка EMaterialCacheAttribute::WorldHeight
15479         Ветка EMaterialCacheAttribute::Mask
15480         Ветка EMaterialCacheAttribute::Float
15481           Операция — LocalCounter++
15482           Переходит к следующей итерации — continue;
15485       Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tABuffer.%s = %s;\n"), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(Attribute), LocalCounter++), *Value )
15493   Обновляет GeneratedPass операцией += с TEXT("\treturn ABuffer;\n")
15494   Обновляет GeneratedPass операцией += с TEXT("}\n\n")
15501   Обновляет GeneratedPass операцией += с FString::Printf(TEXT("FMaterialCacheABuffer_%s LoadMaterialCacheABufferPixel_%s(uint3 PhysicalLocation, uint2 PagePixel)\n"), *Postfix, *Postfix)
15502   Обновляет GeneratedPass операцией += с TEXT("{\n")
15503   Обновляет GeneratedPass операцией += с TEXT("\tPhysicalLocation.xy += PagePixel;\n")
15505   Объявляет — FString ArgumentStack;
15507   Цикл — for (int32 i = 0; i < Tag.Layers.Num(); i++)
15509     Если (i != 0)
15511       Обновляет ArgumentStack операцией += с TEXT(", ")
15514     Обновляет ArgumentStack операцией += с FString::Printf(TEXT("MaterialCachePass.RWABuffer_%i[PhysicalLocation]"), i)
15517   Обновляет GeneratedPass операцией += с FString::Printf(TEXT("\treturn UnpackMaterialCacheABuffer_%s(%s);\n"), *Postfix, *ArgumentStack)
15518   Обновляет GeneratedPass операцией += с TEXT("}\n\n")
15525   Обновляет GeneratedPass операцией += с FString::Printf(TEXT("void StoreMaterialCacheABufferPixel_%s(in FMaterialCacheABuffer_%s ABuffer, uint3 PhysicalLocation, uint2 PagePixel)\n"), *Postfix, *Postfix)
15526   Обновляет GeneratedPass операцией += с TEXT("{\n")
15528   Обновляет GeneratedPass операцией += с TEXT("\tPhysicalLocation.xy += PagePixel;\n")
15531   Объявляет — uint32 LocalCounter = 0;
15533   Цикл — for (int32 i = 0; i < Tag.Layers.Num(); i++)
15535     Объявляет — const FMaterialCacheLayer& Layer = Tag.Layers[i];
15537     Обновляет GeneratedPass операцией += с FString::Printf(TEXT("\tfloat4 Layer%i = 0;\n"), i)
15539     Если (Layer.Identity == EMaterialCacheAttributeIdentity::None)
15541       Перебор — for (EMaterialCacheAttribute Attribute : Layer.Attributes)
15543         Объявляет — FString Value = FString::Printf(TEXT("ABuffer.%s%u"), *GetMaterialCacheAttributeDecoration(Attribute), LocalCounter++);
15545         Выбор ветви — switch (Attribute)
15547           Ветка default
15548             Выходит из ближайшего цикла или switch — break;
15549           Ветка EMaterialCacheAttribute::Normal
15550             Записывает в Value значение FString::Printf(TEXT("UnitVectorToOctahedron(%s.xyz) * 0.5f + 0.5f"), *Value)
15551             Выходит из ближайшего цикла или switch — break;
15554         Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tLayer%u.%s = %s;\n"), i, *GetSwizzleFromOffset(Layer, Attribute, true), *Value )
15562     Иначе
15564       Выбор ветви — switch (Layer.Identity)
15566         Ветка default
15568           Вызывает checkNoEntry()
15569           Выходит из ближайшего цикла или switch — break;
15571         Ветка EMaterialCacheAttributeIdentity::BaseColorRoughness
15573           Объявляет — int32 BaseColorIndex = LocalCounter++;
15574           Объявляет — int32 RoughnessIndex = LocalCounter++;
15576           Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tLayer%u = float4(ABuffer.%s, ABuffer.%s);\n"), i, *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::BaseColor), BaseColorIndex), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Roughness), RoughnessIndex) )
15582           Выходит из ближайшего цикла или switch — break;
15584         Ветка EMaterialCacheAttributeIdentity::NormalSpecularOpacity
15586           Объявляет — int32 NormalIndex = LocalCounter++;
15587           Объявляет — int32 SpecularIndex = LocalCounter++;
15588           Объявляет — int32 OpacityIndex = LocalCounter++;
15590           Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tLayer%u = float4(UnitVectorToOctahedron(ABuffer.%s.xyz) * 0.5f + 0.5f, ABuffer.%s, ABuffer.%s);\n"), i, *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Normal), NormalIndex), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Specular), SpecularIndex), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Opacity), OpacityIndex) )
15597           Выходит из ближайшего цикла или switch — break;
15599         Ветка EMaterialCacheAttributeIdentity::SpecularRoughnessMetallicOpacity
15601           Объявляет — int32 SpecularIndex = LocalCounter++;
15602           Объявляет — int32 RoughnessIndex = LocalCounter++;
15603           Объявляет — int32 MetallicIndex = LocalCounter++;
15604           Объявляет — int32 OpacityIndex = LocalCounter++;
15606           Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tLayer%u = float4(ABuffer.%s, ABuffer.%s, ABuffer.%s, ABuffer.%s);\n"), i, *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Specular), SpecularIndex), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Roughness), RoughnessIndex), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Metallic), MetallicIndex), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Opacity), OpacityIndex) )
15614           Выходит из ближайшего цикла или switch — break;
15616         Ветка EMaterialCacheAttributeIdentity::MetallicWorldPositionOffset
15618           Объявляет — int32 MetallicIndex = LocalCounter++;
15619           Объявляет — int32 PositionIndex = LocalCounter++;
15621           Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tLayer%u = float4(ABuffer.%s, ABuffer.%s);\n"), i, *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Metallic), MetallicIndex), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::WorldPosition), PositionIndex) )
15627           Выходит из ближайшего цикла или switch — break;
15629         Ветка EMaterialCacheAttributeIdentity::RoughnessMetallic
15631           Объявляет — int32 RoughnessIndex = LocalCounter++;
15632           Объявляет — int32 MetallicIndex = LocalCounter++;
15634           Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tLayer%u = float4(ABuffer.%s, ABuffer.%s, 0, 0);\n"), i, *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Roughness), RoughnessIndex), *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Metallic), MetallicIndex) )
15640           Выходит из ближайшего цикла или switch — break;
15642         Ветка EMaterialCacheAttributeIdentity::Displacement
15644           Объявляет — int32 DisplacementIndex = LocalCounter++;
15646           Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tLayer%u = float4(ABuffer.%s, 0, 0, 0);\n"), i, *FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(EMaterialCacheAttribute::Displacement), DisplacementIndex) )
15651           Выходит из ближайшего цикла или switch — break;
15656     Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tMaterialCachePass.RWABuffer_%i[PhysicalLocation] = Layer%u;\n"), i, i )
15662   Обновляет GeneratedPass операцией += с TEXT("}\n\n")
15668   Обновляет GeneratedPass операцией += с FString::Printf(TEXT("FMaterialCacheABuffer_%s BlendMaterialCacheFixedFunctionLerp_%s(in FMaterialCacheABuffer_%s Bottom, in FMaterialCacheABuffer_%s Top, float Weight)\n"), *Postfix, *Postfix, *Postfix, *Postfix)
15669   Обновляет GeneratedPass операцией += с TEXT("{\n")
15670   Обновляет GeneratedPass операцией += с FString::Printf(TEXT("\tFMaterialCacheABuffer_%s Out = (FMaterialCacheABuffer_%s)0;\n"), *Postfix, *Postfix)
15673   Объявляет — uint32 LocalCounter = 0;
15675   Цикл — for (int32 i = 0; i < Tag.Layers.Num(); i++)
15677     Объявляет — const FMaterialCacheLayer& Layer = Tag.Layers[i];
15679     Перебор — for (EMaterialCacheAttribute Attribute : Layer.Attributes)
15681       Объявляет — FString Name = FString::Printf(TEXT("%s%u"), *GetMaterialCacheAttributeDecoration(Attribute), LocalCounter++);
15683       Обновляет GeneratedPass операцией += с FString::Printf( TEXT("\tOut.%s = lerp(Bottom.%s, Top.%s, Weight);\n"), *Name, *Name, *Name )
15690   Обновляет GeneratedPass операцией += с TEXT("\treturn Out;\n")
15691   Обновляет GeneratedPass операцией += с TEXT("}\n\n")
15696 Вызывает MaterialSourceTemplateParams.Add({ TEXT("material_cache_types"), GeneratedTypes })
15697 Вызывает MaterialSourceTemplateParams.Add({ TEXT("material_cache_common"), GeneratedCommon })
15698 Вызывает MaterialSourceTemplateParams.Add({ TEXT("material_cache_pass"), GeneratedPass })
```

<a id="sym-1333268"></a>

## FHLSLMaterialTranslator::PrepareMaterialSourceStringParameters

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15701 · function

```
void FHLSLMaterialTranslator::PrepareMaterialSourceStringParameters()
```

AST с фрагментами · строки 15701–15904

```
15703 Вызывает MaterialSourceTemplateParams.Empty()
15704 Вызывает MaterialSourceTemplateParams.Reserve(FMaterialSourceTemplate::Get().GetTemplate(GetShaderPlatform()).GetNumNamedParameters())
15707 Объявляет — FString VertexInterpolatorsOffsetsDefinition;
15708 Объявляет — TArray<uint32> UsedTexCoordIndices;
15709 Объявляет — TBitArray<> FinalAllocatedCoords = GetVertexInterpolatorsOffsets(VertexInterpolatorsOffsetsDefinition, UsedTexCoordIndices);
15710 Объявляет — const uint32 NumUserVertexTexCoords = GetNumUserVertexTexCoords();
15711 Объявляет — const uint32 NumUserTexCoords = GetNumUserTexCoords();
15712 Объявляет — const uint32 NumCustomVectors = FMath::DivideAndRoundUp((uint32)CurrentCustomVertexInterpolatorOffset, 2u);
15713 Объявляет — const uint32 NumTexCoordVectors = FinalAllocatedCoords.FindLast(true) + 1;
15715 Вызывает MaterialSourceTemplateParams.Add({ TEXT("num_material_texcoords_vertex"), FString::Printf(TEXT("%u"), NumUserVertexTexCoords) })
15716 Вызывает MaterialSourceTemplateParams.Add({ TEXT("num_material_texcoords"), FString::Printf(TEXT("%u"), NumUserTexCoords) })
15717 Вызывает MaterialSourceTemplateParams.Add({ TEXT("num_custom_vertex_interpolators"), FString::Printf(TEXT("%u"), NumCustomVectors) })
15718 Вызывает MaterialSourceTemplateParams.Add({ TEXT("num_tex_coord_interpolators"), FString::Printf(TEXT("%u"), NumTexCoordVectors) })
15719 Вызывает MaterialSourceTemplateParams.Add({ TEXT("vertex_interpolators_offsets_definition"), VertexInterpolatorsOffsetsDefinition })
15721 Объявляет — FString MaterialAttributesDeclaration;
15722 Объявляет — FString MaterialAttributesUtilities;
15724 Объявляет — const TArray<FGuid>& OrderedVisibleAttributes = FMaterialAttributeDefinitionMap::GetOrderedVisibleAttributeList();
15727 Вызывает MaterialAttributesDeclaration.Reserve(30 + MaterialAttributesDeclaration.Len() * 128)
15728 Вызывает MaterialAttributesUtilities.Reserve(MaterialAttributesDeclaration.Len() * 256)
15730 Вызывает MaterialAttributesDeclaration.Append(TEXT("struct FMaterialAttributes\n{\n"))
15732 Объявляет — const EMaterialShadingModel DefaultShadingModel = Material->GetShadingModels().GetFirstShadingModel();
15733 Перебор — for (const FGuid& AttributeID : OrderedVisibleAttributes)
15735   Объявляет — const FString PropertyName = FMaterialAttributeDefinitionMap::GetAttributeName(AttributeID);
15736   Объявляет — const EMaterialValueType PropertyType = FMaterialAttributeDefinitionMap::GetValueType(AttributeID);
15737   Объявляет — const TCHAR* HLSLType = nullptr;
15739   Выбор ветви — switch (PropertyType)
15741     Ветка MCT_Float1
15741     Ветка MCT_Float
15741       Записывает в HLSLType значение TEXT("float")
15741       Выходит из ближайшего цикла или switch — break;
15742     Ветка MCT_Float2
15742       Записывает в HLSLType значение TEXT("float2")
15742       Выходит из ближайшего цикла или switch — break;
15743     Ветка MCT_Float3
15743       Записывает в HLSLType значение TEXT("float3")
15743       Выходит из ближайшего цикла или switch — break;
15744     Ветка MCT_Float4
15744       Записывает в HLSLType значение TEXT("float4")
15744       Выходит из ближайшего цикла или switch — break;
15745     Ветка MCT_UInt
15745     Ветка MCT_UInt1
15745     Ветка MCT_ShadingModel
15745       Записывает в HLSLType значение TEXT("uint")
15745       Выходит из ближайшего цикла или switch — break;
15746     Ветка MCT_UInt2
15746       Записывает в HLSLType значение TEXT("uint2")
15746       Выходит из ближайшего цикла или switch — break;
15747     Ветка MCT_UInt3
15747       Записывает в HLSLType значение TEXT("uint3")
15747       Выходит из ближайшего цикла или switch — break;
15748     Ветка MCT_UInt4
15748       Записывает в HLSLType значение TEXT("uint4")
15748       Выходит из ближайшего цикла или switch — break;
15749     Ветка MCT_Substrate
15749       Записывает в HLSLType значение TEXT("FSubstrateData")
15749       Выходит из ближайшего цикла или switch — break;
15750     Ветка default
15750       Выходит из ближайшего цикла или switch — break;
15753   Если (HLSLType)
15755     Объявляет — const FVector4f DefaultValue = FMaterialAttributeDefinitionMap::GetDefaultValue(AttributeID);
15757     Вызывает MaterialAttributesDeclaration.Appendf(TEXT("\t%s %s;") HLSL_LINE_TERMINATOR, HLSLType, *PropertyName)
15760     Вызывает MaterialAttributesUtilities.Appendf(TEXT("FMaterialAttributes FMaterialAttributes_Set%s(FMaterialAttributes InAttributes, %s InValue) { InAttributes.%s = InValue; return InAttributes; }") HLSL_LINE_TERMINATOR, *PropertyName, HLSLType, *PropertyName)
15765 Вызывает MaterialAttributesDeclaration.Append(TEXT("};\n"))
15767 Вызывает MaterialSourceTemplateParams.Add({ TEXT("material_declarations"), MaterialAttributesDeclaration })
15768 Вызывает MaterialSourceTemplateParams.Add({ TEXT("material_attributes_utilities"), MaterialAttributesUtilities })
15771 Объявляет — FString PixelMembersDeclaration[CompiledPDV_MAX];
15773 Объявляет — FString NormalAssignment[CompiledPDV_MAX];
15776 Объявляет — FString PixelMembersSetupAndAssignments[CompiledPDV_MAX];
15778 Цикл — for (int32 Index = 0; Index < CompiledPDV_MAX; Index++)
15780   Вызывает GetSharedInputsMaterialCode(PixelMembersDeclaration[Index], NormalAssignment[Index], PixelMembersSetupAndAssignments[Index], (ECompiledPartialDerivativeVariation)Index)
15786 Вызывает MaterialSourceTemplateParams.Add({ TEXT("pixel_material_inputs"), PixelMembersDeclaration[CompiledPDV_FiniteDifferences] })
15789 Объявляет — FString DerivativeHelpers = DerivativeAutogen.GenerateUsedFunctions(*this);
15790 Объявляет — FString DerivativeHelpersAndResources = DerivativeHelpers + ResourcesString;
15791 Вызывает MaterialSourceTemplateParams.Add({ TEXT("uniform_material_expressions"), DerivativeHelpersAndResources })
15797 Объявляет — ECompiledPartialDerivativeVariation BaseDerivativeVariation = CompiledPDV_FiniteDifferences;
15799 Если (bCompileForComputeShader)
15801   Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_emissive_for_cs"), GenerateFunctionCode(CompiledMP_EmissiveColorCS, BaseDerivativeVariation) })
15803 Иначе
15805   Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_emissive_for_cs"), TEXT("return 0") })
15808 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_translucency_directional_lighting_intensity"), FString::Printf(TEXT("return %.5f"), Material->GetTranslucencyDirectionalLightingIntensity()) })
15809 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_translucent_shadow_density_scale"), FString::Printf(TEXT("return %.5f"), Material->GetTranslucentShadowDensityScale()) })
15810 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_translucent_self_shadow_density_scale"), FString::Printf(TEXT("return %.5f"), Material->GetTranslucentSelfShadowDensityScale()) })
15811 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_translucent_self_shadow_second_density_scale"), FString::Printf(TEXT("return %.5f"), Material->GetTranslucentSelfShadowSecondDensityScale()) })
15812 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_translucent_self_shadow_second_opacity"), FString::Printf(TEXT("return %.5f"), Material->GetTranslucentSelfShadowSecondOpacity()) })
15813 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_translucent_backscattering_exponent"), FString::Printf(TEXT("return %.5f"), Material->GetTranslucentBackscatteringExponent()) })
15816 Объявляет — FLinearColor Extinction = Material->GetTranslucentMultipleScatteringExtinction();
15818 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_translucent_multiple_scattering_extinction"), FString::Printf(TEXT("return MaterialFloat3(%.5f, %.5f, %.5f)"), Extinction.R, Extinction.G, Extinction.B) })
15821 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_opacity_mask_clip_value"), FString::Printf(TEXT("return %.5f"), Material->GetOpacityMaskClipValue()) })
15823 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_world_position_offset_raw"), *GenerateFunctionCode(MP_WorldPositionOffset, BaseDerivativeVariation) })
15824 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_previous_world_position_offset_raw"), *GenerateFunctionCode(CompiledMP_PrevWorldPositionOffset, BaseDerivativeVariation) })
15827 Объявляет — FString CustomUVAssignments;
15829 Объявляет — int32 LastProperty = -1;
15830 Цикл — for (uint32 CustomUVIndex = 0; CustomUVIndex < NumUserTexCoords; CustomUVIndex++)
15832   Если (CustomUVIndex == 0)
15834     Вызывает CustomUVAssignments.Append(DerivativeVariations[BaseDerivativeVariation].TranslatedCodeChunkDefinitions[MP_CustomizedUVs0 + CustomUVIndex])
15837   Если (DerivativeVariations[BaseDerivativeVariation].TranslatedCodeChunkDefinitions[MP_CustomizedUVs0 + CustomUVIndex].Len() > 0)
15839     Записывает в LastProperty значение MP_CustomizedUVs0 + CustomUVIndex
15841   Вызывает CustomUVAssignments.Appendf(TEXT("\tOutTexCoords[%u] = %s;") HLSL_LINE_TERMINATOR, CustomUVIndex, *DerivativeVariations[BaseDerivativeVariation].TranslatedCodeChunks[MP_CustomizedUVs0 + CustomUVIndex])
15844 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_material_customized_u_vs"), CustomUVAssignments })
15847 Объявляет — FString CustomInterpolatorAssignments;
15849 Перебор — for (uint32 InterpolatorIndex : UsedTexCoordIndices)
15851   Вызывает CustomInterpolatorAssignments.Appendf(TEXT("\tOutTexCoords[%i] = 0.0f.xx;") HLSL_LINE_TERMINATOR, InterpolatorIndex)
15854 Перебор — for (UMaterialExpressionVertexInterpolator* Interpolator : CustomVertexInterpolators)
15856   Если (Interpolator->InterpolatorOffset != INDEX_NONE)
15858     Вызывает check(Interpolator->InterpolatorIndex != INDEX_NONE)
15859     Вызывает check(Interpolator->InterpolatedType & MCT_Float)
15861     Объявляет — const EMaterialValueType Type = Interpolator->InterpolatedType == MCT_Float ? MCT_Float1 : Interpolator->InterpolatedType;
15862     Объявляет — const TCHAR* Swizzle[2] = { TEXT("x"), TEXT("y") };
15863     Объявляет — const int32 Offset = Interpolator->InterpolatorOffset;
15864     Объявляет — const int32 Index = Interpolator->InterpolatorIndex;
15867     Вызывает CustomInterpolatorAssignments.Appendf(TEXT("\tOutTexCoords[VERTEX_INTERPOLATOR_%i_TEXCOORDS_X].%s = VertexInterpolator%i(Parameters).x;") HLSL_LINE_TERMINATOR, Index, Swizzle[Offset % 2], Index)
15869     Если (Type >= MCT_Float2)
15871       Вызывает CustomInterpolatorAssignments.Appendf(TEXT("\tOutTexCoords[VERTEX_INTERPOLATOR_%i_TEXCOORDS_Y].%s = VertexInterpolator%i(Parameters).y;") HLSL_LINE_TERMINATOR, Index, Swizzle[(Offset + 1) % 2], Index)
15873       Если (Type >= MCT_Float3)
15875         Вызывает CustomInterpolatorAssignments.Appendf(TEXT("\tOutTexCoords[VERTEX_INTERPOLATOR_%i_TEXCOORDS_Z].%s = VertexInterpolator%i(Parameters).z;") HLSL_LINE_TERMINATOR, Index, Swizzle[(Offset + 2) % 2], Index)
15877         Если (Type == MCT_Float4)
15879           Вызывает CustomInterpolatorAssignments.Appendf(TEXT("\tOutTexCoords[VERTEX_INTERPOLATOR_%i_TEXCOORDS_W].%s = VertexInterpolator%i(Parameters).w;") HLSL_LINE_TERMINATOR, Index, Swizzle[(Offset + 3) % 2], Index)
15886 Вызывает MaterialSourceTemplateParams.Add({ TEXT("get_custom_interpolators"), CustomInterpolatorAssignments })
15890 Вызывает MaterialSourceTemplateParams.Add({ TEXT("calc_pixel_material_inputs_initial_calculations"), DerivativeVariations[CompiledPDV_FiniteDifferences].TranslatedCodeChunkDefinitions[MP_Normal] })
15891 Вызывает MaterialSourceTemplateParams.Add({ TEXT("calc_pixel_material_inputs_normal"), NormalAssignment[CompiledPDV_FiniteDifferences] })
15893 Вызывает MaterialSourceTemplateParams.Add({ TEXT("calc_pixel_material_inputs_other_inputs"), PixelMembersSetupAndAssignments[CompiledPDV_FiniteDifferences] })
15897 Вызывает MaterialSourceTemplateParams.Add({ TEXT("calc_pixel_material_inputs_analytic_derivatives_initial"), DerivativeVariations[CompiledPDV_Analytic].TranslatedCodeChunkDefinitions[MP_Normal] })
15898 Вызывает MaterialSourceTemplateParams.Add({ TEXT("calc_pixel_material_inputs_analytic_derivatives_normal"), NormalAssignment[CompiledPDV_Analytic] })
15900 Вызывает MaterialSourceTemplateParams.Add({ TEXT("calc_pixel_material_inputs_analytic_derivatives_other_inputs"), PixelMembersSetupAndAssignments[CompiledPDV_Analytic] })
15903 Вызывает MaterialSourceTemplateParams.Add({ TEXT("user_scene_texture_remap"), UE::MaterialTranslatorUtils::GenerateUserSceneTextureRemapHLSLDefines(MaterialCompilationOutput) })
```

<a id="sym-1333269"></a>

## FHLSLMaterialTranslator::SparseVolumeTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15906 · function

```
int32 FHLSLMaterialTranslator::SparseVolumeTexture(USparseVolumeTexture * Texture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

AST · строки 15906–15913

```
15908 Записывает в TextureReferenceIndex значение Material->GetMatDefaultTextureIdx(Texture)
15909 Вызывает checkf(TextureReferenceIndex != INDEX_NONE, TEXT("Material expression called Compiler->SparseVolumeTexture() without implementing UMaterialExpression::GetReferencedTexture properly"))
15911 Объявляет — FAddUniformExpressionScope Scope(this);
15912 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionTexture(TextureReferenceIndex, SamplerType), MCT_SparseVolumeTexture, TEXT(""))
```

<a id="sym-1333270"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15915 · function

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureParameter(FName ParameterName,USparseVolumeTexture * InDefaultTexture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

AST · строки 15915–15934

```
15917 Объявляет — USparseVolumeTexture* DefaultTexture = InDefaultTexture;
15920 Объявляет — FMaterialParameterMetadata Meta;
15921 Если (GetParameterOverrideValueForCurrentFunction(EMaterialParameterType::SparseVolumeTexture, ParameterName, Meta))
15923   Записывает в DefaultTexture значение Meta.Value.SparseVolumeTexture
15926 Записывает в TextureReferenceIndex значение Material->GetMatDefaultTextureIdx(DefaultTexture)
15927 Вызывает checkf(TextureReferenceIndex != INDEX_NONE, TEXT("Material expression called Compiler->SparseVolumeTextureParameter() without implementing UMaterialExpression::GetReferencedTexture properly"))
15929 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
15930 Записывает в ParameterInfo.Name значение ParameterName
15932 Объявляет — FAddUniformExpressionScope Scope(this);
15933 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionTextureParameter(ParameterInfo, TextureReferenceIndex, SamplerType), MCT_SparseVolumeTexture, TEXT(""))
```

<a id="sym-1333271"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureUniform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15936 · function

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureUniform(int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

AST · строки 15936–15940

```
15938 Объявляет — FAddUniformExpressionScope Scope(this);
15939 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionSparseVolumeTextureUniform(TextureIndex, VectorIndex), GetMaterialValueType(Type), TEXT(""))
```

<a id="sym-1333272"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureUniformParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15942 · function

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureUniformParameter(FName ParameterName,int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

AST · строки 15942–15948

```
15944 Объявляет — FMaterialParameterInfo ParameterInfo = GetParameterAssociationInfo();
15945 Записывает в ParameterInfo.Name значение ParameterName
15946 Объявляет — FAddUniformExpressionScope Scope(this);
15947 Возвращает AddUniformExpression(Scope, new FMaterialUniformExpressionSparseVolumeTextureUniform(ParameterInfo, TextureIndex, VectorIndex), GetMaterialValueType(Type), TEXT(""))
```

<a id="sym-1333273"></a>

## GetSparseVolumeTextureAddressMode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15950 · function

```
const TCHAR * GetSparseVolumeTextureAddressMode(TextureAddress Address)
```

AST · строки 15950–15959

```
15952 Выбор ветви — switch (Address)
15954   Ветка TA_Wrap
15954     Возвращает TEXT("SVTADDRESSMODE_WRAP")
15955   Ветка TA_Clamp
15955     Возвращает TEXT("SVTADDRESSMODE_CLAMP")
15956   Ветка TA_Mirror
15956     Возвращает TEXT("SVTADDRESSMODE_MIRROR")
15957   Ветка default
15957     Вызывает checkNoEntry()
15957     Возвращает nullptr
```

<a id="sym-1333274"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureSamplePageTable

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 15961 · function

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureSamplePageTable(int32 SparseVolumeTextureIndex,int32 UVWIndex,int32 MipLevelIndex,ESamplerSourceMode SamplerSource,bool bIsManualLinearMipMapSecondSample)
```

AST · строки 15961–16040

```
15963 Если (SparseVolumeTextureIndex == INDEX_NONE || UVWIndex == INDEX_NONE || MipLevelIndex == INDEX_NONE)
15965   Возвращает INDEX_NONE
15968 Объявляет — EMaterialValueType TextureType = GetParameterType(SparseVolumeTextureIndex);
15969 Если ((TextureType & MCT_SparseVolumeTexture) == 0)
15971   Возвращает Errorf(TEXT("FHLSLMaterialTranslator::SparseVolumeTextureSamplePageTable expects MCT_SparseVolumeTexture but was passed %s ERROR."), DescribeType(TextureType))
15974 Объявляет — FMaterialUniformExpression* UniformExpression = GetParameterUniformExpression(SparseVolumeTextureIndex);
15975 Если (UniformExpression == nullptr)
15977   Возвращает Errorf(TEXT("Unable to find SVT uniform expression."))
15979 Объявляет — FMaterialUniformExpressionTexture* TextureUniformExpression = UniformExpression->GetTextureUniformExpression();
15980 Если (TextureUniformExpression == nullptr)
15982   Возвращает Errorf(TEXT("The provided uniform expression is not a texture"))
15985 Объявляет — int32 UVWAsFloat3Index = ForceCast(UVWIndex, MCT_Float3);
15986 Объявляет — int32 MipLevelAsFloatIndex = ForceCast(MipLevelIndex, MCT_Float1);
15989 Вызывает AccessUniformExpression(SparseVolumeTextureIndex)
15991 Объявляет — int32 SVTReferenceIndex = UniformTextureExpressions[(uint32)EMaterialTextureParameterType::SparseVolume].Find(TextureUniformExpression);
15992 Вызывает check(UniformTextureExpressions[(uint32)EMaterialTextureParameterType::SparseVolume].IsValidIndex(SVTReferenceIndex))
15994 Объявляет — const USparseVolumeTexture* SVTexture = Cast<USparseVolumeTexture>(Material->GetMatDefaultTextureAtIdx(TextureUniformExpression->GetTextureIndex()));
15998 Объявляет — TextureAddress StaticAddressX = TA_Wrap;
15999 Объявляет — TextureAddress StaticAddressY = TA_Wrap;
16000 Объявляет — TextureAddress StaticAddressZ = TA_Wrap;
16001 Выбор ветви — switch (SamplerSource)
16003   Ветка SSM_FromTextureAsset
16004     Если (SVTexture)
16006       Записывает в StaticAddressX значение SVTexture->GetTextureAddressX()
16007       Записывает в StaticAddressY значение SVTexture->GetTextureAddressY()
16008       Записывает в StaticAddressZ значение SVTexture->GetTextureAddressZ()
16010     Выходит из ближайшего цикла или switch — break;
16011   Ветка SSM_Wrap_WorldGroupSettings
16012     Записывает в StaticAddressX значение TA_Wrap
16013     Записывает в StaticAddressY значение TA_Wrap
16014     Записывает в StaticAddressZ значение TA_Wrap
16015     Выходит из ближайшего цикла или switch — break;
16016   Ветка SSM_Clamp_WorldGroupSettings
16017   Ветка SSM_TerrainWeightmapGroupSettings
16018     Записывает в StaticAddressX значение TA_Clamp
16019     Записывает в StaticAddressY значение TA_Clamp
16020     Записывает в StaticAddressZ значение TA_Clamp
16021     Выходит из ближайшего цикла или switch — break;
16022   Ветка default
16023     Вызывает checkNoEntry()
16024     Выходит из ближайшего цикла или switch — break;
16027 Вызывает AddEstimatedTextureSample()
16028 Объявляет — const TCHAR* FunctionPostfix = bIsManualLinearMipMapSecondSample ? TEXT("SecondMipWrapper") : TEXT("");
16029 Объявляет — FString SampleCode = FString::Printf(TEXT("SparseVolumeTextureSamplePageTable%s(%s.SparseVolumeTexturePageTable_%d, %s, %s, %s, %s, %s, %s)"), FunctionPostfix, GetCurrentMaterialUniformBufferName(), SVTReferenceIndex, *GetParameterCode(SparseVolumeTextureIndex), *GetParameterCode(UVWAsFloat3Index), GetSparseVolumeTextureAddressMode(StaticAddressX), GetSparseVolumeTextureAddressMode(StaticAddressY), GetSparseVolumeTextureAddressMode(StaticAddressZ), *GetParameterCode(MipLevelAsFloatIndex));
16039 Возвращает AddCodeChunk(MCT_Float3, *SampleCode)
```

<a id="sym-1333275"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureSamplePhysicalTileData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 16042 · function

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureSamplePhysicalTileData(int32 SparseVolumeTextureIndex,int32 VoxelCoordIndex,int32 PhysicalTileDataIdxIndex,bool bIsManualLinearMipMapSecondSample)
```

AST · строки 16042–16087

```
16044 Если (SparseVolumeTextureIndex == INDEX_NONE || VoxelCoordIndex == INDEX_NONE || PhysicalTileDataIdxIndex == INDEX_NONE)
16046   Возвращает INDEX_NONE
16049 Объявляет — EMaterialValueType TextureType = GetParameterType(SparseVolumeTextureIndex);
16050 Если ((TextureType & MCT_SparseVolumeTexture) == 0)
16052   Возвращает Errorf(TEXT("FHLSLMaterialTranslator::SparseVolumeTextureSamplePhysicalTileData expects MCT_SparseVolumeTexture but was passed %s ERROR."), DescribeType(TextureType))
16055 Объявляет — FMaterialUniformExpression* UniformExpression = GetParameterUniformExpression(SparseVolumeTextureIndex);
16056 Если (UniformExpression == nullptr)
16058   Возвращает Errorf(TEXT("Unable to find SVT uniform expression."))
16060 Объявляет — FMaterialUniformExpressionTexture* TextureUniformExpression = UniformExpression->GetTextureUniformExpression();
16061 Если (TextureUniformExpression == nullptr)
16063   Возвращает Errorf(TEXT("The provided uniform expression is not a texture"))
16066 Объявляет — int32 VoxelCoordAsFloat3Index = ForceCast(VoxelCoordIndex, MCT_Float3);
16067 Объявляет — int32 IndexAsFloatIndex = ForceCast(PhysicalTileDataIdxIndex, MCT_Float1);
16070 Вызывает AccessUniformExpression(SparseVolumeTextureIndex)
16072 Объявляет — int32 SVTReferenceIndex = UniformTextureExpressions[(uint32)EMaterialTextureParameterType::SparseVolume].Find(TextureUniformExpression);
16073 Вызывает check(UniformTextureExpressions[(uint32)EMaterialTextureParameterType::SparseVolume].IsValidIndex(SVTReferenceIndex))
16075 Вызывает AddEstimatedTextureSample()
16076 Объявляет — const TCHAR* FunctionPostfix = bIsManualLinearMipMapSecondSample ? TEXT("SecondMipWrapper") : TEXT("");
16077 Возвращает AddCodeChunk(MCT_Float4, TEXT("SparseVolumeTextureSamplePhysicalTileData%s(%s.SparseVolumeTexturePhysicalA_%d, %s.SparseVolumeTexturePhysicalB_%d, %s.SparseVolumeTexturePhysical_%dSampler, %s, %s)"), FunctionPostfix, GetCurrentMaterialUniformBufferName(), SVTReferenceIndex, GetCurrentMaterialUniformBufferName(), SVTReferenceIndex, GetCurrentMaterialUniformBufferName(), SVTReferenceIndex, *GetParameterCode(VoxelCoordAsFloat3Index), *GetParameterCode(IndexAsFloatIndex))
```

<a id="sym-1333276"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureSample

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.cpp, строка 16089 · function

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureSample(int32 SparseVolumeTextureIndex,int32 UVWIndex,int32 MipValue0Index,int32 MipValue1Index,int32 PhysicalTileDataIdxIndex,ETextureMipValueMode MipValueMode,ESamplerSourceMode SamplerSource)
```

AST · строки 16089–16168

```
16091 Если (MipValueMode == TMVM_Derivative)
16093   Если (MipValue0Index == INDEX_NONE)
16095     Возвращает Errorf(TEXT("Missing DDX(UVs) parameter"))
16097   Иначе
16097     Если (MipValue1Index == INDEX_NONE)
16099       Возвращает Errorf(TEXT("Missing DDY(UVs) parameter"))
16101     Иначе
16101       Если (!IsFloatNumericType(GetParameterType(MipValue0Index)))
16103         Возвращает Errorf(TEXT("Invalid DDX(UVs) parameter"))
16105       Иначе
16105         Если (!IsFloatNumericType(GetParameterType(MipValue1Index)))
16107           Возвращает Errorf(TEXT("Invalid DDY(UVs) parameter"))
16110 Иначе
16110   Если (MipValueMode != TMVM_None && MipValue0Index != INDEX_NONE && !IsFloatNumericType(GetParameterType(MipValue0Index)))
16112     Возвращает Errorf(TEXT("Invalid mip map parameter"))
16115 Объявляет — int32 MipLevelIndex = INDEX_NONE;
16116 Объявляет — int32 MipLevelBiasIndex = Constant(0.0f);
16117 Объявляет — int32 DDXIndex = INDEX_NONE;
16118 Объявляет — int32 DDYIndex = INDEX_NONE;
16119 Объявляет — const bool bDeriveMipLevel = (MipValueMode == TMVM_None || MipValueMode == TMVM_MipBias || MipValueMode == TMVM_Derivative);
16121 Если (MipValueMode == TMVM_None || MipValueMode == TMVM_MipBias)
16123   Если (MipValueMode == TMVM_MipBias)
16125     Записывает в MipLevelBiasIndex значение MipValue0Index
16128   Записывает в DDXIndex значение DDX(UVWIndex)
16129   Записывает в DDYIndex значение DDY(UVWIndex)
16131 Иначе
16131   Если (MipValueMode == TMVM_MipLevel)
16133     Записывает в MipLevelIndex значение MipValue0Index
16135   Иначе
16135     Если (MipValueMode == TMVM_Derivative)
16137       Записывает в DDXIndex значение MipValue0Index
16138       Записывает в DDYIndex значение MipValue1Index
16140     Иначе
16142       Вызывает checkNoEntry()
16145 Если (bDeriveMipLevel)
16147   Записывает в MipLevelIndex значение AddCodeChunk(MCT_Float1, TEXT("SparseVolumeTextureCalculateMipLevel(%s, %s, %s, %s, %s)"), *GetParameterCode(SparseVolumeTextureIndex), *GetParameterCode(DDXIndex), *GetParameterCode(DDYIndex), *GetParameterCode(MipLevelBiasIndex), TEXT("Parameters.SvPosition.xy"))
16156 Объявляет — int32 MipLevel0Index = Floor(MipLevelIndex);
16157 Объявляет — int32 VoxelCoordMip0Index = SparseVolumeTextureSamplePageTable(SparseVolumeTextureIndex, UVWIndex, MipLevel0Index, SamplerSource, false /*bIsManualLinearMipMapSecondSample*/);
16158 Объявляет — int32 Mip0SampleIndex = SparseVolumeTextureSamplePhysicalTileData(SparseVolumeTextureIndex, VoxelCoordMip0Index, PhysicalTileDataIdxIndex, false /*bIsManualLinearMipMapSecondSample*/);
16161 Объявляет — int32 MipLevel1Index = Ceil(MipLevelIndex);
16162 Объявляет — int32 VoxelCoordMip1Index = SparseVolumeTextureSamplePageTable(SparseVolumeTextureIndex, UVWIndex, MipLevel1Index, SamplerSource, true /*bIsManualLinearMipMapSecondSample*/);
16163 Объявляет — int32 Mip1SampleIndex = SparseVolumeTextureSamplePhysicalTileData(SparseVolumeTextureIndex, VoxelCoordMip1Index, PhysicalTileDataIdxIndex, true /*bIsManualLinearMipMapSecondSample*/);
16166 Объявляет — int32 LerpAlphaIndex = Frac(MipLevelIndex);
16167 Возвращает AddCodeChunk(MCT_Float4, TEXT("SparseVolumeTextureCombineMipSamples(%s, %s, %s)"), *GetParameterCode(Mip0SampleIndex), *GetParameterCode(Mip1SampleIndex), *GetParameterCode(LerpAlphaIndex))
```

<a id="sym-1333277"></a>

## IMaterialExpressionVisitor::~IMaterialExpressionVisitor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 79 · prototype

```
IMaterialExpressionVisitor::~IMaterialExpressionVisitor()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1333278"></a>

## IMaterialExpressionVisitor::Visit

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 80 · prototype

```
EMaterialExpressionVisitResult IMaterialExpressionVisitor::Visit(UMaterialExpression * InExpression)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1333279"></a>

## FShaderCodeChunk::AtDefinition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 130 · function

```
FString & FShaderCodeChunk::AtDefinition(ECompiledPartialDerivativeVariation Variation)
```

Границы Ctags · строки 130–134

```
132 Вызывает checkf(Variation == CompiledPDV_FiniteDifferences || Variation == CompiledPDV_Analytic, TEXT("Invalid partial derivative variation: %d"), Variation)
133 Возвращает Variation == CompiledPDV_FiniteDifferences ? DefinitionFinite : DefinitionAnalytic
```

<a id="sym-1333280"></a>

## FShaderCodeChunk::AtDefinition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 136 · function

```
const FString & FShaderCodeChunk::AtDefinition(ECompiledPartialDerivativeVariation Variation) const
```

Границы Ctags · строки 136–140

```
138 Вызывает checkf(Variation == CompiledPDV_FiniteDifferences || Variation == CompiledPDV_Analytic, TEXT("Invalid partial derivative variation: %d"), Variation)
139 Возвращает Variation == CompiledPDV_FiniteDifferences ? DefinitionFinite : DefinitionAnalytic
```

<a id="sym-1333281"></a>

## FShaderCodeChunk::FShaderCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 143 · function

```
FShaderCodeChunk::FShaderCodeChunk(uint64 InHash,const TCHAR * InDefinitionFinite,const TCHAR * InDefinitionAnalytic,const FString & InSymbolName,EMaterialValueType InType,EDerivativeStatus InDerivativeStatus,bool bInInline)
```

AST · строки 143–157

```
143 Инициализирует — : Hash(InHash), MaterialAttributeMask(0u), DefinitionFinite(InDefinitionFinite), DefinitionAnalytic(InDefinitionAnalytic), SymbolName(InSymbolName), UniformExpression(NULL), Type(InType), DeclaredScopeIndex(INDEX_NONE), UsedScopeIndex(INDEX_NONE), ScopeLevel(0), bInline(bInInline), bIntermediate(false), DerivativeStatus(InDerivativeStatus)
157 Пустое тело функции.
```

<a id="sym-1333282"></a>

## FShaderCodeChunk::FShaderCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 160 · function

```
FShaderCodeChunk::FShaderCodeChunk(uint64 InHash,FMaterialUniformExpression * InUniformExpression,const TCHAR * InDefinitionFinite,const TCHAR * InDefinitionAnalytic,EMaterialValueType InType,EDerivativeStatus InDerivativeStatus)
```

AST · строки 160–173

```
160 Инициализирует — : Hash(InHash), MaterialAttributeMask(0u), DefinitionFinite(InDefinitionFinite), DefinitionAnalytic(InDefinitionAnalytic), UniformExpression(InUniformExpression), Type(InType), DeclaredScopeIndex(INDEX_NONE), UsedScopeIndex(INDEX_NONE), ScopeLevel(0), bInline(false), bIntermediate(false), DerivativeStatus(InDerivativeStatus)
173 Пустое тело функции.
```

<a id="sym-1333283"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 214 · prototype

```
ENUM_CLASS_FLAGS(EMaterialCastFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1333284"></a>

## FHLSLMaterialTranslator::FMaterialVTSampleInfo::operator ==

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 239 · prototype

```
bool FHLSLMaterialTranslator::FMaterialVTSampleInfo::operator ==(const FMaterialVTSampleInfo &) const
```

Явное объявление · строки 239–239

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1333285"></a>

## FHLSLMaterialTranslator::AppendVersion

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 519 · prototype

```
void FHLSLMaterialTranslator::AppendVersion(FShaderKeyGenerator & KeyGen,EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332787)

Комментарий исходника

```
Returns a string representation that identify the translator version. Used to keep shader DDC keys valid when material translation internals change.
```

<a id="sym-1333286"></a>

## FHLSLMaterialTranslator::FHLSLMaterialTranslator

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 521 · prototype

```
FHLSLMaterialTranslator::FHLSLMaterialTranslator(FMaterial * InMaterial,FMaterialCompilationOutput & InMaterialCompilationOutput,const FStaticParameterSet & InStaticParameters,EShaderPlatform InPlatform,EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel,const ITargetPlatform * InTargetPlatform=nullptr,const FSubstrateCompilationConfig * InSubstrateCompilationConfig=nullptr,const FString & MaterialTranslationDDCKeyString={})
```

[Разбор связанной реализации](symbols-1333.md#sym-1332788)

<a id="sym-1333287"></a>

## FHLSLMaterialTranslator::~FHLSLMaterialTranslator

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 531 · prototype

```
FHLSLMaterialTranslator::~FHLSLMaterialTranslator()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332789)

<a id="sym-1333288"></a>

## FHLSLMaterialTranslator::ShouldStopTranslating

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 533 · prototype

```
bool FHLSLMaterialTranslator::ShouldStopTranslating() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332790)

<a id="sym-1333289"></a>

## FHLSLMaterialTranslator::GetNumUserTexCoords

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 535 · prototype

```
int32 FHLSLMaterialTranslator::GetNumUserTexCoords() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332791)

<a id="sym-1333290"></a>

## FHLSLMaterialTranslator::GetNumUserVertexTexCoords

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 536 · prototype

```
int32 FHLSLMaterialTranslator::GetNumUserVertexTexCoords() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332792)

<a id="sym-1333291"></a>

## FHLSLMaterialTranslator::ClearAllFunctionStacks

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 538 · prototype

```
void FHLSLMaterialTranslator::ClearAllFunctionStacks()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332793)

<a id="sym-1333292"></a>

## FHLSLMaterialTranslator::ClearFunctionStack

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 539 · prototype

```
void FHLSLMaterialTranslator::ClearFunctionStack(uint32 Frequency)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332794)

<a id="sym-1333293"></a>

## FHLSLMaterialTranslator::AssignTempScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 541 · prototype

```
void FHLSLMaterialTranslator::AssignTempScope(TArray<FShaderCodeChunk> & InScope)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332795)

<a id="sym-1333294"></a>

## FHLSLMaterialTranslator::AssignShaderFrequencyScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 542 · prototype

```
void FHLSLMaterialTranslator::AssignShaderFrequencyScope(EShaderFrequency InShaderFrequency)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332796)

<a id="sym-1333295"></a>

## FHLSLMaterialTranslator::GatherCustomVertexInterpolators

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 545 · prototype

```
void FHLSLMaterialTranslator::GatherCustomVertexInterpolators(const ExpressionsArrayType & Expressions)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332797)

<a id="sym-1333296"></a>

## FHLSLMaterialTranslator::CompileCustomOutputs

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 547 · prototype

```
void FHLSLMaterialTranslator::CompileCustomOutputs(TArray<UMaterialExpressionCustomOutput * > & CustomOutputExpressions,TSet<UClass * > & SeenCustomOutputExpressionsClasses,bool bIsBeforeAttributes)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332798)

<a id="sym-1333297"></a>

## FHLSLMaterialTranslator::CompileMaterialAttributesCustomOutputs

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 548 · prototype

```
uint64 FHLSLMaterialTranslator::CompileMaterialAttributesCustomOutputs(uint64 CustomOutputNodeBitmask)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332799)

<a id="sym-1333298"></a>

## FHLSLMaterialTranslator::VisitExpressionsRecursive

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 551 · prototype

```
EMaterialExpressionVisitResult FHLSLMaterialTranslator::VisitExpressionsRecursive(const ExpressionsArrayType & Expressions,IMaterialExpressionVisitor & InVisitor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332800)

<a id="sym-1333299"></a>

## FHLSLMaterialTranslator::VisitExpressionsForProperty

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 553 · prototype

```
EMaterialExpressionVisitResult FHLSLMaterialTranslator::VisitExpressionsForProperty(EMaterialProperty InProperty,IMaterialExpressionVisitor & InVisitor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332801)

<a id="sym-1333300"></a>

## FHLSLMaterialTranslator::ValidateVtPropertyLimits

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 555 · prototype

```
void FHLSLMaterialTranslator::ValidateVtPropertyLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1333301"></a>

## FHLSLMaterialTranslator::ValidateShadingModelsForFeatureLevel

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 556 · prototype

```
void FHLSLMaterialTranslator::ValidateShadingModelsForFeatureLevel(const FMaterialShadingModelField & ShadingModels)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332808)

<a id="sym-1333302"></a>

## FHLSLMaterialTranslator::Translate

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 558 · prototype

```
EHLSLMaterialTranslatorResult FHLSLMaterialTranslator::Translate(bool bForceDisableDDCQuery)
```

Реализация для этой записи пока не установлена.

<a id="sym-1333303"></a>

## FHLSLMaterialTranslator::GetMaterialEnvironment

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 560 · prototype

```
void FHLSLMaterialTranslator::GetMaterialEnvironment(EShaderPlatform InPlatform,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332810)

<a id="sym-1333304"></a>

## FHLSLMaterialTranslator::GetVertexInterpolatorsOffsets

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 563 · prototype

```
TBitArray<> FHLSLMaterialTranslator::GetVertexInterpolatorsOffsets(FString & VertexInterpolatorsOffsetsDefinitionCode,TArray<uint32> & UsedTexCoordIndices) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332811)

Комментарий исходника

```
Assign custom interpolators to slots, packing them as much as possible in unused slots.
```

<a id="sym-1333305"></a>

## FHLSLMaterialTranslator::GetSharedInputsMaterialCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 565 · prototype

```
void FHLSLMaterialTranslator::GetSharedInputsMaterialCode(FString & PixelMembersDeclaration,FString & NormalAssignment,FString & PixelMembersInitializationEpilog,ECompiledPartialDerivativeVariation DerivativeVariation)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332816)

<a id="sym-1333306"></a>

## FHLSLMaterialTranslator::GetMaterialShaderCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 567 · prototype

```
FString FHLSLMaterialTranslator::GetMaterialShaderCode()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332817)

<a id="sym-1333307"></a>

## FHLSLMaterialTranslator::AtParameterCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 569 · prototype

```
const FShaderCodeChunk & FHLSLMaterialTranslator::AtParameterCodeChunk(int32 Index) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332820)

<a id="sym-1333308"></a>

## FHLSLMaterialTranslator::GetDerivativeStatus

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 570 · prototype

```
EDerivativeStatus FHLSLMaterialTranslator::GetDerivativeStatus(int32 Index) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332821)

<a id="sym-1333309"></a>

## FHLSLMaterialTranslator::GetDerivInfo

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 571 · prototype

```
FDerivInfo FHLSLMaterialTranslator::GetDerivInfo(int32 Index,bool bAllowNonFloat=false)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332822)

<a id="sym-1333310"></a>

## FHLSLMaterialTranslator::GetParameterOverrideValueForCurrentFunction

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 574 · prototype

```
bool FHLSLMaterialTranslator::GetParameterOverrideValueForCurrentFunction(EMaterialParameterType ParameterType,FName ParameterName,FMaterialParameterMetadata & OutResult) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332917)

<a id="sym-1333311"></a>

## FHLSLMaterialTranslator::IsMaterialPropertyUsed

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 576 · prototype

```
bool FHLSLMaterialTranslator::IsMaterialPropertyUsed(EMaterialProperty Property,int32 PropertyChunkIndex,const FLinearColor & ReferenceValue,int32 NumComponents) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332818)

<a id="sym-1333312"></a>

## FHLSLMaterialTranslator::GenerateFunctionCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 580 · prototype

```
FString FHLSLMaterialTranslator::GenerateFunctionCode(uint32 Index,ECompiledPartialDerivativeVariation Variation) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332819)

Комментарий исходника

```
only used by GetMaterialShaderCode()
@param Index ECompiledMaterialProperty or EMaterialProperty
```

<a id="sym-1333313"></a>

## FHLSLMaterialTranslator::GetParameterCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 583 · prototype

```
FString FHLSLMaterialTranslator::GetParameterCode(int32 Index,const TCHAR * Default=0)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332824)

Комментарий исходника

```
GetParameterCode, with DERIV_BASE_VALUE if necessary
```

<a id="sym-1333314"></a>

## FHLSLMaterialTranslator::GetParameterCodeRaw

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 586 · prototype

```
FString FHLSLMaterialTranslator::GetParameterCodeRaw(int32 Index,const TCHAR * Default=0)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332825)

Комментарий исходника

```
GetParameterCode, no DERIV_BASE_VALUE
```

<a id="sym-1333315"></a>

## FHLSLMaterialTranslator::GetParameterCodeDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 590 · prototype

```
FString FHLSLMaterialTranslator::GetParameterCodeDeriv(int32 Index,ECompiledPartialDerivativeVariation Variation)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332823)

Комментарий исходника

```
Must always be valid
```

<a id="sym-1333316"></a>

## FHLSLMaterialTranslator::GetParameterHash

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 593 · prototype

```
uint64 FHLSLMaterialTranslator::GetParameterHash(int32 Index)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332826)

<a id="sym-1333317"></a>

## FHLSLMaterialTranslator::GetParameterMaterialAttributeMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 595 · prototype

```
uint64 FHLSLMaterialTranslator::GetParameterMaterialAttributeMask(int32 Index)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332827)

<a id="sym-1333318"></a>

## FHLSLMaterialTranslator::SetParameterMaterialAttributes

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 596 · prototype

```
void FHLSLMaterialTranslator::SetParameterMaterialAttributes(int32 Index,uint64 Mask)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332828)

<a id="sym-1333319"></a>

## FHLSLMaterialTranslator::GetDefinitions

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 599 · prototype

```
FString FHLSLMaterialTranslator::GetDefinitions(const TArray<FShaderCodeChunk> & CodeChunks,int32 StartChunk,int32 EndChunk,ECompiledPartialDerivativeVariation Variation,const TCHAR * ReturnValueSymbolName=nullptr) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332829)

Комментарий исходника

```
Creates a string of all definitions needed for the given material input.
```

<a id="sym-1333320"></a>

## FHLSLMaterialTranslator::GetFixedParameterCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 602 · prototype

```
void FHLSLMaterialTranslator::GetFixedParameterCode(int32 StartChunk,int32 EndChunk,int32 ResultIndex,TArray<FShaderCodeChunk> & CodeChunks,FString & OutDefinitions,FString & OutValue,ECompiledPartialDerivativeVariation Variation,bool bReduceAfterReturnValue=false)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332830)

Комментарий исходника

```
GetFixedParameterCode
```

<a id="sym-1333321"></a>

## FHLSLMaterialTranslator::LinkParentScopes

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 604 · prototype

```
void FHLSLMaterialTranslator::LinkParentScopes(TArray<FShaderCodeChunk> & CodeChunks)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332833)

<a id="sym-1333322"></a>

## FHLSLMaterialTranslator::GetScopeCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 606 · prototype

```
void FHLSLMaterialTranslator::GetScopeCode(int32 IndentLevel,int32 ScopeChunkIndex,const TArray<FShaderCodeChunk> & CodeChunks,TSet<int32> & EmittedChunks,FString & OutValue)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332834)

<a id="sym-1333323"></a>

## FHLSLMaterialTranslator::GetFixedParameterCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 608 · prototype

```
void FHLSLMaterialTranslator::GetFixedParameterCode(int32 ResultIndex,TArray<FShaderCodeChunk> & CodeChunks,FString & OutDefinitions,FString & OutValue,ECompiledPartialDerivativeVariation Variation)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332831)

<a id="sym-1333324"></a>

## FHLSLMaterialTranslator::DescribeType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 611 · prototype

```
const TCHAR * FHLSLMaterialTranslator::DescribeType(EMaterialValueType Type) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332835)

Комментарий исходника

```
Used to get a user friendly type from EMaterialValueType
```

<a id="sym-1333325"></a>

## FHLSLMaterialTranslator::HLSLTypeString

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 614 · prototype

```
const TCHAR * FHLSLMaterialTranslator::HLSLTypeString(EMaterialValueType Type) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332836)

Комментарий исходника

```
Used to get an HLSL type from EMaterialValueType
```

<a id="sym-1333326"></a>

## FHLSLMaterialTranslator::HLSLTypeStringDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 617 · prototype

```
const TCHAR * FHLSLMaterialTranslator::HLSLTypeStringDeriv(EMaterialValueType Type,EDerivativeStatus DerivativeStatus) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332837)

Комментарий исходника

```
Used to get an HLSL type from EMaterialValueType
```

<a id="sym-1333327"></a>

## FHLSLMaterialTranslator::NonPixelShaderExpressionError

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 619 · prototype

```
int32 FHLSLMaterialTranslator::NonPixelShaderExpressionError()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332838)

<a id="sym-1333328"></a>

## FHLSLMaterialTranslator::ErrorUnlessFeatureLevelSupported

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 621 · prototype

```
int32 FHLSLMaterialTranslator::ErrorUnlessFeatureLevelSupported(ERHIFeatureLevel::Type RequiredFeatureLevel)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332839)

<a id="sym-1333329"></a>

## FHLSLMaterialTranslator::ErrorUnlessPlatformSupports

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 622 · prototype

```
int32 FHLSLMaterialTranslator::ErrorUnlessPlatformSupports(const bool (* SupportFunction)(const FStaticShaderPlatform Platform),const TCHAR * ConditionString)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332840)

<a id="sym-1333330"></a>

## FHLSLMaterialTranslator::NonVertexShaderExpressionError

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 624 · prototype

```
int32 FHLSLMaterialTranslator::NonVertexShaderExpressionError()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332841)

<a id="sym-1333331"></a>

## FHLSLMaterialTranslator::NonVertexOrPixelShaderExpressionError

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 625 · prototype

```
int32 FHLSLMaterialTranslator::NonVertexOrPixelShaderExpressionError()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332842)

<a id="sym-1333332"></a>

## FHLSLMaterialTranslator::AddEstimatedTextureSample

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 627 · prototype

```
void FHLSLMaterialTranslator::AddEstimatedTextureSample(const uint32 Count=1)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332843)

<a id="sym-1333333"></a>

## FHLSLMaterialTranslator::AddLWCFuncUsage

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 628 · prototype

```
void FHLSLMaterialTranslator::AddLWCFuncUsage(ELWCFunctionKind Kind,const uint32 Count=1)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332844)

<a id="sym-1333334"></a>

## FHLSLMaterialTranslator::GetWorldPositionOrDefault

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 631 · prototype

```
FString FHLSLMaterialTranslator::GetWorldPositionOrDefault(int32 InWorldPosition,EPositionOrigin PositionOrigin)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332845)

Комментарий исходника

```
If InWorldPosition is set, coerce it to the correct type, else get the position from the material params
```

<a id="sym-1333335"></a>

## FHLSLMaterialTranslator::CreateSymbolName

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 634 · prototype

```
FString FHLSLMaterialTranslator::CreateSymbolName(const TCHAR * SymbolNameHint)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332846)

Комментарий исходника

```
Creates a unique symbol name and adds it to the symbol list.
```

<a id="sym-1333336"></a>

## FHLSLMaterialTranslator::AddCodeChunkToCurrentScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 636 · prototype

```
void FHLSLMaterialTranslator::AddCodeChunkToCurrentScope(int32 ChunkIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332897)

<a id="sym-1333337"></a>

## FHLSLMaterialTranslator::AddCodeChunkToScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 637 · prototype

```
void FHLSLMaterialTranslator::AddCodeChunkToScope(int32 ChunkIndex,int32 ScopeIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332898)

<a id="sym-1333338"></a>

## FHLSLMaterialTranslator::AddCodeChunkInner

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 640 · prototype

```
int32 FHLSLMaterialTranslator::AddCodeChunkInner(uint64 Hash,const TCHAR * FormattedType,const TCHAR * FormattedCode,EMaterialValueType Type,EDerivativeStatus DerivativeStatus,bool bInlined)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332847)

Комментарий исходника

```
Adds an already formatted inline or referenced code chunk
```

<a id="sym-1333339"></a>

## FHLSLMaterialTranslator::AddCodeChunkInner

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 641 · prototype

```
int32 FHLSLMaterialTranslator::AddCodeChunkInner(uint64 Hash,const TCHAR * FormattedCode,EMaterialValueType Type,EDerivativeStatus DerivativeStatus,bool bInlined)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332848)

<a id="sym-1333340"></a>

## FHLSLMaterialTranslator::AddInternalCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 644 · prototype

```
int32 FHLSLMaterialTranslator::AddInternalCodeChunk(EMaterialValueType Type,const TCHAR * InternalType,const TCHAR * FormattedCode,const TRefCountPtr<FMaterialUniformExpression> & UniformExpression=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332850)

Комментарий исходника

```
Adds an already formatted inline or referenced code chunk
```

<a id="sym-1333341"></a>

## FHLSLMaterialTranslator::AddCodeChunkInnerDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 648 · prototype

```
int32 FHLSLMaterialTranslator::AddCodeChunkInnerDeriv(const TCHAR * FormattedCodeFinite,const TCHAR * FormattedCodeAnalytic,EMaterialValueType Type,bool bInlined,EDerivativeStatus DerivativeStatus)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332851)

Комментарий исходника

```
Adds an already formatted inline or referenced code chunk, and notes the derivative status.
```

<a id="sym-1333342"></a>

## FHLSLMaterialTranslator::AddCodeChunkInnerDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 649 · prototype

```
int32 FHLSLMaterialTranslator::AddCodeChunkInnerDeriv(const TCHAR * FormattedCode,EMaterialValueType Type,bool bInlined,EDerivativeStatus DerivativeStatus)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332852)

<a id="sym-1333343"></a>

## FHLSLMaterialTranslator::CastValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 651 · prototype

```
FString FHLSLMaterialTranslator::CastValue(const FString & Code,EMaterialValueType SourceType,EMaterialValueType DestType,EMaterialCastFlags Flags)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332911)

<a id="sym-1333344"></a>

## FHLSLMaterialTranslator::CoerceParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 654 · prototype

```
FString FHLSLMaterialTranslator::CoerceParameter(int32 Index,EMaterialValueType DestType,EMaterialCastFlags AdditionalCastFlags=EMaterialCastFlags::None)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332873)

Комментарий исходника

```
CoerceParameter
```

<a id="sym-1333345"></a>

## FHLSLMaterialTranslator::CoerceValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 655 · prototype

```
FString FHLSLMaterialTranslator::CoerceValue(const FString & Code,EMaterialValueType SourceType,EMaterialValueType DestType,EMaterialCastFlags AdditionalCastFlags=EMaterialCastFlags::None)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332872)

<a id="sym-1333346"></a>

## FHLSLMaterialTranslator::CastToNonLWCIfDisabled

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 657 · prototype

```
int32 FHLSLMaterialTranslator::CastToNonLWCIfDisabled(int32 Code)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332910)

<a id="sym-1333347"></a>

## FHLSLMaterialTranslator::GetArithmeticResultType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 659 · prototype

```
EMaterialValueType FHLSLMaterialTranslator::GetArithmeticResultType(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332879)

<a id="sym-1333348"></a>

## FHLSLMaterialTranslator::AddCodeChunkInner

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 670 · prototype

```
int32 FHLSLMaterialTranslator::AddCodeChunkInner(EMaterialValueType Type,const TCHAR * FormattedType,EDerivativeStatus DerivativeStatus,bool bInlined,const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332853)

<a id="sym-1333349"></a>

## FHLSLMaterialTranslator::AddCodeChunkInner

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 671 · prototype

```
int32 FHLSLMaterialTranslator::AddCodeChunkInner(EMaterialValueType Type,EDerivativeStatus DerivativeStatus,bool bInlined,const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332854)

<a id="sym-1333350"></a>

## FHLSLMaterialTranslator::AddCodeChunkWithHash

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 672 · prototype

```
int32 FHLSLMaterialTranslator::AddCodeChunkWithHash(uint64 BaseHash,EMaterialValueType Type,const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332855)

<a id="sym-1333351"></a>

## FHLSLMaterialTranslator::AddCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 675 · function

```
int32 FHLSLMaterialTranslator::AddCodeChunk(EMaterialValueType Type,const TCHAR * Format,Types...Args)
```

AST · строки 675–679

```
677 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to AddCodeChunk");
678 Возвращает AddCodeChunkInner(Type, EDerivativeStatus::NotAware, false, Format, Args...)
```

<a id="sym-1333352"></a>

## FHLSLMaterialTranslator::AddCodeChunkZeroDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 682 · function

```
int32 FHLSLMaterialTranslator::AddCodeChunkZeroDeriv(EMaterialValueType Type,const TCHAR * Format,Types...Args)
```

AST · строки 682–686

```
684 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to AddCodeChunkZeroDeriv");
685 Возвращает AddCodeChunkInner(Type, EDerivativeStatus::Zero, false, Format, Args...)
```

<a id="sym-1333353"></a>

## FHLSLMaterialTranslator::AddCodeChunkFiniteDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 689 · function

```
int32 FHLSLMaterialTranslator::AddCodeChunkFiniteDeriv(EMaterialValueType Type,const TCHAR * Format,Types...Args)
```

AST · строки 689–693

```
691 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to AddCodeChunkFiniteDeriv");
692 Возвращает AddCodeChunkInner(Type, EDerivativeStatus::NotValid, false, Format, Args...)
```

<a id="sym-1333354"></a>

## FHLSLMaterialTranslator::AddInlinedCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 701 · function

```
int32 FHLSLMaterialTranslator::AddInlinedCodeChunk(EMaterialValueType Type,const TCHAR * Format,Types...Args)
```

AST · строки 701–705

```
703 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to AddInlinedCodeChunk");
704 Возвращает AddCodeChunkInner(Type, EDerivativeStatus::NotAware, true, Format, Args...)
```

<a id="sym-1333355"></a>

## FHLSLMaterialTranslator::AddInlinedCodeChunkZeroDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 708 · function

```
int32 FHLSLMaterialTranslator::AddInlinedCodeChunkZeroDeriv(EMaterialValueType Type,const TCHAR * Format,Types...Args)
```

AST · строки 708–712

```
710 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to AddInlinedCodeChunkZeroDeriv");
711 Возвращает AddCodeChunkInner(Type, EDerivativeStatus::Zero, true, Format, Args...)
```

<a id="sym-1333356"></a>

## FHLSLMaterialTranslator::AddInlinedCodeChunkFiniteDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 715 · function

```
int32 FHLSLMaterialTranslator::AddInlinedCodeChunkFiniteDeriv(EMaterialValueType Type,const TCHAR * Format,Types...Args)
```

AST · строки 715–719

```
717 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to AddInlinedCodeChunkFiniteDeriv");
718 Возвращает AddCodeChunkInner(Type, EDerivativeStatus::NotValid, true, Format, Args...)
```

<a id="sym-1333357"></a>

## FHLSLMaterialTranslator::AddExternalCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 722 · prototype

```
int32 FHLSLMaterialTranslator::AddExternalCodeChunk(const FName & InExternalCodeIdentifier)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332856)

Комментарий исходника

```
Constructs a code chunk that comes from an external HLSL function. Its return type and function implementation is data-driven and defined in BaseEditor.ini.
```

<a id="sym-1333358"></a>

## FHLSLMaterialTranslator::AddExternalCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 723 · prototype

```
int32 FHLSLMaterialTranslator::AddExternalCodeChunk(const FMaterialExternalCodeDeclaration & InExternalCode)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332857)

<a id="sym-1333359"></a>

## FHLSLMaterialTranslator::AddUniformExpressionInner

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 725 · prototype

```
int32 FHLSLMaterialTranslator::AddUniformExpressionInner(uint64 Hash,FMaterialUniformExpression * UniformExpression,EMaterialValueType Type,const TCHAR * FormattedCode)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332858)

<a id="sym-1333360"></a>

## FHLSLMaterialTranslator::AddUniformExpression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 728 · prototype

```
int32 FHLSLMaterialTranslator::AddUniformExpression(FAddUniformExpressionScope & Scope,FMaterialUniformExpression * UniformExpression,EMaterialValueType Type,const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332859)

Комментарий исходника

```
AddUniformExpression - Adds an input to the Code array and returns its index.
```

<a id="sym-1333361"></a>

## FHLSLMaterialTranslator::AccessUniformExpression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 731 · prototype

```
int32 FHLSLMaterialTranslator::AccessUniformExpression(int32 Index)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332871)

Комментарий исходника

```
AccessUniformExpression - Adds code to access the value of a uniform expression to the Code array and returns its index.
```

<a id="sym-1333362"></a>

## FHLSLMaterialTranslator::AccessMaterialAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 733 · prototype

```
int32 FHLSLMaterialTranslator::AccessMaterialAttribute(int32 CodeIndex,const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333243)

<a id="sym-1333363"></a>

## FHLSLMaterialTranslator::GetCurrentMaterialUniformBufferName

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 735 · prototype

```
const TCHAR * FHLSLMaterialTranslator::GetCurrentMaterialUniformBufferName() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332809)

<a id="sym-1333364"></a>

## FHLSLMaterialTranslator::GetParameterType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 738 · prototype

```
EMaterialValueType FHLSLMaterialTranslator::GetParameterType(int32 Index) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332874)

Комментарий исходника

```
GetParameterType
```

<a id="sym-1333365"></a>

## FHLSLMaterialTranslator::GetParameterUniformExpression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 741 · prototype

```
FMaterialUniformExpression * FHLSLMaterialTranslator::GetParameterUniformExpression(int32 Index) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332875)

Комментарий исходника

```
GetParameterUniformExpression
```

<a id="sym-1333366"></a>

## FHLSLMaterialTranslator::GetTextureForExpression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 743 · prototype

```
bool FHLSLMaterialTranslator::GetTextureForExpression(int32 Index,int32 & OutTextureIndex,EMaterialSamplerType & OutSamplerType,TOptional<FName> & OutParameterName) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332876)

<a id="sym-1333367"></a>

## FHLSLMaterialTranslator::GetTextureCollectionForExpression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 744 · prototype

```
bool FHLSLMaterialTranslator::GetTextureCollectionForExpression(int32 Index,int32 & OutTextureCollectionIndex,TOptional<FName> & OutParameterName) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332877)

<a id="sym-1333368"></a>

## FHLSLMaterialTranslator::GetArithmeticResultType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 747 · prototype

```
EMaterialValueType FHLSLMaterialTranslator::GetArithmeticResultType(EMaterialValueType TypeA,EMaterialValueType TypeB)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332878)

Комментарий исходника

```
GetArithmeticResultType
```

<a id="sym-1333369"></a>

## FHLSLMaterialTranslator::GetTypeMaskedValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 750 · prototype

```
FLinearColor FHLSLMaterialTranslator::GetTypeMaskedValue(EMaterialValueType Type,FLinearColor ConstValue,bool * OutSuccess)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333060)

Комментарий исходника

```
Same as GetConstParameterValue, but ensures that the value that comes out has zero in components that are not included in EMaterialValueType
```

<a id="sym-1333370"></a>

## FHLSLMaterialTranslator::GetConstMaskedParameterValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 753 · prototype

```
bool FHLSLMaterialTranslator::GetConstMaskedParameterValue(EMaterialValueType Type,FMaterialUniformExpression * Expression,FLinearColor & OutConstValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333061)

Комментарий исходника

```
Same as GetConstParameterValue, but ensures that the value that comes out has zero in components that are not included in EMaterialValueType
```

<a id="sym-1333371"></a>

## FHLSLMaterialTranslator::GetConstParameterValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 758 · prototype

```
bool FHLSLMaterialTranslator::GetConstParameterValue(FMaterialUniformExpression * Expression,FLinearColor & OutConstValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333059)

Комментарий исходника

```
Attempts to fetch the constant value for a parameter code.
returns true if the value was a valid const expression
OutConstValue will only get filled in if it is valid
```

<a id="sym-1333372"></a>

## FHLSLMaterialTranslator::CoerceConstantType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 762 · prototype

```
bool FHLSLMaterialTranslator::CoerceConstantType(FLinearColor SourceValue,EMaterialValueType SourceType,EMaterialValueType DestinationType,FLinearColor & OutResult)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333057)

Комментарий исходника

```
Properly casts a const type to another const type
Returns false if the case fails
```

<a id="sym-1333373"></a>

## FHLSLMaterialTranslator::CastConstantType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 763 · prototype

```
bool FHLSLMaterialTranslator::CastConstantType(FLinearColor SourceValue,EMaterialValueType SourceType,EMaterialValueType DestinationType,EMaterialCastFlags Flags,FLinearColor & OutResult)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333058)

<a id="sym-1333374"></a>

## FHLSLMaterialTranslator::LWCCastIfNeccessary

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 764 · prototype

```
int32 FHLSLMaterialTranslator::LWCCastIfNeccessary(EMaterialValueType ResultType,int32 ResultCode)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333062)

<a id="sym-1333375"></a>

## FHLSLMaterialTranslator::ConstResultValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 767 · prototype

```
int32 FHLSLMaterialTranslator::ConstResultValue(EMaterialValueType Type,FLinearColor ConstantValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333063)

Комментарий исходника

```
Returns a constant of the specified typ
```

<a id="sym-1333376"></a>

## FHLSLMaterialTranslator::ConstResultValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 768 · prototype

```
int32 FHLSLMaterialTranslator::ConstResultValue(EMaterialValueType Type,float ConstantValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333064)

<a id="sym-1333377"></a>

## FHLSLMaterialTranslator::ConstArithmeticResultValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 772 · prototype

```
int32 FHLSLMaterialTranslator::ConstArithmeticResultValue(int LeftEpression,int RightExpression,FLinearColor ConstantValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333065)

Комментарий исходника

```
Returns a valid constant result for an arithmetic expression that has a known const value
```

<a id="sym-1333378"></a>

## FHLSLMaterialTranslator::ConstArithmeticResultValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 773 · prototype

```
int32 FHLSLMaterialTranslator::ConstArithmeticResultValue(int LeftEpression,int RightExpression,float ConstantValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333066)

<a id="sym-1333379"></a>

## FHLSLMaterialTranslator::IsExpressionConstantValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 776 · prototype

```
bool FHLSLMaterialTranslator::IsExpressionConstantValue(int Code,float ConstantValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333067)

Комментарий исходника

```
Returns true of the expression results in a specific constant value
```

<a id="sym-1333380"></a>

## FHLSLMaterialTranslator::GenericSwitch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 778 · prototype

```
int32 FHLSLMaterialTranslator::GenericSwitch(const TCHAR * Function,int32 IfTrue,int32 IfFalse)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333110)

<a id="sym-1333381"></a>

## FHLSLMaterialTranslator::IsConstFloatOfPow2Expression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 780 · prototype

```
bool FHLSLMaterialTranslator::IsConstFloatOfPow2Expression(int32 ExpressionCode)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333111)

<a id="sym-1333382"></a>

## FHLSLMaterialTranslator::SubstrateGetCastParameterCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 782 · prototype

```
FString FHLSLMaterialTranslator::SubstrateGetCastParameterCode(int32 Index,EMaterialValueType DestType)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333205)

<a id="sym-1333383"></a>

## FHLSLMaterialTranslator::SubstrateGetCastParameterCodeWithDeriv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 783 · prototype

```
FString FHLSLMaterialTranslator::SubstrateGetCastParameterCodeWithDeriv(int32 Index,EMaterialValueType DestType)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333206)

<a id="sym-1333384"></a>

## FHLSLMaterialTranslator::SetMaterialProperty

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 792 · prototype

```
void FHLSLMaterialTranslator::SetMaterialProperty(EMaterialProperty InProperty,EShaderFrequency OverrideShaderFrequency=SF_NumFrequencies,bool bUsePreviousFrameTime=false)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332881)

Комментарий исходника

```
Sets the current material property being compiled.  
This affects the internal state of the compiler and the results of all functions except GetFixedParameterCode.
@param OverrideShaderFrequency SF_NumFrequencies to not override
```

<a id="sym-1333385"></a>

## FHLSLMaterialTranslator::PushMaterialAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 793 · prototype

```
void FHLSLMaterialTranslator::PushMaterialAttribute(const FGuid & InAttributeID)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332882)

<a id="sym-1333386"></a>

## FHLSLMaterialTranslator::PopMaterialAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 794 · prototype

```
FGuid FHLSLMaterialTranslator::PopMaterialAttribute()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332883)

<a id="sym-1333387"></a>

## FHLSLMaterialTranslator::GetMaterialAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 795 · prototype

```
const FGuid FHLSLMaterialTranslator::GetMaterialAttribute()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332884)

<a id="sym-1333388"></a>

## FHLSLMaterialTranslator::SetBaseMaterialAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 796 · prototype

```
void FHLSLMaterialTranslator::SetBaseMaterialAttribute(const FGuid & InAttributeID)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332885)

<a id="sym-1333389"></a>

## FHLSLMaterialTranslator::GetTopCustomOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 798 · prototype

```
UMaterialExpressionCustomOutput * FHLSLMaterialTranslator::GetTopCustomOutput()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332886)

<a id="sym-1333390"></a>

## FHLSLMaterialTranslator::PushParameterOwner

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 800 · prototype

```
void FHLSLMaterialTranslator::PushParameterOwner(const FMaterialParameterInfo & InOwnerInfo)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332887)

<a id="sym-1333391"></a>

## FHLSLMaterialTranslator::PopParameterOwner

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 801 · prototype

```
FMaterialParameterInfo FHLSLMaterialTranslator::PopParameterOwner()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332888)

<a id="sym-1333392"></a>

## FHLSLMaterialTranslator::GetParameterAssociationInfo

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 803 · function

```
FMaterialParameterInfo FHLSLMaterialTranslator::GetParameterAssociationInfo()
```

AST · строки 803–807

```
805 Вызывает check(ParameterOwnerStack.Num())
806 Возвращает ParameterOwnerStack.Last()
```

<a id="sym-1333393"></a>

## FHLSLMaterialTranslator::GetCurrentShaderFrequency

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 809 · prototype

```
EShaderFrequency FHLSLMaterialTranslator::GetCurrentShaderFrequency() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332889)

<a id="sym-1333394"></a>

## FHLSLMaterialTranslator::IsTangentSpaceNormal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 811 · prototype

```
bool FHLSLMaterialTranslator::IsTangentSpaceNormal() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332890)

<a id="sym-1333395"></a>

## FHLSLMaterialTranslator::GetMaterialShadingModels

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 813 · prototype

```
FMaterialShadingModelField FHLSLMaterialTranslator::GetMaterialShadingModels() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332891)

<a id="sym-1333396"></a>

## FHLSLMaterialTranslator::GetCompiledShadingModels

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 814 · prototype

```
FMaterialShadingModelField FHLSLMaterialTranslator::GetCompiledShadingModels() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332892)

<a id="sym-1333397"></a>

## FHLSLMaterialTranslator::Error

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 816 · prototype

```
int32 FHLSLMaterialTranslator::Error(const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332893)

<a id="sym-1333398"></a>

## FHLSLMaterialTranslator::AppendExpressionError

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 818 · prototype

```
void FHLSLMaterialTranslator::AppendExpressionError(UMaterialExpression * Expression,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332894)

<a id="sym-1333399"></a>

## FHLSLMaterialTranslator::CallExpression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 820 · prototype

```
int32 FHLSLMaterialTranslator::CallExpression(FMaterialExpressionKey ExpressionKey,FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332895)

<a id="sym-1333400"></a>

## FHLSLMaterialTranslator::CallExpressionExec

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 822 · prototype

```
int32 FHLSLMaterialTranslator::CallExpressionExec(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332896)

<a id="sym-1333401"></a>

## FHLSLMaterialTranslator::GetType

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 824 · prototype

```
EMaterialValueType FHLSLMaterialTranslator::GetType(int32 Code)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332899)

<a id="sym-1333402"></a>

## FHLSLMaterialTranslator::GetQualityLevel

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 825 · prototype

```
EMaterialQualityLevel::Type FHLSLMaterialTranslator::GetQualityLevel()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332900)

<a id="sym-1333403"></a>

## FHLSLMaterialTranslator::GetFeatureLevel

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 826 · prototype

```
ERHIFeatureLevel::Type FHLSLMaterialTranslator::GetFeatureLevel()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332901)

<a id="sym-1333404"></a>

## FHLSLMaterialTranslator::GetShaderPlatform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 827 · prototype

```
EShaderPlatform FHLSLMaterialTranslator::GetShaderPlatform()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332902)

<a id="sym-1333405"></a>

## FHLSLMaterialTranslator::GetTargetPlatform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 828 · prototype

```
const ITargetPlatform * FHLSLMaterialTranslator::GetTargetPlatform() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332903)

<a id="sym-1333406"></a>

## FHLSLMaterialTranslator::IsMaterialPropertyUsed

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 829 · prototype

```
bool FHLSLMaterialTranslator::IsMaterialPropertyUsed(EMaterialProperty Property,int32 PropertyChunkIndex) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332904)

<a id="sym-1333407"></a>

## FHLSLMaterialTranslator::ValidCast

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 835 · prototype

```
int32 FHLSLMaterialTranslator::ValidCast(int32 Code,EMaterialValueType DestType)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332905)

Комментарий исходника

```
Casts the passed in code to DestType, or generates a compile error if the cast is not valid. 
This will truncate a type (float4 -> float3) but not add components (float2 -> float3), however a float1 can be cast to any float type by replication.
```

<a id="sym-1333408"></a>

## FHLSLMaterialTranslator::ForceCast

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 836 · prototype

```
int32 FHLSLMaterialTranslator::ForceCast(int32 Code,EMaterialValueType DestType,uint32 ForceCastFlags=0)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332907)

<a id="sym-1333409"></a>

## FHLSLMaterialTranslator::CastShadingModelToFloat

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 838 · prototype

```
int32 FHLSLMaterialTranslator::CastShadingModelToFloat(int32 Code)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332908)

<a id="sym-1333410"></a>

## FHLSLMaterialTranslator::TruncateLWC

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 840 · prototype

```
int32 FHLSLMaterialTranslator::TruncateLWC(int32 Code)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332909)

<a id="sym-1333411"></a>

## FHLSLMaterialTranslator::PushFunction

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 843 · prototype

```
void FHLSLMaterialTranslator::PushFunction(FMaterialFunctionCompileState * FunctionState)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332912)

Комментарий исходника

```
Pushes a function onto the compiler's function stack, which indicates that compilation is entering a function.
```

<a id="sym-1333412"></a>

## FHLSLMaterialTranslator::PopFunction

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 846 · prototype

```
FMaterialFunctionCompileState * FHLSLMaterialTranslator::PopFunction()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332913)

Комментарий исходника

```
Pops a function from the compiler's function stack, which indicates that compilation is leaving a function.
```

<a id="sym-1333413"></a>

## FHLSLMaterialTranslator::GetCurrentFunctionStackDepth

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 848 · prototype

```
int32 FHLSLMaterialTranslator::GetCurrentFunctionStackDepth()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332914)

<a id="sym-1333414"></a>

## FHLSLMaterialTranslator::AccessCollectionParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 850 · prototype

```
int32 FHLSLMaterialTranslator::AccessCollectionParameter(UMaterialParameterCollection * ParameterCollection,int32 ParameterIndex,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332915)

<a id="sym-1333415"></a>

## FHLSLMaterialTranslator::CollectionTransform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 851 · prototype

```
int32 FHLSLMaterialTranslator::CollectionTransform(int32 InputIndex,const TStaticArray<int32,5> & CollectionParameters,EParameterCollectionTransformType TransformType)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332916)

<a id="sym-1333416"></a>

## FHLSLMaterialTranslator::NumericParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 853 · prototype

```
int32 FHLSLMaterialTranslator::NumericParameter(EMaterialParameterType ParameterType,FName ParameterName,const UE::Shader::FValue & DefaultValue)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332918)

<a id="sym-1333417"></a>

## FHLSLMaterialTranslator::Constant

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 854 · prototype

```
int32 FHLSLMaterialTranslator::Constant(float X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332919)

<a id="sym-1333418"></a>

## FHLSLMaterialTranslator::Constant2

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 855 · prototype

```
int32 FHLSLMaterialTranslator::Constant2(float X,float Y)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332920)

<a id="sym-1333419"></a>

## FHLSLMaterialTranslator::Constant3

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 856 · prototype

```
int32 FHLSLMaterialTranslator::Constant3(float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332921)

<a id="sym-1333420"></a>

## FHLSLMaterialTranslator::Constant4

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 857 · prototype

```
int32 FHLSLMaterialTranslator::Constant4(float X,float Y,float Z,float W)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332922)

<a id="sym-1333421"></a>

## FHLSLMaterialTranslator::GenericConstant

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 858 · prototype

```
int32 FHLSLMaterialTranslator::GenericConstant(const UE::Shader::FValue & Value)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332923)

<a id="sym-1333422"></a>

## FHLSLMaterialTranslator::ViewProperty

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 860 · prototype

```
int32 FHLSLMaterialTranslator::ViewProperty(EMaterialExposedViewProperty Property,bool bInvProperty)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332924)

<a id="sym-1333423"></a>

## FHLSLMaterialTranslator::IsOrthographic

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 861 · prototype

```
int32 FHLSLMaterialTranslator::IsOrthographic()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332925)

<a id="sym-1333424"></a>

## FHLSLMaterialTranslator::GameTime

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 863 · prototype

```
int32 FHLSLMaterialTranslator::GameTime(bool bPeriodic,float Period)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332926)

<a id="sym-1333425"></a>

## FHLSLMaterialTranslator::RealTime

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 864 · prototype

```
int32 FHLSLMaterialTranslator::RealTime(bool bPeriodic,float Period)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332927)

<a id="sym-1333426"></a>

## FHLSLMaterialTranslator::DeltaTime

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 865 · prototype

```
int32 FHLSLMaterialTranslator::DeltaTime()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332928)

<a id="sym-1333427"></a>

## FHLSLMaterialTranslator::PeriodicHint

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 867 · prototype

```
int32 FHLSLMaterialTranslator::PeriodicHint(int32 PeriodicCode)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332929)

<a id="sym-1333428"></a>

## FHLSLMaterialTranslator::Sine

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 869 · prototype

```
int32 FHLSLMaterialTranslator::Sine(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332930)

<a id="sym-1333429"></a>

## FHLSLMaterialTranslator::Cosine

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 870 · prototype

```
int32 FHLSLMaterialTranslator::Cosine(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332931)

<a id="sym-1333430"></a>

## FHLSLMaterialTranslator::Tangent

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 871 · prototype

```
int32 FHLSLMaterialTranslator::Tangent(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332932)

<a id="sym-1333431"></a>

## FHLSLMaterialTranslator::Arcsine

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 872 · prototype

```
int32 FHLSLMaterialTranslator::Arcsine(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332933)

<a id="sym-1333432"></a>

## FHLSLMaterialTranslator::ArcsineFast

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 873 · prototype

```
int32 FHLSLMaterialTranslator::ArcsineFast(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332934)

<a id="sym-1333433"></a>

## FHLSLMaterialTranslator::Arccosine

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 874 · prototype

```
int32 FHLSLMaterialTranslator::Arccosine(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332935)

<a id="sym-1333434"></a>

## FHLSLMaterialTranslator::ArccosineFast

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 875 · prototype

```
int32 FHLSLMaterialTranslator::ArccosineFast(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332936)

<a id="sym-1333435"></a>

## FHLSLMaterialTranslator::Arctangent

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 876 · prototype

```
int32 FHLSLMaterialTranslator::Arctangent(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332937)

<a id="sym-1333436"></a>

## FHLSLMaterialTranslator::ArctangentFast

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 877 · prototype

```
int32 FHLSLMaterialTranslator::ArctangentFast(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332938)

<a id="sym-1333437"></a>

## FHLSLMaterialTranslator::Arctangent2

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 878 · prototype

```
int32 FHLSLMaterialTranslator::Arctangent2(int32 Y,int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332939)

<a id="sym-1333438"></a>

## FHLSLMaterialTranslator::Arctangent2Fast

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 879 · prototype

```
int32 FHLSLMaterialTranslator::Arctangent2Fast(int32 Y,int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332940)

<a id="sym-1333439"></a>

## FHLSLMaterialTranslator::Floor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 880 · prototype

```
int32 FHLSLMaterialTranslator::Floor(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332941)

<a id="sym-1333440"></a>

## FHLSLMaterialTranslator::Ceil

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 881 · prototype

```
int32 FHLSLMaterialTranslator::Ceil(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332942)

<a id="sym-1333441"></a>

## FHLSLMaterialTranslator::Round

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 882 · prototype

```
int32 FHLSLMaterialTranslator::Round(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332943)

<a id="sym-1333442"></a>

## FHLSLMaterialTranslator::Truncate

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 883 · prototype

```
int32 FHLSLMaterialTranslator::Truncate(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332944)

<a id="sym-1333443"></a>

## FHLSLMaterialTranslator::Sign

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 884 · prototype

```
int32 FHLSLMaterialTranslator::Sign(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332945)

<a id="sym-1333444"></a>

## FHLSLMaterialTranslator::Frac

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 885 · prototype

```
int32 FHLSLMaterialTranslator::Frac(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332946)

<a id="sym-1333445"></a>

## FHLSLMaterialTranslator::Fmod

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 886 · prototype

```
int32 FHLSLMaterialTranslator::Fmod(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332947)

<a id="sym-1333446"></a>

## FHLSLMaterialTranslator::Modulo

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 887 · prototype

```
int32 FHLSLMaterialTranslator::Modulo(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332948)

<a id="sym-1333447"></a>

## FHLSLMaterialTranslator::Abs

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 895 · prototype

```
int32 FHLSLMaterialTranslator::Abs(int32 X)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332949)

Комментарий исходника

```
Creates the new shader code chunk needed for the Abs expression

@param	X - Index to the FMaterialCompiler::CodeChunk entry for the input expression
@return	Index to the new FMaterialCompiler::CodeChunk entry for this expression
```

<a id="sym-1333448"></a>

## FHLSLMaterialTranslator::ReflectionVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 897 · prototype

```
int32 FHLSLMaterialTranslator::ReflectionVector()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332950)

<a id="sym-1333449"></a>

## FHLSLMaterialTranslator::ReflectionAboutCustomWorldNormal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 899 · prototype

```
int32 FHLSLMaterialTranslator::ReflectionAboutCustomWorldNormal(int32 CustomWorldNormal,int32 bNormalizeCustomWorldNormal)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332951)

<a id="sym-1333450"></a>

## FHLSLMaterialTranslator::CameraVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 901 · prototype

```
int32 FHLSLMaterialTranslator::CameraVector()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332952)

<a id="sym-1333451"></a>

## FHLSLMaterialTranslator::LightVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 902 · prototype

```
int32 FHLSLMaterialTranslator::LightVector()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332953)

<a id="sym-1333452"></a>

## FHLSLMaterialTranslator::GetViewportUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 904 · prototype

```
int32 FHLSLMaterialTranslator::GetViewportUV()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332954)

<a id="sym-1333453"></a>

## FHLSLMaterialTranslator::GetPixelPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 906 · prototype

```
int32 FHLSLMaterialTranslator::GetPixelPosition()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332955)

<a id="sym-1333454"></a>

## FHLSLMaterialTranslator::ParticleMacroUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 908 · prototype

```
int32 FHLSLMaterialTranslator::ParticleMacroUV()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332956)

<a id="sym-1333455"></a>

## FHLSLMaterialTranslator::ParticleSubUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 909 · prototype

```
int32 FHLSLMaterialTranslator::ParticleSubUV(int32 TextureIndex,EMaterialSamplerType SamplerType,int32 MipValue0Index,int32 MipValue1Index,ETextureMipValueMode MipValueMode,bool bBlend)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332957)

<a id="sym-1333456"></a>

## FHLSLMaterialTranslator::ParticleSubUVProperty

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 910 · prototype

```
int32 FHLSLMaterialTranslator::ParticleSubUVProperty(int32 PropertyIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332958)

<a id="sym-1333457"></a>

## FHLSLMaterialTranslator::ParticleColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 911 · prototype

```
int32 FHLSLMaterialTranslator::ParticleColor()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332959)

<a id="sym-1333458"></a>

## FHLSLMaterialTranslator::ParticlePosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 912 · prototype

```
int32 FHLSLMaterialTranslator::ParticlePosition(EPositionOrigin OriginType)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332960)

<a id="sym-1333459"></a>

## FHLSLMaterialTranslator::ParticleRadius

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 913 · prototype

```
int32 FHLSLMaterialTranslator::ParticleRadius()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332961)

<a id="sym-1333460"></a>

## FHLSLMaterialTranslator::SphericalParticleOpacity

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 915 · prototype

```
int32 FHLSLMaterialTranslator::SphericalParticleOpacity(int32 Density)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332962)

<a id="sym-1333461"></a>

## FHLSLMaterialTranslator::ParticleRelativeTime

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 917 · prototype

```
int32 FHLSLMaterialTranslator::ParticleRelativeTime()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332963)

<a id="sym-1333462"></a>

## FHLSLMaterialTranslator::ParticleMotionBlurFade

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 918 · prototype

```
int32 FHLSLMaterialTranslator::ParticleMotionBlurFade()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332964)

<a id="sym-1333463"></a>

## FHLSLMaterialTranslator::ParticleRandom

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 919 · prototype

```
int32 FHLSLMaterialTranslator::ParticleRandom()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332965)

<a id="sym-1333464"></a>

## FHLSLMaterialTranslator::ParticleDirection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 920 · prototype

```
int32 FHLSLMaterialTranslator::ParticleDirection()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332966)

<a id="sym-1333465"></a>

## FHLSLMaterialTranslator::ParticleSpeed

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 921 · prototype

```
int32 FHLSLMaterialTranslator::ParticleSpeed()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332967)

<a id="sym-1333466"></a>

## FHLSLMaterialTranslator::ParticleSize

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 922 · prototype

```
int32 FHLSLMaterialTranslator::ParticleSize()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332968)

<a id="sym-1333467"></a>

## FHLSLMaterialTranslator::ParticleSpriteRotation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 923 · prototype

```
int32 FHLSLMaterialTranslator::ParticleSpriteRotation()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332969)

<a id="sym-1333468"></a>

## FHLSLMaterialTranslator::LocalPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 925 · prototype

```
int32 FHLSLMaterialTranslator::LocalPosition(EPositionIncludedOffsets IncludedOffsets,ELocalPositionOrigin OriginType)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332970)

<a id="sym-1333469"></a>

## FHLSLMaterialTranslator::WorldPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 926 · prototype

```
int32 FHLSLMaterialTranslator::WorldPosition(EWorldPositionIncludedOffsets WorldPositionIncludedOffsets)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332971)

<a id="sym-1333470"></a>

## FHLSLMaterialTranslator::ObjectWorldPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 928 · prototype

```
int32 FHLSLMaterialTranslator::ObjectWorldPosition(EPositionOrigin OriginType)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332972)

<a id="sym-1333471"></a>

## FHLSLMaterialTranslator::ObjectRadius

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 929 · prototype

```
int32 FHLSLMaterialTranslator::ObjectRadius()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332973)

<a id="sym-1333472"></a>

## FHLSLMaterialTranslator::ObjectBounds

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 930 · prototype

```
int32 FHLSLMaterialTranslator::ObjectBounds()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332974)

<a id="sym-1333473"></a>

## FHLSLMaterialTranslator::ObjectLocalBounds

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 932 · prototype

```
int32 FHLSLMaterialTranslator::ObjectLocalBounds(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332975)

<a id="sym-1333474"></a>

## FHLSLMaterialTranslator::InstanceLocalBounds

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 933 · prototype

```
int32 FHLSLMaterialTranslator::InstanceLocalBounds(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332976)

<a id="sym-1333475"></a>

## FHLSLMaterialTranslator::PreSkinnedLocalBounds

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 934 · prototype

```
int32 FHLSLMaterialTranslator::PreSkinnedLocalBounds(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332977)

<a id="sym-1333476"></a>

## FHLSLMaterialTranslator::DistanceCullFade

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 936 · prototype

```
int32 FHLSLMaterialTranslator::DistanceCullFade()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332978)

<a id="sym-1333477"></a>

## FHLSLMaterialTranslator::ActorWorldPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 938 · prototype

```
int32 FHLSLMaterialTranslator::ActorWorldPosition(EPositionOrigin OriginType)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332979)

<a id="sym-1333478"></a>

## FHLSLMaterialTranslator::DynamicBranch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 940 · prototype

```
int32 FHLSLMaterialTranslator::DynamicBranch(int32 Condition,int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332980)

<a id="sym-1333479"></a>

## FHLSLMaterialTranslator::If

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 941 · prototype

```
int32 FHLSLMaterialTranslator::If(int32 A,int32 B,int32 AGreaterThanB,int32 AEqualsB,int32 ALessThanB,int32 ThresholdArg)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332982)

<a id="sym-1333480"></a>

## FHLSLMaterialTranslator::AllocateSlot

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 943 · prototype

```
void FHLSLMaterialTranslator::AllocateSlot(TBitArray<> & InBitArray,int32 InSlotIndex,int32 InSlotCount=1) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332983)

<a id="sym-1333481"></a>

## FHLSLMaterialTranslator::MaterialBakingWorldPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 946 · prototype

```
int32 FHLSLMaterialTranslator::MaterialBakingWorldPosition()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332984)

<a id="sym-1333482"></a>

## FHLSLMaterialTranslator::TextureCoordinate

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 949 · prototype

```
int32 FHLSLMaterialTranslator::TextureCoordinate(uint32 CoordinateIndex,bool UnMirrorU,bool UnMirrorV)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332985)

<a id="sym-1333483"></a>

## FHLSLMaterialTranslator::SetPotentiallyManipulateTexCoords

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 950 · prototype

```
void FHLSLMaterialTranslator::SetPotentiallyManipulateTexCoords()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332986)

<a id="sym-1333484"></a>

## FHLSLMaterialTranslator::AcquireVTStackIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 952 · prototype

```
uint32 FHLSLMaterialTranslator::AcquireVTStackIndex(const FMaterialVTSampleInfo & SampleInfo,const FString & UV_Value,const FString & UV_Ddx,const FString & UV_Ddy)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332987)

<a id="sym-1333485"></a>

## FHLSLMaterialTranslator::TextureSample

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 959 · prototype

```
int32 FHLSLMaterialTranslator::TextureSample(int32 TextureIndex,int32 CoordinateIndex,EMaterialSamplerType SamplerType,int32 MipValue0Index=INDEX_NONE,int32 MipValue1Index=INDEX_NONE,ETextureMipValueMode MipValueMode=TMVM_None,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset,ETextureGatherMode GatherMode=TGM_None,int32 TextureReferenceIndex=INDEX_NONE,bool AutomaticViewMipBias=false,bool AdaptiveVirtualTexture=false,bool EnableFeedback=true)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332991)

<a id="sym-1333486"></a>

## FHLSLMaterialTranslator::TextureProperty

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 974 · prototype

```
int32 FHLSLMaterialTranslator::TextureProperty(int32 TextureIndex,EMaterialExposedTextureProperty Property)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332993)

<a id="sym-1333487"></a>

## FHLSLMaterialTranslator::TextureFromCollection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 975 · prototype

```
int32 FHLSLMaterialTranslator::TextureFromCollection(int32 TextureCollectionCodeIndex,int32 IndexIntoCollection,EMaterialValueType ResultTextureType)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332995)

<a id="sym-1333488"></a>

## FHLSLMaterialTranslator::TextureStreamingInfo

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 977 · prototype

```
int32 FHLSLMaterialTranslator::TextureStreamingInfo(int32 TextureReferenceIndex,int32 TextureIndex,int32 CoordinateIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332996)

<a id="sym-1333489"></a>

## FHLSLMaterialTranslator::FindOrAddMaterialTagStack

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 979 · prototype

```
FMaterialCacheTag & FHLSLMaterialTranslator::FindOrAddMaterialTagStack(const FMaterialCacheTagLayout & Layout)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333001)

<a id="sym-1333490"></a>

## FHLSLMaterialTranslator::MaterialCacheTextureDescriptor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 981 · prototype

```
int32 FHLSLMaterialTranslator::MaterialCacheTextureDescriptor(const FMaterialCacheTagLayout & Layout,int32 PrimitiveIDIndex,uint32 LayerIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333002)

<a id="sym-1333491"></a>

## FHLSLMaterialTranslator::SampleMaterialCache

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 982 · prototype

```
int32 FHLSLMaterialTranslator::SampleMaterialCache(const FMaterialCacheTagLayout & Layout,int32 PrimitiveIDIndex,int32 TexCoordIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333003)

<a id="sym-1333492"></a>

## FHLSLMaterialTranslator::DefaultMaterialCacheAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 983 · prototype

```
int32 FHLSLMaterialTranslator::DefaultMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332997)

<a id="sym-1333493"></a>

## FHLSLMaterialTranslator::SetMaterialCacheAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 984 · prototype

```
int32 FHLSLMaterialTranslator::SetMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout,int32 AttributeSet,int32 AttributeIndex,int32 Value)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332998)

<a id="sym-1333494"></a>

## FHLSLMaterialTranslator::GetMaterialCacheAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 985 · prototype

```
int32 FHLSLMaterialTranslator::GetMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout,int32 AttributeSet,int32 AttributeIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332999)

<a id="sym-1333495"></a>

## FHLSLMaterialTranslator::MaterialCacheOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 986 · prototype

```
int32 FHLSLMaterialTranslator::MaterialCacheOutput(UMaterialExpressionCustomOutput * CustomOutput,const FMaterialCacheTagLayout & Layout,int32 AttributeSet)
```

[Разбор связанной реализации](symbols-1333.md#sym-1333000)

<a id="sym-1333496"></a>

## FHLSLMaterialTranslator::TextureDecalMipmapLevel

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 988 · prototype

```
int32 FHLSLMaterialTranslator::TextureDecalMipmapLevel(int32 TextureSizeInput)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333004)

<a id="sym-1333497"></a>

## FHLSLMaterialTranslator::TextureDecalDerivative

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 989 · prototype

```
int32 FHLSLMaterialTranslator::TextureDecalDerivative(bool bDDY)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333005)

<a id="sym-1333498"></a>

## FHLSLMaterialTranslator::DecalColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 991 · prototype

```
int32 FHLSLMaterialTranslator::DecalColor()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333006)

<a id="sym-1333499"></a>

## FHLSLMaterialTranslator::DecalLifetimeOpacity

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 992 · prototype

```
int32 FHLSLMaterialTranslator::DecalLifetimeOpacity()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333007)

<a id="sym-1333500"></a>

## FHLSLMaterialTranslator::PixelDepth

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 994 · prototype

```
int32 FHLSLMaterialTranslator::PixelDepth()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333008)

<a id="sym-1333501"></a>

## FHLSLMaterialTranslator::GetScreenAlignedUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 997 · prototype

```
int32 FHLSLMaterialTranslator::GetScreenAlignedUV(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333009)

Комментарий исходника

```
Calculate screen aligned UV coordinates from an offset fraction or texture coordinate
```

<a id="sym-1333502"></a>

## FHLSLMaterialTranslator::SceneDepth

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 999 · prototype

```
int32 FHLSLMaterialTranslator::SceneDepth(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333010)

<a id="sym-1333503"></a>

## FHLSLMaterialTranslator::SceneTextureLookup

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1002 · prototype

```
int32 FHLSLMaterialTranslator::SceneTextureLookup(int32 ViewportUV,uint32 InSceneTextureId,bool bFiltered,bool bClamped,bool bUnused)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333011)

Комментарий исходника

```
@param SceneTextureId of type ESceneTextureId e.g. PPI_SubsurfaceColor
```

<a id="sym-1333504"></a>

## FHLSLMaterialTranslator::GetSceneTextureViewSize

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1004 · prototype

```
int32 FHLSLMaterialTranslator::GetSceneTextureViewSize(int32 SceneTextureId,bool InvProperty)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333012)

<a id="sym-1333505"></a>

## FHLSLMaterialTranslator::FindOrAddUserSceneTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1006 · prototype

```
int32 FHLSLMaterialTranslator::FindOrAddUserSceneTexture(FName UserSceneTextureName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332880)

<a id="sym-1333506"></a>

## FHLSLMaterialTranslator::DBufferTextureLookup

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1008 · prototype

```
int32 FHLSLMaterialTranslator::DBufferTextureLookup(int32 ViewportUV,uint32 DBufferTextureIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333015)

<a id="sym-1333507"></a>

## FHLSLMaterialTranslator::PathTracingBufferTextureLookup

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1010 · prototype

```
int32 FHLSLMaterialTranslator::PathTracingBufferTextureLookup(int32 ViewportUV,uint32 PathTracingBufferTextureIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333016)

<a id="sym-1333508"></a>

## FHLSLMaterialTranslator::UseSceneTextureId

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1013 · prototype

```
void FHLSLMaterialTranslator::UseSceneTextureId(ESceneTextureId SceneTextureId,bool bTextureLookup)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333013)

Комментарий исходника

```
@param bTextureLookup true: texture, false:no texture lookup, usually to get the size
```

<a id="sym-1333509"></a>

## FHLSLMaterialTranslator::SceneColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1015 · prototype

```
int32 FHLSLMaterialTranslator::SceneColor(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333014)

<a id="sym-1333510"></a>

## FHLSLMaterialTranslator::Switch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1017 · prototype

```
int32 FHLSLMaterialTranslator::Switch(int32 SwitchValueInput,int32 DefaultInput,TArray<int32> & CompiledInputs)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333017)

<a id="sym-1333511"></a>

## FHLSLMaterialTranslator::Texture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1018 · prototype

```
int32 FHLSLMaterialTranslator::Texture(UTexture * InTexture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset,ETextureMipValueMode MipValueMode=TMVM_None)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333018)

<a id="sym-1333512"></a>

## FHLSLMaterialTranslator::TextureParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1019 · prototype

```
int32 FHLSLMaterialTranslator::TextureParameter(FName ParameterName,UTexture * DefaultValue,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333019)

<a id="sym-1333513"></a>

## FHLSLMaterialTranslator::TextureCollection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1021 · prototype

```
int32 FHLSLMaterialTranslator::TextureCollection(UTextureCollection * TextureCollection,int32 & TextureCollectionReferenceIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333020)

<a id="sym-1333514"></a>

## FHLSLMaterialTranslator::TextureCollectionParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1022 · prototype

```
int32 FHLSLMaterialTranslator::TextureCollectionParameter(FName ParameterName,UTextureCollection * DefaultValue,int32 & TextureCollectionReferenceIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333021)

<a id="sym-1333515"></a>

## FHLSLMaterialTranslator::TextureCollectionCount

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1023 · prototype

```
int32 FHLSLMaterialTranslator::TextureCollectionCount(int32 InTextureCollectionCodeIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333022)

<a id="sym-1333516"></a>

## FHLSLMaterialTranslator::VirtualTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1025 · prototype

```
int32 FHLSLMaterialTranslator::VirtualTexture(URuntimeVirtualTexture * InTexture,int32 TextureLayerIndex,int32 PageTableLayerIndex,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333023)

<a id="sym-1333517"></a>

## FHLSLMaterialTranslator::VirtualTextureParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1026 · prototype

```
int32 FHLSLMaterialTranslator::VirtualTextureParameter(FName ParameterName,URuntimeVirtualTexture * DefaultValue,int32 TextureLayerIndex,int32 PageTableLayerIndex,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333024)

<a id="sym-1333518"></a>

## FHLSLMaterialTranslator::VirtualTextureUniform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1027 · prototype

```
int32 FHLSLMaterialTranslator::VirtualTextureUniform(int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333025)

<a id="sym-1333519"></a>

## FHLSLMaterialTranslator::VirtualTextureUniform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1028 · prototype

```
int32 FHLSLMaterialTranslator::VirtualTextureUniform(FName ParameterName,int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333026)

<a id="sym-1333520"></a>

## FHLSLMaterialTranslator::VirtualTextureWorldToUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1029 · prototype

```
int32 FHLSLMaterialTranslator::VirtualTextureWorldToUV(int32 WorldPositionIndex,int32 P0,int32 P1,int32 P2,EPositionOrigin PositionOrigin)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333027)

<a id="sym-1333521"></a>

## FHLSLMaterialTranslator::VirtualTextureUnpack

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1030 · prototype

```
int32 FHLSLMaterialTranslator::VirtualTextureUnpack(int32 CodeIndex0,int32 CodeIndex1,int32 CodeIndex2,int32 P0,EVirtualTextureUnpackType UnpackType)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333028)

<a id="sym-1333522"></a>

## FHLSLMaterialTranslator::VirtualTextureCustomData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1031 · prototype

```
int32 FHLSLMaterialTranslator::VirtualTextureCustomData()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333029)

<a id="sym-1333523"></a>

## FHLSLMaterialTranslator::ExternalTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1033 · prototype

```
int32 FHLSLMaterialTranslator::ExternalTexture(const FGuid & ExternalTextureGuid)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333030)

<a id="sym-1333524"></a>

## FHLSLMaterialTranslator::ExternalTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1034 · prototype

```
int32 FHLSLMaterialTranslator::ExternalTexture(UTexture * InTexture,int32 & TextureReferenceIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333031)

<a id="sym-1333525"></a>

## FHLSLMaterialTranslator::ExternalTextureParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1035 · prototype

```
int32 FHLSLMaterialTranslator::ExternalTextureParameter(FName ParameterName,UTexture * DefaultValue,int32 & TextureReferenceIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333032)

<a id="sym-1333526"></a>

## FHLSLMaterialTranslator::ExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1036 · prototype

```
int32 FHLSLMaterialTranslator::ExternalTextureCoordinateScaleRotation(int32 TextureReferenceIndex,TOptional<FName> ParameterName)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333033)

<a id="sym-1333527"></a>

## FHLSLMaterialTranslator::ExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1037 · prototype

```
int32 FHLSLMaterialTranslator::ExternalTextureCoordinateScaleRotation(const FGuid & ExternalTextureGuid)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333034)

<a id="sym-1333528"></a>

## FHLSLMaterialTranslator::ExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1038 · prototype

```
int32 FHLSLMaterialTranslator::ExternalTextureCoordinateOffset(int32 TextureReferenceIndex,TOptional<FName> ParameterName)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333035)

<a id="sym-1333529"></a>

## FHLSLMaterialTranslator::ExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1039 · prototype

```
int32 FHLSLMaterialTranslator::ExternalTextureCoordinateOffset(const FGuid & ExternalTextureGuid)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333036)

<a id="sym-1333530"></a>

## FHLSLMaterialTranslator::SparseVolumeTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1041 · prototype

```
int32 FHLSLMaterialTranslator::SparseVolumeTexture(USparseVolumeTexture * Texture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333269)

<a id="sym-1333531"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1042 · prototype

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureParameter(FName ParameterName,USparseVolumeTexture * InDefaultTexture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333270)

<a id="sym-1333532"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureUniform

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1043 · prototype

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureUniform(int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333271)

<a id="sym-1333533"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureUniformParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1044 · prototype

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureUniformParameter(FName ParameterName,int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333272)

<a id="sym-1333534"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureSamplePageTable

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1045 · prototype

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureSamplePageTable(int32 SparseVolumeTextureIndex,int32 UVWIndex,int32 MipLevelIndex,ESamplerSourceMode SamplerSource,bool bIsManualLinearMipMapSecondSample)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333274)

<a id="sym-1333535"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureSamplePhysicalTileData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1046 · prototype

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureSamplePhysicalTileData(int32 SparseVolumeTextureIndex,int32 VoxelCoordIndex,int32 PhysicalTileDataIdxIndex,bool bIsManualLinearMipMapSecondSample)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333275)

<a id="sym-1333536"></a>

## FHLSLMaterialTranslator::SparseVolumeTextureSample

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1047 · prototype

```
int32 FHLSLMaterialTranslator::SparseVolumeTextureSample(int32 SparseVolumeTextureIndex,int32 UVWIndex,int32 MipValue0Index,int32 MipValue1Index,int32 PhysicalTileDataIdxIndex,ETextureMipValueMode MipValueMode,ESamplerSourceMode SamplerSource)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333276)

<a id="sym-1333537"></a>

## FHLSLMaterialTranslator::GetReferencedTexture

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1049 · prototype

```
UObject * FHLSLMaterialTranslator::GetReferencedTexture(int32 Index)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333037)

<a id="sym-1333538"></a>

## FHLSLMaterialTranslator::GetReferencedTextureCollection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1050 · prototype

```
UTextureCollection * FHLSLMaterialTranslator::GetReferencedTextureCollection(int32 Index)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333038)

<a id="sym-1333539"></a>

## FHLSLMaterialTranslator::StaticBool

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1052 · prototype

```
int32 FHLSLMaterialTranslator::StaticBool(bool bValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333039)

<a id="sym-1333540"></a>

## FHLSLMaterialTranslator::StaticBoolParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1053 · prototype

```
int32 FHLSLMaterialTranslator::StaticBoolParameter(FName ParameterName,bool bDefaultValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333041)

<a id="sym-1333541"></a>

## FHLSLMaterialTranslator::DynamicBoolParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1054 · prototype

```
int32 FHLSLMaterialTranslator::DynamicBoolParameter(FName ParameterName,bool bDefaultValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333040)

<a id="sym-1333542"></a>

## FHLSLMaterialTranslator::StaticComponentMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1055 · prototype

```
int32 FHLSLMaterialTranslator::StaticComponentMask(int32 Vector,FName ParameterName,bool bDefaultR,bool bDefaultG,bool bDefaultB,bool bDefaultA)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333042)

<a id="sym-1333543"></a>

## FHLSLMaterialTranslator::GetMaterialLayers

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1056 · prototype

```
const FMaterialLayersFunctions * FHLSLMaterialTranslator::GetMaterialLayers()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333043)

<a id="sym-1333544"></a>

## FHLSLMaterialTranslator::FeedbackMaterialLayersInstancedGraphFromCompilation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1058 · prototype

```
void FHLSLMaterialTranslator::FeedbackMaterialLayersInstancedGraphFromCompilation(const FMaterialLayersFunctions * InLayers)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333044)

<a id="sym-1333545"></a>

## FHLSLMaterialTranslator::GetStaticBoolValue

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1060 · prototype

```
bool FHLSLMaterialTranslator::GetStaticBoolValue(int32 BoolIndex,bool & bSucceeded)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333045)

<a id="sym-1333546"></a>

## FHLSLMaterialTranslator::StaticTerrainLayerWeight

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1062 · prototype

```
int32 FHLSLMaterialTranslator::StaticTerrainLayerWeight(FName ParameterName,int32 Default,bool bTextureArray=false)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333046)

<a id="sym-1333547"></a>

## FHLSLMaterialTranslator::ExternalCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1064 · prototype

```
int32 FHLSLMaterialTranslator::ExternalCode(const FMaterialExternalCodeDeclaration & InExternalCode)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333047)

<a id="sym-1333548"></a>

## FHLSLMaterialTranslator::FontSignedDistanceData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1066 · prototype

```
int32 FHLSLMaterialTranslator::FontSignedDistanceData()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333048)

<a id="sym-1333549"></a>

## FHLSLMaterialTranslator::VertexColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1068 · prototype

```
int32 FHLSLMaterialTranslator::VertexColor()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333049)

<a id="sym-1333550"></a>

## FHLSLMaterialTranslator::MeshPaintTextureCoordinateIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1069 · prototype

```
int32 FHLSLMaterialTranslator::MeshPaintTextureCoordinateIndex()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333050)

<a id="sym-1333551"></a>

## FHLSLMaterialTranslator::MeshPaintTextureDescriptor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1070 · prototype

```
int32 FHLSLMaterialTranslator::MeshPaintTextureDescriptor()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333051)

<a id="sym-1333552"></a>

## FHLSLMaterialTranslator::MeshPaintTextureReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1071 · prototype

```
int32 FHLSLMaterialTranslator::MeshPaintTextureReplace(int32 Invalid,int32 Valid)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333052)

<a id="sym-1333553"></a>

## FHLSLMaterialTranslator::PreSkinnedPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1073 · prototype

```
int32 FHLSLMaterialTranslator::PreSkinnedPosition()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333053)

<a id="sym-1333554"></a>

## FHLSLMaterialTranslator::PreSkinnedNormal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1074 · prototype

```
int32 FHLSLMaterialTranslator::PreSkinnedNormal()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333054)

<a id="sym-1333555"></a>

## FHLSLMaterialTranslator::VertexInterpolator

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1076 · prototype

```
int32 FHLSLMaterialTranslator::VertexInterpolator(uint32 InterpolatorIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333055)

<a id="sym-1333556"></a>

## FHLSLMaterialTranslator::Add

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1078 · prototype

```
int32 FHLSLMaterialTranslator::Add(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333068)

<a id="sym-1333557"></a>

## FHLSLMaterialTranslator::Sub

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1079 · prototype

```
int32 FHLSLMaterialTranslator::Sub(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333069)

<a id="sym-1333558"></a>

## FHLSLMaterialTranslator::Mul

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1080 · prototype

```
int32 FHLSLMaterialTranslator::Mul(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333070)

<a id="sym-1333559"></a>

## FHLSLMaterialTranslator::Div

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1081 · prototype

```
int32 FHLSLMaterialTranslator::Div(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333071)

<a id="sym-1333560"></a>

## FHLSLMaterialTranslator::Dot

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1082 · prototype

```
int32 FHLSLMaterialTranslator::Dot(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333072)

<a id="sym-1333561"></a>

## FHLSLMaterialTranslator::Cross

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1083 · prototype

```
int32 FHLSLMaterialTranslator::Cross(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333073)

<a id="sym-1333562"></a>

## FHLSLMaterialTranslator::Power

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1084 · prototype

```
int32 FHLSLMaterialTranslator::Power(int32 Base,int32 Exponent)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333074)

<a id="sym-1333563"></a>

## FHLSLMaterialTranslator::Exponential

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1085 · prototype

```
int32 FHLSLMaterialTranslator::Exponential(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333075)

<a id="sym-1333564"></a>

## FHLSLMaterialTranslator::Exponential2

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1086 · prototype

```
int32 FHLSLMaterialTranslator::Exponential2(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333076)

<a id="sym-1333565"></a>

## FHLSLMaterialTranslator::Logarithm

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1087 · prototype

```
int32 FHLSLMaterialTranslator::Logarithm(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333077)

<a id="sym-1333566"></a>

## FHLSLMaterialTranslator::Logarithm2

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1088 · prototype

```
int32 FHLSLMaterialTranslator::Logarithm2(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333078)

<a id="sym-1333567"></a>

## FHLSLMaterialTranslator::Logarithm10

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1089 · prototype

```
int32 FHLSLMaterialTranslator::Logarithm10(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333079)

<a id="sym-1333568"></a>

## FHLSLMaterialTranslator::SquareRoot

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1090 · prototype

```
int32 FHLSLMaterialTranslator::SquareRoot(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333080)

<a id="sym-1333569"></a>

## FHLSLMaterialTranslator::Length

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1091 · prototype

```
int32 FHLSLMaterialTranslator::Length(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333081)

<a id="sym-1333570"></a>

## FHLSLMaterialTranslator::Normalize

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1092 · prototype

```
int32 FHLSLMaterialTranslator::Normalize(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333082)

<a id="sym-1333571"></a>

## FHLSLMaterialTranslator::Step

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1093 · prototype

```
int32 FHLSLMaterialTranslator::Step(int32 Y,int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333083)

<a id="sym-1333572"></a>

## FHLSLMaterialTranslator::SmoothStep

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1094 · prototype

```
int32 FHLSLMaterialTranslator::SmoothStep(int32 X,int32 Y,int32 A)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333084)

<a id="sym-1333573"></a>

## FHLSLMaterialTranslator::InvLerp

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1095 · prototype

```
int32 FHLSLMaterialTranslator::InvLerp(int32 X,int32 Y,int32 A)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333085)

<a id="sym-1333574"></a>

## FHLSLMaterialTranslator::Lerp

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1096 · prototype

```
int32 FHLSLMaterialTranslator::Lerp(int32 A,int32 B,int32 S)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333086)

<a id="sym-1333575"></a>

## FHLSLMaterialTranslator::Min

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1097 · prototype

```
int32 FHLSLMaterialTranslator::Min(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333087)

<a id="sym-1333576"></a>

## FHLSLMaterialTranslator::Max

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1098 · prototype

```
int32 FHLSLMaterialTranslator::Max(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333088)

<a id="sym-1333577"></a>

## FHLSLMaterialTranslator::Clamp

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1099 · prototype

```
int32 FHLSLMaterialTranslator::Clamp(int32 X,int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333089)

<a id="sym-1333578"></a>

## FHLSLMaterialTranslator::Saturate

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1100 · prototype

```
int32 FHLSLMaterialTranslator::Saturate(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333090)

<a id="sym-1333579"></a>

## FHLSLMaterialTranslator::ComponentMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1101 · prototype

```
int32 FHLSLMaterialTranslator::ComponentMask(int32 Vector,bool R,bool G,bool B,bool A)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333094)

<a id="sym-1333580"></a>

## FHLSLMaterialTranslator::VectorComponent

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1102 · prototype

```
int32 FHLSLMaterialTranslator::VectorComponent(int32 Vector,int32 Component)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333092)

<a id="sym-1333581"></a>

## FHLSLMaterialTranslator::BitfieldExtract

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1103 · prototype

```
int32 FHLSLMaterialTranslator::BitfieldExtract(int32 Value,int32 BitOffset,int32 BitCount)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333093)

<a id="sym-1333582"></a>

## FHLSLMaterialTranslator::AppendVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1104 · prototype

```
int32 FHLSLMaterialTranslator::AppendVector(int32 A,int32 B)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333095)

<a id="sym-1333583"></a>

## FHLSLMaterialTranslator::HsvToRgb

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1105 · prototype

```
int32 FHLSLMaterialTranslator::HsvToRgb(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333096)

<a id="sym-1333584"></a>

## FHLSLMaterialTranslator::RgbToHsv

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1106 · prototype

```
int32 FHLSLMaterialTranslator::RgbToHsv(int32 X)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333097)

<a id="sym-1333585"></a>

## FHLSLMaterialTranslator::TransformBase

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1108 · prototype

```
int32 FHLSLMaterialTranslator::TransformBase(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A,int AWComponent)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333102)

<a id="sym-1333586"></a>

## FHLSLMaterialTranslator::TransformVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1110 · prototype

```
int32 FHLSLMaterialTranslator::TransformVector(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333103)

<a id="sym-1333587"></a>

## FHLSLMaterialTranslator::TransformPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1111 · prototype

```
int32 FHLSLMaterialTranslator::TransformPosition(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333104)

<a id="sym-1333588"></a>

## FHLSLMaterialTranslator::TransformVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1113 · function

```
int32 FHLSLMaterialTranslator::TransformVector(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,int32 A)
```

AST · строки 1113–1117

```
1115 Объявляет — FTransformParameters Parameters{};
1116 Возвращает TransformVector(SourceCoordBasis, DestCoordBasis, Parameters, A)
```

<a id="sym-1333589"></a>

## FHLSLMaterialTranslator::TransformPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1119 · function

```
int32 FHLSLMaterialTranslator::TransformPosition(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,int32 A)
```

AST · строки 1119–1123

```
1121 Объявляет — FTransformParameters Parameters{};
1122 Возвращает TransformPosition(SourceCoordBasis, DestCoordBasis, Parameters, A)
```

<a id="sym-1333590"></a>

## FHLSLMaterialTranslator::CalculatePeriodicWorldPositionOrigin

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1125 · prototype

```
int32 FHLSLMaterialTranslator::CalculatePeriodicWorldPositionOrigin(int TileScaleIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333105)

<a id="sym-1333591"></a>

## FHLSLMaterialTranslator::TransformNormalFromRequestedBasisToWorld

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1126 · prototype

```
int32 FHLSLMaterialTranslator::TransformNormalFromRequestedBasisToWorld(int32 NormalCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333106)

<a id="sym-1333592"></a>

## FHLSLMaterialTranslator::DynamicParameter

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1127 · prototype

```
int32 FHLSLMaterialTranslator::DynamicParameter(FLinearColor & DefaultValue,uint32 ParameterIndex=0)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333107)

<a id="sym-1333593"></a>

## FHLSLMaterialTranslator::LightmapUVs

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1128 · prototype

```
int32 FHLSLMaterialTranslator::LightmapUVs()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333108)

<a id="sym-1333594"></a>

## FHLSLMaterialTranslator::PrecomputedAOMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1129 · prototype

```
int32 FHLSLMaterialTranslator::PrecomputedAOMask()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333109)

<a id="sym-1333595"></a>

## FHLSLMaterialTranslator::GIReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1130 · prototype

```
int32 FHLSLMaterialTranslator::GIReplace(int32 Direct,int32 StaticIndirect,int32 DynamicIndirect)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333113)

<a id="sym-1333596"></a>

## FHLSLMaterialTranslator::ShadowReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1131 · prototype

```
int32 FHLSLMaterialTranslator::ShadowReplace(int32 Default,int32 Shadow)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333114)

<a id="sym-1333597"></a>

## FHLSLMaterialTranslator::NaniteReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1132 · prototype

```
int32 FHLSLMaterialTranslator::NaniteReplace(int32 Default,int32 Nanite)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333115)

<a id="sym-1333598"></a>

## FHLSLMaterialTranslator::MaterialCache

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1133 · prototype

```
int32 FHLSLMaterialTranslator::MaterialCache(int32 Default,int32 MaterialCache)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333116)

<a id="sym-1333599"></a>

## FHLSLMaterialTranslator::ReflectionCapturePassSwitch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1134 · prototype

```
int32 FHLSLMaterialTranslator::ReflectionCapturePassSwitch(int32 Default,int32 Reflection)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333117)

<a id="sym-1333600"></a>

## FHLSLMaterialTranslator::RayTracingQualitySwitchReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1136 · prototype

```
int32 FHLSLMaterialTranslator::RayTracingQualitySwitchReplace(int32 Normal,int32 RayTraced)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333118)

<a id="sym-1333601"></a>

## FHLSLMaterialTranslator::PathTracingQualitySwitchReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1137 · prototype

```
int32 FHLSLMaterialTranslator::PathTracingQualitySwitchReplace(int32 Normal,int32 PathTraced)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333119)

<a id="sym-1333602"></a>

## FHLSLMaterialTranslator::PathTracingRayTypeSwitch

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1138 · prototype

```
int32 FHLSLMaterialTranslator::PathTracingRayTypeSwitch(int32 Main,int32 Shadow,int32 IndirectDiffuse,int32 IndirectSpecular,int32 IndirectVolume)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333120)

<a id="sym-1333603"></a>

## FHLSLMaterialTranslator::LightmassReplace

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1139 · prototype

```
int32 FHLSLMaterialTranslator::LightmassReplace(int32 Realtime,int32 Lightmass)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333121)

<a id="sym-1333604"></a>

## FHLSLMaterialTranslator::ObjectOrientation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1141 · prototype

```
int32 FHLSLMaterialTranslator::ObjectOrientation()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333122)

<a id="sym-1333605"></a>

## FHLSLMaterialTranslator::RotateAboutAxis

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1143 · prototype

```
int32 FHLSLMaterialTranslator::RotateAboutAxis(int32 NormalizedRotationAxisAndAngleIndex,int32 PositionOnAxisIndex,int32 PositionIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333123)

<a id="sym-1333606"></a>

## FHLSLMaterialTranslator::TwoSidedSign

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1145 · prototype

```
int32 FHLSLMaterialTranslator::TwoSidedSign()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333124)

<a id="sym-1333607"></a>

## FHLSLMaterialTranslator::VertexNormal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1146 · prototype

```
int32 FHLSLMaterialTranslator::VertexNormal()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333125)

<a id="sym-1333608"></a>

## FHLSLMaterialTranslator::VertexTangent

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1147 · prototype

```
int32 FHLSLMaterialTranslator::VertexTangent()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333126)

<a id="sym-1333609"></a>

## FHLSLMaterialTranslator::PixelNormalWS

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1148 · prototype

```
int32 FHLSLMaterialTranslator::PixelNormalWS()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333127)

<a id="sym-1333610"></a>

## FHLSLMaterialTranslator::IsFirstPerson

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1149 · prototype

```
int32 FHLSLMaterialTranslator::IsFirstPerson()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333128)

<a id="sym-1333611"></a>

## FHLSLMaterialTranslator::DDX

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1151 · prototype

```
int32 FHLSLMaterialTranslator::DDX(int32 A)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333130)

<a id="sym-1333612"></a>

## FHLSLMaterialTranslator::DDY

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1152 · prototype

```
int32 FHLSLMaterialTranslator::DDY(int32 A)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333131)

<a id="sym-1333613"></a>

## FHLSLMaterialTranslator::Derivative

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1159 · prototype

```
int32 FHLSLMaterialTranslator::Derivative(int32 A,EDervativeComponent Component)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333129)

<a id="sym-1333614"></a>

## FHLSLMaterialTranslator::AntialiasedTextureMask

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1161 · prototype

```
int32 FHLSLMaterialTranslator::AntialiasedTextureMask(int32 Tex,int32 UV,float Threshold,uint8 Channel)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333132)

<a id="sym-1333615"></a>

## FHLSLMaterialTranslator::DepthOfFieldFunction

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1162 · prototype

```
int32 FHLSLMaterialTranslator::DepthOfFieldFunction(int32 Depth,int32 FunctionValueIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333133)

<a id="sym-1333616"></a>

## FHLSLMaterialTranslator::PostVolumeUserFlagTestFunction

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1163 · prototype

```
int32 FHLSLMaterialTranslator::PostVolumeUserFlagTestFunction(int32 Input)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333134)

<a id="sym-1333617"></a>

## FHLSLMaterialTranslator::Sobol

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1164 · prototype

```
int32 FHLSLMaterialTranslator::Sobol(int32 Cell,int32 Index,int32 Seed)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333135)

<a id="sym-1333618"></a>

## FHLSLMaterialTranslator::TemporalSobol

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1165 · prototype

```
int32 FHLSLMaterialTranslator::TemporalSobol(int32 Index,int32 Seed)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333136)

<a id="sym-1333619"></a>

## FHLSLMaterialTranslator::Noise

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1166 · prototype

```
int32 FHLSLMaterialTranslator::Noise(int32 Position,EPositionOrigin PositionOrigin,float Scale,int32 Quality,uint8 NoiseFunction,bool bTurbulence,int32 Levels,float OutputMin,float OutputMax,float LevelScale,int32 FilterWidth,bool bTiling,uint32 RepeatSize)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333137)

<a id="sym-1333620"></a>

## FHLSLMaterialTranslator::VectorNoise

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1167 · prototype

```
int32 FHLSLMaterialTranslator::VectorNoise(int32 Position,EPositionOrigin PositionOrigin,int32 Quality,uint8 NoiseFunction,bool bTiling,uint32 TileSize)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333138)

<a id="sym-1333621"></a>

## FHLSLMaterialTranslator::ScalarBlueNoise

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1168 · prototype

```
int32 FHLSLMaterialTranslator::ScalarBlueNoise()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333139)

<a id="sym-1333622"></a>

## FHLSLMaterialTranslator::BlackBody

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1170 · prototype

```
int32 FHLSLMaterialTranslator::BlackBody(int32 Temp)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333140)

<a id="sym-1333623"></a>

## FHLSLMaterialTranslator::GetHairUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1172 · prototype

```
int32 FHLSLMaterialTranslator::GetHairUV()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333141)

<a id="sym-1333624"></a>

## FHLSLMaterialTranslator::GetHairDimensions

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1173 · prototype

```
int32 FHLSLMaterialTranslator::GetHairDimensions()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333142)

<a id="sym-1333625"></a>

## FHLSLMaterialTranslator::GetHairSeed

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1174 · prototype

```
int32 FHLSLMaterialTranslator::GetHairSeed()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333143)

<a id="sym-1333626"></a>

## FHLSLMaterialTranslator::GetHairClumpID

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1175 · prototype

```
int32 FHLSLMaterialTranslator::GetHairClumpID()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333144)

<a id="sym-1333627"></a>

## FHLSLMaterialTranslator::GetHairTangent

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1176 · prototype

```
int32 FHLSLMaterialTranslator::GetHairTangent(bool bUseTangentSpace)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333145)

<a id="sym-1333628"></a>

## FHLSLMaterialTranslator::GetHairRootUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1177 · prototype

```
int32 FHLSLMaterialTranslator::GetHairRootUV()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333146)

<a id="sym-1333629"></a>

## FHLSLMaterialTranslator::GetHairBaseColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1178 · prototype

```
int32 FHLSLMaterialTranslator::GetHairBaseColor()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333147)

<a id="sym-1333630"></a>

## FHLSLMaterialTranslator::GetHairAO

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1179 · prototype

```
int32 FHLSLMaterialTranslator::GetHairAO()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333149)

<a id="sym-1333631"></a>

## FHLSLMaterialTranslator::GetHairRoughness

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1180 · prototype

```
int32 FHLSLMaterialTranslator::GetHairRoughness()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333148)

<a id="sym-1333632"></a>

## FHLSLMaterialTranslator::GetHairDepth

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1181 · prototype

```
int32 FHLSLMaterialTranslator::GetHairDepth()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333150)

<a id="sym-1333633"></a>

## FHLSLMaterialTranslator::GetHairCoverage

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1182 · prototype

```
int32 FHLSLMaterialTranslator::GetHairCoverage()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333151)

<a id="sym-1333634"></a>

## FHLSLMaterialTranslator::GetHairAuxilaryData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1183 · prototype

```
int32 FHLSLMaterialTranslator::GetHairAuxilaryData()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333152)

<a id="sym-1333635"></a>

## FHLSLMaterialTranslator::GetHairAtlasUVs

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1184 · prototype

```
int32 FHLSLMaterialTranslator::GetHairAtlasUVs()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333153)

<a id="sym-1333636"></a>

## FHLSLMaterialTranslator::GetHairGroupIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1185 · prototype

```
int32 FHLSLMaterialTranslator::GetHairGroupIndex()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333154)

<a id="sym-1333637"></a>

## FHLSLMaterialTranslator::GetHairColorFromMelanin

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1186 · prototype

```
int32 FHLSLMaterialTranslator::GetHairColorFromMelanin(int32 Melanin,int32 Redness,int32 DyeColor)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333155)

<a id="sym-1333638"></a>

## FHLSLMaterialTranslator::DistanceToNearestSurface

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1187 · prototype

```
int32 FHLSLMaterialTranslator::DistanceToNearestSurface(int32 PositionArg,EPositionOrigin PositionOrigin)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333156)

<a id="sym-1333639"></a>

## FHLSLMaterialTranslator::DistanceFieldGradient

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1188 · prototype

```
int32 FHLSLMaterialTranslator::DistanceFieldGradient(int32 PositionArg,EPositionOrigin PositionOrigin)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333157)

<a id="sym-1333640"></a>

## FHLSLMaterialTranslator::DistanceFieldApproxAO

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1189 · prototype

```
int32 FHLSLMaterialTranslator::DistanceFieldApproxAO(int32 PositionArg,EPositionOrigin PositionOrigin,int32 NormalArg,int32 BaseDistanceArg,int32 RadiusArg,uint32 NumSteps,float StepScale)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333158)

<a id="sym-1333641"></a>

## FHLSLMaterialTranslator::ProcessPhysicsField

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1190 · prototype

```
int32 FHLSLMaterialTranslator::ProcessPhysicsField(int32 PositionArg,EPositionOrigin PositionOrigin,const int32 OutputType,const int32 TargetIndex,const bool bSampleField)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333159)

<a id="sym-1333642"></a>

## FHLSLMaterialTranslator::AtmosphericFogColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1191 · prototype

```
int32 FHLSLMaterialTranslator::AtmosphericFogColor(int32 WorldPosition,EPositionOrigin PositionOrigin)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333160)

<a id="sym-1333643"></a>

## FHLSLMaterialTranslator::AtmosphericLightVector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1192 · prototype

```
int32 FHLSLMaterialTranslator::AtmosphericLightVector()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333161)

<a id="sym-1333644"></a>

## FHLSLMaterialTranslator::AtmosphericLightColor

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1193 · prototype

```
int32 FHLSLMaterialTranslator::AtmosphericLightColor()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333162)

<a id="sym-1333645"></a>

## FHLSLMaterialTranslator::SkyAtmosphereLightIlluminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1195 · prototype

```
int32 FHLSLMaterialTranslator::SkyAtmosphereLightIlluminance(int32 WorldPosition,EPositionOrigin PositionOrigin,int32 LightIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333163)

<a id="sym-1333646"></a>

## FHLSLMaterialTranslator::SkyAtmosphereLightIlluminanceOnGround

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1196 · prototype

```
int32 FHLSLMaterialTranslator::SkyAtmosphereLightIlluminanceOnGround(int32 LightIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333164)

<a id="sym-1333647"></a>

## FHLSLMaterialTranslator::SkyAtmosphereLightDirection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1197 · prototype

```
int32 FHLSLMaterialTranslator::SkyAtmosphereLightDirection(int32 LightIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333165)

<a id="sym-1333648"></a>

## FHLSLMaterialTranslator::SkyAtmosphereLightDiskLuminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1198 · prototype

```
int32 FHLSLMaterialTranslator::SkyAtmosphereLightDiskLuminance(int32 LightIndex,int32 OverrideAtmosphereLightDiscCosHalfApexAngle)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333166)

<a id="sym-1333649"></a>

## FHLSLMaterialTranslator::SkyAtmosphereViewLuminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1199 · prototype

```
int32 FHLSLMaterialTranslator::SkyAtmosphereViewLuminance(int32 WorldDirectionOverrideCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333167)

<a id="sym-1333650"></a>

## FHLSLMaterialTranslator::SkyAtmosphereAerialPerspective

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1200 · prototype

```
int32 FHLSLMaterialTranslator::SkyAtmosphereAerialPerspective(int32 WorldPosition,EPositionOrigin PositionOrigin)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333168)

<a id="sym-1333651"></a>

## FHLSLMaterialTranslator::SkyAtmosphereDistantLightScatteredLuminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1201 · prototype

```
int32 FHLSLMaterialTranslator::SkyAtmosphereDistantLightScatteredLuminance()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333169)

<a id="sym-1333652"></a>

## FHLSLMaterialTranslator::SkyLightEnvMapSample

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1202 · prototype

```
int32 FHLSLMaterialTranslator::SkyLightEnvMapSample(int32 DirectionCodeChunk,int32 RoughnessCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333170)

<a id="sym-1333653"></a>

## FHLSLMaterialTranslator::MainDirectionalLightIlluminance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1203 · prototype

```
int32 FHLSLMaterialTranslator::MainDirectionalLightIlluminance()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333171)

<a id="sym-1333654"></a>

## FHLSLMaterialTranslator::MainDirectionalLightDirection

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1204 · prototype

```
int32 FHLSLMaterialTranslator::MainDirectionalLightDirection()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333172)

<a id="sym-1333655"></a>

## FHLSLMaterialTranslator::SceneDepthWithoutWater

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1207 · prototype

```
int32 FHLSLMaterialTranslator::SceneDepthWithoutWater(int32 Offset,int32 ViewportUV,bool bUseOffset,float FallbackDepth)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333173)

Комментарий исходника

```
Water
```

<a id="sym-1333656"></a>

## FHLSLMaterialTranslator::GetCloudSampleAltitude

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1209 · prototype

```
int32 FHLSLMaterialTranslator::GetCloudSampleAltitude()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333174)

<a id="sym-1333657"></a>

## FHLSLMaterialTranslator::GetCloudSampleAltitudeInLayer

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1210 · prototype

```
int32 FHLSLMaterialTranslator::GetCloudSampleAltitudeInLayer()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333175)

<a id="sym-1333658"></a>

## FHLSLMaterialTranslator::GetCloudSampleNormAltitudeInLayer

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1211 · prototype

```
int32 FHLSLMaterialTranslator::GetCloudSampleNormAltitudeInLayer()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333176)

<a id="sym-1333659"></a>

## FHLSLMaterialTranslator::GetCloudSampleShadowSampleDistance

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1212 · prototype

```
int32 FHLSLMaterialTranslator::GetCloudSampleShadowSampleDistance()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333177)

<a id="sym-1333660"></a>

## FHLSLMaterialTranslator::GetVolumeSampleConservativeDensity

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1213 · prototype

```
int32 FHLSLMaterialTranslator::GetVolumeSampleConservativeDensity()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333178)

<a id="sym-1333661"></a>

## FHLSLMaterialTranslator::GetCloudEmptySpaceSkippingSphereCenterWorldPosition

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1214 · prototype

```
int32 FHLSLMaterialTranslator::GetCloudEmptySpaceSkippingSphereCenterWorldPosition()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333179)

<a id="sym-1333662"></a>

## FHLSLMaterialTranslator::GetCloudEmptySpaceSkippingSphereRadius

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1215 · prototype

```
int32 FHLSLMaterialTranslator::GetCloudEmptySpaceSkippingSphereRadius()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333180)

<a id="sym-1333663"></a>

## FHLSLMaterialTranslator::CustomPrimitiveData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1217 · prototype

```
int32 FHLSLMaterialTranslator::CustomPrimitiveData(int32 OutputIndex,EMaterialValueType Type)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333181)

<a id="sym-1333664"></a>

## FHLSLMaterialTranslator::ShadingModel

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1219 · prototype

```
int32 FHLSLMaterialTranslator::ShadingModel(EMaterialShadingModel InSelectedShadingModel)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333182)

<a id="sym-1333665"></a>

## FHLSLMaterialTranslator::MapARPassthroughCameraUV

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1221 · prototype

```
int32 FHLSLMaterialTranslator::MapARPassthroughCameraUV(int32 UV)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333242)

<a id="sym-1333666"></a>

## FHLSLMaterialTranslator::CustomExpression

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1223 · prototype

```
int32 FHLSLMaterialTranslator::CustomExpression(class UMaterialExpressionCustom * Custom,int32 OutputIndex,TArray<int32> & CompiledInputs)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333244)

<a id="sym-1333667"></a>

## FHLSLMaterialTranslator::CustomOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1224 · prototype

```
int32 FHLSLMaterialTranslator::CustomOutput(class UMaterialExpressionCustomOutput * Custom,int32 OutputIndex,int32 OutputCode,EMaterialCustomOutputFlags Flags)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333246)

<a id="sym-1333668"></a>

## FHLSLMaterialTranslator::CustomOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1225 · prototype

```
int32 FHLSLMaterialTranslator::CustomOutput(const FString & CustomOutputName,const FString & OutputTypeString,const FString & FunctionName,int32 OutputIndex,int32 OutputCode,EMaterialCustomOutputFlags Flags)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333245)

<a id="sym-1333669"></a>

## FHLSLMaterialTranslator::PushRuntimeVirtualTextureOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1227 · prototype

```
int32 FHLSLMaterialTranslator::PushRuntimeVirtualTextureOutput()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333247)

<a id="sym-1333670"></a>

## FHLSLMaterialTranslator::PopRuntimeVirtualTextureOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1228 · prototype

```
int32 FHLSLMaterialTranslator::PopRuntimeVirtualTextureOutput(uint8 MaterialAttributeMask)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333248)

<a id="sym-1333671"></a>

## FHLSLMaterialTranslator::IsInRuntimeVirtualTextureOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1229 · prototype

```
bool FHLSLMaterialTranslator::IsInRuntimeVirtualTextureOutput() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333249)

<a id="sym-1333672"></a>

## FHLSLMaterialTranslator::DefaultMaterialAttributes

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1232 · prototype

```
int32 FHLSLMaterialTranslator::DefaultMaterialAttributes()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333183)

Комментарий исходника

```
Material attributes
```

<a id="sym-1333673"></a>

## FHLSLMaterialTranslator::SetMaterialAttribute

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1233 · prototype

```
int32 FHLSLMaterialTranslator::SetMaterialAttribute(int32 MaterialAttributes,int32 Value,const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333184)

<a id="sym-1333674"></a>

## FHLSLMaterialTranslator::BeginScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1236 · prototype

```
int32 FHLSLMaterialTranslator::BeginScope()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333185)

Комментарий исходника

```
Exec
```

<a id="sym-1333675"></a>

## FHLSLMaterialTranslator::BeginScope_If

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1237 · prototype

```
int32 FHLSLMaterialTranslator::BeginScope_If(int32 Condition)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333186)

<a id="sym-1333676"></a>

## FHLSLMaterialTranslator::BeginScope_Else

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1238 · prototype

```
int32 FHLSLMaterialTranslator::BeginScope_Else()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333187)

<a id="sym-1333677"></a>

## FHLSLMaterialTranslator::BeginScope_For

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1239 · prototype

```
int32 FHLSLMaterialTranslator::BeginScope_For(const UMaterialExpression * Expression,int32 StartIndex,int32 EndIndex,int32 IndexStep)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333188)

<a id="sym-1333678"></a>

## FHLSLMaterialTranslator::EndScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1240 · prototype

```
int32 FHLSLMaterialTranslator::EndScope()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333189)

<a id="sym-1333679"></a>

## FHLSLMaterialTranslator::ForLoopIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1241 · prototype

```
int32 FHLSLMaterialTranslator::ForLoopIndex(const UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333190)

<a id="sym-1333680"></a>

## FHLSLMaterialTranslator::ReturnMaterialAttributes

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1242 · prototype

```
int32 FHLSLMaterialTranslator::ReturnMaterialAttributes(int32 MaterialAttributes)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333191)

<a id="sym-1333681"></a>

## FHLSLMaterialTranslator::SetLocal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1243 · prototype

```
int32 FHLSLMaterialTranslator::SetLocal(const FName & LocalName,int32 Value)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333192)

<a id="sym-1333682"></a>

## FHLSLMaterialTranslator::GetLocal

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1244 · prototype

```
int32 FHLSLMaterialTranslator::GetLocal(const FName & LocalName)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333193)

<a id="sym-1333683"></a>

## FHLSLMaterialTranslator::NeuralOutput

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1247 · prototype

```
int32 FHLSLMaterialTranslator::NeuralOutput(int32 ViewportUV,uint32 NeuralIndexType)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333194)

Комментарий исходника

```
Neural network nodes
```

<a id="sym-1333684"></a>

## FHLSLMaterialTranslator::SubstrateCreateAndRegisterNullMaterial

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1250 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateCreateAndRegisterNullMaterial()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333204)

Комментарий исходника

```
Substrate
```

<a id="sym-1333685"></a>

## FHLSLMaterialTranslator::SubstrateSlabBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1251 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateSlabBSDF(int32 DiffuseAlbedo,int32 F0,int32 F90,int32 Roughness,int32 Anisotropy,int32 SSSProfileId,int32 SSSMFP,int32 SSSMFPScale,int32 SSSPhaseAniso,int32 SSSType,int32 EmissiveColor,int32 SecondRoughness,int32 SecondRoughnessWeight,int32 SecondRoughnessAsSimpleClearCoat,int32 ClearCoatBottomNormal,int32 FuzzAmount,int32 FuzzColor,int32 FuzzRoughness,int32 Thickness,int32 GlintValue,int32 GlintUV,int32 SpecularProfileId,bool bIsAtTheBottomOfTopology,int32 Normal,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333207)

<a id="sym-1333686"></a>

## FHLSLMaterialTranslator::SubstrateConversionFromLegacy

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1264 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateConversionFromLegacy(bool bHasDynamicShadingModel,int32 BaseColor,int32 Specular,int32 Metallic,int32 Roughness,int32 Anisotropy,int32 SubSurfaceColor,int32 SubSurfaceProfileId,int32 ClearCoat,int32 ClearCoatRoughness,int32 EmissiveColor,int32 Opacity,int32 ThinTranslucentTransmittanceColor,int32 ThinTranslucentSurfaceCoverage,int32 WaterScatteringCoefficients,int32 WaterAbsorptionCoefficients,int32 WaterPhaseG,int32 ColorScaleBehindWater,int32 ShadingModel,int32 Normal,int32 Tangent,const FString & SharedLocalBasisIndexMacro,int32 ClearCoat_Normal,int32 ClearCoat_Tangent,const FString & ClearCoat_SharedLocalBasisIndexMacro,int32 CustomTangent_Tangent,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333208)

<a id="sym-1333687"></a>

## FHLSLMaterialTranslator::SubstrateVolumetricFogCloudBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1280 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateVolumetricFogCloudBSDF(int32 Albedo,int32 Extinction,int32 EmissiveColor,int32 AmbientOcclusion,bool bEmissiveOnly)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333209)

<a id="sym-1333688"></a>

## FHLSLMaterialTranslator::SubstrateUnlitBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1281 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateUnlitBSDF(int32 EmissiveColor,int32 TransmittanceColor,int32 Normal,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333210)

<a id="sym-1333689"></a>

## FHLSLMaterialTranslator::SubstrateUIBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1282 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateUIBSDF(int32 EmissiveColor,int32 Opacity,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333211)

<a id="sym-1333690"></a>

## FHLSLMaterialTranslator::SubstrateHairBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1283 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateHairBSDF(int32 BaseColor,int32 Scatter,int32 Specular,int32 Roughness,int32 Backlit,int32 EmissiveColor,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333212)

<a id="sym-1333691"></a>

## FHLSLMaterialTranslator::SubstrateEyeBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1284 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateEyeBSDF(int32 DiffuseColor,int32 Roughness,int32 IrisMask,int32 IrisDistance,int32 EmissiveColor,int32 CorneaNormal,int32 IrisNormal,int32 IrisPlaneNormal,int32 SSSProfileId,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333213)

<a id="sym-1333692"></a>

## FHLSLMaterialTranslator::SubstrateSingleLayerWaterBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1285 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateSingleLayerWaterBSDF(int32 BaseColor,int32 Metallic,int32 Specular,int32 Roughness,int32 EmissiveColor,int32 TopMaterialOpacity,int32 WaterAlbedo,int32 WaterExtinction,int32 WaterPhaseG,int32 ColorScaleBehindWater,int32 Normal,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333214)

<a id="sym-1333693"></a>

## FHLSLMaterialTranslator::SubstrateToonBSDF

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1289 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateToonBSDF(int32 ToonProfileId,int32 BaseColor,int32 Metallic,int32 Specular,int32 Roughness,int32 EmissiveColor,int32 Normal,int32 PatternUVs,int32 Anisotropy,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333215)

<a id="sym-1333694"></a>

## FHLSLMaterialTranslator::SubstrateHorizontalMixing

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1296 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateHorizontalMixing(int32 Background,int32 Foreground,int32 Mix,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333216)

<a id="sym-1333695"></a>

## FHLSLMaterialTranslator::SubstrateHorizontalMixingParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1297 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateHorizontalMixingParameterBlending(int32 Background,int32 Foreground,int32 HorizontalMixCodeChunk,int32 NormalMixCodeChunk,const FString & SharedLocalBasisIndexMacro,int32 BackgroundBSDFNormalCodeChunk,int32 ForegroundBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333217)

<a id="sym-1333696"></a>

## FHLSLMaterialTranslator::SubstrateVerticalLayering

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1298 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateVerticalLayering(int32 Top,int32 Base,int32 Thickness,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333218)

<a id="sym-1333697"></a>

## FHLSLMaterialTranslator::SubstrateVerticalLayeringParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1299 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateVerticalLayeringParameterBlending(int32 Top,int32 Base,int32 Thickness,const FString & SharedLocalBasisIndexMacro,int32 TopBSDFNormalCodeChunk,int32 BaseBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333219)

<a id="sym-1333698"></a>

## FHLSLMaterialTranslator::SubstrateAdd

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1300 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateAdd(int32 A,int32 B,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333220)

<a id="sym-1333699"></a>

## FHLSLMaterialTranslator::SubstrateAddParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1301 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateAddParameterBlending(int32 A,int32 B,int32 AMixWeight,const FString & SharedLocalBasisIndexMacro,int32 ABSDFNormalCodeChunk,int32 BBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333221)

<a id="sym-1333700"></a>

## FHLSLMaterialTranslator::SubstrateWeight

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1302 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateWeight(int32 A,int32 Weight,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333222)

<a id="sym-1333701"></a>

## FHLSLMaterialTranslator::SubstrateWeightParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1303 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateWeightParameterBlending(int32 A,int32 Weight,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333223)

<a id="sym-1333702"></a>

## FHLSLMaterialTranslator::SubstrateSelectParameterBlending

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1304 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateSelectParameterBlending(int32 A,int32 B,int32 SelectValue,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333224)

<a id="sym-1333703"></a>

## FHLSLMaterialTranslator::SubstrateTransmittanceToMFP

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1305 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateTransmittanceToMFP(int32 TransmittanceColor,int32 DesiredThickness,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333225)

<a id="sym-1333704"></a>

## FHLSLMaterialTranslator::SubstrateMetalnessToDiffuseAlbedoF0

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1306 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateMetalnessToDiffuseAlbedoF0(int32 BaseColor,int32 Specular,int32 Metallic,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333226)

<a id="sym-1333705"></a>

## FHLSLMaterialTranslator::SubstrateHazinessToSecondaryRoughness

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1307 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateHazinessToSecondaryRoughness(int32 BaseRoughness,int32 Haziness,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333227)

<a id="sym-1333706"></a>

## FHLSLMaterialTranslator::SubstrateThinFilm

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1308 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateThinFilm(int32 NormalCodeChunk,int32 SpecularColorCodeChunk,int32 EdgeSpecularColorCodeChunk,int32 ThicknessCodeChunk,int32 IORCodeChunk,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333228)

<a id="sym-1333707"></a>

## FHLSLMaterialTranslator::SubstrateCompilePreview

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1309 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateCompilePreview(int32 SubstrateDataCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333229)

<a id="sym-1333708"></a>

## FHLSLMaterialTranslator::SubstrateSkipsOpacityEvaluation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1310 · prototype

```
bool FHLSLMaterialTranslator::SubstrateSkipsOpacityEvaluation()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333230)

<a id="sym-1333709"></a>

## FHLSLMaterialTranslator::SubstrateTreeStackPush

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1312 · prototype

```
FGuid FHLSLMaterialTranslator::SubstrateTreeStackPush(UMaterialExpression * Expression,uint32 InputIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333231)

<a id="sym-1333710"></a>

## FHLSLMaterialTranslator::SubstrateTreeStackGetPathUniqueId

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1313 · prototype

```
FGuid FHLSLMaterialTranslator::SubstrateTreeStackGetPathUniqueId()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333232)

<a id="sym-1333711"></a>

## FHLSLMaterialTranslator::SubstrateTreeStackGetParentPathUniqueId

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1314 · prototype

```
FGuid FHLSLMaterialTranslator::SubstrateTreeStackGetParentPathUniqueId()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333233)

<a id="sym-1333712"></a>

## FHLSLMaterialTranslator::SubstrateTreeStackPop

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1315 · prototype

```
void FHLSLMaterialTranslator::SubstrateTreeStackPop()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333234)

<a id="sym-1333713"></a>

## FHLSLMaterialTranslator::GetSubstrateTreeOutOfStackDepthOccurred

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1316 · prototype

```
bool FHLSLMaterialTranslator::GetSubstrateTreeOutOfStackDepthOccurred()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333235)

<a id="sym-1333714"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackGetThicknessIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1318 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateThicknessStackGetThicknessIndex()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333236)

<a id="sym-1333715"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackGetThicknessCode

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1319 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateThicknessStackGetThicknessCode(int32 Index)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333237)

<a id="sym-1333716"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackPush

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1320 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateThicknessStackPush(UMaterialExpression * Expression,FScalarMaterialInput * Input)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333238)

<a id="sym-1333717"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackPush

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1321 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateThicknessStackPush(UMaterialExpression * Expression,FExpressionInput * Input)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333239)

<a id="sym-1333718"></a>

## FHLSLMaterialTranslator::SubstrateThicknessStackPop

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1322 · prototype

```
void FHLSLMaterialTranslator::SubstrateThicknessStackPop()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333240)

<a id="sym-1333719"></a>

## FHLSLMaterialTranslator::GetSubstrateTranslatorData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1324 · prototype

```
struct:FSubstrateTranslatorDataInterface & FHLSLMaterialTranslator::GetSubstrateTranslatorData()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333241)

<a id="sym-1333720"></a>

## FHLSLMaterialTranslator::SubstrateCompilationRegisterOperator

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1326 · prototype

```
FSubstrateOperator & FHLSLMaterialTranslator::SubstrateCompilationRegisterOperator(int32 OperatorType,FGuid SubstrateExpressionGuid,FGuid ChildMaterialExpressionGuid,UMaterialExpression * Parent,FGuid SubstrateParentExpressionGuid,bool bUseParameterBlending=false)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333195)

<a id="sym-1333721"></a>

## FHLSLMaterialTranslator::SubstrateCompilationGetOperator

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1327 · prototype

```
FSubstrateOperator & FHLSLMaterialTranslator::SubstrateCompilationGetOperator(FGuid SubstrateExpressionGuid)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333196)

<a id="sym-1333722"></a>

## FHLSLMaterialTranslator::SubstrateCompilationGetOperatorFromIndex

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1328 · prototype

```
FSubstrateOperator * FHLSLMaterialTranslator::SubstrateCompilationGetOperatorFromIndex(int32 OperatorIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333197)

<a id="sym-1333723"></a>

## FHLSLMaterialTranslator::SubstrateCompilationInfoRegisterSharedLocalBasis

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1330 · prototype

```
FSubstrateRegisteredSharedLocalBasis FHLSLMaterialTranslator::SubstrateCompilationInfoRegisterSharedLocalBasis(int32 NormalCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333198)

<a id="sym-1333724"></a>

## FHLSLMaterialTranslator::SubstrateCompilationInfoRegisterSharedLocalBasis

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1331 · prototype

```
FSubstrateRegisteredSharedLocalBasis FHLSLMaterialTranslator::SubstrateCompilationInfoRegisterSharedLocalBasis(int32 NormalCodeChunk,int32 TangentCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333199)

<a id="sym-1333725"></a>

## FHLSLMaterialTranslator::GetSubstrateSharedLocalBasisIndexMacro

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1332 · prototype

```
FString FHLSLMaterialTranslator::GetSubstrateSharedLocalBasisIndexMacro(const FSubstrateRegisteredSharedLocalBasis & SharedLocalBasis)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333200)

<a id="sym-1333726"></a>

## FHLSLMaterialTranslator::SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1333 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 ACodeChunk,int32 BCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333201)

<a id="sym-1333727"></a>

## FHLSLMaterialTranslator::SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1334 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 TopCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333202)

<a id="sym-1333728"></a>

## FHLSLMaterialTranslator::SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1335 · prototype

```
int32 FHLSLMaterialTranslator::SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 BackgroundCodeChunk,int32 ForegroundCodeChunk,int32 HorizontalMixCodeChunk)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333203)

<a id="sym-1333729"></a>

## FHLSLMaterialTranslator::PerInstanceRandom

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1342 · prototype

```
int32 FHLSLMaterialTranslator::PerInstanceRandom()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333250)

Комментарий исходника

```
Adds code to return a random value shared by all geometry for any given instanced static mesh

@return	Code index
```

<a id="sym-1333730"></a>

## FHLSLMaterialTranslator::PerInstanceFadeAmount

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1349 · prototype

```
int32 FHLSLMaterialTranslator::PerInstanceFadeAmount()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333251)

Комментарий исходника

```
Returns a mask that either enables or disables selection on a per-instance basis when instancing

@return	Code index
```

<a id="sym-1333731"></a>

## FHLSLMaterialTranslator::PerInstanceCustomData

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1357 · prototype

```
int32 FHLSLMaterialTranslator::PerInstanceCustomData(int32 DataIndex,int32 DefaultValueIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333252)

Комментарий исходника

```
Returns a custom data on a per-instance basis when instancing
@DataIndex - index in array that represents custom data

@return	Code index
```

<a id="sym-1333732"></a>

## FHLSLMaterialTranslator::PerInstanceCustomData3Vector

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1365 · prototype

```
int32 FHLSLMaterialTranslator::PerInstanceCustomData3Vector(int32 DataIndex,int32 DefaultValueIndex)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333253)

Комментарий исходника

```
Returns a custom data on a per-instance basis when instancing
@DataIndex - index in array that represents custom data

@return	Code index
```

<a id="sym-1333733"></a>

## FHLSLMaterialTranslator::RotateScaleOffsetTexCoords

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1372 · prototype

```
int32 FHLSLMaterialTranslator::RotateScaleOffsetTexCoords(int32 TexCoordCodeIndex,int32 RotationScale,int32 Offset)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333254)

Комментарий исходника

```
Returns a float2 texture coordinate after 2x2 transform and offset applied

@return	Code index
```

<a id="sym-1333734"></a>

## FHLSLMaterialTranslator::SpeedTree

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1379 · prototype

```
int32 FHLSLMaterialTranslator::SpeedTree(int32 GeometryArg,int32 WindArg,int32 LODArg,float BillboardThreshold,bool bAccurateWindVelocities,bool bExtraBend,int32 ExtraBendArg)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333255)

Комментарий исходника

```
Handles SpeedTree vertex animation (wind, smooth LOD)

@return	Code index
```

<a id="sym-1333735"></a>

## FHLSLMaterialTranslator::EyeAdaptation

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1382 · prototype

```
int32 FHLSLMaterialTranslator::EyeAdaptation()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333256)

Комментарий исходника

```
Experimental access to the EyeAdaptation RT for Post Process materials. Can be one frame behind depending on the value of BlendableLocation.
```

<a id="sym-1333736"></a>

## FHLSLMaterialTranslator::EyeAdaptationInverse

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1385 · prototype

```
int32 FHLSLMaterialTranslator::EyeAdaptationInverse(int32 LightValueArg,int32 AlphaArg)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333257)

Комментарий исходника

```
Experimental access to the EyeAdaptation RT for applying an inverse.
```

<a id="sym-1333737"></a>

## FHLSLMaterialTranslator::CheckPrimitivePropertyCompatibity

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1387 · prototype

```
const bool FHLSLMaterialTranslator::CheckPrimitivePropertyCompatibity(const TCHAR * ExpressionName)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333258)

<a id="sym-1333738"></a>

## FHLSLMaterialTranslator::GetPrimitiveProperty

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1393 · prototype

```
int32 FHLSLMaterialTranslator::GetPrimitiveProperty(EMaterialValueType Type,const TCHAR * ExpressionName,const TCHAR * HLSLName)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333259)

Комментарий исходника

```
To only have one piece of code dealing with error handling if the Primitive constant buffer is not used.
@param Name e.g. TEXT("ObjectWorldPositionAndRadius.w")
```

<a id="sym-1333739"></a>

## FHLSLMaterialTranslator::IsCurrentlyCompilingForPreviousFrame

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1398 · prototype

```
bool FHLSLMaterialTranslator::IsCurrentlyCompilingForPreviousFrame() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333260)

Комментарий исходника

```
The compiler can run in a different state and this affects caching of sub expression, Expressions are different(e.g. ResolvedView.PrevWorldViewOrigin) when using previous frame's values.
```

<a id="sym-1333740"></a>

## FHLSLMaterialTranslator::IsDevelopmentFeatureEnabled

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1400 · prototype

```
bool FHLSLMaterialTranslator::IsDevelopmentFeatureEnabled(const FName & FeatureName) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333261)

<a id="sym-1333741"></a>

## FHLSLMaterialTranslator::TranslateMaterial

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1405 · prototype

```
void FHLSLMaterialTranslator::TranslateMaterial()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332806)

Комментарий исходника

```
Effectively performs the translation without querying the DDC first.
```

<a id="sym-1333742"></a>

## FHLSLMaterialTranslator::AsyncQueryDDC

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1411 · prototype

```
void FHLSLMaterialTranslator::AsyncQueryDDC(UE::DerivedData::FRequestOwner & DDCRequestOwner,FSharedBuffer & EnvironmentDefinesBuffer)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333263)

Комментарий исходника

```
Queries the DDC cache for a cached translation.
@return Whether the speecified key is in the DDC.
```

<a id="sym-1333743"></a>

## FHLSLMaterialTranslator::PushResultsToDDC

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1416 · prototype

```
void FHLSLMaterialTranslator::PushResultsToDDC()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333265)

Комментарий исходника

```
Pushes the final results to the DDC cache.
```

<a id="sym-1333744"></a>

## FHLSLMaterialTranslator::PrepareMaterialSourceStringParameters

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1421 · prototype

```
void FHLSLMaterialTranslator::PrepareMaterialSourceStringParameters()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333268)

Комментарий исходника

```
Prepares the material source generation parameters.
```

<a id="sym-1333745"></a>

## FHLSLMaterialTranslator::GenerateMaterialCacheSource

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1426 · prototype

```
void FHLSLMaterialTranslator::GenerateMaterialCacheSource()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333267)

Комментарий исходника

```
Generates all material cache structures and definitions
```

<a id="sym-1333746"></a>

## FHLSLMaterialTranslator::PrepareEnvironmentDefines

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1431 · prototype

```
void FHLSLMaterialTranslator::PrepareEnvironmentDefines()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333262)

Комментарий исходника

```
Prepares the Environment Defines array based on compilation results.
```

<a id="sym-1333747"></a>

## FHLSLMaterialTranslator::GenerateUniformExpressionMacro

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1434 · prototype

```
void FHLSLMaterialTranslator::GenerateUniformExpressionMacro(FStringBuilderBase & FormattedCode,const FShaderCodeChunk & CodeChunk)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332868)

<a id="sym-1333748"></a>

## FHLSLMaterialTranslator::GenerateUniformExpressionMacroDefinitions

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1435 · prototype

```
FString FHLSLMaterialTranslator::GenerateUniformExpressionMacroDefinitions()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332869)

<a id="sym-1333749"></a>

## FAddUniformExpressionScope::FAddUniformExpressionScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1481 · function

```
FAddUniformExpressionScope::FAddUniformExpressionScope(FHLSLMaterialTranslator * InTranslator)
```

AST · строки 1481–1485

```
1482 Инициализирует — : Translator(InTranslator)
1484 Операция — Translator->AddingUniformExpression++
```

<a id="sym-1333750"></a>

## FAddUniformExpressionScope::~FAddUniformExpressionScope

Source/Runtime/Engine/Private/Materials/HLSLMaterialTranslator.h, строка 1486 · function

```
FAddUniformExpressionScope::~FAddUniformExpressionScope()
```

AST · строки 1486–1490

```
1488 Операция — Translator->AddingUniformExpression--
1489 Вызывает check(Translator->AddingUniformExpression >= 0)
```

<a id="sym-1333751"></a>

## FMaterialsWithDirtyUsageFlags::MarkUsageFlagDirty

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 164 · function

```
void FMaterialsWithDirtyUsageFlags::MarkUsageFlagDirty(EMaterialUsage UsageFlag)
```

AST · строки 164–167

```
166 Обновляет MaterialFlagsThatHaveChanged операцией |= с (1u << UsageFlag)
```

<a id="sym-1333752"></a>

## FMaterialsWithDirtyUsageFlags::IsUsageFlagDirty

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 169 · function

```
bool FMaterialsWithDirtyUsageFlags::IsUsageFlagDirty(EMaterialUsage UsageFlag)
```

AST · строки 169–172

```
171 Возвращает (MaterialFlagsThatHaveChanged & (1u << UsageFlag)) != 0
```

<a id="sym-1333753"></a>

## FMaterialResource::FMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 184 · function

```
FMaterialResource::FMaterialResource()
```

AST · строки 184–189

```
185 Инициализирует — : FMaterial() , Material(nullptr) , MaterialInstance(nullptr)
188 Пустое тело функции.
```

<a id="sym-1333754"></a>

## FMaterialResource::~FMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 191 · function

```
FMaterialResource::~FMaterialResource()
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-1333755"></a>

## FMaterialResource::CompilePropertyAndSetMaterialProperty

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 195 · function

```
int32 FMaterialResource::CompilePropertyAndSetMaterialProperty(EMaterialProperty Property,FMaterialCompiler * Compiler,EShaderFrequency OverrideShaderFrequency,bool bUsePreviousFrameTime) const
```

AST · строки 195–318

```
197 Ветка препроцессора — #if WITH_EDITOR
198   Если (Compiler->ShouldStopTranslating())
200     Возвращает INDEX_NONE
205   Вызывает Compiler->SetMaterialProperty(Property, OverrideShaderFrequency, bUsePreviousFrameTime)
207   Объявляет — EShaderFrequency ShaderFrequency = Compiler->GetCurrentShaderFrequency();
209   Объявляет — int32 SelectionColorIndex = INDEX_NONE;
210   Объявляет — int32 SelectionColorToggle = INDEX_NONE;
212   Если (ShaderFrequency == SF_Pixel && GetMaterialDomain() != MD_Volume && Compiler->IsDevelopmentFeatureEnabled(NAME_SelectionColor))
217     Объявляет — int32 SelectionColorVector = Compiler->VectorParameter(NAME_SelectionColor, FLinearColor::Transparent);
218     Записывает в SelectionColorIndex значение Compiler->ComponentMask(SelectionColorVector, 1, 1, 1, 0)
219     Записывает в SelectionColorToggle значение Compiler->ComponentMask(SelectionColorVector, 0, 0, 0, 1)
223   Объявляет — UMaterialInterface* MaterialInterface = MaterialInstance ? static_cast<UMaterialInterface*>(MaterialInstance) : Material.Get();
225   Объявляет — int32 Ret = INDEX_NONE;
227   Выбор ветви — switch(Property)
229     Ветка MP_EmissiveColor
230       Если (SelectionColorIndex != INDEX_NONE)
233         Записывает в Ret значение Compiler->Lerp(MaterialInterface->CompileProperty(Compiler, MP_EmissiveColor, MFCF_ForceCast), SelectionColorIndex, SelectionColorToggle)
235       Иначе
237         Записывает в Ret значение MaterialInterface->CompileProperty(Compiler, MP_EmissiveColor)
239       Выходит из ближайшего цикла или switch — break;
241     Ветка MP_DiffuseColor
242       Записывает в Ret значение MaterialInterface->CompileProperty(Compiler, MP_DiffuseColor, MFCF_ForceCast)
243       Выходит из ближайшего цикла или switch — break;
245     Ветка MP_BaseColor
246       Записывает в Ret значение MaterialInterface->CompileProperty(Compiler, MP_BaseColor, MFCF_ForceCast)
247       Выходит из ближайшего цикла или switch — break;
249     Ветка MP_Opacity
250     Ветка MP_OpacityMask
253       Если (GetMaterialDomain() != MD_Surface || !IsOpaqueBlendMode(GetBlendMode()) || (GetShadingModels().IsLit() && !GetShadingModels().HasOnlyShadingModel(MSM_DefaultLit)))
255         Записывает в Ret значение MaterialInterface->CompileProperty(Compiler, Property)
257       Иначе
259         Записывает в Ret значение FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Property)
261       Выходит из ближайшего цикла или switch — break;
262     Ветка MP_ShadingModel
263       Если (AllowPerPixelShadingModels(Compiler->GetShaderPlatform()) || !MaterialInterface->IsShadingModelFromMaterialExpression())
266         Записывает в Ret значение MaterialInterface->CompileProperty(Compiler, Property)
268       Иначе
271         Записывает в Ret значение Compiler->ShadingModel(MSM_DefaultLit)
273       Выходит из ближайшего цикла или switch — break;
274     Ветка MP_MaterialAttributes
275       Записывает в Ret значение MaterialInterface->CompileProperty(Compiler, Property)
276       Выходит из ближайшего цикла или switch — break;
278     Ветка default
279       Записывает в Ret значение MaterialInterface->CompileProperty(Compiler, Property)
280   Операция — ;
282   Объявляет — EMaterialValueType AttributeType = FMaterialAttributeDefinitionMap::GetValueType(Property);
284   Если (Ret != INDEX_NONE)
286     Объявляет — FMaterialUniformExpression* Expression = Compiler->GetParameterUniformExpression(Ret);
288     Если (Expression && Expression->IsConstant())
291       Объявляет — EMaterialValueType ResultType = Compiler->GetParameterType(Ret);
292       Объявляет — EMaterialValueType ExactAttributeType = (AttributeType == MCT_Float) ? MCT_Float1 : AttributeType;
293       Объявляет — EMaterialValueType ExactResultType = (ResultType == MCT_Float) ? MCT_Float1 : ResultType;
295       Если (ExactAttributeType == ExactResultType)
297         Возвращает Ret
299       Иначе
299         Если (ResultType == MCT_Float || (ExactAttributeType == MCT_Float1 && ResultType & MCT_Float))
301           Возвращает Compiler->ComponentMask(Ret, true, ExactAttributeType >= MCT_Float2, ExactAttributeType >= MCT_Float3, ExactAttributeType >= MCT_Float4)
307   Если (Property != MP_MaterialAttributes)
310     Записывает в Ret значение Compiler->ForceCast(Ret, AttributeType)
312   Возвращает Ret
314   Ветка препроцессора — #else // WITH_EDITOR
315     Вызывает check(0)
316     Возвращает INDEX_NONE
```

<a id="sym-1333756"></a>

## FMaterialResource::CompileCustomAttribute

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 320 · function

```
int32 FMaterialResource::CompileCustomAttribute(const FGuid & AttributeID,FMaterialCompiler * Compiler) const
```

AST · строки 320–328

```
322 Ветка препроцессора — #if WITH_EDITOR
323   Возвращает Material->CompilePropertyEx(Compiler, AttributeID)
324   Ветка препроцессора — #else // WITH_EDITOR
325     Вызывает check(0)
326     Возвращает INDEX_NONE
```

<a id="sym-1333757"></a>

## FMaterialResource::GatherCustomOutputExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 331 · function

```
void FMaterialResource::GatherCustomOutputExpressions(TArray<UMaterialExpressionCustomOutput * > & OutCustomOutputs) const
```

Передаёт управление Material->GetAllCustomOutputExpressions с аргументами OutCustomOutputs. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает Material->GetAllCustomOutputExpressions(OutCustomOutputs)
```

<a id="sym-1333758"></a>

## FMaterialResource::GatherExpressionsForCustomInterpolators

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 336 · function

```
void FMaterialResource::GatherExpressionsForCustomInterpolators(TArray<UMaterialExpression * > & OutExpressions) const
```

Передаёт управление Material->GetAllExpressionsForCustomInterpolators с аргументами OutExpressions. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает Material->GetAllExpressionsForCustomInterpolators(OutExpressions)
```

<a id="sym-1333759"></a>

## FMaterialResource::BeginAllowCachingStaticParameterValues

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 343 · function

```
void FMaterialResource::BeginAllowCachingStaticParameterValues()
```

AST · строки 343–349

```
345 Если (MaterialInstance)
347   Вызывает MaterialInstance->BeginAllowCachingStaticParameterValues()
```

<a id="sym-1333760"></a>

## FMaterialResource::EndAllowCachingStaticParameterValues

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 351 · function

```
void FMaterialResource::EndAllowCachingStaticParameterValues()
```

AST · строки 351–357

```
353 Если (MaterialInstance)
355   Вызывает MaterialInstance->EndAllowCachingStaticParameterValues()
```

<a id="sym-1333761"></a>

## FMaterialResource::BuildShaderMapIdOverride

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 360 · function

```
void FMaterialResource::BuildShaderMapIdOverride(const FBuildShaderMapIdArgs & Args) const
```

AST · строки 360–390

```
362 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialResource::BuildShaderMapIdOverride)
364 Вызывает FMaterial::BuildShaderMapIdOverride(Args)
365 Ветка препроцессора — #if WITH_EDITOR
366   Объявляет — FMaterialShaderMapId& OutId = *Args.OutId;
367   Объявляет — const FMaterialCachedExpressionData& CachedData = GetCachedExpressionData();
368   Вызывает CachedData.AppendReferencedFunctionIdsTo(OutId.ReferencedFunctions)
369   Вызывает CachedData.AppendReferencedParameterCollectionIdsTo(OutId.ReferencedParameterCollections)
371   Записывает в OutId.ExternalCodeReferencesHash значение CachedData.GetExternalCodeReferencesHash()
373   Записывает в OutId.TextureReferencesHash значение Material->GetForceRecompileTextureIdsHash()
375   Если (MaterialInstance)
377     Записывает в OutId.BasePropertyOverridesHash значение MaterialInstance->GetBasePropertyOverridesHash()
379     Объявляет — FStaticParameterSet CompositedStaticParameters;
380     Вызывает MaterialInstance->GetStaticParameterValues(CompositedStaticParameters)
381     Вызывает OutId.UpdateFromParameterSet(CompositedStaticParameters)
383   Иначе
385     Объявляет — FStaticParameterSet CompositedStaticParameters;
386     Вызывает Material->GetStaticParameterValues(CompositedStaticParameters)
387     Вызывает OutId.UpdateFromParameterSet(CompositedStaticParameters)
```

<a id="sym-1333762"></a>

## FMaterialResource::GetStaticParameterSet

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 393 · function

```
void FMaterialResource::GetStaticParameterSet(FStaticParameterSet & OutSet) const
```

AST · строки 393–406

```
395 Вызывает FMaterial::GetStaticParameterSet(OutSet)
398 Если (MaterialInstance)
400   Вызывает MaterialInstance->GetStaticParameterValues(OutSet)
402 Иначе
404   Вызывает Material->GetStaticParameterValues(OutSet)
```

<a id="sym-1333763"></a>

## FDefaultMaterialInstance::GameThread_Destroy

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 421 · function

```
void FDefaultMaterialInstance::GameThread_Destroy()
```

AST · строки 421–429

```
423 Объявляет — FDefaultMaterialInstance* Resource = this;
424 Вызывает ENQUEUE_RENDER_COMMAND(FDestroyDefaultMaterialInstanceCommand)( [Resource](FRHICommandList& RHICmdList) { delete Resource; })
```

<a id="sym-1333764"></a>

## FDefaultMaterialInstance::GameThread_Destroy::__anon2a9f60580102

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 426 · function

```
FDefaultMaterialInstance::GameThread_Destroy::__anon2a9f60580102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [Resource]
427 Операция — delete Resource
```

<a id="sym-1333765"></a>

## FDefaultMaterialInstance::StartCacheUniformExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 431 · function

```
void FDefaultMaterialInstance::StartCacheUniformExpressions() const
```

Передаёт управление Material->StartCacheUniformExpressions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает Material->StartCacheUniformExpressions()
```

<a id="sym-1333766"></a>

## FDefaultMaterialInstance::FinishCacheUniformExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 436 · function

```
void FDefaultMaterialInstance::FinishCacheUniformExpressions() const
```

Передаёт управление Material->FinishCacheUniformExpressions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает Material->FinishCacheUniformExpressions()
```

<a id="sym-1333767"></a>

## FDefaultMaterialInstance::GetFallback

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 441 · function

```
const FMaterialRenderProxy * FDefaultMaterialInstance::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 441–450

```
443 Объявляет — const FMaterialRenderProxy* Fallback = &GetFallbackRenderProxy();
444 Если (Fallback == this)
447   Возвращает nullptr
449 Возвращает Fallback
```

<a id="sym-1333768"></a>

## FDefaultMaterialInstance::GetMaterialNoFallback

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 452 · function

```
const FMaterial * FDefaultMaterialInstance::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 452–461

```
454 Вызывает checkSlow(IsInParallelRenderingThread())
455 Объявляет — const FMaterial* MaterialResource = Material->GetMaterialResource(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel));
456 Если (MaterialResource && MaterialResource->GetRenderingThreadShaderMap())
458   Возвращает MaterialResource
460 Возвращает nullptr
```

<a id="sym-1333769"></a>

## FDefaultMaterialInstance::GetMaterialInterface

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 463 · function

```
UMaterialInterface * FDefaultMaterialInstance::GetMaterialInterface() const
```

AST · строки 463–466

```
465 Возвращает Material
```

<a id="sym-1333770"></a>

## FDefaultMaterialInstance::GetParameterValue

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 468 · function

```
bool FDefaultMaterialInstance::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 468–541

```
470 Объявляет — const FMaterialResource* MaterialResource = Material->GetMaterialResource(Context.Material.GetShaderPlatform());
471 Если (MaterialResource && MaterialResource->GetRenderingThreadShaderMap())
473   Если (Type == EMaterialParameterType::Scalar && ParameterInfo.Name == SubsurfaceProfile::GetSubsurfaceProfileParameterName())
478     Если (Substrate::IsSubstrateEnabled())
480       Объявляет — const USubsurfaceProfile* SSProfileOverrideRT = GetSubsurfaceProfileRT();
481       Объявляет — const USubsurfaceProfile* SSProfileRT = NumSubsurfaceProfileRT() > 0 ? GetSubsurfaceProfileRT(0) : nullptr;
483       Записывает в OutValue значение SubsurfaceProfile::GetSubsurfaceProfileId(SSProfileOverrideRT ? SSProfileOverrideRT : SSProfileRT)
484       Возвращает true
486     Иначе
489       Записывает в OutValue значение SubsurfaceProfile::GetSubsurfaceProfileId(GetSubsurfaceProfileRT())
490       Возвращает true
493   Иначе
493     Если (Type == EMaterialParameterType::Scalar && NumSubsurfaceProfileRT() > 0)
495       Объявляет — const USubsurfaceProfile* SSProfileOverrideRT = GetSubsurfaceProfileRT();
497       Цикл — for (uint32 It = 0, Count = NumSubsurfaceProfileRT(); It < Count; ++It)
499         Объявляет — const USubsurfaceProfile* SSProfileRT = GetSubsurfaceProfileRT(It);
500         Если (ParameterInfo.Name == SubsurfaceProfile::CreateSubsurfaceProfileParameterName(SSProfileRT))
503           Записывает в OutValue значение SubsurfaceProfile::GetSubsurfaceProfileId(SSProfileOverrideRT ? SSProfileOverrideRT : SSProfileRT)
504           Возвращает true
508     Иначе
508       Если (Type == EMaterialParameterType::Scalar && NumSpecularProfileRT() > 0)
510         Цикл — for (uint32 It=0,Count=NumSpecularProfileRT();It<Count;++It)
512           Если (ParameterInfo.Name == SpecularProfile::GetSpecularProfileParameterName(GetSpecularProfileRT(It)))
514             Объявляет — const USpecularProfile* SpecularProfile = GetSpecularProfileRT(It);
515             Объявляет — const USpecularProfile* SpecularProfileOverride = GetSpecularProfileOverrideRT();
516             Записывает в OutValue значение SpecularProfile::GetSpecularProfileId(SpecularProfileOverride ? SpecularProfileOverride : SpecularProfile)
517             Возвращает true
521       Иначе
521         Если (Type == EMaterialParameterType::Scalar && NumToonProfileRT() > 0)
523           Цикл — for (uint32 It=0,Count=NumToonProfileRT();It<Count;++It)
525             Если (ParameterInfo.Name == ToonProfile::GetToonProfileParameterName(GetToonProfileRT(It)))
527               Объявляет — const UToonProfile* ToonProfile = GetToonProfileRT(It);
528               Объявляет — const UToonProfile* ToonProfileOverride = GetToonProfileOverrideRT();
529               Записывает в OutValue значение ToonProfile::GetToonProfileId(ToonProfileOverride ? ToonProfileOverride : ToonProfile)
530               Возвращает true
535   Возвращает false
537 Иначе
539   Возвращает GetFallbackRenderProxy().GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1333771"></a>

## FDefaultMaterialInstance::GetFriendlyName

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 544 · function

```
FString FDefaultMaterialInstance::GetFriendlyName() const
```

Возвращает результат Material->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–544

```
544 Возвращает Material->GetName()
```

<a id="sym-1333772"></a>

## FDefaultMaterialInstance::FDefaultMaterialInstance

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 547 · function

```
FDefaultMaterialInstance::FDefaultMaterialInstance(UMaterial * InMaterial)
```

AST · строки 547–550

```
548 Инициализирует — : FMaterialRenderProxy(GetPathNameSafe(InMaterial)) , Material(InMaterial)
550 Пустое тело функции.
```

<a id="sym-1333773"></a>

## FDefaultMaterialInstance::GetFallbackRenderProxy

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 555 · function

```
FMaterialRenderProxy & FDefaultMaterialInstance::GetFallbackRenderProxy() const
```

Границы Ctags · строки 555–558

```
557 Возвращает *(UMaterial::GetDefaultMaterial(Material->MaterialDomain)->GetRenderProxy())
```

<a id="sym-1333774"></a>

## UMaterial::ForceNoCompilationInPostLoad

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 569 · function

```
void UMaterial::ForceNoCompilationInPostLoad(bool bForceNoCompilation)
```

AST · строки 569–574

```
571 Ветка препроцессора — #if WITH_EDITOR
572   Записывает в GAllowCompilationInPostLoad значение !bForceNoCompilation
```

<a id="sym-1333775"></a>

## UMaterialInterface::IsDefaultMaterialInitialized

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 605 · function

```
bool UMaterialInterface::IsDefaultMaterialInitialized()
```

AST · строки 605–608

```
607 Возвращает bDefaultMaterialInitialized
```

<a id="sym-1333776"></a>

## TryResolveDefaultMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 610 · function

```
UMaterial * TryResolveDefaultMaterial(int32 Domain)
```

AST · строки 610–614

```
612 Объявляет — FString ResolvedPath = ResolveIniObjectsReference(GDefaultMaterialNames[Domain]);
613 Возвращает FindObject<UMaterial>(nullptr, *ResolvedPath)
```

<a id="sym-1333777"></a>

## PoolSpecialMaterialsCompileJobs

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 618 · function

```
bool PoolSpecialMaterialsCompileJobs()
```

AST · строки 618–621

```
620 Возвращает GPoolSpecialMaterialsCompileJobs
```

<a id="sym-1333778"></a>

## MaterialImpl::ConditionalFinishInitialization

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 625 · function

```
void MaterialImpl::ConditionalFinishInitialization(int32 Domain)
```

AST · строки 625–672

```
627 Если (!bDefaultMaterialInitialized)
629   Вызывает SCOPED_BOOT_TIMING("UMaterialInterface::InitDefaultMaterials")
631   Если (!GDefaultMaterialsInitialized[Domain])
633     Объявляет — FString ResolvedPath = ResolveIniObjectsReference(GDefaultMaterialNames[Domain]);
634     Записывает в GDefaultMaterials[Domain] значение FindObject<UMaterial>(nullptr, *ResolvedPath)
635     Вызывает checkf(GDefaultMaterials[Domain] != nullptr, TEXT("Cannot load default material '%s' [Domain=%s] from path '%s'"), GDefaultMaterialNames[Domain], *MaterialDomainString((EMaterialDomain)Domain), *ResolvedPath)
636     Если (GDefaultMaterials[Domain])
638       Вызывает GDefaultMaterials[Domain]->AddToRoot()
640     Записывает в GDefaultMaterialsInitialized[Domain] значение true
643   Объявляет — bool bAllDefaultMaterialInitialized = true;
644   Цикл — for (int32 Index = 0; Index < MD_MAX; ++Index)
646     Обновляет bAllDefaultMaterialInitialized операцией &= с GDefaultMaterialsInitialized[Index]
649   Если (bAllDefaultMaterialInitialized)
651     Записывает в bDefaultMaterialInitialized значение true
655     Если (GPoolSpecialMaterialsCompileJobs == true)
657       Записывает в GPoolSpecialMaterialsCompileJobs значение false
658       Если (GShaderCompilingManager)
660         Вызывает GShaderCompilingManager->FinishAllCompilation()
666     Если (PipelineStateCache::IsPSOPrecachingEnabled() || IsPSOShaderPreloadingEnabled())
668       Вызывает UMaterialInterface::PrecacheFallbackMaterialPSOs(GDefaultMaterials[MD_Surface])
```

<a id="sym-1333779"></a>

## UMaterialInterface::InitDefaultMaterials

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 675 · function

```
void UMaterialInterface::InitDefaultMaterials()
```

AST · строки 675–713

```
679 Если (!bDefaultMaterialInitializationStarted)
681   Вызывает SCOPED_BOOT_TIMING("UMaterialInterface::InitDefaultMaterials")
682   Вызывает check(IsInGameThread())
683   Если (!IsInGameThread())
685     Завершает вызов без значения
690   Записывает в bDefaultMaterialInitializationStarted значение true
695   Вызывает UMaterialInterface::StaticClass()->GetDefaultObject()
696   Вызывает UMaterial::StaticClass()->GetDefaultObject()
698   Цикл — for (int32 Domain = 0; Domain < MD_MAX; ++Domain)
700     Объявляет — FString ResolvedPath = ResolveIniObjectsReference(GDefaultMaterialNames[Domain]);
702     Объявляет — FLoadPackageAsyncOptionalParams Params;
703     Записывает в Params.PackagePriority значение MAX_int32
704     Записывает в Params.CompletionDelegate значение MakeUnique<FLoadPackageAsyncDelegate>(FLoadPackageAsyncDelegate::CreateLambda( [Domain](const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result) { MaterialImpl::ConditionalFinishInitialization(Domain); }))
710     Вызывает LoadPackageAsync(FPackagePath::FromPackageNameChecked(FTopLevelAssetPath(ResolvedPath).GetPackageName()), MoveTemp(Params))
```

<a id="sym-1333780"></a>

## UMaterialInterface::InitDefaultMaterials::__anon2a9f60580202

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 706 · function

```
UMaterialInterface::InitDefaultMaterials::__anon2a9f60580202(const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 706–708

```
705 Захват лямбды — [Domain]
707 Вызывает MaterialImpl::ConditionalFinishInitialization(Domain)
```

<a id="sym-1333781"></a>

## UMaterialInterface::PrecacheDefaultMaterialPSOs

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 715 · function

```
void UMaterialInterface::PrecacheDefaultMaterialPSOs()
```

Передаёт управление PrecacheFallbackMaterialPSOs с аргументами GDefaultMaterials[MD_Surface]. Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает PrecacheFallbackMaterialPSOs(GDefaultMaterials[MD_Surface])
```

<a id="sym-1333782"></a>

## UMaterialInterface::PrecacheFallbackMaterialPSOs

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 720 · function

```
void UMaterialInterface::PrecacheFallbackMaterialPSOs(UMaterialInterface * MaterialInterface)
```

AST · строки 720–756

```
722 Если (!GIsRHIInitialized || (MaterialInterface == nullptr) || !UPSOPrecacheSettingsManager::GetSettings().bAllDefaultMaterialPSOs)
724   Завершает вызов без значения
727 Если (!PipelineStateCache::IsPSOPrecachingEnabled() && !IsPSOShaderPreloadingEnabled())
729   Завершает вызов без значения
732 Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPrecacheRequestIDs;
734 Объявляет — FPSOPrecacheParams PrecachePSOParams;
735 Записывает в PrecachePSOParams.bDefaultMaterial значение true
736 Записывает в PrecachePSOParams.bRequireRTDynamicGeometryUpdate значение true
737 Объявляет — FPSOPrecacheVertexFactoryDataList AllVertexFactoryTypes;
738 Цикл — for (TLinkedList<FVertexFactoryType*>::TIterator It(FVertexFactoryType::GetTypeList()); It; It.Next())
740   Объявляет — FPSOPrecacheVertexFactoryData VFData;
741   Записывает в VFData.VertexFactoryType значение *It
742   Вызывает AllVertexFactoryTypes.Add(VFData)
745 Объявляет — auto PrecachePSOs = [ & ](EComponentMobility::Type Mobility, bool bReverseCulling) { PrecachePSOParams.Mobility = Mobility; PrecachePSOParams.bReverseCulling = bReverseCulling; MaterialInterface->PrecachePSOs(AllVertexFactoryTypes, PrecachePSOParams, EPSOPrecachePriority::High, MaterialPrecacheRequestIDs); };
752 Вызывает PrecachePSOs(EComponentMobility::Static, false /*bReverseCulling*/)
753 Вызывает PrecachePSOs(EComponentMobility::Movable, false /*bReverseCulling*/)
754 Вызывает PrecachePSOs(EComponentMobility::Static, true /*bReverseCulling*/)
755 Вызывает PrecachePSOs(EComponentMobility::Movable, true /*bReverseCulling*/)
```

<a id="sym-1333783"></a>

## UMaterialInterface::PrecacheFallbackMaterialPSOs::__anon2a9f60580302

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 746 · function

```
UMaterialInterface::PrecacheFallbackMaterialPSOs::__anon2a9f60580302(EComponentMobility::Type Mobility, bool bReverseCulling)
```

Лямбда AST · строки 746–750

```
745 Захват лямбды — [ & ]
747 Записывает в PrecachePSOParams.Mobility значение Mobility
748 Записывает в PrecachePSOParams.bReverseCulling значение bReverseCulling
749 Вызывает MaterialInterface->PrecachePSOs(AllVertexFactoryTypes, PrecachePSOParams, EPSOPrecachePriority::High, MaterialPrecacheRequestIDs)
```

<a id="sym-1333784"></a>

## UMaterialInterface::PostCDOContruct

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 758 · function

```
void UMaterialInterface::PostCDOContruct()
```

AST · строки 758–765

```
760 Если (FPlatformProperties::RequiresCookedData())
762   Вызывает UMaterial::StaticClass()->GetDefaultObject()
763   Вызывает UMaterialInterface::InitDefaultMaterials()
```

<a id="sym-1333785"></a>

## UMaterialInterface::PostLoadDefaultMaterials

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 767 · function

```
void UMaterialInterface::PostLoadDefaultMaterials()
```

AST с фрагментами · строки 767–811

```
769 Вызывает LLM_SCOPE(ELLMTag::Materials)
774 Объявляет — static bool bPostLoaded = false;
775 Объявляет — static TSet<UMaterialInterface*> OnStack;
776 Если (!bPostLoaded)
778   Вызывает check(IsInGameThread())
779   Записывает в bPostLoaded значение true
781   Если (!bDefaultMaterialInitialized)
783     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialInterface::PostLoadDefaultMaterials)
785     Вызывает check(IsInGameThread())
786     Вызывает OnStack.Add(this)
787     Операция — ON_SCOPE_EXIT { OnStack.Remove(this); }
789     Цикл — for (int32 Domain = 0; Domain < MD_MAX; ++Domain)
791       Объявляет — UMaterial* Material = TryResolveDefaultMaterial(Domain);
792       Если (OnStack.Contains(Material))
795         Переходит к следующей итерации — continue;
800       Записывает в Material значение UMaterial::GetDefaultMaterial((EMaterialDomain)Domain)
801       Вызывает check(Material)
802       Если (Material)
805         Вызывает check(!Material->HasAnyFlags(RF_NeedLoad))
806         Вызывает check(!Material->HasAnyFlags(RF_NeedPostLoad))
```

<a id="sym-1333786"></a>

## UMaterialInterface::AssertDefaultMaterialsExist

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 813 · function

```
void UMaterialInterface::AssertDefaultMaterialsExist()
```

AST · строки 813–819

```
815 Цикл — for (int32 Domain = 0; Domain < MD_MAX; ++Domain)
817   Вызывает check(GDefaultMaterials[Domain] != NULL)
```

<a id="sym-1333787"></a>

## UMaterialInterface::AssertDefaultMaterialsPostLoaded

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 821 · function

```
void UMaterialInterface::AssertDefaultMaterialsPostLoaded()
```

AST · строки 821–828

```
823 Цикл — for (int32 Domain = 0; Domain < MD_MAX; ++Domain)
825   Вызывает check(GDefaultMaterials[Domain] != NULL)
826   Вызывает check(!GDefaultMaterials[Domain]->HasAnyFlags(RF_NeedPostLoad))
```

<a id="sym-1333788"></a>

## MaterialDomainString

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 830 · function

```
FString MaterialDomainString(EMaterialDomain MaterialDomain)
```

AST · строки 830–835

```
832 Объявляет — static const UEnum* Enum = StaticEnum<EMaterialDomain>();
833 Вызывает check(Enum)
834 Возвращает Enum->GetNameStringByValue(int64(MaterialDomain))
```

<a id="sym-1333789"></a>

## UE::MaterialInterface::Private::SerializeInlineShaderMaps

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 848 · function

```
void UE::MaterialInterface::Private::SerializeInlineShaderMaps(FArchive & Ar,TArray<FMaterialResource> & OutLoadedResources,const FName & SerializingAsset,const TMap<const ITargetPlatform *,TArray<FMaterialResourceForCooking>> * PlatformMaterialResourcesToSavePtr)
```

AST · строки 848–917

```
857 Вызывает LLM_SCOPE(ELLMTag::Shaders)
858 Вызывает SCOPED_LOADTIMER(SerializeInlineShaderMaps)
860 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
861 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
863 Если (Ar.IsSaving())
865   Ветка препроцессора — #if WITH_EDITOR
866     Объявляет — int32 NumResourcesToSave = 0;
867     Объявляет — const TArray<FMaterialResourceForCooking> *MaterialResourcesToSavePtr = nullptr;
868     Если (Ar.IsCooking() && Ar.IsPersistent() && !Ar.IsObjectReferenceCollector() && !Ar.ShouldSkipBulkData())
870       Вызывает check( PlatformMaterialResourcesToSavePtr )
871       Объявляет — auto& PlatformMaterialResourcesToSave = *PlatformMaterialResourcesToSavePtr;
873       Записывает в MaterialResourcesToSavePtr значение PlatformMaterialResourcesToSave.Find( Ar.CookingTarget() )
874       Вызывает check(MaterialResourcesToSavePtr != nullptr || Ar.GetLinker() == nullptr)
875       Если (MaterialResourcesToSavePtr!= nullptr )
877         Записывает в NumResourcesToSave значение MaterialResourcesToSavePtr->Num()
881     Операция — Ar << NumResourcesToSave
883     Если (MaterialResourcesToSavePtr && NumResourcesToSave > 0)
886       Объявляет — FMaterialResourceMemoryWriter ResourceAr(Ar);
887       Перебор — for (const FMaterialResourceForCooking& ResourceForCooking : *MaterialResourcesToSavePtr)
889         Объявляет — FMaterialResource& Resource = *ResourceForCooking.Resource;
890         Объявляет — FMaterialResourceWriteScope Scope(&ResourceAr, Resource);
891         Вызывает Resource.SerializeInlineShaderMap(ResourceAr)
894     Ветка препроцессора — #else
895       Объявляет — int32 NumResourcesToSave = 0;
896       Операция — Ar << NumResourcesToSave
899 Иначе
899   Если (Ar.IsLoading())
901     Объявляет — int32 NumLoadedResources = 0;
902     Операция — Ar << NumLoadedResources
904     Если (NumLoadedResources > 0)
906       Объявляет — ERHIFeatureLevel::Type FeatureLevel = ERHIFeatureLevel::Num;
907       Объявляет — EMaterialQualityLevel::Type QualityLevel = EMaterialQualityLevel::Num;
908       Вызывает OutLoadedResources.Empty(NumLoadedResources)
909       Объявляет — FMaterialResourceProxyReader ResourceAr(Ar, FeatureLevel, QualityLevel);
910       Цикл — for (int32 ResourceIndex = 0; ResourceIndex < NumLoadedResources; ++ResourceIndex)
912         Объявляет — FMaterialResource& LoadedResource = OutLoadedResources[OutLoadedResources.AddDefaulted()];
913         Вызывает LoadedResource.SerializeInlineShaderMap(ResourceAr, SerializingAsset)
```

<a id="sym-1333790"></a>

## ProcessSerializedInlineShaderMaps

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 921 · function

```
void ProcessSerializedInlineShaderMaps(UMaterialInterface * Owner,TArray<FMaterialResource> & LoadedResources,TArray<FMaterialResource * > & OutMaterialResourcesLoaded)
```

AST · строки 921–993

```
923 Вызывает LLM_SCOPE(ELLMTag::Shaders)
924 Вызывает check(IsInGameThread())
926 Если (LoadedResources.Num() == 0)
929   Завершает вызов без значения
931 Объявляет — UMaterialInstance* OwnerMaterialInstance = Cast<UMaterialInstance>(Owner);
932 Объявляет — UMaterial* OwnerMaterial = nullptr;
933 Если (OwnerMaterialInstance)
935   Записывает в OwnerMaterial значение OwnerMaterialInstance->GetBaseMaterial()
937 Иначе
939   Записывает в OwnerMaterial значение CastChecked<UMaterial>(Owner)
942 Ветка препроцессора — #if WITH_EDITORONLY_DATA
943   Объявляет — const bool bLoadingCooked = FPlatformProperties::RequiresCookedData() || Owner->GetOutermost()->bIsCookedForEditor;
944   Ветка препроцессора — #else
945     Объявляет — const bool bLoadingCooked = FPlatformProperties::RequiresCookedData();
947 Перебор — for (FMaterialResource& Resource : LoadedResources)
949   Вызывает Resource.RegisterInlineShaderMap(bLoadingCooked)
952 Объявляет — const bool bDiscardUnusedQualityLevels = CVarDiscardUnusedQualityLevels.GetValueOnAnyThread() != 0;
953 Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
955 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < LoadedResources.Num(); ResourceIndex++)
957   Объявляет — FMaterialResource& LoadedResource = LoadedResources[ResourceIndex];
958   Объявляет — FMaterialShaderMap* LoadedShaderMap = LoadedResource.GetGameThreadShaderMap();
960   Если (LoadedShaderMap && LoadedShaderMap->GetShaderPlatform() == GMaxRHIShaderPlatform)
962     Объявляет — const EMaterialQualityLevel::Type LoadedQualityLevel = LoadedShaderMap->GetShaderMapId().QualityLevel;
963     Объявляет — const ERHIFeatureLevel::Type LoadedFeatureLevel = LoadedShaderMap->GetShaderMapId().FeatureLevel;
964     Вызывает check(GShaderPlatformForFeatureLevel[LoadedFeatureLevel] == GMaxRHIShaderPlatform)
966     Объявляет — bool bIncludeShaderMap = true;
967     Если (bDiscardUnusedQualityLevels)
970       Записывает в bIncludeShaderMap значение (LoadedQualityLevel == ActiveQualityLevel) || (LoadedQualityLevel == EMaterialQualityLevel::Num)
973     Если (bIncludeShaderMap)
975       Ветка препроцессора — #if WITH_ODSC
978         Если (FODSCManager::IsODSCActive())
980           Объявляет — FMaterialShaderMap* ExistingShaderMap = FODSCManager::FindMaterialShaderMap(Owner->GetPathName(), LoadedShaderMap->GetShaderMapId());
981           Если (ExistingShaderMap)
983             Записывает в LoadedShaderMap значение ExistingShaderMap
988       Объявляет — FMaterialResource* CurrentResource = FindOrCreateMaterialResource(OutMaterialResourcesLoaded, OwnerMaterial, OwnerMaterialInstance, LoadedShaderMap->GetShaderPlatform(), LoadedQualityLevel);
989       Вызывает CurrentResource->SetInlineShaderMap(LoadedShaderMap)
```

<a id="sym-1333791"></a>

## FindMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 996 · function

```
FMaterialResource * FindMaterialResource(const TArray<FMaterialResource * > & MaterialResources,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type QualityLevel,bool bAllowDefaultQuality)
```

AST · строки 996–999

```
998 Возвращает FindMaterialResource(const_cast<TArray<FMaterialResource*>&>(MaterialResources), GetFeatureLevelShaderPlatform_Checked(InFeatureLevel), QualityLevel, bAllowDefaultQuality)
```

<a id="sym-1333792"></a>

## FindMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1002 · function

```
FMaterialResource * FindMaterialResource(TArray<FMaterialResource * > & MaterialResources,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type QualityLevel,bool bAllowDefaultQuality)
```

AST · строки 1002–1005

```
1004 Возвращает FindMaterialResource(const_cast<TArray<FMaterialResource*>&>(MaterialResources), GetFeatureLevelShaderPlatform_Checked(InFeatureLevel), QualityLevel, bAllowDefaultQuality)
```

<a id="sym-1333793"></a>

## FindMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1007 · function

```
FMaterialResource * FindMaterialResource(const TArray<FMaterialResource * > & MaterialResources,EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel,bool bAllowDefaultQuality)
```

AST · строки 1007–1010

```
1009 Возвращает FindMaterialResource(const_cast<TArray<FMaterialResource*>&>(MaterialResources), InShaderPlatform, QualityLevel, bAllowDefaultQuality)
```

<a id="sym-1333794"></a>

## FindMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1012 · function

```
FMaterialResource * FindMaterialResource(TArray<FMaterialResource * > & MaterialResources,EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel,bool bAllowDefaultQuality)
```

AST · строки 1012–1034

```
1014 Объявляет — FMaterialResource* DefaultResource = nullptr;
1015 Цикл — for (int32 ResourceIndex = 0, NumMaterialResources = MaterialResources.Num(); ResourceIndex < NumMaterialResources; ++ResourceIndex)
1017   Объявляет — FMaterialResource* CurrentResource = MaterialResources[ResourceIndex];
1018   Если (CurrentResource->GetShaderPlatform() == InShaderPlatform)
1020     Объявляет — const EMaterialQualityLevel::Type CurrentQualityLevel = CurrentResource->GetQualityLevel();
1021     Если (CurrentQualityLevel == QualityLevel)
1024       Возвращает CurrentResource
1026     Иначе
1026       Если (bAllowDefaultQuality && CurrentQualityLevel == EMaterialQualityLevel::Num)
1029         Записывает в DefaultResource значение CurrentResource
1033 Возвращает DefaultResource
```

<a id="sym-1333795"></a>

## FindOrCreateMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1037 · function

```
FMaterialResource * FindOrCreateMaterialResource(TArray<FMaterialResource * > & MaterialResources,UMaterial * OwnerMaterial,UMaterialInstance * OwnerMaterialInstance,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQualityLevel)
```

AST · строки 1037–1044

```
1043 Возвращает FindOrCreateMaterialResource(MaterialResources, OwnerMaterial, OwnerMaterialInstance, GetFeatureLevelShaderPlatform_Checked(InFeatureLevel), InQualityLevel)
```

<a id="sym-1333796"></a>

## FindOrCreateMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1046 · function

```
FMaterialResource * FindOrCreateMaterialResource(TArray<FMaterialResource * > & MaterialResources,UMaterial * OwnerMaterial,UMaterialInstance * OwnerMaterialInstance,EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type InQualityLevel)
```

AST · строки 1046–1092

```
1052 Вызывает check(OwnerMaterial)
1054 Объявляет — EMaterialQualityLevel::Type QualityLevelForResource = InQualityLevel;
1055 Если (InQualityLevel != EMaterialQualityLevel::Num)
1058   Объявляет — TArray<bool, TInlineAllocator<EMaterialQualityLevel::Num>> QualityLevelsUsed;
1059   Если (OwnerMaterialInstance)
1061     Вызывает OwnerMaterialInstance->GetQualityLevelUsage(QualityLevelsUsed, InShaderPlatform)
1063   Иначе
1065     Вызывает OwnerMaterial->GetQualityLevelUsage(QualityLevelsUsed, InShaderPlatform)
1067   Если (!QualityLevelsUsed[InQualityLevel])
1070     Записывает в QualityLevelForResource значение EMaterialQualityLevel::Num
1074 Объявляет — FMaterialResource* CurrentResource = FindMaterialResource(MaterialResources, InShaderPlatform, QualityLevelForResource, false);
1075 Если (!CurrentResource)
1077   Записывает в CurrentResource значение OwnerMaterialInstance ? OwnerMaterialInstance->AllocatePermutationResource() : OwnerMaterial->AllocateResource()
1078   Вызывает CurrentResource->SetMaterial(OwnerMaterial, OwnerMaterialInstance, InShaderPlatform, QualityLevelForResource)
1079   Вызывает MaterialResources.Add(CurrentResource)
1081 Иначе
1087   Вызывает CurrentResource->SetMaterial(OwnerMaterial)
1088   Вызывает CurrentResource->SetMaterialInstance(OwnerMaterialInstance)
1091 Возвращает CurrentResource
```

<a id="sym-1333797"></a>

## UMaterial::GetDefaultMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1094 · function

```
UMaterial * UMaterial::GetDefaultMaterial(EMaterialDomain Domain)
```

AST · строки 1094–1109

```
1096 Вызывает InitDefaultMaterials()
1097 Вызывает check(Domain >= MD_Surface && Domain < MD_MAX)
1099 Если (!GDefaultMaterialsInitialized[Domain])
1101   Объявляет — FString ResolvedPath = ResolveIniObjectsReference(GDefaultMaterialNames[Domain]);
1102   Вызывает LoadObject<UMaterial>(nullptr, *ResolvedPath, nullptr, LOAD_DisableDependencyPreloading, nullptr)
1103   Вызывает MaterialImpl::ConditionalFinishInitialization(Domain)
1106 Вызывает check(GDefaultMaterials[Domain] != nullptr)
1107 Объявляет — UMaterial* Default = GDefaultMaterials[Domain];
1108 Возвращает Default
```

<a id="sym-1333798"></a>

## UMaterial::IsDefaultMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1111 · function

```
bool UMaterial::IsDefaultMaterial() const
```

AST · строки 1111–1128

```
1113 Объявляет — bool bDefault = false;
1114 Цикл — for (int32 Domain = MD_Surface; !bDefault && Domain < MD_MAX; ++Domain)
1116   Записывает в bDefault значение (this == GDefaultMaterials[Domain])
1119 Если (!bDefaultMaterialInitialized)
1121   Цикл — for (int32 Domain = 0; !bDefault && Domain < MD_MAX; ++Domain)
1123     Записывает в bDefault значение (this == TryResolveDefaultMaterial(Domain))
1127 Возвращает bDefault
```

<a id="sym-1333799"></a>

## UMaterial::UMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1130 · function

```
UMaterial::UMaterial()
```

AST · строки 1130–1135

```
1131 Инициализирует — : Super() , ReleasedByRT(true)
1134 Вызывает SetInitialValues()
```

<a id="sym-1333800"></a>

## UMaterial::UMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1137 · function

```
UMaterial::UMaterial(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1137–1142

```
1138 Инициализирует — : Super(ObjectInitializer) , ReleasedByRT(true)
1141 Вызывает SetInitialValues()
```

<a id="sym-1333801"></a>

## UMaterial::UMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1144 · function

```
UMaterial::UMaterial(FVTableHelper & Helper)
```

AST · строки 1144–1149

```
1145 Инициализирует — : Super(Helper) , ReleasedByRT(true)
1148 Вызывает SetInitialValues()
```

<a id="sym-1333802"></a>

## UMaterial::SetInitialValues

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1151 · function

```
void UMaterial::SetInitialValues()
```

AST · строки 1151–1247

```
1153 Записывает в BlendMode значение BLEND_Opaque
1154 Записывает в ShadingModel значение MSM_DefaultLit
1155 Записывает в ShadingModels значение FMaterialShadingModelField(ShadingModel)
1156 Записывает в TranslucencyLightingMode значение TLM_VolumetricNonDirectional
1157 Записывает в TranslucencyDirectionalLightingIntensity значение 1.0f
1158 Записывает в TranslucentShadowDensityScale значение 0.5f
1159 Записывает в TranslucentSelfShadowDensityScale значение 2.0f
1160 Записывает в TranslucentSelfShadowSecondDensityScale значение 10.0f
1161 Записывает в TranslucentSelfShadowSecondOpacity значение 0.0f
1162 Записывает в TranslucentBackscatteringExponent значение 30.0f
1163 Записывает в TranslucentMultipleScatteringExtinction значение FLinearColor(1.0f, 0.833f, 0.588f, 1.0f)
1164 Записывает в TranslucentShadowStartOffset значение 100.0f
1166 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1167   Записывает в DiffuseColor_DEPRECATED.Constant значение FColor(128,128,128)
1168   Записывает в SpecularColor_DEPRECATED.Constant значение FColor(128,128,128)
1170 Записывает в OpacityMaskClipValue значение 0.3333f
1171 Записывает в bCastDynamicShadowAsMasked значение false
1173 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bUsedWithStaticLighting = false;
1175 Записывает в bUsedWithWater значение false
1176 Записывает в bUsedWithVolumetricCloud значение false
1177 Записывает в bUsedWithHeterogeneousVolumes значение false
1178 Записывает в bUsedWithStaticMesh значение true
1179 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bEnableSeparateTranslucency_DEPRECATED = true;
1182 Записывает в bEnableMobileSeparateTranslucency значение false
1183 Записывает в TranslucencyPass значение MTP_AfterDOF
1184 Записывает в bEnableResponsiveAA значение false
1185 Записывает в bScreenSpaceReflections значение false
1186 Записывает в bContactShadows значение false
1187 Записывает в bTangentSpaceNormal значение true
1188 Записывает в bUseLightmapDirectionality значение true
1189 Записывает в bAutomaticallySetUsageInEditor значение true
1191 Записывает в bUseMaterialAttributes значение false
1192 Записывает в bCastRayTracedShadows значение true
1193 Записывает в bUseTranslucencyVertexFog значение true
1194 Записывает в bAllowFrontLayerTranslucency значение true
1195 Записывает в bCompatibleWithLumenCardSharing значение false
1196 Записывает в bHasPixelAnimation значение false
1197 Записывает в bApplyCloudFogging значение false
1198 Записывает в bIsSky значение false
1199 Записывает в BlendableLocation значение BL_SceneColorAfterTonemapping
1200 Записывает в BlendablePriority значение 0
1201 Записывает в BlendableOutputAlpha значение false
1202 Записывает в bIsBlendable значение true
1203 Записывает в PreshaderGap значение 0
1204 Записывает в bDisablePreExposureScale значение false
1205 Записывает в bEnableStencilTest значение false
1208 Записывает в bAllowTranslucentLocalLightShadow значение false
1209 Записывает в TranslucentLocalLightShadowQuality значение 0
1210 Записывает в TranslucentDirectionalLightShadowQuality значение 0
1213 Записывает в bForceCompatibleWithLightFunctionAtlas значение false
1215 Записывает в bUseEmissiveForDynamicAreaLighting значение false
1216 Записывает в RefractionDepthBias значение 0.0f
1217 Записывает в MaterialDecalResponse значение MDR_ColorNormalRoughness
1219 Записывает в SubstrateCompilationConfig значение FSubstrateCompilationConfig()
1220 Записывает в bSubstrateRoughnessTracking значение true
1222 Записывает в bAllowDevelopmentShaderCompile значение true
1223 Записывает в bIsMaterialEditorStatsMaterial значение false
1225 Записывает в bRelaxRuntimeVirtualTextureRestrictions значение false
1226 Записывает в bRelaxRuntimeVirtualTextureRestrictionsForOldContent значение false
1228 Записывает в RefractionMethod значение RM_None
1229 Записывает в RefractionCoverageMode значение RCM_CoverageAccountedFor
1230 Записывает в PixelDepthOffsetMode значение PDOM_AlongCameraVector
1232 Записывает в bAllowVariableRateShading значение true
1234 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1235   Записывает в MaterialGraph значение NULL
1238 Записывает в bIsPreviewMaterial значение false
1239 Записывает в bIsFunctionPreviewMaterial значение false
1241 Записывает в PhysMaterial значение nullptr
1242 Записывает в PhysMaterialMask значение nullptr
1244 Записывает в FloatPrecisionMode значение EMaterialFloatPrecisionMode::MFPM_Default
1246 Записывает в bRootNodeOverridesDefaultDistortion_DEPRECATED значение false
```

<a id="sym-1333803"></a>

## UMaterial::PreSave

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1249 · function

```
void UMaterial::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1249–1255

```
1251 Вызывает Super::PreSave(ObjectSaveContext)
1252 Ветка препроцессора — #if WITH_EDITOR
1253   Вызывает GMaterialsWithDirtyUsageFlags.RemoveAnnotation(this)
```

<a id="sym-1333804"></a>

## UMaterial::OnCookEvent

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1258 · function

```
void UMaterial::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 1258–1270

```
1260 Вызывает Super::OnCookEvent(CookEvent, CookContext)
1261 Если (CookEvent == UE::Cook::ECookEvent::PlatformCookDependencies && CookContext.IsCooking())
1263   Объявляет — const ITargetPlatform* TargetPlatform = CookContext.GetTargetPlatform();
1264   Вызывает check(TargetPlatform)
1266   Объявляет — TArray<FMaterialResourceForCooking>* Resources = CachedMaterialResourcesForCooking.Find(TargetPlatform);
1267   Вызывает UE::MaterialInterface::Private::RecordMaterialDependenciesForCook(CookContext, Resources ? *Resources : TArray<FMaterialResourceForCooking>())
```

<a id="sym-1333805"></a>

## UMaterial::PostInitProperties

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1273 · function

```
void UMaterial::PostInitProperties()
```

AST · строки 1273–1291

```
1275 Вызывает LLM_SCOPE(ELLMTag::Materials)
1277 Вызывает Super::PostInitProperties()
1279 Если (HasAnyFlags(RF_ClassDefaultObject))
1282   Записывает в StateId значение FGuid()
1284 Иначе
1286   Записывает в DefaultMaterialInstance значение new FDefaultMaterialInstance(this)
1289   Вызывает FPlatformMisc::CreateGuid(StateId)
```

<a id="sym-1333806"></a>

## UMaterial::AllocateResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1293 · function

```
FMaterialResource * UMaterial::AllocateResource()
```

AST · строки 1293–1298

```
1295 Вызывает LLM_SCOPE(ELLMTag::Materials)
1297 Возвращает new FMaterialResource()
```

<a id="sym-1333807"></a>

## UMaterial::GetUsedTextures

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1300 · function

```
void UMaterial::GetUsedTextures(TArray<UTexture * > & OutTextures,TOptional<EMaterialQualityLevel::Type> InSpecificQualityLevel,TOptional<EShaderPlatform> InSpecificShaderPlatform) const
```

AST · строки 1300–1315

```
1302 Вызывает OutTextures.Empty()
1304 Если (!FPlatformProperties::IsServerOnly())
1306   Объявляет — const FInt32Range QualityLevelRange = BuildQualityLevelRange(InSpecificQualityLevel);
1307   Объявляет — const FInt32Range ShaderPlatformRange = BuildShaderPlatformRange(InSpecificShaderPlatform);
1309   Объявляет — TArray<const FMaterialResource*, TInlineAllocator<4>> MatchedResources = GetMaterialResources(this, QualityLevelRange, ShaderPlatformRange);
1310   Перебор — for (const FMaterialResource* CurrentResource : MatchedResources)
1312     Вызывает GetTextureExpressionValues(CurrentResource, OutTextures, nullptr, true, false)
```

<a id="sym-1333808"></a>

## UMaterial::GetUsedTexturesAndIndices

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1317 · function

```
void UMaterial::GetUsedTexturesAndIndices(TArray<UTexture * > & OutTextures,TArray<TArray<int32>> & OutIndices,EMaterialQualityLevel::Type QualityLevel,EShaderPlatform InShaderPlatform) const
```

AST · строки 1317–1332

```
1319 Вызывает OutTextures.Empty()
1320 Вызывает OutIndices.Empty()
1322 Вызывает check(QualityLevel != EMaterialQualityLevel::Num && InShaderPlatform != EShaderPlatform::SP_NumPlatforms)
1324 Если (!FPlatformProperties::IsServerOnly())
1326   Объявляет — const FMaterialResource* CurrentResource = FindMaterialResource(MaterialResources, InShaderPlatform, QualityLevel, true);
1327   Если (CurrentResource)
1329     Вызывает GetTextureExpressionValues(CurrentResource, OutTextures, &OutIndices, false, false)
```

<a id="sym-1333809"></a>

## UMaterial::StartCacheUniformExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1334 · function

```
void UMaterial::StartCacheUniformExpressions() const
```

Выполняет присваивание bCachingUniformExpressions из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1334–1337

```
1336 Записывает в bCachingUniformExpressions значение true
```

<a id="sym-1333810"></a>

## UMaterial::FinishCacheUniformExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1339 · function

```
void UMaterial::FinishCacheUniformExpressions() const
```

Выполняет присваивание bCachingUniformExpressions из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1339–1342

```
1341 Записывает в bCachingUniformExpressions значение false
```

<a id="sym-1333811"></a>

## UMaterial::LogMaterialsAndTextures

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1345 · function

```
void UMaterial::LogMaterialsAndTextures(FOutputDevice & Ar,int32 Indent) const
```

AST · строки 1345–1399

```
1347 Объявляет — auto World = GetWorld();
1348 Объявляет — const EMaterialQualityLevel::Type QualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
1349 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = World ? World->GetFeatureLevel() : GMaxRHIFeatureLevel;
1351 Вызывает Ar.Logf(TEXT("%sMaterial: %s"), FCString::Tab(Indent), *GetName())
1353 Если (FPlatformProperties::IsServerOnly())
1355   Вызывает Ar.Logf(TEXT("%sNo Textures: IsServerOnly"), FCString::Tab(Indent + 1))
1357 Иначе
1359   Объявляет — const FMaterialResource* MaterialResource = FindMaterialResource(MaterialResources, GetFeatureLevelShaderPlatform_Checked(FeatureLevel), QualityLevel, false);
1360   Если (MaterialResource)
1362     Если (MaterialResource->HasValidGameThreadShaderMap())
1364       Объявляет — TArray<UTexture*> Textures;
1367       Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialTextureParameterTypes; TypeIndex++)
1369         Перебор — for (const FMaterialTextureParameterInfo& Parameter : MaterialResource->GetUniformTextureExpressions((EMaterialTextureParameterType)TypeIndex))
1371           Объявляет — UTexture* Texture = NULL;
1372           Вызывает Parameter.GetGameThreadTextureValue(this, *MaterialResource, Texture)
1373           Если (Texture)
1375             Вызывает Textures.AddUnique(Texture)
1381       Перебор — for (UTexture* Texture : Textures)
1383         Если (Texture)
1385           Вызывает Ar.Logf(TEXT("%s%s"), FCString::Tab(Indent + 1), *Texture->GetName())
1389     Иначе
1391       Вызывает Ar.Logf(TEXT("%sNo Textures : Invalid GameThread ShaderMap"), FCString::Tab(Indent + 1))
1394   Иначе
1396     Вызывает Ar.Logf(TEXT("%sNo Textures : Invalid MaterialResource"), FCString::Tab(Indent + 1))
```

<a id="sym-1333812"></a>

## UMaterial::OverrideTexture

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1402 · function

```
void UMaterial::OverrideTexture(const UTexture * InTextureToOverride,UTexture * OverrideTexture,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1402–1442

```
1404 Ветка препроцессора — #if WITH_EDITOR
1405   Объявляет — bool bShouldRecacheMaterialExpressions = false;
1406   Объявляет — ERHIFeatureLevel::Type FeatureLevelsToUpdate[1] = { InFeatureLevel };
1407   Объявляет — int32 NumFeatureLevelsToUpdate = 1;
1409   Цикл — for (int32 FeatureLevelIndex = 0; FeatureLevelIndex < NumFeatureLevelsToUpdate; ++FeatureLevelIndex)
1411     Объявляет — FMaterialResource* Resource = GetMaterialResource(GetFeatureLevelShaderPlatform_Checked(FeatureLevelsToUpdate[FeatureLevelIndex]));
1412     Если (Resource)
1415       Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialTextureParameterTypes; TypeIndex++)
1417         Объявляет — const TArrayView<const FMaterialTextureParameterInfo> Parameters = Resource->GetUniformTextureExpressions((EMaterialTextureParameterType)TypeIndex);
1419         Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Parameters.Num(); ++ParameterIndex)
1421           Объявляет — const FMaterialTextureParameterInfo& Parameter = Parameters[ParameterIndex];
1424           Объявляет — UTexture* Texture = NULL;
1425           Вызывает Parameter.GetGameThreadTextureValue(this, *Resource, Texture)
1426           Если (Texture != NULL && Texture == InTextureToOverride)
1429             Вызывает Resource->TransientOverrides.SetTextureOverride((EMaterialTextureParameterType)TypeIndex, Parameter, OverrideTexture)
1430             Записывает в bShouldRecacheMaterialExpressions значение true
1437   Если (bShouldRecacheMaterialExpressions)
1439     Вызывает RecacheUniformExpressions(false)
```

<a id="sym-1333813"></a>

## ShouldRecacheMaterialExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1444 · function

```
bool ShouldRecacheMaterialExpressions(const FMaterialResource * Resource,const FHashedMaterialParameterInfo & ParameterInfo)
```

AST · строки 1444–1463

```
1446 Если (!Resource)
1448   Возвращает false
1451 Объявляет — const TArrayView<const FMaterialNumericParameterInfo> Parameters = Resource->GetUniformNumericParameterExpressions();
1453 Цикл — for (int32 i = 0; i < Parameters.Num(); ++i)
1455   Объявляет — const FMaterialNumericParameterInfo& Parameter = Parameters[i];
1456   Если (Parameter.ParameterInfo == ParameterInfo)
1458     Возвращает true
1462 Возвращает false
```

<a id="sym-1333814"></a>

## UMaterial::SetNumericParameterDefault

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1465 · function

```
void UMaterial::SetNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,const UE::Shader::FValue & Value,EShaderPlatform InShaderPlatform)
```

AST · строки 1465–1478

```
1467 Ветка препроцессора — #if WITH_EDITOR
1468   Объявляет — FMaterialResource* Resource = GetMaterialResource(InShaderPlatform);
1469   Если (Resource)
1471     Вызывает Resource->TransientOverrides.SetNumericOverride(Type, ParameterInfo, Value)
1472     Если (ShouldRecacheMaterialExpressions(Resource, ParameterInfo))
1474       Вызывает RecacheUniformExpressions(false)
```

<a id="sym-1333815"></a>

## UMaterial::ClearNumericParameterDefault

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1480 · function

```
void UMaterial::ClearNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,EShaderPlatform InShaderPlatform)
```

AST · строки 1480–1493

```
1482 Ветка препроцессора — #if WITH_EDITOR
1483   Объявляет — FMaterialResource* Resource = GetMaterialResource(InShaderPlatform);
1484   Если (Resource)
1486     Вызывает Resource->TransientOverrides.ClearNumericOverride(Type, ParameterInfo)
1487     Если (ShouldRecacheMaterialExpressions(Resource, ParameterInfo))
1489       Вызывает RecacheUniformExpressions(false)
```

<a id="sym-1333816"></a>

## UMaterial::RecacheUniformExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1495 · function

```
void UMaterial::RecacheUniformExpressions(bool bRecreateUniformBuffer) const
```

AST · строки 1495–1509

```
1498 Вызывает UMaterial::GetDefaultMaterial(MD_Surface)
1500 Если (DefaultMaterialInstance)
1502   Вызывает DefaultMaterialInstance->CacheUniformExpressions_GameThread(bRecreateUniformBuffer)
1505 Ветка препроцессора — #if WITH_EDITOR
1507   Вызывает RecacheMaterialInstanceUniformExpressions(this, bRecreateUniformBuffer)
```

<a id="sym-1333817"></a>

## UMaterial::GetUsageFlags

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1511 · function

```
uint32 UMaterial::GetUsageFlags() const
```

AST с фрагментами · строки 1511–1545

```
1513 Объявляет — uint32 UsageFlags = 0;
1514 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UsageFlags |= bUsedWithSkeletalMesh ? (1u << MATUSAGE_SkeletalMesh) : 0;
1516 Обновляет UsageFlags операцией |= с bUsedWithParticleSprites ? (1u << MATUSAGE_ParticleSprites) : 0
1517 Обновляет UsageFlags операцией |= с bUsedWithBeamTrails ? (1u << MATUSAGE_BeamTrails) : 0
1518 Обновляет UsageFlags операцией |= с bUsedWithMeshParticles ? (1u << MATUSAGE_MeshParticles) : 0
1519 Обновляет UsageFlags операцией |= с bUsedWithNiagaraSprites ? (1u << MATUSAGE_NiagaraSprites) : 0
1520 Обновляет UsageFlags операцией |= с bUsedWithNiagaraRibbons ? (1u << MATUSAGE_NiagaraRibbons) : 0
1521 Обновляет UsageFlags операцией |= с bUsedWithNiagaraMeshParticles ? (1u << MATUSAGE_NiagaraMeshParticles) : 0
1522 Обновляет UsageFlags операцией |= с bUsedWithStaticLighting ? (1u << MATUSAGE_StaticLighting) : 0
1523 Обновляет UsageFlags операцией |= с bUsedWithMorphTargets ? (1u << MATUSAGE_MorphTargets) : 0
1524 Обновляет UsageFlags операцией |= с bUsedWithSplineMeshes ? (1u << MATUSAGE_SplineMesh) : 0
1525 Обновляет UsageFlags операцией |= с bUsedWithInstancedStaticMeshes ? (1u << MATUSAGE_InstancedStaticMeshes) : 0
1526 Обновляет UsageFlags операцией |= с bUsedWithGeometryCollections ? (1u << MATUSAGE_GeometryCollections) : 0
1527 Обновляет UsageFlags операцией |= с bUsedWithClothing ? (1u << MATUSAGE_Clothing) : 0
1528 Обновляет UsageFlags операцией |= с bUsedWithGeometryCache ? (1u << MATUSAGE_GeometryCache) : 0
1529 Обновляет UsageFlags операцией |= с bUsedWithWater ? (1u << MATUSAGE_Water) : 0
1530 Обновляет UsageFlags операцией |= с bUsedWithHairStrands ? (1u << MATUSAGE_HairStrands) : 0
1531 Обновляет UsageFlags операцией |= с bUsedWithLidarPointCloud ? (1u << MATUSAGE_LidarPointCloud) : 0
1532 Обновляет UsageFlags операцией |= с bUsedWithVirtualHeightfieldMesh ? (1u << MATUSAGE_VirtualHeightfieldMesh) : 0
1533 Обновляет UsageFlags операцией |= с bUsedWithNanite ? (1u << MATUSAGE_Nanite) : 0
1534 Обновляет UsageFlags операцией |= с bUsedWithVoxels ? (1u << MATUSAGE_Voxels) : 0
1535 Обновляет UsageFlags операцией |= с bUsedWithCurves ? (1u << MATUSAGE_Curves) : 0
1536 Обновляет UsageFlags операцией |= с bUsedWithVolumetricCloud ? (1u << MATUSAGE_VolumetricCloud) : 0
1537 Обновляет UsageFlags операцией |= с bUsedWithHeterogeneousVolumes ? (1u << MATUSAGE_HeterogeneousVolumes) : 0
1538 Обновляет UsageFlags операцией |= с bUsedWithStaticMesh ? (1u << MATUSAGE_StaticMesh) : 0
1539 Обновляет UsageFlags операцией |= с bUsedWithEditorCompositing ? (1u << MATUSAGE_EditorCompositing) : 0
1540 Обновляет UsageFlags операцией |= с bUsedWithNeuralNetworks ? (1u << MATUSAGE_NeuralNetworks) : 0
1541 Обновляет UsageFlags операцией |= с bUsedWithMeshDeformer ? (1u << MATUSAGE_MeshDeformer) : 0
1542 Обновляет UsageFlags операцией |= с bUsedWithInstancedSkinnedMesh ? (1u << MATUSAGE_InstancedSkinnedMesh) : 0
1543 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return UsageFlags;
```

<a id="sym-1333818"></a>

## UMaterial::GetUsageByFlag

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1547 · function

```
bool UMaterial::GetUsageByFlag(EMaterialUsage Usage) const
```

AST с фрагментами · строки 1547–1585

```
1549 Объявляет — bool UsageValue = false;
1550 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1582 Операция — ;
1583 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return UsageValue;
```

<a id="sym-1333819"></a>

## UMaterial::IsUsageFlagDirty

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1587 · function

```
bool UMaterial::IsUsageFlagDirty(EMaterialUsage Usage)
```

AST · строки 1587–1594

```
1589 Ветка препроцессора — #if WITH_EDITOR
1590   Возвращает GMaterialsWithDirtyUsageFlags.GetAnnotation(this).IsUsageFlagDirty(Usage)
1591   Ветка препроцессора — #else
1592     Возвращает false
```

<a id="sym-1333820"></a>

## UMaterial::IsCompilingOrHadCompileError

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1597 · function

```
bool UMaterial::IsCompilingOrHadCompileError(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1597–1600

```
1599 Возвращает IsCompilingOrHadCompileError(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1333821"></a>

## UMaterial::IsCompilingOrHadCompileError

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1602 · function

```
bool UMaterial::IsCompilingOrHadCompileError(EShaderPlatform InShaderPlatform)
```

AST · строки 1602–1606

```
1604 Объявляет — const FMaterialResource* Res = GetMaterialResource(InShaderPlatform);
1605 Возвращает Res == nullptr || Res->GetGameThreadShaderMap() == nullptr
```

<a id="sym-1333822"></a>

## UMaterial::GetExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1609 · function

```
TConstArrayView<TObjectPtr<UMaterialExpression>> UMaterial::GetExpressions() const
```

AST · строки 1609–1612

```
1611 Возвращает GetEditorOnlyData()->ExpressionCollection.Expressions
```

<a id="sym-1333823"></a>

## UMaterial::GetEditorComments

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1616 · function

```
TConstArrayView<TObjectPtr<UMaterialExpressionComment>> UMaterial::GetEditorComments() const
```

AST · строки 1616–1619

```
1618 Возвращает GetEditorOnlyData()->ExpressionCollection.EditorComments
```

<a id="sym-1333824"></a>

## UMaterial::GetExpressionCollection

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1621 · function

```
const FMaterialExpressionCollection & UMaterial::GetExpressionCollection() const
```

Границы Ctags · строки 1621–1624

```
1623 Возвращает GetEditorOnlyData()->ExpressionCollection
```

<a id="sym-1333825"></a>

## UMaterial::GetExpressionCollection

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1626 · function

```
FMaterialExpressionCollection & UMaterial::GetExpressionCollection()
```

Границы Ctags · строки 1626–1629

```
1628 Возвращает GetEditorOnlyData()->ExpressionCollection
```

<a id="sym-1333826"></a>

## UMaterial::AssignExpressionCollection

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1631 · function

```
void UMaterial::AssignExpressionCollection(const FMaterialExpressionCollection & InCollection)
```

AST · строки 1631–1634

```
1633 Записывает в GetEditorOnlyData()->ExpressionCollection значение InCollection
```

<a id="sym-1333827"></a>

## UMaterial::SetParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1636 · function

```
bool UMaterial::SetParameterValueEditorOnly(const FName & ParameterName,const FMaterialParameterMetadata & Meta)
```

AST · строки 1636–1668

```
1638 Объявляет — bool bResult = false;
1639 Перебор — for (UMaterialExpression* Expression : GetExpressions())
1641   Если (Expression && Expression->SetParameterValue(ParameterName, Meta, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
1643     Записывает в bResult значение true
1645   Иначе
1645     Если (UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression))
1647       Если (FunctionCall->MaterialFunction)
1649         Объявляет — TArray<UMaterialFunctionInterface*> Functions;
1650         Вызывает Functions.Add(FunctionCall->MaterialFunction)
1651         Вызывает FunctionCall->MaterialFunction->GetDependentFunctions(Functions)
1653         Перебор — for (UMaterialFunctionInterface* Function : Functions)
1655           Перебор — for (const TObjectPtr<UMaterialExpression>& FunctionExpression : Function->GetExpressions())
1657             Если (FunctionExpression && FunctionExpression->SetParameterValue(ParameterName, Meta, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
1659               Записывает в bResult значение true
1667 Возвращает bResult
```

<a id="sym-1333828"></a>

## UMaterial::SetVectorParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1670 · function

```
bool UMaterial::SetVectorParameterValueEditorOnly(FName ParameterName,FLinearColor InValue)
```

AST · строки 1670–1675

```
1672 Объявляет — FMaterialParameterMetadata Meta;
1673 Записывает в Meta.Value значение InValue
1674 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333829"></a>

## UMaterial::SetScalarParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1677 · function

```
bool UMaterial::SetScalarParameterValueEditorOnly(FName ParameterName,float InValue)
```

AST · строки 1677–1682

```
1679 Объявляет — FMaterialParameterMetadata Meta;
1680 Записывает в Meta.Value значение InValue
1681 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333830"></a>

## UMaterial::SetTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1684 · function

```
bool UMaterial::SetTextureParameterValueEditorOnly(FName ParameterName,class UTexture * InValue)
```

AST · строки 1684–1689

```
1686 Объявляет — FMaterialParameterMetadata Meta;
1687 Записывает в Meta.Value значение InValue
1688 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333831"></a>

## UMaterial::SetTextureCollectionParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1691 · function

```
bool UMaterial::SetTextureCollectionParameterValueEditorOnly(FName ParameterName,class UTextureCollection * InValue)
```

AST · строки 1691–1696

```
1693 Объявляет — FMaterialParameterMetadata Meta;
1694 Записывает в Meta.Value значение InValue
1695 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333832"></a>

## UMaterial::SetRuntimeVirtualTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1698 · function

```
bool UMaterial::SetRuntimeVirtualTextureParameterValueEditorOnly(FName ParameterName,class URuntimeVirtualTexture * InValue)
```

AST · строки 1698–1703

```
1700 Объявляет — FMaterialParameterMetadata Meta;
1701 Записывает в Meta.Value значение InValue
1702 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333833"></a>

## UMaterial::SetSparseVolumeTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1705 · function

```
bool UMaterial::SetSparseVolumeTextureParameterValueEditorOnly(FName ParameterName,class USparseVolumeTexture * InValue)
```

AST · строки 1705–1710

```
1707 Объявляет — FMaterialParameterMetadata Meta;
1708 Записывает в Meta.Value значение InValue
1709 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333834"></a>

## UMaterial::SetFontParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1712 · function

```
bool UMaterial::SetFontParameterValueEditorOnly(FName ParameterName,class UFont * InFontValue,int32 InFontPage)
```

AST · строки 1712–1717

```
1714 Объявляет — FMaterialParameterMetadata Meta;
1715 Записывает в Meta.Value значение FMaterialParameterValue(InFontValue, InFontPage)
1716 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333835"></a>

## UMaterial::SetStaticSwitchParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1719 · function

```
bool UMaterial::SetStaticSwitchParameterValueEditorOnly(FName ParameterName,bool InValue,FGuid InExpressionGuid)
```

AST · строки 1719–1725

```
1721 Объявляет — FMaterialParameterMetadata Meta;
1722 Записывает в Meta.Value значение InValue
1723 Записывает в Meta.ExpressionGuid значение InExpressionGuid
1724 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333836"></a>

## UMaterial::SetStaticComponentMaskParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1727 · function

```
bool UMaterial::SetStaticComponentMaskParameterValueEditorOnly(FName ParameterName,bool R,bool G,bool B,bool A,FGuid InExpressionGuid)
```

AST · строки 1727–1733

```
1729 Объявляет — FMaterialParameterMetadata Meta;
1730 Записывает в Meta.Value значение FMaterialParameterValue(R, G, B, A)
1731 Записывает в Meta.ExpressionGuid значение InExpressionGuid
1732 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1333837"></a>

## UMaterial::MarkUsageFlagDirty

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1736 · function

```
void UMaterial::MarkUsageFlagDirty(EMaterialUsage Usage,bool CurrentValue,bool NewValue)
```

AST · строки 1736–1746

```
1738 Ветка препроцессора — #if WITH_EDITOR
1739   Если (CurrentValue != NewValue)
1741     Объявляет — FMaterialsWithDirtyUsageFlags Annotation = GMaterialsWithDirtyUsageFlags.GetAnnotation(this);
1742     Вызывает Annotation.MarkUsageFlagDirty(Usage)
1743     Вызывает GMaterialsWithDirtyUsageFlags.AddAnnotation(this, MoveTemp(Annotation))
```

<a id="sym-1333838"></a>

## UMaterial::SetUsageByFlag

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1748 · function

```
void UMaterial::SetUsageByFlag(EMaterialUsage Usage,bool NewValue)
```

AST с фрагментами · строки 1748–1871

```
1750 Объявляет — bool bOldValue = GetUsageByFlag(Usage);
1751 Вызывает MarkUsageFlagDirty(Usage, bOldValue, NewValue)
1753 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1869 Операция — ;
1870 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1333839"></a>

## UMaterial::SetMaterialUsage

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1873 · function

```
bool UMaterial::SetMaterialUsage(EMaterialUsage Usage)
```

AST с фрагментами · строки 1873–1981

```
1876 Если (MaterialDomain != MD_Surface && MaterialDomain != MD_DeferredDecal && MaterialDomain != MD_Volume)
1878   Возвращает false
1882 Если (!GetUsageByFlag(Usage) && !bUsedAsSpecialEngineMaterial)
1889   Объявляет — bool bIsGame = FApp::IsGame();
1890   Ветка препроцессора — #if WITH_EDITOR
1891     Записывает в bIsGame значение bIsGame || (GEditor && GEditor->IsPlayingSessionInEditor())
1893   Если (GIsEditor && !bIsGame && bAutomaticallySetUsageInEditor)
1895     Вызывает check(IsInGameThread())
1897     Если (!GIsAutomationTesting)
1899       Вызывает UE_LOGF(LogMaterial, Display, "Material %ls needed to set usage flag %ls", *GetPathName(), *GetUsageName(Usage))
1902     Ветка препроцессора — #if WITH_EDITOR
1905       Вызывает UpdateCachedExpressionData()
1910     Объявляет — FMaterialUpdateContext UpdateContext( // We need to sync with the rendering thread but don't reregister components // because SetMaterialUsage may be called during registration! FMaterialUpdateContext::EOptions::SyncWithRenderingThread );
1915     Вызывает UpdateContext.AddMaterial(this)
1918     Вызывает SetUsageByFlag(Usage, true)
1921     Вызывает CacheResourceShadersForRendering(true)
1926     Если (!MarkPackageDirty())
1928       Ветка препроцессора — #if WITH_EDITOR
1930         Объявляет — FFormatNamedArguments Arguments;
1931         Вызывает Arguments.Add(TEXT("Material"), FText::FromString(GetPathName()))
1932         Вызывает Arguments.Add(TEXT("Usage"), FText::FromString(*GetUsageName(Usage)))
1933         Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_SetMaterialUsage", "Material {Material} was missing the usage flag {Usage}. If the material asset is not re-saved, it may not render correctly when run outside the editor."), Arguments))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_FixMaterialUsage", "Fix"), LOCTEXT("MapCheck_FixMaterialUsage_Desc", "Click to set the usage flag correctly and mark the asset file as needing to be saved."), FOnActionTokenExecuted::CreateUObject(this, &UMaterial::FixupMaterialUsageAfterLoad), true))
1937         Вызывает FMessageLog("MapCheck").Open(EMessageSeverity::Warning)
1941     Ветка препроцессора — #if WITH_EDITOR
1943       Вызывает FEditorSupportDelegates::MaterialUsageFlagsChanged.Broadcast(this, Usage)
1946   Иначе
1948     Объявляет — const uint32 UsageFlagBit = (1u << Usage);
1949     Если ((UsageFlagWarnings & UsageFlagBit) == 0)
1951       Вызывает UE_LOGF(LogMaterial, Warning, "Material %ls missing usage flag %ls! Default Material will be used in game.", *GetPathName(), *GetUsageName(Usage))
1953       Если (bAutomaticallySetUsageInEditor)
1955         Вызывает UE_LOGF(LogMaterial, Warning, "     The material will recompile every editor launch until resaved.")
1957       Ветка препроцессора — #if WITH_EDITOR
1958         Объявляет — else if (GEditor && !GEditor->IsPlaySessionInProgress())
1973       Обновляет UsageFlagWarnings операцией |= с UsageFlagBit
1977     Возвращает false
1980 Возвращает true
```

<a id="sym-1333840"></a>

## UMaterial::FixupMaterialUsageAfterLoad

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1984 · function

```
void UMaterial::FixupMaterialUsageAfterLoad()
```

Передаёт управление MarkPackageDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1984–1988

```
1987 Вызывает MarkPackageDirty()
```

<a id="sym-1333841"></a>

## UMaterial::IterateDependentFunctions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 1992 · function

```
bool UMaterial::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

AST · строки 1992–2012

```
1994 Перебор — for (UMaterialExpression* Expression : GetExpressions())
1996   Если (UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression))
1998     Если (!FunctionCall->IterateDependentFunctions(Predicate))
2000       Возвращает false
2003   Иначе
2003     Если (UMaterialExpressionMaterialAttributeLayers* Layers = Cast<UMaterialExpressionMaterialAttributeLayers>(Expression))
2005       Если (!Layers->IterateDependentFunctions(Predicate))
2007         Возвращает false
2011 Возвращает true
```

<a id="sym-1333842"></a>

## UMaterial::GetDependentFunctions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2014 · function

```
void UMaterial::GetDependentFunctions(TArray<UMaterialFunctionInterface * > & DependentFunctions) const
```

AST · строки 2014–2021

```
2016 Вызывает IterateDependentFunctions([&DependentFunctions](UMaterialFunctionInterface* MaterialFunction) -> bool { DependentFunctions.AddUnique(MaterialFunction); return true; })
```

<a id="sym-1333843"></a>

## UMaterial::GetDependentFunctions::__anon2a9f60580402

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2017 · function

```
bool UMaterial::GetDependentFunctions::__anon2a9f60580402(UMaterialFunctionInterface* MaterialFunction)
```

Лямбда AST · строки 2017–2020

```
2016 Захват лямбды — [&DependentFunctions]
2018 Вызывает DependentFunctions.AddUnique(MaterialFunction)
2019 Возвращает true
```

<a id="sym-1333844"></a>

## BuildExpressionParametersGuidsMapRecursive

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2023 · function

```
void BuildExpressionParametersGuidsMapRecursive(TConstArrayView<TObjectPtr<UMaterialExpression>> InMaterialExpression,TMap<FGuid,TObjectPtr<UMaterialExpression>> & OutExpressionMap)
```

AST · строки 2023–2060

```
2025 Объявляет — const int32 NumExpressions = InMaterialExpression.Num();
2026 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < NumExpressions; ++ExpressionIndex)
2028   Объявляет — UMaterialExpression* ExpressionPtr = InMaterialExpression[ExpressionIndex];
2029   Если (ExpressionPtr)
2031     Объявляет — const FGuid ExpressionGuid = ExpressionPtr->GetParameterExpressionId();
2032     Если (ExpressionPtr->bIsParameterExpression && !OutExpressionMap.Contains(ExpressionGuid))
2034       Вызывает OutExpressionMap.Add(ExpressionGuid, TObjectPtr<UMaterialExpression>(ExpressionPtr))
2037   Иначе
2037     Если (UMaterialFunctionInterface* MaterialFunction = UMaterial::GetExpressionFunctionPointer(ExpressionPtr))
2039       Вызывает BuildExpressionParametersGuidsMapRecursive(MaterialFunction->GetExpressions(), OutExpressionMap)
2041     Иначе
2041       Если (TOptional<UMaterial::FLayersInterfaces> LayersInterfaces = UMaterial::GetExpressionLayers(ExpressionPtr))
2043         Перебор — for (const UMaterialFunctionInterface* Layer : LayersInterfaces->Layers)
2045           Если (Layer)
2047             Вызывает BuildExpressionParametersGuidsMapRecursive(Layer->GetExpressions(), OutExpressionMap)
2051         Перебор — for (const UMaterialFunctionInterface* Blend : LayersInterfaces->Blends)
2053           Если (Blend)
2055             Вызывает BuildExpressionParametersGuidsMapRecursive(Blend->GetExpressions(), OutExpressionMap)
```

<a id="sym-1333845"></a>

## UMaterial::BuildExpressionParametersGuidsMap

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2062 · function

```
void UMaterial::BuildExpressionParametersGuidsMap(TMap<FGuid,TObjectPtr<UMaterialExpression>> & OutExpressionMap)
```

AST · строки 2062–2065

```
2064 Вызывает BuildExpressionParametersGuidsMapRecursive(GetExpressions(), OutExpressionMap)
```

<a id="sym-1333846"></a>

## FindExistingBlendablePostProcessNode

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2069 · prototype

```
FPostProcessMaterialNode * FindExistingBlendablePostProcessNode(const FFinalPostProcessSettings & Dest,const UMaterialInterface * Material,const UMaterial * Base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1333847"></a>

## UMaterialInterface::OverrideBlendableSettings

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2071 · function

```
void UMaterialInterface::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

AST · строки 2071–2156

```
2073 Вызывает check(Weight > 0.0f && Weight <= 1.0f)
2075 Объявляет — FFinalPostProcessSettings& Dest = View.FinalPostProcessSettings;
2077 Объявляет — const UMaterial* Base = GetMaterial();
2081 Если (!Base || Base->MaterialDomain != MD_PostProcess)
2083   Завершает вызов без значения
2086 Если (View.IsRuntimeReflectionCapture())
2093   Объявляет — FPostProcessMaterialNode MaterialNode(const_cast<UMaterialInterface*>(this), GetBlendableLocation(Base), 0, false);
2094   Вызывает Dest.BlendableManager.PushBlendableData(1.0f, MaterialNode)
2095   Завершает вызов без значения
2097 Иначе
2097   Если (!View.State)
2099     Завершает вызов без значения
2103 Объявляет — bool bIsBlendable = Base->bIsBlendable && GetUserSceneTextureOutput(Base) == NAME_None;
2105 Объявляет — FPostProcessMaterialNode* DestNode = bIsBlendable ? FindExistingBlendablePostProcessNode(Dest, this, Base) : nullptr;
2108 Если (!DestNode)
2110   Объявляет — UMaterialInstanceDynamic* InitialMID = View.State->GetReusableMID((UMaterialInterface*)this);
2112   Если (InitialMID)
2116     Объявляет — const UMaterialInterface* SourceData = (Weight < 1.0f) ? Base : this;
2118     Вызывает InitialMID->CopyScalarAndVectorParameters(*SourceData, View.GetShaderPlatform())
2120     Объявляет — FPostProcessMaterialNode InitialNode(InitialMID, GetBlendableLocation(Base), GetBlendablePriority(Base), bIsBlendable);
2123     Объявляет — FPostProcessMaterialNode* InitialDestNode = Dest.BlendableManager.PushBlendableData(1.0f, InitialNode);
2125     Если (Weight < 1.0f && this != Base)
2128       Записывает в DestNode значение InitialDestNode
2133 Если (DestNode)
2136   Объявляет — UMaterialInstanceDynamic* DestMID = DestNode->GetMID();
2137   Вызывает check(DestMID)
2144   Если (this->IsA<UMaterialInstance>())
2147     Объявляет — UMaterialInstance* SrcMI = (UMaterialInstance*)this;
2148     Вызывает check(SrcMI)
2153     Вызывает DestMID->K2_InterpolateMaterialInstanceParams(DestMID, SrcMI, Weight)
```

<a id="sym-1333848"></a>

## UMaterial::GetMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2158 · function

```
UMaterial * UMaterial::GetMaterial()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2158–2161

```
2160 Возвращает this
```

<a id="sym-1333849"></a>

## UMaterial::GetMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2163 · function

```
const UMaterial * UMaterial::GetMaterial() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2163–2166

```
2165 Возвращает this
```

<a id="sym-1333850"></a>

## UMaterial::GetMaterial_Concurrent

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2168 · function

```
const UMaterial * UMaterial::GetMaterial_Concurrent(TMicRecursionGuard) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2168–2171

```
2170 Возвращает this
```

<a id="sym-1333851"></a>

## UMaterial::GetMaterialInheritanceChain

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2173 · function

```
void UMaterial::GetMaterialInheritanceChain(FMaterialInheritanceChain & OutChain) const
```

AST · строки 2173–2182

```
2175 Вызывает check(!OutChain.BaseMaterial)
2176 Записывает в OutChain.BaseMaterial значение this
2177 Если (!OutChain.CachedExpressionData)
2179   Объявляет — const FMaterialCachedExpressionData* LocalData = CachedExpressionData.Get();
2180   Записывает в OutChain.CachedExpressionData значение LocalData ? LocalData : &FMaterialCachedExpressionData::EmptyData
```

<a id="sym-1333852"></a>

## UMaterial::GetExpressionFunctionPointer

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2186 · function

```
UMaterialFunctionInterface * UMaterial::GetExpressionFunctionPointer(const UMaterialExpression * Expression)
```

AST · строки 2186–2194

```
2188 Объявляет — const UMaterialExpressionMaterialFunctionCall* ExpressionFunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression);
2189 Если (ExpressionFunctionCall && ExpressionFunctionCall->MaterialFunction)
2191   Возвращает ExpressionFunctionCall->MaterialFunction
2193 Возвращает nullptr
```

<a id="sym-1333853"></a>

## UMaterial::GetExpressionLayers

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2196 · function

```
TOptional<UMaterial::FLayersInterfaces> UMaterial::GetExpressionLayers(const UMaterialExpression * Expression)
```

AST · строки 2196–2207

```
2198 Объявляет — const UMaterialExpressionMaterialAttributeLayers* LayersExpression = Cast<UMaterialExpressionMaterialAttributeLayers>(Expression);
2199 Если (LayersExpression)
2201   Объявляет — FLayersInterfaces Interfaces;
2202   Записывает в Interfaces.Layers значение LayersExpression->GetLayers()
2203   Записывает в Interfaces.Blends значение LayersExpression->GetBlends()
2204   Возвращает Interfaces
2206 Возвращает {}
```

<a id="sym-1333854"></a>

## UMaterial::UpdateTransientExpressionData

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2209 · function

```
void UMaterial::UpdateTransientExpressionData()
```

AST · строки 2209–2220

```
2211 Перебор — for (UMaterialExpression* Expression : GetExpressions())
2213   Если (UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression))
2217     Вызывает FunctionCall->UpdateFromFunctionResource()
```

<a id="sym-1333855"></a>

## GetSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2226 · function

```
FSubstrateMaterialInfo GetSubstrateMaterialInfo(UMaterialEditorOnlyData * EditorOnly)
```

AST · строки 2226–2238

```
2228 Объявляет — FSubstrateMaterialInfo Out;
2229 Если (Substrate::IsSubstrateEnabled() && EditorOnly->FrontMaterial.IsConnected())
2231   Вызывает check(EditorOnly->FrontMaterial.Expression)
2232   Если (EditorOnly->FrontMaterial.Expression->IsResultSubstrateMaterial(EditorOnly->FrontMaterial.OutputIndex))
2234     Вызывает EditorOnly->FrontMaterial.Expression->GatherSubstrateMaterialInfo(Out, EditorOnly->FrontMaterial.OutputIndex)
2237 Возвращает Out
```

<a id="sym-1333856"></a>

## UpdatePropertyConnectedMask

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2240 · function

```
void UpdatePropertyConnectedMask(const FSubstrateMaterialInfo & InSubstrateMaterialInfo,FMaterialCachedExpressionData * Out)
```

AST · строки 2240–2266

```
2242 Если (Substrate::IsSubstrateEnabled() && InSubstrateMaterialInfo.IsValid() && Out)
2245   Объявляет — static const uint64 ConnectionMask = (1ull << MP_BaseColor) | (1ull << MP_Metallic) | (1ull << MP_Specular) | (1ull << MP_Roughness) | (1ull << MP_Anisotropy) | (1ull << MP_EmissiveColor) | (1ull << MP_Normal) | (1ull << MP_Tangent) | (1ull << MP_SubsurfaceColor) | (1ull << MP_CustomData0) | (1ull << MP_CustomData1) | (1ull << MP_Opacity) | (1ull << MP_ShadingModel) | (1ull << MP_DiffuseColor) | (1ull << MP_SpecularColor);
2263   Обновляет Out->PropertyConnectedMask операцией &= с ~ConnectionMask
2264   Обновляет Out->PropertyConnectedMask операцией |= с InSubstrateMaterialInfo.GetPropertyConnected()
```

<a id="sym-1333857"></a>

## UMaterial::UpdateCachedExpressionData

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2268 · function

```
void UMaterial::UpdateCachedExpressionData()
```

AST · строки 2268–2314

```
2271 Вызывает ConditionalPostLoad()
2273 Если (bLoadedCachedExpressionData)
2275   Объявляет — const FMaterialCachedExpressionData& UsedCachedData = GetCachedExpressionData();
2277   Если (UsedCachedData.EditorOnlyData->EditorReferencedDefaultTextures.Num() != 0)
2279     Записывает в ReferencedDefaultTextures значение UsedCachedData.EditorOnlyData->EditorReferencedDefaultTextures
2283   Завершает вызов без значения
2286 Объявляет — FMaterialCachedExpressionData* LocalCachedExpressionData = new FMaterialCachedExpressionData();
2290 Вызывает LocalCachedExpressionData->AnalyzeMaterial(*this)
2292 Если (LocalCachedExpressionData->bHasMaterialLayers)
2295   Вызывает LocalCachedExpressionData->EditorOnlyData->MaterialLayers.LinkAllLayersToParent()
2298 Вызывает LocalCachedExpressionData->Validate(*this)
2300 Если (Substrate::IsSubstrateEnabled())
2302   Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
2303   Объявляет — FSubstrateMaterialInfo SubstrateMaterialInfo = GetSubstrateMaterialInfo(EditorOnly);
2304   Вызывает UpdatePropertyConnectedMask(SubstrateMaterialInfo, LocalCachedExpressionData)
2307 Вызывает CachedExpressionData.Reset(LocalCachedExpressionData)
2308 Записывает в EditorOnlyData->CachedExpressionData значение LocalCachedExpressionData->EditorOnlyData
2309 Записывает в ReferencedDefaultTextures значение CachedExpressionData->EditorOnlyData->EditorReferencedDefaultTextures
2311 Ветка препроцессора — #if WITH_EDITOR
2312   Вызывает FObjectCacheEventSink::NotifyReferencedTextureChanged_Concurrent(this)
```

<a id="sym-1333858"></a>

## UMaterial::GetParameterValue

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2317 · function

```
bool UMaterial::GetParameterValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutResult,EMaterialGetParameterValueFlags Flags) const
```

AST · строки 2317–2325

```
2319 Если (EnumHasAnyFlags(Flags, EMaterialGetParameterValueFlags::CheckNonOverrides) && CachedExpressionData)
2321   Возвращает CachedExpressionData->GetParameterValue(Type, ParameterInfo, OutResult)
2324 Возвращает false
```

<a id="sym-1333859"></a>

## UMaterial::GetMaterialLayers

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2327 · function

```
bool UMaterial::GetMaterialLayers(FMaterialLayersFunctions & OutLayers,TMicRecursionGuard) const
```

AST · строки 2327–2350

```
2329 Если (CachedExpressionData && CachedExpressionData->bHasMaterialLayers)
2331   Записывает в OutLayers.GetRuntime() значение CachedExpressionData->MaterialLayers
2332   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2333     Если (CachedExpressionData->EditorOnlyData)
2336       Если (CachedExpressionData->EditorOnlyData->MaterialLayers.LayerStates.Num() != 0)
2338         Записывает в OutLayers.EditorOnly значение CachedExpressionData->EditorOnlyData->MaterialLayers
2339         Вызывает OutLayers.Validate()
2341       Иначе
2343         Возвращает false
2347   Возвращает true
2349 Возвращает false
```

<a id="sym-1333860"></a>

## UMaterial::GetRefractionSettings

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2352 · function

```
bool UMaterial::GetRefractionSettings(float & OutBiasValue) const
```

AST · строки 2352–2356

```
2354 Записывает в OutBiasValue значение RefractionDepthBias
2355 Возвращает true
```

<a id="sym-1333861"></a>

## UMaterial::GetBlendableLocation

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2358 · function

```
EBlendableLocation UMaterial::GetBlendableLocation(const UMaterial * Base) const
```

AST · строки 2358–2362

```
2360 Вызывает check(Base == this)
2361 Возвращает BlendableLocation
```

<a id="sym-1333862"></a>

## UMaterial::GetBlendablePriority

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2364 · function

```
int32 UMaterial::GetBlendablePriority(const UMaterial * Base) const
```

AST · строки 2364–2368

```
2366 Вызывает check(Base == this)
2367 Возвращает BlendablePriority
```

<a id="sym-1333863"></a>

## UMaterial::GetDependencies

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2370 · function

```
void UMaterial::GetDependencies(TSet<UMaterialInterface * > & Dependencies)
```

Передаёт управление Dependencies.Add с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 2370–2373

```
2372 Вызывает Dependencies.Add(this)
```

<a id="sym-1333864"></a>

## UMaterial::GetRenderProxy

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2375 · function

```
FMaterialRenderProxy * UMaterial::GetRenderProxy() const
```

AST · строки 2375–2378

```
2377 Возвращает DefaultMaterialInstance
```

<a id="sym-1333865"></a>

## UMaterial::GetPhysicalMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2380 · function

```
UPhysicalMaterial * UMaterial::GetPhysicalMaterial() const
```

AST · строки 2380–2387

```
2382 Если (GEngine)
2384   Возвращает (PhysMaterial != nullptr) ? PhysMaterial : GEngine->DefaultPhysMaterial
2386 Возвращает nullptr
```

<a id="sym-1333866"></a>

## UMaterial::GetPhysicalMaterialMask

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2389 · function

```
UPhysicalMaterialMask * UMaterial::GetPhysicalMaterialMask() const
```

AST · строки 2389–2392

```
2391 Возвращает PhysMaterialMask
```

<a id="sym-1333867"></a>

## UMaterial::GetPhysicalMaterialFromMap

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2394 · function

```
UPhysicalMaterial * UMaterial::GetPhysicalMaterialFromMap(int32 Index) const
```

AST · строки 2394–2401

```
2396 Если (Index >= 0 && Index < EPhysicalMaterialMaskColor::MAX)
2398   Возвращает PhysicalMaterialMap[Index]
2400 Возвращает nullptr
```

<a id="sym-1333868"></a>

## UMaterial::GetRenderTracePhysicalMaterialOutputs

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2403 · function

```
TArrayView<const TObjectPtr<UPhysicalMaterial>> UMaterial::GetRenderTracePhysicalMaterialOutputs() const
```

Возвращает результат MakeArrayView с аргументами RenderTracePhysicalMaterialOutputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2403–2406

```
2405 Возвращает MakeArrayView(RenderTracePhysicalMaterialOutputs)
```

<a id="sym-1333869"></a>

## UMaterial::SetRenderTracePhysicalMaterialOutputs

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2408 · function

```
void UMaterial::SetRenderTracePhysicalMaterialOutputs(TArrayView<TObjectPtr<class UPhysicalMaterial>> PhysicalMaterials)
```

Выполняет присваивание RenderTracePhysicalMaterialOutputs из PhysicalMaterials. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2408–2411

```
2410 Записывает в RenderTracePhysicalMaterialOutputs значение PhysicalMaterials
```

<a id="sym-1333870"></a>

## UMaterial::GetShaderTags

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2414 · function

```
void UMaterial::GetShaderTags(TArray<FName> & OutShaderTags) const
```

AST · строки 2414–2422

```
2416 Если (!CachedExpressionData || !CachedExpressionData->EditorOnlyData)
2418   Завершает вызов без значения
2421 Вызывает OutShaderTags.Append(CachedExpressionData->EditorOnlyData->ShaderTags)
```

<a id="sym-1333871"></a>

## UMaterial::GetMaterialTranslateValidationFlags

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2424 · function

```
EMaterialTranslateValidationFlags UMaterial::GetMaterialTranslateValidationFlags() const
```

AST · строки 2424–2432

```
2426 Объявляет — EMaterialTranslateValidationFlags Flags = EMaterialTranslateValidationFlags::None;
2427 Если (!bRelaxRuntimeVirtualTextureRestrictions && !bRelaxRuntimeVirtualTextureRestrictionsForOldContent)
2429   Обновляет Flags операцией |= с EMaterialTranslateValidationFlags::Strict_RuntimeVirtualTexture
2431 Возвращает Flags
```

<a id="sym-1333872"></a>

## UMaterial::GetNaniteOverride

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2435 · function

```
UMaterialInterface * UMaterial::GetNaniteOverride(TMicRecursionGuard RecursionGuard) const
```

Возвращает результат NaniteOverrideMaterial.GetOverrideMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2435–2438

```
2437 Возвращает NaniteOverrideMaterial.GetOverrideMaterial()
```

<a id="sym-1333873"></a>

## UMaterial::GetMaterialShadingModelString

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2449 · function

```
const TCHAR * UMaterial::GetMaterialShadingModelString(EMaterialShadingModel InMaterialShadingModel)
```

AST с фрагментами · строки 2449–2456

```
2451 Выбор ветви — switch (InMaterialShadingModel)
2453   Вызывает FOREACH_ENUM_EMATERIALSHADINGMODEL(CASE_ENUM_TO_TEXT)
2455 Возвращает TEXT("MSM_DefaultLit")
```

<a id="sym-1333874"></a>

## UMaterial::GetMaterialShadingModelFromString

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2458 · function

```
EMaterialShadingModel UMaterial::GetMaterialShadingModelFromString(const TCHAR * InMaterialShadingModelStr)
```

AST с фрагментами · строки 2458–2464

```
2460 Операция — #define TEXT_TO_SHADINGMODEL(m) TEXT_TO_ENUM(m, InMaterialShadingModelStr);
2461 Вызывает FOREACH_ENUM_EMATERIALSHADINGMODEL(TEXT_TO_SHADINGMODEL)
2462 Операция — #undef TEXT_TO_SHADINGMODEL
2463 Возвращает MSM_DefaultLit
```

<a id="sym-1333875"></a>

## UMaterial::GetBlendModeString

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2466 · function

```
const TCHAR * UMaterial::GetBlendModeString(EBlendMode InBlendMode)
```

AST · строки 2466–2483

```
2468 Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
2469 Выбор ветви — switch (InBlendMode)
2471   Ветка BLEND_Opaque
2471     Возвращает TEXT("BLEND_Opaque")
2472   Ветка BLEND_Masked
2472     Возвращает TEXT("BLEND_Masked")
2474   Ветка BLEND_Translucent
2474     Возвращает bSubstrateEnabled ? TEXT("BLEND_TranslucentGreyTransmittance") : TEXT("BLEND_Translucent")
2475   Ветка BLEND_Additive
2475     Возвращает TEXT("BLEND_Additive")
2477   Ветка BLEND_Modulate
2477     Возвращает bSubstrateEnabled ? TEXT("BLEND_ColoredTransmittanceOnly") : TEXT("BLEND_Modulate")
2478   Ветка BLEND_AlphaComposite
2478     Возвращает TEXT("BLEND_AlphaComposite")
2479   Ветка BLEND_AlphaHoldout
2479     Возвращает TEXT("BLEND_AlphaHoldout")
2480   Ветка BLEND_TranslucentColoredTransmittance
2480     Возвращает bSubstrateEnabled ? TEXT("BLEND_TranslucentColoredTransmittance") : TEXT("BLEND_TranslucentColoredTransmittance_SUBSTRATEONLY")
2482 Возвращает TEXT("BLEND_Opaque")
```

<a id="sym-1333876"></a>

## UMaterial::GetBlendModeFromString

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2485 · function

```
EBlendMode UMaterial::GetBlendModeFromString(const TCHAR * InBlendModeStr)
```

AST с фрагментами · строки 2485–2491

```
2487 Операция — #define TEXT_TO_BLENDMODE(b) TEXT_TO_ENUM(b, InBlendModeStr);
2488 Вызывает FOREACH_ENUM_EBLENDMODE(TEXT_TO_BLENDMODE)
2489 Операция — #undef TEXT_TO_BLENDMODE
2490 Возвращает BLEND_Opaque
```

<a id="sym-1333877"></a>

## UMaterial::GetForceRecompileTextureIdsHash

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2501 · function

```
uint64 UMaterial::GetForceRecompileTextureIdsHash() const
```

AST · строки 2501–2531

```
2503 Объявляет — TArray<UTexture*> ForceRecompileTextures;
2504 Перебор — for (const UMaterialExpression *MaterialExpression : GetExpressions())
2506   Если (MaterialExpression == nullptr)
2508     Переходит к следующей итерации — continue;
2510   Объявляет — TArray<UTexture*> ExpressionForceRecompileTextures;
2511   Вызывает MaterialExpression->GetTexturesForceMaterialRecompile(ExpressionForceRecompileTextures)
2512   Перебор — for (UTexture *ForceRecompileTexture : ExpressionForceRecompileTextures)
2514     Вызывает ForceRecompileTextures.AddUnique(ForceRecompileTexture)
2517 Если (ForceRecompileTextures.Num() <= 0)
2520   Возвращает 0u
2523 Объявляет — FXxHash64Builder TextureCompileDependencies;
2525 Перебор — for (UTexture *ForceRecompileTexture : ForceRecompileTextures)
2527   Вызывает TextureCompileDependencies.Update(&ForceRecompileTexture->GetLightingGuid(), sizeof(FGuid))
2530 Возвращает TextureCompileDependencies.Finalize().Hash
```

<a id="sym-1333878"></a>

## UMaterial::IsTextureForceRecompileCacheRessource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2533 · function

```
bool UMaterial::IsTextureForceRecompileCacheRessource(UTexture * Texture)
```

AST · строки 2533–2552

```
2535 Перебор — for (const UMaterialExpression *MaterialExpression : GetExpressions())
2537   Если (MaterialExpression == nullptr)
2539     Переходит к следующей итерации — continue;
2541   Объявляет — TArray<UTexture*> ExpressionForceRecompileTextures;
2542   Вызывает MaterialExpression->GetTexturesForceMaterialRecompile(ExpressionForceRecompileTextures)
2543   Перебор — for (UTexture *ForceRecompileTexture : ExpressionForceRecompileTextures)
2545     Если (Texture == ForceRecompileTexture)
2547       Возвращает true
2551 Возвращает false
```

<a id="sym-1333879"></a>

## UMaterial::UpdateMaterialShaderCacheAndTextureReferences

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2554 · function

```
void UMaterial::UpdateMaterialShaderCacheAndTextureReferences()
```

AST · строки 2554–2577

```
2557 Вызывает CancelOutstandingCompilation()
2560 Вызывает CacheResourceShadersForRendering(true)
2563 Если (GIsEditor)
2565   Вызывает UpdateLightmassTextureTracking()
2571 Если (!bIsPreviewMaterial && !bIsFunctionPreviewMaterial && !bIsMaterialEditorStatsMaterial)
2573   Объявляет — FGlobalComponentRecreateRenderStateContext RecreateComponentsRenderState;
2576 Вызывает PropagateDataToMaterialProxy()
```

<a id="sym-1333880"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2581 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,CacheResourceShadersForRendering,NoSync)
```

Границы Ctags · строки 2581–2649

```
2587 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterial::CacheResourceShadersForRendering)
2589 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
2590   Объявляет — FString TraceMaterialName;
2591   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
2593     Записывает в TraceMaterialName значение GetFullName()
2595   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, CacheResourceShadersForRendering, CpuChannel) << CacheResourceShadersForRendering.MaterialName(*TraceMaterialName)
2599 Ветка препроцессора — #if WITH_EDITOR
2601   Вызывает RebuildShadingModelField()
2604 Если (bRegenerateId)
2609   Вызывает ReleaseResourcesAndMutateDDCKey()
2612 Если (FApp::CanEverRender())
2614   Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
2615   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
2617   Объявляет — TArray<FMaterialResource*> ResourcesToCache;
2618   Цикл с условием — while (FeatureLevelsToCompile != 0)
2620     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
2621     Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
2626     Объявляет — FMaterialResource* CurrentResource = FindOrCreateMaterialResource(MaterialResources, this, nullptr, ShaderPlatform, ActiveQualityLevel);
2627     Вызывает check(CurrentResource)
2629     Вызывает ResourcesToCache.Reset()
2630     Вызывает ResourcesToCache.Add(CurrentResource)
2631     Вызывает CacheShadersForResources(ShaderPlatform, ResourcesToCache, PrecompileMode)
2634   Ветка препроцессора — #if WITH_EDITOR
2635     Объявляет — FString AdditionalFormatToCache = GCompileMaterialsForShaderFormatCVar->GetString();
2636     Если (!AdditionalFormatToCache.IsEmpty())
2638       Объявляет — EShaderPlatform AdditionalPlatform = ShaderFormatToLegacyShaderPlatform(FName(*AdditionalFormatToCache));
2639       Если (AdditionalPlatform != SP_NumPlatforms)
2641         Объявляет — TArray<FMaterialResourceForCooking> CookResourcesToCache;
2642         Вызывает CacheResourceShadersForCooking(AdditionalPlatform, CookResourcesToCache)
2647   Вызывает RecacheUniformExpressions(true)
```

<a id="sym-1333881"></a>

## UMaterial::CacheResourceShadersForCooking

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2652 · function

```
void UMaterial::CacheResourceShadersForCooking(EShaderPlatform ShaderPlatform,TArray<FMaterialResourceForCooking> & OutCachedMaterialResources,const ITargetPlatform * TargetPlatform,bool bBlocking)
```

AST с фрагментами · строки 2652–2682

```
2658 Объявляет — TArray<FMaterialResource*> NewResourcesToCache;
2659 Вызывает GetNewResources(ShaderPlatform, NewResourcesToCache)
2661 Ветка препроцессора — #if WITH_EDITOR
2664   Если (bBlocking)
2667     Вызывает CacheShadersForResources(ShaderPlatform, NewResourcesToCache, EMaterialShaderPrecompileMode::Background, TargetPlatform)
2669   Ветка препроцессора — #if WITH_EDITOR
2670     Операция — else { // For cooking, we can call the begin function and it will be completed as part of the polling mechanism. BeginCacheShadersForResources(ShaderPlatform, NewResourcesToCache, EMaterialShaderPrecompileMode::Background, TargetPlatform); }
2677   Вызывает OutCachedMaterialResources.Reserve(OutCachedMaterialResources.Num() + NewResourcesToCache.Num())
2678   Перебор — for (FMaterialResource* Resource : NewResourcesToCache)
2680     Вызывает OutCachedMaterialResources.Add({ Resource, ShaderPlatform })
```

<a id="sym-1333882"></a>

## UMaterial::GetNewResources

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2685 · function

```
void UMaterial::GetNewResources(EShaderPlatform ShaderPlatform,TArray<FMaterialResource * > & NewResourcesToCache)
```

AST · строки 2685–2721

```
2687 Объявляет — ERHIFeatureLevel::Type TargetFeatureLevel = GetMaxSupportedFeatureLevel(ShaderPlatform);
2689 Объявляет — TArray<bool, TInlineAllocator<EMaterialQualityLevel::Num> > QualityLevelsUsed;
2690 Вызывает GetQualityLevelUsageForCooking(QualityLevelsUsed, ShaderPlatform)
2692 Объявляет — const UShaderPlatformQualitySettings* MaterialQualitySettings = UMaterialShaderQualitySettings::Get()->GetShaderPlatformQualitySettings(ShaderPlatform);
2693 Объявляет — bool bNeedDefaultQuality = false;
2695 Цикл — for (int32 QualityLevelIndex = 0; QualityLevelIndex < EMaterialQualityLevel::Num; QualityLevelIndex++)
2698   Если (QualityLevelsUsed[QualityLevelIndex])
2700     Объявляет — FMaterialResource* NewResource = AllocateResource();
2701     Вызывает NewResource->SetMaterial(this, nullptr, ShaderPlatform, (EMaterialQualityLevel::Type)QualityLevelIndex)
2702     Вызывает NewResourcesToCache.Add(NewResource)
2704   Иначе
2706     Объявляет — const FMaterialQualityOverrides& QualityOverrides = MaterialQualitySettings->GetQualityOverrides((EMaterialQualityLevel::Type)QualityLevelIndex);
2707     Если (!QualityOverrides.bDiscardQualityDuringCook)
2710       Записывает в bNeedDefaultQuality значение true
2715 Если (bNeedDefaultQuality)
2717   Объявляет — FMaterialResource* NewResource = AllocateResource();
2718   Вызывает NewResource->SetMaterial(this, nullptr, ShaderPlatform)
2719   Вызывает NewResourcesToCache.Add(NewResource)
```

<a id="sym-1333883"></a>

## MaterialImpl::HandleCacheShadersForResourcesErrors

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2725 · function

```
void MaterialImpl::HandleCacheShadersForResourcesErrors(bool bSuccess,EShaderPlatform ShaderPlatform,UMaterial * This,FMaterialResource * CurrentResource)
```

AST · строки 2725–2770

```
2727 Если (!bSuccess)
2729   Объявляет — const bool bIsDefaultMaterial = This->IsDefaultMaterial();
2730   Объявляет — FString ErrorString;
2731   Если (bIsDefaultMaterial)
2733     Обновляет ErrorString операцией += с FString::Printf(TEXT("Failed to compile Default Material for platform %s!\n"), *LegacyShaderPlatformToShaderFormat(ShaderPlatform).ToString())
2736   Иначе
2738     Обновляет ErrorString операцией += с FString::Printf(TEXT("Failed to compile Material for platform %s, Default Material will be used in game.\n"), *LegacyShaderPlatformToShaderFormat(ShaderPlatform).ToString())
2742   Ветка препроцессора — #if WITH_EDITOR
2743     Объявляет — const TArray<FString>& CompileErrors = CurrentResource->GetCompileErrors();
2744     Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
2746       Обновляет ErrorString операцией += с FString::Printf(TEXT("	%s\n"), *CompileErrors[ErrorIndex])
2750   Если (bIsDefaultMaterial)
2752     Если (AreShaderErrorsFatal())
2754       Вызывает UE_ASSET_LOG(LogMaterial, Fatal, This, TEXT("%s"), *ErrorString)
2756     Иначе
2758       Вызывает UE_ASSET_LOG(LogMaterial, Error, This, TEXT("%s"), *ErrorString)
2761   Иначе
2761     Если (CVarMaterialLogErrorOnFailure.GetValueOnAnyThread())
2763       Вызывает UE_ASSET_LOG(LogMaterial, Error, This, TEXT("%s"), *ErrorString)
2765     Иначе
2767       Вызывает UE_ASSET_LOG(LogMaterial, Warning, This, TEXT("%s"), *ErrorString)
```

<a id="sym-1333884"></a>

## UMaterial::CacheShadersForResources

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2773 · function

```
void UMaterial::CacheShadersForResources(EShaderPlatform ShaderPlatform,const TArray<FMaterialResource * > & ResourcesToCache,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

AST · строки 2773–2785

```
2775 Ветка препроцессора — #if WITH_EDITOR
2776   Вызывает check(!HasAnyFlags(RF_NeedPostLoad))
2778 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < ResourcesToCache.Num(); ResourceIndex++)
2780   Объявляет — FMaterialResource* CurrentResource = ResourcesToCache[ResourceIndex];
2781   Объявляет — const bool bSuccess = CurrentResource->CacheShaders(PrecompileMode, TargetPlatform);
2783   Вызывает MaterialImpl::HandleCacheShadersForResourcesErrors(bSuccess, ShaderPlatform, this, CurrentResource)
```

<a id="sym-1333885"></a>

## UMaterial::BeginCacheShadersForResources

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2789 · function

```
void UMaterial::BeginCacheShadersForResources(EShaderPlatform ShaderPlatform,const TArray<FMaterialResource * > & ResourcesToCache,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

AST · строки 2789–2806

```
2791 Вызывает check(!HasAnyFlags(RF_NeedPostLoad))
2793 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < ResourcesToCache.Num(); ResourceIndex++)
2795   Объявляет — FMaterialResource* CurrentResource = ResourcesToCache[ResourceIndex];
2796   Вызывает CurrentResource->BeginCacheShaders(PrecompileMode, TargetPlatform, [WeakThis = MakeWeakObjectPtr(this), CurrentResource, ShaderPlatform](bool bSuccess) { if (UMaterial* This = WeakThis.Get()) { MaterialImpl::HandleCacheShadersForResourcesErrors(bSuccess, ShaderPlatform, This, CurrentResource); } } )
```

<a id="sym-1333886"></a>

## UMaterial::BeginCacheShadersForResources::__anon2a9f60580502

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2798 · function

```
UMaterial::BeginCacheShadersForResources::__anon2a9f60580502(bool bSuccess)
```

Лямбда AST · строки 2798–2803

```
2797 Захват лямбды — [WeakThis = MakeWeakObjectPtr(this), CurrentResource, ShaderPlatform]
2799 Если (UMaterial* This = WeakThis.Get())
2801   Вызывает MaterialImpl::HandleCacheShadersForResourcesErrors(bSuccess, ShaderPlatform, This, CurrentResource)
```

<a id="sym-1333887"></a>

## UMaterial::CacheShaders

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2810 · function

```
void UMaterial::CacheShaders(EMaterialShaderPrecompileMode CompileMode)
```

Передаёт управление CacheResourceShadersForRendering с аргументами false, CompileMode. Сам вызов записан как отдельная инструкция.

AST · строки 2810–2813

```
2812 Вызывает CacheResourceShadersForRendering(false, CompileMode)
```

<a id="sym-1333888"></a>

## UMaterial::CacheGivenTypesForCooking

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2816 · function

```
void UMaterial::CacheGivenTypesForCooking(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

AST · строки 2816–2834

```
2818 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterial::CacheGivenTypes)
2820 Если (QualityLevel == EMaterialQualityLevel::Num)
2822   Записывает в QualityLevel значение GetCachedScalabilityCVars().MaterialQualityLevel
2825 Объявляет — FMaterialResource* CurrentResource = FindOrCreateMaterialResource(MaterialResources, this, nullptr, ShaderPlatform, QualityLevel);
2826 Вызывает check(CurrentResource)
2829 Объявляет — const bool bSuccess = CurrentResource->CacheShaders(EMaterialShaderPrecompileMode::None);
2830 Если (bSuccess)
2832   Вызывает CurrentResource->CacheGivenTypes(VFTypes, PipelineTypes, ShaderTypes)
```

<a id="sym-1333889"></a>

## UMaterial::IsComplete

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2837 · function

```
bool UMaterial::IsComplete() const
```

AST · строки 2837–2859

```
2839 Объявляет — bool bComplete = true;
2840 Если (FApp::CanEverRender())
2842   Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
2843   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
2845   Цикл с условием — while (FeatureLevelsToCompile != 0)
2847     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
2848     Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
2850     Объявляет — FMaterialResource* CurrentResource = FindMaterialResource(MaterialResources, ShaderPlatform, ActiveQualityLevel, true);
2851     Если (CurrentResource && !CurrentResource->IsGameThreadShaderMapComplete())
2853       Записывает в bComplete значение false
2854       Выходит из ближайшего цикла или switch — break;
2858 Возвращает bComplete
```

<a id="sym-1333890"></a>

## UMaterial::IsCompiling

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2862 · function

```
bool UMaterial::IsCompiling() const
```

AST · строки 2862–2884

```
2864 Объявляет — bool bIsCompiling = false;
2865 Если (FApp::CanEverRender())
2867   Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
2868   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
2870   Цикл с условием — while (FeatureLevelsToCompile != 0)
2872     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
2873     Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
2875     Объявляет — FMaterialResource* CurrentResource = FindMaterialResource(MaterialResources, ShaderPlatform, ActiveQualityLevel, true);
2876     Если (CurrentResource && !CurrentResource->IsCompilationFinished())
2878       Записывает в bIsCompiling значение true
2879       Выходит из ближайшего цикла или switch — break;
2883 Возвращает bIsCompiling
```

<a id="sym-1333891"></a>

## UMaterial::PrecachePSOs

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2887 · function

```
FGraphEventArray UMaterial::PrecachePSOs(const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const FPSOPrecacheParams & InPreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

AST · строки 2887–2905

```
2889 Объявляет — FGraphEventArray GraphEvents;
2890 Если (FApp::CanEverRender() && MaterialResources.Num() > 0 && (PipelineStateCache::IsPSOPrecachingEnabled() || IsPSOShaderPreloadingEnabled()) && UMaterialInterface::IsDefaultMaterialInitialized())
2892   Объявляет — EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
2893   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
2894   Цикл с условием — while (FeatureLevelsToCompile != 0)
2896     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
2897     Объявляет — FMaterialResource* MaterialResource = FindMaterialResource(MaterialResources, GetFeatureLevelShaderPlatform_Checked(FeatureLevel), ActiveQualityLevel, true/*bAllowDefaultMaterial*/);
2898     Если (MaterialResource)
2900       Вызывает GraphEvents.Append(MaterialResource->CollectPSOs(VertexFactoryDataList, InPreCacheParams, Priority, OutMaterialPSORequestIDs))
2904 Возвращает GraphEvents
```

<a id="sym-1333892"></a>

## UMaterial::ReleaseResourcesAndMutateDDCKey

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2907 · function

```
void UMaterial::ReleaseResourcesAndMutateDDCKey(const FGuid & TransformationId)
```

AST · строки 2907–2935

```
2909 Если (TransformationId.IsValid())
2912   Обновляет StateId.A операцией ^= с TransformationId.A
2913   Обновляет StateId.B операцией ^= с TransformationId.B
2914   Обновляет StateId.C операцией ^= с TransformationId.C
2915   Обновляет StateId.D операцией ^= с TransformationId.D
2918 Иначе
2920   Вызывает FPlatformMisc::CreateGuid(StateId)
2923 Если (FApp::CanEverRender())
2925   Перебор — for (FMaterialResource* CurrentResource : MaterialResources)
2927     Вызывает CurrentResource->ReleaseShaderMap()
2931   Объявляет — FMaterialResourceDeferredDeletionArray ResourcesToFree = MoveTemp(MaterialResources);
2932   Вызывает MaterialResources.Reset()
2933   Вызывает FMaterial::DeferredDeleteArray(ResourcesToFree)
```

<a id="sym-1333893"></a>

## UMaterial::GetSortingGroup

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2937 · function

```
const FParameterGroupData * UMaterial::GetSortingGroup(const FString & InGroupName)
```

AST · строки 2937–2947

```
2939 Ветка препроцессора — #if WITH_EDITOR
2940   Объявляет — UMaterialEditorOnlyData* LocalData = GetEditorOnlyData();
2941   Если (LocalData)
2943     Возвращает LocalData->ParameterGroupData.FindByKey(InGroupName)
2946 Возвращает nullptr
```

<a id="sym-1333894"></a>

## UMaterial::AttemptInsertNewGroupName

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2949 · function

```
bool UMaterial::AttemptInsertNewGroupName(const FString & InNewName)
```

AST · строки 2949–2967

```
2951 Ветка препроцессора — #if WITH_EDITOR
2952   Объявляет — UMaterialEditorOnlyData* LocalData = GetEditorOnlyData();
2953   Если (LocalData)
2955     Объявляет — FParameterGroupData* ParameterGroupDataElement = LocalData->ParameterGroupData.FindByKey(InNewName);
2956     Если (ParameterGroupDataElement == nullptr)
2958       Объявляет — FParameterGroupData NewGroupData;
2959       Записывает в NewGroupData.GroupName значение InNewName
2960       Записывает в NewGroupData.GroupSortPriority значение 0
2961       Вызывает LocalData->ParameterGroupData.Add(NewGroupData)
2962       Возвращает true
2966 Возвращает false
```

<a id="sym-1333895"></a>

## UMaterial::GetMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2969 · function

```
FMaterialResource * UMaterial::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 2969–2976

```
2971 Если (QualityLevel == EMaterialQualityLevel::Num)
2973   Записывает в QualityLevel значение GetCachedScalabilityCVars().MaterialQualityLevel
2975 Возвращает FindMaterialResource(MaterialResources, InShaderPlatform, QualityLevel, true)
```

<a id="sym-1333896"></a>

## UMaterial::GetMaterialResource

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2978 · function

```
const FMaterialResource * UMaterial::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel) const
```

AST · строки 2978–2985

```
2980 Если (QualityLevel == EMaterialQualityLevel::Num)
2982   Записывает в QualityLevel значение GetCachedScalabilityCVars().MaterialQualityLevel
2984 Возвращает FindMaterialResource(MaterialResources, InShaderPlatform, QualityLevel, true)
```

<a id="sym-1333897"></a>

## UMaterial::Serialize

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 2987 · function

```
void UMaterial::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 2987–3198

```
2989 Вызывает LLM_SCOPE(ELLMTag::Materials)
2990 Вызывает SCOPED_LOADTIMER(MaterialSerializeTime)
2992 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
2993 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
2994 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
2995 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
2996 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
2999 Ветка препроцессора — #if WITH_EDITOR
3000   Если (Ar.IsSaving() && Ar.IsCooking() && ShouldStripUnusedDefaultTextures())
3002     Объявляет — constexpr bool bKeepProjectPrivateTextures = true;
3003     Вызывает StripUnusedDefaultTextures(bKeepProjectPrivateTextures)
3007 Вызывает Super::Serialize(Ar)
3009 Если (Ar.UEVer() >= VER_UE4_PURGED_FMATERIAL_COMPILE_OUTPUTS)
3011   Вызывает UE::MaterialInterface::Private::SerializeInlineShaderMaps( Ar, LoadedMaterialResources #if WITH_EDITOR , NAME_None , &CachedMaterialResourcesForCooking #else , GetFName() #endif )
3021 Иначе
3023   Ветка препроцессора — #if WITH_EDITOR
3024     Объявляет — FMaterialResource* LegacyResource = AllocateResource();
3025     Вызывает LegacyResource->LegacySerialize(Ar)
3026     Записывает в StateId значение LegacyResource->GetLegacyId()
3027     Операция — delete LegacyResource
3031 Ветка препроцессора — #if WITH_EDITOR
3035   Объявляет — bool bLocalSavedCachedExpressionData_DEPRECATED = false;
3036   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::MaterialSavedCachedData && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::MaterialInterfaceSavedCachedData)
3039     Операция — Ar << bLocalSavedCachedExpressionData_DEPRECATED
3042   Если (Ar.IsLoading() && bSavedCachedExpressionData_DEPRECATED)
3044     Записывает в bSavedCachedExpressionData_DEPRECATED значение false
3045     Записывает в bLocalSavedCachedExpressionData_DEPRECATED значение true
3048   Если (bLocalSavedCachedExpressionData_DEPRECATED)
3050     Объявляет — FMaterialCachedExpressionData LocalCachedExpressionData;
3051     Объявляет — UScriptStruct* Struct = FMaterialCachedExpressionData::StaticStruct();
3052     Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)&LocalCachedExpressionData, Struct, nullptr)
3057 Ветка препроцессора — #if WITH_EDITOR
3058   Если (Ar.UEVer() < VER_UE4_FLIP_MATERIAL_COORDS)
3060     Вызывает GMaterialsThatNeedExpressionsFlipped.Set(this)
3062   Иначе
3062     Если (Ar.UEVer() < VER_UE4_FIX_MATERIAL_COORDS)
3064       Вызывает GMaterialsThatNeedCoordinateCheck.Set(this)
3066     Иначе
3066       Если (Ar.UEVer() < VER_UE4_FIX_MATERIAL_COMMENTS)
3068         Вызывает GMaterialsThatNeedCommentFix.Set(this)
3071   Если (Ar.UEVer() < VER_UE4_ADD_LINEAR_COLOR_SAMPLER)
3073     Вызывает GMaterialsThatNeedSamplerFixup.Set(this)
3077 Операция — static_assert(MP_MAX == 35, "New material properties must have DoMaterialAttributeReorder called on them to ensure that any future reordering of property pins is correctly applied.");
3079 Если (Ar.UEVer() < VER_UE4_MATERIAL_MASKED_BLENDMODE_TIDY)
3083   Если (BlendMode == BLEND_Masked && !bIsMasked_DEPRECATED)
3085     Записывает в bCanMaskedBeAssumedOpaque значение true
3087   Иначе
3089     Записывает в bCanMaskedBeAssumedOpaque значение false
3093 Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::IntroducedMeshDecals)
3095   Если (MaterialDomain == MD_DeferredDecal)
3097     Записывает в BlendMode значение BLEND_Translucent
3101 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::NaniteForceMaterialUsage)
3103   Объявляет — bool bForceNaniteUsage = false;
3104   Если (Ar.IsSaving() && Ar.IsCooking() && Ar.IsPersistent() && !Ar.IsObjectReferenceCollector())
3106     Объявляет — static auto NaniteForceEnableMeshesCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.ForceEnableMeshes"));
3107     Объявляет — static bool bForceNaniteUsageValue = (NaniteForceEnableMeshesCVar && NaniteForceEnableMeshesCVar->GetValueOnAnyThread() != 0);
3108     Записывает в bForceNaniteUsage значение bForceNaniteUsageValue
3110   Операция — Ar << bForceNaniteUsage
3111   Если (Ar.IsLoading() && bForceNaniteUsage)
3113     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bUsedWithNanite = true;
3115     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3119 Ветка препроцессора — #if WITH_EDITOR
3120   Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::RemoveDecalBlendMode)
3122     Если (MaterialDomain == MD_DeferredDecal)
3124       Вызывает GMaterialsThatNeedDecalFix.Set(this)
3128   Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MaterialFeatureLevelNodeFixForSM6)
3130     Вызывает GMaterialsThatNeedFeatureLevelSM6Fix.Set(this)
3134 Ветка препроцессора — #if WITH_EDITOR
3135   Если (Ar.IsSaving() && Ar.IsCooking() && Ar.IsPersistent() && !Ar.IsObjectReferenceCollector() && FShaderLibraryCooker::NeedsShaderStableKeys(EShaderPlatform::SP_NumPlatforms))
3137     Вызывает SaveShaderStableKeys(Ar.CookingTarget())
3141 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3142   Если (MaterialDomain == MD_Volume && Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::VolumeExtinctionBecomesRGB)
3145     Если (Opacity_DEPRECATED.IsConnected())
3148       Вызывает SubsurfaceColor_DEPRECATED.Connect(Opacity_DEPRECATED.OutputIndex, Opacity_DEPRECATED.Expression)
3150       Записывает в Opacity_DEPRECATED.Expression значение nullptr
3154       Объявляет — static FGuid VolumeExtinctionBecomesRGBConversionGuid(TEXT("2768E88D-9B58-4C53-9CB9-75696D1DF0CD"));
3155       Вызывает ReleaseResourcesAndMutateDDCKey(VolumeExtinctionBecomesRGBConversionGuid)
3160 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MaterialTranslucencyPass)
3162   Если (bEnableSeparateTranslucency_DEPRECATED == false)
3164     Записывает в TranslucencyPass значение MTP_BeforeDOF
3168 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MaterialPixelDepthOffsetMode)
3171   Записывает в PixelDepthOffsetMode значение PDOM_Legacy
3174 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SubsurfaceProfileGuid)
3177   Если (SubsurfaceProfiles.IsEmpty() && SubsurfaceProfile)
3179     Вызывает SubsurfaceProfiles.Add(SubsurfaceProfile)
3183 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AddMeshDeformerUsageFlag)
3186   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bUsedWithMeshDeformer = bUsedWithSkeletalMesh;
3188   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3191 Ветка препроцессора — #if WITH_EDITOR
3192   Если (Ar.IsSaving() && Ar.IsCooking() && ShouldStripUnusedDefaultTextures())
3195     Записывает в ReferencedDefaultTextures значение CachedExpressionData->EditorOnlyData->EditorReferencedDefaultTextures
```

<a id="sym-1333898"></a>

## UMaterial::PostDuplicate

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3200 · function

```
void UMaterial::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 3200–3209

```
3202 Вызывает Super::PostDuplicate(bDuplicateForPIE)
3204 Если (!CVarMaterialsDuplicateVerbatim.GetValueOnAnyThread())
3207   Вызывает FPlatformMisc::CreateGuid(StateId)
```

<a id="sym-1333899"></a>

## UMaterial::BackwardsCompatibilityInputConversion

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3213 · function

```
void UMaterial::BackwardsCompatibilityInputConversion()
```

AST · строки 3213–3257

```
3215 Если ( ShadingModel != MSM_Unlit )
3217   Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
3218   Объявляет — bool bIsDS = DiffuseColor_DEPRECATED.IsConnected() || SpecularColor_DEPRECATED.IsConnected();
3219   Объявляет — bool bIsBMS = EditorOnly->BaseColor.IsConnected() || EditorOnly->Metallic.IsConnected() || EditorOnly->Specular.IsConnected();
3221   Если ( bIsDS && !bIsBMS )
3224     Если (!GConvertFromDiffSpecMaterialFunction)
3226       Записывает в GConvertFromDiffSpecMaterialFunction значение LoadObject< UMaterialFunction >(nullptr, TEXT("/Engine/Functions/Engine_MaterialFunctions01/Shading/ConvertFromDiffSpec.ConvertFromDiffSpec"), nullptr, LOAD_None, nullptr)
3227       Вызывает checkf(GConvertFromDiffSpecMaterialFunction, TEXT("Cannot load ConvertFromDiffSpec"))
3228       Вызывает GConvertFromDiffSpecMaterialFunction->AddToRoot()
3229       Вызывает check(!GConvertFromDiffSpecMaterialFunction->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
3232     Вызывает check( GConvertFromDiffSpecMaterialFunction )
3234     Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionExpression = NewObject<UMaterialExpressionMaterialFunctionCall>(this);
3235     Вызывает EditorOnly->ExpressionCollection.Expressions.Add( FunctionExpression )
3237     Обновляет FunctionExpression->MaterialExpressionEditorX операцией += с 200
3239     Записывает в FunctionExpression->MaterialFunction значение GConvertFromDiffSpecMaterialFunction
3240     Вызывает FunctionExpression->UpdateFromFunctionResource()
3242     Если ( DiffuseColor_DEPRECATED.IsConnected() )
3244       Вызывает FunctionExpression->GetInput(0)->Connect( DiffuseColor_DEPRECATED.OutputIndex, DiffuseColor_DEPRECATED.Expression )
3247     Если ( SpecularColor_DEPRECATED.IsConnected() )
3249       Вызывает FunctionExpression->GetInput(1)->Connect( SpecularColor_DEPRECATED.OutputIndex, SpecularColor_DEPRECATED.Expression )
3252     Вызывает EditorOnly->BaseColor.Connect( 0, FunctionExpression )
3253     Вызывает EditorOnly->Metallic.Connect( 1, FunctionExpression )
3254     Вызывает EditorOnly->Specular.Connect( 2, FunctionExpression )
```

<a id="sym-1333900"></a>

## UMaterial::BackwardsCompatibilityVirtualTextureOutputConversion

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3259 · function

```
void UMaterial::BackwardsCompatibilityVirtualTextureOutputConversion()
```

AST · строки 3259–3335

```
3262 Если (MaterialDomain == MD_RuntimeVirtualTexture)
3265   Объявляет — static FGuid BackwardsCompatibilityVirtualTextureOutputConversionGuid(TEXT("BABD7074-001F-4FC2-BDE5-3A0C436F4414"));
3267   Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
3269   Записывает в MaterialDomain значение MD_Surface
3271   Если (!bUseMaterialAttributes)
3274     Объявляет — UMaterialExpressionRuntimeVirtualTextureOutput* OutputExpression = NewObject<UMaterialExpressionRuntimeVirtualTextureOutput>(this);
3275     Вызывает EditorOnly->ExpressionCollection.Expressions.Add(OutputExpression)
3277     Записывает в OutputExpression->MaterialExpressionEditorX значение EditorX
3278     Записывает в OutputExpression->MaterialExpressionEditorY значение EditorY - 300
3280     Если (EditorOnly->BaseColor.IsConnected())
3282       Вызывает OutputExpression->GetInput(0)->Connect(EditorOnly->BaseColor.OutputIndex, EditorOnly->BaseColor.Expression)
3284     Если (EditorOnly->Specular.IsConnected())
3286       Вызывает OutputExpression->GetInput(1)->Connect(EditorOnly->Specular.OutputIndex, EditorOnly->Specular.Expression)
3288     Если (EditorOnly->Roughness.IsConnected())
3290       Вызывает OutputExpression->GetInput(2)->Connect(EditorOnly->Roughness.OutputIndex, EditorOnly->Roughness.Expression)
3292     Если (EditorOnly->Normal.IsConnected())
3294       Если (bTangentSpaceNormal)
3296         Вызывает OutputExpression->GetInput(3)->Connect(EditorOnly->Normal.OutputIndex, EditorOnly->Normal.Expression)
3298       Иначе
3301         Объявляет — UMaterialExpressionTransform* TransformExpression = NewObject<UMaterialExpressionTransform>(this);
3302         Вызывает EditorOnly->ExpressionCollection.Expressions.Add(TransformExpression)
3304         Записывает в TransformExpression->MaterialExpressionEditorX значение EditorX - 300
3305         Записывает в TransformExpression->MaterialExpressionEditorY значение EditorY - 300
3306         Записывает в TransformExpression->TransformSourceType значение TRANSFORMSOURCE_Tangent
3307         Записывает в TransformExpression->TransformType значение TRANSFORM_World
3308         Вызывает TransformExpression->Input.Connect(EditorOnly->Normal.OutputIndex, EditorOnly->Normal.Expression)
3310         Вызывает OutputExpression->GetInput(3)->Connect(0, TransformExpression)
3313     Если (EditorOnly->Opacity.IsConnected())
3315       Вызывает OutputExpression->GetInput(5)->Connect(EditorOnly->Opacity.OutputIndex, EditorOnly->Opacity.Expression)
3318     Если (!IsOpaqueBlendMode(BlendMode))
3322       Если (EditorOnly->Opacity.IsConnected())
3324         Вызывает EditorOnly->OpacityMask.Connect(EditorOnly->Opacity.OutputIndex, EditorOnly->Opacity.Expression)
3325         Записывает в EditorOnly->Opacity.Expression значение nullptr
3327       Записывает в BlendMode значение EditorOnly->OpacityMask.IsConnected() ? BLEND_Masked : BLEND_Opaque
3328       Записывает в bCanMaskedBeAssumedOpaque значение !EditorOnly->OpacityMask.Expression && !(EditorOnly->OpacityMask.UseConstant && EditorOnly->OpacityMask.Constant < 0.999f)
3333   Вызывает ReleaseResourcesAndMutateDDCKey(BackwardsCompatibilityVirtualTextureOutputConversionGuid)
```

<a id="sym-1333901"></a>

## UMaterial::BackwardsCompatibilityDecalConversion

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3337 · function

```
void UMaterial::BackwardsCompatibilityDecalConversion()
```

AST · строки 3337–3422

```
3339 Если (GMaterialsThatNeedDecalFix.Get(this))
3342   Объявляет — static FGuid BackwardsCompatibilityDecalConversionGuid(TEXT("352069F8-1B8C-406A-9B88-6946BCDF2C10"));
3344   Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
3346   Вызывает GMaterialsThatNeedDecalFix.Clear(this)
3349   Если (DecalBlendMode == DBM_AlphaComposite)
3351     Записывает в BlendMode значение BLEND_AlphaComposite
3353   Иначе
3353     Если (DecalBlendMode == DBM_Stain)
3355       Записывает в BlendMode значение BLEND_Modulate
3357     Иначе
3359       Записывает в BlendMode значение BLEND_Translucent
3363   Если (DecalBlendMode == DBM_DBuffer_Normal || DecalBlendMode == DBM_DBuffer_Roughness || DecalBlendMode == DBM_DBuffer_NormalRoughness)
3365     Записывает в EditorOnly->BaseColor.Expression значение nullptr
3367   Если (DecalBlendMode == DBM_DBuffer_Color || DecalBlendMode == DBM_DBuffer_Roughness || DecalBlendMode == DBM_DBuffer_ColorRoughness || DecalBlendMode == DBM_AlphaComposite)
3369     Записывает в EditorOnly->Normal.Expression значение nullptr
3371   Если (DecalBlendMode == DBM_DBuffer_Color || DecalBlendMode == DBM_DBuffer_Normal || DecalBlendMode == DBM_DBuffer_ColorNormal)
3373     Записывает в EditorOnly->Roughness.Expression значение EditorOnly->Specular.Expression = EditorOnly->Metallic.Expression = nullptr
3378   Если (DecalBlendMode == DBM_Translucent || DecalBlendMode == DBM_AlphaComposite || DecalBlendMode == DBM_Stain)
3380     Если (!EditorOnly->BaseColor.IsConnected() || !EditorOnly->Metallic.IsConnected())
3382       Объявляет — UMaterialExpressionConstant* Expression = NewObject<UMaterialExpressionConstant>(this);
3383       Вызывает EditorOnly->ExpressionCollection.Expressions.Add(Expression)
3385       Записывает в Expression->MaterialExpressionEditorX значение EditorX - 100
3386       Записывает в Expression->MaterialExpressionEditorY значение EditorY - 120
3387       Записывает в Expression->R значение 0.f
3389       Если (!EditorOnly->BaseColor.IsConnected())
3391         Вызывает EditorOnly->BaseColor.Connect(0, Expression)
3393       Если (!EditorOnly->Metallic.IsConnected())
3395         Вызывает EditorOnly->Metallic.Connect(0, Expression)
3399     Если (!EditorOnly->Roughness.IsConnected() || !EditorOnly->Specular.IsConnected())
3401       Объявляет — UMaterialExpressionConstant* Expression = NewObject<UMaterialExpressionConstant>(this);
3402       Вызывает EditorOnly->ExpressionCollection.Expressions.Add(Expression)
3404       Записывает в Expression->MaterialExpressionEditorX значение EditorX - 100
3405       Записывает в Expression->MaterialExpressionEditorY значение EditorY - 60
3406       Записывает в Expression->R значение .5f
3408       Если (!EditorOnly->Roughness.IsConnected())
3410         Вызывает EditorOnly->Roughness.Connect(0, Expression)
3412       Если (!EditorOnly->Specular.IsConnected())
3414         Вызывает EditorOnly->Specular.Connect(0, Expression)
3420   Вызывает ReleaseResourcesAndMutateDDCKey(BackwardsCompatibilityDecalConversionGuid)
```

<a id="sym-1333902"></a>

## AddSurfaceSubstrateShadingModelFromMaterialShadingModels

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3425 · function

```
void AddSurfaceSubstrateShadingModelFromMaterialShadingModels(FSubstrateMaterialInfo & OutInfo,const FMaterialShadingModelField & InShadingModels)
```

AST · строки 3425–3439

```
3427 Если (InShadingModels.HasShadingModel(MSM_Unlit))
3427   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_Unlit)
3428 Если (InShadingModels.HasShadingModel(MSM_DefaultLit))
3428   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_DefaultLit)
3429 Если (InShadingModels.HasShadingModel(MSM_Subsurface))
3429   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceWrap)
3430 Если (InShadingModels.HasShadingModel(MSM_PreintegratedSkin))
3430   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceMFP)
3431 Если (InShadingModels.HasShadingModel(MSM_ClearCoat))
3431   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_ClearCoat)
3432 Если (InShadingModels.HasShadingModel(MSM_SubsurfaceProfile))
3432   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceProfile)
3433 Если (InShadingModels.HasShadingModel(MSM_TwoSidedFoliage))
3433   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceThinTwoSided)
3434 Если (InShadingModels.HasShadingModel(MSM_Hair))
3434   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_Hair)
3435 Если (InShadingModels.HasShadingModel(MSM_Cloth))
3435   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_Cloth)
3436 Если (InShadingModels.HasShadingModel(MSM_Eye))
3436   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_Eye)
3437 Если (InShadingModels.HasShadingModel(MSM_SingleLayerWater))
3437   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_SingleLayerWater)
3438 Если (InShadingModels.HasShadingModel(MSM_ThinTranslucent))
3438   Вызывает OutInfo.AddShadingModel(ESubstrateShadingModel::SSM_ThinTranslucent)
```

<a id="sym-1333903"></a>

## AddSurfaceSubstrateShadingModelFromMaterialShadingModel

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3441 · function

```
void AddSurfaceSubstrateShadingModelFromMaterialShadingModel(FSubstrateMaterialInfo & OutInfo,const EMaterialShadingModel & InShadingModel)
```

AST · строки 3441–3449

```
3443 Если (InShadingModel < MSM_NUM)
3445   Объявляет — FMaterialShadingModelField ShadingModel;
3446   Вызывает ShadingModel.AddShadingModel(InShadingModel)
3447   Вызывает AddSurfaceSubstrateShadingModelFromMaterialShadingModels(OutInfo, ShadingModel)
```

<a id="sym-1333904"></a>

## ConvertLegacyBlendMode

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3451 · function

```
EBlendMode ConvertLegacyBlendMode(EBlendMode InBlendMode,FMaterialShadingModelField InShadingModels)
```

AST · строки 3451–3462

```
3453 Если (InShadingModels.CountShadingModels() == 1 && InShadingModels.GetFirstShadingModel() == EMaterialShadingModel::MSM_ThinTranslucent)
3455   Возвращает BLEND_TranslucentColoredTransmittance
3457 Иначе
3457   Если (InBlendMode == BLEND_Translucent)
3459     Возвращает BLEND_TranslucentGreyTransmittance
3461 Возвращает InBlendMode
```

<a id="sym-1333905"></a>

## GetSubstrateConversionVersion

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3469 · function

```
int32 GetSubstrateConversionVersion()
```

AST · строки 3469–3469

```
3469 Возвращает 1
```

<a id="sym-1333906"></a>

## GetSubstrateNoConversionVersion

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3474 · function

```
int32 GetSubstrateNoConversionVersion()
```

AST · строки 3474–3474

```
3474 Возвращает 0
```

<a id="sym-1333907"></a>

## GetSubstrateInvalidVersion

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3476 · function

```
int32 GetSubstrateInvalidVersion()
```

AST · строки 3476–3476

```
3476 Возвращает -1
```

<a id="sym-1333908"></a>

## GetSubstrateVersion

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3479 · function

```
int32 GetSubstrateVersion()
```

AST · строки 3479–3479

```
3479 Возвращает 0
```

<a id="sym-1333909"></a>

## UMaterial::UserRequestsConvertMaterialToSubstrateMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3484 · function

```
bool UMaterial::UserRequestsConvertMaterialToSubstrateMaterial()
```

AST · строки 3484–3520

```
3486 Объявляет — bool bUpdated = false;
3487 Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
3488 Если (Substrate::IsSubstrateEnabled() && EditorOnly && !EditorOnly->FrontMaterial.IsConnected())
3490   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SubstrateConversion", "Substrate Conversion"));
3492   Вызывает GetTransientPackage()->Modify()
3493   Вызывает EditorOnly->Modify()
3494   Вызывает MaterialGraph->Modify()
3495   Вызывает Modify(true)
3497   Записывает в bUpdated значение ConvertMaterialToSubstrateMaterial(true /*bAllowEmptyMaterialUpdate*/, true /*bRequestedByUser*/)
3498   Если (bUpdated)
3500     Если (MaterialGraph)
3502       Вызывает MaterialGraph->RebuildGraph()
3505     Вызывает GetTransientPackage()->MarkPackageDirty()
3506     Вызывает EditorOnly->MarkPackageDirty()
3507     Вызывает MaterialGraph->MarkPackageDirty()
3508     Вызывает MarkPackageDirty()
3510     Вызывает UpdateCachedExpressionData()
3512     Вызывает PropagateDataToMaterialProxy()
3514     Вызывает PostEditChange()
3516     Вызывает ForceRecompileForRendering()
3519 Возвращает bUpdated
```

<a id="sym-1333910"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3522 · function

```
bool UMaterial::ConvertMaterialToSubstrateMaterial(bool bAllowEmptyMaterialUpdate,bool bRequestedByUser)
```

AST · строки 3522–4232

```
3540 Если (!Substrate::IsSubstrateEnabled())
3542   Возвращает false
3545 Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
3551 Если ((EditorOnly->SubstrateConversionVersion == GetSubstrateConversionVersion() || EditorOnly->SubstrateConversionVersion == GetSubstrateNoConversionVersion()) && EditorOnly->SubstrateVersion == GetSubstrateVersion() && !bRequestedByUser)
3553   Возвращает false
3555 Иначе
3555   Если (bRequestedByUser && EditorOnly->FrontMaterial.IsConnected())
3557     Вызывает RebuildShadingModelField()
3558     Возвращает false
3560   Иначе
3560     Если (Substrate::IsHiddenMaterialAssetConversionEnabled() && !bRequestedByUser)
3562       Вызывает RebuildShadingModelField()
3563       Возвращает false
3567 Объявляет — int32 CurrentNodePosX = EditorX;
3568 Объявляет — int32 ConstantNodePosX = EditorX;
3569 Объявляет — int32 ConstantNodePosY = EditorY;
3570 Объявляет — const int32 TranslationOffsetX = 350.0f;
3571 Объявляет — auto SetPosXAndMoveReferenceToTheRight = [&](UMaterialExpression* Node) { Node->MaterialExpressionEditorX = CurrentNodePosX; CurrentNodePosX += TranslationOffsetX; };
3576 Объявляет — auto ReplaceNodeAndMoveToTheRight = [&](UMaterialExpression* NodeToReplace, UMaterialExpression* NewNode) { NewNode->MaterialExpressionEditorX = NodeToReplace->MaterialExpressionEditorX; NewNode->MaterialExpressionEditorY = NodeToReplace->MaterialExpressionEditorY; NodeToReplace->MaterialExpressionEditorX = NewNode->MaterialExpressionEditorX + TranslationOffsetX; CurrentNodePosX = FMath::Max(NodeToReplace->MaterialExpressionEditorX + TranslationOffsetX, CurrentNodePosX); };
3583 Объявляет — auto BeginConstantNodeLayout = [&]() { // Leave some space for constants CurrentNodePosX += TranslationOffsetX; };
3588 Объявляет — auto LaydownConstant = [&](UMaterialExpression* Node) { // Position the constant on the constant column, each one on top of each other Node->MaterialExpressionEditorX = ConstantNodePosX; Node->MaterialExpressionEditorY = ConstantNodePosY; ConstantNodePosY += Node->IsA<UMaterialExpressionConstant>() ? 80 : 200; };
3597 Объявляет — auto ConnectionToIndexed = [](auto& OldNodeInput, UMaterialExpression* NewNode, uint32 NewInputIndex, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION) { if (OldNodeInput.IsConnected()) { NewNode->GetInput(NewInputIndex)->Connect(OldNodeInput.OutputIndex, OldNodeInput.Expression); if (OperationType == SUBSTRATE_MOVE_CONNECTION) { OldNodeInput.Expression = nullptr; } } };
3608 Объявляет — auto ConnectionTo = [](auto& OldNodeInput, FExpressionInput& NewNodeInput, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION) { if (OldNodeInput.IsConnected()) { NewNodeInput.Connect(OldNodeInput.OutputIndex, OldNodeInput.Expression); if (OperationType == SUBSTRATE_MOVE_CONNECTION) { OldNodeInput.Expression = nullptr; } } };
3619 Объявляет — auto ScalarMatInputConnectionToIndexed = [&](FScalarMaterialInput& OldNodeInput, UMaterialExpression* NewNode, uint32 NewInputIndex, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION) { FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property); if (OldNodeInput.IsConnected()) { ConnectionToIndexed(OldNodeInput, NewNode, NewInputIndex, OperationType); } else if (OldNodeInput.UseConstant && DefaultPinValue.X != OldNodeInput.Constant) { UMaterialExpressionConstant* ExpressionConstant = NewObject<UMaterialExpressionConstant>(this); ExpressionConstant->Material = this; EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant); ExpressionConstant->R = OldNodeInput.Constant; NewNode->GetInput(NewInputIndex)->Connect(0, ExpressionConstant); if (OperationType == SUBSTRATE_MOVE_CONNECTION) { OldNodeInput.Expression = nullptr; } LaydownConstant(ExpressionConstant); } };
3641 Объявляет — auto ScalarMatInputConnectionTo = [&](FScalarMaterialInput& OldNodeInput, FExpressionInput& NewNodeInput, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION) { FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property); if (OldNodeInput.IsConnected()) { ConnectionTo(OldNodeInput, NewNodeInput, OperationType); } else if (OldNodeInput.UseConstant && DefaultPinValue.X != OldNodeInput.Constant) { UMaterialExpressionConstant* ExpressionConstant = NewObject<UMaterialExpressionConstant>(this); ExpressionConstant->Material = this; EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant); ExpressionConstant->R = OldNodeInput.Constant; NewNodeInput.Connect(0, ExpressionConstant); if (OperationType == SUBSTRATE_MOVE_CONNECTION) { OldNodeInput.Expression = nullptr; } LaydownConstant(ExpressionConstant); } };
3663 Объявляет — auto ColorMatInputConnectionToIndexed = [&](FColorMaterialInput& OldNodeInput, UMaterialExpression* NewNode, uint32 NewInputIndex, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION) { FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property); FLinearColor DefaultPinLinearColor = FLinearColor(DefaultPinValue.X, DefaultPinValue.Y, DefaultPinValue.Z); FLinearColor CurrentPinLinearColor = OldNodeInput.Constant; if (OldNodeInput.IsConnected()) { ConnectionToIndexed(OldNodeInput, NewNode, NewInputIndex, OperationType); } else if (OldNodeInput.UseConstant && DefaultPinLinearColor != CurrentPinLinearColor) { UMaterialExpressionConstant3Vector* ExpressionConstant = NewObject<UMaterialExpressionConstant3Vector>(this); ExpressionConstant->Material = this; EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant); ExpressionConstant->Constant = CurrentPinLinearColor; NewNode->GetInput(NewInputIndex)->Connect(0, ExpressionConstant); if (OperationType == SUBSTRATE_MOVE_CONNECTION) { OldNodeInput.Expression = nullptr; } LaydownConstant(ExpressionConstant); } };
3687 Объявляет — auto ColorMatInputConnectionTo = [&](FColorMaterialInput& OldNodeInput, FExpressionInput& NewNodeInput, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION) { FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property); FLinearColor DefaultPinLinearColor = FLinearColor(DefaultPinValue.X, DefaultPinValue.Y, DefaultPinValue.Z); FLinearColor CurrentPinLinearColor = OldNodeInput.Constant; if (OldNodeInput.IsConnected()) { ConnectionTo(OldNodeInput, NewNodeInput, OperationType); } else if (OldNodeInput.UseConstant && DefaultPinLinearColor != CurrentPinLinearColor) { UMaterialExpressionConstant3Vector* ExpressionConstant = NewObject<UMaterialExpressionConstant3Vector>(this); ExpressionConstant->Material = this; EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant); ExpressionConstant->Constant = CurrentPinLinearColor; NewNodeInput.Connect(0, ExpressionConstant); if (OperationType == SUBSTRATE_MOVE_CONNECTION) { OldNodeInput.Expression = nullptr; } LaydownConstant(ExpressionConstant); } };
3711 Объявляет — auto Vector3MatInputConnectionToIndexed = [&](FVectorMaterialInput& OldNodeInput, UMaterialExpression* NewNode, uint32 NewInputIndex, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION) { FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property); FVector3f DefaultPinVec3f = FVector3f(DefaultPinValue.X, DefaultPinValue.Y, DefaultPinValue.Z); FVector3f CurrentPinVec3f = FVector3f(OldNodeInput.Constant.X, OldNodeInput.Constant.Y, OldNodeInput.Constant.Z); if (OldNodeInput.IsConnected()) { ConnectionToIndexed(OldNodeInput, NewNode, NewInputIndex, OperationType); } else if (OldNodeInput.UseConstant && DefaultPinVec3f != CurrentPinVec3f) { UMaterialExpressionConstant3Vector* ExpressionConstant = NewObject<UMaterialExpressionConstant3Vector>(this); ExpressionConstant->Material = this; EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant); ExpressionConstant->Constant = CurrentPinVec3f; NewNode->GetInput(NewInputIndex)->Connect(0, ExpressionConstant); if (OperationType == SUBSTRATE_MOVE_CONNECTION) { OldNodeInput.Expression = nullptr; } LaydownConstant(ExpressionConstant); } };
3735 Объявляет — auto Vector3MatInputConnectionTo = [&](FVectorMaterialInput& OldNodeInput, FExpressionInput& NewNodeInput, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION) { FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property); FVector3f DefaultPinVec3f = FVector3f(DefaultPinValue.X, DefaultPinValue.Y, DefaultPinValue.Z); FVector3f CurrentPinVec3f = FVector3f(OldNodeInput.Constant.X, OldNodeInput.Constant.Y, OldNodeInput.Constant.Z); if (OldNodeInput.IsConnected()) { ConnectionTo(OldNodeInput, NewNodeInput, OperationType); } else if (OldNodeInput.UseConstant && DefaultPinVec3f != CurrentPinVec3f) { UMaterialExpressionConstant3Vector* ExpressionConstant = NewObject<UMaterialExpressionConstant3Vector>(this); ExpressionConstant->Material = this; EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant); ExpressionConstant->Constant = CurrentPinVec3f; NewNodeInput.Connect(0, ExpressionConstant); if (OperationType == SUBSTRATE_MOVE_CONNECTION) { OldNodeInput.Expression = nullptr; } LaydownConstant(ExpressionConstant); } };
3760 Объявляет — bool bCustomNodesGathered = false;
3761 Объявляет — UMaterialExpressionThinTranslucentMaterialOutput* ThinTranslucentOutput = nullptr;
3762 Объявляет — UMaterialExpressionSingleLayerWaterMaterialOutput* SingleLayerWaterOutput = nullptr;
3763 Объявляет — UMaterialExpressionClearCoatNormalCustomOutput* ClearCoatBottomNormalOutput = nullptr;
3764 Объявляет — UMaterialExpressionTangentOutput* TangentOutput = nullptr;
3765 Объявляет — auto GatherCustomNodes = [&]() { if (!bCustomNodesGathered) { bCustomNodesGathered = true; TArray<class UMaterialExpressionCustomOutput*> CustomOutputExpressions; GetAllCustomOutputExpressions(CustomOutputExpressions); for (UMaterialExpressionCustomOutput* Expression : CustomOutputExpressions) { // Gather custom output for thin translucency if (ThinTranslucentOutput == nullptr && Cast<UMaterialExpressionThinTranslucentMaterialOutput>(Expression)) { ThinTranslucentOutput = Cast<UMaterialExpressionThinTranslucentMaterialOutput>(Expression); } // Gather custom output for single layer water if (SingleLayerWaterOutput == nullptr && Cast<UMaterialExpressionSingleLayerWaterMaterialOutput>(Expression)) { SingleLayerWaterOutput = Cast<UMaterialExpressionSingleLayerWaterMaterialOutput>(Expression); } // Gather custom output for clear coat if (ClearCoatBottomNormalOutput == nullptr && Cast<UMaterialExpressionClearCoatNormalCustomOutput>(Expression)) { ClearCoatBottomNormalOutput = Cast<UMaterialExpressionClearCoatNormalCustomOutput>(Expression); } // Gather custom output for tangent (unused atm) if (TangentOutput == nullptr && Cast<UMaterialExpressionTangentOutput>(Expression)) { TangentOutput = Cast<UMaterialExpressionTangentOutput>(Expression); } if (ThinTranslucentOutput && SingleLayerWaterOutput && ClearCoatBottomNormalOutput && TangentOutput) { break; } } } };
3806 Объявляет — bool bInvalidateShader = false;
3807 Объявляет — bool bEmptyShader = false;
3810 Если (Substrate::IsSubstrateEnabled() && (!Substrate::IsHiddenMaterialAssetConversionEnabled() || bRequestedByUser))
3812   Вызывает BeginConstantNodeLayout()
3815   Объявляет — const bool bHasShadingModelMixture = ShadingModels.CountShadingModels() > 1;
3816   Объявляет — const bool bRequireSubsurfacePasses = ShadingModels.HasShadingModel(MSM_SubsurfaceProfile) || ShadingModels.HasShadingModel(MSM_Subsurface) || ShadingModels.HasShadingModel(MSM_PreintegratedSkin) || ShadingModels.HasShadingModel(MSM_Eye);
3817   Объявляет — const bool bRequireNoSubsurfaceProfile = !bHasShadingModelMixture && (ShadingModel == MSM_Subsurface || ShadingModel == MSM_PreintegratedSkin);
3820   Объявляет — const bool bUpdateEmptyMaterial = bAllowEmptyMaterialUpdate && !bUseMaterialAttributes && !EditorOnly->FrontMaterial.IsConnected() && GetExpressions().IsEmpty();
3822   Объявляет — bool bRelinkCustomOutputNodes = false;
3823   Объявляет — UMaterialExpressionSubstrateShadingModels* ConvertNode = nullptr;
3826   Объявляет — const bool bHasAnySubstrateNodes = HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionSubstrateBSDF>();
3827   Если (bUseMaterialAttributes && EditorOnly->MaterialAttributes.Expression && !EditorOnly->FrontMaterial.IsConnected() && !EditorOnly->MaterialAttributes.Expression->IsResultSubstrateMaterial(EditorOnly->MaterialAttributes.OutputIndex) && !bHasAnySubstrateNodes)
3829     Объявляет — UMaterialExpressionSubstrateConvertMaterialAttributes* ConvertAttributeNode = NewObject<UMaterialExpressionSubstrateConvertMaterialAttributes>(this);
3830     Вызывает EditorOnly->ExpressionCollection.AddExpression(ConvertAttributeNode)
3831     Записывает в ConvertAttributeNode->Material значение this
3832     Вызывает SetPosXAndMoveReferenceToTheRight(ConvertAttributeNode)
3833     Записывает в ConvertAttributeNode->SubsurfaceProfile значение bRequireNoSubsurfaceProfile ? nullptr : SubsurfaceProfile
3839     Вызывает ConnectionTo(EditorOnly->MaterialAttributes, ConvertAttributeNode->MaterialAttributes, SUBSTRATE_COPY_CONNECTION)
3843     Вызывает check(ConvertAttributeNode)
3844     Вызывает GatherCustomNodes()
3846     Если (SingleLayerWaterOutput)
3848       Вызывает ConnectionTo(SingleLayerWaterOutput->ScatteringCoefficients, ConvertAttributeNode->WaterScatteringCoefficients)
3849       Вызывает ConnectionTo(SingleLayerWaterOutput->AbsorptionCoefficients, ConvertAttributeNode->WaterAbsorptionCoefficients)
3850       Вызывает ConnectionTo(SingleLayerWaterOutput->PhaseG, ConvertAttributeNode->WaterPhaseG)
3851       Вызывает ConnectionTo(SingleLayerWaterOutput->ColorScaleBehindWater, ConvertAttributeNode->ColorScaleBehindWater)
3856     Объявляет — const bool bRequireCustomTangent = ShadingModels.HasShadingModel(MSM_Eye) && TangentOutput;
3857     Если (bRequireCustomTangent)
3859       Объявляет — const FGuid MaterialAttributeGuid = FMaterialAttributeDefinitionMap::GetID(MP_MaterialAttributes);
3860       Объявляет — const FGuid CustomEyeTangentGuid = FMaterialAttributeDefinitionMap::GetCustomAttributeID(TEXT("CustomEyeTangent"));
3862       Объявляет — UMaterialExpressionSetMaterialAttributes* SetAttributesNode = NewObject<UMaterialExpressionSetMaterialAttributes>(this);
3863       Вызывает EditorOnly->ExpressionCollection.AddExpression(SetAttributesNode)
3864       Записывает в SetAttributesNode->Material значение this
3865       Вызывает SetAttributesNode->Inputs[0].Connect(0, EditorOnly->MaterialAttributes.Expression)
3866       Вызывает SetAttributesNode->AttributeSetTypes.Add(CustomEyeTangentGuid)
3867       Вызывает SetAttributesNode->Inputs.Add(TangentOutput->Input)
3870       Вызывает ConvertAttributeNode->MaterialAttributes.Connect(0, SetAttributesNode)
3873       Вызывает EditorOnly->MaterialAttributes.Connect(0, SetAttributesNode)
3877     Вызывает EditorOnly->FrontMaterial.Connect(0, ConvertAttributeNode)
3882     Если (ShadingModel == MSM_FromMaterialExpression)
3884       Записывает в ConvertAttributeNode->ShadingModelOverride значение MSM_FromMaterialExpression
3886     Иначе
3889       Вызывает check(ShadingModels.CountShadingModels() == 1)
3890       Записывает в ConvertAttributeNode->ShadingModelOverride значение ShadingModel
3893       Если (ShadingModel == MSM_TwoSidedFoliage)
3895         Записывает в bIsThinSurface значение true
3899     Если (MaterialDomain == MD_DeferredDecal)
3905       Объявляет — UMaterialExpressionSubstrateConvertToDecal* ConvertToDecalNode = NewObject<UMaterialExpressionSubstrateConvertToDecal>(this);
3906       Вызывает EditorOnly->ExpressionCollection.AddExpression(ConvertToDecalNode)
3907       Записывает в ConvertAttributeNode->Material значение this
3908       Вызывает ReplaceNodeAndMoveToTheRight(ConvertAttributeNode, ConvertToDecalNode)
3909       Вызывает ConvertToDecalNode->DecalMaterial.Connect(0, ConvertAttributeNode)
3911       Вызывает EditorOnly->FrontMaterial.Connect(0, ConvertToDecalNode)
3914     Записывает в BlendMode значение ConvertLegacyBlendMode(BlendMode, ShadingModels)
3915     Записывает в RefractionCoverageMode значение RCM_CoverageIgnored
3916     Записывает в bInvalidateShader значение true
3918   Иначе
3918     Если (bUpdateEmptyMaterial)
3921       Объявляет — UMaterialFunction* DefaultMF = LoadObject<UMaterialFunction>(nullptr, TEXT("/Engine/Functions/Substrate/SMF_UE4Legacy.SMF_UE4Legacy"));
3922       Если (DefaultMF)
3924         Вызывает DefaultMF->UpdateFromFunctionResource()
3925         Вызывает DefaultMF->PostEditChange()
3926         Вызывает DefaultMF->ConditionalPostLoad()
3928         Объявляет — UMaterialExpressionMaterialFunctionCall* MFCallNode = NewObject<UMaterialExpressionMaterialFunctionCall>(this);
3929         Если (MFCallNode->SetMaterialFunction(DefaultMF))
3932           Вызывает EditorOnly->ExpressionCollection.AddExpression(MFCallNode)
3934           Вызывает SetPosXAndMoveReferenceToTheRight(MFCallNode)
3935           Вызывает EditorOnly->FrontMaterial.Connect(0, MFCallNode)
3937           Вызывает MFCallNode->UpdateFromFunctionResource()
3938           Вызывает MFCallNode->PostEditChange()
3939           Вызывает MFCallNode->ConditionalPostLoad()
3941           Вызывает ColorMatInputConnectionToIndexed(EditorOnly->BaseColor, MFCallNode, 0, MP_BaseColor)
3942           Вызывает ScalarMatInputConnectionToIndexed(EditorOnly->Metallic, MFCallNode, 1, MP_Metallic)
3943           Вызывает ScalarMatInputConnectionToIndexed(EditorOnly->Specular, MFCallNode, 2, MP_Specular)
3944           Вызывает ScalarMatInputConnectionToIndexed(EditorOnly->Roughness, MFCallNode, 3, MP_Roughness)
3945           Вызывает Vector3MatInputConnectionToIndexed(EditorOnly->Normal, MFCallNode, 4, MP_Normal)
3946           Вызывает ColorMatInputConnectionToIndexed(EditorOnly->EmissiveColor, MFCallNode, 5, MP_EmissiveColor)
3947           Вызывает ScalarMatInputConnectionToIndexed(EditorOnly->Opacity, MFCallNode, 6, MP_Opacity)
3950       Иначе
3953         Объявляет — UMaterialExpressionSubstrateSlabBSDF* SlabNode = NewObject<UMaterialExpressionSubstrateSlabBSDF>(this);
3954         Вызывает EditorOnly->ExpressionCollection.AddExpression(SlabNode)
3955         Записывает в SlabNode->Material значение this
3956         Вызывает SetPosXAndMoveReferenceToTheRight(SlabNode)
3957         Вызывает EditorOnly->FrontMaterial.Connect(0, SlabNode)
3959       Записывает в bRelinkCustomOutputNodes значение false
3960       Записывает в bInvalidateShader значение true
3961       Записывает в bEmptyShader значение true
3963     Иначе
3963       Если (!bUseMaterialAttributes && !EditorOnly->FrontMaterial.IsConnected() && !bHasAnySubstrateNodes)
3965         Если (MaterialDomain == MD_Surface)
3967           Записывает в ConvertNode значение NewObject<UMaterialExpressionSubstrateShadingModels>(this)
3968           Вызывает EditorOnly->ExpressionCollection.AddExpression(ConvertNode)
3969           Записывает в ConvertNode->Material значение this
3970           Вызывает SetPosXAndMoveReferenceToTheRight(ConvertNode)
3971           Записывает в ConvertNode->SubsurfaceProfile значение bRequireNoSubsurfaceProfile ? nullptr : SubsurfaceProfile
3972           Вызывает ColorMatInputConnectionTo(EditorOnly->BaseColor, ConvertNode->BaseColor, MP_BaseColor)
3973           Вызывает ScalarMatInputConnectionTo(EditorOnly->Metallic, ConvertNode->Metallic, MP_Metallic)
3974           Вызывает ScalarMatInputConnectionTo(EditorOnly->Specular, ConvertNode->Specular, MP_Specular)
3975           Вызывает ScalarMatInputConnectionTo(EditorOnly->Roughness, ConvertNode->Roughness, MP_Roughness)
3976           Вызывает ScalarMatInputConnectionTo(EditorOnly->Anisotropy, ConvertNode->Anisotropy, MP_Anisotropy)
3977           Вызывает ColorMatInputConnectionTo(EditorOnly->EmissiveColor, ConvertNode->EmissiveColor, MP_EmissiveColor)
3978           Вызывает Vector3MatInputConnectionTo(EditorOnly->Normal, ConvertNode->Normal, MP_Normal, SUBSTRATE_COPY_CONNECTION)
3979           Вызывает Vector3MatInputConnectionTo(EditorOnly->Tangent, ConvertNode->Tangent, MP_Tangent)
3980           Вызывает ColorMatInputConnectionTo(EditorOnly->SubsurfaceColor, ConvertNode->SubSurfaceColor, MP_SubsurfaceColor)
3981           Вызывает ScalarMatInputConnectionTo(EditorOnly->ClearCoat, ConvertNode->ClearCoat, MP_CustomData0)
3982           Вызывает ScalarMatInputConnectionTo(EditorOnly->ClearCoatRoughness, ConvertNode->ClearCoatRoughness,MP_CustomData1)
3983           Вызывает ScalarMatInputConnectionTo(EditorOnly->Opacity, ConvertNode->Opacity, MP_Opacity, SUBSTRATE_COPY_CONNECTION)
3984           Записывает в bRelinkCustomOutputNodes значение true
3989           Если (ShadingModel == MSM_FromMaterialExpression)
3991             Если (!EditorOnly->ShadingModelFromMaterialExpression.IsConnected())
3993               Записывает в ConvertNode->ShadingModelOverride значение MSM_DefaultLit
3995             Иначе
3999               Вызывает ConvertNode->ShadingModel.Connect(EditorOnly->ShadingModelFromMaterialExpression.OutputIndex, EditorOnly->ShadingModelFromMaterialExpression.Expression)
4003             Вызывает GatherCustomNodes()
4004             Если (SingleLayerWaterOutput)
4006               Вызывает ShadingModels.AddShadingModel(MSM_SingleLayerWater)
4009             Вызывает check(ShadingModels.CountShadingModels() >= 1)
4011           Иначе
4013             Записывает в ConvertNode->ShadingModelOverride значение ShadingModel
4014             Вызывает check(ShadingModels.CountShadingModels() == 1)
4016             Если (ShadingModel == MSM_TwoSidedFoliage)
4018               Записывает в bIsThinSurface значение true
4022           Вызывает EditorOnly->FrontMaterial.Connect(0, ConvertNode)
4024           Записывает в bInvalidateShader значение true
4026         Иначе
4026           Если (MaterialDomain == MD_Volume)
4028             Объявляет — UMaterialExpressionSubstrateVolumetricFogCloudBSDF* VolBSDF = NewObject<UMaterialExpressionSubstrateVolumetricFogCloudBSDF>(this);
4029             Вызывает EditorOnly->ExpressionCollection.AddExpression(VolBSDF)
4030             Записывает в VolBSDF->Material значение this
4031             Вызывает SetPosXAndMoveReferenceToTheRight(VolBSDF)
4032             Вызывает ColorMatInputConnectionTo(EditorOnly->BaseColor, VolBSDF->Albedo, MP_BaseColor)
4033             Вызывает ColorMatInputConnectionTo(EditorOnly->SubsurfaceColor, VolBSDF->Extinction, MP_SubsurfaceColor)
4034             Вызывает ColorMatInputConnectionTo(EditorOnly->EmissiveColor, VolBSDF->EmissiveColor, MP_EmissiveColor)
4035             Вызывает ScalarMatInputConnectionTo(EditorOnly->AmbientOcclusion,VolBSDF->AmbientOcclusion, MP_AmbientOcclusion)
4037             Записывает в VolBSDF->bEmissiveOnly значение ShadingModel == MSM_Unlit
4040             Вызывает EditorOnly->FrontMaterial.Connect(0, VolBSDF)
4041             Записывает в bInvalidateShader значение true
4043           Иначе
4043             Если (MaterialDomain == MD_LightFunction)
4046               Записывает в ShadingModel значение MSM_Unlit
4047               Вызывает ShadingModels.ClearShadingModels()
4048               Вызывает ShadingModels.AddShadingModel(MSM_Unlit)
4051               Объявляет — UMaterialExpressionSubstrateLightFunction* LightFunctionNode = NewObject<UMaterialExpressionSubstrateLightFunction>(this);
4052               Вызывает EditorOnly->ExpressionCollection.AddExpression(LightFunctionNode)
4053               Записывает в LightFunctionNode->Material значение this
4054               Вызывает SetPosXAndMoveReferenceToTheRight(LightFunctionNode)
4055               Вызывает ColorMatInputConnectionTo(EditorOnly->EmissiveColor, LightFunctionNode->Color, MP_EmissiveColor)
4057               Вызывает EditorOnly->FrontMaterial.Connect(0, LightFunctionNode)
4058               Записывает в bInvalidateShader значение true
4060             Иначе
4060               Если (MaterialDomain == MD_PostProcess)
4063                 Записывает в ShadingModel значение MSM_Unlit
4064                 Вызывает ShadingModels.ClearShadingModels()
4065                 Вызывает ShadingModels.AddShadingModel(MSM_Unlit)
4067                 Если (MaterialDomain == MD_PostProcess && !IsPostProcessMaterialOutputingAlpha())
4069                   Записывает в BlendMode значение BLEND_Opaque
4072                 Объявляет — UMaterialExpressionSubstratePostProcess* PostProcNode = NewObject<UMaterialExpressionSubstratePostProcess>(this);
4073                 Вызывает EditorOnly->ExpressionCollection.AddExpression(PostProcNode)
4074                 Записывает в PostProcNode->Material значение this
4075                 Вызывает SetPosXAndMoveReferenceToTheRight(PostProcNode)
4077                 Вызывает ColorMatInputConnectionTo(EditorOnly->EmissiveColor, PostProcNode->Color, MP_EmissiveColor)
4078                 Вызывает ScalarMatInputConnectionTo(EditorOnly->Opacity, PostProcNode->Opacity, MP_Opacity, SUBSTRATE_COPY_CONNECTION)
4080                 Вызывает EditorOnly->FrontMaterial.Connect(0, PostProcNode)
4081                 Записывает в bInvalidateShader значение true
4083               Иначе
4083                 Если (MaterialDomain == MD_DeferredDecal)
4086                   Записывает в ShadingModel значение MSM_DefaultLit
4087                   Вызывает ShadingModels.ClearShadingModels()
4088                   Вызывает ShadingModels.AddShadingModel(MSM_DefaultLit)
4090                   Записывает в ConvertNode значение NewObject<UMaterialExpressionSubstrateShadingModels>(this)
4091                   Вызывает EditorOnly->ExpressionCollection.AddExpression(ConvertNode)
4092                   Записывает в ConvertNode->Material значение this
4093                   Вызывает SetPosXAndMoveReferenceToTheRight(ConvertNode)
4094                   Вызывает ColorMatInputConnectionTo(EditorOnly->BaseColor, ConvertNode->BaseColor, MP_BaseColor)
4095                   Вызывает ScalarMatInputConnectionTo(EditorOnly->Metallic, ConvertNode->Metallic, MP_Metallic)
4096                   Вызывает ScalarMatInputConnectionTo(EditorOnly->Specular, ConvertNode->Specular, MP_Specular)
4097                   Вызывает ScalarMatInputConnectionTo(EditorOnly->Roughness, ConvertNode->Roughness, MP_Roughness)
4098                   Вызывает ScalarMatInputConnectionTo(EditorOnly->Anisotropy, ConvertNode->Anisotropy, MP_Anisotropy)
4099                   Вызывает ColorMatInputConnectionTo(EditorOnly->EmissiveColor, ConvertNode->EmissiveColor, MP_EmissiveColor)
4100                   Вызывает Vector3MatInputConnectionTo(EditorOnly->Normal, ConvertNode->Normal, MP_Normal, SUBSTRATE_COPY_CONNECTION)
4101                   Вызывает Vector3MatInputConnectionTo(EditorOnly->Tangent, ConvertNode->Tangent, MP_Tangent)
4102                   Вызывает ColorMatInputConnectionTo(EditorOnly->SubsurfaceColor, ConvertNode->SubSurfaceColor, MP_SubsurfaceColor)
4103                   Вызывает ScalarMatInputConnectionTo(EditorOnly->ClearCoat, ConvertNode->ClearCoat, MP_CustomData0)
4104                   Вызывает ScalarMatInputConnectionTo(EditorOnly->ClearCoatRoughness, ConvertNode->ClearCoatRoughness,MP_CustomData1)
4105                   Вызывает ScalarMatInputConnectionTo(EditorOnly->Opacity, ConvertNode->Opacity, MP_Opacity, SUBSTRATE_COPY_CONNECTION)
4108                   Записывает в ConvertNode->ShadingModelOverride значение ShadingModel
4109                   Вызывает check(ShadingModels.CountShadingModels() == 1)
4112                   Объявляет — UMaterialExpressionSubstrateConvertToDecal* ConvertToDecalNode= NewObject<UMaterialExpressionSubstrateConvertToDecal>(this);
4113                   Вызывает EditorOnly->ExpressionCollection.AddExpression(ConvertToDecalNode)
4114                   Записывает в ConvertToDecalNode->Material значение this
4115                   Вызывает ReplaceNodeAndMoveToTheRight(ConvertToDecalNode, ConvertNode)
4116                   Вызывает ConvertToDecalNode->DecalMaterial.Connect(0, ConvertNode)
4118                   Вызывает EditorOnly->FrontMaterial.Connect(0, ConvertToDecalNode)
4119                   Записывает в bInvalidateShader значение true
4121                 Иначе
4121                   Если (MaterialDomain == MD_UI)
4124                     Записывает в ShadingModel значение MSM_Unlit
4125                     Вызывает ShadingModels.ClearShadingModels()
4126                     Вызывает ShadingModels.AddShadingModel(MSM_Unlit)
4128                     Объявляет — UMaterialExpressionSubstrateUI* UINode = NewObject<UMaterialExpressionSubstrateUI>(this);
4129                     Вызывает EditorOnly->ExpressionCollection.AddExpression(UINode)
4130                     Записывает в UINode->Material значение this
4131                     Вызывает SetPosXAndMoveReferenceToTheRight(UINode)
4132                     Вызывает ColorMatInputConnectionTo(EditorOnly->EmissiveColor,UINode->Color, MP_EmissiveColor)
4133                     Вызывает ScalarMatInputConnectionTo(EditorOnly->Opacity, UINode->Opacity,MP_Opacity, SUBSTRATE_COPY_CONNECTION)
4135                     Вызывает EditorOnly->FrontMaterial.Connect(0, UINode)
4136                     Записывает в bInvalidateShader значение true
4139         Записывает в BlendMode значение ConvertLegacyBlendMode(BlendMode, ShadingModels)
4140         Записывает в RefractionCoverageMode значение RCM_CoverageIgnored
4144   Если (bRelinkCustomOutputNodes)
4146     Вызывает check(ConvertNode)
4147     Вызывает GatherCustomNodes()
4149     Если (ThinTranslucentOutput)
4151       Объявляет — FExpressionInput* TransmittanceColorInput = &ThinTranslucentOutput->TransmittanceColor;
4152       Объявляет — FExpressionInput* ThinTranslucentSurfaceCoverageInput = &ThinTranslucentOutput->SurfaceCoverage;
4153       Если (TransmittanceColorInput && TransmittanceColorInput->IsConnected())
4155         Вызывает ConvertNode->TransmittanceColor.Connect(TransmittanceColorInput->OutputIndex, TransmittanceColorInput->Expression)
4157       Если (ThinTranslucentSurfaceCoverageInput && ThinTranslucentSurfaceCoverageInput->IsConnected())
4159         Вызывает ConvertNode->ThinTranslucentSurfaceCoverage.Connect(ThinTranslucentSurfaceCoverageInput->OutputIndex, ThinTranslucentSurfaceCoverageInput->Expression)
4162     Если (SingleLayerWaterOutput)
4164       Вызывает ConnectionTo(SingleLayerWaterOutput->ScatteringCoefficients, ConvertNode->WaterScatteringCoefficients)
4165       Вызывает ConnectionTo(SingleLayerWaterOutput->AbsorptionCoefficients, ConvertNode->WaterAbsorptionCoefficients)
4166       Вызывает ConnectionTo(SingleLayerWaterOutput->PhaseG, ConvertNode->WaterPhaseG)
4167       Вызывает ConnectionTo(SingleLayerWaterOutput->ColorScaleBehindWater, ConvertNode->ColorScaleBehindWater)
4169     Если (ClearCoatBottomNormalOutput)
4171       Вызывает ConnectionTo(ClearCoatBottomNormalOutput->Input, ConvertNode->ClearCoatNormal, SUBSTRATE_COPY_CONNECTION)
4173     Если (TangentOutput)
4175       Вызывает ConnectionTo(TangentOutput->Input, ConvertNode->Tangent, SUBSTRATE_COPY_CONNECTION)
4181 Если (EditorOnly->SubstrateVersion < 0)
4189 Если (bInvalidateShader)
4193   Объявляет — static FGuid LegacyToSubstrateConversionGuid(TEXT("0DAD35FE-21AE-4274-8B41-6C9D47285D8A"));
4194   Вызывает ReleaseResourcesAndMutateDDCKey(LegacyToSubstrateConversionGuid)
4198 Вызывает RebuildShadingModelField()
4200 Если (bInvalidateShader)
4203   Записывает в EditorX значение CurrentNodePosX
4206   Вызывает UpdateCachedExpressionData()
4210 Если (bInvalidateShader)
4213   Записывает в EditorOnly->SubstrateVersion значение GetSubstrateVersion()
4216   Объявляет — const bool bIsUpToDate = EditorOnly->SubstrateConversionVersion == GetSubstrateNoConversionVersion() || EditorOnly->SubstrateConversionVersion == GetSubstrateConversionVersion();
4217   Если (!bIsUpToDate)
4219     Если (bEmptyShader)
4221       Записывает в EditorOnly->SubstrateConversionVersion значение GetSubstrateNoConversionVersion()
4223     Иначе
4225       Записывает в EditorOnly->SubstrateConversionVersion значение GetSubstrateConversionVersion()
4226       Записывает в EditorOnly->bIsSubsutrateAutoConvertedAndNotSaved значение true
4231 Возвращает bInvalidateShader
```

<a id="sym-1333911"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580602

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3572 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580602(UMaterialExpression* Node)
```

Лямбда AST · строки 3572–3575

```
3571 Захват лямбды — [&]
3573 Записывает в Node->MaterialExpressionEditorX значение CurrentNodePosX
3574 Обновляет CurrentNodePosX операцией += с TranslationOffsetX
```

<a id="sym-1333912"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580702

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3577 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580702(UMaterialExpression* NodeToReplace, UMaterialExpression* NewNode)
```

Лямбда AST · строки 3577–3582

```
3576 Захват лямбды — [&]
3578 Записывает в NewNode->MaterialExpressionEditorX значение NodeToReplace->MaterialExpressionEditorX
3579 Записывает в NewNode->MaterialExpressionEditorY значение NodeToReplace->MaterialExpressionEditorY
3580 Записывает в NodeToReplace->MaterialExpressionEditorX значение NewNode->MaterialExpressionEditorX + TranslationOffsetX
3581 Записывает в CurrentNodePosX значение FMath::Max(NodeToReplace->MaterialExpressionEditorX + TranslationOffsetX, CurrentNodePosX)
```

<a id="sym-1333913"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580802

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3584 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580802()
```

Лямбда AST · строки 3584–3587

```
3583 Захват лямбды — [&]
3586 Обновляет CurrentNodePosX операцией += с TranslationOffsetX
```

<a id="sym-1333914"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580902

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3589 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580902(UMaterialExpression* Node)
```

Лямбда AST · строки 3589–3594

```
3588 Захват лямбды — [&]
3591 Записывает в Node->MaterialExpressionEditorX значение ConstantNodePosX
3592 Записывает в Node->MaterialExpressionEditorY значение ConstantNodePosY
3593 Обновляет ConstantNodePosY операцией += с Node->IsA<UMaterialExpressionConstant>() ? 80 : 200
```

<a id="sym-1333915"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580a02

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3598 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580a02(auto& OldNodeInput, UMaterialExpression* NewNode, uint32 NewInputIndex, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION)
```

Лямбда AST · строки 3598–3607

```
3597 Захват лямбды — []
3599 Если (OldNodeInput.IsConnected())
3601   Вызывает NewNode->GetInput(NewInputIndex)->Connect(OldNodeInput.OutputIndex, OldNodeInput.Expression)
3602   Если (OperationType == SUBSTRATE_MOVE_CONNECTION)
3604     Записывает в OldNodeInput.Expression значение nullptr
```

<a id="sym-1333916"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580b02

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3609 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580b02(auto& OldNodeInput, FExpressionInput& NewNodeInput, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION)
```

Лямбда AST · строки 3609–3618

```
3608 Захват лямбды — []
3610 Если (OldNodeInput.IsConnected())
3612   Вызывает NewNodeInput.Connect(OldNodeInput.OutputIndex, OldNodeInput.Expression)
3613   Если (OperationType == SUBSTRATE_MOVE_CONNECTION)
3615     Записывает в OldNodeInput.Expression значение nullptr
```

<a id="sym-1333917"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580c02

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3620 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580c02(FScalarMaterialInput& OldNodeInput, UMaterialExpression* NewNode, uint32 NewInputIndex, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION)
```

Лямбда AST · строки 3620–3640

```
3619 Захват лямбды — [&]
3621 Объявляет — FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property);
3623 Если (OldNodeInput.IsConnected())
3625   Вызывает ConnectionToIndexed(OldNodeInput, NewNode, NewInputIndex, OperationType)
3627 Иначе
3627   Если (OldNodeInput.UseConstant && DefaultPinValue.X != OldNodeInput.Constant)
3629     Объявляет — UMaterialExpressionConstant* ExpressionConstant = NewObject<UMaterialExpressionConstant>(this);
3630     Записывает в ExpressionConstant->Material значение this
3631     Вызывает EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant)
3632     Записывает в ExpressionConstant->R значение OldNodeInput.Constant
3633     Вызывает NewNode->GetInput(NewInputIndex)->Connect(0, ExpressionConstant)
3634     Если (OperationType == SUBSTRATE_MOVE_CONNECTION)
3636       Записывает в OldNodeInput.Expression значение nullptr
3638     Вызывает LaydownConstant(ExpressionConstant)
```

<a id="sym-1333918"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580d02

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3642 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580d02(FScalarMaterialInput& OldNodeInput, FExpressionInput& NewNodeInput, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION)
```

Лямбда AST · строки 3642–3662

```
3641 Захват лямбды — [&]
3643 Объявляет — FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property);
3645 Если (OldNodeInput.IsConnected())
3647   Вызывает ConnectionTo(OldNodeInput, NewNodeInput, OperationType)
3649 Иначе
3649   Если (OldNodeInput.UseConstant && DefaultPinValue.X != OldNodeInput.Constant)
3651     Объявляет — UMaterialExpressionConstant* ExpressionConstant = NewObject<UMaterialExpressionConstant>(this);
3652     Записывает в ExpressionConstant->Material значение this
3653     Вызывает EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant)
3654     Записывает в ExpressionConstant->R значение OldNodeInput.Constant
3655     Вызывает NewNodeInput.Connect(0, ExpressionConstant)
3656     Если (OperationType == SUBSTRATE_MOVE_CONNECTION)
3658       Записывает в OldNodeInput.Expression значение nullptr
3660     Вызывает LaydownConstant(ExpressionConstant)
```

<a id="sym-1333919"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580e02

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3664 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580e02(FColorMaterialInput& OldNodeInput, UMaterialExpression* NewNode, uint32 NewInputIndex, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION)
```

Лямбда AST · строки 3664–3686

```
3663 Захват лямбды — [&]
3665 Объявляет — FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property);
3666 Объявляет — FLinearColor DefaultPinLinearColor = FLinearColor(DefaultPinValue.X, DefaultPinValue.Y, DefaultPinValue.Z);
3667 Объявляет — FLinearColor CurrentPinLinearColor = OldNodeInput.Constant;
3669 Если (OldNodeInput.IsConnected())
3671   Вызывает ConnectionToIndexed(OldNodeInput, NewNode, NewInputIndex, OperationType)
3673 Иначе
3673   Если (OldNodeInput.UseConstant && DefaultPinLinearColor != CurrentPinLinearColor)
3675     Объявляет — UMaterialExpressionConstant3Vector* ExpressionConstant = NewObject<UMaterialExpressionConstant3Vector>(this);
3676     Записывает в ExpressionConstant->Material значение this
3677     Вызывает EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant)
3678     Записывает в ExpressionConstant->Constant значение CurrentPinLinearColor
3679     Вызывает NewNode->GetInput(NewInputIndex)->Connect(0, ExpressionConstant)
3680     Если (OperationType == SUBSTRATE_MOVE_CONNECTION)
3682       Записывает в OldNodeInput.Expression значение nullptr
3684     Вызывает LaydownConstant(ExpressionConstant)
```

<a id="sym-1333920"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580f02

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3688 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60580f02(FColorMaterialInput& OldNodeInput, FExpressionInput& NewNodeInput, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION)
```

Лямбда AST · строки 3688–3710

```
3687 Захват лямбды — [&]
3689 Объявляет — FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property);
3690 Объявляет — FLinearColor DefaultPinLinearColor = FLinearColor(DefaultPinValue.X, DefaultPinValue.Y, DefaultPinValue.Z);
3691 Объявляет — FLinearColor CurrentPinLinearColor = OldNodeInput.Constant;
3693 Если (OldNodeInput.IsConnected())
3695   Вызывает ConnectionTo(OldNodeInput, NewNodeInput, OperationType)
3697 Иначе
3697   Если (OldNodeInput.UseConstant && DefaultPinLinearColor != CurrentPinLinearColor)
3699     Объявляет — UMaterialExpressionConstant3Vector* ExpressionConstant = NewObject<UMaterialExpressionConstant3Vector>(this);
3700     Записывает в ExpressionConstant->Material значение this
3701     Вызывает EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant)
3702     Записывает в ExpressionConstant->Constant значение CurrentPinLinearColor
3703     Вызывает NewNodeInput.Connect(0, ExpressionConstant)
3704     Если (OperationType == SUBSTRATE_MOVE_CONNECTION)
3706       Записывает в OldNodeInput.Expression значение nullptr
3708     Вызывает LaydownConstant(ExpressionConstant)
```

<a id="sym-1333921"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60581002

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3712 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60581002(FVectorMaterialInput& OldNodeInput, UMaterialExpression* NewNode, uint32 NewInputIndex, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION)
```

Лямбда AST · строки 3712–3734

```
3711 Захват лямбды — [&]
3713 Объявляет — FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property);
3714 Объявляет — FVector3f DefaultPinVec3f = FVector3f(DefaultPinValue.X, DefaultPinValue.Y, DefaultPinValue.Z);
3715 Объявляет — FVector3f CurrentPinVec3f = FVector3f(OldNodeInput.Constant.X, OldNodeInput.Constant.Y, OldNodeInput.Constant.Z);
3717 Если (OldNodeInput.IsConnected())
3719   Вызывает ConnectionToIndexed(OldNodeInput, NewNode, NewInputIndex, OperationType)
3721 Иначе
3721   Если (OldNodeInput.UseConstant && DefaultPinVec3f != CurrentPinVec3f)
3723     Объявляет — UMaterialExpressionConstant3Vector* ExpressionConstant = NewObject<UMaterialExpressionConstant3Vector>(this);
3724     Записывает в ExpressionConstant->Material значение this
3725     Вызывает EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant)
3726     Записывает в ExpressionConstant->Constant значение CurrentPinVec3f
3727     Вызывает NewNode->GetInput(NewInputIndex)->Connect(0, ExpressionConstant)
3728     Если (OperationType == SUBSTRATE_MOVE_CONNECTION)
3730       Записывает в OldNodeInput.Expression значение nullptr
3732     Вызывает LaydownConstant(ExpressionConstant)
```

<a id="sym-1333922"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60581102

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3736 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60581102(FVectorMaterialInput& OldNodeInput, FExpressionInput& NewNodeInput, EMaterialProperty Property, uint32 OperationType = SUBSTRATE_MOVE_CONNECTION)
```

Лямбда AST · строки 3736–3758

```
3735 Захват лямбды — [&]
3737 Объявляет — FVector4f DefaultPinValue = FMaterialAttributeDefinitionMap::GetDefaultValue(Property);
3738 Объявляет — FVector3f DefaultPinVec3f = FVector3f(DefaultPinValue.X, DefaultPinValue.Y, DefaultPinValue.Z);
3739 Объявляет — FVector3f CurrentPinVec3f = FVector3f(OldNodeInput.Constant.X, OldNodeInput.Constant.Y, OldNodeInput.Constant.Z);
3741 Если (OldNodeInput.IsConnected())
3743   Вызывает ConnectionTo(OldNodeInput, NewNodeInput, OperationType)
3745 Иначе
3745   Если (OldNodeInput.UseConstant && DefaultPinVec3f != CurrentPinVec3f)
3747     Объявляет — UMaterialExpressionConstant3Vector* ExpressionConstant = NewObject<UMaterialExpressionConstant3Vector>(this);
3748     Записывает в ExpressionConstant->Material значение this
3749     Вызывает EditorOnly->ExpressionCollection.AddExpression(ExpressionConstant)
3750     Записывает в ExpressionConstant->Constant значение CurrentPinVec3f
3751     Вызывает NewNodeInput.Connect(0, ExpressionConstant)
3752     Если (OperationType == SUBSTRATE_MOVE_CONNECTION)
3754       Записывает в OldNodeInput.Expression значение nullptr
3756     Вызывает LaydownConstant(ExpressionConstant)
```

<a id="sym-1333923"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60581202

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 3766 · function

```
UMaterial::ConvertMaterialToSubstrateMaterial::__anon2a9f60581202()
```

Лямбда AST · строки 3766–3804

```
3765 Захват лямбды — [&]
3767 Если (!bCustomNodesGathered)
3769   Записывает в bCustomNodesGathered значение true
3770   Объявляет — TArray<class UMaterialExpressionCustomOutput*> CustomOutputExpressions;
3771   Вызывает GetAllCustomOutputExpressions(CustomOutputExpressions)
3772   Перебор — for (UMaterialExpressionCustomOutput* Expression : CustomOutputExpressions)
3775     Если (ThinTranslucentOutput == nullptr && Cast<UMaterialExpressionThinTranslucentMaterialOutput>(Expression))
3777       Записывает в ThinTranslucentOutput значение Cast<UMaterialExpressionThinTranslucentMaterialOutput>(Expression)
3781     Если (SingleLayerWaterOutput == nullptr && Cast<UMaterialExpressionSingleLayerWaterMaterialOutput>(Expression))
3783       Записывает в SingleLayerWaterOutput значение Cast<UMaterialExpressionSingleLayerWaterMaterialOutput>(Expression)
3787     Если (ClearCoatBottomNormalOutput == nullptr && Cast<UMaterialExpressionClearCoatNormalCustomOutput>(Expression))
3789       Записывает в ClearCoatBottomNormalOutput значение Cast<UMaterialExpressionClearCoatNormalCustomOutput>(Expression)
3793     Если (TangentOutput == nullptr && Cast<UMaterialExpressionTangentOutput>(Expression))
3795       Записывает в TangentOutput значение Cast<UMaterialExpressionTangentOutput>(Expression)
3798     Если (ThinTranslucentOutput && SingleLayerWaterOutput && ClearCoatBottomNormalOutput && TangentOutput)
3800       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1333924"></a>

## ConvertSlabExpressionMaterialSubSurfaceType

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4234 · function

```
void ConvertSlabExpressionMaterialSubSurfaceType(TConstArrayView<TObjectPtr<UMaterialExpression>> InExpressions,EBlendMode InBlendMode,bool bInIsThinSurface)
```

AST с фрагментами · строки 4234–4267

```
4236 Перебор — for (UMaterialExpression* Expression : InExpressions)
4238   Если (UMaterialExpressionSubstrateSlabBSDF* SlabExpression = Cast<UMaterialExpressionSubstrateSlabBSDF>(Expression))
4240     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!IsOpaqueBlendMode(InBlendMode))
4243     Записывает в SlabExpression->SubSurfaceType значение EMaterialSubSurfaceType::MSS_SimpleVolume
4245     Объявляет — else if (SlabExpression->bUseSSSDiffusion)
4247     Записывает в SlabExpression->SubSurfaceType значение EMaterialSubSurfaceType::MSS_Diffusion
4249     Вложенное определение — else if (bInIsThinSurface)
4253     Операция — else { SlabExpression->SubSurfaceType = EMaterialSubSurfaceType::MSS_Wrap
4257   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4259 Вложенное определение — else if (UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression))
```

<a id="sym-1333925"></a>

## ConvertSlabExpressionGlintDensity

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4269 · function

```
void ConvertSlabExpressionGlintDensity(UMaterial * InMaterial)
```

AST · строки 4269–4323

```
4275 Объявляет — UMaterialEditorOnlyData* EditorOnly = InMaterial->GetEditorOnlyData();
4276 Если (EditorOnly && EditorOnly->SubstrateVersion < 0 && EditorOnly->FrontMaterial.IsConnected())
4278   Объявляет — TArray<UMaterialExpressionSubstrateSlabBSDF*> SlabExpressions;
4279   Вызывает InMaterial->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionSubstrateSlabBSDF>(SlabExpressions)
4280   Перебор — for (UMaterialExpressionSubstrateSlabBSDF* SlabExpression : SlabExpressions)
4282     Если (SlabExpression->GlintValue.IsConnected())
4286       Объявляет — UMaterialFunction* ConversionMF = LoadObject<UMaterialFunction>(nullptr, TEXT("/Engine/Functions/Substrate/SMF_GlintConversion.SMF_GlintConversion"));
4287       Если (ConversionMF)
4289         Вызывает ConversionMF->UpdateFromFunctionResource()
4290         Вызывает ConversionMF->PostEditChange()
4291         Вызывает ConversionMF->ConditionalPostLoad()
4293         Объявляет — UMaterialExpressionMaterialFunctionCall* MFCallNode = NewObject<UMaterialExpressionMaterialFunctionCall>(InMaterial);
4294         Если (MFCallNode->SetMaterialFunction(ConversionMF))
4297           Вызывает EditorOnly->ExpressionCollection.AddExpression(MFCallNode)
4298           Записывает в MFCallNode->MaterialExpressionEditorX значение SlabExpression->MaterialExpressionEditorX - 200
4299           Записывает в MFCallNode->MaterialExpressionEditorY значение SlabExpression->MaterialExpressionEditorY + 500
4302           Если (SlabExpression->GlintValue.IsConnected())
4304             Вызывает MFCallNode->GetInput(0/*Density*/)->Connect(SlabExpression->GlintValue.OutputIndex, SlabExpression->GlintValue.Expression)
4305             Записывает в SlabExpression->GlintValue.Expression значение nullptr
4309           Вызывает SlabExpression->GlintValue.Connect(0, MFCallNode)
4311           Вызывает MFCallNode->UpdateFromFunctionResource()
4312           Вызывает MFCallNode->PostEditChange()
4313           Вызывает MFCallNode->ConditionalPostLoad()
4321   Записывает в EditorOnly->SubstrateVersion значение GetSubstrateVersion()
```

<a id="sym-1333926"></a>

## MoveExpressionInput

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4329 · function

```
void MoveExpressionInput(InputType & Src,InputType & OutDst)
```

AST · строки 4329–4335

```
4331 Если (Src.IsConnected() || Src.IsConstant())
4333   Записывает в OutDst значение MoveTemp(Src)
```

<a id="sym-1333927"></a>

## UMaterial::PostLoad

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4337 · function

```
void UMaterial::PostLoad()
```

AST с фрагментами · строки 4337–4821

```
4339 Вызывает LLM_SCOPE(ELLMTag::Materials)
4341 Вызывает SCOPED_LOADTIMER(MaterialPostLoad)
4343 Вызывает Super::PostLoad()
4345 Если (FApp::CanEverRender())
4348   Вызывает ProcessSerializedInlineShaderMaps(this, LoadedMaterialResources, MaterialResources)
4350 Иначе
4353   Перебор — for (FMaterialResource& Resource : LoadedMaterialResources)
4355     Вызывает Resource.DiscardShaderMap()
4359 Вызывает LoadedMaterialResources.Empty()
4361 Вызывает NaniteOverrideMaterial.FixupLegacySoftReference(this)
4363 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4364   Объявляет — const FPackageFileVersion UEVer = GetLinkerUEVersion();
4365   Объявляет — const int32 RenderObjVer = GetLinkerCustomVersion(FRenderingObjectVersion::GUID);
4366   Объявляет — const int32 UE5MainVer = GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID);
4367   Объявляет — const int32 FortMainVer = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
4369   Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
4370   Вызывает check(EditorOnly != nullptr)
4372   Вызывает MoveExpressionInput(BaseColor_DEPRECATED, EditorOnly->BaseColor)
4373   Вызывает MoveExpressionInput(Metallic_DEPRECATED, EditorOnly->Metallic)
4374   Вызывает MoveExpressionInput(Specular_DEPRECATED, EditorOnly->Specular)
4375   Вызывает MoveExpressionInput(Roughness_DEPRECATED, EditorOnly->Roughness)
4376   Вызывает MoveExpressionInput(Anisotropy_DEPRECATED, EditorOnly->Anisotropy)
4377   Вызывает MoveExpressionInput(Normal_DEPRECATED, EditorOnly->Normal)
4378   Вызывает MoveExpressionInput(Tangent_DEPRECATED, EditorOnly->Tangent)
4379   Вызывает MoveExpressionInput(EmissiveColor_DEPRECATED, EditorOnly->EmissiveColor)
4380   Вызывает MoveExpressionInput(Tangent_DEPRECATED, EditorOnly->Tangent)
4381   Вызывает MoveExpressionInput(Opacity_DEPRECATED, EditorOnly->Opacity)
4382   Вызывает MoveExpressionInput(OpacityMask_DEPRECATED, EditorOnly->OpacityMask)
4383   Вызывает MoveExpressionInput(WorldPositionOffset_DEPRECATED, EditorOnly->WorldPositionOffset)
4384   Вызывает MoveExpressionInput(SubsurfaceColor_DEPRECATED, EditorOnly->SubsurfaceColor)
4385   Вызывает MoveExpressionInput(ClearCoat_DEPRECATED, EditorOnly->ClearCoat)
4386   Вызывает MoveExpressionInput(ClearCoatRoughness_DEPRECATED, EditorOnly->ClearCoatRoughness)
4387   Вызывает MoveExpressionInput(AmbientOcclusion_DEPRECATED, EditorOnly->AmbientOcclusion)
4388   Вызывает MoveExpressionInput(Refraction_DEPRECATED, EditorOnly->Refraction)
4389   Вызывает MoveExpressionInput(MaterialAttributes_DEPRECATED, EditorOnly->MaterialAttributes)
4390   Вызывает MoveExpressionInput(PixelDepthOffset_DEPRECATED, EditorOnly->PixelDepthOffset)
4391   Вызывает MoveExpressionInput(ShadingModelFromMaterialExpression_DEPRECATED, EditorOnly->ShadingModelFromMaterialExpression)
4392   Вызывает MoveExpressionInput(FrontMaterial_DEPRECATED, EditorOnly->FrontMaterial)
4393   Цикл — for (int32 i = 0; i < 8; ++i)
4395     Вызывает MoveExpressionInput(CustomizedUVs_DEPRECATED[i], EditorOnly->CustomizedUVs[i])
4398   Вызывает DoMaterialAttributeReorder(&DiffuseColor_DEPRECATED, UEVer, RenderObjVer, UE5MainVer)
4399   Вызывает DoMaterialAttributeReorder(&SpecularColor_DEPRECATED, UEVer, RenderObjVer, UE5MainVer)
4400   Вызывает DoMaterialAttributeReorder(&EditorOnly->BaseColor, UEVer, RenderObjVer, UE5MainVer)
4401   Вызывает DoMaterialAttributeReorder(&EditorOnly->Metallic, UEVer, RenderObjVer, UE5MainVer)
4402   Вызывает DoMaterialAttributeReorder(&EditorOnly->Specular, UEVer, RenderObjVer, UE5MainVer)
4403   Вызывает DoMaterialAttributeReorder(&EditorOnly->Roughness, UEVer, RenderObjVer, UE5MainVer)
4404   Вызывает DoMaterialAttributeReorder(&EditorOnly->Anisotropy, UEVer, RenderObjVer, UE5MainVer)
4405   Вызывает DoMaterialAttributeReorder(&EditorOnly->Normal, UEVer, RenderObjVer, UE5MainVer)
4406   Вызывает DoMaterialAttributeReorder(&EditorOnly->Tangent, UEVer, RenderObjVer, UE5MainVer)
4407   Вызывает DoMaterialAttributeReorder(&EditorOnly->EmissiveColor, UEVer, RenderObjVer, UE5MainVer)
4408   Вызывает DoMaterialAttributeReorder(&EditorOnly->Opacity, UEVer, RenderObjVer, UE5MainVer)
4409   Вызывает DoMaterialAttributeReorder(&EditorOnly->OpacityMask, UEVer, RenderObjVer, UE5MainVer)
4410   Вызывает DoMaterialAttributeReorder(&EditorOnly->WorldPositionOffset, UEVer, RenderObjVer, UE5MainVer)
4411   Вызывает DoMaterialAttributeReorder(&EditorOnly->SubsurfaceColor, UEVer, RenderObjVer, UE5MainVer)
4412   Вызывает DoMaterialAttributeReorder(&EditorOnly->ClearCoat, UEVer, RenderObjVer, UE5MainVer)
4413   Вызывает DoMaterialAttributeReorder(&EditorOnly->ClearCoatRoughness, UEVer, RenderObjVer, UE5MainVer)
4414   Вызывает DoMaterialAttributeReorder(&EditorOnly->AmbientOcclusion, UEVer, RenderObjVer, UE5MainVer)
4415   Вызывает DoMaterialAttributeReorder(&EditorOnly->Refraction, UEVer, RenderObjVer, UE5MainVer)
4416   Вызывает DoMaterialAttributeReorder(&EditorOnly->CustomizedUVs[0], UEVer, RenderObjVer, UE5MainVer)
4417   Вызывает DoMaterialAttributeReorder(&EditorOnly->CustomizedUVs[1], UEVer, RenderObjVer, UE5MainVer)
4418   Вызывает DoMaterialAttributeReorder(&EditorOnly->CustomizedUVs[2], UEVer, RenderObjVer, UE5MainVer)
4419   Вызывает DoMaterialAttributeReorder(&EditorOnly->CustomizedUVs[3], UEVer, RenderObjVer, UE5MainVer)
4420   Вызывает DoMaterialAttributeReorder(&EditorOnly->CustomizedUVs[4], UEVer, RenderObjVer, UE5MainVer)
4421   Вызывает DoMaterialAttributeReorder(&EditorOnly->CustomizedUVs[5], UEVer, RenderObjVer, UE5MainVer)
4422   Вызывает DoMaterialAttributeReorder(&EditorOnly->CustomizedUVs[6], UEVer, RenderObjVer, UE5MainVer)
4423   Вызывает DoMaterialAttributeReorder(&EditorOnly->CustomizedUVs[7], UEVer, RenderObjVer, UE5MainVer)
4424   Вызывает DoMaterialAttributeReorder(&EditorOnly->PixelDepthOffset, UEVer, RenderObjVer, UE5MainVer)
4425   Вызывает DoMaterialAttributeReorder(&EditorOnly->ShadingModelFromMaterialExpression, UEVer, RenderObjVer, UE5MainVer)
4426   Вызывает DoMaterialAttributeReorder(&EditorOnly->FrontMaterial, UEVer, RenderObjVer, UE5MainVer)
4427   Вызывает DoMaterialAttributeReorder(&EditorOnly->SurfaceThickness, UEVer, RenderObjVer, UE5MainVer)
4428   Вызывает DoMaterialAttributeReorder(&EditorOnly->Displacement, UEVer, RenderObjVer, UE5MainVer)
4430   Если (ParameterGroupData_DEPRECATED.Num() > 0)
4432     Вызывает ensure(EditorOnly->ParameterGroupData.Num() == 0)
4433     Записывает в EditorOnly->ParameterGroupData значение MoveTemp(ParameterGroupData_DEPRECATED)
4436   Если (Expressions_DEPRECATED.Num() > 0)
4438     Вызывает ensure(EditorOnly->ExpressionCollection.Expressions.Num() == 0)
4439     Записывает в EditorOnly->ExpressionCollection.Expressions значение MoveTemp(Expressions_DEPRECATED)
4442   Если (EditorComments_DEPRECATED.Num() > 0)
4444     Вызывает ensure(EditorOnly->ExpressionCollection.EditorComments.Num() == 0)
4445     Записывает в EditorOnly->ExpressionCollection.EditorComments значение MoveTemp(EditorComments_DEPRECATED)
4449   Записывает в bRelaxRuntimeVirtualTextureRestrictionsForOldContent значение (UE5MainVer < FUE5MainStreamObjectVersion::RuntimeVirtualTextureMaterialValidation)
4453 Если (!IsDefaultMaterial())
4455   Вызывает AssertDefaultMaterialsPostLoaded()
4458 Ветка препроцессора — #if WITH_EDITOR
4459   Если ( GIsEditor && GetOuter() == GetTransientPackage() && FCString::Strstr(*GetName(), TEXT("MEStatsMaterial_")))
4461     Записывает в bIsMaterialEditorStatsMaterial значение true
4465 Если ( GetLinkerUEVersion() < VER_UE4_REMOVED_MATERIAL_USED_WITH_UI_FLAG && bUsedWithUI_DEPRECATED == true )
4467   Записывает в MaterialDomain значение MD_UI
4470 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4473   Перебор — for (UMaterialExpression* Expression : GetExpressions())
4475     Если (Expression)
4477       Вызывает Expression->ConditionalPostLoad()
4483 Если (GetLinker() && GetLinker()->UEVer() < VER_UE4_BUMPED_MATERIAL_EXPORT_GUIDS)
4485   Объявляет — UMaterialInterface** ExistingMaterial = LightingGuidFixupMap.Find(GetLightingGuid());
4487   Если (ExistingMaterial)
4489     Вызывает SetLightingGuid()
4492   Вызывает LightingGuidFixupMap.Add(GetLightingGuid(), this)
4496 Если (ShadingModel == MSM_MAX)
4498   Записывает в ShadingModel значение MSM_DefaultLit
4502 Если (ShadingModel != MSM_FromMaterialExpression)
4504   Записывает в ShadingModels значение FMaterialShadingModelField(ShadingModel)
4507 Если (DecalBlendMode == DBM_MAX)
4509   Записывает в DecalBlendMode значение DBM_Translucent
4512 Если (bUseFullPrecision_DEPRECATED && (FloatPrecisionMode == EMaterialFloatPrecisionMode::MFPM_Half || FloatPrecisionMode == EMaterialFloatPrecisionMode::MFPM_Half_WithShaderParameters))
4514   Записывает в FloatPrecisionMode значение EMaterialFloatPrecisionMode::MFPM_Full
4515   Записывает в bUseFullPrecision_DEPRECATED значение false
4518 Ветка препроцессора — #if !WITH_EDITOR
4520   Вызывает FilterOutPlatformShadingModels(GMaxRHIShaderPlatform, ShadingModels)
4522   Если (!ShadingModels.HasShadingModel(ShadingModel) && (ShadingModel != MSM_FromMaterialExpression || !AllowPerPixelShadingModels(GMaxRHIShaderPlatform)))
4525     Записывает в ShadingModel значение ShadingModels.GetFirstShadingModel()
4529 Ветка препроцессора — #if WITH_EDITOR
4531   Если (EditorOnly->ExpressionCollection.Expressions.Remove(nullptr) != 0 && GIsEditor)
4536     Вызывает ReleaseResourcesAndMutateDDCKey()
4540 Если (!StateId.IsValid())
4544   Вызывает FPlatformMisc::CreateGuid(StateId)
4547 Ветка препроцессора — #if WITH_EDITOR
4549   Вызывает BackwardsCompatibilityInputConversion()
4550   Вызывает BackwardsCompatibilityVirtualTextureOutputConversion()
4551   Вызывает BackwardsCompatibilityDecalConversion()
4553   Если ( GMaterialsThatNeedSamplerFixup.Get( this ) )
4555     Вызывает GMaterialsThatNeedSamplerFixup.Clear( this )
4556     Перебор — for (UMaterialExpression* Expression : GetExpressions())
4558       Объявляет — UMaterialExpressionTextureBase* TextureExpression = Cast<UMaterialExpressionTextureBase>(Expression);
4559       Если ( TextureExpression && TextureExpression->Texture )
4561         Выбор ветви — switch( TextureExpression->Texture->CompressionSettings )
4563           Ветка TC_Normalmap
4564             Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Normal
4565             Выходит из ближайшего цикла или switch — break;
4567           Ветка TC_Grayscale
4568             Записывает в TextureExpression->SamplerType значение TextureExpression->Texture->SRGB ? SAMPLERTYPE_Grayscale : SAMPLERTYPE_LinearGrayscale
4569             Выходит из ближайшего цикла или switch — break;
4571           Ветка TC_Masks
4572             Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Masks
4573             Выходит из ближайшего цикла или switch — break;
4575           Ветка TC_Alpha
4576             Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Alpha
4577             Выходит из ближайшего цикла или switch — break;
4578           Ветка default
4579             Записывает в TextureExpression->SamplerType значение TextureExpression->Texture->SRGB ? SAMPLERTYPE_Color : SAMPLERTYPE_LinearColor
4580             Выходит из ближайшего цикла или switch — break;
4588 Вызывает PropagateDataToMaterialProxy()
4590 Ветка препроцессора — #if WITH_EDITOR
4592   Если (!GetOutermost()->bIsCookedForEditor)
4595     Если (GetExpressions().Num() == 0)
4597       Вызывает FMaterialEditorUtilities::InitExpressions(this)
4599     Вызывает UpdateCachedExpressionData()
4601   Иначе
4603     Ветка препроцессора — #if WITH_EDITORONLY_DATA
4605       Вызывает UpdateTransientExpressionData()
4611 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4612   Если (MaterialDomain == MD_Volume && UE5MainVer < FUE5MainStreamObjectVersion::MaterialHasIsUsedWithVolumetricCloudFlag)
4614     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bUsedWithVolumetricCloud = HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionCloudSampleAttribute>() || HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionVolumetricAdvancedMaterialOutput>() || HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionVolumetricAdvancedMaterialInput>();
4618     Если (bUsedWithVolumetricCloud)
4620       Объявляет — static FGuid BackwardsCompatibilityUsedWithVolumetricCloudConversionGuid(TEXT("6F6336BF-D377-4FA5-9887-A7457BE6DE92"));
4621       Вызывает ReleaseResourcesAndMutateDDCKey(BackwardsCompatibilityUsedWithVolumetricCloudConversionGuid)
4623     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4627 Ветка препроцессора — #if WITH_EDITOR
4629   Если (Substrate::IsSubstrateEnabled())
4631     Если (FortMainVer < FFortniteMainBranchObjectVersion::AddMaterialSubstrateSubsurfaceType)
4633       Вызывает ConvertSlabExpressionMaterialSubSurfaceType(GetExpressions(), BlendMode, bIsThinSurface)
4636     Если (FortMainVer < FFortniteMainBranchObjectVersion::ConvertGlintDensity)
4638       Вызывает ConvertSlabExpressionGlintDensity(this)
4643     Если (ConvertMaterialToSubstrateMaterial(true /*bAllowEmptyMaterialUpdate*/))
4646       Вызывает PropagateDataToMaterialProxy()
4651   Если (!IsRunningCookCommandlet())
4653     Если (FloatPrecisionMode == EMaterialFloatPrecisionMode::MFPM_Half && GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::MaterialHalfPrecisionFixup)
4655       Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.FloatPrecisionMode"));
4656       Если (CVar)
4658         Объявляет — int CVarMobilePrecisionMode = FMath::Clamp(CVar->GetInt(), (int32)EMobileFloatPrecisionMode::Half, (int32)EMobileFloatPrecisionMode::Full);
4659         Если (CVarMobilePrecisionMode == EMobileFloatPrecisionMode::Full)
4663           Записывает в FloatPrecisionMode значение EMaterialFloatPrecisionMode::MFPM_Default
4665           Объявляет — const FText FloatPrecisionModeSelectedOnMaterial = FText::Format(LOCTEXT("MapCheck_Message_MaterialUseHalfPrecisionCheck", "Material {0} had the option \"Use Half Precision\" from Float Precision Mode checked. This option was not working as intended before so it's being reverted to Default to maintain previous behaviour."), FText::FromName(this->GetFName()));
4670           Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FTextToken::Create(FloatPrecisionModeSelectedOnMaterial)) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_SaveMaterialWithDefaultFloatingPointPrecision", "Please save the material to keep this change"), LOCTEXT("MapCheck_SaveMaterialWithDefaultFloatingPointPrecision_Desc", "Reverts this material precision from Half -> Default to preserve previous behaviour and saves it"), FOnActionTokenExecuted::CreateWeakLambda(this, [this]() { this->Modify(); this->MarkPackageDirty(); UPackage* Package = this->GetOutermost(); FSavePackageArgs SaveArgs; SaveArgs.TopLevelFlags = RF_Public | RF_Standalone; const FString PackageFilename = FPackageName::LongPackageNameToFilename(Package->GetName(), FPackageName::GetAssetPackageExtension()); UPackage::SavePackage(Package, this, *PackageFilename, SaveArgs); })))
4694 Вызывает checkf(CachedExpressionData, TEXT("Missing cached expression data for material, should have been either serialized or created during PostLoad"))
4696 Перебор — for (const FMaterialParameterCollectionInfo& CollectionInfo : CachedExpressionData->ParameterCollectionInfos)
4698   Если (CollectionInfo.ParameterCollection)
4700     Вызывает CollectionInfo.ParameterCollection->ConditionalPostLoad()
4704 Ветка препроцессора — #if WITH_EDITOR
4705   Если (GMaterialsThatNeedExpressionsFlipped.Get(this))
4707     Вызывает GMaterialsThatNeedExpressionsFlipped.Clear(this)
4708     Вызывает FlipExpressionPositions(GetExpressions(), EditorOnly->ExpressionCollection.EditorComments, true, this)
4710   Иначе
4710     Если (GMaterialsThatNeedCoordinateCheck.Get(this))
4712       Вызывает GMaterialsThatNeedCoordinateCheck.Clear(this)
4713       Если (HasFlippedCoordinates())
4715         Вызывает FlipExpressionPositions(GetExpressions(), EditorOnly->ExpressionCollection.EditorComments, false, this)
4717       Вызывает FixCommentPositions(EditorOnly->ExpressionCollection.EditorComments)
4719     Иначе
4719       Если (GMaterialsThatNeedCommentFix.Get(this))
4721         Вызывает GMaterialsThatNeedCommentFix.Clear(this)
4722         Вызывает FixCommentPositions(EditorOnly->ExpressionCollection.EditorComments)
4725   Если (GMaterialsThatNeedFeatureLevelSM6Fix.Get(this))
4727     Вызывает GMaterialsThatNeedFeatureLevelSM6Fix.Clear(this)
4728     Если (FixFeatureLevelNodesForSM6(EditorOnly->ExpressionCollection.Expressions))
4731       Объявляет — static FGuid BackwardsCompatibilityFeatureLevelSM6ConversionGuid(TEXT("FC75DED7-2FB3-463B-B56C-8295871A340C"));
4732       Вызывает ReleaseResourcesAndMutateDDCKey(BackwardsCompatibilityFeatureLevelSM6ConversionGuid)
4740   Если (UE5MainVer < FUE5MainStreamObjectVersion::MaterialRefractionModeNone)
4742     Объявляет — const bool bRefractionPinPluggedIn = IsRefractionPinPluggedIn(EditorOnly);
4745     Записывает в RefractionMethod значение RefractionMode_DEPRECATED
4747     Если (!bRefractionPinPluggedIn)
4751       Записывает в RefractionMethod значение RM_None
4754       Объявляет — static FGuid MaterialRefractionModeOFFConversionGuid(TEXT("094C0316-EA95-4B39-A3FA-CA126A92989B"));
4755       Вызывает ReleaseResourcesAndMutateDDCKey(MaterialRefractionModeOFFConversionGuid)
4761 Вложенное определение — STAT(double MaterialLoadTime = 0);
4789 Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_MaterialLoading,(float)MaterialLoadTime)
4791 Ветка препроцессора — #if WITH_EDITOR
4792   Если ( GIsEditor && !IsTemplate() )
4795     Вызывает UpdateLightmassTextureTracking()
4801 Если (IsPSOShaderPreloadingEnabled())
4805   Если (IsUIMaterial() || IsDeferredDecal() || (MaterialDomain == MD_LightFunction) || IsPostProcessMaterial())
4807     Объявляет — FGraphEventArray Unused;
4808     Вызывает PreloadMaterialShaderMap(GetMaterialResource(GMaxRHIShaderPlatform), Unused)
4811 Иначе
4811   Если (IsDeferredDecal() || IsUIMaterial() || (MaterialDomain == MD_LightFunction) || IsPostProcessMaterial())
4813     Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
4814     Объявляет — FPSOPrecacheVertexFactoryDataList VertexFactoryDataList;
4815     Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType))
4816     Объявляет — FPSOPrecacheParams PSOPrecacheParams;
4817     Вызывает PrecachePSOs(VertexFactoryDataList, PSOPrecacheParams, EPSOPrecachePriority::High, MaterialPSOPrecacheRequestIDs)
4820 Вызывает CacheTexturesSamplingInfo()
```

<a id="sym-1333928"></a>

## UMaterial::PostLoad::__anon2a9f60581302

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4675 · function

```
UMaterial::PostLoad::__anon2a9f60581302()
```

Лямбда AST · строки 4675–4686

```
4674 Захват лямбды — [this]
4676 Вызывает this->Modify()
4677 Вызывает this->MarkPackageDirty()
4678 Объявляет — UPackage* Package = this->GetOutermost();
4680 Объявляет — FSavePackageArgs SaveArgs;
4681 Записывает в SaveArgs.TopLevelFlags значение RF_Public | RF_Standalone
4683 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(Package->GetName(), FPackageName::GetAssetPackageExtension());
4684 Вызывает UPackage::SavePackage(Package, this, *PackageFilename, SaveArgs)
```

<a id="sym-1333929"></a>

## UMaterial::DeclareConstructClasses

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4824 · function

```
void UMaterial::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 4824–4828

```
4826 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
4827 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UMaterialEditorOnlyData::StaticClass()))
```

<a id="sym-1333930"></a>

## UMaterial::DumpDebugInfo

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4831 · function

```
void UMaterial::DumpDebugInfo(FOutputDevice & OutputDevice) const
```

AST · строки 4831–4847

```
4833 Перебор — for (FMaterialResource* Resource : MaterialResources)
4835   Вызывает Resource->DumpDebugInfo(OutputDevice)
4838 Ветка препроцессора — #if WITH_EDITOR
4839   Перебор — for (const TPair<const ITargetPlatform*, TArray<FMaterialResourceForCooking>>& It : CachedMaterialResourcesForCooking)
4841     Перебор — for (const FMaterialResourceForCooking& ResourceForCooking : It.Value)
4843       Вызывает ResourceForCooking.Resource->DumpDebugInfo(OutputDevice)
```

<a id="sym-1333931"></a>

## UMaterial::GetDefaultTextureAtIdx

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4849 · function

```
TObjectPtr<UObject> UMaterial::GetDefaultTextureAtIdx(const int32 InIdx,TMicRecursionGuard RecursionGuard)
```

AST · строки 4849–4865

```
4851 Объявляет — const TArrayView<const TObjectPtr<UObject>> UsedDefaultTextures = GetReferencedTextures();
4853 Если (!UsedDefaultTextures.IsValidIndex(InIdx))
4855   Объявляет — static bool bWarnedOnce = false;
4856   Если (!bWarnedOnce)
4858     Вызывает UE_LOGF(LogMaterial, Warning, "%ls: Requesting an invalid TextureIndex! (%u / %u)", *GetName(), InIdx, UsedDefaultTextures.Num())
4859     Записывает в bWarnedOnce значение true
4861   Возвращает nullptr
4864 Возвращает UsedDefaultTextures[InIdx]
```

<a id="sym-1333932"></a>

## UMaterial::SaveShaderStableKeys

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4867 · function

```
void UMaterial::SaveShaderStableKeys(const class ITargetPlatform * TP)
```

AST · строки 4867–4874

```
4869 Ветка препроцессора — #if WITH_EDITOR
4870   Объявляет — FStableShaderKeyAndValue SaveKeyVal;
4871   Вызывает SaveKeyVal.ClassNameAndObjectPath.SetCompactFullNameFromObject(this)
4872   Вызывает SaveShaderStableKeysInner(TP, SaveKeyVal)
```

<a id="sym-1333933"></a>

## UMaterial::SaveShaderStableKeysInner

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4876 · function

```
void UMaterial::SaveShaderStableKeysInner(const class ITargetPlatform * TP,const FStableShaderKeyAndValue & InSaveKeyVal)
```

AST · строки 4876–4893

```
4878 Ветка препроцессора — #if WITH_EDITOR
4879   Объявляет — FStableShaderKeyAndValue SaveKeyVal(InSaveKeyVal);
4880   Записывает в SaveKeyVal.MaterialDomain значение FName(*MaterialDomainString(MaterialDomain))
4881   Объявляет — TArray<FMaterialResourceForCooking>* MatRes = CachedMaterialResourcesForCooking.Find(TP);
4882   Если (MatRes)
4884     Перебор — for (const FMaterialResourceForCooking& Mat : *MatRes)
4886       Если (Mat.Resource)
4888         Вызывает Mat.Resource->SaveShaderStableKeys(SaveKeyVal)
```

<a id="sym-1333934"></a>

## UMaterial::GetShaderTypes

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4896 · function

```
void UMaterial::GetShaderTypes(EShaderPlatform ShaderPlatform,const ITargetPlatform * TargetPlatform,TArray<FDebugShaderTypeInfo> & OutShaderInfo)
```

AST · строки 4896–4911

```
4898 Объявляет — TArray<FMaterialResource*> NewResourcesToCache;
4899 Вызывает GetNewResources(ShaderPlatform, NewResourcesToCache)
4901 Объявляет — FPlatformTypeLayoutParameters LayoutParams;
4902 Вызывает LayoutParams.InitializeForPlatform(TargetPlatform)
4904 Перебор — for (FMaterialResource* Resource : NewResourcesToCache)
4906   Вызывает Resource->GetShaderTypes(LayoutParams, OutShaderInfo, FConservativeShaderParameters(Resource))
4907   Операция — delete Resource
4910 Вызывает NewResourcesToCache.Empty()
```

<a id="sym-1333935"></a>

## UMaterial::AppendCompileStateDebugInfo

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4913 · function

```
void UMaterial::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

AST · строки 4913–4930

```
4915 Если (!CachedMaterialResourcesForCooking.IsEmpty())
4917   Цикл — for (auto Iter = CachedMaterialResourcesForCooking.CreateConstIterator(); Iter; ++Iter)
4919     Перебор — for (const FMaterialResourceForCooking& Resource : Iter.Value())
4921       Операция — OutDebugInfo << "Resource for platform " << LexToString(Resource.Platform) << ", IsCachingShaders=" << (Resource.Resource->IsCachingShaders() ? "true" : "false") << "\n"
4922       Вызывает Resource.Resource->AppendCompileStateDebugInfo(OutDebugInfo)
4926 Иначе
4928   Операция — OutDebugInfo << "No resources created\n"
```

<a id="sym-1333936"></a>

## UMaterial::IsPropertyConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4933 · function

```
bool UMaterial::IsPropertyConnected(EMaterialProperty Property) const
```

AST · строки 4933–4936

```
4935 Возвращает GetCachedExpressionData().IsPropertyConnected(Property)
```

<a id="sym-1333937"></a>

## UMaterial::HasBaseColorConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4938 · function

```
bool UMaterial::HasBaseColorConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_BaseColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4938–4941

```
4940 Возвращает IsPropertyConnected(MP_BaseColor)
```

<a id="sym-1333938"></a>

## UMaterial::HasRoughnessConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4943 · function

```
bool UMaterial::HasRoughnessConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_Roughness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4943–4946

```
4945 Возвращает IsPropertyConnected(MP_Roughness)
```

<a id="sym-1333939"></a>

## UMaterial::HasAmbientOcclusionConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4948 · function

```
bool UMaterial::HasAmbientOcclusionConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_AmbientOcclusion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4948–4951

```
4950 Возвращает IsPropertyConnected(MP_AmbientOcclusion)
```

<a id="sym-1333940"></a>

## UMaterial::HasNormalConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4953 · function

```
bool UMaterial::HasNormalConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4953–4956

```
4955 Возвращает IsPropertyConnected(MP_Normal)
```

<a id="sym-1333941"></a>

## UMaterial::HasSpecularConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4958 · function

```
bool UMaterial::HasSpecularConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_Specular. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4958–4961

```
4960 Возвращает IsPropertyConnected(MP_Specular)
```

<a id="sym-1333942"></a>

## UMaterial::HasMetallicConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4963 · function

```
bool UMaterial::HasMetallicConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_Metallic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4963–4966

```
4965 Возвращает IsPropertyConnected(MP_Metallic)
```

<a id="sym-1333943"></a>

## UMaterial::HasEmissiveColorConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4968 · function

```
bool UMaterial::HasEmissiveColorConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_EmissiveColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4968–4971

```
4970 Возвращает IsPropertyConnected(MP_EmissiveColor)
```

<a id="sym-1333944"></a>

## UMaterial::HasAnisotropyConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4973 · function

```
bool UMaterial::HasAnisotropyConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_Anisotropy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4973–4976

```
4975 Возвращает IsPropertyConnected(MP_Anisotropy)
```

<a id="sym-1333945"></a>

## UMaterial::HasSurfaceThicknessConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4978 · function

```
bool UMaterial::HasSurfaceThicknessConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_SurfaceThickness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4978–4981

```
4980 Возвращает IsPropertyConnected(MP_SurfaceThickness)
```

<a id="sym-1333946"></a>

## UMaterial::HasSubstrateFrontMaterialConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4983 · function

```
bool UMaterial::HasSubstrateFrontMaterialConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_FrontMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4983–4986

```
4985 Возвращает IsPropertyConnected(MP_FrontMaterial)
```

<a id="sym-1333947"></a>

## UMaterial::HasVertexPositionOffsetConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4988 · function

```
bool UMaterial::HasVertexPositionOffsetConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_WorldPositionOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4988–4991

```
4990 Возвращает IsPropertyConnected(MP_WorldPositionOffset)
```

<a id="sym-1333948"></a>

## UMaterial::HasDisplacementConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4993 · function

```
bool UMaterial::HasDisplacementConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_Displacement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4993–4996

```
4995 Возвращает IsPropertyConnected(MP_Displacement)
```

<a id="sym-1333949"></a>

## UMaterial::HasPixelDepthOffsetConnected

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 4998 · function

```
bool UMaterial::HasPixelDepthOffsetConnected() const
```

Возвращает результат IsPropertyConnected с аргументами MP_PixelDepthOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4998–5001

```
5000 Возвращает IsPropertyConnected(MP_PixelDepthOffset)
```

<a id="sym-1333950"></a>

## UMaterial::PropagateDataToMaterialProxy

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5003 · function

```
void UMaterial::PropagateDataToMaterialProxy()
```

Передаёт управление UpdateMaterialRenderProxy с аргументами *DefaultMaterialInstance. Сам вызов записан как отдельная инструкция.

AST · строки 5003–5006

```
5005 Вызывает UpdateMaterialRenderProxy(*DefaultMaterialInstance)
```

<a id="sym-1333951"></a>

## UMaterial::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5009 · function

```
void UMaterial::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 5009–5033

```
5011 Вызывает LLM_SCOPE(ELLMTag::Materials)
5012 Объявляет — TArray<FMaterialResourceForCooking>* CachedMaterialResourcesForPlatform = CachedMaterialResourcesForCooking.Find(TargetPlatform);
5014 Если (CachedMaterialResourcesForPlatform == nullptr)
5016   Объявляет — TArray<FName> DesiredShaderFormats;
5017   Вызывает TargetPlatform->GetAllTargetedShaderFormats(DesiredShaderFormats)
5018   Вызывает GetCmdLineFilterShaderFormats(DesiredShaderFormats)
5020   Записывает в CachedMaterialResourcesForPlatform значение &CachedMaterialResourcesForCooking.FindOrAdd(TargetPlatform)
5021   Если (DesiredShaderFormats.Num())
5024     Цикл — for (int32 FormatIndex = 0; FormatIndex < DesiredShaderFormats.Num(); FormatIndex++)
5026       Объявляет — const EShaderPlatform LegacyShaderPlatform = ShaderFormatToLegacyShaderPlatform(DesiredShaderFormats[FormatIndex]);
5029       Вызывает CacheResourceShadersForCooking(LegacyShaderPlatform, *CachedMaterialResourcesForPlatform, TargetPlatform)
```

<a id="sym-1333952"></a>

## UMaterial::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5035 · function

```
bool UMaterial::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 5035–5067

```
5037 Вызывает LLM_SCOPE(ELLMTag::Materials)
5038 Объявляет — const TArray<FMaterialResourceForCooking>* CachedMaterialResourcesForPlatform = CachedMaterialResourcesForCooking.Find(TargetPlatform);
5040 Если (UE_LOG_ACTIVE(LogMaterial, VeryVerbose))
5042   Объявляет — TStringBuilder<2048> CookStateInfo;
5043   Вызывает AppendCompileStateDebugInfo(CookStateInfo)
5044   Вызывает UE_LOGF(LogMaterial, VeryVerbose, "Material [%ls] Cook State:", *GetName())
5046   Вызывает UE::String::ParseTokens(CookStateInfo.ToView(), TEXT('\n'), [](FStringView Line) { UE_LOGF(LogMaterial, VeryVerbose, "%.*ls", Line.Len(), Line.GetData()); }, UE::String::EParseTokensOptions::SkipEmpty)
5055 Если (CachedMaterialResourcesForPlatform != nullptr)
5057   Перебор — for (const FMaterialResourceForCooking& MaterialResource : *CachedMaterialResourcesForPlatform)
5059     Если (MaterialResource.Resource->IsCompilationFinished() == false)
5061       Возвращает false
5064   Возвращает true
5066 Возвращает false
```

<a id="sym-1333953"></a>

## UMaterial::IsCachedCookedPlatformDataLoaded::__anon2a9f60581402

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5048 · function

```
UMaterial::IsCachedCookedPlatformDataLoaded::__anon2a9f60581402(FStringView Line)
```

Лямбда AST · строки 5048–5050

```
5047 Захват лямбды — []
5049 Вызывает UE_LOGF(LogMaterial, VeryVerbose, "%.*ls", Line.Len(), Line.GetData())
```

<a id="sym-1333954"></a>

## UMaterial::ClearCachedCookedPlatformData

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5069 · function

```
void UMaterial::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 5069–5104

```
5071 Если (GIsBuildMachine)
5074   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DumpDebugShaderInfoDefaultMaterial)
5076   Объявляет — UMaterial* DefaultMaterial = GDefaultMaterials[EMaterialDomain::MD_Surface];
5077   Если (this == DefaultMaterial)
5080     Объявляет — const FString Filename = FString::Printf(TEXT("%s%s-%s-%s.csv"), FApp::GetProjectName(), BuildSettings::GetBuildVersion(), *GetName(), *FDateTime::Now().ToString());
5081     Объявляет — const FString FilenameFull = FPaths::Combine(*FPaths::EngineDir(), TEXT("Programs"), TEXT("AutomationTool"), TEXT("Saved"), TEXT("Logs"), Filename);
5083     Если (FArchive* FileArchive = IFileManager::Get().CreateDebugFileWriter(*FilenameFull))
5085       Объявляет — FOutputDeviceArchiveWrapper Wrapper(FileArchive);
5086       Вызывает DumpDebugInfo(Wrapper)
5087       Вызывает FileArchive->Close()
5088       Операция — delete FileArchive
5093 Объявляет — TArray<TRefCountPtr<FMaterialResource>> MaterialsToDelete;
5095 Объявляет — TArray<FMaterialResourceForCooking> CachedMaterialResourcesForPlatform;
5096 Вызывает CachedMaterialResourcesForCooking.RemoveAndCopyValue(TargetPlatform, CachedMaterialResourcesForPlatform)
5097 Вызывает MaterialsToDelete.Reserve(CachedMaterialResourcesForPlatform.Num())
5098 Перебор — for (FMaterialResourceForCooking& MaterialToDelete : CachedMaterialResourcesForPlatform)
5100   Вызывает MaterialsToDelete.Add(MoveTemp(MaterialToDelete.Resource))
5103 Вызывает FMaterial::DeferredDeleteArray(MaterialsToDelete)
```

<a id="sym-1333955"></a>

## UMaterial::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5106 · function

```
void UMaterial::ClearAllCachedCookedPlatformData()
```

AST · строки 5106–5119

```
5108 Объявляет — TArray<TRefCountPtr<FMaterialResource>> MaterialsToDelete;
5109 Перебор — for (TPair<const ITargetPlatform*, TArray<FMaterialResourceForCooking>>& It : CachedMaterialResourcesForCooking)
5111   Вызывает MaterialsToDelete.Reserve(MaterialsToDelete.Num() + It.Value.Num())
5112   Перебор — for (FMaterialResourceForCooking& MaterialToDelete : It.Value)
5114     Вызывает MaterialsToDelete.Add(MoveTemp(MaterialToDelete.Resource))
5117 Вызывает CachedMaterialResourcesForCooking.Empty()
5118 Вызывает FMaterial::DeferredDeleteArray(MaterialsToDelete)
```

<a id="sym-1333956"></a>

## UMaterial::CanEditChange

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5123 · function

```
bool UMaterial::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 5123–5321

```
5125 Если (InProperty)
5127   Объявляет — const UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
5128   Объявляет — FString PropertyName = InProperty->GetName();
5129   Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
5130   Объявляет — const bool bFrontMaterialConnected = EditorOnly->FrontMaterial.IsConnected();
5131   Объявляет — const bool bSubstrateHiddenMaterialAssetConversion = bSubstrateEnabled && Substrate::IsHiddenMaterialAssetConversionEnabled() && !bFrontMaterialConnected;
5133   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, MaterialDomain))
5136     Возвращает !bSubstrateEnabled || bSubstrateHiddenMaterialAssetConversion
5139   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, PhysMaterial) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, PhysMaterialMask))
5141     Возвращает MaterialDomain == MD_Surface
5144   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, OpacityMaskClipValue) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, DitherOpacityMask) )
5148     Возвращает IsMaskedBlendMode(BlendMode) || bCastDynamicShadowAsMasked || IsTranslucencyWritingCustomDepth() || IsTranslucencyWritingVelocity()
5154   Если ( PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bCastDynamicShadowAsMasked) )
5156     Возвращает IsTranslucentOnlyBlendMode(BlendMode)
5159   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, MaterialDecalResponse))
5161     Объявляет — static auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DBuffer"));
5162     Объявляет — static auto* CVarMobile = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.DBuffer"));
5164     Возвращает MaterialDomain == MD_Surface && (CVar->GetValueOnGameThread() > 0 || CVarMobile->GetValueOnGameThread() > 0)
5167   Если (MaterialDomain == MD_PostProcess)
5171     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bTangentSpaceNormal) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bDisableDepthTest) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bUseMaterialAttributes) )
5176       Возвращает false
5180   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bFullyRough) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bNormalCurvatureToRoughness) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TwoSided) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bUseLightmapDirectionality) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bUseHQForwardReflections) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bForwardBlendsSkyLightCubemaps) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bUsePlanarForwardReflections) )
5189     Возвращает MaterialDomain == MD_Surface
5192   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, BlendableLocation) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, BlendablePriority) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, BlendableOutputAlpha) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bDisablePreExposureScale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bIsBlendable) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bEnableStencilTest) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, StencilCompare) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, StencilRefValue) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, NeuralProfileId) || PRAGMA_DISABLE_DEPRECATION_WARNINGS PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bUsedWithNeuralNetworks) PRAGMA_ENABLE_DEPRECATION_WARNINGS )
5206     Возвращает MaterialDomain == MD_PostProcess
5209   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, UserSceneTexture) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, UserTextureDivisor) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, ResolutionRelativeToInput))
5214     Возвращает MaterialDomain == MD_PostProcess && BlendableLocation != BL_ReplacingTonemapper
5217   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, BlendMode))
5219     Если (bSubstrateEnabled && bFrontMaterialConnected)
5221       Возвращает ((MaterialDomain != MD_PostProcess && MaterialDomain != MD_LightFunction && MaterialDomain != MD_Volume) || IsPostProcessMaterialOutputingAlpha())
5223     Иначе
5225       Возвращает (MaterialDomain == MD_DeferredDecal || MaterialDomain == MD_Surface || MaterialDomain == MD_Volume || MaterialDomain == MD_UI || IsPostProcessMaterialOutputingAlpha())
5229   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, ShadingModel))
5232     Возвращает (!bSubstrateEnabled || bSubstrateHiddenMaterialAssetConversion) && (MaterialDomain == MD_Surface || MaterialDomain == MD_Volume)
5235   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bIsThinSurface))
5237     Возвращает bSubstrateEnabled && MaterialDomain == MD_Surface
5240   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
5247   Объявляет — else if (FCString::Strncmp(*PropertyName, TEXT("bUsedWith"), 9) == 0)
5249   Возвращает MaterialDomain == MD_DeferredDecal || MaterialDomain == MD_Surface || MaterialDomain == MD_Volume
5251   Объявляет — else if (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bUsesDistortion))
5253   Возвращает MaterialDomain == MD_DeferredDecal || MaterialDomain == MD_Surface
5255   Объявляет — else if (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, RefractionDepthBias))
5257   Возвращает EditorOnly->Refraction.IsConnected()
5260   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, RefractionCoverageMode))
5262     Возвращает bSubstrateEnabled && !bSubstrateHiddenMaterialAssetConversion
5265   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bHasPixelAnimation))
5267     Возвращает MaterialDomain == MD_Surface && IsOpaqueOrMaskedBlendMode(BlendMode)
5270   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucencyPass) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bEnableResponsiveAA) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bScreenSpaceReflections) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bContactShadows) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bDisableDepthTest) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bUseTranslucencyVertexFog) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bComputeFogPerPixel) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bOutputTranslucentVelocity) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bIsTranslucencyVelocityFromDepth))
5280     Возвращает MaterialDomain != MD_DeferredDecal && IsTranslucentBlendMode(BlendMode)
5283   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bApplyCloudFogging))
5285     Объявляет — const bool bApplyFogging = bUseTranslucencyVertexFog;
5286     Возвращает bApplyFogging && MaterialDomain != MD_DeferredDecal && IsTranslucentBlendMode(BlendMode)
5289   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, bIsSky))
5291     Возвращает (!bSubstrateEnabled && (MaterialDomain != MD_DeferredDecal && GetShadingModels().IsUnlit() && !IsTranslucentBlendMode(BlendMode))) || (bSubstrateEnabled && (MaterialDomain != MD_DeferredDecal && !IsTranslucentBlendMode(BlendMode)))
5295   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucencyLightingMode) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucencyDirectionalLightingIntensity) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucentShadowDensityScale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucentSelfShadowDensityScale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucentSelfShadowSecondDensityScale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucentSelfShadowSecondOpacity) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucentBackscatteringExponent) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucentMultipleScatteringExtinction) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, TranslucentShadowStartOffset))
5305     Возвращает (!bSubstrateEnabled && (MaterialDomain != MD_DeferredDecal && IsTranslucentBlendMode(BlendMode) && GetShadingModels().IsLit())) || (bSubstrateEnabled && (MaterialDomain != MD_DeferredDecal && IsTranslucentBlendMode(BlendMode)))
5309   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterial, SubsurfaceProfile))
5311     Возвращает MaterialDomain == MD_Surface && UseSubsurfaceProfile(ShadingModels) && IsOpaqueOrMaskedBlendMode(BlendMode)
5314   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassMaterialInterfaceSettings, bCastShadowAsMasked))
5316     Возвращает !IsOpaqueBlendMode(BlendMode) && BlendMode != BLEND_Modulate
5320 Возвращает true
```

<a id="sym-1333957"></a>

## UMaterial::Modify

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5323 · function

```
bool UMaterial::Modify(bool bAlwaysMarkDirty)
```

AST · строки 5323–5331

```
5325 Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
5326 Если (EditorOnly)
5328   Вызывает EditorOnly->Modify(bAlwaysMarkDirty)
5330 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1333958"></a>

## UMaterial::PreEditChange

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5333 · function

```
void UMaterial::PreEditChange(FProperty * PropertyThatChanged)
```

Передаёт управление Super::PreEditChange с аргументами PropertyThatChanged. Сам вызов записан как отдельная инструкция.

AST · строки 5333–5336

```
5335 Вызывает Super::PreEditChange(PropertyThatChanged)
```

<a id="sym-1333959"></a>

## UMaterial::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5338 · function

```
void UMaterial::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Возвращает результат PostEditChangePropertyInternal с аргументами PropertyChangedEvent, EPostEditChangeEffectOnShaders::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5338–5341

```
5340 Возвращает PostEditChangePropertyInternal(PropertyChangedEvent, EPostEditChangeEffectOnShaders::Default)
```

<a id="sym-1333960"></a>

## IsMaterialAlreadyConvertedToSubstrate

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5343 · function

```
bool IsMaterialAlreadyConvertedToSubstrate(const UMaterial * InMaterial,const UMaterialEditorOnlyData * InEditorOnly)
```

AST · строки 5343–5348

```
5345 Возвращает InEditorOnly->FrontMaterial.IsConnected() || InMaterial->HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionSubstrateBSDF>()
```

<a id="sym-1333961"></a>

## ShouldAllowSubstrateReset

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5350 · function

```
bool ShouldAllowSubstrateReset(const UMaterialEditorOnlyData * EditorOnly)
```

AST · строки 5350–5354

```
5353 Возвращает !Substrate::IsHiddenMaterialAssetConversionEnabled() || (EditorOnly && EditorOnly->FrontMaterial.IsConnected())
```

<a id="sym-1333962"></a>

## UMaterial::PostEditChangePropertyInternal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5356 · function

```
void UMaterial::PostEditChangePropertyInternal(FPropertyChangedEvent & PropertyChangedEvent,const EPostEditChangeEffectOnShaders EffectOnShaders)
```

AST · строки 5356–5450

```
5361 Вызывает FlushRenderingCommands()
5363 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
5365 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
5368 Вызывает CancelOutstandingCompilation()
5370 Объявляет — const UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
5372 Если (Substrate::IsSubstrateEnabled() && ShouldAllowSubstrateReset(EditorOnly))
5375   Объявляет — const bool bResetConversionVersion = PropertyThatChanged != nullptr || PropertyChangedEvent.ChangeType != EPropertyChangeType::Unspecified;
5376   Если (bResetConversionVersion && EditorOnly)
5378     Вызывает GetEditorOnlyData()->ResetSubstrateConversionVersion()
5385   Если (!IsMaterialAlreadyConvertedToSubstrate(this, EditorOnly))
5387     Вызывает ConvertMaterialToSubstrateMaterial(false /*bAllowEmptyMaterialUpdate*/)
5392 Записывает в bUsesDistortion значение RefractionMethod != RM_None
5395 Если (!Substrate::IsSubstrateEnabled() && BlendMode == BLEND_TranslucentColoredTransmittance)
5397   Записывает в BlendMode значение BLEND_Translucent
5400 Объявляет — bool bRequiresCompilation = true;
5401 Если ( PropertyThatChanged )
5404   Если (PropertyThatChanged->GetName() == TEXT("PhysMaterial") || PropertyThatChanged->GetName() == TEXT("PhysMaterialMask") || PropertyThatChanged->GetName() == TEXT("PhysicalMaterialMap"))
5406     Записывает в bRequiresCompilation значение false
5410 Записывает в TranslucencyDirectionalLightingIntensity значение FMath::Clamp(TranslucencyDirectionalLightingIntensity, .1f, 10.0f)
5413 Если ( PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate || PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive )
5415   Записывает в bRequiresCompilation значение false
5418 Если (bRequiresCompilation)
5420   Вызывает UpdateCachedExpressionData()
5423   Объявляет — const bool bRegenerateId = PropertyChangedEvent.ChangeType != EPropertyChangeType::Redirected && EffectOnShaders != EPostEditChangeEffectOnShaders::DoesNotInvalidate;
5424   Вызывает CacheResourceShadersForRendering(bRegenerateId, EMaterialShaderPrecompileMode::None)
5427   Если (GIsEditor)
5429     Вызывает UpdateLightmassTextureTracking()
5435   Если (!bIsPreviewMaterial && !bIsFunctionPreviewMaterial && !bIsMaterialEditorStatsMaterial)
5437     Объявляет — FGlobalComponentRecreateRenderStateContext RecreateComponentsRenderState;
5442 Вызывает PropagateDataToMaterialProxy()
5446 Если (PropertyThatChanged && MaterialGraph)
5448   Вызывает MaterialGraph->RebuildGraph()
```

<a id="sym-1333963"></a>

## UMaterial::AddExpressionParameter

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5452 · function

```
bool UMaterial::AddExpressionParameter(UMaterialExpression * Expression,TMap<FName,TArray<UMaterialExpression * >> & ParameterTypeMap)
```

AST · строки 5452–5466

```
5454 Если (Expression && Expression->HasAParameterName())
5456   Объявляет — const FName ParameterName = Expression->GetParameterName();
5457   Объявляет — TArray<UMaterialExpression*>* ExpressionList = ParameterTypeMap.Find(ParameterName);
5458   Если (!ExpressionList)
5460     Записывает в ExpressionList значение &ParameterTypeMap.Add(ParameterName, TArray<UMaterialExpression*>())
5462   Вызывает ExpressionList->Add(Expression)
5463   Возвращает true
5465 Возвращает false
```

<a id="sym-1333964"></a>

## UMaterial::RemoveExpressionParameter

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5468 · function

```
bool UMaterial::RemoveExpressionParameter(UMaterialExpression * Expression)
```

AST · строки 5468–5480

```
5470 Если (Expression && Expression->HasAParameterName())
5472   Объявляет — const FName ParameterName = Expression->GetParameterName();
5473   Объявляет — TArray<UMaterialExpression*>* ExpressionList = EditorParameters.Find(ParameterName);
5474   Если (ExpressionList)
5476     Возвращает ExpressionList->Remove(Expression) > 0
5479 Возвращает false
```

<a id="sym-1333965"></a>

## UMaterial::IsParameter

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5482 · function

```
bool UMaterial::IsParameter(const UMaterialExpression * Expression)
```

Возвращает результат Expression->HasAParameterName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5482–5485

```
5484 Возвращает Expression->HasAParameterName()
```

<a id="sym-1333966"></a>

## UMaterial::IsDynamicParameter

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5487 · function

```
bool UMaterial::IsDynamicParameter(const UMaterialExpression * Expression)
```

AST · строки 5487–5495

```
5489 Если (Expression->IsA(UMaterialExpressionDynamicParameter::StaticClass()))
5491   Возвращает true
5494 Возвращает false
```

<a id="sym-1333967"></a>

## UMaterial::BuildEditorParameterList

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5497 · function

```
void UMaterial::BuildEditorParameterList()
```

AST · строки 5497–5504

```
5499 Вызывает EditorParameters.Empty()
5500 Перебор — for(UMaterialExpression* Expression : GetExpressions())
5502   Вызывает AddExpressionParameter(Expression, EditorParameters)
```

<a id="sym-1333968"></a>

## UMaterial::HasDuplicateParameters

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5506 · function

```
bool UMaterial::HasDuplicateParameters(const UMaterialExpression * Expression)
```

AST · строки 5506–5526

```
5508 Объявляет — FName ExpressionName;
5509 Если (GetExpressionParameterName(Expression, ExpressionName))
5511   Объявляет — const TArray<UMaterialExpression*>* ExpressionList = EditorParameters.Find(ExpressionName);
5512   Если (ExpressionList)
5514     Объявляет — const EMaterialParameterType ParameterType = Expression->GetParameterType();
5515     Перебор — for (UMaterialExpression* CurNode : *ExpressionList)
5517       Если (CurNode != Expression && CurNode->GetParameterType() == ParameterType)
5519         Возвращает true
5525 Возвращает false
```

<a id="sym-1333969"></a>

## UMaterial::HasDuplicateDynamicParameters

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5528 · function

```
bool UMaterial::HasDuplicateDynamicParameters(const UMaterialExpression * InExpression)
```

AST · строки 5528–5543

```
5530 Объявляет — const UMaterialExpressionDynamicParameter* DynParam = Cast<UMaterialExpressionDynamicParameter>(InExpression);
5531 Если (DynParam)
5533   Перебор — for (UMaterialExpression* Expression : GetExpressions())
5535     Объявляет — UMaterialExpressionDynamicParameter* CheckDynParam = Cast<UMaterialExpressionDynamicParameter>(Expression);
5536     Если (CheckDynParam != InExpression)
5538       Возвращает true
5542 Возвращает false
```

<a id="sym-1333970"></a>

## UMaterial::UpdateExpressionDynamicParameters

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5545 · function

```
void UMaterial::UpdateExpressionDynamicParameters(const UMaterialExpression * InExpression)
```

AST · строки 5545–5559

```
5547 Объявляет — const UMaterialExpressionDynamicParameter* DynParam = Cast<UMaterialExpressionDynamicParameter>(InExpression);
5548 Если (DynParam)
5550   Перебор — for (UMaterialExpression* Expression : GetExpressions())
5552     Объявляет — UMaterialExpressionDynamicParameter* CheckParam = Cast<UMaterialExpressionDynamicParameter>(Expression);
5553     Если (CheckParam && CheckParam->CopyDynamicParameterProperties(DynParam))
5555       Вызывает CheckParam->GraphNode->ReconstructNode()
```

<a id="sym-1333971"></a>

## UMaterial::PropagateExpressionParameterChanges

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5561 · function

```
void UMaterial::PropagateExpressionParameterChanges(const UMaterialExpression * Parameter)
```

AST · строки 5561–5568

```
5563 Объявляет — FMaterialParameterMetadata Meta;
5564 Если (Parameter->GetParameterValue(Meta))
5566   Вызывает PropagateExpressionParameterChanges(Parameter->GetParameterName(), Meta)
```

<a id="sym-1333972"></a>

## UMaterial::PropagateExpressionParameterChanges

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5570 · function

```
void UMaterial::PropagateExpressionParameterChanges(const FName & ParameterName,const FMaterialParameterMetadata & Meta)
```

AST · строки 5570–5586

```
5572 Объявляет — TArray<UMaterialExpression*>* ExpressionList = EditorParameters.Find(ParameterName);
5573 Если (ExpressionList && ExpressionList->Num() > 1)
5575   Перебор — for (UMaterialExpression* Expression : *ExpressionList)
5577     Объявляет — const EMaterialExpressionSetParameterValueFlags Flags = EMaterialExpressionSetParameterValueFlags::NoUpdateExpressionGuid | EMaterialExpressionSetParameterValueFlags::AssignGroupAndSortPriority;
5578     Если (Expression->SetParameterValue(ParameterName, Meta, Flags))
5580       Вызывает Expression->Modify()
5581       Записывает в Expression->Desc значение Meta.Description
5582       Вызывает Expression->GraphNode->OnUpdateCommentText(Meta.Description)
```

<a id="sym-1333973"></a>

## UMaterial::UpdateExpressionParameterName

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5588 · function

```
void UMaterial::UpdateExpressionParameterName(UMaterialExpression * Expression)
```

AST · строки 5588–5603

```
5590 Цикл — for(TMap<FName, TArray<UMaterialExpression*> >::TIterator Iter(EditorParameters); Iter; ++Iter)
5592   Если (Iter.Value().Remove(Expression) > 0)
5594     Если (Iter.Value().Num() == 0)
5596       Вызывает EditorParameters.Remove(Iter.Key())
5599     Вызывает AddExpressionParameter(Expression, EditorParameters)
5600     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1333974"></a>

## UMaterial::RebuildShadingModelField

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 5605 · function

```
void UMaterial::RebuildShadingModelField()
```

AST · строки 5605–6018

```
5607 Вызывает ShadingModels.ClearShadingModels()
5608 Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
5610 Если (Substrate::IsSubstrateEnabled() && EditorOnly->FrontMaterial.IsConnected())
5612   Объявляет — FSubstrateMaterialInfo SubstrateMaterialInfo = GetSubstrateMaterialInfo(EditorOnly);
5613   Вызывает UpdatePropertyConnectedMask(SubstrateMaterialInfo, this->CachedExpressionData.Get())
5615   Ветка препроцессора — #if WITH_EDITOR
5616     Объявляет — extern bool IsPreviewUnlitMaterial(const UMaterial * InMaterial);
5617     Объявляет — const bool bIsMaterialFunctionPreview = IsPreviewUnlitMaterial(this);
5618     Ветка препроцессора — #else
5619       Объявляет — const bool bIsMaterialFunctionPreview = false;
5622   Если (SubstrateMaterialInfo.IsValid() && SubstrateMaterialInfo.GetSubstrateTreeOutOfStackDepthOccurred())
5624     Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_Unlit)
5625     Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5626     Записывает в ShadingModel значение MSM_Unlit
5627     Вызывает ShadingModels.AddShadingModel(MSM_Unlit)
5628     Вызывает CancelOutstandingCompilation()
5629     Вызывает UE_LOGF(LogMaterial, Error, "%ls: Substrate - Cyclic graph detected when we only support acyclic graph.", *GetName())
5630     Завершает вызов без значения
5633   Объявляет — bool bSanitizeMaterial = false;
5634   Если (!SubstrateMaterialInfo.IsValid() && !SubstrateMaterialInfo.HasShadingModelFromExpression() )
5636     Записывает в bSanitizeMaterial значение true
5637     Вызывает UE_LOGF(LogMaterial, Error, "%ls: Material information is invalid.", *GetName())
5640   Если (SubstrateMaterialInfo.HasShadingModel(SSM_Decal))
5644     Вызывает SubstrateMaterialInfo.SetShadingModelFromExpression(false)
5647   Если (SubstrateMaterialInfo.CountShadingModels() > 1)
5649     Если (SubstrateMaterialInfo.HasShadingModelFromExpression())
5651       Если (BlendMode == EBlendMode::BLEND_Opaque || BlendMode == EBlendMode::BLEND_Masked)
5655       Иначе
5658         Записывает в bSanitizeMaterial значение true
5661     Иначе
5661       Если (SubstrateMaterialInfo.CountShadingModels() == 2 && SubstrateMaterialInfo.HasShadingModel(ESubstrateShadingModel::SSM_DefaultLit) && SubstrateMaterialInfo.HasShadingModel(ESubstrateShadingModel::SSM_SubsurfaceMFP))
5663         Если (BlendMode == EBlendMode::BLEND_Opaque || BlendMode == EBlendMode::BLEND_Masked)
5665           Вызывает SubstrateMaterialInfo.SetSingleShadingModel(SSM_SubsurfaceMFP)
5667         Иначе
5669           Записывает в bSanitizeMaterial значение true
5672       Иначе
5672         Если (SubstrateMaterialInfo.CountShadingModels() == 2 && SubstrateMaterialInfo.HasShadingModel(ESubstrateShadingModel::SSM_DefaultLit) && SubstrateMaterialInfo.HasShadingModel(ESubstrateShadingModel::SSM_SubsurfaceProfile))
5674           Если (BlendMode == EBlendMode::BLEND_Opaque || BlendMode == EBlendMode::BLEND_Masked)
5676             Вызывает SubstrateMaterialInfo.SetSingleShadingModel(SSM_SubsurfaceProfile)
5678           Иначе
5680             Записывает в bSanitizeMaterial значение true
5683         Иначе
5683           Если (SubstrateMaterialInfo.CountShadingModels() > 1 && SubstrateMaterialInfo.HasShadingModel(ESubstrateShadingModel::SSM_SubsurfaceMFP))
5687             Если (BlendMode == EBlendMode::BLEND_Opaque || BlendMode == EBlendMode::BLEND_Masked)
5691               Вызывает SubstrateMaterialInfo.SetSingleShadingModel(SSM_SubsurfaceMFP)
5693             Иначе
5696               Записывает в bSanitizeMaterial значение true
5699           Иначе
5699             Если (SubstrateMaterialInfo.CountShadingModels() > 1 && SubstrateMaterialInfo.HasShadingModel(ESubstrateShadingModel::SSM_SubsurfaceProfile))
5703               Если (BlendMode == EBlendMode::BLEND_Opaque || BlendMode == EBlendMode::BLEND_Masked)
5707                 Вызывает SubstrateMaterialInfo.SetSingleShadingModel(SSM_SubsurfaceProfile)
5709               Иначе
5712                 Записывает в bSanitizeMaterial значение true
5715             Иначе
5715               Если (SubstrateMaterialInfo.CountShadingModels() == 2 && SubstrateMaterialInfo.HasShadingModel(ESubstrateShadingModel::SSM_Decal))
5718                 Если (MaterialDomain != MD_DeferredDecal || !SubstrateMaterialInfo.HasShadingModel(SSM_DefaultLit))
5720                   Записывает в bSanitizeMaterial значение true
5724                 Если (!(IsTranslucentOnlyBlendMode(BlendMode) || BlendMode == BLEND_AlphaComposite || IsModulateBlendMode(BlendMode)))
5726                   Записывает в bSanitizeMaterial значение true
5729               Иначе
5729                 Если (SubstrateMaterialInfo.CountShadingModels() > 1 && MaterialDomain == MD_Surface)
5732                   Если (BlendMode == EBlendMode::BLEND_Opaque || BlendMode == EBlendMode::BLEND_Masked)
5734                     Вызывает SubstrateMaterialInfo.SetSingleShadingModel(SSM_DefaultLit)
5736                   Иначе
5739                     Записывает в bSanitizeMaterial значение true
5742                 Иначе
5745                   Записывает в bSanitizeMaterial значение true
5746                   Вызывает UE_LOGF(LogMaterial, Error, "%ls: Material has more than a single material represented.", *GetName())
5750   Если ((SubstrateMaterialInfo.HasOnlyShadingModel(SSM_SubsurfaceMFP) || SubstrateMaterialInfo.HasOnlyShadingModel(SSM_SubsurfaceProfile)) && (BlendMode != EBlendMode::BLEND_Opaque && BlendMode != EBlendMode::BLEND_Masked))
5754     Записывает в bSanitizeMaterial значение true
5757   Если (bSanitizeMaterial)
5759     Объявляет — const FSubstrateMaterialInfo PreSanitizeSubstrateMaterialInfo = SubstrateMaterialInfo;
5760     Записывает в SubstrateMaterialInfo значение FSubstrateMaterialInfo()
5761     Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_DefaultLit)
5763     Если (MaterialDomain == MD_DeferredDecal || PreSanitizeSubstrateMaterialInfo.HasShadingModel(SSM_Decal))
5765       Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_Decal)
5767     Иначе
5767       Если (MaterialDomain == MD_LightFunction)
5769         Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_LightFunction)
5771       Иначе
5771         Если (MaterialDomain == MD_Volume)
5773           Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_VolumetricFogCloud)
5775         Иначе
5775           Если (MaterialDomain == MD_PostProcess)
5777             Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_PostProcess)
5779           Иначе
5779             Если (MaterialDomain == MD_UI)
5781               Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_UI)
5783             Иначе
5783               Если (MaterialDomain == MD_RuntimeVirtualTexture)
5787               Иначе
5787                 Если (MaterialDomain == MD_Surface)
5794   Если (SubstrateMaterialInfo.HasShadingModelFromExpression())
5796     Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5797     Записывает в ShadingModel значение MSM_FromMaterialExpression
5800     Объявляет — TArray<UMaterialExpressionShadingModel*> ShadingModelExpressions;
5801     Вызывает GetAllExpressionsInMaterialAndFunctionsOfType(ShadingModelExpressions)
5803     Перебор — for (UMaterialExpressionShadingModel* MatExpr : ShadingModelExpressions)
5806       Если (MatExpr->ShadingModel < MSM_NUM)
5808         Вызывает ShadingModels.AddShadingModel(MatExpr->ShadingModel)
5809         Вызывает AddSurfaceSubstrateShadingModelFromMaterialShadingModel(SubstrateMaterialInfo, MatExpr->ShadingModel)
5814     Если (!ShadingModels.IsValid())
5816       Вызывает ShadingModels.AddShadingModel(MSM_DefaultLit)
5817       Вызывает AddSurfaceSubstrateShadingModelFromMaterialShadingModel(SubstrateMaterialInfo, MSM_DefaultLit)
5821   Иначе
5823     Если (bIsMaterialFunctionPreview)
5826       Записывает в ShadingModel значение MSM_Unlit
5829     Иначе
5829       Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_Unlit))
5831         Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5832         Записывает в ShadingModel значение MSM_Unlit
5834       Иначе
5834         Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_DefaultLit))
5836           Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5837           Записывает в ShadingModel значение MSM_DefaultLit
5839         Иначе
5839           Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_SubsurfaceProfile) || SubstrateMaterialInfo.HasOnlyShadingModel(SSM_SubsurfaceMFP))
5841             Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5842             Записывает в ShadingModel значение MSM_SubsurfaceProfile
5843             Если (BlendMode != EBlendMode::BLEND_Opaque && BlendMode != EBlendMode::BLEND_Masked)
5845               Вызывает UE_LOGF(LogMaterial, Error, "%ls: Material has subsurface data, and its blending mode is not set to Opaque or Masked. Forcing blend mode to Opaque.", *GetName())
5846               Записывает в BlendMode значение EBlendMode::BLEND_Opaque
5849           Иначе
5849             Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_SubsurfaceWrap))
5851               Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5852               Записывает в ShadingModel значение MSM_Subsurface
5855             Иначе
5855               Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_SubsurfaceThinTwoSided))
5857                 Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5858                 Записывает в ShadingModel значение MSM_TwoSidedFoliage
5860               Иначе
5860                 Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_ThinTranslucent))
5862                   Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5863                   Записывает в ShadingModel значение MSM_ThinTranslucent
5865                 Иначе
5865                   Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_VolumetricFogCloud))
5867                     Записывает в MaterialDomain значение EMaterialDomain::MD_Volume
5869                     Объявляет — TArray<UMaterialExpressionSubstrateVolumetricFogCloudBSDF*> ShadingModelExpressions;
5870                     Вызывает GetAllExpressionsInMaterialAndFunctionsOfType(ShadingModelExpressions)
5871                     Если (ShadingModelExpressions.Num() > 0)
5874                       Объявляет — UMaterialExpressionSubstrateVolumetricFogCloudBSDF* MatExpr = ShadingModelExpressions[0];
5875                       Записывает в ShadingModel значение MatExpr->bEmissiveOnly ? MSM_Unlit : MSM_DefaultLit
5877                     Записывает в BlendMode значение EBlendMode::BLEND_Additive
5879                   Иначе
5879                     Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_Hair))
5881                       Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5882                       Записывает в ShadingModel значение MSM_Hair
5884                     Иначе
5884                       Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_Eye))
5886                         Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5887                         Записывает в ShadingModel значение MSM_Eye
5889                       Иначе
5889                         Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_Cloth))
5891                           Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5892                           Записывает в ShadingModel значение MSM_Cloth
5894                         Иначе
5894                           Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_ClearCoat))
5896                             Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5897                             Записывает в ShadingModel значение MSM_ClearCoat
5899                           Иначе
5899                             Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_SingleLayerWater))
5901                               Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5902                               Записывает в ShadingModel значение MSM_SingleLayerWater
5903                               Если (BlendMode != EBlendMode::BLEND_Opaque && BlendMode != EBlendMode::BLEND_Masked)
5905                                 Записывает в BlendMode значение EBlendMode::BLEND_Opaque
5908                             Иначе
5908                               Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_Toon))
5910                                 Записывает в MaterialDomain значение EMaterialDomain::MD_Surface
5911                                 Записывает в ShadingModel значение MSM_DefaultLit
5913                               Иначе
5913                                 Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_LightFunction))
5915                                   Записывает в MaterialDomain значение EMaterialDomain::MD_LightFunction
5916                                   Записывает в ShadingModel значение MSM_Unlit
5917                                   Записывает в BlendMode значение EBlendMode::BLEND_Opaque
5919                                 Иначе
5919                                   Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_PostProcess))
5921                                     Записывает в MaterialDomain значение EMaterialDomain::MD_PostProcess
5922                                     Записывает в ShadingModel значение MSM_Unlit
5925                                     Если (!IsPostProcessMaterialOutputingAlpha())
5927                                       Записывает в BlendMode значение BLEND_Opaque
5930                                   Иначе
5930                                     Если (SubstrateMaterialInfo.HasOnlyShadingModel(SSM_UI))
5932                                       Записывает в MaterialDomain значение EMaterialDomain::MD_UI
5933                                       Записывает в ShadingModel значение MSM_Unlit
5935                                     Иначе
5935                                       Если (SubstrateMaterialInfo.HasShadingModel(SSM_Decal))
5938                                         Записывает в MaterialDomain значение EMaterialDomain::MD_DeferredDecal
5939                                         Записывает в ShadingModel значение MSM_DefaultLit
5941                                         Если (!(IsTranslucentOnlyBlendMode(BlendMode) || BlendMode == BLEND_AlphaComposite || IsModulateBlendMode(BlendMode)))
5943                                           Записывает в BlendMode значение BLEND_TranslucentGreyTransmittance
5948     Вызывает ShadingModels.AddShadingModel(ShadingModel)
5952   Записывает в SubsurfaceProfile значение nullptr
5953   Если ((SubstrateMaterialInfo.HasShadingModel(SSM_Eye) || SubstrateMaterialInfo.HasShadingModel(SSM_SubsurfaceProfile)) && SubstrateMaterialInfo.CountSubsurfaceProfiles() > 0)
5955     Записывает в SubsurfaceProfile значение SubstrateMaterialInfo.GetSubsurfaceProfile(0)
5959   Вызывает SubsurfaceProfiles.SetNum(SubstrateMaterialInfo.CountSubsurfaceProfiles())
5960   Цикл — for (int32 It = 0, Count = SubstrateMaterialInfo.CountSubsurfaceProfiles(); It < Count; ++It)
5962     Записывает в SubsurfaceProfiles[It] значение SubstrateMaterialInfo.GetSubsurfaceProfile(It)
5966   Вызывает SpecularProfiles.SetNum(SubstrateMaterialInfo.CountSpecularProfiles())
5967   Цикл — for (int32 It = 0, Count = SubstrateMaterialInfo.CountSpecularProfiles(); It<Count; ++It)
5969     Записывает в SpecularProfiles[It] значение SubstrateMaterialInfo.GetSpecularProfile(It)
5973   Вызывает ToonProfiles.SetNum(SubstrateMaterialInfo.CountToonProfiles())
5974   Цикл — for (int32 It = 0, Count = SubstrateMaterialInfo.CountToonProfiles(); It<Count; ++It)
5976     Записывает в ToonProfiles[It] значение SubstrateMaterialInfo.GetToonProfile(It)
5981 Иначе
5981   Если (ShadingModel == MSM_FromMaterialExpression)
5983     Объявляет — TArray<UMaterialExpressionShadingModel*> ShadingModelExpressions;
5984     Вызывает GetAllExpressionsInMaterialAndFunctionsOfType(ShadingModelExpressions)
5986     Записывает в ShadingModel значение MSM_FromMaterialExpression
5988     Перебор — for (UMaterialExpressionShadingModel* MatExpr : ShadingModelExpressions)
5991       Если (MatExpr->ShadingModel < MSM_NUM)
5993         Вызывает ShadingModels.AddShadingModel(MatExpr->ShadingModel)
5998     Если (!ShadingModels.IsValid())
6000       Вызывает ShadingModels.AddShadingModel(MSM_DefaultLit)
6003   Иначе
6006     Вызывает ShadingModels.AddShadingModel(ShadingModel)
6009 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6011   Объявляет — auto ShadingModelToStringLambda = [](EMaterialShadingModel InShadingModel) -> FString { return StaticEnum<EMaterialShadingModel>()->GetDisplayNameTextByValue(InShadingModel).ToString(); };
6016   Записывает в UsedShadingModels значение GetShadingModelFieldString(ShadingModels, FShadingModelToStringDelegate::CreateLambda(ShadingModelToStringLambda), " | ")
```

<a id="sym-1333975"></a>

## UMaterial::RebuildShadingModelField::__anon2a9f60581502

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6013 · function

```
FString UMaterial::RebuildShadingModelField::__anon2a9f60581502(EMaterialShadingModel InShadingModel)
```

Лямбда AST · строки 6013–6015

```
6012 Захват лямбды — []
6014 Возвращает StaticEnum<EMaterialShadingModel>()->GetDisplayNameTextByValue(InShadingModel).ToString()
```

<a id="sym-1333976"></a>

## UMaterial::GetExpressionParameterName

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6020 · function

```
bool UMaterial::GetExpressionParameterName(const UMaterialExpression * Expression,FName & OutName)
```

AST · строки 6020–6029

```
6022 Объявляет — bool bRet = false;
6023 Если (Expression->HasAParameterName())
6025   Записывает в OutName значение Expression->GetParameterName()
6026   Записывает в bRet значение true
6028 Возвращает bRet
```

<a id="sym-1333977"></a>

## UMaterial::BeginDestroy

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6032 · function

```
void UMaterial::BeginDestroy()
```

AST · строки 6032–6078

```
6034 Объявляет — TArray<TRefCountPtr<FMaterialResource>> ResourcesToDestroy;
6035 Перебор — for (FMaterialResource* Resource : MaterialResources)
6037   Вызывает Resource->SetOwnerBeginDestroyed()
6038   Если (Resource->PrepareDestroy_GameThread())
6040     Вызывает ResourcesToDestroy.Add(Resource)
6044 Вызывает Super::BeginDestroy()
6046 Если (DefaultMaterialInstance || ResourcesToDestroy.Num() > 0)
6048   Записывает в ReleasedByRT значение false
6050   Вызывает ENQUEUE_RENDER_COMMAND(BeginDestroyCommand)( [ResourcesToDestroy = MoveTemp(ResourcesToDestroy), this](FRHICommandListImmediate& RHICmdList) mutable { FMaterialRenderProxy* LocalResource = DefaultMaterialInstance; if (LocalResource) { LocalResource->MarkForGarbageCollection(); LocalResource->ReleaseResource(); } for (FMaterialResource* Resource : ResourcesToDestroy) { Resource->PrepareDestroy_RenderThread(); } // Release the references before assigning the bool below. ResourcesToDestroy.Empty(); // And remove from deferred uniform expression cache queue if it's in that if (bCachingUniformExpressions) { LocalResource->CancelCacheUniformExpressions(); bCachingUniformExpressions = false; } ReleasedByRT = true; })
```

<a id="sym-1333978"></a>

## UMaterial::BeginDestroy::__anon2a9f60581602

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6052 · function

```
UMaterial::BeginDestroy::__anon2a9f60581602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 6052–6076

```
6051 Захват лямбды — [ResourcesToDestroy = MoveTemp(ResourcesToDestroy), this]
6053 Объявляет — FMaterialRenderProxy* LocalResource = DefaultMaterialInstance;
6054 Если (LocalResource)
6056   Вызывает LocalResource->MarkForGarbageCollection()
6057   Вызывает LocalResource->ReleaseResource()
6060 Перебор — for (FMaterialResource* Resource : ResourcesToDestroy)
6062   Вызывает Resource->PrepareDestroy_RenderThread()
6066 Вызывает ResourcesToDestroy.Empty()
6069 Если (bCachingUniformExpressions)
6071   Вызывает LocalResource->CancelCacheUniformExpressions()
6072   Записывает в bCachingUniformExpressions значение false
6075 Записывает в ReleasedByRT значение true
```

<a id="sym-1333979"></a>

## UMaterial::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6080 · function

```
bool UMaterial::IsReadyForFinishDestroy()
```

AST · строки 6080–6085

```
6082 Объявляет — bool bReady = Super::IsReadyForFinishDestroy();
6084 Возвращает bReady && ReleasedByRT
```

<a id="sym-1333980"></a>

## UMaterial::ReleaseResources

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6087 · function

```
void UMaterial::ReleaseResources()
```

AST · строки 6087–6106

```
6089 Перебор — for (FMaterialResource* Resource : MaterialResources)
6091   Операция — delete Resource
6093 Вызывает MaterialResources.Empty()
6095 Ветка препроцессора — #if WITH_EDITOR
6096   Если (!GExitPurge)
6098     Вызывает ClearAllCachedCookedPlatformData()
6101 Если (DefaultMaterialInstance)
6103   Вызывает DefaultMaterialInstance->GameThread_Destroy()
6104   Записывает в DefaultMaterialInstance значение nullptr
```

<a id="sym-1333981"></a>

## UMaterial::FinishDestroy

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6108 · function

```
void UMaterial::FinishDestroy()
```

AST · строки 6108–6113

```
6110 Вызывает ReleaseResources()
6112 Вызывает Super::FinishDestroy()
```

<a id="sym-1333982"></a>

## UMaterial::GetResourceSizeEx

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6115 · function

```
void UMaterial::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 6115–6128

```
6117 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
6119 Если (DefaultMaterialInstance)
6121   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(FDefaultMaterialInstance))
6124 Перебор — for (FMaterialResource* CurrentResource : MaterialResources)
6126   Вызывает CurrentResource->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1333983"></a>

## UMaterial::AddReferencedObjects

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6130 · function

```
void UMaterial::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 6130–6157

```
6132 Объявляет — UMaterial* This = CastChecked<UMaterial>(InThis);
6134 Перебор — for (FMaterialResource* CurrentResource : This->MaterialResources)
6136   Вызывает CurrentResource->AddReferencedObjects(Collector)
6139 Ветка препроцессора — #if WITH_EDITOR
6140   Перебор — for (TPair<const ITargetPlatform*, TArray<FMaterialResourceForCooking>>& It : This->CachedMaterialResourcesForCooking)
6142     Перебор — for (FMaterialResourceForCooking& CurrentResource : It.Value)
6144       Если (CurrentResource.Resource)
6146         Вызывает CurrentResource.Resource->AddReferencedObjects(Collector)
6152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6153   Вызывает Collector.AddReferencedObject(This->MaterialGraph, This)
6156 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1333984"></a>

## UMaterial::CanBeClusterRoot

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6159 · function

```
bool UMaterial::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6159–6162

```
6161 Возвращает true
```

<a id="sym-1333985"></a>

## UMaterial::GetAssetRegistryTags

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6164 · function

```
void UMaterial::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

Передаёт управление Super::GetAssetRegistryTags с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 6164–6167

```
6166 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1333986"></a>

## UMaterial::CancelOutstandingCompilation

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6170 · function

```
void UMaterial::CancelOutstandingCompilation()
```

AST · строки 6170–6179

```
6172 Цикл — for (int32 ShaderPlatformIndex = 0; ShaderPlatformIndex < EShaderPlatform::SP_NumPlatforms; ++ShaderPlatformIndex)
6174   Если (FMaterialResource* Res = GetMaterialResource((EShaderPlatform)ShaderPlatformIndex))
6176     Вызывает Res->CancelCompilation()
```

<a id="sym-1333987"></a>

## UMaterial::UpdateMaterialShaders

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6182 · function

```
void UMaterial::UpdateMaterialShaders(TArray<const FShaderType * > & ShaderTypesToFlush,TArray<const FShaderPipelineType * > & ShaderPipelineTypesToFlush,TArray<const FVertexFactoryType * > & VFTypesToFlush,EShaderPlatform ShaderPlatform)
```

AST · строки 6182–6242

```
6184 Объявляет — bool bAnyMaterialShaderTypes = VFTypesToFlush.Num() > 0 || ShaderPipelineTypesToFlush.Num() > 0;
6186 Если (!bAnyMaterialShaderTypes)
6188   Цикл — for (int32 TypeIndex = 0; TypeIndex < ShaderTypesToFlush.Num(); TypeIndex++)
6190     Если (ShaderTypesToFlush[TypeIndex]->GetMaterialShaderType() || ShaderTypesToFlush[TypeIndex]->GetMeshMaterialShaderType())
6192       Записывает в bAnyMaterialShaderTypes значение true
6193       Выходит из ближайшего цикла или switch — break;
6198 Если (bAnyMaterialShaderTypes)
6202   Объявляет — FMaterialUpdateContext UpdateContext(FMaterialUpdateContext::EOptions::Default, ShaderPlatform);
6204   Объявляет — int32 NumMaterials = 0;
6206   Цикл — for (TObjectIterator<UMaterial> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
6208     Операция — NumMaterials++
6211   Вызывает GWarn->StatusUpdate(0, NumMaterials, NSLOCTEXT("Material", "BeginAsyncMaterialShaderCompilesTask", "Kicking off async material shader compiles..."))
6213   Объявляет — int32 UpdateStatusDivisor = FMath::Max<int32>(NumMaterials / 20, 1);
6214   Объявляет — int32 MaterialIndex = 0;
6217   Цикл — for (TObjectIterator<UMaterial> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
6219     Объявляет — UMaterial* BaseMaterial = *It;
6220     Вызывает UpdateContext.AddMaterial(BaseMaterial)
6221     Вызывает BaseMaterial->CacheResourceShadersForRendering(false)
6224     Если (MaterialIndex % UpdateStatusDivisor == 0)
6226       Вызывает GWarn->UpdateProgress(MaterialIndex, NumMaterials)
6228     Операция — MaterialIndex++
6235   Ветка препроцессора — #if WITH_EDITOR
6239     Вызывает FMaterial::UpdateEditorLoadedMaterialResources(ShaderPlatform)
```

<a id="sym-1333988"></a>

## UMaterial::CompileMaterialsForRemoteRecompile

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6245 · function

```
void UMaterial::CompileMaterialsForRemoteRecompile(const TArray<UMaterialInterface * > & MaterialsToCompile,EShaderPlatform ShaderPlatform,ITargetPlatform * TargetPlatform,TMap<FString,TArray<TRefCountPtr<FMaterialShaderMap>>> & OutShaderMaps)
```

AST · строки 6245–6306

```
6251 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterial::CompileMaterialsForRemoteRecompile)
6254 Объявляет — TMap<FString, TArray<TRefCountPtr<FMaterialResource>> > CompilingResources;
6257 Цикл — for (int32 Index = 0; Index < MaterialsToCompile.Num(); Index++)
6260   Объявляет — UMaterialInterface* Material = MaterialsToCompile[Index];
6261   Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
6262   Объявляет — UMaterial* BaseMaterial = Cast<UMaterial>(Material);
6264   Объявляет — TArray<FMaterialResourceForCooking> ResourcesForCooking;
6265   Если (MaterialInstance && MaterialInstance->bHasStaticPermutationResource)
6267     Вызывает MaterialInstance->CacheResourceShadersForCooking(ShaderPlatform, ResourcesForCooking, EMaterialShaderPrecompileMode::Default, TargetPlatform, true /* Blocking */)
6270   Иначе
6270     Если (BaseMaterial)
6272       Вызывает BaseMaterial->CacheResourceShadersForCooking(ShaderPlatform, ResourcesForCooking, TargetPlatform, true /* Blocking */)
6276   Если (!ResourcesForCooking.IsEmpty())
6278     Объявляет — TArray<TRefCountPtr<FMaterialResource>>& ResourceArray = CompilingResources.Add(Material->GetPathName(), TArray<TRefCountPtr<FMaterialResource>>());
6280     Вызывает ResourceArray.Reserve(ResourcesForCooking.Num())
6281     Перебор — for (FMaterialResourceForCooking& ResourceForCooking : ResourcesForCooking)
6283       Вызывает ResourceArray.Add(MoveTemp(ResourceForCooking.Resource))
6289 Вызывает GShaderCompilingManager->FinishAllCompilation()
6293 Вызывает FlushRenderingCommands()
6295 Цикл — for(TMap<FString, TArray<TRefCountPtr<FMaterialResource>> >::TIterator It(CompilingResources); It; ++It)
6297   Объявляет — TArray<TRefCountPtr<FMaterialResource>>& ResourceArray = It.Value();
6298   Объявляет — TArray<TRefCountPtr<FMaterialShaderMap>>& OutShaderMapArray = OutShaderMaps.Add(It.Key(), TArray<TRefCountPtr<FMaterialShaderMap>>());
6300   Цикл — for (int32 Index = 0; Index < ResourceArray.Num(); Index++)
6302     Объявляет — TRefCountPtr<FMaterialResource> CurrentResource = MoveTemp(ResourceArray[Index]);
6303     Вызывает OutShaderMapArray.Add(CurrentResource->GetGameThreadShaderMap())
```

<a id="sym-1333989"></a>

## UMaterial::CompileODSCMaterialsForRemoteRecompile

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6308 · function

```
void UMaterial::CompileODSCMaterialsForRemoteRecompile(TArray<FODSCRequestPayload> ShadersToRecompile,TMap<FString,TArray<TRefCountPtr<class FMaterialShaderMap>>> & OutShaderMaps,TFunction<UMaterialInterface * (const FString &)> ODSCCustomLoadMaterial)
```

AST · строки 6308–6457

```
6311 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterial::CompileODSCMaterialsForRemoteRecompile)
6314 Объявляет — TMap<FString, TArray<FMaterialResource*> > CompilingResources;
6316 Если (ShadersToRecompile.Num())
6318   Вызывает UE_LOGF(LogShaders, Display, "Received %d shaders to compile.", ShadersToRecompile.Num())
6322 Операция — struct FShadersToCompile { EShaderPlatform ShaderPlatform; ERHIFeatureLevel::Type FeatureLevel; EMaterialQualityLevel::Type QualityLevel; TArray<const FVertexFactoryType*> VFTypes; TArray<const FShaderPipelineType*> PipelineTypes; TArray<const FShaderType*> ShaderTypes; FString OriginalMaterialName; }
6332 Объявляет — TMap<UMaterialInterface*, FShadersToCompile> CoalescedShadersToCompile;
6334 Объявляет — TSet<FString> MaterialsFailingToLoad;
6335 Перебор — for (const FODSCRequestPayload& payload : ShadersToRecompile)
6337   Вызывает UE_LOGF(LogShaders, Verbose, "")
6338   Вызывает UE_LOGF(LogShaders, Verbose, "Material:    %ls ", *payload.MaterialName)
6340   Объявляет — UMaterialInterface* MaterialInterface = nullptr;
6341   Если (ODSCCustomLoadMaterial)
6343     Записывает в MaterialInterface значение ODSCCustomLoadMaterial(payload.MaterialName)
6345   Иначе
6347     Записывает в MaterialInterface значение LoadObject<UMaterialInterface>(nullptr, *payload.MaterialName)
6350   Если (!MaterialInterface)
6352     Вызывает MaterialsFailingToLoad.Add(payload.MaterialName)
6355   Если (MaterialInterface)
6357     Объявляет — FShadersToCompile& Shaders = CoalescedShadersToCompile.FindOrAdd(MaterialInterface);
6358     Объявляет — const FVertexFactoryType* VFType = FVertexFactoryType::GetVFByName(payload.VertexFactoryName);
6359     Объявляет — const FShaderPipelineType* PipelineType = FShaderPipelineType::GetShaderPipelineTypeByName(payload.PipelineName);
6361     Записывает в Shaders.ShaderPlatform значение payload.ShaderPlatform
6362     Записывает в Shaders.FeatureLevel значение payload.FeatureLevel
6363     Записывает в Shaders.QualityLevel значение payload.QualityLevel
6364     Записывает в Shaders.OriginalMaterialName значение payload.MaterialName
6366     Если (VFType)
6368       Вызывает UE_LOGF(LogShaders, Verbose, "VF Type:     %ls ", *payload.VertexFactoryName)
6371     Если (PipelineType)
6373       Вызывает UE_LOGF(LogShaders, Verbose, "Pipeline Type: %ls", *payload.PipelineName)
6375       Вызывает Shaders.VFTypes.Add(VFType)
6376       Вызывает Shaders.PipelineTypes.Add(PipelineType)
6377       Вызывает Shaders.ShaderTypes.Add(nullptr)
6379     Иначе
6381       Перебор — for (const FString& ShaderTypeName : payload.ShaderTypeNames)
6383         Объявляет — const FShaderType* ShaderType = FShaderType::GetShaderTypeByName(*ShaderTypeName);
6384         Если (ShaderType)
6386           Вызывает UE_LOGF(LogShaders, Verbose, "\tShader Type: %ls", *ShaderTypeName)
6388           Вызывает Shaders.VFTypes.Add(VFType)
6389           Вызывает Shaders.PipelineTypes.Add(nullptr)
6390           Вызывает Shaders.ShaderTypes.Add(ShaderType)
6398 Перебор — for (const auto& Entry : CoalescedShadersToCompile)
6400   Объявляет — UMaterialInterface* MaterialInterface = Entry.Key;
6401   Объявляет — const FShadersToCompile& Shaders = Entry.Value;
6402   Вызывает MaterialInterface->CacheGivenTypesForCooking(Shaders.ShaderPlatform, Shaders.FeatureLevel, Shaders.QualityLevel, Shaders.VFTypes, Shaders.PipelineTypes, Shaders.ShaderTypes)
6406 Перебор — for (const auto& Entry : CoalescedShadersToCompile)
6408   Объявляет — UMaterialInterface* MaterialInterface = Entry.Key;
6409   Объявляет — const FShadersToCompile& Shaders = Entry.Value;
6411   Объявляет — TArray<FMaterialResource*>& ResourceArray = CompilingResources.Add(Shaders.OriginalMaterialName, TArray<FMaterialResource*>());
6412   Объявляет — FMaterialResource* MaterialResource = MaterialInterface->GetMaterialResource(Shaders.ShaderPlatform, Shaders.QualityLevel);
6413   Вызывает check(MaterialResource)
6414   Вызывает check(MaterialResource->GetFeatureLevel() == Shaders.FeatureLevel)
6415   Вызывает check(MaterialResource->GetShaderPlatform() == Shaders.ShaderPlatform)
6416   Вызывает ResourceArray.Add(MaterialResource)
6420 Вызывает GShaderCompilingManager->FinishAllCompilation()
6424 Вызывает FlushRenderingCommands()
6426 Объявляет — int32 NumShaders = 0;
6427 Объявляет — int32 NumShaderPipelines = 0;
6428 Объявляет — int32 NumShaderMaps = 0;
6429 Цикл — for (TMap<FString, TArray<FMaterialResource*> >::TIterator It(CompilingResources); It; ++It)
6431   Объявляет — TArray<FMaterialResource*>& ResourceArray = It.Value();
6432   Объявляет — TArray<TRefCountPtr<FMaterialShaderMap> >& OutShaderMapArray = OutShaderMaps.Add(It.Key(), TArray<TRefCountPtr<FMaterialShaderMap> >());
6434   Цикл — for (int32 Index = 0; Index < ResourceArray.Num(); Index++)
6436     Объявляет — FMaterialResource* CurrentResource = ResourceArray[Index];
6437     Объявляет — FMaterialShaderMap* MaterialShaderMap = CurrentResource->GetGameThreadShaderMap();
6438     Вызывает OutShaderMapArray.Add(MaterialShaderMap)
6440     Объявляет — int32 ThisMaterialNumShaders = 0;
6441     Объявляет — int32 ThisMaterialNumShaderPipelines = 0;
6442     Вызывает MaterialShaderMap->CountNumShaders(ThisMaterialNumShaders, ThisMaterialNumShaderPipelines)
6444     Обновляет NumShaders операцией += с ThisMaterialNumShaders
6445     Обновляет NumShaderPipelines операцией += с ThisMaterialNumShaderPipelines
6446     Операция — ++NumShaderMaps
6450 Вызывает UE_LOGF(LogShaders, Display, "Sending %d shaders, %d pipelines for %d shader maps", NumShaders, NumShaderPipelines, NumShaderMaps)
6453 Перебор — for (FString& MaterialFailingToLoad : MaterialsFailingToLoad)
6455   Вызывает UE_LOGF(LogShaders, Warning, "Failed to load %ls, skipping shader reloading", *MaterialFailingToLoad)
```

<a id="sym-1333990"></a>

## UMaterial::UpdateLightmassTextureTracking

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6460 · function

```
bool UMaterial::UpdateLightmassTextureTracking()
```

AST · строки 6460–6499

```
6462 Объявляет — bool bTexturesHaveChanged = false;
6463 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6464   Объявляет — TArray<UTexture*> UsedTextures;
6466   Вызывает GetUsedTextures(UsedTextures)
6467   Если (UsedTextures.Num() != ReferencedTextureGuids.Num())
6469     Записывает в bTexturesHaveChanged значение true
6472     Вызывает ReferencedTextureGuids.Empty(UsedTextures.Num())
6473     Вызывает ReferencedTextureGuids.AddZeroed(UsedTextures.Num())
6476   Цикл — for (int32 CheckIdx = 0; CheckIdx < UsedTextures.Num(); CheckIdx++)
6478     Объявляет — UTexture* Texture = UsedTextures[CheckIdx];
6479     Если (Texture)
6481       Если (ReferencedTextureGuids[CheckIdx] != Texture->GetLightingGuid())
6483         Записывает в ReferencedTextureGuids[CheckIdx] значение Texture->GetLightingGuid()
6484         Записывает в bTexturesHaveChanged значение true
6487     Иначе
6489       Если (ReferencedTextureGuids[CheckIdx] != FGuid(0,0,0,0))
6491         Записывает в ReferencedTextureGuids[CheckIdx] значение FGuid(0,0,0,0)
6492         Записывает в bTexturesHaveChanged значение true
6498 Возвращает bTexturesHaveChanged
```

<a id="sym-1333991"></a>

## UMaterial::GetExpressionInputForProperty

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6503 · function

```
FExpressionInput * UMaterial::GetExpressionInputForProperty(EMaterialProperty InProperty)
```

AST · строки 6503–6514

```
6505 Объявляет — FMaterialInputDescription Description;
6506 Если (GetExpressionInputDescription(InProperty, Description))
6508   Если (!Description.bHidden)
6510     Возвращает Description.Input
6513 Возвращает nullptr
```

<a id="sym-1333992"></a>

## SetMaterialInputDescription

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6516 · function

```
void SetMaterialInputDescription(FColorMaterialInput & Input,bool bHidden,FMaterialInputDescription & OutDescription)
```

AST · строки 6516–6524

```
6518 Записывает в OutDescription.Type значение UE::Shader::EValueType::Float3
6519 Записывает в OutDescription.Input значение &Input
6520 Записывает в OutDescription.bUseConstant значение Input.UseConstant
6521 Записывает в OutDescription.bHidden значение bHidden
6522 Объявляет — const FLinearColor ConstantColor(Input.Constant);
6523 Записывает в OutDescription.ConstantValue значение UE::Shader::FValue(ConstantColor.R, ConstantColor.G, ConstantColor.B)
```

<a id="sym-1333993"></a>

## SetMaterialInputDescription

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6526 · function

```
void SetMaterialInputDescription(FVectorMaterialInput & Input,bool bHidden,FMaterialInputDescription & OutDescription)
```

AST · строки 6526–6533

```
6528 Записывает в OutDescription.Type значение UE::Shader::EValueType::Float3
6529 Записывает в OutDescription.Input значение &Input
6530 Записывает в OutDescription.bUseConstant значение Input.UseConstant
6531 Записывает в OutDescription.bHidden значение bHidden
6532 Записывает в OutDescription.ConstantValue значение Input.Constant
```

<a id="sym-1333994"></a>

## SetMaterialInputDescription

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6535 · function

```
void SetMaterialInputDescription(FVector2MaterialInput & Input,bool bHidden,FMaterialInputDescription & OutDescription)
```

AST · строки 6535–6542

```
6537 Записывает в OutDescription.Type значение UE::Shader::EValueType::Float2
6538 Записывает в OutDescription.Input значение &Input
6539 Записывает в OutDescription.bUseConstant значение Input.UseConstant
6540 Записывает в OutDescription.bHidden значение bHidden
6541 Записывает в OutDescription.ConstantValue значение Input.Constant
```

<a id="sym-1333995"></a>

## SetMaterialInputDescription

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6544 · function

```
void SetMaterialInputDescription(FScalarMaterialInput & Input,bool bHidden,FMaterialInputDescription & OutDescription)
```

AST · строки 6544–6551

```
6546 Записывает в OutDescription.Type значение UE::Shader::EValueType::Float1
6547 Записывает в OutDescription.Input значение &Input
6548 Записывает в OutDescription.bUseConstant значение Input.UseConstant
6549 Записывает в OutDescription.bHidden значение bHidden
6550 Записывает в OutDescription.ConstantValue значение Input.Constant
```

<a id="sym-1333996"></a>

## SetMaterialInputDescription

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6553 · function

```
void SetMaterialInputDescription(FShadingModelMaterialInput & Input,bool bHidden,FMaterialInputDescription & OutDescription)
```

AST · строки 6553–6559

```
6555 Записывает в OutDescription.Type значение UE::Shader::EValueType::Int1
6556 Записывает в OutDescription.Input значение &Input
6557 Записывает в OutDescription.bUseConstant значение false
6558 Записывает в OutDescription.bHidden значение bHidden
```

<a id="sym-1333997"></a>

## SetMaterialInputDescription

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6561 · function

```
void SetMaterialInputDescription(FMaterialAttributesInput & Input,bool bHidden,FMaterialInputDescription & OutDescription)
```

AST · строки 6561–6567

```
6563 Записывает в OutDescription.Type значение UE::Shader::EValueType::Struct
6564 Записывает в OutDescription.Input значение &Input
6565 Записывает в OutDescription.bUseConstant значение false
6566 Записывает в OutDescription.bHidden значение bHidden
```

<a id="sym-1333998"></a>

## SetMaterialInputDescription

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6569 · function

```
void SetMaterialInputDescription(FSubstrateMaterialInput & Input,bool bHidden,FMaterialInputDescription & OutDescription)
```

AST · строки 6569–6575

```
6571 Записывает в OutDescription.Type значение UE::Shader::EValueType::Struct
6572 Записывает в OutDescription.Input значение &Input
6573 Записывает в OutDescription.bUseConstant значение false
6574 Записывает в OutDescription.bHidden значение bHidden
```

<a id="sym-1333999"></a>

## UMaterial::GetExpressionInputDescription

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6577 · function

```
bool UMaterial::GetExpressionInputDescription(EMaterialProperty InProperty,FMaterialInputDescription & OutDescription)
```

AST · строки 6577–6612

```
6579 Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
6580 Выбор ветви — switch (InProperty)
6582   Ветка MP_EmissiveColor
6582     Вызывает SetMaterialInputDescription(EditorOnly->EmissiveColor, false, OutDescription)
6582     Возвращает true
6583   Ветка MP_Opacity
6583     Вызывает SetMaterialInputDescription(EditorOnly->Opacity, false, OutDescription)
6583     Возвращает true
6584   Ветка MP_OpacityMask
6584     Вызывает SetMaterialInputDescription(EditorOnly->OpacityMask, false, OutDescription)
6584     Возвращает true
6585   Ветка MP_BaseColor
6585     Вызывает SetMaterialInputDescription(EditorOnly->BaseColor, false, OutDescription)
6585     Возвращает true
6586   Ветка MP_Metallic
6586     Вызывает SetMaterialInputDescription(EditorOnly->Metallic, false, OutDescription)
6586     Возвращает true
6587   Ветка MP_Specular
6587     Вызывает SetMaterialInputDescription(EditorOnly->Specular, false, OutDescription)
6587     Возвращает true
6588   Ветка MP_Roughness
6588     Вызывает SetMaterialInputDescription(EditorOnly->Roughness, false, OutDescription)
6588     Возвращает true
6589   Ветка MP_Anisotropy
6589     Вызывает SetMaterialInputDescription(EditorOnly->Anisotropy, false, OutDescription)
6589     Возвращает true
6590   Ветка MP_Normal
6590     Вызывает SetMaterialInputDescription(EditorOnly->Normal, false, OutDescription)
6590     Возвращает true
6591   Ветка MP_Tangent
6591     Вызывает SetMaterialInputDescription(EditorOnly->Tangent, false, OutDescription)
6591     Возвращает true
6592   Ветка MP_WorldPositionOffset
6592     Вызывает SetMaterialInputDescription(EditorOnly->WorldPositionOffset, false, OutDescription)
6592     Возвращает true
6593   Ветка MP_Displacement
6593     Вызывает SetMaterialInputDescription(EditorOnly->Displacement, false, OutDescription)
6593     Возвращает true
6594   Ветка MP_SubsurfaceColor
6594     Вызывает SetMaterialInputDescription(EditorOnly->SubsurfaceColor, false, OutDescription)
6594     Возвращает true
6595   Ветка MP_CustomData0
6595     Вызывает SetMaterialInputDescription(EditorOnly->ClearCoat, false, OutDescription)
6595     Возвращает true
6596   Ветка MP_CustomData1
6596     Вызывает SetMaterialInputDescription(EditorOnly->ClearCoatRoughness, false, OutDescription)
6596     Возвращает true
6597   Ветка MP_AmbientOcclusion
6597     Вызывает SetMaterialInputDescription(EditorOnly->AmbientOcclusion, false, OutDescription)
6597     Возвращает true
6598   Ветка MP_Refraction
6598     Вызывает SetMaterialInputDescription(EditorOnly->Refraction, false, OutDescription)
6598     Возвращает true
6599   Ветка MP_MaterialAttributes
6599     Вызывает SetMaterialInputDescription(EditorOnly->MaterialAttributes, false, OutDescription)
6599     Возвращает true
6600   Ветка MP_PixelDepthOffset
6600     Вызывает SetMaterialInputDescription(EditorOnly->PixelDepthOffset, false, OutDescription)
6600     Возвращает true
6601   Ветка MP_ShadingModel
6601     Вызывает SetMaterialInputDescription(EditorOnly->ShadingModelFromMaterialExpression, false, OutDescription)
6601     Возвращает true
6602   Ветка MP_SurfaceThickness
6602     Вызывает SetMaterialInputDescription(EditorOnly->SurfaceThickness, false, OutDescription)
6602     Возвращает true
6603   Ветка MP_FrontMaterial
6603     Вызывает SetMaterialInputDescription(EditorOnly->FrontMaterial, false, OutDescription)
6603     Возвращает true
6604   Ветка default
6605     Если (InProperty >= MP_CustomizedUVs0 && InProperty <= MP_CustomizedUVs7)
6607       Вызывает SetMaterialInputDescription(EditorOnly->CustomizedUVs[InProperty - MP_CustomizedUVs0], false, OutDescription)
6608       Возвращает true
6610     Возвращает false
```

<a id="sym-1334000"></a>

## UMaterial::GetAllFunctionOutputExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6617 · function

```
void UMaterial::GetAllFunctionOutputExpressions(TArray<class UMaterialExpressionFunctionOutput * > & OutFunctionOutputs) const
```

AST · строки 6617–6627

```
6619 Перебор — for (UMaterialExpression* Expression : GetExpressions())
6621   Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression);
6622   Если (FunctionOutput)
6624     Вызывает OutFunctionOutputs.Add(FunctionOutput)
```


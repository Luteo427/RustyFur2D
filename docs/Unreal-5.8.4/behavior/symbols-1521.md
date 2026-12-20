# Записи 1520001–1521000

[По модулям](README.md) · [Предыдущий том](symbols-1520.md) · [Следующий том](symbols-1522.md)

<a id="sym-1520001"></a>

## FGlobalShaderMap::RemoveShaderPipelineType

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 835 · function

```
void FGlobalShaderMap::RemoveShaderPipelineType(const FShaderPipelineType * ShaderPipelineType)
```

AST · строки 835–842

```
837 Объявляет — FGlobalShaderMapSection** Section = SectionMap.Find(ShaderPipelineType->GetHashedPrimaryShaderFilename());
838 Если (Section)
840   Вызывает (*Section)->GetMutableContent()->RemoveShaderPipelineType(ShaderPipelineType)
```

<a id="sym-1520002"></a>

## FGlobalShaderMap::AddSection

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 844 · function

```
void FGlobalShaderMap::AddSection(FGlobalShaderMapSection * InSection)
```

AST · строки 844–851

```
846 Вызывает check(InSection)
847 Объявляет — const FGlobalShaderMapContent* Content = InSection->GetContent();
848 Объявляет — const FHashedName& HashedFilename = Content->HashedSourceFilename;
850 Вызывает SectionMap.Add(HashedFilename, InSection)
```

<a id="sym-1520003"></a>

## FGlobalShaderMap::FindSection

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 853 · function

```
FGlobalShaderMapSection * FGlobalShaderMap::FindSection(const FHashedName & HashedShaderFilename)
```

AST · строки 853–857

```
855 Объявляет — FGlobalShaderMapSection* const* Section = SectionMap.Find(HashedShaderFilename);
856 Возвращает Section ? *Section : nullptr
```

<a id="sym-1520004"></a>

## FGlobalShaderMap::FindOrAddSection

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 859 · function

```
FGlobalShaderMapSection * FGlobalShaderMap::FindOrAddSection(const FShaderType * ShaderType)
```

AST · строки 859–869

```
861 Объявляет — const FHashedName HashedFilename(ShaderType->GetHashedShaderFilename());
862 Объявляет — FGlobalShaderMapSection* Section = FindSection(HashedFilename);
863 Если (!Section)
865   Записывает в Section значение new FGlobalShaderMapSection(Platform, HashedFilename)
866   Вызывает AddSection(Section)
868 Возвращает Section
```

<a id="sym-1520005"></a>

## FGlobalShaderMap::SaveToGlobalArchive

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 871 · function

```
void FGlobalShaderMap::SaveToGlobalArchive(FArchive & Ar)
```

AST · строки 871–881

```
873 Объявляет — int32 NumSections = SectionMap.Num();
874 Операция — Ar << NumSections
876 Перебор — for (const auto& It : SectionMap)
878   Объявляет — FShaderSerializeContext Ctx(Ar);
879   Вызывает It.Value->Serialize(Ctx)
```

<a id="sym-1520006"></a>

## FGlobalShaderMap::LoadFromGlobalArchive

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 883 · function

```
void FGlobalShaderMap::LoadFromGlobalArchive(FArchive & Ar)
```

AST · строки 883–900

```
885 Объявляет — int32 NumSections = 0;
886 Операция — Ar << NumSections
888 Цикл — for (int32 i = 0; i < NumSections; ++i)
890   Объявляет — FGlobalShaderMapSection* Section = FGlobalShaderMapSection::CreateFromArchive(Ar);
891   Если (Section)
893     Вызывает AddSection(Section)
895   Иначе
897     Вызывает UE_LOGF(LogShaders, Fatal, "Could not load section %d (of %d) of the global shadermap.", i, NumSections)
```

<a id="sym-1520007"></a>

## ForceInitGlobalShaderType

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 904 · function

```
void ForceInitGlobalShaderType(FShaderType & ShaderType)
```

AST · строки 904–920

```
906 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
907 Цикл — for (int32 Permutation = 0; Permutation < ShaderType.GetPermutationCount(); ++Permutation)
909   Объявляет — TShaderRef<FShader> ShaderRef = GlobalShaderMap->GetShader(&ShaderType, Permutation);
911   Если (ShaderRef.IsValid())
913     Объявляет — FShaderMapResource& MapResource = ShaderRef.GetResourceChecked();
914     Цикл — for (int32 Index = 0; Index < MapResource.GetNumShaders(); ++Index)
916       Вызывает MapResource.GetShader(Index)
```

<a id="sym-1520008"></a>

## CreateRecursiveShaders

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 922 · function

```
void CreateRecursiveShaders()
```

AST · строки 922–943

```
924 Вызывает ensureMsgf(!GRHISupportsMultithreadedShaderCreation, TEXT("CreateRecursiveShaders() is called while GRHISupportsMultithreadedShaderCreation is true. This is an unnecessary call."))
925 Вызывает ensureMsgf(IsInRenderingThread(), TEXT("CreateRecursiveShaders() is expected to be called from the render thread."))
927 Если (EnumHasAnyFlags(GRequiredRecursiveShaders, ERecursiveShader::Resolve))
929   Объявляет — extern void CreateResolveShaders();
930   Вызывает CreateResolveShaders()
933 Если (EnumHasAnyFlags(GRequiredRecursiveShaders, ERecursiveShader::Clear))
935   Объявляет — extern void CreateClearReplacementShaders();
936   Вызывает CreateClearReplacementShaders()
939 Если (EnumHasAnyFlags(GRequiredRecursiveShaders, ERecursiveShader::Null))
941   Вызывает ForceInitGlobalShaderType<FNULLPS>()
```

<a id="sym-1520009"></a>

## FLongGPUTaskPS::FLongGPUTaskPS

Source/Runtime/RenderCore/Private/LongGPUTask.cpp, строка 10 · prototype

```
FLongGPUTaskPS::FLongGPUTaskPS()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520010"></a>

## FLongGPUTaskPS::FLongGPUTaskPS

Source/Runtime/RenderCore/Private/LongGPUTask.cpp, строка 11 · function

```
FLongGPUTaskPS::FLongGPUTaskPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 11–14

```
12 Инициализирует — : FGlobalShader(Initializer)
13 Пустое тело функции.
```

<a id="sym-1520011"></a>

## IssueScalableLongGPUTask

Source/Runtime/RenderCore/Private/LongGPUTask.cpp, строка 20 · function

```
void IssueScalableLongGPUTask(FRHICommandListImmediate & RHICmdList,int32 NumIteration)
```

AST · строки 20–67

```
22 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("LongTaskRenderTarget"), 1920, 1080, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::RenderTargetable);
26 Объявляет — FTextureRHIRef LongTaskRenderTarget = RHICmdList.CreateTexture(Desc);
28 Объявляет — FRHIRenderPassInfo RPInfo(LongTaskRenderTarget, ERenderTargetActions::DontLoad_Store);
29 Вызывает RHICmdList.Transition(FRHITransitionInfo(LongTaskRenderTarget, ERHIAccess::Unknown, ERHIAccess::RTV))
30 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("LongGPUTask"))
33 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
34 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
36 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
37 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
38 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
40 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
41 Объявляет — TShaderMapRef<TOneColorVS<true>> VertexShader(ShaderMap);
42 Объявляет — TShaderMapRef<FLongGPUTaskPS> PixelShader(ShaderMap);
44 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
45 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
46 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
47 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
49 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
51 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, 0.0f)
53 Вызывает RHICmdList.SetStreamSource(0, GClearVertexBuffer.VertexBufferRHI, 0)
55 Если (NumIteration == -1)
57   Записывает в NumIteration значение NumMeasuredIterationsToAchieve500ms
60 Цикл — for (int32 Iteration = 0; Iteration < NumIteration; Iteration++)
62   Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
66 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-1520012"></a>

## MeasureLongGPUTaskExecutionTime

Source/Runtime/RenderCore/Private/LongGPUTask.cpp, строка 69 · function

```
void MeasureLongGPUTaskExecutionTime(FRHICommandListImmediate & RHICmdList)
```

AST · строки 69–109

```
71 Объявляет — const int32 NumIterationsForMeasurement = 5;
73 Объявляет — FRenderQueryPoolRHIRef TimerQueryPool = RHICreateRenderQueryPool(RQT_AbsoluteTime, 2);
75 Объявляет — FRHIPooledRenderQuery TimeQueryStart = TimerQueryPool->AllocateQuery();
76 Объявляет — FRHIPooledRenderQuery TimeQueryEnd = TimerQueryPool->AllocateQuery();
78 Если (!GSupportsTimestampRenderQueries)
82   Записывает в NumMeasuredIterationsToAchieve500ms значение 5
83   Завершает вызов без значения
86 Объявляет — uint64 StartTime = 0;
87 Объявляет — uint64 EndTime = 0;
89 Вызывает RHICmdList.EndRenderQuery(TimeQueryStart.GetQuery())
91 Вызывает IssueScalableLongGPUTask(RHICmdList, NumIterationsForMeasurement)
93 Вызывает RHICmdList.EndRenderQuery(TimeQueryEnd.GetQuery())
96 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
98 Если (RHIGetRenderQueryResult(TimeQueryStart.GetQuery(), StartTime, true) && RHIGetRenderQueryResult(TimeQueryEnd.GetQuery(), EndTime, true))
100   Записывает в NumMeasuredIterationsToAchieve500ms значение FMath::Clamp(FMath::FloorToInt(500.0f / ((EndTime - StartTime) / 1000.0f / NumIterationsForMeasurement)), 1, 2000)
102 Иначе
106   Записывает в NumMeasuredIterationsToAchieve500ms значение 5
107   Вызывает UE_LOGF(LogTemp, Display, "Unable to get render query result on a platform supporting RQT_AbsoluteTime queries, defaulting to %d iterations for LongGPUTask", NumMeasuredIterationsToAchieve500ms)
```

<a id="sym-1520013"></a>

## __anon116ee1550111::ResolveChromaInterpolation

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 23 · function

```
uint32 __anon116ee1550111::ResolveChromaInterpolation(MediaShaders::EChromaInterpolation ChromaInterpolation)
```

AST · строки 23–28

```
25 Объявляет — const bool bEnabled = (ChromaInterpolation == MediaShaders::EChromaInterpolation::Enabled) && CVarMediaChromaInterpolation.GetValueOnRenderThread();
27 Возвращает bEnabled ? 1u : 0u
```

<a id="sym-1520014"></a>

## FMediaVertexDeclaration::FMediaVertexDeclaration

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 31 · prototype

```
FMediaVertexDeclaration::FMediaVertexDeclaration()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520015"></a>

## FMediaVertexDeclaration::~FMediaVertexDeclaration

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 32 · prototype

```
FMediaVertexDeclaration::~FMediaVertexDeclaration()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520016"></a>

## FMediaVertexDeclaration::InitRHI

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 34 · function

```
void FMediaVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 34–41

```
36 Объявляет — FVertexDeclarationElementList Elements;
37 Объявляет — uint16 Stride = sizeof(FMediaElementVertex);
38 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FMediaElementVertex, Position), VET_Float4, 0, Stride))
39 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FMediaElementVertex, TextureCoordinate), VET_Float2, 1, Stride))
40 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1520017"></a>

## FMediaVertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 43 · function

```
void FMediaVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1520018"></a>

## MediaShaders::CombineColorTransformAndOffset

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 141 · function

```
FMatrix MediaShaders::CombineColorTransformAndOffset(const FMatrix & InMatrix,const FVector & InYUVOffset)
```

AST · строки 141–152

```
143 Объявляет — FMatrix Result = InMatrix;
147 Записывает в Result.M[0][3] значение InYUVOffset.X
148 Записывает в Result.M[1][3] значение InYUVOffset.Y
149 Записывает в Result.M[2][3] значение InYUVOffset.Z
150 Записывает в Result.M[3][3] значение 1.0f
151 Возвращает Result
```

<a id="sym-1520019"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 165 · prototype

```
FAYUVConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520020"></a>

## FAYUVConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 175 · function

```
void FAYUVConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> AYUVTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

AST · строки 175–187

```
177 Объявляет — FAYUVConvertUB UB;
179 Записывает в UB.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
180 Записывает в UB.Sampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
181 Записывает в UB.SrgbToLinear значение SrgbToLinear
182 Записывает в UB.Texture значение AYUVTexture
185 Объявляет — TUniformBufferRef<FAYUVConvertUB> Data = TUniformBufferRef<FAYUVConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
186 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FAYUVConvertUB>(), Data)
```

<a id="sym-1520021"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 194 · prototype

```
FBMPConvertUB, SHADER_PARAMETER(uint32,SrgbToLinear)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520022"></a>

## FBMPConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 204 · function

```
void FBMPConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> BMPTexture,const FIntPoint & OutputDimensions,bool SrgbToLinear)
```

AST · строки 204–216

```
206 Объявляет — FBMPConvertUB UB;
208 Записывает в UB.SrgbToLinear значение SrgbToLinear
209 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (float)BMPTexture->GetSizeX(), (float)OutputDimensions.Y / (float)BMPTexture->GetSizeY())
210 Записывает в UB.Texture значение BMPTexture
211 Записывает в UB.Sampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
214 Объявляет — TUniformBufferRef<FBMPConvertUB> Data = TUniformBufferRef<FBMPConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
215 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FBMPConvertUB>(), Data)
```

<a id="sym-1520023"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 223 · prototype

```
FNV12ConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520024"></a>

## FNV12ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 239 · function

```
void FNV12ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FIntPoint & TexDim,FShaderResourceViewRHIRef SRV_Y,FShaderResourceViewRHIRef SRV_UV,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bSwapChroma,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 239–277

```
242 Операция — static_assert(int32(UE::Color::EEncoding::Linear) == 1, "Enum mismatch with use in shader code!");
243 Операция — static_assert(int32(UE::Color::EEncoding::sRGB) == 2, "Enum mismatch with use in shader code!");
244 Операция — static_assert(int32(UE::Color::EEncoding::ST2084) == 3, "Enum mismatch with use in shader code!");
245 Операция — static_assert(int32(UE::Color::EEncoding::Gamma22) == 4, "Enum mismatch with use in shader code!");
246 Операция — static_assert(int32(UE::Color::EEncoding::BT1886) == 5, "Enum mismatch with use in shader code!");
247 Операция — static_assert(int32(UE::Color::EEncoding::Gamma26) == 6, "Enum mismatch with use in shader code!");
248 Операция — static_assert(int32(UE::Color::EEncoding::Cineon) == 7, "Enum mismatch with use in shader code!");
249 Операция — static_assert(int32(UE::Color::EEncoding::REDLog) == 8, "Enum mismatch with use in shader code!");
250 Операция — static_assert(int32(UE::Color::EEncoding::REDLog3G10) == 9, "Enum mismatch with use in shader code!");
251 Операция — static_assert(int32(UE::Color::EEncoding::SLog1) == 10, "Enum mismatch with use in shader code!");
252 Операция — static_assert(int32(UE::Color::EEncoding::SLog2) == 11, "Enum mismatch with use in shader code!");
253 Операция — static_assert(int32(UE::Color::EEncoding::SLog3) == 12, "Enum mismatch with use in shader code!");
254 Операция — static_assert(int32(UE::Color::EEncoding::AlexaV3LogC) == 13, "Enum mismatch with use in shader code!");
255 Операция — static_assert(int32(UE::Color::EEncoding::CanonLog) == 14, "Enum mismatch with use in shader code!");
256 Операция — static_assert(int32(UE::Color::EEncoding::ProTune) == 15, "Enum mismatch with use in shader code!");
257 Операция — static_assert(int32(UE::Color::EEncoding::VLog) == 16, "Enum mismatch with use in shader code!");
258 Операция — static_assert(int32(UE::Color::EEncoding::HLG) == 17, "Enum mismatch with use in shader code!");
260 Объявляет — FNV12ConvertUB UB;
262 Записывает в UB.ColorTransform значение ColorTransform
263 Записывает в UB.CSTransform значение CSTransform
264 Записывает в UB.OutputWidth значение OutputDimensions.X
265 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
266 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
267 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
268 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
269 Записывает в UB.SRV_Y значение SRV_Y
270 Записывает в UB.SRV_UV значение SRV_UV
271 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (float)TexDim.X, (float)OutputDimensions.Y / (float)TexDim.Y)
272 Записывает в UB.SwapChroma значение bSwapChroma
275 Объявляет — TUniformBufferRef<FNV12ConvertUB> Data = TUniformBufferRef<FNV12ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
276 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FNV12ConvertUB>(), Data)
```

<a id="sym-1520025"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 284 · prototype

```
FNV12ConvertAsBytesUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520026"></a>

## FNV12ConvertAsBytesPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 299 · function

```
void FNV12ConvertAsBytesPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> NV12Texture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bSwapChroma,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 299–317

```
301 Объявляет — FNV12ConvertAsBytesUB UB;
303 Записывает в UB.ColorTransform значение ColorTransform
304 Записывает в UB.CSTransform значение CSTransform
305 Записывает в UB.OutputWidth значение OutputDimensions.X
306 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
307 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
308 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
309 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
310 Записывает в UB.Texture значение NV12Texture
311 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (float)NV12Texture->GetSizeX(), (float)OutputDimensions.Y / (float)NV12Texture->GetSizeY())
312 Записывает в UB.SwapChroma значение bSwapChroma
315 Объявляет — TUniformBufferRef<FNV12ConvertAsBytesUB> Data = TUniformBufferRef<FNV12ConvertAsBytesUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
316 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FNV12ConvertAsBytesUB>(), Data)
```

<a id="sym-1520027"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 324 · prototype

```
FNV21ConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520028"></a>

## FNV21ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 337 · function

```
void FNV21ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> NV21Texture,const FIntPoint & OutputDimensions,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

AST · строки 337–352

```
339 Объявляет — FNV21ConvertUB UB;
341 Записывает в UB.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
342 Записывает в UB.OutputWidth значение OutputDimensions.Y
343 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
344 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
345 Записывает в UB.SrgbToLinear значение SrgbToLinear
346 Записывает в UB.Texture значение NV21Texture
347 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (float)NV21Texture->GetSizeX(), (float)OutputDimensions.Y / (float)NV21Texture->GetSizeY())
350 Объявляет — TUniformBufferRef<FNV21ConvertUB> Data = TUniformBufferRef<FNV21ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
351 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FNV21ConvertUB>(), Data)
```

<a id="sym-1520029"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 359 · prototype

```
FP010ConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520030"></a>

## FP010ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 373 · function

```
void FP010ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FIntPoint & TexDim,FShaderResourceViewRHIRef SRV_Y,FShaderResourceViewRHIRef SRV_UV,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,const FMatrix44f & CSTransform,UE::Color::EEncoding Encoding,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 373–390

```
375 Объявляет — FP010ConvertUB UB;
377 Записывает в UB.ColorTransform значение ColorTransform
378 Записывает в UB.CSTransform значение CSTransform
379 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
380 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
381 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
382 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
383 Записывает в UB.SRV_Y значение SRV_Y
384 Записывает в UB.SRV_UV значение SRV_UV
385 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (float)TexDim.X, (float)OutputDimensions.Y / (float)TexDim.Y)
388 Объявляет — TUniformBufferRef<FP010ConvertUB> Data = TUniformBufferRef<FP010ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
389 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FP010ConvertUB>(), Data)
```

<a id="sym-1520031"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 397 · prototype

```
FP010ConvertAsUINT16sUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520032"></a>

## FP010ConvertAsUINT16sPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 411 · function

```
void FP010ConvertAsUINT16sPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FIntPoint & TexDim,TRefCountPtr<FRHITexture> NV12Texture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,const FMatrix44f & CSTransform,UE::Color::EEncoding Encoding,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 411–428

```
413 Объявляет — FP010ConvertAsUINT16sUB UB;
415 Записывает в UB.ColorTransform значение ColorTransform
416 Записывает в UB.CSTransform значение CSTransform
417 Записывает в UB.OutputWidth значение OutputDimensions.X
418 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
419 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
420 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
421 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
422 Записывает в UB.Texture значение NV12Texture
423 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (float)TexDim.X, (float)OutputDimensions.Y / (float)TexDim.Y)
426 Объявляет — TUniformBufferRef<FP010ConvertAsUINT16sUB> Data = TUniformBufferRef<FP010ConvertAsUINT16sUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
427 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FP010ConvertAsUINT16sUB>(), Data)
```

<a id="sym-1520033"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 435 · prototype

```
FP010_2101010ConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520034"></a>

## FP010_2101010ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 452 · function

```
void FP010_2101010ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FIntPoint & TexDim,FShaderResourceViewRHIRef SRV_Y,FShaderResourceViewRHIRef SRV_U,FShaderResourceViewRHIRef SRV_V,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,const FMatrix44f & CSTransform,UE::Color::EEncoding Encoding,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 452–476

```
454 Объявляет — FP010_2101010ConvertUB UB;
456 Записывает в UB.ColorTransform значение ColorTransform
457 Записывает в UB.CSTransform значение CSTransform
458 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
459 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
460 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
461 Записывает в UB.SRV_Y значение SRV_Y
462 Записывает в UB.SRV_U значение SRV_U
463 Записывает в UB.SRV_V значение SRV_V
465 Записывает в UB.OutputWidthY значение ((OutputDimensions.X + 2) / 3) * 3
466 Записывает в UB.OutputWidthUV значение ((OutputDimensions.X / 2) / 3) * 3
468 Объявляет — float SX = float(OutputDimensions.X) / float(UB.OutputWidthY);
469 Записывает в UB.UVScaleY значение FVector2f(SX * ((float)OutputDimensions.X / (float)TexDim.X), (float)OutputDimensions.Y / (float)TexDim.Y)
470 Записывает в SX значение float(OutputDimensions.X / 2) / float(UB.OutputWidthUV)
471 Записывает в UB.UVScaleUV значение FVector2f(SX * ((float)OutputDimensions.X / (float)TexDim.X), (float)OutputDimensions.Y / (float)TexDim.Y)
474 Объявляет — TUniformBufferRef<FP010_2101010ConvertUB> Data = TUniformBufferRef<FP010_2101010ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
475 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FP010_2101010ConvertUB>(), Data)
```

<a id="sym-1520035"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 483 · prototype

```
FRGBConvertUB, SHADER_PARAMETER(FVector2f,UVScale)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520036"></a>

## FRGBConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 495 · function

```
void FRGBConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> RGBTexture,const FIntPoint & OutputDimensions,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 495–509

```
497 Объявляет — FRGBConvertUB UB;
499 Записывает в UB.Sampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
500 Записывает в UB.Texture значение RGBTexture
501 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (float)RGBTexture->GetSizeX(), (float)OutputDimensions.Y / (float)RGBTexture->GetSizeY())
502 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
503 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
504 Записывает в UB.CSTransform значение CSTransform
507 Объявляет — TUniformBufferRef<FRGBConvertUB> Data = TUniformBufferRef<FRGBConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
508 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FRGBConvertUB>(), Data)
```

<a id="sym-1520037"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 516 · prototype

```
FYCoCgConvertUB, SHADER_PARAMETER(FVector2f,UVScale)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520038"></a>

## FYCoCgConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 528 · function

```
void FYCoCgConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> RGBTexture,const FIntPoint & OutputDimensions,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 528–542

```
530 Объявляет — FYCoCgConvertUB UB;
532 Записывает в UB.Sampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
533 Записывает в UB.Texture значение RGBTexture
534 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (float)RGBTexture->GetSizeX(), (float)OutputDimensions.Y / (float)RGBTexture->GetSizeY())
535 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
536 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
537 Записывает в UB.CSTransform значение CSTransform
540 Объявляет — TUniformBufferRef<FYCoCgConvertUB> Data = TUniformBufferRef<FYCoCgConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
541 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYCoCgConvertUB>(), Data)
```

<a id="sym-1520039"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 549 · prototype

```
FYCbCrConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520040"></a>

## FYCbCrConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 562 · function

```
void FYCbCrConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> LumaTexture,TRefCountPtr<FRHITexture> CbCrTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

AST · строки 562–579

```
564 Объявляет — FYCbCrConvertUB UB;
567 Записывает в UB.CbCrSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
568 Записывает в UB.CbCrTexture значение CbCrTexture
569 Записывает в UB.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
572 Записывает в UB.LumaSampler значение TStaticSamplerState<SF_Point>::GetRHI()
573 Записывает в UB.LumaTexture значение LumaTexture
574 Записывает в UB.SrgbToLinear значение SrgbToLinear
577 Объявляет — TUniformBufferRef<FYCbCrConvertUB> Data = TUniformBufferRef<FYCbCrConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
578 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYCbCrConvertUB>(), Data)
```

<a id="sym-1520041"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 586 · prototype

```
FUYVYConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520042"></a>

## FUYVYConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 598 · function

```
void FUYVYConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> UYVYTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

AST · строки 598–612

```
600 Объявляет — FUYVYConvertUB UB;
602 Записывает в UB.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
603 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
604 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
605 Записывает в UB.SrgbToLinear значение SrgbToLinear
606 Записывает в UB.Texture значение UYVYTexture
607 Записывает в UB.Width значение UYVYTexture->GetSizeX()
610 Объявляет — TUniformBufferRef<FUYVYConvertUB> Data = TUniformBufferRef<FUYVYConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
611 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FUYVYConvertUB>(), Data)
```

<a id="sym-1520043"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 619 · prototype

```
FYUVConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520044"></a>

## FYUVConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 634 · function

```
void FYUVConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YTexture,TRefCountPtr<FRHITexture> UTexture,TRefCountPtr<FRHITexture> VTexture,const FIntPoint & OutputDimensions,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

AST · строки 634–651

```
636 Объявляет — FYUVConvertUB UB;
638 Записывает в UB.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
639 Записывает в UB.SrgbToLinear значение SrgbToLinear
640 Записывает в UB.YTexture значение YTexture
641 Записывает в UB.UTexture значение UTexture
642 Записывает в UB.VTexture значение VTexture
643 Записывает в UB.YSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
644 Записывает в UB.USampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
645 Записывает в UB.VSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
646 Записывает в UB.UVScale значение FVector2f((float) OutputDimensions.X / (float) YTexture->GetSizeX(), (float) OutputDimensions.Y / (float) YTexture->GetSizeY())
649 Объявляет — TUniformBufferRef<FYUVConvertUB> Data = TUniformBufferRef<FYUVConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
650 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYUVConvertUB>(), Data)
```

<a id="sym-1520045"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 658 · prototype

```
FYUVScaledConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520046"></a>

## FYUVScaledConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 674 · function

```
void FYUVScaledConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YTexture,TRefCountPtr<FRHITexture> UTexture,TRefCountPtr<FRHITexture> VTexture,const FIntPoint & OutputDimensions,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear,float YUVScale)
```

AST · строки 674–692

```
676 Объявляет — FYUVScaledConvertUB UB;
678 Записывает в UB.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
679 Записывает в UB.SrgbToLinear значение SrgbToLinear
680 Записывает в UB.YTexture значение YTexture
681 Записывает в UB.UTexture значение UTexture
682 Записывает в UB.VTexture значение VTexture
683 Записывает в UB.YSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
684 Записывает в UB.USampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
685 Записывает в UB.VSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
686 Записывает в UB.UVScale значение FVector2f((float) OutputDimensions.X / (float) YTexture->GetSizeX(), (float) OutputDimensions.Y / (float) YTexture->GetSizeY())
687 Записывает в UB.YUVScale значение YUVScale
690 Объявляет — TUniformBufferRef<FYUVScaledConvertUB> Data = TUniformBufferRef<FYUVScaledConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
691 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYUVScaledConvertUB>(), Data)
```

<a id="sym-1520047"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 699 · prototype

```
FYUVv216ConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520048"></a>

## FYUVv216ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 717 · function

```
void FYUVv216ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YUVTexture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bIsCbY0CrY1,bool bIsARGBFmt,bool bSwapChroma,MediaShaders::EToneMapMethod ToneMapMethod,bool bUseBilinearSamplingForChroma)
```

AST · строки 717–737

```
719 Объявляет — FYUVv216ConvertUB UB;
721 Записывает в UB.ColorTransform значение ColorTransform
722 Записывает в UB.CSTransform значение CSTransform
723 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
724 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
725 Записывает в UB.IsCbY0CrY1 значение bIsCbY0CrY1
726 Записывает в UB.IsARGBFmt значение bIsARGBFmt
727 Записывает в UB.SwapChroma значение bSwapChroma
728 Записывает в UB.UseBilinearSampler значение bUseBilinearSamplingForChroma
729 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
730 Записывает в UB.OutputDimX значение (float)OutputDimensions.X
731 Записывает в UB.OutputDimY значение (float)OutputDimensions.Y
732 Записывает в UB.YUVTexture значение YUVTexture
735 Объявляет — TUniformBufferRef<FYUVv216ConvertUB> Data = TUniformBufferRef<FYUVv216ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
736 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYUVv216ConvertUB>(), Data)
```

<a id="sym-1520049"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 744 · prototype

```
FYUVv210ConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520050"></a>

## FYUVv210ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 759 · function

```
void FYUVv210ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YUVTexture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bIsCbY0CrY1,MediaShaders::EToneMapMethod ToneMapMethod,MediaShaders::EChromaInterpolation ChromaInterpolation)
```

AST · строки 759–776

```
761 Объявляет — FYUVv210ConvertUB UB;
763 Записывает в UB.ColorTransform значение ColorTransform
764 Записывает в UB.CSTransform значение CSTransform
765 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
766 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
767 Записывает в UB.IsCbY0CrY1 значение bIsCbY0CrY1
768 Записывает в UB.InterpolateChroma значение ResolveChromaInterpolation(ChromaInterpolation)
769 Записывает в UB.OutputDimX значение (float)OutputDimensions.X
770 Записывает в UB.OutputDimY значение (float)OutputDimensions.Y
771 Записывает в UB.YUVTexture значение YUVTexture
774 Объявляет — TUniformBufferRef<FYUVv210ConvertUB> Data = TUniformBufferRef<FYUVv210ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
775 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYUVv210ConvertUB>(), Data)
```

<a id="sym-1520051"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 783 · prototype

```
FYUVY416ConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520052"></a>

## FYUVY416ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 796 · function

```
void FYUVY416ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FShaderResourceViewRHIRef SRV_Y,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,bool bIsARGBFmt,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 796–811

```
798 Объявляет — FYUVY416ConvertUB UB;
800 Записывает в UB.SRV_Y значение SRV_Y
801 Записывает в UB.BilinearClampedSamplerUV значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
802 Записывает в UB.ColorTransform значение ColorTransform
803 Записывает в UB.CSTransform значение CSTransform
804 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
805 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
806 Записывает в UB.bIsARGBFmt значение bIsARGBFmt
809 Объявляет — TUniformBufferRef<FYUVY416ConvertUB> Data = TUniformBufferRef<FYUVY416ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
810 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYUVY416ConvertUB>(), Data)
```

<a id="sym-1520053"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 817 · prototype

```
FARGB16BigConvertUB, SHADER_PARAMETER(FMatrix44f,CSTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520054"></a>

## FARGB16BigConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 829 · function

```
void FARGB16BigConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FShaderResourceViewRHIRef SRV,const FIntPoint & OutputDimensions,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 829–843

```
831 Объявляет — FARGB16BigConvertUB UB;
833 Записывает в UB.Texture значение SRV
834 Записывает в UB.OutputWidth значение OutputDimensions.X
835 Записывает в UB.OutputHeight значение OutputDimensions.Y
836 Записывает в UB.CSTransform значение CSTransform
837 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
838 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
841 Объявляет — TUniformBufferRef<FARGB16BigConvertUB> Data = TUniformBufferRef<FARGB16BigConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
842 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FARGB16BigConvertUB>(), Data)
```

<a id="sym-1520055"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 849 · prototype

```
FYUY2ConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520056"></a>

## FYUY2ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 862 · function

```
void FYUY2ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YUY2Texture,const FIntPoint & OutputDimensions,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear,MediaShaders::EToneMapMethod ToneMapMethod)
```

AST · строки 862–877

```
864 Объявляет — FYUY2ConvertUB UB;
866 Записывает в UB.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
867 Записывает в UB.OutputWidth значение OutputDimensions.X
868 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
869 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
870 Записывает в UB.SrgbToLinear значение SrgbToLinear
871 Записывает в UB.Texture значение YUY2Texture
872 Записывает в UB.UVScale значение FVector2f((float)OutputDimensions.X / (2.0f * YUY2Texture->GetSizeX()), (float)OutputDimensions.Y / (float)YUY2Texture->GetSizeY())
875 Объявляет — TUniformBufferRef<FYUY2ConvertUB> Data = TUniformBufferRef<FYUY2ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
876 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYUY2ConvertUB>(), Data)
```

<a id="sym-1520057"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 883 · prototype

```
FYVYUConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520058"></a>

## FYVYUConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 895 · function

```
void FYVYUConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> YVYUTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool SrgbToLinear)
```

AST · строки 895–909

```
897 Объявляет — FYVYUConvertUB UB;
899 Записывает в UB.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
900 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
901 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
902 Записывает в UB.SrgbToLinear значение SrgbToLinear
903 Записывает в UB.Texture значение YVYUTexture
904 Записывает в UB.Width значение YVYUTexture->GetSizeX()
907 Объявляет — TUniformBufferRef<FYVYUConvertUB> Data = TUniformBufferRef<FYVYUConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
908 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FYVYUConvertUB>(), Data)
```

<a id="sym-1520059"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 916 · prototype

```
FRGB8toY8ConvertUB, SHADER_PARAMETER(FVector4f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520060"></a>

## FRGB8toY8ConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 926 · function

```
void FRGB8toY8ConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> RGBATexture,const FVector4f & ColorTransform,bool LinearToSrgb)
```

AST · строки 926–938

```
928 Объявляет — FRGB8toY8ConvertUB UB;
930 Записывает в UB.ColorTransform значение ColorTransform
931 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
932 Записывает в UB.LinearToSrgb значение LinearToSrgb
933 Записывает в UB.Texture значение RGBATexture
936 Объявляет — TUniformBufferRef<FRGB8toY8ConvertUB> Data = TUniformBufferRef<FRGB8toY8ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
937 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FRGB8toY8ConvertUB>(), Data)
```

<a id="sym-1520061"></a>

## SHADER_PARAMETER_SAMPLER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 945 · prototype

```
FReadTextureExternalUB, SHADER_PARAMETER_SAMPLER(SamplerState,SamplerP)
```

[Одноимённые определения макроса](macros.md#macro-1786)

<a id="sym-1520062"></a>

## FReadTextureExternalPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 954 · function

```
void FReadTextureExternalPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FTextureRHIRef TextureExt,FSamplerStateRHIRef SamplerState,const FLinearColor & ScaleRotation,const FLinearColor & Offset)
```

AST · строки 954–966

```
956 Объявляет — FReadTextureExternalUB UB;
958 Записывает в UB.SamplerP значение SamplerState
959 Записывает в UB.ScaleRotation значение ScaleRotation
960 Записывает в UB.Offset значение FVector2f(Offset.R, Offset.G)
963 Объявляет — TUniformBufferRef<FReadTextureExternalUB> Data = TUniformBufferRef<FReadTextureExternalUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
964 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FReadTextureExternalUB>(), Data)
965 Вызывает SetTextureParameter(BatchedParameters, InTexture, TextureExt)
```

<a id="sym-1520063"></a>

## FRGB8toUYVY8ConvertPS::AllocateAndSetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 973 · function

```
FRGB8toUYVY8ConvertPS::FParameters * FRGB8toUYVY8ConvertPS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef RGBATexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool bDoLinearToSrgb,FRDGTextureRef OutputTexture)
```

AST · строки 973–985

```
975 Объявляет — FRGB8toUYVY8ConvertPS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGB8toUYVY8ConvertPS::FParameters>();
977 Записывает в Parameters->RGBToYUVConversion.InputTexture значение RGBATexture
978 Записывает в Parameters->RGBToYUVConversion.InputSampler значение TStaticSamplerState<SF_Point>::GetRHI()
979 Записывает в Parameters->RGBToYUVConversion.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
980 Записывает в Parameters->RGBToYUVConversion.DoLinearToSrgb значение bDoLinearToSrgb
981 Записывает в Parameters->RGBToYUVConversion.OnePixelDeltaX значение 1.0f / (float)RGBATexture->Desc.Extent.X
982 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ OutputTexture, ERenderTargetLoadAction::ENoAction }
984 Возвращает Parameters
```

<a id="sym-1520064"></a>

## FRGB10toYUVv210ConvertPS::AllocateAndSetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 993 · function

```
FRGB10toYUVv210ConvertPS::FParameters * FRGB10toYUVv210ConvertPS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef RGBATexture,const FMatrix & ColorTransform,const FVector & YUVOffset,bool bDoLinearToSrgb,FRDGTextureRef OutputTexture)
```

AST · строки 993–1012

```
995 Объявляет — FRGB10toYUVv210ConvertPS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGB10toYUVv210ConvertPS::FParameters>();
997 Записывает в Parameters->RGBToYUVConversion.InputTexture значение RGBATexture
998 Записывает в Parameters->RGBToYUVConversion.InputSampler значение TStaticSamplerState<SF_Point>::GetRHI()
999 Записывает в Parameters->RGBToYUVConversion.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
1000 Записывает в Parameters->RGBToYUVConversion.DoLinearToSrgb значение bDoLinearToSrgb
1001 Записывает в Parameters->RGBToYUVConversion.OnePixelDeltaX значение 1.0f / (float)RGBATexture->Desc.Extent.X
1006 Объявляет — const float PaddedResolution = float(uint32((RGBATexture->Desc.Extent.X + 47) / 48) * 48);
1007 Записывает в Parameters->PaddingScale значение PaddedResolution / (float)RGBATexture->Desc.Extent.X
1009 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ OutputTexture, ERenderTargetLoadAction::ENoAction }
1011 Возвращает Parameters
```

<a id="sym-1520065"></a>

## FModifyAlphaSwizzleRgbaPS::AllocateAndSetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 1020 · function

```
FModifyAlphaSwizzleRgbaPS::FParameters * FModifyAlphaSwizzleRgbaPS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef RGBATexture,FRDGTextureRef OutputTexture)
```

AST · строки 1020–1029

```
1022 Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* Parameters = GraphBuilder.AllocParameters<FModifyAlphaSwizzleRgbaPS::FParameters>();
1024 Записывает в Parameters->InputTexture значение RGBATexture
1025 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1026 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ OutputTexture, ERenderTargetLoadAction::ENoAction }
1028 Возвращает Parameters
```

<a id="sym-1520066"></a>

## SHADER_PARAMETER

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 1036 · prototype

```
FVYUConvertUB, SHADER_PARAMETER(FMatrix44f,ColorTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1520067"></a>

## FVYUConvertPS::SetParameters

Source/Runtime/RenderCore/Private/MediaShaders.cpp, строка 1050 · function

```
void FVYUConvertPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,TRefCountPtr<FRHITexture> VYUTexture,const FIntPoint & OutputDimensions,const FMatrix44f & ColorTransform,UE::Color::EEncoding Encoding,const FMatrix44f & CSTransform,MediaShaders::EToneMapMethod ToneMapMethod,const FLinearColor & UVRotation,const FLinearColor & UVRotOffset)
```

AST · строки 1050–1067

```
1053 Объявляет — FVYUConvertUB UB;
1055 Записывает в UB.ColorTransform значение ColorTransform
1056 Записывает в UB.CSTransform значение CSTransform
1057 Записывает в UB.EOTF значение static_cast<uint32>(Encoding)
1058 Записывает в UB.ToneMapMethod значение static_cast<uint32>(ToneMapMethod)
1059 Записывает в UB.UVRotation значение UVRotation
1060 Записывает в UB.UVRotOffsetAndScale значение FLinearColor(UVRotOffset.R, UVRotOffset.G, (float)OutputDimensions.X / (float)VYUTexture->GetSizeX(), (float)OutputDimensions.Y / (float)VYUTexture->GetSizeY())
1061 Записывает в UB.Texture значение VYUTexture
1062 Записывает в UB.Sampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1065 Объявляет — TUniformBufferRef<FVYUConvertUB> Data = TUniformBufferRef<FVYUConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
1066 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FVYUConvertUB>(), Data)
```

<a id="sym-1520068"></a>

## IMPLEMENT_ONECOLORVS

Source/Runtime/RenderCore/Private/OneColorShader.cpp, строка 10 · function

```
IMPLEMENT_ONECOLORVS(false,false)
```

Границы Ctags · строки 10–31

```
18 Вызывает check(NumColors <= MaxSimultaneousRenderTargets)
20 Объявляет — int32 Index = 0;
22 Цикл — for (; Index < NumColors; ++Index)
24   Записывает в Parameters.DrawColorMRT[Index] значение Colors[Index]
27 Цикл — for (; Index < MaxSimultaneousRenderTargets; ++Index)
29   Записывает в Parameters.DrawColorMRT[Index] значение FLinearColor::Black
```

<a id="sym-1520069"></a>

## TOneColorPixelShaderMRT::TOneColorPixelShaderMRT

Source/Runtime/RenderCore/Private/OneColorShader.cpp, строка 35 · prototype

```
TOneColorPixelShaderMRT::TOneColorPixelShaderMRT()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520070"></a>

## TOneColorPixelShaderMRT::TOneColorPixelShaderMRT

Source/Runtime/RenderCore/Private/OneColorShader.cpp, строка 36 · function

```
TOneColorPixelShaderMRT::TOneColorPixelShaderMRT(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 36–39

```
37 Инициализирует — : FOneColorPS(Initializer)
38 Пустое тело функции.
```

<a id="sym-1520071"></a>

## TOneColorPixelShaderMRT::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/OneColorShader.cpp, строка 41 · function

```
bool TOneColorPixelShaderMRT::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 41–58

```
43 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
45 Объявляет — const int32 NumOutputs = PermutationVector.Get<TOneColorPixelShaderMRT::TOneColorPixelShaderNumOutputs>();
46 Объявляет — const int32 NumUintOutputs = PermutationVector.Get<TOneColorPixelShaderMRT::TOneColorPixelNumUintOutputs>();
47 Если (NumOutputs < NumUintOutputs)
49   Возвращает false
52 Если (PermutationVector.Get<TOneColorPixelShaderMRT::TOneColorPixelShaderNumOutputs>())
54   Возвращает (PermutationVector.Get<TOneColorPixelShaderMRT::TOneColorPixelShader128bitRT>() ? FDataDrivenShaderPlatformInfo::GetRequiresExplicit128bitRT(Parameters.Platform) : true)
57 Возвращает true
```

<a id="sym-1520072"></a>

## TOneColorPixelShaderMRT::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/OneColorShader.cpp, строка 60 · function

```
void TOneColorPixelShaderMRT::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 60–77

```
62 Вызывает FOneColorPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
64 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
65 Если (PermutationVector.Get<TOneColorPixelShaderMRT::TOneColorPixelShader128bitRT>())
67   Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
70 Объявляет — const int32 NumOutputs = PermutationVector.Get<TOneColorPixelShaderMRT::TOneColorPixelShaderNumOutputs>();
71 Объявляет — const int32 NumUintOutputs = PermutationVector.Get<TOneColorPixelShaderMRT::TOneColorPixelNumUintOutputs>();
72 Объявляет — const int32 UintOutputStartIndex = NumOutputs - NumUintOutputs;
73 Цикл — for (int32 UintTargetIndex = 0; UintTargetIndex < NumUintOutputs; UintTargetIndex++)
75   Вызывает OutEnvironment.SetRenderTargetOutputFormat(UintOutputStartIndex + UintTargetIndex, PF_R32_UINT)
```

<a id="sym-1520073"></a>

## FFillTextureCS::FFillTextureCS

Source/Runtime/RenderCore/Private/OneColorShader.cpp, строка 84 · prototype

```
FFillTextureCS::FFillTextureCS()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520074"></a>

## FFillTextureCS::FFillTextureCS

Source/Runtime/RenderCore/Private/OneColorShader.cpp, строка 85 · function

```
FFillTextureCS::FFillTextureCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 85–93

```
86 Инициализирует — : FGlobalShader(Initializer)
88 Вызывает FillValue.Bind(Initializer.ParameterMap, TEXT("FillValue"), SPF_Mandatory)
89 Вызывает Params0.Bind(Initializer.ParameterMap, TEXT("Params0"), SPF_Mandatory)
90 Вызывает Params1.Bind(Initializer.ParameterMap, TEXT("Params1"), SPF_Mandatory)
91 Вызывает Params2.Bind(Initializer.ParameterMap, TEXT("Params2"), SPF_Optional)
92 Вызывает FillTexture.Bind(Initializer.ParameterMap, TEXT("FillTexture"), SPF_Mandatory)
```

<a id="sym-1520075"></a>

## FFillTextureCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/OneColorShader.cpp, строка 95 · function

```
bool FFillTextureCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-1520076"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPipelineCacheUtilities,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1520077"></a>

## UE::PipelineCacheUtilities::Private::operator <<

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 51 · function

```
FArchive & UE::PipelineCacheUtilities::Private::operator <<(FArchive & Ar,FStableKeysSerializedHeader & Info)
```

Границы Ctags · строки 51–54

```
53 Возвращает Ar << Info.Magic << Info.Version << Info.NumEntries
```

<a id="sym-1520078"></a>

## UE::PipelineCacheUtilities::Private::operator <<

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 106 · function

```
FArchive & UE::PipelineCacheUtilities::Private::operator <<(FArchive & Ar,FStablePipelineCacheSerializedHeader & Info)
```

Границы Ctags · строки 106–109

```
108 Возвращает Ar << Info.Magic << Info.Version << Info.Sizeof_FPipelineCacheFileFormatPSO << Info.NumStableKeyEntries << Info.NumPermutationGroups << Info.DataSize << Info.UncompressedSize << Info.TargetPlatform
```

<a id="sym-1520079"></a>

## UE::PipelineCacheUtilities::Private::FIndexedHashAndFNameProxyArchive::FIndexedHashAndFNameProxyArchive

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 133 · function

```
UE::PipelineCacheUtilities::Private::FIndexedHashAndFNameProxyArchive::FIndexedHashAndFNameProxyArchive(FArchive & InInnerArchive)
```

AST · строки 133–135

```
134 Инициализирует — : FNameAsStringIndexProxyArchive(InInnerArchive)
135 Пустое тело функции.
```

<a id="sym-1520080"></a>

## UE::PipelineCacheUtilities::Private::operator <<

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 140 · function

```
FArchive & UE::PipelineCacheUtilities::Private::operator <<(FIndexedHashAndFNameProxyArchive & Ar,FShaderHash & Hash)
```

Границы Ctags · строки 140–184

```
142 Если (Ar.IsLoading())
144   Объявляет — uint64 Index64 = ReadVarUIntFromArchive(Ar.InnerArchive);
147   Если (Index64 == 0)
149     Вызывает Ar.InnerArchive.Serialize(&Hash.Hash, sizeof(Hash.Hash))
151     Вызывает Ar.HashesLoaded.Add(Hash)
153   Иначе
155     Объявляет — int32 Index = static_cast<int32>(Index64 - 1);
156     Если (Index >= 0 && Index < Ar.HashesLoaded.Num())
158       Записывает в Hash значение Ar.HashesLoaded[Index]
160     Иначе
162       Вызывает Ar.SetError()
166 Иначе
169   Объявляет — FSetElementId Id = Ar.HashesSeenOnSave.FindId(Hash);
170   Если (Id.IsValidId())
172     Объявляет — int32 Index = Id.AsInteger();
173     Вызывает WriteVarUIntToArchive(Ar.InnerArchive, uint64(Index) + 1)
175   Иначе
177     Вызывает WriteVarUIntToArchive(Ar.InnerArchive, 0ULL)
178     Вызывает Ar.InnerArchive.Serialize(&Hash.Hash, sizeof(Hash.Hash))
180     Вызывает Ar.HashesSeenOnSave.Add(Hash)
183 Возвращает Ar
```

<a id="sym-1520081"></a>

## UE::PipelineCacheUtilities::Private::SanityCheckActiveSlots

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 188 · function

```
bool UE::PipelineCacheUtilities::Private::SanityCheckActiveSlots(const FPermsPerPSO & PermDescriptor)
```

AST · строки 188–223

```
190 Вызывает check(PermDescriptor.PSO != nullptr)
191 Выбор ветви — switch (PermDescriptor.PSO->Type)
193   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
194     Вызывает check(PermDescriptor.ActivePerSlot[SF_Compute])
196     Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(PermDescriptor.ActivePerSlot); ++Idx)
198       Вызывает check(Idx == SF_Compute || !PermDescriptor.ActivePerSlot[Idx])
200     Выходит из ближайшего цикла или switch — break;
202   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
204     Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(PermDescriptor.ActivePerSlot); ++Idx)
206       Вызывает check(Idx == SF_Vertex || Idx == SF_Mesh || Idx == SF_Amplification || Idx == SF_Pixel || Idx == SF_Geometry || !PermDescriptor.ActivePerSlot[Idx])
208     Выходит из ближайшего цикла или switch — break;
210   Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
212     Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(PermDescriptor.ActivePerSlot); ++Idx)
214       Вызывает check(Idx == SF_RayGen || Idx == SF_RayMiss || Idx == SF_RayHitGroup || Idx == SF_RayCallable || !PermDescriptor.ActivePerSlot[Idx])
216     Выходит из ближайшего цикла или switch — break;
218   Ветка default
219     Вызывает checkNoEntry()
220     Выходит из ближайшего цикла или switch — break;
222 Возвращает true
```

<a id="sym-1520082"></a>

## UE::PipelineCacheUtilities::Private::SaveActiveSlots

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 226 · function

```
void UE::PipelineCacheUtilities::Private::SaveActiveSlots(FArchive & Ar,const FPermsPerPSO & PermDescriptor)
```

AST · строки 226–239

```
228 Операция — static_assert(SF_NumFrequencies <= 16, "Increase the bit width of the underlying format");
229 Вызывает checkf(UE_ARRAY_COUNT(PermDescriptor.ActivePerSlot) <= 16, TEXT("Increase the bit width of the underlying format"))
231 Объявляет — uint16 ActiveMask = 0;
232 Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(PermDescriptor.ActivePerSlot); ++Idx)
234   Обновляет ActiveMask операцией <<= с 1
235   Обновляет ActiveMask операцией |= с (PermDescriptor.ActivePerSlot[Idx] ? 1 : 0)
238 Операция — Ar << ActiveMask
```

<a id="sym-1520083"></a>

## UE::PipelineCacheUtilities::Private::LoadActiveSlots

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 241 · function

```
void UE::PipelineCacheUtilities::Private::LoadActiveSlots(FArchive & Ar,FPermsPerPSO & PermDescriptor)
```

AST · строки 241–254

```
243 Операция — static_assert(SF_NumFrequencies <= 16, "Increase the bit width of the underlying format");
244 Вызывает checkf(UE_ARRAY_COUNT(PermDescriptor.ActivePerSlot) <= 16, TEXT("Increase the bit width of the underlying format"))
246 Объявляет — uint16 ActiveMask = 0;
247 Операция — Ar << ActiveMask
249 Цикл — for (int32 Idx = UE_ARRAY_COUNT(PermDescriptor.ActivePerSlot) - 1; Idx >= 0; --Idx)
251   Записывает в PermDescriptor.ActivePerSlot[Idx] значение (ActiveMask & 1) != 0
252   Обновляет ActiveMask операцией >>= с 1
```

<a id="sym-1520084"></a>

## UE::PipelineCacheUtilities::Private::SavePermutation

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 257 · function

```
void UE::PipelineCacheUtilities::Private::SavePermutation(FArchive & Ar,const FPermsPerPSO & PermDescriptor,const UE::PipelineCacheUtilities::FPermutation & Perm,int64 TotalNumberOfShaderKeys)
```

AST · строки 257–269

```
259 Вызывает check(Ar.IsSaving())
260 Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(Perm.Slots); ++Idx)
262   Если (PermDescriptor.ActivePerSlot[Idx])
264     Вызывает checkf(Perm.Slots[Idx] < TotalNumberOfShaderKeys, TEXT("Slot %d contains impossible stable shader key index %d (more than %lld we have)"), Idx, Perm.Slots[Idx], TotalNumberOfShaderKeys)
266     Вызывает WriteVarIntToArchive(Ar, Perm.Slots[Idx])
```

<a id="sym-1520085"></a>

## UE::PipelineCacheUtilities::Private::LoadPermutation

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 271 · function

```
void UE::PipelineCacheUtilities::Private::LoadPermutation(FArchive & Ar,const FPermsPerPSO & PermDescriptor,UE::PipelineCacheUtilities::FPermutation & Perm,int64 TotalNumberOfShaderKeys)
```

AST · строки 271–288

```
273 Вызывает check(Ar.IsLoading())
274 Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(Perm.Slots); ++Idx)
276   Если (PermDescriptor.ActivePerSlot[Idx])
278     Объявляет — int64 StableShaderKeyIndex = ReadVarIntFromArchive(Ar);
279     Вызывает checkf(StableShaderKeyIndex < TotalNumberOfShaderKeys, TEXT("Slot %d would contain impossible stable shader key index %lld (more than %lld we have)"), Idx, StableShaderKeyIndex, TotalNumberOfShaderKeys)
281     Записывает в Perm.Slots[Idx] значение static_cast<int32>(StableShaderKeyIndex)
283   Иначе
285     Записывает в Perm.Slots[Idx] значение 0
```

<a id="sym-1520086"></a>

## UE::PipelineCacheUtilities::LoadStableKeysFile

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 303 · function

```
bool UE::PipelineCacheUtilities::LoadStableKeysFile(const FStringView & Filename,TArray<FStableShaderKeyAndValue> & InOutArray)
```

Границы Ctags · строки 303–384

```
305 Объявляет — TUniquePtr<FArchive> FileArchiveInner(IFileManager::Get().CreateFileReader(*FString::ConstructFromPtrSize(Filename.GetData(), Filename.Len())));
306 Если (!FileArchiveInner)
308   Возвращает false
311 Объявляет — TUniquePtr<FArchive> Archive(new FNameAsStringIndexProxyArchive(*FileArchiveInner.Get()));
312 Объявляет — UE::PipelineCacheUtilities::Private::FStableKeysSerializedHeader Header;
313 Объявляет — UE::PipelineCacheUtilities::Private::FStableKeysSerializedHeader SupportedHeader;
315 Операция — *Archive << Header
317 Если (Header.Magic != SupportedHeader.Magic)
319   Возвращает false
323 Если (Header.Version != SupportedHeader.Version)
325   Возвращает false
328 Объявляет — TArray<FShaderHash> Hashes;
329 Объявляет — int32 NumHashes;
330 Операция — *Archive << NumHashes
331 Вызывает Hashes.AddUninitialized(NumHashes)
332 Цикл — for (int32 IdxHash = 0; IdxHash < NumHashes; ++IdxHash)
334   Операция — *Archive << Hashes[IdxHash]
337 Вызывает InOutArray.Reserve(Header.NumEntries)
338 Цикл — for (int64 Idx = 0; Idx < Header.NumEntries; ++Idx)
340   Объявляет — FStableShaderKeyAndValue Item;
341   Объявляет — int8 CompactNamesNum = -1;
342   Операция — *Archive << CompactNamesNum
343   Если (CompactNamesNum > 0)
345     Вызывает Item.ClassNameAndObjectPath.ObjectClassAndPath.AddDefaulted(CompactNamesNum)
347     Цикл — for (int IdxName = 0; IdxName < (int)CompactNamesNum; ++IdxName)
349       Операция — *Archive << Item.ClassNameAndObjectPath.ObjectClassAndPath[IdxName]
353   Операция — *Archive << Item.ShaderType
354   Операция — *Archive << Item.ShaderClass
355   Операция — *Archive << Item.MaterialDomain
356   Операция — *Archive << Item.FeatureLevel
357   Операция — *Archive << Item.QualityLevel
358   Операция — *Archive << Item.TargetFrequency
359   Операция — *Archive << Item.TargetPlatform
360   Операция — *Archive << Item.VFType
361   Операция — *Archive << Item.PermutationId
363   Объявляет — auto ReadHash = [&Hashes, &Item](FArchive& Archive, FShaderHash& OutHash) -> bool { uint64 HashIdx = ReadVarUIntFromArchive(Archive); if (HashIdx >= Hashes.Num()) { return false; } OutHash = Hashes[static_cast<int32>(HashIdx)]; return true; };
374   Объявляет — bool bOk = ReadHash(*Archive, Item.PipelineHash) && ReadHash(*Archive, Item.OutputHash);
375   Если (!bOk)
377     Возвращает false
379   Вызывает Item.ComputeKeyHash()
380   Вызывает InOutArray.Add(Item)
383 Возвращает true
```

<a id="sym-1520087"></a>

## UE::PipelineCacheUtilities::LoadStableKeysFile::__anon10fba2b10102

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 364 · function

```
bool UE::PipelineCacheUtilities::LoadStableKeysFile::__anon10fba2b10102(FArchive& Archive, FShaderHash& OutHash)
```

Лямбда AST · строки 364–372

```
363 Захват лямбды — [&Hashes, &Item]
365 Объявляет — uint64 HashIdx = ReadVarUIntFromArchive(Archive);
366 Если (HashIdx >= Hashes.Num())
368   Возвращает false
370 Записывает в OutHash значение Hashes[static_cast<int32>(HashIdx)]
371 Возвращает true
```

<a id="sym-1520088"></a>

## UE::PipelineCacheUtilities::LoadMultipleStableKeysFiles

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 388 · function

```
uint32 UE::PipelineCacheUtilities::LoadMultipleStableKeysFiles(TArrayView<const FStringView> FileNames,FStableShaderSet & StableMap)
```

Границы Ctags · строки 388–432

```
390 Объявляет — TArray<TArray<FStableShaderKeyAndValue>> StableArrays;
391 Вызывает StableArrays.AddDefaulted(FileNames.Num())
392 Вызывает ParallelFor(FileNames.Num(), [&StableArrays, &FileNames](int32 Index) { LoadStableKeysFile(FileNames[Index], StableArrays[Index]); })
393 Объявляет — uint32 MergedCount = 0;
395 Если (StableArrays.Num() > 0)
398   Вызывает StableArrays.Sort([](const TArray<FStableShaderKeyAndValue>& A, const TArray<FStableShaderKeyAndValue>& B) { return (A.Num() > B.Num()); })
400   Объявляет — const int32 StableArrayCount = Algo::TransformAccumulate(StableArrays, &TArray<FStableShaderKeyAndValue>::Num, 0);
401   Вызывает StableMap.Reserve(StableMap.Num() + StableArrayCount)
403   Объявляет — bool bFirst = true;
404   Перебор — for (const TArray<FStableShaderKeyAndValue>& StableArray : StableArrays)
407     Обновляет MergedCount операцией += с StableArray.IsEmpty() ? 0 : 1
409     Если (bFirst)
411       Записывает в bFirst значение false
412       Перебор — for (const FStableShaderKeyAndValue& Shader : StableArray)
414         Вызывает StableMap.Add(MakeUnique<FStableShaderKeyAndValue>(Shader))
417     Иначе
419       Перебор — for (const FStableShaderKeyAndValue& Shader : StableArray)
422         Если (!StableMap.ContainsByHash(GetTypeHash(Shader), Shader))
424           Вызывает StableMap.Add(MakeUnique<FStableShaderKeyAndValue>(Shader))
431 Возвращает MergedCount
```

<a id="sym-1520089"></a>

## UE::PipelineCacheUtilities::LoadMultipleStableKeysFiles::__anon10fba2b10202

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 392 · function

```
UE::PipelineCacheUtilities::LoadMultipleStableKeysFiles::__anon10fba2b10202(int32 Index)
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [&StableArrays, &FileNames]
392 Вызывает LoadStableKeysFile(FileNames[Index], StableArrays[Index])
```

<a id="sym-1520090"></a>

## UE::PipelineCacheUtilities::LoadMultipleStableKeysFiles::__anon10fba2b10302

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 398 · function

```
UE::PipelineCacheUtilities::LoadMultipleStableKeysFiles::__anon10fba2b10302(const TArray<FStableShaderKeyAndValue>& A, const TArray<FStableShaderKeyAndValue>& B)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — []
398 Возвращает (A.Num() > B.Num())
```

<a id="sym-1520091"></a>

## UE::PipelineCacheUtilities::SaveStableKeysFile

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 434 · function

```
bool UE::PipelineCacheUtilities::SaveStableKeysFile(const FStringView & Filename,const FStableShaderSet & Values)
```

Границы Ctags · строки 434–505

```
436 Объявляет — TUniquePtr<FArchive> FileArchiveInner(IFileManager::Get().CreateFileWriter(*FString::ConstructFromPtrSize(Filename.GetData(), Filename.Len())));
437 Если (!FileArchiveInner)
439   Возвращает false
441 Объявляет — TUniquePtr<FArchive> Archive(new FNameAsStringIndexProxyArchive(*FileArchiveInner.Get()));
443 Объявляет — UE::PipelineCacheUtilities::Private::FStableKeysSerializedHeader Header;
444 Записывает в Header.NumEntries значение Values.Num()
446 Операция — *Archive << Header
449 Объявляет — TArray<FShaderHash> Hashes;
450 Объявляет — TMap<FShaderHash, int32> HashToIndex;
452 Объявляет — auto IndexHash = [&Hashes, &HashToIndex](const FShaderHash& Hash) { if (HashToIndex.Find(Hash) == nullptr) { Hashes.Add(Hash); HashToIndex.Add(Hash, Hashes.Num() - 1); } };
461 Перебор — for (const TUniquePtr<FStableShaderKeyAndValue>& Item : Values)
463   Вызывает IndexHash(Item->PipelineHash)
464   Вызывает IndexHash(Item->OutputHash)
467 Объявляет — int32 NumHashes = Hashes.Num();
468 Операция — *Archive << NumHashes
469 Цикл — for (int32 IdxHash = 0; IdxHash < NumHashes; ++IdxHash)
471   Операция — *Archive << Hashes[IdxHash]
475 Перебор — for (const TUniquePtr<FStableShaderKeyAndValue>& ConstItem : Values)
478   Объявляет — FStableShaderKeyAndValue& Item = const_cast<FStableShaderKeyAndValue&>(*ConstItem);
480   Объявляет — int8 CompactNamesNum = static_cast<int8>(Item.ClassNameAndObjectPath.ObjectClassAndPath.Num());
481   Вызывает ensure(Item.ClassNameAndObjectPath.ObjectClassAndPath.Num() < 256)
482   Операция — *Archive << CompactNamesNum
483   Цикл — for (int Idx = 0; Idx < (int)CompactNamesNum; ++Idx)
485     Операция — *Archive << Item.ClassNameAndObjectPath.ObjectClassAndPath[Idx]
488   Операция — *Archive << Item.ShaderType
489   Операция — *Archive << Item.ShaderClass
490   Операция — *Archive << Item.MaterialDomain
491   Операция — *Archive << Item.FeatureLevel
492   Операция — *Archive << Item.QualityLevel
493   Операция — *Archive << Item.TargetFrequency
494   Операция — *Archive << Item.TargetPlatform
495   Операция — *Archive << Item.VFType
496   Операция — *Archive << Item.PermutationId
498   Объявляет — uint64 PipelineHashIdx = static_cast<uint64>(*HashToIndex.Find(Item.PipelineHash));
499   Вызывает WriteVarUIntToArchive(*Archive, PipelineHashIdx)
500   Объявляет — uint64 OutputHashIdx = static_cast<uint64>(*HashToIndex.Find(Item.OutputHash));
501   Вызывает WriteVarUIntToArchive(*Archive, OutputHashIdx)
504 Возвращает true
```

<a id="sym-1520092"></a>

## UE::PipelineCacheUtilities::SaveStableKeysFile::__anon10fba2b10402

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 453 · function

```
UE::PipelineCacheUtilities::SaveStableKeysFile::__anon10fba2b10402(const FShaderHash& Hash)
```

Лямбда AST · строки 453–459

```
452 Захват лямбды — [&Hashes, &HashToIndex]
454 Если (HashToIndex.Find(Hash) == nullptr)
456   Вызывает Hashes.Add(Hash)
457   Вызывает HashToIndex.Add(Hash, Hashes.Num() - 1)
```

<a id="sym-1520093"></a>

## UE::PipelineCacheUtilities::SaveStablePipelineCacheFile

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 507 · function

```
bool UE::PipelineCacheUtilities::SaveStablePipelineCacheFile(const FString & OutputFilename,const TArray<FPermsPerPSO> & StableResults,const TArray<FStableShaderKeyAndValue> & StableShaderKeyIndexTable)
```

Границы Ctags · строки 507–628

```
509 Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileWriter(*OutputFilename));
510 Если (!Archive)
512   Возвращает false
515 Объявляет — UE::PipelineCacheUtilities::Private::FStablePipelineCacheSerializedHeader Header;
516 Записывает в Header.NumStableKeyEntries значение StableShaderKeyIndexTable.Num()
519 Записывает в Header.NumPermutationGroups значение StableResults.Num()
522 Записывает в Header.TargetPlatform значение StableShaderKeyIndexTable.Num() > 0 ? StableShaderKeyIndexTable[0].TargetPlatform.ToString() : TEXT("")
524 Объявляет — TArray<uint8> CompressedMemory;
527 Объявляет — TArray<uint8> UncompressedMemory;
528 Объявляет — FMemoryWriter PlainMemWriter(UncompressedMemory);
529 Объявляет — UE::PipelineCacheUtilities::Private::FIndexedHashAndFNameProxyArchive MemWriter(PlainMemWriter);
531 Вызывает MemWriter.SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
532 Объявляет — uint32 CacheVersion = FPipelineCacheFileFormatCurrentVersion;
533 Операция — MemWriter << CacheVersion
537 Перебор — for (const FStableShaderKeyAndValue& ConstItem : StableShaderKeyIndexTable)
540   Объявляет — FStableShaderKeyAndValue& Item = const_cast<FStableShaderKeyAndValue&>(ConstItem);
542   Объявляет — int8 CompactNamesNum = static_cast<int8>(Item.ClassNameAndObjectPath.ObjectClassAndPath.Num());
543   Вызывает ensure(Item.ClassNameAndObjectPath.ObjectClassAndPath.Num() < 256)
544   Операция — MemWriter << CompactNamesNum
545   Цикл — for (int Idx = 0; Idx < (int)CompactNamesNum; ++Idx)
547     Операция — MemWriter << Item.ClassNameAndObjectPath.ObjectClassAndPath[Idx]
550   Операция — MemWriter << Item.ShaderType
551   Операция — MemWriter << Item.ShaderClass
552   Операция — MemWriter << Item.MaterialDomain
553   Операция — MemWriter << Item.FeatureLevel
554   Операция — MemWriter << Item.QualityLevel
555   Операция — MemWriter << Item.TargetFrequency
556   Операция — MemWriter << Item.TargetPlatform
557   Операция — MemWriter << Item.VFType
558   Операция — MemWriter << Item.PermutationId
559   Операция — MemWriter << Item.PipelineHash
563 Объявляет — int64 TotalNumberOfStableShaderKeys = StableShaderKeyIndexTable.Num();
564 Перебор — for (const FPermsPerPSO& Item : StableResults)
566   Ветка препроцессора — #if DO_CHECK
567     Вызывает check(UE::PipelineCacheUtilities::Private::SanityCheckActiveSlots(Item))
569   Вызывает UE::PipelineCacheUtilities::Private::SaveActiveSlots(MemWriter, Item)
571   Объявляет — FPipelineCacheFileFormatPSO NewPSO = *Item.PSO;
573   Записывает в NewPSO.ComputeDesc.ComputeShader значение FShaderHash()
574   Записывает в NewPSO.GraphicsDesc.VertexShader значение FShaderHash()
575   Записывает в NewPSO.GraphicsDesc.FragmentShader значение FShaderHash()
576   Записывает в NewPSO.GraphicsDesc.GeometryShader значение FShaderHash()
577   Записывает в NewPSO.GraphicsDesc.MeshShader значение FShaderHash()
578   Записывает в NewPSO.GraphicsDesc.AmplificationShader значение FShaderHash()
579   Записывает в NewPSO.RayTracingDesc.ShaderHash значение FShaderHash()
581   Ветка препроцессора — #if !PSO_COOKONLY_DATA
582     Операция — #error "This code should not be compiled without the editoronly data."
585   Операция — MemWriter << NewPSO
587   Вызывает WriteVarUIntToArchive(MemWriter, NewPSO.UsageMask)
588   Вызывает WriteVarIntToArchive(MemWriter, NewPSO.BindCount)
590   Объявляет — int64 NumPermutations = Item.Permutations.Num();
591   Вызывает WriteVarIntToArchive(MemWriter, NumPermutations)
593   Перебор — for (const UE::PipelineCacheUtilities::FPermutation& Perm : Item.Permutations)
595     Вызывает UE::PipelineCacheUtilities::Private::SavePermutation(MemWriter, Item, Perm, TotalNumberOfStableShaderKeys)
599 Объявляет — int32 CompressedSizeEstimate = FCompression::CompressMemoryBound(UE::PipelineCacheUtilities::Private::FStablePipelineCacheSerializedHeader::CompressionMethod, UncompressedMemory.Num());
600 Вызывает CompressedMemory.AddDefaulted(CompressedSizeEstimate)
602 Объявляет — int32 RealCompressedSize = CompressedSizeEstimate;
603 Объявляет — const bool bCompressed = FCompression::CompressMemory( UE::PipelineCacheUtilities::Private::FStablePipelineCacheSerializedHeader::CompressionMethod, CompressedMemory.GetData(), RealCompressedSize, UncompressedMemory.GetData(), UncompressedMemory.Num());
611 Если (!bCompressed || RealCompressedSize >= UncompressedMemory.Num())
613   Записывает в CompressedMemory значение UncompressedMemory
614   Записывает в Header.UncompressedSize значение 0
615   Записывает в Header.DataSize значение UncompressedMemory.Num()
617 Иначе
619   Записывает в Header.UncompressedSize значение UncompressedMemory.Num()
620   Записывает в Header.DataSize значение RealCompressedSize
624 Операция — *Archive << Header
625 Вызывает Archive->Serialize(CompressedMemory.GetData(), Header.DataSize)
627 Возвращает true
```

<a id="sym-1520094"></a>

## UE::PipelineCacheUtilities::LoadStablePipelineCacheFile

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 630 · function

```
bool UE::PipelineCacheUtilities::LoadStablePipelineCacheFile(const FString & Filename,const FStableShaderSet & StableMap,TSet<FPipelineCacheFileFormatPSO> & OutPSOs,FName & OutTargetPlatform,int32 & OutPSOsRejected,int32 & OutPSOsMerged)
```

Границы Ctags · строки 630–877

```
632 Объявляет — TUniquePtr<FArchive> FileArchiveInner(IFileManager::Get().CreateFileReader(*Filename));
633 Если (!FileArchiveInner)
635   Возвращает false
638 Объявляет — TUniquePtr<FArchive> Archive(new FNameAsStringIndexProxyArchive(*FileArchiveInner.Get()));
639 Объявляет — UE::PipelineCacheUtilities::Private::FStablePipelineCacheSerializedHeader Header;
640 Объявляет — UE::PipelineCacheUtilities::Private::FStablePipelineCacheSerializedHeader SupportedHeader;
642 Операция — *Archive << Header
644 Если (Header.Magic != SupportedHeader.Magic)
646   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting %ls, wrong magic (0x%x vs expected 0x%x).", *Filename, int(Header.Magic), int(SupportedHeader.Magic))
647   Возвращает false
651 Если (Header.Version != SupportedHeader.Version)
653   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting %ls, version %d is not supported (current supported version is %d).", *Filename, int(Header.Version), int(SupportedHeader.Version))
654   Возвращает false
657 Если (Header.Sizeof_FPipelineCacheFileFormatPSO != SupportedHeader.Sizeof_FPipelineCacheFileFormatPSO)
659   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting %ls, different size of FPipelineCacheFileFormatPSO, serialization issues possible (%u vs expected %u).", *Filename, Header.Sizeof_FPipelineCacheFileFormatPSO, SupportedHeader.Sizeof_FPipelineCacheFileFormatPSO)
660   Возвращает false
663 Записывает в OutTargetPlatform значение FName(Header.TargetPlatform)
665 Объявляет — TArray<uint8> UncompressedMemory;
666 Если (Header.UncompressedSize != 0)
668   Объявляет — TArray<uint8> CompressedMemory;
669   Вызывает CompressedMemory.AddUninitialized(Header.DataSize)
670   Вызывает Archive->Serialize(CompressedMemory.GetData(), Header.DataSize)
672   Вызывает UncompressedMemory.AddUninitialized(Header.UncompressedSize)
673   Объявляет — const bool bDecompressed = FCompression::UncompressMemory( UE::PipelineCacheUtilities::Private::FStablePipelineCacheSerializedHeader::CompressionMethod, UncompressedMemory.GetData(), UncompressedMemory.Num(), CompressedMemory.GetData(), CompressedMemory.Num() );
681   Если (!bDecompressed)
683     Возвращает false
686 Иначе
689   Вызывает UncompressedMemory.AddUninitialized(Header.DataSize)
690   Вызывает Archive->Serialize(UncompressedMemory.GetData(), Header.DataSize)
694 Объявляет — FMemoryReader PlainMemReader(UncompressedMemory);
695 Объявляет — UE::PipelineCacheUtilities::Private::FIndexedHashAndFNameProxyArchive MemReader(PlainMemReader);
697 Объявляет — uint32 CacheVersion = FPipelineCacheFileFormatCurrentVersion;
698 Операция — MemReader << CacheVersion
700 Вызывает MemReader.SetGameNetVer(CacheVersion)
703 Объявляет — TArray<FStableShaderKeyAndValue> SavedStableKeys;
704 Вызывает SavedStableKeys.Reserve(Header.NumStableKeyEntries)
705 Цикл — for (int32 StableKeyIdx = 0; StableKeyIdx < Header.NumStableKeyEntries; ++StableKeyIdx)
707   Объявляет — FStableShaderKeyAndValue Item;
709   Объявляет — int8 CompactNamesNum;
710   Операция — MemReader << CompactNamesNum
711   Цикл — for (int32 Idx = 0; Idx < (int32)CompactNamesNum; ++Idx)
713     Объявляет — FName PathElement;
714     Операция — MemReader << PathElement
715     Вызывает Item.ClassNameAndObjectPath.ObjectClassAndPath.Add(PathElement)
718   Операция — MemReader << Item.ShaderType
719   Операция — MemReader << Item.ShaderClass
720   Операция — MemReader << Item.MaterialDomain
721   Операция — MemReader << Item.FeatureLevel
722   Операция — MemReader << Item.QualityLevel
723   Операция — MemReader << Item.TargetFrequency
724   Операция — MemReader << Item.TargetPlatform
725   Операция — MemReader << Item.VFType
726   Операция — MemReader << Item.PermutationId
727   Операция — MemReader << Item.PipelineHash
729   Вызывает SavedStableKeys.Add(Item)
733 Объявляет — TArray<FShaderHash> HashesForStableKeys;
734 Вызывает HashesForStableKeys.AddUninitialized(SavedStableKeys.Num())
736 Объявляет — FGraphEventArray RemappingStableKeysTasks;
737 Объявляет — int32 NumRemappingTasks = FPlatformMisc::NumberOfWorkerThreadsToSpawn();
738 Объявляет — int32 NumKeysPerTask = FMath::Max(SavedStableKeys.Num() / NumRemappingTasks, 1);
740 Цикл — for (int32 FirstKey = 0; FirstKey < SavedStableKeys.Num();)
742   Объявляет — int32 KeysToRemapThisTask = FMath::Min(NumKeysPerTask, SavedStableKeys.Num() - FirstKey);
743   Вызывает RemappingStableKeysTasks.Add( FFunctionGraphTask::CreateAndDispatchWhenReady([FirstKey, KeysToRemapThisTask, &SavedStableKeys, &StableMap, &HashesForStableKeys, &OutTargetPlatform] { for (int32 IdxKey = 0; IdxKey < KeysToRemapThisTask; ++IdxKey) { int32 AbsKeyIdx = FirstKey + IdxKey; // should be safe to do as there's no overlap between the key ranges SavedStableKeys[AbsKeyIdx].ComputeKeyHash(); FShaderHash Match = FShaderHash(); if (const TUniquePtr<FStableShaderKeyAndValue>* ShaderKeyPtr = StableMap.Find(SavedStableKeys[AbsKeyIdx])) { check((*ShaderKeyPtr)->OutputHash != FShaderHash()); check(OutTargetPlatform == (*ShaderKeyPtr)->TargetPlatform); Match = (*ShaderKeyPtr)->OutputHash; } HashesForStableKeys[AbsKeyIdx] = Match; } }, TStatId()) )
765   Обновляет FirstKey операцией += с KeysToRemapThisTask
772 Объявляет — int64 TotalNumberOfShaderKeys = SavedStableKeys.Num();
773 Объявляет — TArray<FPermsPerPSO> PermutationGroups;
774 Объявляет — TArray<FPipelineCacheFileFormatPSO> OriginalPSOs;
775 Вызывает PermutationGroups.Reserve(Header.NumPermutationGroups)
776 Вызывает OriginalPSOs.AddDefaulted(Header.NumPermutationGroups)
777 Цикл — for (int64 PermutationGroupIdx = 0; PermutationGroupIdx < Header.NumPermutationGroups; ++PermutationGroupIdx)
779   Объявляет — FPermsPerPSO Item;
780   Вызывает UE::PipelineCacheUtilities::Private::LoadActiveSlots(MemReader, Item)
782   Ветка препроцессора — #if !PSO_COOKONLY_DATA
783     Операция — #error "This code should not be compiled without the editoronly data."
786   Операция — MemReader << OriginalPSOs[PermutationGroupIdx]
788   Записывает в OriginalPSOs[PermutationGroupIdx].UsageMask значение ReadVarUIntFromArchive(MemReader)
789   Записывает в OriginalPSOs[PermutationGroupIdx].BindCount значение ReadVarIntFromArchive(MemReader)
791   Записывает в Item.PSO значение &OriginalPSOs[PermutationGroupIdx]
792   Ветка препроцессора — #if DO_CHECK
793     Вызывает check(UE::PipelineCacheUtilities::Private::SanityCheckActiveSlots(Item))
796   Объявляет — int64 NumPermutations = ReadVarIntFromArchive(MemReader);
797   Вызывает Item.Permutations.Reserve(NumPermutations)
798   Цикл — for (int32 IdxPerm = 0; IdxPerm < NumPermutations; ++IdxPerm)
800     Объявляет — FPermutation Perm;
801     Вызывает UE::PipelineCacheUtilities::Private::LoadPermutation(MemReader, Item, Perm, TotalNumberOfShaderKeys)
803     Вызывает Item.Permutations.Add(Perm)
806   Вызывает PermutationGroups.Add(Item)
810 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(RemappingStableKeysTasks)
813 Объявляет — auto AddNewPSO = [&OutPSOs, &OutPSOsMerged, &OutPSOsRejected](const FPipelineCacheFileFormatPSO& NewPSO) { if (UNLIKELY(!NewPSO.Verify())) { ++OutPSOsRejected; } else if (FPipelineCacheFileFormatPSO* ExistingPSO = OutPSOs.Find(NewPSO)) { check(*ExistingPSO == NewPSO); ExistingPSO->UsageMask |= NewPSO.UsageMask; ExistingPSO->BindCount = FMath::Max(ExistingPSO->BindCount, NewPSO.BindCount); ++OutPSOsMerged; } else { OutPSOs.Add(NewPSO); } };
833 Перебор — for (const FPermsPerPSO& PermGroup : PermutationGroups)
835   Объявляет — FPipelineCacheFileFormatPSO NewPSO = *PermGroup.PSO;
837   Если (NewPSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::Graphics)
839     Перебор — for (const UE::PipelineCacheUtilities::FPermutation& Perm : PermGroup.Permutations)
841       Операция — #define UE_PCU_GET_SHADER_HASH_FOR_SLOT(ShaderFreq) \ (PermGroup.ActivePerSlot[ShaderFreq] ? HashesForStableKeys[Perm.Slots[ShaderFreq]] : FShaderHash())
844       Записывает в NewPSO.GraphicsDesc.VertexShader значение UE_PCU_GET_SHADER_HASH_FOR_SLOT(SF_Vertex)
845       Записывает в NewPSO.GraphicsDesc.FragmentShader значение UE_PCU_GET_SHADER_HASH_FOR_SLOT(SF_Pixel)
846       Записывает в NewPSO.GraphicsDesc.GeometryShader значение UE_PCU_GET_SHADER_HASH_FOR_SLOT(SF_Geometry)
847       Записывает в NewPSO.GraphicsDesc.MeshShader значение UE_PCU_GET_SHADER_HASH_FOR_SLOT(SF_Mesh)
848       Записывает в NewPSO.GraphicsDesc.AmplificationShader значение UE_PCU_GET_SHADER_HASH_FOR_SLOT(SF_Amplification)
850       Операция — #undef UE_PCU_GET_SHADER_HASH_FOR_SLOT
852       Вызывает AddNewPSO(NewPSO)
855   Иначе
855     Если (NewPSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::Compute)
857       Перебор — for (const UE::PipelineCacheUtilities::FPermutation& Perm : PermGroup.Permutations)
859         Записывает в NewPSO.ComputeDesc.ComputeShader значение HashesForStableKeys[Perm.Slots[SF_Compute]]
861         Вызывает AddNewPSO(NewPSO)
864     Иначе
864       Если (NewPSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::RayTracing)
866         Перебор — for (const UE::PipelineCacheUtilities::FPermutation& Perm : PermGroup.Permutations)
868           Объявляет — const EShaderFrequency Frequency = NewPSO.RayTracingDesc.Frequency;
869           Записывает в NewPSO.RayTracingDesc.ShaderHash значение HashesForStableKeys[Perm.Slots[Frequency]]
871           Вызывает AddNewPSO(NewPSO)
876 Возвращает true
```

<a id="sym-1520095"></a>

## UE::PipelineCacheUtilities::LoadStablePipelineCacheFile::__anon10fba2b10502

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 745 · function

```
UE::PipelineCacheUtilities::LoadStablePipelineCacheFile::__anon10fba2b10502
```

Лямбда AST · строки 745–762

```
744 Захват лямбды — [FirstKey, KeysToRemapThisTask, &SavedStableKeys, &StableMap, &HashesForStableKeys, &OutTargetPlatform]
746 Цикл — for (int32 IdxKey = 0; IdxKey < KeysToRemapThisTask; ++IdxKey)
748   Объявляет — int32 AbsKeyIdx = FirstKey + IdxKey;
750   Вызывает SavedStableKeys[AbsKeyIdx].ComputeKeyHash()
752   Объявляет — FShaderHash Match = FShaderHash();
753   Если (const TUniquePtr<FStableShaderKeyAndValue>* ShaderKeyPtr = StableMap.Find(SavedStableKeys[AbsKeyIdx]))
755     Вызывает check((*ShaderKeyPtr)->OutputHash != FShaderHash())
756     Вызывает check(OutTargetPlatform == (*ShaderKeyPtr)->TargetPlatform)
757     Записывает в Match значение (*ShaderKeyPtr)->OutputHash
760   Записывает в HashesForStableKeys[AbsKeyIdx] значение Match
```

<a id="sym-1520096"></a>

## UE::PipelineCacheUtilities::LoadStablePipelineCacheFile::__anon10fba2b10602

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 814 · function

```
UE::PipelineCacheUtilities::LoadStablePipelineCacheFile::__anon10fba2b10602(const FPipelineCacheFileFormatPSO& NewPSO)
```

Лямбда AST · строки 814–831

```
813 Захват лямбды — [&OutPSOs, &OutPSOsMerged, &OutPSOsRejected]
815 Если (UNLIKELY(!NewPSO.Verify()))
817   Операция — ++OutPSOsRejected
819 Иначе
819   Если (FPipelineCacheFileFormatPSO* ExistingPSO = OutPSOs.Find(NewPSO))
821     Вызывает check(*ExistingPSO == NewPSO)
822     Обновляет ExistingPSO->UsageMask операцией |= с NewPSO.UsageMask
823     Записывает в ExistingPSO->BindCount значение FMath::Max(ExistingPSO->BindCount, NewPSO.BindCount)
825     Операция — ++OutPSOsMerged
827   Иначе
829     Вызывает OutPSOs.Add(NewPSO)
```

<a id="sym-1520097"></a>

## UE::PipelineCacheUtilities::SaveChunkInfo

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 879 · function

```
bool UE::PipelineCacheUtilities::SaveChunkInfo(const FString & ShaderLibraryName,const int32 InChunkId,const TSet<FName> & InPackagesInChunk,const ITargetPlatform * TargetPlatform,const FString & PathToSaveTo,TArray<FString> & OutChunkFilenames)
```

Границы Ctags · строки 879–934

```
881 Объявляет — const FString InfoFile = FString::Printf(TEXT("%s_%s_Chunk%d.cacheinfo"), *TargetPlatform->PlatformName(), *ShaderLibraryName, InChunkId);
882 Объявляет — const FString FullPath = PathToSaveTo / InfoFile;
886 Объявляет — TArray<FName> ShaderFormats;
887 Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
888 Объявляет — TArray<FString> BundledFiles;
889 Перебор — for (FName ShaderFormat : ShaderFormats)
891   Объявляет — FString BundledFile = FString::Printf(TEXT("%s_Chunk%d_%s.stable.upipelinecache"), *ShaderLibraryName, InChunkId, *ShaderFormat.ToString());
892   Вызывает OutChunkFilenames.Add(BundledFile)
893   Вызывает BundledFiles.Add(BundledFile)
896 Объявляет — TUniquePtr<FArchive> AssetInfoWriter(IFileManager::Get().CreateFileWriter(*FullPath, FILEWRITE_NoFail));
897 Если (AssetInfoWriter)
899   Объявляет — FString JsonTcharText;
901   Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonTcharText);
902   Вызывает Writer->WriteObjectStart()
904   Вызывает Writer->WriteValue(TEXT("CacheChunkInfoVersion"), static_cast<int32>(UE::PipelineCacheUtilities::Private::FPSOCacheChunkInfo::EVersion::Current))
906   Вызывает Writer->WriteValue(TEXT("ChunkId"), InChunkId)
908   Вызывает Writer->WriteArrayStart(TEXT("OutputFilesPerFormat"))
909   Цикл — for (int32 Idx = 0, Num = ShaderFormats.Num(); Idx < Num; ++Idx)
911     Вызывает Writer->WriteObjectStart()
912     Вызывает Writer->WriteValue(TEXT("ShaderFormat"), ShaderFormats[Idx].ToString())
913     Вызывает Writer->WriteValue(TEXT("OutputFile"), BundledFiles[Idx])
914     Вызывает Writer->WriteObjectEnd()
916   Вызывает Writer->WriteArrayEnd()
918   Вызывает Writer->WriteArrayStart(TEXT("Packages"))
919   Цикл — for (TSet<FName>::TConstIterator Iter(InPackagesInChunk); Iter; ++Iter)
921     Вызывает Writer->WriteValue((*Iter).ToString())
923   Вызывает Writer->WriteArrayEnd()
925   Вызывает Writer->WriteObjectEnd()
926   Вызывает Writer->Close()
929   Объявляет — FTCHARToUTF8 JsonUtf8(*JsonTcharText);
930   Вызывает AssetInfoWriter->Serialize(const_cast<void*>(reinterpret_cast<const void*>(JsonUtf8.Get())), JsonUtf8.Length() * sizeof(UTF8CHAR))
933 Возвращает true
```

<a id="sym-1520098"></a>

## UE::PipelineCacheUtilities::FindAllChunkInfos

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 936 · function

```
void UE::PipelineCacheUtilities::FindAllChunkInfos(const FString & ShaderLibraryName,const FString & TargetPlatformName,const FString & PathToSearchIn,TArray<FString> & OutInfoFilenames)
```

Границы Ctags · строки 936–949

```
938 Объявляет — TArray<FString> AllCacheInfoFiles;
939 Вызывает IFileManager::Get().FindFiles(AllCacheInfoFiles, *PathToSearchIn, TEXT("cacheinfo"))
941 Объявляет — const FString Pattern = FString::Printf(TEXT("%s_%s"), *TargetPlatformName, *ShaderLibraryName);
942 Перебор — for (const FString& FoundFile : AllCacheInfoFiles)
944   Если (FoundFile.StartsWith(Pattern))
946     Вызывает OutInfoFilenames.Add(PathToSearchIn / FoundFile)
```

<a id="sym-1520099"></a>

## UE::PipelineCacheUtilities::LoadChunkInfo

Source/Runtime/RenderCore/Private/PipelineCacheUtilities.cpp, строка 951 · function

```
bool UE::PipelineCacheUtilities::LoadChunkInfo(const FString & Filename,const FString & InShaderFormat,int32 & OutChunkId,FString & OutChunkedCacheFilename,TSet<FName> & OutPackages)
```

Границы Ctags · строки 951–1084

```
953 Объявляет — TArray<uint8> FileData;
954 Если (!FFileHelper::LoadFileToArray(FileData, *Filename))
956   Возвращает false
959 Объявляет — FString JsonText;
960 Вызывает FFileHelper::BufferToString(JsonText, FileData.GetData(), FileData.Num())
962 Объявляет — TSharedPtr<FJsonObject> JsonObject;
963 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JsonText);
966 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
968   Возвращает false
973 Объявляет — TSharedPtr<FJsonValue> FileVersionValue = JsonObject->Values.FindRef(TEXT("CacheChunkInfoVersion"));
974 Если (!FileVersionValue.IsValid())
976   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting asset info file %ls: missing CacheChunkInfoVersion (damaged file?)", *Filename)
978   Возвращает false
981 Объявляет — const int32 FileVersion = static_cast<int32>(FileVersionValue->AsNumber());
982 Если (FileVersion != static_cast<int32>(UE::PipelineCacheUtilities::Private::FPSOCacheChunkInfo::EVersion::Current))
984   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting cache chunk info file %ls: expected version %d, got unsupported version %d.", *Filename, int(UE::PipelineCacheUtilities::Private::FPSOCacheChunkInfo::EVersion::Current), FileVersion)
986   Возвращает false
992 Объявляет — TSharedPtr<FJsonValue> ChunkIdValue = JsonObject->Values.FindRef(TEXT("ChunkId"));
993 Если (!ChunkIdValue.IsValid())
995   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting asset info file %ls: missing ChunkId (damaged file?)", *Filename)
997   Возвращает false
1000 Записывает в OutChunkId значение static_cast<int32>(ChunkIdValue->AsNumber())
1005 Вызывает OutChunkedCacheFilename.Empty()
1007 Объявляет — TSharedPtr<FJsonValue> OutputFilesPerFormatArrayValue = JsonObject->Values.FindRef(TEXT("OutputFilesPerFormat"));
1008 Если (!OutputFilesPerFormatArrayValue.IsValid())
1010   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting cache chunk info info file %ls: missing OutputFilesPerFormat array (damaged file?)", *Filename)
1012   Возвращает false
1015 Объявляет — TArray<TSharedPtr<FJsonValue>> OutputFilesPerFormatArray = OutputFilesPerFormatArrayValue->AsArray();
1016 Цикл — for (int32 IdxPair = 0, NumPairs = OutputFilesPerFormatArray.Num(); IdxPair < NumPairs; ++IdxPair)
1018   Объявляет — TSharedPtr<FJsonObject> Pair = OutputFilesPerFormatArray[IdxPair]->AsObject();
1019   Если (UNLIKELY(!Pair.IsValid()))
1021     Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting cache chunk info file %ls: OutputFilesPerFormat array contains unreadable mapping format #%d (damaged file?)", *Filename, IdxPair )
1025     Возвращает false
1028   Объявляет — TSharedPtr<FJsonValue> ShaderFormatJson = Pair->Values.FindRef(TEXT("ShaderFormat"));
1029   Если (UNLIKELY(!ShaderFormatJson.IsValid()))
1031     Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting cache chunk info file %ls: OutputFilesPerFormat array contains unreadable ShaderFormat %d (damaged file?)", *Filename, IdxPair )
1035     Возвращает false
1038   Объявляет — FString ShaderFormat = ShaderFormatJson->AsString();
1039   Если (ShaderFormat == InShaderFormat)
1041     Объявляет — TSharedPtr<FJsonValue> OutputFileValue = Pair->Values.FindRef(TEXT("OutputFile"));
1042     Если (UNLIKELY(!OutputFileValue.IsValid()))
1044       Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting cache chunk info file %ls: OutputFilesPerFormat array contains unreadable OutputFile %d (damaged file?)", *Filename, IdxPair )
1048       Возвращает false
1051     Записывает в OutChunkedCacheFilename значение OutputFileValue->AsString()
1052     Выходит из ближайшего цикла или switch — break;
1056 Если (OutChunkedCacheFilename.IsEmpty())
1058   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting cache chunk info file %ls: unable to determine output file format for shader format %ls", *Filename, *InShaderFormat )
1062   Возвращает false
1068 Объявляет — TSharedPtr<FJsonValue> PackagesArrayValue = JsonObject->Values.FindRef(TEXT("Packages"));
1069 Если (!PackagesArrayValue.IsValid())
1071   Вызывает UE_LOGF(LogPipelineCacheUtilities, Warning, "Rejecting cache chunk info info file %ls: missing Packages array (damaged file?)", *Filename)
1073   Возвращает false
1076 Объявляет — TArray<TSharedPtr<FJsonValue>> PackagesArray = PackagesArrayValue->AsArray();
1077 Цикл — for (int32 IdxPackage = 0, NumPackages = PackagesArray.Num(); IdxPackage < NumPackages; ++IdxPackage)
1079   Вызывает OutPackages.Add(FName(*PackagesArray[IdxPackage]->AsString()))
1083 Возвращает true
```

<a id="sym-1520100"></a>

## FPixelShaderUtils::FRasterizeToRectsVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/PixelShaderUtils.cpp, строка 14 · function

```
bool FPixelShaderUtils::FRasterizeToRectsVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–17

```
16 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1520101"></a>

## FPixelShaderUtils::DrawFullscreenTriangle

Source/Runtime/RenderCore/Private/PixelShaderUtils.cpp, строка 20 · function

```
void FPixelShaderUtils::DrawFullscreenTriangle(FRHICommandList & RHICmdList,uint32 InstanceCount)
```

AST · строки 20–32

```
22 Вызывает RHICmdList.SetStreamSource(0, GScreenRectangleVertexBuffer.VertexBufferRHI, 0)
24 Вызывает RHICmdList.DrawIndexedPrimitive( GScreenRectangleIndexBuffer.IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 3, /*StartIndex=*/ 6, /*NumPrimitives=*/ 1, /*NumInstances=*/ InstanceCount)
```

<a id="sym-1520102"></a>

## FPixelShaderUtils::DrawFullscreenQuad

Source/Runtime/RenderCore/Private/PixelShaderUtils.cpp, строка 35 · function

```
void FPixelShaderUtils::DrawFullscreenQuad(FRHICommandList & RHICmdList,uint32 InstanceCount)
```

AST · строки 35–47

```
37 Вызывает RHICmdList.SetStreamSource(0, GScreenRectangleVertexBuffer.VertexBufferRHI, 0)
39 Вызывает RHICmdList.DrawIndexedPrimitive( GScreenRectangleIndexBuffer.IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ InstanceCount)
```

<a id="sym-1520103"></a>

## FPixelShaderUtils::InitFullscreenPipelineState

Source/Runtime/RenderCore/Private/PixelShaderUtils.cpp, строка 50 · function

```
void FPixelShaderUtils::InitFullscreenPipelineState(FRHICommandList & RHICmdList,const FGlobalShaderMap * GlobalShaderMap,const TShaderRef<FShader> & PixelShader,FGraphicsPipelineStateInitializer & GraphicsPSOInit)
```

AST · строки 50–67

```
56 Объявляет — TShaderMapRef<FScreenVertexShaderVS> VertexShader(GlobalShaderMap);
58 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
59 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
60 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
61 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
63 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
64 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
65 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
66 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
```

<a id="sym-1520104"></a>

## FPixelShaderUtils::InitFullscreenMultiviewportPipelineState

Source/Runtime/RenderCore/Private/PixelShaderUtils.cpp, строка 69 · function

```
void FPixelShaderUtils::InitFullscreenMultiviewportPipelineState(FRHICommandList & RHICmdList,const FGlobalShaderMap * GlobalShaderMap,const TShaderRef<FShader> & PixelShader,FGraphicsPipelineStateInitializer & GraphicsPSOInit)
```

AST · строки 69–86

```
75 Объявляет — TShaderMapRef<FInstancedScreenVertexShaderVS> VertexShader(GlobalShaderMap);
77 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
78 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
79 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
80 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
82 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
83 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
84 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
85 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
```

<a id="sym-1520105"></a>

## RayTracing::ShouldForceRuntimeBLAS

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 23 · function

```
bool RayTracing::ShouldForceRuntimeBLAS()
```

AST · строки 23–27

```
25 Объявляет — static const bool bDebugForceRuntimeBLAS = CVarDebugForceRuntimeBLAS.GetValueOnAnyThread() != 0;
26 Возвращает bDebugForceRuntimeBLAS
```

<a id="sym-1520106"></a>

## FRayTracingGeometry::HasValidInitializer

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 33 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FRayTracingGeometry::HasValidInitializer() const
```

AST · строки 33–47

```
35 Объявляет — bool bAllSegmentsAreValid = Initializer.Segments.Num() > 0;
36 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
38   Если (!Segment.VertexBuffer)
40     Записывает в bAllSegmentsAreValid значение false
41     Вызывает checkf(Initializer.bTemplate || Initializer.OfflineData == nullptr, TEXT("RayTracingGeometry (%s) should not have OfflineData"), *Initializer.DebugName.ToString())
42     Выходит из ближайшего цикла или switch — break;
46 Возвращает bAllSegmentsAreValid
```

<a id="sym-1520107"></a>

## FRayTracingGeometry::SetInitializer

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 49 · function

```
void FRayTracingGeometry::SetInitializer(FRayTracingGeometryInitializer InInitializer)
```

AST · строки 49–60

```
54 Записывает в Initializer значение MoveTemp(InInitializer)
56 Если (!CVarDebugForceRuntimeBLAS.GetValueOnAnyThread())
58   Записывает в Initializer.OfflineDataHeader значение RawDataHeader
```

<a id="sym-1520108"></a>

## FRayTracingGeometry::InitRHIForStreaming

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 62 · function

```
void FRayTracingGeometry::InitRHIForStreaming(FRHIRayTracingGeometry * IntermediateGeometry,FRHIResourceReplaceBatcher & Batcher)
```

AST с фрагментами · строки 62–80

```
64 Вызывает checkf(IntermediateGeometry, TEXT("IntermediateGeometry should be valid when streaming-in ray tracing geometry.\n") TEXT("This will result in FRayTracingGeometry (%s) not being correctly initialized.\n"), *Initializer.DebugName.ToString() )
70 Вызывает checkf(RayTracingGeometryRHI, TEXT("RayTracingGeometryRHI (%s) must be valid when InitRHIForStreaming is called.\n"), *Initializer.DebugName.ToString())
72 Записывает в Initializer.Type значение ERayTracingGeometryInitializerType::Rendering
74 Вызывает Batcher.EnqueueReplace(RayTracingGeometryRHI, IntermediateGeometry)
76 Вызывает EnumAddFlags(GeometryState, EGeometryStateFlags::Valid)
77 Вызывает EnumAddFlags(GeometryState, EGeometryStateFlags::StreamedIn)
79 Вызывает GRayTracingGeometryManager->RefreshRegisteredGeometry(RayTracingGeometryHandle)
```

<a id="sym-1520109"></a>

## FRayTracingGeometry::ReleaseRHIForStreaming

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 82 · function

```
void FRayTracingGeometry::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 82–96

```
84 Вызывает RemoveBuildRequest()
86 Вызывает checkf(RayTracingGeometryRHI, TEXT("RayTracingGeometryRHI (%s) must be valid when ReleaseRHIForStreaming is called.\n"), *Initializer.DebugName.ToString())
88 Вызывает EnumRemoveFlags(GeometryState, EGeometryStateFlags::StreamedIn)
89 Вызывает EnumRemoveFlags(GeometryState, EGeometryStateFlags::Valid)
91 Вызывает Batcher.EnqueueReplace(RayTracingGeometryRHI, nullptr)
93 Записывает в Initializer.Type значение ERayTracingGeometryInitializerType::StreamingDestination
95 Вызывает GRayTracingGeometryManager->RefreshRegisteredGeometry(RayTracingGeometryHandle)
```

<a id="sym-1520110"></a>

## FRayTracingGeometry::RequestBuildIfNeeded

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 98 · function

```
void FRayTracingGeometry::RequestBuildIfNeeded(FRHICommandListBase & RHICmdList,ERTAccelerationStructureBuildPriority InBuildPriority)
```

AST · строки 98–105

```
100 Если (GetRequiresBuild())
102   Вызывает GRayTracingGeometryManager->RequestBuildAccelerationStructure(this, InBuildPriority)
103   Вызывает SetRequiresBuild(false)
```

<a id="sym-1520111"></a>

## FRayTracingGeometry::MakeResident

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 107 · function

```
void FRayTracingGeometry::MakeResident(FRHICommandList & RHICmdList)
```

AST с фрагментами · строки 107–126

```
109 Вызывает checkf(EnumHasAllFlags(GeometryState, EGeometryStateFlags::Evicted) && RayTracingGeometryRHI == nullptr, TEXT("Evicted FRayTracingGeometry (%s) should have evicted flag set and no RHI object."), *Initializer.DebugName.ToString())
111 Вызывает checkf(!EnumHasAllFlags(GeometryState, EGeometryStateFlags::StreamedIn), TEXT("Evicted FRayTracingGeometry (%s) shouldn't have StreamedIn flag set."), *Initializer.DebugName.ToString())
114 Если (!ensureMsgf(DynamicGeometrySharedBufferGenerationID == NonSharedVertexBuffers, TEXT("Cannot call MakeResident(...) on FRayTracingGeometry using shared vertex buffers.\n") TEXT("Dynamic geometry (%s) should be rebuilt instead."), *Initializer.DebugName.ToString()))
120   Завершает вызов без значения
123 Вызывает EnumRemoveFlags(GeometryState, EGeometryStateFlags::Evicted)
125 Вызывает InitRHI(RHICmdList)
```

<a id="sym-1520112"></a>

## FRayTracingGeometry::Evict

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 128 · function

```
void FRayTracingGeometry::Evict()
```

AST · строки 128–145

```
130 Вызывает checkf(!EnumHasAllFlags(GeometryState, EGeometryStateFlags::Evicted) && RayTracingGeometryRHI != nullptr, TEXT("RayTracingGeometry (%s) must not have been evicted already."), *Initializer.DebugName.ToString())
132 Вызывает checkf(!EnumHasAllFlags(GeometryState, EGeometryStateFlags::StreamedIn), TEXT("RayTracingGeometry (%s) must be streamed out before it can be evicted."), *Initializer.DebugName.ToString())
135 Вызывает RemoveBuildRequest()
136 Вызывает RayTracingGeometryRHI.SafeRelease()
137 Вызывает EnumAddFlags(GeometryState, EGeometryStateFlags::Evicted)
139 Вызывает GRayTracingGeometryManager->RefreshRegisteredGeometry(RayTracingGeometryHandle)
141 Если (!GroupHandle.IsNull())
143   Вызывает GRayTracingGeometryManager->RequestUpdateCachedRenderState(GroupHandle)
```

<a id="sym-1520113"></a>

## FRayTracingGeometry::CreateRayTracingGeometry

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 147 · function

```
void FRayTracingGeometry::CreateRayTracingGeometry(FRHICommandListBase & RHICmdList,ERTAccelerationStructureBuildPriority InBuildPriority)
```

AST · строки 147–211

```
150 Вызывает ReleaseRHI()
152 Если (RawData.Num())
154   Вызывает check(!RayTracing::ShouldForceRuntimeBLAS())
155   Вызывает check(Initializer.OfflineData == nullptr)
156   Записывает в Initializer.OfflineData значение &RawData
159 Если (HasValidInitializer())
162   Объявляет — const bool bWithNativeResource = Initializer.Type != ERayTracingGeometryInitializerType::StreamingDestination;
163   Если (bWithNativeResource)
165     Вызывает EnumAddFlags(GeometryState, EGeometryStateFlags::Valid)
168   Объявляет — const bool bWithOfflineData = Initializer.OfflineData != nullptr;
170   Если (IsRayTracingEnabled())
172     Записывает в RayTracingGeometryRHI значение RHICmdList.CreateRayTracingGeometry(Initializer)
176     Записывает в Initializer.OfflineData значение nullptr
178   Иначе
180     Вызывает EnumAddFlags(GeometryState, EGeometryStateFlags::Evicted)
183   Если (!bWithOfflineData)
186     Если (InBuildPriority != ERTAccelerationStructureBuildPriority::Skip)
188       Если (RayTracingGeometryRHI)
190         Вызывает GRayTracingGeometryManager->RequestBuildAccelerationStructure(this, InBuildPriority)
192       Вызывает SetRequiresBuild(false)
194     Иначе
194       Если (bWithNativeResource)
196         Вызывает SetRequiresBuild(true)
199   Иначе
201     Если (RayTracingGeometryRHI && RayTracingGeometryRHI->IsCompressed() && !Initializer.bTemplate)
203       Вызывает GRayTracingGeometryManager->RequestBuildAccelerationStructure(this, InBuildPriority)
206     Вызывает SetRequiresBuild(false)
210 Вызывает GRayTracingGeometryManager->RefreshRegisteredGeometry(RayTracingGeometryHandle)
```

<a id="sym-1520114"></a>

## FRayTracingGeometry::IsValid

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 213 · function

```
bool FRayTracingGeometry::IsValid() const
```

AST · строки 213–227

```
218 Объявляет — const bool bIsValid = EnumHasAllFlags(GeometryState, EGeometryStateFlags::Valid);
220 Если (bIsValid)
222   Вызывает checkf(Initializer.TotalPrimitiveCount > 0, TEXT("Valid RayTracingGeometry (%s) must have non-zero primitive count."), *Initializer.DebugName.ToString())
223   Вызывает checkf(RayTracingGeometryRHI != nullptr || EnumHasAllFlags(GeometryState, EGeometryStateFlags::Evicted), TEXT("Valid RayTracingGeometry (%s) must have valid RHI object or evicted flag set"), *Initializer.DebugName.ToString())
226 Возвращает bIsValid
```

<a id="sym-1520115"></a>

## FRayTracingGeometry::IsEvicted

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 229 · function

```
bool FRayTracingGeometry::IsEvicted() const
```

AST · строки 229–242

```
234 Объявляет — const bool bIsEvicted = EnumHasAllFlags(GeometryState, EGeometryStateFlags::Evicted);
236 Если (bIsEvicted)
238   Вызывает checkf(RayTracingGeometryRHI == nullptr, TEXT("Evicted RayTracingGeometry (%s) cannot have valid RHI object."), *Initializer.DebugName.ToString())
241 Возвращает bIsEvicted
```

<a id="sym-1520116"></a>

## FRayTracingGeometry::InitRHI

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 244 · function

```
void FRayTracingGeometry::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 244–253

```
246 Если (!IsRayTracingAllowed())
247   Завершает вызов без значения
249 Объявляет — ERTAccelerationStructureBuildPriority BuildPriority = (Initializer.Type != ERayTracingGeometryInitializerType::Rendering || Initializer.bTemplate) ? ERTAccelerationStructureBuildPriority::Skip : ERTAccelerationStructureBuildPriority::Normal;
252 Вызывает CreateRayTracingGeometry(RHICmdList, BuildPriority)
```

<a id="sym-1520117"></a>

## FRayTracingGeometry::ReleaseRHI

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 255 · function

```
void FRayTracingGeometry::ReleaseRHI()
```

AST · строки 255–262

```
257 Вызывает RemoveBuildRequest()
258 Вызывает RayTracingGeometryRHI.SafeRelease()
259 Записывает в GeometryState значение EGeometryStateFlags::Invalid
261 Вызывает GRayTracingGeometryManager->RefreshRegisteredGeometry(RayTracingGeometryHandle)
```

<a id="sym-1520118"></a>

## FRayTracingGeometry::RemoveBuildRequest

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 264 · function

```
void FRayTracingGeometry::RemoveBuildRequest()
```

AST · строки 264–270

```
266 Если (HasPendingBuildRequest())
268   Вызывает GRayTracingGeometryManager->RemoveBuildRequest(RayTracingBuildRequestIndex)
```

<a id="sym-1520119"></a>

## FRayTracingGeometry::InitResource

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 272 · function

```
void FRayTracingGeometry::InitResource(FRHICommandListBase & RHICmdList)
```

AST · строки 272–282

```
274 Вызывает ensureMsgf(IsRayTracingAllowed(), TEXT("FRayTracingGeometry (%s) should only be initialized when Ray Tracing is allowed."), *Initializer.DebugName.ToString())
276 Вызывает FRenderResource::InitResource(RHICmdList)
278 Если (RayTracingGeometryHandle.IsNull())
280   Записывает в RayTracingGeometryHandle значение GRayTracingGeometryManager->RegisterRayTracingGeometry(this)
```

<a id="sym-1520120"></a>

## FRayTracingGeometry::ReleaseResource

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 284 · function

```
void FRayTracingGeometry::ReleaseResource()
```

AST · строки 284–299

```
286 Вызывает ensureMsgf(IsRayTracingAllowed() || !IsInitialized(), TEXT("FRayTracingGeometry (%s) should only be initialized when Ray Tracing is allowed."), *Initializer.DebugName.ToString())
288 Если (!RayTracingGeometryHandle.IsNull())
290   Вызывает GRayTracingGeometryManager->ReleaseRayTracingGeometryHandle(RayTracingGeometryHandle)
291   Записывает в RayTracingGeometryHandle значение {}
294 Вызывает FRenderResource::ReleaseResource()
298 Записывает в Initializer значение FRayTracingGeometryInitializer{}
```

<a id="sym-1520121"></a>

## FRayTracingGeometry::HasPendingBuildRequest

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 301 · function

```
bool FRayTracingGeometry::HasPendingBuildRequest() const
```

AST · строки 301–311

```
303 Объявляет — const bool bHasPendingBuildRequest = !RayTracingBuildRequestIndex.IsNull();
305 Если (bHasPendingBuildRequest)
307   Вызывает ensureMsgf(IsValid() && !IsEvicted(), TEXT("RayTracingGeometry (%s) with pending build request must be valid and not evicted."), *Initializer.DebugName.ToString())
310 Возвращает bHasPendingBuildRequest
```

<a id="sym-1520122"></a>

## FRayTracingGeometry::BoostBuildPriority

Source/Runtime/RenderCore/Private/RayTracingGeometry.cpp, строка 313 · function

```
void FRayTracingGeometry::BoostBuildPriority(float InBoostValue) const
```

AST · строки 313–317

```
315 Вызывает checkf(HasPendingBuildRequest(), TEXT("RayTracingGeometry (%s) must have pending build request"), *Initializer.DebugName.ToString())
316 Вызывает GRayTracingGeometryManager->BoostPriority(RayTracingBuildRequestIndex, InBoostValue)
```

<a id="sym-1520123"></a>

## FRayTracingValidateGeometryBuildParamsCS::Dispatch

Source/Runtime/RenderCore/Private/RayTracingValidationShaders.cpp, строка 13 · function

```
void FRayTracingValidateGeometryBuildParamsCS::Dispatch(FRHICommandList & RHICmdList,const FRayTracingGeometryBuildParams & Params)
```

AST · строки 13–81

```
15 Объявляет — const bool bSupportsWaveOps = GRHISupportsWaveOperations && RHISupportsWaveOperations(GMaxRHIShaderPlatform);
16 Если (!ensureMsgf(bSupportsWaveOps, TEXT("Wave operations are required to run ray tracing GPU validation shaders.")))
18   Завершает вызов без значения
21 Объявляет — const FRayTracingGeometryInitializer& Initializer = Params.Geometry->GetInitializer();
23 Объявляет — TShaderMapRef<FRayTracingValidateGeometryBuildParamsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
24 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
25 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
28 Если (Initializer.IndexBuffer == nullptr)
30   Завершает вызов без значения
33 Объявляет — const uint32 IndexStride = Initializer.IndexBuffer->GetStride();
35 Объявляет — const FRawBufferShaderResourceViewInitializer IBViewInitializer(Initializer.IndexBuffer);
36 Объявляет — FShaderResourceViewRHIRef IndexBufferSRV = RHICmdList.CreateShaderResourceView(IBViewInitializer.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(IBViewInitializer.Buffer));
38 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
40   Если (Segment.VertexBufferElementType != VET_Float3)
43     Переходит к следующей итерации — continue;
46   Объявляет — const uint32 IndexBufferOffsetInBytes = Segment.FirstPrimitive * IndexStride * 3;
48   Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
50   Вызывает SetShaderValue(BatchedParameters, ComputeShader->VertexBufferStrideParam, Segment.VertexBufferStride)
51   Вызывает SetShaderValue(BatchedParameters, ComputeShader->VertexBufferOffsetInBytesParam, Segment.VertexBufferOffset)
52   Вызывает SetShaderValue(BatchedParameters, ComputeShader->IndexBufferOffsetInBytesParam, IndexBufferOffsetInBytes)
53   Вызывает SetShaderValue(BatchedParameters, ComputeShader->IndexBufferStrideParam, IndexStride)
54   Вызывает SetShaderValue(BatchedParameters, ComputeShader->NumPrimitivesParam, Segment.NumPrimitives)
55   Вызывает SetShaderValue(BatchedParameters, ComputeShader->MaxVerticesParam, Segment.MaxVertices)
57   Объявляет — const FRawBufferShaderResourceViewInitializer VBViewInitializer(Segment.VertexBuffer);
58   Объявляет — FShaderResourceViewRHIRef VertexBufferSRV = RHICmdList.CreateShaderResourceView(VBViewInitializer.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(VBViewInitializer.Buffer));
60   Вызывает SetSRVParameter(BatchedParameters, ComputeShader->VertexBufferParam, VertexBufferSRV)
61   Вызывает SetSRVParameter(BatchedParameters, ComputeShader->IndexBufferParam, IndexBufferSRV)
63   Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, BatchedParameters)
66   Объявляет — const uint32 MaxDispatchDimension = 65536;
67   Объявляет — const uint32 NumGroupsX = FMath::Min((Segment.NumPrimitives + NumThreadsX - 1) / NumThreadsX, MaxDispatchDimension);
69   Вызывает RHICmdList.DispatchComputeShader(NumGroupsX, 1, 1)
72 Если (RHICmdList.NeedsShaderUnbinds())
74   Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
76   Вызывает UnsetSRVParameter(BatchedUnbinds, ComputeShader->VertexBufferParam)
77   Вызывает UnsetSRVParameter(BatchedUnbinds, ComputeShader->IndexBufferParam)
79   Вызывает RHICmdList.SetBatchedShaderUnbinds(ShaderRHI, BatchedUnbinds)
```

<a id="sym-1520124"></a>

## FRayTracingValidateSceneBuildParamsCS::Dispatch

Source/Runtime/RenderCore/Private/RayTracingValidationShaders.cpp, строка 87 · function

```
void FRayTracingValidateSceneBuildParamsCS::Dispatch(FRHICommandList & RHICmdList,uint32 NumHitGroups,uint32 NumInstances,FRHIBuffer * InstanceBuffer,uint32 InstanceBufferOffset,uint32 InstanceBufferStride)
```

AST · строки 87–124

```
91 Объявляет — const bool bSupportsWaveOps = GRHISupportsWaveOperations && RHISupportsWaveOperations(GMaxRHIShaderPlatform);
92 Если (!ensureMsgf(bSupportsWaveOps, TEXT("Wave operations are required to run ray tracing GPU validation shaders.")))
94   Завершает вызов без значения
97 Объявляет — TShaderMapRef<FRayTracingValidateSceneBuildParamsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
98 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
99 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
102 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
104 Объявляет — const FRawBufferShaderResourceViewInitializer InstanceBufferViewInitializer(InstanceBuffer);
105 Объявляет — FShaderResourceViewRHIRef InstanceBufferSRV = RHICmdList.CreateShaderResourceView(InstanceBufferViewInitializer.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(InstanceBufferViewInitializer.Buffer));
107 Вызывает SetShaderValue(BatchedParameters, ComputeShader->NumInstancesParam, NumInstances)
108 Вызывает SetShaderValue(BatchedParameters, ComputeShader->NumHitGroupsParam, NumHitGroups)
109 Вызывает SetShaderValue(BatchedParameters, ComputeShader->InstanceBufferOffsetInBytesParam, InstanceBufferOffset)
110 Вызывает SetShaderValue(BatchedParameters, ComputeShader->InstanceBufferStrideInBytesParam, InstanceBufferStride)
111 Вызывает SetSRVParameter(BatchedParameters, ComputeShader->InstanceBufferParam, InstanceBufferSRV)
113 Объявляет — const uint32 MaxDispatchDimension = 65536;
114 Объявляет — const uint32 NumGroupsX = FMath::Min((NumInstances + NumThreadsX - 1) / NumThreadsX, MaxDispatchDimension);
116 Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, BatchedParameters)
118 Вызывает RHICmdList.DispatchComputeShader(NumGroupsX, 1, 1)
121 Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
122 Вызывает UnsetSRVParameter(BatchedUnbinds, ComputeShader->InstanceBufferParam)
123 Вызывает RHICmdList.SetBatchedShaderUnbinds(ShaderRHI, BatchedUnbinds)
```

<a id="sym-1520125"></a>

## FReadOnlyCVARCache::MobileEarlyZPassIniValue

Source/Runtime/RenderCore/Private/ReadOnlyCVARCache.cpp, строка 35 · function

```
int32 FReadOnlyCVARCache::MobileEarlyZPassIniValue(EShaderPlatform Platform)
```

AST · строки 35–39

```
37 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.Mobile.EarlyZPass"));
38 Возвращает CVar.Get(Platform)
```

<a id="sym-1520126"></a>

## FReadOnlyCVARCache::MobileForwardLocalLightsIniValue

Source/Runtime/RenderCore/Private/ReadOnlyCVARCache.cpp, строка 41 · function

```
int32 FReadOnlyCVARCache::MobileForwardLocalLightsIniValue(EShaderPlatform Platform)
```

AST · строки 41–45

```
43 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.Mobile.Forward.EnableLocalLights"));
44 Возвращает CVar.Get(Platform)
```

<a id="sym-1520127"></a>

## FReadOnlyCVARCache::MobileForwardParticleLightsIniValue

Source/Runtime/RenderCore/Private/ReadOnlyCVARCache.cpp, строка 47 · function

```
bool FReadOnlyCVARCache::MobileForwardParticleLightsIniValue(EShaderPlatform Platform)
```

AST · строки 47–51

```
49 Объявляет — static FShaderPlatformCachedIniValue<bool> CVar(TEXT("r.Mobile.Forward.EnableParticleLights"));
50 Возвращает CVar.Get(Platform)
```

<a id="sym-1520128"></a>

## FReadOnlyCVARCache::MobileDeferredShadingIniValue

Source/Runtime/RenderCore/Private/ReadOnlyCVARCache.cpp, строка 53 · function

```
bool FReadOnlyCVARCache::MobileDeferredShadingIniValue(EShaderPlatform Platform)
```

AST · строки 53–69

```
55 Объявляет — static FShaderPlatformCachedIniValue<bool> MobileShadingPathIniValue(TEXT("r.Mobile.ShadingPath"));
56 Объявляет — static TConsoleVariableData<int32>* MobileAllowDeferredShadingOpenGL = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.AllowDeferredShadingOpenGL"));
59 Объявляет — bool bIsOpenGLPlatform = IsOpenGLPlatform(Platform);
60 Ветка препроцессора — #if WITH_EDITOR
61   Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(Platform))
63     Объявляет — EShaderPlatform ParentShaderPlatform = FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(Platform);
64     Записывает в bIsOpenGLPlatform значение IsOpenGLPlatform(ParentShaderPlatform)
67 Объявляет — const bool bSupportedPlatform = !bIsOpenGLPlatform || (MobileAllowDeferredShadingOpenGL && MobileAllowDeferredShadingOpenGL->GetValueOnAnyThread() != 0);
68 Возвращает MobileShadingPathIniValue.Get(Platform) && bSupportedPlatform
```

<a id="sym-1520129"></a>

## FReadOnlyCVARCache::MobileEnableMovableSpotlightsShadowIniValue

Source/Runtime/RenderCore/Private/ReadOnlyCVARCache.cpp, строка 71 · function

```
bool FReadOnlyCVARCache::MobileEnableMovableSpotlightsShadowIniValue(EShaderPlatform Platform)
```

AST · строки 71–75

```
73 Объявляет — static FShaderPlatformCachedIniValue<bool> CVar(TEXT("r.Mobile.EnableMovableSpotlightsShadow"));
74 Возвращает CVar.Get(Platform)
```

<a id="sym-1520130"></a>

## FReadOnlyCVARCache::MobileAllowDitheredLODTransitionValueIniValue

Source/Runtime/RenderCore/Private/ReadOnlyCVARCache.cpp, строка 77 · function

```
bool FReadOnlyCVARCache::MobileAllowDitheredLODTransitionValueIniValue(EShaderPlatform Platform)
```

AST · строки 77–81

```
79 Объявляет — static FShaderPlatformCachedIniValue<bool> CVar(TEXT("r.Mobile.AllowDitheredLODTransition"));
80 Возвращает CVar.Get(Platform)
```

<a id="sym-1520131"></a>

## FReadOnlyCVARCache::MobileAllowFramebufferFetchIniValue

Source/Runtime/RenderCore/Private/ReadOnlyCVARCache.cpp, строка 83 · function

```
bool FReadOnlyCVARCache::MobileAllowFramebufferFetchIniValue(EShaderPlatform Platform)
```

AST · строки 83–96

```
85 Если (IsVulkanMobilePlatform(Platform) || IsMetalMobilePlatform(Platform) || IsAndroidOpenGLESPlatform(Platform))
89   Объявляет — static FShaderPlatformCachedIniValue<bool> CVar(TEXT("r.Mobile.AllowFramebufferFetch"));
91   Возвращает !MobileDeferredShading(Platform) || CVar.Get(Platform)
95 Возвращает false
```

<a id="sym-1520132"></a>

## FReadOnlyCVARCache::Initialize

Source/Runtime/RenderCore/Private/ReadOnlyCVARCache.cpp, строка 98 · function

```
void FReadOnlyCVARCache::Initialize()
```

AST · строки 98–161

```
100 Вызывает UE_LOGF(LogInit, Log, "Initializing FReadOnlyCVARCache")
102 Объявляет — const auto CVarSupportStationarySkylight = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportStationarySkylight"));
103 Объявляет — const auto CVarSupportLowQualityLightmaps = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportLowQualityLightmaps"));
104 Объявляет — const auto CVarSupportPointLightWholeSceneShadows = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportPointLightWholeSceneShadows"));
105 Объявляет — const auto CVarSupportAllShaderPermutations = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportAllShaderPermutations"));
106 Объявляет — const auto CVarVertexFoggingForOpaque = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VertexFoggingForOpaque"));
107 Объявляет — const auto CVarAllowStaticLighting = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowStaticLighting"));
108 Объявляет — const auto CVarSupportSkyAtmosphere = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportSkyAtmosphere"));
110 Объявляет — const auto CVarMobileHDR = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MobileHDR"));
111 Объявляет — const auto CVarMobileEnableStaticAndCSMShadowReceivers = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.EnableStaticAndCSMShadowReceivers"));
112 Объявляет — const auto CVarMobileEnableMovableLightCSMShaderCulling = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.EnableMovableLightCSMShaderCulling"));
113 Объявляет — const auto CVarMobileAllowDistanceFieldShadows = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.AllowDistanceFieldShadows"));
114 Объявляет — const auto CVarMobileSupportGPUScene = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.SupportGPUScene"));
115 Объявляет — const auto CVarMobileForwardDecalLightingValue = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.Forward.DecalLighting"));
117 Объявляет — const bool bForceAllPermutations = CVarSupportAllShaderPermutations && CVarSupportAllShaderPermutations->GetValueOnAnyThread() != 0;
119 Записывает в bEnableStationarySkylight значение !CVarSupportStationarySkylight || CVarSupportStationarySkylight->GetValueOnAnyThread() != 0 || bForceAllPermutations
120 Записывает в bEnablePointLightShadows значение !CVarSupportPointLightWholeSceneShadows || CVarSupportPointLightWholeSceneShadows->GetValueOnAnyThread() != 0 || bForceAllPermutations
121 Записывает в bEnableLowQualityLightmaps значение !CVarSupportLowQualityLightmaps || CVarSupportLowQualityLightmaps->GetValueOnAnyThread() != 0 || bForceAllPermutations
122 Записывает в bAllowStaticLighting значение CVarAllowStaticLighting->GetValueOnAnyThread() != 0
123 Записывает в bSupportSkyAtmosphere значение !CVarSupportSkyAtmosphere || CVarSupportSkyAtmosphere->GetValueOnAnyThread() != 0 || bForceAllPermutations
126 Записывает в bMobileHDR значение CVarMobileHDR->GetValueOnAnyThread() == 1
127 Записывает в bMobileAllowDistanceFieldShadows значение CVarMobileAllowDistanceFieldShadows->GetValueOnAnyThread() != 0
128 Записывает в bMobileEnableStaticAndCSMShadowReceivers значение CVarMobileEnableStaticAndCSMShadowReceivers->GetValueOnAnyThread() != 0
129 Записывает в bMobileEnableMovableLightCSMShaderCulling значение CVarMobileEnableMovableLightCSMShaderCulling->GetValueOnAnyThread() != 0
130 Записывает в MobileEarlyZPassValue значение MobileEarlyZPassIniValue(GMaxRHIShaderPlatform)
131 Записывает в MobileForwardLocalLightsValue значение MobileForwardLocalLightsIniValue(GMaxRHIShaderPlatform)
132 Записывает в bMobileDeferredShadingValue значение MobileDeferredShadingIniValue(GMaxRHIShaderPlatform)
133 Записывает в bMobileEnableMovableSpotlightsShadowValue значение MobileEnableMovableSpotlightsShadowIniValue(GMaxRHIShaderPlatform)
134 Записывает в bMobileSupportsGPUScene значение CVarMobileSupportGPUScene->GetValueOnAnyThread() != 0
135 Записывает в bMobileForwardParticleLights значение MobileForwardParticleLightsIniValue(GMaxRHIShaderPlatform)
136 Записывает в MobileForwardDecalLightingValue значение CVarMobileForwardDecalLightingValue->GetValueOnAnyThread()
137 Записывает в bMobileAllowDitheredLODTransitionValue значение MobileAllowDitheredLODTransitionValueIniValue(GMaxRHIShaderPlatform)
138 Записывает в bMobileAllowFramebufferFetchValue значение MobileAllowFramebufferFetchIniValue(GMaxRHIShaderPlatform)
140 Ветка препроцессора — #ifdef PROJECT_CVAR_ALLOW_STATIC_LIGHTING
141   Вызывает check(!!PROJECT_CVAR_ALLOW_STATIC_LIGHTING == bAllowStaticLighting)
144 Ветка препроцессора — #ifdef PROJECT_CVAR_MOBILE_HDR
145   Вызывает check(!!PROJECT_CVAR_MOBILE_HDR == bMobileHDR)
148 Ветка препроцессора — #ifdef PROJECT_CVAR_MOBILE_SUPPORTS_GPUSCENE
149   Вызывает check(!!PROJECT_CVAR_MOBILE_SUPPORTS_GPUSCENE == bMobileSupportsGPUScene)
152 Ветка препроцессора — #ifdef PROJECT_CVAR_MOBILE_FORWARD_LOCALLIGHTS
153   Вызывает check(PROJECT_CVAR_MOBILE_FORWARD_LOCALLIGHTS == MobileForwardLocalLightsValue)
156 Ветка препроцессора — #ifdef PROJECT_CVAR_MOBILE_DEFERRED_SHADING
157   Вызывает check(!!PROJECT_CVAR_MOBILE_DEFERRED_SHADING == bMobileDeferredShadingValue)
160 Записывает в bInitialized значение true
```

<a id="sym-1520133"></a>

## RenderCaptureInterface::FScopedCapture::FScopedCapture

Source/Runtime/RenderCore/Private/RenderCaptureInterface.cpp, строка 10 · function

```
RenderCaptureInterface::FScopedCapture::FScopedCapture(bool bEnable,TCHAR const * InEventName,TCHAR const * InFileName)
```

AST с фрагментами · строки 10–43

```
11 Инициализирует — : bCapture(bEnable && IRenderCaptureProvider::IsAvailable()) , bEvent(InEventName != nullptr) , RHICommandList(nullptr) , GraphBuilder(nullptr)
16 Вызывает check(!GIsThreadedRendering || !IsInRenderingThread())
18 Если (bCapture)
20   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
21     Записывает в RHIBreadcrumb значение MakeUnique<TOptional<FRHIBreadcrumbEventManual>>()
24   Вызывает ENQUEUE_RENDER_COMMAND(BeginCaptureCommand)([ FileName = FString(InFileName) #if WITH_RHI_BREADCRUMBS , EventName = FString(InEventName) , Breadcrumb = RHIBreadcrumb.Get() , bPushEvent = bEvent #endif ](FRHICommandListImmediate& RHICommandListLocal) { IRenderCaptureProvider::Get().BeginCapture(&RHICommandListLocal, IRenderCaptureProvider::ECaptureFlags_Launch, FileName); #if WITH_RHI_BREADCRUMBS if (bPushEvent) { Breadcrumb->Emplace(RHICommandListLocal, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("FScopedCapture"), TEXT("%s"), RHI_GPU_STAT_ARGS_NONE)(EventName)); } #endif })
```

<a id="sym-1520134"></a>

## RenderCaptureInterface::FScopedCapture::FScopedCapture::__anon7e0440700102

Source/Runtime/RenderCore/Private/RenderCaptureInterface.cpp, строка 32 · function

```
RenderCaptureInterface::FScopedCapture::FScopedCapture::__anon7e0440700102(FRHICommandListImmediate& RHICommandListLocal)
```

Лямбда AST · строки 32–41

```
24 Захват лямбды — [ FileName = FString(InFileName) #if WITH_RHI_BREADCRUMBS , EventName = FString(InEventName) , Breadcrumb = RHIBreadcrumb.Get() , bPushEvent = bEvent #endif ]
33 Вызывает IRenderCaptureProvider::Get().BeginCapture(&RHICommandListLocal, IRenderCaptureProvider::ECaptureFlags_Launch, FileName)
35 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
36   Если (bPushEvent)
38     Вызывает Breadcrumb->Emplace(RHICommandListLocal, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("FScopedCapture"), TEXT("%s"), RHI_GPU_STAT_ARGS_NONE)(EventName))
```

<a id="sym-1520135"></a>

## RenderCaptureInterface::FScopedCapture::FScopedCapture

Source/Runtime/RenderCore/Private/RenderCaptureInterface.cpp, строка 45 · function

```
RenderCaptureInterface::FScopedCapture::FScopedCapture(bool bEnable,FRHICommandList * InRHICommandList,TCHAR const * InEventName,TCHAR const * InFileName)
```

AST · строки 45–65

```
46 Инициализирует — : bCapture(bEnable && IRenderCaptureProvider::IsAvailable() && InRHICommandList->IsImmediate()) , bEvent(InEventName != nullptr) , RHICommandList(InRHICommandList) , GraphBuilder(nullptr)
51 Если (bCapture)
53   Вызывает check(!GIsThreadedRendering || IsInRenderingThread())
55   Вызывает IRenderCaptureProvider::Get().BeginCapture(&FRHICommandListImmediate::Get(*RHICommandList), IRenderCaptureProvider::ECaptureFlags_Launch, FString(InFileName))
57   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
58     Если (bEvent)
60       Записывает в RHIBreadcrumb значение MakeUnique<TOptional<FRHIBreadcrumbEventManual>>()
61       Вызывает RHIBreadcrumb->Emplace(*RHICommandList, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("FScopedCapture"), TEXT("%s"), RHI_GPU_STAT_ARGS_NONE)(FString(InEventName)))
```

<a id="sym-1520136"></a>

## RenderCaptureInterface::FScopedCapture::FScopedCapture

Source/Runtime/RenderCore/Private/RenderCaptureInterface.cpp, строка 67 · function

```
RenderCaptureInterface::FScopedCapture::FScopedCapture(bool bEnable,FRDGBuilder & InGraphBuilder,TCHAR const * InEventName,TCHAR const * InFileName)
```

AST · строки 67–89

```
68 Инициализирует — : bCapture(bEnable&& IRenderCaptureProvider::IsAvailable()) , bEvent(InEventName != nullptr) , RHICommandList(nullptr) , GraphBuilder(&InGraphBuilder)
73 Вызывает check(!GIsThreadedRendering || IsInRenderingThread())
75 Если (bCapture)
77   Вызывает GraphBuilder->AddPass( RDG_EVENT_NAME("BeginCapture"), ERDGPassFlags::NeverCull, [FileName = FString(InFileName)](FRHICommandListImmediate& RHICommandListLocal) { IRenderCaptureProvider::Get().BeginCapture(&RHICommandListLocal, IRenderCaptureProvider::ECaptureFlags_Launch, FString(FileName)); })
85   Ветка препроцессора — #if RDG_EVENTS
86     Вызывает RDG_EVENT_SCOPE_CONSTRUCT(RDGEvent, *GraphBuilder, bEvent, ERDGScopeFlags::None, RHI_GPU_STAT_ARGS_NONE, TEXT("FScopedCapture"), TEXT("%s"), FString(InEventName))
```

<a id="sym-1520137"></a>

## RenderCaptureInterface::FScopedCapture::FScopedCapture::__anon7e0440700202

Source/Runtime/RenderCore/Private/RenderCaptureInterface.cpp, строка 81 · function

```
RenderCaptureInterface::FScopedCapture::FScopedCapture::__anon7e0440700202(FRHICommandListImmediate& RHICommandListLocal)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [FileName = FString(InFileName)]
82 Вызывает IRenderCaptureProvider::Get().BeginCapture(&RHICommandListLocal, IRenderCaptureProvider::ECaptureFlags_Launch, FString(FileName))
```

<a id="sym-1520138"></a>

## RenderCaptureInterface::FScopedCapture::~FScopedCapture

Source/Runtime/RenderCore/Private/RenderCaptureInterface.cpp, строка 91 · function

```
RenderCaptureInterface::FScopedCapture::~FScopedCapture()
```

AST с фрагментами · строки 91–149

```
93 Если (bCapture)
95   Если (GraphBuilder != nullptr)
97     Вызывает check(!GIsThreadedRendering || IsInRenderingThread())
99     Ветка препроцессора — #if RDG_EVENTS
100       Если (bEvent)
102         Вызывает RDGEvent.Reset()
106     Вызывает GraphBuilder->AddPass( RDG_EVENT_NAME("EndCapture"), ERDGPassFlags::NeverCull, [](FRHICommandListImmediate& RHICommandListLocal) { IRenderCaptureProvider::Get().EndCapture(&RHICommandListLocal); })
114   Иначе
114     Если (RHICommandList != nullptr)
116       Вызывает check(!GIsThreadedRendering || IsInRenderingThread())
118       Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
119         Если (bEvent)
121           Вызывает (*RHIBreadcrumb)->End(*RHICommandList)
125       Вызывает IRenderCaptureProvider::Get().EndCapture(&FRHICommandListImmediate::Get(*RHICommandList))
127     Иначе
129       Вызывает check(!GIsThreadedRendering || !IsInRenderingThread())
131       Фрагмент с неоднозначным синтаксисом — ENQUEUE_RENDER_COMMAND(EndCaptureCommand)([
132       Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
133         Фрагмент с неоднозначным синтаксисом — bPopEvent = bEvent , Breadcrumb = MoveTemp(RHIBreadcrumb) #endif ](FRHICommandListImmediate& RHICommandListLocal)
138         Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
139           Если (bPopEvent)
141             Вызывает (*Breadcrumb)->End(RHICommandListLocal)
145         Вызывает IRenderCaptureProvider::Get().EndCapture(&RHICommandListLocal)
146         Фрагмент с неоднозначным синтаксисом — )
146         Операция — ;
```

<a id="sym-1520139"></a>

## RenderCaptureInterface::FScopedCapture::~FScopedCapture::__anon7e0440700302

Source/Runtime/RenderCore/Private/RenderCaptureInterface.cpp, строка 110 · function

```
RenderCaptureInterface::FScopedCapture::~FScopedCapture::__anon7e0440700302(FRHICommandListImmediate& RHICommandListLocal)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — []
111 Вызывает IRenderCaptureProvider::Get().EndCapture(&RHICommandListLocal)
```

<a id="sym-1520140"></a>

## RenderCaptureInterface::FScopedCapture::~FScopedCapture::__anon7e0440700402

Source/Runtime/RenderCore/Private/RenderCaptureInterface.cpp, строка 137 · function

```
RenderCaptureInterface::FScopedCapture::~FScopedCapture::__anon7e0440700402(FRHICommandListImmediate& RHICommandListLocal)
```

Тело лямбды · строки 137–146

```
138 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
139   Если (bPopEvent)
141     Вызывает (*Breadcrumb)->End(RHICommandListLocal)
145 Вызывает IRenderCaptureProvider::Get().EndCapture(&RHICommandListLocal)
```

<a id="sym-1520141"></a>

## FRenderCommandStateStream::FRenderCommandStateStream

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 26 · function

```
FRenderCommandStateStream::FRenderCommandStateStream()
```

Выполняет присваивание g_renderCommandStateStream из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–33

```
28 Записывает в g_renderCommandStateStream значение this
```

<a id="sym-1520142"></a>

## FRenderCommandStateStream::~FRenderCommandStateStream

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 34 · function

```
FRenderCommandStateStream::~FRenderCommandStateStream()
```

Выполняет присваивание g_renderCommandStateStream из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в g_renderCommandStateStream значение nullptr
```

<a id="sym-1520143"></a>

## FRenderCommandStateStream::Game_BeginTick

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 38 · function

```
void FRenderCommandStateStream::Game_BeginTick(uint32 LaneId)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1520144"></a>

## FRenderCommandStateStream::Game_EndTick

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 41 · function

```
void FRenderCommandStateStream::Game_EndTick(StateStreamTime AbsoluteTime,uint32 LaneId)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1520145"></a>

## FRenderCommandStateStream::Game_SetDefaultLane

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 44 · function

```
void FRenderCommandStateStream::Game_SetDefaultLane(uint32 LaneId)
```

Выполняет присваивание ActiveDefaultLaneId из LaneId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в ActiveDefaultLaneId значение LaneId
```

<a id="sym-1520146"></a>

## FRenderCommandStateStream::Game_Exit

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 48 · function

```
void FRenderCommandStateStream::Game_Exit()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1520147"></a>

## FRenderCommandStateStream::Game_GetVoidPointer

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 51 · function

```
void * FRenderCommandStateStream::Game_GetVoidPointer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 51–54

```
53 Возвращает this
```

<a id="sym-1520148"></a>

## FRenderCommandStateStream::Game_DebugRender

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 55 · function

```
void FRenderCommandStateStream::Game_DebugRender(IStateStreamDebugRenderer & Renderer)
```

AST · строки 55–103

```
57 Объявляет — TStringBuilder<1024> DebugLine;
58 Вызывает DebugLine.Appendf(TEXT("State stream : [%s]"), GetDebugName())
59 Вызывает Renderer.DrawText(*DebugLine, FColor::Orange)
61 Ветка препроцессора — #if UE_RENDER_COMMAND_DEBUG_DRAW
62   Объявляет — uint32 X = 500;
64   Объявляет — static const TCHAR* Categories[] = { TEXT("EnterTick"), TEXT("LoopTick"), TEXT("LeaveTick"), TEXT("Unknown"), };
71   Операция — static_assert(UE_ARRAY_COUNT(Categories) == RenderCommandCategoryCount);
73   Цикл — for (uint32 I=0; I!=4; ++I)
75     Объявляет — uint32 Y = 100;
76     Объявляет — FScopeLock Lock(&RenderCommandsLock[I]);
77     Объявляет — uint32 Num = RenderCommands[I].Num();
78     Если (!Num)
80       Переходит к следующей итерации — continue;
82     Вызывает DebugLine.Reset()
83     Вызывает DebugLine.Appendf(TEXT("%s RenderCommands = %d"), Categories[I], Num)
84     Вызывает Renderer.DrawText(X, Y, *DebugLine, FColor::Blue)
85     Обновляет Y операцией += с 20
87     Перебор — for (auto& Pair : RenderCommands[I])
89       Если (Y == 1000)
91         Записывает в Y значение 100
92         Обновляет X операцией += с 300
94       Вызывает DebugLine.Reset()
95       Вызывает DebugLine.Appendf(TEXT("%s, %d"), *Pair.Key, Pair.Value)
96       Вызывает Renderer.DrawText(X, Y, *DebugLine, FColor::Orange)
97       Обновляет Y операцией += с 20
99     Вызывает RenderCommands[I].Empty()
100     Обновляет X операцией += с 300
```

<a id="sym-1520149"></a>

## FRenderCommandStateStream::Render_Update

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 105 · function

```
void FRenderCommandStateStream::Render_Update(StateStreamTime AbsoluteTime)
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1520150"></a>

## FRenderCommandStateStream::Render_PostUpdate

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 108 · function

```
void FRenderCommandStateStream::Render_PostUpdate()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-1520151"></a>

## FRenderCommandStateStream::Render_Exit

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 111 · function

```
void FRenderCommandStateStream::Render_Exit()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1520152"></a>

## FRenderCommandStateStream::Render_GarbageCollect

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 114 · function

```
void FRenderCommandStateStream::Render_GarbageCollect()
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-1520153"></a>

## FRenderCommandStateStream::Render_Enable

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 117 · function

```
void FRenderCommandStateStream::Render_Enable(bool Enable)
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-1520154"></a>

## FRenderCommandStateStream::GetId

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 120 · function

```
uint32 FRenderCommandStateStream::GetId()
```

AST · строки 120–123

```
122 Возвращает RenderCommandStateStreamId
```

<a id="sym-1520155"></a>

## FRenderCommandStateStream::GetDebugName

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 124 · function

```
const TCHAR * FRenderCommandStateStream::GetDebugName()
```

Возвращает результат TEXT с аргументами "RenderCommand". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает TEXT("RenderCommand")
```

<a id="sym-1520156"></a>

## FRenderCommandStateStream::AddCommand

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 126 · function

```
bool FRenderCommandStateStream::AddCommand(TUniqueFunction<void (FRHICommandListImmediate &)> & Function,const FRenderCommandTag & Tag)
```

AST · строки 126–153

```
131 Если (IsInGameThread() || IsInParallelGameThread())
135   Ветка препроцессора — #if UE_RENDER_COMMAND_DEBUG_DRAW
136     Объявляет — FScopeLock Lock(&RenderCommandsLock[(uint32)Tag.GetCategory()]);
137     Операция — ++RenderCommands[(uint32)Tag.GetCategory()].FindOrAdd(Tag.GetName(), 0)
142 Иначе
152 Возвращает false
```

<a id="sym-1520157"></a>

## RenderCommandStateStream_AddCommand

Source/Runtime/RenderCore/Private/RenderCommandStateStream.cpp, строка 165 · function

```
bool RenderCommandStateStream_AddCommand(TUniqueFunction<void (FRHICommandListImmediate &)> & Function,const FRenderCommandTag & Tag)
```

AST · строки 165–169

```
167 Вызывает check(g_renderCommandStateStream)
168 Возвращает g_renderCommandStateStream->AddCommand(Function, Tag)
```

<a id="sym-1520158"></a>

## RenderCommandStateStream_AddCommand

Source/Runtime/RenderCore/Private/RenderCommandStateStream.h, строка 19 · prototype

```
bool RenderCommandStateStream_AddCommand(TUniqueFunction<void (FRHICommandListImmediate &)> & Function,const FRenderCommandTag & Tag)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520157)

Комментарий исходника

```
This will take Function if returning true
```

<a id="sym-1520159"></a>

## UpdateShaderDevelopmentMode

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 20 · prototype

```
void UpdateShaderDevelopmentMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1520160"></a>

## InitRenderGraph

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 22 · prototype

```
void InitRenderGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-1520161"></a>

## ShutdownRenderGraph

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 23 · prototype

```
void ShutdownRenderGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-1520162"></a>

## InitPixelRenderCounters

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 25 · prototype

```
void InitPixelRenderCounters()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520289)

<a id="sym-1520163"></a>

## FRenderCoreModule::StartupModule

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 31 · function

```
void FRenderCoreModule::StartupModule()
```

AST · строки 31–38

```
34 Вызывает IConsoleManager::Get().RegisterConsoleVariableSink_Handle(FConsoleCommandDelegate::CreateStatic(&UpdateShaderDevelopmentMode))
36 Вызывает InitRenderGraph()
37 Вызывает InitPixelRenderCounters()
```

<a id="sym-1520164"></a>

## FRenderCoreModule::ShutdownModule

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 40 · function

```
void FRenderCoreModule::ShutdownModule()
```

Передаёт управление ShutdownRenderGraph без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает ShutdownRenderGraph()
```

<a id="sym-1520165"></a>

## IMPLEMENT_MODULE

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 46 · prototype

```
IMPLEMENT_MODULE(FRenderCoreModule,RenderCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1520166"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY(LogRendererCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1520167"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 63 · prototype

```
DEFINE_STAT(STAT_RenderVelocities)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Amount of time measured by 'RenderViewFamily' that is not accounted for in its children stats
Use a more detailed profiler (like an instruction trace or sampling capture on Xbox 360) to track down where this time is going if needed
```

<a id="sym-1520168"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 64 · prototype

```
DEFINE_STAT(STAT_FinishRenderViewTargetTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520169"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 65 · prototype

```
DEFINE_STAT(STAT_CacheUniformExpressions)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520170"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 66 · prototype

```
DEFINE_STAT(STAT_TranslucencyDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520171"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 67 · prototype

```
DEFINE_STAT(STAT_BeginOcclusionTestsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520172"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 69 · prototype

```
DEFINE_STAT(STAT_ProjectedShadowDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Use 'stat shadowrendering' to get more detail
```

<a id="sym-1520173"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 70 · prototype

```
DEFINE_STAT(STAT_LightingDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520174"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 71 · prototype

```
DEFINE_STAT(STAT_DynamicPrimitiveDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520175"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 72 · prototype

```
DEFINE_STAT(STAT_StaticDrawListDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520176"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 73 · prototype

```
DEFINE_STAT(STAT_BasePassDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520177"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 74 · prototype

```
DEFINE_STAT(STAT_AnisotropyPassDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520178"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 75 · prototype

```
DEFINE_STAT(STAT_DepthDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520179"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 76 · prototype

```
DEFINE_STAT(STAT_WaterPassDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520180"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 77 · prototype

```
DEFINE_STAT(STAT_DynamicShadowSetupTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520181"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 78 · prototype

```
DEFINE_STAT(STAT_RenderQueryResultTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520182"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 80 · prototype

```
DEFINE_STAT(STAT_InitViewsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Use 'stat initviews' to get more detail
```

<a id="sym-1520183"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 81 · prototype

```
DEFINE_STAT(STAT_RayTracing_FinishGatherInstances)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520184"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 82 · prototype

```
DEFINE_STAT(STAT_InitViewsPossiblyAfterPrepass)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520185"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 85 · prototype

```
DEFINE_STAT(STAT_TotalSceneRenderingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Measures the time spent in RenderViewFamily_RenderThread
Note that this is not the total rendering thread time, any other rendering commands will not be counted here
```

<a id="sym-1520186"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 86 · prototype

```
DEFINE_STAT(STAT_TotalGPUFrameTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520187"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 87 · prototype

```
DEFINE_STAT(STAT_PresentTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520188"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 89 · prototype

```
DEFINE_STAT(STAT_SceneLights)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520189"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 90 · prototype

```
DEFINE_STAT(STAT_MeshDrawCalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520190"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 92 · prototype

```
DEFINE_STAT(STAT_SceneDecals)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520191"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 93 · prototype

```
DEFINE_STAT(STAT_Decals)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520192"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 94 · prototype

```
DEFINE_STAT(STAT_DecalsDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520193"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 100 · prototype

```
DEFINE_STAT(STAT_PrimitiveInfoMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520194"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 101 · prototype

```
DEFINE_STAT(STAT_RenderingSceneMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520195"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 102 · prototype

```
DEFINE_STAT(STAT_ViewStateMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520196"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 103 · prototype

```
DEFINE_STAT(STAT_LightInteractionMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520197"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 107 · prototype

```
DEFINE_STAT(STAT_GatherShadowPrimitivesTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520198"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 108 · prototype

```
DEFINE_STAT(STAT_BuildCSMVisibilityState)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520199"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 109 · prototype

```
DEFINE_STAT(STAT_UpdateIndirectLightingCache)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520200"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 110 · prototype

```
DEFINE_STAT(STAT_UpdateIndirectLightingCachePrims)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520201"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 111 · prototype

```
DEFINE_STAT(STAT_UpdateIndirectLightingCacheBlocks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520202"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 112 · prototype

```
DEFINE_STAT(STAT_InterpolateVolumetricLightmapOnCPU)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520203"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 113 · prototype

```
DEFINE_STAT(STAT_UpdateIndirectLightingCacheTransitions)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520204"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 114 · prototype

```
DEFINE_STAT(STAT_UpdateIndirectLightingCacheFinalize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520205"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 115 · prototype

```
DEFINE_STAT(STAT_SortStaticDrawLists)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520206"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 116 · prototype

```
DEFINE_STAT(STAT_InitDynamicShadowsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520207"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 117 · prototype

```
DEFINE_STAT(STAT_InitProjectedShadowVisibility)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520208"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 118 · prototype

```
DEFINE_STAT(STAT_UpdatePreshadowCache)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520209"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 119 · prototype

```
DEFINE_STAT(STAT_CreateWholeSceneProjectedShadow)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520210"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 120 · prototype

```
DEFINE_STAT(STAT_AddViewDependentWholeSceneShadowsForView)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520211"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 121 · prototype

```
DEFINE_STAT(STAT_SetupInteractionShadows)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520212"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 122 · prototype

```
DEFINE_STAT(STAT_GetDynamicMeshElements)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520213"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 123 · prototype

```
DEFINE_STAT(STAT_SetupMeshPass)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520214"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 124 · prototype

```
DEFINE_STAT(STAT_UpdateStaticMeshesTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520215"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 125 · prototype

```
DEFINE_STAT(STAT_StaticRelevance)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520216"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 126 · prototype

```
DEFINE_STAT(STAT_ViewRelevance)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520217"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 127 · prototype

```
DEFINE_STAT(STAT_ComputeViewRelevance)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520218"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 128 · prototype

```
DEFINE_STAT(STAT_OcclusionCull)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520219"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 129 · prototype

```
DEFINE_STAT(STAT_UpdatePrimitiveFading)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520220"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 130 · prototype

```
DEFINE_STAT(STAT_UpdateAlwaysVisible)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520221"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 131 · prototype

```
DEFINE_STAT(STAT_DecompressPrecomputedOcclusion)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520222"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 132 · prototype

```
DEFINE_STAT(STAT_ViewVisibilityTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520223"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 134 · prototype

```
DEFINE_STAT(STAT_RayTracingTotalInstances)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520224"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 135 · prototype

```
DEFINE_STAT(STAT_RayTracingActiveInstances)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520225"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 136 · prototype

```
DEFINE_STAT(STAT_ProcessedPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520226"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 137 · prototype

```
DEFINE_STAT(STAT_CulledPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520227"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 138 · prototype

```
DEFINE_STAT(STAT_VisibleRayTracingPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520228"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 139 · prototype

```
DEFINE_STAT(STAT_StaticallyOccludedPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520229"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 140 · prototype

```
DEFINE_STAT(STAT_OccludedPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520230"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 141 · prototype

```
DEFINE_STAT(STAT_OcclusionQueries)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520231"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 142 · prototype

```
DEFINE_STAT(STAT_VisibleStaticMeshElements)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520232"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 143 · prototype

```
DEFINE_STAT(STAT_VisibleDynamicPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520233"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 144 · prototype

```
DEFINE_STAT(STAT_IndirectLightingCacheUpdates)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520234"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 145 · prototype

```
DEFINE_STAT(STAT_PrecomputedLightingBufferUpdates)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520235"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 146 · prototype

```
DEFINE_STAT(STAT_CSMSubjects)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520236"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 147 · prototype

```
DEFINE_STAT(STAT_CSMStaticMeshReceivers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520237"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 148 · prototype

```
DEFINE_STAT(STAT_CSMStaticPrimitiveReceivers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520238"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 150 · prototype

```
DEFINE_STAT(STAT_CreateRayTracingPipeline)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520239"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 151 · prototype

```
DEFINE_STAT(STAT_CreateLumenRayTracingPipeline)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520240"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 156 · prototype

```
DEFINE_STAT(STAT_RenderWholeSceneShadowProjectionsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520241"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 157 · prototype

```
DEFINE_STAT(STAT_RenderWholeSceneShadowDepthsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520242"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 158 · prototype

```
DEFINE_STAT(STAT_RenderPerObjectShadowProjectionsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520243"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 159 · prototype

```
DEFINE_STAT(STAT_RenderPerObjectShadowDepthsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520244"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 161 · prototype

```
DEFINE_STAT(STAT_WholeSceneShadows)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520245"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 162 · prototype

```
DEFINE_STAT(STAT_CachedWholeSceneShadows)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520246"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 163 · prototype

```
DEFINE_STAT(STAT_PerObjectShadows)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520247"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 164 · prototype

```
DEFINE_STAT(STAT_PreShadows)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520248"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 165 · prototype

```
DEFINE_STAT(STAT_CachedPreShadows)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520249"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 166 · prototype

```
DEFINE_STAT(STAT_ShadowDynamicPathDrawCalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520250"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 168 · prototype

```
DEFINE_STAT(STAT_TranslucentInjectTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520251"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 169 · prototype

```
DEFINE_STAT(STAT_DirectLightRenderingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520252"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 170 · prototype

```
DEFINE_STAT(STAT_LightRendering)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520253"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 172 · prototype

```
DEFINE_STAT(STAT_NumShadowedLights)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520254"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 173 · prototype

```
DEFINE_STAT(STAT_NumLightFunctionOnlyLights)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520255"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 174 · prototype

```
DEFINE_STAT(STAT_NumBatchedLights)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520256"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 175 · prototype

```
DEFINE_STAT(STAT_NumLightsInjectedIntoTranslucency)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520257"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 176 · prototype

```
DEFINE_STAT(STAT_NumLightsInjectedIntoTranslucencyBatched)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520258"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 177 · prototype

```
DEFINE_STAT(STAT_NumLightsUsingStandardDeferred)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520259"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 179 · prototype

```
DEFINE_STAT(STAT_LightShaftsLights)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520260"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 181 · prototype

```
DEFINE_STAT(STAT_ParticleUpdateRTTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520261"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 182 · prototype

```
DEFINE_STAT(STAT_InfluenceWeightsUpdateRTTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520262"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 183 · prototype

```
DEFINE_STAT(STAT_GPUSkinUpdateRTTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520263"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 184 · prototype

```
DEFINE_STAT(STAT_CPUSkinUpdateRTTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520264"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 186 · prototype

```
DEFINE_STAT(STAT_UpdateGPUSceneTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520265"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 188 · prototype

```
DEFINE_STAT(STAT_RemoveSceneLightTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520266"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 189 · prototype

```
DEFINE_STAT(STAT_UpdateSceneLightTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520267"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 190 · prototype

```
DEFINE_STAT(STAT_AddSceneLightTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520268"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 192 · prototype

```
DEFINE_STAT(STAT_RemoveScenePrimitiveTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520269"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 193 · prototype

```
DEFINE_STAT(STAT_AddScenePrimitiveRenderThreadTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520270"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 194 · prototype

```
DEFINE_STAT(STAT_UpdateScenePrimitiveRenderThreadTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520271"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 195 · prototype

```
DEFINE_STAT(STAT_UpdatePrimitiveTransformRenderThreadTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520272"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 196 · prototype

```
DEFINE_STAT(STAT_UpdatePrimitiveInstanceRenderThreadTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520273"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 198 · prototype

```
DEFINE_STAT(STAT_RemoveScenePrimitiveGT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520274"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 199 · prototype

```
DEFINE_STAT(STAT_AddScenePrimitiveGT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520275"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 200 · prototype

```
DEFINE_STAT(STAT_UpdatePrimitiveTransformGT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520276"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 201 · prototype

```
DEFINE_STAT(STAT_UpdatePrimitiveInstanceGT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520277"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 202 · prototype

```
DEFINE_STAT(STAT_UpdatePrimitiveInstanceFromComputeGT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520278"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 204 · prototype

```
DEFINE_STAT(STAT_Scene_SetShaderMapsOnMaterialResources_RT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520279"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 205 · prototype

```
DEFINE_STAT(STAT_Scene_UpdateStaticDrawLists_RT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520280"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 206 · prototype

```
DEFINE_STAT(STAT_Scene_UpdateStaticDrawListsForMaterials_RT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520281"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 207 · prototype

```
DEFINE_STAT(STAT_GameToRendererMallocTotal)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520282"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 209 · prototype

```
DEFINE_STAT(STAT_NumReflectiveShadowMapLights)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520283"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 211 · prototype

```
DEFINE_STAT(STAT_ShadowmapAtlasMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520284"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 212 · prototype

```
DEFINE_STAT(STAT_CachedShadowmapMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520285"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 214 · prototype

```
DEFINE_STAT(STAT_RenderTargetPoolSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520286"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 215 · prototype

```
DEFINE_STAT(STAT_RenderTargetPoolUsed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520287"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 216 · prototype

```
DEFINE_STAT(STAT_RenderTargetPoolCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520288"></a>

## TickPixelRenderCounters

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 240 · function

```
void TickPixelRenderCounters()
```

AST · строки 240–247

```
242 Вызывает check(IsInRenderingThread())
243 Записывает в GPixelRenderCounters.PrevPixelRenderCount значение GPixelRenderCounters.CurrentPixelRenderCount
244 Записывает в GPixelRenderCounters.PrevPixelDisplayCount значение GPixelRenderCounters.CurrentPixelDisplayCount
245 Записывает в GPixelRenderCounters.CurrentPixelRenderCount значение 0
246 Записывает в GPixelRenderCounters.CurrentPixelDisplayCount значение 0
```

<a id="sym-1520289"></a>

## InitPixelRenderCounters

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 249 · function

```
void InitPixelRenderCounters()
```

Передаёт управление FCoreDelegates::OnBeginFrameRT.AddStatic с аргументами TickPixelRenderCounters. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает FCoreDelegates::OnBeginFrameRT.AddStatic(TickPixelRenderCounters)
```

<a id="sym-1520290"></a>

## GetCVarForceLOD

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 255 · function

```
int32 GetCVarForceLOD()
```

AST · строки 255–266

```
257 Объявляет — int32 Ret = -1;
259 Ветка препроцессора — #if EXPOSE_FORCE_LOD
261   Записывает в Ret значение CVarForceLOD.GetValueOnRenderThread()
265 Возвращает Ret
```

<a id="sym-1520291"></a>

## GetCVarForceLOD_AnyThread

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 268 · function

```
int32 GetCVarForceLOD_AnyThread()
```

AST · строки 268–279

```
270 Объявляет — int32 Ret = -1;
272 Ветка препроцессора — #if EXPOSE_FORCE_LOD
274   Записывает в Ret значение CVarForceLOD.GetValueOnAnyThread()
278 Возвращает Ret
```

<a id="sym-1520292"></a>

## GetCVarForceLODShadow

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 281 · function

```
int32 GetCVarForceLODShadow()
```

AST · строки 281–292

```
283 Объявляет — int32 Ret = -1;
285 Ветка препроцессора — #if EXPOSE_FORCE_LOD
287   Записывает в Ret значение CVarForceLODShadow.GetValueOnRenderThread()
291 Возвращает Ret
```

<a id="sym-1520293"></a>

## GetCVarForceLODShadow_AnyThread

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 294 · function

```
int32 GetCVarForceLODShadow_AnyThread()
```

AST · строки 294–305

```
296 Объявляет — int32 Ret = -1;
298 Ветка препроцессора — #if EXPOSE_FORCE_LOD
300   Записывает в Ret значение CVarForceLODShadow.GetValueOnAnyThread()
304 Возвращает Ret
```

<a id="sym-1520294"></a>

## SetNearClipPlaneGlobals

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 308 · function

```
void SetNearClipPlaneGlobals(float NewNearClipPlane)
```

AST · строки 308–318

```
310 Записывает в GNearClippingPlane значение NewNearClipPlane
313 Вызывает ENQUEUE_RENDER_COMMAND(SetNearClipPlane_RenderThread)( [NewNearClipPlane](FRHICommandListImmediate& RHICmdList) { GNearClippingPlane_RenderThread = NewNearClipPlane; })
```

<a id="sym-1520295"></a>

## SetNearClipPlaneGlobals::__anon1e1b22140102

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 315 · function

```
SetNearClipPlaneGlobals::__anon1e1b22140102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [NewNearClipPlane]
316 Записывает в GNearClippingPlane_RenderThread значение NewNearClipPlane
```

<a id="sym-1520296"></a>

## IsHDREnabled

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 433 · function

```
bool IsHDREnabled()
```

AST · строки 433–436

```
435 Возвращает GRHISupportsHDROutput && CVarHDROutputEnabled.GetValueOnAnyThread() != 0
```

<a id="sym-1520297"></a>

## IsHDRAllowed

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 438 · function

```
bool IsHDRAllowed()
```

AST · строки 438–462

```
441 Объявляет — static uint32 LastCommandLineVersionParsed = FCommandLine::GetCommandLineVersion();
442 Объявляет — static bool bYesHDR = FParse::Param(FCommandLine::Get(), TEXT("hdr"));
443 Объявляет — static bool bNoHDR = FParse::Param(FCommandLine::Get(), TEXT("nohdr"));
445 Если (LastCommandLineVersionParsed != FCommandLine::GetCommandLineVersion())
447   Записывает в LastCommandLineVersionParsed значение FCommandLine::GetCommandLineVersion()
448   Записывает в bYesHDR значение FParse::Param(FCommandLine::Get(), TEXT("hdr"))
449   Записывает в bNoHDR значение FParse::Param(FCommandLine::Get(), TEXT("nohdr"))
452 Если (bYesHDR)
454   Возвращает true
456 Иначе
456   Если (bNoHDR)
458     Возвращает false
461 Возвращает (CVarAllowHDR.GetValueOnAnyThread() != 0)
```

<a id="sym-1520298"></a>

## IsDefaultBackBufferLinearSDR

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 464 · function

```
bool IsDefaultBackBufferLinearSDR()
```

AST · строки 464–474

```
467 Объявляет — static const bool bIsDefaultBackBufferLinear = []() -> bool { const TConsoleVariableData<int32>* CVarDefaultBackBufferPixelFormat = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultBackBufferPixelFormat")); return CVarDefaultBackBufferPixelFormat ? CVarDefaultBackBufferPixelFormat->GetValueOnAnyThread() == 3 /* EDefaultBackBufferPixelFormat::DBBPF_FloatRGBA */ : false; }();
473 Возвращает bIsDefaultBackBufferLinear && !IsHDREnabled()
```

<a id="sym-1520299"></a>

## IsDefaultBackBufferLinearSDR::__anon1e1b22140202

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 468 · function

```
bool IsDefaultBackBufferLinearSDR::__anon1e1b22140202()
```

Лямбда AST · строки 468–471

```
467 Захват лямбды — []
469 Объявляет — const TConsoleVariableData<int32>* CVarDefaultBackBufferPixelFormat = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultBackBufferPixelFormat"));
470 Возвращает CVarDefaultBackBufferPixelFormat ? CVarDefaultBackBufferPixelFormat->GetValueOnAnyThread() == 3 /* EDefaultBackBufferPixelFormat::DBBPF_FloatRGBA */ : false
```

<a id="sym-1520300"></a>

## HDRGetDefaultDisplayOutputFormat

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 476 · function

```
EDisplayOutputFormat HDRGetDefaultDisplayOutputFormat()
```

AST · строки 476–479

```
478 Возвращает static_cast<EDisplayOutputFormat>(FMath::Clamp(CVarDisplayOutputDevice.GetValueOnAnyThread(), 0, static_cast<int32>(EDisplayOutputFormat::MAX) - 1))
```

<a id="sym-1520301"></a>

## HDRGetDefaultDisplayColorGamut

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 481 · function

```
EDisplayColorGamut HDRGetDefaultDisplayColorGamut()
```

AST · строки 481–484

```
483 Возвращает static_cast<EDisplayColorGamut>(FMath::Clamp(CVarDisplayColorGamut.GetValueOnAnyThread(), 0, static_cast<int32>(EDisplayColorGamut::MAX) - 1))
```

<a id="sym-1520302"></a>

## HDRGetDefaultMetaData

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 486 · function

```
FHDRMetaData HDRGetDefaultMetaData()
```

AST · строки 486–506

```
488 Объявляет — const bool bHDRSupported = IsHDREnabled() && GRHISupportsHDROutput;
489 Возвращает { .DisplayOutputFormat = HDRGetDefaultDisplayOutputFormat(), .DisplayColorGamut = HDRGetDefaultDisplayColorGamut(), .MinimumLuminanceInNits = bHDRSupported ? FMath::Pow(10.f, static_cast<float>(CVarHDRDisplayMinLuminanceLog10.GetValueOnAnyThread())) : 0.f, .MaximumLuminanceInNits = bHDRSupported ? static_cast<float>(CVarHDRDisplayMaxLuminance.GetValueOnAnyThread()) : 100.f, .MaximumFullFrameLuminanceInNits = bHDRSupported ? static_cast<float>(CVarHDRDisplayMaxLuminance.GetValueOnAnyThread()) : 100.f, .HDRPaperWhiteInNits = 203.f, .LimitingColorSpace = bHDRSupported ? UE::Color::FColorSpace::GetP3D65() : UE::Color::FColorSpace::GetSRGB(), .bHDRSupported = bHDRSupported, }
```

<a id="sym-1520303"></a>

## WindowDisplayIntersectionArea

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 508 · function

```
int32 WindowDisplayIntersectionArea(FIntRect WindowRect,FIntRect DisplayRect)
```

AST · строки 508–512

```
510 Возвращает FMath::Max<int32>(0, FMath::Min<int32>(WindowRect.Max.X, DisplayRect.Max.X) - FMath::Max<int32>(WindowRect.Min.X, DisplayRect.Min.X)) * FMath::Max<int32>(0, FMath::Min<int32>(WindowRect.Max.Y, DisplayRect.Max.Y) - FMath::Max<int32>(WindowRect.Min.Y, DisplayRect.Min.Y))
```

<a id="sym-1520304"></a>

## HDRAddCustomMetaData

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 517 · function

```
void HDRAddCustomMetaData(void * OSWindow,EDisplayOutputFormat DisplayOutputFormat,EDisplayColorGamut DisplayColorGamut,bool bHDREnabled)
```

AST · строки 517–543

```
519 Вызывает ensure(OSWindow != nullptr)
520 Если (OSWindow == nullptr)
522   Завершает вызов без значения
524 Объявляет — FScopeLock Lock(&GWindowsWithDefaultParamsCS);
525 Объявляет — FHDRMetaData& HDRMetaData = GWindowsWithDefaultParams.Emplace(OSWindow);
526 Записывает в HDRMetaData.DisplayOutputFormat значение DisplayOutputFormat
527 Записывает в HDRMetaData.DisplayColorGamut значение DisplayColorGamut
529 Записывает в HDRMetaData.LimitingColorSpace значение bHDREnabled ? UE::Color::FColorSpace::GetP3D65() : UE::Color::FColorSpace::GetSRGB()
532 Операция — HDRMetaData.MinimumLuminanceInNits = bHDREnabled ? FMath::Pow(10.f, static_cast<float>(CVarHDRDisplayMinLuminanceLog10.GetValueOnAnyThread())) : 0.f, HDRMetaData.MaximumLuminanceInNits = bHDREnabled ? CVarHDRDisplayMaxLuminance.GetValueOnAnyThread() : 100.f
538 Записывает в HDRMetaData.MaximumFullFrameLuminanceInNits значение bHDREnabled ? CVarHDRDisplayMaxLuminance.GetValueOnAnyThread() : 100.f
541 Записывает в HDRMetaData.HDRPaperWhiteInNits значение 203.f
542 Записывает в HDRMetaData.bHDRSupported значение bHDREnabled
```

<a id="sym-1520305"></a>

## HDRRemoveCustomMetaData

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 545 · function

```
void HDRRemoveCustomMetaData(void * OSWindow)
```

AST · строки 545–554

```
547 Вызывает ensure(OSWindow != nullptr)
548 Если (OSWindow == nullptr)
550   Завершает вызов без значения
552 Объявляет — FScopeLock Lock(&GWindowsWithDefaultParamsCS);
553 Вызывает GWindowsWithDefaultParams.Remove(OSWindow)
```

<a id="sym-1520306"></a>

## HdrHasWindowParamsFromCVars

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 556 · function

```
bool HdrHasWindowParamsFromCVars(void * OSWindow,FHDRMetaData & HDRMetaData)
```

AST · строки 556–571

```
558 Если (GWindowsWithDefaultParams.Num() == 0)
560   Возвращает false
562 Объявляет — FScopeLock Lock(&GWindowsWithDefaultParamsCS);
563 Объявляет — FHDRMetaData* FoundHDRMetaData = GWindowsWithDefaultParams.Find(OSWindow);
564 Если (FoundHDRMetaData)
566   Записывает в HDRMetaData значение *FoundHDRMetaData
567   Возвращает true
570 Возвращает false
```

<a id="sym-1520307"></a>

## HDRGetMetaData

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 573 · function

```
void HDRGetMetaData(EDisplayOutputFormat & OutDisplayOutputFormat,EDisplayColorGamut & OutDisplayColorGamut,bool & OutbHDRSupported,const FVector2D & WindowTopLeft,const FVector2D & WindowBottomRight,void * OSWindow)
```

AST · строки 573–581

```
576 Объявляет — FHDRMetaData OutHDRMetaData;
577 Вызывает HDRGetMetaDataForWindow(OutHDRMetaData, WindowTopLeft, WindowBottomRight, OSWindow)
578 Записывает в OutDisplayOutputFormat значение OutHDRMetaData.DisplayOutputFormat
579 Записывает в OutDisplayColorGamut значение OutHDRMetaData.DisplayColorGamut
580 Записывает в OutbHDRSupported значение OutHDRMetaData.bHDRSupported
```

<a id="sym-1520308"></a>

## HDRGetMetaDataForWindow

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 583 · function

```
void HDRGetMetaDataForWindow(FHDRMetaData & OutHDRMetaData,const FVector2D & WindowTopLeft,const FVector2D & WindowBottomRight,void * OSWindow)
```

AST с фрагментами · строки 583–649

```
585 Ветка препроцессора — #if WITH_EDITOR
587   Если (HdrHasWindowParamsFromCVars(OSWindow, OutHDRMetaData))
589     Завершает вызов без значения
593 Записывает в OutHDRMetaData значение HDRGetDefaultMetaData()
595 Ветка препроцессора — #if PLATFORM_USES_FIXED_HDR_SETTING
597   Если (!IsHDRAllowed())
599     Если (!IsHDREnabled())
602       Завершает вызов без значения
605   Объявляет — FDisplayInformationArray DisplayList;
606   Вызывает RHIGetDisplaysInformation(DisplayList)
608   Если (DisplayList.Num() == 0)
610     Завершает вызов без значения
613   Объявляет — FIntRect WindowRect((int32)WindowTopLeft.X, (int32)WindowTopLeft.Y, (int32)WindowBottomRight.X, (int32)WindowBottomRight.Y);
614   Объявляет — int32 BestDisplayForWindow = 0;
615   Объявляет — int32 BestArea = 0;
616   Цикл — for (int32 DisplayIndex = 0; DisplayIndex < DisplayList.Num(); ++DisplayIndex)
619     Объявляет — int32 CurrentArea = WindowDisplayIntersectionArea(WindowRect, DisplayList[DisplayIndex].DesktopCoordinates);
620     Если (CurrentArea > BestArea)
622       Записывает в BestDisplayForWindow значение DisplayIndex
623       Записывает в BestArea значение CurrentArea
627   Записывает в OutHDRMetaData.bHDRSupported значение DisplayList[BestDisplayForWindow].bHDRSupported
628   Записывает в OutHDRMetaData.DisplayOutputFormat значение EDisplayOutputFormat::SDR_sRGB
629   Записывает в OutHDRMetaData.DisplayColorGamut значение EDisplayColorGamut::sRGB_D65
630   Записывает в OutHDRMetaData.MinimumLuminanceInNits значение OutHDRMetaData.bHDRSupported ? DisplayList[BestDisplayForWindow].MinimumLuminanceInNits : 0.f
631   Записывает в OutHDRMetaData.MaximumLuminanceInNits значение OutHDRMetaData.bHDRSupported ? DisplayList[BestDisplayForWindow].MaximumLuminanceInNits : 100.f
632   Записывает в OutHDRMetaData.MaximumFullFrameLuminanceInNits значение OutHDRMetaData.bHDRSupported ? DisplayList[BestDisplayForWindow].MaximumFullFrameLuminanceInNits : 100.f
633   Ветка препроцессора — #if PLATFORM_PROVIDES_HDR_PAPER_WHITE
634     Если (CVarHDRPaperWhiteMode.GetValueOnAnyThread() == 0)
636       Записывает в OutHDRMetaData.HDRPaperWhiteInNits значение DisplayList[BestDisplayForWindow].HDRPaperWhiteInNits
638     Фрагмент с неоднозначным синтаксисом — else
641   Записывает в OutHDRMetaData.HDRPaperWhiteInNits значение CVarHDRPaperWhite.GetValueOnAnyThread()
643   Записывает в OutHDRMetaData.LimitingColorSpace значение OutHDRMetaData.bHDRSupported ? DisplayList[BestDisplayForWindow].LimitingColorSpace : UE::Color::FColorSpace::GetSRGB()
645   Если (OutHDRMetaData.bHDRSupported)
647     Вызывает FPlatformMisc::ChooseHDRDeviceAndColorGamut(GRHIVendorId, CVarHDRDisplayMaxLuminance.GetValueOnAnyThread(), OutHDRMetaData.DisplayOutputFormat, OutHDRMetaData.DisplayColorGamut)
```

<a id="sym-1520309"></a>

## HDRGetDisplayMaximumLuminance

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 651 · function

```
float HDRGetDisplayMaximumLuminance()
```

Возвращает результат CVarHDRDisplayMaxLuminance.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–654

```
653 Возвращает CVarHDRDisplayMaxLuminance.GetValueOnAnyThread()
```

<a id="sym-1520310"></a>

## HDRGetACESTonemapParams

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 658 · function

```
FACESTonemapParams HDRGetACESTonemapParams()
```

AST · строки 658–661

```
660 Возвращает GACESTonemapParams
```

<a id="sym-1520311"></a>

## ConfigureACESTonemapParams

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 663 · prototype

```
void ConfigureACESTonemapParams(FACESTonemapParams & OutTsParams,float MinLuminance,float MidLuminance,float MaxLuminance)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520324)

<a id="sym-1520312"></a>

## HDRConfigureCVars

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 665 · function

```
void HDRConfigureCVars(bool bIsHDREnabled,uint32 DisplayNits,bool bFromGameSettings)
```

AST · строки 665–698

```
667 Если (bIsHDREnabled && !GRHISupportsHDROutput)
670   Записывает в bIsHDREnabled значение false
673 Объявляет — EDisplayOutputFormat OutputDevice = EDisplayOutputFormat::SDR_sRGB;
674 Объявляет — EDisplayColorGamut ColorGamut = EDisplayColorGamut::sRGB_D65;
678 Если (bIsHDREnabled)
680   Вызывает FPlatformMisc::ChooseHDRDeviceAndColorGamut(GRHIVendorId, DisplayNits, OutputDevice, ColorGamut)
684 Если (bIsHDREnabled)
686   Вызывает CVarHDRDisplayMaxLuminance->Set((int32)DisplayNits, ECVF_SetByCode)
688 Иначе
690   Вызывает CVarHDRDisplayMaxLuminance->Set(0, ECVF_SetByCode)
693 Вызывает CVarDisplayOutputDevice->Set((int32)OutputDevice, ECVF_SetByDeviceProfile)
694 Вызывает CVarDisplayColorGamut->Set((int32)ColorGamut, ECVF_SetByDeviceProfile)
696 Объявляет — float HDRDisplayMinLuminance = FMath::Pow(10, CVarHDRDisplayMinLuminanceLog10.GetValueOnAnyThread());
697 Вызывает ConfigureACESTonemapParams(GACESTonemapParams, HDRDisplayMinLuminance, CVarHDRDisplayMidLuminance.GetValueOnAnyThread(), CVarHDRDisplayMaxLuminance.GetValueOnAnyThread())
```

<a id="sym-1520313"></a>

## GamutToXYZMatrix

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 700 · function

```
FMatrix44f GamutToXYZMatrix(EDisplayColorGamut ColorGamut)
```

AST · строки 700–732

```
702 Объявляет — static const FMatrix44f sRGB_2_XYZ_MAT( FVector3f(0.4124564f, 0.3575761f, 0.1804375f), FVector3f(0.2126729f, 0.7151522f, 0.0721750f), FVector3f(0.0193339f, 0.1191920f, 0.9503041f), FVector3f(0, 0, 0) );
709 Объявляет — static const FMatrix44f Rec2020_2_XYZ_MAT( FVector3f(0.6369736f, 0.1446172f, 0.1688585f), FVector3f(0.2627066f, 0.6779996f, 0.0592938f), FVector3f(0.0000000f, 0.0280728f, 1.0608437f), FVector3f(0, 0, 0) );
716 Объявляет — static const FMatrix44f P3D65_2_XYZ_MAT( FVector3f(0.4865906f, 0.2656683f, 0.1981905f), FVector3f(0.2289838f, 0.6917402f, 0.0792762f), FVector3f(0.0000000f, 0.0451135f, 1.0438031f), FVector3f(0, 0, 0) );
722 Выбор ветви — switch (ColorGamut)
724   Ветка EDisplayColorGamut::sRGB_D65
724     Возвращает sRGB_2_XYZ_MAT
725   Ветка EDisplayColorGamut::Rec2020_D65
725     Возвращает Rec2020_2_XYZ_MAT
726   Ветка EDisplayColorGamut::DCIP3_D65
726     Возвращает P3D65_2_XYZ_MAT
727   Ветка default
728     Вызывает checkNoEntry()
729     Возвращает FMatrix44f::Identity
```

<a id="sym-1520314"></a>

## XYZToGamutMatrix

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 734 · function

```
FMatrix44f XYZToGamutMatrix(EDisplayColorGamut ColorGamut)
```

AST · строки 734–767

```
736 Объявляет — static const FMatrix44f XYZ_2_sRGB_MAT( FVector3f(3.2409699419f, -1.5373831776f, -0.4986107603f), FVector3f(-0.9692436363f, 1.8759675015f, 0.0415550574f), FVector3f(0.0556300797f, -0.2039769589f, 1.0569715142f), FVector3f(0, 0, 0) );
743 Объявляет — static const FMatrix44f XYZ_2_Rec2020_MAT( FVector3f(1.7166084f, -0.3556621f, -0.2533601f), FVector3f(-0.6666829f, 1.6164776f, 0.0157685f), FVector3f(0.0176422f, -0.0427763f, 0.94222867f), FVector3f(0, 0, 0) );
750 Объявляет — static const FMatrix44f XYZ_2_P3D65_MAT( FVector3f(2.4933963f, -0.9313459f, -0.4026945f), FVector3f(-0.8294868f, 1.7626597f, 0.0236246f), FVector3f(0.0358507f, -0.0761827f, 0.9570140f), FVector3f(0, 0, 0) );
757 Выбор ветви — switch (ColorGamut)
759   Ветка EDisplayColorGamut::sRGB_D65
759     Возвращает XYZ_2_sRGB_MAT
760   Ветка EDisplayColorGamut::Rec2020_D65
760     Возвращает XYZ_2_Rec2020_MAT
761   Ветка EDisplayColorGamut::DCIP3_D65
761     Возвращает XYZ_2_P3D65_MAT
762   Ветка default
763     Вызывает checkNoEntry()
764     Возвращает FMatrix44f::Identity
```

<a id="sym-1520315"></a>

## interpolate1D

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 782 · function

```
float interpolate1D(const FVector2f table[2],float value)
```

AST · строки 782–786

```
784 Объявляет — float t = FMath::Clamp((value - table[0].X) / (table[1].X - table[0].X), 0.0f, 1.0f);
785 Возвращает FMath::Lerp(table[0].Y, table[1].Y, t)
```

<a id="sym-1520316"></a>

## lookup_ACESmin

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 789 · function

```
float lookup_ACESmin(float minLum)
```

AST · строки 789–795

```
791 Объявляет — const FVector2f minTable[2] = { FVector2f(FMath::LogX(10, MIN_LUM_RRT), MIN_STOP_RRT), FVector2f(FMath::LogX(10, MIN_LUM_SDR), MIN_STOP_SDR) };
794 Возвращает 0.18 * pow(2., interpolate1D(minTable, FMath::LogX(10, minLum)))
```

<a id="sym-1520317"></a>

## lookup_ACESmax

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 797 · function

```
float lookup_ACESmax(float maxLum)
```

AST · строки 797–803

```
799 Объявляет — const FVector2f maxTable[2] = { FVector2f(FMath::LogX(10, MAX_LUM_SDR), MAX_STOP_SDR), FVector2f(FMath::LogX(10, MAX_LUM_RRT), MAX_STOP_RRT) };
802 Возвращает 0.18 * pow(2., interpolate1D(maxTable, FMath::LogX(10, maxLum)))
```

<a id="sym-1520318"></a>

## init_coefsLow

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 821 · function

```
void init_coefsLow(const TsPoint & TsPointLow,const TsPoint & TsPointMid,float coefsLow[5])
```

AST · строки 821–848

```
828 Объявляет — float knotIncLow = (FMath::LogX(10, TsPointMid.x) - FMath::LogX(10, TsPointLow.x)) / 3.;
832 Записывает в coefsLow[0] значение (TsPointLow.slope * (FMath::LogX(10, TsPointLow.x) - 0.5 * knotIncLow)) + (FMath::LogX(10, TsPointLow.y) - TsPointLow.slope * FMath::LogX(10, TsPointLow.x))
833 Записывает в coefsLow[1] значение (TsPointLow.slope * (FMath::LogX(10, TsPointLow.x) + 0.5 * knotIncLow)) + (FMath::LogX(10, TsPointLow.y) - TsPointLow.slope * FMath::LogX(10, TsPointLow.x))
840 Записывает в coefsLow[3] значение (TsPointMid.slope * (FMath::LogX(10, TsPointMid.x) - 0.5 * knotIncLow)) + (FMath::LogX(10, TsPointMid.y) - TsPointMid.slope * FMath::LogX(10, TsPointMid.x))
841 Записывает в coefsLow[4] значение (TsPointMid.slope * (FMath::LogX(10, TsPointMid.x) + 0.5 * knotIncLow)) + (FMath::LogX(10, TsPointMid.y) - TsPointMid.slope * FMath::LogX(10, TsPointMid.x))
844 Объявляет — FVector2f bendsLow[2] = { FVector2f(MIN_STOP_RRT, 0.18f), FVector2f(MIN_STOP_SDR, 0.35f) };
846 Объявляет — float pctLow = interpolate1D(bendsLow, log2(TsPointLow.x / 0.18));
847 Записывает в coefsLow[2] значение FMath::LogX(10, TsPointLow.y) + pctLow * (FMath::LogX(10, TsPointMid.y) - FMath::LogX(10, TsPointLow.y))
```

<a id="sym-1520319"></a>

## init_coefsHigh

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 850 · function

```
void init_coefsHigh(const TsPoint & TsPointMid,const TsPoint & TsPointMax,float coefsHigh[5])
```

AST · строки 850–877

```
857 Объявляет — float knotIncHigh = (FMath::LogX(10, TsPointMax.x) - FMath::LogX(10, TsPointMid.x)) / 3.;
861 Записывает в coefsHigh[0] значение (TsPointMid.slope * (FMath::LogX(10, TsPointMid.x) - 0.5 * knotIncHigh)) + (FMath::LogX(10, TsPointMid.y) - TsPointMid.slope * FMath::LogX(10, TsPointMid.x))
862 Записывает в coefsHigh[1] значение (TsPointMid.slope * (FMath::LogX(10, TsPointMid.x) + 0.5 * knotIncHigh)) + (FMath::LogX(10, TsPointMid.y) - TsPointMid.slope * FMath::LogX(10, TsPointMid.x))
865 Записывает в coefsHigh[3] значение (TsPointMax.slope * (FMath::LogX(10, TsPointMax.x) - 0.5 * knotIncHigh)) + (FMath::LogX(10, TsPointMax.y) - TsPointMax.slope * FMath::LogX(10, TsPointMax.x))
866 Записывает в coefsHigh[4] значение (TsPointMax.slope * (FMath::LogX(10, TsPointMax.x) + 0.5 * knotIncHigh)) + (FMath::LogX(10, TsPointMax.y) - TsPointMax.slope * FMath::LogX(10, TsPointMax.x))
873 Объявляет — FVector2f bendsHigh[2] = { FVector2f(MAX_STOP_SDR, 0.89f) , FVector2f(MAX_STOP_RRT, 0.90f) };
875 Объявляет — float pctHigh = interpolate1D(bendsHigh, log2(TsPointMax.x / 0.18));
876 Записывает в coefsHigh[2] значение FMath::LogX(10, TsPointMid.y) + pctHigh * (FMath::LogX(10, TsPointMax.y) - FMath::LogX(10, TsPointMid.y))
```

<a id="sym-1520320"></a>

## shift

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 879 · function

```
float shift(float inValue,float expShift)
```

AST · строки 879–882

```
881 Возвращает pow(2., (log2(inValue) - expShift))
```

<a id="sym-1520321"></a>

## init_TsParams

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 884 · function

```
TsParams init_TsParams(float minLum,float maxLum,float expShift=0)
```

AST · строки 884–913

```
890 Объявляет — TsPoint MIN_PT = { lookup_ACESmin(minLum), minLum, 0.0 };
891 Объявляет — TsPoint MID_PT = { 0.18f, 4.8f, 1.55f };
892 Объявляет — TsPoint MAX_PT = { lookup_ACESmax(maxLum), maxLum, 0.0 };
893 Объявляет — float cLow[5];
894 Вызывает init_coefsLow(MIN_PT, MID_PT, cLow)
895 Объявляет — float cHigh[5];
896 Вызывает init_coefsHigh(MID_PT, MAX_PT, cHigh)
897 Записывает в MIN_PT.x значение shift(lookup_ACESmin(minLum), expShift)
898 Записывает в MID_PT.x значение shift(0.18f, expShift)
899 Записывает в MAX_PT.x значение shift(lookup_ACESmax(maxLum), expShift)
901 Вызывает ensure(FMath::Abs(MIN_PT.slope) <= 1e-6f)
902 Вызывает ensure(FMath::Abs(MAX_PT.slope) <= 1e-6f)
904 Объявляет — TsParams P = { {MIN_PT.x, MIN_PT.y, MIN_PT.slope}, {MID_PT.x, MID_PT.y, MID_PT.slope}, {MAX_PT.x, MAX_PT.y, MAX_PT.slope}, {cLow[0], cLow[1], cLow[2], cLow[3], cLow[4]}, {cHigh[0], cHigh[1], cHigh[2], cHigh[3], cHigh[4]} };
912 Возвращает P
```

<a id="sym-1520322"></a>

## ApplyM1Matrix

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 915 · function

```
FVector3f ApplyM1Matrix(const FVector3f & cf)
```

Возвращает результат FVector3f с аргументами  0.5f * cf[0] - 1.0f * cf[1] + 0.5f * cf[2], -1.0f * cf[0] + 1.0f * cf[1] + 0.0f * cf[2], 0.5f * cf[0] + 0.5f * cf[1] + 0.0f * cf[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–922

```
917 Возвращает FVector3f( 0.5f * cf[0] - 1.0f * cf[1] + 0.5f * cf[2], -1.0f * cf[0] + 1.0f * cf[1] + 0.0f * cf[2], 0.5f * cf[0] + 0.5f * cf[1] + 0.0f * cf[2] )
```

<a id="sym-1520323"></a>

## inv_ssts

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 924 · function

```
float inv_ssts(const float y,const TsParams C)
```

AST · строки 924–1029

```
930 Объявляет — const int N_KNOTS_LOW = 4;
931 Объявляет — const int N_KNOTS_HIGH = 4;
933 Объявляет — const float KNOT_INC_LOW = (FMath::LogX(10, C.Mid.x) - FMath::LogX(10, C.Min.x)) / (N_KNOTS_LOW - 1.);
934 Объявляет — const float KNOT_INC_HIGH = (FMath::LogX(10, C.Max.x) - FMath::LogX(10, C.Mid.x)) / (N_KNOTS_HIGH - 1.);
937 Объявляет — float KNOT_Y_LOW[N_KNOTS_LOW];
940 Цикл — for (int i = 0; i < N_KNOTS_LOW; i = i + 1)
941   Записывает в KNOT_Y_LOW[i] значение (C.coefsLow[i] + C.coefsLow[i + 1]) / 2.
942 Операция — ;
946 Объявляет — float KNOT_Y_HIGH[N_KNOTS_HIGH];
949 Цикл — for (int i = 0; i < N_KNOTS_HIGH; i = i + 1)
950   Записывает в KNOT_Y_HIGH[i] значение (C.coefsHigh[i] + C.coefsHigh[i + 1]) / 2.
951 Операция — ;
954 Объявляет — float logy = FMath::LogX(10, FMath::Max(y, 1e-10));
956 Объявляет — float logx;
957 Если (logy <= FMath::LogX(10, C.Min.y))
959   Записывает в logx значение FMath::LogX(10, C.Min.x)
962 Иначе
962   Если ((logy > FMath::LogX(10, C.Min.y)) && (logy <= FMath::LogX(10, C.Mid.y)))
964     Объявляет — int j=0;
965     Объявляет — FVector4f cf;
966     Если (logy > KNOT_Y_LOW[0] && logy <= KNOT_Y_LOW[1])
967       Записывает в cf[0] значение C.coefsLow[0]
967       Записывает в cf[1] значение C.coefsLow[1]
967       Записывает в cf[2] значение C.coefsLow[2]
967       Записывает в j значение 0
969     Иначе
969       Если (logy > KNOT_Y_LOW[1] && logy <= KNOT_Y_LOW[2])
970         Записывает в cf[0] значение C.coefsLow[1]
970         Записывает в cf[1] значение C.coefsLow[2]
970         Записывает в cf[2] значение C.coefsLow[3]
970         Записывает в j значение 1
972       Иначе
972         Если (logy > KNOT_Y_LOW[2] && logy <= KNOT_Y_LOW[3])
973           Записывает в cf[0] значение C.coefsLow[2]
973           Записывает в cf[1] значение C.coefsLow[3]
973           Записывает в cf[2] значение C.coefsLow[4]
973           Записывает в j значение 2
976     Записывает в cf[3] значение 0
978     Объявляет — const FVector4f tmp = ApplyM1Matrix(cf);
980     Объявляет — float a = tmp[0];
981     Объявляет — float b = tmp[1];
982     Объявляет — float c = tmp[2];
983     Записывает в c значение c - logy
985     Объявляет — const float d = sqrt(b * b - 4. * a * c);
987     Объявляет — const float t = (2. * c) / (-d - b);
989     Записывает в logx значение FMath::LogX(10, C.Min.x) + (t + j) * KNOT_INC_LOW
992   Иначе
992     Если ((logy > FMath::LogX(10, C.Mid.y)) && (logy < FMath::LogX(10, C.Max.y)))
994       Объявляет — int j=0;
995       Объявляет — FVector4f cf;
996       Если (logy >= KNOT_Y_HIGH[0] && logy <= KNOT_Y_HIGH[1])
997         Записывает в cf[0] значение C.coefsHigh[0]
997         Записывает в cf[1] значение C.coefsHigh[1]
997         Записывает в cf[2] значение C.coefsHigh[2]
997         Записывает в j значение 0
999       Иначе
999         Если (logy > KNOT_Y_HIGH[1] && logy <= KNOT_Y_HIGH[2])
1000           Записывает в cf[0] значение C.coefsHigh[1]
1000           Записывает в cf[1] значение C.coefsHigh[2]
1000           Записывает в cf[2] значение C.coefsHigh[3]
1000           Записывает в j значение 1
1002         Иначе
1002           Если (logy > KNOT_Y_HIGH[2] && logy <= KNOT_Y_HIGH[3])
1003             Записывает в cf[0] значение C.coefsHigh[2]
1003             Записывает в cf[1] значение C.coefsHigh[3]
1003             Записывает в cf[2] значение C.coefsHigh[4]
1003             Записывает в j значение 2
1005       Записывает в cf[3] значение 0
1007       Объявляет — const FVector4f tmp = ApplyM1Matrix(cf);
1009       Объявляет — float a = tmp[0];
1010       Объявляет — float b = tmp[1];
1011       Объявляет — float c = tmp[2];
1012       Записывает в c значение c - logy
1014       Объявляет — const float d = sqrt(b * b - 4. * a * c);
1016       Объявляет — const float t = (2. * c) / (-d - b);
1018       Записывает в logx значение FMath::LogX(10, C.Mid.x) + (t + j) * KNOT_INC_HIGH
1021     Иначе
1023       Записывает в logx значение FMath::LogX(10, C.Max.x)
1027 Возвращает FMath::Pow(10, logx)
```

<a id="sym-1520324"></a>

## ConfigureACESTonemapParams

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 1031 · function

```
void ConfigureACESTonemapParams(FACESTonemapParams & OutACESTonemapParams,float MinLuminance,float MidLuminance,float MaxLuminance)
```

AST · строки 1031–1062

```
1033 Объявляет — TsParams PARAMS_DEFAULT = init_TsParams(MinLuminance, MaxLuminance);
1034 Объявляет — float tmp = inv_ssts(MidLuminance, PARAMS_DEFAULT);
1035 Объявляет — float expShift = log2(tmp) - log2(0.18);
1036 Объявляет — TsParams PARAMS = init_TsParams(MinLuminance, MaxLuminance, expShift);
1038 Записывает в OutACESTonemapParams.ACESMinMaxData.X значение PARAMS.Min.x
1039 Записывает в OutACESTonemapParams.ACESMinMaxData.Y значение PARAMS.Min.y
1040 Записывает в OutACESTonemapParams.ACESMinMaxData.Z значение PARAMS.Max.x
1041 Записывает в OutACESTonemapParams.ACESMinMaxData.W значение PARAMS.Max.y
1042 Вызывает ensure(FMath::Abs(PARAMS.Min.slope) <= 1e-6f)
1043 Вызывает ensure(FMath::Abs(PARAMS.Max.slope) <= 1e-6f)
1045 Записывает в OutACESTonemapParams.ACESMidData.X значение PARAMS.Mid.x
1046 Записывает в OutACESTonemapParams.ACESMidData.Y значение PARAMS.Mid.y
1047 Записывает в OutACESTonemapParams.ACESMidData.Z значение PARAMS.Mid.slope
1049 Записывает в OutACESTonemapParams.ACESCoefsLow_0.X значение PARAMS.coefsLow[0]
1050 Записывает в OutACESTonemapParams.ACESCoefsLow_0.Y значение PARAMS.coefsLow[1]
1051 Записывает в OutACESTonemapParams.ACESCoefsLow_0.Z значение PARAMS.coefsLow[2]
1052 Записывает в OutACESTonemapParams.ACESCoefsLow_0.W значение PARAMS.coefsLow[3]
1053 Записывает в OutACESTonemapParams.ACESCoefsLow_4 значение PARAMS.coefsLow[4]
1054 Записывает в OutACESTonemapParams.ACESCoefsHigh_0.X значение PARAMS.coefsHigh[0]
1055 Записывает в OutACESTonemapParams.ACESCoefsHigh_0.Y значение PARAMS.coefsHigh[1]
1056 Записывает в OutACESTonemapParams.ACESCoefsHigh_0.Z значение PARAMS.coefsHigh[2]
1057 Записывает в OutACESTonemapParams.ACESCoefsHigh_0.W значение PARAMS.coefsHigh[3]
1058 Записывает в OutACESTonemapParams.ACESCoefsHigh_4 значение PARAMS.coefsHigh[4]
1060 Записывает в OutACESTonemapParams.ACESSceneColorMultiplier значение CVarHDRAcesColorMultiplier.GetValueOnAnyThread()
1061 Записывает в OutACESTonemapParams.ACESGamutCompression значение CVarHDRAcesGamutCompression.GetValueOnAnyThread()
```

<a id="sym-1520325"></a>

## ST2084ToLinear

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 1065 · function

```
float ST2084ToLinear(float pq)
```

AST · строки 1065–1082

```
1067 Объявляет — const float m1 = 0.1593017578125;
1068 Объявляет — const float m2 = 78.84375;
1069 Объявляет — const float c1 = 0.8359375;
1070 Объявляет — const float c2 = 18.8515625;
1071 Объявляет — const float c3 = 18.6875;
1072 Объявляет — const float C = 10000.;
1074 Объявляет — float Np = FMath::Pow(pq, 1. / m2);
1075 Объявляет — float L = Np - c1;
1076 Записывает в L значение FMath::Max(0.0f, L)
1077 Записывает в L значение L / (c2 - c3 * Np)
1078 Записывает в L значение FMath::Pow(L, 1. / m1)
1079 Объявляет — float P = L * C;
1081 Возвращает P
```

<a id="sym-1520326"></a>

## ConvertPixelDataToSCRGB

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 1084 · function

```
void ConvertPixelDataToSCRGB(TArray<FLinearColor> & InOutRawPixels,EDisplayOutputFormat Pixelformat)
```

AST · строки 1084–1104

```
1086 Объявляет — int32 PixelCount = InOutRawPixels.Num();
1087 Если (Pixelformat == EDisplayOutputFormat::HDR_ACES_1000nit_ST2084 || Pixelformat == EDisplayOutputFormat::HDR_ACES_2000nit_ST2084)
1089   Объявляет — const FMatrix44f Rec2020_2_sRGB_MAT = (XYZToGamutMatrix(EDisplayColorGamut::sRGB_D65) * GamutToXYZMatrix(EDisplayColorGamut::Rec2020_D65)).GetTransposed();
1091   Цикл — for (int32 PixelIndex = 0; PixelIndex < PixelCount; ++PixelIndex)
1093     Объявляет — FLinearColor& CurrentPixel = InOutRawPixels[PixelIndex];
1094     Объявляет — FVector4f PixelFloat4(CurrentPixel.R, CurrentPixel.G, CurrentPixel.B, 0);
1095     Записывает в PixelFloat4.X значение ST2084ToLinear(PixelFloat4.X) / 80
1096     Записывает в PixelFloat4.Y значение ST2084ToLinear(PixelFloat4.Y) / 80
1097     Записывает в PixelFloat4.Z значение ST2084ToLinear(PixelFloat4.Z) / 80
1098     Записывает в PixelFloat4 значение Rec2020_2_sRGB_MAT.TransformFVector4(PixelFloat4)
1099     Записывает в CurrentPixel.R значение PixelFloat4.X
1100     Записывает в CurrentPixel.G значение PixelFloat4.Y
1101     Записывает в CurrentPixel.B значение PixelFloat4.Z
```

<a id="sym-1520327"></a>

## IRendererModule::RegisterVirtualTextureProducer

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 1106 · function

```
FVirtualTextureProducerHandle IRendererModule::RegisterVirtualTextureProducer(const FVTProducerDescription & Desc,IVirtualTexture * Producer)
```

AST · строки 1106–1109

```
1108 Возвращает RegisterVirtualTextureProducer(FRHICommandListImmediate::Get(), Desc, Producer)
```

<a id="sym-1520328"></a>

## IRendererModule::AllocateVirtualTexture

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 1111 · function

```
IAllocatedVirtualTexture * IRendererModule::AllocateVirtualTexture(const FAllocatedVTDescription & Desc)
```

AST · строки 1111–1114

```
1113 Возвращает AllocateVirtualTexture(FRHICommandListImmediate::Get(), Desc)
```

<a id="sym-1520329"></a>

## IRendererModule::AllocateAdaptiveVirtualTexture

Source/Runtime/RenderCore/Private/RenderCore.cpp, строка 1116 · function

```
IAdaptiveVirtualTexture * IRendererModule::AllocateAdaptiveVirtualTexture(const FAdaptiveVTDescription & AdaptiveVTDesc,const FAllocatedVTDescription & AllocatedVTDesc)
```

AST · строки 1116–1119

```
1118 Возвращает AllocateAdaptiveVirtualTexture(FRHICommandListImmediate::Get(), AdaptiveVTDesc, AllocatedVTDesc)
```

<a id="sym-1520330"></a>

## FRDGAllocator::FRDGAllocator

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 13 · function

```
FRDGAllocator::FRDGAllocator()
```

Границы Ctags · строки 13–17

```
17 Пустое тело функции.
```

<a id="sym-1520331"></a>

## FRDGAllocator::FRDGAllocator

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 19 · function

```
FRDGAllocator::FRDGAllocator(FRDGAllocator && Other)
```

AST · строки 19–22

```
21 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1520332"></a>

## FRDGAllocator::operator =

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 24 · function

```
FRDGAllocator & FRDGAllocator::operator =(FRDGAllocator && Other)
```

Границы Ctags · строки 24–44

```
26 Ветка препроцессора — #if RDG_USE_MALLOC
27   Записывает в Mallocs значение MoveTemp(Other.Mallocs)
28   Записывает в NumMallocBytes значение Other.NumMallocBytes
29   Записывает в Other.NumMallocBytes значение 0
30   Вызывает check(Other.Mallocs.IsEmpty())
31   Ветка препроцессора — #else
32     Записывает в MemStack значение MoveTemp(Other.MemStack)
33     Вызывает check(Other.MemStack.IsEmpty())
35 Записывает в Objects значение MoveTemp(Other.Objects)
36 Вызывает check(Other.Objects.IsEmpty())
38 Ветка препроцессора — #if RDG_ALLOCATOR_DEBUG
39   Записывает в NumAccesses значение Other.NumAccesses.load(std::memory_order_relaxed)
40   Вызывает Other.NumAccesses.store(0, std::memory_order_relaxed)
43 Возвращает *this
```

<a id="sym-1520333"></a>

## FRDGAllocator::~FRDGAllocator

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 46 · function

```
FRDGAllocator::~FRDGAllocator()
```

Передаёт управление ReleaseAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает ReleaseAll()
```

<a id="sym-1520334"></a>

## FRDGAllocator::GetTLS

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 51 · function

```
FRDGAllocator & FRDGAllocator::GetTLS()
```

Границы Ctags · строки 51–55

```
53 Вызывает checkf(AllocatorTLS, TEXT("Attempted to access RDG allocator outside of FRDGAllocatorScope"))
54 Возвращает *AllocatorTLS
```

<a id="sym-1520335"></a>

## FRDGAllocator::AcquireAccess

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 59 · function

```
void FRDGAllocator::AcquireAccess()
```

AST · строки 59–62

```
61 Вызывает check(NumAccesses.fetch_add(1, std::memory_order_acquire) == NumAccessesTLS++)
```

<a id="sym-1520336"></a>

## FRDGAllocator::ReleaseAccess

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 64 · function

```
void FRDGAllocator::ReleaseAccess()
```

AST · строки 64–67

```
66 Вызывает check(NumAccesses.fetch_sub(1, std::memory_order_release) == NumAccessesTLS--)
```

<a id="sym-1520337"></a>

## FRDGAllocator::ReleaseAll

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 71 · function

```
void FRDGAllocator::ReleaseAll()
```

AST · строки 71–96

```
73 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE_CONDITIONAL(RDGAllocator_Clear, GRDGVerboseCSVStats != 0 && IsInRenderingThread())
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRDGAllocator::ReleaseAll)
76 Цикл — for (int32 Index = Objects.Num() - 1; Index >= 0; --Index)
78   Ветка препроцессора — #if RDG_USE_MALLOC
79     Операция — delete Objects[Index]
80     Ветка препроцессора — #else
81       Вызывает Objects[Index]->~FObject()
84 Вызывает Objects.Reset()
86 Ветка препроцессора — #if RDG_USE_MALLOC
87   Перебор — for (void* Malloc : Mallocs)
89     Вызывает FMemory::Free(Malloc)
91   Вызывает Mallocs.Reset()
92   Записывает в NumMallocBytes значение 0
93   Ветка препроцессора — #else
94     Вызывает MemStack.Flush()
```

<a id="sym-1520338"></a>

## FRDGAllocatorScope::FRDGAllocatorScope

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 98 · function

```
FRDGAllocatorScope::FRDGAllocatorScope(FRDGAllocator & Allocator)
```

AST · строки 98–102

```
99 Инициализирует — : AllocatorToRestore(FRDGAllocator::AllocatorTLS)
101 Записывает в FRDGAllocator::AllocatorTLS значение &Allocator
```

<a id="sym-1520339"></a>

## FRDGAllocatorScope::~FRDGAllocatorScope

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 104 · function

```
FRDGAllocatorScope::~FRDGAllocatorScope()
```

Выполняет присваивание FRDGAllocator::AllocatorTLS из AllocatorToRestore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в FRDGAllocator::AllocatorTLS значение AllocatorToRestore
```

<a id="sym-1520340"></a>

## UE::RenderCore::Private::OnInvalidRDGAllocatorNum

Source/Runtime/RenderCore/Private/RenderGraphAllocator.cpp, строка 109 · function

```
FORCENOINLINE void UE::RenderCore::Private::OnInvalidRDGAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Границы Ctags с фрагментами · строки 109–113

```
111 Вызывает UE_LOG(LogRendererCore, Fatal, TEXT("Trying to resize TRDGArrayAllocator to an invalid size of %d with element size %" SIZE_T_FMT), NewNum, NumBytesPerElement)
112 Цикл — for (;;)
112   Операция — ;
```

<a id="sym-1520341"></a>

## FRDGBlackboard::GetTypeName

Source/Runtime/RenderCore/Private/RenderGraphBlackboard.cpp, строка 6 · function

```
FString FRDGBlackboard::GetTypeName(const TCHAR * ClassName,const TCHAR * FileName,uint32 LineNumber)
```

AST · строки 6–9

```
8 Возвращает FString::Printf(TEXT("%s %s %d"), ClassName, FileName, LineNumber)
```

<a id="sym-1520342"></a>

## FRDGBlackboard::AllocateIndex

Source/Runtime/RenderCore/Private/RenderGraphBlackboard.cpp, строка 11 · function

```
uint32 FRDGBlackboard::AllocateIndex(FString && TypeName)
```

AST · строки 11–29

```
13 Вызывает check(IsInRenderingThread())
14 Объявляет — static TMap<FString, uint32> StructMap;
15 Объявляет — static uint32 NextIndex = 0;
17 Объявляет — uint32 Result;
18 Если (const uint32* FoundIndex = StructMap.Find(TypeName))
20   Записывает в Result значение *FoundIndex
22 Иначе
24   Вызывает StructMap.Emplace(MoveTemp(TypeName), NextIndex)
25   Записывает в Result значение NextIndex
26   Операция — NextIndex++
28 Возвращает Result
```

<a id="sym-1520343"></a>

## FParallelPassSet::FParallelPassSet

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 16 · prototype

```
FParallelPassSet::FParallelPassSet()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520344"></a>

## BeginUAVOverlap

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 23 · function

```
void BeginUAVOverlap(const FRDGPass * Pass,FRHIComputeCommandList & RHICmdList)
```

AST · строки 23–31

```
25 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
26   Если (GRHIValidationEnabled)
28     Вызывает RHICmdList.BeginUAVOverlap()
```

<a id="sym-1520345"></a>

## EndUAVOverlap

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 33 · function

```
void EndUAVOverlap(const FRDGPass * Pass,FRHIComputeCommandList & RHICmdList)
```

AST · строки 33–41

```
35 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
36   Если (GRHIValidationEnabled)
38     Вызывает RHICmdList.EndUAVOverlap()
```

<a id="sym-1520346"></a>

## MakeValidAccess

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 43 · function

```
ERHIAccess MakeValidAccess(ERHIAccess AccessOld,ERHIAccess AccessNew)
```

AST · строки 43–62

```
45 Объявляет — const ERHIAccess AccessUnion = AccessOld | AccessNew;
46 Объявляет — const ERHIAccess NonMergeableAccessMask = ~GRHIMergeableAccessMask;
49 Если (!EnumHasAnyFlags(AccessUnion, NonMergeableAccessMask))
51   Возвращает IsWritableAccess(AccessUnion) ? (AccessUnion & ~ERHIAccess::ReadOnlyExclusiveMask) : AccessUnion
55 Если (EnumHasAnyFlags(AccessOld, NonMergeableAccessMask))
57   Возвращает AccessOld
61 Возвращает AccessNew
```

<a id="sym-1520347"></a>

## GetPassAccess

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 64 · function

```
void GetPassAccess(ERDGPassFlags PassFlags,ERHIAccess & SRVAccess,ERHIAccess & UAVAccess)
```

AST · строки 64–85

```
66 Записывает в SRVAccess значение ERHIAccess::Unknown
67 Записывает в UAVAccess значение ERHIAccess::Unknown
69 Если (EnumHasAnyFlags(PassFlags, ERDGPassFlags::Raster))
71   Обновляет SRVAccess операцией |= с ERHIAccess::SRVGraphics
72   Обновляет UAVAccess операцией |= с ERHIAccess::UAVGraphics
75 Если (EnumHasAnyFlags(PassFlags, ERDGPassFlags::AsyncCompute | ERDGPassFlags::Compute))
77   Обновляет SRVAccess операцией |= с ERHIAccess::SRVCompute
78   Обновляет UAVAccess операцией |= с ERHIAccess::UAVCompute
81 Если (EnumHasAnyFlags(PassFlags, ERDGPassFlags::Copy))
83   Обновляет SRVAccess операцией |= с ERHIAccess::CopySrc
```

<a id="sym-1520348"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 94 · prototype

```
ENUM_CLASS_FLAGS(ERDGTextureAccessFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1520349"></a>

## EnumerateTextureAccess

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 100 · function

```
void EnumerateTextureAccess(FRDGParameterStruct PassParameters,ERDGPassFlags PassFlags,TAccessFunction AccessFunction)
```

AST · строки 100–229

```
102 Объявляет — const ERDGTextureAccessFlags NoneFlags = ERDGTextureAccessFlags::None;
104 Объявляет — ERHIAccess SRVAccess, UAVAccess;
105 Вызывает GetPassAccess(PassFlags, SRVAccess, UAVAccess)
107 Вызывает PassParameters.EnumerateTextures([&](FRDGParameter Parameter) { switch (Parameter.GetType()) { case UBMT_RDG_TEXTURE: if (FRDGTextureRef Texture = Parameter.GetAsTexture()) { ERHIAccess CurrentSRVAccess = SRVAccess; if (GRHIGlobals.SupportsDedicatedSRVGraphicsNonPixelAccess) { EnumRemoveFlags(CurrentSRVAccess, ERHIAccess::SRVGraphicsNonPixel); } AccessFunction(nullptr, Texture, CurrentSRVAccess, NoneFlags, Texture->GetSubresourceRangeSRV()); } break; case UBMT_RDG_TEXTURE_ACCESS: { if (FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess()) { AccessFunction(nullptr, TextureAccess.GetTexture(), TextureAccess.GetAccess(), NoneFlags, TextureAccess.GetSubresourceRange()); } } break; case UBMT_RDG_TEXTURE_ACCESS_ARRAY: { const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray(); for (FRDGTextureAccess TextureAccess : TextureAccessArray) { AccessFunction(nullptr, TextureAccess.GetTexture(), TextureAccess.GetAccess(), NoneFlags, TextureAccess.GetSubresourceRange()); } } break; case UBMT_RDG_TEXTURE_SRV: if (FRDGTextureSRVRef SRV = Parameter.GetAsTextureSRV()) { ERHIAccess CurrentSRVAccess = SRVAccess; if (GRHIGlobals.SupportsDedicatedSRVGraphicsNonPixelAccess) { EnumRemoveFlags(CurrentSRVAccess, ERHIAccess::SRVGraphicsNonPixel); } AccessFunction(SRV, SRV->GetParent(), CurrentSRVAccess, NoneFlags, SRV->GetSubresourceRange()); } break; case UBMT_RDG_TEXTURE_NON_PIXEL_SRV: if (FRDGTextureSRVRef SRV = Parameter.GetAsTextureSRV()) { AccessFunction(SRV, SRV->GetParent(), SRVAccess, NoneFlags, SRV->GetSubresourceRange()); } break; case UBMT_RDG_TEXTURE_UAV: if (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV()) { AccessFunction(UAV, UAV->GetParent(), UAVAccess, NoneFlags, UAV->GetSubresourceRange()); } break; case UBMT_RENDER_TARGET_BINDING_SLOTS: { const ERDGTextureAccessFlags RenderTargetAccess = ERDGTextureAccessFlags::RenderTarget; const ERHIAccess RTVAccess = ERHIAccess::RTV; const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots(); RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture(); FRDGTextureSubresourceRange Range(Texture->GetSubresourceRange()); Range.MipIndex = RenderTarget.GetMipIndex(); Range.NumMips = 1; if (RenderTarget.GetArraySlice() != -1) { Range.ArraySlice = RenderTarget.GetArraySlice(); Range.NumArraySlices = 1; } AccessFunction(nullptr, Texture, RTVAccess, RenderTargetAccess, Range); if (ResolveTexture && ResolveTexture != Texture) { // RTV|ResolveDst is not a valid state for the platform RHI, use directly ERHIAccess::ResolveDst AccessFunction(nullptr, ResolveTexture, ERHIAccess::ResolveDst, RenderTargetAccess, Range); } }); const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil; if (FRDGTextureRef Texture = DepthStencil.GetTexture()) { FRDGTextureRef ResolveTexture = DepthStencil.GetResolveTexture(); DepthStencil.GetDepthStencilAccess().EnumerateSubresources([&](ERHIAccess NewAccess, uint32 PlaneSlice) { FRDGTextureSubresourceRange Range = Texture->GetSubresourceRange(); // Adjust the range to use a single plane slice if not using of them all. if (PlaneSlice != FRHITransitionInfo::kAllSubresources) { Range.PlaneSlice = PlaneSlice; Range.NumPlaneSlices = 1; } AccessFunction(nullptr, Texture, NewAccess, RenderTargetAccess, Range); if (ResolveTexture && ResolveTexture != Texture) { // If we're resolving depth stencil, it must be DSVWrite and ResolveDst AccessFunction(nullptr, ResolveTexture, ERHIAccess::DSVWrite | ERHIAccess::ResolveDst, RenderTargetAccess, Range); } }); } if (FRDGTextureRef Texture = RenderTargets.ShadingRateTexture) { AccessFunction(nullptr, Texture, ERHIAccess::ShadingRateSource, RenderTargetAccess, Texture->GetSubresourceRangeSRV()); } } break; } })
```

<a id="sym-1520350"></a>

## EnumerateTextureAccess::__anonba985da40102

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 108 · function

```
EnumerateTextureAccess::__anonba985da40102(FRDGParameter Parameter)
```

Лямбда AST · строки 108–228

```
107 Захват лямбды — [&]
109 Выбор ветви — switch (Parameter.GetType())
111   Ветка UBMT_RDG_TEXTURE
112     Если (FRDGTextureRef Texture = Parameter.GetAsTexture())
114       Объявляет — ERHIAccess CurrentSRVAccess = SRVAccess;
115       Если (GRHIGlobals.SupportsDedicatedSRVGraphicsNonPixelAccess)
117         Вызывает EnumRemoveFlags(CurrentSRVAccess, ERHIAccess::SRVGraphicsNonPixel)
119       Вызывает AccessFunction(nullptr, Texture, CurrentSRVAccess, NoneFlags, Texture->GetSubresourceRangeSRV())
121     Выходит из ближайшего цикла или switch — break;
122   Ветка UBMT_RDG_TEXTURE_ACCESS
124     Если (FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess())
126       Вызывает AccessFunction(nullptr, TextureAccess.GetTexture(), TextureAccess.GetAccess(), NoneFlags, TextureAccess.GetSubresourceRange())
129     Выходит из ближайшего цикла или switch — break;
130   Ветка UBMT_RDG_TEXTURE_ACCESS_ARRAY
132     Объявляет — const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray();
134     Перебор — for (FRDGTextureAccess TextureAccess : TextureAccessArray)
136       Вызывает AccessFunction(nullptr, TextureAccess.GetTexture(), TextureAccess.GetAccess(), NoneFlags, TextureAccess.GetSubresourceRange())
139     Выходит из ближайшего цикла или switch — break;
140   Ветка UBMT_RDG_TEXTURE_SRV
141     Если (FRDGTextureSRVRef SRV = Parameter.GetAsTextureSRV())
143       Объявляет — ERHIAccess CurrentSRVAccess = SRVAccess;
144       Если (GRHIGlobals.SupportsDedicatedSRVGraphicsNonPixelAccess)
146         Вызывает EnumRemoveFlags(CurrentSRVAccess, ERHIAccess::SRVGraphicsNonPixel)
148       Вызывает AccessFunction(SRV, SRV->GetParent(), CurrentSRVAccess, NoneFlags, SRV->GetSubresourceRange())
150     Выходит из ближайшего цикла или switch — break;
151   Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
152     Если (FRDGTextureSRVRef SRV = Parameter.GetAsTextureSRV())
154       Вызывает AccessFunction(SRV, SRV->GetParent(), SRVAccess, NoneFlags, SRV->GetSubresourceRange())
156     Выходит из ближайшего цикла или switch — break;
157   Ветка UBMT_RDG_TEXTURE_UAV
158     Если (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV())
160       Вызывает AccessFunction(UAV, UAV->GetParent(), UAVAccess, NoneFlags, UAV->GetSubresourceRange())
162     Выходит из ближайшего цикла или switch — break;
163   Ветка UBMT_RENDER_TARGET_BINDING_SLOTS
165     Объявляет — const ERDGTextureAccessFlags RenderTargetAccess = ERDGTextureAccessFlags::RenderTarget;
167     Объявляет — const ERHIAccess RTVAccess = ERHIAccess::RTV;
169     Объявляет — const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots();
171     Вызывает RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture(); FRDGTextureSubresourceRange Range(Texture->GetSubresourceRange()); Range.MipIndex = RenderTarget.GetMipIndex(); Range.NumMips = 1; if (RenderTarget.GetArraySlice() != -1) { Range.ArraySlice = RenderTarget.GetArraySlice(); Range.NumArraySlices = 1; } AccessFunction(nullptr, Texture, RTVAccess, RenderTargetAccess, Range); if (ResolveTexture && ResolveTexture != Texture) { // RTV|ResolveDst is not a valid state for the platform RHI, use directly ERHIAccess::ResolveDst AccessFunction(nullptr, ResolveTexture, ERHIAccess::ResolveDst, RenderTargetAccess, Range); } })
195     Объявляет — const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil;
197     Если (FRDGTextureRef Texture = DepthStencil.GetTexture())
199       Объявляет — FRDGTextureRef ResolveTexture = DepthStencil.GetResolveTexture();
200       Вызывает DepthStencil.GetDepthStencilAccess().EnumerateSubresources([&](ERHIAccess NewAccess, uint32 PlaneSlice) { FRDGTextureSubresourceRange Range = Texture->GetSubresourceRange(); // Adjust the range to use a single plane slice if not using of them all. if (PlaneSlice != FRHITransitionInfo::kAllSubresources) { Range.PlaneSlice = PlaneSlice; Range.NumPlaneSlices = 1; } AccessFunction(nullptr, Texture, NewAccess, RenderTargetAccess, Range); if (ResolveTexture && ResolveTexture != Texture) { // If we're resolving depth stencil, it must be DSVWrite and ResolveDst AccessFunction(nullptr, ResolveTexture, ERHIAccess::DSVWrite | ERHIAccess::ResolveDst, RenderTargetAccess, Range); } })
221     Если (FRDGTextureRef Texture = RenderTargets.ShadingRateTexture)
223       Вызывает AccessFunction(nullptr, Texture, ERHIAccess::ShadingRateSource, RenderTargetAccess, Texture->GetSubresourceRangeSRV())
226     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520351"></a>

## EnumerateTextureAccess::__anonba985da40102::__anonba985da40202

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 172 · function

```
EnumerateTextureAccess::__anonba985da40102::__anonba985da40202(FRenderTargetBinding RenderTarget)
```

Лямбда AST · строки 172–193

```
171 Захват лямбды — [&]
173 Объявляет — FRDGTextureRef Texture = RenderTarget.GetTexture();
174 Объявляет — FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture();
176 Объявляет — FRDGTextureSubresourceRange Range(Texture->GetSubresourceRange());
177 Записывает в Range.MipIndex значение RenderTarget.GetMipIndex()
178 Записывает в Range.NumMips значение 1
180 Если (RenderTarget.GetArraySlice() != -1)
182   Записывает в Range.ArraySlice значение RenderTarget.GetArraySlice()
183   Записывает в Range.NumArraySlices значение 1
186 Вызывает AccessFunction(nullptr, Texture, RTVAccess, RenderTargetAccess, Range)
188 Если (ResolveTexture && ResolveTexture != Texture)
191   Вызывает AccessFunction(nullptr, ResolveTexture, ERHIAccess::ResolveDst, RenderTargetAccess, Range)
```

<a id="sym-1520352"></a>

## EnumerateTextureAccess::__anonba985da40102::__anonba985da40302

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 201 · function

```
EnumerateTextureAccess::__anonba985da40102::__anonba985da40302(ERHIAccess NewAccess, uint32 PlaneSlice)
```

Лямбда AST · строки 201–218

```
200 Захват лямбды — [&]
202 Объявляет — FRDGTextureSubresourceRange Range = Texture->GetSubresourceRange();
205 Если (PlaneSlice != FRHITransitionInfo::kAllSubresources)
207   Записывает в Range.PlaneSlice значение PlaneSlice
208   Записывает в Range.NumPlaneSlices значение 1
211 Вызывает AccessFunction(nullptr, Texture, NewAccess, RenderTargetAccess, Range)
213 Если (ResolveTexture && ResolveTexture != Texture)
216   Вызывает AccessFunction(nullptr, ResolveTexture, ERHIAccess::DSVWrite | ERHIAccess::ResolveDst, RenderTargetAccess, Range)
```

<a id="sym-1520353"></a>

## EnumerateBufferAccess

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 233 · function

```
void EnumerateBufferAccess(FRDGParameterStruct PassParameters,ERDGPassFlags PassFlags,TAccessFunction AccessFunction)
```

AST · строки 233–280

```
235 Объявляет — ERHIAccess SRVAccess, UAVAccess;
236 Вызывает GetPassAccess(PassFlags, SRVAccess, UAVAccess)
238 Вызывает PassParameters.EnumerateBuffers([&](FRDGParameter Parameter) { switch (Parameter.GetType()) { case UBMT_RDG_BUFFER_ACCESS: if (FRDGBufferAccess BufferAccess = Parameter.GetAsBufferAccess()) { AccessFunction(nullptr, BufferAccess.GetBuffer(), BufferAccess.GetAccess()); } break; case UBMT_RDG_BUFFER_ACCESS_ARRAY: { const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray(); for (FRDGBufferAccess BufferAccess : BufferAccessArray) { AccessFunction(nullptr, BufferAccess.GetBuffer(), BufferAccess.GetAccess()); } } break; case UBMT_RDG_BUFFER_SRV: if (FRDGBufferSRVRef SRV = Parameter.GetAsBufferSRV()) { FRDGBufferRef Buffer = SRV->GetParent(); ERHIAccess BufferAccess = SRVAccess; if (EnumHasAnyFlags(Buffer->Desc.Usage, BUF_AccelerationStructure)) { BufferAccess = ERHIAccess::BVHRead | ERHIAccess::SRVMask; } AccessFunction(SRV, Buffer, BufferAccess); } break; case UBMT_RDG_BUFFER_UAV: if (FRDGBufferUAVRef UAV = Parameter.GetAsBufferUAV()) { AccessFunction(UAV, UAV->GetParent(), UAVAccess); } break; } })
```

<a id="sym-1520354"></a>

## EnumerateBufferAccess::__anonba985da40402

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 239 · function

```
EnumerateBufferAccess::__anonba985da40402(FRDGParameter Parameter)
```

Лямбда AST · строки 239–279

```
238 Захват лямбды — [&]
240 Выбор ветви — switch (Parameter.GetType())
242   Ветка UBMT_RDG_BUFFER_ACCESS
243     Если (FRDGBufferAccess BufferAccess = Parameter.GetAsBufferAccess())
245       Вызывает AccessFunction(nullptr, BufferAccess.GetBuffer(), BufferAccess.GetAccess())
247     Выходит из ближайшего цикла или switch — break;
248   Ветка UBMT_RDG_BUFFER_ACCESS_ARRAY
250     Объявляет — const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray();
252     Перебор — for (FRDGBufferAccess BufferAccess : BufferAccessArray)
254       Вызывает AccessFunction(nullptr, BufferAccess.GetBuffer(), BufferAccess.GetAccess())
257     Выходит из ближайшего цикла или switch — break;
258   Ветка UBMT_RDG_BUFFER_SRV
259     Если (FRDGBufferSRVRef SRV = Parameter.GetAsBufferSRV())
261       Объявляет — FRDGBufferRef Buffer = SRV->GetParent();
262       Объявляет — ERHIAccess BufferAccess = SRVAccess;
264       Если (EnumHasAnyFlags(Buffer->Desc.Usage, BUF_AccelerationStructure))
266         Записывает в BufferAccess значение ERHIAccess::BVHRead | ERHIAccess::SRVMask
269       Вызывает AccessFunction(SRV, Buffer, BufferAccess)
271     Выходит из ближайшего цикла или switch — break;
272   Ветка UBMT_RDG_BUFFER_UAV
273     Если (FRDGBufferUAVRef UAV = Parameter.GetAsBufferUAV())
275       Вызывает AccessFunction(UAV, UAV->GetParent(), UAVAccess)
277     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520355"></a>

## GetHandleIfNoUAVBarrier

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 282 · function

```
FRDGViewHandle GetHandleIfNoUAVBarrier(FRDGViewRef Resource)
```

AST · строки 282–292

```
284 Если (Resource && (Resource->Type == ERDGViewType::BufferUAV || Resource->Type == ERDGViewType::TextureUAV))
286   Если (EnumHasAnyFlags(static_cast<FRDGUnorderedAccessViewRef>(Resource)->Flags, ERDGUnorderedAccessViewFlags::SkipBarrier))
288     Возвращает Resource->GetHandle()
291 Возвращает FRDGViewHandle::Null
```

<a id="sym-1520356"></a>

## GetTextureViewTransitionFlags

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 294 · function

```
EResourceTransitionFlags GetTextureViewTransitionFlags(FRDGViewRef Resource,FRDGTextureRef Texture)
```

AST · строки 294–328

```
296 Если (Resource)
298   Выбор ветви — switch (Resource->Type)
300     Ветка ERDGViewType::TextureUAV
302       Объявляет — FRDGTextureUAVRef UAV = static_cast<FRDGTextureUAVRef>(Resource);
303       Если (UAV->Desc.MetaData != ERDGTextureMetaDataAccess::None)
305         Возвращает EResourceTransitionFlags::MaintainCompression
308       Выходит из ближайшего цикла или switch — break;
309     Ветка ERDGViewType::TextureSRV
311       Объявляет — FRDGTextureSRVRef SRV = static_cast<FRDGTextureSRVRef>(Resource);
312       Если (SRV->Desc.MetaData != ERDGTextureMetaDataAccess::None)
314         Возвращает EResourceTransitionFlags::MaintainCompression
317       Выходит из ближайшего цикла или switch — break;
320 Иначе
322   Если (EnumHasAnyFlags(Texture->Flags, ERDGTextureFlags::MaintainCompression))
324     Возвращает EResourceTransitionFlags::MaintainCompression
327 Возвращает EResourceTransitionFlags::None
```

<a id="sym-1520357"></a>

## FRDGBuilder::SetFlushResourcesRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 330 · function

```
void FRDGBuilder::SetFlushResourcesRHI()
```

AST · строки 330–343

```
332 Если (GRHINeedsExtraDeletionLatency || !GRHICommandList.Bypass())
334   Вызывает checkf(!bFlushResourcesRHI, TEXT("SetFlushRHIResources has been already been called. It may only be called once."))
335   Записывает в bFlushResourcesRHI значение true
337   Если (IsImmediateMode())
339     Вызывает BeginFlushResourcesRHI()
340     Вызывает EndFlushResourcesRHI()
```

<a id="sym-1520358"></a>

## FRDGBuilder::BeginFlushResourcesRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 345 · function

```
void FRDGBuilder::BeginFlushResourcesRHI()
```

AST · строки 345–366

```
347 Если (!bFlushResourcesRHI)
349   Завершает вызов без значения
352 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(STAT_RDG_FlushResourcesRHI)
353 Вызывает SCOPED_NAMED_EVENT(BeginFlushResourcesRHI, FColor::Emerald)
355 Объявляет — static const auto CVarEnablePSOAsyncCacheConsolidation = IConsoleManager::Get().FindConsoleVariable(TEXT("r.pso.EnableAsyncCacheConsolidation"));
356 Если (CVarEnablePSOAsyncCacheConsolidation->GetBool())
359   Записывает в WaitOutstandingTasks значение GRHICommandList.WaitOutstandingTasks
361 Иначе
364   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
```

<a id="sym-1520359"></a>

## FRDGBuilder::EndFlushResourcesRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 368 · function

```
void FRDGBuilder::EndFlushResourcesRHI()
```

AST · строки 368–396

```
370 Если (!bFlushResourcesRHI)
372   Завершает вызов без значения
375 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(STAT_RDG_FlushResourcesRHI)
376 Вызывает CSV_SCOPED_SET_WAIT_STAT(FlushResourcesRHI)
377 Вызывает SCOPED_NAMED_EVENT(EndFlushResourcesRHI, FColor::Emerald)
379 Объявляет — static const auto CVarEnablePSOAsyncCacheConsolidation = IConsoleManager::Get().FindConsoleVariable(TEXT("r.pso.EnableAsyncCacheConsolidation"));
380 Если (CVarEnablePSOAsyncCacheConsolidation->GetBool())
383   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread, ERHISubmitFlags::DeleteResources)
386   Вызывает GRHICommandList.WaitForTasks(WaitOutstandingTasks)
388 Иначе
391   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
395 Вызывает PipelineStateCache::FlushResources()
```

<a id="sym-1520360"></a>

## FRDGBuilder::TickPoolElements

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 398 · function

```
void FRDGBuilder::TickPoolElements()
```

AST · строки 398–466

```
400 Вызывает GRenderGraphResourcePool.TickPoolElements()
402 Ветка препроцессора — #if RDG_ENABLE_DEBUG
403   Если (GRDGTransitionLog > 0)
405     Операция — --GRDGTransitionLog
409 Ветка препроцессора — #if RDG_STATS
410   Вызывает CSV_CUSTOM_STAT(RDGCount, Passes, GRDGStatPassCount, ECsvCustomStatOp::Set)
411   Вызывает CSV_CUSTOM_STAT(RDGCount, Buffers, GRDGStatBufferCount, ECsvCustomStatOp::Set)
412   Вызывает CSV_CUSTOM_STAT(RDGCount, Textures, GRDGStatTextureCount, ECsvCustomStatOp::Set)
414   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_PassCount, GRDGStatPassCount)
415   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_PassCullCount, GRDGStatPassCullCount)
416   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_RenderPassMergeCount, GRDGStatRenderPassMergeCount)
417   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_PassDependencyCount, GRDGStatPassDependencyCount)
418   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_TextureCount, GRDGStatTextureCount)
419   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_TextureReferenceCount, GRDGStatTextureReferenceCount)
420   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_TextureReferenceAverage, (float)(GRDGStatTextureReferenceCount / FMath::Max((float)GRDGStatTextureCount, 1.0f)))
421   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_BufferCount, GRDGStatBufferCount)
422   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_BufferReferenceCount, GRDGStatBufferReferenceCount)
423   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_BufferReferenceAverage, (float)(GRDGStatBufferReferenceCount / FMath::Max((float)GRDGStatBufferCount, 1.0f)))
424   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_ViewCount, GRDGStatViewCount)
425   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_TransientTextureCount, GRDGStatTransientTextureCount)
426   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_TransientBufferCount, GRDGStatTransientBufferCount)
427   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_TransitionCount, GRDGStatTransitionCount)
428   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_AliasingCount, GRDGStatAliasingCount)
429   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_TransitionBatchCount, GRDGStatTransitionBatchCount)
430   Вызывает TRACE_COUNTER_SET(COUNTER_RDG_MemoryWatermark, int64(GRDGStatMemoryWatermark))
432   Вызывает SET_DWORD_STAT(STAT_RDG_PassCount, GRDGStatPassCount)
433   Вызывает SET_DWORD_STAT(STAT_RDG_PassCullCount, GRDGStatPassCullCount)
434   Вызывает SET_DWORD_STAT(STAT_RDG_RenderPassMergeCount, GRDGStatRenderPassMergeCount)
435   Вызывает SET_DWORD_STAT(STAT_RDG_PassDependencyCount, GRDGStatPassDependencyCount)
436   Вызывает SET_DWORD_STAT(STAT_RDG_TextureCount, GRDGStatTextureCount)
437   Вызывает SET_DWORD_STAT(STAT_RDG_TextureReferenceCount, GRDGStatTextureReferenceCount)
438   Вызывает SET_FLOAT_STAT(STAT_RDG_TextureReferenceAverage, (float)(GRDGStatTextureReferenceCount / FMath::Max((float)GRDGStatTextureCount, 1.0f)))
439   Вызывает SET_DWORD_STAT(STAT_RDG_BufferCount, GRDGStatBufferCount)
440   Вызывает SET_DWORD_STAT(STAT_RDG_BufferReferenceCount, GRDGStatBufferReferenceCount)
441   Вызывает SET_FLOAT_STAT(STAT_RDG_BufferReferenceAverage, (float)(GRDGStatBufferReferenceCount / FMath::Max((float)GRDGStatBufferCount, 1.0f)))
442   Вызывает SET_DWORD_STAT(STAT_RDG_ViewCount, GRDGStatViewCount)
443   Вызывает SET_DWORD_STAT(STAT_RDG_TransientTextureCount, GRDGStatTransientTextureCount)
444   Вызывает SET_DWORD_STAT(STAT_RDG_TransientBufferCount, GRDGStatTransientBufferCount)
445   Вызывает SET_DWORD_STAT(STAT_RDG_TransitionCount, GRDGStatTransitionCount)
446   Вызывает SET_DWORD_STAT(STAT_RDG_AliasingCount, GRDGStatAliasingCount)
447   Вызывает SET_DWORD_STAT(STAT_RDG_TransitionBatchCount, GRDGStatTransitionBatchCount)
448   Вызывает SET_MEMORY_STAT(STAT_RDG_MemoryWatermark, int64(GRDGStatMemoryWatermark))
450   Записывает в GRDGStatPassCount значение 0
451   Записывает в GRDGStatPassCullCount значение 0
452   Записывает в GRDGStatRenderPassMergeCount значение 0
453   Записывает в GRDGStatPassDependencyCount значение 0
454   Записывает в GRDGStatTextureCount значение 0
455   Записывает в GRDGStatTextureReferenceCount значение 0
456   Записывает в GRDGStatBufferCount значение 0
457   Записывает в GRDGStatBufferReferenceCount значение 0
458   Записывает в GRDGStatViewCount значение 0
459   Записывает в GRDGStatTransientTextureCount значение 0
460   Записывает в GRDGStatTransientBufferCount значение 0
461   Записывает в GRDGStatTransitionCount значение 0
462   Записывает в GRDGStatAliasingCount значение 0
463   Записывает в GRDGStatTransitionBatchCount значение 0
464   Записывает в GRDGStatMemoryWatermark значение 0
```

<a id="sym-1520361"></a>

## FRDGBuilder::IsImmediateMode

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 468 · function

```
bool FRDGBuilder::IsImmediateMode()
```

AST · строки 468–471

```
470 Возвращает ::IsImmediateMode()
```

<a id="sym-1520362"></a>

## FRDGBuilder::OverridePassFlags

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 473 · function

```
ERDGPassFlags FRDGBuilder::OverridePassFlags(const TCHAR * PassName,ERDGPassFlags PassFlags) const
```

AST с фрагментами · строки 473–500

```
475 Фрагмент с неоднозначным синтаксисом — const bool bDebugAllowedForPass =
476 Ветка препроцессора — #if RDG_ENABLE_DEBUG
477   Вызывает IsDebugAllowedForPass(PassName)
478   Ветка препроцессора — #else
479     Операция — true
482 Если (bSupportsAsyncCompute)
484   Если (EnumHasAnyFlags(PassFlags, ERDGPassFlags::Compute) && GRDGAsyncCompute == RDG_ASYNC_COMPUTE_FORCE_ENABLED)
486     Обновляет PassFlags операцией &= с ~ERDGPassFlags::Compute
487     Обновляет PassFlags операцией |= с ERDGPassFlags::AsyncCompute
490 Иначе
492   Если (EnumHasAnyFlags(PassFlags, ERDGPassFlags::AsyncCompute))
494     Обновляет PassFlags операцией &= с ~ERDGPassFlags::AsyncCompute
495     Обновляет PassFlags операцией |= с ERDGPassFlags::Compute
499 Возвращает PassFlags
```

<a id="sym-1520363"></a>

## FRDGBuilder::IsTransient

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 502 · function

```
bool FRDGBuilder::IsTransient(FRDGBufferRef Buffer) const
```

AST · строки 502–520

```
504 Если (!bSupportsTransientBuffers || Buffer->bQueuedForUpload)
506   Возвращает false
509 Если (!IsTransientInternal(Buffer, EnumHasAnyFlags(Buffer->Desc.Usage, BUF_FastVRAM)))
511   Возвращает false
514 Если (!GRDGTransientIndirectArgBuffers && EnumHasAnyFlags(Buffer->Desc.Usage, BUF_DrawIndirect))
516   Возвращает false
519 Возвращает EnumHasAnyFlags(Buffer->Desc.Usage, BUF_UnorderedAccess)
```

<a id="sym-1520364"></a>

## FRDGBuilder::IsTransient

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 522 · function

```
bool FRDGBuilder::IsTransient(FRDGTextureRef Texture) const
```

AST · строки 522–535

```
524 Если (!bSupportsTransientTextures)
526   Возвращает false
529 Если (EnumHasAnyFlags(Texture->Desc.Flags, ETextureCreateFlags::Shared))
531   Возвращает false
534 Возвращает IsTransientInternal(Texture, EnumHasAnyFlags(Texture->Desc.Flags, ETextureCreateFlags::FastVRAM))
```

<a id="sym-1520365"></a>

## FRDGBuilder::IsTransientInternal

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 537 · function

```
bool FRDGBuilder::IsTransientInternal(FRDGViewableResource * Resource,bool bFastVRAM) const
```

AST · строки 537–584

```
540 Если (!bFastVRAM || !FPlatformMemory::SupportsFastVRAMMemory())
542   Если (GRDGTransientAllocator == 2)
544     Возвращает false
547   Если (Resource->bForceNonTransient)
549     Возвращает false
552   Если (Resource->bExtracted)
554     Если (GRDGTransientExtractedResources == 0)
556       Возвращает false
559     Если (GRDGTransientExtractedResources == 1 && Resource->TransientExtractionHint == FRDGViewableResource::ETransientExtractionHint::Disable)
561       Возвращает false
566 Ветка препроцессора — #if RDG_ENABLE_DEBUG
567   Если (GRDGDebugDisableTransientResources != 0)
569     Объявляет — const bool bDebugAllowed = IsDebugAllowedForResource(Resource->Name);
571     Если (GRDGDebugDisableTransientResources == 2 && Resource->Type == ERDGViewableResourceType::Buffer && bDebugAllowed)
573       Возвращает false
576     Если (GRDGDebugDisableTransientResources == 3 && Resource->Type == ERDGViewableResourceType::Texture && bDebugAllowed)
578       Возвращает false
583 Возвращает true
```

<a id="sym-1520366"></a>

## FRDGBuilder::FRDGBuilder

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 586 · function

```
FRDGBuilder::FRDGBuilder(FRHICommandListImmediate & InRHICmdList,FRDGEventName InName,ERDGBuilderFlags InFlags,EShaderPlatform ShaderPlatform)
```

AST · строки 586–646

```
587 Инициализирует — : FRDGScopeState(InRHICmdList, IsImmediateMode(), ::IsParallelExecuteEnabled(ShaderPlatform) && EnumHasAnyFlags(InFlags, ERDGBuilderFlags::ParallelExecute)) , RootAllocatorScope(Allocators.Root) , Blackboard(Allocators.Root) , BuilderName(InName) , TransientResourceAllocator(GRDGTransientAllocator != 0 && !::IsImmediateMode() ? GRDGTransientResourceAllocator.Get() : nullptr) , ExtendResourceLifetimeScope(RHICmdList) #if RDG_ENABLE_DEBUG , UserValidation(Allocators.Root) , BarrierValidation(&Passes, BuilderName)
598 Записывает в ProloguePass значение SetupEmptyPass(Passes.Allocate<FRDGSentinelPass>(Allocators.Root, RDG_EVENT_NAME("Graph Prologue (Graphics)")))
600 Записывает в bSupportsAsyncCompute значение IsAsyncComputeSupported(ShaderPlatform)
601 Записывает в bSupportsRenderPassMerge значение IsRenderPassMergeEnabled(ShaderPlatform)
603 Объявляет — const bool bParallelExecuteFlag = EnumHasAnyFlags(InFlags, ERDGBuilderFlags::ParallelExecute);
604 Объявляет — const bool bParallelExecuteAllowedAwait = ::IsParallelExecuteEnabled(ShaderPlatform);
605 Объявляет — const bool bParallelExecuteAllowedAsync = bParallelExecuteAllowedAwait && GRDGParallelExecute > 1;
607 Если (bParallelExecuteFlag)
609   Если (bParallelExecuteAllowedAsync)
611     Записывает в ParallelExecute.TaskMode значение ERDGPassTaskMode::Async
613   Иначе
613     Если (bParallelExecuteAllowedAwait)
615       Записывает в ParallelExecute.TaskMode значение ERDGPassTaskMode::Await
619 Объявляет — const bool bParallelSetupEnabledForPlatform = ::IsParallelSetupEnabled(ShaderPlatform);
620 Записывает в ParallelSetup.bEnabled значение bParallelSetupEnabledForPlatform && EnumHasAnyFlags(InFlags, ERDGBuilderFlags::ParallelSetup)
621 Ветка препроцессора — #if RDG_ENABLE_PARALLEL_TASKS
622   Записывает в ParallelSetup.TaskPriorityBias значение GRDGParallelSetupTaskPriorityBias
624 Записывает в AsyncSetupQueue.bEnabled значение ParallelSetup.bEnabled && GRDGAsyncSetupQueue != 0
626 Записывает в bParallelCompileEnabled значение GRDGParallelCompile && ::IsParallelSetupEnabled(ShaderPlatform) && EnumHasAnyFlags(InFlags, ERDGBuilderFlags::ParallelCompile)
628 Если (TransientResourceAllocator)
630   Записывает в bSupportsTransientTextures значение TransientResourceAllocator->SupportsResourceType(ERHITransientResourceType::Texture)
631   Записывает в bSupportsTransientBuffers значение TransientResourceAllocator->SupportsResourceType(ERHITransientResourceType::Buffer)
634 Ветка препроцессора — #if RDG_DUMP_RESOURCES
635   Вызывает DumpNewGraphBuilder()
638 Ветка препроцессора — #if RDG_ENABLE_DEBUG
639   Вызывает UserValidation.SetParallelExecuteEnabled(ParallelExecute.TaskMode != ERDGPassTaskMode::Inline)
640   Если (GRDGAllowRHIAccessAsync.load(std::memory_order_relaxed) != bParallelExecuteAllowedAsync)
642     Вызывает WaitForAsyncExecuteTask()
643     Вызывает GRDGAllowRHIAccessAsync.store(bParallelExecuteAllowedAsync, std::memory_order_relaxed)
```

<a id="sym-1520367"></a>

## FRDGBuilder::FAsyncDeleter::~FAsyncDeleter

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 650 · function

```
FRDGBuilder::FAsyncDeleter::~FAsyncDeleter()
```

Границы Ctags · строки 650–663

```
652 Если (Function)
655   Записывает в LastTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [Function = MoveTemp(Function)] () mutable { // Call and release the contents of the function inside the task lamda. Function(); Function = {}; }, MakeArrayView({ LastTask, Prerequisites }))
```

<a id="sym-1520368"></a>

## FRDGBuilder::FAsyncDeleter::~FAsyncDeleter::__anonba985da40502

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 656 · function

```
FRDGBuilder::FAsyncDeleter::~FAsyncDeleter::__anonba985da40502()
```

Лямбда AST · строки 656–661

```
655 Захват лямбды — [Function = MoveTemp(Function)]
658 Вызывает Function()
659 Записывает в Function значение {}
```

<a id="sym-1520369"></a>

## FRDGBuilder::WaitForAsyncDeleteTask

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 665 · function

```
void FRDGBuilder::WaitForAsyncDeleteTask()
```

AST · строки 665–669

```
667 Вызывает FAsyncDeleter::LastTask.Wait()
668 Записывает в FAsyncDeleter::LastTask значение {}
```

<a id="sym-1520370"></a>

## FRDGBuilder::GetAsyncDeleteTask

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 671 · function

```
const UE::Tasks::FTask & FRDGBuilder::GetAsyncDeleteTask()
```

Границы Ctags · строки 671–674

```
673 Возвращает FAsyncDeleter::LastTask
```

<a id="sym-1520371"></a>

## FRDGBuilder::WaitForAsyncExecuteTask

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 678 · function

```
void FRDGBuilder::WaitForAsyncExecuteTask()
```

AST · строки 678–685

```
680 Если (FParallelExecute::LastAsyncExecuteTask.IsValid())
682   Вызывает FParallelExecute::LastAsyncExecuteTask.Wait()
683   Записывает в FParallelExecute::LastAsyncExecuteTask значение {}
```

<a id="sym-1520372"></a>

## FRDGBuilder::GetAsyncExecuteTask

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 687 · function

```
const UE::Tasks::FTask & FRDGBuilder::GetAsyncExecuteTask()
```

Границы Ctags · строки 687–690

```
689 Возвращает FParallelExecute::LastAsyncExecuteTask
```

<a id="sym-1520373"></a>

## FRDGBuilder::~FRDGBuilder

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 692 · function

```
FRDGBuilder::~FRDGBuilder()
```

AST с фрагментами · строки 692–719

```
694 Если (ParallelExecute.TaskMode != ERDGPassTaskMode::Inline && (ParallelExecute.TasksAsync || GRDGParallelDestruction > 0))
696   Если (ParallelExecute.TasksAsync)
698     Вызывает ParallelExecute.TasksAsync->Trigger()
699     Записывает в AsyncDeleter.Prerequisites значение MoveTemp(*ParallelExecute.TasksAsync)
700     Вызывает ParallelExecute.TasksAsync.Reset()
703   Записывает в AsyncDeleter.Function значение [ Allocators = MoveTemp(Allocators), Passes = MoveTemp(Passes), Textures = MoveTemp(Textures), Buffers = MoveTemp(Buffers), Views = MoveTemp(Views), UniformBuffers = MoveTemp(UniformBuffers), Blackboard = MoveTemp(Blackboard), ActivePooledTextures = MoveTemp(ActivePooledTextures), ActivePooledBuffers = MoveTemp(ActivePooledBuffers), UploadedBuffers = MoveTemp(UploadedBuffers) #if WITH_RHI_BREADCRUMBS , BreadcrumbAllocator = GetBreadcrumbAllocator().AsShared() #endif ] () mutable {}
```

<a id="sym-1520374"></a>

## FRDGBuilder::~FRDGBuilder::__anonba985da40602

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 717 · function

```
FRDGBuilder::~FRDGBuilder::__anonba985da40602()
```

Лямбда AST · строки 717–717

```
703 Захват лямбды — [ Allocators = MoveTemp(Allocators), Passes = MoveTemp(Passes), Textures = MoveTemp(Textures), Buffers = MoveTemp(Buffers), Views = MoveTemp(Views), UniformBuffers = MoveTemp(UniformBuffers), Blackboard = MoveTemp(Blackboard), ActivePooledTextures = MoveTemp(ActivePooledTextures), ActivePooledBuffers = MoveTemp(ActivePooledBuffers), UploadedBuffers = MoveTemp(UploadedBuffers) #if WITH_RHI_BREADCRUMBS , BreadcrumbAllocator = GetBreadcrumbAllocator().AsShared() #endif ]
717 Пустое тело функции.
```

<a id="sym-1520375"></a>

## FRDGBuilder::ConvertToExternalBuffer

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 723 · function

```
const TRefCountPtr<FRDGPooledBuffer> & FRDGBuilder::ConvertToExternalBuffer(FRDGBufferRef Buffer)
```

Границы Ctags · строки 723–737

```
725 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateConvertToExternalResource(Buffer))
726 Если (!Buffer->bExternal)
728   Записывает в Buffer->bExternal значение 1
729   Если (!Buffer->ResourceRHI)
731     Вызывает SetExternalPooledBufferRHI(Buffer, AllocatePooledBufferRHI(RHICmdList, Buffer))
733   Вызывает ExternalBuffers.FindOrAdd(Buffer->GetRHIUnchecked(), Buffer)
734   Вызывает AsyncSetupQueue.Push(FAsyncSetupOp::CullRootBuffer(Buffer))
736 Возвращает GetPooledBuffer(Buffer)
```

<a id="sym-1520376"></a>

## FRDGBuilder::ConvertToExternalTexture

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 739 · function

```
const TRefCountPtr<IPooledRenderTarget> & FRDGBuilder::ConvertToExternalTexture(FRDGTextureRef Texture)
```

Границы Ctags · строки 739–753

```
741 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateConvertToExternalResource(Texture))
742 Если (!Texture->bExternal)
744   Записывает в Texture->bExternal значение 1
745   Если (!Texture->ResourceRHI)
747     Вызывает SetExternalPooledRenderTargetRHI(Texture, AllocatePooledRenderTargetRHI(RHICmdList, Texture))
749   Вызывает ExternalTextures.FindOrAdd(Texture->GetRHIUnchecked(), Texture)
750   Вызывает AsyncSetupQueue.Push(FAsyncSetupOp::CullRootTexture(Texture))
752 Возвращает GetPooledTexture(Texture)
```

<a id="sym-1520377"></a>

## FRDGBuilder::ConvertToExternalUniformBuffer

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 755 · function

```
FRHIUniformBuffer * FRDGBuilder::ConvertToExternalUniformBuffer(FRDGUniformBufferRef UniformBuffer)
```

AST · строки 755–889

```
757 Если (!UniformBuffer->bExternal)
759   Вызывает UniformBuffer->GetParameters().Enumerate([this](const FRDGParameter& Param) { const auto ConvertTexture = [](FRDGBuilder* Builder, FRDGTextureRef Texture) { if (Texture && !Texture->IsExternal()) { Builder->ConvertToExternalTexture(Texture); } }; const auto ConvertBuffer = [](FRDGBuilder* Builder, FRDGBufferRef Buffer) { if (Buffer && !Buffer->IsExternal()) { Builder->ConvertToExternalBuffer(Buffer); } }; const auto ConvertView = [this] (FRDGView* View) { if (!View->ResourceRHI) { InitViewRHI(RHICmdList, View); } }; switch (Param.GetType()) { case UBMT_RDG_TEXTURE: { ConvertTexture(this, Param.GetAsTexture()); } break; case UBMT_RDG_TEXTURE_ACCESS: { ConvertTexture(this, Param.GetAsTextureAccess().GetTexture()); } break; case UBMT_RDG_TEXTURE_ACCESS_ARRAY: { const FRDGTextureAccessArray& Array = Param.GetAsTextureAccessArray(); for (int Index = 0; Index < Array.Num(); ++Index) { ConvertTexture(this, Array[Index].GetTexture()); } } break; case UBMT_RDG_TEXTURE_SRV: case UBMT_RDG_TEXTURE_NON_PIXEL_SRV: { ConvertTexture(this, Param.GetAsTextureSRV()->Desc.Texture); ConvertView(Param.GetAsView()); } break; case UBMT_RDG_TEXTURE_UAV: { ConvertTexture(this, Param.GetAsTextureUAV()->Desc.Texture); ConvertView(Param.GetAsView()); } break; case UBMT_RDG_BUFFER_ACCESS: { ConvertBuffer(this, Param.GetAsBufferAccess().GetBuffer()); } break; case UBMT_RDG_BUFFER_ACCESS_ARRAY: { const FRDGBufferAccessArray& Array = Param.GetAsBufferAccessArray(); for (int Index = 0; Index < Array.Num(); ++Index) { ConvertBuffer(this, Array[Index].GetBuffer()); } } break; case UBMT_RDG_BUFFER_SRV: { ConvertBuffer(this, Param.GetAsBufferSRV()->Desc.Buffer); ConvertView(Param.GetAsView()); } break; case UBMT_RDG_BUFFER_UAV: { ConvertBuffer(this, Param.GetAsBufferUAV()->Desc.Buffer); ConvertView(Param.GetAsView()); } break; case UBMT_RDG_UNIFORM_BUFFER: { FRDGUniformBufferRef Buffer = Param.GetAsUniformBuffer().GetUniformBuffer(); if (Buffer) { ConvertToExternalUniformBuffer(Buffer); } } break; // Non-RDG cases case UBMT_INT32: case UBMT_UINT32: case UBMT_FLOAT32: case UBMT_TEXTURE: case UBMT_SRV: case UBMT_UAV: case UBMT_SAMPLER: case UBMT_NESTED_STRUCT: case UBMT_INCLUDED_STRUCT: case UBMT_REFERENCED_STRUCT: case UBMT_RENDER_TARGET_BINDING_SLOTS: break; default: check(0); } })
874 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateConvertToExternalUniformBuffer(UniformBuffer))
875 Если (!UniformBuffer->bExternal)
877   Записывает в UniformBuffer->bExternal значение true
880   Если (!UniformBuffer->GetRHIUnchecked())
883     Вызывает IF_RDG_ENABLE_DEBUG(GRDGAllowRHIAccess.store(true, std::memory_order_relaxed))
884     Вызывает UniformBuffer->InitRHI()
885     Вызывает IF_RDG_ENABLE_DEBUG(GRDGAllowRHIAccess.store(false, std::memory_order_relaxed))
888 Возвращает UniformBuffer->GetRHIUnchecked()
```

<a id="sym-1520378"></a>

## FRDGBuilder::ConvertToExternalUniformBuffer::__anonba985da40702

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 760 · function

```
FRDGBuilder::ConvertToExternalUniformBuffer::__anonba985da40702(const FRDGParameter& Param)
```

Лямбда AST · строки 760–872

```
759 Захват лямбды — [this]
761 Объявляет — const auto ConvertTexture = [](FRDGBuilder* Builder, FRDGTextureRef Texture) { if (Texture && !Texture->IsExternal()) { Builder->ConvertToExternalTexture(Texture); } };
769 Объявляет — const auto ConvertBuffer = [](FRDGBuilder* Builder, FRDGBufferRef Buffer) { if (Buffer && !Buffer->IsExternal()) { Builder->ConvertToExternalBuffer(Buffer); } };
777 Объявляет — const auto ConvertView = [this] (FRDGView* View) { if (!View->ResourceRHI) { InitViewRHI(RHICmdList, View); } };
785 Выбор ветви — switch (Param.GetType())
787   Ветка UBMT_RDG_TEXTURE
789     Вызывает ConvertTexture(this, Param.GetAsTexture())
791     Выходит из ближайшего цикла или switch — break;
792   Ветка UBMT_RDG_TEXTURE_ACCESS
794     Вызывает ConvertTexture(this, Param.GetAsTextureAccess().GetTexture())
796     Выходит из ближайшего цикла или switch — break;
797   Ветка UBMT_RDG_TEXTURE_ACCESS_ARRAY
799     Объявляет — const FRDGTextureAccessArray& Array = Param.GetAsTextureAccessArray();
800     Цикл — for (int Index = 0; Index < Array.Num(); ++Index)
802       Вызывает ConvertTexture(this, Array[Index].GetTexture())
805     Выходит из ближайшего цикла или switch — break;
806   Ветка UBMT_RDG_TEXTURE_SRV
807   Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
809     Вызывает ConvertTexture(this, Param.GetAsTextureSRV()->Desc.Texture)
810     Вызывает ConvertView(Param.GetAsView())
812     Выходит из ближайшего цикла или switch — break;
813   Ветка UBMT_RDG_TEXTURE_UAV
815     Вызывает ConvertTexture(this, Param.GetAsTextureUAV()->Desc.Texture)
816     Вызывает ConvertView(Param.GetAsView())
818     Выходит из ближайшего цикла или switch — break;
819   Ветка UBMT_RDG_BUFFER_ACCESS
821     Вызывает ConvertBuffer(this, Param.GetAsBufferAccess().GetBuffer())
823     Выходит из ближайшего цикла или switch — break;
824   Ветка UBMT_RDG_BUFFER_ACCESS_ARRAY
826     Объявляет — const FRDGBufferAccessArray& Array = Param.GetAsBufferAccessArray();
827     Цикл — for (int Index = 0; Index < Array.Num(); ++Index)
829       Вызывает ConvertBuffer(this, Array[Index].GetBuffer())
832     Выходит из ближайшего цикла или switch — break;
833   Ветка UBMT_RDG_BUFFER_SRV
835     Вызывает ConvertBuffer(this, Param.GetAsBufferSRV()->Desc.Buffer)
836     Вызывает ConvertView(Param.GetAsView())
838     Выходит из ближайшего цикла или switch — break;
839   Ветка UBMT_RDG_BUFFER_UAV
841     Вызывает ConvertBuffer(this, Param.GetAsBufferUAV()->Desc.Buffer)
842     Вызывает ConvertView(Param.GetAsView())
844     Выходит из ближайшего цикла или switch — break;
845   Ветка UBMT_RDG_UNIFORM_BUFFER
847     Объявляет — FRDGUniformBufferRef Buffer = Param.GetAsUniformBuffer().GetUniformBuffer();
848     Если (Buffer)
850       Вызывает ConvertToExternalUniformBuffer(Buffer)
853     Выходит из ближайшего цикла или switch — break;
856   Ветка UBMT_INT32
857   Ветка UBMT_UINT32
858   Ветка UBMT_FLOAT32
859   Ветка UBMT_TEXTURE
860   Ветка UBMT_SRV
861   Ветка UBMT_UAV
862   Ветка UBMT_SAMPLER
863   Ветка UBMT_NESTED_STRUCT
864   Ветка UBMT_INCLUDED_STRUCT
865   Ветка UBMT_REFERENCED_STRUCT
866   Ветка UBMT_RENDER_TARGET_BINDING_SLOTS
867     Выходит из ближайшего цикла или switch — break;
869   Ветка default
870     Вызывает check(0)
```

<a id="sym-1520379"></a>

## FRDGBuilder::ConvertToExternalUniformBuffer::__anonba985da40702::__anonba985da40802

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 762 · function

```
FRDGBuilder::ConvertToExternalUniformBuffer::__anonba985da40702::__anonba985da40802(FRDGBuilder* Builder, FRDGTextureRef Texture)
```

Лямбда AST · строки 762–767

```
761 Захват лямбды — []
763 Если (Texture && !Texture->IsExternal())
765   Вызывает Builder->ConvertToExternalTexture(Texture)
```

<a id="sym-1520380"></a>

## FRDGBuilder::ConvertToExternalUniformBuffer::__anonba985da40702::__anonba985da40902

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 770 · function

```
FRDGBuilder::ConvertToExternalUniformBuffer::__anonba985da40702::__anonba985da40902(FRDGBuilder* Builder, FRDGBufferRef Buffer)
```

Лямбда AST · строки 770–775

```
769 Захват лямбды — []
771 Если (Buffer && !Buffer->IsExternal())
773   Вызывает Builder->ConvertToExternalBuffer(Buffer)
```

<a id="sym-1520381"></a>

## FRDGBuilder::ConvertToExternalUniformBuffer::__anonba985da40702::__anonba985da40a02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 778 · function

```
FRDGBuilder::ConvertToExternalUniformBuffer::__anonba985da40702::__anonba985da40a02(FRDGView* View)
```

Лямбда AST · строки 778–783

```
777 Захват лямбды — [this]
779 Если (!View->ResourceRHI)
781   Вызывает InitViewRHI(RHICmdList, View)
```

<a id="sym-1520382"></a>

## RDG_TEXTURE_ACCESS_ARRAY

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 894 · function

```
FAccessModePassParameters, RDG_TEXTURE_ACCESS_ARRAY(Textures)
```

Границы Ctags · строки 894–929

```
900 Если (!bSupportsAsyncCompute)
902   Записывает в Pipelines значение ERHIPipeline::Graphics
905 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateUseExternalAccessMode(Resource, ReadOnlyAccess, Pipelines))
907 Объявляет — auto& AccessModeState = Resource->AccessModeState;
911 Если (AccessModeState.Mode == FRDGViewableResource::EAccessMode::External || AccessModeState.bLocked)
913   Завершает вызов без значения
919 Если (AccessModeState.bQueued)
921   Вызывает FlushAccessModeQueue()
924 Вызывает check(!AccessModeState.bQueued)
925 Вызывает AccessModeQueue.Emplace(Resource)
926 Записывает в AccessModeState.bQueued значение 1
928 Вызывает Resource->SetExternalAccessMode(ReadOnlyAccess, Pipelines)
```

<a id="sym-1520383"></a>

## FRDGBuilder::UseInternalAccessMode

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 931 · function

```
void FRDGBuilder::UseInternalAccessMode(FRDGViewableResource * Resource)
```

AST · строки 931–958

```
933 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateUseInternalAccessMode(Resource))
935 Объявляет — auto& AccessModeState = Resource->AccessModeState;
938 Если (AccessModeState.Mode == FRDGViewableResource::EAccessMode::Internal || AccessModeState.bLocked)
940   Завершает вызов без значения
944 Если (AccessModeState.bQueued)
946   Объявляет — int32 Index = AccessModeQueue.IndexOfByKey(Resource);
947   Вызывает check(Index < AccessModeQueue.Num())
948   Вызывает AccessModeQueue.RemoveAtSwap(Index, EAllowShrinking::No)
949   Записывает в AccessModeState.bQueued значение 0
951 Иначе
953   Вызывает AccessModeQueue.Emplace(Resource)
954   Записывает в AccessModeState.bQueued значение 1
957 Записывает в AccessModeState.Mode значение FRDGViewableResource::EAccessMode::Internal
```

<a id="sym-1520384"></a>

## FRDGBuilder::FlushAccessModeQueue

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 960 · function

```
void FRDGBuilder::FlushAccessModeQueue()
```

AST · строки 960–1077

```
962 Если (AccessModeQueue.IsEmpty() || !AuxiliaryPasses.IsFlushAccessModeQueueAllowed())
964   Завершает вызов без значения
968 Вызывает RDG_RECURSION_COUNTER_SCOPE(AuxiliaryPasses.Dump)
969 Вызывает RDG_RECURSION_COUNTER_SCOPE(AuxiliaryPasses.FlushAccessModeQueue)
971 Объявляет — FAccessModePassParameters* ParametersByPipeline[] = { AllocParameters<FAccessModePassParameters>(), AllocParameters<FAccessModePassParameters>() };
977 Объявляет — const ERHIAccess AccessMaskByPipeline[] = { ERHIAccess::ReadOnlyExclusiveMask, ERHIAccess::ReadOnlyExclusiveComputeMask };
983 Объявляет — ERHIPipeline ParameterPipelines = ERHIPipeline::None;
985 Объявляет — TArray<FRDGPass::FExternalAccessOp, FRDGArrayAllocator> Ops;
986 Вызывает Ops.Reserve(AsyncSetupQueue.bEnabled ? AccessModeQueue.Num() : 0)
988 Перебор — for (FRDGViewableResource* Resource : AccessModeQueue)
990   Объявляет — const auto& AccessModeState = Resource->AccessModeState;
991   Записывает в Resource->AccessModeState.bQueued значение false
993   Если (AsyncSetupQueue.bEnabled)
995     Вызывает Ops.Emplace(Resource, AccessModeState.Mode)
997   Иначе
999     Записывает в Resource->AccessModeState.ActiveMode значение Resource->AccessModeState.Mode
1002   Обновляет ParameterPipelines операцией |= с AccessModeState.Pipelines
1004   Если (AccessModeState.Mode == FRDGViewableResource::EAccessMode::External)
1006     Вызывает ExternalAccessResources.Emplace(Resource)
1008   Иначе
1010     Вызывает ExternalAccessResources.Remove(Resource)
1013   Цикл — for (uint32 PipelineIndex = 0; PipelineIndex < GetRHIPipelineCount(); ++PipelineIndex)
1015     Объявляет — const ERHIPipeline Pipeline = static_cast<ERHIPipeline>(1 << PipelineIndex);
1017     Если (EnumHasAnyFlags(AccessModeState.Pipelines, Pipeline))
1019       Объявляет — const ERHIAccess Access = AccessModeState.Access & AccessMaskByPipeline[PipelineIndex];
1020       Вызывает check(Access != ERHIAccess::None)
1022       Выбор ветви — switch (Resource->Type)
1024         Ветка ERDGViewableResourceType::Texture
1025           Вызывает ParametersByPipeline[PipelineIndex]->Textures.Emplace(GetAsTexture(Resource), Access)
1026           Выходит из ближайшего цикла или switch — break;
1027         Ветка ERDGViewableResourceType::Buffer
1028           Вызывает ParametersByPipeline[PipelineIndex]->Buffers.Emplace(GetAsBuffer(Resource), Access)
1029           Выходит из ближайшего цикла или switch — break;
1035 Если (EnumHasAnyFlags(ParameterPipelines, ERHIPipeline::Graphics))
1037   Объявляет — auto ExecuteLambda = [](FRDGAsyncTask, FRHIComputeCommandList&) {};
1038   Операция — using LambdaPassType = TRDGLambdaPass<FAccessModePassParameters, decltype(ExecuteLambda)>;
1040   Объявляет — FAccessModePassParameters* Parameters = ParametersByPipeline[GetRHIPipelineIndex(ERHIPipeline::Graphics)];
1042   Объявляет — FRDGPass* Pass = Passes.Allocate<LambdaPassType>( Allocators.Root, RDG_EVENT_NAME("AccessModePass[Graphics] (Textures: %d, Buffers: %d)", Parameters->Textures.Num(), Parameters->Buffers.Num()), FAccessModePassParameters::FTypeInfo::GetStructMetadata(), Parameters, // Use all of the work flags so that any access is valid. ERDGPassFlags::Copy | ERDGPassFlags::Compute | ERDGPassFlags::Raster | ERDGPassFlags::SkipRenderPass | ERDGPassFlags::NeverCull, MoveTemp(ExecuteLambda));
1051   Записывает в Pass->ExternalAccessOps значение MoveTemp(Ops)
1052   Записывает в Pass->bExternalAccessPass значение 1
1053   Вызывает SetupParameterPass(Pass)
1056 Если (EnumHasAnyFlags(ParameterPipelines, ERHIPipeline::AsyncCompute))
1058   Объявляет — auto ExecuteLambda = [](FRDGAsyncTask, FRHIComputeCommandList&) {};
1059   Операция — using LambdaPassType = TRDGLambdaPass<FAccessModePassParameters, decltype(ExecuteLambda)>;
1061   Объявляет — FAccessModePassParameters* Parameters = ParametersByPipeline[GetRHIPipelineIndex(ERHIPipeline::AsyncCompute)];
1063   Объявляет — FRDGPass* Pass = Passes.Allocate<LambdaPassType>( Allocators.Root, RDG_EVENT_NAME("AccessModePass[AsyncCompute] (Textures: %d, Buffers: %d)", Parameters->Textures.Num(), Parameters->Buffers.Num()), FAccessModePassParameters::FTypeInfo::GetStructMetadata(), Parameters, ERDGPassFlags::AsyncCompute | ERDGPassFlags::NeverCull, MoveTemp(ExecuteLambda));
1071   Записывает в Pass->ExternalAccessOps значение MoveTemp(Ops)
1072   Записывает в Pass->bExternalAccessPass значение 1
1073   Вызывает SetupParameterPass(Pass)
1076 Вызывает AccessModeQueue.Reset()
```

<a id="sym-1520385"></a>

## FRDGBuilder::FlushAccessModeQueue::__anonba985da40b02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1037 · function

```
FRDGBuilder::FlushAccessModeQueue::__anonba985da40b02(FRDGAsyncTask, FRHIComputeCommandList&)
```

Лямбда AST · строки 1037–1037

```
1037 Захват лямбды — []
1037 Пустое тело функции.
```

<a id="sym-1520386"></a>

## FRDGBuilder::FlushAccessModeQueue::__anonba985da40c02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1058 · function

```
FRDGBuilder::FlushAccessModeQueue::__anonba985da40c02(FRDGAsyncTask, FRHIComputeCommandList&)
```

Лямбда AST · строки 1058–1058

```
1058 Захват лямбды — []
1058 Пустое тело функции.
```

<a id="sym-1520387"></a>

## FRDGBuilder::RegisterExternalTexture

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1081 · function

```
FRDGTextureRef FRDGBuilder::RegisterExternalTexture(const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,ERDGTextureFlags Flags)
```

AST · строки 1081–1095

```
1085 Ветка препроцессора — #if RDG_ENABLE_DEBUG
1086   Вызывает checkf(ExternalPooledTexture.IsValid(), TEXT("Attempted to register NULL external texture."))
1089 Объявляет — const TCHAR* Name = ExternalPooledTexture->GetDesc().DebugName;
1090 Если (!Name)
1092   Записывает в Name значение TEXT("External")
1094 Возвращает RegisterExternalTexture(ExternalPooledTexture, Name, Flags)
```

<a id="sym-1520388"></a>

## FRDGBuilder::RegisterExternalTexture

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1097 · function

```
FRDGTexture * FRDGBuilder::RegisterExternalTexture(const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,const TCHAR * Name,ERDGTextureFlags Flags)
```

AST · строки 1097–1120

```
1102 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateRegisterExternalTexture(ExternalPooledTexture, Name, Flags))
1103 Объявляет — FRHITexture* ExternalTextureRHI = ExternalPooledTexture->GetRHI();
1104 Вызывает IF_RDG_ENABLE_DEBUG(checkf(ExternalTextureRHI, TEXT("Attempted to register texture %s, but its RHI texture is null."), Name))
1106 Если (FRDGTexture* FoundTexture = FindExternalTexture(ExternalTextureRHI))
1108   Возвращает FoundTexture
1111 Объявляет — const FRDGTextureDesc Desc = Translate(ExternalPooledTexture->GetDesc());
1112 Объявляет — FRDGTexture* Texture = Textures.Allocate(Allocators.Root, Name, Desc, Flags);
1113 Вызывает SetExternalPooledRenderTargetRHI(Texture, ExternalPooledTexture.GetReference())
1114 Записывает в Texture->bExternal значение true
1115 Вызывает ExternalTextures.FindOrAdd(Texture->GetRHIUnchecked(), Texture)
1117 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateRegisterExternalTexture(Texture))
1118 Вызывает IF_RDG_ENABLE_TRACE(Trace.AddResource(Texture))
1119 Возвращает Texture
```

<a id="sym-1520389"></a>

## FRDGBuilder::RegisterExternalBuffer

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1122 · function

```
FRDGBufferRef FRDGBuilder::RegisterExternalBuffer(const TRefCountPtr<FRDGPooledBuffer> & ExternalPooledBuffer,ERDGBufferFlags Flags)
```

AST · строки 1122–1134

```
1124 Ветка препроцессора — #if RDG_ENABLE_DEBUG
1125   Вызывает checkf(ExternalPooledBuffer.IsValid(), TEXT("Attempted to register NULL external buffer."))
1128 Объявляет — const TCHAR* Name = ExternalPooledBuffer->Name;
1129 Если (!Name)
1131   Записывает в Name значение TEXT("External")
1133 Возвращает RegisterExternalBuffer(ExternalPooledBuffer, Name, Flags)
```

<a id="sym-1520390"></a>

## FRDGBuilder::RegisterExternalBuffer

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1136 · function

```
FRDGBufferRef FRDGBuilder::RegisterExternalBuffer(const TRefCountPtr<FRDGPooledBuffer> & ExternalPooledBuffer,const TCHAR * Name,ERDGBufferFlags Flags)
```

AST · строки 1136–1156

```
1141 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateRegisterExternalBuffer(ExternalPooledBuffer, Name, Flags))
1143 Если (FRDGBuffer* FoundBuffer = FindExternalBuffer(ExternalPooledBuffer))
1145   Возвращает FoundBuffer
1148 Объявляет — FRDGBuffer* Buffer = Buffers.Allocate(Allocators.Root, Name, ExternalPooledBuffer->Desc, Flags);
1149 Вызывает SetExternalPooledBufferRHI(Buffer, ExternalPooledBuffer)
1150 Записывает в Buffer->bExternal значение true
1151 Вызывает ExternalBuffers.FindOrAdd(Buffer->GetRHIUnchecked(), Buffer)
1153 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateRegisterExternalBuffer(Buffer))
1154 Вызывает IF_RDG_ENABLE_TRACE(Trace.AddResource(Buffer))
1155 Возвращает Buffer
```

<a id="sym-1520391"></a>

## FRDGBuilder::AddPassDependency

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1160 · function

```
void FRDGBuilder::AddPassDependency(FRDGPass * Producer,FRDGPass * Consumer)
```

AST · строки 1160–1197

```
1162 Объявляет — auto& Producers = Consumer->Producers;
1164 Если (Producers.Find(Producer) == INDEX_NONE)
1166   Ветка препроцессора — #if RDG_STATS
1167     Операция — GRDGStatPassDependencyCount++
1170   Если (Producer->Pipeline != Consumer->Pipeline)
1172     Объявляет — const auto BinarySearchOrAdd = [](auto& Range, FRDGPassHandle Handle) { const int32 LowerBoundIndex = Algo::LowerBound(Range, Handle); if (LowerBoundIndex < Range.Num()) { if (Range[LowerBoundIndex] == Handle) { return; } } Range.Insert(Handle, LowerBoundIndex); };
1186     Вызывает BinarySearchOrAdd(Producer->CrossPipelineConsumers, Consumer->Handle)
1189     Если (Consumer->CrossPipelineProducer.IsNull() || Producer->Handle > Consumer->CrossPipelineProducer)
1191       Записывает в Consumer->CrossPipelineProducer значение Producer->Handle
1195   Вызывает Producers.Add(Producer)
```

<a id="sym-1520392"></a>

## FRDGBuilder::AddPassDependency::__anonba985da40d02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1173 · function

```
FRDGBuilder::AddPassDependency::__anonba985da40d02(auto& Range, FRDGPassHandle Handle)
```

Лямбда AST · строки 1173–1183

```
1172 Захват лямбды — []
1174 Объявляет — const int32 LowerBoundIndex = Algo::LowerBound(Range, Handle);
1175 Если (LowerBoundIndex < Range.Num())
1177   Если (Range[LowerBoundIndex] == Handle)
1179     Завершает вызов без значения
1182 Вызывает Range.Insert(Handle, LowerBoundIndex)
```

<a id="sym-1520393"></a>

## FRDGBuilder::AddCullingDependency

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1199 · function

```
bool FRDGBuilder::AddCullingDependency(FRDGProducerStatesByPipeline & LastProducers,const FRDGProducerState & NextState,ERHIPipeline NextPipeline)
```

AST · строки 1199–1276

```
1201 Перебор — for (ERHIPipeline LastPipeline : MakeFlagsRange(ERHIPipeline::All))
1203   Объявляет — FRDGProducerState& LastProducer = LastProducers[LastPipeline];
1205   Если (LastProducer.Access != ERHIAccess::Unknown)
1207     Объявляет — FRDGPass* LastProducerPass = LastProducer.Pass;
1209     Если (LastPipeline != NextPipeline)
1212       Объявляет — const ERHIAccess MultiPipelineUAVMask = ERHIAccess::UAVMask & GRHIMultiPipelineMergeableAccessMask;
1215       Если (EnumHasAnyFlags(NextState.Access, MultiPipelineUAVMask) && SkipUAVBarrier(LastProducer.NoUAVBarrierHandle, NextState.NoUAVBarrierHandle))
1217         Записывает в LastProducerPass значение LastProducer.PassIfSkipUAVBarrier
1221     Если (LastProducerPass)
1223       Вызывает AddPassDependency(LastProducerPass, NextState.Pass)
1228 Объявляет — FRDGProducerState& LastProducer = LastProducers[NextPipeline];
1230 Если (IsWritableAccess(NextState.Access))
1233   Если (FRDGPass* PassIfReadAccess = LastProducers[NextPipeline == ERHIPipeline::Graphics ? ERHIPipeline::AsyncCompute : ERHIPipeline::Graphics].PassIfReadAccess)
1235     Вызывает AddPassDependency(PassIfReadAccess, NextState.Pass)
1250   Если (LastProducer.NoUAVBarrierHandle.IsNull())
1252     Если (NextState.NoUAVBarrierHandle.IsNull())
1255       Записывает в LastProducer.PassIfSkipUAVBarrier значение NextState.Pass
1258   Иначе
1258     Если (LastProducer.NoUAVBarrierHandle != NextState.NoUAVBarrierHandle)
1261       Записывает в LastProducer.PassIfSkipUAVBarrier значение LastProducer.Pass
1264   Записывает в LastProducer.Access значение NextState.Access
1265   Записывает в LastProducer.Pass значение NextState.Pass
1266   Записывает в LastProducer.NoUAVBarrierHandle значение NextState.NoUAVBarrierHandle
1267   Записывает в LastProducer.PassIfReadAccess значение nullptr
1268   Возвращает true
1270 Иначе
1272   Записывает в LastProducer.PassIfReadAccess значение NextState.Pass
1275 Возвращает false
```

<a id="sym-1520394"></a>

## FRDGBuilder::AddCullRootTexture

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1278 · function

```
void FRDGBuilder::AddCullRootTexture(FRDGTexture * Texture)
```

AST · строки 1278–1288

```
1280 Вызывает check(Texture->IsCullRoot())
1282 Перебор — for (auto& LastProducer : Texture->LastProducers)
1284   Вызывает AddLastProducersToCullStack(LastProducer)
1287 Вызывает FlushCullStack()
```

<a id="sym-1520395"></a>

## FRDGBuilder::AddCullRootBuffer

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1290 · function

```
void FRDGBuilder::AddCullRootBuffer(FRDGBuffer * Buffer)
```

AST · строки 1290–1297

```
1292 Вызывает check(Buffer->IsCullRoot())
1294 Вызывает AddLastProducersToCullStack(Buffer->LastProducer)
1296 Вызывает FlushCullStack()
```

<a id="sym-1520396"></a>

## FRDGBuilder::AddLastProducersToCullStack

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1299 · function

```
void FRDGBuilder::AddLastProducersToCullStack(const FRDGProducerStatesByPipeline & LastProducers)
```

AST · строки 1299–1308

```
1301 Перебор — for (const FRDGProducerState& LastProducer : LastProducers)
1303   Если (LastProducer.Pass)
1305     Вызывает CullPassStack.Emplace(LastProducer.Pass)
```

<a id="sym-1520397"></a>

## FRDGBuilder::FlushCullStack

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1310 · function

```
void FRDGBuilder::FlushCullStack()
```

AST · строки 1310–1323

```
1312 Цикл с условием — while (CullPassStack.Num())
1314   Объявляет — FRDGPass* Pass = CullPassStack.Pop(EAllowShrinking::No);
1316   Если (Pass->bCulled)
1318     Записывает в Pass->bCulled значение 0
1320     Вызывает CullPassStack.Append(Pass->Producers)
```

<a id="sym-1520398"></a>

## FRDGBuilder::Compile

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1327 · function

```
void FRDGBuilder::Compile()
```

AST с фрагментами · строки 1327–1674

```
1329 Вызывает SCOPE_CYCLE_COUNTER(STAT_RDG_CompileTime)
1330 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE_CONDITIONAL(RDG_Compile, GRDGVerboseCSVStats != 0)
1332 Объявляет — const FRDGPassHandle ProloguePassHandle = GetProloguePassHandle();
1333 Объявляет — const FRDGPassHandle EpiloguePassHandle = GetEpiloguePassHandle();
1335 Объявляет — const uint32 CompilePassCount = Passes.Num();
1337 Вызывает TransitionCreateQueue.Reserve(CompilePassCount)
1339 Объявляет — const bool bCullPasses = GRDGCullPasses > 0;
1341 Если (bCullPasses || AsyncComputePassCount > 0)
1343   Вызывает SCOPED_NAMED_EVENT(PassDependencies, FColor::Emerald)
1345   Если (!AsyncSetupQueue.bEnabled)
1347     Цикл — for (FRDGPassHandle PassHandle = ProloguePassHandle + 1; PassHandle < EpiloguePassHandle; ++PassHandle)
1349       Вызывает SetupPassDependencies(Passes[PassHandle])
1353 Иначе
1353   Если (!AsyncSetupQueue.bEnabled)
1355     Цикл — for (FRDGPassHandle PassHandle = ProloguePassHandle + 1; PassHandle < EpiloguePassHandle; ++PassHandle)
1357       Объявляет — FRDGPass* Pass = Passes[PassHandle];
1361       Перебор — for (auto& PassState : Pass->TextureStates)
1363         Обновляет PassState.Texture->ReferenceCount операцией += с PassState.ReferenceCount
1366       Перебор — for (auto& PassState : Pass->BufferStates)
1368         Обновляет PassState.Buffer->ReferenceCount операцией += с PassState.ReferenceCount
1373 Перебор — for (const FExtractedTexture& ExtractedTexture : ExtractedTextures)
1375   Операция — ExtractedTexture.Texture->ReferenceCount++
1378 Перебор — for (const FExtractedBuffer& ExtractedBuffer : ExtractedBuffers)
1380   Операция — ExtractedBuffer.Buffer->ReferenceCount++
1387 Если (bCullPasses)
1389   Вызывает SCOPED_NAMED_EVENT(PassCulling, FColor::Emerald)
1392   Записывает в EpiloguePass->bCulled значение 0
1393   Записывает в ProloguePass->bCulled значение 0
1395   Вызывает check(CullPassStack.IsEmpty())
1397   Цикл — for (FRDGPassHandle PassHandle = ProloguePassHandle + 1; PassHandle < EpiloguePassHandle; ++PassHandle)
1399     Объявляет — FRDGPass* Pass = Passes[PassHandle];
1401     Если (Pass->bCulled)
1403       Ветка препроцессора — #if RDG_STATS
1404         Операция — GRDGStatPassCullCount++
1409       Перебор — for (auto& PassState : Pass->TextureStates)
1411         Обновляет PassState.Texture->ReferenceCount операцией -= с PassState.ReferenceCount
1414       Перебор — for (auto& PassState : Pass->BufferStates)
1416         Обновляет PassState.Buffer->ReferenceCount операцией -= с PassState.ReferenceCount
1419     Иначе
1421       Вызывает CompilePassOps(Pass)
1427 Если (bSupportsRenderPassMerge && RasterPassCount > 0)
1429   Вызывает SCOPED_NAMED_EVENT(MergeRenderPasses, FColor::Emerald)
1431   Объявляет — TArray<FRDGPassHandle, TInlineAllocator<32, FRDGArrayAllocator>> PassesToMerge;
1432   Объявляет — FRDGPass* PrevPass = nullptr;
1433   Объявляет — const FRenderTargetBindingSlots* PrevRenderTargets = nullptr;
1435   Объявляет — const auto CommitMerge = [&] { if (PassesToMerge.Num()) { const auto SetEpilogueBarrierPass = [&](FRDGPass* Pass, FRDGPassHandle EpilogueBarrierPassHandle) { Pass->EpilogueBarrierPass = EpilogueBarrierPassHandle; Pass->ResourcesToEnd.Reset(); Passes[EpilogueBarrierPassHandle]->ResourcesToEnd.Add(Pass); }; const auto SetPrologueBarrierPass = [&](FRDGPass* Pass, FRDGPassHandle PrologueBarrierPassHandle) { Pass->PrologueBarrierPass = PrologueBarrierPassHandle; Pass->ResourcesToBegin.Reset(); Passes[PrologueBarrierPassHandle]->ResourcesToBegin.Add(Pass); }; const FRDGPassHandle FirstPassHandle = PassesToMerge[0]; const FRDGPassHandle LastPassHandle = PassesToMerge.Last(); Passes[FirstPassHandle]->ResourcesToBegin.Reserve(PassesToMerge.Num()); Passes[LastPassHandle]->ResourcesToEnd.Reserve(PassesToMerge.Num()); // Given an interval of passes to merge into a single render pass: [B, X, X, X, X, E] // // The begin pass (B) and end (E) passes will call {Begin, End}RenderPass, respectively. Also, // begin will handle all prologue barriers for the entire merged interval, and end will handle all // epilogue barriers. This avoids transitioning of resources within the render pass and batches the // transitions more efficiently. This assumes we have filtered out dependencies between passes from // the merge set, which is done during traversal. // (B) First pass in the merge sequence. { FRDGPass* Pass = Passes[FirstPassHandle]; Pass->bSkipRenderPassEnd = 1; SetEpilogueBarrierPass(Pass, LastPassHandle); } // (X) Intermediate passes. for (int32 PassIndex = 1, PassCount = PassesToMerge.Num() - 1; PassIndex < PassCount; ++PassIndex) { const FRDGPassHandle PassHandle = PassesToMerge[PassIndex]; FRDGPass* Pass = Passes[PassHandle]; Pass->bSkipRenderPassBegin = 1; Pass->bSkipRenderPassEnd = 1; SetPrologueBarrierPass(Pass, FirstPassHandle); SetEpilogueBarrierPass(Pass, LastPassHandle); } // (E) Last pass in the merge sequence. { FRDGPass* Pass = Passes[LastPassHandle]; Pass->bSkipRenderPassBegin = 1; SetPrologueBarrierPass(Pass, FirstPassHandle); } #if RDG_STATS GRDGStatRenderPassMergeCount += PassesToMerge.Num(); #endif } PassesToMerge.Reset(); PrevPass = nullptr; PrevRenderTargets = nullptr; };
1500   Цикл — for (FRDGPassHandle PassHandle = ProloguePassHandle + 1; PassHandle < EpiloguePassHandle; ++PassHandle)
1502     Объявляет — FRDGPass* NextPass = Passes[PassHandle];
1504     Если (NextPass->bCulled || NextPass->bEmptyParameters)
1506       Переходит к следующей итерации — continue;
1509     Если (EnumHasAnyFlags(NextPass->Flags, ERDGPassFlags::Raster))
1512       Если (EnumHasAnyFlags(NextPass->Flags, ERDGPassFlags::SkipRenderPass | ERDGPassFlags::NeverMerge))
1514         Вызывает CommitMerge()
1515         Переходит к следующей итерации — continue;
1519       Если (!NextPass->bRenderPassOnlyWrites)
1521         Вызывает CommitMerge()
1522         Переходит к следующей итерации — continue;
1525       Объявляет — const FRenderTargetBindingSlots& RenderTargets = NextPass->GetParameters().GetRenderTargets();
1527       Если (PrevPass)
1529         Вызывает check(PrevRenderTargets)
1531         Если (PrevRenderTargets->CanMergeBefore(RenderTargets) #if WITH_MGPU && PrevPass->GPUMask == NextPass->GPUMask #endif )
1537           Если (!PassesToMerge.Num())
1539             Вызывает PassesToMerge.Add(PrevPass->GetHandle())
1541           Вызывает PassesToMerge.Add(PassHandle)
1543         Иначе
1545           Вызывает CommitMerge()
1549       Записывает в PrevPass значение NextPass
1550       Записывает в PrevRenderTargets значение &RenderTargets
1552     Иначе
1552       Если (!EnumHasAnyFlags(NextPass->Flags, ERDGPassFlags::AsyncCompute))
1555         Вызывает CommitMerge()
1559   Вызывает CommitMerge()
1562 Если (AsyncComputePassCount > 0)
1564   Вызывает SCOPED_NAMED_EVENT(AsyncComputeFences, FColor::Emerald)
1566   Объявляет — const bool bAsyncComputeTransientAliasing = IsAsyncComputeTransientAliasingEnabled();
1573   Объявляет — FRDGPassHandle CurrentGraphicsForkPassHandle;
1574   Объявляет — FRDGPass* AsyncComputePassBeforeFork = nullptr;
1576   Цикл — for (FRDGPassHandle PassHandle = ProloguePassHandle + 1; PassHandle < EpiloguePassHandle; ++PassHandle)
1578     Объявляет — FRDGPass* AsyncComputePass = Passes[PassHandle];
1580     Если (!AsyncComputePass->IsAsyncCompute() || AsyncComputePass->bCulled)
1582       Переходит к следующей итерации — continue;
1585     Объявляет — FRDGPassHandle GraphicsForkPassHandle = FRDGPassHandle::Max(AsyncComputePass->CrossPipelineProducer, FRDGPassHandle::Max(CurrentGraphicsForkPassHandle, ProloguePassHandle));
1586     Объявляет — FRDGPass* GraphicsForkPass = Passes[GraphicsForkPassHandle];
1588     Записывает в AsyncComputePass->GraphicsForkPass значение GraphicsForkPassHandle
1590     Если (!bAsyncComputeTransientAliasing)
1592       Вызывает AsyncComputePass->ResourcesToBegin.Reset()
1593       Вызывает Passes[GraphicsForkPass->PrologueBarrierPass]->ResourcesToBegin.Add(AsyncComputePass)
1596     Если (CurrentGraphicsForkPassHandle != GraphicsForkPassHandle)
1598       Записывает в CurrentGraphicsForkPassHandle значение GraphicsForkPassHandle
1600       Объявляет — FRDGBarrierBatchBegin& EpilogueBarriersToBeginForAsyncCompute = GraphicsForkPass->GetEpilogueBarriersToBeginForAsyncCompute(Allocators.Transition, TransitionCreateQueue);
1604       Объявляет — const bool bSeparateTransitionNeeded = GraphicsForkPass == ProloguePass;
1606       Записывает в GraphicsForkPass->bGraphicsFork значение 1
1607       Вызывает EpilogueBarriersToBeginForAsyncCompute.SetUseCrossPipelineFence(bSeparateTransitionNeeded)
1609       Записывает в AsyncComputePass->bAsyncComputeBegin значение 1
1610       Вызывает AsyncComputePass->GetPrologueBarriersToEnd(Allocators.Transition).AddDependency(&EpilogueBarriersToBeginForAsyncCompute)
1613     Записывает в AsyncComputePassBeforeFork значение AsyncComputePass
1616   Объявляет — FRDGPassHandle CurrentGraphicsJoinPassHandle;
1618   Цикл — for (FRDGPassHandle PassHandle = EpiloguePassHandle - 1; PassHandle > ProloguePassHandle; --PassHandle)
1620     Объявляет — FRDGPass* AsyncComputePass = Passes[PassHandle];
1622     Если (!AsyncComputePass->IsAsyncCompute() || AsyncComputePass->bCulled)
1624       Переходит к следующей итерации — continue;
1627     Объявляет — FRDGPassHandle CrossPipelineConsumer;
1630     Перебор — for (FRDGPassHandle ConsumerHandle : AsyncComputePass->CrossPipelineConsumers)
1632       Объявляет — FRDGPass* Consumer = Passes[ConsumerHandle];
1634       Если (!Consumer->bCulled)
1636         Записывает в CrossPipelineConsumer значение ConsumerHandle
1637         Выходит из ближайшего цикла или switch — break;
1641     Объявляет — FRDGPassHandle GraphicsJoinPassHandle = FRDGPassHandle::Min(CrossPipelineConsumer, FRDGPassHandle::Min(CurrentGraphicsJoinPassHandle, EpiloguePassHandle));
1642     Объявляет — FRDGPass* GraphicsJoinPass = Passes[GraphicsJoinPassHandle];
1644     Записывает в AsyncComputePass->GraphicsJoinPass значение GraphicsJoinPassHandle
1646     Если (!bAsyncComputeTransientAliasing)
1648       Вызывает AsyncComputePass->ResourcesToEnd.Reset()
1649       Вызывает Passes[GraphicsJoinPass->EpilogueBarrierPass]->ResourcesToEnd.Add(AsyncComputePass)
1652     Если (CurrentGraphicsJoinPassHandle != GraphicsJoinPassHandle)
1654       Записывает в CurrentGraphicsJoinPassHandle значение GraphicsJoinPassHandle
1656       Объявляет — FRDGBarrierBatchBegin& EpilogueBarriersToBeginForGraphics = AsyncComputePass->GetEpilogueBarriersToBeginForGraphics(Allocators.Transition, TransitionCreateQueue);
1658       Объявляет — const bool bSeparateTransitionNeeded = false;
1660       Записывает в AsyncComputePass->bAsyncComputeEnd значение 1
1661       Вызывает EpilogueBarriersToBeginForGraphics.SetUseCrossPipelineFence(bSeparateTransitionNeeded)
1663       Записывает в GraphicsJoinPass->bGraphicsJoin значение 1
1664       Вызывает GraphicsJoinPass->GetPrologueBarriersToEnd(Allocators.Transition).AddDependency(&EpilogueBarriersToBeginForGraphics)
1669 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1672   Вызывает RHICmdList.AttachBreadcrumbSubTree(GetBreadcrumbAllocator(), LocalBreadcrumbList)
```

<a id="sym-1520399"></a>

## FRDGBuilder::Compile::__anonba985da40e02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1436 · function

```
FRDGBuilder::Compile::__anonba985da40e02
```

Лямбда AST · строки 1436–1498

```
1435 Захват лямбды — [&]
1437 Если (PassesToMerge.Num())
1439   Объявляет — const auto SetEpilogueBarrierPass = [&](FRDGPass* Pass, FRDGPassHandle EpilogueBarrierPassHandle) { Pass->EpilogueBarrierPass = EpilogueBarrierPassHandle; Pass->ResourcesToEnd.Reset(); Passes[EpilogueBarrierPassHandle]->ResourcesToEnd.Add(Pass); };
1446   Объявляет — const auto SetPrologueBarrierPass = [&](FRDGPass* Pass, FRDGPassHandle PrologueBarrierPassHandle) { Pass->PrologueBarrierPass = PrologueBarrierPassHandle; Pass->ResourcesToBegin.Reset(); Passes[PrologueBarrierPassHandle]->ResourcesToBegin.Add(Pass); };
1453   Объявляет — const FRDGPassHandle FirstPassHandle = PassesToMerge[0];
1454   Объявляет — const FRDGPassHandle LastPassHandle = PassesToMerge.Last();
1455   Вызывает Passes[FirstPassHandle]->ResourcesToBegin.Reserve(PassesToMerge.Num())
1456   Вызывает Passes[LastPassHandle]->ResourcesToEnd.Reserve(PassesToMerge.Num())
1468   Объявляет — FRDGPass* Pass = Passes[FirstPassHandle];
1469   Записывает в Pass->bSkipRenderPassEnd значение 1
1470   Вызывает SetEpilogueBarrierPass(Pass, LastPassHandle)
1474   Цикл — for (int32 PassIndex = 1, PassCount = PassesToMerge.Num() - 1; PassIndex < PassCount; ++PassIndex)
1476     Объявляет — const FRDGPassHandle PassHandle = PassesToMerge[PassIndex];
1477     Объявляет — FRDGPass* Pass = Passes[PassHandle];
1478     Записывает в Pass->bSkipRenderPassBegin значение 1
1479     Записывает в Pass->bSkipRenderPassEnd значение 1
1480     Вызывает SetPrologueBarrierPass(Pass, FirstPassHandle)
1481     Вызывает SetEpilogueBarrierPass(Pass, LastPassHandle)
1486   Объявляет — FRDGPass* Pass = Passes[LastPassHandle];
1487   Записывает в Pass->bSkipRenderPassBegin значение 1
1488   Вызывает SetPrologueBarrierPass(Pass, FirstPassHandle)
1491   Ветка препроцессора — #if RDG_STATS
1492     Обновляет GRDGStatRenderPassMergeCount операцией += с PassesToMerge.Num()
1495 Вызывает PassesToMerge.Reset()
1496 Записывает в PrevPass значение nullptr
1497 Записывает в PrevRenderTargets значение nullptr
```

<a id="sym-1520400"></a>

## FRDGBuilder::Compile::__anonba985da40e02::__anonba985da40f02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1440 · function

```
FRDGBuilder::Compile::__anonba985da40e02::__anonba985da40f02(FRDGPass* Pass, FRDGPassHandle EpilogueBarrierPassHandle)
```

Лямбда AST · строки 1440–1444

```
1439 Захват лямбды — [&]
1441 Записывает в Pass->EpilogueBarrierPass значение EpilogueBarrierPassHandle
1442 Вызывает Pass->ResourcesToEnd.Reset()
1443 Вызывает Passes[EpilogueBarrierPassHandle]->ResourcesToEnd.Add(Pass)
```

<a id="sym-1520401"></a>

## FRDGBuilder::Compile::__anonba985da40e02::__anonba985da41002

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1447 · function

```
FRDGBuilder::Compile::__anonba985da40e02::__anonba985da41002(FRDGPass* Pass, FRDGPassHandle PrologueBarrierPassHandle)
```

Лямбда AST · строки 1447–1451

```
1446 Захват лямбды — [&]
1448 Записывает в Pass->PrologueBarrierPass значение PrologueBarrierPassHandle
1449 Вызывает Pass->ResourcesToBegin.Reset()
1450 Вызывает Passes[PrologueBarrierPassHandle]->ResourcesToBegin.Add(Pass)
```

<a id="sym-1520402"></a>

## FRDGBuilder::LaunchAsyncSetupQueueTask

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1678 · function

```
void FRDGBuilder::LaunchAsyncSetupQueueTask()
```

AST · строки 1678–1690

```
1680 Вызывает check(!bCompiling)
1682 Если (AsyncSetupQueue.LastTask.IsCompleted())
1684   Записывает в AsyncSetupQueue.LastTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this]() mutable { ProcessAsyncSetupQueue(); }, AsyncSetupQueue.LastTask, UE::Tasks::ETaskPriority::High)
```

<a id="sym-1520403"></a>

## FRDGBuilder::LaunchAsyncSetupQueueTask::__anonba985da41102

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1685 · function

```
FRDGBuilder::LaunchAsyncSetupQueueTask::__anonba985da41102()
```

Лямбда AST · строки 1685–1688

```
1684 Захват лямбды — [this]
1686 Вызывает ProcessAsyncSetupQueue()
```

<a id="sym-1520404"></a>

## FRDGBuilder::ProcessAsyncSetupQueue

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1692 · function

```
void FRDGBuilder::ProcessAsyncSetupQueue()
```

AST с фрагментами · строки 1692–1731

```
1694 Вызывает SCOPED_NAMED_EVENT_TCHAR("FRDGBuilder::ProcessAsyncSetupQueue", FColor::Magenta)
1695 Объявляет — FRDGAllocatorScope AllocatorScope(Allocators.Task);
1697 Цикл с условием — while (true)
1699   Вызывает AsyncSetupQueue.Mutex.Lock()
1700   Объявляет — TArray<FAsyncSetupOp, FRDGArrayAllocator> PoppedOps = MoveTemp(AsyncSetupQueue.Ops);
1701   Вызывает AsyncSetupQueue.Mutex.Unlock()
1703   Если (PoppedOps.IsEmpty())
1705     Выходит из ближайшего цикла или switch — break;
1708   Перебор — for (FAsyncSetupOp Op : PoppedOps)
1710     Выбор ветви — switch (Op.GetType())
1712       Ветка FAsyncSetupOp::EType::SetupPassResources
1713         Вызывает SetupPassResources(Op.Pass)
1714         Выходит из ближайшего цикла или switch — break;
1716       Ветка FAsyncSetupOp::EType::CullRootBuffer
1717         Вызывает AddCullRootBuffer(Op.Buffer)
1718         Выходит из ближайшего цикла или switch — break;
1720       Ветка FAsyncSetupOp::EType::CullRootTexture
1721         Вызывает AddCullRootTexture(Op.Texture)
1722         Выходит из ближайшего цикла или switch — break;
1724       Ветка FAsyncSetupOp::EType::ReservedBufferCommit
1725         Вызывает ensureMsgf(!Op.Buffer->AccessModeState.IsExternalAccess(), TEXT("Buffer %s has a pending reserved commit of %" UINT64_FMT " bytes but is marked for external access! The commit will be ignored!"), Op.Buffer->Name, Op.Payload)
1726         Записывает в Op.Buffer->PendingCommitSize значение Op.Payload
1727         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520405"></a>

## FRDGBuilder::FlushSetupQueue

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1733 · function

```
void FRDGBuilder::FlushSetupQueue()
```

AST · строки 1733–1739

```
1735 Если (AsyncSetupQueue.bEnabled)
1737   Вызывает LaunchAsyncSetupQueueTask()
```

<a id="sym-1520406"></a>

## FRDGBuilder::WaitForParallelSetupTasks

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1743 · function

```
void FRDGBuilder::WaitForParallelSetupTasks(ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 1743–1762

```
1745 Объявляет — const auto WaitForTasksLambda = [this] (ERDGSetupTaskWaitPoint WaitPoint) { if (auto& Tasks = ParallelSetup.Tasks[(int32)WaitPoint]; !Tasks.IsEmpty()) { UE::Tasks::Wait(Tasks); Tasks.Reset(); } };
1754 Выбор ветви — switch (WaitPoint)
1756   Ветка ERDGSetupTaskWaitPoint::Execute
1757     Вызывает WaitForTasksLambda(ERDGSetupTaskWaitPoint::Execute)
1758     Операция — [[fallthrough]];
1759   Ветка ERDGSetupTaskWaitPoint::Compile
1760     Вызывает WaitForTasksLambda(ERDGSetupTaskWaitPoint::Compile)
```

<a id="sym-1520407"></a>

## FRDGBuilder::WaitForParallelSetupTasks::__anonba985da41202

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1746 · function

```
FRDGBuilder::WaitForParallelSetupTasks::__anonba985da41202(ERDGSetupTaskWaitPoint WaitPoint)
```

Лямбда AST · строки 1746–1752

```
1745 Захват лямбды — [this]
1747 Если (auto& Tasks = ParallelSetup.Tasks[(int32)WaitPoint]; !Tasks.IsEmpty())
1749   Вызывает UE::Tasks::Wait(Tasks)
1750   Вызывает Tasks.Reset()
```

<a id="sym-1520408"></a>

## FRDGBuilder::Execute

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1766 · function

```
void FRDGBuilder::Execute()
```

AST · строки 1766–2234

```
1768 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RDG)
1769 Вызывает RHI_BREADCRUMB_EVENT_F(RHICmdList, "RenderGraphExecute", "RenderGraphExecute - %s", BuilderName)
1771 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1772   Вызывает check(LocalCurrentBreadcrumb == FRHIBreadcrumbNode::Sentinel)
1773   Записывает в LocalCurrentBreadcrumb значение RHICmdList.GetCurrentBreadcrumbRef()
1775   Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
1776     Объявляет — FScopedAdditionalCrashContextProvider CrashContext([&RHICmdList = RHICmdList](FCrashContextExtendedWriter& Writer) { if (FRHIBreadcrumbNode* CurrentBreadcrumb = RHICmdList.GetCurrentBreadcrumbRef()) { CurrentBreadcrumb->WriteCrashData(Writer, TEXT("RDGExecute_RenderThread")); } });
1788 Вызывает GRDGTransientResourceAllocator.ReleasePendingDeallocations()
1790 Вызывает FlushAccessModeQueue()
1793 Записывает в EpiloguePass значение SetupEmptyPass(Passes.Allocate<FRDGSentinelPass>(Allocators.Root, RDG_EVENT_NAME("Graph Epilogue")))
1795 Объявляет — const FRDGPassHandle ProloguePassHandle = GetProloguePassHandle();
1796 Объявляет — const FRDGPassHandle EpiloguePassHandle = GetEpiloguePassHandle();
1798 Объявляет — UE::Tasks::FTask CollectPassBarriersTask;
1799 Объявляет — UE::Tasks::FTask CreateViewsTask;
1801 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExecuteBegin())
1802 Вызывает IF_RDG_ENABLE_DEBUG(GRDGAllowRHIAccess.store(true, std::memory_order_relaxed))
1804 Объявляет — FCollectResourceContext CollectResourceContext;
1806 Записывает в bCompiling значение true
1808 Если (!IsImmediateMode())
1810   Вызывает BeginFlushResourcesRHI()
1811   Вызывает WaitForParallelSetupTasks(ERDGSetupTaskWaitPoint::Compile)
1812   Вызывает AsyncSetupQueue.LastTask.Wait()
1813   Записывает в AsyncSetupQueue.LastTask значение {}
1814   Вызывает ProcessAsyncSetupQueue()
1816   Объявляет — const int32 ParallelCompileResourceThreshold = 32;
1817   Объявляет — const int32 NumBuffers = Buffers.Num();
1818   Объявляет — const int32 NumTextures = Textures.Num();
1819   Объявляет — const int32 NumExternalBuffers = ExternalBuffers.Num();
1820   Объявляет — const int32 NumExternalTextures = ExternalTextures.Num();
1821   Объявляет — const int32 NumTransientBuffers = bSupportsTransientBuffers ? (NumBuffers - NumExternalBuffers) : 0;
1822   Объявляет — const int32 NumTransientTextures = bSupportsTransientTextures ? (NumTextures - NumExternalTextures) : 0;
1823   Объявляет — const int32 NumPooledTextures = NumTextures - NumTransientTextures;
1824   Объявляет — const int32 NumPooledBuffers = NumBuffers - NumTransientBuffers;
1825   Объявляет — const int32 NumUniformBuffers = UniformBuffers.Num();
1829   Вызывает CollectResourceContext.TransientResources.Reserve(NumTransientBuffers + NumTransientTextures)
1830   Вызывает CollectResourceContext.PooledTextures.Reserve(bSupportsTransientTextures ? NumExternalTextures : NumTextures)
1831   Вызывает CollectResourceContext.PooledBuffers.Reserve(bSupportsTransientBuffers ? NumExternalBuffers : NumBuffers)
1832   Вызывает CollectResourceContext.UniformBuffers.Reserve(UniformBuffers.Num())
1833   Вызывает CollectResourceContext.Views.Reserve(Views.Num())
1834   Вызывает CollectResourceContext.UniformBufferMap.Init(true, UniformBuffers.Num())
1835   Вызывает CollectResourceContext.ViewMap.Init(true, Views.Num())
1837   Вызывает PooledBufferOwnershipMap.Reserve(NumPooledBuffers)
1838   Вызывает PooledTextureOwnershipMap.Reserve(NumPooledTextures)
1839   Вызывает ActivePooledTextures.Reserve(NumPooledTextures)
1840   Вызывает ActivePooledBuffers.Reserve(NumPooledBuffers)
1841   Вызывает EpilogueResourceAccesses.Reserve(NumTextures + NumBuffers)
1843   Записывает в ProloguePass->NumTransitionsToReserve значение NumPooledBuffers + NumPooledTextures
1846   Объявляет — const UE::Tasks::ETaskPriority TaskPriority = UE::Tasks::ETaskPriority::High;
1848   Объявляет — const bool bParallelCompileBuffers = NumBuffers > ParallelCompileResourceThreshold;
1849   Объявляет — const bool bParallelCompileTextures = NumTextures > ParallelCompileResourceThreshold;
1850   Объявляет — const bool bParallelCompileResources = bParallelCompileBuffers || bParallelCompileTextures;
1852   Объявляет — UE::Tasks::FTask BufferNumElementsCallbacksTask = AddSetupTask([this] { FinalizeDescs(); }, TaskPriority, bParallelCompileBuffers && !NumElementsCallbackBuffers.IsEmpty());
1858   Объявляет — UE::Tasks::FTask PrepareCollectResourcesTask = AddSetupTask([this] { SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::PrepareCollectResources", FColor::Magenta); Buffers.Enumerate([&] (FRDGBuffer* Buffer) { Buffer->LastPasses = {}; if (Buffer->ResourceRHI || Buffer->bQueuedForUpload) { Buffer->bCollectForAllocate = false; } if (Buffer->TransientBuffer || (!Buffer->ResourceRHI && IsTransient(Buffer))) { Buffer->bTransient = true; } }); Textures.Enumerate([&] (FRDGTexture* Texture) { Texture->LastPasses = {}; if (Texture->ResourceRHI) { Texture->bCollectForAllocate = false; } if (Texture->TransientTexture || (!Texture->ResourceRHI && IsTransient(Texture))) { Texture->bTransient = true; } }); }, TaskPriority, bParallelCompileResources);
1894   Объявляет — UE::Tasks::FTaskEvent AllocateUploadBuffersTask{ UE_SOURCE_LOCATION };
1896   Объявляет — UE::Tasks::FTask SubmitBufferUploadsTask = AddCommandListSetupTask([this, AllocateUploadBuffersTask] (FRHICommandList& RHICmdListTask) mutable { SubmitBufferUploads(RHICmdListTask, &AllocateUploadBuffersTask); }, BufferNumElementsCallbacksTask, TaskPriority, !UploadedBuffers.IsEmpty());
1902   Вызывает Compile()
1904   Записывает в CollectPassBarriersTask значение AddSetupTask([this] { CompilePassBarriers(); CollectPassBarriers(); }, TaskPriority, bParallelCompileResources)
1911   Если (ParallelExecute.IsEnabled())
1913     Вызывает AddSetupTask([this, QueryBatchData = RHICmdList.GetQueryBatchData(RQT_AbsoluteTime)] { SetupParallelExecute(QueryBatchData); }, TaskPriority)
1920   Объявляет — UE::Tasks::FTask AllocatePooledBuffersTask;
1921   Объявляет — UE::Tasks::FTask AllocatePooledTexturesTask;
1924   Вызывает SCOPE_CYCLE_COUNTER(STAT_RDG_CollectResourcesTime)
1925   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RDG_CollectResources)
1926   Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::CollectResources", FColor::Magenta)
1928   Вызывает PrepareCollectResourcesTask.Wait()
1930   Вызывает EnumerateExtendedLifetimeResources(Textures, [](FRDGTexture* Texture) { ++Texture->ReferenceCount; })
1935   Вызывает EnumerateExtendedLifetimeResources(Buffers, [](FRDGBuffer* Buffer) { ++Buffer->ReferenceCount; })
1942   Перебор — for (const auto& Pair : ExternalTextures)
1944     Объявляет — FRDGTexture* Texture = Pair.Value;
1946     Если (Texture->IsCulled())
1948       Вызывает CollectDeallocateTexture(CollectResourceContext, ERHIPipeline::Graphics, ProloguePassHandle, Texture, 0)
1952   Перебор — for (const auto& Pair : ExternalBuffers)
1954     Объявляет — FRDGBuffer* Buffer = Pair.Value;
1956     Если (Buffer->IsCulled())
1958       Вызывает CollectDeallocateBuffer(CollectResourceContext, ERHIPipeline::Graphics, ProloguePassHandle, Buffer, 0)
1962   Цикл — for (FRDGPassHandle PassHandle = ProloguePassHandle; PassHandle <= EpiloguePassHandle; ++PassHandle)
1964     Объявляет — FRDGPass* Pass = Passes[PassHandle];
1966     Если (!Pass->bCulled)
1968       Вызывает CollectAllocations(CollectResourceContext, Pass)
1969       Вызывает CollectDeallocations(CollectResourceContext, Pass)
1973   Вызывает EnumerateExtendedLifetimeResources(Textures, [&](FRDGTextureRef Texture) { CollectDeallocateTexture(CollectResourceContext, ERHIPipeline::Graphics, EpiloguePassHandle, Texture, 1); })
1978   Вызывает EnumerateExtendedLifetimeResources(Buffers, [&](FRDGBufferRef Buffer) { CollectDeallocateBuffer(CollectResourceContext, ERHIPipeline::Graphics, EpiloguePassHandle, Buffer, 1); })
1983   Вызывает BufferNumElementsCallbacksTask.Wait()
1985   Записывает в AllocatePooledBuffersTask значение AddCommandListSetupTask([this, PooledBuffers = MoveTemp(CollectResourceContext.PooledBuffers)] (FRHICommandListBase& RHICmdListTask) { AllocatePooledBuffers(RHICmdListTask, PooledBuffers); }, AllocateUploadBuffersTask, TaskPriority, bParallelCompileBuffers)
1991   Записывает в AllocatePooledTexturesTask значение AddCommandListSetupTask([this, PooledTextures = MoveTemp(CollectResourceContext.PooledTextures)] (FRHICommandListBase& RHICmdListTask) { AllocatePooledTextures(RHICmdListTask, PooledTextures); }, TaskPriority, bParallelCompileTextures)
1997   Вызывает AllocateTransientResources(MoveTemp(CollectResourceContext.TransientResources))
1999   Вызывает AddSetupTask([this] { FinalizeResources(); }, MakeArrayView<UE::Tasks::FTask>({ CollectPassBarriersTask, AllocatePooledBuffersTask, AllocatePooledTexturesTask }), TaskPriority, bParallelCompileResources)
2005   Записывает в CreateViewsTask значение AddCommandListSetupTask([this, InViews = MoveTemp(CollectResourceContext.Views)] (FRHICommandListBase& RHICmdListTask) { CreateViews(RHICmdListTask, InViews); }, MakeArrayView<UE::Tasks::FTask>({ AllocatePooledBuffersTask, AllocatePooledTexturesTask, SubmitBufferUploadsTask}), TaskPriority, bParallelCompileResources)
2011   Если (TransientResourceAllocator)
2013     Ветка препроцессора — #if RDG_ENABLE_TRACE
2014       Вызывает TransientResourceAllocator->Flush(RHICmdList, Trace.IsEnabled() ? &Trace.TransientAllocationStats : nullptr)
2015       Ветка препроцессора — #else
2016         Вызывает TransientResourceAllocator->Flush(RHICmdList)
2021   Вызывает AddSetupTask([this, InUniformBuffers = MoveTemp(CollectResourceContext.UniformBuffers)] { CreateUniformBuffers(InUniformBuffers); }, CreateViewsTask, TaskPriority, NumUniformBuffers >= ParallelCompileResourceThreshold)
2027   Вызывает AllocatePooledBuffersTask.Wait()
2028   Вызывает AllocatePooledTexturesTask.Wait()
2030 Иначе
2032   Вызывает SubmitBufferUploads(RHICmdList)
2033   Вызывает FinalizeResources()
2036 Вызывает EndFlushResourcesRHI()
2037 Вызывает WaitForParallelSetupTasks(ERDGSetupTaskWaitPoint::Execute)
2039 Вызывает IF_RDG_ENABLE_DEBUG(GRDGAllowRHIAccess.store(ParallelExecute.IsEnabled(), std::memory_order_relaxed))
2040 Вызывает IF_RDG_ENABLE_TRACE(Trace.OutputGraphBegin())
2042 Записывает в bCompiling значение false
2044 Объявляет — ERHIPipeline OriginalPipeline = RHICmdList.GetPipeline();
2045 Если (!IsImmediateMode())
2047   Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::ExecutePasses", FColor::Magenta)
2048   Вызывает SCOPE_CYCLE_COUNTER(STAT_RDG_ExecuteTime)
2049   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RDG_Execute)
2051   Если (ParallelExecute.IsEnabled())
2054     Если (!DispatchPasses.IsEmpty())
2056       Вызывает ParallelExecute.TasksAwait->AddPrerequisites(UE::Tasks::Launch(UE_SOURCE_LOCATION, [this] { FTaskTagScope TagScope(ETaskTag::EParallelRenderingThread); SetupDispatchPassExecute(); }, UE::Tasks::ETaskPriority::High))
2065     Вызывает ParallelExecute.TasksAwait->AddPrerequisites(UE::Tasks::Launch(UE_SOURCE_LOCATION, [this] { ParallelExecute.DispatchTaskEventAwait->Trigger(); if (ParallelExecute.DispatchTaskEventAsync) { ParallelExecute.DispatchTaskEventAsync->Trigger(); UE::Tasks::FTaskEvent Event(UE_SOURCE_LOCATION); Event.AddPrerequisites(MakeArrayView<UE::Tasks::FTask>({ *ParallelExecute.TasksAsync, FParallelExecute::LastAsyncExecuteTask })); Event.Trigger(); FParallelExecute::LastAsyncExecuteTask = Event; } }))
2081   Иначе
2083     Вызывает SetupDispatchPassExecute()
2086   Объявляет — FRDGPass* PrevSerialPass = nullptr;
2087   Объявляет — TArray<FRHICommandListImmediate::FQueuedCommandList, FRDGArrayAllocator> QueuedCmdLists;
2089   Объявляет — auto FlushParallel = [&]() { if (QueuedCmdLists.Num()) { RHICmdList.QueueAsyncCommandListSubmit(QueuedCmdLists); QueuedCmdLists.Reset(); } };
2098   Если (bInitialAsyncComputeFence)
2101     Вызывает RHICmdList.Transition({}, ERHIPipeline::AsyncCompute, ERHIPipeline::Graphics)
2104   Цикл — for (FRDGPassHandle PassHandle = ProloguePassHandle; PassHandle <= EpiloguePassHandle; ++PassHandle)
2106     Объявляет — FRDGPass* Pass = Passes[PassHandle];
2108     Если (Pass->bCulled)
2110       Переходит к следующей итерации — continue;
2113     Если (Pass->bParallelExecute)
2115       Если (PrevSerialPass)
2117         Вызывает PopPreScopes(RHICmdList, PrevSerialPass)
2118         Записывает в PrevSerialPass значение nullptr
2121       Объявляет — bool bDispatchAfterExecute = false;
2123       Если (Pass->bDispatchPass)
2125         Объявляет — FRDGDispatchPass* DispatchPass = static_cast<FRDGDispatchPass*>(Pass);
2126         Вызывает DispatchPass->CommandListsEvent.Wait()
2127         Вызывает QueuedCmdLists.Append(MoveTemp(DispatchPass->CommandLists))
2129         Записывает в bDispatchAfterExecute значение Pass->bDispatchAfterExecute
2131       Иначе
2131         Если (Pass->bParallelExecuteBegin)
2133           Объявляет — FParallelPassSet& ParallelPassSet = ParallelExecute.ParallelPassSets[Pass->ParallelPassSetIndex];
2134           Вызывает check(ParallelPassSet.CmdList != nullptr)
2135           Вызывает QueuedCmdLists.Add(ParallelPassSet)
2137           Записывает в bDispatchAfterExecute значение ParallelPassSet.bDispatchAfterExecute
2140       Если (bDispatchAfterExecute)
2142         Вызывает FlushParallel()
2143         Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
2144       Операция — ;
2146     Иначе
2148       Если (!PrevSerialPass)
2150         Вызывает FlushParallel()
2151         Вызывает PushPreScopes(RHICmdList, Pass)
2154       Записывает в PrevSerialPass значение Pass
2155       Вызывает ExecuteSerialPass(RHICmdList, Pass)
2157       Если (Pass->bDispatchAfterExecute)
2159         Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
2162       Если (GRDGDebugFlushGPU && !bSupportsAsyncCompute)
2164         Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
2169   Если (PrevSerialPass)
2171     Вызывает PopPreScopes(RHICmdList, PrevSerialPass)
2172     Записывает в PrevSerialPass значение nullptr
2175   Вызывает FlushParallel()
2177 Иначе
2179   Вызывает ExecuteSerialPass(RHICmdList, EpiloguePass)
2182 Вызывает RHICmdList.SwitchPipeline(OriginalPipeline)
2183 Вызывает RHICmdList.SetStaticUniformBuffers({})
2185 Ветка препроцессора — #if WITH_MGPU
2186   Если (bForceCopyCrossGPU)
2188     Вызывает ForceCopyCrossGPU()
2192 Вызывает RHICmdList.SetTrackedAccess(EpilogueResourceAccesses)
2195 Если (ParallelExecute.TasksAwait)
2197   Вызывает ParallelExecute.TasksAwait->Trigger()
2198   Вызывает ParallelExecute.TasksAwait->Wait()
2199   Вызывает ParallelExecute.TasksAwait.Reset()
2202 Перебор — for (const FExtractedTexture& ExtractedTexture : ExtractedTextures)
2204   Вызывает check(ExtractedTexture.Texture->RenderTarget)
2205   Записывает в *ExtractedTexture.PooledTexture значение ExtractedTexture.Texture->RenderTarget
2208 Перебор — for (const FExtractedBuffer& ExtractedBuffer : ExtractedBuffers)
2210   Вызывает check(ExtractedBuffer.Buffer->PooledBuffer)
2211   Записывает в *ExtractedBuffer.PooledBuffer значение ExtractedBuffer.Buffer->PooledBuffer
2214 Перебор — for (TUniqueFunction<void()>& Callback : PostExecuteCallbacks)
2216   Вызывает Callback()
2218 Вызывает PostExecuteCallbacks.Empty()
2220 Вызывает IF_RDG_ENABLE_TRACE(Trace.OutputGraphEnd(*this))
2222 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExecuteEnd())
2223 Вызывает IF_RDG_ENABLE_DEBUG(GRDGAllowRHIAccess.store(false, std::memory_order_relaxed))
2225 Ветка препроцессора — #if RDG_STATS
2226   Обновляет GRDGStatBufferCount операцией += с Buffers.Num()
2227   Обновляет GRDGStatTextureCount операцией += с Textures.Num()
2228   Обновляет GRDGStatViewCount операцией += с Views.Num()
2229   Записывает в GRDGStatMemoryWatermark значение FMath::Max(GRDGStatMemoryWatermark, Allocators.GetByteCount())
2232 Записывает в RasterPassCount значение 0
2233 Записывает в AsyncComputePassCount значение 0
```

<a id="sym-1520409"></a>

## FRDGBuilder::Execute::__anonba985da41302

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1777 · function

```
FRDGBuilder::Execute::__anonba985da41302(FCrashContextExtendedWriter& Writer)
```

Лямбда AST · строки 1777–1782

```
1776 Захват лямбды — [&RHICmdList = RHICmdList]
1778 Если (FRHIBreadcrumbNode* CurrentBreadcrumb = RHICmdList.GetCurrentBreadcrumbRef())
1780   Вызывает CurrentBreadcrumb->WriteCrashData(Writer, TEXT("RDGExecute_RenderThread"))
```

<a id="sym-1520410"></a>

## FRDGBuilder::Execute::__anonba985da41402

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1853 · function

```
FRDGBuilder::Execute::__anonba985da41402
```

Лямбда AST · строки 1853–1856

```
1852 Захват лямбды — [this]
1854 Вызывает FinalizeDescs()
```

<a id="sym-1520411"></a>

## FRDGBuilder::Execute::__anonba985da41502

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1859 · function

```
FRDGBuilder::Execute::__anonba985da41502
```

Лямбда AST · строки 1859–1892

```
1858 Захват лямбды — [this]
1860 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::PrepareCollectResources", FColor::Magenta)
1862 Вызывает Buffers.Enumerate([&] (FRDGBuffer* Buffer) { Buffer->LastPasses = {}; if (Buffer->ResourceRHI || Buffer->bQueuedForUpload) { Buffer->bCollectForAllocate = false; } if (Buffer->TransientBuffer || (!Buffer->ResourceRHI && IsTransient(Buffer))) { Buffer->bTransient = true; } })
1877 Вызывает Textures.Enumerate([&] (FRDGTexture* Texture) { Texture->LastPasses = {}; if (Texture->ResourceRHI) { Texture->bCollectForAllocate = false; } if (Texture->TransientTexture || (!Texture->ResourceRHI && IsTransient(Texture))) { Texture->bTransient = true; } })
```

<a id="sym-1520412"></a>

## FRDGBuilder::Execute::__anonba985da41502::__anonba985da41602

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1863 · function

```
FRDGBuilder::Execute::__anonba985da41502::__anonba985da41602(FRDGBuffer* Buffer)
```

Лямбда AST · строки 1863–1875

```
1862 Захват лямбды — [&]
1864 Записывает в Buffer->LastPasses значение {}
1866 Если (Buffer->ResourceRHI || Buffer->bQueuedForUpload)
1868   Записывает в Buffer->bCollectForAllocate значение false
1871 Если (Buffer->TransientBuffer || (!Buffer->ResourceRHI && IsTransient(Buffer)))
1873   Записывает в Buffer->bTransient значение true
```

<a id="sym-1520413"></a>

## FRDGBuilder::Execute::__anonba985da41502::__anonba985da41702

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1878 · function

```
FRDGBuilder::Execute::__anonba985da41502::__anonba985da41702(FRDGTexture* Texture)
```

Лямбда AST · строки 1878–1890

```
1877 Захват лямбды — [&]
1879 Записывает в Texture->LastPasses значение {}
1881 Если (Texture->ResourceRHI)
1883   Записывает в Texture->bCollectForAllocate значение false
1886 Если (Texture->TransientTexture || (!Texture->ResourceRHI && IsTransient(Texture)))
1888   Записывает в Texture->bTransient значение true
```

<a id="sym-1520414"></a>

## FRDGBuilder::Execute::__anonba985da41802

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1897 · function

```
FRDGBuilder::Execute::__anonba985da41802(FRHICommandList& RHICmdListTask)
```

Лямбда AST · строки 1897–1900

```
1896 Захват лямбды — [this, AllocateUploadBuffersTask]
1898 Вызывает SubmitBufferUploads(RHICmdListTask, &AllocateUploadBuffersTask)
```

<a id="sym-1520415"></a>

## FRDGBuilder::Execute::__anonba985da41902

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1905 · function

```
FRDGBuilder::Execute::__anonba985da41902
```

Лямбда AST · строки 1905–1909

```
1904 Захват лямбды — [this]
1906 Вызывает CompilePassBarriers()
1907 Вызывает CollectPassBarriers()
```

<a id="sym-1520416"></a>

## FRDGBuilder::Execute::__anonba985da41a02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1914 · function

```
FRDGBuilder::Execute::__anonba985da41a02
```

Лямбда AST · строки 1914–1917

```
1913 Захват лямбды — [this, QueryBatchData = RHICmdList.GetQueryBatchData(RQT_AbsoluteTime)]
1915 Вызывает SetupParallelExecute(QueryBatchData)
```

<a id="sym-1520417"></a>

## FRDGBuilder::Execute::__anonba985da41b02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1931 · function

```
FRDGBuilder::Execute::__anonba985da41b02(FRDGTexture* Texture)
```

Лямбда AST · строки 1931–1933

```
1930 Захват лямбды — []
1932 Операция — ++Texture->ReferenceCount
```

<a id="sym-1520418"></a>

## FRDGBuilder::Execute::__anonba985da41c02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1936 · function

```
FRDGBuilder::Execute::__anonba985da41c02(FRDGBuffer* Buffer)
```

Лямбда AST · строки 1936–1938

```
1935 Захват лямбды — []
1937 Операция — ++Buffer->ReferenceCount
```

<a id="sym-1520419"></a>

## FRDGBuilder::Execute::__anonba985da41d02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1974 · function

```
FRDGBuilder::Execute::__anonba985da41d02(FRDGTextureRef Texture)
```

Лямбда AST · строки 1974–1976

```
1973 Захват лямбды — [&]
1975 Вызывает CollectDeallocateTexture(CollectResourceContext, ERHIPipeline::Graphics, EpiloguePassHandle, Texture, 1)
```

<a id="sym-1520420"></a>

## FRDGBuilder::Execute::__anonba985da41e02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1979 · function

```
FRDGBuilder::Execute::__anonba985da41e02(FRDGBufferRef Buffer)
```

Лямбда AST · строки 1979–1981

```
1978 Захват лямбды — [&]
1980 Вызывает CollectDeallocateBuffer(CollectResourceContext, ERHIPipeline::Graphics, EpiloguePassHandle, Buffer, 1)
```

<a id="sym-1520421"></a>

## FRDGBuilder::Execute::__anonba985da41f02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1986 · function

```
FRDGBuilder::Execute::__anonba985da41f02(FRHICommandListBase& RHICmdListTask)
```

Лямбда AST · строки 1986–1989

```
1985 Захват лямбды — [this, PooledBuffers = MoveTemp(CollectResourceContext.PooledBuffers)]
1987 Вызывает AllocatePooledBuffers(RHICmdListTask, PooledBuffers)
```

<a id="sym-1520422"></a>

## FRDGBuilder::Execute::__anonba985da42002

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 1992 · function

```
FRDGBuilder::Execute::__anonba985da42002(FRHICommandListBase& RHICmdListTask)
```

Лямбда AST · строки 1992–1995

```
1991 Захват лямбды — [this, PooledTextures = MoveTemp(CollectResourceContext.PooledTextures)]
1993 Вызывает AllocatePooledTextures(RHICmdListTask, PooledTextures)
```

<a id="sym-1520423"></a>

## FRDGBuilder::Execute::__anonba985da42102

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2000 · function

```
FRDGBuilder::Execute::__anonba985da42102
```

Лямбда AST · строки 2000–2003

```
1999 Захват лямбды — [this]
2001 Вызывает FinalizeResources()
```

<a id="sym-1520424"></a>

## FRDGBuilder::Execute::__anonba985da42202

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2006 · function

```
FRDGBuilder::Execute::__anonba985da42202(FRHICommandListBase& RHICmdListTask)
```

Лямбда AST · строки 2006–2009

```
2005 Захват лямбды — [this, InViews = MoveTemp(CollectResourceContext.Views)]
2007 Вызывает CreateViews(RHICmdListTask, InViews)
```

<a id="sym-1520425"></a>

## FRDGBuilder::Execute::__anonba985da42302

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2022 · function

```
FRDGBuilder::Execute::__anonba985da42302
```

Лямбда AST · строки 2022–2025

```
2021 Захват лямбды — [this, InUniformBuffers = MoveTemp(CollectResourceContext.UniformBuffers)]
2023 Вызывает CreateUniformBuffers(InUniformBuffers)
```

<a id="sym-1520426"></a>

## FRDGBuilder::Execute::__anonba985da42402

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2057 · function

```
FRDGBuilder::Execute::__anonba985da42402
```

Лямбда AST · строки 2057–2061

```
2056 Захват лямбды — [this]
2058 Объявляет — FTaskTagScope TagScope(ETaskTag::EParallelRenderingThread);
2059 Вызывает SetupDispatchPassExecute()
```

<a id="sym-1520427"></a>

## FRDGBuilder::Execute::__anonba985da42502

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2066 · function

```
FRDGBuilder::Execute::__anonba985da42502
```

Лямбда AST · строки 2066–2079

```
2065 Захват лямбды — [this]
2067 Вызывает ParallelExecute.DispatchTaskEventAwait->Trigger()
2069 Если (ParallelExecute.DispatchTaskEventAsync)
2071   Вызывает ParallelExecute.DispatchTaskEventAsync->Trigger()
2073   Объявляет — UE::Tasks::FTaskEvent Event(UE_SOURCE_LOCATION);
2074   Вызывает Event.AddPrerequisites(MakeArrayView<UE::Tasks::FTask>({ *ParallelExecute.TasksAsync, FParallelExecute::LastAsyncExecuteTask }))
2075   Вызывает Event.Trigger()
2077   Записывает в FParallelExecute::LastAsyncExecuteTask значение Event
```

<a id="sym-1520428"></a>

## FRDGBuilder::Execute::__anonba985da42602

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2090 · function

```
FRDGBuilder::Execute::__anonba985da42602()
```

Лямбда AST · строки 2090–2096

```
2089 Захват лямбды — [&]
2091 Если (QueuedCmdLists.Num())
2093   Вызывает RHICmdList.QueueAsyncCommandListSubmit(QueuedCmdLists)
2094   Вызывает QueuedCmdLists.Reset()
```

<a id="sym-1520429"></a>

## FRDGBuilder::MarkResourcesAsProduced

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2238 · function

```
void FRDGBuilder::MarkResourcesAsProduced(FRDGPass * Pass)
```

AST · строки 2238–2327

```
2240 Объявляет — const auto MarkAsProduced = [&](FRDGViewableResource* Resource) { Resource->bProduced = true; };
2245 Объявляет — const auto MarkAsProducedIfWritable = [&](FRDGViewableResource* Resource, ERHIAccess Access) { if (IsWritableAccess(Access)) { Resource->bProduced = true; } };
2253 Вызывает Pass->GetParameters().Enumerate([&](FRDGParameter Parameter) { switch (Parameter.GetType()) { case UBMT_RDG_TEXTURE_UAV: if (FRDGTextureUAV* UAV = Parameter.GetAsTextureUAV()) { MarkAsProduced(UAV->GetParent()); } break; case UBMT_RDG_BUFFER_UAV: if (FRDGBufferUAV* UAV = Parameter.GetAsBufferUAV()) { MarkAsProduced(UAV->GetParent()); } break; case UBMT_RDG_TEXTURE_ACCESS: { if (FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess()) { MarkAsProducedIfWritable(TextureAccess.GetTexture(), TextureAccess.GetAccess()); } } break; case UBMT_RDG_TEXTURE_ACCESS_ARRAY: { const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray(); for (FRDGTextureAccess TextureAccess : TextureAccessArray) { MarkAsProducedIfWritable(TextureAccess.GetTexture(), TextureAccess.GetAccess()); } } break; case UBMT_RDG_BUFFER_ACCESS: if (FRDGBufferAccess BufferAccess = Parameter.GetAsBufferAccess()) { MarkAsProducedIfWritable(BufferAccess.GetBuffer(), BufferAccess.GetAccess()); } break; case UBMT_RDG_BUFFER_ACCESS_ARRAY: { const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray(); for (FRDGBufferAccess BufferAccess : BufferAccessArray) { MarkAsProducedIfWritable(BufferAccess.GetBuffer(), BufferAccess.GetAccess()); } } break; case UBMT_RENDER_TARGET_BINDING_SLOTS: { const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots(); RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { MarkAsProduced(RenderTarget.GetTexture()); if (FRDGTexture* ResolveTexture = RenderTarget.GetResolveTexture()) { MarkAsProduced(ResolveTexture); } }); const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil; if (DepthStencil.GetDepthStencilAccess().IsAnyWrite()) { MarkAsProduced(DepthStencil.GetTexture()); } } break; } })
```

<a id="sym-1520430"></a>

## FRDGBuilder::MarkResourcesAsProduced::__anonba985da42702

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2241 · function

```
FRDGBuilder::MarkResourcesAsProduced::__anonba985da42702(FRDGViewableResource* Resource)
```

Лямбда AST · строки 2241–2243

```
2240 Захват лямбды — [&]
2242 Записывает в Resource->bProduced значение true
```

<a id="sym-1520431"></a>

## FRDGBuilder::MarkResourcesAsProduced::__anonba985da42802

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2246 · function

```
FRDGBuilder::MarkResourcesAsProduced::__anonba985da42802(FRDGViewableResource* Resource, ERHIAccess Access)
```

Лямбда AST · строки 2246–2251

```
2245 Захват лямбды — [&]
2247 Если (IsWritableAccess(Access))
2249   Записывает в Resource->bProduced значение true
```

<a id="sym-1520432"></a>

## FRDGBuilder::MarkResourcesAsProduced::__anonba985da42902

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2254 · function

```
FRDGBuilder::MarkResourcesAsProduced::__anonba985da42902(FRDGParameter Parameter)
```

Лямбда AST · строки 2254–2326

```
2253 Захват лямбды — [&]
2255 Выбор ветви — switch (Parameter.GetType())
2257   Ветка UBMT_RDG_TEXTURE_UAV
2258     Если (FRDGTextureUAV* UAV = Parameter.GetAsTextureUAV())
2260       Вызывает MarkAsProduced(UAV->GetParent())
2262     Выходит из ближайшего цикла или switch — break;
2263   Ветка UBMT_RDG_BUFFER_UAV
2264     Если (FRDGBufferUAV* UAV = Parameter.GetAsBufferUAV())
2266       Вызывает MarkAsProduced(UAV->GetParent())
2268     Выходит из ближайшего цикла или switch — break;
2269   Ветка UBMT_RDG_TEXTURE_ACCESS
2271     Если (FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess())
2273       Вызывает MarkAsProducedIfWritable(TextureAccess.GetTexture(), TextureAccess.GetAccess())
2276     Выходит из ближайшего цикла или switch — break;
2277   Ветка UBMT_RDG_TEXTURE_ACCESS_ARRAY
2279     Объявляет — const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray();
2281     Перебор — for (FRDGTextureAccess TextureAccess : TextureAccessArray)
2283       Вызывает MarkAsProducedIfWritable(TextureAccess.GetTexture(), TextureAccess.GetAccess())
2286     Выходит из ближайшего цикла или switch — break;
2287   Ветка UBMT_RDG_BUFFER_ACCESS
2288     Если (FRDGBufferAccess BufferAccess = Parameter.GetAsBufferAccess())
2290       Вызывает MarkAsProducedIfWritable(BufferAccess.GetBuffer(), BufferAccess.GetAccess())
2292     Выходит из ближайшего цикла или switch — break;
2293   Ветка UBMT_RDG_BUFFER_ACCESS_ARRAY
2295     Объявляет — const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray();
2297     Перебор — for (FRDGBufferAccess BufferAccess : BufferAccessArray)
2299       Вызывает MarkAsProducedIfWritable(BufferAccess.GetBuffer(), BufferAccess.GetAccess())
2302     Выходит из ближайшего цикла или switch — break;
2303   Ветка UBMT_RENDER_TARGET_BINDING_SLOTS
2305     Объявляет — const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots();
2307     Вызывает RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { MarkAsProduced(RenderTarget.GetTexture()); if (FRDGTexture* ResolveTexture = RenderTarget.GetResolveTexture()) { MarkAsProduced(ResolveTexture); } })
2317     Объявляет — const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil;
2319     Если (DepthStencil.GetDepthStencilAccess().IsAnyWrite())
2321       Вызывает MarkAsProduced(DepthStencil.GetTexture())
2324     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520433"></a>

## FRDGBuilder::MarkResourcesAsProduced::__anonba985da42902::__anonba985da42a02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2308 · function

```
FRDGBuilder::MarkResourcesAsProduced::__anonba985da42902::__anonba985da42a02(FRenderTargetBinding RenderTarget)
```

Лямбда AST · строки 2308–2315

```
2307 Захват лямбды — [&]
2309 Вызывает MarkAsProduced(RenderTarget.GetTexture())
2311 Если (FRDGTexture* ResolveTexture = RenderTarget.GetResolveTexture())
2313   Вызывает MarkAsProduced(ResolveTexture)
```

<a id="sym-1520434"></a>

## FRDGBuilder::SetupPassDependencies

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2329 · function

```
void FRDGBuilder::SetupPassDependencies(FRDGPass * Pass)
```

AST · строки 2329–2382

```
2331 Объявляет — bool bIsCullRootProducer = false;
2333 Перебор — for (auto& PassState : Pass->TextureStates)
2335   Объявляет — FRDGTextureRef Texture = PassState.Texture;
2336   Объявляет — auto& LastProducers = Texture->LastProducers;
2338   Обновляет Texture->ReferenceCount операцией += с PassState.ReferenceCount
2340   Цикл — for (uint32 Index = 0, Count = LastProducers.Num(); Index < Count; ++Index)
2342     Объявляет — const FRDGSubresourceState* SubresourceState = PassState.State[Index];
2344     Если (!SubresourceState)
2346       Переходит к следующей итерации — continue;
2349     Объявляет — FRDGProducerState ProducerState;
2350     Записывает в ProducerState.Pass значение Pass
2351     Записывает в ProducerState.Access значение SubresourceState->Access
2352     Записывает в ProducerState.NoUAVBarrierHandle значение SubresourceState->NoUAVBarrierFilter.GetUniqueHandle()
2354     Обновляет bIsCullRootProducer операцией |= с AddCullingDependency(LastProducers[Index], ProducerState, Pass->Pipeline) && Texture->IsCullRoot()
2358 Перебор — for (auto& PassState : Pass->BufferStates)
2360   Объявляет — FRDGBufferRef Buffer = PassState.Buffer;
2361   Объявляет — const FRDGSubresourceState& SubresourceState = PassState.State;
2363   Обновляет Buffer->ReferenceCount операцией += с PassState.ReferenceCount
2365   Объявляет — FRDGProducerState ProducerState;
2366   Записывает в ProducerState.Pass значение Pass
2367   Записывает в ProducerState.Access значение SubresourceState.Access
2368   Записывает в ProducerState.NoUAVBarrierHandle значение SubresourceState.NoUAVBarrierFilter.GetUniqueHandle()
2370   Обновляет bIsCullRootProducer операцией |= с AddCullingDependency(Buffer->LastProducer, ProducerState, Pass->Pipeline) && Buffer->IsCullRoot()
2373 Объявляет — const bool bCullPasses = GRDGCullPasses > 0;
2374 Записывает в Pass->bCulled значение bCullPasses
2376 Если (bCullPasses && (bIsCullRootProducer || Pass->bHasExternalOutputs || EnumHasAnyFlags(Pass->Flags, ERDGPassFlags::NeverCull)))
2378   Вызывает CullPassStack.Emplace(Pass)
2380   Вызывает FlushCullStack()
```

<a id="sym-1520435"></a>

## FRDGBuilder::SetupPassResources

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2384 · function

```
void FRDGBuilder::SetupPassResources(FRDGPass * Pass)
```

AST · строки 2384–2532

```
2386 Объявляет — const FRDGParameterStruct PassParameters = Pass->GetParameters();
2387 Объявляет — const FRDGPassHandle PassHandle = Pass->Handle;
2388 Объявляет — const ERDGPassFlags PassFlags = Pass->Flags;
2389 Объявляет — const ERHIPipeline PassPipeline = Pass->Pipeline;
2391 Объявляет — bool bRenderPassOnlyWrites = true;
2393 Объявляет — const auto TryAddView = [&](FRDGViewRef View) { if (View && View->LastPass != PassHandle) { View->LastPass = PassHandle; Pass->Views.Add(View->Handle); } };
2402 Вызывает Pass->Views.Reserve(PassParameters.GetBufferParameterCount() + PassParameters.GetTextureParameterCount())
2403 Вызывает Pass->TextureStates.Reserve(PassParameters.GetTextureParameterCount() + (PassParameters.HasRenderTargets() ? (MaxSimultaneousRenderTargets + 1) : 0))
2404 Вызывает EnumerateTextureAccess(PassParameters, PassFlags, [&](FRDGViewRef TextureView, FRDGTextureRef Texture, ERHIAccess Access, ERDGTextureAccessFlags AccessFlags, FRDGTextureSubresourceRange Range) { TryAddView(TextureView); if (Texture->AccessModeState.IsExternalAccess() && !Pass->bExternalAccessPass) { // Resources in external access mode are expected to remain in the same state and are ignored by the graph. // As only External | Extracted resources can be set as external by the user, the graph doesn't need to track
			// them any more for culling / transition purposes. Validation checks that these invariants are true.
			IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExternalAccess(Texture, Access, Pass));
			return;
		}

		const FRDGViewHandle NoUAVBarrierHandle = GetHandleIfNoUAVBarrier(TextureView);
		const EResourceTransitionFlags TransitionFlags = GetTextureViewTransitionFlags(TextureView, Texture);

		FRDGPass::FTextureState* PassState;

		if (Texture->LastPasses[PassPipeline] != PassHandle)
		{
			Texture->LastPasses[PassPipeline] = PassHandle;
			Texture->PassStateIndex = Pass->TextureStates.Num();

			PassState = &Pass->TextureStates.Emplace_GetRef(Texture);
		}
		else
		{
			PassState = &Pass->TextureStates[Texture->PassStateIndex];
		}

		PassState->ReferenceCount++;

		EnumerateSubresourceRange(PassState->State, Texture->Layout, Range, [&](FRDGSubresourceState*& State)
		{
			if (!State)
			{
				State = AllocSubresource();
			}

			IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddSubresourceAccess(Texture, *State, Access));

			State->Access = MakeValidAccess(State->Access, Access);
			State->Flags |= TransitionFlags;
			State->NoUAVBarrierFilter.AddHandle(NoUAVBarrierHandle);
			State->SetPass(PassPipeline, PassHandle);
		});

		if (IsWritableAccess(Access))
		{
			bRenderPassOnlyWrites &= EnumHasAnyFlags(AccessFlags, ERDGTextureAccessFlags::RenderTarget);

			// When running in parallel this is set via MarkResourcesAsProduced. We also can't touch this as its a bitfield and not atomic. if (!AsyncSetupQueue.bEnabled) { Texture->bProduced = true; } } })
2463 Вызывает Pass->BufferStates.Reserve(PassParameters.GetBufferParameterCount())
2464 Вызывает EnumerateBufferAccess(PassParameters, PassFlags, [&](FRDGViewRef BufferView, FRDGBufferRef Buffer, ERHIAccess Access) { TryAddView(BufferView); if (Buffer->AccessModeState.IsExternalAccess() && !Pass->bExternalAccessPass) { // Resources in external access mode are expected to remain in the same state and are ignored by the graph. // As only External | Extracted resources can be set as external by the user, the graph doesn't need to track
			// them any more for culling / transition purposes. Validation checks that these invariants are true.
			IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExternalAccess(Buffer, Access, Pass));
			return;
		}

		const FRDGViewHandle NoUAVBarrierHandle = GetHandleIfNoUAVBarrier(BufferView);

		FRDGPass::FBufferState* PassState;

		if (Buffer->LastPasses[PassPipeline] != PassHandle)
		{
			Buffer->LastPasses[PassPipeline] = PassHandle;
			Buffer->PassStateIndex = Pass->BufferStates.Num();

			PassState = &Pass->BufferStates.Emplace_GetRef(Buffer);
			PassState->State.ReservedCommitHandle = AcquireReservedCommitHandle(Buffer);
			PassState->State.SetPass(PassPipeline, PassHandle);
		}
		else
		{
			PassState = &Pass->BufferStates[Buffer->PassStateIndex];
		}

		IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddSubresourceAccess(Buffer, PassState->State, Access));

		PassState->ReferenceCount++;
		PassState->State.Access = MakeValidAccess(PassState->State.Access, Access);
		PassState->State.NoUAVBarrierFilter.AddHandle(NoUAVBarrierHandle);

		if (IsWritableAccess(Access))
		{
			bRenderPassOnlyWrites = false;

			// When running in parallel this is set via MarkResourcesAsProduced. We also can't touch this as its a bitfield and not atomic. if (!AsyncSetupQueue.bEnabled) { Buffer->bProduced = true; } } })
2513 Записывает в Pass->bEmptyParameters значение !Pass->TextureStates.Num() && !Pass->BufferStates.Num()
2514 Записывает в Pass->bRenderPassOnlyWrites значение bRenderPassOnlyWrites
2515 Записывает в Pass->bHasExternalOutputs значение PassParameters.HasExternalOutputs()
2517 Вызывает Pass->UniformBuffers.Reserve(PassParameters.GetUniformBufferParameterCount())
2518 Вызывает PassParameters.EnumerateUniformBuffers([&](FRDGUniformBufferBinding UniformBuffer) { Pass->UniformBuffers.Emplace(UniformBuffer.GetUniformBuffer()->Handle); })
2523 Если (AsyncSetupQueue.bEnabled)
2525   Вызывает SetupPassDependencies(Pass)
2527   Перебор — for (FRDGPass::FExternalAccessOp Op : Pass->ExternalAccessOps)
2529     Записывает в Op.Resource->AccessModeState.ActiveMode значение Op.Mode
```

<a id="sym-1520436"></a>

## FRDGBuilder::SetupPassResources::__anonba985da42b02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2394 · function

```
FRDGBuilder::SetupPassResources::__anonba985da42b02(FRDGViewRef View)
```

Лямбда AST · строки 2394–2400

```
2393 Захват лямбды — [&]
2395 Если (View && View->LastPass != PassHandle)
2397   Записывает в View->LastPass значение PassHandle
2398   Вызывает Pass->Views.Add(View->Handle)
```

<a id="sym-1520437"></a>

## FRDGBuilder::SetupPassResources::__anonba985da42c02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2405 · function

```
FRDGBuilder::SetupPassResources::__anonba985da42c02(FRDGViewRef TextureView, FRDGTextureRef Texture, ERHIAccess Access, ERDGTextureAccessFlags AccessFlags, FRDGTextureSubresourceRange Range)
```

Лямбда AST · строки 2405–2461

```
2404 Захват лямбды — [&]
2406 Вызывает TryAddView(TextureView)
2408 Если (Texture->AccessModeState.IsExternalAccess() && !Pass->bExternalAccessPass)
2413   Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExternalAccess(Texture, Access, Pass))
2414   Завершает вызов без значения
2417 Объявляет — const FRDGViewHandle NoUAVBarrierHandle = GetHandleIfNoUAVBarrier(TextureView);
2418 Объявляет — const EResourceTransitionFlags TransitionFlags = GetTextureViewTransitionFlags(TextureView, Texture);
2420 Объявляет — FRDGPass::FTextureState* PassState;
2422 Если (Texture->LastPasses[PassPipeline] != PassHandle)
2424   Записывает в Texture->LastPasses[PassPipeline] значение PassHandle
2425   Записывает в Texture->PassStateIndex значение Pass->TextureStates.Num()
2427   Записывает в PassState значение &Pass->TextureStates.Emplace_GetRef(Texture)
2429 Иначе
2431   Записывает в PassState значение &Pass->TextureStates[Texture->PassStateIndex]
2434 Операция — PassState->ReferenceCount++
2436 Вызывает EnumerateSubresourceRange(PassState->State, Texture->Layout, Range, [&](FRDGSubresourceState*& State) { if (!State) { State = AllocSubresource(); } IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddSubresourceAccess(Texture, *State, Access)); State->Access = MakeValidAccess(State->Access, Access); State->Flags |= TransitionFlags; State->NoUAVBarrierFilter.AddHandle(NoUAVBarrierHandle); State->SetPass(PassPipeline, PassHandle); })
2451 Если (IsWritableAccess(Access))
2453   Обновляет bRenderPassOnlyWrites операцией &= с EnumHasAnyFlags(AccessFlags, ERDGTextureAccessFlags::RenderTarget)
2456   Если (!AsyncSetupQueue.bEnabled)
2458     Записывает в Texture->bProduced значение true
```

<a id="sym-1520438"></a>

## FRDGBuilder::SetupPassResources::__anonba985da42c02::__anonba985da42d02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2437 · function

```
FRDGBuilder::SetupPassResources::__anonba985da42c02::__anonba985da42d02(FRDGSubresourceState*& State)
```

Лямбда AST · строки 2437–2449

```
2436 Захват лямбды — [&]
2438 Если (!State)
2440   Записывает в State значение AllocSubresource()
2443 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddSubresourceAccess(Texture, *State, Access))
2445 Записывает в State->Access значение MakeValidAccess(State->Access, Access)
2446 Обновляет State->Flags операцией |= с TransitionFlags
2447 Вызывает State->NoUAVBarrierFilter.AddHandle(NoUAVBarrierHandle)
2448 Вызывает State->SetPass(PassPipeline, PassHandle)
```

<a id="sym-1520439"></a>

## FRDGBuilder::SetupPassResources::__anonba985da42e02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2465 · function

```
FRDGBuilder::SetupPassResources::__anonba985da42e02(FRDGViewRef BufferView, FRDGBufferRef Buffer, ERHIAccess Access)
```

Лямбда AST · строки 2465–2511

```
2464 Захват лямбды — [&]
2466 Вызывает TryAddView(BufferView)
2468 Если (Buffer->AccessModeState.IsExternalAccess() && !Pass->bExternalAccessPass)
2473   Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExternalAccess(Buffer, Access, Pass))
2474   Завершает вызов без значения
2477 Объявляет — const FRDGViewHandle NoUAVBarrierHandle = GetHandleIfNoUAVBarrier(BufferView);
2479 Объявляет — FRDGPass::FBufferState* PassState;
2481 Если (Buffer->LastPasses[PassPipeline] != PassHandle)
2483   Записывает в Buffer->LastPasses[PassPipeline] значение PassHandle
2484   Записывает в Buffer->PassStateIndex значение Pass->BufferStates.Num()
2486   Записывает в PassState значение &Pass->BufferStates.Emplace_GetRef(Buffer)
2487   Записывает в PassState->State.ReservedCommitHandle значение AcquireReservedCommitHandle(Buffer)
2488   Вызывает PassState->State.SetPass(PassPipeline, PassHandle)
2490 Иначе
2492   Записывает в PassState значение &Pass->BufferStates[Buffer->PassStateIndex]
2495 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddSubresourceAccess(Buffer, PassState->State, Access))
2497 Операция — PassState->ReferenceCount++
2498 Записывает в PassState->State.Access значение MakeValidAccess(PassState->State.Access, Access)
2499 Вызывает PassState->State.NoUAVBarrierFilter.AddHandle(NoUAVBarrierHandle)
2501 Если (IsWritableAccess(Access))
2503   Записывает в bRenderPassOnlyWrites значение false
2506   Если (!AsyncSetupQueue.bEnabled)
2508     Записывает в Buffer->bProduced значение true
```

<a id="sym-1520440"></a>

## FRDGBuilder::SetupPassResources::__anonba985da42f02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2519 · function

```
FRDGBuilder::SetupPassResources::__anonba985da42f02(FRDGUniformBufferBinding UniformBuffer)
```

Лямбда AST · строки 2519–2521

```
2518 Захват лямбды — [&]
2520 Вызывает Pass->UniformBuffers.Emplace(UniformBuffer.GetUniformBuffer()->Handle)
```

<a id="sym-1520441"></a>

## FRDGBuilder::SetupPassInternals

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2534 · function

```
void FRDGBuilder::SetupPassInternals(FRDGPass * Pass)
```

AST · строки 2534–2564

```
2536 Объявляет — const FRDGPassHandle PassHandle = Pass->Handle;
2537 Объявляет — const ERDGPassFlags PassFlags = Pass->Flags;
2538 Объявляет — const ERHIPipeline PassPipeline = Pass->Pipeline;
2540 Записывает в Pass->PrologueBarrierPass значение PassHandle
2541 Записывает в Pass->EpilogueBarrierPass значение PassHandle
2542 Вызывает Pass->ResourcesToBegin.Add(Pass)
2543 Вызывает Pass->ResourcesToEnd.Add(Pass)
2545 Обновляет AsyncComputePassCount операцией += с EnumHasAnyFlags(PassFlags, ERDGPassFlags::AsyncCompute) ? 1 : 0
2546 Обновляет RasterPassCount операцией += с EnumHasAnyFlags(PassFlags, ERDGPassFlags::Raster) ? 1 : 0
2548 Ветка препроцессора — #if WITH_MGPU
2549   Записывает в Pass->GPUMask значение RHICmdList.GetGPUMask()
2552 Ветка препроцессора — #if RDG_STATS
2553   Операция — GRDGStatPassCount++
2556 Записывает в Pass->Scope значение ScopeState.Current
2558 Ветка препроцессора — #if RDG_ENABLE_DEBUG
2559   Если (GRDGValidation != 0 && Pass->Scope)
2561     Записывает в Pass->FullPathIfDebug значение Pass->Scope->GetFullPath(Pass->Name)
```

<a id="sym-1520442"></a>

## FRDGBuilder::SetupAuxiliaryPasses

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2566 · function

```
void FRDGBuilder::SetupAuxiliaryPasses(FRDGPass * Pass)
```

AST · строки 2566–2632

```
2568 Если (IsImmediateMode() && !Pass->bSentinel)
2570   Вызывает SCOPED_NAMED_EVENT(FRDGBuilder_ExecutePass, FColor::Emerald)
2571   Вызывает RDG_ALLOW_RHI_ACCESS_SCOPE()
2573   Перебор — for (auto& PassState : Pass->TextureStates)
2575     Объявляет — FRDGTexture* Texture = PassState.Texture;
2577     Если (Texture->ResourceRHI)
2579       Записывает в Texture->bCollectForAllocate значение false
2582     Перебор — for (FRDGSubresourceState*& SubresourceState : Texture->State)
2584       Если (!SubresourceState)
2586         Записывает в SubresourceState значение &PrologueSubresourceState
2590     Записывает в PassState.MergeState значение PassState.State
2593   Перебор — for (auto& PassState : Pass->BufferStates)
2595     Объявляет — FRDGBuffer* Buffer = PassState.Buffer;
2597     Если (Buffer->ResourceRHI || Buffer->bQueuedForUpload)
2599       Записывает в Buffer->bCollectForAllocate значение false
2602     Если (!Buffer->State)
2604       Записывает в Buffer->State значение &PrologueSubresourceState
2607     Записывает в PassState.MergeState значение &PassState.State
2610   Вызывает check(!EnumHasAnyFlags(Pass->Pipeline, ERHIPipeline::AsyncCompute))
2612   Объявляет — FCollectResourceContext Context;
2613   Вызывает SubmitBufferUploads(RHICmdList)
2614   Вызывает CompilePassOps(Pass)
2615   Вызывает FinalizeDescs()
2616   Вызывает CollectAllocations(Context, Pass)
2617   Вызывает AllocatePooledTextures(RHICmdList, Context.PooledTextures)
2618   Вызывает AllocatePooledBuffers(RHICmdList, Context.PooledBuffers)
2619   Вызывает CreateViews(RHICmdList, Context.Views)
2620   Вызывает CreateUniformBuffers(Context.UniformBuffers)
2621   Вызывает CollectPassBarriers(Pass->Handle)
2622   Вызывает CreatePassBarriers()
2623   Вызывает SetupDispatchPassExecute()
2624   Вызывает ExecuteSerialPass(RHICmdList, Pass)
2627 Вызывает IF_RDG_ENABLE_DEBUG(VisualizePassOutputs(Pass))
2629 Ветка препроцессора — #if RDG_DUMP_RESOURCES
2630   Вызывает DumpResourcePassOutputs(Pass)
```

<a id="sym-1520443"></a>

## FRDGBuilder::SetupParameterPass

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2634 · function

```
FRDGPass * FRDGBuilder::SetupParameterPass(FRDGPass * Pass)
```

AST · строки 2634–2655

```
2636 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddPass(Pass))
2637 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE_CONDITIONAL(RDGBuilder_SetupPass, GRDGVerboseCSVStats != 0)
2639 Вызывает RDG_EVENT_SCOPE_CONDITIONAL_NAME(*this, ScopeState.ScopeMode == ERDGScopeMode::AllEventsAndPassNames, Pass->GetEventName())
2641 Вызывает SetupPassInternals(Pass)
2643 Если (AsyncSetupQueue.bEnabled)
2645   Вызывает MarkResourcesAsProduced(Pass)
2646   Вызывает AsyncSetupQueue.Push(FAsyncSetupOp::SetupPassResources(Pass))
2648 Иначе
2650   Вызывает SetupPassResources(Pass)
2653 Вызывает SetupAuxiliaryPasses(Pass)
2654 Возвращает Pass
```

<a id="sym-1520444"></a>

## FRDGBuilder::SetupEmptyPass

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2657 · function

```
FRDGPass * FRDGBuilder::SetupEmptyPass(FRDGPass * Pass)
```

AST · строки 2657–2666

```
2659 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddPass(Pass))
2660 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE_CONDITIONAL(RDGBuilder_SetupPass, GRDGVerboseCSVStats != 0)
2662 Записывает в Pass->bEmptyParameters значение true
2663 Вызывает SetupPassInternals(Pass)
2664 Вызывает SetupAuxiliaryPasses(Pass)
2665 Возвращает Pass
```

<a id="sym-1520445"></a>

## FRDGBuilder::CompilePassOps

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2668 · function

```
void FRDGBuilder::CompilePassOps(FRDGPass * Pass)
```

AST · строки 2668–2687

```
2670 Если (!IsImmediateMode() && Pass->Scope)
2672   Цикл — for (FRDGScope* Current = Pass->Scope; Current; Current = Current->Parent)
2674     Если (!Current->CPUFirstPass)
2676       Записывает в Current->CPUFirstPass значение Pass
2678     Если (!Current->GPUFirstPass[Pass->Pipeline])
2680       Записывает в Current->GPUFirstPass[Pass->Pipeline] значение Pass
2683     Записывает в Current->CPULastPass значение Pass
2684     Записывает в Current->GPULastPass[Pass->Pipeline] значение Pass
```

<a id="sym-1520446"></a>

## FRDGBuilder::SubmitBufferUploads

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2691 · function

```
void FRDGBuilder::SubmitBufferUploads(FRHICommandList & RHICmdListUpload,UE::Tasks::FTaskEvent * AllocateUploadBuffersTask)
```

AST · строки 2691–2837

```
2693 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::SubmitBufferUploads", FColor::Magenta)
2694 Вызывает RHI_BREADCRUMB_EVENT(RHICmdListUpload, "FRDGBuilder::SubmitBufferUploads")
2696 Объявляет — FRHICommandListScopedFence ScopedFence(RHICmdListUpload);
2699 Вызывает SCOPED_NAMED_EVENT_TEXT("Allocate", FColor::Magenta)
2700 Объявляет — UE::TScopeLock Lock(GRenderGraphResourcePool.Mutex);
2702 Перебор — for (FUploadedBuffer& UploadedBuffer : UploadedBuffers)
2704   Объявляет — FRDGBuffer* Buffer = UploadedBuffer.Buffer;
2705   Если (!Buffer->ResourceRHI)
2707     Вызывает SetExternalPooledBufferRHI(Buffer, AllocatePooledBufferRHI(RHICmdListUpload, Buffer))
2712 Если (AllocateUploadBuffersTask)
2714   Вызывает AllocateUploadBuffersTask->Trigger()
2717 Если ( (RHICmdListUpload.NeedsExtraTransitions()) && UploadedBuffers.Num() > 1)
2719   Вызывает SCOPED_NAMED_EVENT_TEXT("Upload_Multiple", FColor::Magenta)
2722   Объявляет — FRHICommandListScopedAllowExtraTransitions ScopedExtraTransitions(RHICmdListUpload, false);
2724   Объявляет — TSet<FRHIBuffer*, DefaultKeyFuncs<void*>, FConcurrentLinearSetAllocator> BuffersSet;
2725   Объявляет — TArray<FRHITransitionInfo, FConcurrentLinearArrayAllocator> CopyDestTransitionInfo;
2726   Объявляет — TArray<FRHITransitionInfo, FConcurrentLinearArrayAllocator> RevertTransitionInfo;
2728   Вызывает BuffersSet.Reserve(UploadedBuffers.Num())
2729   Вызывает CopyDestTransitionInfo.Reserve(UploadedBuffers.Num())
2730   Вызывает RevertTransitionInfo.Reserve(UploadedBuffers.Num())
2731   Объявляет — const EResourceLockMode LockMode = RLM_WriteOnly;
2734   Перебор — for (FUploadedBuffer& UploadedBuffer : UploadedBuffers)
2736     Объявляет — FRDGBuffer* Buffer = UploadedBuffer.Buffer;
2738     Если (UploadedBuffer.DataFillCallback)
2740       Объявляет — FRHIBuffer* RHIBuffer = Buffer->GetRHIUnchecked();
2741       Объявляет — const uint32 DataSize = Buffer->Desc.GetSize();
2742       Объявляет — void* DestPtr = RHICmdListUpload.LockBuffer(RHIBuffer, 0, DataSize, LockMode);
2743       Операция — static_assert((LockMode == RLM_WriteOnly), "Transitions optimized only for RLM_WriteOnly");
2745       Вызывает UploadedBuffer.DataFillCallback(DestPtr, DataSize)
2747       Если (BuffersSet.Contains(RHIBuffer) == false)
2749         Вызывает BuffersSet.Add(RHIBuffer)
2750         Вызывает CopyDestTransitionInfo.Push(FRHITransitionInfo(RHIBuffer, ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState))
2751         Вызывает RevertTransitionInfo.Push(FRHITransitionInfo(RHIBuffer, ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState))
2754     Иначе
2756       Если (UploadedBuffer.bUseDataCallbacks)
2758         Записывает в UploadedBuffer.Data значение UploadedBuffer.DataCallback()
2759         Записывает в UploadedBuffer.DataSize значение UploadedBuffer.DataSizeCallback()
2762       Если (UploadedBuffer.Data && UploadedBuffer.DataSize)
2764         Объявляет — FRHIBuffer* RHIBuffer = Buffer->GetRHIUnchecked();
2765         Вызывает check(UploadedBuffer.DataSize <= Buffer->Desc.GetSize())
2766         Объявляет — void* DestPtr = RHICmdListUpload.LockBuffer(RHIBuffer, 0, UploadedBuffer.DataSize, LockMode);
2767         Операция — static_assert((LockMode == RLM_WriteOnly), "Transitions optimized only for RLM_WriteOnly");
2769         Вызывает FMemory::Memcpy(DestPtr, UploadedBuffer.Data, UploadedBuffer.DataSize)
2771         Если (BuffersSet.Contains(RHIBuffer) == false)
2773           Вызывает BuffersSet.Add(RHIBuffer)
2774           Вызывает CopyDestTransitionInfo.Push(FRHITransitionInfo(RHIBuffer, ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState))
2775           Вызывает RevertTransitionInfo.Push(FRHITransitionInfo(RHIBuffer, ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState))
2782   Вызывает RHICmdListUpload.TransitionInternal(CopyDestTransitionInfo, ERHITransitionCreateFlags::AllowDuringRenderPass)
2785   Перебор — for (FUploadedBuffer& UploadedBuffer : UploadedBuffers)
2787     Объявляет — FRDGBuffer* Buffer = UploadedBuffer.Buffer;
2789     Если (UploadedBuffer.DataFillCallback || (UploadedBuffer.Data && UploadedBuffer.DataSize))
2791       Вызывает RHICmdListUpload.UnlockBuffer(Buffer->GetRHIUnchecked())
2796   Вызывает RHICmdListUpload.TransitionInternal(RevertTransitionInfo, ERHITransitionCreateFlags::AllowDuringRenderPass)
2798   Вызывает BuffersSet.Reset()
2799   Вызывает CopyDestTransitionInfo.Reset()
2800   Вызывает RevertTransitionInfo.Reset()
2802 Иначе
2804   Вызывает SCOPED_NAMED_EVENT_TEXT("Upload", FColor::Magenta)
2806   Перебор — for (FUploadedBuffer& UploadedBuffer : UploadedBuffers)
2808     Объявляет — FRDGBuffer* Buffer = UploadedBuffer.Buffer;
2810     Если (UploadedBuffer.DataFillCallback)
2812       Объявляет — const uint32 DataSize = Buffer->Desc.GetSize();
2813       Объявляет — void* DestPtr = RHICmdListUpload.LockBuffer(Buffer->GetRHIUnchecked(), 0, DataSize, RLM_WriteOnly);
2814       Вызывает UploadedBuffer.DataFillCallback(DestPtr, DataSize)
2815       Вызывает RHICmdListUpload.UnlockBuffer(Buffer->GetRHIUnchecked())
2817     Иначе
2819       Если (UploadedBuffer.bUseDataCallbacks)
2821         Записывает в UploadedBuffer.Data значение UploadedBuffer.DataCallback()
2822         Записывает в UploadedBuffer.DataSize значение UploadedBuffer.DataSizeCallback()
2825       Если (UploadedBuffer.Data && UploadedBuffer.DataSize)
2827         Вызывает check(UploadedBuffer.DataSize <= Buffer->Desc.GetSize())
2828         Объявляет — void* DestPtr = RHICmdListUpload.LockBuffer(Buffer->GetRHIUnchecked(), 0, UploadedBuffer.DataSize, RLM_WriteOnly);
2829         Вызывает FMemory::Memcpy(DestPtr, UploadedBuffer.Data, UploadedBuffer.DataSize)
2830         Вызывает RHICmdListUpload.UnlockBuffer(Buffer->GetRHIUnchecked())
2836 Вызывает UploadedBuffers.Reset()
```

<a id="sym-1520447"></a>

## FRDGBuilder::SetupParallelExecute

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2841 · function

```
void FRDGBuilder::SetupParallelExecute(TStaticArray<void *,MAX_NUM_GPUS> const & QueryBatchData)
```

AST с фрагментами · строки 2841–3066

```
2843 Вызывает SCOPED_NAMED_EVENT(SetupParallelExecute, FColor::Emerald)
2844 Объявляет — FRDGAllocatorScope AllocatorScope(Allocators.Task);
2846 Объявляет — const bool bTaskModeAsyncAllowed = ParallelExecute.TaskMode == ERDGPassTaskMode::Async;
2848 Объявляет — TArray<FRDGPass*, TInlineAllocator<64, FRDGArrayAllocator>> ParallelPassCandidates;
2849 Объявляет — uint32 ParallelPassCandidatesWorkload = 0;
2850 Объявляет — bool bDispatchAfterExecute = false;
2851 Объявляет — bool bTaskModeAsync = bTaskModeAsyncAllowed;
2853 Объявляет — const auto FlushParallelPassCandidates = [&]() { if (ParallelPassCandidates.IsEmpty()) { return; } int32 PassBeginIndex = 0; int32 PassEndIndex = ParallelPassCandidates.Num(); // It's possible that the first pass is inside a merged RHI render pass region. If so, we must push it forward until after the render pass ends.
		if (const FRDGPass* FirstPass = ParallelPassCandidates[PassBeginIndex]; FirstPass->PrologueBarrierPass < FirstPass->Handle)
		{
			const FRDGPass* EpilogueBarrierPass = Passes[FirstPass->EpilogueBarrierPass];

			for (; PassBeginIndex < ParallelPassCandidates.Num(); ++PassBeginIndex)
			{
				if (ParallelPassCandidates[PassBeginIndex] == EpilogueBarrierPass)
				{
					++PassBeginIndex;
					break;
				}
			}
		}

		if (PassBeginIndex < PassEndIndex)
		{
			// It's possible that the last pass is inside a merged RHI render pass region. If so, we must push it backwards until after the render pass begins. if (FRDGPass* LastPass = ParallelPassCandidates.Last(); LastPass->EpilogueBarrierPass > LastPass->Handle) { FRDGPass* PrologueBarrierPass = Passes[LastPass->PrologueBarrierPass]; while (PassEndIndex > PassBeginIndex) { if (ParallelPassCandidates[--PassEndIndex] == PrologueBarrierPass) { break; } } } } const int32 ParallelPassCandidateCount = PassEndIndex - PassBeginIndex; if (ParallelPassCandidateCount >= GRDGParallelExecutePassMin) { FRDGPass* PassBegin = ParallelPassCandidates[PassBeginIndex]; PassBegin->bParallelExecuteBegin = 1; PassBegin->ParallelPassSetIndex = ParallelExecute.ParallelPassSets.Num(); FRDGPass* PassEnd = ParallelPassCandidates[PassEndIndex - 1]; PassEnd->bParallelExecuteEnd = 1; PassEnd->ParallelPassSetIndex = ParallelExecute.ParallelPassSets.Num(); for (int32 PassIndex = PassBeginIndex; PassIndex < PassEndIndex; ++PassIndex) { ParallelPassCandidates[PassIndex]->bParallelExecute = 1; } FParallelPassSet& ParallelPassSet = ParallelExecute.ParallelPassSets.Emplace_GetRef(); ParallelPassSet.Passes.Append(ParallelPassCandidates.GetData() + PassBeginIndex, ParallelPassCandidateCount); ParallelPassSet.bDispatchAfterExecute = bDispatchAfterExecute; ParallelPassSet.bTaskModeAsync = bTaskModeAsync; } ParallelPassCandidates.Reset(); ParallelPassCandidatesWorkload = 0; bDispatchAfterExecute = false; bTaskModeAsync = bTaskModeAsyncAllowed; };
2924 Вызывает ParallelExecute.TasksAwait.Emplace(UE_SOURCE_LOCATION)
2925 Вызывает ParallelExecute.DispatchTaskEventAwait.Emplace(UE_SOURCE_LOCATION)
2927 Если (bTaskModeAsyncAllowed)
2929   Вызывает ParallelExecute.TasksAsync.Emplace(UE_SOURCE_LOCATION)
2930   Вызывает ParallelExecute.DispatchTaskEventAsync.Emplace(UE_SOURCE_LOCATION)
2933 Вызывает ParallelExecute.ParallelPassSets.Reserve(32)
2934 Вызывает ParallelPassCandidates.Emplace(ProloguePass)
2936 Цикл — for (FRDGPassHandle PassHandle = GetProloguePassHandle() + 1; PassHandle < GetEpiloguePassHandle(); ++PassHandle)
2938   Объявляет — FRDGPass* Pass = Passes[PassHandle];
2940   Если (Pass->bCulled)
2942     Переходит к следующей итерации — continue;
2945   Если (Pass->TaskMode == ERDGPassTaskMode::Inline)
2947     Вызывает FlushParallelPassCandidates()
2948     Переходит к следующей итерации — continue;
2951   Если (Pass->bDispatchPass)
2953     Вызывает FlushParallelPassCandidates()
2955     Записывает в Pass->bParallelExecuteBegin значение 1
2956     Записывает в Pass->bParallelExecute значение 1
2957     Записывает в Pass->bParallelExecuteEnd значение 1
2958     Переходит к следующей итерации — continue;
2961   Объявляет — const bool bPassTaskModeAsync = Pass->TaskMode == ERDGPassTaskMode::Async;
2962   Объявляет — const bool bPassTaskModeThresholdReached = ParallelPassCandidatesWorkload >= (uint32)GRDGParallelExecutePassTaskModeThreshold && GRDGParallelExecutePassTaskModeThreshold != 0;
2964   Если (bTaskModeAsyncAllowed && bTaskModeAsync != bPassTaskModeAsync && bPassTaskModeThresholdReached)
2966     Вызывает FlushParallelPassCandidates()
2969   Обновляет bTaskModeAsync операцией &= с bPassTaskModeAsync
2971   Вызывает ParallelPassCandidates.Emplace(Pass)
2973   Если (!Pass->bSkipRenderPassBegin && !Pass->bSkipRenderPassEnd)
2975     Обновляет ParallelPassCandidatesWorkload операцией += с Pass->Workload
2978   Если (Pass->bDispatchAfterExecute)
2980     Записывает в bDispatchAfterExecute значение true
2981     Вызывает FlushParallelPassCandidates()
2984   Если (ParallelPassCandidatesWorkload >= (uint32)GRDGParallelExecutePassMax)
2986     Вызывает FlushParallelPassCandidates()
2990 Вызывает ParallelPassCandidates.Emplace(EpiloguePass)
2991 Вызывает FlushParallelPassCandidates()
2993 Перебор — for (FParallelPassSet& ParallelPassSet : ParallelExecute.ParallelPassSets)
2995   Объявляет — FRHICommandList* RHICmdListPass = new FRHICommandList(FRHIGPUMask::All());
2999   Записывает в RHICmdListPass->GetQueryBatchData(RQT_AbsoluteTime) значение QueryBatchData
3001   Записывает в ParallelPassSet.CmdList значение RHICmdListPass
3003   Объявляет — const UE::Tasks::FTask& PrerequisiteTask = ParallelPassSet.bTaskModeAsync ? *ParallelExecute.DispatchTaskEventAsync : *ParallelExecute.DispatchTaskEventAwait;
3007   Объявляет — const UE::Tasks::ETaskPriority TaskPriority = ParallelPassSet.bTaskModeAsync ? UE::Tasks::ETaskPriority::Normal : UE::Tasks::ETaskPriority::High;
3011   Объявляет — UE::Tasks::FTask Task = UE::Tasks::Launch(TEXT("ParallelExecute"), [ParallelPasses = MakeArrayView(ParallelPassSet.Passes), bTaskModeAsync = ParallelPassSet.bTaskModeAsync, RHICmdListPass #if WITH_RHI_BREADCRUMBS , LocalCurrentBreadcrumb = LocalCurrentBreadcrumb #endif ] { SCOPED_NAMED_EVENT_TCHAR_CONDITIONAL(TEXT("ParallelExecute (Await)"), FColor::Emerald, !bTaskModeAsync); SCOPED_NAMED_EVENT_TCHAR_CONDITIONAL(TEXT("ParallelExecute (Async)"), FColor::Emerald, bTaskModeAsync); FTaskTagScope TagScope(ETaskTag::EParallelRenderingThread); #if WITH_RHI_BREADCRUMBS // Push all the CPU breadcrumbs this RDG builder is executing under // (i.e. push to the top breadcrumb on the render thread stack when Execute() was called). FRHIBreadcrumbNode::WalkIn(LocalCurrentBreadcrumb); #endif PushPreScopes(*RHICmdListPass, ParallelPasses[0]); { #if WITH_RHI_BREADCRUMBS && WITH_ADDITIONAL_CRASH_CONTEXTS FScopedAdditionalCrashContextProvider CrashContext([RHICmdListPass](FCrashContextExtendedWriter& Writer) { if (FRHIBreadcrumbNode* CurrentBreadcrumb = RHICmdListPass->GetCurrentBreadcrumbRef()) { FString ThreadIDStr = FString::Printf(TEXT("RDGTask_%d"), FPlatformTLS::GetCurrentThreadId()); CurrentBreadcrumb->WriteCrashData(Writer, *ThreadIDStr); } }); #endif for (FRDGPass* Pass : ParallelPasses) { ExecutePass(*RHICmdListPass, Pass); } } PopPreScopes(*RHICmdListPass, ParallelPasses.Last()); #if WITH_RHI_BREADCRUMBS // Restore breadcrumbs we pushed above. FRHIBreadcrumbNode::WalkOut(LocalCurrentBreadcrumb); #endif RHICmdListPass->FinishRecording(); }, PrerequisiteTask, TaskPriority);
3057   Если (ParallelPassSet.bTaskModeAsync)
3059     Вызывает ParallelExecute.TasksAsync->AddPrerequisites(Task)
3061   Иначе
3063     Вызывает ParallelExecute.TasksAwait->AddPrerequisites(Task)
```

<a id="sym-1520448"></a>

## FRDGBuilder::SetupParallelExecute::__anonba985da43002

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 2854 · function

```
FRDGBuilder::SetupParallelExecute::__anonba985da43002()
```

Лямбда AST · строки 2854–2922

```
2853 Захват лямбды — [&]
2855 Если (ParallelPassCandidates.IsEmpty())
2857   Завершает вызов без значения
2860 Объявляет — int32 PassBeginIndex = 0;
2861 Объявляет — int32 PassEndIndex = ParallelPassCandidates.Num();
2864 Если (const FRDGPass* FirstPass = ParallelPassCandidates[PassBeginIndex]; FirstPass->PrologueBarrierPass < FirstPass->Handle)
2866   Объявляет — const FRDGPass* EpilogueBarrierPass = Passes[FirstPass->EpilogueBarrierPass];
2868   Цикл — for (; PassBeginIndex < ParallelPassCandidates.Num(); ++PassBeginIndex)
2870     Если (ParallelPassCandidates[PassBeginIndex] == EpilogueBarrierPass)
2872       Операция — ++PassBeginIndex
2873       Выходит из ближайшего цикла или switch — break;
2878 Если (PassBeginIndex < PassEndIndex)
2881   Если (FRDGPass* LastPass = ParallelPassCandidates.Last(); LastPass->EpilogueBarrierPass > LastPass->Handle)
2883     Объявляет — FRDGPass* PrologueBarrierPass = Passes[LastPass->PrologueBarrierPass];
2885     Цикл с условием — while (PassEndIndex > PassBeginIndex)
2887       Если (ParallelPassCandidates[--PassEndIndex] == PrologueBarrierPass)
2889         Выходит из ближайшего цикла или switch — break;
2895 Объявляет — const int32 ParallelPassCandidateCount = PassEndIndex - PassBeginIndex;
2897 Если (ParallelPassCandidateCount >= GRDGParallelExecutePassMin)
2899   Объявляет — FRDGPass* PassBegin = ParallelPassCandidates[PassBeginIndex];
2900   Записывает в PassBegin->bParallelExecuteBegin значение 1
2901   Записывает в PassBegin->ParallelPassSetIndex значение ParallelExecute.ParallelPassSets.Num()
2903   Объявляет — FRDGPass* PassEnd = ParallelPassCandidates[PassEndIndex - 1];
2904   Записывает в PassEnd->bParallelExecuteEnd значение 1
2905   Записывает в PassEnd->ParallelPassSetIndex значение ParallelExecute.ParallelPassSets.Num()
2907   Цикл — for (int32 PassIndex = PassBeginIndex; PassIndex < PassEndIndex; ++PassIndex)
2909     Записывает в ParallelPassCandidates[PassIndex]->bParallelExecute значение 1
2912   Объявляет — FParallelPassSet& ParallelPassSet = ParallelExecute.ParallelPassSets.Emplace_GetRef();
2913   Вызывает ParallelPassSet.Passes.Append(ParallelPassCandidates.GetData() + PassBeginIndex, ParallelPassCandidateCount)
2914   Записывает в ParallelPassSet.bDispatchAfterExecute значение bDispatchAfterExecute
2915   Записывает в ParallelPassSet.bTaskModeAsync значение bTaskModeAsync
2918 Вызывает ParallelPassCandidates.Reset()
2919 Записывает в ParallelPassCandidatesWorkload значение 0
2920 Записывает в bDispatchAfterExecute значение false
2921 Записывает в bTaskModeAsync значение bTaskModeAsyncAllowed
```

<a id="sym-1520449"></a>

## FRDGBuilder::SetupParallelExecute::__anonba985da43102

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3017 · function

```
FRDGBuilder::SetupParallelExecute::__anonba985da43102
```

Лямбда AST · строки 3017–3055

```
3012 Захват лямбды — [ParallelPasses = MakeArrayView(ParallelPassSet.Passes), bTaskModeAsync = ParallelPassSet.bTaskModeAsync, RHICmdListPass #if WITH_RHI_BREADCRUMBS , LocalCurrentBreadcrumb = LocalCurrentBreadcrumb #endif ]
3018 Вызывает SCOPED_NAMED_EVENT_TCHAR_CONDITIONAL(TEXT("ParallelExecute (Await)"), FColor::Emerald, !bTaskModeAsync)
3019 Вызывает SCOPED_NAMED_EVENT_TCHAR_CONDITIONAL(TEXT("ParallelExecute (Async)"), FColor::Emerald, bTaskModeAsync)
3020 Объявляет — FTaskTagScope TagScope(ETaskTag::EParallelRenderingThread);
3022 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
3025   Вызывает FRHIBreadcrumbNode::WalkIn(LocalCurrentBreadcrumb)
3028 Вызывает PushPreScopes(*RHICmdListPass, ParallelPasses[0])
3030 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS && WITH_ADDITIONAL_CRASH_CONTEXTS
3031   Объявляет — FScopedAdditionalCrashContextProvider CrashContext([RHICmdListPass](FCrashContextExtendedWriter& Writer) { if (FRHIBreadcrumbNode* CurrentBreadcrumb = RHICmdListPass->GetCurrentBreadcrumbRef()) { FString ThreadIDStr = FString::Printf(TEXT("RDGTask_%d"), FPlatformTLS::GetCurrentThreadId()); CurrentBreadcrumb->WriteCrashData(Writer, *ThreadIDStr); } });
3041 Перебор — for (FRDGPass* Pass : ParallelPasses)
3043   Вызывает ExecutePass(*RHICmdListPass, Pass)
3046 Вызывает PopPreScopes(*RHICmdListPass, ParallelPasses.Last())
3048 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
3050   Вызывает FRHIBreadcrumbNode::WalkOut(LocalCurrentBreadcrumb)
3053 Вызывает RHICmdListPass->FinishRecording()
```

<a id="sym-1520450"></a>

## FRDGBuilder::SetupParallelExecute::__anonba985da43102::__anonba985da43202

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3032 · function

```
FRDGBuilder::SetupParallelExecute::__anonba985da43102::__anonba985da43202(FCrashContextExtendedWriter& Writer)
```

Лямбда AST · строки 3032–3038

```
3031 Захват лямбды — [RHICmdListPass]
3033 Если (FRHIBreadcrumbNode* CurrentBreadcrumb = RHICmdListPass->GetCurrentBreadcrumbRef())
3035   Объявляет — FString ThreadIDStr = FString::Printf(TEXT("RDGTask_%d"), FPlatformTLS::GetCurrentThreadId());
3036   Вызывает CurrentBreadcrumb->WriteCrashData(Writer, *ThreadIDStr)
```

<a id="sym-1520451"></a>

## FRDGBuilder::SetupDispatchPassExecute

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3068 · function

```
void FRDGBuilder::SetupDispatchPassExecute()
```

AST · строки 3068–3124

```
3070 Если (!DispatchPasses.IsEmpty())
3072   Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::SetupDispatchPassExecute", FColor::Magenta)
3073   Объявляет — FRDGAllocatorScope AllocatorScope(Allocators.Task);
3075   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
3078     Вызывает FRHIBreadcrumbNode::WalkIn(LocalCurrentBreadcrumb)
3081   Перебор — for (FRDGDispatchPass* DispatchPass : DispatchPasses)
3083     Если (DispatchPass->bCulled)
3085       Вызывает DispatchPass->CommandListsEvent.Trigger()
3086       Переходит к следующей итерации — continue;
3089     Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExecutePassBegin(DispatchPass))
3091     Объявляет — FRDGDispatchPassBuilder DispatchPassBuilder(DispatchPass);
3093     Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::BeginExecuteDispatchPass(*DispatchPass))
3095     Вызывает DispatchPass->LaunchDispatchPassTasks(DispatchPassBuilder)
3096     Вызывает DispatchPassBuilder.Finish()
3098     Перебор — for (const UE::Tasks::FTask& Task : DispatchPassBuilder.Prerequisites)
3100       Если (ParallelExecute.TasksAsync)
3102         Вызывает ParallelExecute.TasksAsync->AddPrerequisites(Task)
3104       Иначе
3104         Если (ParallelExecute.TasksAwait)
3106           Вызывает ParallelExecute.TasksAwait->AddPrerequisites(Task)
3108         Иначе
3110           Вызывает Task.Wait()
3114     Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExecutePassEnd(DispatchPass))
3117   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
3119     Вызывает FRHIBreadcrumbNode::WalkOut(LocalCurrentBreadcrumb)
3122   Вызывает DispatchPasses.Empty()
```

<a id="sym-1520452"></a>

## FRDGBuilder::AllocatePooledTextures

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3128 · function

```
void FRDGBuilder::AllocatePooledTextures(FRHICommandListBase & InRHICmdList,TConstArrayView<FCollectResourceOp> Ops)
```

AST · строки 3128–3177

```
3130 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::AllocatePooledTextures", FColor::Magenta)
3131 Объявляет — UE::TScopeLock Lock(GRenderTargetPool.Mutex);
3133 Перебор — for (FCollectResourceOp Op : Ops)
3135   Объявляет — FRDGTexture* Texture = Textures[Op.GetTextureHandle()];
3138   Вызывает check(Texture->Allocation.IsValid() == Texture->bExternal)
3140   Выбор ветви — switch (Op.GetOp())
3142     Ветка FCollectResourceOp::EOp::Allocate
3144       Объявляет — FPooledRenderTarget* RenderTarget = GRenderTargetPool.ScheduleAllocation(InRHICmdList, Texture->Desc, Texture->Name, GetAllocateFences(Texture));
3145       Записывает в Texture->RenderTarget значение RenderTarget
3146       Вызывает SetPooledTextureRHI(Texture, &RenderTarget->PooledTexture)
3148       Выходит из ближайшего цикла или switch — break;
3149     Ветка FCollectResourceOp::EOp::Deallocate
3151       Объявляет — FPooledRenderTarget* RenderTarget = static_cast<FPooledRenderTarget*>(Texture->RenderTarget);
3152       Вызывает GRenderTargetPool.ScheduleDeallocation(RenderTarget, GetDeallocateFences(Texture))
3154       Если (Texture->Allocation && RenderTarget->IsTracked())
3157         Вызывает TRefCountPtr<FPooledRenderTarget>(MoveTemp(Texture->Allocation))
3160       Выходит из ближайшего цикла или switch — break;
3164 Перебор — for (FCollectResourceOp Op : Ops)
3166   Объявляет — FRDGTexture* Texture = Textures[Op.GetTextureHandle()];
3168   Если (!Texture->bSkipLastTransition && !Texture->Allocation)
3170     Объявляет — FPooledRenderTarget* RenderTarget = static_cast<FPooledRenderTarget*>(Texture->RenderTarget);
3171     Вызывает GRenderTargetPool.FinishSchedule(InRHICmdList, RenderTarget, Texture->Name)
3174     Записывает в Texture->Allocation значение RenderTarget
```

<a id="sym-1520453"></a>

## FRDGBuilder::AllocatePooledBuffers

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3179 · function

```
void FRDGBuilder::AllocatePooledBuffers(FRHICommandListBase & InRHICmdList,TConstArrayView<FCollectResourceOp> Ops)
```

AST · строки 3179–3215

```
3181 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::AllocatePooledBuffers", FColor::Magenta)
3182 Объявляет — UE::TScopeLock Lock(GRenderGraphResourcePool.Mutex);
3184 Перебор — for (FCollectResourceOp Op : Ops)
3186   Объявляет — FRDGBuffer* Buffer = Buffers[Op.GetBufferHandle()];
3188   Выбор ветви — switch (Op.GetOp())
3190     Ветка FCollectResourceOp::EOp::Allocate
3192       Объявляет — FRDGPooledBuffer* PooledBuffer = GRenderGraphResourcePool.ScheduleAllocation(InRHICmdList, Buffer->Desc, Buffer->Name, ERDGPooledBufferAlignment::Page, GetAllocateFences(Buffer));
3193       Вызывает SetPooledBufferRHI(Buffer, PooledBuffer)
3195       Выходит из ближайшего цикла или switch — break;
3196     Ветка FCollectResourceOp::EOp::Deallocate
3197       Вызывает GRenderGraphResourcePool.ScheduleDeallocation(Buffer->PooledBuffer, GetDeallocateFences(Buffer))
3198       Записывает в Buffer->Allocation значение nullptr
3199       Выходит из ближайшего цикла или switch — break;
3203 Перебор — for (FCollectResourceOp Op : Ops)
3205   Объявляет — FRDGBuffer* Buffer = Buffers[Op.GetBufferHandle()];
3207   Если (!Buffer->bSkipLastTransition && !Buffer->Allocation)
3209     Вызывает GRenderGraphResourcePool.FinishSchedule(InRHICmdList, Buffer->PooledBuffer)
3212     Записывает в Buffer->Allocation значение Buffer->PooledBuffer
```

<a id="sym-1520454"></a>

## FRDGBuilder::AllocateTransientResources

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3217 · function

```
void FRDGBuilder::AllocateTransientResources(TConstArrayView<FCollectResourceOp> Ops)
```

AST · строки 3217–3313

```
3219 Если (!TransientResourceAllocator)
3221   Завершает вызов без значения
3224 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::AllocateTransientResources", FColor::Magenta)
3225 Вызывает TransientResourceAllocator->SetCreateMode(bParallelCompileEnabled ? ERHITransientResourceCreateMode::Task : ERHITransientResourceCreateMode::Inline)
3227 Объявляет — TArray<TPair<FRDGViewableResource*, FRHITransientResource*>, FRDGArrayAllocator> AllocatedResources;
3228 Вызывает AllocatedResources.Reserve(Ops.Num() / 2)
3230 Перебор — for (FCollectResourceOp Op : Ops)
3232   Выбор ветви — switch (Op.GetOp())
3234     Ветка default
3234       Вызывает checkNoEntry()
3235     Ветка FCollectResourceOp::EOp::Allocate
3237       Если (Op.GetResourceType() == ERDGViewableResourceType::Buffer)
3239         Объявляет — FRDGBuffer* Buffer = Buffers[Op.GetBufferHandle()];
3240         Объявляет — FRHITransientBuffer* TransientBuffer = TransientResourceAllocator->CreateBuffer(Translate(Buffer->Desc), Buffer->Name, GetAllocateFences(Buffer));
3241         Вызывает AllocatedResources.Emplace(Buffer, TransientBuffer)
3242         Записывает в Buffer->TransientBuffer значение TransientBuffer
3243         Записывает в Buffer->AcquirePass значение FRDGPassHandle(TransientBuffer->GetAcquirePass())
3245       Иначе
3247         Объявляет — FRDGTexture* Texture = Textures[Op.GetTextureHandle()];
3248         Объявляет — FRHITransientTexture* TransientTexture = TransientResourceAllocator->CreateTexture(Texture->Desc, Texture->Name, GetAllocateFences(Texture));
3249         Вызывает AllocatedResources.Emplace(Texture, TransientTexture)
3250         Записывает в Texture->TransientTexture значение TransientTexture
3251         Записывает в Texture->AcquirePass значение FRDGPassHandle(TransientTexture->GetAcquirePass())
3254       Выходит из ближайшего цикла или switch — break;
3255     Ветка FCollectResourceOp::EOp::Deallocate
3257       Если (Op.GetResourceType() == ERDGViewableResourceType::Buffer)
3259         Объявляет — FRDGBuffer* Buffer = Buffers[Op.GetBufferHandle()];
3260         Объявляет — FRHITransientBuffer* TransientBuffer = Buffer->TransientBuffer;
3261         Вызывает TransientResourceAllocator->DeallocateMemory(TransientBuffer, GetDeallocateFences(Buffer))
3263       Иначе
3265         Объявляет — FRDGTexture* Texture = Textures[FRDGTextureHandle(Op.ResourceIndex)];
3266         Объявляет — FRHITransientTexture* TransientTexture = Texture->TransientTexture;
3269         Если (Texture->RenderTarget)
3271           Если (!Texture->bExtracted)
3274             Вызывает GRDGTransientResourceAllocator.Release(TRefCountPtr<FRDGTransientRenderTarget>(MoveTemp(Texture->Allocation)), GetDeallocateFences(Texture))
3275             Вызывает SetDiscardPass(Texture, TransientTexture)
3279         Иначе
3281           Вызывает TransientResourceAllocator->DeallocateMemory(TransientTexture, GetDeallocateFences(Texture))
3285       Выходит из ближайшего цикла или switch — break;
3289 Перебор — for (auto [Resource, TransientResource] : AllocatedResources)
3291   Вызывает TransientResource->Finish(RHICmdList)
3293   Если (Resource->Type == ERDGViewableResourceType::Buffer)
3295     Вызывает SetTransientBufferRHI(static_cast<FRDGBuffer*>(Resource), static_cast<FRHITransientBuffer*>(TransientResource))
3297   Иначе
3299     Вызывает check(Resource->Type == ERDGViewableResourceType::Texture)
3300     Объявляет — FRDGTexture* Texture = static_cast<FRDGTexture*>(Resource);
3301     Объявляет — FRHITransientTexture* TransientTexture = static_cast<FRHITransientTexture*>(TransientResource);
3303     Если (Texture->bExtracted)
3305       Вызывает SetExternalPooledRenderTargetRHI(Texture, GRDGTransientResourceAllocator.AllocateRenderTarget(TransientTexture))
3307     Иначе
3309       Вызывает SetTransientTextureRHI(Texture, TransientTexture)
```

<a id="sym-1520455"></a>

## FRDGBuilder::CreateViews

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3315 · function

```
void FRDGBuilder::CreateViews(FRHICommandListBase & InRHICmdList,TConstArrayView<FRDGViewHandle> ViewsToCreate)
```

AST · строки 3315–3327

```
3317 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::CreateViews", FColor::Magenta)
3318 Перебор — for (FRDGViewHandle ViewHandle : ViewsToCreate)
3320   Объявляет — FRDGView* View = Views[ViewHandle];
3322   Если (!View->ResourceRHI)
3324     Вызывает InitViewRHI(InRHICmdList, View)
```

<a id="sym-1520456"></a>

## FRDGBuilder::CreateUniformBuffers

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3329 · function

```
void FRDGBuilder::CreateUniformBuffers(TConstArrayView<FRDGUniformBufferHandle> UniformBuffersToCreate)
```

AST · строки 3329–3341

```
3331 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::CreateUniformBuffers", FColor::Magenta)
3332 Перебор — for (FRDGUniformBufferHandle UniformBufferHandle : UniformBuffersToCreate)
3334   Объявляет — FRDGUniformBuffer* UniformBuffer = UniformBuffers[UniformBufferHandle];
3336   Если (!UniformBuffer->ResourceRHI)
3338     Вызывает UniformBuffer->InitRHI()
```

<a id="sym-1520457"></a>

## FRDGBuilder::PushPreScopes

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3346 · function

```
void FRDGBuilder::PushPreScopes(FRHIComputeCommandList & RHICmdListPass,FRDGPass * FirstPass)
```

AST · строки 3346–3369

```
3352 Объявляет — FRDGScope* Scope = FirstPass->Scope;
3353 Цикл с условием — while (Scope && Scope->CPUFirstPass == FirstPass)
3355   Записывает в Scope значение Scope->Parent
3358 Объявляет — auto Recurse = [&RHICmdListPass](FRDGScope* Current, auto& Recurse) { if (!Current) return; Recurse(Current->Parent, Recurse); Current->BeginCPU(RHICmdListPass, true); };
3368 Вызывает Recurse(Scope, Recurse)
```

<a id="sym-1520458"></a>

## FRDGBuilder::PushPreScopes::__anonba985da43302

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3359 · function

```
FRDGBuilder::PushPreScopes::__anonba985da43302(FRDGScope* Current, auto& Recurse)
```

Лямбда AST · строки 3359–3366

```
3358 Захват лямбды — [&RHICmdListPass]
3360 Если (!Current)
3361   Завершает вызов без значения
3363 Вызывает Recurse(Current->Parent, Recurse)
3365 Вызывает Current->BeginCPU(RHICmdListPass, true)
```

<a id="sym-1520459"></a>

## FRDGBuilder::PushPassScopes

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3371 · function

```
void FRDGBuilder::PushPassScopes(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

AST · строки 3371–3390

```
3373 Объявляет — auto Recurse = [Pass, &RHICmdListPass](FRDGScope* Current, auto& Recurse) { if (!Current) return; bool bBeginCPU = Pass == Current->CPUFirstPass; bool bBeginGPU = Pass == Current->GPUFirstPass[Pass->Pipeline]; if (!(bBeginCPU || bBeginGPU)) return; Recurse(Current->Parent, Recurse); if (bBeginCPU) { Current->BeginCPU(RHICmdListPass, false); } if (bBeginGPU) { Current->BeginGPU(RHICmdListPass); } };
3389 Вызывает Recurse(Pass->Scope, Recurse)
```

<a id="sym-1520460"></a>

## FRDGBuilder::PushPassScopes::__anonba985da43402

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3374 · function

```
FRDGBuilder::PushPassScopes::__anonba985da43402(FRDGScope* Current, auto& Recurse)
```

Лямбда AST · строки 3374–3388

```
3373 Захват лямбды — [Pass, &RHICmdListPass]
3375 Если (!Current)
3376   Завершает вызов без значения
3378 Объявляет — bool bBeginCPU = Pass == Current->CPUFirstPass;
3379 Объявляет — bool bBeginGPU = Pass == Current->GPUFirstPass[Pass->Pipeline];
3381 Если (!(bBeginCPU || bBeginGPU))
3382   Завершает вызов без значения
3384 Вызывает Recurse(Current->Parent, Recurse)
3386 Если (bBeginCPU)
3386   Вызывает Current->BeginCPU(RHICmdListPass, false)
3387 Если (bBeginGPU)
3387   Вызывает Current->BeginGPU(RHICmdListPass)
```

<a id="sym-1520461"></a>

## FRDGBuilder::PopPassScopes

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3392 · function

```
void FRDGBuilder::PopPassScopes(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

AST · строки 3392–3405

```
3394 Цикл — for (FRDGScope* Current = Pass->Scope; Current; Current = Current->Parent)
3396   Объявляет — bool bEndCPU = Pass == Current->CPULastPass;
3397   Объявляет — bool bEndGPU = Pass == Current->GPULastPass[Pass->Pipeline];
3399   Если (!(bEndCPU || bEndGPU))
3400     Выходит из ближайшего цикла или switch — break;
3402   Если (bEndGPU)
3402     Вызывает Current->EndGPU(RHICmdListPass)
3403   Если (bEndCPU)
3403     Вызывает Current->EndCPU(RHICmdListPass, false)
```

<a id="sym-1520462"></a>

## FRDGBuilder::PopPreScopes

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3408 · function

```
void FRDGBuilder::PopPreScopes(FRHIComputeCommandList & RHICmdListPass,FRDGPass * LastPass)
```

AST · строки 3408–3422

```
3411 Объявляет — FRDGScope* Scope = LastPass->Scope;
3412 Цикл с условием — while (Scope && Scope->CPULastPass == LastPass)
3414   Записывает в Scope значение Scope->Parent
3417 Цикл с условием — while (Scope)
3419   Вызывает Scope->EndCPU(RHICmdListPass, true)
3420   Записывает в Scope значение Scope->Parent
```

<a id="sym-1520463"></a>

## FRDGBuilder::ExecutePassPrologue

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3424 · function

```
void FRDGBuilder::ExecutePassPrologue(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

AST · строки 3424–3455

```
3426 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE_CONDITIONAL(RDGBuilder_ExecutePassPrologue, GRDGVerboseCSVStats != 0)
3428 Если (!IsImmediateMode())
3430   Вызывает PushPassScopes(RHICmdListPass, Pass)
3433 Объявляет — const ERDGPassFlags PassFlags = Pass->Flags;
3434 Объявляет — const ERHIPipeline PassPipeline = Pass->Pipeline;
3436 Если (Pass->PrologueBarriersToBegin)
3438   Вызывает Pass->PrologueBarriersToBegin->Submit(RHICmdListPass, PassPipeline)
3441 Если (Pass->PrologueBarriersToEnd)
3443   Вызывает Pass->PrologueBarriersToEnd->Submit(RHICmdListPass, PassPipeline)
3446 Если (EnumHasAnyFlags(PassFlags, ERDGPassFlags::Raster))
3448   Если (!EnumHasAnyFlags(PassFlags, ERDGPassFlags::SkipRenderPass) && !Pass->SkipRenderPassBegin())
3450     Вызывает static_cast<FRHICommandList&>(RHICmdListPass).BeginRenderPass(Pass->GetParameters().GetRenderPassInfo(), Pass->GetName())
3454 Вызывает BeginUAVOverlap(Pass, RHICmdListPass)
```

<a id="sym-1520464"></a>

## FRDGBuilder::ExecutePassEpilogue

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3457 · function

```
void FRDGBuilder::ExecutePassEpilogue(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

AST · строки 3457–3509

```
3459 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE_CONDITIONAL(RDGBuilder_ExecutePassEpilogue, GRDGVerboseCSVStats != 0)
3461 Вызывает EndUAVOverlap(Pass, RHICmdListPass)
3463 Объявляет — const ERDGPassFlags PassFlags = Pass->Flags;
3464 Объявляет — const ERHIPipeline PassPipeline = Pass->Pipeline;
3465 Объявляет — const FRDGParameterStruct PassParameters = Pass->GetParameters();
3467 Если (EnumHasAnyFlags(PassFlags, ERDGPassFlags::Raster) && !EnumHasAnyFlags(PassFlags, ERDGPassFlags::SkipRenderPass) && !Pass->SkipRenderPassEnd())
3469   Вызывает static_cast<FRHICommandList&>(RHICmdListPass).EndRenderPass()
3472 Объявляет — FRDGTransitionQueue Transitions;
3474 Если (Pass->EpilogueBarriersToBeginForGraphics)
3476   Вызывает Pass->EpilogueBarriersToBeginForGraphics->Submit(RHICmdListPass, PassPipeline, Transitions)
3479 Если (Pass->EpilogueBarriersToBeginForAsyncCompute)
3481   Вызывает Pass->EpilogueBarriersToBeginForAsyncCompute->Submit(RHICmdListPass, PassPipeline, Transitions)
3484 Если (Pass->EpilogueBarriersToBeginForAll)
3486   Вызывает Pass->EpilogueBarriersToBeginForAll->Submit(RHICmdListPass, PassPipeline, Transitions)
3489 Перебор — for (FRDGBarrierBatchBegin* BarriersToBegin : Pass->SharedEpilogueBarriersToBegin)
3491   Вызывает BarriersToBegin->Submit(RHICmdListPass, PassPipeline, Transitions)
3494 Если (!Transitions.IsEmpty())
3496   Вызывает RHICmdListPass.BeginTransitions(Transitions)
3499 Если (Pass->EpilogueBarriersToEnd)
3501   Вызывает Pass->EpilogueBarriersToEnd->Submit(RHICmdListPass, PassPipeline)
3505 Если (!IsImmediateMode())
3507   Вызывает PopPassScopes(RHICmdListPass, Pass)
```

<a id="sym-1520465"></a>

## FRDGBuilder::ExecutePass

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3511 · function

```
void FRDGBuilder::ExecutePass(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

AST · строки 3511–3528

```
3513 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::BeginExecuteRDGPass(*Pass, RHICmdListPass))
3518 Вызывает SCOPED_GPU_MASK(RHICmdListPass, Pass->GPUMask)
3519 Вызывает RHICmdListPass.SwitchPipeline(Pass->Pipeline)
3521 Вызывает ExecutePassPrologue(RHICmdListPass, Pass)
3523 Вызывает Pass->Execute(RHICmdListPass)
3525 Вызывает ExecutePassEpilogue(RHICmdListPass, Pass)
3527 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::EndExecuteRDGPass(*Pass))
```

<a id="sym-1520466"></a>

## FRDGBuilder::ExecuteSerialPass

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3530 · function

```
void FRDGBuilder::ExecuteSerialPass(FRHIComputeCommandList & RHICmdListPass,FRDGPass * Pass)
```

AST · строки 3530–3576

```
3532 Ветка препроцессора — #if RDG_ENABLE_DEBUG
3533   Вызывает UserValidation.ValidateExecutePassBegin(Pass)
3535   Если (Pass->PrologueBarriersToBegin)
3537     Вызывает BarrierValidation.ValidateBarrierBatchBegin(Pass, *Pass->PrologueBarriersToBegin)
3540   Если (Pass->PrologueBarriersToEnd)
3542     Вызывает BarrierValidation.ValidateBarrierBatchEnd(Pass, *Pass->PrologueBarriersToEnd)
3546 Вызывает ExecutePass(RHICmdListPass, Pass)
3548 Ветка препроцессора — #if RDG_ENABLE_DEBUG
3549   Если (Pass->EpilogueBarriersToBeginForGraphics)
3551     Вызывает BarrierValidation.ValidateBarrierBatchBegin(Pass, *Pass->EpilogueBarriersToBeginForGraphics)
3554   Если (Pass->EpilogueBarriersToBeginForAsyncCompute)
3556     Вызывает BarrierValidation.ValidateBarrierBatchBegin(Pass, *Pass->EpilogueBarriersToBeginForAsyncCompute)
3559   Если (Pass->EpilogueBarriersToBeginForAll)
3561     Вызывает BarrierValidation.ValidateBarrierBatchBegin(Pass, *Pass->EpilogueBarriersToBeginForAll)
3564   Перебор — for (FRDGBarrierBatchBegin* BarriersToBegin : Pass->SharedEpilogueBarriersToBegin)
3566     Вызывает BarrierValidation.ValidateBarrierBatchBegin(Pass, *BarriersToBegin)
3569   Если (Pass->EpilogueBarriersToEnd)
3571     Вызывает BarrierValidation.ValidateBarrierBatchEnd(Pass, *Pass->EpilogueBarriersToEnd)
3574   Вызывает UserValidation.ValidateExecutePassEnd(Pass)
```

<a id="sym-1520467"></a>

## FRDGBuilder::FinalizeDescs

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3580 · function

```
void FRDGBuilder::FinalizeDescs()
```

AST · строки 3580–3588

```
3582 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::FinalizeDescs", FColor::Magenta)
3583 Перебор — for (FRDGBuffer* Buffer : NumElementsCallbackBuffers)
3585   Вызывает Buffer->FinalizeDesc()
3587 Вызывает NumElementsCallbackBuffers.Empty()
```

<a id="sym-1520468"></a>

## FRDGBuilder::CollectAllocations

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3590 · function

```
void FRDGBuilder::CollectAllocations(FCollectResourceContext & Context,FRDGPass * Pass)
```

AST · строки 3590–3630

```
3592 Перебор — for (FRDGPass* PassToBegin : Pass->ResourcesToBegin)
3594   Перебор — for (FRDGPass::FTextureState& PassState : PassToBegin->TextureStates)
3596     Вызывает CollectAllocateTexture(Context, Pass->Pipeline, Pass->Handle, PassState.Texture)
3599   Перебор — for (FRDGPass::FBufferState& PassState : PassToBegin->BufferStates)
3601     Вызывает CollectAllocateBuffer(Context, Pass->Pipeline, Pass->Handle, PassState.Buffer)
3604   Если (!IsImmediateMode())
3606     Перебор — for (FRDGUniformBufferHandle UniformBufferHandle : PassToBegin->UniformBuffers)
3608       Если (auto BitRef = Context.UniformBufferMap[UniformBufferHandle]; BitRef)
3610         Вызывает Context.UniformBuffers.Add(UniformBufferHandle)
3611         Записывает в BitRef значение false
3615     Перебор — for (FRDGViewHandle ViewHandle : PassToBegin->Views)
3617       Если (auto BitRef = Context.ViewMap[ViewHandle]; BitRef)
3619         Вызывает Context.Views.Add(ViewHandle)
3620         Записывает в BitRef значение false
3624   Иначе
3626     Записывает в Context.UniformBuffers значение PassToBegin->UniformBuffers
3627     Записывает в Context.Views значение PassToBegin->Views
```

<a id="sym-1520469"></a>

## FRDGBuilder::CollectDeallocations

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3632 · function

```
void FRDGBuilder::CollectDeallocations(FCollectResourceContext & Context,FRDGPass * Pass)
```

AST · строки 3632–3646

```
3634 Перебор — for (FRDGPass* PassToEnd : Pass->ResourcesToEnd)
3636   Перебор — for (FRDGPass::FTextureState& PassState : PassToEnd->TextureStates)
3638     Вызывает CollectDeallocateTexture(Context, Pass->Pipeline, Pass->Handle, PassState.Texture, PassState.ReferenceCount)
3641   Перебор — for (FRDGPass::FBufferState& PassState : PassToEnd->BufferStates)
3643     Вызывает CollectDeallocateBuffer(Context, Pass->Pipeline, Pass->Handle, PassState.Buffer, PassState.ReferenceCount)
```

<a id="sym-1520470"></a>

## FRDGBuilder::CollectAllocateTexture

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3648 · function

```
void FRDGBuilder::CollectAllocateTexture(FCollectResourceContext & Context,ERHIPipeline PassPipeline,FRDGPassHandle PassHandle,FRDGTextureRef Texture)
```

AST · строки 3648–3687

```
3650 Вызывает check(Texture->ReferenceCount > 0 || Texture->bExternal || IsImmediateMode())
3652 Ветка препроцессора — #if RDG_ENABLE_DEBUG
3654   Объявляет — FRDGPass* Pass = Passes[PassHandle];
3657   Вызывает checkf(GetPrologueBarrierPassHandle(PassHandle) == PassHandle, TEXT("Cannot begin a resource within a merged render pass. Pass (Handle: %d, Name: %s), Resource %s"), PassHandle.GetIndex(), Pass->GetName(), Texture->Name)
3662 Если (Texture->FirstPass.IsNull())
3664   Записывает в Texture->FirstPass значение PassHandle
3667 Если (Texture->bCollectForAllocate)
3669   Записывает в Texture->bCollectForAllocate значение false
3670   Вызывает check(!Texture->ResourceRHI)
3672   Объявляет — const FCollectResourceOp AllocateOp = FCollectResourceOp::Allocate(Texture->Handle);
3674   Если (Texture->bTransient)
3676     Вызывает Context.TransientResources.Emplace(AllocateOp)
3678     Ветка препроцессора — #if RDG_STATS
3679       Операция — GRDGStatTransientTextureCount++
3682   Иначе
3684     Вызывает Context.PooledTextures.Emplace(AllocateOp)
```

<a id="sym-1520471"></a>

## FRDGBuilder::CollectDeallocateTexture

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3689 · function

```
void FRDGBuilder::CollectDeallocateTexture(FCollectResourceContext & Context,ERHIPipeline PassPipeline,FRDGPassHandle PassHandle,FRDGTexture * Texture,uint32 ReferenceCount)
```

AST · строки 3689–3713

```
3691 Вызывает check(!IsImmediateMode())
3692 Вызывает check(Texture->ReferenceCount != FRDGViewableResource::DeallocatedReferenceCount)
3693 Вызывает check(Texture->ReferenceCount >= ReferenceCount)
3694 Обновляет Texture->ReferenceCount операцией -= с ReferenceCount
3695 Записывает в Texture->LastPasses[PassPipeline] значение PassHandle
3697 Если (Texture->ReferenceCount == 0)
3699   Вызывает check(!Texture->bCollectForAllocate)
3700   Объявляет — const FCollectResourceOp DeallocateOp = FCollectResourceOp::Deallocate(Texture->Handle);
3702   Если (Texture->bTransient)
3704     Вызывает Context.TransientResources.Emplace(DeallocateOp)
3706   Иначе
3708     Вызывает Context.PooledTextures.Emplace(DeallocateOp)
3711   Записывает в Texture->ReferenceCount значение FRDGViewableResource::DeallocatedReferenceCount
```

<a id="sym-1520472"></a>

## FRDGBuilder::CollectAllocateBuffer

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3715 · function

```
void FRDGBuilder::CollectAllocateBuffer(FCollectResourceContext & Context,ERHIPipeline PassPipeline,FRDGPassHandle PassHandle,FRDGBuffer * Buffer)
```

AST · строки 3715–3754

```
3717 Вызывает check(Buffer->ReferenceCount > 0 || IsImmediateMode())
3719 Ветка препроцессора — #if RDG_ENABLE_DEBUG
3721   Объявляет — const FRDGPass* Pass = Passes[PassHandle];
3724   Вызывает checkf(GetPrologueBarrierPassHandle(PassHandle) == PassHandle, TEXT("Cannot begin a resource within a merged render pass. Pass (Handle: %d, Name: %s), Resource %s"), PassHandle.GetIndex(), Pass->GetName(), Buffer->Name)
3729 Если (Buffer->FirstPass.IsNull())
3731   Записывает в Buffer->FirstPass значение PassHandle
3734 Если (Buffer->bCollectForAllocate)
3736   Записывает в Buffer->bCollectForAllocate значение false
3737   Вызывает check(!Buffer->ResourceRHI)
3739   Объявляет — const FCollectResourceOp AllocateOp = FCollectResourceOp::Allocate(Buffer->Handle);
3741   Если (Buffer->bTransient)
3743     Вызывает Context.TransientResources.Emplace(AllocateOp)
3745     Ветка препроцессора — #if RDG_STATS
3746       Операция — GRDGStatTransientBufferCount++
3749   Иначе
3751     Вызывает Context.PooledBuffers.Emplace(AllocateOp)
```

<a id="sym-1520473"></a>

## FRDGBuilder::CollectDeallocateBuffer

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3756 · function

```
void FRDGBuilder::CollectDeallocateBuffer(FCollectResourceContext & Context,ERHIPipeline PassPipeline,FRDGPassHandle PassHandle,FRDGBuffer * Buffer,uint32 ReferenceCount)
```

AST · строки 3756–3779

```
3758 Вызывает check(!IsImmediateMode())
3759 Вызывает check(Buffer->ReferenceCount != FRDGViewableResource::DeallocatedReferenceCount)
3760 Вызывает check(Buffer->ReferenceCount >= ReferenceCount)
3761 Обновляет Buffer->ReferenceCount операцией -= с ReferenceCount
3762 Записывает в Buffer->LastPasses[PassPipeline] значение PassHandle
3764 Если (Buffer->ReferenceCount == 0)
3766   Объявляет — const FCollectResourceOp DeallocateOp = FCollectResourceOp::Deallocate(Buffer->Handle);
3768   Если (Buffer->bTransient)
3770     Вызывает Context.TransientResources.Emplace(DeallocateOp)
3772   Иначе
3774     Вызывает Context.PooledBuffers.Emplace(DeallocateOp)
3777   Записывает в Buffer->ReferenceCount значение FRDGViewableResource::DeallocatedReferenceCount
```

<a id="sym-1520474"></a>

## FRDGBuilder::CompilePassBarriers

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3783 · function

```
void FRDGBuilder::CompilePassBarriers()
```

AST · строки 3783–3870

```
3790 Вызывает SCOPED_NAMED_EVENT(CompileBarriers, FColor::Emerald)
3791 Объявляет — FRDGAllocatorScope AllocatorScope(Allocators.Transition);
3793 Цикл — for (FRDGPassHandle PassHandle = GetProloguePassHandle() + 1; PassHandle < GetEpiloguePassHandle(); ++PassHandle)
3795   Объявляет — FRDGPass* Pass = Passes[PassHandle];
3797   Если (Pass->bCulled)
3799     Переходит к следующей итерации — continue;
3802   Если (!Pass->NumTransitionsToReserve)
3804     Записывает в Pass->NumTransitionsToReserve значение Pass->TextureStates.Num() + Pass->BufferStates.Num()
3807   Объявляет — const ERHIPipeline PassPipeline = Pass->Pipeline;
3809   Объявляет — const auto MergeSubresourceStates = [&](ERDGViewableResourceType ResourceType, FRDGSubresourceState*& PassMergeState, FRDGSubresourceState*& ResourceMergeState, FRDGSubresourceState* PassState) { if (!ResourceMergeState || !FRDGSubresourceState::IsMergeAllowed(ResourceType, *ResourceMergeState, *PassState)) { // Use the new pass state as the merge state for future passes. ResourceMergeState = PassState; } else { // Merge the pass state into the merged state. ResourceMergeState->Access |= PassState->Access; // If multiple reserved commits were requested, take the latest. if (PassState->ReservedCommitHandle.IsValid()) { ResourceMergeState->ReservedCommitHandle = PassState->ReservedCommitHandle; } FRDGPassHandle& FirstPassHandle = ResourceMergeState->FirstPass[PassPipeline]; if (FirstPassHandle.IsNull()) { FirstPassHandle = PassHandle; } ResourceMergeState->LastPass[PassPipeline] = PassHandle; } PassMergeState = ResourceMergeState; };
3840   Перебор — for (auto& PassState : Pass->TextureStates)
3842     Объявляет — FRDGTexture* Texture = PassState.Texture;
3844     Ветка препроцессора — #if RDG_STATS
3845       Обновляет GRDGStatTextureReferenceCount операцией += с PassState.ReferenceCount
3848     Цикл — for (int32 Index = 0; Index < PassState.State.Num(); ++Index)
3850       Если (!PassState.State[Index])
3852         Переходит к следующей итерации — continue;
3855       Вызывает MergeSubresourceStates(ERDGViewableResourceType::Texture, PassState.MergeState[Index], Texture->MergeState[Index], PassState.State[Index])
3859   Перебор — for (auto& PassState : Pass->BufferStates)
3861     Объявляет — FRDGBuffer* Buffer = PassState.Buffer;
3863     Ветка препроцессора — #if RDG_STATS
3864       Обновляет GRDGStatBufferReferenceCount операцией += с PassState.ReferenceCount
3867     Вызывает MergeSubresourceStates(ERDGViewableResourceType::Buffer, PassState.MergeState, Buffer->MergeState, &PassState.State)
```

<a id="sym-1520475"></a>

## FRDGBuilder::CompilePassBarriers::__anonba985da43502

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3810 · function

```
FRDGBuilder::CompilePassBarriers::__anonba985da43502(ERDGViewableResourceType ResourceType, FRDGSubresourceState*& PassMergeState, FRDGSubresourceState*& ResourceMergeState, FRDGSubresourceState* PassState)
```

Лямбда AST · строки 3810–3838

```
3809 Захват лямбды — [&]
3811 Если (!ResourceMergeState || !FRDGSubresourceState::IsMergeAllowed(ResourceType, *ResourceMergeState, *PassState))
3814   Записывает в ResourceMergeState значение PassState
3816 Иначе
3819   Обновляет ResourceMergeState->Access операцией |= с PassState->Access
3822   Если (PassState->ReservedCommitHandle.IsValid())
3824     Записывает в ResourceMergeState->ReservedCommitHandle значение PassState->ReservedCommitHandle
3827   Объявляет — FRDGPassHandle& FirstPassHandle = ResourceMergeState->FirstPass[PassPipeline];
3829   Если (FirstPassHandle.IsNull())
3831     Записывает в FirstPassHandle значение PassHandle
3834   Записывает в ResourceMergeState->LastPass[PassPipeline] значение PassHandle
3837 Записывает в PassMergeState значение ResourceMergeState
```

<a id="sym-1520476"></a>

## FRDGBuilder::CollectPassBarriers

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3872 · function

```
void FRDGBuilder::CollectPassBarriers()
```

AST · строки 3872–3883

```
3874 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::CollectBarriers", FColor::Magenta)
3875 Вызывает SCOPE_CYCLE_COUNTER(STAT_RDG_CollectBarriersTime)
3876 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE_CONDITIONAL(RDG_CollectBarriers, GRDGVerboseCSVStats != 0)
3877 Объявляет — FRDGAllocatorScope AllocatorScope(Allocators.Transition);
3879 Цикл — for (FRDGPassHandle PassHandle = GetProloguePassHandle() + 1; PassHandle < GetEpiloguePassHandle(); ++PassHandle)
3881   Вызывает CollectPassBarriers(PassHandle)
```

<a id="sym-1520477"></a>

## FRDGBuilder::CollectPassBarriers

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3885 · function

```
void FRDGBuilder::CollectPassBarriers(FRDGPassHandle PassHandle)
```

AST · строки 3885–3928

```
3887 Объявляет — FRDGPass* Pass = Passes[PassHandle];
3889 Если (Pass->bCulled || Pass->bEmptyParameters)
3891   Завершает вызов без значения
3895 Перебор — for (auto& PassState : Pass->TextureStates)
3897   Объявляет — FRDGTexture* Texture = PassState.Texture;
3899   Вызывает AddTextureTransition(PassState.Texture, Texture->State, PassState.MergeState, [Texture] (FRDGSubresourceState* StateAfter, int32 SubresourceIndex) { if (!Texture->FirstState[SubresourceIndex]) { Texture->FirstState[SubresourceIndex] = StateAfter; return IsImmediateMode(); } return true; })
3909   Вызывает IF_RDG_ENABLE_TRACE(Trace.AddTexturePassDependency(Texture, Pass))
3912 Перебор — for (auto& PassState : Pass->BufferStates)
3914   Объявляет — FRDGBuffer* Buffer = PassState.Buffer;
3916   Вызывает AddBufferTransition(PassState.Buffer, Buffer->State, PassState.MergeState, [Buffer] (FRDGSubresourceState* StateAfter) { if (!Buffer->FirstState) { Buffer->FirstState = StateAfter; return IsImmediateMode(); } return true; })
3926   Вызывает IF_RDG_ENABLE_TRACE(Trace.AddBufferPassDependency(Buffer, Pass))
```

<a id="sym-1520478"></a>

## FRDGBuilder::CollectPassBarriers::__anonba985da43602

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3900 · function

```
FRDGBuilder::CollectPassBarriers::__anonba985da43602(FRDGSubresourceState* StateAfter, int32 SubresourceIndex)
```

Лямбда AST · строки 3900–3907

```
3899 Захват лямбды — [Texture]
3901 Если (!Texture->FirstState[SubresourceIndex])
3903   Записывает в Texture->FirstState[SubresourceIndex] значение StateAfter
3904   Возвращает IsImmediateMode()
3906 Возвращает true
```

<a id="sym-1520479"></a>

## FRDGBuilder::CollectPassBarriers::__anonba985da43702

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3917 · function

```
FRDGBuilder::CollectPassBarriers::__anonba985da43702(FRDGSubresourceState* StateAfter)
```

Лямбда AST · строки 3917–3924

```
3916 Захват лямбды — [Buffer]
3918 Если (!Buffer->FirstState)
3920   Записывает в Buffer->FirstState значение StateAfter
3921   Возвращает IsImmediateMode()
3923 Возвращает true
```

<a id="sym-1520480"></a>

## FRDGBuilder::CreatePassBarriers

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3930 · function

```
void FRDGBuilder::CreatePassBarriers()
```

AST · строки 3930–3981

```
3932 Операция — struct FTaskContext { TArray<FRHITransitionInfo, FConcurrentLinearArrayAllocator> Transitions; }
3937 Объявляет — const auto CreateTransition = [this] (FTaskContext& Context, FRDGBarrierBatchBegin* BeginBatch) { Context.Transitions.Reset(BeginBatch->Transitions.Num()); for (FRDGTransitionInfo InfoRDG : BeginBatch->Transitions) { FRHITransitionInfo& InfoRHI = Context.Transitions.Emplace_GetRef(); InfoRHI.AccessBefore = (ERHIAccess)InfoRDG.AccessBefore; InfoRHI.AccessAfter = (ERHIAccess)InfoRDG.AccessAfter; InfoRHI.Flags = (EResourceTransitionFlags)InfoRDG.ResourceTransitionFlags; if ((ERDGViewableResourceType)InfoRDG.ResourceType == ERDGViewableResourceType::Texture) { InfoRHI.Resource = Textures[FRDGTextureHandle(InfoRDG.ResourceHandle)]->ResourceRHI; InfoRHI.Type = FRHITransitionInfo::EType::Texture; InfoRHI.ArraySlice = InfoRDG.Texture.ArraySlice; InfoRHI.MipIndex = InfoRDG.Texture.MipIndex; InfoRHI.PlaneSlice = InfoRDG.Texture.PlaneSlice; } else { FRDGBuffer* Buffer = Buffers[FRDGBufferHandle(InfoRDG.ResourceHandle)]; InfoRHI.Resource = Buffer->ResourceRHI; InfoRHI.Type = FRHITransitionInfo::EType::Buffer; if (InfoRDG.Buffer.CommitSize > 0) { InfoRHI.CommitInfo.Emplace(InfoRDG.Buffer.CommitSize); } } } BeginBatch->CreateTransition(Context.Transitions); };
3973 Объявляет — TArray<FTaskContext, TInlineAllocator<1, FRDGArrayAllocator>> TaskContexts;
3974 Вызывает ParallelForWithTaskContext(TEXT("FRDGBuilder::CreatePassBarriers"), TaskContexts, TransitionCreateQueue.Num(), 1, [&](FTaskContext& TaskContext, int32 Index) { CreateTransition(TaskContext, TransitionCreateQueue[Index]); }, bParallelCompileEnabled ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
3980 Вызывает TransitionCreateQueue.Reset()
```

<a id="sym-1520481"></a>

## FRDGBuilder::CreatePassBarriers::__anonba985da43802

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3938 · function

```
FRDGBuilder::CreatePassBarriers::__anonba985da43802(FTaskContext& Context, FRDGBarrierBatchBegin* BeginBatch)
```

Лямбда AST · строки 3938–3971

```
3937 Захват лямбды — [this]
3939 Вызывает Context.Transitions.Reset(BeginBatch->Transitions.Num())
3941 Перебор — for (FRDGTransitionInfo InfoRDG : BeginBatch->Transitions)
3943   Объявляет — FRHITransitionInfo& InfoRHI = Context.Transitions.Emplace_GetRef();
3944   Записывает в InfoRHI.AccessBefore значение (ERHIAccess)InfoRDG.AccessBefore
3945   Записывает в InfoRHI.AccessAfter значение (ERHIAccess)InfoRDG.AccessAfter
3946   Записывает в InfoRHI.Flags значение (EResourceTransitionFlags)InfoRDG.ResourceTransitionFlags
3948   Если ((ERDGViewableResourceType)InfoRDG.ResourceType == ERDGViewableResourceType::Texture)
3950     Записывает в InfoRHI.Resource значение Textures[FRDGTextureHandle(InfoRDG.ResourceHandle)]->ResourceRHI
3951     Записывает в InfoRHI.Type значение FRHITransitionInfo::EType::Texture
3952     Записывает в InfoRHI.ArraySlice значение InfoRDG.Texture.ArraySlice
3953     Записывает в InfoRHI.MipIndex значение InfoRDG.Texture.MipIndex
3954     Записывает в InfoRHI.PlaneSlice значение InfoRDG.Texture.PlaneSlice
3956   Иначе
3958     Объявляет — FRDGBuffer* Buffer = Buffers[FRDGBufferHandle(InfoRDG.ResourceHandle)];
3960     Записывает в InfoRHI.Resource значение Buffer->ResourceRHI
3961     Записывает в InfoRHI.Type значение FRHITransitionInfo::EType::Buffer
3963     Если (InfoRDG.Buffer.CommitSize > 0)
3965       Вызывает InfoRHI.CommitInfo.Emplace(InfoRDG.Buffer.CommitSize)
3970 Вызывает BeginBatch->CreateTransition(Context.Transitions)
```

<a id="sym-1520482"></a>

## FRDGBuilder::CreatePassBarriers::__anonba985da43902

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3975 · function

```
FRDGBuilder::CreatePassBarriers::__anonba985da43902(FTaskContext& TaskContext, int32 Index)
```

Лямбда AST · строки 3975–3978

```
3974 Захват лямбды — [&]
3976 Вызывает CreateTransition(TaskContext, TransitionCreateQueue[Index])
```

<a id="sym-1520483"></a>

## FRDGBuilder::FinalizeResources

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3985 · function

```
void FRDGBuilder::FinalizeResources()
```

AST · строки 3985–4043

```
3987 Вызывает SCOPED_NAMED_EVENT_TEXT("FRDGBuilder::FinalizeResources", FColor::Magenta)
3988 Объявляет — FRDGAllocatorScope AllocatorScope(Allocators.Transition);
3991 Вызывает SCOPED_NAMED_EVENT_TEXT("Textures", FColor::Magenta)
3992 Вызывает Textures.Enumerate([&](FRDGTextureRef Texture) { if (Texture->FirstPass.IsValid()) { if (!IsImmediateMode()) { AddFirstTextureTransition(Texture); } if (!Texture->bSkipLastTransition) { AddLastTextureTransition(Texture); } } if (Texture->Allocation) { ActivePooledTextures.Emplace(MoveTemp(Texture->Allocation)); } })
4015 Вызывает SCOPED_NAMED_EVENT_TEXT("Buffers", FColor::Magenta)
4016 Вызывает Buffers.Enumerate([&](FRDGBufferRef Buffer) { if (Buffer->FirstPass.IsValid()) { if (!IsImmediateMode()) { AddFirstBufferTransition(Buffer); } if (!Buffer->bSkipLastTransition) { AddLastBufferTransition(Buffer); } } else if (Buffer->PendingCommitSize != 0) { AddCulledReservedCommitTransition(Buffer); } if (Buffer->Allocation) { ActivePooledBuffers.Emplace(MoveTemp(Buffer->Allocation)); } })
4042 Вызывает CreatePassBarriers()
```

<a id="sym-1520484"></a>

## FRDGBuilder::FinalizeResources::__anonba985da43a02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 3993 · function

```
FRDGBuilder::FinalizeResources::__anonba985da43a02(FRDGTextureRef Texture)
```

Лямбда AST · строки 3993–4011

```
3992 Захват лямбды — [&]
3994 Если (Texture->FirstPass.IsValid())
3996   Если (!IsImmediateMode())
3998     Вызывает AddFirstTextureTransition(Texture)
4001   Если (!Texture->bSkipLastTransition)
4003     Вызывает AddLastTextureTransition(Texture)
4007 Если (Texture->Allocation)
4009   Вызывает ActivePooledTextures.Emplace(MoveTemp(Texture->Allocation))
```

<a id="sym-1520485"></a>

## FRDGBuilder::FinalizeResources::__anonba985da43b02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4017 · function

```
FRDGBuilder::FinalizeResources::__anonba985da43b02(FRDGBufferRef Buffer)
```

Лямбда AST · строки 4017–4039

```
4016 Захват лямбды — [&]
4018 Если (Buffer->FirstPass.IsValid())
4020   Если (!IsImmediateMode())
4022     Вызывает AddFirstBufferTransition(Buffer)
4025   Если (!Buffer->bSkipLastTransition)
4027     Вызывает AddLastBufferTransition(Buffer)
4030 Иначе
4030   Если (Buffer->PendingCommitSize != 0)
4032     Вызывает AddCulledReservedCommitTransition(Buffer)
4035 Если (Buffer->Allocation)
4037   Вызывает ActivePooledBuffers.Emplace(MoveTemp(Buffer->Allocation))
```

<a id="sym-1520486"></a>

## FRDGBuilder::AddFirstTextureTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4045 · function

```
void FRDGBuilder::AddFirstTextureTransition(FRDGTexture * Texture)
```

AST · строки 4045–4092

```
4047 Вызывает check(!IsImmediateMode())
4048 Вызывает check(Texture->HasRHI())
4050 Объявляет — FRDGTextureSubresourceState* StateBefore = &ScratchTextureState;
4051 Объявляет — FRDGSubresourceState& SubresourceStateBefore = *AllocSubresource(FRDGSubresourceState(ERHIPipeline::Graphics, GetProloguePassHandle()));
4053 Если (Texture->PreviousOwner.IsValid())
4056   Записывает в StateBefore значение &Textures[Texture->PreviousOwner]->State
4058   Цикл — for (int32 Index = 0; Index < Texture->FirstState.Num(); ++Index)
4061     Если (!Texture->FirstState[Index])
4063       Записывает в Texture->State[Index] значение (*StateBefore)[Index]
4066     Иначе
4066       Если (!(*StateBefore)[Index])
4068         Записывает в (*StateBefore)[Index] значение &SubresourceStateBefore
4072 Иначе
4074   Если (Texture->AcquirePass.IsValid())
4076     Вызывает AddAliasingTransition(Texture->AcquirePass, Texture->FirstPass, Texture, FRHITransientAliasingInfo::Acquire(Texture->GetRHI(), Texture->AliasingOverlaps))
4078     Вызывает SubresourceStateBefore.SetPass(GetPassPipeline(Texture->AcquirePass), Texture->AcquirePass)
4079     Записывает в SubresourceStateBefore.Access значение ERHIAccess::Discard
4081   Иначе
4081     Если (!Texture->bSplitFirstTransition)
4083       Вызывает SubresourceStateBefore.SetPass(GetPassPipeline(Texture->FirstPass), Texture->FirstPass)
4086   Вызывает InitTextureSubresources(*StateBefore, Texture->Layout, &SubresourceStateBefore)
4089 Вызывает AddTextureTransition(Texture, *StateBefore, Texture->FirstState)
4091 Вызывает ScratchTextureState.Reset()
```

<a id="sym-1520487"></a>

## FRDGBuilder::AddLastTextureTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4094 · function

```
void FRDGBuilder::AddLastTextureTransition(FRDGTexture * Texture)
```

AST · строки 4094–4194

```
4096 Вызывает check(IsImmediateMode() || Texture->bExtracted || Texture->ReferenceCount == FRDGViewableResource::DeallocatedReferenceCount)
4097 Вызывает check(Texture->HasRHI())
4099 Если (Texture->AccessModeState.ActiveMode == FRDGViewableResource::EAccessMode::External)
4102   Объявляет — int32 FirstValidIndex = 0;
4103   Цикл — for (; FirstValidIndex < Texture->State.Num() && !Texture->State[FirstValidIndex]; ++FirstValidIndex)
4104   Вызывает check( FirstValidIndex < Texture->State.Num() && Texture->State[FirstValidIndex])
4107   Вызывает EpilogueResourceAccesses.Emplace(Texture->GetRHI(), Texture->State[FirstValidIndex]->Access, Texture->State[FirstValidIndex]->GetPipelines())
4108   Завершает вызов без значения
4111 Объявляет — const FRDGPassHandle EpiloguePassHandle = GetEpiloguePassHandle();
4113 Объявляет — FRDGSubresourceState* SubresourceStateBefore = nullptr;
4114 Объявляет — FRDGSubresourceState& SubresourceStateAfter = *AllocSubresource();
4115 Вызывает SubresourceStateAfter.SetPass(ERHIPipeline::Graphics, EpiloguePassHandle)
4118 Если (Texture->DiscardPass.IsValid())
4120   Объявляет — const ERHIPipeline DiscardPassPipeline = GetPassPipeline(Texture->DiscardPass);
4122   Вызывает SubresourceStateAfter.SetPass(DiscardPassPipeline, Texture->DiscardPass)
4123   Записывает в SubresourceStateAfter.BarrierLocation значение ERDGBarrierLocation::Epilogue
4124   Записывает в SubresourceStateAfter.Access значение ERHIAccess::Discard
4126   Если (GRHIGlobals.NeedsTransientDiscardStateTracking)
4128     Объявляет — ERHIAccess EpilogueAccess = ERHIAccess::Unknown;
4133     Если (DiscardPassPipeline == ERHIPipeline::AsyncCompute && EnumHasAnyFlags(Texture->Desc.Flags, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::DepthStencilTargetable))
4135       Если (Texture->State[0])
4137         Записывает в EpilogueAccess значение Texture->State[0]->Access
4139         Цикл — for (uint32 SubresourceIndex = 1; SubresourceIndex < Texture->GetSubresourceCount(); ++SubresourceIndex)
4141           Объявляет — FRDGSubresourceState* SubresourceState = Texture->State[SubresourceIndex];
4143           Если (!SubresourceState || SubresourceState->Access != EpilogueAccess)
4145             Записывает в EpilogueAccess значение GRHIMultiSubresourceDiscardIntermediateAccess
4146             Обновляет SubresourceStateAfter.Access операцией |= с GRHIMultiSubresourceDiscardIntermediateAccess
4147             Выходит из ближайшего цикла или switch — break;
4151       Иначе
4153         Записывает в EpilogueAccess значение GRHIMultiSubresourceDiscardIntermediateAccess
4154         Обновляет SubresourceStateAfter.Access операцией |= с GRHIMultiSubresourceDiscardIntermediateAccess
4158     Вызывает EpilogueResourceAccesses.Emplace(Texture->GetRHI(), ERHIAccess::Discard | EpilogueAccess, DiscardPassPipeline)
4161 Иначе
4163   Записывает в SubresourceStateAfter.Access значение Texture->EpilogueAccess
4165   Вызывает EpilogueResourceAccesses.Emplace(Texture->GetRHI(), SubresourceStateAfter.Access, ERHIPipeline::Graphics)
4169 Перебор — for (FRDGSubresourceState*& State : Texture->State)
4171   Если (!State)
4173     Если (!SubresourceStateBefore)
4175       Записывает в SubresourceStateBefore значение AllocSubresource()
4177       Объявляет — FRDGPassHandle AcquirePass = GetProloguePassHandle();
4179       Если (Texture->AcquirePass.IsValid())
4181         Записывает в AcquirePass значение Texture->FirstPass
4184       Вызывает SubresourceStateBefore->SetPass(GetPassPipeline(AcquirePass), AcquirePass)
4187     Записывает в State значение SubresourceStateBefore
4191 Вызывает InitTextureSubresources(ScratchTextureState, Texture->Layout, &SubresourceStateAfter)
4192 Вызывает AddTextureTransition(Texture, Texture->State, ScratchTextureState)
4193 Вызывает ScratchTextureState.Reset()
```

<a id="sym-1520488"></a>

## FRDGBuilder::AddFirstBufferTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4196 · function

```
void FRDGBuilder::AddFirstBufferTransition(FRDGBuffer * Buffer)
```

AST · строки 4196–4231

```
4198 Вызывает check(!IsImmediateMode())
4199 Вызывает check(Buffer->HasRHI())
4201 Объявляет — FRDGSubresourceState* StateBefore = nullptr;
4203 Если (Buffer->PreviousOwner.IsValid())
4206   Записывает в StateBefore значение Buffers[Buffer->PreviousOwner]->State
4209 Если (!StateBefore)
4211   Записывает в StateBefore значение AllocSubresource()
4213   Если (Buffer->AcquirePass.IsValid())
4215     Вызывает AddAliasingTransition(Buffer->AcquirePass, Buffer->FirstPass, Buffer, FRHITransientAliasingInfo::Acquire(Buffer->GetRHI(), Buffer->AliasingOverlaps))
4217     Вызывает StateBefore->SetPass(GetPassPipeline(Buffer->AcquirePass), Buffer->AcquirePass)
4218     Записывает в StateBefore->Access значение ERHIAccess::Discard
4220   Иначе
4220     Если (!Buffer->bSplitFirstTransition)
4222       Вызывает StateBefore->SetPass(GetPassPipeline(Buffer->FirstPass), Buffer->FirstPass)
4224     Иначе
4226       Вызывает StateBefore->SetPass(ERHIPipeline::Graphics, GetProloguePassHandle())
4230 Вызывает AddBufferTransition(Buffer, StateBefore, Buffer->FirstState)
```

<a id="sym-1520489"></a>

## FRDGBuilder::AddLastBufferTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4233 · function

```
void FRDGBuilder::AddLastBufferTransition(FRDGBuffer * Buffer)
```

AST · строки 4233–4273

```
4235 Вызывает check(IsImmediateMode() || Buffer->bExtracted || Buffer->ReferenceCount == FRDGViewableResource::DeallocatedReferenceCount)
4236 Вызывает check(Buffer->HasRHI())
4238 Если (Buffer->AccessModeState.IsExternalAccess())
4241   Вызывает EpilogueResourceAccesses.Emplace(Buffer->GetRHI(), Buffer->State->Access, Buffer->State->GetPipelines())
4242   Завершает вызов без значения
4245 Объявляет — const FRDGPassHandle EpiloguePassHandle = GetEpiloguePassHandle();
4247 Объявляет — FRDGSubresourceState* StateAfter = AllocSubresource();
4250 Если (Buffer->DiscardPass.IsValid())
4252   Объявляет — const ERHIPipeline DiscardPassPipeline = GetPassPipeline(Buffer->DiscardPass);
4254   Вызывает StateAfter->SetPass(DiscardPassPipeline, Buffer->DiscardPass)
4255   Записывает в StateAfter->BarrierLocation значение ERDGBarrierLocation::Epilogue
4256   Записывает в StateAfter->Access значение ERHIAccess::Discard
4258   Если (GRHIGlobals.NeedsTransientDiscardStateTracking)
4260     Вызывает EpilogueResourceAccesses.Emplace(Buffer->GetRHI(), ERHIAccess::Discard, DiscardPassPipeline)
4263 Иначе
4265   Вызывает StateAfter->SetPass(ERHIPipeline::Graphics, EpiloguePassHandle)
4266   Записывает в StateAfter->Access значение Buffer->EpilogueAccess
4267   Записывает в StateAfter->ReservedCommitHandle значение AcquireReservedCommitHandle(Buffer)
4269   Вызывает EpilogueResourceAccesses.Emplace(Buffer->GetRHI(), StateAfter->Access, StateAfter->GetPipelines())
4272 Вызывает AddBufferTransition(Buffer, Buffer->State, StateAfter)
```

<a id="sym-1520490"></a>

## FRDGBuilder::AddCulledReservedCommitTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4275 · function

```
void FRDGBuilder::AddCulledReservedCommitTransition(FRDGBufferRef Buffer)
```

AST · строки 4275–4295

```
4277 Вызывает check(Buffer->HasRHI() && Buffer->bExternal && Buffer->PendingCommitSize > 0)
4278 Вызывает check(Buffer->ReferenceCount == 0 || IsImmediateMode())
4280 Объявляет — const FRDGPassHandle ProloguePassHandle = GetProloguePassHandle();
4281 Объявляет — const FRDGPassHandle EpiloguePassHandle = GetEpiloguePassHandle();
4283 Объявляет — FRDGSubresourceState* StateBefore = AllocSubresource();
4284 Вызывает StateBefore->SetPass(ERHIPipeline::Graphics, IsImmediateMode() ? EpiloguePassHandle : ProloguePassHandle)
4286 Объявляет — FRDGSubresourceState* StateAfter = AllocSubresource();
4287 Вызывает StateAfter->SetPass(ERHIPipeline::Graphics, EpiloguePassHandle)
4288 Записывает в StateAfter->Access значение Buffer->EpilogueAccess
4289 Записывает в StateAfter->ReservedCommitHandle значение AcquireReservedCommitHandle(Buffer)
4291 Вызывает EpilogueResourceAccesses.Emplace(Buffer->GetRHI(), StateAfter->Access, StateAfter->GetPipelines())
4292 Записывает в Buffer->Allocation значение nullptr
4294 Вызывает AddBufferTransition(Buffer, StateBefore, StateAfter)
```

<a id="sym-1520491"></a>

## FRDGBuilder::AddTextureTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4298 · function

```
void FRDGBuilder::AddTextureTransition(FRDGTexture * Texture,FRDGTextureSubresourceState & StateBefore,FRDGTextureSubresourceState & StateAfter,FilterSubresourceLambdaType && FilterSubresourceLambda)
```

AST · строки 4298–4410

```
4300 Объявляет — const FRDGTextureSubresourceLayout Layout = Texture->Layout;
4301 Объявляет — const uint32 SubresourceCount = Texture->SubresourceCount;
4303 Вызывает check(SubresourceCount == Layout.GetSubresourceCount() && StateBefore.Num() == StateAfter.Num())
4305 Если (!GRHISupportsSeparateDepthStencilCopyAccess && Texture->Desc.Format == PF_DepthStencil)
4324   Объявляет — const ERHIPipeline GraphicsPipe = ERHIPipeline::Graphics;
4325   Объявляет — const uint32 NumSlicesAndMips = Layout.NumMips * Layout.NumArraySlices;
4327   Цикл — for (uint32 DepthIndex = 0, StencilIndex = NumSlicesAndMips; DepthIndex < NumSlicesAndMips; ++DepthIndex, ++StencilIndex)
4329     Объявляет — FRDGSubresourceState*& DepthStateAfter = StateAfter[DepthIndex];
4330     Объявляет — FRDGSubresourceState*& StencilStateAfter = StateAfter[StencilIndex];
4333     Если (!DepthStateAfter && !StencilStateAfter)
4335       Переходит к следующей итерации — continue;
4338     Объявляет — FRDGSubresourceState*& DepthStateBefore = StateBefore[DepthIndex];
4339     Объявляет — FRDGSubresourceState*& StencilStateBefore = StateBefore[StencilIndex];
4342     Если (DepthStateAfter && EnumHasAnyFlags(DepthStateAfter->Access, ERHIAccess::CopySrc | ERHIAccess::CopyDest))
4344       Вызывает check(StencilStateAfter && StencilStateAfter->Access == DepthStateAfter->Access)
4346       Объявляет — const FRDGPassHandle MaxPassHandle = FRDGPassHandle::Max(DepthStateBefore->LastPass[GraphicsPipe], StencilStateBefore->LastPass[GraphicsPipe]);
4348       Записывает в DepthStateBefore значение AllocSubresource(*DepthStateBefore)
4349       Записывает в DepthStateAfter значение AllocSubresource(*DepthStateAfter)
4351       Записывает в DepthStateBefore->LastPass[GraphicsPipe] значение MaxPassHandle
4352       Записывает в StencilStateBefore->LastPass[GraphicsPipe] значение MaxPassHandle
4355     Иначе
4355       Если (DepthStateBefore && EnumHasAnyFlags(DepthStateBefore->Access, ERHIAccess::CopySrc | ERHIAccess::CopyDest))
4357         Вызывает check(StencilStateBefore->Access == DepthStateBefore->Access)
4358         Вызывает check(StencilStateBefore->GetLastPass() == DepthStateBefore->GetLastPass())
4361         Если (!DepthStateAfter)
4363           Записывает в DepthStateAfter значение AllocSubresource(*StencilStateAfter)
4366         Иначе
4366           Если (!StencilStateAfter)
4368             Записывает в StencilStateAfter значение AllocSubresource(*DepthStateAfter)
4374 Цикл — for (uint32 SubresourceIndex = 0; SubresourceIndex < SubresourceCount; ++SubresourceIndex)
4376   Объявляет — FRDGSubresourceState*& SubresourceStateBefore = StateBefore[SubresourceIndex];
4377   Объявляет — FRDGSubresourceState* SubresourceStateAfter = StateAfter[SubresourceIndex];
4379   Если (!SubresourceStateAfter)
4381     Переходит к следующей итерации — continue;
4384   Если (FilterSubresourceLambda(SubresourceStateAfter, SubresourceIndex))
4386     Вызывает check(SubresourceStateAfter->Access != ERHIAccess::Unknown)
4388     Если (SubresourceStateBefore && FRDGSubresourceState::IsTransitionRequired(*SubresourceStateBefore, *SubresourceStateAfter))
4390       Объявляет — const FRDGTextureSubresource Subresource = Layout.GetSubresource(SubresourceIndex);
4392       Объявляет — EResourceTransitionFlags Flags = SubresourceStateAfter->Flags;
4394       Объявляет — FRDGTransitionInfo Info;
4395       Записывает в Info.AccessBefore значение (uint64)SubresourceStateBefore->Access
4396       Записывает в Info.AccessAfter значение (uint64)SubresourceStateAfter->Access
4397       Записывает в Info.ResourceHandle значение (uint64)Texture->Handle.GetIndex()
4398       Записывает в Info.ResourceType значение (uint64)ERDGViewableResourceType::Texture
4399       Записывает в Info.ResourceTransitionFlags значение (uint64)Flags
4400       Записывает в Info.Texture.ArraySlice значение Subresource.ArraySlice
4401       Записывает в Info.Texture.MipIndex значение Subresource.MipIndex
4402       Записывает в Info.Texture.PlaneSlice значение Subresource.PlaneSlice
4404       Вызывает AddTransition(Texture, *SubresourceStateBefore, *SubresourceStateAfter, Info)
4408   Записывает в SubresourceStateBefore значение SubresourceStateAfter
```

<a id="sym-1520492"></a>

## FRDGBuilder::AddBufferTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4413 · function

```
void FRDGBuilder::AddBufferTransition(FRDGBufferRef Buffer,FRDGSubresourceState * & StateBefore,FRDGSubresourceState * StateAfter,FilterSubresourceLambdaType && FilterSubresourceLambda)
```

AST · строки 4413–4437

```
4415 Вызывает check(StateAfter)
4416 Вызывает check(StateAfter->Access != ERHIAccess::Unknown)
4418 Если (FilterSubresourceLambda(StateAfter))
4420   Вызывает check(StateBefore)
4422   Если (FRDGSubresourceState::IsTransitionRequired(*StateBefore, *StateAfter))
4424     Объявляет — FRDGTransitionInfo Info;
4425     Записывает в Info.AccessBefore значение (uint64)StateBefore->Access
4426     Записывает в Info.AccessAfter значение (uint64)StateAfter->Access
4427     Записывает в Info.ResourceHandle значение (uint64)Buffer->Handle.GetIndex()
4428     Записывает в Info.ResourceType значение (uint64)ERDGViewableResourceType::Buffer
4429     Записывает в Info.ResourceTransitionFlags значение (uint64)StateAfter->Flags
4430     Записывает в Info.Buffer.CommitSize значение GetReservedCommitSize(StateAfter->ReservedCommitHandle)
4432     Вызывает AddTransition(Buffer, *StateBefore, *StateAfter, Info)
4436 Записывает в StateBefore значение StateAfter
```

<a id="sym-1520493"></a>

## FRDGBuilder::AddTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4439 · function

```
void FRDGBuilder::AddTransition(FRDGViewableResource * Resource,FRDGSubresourceState StateBefore,FRDGSubresourceState StateAfter,FRDGTransitionInfo TransitionInfo)
```

AST · строки 4439–4584

```
4445 Объявляет — const ERHIPipeline Graphics = ERHIPipeline::Graphics;
4446 Объявляет — const ERHIPipeline AsyncCompute = ERHIPipeline::AsyncCompute;
4448 Ветка препроцессора — #if RDG_ENABLE_DEBUG
4449   Вызывает StateBefore.Validate()
4450   Вызывает StateAfter.Validate()
4453 Если (IsImmediateMode())
4456   Вызывает AddToPrologueBarriers(StateAfter.FirstPass[Graphics], [&](FRDGBarrierBatchBegin& Barriers) { Barriers.AddTransition(Resource, TransitionInfo); })
4460   Завершает вызов без значения
4463 Объявляет — const ERHIPipeline PipelinesBefore = StateBefore.GetPipelines();
4464 Объявляет — const ERHIPipeline PipelinesAfter = StateAfter.GetPipelines();
4466 Вызывает check(PipelinesBefore != ERHIPipeline::None && PipelinesAfter != ERHIPipeline::None)
4467 Вызывает checkf(StateBefore.GetLastPass() <= StateAfter.GetFirstPass(), TEXT("Submitted a state for '%s' that begins before our previous state has ended."), Resource->Name)
4469 Объявляет — const FRDGPassHandlesByPipeline& PassesBefore = StateBefore.LastPass;
4470 Объявляет — const FRDGPassHandlesByPipeline& PassesAfter = StateAfter.FirstPass;
4473 Если (PipelinesBefore == PipelinesAfter && PipelinesAfter != ERHIPipeline::All)
4475   Объявляет — const FRDGPassHandle BeginPassHandle = StateBefore.LastPass[PipelinesAfter];
4476   Объявляет — const FRDGPassHandle EndPassHandle = StateAfter.FirstPass[PipelinesAfter];
4479   Если (BeginPassHandle < EndPassHandle)
4481     Объявляет — FRDGPass* BeginPass = GetEpilogueBarrierPass(BeginPassHandle);
4482     Объявляет — FRDGBarrierBatchBegin* BarriersToBegin = &BeginPass->GetEpilogueBarriersToBeginFor(Allocators.Transition, TransitionCreateQueue, PipelinesAfter);
4483     Вызывает BarriersToBegin->AddTransition(Resource, TransitionInfo)
4484     Вызывает AddToPrologueBarriersToEnd(EndPassHandle, *BarriersToBegin)
4487   Иначе
4487     Если (StateAfter.BarrierLocation == ERDGBarrierLocation::Epilogue)
4489       Объявляет — FRDGPass* BeginPass = GetEpilogueBarrierPass(BeginPassHandle);
4490       Объявляет — FRDGBarrierBatchBegin* BarriersToBegin = &BeginPass->GetEpilogueBarriersToBeginFor(Allocators.Transition, TransitionCreateQueue, PipelinesAfter);
4491       Вызывает BarriersToBegin->AddTransition(Resource, TransitionInfo)
4492       Вызывает AddToEpilogueBarriersToEnd(EndPassHandle, *BarriersToBegin)
4495     Иначе
4497       Объявляет — FRDGPass* BeginPass = GetPrologueBarrierPass(BeginPassHandle);
4498       Объявляет — FRDGBarrierBatchBegin* BarriersToBegin = &BeginPass->GetPrologueBarriersToBegin(Allocators.Transition, TransitionCreateQueue);
4499       Вызывает BarriersToBegin->AddTransition(Resource, TransitionInfo)
4500       Вызывает AddToPrologueBarriersToEnd(EndPassHandle, *BarriersToBegin)
4504 Иначе
4504   Если (PipelinesBefore != ERHIPipeline::All)
4506     Объявляет — const FRDGPassHandle BeginPassHandle = StateBefore.LastPass[PipelinesBefore];
4507     Объявляет — FRDGPass* BeginPass = GetEpilogueBarrierPass(BeginPassHandle);
4508     Объявляет — FRDGBarrierBatchBegin* BarriersToBegin = &BeginPass->GetEpilogueBarriersToBeginFor(Allocators.Transition, TransitionCreateQueue, PipelinesAfter);
4509     Вызывает BarriersToBegin->AddTransition(Resource, TransitionInfo)
4511     Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
4529       Если ((PipelinesBefore == Pipeline && PipelinesAfter == ERHIPipeline::All))
4531         Вызывает AddToEpilogueBarriersToEnd(BeginPassHandle, *BarriersToBegin)
4533       Иначе
4533         Если (EnumHasAnyFlags(PipelinesAfter, Pipeline))
4535           Вызывает AddToPrologueBarriersToEnd(PassesAfter[Pipeline], *BarriersToBegin)
4540   Иначе
4542     Объявляет — FRDGBarrierBatchBeginId Id;
4543     Записывает в Id.PipelinesAfter значение PipelinesAfter
4544     Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
4546       Записывает в Id.Passes[Pipeline] значение GetEpilogueBarrierPassHandle(PassesBefore[Pipeline])
4549     Объявляет — FRDGBarrierBatchBegin*& BarriersToBegin = BarrierBatchMap.FindOrAdd(Id);
4551     Если (!BarriersToBegin)
4553       Объявляет — FRDGPassesByPipeline BarrierBatchPasses;
4554       Записывает в BarrierBatchPasses[Graphics] значение Passes[Id.Passes[Graphics]]
4555       Записывает в BarrierBatchPasses[AsyncCompute] значение Passes[Id.Passes[AsyncCompute]]
4557       Записывает в BarriersToBegin значение Allocators.Transition.AllocNoDestruct<FRDGBarrierBatchBegin>(PipelinesBefore, PipelinesAfter, GetEpilogueBarriersToBeginDebugName(PipelinesAfter), BarrierBatchPasses)
4558       Вызывает TransitionCreateQueue.Emplace(BarriersToBegin)
4560       Перебор — for (FRDGPass* Pass : BarrierBatchPasses)
4562         Вызывает Pass->SharedEpilogueBarriersToBegin.Add(BarriersToBegin)
4566     Вызывает BarriersToBegin->AddTransition(Resource, TransitionInfo)
4568     Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(PipelinesAfter))
4570       Объявляет — FRDGPassHandle PassAfter = PassesAfter[Pipeline];
4573       Если (PassesBefore[Pipeline] == PassesAfter[Pipeline])
4575         Вызывает check(StateAfter.BarrierLocation == ERDGBarrierLocation::Epilogue)
4576         Вызывает AddToEpilogueBarriersToEnd(PassAfter, *BarriersToBegin)
4578       Иначе
4580         Вызывает AddToPrologueBarriersToEnd(PassAfter, *BarriersToBegin)
```

<a id="sym-1520494"></a>

## FRDGBuilder::AddTransition::__anonba985da43c02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4457 · function

```
FRDGBuilder::AddTransition::__anonba985da43c02(FRDGBarrierBatchBegin& Barriers)
```

Лямбда AST · строки 4457–4459

```
4456 Захват лямбды — [&]
4458 Вызывает Barriers.AddTransition(Resource, TransitionInfo)
```

<a id="sym-1520495"></a>

## FRDGBuilder::AddAliasingTransition

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4586 · function

```
void FRDGBuilder::AddAliasingTransition(FRDGPassHandle BeginPassHandle,FRDGPassHandle EndPassHandle,FRDGViewableResource * Resource,const FRHITransientAliasingInfo & Info)
```

AST · строки 4586–4614

```
4588 Вызывает check(BeginPassHandle <= EndPassHandle)
4590 Объявляет — FRDGBarrierBatchBegin* BarriersToBegin{};
4591 Объявляет — FRDGPass* EndPass{};
4593 Если (BeginPassHandle == EndPassHandle)
4595   Объявляет — FRDGPass* BeginPass = Passes[BeginPassHandle];
4596   Записывает в EndPass значение BeginPass
4598   Вызывает check(GetPrologueBarrierPassHandle(BeginPassHandle) == BeginPassHandle)
4600   Записывает в BarriersToBegin значение &BeginPass->GetPrologueBarriersToBegin(Allocators.Transition, TransitionCreateQueue)
4602 Иначе
4604   Объявляет — FRDGPass* BeginPass = GetEpilogueBarrierPass(BeginPassHandle);
4605   Записывает в EndPass значение Passes[EndPassHandle]
4607   Вызывает check(GetPrologueBarrierPassHandle(EndPassHandle) == EndPassHandle)
4609   Записывает в BarriersToBegin значение &BeginPass->GetEpilogueBarriersToBeginFor(Allocators.Transition, TransitionCreateQueue, EndPass->GetPipeline())
4612 Вызывает BarriersToBegin->AddAlias(Resource, Info)
4613 Вызывает EndPass->GetPrologueBarriersToEnd(Allocators.Transition).AddDependency(BarriersToBegin)
```

<a id="sym-1520496"></a>

## FRDGBuilder::GetAllocateFences

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4616 · function

```
FRHITransientAllocationFences FRDGBuilder::GetAllocateFences(FRDGViewableResource * Resource) const
```

AST · строки 4616–4638

```
4618 Объявляет — FRDGPassHandle FirstPassHandle = Resource->FirstPass;
4620 Объявляет — ERHIPipeline Pipeline = GetPassPipeline(FirstPassHandle);
4622 Объявляет — FRHITransientAllocationFences Fences(Pipeline);
4624 Если (Pipeline == ERHIPipeline::Graphics)
4626   Вызывает Fences.SetGraphics(FirstPassHandle.GetIndex())
4628 Иначе
4630   Объявляет — const FRDGPass* FirstPass = Passes[FirstPassHandle];
4632   Вызывает Fences.SetAsyncCompute( FirstPassHandle.GetIndex(), TInterval<uint32>(FirstPass->GraphicsForkPass.GetIndex(), FirstPass->GraphicsJoinPass.GetIndex()))
4637 Возвращает Fences
```

<a id="sym-1520497"></a>

## FRDGBuilder::GetDeallocateFences

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4640 · function

```
FRHITransientAllocationFences FRDGBuilder::GetDeallocateFences(FRDGViewableResource * Resource) const
```

AST · строки 4640–4686

```
4642 Объявляет — FRDGPassHandle GraphicsPassHandle = Resource->LastPasses[ERHIPipeline::Graphics];
4643 Объявляет — FRDGPassHandle AsyncComputePassHandle = Resource->LastPasses[ERHIPipeline::AsyncCompute];
4645 Объявляет — FRDGPassHandle GraphicsForkPass;
4646 Объявляет — FRDGPassHandle GraphicsJoinPass;
4648 Объявляет — ERHIPipeline Pipelines = GraphicsPassHandle.IsValid() ? ERHIPipeline::Graphics : ERHIPipeline::None;
4650 Если (AsyncComputePassHandle.IsValid())
4652   Обновляет Pipelines операцией |= с ERHIPipeline::AsyncCompute
4654   Объявляет — const FRDGPass* Pass = Passes[AsyncComputePassHandle];
4655   Записывает в GraphicsForkPass значение Pass->GraphicsForkPass
4656   Записывает в GraphicsJoinPass значение Pass->GraphicsJoinPass
4658   Если (GraphicsPassHandle.IsValid())
4661     Если (GraphicsPassHandle <= GraphicsForkPass)
4663       Записывает в GraphicsPassHandle значение {}
4666     Иначе
4666       Если (GraphicsPassHandle >= GraphicsJoinPass)
4668         Записывает в AsyncComputePassHandle значение {}
4673 Объявляет — FRHITransientAllocationFences Fences(Pipelines);
4675 Если (GraphicsPassHandle.IsValid())
4677   Вызывает Fences.SetGraphics(GraphicsPassHandle.GetIndex())
4680 Если (AsyncComputePassHandle.IsValid())
4682   Вызывает Fences.SetAsyncCompute(AsyncComputePassHandle.GetIndex(), TInterval<uint32>(GraphicsForkPass.GetIndex(), GraphicsJoinPass.GetIndex()))
4685 Возвращает Fences
```

<a id="sym-1520498"></a>

## FRDGBuilder::AllocatePooledRenderTargetRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4690 · function

```
TRefCountPtr<IPooledRenderTarget> FRDGBuilder::AllocatePooledRenderTargetRHI(FRHICommandListBase & InRHICmdList,FRDGTextureRef Texture)
```

Возвращает результат GRenderTargetPool.FindFreeElement с аргументами InRHICmdList, Texture->Desc, Texture->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4690–4693

```
4692 Возвращает GRenderTargetPool.FindFreeElement(InRHICmdList, Texture->Desc, Texture->Name)
```

<a id="sym-1520499"></a>

## FRDGBuilder::AllocatePooledBufferRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4695 · function

```
TRefCountPtr<FRDGPooledBuffer> FRDGBuilder::AllocatePooledBufferRHI(FRHICommandListBase & InRHICmdList,FRDGBufferRef Buffer)
```

AST · строки 4695–4699

```
4697 Вызывает Buffer->FinalizeDesc()
4698 Возвращает GRenderGraphResourcePool.FindFreeBuffer(InRHICmdList, Buffer->Desc, Buffer->Name)
```

<a id="sym-1520500"></a>

## FRDGBuilder::SetExternalPooledRenderTargetRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4703 · function

```
void FRDGBuilder::SetExternalPooledRenderTargetRHI(FRDGTexture * Texture,IPooledRenderTarget * RenderTarget)
```

AST · строки 4703–4721

```
4705 Записывает в Texture->RenderTarget значение RenderTarget
4707 Если (FRHITransientTexture* TransientTexture = RenderTarget->GetTransientTexture())
4709   Объявляет — FRDGTransientRenderTarget* TransientRenderTarget = static_cast<FRDGTransientRenderTarget*>(RenderTarget);
4710   Записывает в Texture->Allocation значение TRefCountPtr<FRDGTransientRenderTarget>(TransientRenderTarget)
4712   Вызывает SetTransientTextureRHI(Texture, TransientTexture)
4714 Иначе
4716   Объявляет — FPooledRenderTarget* PooledRenderTarget = static_cast<FPooledRenderTarget*>(RenderTarget);
4717   Записывает в Texture->Allocation значение TRefCountPtr<FPooledRenderTarget>(PooledRenderTarget)
4719   Вызывает SetPooledTextureRHI(Texture, &PooledRenderTarget->PooledTexture)
```

<a id="sym-1520501"></a>

## FRDGBuilder::SetPooledTextureRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4723 · function

```
void FRDGBuilder::SetPooledTextureRHI(FRDGTexture * Texture,FRDGPooledTexture * PooledTexture)
```

AST · строки 4723–4745

```
4725 Вызывает check(!Texture->ResourceRHI)
4727 Вызывает Texture->SetRHI(PooledTexture->GetRHI())
4728 Записывает в Texture->ViewCache значение &PooledTexture->ViewCache
4730 Объявляет — FRDGTexture*& Owner = *PooledTextureOwnershipMap.FindOrAdd(PooledTexture, nullptr);
4733 Если (Owner)
4735   Записывает в Texture->PreviousOwner значение Owner->Handle
4736   Записывает в Owner->NextOwner значение Texture->Handle
4737   Записывает в Owner->bSkipLastTransition значение true
4739 Иначе
4741   Записывает в Texture->bSkipLastTransition значение EnumHasAnyFlags(Texture->Desc.Flags, TexCreate_Memoryless)
4744 Записывает в Owner значение Texture
```

<a id="sym-1520502"></a>

## FRDGBuilder::SetDiscardPass

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4747 · function

```
void FRDGBuilder::SetDiscardPass(FRDGTexture * Texture,FRHITransientTexture * TransientTexture)
```

AST · строки 4747–4753

```
4749 Если (TransientTexture->IsDiscarded())
4751   Записывает в Texture->DiscardPass значение FRDGPassHandle(FMath::Min<uint32>(TransientTexture->GetDiscardPass(), GetEpiloguePassHandle().GetIndex()))
```

<a id="sym-1520503"></a>

## FRDGBuilder::SetTransientTextureRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4755 · function

```
void FRDGBuilder::SetTransientTextureRHI(FRDGTexture * Texture,FRHITransientTexture * TransientTexture)
```

AST · строки 4755–4763

```
4757 Вызывает Texture->SetRHI(TransientTexture->GetRHI())
4758 Записывает в Texture->TransientTexture значение TransientTexture
4759 Записывает в Texture->ViewCache значение &TransientTexture->ViewCache
4760 Записывает в Texture->AliasingOverlaps значение TransientTexture->GetAliasingOverlaps()
4762 Вызывает SetDiscardPass(Texture, TransientTexture)
```

<a id="sym-1520504"></a>

## FRDGBuilder::SetExternalPooledBufferRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4765 · function

```
void FRDGBuilder::SetExternalPooledBufferRHI(FRDGBuffer * Buffer,const TRefCountPtr<FRDGPooledBuffer> & PooledBuffer)
```

AST · строки 4765–4769

```
4767 Вызывает SetPooledBufferRHI(Buffer, PooledBuffer)
4768 Записывает в Buffer->Allocation значение PooledBuffer
```

<a id="sym-1520505"></a>

## FRDGBuilder::SetPooledBufferRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4771 · function

```
void FRDGBuilder::SetPooledBufferRHI(FRDGBuffer * Buffer,FRDGPooledBuffer * PooledBuffer)
```

AST · строки 4771–4788

```
4773 Вызывает Buffer->SetRHI(PooledBuffer->GetRHI())
4774 Записывает в Buffer->PooledBuffer значение PooledBuffer
4775 Записывает в Buffer->ViewCache значение &PooledBuffer->ViewCache
4777 Объявляет — FRDGBuffer*& Owner = *PooledBufferOwnershipMap.FindOrAdd(PooledBuffer, nullptr);
4780 Если (Owner)
4782   Записывает в Buffer->PreviousOwner значение Owner->Handle
4783   Записывает в Owner->NextOwner значение Buffer->Handle
4784   Записывает в Owner->bSkipLastTransition значение true
4787 Записывает в Owner значение Buffer
```

<a id="sym-1520506"></a>

## FRDGBuilder::SetTransientBufferRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4790 · function

```
void FRDGBuilder::SetTransientBufferRHI(FRDGBuffer * Buffer,FRHITransientBuffer * TransientBuffer)
```

AST · строки 4790–4801

```
4792 Вызывает Buffer->SetRHI(TransientBuffer->GetRHI())
4793 Записывает в Buffer->TransientBuffer значение TransientBuffer
4794 Записывает в Buffer->ViewCache значение &TransientBuffer->ViewCache
4795 Записывает в Buffer->AliasingOverlaps значение TransientBuffer->GetAliasingOverlaps()
4797 Если (TransientBuffer->IsDiscarded())
4799   Записывает в Buffer->DiscardPass значение FRDGPassHandle(FMath::Min<uint32>(TransientBuffer->GetDiscardPass(), GetEpiloguePassHandle().GetIndex()))
```

<a id="sym-1520507"></a>

## FRDGBuilder::InitTextureViewRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4805 · function

```
void FRDGBuilder::InitTextureViewRHI(FRHICommandListBase & InRHICmdList,FRDGTextureSRVRef SRV)
```

AST · строки 4805–4814

```
4807 Вызывает check(SRV && !SRV->ResourceRHI)
4809 Объявляет — FRDGTextureRef Texture = SRV->Desc.Texture;
4810 Объявляет — FRHITexture* TextureRHI = Texture->GetRHIUnchecked();
4811 Вызывает check(TextureRHI)
4813 Записывает в SRV->ResourceRHI значение Texture->ViewCache->GetOrCreateSRV(InRHICmdList, TextureRHI, SRV->Desc)
```

<a id="sym-1520508"></a>

## FRDGBuilder::InitTextureViewRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4816 · function

```
void FRDGBuilder::InitTextureViewRHI(FRHICommandListBase & InRHICmdList,FRDGTextureUAVRef UAV)
```

AST · строки 4816–4825

```
4818 Вызывает check(UAV && !UAV->ResourceRHI)
4820 Объявляет — FRDGTextureRef Texture = UAV->Desc.Texture;
4821 Объявляет — FRHITexture* TextureRHI = Texture->GetRHIUnchecked();
4822 Вызывает check(TextureRHI)
4824 Записывает в UAV->ResourceRHI значение Texture->ViewCache->GetOrCreateUAV(InRHICmdList, TextureRHI, UAV->Desc)
```

<a id="sym-1520509"></a>

## FRDGBuilder::InitBufferViewRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4827 · function

```
void FRDGBuilder::InitBufferViewRHI(FRHICommandListBase & InRHICmdList,FRDGBufferSRVRef SRV)
```

AST · строки 4827–4851

```
4829 Вызывает check(SRV)
4831 Если (SRV->HasRHI())
4833   Завершает вызов без значения
4836 Объявляет — FRDGBufferRef Buffer = SRV->Desc.Buffer;
4837 Объявляет — FRHIBuffer* BufferRHI = Buffer->GetRHIUnchecked();
4838 Вызывает check(BufferRHI)
4840 Объявляет — FRHIBufferSRVCreateInfo SRVCreateInfo = SRV->Desc;
4842 Если (EnumHasAnyFlags(Buffer->Desc.Usage, EBufferUsageFlags::StructuredBuffer))
4847   Записывает в SRVCreateInfo.Format значение PF_Unknown
4850 Записывает в SRV->ResourceRHI значение Buffer->ViewCache->GetOrCreateSRV(InRHICmdList, BufferRHI, SRVCreateInfo)
```

<a id="sym-1520510"></a>

## FRDGBuilder::InitBufferViewRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4853 · function

```
void FRDGBuilder::InitBufferViewRHI(FRHICommandListBase & InRHICmdList,FRDGBufferUAV * UAV)
```

AST · строки 4853–4876

```
4855 Вызывает check(UAV)
4857 Если (UAV->HasRHI())
4859   Завершает вызов без значения
4862 Объявляет — FRDGBufferRef Buffer = UAV->Desc.Buffer;
4863 Вызывает check(Buffer)
4865 Объявляет — FRHIBufferUAVCreateInfo UAVCreateInfo = UAV->Desc;
4867 Если (EnumHasAnyFlags(Buffer->Desc.Usage, EBufferUsageFlags::StructuredBuffer))
4872   Записывает в UAVCreateInfo.Format значение PF_Unknown
4875 Записывает в UAV->ResourceRHI значение Buffer->ViewCache->GetOrCreateUAV(InRHICmdList, Buffer->GetRHIUnchecked(), UAVCreateInfo)
```

<a id="sym-1520511"></a>

## FRDGBuilder::InitViewRHI

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4878 · function

```
void FRDGBuilder::InitViewRHI(FRHICommandListBase & InRHICmdList,FRDGView * View)
```

AST · строки 4878–4897

```
4880 Вызывает check(!View->ResourceRHI)
4882 Выбор ветви — switch (View->Type)
4884   Ветка ERDGViewType::TextureUAV
4885     Вызывает InitTextureViewRHI(InRHICmdList, static_cast<FRDGTextureUAV*>(View))
4886     Выходит из ближайшего цикла или switch — break;
4887   Ветка ERDGViewType::TextureSRV
4888     Вызывает InitTextureViewRHI(InRHICmdList, static_cast<FRDGTextureSRV*>(View))
4889     Выходит из ближайшего цикла или switch — break;
4890   Ветка ERDGViewType::BufferUAV
4891     Вызывает InitBufferViewRHI(InRHICmdList, static_cast<FRDGBufferUAV*>(View))
4892     Выходит из ближайшего цикла или switch — break;
4893   Ветка ERDGViewType::BufferSRV
4894     Вызывает InitBufferViewRHI(InRHICmdList, static_cast<FRDGBufferSRV*>(View))
4895     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520512"></a>

## FRDGBuilder::VisualizePassOutputs

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4903 · function

```
void FRDGBuilder::VisualizePassOutputs(const FRDGPass * Pass)
```

AST · строки 4903–4992

```
4905 Ветка препроцессора — #if SUPPORTS_VISUALIZE_TEXTURE
4906   Если (!GVisualizeTexture.IsRequestedView() || !AuxiliaryPasses.IsVisualizeAllowed())
4908     Завершает вызов без значения
4911   Вызывает RDG_RECURSION_COUNTER_SCOPE(AuxiliaryPasses.Visualize)
4913   Вызывает Pass->GetParameters().EnumerateTextures([&](FRDGParameter Parameter) { switch (Parameter.GetType()) { case UBMT_RDG_TEXTURE_ACCESS: { if (FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess()) { if (IsWritableAccess(TextureAccess.GetAccess())) { if (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(TextureAccess->Name, TextureAccess.GetSubresourceRange().MipIndex)) { GVisualizeTexture.CreateContentCapturePass(*this, TextureAccess.GetTexture(), *CaptureId); } } } } break; case UBMT_RDG_TEXTURE_ACCESS_ARRAY: { const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray(); for (FRDGTextureAccess TextureAccess : TextureAccessArray) { if (IsWritableAccess(TextureAccess.GetAccess())) { if (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(TextureAccess->Name, TextureAccess.GetSubresourceRange().MipIndex)) { GVisualizeTexture.CreateContentCapturePass(*this, TextureAccess.GetTexture(), *CaptureId); } } } } break; case UBMT_RDG_TEXTURE_UAV: { if (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV()) { FRDGTextureRef Texture = UAV->Desc.Texture; if (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(Texture->Name, UAV->Desc.MipLevel)) { GVisualizeTexture.CreateContentCapturePass(*this, Texture, *CaptureId); } } } break; case UBMT_RENDER_TARGET_BINDING_SLOTS: { const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots(); RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); if (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(Texture->Name, RenderTarget.GetMipIndex())) { GVisualizeTexture.CreateContentCapturePass(*this, Texture, *CaptureId); } }); const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil; if (FRDGTextureRef Texture = DepthStencil.GetTexture()) { const bool bHasStoreAction = DepthStencil.GetDepthStencilAccess().IsAnyWrite(); if (bHasStoreAction) { const uint32 MipIndex = 0; if (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(Texture->Name, MipIndex)) { GVisualizeTexture.CreateContentCapturePass(*this, Texture, *CaptureId); } } } } break; } })
```

<a id="sym-1520513"></a>

## FRDGBuilder::VisualizePassOutputs::__anonba985da43d02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4914 · function

```
FRDGBuilder::VisualizePassOutputs::__anonba985da43d02(FRDGParameter Parameter)
```

Лямбда AST · строки 4914–4990

```
4913 Захват лямбды — [&]
4915 Выбор ветви — switch (Parameter.GetType())
4917   Ветка UBMT_RDG_TEXTURE_ACCESS
4919     Если (FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess())
4921       Если (IsWritableAccess(TextureAccess.GetAccess()))
4923         Если (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(TextureAccess->Name, TextureAccess.GetSubresourceRange().MipIndex))
4925           Вызывает GVisualizeTexture.CreateContentCapturePass(*this, TextureAccess.GetTexture(), *CaptureId)
4930     Выходит из ближайшего цикла или switch — break;
4931   Ветка UBMT_RDG_TEXTURE_ACCESS_ARRAY
4933     Объявляет — const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray();
4935     Перебор — for (FRDGTextureAccess TextureAccess : TextureAccessArray)
4937       Если (IsWritableAccess(TextureAccess.GetAccess()))
4939         Если (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(TextureAccess->Name, TextureAccess.GetSubresourceRange().MipIndex))
4941           Вызывает GVisualizeTexture.CreateContentCapturePass(*this, TextureAccess.GetTexture(), *CaptureId)
4946     Выходит из ближайшего цикла или switch — break;
4947   Ветка UBMT_RDG_TEXTURE_UAV
4949     Если (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV())
4951       Объявляет — FRDGTextureRef Texture = UAV->Desc.Texture;
4952       Если (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(Texture->Name, UAV->Desc.MipLevel))
4954         Вызывает GVisualizeTexture.CreateContentCapturePass(*this, Texture, *CaptureId)
4958     Выходит из ближайшего цикла или switch — break;
4959   Ветка UBMT_RENDER_TARGET_BINDING_SLOTS
4961     Объявляет — const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots();
4963     Вызывает RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); if (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(Texture->Name, RenderTarget.GetMipIndex())) { GVisualizeTexture.CreateContentCapturePass(*this, Texture, *CaptureId); } })
4972     Объявляет — const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil;
4974     Если (FRDGTextureRef Texture = DepthStencil.GetTexture())
4976       Объявляет — const bool bHasStoreAction = DepthStencil.GetDepthStencilAccess().IsAnyWrite();
4978       Если (bHasStoreAction)
4980         Объявляет — const uint32 MipIndex = 0;
4981         Если (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(Texture->Name, MipIndex))
4983           Вызывает GVisualizeTexture.CreateContentCapturePass(*this, Texture, *CaptureId)
4988     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520514"></a>

## FRDGBuilder::VisualizePassOutputs::__anonba985da43d02::__anonba985da43e02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4964 · function

```
FRDGBuilder::VisualizePassOutputs::__anonba985da43d02::__anonba985da43e02(FRenderTargetBinding RenderTarget)
```

Лямбда AST · строки 4964–4970

```
4963 Захват лямбды — [&]
4965 Объявляет — FRDGTextureRef Texture = RenderTarget.GetTexture();
4966 Если (TOptional<uint32> CaptureId = GVisualizeTexture.ShouldCapture(Texture->Name, RenderTarget.GetMipIndex()))
4968   Вызывает GVisualizeTexture.CreateContentCapturePass(*this, Texture, *CaptureId)
```

<a id="sym-1520515"></a>

## FRDGBuilder::ClobberPassOutputs

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 4994 · function

```
void FRDGBuilder::ClobberPassOutputs(const FRDGPass * Pass)
```

AST · строки 4994–5157

```
4996 Если (!GRDGValidation || !GRDGClobberResources || !AuxiliaryPasses.IsClobberAllowed())
4998   Завершает вызов без значения
5001 Вызывает RDG_RECURSION_COUNTER_SCOPE(AuxiliaryPasses.Clobber)
5002 Вызывает RDG_EVENT_SCOPE(*this, "RDG ClobberResources")
5004 Объявляет — const FLinearColor ClobberColor = GetClobberColor();
5006 Объявляет — const auto ClobberTextureUAV = [&](FRDGTextureUAV* TextureUAV) { if (IsInteger(TextureUAV->GetParent()->Desc.Format)) { AddClearUAVPass(*this, TextureUAV, GetClobberBufferValue()); } else if (IsBlockCompressedFormat(TextureUAV->GetParent()->Desc.Format)) { // We shouldn't see BCn UAVs if SupportsUAVFormatAliasing is false in the first place, but it can't hurt to check. if (GRHIGlobals.SupportsUAVFormatAliasing) { AddClearUAVPass(*this, TextureUAV, GetClobberBufferValue()); } } else { AddClearUAVPass(*this, TextureUAV, ClobberColor); } };
5026 Объявляет — const auto ClobberTextureAccess = [&](FRDGTextureAccess TextureAccess) { if (IsWritableAccess(TextureAccess.GetAccess())) { FRDGTextureRef Texture = TextureAccess.GetTexture(); if (Texture && UserValidation.TryMarkForClobber(Texture)) { if (EnumHasAnyFlags(TextureAccess.GetAccess(), ERHIAccess::UAVMask)) { for (int32 MipLevel = 0; MipLevel < Texture->Desc.NumMips; MipLevel++) { ClobberTextureUAV(CreateUAV(FRDGTextureUAVDesc(Texture, MipLevel))); } } else if (EnumHasAnyFlags(TextureAccess.GetAccess(), ERHIAccess::RTV)) { AddClearRenderTargetPass(*this, Texture, ClobberColor); } } } };
5049 Объявляет — const auto ClobberBufferAccess = [&](FRDGBufferAccess BufferAccess) { if (IsWritableAccess(BufferAccess.GetAccess())) { FRDGBufferRef Buffer = BufferAccess.GetBuffer(); if (Buffer && UserValidation.TryMarkForClobber(Buffer)) { AddClearUAVPass(*this, CreateUAV(Buffer), GetClobberBufferValue()); } } };
5062 Вызывает Pass->GetParameters().Enumerate([&](FRDGParameter Parameter) { switch (Parameter.GetType()) { case UBMT_RDG_BUFFER_UAV: { if (FRDGBufferUAVRef UAV = Parameter.GetAsBufferUAV()) { FRDGBufferRef Buffer = UAV->GetParent(); if (UserValidation.TryMarkForClobber(Buffer)) { AddClearUAVPass(*this, UAV, GetClobberBufferValue()); } } } break; case UBMT_RDG_TEXTURE_ACCESS: { ClobberTextureAccess(Parameter.GetAsTextureAccess()); } break; case UBMT_RDG_TEXTURE_ACCESS_ARRAY: { const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray(); for (FRDGTextureAccess TextureAccess : TextureAccessArray) { ClobberTextureAccess(TextureAccess); } } break; case UBMT_RDG_BUFFER_ACCESS: { ClobberBufferAccess(Parameter.GetAsBufferAccess()); } break; case UBMT_RDG_BUFFER_ACCESS_ARRAY: { const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray(); for (FRDGBufferAccess BufferAccess : BufferAccessArray) { ClobberBufferAccess(BufferAccess); } } break; case UBMT_RDG_TEXTURE_UAV: { if (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV()) { FRDGTextureRef Texture = UAV->GetParent(); if (UserValidation.TryMarkForClobber(Texture)) { if (Texture->Desc.NumMips == 1) { ClobberTextureUAV(UAV); } else { for (int32 MipLevel = 0; MipLevel < Texture->Desc.NumMips; MipLevel++) { ClobberTextureUAV(CreateUAV(FRDGTextureUAVDesc(Texture, MipLevel))); } } } } } break; case UBMT_RENDER_TARGET_BINDING_SLOTS: { const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots(); RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); if (UserValidation.TryMarkForClobber(Texture)) { AddClearRenderTargetPass(*this, Texture, ClobberColor); } }); if (FRDGTextureRef Texture = RenderTargets.DepthStencil.GetTexture()) { if (UserValidation.TryMarkForClobber(Texture)) { AddClearDepthStencilPass(*this, Texture, true, GetClobberDepth(), true, GetClobberStencil()); } } } break; } })
```

<a id="sym-1520516"></a>

## FRDGBuilder::ClobberPassOutputs::__anonba985da43f02

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 5007 · function

```
FRDGBuilder::ClobberPassOutputs::__anonba985da43f02(FRDGTextureUAV* TextureUAV)
```

Лямбда AST · строки 5007–5024

```
5006 Захват лямбды — [&]
5008 Если (IsInteger(TextureUAV->GetParent()->Desc.Format))
5010   Вызывает AddClearUAVPass(*this, TextureUAV, GetClobberBufferValue())
5012 Иначе
5012   Если (IsBlockCompressedFormat(TextureUAV->GetParent()->Desc.Format))
5015     Если (GRHIGlobals.SupportsUAVFormatAliasing)
5017       Вызывает AddClearUAVPass(*this, TextureUAV, GetClobberBufferValue())
5020   Иначе
5022     Вызывает AddClearUAVPass(*this, TextureUAV, ClobberColor)
```

<a id="sym-1520517"></a>

## FRDGBuilder::ClobberPassOutputs::__anonba985da44002

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 5027 · function

```
FRDGBuilder::ClobberPassOutputs::__anonba985da44002(FRDGTextureAccess TextureAccess)
```

Лямбда AST · строки 5027–5047

```
5026 Захват лямбды — [&]
5028 Если (IsWritableAccess(TextureAccess.GetAccess()))
5030   Объявляет — FRDGTextureRef Texture = TextureAccess.GetTexture();
5032   Если (Texture && UserValidation.TryMarkForClobber(Texture))
5034     Если (EnumHasAnyFlags(TextureAccess.GetAccess(), ERHIAccess::UAVMask))
5036       Цикл — for (int32 MipLevel = 0; MipLevel < Texture->Desc.NumMips; MipLevel++)
5038         Вызывает ClobberTextureUAV(CreateUAV(FRDGTextureUAVDesc(Texture, MipLevel)))
5041     Иначе
5041       Если (EnumHasAnyFlags(TextureAccess.GetAccess(), ERHIAccess::RTV))
5043         Вызывает AddClearRenderTargetPass(*this, Texture, ClobberColor)
```

<a id="sym-1520518"></a>

## FRDGBuilder::ClobberPassOutputs::__anonba985da44102

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 5050 · function

```
FRDGBuilder::ClobberPassOutputs::__anonba985da44102(FRDGBufferAccess BufferAccess)
```

Лямбда AST · строки 5050–5060

```
5049 Захват лямбды — [&]
5051 Если (IsWritableAccess(BufferAccess.GetAccess()))
5053   Объявляет — FRDGBufferRef Buffer = BufferAccess.GetBuffer();
5055   Если (Buffer && UserValidation.TryMarkForClobber(Buffer))
5057     Вызывает AddClearUAVPass(*this, CreateUAV(Buffer), GetClobberBufferValue())
```

<a id="sym-1520519"></a>

## FRDGBuilder::ClobberPassOutputs::__anonba985da44202

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 5063 · function

```
FRDGBuilder::ClobberPassOutputs::__anonba985da44202(FRDGParameter Parameter)
```

Лямбда AST · строки 5063–5156

```
5062 Захват лямбды — [&]
5064 Выбор ветви — switch (Parameter.GetType())
5066   Ветка UBMT_RDG_BUFFER_UAV
5068     Если (FRDGBufferUAVRef UAV = Parameter.GetAsBufferUAV())
5070       Объявляет — FRDGBufferRef Buffer = UAV->GetParent();
5072       Если (UserValidation.TryMarkForClobber(Buffer))
5074         Вызывает AddClearUAVPass(*this, UAV, GetClobberBufferValue())
5078     Выходит из ближайшего цикла или switch — break;
5079   Ветка UBMT_RDG_TEXTURE_ACCESS
5081     Вызывает ClobberTextureAccess(Parameter.GetAsTextureAccess())
5083     Выходит из ближайшего цикла или switch — break;
5084   Ветка UBMT_RDG_TEXTURE_ACCESS_ARRAY
5086     Объявляет — const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray();
5088     Перебор — for (FRDGTextureAccess TextureAccess : TextureAccessArray)
5090       Вызывает ClobberTextureAccess(TextureAccess)
5093     Выходит из ближайшего цикла или switch — break;
5094   Ветка UBMT_RDG_BUFFER_ACCESS
5096     Вызывает ClobberBufferAccess(Parameter.GetAsBufferAccess())
5098     Выходит из ближайшего цикла или switch — break;
5099   Ветка UBMT_RDG_BUFFER_ACCESS_ARRAY
5101     Объявляет — const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray();
5103     Перебор — for (FRDGBufferAccess BufferAccess : BufferAccessArray)
5105       Вызывает ClobberBufferAccess(BufferAccess)
5108     Выходит из ближайшего цикла или switch — break;
5109   Ветка UBMT_RDG_TEXTURE_UAV
5111     Если (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV())
5113       Объявляет — FRDGTextureRef Texture = UAV->GetParent();
5115       Если (UserValidation.TryMarkForClobber(Texture))
5117         Если (Texture->Desc.NumMips == 1)
5119           Вызывает ClobberTextureUAV(UAV)
5121         Иначе
5123           Цикл — for (int32 MipLevel = 0; MipLevel < Texture->Desc.NumMips; MipLevel++)
5125             Вызывает ClobberTextureUAV(CreateUAV(FRDGTextureUAVDesc(Texture, MipLevel)))
5131     Выходит из ближайшего цикла или switch — break;
5132   Ветка UBMT_RENDER_TARGET_BINDING_SLOTS
5134     Объявляет — const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots();
5136     Вызывает RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); if (UserValidation.TryMarkForClobber(Texture)) { AddClearRenderTargetPass(*this, Texture, ClobberColor); } })
5146     Если (FRDGTextureRef Texture = RenderTargets.DepthStencil.GetTexture())
5148       Если (UserValidation.TryMarkForClobber(Texture))
5150         Вызывает AddClearDepthStencilPass(*this, Texture, true, GetClobberDepth(), true, GetClobberStencil())
5154     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520520"></a>

## FRDGBuilder::ClobberPassOutputs::__anonba985da44202::__anonba985da44302

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 5137 · function

```
FRDGBuilder::ClobberPassOutputs::__anonba985da44202::__anonba985da44302(FRenderTargetBinding RenderTarget)
```

Лямбда AST · строки 5137–5144

```
5136 Захват лямбды — [&]
5138 Объявляет — FRDGTextureRef Texture = RenderTarget.GetTexture();
5140 Если (UserValidation.TryMarkForClobber(Texture))
5142   Вызывает AddClearRenderTargetPass(*this, Texture, ClobberColor)
```

<a id="sym-1520521"></a>

## FRDGBuilder::ForceCopyCrossGPU

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 5162 · function

```
void FRDGBuilder::ForceCopyCrossGPU()
```

AST · строки 5162–5258

```
5164 Объявляет — const auto GetLastProducerGPUMask = [](FRDGProducerStatesByPipeline& LastProducers) -> TOptional<FRHIGPUMask> { for (const FRDGProducerState& LastProducer : LastProducers) { if (LastProducer.Pass && !LastProducer.Pass->bCulled) { return LastProducer.Pass->GPUMask; } } return {}; };
5176 Объявляет — Experimental::TRobinHoodHashMap<FRHIBuffer*, FRHIGPUMask, DefaultKeyFuncs<FRHIBuffer*>, FRDGArrayAllocator> BuffersToTransfer;
5177 Вызывает BuffersToTransfer.Reserve(ExternalBuffers.Num())
5179 Перебор — for (auto& ExternalBuffer : ExternalBuffers)
5181   Объявляет — FRHIBuffer* BufferRHI = ExternalBuffer.Key;
5182   Объявляет — FRDGBuffer* BufferRDG = ExternalBuffer.Value;
5184   Если (!EnumHasAnyFlags(BufferRDG->Desc.Usage, BUF_MultiGPUAllocate | BUF_MultiGPUGraphIgnore))
5186     Объявляет — TOptional<FRHIGPUMask> GPUMask = GetLastProducerGPUMask(BufferRDG->LastProducer);
5188     Если (GPUMask)
5190       Вызывает BuffersToTransfer.FindOrAdd(BufferRHI, *GPUMask)
5195 Объявляет — Experimental::TRobinHoodHashMap<FRHITexture*, FRHIGPUMask, DefaultKeyFuncs<FRHITexture*>, FRDGArrayAllocator> TexturesToTransfer;
5196 Вызывает TexturesToTransfer.Reserve(ExternalTextures.Num())
5198 Перебор — for (auto& ExternalTexture : ExternalTextures)
5200   Объявляет — FRHITexture* TextureRHI = ExternalTexture.Key;
5201   Объявляет — FRDGTexture* TextureRDG = ExternalTexture.Value;
5203   Если (!EnumHasAnyFlags(TextureRDG->Desc.Flags, TexCreate_MultiGPUGraphIgnore))
5205     Перебор — for (auto& LastProducer : TextureRDG->LastProducers)
5207       Объявляет — TOptional<FRHIGPUMask> GPUMask = GetLastProducerGPUMask(LastProducer);
5209       Если (GPUMask)
5211         Вызывает TexturesToTransfer.FindOrAdd(TextureRHI, *GPUMask)
5212         Выходит из ближайшего цикла или switch — break;
5220 Объявляет — TArray<FTransferResourceParams, FRDGArrayAllocator> Transfers;
5221 Вызывает Transfers.Reserve(BuffersToTransfer.Num() + TexturesToTransfer.Num())
5222 Объявляет — const FRHIGPUMask AllGPUMask = FRHIGPUMask::All();
5223 Объявляет — const bool bPullData = false;
5224 Объявляет — const bool bLockstepGPUs = true;
5226 Перебор — for (auto& KeyValue : BuffersToTransfer)
5228   Объявляет — FRHIBuffer* Buffer = KeyValue.Key;
5229   Объявляет — FRHIGPUMask GPUMask = KeyValue.Value;
5231   Перебор — for (uint32 GPUIndex : AllGPUMask)
5233     Если (!GPUMask.Contains(GPUIndex))
5235       Вызывает Transfers.Add(FTransferResourceParams(Buffer, GPUMask.GetFirstIndex(), GPUIndex, bPullData, bLockstepGPUs))
5240 Перебор — for (auto& KeyValue : TexturesToTransfer)
5242   Объявляет — FRHITexture* Texture = KeyValue.Key;
5243   Объявляет — FRHIGPUMask GPUMask = KeyValue.Value;
5245   Перебор — for (uint32 GPUIndex : AllGPUMask)
5247     Если (!GPUMask.Contains(GPUIndex))
5249       Вызывает Transfers.Add(FTransferResourceParams(Texture, GPUMask.GetFirstIndex(), GPUIndex, bPullData, bLockstepGPUs))
5254 Если (Transfers.Num())
5256   Вызывает RHICmdList.TransferResources(Transfers)
```

<a id="sym-1520522"></a>

## FRDGBuilder::ForceCopyCrossGPU::__anonba985da44402

Source/Runtime/RenderCore/Private/RenderGraphBuilder.cpp, строка 5165 · function

```
TOptional<FRHIGPUMask> FRDGBuilder::ForceCopyCrossGPU::__anonba985da44402(FRDGProducerStatesByPipeline& LastProducers)
```

Лямбда AST · строки 5165–5174

```
5164 Захват лямбды — []
5166 Перебор — for (const FRDGProducerState& LastProducer : LastProducers)
5168   Если (LastProducer.Pass && !LastProducer.Pass->bCulled)
5170     Возвращает LastProducer.Pass->GPUMask
5173 Возвращает {}
```

<a id="sym-1520523"></a>

## FRDGTimingFrame::FInFlightTimingScope::FInFlightTimingScope

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 27 · function

```
FRDGTimingFrame::FInFlightTimingScope::FInFlightTimingScope(DynamicRenderScaling::FBudget const & Budget,FRHIRenderQueryPool * Pool)
```

AST · строки 27–31

```
28 Инициализирует — : Budget(Budget) , Begin(Pool->AllocateQuery()) , End(Pool->AllocateQuery())
31 Пустое тело функции.
```

<a id="sym-1520524"></a>

## FRDGTimingFrame::FRDGTimingFrame

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 45 · function

```
FRDGTimingFrame::FRDGTimingFrame(FRHIRenderQueryPool * QueryPool)
```

AST · строки 45–49

```
46 Инициализирует — : QueryPool(QueryPool)
48 Вызывает Timings.SetAll(uint64(0))
```

<a id="sym-1520525"></a>

## FRDGTimingFrame::~FRDGTimingFrame

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 51 · function

```
FRDGTimingFrame::~FRDGTimingFrame()
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-1520526"></a>

## FRDGTimingFrame::AllocateScope

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 54 · function

```
int32 FRDGTimingFrame::AllocateScope(DynamicRenderScaling::FBudget const & Budget)
```

AST · строки 54–66

```
56 Если (TimingScopes.Num() == 0)
58   Вызывает TimingScopes.Reserve(kTimingScopesPreallocation)
60 Иначе
60   Если (TimingScopes.Num() == TimingScopes.Max())
62     Вызывает TimingScopes.Reserve(TimingScopes.Max() * 2)
65 Возвращает TimingScopes.Emplace(Budget, QueryPool)
```

<a id="sym-1520527"></a>

## FRDGTimingFrame::BeginScope

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 68 · function

```
void FRDGTimingFrame::BeginScope(int32 ScopeIndex,FRHICommandList & RHICmdList)
```

AST · строки 68–72

```
70 Вызывает RHICmdList.EndRenderQuery(TimingScopes[ScopeIndex].Begin.GetQuery())
71 Записывает в TimingScopes[ScopeIndex].bUsed значение true
```

<a id="sym-1520528"></a>

## FRDGTimingFrame::EndScope

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 74 · function

```
void FRDGTimingFrame::EndScope(int32 ScopeIndex,FRHICommandList & RHICmdList)
```

AST · строки 74–78

```
76 Вызывает RHICmdList.EndRenderQuery(TimingScopes[ScopeIndex].End.GetQuery())
77 Записывает в TimingScopes[ScopeIndex].bUsed значение true
```

<a id="sym-1520529"></a>

## FRDGTimingFrame::GatherResults

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 81 · function

```
bool FRDGTimingFrame::GatherResults(bool bWait)
```

AST · строки 81–115

```
83 Вызывает check(IsInRenderingThread())
86 Если (RHIEndFence && !RHIEndFence->IsComplete())
88   Если (!bWait)
89     Возвращает false
91   Вызывает FRHICommandListExecutor::WaitOnRHIThreadFence(RHIEndFence)
93 Записывает в RHIEndFence значение nullptr
96 Цикл — for (; NextScope < TimingScopes.Num(); ++NextScope)
98   Объявляет — FInFlightTimingScope& Scope = TimingScopes[NextScope];
100   Если (!Scope.bUsed)
101     Переходит к следующей итерации — continue;
103   Объявляет — uint64 Begin;
104   Если (!RHIGetRenderQueryResult(Scope.Begin.GetQuery(), Begin, bWait))
105     Возвращает false
107   Объявляет — uint64 End;
108   Если (!RHIGetRenderQueryResult(Scope.End.GetQuery(), End, bWait))
109     Возвращает false
111   Обновляет Timings[Scope.Budget] операцией += с End - Begin
114 Возвращает true
```

<a id="sym-1520530"></a>

## FRDGTimingPool::~FRDGTimingPool

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 124 · prototype

```
FRDGTimingPool::~FRDGTimingPool()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520531"></a>

## FRDGTimingPool::InitRHI

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 126 · function

```
void FRDGTimingPool::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 126–130

```
128 Вызывает check(IsInRenderingThread())
129 Вызывает LatestTimings.SetAll(uint64(0))
```

<a id="sym-1520532"></a>

## FRDGTimingPool::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 132 · function

```
void FRDGTimingPool::ReleaseRHI()
```

AST · строки 132–145

```
134 Вызывает check(IsInRenderingThread())
136 Если (QueryPool)
139   Вызывает GatherResults(/* bWait = */ true)
140   Вызывает check(!Pending && !Recording && !Previous)
143   Вызывает QueryPool.SafeRelease()
```

<a id="sym-1520533"></a>

## FRDGTimingPool::BeginFrame

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 147 · function

```
void FRDGTimingPool::BeginFrame(const DynamicRenderScaling::TMap<bool> & bInIsBudgetEnabled)
```

AST · строки 147–173

```
149 Вызывает check(IsInRenderingThread())
150 Вызывает check(!Recording)
154 Вызывает GatherResults(/* bWait = */ false)
157 Перебор — for (DynamicRenderScaling::FBudget* Budget : *DynamicRenderScaling::FBudget::GetGlobalList())
159   Если (!bInIsBudgetEnabled[*Budget])
160     Переходит к следующей итерации — continue;
162   Вызывает check(DynamicRenderScaling::IsSupported())
164   Если (!QueryPool.IsValid())
166     Записывает в QueryPool значение RHICreateRenderQueryPool(RQT_AbsoluteTime)
169   Записывает в Recording значение new FRDGTimingFrame(QueryPool)
170   Записывает в bIsBudgetRecordingEnabled значение bInIsBudgetEnabled
171   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520534"></a>

## FRDGTimingPool::EndFrame

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 175 · function

```
void FRDGTimingPool::EndFrame(FRHICommandListImmediate & RHICmdList)
```

AST · строки 175–195

```
177 Если (Recording)
179   Записывает в Recording->RHIEndFence значение RHICmdList.RHIThreadFence()
180   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
182   Если (!Pending)
184     Записывает в Pending значение Recording
187   Если (Previous)
189     Записывает в Previous->Next значение Recording
191   Записывает в Previous значение Recording
193   Записывает в Recording значение nullptr
```

<a id="sym-1520535"></a>

## FRDGTimingPool::GatherResults

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 197 · function

```
void FRDGTimingPool::GatherResults(bool bWait)
```

AST · строки 197–210

```
199 Цикл с условием — while (Pending && Pending->GatherResults(bWait))
201   Объявляет — FRDGTimingFrame* Current = Pending;
202   Записывает в LatestTimings значение MoveTemp(Current->Timings)
204   Если (Previous == Current)
205     Записывает в Previous значение nullptr
207   Записывает в Pending значение Current->Next
208   Операция — delete Current
```

<a id="sym-1520536"></a>

## FRDGTimingPool::ShouldRecord

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 212 · function

```
bool FRDGTimingPool::ShouldRecord(DynamicRenderScaling::FBudget const & Budget) const
```

AST · строки 212–216

```
214 Вызывает check(IsInRenderingThread())
215 Возвращает Recording && bIsBudgetRecordingEnabled[Budget]
```

<a id="sym-1520537"></a>

## DynamicRenderScaling::IsSupported

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 235 · function

```
bool DynamicRenderScaling::IsSupported()
```

AST · строки 235–238

```
237 Возвращает GRHISupportsGPUTimestampBubblesRemoval
```

<a id="sym-1520538"></a>

## DynamicRenderScaling::BeginFrame

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 240 · function

```
void DynamicRenderScaling::BeginFrame(const DynamicRenderScaling::TMap<bool> & bIsBudgetEnabled)
```

AST · строки 240–244

```
242 Вызывает check(IsInRenderingThread())
243 Вызывает GRDGTimingPool.BeginFrame(bIsBudgetEnabled)
```

<a id="sym-1520539"></a>

## DynamicRenderScaling::EndFrame

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 246 · function

```
void DynamicRenderScaling::EndFrame()
```

AST · строки 246–249

```
248 Вызывает GRDGTimingPool.EndFrame(FRHICommandListImmediate::Get())
```

<a id="sym-1520540"></a>

## DynamicRenderScaling::GetLatestTimings

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 251 · function

```
const TMap<uint64> & DynamicRenderScaling::GetLatestTimings()
```

Границы Ctags · строки 251–255

```
253 Вызывает check(IsInRenderingThread())
254 Возвращает GRDGTimingPool.LatestTimings
```

<a id="sym-1520541"></a>

## FRDGEventName::FRDGEventName

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 261 · function

```
FRDGEventName::FRDGEventName(int32 NonVariadic,const TCHAR * InEventName)
```

Передаёт управление check с аргументами InEventName != nullptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 261–267

```
266 Вызывает check(InEventName != nullptr)
```

<a id="sym-1520542"></a>

## FRDGEventName::FRDGEventName

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 269 · function

```
FRDGEventName::FRDGEventName(const TCHAR * EventFormat,...)
```

Границы Ctags · строки 269–287

```
274 Ветка препроцессора — #if RDG_EVENTS == RDG_EVENTS_STRING_COPY
275   Если (GRDGValidation != 0)
277     Объявляет — va_list VAList;
278     Вызывает va_start(VAList, EventFormat)
279     Объявляет — TCHAR TempStr[256];
281     Вызывает FCString::GetVarArgs(TempStr, UE_ARRAY_COUNT(TempStr), EventFormat, VAList)
282     Вызывает va_end(VAList)
284     Записывает в FormattedEventName значение TempStr
```

<a id="sym-1520543"></a>

## FRDGEventName::GetTCHAR

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 289 · function

```
const TCHAR * FRDGEventName::GetTCHAR() const
```

AST · строки 289–312

```
291 Ветка препроцессора — #if RDG_EVENTS == RDG_EVENTS_STRING_COPY
294   Если (!FormattedEventName.IsEmpty())
296     Возвращает *FormattedEventName
298   Возвращает EventFormat
300   Ветка препроцессора — #elif RDG_EVENTS == RDG_EVENTS_STRING_REF
304     Возвращает EventFormat
306     Ветка препроцессора — #else
309       Возвращает TEXT("[Compiled Out]")
```

<a id="sym-1520544"></a>

## FRDGScope::GetFullPath

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 314 · function

```
FString FRDGScope::GetFullPath(FRDGEventName const & PassName)
```

AST · строки 314–329

```
316 Объявляет — FString Path = PassName.GetTCHAR();
317 Ветка препроцессора — #if RDG_EVENTS
318   Объявляет — FRHIBreadcrumb::FBuffer Buffer;
319   Цикл — for (FRDGScope* Current = Parent; Current; Current = Current->Parent)
321     Если (FRDGScope_RHI* RHIScope = Current->Get<FRDGScope_RHI>())
323       Записывает в Path значение RHIScope->GetTCHAR(Buffer) / Path
328 Возвращает Path
```

<a id="sym-1520545"></a>

## FRDGScope_Budget::FRDGScope_Budget

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 331 · function

```
FRDGScope_Budget::FRDGScope_Budget(FRDGScopeState & State,DynamicRenderScaling::FBudget const & Budget)
```

AST · строки 331–342

```
332 Инициализирует — : bPop(!State.ScopeState.ActiveBudget)
334 Вызывает checkf(bPop || State.ScopeState.ActiveBudget == &Budget, TEXT("Cannot nest dynamic render scaling budgets."))
335 Записывает в State.ScopeState.ActiveBudget значение &Budget
337 Если (bPop && GRDGTimingPool.ShouldRecord(Budget))
339   Записывает в Frame значение GRDGTimingPool.Recording
340   Записывает в ScopeId значение Frame->AllocateScope(Budget)
```

<a id="sym-1520546"></a>

## FRDGScope_Budget::ImmediateEnd

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 344 · function

```
void FRDGScope_Budget::ImmediateEnd(FRDGScopeState & State)
```

AST · строки 344–350

```
346 Если (bPop)
348   Записывает в State.ScopeState.ActiveBudget значение nullptr
```

<a id="sym-1520547"></a>

## FRDGScope_Budget::BeginGPU

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 352 · function

```
void FRDGScope_Budget::BeginGPU(FRHIComputeCommandList & RHICmdList)
```

AST · строки 352–358

```
354 Если (Frame && RHICmdList.GetPipeline() == ERHIPipeline::Graphics)
356   Вызывает Frame->BeginScope(ScopeId, static_cast<FRHICommandList&>(RHICmdList))
```

<a id="sym-1520548"></a>

## FRDGScope_Budget::EndGPU

Source/Runtime/RenderCore/Private/RenderGraphEvent.cpp, строка 360 · function

```
void FRDGScope_Budget::EndGPU(FRHIComputeCommandList & RHICmdList)
```

AST · строки 360–366

```
362 Если (Frame && RHICmdList.GetPipeline() == ERHIPipeline::Graphics)
364   Вызывает Frame->EndScope(ScopeId, static_cast<FRHICommandList&>(RHICmdList))
```

<a id="sym-1520549"></a>

## FRDGParameterStruct::GetStaticUniformBuffers

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 10 · function

```
FUniformBufferStaticBindings FRDGParameterStruct::GetStaticUniformBuffers() const
```

AST · строки 10–34

```
12 Объявляет — FUniformBufferStaticBindings GlobalUniformBuffers;
14 Цикл — for (uint32 Index = 0, Count = Layout->UniformBuffers.Num(); Index < Count; ++Index)
16   Объявляет — const uint32 MemberOffset = Layout->UniformBuffers[Index].MemberOffset;
17   Объявляет — const FUniformBufferBinding& UniformBuffer = *reinterpret_cast<const FUniformBufferBinding*>(const_cast<uint8*>(Contents + MemberOffset));
19   Если (UniformBuffer && UniformBuffer.IsStatic())
21     Вызывает GlobalUniformBuffers.AddUniformBuffer(UniformBuffer.GetUniformBuffer())
25 Вызывает EnumerateUniformBuffers([&](FRDGUniformBufferBinding UniformBuffer) { if (UniformBuffer.IsStatic()) { GlobalUniformBuffers.AddUniformBuffer(UniformBuffer->GetRHI()); } })
33 Возвращает GlobalUniformBuffers
```

<a id="sym-1520550"></a>

## FRDGParameterStruct::GetStaticUniformBuffers::__anon2e8aa7540102

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 26 · function

```
FRDGParameterStruct::GetStaticUniformBuffers::__anon2e8aa7540102(FRDGUniformBufferBinding UniformBuffer)
```

Лямбда AST · строки 26–31

```
25 Захват лямбды — [&]
27 Если (UniformBuffer.IsStatic())
29   Вызывает GlobalUniformBuffers.AddUniformBuffer(UniformBuffer->GetRHI())
```

<a id="sym-1520551"></a>

## FRDGParameterStruct::GetRenderPassInfo

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 36 · function

```
FRHIRenderPassInfo FRDGParameterStruct::GetRenderPassInfo() const
```

AST · строки 36–117

```
38 Объявляет — const FRenderTargetBindingSlots& RenderTargets = GetRenderTargets();
40 Объявляет — FRHIRenderPassInfo RenderPassInfo;
41 Объявляет — uint32 SampleCount = 0;
42 Объявляет — uint32 RenderTargetIndex = 0;
44 Вызывает RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture(); ERenderTargetStoreAction StoreAction = EnumHasAnyFlags(Texture->Desc.Flags, TexCreate_Memoryless) ? ERenderTargetStoreAction::ENoAction : ERenderTargetStoreAction::EStore; if (ResolveTexture) { // Silently skip the resolve if the resolve texture is the same as the render target texture. if (ResolveTexture != Texture) { StoreAction = ERenderTargetStoreAction::EMultisampleResolve; } else { ResolveTexture = nullptr; } } auto& ColorRenderTarget = RenderPassInfo.ColorRenderTargets[RenderTargetIndex]; ColorRenderTarget.RenderTarget = Texture->GetRHI(); ColorRenderTarget.ResolveTarget = ResolveTexture ? ResolveTexture->GetRHI() : nullptr; ColorRenderTarget.ArraySlice = RenderTarget.GetArraySlice(); ColorRenderTarget.MipIndex = RenderTarget.GetMipIndex(); ColorRenderTarget.Action = MakeRenderTargetActions(RenderTarget.GetLoadAction(), StoreAction); SampleCount |= ColorRenderTarget.RenderTarget->GetNumSamples(); ++RenderTargetIndex; })
74 Объявляет — const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil;
76 Если (FRDGTextureRef Texture = DepthStencil.GetTexture())
78   Объявляет — const FExclusiveDepthStencil ExclusiveDepthStencil = DepthStencil.GetDepthStencilAccess();
79   Объявляет — ERenderTargetStoreAction StoreAction = EnumHasAnyFlags(Texture->Desc.Flags, TexCreate_Memoryless) ? ERenderTargetStoreAction::ENoAction : ERenderTargetStoreAction::EStore;
80   Объявляет — FRDGTextureRef ResolveTexture = DepthStencil.GetResolveTexture();
81   Если (ResolveTexture)
84     Если (ResolveTexture != Texture)
86       Записывает в StoreAction значение ERenderTargetStoreAction::EMultisampleResolve
88     Иначе
90       Записывает в ResolveTexture значение nullptr
94   Объявляет — const ERenderTargetStoreAction DepthStoreAction = ExclusiveDepthStencil.IsUsingDepth() ? StoreAction : ERenderTargetStoreAction::ENoAction;
95   Объявляет — const ERenderTargetStoreAction StencilStoreAction = ExclusiveDepthStencil.IsUsingStencil() ? StoreAction : ERenderTargetStoreAction::ENoAction;
97   Объявляет — auto& DepthStencilTarget = RenderPassInfo.DepthStencilRenderTarget;
98   Записывает в DepthStencilTarget.DepthStencilTarget значение Texture->GetRHI()
99   Записывает в DepthStencilTarget.ResolveTarget значение ResolveTexture ? ResolveTexture->GetRHI() : nullptr
100   Записывает в DepthStencilTarget.Action значение MakeDepthStencilTargetActions( MakeRenderTargetActions(DepthStencil.GetDepthLoadAction(), DepthStoreAction), MakeRenderTargetActions(DepthStencil.GetStencilLoadAction(), StencilStoreAction))
103   Записывает в DepthStencilTarget.ExclusiveDepthStencil значение ExclusiveDepthStencil
105   Обновляет SampleCount операцией |= с DepthStencilTarget.DepthStencilTarget->GetNumSamples()
108 Записывает в RenderPassInfo.ResolveRect значение RenderTargets.ResolveRect
109 Записывает в RenderPassInfo.NumOcclusionQueries значение RenderTargets.NumOcclusionQueries
110 Записывает в RenderPassInfo.SubpassHint значение RenderTargets.SubpassHint
111 Записывает в RenderPassInfo.MultiViewCount значение RenderTargets.MultiViewCount
112 Записывает в RenderPassInfo.ShadingRateTexture значение RenderTargets.ShadingRateTexture ? RenderTargets.ShadingRateTexture->GetRHI() : nullptr
114 Записывает в RenderPassInfo.ShadingRateTextureCombiner значение RenderPassInfo.ShadingRateTexture.IsValid() ? VRSRB_Max : VRSRB_Passthrough
116 Возвращает RenderPassInfo
```

<a id="sym-1520552"></a>

## FRDGParameterStruct::GetRenderPassInfo::__anon2e8aa7540202

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 45 · function

```
FRDGParameterStruct::GetRenderPassInfo::__anon2e8aa7540202(FRenderTargetBinding RenderTarget)
```

Лямбда AST · строки 45–72

```
44 Захват лямбды — [&]
46 Объявляет — FRDGTextureRef Texture = RenderTarget.GetTexture();
47 Объявляет — FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture();
48 Объявляет — ERenderTargetStoreAction StoreAction = EnumHasAnyFlags(Texture->Desc.Flags, TexCreate_Memoryless) ? ERenderTargetStoreAction::ENoAction : ERenderTargetStoreAction::EStore;
50 Если (ResolveTexture)
53   Если (ResolveTexture != Texture)
55     Записывает в StoreAction значение ERenderTargetStoreAction::EMultisampleResolve
57   Иначе
59     Записывает в ResolveTexture значение nullptr
63 Объявляет — auto& ColorRenderTarget = RenderPassInfo.ColorRenderTargets[RenderTargetIndex];
64 Записывает в ColorRenderTarget.RenderTarget значение Texture->GetRHI()
65 Записывает в ColorRenderTarget.ResolveTarget значение ResolveTexture ? ResolveTexture->GetRHI() : nullptr
66 Записывает в ColorRenderTarget.ArraySlice значение RenderTarget.GetArraySlice()
67 Записывает в ColorRenderTarget.MipIndex значение RenderTarget.GetMipIndex()
68 Записывает в ColorRenderTarget.Action значение MakeRenderTargetActions(RenderTarget.GetLoadAction(), StoreAction)
70 Обновляет SampleCount операцией |= с ColorRenderTarget.RenderTarget->GetNumSamples()
71 Операция — ++RenderTargetIndex
```

<a id="sym-1520553"></a>

## FRDGDispatchPassBuilder::CreateCommandList

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 119 · function

```
FRHICommandList * FRDGDispatchPassBuilder::CreateCommandList()
```

AST · строки 119–156

```
121 Объявляет — FRHICommandList* RHICmdList = nullptr;
123 Если (RenderPassInfo && Pass->bParallelExecute && GRHIGlobals.ParallelRenderPasses.Supported)
125   Объявляет — FRHISubCommandList* SubCmdList = new FRHISubCommandList(Pass->GetGPUMask(), RenderPassInfo);
126   Вызывает SubCmdList->SwitchPipeline(Pass->GetPipeline())
128   Вызывает SubCommandLists.Emplace(SubCmdList)
129   Записывает в RHICmdList значение SubCmdList
131 Иначе
133   Записывает в RHICmdList значение new FRHICommandList(Pass->GetGPUMask())
134   Вызывает RHICmdList->SwitchPipeline(Pass->GetPipeline())
137   Если (Pass->bParallelExecute && Pass->CommandLists.IsEmpty())
139     Вызывает FRDGBuilder::PushPreScopes(*RHICmdList, Pass)
140     Вызывает FRDGBuilder::ExecutePassPrologue(*RHICmdList, Pass)
143   Если (RenderPassInfo)
145     Вызывает RHICmdList->BeginRenderPass(*RenderPassInfo, TEXT("DispatchPass"))
148   Вызывает Pass->CommandLists.Emplace(RHICmdList)
151 Вызывает RHICmdList->SetStaticUniformBuffers(StaticUniformBuffers)
153 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::AddDispatchPassCommandList(*Pass, *RHICmdList))
155 Возвращает RHICmdList
```

<a id="sym-1520554"></a>

## FRDGDispatchPassBuilder::AddPrerequisite

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 158 · function

```
void FRDGDispatchPassBuilder::AddPrerequisite(const UE::Tasks::FTask & Task)
```

AST · строки 158–164

```
160 Если (Task.IsValid())
162   Вызывает Prerequisites.Add(Task)
```

<a id="sym-1520555"></a>

## FRDGDispatchPassBuilder::Finish

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 166 · function

```
void FRDGDispatchPassBuilder::Finish()
```

AST · строки 166–215

```
169 Если (!Pass->bParallelExecute)
171   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::EndExecuteDispatchPass(*Pass, nullptr))
172   Вызывает Pass->CommandListsEvent.Trigger()
173   Завершает вызов без значения
176 Объявляет — FRHICommandList* RHICmdList = nullptr;
178 Если (SubCommandLists.Num())
180   Записывает в RHICmdList значение new FRHICommandList(Pass->GetGPUMask())
181   Вызывает RHICmdList->SwitchPipeline(Pass->GetPipeline())
183   Вызывает FRDGBuilder::PushPreScopes(*RHICmdList, Pass)
184   Вызывает FRDGBuilder::ExecutePassPrologue(*RHICmdList, Pass)
186   Вызывает RHICmdList->InsertParallelRenderPass(RenderPassInfo, MoveTemp(SubCommandLists))
188   Вызывает Pass->CommandLists.Emplace(RHICmdList)
189   Вызывает Pass->CommandListsEvent.Trigger()
191 Иначе
193   Объявляет — const bool bEmptyCommandLists = Pass->CommandLists.IsEmpty();
196   Записывает в RHICmdList значение new FRHICommandList(Pass->GetGPUMask())
197   Вызывает Pass->CommandLists.Emplace(RHICmdList)
198   Вызывает Pass->CommandListsEvent.Trigger()
200   Вызывает RHICmdList->SwitchPipeline(Pass->GetPipeline())
202   Если (bEmptyCommandLists)
204     Вызывает FRDGBuilder::PushPreScopes(*RHICmdList, Pass)
205     Вызывает FRDGBuilder::ExecutePassPrologue(*RHICmdList, Pass)
209 Вызывает FRDGBuilder::ExecutePassEpilogue(*RHICmdList, Pass)
210 Вызывает FRDGBuilder::PopPreScopes(*RHICmdList, Pass)
212 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::EndExecuteDispatchPass(*Pass, RHICmdList))
214 Вызывает RHICmdList->FinishRecording()
```

<a id="sym-1520556"></a>

## FRDGBarrierBatchBegin::FRDGBarrierBatchBegin

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 217 · function

```
FRDGBarrierBatchBegin::FRDGBarrierBatchBegin(ERHIPipeline InPipelineToBegin,ERHIPipeline InPipelinesToEnd,const TCHAR * InName,FRDGPass * InPass)
```

AST · строки 217–228

```
218 Инициализирует — : PipelinesToBegin(InPipelineToBegin) , PipelinesToEnd(InPipelinesToEnd) #if RDG_ENABLE_DEBUG , DebugPasses(InPlace, nullptr) , DebugName(InName)
225 Ветка препроцессора — #if RDG_ENABLE_DEBUG
226   Записывает в DebugPasses[InPipelineToBegin] значение InPass
```

<a id="sym-1520557"></a>

## FRDGBarrierBatchBegin::FRDGBarrierBatchBegin

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 230 · function

```
FRDGBarrierBatchBegin::FRDGBarrierBatchBegin(ERHIPipeline InPipelinesToBegin,ERHIPipeline InPipelinesToEnd,const TCHAR * InName,FRDGPassesByPipeline InPasses)
```

AST · строки 230–237

```
231 Инициализирует — : PipelinesToBegin(InPipelinesToBegin) , PipelinesToEnd(InPipelinesToEnd) #if RDG_ENABLE_DEBUG , DebugPasses(InPasses) , DebugName(InName)
237 Пустое тело функции.
```

<a id="sym-1520558"></a>

## FRDGBarrierBatchBegin::AddTransition

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 239 · function

```
void FRDGBarrierBatchBegin::AddTransition(FRDGViewableResource * Resource,FRDGTransitionInfo Info)
```

AST · строки 239–251

```
241 Вызывает Transitions.Add(Info)
242 Записывает в bTransitionNeeded значение true
244 Ветка препроцессора — #if RDG_STATS
245   Операция — GRDGStatTransitionCount++
248 Ветка препроцессора — #if RDG_ENABLE_DEBUG
249   Вызывает DebugTransitionResources.Add(Resource)
```

<a id="sym-1520559"></a>

## FRDGBarrierBatchBegin::AddAlias

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 253 · function

```
void FRDGBarrierBatchBegin::AddAlias(FRDGViewableResource * Resource,const FRHITransientAliasingInfo & Info)
```

AST · строки 253–265

```
255 Вызывает Aliases.Add(Info)
256 Записывает в bTransitionNeeded значение true
258 Ветка препроцессора — #if RDG_STATS
259   Операция — GRDGStatAliasingCount++
262 Ветка препроцессора — #if RDG_ENABLE_DEBUG
263   Вызывает DebugAliasingResources.Add(Resource)
```

<a id="sym-1520560"></a>

## FRDGBarrierBatchBegin::CreateTransition

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 267 · function

```
void FRDGBarrierBatchBegin::CreateTransition(TConstArrayView<FRHITransitionInfo> TransitionsRHI)
```

AST · строки 267–276

```
269 Вызывает check(bTransitionNeeded && !Transition)
270 Записывает в Transition значение RHICreateTransition(FRHITransitionCreateInfo(PipelinesToBegin, PipelinesToEnd, TransitionFlags, TransitionsRHI, Aliases))
272 Если (bSeparateFenceTransitionNeeded)
274   Записывает в SeparateFenceTransition значение RHICreateTransition(FRHITransitionCreateInfo(PipelinesToBegin, PipelinesToEnd))
```

<a id="sym-1520561"></a>

## FRDGBarrierBatchBegin::Submit

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 278 · function

```
void FRDGBarrierBatchBegin::Submit(FRHIComputeCommandList & RHICmdList,ERHIPipeline Pipeline,FRDGTransitionQueue & TransitionsToBegin)
```

AST · строки 278–293

```
280 Если (SeparateFenceTransition)
282   Вызывает TransitionsToBegin.Emplace(SeparateFenceTransition)
285 Если (Transition)
287   Вызывает TransitionsToBegin.Emplace(Transition)
290 Ветка препроцессора — #if RDG_STATS
291   Вызывает GRDGStatTransitionBatchCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1520562"></a>

## FRDGBarrierBatchEnd::GetId

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 295 · function

```
FRDGBarrierBatchEndId FRDGBarrierBatchEnd::GetId() const
```

AST · строки 295–298

```
297 Возвращает FRDGBarrierBatchEndId(Pass->GetHandle(), BarrierLocation)
```

<a id="sym-1520563"></a>

## FRDGBarrierBatchEnd::IsPairedWith

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 300 · function

```
bool FRDGBarrierBatchEnd::IsPairedWith(const FRDGBarrierBatchBegin & BeginBatch) const
```

AST · строки 300–303

```
302 Возвращает GetId() == BeginBatch.BarriersToEnd[Pass->GetPipeline()]
```

<a id="sym-1520564"></a>

## FRDGBarrierBatchBegin::Submit

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 305 · function

```
void FRDGBarrierBatchBegin::Submit(FRHIComputeCommandList & RHICmdList,ERHIPipeline Pipeline)
```

AST · строки 305–314

```
307 Объявляет — FRDGTransitionQueue TransitionsToBegin;
308 Вызывает Submit(RHICmdList, Pipeline, TransitionsToBegin)
310 Если (!TransitionsToBegin.IsEmpty())
312   Вызывает RHICmdList.BeginTransitions(TransitionsToBegin)
```

<a id="sym-1520565"></a>

## FRDGBarrierBatchEnd::AddDependency

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 316 · function

```
void FRDGBarrierBatchEnd::AddDependency(FRDGBarrierBatchBegin * BeginBatch)
```

AST · строки 316–350

```
318 Ветка препроцессора — #if RDG_ENABLE_DEBUG
319   Вызывает check(BeginBatch)
321   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
323     Объявляет — const FRDGPass* BeginPass = BeginBatch->DebugPasses[Pipeline];
324     Если (BeginPass)
326       Вызывает checkf(BeginPass->GetHandle() <= Pass->GetHandle(), TEXT("A transition end batch for pass %s is dependent on begin batch for pass %s."), Pass->GetName(), BeginPass->GetName())
332 Объявляет — const FRDGBarrierBatchEndId Id = GetId();
334 Объявляет — FRDGBarrierBatchEndId& EarliestEndId = BeginBatch->BarriersToEnd[Pass->GetPipeline()];
336 Если (EarliestEndId == Id)
338   Завершает вызов без значения
340 Объявляет — const FRDGBarrierBatchEndId MinId( FRDGPassHandle::Min(EarliestEndId.PassHandle, Id.PassHandle), (ERDGBarrierLocation)FMath::Min((int32)EarliestEndId.BarrierLocation, (int32)Id.BarrierLocation));
344 Если (MinId == Id)
346   Вызывает Dependencies.Add(BeginBatch)
347   Записывает в EarliestEndId значение MinId
```

<a id="sym-1520566"></a>

## FRDGBarrierBatchEnd::Submit

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 352 · function

```
void FRDGBarrierBatchEnd::Submit(FRHIComputeCommandList & RHICmdList,ERHIPipeline Pipeline)
```

AST · строки 352–376

```
354 Объявляет — const FRDGBarrierBatchEndId Id(Pass->GetHandle(), BarrierLocation);
356 Объявляет — FRDGTransitionQueue Transitions;
357 Вызывает Transitions.Reserve(Dependencies.Num())
359 Перебор — for (FRDGBarrierBatchBegin* Dependent : Dependencies)
361   Если (Dependent->BarriersToEnd[Pipeline] == Id)
363     Если (Dependent->SeparateFenceTransition)
365       Вызывает Transitions.Emplace(Dependent->SeparateFenceTransition)
368     Вызывает Transitions.Emplace(Dependent->Transition)
372 Если (!Transitions.IsEmpty())
374   Вызывает RHICmdList.EndTransitions(Transitions)
```

<a id="sym-1520567"></a>

## FRDGPass::GetPrologueBarriersToBegin

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 378 · function

```
FRDGBarrierBatchBegin & FRDGPass::GetPrologueBarriersToBegin(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue)
```

Границы Ctags · строки 378–386

```
380 Если (!PrologueBarriersToBegin)
382   Записывает в PrologueBarriersToBegin значение Allocator.AllocNoDestruct<FRDGBarrierBatchBegin>(Pipeline, Pipeline, TEXT("Prologue"), this)
383   Вызывает CreateQueue.Emplace(PrologueBarriersToBegin)
385 Возвращает *PrologueBarriersToBegin
```

<a id="sym-1520568"></a>

## FRDGPass::GetEpilogueBarriersToBeginForGraphics

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 388 · function

```
FRDGBarrierBatchBegin & FRDGPass::GetEpilogueBarriersToBeginForGraphics(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue)
```

Границы Ctags · строки 388–400

```
390 Если (!EpilogueBarriersToBeginForGraphics)
392   Записывает в EpilogueBarriersToBeginForGraphics значение Allocator.AllocNoDestruct<FRDGBarrierBatchBegin>(Pipeline, ERHIPipeline::Graphics, GetEpilogueBarriersToBeginDebugName(ERHIPipeline::Graphics), this)
393   Если (!EpilogueBarriersToBeginForGraphics->IsTransitionNeeded())
395     Вызывает EpilogueBarriersToBeginForGraphics->Reserve(NumTransitionsToReserve)
396     Вызывает CreateQueue.Emplace(EpilogueBarriersToBeginForGraphics)
399 Возвращает *EpilogueBarriersToBeginForGraphics
```

<a id="sym-1520569"></a>

## FRDGPass::GetEpilogueBarriersToBeginForAsyncCompute

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 402 · function

```
FRDGBarrierBatchBegin & FRDGPass::GetEpilogueBarriersToBeginForAsyncCompute(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue)
```

Границы Ctags · строки 402–410

```
404 Если (!EpilogueBarriersToBeginForAsyncCompute)
406   Записывает в EpilogueBarriersToBeginForAsyncCompute значение Allocator.AllocNoDestruct<FRDGBarrierBatchBegin>(Pipeline, ERHIPipeline::AsyncCompute, GetEpilogueBarriersToBeginDebugName(ERHIPipeline::AsyncCompute), this)
407   Вызывает CreateQueue.Emplace(EpilogueBarriersToBeginForAsyncCompute)
409 Возвращает *EpilogueBarriersToBeginForAsyncCompute
```

<a id="sym-1520570"></a>

## FRDGPass::GetEpilogueBarriersToBeginForAll

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 412 · function

```
FRDGBarrierBatchBegin & FRDGPass::GetEpilogueBarriersToBeginForAll(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue)
```

Границы Ctags · строки 412–420

```
414 Если (!EpilogueBarriersToBeginForAll)
416   Записывает в EpilogueBarriersToBeginForAll значение Allocator.AllocNoDestruct<FRDGBarrierBatchBegin>(Pipeline, ERHIPipeline::All, GetEpilogueBarriersToBeginDebugName(ERHIPipeline::All), this)
417   Вызывает CreateQueue.Emplace(EpilogueBarriersToBeginForAll)
419 Возвращает *EpilogueBarriersToBeginForAll
```

<a id="sym-1520571"></a>

## FRDGPass::GetPrologueBarriersToEnd

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 422 · function

```
FRDGBarrierBatchEnd & FRDGPass::GetPrologueBarriersToEnd(FRDGAllocator & Allocator)
```

Границы Ctags · строки 422–429

```
424 Если (!PrologueBarriersToEnd)
426   Записывает в PrologueBarriersToEnd значение Allocator.AllocNoDestruct<FRDGBarrierBatchEnd>(this, ERDGBarrierLocation::Prologue)
428 Возвращает *PrologueBarriersToEnd
```

<a id="sym-1520572"></a>

## FRDGPass::GetEpilogueBarriersToEnd

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 431 · function

```
FRDGBarrierBatchEnd & FRDGPass::GetEpilogueBarriersToEnd(FRDGAllocator & Allocator)
```

Границы Ctags · строки 431–438

```
433 Если (!EpilogueBarriersToEnd)
435   Записывает в EpilogueBarriersToEnd значение Allocator.AllocNoDestruct<FRDGBarrierBatchEnd>(this, ERDGBarrierLocation::Epilogue)
437 Возвращает *EpilogueBarriersToEnd
```

<a id="sym-1520573"></a>

## FRDGPass::FRDGPass

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 440 · function

```
FRDGPass::FRDGPass(FRDGEventName && InName,FRDGParameterStruct InParameterStruct,ERDGPassFlags InFlags,ERDGPassTaskMode InTaskMode)
```

AST · строки 440–450

```
445 Инициализирует — : Name(Forward<FRDGEventName&&>(InName)) , ParameterStruct(InParameterStruct) , Flags(InFlags) , TaskMode(InTaskMode) , Pipeline(EnumHasAnyFlags(Flags, ERDGPassFlags::AsyncCompute) ? ERHIPipeline::AsyncCompute : ERHIPipeline::Graphics)
450 Пустое тело функции.
```

<a id="sym-1520574"></a>

## FRDGPass::GetName

Source/Runtime/RenderCore/Private/RenderGraphPass.cpp, строка 453 · function

```
const TCHAR * FRDGPass::GetName() const
```

AST · строки 453–464

```
456 Если (!FullPathIfDebug.IsEmpty())
458   Возвращает *FullPathIfDebug
460 Иначе
462   Возвращает Name.GetTCHAR()
```

<a id="sym-1520575"></a>

## GetDebugFilterString

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 91 · function

```
FString GetDebugFilterString(const FString & InputString)
```

AST · строки 91–98

```
93 Если (!InputString.Compare(TEXT("None"), ESearchCase::IgnoreCase))
95   Возвращает {}
97 Возвращает InputString
```

<a id="sym-1520576"></a>

## __anon6f4051380102

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 101 · function

```
__anon6f4051380102()
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — []
102 Записывает в GRDGDebugGraphFilterName значение GetDebugFilterString(CVarRDGDebugGraphFilter.GetValueOnGameThread())
```

<a id="sym-1520577"></a>

## IsDebugAllowed

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 105 · function

```
bool IsDebugAllowed(const FString & FilterString,const TCHAR * Name)
```

AST · строки 105–127

```
107 Если (FilterString.IsEmpty())
109   Возвращает true
112 Объявляет — const bool bInverted = FilterString[0] == '!';
113 Если (FilterString.Len() == 1 && bInverted)
115   Возвращает true
118 Объявляет — const TCHAR* FilterStringRaw = *FilterString;
120 Если (bInverted)
122   Операция — FilterStringRaw++
125 Объявляет — const bool bFound = FCString::Strifind(Name, FilterStringRaw) != nullptr;
126 Возвращает bFound ^ bInverted
```

<a id="sym-1520578"></a>

## IsDebugAllowedForGraph

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 129 · function

```
bool IsDebugAllowedForGraph(const TCHAR * GraphName)
```

Возвращает результат IsDebugAllowed с аргументами GRDGDebugGraphFilterName, GraphName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает IsDebugAllowed(GRDGDebugGraphFilterName, GraphName)
```

<a id="sym-1520579"></a>

## __anon6f4051380202

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 142 · function

```
__anon6f4051380202()
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — []
143 Записывает в GRDGDebugPassFilterName значение GetDebugFilterString(CVarRDGDebugPassFilter.GetValueOnGameThread())
```

<a id="sym-1520580"></a>

## IsDebugAllowedForPass

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 146 · function

```
bool IsDebugAllowedForPass(const TCHAR * PassName)
```

Возвращает результат IsDebugAllowed с аргументами GRDGDebugPassFilterName, PassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает IsDebugAllowed(GRDGDebugPassFilterName, PassName)
```

<a id="sym-1520581"></a>

## __anon6f4051380302

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 159 · function

```
__anon6f4051380302()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — []
160 Записывает в GRDGDebugResourceFilterName значение GetDebugFilterString(CVarRDGDebugResourceFilter.GetValueOnGameThread())
```

<a id="sym-1520582"></a>

## IsDebugAllowedForResource

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 163 · function

```
bool IsDebugAllowedForResource(const TCHAR * ResourceName)
```

Возвращает результат IsDebugAllowed с аргументами GRDGDebugResourceFilterName, ResourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает IsDebugAllowed(GRDGDebugResourceFilterName, ResourceName)
```

<a id="sym-1520583"></a>

## GetClobberValue

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 168 · function

```
float GetClobberValue()
```

AST · строки 168–180

```
170 Выбор ветви — switch (GRDGClobberResources)
172   Ветка 1
173     Возвращает 1000.0f
174   Ветка 2
175     Возвращает NAN
176   Ветка 3
177     Возвращает std::numeric_limits<float>::infinity()
179 Возвращает 0.0f
```

<a id="sym-1520584"></a>

## GetClobberColor

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 182 · function

```
FLinearColor GetClobberColor()
```

AST · строки 182–186

```
184 Объявляет — float ClobberValue = GetClobberValue();
185 Возвращает FLinearColor(ClobberValue, ClobberValue, ClobberValue, ClobberValue)
```

<a id="sym-1520585"></a>

## GetClobberBufferValue

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 188 · function

```
uint32 GetClobberBufferValue()
```

AST · строки 188–194

```
190 Объявляет — float ClobberValue = GetClobberValue();
191 Объявляет — uint32 ClobberValueUint;
192 Вызывает FMemory::Memcpy(&ClobberValueUint, &ClobberValue, sizeof(ClobberValueUint))
193 Возвращает ClobberValueUint
```

<a id="sym-1520586"></a>

## GetClobberDepth

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 196 · function

```
float GetClobberDepth()
```

AST · строки 196–199

```
198 Возвращает 0.123456789f
```

<a id="sym-1520587"></a>

## GetClobberStencil

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 201 · function

```
uint8 GetClobberStencil()
```

AST · строки 201–204

```
203 Возвращает 123
```

<a id="sym-1520588"></a>

## __anon6f4051380402

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 222 · function

```
__anon6f4051380402()
```

Лямбда AST · строки 222–229

```
221 Захват лямбды — []
223 Записывает в GRDGAsyncCompute значение CVarRDGAsyncCompute.GetValueOnGameThread()
225 Если (GRDGDebugFlushGPU)
227   Записывает в GRDGAsyncCompute значение 0
```

<a id="sym-1520589"></a>

## __anon6f4051380502

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 335 · function

```
__anon6f4051380502(IConsoleVariable* Variable)
```

Лямбда AST · строки 335–348

```
334 Захват лямбды — []
336 Если (Variable->GetInt())
338   Если (GRDGParallelExecutePassMax <= 1)
340     Записывает в GRDGParallelExecutePassMax значение 1
343   Если (GRDGParallelExecutePassMax < GRDGParallelExecutePassMin)
345     Записывает в GRDGParallelExecutePassMin значение GRDGParallelExecutePassMax
```

<a id="sym-1520590"></a>

## __anon6f4051380602

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 377 · function

```
__anon6f4051380602(IConsoleVariable* Variable)
```

Лямбда AST · строки 377–405

```
376 Захват лямбды — []
378 Объявляет — static int32 GRDGMergeRenderPassesHistory = GRDGMergeRenderPasses;
379 Объявляет — static int32 GRDGParallelExecutePassMinHistory = GRDGParallelExecutePassMin;
380 Объявляет — static int32 GRDGParallelExecutePassMaxHistory = GRDGParallelExecutePassMax;
382 Объявляет — const int32 CurrentValue = Variable->GetInt();
384 Если (GRDGParallelExecuteStress == CurrentValue)
386   Завершает вызов без значения
389 Если (CurrentValue)
391   Записывает в GRDGMergeRenderPassesHistory значение GRDGMergeRenderPasses
392   Записывает в GRDGParallelExecutePassMinHistory значение GRDGParallelExecutePassMin
393   Записывает в GRDGParallelExecutePassMaxHistory значение GRDGParallelExecutePassMax
395   Записывает в GRDGMergeRenderPasses значение 0
396   Записывает в GRDGParallelExecutePassMin значение 1
397   Записывает в GRDGParallelExecutePassMax значение 1
399 Иначе
401   Записывает в GRDGMergeRenderPasses значение GRDGMergeRenderPassesHistory
402   Записывает в GRDGParallelExecutePassMin значение GRDGParallelExecutePassMinHistory
403   Записывает в GRDGParallelExecutePassMax значение GRDGParallelExecutePassMaxHistory
```

<a id="sym-1520591"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 453 · prototype

```
CSV_DEFINE_CATEGORY(RDGCount,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1520592"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 474 · prototype

```
DEFINE_STAT(STAT_RDG_PassCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520593"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 475 · prototype

```
DEFINE_STAT(STAT_RDG_PassWithParameterCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520594"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 476 · prototype

```
DEFINE_STAT(STAT_RDG_PassCullCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520595"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 477 · prototype

```
DEFINE_STAT(STAT_RDG_RenderPassMergeCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520596"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 478 · prototype

```
DEFINE_STAT(STAT_RDG_PassDependencyCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520597"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 479 · prototype

```
DEFINE_STAT(STAT_RDG_TextureCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520598"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 480 · prototype

```
DEFINE_STAT(STAT_RDG_TextureReferenceCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520599"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 481 · prototype

```
DEFINE_STAT(STAT_RDG_TextureReferenceAverage)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520600"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 482 · prototype

```
DEFINE_STAT(STAT_RDG_BufferCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520601"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 483 · prototype

```
DEFINE_STAT(STAT_RDG_BufferReferenceCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520602"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 484 · prototype

```
DEFINE_STAT(STAT_RDG_BufferReferenceAverage)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520603"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 485 · prototype

```
DEFINE_STAT(STAT_RDG_ViewCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520604"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 486 · prototype

```
DEFINE_STAT(STAT_RDG_TransientTextureCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520605"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 487 · prototype

```
DEFINE_STAT(STAT_RDG_TransientBufferCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520606"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 488 · prototype

```
DEFINE_STAT(STAT_RDG_TransitionCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520607"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 489 · prototype

```
DEFINE_STAT(STAT_RDG_AliasingCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520608"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 490 · prototype

```
DEFINE_STAT(STAT_RDG_TransitionBatchCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520609"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 491 · prototype

```
DEFINE_STAT(STAT_RDG_SetupTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520610"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 492 · prototype

```
DEFINE_STAT(STAT_RDG_CompileTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520611"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 493 · prototype

```
DEFINE_STAT(STAT_RDG_ExecuteTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520612"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 494 · prototype

```
DEFINE_STAT(STAT_RDG_CollectResourcesTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520613"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 495 · prototype

```
DEFINE_STAT(STAT_RDG_CollectBarriersTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520614"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 496 · prototype

```
DEFINE_STAT(STAT_RDG_ClearTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520615"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 497 · prototype

```
DEFINE_STAT(STAT_RDG_FlushRHIResources)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520616"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 498 · prototype

```
DEFINE_STAT(STAT_RDG_MemoryWatermark)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1520617"></a>

## InitRenderGraph

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 500 · function

```
void InitRenderGraph()
```

AST · строки 500–600

```
502 Ветка препроцессора — #if RDG_ENABLE_DEBUG_WITH_ENGINE
503   Если (FParse::Param(FCommandLine::Get(), TEXT("rdgimmediate")))
505     Записывает в GRDGImmediateMode значение 1
508   Объявляет — int32 ValidationValue = 0;
509   Если (FParse::Value(FCommandLine::Get(), TEXT("rdgvalidation="), ValidationValue))
511     Записывает в GRDGValidation значение ValidationValue
514   Если (FParse::Param(FCommandLine::Get(), TEXT("rdgdebugextendresourcelifetimes")))
516     Записывает в GRDGDebugExtendResourceLifetimes значение 1
519   Если (FParse::Param(FCommandLine::Get(), TEXT("rdgtransitionlog")))
522     Записывает в GRDGTransitionLog значение -1
525   Если (FParse::Param(FCommandLine::Get(), TEXT("rdgclobberresources")))
527     Записывает в GRDGClobberResources значение 1
530   Объявляет — int32 OverlapUAVsValue = 0;
531   Если (FParse::Value(FCommandLine::Get(), TEXT("rdgoverlapuavs="), OverlapUAVsValue))
533     Записывает в GRDGOverlapUAVs значение OverlapUAVsValue
536   Объявляет — FString GraphFilter;
537   Если (FParse::Value(FCommandLine::Get(), TEXT("rdgdebuggraphfilter="), GraphFilter))
539     Вызывает CVarRDGDebugGraphFilter->Set(*GraphFilter)
542   Объявляет — FString PassFilter;
543   Если (FParse::Value(FCommandLine::Get(), TEXT("rdgdebugpassfilter="), PassFilter))
545     Вызывает CVarRDGDebugPassFilter->Set(*PassFilter)
548   Объявляет — FString ResourceFilter;
549   Если (FParse::Value(FCommandLine::Get(), TEXT("rdgdebugresourcefilter="), ResourceFilter))
551     Вызывает CVarRDGDebugResourceFilter->Set(*ResourceFilter)
555 Объявляет — int32 TransientAllocatorValue = 0;
556 Если (FParse::Value(FCommandLine::Get(), TEXT("rdgtransientallocator="), TransientAllocatorValue))
558   Записывает в GRDGTransientAllocator значение TransientAllocatorValue
561 Объявляет — int32 CullPassesValue = 0;
562 Если (FParse::Value(FCommandLine::Get(), TEXT("rdgcullpasses="), CullPassesValue))
564   Записывает в GRDGCullPasses значение CullPassesValue
567 Ветка препроцессора — #if RDG_ENABLE_PARALLEL_TASKS
568   Объявляет — int32 ParallelSetupValue = 0;
569   Если (FParse::Value(FCommandLine::Get(), TEXT("rdgparallelsetup="), ParallelSetupValue))
571     Записывает в GRDGParallelSetup значение ParallelSetupValue
574   Объявляет — int32 ParallelExecuteValue = 0;
575   Если (FParse::Value(FCommandLine::Get(), TEXT("rdgparallelexecute="), ParallelExecuteValue))
577     Записывает в GRDGParallelExecute значение ParallelExecuteValue
581 Объявляет — int32 MergeRenderPassesValue = 0;
582 Если (FParse::Value(FCommandLine::Get(), TEXT("rdgmergerenderpasses="), MergeRenderPassesValue))
584   Записывает в GRDGMergeRenderPasses значение MergeRenderPassesValue
587 Объявляет — int32 AsyncComputeValue = 0;
588 Если (FParse::Value(FCommandLine::Get(), TEXT("rdgasynccompute="), AsyncComputeValue))
590   Вызывает CVarRDGAsyncCompute->Set(AsyncComputeValue)
593 Ветка препроцессора — #if RDG_EVENTS
594   Объявляет — int32 RDGEventValue = 0;
595   Если (FParse::Value(FCommandLine::Get(), TEXT("rdgevents="), RDGEventValue))
597     Вызывает CVarRDGEvents->Set(RDGEventValue)
```

<a id="sym-1520618"></a>

## ShutdownRenderGraph

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 602 · function

```
void ShutdownRenderGraph()
```

Передаёт управление FRDGBuilder::WaitForAsyncDeleteTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает FRDGBuilder::WaitForAsyncDeleteTask()
```

<a id="sym-1520619"></a>

## IsParallelMobileEnabled

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 607 · function

```
bool IsParallelMobileEnabled()
```

AST · строки 607–614

```
609 Ветка препроцессора — #if RDG_ENABLE_PARALLEL_TASKS
610   Возвращает (GRDGParallelMobile > 0)
611   Ветка препроцессора — #else
612     Возвращает false
```

<a id="sym-1520620"></a>

## IsParallelExecuteEnabled

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 616 · function

```
bool IsParallelExecuteEnabled(EShaderPlatform ShaderPlatform)
```

AST с фрагментами · строки 616–633

```
618 Возвращает GRDGParallelExecute > 0 && !GRHICommandList.Bypass() && !IsImmediateMode() && !GRDGDebugFlushGPU && !GRDGTransitionLog && (!IsMobilePlatform(ShaderPlatform) || IsParallelMobileEnabled()) && !IsOpenGLPlatform(ShaderPlatform) && !IsVulkanMobileSM5Platform(ShaderPlatform) && GRHISupportsMultithreadedShaderCreation #if WITH_DUMPGPU && !UE::RenderCore::DumpGPU::IsDumpingFrame() #endif // Only run parallel RDG if we have a rendering thread. && IsInActualRenderingThread()
```

<a id="sym-1520621"></a>

## IsParallelSetupEnabled

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 635 · function

```
bool IsParallelSetupEnabled(EShaderPlatform ShaderPlatform)
```

AST с фрагментами · строки 635–651

```
637 Возвращает GRDGParallelSetup > 0 && !GRHICommandList.Bypass() && !IsImmediateMode() && !GRDGTransitionLog && (!IsMobilePlatform(ShaderPlatform) || IsParallelMobileEnabled()) && !IsOpenGLPlatform(ShaderPlatform) && !IsVulkanMobileSM5Platform(ShaderPlatform) && GRHISupportsMultithreadedShaderCreation #if WITH_DUMPGPU && !UE::RenderCore::DumpGPU::IsDumpingFrame() #endif // Only run parallel RDG if we have a rendering thread. && IsInActualRenderingThread()
```

<a id="sym-1520622"></a>

## __anon6f4051380702

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 658 · function

```
__anon6f4051380702
```

Лямбда AST · строки 658–692

```
657 Захват лямбды — []
659 Объявляет — bool bRDGChannelEnabled = false;
660 Вызывает IF_RDG_ENABLE_TRACE(bRDGChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(RDGChannel))
662 Если (FRDGBuilder::IsDumpingFrame() || UE::RHI::GPUProfiler::IsProfiling())
665   Возвращает ERDGScopeMode::AllEventsAndPassNames
669 Объявляет — ERDGScopeMode LocalScopeMode = static_cast<ERDGScopeMode>(CVarRDGEvents.GetValueOnRenderThread());
671 Выбор ветви — switch (LocalScopeMode)
673   Ветка ERDGScopeMode::Disabled
674   Ветка ERDGScopeMode::TopLevelOnly
675   Ветка ERDGScopeMode::AllEvents
677     Если (bRDGChannelEnabled != 0)
679       Записывает в LocalScopeMode значение ERDGScopeMode::AllEventsAndPassNames
681     Выходит из ближайшего цикла или switch — break;
683   Ветка ERDGScopeMode::AllEventsAndPassNames
684     Выходит из ближайшего цикла или switch — break;
686   Ветка default
687     Записывает в LocalScopeMode значение ERDGScopeMode::Disabled
688     Выходит из ближайшего цикла или switch — break;
691 Возвращает LocalScopeMode
```

<a id="sym-1520623"></a>

## FRDGScopeState::FState::FState

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 653 · function

```
FRDGScopeState::FState::FState(bool bInImmediate,bool bInParallelExecute)
```

Границы Ctags · строки 653–694

```
694 Пустое тело функции.
```

<a id="sym-1520624"></a>

## IsExtendedLifetimeResource

Source/Runtime/RenderCore/Private/RenderGraphPrivate.cpp, строка 696 · function

```
bool IsExtendedLifetimeResource(FRDGViewableResource * Resource)
```

AST · строки 696–703

```
698 Ветка препроцессора — #if RDG_ENABLE_DEBUG
699   Возвращает IsDebugAllowedForResource(Resource->Name) && Resource->ReferenceCount != 0 && Resource->ReferenceCount != FRDGViewableResource::DeallocatedReferenceCount
700   Ветка препроцессора — #else
701     Возвращает false
```

<a id="sym-1520625"></a>

## FRDGAllowRHIAccessScope::FRDGAllowRHIAccessScope

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 42 · function

```
FRDGAllowRHIAccessScope::FRDGAllowRHIAccessScope()
```

AST · строки 42–46

```
44 Вызывает check(!GRDGAllowRHIAccess.load(std::memory_order_relaxed))
45 Вызывает GRDGAllowRHIAccess.store(true, std::memory_order_relaxed)
```

<a id="sym-1520626"></a>

## FRDGAllowRHIAccessScope::~FRDGAllowRHIAccessScope

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 48 · function

```
FRDGAllowRHIAccessScope::~FRDGAllowRHIAccessScope()
```

AST · строки 48–52

```
50 Вызывает check(GRDGAllowRHIAccess.load(std::memory_order_relaxed))
51 Вызывает GRDGAllowRHIAccess.store(false, std::memory_order_relaxed)
```

<a id="sym-1520627"></a>

## GetClobberColor

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 58 · prototype

```
FLinearColor GetClobberColor()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520584)

Комментарий исходника

```
Colors for texture / buffer clobbering.
```

<a id="sym-1520628"></a>

## GetClobberBufferValue

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 59 · prototype

```
uint32 GetClobberBufferValue()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520585)

<a id="sym-1520629"></a>

## GetClobberDepth

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 60 · prototype

```
float GetClobberDepth()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520586)

<a id="sym-1520630"></a>

## GetClobberStencil

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 61 · prototype

```
uint8 GetClobberStencil()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520587)

<a id="sym-1520631"></a>

## IsDebugAllowedForGraph

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 63 · prototype

```
bool IsDebugAllowedForGraph(const TCHAR * GraphName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520578)

<a id="sym-1520632"></a>

## IsDebugAllowedForPass

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 64 · prototype

```
bool IsDebugAllowedForPass(const TCHAR * PassName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520580)

<a id="sym-1520633"></a>

## IsDebugAllowedForResource

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 65 · prototype

```
bool IsDebugAllowedForResource(const TCHAR * ResourceName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520582)

<a id="sym-1520634"></a>

## EmitRDGWarning

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 67 · prototype

```
void EmitRDGWarning(const FString & WarningMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1520635"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 123 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(RDGCount)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1520636"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 145 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_PassCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520637"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 146 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_PassWithParameterCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520638"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 147 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_PassCullCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520639"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 148 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_RenderPassMergeCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520640"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 149 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_PassDependencyCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520641"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 150 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_TextureCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520642"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 151 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_TextureReferenceCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520643"></a>

## TRACE_DECLARE_FLOAT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 152 · prototype

```
TRACE_DECLARE_FLOAT_COUNTER_EXTERN(COUNTER_RDG_TextureReferenceAverage)
```

[Одноимённые определения макроса](macros.md#macro-1877)

<a id="sym-1520644"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 153 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_BufferCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520645"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 154 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_BufferReferenceCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520646"></a>

## TRACE_DECLARE_FLOAT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 155 · prototype

```
TRACE_DECLARE_FLOAT_COUNTER_EXTERN(COUNTER_RDG_BufferReferenceAverage)
```

[Одноимённые определения макроса](macros.md#macro-1877)

<a id="sym-1520647"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 156 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_ViewCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520648"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 157 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_TransientTextureCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520649"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 158 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_TransientBufferCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520650"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 159 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_TransitionCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520651"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 160 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_AliasingCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520652"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 161 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(COUNTER_RDG_TransitionBatchCount)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1520653"></a>

## TRACE_DECLARE_MEMORY_COUNTER_EXTERN

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 162 · prototype

```
TRACE_DECLARE_MEMORY_COUNTER_EXTERN(COUNTER_RDG_MemoryWatermark)
```

[Одноимённые определения макроса](macros.md#macro-1879)

<a id="sym-1520654"></a>

## GetEpilogueBarriersToBeginDebugName

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 192 · function

```
const TCHAR * GetEpilogueBarriersToBeginDebugName(ERHIPipeline Pipelines)
```

AST · строки 192–206

```
194 Ветка препроцессора — #if RDG_ENABLE_DEBUG
195   Выбор ветви — switch (Pipelines)
197     Ветка ERHIPipeline::Graphics
198       Возвращает TEXT("Epilogue (For Graphics)")
199     Ветка ERHIPipeline::AsyncCompute
200       Возвращает TEXT("Epilogue (For AsyncCompute)")
201     Ветка ERHIPipeline::All
202       Возвращает TEXT("Epilogue (For All)")
205 Возвращает TEXT("")
```

<a id="sym-1520655"></a>

## SkipUAVBarrier

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 208 · function

```
bool SkipUAVBarrier(FRDGViewHandle PreviousHandle,FRDGViewHandle NextHandle)
```

AST · строки 208–217

```
211 Если (GRDGOverlapUAVs != 0 && NextHandle.IsValid() && PreviousHandle == NextHandle)
213   Возвращает true
216 Возвращает false
```

<a id="sym-1520656"></a>

## IsImmediateMode

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 219 · function

```
bool IsImmediateMode()
```

Результат определяет оператор != для левого операнда GRDGImmediateMode и правого операнда 0.

AST · строки 219–222

```
221 Возвращает GRDGImmediateMode != 0
```

<a id="sym-1520657"></a>

## IsRenderPassMergeEnabled

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 224 · function

```
bool IsRenderPassMergeEnabled(EShaderPlatform ShaderPlatform)
```

AST · строки 224–227

```
226 Возвращает GRDGMergeRenderPasses != 0 && !IsImmediateMode() && FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform) && RHIHasTiledGPU(ShaderPlatform) && !GRDGDebugFlushGPU
```

<a id="sym-1520658"></a>

## IsAsyncComputeSupported

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 229 · function

```
bool IsAsyncComputeSupported(EShaderPlatform ShaderPlatform)
```

AST · строки 229–234

```
233 Возвращает GRDGAsyncCompute > 0 && !IsImmediateMode() && !IsRenderPassMergeEnabled(ShaderPlatform) && GSupportsEfficientAsyncCompute && GRHISupportsSeparateDepthStencilCopyAccess
```

<a id="sym-1520659"></a>

## IsParallelExecuteEnabled

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 236 · prototype

```
bool IsParallelExecuteEnabled(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520620)

<a id="sym-1520660"></a>

## IsParallelSetupEnabled

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 237 · prototype

```
bool IsParallelSetupEnabled(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520621)

<a id="sym-1520661"></a>

## IsExtendedLifetimeResource

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 238 · prototype

```
bool IsExtendedLifetimeResource(FRDGViewableResource * Resource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520624)

<a id="sym-1520662"></a>

## IsAsyncComputeTransientAliasingEnabled

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 240 · function

```
bool IsAsyncComputeTransientAliasingEnabled()
```

AST · строки 240–243

```
242 Возвращает GRDGAsyncComputeTransientAliasing && GRHIGlobals.SupportsAsyncComputeTransientAliasing
```

<a id="sym-1520663"></a>

## EnumerateExtendedLifetimeResources

Source/Runtime/RenderCore/Private/RenderGraphPrivate.h, строка 246 · function

```
void EnumerateExtendedLifetimeResources(ResourceRegistryType & Registry,FunctionType Function)
```

AST · строки 246–262

```
248 Ветка препроцессора — #if RDG_ENABLE_DEBUG
249   Если (GRDGDebugExtendResourceLifetimes)
251     Цикл — for (auto Handle = Registry.Begin(); Handle != Registry.End(); ++Handle)
253       Объявляет — auto* Resource = Registry[Handle];
255       Если (IsExtendedLifetimeResource(Resource))
257         Вызывает Function(Resource)
```

<a id="sym-1520664"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 16 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,FRDGBufferPool_CreateBuffer,NoSync)
```

Передаёт управление GRenderGraphResourcePool.DumpMemoryUsage с аргументами OutputDevice. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 16–24

```
23 Вызывает GRenderGraphResourcePool.DumpMemoryUsage(OutputDevice)
```

<a id="sym-1520665"></a>

## GetAlignedBufferDesc

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 32 · function

```
FRDGBufferDesc GetAlignedBufferDesc(const FRDGBufferDesc & Desc,const TCHAR * InDebugName,ERDGPooledBufferAlignment Alignment)
```

AST · строки 32–55

```
34 Объявляет — const uint64 BufferPageSize = 64 * 1024;
36 Объявляет — FRDGBufferDesc AlignedDesc = Desc;
38 Выбор ветви — switch (Alignment)
40   Ветка ERDGPooledBufferAlignment::PowerOfTwo
41     Записывает в AlignedDesc.NumElements значение FMath::RoundUpToPowerOfTwo(AlignedDesc.BytesPerElement * AlignedDesc.NumElements) / AlignedDesc.BytesPerElement
44   Ветка ERDGPooledBufferAlignment::Page
45     Записывает в AlignedDesc.NumElements значение Align(AlignedDesc.BytesPerElement * AlignedDesc.NumElements, BufferPageSize) / AlignedDesc.BytesPerElement
48 Если (!ensureMsgf(AlignedDesc.NumElements >= Desc.NumElements, TEXT("Alignment caused buffer size overflow for buffer '%s' (AlignedDesc.NumElements: %d < Desc.NumElements: %d)"), InDebugName, AlignedDesc.NumElements, Desc.NumElements))
51   Записывает в AlignedDesc значение Desc
54 Возвращает AlignedDesc
```

<a id="sym-1520666"></a>

## FRDGBufferPool::DumpMemoryUsage

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 57 · function

```
void FRDGBufferPool::DumpMemoryUsage(FOutputDevice & OutputDevice)
```

AST · строки 57–84

```
59 Вызывает OutputDevice.Logf(TEXT("Pooled Buffers:"))
61 Вызывает Mutex.Lock()
62 Объявляет — TArray<TRefCountPtr<FRDGPooledBuffer>> BuffersBySize = AllocatedBuffers;
63 Вызывает Mutex.Unlock()
65 Вызывает Algo::Sort(BuffersBySize, [](const TRefCountPtr<FRDGPooledBuffer>& LHS, const TRefCountPtr<FRDGPooledBuffer>& RHS) { return LHS->GetAlignedSize() > RHS->GetAlignedSize(); })
70 Перебор — for (const TRefCountPtr<FRDGPooledBuffer>& Buffer : BuffersBySize)
72   Объявляет — const uint32 BufferSize = Buffer->GetAlignedSize();
73   Объявляет — const uint32 UnusedForNFrames = FrameCounter - Buffer->LastUsedFrame;
75   Вызывает OutputDevice.Logf( TEXT("  %6.3fMB Name: %s, NumElements: %u, BytesPerElement: %u, UAV: %s, Frames Since Requested: %u"), (float)BufferSize / (1024.0f * 1024.0f), Buffer->Name, Buffer->NumAllocatedElements, Buffer->Desc.BytesPerElement, EnumHasAnyFlags(Buffer->Desc.Usage, EBufferUsageFlags::UnorderedAccess) ? TEXT("Yes") : TEXT("No"), UnusedForNFrames)
```

<a id="sym-1520667"></a>

## FRDGBufferPool::DumpMemoryUsage::__anon54eaa2bf0102

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 66 · function

```
FRDGBufferPool::DumpMemoryUsage::__anon54eaa2bf0102(const TRefCountPtr<FRDGPooledBuffer>& LHS, const TRefCountPtr<FRDGPooledBuffer>& RHS)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает LHS->GetAlignedSize() > RHS->GetAlignedSize()
```

<a id="sym-1520668"></a>

## FRDGBufferPool::TryFindPooledBuffer

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 87 · function

```
FRDGPooledBuffer * FRDGBufferPool::TryFindPooledBuffer(const FRDGBufferDesc & Desc,uint32 DescHash,T && Predicate)
```

AST · строки 87–108

```
89 Цикл — for (int32 Index = 0; Index < AllocatedBufferHashes.Num(); ++Index)
91   Если (AllocatedBufferHashes[Index] != DescHash)
93     Переходит к следующей итерации — continue;
96   Объявляет — FRDGPooledBuffer* Found = AllocatedBuffers[Index];
99   Если (Found->GetRefCount() > 1 || !Predicate(Found))
101     Переходит к следующей итерации — continue;
104   Вызывает check(Found->GetAlignedDesc() == Desc)
105   Возвращает Found
107 Возвращает nullptr
```

<a id="sym-1520669"></a>

## FRDGBufferPool::ScheduleAllocation

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 110 · function

```
FRDGPooledBuffer * FRDGBufferPool::ScheduleAllocation(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGPooledBufferAlignment Alignment,const FRHITransientAllocationFences & Fences)
```

AST · строки 110–135

```
117 Объявляет — const FRDGBufferDesc AlignedDesc = GetAlignedBufferDesc(Desc, Name, Alignment);
118 Объявляет — const uint32 DescHash = GetTypeHash(AlignedDesc);
120 Объявляет — FRDGPooledBuffer* PooledBuffer = TryFindPooledBuffer(AlignedDesc, DescHash, [&](FRDGPooledBuffer* PooledBuffer) { return PooledBuffer->Fences && !FRHITransientAllocationFences::Contains(*PooledBuffer->Fences, Fences); });
125 Если (!PooledBuffer)
127   Записывает в PooledBuffer значение CreateBuffer(RHICmdList, AlignedDesc, DescHash, Name)
131 Записывает в const_cast<FRDGBufferDesc&>(PooledBuffer->Desc).NumElements значение Desc.NumElements
132 Вызывает PooledBuffer->Fences.Reset()
133 Записывает в PooledBuffer->LastUsedFrame значение FrameCounter
134 Возвращает PooledBuffer
```

<a id="sym-1520670"></a>

## FRDGBufferPool::ScheduleAllocation::__anon54eaa2bf0202

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 121 · function

```
FRDGBufferPool::ScheduleAllocation::__anon54eaa2bf0202(FRDGPooledBuffer* PooledBuffer)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&]
122 Возвращает PooledBuffer->Fences && !FRHITransientAllocationFences::Contains(*PooledBuffer->Fences, Fences)
```

<a id="sym-1520671"></a>

## FRDGBufferPool::ScheduleDeallocation

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 137 · function

```
void FRDGBufferPool::ScheduleDeallocation(FRDGPooledBuffer * PooledBuffer,const FRHITransientAllocationFences & Fences)
```

Выполняет присваивание PooledBuffer->Fences из Fences. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в PooledBuffer->Fences значение Fences
```

<a id="sym-1520672"></a>

## FRDGBufferPool::FinishSchedule

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 142 · function

```
void FRDGBufferPool::FinishSchedule(FRHICommandListBase & RHICmdList,FRDGPooledBuffer * PooledBuffer)
```

AST · строки 142–146

```
144 Вызывает PooledBuffer->Fences.Emplace()
145 Вызывает PooledBuffer->SetDebugLabelName(RHICmdList, PooledBuffer->Name)
```

<a id="sym-1520673"></a>

## FRDGBufferPool::FindFreeBuffer

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 148 · function

```
TRefCountPtr<FRDGPooledBuffer> FRDGBufferPool::FindFreeBuffer(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,const TCHAR * InDebugName,ERDGPooledBufferAlignment Alignment)
```

AST · строки 148–167

```
150 Объявляет — const FRDGBufferDesc AlignedDesc = GetAlignedBufferDesc(Desc, InDebugName, Alignment);
151 Объявляет — const uint32 DescHash = GetTypeHash(AlignedDesc);
153 Объявляет — UE::TScopeLock Lock(Mutex);
155 Объявляет — FRDGPooledBuffer* PooledBuffer = TryFindPooledBuffer(AlignedDesc, DescHash);
157 Если (!PooledBuffer)
159   Записывает в PooledBuffer значение CreateBuffer(RHICmdList, AlignedDesc, DescHash, InDebugName)
163 Записывает в const_cast<FRDGBufferDesc&>(PooledBuffer->Desc).NumElements значение Desc.NumElements
164 Записывает в PooledBuffer->LastUsedFrame значение FrameCounter
165 Вызывает PooledBuffer->SetDebugLabelName(RHICmdList, InDebugName)
166 Возвращает PooledBuffer
```

<a id="sym-1520674"></a>

## FRDGBufferPool::CreateBuffer

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 169 · function

```
FRDGPooledBuffer * FRDGBufferPool::CreateBuffer(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,uint32 DescHash,const TCHAR * InDebugName)
```

AST · строки 169–204

```
171 Объявляет — const uint32 NumBytes = Desc.GetSize();
173 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
174   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, FRDGBufferPool_CreateBuffer, CpuChannel) << FRDGBufferPool_CreateBuffer.Name(InDebugName) << FRDGBufferPool_CreateBuffer.SizeInBytes(NumBytes)
179 Вызывает TRACE_COUNTER_ADD(BufferPoolCount, 1)
180 Вызывает TRACE_COUNTER_ADD(BufferPoolCreateCount, 1)
181 Вызывает TRACE_COUNTER_ADD(BufferPoolSize, NumBytes)
183 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/BufferPool"))
184 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
185 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
186 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
188 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(InDebugName, NumBytes, Desc.BytesPerElement, Desc.Usage) .SetInitialState(RHIGetDefaultResourceState(Desc.Usage, false));
192 Объявляет — TRefCountPtr<FRHIBuffer> BufferRHI = RHICmdList.CreateBuffer(CreateDesc);
194 Объявляет — FRDGPooledBuffer* PooledBuffer = new FRDGPooledBuffer(RHICmdList, MoveTemp(BufferRHI), Desc, Desc.NumElements, InDebugName);
195 Вызывает AllocatedBuffers.Add(PooledBuffer)
196 Вызывает AllocatedBufferHashes.Add(DescHash)
198 Если (EnumHasAllFlags(Desc.Usage, EBufferUsageFlags::ReservedResource))
200   Записывает в PooledBuffer->CommittedSizeInBytes значение 0
203 Возвращает PooledBuffer
```

<a id="sym-1520675"></a>

## FRDGBufferPool::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 206 · function

```
void FRDGBufferPool::ReleaseRHI()
```

AST · строки 206–210

```
208 Вызывает AllocatedBuffers.Empty()
209 Вызывает AllocatedBufferHashes.Empty()
```

<a id="sym-1520676"></a>

## FRDGBufferPool::TickPoolElements

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 212 · function

```
void FRDGBufferPool::TickPoolElements()
```

AST · строки 212–251

```
214 Объявляет — const uint32 kFramesUntilRelease = 30;
216 Объявляет — int32 BufferIndex = 0;
217 Объявляет — int32 NumReleasedBuffers = 0;
218 Объявляет — int64 NumReleasedBufferBytes = 0;
220 Объявляет — UE::TScopeLock Lock(Mutex);
222 Цикл с условием — while (BufferIndex < AllocatedBuffers.Num())
224   Объявляет — TRefCountPtr<FRDGPooledBuffer>& Buffer = AllocatedBuffers[BufferIndex];
226   Объявляет — const bool bIsUnused = Buffer.GetRefCount() == 1;
228   Объявляет — const bool bNotRequestedRecently = (FrameCounter - Buffer->LastUsedFrame) > kFramesUntilRelease;
230   Если (bIsUnused && bNotRequestedRecently)
232     Обновляет NumReleasedBufferBytes операцией += с Buffer->GetAlignedDesc().GetSize()
234     Вызывает AllocatedBuffers.RemoveAtSwap(BufferIndex)
235     Вызывает AllocatedBufferHashes.RemoveAtSwap(BufferIndex)
237     Операция — ++NumReleasedBuffers
239   Иначе
241     Операция — ++BufferIndex
245 Вызывает TRACE_COUNTER_SUBTRACT(BufferPoolSize, NumReleasedBufferBytes)
246 Вызывает TRACE_COUNTER_SUBTRACT(BufferPoolCount, NumReleasedBuffers)
247 Вызывает TRACE_COUNTER_SET(BufferPoolReleaseCount, NumReleasedBuffers)
248 Вызывает TRACE_COUNTER_SET(BufferPoolCreateCount, 0)
250 Операция — ++FrameCounter
```

<a id="sym-1520677"></a>

## FRDGTransientRenderTarget::AddRef

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 255 · function

```
uint32 FRDGTransientRenderTarget::AddRef() const
```

AST · строки 255–259

```
257 Вызывает check(LifetimeState == ERDGTransientResourceLifetimeState::Allocated)
258 Возвращает uint32(FPlatformAtomics::InterlockedIncrement(&RefCount))
```

<a id="sym-1520678"></a>

## FRDGTransientRenderTarget::Release

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 261 · function

```
uint32 FRDGTransientRenderTarget::Release()
```

AST · строки 261–278

```
263 Объявляет — const int32 Refs = FPlatformAtomics::InterlockedDecrement(&RefCount);
264 Вызывает check(Refs >= 0)
265 Если (Refs == 0)
267   Вызывает check(LifetimeState == ERDGTransientResourceLifetimeState::Allocated)
268   Если (GRDGTransientResourceAllocator.IsValid())
270     Вызывает GRDGTransientResourceAllocator.AddPendingDeallocation(this)
272   Иначе
274     Операция — delete this
277 Возвращает Refs
```

<a id="sym-1520679"></a>

## FRDGTransientResourceAllocator::InitRHI

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 280 · function

```
void FRDGTransientResourceAllocator::InitRHI(FRHICommandListBase &)
```

AST · строки 280–283

```
282 Записывает в Allocator значение RHICreateTransientResourceAllocator()
```

<a id="sym-1520680"></a>

## FRDGTransientResourceAllocator::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 285 · function

```
void FRDGTransientResourceAllocator::ReleaseRHI()
```

AST · строки 285–309

```
287 Если (Allocator)
289   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
291   Вызывает ReleasePendingDeallocations()
292   Вызывает PendingDeallocationList.Empty()
294   Перебор — for (FRDGTransientRenderTarget* RenderTarget : DeallocatedList)
296     Операция — delete RenderTarget
298   Вызывает DeallocatedList.Empty()
300   Вызывает Allocator->Flush(RHICmdList)
304   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
306   Вызывает Allocator->Release(RHICmdList)
307   Записывает в Allocator значение nullptr
```

<a id="sym-1520681"></a>

## FRDGTransientResourceAllocator::AllocateRenderTarget

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 311 · function

```
TRefCountPtr<FRDGTransientRenderTarget> FRDGTransientResourceAllocator::AllocateRenderTarget(FRHITransientTexture * Texture)
```

AST · строки 311–333

```
313 Вызывает check(Texture)
315 Объявляет — FRDGTransientRenderTarget* RenderTarget = nullptr;
317 Если (!FreeList.IsEmpty())
319   Записывает в RenderTarget значение FreeList.Pop()
321 Иначе
323   Записывает в RenderTarget значение new FRDGTransientRenderTarget()
326 Записывает в RenderTarget->Texture значение Texture
327 Записывает в RenderTarget->Desc значение Translate(Texture->CreateInfo)
328 Записывает в RenderTarget->Desc.DebugName значение Texture->GetName()
329 Записывает в RenderTarget->LifetimeState значение ERDGTransientResourceLifetimeState::Allocated
330 Записывает в RenderTarget->RenderTargetItem.TargetableTexture значение Texture->GetRHI()
331 Записывает в RenderTarget->RenderTargetItem.ShaderResourceTexture значение Texture->GetRHI()
332 Возвращает RenderTarget
```

<a id="sym-1520682"></a>

## FRDGTransientResourceAllocator::Release

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 335 · function

```
void FRDGTransientResourceAllocator::Release(TRefCountPtr<FRDGTransientRenderTarget> && RenderTarget,const FRHITransientAllocationFences & Fences)
```

AST · строки 335–347

```
337 Вызывает check(RenderTarget)
341 Если (RenderTarget->GetRefCount() == 1)
343   Вызывает Allocator->DeallocateMemory(RenderTarget->Texture, Fences)
344   Вызывает RenderTarget->Reset()
345   Записывает в RenderTarget значение nullptr
```

<a id="sym-1520683"></a>

## FRDGTransientResourceAllocator::AddPendingDeallocation

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 349 · function

```
void FRDGTransientResourceAllocator::AddPendingDeallocation(FRDGTransientRenderTarget * RenderTarget)
```

AST · строки 349–366

```
351 Вызывает check(RenderTarget)
352 Вызывает check(RenderTarget->GetRefCount() == 0)
354 Объявляет — FScopeLock Lock(&CS);
356 Если (RenderTarget->Texture)
358   Записывает в RenderTarget->LifetimeState значение ERDGTransientResourceLifetimeState::PendingDeallocation
359   Вызывает PendingDeallocationList.Emplace(RenderTarget)
361 Иначе
363   Записывает в RenderTarget->LifetimeState значение ERDGTransientResourceLifetimeState::Deallocated
364   Вызывает DeallocatedList.Emplace(RenderTarget)
```

<a id="sym-1520684"></a>

## FRDGTransientResourceAllocator::ReleasePendingDeallocations

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.cpp, строка 368 · function

```
void FRDGTransientResourceAllocator::ReleasePendingDeallocations()
```

AST · строки 368–413

```
370 Объявляет — FScopeLock Lock(&CS);
372 Если (!PendingDeallocationList.IsEmpty())
374   Объявляет — TArray<FRHITrackedAccessInfo, SceneRenderingAllocator> EpilogueResourceAccesses;
375   Вызывает EpilogueResourceAccesses.Reserve(PendingDeallocationList.Num())
377   Объявляет — TArray<FRHITransitionInfo, SceneRenderingAllocator> Transitions;
378   Вызывает Transitions.Reserve(PendingDeallocationList.Num())
380   Объявляет — TArray<FRHITransientAliasingInfo, SceneRenderingAllocator> Aliases;
381   Вызывает Aliases.Reserve(PendingDeallocationList.Num())
383   Перебор — for (FRDGTransientRenderTarget* RenderTarget : PendingDeallocationList)
385     Объявляет — FRHITransientAllocationFences Fences(ERHIPipeline::Graphics);
386     Вызывает Fences.SetGraphics(0)
387     Вызывает Allocator->DeallocateMemory(RenderTarget->Texture, Fences)
388     Вызывает Transitions.Emplace(RenderTarget->Texture->GetRHI(), ERHIAccess::Unknown, ERHIAccess::Discard)
389     Вызывает EpilogueResourceAccesses.Emplace(RenderTarget->Texture->GetRHI(), ERHIAccess::Discard, ERHIPipeline::Graphics)
391     Вызывает RenderTarget->Reset()
392     Записывает в RenderTarget->LifetimeState значение ERDGTransientResourceLifetimeState::Deallocated
396   Объявляет — const FRHITransition* Transition = RHICreateTransition(FRHITransitionCreateInfo(ERHIPipeline::Graphics, ERHIPipeline::Graphics, ERHITransitionCreateFlags::None, Transitions, Aliases));
398   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
399   Вызывает RHICmdList.BeginTransition(Transition)
400   Вызывает RHICmdList.EndTransition(Transition)
401   Вызывает RHICmdList.SetTrackedAccess(EpilogueResourceAccesses)
404   Вызывает FreeList.Append(PendingDeallocationList)
405   Вызывает PendingDeallocationList.Reset()
408 Если (!DeallocatedList.IsEmpty())
410   Вызывает FreeList.Append(DeallocatedList)
411   Вызывает DeallocatedList.Reset()
```

<a id="sym-1520685"></a>

## FRDGBufferPool::FRDGBufferPool

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 17 · prototype

```
FRDGBufferPool::FRDGBufferPool()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520686"></a>

## FRDGBufferPool::TickPoolElements

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 20 · prototype

```
void FRDGBufferPool::TickPoolElements()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520676)

Комментарий исходника

```
Call once per frame to trim elements from the pool.
```

<a id="sym-1520687"></a>

## FRDGBufferPool::FindFreeBuffer

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 22 · prototype

```
TRefCountPtr<FRDGPooledBuffer> FRDGBufferPool::FindFreeBuffer(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,const TCHAR * InDebugName,ERDGPooledBufferAlignment Alignment=ERDGPooledBufferAlignment::Page)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520673)

<a id="sym-1520688"></a>

## FRDGBufferPool::FindFreeBuffer

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 24 · function

```
TRefCountPtr<FRDGPooledBuffer> FRDGBufferPool::FindFreeBuffer(const FRDGBufferDesc & Desc,const TCHAR * InDebugName,ERDGPooledBufferAlignment Alignment=ERDGPooledBufferAlignment::Page)
```

AST · строки 24–27

```
26 Возвращает FindFreeBuffer(FRHICommandListImmediate::Get(), Desc, InDebugName, Alignment)
```

<a id="sym-1520689"></a>

## FRDGBufferPool::DumpMemoryUsage

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 29 · prototype

```
void FRDGBufferPool::DumpMemoryUsage(FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520666)

<a id="sym-1520690"></a>

## FRDGBufferPool::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 32 · prototype

```
void FRDGBufferPool::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520675)

<a id="sym-1520691"></a>

## FRDGBufferPool::CreateBuffer

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 34 · prototype

```
FRDGPooledBuffer * FRDGBufferPool::CreateBuffer(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,uint32 DescHash,const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520674)

<a id="sym-1520692"></a>

## FRDGBufferPool::ScheduleAllocation

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 36 · prototype

```
FRDGPooledBuffer * FRDGBufferPool::ScheduleAllocation(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGPooledBufferAlignment Alignment,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520669)

<a id="sym-1520693"></a>

## FRDGBufferPool::ScheduleDeallocation

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 43 · prototype

```
void FRDGBufferPool::ScheduleDeallocation(FRDGPooledBuffer * PooledBuffer,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520671)

<a id="sym-1520694"></a>

## FRDGBufferPool::FinishSchedule

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 45 · prototype

```
void FRDGBufferPool::FinishSchedule(FRHICommandListBase & RHICmdList,FRDGPooledBuffer * PooledBuffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520672)

<a id="sym-1520695"></a>

## FRDGBufferPool::TryFindPooledBuffer

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 48 · prototype

```
FRDGPooledBuffer * FRDGBufferPool::TryFindPooledBuffer(const FRDGBufferDesc & Desc,uint32 DescHash,T && Predicate)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520668)

<a id="sym-1520696"></a>

## FRDGBufferPool::TryFindPooledBuffer

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 50 · function

```
FRDGPooledBuffer * FRDGBufferPool::TryFindPooledBuffer(const FRDGBufferDesc & Desc,uint32 DescHash)
```

AST · строки 50–53

```
52 Возвращает TryFindPooledBuffer(Desc, DescHash, [](FRDGPooledBuffer*) { return true; })
```

<a id="sym-1520697"></a>

## FRDGBufferPool::TryFindPooledBuffer::__anonf32610240102

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 52 · function

```
FRDGBufferPool::TryFindPooledBuffer::__anonf32610240102(FRDGPooledBuffer*)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает true
```

<a id="sym-1520698"></a>

## FRDGTransientRenderTarget::AddRef

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 79 · prototype

```
uint32 FRDGTransientRenderTarget::AddRef() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520677)

<a id="sym-1520699"></a>

## FRDGTransientRenderTarget::Release

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 80 · prototype

```
uint32 FRDGTransientRenderTarget::Release()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520678)

<a id="sym-1520700"></a>

## FRDGTransientRenderTarget::GetRefCount

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 81 · function

```
uint32 FRDGTransientRenderTarget::GetRefCount() const
```

AST · строки 81–81

```
81 Возвращает RefCount
```

<a id="sym-1520701"></a>

## FRDGTransientRenderTarget::IsFree

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 83 · function

```
bool FRDGTransientRenderTarget::IsFree() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-1520702"></a>

## FRDGTransientRenderTarget::IsTracked

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 84 · function

```
bool FRDGTransientRenderTarget::IsTracked() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-1520703"></a>

## FRDGTransientRenderTarget::ComputeMemorySize

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 85 · function

```
uint32 FRDGTransientRenderTarget::ComputeMemorySize() const
```

AST · строки 85–85

```
85 Возвращает 0
```

<a id="sym-1520704"></a>

## FRDGTransientRenderTarget::GetDesc

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 87 · function

```
const FPooledRenderTargetDesc & FRDGTransientRenderTarget::GetDesc() const
```

Границы Ctags · строки 87–87

```
87 Возвращает Desc
```

<a id="sym-1520705"></a>

## FRDGTransientRenderTarget::GetTransientTexture

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 89 · function

```
FRHITransientTexture * FRDGTransientRenderTarget::GetTransientTexture() const
```

AST · строки 89–93

```
91 Вызывает check(LifetimeState == ERDGTransientResourceLifetimeState::Allocated)
92 Возвращает Texture
```

<a id="sym-1520706"></a>

## FRDGTransientRenderTarget::Reset

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 95 · function

```
void FRDGTransientRenderTarget::Reset()
```

AST · строки 95–100

```
97 Записывает в Texture значение nullptr
98 Записывает в RenderTargetItem.ShaderResourceTexture значение nullptr
99 Записывает в RenderTargetItem.TargetableTexture значение nullptr
```

<a id="sym-1520707"></a>

## FRDGTransientRenderTarget::FRDGTransientRenderTarget

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 103 · prototype

```
FRDGTransientRenderTarget::FRDGTransientRenderTarget()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520708"></a>

## FRDGTransientResourceAllocator::Get

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 116 · function

```
IRHITransientResourceAllocator * FRDGTransientResourceAllocator::Get()
```

AST · строки 116–116

```
116 Возвращает Allocator
```

<a id="sym-1520709"></a>

## FRDGTransientResourceAllocator::AllocateRenderTarget

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 118 · prototype

```
TRefCountPtr<FRDGTransientRenderTarget> FRDGTransientResourceAllocator::AllocateRenderTarget(FRHITransientTexture * Texture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520681)

<a id="sym-1520710"></a>

## FRDGTransientResourceAllocator::Release

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 120 · prototype

```
void FRDGTransientResourceAllocator::Release(TRefCountPtr<FRDGTransientRenderTarget> && RenderTarget,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520682)

<a id="sym-1520711"></a>

## FRDGTransientResourceAllocator::ReleasePendingDeallocations

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 122 · prototype

```
void FRDGTransientResourceAllocator::ReleasePendingDeallocations()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520684)

<a id="sym-1520712"></a>

## FRDGTransientResourceAllocator::IsValid

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 124 · function

```
bool FRDGTransientResourceAllocator::IsValid() const
```

Результат определяет оператор != для левого операнда Allocator и правого операнда nullptr.

AST · строки 124–124

```
124 Возвращает Allocator != nullptr
```

<a id="sym-1520713"></a>

## FRDGTransientResourceAllocator::InitRHI

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 127 · prototype

```
void FRDGTransientResourceAllocator::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520679)

<a id="sym-1520714"></a>

## FRDGTransientResourceAllocator::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 128 · prototype

```
void FRDGTransientResourceAllocator::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520680)

<a id="sym-1520715"></a>

## FRDGTransientResourceAllocator::AddPendingDeallocation

Source/Runtime/RenderCore/Private/RenderGraphResourcePool.h, строка 130 · prototype

```
void FRDGTransientResourceAllocator::AddPendingDeallocation(FRDGTransientRenderTarget * RenderTarget)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520683)

<a id="sym-1520716"></a>

## SkipUAVBarrier

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 6 · function

```
bool SkipUAVBarrier(const FRDGSubresourceState & Previous,const FRDGSubresourceState & Next)
```

AST · строки 6–9

```
8 Возвращает SkipUAVBarrier(Previous.NoUAVBarrierFilter.GetUniqueHandle(), Next.NoUAVBarrierFilter.GetUniqueHandle())
```

<a id="sym-1520717"></a>

## FRDGTexture::FRDGTexture

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 11 · function

```
FRDGTexture::FRDGTexture(const TCHAR * InName,const FRDGTextureDesc & InDesc,ERDGTextureFlags InFlags)
```

AST · строки 11–28

```
12 Инициализирует — : FRDGViewableResource(InName, ERDGViewableResourceType::Texture, EnumHasAnyFlags(InFlags, ERDGTextureFlags::SkipTracking), !EnumHasAnyFlags(InFlags, ERDGTextureFlags::ForceImmediateFirstBarrier) && !EnumHasAnyFlags(InDesc.Flags, ETextureCreateFlags::Presentable)) , Desc(InDesc) , Flags(InFlags) , Layout(InDesc) , WholeRange(Layout) , SubresourceCount(Layout.GetSubresourceCount())
19 Если (EnumHasAnyFlags(Desc.Flags, ETextureCreateFlags::Foveation))
21   Записывает в EpilogueAccess значение ERHIAccess::ShadingRateSource
24 Вызывает State.SetNum(SubresourceCount)
25 Вызывает FirstState.SetNum(SubresourceCount)
26 Вызывает MergeState.SetNum(SubresourceCount)
27 Вызывает LastProducers.SetNum(SubresourceCount)
```

<a id="sym-1520718"></a>

## FRDGBuffer::FRDGBuffer

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 30 · function

```
FRDGBuffer::FRDGBuffer(const TCHAR * InName,const FRDGBufferDesc & InDesc,ERDGBufferFlags InFlags)
```

AST · строки 30–35

```
31 Инициализирует — : FRDGViewableResource(InName, ERDGViewableResourceType::Buffer, EnumHasAnyFlags(InFlags, ERDGBufferFlags::SkipTracking), !EnumHasAnyFlags(InFlags, ERDGBufferFlags::ForceImmediateFirstBarrier)) , Desc(InDesc) , Flags(InFlags)
34 Пустое тело функции.
```

<a id="sym-1520719"></a>

## FRDGBuffer::FRDGBuffer

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 37 · function

```
FRDGBuffer::FRDGBuffer(const TCHAR * InName,const FRDGBufferDesc & InDesc,ERDGBufferFlags InFlags,FRDGBufferNumElementsCallback * InNumElementsCallback)
```

AST · строки 37–41

```
38 Инициализирует — : FRDGBuffer(InName, InDesc, InFlags)
40 Записывает в NumElementsCallback значение InNumElementsCallback
```

<a id="sym-1520720"></a>

## FRDGViewableResource::FRDGViewableResource

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 43 · function

```
FRDGViewableResource::FRDGViewableResource(const TCHAR * InName,const ERDGViewableResourceType InType,bool bSkipTracking,bool bInSplitFirstTransition)
```

AST · строки 43–67

```
44 Инициализирует — : FRDGResource(InName) , Type(InType) , bTransient(0) , bForceNonTransient(0) , bSkipLastTransition(0) , bSplitFirstTransition(bInSplitFirstTransition) , bQueuedForUpload(0) , bCollectForAllocate(1) #if RHI_USE_RESOURCE_DEBUG_NAME , bHeapAllocatedDebugName(0) #endif #if RDG_ENABLE_DEBUG , bClobbered(0) #endif , TransientExtractionHint(ETransientExtractionHint::None) , ReferenceCount(IsImmediateMode() ? 1 : 0)
61 Если (bSkipTracking)
63   Вызывает SetExternalAccessMode(ERHIAccess::Mask, ERHIPipeline::All)
64   Записывает в AccessModeState.bLocked значение 1
65   Записывает в AccessModeState.ActiveMode значение AccessModeState.Mode
```

<a id="sym-1520721"></a>

## FRDGSubresourceState::IsMergeAllowed

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 69 · function

```
bool FRDGSubresourceState::IsMergeAllowed(ERDGViewableResourceType ResourceType,const FRDGSubresourceState & Previous,const FRDGSubresourceState & Next)
```

AST · строки 69–133

```
77 Объявляет — const ERHIAccess AccessUnion = Previous.Access | Next.Access;
78 Объявляет — const ERHIAccess DSVMask = ERHIAccess::DSVRead | ERHIAccess::DSVWrite;
81 Если (Previous.Access != Next.Access)
84   Если (EnumHasAnyFlags(Previous.Access, ERHIAccess::ReadOnlyExclusiveMask) && EnumHasAnyFlags(Next.Access, ERHIAccess::WritableMask))
86     Возвращает false
90   Если (EnumHasAnyFlags(Previous.Access, ERHIAccess::WriteOnlyExclusiveMask) && EnumHasAnyFlags(Next.Access, ERHIAccess::ReadableMask))
92     Возвращает false
96   Если (EnumHasAnyFlags(AccessUnion, ERHIAccess::UAVMask) && EnumHasAnyFlags(AccessUnion, ~ERHIAccess::UAVMask))
98     Возвращает false
102   Если (EnumHasAllFlags(AccessUnion, DSVMask) && EnumHasAnyFlags(AccessUnion, ~DSVMask))
104     Возвращает false
108   Если (EnumHasAnyFlags(AccessUnion, ~GRHIMergeableAccessMask))
110     Возвращает false
115 Если (EnumHasAnyFlags(Next.Access, ERHIAccess::UAVMask) && !SkipUAVBarrier(Previous, Next))
117   Возвращает false
121 Если (EnumHasAnyFlags(AccessUnion, ~GRHIMultiPipelineMergeableAccessMask) && Previous.GetPipelines() != Next.GetPipelines())
123   Возвращает false
127 Если (Previous.Flags != Next.Flags)
129   Возвращает false
132 Возвращает true
```

<a id="sym-1520722"></a>

## FRDGSubresourceState::IsTransitionRequired

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 135 · function

```
bool FRDGSubresourceState::IsTransitionRequired(const FRDGSubresourceState & Previous,const FRDGSubresourceState & Next)
```

AST · строки 135–152

```
138 Вызывает check(Next.Access != ERHIAccess::Unknown)
140 Если (Previous.Access != Next.Access || Previous.GetPipelines() != Next.GetPipelines() || Previous.Flags != Next.Flags)
142   Возвращает true
146 Если (EnumHasAnyFlags(Next.Access, ERHIAccess::UAVMask) && !SkipUAVBarrier(Previous, Next))
148   Возвращает true
151 Возвращает false
```

<a id="sym-1520723"></a>

## FRDGPooledBuffer::FRDGPooledBuffer

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 154 · function

```
FRDGPooledBuffer::FRDGPooledBuffer(TRefCountPtr<FRHIBuffer> InBuffer,const FRDGBufferDesc & InDesc,uint32 InNumAllocatedElements,const TCHAR * InName)
```

AST · строки 154–156

```
155 Инициализирует — : FRDGPooledBuffer(FRHICommandListImmediate::Get(), MoveTemp(InBuffer), InDesc, InNumAllocatedElements, InName)
156 Пустое тело функции.
```

<a id="sym-1520724"></a>

## FRDGPooledBuffer::SetDebugLabelName

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 158 · function

```
void FRDGPooledBuffer::SetDebugLabelName(FRHICommandListBase & RHICmdList,const TCHAR * InName)
```

AST · строки 158–183

```
160 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
162   Объявляет — bool bNameUpdated = false;
163   Если (!InName || FCString::Strcmp(Name, InName))
166     Записывает в Name значение InName
168     Вызывает RHICmdList.BindDebugLabelName(GetRHI(), InName)
170     Записывает в bNameUpdated значение true
174   Объявляет — int32 ViewCacheNum = ViewCache.NumItems();
175   Если (bNameUpdated || NameUpdatedViewCacheNum != ViewCacheNum)
177     Записывает в NameUpdatedViewCacheNum значение ViewCacheNum
178     Вызывает ViewCache.SetDebugName(RHICmdList, InName)
180   Ветка препроцессора — #else
181     Записывает в Name значение InName
```

<a id="sym-1520725"></a>

## FRDGUniformBuffer::~FRDGUniformBuffer

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 185 · prototype

```
FRDGUniformBuffer::~FRDGUniformBuffer()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520726"></a>

## FRDGUniformBuffer::InitRHI

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 187 · function

```
void FRDGUniformBuffer::InitRHI()
```

AST с фрагментами · строки 187–201

```
189 Вызывает check(!HasRHI())
191 Фрагмент с неоднозначным синтаксисом — const EUniformBufferValidation Validation =
192 Ветка препроцессора — #if RDG_ENABLE_DEBUG
193   Операция — EUniformBufferValidation::ValidateResources
194   Ветка препроцессора — #else
195     Операция — EUniformBufferValidation::None
198 Объявляет — const FRDGParameterStruct& PassParameters = GetParameters();
199 Записывает в UniformBufferRHI значение RHICreateUniformBuffer(PassParameters.GetContents(), PassParameters.GetLayoutPtr(), UniformBuffer_SingleFrame, Validation)
200 Записывает в ResourceRHI значение UniformBufferRHI
```

<a id="sym-1520727"></a>

## FRDGTexture::GetSubresourceRangeSRV

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 203 · function

```
FRDGTextureSubresourceRange FRDGTexture::GetSubresourceRangeSRV() const
```

AST · строки 203–213

```
205 Объявляет — FRDGTextureSubresourceRange Range = GetSubresourceRange();
209 Записывает в Range.PlaneSlice значение FRHITransitionInfo::kDepthPlaneSlice
210 Записывает в Range.NumPlaneSlices значение 1
212 Возвращает Range
```

<a id="sym-1520728"></a>

## FRDGBuffer::FinalizeDesc

Source/Runtime/RenderCore/Private/RenderGraphResources.cpp, строка 215 · function

```
void FRDGBuffer::FinalizeDesc()
```

AST · строки 215–223

```
217 Если (NumElementsCallback)
219   Записывает в Desc.NumElements значение FMath::Max((*NumElementsCallback)(), 1u)
220   Записывает в *NumElementsCallback значение {}
221   Записывает в NumElementsCallback значение nullptr
```

<a id="sym-1520729"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 15 · prototype

```
RDGChannel,"Render Dependency Graph passes, resources, and transient allocations." UE_TRACE_EVENT_BEGIN(RDGTrace,GraphMessage)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-1520730"></a>

## FRDGTrace::FRDGTrace

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 121 · function

```
FRDGTrace::FRDGTrace()
```

AST · строки 121–123

```
122 Инициализирует — : bEnabled(UE_TRACE_CHANNELEXPR_IS_ENABLED(RDGChannel) && !IsImmediateMode())
123 Пустое тело функции.
```

<a id="sym-1520731"></a>

## FRDGTrace::IsEnabled

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 125 · function

```
bool FRDGTrace::IsEnabled() const
```

AST · строки 125–128

```
127 Возвращает bEnabled
```

<a id="sym-1520732"></a>

## FRDGTrace::OutputGraphBegin

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 130 · function

```
void FRDGTrace::OutputGraphBegin()
```

AST · строки 130–138

```
132 Если (!IsEnabled())
134   Завершает вызов без значения
137 Записывает в GraphStartCycles значение FPlatformTime::Cycles64()
```

<a id="sym-1520733"></a>

## FRDGTrace::OutputGraphEnd

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 140 · function

```
void FRDGTrace::OutputGraphEnd(const FRDGBuilder & GraphBuilder)
```

AST · строки 140–478

```
142 Если (!IsEnabled())
144   Завершает вызов без значения
147 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRDGTrace::OutputGraphEnd)
149 Объявляет — const FRDGPassHandle ProloguePassHandle = GraphBuilder.GetProloguePassHandle();
151 Объявляет — const auto& Passes = GraphBuilder.Passes;
152 Объявляет — const auto& Textures = GraphBuilder.Textures;
153 Объявляет — const auto& Buffers = GraphBuilder.Buffers;
156 Объявляет — const TCHAR* Name = GraphBuilder.BuilderName.GetTCHAR();
158 Объявляет — TArray<uint64> TransientMemoryCommitSizes;
159 Объявляет — TArray<uint64> TransientMemoryCapacities;
160 Объявляет — TArray<uint8> TransientMemoryFlags;
162 Вызывает TransientMemoryCommitSizes.Reserve(TransientAllocationStats.MemoryRanges.Num())
163 Вызывает TransientMemoryCapacities.Reserve(TransientAllocationStats.MemoryRanges.Num())
164 Вызывает TransientMemoryFlags.Reserve(TransientAllocationStats.MemoryRanges.Num())
166 Перебор — for (const auto& MemoryRange : TransientAllocationStats.MemoryRanges)
168   Вызывает TransientMemoryCommitSizes.Emplace(MemoryRange.CommitSize)
169   Вызывает TransientMemoryCapacities.Emplace(MemoryRange.Capacity)
170   Вызывает TransientMemoryFlags.Emplace((uint8)MemoryRange.Flags)
173 Операция — UE_TRACE_LOG(RDGTrace, GraphMessage, RDGChannel) << GraphMessage.Name(Name, uint16(FCString::Strlen(Name))) << GraphMessage.StartCycles(GraphStartCycles) << GraphMessage.EndCycles(FPlatformTime::Cycles64()) << GraphMessage.PassCount(uint32(Passes.Num())) << GraphMessage.TransientMemoryCommitSizes(TransientMemoryCommitSizes.GetData(), (uint16)TransientMemoryCommitSizes.Num()) << GraphMessage.TransientMemoryCapacities(TransientMemoryCapacities.GetData(), (uint16)TransientMemoryCapacities.Num()) << GraphMessage.TransientMemoryFlags(TransientMemoryFlags.GetData(), (uint16)TransientMemoryFlags.Num())
183 Цикл — for (FRDGPassHandle Handle = Passes.Begin(); Handle != Passes.End(); ++Handle)
185   Объявляет — const FRDGPass* Pass = Passes[Handle];
186   Объявляет — const TCHAR* Name = Pass->GetEventName().GetTCHAR();
188   Операция — UE_TRACE_LOG(RDGTrace, PassMessage, RDGChannel) << PassMessage.Name(Name, uint16(FCString::Strlen(Name))) << PassMessage.Handle(Handle.GetIndex()) << PassMessage.GraphicsForkPass(Pass->GetGraphicsForkPass().GetIndexUnchecked()) << PassMessage.GraphicsJoinPass(Pass->GetGraphicsJoinPass().GetIndexUnchecked()) << PassMessage.Textures((const uint32*)Pass->TraceTextures.GetData(), (uint32)Pass->TraceTextures.Num()) << PassMessage.Buffers((const uint32*)Pass->TraceBuffers.GetData(), (uint32)Pass->TraceBuffers.Num()) << PassMessage.Flags(uint16(Pass->GetFlags())) << PassMessage.Pipeline(uint16(Pass->GetPipeline())) << PassMessage.IsCulled(Pass->bCulled != 0) << PassMessage.IsAsyncComputeBegin(Pass->bAsyncComputeBegin != 0) << PassMessage.IsAsyncComputeEnd(Pass->bAsyncComputeEnd != 0) << PassMessage.SkipRenderPassBegin(Pass->bSkipRenderPassBegin != 0) << PassMessage.SkipRenderPassEnd(Pass->bSkipRenderPassEnd != 0) << PassMessage.IsParallelExecuteBegin(Pass->bParallelExecuteBegin != 0) << PassMessage.IsParallelExecuteEnd(Pass->bParallelExecuteEnd != 0) << PassMessage.IsParallelExecute(Pass->bParallelExecute != 0) << PassMessage.IsParallelExecuteAllowed(Pass->TaskMode != ERDGPassTaskMode::Inline) << PassMessage.IsParallelExecuteAsyncAllowed(Pass->TaskMode == ERDGPassTaskMode::Async) << PassMessage.IsHandleType32Bits(true)
210 Ветка препроцессора — #if RDG_EVENTS
212   Объявляет — auto DumpScopes = [&](FRDGScope* Current, auto& DumpScopes) { if (!Current || Current->bVisited) return; Current->bVisited = true; DumpScopes(Current->Parent, DumpScopes); if (FRDGScope_RHI* RHIScope = Current->Get<FRDGScope_RHI>()) { if (Current->CPUFirstPass && Current->CPULastPass) { FRHIBreadcrumb::FBuffer Buffer; const TCHAR* Name = RHIScope->GetTCHAR(Buffer); uint32 Depth = 0; for (FRDGScope* Scope = Current; Scope->Parent; Scope = Scope->Parent) { if (Scope->Get<FRDGScope_RHI>()) { if (Scope->CPUFirstPass && Scope->CPULastPass) { Depth++; } } } UE_TRACE_LOG(RDGTrace, ScopeMessage, RDGChannel) << ScopeMessage.Name(Name, uint16(FCString::Strlen(Name))) << ScopeMessage.FirstPass(Current->CPUFirstPass->GetHandle().GetIndexUnchecked()) << ScopeMessage.LastPass(Current->CPULastPass->GetHandle().GetIndexUnchecked()) << ScopeMessage.Depth(Depth) << ScopeMessage.IsHandleType32Bits(true); } } };
250   Цикл — for (FRDGPassHandle Handle = Passes.Begin(); Handle != Passes.End(); ++Handle)
252     Объявляет — const FRDGPass* Pass = Passes[Handle];
253     Вызывает DumpScopes(Pass->Scope, DumpScopes)
258 Объявляет — struct FTransientAllocation { TArray<uint64> OffsetMins; TArray<uint64> OffsetMaxs; TArray<uint16> MemoryRanges; bool bCacheHit = false; void Reset() { OffsetMins.Reset(); OffsetMaxs.Reset(); MemoryRanges.Reset(); bCacheHit = false; } void Fill(const FRHITransientAllocationStats& Stats, const FRHITransientResource* Resource) { const FRHITransientAllocationStats::FAllocationArray& Allocations = Stats.Resources.FindChecked(Resource); for (const FRHITransientAllocationStats::FAllocation& Allocation : Allocations) { OffsetMins.Emplace(Allocation.OffsetMin); OffsetMaxs.Emplace(Allocation.OffsetMax); MemoryRanges.Emplace(Allocation.MemoryRangeIndex); } bCacheHit = Resource->GetAcquireCount() > 1; } } TransientAllocation;
289 Объявляет — FRDGPassHandle TransientAcquirePass;
290 Объявляет — FRDGPassHandle TransientDiscardPass;
292 Объявляет — const auto FillTransientResourceArrays = [&](const FRHITransientResource* Resource, bool bRemoveFromStats) { TransientAllocation.Reset(); TransientAcquirePass = {}; TransientDiscardPass = {}; if (Resource) { TransientAllocation.Fill(TransientAllocationStats, Resource); if (Resource->GetAcquirePass() != FRHITransientResource::kInvalidPassIndex) { TransientAcquirePass = FRDGPassHandle(Resource->GetAcquirePass()); } if (Resource->GetDiscardPass() != FRHITransientResource::kInvalidPassIndex) { TransientDiscardPass = FRDGPassHandle(Resource->GetDiscardPass()); } if (bRemoveFromStats) { TransientAllocationStats.Resources.Remove(Resource); } } };
319 Цикл — for (FRDGTextureHandle Handle = Textures.Begin(); Handle != Textures.End(); ++Handle)
321   Объявляет — const FRDGTexture* Texture = Textures[Handle];
323   Объявляет — uint64 SizeInBytes = 0;
324   Если (FRHITexture* TextureRHI = Texture->GetRHIUnchecked())
326     Если (Texture->TransientTexture)
328       Записывает в SizeInBytes значение Texture->TransientTexture->GetSize()
330     Иначе
332       Записывает в SizeInBytes значение RHIComputeMemorySize(TextureRHI)
336   Объявляет — const bool bRemoveFromStats = true;
337   Вызывает FillTransientResourceArrays(Texture->TransientTexture, bRemoveFromStats)
339   Операция — UE_TRACE_LOG(RDGTrace, TextureMessage, RDGChannel) << TextureMessage.Name(Texture->Name, uint16(FCString::Strlen(Texture->Name))) << TextureMessage.Handle(Handle.GetIndex()) << TextureMessage.NextOwnerHandle(Texture->NextOwner.GetIndexUnchecked()) << TextureMessage.Order(Texture->TraceOrder) << TextureMessage.Passes((const uint32*)Texture->TracePasses.GetData(), (uint32)Texture->TracePasses.Num()) << TextureMessage.TransientAllocationOffsetMins(TransientAllocation.OffsetMins.GetData(), TransientAllocation.OffsetMins.Num()) << TextureMessage.TransientAllocationOffsetMaxs(TransientAllocation.OffsetMaxs.GetData(), TransientAllocation.OffsetMaxs.Num()) << TextureMessage.TransientAllocationMemoryRanges(TransientAllocation.MemoryRanges.GetData(), TransientAllocation.MemoryRanges.Num()) << TextureMessage.TransientAcquirePass(TransientAcquirePass.GetIndexUnchecked()) << TextureMessage.TransientDiscardPass(TransientDiscardPass.GetIndexUnchecked()) << TextureMessage.SizeInBytes(SizeInBytes) << TextureMessage.CreateFlags(uint32(Texture->Desc.Flags)) << TextureMessage.Dimension(uint32(Texture->Desc.Dimension)) << TextureMessage.Format(uint32(Texture->Desc.Format)) << TextureMessage.ExtentX(Texture->Desc.Extent.X) << TextureMessage.ExtentY(Texture->Desc.Extent.Y) << TextureMessage.Depth(Texture->Desc.Depth) << TextureMessage.ArraySize(Texture->Desc.ArraySize) << TextureMessage.NumMips(Texture->Desc.NumMips) << TextureMessage.NumSamples(Texture->Desc.NumSamples) << TextureMessage.IsExternal(bool(Texture->bExternal)) << TextureMessage.IsExtracted(bool(Texture->bExtracted)) << TextureMessage.IsCulled(bool(Texture->ReferenceCount == 0)) << TextureMessage.IsTrackingSkipped(EnumHasAnyFlags(Texture->Flags, ERDGTextureFlags::SkipTracking)) << TextureMessage.IsTransient(bool(Texture->bTransient)) << TextureMessage.IsTransientUntracked(false) << TextureMessage.IsTransientCacheHit(TransientAllocation.bCacheHit) << TextureMessage.IsHandleType32Bits(true)
370 Цикл — for (FRDGBufferHandle Handle = Buffers.Begin(); Handle != Buffers.End(); ++Handle)
372   Объявляет — const FRDGBuffer* Buffer = Buffers[Handle];
374   Объявляет — const bool bRemoveFromStats = true;
375   Вызывает FillTransientResourceArrays(Buffer->TransientBuffer, bRemoveFromStats)
377   Операция — UE_TRACE_LOG(RDGTrace, BufferMessage, RDGChannel) << BufferMessage.Name(Buffer->Name, uint16(FCString::Strlen(Buffer->Name))) << BufferMessage.Handle(Buffer->Handle.GetIndex()) << BufferMessage.NextOwnerHandle(Buffer->NextOwner.GetIndexUnchecked()) << BufferMessage.Order(Buffer->TraceOrder) << BufferMessage.Passes((const uint32*)Buffer->TracePasses.GetData(), (uint32)Buffer->TracePasses.Num()) << BufferMessage.TransientAllocationOffsetMins(TransientAllocation.OffsetMins.GetData(), TransientAllocation.OffsetMins.Num()) << BufferMessage.TransientAllocationOffsetMaxs(TransientAllocation.OffsetMaxs.GetData(), TransientAllocation.OffsetMaxs.Num()) << BufferMessage.TransientAllocationMemoryRanges(TransientAllocation.MemoryRanges.GetData(), TransientAllocation.MemoryRanges.Num()) << BufferMessage.TransientAcquirePass(TransientAcquirePass.GetIndexUnchecked()) << BufferMessage.TransientDiscardPass(TransientDiscardPass.GetIndexUnchecked()) << BufferMessage.UsageFlags(uint32(Buffer->Desc.Usage)) << BufferMessage.BytesPerElement(Buffer->Desc.BytesPerElement) << BufferMessage.NumElements(Buffer->Desc.NumElements) << BufferMessage.IsExternal(bool(Buffer->bExternal)) << BufferMessage.IsExtracted(bool(Buffer->bExtracted)) << BufferMessage.IsCulled(bool(Buffer->ReferenceCount == 0)) << BufferMessage.IsTrackingSkipped(EnumHasAnyFlags(Buffer->Flags, ERDGBufferFlags::SkipTracking)) << BufferMessage.IsTransient(bool(Buffer->bTransient)) << BufferMessage.IsTransientUntracked(false) << BufferMessage.IsTransientCacheHit(TransientAllocation.bCacheHit) << BufferMessage.IsHandleType32Bits(true)
401 Объявляет — int32 TextureIndex = Textures.Num();
402 Объявляет — int32 BufferIndex = Buffers.Num();
404 Перебор — for (auto KeyValue : TransientAllocationStats.Resources)
406   Объявляет — const FRHITransientResource* Resource = KeyValue.Key;
408   Если (!Resource->IsAcquired())
410     Переходит к следующей итерации — continue;
413   Объявляет — const bool bRemoveFromStats = false;
414   Вызывает FillTransientResourceArrays(Resource, bRemoveFromStats)
416   Если (Resource->GetResourceType() == ERHITransientResourceType::Texture)
418     Объявляет — const FRHITransientTexture* Texture = static_cast<const FRHITransientTexture*>(Resource);
420     Операция — UE_TRACE_LOG(RDGTrace, TextureMessage, RDGChannel) << TextureMessage.Name(Texture->GetName(), uint16(FCString::Strlen(Texture->GetName()))) << TextureMessage.Handle(TextureIndex) << TextureMessage.TransientAllocationOffsetMins(TransientAllocation.OffsetMins.GetData(), TransientAllocation.OffsetMins.Num()) << TextureMessage.TransientAllocationOffsetMaxs(TransientAllocation.OffsetMaxs.GetData(), TransientAllocation.OffsetMaxs.Num()) << TextureMessage.TransientAllocationMemoryRanges(TransientAllocation.MemoryRanges.GetData(), TransientAllocation.MemoryRanges.Num()) << TextureMessage.TransientAcquirePass(TransientAcquirePass.GetIndexUnchecked()) << TextureMessage.TransientDiscardPass(TransientDiscardPass.GetIndexUnchecked()) << TextureMessage.SizeInBytes(Resource->GetSize()) << TextureMessage.CreateFlags(uint32(Texture->CreateInfo.Flags)) << TextureMessage.Dimension(uint32(Texture->CreateInfo.Dimension)) << TextureMessage.Format(uint32(Texture->CreateInfo.Format)) << TextureMessage.ExtentX(Texture->CreateInfo.Extent.X) << TextureMessage.ExtentY(Texture->CreateInfo.Extent.Y) << TextureMessage.Depth(Texture->CreateInfo.Depth) << TextureMessage.ArraySize(Texture->CreateInfo.ArraySize) << TextureMessage.NumMips(Texture->CreateInfo.NumMips) << TextureMessage.NumSamples(Texture->CreateInfo.NumSamples) << TextureMessage.IsExternal(false) << TextureMessage.IsExtracted(false) << TextureMessage.IsCulled(false) << TextureMessage.IsTrackingSkipped(false) << TextureMessage.IsTransient(true) << TextureMessage.IsTransientUntracked(true) << TextureMessage.IsTransientCacheHit(TransientAllocation.bCacheHit) << TextureMessage.IsHandleType32Bits(true)
447     Операция — TextureIndex++
449   Иначе
451     Объявляет — const FRHITransientBuffer* Buffer = static_cast<const FRHITransientBuffer*>(Resource);
453     Операция — UE_TRACE_LOG(RDGTrace, BufferMessage, RDGChannel) << BufferMessage.Name(Buffer->GetName(), uint16(FCString::Strlen(Buffer->GetName()))) << BufferMessage.Handle(BufferIndex) << BufferMessage.TransientAllocationOffsetMins(TransientAllocation.OffsetMins.GetData(), TransientAllocation.OffsetMins.Num()) << BufferMessage.TransientAllocationOffsetMaxs(TransientAllocation.OffsetMaxs.GetData(), TransientAllocation.OffsetMaxs.Num()) << BufferMessage.TransientAllocationMemoryRanges(TransientAllocation.MemoryRanges.GetData(), TransientAllocation.MemoryRanges.Num()) << BufferMessage.TransientAcquirePass(TransientAcquirePass.GetIndexUnchecked()) << BufferMessage.TransientDiscardPass(TransientDiscardPass.GetIndexUnchecked()) << BufferMessage.UsageFlags(uint32(Buffer->CreateInfo.Usage)) << BufferMessage.BytesPerElement(Buffer->CreateInfo.Stride) << BufferMessage.NumElements(Buffer->CreateInfo.Size / Buffer->CreateInfo.Stride) << BufferMessage.IsExternal(false) << BufferMessage.IsExtracted(false) << BufferMessage.IsCulled(false) << BufferMessage.IsTrackingSkipped(false) << BufferMessage.IsTransient(true) << BufferMessage.IsTransientUntracked(true) << BufferMessage.IsTransientCacheHit(TransientAllocation.bCacheHit) << BufferMessage.IsHandleType32Bits(true)
473     Операция — BufferIndex++
477 Вызывает UE_TRACE_LOG(RDGTrace, GraphEndMessage, RDGChannel)
```

<a id="sym-1520734"></a>

## FRDGTrace::OutputGraphEnd::__anonf70ba5ec0102

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 213 · function

```
FRDGTrace::OutputGraphEnd::__anonf70ba5ec0102(FRDGScope* Current, auto& DumpScopes)
```

Лямбда AST · строки 213–248

```
212 Захват лямбды — [&]
214 Если (!Current || Current->bVisited)
215   Завершает вызов без значения
217 Записывает в Current->bVisited значение true
218 Вызывает DumpScopes(Current->Parent, DumpScopes)
220 Если (FRDGScope_RHI* RHIScope = Current->Get<FRDGScope_RHI>())
222   Если (Current->CPUFirstPass && Current->CPULastPass)
224     Объявляет — FRHIBreadcrumb::FBuffer Buffer;
225     Объявляет — const TCHAR* Name = RHIScope->GetTCHAR(Buffer);
227     Объявляет — uint32 Depth = 0;
229     Цикл — for (FRDGScope* Scope = Current; Scope->Parent; Scope = Scope->Parent)
231       Если (Scope->Get<FRDGScope_RHI>())
233         Если (Scope->CPUFirstPass && Scope->CPULastPass)
235           Операция — Depth++
240     Операция — UE_TRACE_LOG(RDGTrace, ScopeMessage, RDGChannel) << ScopeMessage.Name(Name, uint16(FCString::Strlen(Name))) << ScopeMessage.FirstPass(Current->CPUFirstPass->GetHandle().GetIndexUnchecked()) << ScopeMessage.LastPass(Current->CPULastPass->GetHandle().GetIndexUnchecked()) << ScopeMessage.Depth(Depth) << ScopeMessage.IsHandleType32Bits(true)
```

<a id="sym-1520735"></a>

## FRDGTrace::OutputGraphEnd::FTransientAllocation::Reset

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 265 · function

```
void FRDGTrace::OutputGraphEnd::FTransientAllocation::Reset()
```

AST · строки 265–271

```
267 Вызывает OffsetMins.Reset()
268 Вызывает OffsetMaxs.Reset()
269 Вызывает MemoryRanges.Reset()
270 Записывает в bCacheHit значение false
```

<a id="sym-1520736"></a>

## FRDGTrace::OutputGraphEnd::FTransientAllocation::Fill

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 273 · function

```
void FRDGTrace::OutputGraphEnd::FTransientAllocation::Fill(const FRHITransientAllocationStats & Stats,const FRHITransientResource * Resource)
```

AST · строки 273–285

```
275 Объявляет — const FRHITransientAllocationStats::FAllocationArray& Allocations = Stats.Resources.FindChecked(Resource);
277 Перебор — for (const FRHITransientAllocationStats::FAllocation& Allocation : Allocations)
279   Вызывает OffsetMins.Emplace(Allocation.OffsetMin)
280   Вызывает OffsetMaxs.Emplace(Allocation.OffsetMax)
281   Вызывает MemoryRanges.Emplace(Allocation.MemoryRangeIndex)
284 Записывает в bCacheHit значение Resource->GetAcquireCount() > 1
```

<a id="sym-1520737"></a>

## FRDGTrace::OutputGraphEnd::__anonf70ba5ec0202

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 293 · function

```
FRDGTrace::OutputGraphEnd::__anonf70ba5ec0202(const FRHITransientResource* Resource, bool bRemoveFromStats)
```

Лямбда AST · строки 293–317

```
292 Захват лямбды — [&]
294 Вызывает TransientAllocation.Reset()
295 Записывает в TransientAcquirePass значение {}
296 Записывает в TransientDiscardPass значение {}
298 Если (Resource)
300   Вызывает TransientAllocation.Fill(TransientAllocationStats, Resource)
302   Если (Resource->GetAcquirePass() != FRHITransientResource::kInvalidPassIndex)
304     Записывает в TransientAcquirePass значение FRDGPassHandle(Resource->GetAcquirePass())
307   Если (Resource->GetDiscardPass() != FRHITransientResource::kInvalidPassIndex)
309     Записывает в TransientDiscardPass значение FRDGPassHandle(Resource->GetDiscardPass())
312   Если (bRemoveFromStats)
314     Вызывает TransientAllocationStats.Resources.Remove(Resource)
```

<a id="sym-1520738"></a>

## FRDGTrace::AddResource

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 480 · function

```
void FRDGTrace::AddResource(FRDGViewableResource * Resource)
```

AST · строки 480–483

```
482 Записывает в Resource->TraceOrder значение ResourceOrder++
```

<a id="sym-1520739"></a>

## FRDGTrace::AddTexturePassDependency

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 485 · function

```
void FRDGTrace::AddTexturePassDependency(FRDGTexture * Texture,FRDGPass * Pass)
```

AST · строки 485–494

```
487 Если (!IsEnabled())
489   Завершает вызов без значения
492 Вызывает Pass->TraceTextures.Add(Texture->Handle)
493 Вызывает Texture->TracePasses.Add(Pass->Handle)
```

<a id="sym-1520740"></a>

## FRDGTrace::AddBufferPassDependency

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 496 · function

```
void FRDGTrace::AddBufferPassDependency(FRDGBuffer * Buffer,FRDGPass * Pass)
```

AST · строки 496–505

```
498 Если (!IsEnabled())
500   Завершает вызов без значения
503 Вызывает Pass->TraceBuffers.Add(Buffer->Handle)
504 Вызывает Buffer->TracePasses.Add(Pass->Handle)
```

<a id="sym-1520741"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 512 · prototype

```
RenderTrace,RDGPassNameSpecMessage,NoSync|Important UE_TRACE_EVENT_FIELD(uint32,NameID)
```

[Одноимённые определения макроса](macros.md#macro-1992)

<a id="sym-1520742"></a>

## GetOrRegisterPassName

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 556 · function

```
uint32 GetOrRegisterPassName(const FRDGPass & Pass)
```

AST · строки 556–640

```
558 Ветка препроцессора — #if RDG_EVENTS != RDG_EVENTS_NONE
559   Объявляет — const FRDGEventName& EventName = Pass.GetEventName();
560   Объявляет — const TCHAR* PassName = EventName.GetTCHAR();
561   Объявляет — bool bNeedsStringHash = false;
562   Объявляет — int32 PassNameLen = 0;
564   Ветка препроцессора — #if RDG_EVENTS == RDG_EVENTS_STRING_COPY
568     Записывает в bNeedsStringHash значение EventName.HasFormattedString()
569     Если (GRDGTraceUseFullPassNames)
571       Объявляет — const TCHAR* FullPassName = Pass.GetName();
574       Если (FullPassName != PassName)
576         Записывает в PassName значение FullPassName
577         Записывает в bNeedsStringHash значение true
582   Объявляет — uint64 Hash;
583   Если (bNeedsStringHash)
588     Записывает в Hash значение 0xcbf29ce484222325ull
589     Объявляет — const TCHAR* Cursor = PassName;
590     Цикл — for(; *Cursor; ++Cursor)
592       Обновляет Hash операцией ^= с static_cast<uint64>(*Cursor)
593       Обновляет Hash операцией *= с 0x100000001b3ull
595     Записывает в PassNameLen значение static_cast<int32>(Cursor - PassName)
597   Иначе
600     Записывает в Hash значение reinterpret_cast<uintptr_t>(PassName)
605   Объявляет — UE::TSharedLock<UE::FSharedMutex> ReadLock(GRDGPassNamesLock);
606   Если (const uint32* ExistingID = GRDGPassNameMap.Find(Hash))
608     Возвращает *ExistingID
612   Объявляет — uint32 NewNameID;
616   Объявляет — UE::TUniqueLock<UE::FSharedMutex> WriteLock(GRDGPassNamesLock);
617   Если (const uint32* ExistingID = GRDGPassNameMap.Find(Hash))
619     Возвращает *ExistingID
622   Записывает в NewNameID значение GRDGNextPassNameID++
623   Вызывает GRDGPassNameMap.Add(Hash, NewNameID)
626   Если (PassNameLen == 0)
629     Записывает в PassNameLen значение FCString::Strlen(PassName)
632   Операция — UE_TRACE_LOG(RenderTrace, RDGPassNameSpecMessage, RenderTraceChannel, PassNameLen * sizeof(ANSICHAR)) << RDGPassNameSpecMessage.NameID(NewNameID) << RDGPassNameSpecMessage.Name(PassName, PassNameLen)
636   Возвращает NewNameID
637   Ветка препроцессора — #else
638     Возвращает 0
```

<a id="sym-1520743"></a>

## RenderTracing::BeginExecuteRDGPass

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 645 · function

```
void RenderTracing::BeginExecuteRDGPass(const FRDGPass & Pass,const FRHICommandListBase & CmdList)
```

AST · строки 645–660

```
647 Если (!IsEnabled(ERenderTracingChannels::RDGPasses))
649   Завершает вызов без значения
652 Объявляет — const uint32 NameID = GetOrRegisterPassName(Pass);
654 Операция — RENDER_TRACE_LOG(BeginExecuteRDGPass) << RENDER_TRACE_VALUE(BeginExecuteRDGPass, PassID, reinterpret_cast<uintptr_t>(&Pass)) << RENDER_TRACE_VALUE(BeginExecuteRDGPass, NameID, NameID) << RENDER_TRACE_VALUE(BeginExecuteRDGPass, CmdListID, reinterpret_cast<uintptr_t>(&CmdList)) << RENDER_TRACE_VALUE(BeginExecuteRDGPass, PassFlags, static_cast<uint16>(Pass.GetFlags())) << RENDER_TRACE_VALUE(BeginExecuteRDGPass, TaskMode, static_cast<uint8>(Pass.GetTaskMode()))
```

<a id="sym-1520744"></a>

## RenderTracing::EndExecuteRDGPass

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 662 · function

```
void RenderTracing::EndExecuteRDGPass(const FRDGPass & Pass)
```

AST · строки 662–671

```
664 Если (!IsEnabled(ERenderTracingChannels::RDGPasses))
666   Завершает вызов без значения
669 Операция — RENDER_TRACE_LOG(EndExecuteRDGPass) << RENDER_TRACE_VALUE(EndExecuteRDGPass, PassID, reinterpret_cast<uintptr_t>(&Pass))
```

<a id="sym-1520745"></a>

## RenderTracing::BeginExecuteDispatchPass

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 673 · function

```
void RenderTracing::BeginExecuteDispatchPass(const FRDGDispatchPass & Pass)
```

AST · строки 673–685

```
675 Если (!IsEnabled(ERenderTracingChannels::RDGPasses))
677   Завершает вызов без значения
680 Объявляет — const uint32 NameID = GetOrRegisterPassName(Pass);
682 Операция — RENDER_TRACE_LOG(BeginExecuteDispatchPass) << RENDER_TRACE_VALUE(BeginExecuteDispatchPass, PassID, reinterpret_cast<uintptr_t>(&Pass)) << RENDER_TRACE_VALUE(BeginExecuteDispatchPass, NameID, NameID)
```

<a id="sym-1520746"></a>

## RenderTracing::AddDispatchPassCommandList

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 687 · function

```
void RenderTracing::AddDispatchPassCommandList(const FRDGDispatchPass & Pass,const FRHICommandListBase & CmdList)
```

AST · строки 687–697

```
689 Если (!IsEnabled(ERenderTracingChannels::RDGPasses))
691   Завершает вызов без значения
694 Операция — RENDER_TRACE_LOG(AddDispatchPassCommandList) << RENDER_TRACE_VALUE(AddDispatchPassCommandList, PassID, reinterpret_cast<uintptr_t>(&Pass)) << RENDER_TRACE_VALUE(AddDispatchPassCommandList, CmdListID, reinterpret_cast<uintptr_t>(&CmdList))
```

<a id="sym-1520747"></a>

## RenderTracing::EndExecuteDispatchPass

Source/Runtime/RenderCore/Private/RenderGraphTrace.cpp, строка 699 · function

```
void RenderTracing::EndExecuteDispatchPass(const FRDGDispatchPass & Pass,const FRHICommandListBase * EpilogueCmdList)
```

AST · строки 699–709

```
701 Если (!IsEnabled(ERenderTracingChannels::RDGPasses))
703   Завершает вызов без значения
706 Операция — RENDER_TRACE_LOG(EndExecuteDispatchPass) << RENDER_TRACE_VALUE(EndExecuteDispatchPass, PassID, reinterpret_cast<uintptr_t>(&Pass)) << RENDER_TRACE_VALUE(EndExecuteDispatchPass, EpilogueCmdListID, reinterpret_cast<uintptr_t>(EpilogueCmdList))
```

<a id="sym-1520748"></a>

## ClearUnusedGraphResourcesImpl

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 22 · function

```
void ClearUnusedGraphResourcesImpl(const FShaderParameterBindings & ShaderBindings,const FShaderParametersMetadata * ParametersMetadata,void * InoutParameters,std::initializer_list<FRDGResourceRef> ExcludeList)
```

AST · строки 22–101

```
28 Объявляет — const auto& GraphResources = ParametersMetadata->GetLayout().GraphResources;
30 Объявляет — int32 ShaderResourceIndex = 0;
31 Объявляет — int32 BindlessResourceIndex = 0;
32 Объявляет — int32 GraphUniformBufferId = 0;
33 Объявляет — uint8* const Base = reinterpret_cast<uint8*>(InoutParameters);
35 Цикл — for (int32 GraphResourceIndex = 0, GraphResourceCount = GraphResources.Num(); GraphResourceIndex < GraphResourceCount; GraphResourceIndex++)
37   Объявляет — const EUniformBufferBaseType Type = GraphResources[GraphResourceIndex].MemberType;
38   Объявляет — const uint16 ByteOffset = GraphResources[GraphResourceIndex].MemberOffset;
40   Если (Type == UBMT_RDG_TEXTURE || Type == UBMT_RDG_TEXTURE_SRV || Type == UBMT_RDG_TEXTURE_NON_PIXEL_SRV || Type == UBMT_RDG_TEXTURE_UAV || Type == UBMT_RDG_BUFFER_SRV || Type == UBMT_RDG_BUFFER_UAV || Type == UBMT_RESOURCE_COLLECTION)
48     Объявляет — const TMemoryImageArray<FShaderParameterBindings::FResourceParameter>& ResourceParameters = ShaderBindings.ResourceParameters;
49     Объявляет — const int32 ShaderResourceCount = ResourceParameters.Num();
50     Цикл — for (; ShaderResourceIndex < ShaderResourceCount && ResourceParameters[ShaderResourceIndex].ByteOffset < ByteOffset; ++ShaderResourceIndex)
54     Если (ShaderResourceIndex < ShaderResourceCount && ResourceParameters[ShaderResourceIndex].ByteOffset == ByteOffset)
56       Переходит к следующей итерации — continue;
59     Объявляет — const TMemoryImageArray<FShaderParameterBindings::FBindlessResourceParameter>& BindlessResourceParameters = ShaderBindings.BindlessResourceParameters;
60     Объявляет — const int32 BindlessResourceCount = BindlessResourceParameters.Num();
61     Цикл — for (; BindlessResourceIndex < BindlessResourceCount && BindlessResourceParameters[BindlessResourceIndex].ByteOffset < ByteOffset; BindlessResourceIndex++)
65     Если (BindlessResourceIndex < BindlessResourceCount && BindlessResourceParameters[BindlessResourceIndex].ByteOffset == ByteOffset)
67       Переходит к следующей итерации — continue;
70   Иначе
70     Если (Type == UBMT_RDG_UNIFORM_BUFFER)
72       Если (GraphUniformBufferId < ShaderBindings.GraphUniformBuffers.Num() && ByteOffset == ShaderBindings.GraphUniformBuffers[GraphUniformBufferId].ByteOffset)
74         Операция — GraphUniformBufferId++
75         Переходит к следующей итерации — continue;
78       Объявляет — const FRDGUniformBufferBinding& UniformBuffer = *reinterpret_cast<FRDGUniformBufferBinding*>(Base + ByteOffset);
79       Если (!UniformBuffer || UniformBuffer.IsStatic())
81         Переходит к следующей итерации — continue;
84     Иначе
86       Переходит к следующей итерации — continue;
89   Объявляет — FRDGResourceRef* ResourcePtr = reinterpret_cast<FRDGResourceRef*>(Base + ByteOffset);
91   Перебор — for (FRDGResourceRef ExcludeResource : ExcludeList)
93     Если (*ResourcePtr == ExcludeResource)
95       Переходит к следующей итерации — continue;
99   Записывает в *ResourcePtr значение nullptr
```

<a id="sym-1520749"></a>

## ClearUnusedGraphResourcesImpl

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 103 · function

```
void ClearUnusedGraphResourcesImpl(TArrayView<const FShaderParameterBindings * > ShaderBindingsList,const FShaderParametersMetadata * ParametersMetadata,void * InoutParameters,std::initializer_list<FRDGResourceRef> ExcludeList)
```

AST · строки 103–197

```
109 Объявляет — const auto& GraphResources = ParametersMetadata->GetLayout().GraphResources;
111 Объявляет — TArray<int32, TInlineAllocator<SF_NumFrequencies>> ShaderResourceIds;
112 Объявляет — TArray<int32, TInlineAllocator<SF_NumFrequencies>> BindlessResourceIds;
113 Объявляет — TArray<int32, TInlineAllocator<SF_NumFrequencies>> GraphUniformBufferIds;
114 Вызывает ShaderResourceIds.SetNumZeroed(ShaderBindingsList.Num())
115 Вызывает BindlessResourceIds.SetNumZeroed(ShaderBindingsList.Num())
116 Вызывает GraphUniformBufferIds.SetNumZeroed(ShaderBindingsList.Num())
118 Объявляет — auto Base = reinterpret_cast<uint8*>(InoutParameters);
120 Цикл — for (int32 GraphResourceIndex = 0, GraphResourceCount = GraphResources.Num(); GraphResourceIndex < GraphResourceCount; GraphResourceIndex++)
122   Объявляет — EUniformBufferBaseType Type = GraphResources[GraphResourceIndex].MemberType;
123   Объявляет — uint16 ByteOffset = GraphResources[GraphResourceIndex].MemberOffset;
124   Объявляет — bool bResourceIsUsed = false;
126   Если (Type == UBMT_RDG_TEXTURE || Type == UBMT_RDG_TEXTURE_SRV || Type == UBMT_RDG_TEXTURE_NON_PIXEL_SRV || Type == UBMT_RDG_TEXTURE_UAV || Type == UBMT_RDG_BUFFER_SRV || Type == UBMT_RDG_BUFFER_UAV || Type == UBMT_RESOURCE_COLLECTION)
134     Цикл — for (int32 Index = 0; Index < ShaderBindingsList.Num(); ++Index)
137       Объявляет — const auto& ResourceParameters = ShaderBindingsList[Index]->ResourceParameters;
138       Объявляет — int32& ShaderResourceId = ShaderResourceIds[Index];
139       Цикл — for (; ShaderResourceId < ResourceParameters.Num() && ResourceParameters[ShaderResourceId].ByteOffset < ByteOffset; ++ShaderResourceId)
142       Обновляет bResourceIsUsed операцией |= с ShaderResourceId < ResourceParameters.Num() && ByteOffset == ResourceParameters[ShaderResourceId].ByteOffset
145       Если (!bResourceIsUsed)
147         Объявляет — const auto& BindlessResourceParameters = ShaderBindingsList[Index]->BindlessResourceParameters;
148         Объявляет — int32& BindlessResourceId = BindlessResourceIds[Index];
149         Цикл — for (; BindlessResourceId < BindlessResourceParameters.Num() && BindlessResourceParameters[BindlessResourceId].ByteOffset < ByteOffset; ++BindlessResourceId)
152         Обновляет bResourceIsUsed операцией |= с BindlessResourceId < BindlessResourceParameters.Num() && ByteOffset == BindlessResourceParameters[BindlessResourceId].ByteOffset
156   Иначе
156     Если (Type == UBMT_RDG_UNIFORM_BUFFER)
158       Цикл — for (int32 Index = 0; Index < ShaderBindingsList.Num(); ++Index)
160         Объявляет — const auto& GraphUniformBuffers = ShaderBindingsList[Index]->GraphUniformBuffers;
161         Объявляет — int32& GraphUniformBufferId = GraphUniformBufferIds[Index];
162         Цикл — for (; GraphUniformBufferId < GraphUniformBuffers.Num() && GraphUniformBuffers[GraphUniformBufferId].ByteOffset < ByteOffset; ++GraphUniformBufferId)
165         Обновляет bResourceIsUsed операцией |= с GraphUniformBufferId < GraphUniformBuffers.Num() && ByteOffset == GraphUniformBuffers[GraphUniformBufferId].ByteOffset
168       Объявляет — const FRDGUniformBufferBinding& UniformBuffer = *reinterpret_cast<const FRDGUniformBufferBinding*>(Base + ByteOffset);
169       Если (!UniformBuffer || UniformBuffer.IsStatic())
171         Переходит к следующей итерации — continue;
174     Иначе
177       Переходит к следующей итерации — continue;
180   Если (bResourceIsUsed)
182     Переходит к следующей итерации — continue;
185   Объявляет — FRDGResourceRef* ResourcePtr = reinterpret_cast<FRDGResourceRef*>(Base + ByteOffset);
187   Перебор — for (FRDGResourceRef ExcludeResource : ExcludeList)
189     Если (*ResourcePtr == ExcludeResource)
191       Переходит к следующей итерации — continue;
195   Записывает в *ResourcePtr значение nullptr
```

<a id="sym-1520750"></a>

## RegisterExternalTextureWithFallback

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 199 · function

```
FRDGTextureRef RegisterExternalTextureWithFallback(FRDGBuilder & GraphBuilder,const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,const TRefCountPtr<IPooledRenderTarget> & FallbackPooledTexture)
```

AST · строки 199–213

```
204 Вызывает ensureMsgf(FallbackPooledTexture.IsValid(), TEXT("RegisterExternalTextureWithDummyFallback() requires a valid fallback pooled texture."))
205 Если (ExternalPooledTexture.IsValid())
207   Возвращает GraphBuilder.RegisterExternalTexture(ExternalPooledTexture)
209 Иначе
211   Возвращает GraphBuilder.RegisterExternalTexture(FallbackPooledTexture)
```

<a id="sym-1520751"></a>

## CreateTextureMSAA

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 215 · function

```
FRDGTextureMSAA CreateTextureMSAA(FRDGBuilder & GraphBuilder,FRDGTextureDesc Desc,const TCHAR * NameMultisampled,const TCHAR * NameResolved,ETextureCreateFlags ResolveFlagsToAdd)
```

AST · строки 215–247

```
221 Объявляет — const bool bForceSeparateTargetAndShaderResource = Desc.NumSamples > 1 && RHISupportsSeparateMSAAAndResolveTextures(GMaxRHIShaderPlatform);
223 Если (LIKELY(bForceSeparateTargetAndShaderResource))
225   Объявляет — FRDGTextureMSAA Texture(GraphBuilder.CreateTexture(Desc, NameMultisampled));
227   Записывает в Desc.NumSamples значение 1
228   Объявляет — ETextureCreateFlags ResolveFlags = TexCreate_ShaderResource;
229   Если (EnumHasAnyFlags(Desc.Flags, TexCreate_DepthStencilTargetable))
231     Обновляет ResolveFlags операцией |= с TexCreate_DepthStencilResolveTarget
233   Иначе
235     Обновляет ResolveFlags операцией |= с TexCreate_ResolveTargetable
237   Обновляет ResolveFlags операцией &= с ~(TexCreate_Memoryless)
239   Записывает в Desc.Flags значение ResolveFlags | ResolveFlagsToAdd
240   Записывает в Texture.Resolve значение GraphBuilder.CreateTexture(Desc, NameResolved)
242   Возвращает Texture
245 Обновляет Desc.Flags операцией |= с TexCreate_ShaderResource
246 Возвращает FRDGTextureMSAA(GraphBuilder.CreateTexture(Desc, NameResolved))
```

<a id="sym-1520752"></a>

## FDrawTexturePS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 256 · prototype

```
FDrawTexturePS::DECLARE_GLOBAL_SHADER(FDrawTexturePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1520753"></a>

## FDrawTexturePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 257 · prototype

```
FDrawTexturePS::SHADER_USE_PARAMETER_STRUCT(FDrawTexturePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1520754"></a>

## AddCopyTexturePass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 268 · function

```
void AddCopyTexturePass(FRDGBuilder & GraphBuilder,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 268–294

```
274 Если (InputTexture == OutputTexture)
276   Завершает вызов без значения
279 Объявляет — const FRDGTextureDesc& InputDesc = InputTexture->Desc;
280 Объявляет — const FRDGTextureDesc& OutputDesc = OutputTexture->Desc;
282 Объявляет — FCopyTextureParameters* Parameters = GraphBuilder.AllocParameters<FCopyTextureParameters>();
283 Записывает в Parameters->Input значение InputTexture
284 Записывает в Parameters->Output значение OutputTexture
286 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("CopyTexture(%s -> %s)", InputTexture->Name, OutputTexture->Name), Parameters, ERDGPassFlags::Copy, [InputTexture, OutputTexture, CopyInfo](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.CopyTexture(InputTexture->GetRHI(), OutputTexture->GetRHI(), CopyInfo); })
```

<a id="sym-1520755"></a>

## AddCopyTexturePass::__anonc1d96b6e0102

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 291 · function

```
AddCopyTexturePass::__anonc1d96b6e0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [InputTexture, OutputTexture, CopyInfo]
292 Вызывает RHICmdList.CopyTexture(InputTexture->GetRHI(), OutputTexture->GetRHI(), CopyInfo)
```

<a id="sym-1520756"></a>

## AddDrawTexturePass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 296 · function

```
void AddDrawTexturePass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture,const FRDGDrawTextureInfo & DrawInfo)
```

AST · строки 296–379

```
303 Если (InputTexture == OutputTexture)
305   Завершает вызов без значения
308 Объявляет — const FRDGTextureDesc& InputDesc = InputTexture->Desc;
309 Объявляет — const FRDGTextureDesc& OutputDesc = OutputTexture->Desc;
312 Если (InputDesc.Format == OutputDesc.Format)
314   Объявляет — FRHICopyTextureInfo CopyInfo;
317   Записывает в CopyInfo.Size значение FIntVector(DrawInfo.Size.X, DrawInfo.Size.Y, 0)
318   Записывает в CopyInfo.SourcePosition значение FIntVector(DrawInfo.SourcePosition.X, DrawInfo.SourcePosition.Y, 0)
319   Записывает в CopyInfo.DestPosition значение FIntVector(DrawInfo.DestPosition.X, DrawInfo.DestPosition.Y, 0)
320   Записывает в CopyInfo.SourceSliceIndex значение DrawInfo.SourceSliceIndex
321   Записывает в CopyInfo.DestSliceIndex значение DrawInfo.DestSliceIndex
322   Записывает в CopyInfo.NumSlices значение DrawInfo.NumSlices
323   Записывает в CopyInfo.SourceMipIndex значение DrawInfo.SourceMipIndex
324   Записывает в CopyInfo.DestMipIndex значение DrawInfo.DestMipIndex
325   Записывает в CopyInfo.NumMips значение DrawInfo.NumMips
327   Вызывает AddCopyTexturePass(GraphBuilder, InputTexture, OutputTexture, CopyInfo)
329 Иначе
331   Объявляет — const FIntPoint DrawSize = DrawInfo.Size == FIntPoint::ZeroValue ? OutputDesc.Extent : DrawInfo.Size;
334   Объявляет — const ERenderTargetLoadAction LoadAction = (DrawInfo.DestPosition == FIntPoint::ZeroValue && DrawSize == OutputDesc.Extent) ? ERenderTargetLoadAction::ENoAction : ERenderTargetLoadAction::ELoad;
338   Объявляет — TShaderMapRef<FDrawTexturePS> PixelShader(ShaderMap);
340   Цикл — for (uint32 MipIndex = 0; MipIndex < DrawInfo.NumMips; ++MipIndex)
342     Объявляет — const int32 SourceMipIndex = MipIndex + DrawInfo.SourceMipIndex;
343     Объявляет — const int32 DestMipIndex = MipIndex + DrawInfo.DestMipIndex;
344     Объявляет — FRDGTextureSRVDesc SRVDesc = FRDGTextureSRVDesc::CreateForMipLevel(InputTexture, SourceMipIndex);
348     Если (InputTexture->Desc.IsTextureArray())
350       Записывает в SRVDesc.NumArraySlices значение 1
351       Записывает в SRVDesc.DimensionOverride значение ETextureDimension::Texture2D
354     Цикл — for (uint32 SliceIndex = 0; SliceIndex < DrawInfo.NumSlices; ++SliceIndex)
356       Объявляет — const int32 SourceSliceIndex = SliceIndex + DrawInfo.SourceSliceIndex;
357       Объявляет — const int32 DestSliceIndex = SliceIndex + DrawInfo.DestSliceIndex;
359       Записывает в SRVDesc.FirstArraySlice значение SourceSliceIndex
361       Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FDrawTexturePS::FParameters>();
362       Записывает в PassParameters->InputTexture значение GraphBuilder.CreateSRV(SRVDesc)
363       Записывает в PassParameters->InputOffset значение DrawInfo.SourcePosition
364       Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, LoadAction, DestMipIndex, DestSliceIndex)
366       Объявляет — const FIntRect ViewRect(DrawInfo.DestPosition, DrawInfo.DestPosition + DrawSize);
368       Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("DrawTexture ([%s, Mip: %d, Slice: %d] -> [%s, Mip: %d, Slice: %d])", InputTexture->Name, SourceMipIndex, SourceSliceIndex, OutputTexture->Name, DestMipIndex, DestSliceIndex), PixelShader, PassParameters, ViewRect )
```

<a id="sym-1520757"></a>

## RDG_BUFFER_ACCESS

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 382 · function

```
FCopyBufferParameters, RDG_BUFFER_ACCESS(SrcBuffer,ERHIAccess::CopySrc)
```

Границы Ctags · строки 382–403

```
388 Вызывает check(SrcBuffer)
389 Вызывает check(DstBuffer)
391 Объявляет — FCopyBufferParameters* Parameters = GraphBuilder.AllocParameters<FCopyBufferParameters>();
392 Записывает в Parameters->SrcBuffer значение SrcBuffer
393 Записывает в Parameters->DstBuffer значение DstBuffer
395 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("CopyBuffer(%s Size=%ubytes)", SrcBuffer->Name, SrcBuffer->Desc.GetSize()), Parameters, ERDGPassFlags::Copy, [&Parameters, SrcBuffer, DstBuffer, SrcOffset, DstOffset, NumBytes](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.CopyBufferRegion(DstBuffer->GetRHI(), DstOffset, SrcBuffer->GetRHI(), SrcOffset, NumBytes); })
```

<a id="sym-1520758"></a>

## RDG_BUFFER_ACCESS::__anonc1d96b6e0202

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 400 · function

```
RDG_BUFFER_ACCESS::__anonc1d96b6e0202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — [&Parameters, SrcBuffer, DstBuffer, SrcOffset, DstOffset, NumBytes]
401 Вызывает RHICmdList.CopyBufferRegion(DstBuffer->GetRHI(), DstOffset, SrcBuffer->GetRHI(), SrcOffset, NumBytes)
```

<a id="sym-1520759"></a>

## AddCopyBufferPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 405 · function

```
void AddCopyBufferPass(FRDGBuilder & GraphBuilder,FRDGBufferRef DstBuffer,FRDGBufferRef SrcBuffer)
```

AST · строки 405–413

```
407 Вызывает check(SrcBuffer)
408 Вызывает check(DstBuffer)
410 Объявляет — const uint64 NumBytes = SrcBuffer->Desc.NumElements * SrcBuffer->Desc.BytesPerElement;
412 Вызывает AddCopyBufferPass(GraphBuilder, DstBuffer, 0, SrcBuffer, 0, NumBytes)
```

<a id="sym-1520760"></a>

## SHADER_PARAMETER_RDG_BUFFER_UAV

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 416 · function

```
FClearBufferUAVParameters, SHADER_PARAMETER_RDG_BUFFER_UAV(RWBuffer<uint>,BufferUAV)
```

Границы Ctags · строки 416–435

```
421 Вызывает check(BufferUAV)
423 Объявляет — FClearBufferUAVParameters* Parameters = GraphBuilder.AllocParameters<FClearBufferUAVParameters>();
424 Записывает в Parameters->BufferUAV значение BufferUAV
426 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearBuffer(%s Size=%ubytes)", BufferUAV->GetParent()->Name, BufferUAV->GetParent()->Desc.GetSize()), Parameters, ComputePassFlags, [&Parameters, BufferUAV, Value](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { RHICmdList.ClearUAVUint(BufferUAV->GetRHI(), FUintVector4(Value, Value, Value, Value)); BufferUAV->MarkResourceAsUsed(); })
```

<a id="sym-1520761"></a>

## SHADER_PARAMETER_RDG_BUFFER_UAV::__anonc1d96b6e0302

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 431 · function

```
SHADER_PARAMETER_RDG_BUFFER_UAV::__anonc1d96b6e0302(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 431–434

```
430 Захват лямбды — [&Parameters, BufferUAV, Value]
432 Вызывает RHICmdList.ClearUAVUint(BufferUAV->GetRHI(), FUintVector4(Value, Value, Value, Value))
433 Вызывает BufferUAV->MarkResourceAsUsed()
```

<a id="sym-1520762"></a>

## AddClearUAVFloatPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 437 · function

```
void AddClearUAVFloatPass(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef BufferUAV,float Value,ERDGPassFlags ComputePassFlags)
```

AST · строки 437–451

```
439 Объявляет — FClearBufferUAVParameters* Parameters = GraphBuilder.AllocParameters<FClearBufferUAVParameters>();
440 Записывает в Parameters->BufferUAV значение BufferUAV
442 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearBuffer(%s Size=%ubytes)", BufferUAV->GetParent()->Name, BufferUAV->GetParent()->Desc.GetSize()), Parameters, ComputePassFlags, [&Parameters, BufferUAV, Value](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { RHICmdList.ClearUAVFloat(BufferUAV->GetRHI(), FVector4f(Value, Value, Value, Value)); BufferUAV->MarkResourceAsUsed(); })
```

<a id="sym-1520763"></a>

## AddClearUAVFloatPass::__anonc1d96b6e0402

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 447 · function

```
AddClearUAVFloatPass::__anonc1d96b6e0402(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 447–450

```
446 Захват лямбды — [&Parameters, BufferUAV, Value]
448 Вызывает RHICmdList.ClearUAVFloat(BufferUAV->GetRHI(), FVector4f(Value, Value, Value, Value))
449 Вызывает BufferUAV->MarkResourceAsUsed()
```

<a id="sym-1520764"></a>

## SHADER_PARAMETER_RDG_TEXTURE_UAV

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 454 · function

```
FClearTextureUAVParameters, SHADER_PARAMETER_RDG_TEXTURE_UAV(RWTexture2D,TextureUAV)
```

Границы Ctags · строки 454–483

```
459 Вызывает check(TextureUAV)
461 Объявляет — FClearTextureUAVParameters* Parameters = GraphBuilder.AllocParameters<FClearTextureUAVParameters>();
462 Записывает в Parameters->TextureUAV значение TextureUAV
464 Объявляет — FRDGTextureRef Texture = TextureUAV->GetParent();
466 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearTextureUint(%s %s %dx%d Mip=%d)", Texture->Name, GPixelFormats[Texture->Desc.Format].Name, Texture->Desc.Extent.X, Texture->Desc.Extent.Y, int32(TextureUAV->Desc.MipLevel)), Parameters, ComputePassFlags, [&Parameters, TextureUAV, ClearValues](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { const FRDGTextureDesc& LocalTextureDesc = TextureUAV->GetParent()->Desc; FRHIUnorderedAccessView* RHITextureUAV = TextureUAV->GetRHI(); RHICmdList.ClearUAVUint(RHITextureUAV, ClearValues); TextureUAV->MarkResourceAsUsed(); })
```

<a id="sym-1520765"></a>

## SHADER_PARAMETER_RDG_TEXTURE_UAV::__anonc1d96b6e0502

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 475 · function

```
SHADER_PARAMETER_RDG_TEXTURE_UAV::__anonc1d96b6e0502(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 475–482

```
474 Захват лямбды — [&Parameters, TextureUAV, ClearValues]
476 Объявляет — const FRDGTextureDesc& LocalTextureDesc = TextureUAV->GetParent()->Desc;
478 Объявляет — FRHIUnorderedAccessView* RHITextureUAV = TextureUAV->GetRHI();
480 Вызывает RHICmdList.ClearUAVUint(RHITextureUAV, ClearValues)
481 Вызывает TextureUAV->MarkResourceAsUsed()
```

<a id="sym-1520766"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 485 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FVector4f & ClearValues,ERDGPassFlags ComputePassFlags)
```

AST · строки 485–507

```
487 Вызывает check(TextureUAV)
489 Объявляет — FClearTextureUAVParameters* Parameters = GraphBuilder.AllocParameters<FClearTextureUAVParameters>();
490 Записывает в Parameters->TextureUAV значение TextureUAV
492 Объявляет — const FRDGTextureDesc& TextureDesc = TextureUAV->GetParent()->Desc;
494 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearTextureFloat(%s) %dx%d", TextureUAV->GetParent()->Name, TextureDesc.Extent.X, TextureDesc.Extent.Y), Parameters, ComputePassFlags, [&Parameters, TextureUAV, ClearValues](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { const FRDGTextureDesc& LocalTextureDesc = TextureUAV->GetParent()->Desc; FRHIUnorderedAccessView* RHITextureUAV = TextureUAV->GetRHI(); RHICmdList.ClearUAVFloat(RHITextureUAV, ClearValues); TextureUAV->MarkResourceAsUsed(); })
```

<a id="sym-1520767"></a>

## AddClearUAVPass::__anonc1d96b6e0602

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 499 · function

```
AddClearUAVPass::__anonc1d96b6e0602(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 499–506

```
498 Захват лямбды — [&Parameters, TextureUAV, ClearValues]
500 Объявляет — const FRDGTextureDesc& LocalTextureDesc = TextureUAV->GetParent()->Desc;
502 Объявляет — FRHIUnorderedAccessView* RHITextureUAV = TextureUAV->GetRHI();
504 Вызывает RHICmdList.ClearUAVFloat(RHITextureUAV, ClearValues)
505 Вызывает TextureUAV->MarkResourceAsUsed()
```

<a id="sym-1520768"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 509 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const uint32 (& ClearValues)[4],ERDGPassFlags ComputePassFlags)
```

AST · строки 509–512

```
511 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, FUintVector4(ClearValues[0], ClearValues[1], ClearValues[2], ClearValues[3]), ComputePassFlags)
```

<a id="sym-1520769"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 514 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const float (& ClearValues)[4],ERDGPassFlags ComputePassFlags)
```

AST · строки 514–517

```
516 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, FVector4f(ClearValues[0], ClearValues[1], ClearValues[2], ClearValues[3]), ComputePassFlags)
```

<a id="sym-1520770"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 519 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FLinearColor & ClearColor,ERDGPassFlags ComputePassFlags)
```

AST · строки 519–522

```
521 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, FVector4f(ClearColor.R, ClearColor.G, ClearColor.B, ClearColor.A), ComputePassFlags)
```

<a id="sym-1520771"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 524 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,uint32 Value,ERDGPassFlags ComputePassFlags)
```

Передаёт управление AddClearUAVPass с аргументами GraphBuilder, TextureUAV, { Value, Value , Value , Value }, ComputePassFlags. Сам вызов записан как отдельная инструкция.

AST · строки 524–527

```
526 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, { Value, Value , Value , Value }, ComputePassFlags)
```

<a id="sym-1520772"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 529 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,float Value,ERDGPassFlags ComputePassFlags)
```

Передаёт управление AddClearUAVPass с аргументами GraphBuilder, TextureUAV, { Value, Value , Value , Value }, ComputePassFlags. Сам вызов записан как отдельная инструкция.

AST · строки 529–532

```
531 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, { Value, Value , Value , Value }, ComputePassFlags)
```

<a id="sym-1520773"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 534 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FVector & Value,ERDGPassFlags ComputePassFlags)
```

AST · строки 534–537

```
536 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, { (float)Value.X, (float)Value.Y , (float)Value.Z , 0.f }, ComputePassFlags)
```

<a id="sym-1520774"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 539 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FIntPoint & Value,ERDGPassFlags ComputePassFlags)
```

AST · строки 539–542

```
541 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, { uint32(Value.X), uint32(Value.Y), 0u, 0u }, ComputePassFlags)
```

<a id="sym-1520775"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 544 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FVector2D & Value,ERDGPassFlags ComputePassFlags)
```

AST · строки 544–547

```
546 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, { (float)Value.X,(float)Value.Y , 0.f, 0.f }, ComputePassFlags)
```

<a id="sym-1520776"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 549 · function

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FVector4d & Value,ERDGPassFlags ComputePassFlags)
```

AST · строки 549–552

```
551 Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, FVector4f(Value), ComputePassFlags)
```

<a id="sym-1520777"></a>

## FClearUAVRectsPS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 556 · prototype

```
FClearUAVRectsPS::DECLARE_GLOBAL_SHADER(FClearUAVRectsPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1520778"></a>

## FClearUAVRectsPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 557 · prototype

```
FClearUAVRectsPS::SHADER_USE_PARAMETER_STRUCT(FClearUAVRectsPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1520779"></a>

## FClearUAVRectsPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 566 · function

```
bool FClearUAVRectsPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1520780"></a>

## FClearUAVRectsPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 571 · function

```
void FClearUAVRectsPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 571–579

```
573 Объявляет — int32 ResourceType = RHIGetPreferredClearUAVRectPSResourceType(Parameters.Platform);
575 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
576 Вызывает OutEnvironment.SetDefine(TEXT("ENABLE_CLEAR_VALUE"), 1)
577 Вызывает OutEnvironment.SetDefine(TEXT("RESOURCE_TYPE"), ResourceType)
578 Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint4"))
```

<a id="sym-1520781"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 585 · function

```
FClearUAVRectsParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FPixelShaderUtils::FRasterizeToRectsVS::FParameters,VS)
```

Границы Ctags · строки 585–642

```
592 Если (NumRects == 0)
594   Вызывает AddClearUAVPass(GraphBuilder, TextureUAV, ClearValues)
595   Завершает вызов без значения
598 Вызывает check(TextureUAV && RectCoordBufferSRV)
600 Объявляет — const FRDGTextureRef Texture = TextureUAV->GetParent();
601 Объявляет — const FIntPoint TextureSize = Texture->Desc.Extent;
604 Если (Texture->Desc.Format == PF_R64_UINT)
606   Записывает в TextureUAV значение GraphBuilder.CreateUAV(Texture, ERDGUnorderedAccessViewFlags::None, PF_R32G32_UINT)
609 Объявляет — FClearUAVRectsParameters* PassParameters = GraphBuilder.AllocParameters<FClearUAVRectsParameters>();
611 Записывает в PassParameters->PS.ClearValue.X значение ClearValues[0]
612 Записывает в PassParameters->PS.ClearValue.Y значение ClearValues[1]
613 Записывает в PassParameters->PS.ClearValue.Z значение ClearValues[2]
614 Записывает в PassParameters->PS.ClearValue.W значение ClearValues[3]
615 Записывает в PassParameters->PS.ClearResource значение TextureUAV
617 Объявляет — auto* ShaderMap = GetGlobalShaderMap(FeatureLevel);
618 Объявляет — auto PixelShader = ShaderMap->GetShader<FClearUAVRectsPS>();
620 Объявляет — const ERDGPassFlags AdditionalRenderPassFlags = (PassParameters->RenderTargets.GetActiveCount() == 0) ? ERDGPassFlags::SkipRenderPass : ERDGPassFlags::None;
622 Вызывает FPixelShaderUtils::AddRasterizeToRectsPass<FClearUAVRectsPS>(GraphBuilder, ShaderMap, RDG_EVENT_NAME("ClearTextureRects(%s %s %dx%d Mip=%d)", Texture->Name, GPixelFormats[Texture->Desc.Format].Name, Texture->Desc.Extent.X, Texture->Desc.Extent.Y, int32(TextureUAV->Desc.MipLevel)), PixelShader, PassParameters, TextureSize, RectCoordBufferSRV, NumRects, /*BlendState*/ nullptr, /*RasterizerState*/ nullptr, /*DepthStencilState*/ nullptr, /*StencilRef*/ 0, /*TextureSize*/ TextureSize, /*RectUVBufferSRV*/ nullptr, /*DownsampleFactor*/ 1, AdditionalRenderPassFlags)
```

<a id="sym-1520782"></a>

## AddClearRenderTargetPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 644 · function

```
void AddClearRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

AST · строки 644–648

```
647 Вызывает AddClearRenderTargetPass(GraphBuilder, Texture, FRDGTextureClearInfo())
```

<a id="sym-1520783"></a>

## AddClearRenderTargetPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 650 · function

```
void AddClearRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,const FLinearColor & ClearColor)
```

AST · строки 650–656

```
653 Объявляет — FRDGTextureClearInfo TextureClearInfo;
654 Записывает в TextureClearInfo.ClearColor значение ClearColor
655 Вызывает AddClearRenderTargetPass(GraphBuilder, Texture, TextureClearInfo)
```

<a id="sym-1520784"></a>

## AddClearRenderTargetPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 658 · function

```
void AddClearRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,const FLinearColor & ClearColor,FIntRect Viewport)
```

AST · строки 658–665

```
661 Объявляет — FRDGTextureClearInfo TextureClearInfo;
662 Записывает в TextureClearInfo.ClearColor значение ClearColor
663 Записывает в TextureClearInfo.Viewport значение Viewport
664 Вызывает AddClearRenderTargetPass(GraphBuilder, Texture, TextureClearInfo)
```

<a id="sym-1520785"></a>

## AddClearRenderTargetPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 667 · function

```
void AddClearRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,const FRDGTextureClearInfo & TextureClearInfo)
```

AST · строки 667–743

```
669 Вызывает check(Texture)
671 Объявляет — bool bUseCustomViewport = (TextureClearInfo.Viewport.Area() > 0);
672 Объявляет — FLinearColor ClearColor = TextureClearInfo.ClearColor.IsSet() ? TextureClearInfo.ClearColor.GetValue() : Texture->Desc.ClearValue.GetClearColor();
673 Объявляет — uint16 TextureNumSlicesOrDepth = Texture->Desc.IsTexture3D() ? Texture->Desc.Depth : Texture->Desc.ArraySize;
675 Вызывает checkf((TextureClearInfo.FirstMipIndex < Texture->Desc.NumMips) && ((TextureClearInfo.FirstMipIndex + TextureClearInfo.NumMips) <= Texture->Desc.NumMips), TEXT("Invalid mip range [%d, %d] for texture %s (%d mips)"), TextureClearInfo.FirstMipIndex, TextureClearInfo.FirstMipIndex + TextureClearInfo.NumMips - 1, Texture->Name, Texture->Desc.NumMips)
677 Вызывает checkf(((TextureClearInfo.FirstSliceIndex == 0) && (TextureClearInfo.NumSlices == 1)) || (Texture->Desc.IsTextureArray() && (EnumHasAnyFlags(Texture->Desc.Flags, ETextureCreateFlags::TargetArraySlicesIndependently) || GRHISupportsBindingTexArrayPerSlice)), TEXT("Per-slice clear (outside of slice 0, i.e. clearing any other slice than the first one) is only supported on 2DArray at the moment and ETextureCreateFlags::TargetArraySlicesIndependently must be passed when creating the texture (texture %s)."), Texture->Name)
679 Вызывает checkf((TextureClearInfo.FirstSliceIndex < TextureNumSlicesOrDepth) && ((TextureClearInfo.FirstSliceIndex + TextureClearInfo.NumSlices) <= TextureNumSlicesOrDepth), TEXT("Invalid slice range [%d, %d] for texture %s (%d slices)"), TextureClearInfo.FirstSliceIndex, TextureClearInfo.FirstSliceIndex + TextureClearInfo.NumSlices - 1, Texture->Name, TextureNumSlicesOrDepth)
683 Если (!bUseCustomViewport && (Texture->Desc.ClearValue.ColorBinding == EClearBinding::EColorBound) && (Texture->Desc.ClearValue.GetClearColor() == ClearColor))
687   Цикл — for (uint32 SliceIndex = 0; SliceIndex < TextureClearInfo.NumSlices; ++SliceIndex)
689     Объявляет — uint16 CurrentSliceIndex = IntCastChecked<uint16>(TextureClearInfo.FirstSliceIndex + SliceIndex);
690     Цикл — for (uint32 MipIndex = 0; MipIndex < TextureClearInfo.NumMips; ++MipIndex)
692       Объявляет — uint8 CurrentMipIndex = IntCastChecked<uint8>(TextureClearInfo.FirstMipIndex + MipIndex);
694       Объявляет — FRenderTargetParameters* Parameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
695       Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding(Texture, ERenderTargetLoadAction::EClear, CurrentMipIndex, CurrentSliceIndex)
697       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearRenderTarget(%s, slice %d, mip %d) %dx%d ClearAction", Texture->Name, CurrentSliceIndex, CurrentMipIndex, Texture->Desc.Extent.X, Texture->Desc.Extent.Y), Parameters, ERDGPassFlags::Raster, [](FRDGAsyncTask, FRHICommandList& RHICmdList) {})
705 Иначе
707   Объявляет — FIntRect OriginalViewport = bUseCustomViewport ? TextureClearInfo.Viewport : FIntRect(FIntPoint::ZeroValue, Texture->Desc.Extent);
708   Вызывает checkf((OriginalViewport.Max.X <= Texture->Desc.Extent.X) && (OriginalViewport.Max.Y <= Texture->Desc.Extent.Y), TEXT("Invalid custom viewport ((%d, %d) - (%d, %d)) for texture %s (size (%d, %d))"), OriginalViewport.Min.X, OriginalViewport.Min.Y, OriginalViewport.Max.X, OriginalViewport.Max.Y, Texture->Name, Texture->Desc.Extent.X, Texture->Desc.Extent.Y)
711   Цикл — for (uint32 SliceIndex = 0; SliceIndex < TextureClearInfo.NumSlices; ++SliceIndex)
713     Объявляет — uint16 CurrentSliceIndex = IntCastChecked<uint16>(TextureClearInfo.FirstSliceIndex + SliceIndex);
714     Цикл — for (uint32 MipIndex = 0; MipIndex < TextureClearInfo.NumMips; ++MipIndex)
716       Объявляет — FIntRect CurrentViewport( (uint32)OriginalViewport.Min.X >> MipIndex, (uint32)OriginalViewport.Min.Y >> MipIndex, FMath::Max(1u, (uint32)OriginalViewport.Max.X >> MipIndex), FMath::Max(1u, (uint32)OriginalViewport.Max.Y >> MipIndex));
722       Объявляет — uint8 CurrentMipIndex = IntCastChecked<uint8>(TextureClearInfo.FirstMipIndex + MipIndex);
723       Если (CurrentViewport.Area() > 0)
725         Объявляет — FRenderTargetParameters* Parameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
726         Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding(Texture, ERenderTargetLoadAction::ENoAction, CurrentMipIndex, CurrentSliceIndex)
728         Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearRenderTarget(%s, slice %d, mip %d) [(%d, %d), (%d, %d)] ClearQuad", Texture->Name, CurrentSliceIndex, CurrentMipIndex, CurrentViewport.Min.X, CurrentViewport.Min.Y, CurrentViewport.Max.X, CurrentViewport.Max.Y), Parameters, ERDGPassFlags::Raster, [Parameters, ClearColor, CurrentViewport](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport((float)CurrentViewport.Min.X, (float)CurrentViewport.Min.Y, 0.0f, (float)CurrentViewport.Max.X, (float)CurrentViewport.Max.Y, 1.0f); DrawClearQuad(RHICmdList, ClearColor); })
738         Записывает в CurrentViewport значение CurrentViewport / 2
```

<a id="sym-1520786"></a>

## AddClearRenderTargetPass::__anonc1d96b6e0702

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 701 · function

```
AddClearRenderTargetPass::__anonc1d96b6e0702(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 701–701

```
701 Захват лямбды — []
701 Пустое тело функции.
```

<a id="sym-1520787"></a>

## AddClearRenderTargetPass::__anonc1d96b6e0802

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 733 · function

```
AddClearRenderTargetPass::__anonc1d96b6e0802(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 733–736

```
732 Захват лямбды — [Parameters, ClearColor, CurrentViewport]
734 Вызывает RHICmdList.SetViewport((float)CurrentViewport.Min.X, (float)CurrentViewport.Min.Y, 0.0f, (float)CurrentViewport.Max.X, (float)CurrentViewport.Max.Y, 1.0f)
735 Вызывает DrawClearQuad(RHICmdList, ClearColor)
```

<a id="sym-1520788"></a>

## AddClearDepthStencilPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 745 · function

```
void AddClearDepthStencilPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,bool bClearDepth,float Depth,bool bClearStencil,uint8 Stencil)
```

AST · строки 745–795

```
753 Вызывает check(Texture)
755 Объявляет — FExclusiveDepthStencil ExclusiveDepthStencil;
756 Объявляет — ERenderTargetLoadAction DepthLoadAction = ERenderTargetLoadAction::ELoad;
757 Объявляет — ERenderTargetLoadAction StencilLoadAction = ERenderTargetLoadAction::ENoAction;
759 Объявляет — const bool bHasStencil = Texture->Desc.Format == PF_DepthStencil;
762 Обновляет bClearStencil операцией &= с bHasStencil
764 Если (bClearDepth)
766   Вызывает ExclusiveDepthStencil.SetDepthWrite()
767   Записывает в DepthLoadAction значение ERenderTargetLoadAction::ENoAction
770 Если (bHasStencil)
772   Если (bClearStencil)
774     Вызывает ExclusiveDepthStencil.SetStencilWrite()
775     Записывает в StencilLoadAction значение ERenderTargetLoadAction::ENoAction
777   Иначе
780     Записывает в StencilLoadAction значение ERenderTargetLoadAction::ELoad
784 Объявляет — FRenderTargetParameters* Parameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
785 Записывает в Parameters->RenderTargets.DepthStencil значение FDepthStencilBinding(Texture, DepthLoadAction, StencilLoadAction, ExclusiveDepthStencil)
787 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearDepthStencil(%s) %dx%d", Texture->Name, Texture->Desc.Extent.X, Texture->Desc.Extent.Y), Parameters, ERDGPassFlags::Raster, [Parameters, bClearDepth, Depth, bClearStencil, Stencil](FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawClearQuad(RHICmdList, false, FLinearColor(), bClearDepth, Depth, bClearStencil, Stencil); })
```

<a id="sym-1520789"></a>

## AddClearDepthStencilPass::__anonc1d96b6e0902

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 792 · function

```
AddClearDepthStencilPass::__anonc1d96b6e0902(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 792–794

```
791 Захват лямбды — [Parameters, bClearDepth, Depth, bClearStencil, Stencil]
793 Вызывает DrawClearQuad(RHICmdList, false, FLinearColor(), bClearDepth, Depth, bClearStencil, Stencil)
```

<a id="sym-1520790"></a>

## AddClearDepthStencilPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 797 · function

```
void AddClearDepthStencilPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,ERenderTargetLoadAction DepthLoadAction,ERenderTargetLoadAction StencilLoadAction)
```

AST · строки 797–802

```
799 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
800 Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(Texture, DepthLoadAction, StencilLoadAction, FExclusiveDepthStencil::DepthWrite_StencilWrite)
801 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("ClearDepthStencil (%s)", Texture->Name), PassParameters, ERDGPassFlags::Raster, [](FRDGAsyncTask, FRHICommandList&) {})
```

<a id="sym-1520791"></a>

## AddClearDepthStencilPass::__anonc1d96b6e0a02

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 801 · function

```
AddClearDepthStencilPass::__anonc1d96b6e0a02(FRDGAsyncTask, FRHICommandList&)
```

Лямбда AST · строки 801–801

```
801 Захват лямбды — []
801 Пустое тело функции.
```

<a id="sym-1520792"></a>

## AddClearStencilPass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 804 · function

```
void AddClearStencilPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

AST · строки 804–809

```
806 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
807 Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(Texture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::EClear, FExclusiveDepthStencil::DepthRead_StencilWrite)
808 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("ClearStencil (%s)", Texture->Name), PassParameters, ERDGPassFlags::Raster, [](FRDGAsyncTask, FRHICommandList&) {})
```

<a id="sym-1520793"></a>

## AddClearStencilPass::__anonc1d96b6e0b02

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 808 · function

```
AddClearStencilPass::__anonc1d96b6e0b02(FRDGAsyncTask, FRHICommandList&)
```

Лямбда AST · строки 808–808

```
808 Захват лямбды — []
808 Пустое тело функции.
```

<a id="sym-1520794"></a>

## AddResummarizeHTilePass

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 811 · function

```
void AddResummarizeHTilePass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

AST · строки 811–823

```
813 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
814 Объявляет — const bool bHasStencil = Texture->Desc.Format == PF_DepthStencil;
815 Записывает в PassParameters->RenderTargets.DepthStencil значение bHasStencil ? FDepthStencilBinding(Texture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthWrite_StencilWrite) : FDepthStencilBinding(Texture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop)
818 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("ResummarizeHTile (%s)", Texture->Name), PassParameters, ERDGPassFlags::Raster, [Texture](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.ResummarizeHTile(static_cast<FRHITexture*>(Texture->GetRHI())); })
```

<a id="sym-1520795"></a>

## AddResummarizeHTilePass::__anonc1d96b6e0c02

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 820 · function

```
AddResummarizeHTilePass::__anonc1d96b6e0c02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 820–822

```
819 Захват лямбды — [Texture]
821 Вызывает RHICmdList.ResummarizeHTile(static_cast<FRHITexture*>(Texture->GetRHI()))
```

<a id="sym-1520796"></a>

## RDG_TEXTURE_ACCESS

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 826 · function

```
FEnqueueCopyTexturePass, RDG_TEXTURE_ACCESS(Texture,ERHIAccess::CopySrc)
```

Границы Ctags · строки 826–842

```
831 Объявляет — FEnqueueCopyTexturePass* PassParameters = GraphBuilder.AllocParameters<FEnqueueCopyTexturePass>();
832 Записывает в PassParameters->Texture значение SourceTexture
834 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("EnqueueCopy(%s)", SourceTexture->Name), PassParameters, ERDGPassFlags::Readback, [Readback, SourceTexture, Rect, SourceSlice](FRDGAsyncTask, FRHICommandList& RHICmdList) { Readback->EnqueueCopy(RHICmdList, SourceTexture->GetRHI(), Rect, SourceSlice); })
```

<a id="sym-1520797"></a>

## RDG_TEXTURE_ACCESS::__anonc1d96b6e0d02

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 839 · function

```
RDG_TEXTURE_ACCESS::__anonc1d96b6e0d02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 839–841

```
838 Захват лямбды — [Readback, SourceTexture, Rect, SourceSlice]
840 Вызывает Readback->EnqueueCopy(RHICmdList, SourceTexture->GetRHI(), Rect, SourceSlice)
```

<a id="sym-1520798"></a>

## RDG_BUFFER_ACCESS

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 845 · function

```
FEnqueueCopyBufferPass, RDG_BUFFER_ACCESS(Buffer,ERHIAccess::CopySrc)
```

Границы Ctags · строки 845–861

```
850 Объявляет — FEnqueueCopyBufferPass* PassParameters = GraphBuilder.AllocParameters<FEnqueueCopyBufferPass>();
851 Записывает в PassParameters->Buffer значение SourceBuffer
853 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("EnqueueCopy(%s)", SourceBuffer->Name), PassParameters, ERDGPassFlags::Readback, [Readback, SourceBuffer, NumBytes](FRDGAsyncTask, FRHICommandList& RHICmdList) { Readback->EnqueueCopy(RHICmdList, SourceBuffer->GetRHI(), NumBytes); })
```

<a id="sym-1520799"></a>

## RDG_BUFFER_ACCESS::__anonc1d96b6e0e02

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 858 · function

```
RDG_BUFFER_ACCESS::__anonc1d96b6e0e02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 858–860

```
857 Захват лямбды — [Readback, SourceBuffer, NumBytes]
859 Вызывает Readback->EnqueueCopy(RHICmdList, SourceBuffer->GetRHI(), NumBytes)
```

<a id="sym-1520800"></a>

## FInitIndirectArgs1DCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 865 · prototype

```
FInitIndirectArgs1DCS::DECLARE_GLOBAL_SHADER(FInitIndirectArgs1DCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1520801"></a>

## FComputeShaderUtils::AddIndirectArgsSetupCsPass1D

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 880 · function

```
FRDGBufferRef FComputeShaderUtils::AddIndirectArgsSetupCsPass1D(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGBuffer * InputCountBuffer,const TCHAR * OutputBufferName,uint32 Divisor,uint32 InputCountOffset,uint32 Multiplier)
```

AST · строки 880–903

```
883 Объявляет — FRDGBufferRef IndirectArgsBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc<FRHIDispatchIndirectParameters>(), OutputBufferName);
885 Объявляет — FInitIndirectArgs1DCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FInitIndirectArgs1DCS::FParameters>();
886 Записывает в PassParameters->InputCountBuffer значение GraphBuilder.CreateSRV(InputCountBuffer)
887 Записывает в PassParameters->Multiplier значение Multiplier
888 Записывает в PassParameters->Divisor значение Divisor
889 Записывает в PassParameters->InputCountOffset значение InputCountOffset
890 Записывает в PassParameters->IndirectDispatchArgsOut значение GraphBuilder.CreateUAV(IndirectArgsBuffer, PF_R32_UINT)
892 Объявляет — auto ComputeShader = GetGlobalShaderMap(FeatureLevel)->GetShader<FInitIndirectArgs1DCS>();
893 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("InitIndirectArgs1D"), ComputeShader, PassParameters, FIntVector(1, 1, 1) )
902 Возвращает IndirectArgsBuffer
```

<a id="sym-1520802"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 905 · function

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 BytesPerElement,uint32 NumElements,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags)
```

AST · строки 905–917

```
914 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(BytesPerElement, NumElements), Name);
915 Вызывает GraphBuilder.QueueBufferUpload(Buffer, InitialData, InitialDataSize, InitialDataFlags)
916 Возвращает Buffer
```

<a id="sym-1520803"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 919 · function

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 BytesPerElement,FRDGBufferNumElementsCallback && NumElementsCallback,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback)
```

AST · строки 919–930

```
927 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(BytesPerElement, 1), Name, MoveTemp(NumElementsCallback));
928 Вызывает GraphBuilder.QueueBufferUpload(Buffer, MoveTemp(InitialDataCallback), MoveTemp(InitialDataSizeCallback))
929 Возвращает Buffer
```

<a id="sym-1520804"></a>

## CreateByteAddressBuffer

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 932 · function

```
FRDGBufferRef CreateByteAddressBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 NumBytes,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags)
```

AST · строки 932–943

```
940 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressDesc(NumBytes), Name);
941 Вызывает GraphBuilder.QueueBufferUpload(Buffer, InitialData, InitialDataSize, InitialDataFlags)
942 Возвращает Buffer
```

<a id="sym-1520805"></a>

## CreateByteAddressBuffer

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 945 · function

```
FRDGBufferRef CreateByteAddressBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,FRDGBufferNumElementsCallback && NumElementsCallback,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback)
```

AST · строки 945–955

```
952 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressDesc(4), Name, MoveTemp(NumElementsCallback));
953 Вызывает GraphBuilder.QueueBufferUpload(Buffer, MoveTemp(InitialDataCallback), MoveTemp(InitialDataSizeCallback))
954 Возвращает Buffer
```

<a id="sym-1520806"></a>

## CreateUploadBuffer

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 957 · function

```
FRDGBufferRef CreateUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 BytesPerElement,uint32 NumElements,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags)
```

AST · строки 957–972

```
966 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateUploadDesc(BytesPerElement, NumElements), Name);
967 Если (InitialData != nullptr && InitialDataSize > 0)
969   Вызывает GraphBuilder.QueueBufferUpload(Buffer, InitialData, InitialDataSize, InitialDataFlags)
971 Возвращает Buffer
```

<a id="sym-1520807"></a>

## CreateVertexBuffer

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 974 · function

```
FRDGBufferRef CreateVertexBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,const FRDGBufferDesc & Desc,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags)
```

AST · строки 974–988

```
982 Вызывает checkf(Name!=nullptr, TEXT("Buffer must have a name."))
983 Вызывает checkf(EnumHasAnyFlags(Desc.Usage, EBufferUsageFlags::VertexBuffer), TEXT("CreateVertexBuffer called with an FRDGBufferDesc underlying type that is not 'VertexBuffer'. Buffer: %s"), Name)
985 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(Desc, Name);
986 Вызывает GraphBuilder.QueueBufferUpload(Buffer, InitialData, InitialDataSize, InitialDataFlags)
987 Возвращает Buffer
```

<a id="sym-1520808"></a>

## FRDGExternalAccessQueue::Submit

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 990 · function

```
void FRDGExternalAccessQueue::Submit(FRDGBuilder & GraphBuilder)
```

AST · строки 990–997

```
992 Перебор — for (FResource Resource : Resources)
994   Вызывает GraphBuilder.UseExternalAccessMode(Resource.Resource, Resource.Access, Resource.Pipelines)
996 Вызывает Resources.Empty()
```

<a id="sym-1520809"></a>

## AllocatePooledBuffer

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 999 · function

```
bool AllocatePooledBuffer(const FRDGBufferDesc & Desc,TRefCountPtr<FRDGPooledBuffer> & Out,const TCHAR * Name,ERDGPooledBufferAlignment Alignment)
```

AST · строки 999–1014

```
1005 Если (Out && Out->Desc == Desc)
1008   Возвращает false
1012 Записывает в Out значение GRenderGraphResourcePool.FindFreeBuffer(Desc, Name, Alignment)
1013 Возвращает true
```

<a id="sym-1520810"></a>

## AllocatePooledBuffer

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 1016 · function

```
TRefCountPtr<FRDGPooledBuffer> AllocatePooledBuffer(const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGPooledBufferAlignment Alignment)
```

Возвращает результат GRenderGraphResourcePool.FindFreeBuffer с аргументами Desc, Name, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1016–1019

```
1018 Возвращает GRenderGraphResourcePool.FindFreeBuffer(Desc, Name, Alignment)
```

<a id="sym-1520811"></a>

## AllocatePooledTexture

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 1021 · function

```
bool AllocatePooledTexture(const FRDGTextureDesc & Desc,TRefCountPtr<IPooledRenderTarget> & Out,const TCHAR * Name)
```

Возвращает результат GRenderTargetPool.FindFreeElement с аргументами Desc, Out, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает GRenderTargetPool.FindFreeElement(Desc, Out, Name)
```

<a id="sym-1520812"></a>

## AllocatePooledTexture

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 1026 · function

```
TRefCountPtr<IPooledRenderTarget> AllocatePooledTexture(const FRDGTextureDesc & Desc,const TCHAR * Name)
```

Возвращает результат GRenderTargetPool.FindFreeElement с аргументами Desc, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1026–1029

```
1028 Возвращает GRenderTargetPool.FindFreeElement(Desc, Name)
```

<a id="sym-1520813"></a>

## AllocatePooledBufferCurrentLLMTag

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 1032 · function

```
TRefCountPtr<FRDGPooledBuffer> AllocatePooledBufferCurrentLLMTag(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGPooledBufferAlignment Alignment)
```

AST · строки 1032–1040

```
1034 Объявляет — TRefCountPtr<FRDGPooledBuffer> RDGPooledBuffer = AllocatePooledBuffer(Desc, Name, Alignment);
1035 Если (RDGPooledBuffer && RDGPooledBuffer->GetRHI())
1037   Вызывает RHICmdList.UpdateAllocationTags(RDGPooledBuffer->GetRHI())
1039 Возвращает RDGPooledBuffer
```

<a id="sym-1520814"></a>

## RDG_TEXTURE_ACCESS_ARRAY

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 1044 · function

```
FBarrierPassParameters, RDG_TEXTURE_ACCESS_ARRAY(Textures)
```

Границы Ctags · строки 1044–1058

```
1051 Если (!GRHIGlobals.SupportsSplitBarriers && CVarRDGBarrierPass.GetValueOnRenderThread())
1053   Объявляет — FBarrierPassParameters* Parameters = GraphBuilder.AllocParameters<FBarrierPassParameters>();
1054   Записывает в Parameters->Textures значение MoveTemp(Textures)
1055   Записывает в Parameters->Buffers значение MoveTemp(Buffers)
1056   Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("BarrierPass"), Parameters, ERDGPassFlags::NeverCull | PassFlags, [&Parameters](FRDGAsyncTask, FRHICommandList& RHICmdList) {})
```

<a id="sym-1520815"></a>

## RDG_TEXTURE_ACCESS_ARRAY::__anonc1d96b6e0f02

Source/Runtime/RenderCore/Private/RenderGraphUtils.cpp, строка 1056 · function

```
RDG_TEXTURE_ACCESS_ARRAY::__anonc1d96b6e0f02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1056–1056

```
1056 Захват лямбды — [&Parameters]
1056 Пустое тело функции.
```

<a id="sym-1520816"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRDG,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1520817"></a>

## FRDGResource::MarkResourceAsUsed

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 26 · function

```
void FRDGResource::MarkResourceAsUsed()
```

Внешние ветви препроцессора по исходному тексту

```
#if RDG_ENABLE_DEBUG
```

AST · строки 26–34

```
28 Если (!GRDGValidation)
30   Завершает вызов без значения
33 Вызывает ValidateRHIAccess()
```

<a id="sym-1520818"></a>

## FRDGResource::ValidateRHIAccess

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 36 · function

```
void FRDGResource::ValidateRHIAccess() const
```

AST с фрагментами · строки 36–47

```
38 Если (!GRDGValidation)
40   Завершает вызов без значения
43 Вызывает checkf(bAllowRHIAccess || GRDGAllowRHIAccess.load(std::memory_order_relaxed) || GRDGAllowRHIAccessAsync.load(std::memory_order_relaxed), TEXT("Accessing the RHI resource of %s at this time is not allowed. If you hit this check in pass, ") TEXT("that is due to this resource not being referenced in the parameters of your pass."), Name)
```

<a id="sym-1520819"></a>

## FRDGUniformBuffer::MarkResourceAsUsed

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 49 · function

```
void FRDGUniformBuffer::MarkResourceAsUsed()
```

Внешние ветви препроцессора по исходному тексту

```
#if RDG_ENABLE_DEBUG
```

AST · строки 49–66

```
51 Если (!GRDGValidation)
53   Завершает вызов без значения
56 Вызывает FRDGResource::MarkResourceAsUsed()
59 Вызывает ParameterStruct.Enumerate([](FRDGParameter Parameter) { if (FRDGResourceRef Resource = Parameter.GetAsResource()) { Resource->MarkResourceAsUsed(); } })
```

<a id="sym-1520820"></a>

## FRDGUniformBuffer::MarkResourceAsUsed::__anon574205c80202

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 60 · function

```
FRDGUniformBuffer::MarkResourceAsUsed::__anon574205c80202(FRDGParameter Parameter)
```

Лямбда AST · строки 60–65

```
59 Захват лямбды — []
61 Если (FRDGResourceRef Resource = Parameter.GetAsResource())
63   Вызывает Resource->MarkResourceAsUsed()
```

<a id="sym-1520821"></a>

## FRDGUserValidation::FRDGUserValidation

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 68 · function

```
FRDGUserValidation::FRDGUserValidation(FRDGAllocator & InAllocator)
```

AST · строки 68–73

```
69 Инициализирует — : Allocator(InAllocator)
71 Вызывает checkf(!GRDGBuilderActive, TEXT("Another FRDGBuilder already exists on the stack. Only one builder can be created at a time. This builder instance should be merged into the parent one."))
72 Записывает в GRDGBuilderActive значение true
```

<a id="sym-1520822"></a>

## FRDGUserValidation::~FRDGUserValidation

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 75 · function

```
FRDGUserValidation::~FRDGUserValidation()
```

AST · строки 75–78

```
77 Вызывает checkf(bHasExecuted, TEXT("Render graph execution is required to ensure consistency with immediate mode."))
```

<a id="sym-1520823"></a>

## FRDGUserValidation::ExecuteGuard

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 80 · function

```
void FRDGUserValidation::ExecuteGuard(const TCHAR * Operation,const TCHAR * ResourceName)
```

AST · строки 80–83

```
82 Вызывает checkf(!bHasExecuted, TEXT("Render graph operation '%s' with resource '%s' must be performed prior to graph execution."), Operation, ResourceName)
```

<a id="sym-1520824"></a>

## FRDGUserValidation::ValidateCreateResource

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 85 · function

```
void FRDGUserValidation::ValidateCreateResource(FRDGResourceRef Resource)
```

AST · строки 85–92

```
87 Вызывает check(Resource)
89 Объявляет — bool bAlreadyInSet = false;
90 Вызывает ResourceMap.Emplace(Resource, &bAlreadyInSet)
91 Вызывает check(!bAlreadyInSet)
```

<a id="sym-1520825"></a>

## FRDGUserValidation::ValidateCreateViewableResource

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 94 · function

```
void FRDGUserValidation::ValidateCreateViewableResource(FRDGViewableResource * Resource)
```

Передаёт управление ValidateCreateResource с аргументами Resource. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ValidateCreateResource(Resource)
```

<a id="sym-1520826"></a>

## FRDGUserValidation::ValidateCreateTexture

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 99 · function

```
void FRDGUserValidation::ValidateCreateTexture(FRDGTextureRef Texture)
```

AST · строки 99–107

```
101 Если (!GRDGValidation)
103   Завершает вызов без значения
106 Вызывает ValidateCreateViewableResource(Texture)
```

<a id="sym-1520827"></a>

## FRDGUserValidation::ValidateCreateBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 109 · function

```
void FRDGUserValidation::ValidateCreateBuffer(FRDGBufferRef Buffer)
```

AST · строки 109–119

```
111 Если (!GRDGValidation)
113   Завершает вызов без значения
116 Вызывает ValidateCreateViewableResource(Buffer)
118 Вызывает checkf(Buffer->Desc.GetSize() > 0 || Buffer->NumElementsCallback, TEXT("Creating buffer '%s' is zero bytes in size."), Buffer->Name)
```

<a id="sym-1520828"></a>

## FRDGUserValidation::ValidateCreateSRV

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 121 · function

```
void FRDGUserValidation::ValidateCreateSRV(FRDGTextureSRVRef SRV)
```

AST · строки 121–129

```
123 Если (!GRDGValidation)
125   Завершает вызов без значения
128 Вызывает ValidateCreateResource(SRV)
```

<a id="sym-1520829"></a>

## FRDGUserValidation::ValidateCreateSRV

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 131 · function

```
void FRDGUserValidation::ValidateCreateSRV(FRDGBufferSRVRef SRV)
```

AST · строки 131–139

```
133 Если (!GRDGValidation)
135   Завершает вызов без значения
138 Вызывает ValidateCreateResource(SRV)
```

<a id="sym-1520830"></a>

## FRDGUserValidation::ValidateCreateUAV

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 141 · function

```
void FRDGUserValidation::ValidateCreateUAV(FRDGTextureUAVRef UAV)
```

AST · строки 141–149

```
143 Если (!GRDGValidation)
145   Завершает вызов без значения
148 Вызывает ValidateCreateResource(UAV)
```

<a id="sym-1520831"></a>

## FRDGUserValidation::ValidateCreateUAV

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 151 · function

```
void FRDGUserValidation::ValidateCreateUAV(FRDGBufferUAVRef UAV)
```

AST · строки 151–159

```
153 Если (!GRDGValidation)
155   Завершает вызов без значения
158 Вызывает ValidateCreateResource(UAV)
```

<a id="sym-1520832"></a>

## FRDGUserValidation::ValidateCreateUniformBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 161 · function

```
void FRDGUserValidation::ValidateCreateUniformBuffer(FRDGUniformBufferRef UniformBuffer)
```

AST · строки 161–169

```
163 Если (!GRDGValidation)
165   Завершает вызов без значения
168 Вызывает ValidateCreateResource(UniformBuffer)
```

<a id="sym-1520833"></a>

## FRDGUserValidation::ValidateRegisterExternalTexture

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 171 · function

```
void FRDGUserValidation::ValidateRegisterExternalTexture(const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,const TCHAR * Name,ERDGTextureFlags Flags)
```

AST · строки 171–184

```
176 Если (!GRDGValidation)
178   Завершает вызов без значения
181 Вызывает checkf(Name!=nullptr, TEXT("Attempted to register external texture with NULL name."))
182 Вызывает checkf(ExternalPooledTexture.IsValid(), TEXT("Attempted to register NULL external texture."))
183 Вызывает ExecuteGuard(TEXT("RegisterExternalTexture"), Name)
```

<a id="sym-1520834"></a>

## FRDGUserValidation::ValidateRegisterExternalBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 186 · function

```
void FRDGUserValidation::ValidateRegisterExternalBuffer(const TRefCountPtr<FRDGPooledBuffer> & ExternalPooledBuffer,const TCHAR * Name,ERDGBufferFlags Flags)
```

AST · строки 186–196

```
188 Если (!GRDGValidation)
190   Завершает вызов без значения
193 Вызывает checkf(Name!=nullptr, TEXT("Attempted to register external buffer with NULL name."))
194 Вызывает checkf(ExternalPooledBuffer.IsValid(), TEXT("Attempted to register NULL external buffer."))
195 Вызывает ExecuteGuard(TEXT("RegisterExternalBuffer"), Name)
```

<a id="sym-1520835"></a>

## FRDGUserValidation::ValidateRegisterExternalTexture

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 198 · function

```
void FRDGUserValidation::ValidateRegisterExternalTexture(FRDGTextureRef Texture)
```

AST · строки 198–206

```
200 Если (!GRDGValidation)
202   Завершает вызов без значения
205 Вызывает ValidateCreateTexture(Texture)
```

<a id="sym-1520836"></a>

## FRDGUserValidation::ValidateRegisterExternalBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 208 · function

```
void FRDGUserValidation::ValidateRegisterExternalBuffer(FRDGBufferRef Buffer)
```

AST · строки 208–216

```
210 Если (!GRDGValidation)
212   Завершает вызов без значения
215 Вызывает ValidateCreateBuffer(Buffer)
```

<a id="sym-1520837"></a>

## FRDGUserValidation::ValidateCreateTexture

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 218 · function

```
void FRDGUserValidation::ValidateCreateTexture(const FRDGTextureDesc & Desc,const TCHAR * Name,ERDGTextureFlags Flags)
```

AST · строки 218–242

```
220 Если (!GRDGValidation)
222   Завершает вызов без значения
225 Вызывает checkf(Name!=nullptr, TEXT("Creating a texture requires a valid debug name."))
226 Вызывает ExecuteGuard(TEXT("CreateTexture"), Name)
229 Вызывает check(FRDGTextureDesc::CheckValidity(Desc, Name))
232 Вызывает checkf(!EnumHasAnyFlags(Desc.Flags, ETextureCreateFlags::Presentable), TEXT("Illegal to create texture %s with presentable flag."), Name)
234 Объявляет — const bool bCanHaveUAV = EnumHasAnyFlags(Desc.Flags, TexCreate_UAV);
235 Объявляет — const bool bIsMSAA = Desc.NumSamples > 1;
238 Объявляет — const bool bIsUAVForMSAATexture = bIsMSAA && bCanHaveUAV;
239 Вызывает checkf(!bIsUAVForMSAATexture, TEXT("TexCreate_UAV is not allowed on MSAA texture %s."), Name)
241 Вызывает checkf(!EnumHasAnyFlags(Flags, ERDGTextureFlags::SkipTracking), TEXT("Cannot create texture %s with the SkipTracking flag. Only registered textures can use this flag."), Name)
```

<a id="sym-1520838"></a>

## FRDGUserValidation::ValidateCreateBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 244 · function

```
void FRDGUserValidation::ValidateCreateBuffer(const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGBufferFlags Flags)
```

AST · строки 244–260

```
246 Если (!GRDGValidation)
248   Завершает вызов без значения
251 Вызывает checkf(Name!=nullptr, TEXT("Creating a buffer requires a valid debug name."))
252 Вызывает ExecuteGuard(TEXT("CreateBuffer"), Name)
254 Если (EnumHasAllFlags(Desc.Usage, EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::ByteAddressBuffer))
256   Вызывает checkf(Desc.BytesPerElement == 4, TEXT("Creating buffer '%s' as a structured buffer that is also byte addressable, BytesPerElement must be 4! Instead it is %d"), Name, Desc.BytesPerElement)
259 Вызывает checkf(!EnumHasAnyFlags(Flags, ERDGBufferFlags::SkipTracking), TEXT("Cannot create buffer %s with the SkipTracking flag. Only registered buffers can use this flag."), Name)
```

<a id="sym-1520839"></a>

## FRDGUserValidation::ValidateCreateSRV

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 262 · function

```
void FRDGUserValidation::ValidateCreateSRV(const FRDGTextureSRVDesc & Desc)
```

AST · строки 262–273

```
264 Если (!GRDGValidation)
266   Завершает вызов без значения
269 Объявляет — FRDGTextureRef Texture = Desc.Texture;
270 Вызывает checkf(Texture, TEXT("Texture SRV created with a null texture."))
271 Вызывает ExecuteGuard(TEXT("CreateSRV"), Texture->Name)
272 Вызывает check(FRDGTextureSRVDesc::CheckValidity(Texture->Desc, Desc, Texture->Name))
```

<a id="sym-1520840"></a>

## FRDGUserValidation::ValidateCreateSRV

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 275 · function

```
void FRDGUserValidation::ValidateCreateSRV(const FRDGBufferSRVDesc & Desc)
```

AST · строки 275–285

```
277 Если (!GRDGValidation)
279   Завершает вызов без значения
282 Объявляет — FRDGBufferRef Buffer = Desc.Buffer;
283 Вызывает checkf(Buffer, TEXT("Buffer SRV created with a null buffer."))
284 Вызывает ExecuteGuard(TEXT("CreateSRV"), Buffer->Name)
```

<a id="sym-1520841"></a>

## FRDGUserValidation::ValidateCreateUAV

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 287 · function

```
void FRDGUserValidation::ValidateCreateUAV(const FRDGTextureUAVDesc & Desc)
```

AST · строки 287–301

```
289 Если (!GRDGValidation)
291   Завершает вызов без значения
294 Объявляет — FRDGTextureRef Texture = Desc.Texture;
296 Вызывает checkf(Texture, TEXT("Texture UAV created with a null texture."))
297 Вызывает ExecuteGuard(TEXT("CreateUAV"), Texture->Name)
299 Вызывает checkf(Texture->Desc.Flags & TexCreate_UAV, TEXT("Attempted to create UAV from texture %s which was not created with TexCreate_UAV"), Texture->Name)
300 Вызывает checkf(Desc.MipLevel < Texture->Desc.NumMips, TEXT("Failed to create UAV at mip %d: the texture %s has only %d mip levels."), Desc.MipLevel, Texture->Name, Texture->Desc.NumMips)
```

<a id="sym-1520842"></a>

## FRDGUserValidation::ValidateCreateUAV

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 303 · function

```
void FRDGUserValidation::ValidateCreateUAV(const FRDGBufferUAVDesc & Desc)
```

AST · строки 303–313

```
305 Если (!GRDGValidation)
307   Завершает вызов без значения
310 Объявляет — FRDGBufferRef Buffer = Desc.Buffer;
311 Вызывает checkf(Buffer, TEXT("Buffer UAV created with a null buffer."))
312 Вызывает ExecuteGuard(TEXT("CreateUAV"), Buffer->Name)
```

<a id="sym-1520843"></a>

## FRDGUserValidation::ValidateCreateUniformBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 315 · function

```
void FRDGUserValidation::ValidateCreateUniformBuffer(const void * ParameterStruct,const FShaderParametersMetadata * Metadata)
```

AST · строки 315–326

```
317 Если (!GRDGValidation)
319   Завершает вызов без значения
322 Вызывает check(Metadata)
323 Объявляет — const TCHAR* Name = Metadata->GetShaderVariableName();
324 Вызывает checkf(ParameterStruct, TEXT("Uniform buffer '%s' created with null parameters."), Name)
325 Вызывает ExecuteGuard(TEXT("CreateUniformBuffer"), Name)
```

<a id="sym-1520844"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 328 · function

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const void * InitialData,uint64 InitialDataSize)
```

AST · строки 328–338

```
330 Если (!GRDGValidation)
332   Завершает вызов без значения
335 Вызывает check(Buffer)
336 Вызывает checkf(!Buffer->bQueuedForUpload, TEXT("Buffer %s already has an upload queued. Only one upload can be done for each graph."), Buffer->Name)
337 Вызывает check(InitialData || InitialDataSize == 0)
```

<a id="sym-1520845"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 340 · function

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const void * InitialData,uint64 InitialDataSize,const FRDGBufferInitialDataFreeCallback & InitialDataFreeCallback)
```

AST · строки 340–350

```
342 Если (!GRDGValidation)
344   Завершает вызов без значения
347 Вызывает check(Buffer)
348 Вызывает checkf(!Buffer->bQueuedForUpload, TEXT("Buffer %s already has an upload queued. Only one upload can be done for each graph."), Buffer->Name)
349 Вызывает check((InitialData || InitialDataSize == 0) && InitialDataFreeCallback)
```

<a id="sym-1520846"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 352 · function

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const FRDGBufferInitialDataFillCallback & InitialDataFillCallback)
```

AST · строки 352–362

```
354 Если (!GRDGValidation)
356   Завершает вызов без значения
359 Вызывает check(Buffer)
360 Вызывает checkf(!Buffer->bQueuedForUpload, TEXT("Buffer %s already has an upload queued. Only one upload can be done for each graph."), Buffer->Name)
361 Вызывает check(InitialDataFillCallback)
```

<a id="sym-1520847"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 364 · function

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const FRDGBufferInitialDataCallback & InitialDataCallback,const FRDGBufferInitialDataSizeCallback & InitialDataSizeCallback)
```

AST · строки 364–374

```
366 Если (!GRDGValidation)
368   Завершает вызов без значения
371 Вызывает check(Buffer)
372 Вызывает checkf(!Buffer->bQueuedForUpload, TEXT("Buffer %s already has an upload queued. Only one upload can be done for each graph."), Buffer->Name)
373 Вызывает check(InitialDataCallback && InitialDataSizeCallback)
```

<a id="sym-1520848"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 376 · function

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const FRDGBufferInitialDataCallback & InitialDataCallback,const FRDGBufferInitialDataSizeCallback & InitialDataSizeCallback,const FRDGBufferInitialDataFreeCallback & InitialDataFreeCallback)
```

AST · строки 376–386

```
378 Если (!GRDGValidation)
380   Завершает вызов без значения
383 Вызывает check(Buffer)
384 Вызывает checkf(!Buffer->bQueuedForUpload, TEXT("Buffer %s already has an upload queued. Only one upload can be done for each graph."), Buffer->Name)
385 Вызывает check(InitialDataCallback && InitialDataSizeCallback && InitialDataFreeCallback)
```

<a id="sym-1520849"></a>

## FRDGUserValidation::ValidateCommitBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 388 · function

```
void FRDGUserValidation::ValidateCommitBuffer(FRDGBufferRef Buffer,uint64 CommitSizeInBytes)
```

AST · строки 388–399

```
390 Если (!GRDGValidation)
392   Завершает вызов без значения
395 Вызывает check(Buffer)
396 Вызывает checkf(EnumHasAnyFlags(Buffer->Desc.Usage, BUF_ReservedResource), TEXT("Buffer %s is not marked as reserved and thus cannot be queued for reserved resource commit."), Buffer->Name)
397 Вызывает checkf(Buffer->IsExternal(), TEXT("Only external buffers support commit operation. It is expected that reserved resource commit mechanism is only used when perserving buffer contents is required."))
398 Вызывает checkf(CommitSizeInBytes > 0, TEXT("Attempted to set a reserved buffer commit size of 0 for buffer %s"), Buffer->Name)
```

<a id="sym-1520850"></a>

## FRDGUserValidation::ValidateExtractTexture

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 401 · function

```
void FRDGUserValidation::ValidateExtractTexture(FRDGTextureRef Texture,TRefCountPtr<IPooledRenderTarget> * OutTexturePtr)
```

AST · строки 401–410

```
403 Если (!GRDGValidation)
405   Завершает вызов без значения
408 Вызывает ValidateExtractResource(Texture)
409 Вызывает checkf(OutTexturePtr, TEXT("Texture %s was extracted, but the output texture pointer is null."), Texture->Name)
```

<a id="sym-1520851"></a>

## FRDGUserValidation::ValidateExtractBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 412 · function

```
void FRDGUserValidation::ValidateExtractBuffer(FRDGBufferRef Buffer,TRefCountPtr<FRDGPooledBuffer> * OutBufferPtr)
```

AST · строки 412–421

```
414 Если (!GRDGValidation)
416   Завершает вызов без значения
419 Вызывает ValidateExtractResource(Buffer)
420 Вызывает checkf(OutBufferPtr, TEXT("Texture %s was extracted, but the output texture pointer is null."), Buffer->Name)
```

<a id="sym-1520852"></a>

## FRDGUserValidation::ValidateExtractResource

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 423 · function

```
void FRDGUserValidation::ValidateExtractResource(FRDGViewableResource * Resource)
```

AST · строки 423–430

```
425 Вызывает check(Resource)
427 Вызывает checkf(Resource->bProduced || Resource->bExternal || Resource->bQueuedForUpload, TEXT("Unable to queue the extraction of the resource %s because it has not been produced by any pass."), Resource->Name)
```

<a id="sym-1520853"></a>

## FRDGUserValidation::ValidateConvertToExternalResource

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 432 · function

```
void FRDGUserValidation::ValidateConvertToExternalResource(FRDGViewableResource * Resource)
```

AST · строки 432–443

```
434 Если (!GRDGValidation)
436   Завершает вызов без значения
439 Вызывает check(Resource)
440 Вызывает checkf(!bHasExecuteBegun || !Resource->bTransient, TEXT("Unable to convert resource %s to external because passes in the graph have already executed."), Resource->Name)
```

<a id="sym-1520854"></a>

## FRDGUserValidation::ValidateConvertToExternalUniformBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 445 · function

```
void FRDGUserValidation::ValidateConvertToExternalUniformBuffer(FRDGUniformBuffer * UniformBuffer)
```

AST · строки 445–456

```
447 Если (!GRDGValidation)
449   Завершает вызов без значения
452 Вызывает check(UniformBuffer)
453 Вызывает checkf(!bHasExecuteBegun, TEXT("Unable to convert uniform buffer %s to external because passes in the graph have already executed."), UniformBuffer->GetLayoutName())
```

<a id="sym-1520855"></a>

## FRDGUserValidation::TryMarkForClobber

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 458 · function

```
bool FRDGUserValidation::TryMarkForClobber(FRDGViewableResource * Resource) const
```

AST · строки 458–474

```
460 Если (!GRDGValidation)
462   Возвращает false
465 Вызывает check(Resource)
466 Объявляет — const bool bClobber = !Resource->bClobbered && !Resource->bExternal && !Resource->bQueuedForUpload && IsDebugAllowedForResource(Resource->Name);
468 Если (bClobber)
470   Записывает в Resource->bClobbered значение true
473 Возвращает bClobber
```

<a id="sym-1520856"></a>

## FRDGUserValidation::ValidateGetPooledTexture

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 476 · function

```
void FRDGUserValidation::ValidateGetPooledTexture(FRDGTextureRef Texture) const
```

AST · строки 476–485

```
478 Если (!GRDGValidation)
480   Завершает вызов без значения
483 Вызывает check(Texture)
484 Вызывает checkf(Texture->bExternal, TEXT("GetPooledTexture called on texture %s, but it is not external. Call PreallocateTexture or register as an external texture instead."), Texture->Name)
```

<a id="sym-1520857"></a>

## FRDGUserValidation::ValidateGetPooledBuffer

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 487 · function

```
void FRDGUserValidation::ValidateGetPooledBuffer(FRDGBufferRef Buffer) const
```

AST · строки 487–496

```
489 Если (!GRDGValidation)
491   Завершает вызов без значения
494 Вызывает check(Buffer)
495 Вызывает checkf(Buffer->bExternal, TEXT("GetPooledBuffer called on buffer %s, but it is not external. Call PreallocateBuffer or register as an external buffer instead."), Buffer->Name)
```

<a id="sym-1520858"></a>

## FRDGUserValidation::ValidateSetAccessFinal

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 498 · function

```
void FRDGUserValidation::ValidateSetAccessFinal(FRDGViewableResource * Resource,ERHIAccess AccessFinal)
```

AST · строки 498–509

```
500 Если (!GRDGValidation)
502   Завершает вызов без значения
505 Вызывает check(Resource)
506 Вызывает check(AccessFinal != ERHIAccess::Unknown && IsValidAccess(AccessFinal))
507 Вызывает checkf(Resource->bExternal || Resource->bExtracted, TEXT("Cannot set final access on non-external resource '%s' unless it is first extracted or preallocated."), Resource->Name)
508 Вызывает checkf(Resource->AccessModeState.Mode == FRDGViewableResource::EAccessMode::Internal, TEXT("Cannot set final access on a resource in external access mode: %s."), Resource->Name)
```

<a id="sym-1520859"></a>

## FRDGUserValidation::ValidateUseExternalAccessMode

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 511 · function

```
void FRDGUserValidation::ValidateUseExternalAccessMode(FRDGViewableResource * Resource,ERHIAccess ReadOnlyAccess,ERHIPipeline Pipelines)
```

AST с фрагментами · строки 511–540

```
513 Если (!GRDGValidation)
515   Завершает вызов без значения
518 Вызывает check(Resource)
519 Вызывает check(Pipelines != ERHIPipeline::None)
521 Объявляет — const auto& AccessModeState = Resource->AccessModeState;
522 Вызывает checkf(!AccessModeState.bLocked, TEXT("Resource is locked in external access mode by the SkipTracking resource flag: %s."), Resource->Name)
523 Вызывает checkf(IsReadOnlyExclusiveAccess(ReadOnlyAccess), TEXT("A read only access is required when use external access mode. (Resource: %s, Access: %s, Pipelines: %s)"), Resource->Name, *GetRHIAccessName(ReadOnlyAccess), *GetRHIPipelineName(Pipelines))
525 Вызывает checkf( AccessModeState.Mode == FRDGViewableResource::EAccessMode::Internal || (AccessModeState.Access == ReadOnlyAccess && AccessModeState.Pipelines == Pipelines), TEXT("UseExternalAccessMode called on a resource that is already in external access mode, but different parameters were used.\n") TEXT("Resource: %s\n") TEXT("\tExisting Access: %s, Requested Access: %s\n") TEXT("\tExisting Pipelines: %s, Requested Pipelines: %s\n"), Resource->Name, *GetRHIAccessName(AccessModeState.Access), *GetRHIAccessName(ReadOnlyAccess), *GetRHIPipelineName(AccessModeState.Pipelines), *GetRHIPipelineName(Pipelines))
534 Вызывает checkf(EnumHasAnyFlags(Pipelines, ERHIPipeline::Graphics) || !EnumHasAnyFlags(ReadOnlyAccess, AccessMaskRaster), TEXT("Raster access flags were specified for external access but the graphics pipe was not specified.\n") TEXT("Resource: %s\n") TEXT("\tRequested Access: %s\n") TEXT("\tRequested Pipelines: %s\n"), Resource->Name, *GetRHIAccessName(ReadOnlyAccess), *GetRHIPipelineName(Pipelines))
```

<a id="sym-1520860"></a>

## FRDGUserValidation::ValidateUseInternalAccessMode

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 542 · function

```
void FRDGUserValidation::ValidateUseInternalAccessMode(FRDGViewableResource * Resource)
```

AST · строки 542–553

```
544 Если (!GRDGValidation)
546   Завершает вызов без значения
549 Вызывает check(Resource)
551 Объявляет — const auto& AccessModeState = Resource->AccessModeState;
552 Вызывает checkf(!AccessModeState.bLocked, TEXT("Resource is locked in external access mode by the SkipTracking resource flag: %s."), Resource->Name)
```

<a id="sym-1520861"></a>

## FRDGUserValidation::ValidateExternalAccess

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 555 · function

```
void FRDGUserValidation::ValidateExternalAccess(FRDGViewableResource * Resource,ERHIAccess Access,const FRDGPass * Pass)
```

AST · строки 555–571

```
557 Если (!GRDGValidation)
559   Завершает вызов без значения
562 Объявляет — const auto& AccessModeState = Resource->AccessModeState;
564 Вызывает ensureMsgf(EnumHasAnyFlags(AccessModeState.Access, Access), TEXT("Resource %s is in external access mode and is valid for access with the following states: %s, but is being used in pass %s with access %s."), Resource->Name, *GetRHIAccessName(AccessModeState.Access), Pass->GetName(), *GetRHIAccessName(Access))
568 Вызывает ensureMsgf(EnumHasAnyFlags(AccessModeState.Pipelines, Pass->GetPipeline()), TEXT("Resource %s is in external access mode and is valid for access on the following pipelines: %s, but is being used on the %s pipe in pass %s."), Resource->Name, *GetRHIPipelineName(AccessModeState.Pipelines), *GetRHIPipelineName(Pass->GetPipeline()), Pass->GetName())
```

<a id="sym-1520862"></a>

## FRDGUserValidation::ValidateAddSubresourceAccess

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 573 · function

```
void FRDGUserValidation::ValidateAddSubresourceAccess(FRDGViewableResource * Resource,const FRDGSubresourceState & Subresource,ERHIAccess Access)
```

AST · строки 573–586

```
575 Если (!GRDGValidation)
577   Завершает вызов без значения
580 Объявляет — const bool bOldAccessMergeable = EnumHasAnyFlags(Subresource.Access, GRHIMergeableAccessMask) || Subresource.Access == ERHIAccess::Unknown;
581 Объявляет — const bool bNewAccessMergeable = EnumHasAnyFlags(Access, GRHIMergeableAccessMask);
583 Вызывает checkf(bOldAccessMergeable || bNewAccessMergeable || Subresource.Access == Access, TEXT("Resource %s has incompatible access states specified for the same subresource. AccessBefore: %s, AccessAfter: %s."), Resource->Name, *GetRHIAccessName(Subresource.Access), *GetRHIAccessName(Access))
```

<a id="sym-1520863"></a>

## FRDGUserValidation::ValidateAddPass

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 588 · function

```
void FRDGUserValidation::ValidateAddPass(const FRDGEventName & Name,ERDGPassFlags Flags)
```

AST · строки 588–599

```
590 Если (!GRDGValidation)
592   Завершает вызов без значения
595 Вызывает ExecuteGuard(TEXT("AddPass"), Name.GetTCHAR())
597 Вызывает checkf(!EnumHasAnyFlags(Flags, ERDGPassFlags::Copy | ERDGPassFlags::Compute | ERDGPassFlags::AsyncCompute | ERDGPassFlags::Raster), TEXT("Pass %s may not specify any of the (Copy, Compute, AsyncCompute, Raster) flags, because it has no parameters. Use None instead."), Name.GetTCHAR())
```

<a id="sym-1520864"></a>

## FRDGUserValidation::ValidateAddPass

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 601 · function

```
void FRDGUserValidation::ValidateAddPass(const void * ParameterStruct,const FShaderParametersMetadata * Metadata,const FRDGEventName & Name,ERDGPassFlags Flags)
```

AST · строки 601–625

```
603 Если (!GRDGValidation)
605   Завершает вызов без значения
608 Вызывает checkf(ParameterStruct, TEXT("Pass '%s' created with null parameters."), Name.GetTCHAR())
609 Вызывает ExecuteGuard(TEXT("AddPass"), Name.GetTCHAR())
611 Вызывает checkf(EnumHasAnyFlags(Flags, ERDGPassFlags::Raster | ERDGPassFlags::Compute | ERDGPassFlags::AsyncCompute | ERDGPassFlags::Copy), TEXT("Pass %s must specify at least one of the following flags: (Copy, Compute, AsyncCompute, Raster)"), Name.GetTCHAR())
614 Вызывает checkf(!EnumHasAllFlags(Flags, ERDGPassFlags::Compute | ERDGPassFlags::AsyncCompute), TEXT("Pass %s specified both Compute and AsyncCompute. They are mutually exclusive."), Name.GetTCHAR())
617 Вызывает checkf(!EnumHasAllFlags(Flags, ERDGPassFlags::Raster | ERDGPassFlags::AsyncCompute), TEXT("Pass %s specified both Raster and AsyncCompute. They are mutually exclusive."), Name.GetTCHAR())
620 Вызывает checkf(!EnumHasAllFlags(Flags, ERDGPassFlags::SkipRenderPass) || EnumHasAllFlags(Flags, ERDGPassFlags::Raster), TEXT("Pass %s specified SkipRenderPass without Raster. Only raster passes support this flag."), Name.GetTCHAR())
623 Вызывает checkf(!EnumHasAllFlags(Flags, ERDGPassFlags::NeverMerge) || EnumHasAllFlags(Flags, ERDGPassFlags::Raster), TEXT("Pass %s specified NeverMerge without Raster. Only raster passes support this flag."), Name.GetTCHAR())
```

<a id="sym-1520865"></a>

## FRDGUserValidation::ValidateAddPass

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 627 · function

```
void FRDGUserValidation::ValidateAddPass(const FRDGPass * Pass)
```

AST · строки 627–919

```
629 Если (!GRDGValidation)
631   Завершает вызов без значения
634 Объявляет — const FRenderTargetBindingSlots* RenderTargetBindingSlots = nullptr;
637 Объявляет — const ERDGPassFlags PassFlags = Pass->GetFlags();
638 Объявляет — const FRDGParameterStruct PassParameters = Pass->GetParameters();
640 Объявляет — const TCHAR* PassName = Pass->GetName();
641 Объявляет — const bool bIsRaster = EnumHasAnyFlags(PassFlags, ERDGPassFlags::Raster);
642 Объявляет — const bool bIsCopy = EnumHasAnyFlags(PassFlags, ERDGPassFlags::Copy);
643 Объявляет — const bool bIsAnyCompute = EnumHasAnyFlags(PassFlags, ERDGPassFlags::Compute | ERDGPassFlags::AsyncCompute);
644 Объявляет — const bool bSkipRenderPass = EnumHasAnyFlags(PassFlags, ERDGPassFlags::SkipRenderPass);
646 Объявляет — const auto MarkAsProduced = [&](FRDGViewableResource* Resource) { // Currently a no-op. };
651 Объявляет — const auto MarkAsConsumed = [&] (FRDGViewableResource* Resource) { ensureMsgf(Resource->bProduced || Resource->bExternal || Resource->bQueuedForUpload, TEXT("Pass %s has a read dependency on %s, but it was never written to."), PassName, Resource->Name); };
658 Объявляет — const auto CheckValidResource = [&](FRDGResourceRef Resource) { checkf(ResourceMap.Contains(Resource), TEXT("Resource at %p registered with pass %s is not part of the graph and is likely a dangling pointer or garbage value."), Resource, Pass->GetName()); };
663 Объявляет — const auto CheckComputeOrRaster = [&](FRDGResourceRef Resource) { ensureMsgf(bIsAnyCompute || bIsRaster, TEXT("Pass %s, parameter %s is valid for Raster or (Async)Compute, but neither flag is set."), PassName, Resource->Name); };
668 Объявляет — bool bCanProduce = false;
670 Объявляет — const auto CheckResourceAccess = [&](FRDGViewableResource* Resource, ERHIAccess Access) { checkf(bIsCopy || !EnumHasAnyFlags(Access, AccessMaskCopy), TEXT("Pass '%s' uses resource '%s' with access '%s' containing states which require the 'ERDGPass::Copy' flag."), Pass->GetName(), Resource->Name, *GetRHIAccessName(Access)); checkf(bIsAnyCompute || !EnumHasAnyFlags(Access, AccessMaskCompute), TEXT("Pass '%s' uses resource '%s' with access '%s' containing states which require the 'ERDGPass::Compute' or 'ERDGPassFlags::AsyncCompute' flag."), Pass->GetName(), Resource->Name, *GetRHIAccessName(Access)); checkf(bIsRaster || !EnumHasAnyFlags(Access, AccessMaskRaster), TEXT("Pass '%s' uses resource '%s' with access '%s' containing states which require the 'ERDGPass::Raster' flag."), Pass->GetName(), Resource->Name, *GetRHIAccessName(Access)); checkf(bIsAnyCompute || bIsRaster || !EnumHasAnyFlags(Access, AccessMaskComputeOrRaster), TEXT("Pass '%s' uses resource '%s' with access '%s' containing states which require the 'ERDGPassFlags::Compute' or 'ERDGPassFlags::AsyncCompute' or 'ERDGPass::Raster' flag."), Pass->GetName(), Resource->Name, *GetRHIAccessName(Access)); };
678 Объявляет — const auto CheckBufferAccess = [&](FRDGBufferRef Buffer, ERHIAccess Access) { CheckResourceAccess(Buffer, Access); if (IsWritableAccess(Access)) { bCanProduce = true; } };
688 Объявляет — const auto CheckTextureAccess = [&](FRDGTextureRef Texture, ERHIAccess Access) { CheckResourceAccess(Texture, Access); if (IsWritableAccess(Access)) { bCanProduce = true; } };
698 Вызывает PassParameters.Enumerate([&](FRDGParameter Parameter) { if (Parameter.IsResource()) { if (FRDGResourceRef Resource = Parameter.GetAsResource()) { CheckValidResource(Resource); } } switch (Parameter.GetType()) { case UBMT_RDG_TEXTURE: { if (FRDGTextureRef Texture = Parameter.GetAsTexture()) { MarkAsConsumed(Texture); } } break; case UBMT_RDG_TEXTURE_SRV: case UBMT_RDG_TEXTURE_NON_PIXEL_SRV: { if (FRDGTextureSRVRef SRV = Parameter.GetAsTextureSRV()) { FRDGTextureRef Texture = SRV->GetParent(); CheckComputeOrRaster(Texture); MarkAsConsumed(Texture); } } break; case UBMT_RDG_TEXTURE_UAV: { bCanProduce = true; if (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV()) { FRDGTextureRef Texture = UAV->GetParent(); CheckComputeOrRaster(Texture); MarkAsProduced(Texture); } } break; case UBMT_RDG_BUFFER_SRV: { if (FRDGBufferSRVRef SRV = Parameter.GetAsBufferSRV()) { FRDGBufferRef Buffer = SRV->GetParent(); CheckComputeOrRaster(Buffer); MarkAsConsumed(Buffer); } } break; case UBMT_RDG_BUFFER_UAV: { bCanProduce = true; if (FRDGBufferUAVRef UAV = Parameter.GetAsBufferUAV()) { FRDGBufferRef Buffer = UAV->GetParent(); CheckComputeOrRaster(Buffer); MarkAsProduced(Buffer); } } break; case UBMT_RDG_TEXTURE_ACCESS: { FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess(); bCanProduce |= IsWritableAccess(TextureAccess.GetAccess()); if (TextureAccess) { CheckTextureAccess(TextureAccess.GetTexture(), TextureAccess.GetAccess()); } } break; case UBMT_RDG_TEXTURE_ACCESS_ARRAY: { const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray(); for (FRDGTextureAccess TextureAccess : TextureAccessArray) { CheckTextureAccess(TextureAccess.GetTexture(), TextureAccess.GetAccess()); } } break; case UBMT_RDG_BUFFER_ACCESS: { FRDGBufferAccess BufferAccess = Parameter.GetAsBufferAccess(); if (BufferAccess) { CheckBufferAccess(BufferAccess.GetBuffer(), BufferAccess.GetAccess()); } } break; case UBMT_RDG_BUFFER_ACCESS_ARRAY: { const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray(); for (FRDGBufferAccess BufferAccess : BufferAccessArray) { CheckBufferAccess(BufferAccess.GetBuffer(), BufferAccess.GetAccess()); } } break; case UBMT_RENDER_TARGET_BINDING_SLOTS: { RenderTargetBindingSlots = &Parameter.GetAsRenderTargetBindingSlots(); bCanProduce = true; } break; } })
811 Вызывает checkf(bCanProduce || EnumHasAnyFlags(PassFlags, ERDGPassFlags::NeverCull) || PassParameters.HasExternalOutputs(), TEXT("Pass '%s' has no graph parameters defined on its parameter struct and did not specify 'NeverCull'. The pass will always be culled."), PassName)
815 Если (RenderTargetBindingSlots)
817   Вызывает checkf(bIsRaster, TEXT("Pass '%s' has render target binding slots but is not set to 'Raster'."), PassName)
819 Иначе
821   Вызывает checkf(!bIsRaster || bSkipRenderPass, TEXT("Pass '%s' is set to 'Raster' but is missing render target binding slots. Use 'SkipRenderPass' if this is desired."), PassName)
825 Если (RenderTargetBindingSlots)
827   Объявляет — const auto& RenderTargets = RenderTargetBindingSlots->Output;
829   Если (FRDGTextureRef Texture = RenderTargetBindingSlots->ShadingRateTexture)
831     Вызывает CheckValidResource(Texture)
832     Вызывает MarkAsConsumed(Texture)
835   Объявляет — const auto& DepthStencil = RenderTargetBindingSlots->DepthStencil;
837   Объявляет — const auto CheckDepthStencil = [&](FRDGTextureRef Texture) { // Depth stencil only supports one mip, since there isn't actually a way to select the mip level. check(Texture->Desc.NumMips == 1); CheckValidResource(Texture); if (DepthStencil.GetDepthStencilAccess().IsAnyWrite()) { MarkAsProduced(Texture); } else { MarkAsConsumed(Texture); } };
852   Объявляет — FRDGTextureRef Texture = DepthStencil.GetTexture();
854   Если (Texture)
856     Вызывает checkf( EnumHasAnyFlags(Texture->Desc.Flags, TexCreate_DepthStencilTargetable | TexCreate_DepthStencilResolveTarget), TEXT("Pass '%s' attempted to bind texture '%s' as a depth stencil render target, but the texture has not been created with TexCreate_DepthStencilTargetable."), PassName, Texture->Name)
861     Вызывает CheckDepthStencil(Texture)
865   Объявляет — const uint32 RenderTargetCount = RenderTargets.Num();
869   Объявляет — uint32 ValidRenderTargetCount = RenderTargetCount;
871   Цикл — for (uint32 RenderTargetIndex = 0; RenderTargetIndex < RenderTargetCount; ++RenderTargetIndex)
873     Объявляет — const FRenderTargetBinding& RenderTarget = RenderTargets[RenderTargetIndex];
875     Объявляет — FRDGTextureRef Texture = RenderTarget.GetTexture();
876     Объявляет — FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture();
878     Если (ResolveTexture && ResolveTexture != Texture)
880       Вызывает checkf(RenderTarget.GetTexture(), TEXT("Pass %s specified resolve target '%s' with a null render target."), PassName, ResolveTexture->Name)
882       Вызывает ensureMsgf( EnumHasAnyFlags(ResolveTexture->Desc.Flags, TexCreate_ResolveTargetable), TEXT("Pass '%s' attempted to bind texture '%s' as a render target, but the texture has not been created with TexCreate_ResolveTargetable."), PassName, ResolveTexture->Name)
887       Вызывает CheckValidResource(Texture)
888       Вызывает MarkAsProduced(ResolveTexture)
891     Если (Texture)
893       Вызывает ensureMsgf( EnumHasAnyFlags(Texture->Desc.Flags, TexCreate_RenderTargetable | TexCreate_ResolveTargetable), TEXT("Pass '%s' attempted to bind texture '%s' as a render target, but the texture has not been created with TexCreate_RenderTargetable."), PassName, Texture->Name)
898       Вызывает CheckValidResource(Texture)
901       Вызывает MarkAsProduced(Texture)
903     Иначе
906       Записывает в ValidRenderTargetCount значение RenderTargetIndex
907       Выходит из ближайшего цикла или switch — break;
912   Цикл — for (uint32 RenderTargetIndex = ValidRenderTargetCount; RenderTargetIndex < RenderTargetCount; ++RenderTargetIndex)
914     Объявляет — const FRenderTargetBinding& RenderTarget = RenderTargets[RenderTargetIndex];
915     Вызывает checkf(RenderTarget.GetTexture() == nullptr && RenderTarget.GetResolveTexture() == nullptr, TEXT("Render targets must be packed. No empty spaces in the array."))
```

<a id="sym-1520866"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80302

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 647 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80302(FRDGViewableResource* Resource)
```

Лямбда AST · строки 647–649

```
646 Захват лямбды — [&]
647 Пустое тело функции.
```

<a id="sym-1520867"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80402

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 652 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80402(FRDGViewableResource* Resource)
```

Лямбда AST · строки 652–656

```
651 Захват лямбды — [&]
653 Вызывает ensureMsgf(Resource->bProduced || Resource->bExternal || Resource->bQueuedForUpload, TEXT("Pass %s has a read dependency on %s, but it was never written to."), PassName, Resource->Name)
```

<a id="sym-1520868"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80502

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 659 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80502(FRDGResourceRef Resource)
```

Лямбда AST · строки 659–661

```
658 Захват лямбды — [&]
660 Вызывает checkf(ResourceMap.Contains(Resource), TEXT("Resource at %p registered with pass %s is not part of the graph and is likely a dangling pointer or garbage value."), Resource, Pass->GetName())
```

<a id="sym-1520869"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80602

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 664 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80602(FRDGResourceRef Resource)
```

Лямбда AST · строки 664–666

```
663 Захват лямбды — [&]
665 Вызывает ensureMsgf(bIsAnyCompute || bIsRaster, TEXT("Pass %s, parameter %s is valid for Raster or (Async)Compute, but neither flag is set."), PassName, Resource->Name)
```

<a id="sym-1520870"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80702

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 671 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80702(FRDGViewableResource* Resource, ERHIAccess Access)
```

Лямбда AST · строки 671–676

```
670 Захват лямбды — [&]
672 Вызывает checkf(bIsCopy || !EnumHasAnyFlags(Access, AccessMaskCopy), TEXT("Pass '%s' uses resource '%s' with access '%s' containing states which require the 'ERDGPass::Copy' flag."), Pass->GetName(), Resource->Name, *GetRHIAccessName(Access))
673 Вызывает checkf(bIsAnyCompute || !EnumHasAnyFlags(Access, AccessMaskCompute), TEXT("Pass '%s' uses resource '%s' with access '%s' containing states which require the 'ERDGPass::Compute' or 'ERDGPassFlags::AsyncCompute' flag."), Pass->GetName(), Resource->Name, *GetRHIAccessName(Access))
674 Вызывает checkf(bIsRaster || !EnumHasAnyFlags(Access, AccessMaskRaster), TEXT("Pass '%s' uses resource '%s' with access '%s' containing states which require the 'ERDGPass::Raster' flag."), Pass->GetName(), Resource->Name, *GetRHIAccessName(Access))
675 Вызывает checkf(bIsAnyCompute || bIsRaster || !EnumHasAnyFlags(Access, AccessMaskComputeOrRaster), TEXT("Pass '%s' uses resource '%s' with access '%s' containing states which require the 'ERDGPassFlags::Compute' or 'ERDGPassFlags::AsyncCompute' or 'ERDGPass::Raster' flag."), Pass->GetName(), Resource->Name, *GetRHIAccessName(Access))
```

<a id="sym-1520871"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80802

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 679 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80802(FRDGBufferRef Buffer, ERHIAccess Access)
```

Лямбда AST · строки 679–686

```
678 Захват лямбды — [&]
680 Вызывает CheckResourceAccess(Buffer, Access)
682 Если (IsWritableAccess(Access))
684   Записывает в bCanProduce значение true
```

<a id="sym-1520872"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80902

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 689 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80902(FRDGTextureRef Texture, ERHIAccess Access)
```

Лямбда AST · строки 689–696

```
688 Захват лямбды — [&]
690 Вызывает CheckResourceAccess(Texture, Access)
692 Если (IsWritableAccess(Access))
694   Записывает в bCanProduce значение true
```

<a id="sym-1520873"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80a02

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 699 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80a02(FRDGParameter Parameter)
```

Лямбда AST · строки 699–809

```
698 Захват лямбды — [&]
700 Если (Parameter.IsResource())
702   Если (FRDGResourceRef Resource = Parameter.GetAsResource())
704     Вызывает CheckValidResource(Resource)
708 Выбор ветви — switch (Parameter.GetType())
710   Ветка UBMT_RDG_TEXTURE
712     Если (FRDGTextureRef Texture = Parameter.GetAsTexture())
714       Вызывает MarkAsConsumed(Texture)
717     Выходит из ближайшего цикла или switch — break;
718   Ветка UBMT_RDG_TEXTURE_SRV
719   Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
721     Если (FRDGTextureSRVRef SRV = Parameter.GetAsTextureSRV())
723       Объявляет — FRDGTextureRef Texture = SRV->GetParent();
724       Вызывает CheckComputeOrRaster(Texture)
725       Вызывает MarkAsConsumed(Texture)
728     Выходит из ближайшего цикла или switch — break;
729   Ветка UBMT_RDG_TEXTURE_UAV
731     Записывает в bCanProduce значение true
732     Если (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV())
734       Объявляет — FRDGTextureRef Texture = UAV->GetParent();
735       Вызывает CheckComputeOrRaster(Texture)
736       Вызывает MarkAsProduced(Texture)
739     Выходит из ближайшего цикла или switch — break;
740   Ветка UBMT_RDG_BUFFER_SRV
742     Если (FRDGBufferSRVRef SRV = Parameter.GetAsBufferSRV())
744       Объявляет — FRDGBufferRef Buffer = SRV->GetParent();
745       Вызывает CheckComputeOrRaster(Buffer)
746       Вызывает MarkAsConsumed(Buffer)
749     Выходит из ближайшего цикла или switch — break;
750   Ветка UBMT_RDG_BUFFER_UAV
752     Записывает в bCanProduce значение true
753     Если (FRDGBufferUAVRef UAV = Parameter.GetAsBufferUAV())
755       Объявляет — FRDGBufferRef Buffer = UAV->GetParent();
756       Вызывает CheckComputeOrRaster(Buffer)
757       Вызывает MarkAsProduced(Buffer)
760     Выходит из ближайшего цикла или switch — break;
761   Ветка UBMT_RDG_TEXTURE_ACCESS
763     Объявляет — FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess();
764     Обновляет bCanProduce операцией |= с IsWritableAccess(TextureAccess.GetAccess())
766     Если (TextureAccess)
768       Вызывает CheckTextureAccess(TextureAccess.GetTexture(), TextureAccess.GetAccess())
771     Выходит из ближайшего цикла или switch — break;
772   Ветка UBMT_RDG_TEXTURE_ACCESS_ARRAY
774     Объявляет — const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray();
776     Перебор — for (FRDGTextureAccess TextureAccess : TextureAccessArray)
778       Вызывает CheckTextureAccess(TextureAccess.GetTexture(), TextureAccess.GetAccess())
781     Выходит из ближайшего цикла или switch — break;
782   Ветка UBMT_RDG_BUFFER_ACCESS
784     Объявляет — FRDGBufferAccess BufferAccess = Parameter.GetAsBufferAccess();
786     Если (BufferAccess)
788       Вызывает CheckBufferAccess(BufferAccess.GetBuffer(), BufferAccess.GetAccess())
791     Выходит из ближайшего цикла или switch — break;
792   Ветка UBMT_RDG_BUFFER_ACCESS_ARRAY
794     Объявляет — const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray();
796     Перебор — for (FRDGBufferAccess BufferAccess : BufferAccessArray)
798       Вызывает CheckBufferAccess(BufferAccess.GetBuffer(), BufferAccess.GetAccess())
801     Выходит из ближайшего цикла или switch — break;
802   Ветка UBMT_RENDER_TARGET_BINDING_SLOTS
804     Записывает в RenderTargetBindingSlots значение &Parameter.GetAsRenderTargetBindingSlots()
805     Записывает в bCanProduce значение true
807     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1520874"></a>

## FRDGUserValidation::ValidateAddPass::__anon574205c80b02

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 838 · function

```
FRDGUserValidation::ValidateAddPass::__anon574205c80b02(FRDGTextureRef Texture)
```

Лямбда AST · строки 838–850

```
837 Захват лямбды — [&]
840 Вызывает check(Texture->Desc.NumMips == 1)
841 Вызывает CheckValidResource(Texture)
842 Если (DepthStencil.GetDepthStencilAccess().IsAnyWrite())
844   Вызывает MarkAsProduced(Texture)
846 Иначе
848   Вызывает MarkAsConsumed(Texture)
```

<a id="sym-1520875"></a>

## FRDGUserValidation::ValidateExecuteBegin

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 921 · function

```
void FRDGUserValidation::ValidateExecuteBegin()
```

AST · строки 921–926

```
923 Вызывает checkf(!bHasExecuted, TEXT("Render graph execution should only happen once to ensure consistency with immediate mode."))
924 Вызывает check(!bHasExecuteBegun)
925 Записывает в bHasExecuteBegun значение true
```

<a id="sym-1520876"></a>

## FRDGUserValidation::ValidateExecuteEnd

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 928 · function

```
void FRDGUserValidation::ValidateExecuteEnd()
```

AST · строки 928–934

```
930 Вызывает check(bHasExecuteBegun)
932 Записывает в bHasExecuted значение true
933 Записывает в GRDGBuilderActive значение false
```

<a id="sym-1520877"></a>

## FRDGUserValidation::ValidateExecutePassBegin

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 936 · function

```
void FRDGUserValidation::ValidateExecutePassBegin(const FRDGPass * Pass)
```

AST · строки 936–944

```
938 Если (bParallelExecuteEnabled || !GRDGValidation)
940   Завершает вызов без значения
943 Вызывает SetAllowRHIAccess(Pass, true)
```

<a id="sym-1520878"></a>

## FRDGUserValidation::ValidateExecutePassEnd

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 946 · function

```
void FRDGUserValidation::ValidateExecutePassEnd(const FRDGPass * Pass)
```

AST · строки 946–954

```
948 Если (bParallelExecuteEnabled || !GRDGValidation)
950   Завершает вызов без значения
953 Вызывает SetAllowRHIAccess(Pass, false)
```

<a id="sym-1520879"></a>

## FRDGUserValidation::SetAllowRHIAccess

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 956 · function

```
void FRDGUserValidation::SetAllowRHIAccess(const FRDGPass * Pass,bool bAllowAccess)
```

AST · строки 956–1016

```
958 Если (!GRDGValidation)
960   Завершает вызов без значения
963 Вызывает Pass->GetParameters().Enumerate([&](FRDGParameter Parameter) { if (Parameter.IsResource()) { if (FRDGResourceRef Resource = Parameter.GetAsResource()) { Resource->bAllowRHIAccess = bAllowAccess; } } else if (Parameter.IsBufferAccessArray()) { for (FRDGBufferAccess BufferAccess : Parameter.GetAsBufferAccessArray()) { BufferAccess->bAllowRHIAccess = bAllowAccess; } } else if (Parameter.IsTextureAccessArray()) { for (FRDGTextureAccess TextureAccess : Parameter.GetAsTextureAccessArray()) { TextureAccess->bAllowRHIAccess = bAllowAccess; } } else if (Parameter.IsRenderTargetBindingSlots()) { const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots(); RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { RenderTarget.GetTexture()->bAllowRHIAccess = bAllowAccess; if (FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture()) { ResolveTexture->bAllowRHIAccess = bAllowAccess; } }); if (FRDGTextureRef Texture = RenderTargets.DepthStencil.GetTexture()) { Texture->bAllowRHIAccess = bAllowAccess; } if (FRDGTextureRef ResolveTexture = RenderTargets.DepthStencil.GetResolveTexture()) { ResolveTexture->bAllowRHIAccess = bAllowAccess; } if (FRDGTexture* Texture = RenderTargets.ShadingRateTexture) { Texture->bAllowRHIAccess = bAllowAccess; } } })
```

<a id="sym-1520880"></a>

## FRDGUserValidation::SetAllowRHIAccess::__anon574205c80c02

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 964 · function

```
FRDGUserValidation::SetAllowRHIAccess::__anon574205c80c02(FRDGParameter Parameter)
```

Лямбда AST · строки 964–1015

```
963 Захват лямбды — [&]
965 Если (Parameter.IsResource())
967   Если (FRDGResourceRef Resource = Parameter.GetAsResource())
969     Записывает в Resource->bAllowRHIAccess значение bAllowAccess
972 Иначе
972   Если (Parameter.IsBufferAccessArray())
974     Перебор — for (FRDGBufferAccess BufferAccess : Parameter.GetAsBufferAccessArray())
976       Записывает в BufferAccess->bAllowRHIAccess значение bAllowAccess
979   Иначе
979     Если (Parameter.IsTextureAccessArray())
981       Перебор — for (FRDGTextureAccess TextureAccess : Parameter.GetAsTextureAccessArray())
983         Записывает в TextureAccess->bAllowRHIAccess значение bAllowAccess
986     Иначе
986       Если (Parameter.IsRenderTargetBindingSlots())
988         Объявляет — const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots();
990         Вызывает RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { RenderTarget.GetTexture()->bAllowRHIAccess = bAllowAccess; if (FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture()) { ResolveTexture->bAllowRHIAccess = bAllowAccess; } })
1000         Если (FRDGTextureRef Texture = RenderTargets.DepthStencil.GetTexture())
1002           Записывает в Texture->bAllowRHIAccess значение bAllowAccess
1005         Если (FRDGTextureRef ResolveTexture = RenderTargets.DepthStencil.GetResolveTexture())
1007           Записывает в ResolveTexture->bAllowRHIAccess значение bAllowAccess
1010         Если (FRDGTexture* Texture = RenderTargets.ShadingRateTexture)
1012           Записывает в Texture->bAllowRHIAccess значение bAllowAccess
```

<a id="sym-1520881"></a>

## FRDGUserValidation::SetAllowRHIAccess::__anon574205c80c02::__anon574205c80d02

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 991 · function

```
FRDGUserValidation::SetAllowRHIAccess::__anon574205c80c02::__anon574205c80d02(FRenderTargetBinding RenderTarget)
```

Лямбда AST · строки 991–998

```
990 Захват лямбды — [&]
992 Записывает в RenderTarget.GetTexture()->bAllowRHIAccess значение bAllowAccess
994 Если (FRDGTextureRef ResolveTexture = RenderTarget.GetResolveTexture())
996   Записывает в ResolveTexture->bAllowRHIAccess значение bAllowAccess
```

<a id="sym-1520882"></a>

## FRDGBarrierValidation::FRDGBarrierValidation

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 1018 · function

```
FRDGBarrierValidation::FRDGBarrierValidation(const FRDGPassRegistry * InPasses,const FRDGEventName & InGraphName)
```

AST · строки 1018–1023

```
1019 Инициализирует — : Passes(InPasses) , GraphName(InGraphName.GetTCHAR())
1022 Вызывает check(Passes)
```

<a id="sym-1520883"></a>

## FRDGBarrierValidation::ValidateBarrierBatchBegin

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 1025 · function

```
void FRDGBarrierValidation::ValidateBarrierBatchBegin(const FRDGPass * Pass,const FRDGBarrierBatchBegin & Batch)
```

AST · строки 1025–1141

```
1027 Если (!GRDGTransitionLog)
1029   Завершает вызов без значения
1032 Объявляет — FResourceMap* ResourceMap = BatchMap.Find(&Batch);
1034 Если (!ResourceMap)
1036   Записывает в ResourceMap значение &BatchMap.Emplace(&Batch)
1038   Цикл — for (int32 Index = 0; Index < Batch.Transitions.Num(); ++Index)
1040     Объявляет — FRDGViewableResource* Resource = Batch.DebugTransitionResources[Index];
1041     Объявляет — const FRDGTransitionInfo& Transition = Batch.Transitions[Index];
1043     Если (Resource->Type == ERDGViewableResourceType::Texture)
1045       Вызывает ResourceMap->Textures.FindOrAdd(static_cast<FRDGTextureRef>(Resource)).Add(Transition)
1047     Иначе
1049       Вызывает check(Resource->Type == ERDGViewableResourceType::Buffer)
1050       Вызывает ResourceMap->Buffers.Emplace(static_cast<FRDGBufferRef>(Resource), Transition)
1054   Цикл — for (int32 Index = 0; Index < Batch.Aliases.Num(); ++Index)
1056     Вызывает ResourceMap->Aliases.Emplace(Batch.DebugAliasingResources[Index], Batch.Aliases[Index])
1060 Если (!IsDebugAllowedForGraph(GraphName) || !IsDebugAllowedForPass(Pass->GetName()))
1062   Завершает вызов без значения
1065 Объявляет — bool bFoundFirst = false;
1067 Объявляет — const auto LogHeader = [&]() { if (!bFoundFirst) { bFoundFirst = true; UE_LOGF(LogRDG, Display, "[%ls(Index: %d, Pipeline: %ls): Batch: (%p) %ls] (Begin):", Pass->GetName(), Pass->GetHandle().GetIndex(), *GetRHIPipelineName(Pass->GetPipeline()), &Batch, Batch.DebugName); } };
1076 Перебор — for (const auto& KeyValue : ResourceMap->Aliases)
1078   Объявляет — const FRHITransientAliasingInfo& Info = KeyValue.Value;
1079   Если (Info.IsAcquire())
1081     Объявляет — FRDGViewableResource* Resource = KeyValue.Key;
1083     Если (IsDebugAllowedForResource(Resource->Name))
1085       Вызывает LogHeader()
1086       Вызывает UE_LOGF(LogRDG, Display, "\tRDG(%p) RHI(%p) %ls - Acquire", Resource, Resource->GetRHIUnchecked(), Resource->Name)
1091 Перебор — for (const auto& Pair : ResourceMap->Textures)
1093   Объявляет — FRDGTextureRef Texture = Pair.Key;
1095   Если (!IsDebugAllowedForResource(Texture->Name))
1097     Переходит к следующей итерации — continue;
1100   Объявляет — const auto& Transitions = Pair.Value;
1101   Если (Transitions.Num())
1103     Вызывает LogHeader()
1104     Вызывает UE_LOGF(LogRDG, Display, "\tRDG(%p) RHI(%p) %ls:", Texture, Texture->GetRHIUnchecked(), Texture->Name)
1107   Объявляет — const FRDGTextureSubresourceLayout SubresourceLayout = Texture->GetSubresourceLayout();
1109   Перебор — for (const FRDGTransitionInfo& Transition : Transitions)
1111     Вызывает UE_LOGF(LogRDG, Display, "\t\tMip(%d), Array(%d), Slice(%d): [%ls, %ls] -> [%ls, %ls]", Transition.Texture.MipIndex, Transition.Texture.ArraySlice, Transition.Texture.PlaneSlice, *GetRHIAccessName((ERHIAccess)Transition.AccessBefore), *GetRHIPipelineName(Batch.PipelinesToBegin), *GetRHIAccessName((ERHIAccess)Transition.AccessAfter), *GetRHIPipelineName(Batch.PipelinesToEnd))
1120 Перебор — for (const auto& Pair : ResourceMap->Buffers)
1122   Объявляет — FRDGBufferRef Buffer = Pair.Key;
1123   Объявляет — const FRDGTransitionInfo& Transition = Pair.Value;
1125   Если (!IsDebugAllowedForResource(Buffer->Name))
1127     Переходит к следующей итерации — continue;
1130   Вызывает LogHeader()
1132   Вызывает UE_LOGF(LogRDG, Display, "\tRDG(%p) RHI(%p) %ls: [%ls, %ls] -> [%ls, %ls]", Buffer, Buffer->GetRHIUnchecked(), Buffer->Name, *GetRHIAccessName((ERHIAccess)Transition.AccessBefore), *GetRHIPipelineName(Batch.PipelinesToBegin), *GetRHIAccessName((ERHIAccess)Transition.AccessAfter), *GetRHIPipelineName(Batch.PipelinesToEnd))
```

<a id="sym-1520884"></a>

## FRDGBarrierValidation::ValidateBarrierBatchBegin::__anon574205c80e02

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 1068 · function

```
FRDGBarrierValidation::ValidateBarrierBatchBegin::__anon574205c80e02()
```

Лямбда AST · строки 1068–1074

```
1067 Захват лямбды — [&]
1069 Если (!bFoundFirst)
1071   Записывает в bFoundFirst значение true
1072   Вызывает UE_LOGF(LogRDG, Display, "[%ls(Index: %d, Pipeline: %ls): Batch: (%p) %ls] (Begin):", Pass->GetName(), Pass->GetHandle().GetIndex(), *GetRHIPipelineName(Pass->GetPipeline()), &Batch, Batch.DebugName)
```

<a id="sym-1520885"></a>

## FRDGBarrierValidation::ValidateBarrierBatchEnd

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 1143 · function

```
void FRDGBarrierValidation::ValidateBarrierBatchEnd(const FRDGPass * Pass,const FRDGBarrierBatchEnd & Batch)
```

AST · строки 1143–1206

```
1145 Если (!GRDGTransitionLog || !IsDebugAllowedForGraph(GraphName) || !IsDebugAllowedForPass(Pass->GetName()))
1147   Завершает вызов без значения
1150 Объявляет — const bool bAllowedForPass = IsDebugAllowedForGraph(GraphName) && IsDebugAllowedForPass(Pass->GetName());
1152 Объявляет — bool bFoundFirst = false;
1154 Объявляет — const FRDGBarrierBatchEndId Id = Batch.GetId();
1156 Перебор — for (const FRDGBarrierBatchBegin* Dependent : Batch.Dependencies)
1158   Если (!Batch.IsPairedWith(*Dependent))
1160     Переходит к следующей итерации — continue;
1163   Объявляет — const FResourceMap& ResourceMap = BatchMap.FindChecked(Dependent);
1165   Объявляет — TArray<FRDGTextureRef> Textures;
1166   Если (ResourceMap.Textures.Num())
1168     Вызывает ResourceMap.Textures.GetKeys(Textures)
1171   Объявляет — TArray<FRDGBufferRef> Buffers;
1172   Если (ResourceMap.Buffers.Num())
1174     Вызывает ResourceMap.Buffers.GetKeys(Buffers)
1177   Объявляет — const auto LogHeader = [&]() { if (!bFoundFirst) { bFoundFirst = true; UE_LOGF(LogRDG, Display, "[%ls(Index: %d, Pipeline: %ls) Batch: (%p) %ls] (End):", Pass->GetName(), Pass->GetHandle().GetIndex(), *GetRHIPipelineName(Pass->GetPipeline()), Dependent, Dependent->DebugName); } };
1186   Перебор — for (FRDGTextureRef Texture : Textures)
1188     Если (IsDebugAllowedForResource(Texture->Name))
1190       Вызывает LogHeader()
1191       Вызывает UE_LOGF(LogRDG, Display, "\tRDG(%p) RHI(%p) %ls - End:", Texture, Texture->GetRHIUnchecked(), Texture->Name)
1195   Перебор — for (FRDGBufferRef Buffer : Buffers)
1197     Если (IsDebugAllowedForResource(Buffer->Name))
1199       Вызывает LogHeader()
1200       Вызывает UE_LOGF(LogRDG, Display, "\tRDG(%p) RHI(%p) %ls - End", Buffer, Buffer->GetRHIUnchecked(), Buffer->Name)
1204   Записывает в bFoundFirst значение false
```

<a id="sym-1520886"></a>

## FRDGBarrierValidation::ValidateBarrierBatchEnd::__anon574205c80f02

Source/Runtime/RenderCore/Private/RenderGraphValidation.cpp, строка 1178 · function

```
FRDGBarrierValidation::ValidateBarrierBatchEnd::__anon574205c80f02()
```

Лямбда AST · строки 1178–1184

```
1177 Захват лямбды — [&]
1179 Если (!bFoundFirst)
1181   Записывает в bFoundFirst значение true
1182   Вызывает UE_LOGF(LogRDG, Display, "[%ls(Index: %d, Pipeline: %ls) Batch: (%p) %ls] (End):", Pass->GetName(), Pass->GetHandle().GetIndex(), *GetRHIPipelineName(Pass->GetPipeline()), Dependent, Dependent->DebugName)
```

<a id="sym-1520887"></a>

## FRenderResourceList::Get

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 24 · function

```
FRenderResourceList & FRenderResourceList::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static FRenderResourceList Instance;
27 Возвращает Instance
```

<a id="sym-1520888"></a>

## FRenderResourceList::Get

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 30 · function

```
FRenderResourceList & FRenderResourceList::Get(FRenderResource::EInitPhase InitPhase)
```

Границы Ctags · строки 30–39

```
32 Выбор ветви — switch (InitPhase)
34   Ветка FRenderResource::EInitPhase::Pre
35     Возвращает Get<FRenderResource::EInitPhase::Pre>()
36   Ветка default
37     Возвращает Get<FRenderResource::EInitPhase::Default>()
```

<a id="sym-1520889"></a>

## FRenderResourceList::Allocate

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 41 · function

```
int32 FRenderResourceList::Allocate(FRenderResource * Resource)
```

AST · строки 41–57

```
43 Вызывает Mutex.Lock()
44 Объявляет — int32 Index;
45 Если (FreeIndexList.IsEmpty())
47   Записывает в Index значение ResourceList.Num()
48   Вызывает ResourceList.Emplace(Resource)
50 Иначе
52   Записывает в Index значение FreeIndexList.Pop(EAllowShrinking::No)
53   Записывает в ResourceList[Index] значение Resource
55 Вызывает Mutex.Unlock()
56 Возвращает Index
```

<a id="sym-1520890"></a>

## FRenderResourceList::Deallocate

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 59 · function

```
void FRenderResourceList::Deallocate(int32 Index)
```

AST · строки 59–65

```
61 Вызывает Mutex.Lock()
62 Вызывает FreeIndexList.Emplace(Index)
63 Записывает в ResourceList[Index] значение nullptr
64 Вызывает Mutex.Unlock()
```

<a id="sym-1520891"></a>

## FRenderResourceList::Clear

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 67 · function

```
void FRenderResourceList::Clear()
```

AST · строки 67–73

```
69 Вызывает Mutex.Lock()
70 Вызывает FreeIndexList.Empty()
71 Вызывает ResourceList.Empty()
72 Вызывает Mutex.Unlock()
```

<a id="sym-1520892"></a>

## FRenderResourceList::ForEach

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 76 · function

```
void FRenderResourceList::ForEach(const FunctionType & Function)
```

AST · строки 76–89

```
78 Вызывает Mutex.Lock()
79 Цикл — for (int32 Index = 0; Index < ResourceList.Num(); ++Index)
81   Объявляет — FRenderResource* Resource = ResourceList[Index];
82   Если (Resource)
84     Вызывает check(Resource->GetListIndex() == Index)
85     Вызывает Function(Resource)
88 Вызывает Mutex.Unlock()
```

<a id="sym-1520893"></a>

## FRenderResourceList::ForEachReverse

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 92 · function

```
void FRenderResourceList::ForEachReverse(const FunctionType & Function)
```

AST · строки 92–105

```
94 Вызывает Mutex.Lock()
95 Цикл — for (int32 Index = ResourceList.Num() - 1; Index >= 0; --Index)
97   Объявляет — FRenderResource* Resource = ResourceList[Index];
98   Если (Resource)
100     Вызывает check(Resource->GetListIndex() == Index)
101     Вызывает Function(Resource)
104 Вызывает Mutex.Unlock()
```

<a id="sym-1520894"></a>

## FRenderResource::ReleaseRHIForAllResources

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 113 · function

```
void FRenderResource::ReleaseRHIForAllResources()
```

AST · строки 113–118

```
115 Объявляет — const auto Lambda = [](FRenderResource* Resource) { check(Resource->IsInitialized()); Resource->ReleaseRHI(); };
116 Вызывает FRenderResourceList::Get<FRenderResource::EInitPhase::Default>().ForEachReverse(Lambda)
117 Вызывает FRenderResourceList::Get<FRenderResource::EInitPhase::Pre>().ForEachReverse(Lambda)
```

<a id="sym-1520895"></a>

## FRenderResource::ReleaseRHIForAllResources::__anon3fbcd4d30102

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 115 · function

```
FRenderResource::ReleaseRHIForAllResources::__anon3fbcd4d30102(FRenderResource* Resource)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Вызывает check(Resource->IsInitialized())
115 Вызывает Resource->ReleaseRHI()
```

<a id="sym-1520896"></a>

## FRenderResource::InitPreRHIResources

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 121 · function

```
void FRenderResource::InitPreRHIResources()
```

AST · строки 121–140

```
123 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
124 Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::All())
126 Вызывает RHICmdList.InitializeImmediateContexts()
128 Объявляет — FRenderResourceList& PreResourceList = FRenderResourceList::Get<FRenderResource::EInitPhase::Pre>();
129 Объявляет — FRenderResourceList& DefaultResourceList = FRenderResourceList::Get<FRenderResource::EInitPhase::Default>();
132 Объявляет — const auto Lambda = [&](FRenderResource* Resource) { Resource->InitRHI(RHICmdList); };
133 Вызывает PreResourceList.ForEach(Lambda)
134 Вызывает DefaultResourceList.ForEach(Lambda)
136 Ветка препроцессора — #if !PLATFORM_NEEDS_RHIRESOURCELIST
137   Вызывает PreResourceList.Clear()
138   Вызывает DefaultResourceList.Clear()
```

<a id="sym-1520897"></a>

## FRenderResource::InitPreRHIResources::__anon3fbcd4d30202

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 132 · function

```
FRenderResource::InitPreRHIResources::__anon3fbcd4d30202(FRenderResource* Resource)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [&]
132 Вызывает Resource->InitRHI(RHICmdList)
```

<a id="sym-1520898"></a>

## FRenderResource::ChangeFeatureLevel

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 142 · function

```
void FRenderResource::ChangeFeatureLevel(ERHIFeatureLevel::Type NewFeatureLevel)
```

AST · строки 142–161

```
144 Вызывает ENQUEUE_RENDER_COMMAND(FRenderResourceChangeFeatureLevel)( [NewFeatureLevel](FRHICommandList& RHICmdList) { const auto Lambda = [NewFeatureLevel, &RHICmdList](FRenderResource* Resource) { // Only resources configured for a specific feature level need to be updated if (Resource->HasValidFeatureLevel() && (Resource->FeatureLevel != NewFeatureLevel)) { Resource->ReleaseRHI(); Resource->FeatureLevel = NewFeatureLevel; Resource->InitRHI(RHICmdList); } }; FRenderResourceList::Get<FRenderResource::EInitPhase::Pre>().ForEach(Lambda); FRenderResourceList::Get<FRenderResource::EInitPhase::Default>().ForEach(Lambda); })
```

<a id="sym-1520899"></a>

## FRenderResource::ChangeFeatureLevel::__anon3fbcd4d30302

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 146 · function

```
FRenderResource::ChangeFeatureLevel::__anon3fbcd4d30302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 146–160

```
145 Захват лямбды — [NewFeatureLevel]
147 Объявляет — const auto Lambda = [NewFeatureLevel, &RHICmdList](FRenderResource* Resource) { // Only resources configured for a specific feature level need to be updated if (Resource->HasValidFeatureLevel() && (Resource->FeatureLevel != NewFeatureLevel)) { Resource->ReleaseRHI(); Resource->FeatureLevel = NewFeatureLevel; Resource->InitRHI(RHICmdList); } };
158 Вызывает FRenderResourceList::Get<FRenderResource::EInitPhase::Pre>().ForEach(Lambda)
159 Вызывает FRenderResourceList::Get<FRenderResource::EInitPhase::Default>().ForEach(Lambda)
```

<a id="sym-1520900"></a>

## FRenderResource::ChangeFeatureLevel::__anon3fbcd4d30302::__anon3fbcd4d30402

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 148 · function

```
FRenderResource::ChangeFeatureLevel::__anon3fbcd4d30302::__anon3fbcd4d30402(FRenderResource* Resource)
```

Лямбда AST · строки 148–156

```
147 Захват лямбды — [NewFeatureLevel, &RHICmdList]
150 Если (Resource->HasValidFeatureLevel() && (Resource->FeatureLevel != NewFeatureLevel))
152   Вызывает Resource->ReleaseRHI()
153   Записывает в Resource->FeatureLevel значение NewFeatureLevel
154   Вызывает Resource->InitRHI(RHICmdList)
```

<a id="sym-1520901"></a>

## FRenderResource::SetScopeName

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 163 · function

```
FName FRenderResource::SetScopeName(FName Name)
```

AST · строки 163–168

```
165 Объявляет — FName Old = GRenderResourceScopeName;
166 Записывает в GRenderResourceScopeName значение Name
167 Возвращает Old
```

<a id="sym-1520902"></a>

## FRenderResource::GetImmediateCommandList

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 170 · function

```
FRHICommandListBase & FRenderResource::GetImmediateCommandList()
```

Возвращает результат FRHICommandListImmediate::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170–173

```
172 Возвращает FRHICommandListImmediate::Get()
```

<a id="sym-1520903"></a>

## FRenderResource::InitResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 175 · function

```
void FRenderResource::InitResource(FRHICommandListBase & RHICmdList)
```

AST · строки 175–201

```
177 Если (ListIndex == INDEX_NONE)
179   Объявляет — int32 LocalListIndex = INDEX_NONE;
181   Если (PLATFORM_NEEDS_RHIRESOURCELIST || !GIsRHIInitialized)
183     Вызывает LLM_SCOPE(ELLMTag::SceneRender)
184     Записывает в LocalListIndex значение FRenderResourceList::Get(InitPhase).Allocate(this)
186   Иначе
189     Записывает в LocalListIndex значение 0
192   Если (GIsRHIInitialized)
194     Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(InitRenderResource)
195     Вызывает InitRHI(RHICmdList)
198   Вызывает FPlatformMisc::MemoryBarrier()
199   Записывает в ListIndex значение LocalListIndex
```

<a id="sym-1520904"></a>

## FRenderResource::ReleaseResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 203 · function

```
void FRenderResource::ReleaseResource()
```

AST · строки 203–220

```
205 Если ( !GIsCriticalError )
207   Если (ListIndex != INDEX_NONE)
209     Если (GIsRHIInitialized)
211       Вызывает ReleaseRHI()
214     Ветка препроцессора — #if PLATFORM_NEEDS_RHIRESOURCELIST
215       Вызывает FRenderResourceList::Get(InitPhase).Deallocate(ListIndex)
217     Записывает в ListIndex значение INDEX_NONE
```

<a id="sym-1520905"></a>

## FRenderResource::UpdateRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 222 · function

```
void FRenderResource::UpdateRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 222–229

```
224 Если (IsInitialized() && GIsRHIInitialized)
226   Вызывает ReleaseRHI()
227   Вызывает InitRHI(RHICmdList)
```

<a id="sym-1520906"></a>

## FRenderResource::FRenderResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 230 · function

```
FRenderResource::FRenderResource()
```

AST · строки 230–234

```
231 Инициализирует — : ListIndex(INDEX_NONE) , FeatureLevel(ERHIFeatureLevel::Num)
233 Пустое тело функции.
```

<a id="sym-1520907"></a>

## FRenderResource::FRenderResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 236 · function

```
FRenderResource::FRenderResource(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 236–240

```
237 Инициализирует — : ListIndex(INDEX_NONE) , FeatureLevel(InFeatureLevel)
239 Пустое тело функции.
```

<a id="sym-1520908"></a>

## FRenderResource::FRenderResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 242 · prototype

```
FRenderResource::FRenderResource(const FRenderResource &)
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520909"></a>

## FRenderResource::FRenderResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 243 · prototype

```
FRenderResource::FRenderResource(FRenderResource &&)
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520910"></a>

## FRenderResource::operator =

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 244 · prototype

```
FRenderResource & FRenderResource::operator =(const FRenderResource & Other)
```

Явное объявление · строки 244–244

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1520911"></a>

## FRenderResource::operator =

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 245 · prototype

```
FRenderResource & FRenderResource::operator =(FRenderResource && Other)
```

Явное объявление · строки 245–245

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1520912"></a>

## FRenderResource::~FRenderResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 247 · function

```
FRenderResource::~FRenderResource()
```

AST · строки 247–256

```
249 Вызывает checkf(ResourceState == ERenderResourceState::Default, TEXT(" Invalid Resource State: %s"), ResourceState == ERenderResourceState::BatchReleased ? TEXT("BatchReleased") : TEXT("Deleted"))
250 Записывает в ResourceState значение ERenderResourceState::Deleted
251 Если (IsInitialized() && !GIsCriticalError)
254   Вызывает UE_LOGF(LogRendererCore, Fatal, "A FRenderResource was deleted without being released first! [Resource=%ls, Owner=%ls, Scope=%ls]", *GetResourceName().ToString(), *GetOwnerName().ToString(), *GRenderResourceScopeName.ToString())
```

<a id="sym-1520913"></a>

## FRenderResource::ShouldFreeResourceObject

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 258 · function

```
bool FRenderResource::ShouldFreeResourceObject(void * ResourceObject,FResourceArrayInterface * ResourceArray)
```

AST · строки 258–261

```
260 Возвращает ResourceObject && (!ResourceArray || !ResourceArray->GetResourceDataSize())
```

<a id="sym-1520914"></a>

## FRenderResource::CreateRHIBufferInternal

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 263 · function

```
FBufferRHIRef FRenderResource::CreateRHIBufferInternal(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,const FName & InOwnerName,uint32 ResourceCount,EBufferUsageFlags InBufferUsageFlags,FResourceArrayInterface * ResourceArray,bool bWithoutNativeResource)
```

AST · строки 263–288

```
272 Объявляет — const uint32 SizeInBytes = ResourceArray ? ResourceArray->GetResourceDataSize() : 0;
274 Объявляет — FRHIBufferCreateDesc CreateDesc = bWithoutNativeResource ? FRHIBufferCreateDesc::CreateNull(InDebugName) : (FRHIBufferCreateDesc::CreateVertex(InDebugName, SizeInBytes).AddUsage(InBufferUsageFlags));
278 Вызывает CreateDesc.SetClassName(FName(InDebugName)) .SetOwnerName(InOwnerName) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask)
282 Если (ResourceArray)
284   Вызывает CreateDesc.SetInitActionResourceArray(ResourceArray)
287 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1520915"></a>

## BeginInitResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 290 · function

```
void BeginInitResource(FRenderResource * Resource,FRenderCommandPipe * RenderCommandPipe)
```

AST · строки 290–297

```
292 Вызывает ENQUEUE_RENDER_COMMAND(InitCommand)(RenderCommandPipe, [Resource](FRHICommandListBase& RHICmdList) { Resource->InitResource(RHICmdList); })
```

<a id="sym-1520916"></a>

## BeginInitResource::__anon3fbcd4d30502

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 294 · function

```
BeginInitResource::__anon3fbcd4d30502(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [Resource]
295 Вызывает Resource->InitResource(RHICmdList)
```

<a id="sym-1520917"></a>

## BeginUpdateResourceRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 299 · function

```
void BeginUpdateResourceRHI(FRenderResource * Resource,FRenderCommandPipe * RenderCommandPipe)
```

AST · строки 299–306

```
301 Вызывает ENQUEUE_RENDER_COMMAND(UpdateCommand)(RenderCommandPipe, [Resource](FRHICommandListBase& RHICmdList) { Resource->UpdateRHI(RHICmdList); })
```

<a id="sym-1520918"></a>

## BeginUpdateResourceRHI::__anon3fbcd4d30602

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 303 · function

```
BeginUpdateResourceRHI::__anon3fbcd4d30602(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [Resource]
304 Вызывает Resource->UpdateRHI(RHICmdList)
```

<a id="sym-1520919"></a>

## FBatchedReleaseResources::Flush

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 316 · function

```
void FBatchedReleaseResources::Flush()
```

AST · строки 316–331

```
318 Если (Resources.Num())
320   Вызывает ENQUEUE_RENDER_COMMAND(BatchReleaseCommand)( [BatchedReleaseResources = MoveTemp(Resources)](FRHICommandList& RHICmdList) { for (FRenderResource* Resource : BatchedReleaseResources) { check(Resource->ResourceState == ERenderResourceState::BatchReleased); Resource->ReleaseResource(); Resource->ResourceState = ERenderResourceState::Default; } })
```

<a id="sym-1520920"></a>

## FBatchedReleaseResources::Flush::__anon3fbcd4d30802

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 322 · function

```
FBatchedReleaseResources::Flush::__anon3fbcd4d30802(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 322–329

```
321 Захват лямбды — [BatchedReleaseResources = MoveTemp(Resources)]
323 Перебор — for (FRenderResource* Resource : BatchedReleaseResources)
325   Вызывает check(Resource->ResourceState == ERenderResourceState::BatchReleased)
326   Вызывает Resource->ReleaseResource()
327   Записывает в Resource->ResourceState значение ERenderResourceState::Default
```

<a id="sym-1520921"></a>

## FBatchedReleaseResources::Add

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 333 · function

```
void FBatchedReleaseResources::Add(FRenderResource * Resource)
```

AST · строки 333–343

```
335 Если (Resources.Num() >= NumPerBatch)
337   Вызывает Flush()
339 Вызывает check(Resources.Num() < NumPerBatch)
340 Вызывает check(Resource->ResourceState == ERenderResourceState::Default)
341 Записывает в Resource->ResourceState значение ERenderResourceState::BatchReleased
342 Вызывает Resources.Push(Resource)
```

<a id="sym-1520922"></a>

## FBatchedReleaseResources::IsEmpty

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 345 · function

```
bool FBatchedReleaseResources::IsEmpty()
```

AST · строки 345–348

```
347 Возвращает Resources.Num() == 0
```

<a id="sym-1520923"></a>

## StartBatchedRelease

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 354 · function

```
void StartBatchedRelease()
```

AST · строки 354–358

```
356 Вызывает check(IsInGameThread() && !GBatchedReleaseIsActive && GBatchedRelease.IsEmpty())
357 Записывает в GBatchedReleaseIsActive значение true
```

<a id="sym-1520924"></a>

## EndBatchedRelease

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 359 · function

```
void EndBatchedRelease()
```

AST · строки 359–364

```
361 Вызывает check(IsInGameThread() && GBatchedReleaseIsActive)
362 Вызывает GBatchedRelease.Flush()
363 Записывает в GBatchedReleaseIsActive значение false
```

<a id="sym-1520925"></a>

## BeginReleaseResource

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 366 · function

```
void BeginReleaseResource(FRenderResource * Resource,FRenderCommandPipe * RenderCommandPipe)
```

AST · строки 366–378

```
368 Если (GBatchedReleaseIsActive && IsInGameThread())
370   Вызывает GBatchedRelease.Add(Resource)
371   Завершает вызов без значения
373 Вызывает ENQUEUE_RENDER_COMMAND(ReleaseCommand)(RenderCommandPipe, [Resource] { Resource->ReleaseResource(); })
```

<a id="sym-1520926"></a>

## BeginReleaseResource::__anon3fbcd4d30902

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 375 · function

```
BeginReleaseResource::__anon3fbcd4d30902
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [Resource]
376 Вызывает Resource->ReleaseResource()
```

<a id="sym-1520927"></a>

## ReleaseResourceAndFlush

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 380 · function

```
void ReleaseResourceAndFlush(FRenderResource * Resource)
```

AST · строки 380–390

```
383 Вызывает ENQUEUE_RENDER_COMMAND(ReleaseCommand)( [Resource](FRHICommandList& RHICmdList) { Resource->ReleaseResource(); })
389 Вызывает FlushRenderingCommands()
```

<a id="sym-1520928"></a>

## ReleaseResourceAndFlush::__anon3fbcd4d30a02

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 385 · function

```
ReleaseResourceAndFlush::__anon3fbcd4d30a02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [Resource]
386 Вызывает Resource->ReleaseResource()
```

<a id="sym-1520929"></a>

## FTextureSamplerStateCache::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 400 · function

```
void FTextureSamplerStateCache::ReleaseRHI()
```

AST · строки 400–407

```
402 Перебор — for (auto Pair : Samplers)
404   Вызывает Pair.Value->Release()
406 Вызывает Samplers.Empty()
```

<a id="sym-1520930"></a>

## FTexture::FTexture

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 415 · prototype

```
FTexture::FTexture()
```

Явное объявление · строки 415–415

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520931"></a>

## FTexture::~FTexture

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 416 · prototype

```
FTexture::~FTexture()
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520932"></a>

## FTexture::FTexture

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 417 · prototype

```
FTexture::FTexture(const FTexture &)
```

Явное объявление · строки 417–417

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520933"></a>

## FTexture::FTexture

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 418 · prototype

```
FTexture::FTexture(FTexture &&)
```

Явное объявление · строки 418–418

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520934"></a>

## FTexture::operator =

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 419 · prototype

```
FTexture & FTexture::operator =(const FTexture & Other)
```

Явное объявление · строки 419–419

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1520935"></a>

## FTexture::operator =

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 420 · prototype

```
FTexture & FTexture::operator =(FTexture && Other)
```

Явное объявление · строки 420–420

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1520936"></a>

## FTexture::GetSizeX

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 422 · function

```
uint32 FTexture::GetSizeX() const
```

AST · строки 422–425

```
424 Возвращает 0
```

<a id="sym-1520937"></a>

## FTexture::GetSizeY

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 427 · function

```
uint32 FTexture::GetSizeY() const
```

AST · строки 427–430

```
429 Возвращает 0
```

<a id="sym-1520938"></a>

## FTexture::GetSizeZ

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 432 · function

```
uint32 FTexture::GetSizeZ() const
```

AST · строки 432–435

```
434 Возвращает 0
```

<a id="sym-1520939"></a>

## FTexture::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 437 · function

```
void FTexture::ReleaseRHI()
```

AST · строки 437–442

```
439 Вызывает TextureRHI.SafeRelease()
440 Вызывает SamplerStateRHI.SafeRelease()
441 Вызывает DeferredPassSamplerStateRHI.SafeRelease()
```

<a id="sym-1520940"></a>

## FTexture::GetFriendlyName

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 444 · function

```
FString FTexture::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает TEXT("FTexture")
```

<a id="sym-1520941"></a>

## FTexture::GetOrCreateSamplerState

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 449 · function

```
FRHISamplerState * FTexture::GetOrCreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 449–467

```
453 Вызывает check(IsInRenderingThread())
455 Объявляет — FRHISamplerState** Found = GTextureSamplerStateCache.Samplers.Find(Initializer);
456 Если (Found)
458   Возвращает *Found
461 Объявляет — FSamplerStateRHIRef NewState = RHICreateSamplerState(Initializer);
464 Вызывает NewState->AddRef()
465 Вызывает GTextureSamplerStateCache.Samplers.Add(Initializer, NewState)
466 Возвращает NewState
```

<a id="sym-1520942"></a>

## FTextureWithSRV::FTextureWithSRV

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 472 · prototype

```
FTextureWithSRV::FTextureWithSRV()
```

Явное объявление · строки 472–472

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520943"></a>

## FTextureWithSRV::~FTextureWithSRV

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 473 · prototype

```
FTextureWithSRV::~FTextureWithSRV()
```

Явное объявление · строки 473–473

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520944"></a>

## FTextureWithSRV::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 475 · function

```
void FTextureWithSRV::ReleaseRHI()
```

AST · строки 475–479

```
477 Вызывает ShaderResourceViewRHI.SafeRelease()
478 Вызывает FTexture::ReleaseRHI()
```

<a id="sym-1520945"></a>

## FTextureReference::FTextureReference

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 484 · function

```
FTextureReference::FTextureReference()
```

AST · строки 484–487

```
485 Инициализирует — : TextureReferenceRHI(NULL)
486 Пустое тело функции.
```

<a id="sym-1520946"></a>

## FTextureReference::~FTextureReference

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 489 · function

```
FTextureReference::~FTextureReference()
```

AST · строки 489–491

```
490 Пустое тело функции.
```

<a id="sym-1520947"></a>

## FTextureReference::BeginInit_GameThread

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 493 · function

```
void FTextureReference::BeginInit_GameThread()
```

AST · строки 493–497

```
495 Записывает в bInitialized_GameThread значение true
496 Вызывает BeginInitResource(this)
```

<a id="sym-1520948"></a>

## FTextureReference::BeginRelease_GameThread

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 499 · function

```
void FTextureReference::BeginRelease_GameThread()
```

AST · строки 499–503

```
501 Вызывает BeginReleaseResource(this)
502 Записывает в bInitialized_GameThread значение false
```

<a id="sym-1520949"></a>

## FTextureReference::GetLastRenderTime

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 505 · function

```
double FTextureReference::GetLastRenderTime() const
```

AST · строки 505–513

```
507 Если (bInitialized_GameThread && TextureReferenceRHI)
509   Возвращает TextureReferenceRHI->GetLastRenderTime()
512 Возвращает FRHITexture::EmptyLastRenderTime
```

<a id="sym-1520950"></a>

## FTextureReference::InvalidateLastRenderTime

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 515 · function

```
void FTextureReference::InvalidateLastRenderTime()
```

AST · строки 515–521

```
517 Если (bInitialized_GameThread && TextureReferenceRHI)
519   Вызывает TextureReferenceRHI->SetLastRenderTime(-FLT_MAX)
```

<a id="sym-1520951"></a>

## FTextureReference::InitRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 523 · function

```
void FTextureReference::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 523–527

```
525 Вызывает SCOPED_LOADTIMER(FTextureReference_InitRHI)
526 Записывает в TextureReferenceRHI значение RHICmdList.CreateTextureReference()
```

<a id="sym-1520952"></a>

## FTextureReference::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 535 · function

```
void FTextureReference::ReleaseRHI()
```

Передаёт управление TextureReferenceRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 535–538

```
537 Вызывает TextureReferenceRHI.SafeRelease()
```

<a id="sym-1520953"></a>

## FTextureReference::GetFriendlyName

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 540 · function

```
FString FTextureReference::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FTextureReference". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает TEXT("FTextureReference")
```

<a id="sym-1520954"></a>

## FVertexBuffer::FVertexBuffer

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 548 · prototype

```
FVertexBuffer::FVertexBuffer()
```

Явное объявление · строки 548–548

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520955"></a>

## FVertexBuffer::FVertexBuffer

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 549 · prototype

```
FVertexBuffer::FVertexBuffer(const FVertexBuffer &)
```

Явное объявление · строки 549–549

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520956"></a>

## FVertexBuffer::operator =

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 550 · prototype

```
FVertexBuffer & FVertexBuffer::operator =(const FVertexBuffer & Other)
```

Явное объявление · строки 550–550

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1520957"></a>

## FVertexBuffer::~FVertexBuffer

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 551 · prototype

```
FVertexBuffer::~FVertexBuffer()
```

Явное объявление · строки 551–551

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520958"></a>

## FVertexBuffer::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 553 · function

```
void FVertexBuffer::ReleaseRHI()
```

Передаёт управление VertexBufferRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 553–556

```
555 Вызывает VertexBufferRHI.SafeRelease()
```

<a id="sym-1520959"></a>

## FVertexBuffer::GetFriendlyName

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 558 · function

```
FString FVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FVertexBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает TEXT("FVertexBuffer")
```

<a id="sym-1520960"></a>

## FVertexBuffer::SetRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 563 · function

```
void FVertexBuffer::SetRHI(const FBufferRHIRef & BufferRHI)
```

Выполняет присваивание VertexBufferRHI из BufferRHI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 563–566

```
565 Записывает в VertexBufferRHI значение BufferRHI
```

<a id="sym-1520961"></a>

## FVertexBufferWithSRV::FVertexBufferWithSRV

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 571 · prototype

```
FVertexBufferWithSRV::FVertexBufferWithSRV()
```

Явное объявление · строки 571–571

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520962"></a>

## FVertexBufferWithSRV::~FVertexBufferWithSRV

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 572 · prototype

```
FVertexBufferWithSRV::~FVertexBufferWithSRV()
```

Явное объявление · строки 572–572

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520963"></a>

## FVertexBufferWithSRV::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 574 · function

```
void FVertexBufferWithSRV::ReleaseRHI()
```

AST · строки 574–579

```
576 Вызывает ShaderResourceViewRHI.SafeRelease()
577 Вызывает UnorderedAccessViewRHI.SafeRelease()
578 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1520964"></a>

## FIndexBuffer::FIndexBuffer

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 584 · prototype

```
FIndexBuffer::FIndexBuffer()
```

Явное объявление · строки 584–584

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520965"></a>

## FIndexBuffer::FIndexBuffer

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 585 · prototype

```
FIndexBuffer::FIndexBuffer(const FIndexBuffer &)
```

Явное объявление · строки 585–585

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520966"></a>

## FIndexBuffer::operator =

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 586 · prototype

```
FIndexBuffer & FIndexBuffer::operator =(const FIndexBuffer & Other)
```

Явное объявление · строки 586–586

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1520967"></a>

## FIndexBuffer::~FIndexBuffer

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 587 · prototype

```
FIndexBuffer::~FIndexBuffer()
```

Явное объявление · строки 587–587

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520968"></a>

## FIndexBuffer::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 589 · function

```
void FIndexBuffer::ReleaseRHI()
```

Передаёт управление IndexBufferRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 589–592

```
591 Вызывает IndexBufferRHI.SafeRelease()
```

<a id="sym-1520969"></a>

## FIndexBuffer::GetFriendlyName

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 594 · function

```
FString FIndexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FIndexBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает TEXT("FIndexBuffer")
```

<a id="sym-1520970"></a>

## FIndexBuffer::SetRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 599 · function

```
void FIndexBuffer::SetRHI(const FBufferRHIRef & BufferRHI)
```

Выполняет присваивание IndexBufferRHI из BufferRHI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 599–602

```
601 Записывает в IndexBufferRHI значение BufferRHI
```

<a id="sym-1520971"></a>

## FBufferWithRDG::FBufferWithRDG

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 606 · prototype

```
FBufferWithRDG::FBufferWithRDG()
```

Явное объявление · строки 606–606

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520972"></a>

## FBufferWithRDG::FBufferWithRDG

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 607 · prototype

```
FBufferWithRDG::FBufferWithRDG(const FBufferWithRDG & Other)
```

Явное объявление · строки 607–607

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520973"></a>

## FBufferWithRDG::operator =

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 608 · prototype

```
FBufferWithRDG & FBufferWithRDG::operator =(const FBufferWithRDG & Other)
```

Явное объявление · строки 608–608

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1520974"></a>

## FBufferWithRDG::~FBufferWithRDG

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 609 · prototype

```
FBufferWithRDG::~FBufferWithRDG()
```

Явное объявление · строки 609–609

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1520975"></a>

## FBufferWithRDG::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderResource.cpp, строка 611 · function

```
void FBufferWithRDG::ReleaseRHI()
```

AST · строки 611–615

```
613 Записывает в Buffer значение nullptr
614 Вызывает FRenderResource::ReleaseRHI()
```

<a id="sym-1520976"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRenderTargetPool,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1520977"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 22 · prototype

```
UE_TRACE_EVENT_BEGIN(Cpu,FRenderTargetPool_CreateTexture,NoSync)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-1520978"></a>

## LogRenderTargetCreationSizeAndFrequencies

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 49 · function

```
void LogRenderTargetCreationSizeAndFrequencies(const FRHITextureCreateInfo & Desc,const TCHAR * Name)
```

AST · строки 49–89

```
51 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_SERVER
52   Объявляет — static FString AccumulatedLogs;
53   Объявляет — static uint64 AccumulatedCreatedTargets = 0;
54   Объявляет — static uint64 AccumulatedCreatedTargetSizes = 0;
55   Объявляет — static uint64 TrackingCurrentFrame = 0;
57   Если (GRenderTargetPoolLogCreationSizes <= 0)
59     Вызывает AccumulatedLogs.Empty()
60     Записывает в AccumulatedCreatedTargets значение 0
61     Записывает в AccumulatedCreatedTargetSizes значение 0
62     Записывает в TrackingCurrentFrame значение 0
63     Завершает вызов без значения
68   Объявляет — const uint64 CurrentRTFrame = GFrameCounterRenderThread;
69   Если (TrackingCurrentFrame != CurrentRTFrame)
71     Если (AccumulatedCreatedTargets >= GRenderTargetPoolLogCreationSizesSpamInterval || AccumulatedCreatedTargetSizes >= GRenderTargetPoolLogCreationSizesSizeInterval)
74       Вызывает UE_LOGF(LogRenderTargetPool, Warning, "FRenderTargetPool::CreateRenderTarget(s) since last frame:\n%ls", *AccumulatedLogs)
77     Вызывает AccumulatedLogs.Empty()
78     Записывает в AccumulatedCreatedTargets значение 0
79     Записывает в AccumulatedCreatedTargetSizes значение 0
80     Записывает в TrackingCurrentFrame значение CurrentRTFrame
83   Объявляет — const uint64 CreationSize = RHICalcTexturePlatformSize(Desc).Size;
84   Обновляет AccumulatedCreatedTargets операцией += с 1
85   Обновляет AccumulatedCreatedTargetSizes операцией += с CreationSize
86   Обновляет AccumulatedLogs операцией += с FString::Printf( TEXT("\tRenderTargetCreation { \"%s\", Size(%.2f KB) }\n"), Name, CreationSize / 1024.0)
```

<a id="sym-1520979"></a>

## CreateRenderTarget

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 93 · function

```
TRefCountPtr<IPooledRenderTarget> CreateRenderTarget(FRHITexture * Texture,const TCHAR * Name)
```

AST · строки 93–107

```
95 Вызывает check(Texture)
97 Объявляет — FSceneRenderTargetItem Item;
98 Записывает в Item.TargetableTexture значение Texture
99 Записывает в Item.ShaderResourceTexture значение Texture
101 Объявляет — FPooledRenderTargetDesc Desc = Translate(Texture->GetDesc());
102 Записывает в Desc.DebugName значение Name
104 Объявляет — TRefCountPtr<IPooledRenderTarget> PooledRenderTarget;
105 Вызывает GRenderTargetPool.CreateUntrackedElement(Desc, PooledRenderTarget, Item)
106 Возвращает MoveTemp(PooledRenderTarget)
```

<a id="sym-1520980"></a>

## CacheRenderTarget

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 109 · function

```
bool CacheRenderTarget(FRHITexture * Texture,const TCHAR * Name,TRefCountPtr<IPooledRenderTarget> & OutPooledRenderTarget)
```

AST · строки 109–117

```
111 Если (!OutPooledRenderTarget || OutPooledRenderTarget->GetRHI() != Texture)
113   Записывает в OutPooledRenderTarget значение CreateRenderTarget(Texture, Name)
114   Возвращает true
116 Возвращает false
```

<a id="sym-1520981"></a>

## DumpRenderTargetPoolMemory

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 119 · function

```
void DumpRenderTargetPoolMemory(FOutputDevice & OutputDevice)
```

Передаёт управление GRenderTargetPool.DumpMemoryUsage с аргументами OutputDevice. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает GRenderTargetPool.DumpMemoryUsage(OutputDevice)
```

<a id="sym-1520982"></a>

## ComputeSizeInKB

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 130 · function

```
uint32 ComputeSizeInKB(FPooledRenderTarget & Element)
```

AST · строки 130–133

```
132 Возвращает (Element.ComputeMemorySize() + 1023) / 1024
```

<a id="sym-1520983"></a>

## FRenderTargetPool::CreateRenderTarget

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 135 · function

```
FPooledRenderTarget * FRenderTargetPool::CreateRenderTarget(FRHICommandListBase & RHICmdList,const FRHITextureCreateInfo & Desc,uint32 DescHash,const TCHAR * Name)
```

AST · строки 135–183

```
137 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
138   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, FRenderTargetPool_CreateTexture, CpuChannel) << FRenderTargetPool_CreateTexture.Name(Name) << FRenderTargetPool_CreateTexture.Width(Desc.Extent.X) << FRenderTargetPool_CreateTexture.Height(Desc.Extent.Y)
144 Вызывает LogRenderTargetCreationSizeAndFrequencies(Desc, Name)
146 Объявляет — FRHITextureCreateDesc CreateDesc(Desc, ERHIAccess::SRVMask, Name);
147 Объявляет — const static FLazyName ClassName(TEXT("FPooledRenderTarget"));
148 Вызывает CreateDesc.SetClassName(ClassName)
150 Объявляет — FPooledRenderTarget* Result = new FPooledRenderTarget( RHICmdList.CreateTexture(CreateDesc), Translate(CreateDesc), this);
155 Вызывает PooledRenderTargets.Add(Result)
156 Вызывает PooledRenderTargetHashes.Add(DescHash)
158 Если (EnumHasAnyFlags(Desc.Flags, TexCreate_UAV))
160   Если (GRHISupportsUAVFormatAliasing)
162     Объявляет — EPixelFormat AliasFormat = Desc.UAVFormat != PF_Unknown ? Desc.UAVFormat : Desc.Format;
166     Записывает в Result->RenderTargetItem.UAV значение RHICmdList.CreateUnorderedAccessView( Result->GetRHI(), FRHIViewDesc::CreateTextureUAV() .SetDimensionFromTexture(Result->GetRHI()) .SetFormat(AliasFormat))
172   Иначе
174     Вызывает checkf(Desc.UAVFormat == PF_Unknown || Desc.UAVFormat == Desc.Format, TEXT("UAV aliasing is not supported by the current RHI."))
175     Записывает в Result->RenderTargetItem.UAV значение RHICmdList.CreateUnorderedAccessView(Result->GetRHI(), FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(Result->GetRHI()))
179 Обновляет AllocationLevelInKB операцией += с ComputeSizeInKB(*Result)
180 Вызывает TRACE_COUNTER_ADD(RenderTargetPoolCount, 1)
181 Вызывает TRACE_COUNTER_SET(RenderTargetPoolSize, (int64)AllocationLevelInKB * 1024)
182 Возвращает Result
```

<a id="sym-1520984"></a>

## FRenderTargetPool::TryFindRenderTarget

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 186 · function

```
FPooledRenderTarget * FRenderTargetPool::TryFindRenderTarget(const FRHITextureCreateInfo & Desc,uint32 DescHash,T && Predicate) const
```

AST · строки 186–209

```
188 Цикл — for (uint32 Index = 0, Num = (uint32)PooledRenderTargets.Num(); Index < Num; ++Index)
190   Если (PooledRenderTargetHashes[Index] == DescHash)
192     Объявляет — FPooledRenderTarget* Element = PooledRenderTargets[Index];
194     Вызывает checkf(Element && Element->GetRHI(), TEXT("Hash was not cleared from the list."))
197     Если (Element->GetRHI()->GetDesc() != Desc)
199       Переходит к следующей итерации — continue;
202     Если (Element->IsFree() && Predicate(Element))
204       Возвращает Element
208 Возвращает nullptr
```

<a id="sym-1520985"></a>

## FRenderTargetPool::ScheduleAllocation

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 211 · function

```
FPooledRenderTarget * FRenderTargetPool::ScheduleAllocation(FRHICommandListBase & RHICmdList,FRHITextureCreateInfo Desc,const TCHAR * Name,const FRHITransientAllocationFences & Fences)
```

AST · строки 211–234

```
214 Вызывает EnumRemoveFlags(Desc.Flags, ETextureCreateFlags::FastVRAM | ETextureCreateFlags::FastVRAMPartialAlloc)
217 Обновляет Desc.Flags операцией |= с TexCreate_ShaderResource
219 Объявляет — const uint32 DescHash = GetTypeHash(Desc);
221 Объявляет — FPooledRenderTarget* Found = TryFindRenderTarget(Desc, DescHash, [&](FPooledRenderTarget* Element) { return Element->PooledTexture.Fences && !FRHITransientAllocationFences::Contains(*Element->PooledTexture.Fences, Fences); });
226 Если (!Found)
228   Записывает в Found значение CreateRenderTarget(RHICmdList, Desc, DescHash, Name)
231 Вызывает Found->PooledTexture.Fences.Reset()
232 Записывает в Found->UnusedForNFrames значение 0
233 Возвращает Found
```

<a id="sym-1520986"></a>

## FRenderTargetPool::ScheduleAllocation::__anonb8c1d22c0102

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 222 · function

```
FRenderTargetPool::ScheduleAllocation::__anonb8c1d22c0102(FPooledRenderTarget* Element)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [&]
223 Возвращает Element->PooledTexture.Fences && !FRHITransientAllocationFences::Contains(*Element->PooledTexture.Fences, Fences)
```

<a id="sym-1520987"></a>

## FRenderTargetPool::ScheduleDeallocation

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 236 · function

```
void FRenderTargetPool::ScheduleDeallocation(FPooledRenderTarget * RenderTarget,const FRHITransientAllocationFences & Fences)
```

Выполняет присваивание RenderTarget->PooledTexture.Fences из Fences. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–239

```
238 Записывает в RenderTarget->PooledTexture.Fences значение Fences
```

<a id="sym-1520988"></a>

## FRenderTargetPool::FinishSchedule

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 241 · function

```
void FRenderTargetPool::FinishSchedule(FRHICommandListBase & RHICmdList,FPooledRenderTarget * RenderTarget,const TCHAR * Name)
```

AST · строки 241–245

```
243 Вызывает RenderTarget->PooledTexture.Fences.Emplace()
244 Вызывает RenderTarget->SetDebugLabelName(RHICmdList, Name)
```

<a id="sym-1520989"></a>

## FRenderTargetPool::FindFreeElement

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 247 · function

```
TRefCountPtr<IPooledRenderTarget> FRenderTargetPool::FindFreeElement(FRHICommandListBase & RHICmdList,FRHITextureCreateInfo Desc,const TCHAR * Name)
```

AST · строки 247–270

```
250 Вызывает EnumRemoveFlags(Desc.Flags, ETextureCreateFlags::FastVRAM | ETextureCreateFlags::FastVRAMPartialAlloc)
253 Обновляет Desc.Flags операцией |= с TexCreate_ShaderResource
255 Объявляет — const uint32 DescHash = GetTypeHash(Desc);
257 Объявляет — UE::TScopeLock Lock(Mutex);
259 Объявляет — FPooledRenderTarget* Found = TryFindRenderTarget(Desc, DescHash);
261 Если (!Found)
263   Записывает в Found значение CreateRenderTarget(RHICmdList, Desc, DescHash, Name)
266 Вызывает Found->SetDebugLabelName(RHICmdList, Name)
267 Записывает в Found->UnusedForNFrames значение 0
269 Возвращает TRefCountPtr<IPooledRenderTarget>(MoveTemp(Found))
```

<a id="sym-1520990"></a>

## FRenderTargetPool::FindFreeElement

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 272 · function

```
bool FRenderTargetPool::FindFreeElement(FRHICommandListBase & RHICmdList,const FRHITextureCreateInfo & Desc,TRefCountPtr<IPooledRenderTarget> & Out,const TCHAR * Name)
```

AST · строки 272–323

```
274 Если (!Desc.IsValid())
277   Возвращает true
281 Вызывает check(Desc.NumMips > 0)
283 Объявляет — FPooledRenderTarget* Current = nullptr;
284 Объявляет — bool bFreeCurrent = false;
287 Если (Out)
289   Записывает в Current значение (FPooledRenderTarget*)Out.GetReference()
291   Если (Out->GetRHI() && Out->GetRHI()->GetDesc() == Desc)
294     Записывает в Current->Desc.DebugName значение Name
295     Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
296       Вызывает RHICmdList.BindDebugLabelName(Current->GetRHI(), Name)
298     Вызывает check(!Out->IsFree())
299     Возвращает true
301   Иначе
304     Записывает в Out значение 0
305     Записывает в bFreeCurrent значение Current->IsFree()
309 Объявляет — UE::TScopeLock Lock(Mutex);
311 Если (bFreeCurrent)
313   Обновляет AllocationLevelInKB операцией -= с ComputeSizeInKB(*Current)
314   Вызывает TRACE_COUNTER_SUBTRACT(RenderTargetPoolCount, 1)
315   Вызывает TRACE_COUNTER_SET(RenderTargetPoolSize, (int64)AllocationLevelInKB * 1024)
316   Объявляет — int32 Index = FindIndex(Current);
317   Вызывает check(Index >= 0)
318   Вызывает FreeElementAtIndex(Index)
321 Записывает в Out значение FindFreeElement(RHICmdList, Desc, Name)
322 Возвращает false
```

<a id="sym-1520991"></a>

## FRenderTargetPool::CreateUntrackedElement

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 325 · function

```
void FRenderTargetPool::CreateUntrackedElement(const FPooledRenderTargetDesc & Desc,TRefCountPtr<IPooledRenderTarget> & Out,const FSceneRenderTargetItem & Item)
```

AST · строки 325–330

```
327 Объявляет — FPooledRenderTarget* Result = new FPooledRenderTarget(Item.GetRHI(), Desc, nullptr);
328 Записывает в Result->RenderTargetItem значение Item
329 Записывает в Out значение Result
```

<a id="sym-1520992"></a>

## FRenderTargetPool::GetStats

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 332 · function

```
void FRenderTargetPool::GetStats(uint32 & OutWholeCount,uint32 & OutWholePoolInKB,uint32 & OutUsedInKB) const
```

AST · строки 332–358

```
334 Объявляет — UE::TScopeLock Lock(Mutex);
335 Записывает в OutWholeCount значение (uint32)PooledRenderTargets.Num()
336 Записывает в OutUsedInKB значение 0
337 Записывает в OutWholePoolInKB значение 0
339 Цикл — for (uint32 i = 0; i < (uint32)PooledRenderTargets.Num(); ++i)
341   Объявляет — FPooledRenderTarget* Element = PooledRenderTargets[i];
343   Если (Element)
345     Объявляет — uint32 SizeInKB = ComputeSizeInKB(*Element);
347     Обновляет OutWholePoolInKB операцией += с SizeInKB
349     Если (!Element->IsFree())
351       Обновляет OutUsedInKB операцией += с SizeInKB
357 Вызывает ensure(AllocationLevelInKB == OutWholePoolInKB)
```

<a id="sym-1520993"></a>

## FRenderTargetPool::TickPoolElements

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 360 · function

```
void FRenderTargetPool::TickPoolElements()
```

AST · строки 360–475

```
362 Объявляет — UE::TScopeLock Lock(Mutex);
364 Объявляет — uint32 DeferredAllocationLevelInKB = 0;
365 Перебор — for (FPooledRenderTarget* Element : DeferredDeleteArray)
367   Обновляет DeferredAllocationLevelInKB операцией += с ComputeSizeInKB(*Element)
370 Вызывает DeferredDeleteArray.Reset()
372 Объявляет — uint32 MinimumPoolSizeInKB;
374 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RenderTargetPoolMin"));
376 Записывает в MinimumPoolSizeInKB значение FMath::Max(CVar->GetValueOnRenderThread(), 0) * 1024
379 Вызывает CompactPool()
381 Объявляет — uint32 UnusedAllocationLevelInKB = 0;
382 Цикл — for (uint32 i = 0; i < (uint32)PooledRenderTargets.Num(); ++i)
384   Объявляет — FPooledRenderTarget* Element = PooledRenderTargets[i];
386   Если (Element)
388     Вызывает Element->OnFrameStart()
389     Если (Element->UnusedForNFrames > 2)
391       Обновляет UnusedAllocationLevelInKB операцией += с ComputeSizeInKB(*Element)
396 Объявляет — uint32 TotalFrameUsageInKb = AllocationLevelInKB + DeferredAllocationLevelInKB ;
398 Вызывает CSV_CUSTOM_STAT(RenderTargetPool, UnusedMB, UnusedAllocationLevelInKB / 1024.0f, ECsvCustomStatOp::Set)
399 Вызывает CSV_CUSTOM_STAT(RenderTargetPool, PeakUsedMB, (TotalFrameUsageInKb - UnusedAllocationLevelInKB) / 1024.f, ECsvCustomStatOp::Set)
402 Цикл с условием — while (AllocationLevelInKB > MinimumPoolSizeInKB)
405   Объявляет — int32 OldestElementIndex = -1;
408   Цикл — for (uint32 i = 0, Num = (uint32)PooledRenderTargets.Num(); i < Num; ++i)
410     Объявляет — FPooledRenderTarget* Element = PooledRenderTargets[i];
412     Если (Element && Element->UnusedForNFrames > 2)
414       Если (OldestElementIndex != -1)
416         Если (PooledRenderTargets[OldestElementIndex]->UnusedForNFrames < Element->UnusedForNFrames)
418           Записывает в OldestElementIndex значение i
421       Иначе
423         Записывает в OldestElementIndex значение i
428   Если (OldestElementIndex != -1)
430     Обновляет AllocationLevelInKB операцией -= с ComputeSizeInKB(*PooledRenderTargets[OldestElementIndex])
431     Вызывает TRACE_COUNTER_SUBTRACT(RenderTargetPoolCount, 1)
432     Вызывает TRACE_COUNTER_SET(RenderTargetPoolSize, (int64)AllocationLevelInKB * 1024)
436     Вызывает FreeElementAtIndex(OldestElementIndex)
438   Иначе
446     Если (!bCurrentlyOverBudget)
448       Вызывает UE_CLOGF(IsRunningClientOnly() && MinimumPoolSizeInKB != 0, LogRenderTargetPool, Warning, "r.RenderTargetPoolMin exceeded %d/%d MB (ok in editor, bad on fixed memory platform)", (AllocationLevelInKB + 1023) / 1024, MinimumPoolSizeInKB / 1024)
449       Записывает в bCurrentlyOverBudget значение true
452     Выходит из ближайшего цикла или switch — break;
456 Если (AllocationLevelInKB <= MinimumPoolSizeInKB)
458   Если (bCurrentlyOverBudget)
460     Вызывает UE_CLOGF(MinimumPoolSizeInKB != 0, LogRenderTargetPool, Display, "r.RenderTargetPoolMin resolved %d/%d MB", (AllocationLevelInKB + 1023) / 1024, MinimumPoolSizeInKB / 1024)
461     Записывает в bCurrentlyOverBudget значение false
465 Ветка препроцессора — #if STATS
466   Объявляет — uint32 Count, SizeKB, UsedKB;
467   Вызывает GetStats(Count, SizeKB, UsedKB)
468   Вызывает CSV_CUSTOM_STAT_GLOBAL(RenderTargetPoolSize, float(SizeKB) / 1024.0f, ECsvCustomStatOp::Set)
469   Вызывает CSV_CUSTOM_STAT_GLOBAL(RenderTargetPoolUsed, float(UsedKB) / 1024.0f, ECsvCustomStatOp::Set)
470   Вызывает CSV_CUSTOM_STAT_GLOBAL(RenderTargetPoolCount, int32(Count), ECsvCustomStatOp::Set)
471   Вызывает SET_MEMORY_STAT(STAT_RenderTargetPoolSize, int64(SizeKB) * 1024ll)
472   Вызывает SET_MEMORY_STAT(STAT_RenderTargetPoolUsed, int64(UsedKB) * 1024ll)
473   Вызывает SET_DWORD_STAT(STAT_RenderTargetPoolCount, Count)
```

<a id="sym-1520994"></a>

## FRenderTargetPool::FindIndex

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 477 · function

```
int32 FRenderTargetPool::FindIndex(IPooledRenderTarget * In) const
```

AST · строки 477–496

```
479 Объявляет — UE::TScopeLock Lock(Mutex);
481 Если (In)
483   Цикл — for (uint32 i = 0, Num = (uint32)PooledRenderTargets.Num(); i < Num; ++i)
485     Объявляет — const FPooledRenderTarget* Element = PooledRenderTargets[i];
487     Если (Element == In)
489       Возвращает i
495 Возвращает -1
```

<a id="sym-1520995"></a>

## FRenderTargetPool::FreeElementAtIndex

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 498 · function

```
void FRenderTargetPool::FreeElementAtIndex(int32 Index)
```

AST · строки 498–503

```
501 Записывает в PooledRenderTargets[Index] значение 0
502 Записывает в PooledRenderTargetHashes[Index] значение 0
```

<a id="sym-1520996"></a>

## FRenderTargetPool::FreeUnusedResource

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 505 · function

```
void FRenderTargetPool::FreeUnusedResource(TRefCountPtr<IPooledRenderTarget> & In)
```

AST · строки 505–530

```
507 Объявляет — UE::TScopeLock Lock(Mutex);
509 Объявляет — int32 Index = FindIndex(In);
511 Если (Index != -1)
513   Объявляет — FPooledRenderTarget* Element = PooledRenderTargets[Index];
516   Вызывает ensure(Element->GetRefCount() >= 2)
517   Записывает в In значение nullptr
519   Если (Element->IsFree())
521     Обновляет AllocationLevelInKB операцией -= с ComputeSizeInKB(*Element)
522     Вызывает TRACE_COUNTER_SUBTRACT(RenderTargetPoolCount, 1)
523     Вызывает TRACE_COUNTER_SET(RenderTargetPoolSize, (int64)AllocationLevelInKB * 1024)
526     Вызывает DeferredDeleteArray.Add(PooledRenderTargets[Index])
527     Вызывает FreeElementAtIndex(Index)
```

<a id="sym-1520997"></a>

## FRenderTargetPool::FreeUnusedResources

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 532 · function

```
void FRenderTargetPool::FreeUnusedResources()
```

AST · строки 532–552

```
534 Объявляет — UE::TScopeLock Lock(Mutex);
536 Цикл — for (uint32 i = 0, Num = (uint32)PooledRenderTargets.Num(); i < Num; ++i)
538   Объявляет — FPooledRenderTarget* Element = PooledRenderTargets[i];
540   Если (Element && Element->IsFree())
542     Обновляет AllocationLevelInKB операцией -= с ComputeSizeInKB(*Element)
543     Вызывает TRACE_COUNTER_SUBTRACT(RenderTargetPoolCount, 1)
544     Вызывает TRACE_COUNTER_SET(RenderTargetPoolSize, (int64)AllocationLevelInKB * 1024)
548     Вызывает DeferredDeleteArray.Add(PooledRenderTargets[i])
549     Вызывает FreeElementAtIndex(i)
```

<a id="sym-1520998"></a>

## FRenderTargetWithSize::operator <

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 559 · function

```
bool FRenderTargetWithSize::operator <(const FRenderTargetWithSize & Other) const
```

AST · строки 559–572

```
561 Если (SizeInKB != Other.SizeInKB)
564   Возвращает SizeInKB > Other.SizeInKB
566 Объявляет — int32 NameOrdinalCompare = FCString::Strcmp(RenderTarget->GetDesc().DebugName, Other.RenderTarget->GetDesc().DebugName);
567 Если (NameOrdinalCompare != 0)
569   Возвращает NameOrdinalCompare < 0
571 Возвращает RenderTarget < Other.RenderTarget
```

<a id="sym-1520999"></a>

## FRenderTargetPool::DumpMemoryUsage

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 575 · function

```
void FRenderTargetPool::DumpMemoryUsage(FOutputDevice & OutputDevice)
```

AST · строки 575–648

```
577 Объявляет — UE::TScopeLock Lock(Mutex);
579 Объявляет — uint32 UnusedAllocationInKB = 0;
581 Объявляет — TArray<FRenderTargetWithSize> SortedRenderTargets;
582 Вызывает SortedRenderTargets.Reserve(PooledRenderTargets.Num())
584 Цикл — for (int32 i = 0; i < PooledRenderTargets.Num(); ++i)
586   Объявляет — FPooledRenderTarget* Element = PooledRenderTargets[i];
588   Если (Element)
590     Вызывает SortedRenderTargets.Add({ Element, ComputeSizeInKB(*Element) })
594 Вызывает SortedRenderTargets.Sort()
596 Вызывает OutputDevice.Logf(TEXT("Pooled Render Targets:"))
597 Перебор — for (FRenderTargetWithSize& SortedRenderTarget : SortedRenderTargets)
599   Если (SortedRenderTarget.RenderTarget->UnusedForNFrames > 2)
601     Обновляет UnusedAllocationInKB операцией += с SortedRenderTarget.SizeInKB
604   Объявляет — const FPooledRenderTarget* Element = SortedRenderTarget.RenderTarget;
605   Вызывает OutputDevice.Logf( TEXT("  %6.3fMB %4dx%4d%s%s %2dmip(s) %s (%s) Unused frames: %d"), SortedRenderTarget.SizeInKB / 1024.0f, Element->Desc.Extent.X, Element->Desc.Extent.Y, Element->Desc.Depth > 1 ? *FString::Printf(TEXT("x%3d"), Element->Desc.Depth) : (Element->Desc.IsCubemap() ? TEXT("cube") : TEXT("    ")), Element->Desc.bIsArray ? *FString::Printf(TEXT("[%3d]"), Element->Desc.ArraySize) : TEXT("     "), Element->Desc.NumMips, Element->Desc.DebugName, GPixelFormats[Element->Desc.Format].Name, Element->UnusedForNFrames )
618 Объявляет — uint32 NumTargets = 0;
619 Объявляет — uint32 UsedKB = 0;
620 Объявляет — uint32 PoolKB = 0;
621 Вызывает GetStats(NumTargets, PoolKB, UsedKB)
622 Вызывает OutputDevice.Logf(TEXT("%.3fMB total, %.3fMB used, %.3fMB unused, %d render targets"), PoolKB / 1024.f, UsedKB / 1024.f, UnusedAllocationInKB / 1024.f, NumTargets)
624 Объявляет — uint32 DeferredTotal = 0;
625 Вызывает OutputDevice.Logf(TEXT("Deferred Render Targets:"))
626 Цикл — for (int32 i = 0; i < DeferredDeleteArray.Num(); ++i)
628   Объявляет — FPooledRenderTarget* Element = DeferredDeleteArray[i];
630   Если (Element)
632     Вызывает OutputDevice.Logf( TEXT("  %6.3fMB %4dx%4d%s%s %2dmip(s) %s (%s)"), ComputeSizeInKB(*Element) / 1024.0f, Element->Desc.Extent.X, Element->Desc.Extent.Y, Element->Desc.Depth > 1 ? *FString::Printf(TEXT("x%3d"), Element->Desc.Depth) : (Element->Desc.IsCubemap() ? TEXT("cube") : TEXT("    ")), Element->Desc.bIsArray ? *FString::Printf(TEXT("[%3d]"), Element->Desc.ArraySize) : TEXT("     "), Element->Desc.NumMips, Element->Desc.DebugName, GPixelFormats[Element->Desc.Format].Name )
643     Объявляет — uint32 SizeInKB = ComputeSizeInKB(*Element);
644     Обновляет DeferredTotal операцией += с SizeInKB
647 Вызывает OutputDevice.Logf(TEXT("%.3fMB Deferred total"), DeferredTotal / 1024.f)
```

<a id="sym-1521000"></a>

## FRenderTargetPool::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 650 · function

```
void FRenderTargetPool::ReleaseRHI()
```

AST · строки 650–655

```
652 Объявляет — UE::TScopeLock Lock(Mutex);
653 Вызывает DeferredDeleteArray.Empty()
654 Вызывает PooledRenderTargets.Empty()
```


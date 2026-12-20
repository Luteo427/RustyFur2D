# Записи 1327001–1328000

[По модулям](README.md) · [Предыдущий том](symbols-1327.md) · [Следующий том](symbols-1329.md)

<a id="sym-1327001"></a>

## FBitonicSortLocalSortCS::FBitonicSortLocalSortCS

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 123 · prototype

```
FBitonicSortLocalSortCS::FBitonicSortLocalSortCS()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1327002"></a>

## FBitonicSortLocalSortCS::FBitonicSortLocalSortCS

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 125 · function

```
FBitonicSortLocalSortCS::FBitonicSortLocalSortCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 125–132

```
126 Инициализирует — : FGlobalShader(Initializer)
128 Вызывает InKeys.Bind(Initializer.ParameterMap, TEXT("InKeys"))
129 Вызывает InValues.Bind(Initializer.ParameterMap, TEXT("InValues"))
130 Вызывает OutKeys.Bind(Initializer.ParameterMap, TEXT("OutKeys"))
131 Вызывает OutValues.Bind(Initializer.ParameterMap, TEXT("OutValues"))
```

<a id="sym-1327003"></a>

## FBitonicSortLocalSortCS::SetParameters

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 134 · function

```
void FBitonicSortLocalSortCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FBitonicSortUniformBufferRef & UniformBuffer,FRHIShaderResourceView * InKeysSRV,FRHIUnorderedAccessView * InValuesUAV,FRHIUnorderedAccessView * OutKeysUAV,FRHIUnorderedAccessView * OutValuesUAV)
```

AST · строки 134–147

```
142 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FBitonicSortParameters>(), UniformBuffer)
143 Вызывает SetSRVParameter(BatchedParameters, InKeys, InKeysSRV)
144 Вызывает SetUAVParameter(BatchedParameters, InValues, InValuesUAV)
145 Вызывает SetUAVParameter(BatchedParameters, OutKeys, OutKeysUAV)
146 Вызывает SetUAVParameter(BatchedParameters, OutValues, OutValuesUAV)
```

<a id="sym-1327004"></a>

## FBitonicSortLocalSortCS::UnsetParameters

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 149 · function

```
void FBitonicSortLocalSortCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

AST · строки 149–155

```
151 Вызывает UnsetSRVParameter(BatchedUnbinds, InKeys)
152 Вызывает UnsetUAVParameter(BatchedUnbinds, InValues)
153 Вызывает UnsetUAVParameter(BatchedUnbinds, OutKeys)
154 Вызывает UnsetUAVParameter(BatchedUnbinds, OutValues)
```

<a id="sym-1327005"></a>

## FBitonicSortLocalSortCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 158 · prototype

```
FBitonicSortLocalSortCS::LAYOUT_FIELD(FShaderResourceParameter,InKeys)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327006"></a>

## FBitonicSortLocalSortCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 159 · prototype

```
FBitonicSortLocalSortCS::LAYOUT_FIELD(FShaderResourceParameter,InValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327007"></a>

## FBitonicSortLocalSortCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 160 · prototype

```
FBitonicSortLocalSortCS::LAYOUT_FIELD(FShaderResourceParameter,OutKeys)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327008"></a>

## FBitonicSortLocalSortCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 161 · prototype

```
FBitonicSortLocalSortCS::LAYOUT_FIELD(FShaderResourceParameter,OutValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327009"></a>

## FBitonicSortGlobalMergeCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 167 · prototype

```
FBitonicSortGlobalMergeCS::DECLARE_SHADER_TYPE(FBitonicSortGlobalMergeCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1327010"></a>

## FBitonicSortGlobalMergeCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 171 · function

```
void FBitonicSortGlobalMergeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 171–177

```
173 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
174 Вызывает OutEnvironment.SetDefine(TEXT("BITONIC_GLOBAL_MERGE"), 1)
175 Вызывает OutEnvironment.SetDefine(TEXT("BITONIC_GLOBAL_MERGE_EPT"), BITONIC_GLOBAL_MERGE_EPT)
176 Вызывает SetBitonicSortShaderCompilerEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1327011"></a>

## FBitonicSortGlobalMergeCS::FBitonicSortGlobalMergeCS

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 179 · prototype

```
FBitonicSortGlobalMergeCS::FBitonicSortGlobalMergeCS()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1327012"></a>

## FBitonicSortGlobalMergeCS::FBitonicSortGlobalMergeCS

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 181 · function

```
FBitonicSortGlobalMergeCS::FBitonicSortGlobalMergeCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 181–186

```
182 Инициализирует — : FGlobalShader(Initializer)
184 Вызывает InOutKeys.Bind(Initializer.ParameterMap, TEXT("InOutKeys"))
185 Вызывает InOutValues.Bind(Initializer.ParameterMap, TEXT("InOutValues"))
```

<a id="sym-1327013"></a>

## FBitonicSortGlobalMergeCS::SetParameters

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 188 · function

```
void FBitonicSortGlobalMergeCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FBitonicSortUniformBufferRef & UniformBuffer,FRHIUnorderedAccessView * KeysUAV,FRHIUnorderedAccessView * ValuesUAV)
```

AST · строки 188–197

```
194 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FBitonicSortParameters>(), UniformBuffer)
195 Вызывает SetUAVParameter(BatchedParameters, InOutKeys, KeysUAV)
196 Вызывает SetUAVParameter(BatchedParameters, InOutValues, ValuesUAV)
```

<a id="sym-1327014"></a>

## FBitonicSortGlobalMergeCS::UnsetParameters

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 199 · function

```
void FBitonicSortGlobalMergeCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

AST · строки 199–203

```
201 Вызывает UnsetUAVParameter(BatchedUnbinds, InOutKeys)
202 Вызывает UnsetUAVParameter(BatchedUnbinds, InOutValues)
```

<a id="sym-1327015"></a>

## FBitonicSortGlobalMergeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 206 · prototype

```
FBitonicSortGlobalMergeCS::LAYOUT_FIELD(FShaderResourceParameter,InOutKeys)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327016"></a>

## FBitonicSortGlobalMergeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 207 · prototype

```
FBitonicSortGlobalMergeCS::LAYOUT_FIELD(FShaderResourceParameter,InOutValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327017"></a>

## FBitonicSortLocalMergeCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 213 · prototype

```
FBitonicSortLocalMergeCS::DECLARE_SHADER_TYPE(FBitonicSortLocalMergeCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1327018"></a>

## FBitonicSortLocalMergeCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 219 · function

```
bool FBitonicSortLocalMergeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 219–238

```
221 Объявляет — const ERHIFeatureSupport WaveOpsSupport = FDataDrivenShaderPlatformInfo::GetSupportsWaveOperations(Parameters.Platform);
222 Объявляет — const bool bWaveOpsPermutation = FPermutationDomain(Parameters.PermutationId).Get<FBitonicUseWaveOps>();
223 Если (bWaveOpsPermutation)
225   Если (WaveOpsSupport == ERHIFeatureSupport::Unsupported)
227     Возвращает false
230 Иначе
230   Если ((WaveOpsSupport == ERHIFeatureSupport::RuntimeGuaranteed) && (FDataDrivenShaderPlatformInfo::GetMinimumWaveSize(Parameters.Platform) == 32) && (FDataDrivenShaderPlatformInfo::GetMaximumWaveSize(Parameters.Platform) == 32))
234     Возвращает false
237 Возвращает true
```

<a id="sym-1327019"></a>

## FBitonicSortLocalMergeCS::ShouldPrecachePermutation

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 240 · function

```
EShaderPermutationPrecacheRequest FBitonicSortLocalMergeCS::ShouldPrecachePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 240–249

```
242 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
243 Если (PermutationVector.Get<FBitonicUseWaveOps>() && !UseWaveOps(GMaxRHIShaderPlatform))
245   Возвращает EShaderPermutationPrecacheRequest::NotUsed
248 Возвращает EShaderPermutationPrecacheRequest::Precached
```

<a id="sym-1327020"></a>

## FBitonicSortLocalMergeCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 251 · function

```
void FBitonicSortLocalMergeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 251–256

```
253 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
254 Вызывает OutEnvironment.SetDefine(TEXT("BITONIC_LOCAL_MERGE"), 1)
255 Вызывает SetBitonicSortShaderCompilerEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1327021"></a>

## FBitonicSortLocalMergeCS::FBitonicSortLocalMergeCS

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 258 · prototype

```
FBitonicSortLocalMergeCS::FBitonicSortLocalMergeCS()
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1327022"></a>

## FBitonicSortLocalMergeCS::FBitonicSortLocalMergeCS

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 260 · function

```
FBitonicSortLocalMergeCS::FBitonicSortLocalMergeCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 260–267

```
261 Инициализирует — : FGlobalShader(Initializer)
263 Вызывает InKeys.Bind(Initializer.ParameterMap, TEXT("InKeys"))
264 Вызывает InValues.Bind(Initializer.ParameterMap, TEXT("InValues"))
265 Вызывает OutKeys.Bind(Initializer.ParameterMap, TEXT("OutKeys"))
266 Вызывает OutValues.Bind(Initializer.ParameterMap, TEXT("OutValues"))
```

<a id="sym-1327023"></a>

## FBitonicSortLocalMergeCS::SetParameters

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 269 · function

```
void FBitonicSortLocalMergeCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FBitonicSortUniformBufferRef & UniformBuffer,FRHIShaderResourceView * InKeysSRV,FRHIUnorderedAccessView * InValuesUAV,FRHIUnorderedAccessView * OutKeysUAV,FRHIUnorderedAccessView * OutValuesUAV)
```

AST · строки 269–282

```
277 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FBitonicSortParameters>(), UniformBuffer)
278 Вызывает SetSRVParameter(BatchedParameters, InKeys, InKeysSRV)
279 Вызывает SetUAVParameter(BatchedParameters, InValues, InValuesUAV)
280 Вызывает SetUAVParameter(BatchedParameters, OutKeys, OutKeysUAV)
281 Вызывает SetUAVParameter(BatchedParameters, OutValues, OutValuesUAV)
```

<a id="sym-1327024"></a>

## FBitonicSortLocalMergeCS::UnsetParameters

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 284 · function

```
void FBitonicSortLocalMergeCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

AST · строки 284–290

```
286 Вызывает UnsetSRVParameter(BatchedUnbinds, InKeys)
287 Вызывает UnsetUAVParameter(BatchedUnbinds, InValues)
288 Вызывает UnsetUAVParameter(BatchedUnbinds, OutKeys)
289 Вызывает UnsetUAVParameter(BatchedUnbinds, OutValues)
```

<a id="sym-1327025"></a>

## FBitonicSortLocalMergeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 293 · prototype

```
FBitonicSortLocalMergeCS::LAYOUT_FIELD(FShaderResourceParameter,InKeys)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327026"></a>

## FBitonicSortLocalMergeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 294 · prototype

```
FBitonicSortLocalMergeCS::LAYOUT_FIELD(FShaderResourceParameter,InValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327027"></a>

## FBitonicSortLocalMergeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 295 · prototype

```
FBitonicSortLocalMergeCS::LAYOUT_FIELD(FShaderResourceParameter,OutKeys)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327028"></a>

## FBitonicSortLocalMergeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 296 · prototype

```
FBitonicSortLocalMergeCS::LAYOUT_FIELD(FShaderResourceParameter,OutValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327029"></a>

## DispatchBitonicKernel

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 303 · function

```
void DispatchBitonicKernel(FRHICommandList & RHICmdList,FComputeShaderRHIRef ComputeShader,TShaderMapRef<TShaderType> & ShaderRef,const FBitonicSortUniformBufferRef & UniformBuffer,FGPUSortBuffers & SortBuffers,int32 SrcBuf,int32 DstBuf,FRHIUnorderedAccessView * ValuesReadUAV,FRHIUnorderedAccessView * ValuesWriteUAV,int32 GroupCount)
```

AST · строки 303–341

```
315 Вызывает checkf(ValuesReadUAV != ValuesWriteUAV, TEXT("BitonicSort: read/write value UAVs must back different resources. "))
317 Объявляет — TArray<FRHITransitionInfo, TInlineAllocator<4>> Transitions;
318 Вызывает Transitions.Add(FRHITransitionInfo(SortBuffers.RemoteKeyUAVs[SrcBuf], ERHIAccess::Unknown, ERHIAccess::SRVCompute))
319 Вызывает Transitions.Add(FRHITransitionInfo(SortBuffers.RemoteKeyUAVs[DstBuf], ERHIAccess::Unknown, ERHIAccess::UAVCompute))
320 Вызывает Transitions.Add(FRHITransitionInfo(ValuesWriteUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
321 Вызывает Transitions.Add(FRHITransitionInfo(ValuesReadUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
322 Вызывает RHICmdList.Transition(Transitions)
324 Вызывает SetComputePipelineState(RHICmdList, ComputeShader)
326 Вызывает SetShaderParametersLegacyCS(RHICmdList, ShaderRef, UniformBuffer, SortBuffers.RemoteKeySRVs[SrcBuf], ValuesReadUAV, SortBuffers.RemoteKeyUAVs[DstBuf], ValuesWriteUAV)
333 Вызывает DispatchComputeShader(RHICmdList, ShaderRef.GetShader(), GroupCount, 1, 1)
335 Вызывает UnsetShaderParametersLegacyCS(RHICmdList, ShaderRef)
337 Вызывает RHICmdList.Transition({ FRHITransitionInfo(SortBuffers.RemoteKeyUAVs[DstBuf], ERHIAccess::UAVCompute, ERHIAccess::SRVCompute), FRHITransitionInfo(ValuesWriteUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute) })
```

<a id="sym-1327030"></a>

## BitonicSortGPUBuffers

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 343 · function

```
int32 BitonicSortGPUBuffers(FRHICommandList & RHICmdList,FGPUSortBuffers SortBuffers,int32 BufferIndex,int32 Count,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 343–557

```
350 Если (Count <= 1)
352   Возвращает BufferIndex
356 Вызывает ensureMsgf(Count <= (1 << 24), TEXT("BitonicSortGPUBuffers: Count %d exceeds 16M. Radix sort will likely perform better at this scale."), Count)
358 Вызывает SCOPED_DRAW_EVENTF(RHICmdList, BitonicSortGPU, TEXT("BitonicSort(%d)"), Count)
360 Объявляет — const uint32 PaddedCount = FMath::RoundUpToPowerOfTwo((uint32)Count);
361 Объявляет — const uint32 BlockSize = BITONIC_BLOCK_SIZE;
362 Объявляет — const uint32 Log2Block = FMath::FloorLog2(BlockSize);
363 Объявляет — const uint32 Log2Padded = FMath::FloorLog2(PaddedCount);
365 Объявляет — auto ShaderMap = GetGlobalShaderMap(FeatureLevel);
366 Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
367 Объявляет — const bool bUseWaveOps = UseWaveOps(ShaderPlatform);
369 Объявляет — FBitonicSortLocalSortCS::FPermutationDomain LocalSortPermutation;
370 Вызывает LocalSortPermutation.Set<FBitonicUseWaveOps>(bUseWaveOps)
371 Объявляет — TShaderMapRef<FBitonicSortLocalSortCS> LocalSortCS(ShaderMap, LocalSortPermutation);
373 Объявляет — TShaderMapRef<FBitonicSortGlobalMergeCS> GlobalMergeCS(ShaderMap);
375 Объявляет — FBitonicSortLocalMergeCS::FPermutationDomain LocalMergePermutation;
376 Вызывает LocalMergePermutation.Set<FBitonicUseWaveOps>(bUseWaveOps)
377 Объявляет — TShaderMapRef<FBitonicSortLocalMergeCS> LocalMergeCS(ShaderMap, LocalMergePermutation);
379 Объявляет — int32 PassIndex = 0;
382 Объявляет — int32 TotalPasses = 1;
383 Цикл — for (uint32 Stage = Log2Block + 1; Stage <= Log2Padded; ++Stage)
385   Операция — ++TotalPasses
388 Объявляет — const bool bSinglePassNeedsPostCopy = (TotalPasses == 1) && (SortBuffers.FinalValuesUAV != nullptr);
390 Объявляет — auto GetValuesReadUAV = [&](int32 Pass, int32 SrcBuf) -> FRHIUnorderedAccessView* { if (Pass == 0 && SortBuffers.FirstValuesSRV) { checkf(SortBuffers.FinalValuesUAV, TEXT("BitonicSort: FirstValuesSRV requires FinalValuesUAV.")); return SortBuffers.FinalValuesUAV; } return SortBuffers.RemoteValueUAVs[SrcBuf]; };
400 Объявляет — auto GetValuesWriteUAV = [&](int32 Pass, int32 DstBuf) -> FRHIUnorderedAccessView* { if (Pass == TotalPasses - 1 && SortBuffers.FinalValuesUAV && !bSinglePassNeedsPostCopy) { return SortBuffers.FinalValuesUAV; } return SortBuffers.RemoteValueUAVs[DstBuf]; };
410 Объявляет — FBitonicSortParameters Params;
411 Записывает в Params.BitonicSort_Count значение (uint32)Count
412 Записывает в Params.BitonicSort_PaddedCount значение PaddedCount
413 Записывает в Params.BitonicSort_StageBlockSize значение 0
414 Записывает в Params.BitonicSort_StepBlockSize значение 0
415 Объявляет — FBitonicSortUniformBufferRef UniformBuffer = FBitonicSortUniformBufferRef::CreateUniformBufferImmediate(Params, UniformBuffer_SingleDraw);
417 Объявляет — const int32 SrcBuf = BufferIndex;
418 Объявляет — const int32 DstBuf = BufferIndex ^ 1;
420 Объявляет — const int32 NumGroups = FMath::Max(1, (int32)(PaddedCount / BlockSize));
422 Объявляет — FRHIUnorderedAccessView* ValuesReadUAV = GetValuesReadUAV(PassIndex, SrcBuf);
423 Объявляет — FRHIUnorderedAccessView* ValuesWriteUAV = GetValuesWriteUAV(PassIndex, DstBuf);
425 Вызывает DispatchBitonicKernel( RHICmdList, LocalSortCS.GetComputeShader(), LocalSortCS, UniformBuffer, SortBuffers, SrcBuf, DstBuf, ValuesReadUAV, ValuesWriteUAV, NumGroups)
437 Обновляет BufferIndex операцией ^= с 1
438 Операция — ++PassIndex
441 Если (bSinglePassNeedsPostCopy)
443   Вызывает RHICmdList.Transition({ FRHITransitionInfo(SortBuffers.RemoteValueUAVs[DstBuf], ERHIAccess::UAVCompute, ERHIAccess::SRVCompute), FRHITransitionInfo(SortBuffers.FinalValuesUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
448   Объявляет — FRHIUnorderedAccessView* TargetUAV = SortBuffers.FinalValuesUAV;
449   Объявляет — int32 TargetSize = Count;
450   Вызывает CopyUIntBufferToTargets(RHICmdList, FeatureLevel, SortBuffers.RemoteValueSRVs[DstBuf], &TargetUAV, &TargetSize, 0, 1)
454 Объявляет — bool bGlobalMergePSOBound = false;
455 Объявляет — bool bBuffersInUAVState = false;
458 Объявляет — const int32 NumPairs = (int32)(PaddedCount / 2);
459 Объявляет — const int32 PairsPerGroup = BITONIC_THREAD_COUNT * BITONIC_GLOBAL_MERGE_EPT;
460 Объявляет — const int32 GlobalMergeGroups = FMath::Max(1, FMath::DivideAndRoundUp(NumPairs, PairsPerGroup));
462 Цикл — for (uint32 Stage = Log2Block + 1; Stage <= Log2Padded; ++Stage)
464   Объявляет — const uint32 StageBlockSize = 1u << Stage;
466   Цикл — for (uint32 Step = Stage; Step >= 1; --Step)
468     Объявляет — const uint32 StepBlockSize = 1u << Step;
470     Если (StepBlockSize <= BlockSize)
473       Объявляет — FBitonicSortParameters Params;
474       Записывает в Params.BitonicSort_Count значение (uint32)Count
475       Записывает в Params.BitonicSort_PaddedCount значение PaddedCount
476       Записывает в Params.BitonicSort_StageBlockSize значение StageBlockSize
477       Записывает в Params.BitonicSort_StepBlockSize значение StepBlockSize
478       Объявляет — FBitonicSortUniformBufferRef UniformBuffer = FBitonicSortUniformBufferRef::CreateUniformBufferImmediate(Params, UniformBuffer_SingleDraw);
480       Объявляет — const int32 SrcBuf = BufferIndex;
481       Объявляет — const int32 DstBuf = BufferIndex ^ 1;
482       Объявляет — const int32 NumGroups = FMath::Max(1, (int32)(PaddedCount / BlockSize));
484       Объявляет — FRHIUnorderedAccessView* ValuesReadUAV = GetValuesReadUAV(PassIndex, SrcBuf);
485       Объявляет — FRHIUnorderedAccessView* ValuesWriteUAV = GetValuesWriteUAV(PassIndex, DstBuf);
487       Вызывает DispatchBitonicKernel( RHICmdList, LocalMergeCS.GetComputeShader(), LocalMergeCS, UniformBuffer, SortBuffers, SrcBuf, DstBuf, ValuesReadUAV, ValuesWriteUAV, NumGroups)
499       Обновляет BufferIndex операцией ^= с 1
500       Операция — ++PassIndex
503       Записывает в bGlobalMergePSOBound значение false
504       Записывает в bBuffersInUAVState значение false
505       Выходит из ближайшего цикла или switch — break;
507     Иначе
510       Объявляет — FBitonicSortParameters Params;
511       Записывает в Params.BitonicSort_Count значение (uint32)Count
512       Записывает в Params.BitonicSort_PaddedCount значение PaddedCount
513       Записывает в Params.BitonicSort_StageBlockSize значение StageBlockSize
514       Записывает в Params.BitonicSort_StepBlockSize значение StepBlockSize
515       Объявляет — FBitonicSortUniformBufferRef UniformBuffer = FBitonicSortUniformBufferRef::CreateUniformBufferImmediate(Params, UniformBuffer_SingleDraw);
517       Если (!bGlobalMergePSOBound)
519         Вызывает SetComputePipelineState(RHICmdList, GlobalMergeCS.GetComputeShader())
520         Записывает в bGlobalMergePSOBound значение true
523       Если (!bBuffersInUAVState)
525         Вызывает RHICmdList.Transition({ FRHITransitionInfo(SortBuffers.RemoteKeyUAVs[BufferIndex], ERHIAccess::SRVCompute, ERHIAccess::UAVCompute), FRHITransitionInfo(SortBuffers.RemoteValueUAVs[BufferIndex], ERHIAccess::UAVCompute, ERHIAccess::UAVCompute) })
529         Записывает в bBuffersInUAVState значение true
531       Иначе
533         Вызывает RHICmdList.Transition({ FRHITransitionInfo(SortBuffers.RemoteKeyUAVs[BufferIndex], ERHIAccess::UAVCompute, ERHIAccess::UAVCompute), FRHITransitionInfo(SortBuffers.RemoteValueUAVs[BufferIndex], ERHIAccess::UAVCompute, ERHIAccess::UAVCompute) })
539       Вызывает SetShaderParametersLegacyCS(RHICmdList, GlobalMergeCS, UniformBuffer, SortBuffers.RemoteKeyUAVs[BufferIndex], SortBuffers.RemoteValueUAVs[BufferIndex])
544       Вызывает DispatchComputeShader(RHICmdList, GlobalMergeCS.GetShader(), GlobalMergeGroups, 1, 1)
546       Вызывает UnsetShaderParametersLegacyCS(RHICmdList, GlobalMergeCS)
551 Объявляет — FRHIUnorderedAccessView* const FinalValuesUAVResult = SortBuffers.FinalValuesUAV ? SortBuffers.FinalValuesUAV : SortBuffers.RemoteValueUAVs[BufferIndex];
554 Вызывает RHICmdList.Transition(FRHITransitionInfo(FinalValuesUAVResult, ERHIAccess::UAVCompute, ERHIAccess::SRVCompute))
556 Возвращает BufferIndex
```

<a id="sym-1327031"></a>

## BitonicSortGPUBuffers::__anon8c8bee540102

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 391 · function

```
FRHIUnorderedAccessView * BitonicSortGPUBuffers::__anon8c8bee540102(int32 Pass, int32 SrcBuf)
```

Лямбда AST · строки 391–398

```
390 Захват лямбды — [&]
392 Если (Pass == 0 && SortBuffers.FirstValuesSRV)
394   Вызывает checkf(SortBuffers.FinalValuesUAV, TEXT("BitonicSort: FirstValuesSRV requires FinalValuesUAV."))
395   Возвращает SortBuffers.FinalValuesUAV
397 Возвращает SortBuffers.RemoteValueUAVs[SrcBuf]
```

<a id="sym-1327032"></a>

## BitonicSortGPUBuffers::__anon8c8bee540202

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 401 · function

```
FRHIUnorderedAccessView * BitonicSortGPUBuffers::__anon8c8bee540202(int32 Pass, int32 DstBuf)
```

Лямбда AST · строки 401–407

```
400 Захват лямбды — [&]
402 Если (Pass == TotalPasses - 1 && SortBuffers.FinalValuesUAV && !bSinglePassNeedsPostCopy)
404   Возвращает SortBuffers.FinalValuesUAV
406 Возвращает SortBuffers.RemoteValueUAVs[DstBuf]
```

<a id="sym-1327033"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_GPUSkinCache_TotalNumChunks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1327034"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_GPUSkinCache_TotalNumVertices)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1327035"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_GPUSkinCache_TotalMemUsed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1327036"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_GPUSkinCache_TangentsIntermediateMemUsed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1327037"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_GPUSkinCache_NumTrianglesForRecomputeTangents)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1327038"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_GPUSkinCache_NumSectionsProcessed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1327039"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 46 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSkinCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1327040"></a>

## FSkinCacheExecHelper::Exec_Runtime

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 51 · function

```
bool FSkinCacheExecHelper::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 51–74

```
54 Если (FParse::Command(&Cmd, TEXT("list skincacheusage")))
56   Вызывает UE_LOGF(LogTemp, Display, "Name, Lod Index, Skin Cache Usage")
58   Цикл — for (TObjectIterator<USkeletalMesh> It; It; ++It)
60     Если (USkeletalMesh* SkeletalMesh = *It)
62       Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMesh->GetLODNum(); ++LODIndex)
64         Если (FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(LODIndex))
66           Вызывает UE_LOGF(LogTemp, Display, "%ls, %d, %d", *SkeletalMesh->GetFullName(), LODIndex, int(LODInfo->SkinCacheUsage))
71   Возвращает true
73 Возвращает false
```

<a id="sym-1327041"></a>

## __anonc2c1a84d0102

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 113 · function

```
__anonc2c1a84d0102(IConsoleVariable*)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — []
113 Вызывает FGPUSkinCache::OnCVarUpdate()
```

<a id="sym-1327042"></a>

## __anonc2c1a84d0202

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 124 · function

```
__anonc2c1a84d0202(IConsoleVariable*)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Вызывает FGPUSkinCache::OnCVarUpdate()
```

<a id="sym-1327043"></a>

## __anonc2c1a84d0302

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 137 · function

```
__anonc2c1a84d0302(IConsoleVariable*)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Вызывает FGPUSkinCache::OnCVarUpdate()
```

<a id="sym-1327044"></a>

## __anonc2c1a84d0402

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 147 · function

```
__anonc2c1a84d0402(IConsoleVariable*)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — []
147 Вызывает FGPUSkinCache::OnCVarUpdate()
```

<a id="sym-1327045"></a>

## GetSkinCacheDefaultBehavior

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 226 · function

```
ESkinCacheDefaultBehavior GetSkinCacheDefaultBehavior()
```

AST · строки 226–231

```
228 Возвращает ESkinCacheDefaultBehavior(CVarDefaultGPUSkinCacheBehavior->GetInt()) == ESkinCacheDefaultBehavior::Inclusive ? ESkinCacheDefaultBehavior::Inclusive : ESkinCacheDefaultBehavior::Exclusive
```

<a id="sym-1327046"></a>

## GPUSkinCacheNeedsDuplicatedVertices

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 233 · function

```
bool GPUSkinCacheNeedsDuplicatedVertices()
```

AST · строки 233–240

```
235 Ветка препроцессора — #if WITH_EDITOR // Duplicated vertices are used in the editor when merging meshes
236   Возвращает true
237   Ветка препроцессора — #else
238     Возвращает GPUSkinCacheStoreDuplicatedVertices()
```

<a id="sym-1327047"></a>

## GPUSkinCacheStoreDuplicatedVertices

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 242 · function

```
bool GPUSkinCacheStoreDuplicatedVertices()
```

Результат определяет оператор > для левого операнда GStoreDuplicatedVerticesForRecomputeTangents и правого операнда 0.

AST · строки 242–245

```
244 Возвращает GStoreDuplicatedVerticesForRecomputeTangents > 0
```

<a id="sym-1327048"></a>

## RDG_REGISTER_BLACKBOARD_STRUCT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 247 · prototype

```
RDG_REGISTER_BLACKBOARD_STRUCT(FGPUSkinCache::FTaskData)
```

[Одноимённые определения макроса](macros.md#macro-1714)

<a id="sym-1327049"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 256 · prototype

```
ENUM_CLASS_FLAGS(EGPUSkinCacheDispatchFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1327050"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 264 · prototype

```
ENUM_CLASS_FLAGS(EGPUSkinCacheBufferBits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1327051"></a>

## FGPUSkinCache::FSkinCacheRWBuffer::Release

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 272 · function

```
void FGPUSkinCache::FSkinCacheRWBuffer::Release()
```

AST · строки 272–276

```
274 Вызывает Buffer.Release()
275 Записывает в AccessState значение ERHIAccess::Unknown
```

<a id="sym-1327052"></a>

## FGPUSkinCache::FSkinCacheRWBuffer::UpdateFence

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 278 · function

```
bool FGPUSkinCache::FSkinCacheRWBuffer::UpdateFence(uint32 NextTransitionFence)
```

AST · строки 278–283

```
280 Объявляет — const bool bUpdateRequired = LastTransitionFence != NextTransitionFence;
281 Записывает в LastTransitionFence значение NextTransitionFence
282 Возвращает bUpdateRequired
```

<a id="sym-1327053"></a>

## FGPUSkinCache::FSkinCacheRWBuffer::UpdateAccessState

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 286 · function

```
FRHITransitionInfo FGPUSkinCache::FSkinCacheRWBuffer::UpdateAccessState(ERHIAccess NewState)
```

AST · строки 286–291

```
288 Объявляет — ERHIAccess OldState = AccessState;
289 Записывает в AccessState значение NewState
290 Возвращает FRHITransitionInfo(Buffer.UAV.GetReference(), OldState, AccessState)
```

<a id="sym-1327054"></a>

## FGPUSkinCache::FRWBuffersAllocationInitializer::GetPositionStride

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 303 · function

```
uint32 FGPUSkinCache::FRWBuffersAllocationInitializer::GetPositionStride()
```

AST · строки 303–306

```
305 Возвращает PositionStride
```

<a id="sym-1327055"></a>

## FGPUSkinCache::FRWBuffersAllocationInitializer::GetTangentStride

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 308 · function

```
uint32 FGPUSkinCache::FRWBuffersAllocationInitializer::GetTangentStride() const
```

AST · строки 308–311

```
310 Возвращает GPixelFormats[TangentFormat].BlockBytes
```

<a id="sym-1327056"></a>

## FGPUSkinCache::FRWBuffersAllocationInitializer::GetBufferSize

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 313 · function

```
uint32 FGPUSkinCache::FRWBuffersAllocationInitializer::GetBufferSize() const
```

AST · строки 313–326

```
315 Объявляет — const bool bIntermediateTangents = EnumHasAnyFlags(BufferBits, EGPUSkinCacheBufferBits::IntermediateTangents);
316 Объявляет — const bool bPositionPrevious = EnumHasAnyFlags(BufferBits, EGPUSkinCacheBufferBits::PositionPrevious);
318 Объявляет — const uint32 TangentStride = GetTangentStride();
320 Объявляет — const uint32 PositionBufferSize = PositionStride * NumVertices * 3 * (bPositionPrevious ? NUM_BUFFERS : 1);
321 Объявляет — const uint32 TangentBufferSize = TangentStride * NumVertices * 2;
322 Объявляет — const uint32 IntermediateTangentBufferSize = bIntermediateTangents ? TangentStride * NumVertices * 2 : 0;
323 Объявляет — const uint32 AccumulatedTangentBufferSize = IntermediateAccumulatedTangentsSize * FGPUSkinCache::IntermediateAccumBufferNumInts * sizeof(int32);
325 Возвращает TangentBufferSize + IntermediateTangentBufferSize + PositionBufferSize + AccumulatedTangentBufferSize
```

<a id="sym-1327057"></a>

## FGPUSkinCache::FRWBuffersAllocation::FRWBuffersAllocation

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 333 · function

```
FGPUSkinCache::FRWBuffersAllocation::FRWBuffersAllocation(FRHICommandList & RHICmdList,const FRWBuffersAllocationInitializer & InInitializer,const FName & OwnerName)
```

AST · строки 333–382

```
334 Инициализирует — : Initializer(InInitializer)
336 Объявляет — const static FLazyName PositionsName(TEXT("SkinCachePositions"));
337 Объявляет — const static FLazyName TangentsName(TEXT("SkinCacheTangents"));
338 Объявляет — const static FLazyName IntermediateTangentsName(TEXT("SkinCacheIntermediateTangents"));
339 Объявляет — const static FLazyName IntermediateAccumulatedTangentsName(TEXT("SkinCacheIntermediateAccumulatedTangents"));
341 Объявляет — const int32 NumBuffers = EnumHasAnyFlags(Initializer.BufferBits, EGPUSkinCacheBufferBits::PositionPrevious) ? NUM_BUFFERS : 1;
343 Объявляет — const uint32 PositionStride = InInitializer.GetPositionStride();
344 Объявляет — const uint32 TangentStride = InInitializer.GetTangentStride();
346 Цикл — for (int32 Index = 0; Index < NumBuffers; ++Index)
348   Записывает в PositionBuffers[Index].Buffer.ClassName значение PositionsName
349   Записывает в PositionBuffers[Index].Buffer.OwnerName значение OwnerName
350   Вызывает PositionBuffers[Index].Buffer.Initialize(RHICmdList, TEXT("SkinCachePositions"), PositionStride, Initializer.NumVertices * 3, PF_R32_FLOAT, ERHIAccess::SRVMask, BUF_Static)
351   Вызывает PositionBuffers[Index].Buffer.Buffer->SetOwnerName(OwnerName)
352   Записывает в PositionBuffers[Index].AccessState значение ERHIAccess::Unknown
356 Записывает в Tangents.Buffer.ClassName значение TangentsName
357 Записывает в Tangents.Buffer.OwnerName значение OwnerName
358 Вызывает Tangents.Buffer.Initialize(RHICmdList, TEXT("SkinCacheTangents"), TangentStride, Initializer.NumVertices * 2, Initializer.TangentFormat, BUF_Static)
359 Вызывает Tangents.Buffer.Buffer->SetOwnerName(OwnerName)
360 Записывает в Tangents.AccessState значение ERHIAccess::Unknown
362 Если (EnumHasAnyFlags(Initializer.BufferBits, EGPUSkinCacheBufferBits::IntermediateTangents))
364   Записывает в IntermediateTangents.Buffer.ClassName значение IntermediateTangentsName
365   Записывает в IntermediateTangents.Buffer.OwnerName значение OwnerName
366   Вызывает IntermediateTangents.Buffer.Initialize(RHICmdList, TEXT("SkinCacheIntermediateTangents"), TangentStride, Initializer.NumVertices * 2, Initializer.TangentFormat, BUF_Static)
367   Вызывает IntermediateTangents.Buffer.Buffer->SetOwnerName(OwnerName)
368   Записывает в IntermediateTangents.AccessState значение ERHIAccess::Unknown
371 Если (Initializer.IntermediateAccumulatedTangentsSize > 0)
373   Записывает в IntermediateAccumulatedTangents.Buffer.ClassName значение IntermediateAccumulatedTangentsName
374   Записывает в IntermediateAccumulatedTangents.Buffer.OwnerName значение OwnerName
375   Вызывает IntermediateAccumulatedTangents.Buffer.Initialize(RHICmdList, TEXT("SkinCacheIntermediateAccumulatedTangents"), sizeof(int32), Initializer.IntermediateAccumulatedTangentsSize * FGPUSkinCache::IntermediateAccumBufferNumInts, PF_R32_SINT, BUF_UnorderedAccess)
376   Вызывает IntermediateAccumulatedTangents.Buffer.Buffer->SetOwnerName(OwnerName)
377   Записывает в IntermediateAccumulatedTangents.AccessState значение ERHIAccess::Unknown
380   Вызывает RHICmdList.ClearUAVUint(IntermediateAccumulatedTangents.Buffer.UAV, FUintVector4(0, 0, 0, 0))
```

<a id="sym-1327058"></a>

## FGPUSkinCache::FRWBuffersAllocation::~FRWBuffersAllocation

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 384 · function

```
FGPUSkinCache::FRWBuffersAllocation::~FRWBuffersAllocation()
```

AST · строки 384–394

```
386 Цикл — for (int32 Index = 0; Index < NUM_BUFFERS; ++Index)
388   Вызывает PositionBuffers[Index].Release()
391 Вызывает Tangents.Release()
392 Вызывает IntermediateTangents.Release()
393 Вызывает IntermediateAccumulatedTangents.Release()
```

<a id="sym-1327059"></a>

## FGPUSkinCache::FRWBuffersAllocation::GetBufferSize

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 396 · function

```
uint64 FGPUSkinCache::FRWBuffersAllocation::GetBufferSize() const
```

Возвращает результат Initializer.GetBufferSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает Initializer.GetBufferSize()
```

<a id="sym-1327060"></a>

## FGPUSkinCache::FRWBuffersAllocation::GetTangentBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 401 · function

```
FSkinCacheRWBuffer * FGPUSkinCache::FRWBuffersAllocation::GetTangentBuffer()
```

Применяет унарный оператор & к Tangents и возвращает результат.

AST · строки 401–404

```
403 Возвращает &Tangents
```

<a id="sym-1327061"></a>

## FGPUSkinCache::FRWBuffersAllocation::GetIntermediateTangentBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 406 · function

```
FSkinCacheRWBuffer * FGPUSkinCache::FRWBuffersAllocation::GetIntermediateTangentBuffer()
```

AST · строки 406–409

```
408 Возвращает EnumHasAllFlags(Initializer.BufferBits, EGPUSkinCacheBufferBits::IntermediateTangents) ? &IntermediateTangents : nullptr
```

<a id="sym-1327062"></a>

## FGPUSkinCache::FRWBuffersAllocation::GetIntermediateAccumulatedTangentBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 411 · function

```
FSkinCacheRWBuffer * FGPUSkinCache::FRWBuffersAllocation::GetIntermediateAccumulatedTangentBuffer()
```

AST · строки 411–414

```
413 Возвращает Initializer.IntermediateAccumulatedTangentsSize > 0 ? &IntermediateAccumulatedTangents : nullptr
```

<a id="sym-1327063"></a>

## FGPUSkinCache::FRWBuffersAllocation::HasPreviousBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 416 · function

```
bool FGPUSkinCache::FRWBuffersAllocation::HasPreviousBuffer() const
```

Возвращает результат EnumHasAllFlags с аргументами Initializer.BufferBits, EGPUSkinCacheBufferBits::PositionPrevious. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает EnumHasAllFlags(Initializer.BufferBits, EGPUSkinCacheBufferBits::PositionPrevious)
```

<a id="sym-1327064"></a>

## FGPUSkinCache::FRWBuffersAllocation::GetPositionBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 421 · function

```
FSkinCacheRWBuffer & FGPUSkinCache::FRWBuffersAllocation::GetPositionBuffer()
```

Возвращает результат индексирования PositionBuffers значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа PositionBuffers.

Границы Ctags · строки 421–424

```
423 Возвращает PositionBuffers[0]
```

<a id="sym-1327065"></a>

## FGPUSkinCache::FRWBufferTracker::FRWBufferTracker

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 441 · function

```
FGPUSkinCache::FRWBufferTracker::FRWBufferTracker()
```

AST · строки 441–445

```
442 Инициализирует — : Allocation(nullptr)
444 Вызывает Reset()
```

<a id="sym-1327066"></a>

## FGPUSkinCache::FRWBufferTracker::Reset

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 447 · function

```
void FGPUSkinCache::FRWBufferTracker::Reset()
```

AST · строки 447–454

```
449 Цикл — for (int32 Index = 0; Index < NUM_BUFFERS; ++Index)
451   Записывает в Revisions[Index] значение 0
452   Записывает в BoneBuffers[Index] значение nullptr
```

<a id="sym-1327067"></a>

## FGPUSkinCache::FRWBufferTracker::GetBufferSize

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 456 · function

```
uint32 FGPUSkinCache::FRWBufferTracker::GetBufferSize() const
```

Возвращает результат Allocation->GetBufferSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает Allocation->GetBufferSize()
```

<a id="sym-1327068"></a>

## FGPUSkinCache::FRWBufferTracker::Find

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 461 · function

```
FSkinCacheRWBuffer * FGPUSkinCache::FRWBufferTracker::Find(const FVertexBufferAndSRV & BoneBuffer,uint32 Revision)
```

AST · строки 461–472

```
463 Цикл — for (int32 Index = 0; Index < NUM_BUFFERS; ++Index)
465   Если (Revisions[Index] == Revision && BoneBuffers[Index] == &BoneBuffer)
467     Возвращает &Allocation->PositionBuffers[Index]
471 Возвращает nullptr
```

<a id="sym-1327069"></a>

## FGPUSkinCache::FRWBufferTracker::GetTangentBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 474 · function

```
FSkinCacheRWBuffer * FGPUSkinCache::FRWBufferTracker::GetTangentBuffer()
```

AST · строки 474–477

```
476 Возвращает Allocation ? Allocation->GetTangentBuffer() : nullptr
```

<a id="sym-1327070"></a>

## FGPUSkinCache::FRWBufferTracker::GetIntermediateTangentBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 479 · function

```
FSkinCacheRWBuffer * FGPUSkinCache::FRWBufferTracker::GetIntermediateTangentBuffer()
```

AST · строки 479–482

```
481 Возвращает Allocation ? Allocation->GetIntermediateTangentBuffer() : nullptr
```

<a id="sym-1327071"></a>

## FGPUSkinCache::FRWBufferTracker::GetIntermediateAccumulatedTangentBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 484 · function

```
FSkinCacheRWBuffer * FGPUSkinCache::FRWBufferTracker::GetIntermediateAccumulatedTangentBuffer()
```

AST · строки 484–487

```
486 Возвращает Allocation ? Allocation->GetIntermediateAccumulatedTangentBuffer() : nullptr
```

<a id="sym-1327072"></a>

## FGPUSkinCache::FRWBufferTracker::AllocateUnused

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 490 · function

```
FSkinCacheRWBuffer * FGPUSkinCache::FRWBufferTracker::AllocateUnused(const FVertexBufferAndSRV & BoneBuffer,uint32 Revision,const FSkinCacheRWBuffer * Used)
```

AST · строки 490–497

```
492 Объявляет — int32 UnusedIndex = Used == &Allocation->PositionBuffers[0] ? 1 : 0;
493 Записывает в Revisions[UnusedIndex] значение Revision
494 Записывает в BoneBuffers[UnusedIndex] значение &BoneBuffer
496 Возвращает &Allocation->PositionBuffers[UnusedIndex]
```

<a id="sym-1327073"></a>

## FGPUSkinCache::FRWBufferTracker::UpdatePreviousBoneBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 502 · function

```
void FGPUSkinCache::FRWBufferTracker::UpdatePreviousBoneBuffer(const FVertexBufferAndSRV & PreviousBoneBuffer,uint32 PreviousRevision)
```

AST · строки 502–512

```
504 Цикл — for (int32 Index = 0; Index < NUM_BUFFERS; ++Index)
506   Если (Revisions[Index] == PreviousRevision)
508     Записывает в BoneBuffers[Index] значение &PreviousBoneBuffer
509     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1327074"></a>

## FGPUSkinCacheEntry::FGPUSkinCacheEntry

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 536 · function

```
FGPUSkinCacheEntry::FGPUSkinCacheEntry(FGPUSkinCache * InSkinCache,FSkeletalMeshObject * InGPUSkin,FGPUSkinCache::FRWBuffersAllocation * InPositionAllocation,int32 InLOD,EGPUSkinCacheEntryMode InMode)
```

AST · строки 536–547

```
537 Инициализирует — : Mode(InMode) , PositionAllocation(InPositionAllocation) , SkinCache(InSkinCache) , GPUSkin(InGPUSkin) , LOD(InLOD)
543 Объявляет — const TArray<FSkelMeshRenderSection>& Sections = InGPUSkin->GetRenderSections(LOD);
544 Вызывает DispatchData.AddDefaulted(Sections.Num())
546 Вызывает UpdateSkinWeightBuffer()
```

<a id="sym-1327075"></a>

## FGPUSkinCacheEntry::~FGPUSkinCacheEntry

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 549 · function

```
FGPUSkinCacheEntry::~FGPUSkinCacheEntry()
```

Передаёт управление check с аргументами !PositionAllocation. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает check(!PositionAllocation)
```

<a id="sym-1327076"></a>

## FGPUSkinCacheEntry::FSectionDispatchData::FSectionDispatchData

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 621 · prototype

```
FGPUSkinCacheEntry::FSectionDispatchData::FSectionDispatchData()
```

Явное объявление · строки 621–621

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1327077"></a>

## FGPUSkinCacheEntry::FSectionDispatchData::GetPreviousPositionRWBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 623 · function

```
FGPUSkinCache::FSkinCacheRWBuffer * FGPUSkinCacheEntry::FSectionDispatchData::GetPreviousPositionRWBuffer() const
```

AST · строки 623–627

```
625 Вызывает check(PreviousPositionBuffer)
626 Возвращает PreviousPositionBuffer
```

<a id="sym-1327078"></a>

## FGPUSkinCacheEntry::FSectionDispatchData::GetPositionRWBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 629 · function

```
FGPUSkinCache::FSkinCacheRWBuffer * FGPUSkinCacheEntry::FSectionDispatchData::GetPositionRWBuffer() const
```

AST · строки 629–633

```
631 Вызывает check(PositionBuffer)
632 Возвращает PositionBuffer
```

<a id="sym-1327079"></a>

## FGPUSkinCacheEntry::FSectionDispatchData::GetTangentRWBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 635 · function

```
FGPUSkinCache::FSkinCacheRWBuffer * FGPUSkinCacheEntry::FSectionDispatchData::GetTangentRWBuffer() const
```

AST · строки 635–639

```
637 Вызывает check(TangentBuffer)
638 Возвращает TangentBuffer
```

<a id="sym-1327080"></a>

## FGPUSkinCacheEntry::FSectionDispatchData::GetActiveTangentRWBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 641 · function

```
FGPUSkinCache::FSkinCacheRWBuffer * FGPUSkinCacheEntry::FSectionDispatchData::GetActiveTangentRWBuffer() const
```

AST · строки 641–645

```
644 Возвращает (RecomputeTangents.IndexBuffer && RecomputeTangents.IntermediateTangentBuffer) ? RecomputeTangents.IntermediateTangentBuffer : TangentBuffer
```

<a id="sym-1327081"></a>

## FGPUSkinCacheEntry::FSectionDispatchData::GetIntermediateAccumulatedTangentBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 647 · function

```
FGPUSkinCache::FSkinCacheRWBuffer * FGPUSkinCacheEntry::FSectionDispatchData::GetIntermediateAccumulatedTangentBuffer() const
```

AST · строки 647–651

```
649 Вызывает check(RecomputeTangents.IntermediateAccumulatedTangentBuffer)
650 Возвращает RecomputeTangents.IntermediateAccumulatedTangentBuffer
```

<a id="sym-1327082"></a>

## FGPUSkinCacheEntry::FSectionDispatchData::UpdateVertexFactoryDeclaration

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 653 · function

```
void FGPUSkinCacheEntry::FSectionDispatchData::UpdateVertexFactoryDeclaration(FRHICommandListBase & RHICmdList,FGPUSkinPassthroughVertexFactory * InTargetVertexFactory,EGPUSkinCacheEntryMode InMode)
```

AST · строки 653–666

```
655 Объявляет — FRHIShaderResourceView* CurrentPositionSRV = PositionBuffer->Buffer.SRV;
656 Объявляет — FRHIShaderResourceView* PreviousPositionSRV = PreviousPositionBuffer ? PreviousPositionBuffer->Buffer.SRV.GetReference() : CurrentPositionSRV;
658 Объявляет — FGPUSkinPassthroughVertexFactory::FAddVertexAttributeDesc Desc;
659 Записывает в Desc.FrameNumber значение InMode == EGPUSkinCacheEntryMode::Raster ? SourceVertexFactory->GetShaderData().UpdatedFrameNumber : 0
660 Записывает в Desc.StreamBuffers[FGPUSkinPassthroughVertexFactory::EVertexAttribute::VertexPosition] значение PositionBuffer->Buffer.Buffer
661 Записывает в Desc.StreamBuffers[FGPUSkinPassthroughVertexFactory::EVertexAttribute::VertexTangent] значение TangentBuffer->Buffer.Buffer
662 Записывает в Desc.SRVs[FGPUSkinPassthroughVertexFactory::EShaderResource::Position] значение CurrentPositionSRV
663 Записывает в Desc.SRVs[FGPUSkinPassthroughVertexFactory::EShaderResource::PreviousPosition] значение PreviousPositionSRV
664 Записывает в Desc.SRVs[FGPUSkinPassthroughVertexFactory::EShaderResource::Tangent] значение TangentBuffer->Buffer.SRV
665 Вызывает InTargetVertexFactory->SetVertexAttributes(RHICmdList, SourceVertexFactory, Desc)
```

<a id="sym-1327083"></a>

## FGPUSkinCacheEntry::UpdateVertexFactoryDeclaration

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 669 · function

```
void FGPUSkinCacheEntry::UpdateVertexFactoryDeclaration(FRHICommandListBase & RHICmdList,int32 Section)
```

AST · строки 669–672

```
671 Вызывает DispatchData[Section].UpdateVertexFactoryDeclaration(RHICmdList, TargetVertexFactory, Mode)
```

<a id="sym-1327084"></a>

## FGPUSkinCacheEntry::GetCachedGeometry

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 674 · function

```
FCachedGeometry::Section FGPUSkinCacheEntry::GetCachedGeometry(int32 SectionIndex) const
```

AST · строки 674–695

```
676 Объявляет — FCachedGeometry::Section MeshSection;
677 Если (SectionIndex >= 0 && SectionIndex < DispatchData.Num())
679   Объявляет — const FSkelMeshRenderSection& Section = *DispatchData[SectionIndex].Section;
680   Записывает в MeshSection.PositionBuffer значение DispatchData[SectionIndex].PositionBuffer->Buffer.SRV
681   Записывает в MeshSection.PreviousPositionBuffer значение DispatchData[SectionIndex].PreviousPositionBuffer->Buffer.SRV
682   Записывает в MeshSection.UVsBuffer значение DispatchData[SectionIndex].UVsBufferSRV
683   Записывает в MeshSection.TangentBuffer значение DispatchData[SectionIndex].TangentBufferSRV
684   Записывает в MeshSection.TotalVertexCount значение DispatchData[SectionIndex].PositionBuffer->Buffer.NumBytes / (sizeof(float) * 3)
685   Записывает в MeshSection.NumPrimitives значение Section.NumTriangles
686   Записывает в MeshSection.NumVertices значение Section.NumVertices
687   Записывает в MeshSection.IndexBaseIndex значение Section.BaseIndex
688   Записывает в MeshSection.VertexBaseIndex значение Section.BaseVertexIndex
689   Записывает в MeshSection.IndexBuffer значение nullptr
690   Записывает в MeshSection.TotalIndexCount значение 0
691   Записывает в MeshSection.LODIndex значение 0
692   Записывает в MeshSection.SectionIndex значение SectionIndex
694 Возвращает MeshSection
```

<a id="sym-1327085"></a>

## FGPUSkinCacheEntry::IsSectionValid

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 697 · function

```
bool FGPUSkinCacheEntry::IsSectionValid(int32 Section) const
```

AST · строки 697–701

```
699 Объявляет — const FSectionDispatchData& SectionData = DispatchData[Section];
700 Возвращает SectionData.SectionIndex == Section
```

<a id="sym-1327086"></a>

## FGPUSkinCacheEntry::IsTargetVertexFactoryValid

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 703 · function

```
bool FGPUSkinCacheEntry::IsTargetVertexFactoryValid(const FGPUSkinPassthroughVertexFactory * InTargetVertexFactory) const
```

Результат определяет оператор == для левого операнда TargetVertexFactory и правого операнда InTargetVertexFactory.

AST · строки 703–706

```
705 Возвращает TargetVertexFactory == InTargetVertexFactory
```

<a id="sym-1327087"></a>

## FGPUSkinCacheEntry::IsValid

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 708 · function

```
bool FGPUSkinCacheEntry::IsValid(FSkeletalMeshObject * InSkin,int32 InLOD) const
```

AST · строки 708–711

```
710 Возвращает GPUSkin == InSkin && LOD == InLOD
```

<a id="sym-1327088"></a>

## FGPUSkinCacheEntry::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 713 · function

```
void FGPUSkinCacheEntry::UpdateSkinWeightBuffer()
```

AST · строки 713–731

```
715 Объявляет — FSkinWeightVertexBufferInfo Info = GPUSkin->GetSkinWeightVertexBuffer_RenderThread(LOD);
716 Записывает в bUse16BitBoneIndex значение Info.bUse16BitBoneIndex
717 Записывает в bUse16BitBoneWeight значение Info.bUse16BitBoneWeight
718 Записывает в InputWeightIndexSize значение Info.InputWeightIndexSize
719 Записывает в InputWeightStride значение Info.InputWeightStride
720 Записывает в InputWeightStreamSRV значение Info.InputWeightStreamSRV
721 Записывает в InputWeightLookupStreamSRV значение Info.InputWeightLookupStreamSRV
723 Если (Info.BoneInfluenceType == GPUSkinBoneInfluenceType::DefaultBoneInfluence)
725   Записывает в BoneInfluenceType значение Info.MaxBoneInfluences > MAX_INFLUENCES_PER_STREAM ? EGPUSkinBoneInfluenceType::Extra : EGPUSkinBoneInfluenceType::Default
727 Иначе
729   Записывает в BoneInfluenceType значение EGPUSkinBoneInfluenceType::Unlimited
```

<a id="sym-1327089"></a>

## FGPUSkinCacheEntry::SetupSection

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 733 · function

```
void FGPUSkinCacheEntry::SetupSection(int32 SectionIndex,const FSkelMeshRenderSection * Section,const FGPUBaseSkinVertexFactory * InSourceVertexFactory,FRecomputeTangentSection InRecomputeTangentSection,int32 DynamicBoundsOffset)
```

AST · строки 733–776

```
740 Объявляет — FSectionDispatchData& Data = DispatchData[SectionIndex];
741 Вызывает check(!Data.PositionTracker.Allocation || Data.PositionTracker.Allocation == PositionAllocation)
743 Объявляет — FSkeletalMeshRenderData& SkelMeshRenderData = GPUSkin->GetSkeletalMeshRenderData();
744 Объявляет — FSkeletalMeshLODRenderData& LodData = SkelMeshRenderData.LODRenderData[LOD];
746 Записывает в Data.DynamicBoundsOffset значение DynamicBoundsOffset
747 Записывает в Data.PositionTracker.Allocation значение PositionAllocation
748 Записывает в Data.SectionIndex значение SectionIndex
749 Записывает в Data.Section значение Section
750 Записывает в Data.NumVertices значение Section->GetNumVertices()
751 Записывает в Data.InputStreamStart значение Section->BaseVertexIndex
752 Записывает в Data.OutputStreamStart значение Section->BaseVertexIndex
753 Записывает в Data.TangentBufferSRV значение InSourceVertexFactory->GetTangentsSRV()
754 Записывает в Data.UVsBufferSRV значение InSourceVertexFactory->GetTextureCoordinatesSRV()
755 Записывает в Data.ColorBufferSRV значение InSourceVertexFactory->GetColorComponentsSRV()
756 Записывает в Data.NumTexCoords значение InSourceVertexFactory->GetNumTexCoords()
757 Записывает в Data.PositionBufferSRV значение InSourceVertexFactory->GetPositionsSRV()
758 Записывает в Data.DeformationType значение EGPUSkinDeformationType::Default
759 Записывает в Data.NumBoneInfluences значение InSourceVertexFactory->GetNumBoneInfluences()
760 Записывает в Data.InputWeightStart значение (InputWeightStride * Section->BaseVertexIndex) / sizeof(float)
761 Записывает в Data.SourceVertexFactory значение InSourceVertexFactory
763 Если (InRecomputeTangentSection.bEnable)
765   Объявляет — FRawStaticIndexBuffer16or32Interface* IndexBuffer = LodData.MultiSizeIndexContainer.GetIndexBuffer();
766   Записывает в Data.RecomputeTangents.IndexBuffer значение IndexBuffer->GetSRV()
767   Записывает в Data.RecomputeTangents.NumTriangles значение Section->NumTriangles
768   Записывает в Data.RecomputeTangents.IndexBufferOffsetValue значение Section->BaseIndex
769   Записывает в Data.RecomputeTangents.Section значение InRecomputeTangentSection
771   Вызывает check(Data.RecomputeTangents.IndexBuffer)
774 Вызывает check(Data.SectionIndex == LodData.FindSectionIndex(*Section))
775 Вызывает check(Data.TangentBufferSRV && Data.PositionBufferSRV)
```

<a id="sym-1327090"></a>

## FGPUSkinCacheEntry::GetRayTracingSegmentVertexBuffers

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 779 · function

```
void FGPUSkinCacheEntry::GetRayTracingSegmentVertexBuffers(TArray<FBufferRHIRef> & OutVertexBuffers) const
```

AST · строки 779–787

```
781 Вызывает OutVertexBuffers.SetNum(DispatchData.Num())
782 Цикл — for (int32 SectionIdx = 0; SectionIdx < DispatchData.Num(); SectionIdx++)
784   Объявляет — FGPUSkinCache::FSkinCacheRWBuffer* PositionBuffer = DispatchData[SectionIdx].PositionBuffer;
785   Записывает в OutVertexBuffers[SectionIdx] значение PositionBuffer ? PositionBuffer->Buffer.Buffer : nullptr
```

<a id="sym-1327091"></a>

## FGPUSkinCacheEntry::GetDispatchData

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 790 · function

```
TArray<FSectionDispatchData> & FGPUSkinCacheEntry::GetDispatchData()
```

Границы Ctags · строки 790–790

```
790 Возвращает DispatchData
```

<a id="sym-1327092"></a>

## FGPUSkinCacheEntry::GetDispatchData

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 791 · function

```
TArray<FSectionDispatchData> const & FGPUSkinCacheEntry::GetDispatchData() const
```

Границы Ctags · строки 791–791

```
791 Возвращает DispatchData
```

<a id="sym-1327093"></a>

## FGPUSkinCacheCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 821 · prototype

```
FGPUSkinCacheCS::DECLARE_GLOBAL_SHADER(FGPUSkinCacheCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1327094"></a>

## FGPUSkinCacheCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 822 · prototype

```
FGPUSkinCacheCS::SHADER_USE_PARAMETER_STRUCT(FGPUSkinCacheCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1327095"></a>

## FGPUSkinCacheCS::BuildPermutationVector

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 833 · function

```
FPermutationDomain FGPUSkinCacheCS::BuildPermutationVector(bool bUse16BitBoneWeight,bool bUse16BitBoneIndex,EGPUSkinBoneInfluenceType BoneInfluenceType,EGPUSkinDeformationType DeformationType)
```

AST · строки 833–862

```
835 Объявляет — FPermutationDomain PermutationVector;
837 Если (BoneInfluenceType == EGPUSkinBoneInfluenceType::Unlimited)
839   Вызывает PermutationVector.Set<FUnlimitedBoneInfluencesDim>(true)
841 Иначе
843   Если (BoneInfluenceType == EGPUSkinBoneInfluenceType::Extra)
845     Вызывает PermutationVector.Set<FExtraBoneInfluencesDim>(true)
848   Вызывает PermutationVector.Set<FBoneWeight16Dim>(bUse16BitBoneWeight)
849   Вызывает PermutationVector.Set<FBoneIndex16Dim>(bUse16BitBoneIndex)
852 Если (DeformationType == EGPUSkinDeformationType::Cloth)
854   Вызывает PermutationVector.Set<FApexClothDim>(true)
856 Иначе
856   Если (DeformationType == EGPUSkinDeformationType::Morph)
858     Вызывает PermutationVector.Set<FMorphBlendDim>(true)
861 Возвращает PermutationVector
```

<a id="sym-1327096"></a>

## FGPUSkinCacheCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 864 · function

```
bool FGPUSkinCacheCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 864–894

```
866 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
868 Объявляет — const bool bBoneWeights16 = PermutationVector.Get<FBoneWeight16Dim>();
869 Объявляет — const bool bBoneIndex16 = PermutationVector.Get<FBoneIndex16Dim>();
870 Объявляет — const bool bUnlimitedBoneInfluence = PermutationVector.Get<FUnlimitedBoneInfluencesDim>();
871 Объявляет — const bool bExtraBoneInfluences = PermutationVector.Get<FExtraBoneInfluencesDim>();
872 Объявляет — const bool bCloth = PermutationVector.Get<FApexClothDim>();
873 Объявляет — const bool bMorph = PermutationVector.Get<FMorphBlendDim>();
876 Если (bUnlimitedBoneInfluence && bExtraBoneInfluences)
878   Возвращает false
882 Если (bUnlimitedBoneInfluence && (bBoneWeights16 || bBoneIndex16))
884   Возвращает false
888 Если (bCloth && bMorph)
890   Возвращает false
893 Возвращает IsGPUSkinCacheAvailable(Parameters.Platform)
```

<a id="sym-1327097"></a>

## FGPUSkinCacheCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 896 · function

```
void FGPUSkinCacheCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 896–903

```
898 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
899 Вызывает OutEnvironment.SetDefine(TEXT("GPUSKIN_RWBUFFER_OFFSET_TANGENT_X"), FGPUSkinCache::RWTangentXOffsetInFloats)
900 Вызывает OutEnvironment.SetDefine(TEXT("GPUSKIN_RWBUFFER_OFFSET_TANGENT_Z"), FGPUSkinCache::RWTangentZOffsetInFloats)
902 Вызывает DynamicMeshBoundsModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1327098"></a>

## FInitDynamicMeshBoundsCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 942 · prototype

```
FInitDynamicMeshBoundsCS::DECLARE_GLOBAL_SHADER(FInitDynamicMeshBoundsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1327099"></a>

## FInitDynamicMeshBoundsCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 943 · prototype

```
FInitDynamicMeshBoundsCS::SHADER_USE_PARAMETER_STRUCT(FInitDynamicMeshBoundsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1327100"></a>

## FDynamicMeshBoundsBuffer::FDynamicMeshBoundsBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 964 · prototype

```
FDynamicMeshBoundsBuffer::FDynamicMeshBoundsBuffer()
```

Явное объявление · строки 964–964

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1327101"></a>

## FDynamicMeshBoundsBuffer::AllocateOffset

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 966 · function

```
int32 FDynamicMeshBoundsBuffer::AllocateOffset(int32 NumSlots)
```

AST · строки 966–972

```
968 Объявляет — int32 Offset = Allocator.Allocate(NumSlots);
969 Вызывает SlotsToClearMask.PadToNum(Allocator.GetMaxSize(), false)
970 Вызывает SlotsToClearMask.SetRange(Offset, NumSlots, true)
971 Возвращает Offset
```

<a id="sym-1327102"></a>

## FDynamicMeshBoundsBuffer::FreeOffset

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 974 · function

```
void FDynamicMeshBoundsBuffer::FreeOffset(int32 Offset,int32 NumSlots)
```

AST · строки 974–978

```
976 Вызывает check(IsInParallelRenderingThread())
977 Возвращает Allocator.Free(Offset, NumSlots)
```

<a id="sym-1327103"></a>

## FDynamicMeshBoundsBuffer::GetNumSlotsAllocated

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 980 · function

```
int32 FDynamicMeshBoundsBuffer::GetNumSlotsAllocated() const
```

Возвращает результат Allocator.GetMaxSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–983

```
982 Возвращает Allocator.GetMaxSize()
```

<a id="sym-1327104"></a>

## FDynamicMeshBoundsBuffer::Update

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 985 · function

```
FDynamicMeshBoundsShaderParameters FDynamicMeshBoundsBuffer::Update(FRHICommandList & RHICmdList,const TBitArray<> & SlotsToUpdateMask)
```

AST · строки 985–1005

```
987 Объявляет — constexpr int32 MinSlotsToAllocate = 128;
988 Объявляет — uint32 NumElementedToAllocate = uint32(FMath::Max(MinSlotsToAllocate, int32(FMath::RoundUpToPowerOfTwo(GetNumSlotsAllocated()))) * 2);
989 Вызывает ResizeResourceIfNeeded(RHICmdList, MeshBoundsBuffer, sizeof(FIntVector4) * NumElementedToAllocate, TEXT("DynamicMeshBoundsBuffer.MeshBoundsBuffer"))
991 Вызывает RHICmdList.Transition(FRHITransitionInfo(MeshBoundsBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute), ERHITransitionCreateFlags::AllowDecayPipelines)
993 Вызывает DispatchClearSlots(RHICmdList, SlotsToClearMask)
995 Вызывает RHICmdList.Transition(FRHITransitionInfo(MeshBoundsBuffer.UAV, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute))
997 Вызывает DispatchClearSlots(RHICmdList, SlotsToUpdateMask)
999 Вызывает SlotsToClearMask.Empty(GetNumSlotsAllocated())
1001 Объявляет — FDynamicMeshBoundsShaderParameters ShaderParameters;
1002 Записывает в ShaderParameters.DynamicMeshBoundsBuffer значение MeshBoundsBuffer.SRV
1003 Записывает в ShaderParameters.DynamicMeshBoundsMax значение GetNumSlotsAllocated()
1004 Возвращает ShaderParameters
```

<a id="sym-1327105"></a>

## FDynamicMeshBoundsBuffer::GetUAV

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1007 · function

```
FRHIUnorderedAccessView * FDynamicMeshBoundsBuffer::GetUAV() const
```

Выбирает возвращаемое выражение по условию MeshBoundsBuffer.UAV. При истинном условии вычисляется MeshBoundsBuffer.UAV, при ложном — GBlackFloat4StructuredBufferWithSRV->UnorderedAccessViewRHI.

AST · строки 1007–1010

```
1009 Возвращает MeshBoundsBuffer.UAV ? MeshBoundsBuffer.UAV : GBlackFloat4StructuredBufferWithSRV->UnorderedAccessViewRHI
```

<a id="sym-1327106"></a>

## FDynamicMeshBoundsBuffer::DispatchClearSlots

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1013 · function

```
void FDynamicMeshBoundsBuffer::DispatchClearSlots(FRHICommandList & RHICmdList,const TBitArray<> & SlotsToUpdateMask)
```

AST · строки 1013–1040

```
1015 Если (!GetNumSlotsAllocated() || SlotsToUpdateMask.IsEmpty())
1017   Завершает вызов без значения
1020 Объявляет — FByteAddressBuffer SlotsToClearMaskBuffer;
1021 Записывает в SlotsToClearMaskBuffer.Buffer значение UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("DynamicMeshBoundsBuffer.SlotsToClearMaskBuffer"), EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Volatile, sizeof(uint32), SlotsToUpdateMask.GetData(), FBitSet::CalculateNumWords(SlotsToUpdateMask.Num()) * 4)
1027 Записывает в SlotsToClearMaskBuffer.SRV значение RHICmdList.CreateShaderResourceView(SlotsToClearMaskBuffer.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(SlotsToClearMaskBuffer.Buffer))
1029 Объявляет — FInitDynamicMeshBoundsCS::FParameters PassParameters;
1030 Записывает в PassParameters.SlotsToClearMask значение SlotsToClearMaskBuffer.SRV
1031 Записывает в PassParameters.OutBoundsBufferUAV значение MeshBoundsBuffer.UAV
1032 Записывает в PassParameters.MaxNumToClear значение GetNumSlotsAllocated()
1034 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FInitDynamicMeshBoundsCS>();
1035 Вызывает FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(PassParameters.MaxNumToClear, 64))
```

<a id="sym-1327107"></a>

## RDG_REGISTER_BLACKBOARD_STRUCT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1053 · prototype

```
RDG_REGISTER_BLACKBOARD_STRUCT(FDynamicMeshBoundsBlackboardStruct)
```

[Одноимённые определения макроса](macros.md#macro-1714)

<a id="sym-1327108"></a>

## GetDynamicMeshBoundsShaderParameters

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1055 · function

```
FDynamicMeshBoundsShaderParameters GetDynamicMeshBoundsShaderParameters(FRDGBuilder & GraphBuilder)
```

AST · строки 1055–1067

```
1057 Если (const FDynamicMeshBoundsBlackboardStruct* Struct = GraphBuilder.Blackboard.Get<FDynamicMeshBoundsBlackboardStruct>())
1059   Вызывает check(Struct->bInitialized)
1060   Возвращает Struct->Parameters
1063 Объявляет — FDynamicMeshBoundsShaderParameters ShaderParameters;
1064 Записывает в ShaderParameters.DynamicMeshBoundsMax значение 0
1065 Записывает в ShaderParameters.DynamicMeshBoundsBuffer значение GBlackFloat4StructuredBufferWithSRV->ShaderResourceViewRHI
1066 Возвращает ShaderParameters
```

<a id="sym-1327109"></a>

## DoesPlatformSupportDynamicMeshBounds

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1069 · function

```
bool DoesPlatformSupportDynamicMeshBounds(EShaderPlatform ShaderPlatform)
```

AST · строки 1069–1073

```
1071 Возвращает GSkinCacheDynamicMeshBounds == 1 || (GSkinCacheDynamicMeshBounds == 2 && DoesPlatformSupportNanite(ShaderPlatform))
```

<a id="sym-1327110"></a>

## DynamicMeshBoundsModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1075 · function

```
void DynamicMeshBoundsModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1075–1078

```
1077 Вызывает OutEnvironment.SetDefine(TEXT("ENABLE_DYNAMIC_MESH_BOUNDS"), DoesPlatformSupportDynamicMeshBounds(Parameters.Platform) ? 1 : 0)
```

<a id="sym-1327111"></a>

## FGPUSkinCache::AllocateDynamicMeshBoundsSlot

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1080 · function

```
int32 FGPUSkinCache::AllocateDynamicMeshBoundsSlot(int32 NumSlots)
```

AST · строки 1080–1084

```
1082 Вызывает check(IsInParallelRenderingThread())
1083 Возвращает DynamicMeshBoundsBuffer.IsValid() ? DynamicMeshBoundsBuffer->AllocateOffset(NumSlots) : INDEX_NONE
```

<a id="sym-1327112"></a>

## FGPUSkinCache::ReleaseDynamicMeshBoundsSlot

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1086 · function

```
void FGPUSkinCache::ReleaseDynamicMeshBoundsSlot(int32 Offset,int32 NumSlots)
```

AST · строки 1086–1093

```
1088 Вызывает check(IsInParallelRenderingThread())
1089 Если (DynamicMeshBoundsBuffer.IsValid())
1091   Вызывает DynamicMeshBoundsBuffer->FreeOffset(Offset, NumSlots)
```

<a id="sym-1327113"></a>

## FGPUSkinCache::FGPUSkinCache

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1097 · function

```
FGPUSkinCache::FGPUSkinCache(ERHIFeatureLevel::Type InFeatureLevel,UWorld * InWorld)
```

AST · строки 1097–1108

```
1098 Инициализирует — : DynamicMeshBoundsBuffer(DoesPlatformSupportDynamicMeshBounds(GetFeatureLevelShaderPlatform(InFeatureLevel)) ? MakePimpl<FDynamicMeshBoundsBuffer>() : nullptr) , FeatureLevel(InFeatureLevel) , World(InWorld)
1102 Вызывает check(World)
1104 Если (GetGPUSkinCacheRecomputeTangentsMode(FeatureLevel) == 1 && GStoreDuplicatedVerticesForRecomputeTangents == 0)
1106   Вызывает UE_LOGF(LogSkinCache, Warning, "r.SkinCache.RecomputeTangents is set to 1 to update all skinned objects but duplicated vertices are not are not always stored. Set r.SkinCache.RecomputeTangents to 2 or r.SkinCache.StoreDuplicatedVerticesForRecomputeTangents to 1.")
```

<a id="sym-1327114"></a>

## FGPUSkinCache::~FGPUSkinCache

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1110 · function

```
FGPUSkinCache::~FGPUSkinCache()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1110–1113

```
1112 Вызывает Cleanup()
```

<a id="sym-1327115"></a>

## FGPUSkinCache::Cleanup

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1115 · function

```
void FGPUSkinCache::Cleanup()
```

AST · строки 1115–1127

```
1117 Цикл — for (int32 Index = 0; Index < StagingBuffers.Num(); ++Index)
1119   Вызывает StagingBuffers[Index].Release()
1122 Цикл с условием — while (Entries.Num() > 0)
1124   Вызывает Release(Entries.Last())
1126 Вызывает ensure(Allocations.Num() == 0)
```

<a id="sym-1327116"></a>

## FRecomputeTangentsPerTriangleCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1132 · prototype

```
FRecomputeTangentsPerTriangleCS::DECLARE_GLOBAL_SHADER(FRecomputeTangentsPerTriangleCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1327117"></a>

## FRecomputeTangentsPerTriangleCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1133 · prototype

```
FRecomputeTangentsPerTriangleCS::SHADER_USE_PARAMETER_STRUCT(FRecomputeTangentsPerTriangleCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1327118"></a>

## FRecomputeTangentsPerTriangleCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1142 · function

```
bool FRecomputeTangentsPerTriangleCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsGPUSkinCacheAvailable с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1142–1145

```
1144 Возвращает IsGPUSkinCacheAvailable(Parameters.Platform)
```

<a id="sym-1327119"></a>

## FRecomputeTangentsPerTriangleCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1147 · function

```
void FRecomputeTangentsPerTriangleCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1147–1152

```
1149 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1150 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), ThreadGroupSizeX)
1151 Вызывает OutEnvironment.SetDefine(TEXT("INTERMEDIATE_ACCUM_BUFFER_NUM_INTS"), FGPUSkinCache::IntermediateAccumBufferNumInts)
```

<a id="sym-1327120"></a>

## FRecomputeTangentsPerVertexCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1177 · prototype

```
FRecomputeTangentsPerVertexCS::DECLARE_GLOBAL_SHADER(FRecomputeTangentsPerVertexCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1327121"></a>

## FRecomputeTangentsPerVertexCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1178 · prototype

```
FRecomputeTangentsPerVertexCS::SHADER_USE_PARAMETER_STRUCT(FRecomputeTangentsPerVertexCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1327122"></a>

## FRecomputeTangentsPerVertexCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1184 · function

```
bool FRecomputeTangentsPerVertexCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsGPUSkinCacheAvailable с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1184–1187

```
1186 Возвращает IsGPUSkinCacheAvailable(Parameters.Platform)
```

<a id="sym-1327123"></a>

## FRecomputeTangentsPerVertexCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1191 · function

```
void FRecomputeTangentsPerVertexCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1191–1198

```
1193 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1194 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), ThreadGroupSizeX)
1195 Вызывает OutEnvironment.SetDefine(TEXT("GPUSKIN_RWBUFFER_OFFSET_TANGENT_X"), FGPUSkinCache::RWTangentXOffsetInFloats)
1196 Вызывает OutEnvironment.SetDefine(TEXT("GPUSKIN_RWBUFFER_OFFSET_TANGENT_Z"), FGPUSkinCache::RWTangentZOffsetInFloats)
1197 Вызывает OutEnvironment.SetDefine(TEXT("INTERMEDIATE_ACCUM_BUFFER_NUM_INTS"), FGPUSkinCache::IntermediateAccumBufferNumInts)
```

<a id="sym-1327124"></a>

## FGPUSkinCache::DispatchUpdateSkinTangentsVertexPass

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1216 · function

```
void FGPUSkinCache::DispatchUpdateSkinTangentsVertexPass(FRHICommandList & RHICmdList,FGPUSkinCacheEntry * Entry,int32 SectionIndex,FSkinCacheRWBuffer * & StagingBuffer)
```

AST · строки 1216–1260

```
1218 Объявляет — FGPUSkinCacheEntry::FSectionDispatchData& DispatchData = Entry->DispatchData[SectionIndex];
1220 Вызывает SCOPED_CONDITIONAL_DRAW_EVENTF(RHICmdList, SkinTangents_PerVertexPass, GetEmitDrawEvents(), TEXT("%sTangentsVertex Mesh=%s, LOD=%d, Chunk=%d, InputStreamStart=%d, OutputStreamStart=%d, Vert=%d") , RHI_BREADCRUMB_FORCE_STRING_LITERAL(Entry->Mode == EGPUSkinCacheEntryMode::RayTracing ? TEXT("[RT]") : TEXT("")) , GetSkeletalMeshObjectDebugName(Entry->GPUSkin) , Entry->LOD , SectionIndex , DispatchData.InputStreamStart , DispatchData.OutputStreamStart , DispatchData.NumVertices )
1230 Если (!GRecomputeTangentsParallelDispatch)
1233   Вызывает RHICmdList.Transition({ DispatchData.GetTangentRWBuffer()->UpdateAccessState(ERHIAccess::UAVCompute), StagingBuffer->UpdateAccessState(ERHIAccess::UAVCompute) }, ERHITransitionCreateFlags::AllowDecayPipelines)
1239 Объявляет — FRecomputeTangentsPerVertexCS::FPermutationDomain PermutationVector;
1240 Вызывает PermutationVector.Set<FRecomputeTangentsPerVertexCS::FBlendUsingVertexColorDim>(DispatchData.Section->RecomputeTangentsVertexMaskChannel != ESkinVertexColorChannel::None)
1242 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GetFeatureLevel());
1243 Объявляет — TShaderMapRef<FRecomputeTangentsPerVertexCS> ComputeShader(GlobalShaderMap, PermutationVector);
1244 Вызывает SetComputePipelineState(RHICmdList, ComputeShader.GetComputeShader())
1246 Объявляет — FRecomputeTangentsPerVertexCS::FParameters Parameters;
1247 Записывает в Parameters.SkinCacheStart значение DispatchData.OutputStreamStart
1248 Записывает в Parameters.NumVertices значение DispatchData.NumVertices
1249 Записывает в Parameters.InputStreamStart значение DispatchData.InputStreamStart
1250 Записывает в Parameters.VertexColorChannel значение uint32(DispatchData.Section->RecomputeTangentsVertexMaskChannel)
1251 Записывает в Parameters.TangentInputBuffer значение DispatchData.RecomputeTangents.IntermediateTangentBuffer ? DispatchData.RecomputeTangents.IntermediateTangentBuffer->Buffer.SRV : nullptr
1252 Записывает в Parameters.ColorInputBuffer значение DispatchData.ColorBufferSRV
1253 Записывает в Parameters.IntermediateAccumBufferUAV значение GRecomputeTangentsParallelDispatch ? DispatchData.GetIntermediateAccumulatedTangentBuffer()->Buffer.UAV : StagingBuffer->Buffer.UAV
1254 Записывает в Parameters.IntermediateAccumBufferOffset значение GRecomputeTangentsParallelDispatch * DispatchData.RecomputeTangents.Section.IntermediateBufferOffset
1255 Записывает в Parameters.TangentBufferUAV значение DispatchData.GetTangentRWBuffer()->Buffer.UAV
1257 Вызывает SetShaderParameters(RHICmdList, ComputeShader, ComputeShader.GetComputeShader(), Parameters)
1258 Вызывает DispatchComputeShader(RHICmdList, ComputeShader.GetShader(), FMath::DivideAndRoundUp(DispatchData.NumVertices, ComputeShader->ThreadGroupSizeX), 1, 1)
1259 Вызывает UnsetShaderUAVs(RHICmdList, ComputeShader, ComputeShader.GetComputeShader())
```

<a id="sym-1327125"></a>

## FGPUSkinCache::DispatchUpdateSkinTangentsTrianglePass

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1262 · function

```
void FGPUSkinCache::DispatchUpdateSkinTangentsTrianglePass(FRHICommandList & RHICmdList,FGPUSkinCacheEntry * Entry,int32 SectionIndex,FSkinCacheRWBuffer * & StagingBuffer)
```

AST · строки 1262–1366

```
1264 Объявляет — FGPUSkinCacheEntry::FSectionDispatchData& DispatchData = Entry->DispatchData[SectionIndex];
1266 Объявляет — const int32 LODIndex = Entry->LOD;
1267 Объявляет — FSkeletalMeshRenderData& SkelMeshRenderData = Entry->GPUSkin->GetSkeletalMeshRenderData();
1268 Объявляет — FSkeletalMeshLODRenderData& LodData = SkelMeshRenderData.LODRenderData[LODIndex];
1270 Если (!GRecomputeTangentsParallelDispatch)
1272   Объявляет — const int32 NumTangentIntermediateBuffers = FMath::Max(GNumTangentIntermediateBuffers, 1);
1273   Если (StagingBuffers.Num() != NumTangentIntermediateBuffers)
1276     Цикл — for (int32 Index = NumTangentIntermediateBuffers; Index < StagingBuffers.Num(); ++Index)
1278       Вызывает StagingBuffers[Index].Release()
1280     Вызывает StagingBuffers.SetNum(NumTangentIntermediateBuffers, EAllowShrinking::No)
1284   Объявляет — uint32 NumIntsPerBuffer = DispatchData.NumVertices * FGPUSkinCache::IntermediateAccumBufferNumInts;
1285   Записывает в CurrentStagingBufferIndex значение (CurrentStagingBufferIndex + 1) % StagingBuffers.Num()
1286   Записывает в StagingBuffer значение &StagingBuffers[CurrentStagingBufferIndex]
1287   Если (StagingBuffer->Buffer.NumBytes < NumIntsPerBuffer * sizeof(uint32))
1289     Вызывает StagingBuffer->Release()
1290     Вызывает StagingBuffer->Buffer.Initialize(RHICmdList, TEXT("SkinTangentIntermediate"), sizeof(int32), NumIntsPerBuffer, PF_R32_SINT, BUF_UnorderedAccess)
1291     Вызывает RHICmdList.BindDebugLabelName(StagingBuffer->Buffer.UAV, TEXT("SkinTangentIntermediate"))
1293     Объявляет — const uint32 MemSize = NumIntsPerBuffer * sizeof(uint32);
1294     Вызывает SET_MEMORY_STAT(STAT_GPUSkinCache_TangentsIntermediateMemUsed, MemSize)
1297     Вызывает RHICmdList.ClearUAVUint(StagingBuffer->Buffer.UAV, FUintVector4(0, 0, 0, 0))
1301   Вызывает RHICmdList.Transition({ DispatchData.GetActiveTangentRWBuffer()->UpdateAccessState(ERHIAccess::SRVCompute), StagingBuffer->UpdateAccessState(ERHIAccess::UAVCompute) }, ERHITransitionCreateFlags::AllowDecayPipelines)
1307 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GetFeatureLevel());
1309 Объявляет — const bool bFullPrecisionUV = LodData.StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs();
1310 Объявляет — const bool bUseDuplicatedVertices = GUseDuplicatedVerticesForRecomputeTangents && LodData.RenderSections[SectionIndex].DuplicatedVerticesBuffer.DuplicatedVerticesIndexBuffer.VertexBufferSRV;
1312 Объявляет — FRecomputeTangentsPerTriangleCS::FPermutationDomain PermutationVector;
1313 Вызывает PermutationVector.Set<FRecomputeTangentsPerTriangleCS::FMergeDuplicatedVerticesDim>(bUseDuplicatedVertices)
1314 Вызывает PermutationVector.Set<FRecomputeTangentsPerTriangleCS::FFullPrecisionUVDim>(bFullPrecisionUV)
1316 Объявляет — TShaderMapRef<FRecomputeTangentsPerTriangleCS> ComputeShader(GlobalShaderMap, PermutationVector);
1317 Вызывает check(ComputeShader.IsValid())
1319 Вызывает SCOPED_CONDITIONAL_DRAW_EVENTF(RHICmdList, SkinTangents_PerTrianglePass, GetEmitDrawEvents(), TEXT("%sTangentsTri  Mesh=%s, LOD=%d, Chunk=%d, IndexStart=%d Tri=%d BoneInfluenceType=%d UVPrecision=%d") , RHI_BREADCRUMB_FORCE_STRING_LITERAL(Entry->Mode == EGPUSkinCacheEntryMode::RayTracing ? TEXT("[RT]") : TEXT("")) , GetSkeletalMeshObjectDebugName(Entry->GPUSkin) , LODIndex , SectionIndex , DispatchData.RecomputeTangents.IndexBufferOffsetValue , DispatchData.RecomputeTangents.NumTriangles , (int32)Entry->BoneInfluenceType , bFullPrecisionUV )
1330 Если (bUseDuplicatedVertices)
1332   Ветка препроцессора — #if WITH_EDITOR
1333     Вызывает check(LodData.RenderSections[SectionIndex].DuplicatedVerticesBuffer.DupVertData.Num() && LodData.RenderSections[SectionIndex].DuplicatedVerticesBuffer.DupVertIndexData.Num())
1335   Записывает в DispatchData.RecomputeTangents.DuplicatedIndices значение LodData.RenderSections[SectionIndex].DuplicatedVerticesBuffer.DuplicatedVerticesIndexBuffer.VertexBufferSRV
1336   Записывает в DispatchData.RecomputeTangents.DuplicatedIndicesIndices значение LodData.RenderSections[SectionIndex].DuplicatedVerticesBuffer.LengthAndIndexDuplicatedVerticesIndexBuffer.VertexBufferSRV
1339 Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinCache_NumTrianglesForRecomputeTangents, DispatchData.RecomputeTangents.NumTriangles)
1341 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
1342 Вызывает SetComputePipelineState(RHICmdList, ComputeShader.GetComputeShader())
1344 Объявляет — FRecomputeTangentsPerTriangleCS::FParameters Parameters;
1345 Записывает в Parameters.NumTriangles значение DispatchData.RecomputeTangents.NumTriangles
1346 Записывает в Parameters.SkinCacheStart значение DispatchData.OutputStreamStart
1347 Записывает в Parameters.IndexBuffer значение DispatchData.RecomputeTangents.IndexBuffer
1348 Записывает в Parameters.IndexBufferOffset значение DispatchData.RecomputeTangents.IndexBufferOffsetValue
1349 Записывает в Parameters.InputStreamStart значение DispatchData.InputStreamStart
1350 Записывает в Parameters.NumTexCoords значение DispatchData.NumTexCoords
1351 Записывает в Parameters.GPUPositionCacheBuffer значение DispatchData.GetPositionRWBuffer()->Buffer.SRV
1352 Записывает в Parameters.GPUTangentCacheBuffer значение DispatchData.GetActiveTangentRWBuffer()->Buffer.SRV
1353 Записывает в Parameters.UVsInputBuffer значение DispatchData.UVsBufferSRV
1354 Записывает в Parameters.IntermediateAccumBufferUAV значение GRecomputeTangentsParallelDispatch ? DispatchData.GetIntermediateAccumulatedTangentBuffer()->Buffer.UAV : StagingBuffer->Buffer.UAV
1355 Записывает в Parameters.IntermediateAccumBufferOffset значение GRecomputeTangentsParallelDispatch * DispatchData.RecomputeTangents.Section.IntermediateBufferOffset
1357 Если (DispatchData.RecomputeTangents.DuplicatedIndices)
1359   Записывает в Parameters.DuplicatedIndices значение DispatchData.RecomputeTangents.DuplicatedIndices
1360   Записывает в Parameters.DuplicatedIndicesIndices значение DispatchData.RecomputeTangents.DuplicatedIndicesIndices
1363 Вызывает SetShaderParameters(RHICmdList, ComputeShader, ComputeShader.GetComputeShader(), Parameters)
1364 Вызывает DispatchComputeShader(RHICmdList, ComputeShader.GetShader(), FMath::DivideAndRoundUp(DispatchData.RecomputeTangents.NumTriangles, FRecomputeTangentsPerTriangleCS::ThreadGroupSizeX), 1, 1)
1365 Вызывает UnsetShaderUAVs(RHICmdList, ComputeShader, ComputeShader.GetComputeShader())
```

<a id="sym-1327126"></a>

## DECLARE_GPU_STAT

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1368 · prototype

```
DECLARE_GPU_STAT(GPUSkinCache)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-1327127"></a>

## FGPUSkinCache::TransitionBuffers

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1370 · function

```
void FGPUSkinCache::TransitionBuffers(FRHICommandList & RHICmdList,TArray<FSkinCacheRWBuffer * > & Buffers,ERHIAccess ToState)
```

AST · строки 1370–1398

```
1372 Если (!Buffers.IsEmpty())
1374   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TransitionBuffers)
1375   Объявляет — const uint32 NextTransitionFence = GetNextTransitionFence();
1377   Объявляет — TArray<FRHITransitionInfo, FConcurrentLinearArrayAllocator> UAVs;
1378   Вызывает UAVs.Reserve(Buffers.Num())
1380   Объявляет — FSkinCacheRWBuffer* LastBuffer = nullptr;
1381   Перебор — for (FSkinCacheRWBuffer* Buffer : Buffers)
1383     Если (!Buffer->UpdateFence(NextTransitionFence))
1385       Переходит к следующей итерации — continue;
1388     Записывает в LastBuffer значение Buffer
1389     Если (EnumHasAnyFlags(ToState, ERHIAccess::UAVMask) || Buffer->AccessState != ToState)
1391       Вызывает UAVs.Add(Buffer->UpdateAccessState(ToState))
1396   Вызывает RHICmdList.Transition(MakeArrayView(UAVs.GetData(), UAVs.Num()), ERHITransitionCreateFlags::AllowDecayPipelines)
```

<a id="sym-1327128"></a>

## FGPUSkinCache::TransitionBufferUAVs

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1400 · function

```
void FGPUSkinCache::TransitionBufferUAVs(FRHICommandList & RHICmdList,TArray<FRHITransitionInfo,FConcurrentLinearArrayAllocator> & Transitions,const TArray<FSkinCacheRWBuffer * > & Buffers,TArray<FRHIUnorderedAccessView * > & OutUAVs)
```

AST · строки 1400–1425

```
1402 Если (!Buffers.IsEmpty() || !Transitions.IsEmpty())
1404   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TransitionBufferUAVs)
1405   Объявляет — const uint32 NextTransitionFence = GetNextTransitionFence();
1407   Объявляет — TArray<FRHITransitionInfo, FConcurrentLinearArrayAllocator> UAVs;
1408   Вызывает Transitions.Reserve(Buffers.Num())
1409   Вызывает OutUAVs.Reserve(Buffers.Num())
1411   Перебор — for (FSkinCacheRWBuffer* Buffer : Buffers)
1413     Если (!Buffer->UpdateFence(NextTransitionFence))
1415       Переходит к следующей итерации — continue;
1418     Вызывает Transitions.Add(Buffer->UpdateAccessState(ERHIAccess::UAVCompute))
1419     Вызывает OutUAVs.Add(Buffer->Buffer.UAV)
1423   Вызывает RHICmdList.Transition(MakeArrayView(Transitions.GetData(), Transitions.Num()), ERHITransitionCreateFlags::AllowDecayPipelines)
```

<a id="sym-1327129"></a>

## FGPUSkinCache::TransitionBufferUAVs

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1427 · function

```
void FGPUSkinCache::TransitionBufferUAVs(FRHICommandList & RHICmdList,const TArray<FSkinCacheRWBuffer * > & Buffers,TArray<FRHIUnorderedAccessView * > & OutUAVs)
```

AST · строки 1427–1431

```
1429 Объявляет — TArray<FRHITransitionInfo, FConcurrentLinearArrayAllocator> Transitions;
1430 Вызывает TransitionBufferUAVs(RHICmdList, Transitions, Buffers, OutUAVs)
```

<a id="sym-1327130"></a>

## FGPUSkinCache::GetDispatchPipeline

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1433 · function

```
ERHIPipeline FGPUSkinCache::GetDispatchPipeline(FRDGBuilder & GraphBuilder)
```

AST · строки 1433–1437

```
1436 Возвращает GSkinCacheAsyncCompute && GraphBuilder.IsAsyncComputeEnabled() ? ERHIPipeline::AsyncCompute : ERHIPipeline::Graphics
```

<a id="sym-1327131"></a>

## FGPUSkinCache::FTaskData::FTaskData

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1441 · function

```
FGPUSkinCache::FTaskData::FTaskData(FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform,ERHIPipeline InPipeline)
```

AST · строки 1441–1461

```
1442 Инициализирует — : Pipeline(InPipeline) , bAsyncCommandList(GraphBuilder.IsParallelSetupEnabled() && !GNumDispatchesToCapture)
1445 Если (DoesPlatformSupportDynamicMeshBounds(ShaderPlatform))
1447   Записывает в DynamicMeshBoundsBlackboardStruct значение &GraphBuilder.Blackboard.Create<FDynamicMeshBoundsBlackboardStruct>()
1450 Если (bAsyncCommandList)
1452   Записывает в RHICmdList значение new FRHICommandList
1454   Объявляет — FRHICommandListScopedPipeline ScopedPipeline(GraphBuilder.RHICmdList, Pipeline);
1455   Вызывает GraphBuilder.RHICmdList.QueueAsyncCommandListSubmit(RHICmdList)
1457 Иначе
1459   Записывает в RHICmdList значение &GraphBuilder.RHICmdList
```

<a id="sym-1327132"></a>

## FGPUSkinCache::FTaskData::Begin

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1463 · function

```
void FGPUSkinCache::FTaskData::Begin()
```

AST · строки 1463–1468

```
1465 Записывает в OriginalPipeline значение RHICmdList->SwitchPipeline(Pipeline)
1467 Вызывает RHICmdListScopedFence.Emplace(*RHICmdList)
```

<a id="sym-1327133"></a>

## FGPUSkinCache::FTaskData::End

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1470 · function

```
void FGPUSkinCache::FTaskData::End()
```

AST · строки 1470–1482

```
1472 Вызывает RHICmdListScopedFence.Reset()
1474 Если (bAsyncCommandList)
1476   Вызывает RHICmdList->FinishRecording()
1478 Иначе
1480   Вызывает RHICmdList->SwitchPipeline(OriginalPipeline)
```

<a id="sym-1327134"></a>

## FGPUSkinCache::Dispatch

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1519 · function

```
UE::Tasks::FTask FGPUSkinCache::Dispatch(FRDGBuilder & GraphBuilder,const UE::Tasks::FTask & PrerequisitesTask,ERHIPipeline InPipeline)
```

AST · строки 1519–1550

```
1521 Объявляет — FTaskData* TaskData = &GraphBuilder.Blackboard.Create<FTaskData>(GraphBuilder, GetFeatureLevelShaderPlatform(FeatureLevel), InPipeline);
1523 Записывает в TaskData->SetupTask значение GraphBuilder.AddSetupTask([this, TaskData] { TaskData->Begin(); DispatchPassSetup(*TaskData); }, PrerequisitesTask, UE::Tasks::ETaskPriority::High, TaskData->bAsyncCommandList)
1530 Вызывает GraphBuilder.AddSetupTask([this, TaskData] { FTaskTagScope TagScope(ETaskTag::EParallelRenderingThread); DispatchPassExecute(*TaskData); TaskData->End(); }, TaskData->SetupTask, UE::Tasks::ETaskPriority::BackgroundHigh, TaskData->bAsyncCommandList)
1538 Если (TaskData->Pipeline == ERHIPipeline::AsyncCompute)
1541   Вызывает GraphBuilder.SkipInitialAsyncComputeFence()
1543   Вызывает GraphBuilder.AddPostExecuteCallback([TaskData, &RHICmdList = GraphBuilder.RHICmdList] { checkf(TaskData->bWaitPassAdded, TEXT("FGPUSkinCache::AddAsyncComputeWait was never called!")); })
1549 Возвращает TaskData->SetupTask
```

<a id="sym-1327135"></a>

## FGPUSkinCache::Dispatch::__anonc2c1a84d0902

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1524 · function

```
FGPUSkinCache::Dispatch::__anonc2c1a84d0902
```

Лямбда AST · строки 1524–1528

```
1523 Захват лямбды — [this, TaskData]
1525 Вызывает TaskData->Begin()
1526 Вызывает DispatchPassSetup(*TaskData)
```

<a id="sym-1327136"></a>

## FGPUSkinCache::Dispatch::__anonc2c1a84d0a02

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1531 · function

```
FGPUSkinCache::Dispatch::__anonc2c1a84d0a02
```

Лямбда AST · строки 1531–1536

```
1530 Захват лямбды — [this, TaskData]
1532 Объявляет — FTaskTagScope TagScope(ETaskTag::EParallelRenderingThread);
1533 Вызывает DispatchPassExecute(*TaskData)
1534 Вызывает TaskData->End()
```

<a id="sym-1327137"></a>

## FGPUSkinCache::Dispatch::__anonc2c1a84d0b02

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1544 · function

```
FGPUSkinCache::Dispatch::__anonc2c1a84d0b02
```

Лямбда AST · строки 1544–1546

```
1543 Захват лямбды — [TaskData, &RHICmdList = GraphBuilder.RHICmdList]
1545 Вызывает checkf(TaskData->bWaitPassAdded, TEXT("FGPUSkinCache::AddAsyncComputeWait was never called!"))
```

<a id="sym-1327138"></a>

## FGPUSkinCache::AddAsyncComputeSignal

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1552 · function

```
void FGPUSkinCache::AddAsyncComputeSignal(FRDGBuilder & GraphBuilder)
```

AST · строки 1552–1564

```
1554 Объявляет — FTaskData* TaskData = GraphBuilder.Blackboard.GetMutable<FTaskData>();
1556 Если (TaskData && !TaskData->bSignalPassAdded && TaskData->Pipeline == ERHIPipeline::AsyncCompute)
1558   Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("GPUSkinCache_AsyncComputeSignal"), [] (FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.Transition({}, ERHIPipeline::Graphics, ERHIPipeline::AsyncCompute); })
1562   Записывает в TaskData->bSignalPassAdded значение true
```

<a id="sym-1327139"></a>

## FGPUSkinCache::AddAsyncComputeSignal::__anonc2c1a84d0c02

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1559 · function

```
FGPUSkinCache::AddAsyncComputeSignal::__anonc2c1a84d0c02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1559–1561

```
1558 Захват лямбды — []
1560 Вызывает RHICmdList.Transition({}, ERHIPipeline::Graphics, ERHIPipeline::AsyncCompute)
```

<a id="sym-1327140"></a>

## FGPUSkinCache::AddAsyncComputeWait

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1566 · function

```
void FGPUSkinCache::AddAsyncComputeWait(FRDGBuilder & GraphBuilder)
```

AST · строки 1566–1591

```
1568 Объявляет — FTaskData* TaskData = GraphBuilder.Blackboard.GetMutable<FTaskData>();
1570 Если (!TaskData)
1572   Завершает вызов без значения
1575 Если (TaskData->SetupTask.IsValid())
1577   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGPUSkinCache::EndDispatch)
1578   Вызывает TaskData->SetupTask.Wait()
1579   Записывает в TaskData->SetupTask значение {}
1582 Если (!TaskData->bWaitPassAdded && TaskData->Pipeline == ERHIPipeline::AsyncCompute)
1584   Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("GPUSkinCache_AsyncComputeWait"), [TaskData](FRDGAsyncTask, FRHICommandList& RHICmdList) { check(TaskData->AsyncComputeTransition); RHICmdList.EndTransition(TaskData->AsyncComputeTransition); })
1589   Записывает в TaskData->bWaitPassAdded значение true
```

<a id="sym-1327141"></a>

## FGPUSkinCache::AddAsyncComputeWait::__anonc2c1a84d0d02

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1585 · function

```
FGPUSkinCache::AddAsyncComputeWait::__anonc2c1a84d0d02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1585–1588

```
1584 Захват лямбды — [TaskData]
1586 Вызывает check(TaskData->AsyncComputeTransition)
1587 Вызывает RHICmdList.EndTransition(TaskData->AsyncComputeTransition)
```

<a id="sym-1327142"></a>

## FGPUSkinCache::DispatchPassSetup

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1593 · function

```
void FGPUSkinCache::DispatchPassSetup(FTaskData & TaskData)
```

AST · строки 1593–1767

```
1595 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGPUSkinCache::DispatchPassSetup)
1597 Объявляет — const int32 NumDispatches = BatchDispatches.Num();
1599 Объявляет — TBitArray<> SlotsToUpdateMask;
1601 Если (TaskData.DynamicMeshBoundsBlackboardStruct && DynamicMeshBoundsBuffer)
1603   Вызывает SlotsToUpdateMask.Init(false, DynamicMeshBoundsBuffer->GetNumSlotsAllocated())
1606 Вызывает TaskData.TangentDispatches.Reserve(NumDispatches)
1607 Вызывает TaskData.Transitions.FinalRead.Reserve(NumDispatches * NUM_BUFFERS)
1608 Вызывает TaskData.Transitions.Skinning.Write.Reserve(NumDispatches * NUM_BUFFERS)
1609 Вызывает TaskData.Transitions.RecomputeTangents.Read.Reserve(NumDispatches * 2)
1611 Если (GRecomputeTangentsParallelDispatch)
1613   Вызывает TaskData.Transitions.RecomputeTangents.Write.Reserve(NumDispatches)
1616 Объявляет — struct { int32 NumRayTracingDispatches = 0; int32 NumRayTracingBuffers = 0; int32 NumBuffers = 0; } Stats;
1624 Перебор — for (const FDispatchEntry& DispatchItem : BatchDispatches)
1626   Объявляет — FGPUSkinCacheEntry* Entry = DispatchItem.SkinCacheEntry;
1627   Записывает в Entry->bQueuedForDispatch значение false
1629   Объявляет — FGPUSkinCacheEntry::FSectionDispatchData& DispatchData = Entry->DispatchData[DispatchItem.Section];
1630   Записывает в DispatchData.DispatchFlags значение EGPUSkinCacheDispatchFlags::None
1631   Записывает в DispatchData.PreviousPositionBuffer значение nullptr
1632   Записывает в DispatchData.RevisionNumber значение 0
1634   Если (!SlotsToUpdateMask.IsEmpty() && DispatchData.DynamicBoundsOffset >= 0)
1636     Записывает в SlotsToUpdateMask[DispatchData.DynamicBoundsOffset] значение true
1639   Если (DispatchData.PositionTracker.Allocation->HasPreviousBuffer())
1641     Объявляет — const FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = DispatchData.SourceVertexFactory->GetShaderData();
1643     Объявляет — const FVertexBufferAndSRV& BoneBuffer = ShaderData.GetBoneBufferForReading(false);
1644     Объявляет — const uint32 CurrentRevision = ShaderData.GetRevisionNumber(false);
1645     Записывает в DispatchData.PositionBuffer значение DispatchData.PositionTracker.Find(BoneBuffer, CurrentRevision)
1647     Объявляет — const FVertexBufferAndSRV& PreviousBoneBuffer = ShaderData.GetBoneBufferForReading(true);
1648     Объявляет — const uint32 PreviousRevision = ShaderData.GetRevisionNumber(true);
1649     Записывает в DispatchData.PreviousPositionBuffer значение DispatchData.PositionTracker.Find(PreviousBoneBuffer, PreviousRevision)
1652     Если (!DispatchData.PositionBuffer || DispatchData.PositionBuffer == DispatchData.PreviousPositionBuffer)
1654       Записывает в DispatchData.PositionBuffer значение DispatchData.PositionTracker.AllocateUnused(BoneBuffer, CurrentRevision, DispatchData.PreviousPositionBuffer)
1655       Обновляет DispatchData.DispatchFlags операцией |= с EGPUSkinCacheDispatchFlags::Position
1657       Вызывает TaskData.Transitions.Skinning.Write.Emplace(DispatchData.PositionBuffer)
1658       Вызывает TaskData.Transitions.FinalRead.Emplace(DispatchData.PositionBuffer)
1661     Если (!DispatchData.PreviousPositionBuffer)
1663       Записывает в DispatchData.PreviousPositionBuffer значение DispatchData.PositionTracker.AllocateUnused(PreviousBoneBuffer, PreviousRevision, DispatchData.PositionBuffer)
1664       Обновляет DispatchData.DispatchFlags операцией |= с EGPUSkinCacheDispatchFlags::PositionPrevious
1666       Вызывает TaskData.Transitions.Skinning.Write.Emplace(DispatchData.PreviousPositionBuffer)
1667       Вызывает TaskData.Transitions.FinalRead.Emplace(DispatchData.PreviousPositionBuffer)
1670   Иначе
1672     Записывает в DispatchData.PositionBuffer значение &DispatchData.PositionTracker.Allocation->GetPositionBuffer()
1673     Обновляет DispatchData.DispatchFlags операцией |= с EGPUSkinCacheDispatchFlags::Position
1675     Вызывает TaskData.Transitions.Skinning.Write.Emplace(DispatchData.PositionBuffer)
1676     Вызывает TaskData.Transitions.FinalRead.Emplace(DispatchData.PositionBuffer)
1679   Вызывает check(DispatchData.PreviousPositionBuffer != DispatchData.PositionBuffer)
1681   Записывает в DispatchData.TangentBuffer значение DispatchData.PositionTracker.GetTangentBuffer()
1683   Если (EnumHasAnyFlags(DispatchData.DispatchFlags, EGPUSkinCacheDispatchFlags::Position))
1685     Если (DispatchData.RecomputeTangents.Section.bEnable)
1687       Обновляет DispatchData.DispatchFlags операцией |= с EGPUSkinCacheDispatchFlags::RecomputeTangents
1689       Записывает в DispatchData.RecomputeTangents.IntermediateAccumulatedTangentBuffer значение DispatchData.PositionTracker.GetIntermediateAccumulatedTangentBuffer()
1690       Вызывает check(DispatchData.RecomputeTangents.IntermediateAccumulatedTangentBuffer)
1698       Если (DispatchData.RecomputeTangents.Section.bBlendUsingVertexColor)
1700         Записывает в DispatchData.RecomputeTangents.IntermediateTangentBuffer значение DispatchData.PositionTracker.GetIntermediateTangentBuffer()
1701         Вызывает check(DispatchData.RecomputeTangents.IntermediateTangentBuffer)
1703         Вызывает TaskData.Transitions.Skinning.Write.Emplace(DispatchData.RecomputeTangents.IntermediateTangentBuffer)
1704         Вызывает TaskData.Transitions.RecomputeTangents.Read.Emplace(DispatchData.RecomputeTangents.IntermediateTangentBuffer)
1706       Иначе
1710         Вызывает TaskData.Transitions.RecomputeTangents.Read.Emplace(DispatchData.TangentBuffer)
1713       Вызывает TaskData.Transitions.RecomputeTangents.Read.Emplace(DispatchData.PositionBuffer)
1715       Если (GRecomputeTangentsParallelDispatch)
1717         Вызывает TaskData.Transitions.RecomputeTangents.Write.Add(DispatchData.GetIntermediateAccumulatedTangentBuffer())
1720       Вызывает TaskData.TangentDispatches.Emplace(DispatchItem)
1723     Вызывает TaskData.Transitions.Skinning.Write.Emplace(DispatchData.TangentBuffer)
1724     Вызывает TaskData.Transitions.FinalRead.Emplace(DispatchData.TangentBuffer)
1727   Объявляет — int32 NumBuffers = 0;
1728   Обновляет NumBuffers операцией += с DispatchData.PositionBuffer ? 1 : 0
1729   Обновляет NumBuffers операцией += с DispatchData.PreviousPositionBuffer ? 1 : 0
1730   Обновляет NumBuffers операцией += с DispatchData.TangentBuffer ? 1 : 0
1731   Обновляет NumBuffers операцией += с DispatchData.RecomputeTangents.IntermediateTangentBuffer ? 1 : 0
1732   Обновляет NumBuffers операцией += с DispatchData.RecomputeTangents.IntermediateAccumulatedTangentBuffer ? 1 : 0
1734   Обновляет Stats.NumBuffers операцией += с NumBuffers
1735   Обновляет Stats.NumRayTracingBuffers операцией += с Entry->Mode == EGPUSkinCacheEntryMode::RayTracing ? NumBuffers : 0
1736   Обновляет Stats.NumRayTracingDispatches операцией += с Entry->Mode == EGPUSkinCacheEntryMode::RayTracing ? 1 : 0
1739 Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinCache_NumBuffers, Stats.NumBuffers)
1740 Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinCache_NumRayTracingBuffers, Stats.NumRayTracingBuffers)
1741 Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinCache_NumRayTracingDispatches, Stats.NumRayTracingDispatches)
1742 Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinCache_NumDispatches, BatchDispatches.Num())
1744 Если (GSkinCachePrintMemorySummary > 0)
1746   Операция — GSkinCachePrintMemorySummary--
1747   Вызывает PrintMemorySummary()
1750 Ветка препроцессора — #if RHI_RAYTRACING
1751   Если (IsGPUSkinCacheRayTracingSupported(FeatureLevel) && IsRayTracingEnabled())
1753     Перебор — for (FGPUSkinCacheEntry* SkinCacheEntry : PendingProcessRTGeometryEntries)
1755       Вызывает ProcessRayTracingGeometryToUpdate(*TaskData.RHICmdList, SkinCacheEntry)
1759   Вызывает PendingProcessRTGeometryEntries.Reset()
1762 Если (TaskData.DynamicMeshBoundsBlackboardStruct && DynamicMeshBoundsBuffer)
1764   Записывает в TaskData.DynamicMeshBoundsBlackboardStruct->Parameters значение DynamicMeshBoundsBuffer->Update(*TaskData.RHICmdList, SlotsToUpdateMask)
1765   Записывает в TaskData.DynamicMeshBoundsBlackboardStruct->bInitialized значение true
```

<a id="sym-1327143"></a>

## FGPUSkinCache::DispatchPassExecute

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1769 · function

```
void FGPUSkinCache::DispatchPassExecute(FTaskData & TaskData)
```

AST · строки 1769–2048

```
1771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGPUSkinCache::DispatchPassExecute)
1773 Объявляет — const int32 BatchCount = BatchDispatches.Num();
1774 Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinCache_TotalNumChunks, BatchCount)
1775 Объявляет — FRHICommandList& RHICmdList = *TaskData.RHICmdList;
1777 Объявляет — bool bCapture = BatchCount > 0 && GNumDispatchesToCapture > 0;
1778 Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(bCapture, &RHICmdList);
1779 Обновляет GNumDispatchesToCapture операцией -= с bCapture ? 1 : 0
1780 Вызывает TaskData.SortedDispatches.Reserve(BatchCount)
1783 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildSortedDispatchList)
1785 Цикл — for (int32 BatchIndex = 0; BatchIndex < BatchCount; ++BatchIndex)
1787   Объявляет — FDispatchEntry& DispatchItem = BatchDispatches[BatchIndex];
1788   Объявляет — FGPUSkinCacheEntry* Entry = DispatchItem.SkinCacheEntry;
1789   Объявляет — FGPUSkinCacheEntry::FSectionDispatchData& DispatchData = Entry->DispatchData[DispatchItem.Section];
1791   Если (EnumHasAnyFlags(DispatchData.DispatchFlags, EGPUSkinCacheDispatchFlags::PositionPrevious | EGPUSkinCacheDispatchFlags::Position))
1793     Объявляет — FGPUSkinCacheCS::FPermutationDomain PermutationVector = FGPUSkinCacheCS::BuildPermutationVector(Entry->bUse16BitBoneWeight, Entry->bUse16BitBoneIndex, Entry->BoneInfluenceType, DispatchData.DeformationType);
1795     Объявляет — FSortedDispatchEntry SortedEntry;
1796     Записывает в SortedEntry.ShaderIndex значение PermutationVector.ToDimensionValueId()
1797     Записывает в SortedEntry.BatchIndex значение BatchIndex
1799     Вызывает TaskData.SortedDispatches.Add(SortedEntry)
1803 Вызывает Algo::Sort(TaskData.SortedDispatches, [](const FSortedDispatchEntry& A, const FSortedDispatchEntry& B) { if (A.ShaderIndex != B.ShaderIndex) { return A.ShaderIndex < B.ShaderIndex; } return A.BatchIndex < B.BatchIndex; })
1814 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateVertexFactoryDeclarations)
1816 Перебор — for (FDispatchEntry& DispatchItem : BatchDispatches)
1818   Вызывает DispatchItem.SkinCacheEntry->UpdateVertexFactoryDeclaration(*TaskData.RHICmdList, DispatchItem.Section)
1822 Объявляет — FRHIUnorderedAccessView* BoundsBufferUAV = DynamicMeshBoundsBuffer ? DynamicMeshBoundsBuffer->GetUAV() : nullptr;
1825 Объявляет — TArray<FRHITransitionInfo, FConcurrentLinearArrayAllocator> TransitionsInfos;
1826 Объявляет — const int32 NumToReserve = TaskData.Transitions.Skinning.Write.Num() + 1;
1828 Вызывает TransitionsInfos.Reserve(NumToReserve)
1829 Вызывает TaskData.Transitions.Skinning.Overlap.Reserve(NumToReserve)
1830 Если (BoundsBufferUAV)
1832   Вызывает TransitionsInfos.Emplace(BoundsBufferUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute)
1833   Вызывает TaskData.Transitions.Skinning.Overlap.Add(BoundsBufferUAV)
1836 Вызывает TransitionBufferUAVs(*TaskData.RHICmdList, TransitionsInfos, TaskData.Transitions.Skinning.Write, TaskData.Transitions.Skinning.Overlap)
1837 Вызывает RHICmdList.BeginUAVOverlap(TaskData.Transitions.Skinning.Overlap)
1841 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GPUSkinCache_UpdateSkinningBatches)
1842 Вызывает SCOPED_DRAW_EVENT(RHICmdList, GPUSkinCache_UpdateSkinningBatches)
1844 Объявляет — auto* GlobalShaderMap = GetGlobalShaderMap(GetFeatureLevel());
1846 Объявляет — int32 LastShaderIndex = -1;
1847 Объявляет — TShaderRef<FGPUSkinCacheCS> Shader;
1849 Объявляет — int32 SortedCount = TaskData.SortedDispatches.Num();
1850 Перебор — for (const FSortedDispatchEntry& SortedEntry : TaskData.SortedDispatches)
1852   Если (SortedEntry.ShaderIndex != LastShaderIndex)
1854     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChangeShader)
1856     Записывает в LastShaderIndex значение SortedEntry.ShaderIndex
1857     Записывает в Shader значение TShaderMapRef<FGPUSkinCacheCS>(GlobalShaderMap, FGPUSkinCacheCS::FPermutationDomain(SortedEntry.ShaderIndex))
1859     Вызывает check(Shader.IsValid())
1860     Вызывает SetComputePipelineState(RHICmdList, Shader.GetComputeShader())
1863   Объявляет — FDispatchEntry& DispatchEntry = BatchDispatches[SortedEntry.BatchIndex];
1864   Объявляет — FGPUSkinCacheEntry* Entry = DispatchEntry.SkinCacheEntry;
1865   Объявляет — FGPUSkinCacheEntry::FSectionDispatchData& DispatchData = Entry->DispatchData[DispatchEntry.Section];
1866   Объявляет — const FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = DispatchData.SourceVertexFactory->GetShaderData();
1868   Вызывает SCOPED_CONDITIONAL_DRAW_EVENTF(RHICmdList, SkinCacheDispatch, GetEmitDrawEvents(), TEXT("%sSkinning%d%d%d%d Mesh=%s LOD=%d Chunk=%d InStreamStart=%d OutStart=%d Vert=%d Morph=%d/%d") , RHI_BREADCRUMB_FORCE_STRING_LITERAL(Entry->Mode == EGPUSkinCacheEntryMode::RayTracing ? TEXT("[RT]") : TEXT("")) , (int32)Entry->bUse16BitBoneIndex , (int32)Entry->bUse16BitBoneWeight , (int32)Entry->BoneInfluenceType , (int32)DispatchData.DeformationType , GetSkeletalMeshObjectDebugName(Entry->GPUSkin) , Entry->LOD , DispatchData.SectionIndex , DispatchData.InputStreamStart , DispatchData.OutputStreamStart , DispatchData.NumVertices , Entry->MorphBuffer != 0 , DispatchData.MorphBufferOffset )
1884   Объявляет — uint32 VertexCountAlign64 = FMath::DivideAndRoundUp(DispatchData.NumVertices, (uint32)64);
1886   Объявляет — FSkinCacheRWBuffer* TangentBuffer = DispatchData.GetActiveTangentRWBuffer();
1887   Вызывает check(TangentBuffer)
1889   Объявляет — FGPUSkinCacheCS::FParameters Parameters;
1890   Записывает в Parameters.NumVertices значение DispatchData.NumVertices
1891   Записывает в Parameters.SkinCacheStart значение DispatchData.OutputStreamStart
1892   Записывает в Parameters.InputStreamStart значение DispatchData.InputStreamStart
1893   Записывает в Parameters.NumBoneInfluences значение DispatchData.NumBoneInfluences
1894   Записывает в Parameters.InputWeightIndexSize значение Entry->InputWeightIndexSize
1895   Записывает в Parameters.InputWeightStart значение DispatchData.InputWeightStart
1896   Записывает в Parameters.InputWeightStride значение Entry->InputWeightStride
1897   Записывает в Parameters.InputWeightStream значение Entry->InputWeightStreamSRV ? Entry->InputWeightStreamSRV : GNullVertexBuffer.VertexBufferSRV
1898   Записывает в Parameters.InputWeightLookupStream значение Entry->InputWeightLookupStreamSRV
1899   Записывает в Parameters.PositionInputBuffer значение DispatchData.PositionBufferSRV
1900   Записывает в Parameters.TangentInputBuffer значение DispatchData.TangentBufferSRV
1901   Записывает в Parameters.DynamicBoundsOffset значение DispatchData.DynamicBoundsOffset
1902   Записывает в Parameters.OutBoundsBufferUAV значение BoundsBufferUAV
1903   Записывает в Parameters.TangentBufferUAV значение TangentBuffer->Buffer.UAV
1905   Если (DispatchData.DeformationType == EGPUSkinDeformationType::Morph)
1907     Записывает в Parameters.MorphBuffer значение Entry->MorphBuffer
1908     Записывает в Parameters.MorphBufferOffset значение DispatchData.MorphBufferOffset
1910   Иначе
1910     Если (DispatchData.DeformationType == EGPUSkinDeformationType::Cloth)
1912       Записывает в Parameters.ClothBuffer значение Entry->ClothBuffer
1913       Записывает в Parameters.ClothPositionsAndNormalsBuffer значение DispatchData.ClothPositionsAndNormalsBuffer
1914       Записывает в Parameters.ClothBufferOffset значение DispatchData.ClothBufferOffset
1915       Записывает в Parameters.ClothBlendWeight значение DispatchData.ClothBlendWeight
1916       Записывает в Parameters.ClothToLocal значение DispatchData.ClothToLocal
1917       Записывает в Parameters.ClothNumInfluencesPerVertex значение DispatchData.ClothNumInfluencesPerVertex
1918       Записывает в Parameters.WorldScale значение DispatchData.ClothWorldScale
1921   Если (EnumHasAnyFlags(DispatchData.DispatchFlags, EGPUSkinCacheDispatchFlags::PositionPrevious))
1923     Объявляет — const FVertexBufferAndSRV& PrevBoneBuffer = ShaderData.GetBoneBufferForReading(true);
1925     Записывает в Parameters.BoneMatrices значение PrevBoneBuffer.VertexBufferSRV
1926     Записывает в Parameters.PositionBufferUAV значение DispatchData.GetPreviousPositionRWBuffer()->Buffer.UAV
1928     Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinCache_TotalNumVertices, VertexCountAlign64 * 64)
1929     Вызывает SetShaderParameters(RHICmdList, Shader, Shader.GetComputeShader(), Parameters)
1930     Вызывает RHICmdList.DispatchComputeShader(VertexCountAlign64, 1, 1)
1933   Если (EnumHasAnyFlags(DispatchData.DispatchFlags, EGPUSkinCacheDispatchFlags::Position))
1935     Объявляет — const FVertexBufferAndSRV& BoneBuffer = ShaderData.GetBoneBufferForReading(false);
1937     Записывает в Parameters.BoneMatrices значение BoneBuffer.VertexBufferSRV
1938     Записывает в Parameters.PositionBufferUAV значение DispatchData.GetPositionRWBuffer()->Buffer.UAV
1940     Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinCache_TotalNumVertices, VertexCountAlign64 * 64)
1941     Вызывает SetShaderParameters(RHICmdList, Shader, Shader.GetComputeShader(), Parameters)
1942     Вызывает RHICmdList.DispatchComputeShader(VertexCountAlign64, 1, 1)
1945   Вызывает check(DispatchData.PreviousPositionBuffer != DispatchData.PositionBuffer)
1948 Если (Shader.IsValid())
1950   Вызывает UnsetShaderUAVs(RHICmdList, Shader, Shader.GetComputeShader())
1954 Вызывает RHICmdList.EndUAVOverlap(TaskData.Transitions.Skinning.Overlap)
1956 Если (!TaskData.Transitions.RecomputeTangents.Read.IsEmpty())
1958   Объявляет — TArray<FRHIUnorderedAccessView*> IntermediateAccumulatedTangentBuffersToOverlap;
1959   Вызывает TransitionBuffers(RHICmdList, TaskData.Transitions.RecomputeTangents.Read, ERHIAccess::SRVCompute)
1960   Вызывает TransitionBufferUAVs(RHICmdList, TaskData.Transitions.RecomputeTangents.Write, IntermediateAccumulatedTangentBuffersToOverlap)
1961   Вызывает RHICmdList.BeginUAVOverlap(IntermediateAccumulatedTangentBuffersToOverlap)
1964   Вызывает SCOPED_DRAW_EVENT(RHICmdList, GPUSkinCache_RecomputeTangentsBatches)
1965   Объявляет — FSkinCacheRWBuffer* StagingBuffer = nullptr;
1966   Объявляет — TArray<FSkinCacheRWBuffer*> TangentBuffers;
1968   Если (GRecomputeTangentsParallelDispatch)
1970     Вызывает TangentBuffers.Reserve(TaskData.TangentDispatches.Num())
1973   Перебор — for (const FDispatchEntry& DispatchItem : TaskData.TangentDispatches)
1975     Вызывает DispatchUpdateSkinTangentsTrianglePass(RHICmdList, DispatchItem.SkinCacheEntry, DispatchItem.Section, StagingBuffer)
1977     Если (GRecomputeTangentsParallelDispatch)
1979       Вызывает TangentBuffers.Add(DispatchItem.SkinCacheEntry->DispatchData[DispatchItem.Section].GetTangentRWBuffer())
1981     Иначе
1983       Вызывает DispatchUpdateSkinTangentsVertexPass(RHICmdList, DispatchItem.SkinCacheEntry, DispatchItem.Section, StagingBuffer)
1987   Если (GRecomputeTangentsParallelDispatch)
1989     Объявляет — TArray<FRHIUnorderedAccessView*> TangentBuffersToOverlap;
1990     Вызывает TransitionBuffers(RHICmdList, TaskData.Transitions.RecomputeTangents.Write, ERHIAccess::UAVCompute)
1991     Вызывает TransitionBufferUAVs(RHICmdList, TangentBuffers, TangentBuffersToOverlap)
1992     Вызывает RHICmdList.BeginUAVOverlap(TangentBuffersToOverlap)
1994     Перебор — for (const FDispatchEntry& DispatchItem : TaskData.TangentDispatches)
1996       Вызывает DispatchUpdateSkinTangentsVertexPass(RHICmdList, DispatchItem.SkinCacheEntry, DispatchItem.Section, StagingBuffer)
1999     Вызывает RHICmdList.EndUAVOverlap(TangentBuffersToOverlap)
2003   Вызывает RHICmdList.EndUAVOverlap(IntermediateAccumulatedTangentBuffersToOverlap)
2007 Объявляет — TArray<FRHITransitionInfo, FConcurrentLinearArrayAllocator> TransitionInfos;
2009 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TransitionAllToReadable)
2010 Объявляет — const uint32 NextTransitionFence = GetNextTransitionFence();
2011 Объявляет — const ERHIAccess ReadState = ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask;
2013 Вызывает TransitionInfos.Reserve(TaskData.Transitions.FinalRead.Num() + 1)
2014 Если (BoundsBufferUAV)
2016   Вызывает TransitionInfos.Emplace(BoundsBufferUAV, ERHIAccess::UAVCompute, ERHIAccess::SRVMask)
2019 Перебор — for (FSkinCacheRWBuffer* Buffer : TaskData.Transitions.FinalRead)
2021   Если (!Buffer->UpdateFence(NextTransitionFence))
2023     Переходит к следующей итерации — continue;
2026   Если (Buffer->AccessState != ReadState)
2028     Вызывает TransitionInfos.Add(Buffer->UpdateAccessState(ReadState))
2032 Если (TaskData.Pipeline == ERHIPipeline::Graphics)
2034   Вызывает RHICmdList.Transition(TransitionInfos, ERHIPipeline::Graphics, IsGPUSkinCacheRayTracingSupported(FeatureLevel) && !FRDGBuilder::IsImmediateMode() ? ERHIPipeline::All : ERHIPipeline::Graphics)
2036 Иначе
2039   Вызывает check(TaskData.Pipeline == ERHIPipeline::AsyncCompute)
2040   Записывает в TaskData.AsyncComputeTransition значение RHICreateTransition({ ERHIPipeline::AsyncCompute, ERHIPipeline::All, ERHITransitionCreateFlags::None, TransitionInfos })
2041   Вызывает RHICmdList.BeginTransition(TaskData.AsyncComputeTransition)
2042   Вызывает RHICmdList.EndTransition(TaskData.AsyncComputeTransition)
2043   Вызывает RHICmdList.SetTrackedAccess(TransitionInfos, ERHIPipeline::All)
2047 Вызывает BatchDispatches.Reset()
```

<a id="sym-1327144"></a>

## FGPUSkinCache::DispatchPassExecute::__anonc2c1a84d0f02

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 1804 · function

```
FGPUSkinCache::DispatchPassExecute::__anonc2c1a84d0f02(const FSortedDispatchEntry& A, const FSortedDispatchEntry& B)
```

Лямбда AST · строки 1804–1810

```
1803 Захват лямбды — []
1805 Если (A.ShaderIndex != B.ShaderIndex)
1807   Возвращает A.ShaderIndex < B.ShaderIndex
1809 Возвращает A.BatchIndex < B.BatchIndex
```

<a id="sym-1327145"></a>

## FGPUSkinCache::ProcessEntry

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2050 · function

```
void FGPUSkinCache::ProcessEntry(FRHICommandList & RHICmdList,const FProcessEntryInputs & Inputs,FGPUSkinCacheEntry * & InOutEntry)
```

AST · строки 2050–2307

```
2052 Если (FlushCounter < GGPUSkinCacheFlushCounter)
2054   Записывает в FlushCounter значение GGPUSkinCacheFlushCounter
2055   Вызывает InvalidateAllEntries()
2058 Вызывает INC_DWORD_STAT(STAT_GPUSkinCache_NumSectionsProcessed)
2060 Объявляет — FSkeletalMeshRenderData& SkelMeshRenderData = Inputs.Skin->GetSkeletalMeshRenderData();
2061 Объявляет — FSkeletalMeshLODRenderData& LodData = SkelMeshRenderData.LODRenderData[Inputs.LODIndex];
2063 Объявляет — const int32 DynamicBoundsStartOffset = Inputs.Skin->GetDynamicBoundsStartOffset(Inputs.LODIndex);
2066 Если (InOutEntry && !InOutEntry->IsValid(Inputs.Skin, Inputs.LODIndex))
2068   Вызывает Release(InOutEntry)
2069   Записывает в InOutEntry значение nullptr
2072 Объявляет — const bool bSetupSections = !InOutEntry || !InOutEntry->IsTargetVertexFactoryValid(Inputs.TargetVertexFactory);
2074 Объявляет — EGPUSkinCacheBufferBits BufferBits = EGPUSkinCacheBufferBits::None;
2077 Объявляет — TArray<FGPUSkinCacheEntry::FRecomputeTangentSection, TInlineAllocator<16>> RecomputeTangentSections;
2078 Объявляет — uint32 IntermediateAccumulatedTangentBufferSize = 0;
2080 Если (bSetupSections)
2082   Если (Inputs.Mode == EGPUSkinCacheEntryMode::Raster)
2084     Объявляет — const int32 SkinCacheRecomputeTangents = GetGPUSkinCacheRecomputeTangentsMode(FeatureLevel);
2085     Если (SkinCacheRecomputeTangents > 0)
2087       Вызывает RecomputeTangentSections.Reserve(LodData.RenderSections.Num())
2089       Цикл — for (int32 Index = 0; Index < LodData.RenderSections.Num(); ++Index)
2091         Объявляет — FGPUSkinCacheEntry::FRecomputeTangentSection& RecomputeTangentSection = RecomputeTangentSections.Emplace_GetRef();
2093         Объявляет — const FSkelMeshRenderSection& RenderSection = LodData.RenderSections[Index];
2094         Если (LodData.MultiSizeIndexContainer.GetIndexBuffer() && (SkinCacheRecomputeTangents == 1 || RenderSection.bRecomputeTangent))
2096           Записывает в RecomputeTangentSection.bEnable значение true
2097           Записывает в RecomputeTangentSection.IntermediateBufferOffset значение IntermediateAccumulatedTangentBufferSize
2098           Обновляет IntermediateAccumulatedTangentBufferSize операцией += с RenderSection.GetNumVertices()
2102           Если (RenderSection.RecomputeTangentsVertexMaskChannel < ESkinVertexColorChannel::None)
2104             Обновляет BufferBits операцией |= с EGPUSkinCacheBufferBits::IntermediateTangents
2105             Записывает в RecomputeTangentSection.bBlendUsingVertexColor значение true
2111     Обновляет BufferBits операцией |= с EGPUSkinCacheBufferBits::PositionPrevious
2116 Объявляет — const bool bRecreating = InOutEntry && Inputs.bRecreating;
2119 Если (!InOutEntry)
2123   Вызывает check(!EnumHasAnyFlags(BufferBits, EGPUSkinCacheBufferBits::IntermediateTangents) || IntermediateAccumulatedTangentBufferSize > 0)
2125   Объявляет — FRWBuffersAllocationInitializer Initializer { .BufferBits = BufferBits , .NumVertices = Inputs.TargetVertexFactory->GetNumVertices() , .IntermediateAccumulatedTangentsSize = IntermediateAccumulatedTangentBufferSize };
2133   Если (IsOpenGLPlatform(GMaxRHIShaderPlatform))
2135     Записывает в Initializer.TangentFormat значение PF_R16G16B16A16_SINT
2137   Иначе
2137     Если (GPixelFormats[Inputs.TargetVertexFactory->GetTangentFormat()].BlockBytes == 4)
2139       Записывает в Initializer.TangentFormat значение PF_R8G8B8A8_SNORM
2141     Иначе
2143       Записывает в Initializer.TangentFormat значение PF_R16G16B16A16_SNORM
2146   Объявляет — const uint32 BufferSize = Initializer.GetBufferSize();
2147   Обновляет UsedMemoryInBytes операцией += с BufferSize
2148   Вызывает INC_MEMORY_STAT_BY(STAT_GPUSkinCache_TotalMemUsed, BufferSize)
2150   Объявляет — FRWBuffersAllocation* BufferAllocation = new FRWBuffersAllocation(RHICmdList, Initializer, Inputs.Skin->GetAssetPathName(Inputs.LODIndex));
2151   Вызывает Allocations.Add(BufferAllocation)
2153   Записывает в InOutEntry значение new FGPUSkinCacheEntry(this, Inputs.Skin, BufferAllocation, Inputs.LODIndex, Inputs.Mode)
2154   Записывает в InOutEntry->GPUSkin значение Inputs.Skin
2155   Вызывает Entries.Add(InOutEntry)
2158 Перебор — for (const FProcessEntrySection& Section : Inputs.Sections)
2160   Объявляет — const int32 SectionIndex = Section.SectionIndex;
2162   Если (bSetupSections)
2164     Объявляет — FGPUSkinCacheEntry::FRecomputeTangentSection RecomputeTangentSection;
2166     Если (!RecomputeTangentSections.IsEmpty())
2168       Записывает в RecomputeTangentSection значение RecomputeTangentSections[SectionIndex]
2171     Вызывает InOutEntry->SetupSection( SectionIndex, Section.Section, Section.SourceVertexFactory, RecomputeTangentSection, DynamicBoundsStartOffset >= 0 ? DynamicBoundsStartOffset + SectionIndex : -1)
2179   Объявляет — FGPUSkinCacheEntry::FSectionDispatchData& SectionDispatchData = InOutEntry->DispatchData[SectionIndex];
2181   Записывает в SectionDispatchData.DeformationType значение EGPUSkinDeformationType::Default
2183   Если (Inputs.MorphVertexBuffer && Inputs.MorphVertexBuffer->SectionIds.Contains(SectionIndex))
2185     Записывает в InOutEntry->MorphBuffer значение Inputs.MorphVertexBuffer->GetSRV()
2186     Вызывает check(InOutEntry->MorphBuffer)
2188     Записывает в SectionDispatchData.MorphBufferOffset значение Section.Section->BaseVertexIndex
2189     Записывает в SectionDispatchData.DeformationType значение EGPUSkinDeformationType::Morph
2192   Если (Inputs.ClothVertexBuffer && Section.ClothSimulationData)
2194     Записывает в InOutEntry->ClothBuffer значение Inputs.ClothVertexBuffer->GetSRV()
2195     Вызывает check(InOutEntry->ClothBuffer)
2197     Объявляет — FVertexBufferAndSRV ClothPositionAndNormalsBuffer;
2198     Объявляет — TSkeletalMeshVertexData<FVector3f> VertexAndNormalData(true);
2199     Объявляет — const FClothSimulData* ClothSimulationData = Section.ClothSimulationData;
2201     Если (!ClothSimulationData->Positions.IsEmpty())
2203       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupCloth)
2206       Объявляет — const uint32 NumWrapDeformerWeights = SectionDispatchData.Section->ClothMappingDataLODs.Num() ? SectionDispatchData.Section->ClothMappingDataLODs[0].Num() : 0;
2207       Вызывает check(NumWrapDeformerWeights % SectionDispatchData.NumVertices == 0)
2208       Записывает в SectionDispatchData.ClothNumInfluencesPerVertex значение NumWrapDeformerWeights / SectionDispatchData.NumVertices
2210       Вызывает check(ClothSimulationData->Positions.Num() == ClothSimulationData->Normals.Num())
2211       Вызывает VertexAndNormalData.ResizeBuffer(2 * ClothSimulationData->Positions.Num())
2213       Если (SectionIndex < Inputs.ClothVertexBuffer->GetClothIndexMapping().Num())
2215         Вызывает check(ClothSimulationData->LODIndex != INDEX_NONE && ClothSimulationData->LODIndex <= Inputs.LODIndex)
2217         Объявляет — const FClothBufferIndexMapping& ClothBufferIndexMapping = Inputs.ClothVertexBuffer->GetClothIndexMapping()[SectionIndex];
2218         Объявляет — const uint32 ClothLODBias = static_cast<uint32>(Inputs.LODIndex - ClothSimulationData->LODIndex);
2219         Объявляет — const uint32 ClothBufferOffset = ClothBufferIndexMapping.MappingOffset + ClothBufferIndexMapping.LODBiasStride * ClothLODBias;
2222         Объявляет — const uint32 NumVertices = SectionDispatchData.NumVertices;
2223         Объявляет — const uint32 NumInfluences = NumVertices ? ClothBufferIndexMapping.LODBiasStride / NumVertices : 1;
2225         Записывает в SectionDispatchData.ClothBufferOffset значение ClothBufferOffset + (NumVertices * NumInfluences) <= Inputs.ClothVertexBuffer->GetNumVertices() // If the offset is valid, set the calculated LODBias offset ? ClothBufferOffset // Otherwise fallback to a 0 ClothLODBias to prevent from reading pass the buffer (but still raytrace broken shadows/reflections/etc.) : ClothBufferIndexMapping.MappingOffset
2233       Объявляет — const uint32 Stride = VertexAndNormalData.GetStride();
2234       Объявляет — FVector3f* Data = reinterpret_cast<FVector3f*>(VertexAndNormalData.GetDataPointer());
2236       Вызывает check(Stride * VertexAndNormalData.GetNumVertices() == sizeof(FVector3f) * 2 * ClothSimulationData->Positions.Num())
2238       Цикл — for (int32 Index = 0; Index < ClothSimulationData->Positions.Num(); ++Index)
2240         Записывает в *(Data + Index * 2) значение ClothSimulationData->Positions[Index]
2241         Записывает в *(Data + Index * 2 + 1) значение ClothSimulationData->Normals[Index]
2245       Объявляет — FResourceArrayInterface* ResourceArray = VertexAndNormalData.GetResourceArray();
2247       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("ClothPositionAndNormalsBuffer"), ResourceArray->GetResourceDataSize()) .AddUsage(BUF_Static | BUF_ShaderResource) .SetInitActionResourceArray(ResourceArray) .DetermineInitialState();
2253       Записывает в ClothPositionAndNormalsBuffer.VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
2254       Записывает в ClothPositionAndNormalsBuffer.VertexBufferSRV значение RHICmdList.CreateShaderResourceView( ClothPositionAndNormalsBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_G32R32F))
2260       Записывает в SectionDispatchData.ClothPositionsAndNormalsBuffer значение ClothPositionAndNormalsBuffer.VertexBufferSRV
2261       Записывает в SectionDispatchData.DeformationType значение EGPUSkinDeformationType::Cloth
2263     Иначе
2265       Вызывает UE_LOGF(LogSkinCache, Error, "Cloth sim data is missing on mesh %ls", *GetSkeletalMeshObjectName(Inputs.Skin))
2268     Записывает в SectionDispatchData.ClothToLocal значение Section.ClothToLocal
2269     Записывает в SectionDispatchData.ClothBlendWeight значение Inputs.ClothBlendWeight
2270     Записывает в SectionDispatchData.ClothWorldScale значение Inputs.ClothWorldScale
2275   Если (bRecreating && Inputs.Mode == EGPUSkinCacheEntryMode::Raster)
2277     Объявляет — const FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = Section.SourceVertexFactory->GetShaderData();
2279     Если (ShaderData.HasBoneBufferForReading(true))
2281       Вызывает SectionDispatchData.PositionTracker.UpdatePreviousBoneBuffer(ShaderData.GetBoneBufferForReading(true), ShaderData.GetRevisionNumber(true))
2286   Если (SectionDispatchData.RevisionNumber != 0)
2288     Записывает в SectionDispatchData.RevisionNumber значение FMath::Max(InOutEntry->DispatchData[SectionIndex].RevisionNumber, Inputs.CurrentRevisionNumber)
2290   Иначе
2292     Записывает в SectionDispatchData.RevisionNumber значение Inputs.CurrentRevisionNumber
2293     Вызывает BatchDispatches.Add({ InOutEntry, uint32(SectionIndex) })
2297 Записывает в InOutEntry->TargetVertexFactory значение Inputs.TargetVertexFactory
2298 Записывает в InOutEntry->bQueuedForDispatch значение true
2300 Ветка препроцессора — #if RHI_RAYTRACING
2301   Если (!Inputs.Skin->ShouldUseSeparateSkinCacheEntryForRayTracing() || Inputs.Mode == EGPUSkinCacheEntryMode::RayTracing)
2304     Вызывает PendingProcessRTGeometryEntries.Add(InOutEntry)
```

<a id="sym-1327146"></a>

## FGPUSkinCache::IsGPUSkinCacheEnabled

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2309 · function

```
bool FGPUSkinCache::IsGPUSkinCacheEnabled(ERHIFeatureLevel::Type FeatureLevel)
```

AST с фрагментами · строки 2309–2316

```
2312 Объявляет — const EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(FeatureLevel);
2313 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (GEnableGPUSkinCache > 0 || !AreInlineSkinningShadersEnabled(ShaderPlatform)) && IsGPUSkinCacheAvailable(ShaderPlatform);
2315 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1327147"></a>

## FGPUSkinCache::GetGPUSkinCacheRecomputeTangentsMode

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2318 · function

```
int32 FGPUSkinCache::GetGPUSkinCacheRecomputeTangentsMode(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 2318–2321

```
2320 Возвращает IsGPUSkinCacheEnabled(FeatureLevel) ? GSkinCacheRecomputeTangents : 0
```

<a id="sym-1327148"></a>

## FGPUSkinCache::IsGPUSkinCacheRayTracingSupported

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2323 · function

```
bool FGPUSkinCache::IsGPUSkinCacheRayTracingSupported(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 2323–2332

```
2325 Ветка препроцессора — #if RHI_RAYTRACING
2326   Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.Geometry.SupportSkeletalMeshes"));
2327   Объявляет — static const bool SupportSkeletalMeshes = CVar->GetInt() != 0;
2328   Возвращает IsRayTracingAllowed() && SupportSkeletalMeshes && IsGPUSkinCacheEnabled(FeatureLevel)
2329   Ветка препроцессора — #else
2330     Возвращает false
```

<a id="sym-1327149"></a>

## FGPUSkinCache::ProcessRayTracingGeometryToUpdate

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2336 · function

```
void FGPUSkinCache::ProcessRayTracingGeometryToUpdate(FRHICommandList & RHICmdList,FGPUSkinCacheEntry * SkinCacheEntry)
```

AST · строки 2336–2352

```
2338 Вызывает check(IsGPUSkinCacheRayTracingSupported(FeatureLevel) && IsRayTracingEnabled())
2340 Если (SkinCacheEntry && SkinCacheEntry->GPUSkin && SkinCacheEntry->GPUSkin->bSupportRayTracing)
2342   Объявляет — TArray<FBufferRHIRef> VertexBuffers;
2343   Вызывает SkinCacheEntry->GetRayTracingSegmentVertexBuffers(VertexBuffers)
2345   Объявляет — const int32 LODIndex = SkinCacheEntry->LOD;
2346   Объявляет — FSkeletalMeshRenderData& SkelMeshRenderData = SkinCacheEntry->GPUSkin->GetSkeletalMeshRenderData();
2347   Вызывает check(LODIndex < SkelMeshRenderData.LODRenderData.Num())
2348   Объявляет — FSkeletalMeshLODRenderData& LODModel = SkelMeshRenderData.LODRenderData[LODIndex];
2350   Вызывает SkinCacheEntry->GPUSkin->UpdateRayTracingGeometry(RHICmdList, LODModel, LODIndex, VertexBuffers)
```

<a id="sym-1327150"></a>

## FGPUSkinCache::Dequeue

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2356 · function

```
void FGPUSkinCache::Dequeue(FGPUSkinCacheEntry * SkinCacheEntry)
```

AST · строки 2356–2391

```
2358 Если (!SkinCacheEntry)
2360   Завершает вызов без значения
2363 Объявляет — FGPUSkinCache* SkinCache = SkinCacheEntry->SkinCache;
2364 Вызывает checkf(SkinCache, TEXT("Attempting to dequeue a skin cache entry not linked to a parent skin cache"))
2366 Вызывает SkinCache->PendingProcessRTGeometryEntries.Remove(SkinCacheEntry)
2368 Если (SkinCacheEntry->bQueuedForDispatch)
2370   Цикл — for (int32 Index = 0; Index < SkinCache->BatchDispatches.Num(); )
2372     Объявляет — FDispatchEntry& Dispatch = SkinCache->BatchDispatches[Index];
2374     Если (Dispatch.SkinCacheEntry == SkinCacheEntry)
2377       Записывает в SkinCacheEntry->DispatchData[Dispatch.Section].RevisionNumber значение 0
2379       Вызывает SkinCache->BatchDispatches.RemoveAtSwap(Index)
2383     Иначе
2385       Операция — ++Index
2389   Записывает в SkinCacheEntry->bQueuedForDispatch значение false
```

<a id="sym-1327151"></a>

## FGPUSkinCache::Release

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2393 · function

```
void FGPUSkinCache::Release(FGPUSkinCacheEntry * & SkinCacheEntry)
```

AST · строки 2393–2402

```
2395 Если (SkinCacheEntry)
2397   Вызывает Dequeue(SkinCacheEntry)
2399   Вызывает ReleaseSkinCacheEntry(SkinCacheEntry)
2400   Записывает в SkinCacheEntry значение nullptr
```

<a id="sym-1327152"></a>

## FGPUSkinCache::ReleaseSkinCacheEntry

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2404 · function

```
void FGPUSkinCache::ReleaseSkinCacheEntry(FGPUSkinCacheEntry * SkinCacheEntry)
```

AST · строки 2404–2424

```
2406 Объявляет — FGPUSkinCache* SkinCache = SkinCacheEntry->SkinCache;
2408 Объявляет — FRWBuffersAllocation* PositionAllocation = SkinCacheEntry->PositionAllocation;
2409 Если (PositionAllocation)
2411   Объявляет — uint32 BufferSize = PositionAllocation->GetBufferSize();
2412   Обновляет SkinCache->UsedMemoryInBytes операцией -= с BufferSize
2413   Вызывает DEC_MEMORY_STAT_BY(STAT_GPUSkinCache_TotalMemUsed, BufferSize)
2415   Вызывает SkinCache->Allocations.Remove(PositionAllocation)
2417   Операция — delete PositionAllocation
2419   Записывает в SkinCacheEntry->PositionAllocation значение nullptr
2422 Вызывает SkinCache->Entries.RemoveSingleSwap(SkinCacheEntry, EAllowShrinking::No)
2423 Операция — delete SkinCacheEntry
```

<a id="sym-1327153"></a>

## FGPUSkinCache::IsEntryValid

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2426 · function

```
bool FGPUSkinCache::IsEntryValid(FGPUSkinCacheEntry * SkinCacheEntry,int32 Section)
```

AST · строки 2426–2429

```
2428 Возвращает SkinCacheEntry && SkinCacheEntry->IsSectionValid(Section)
```

<a id="sym-1327154"></a>

## FGPUSkinCache::InvalidateAllEntries

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2431 · function

```
void FGPUSkinCache::InvalidateAllEntries()
```

AST · строки 2431–2444

```
2433 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
2435   Записывает в Entries[Index]->LOD значение -1
2438 Цикл — for (int32 Index = 0; Index < StagingBuffers.Num(); ++Index)
2440   Вызывает StagingBuffers[Index].Release()
2442 Вызывает StagingBuffers.SetNum(0, EAllowShrinking::No)
2443 Вызывает SET_MEMORY_STAT(STAT_GPUSkinCache_TangentsIntermediateMemUsed, 0)
```

<a id="sym-1327155"></a>

## FGPUSkinCache::GetPositionBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2446 · function

```
FRWBuffer * FGPUSkinCache::GetPositionBuffer(FRDGBuilder & GraphBuilder,FGPUSkinCacheEntry const * Entry,uint32 SectionIndex)
```

AST · строки 2446–2455

```
2448 Если (Entry)
2450   Объявляет — FGPUSkinCacheEntry::FSectionDispatchData const& DispatchData = Entry->GetDispatchData()[SectionIndex];
2451   Объявляет — FSkinCacheRWBuffer* SkinCacheRWBuffer = DispatchData.PositionBuffer;
2452   Возвращает SkinCacheRWBuffer != nullptr ? &SkinCacheRWBuffer->Buffer : nullptr
2454 Возвращает nullptr
```

<a id="sym-1327156"></a>

## FGPUSkinCache::GetPreviousPositionBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2457 · function

```
FRWBuffer * FGPUSkinCache::GetPreviousPositionBuffer(FRDGBuilder & GraphBuilder,FGPUSkinCacheEntry const * Entry,uint32 SectionIndex)
```

AST · строки 2457–2466

```
2459 Если (Entry)
2461   Объявляет — FGPUSkinCacheEntry::FSectionDispatchData const& DispatchData = Entry->GetDispatchData()[SectionIndex];
2462   Объявляет — FSkinCacheRWBuffer* SkinCacheRWBuffer = DispatchData.PreviousPositionBuffer;
2463   Возвращает SkinCacheRWBuffer != nullptr ? &SkinCacheRWBuffer->Buffer : nullptr
2465 Возвращает nullptr
```

<a id="sym-1327157"></a>

## FGPUSkinCache::GetTangentBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2468 · function

```
FRWBuffer * FGPUSkinCache::GetTangentBuffer(FRDGBuilder & GraphBuilder,FGPUSkinCacheEntry const * Entry,uint32 SectionIndex)
```

AST · строки 2468–2477

```
2470 Если (Entry)
2472   Объявляет — FGPUSkinCacheEntry::FSectionDispatchData const& DispatchData = Entry->GetDispatchData()[SectionIndex];
2473   Объявляет — FSkinCacheRWBuffer* SkinCacheRWBuffer = DispatchData.TangentBuffer;
2474   Возвращает SkinCacheRWBuffer != nullptr ? &SkinCacheRWBuffer->Buffer : nullptr
2476 Возвращает nullptr
```

<a id="sym-1327158"></a>

## FGPUSkinCache::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2479 · function

```
void FGPUSkinCache::UpdateSkinWeightBuffer(FGPUSkinCacheEntry * Entry)
```

AST · строки 2479–2490

```
2481 Если (Entry)
2486   Вызывает FGPUSkinCache::Dequeue(Entry)
2488   Вызывает Entry->UpdateSkinWeightBuffer()
```

<a id="sym-1327159"></a>

## FGPUSkinCache::SetEntryGPUSkin

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2492 · function

```
void FGPUSkinCache::SetEntryGPUSkin(FGPUSkinCacheEntry * Entry,FSkeletalMeshObject * Skin)
```

AST · строки 2492–2507

```
2494 Если (Entry)
2501   Вызывает FGPUSkinCache::Dequeue(Entry)
2504   Записывает в Entry->TargetVertexFactory значение nullptr
2505   Записывает в Entry->GPUSkin значение Skin
```

<a id="sym-1327160"></a>

## FGPUSkinCache::OnCVarUpdate

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2509 · function

```
void FGPUSkinCache::OnCVarUpdate()
```

AST · строки 2509–2531

```
2511 Если (GSkinCacheRecomputeTangents == 1 && GStoreDuplicatedVerticesForRecomputeTangents == 0)
2513   Вызывает UE_LOGF(LogSkinCache, Warning, "r.SkinCache.RecomputeTangents is set to 1 to update all skinned objects but duplicated vertices are not are not always stored. Set r.SkinCache.RecomputeTangents to 2 or r.SkinCache.StoreDuplicatedVerticesForRecomputeTangents to 1.")
2516 Вызывает ENQUEUE_RENDER_COMMAND(DoEnableSkinCaching)(UE::RenderCommandPipe::SkeletalMesh, [](FRHICommandList& RHICmdList) { ++GGPUSkinCacheFlushCounter; })
2521 Объявляет — TArray<UActorComponent*> Components;
2522 Перебор — for (USkinnedMeshComponent* Component : TObjectRange<USkinnedMeshComponent>())
2524   Если (Component->IsRegistered() && Component->IsRenderStateCreated())
2526     Вызывает Components.Emplace(Component)
2530 Объявляет — FGlobalComponentRecreateRenderStateContext Context(Components);
```

<a id="sym-1327161"></a>

## FGPUSkinCache::OnCVarUpdate::__anonc2c1a84d1002

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2517 · function

```
FGPUSkinCache::OnCVarUpdate::__anonc2c1a84d1002(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2517–2519

```
2516 Захват лямбды — []
2518 Операция — ++GGPUSkinCacheFlushCounter
```

<a id="sym-1327162"></a>

## FGPUSkinCache::PrintMemorySummary

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2533 · function

```
void FGPUSkinCache::PrintMemorySummary() const
```

AST · строки 2533–2590

```
2535 Вызывает UE_LOGF(LogSkinCache, Display, "======= Skin Cache Memory Usage Summary =======")
2537 Объявляет — uint64 TotalMemInBytes = 0;
2538 Цикл — for (int32 i = 0; i < Entries.Num(); ++i)
2540   Объявляет — FGPUSkinCacheEntry* Entry = Entries[i];
2541   Если (Entry)
2543     Объявляет — FString RecomputeTangentSections;
2545     Цикл — for (int32 DispatchIdx = 0; DispatchIdx < Entry->DispatchData.Num(); ++DispatchIdx)
2547       Объявляет — const FGPUSkinCacheEntry::FSectionDispatchData& Data = Entry->DispatchData[DispatchIdx];
2548       Если (Data.RecomputeTangents.IndexBuffer)
2550         Если (RecomputeTangentSections.IsEmpty())
2552           Записывает в RecomputeTangentSections значение TEXT("[Section]") + FString::FromInt(Data.SectionIndex)
2554         Иначе
2556           Записывает в RecomputeTangentSections значение RecomputeTangentSections + TEXT("/") + FString::FromInt(Data.SectionIndex)
2561     Если (RecomputeTangentSections.IsEmpty())
2563       Записывает в RecomputeTangentSections значение TEXT("Off")
2566     Объявляет — uint64 MemInBytes = Entry->PositionAllocation ? Entry->PositionAllocation->GetBufferSize() : 0;
2567     Объявляет — uint64 TangentsInBytes = (Entry->PositionAllocation && Entry->PositionAllocation->GetTangentBuffer()) ? Entry->PositionAllocation->GetTangentBuffer()->Buffer.NumBytes : 0;
2568     Объявляет — uint64 IntermediateTangentsInBytes = (Entry->PositionAllocation && Entry->PositionAllocation->GetIntermediateTangentBuffer()) ? Entry->PositionAllocation->GetIntermediateTangentBuffer()->Buffer.NumBytes : 0;
2569     Объявляет — uint64 IntermediateAccumulatedTangentsInBytes = (Entry->PositionAllocation && Entry->PositionAllocation->GetIntermediateAccumulatedTangentBuffer()) ? Entry->PositionAllocation->GetIntermediateAccumulatedTangentBuffer()->Buffer.NumBytes : 0;
2571     Вызывает UE_LOGF(LogSkinCache, Display, "   SkinCacheEntry_%d: %lsMesh=%ls, LOD=%d, RecomputeTangent=%ls, Mem=%.3fKB (Tangents=%.3fKB, InterTangents=%.3fKB, InterAccumTangents=%.3fKB)" , i , Entry->Mode == EGPUSkinCacheEntryMode::RayTracing ? TEXT("[RT]") : TEXT("") , *GetSkeletalMeshObjectName(Entry->GPUSkin) , Entry->LOD , *RecomputeTangentSections , MemInBytes / 1024.f , TangentsInBytes / 1024.f , IntermediateTangentsInBytes / 1024.f , IntermediateAccumulatedTangentsInBytes / 1024.f )
2583     Обновляет TotalMemInBytes операцией += с MemInBytes
2586 Вызывает ensure(TotalMemInBytes == UsedMemoryInBytes)
2588 Вызывает UE_LOGF(LogSkinCache, Display, "Used: %.3fMB", UsedMemoryInBytes / MBSize)
2589 Вызывает UE_LOGF(LogSkinCache, Display, "===============================================")
```

<a id="sym-1327163"></a>

## FGPUSkinCache::GetSkeletalMeshObjectName

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2592 · function

```
FString FGPUSkinCache::GetSkeletalMeshObjectName(const FSkeletalMeshObject * GPUSkin) const
```

AST · строки 2592–2602

```
2594 Объявляет — FString Name = "None";
2595 Если (GPUSkin)
2597   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2598     Записывает в Name значение GPUSkin->DebugName.ToString()
2601 Возвращает Name
```

<a id="sym-1327164"></a>

## FGPUSkinCache::GetSkeletalMeshObjectDebugName

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2604 · function

```
FDebugName FGPUSkinCache::GetSkeletalMeshObjectDebugName(const FSkeletalMeshObject * GPUSkin) const
```

AST · строки 2604–2610

```
2606 Если (!GPUSkin)
2607   Возвращает {}
2609 Возвращает GPUSkin->GetDebugName()
```

<a id="sym-1327165"></a>

## FGPUSkinCache::GetVisualizationDebugColor

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2612 · function

```
FColor FGPUSkinCache::GetVisualizationDebugColor(const FName & GPUSkinCacheVisualizationMode,FGPUSkinCacheEntry * Entry,FGPUSkinCacheEntry * RayTracingEntry,uint32 SectionIndex)
```

AST · строки 2612–2658

```
2614 Объявляет — const FGPUSkinCacheVisualizationData& VisualizationData = GetGPUSkinCacheVisualizationData();
2615 Если (VisualizationData.IsActive())
2618   Объявляет — FGPUSkinCacheVisualizationData::FModeType ModeType = VisualizationData.GetActiveModeType();
2620   Если (ModeType == FGPUSkinCacheVisualizationData::FModeType::Overview)
2622     Объявляет — bool bRecomputeTangent = Entry && Entry->DispatchData[SectionIndex].RecomputeTangents.IndexBuffer;
2623     Возвращает Entry ? (bRecomputeTangent ? GEngine->GPUSkinCacheVisualizationRecomputeTangentsColor.QuantizeRound() : GEngine->GPUSkinCacheVisualizationIncludedColor.QuantizeRound()) : GEngine->GPUSkinCacheVisualizationExcludedColor.QuantizeRound()
2627   Иначе
2627     Если (ModeType == FGPUSkinCacheVisualizationData::FModeType::Memory)
2629       Объявляет — uint64 MemoryInBytes = (Entry && Entry->PositionAllocation) ? Entry->PositionAllocation->GetBufferSize() : 0;
2630       Ветка препроцессора — #if RHI_RAYTRACING
2631         Если (RayTracingEntry && RayTracingEntry != Entry)
2634           Обновляет MemoryInBytes операцией += с RayTracingEntry->PositionAllocation ? RayTracingEntry->PositionAllocation->GetBufferSize() : 0
2637       Объявляет — float MemoryInMB = MemoryInBytes / MBSize;
2639       Возвращает MemoryInMB < GEngine->GPUSkinCacheVisualizationLowMemoryThresholdInMB ? GEngine->GPUSkinCacheVisualizationLowMemoryColor.QuantizeRound() : (MemoryInMB < GEngine->GPUSkinCacheVisualizationHighMemoryThresholdInMB ? GEngine->GPUSkinCacheVisualizationMidMemoryColor.QuantizeRound() : GEngine->GPUSkinCacheVisualizationHighMemoryColor.QuantizeRound())
2642     Иначе
2642       Если (ModeType == FGPUSkinCacheVisualizationData::FModeType::RayTracingLODOffset)
2644         Ветка препроцессора — #if RHI_RAYTRACING
2645           Объявляет — int32 LODOffset = (Entry && RayTracingEntry) ? (RayTracingEntry->LOD - Entry->LOD) : 0;
2646           Вызывает check (LODOffset >= 0)
2647           Объявляет — const TArray<FLinearColor>& VisualizationColors = GEngine->GPUSkinCacheVisualizationRayTracingLODOffsetColors;
2648           Если (VisualizationColors.Num() > 0)
2650             Объявляет — int32 Index = VisualizationColors.IsValidIndex(LODOffset) ? LODOffset : (VisualizationColors.Num()-1);
2651             Возвращает VisualizationColors[Index].QuantizeRound()
2657 Возвращает FColor::White
```

<a id="sym-1327166"></a>

## FGPUSkinCache::DrawVisualizationInfoText

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2660 · function

```
void FGPUSkinCache::DrawVisualizationInfoText(const FName & GPUSkinCacheVisualizationMode,FScreenMessageWriter & ScreenMessageWriter) const
```

AST · строки 2660–2704

```
2662 Объявляет — const FGPUSkinCacheVisualizationData& VisualizationData = GetGPUSkinCacheVisualizationData();
2663 Если (VisualizationData.IsActive())
2665   Объявляет — FGPUSkinCacheVisualizationData::FModeType ModeType = VisualizationData.GetActiveModeType();
2668   Объявляет — auto DrawText = [&ScreenMessageWriter](const FString& Message, const FColor& Color) { ScreenMessageWriter.DrawLine(FText::FromString(Message), 10, Color); };
2673   Если (ModeType == FGPUSkinCacheVisualizationData::FModeType::Overview)
2675     Вызывает DrawText(TEXT("Skin Cache Visualization - Overview"), FColor::White)
2676     Вызывает DrawText(TEXT("Non SK mesh"), FColor::White)
2677     Вызывает DrawText(TEXT("SK Skin Cache Excluded"), GEngine->GPUSkinCacheVisualizationExcludedColor.QuantizeRound())
2678     Вызывает DrawText(TEXT("SK Skin Cache Included"), GEngine->GPUSkinCacheVisualizationIncludedColor.QuantizeRound())
2679     Вызывает DrawText(TEXT("SK Recompute Tangent ON"), GEngine->GPUSkinCacheVisualizationRecomputeTangentsColor.QuantizeRound())
2681   Иначе
2681     Если (ModeType == FGPUSkinCacheVisualizationData::FModeType::Memory)
2683       Объявляет — float UsedMemoryInMB = UsedMemoryInBytes / MBSize;
2685       Объявляет — FString LowMemoryText = FString::Printf(TEXT("0 - %fMB"), GEngine->GPUSkinCacheVisualizationLowMemoryThresholdInMB);
2686       Вызывает DrawText(TEXT("Skin Cache Visualization - Memory"), FColor::White)
2687       Вызывает DrawText(FString::Printf(TEXT("Total Used: %.2fMB"), UsedMemoryInMB), FColor::White)
2688       Вызывает DrawText(FString::Printf(TEXT("Low: < %.2fMB"), GEngine->GPUSkinCacheVisualizationLowMemoryThresholdInMB), GEngine->GPUSkinCacheVisualizationLowMemoryColor.QuantizeRound())
2689       Вызывает DrawText(FString::Printf(TEXT("Mid: %.2f - %.2fMB"), GEngine->GPUSkinCacheVisualizationLowMemoryThresholdInMB, GEngine->GPUSkinCacheVisualizationHighMemoryThresholdInMB), GEngine->GPUSkinCacheVisualizationMidMemoryColor.QuantizeRound())
2690       Вызывает DrawText(FString::Printf(TEXT("High: > %.2fMB"), GEngine->GPUSkinCacheVisualizationHighMemoryThresholdInMB), GEngine->GPUSkinCacheVisualizationHighMemoryColor.QuantizeRound())
2692     Иначе
2692       Если (ModeType == FGPUSkinCacheVisualizationData::FModeType::RayTracingLODOffset)
2694         Ветка препроцессора — #if RHI_RAYTRACING
2695           Вызывает DrawText(TEXT("Skin Cache Visualization - RayTracingLODOffset"), FColor::White)
2696           Объявляет — const TArray<FLinearColor>& VisualizationColors = GEngine->GPUSkinCacheVisualizationRayTracingLODOffsetColors;
2697           Цикл — for (int32 i = 0; i < VisualizationColors.Num(); ++i)
2699             Вызывает DrawText(FString::Printf(TEXT("RT_LOD == Raster_LOD %s %d"), (i > 0 ? TEXT("+") : TEXT("")), i), VisualizationColors[i].QuantizeRound())
```

<a id="sym-1327167"></a>

## FGPUSkinCache::DrawVisualizationInfoText::__anonc2c1a84d1102

Source/Runtime/Engine/Private/GPUSkinCache.cpp, строка 2669 · function

```
FGPUSkinCache::DrawVisualizationInfoText::__anonc2c1a84d1102(const FString& Message, const FColor& Color)
```

Лямбда AST · строки 2669–2671

```
2668 Захват лямбды — [&ScreenMessageWriter]
2670 Вызывает ScreenMessageWriter.DrawLine(FText::FromString(Message), 10, Color)
```

<a id="sym-1327168"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGPUSkinCacheVisualization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1327169"></a>

## FGPUSkinCacheVisualizationData::Initialize

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 15 · function

```
void FGPUSkinCacheVisualizationData::Initialize()
```

AST · строки 15–46

```
17 Объявляет — UE::TScopeLock Lock(Mutex);
18 Если (!bIsInitialized)
21   Вызывает AddVisualizationMode( TEXT("Overview"), LOCTEXT("Overview", "Overview"), LOCTEXT("OverviewDesc", "Skin cache on/off, recompute tangents on/off"), FModeType::Overview)
27   Вызывает AddVisualizationMode( TEXT("Memory"), LOCTEXT("Memory", "Memory"), LOCTEXT("MemoryDesc", "Memory usage"), FModeType::Memory)
33   Если (IsRayTracingEnabled())
35     Вызывает AddVisualizationMode( TEXT("RayTracingLODOffset"), LOCTEXT("RayTracingLODOffset", "RayTracingLODOffset"), LOCTEXT("RayTracingLODOffsetDesc", "Ray Tracing LOD index offset from rasterization"), FModeType::RayTracingLODOffset)
42   Вызывает ConfigureConsoleCommand()
44   Записывает в bIsInitialized значение true
```

<a id="sym-1327170"></a>

## FGPUSkinCacheVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 48 · function

```
void FGPUSkinCacheVisualizationData::ConfigureConsoleCommand()
```

AST · строки 48–65

```
50 Объявляет — FString AvailableVisualizationModes;
51 Цикл — for (TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
53   Объявляет — const FModeRecord& Record = It.Value();
54   Обновляет AvailableVisualizationModes операцией += с FString::Printf(TEXT(" '%s' "), *Record.ModeString)
57 Записывает в ConsoleDocumentationVisualizationMode значение TEXT("Specifies which visualization mode to display:")
58 Обновляет ConsoleDocumentationVisualizationMode операцией += с AvailableVisualizationModes
60 Вызывает IConsoleManager::Get().RegisterConsoleVariable( GetVisualizeConsoleCommandName(), TEXT(""), *ConsoleDocumentationVisualizationMode, ECVF_Cheat)
```

<a id="sym-1327171"></a>

## FGPUSkinCacheVisualizationData::SetActiveMode

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 67 · function

```
void FGPUSkinCacheVisualizationData::SetActiveMode(FModeType ModeType,const FName & ModeName)
```

AST · строки 67–71

```
69 Записывает в ActiveVisualizationModeType значение ModeType
70 Записывает в ActiveVisualizationModeName значение ModeName
```

<a id="sym-1327172"></a>

## FGPUSkinCacheVisualizationData::IsActive

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 73 · function

```
bool FGPUSkinCacheVisualizationData::IsActive() const
```

AST · строки 73–86

```
75 Если (!IsInitialized())
77   Возвращает false
80 Если (GetActiveModeType() == FModeType::Num)
82   Возвращает false
85 Возвращает true
```

<a id="sym-1327173"></a>

## FGPUSkinCacheVisualizationData::Update

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 88 · function

```
bool FGPUSkinCacheVisualizationData::Update(const FName & InViewMode)
```

AST · строки 88–136

```
90 Объявляет — bool bForceShowFlag = false;
92 Если (IsInitialized())
94   Вызывает SetActiveMode(FModeType::Num, NAME_None)
97   Объявляет — static IConsoleVariable* ICVarVisualize = IConsoleManager::Get().FindConsoleVariable(GetVisualizeConsoleCommandName());
98   Если (ICVarVisualize)
100     Объявляет — const FString ConsoleVisualizationMode = ICVarVisualize->GetString();
101     Если (!ConsoleVisualizationMode.IsEmpty())
103       Если (ConsoleVisualizationMode == TEXT("off") || ConsoleVisualizationMode == TEXT("none"))
107       Иначе
109         Объявляет — const FName ModeName = FName(*ConsoleVisualizationMode);
110         Объявляет — const FModeType ModeType = GetModeType(ModeName);
111         Если (ModeType == FModeType::Num)
113           Вызывает UE_LOGF(LogGPUSkinCacheVisualization, Warning, "Unknown GPU Skin Cache visualization mode '%ls'", *ConsoleVisualizationMode)
115         Иначе
117           Вызывает SetActiveMode(ModeType, ModeName)
118           Записывает в bForceShowFlag значение true
125   Если (ActiveVisualizationModeType == FModeType::Num && InViewMode != NAME_None)
127     Объявляет — const FModeType ModeID = GetModeType(InViewMode);
128     Если (ModeID != FModeType::Num)
130       Вызывает SetActiveMode(ModeID, InViewMode)
135 Возвращает bForceShowFlag
```

<a id="sym-1327174"></a>

## FGPUSkinCacheVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 138 · function

```
void FGPUSkinCacheVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,const FModeType ModeType)
```

AST · строки 138–153

```
145 Объявляет — const FName ModeName = FName(ModeString);
147 Объявляет — FModeRecord& Record = ModeMap.Emplace(ModeName);
148 Записывает в Record.ModeString значение FString(ModeString)
149 Записывает в Record.ModeName значение ModeName
150 Записывает в Record.ModeText значение ModeText
151 Записывает в Record.ModeDesc значение ModeDesc
152 Записывает в Record.ModeType значение ModeType
```

<a id="sym-1327175"></a>

## FGPUSkinCacheVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 155 · function

```
FText FGPUSkinCacheVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

AST · строки 155–165

```
157 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
159   Возвращает Record->ModeText
161 Иначе
163   Возвращает FText::GetEmpty()
```

<a id="sym-1327176"></a>

## FGPUSkinCacheVisualizationData::GetModeType

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 167 · function

```
FGPUSkinCacheVisualizationData::FModeType FGPUSkinCacheVisualizationData::GetModeType(const FName & InModeName) const
```

AST · строки 167–177

```
169 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
171   Возвращает Record->ModeType
173 Иначе
175   Возвращает FModeType::Num
```

<a id="sym-1327177"></a>

## GetGPUSkinCacheVisualizationData

Source/Runtime/Engine/Private/GPUSkinCacheVisualizationData.cpp, строка 179 · function

```
FGPUSkinCacheVisualizationData & GetGPUSkinCacheVisualizationData()
```

Границы Ctags · строки 179–187

```
181 Если (!GGPUSkinCacheVisualizationData.IsInitialized())
183   Вызывает GGPUSkinCacheVisualizationData.Initialize()
186 Возвращает GGPUSkinCacheVisualizationData
```

<a id="sym-1327178"></a>

## FNullMorphVertexBuffer::FNullMorphVertexBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 128 · prototype

```
FNullMorphVertexBuffer::FNullMorphVertexBuffer()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1327179"></a>

## FNullMorphVertexBuffer::~FNullMorphVertexBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 129 · prototype

```
FNullMorphVertexBuffer::~FNullMorphVertexBuffer()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1327180"></a>

## FNullMorphVertexBuffer::InitRHI

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 131 · function

```
void FNullMorphVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 131–141

```
134 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FMorphGPUSkinVertex>(TEXT("FNullMorphVertexBuffer"), 65535) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionZeroData();
140 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1327181"></a>

## FSharedPoolPolicyData::GetPoolBucketIndex

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 149 · function

```
uint32 FSharedPoolPolicyData::GetPoolBucketIndex(uint32 Size)
```

AST · строки 149–173

```
151 Объявляет — unsigned long Lower = 0;
152 Объявляет — unsigned long Upper = NumPoolBucketSizes;
153 Объявляет — unsigned long Middle;
155 Тело цикла — do
157   Записывает в Middle значение ( Upper + Lower ) >> 1
158   Если ( Size <= BucketSizes[Middle-1] )
160     Записывает в Upper значение Middle
162   Иначе
164     Записывает в Lower значение Middle
155 Условие продолжения — ( Upper - Lower > 1 )
169 Вызывает check( Size <= BucketSizes[Lower] )
170 Вызывает check( (Lower == 0 ) || ( Size > BucketSizes[Lower-1] ) )
172 Возвращает Lower
```

<a id="sym-1327182"></a>

## FSharedPoolPolicyData::GetPoolBucketSize

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 175 · function

```
uint32 FSharedPoolPolicyData::GetPoolBucketSize(uint32 Bucket)
```

AST · строки 175–179

```
177 Вызывает check(Bucket < NumPoolBucketSizes)
178 Возвращает BucketSizes[Bucket]
```

<a id="sym-1327183"></a>

## FBoneBufferPoolPolicy::CreateResource

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 190 · function

```
FVertexBufferAndSRV FBoneBufferPoolPolicy::CreateResource(FRHICommandListBase & RHICmdList,CreationArguments Args)
```

AST · строки 190–223

```
192 Объявляет — uint32 BufferSize = GetPoolBucketSize(GetPoolBucketIndex(Args));
195 Объявляет — FVertexBufferAndSRV Buffer;
197 Ветка препроцессора — #if USE_COMPRESSED_BONE_TRANSFORM
198   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateByteAddress(TEXT("FBoneBufferPoolPolicy"), BufferSize, sizeof(uint32)) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
203   Записывает в Buffer.VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
204   Записывает в Buffer.VertexBufferSRV значение RHICmdList.CreateShaderResourceView( Buffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Raw))
208   Ветка препроцессора — #else
209     Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FBoneBufferPoolPolicy"), BufferSize) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
214     Записывает в Buffer.VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
215     Записывает в Buffer.VertexBufferSRV значение RHICmdList.CreateShaderResourceView( Buffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
221 Записывает в Buffer.Size значение BufferSize
222 Возвращает Buffer
```

<a id="sym-1327184"></a>

## FBoneBufferPoolPolicy::GetCreationArguments

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 225 · function

```
FSharedPoolPolicyData::CreationArguments FBoneBufferPoolPolicy::GetCreationArguments(const FVertexBufferAndSRV & Resource)
```

AST · строки 225–228

```
227 Возвращает Resource.Size
```

<a id="sym-1327185"></a>

## FBoneBufferPoolPolicy::FreeResource

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 230 · function

```
void FBoneBufferPoolPolicy::FreeResource(const FVertexBufferAndSRV & Resource)
```

AST · строки 230–232

```
231 Пустое тело функции.
```

<a id="sym-1327186"></a>

## FClothBufferPoolPolicy::CreateResource

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 234 · function

```
FVertexBufferAndSRV FClothBufferPoolPolicy::CreateResource(FRHICommandListBase & RHICmdList,CreationArguments Args)
```

AST · строки 234–254

```
236 Объявляет — uint32 BufferSize = GetPoolBucketSize(GetPoolBucketIndex(Args));
239 Объявляет — FVertexBufferAndSRV Buffer;
241 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FClothBufferPoolPolicy"), BufferSize) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
246 Записывает в Buffer.VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
247 Записывает в Buffer.VertexBufferSRV значение RHICmdList.CreateShaderResourceView( Buffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_G32R32F))
252 Записывает в Buffer.Size значение BufferSize
253 Возвращает Buffer
```

<a id="sym-1327187"></a>

## FBoneBufferPool::~FBoneBufferPool

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 259 · function

```
FBoneBufferPool::~FBoneBufferPool()
```

AST · строки 259–261

```
260 Пустое тело функции.
```

<a id="sym-1327188"></a>

## FBoneBufferPool::GetStatId

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 263 · function

```
TStatId FBoneBufferPool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBoneBufferPool, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBoneBufferPool, STATGROUP_Tickables)
```

<a id="sym-1327189"></a>

## FBoneBufferPool::GetBufferSize

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 268 · function

```
uint32 FBoneBufferPool::GetBufferSize(uint32 NumBones)
```

AST · строки 268–271

```
270 Возвращает PooledSizeForCreationArguments(NumBones * sizeof(FVector4f) * 3)
```

<a id="sym-1327190"></a>

## FClothBufferPool::~FClothBufferPool

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 273 · function

```
FClothBufferPool::~FClothBufferPool()
```

AST · строки 273–275

```
274 Пустое тело функции.
```

<a id="sym-1327191"></a>

## FClothBufferPool::GetStatId

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 277 · function

```
TStatId FClothBufferPool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FClothBufferPool, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FClothBufferPool, STATGROUP_Tickables)
```

<a id="sym-1327192"></a>

## SupportsNoOverwriteBuffers

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 286 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool SupportsNoOverwriteBuffers()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 286–290

```
289 Возвращает false
```

<a id="sym-1327193"></a>

## UpdateBoneData

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 296 · function

```
void UpdateBoneData(FRHICommandList & RHICmdList,const FName & AssetPathName,TConstArrayView<FMatrix44f> ReferenceToLocalMatrices,TConstArrayView<FBoneIndexType> BoneMap,FRHIBuffer * VertexBufferRHI)
```

AST · строки 296–320

```
303 Объявляет — const uint32 NumBones = BoneMap.Num();
305 Вызывает check(IsInParallelRenderingThread())
306 Вызывает check(NumBones > 0)
307 Вызывает check(VertexBufferRHI)
309 Вызывает VertexBufferRHI->SetOwnerName(AssetPathName)
312 Объявляет — FCompressedBoneTransform* ChunkMatrices = (FCompressedBoneTransform*)RHICmdList.LockBuffer(VertexBufferRHI, 0, NumBones * sizeof(FCompressedBoneTransform), SupportsNoOverwriteBuffers() ? RLM_WriteOnly_NoOverwrite : RLM_WriteOnly);
314 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
316   Вызывает StoreCompressedBoneTransform(ChunkMatrices[BoneIndex], ReferenceToLocalMatrices[BoneMap[BoneIndex]])
319 Вызывает RHICmdList.UnlockBuffer(VertexBufferRHI)
```

<a id="sym-1327194"></a>

## FUnifiedBoneBuffer::FUnifiedBoneBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 322 · function

```
FUnifiedBoneBuffer::FUnifiedBoneBuffer(TConstArrayView<FBoneIndexType> InBoneMap)
```

AST · строки 322–325

```
323 Инициализирует — : BoneMap(InBoneMap) , BufferSize(GBoneBufferPool.GetBufferSize(BoneMap.Num()))
325 Пустое тело функции.
```

<a id="sym-1327195"></a>

## FUnifiedBoneBuffer::~FUnifiedBoneBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 327 · function

```
FUnifiedBoneBuffer::~FUnifiedBoneBuffer()
```

AST · строки 327–337

```
329 Перебор — for (FVertexBufferAndSRV& Buffer : Buffers)
331   Если (Buffer.VertexBufferRHI)
333     Вызывает GBoneBufferPool.ReleasePooledResource(MoveTemp(Buffer))
335   Вызывает Buffer.SafeRelease()
```

<a id="sym-1327196"></a>

## FUnifiedBoneBuffer::Allocate

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 339 · function

```
void FUnifiedBoneBuffer::Allocate(FRHICommandList & RHICmdList,bool bPrevious)
```

AST · строки 339–348

```
341 Объявляет — FVertexBufferAndSRV& Buffer = GetBuffer(bPrevious);
343 Если (!Buffer.VertexBufferRHI || SupportsNoOverwriteBuffers())
345   Вызывает GBoneBufferPool.ReleasePooledResource(MoveTemp(Buffer))
346   Записывает в Buffer значение GBoneBufferPool.CreatePooledResource(RHICmdList, BufferSize)
```

<a id="sym-1327197"></a>

## FUnifiedBoneBuffer::Update

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 350 · function

```
void FUnifiedBoneBuffer::Update(FRHICommandList & RHICmdList,const FName & AssetPathName,TConstArrayView<FMatrix44f> ReferenceToLocalMatrices,bool bPrevious)
```

AST · строки 350–353

```
352 Вызывает UpdateBoneData(RHICmdList, AssetPathName, ReferenceToLocalMatrices, BoneMap, GetBuffer(bPrevious).VertexBufferRHI)
```

<a id="sym-1327198"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::AllocateBoneBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 357 · function

```
void FGPUBaseSkinVertexFactory::FShaderDataType::AllocateBoneBuffer(FRHICommandList & RHICmdList,uint32 BufferSize,FVertexBufferAndSRV & OutBoneBuffer)
```

Границы Ctags · строки 357–368

```
359 Вызывает check(IsInParallelRenderingThread())
360 Вызывает check(BufferSize > 0)
361 Вызывает check(!bUnifiedBoneBuffer)
363 Если (!OutBoneBuffer.VertexBufferRHI || SupportsNoOverwriteBuffers())
365   Вызывает GBoneBufferPool.ReleasePooledResource(MoveTemp(OutBoneBuffer))
366   Записывает в OutBoneBuffer значение GBoneBufferPool.CreatePooledResource(RHICmdList, BufferSize)
```

<a id="sym-1327199"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::ReleaseBoneData

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 370 · function

```
void FGPUBaseSkinVertexFactory::FShaderDataType::ReleaseBoneData()
```

Границы Ctags · строки 370–381

```
372 Перебор — for (FVertexBufferAndSRV& Buffer : BoneBuffer)
375   Если (!bUnifiedBoneBuffer && IsValidRef(Buffer))
377     Вызывает GBoneBufferPool.ReleasePooledResource(MoveTemp(Buffer))
379   Вызывает Buffer.SafeRelease()
```

<a id="sym-1327200"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::UpdateBoneData

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 383 · function

```
void FGPUBaseSkinVertexFactory::FShaderDataType::UpdateBoneData(FRHICommandList & RHICmdList,const FName & AssetPathName,TConstArrayView<FMatrix44f> ReferenceToLocalMatrices,TConstArrayView<FBoneIndexType> BoneMap,FRHIBuffer * VertexBufferRHI)
```

Границы Ctags · строки 383–392

```
390 Вызывает check(!bUnifiedBoneBuffer)
391 Вызывает ::UpdateBoneData(RHICmdList, AssetPathName, ReferenceToLocalMatrices, BoneMap, VertexBufferRHI)
```

<a id="sym-1327201"></a>

## FGPUBaseSkinVertexFactory::FGPUBaseSkinVertexFactory

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 394 · function

```
FGPUBaseSkinVertexFactory::FGPUBaseSkinVertexFactory(const FInitializer & Initializer)
```

AST · строки 394–404

```
395 Инициализирует — : FVertexFactory(Initializer.FeatureLevel) , NumBones(Initializer.NumBones) , BoneOffset(Initializer.BoneOffset) , BoneBufferSize(GBoneBufferPool.GetBufferSize(Initializer.NumBones)) , NumVertices(Initializer.NumVertices) , BaseVertexIndex(Initializer.BaseVertexIndex) , bUsedForPassthroughVertexFactory(Initializer.bUsedForPassthroughVertexFactory)
403 Записывает в ShaderData.bUnifiedBoneBuffer значение Initializer.bUnifiedBoneBuffer
```

<a id="sym-1327202"></a>

## FGPUBaseSkinVertexFactory::GetMinimumPerPlatformMaxGPUSkinBonesValue

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 407 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 FGPUBaseSkinVertexFactory::GetMinimumPerPlatformMaxGPUSkinBonesValue()
```

AST · строки 407–423

```
409 Объявляет — const bool bUseGlobalMaxGPUSkinBones = (GCVarMaxGPUSkinBones != FGPUBaseSkinVertexFactory::GHardwareMaxGPUSkinBones);
411 Объявляет — int32 MaxGPUSkinBones = GetDefault<URendererSettings>()->MaxSkinBones.GetValue();
412 Ветка препроцессора — #if WITH_EDITORONLY_DATA && WITH_EDITOR
413   Перебор — for (const TPair<FName, int32>& PlatformData : GetDefault<URendererSettings>()->MaxSkinBones.PerPlatform)
415     Записывает в MaxGPUSkinBones значение FMath::Min(MaxGPUSkinBones, PlatformData.Value)
418 Если (bUseGlobalMaxGPUSkinBones)
420   Записывает в MaxGPUSkinBones значение FMath::Min(MaxGPUSkinBones, GCVarMaxGPUSkinBones)
422 Возвращает MaxGPUSkinBones
```

<a id="sym-1327203"></a>

## FGPUBaseSkinVertexFactory::GetMaxGPUSkinBones

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 425 · function

```
int32 FGPUBaseSkinVertexFactory::GetMaxGPUSkinBones(const ITargetPlatform * TargetPlatform)
```

AST · строки 425–476

```
427 Объявляет — const bool bUseGlobalMaxGPUSkinBones = (GCVarMaxGPUSkinBones != FGPUBaseSkinVertexFactory::GHardwareMaxGPUSkinBones);
428 Если (bUseGlobalMaxGPUSkinBones)
430   Объявляет — static bool bIsLogged = false;
431   Если (!bIsLogged)
433     Вызывает UE_LOGF(LogSkeletalMesh, Display, "The Engine config variable [SystemSettings] Compat.MAX_GPUSKIN_BONES (%d) is deprecated, please remove the variable from any engine .ini file. Instead use the per platform project settings - Engine - Rendering - Skinning - Maximum bones per sections. Until the variable is remove we will clamp the per platform value", GCVarMaxGPUSkinBones)
435     Записывает в bIsLogged значение true
439 Объявляет — int32 MaxGPUSkinBones = GetDefault<URendererSettings>()->MaxSkinBones.GetValue();
441 Ветка препроцессора — #if WITH_EDITOR
442   Объявляет — const ITargetPlatform* TargetPlatformTmp = TargetPlatform;
443   Если (!TargetPlatformTmp)
446     Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
447     Записывает в TargetPlatformTmp значение TargetPlatformManager.GetRunningTargetPlatform()
449   Если (TargetPlatformTmp)
452     Записывает в MaxGPUSkinBones значение GetDefault<URendererSettings>()->MaxSkinBones.GetValueForPlatform(*TargetPlatformTmp->IniPlatformName())
456 Если (bUseGlobalMaxGPUSkinBones)
459   Записывает в MaxGPUSkinBones значение FMath::Min(MaxGPUSkinBones, GCVarMaxGPUSkinBones)
464 Записывает в MaxGPUSkinBones значение FMath::Max(MaxGPUSkinBones, MAX_TOTAL_INFLUENCES)
466 Если (GCVarSupport16BitBoneIndex > 0)
469   Возвращает MaxGPUSkinBones
471 Иначе
474   Возвращает FMath::Min(MaxGPUSkinBones, 256)
```

<a id="sym-1327204"></a>

## FGPUBaseSkinVertexFactory::UseUnlimitedBoneInfluences

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 479 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FGPUBaseSkinVertexFactory::UseUnlimitedBoneInfluences(uint32 MaxBoneInfluences,const ITargetPlatform * TargetPlatform)
```

AST · строки 479–509

```
481 Если (!GetUnlimitedBoneInfluences(TargetPlatform))
483   Возвращает false
486 Объявляет — uint32 UnlimitedBoneInfluencesThreshold = (uint32)GCVarUnlimitedBoneInfluencesThreshold;
488 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
489   Если (TargetPlatform)
491     Объявляет — const ITargetPlatform* RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
492     Объявляет — const bool bIsRunningPlatform = RunningPlatform == TargetPlatform;
493     Если (bIsRunningPlatform)
495       Записывает в UnlimitedBoneInfluencesThreshold значение CVarUnlimitedBoneInfluencesThreshold->GetInt()
497     Иначе
499       Объявляет — TSharedPtr<IConsoleVariable> VariablePtr = CVarUnlimitedBoneInfluencesThreshold->GetPlatformValueVariable(*TargetPlatform->IniPlatformName());
500       Если (VariablePtr.IsValid())
502         Записывает в UnlimitedBoneInfluencesThreshold значение (uint32)VariablePtr->GetInt()
508 Возвращает MaxBoneInfluences > UnlimitedBoneInfluencesThreshold
```

<a id="sym-1327205"></a>

## FGPUBaseSkinVertexFactory::GetUnlimitedBoneInfluences

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 511 · function

```
bool FGPUBaseSkinVertexFactory::GetUnlimitedBoneInfluences(const ITargetPlatform * TargetPlatform)
```

AST · строки 511–534

```
513 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
514   Если (TargetPlatform)
516     Объявляет — const ITargetPlatform* RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
517     Объявляет — const bool bIsRunningPlatform = RunningPlatform == TargetPlatform;
518     Если (bIsRunningPlatform)
520       Возвращает CVarUnlimitedBoneInfluences->GetBool()
522     Иначе
524       Объявляет — TSharedPtr<IConsoleVariable> VariablePtr = CVarUnlimitedBoneInfluences->GetPlatformValueVariable(*TargetPlatform->IniPlatformName());
525       Если (VariablePtr.IsValid())
527         Возвращает VariablePtr->GetBool()
533 Возвращает (GCVarUnlimitedBoneInfluences!=0)
```

<a id="sym-1327206"></a>

## FGPUBaseSkinVertexFactory::GetBoneInfluenceLimitForAsset

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 536 · function

```
int32 FGPUBaseSkinVertexFactory::GetBoneInfluenceLimitForAsset(int32 AssetProvidedLimit,const ITargetPlatform * TargetPlatform)
```

AST · строки 536–570

```
538 Если (AssetProvidedLimit > 0)
541   Возвращает AssetProvidedLimit
544 Объявляет — int32 GlobalDefaultLimit = GetDefault<URendererSettings>()->DefaultBoneInfluenceLimit.GetValue();
546 Ветка препроцессора — #if WITH_EDITOR
547   Объявляет — const ITargetPlatform* TargetPlatformTmp = TargetPlatform;
548   Если (!TargetPlatformTmp)
551     Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
552     Записывает в TargetPlatformTmp значение TargetPlatformManager.GetRunningTargetPlatform()
555   Если (TargetPlatformTmp)
558     Записывает в GlobalDefaultLimit значение GetDefault<URendererSettings>()->DefaultBoneInfluenceLimit.GetValueForPlatform(*TargetPlatformTmp->IniPlatformName())
562 Если (GlobalDefaultLimit > 0)
565   Возвращает GlobalDefaultLimit
569 Возвращает MAX_TOTAL_INFLUENCES
```

<a id="sym-1327207"></a>

## FGPUBaseSkinVertexFactory::GetAlwaysUseDeformerForUnlimitedBoneInfluences

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 572 · function

```
bool FGPUBaseSkinVertexFactory::GetAlwaysUseDeformerForUnlimitedBoneInfluences(EShaderPlatform Platform)
```

AST · строки 572–587

```
574 Объявляет — auto InnerFunc = [](EShaderPlatform Platform) { static FShaderPlatformCachedIniValue<bool> UseDeformerForUBICVar(TEXT("r.GPUSkin.AlwaysUseDeformerForUnlimitedBoneInfluences")); return AreMeshDeformersAvailable(Platform) && UseDeformerForUBICVar.Get(Platform); };
580 Ветка препроцессора — #if WITH_EDITOR
581   Возвращает InnerFunc(Platform)
582   Ветка препроцессора — #else
584     Объявляет — static const bool bCachedResult = InnerFunc(Platform);
585     Возвращает bCachedResult
```

<a id="sym-1327208"></a>

## FGPUBaseSkinVertexFactory::GetAlwaysUseDeformerForUnlimitedBoneInfluences::__anon7b5bc42f0102

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 575 · function

```
FGPUBaseSkinVertexFactory::GetAlwaysUseDeformerForUnlimitedBoneInfluences::__anon7b5bc42f0102(EShaderPlatform Platform)
```

Лямбда AST · строки 575–578

```
574 Захват лямбды — []
576 Объявляет — static FShaderPlatformCachedIniValue<bool> UseDeformerForUBICVar(TEXT("r.GPUSkin.AlwaysUseDeformerForUnlimitedBoneInfluences"));
577 Возвращает AreMeshDeformersAvailable(Platform) && UseDeformerForUBICVar.Get(Platform)
```

<a id="sym-1327209"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 591 · function

```
FGPUSkinVertexFactoryCommonShaderParameters, SHADER_PARAMETER(uint32,InputWeightIndexSize)
```

Границы Ctags · строки 591–665

```
622 Объявляет — const FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = VertexFactory->GetShaderData();
623 Объявляет — const FMorphVertexBuffer* PreviousMorphVertexBuffer = VertexFactory->GetMorphVertexBuffer(true);
625 Если (ShaderData.HasBoneBufferForReading(false))
627   Записывает в ShaderParameters.BoneMatrices значение ShaderData.GetBoneBufferForReading(false).VertexBufferSRV
628   Записывает в ShaderParameters.PreviousBoneMatrices значение ShaderData.GetBoneBufferForReading(true).VertexBufferSRV
629   Записывает в ShaderParameters.SectionBoneOffset значение 0
630   Записывает в ShaderParameters.TransformBufferOffset значение 0
631   Записывает в ShaderParameters.MaxTransformCount значение 0
632   Записывает в ShaderParameters.CurrentTransformSlot значение 0
633   Записывает в ShaderParameters.TransformStorageMode значение GPUSKIN_TRANSFORM_STORAGE_BONE_MAP
634   Записывает в ShaderParameters.bIsRefPose значение false
636 Иначе
638   Вызывает check(SkinningHeader)
640   Если (TransformDataBufferSRV)
642     Записывает в ShaderParameters.BoneMatrices значение TransformDataBufferSRV
643     Записывает в ShaderParameters.PreviousBoneMatrices значение TransformDataBufferSRV
645   Иначе
647     Записывает в ShaderParameters.BoneMatrices значение GNullVertexBuffer.VertexBufferSRV
648     Записывает в ShaderParameters.PreviousBoneMatrices значение GNullVertexBuffer.VertexBufferSRV
650   Записывает в ShaderParameters.TransformBufferOffset значение SkinningHeader->TransformBufferOffset
651   Записывает в ShaderParameters.MaxTransformCount значение SkinningHeader->MaxTransformCount
652   Записывает в ShaderParameters.CurrentTransformSlot значение SkinningHeader->CurrentTransformSlot
653   Записывает в ShaderParameters.SectionBoneOffset значение VertexFactory->GetBoneOffset()
654   Записывает в ShaderParameters.TransformStorageMode значение ShaderData.SectionBoneMapBuffer.IsValid() ? GPUSKIN_TRANSFORM_STORAGE_DIRECT : GPUSKIN_TRANSFORM_STORAGE_BONE_MAP
655   Записывает в ShaderParameters.bIsRefPose значение SkinningHeader->bIsRefPose
657 Записывает в ShaderParameters.BoneUpdatedFrameNumber значение ShaderData.UpdatedFrameNumber
658 Записывает в ShaderParameters.SectionBoneMap значение ShaderData.SectionBoneMapBuffer ? ShaderData.SectionBoneMapBuffer : GNullVertexBuffer.VertexBufferSRV
659 Записывает в ShaderParameters.bIsMorphTarget значение VertexFactory->IsMorphTarget() ? 1 : 0
660 Записывает в ShaderParameters.PreviousMorphBuffer значение PreviousMorphVertexBuffer ? PreviousMorphVertexBuffer->GetSRV() : GNullVertexBuffer.VertexBufferSRV.GetReference()
661 Записывает в ShaderParameters.MorphUpdatedFrameNumber значение VertexFactory->GetMorphVertexBufferUpdatedFrameNumber()
662 Записывает в ShaderParameters.InputWeightIndexSize значение ShaderData.InputWeightIndexSize
663 Записывает в ShaderParameters.InputWeightStream значение ShaderData.InputWeightStream ? ShaderData.InputWeightStream : GNullVertexBuffer.VertexBufferSRV
664 Записывает в ShaderParameters.NumBoneInfluencesParam значение VertexFactory->GetNumBoneInfluences()
```

<a id="sym-1327210"></a>

## SHADER_PARAMETER_STRUCT

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 668 · prototype

```
FGPUSkinAPEXClothVertexFactoryUniformShaderParameters, SHADER_PARAMETER_STRUCT(FGPUSkinVertexFactoryCommonShaderParameters,Common)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-1327211"></a>

## GetGPUSkinAPEXClothVertexFactoryUniformShaderParameters

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 688 · function

```
void GetGPUSkinAPEXClothVertexFactoryUniformShaderParameters(FGPUSkinAPEXClothVertexFactoryUniformShaderParameters & UniformParameters,const FGPUBaseSkinVertexFactory * VertexFactory,const FSkinningHeader * SkinningHeader,FRHIShaderResourceView * TransformDataBufferSRV)
```

AST · строки 688–713

```
694 Объявляет — FGPUBaseSkinAPEXClothVertexFactory const* ClothVertexFactory = VertexFactory->GetClothVertexFactory();
695 Вызывает check(ClothVertexFactory != nullptr)
697 Объявляет — const FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType& ClothShaderData = ClothVertexFactory->GetClothShaderData();
698 Объявляет — const uint32 BaseVertexIndex = VertexFactory->GetBaseVertexIndex();
700 Объявляет — FRHIShaderResourceView* ClothBufferSRV = ClothVertexFactory->GetClothBuffer();
702 Вызывает GetGPUSkinVertexFactoryCommonShaderParameters(UniformParameters.Common, VertexFactory, SkinningHeader, TransformDataBufferSRV)
703 Записывает в UniformParameters.ClothSimulVertsPositionsNormals значение ClothShaderData.HasClothBufferForReading(false) ? ClothShaderData.GetClothBufferForReading(false).VertexBufferSRV : GNullVertexBuffer.VertexBufferSRV
704 Записывает в UniformParameters.GPUSkinApexCloth значение ClothBufferSRV ? ClothBufferSRV : GNullVertexBuffer.VertexBufferSRV.GetReference()
705 Записывает в UniformParameters.ClothToLocal значение ClothShaderData.GetClothToLocalForReading(false)
706 Записывает в UniformParameters.ClothBlendWeight значение ClothShaderData.ClothBlendWeight
707 Записывает в UniformParameters.WorldScale значение ClothShaderData.WorldScale
708 Записывает в UniformParameters.GPUSkinApexClothStartIndexOffset значение FUintVector2(BaseVertexIndex, ClothVertexFactory->GetClothIndexOffset(BaseVertexIndex))
709 Записывает в UniformParameters.ClothNumInfluencesPerVertex значение ClothShaderData.NumInfluencesPerVertex
710 Записывает в UniformParameters.bEnabled значение ClothShaderData.bEnabled
711 Записывает в UniformParameters.PreviousClothSimulVertsPositionsNormals значение ClothShaderData.HasClothBufferForReading(true) ? ClothShaderData.GetClothBufferForReading(true).VertexBufferSRV : GNullVertexBuffer.VertexBufferSRV
712 Записывает в UniformParameters.PreviousClothToLocal значение ClothShaderData.GetClothToLocalForReading(true)
```

<a id="sym-1327212"></a>

## FGPUBaseSkinVertexFactory::SetData

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 715 · function

```
void FGPUBaseSkinVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FGPUSkinDataType * InData)
```

AST · строки 715–726

```
717 Вызывает check(InData)
719 Если (!Data)
721   Записывает в Data значение MakeUnique<FGPUSkinDataType>()
724 Записывает в *Data значение *InData
725 Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1327213"></a>

## FGPUBaseSkinVertexFactory::InitRHI

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 728 · function

```
void FGPUBaseSkinVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 728–744

```
731 Если (!bUsedForPassthroughVertexFactory)
733   Если (GetClothVertexFactory())
735     Записывает в UniformBuffer значение RHICreateUniformBuffer(nullptr, &FGPUSkinAPEXClothVertexFactoryUniformShaderParameters::GetStructMetadata()->GetLayout(), EUniformBufferUsage::UniformBuffer_MultiFrame)
737   Иначе
739     Записывает в UniformBuffer значение RHICreateUniformBuffer(nullptr, &FGPUSkinVertexFactoryUniformShaderParameters::GetStructMetadata()->GetLayout(), EUniformBufferUsage::UniformBuffer_MultiFrame)
743 Записывает в MorphDeltaBufferSlot значение FRHIStreamSourceSlot::Create(GNullMorphVertexBuffer.VertexBufferRHI.GetReference())
```

<a id="sym-1327214"></a>

## FGPUBaseSkinVertexFactory::ReleaseRHI

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 746 · function

```
void FGPUBaseSkinVertexFactory::ReleaseRHI()
```

AST · строки 746–750

```
748 Вызывает FVertexFactory::ReleaseRHI()
749 Вызывает UniformBuffer.SafeRelease()
```

<a id="sym-1327215"></a>

## FGPUBaseSkinVertexFactory::UpdateUniformBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 752 · function

```
void FGPUBaseSkinVertexFactory::UpdateUniformBuffer(FRHICommandListBase & RHICmdList,const FSkinningHeader * SkinningHeader,FRHIShaderResourceView * TransformDataBufferSRV)
```

AST · строки 752–791

```
754 Если (!bUniformBufferDirty && !SkinningHeader)
756   Завершает вызов без значения
759 Если (GetClothVertexFactory())
761   Объявляет — FGPUSkinAPEXClothVertexFactoryUniformShaderParameters UniformParameters;
762   Вызывает GetGPUSkinAPEXClothVertexFactoryUniformShaderParameters(UniformParameters, this, SkinningHeader, TransformDataBufferSRV)
763   Если (UniformBuffer)
765     Вызывает RHICmdList.UpdateUniformBuffer(UniformBuffer, &UniformParameters)
767   Иначе
770     Вызывает check(bUsedForPassthroughVertexFactory)
771     Записывает в UniformBuffer значение RHICreateUniformBuffer(&UniformParameters, &FGPUSkinAPEXClothVertexFactoryUniformShaderParameters::GetStructMetadata()->GetLayout(), EUniformBufferUsage::UniformBuffer_MultiFrame)
774 Иначе
776   Объявляет — FGPUSkinVertexFactoryUniformShaderParameters UniformParameters;
777   Вызывает GetGPUSkinVertexFactoryCommonShaderParameters(UniformParameters.Common, this, SkinningHeader, TransformDataBufferSRV)
778   Если (UniformBuffer)
780     Вызывает RHICmdList.UpdateUniformBuffer(UniformBuffer, &UniformParameters)
782   Иначе
785     Вызывает check(bUsedForPassthroughVertexFactory)
786     Записывает в UniformBuffer значение RHICreateUniformBuffer(&UniformParameters, &FGPUSkinVertexFactoryUniformShaderParameters::GetStructMetadata()->GetLayout(), EUniformBufferUsage::UniformBuffer_MultiFrame)
790 Записывает в bUniformBufferDirty значение false
```

<a id="sym-1327216"></a>

## FGPUBaseSkinVertexFactory::UpdateMorphState

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 793 · function

```
void FGPUBaseSkinVertexFactory::UpdateMorphState(FRHICommandListBase & RHICmdList,bool bUseMorphTarget)
```

AST · строки 793–803

```
795 Вызывает check(Data)
796 Записывает в Data->bMorphTarget значение bUseMorphTarget
798 Если (bUseMorphTarget)
800   Объявляет — const FMorphVertexBuffer* MorphVertexBuffer = GetMorphVertexBuffer(false);
801   Вызывает RHICmdList.UpdateStreamSourceSlot(MorphDeltaBufferSlot, MorphVertexBuffer ? MorphVertexBuffer->VertexBufferRHI : GNullMorphVertexBuffer.VertexBufferRHI)
```

<a id="sym-1327217"></a>

## FGPUBaseSkinVertexFactory::CopyDataTypeForLocalVertexFactory

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 805 · function

```
void FGPUBaseSkinVertexFactory::CopyDataTypeForLocalVertexFactory(FLocalVertexFactory::FDataType & OutDestData) const
```

AST · строки 805–824

```
807 Вызывает check(Data.IsValid())
809 Записывает в OutDestData.PositionComponent значение Data->PositionComponent
810 Записывает в OutDestData.TangentBasisComponents[0] значение Data->TangentBasisComponents[0]
811 Записывает в OutDestData.TangentBasisComponents[1] значение Data->TangentBasisComponents[1]
812 Записывает в OutDestData.TextureCoordinates значение Data->TextureCoordinates
813 Записывает в OutDestData.ColorComponent значение Data->ColorComponent
814 Записывает в OutDestData.PreSkinPositionComponent значение Data->PositionComponent
815 Записывает в OutDestData.PositionComponentSRV значение Data->PositionComponentSRV
816 Записывает в OutDestData.PreSkinPositionComponentSRV значение Data->PositionComponentSRV
817 Записывает в OutDestData.TangentsSRV значение Data->TangentsSRV
818 Записывает в OutDestData.ColorComponentsSRV значение Data->ColorComponentsSRV
819 Записывает в OutDestData.ColorIndexMask значение Data->ColorIndexMask
820 Записывает в OutDestData.TextureCoordinatesSRV значение Data->TextureCoordinatesSRV
821 Записывает в OutDestData.LightMapCoordinateIndex значение Data->LightMapCoordinateIndex
822 Записывает в OutDestData.NumTexCoords значение Data->NumTexCoords
823 Записывает в OutDestData.LODLightmapDataIndex значение Data->LODLightmapDataIndex
```

<a id="sym-1327218"></a>

## FGPUBaseSkinVertexFactory::GetMorphVertexBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 826 · function

```
const FMorphVertexBuffer * FGPUBaseSkinVertexFactory::GetMorphVertexBuffer(bool bPrevious) const
```

AST · строки 826–830

```
828 Вызывает check(Data.IsValid() && (!Data->bMorphTarget || Data->MorphVertexBufferPool))
829 Возвращает Data->bMorphTarget ? &Data->MorphVertexBufferPool->GetMorphVertexBufferForReading(bPrevious) : nullptr
```

<a id="sym-1327219"></a>

## FGPUBaseSkinVertexFactory::GetMorphVertexBufferUpdatedFrameNumber

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 832 · function

```
uint32 FGPUBaseSkinVertexFactory::GetMorphVertexBufferUpdatedFrameNumber() const
```

AST · строки 832–836

```
834 Вызывает check(Data.IsValid() && (!Data->bMorphTarget || Data->MorphVertexBufferPool))
835 Возвращает Data->bMorphTarget ? Data->MorphVertexBufferPool->GetUpdatedFrameNumber() : 0
```

<a id="sym-1327220"></a>

## FGPUBaseSkinVertexFactory::GetOverrideVertexStreams

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 838 · function

```
void FGPUBaseSkinVertexFactory::GetOverrideVertexStreams(FVertexInputStreamArray & VertexStreams) const
```

AST · строки 838–844

```
840 Если (MorphDeltaStreamIndex >= 0)
842   Вызывает VertexStreams.Emplace(MorphDeltaStreamIndex, 0, MorphDeltaBufferSlot)
```

<a id="sym-1327221"></a>

## TGPUSkinVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 851 · function

```
bool TGPUSkinVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 851–892

```
854 Если (Parameters.MaterialParameters.bIsSpecialEngineMaterial)
856   Возвращает true
860 Если (!Parameters.MaterialParameters.bIsUsedWithSkeletalMesh && !Parameters.MaterialParameters.bIsUsedWithMorphTargets)
862   Возвращает false
867 Если (BoneInfluenceType == UnlimitedBoneInfluence)
869   Объявляет — static FShaderPlatformCachedIniValue<int32> UBICVar(TEXT("r.GPUSkin.UnlimitedBoneInfluences"));
870   Объявляет — static FShaderPlatformCachedIniValue<bool> UseDeformerForUBICVar(TEXT("r.GPUSkin.AlwaysUseDeformerForUnlimitedBoneInfluences"));
872   Если (!UBICVar.Get(Parameters.Platform) || UseDeformerForUBICVar.Get(Parameters.Platform))
874     Возвращает false
879 Если (AreInlineSkinningShadersEnabled(Parameters.Platform))
881   Возвращает true
886 Если (Parameters.MaterialParameters.bIsUsedWithInstancedSkinnedMesh)
888   Возвращает true
891 Возвращает false
```

<a id="sym-1327222"></a>

## TGPUSkinVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 895 · function

```
void TGPUSkinVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 895–920

```
897 Вызывает FVertexFactory::ModifyCompilationEnvironment(Parameters, OutEnvironment)
899 Объявляет — const FStaticFeatureLevel MaxSupportedFeatureLevel = GetMaxSupportedFeatureLevel(Parameters.Platform);
900 Объявляет — const bool bUseGPUScene = UseGPUScene(Parameters.Platform);
901 Объявляет — const bool bSupportsPrimitiveIdStream = Parameters.VertexFactoryType->SupportsPrimitiveIdStream();
903 Объявляет — const bool bLimit2BoneInfluences = (CVarGPUSkinLimit2BoneInfluences.GetValueOnAnyThread() != 0);
904 Вызывает OutEnvironment.SetDefine(TEXT("GPUSKIN_LIMIT_2BONE_INFLUENCES"), (bLimit2BoneInfluences ? 1 : 0))
907 Вызывает OutEnvironment.SetDefine(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"), BoneInfluenceType == UnlimitedBoneInfluence ? 1 : 0)
909 Вызывает OutEnvironment.SetDefine(TEXT("GPU_SKINNED_MESH_FACTORY"), 1)
911 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), bSupportsPrimitiveIdStream && bUseGPUScene)
914 Вызывает OutEnvironment.SetDefine(TEXT("GPUSKIN_MORPH_BLEND"), Parameters.MaterialParameters.bIsUsedWithMorphTargets || Parameters.MaterialParameters.bIsSpecialEngineMaterial)
916 Если (UseGPUScene(Parameters.Platform))
918   Вызывает OutEnvironment.SetDefine(TEXT("USE_INSTANCE_CULLING"), TEXT("1"))
```

<a id="sym-1327223"></a>

## TGPUSkinVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 926 · function

```
void TGPUSkinVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

AST · строки 926–976

```
928 Вызывает check(VertexInputStreamType == EVertexInputStreamType::Default)
930 Объявляет — uint32 StreamIndex = 0;
933 Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_Float3, 0, 0, false))
936 Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_PackedNormal, 1, 0, false))
937 Вызывает Elements.Add(FVertexElement(StreamIndex++, 4, VET_PackedNormal, 2, 0, false))
940 Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_Half4, 5, 0, false))
941 Вызывает Elements.Add(FVertexElement(StreamIndex, 8, VET_Half4, 6, 0, false))
942 Вызывает Elements.Add(FVertexElement(StreamIndex, 16, VET_Half4, 7, 0, false))
943 Вызывает Elements.Add(FVertexElement(StreamIndex++, 24, VET_Half4, 8, 0, false))
946 Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_Color, 13, 0, false))
949 Если (BoneInfluenceType == UnlimitedBoneInfluence)
952   Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_UInt, 3, 0, false))
954 Иначе
957   Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_UByte4, 3, 0, false))
958   Вызывает Elements.Add(FVertexElement(StreamIndex, 4, VET_UByte4N, 4, 0, false))
961   Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_UByte4, 14, 0, false))
962   Вызывает Elements.Add(FVertexElement(StreamIndex++, 4, VET_UByte4N, 15, 0, false))
966 Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_Float3, 9, 0, false))
967 Вызывает Elements.Add(FVertexElement(StreamIndex++, 12, VET_Float3, 10, 0, false))
970 Если (UseGPUScene(GMaxRHIShaderPlatform) && !PlatformGPUSceneUsesUniformBufferView(GMaxRHIShaderPlatform))
974   Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_UInt, 16, 0, true))
```

<a id="sym-1327224"></a>

## TGPUSkinVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 979 · function

```
void TGPUSkinVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,FGPUSkinDataType & GPUSkinData,FVertexDeclarationElementList & OutElements,FVertexStreamList & InOutStreams,int32 & OutMorphDeltaStreamIndex)
```

AST · строки 979–1048

```
981 Вызывает check(InputStreamType == EVertexInputStreamType::Default)
984 Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.PositionComponent, 0, InOutStreams))
987 Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.TangentBasisComponents[0], 1, InOutStreams))
988 Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.TangentBasisComponents[1], 2, InOutStreams))
991 Если (GPUSkinData.TextureCoordinates.Num())
993   Объявляет — const uint8 BaseTexCoordAttribute = 5;
994   Вызывает AddStaticMeshTextureCoordinateElements(BaseTexCoordAttribute, GPUSkinData.TextureCoordinates, OutElements, InOutStreams)
997 Если (GPUSkinData.ColorComponentsSRV == nullptr)
999   Записывает в GPUSkinData.ColorComponentsSRV значение GNullColorVertexBuffer.VertexBufferSRV
1000   Записывает в GPUSkinData.ColorIndexMask значение 0
1004 Если (GPUSkinData.ColorComponent.VertexBuffer)
1006   Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.ColorComponent, 13, InOutStreams))
1008 Иначе
1012   Объявляет — FVertexStreamComponent NullColorComponent(&GNullColorVertexBuffer, 0, 0, VET_Color, EVertexStreamUsage::ManualFetch);
1013   Вызывает OutElements.Add(AccessStreamComponent(NullColorComponent, 13, InOutStreams))
1016 Если (BoneInfluenceType == UnlimitedBoneInfluence)
1019   Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.BlendOffsetCount, 3, InOutStreams))
1021 Иначе
1024   Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.BoneIndices, 3, InOutStreams))
1027   Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.BoneWeights, 4, InOutStreams))
1030   Если (GPUSkinData.NumBoneInfluences > MAX_INFLUENCES_PER_STREAM)
1032     Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.ExtraBoneIndices, 14, InOutStreams))
1033     Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.ExtraBoneWeights, 15, InOutStreams))
1035   Иначе
1037     Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.BoneIndices, 14, InOutStreams))
1038     Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.BoneWeights, 15, InOutStreams))
1042 Объявляет — FVertexElement DeltaPositionElement = AccessStreamComponent(GPUSkinData.DeltaPositionComponent, 9, InOutStreams);
1043 Вызывает OutElements.Add(DeltaPositionElement)
1044 Вызывает OutElements.Add(AccessStreamComponent(GPUSkinData.DeltaTangentZComponent, 10, InOutStreams))
1047 Записывает в OutMorphDeltaStreamIndex значение DeltaPositionElement.StreamIndex
```

<a id="sym-1327225"></a>

## TGPUSkinVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1051 · function

```
void TGPUSkinVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,FGPUSkinDataType & GPUSkinData,FVertexDeclarationElementList & OutElements)
```

AST · строки 1051–1062

```
1053 Объявляет — FVertexStreamList VertexStreams;
1054 Объявляет — int32 MorphDeltaStreamIndex;
1055 Вызывает GetVertexElements(FeatureLevel, InputStreamType, GPUSkinData, OutElements, VertexStreams, MorphDeltaStreamIndex)
1057 Если (UseGPUScene(GMaxRHIShaderPlatform) && !PlatformGPUSceneUsesUniformBufferView(GMaxRHIShaderPlatform))
1060   Вызывает OutElements.Add(FVertexElement(VertexStreams.Num(), 0, VET_UInt, 16, 0, true))
```

<a id="sym-1327226"></a>

## TGPUSkinVertexFactory::AddVertexElements

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1070 · function

```
void TGPUSkinVertexFactory::AddVertexElements(FVertexDeclarationElementList & OutElements)
```

AST · строки 1070–1076

```
1072 Вызывает check(Data.IsValid())
1073 Вызывает GetVertexElements(GetFeatureLevel(), EVertexInputStreamType::Default, *Data, OutElements, Streams, MorphDeltaStreamIndex)
1075 Вызывает AddPrimitiveIdStreamElement(EVertexInputStreamType::Default, OutElements, 16, 16)
```

<a id="sym-1327227"></a>

## TGPUSkinVertexFactory::InitRHI

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1083 · function

```
void TGPUSkinVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1083–1093

```
1085 Вызывает FGPUBaseSkinVertexFactory::InitRHI(RHICmdList)
1088 Объявляет — FVertexDeclarationElementList Elements;
1089 Вызывает AddVertexElements(Elements)
1092 Вызывает InitDeclaration(Elements)
```

<a id="sym-1327228"></a>

## TGPUSkinVertexFactory::ReleaseRHI

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1096 · function

```
void TGPUSkinVertexFactory::ReleaseRHI()
```

AST · строки 1096–1100

```
1098 Вызывает FGPUBaseSkinVertexFactory::ReleaseRHI()
1099 Вызывает ShaderData.ReleaseBoneData()
```

<a id="sym-1327229"></a>

## TGPUSkinAPEXClothVertexFactory::ReleaseRHI

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1107 · function

```
void TGPUSkinAPEXClothVertexFactory::ReleaseRHI()
```

AST · строки 1107–1117

```
1109 Вызывает Super::ReleaseRHI()
1110 Вызывает ClothShaderData.ReleaseClothSimulData()
1113 Если (ClothDataPtr)
1115   Вызывает ClothDataPtr->ClothBuffer.SafeRelease()
```

<a id="sym-1327230"></a>

## FGPUSkinVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1125 · prototype

```
FGPUSkinVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FGPUSkinVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1327231"></a>

## FGPUSkinVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1127 · function

```
void FGPUSkinVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 1127–1141

```
1138 Объявляет — const FGPUBaseSkinVertexFactory* GPUSkinVertexFactory = static_cast<const FGPUBaseSkinVertexFactory*>(VertexFactory);
1139 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGPUSkinVertexFactoryUniformShaderParameters>(), GPUSkinVertexFactory->GetUniformBuffer())
1140 Вызывает GPUSkinVertexFactory->GetOverrideVertexStreams(VertexStreams)
```

<a id="sym-1327232"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1144 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FGPUSkinVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1327233"></a>

## IMPLEMENT_GPUSKINNING_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1146 · prototype

```
IMPLEMENT_GPUSKINNING_VERTEX_FACTORY_PARAMETER_TYPE(TGPUSkinVertexFactory,SF_Vertex,FGPUSkinVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-648)

<a id="sym-1327234"></a>

## FGPUBaseSkinAPEXClothVertexFactory::IsClothEnabled

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1160 · function

```
bool FGPUBaseSkinAPEXClothVertexFactory::IsClothEnabled(EShaderPlatform Platform)
```

AST · строки 1160–1166

```
1162 Объявляет — static FShaderPlatformCachedIniValue<bool> MobileEnableClothIniValue(TEXT("r.Mobile.EnableCloth"));
1163 Объявляет — const bool bEnableClothOnMobile = (MobileEnableClothIniValue.Get(Platform) != 0);
1164 Объявляет — const bool bIsMobile = IsMobilePlatform(Platform);
1165 Возвращает !bIsMobile || bEnableClothOnMobile
```

<a id="sym-1327235"></a>

## TGPUSkinAPEXClothVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1174 · prototype

```
TGPUSkinAPEXClothVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(TGPUSkinAPEXClothVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1327236"></a>

## TGPUSkinAPEXClothVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1176 · function

```
void TGPUSkinAPEXClothVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 1176–1190

```
1187 Объявляет — const FGPUBaseSkinVertexFactory* GPUSkinVertexFactory = static_cast<const FGPUBaseSkinVertexFactory*>(VertexFactory);
1188 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGPUSkinAPEXClothVertexFactoryUniformShaderParameters>(), GPUSkinVertexFactory->GetUniformBuffer())
1189 Вызывает GPUSkinVertexFactory->GetOverrideVertexStreams(VertexStreams)
```

<a id="sym-1327237"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1193 · prototype

```
IMPLEMENT_TYPE_LAYOUT(TGPUSkinAPEXClothVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1327238"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::ReleaseClothSimulData

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1202 · function

```
void FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::ReleaseClothSimulData()
```

Границы Ctags · строки 1202–1212

```
1204 Цикл — for (uint32 i = 0; i < 2; ++i)
1206   Если (IsValidRef(ClothSimulPositionNormalBuffer[i]))
1208     Вызывает GClothBufferPool.ReleasePooledResource(MoveTemp(ClothSimulPositionNormalBuffer[i]))
1211 Вызывает Reset()
```

<a id="sym-1327239"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::UpdateClothSimulationData

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1214 · function

```
void FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::UpdateClothSimulationData(FRHICommandList & RHICmdList,TConstArrayView<FVector3f> InSimulPositions,TConstArrayView<FVector3f> InSimulNormals,uint32 RevisionNumber,const FName & AssetPathName)
```

Границы Ctags с фрагментами · строки 1214–1265

```
1221 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FGPUBaseSkinAPEXClothVertexFactory_UpdateClothSimulationData)
1223 Объявляет — const bool bSupportNoOverwrite = SupportsNoOverwriteBuffers();
1225 Объявляет — uint32 NumSimulVerts = InSimulPositions.Num();
1227 Вызывает check(IsInParallelRenderingThread())
1229 Вызывает SetCurrentRevisionNumber(RevisionNumber)
1230 Объявляет — FVertexBufferAndSRV* CurrentClothBuffer = &GetClothBufferForWriting();
1232 Записывает в NumSimulVerts значение FMath::Min(NumSimulVerts, (uint32)MAX_APEXCLOTH_VERTICES_FOR_VB)
1234 Объявляет — uint32 VectorArraySize = NumSimulVerts * sizeof(float) * 6;
1235 Если (bSupportNoOverwrite || CurrentClothBuffer->Size != GClothBufferPool.PooledSizeForCreationArguments(VectorArraySize))
1237   Вызывает GClothBufferPool.ReleasePooledResource(MoveTemp(*CurrentClothBuffer))
1238   Записывает в *CurrentClothBuffer значение GClothBufferPool.CreatePooledResource(RHICmdList, VectorArraySize)
1240 Вызывает check(IsValidRef(*CurrentClothBuffer))
1241 Вызывает CurrentClothBuffer->VertexBufferRHI->SetOwnerName(AssetPathName)
1243 Если (NumSimulVerts)
1246   Объявляет — float* RESTRICT Data = (float* RESTRICT)RHICmdList.LockBuffer(CurrentClothBuffer->VertexBufferRHI, 0, VectorArraySize, bSupportNoOverwrite ? RLM_WriteOnly_NoOverwrite : RLM_WriteOnly);
1248   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FGPUBaseSkinAPEXClothVertexFactory_UpdateClothSimulationData_CopyData)
1249   Объявляет — float* RESTRICT Pos = (float* RESTRICT) &InSimulPositions[0].X;
1250   Объявляет — float* RESTRICT Normal = (float* RESTRICT) &InSimulNormals[0].X;
1251   Цикл — for (uint32 Index = 0; Index < NumSimulVerts; Index++)
1253     Вызывает FPlatformMisc::Prefetch(Pos + PLATFORM_CACHE_LINE_SIZE)
1254     Вызывает FPlatformMisc::Prefetch(Normal + PLATFORM_CACHE_LINE_SIZE)
1256     Вызывает FMemory::Memcpy(Data, Pos, sizeof(float) * 3)
1257     Вызывает FMemory::Memcpy(Data + 3, Normal, sizeof(float) * 3)
1258     Обновляет Data операцией += с 6
1259     Обновляет Pos операцией += с 3
1260     Обновляет Normal операцией += с 3
1263   Вызывает RHICmdList.UnlockBuffer(CurrentClothBuffer->VertexBufferRHI)
```

<a id="sym-1327240"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::SetCurrentRevisionNumber

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1267 · function

```
void FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::SetCurrentRevisionNumber(uint32 RevisionNumber)
```

Границы Ctags · строки 1267–1279

```
1269 Если (bDoubleBuffer)
1272   Если (CurrentRevisionNumber != RevisionNumber)
1274     Записывает в PreviousRevisionNumber значение CurrentRevisionNumber
1275     Записывает в CurrentRevisionNumber значение RevisionNumber
1276     Записывает в CurrentBuffer значение 1 - CurrentBuffer
```

<a id="sym-1327241"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferForWriting

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1281 · function

```
FVertexBufferAndSRV & FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferForWriting()
```

Границы Ctags · строки 1281–1285

```
1283 Объявляет — uint32 Index = GetClothBufferIndexForWriting();
1284 Возвращает ClothSimulPositionNormalBuffer[Index]
```

<a id="sym-1327242"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::HasClothBufferForReading

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1287 · function

```
bool FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::HasClothBufferForReading(bool bPrevious) const
```

Границы Ctags · строки 1287–1291

```
1289 Объявляет — uint32 Index = GetClothBufferIndexForReading(bPrevious);
1290 Возвращает bEnabled && ClothSimulPositionNormalBuffer[Index].VertexBufferRHI.IsValid()
```

<a id="sym-1327243"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferForReading

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1293 · function

```
const FVertexBufferAndSRV & FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferForReading(bool bPrevious) const
```

Границы Ctags · строки 1293–1298

```
1295 Объявляет — uint32 Index = GetClothBufferIndexForReading(bPrevious);
1296 Вызывает checkf(ClothSimulPositionNormalBuffer[Index].VertexBufferRHI.IsValid(), TEXT("Index: %i Buffer0: %s Buffer1: %s"), Index, ClothSimulPositionNormalBuffer[0].VertexBufferRHI.IsValid() ? TEXT("true") : TEXT("false"), ClothSimulPositionNormalBuffer[1].VertexBufferRHI.IsValid() ? TEXT("true") : TEXT("false"))
1297 Возвращает ClothSimulPositionNormalBuffer[Index]
```

<a id="sym-1327244"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothToLocalForWriting

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1300 · function

```
FMatrix44f & FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothToLocalForWriting()
```

Границы Ctags · строки 1300–1304

```
1302 Объявляет — uint32 Index = GetClothBufferIndexForWriting();
1303 Возвращает ClothToLocal[Index]
```

<a id="sym-1327245"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothToLocalForReading

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1306 · function

```
const FMatrix44f & FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothToLocalForReading(bool bPrevious) const
```

Границы Ctags · строки 1306–1310

```
1308 Объявляет — uint32 Index = GetClothBufferIndexForReading(bPrevious);
1309 Возвращает ClothToLocal[Index]
```

<a id="sym-1327246"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexInternal

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1312 · function

```
uint32 FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexInternal(bool bPrevious) const
```

Границы Ctags · строки 1312–1327

```
1314 Объявляет — uint32 BufferIndex = 0;
1315 Если (bDoubleBuffer)
1317   Если ((CurrentRevisionNumber - PreviousRevisionNumber) > 1)
1321     Записывает в bPrevious значение false
1324   Записывает в BufferIndex значение CurrentBuffer ^ (uint32)bPrevious
1326 Возвращает BufferIndex
```

<a id="sym-1327247"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexForWriting

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1329 · function

```
uint32 FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexForWriting() const
```

Границы Ctags · строки 1329–1332

```
1331 Возвращает bDoubleBuffer ? GetClothBufferIndexInternal(false) : 0
```

<a id="sym-1327248"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexForReading

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1334 · function

```
uint32 FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexForReading(bool bPrevious) const
```

Границы Ctags · строки 1334–1349

```
1336 Объявляет — uint32 BufferIndex = 0;
1337 Если (bDoubleBuffer)
1339   Записывает в BufferIndex значение GetClothBufferIndexInternal(bPrevious)
1340   Если (!ClothSimulPositionNormalBuffer[BufferIndex].VertexBufferRHI.IsValid())
1343     Вызывает check(bPrevious)
1345     Записывает в BufferIndex значение GetClothBufferIndexInternal(false)
1348 Возвращает BufferIndex
```

<a id="sym-1327249"></a>

## TGPUSkinAPEXClothVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1360 · function

```
void TGPUSkinAPEXClothVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1360–1364

```
1362 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1363 Вызывает OutEnvironment.SetDefine(TEXT("GPUSKIN_APEX_CLOTH"),TEXT("1"))
```

<a id="sym-1327250"></a>

## TGPUSkinAPEXClothVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1367 · function

```
bool TGPUSkinAPEXClothVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 1367–1381

```
1369 Если (!IsClothEnabled(Parameters.Platform))
1371   Возвращает false
1375 Если (!Parameters.MaterialParameters.bIsUsedWithAPEXCloth && !Parameters.MaterialParameters.bIsSpecialEngineMaterial)
1377   Возвращает false
1380 Возвращает Super::ShouldCompilePermutation(Parameters)
```

<a id="sym-1327251"></a>

## TGPUSkinAPEXClothVertexFactory::SetData

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1384 · function

```
void TGPUSkinAPEXClothVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FGPUSkinDataType * InData)
```

AST · строки 1384–1397

```
1386 Объявляет — const FGPUSkinAPEXClothDataType* InClothData = (const FGPUSkinAPEXClothDataType*)(InData);
1387 Вызывает check(InClothData)
1389 Если (!this->Data)
1391   Записывает в ClothDataPtr значение new FGPUSkinAPEXClothDataType()
1392   Записывает в this->Data значение TUniquePtr<FGPUSkinDataType>(ClothDataPtr)
1395 Записывает в *ClothDataPtr значение *InClothData
1396 Вызывает FGPUBaseSkinVertexFactory::UpdateRHI(RHICmdList)
```

<a id="sym-1327252"></a>

## TGPUSkinAPEXClothVertexFactory::InitRHI

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1404 · function

```
void TGPUSkinAPEXClothVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1404–1414

```
1406 Вызывает Super::InitRHI(RHICmdList)
1409 Объявляет — FVertexDeclarationElementList Elements;
1410 Вызывает Super::AddVertexElements(Elements)
1413 Вызывает FVertexFactory::InitDeclaration(Elements)
```

<a id="sym-1327253"></a>

## IMPLEMENT_GPUSKINNING_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1416 · prototype

```
IMPLEMENT_GPUSKINNING_VERTEX_FACTORY_PARAMETER_TYPE(TGPUSkinAPEXClothVertexFactory,SF_Vertex,TGPUSkinAPEXClothVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-648)

<a id="sym-1327254"></a>

## FGPUSkinPassthroughVertexFactory::FGPUSkinPassthroughVertexFactory

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1432 · function

```
FGPUSkinPassthroughVertexFactory::FGPUSkinPassthroughVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,EVertexAttributeFlags InVertexAttributeMask,uint32 InNumVertices)
```

AST · строки 1432–1438

```
1433 Инициализирует — : FLocalVertexFactory(InFeatureLevel, "FGPUSkinPassthroughVertexFactory") , NumVertices(InNumVertices) , VertexAttributesRequested(InVertexAttributeMask)
1437 Записывает в bGPUSkinPassThrough значение true
```

<a id="sym-1327255"></a>

## FGPUSkinPassthroughVertexFactory::ResetVertexAttributes

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1440 · function

```
void FGPUSkinPassthroughVertexFactory::ResetVertexAttributes(FRHICommandListBase & RHICmdList)
```

AST · строки 1440–1455

```
1442 Цикл — for (int32 Index = 0; Index < EVertexAttribute::NumAttributes; ++Index)
1444   Если (FRHIStreamSourceSlot* Slot = StreamSourceSlots[Index])
1446     Вызывает RHICmdList.UpdateStreamSourceSlot(Slot, SourceStreamBuffers[Index])
1450 Цикл — for (int32 Index = 0; Index < EShaderResource::NumShaderResources; ++Index)
1452   Записывает в SRVs[Index] значение nullptr
1454 Записывает в UpdatedFrameNumber значение ~0U
```

<a id="sym-1327256"></a>

## FGPUSkinPassthroughVertexFactory::InitRHI

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1457 · function

```
void FGPUSkinPassthroughVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1457–1544

```
1459 Объявляет — const bool bSupportsManualVertexFetch = SupportsManualVertexFetch(GetFeatureLevel());
1462 Объявляет — const auto IsManualVertexFetch = [bSupportsManualVertexFetch] (const FVertexStreamComponent& Component) { return bSupportsManualVertexFetch && EnumHasAnyFlags(Component.VertexStreamUsage, EVertexStreamUsage::ManualFetch); };
1467 Объявляет — const auto GetVertexBufferRHI = [] (const FVertexBuffer* VertexBuffer) -> FRHIBuffer* { return VertexBuffer ? VertexBuffer->GetRHI() : GNullVertexBuffer.GetRHI(); };
1472 Если (EnumHasAnyFlags(VertexAttributesRequested, EVertexAttributeFlags::Position))
1474   Объявляет — FRHIBuffer* Buffer = GetVertexBufferRHI(Data.PositionComponent.VertexBuffer);
1475   Записывает в SourceStreamBuffers[EVertexAttribute::VertexPosition] значение Buffer
1476   Записывает в StreamSourceSlots[EVertexAttribute::VertexPosition] значение FRHIStreamSourceSlot::Create(Buffer)
1477   Записывает в Data.PositionComponent.Offset значение 0
1478   Обновляет Data.PositionComponent.VertexStreamUsage операцией |= с EVertexStreamUsage::Overridden
1479   Записывает в Data.PositionComponent.Stride значение 3 * sizeof(float)
1480   Обновляет VertexAttributesToBind операцией |= с EVertexAttributeFlags::Position
1483 Если (EnumHasAnyFlags(VertexAttributesRequested, EVertexAttributeFlags::Color))
1485   Если (!IsManualVertexFetch(Data.ColorComponent))
1487     Объявляет — FRHIBuffer* Buffer = GetVertexBufferRHI(Data.ColorComponent.VertexBuffer);
1488     Записывает в SourceStreamBuffers[EVertexAttribute::VertexColor] значение Buffer
1489     Записывает в StreamSourceSlots[EVertexAttribute::VertexColor] значение FRHIStreamSourceSlot::Create(Buffer)
1490     Записывает в Data.ColorComponent.Offset значение 0
1491     Записывает в Data.ColorComponent.Type значение VET_Color
1492     Обновляет Data.ColorComponent.VertexStreamUsage операцией |= с EVertexStreamUsage::Overridden
1493     Записывает в Data.ColorComponent.Stride значение sizeof(uint32)
1495     Обновляет VertexAttributesToBind операцией |= с EVertexAttributeFlags::Color
1499   Записывает в Data.ColorIndexMask значение ~0u
1502 Если (Data.TangentsSRV)
1504   Записывает в PreSkinnedTangentSRV значение Data.TangentsSRV
1509 Записывает в TangentFormat значение PF_R16G16B16A16_SNORM
1510 Если (IsOpenGLPlatform(GMaxRHIShaderPlatform))
1513   Записывает в TangentFormat значение PF_R16G16B16A16_SINT
1516 Если (EnumHasAnyFlags(VertexAttributesRequested, EVertexAttributeFlags::Tangent) && !IsManualVertexFetch(Data.TangentBasisComponents[0]))
1518   Объявляет — EVertexElementType VtxType = (TangentFormat == PF_R8G8B8A8_SNORM) ? VET_PackedNormal : VET_Short4N;
1519   Объявляет — uint32 Stride = (TangentFormat == PF_R8G8B8A8_SNORM) ? 8 : 16;
1520   Объявляет — uint32 Offset = (TangentFormat == PF_R8G8B8A8_SNORM) ? 4 : 8;
1522   Объявляет — FRHIBuffer* Buffer = GetVertexBufferRHI(Data.TangentBasisComponents[0].VertexBuffer);
1523   Записывает в SourceStreamBuffers[EVertexAttribute::VertexTangent] значение Buffer
1524   Записывает в StreamSourceSlots[EVertexAttribute::VertexTangent] значение FRHIStreamSourceSlot::Create(Buffer)
1525   Обновляет Data.TangentBasisComponents[0].VertexStreamUsage операцией |= с EVertexStreamUsage::Overridden
1526   Записывает в Data.TangentBasisComponents[0].Offset значение 0
1527   Записывает в Data.TangentBasisComponents[0].Type значение VtxType
1528   Записывает в Data.TangentBasisComponents[0].Stride значение Stride
1529   Обновляет Data.TangentBasisComponents[1].VertexStreamUsage операцией |= с EVertexStreamUsage::Overridden
1530   Записывает в Data.TangentBasisComponents[1].Offset значение Offset
1531   Записывает в Data.TangentBasisComponents[1].Type значение VtxType
1532   Записывает в Data.TangentBasisComponents[1].Stride значение Stride
1533   Обновляет VertexAttributesToBind операцией |= с EVertexAttributeFlags::Tangent
1536 Объявляет — FGPUSkinPassThroughFactoryLooseParameters LooseParameters;
1537 Записывает в LooseParameters.FrameNumber значение -1
1538 Записывает в LooseParameters.PositionBuffer значение GNullVertexBuffer.VertexBufferSRV
1539 Записывает в LooseParameters.PreviousPositionBuffer значение GNullVertexBuffer.VertexBufferSRV
1540 Записывает в LooseParameters.PreSkinnedTangentBuffer значение GNullVertexBuffer.VertexBufferSRV
1541 Записывает в LooseParametersUniformBuffer значение TUniformBufferRef<FGPUSkinPassThroughFactoryLooseParameters>::CreateUniformBufferImmediate(LooseParameters, UniformBuffer_MultiFrame)
1543 Вызывает FLocalVertexFactory::InitRHI(RHICmdList)
```

<a id="sym-1327257"></a>

## FGPUSkinPassthroughVertexFactory::InitRHI::__anon7b5bc42f0202

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1463 · function

```
FGPUSkinPassthroughVertexFactory::InitRHI::__anon7b5bc42f0202(const FVertexStreamComponent& Component)
```

Лямбда AST · строки 1463–1465

```
1462 Захват лямбды — [bSupportsManualVertexFetch]
1464 Возвращает bSupportsManualVertexFetch && EnumHasAnyFlags(Component.VertexStreamUsage, EVertexStreamUsage::ManualFetch)
```

<a id="sym-1327258"></a>

## FGPUSkinPassthroughVertexFactory::InitRHI::__anon7b5bc42f0302

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1468 · function

```
FRHIBuffer * FGPUSkinPassthroughVertexFactory::InitRHI::__anon7b5bc42f0302(const FVertexBuffer* VertexBuffer)
```

Лямбда AST · строки 1468–1470

```
1467 Захват лямбды — []
1469 Возвращает VertexBuffer ? VertexBuffer->GetRHI() : GNullVertexBuffer.GetRHI()
```

<a id="sym-1327259"></a>

## FGPUSkinPassthroughVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1546 · function

```
void FGPUSkinPassthroughVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,bool bSupportsManualVertexFetch,FLocalVertexFactory::FDataType & Data,FVertexDeclarationElementList & Elements)
```

AST · строки 1546–1561

```
1550 Если (!bSupportsManualVertexFetch)
1552   Записывает в Data.TangentBasisComponents[0].Type значение VET_Short4N
1553   Записывает в Data.TangentBasisComponents[0].Stride значение 16
1554   Записывает в Data.TangentBasisComponents[0].Offset значение 0
1555   Записывает в Data.TangentBasisComponents[1].Type значение VET_Short4N
1556   Записывает в Data.TangentBasisComponents[1].Stride значение 16
1557   Записывает в Data.TangentBasisComponents[1].Offset значение 8
1560 Возвращает FLocalVertexFactory::GetVertexElements(FeatureLevel, InputStreamType, bSupportsManualVertexFetch, Data, Elements)
```

<a id="sym-1327260"></a>

## FGPUSkinPassthroughVertexFactory::UpdateUniformBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1563 · function

```
void FGPUSkinPassthroughVertexFactory::UpdateUniformBuffer(FRHICommandListBase & RHICmdList,const FGPUBaseSkinVertexFactory * InSourceVertexFactory)
```

AST · строки 1563–1578

```
1565 Если (RHISupportsManualVertexFetch(GetFeatureLevelShaderPlatform(GetFeatureLevel())))
1567   Записывает в Data.TangentsSRV значение SRVs[EShaderResource::Tangent] ? SRVs[EShaderResource::Tangent] : (FRHIShaderResourceView*)InSourceVertexFactory->GetTangentsSRV()
1568   Записывает в Data.ColorComponentsSRV значение SRVs[EShaderResource::Color] ? SRVs[EShaderResource::Color] : (FRHIShaderResourceView*)InSourceVertexFactory->GetColorComponentsSRV()
1569   Записывает в Data.ColorIndexMask значение SRVs[EShaderResource::Color] ? Data.ColorIndexMask : InSourceVertexFactory->GetColorIndexMask()
1570   Записывает в Data.TextureCoordinatesSRV значение SRVs[EShaderResource::TexCoord] ? SRVs[EShaderResource::TexCoord] : (FRHIShaderResourceView*)InSourceVertexFactory->GetTextureCoordinatesSRV()
1572   Объявляет — const int32 DefaultBaseVertexIndex = 0;
1573   Объявляет — const int32 DefaultPreSkinBaseVertexIndex = 0;
1574   Объявляет — FLocalVertexFactoryUniformShaderParameters Parameters;
1575   Вызывает GetLocalVFUniformShaderParameters(Parameters, this, Data.LODLightmapDataIndex, nullptr, DefaultBaseVertexIndex, DefaultPreSkinBaseVertexIndex)
1576   Вызывает UniformBuffer.UpdateUniformBufferImmediate(RHICmdList, Parameters)
```

<a id="sym-1327261"></a>

## FGPUSkinPassthroughVertexFactory::UpdateLooseUniformBuffer

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1580 · function

```
void FGPUSkinPassthroughVertexFactory::UpdateLooseUniformBuffer(FRHICommandListBase & RHICmdList,FGPUBaseSkinVertexFactory const * InSourceVertexFactory,uint32 InFrameNumber)
```

AST · строки 1580–1598

```
1582 Объявляет — FRHIShaderResourceView* PositionSRV = SRVs[EShaderResource::Position] != nullptr ? SRVs[EShaderResource::Position] : (FRHIShaderResourceView*)InSourceVertexFactory->GetPositionsSRV();
1583 Объявляет — FRHIShaderResourceView* PrevPositionSRV = SRVs[EShaderResource::PreviousPosition] != nullptr ? SRVs[EShaderResource::PreviousPosition] : PositionSRV;
1585 Объявляет — FGPUSkinPassThroughFactoryLooseParameters Parameters;
1586 Записывает в Parameters.FrameNumber значение InFrameNumber
1587 Записывает в Parameters.PositionBuffer значение PositionSRV
1588 Записывает в Parameters.PreviousPositionBuffer значение PrevPositionSRV
1589 Если (PreSkinnedTangentSRV)
1591   Записывает в Parameters.PreSkinnedTangentBuffer значение PreSkinnedTangentSRV
1593 Иначе
1595   Записывает в Parameters.PreSkinnedTangentBuffer значение GNullVertexBuffer.VertexBufferSRV
1597 Вызывает LooseParametersUniformBuffer.UpdateUniformBufferImmediate(RHICmdList, Parameters)
```

<a id="sym-1327262"></a>

## FGPUSkinPassthroughVertexFactory::SetVertexAttributes

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1600 · function

```
void FGPUSkinPassthroughVertexFactory::SetVertexAttributes(FRHICommandListBase & RHICmdList,FGPUBaseSkinVertexFactory const * InSourceVertexFactory,FAddVertexAttributeDesc const & InDesc)
```

AST · строки 1600–1653

```
1603 Объявляет — bool bNeedUniformBufferUpdate = false;
1604 Объявляет — bool bNeedLooseUniformBufferUpdate = false;
1605 Цикл — for (int32 Index = 0; Index < EShaderResource::NumShaderResources; ++Index)
1607   Если (SRVs[Index] != InDesc.SRVs[Index])
1609     Записывает в SRVs[Index] значение InDesc.SRVs[Index]
1611     Если (Index == EShaderResource::Position || Index == EShaderResource::PreviousPosition)
1614       Записывает в bNeedLooseUniformBufferUpdate значение true
1616     Иначе
1619       Записывает в bNeedUniformBufferUpdate значение true
1624 Если (bNeedUniformBufferUpdate || bNeedLooseUniformBufferUpdate)
1626   Цикл — for (int32 Index = 0; Index < EVertexAttribute::NumAttributes; ++Index)
1628     Если (FRHIStreamSourceSlot* Slot = StreamSourceSlots[Index])
1630       Вызывает RHICmdList.UpdateStreamSourceSlot(Slot, InDesc.StreamBuffers[Index] ? InDesc.StreamBuffers[Index] : SourceStreamBuffers[Index])
1635 Если (UpdatedFrameNumber != InDesc.FrameNumber)
1638   Записывает в UpdatedFrameNumber значение InDesc.FrameNumber
1639   Записывает в bNeedLooseUniformBufferUpdate значение true
1642 Если (bNeedUniformBufferUpdate)
1645   Вызывает UpdateUniformBuffer(RHICmdList, InSourceVertexFactory)
1648 Если (bNeedLooseUniformBufferUpdate)
1651   Вызывает UpdateLooseUniformBuffer(RHICmdList, InSourceVertexFactory, InDesc.FrameNumber)
```

<a id="sym-1327263"></a>

## FGPUSkinPassthroughVertexFactory::GetOverrideVertexStreams

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1655 · function

```
void FGPUSkinPassthroughVertexFactory::GetOverrideVertexStreams(FVertexInputStreamArray & VertexStreams) const
```

AST · строки 1655–1664

```
1657 Цикл — for (int32 Index = 0; Index < EVertexAttribute::NumAttributes; ++Index)
1659   Если (EnumHasAnyFlags(VertexAttributesToBind, static_cast<EVertexAttributeFlags>(1 << Index)))
1661     Вызывает VertexStreams.Emplace(Index, 0, StreamSourceSlots[Index])
```

<a id="sym-1327264"></a>

## FGPUBaseSkinVertexFactory::FUpdateScope::FUpdateScope

Source/Runtime/Engine/Private/GPUSkinVertexFactory.cpp, строка 1666 · function

```
FGPUBaseSkinVertexFactory::FUpdateScope::FUpdateScope()
```

Границы Ctags · строки 1666–1669

```
1669 Пустое тело функции.
```

<a id="sym-1327265"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/GPUSort.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGPUSort,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1327266"></a>

## SetRadixSortShaderCompilerEnvironment

Source/Runtime/Engine/Private/GPUSort.cpp, строка 43 · function

```
void SetRadixSortShaderCompilerEnvironment(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 43–50

```
45 Вызывает OutEnvironment.SetDefine( TEXT("RADIX_BITS"), RADIX_BITS )
46 Вызывает OutEnvironment.SetDefine( TEXT("THREAD_COUNT"), THREAD_COUNT )
47 Вызывает OutEnvironment.SetDefine( TEXT("KEYS_PER_LOOP"), KEYS_PER_LOOP )
48 Вызывает OutEnvironment.SetDefine( TEXT("MAX_GROUP_COUNT"), MAX_GROUP_COUNT )
49 Вызывает OutEnvironment.CompilerFlags.Add( CFLAG_StandardOptimization )
```

<a id="sym-1327267"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/GPUSort.cpp, строка 57 · prototype

```
FRadixSortParameters, SHADER_PARAMETER(uint32,RadixShift)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1327268"></a>

## FSortOffsetBuffers::InitRHI

Source/Runtime/Engine/Private/GPUSort.cpp, строка 89 · function

```
void FSortOffsetBuffers::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 89–113

```
91 Объявляет — const int32 OffsetsCount = DIGIT_COUNT * MAX_GROUP_COUNT;
92 Объявляет — const int32 OffsetsBufferSize = OffsetsCount * sizeof(uint32);
94 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("SortOffset"), OffsetsBufferSize) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::UnorderedAccess) .DetermineInitialState();
99 Цикл — for (int32 BufferIndex = 0; BufferIndex < 2; ++BufferIndex)
101   Записывает в Buffers[BufferIndex] значение RHICmdList.CreateBuffer(CreateDesc)
102   Записывает в BufferSRVs[BufferIndex] значение RHICmdList.CreateShaderResourceView( Buffers[BufferIndex], FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
107   Записывает в BufferUAVs[BufferIndex] значение RHICmdList.CreateUnorderedAccessView( Buffers[BufferIndex], FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-1327269"></a>

## FSortOffsetBuffers::ReleaseRHI

Source/Runtime/Engine/Private/GPUSort.cpp, строка 118 · function

```
void FSortOffsetBuffers::ReleaseRHI()
```

AST · строки 118–126

```
120 Цикл — for ( int32 BufferIndex = 0; BufferIndex < 2; ++BufferIndex )
122   Вызывает BufferUAVs[BufferIndex].SafeRelease()
123   Вызывает BufferSRVs[BufferIndex].SafeRelease()
124   Вызывает Buffers[BufferIndex].SafeRelease()
```

<a id="sym-1327270"></a>

## FSortOffsetBuffers::GetOffsets

Source/Runtime/Engine/Private/GPUSort.cpp, строка 133 · function

```
void FSortOffsetBuffers::GetOffsets(FRHICommandListBase & RHICmdList,TArray<uint32> & OutOffsets,int32 BufferIndex)
```

AST · строки 133–143

```
135 Объявляет — const int32 OffsetsCount = DIGIT_COUNT * MAX_GROUP_COUNT;
136 Объявляет — const int32 OffsetsBufferSize = OffsetsCount * sizeof(uint32);
138 Вызывает OutOffsets.Empty( OffsetsCount )
139 Вызывает OutOffsets.AddUninitialized( OffsetsCount )
140 Объявляет — uint32* MappedOffsets = (uint32*)RHICmdList.LockBuffer( Buffers[BufferIndex], 0, OffsetsBufferSize, RLM_ReadOnly );
141 Вызывает FMemory::Memcpy( OutOffsets.GetData(), MappedOffsets, OffsetsBufferSize )
142 Вызывает RHICmdList.UnlockBuffer( Buffers[BufferIndex] )
```

<a id="sym-1327271"></a>

## FSortOffsetBuffers::DumpOffsets

Source/Runtime/Engine/Private/GPUSort.cpp, строка 149 · function

```
void FSortOffsetBuffers::DumpOffsets(FRHICommandListBase & RHICmdList,int32 BufferIndex)
```

AST · строки 149–169

```
151 Объявляет — TArray<uint32> Offsets;
152 Объявляет — uint32 GrandTotal = 0;
154 Вызывает GetOffsets(RHICmdList, Offsets, BufferIndex)
155 Цикл — for (int32 GroupIndex = 0; GroupIndex < MAX_GROUP_COUNT; ++GroupIndex)
157   Объявляет — uint32 DigitTotal = 0;
158   Объявляет — FString GroupOffsets;
159   Цикл — for (int32 DigitIndex = 0; DigitIndex < DIGIT_COUNT; ++DigitIndex)
161     Объявляет — const uint32 Value = Offsets[GroupIndex * DIGIT_COUNT + DigitIndex];
162     Обновляет GroupOffsets операцией += с FString::Printf(TEXT(" %04d"), Value)
163     Обновляет DigitTotal операцией += с Value
164     Обновляет GrandTotal операцией += с Value
166   Вызывает UE_LOGF(LogGPUSort, Log, "%ls = %u", *GroupOffsets, DigitTotal)
168 Вызывает UE_LOGF(LogGPUSort, Log, "Total: %u", GrandTotal)
```

<a id="sym-1327272"></a>

## FRadixSortParametersBuffer::InitRHI

Source/Runtime/Engine/Private/GPUSort.cpp, строка 191 · function

```
void FRadixSortParametersBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 191–204

```
193 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FRadixSortParametersBuffer"), sizeof(FRadixSortParameters)) .AddUsage(EBufferUsageFlags::Volatile | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
198 Записывает в SortParametersBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
199 Записывает в SortParametersBufferSRV значение RHICmdList.CreateShaderResourceView( SortParametersBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-1327273"></a>

## FRadixSortParametersBuffer::ReleaseRHI

Source/Runtime/Engine/Private/GPUSort.cpp, строка 209 · function

```
void FRadixSortParametersBuffer::ReleaseRHI()
```

AST · строки 209–213

```
211 Вызывает SortParametersBufferSRV.SafeRelease()
212 Вызывает SortParametersBufferRHI.SafeRelease()
```

<a id="sym-1327274"></a>

## FRadixSortClearOffsetsCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/GPUSort.cpp, строка 227 · prototype

```
FRadixSortClearOffsetsCS::DECLARE_SHADER_TYPE(FRadixSortClearOffsetsCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1327275"></a>

## FRadixSortClearOffsetsCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSort.cpp, строка 230 · function

```
void FRadixSortClearOffsetsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 230–235

```
232 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
233 Вызывает OutEnvironment.SetDefine(TEXT("RADIX_SORT_CLEAR_OFFSETS"), 1)
234 Вызывает SetRadixSortShaderCompilerEnvironment(OutEnvironment)
```

<a id="sym-1327276"></a>

## FRadixSortClearOffsetsCS::FRadixSortClearOffsetsCS

Source/Runtime/Engine/Private/GPUSort.cpp, строка 238 · prototype

```
FRadixSortClearOffsetsCS::FRadixSortClearOffsetsCS()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1327277"></a>

## FRadixSortClearOffsetsCS::FRadixSortClearOffsetsCS

Source/Runtime/Engine/Private/GPUSort.cpp, строка 241 · function

```
FRadixSortClearOffsetsCS::FRadixSortClearOffsetsCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 241–245

```
242 Инициализирует — : FGlobalShader(Initializer)
244 Вызывает OutOffsets.Bind( Initializer.ParameterMap, TEXT("OutOffsets") )
```

<a id="sym-1327278"></a>

## FRadixSortClearOffsetsCS::SetParameters

Source/Runtime/Engine/Private/GPUSort.cpp, строка 247 · function

```
void FRadixSortClearOffsetsCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHIUnorderedAccessView * OutOffsetsUAV)
```

Передаёт управление SetUAVParameter с аргументами BatchedParameters, OutOffsets, OutOffsetsUAV. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает SetUAVParameter(BatchedParameters, OutOffsets, OutOffsetsUAV)
```

<a id="sym-1327279"></a>

## FRadixSortClearOffsetsCS::UnsetParameters

Source/Runtime/Engine/Private/GPUSort.cpp, строка 252 · function

```
void FRadixSortClearOffsetsCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

Передаёт управление UnsetUAVParameter с аргументами BatchedUnbinds, OutOffsets. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает UnsetUAVParameter(BatchedUnbinds, OutOffsets)
```

<a id="sym-1327280"></a>

## FRadixSortClearOffsetsCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 260 · prototype

```
FRadixSortClearOffsetsCS::LAYOUT_FIELD(FShaderResourceParameter,OutOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer to which offsets will be written.
```

<a id="sym-1327281"></a>

## FRadixSortUpsweepCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/GPUSort.cpp, строка 272 · prototype

```
FRadixSortUpsweepCS::DECLARE_SHADER_TYPE(FRadixSortUpsweepCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1327282"></a>

## FRadixSortUpsweepCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSort.cpp, строка 276 · function

```
void FRadixSortUpsweepCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 276–281

```
278 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
279 Вызывает OutEnvironment.SetDefine( TEXT("RADIX_SORT_UPSWEEP"), 1 )
280 Вызывает SetRadixSortShaderCompilerEnvironment( OutEnvironment )
```

<a id="sym-1327283"></a>

## FRadixSortUpsweepCS::FRadixSortUpsweepCS

Source/Runtime/Engine/Private/GPUSort.cpp, строка 284 · function

```
FRadixSortUpsweepCS::FRadixSortUpsweepCS()
```

AST · строки 284–286

```
285 Пустое тело функции.
```

<a id="sym-1327284"></a>

## FRadixSortUpsweepCS::FRadixSortUpsweepCS

Source/Runtime/Engine/Private/GPUSort.cpp, строка 289 · function

```
FRadixSortUpsweepCS::FRadixSortUpsweepCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 289–295

```
290 Инициализирует — : FGlobalShader(Initializer)
292 Вызывает RadixSortParameterBuffer.Bind( Initializer.ParameterMap, TEXT("RadixSortParameterBuffer") )
293 Вызывает InKeys.Bind( Initializer.ParameterMap, TEXT("InKeys") )
294 Вызывает OutOffsets.Bind( Initializer.ParameterMap, TEXT("OutOffsets") )
```

<a id="sym-1327285"></a>

## FRadixSortUpsweepCS::RequiresConstantBufferWorkaround

Source/Runtime/Engine/Private/GPUSort.cpp, строка 301 · function

```
bool FRadixSortUpsweepCS::RequiresConstantBufferWorkaround() const
```

Возвращает результат RadixSortParameterBuffer.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает RadixSortParameterBuffer.IsBound()
```

<a id="sym-1327286"></a>

## FRadixSortUpsweepCS::SetParameters

Source/Runtime/Engine/Private/GPUSort.cpp, строка 306 · function

```
void FRadixSortUpsweepCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FRadixSortUniformBufferRef & SortUniformBufferRef,FRHIUnorderedAccessView * OutOffsetsUAV,FRHIShaderResourceView * InKeysSRV,const FRadixSortUniformBufferRef & RadixSortUniformBuffer,FRHIShaderResourceView * RadixSortParameterBufferSRV)
```

AST · строки 306–313

```
308 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FRadixSortParameters>(), SortUniformBufferRef)
310 Вызывает SetUAVParameter(BatchedParameters, OutOffsets, OutOffsetsUAV)
311 Вызывает SetSRVParameter(BatchedParameters, InKeys, InKeysSRV)
312 Вызывает SetSRVParameter(BatchedParameters, RadixSortParameterBuffer, RadixSortParameterBufferSRV)
```

<a id="sym-1327287"></a>

## FRadixSortUpsweepCS::UnsetParameters

Source/Runtime/Engine/Private/GPUSort.cpp, строка 315 · function

```
void FRadixSortUpsweepCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

AST · строки 315–320

```
317 Вызывает UnsetSRVParameter(BatchedUnbinds, RadixSortParameterBuffer)
318 Вызывает UnsetSRVParameter(BatchedUnbinds, InKeys)
319 Вызывает UnsetUAVParameter(BatchedUnbinds, OutOffsets)
```

<a id="sym-1327288"></a>

## FRadixSortUpsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 324 · prototype

```
FRadixSortUpsweepCS::LAYOUT_FIELD(FShaderResourceParameter,RadixSortParameterBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Uniform parameters stored in a vertex buffer, used to workaround an NVIDIA driver bug.
```

<a id="sym-1327289"></a>

## FRadixSortUpsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 326 · prototype

```
FRadixSortUpsweepCS::LAYOUT_FIELD(FShaderResourceParameter,InKeys)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer containing input keys.
```

<a id="sym-1327290"></a>

## FRadixSortUpsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 328 · prototype

```
FRadixSortUpsweepCS::LAYOUT_FIELD(FShaderResourceParameter,OutOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer to which offsets will be written.
```

<a id="sym-1327291"></a>

## FRadixSortSpineCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/GPUSort.cpp, строка 340 · prototype

```
FRadixSortSpineCS::DECLARE_SHADER_TYPE(FRadixSortSpineCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1327292"></a>

## FRadixSortSpineCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSort.cpp, строка 344 · function

```
void FRadixSortSpineCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 344–349

```
346 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
347 Вызывает OutEnvironment.SetDefine( TEXT("RADIX_SORT_SPINE"), 1 )
348 Вызывает SetRadixSortShaderCompilerEnvironment( OutEnvironment )
```

<a id="sym-1327293"></a>

## FRadixSortSpineCS::FRadixSortSpineCS

Source/Runtime/Engine/Private/GPUSort.cpp, строка 352 · function

```
FRadixSortSpineCS::FRadixSortSpineCS()
```

AST · строки 352–354

```
353 Пустое тело функции.
```

<a id="sym-1327294"></a>

## FRadixSortSpineCS::FRadixSortSpineCS

Source/Runtime/Engine/Private/GPUSort.cpp, строка 357 · function

```
FRadixSortSpineCS::FRadixSortSpineCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 357–362

```
358 Инициализирует — : FGlobalShader(Initializer)
360 Вызывает InOffsets.Bind( Initializer.ParameterMap, TEXT("InOffsets") )
361 Вызывает OutOffsets.Bind( Initializer.ParameterMap, TEXT("OutOffsets") )
```

<a id="sym-1327295"></a>

## FRadixSortSpineCS::SetParameters

Source/Runtime/Engine/Private/GPUSort.cpp, строка 364 · function

```
void FRadixSortSpineCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHIUnorderedAccessView * OutOffsetsUAV,FRHIShaderResourceView * InOffsetsSRV)
```

AST · строки 364–368

```
366 Вызывает SetUAVParameter(BatchedParameters, OutOffsets, OutOffsetsUAV)
367 Вызывает SetSRVParameter(BatchedParameters, InOffsets, InOffsetsSRV)
```

<a id="sym-1327296"></a>

## FRadixSortSpineCS::UnsetParameters

Source/Runtime/Engine/Private/GPUSort.cpp, строка 370 · function

```
void FRadixSortSpineCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

AST · строки 370–374

```
372 Вызывает UnsetSRVParameter(BatchedUnbinds, InOffsets)
373 Вызывает UnsetUAVParameter(BatchedUnbinds, OutOffsets)
```

<a id="sym-1327297"></a>

## FRadixSortSpineCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 379 · prototype

```
FRadixSortSpineCS::LAYOUT_FIELD(FShaderResourceParameter,InOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer containing input offsets.
```

<a id="sym-1327298"></a>

## FRadixSortSpineCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 381 · prototype

```
FRadixSortSpineCS::LAYOUT_FIELD(FShaderResourceParameter,OutOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer to which offsets will be written.
```

<a id="sym-1327299"></a>

## FRadixSortDownsweepCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/GPUSort.cpp, строка 394 · prototype

```
FRadixSortDownsweepCS::DECLARE_SHADER_TYPE(FRadixSortDownsweepCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1327300"></a>

## FRadixSortDownsweepCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSort.cpp, строка 398 · function

```
void FRadixSortDownsweepCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 398–404

```
400 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
401 Вызывает OutEnvironment.SetDefine( TEXT("RADIX_SORT_DOWNSWEEP"), 1 )
402 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_StandardOptimization)
403 Вызывает SetRadixSortShaderCompilerEnvironment( OutEnvironment )
```

<a id="sym-1327301"></a>

## FRadixSortDownsweepCS::FRadixSortDownsweepCS

Source/Runtime/Engine/Private/GPUSort.cpp, строка 407 · function

```
FRadixSortDownsweepCS::FRadixSortDownsweepCS()
```

AST · строки 407–409

```
408 Пустое тело функции.
```

<a id="sym-1327302"></a>

## FRadixSortDownsweepCS::FRadixSortDownsweepCS

Source/Runtime/Engine/Private/GPUSort.cpp, строка 412 · function

```
FRadixSortDownsweepCS::FRadixSortDownsweepCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 412–421

```
413 Инициализирует — : FGlobalShader(Initializer)
415 Вызывает RadixSortParameterBuffer.Bind( Initializer.ParameterMap, TEXT("RadixSortParameterBuffer") )
416 Вызывает InKeys.Bind( Initializer.ParameterMap, TEXT("InKeys") )
417 Вызывает InValues.Bind( Initializer.ParameterMap, TEXT("InValues") )
418 Вызывает InOffsets.Bind( Initializer.ParameterMap, TEXT("InOffsets") )
419 Вызывает OutKeys.Bind( Initializer.ParameterMap, TEXT("OutKeys") )
420 Вызывает OutValues.Bind( Initializer.ParameterMap, TEXT("OutValues") )
```

<a id="sym-1327303"></a>

## FRadixSortDownsweepCS::RequiresConstantBufferWorkaround

Source/Runtime/Engine/Private/GPUSort.cpp, строка 427 · function

```
bool FRadixSortDownsweepCS::RequiresConstantBufferWorkaround() const
```

Возвращает результат RadixSortParameterBuffer.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает RadixSortParameterBuffer.IsBound()
```

<a id="sym-1327304"></a>

## FRadixSortDownsweepCS::SetParameters

Source/Runtime/Engine/Private/GPUSort.cpp, строка 432 · function

```
void FRadixSortDownsweepCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FRadixSortUniformBufferRef & SortUniformBufferRef,FRHIUnorderedAccessView * OutKeysUAV,FRHIUnorderedAccessView * OutValuesUAV,FRHIShaderResourceView * InKeysSRV,FRHIShaderResourceView * InValuesSRV,FRHIShaderResourceView * InOffsetsSRV,FRHIShaderResourceView * RadixSortParameterBufferSRV)
```

AST · строки 432–451

```
442 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FRadixSortParameters>(), SortUniformBufferRef)
444 Вызывает SetUAVParameter(BatchedParameters, OutKeys, OutKeysUAV)
445 Вызывает SetUAVParameter(BatchedParameters, OutValues, OutValuesUAV)
447 Вызывает SetSRVParameter(BatchedParameters, RadixSortParameterBuffer, RadixSortParameterBufferSRV)
448 Вызывает SetSRVParameter(BatchedParameters, InKeys, InKeysSRV)
449 Вызывает SetSRVParameter(BatchedParameters, InValues, InValuesSRV)
450 Вызывает SetSRVParameter(BatchedParameters, InOffsets, InOffsetsSRV)
```

<a id="sym-1327305"></a>

## FRadixSortDownsweepCS::UnsetParameters

Source/Runtime/Engine/Private/GPUSort.cpp, строка 453 · function

```
void FRadixSortDownsweepCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

AST · строки 453–461

```
455 Вызывает UnsetSRVParameter(BatchedUnbinds, RadixSortParameterBuffer)
456 Вызывает UnsetSRVParameter(BatchedUnbinds, InKeys)
457 Вызывает UnsetSRVParameter(BatchedUnbinds, InValues)
458 Вызывает UnsetSRVParameter(BatchedUnbinds, InOffsets)
459 Вызывает UnsetUAVParameter(BatchedUnbinds, OutKeys)
460 Вызывает UnsetUAVParameter(BatchedUnbinds, OutValues)
```

<a id="sym-1327306"></a>

## FRadixSortDownsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 465 · prototype

```
FRadixSortDownsweepCS::LAYOUT_FIELD(FShaderResourceParameter,RadixSortParameterBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Uniform parameters stored in a vertex buffer, used to workaround an NVIDIA driver bug.
```

<a id="sym-1327307"></a>

## FRadixSortDownsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 467 · prototype

```
FRadixSortDownsweepCS::LAYOUT_FIELD(FShaderResourceParameter,InKeys)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer containing input keys.
```

<a id="sym-1327308"></a>

## FRadixSortDownsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 469 · prototype

```
FRadixSortDownsweepCS::LAYOUT_FIELD(FShaderResourceParameter,InValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer containing input values.
```

<a id="sym-1327309"></a>

## FRadixSortDownsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 471 · prototype

```
FRadixSortDownsweepCS::LAYOUT_FIELD(FShaderResourceParameter,InOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer from which offsets will be read.
```

<a id="sym-1327310"></a>

## FRadixSortDownsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 473 · prototype

```
FRadixSortDownsweepCS::LAYOUT_FIELD(FShaderResourceParameter,OutKeys)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer to which sorted keys will be written.
```

<a id="sym-1327311"></a>

## FRadixSortDownsweepCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSort.cpp, строка 475 · prototype

```
FRadixSortDownsweepCS::LAYOUT_FIELD(FShaderResourceParameter,OutValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The buffer to which sorted values will be written.
```

<a id="sym-1327312"></a>

## GetGPUSortPassCount

Source/Runtime/Engine/Private/GPUSort.cpp, строка 486 · function

```
int32 GetGPUSortPassCount(uint32 KeyMask)
```

AST · строки 486–504

```
488 Объявляет — const int32 BitCount = GPUSORT_BITCOUNT;
489 Объявляет — const int32 PassCount = BitCount / RADIX_BITS;
491 Объявляет — int32 PassesRequired = 0;
493 Объявляет — uint32 PassBits = DIGIT_COUNT - 1;
494 Цикл — for (int32 PassIndex = 0; PassIndex < PassCount; ++PassIndex)
497   Если ((PassBits & KeyMask) != 0)
499     Операция — ++PassesRequired
501   Обновляет PassBits операцией <<= с RADIX_BITS
503 Возвращает PassesRequired
```

<a id="sym-1327313"></a>

## SortGPUBuffers

Source/Runtime/Engine/Private/GPUSort.cpp, строка 515 · function

```
int32 SortGPUBuffers(FRHICommandList & RHICmdList,FGPUSortBuffers SortBuffers,int32 BufferIndex,uint32 KeyMask,int32 Count,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 515–695

```
517 Объявляет — FRadixSortParameters SortParameters;
518 Объявляет — FRadixSortUniformBufferRef SortUniformBufferRef;
519 Объявляет — const bool bDebugOffsets = GbSortDebugOffsets;
520 Объявляет — const bool bDebugSort = GbSortDebug;
522 Вызывает SCOPED_DRAW_EVENTF(RHICmdList, SortGPU, TEXT("Sort(%d)"), Count)
525 Объявляет — const int32 TileCount = Count / TILE_SIZE;
528 Объявляет — int32 GroupCount = TileCount;
529 Если ( GroupCount > MAX_GROUP_COUNT )
531   Записывает в GroupCount значение MAX_GROUP_COUNT
533 Иначе
533   Если ( GroupCount == 0 )
535     Записывает в GroupCount значение 1
539 Объявляет — const int32 TilesPerGroup = TileCount / GroupCount;
542 Объявляет — const int32 ExtraTileCount = TileCount % GroupCount;
545 Объявляет — const int32 ExtraKeyCount = Count % TILE_SIZE;
548 Объявляет — const int32 BitCount = GPUSORT_BITCOUNT;
549 Объявляет — const int32 PassCount = BitCount / RADIX_BITS;
552 Записывает в SortParameters.RadixShift значение 0
553 Записывает в SortParameters.TilesPerGroup значение TilesPerGroup
554 Записывает в SortParameters.ExtraTileCount значение ExtraTileCount
555 Записывает в SortParameters.ExtraKeyCount значение ExtraKeyCount
556 Записывает в SortParameters.GroupCount значение GroupCount
559 Объявляет — auto ShaderMap = GetGlobalShaderMap(FeatureLevel);
560 Объявляет — TShaderMapRef<FRadixSortClearOffsetsCS> ClearOffsetsCS(ShaderMap);
561 Объявляет — TShaderMapRef<FRadixSortUpsweepCS> UpsweepCS(ShaderMap);
562 Объявляет — TShaderMapRef<FRadixSortSpineCS> SpineCS(ShaderMap);
563 Объявляет — TShaderMapRef<FRadixSortDownsweepCS> DownsweepCS(ShaderMap);
566 Вызывает check( UpsweepCS->RequiresConstantBufferWorkaround() == DownsweepCS->RequiresConstantBufferWorkaround() )
567 Объявляет — const bool bUseConstantBufferWorkaround = UpsweepCS->RequiresConstantBufferWorkaround();
572 Объявляет — uint32 PassBits = DIGIT_COUNT - 1;
573 Цикл — for ( int32 PassIndex = 0; PassIndex < PassCount; ++PassIndex )
576   Если ( (PassBits & KeyMask) != 0 )
579     Если ( bUseConstantBufferWorkaround )
581       Объявляет — void* ParameterBuffer = RHICmdList.LockBuffer( GRadixSortParametersBuffer.SortParametersBufferRHI, 0, sizeof(FRadixSortParameters), RLM_WriteOnly );
582       Вызывает FMemory::Memcpy( ParameterBuffer, &SortParameters, sizeof(FRadixSortParameters) )
583       Вызывает RHICmdList.UnlockBuffer( GRadixSortParametersBuffer.SortParametersBufferRHI )
585     Иначе
587       Записывает в SortUniformBufferRef значение FRadixSortUniformBufferRef::CreateUniformBufferImmediate( SortParameters, UniformBuffer_SingleDraw )
591     Вызывает RHICmdList.Transition({ FRHITransitionInfo(GSortOffsetBuffers.BufferUAVs[0], ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
596     Вызывает SetComputePipelineState(RHICmdList, ClearOffsetsCS.GetComputeShader())
597     Вызывает SetShaderParametersLegacyCS(RHICmdList, ClearOffsetsCS, GSortOffsetBuffers.BufferUAVs[0])
599     Вызывает DispatchComputeShader(RHICmdList, ClearOffsetsCS.GetShader(), 1, 1 ,1 )
601     Вызывает UnsetShaderParametersLegacyCS(RHICmdList, ClearOffsetsCS)
604     Вызывает RHICmdList.Transition({ FRHITransitionInfo(SortBuffers.RemoteKeyUAVs[BufferIndex], ERHIAccess::Unknown, ERHIAccess::SRVCompute), FRHITransitionInfo(GSortOffsetBuffers.BufferUAVs[0], ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
610     Вызывает SetComputePipelineState(RHICmdList, UpsweepCS.GetComputeShader())
612     Вызывает SetShaderParametersLegacyCS(RHICmdList, UpsweepCS, SortUniformBufferRef, GSortOffsetBuffers.BufferUAVs[0], SortBuffers.RemoteKeySRVs[BufferIndex], SortUniformBufferRef, GRadixSortParametersBuffer.SortParametersBufferSRV)
614     Вызывает DispatchComputeShader(RHICmdList, UpsweepCS.GetShader(), GroupCount, 1, 1)
616     Вызывает UnsetShaderParametersLegacyCS(RHICmdList, UpsweepCS)
619     Вызывает RHICmdList.Transition({ FRHITransitionInfo(GSortOffsetBuffers.BufferUAVs[0], ERHIAccess::UAVCompute, ERHIAccess::SRVCompute), FRHITransitionInfo(GSortOffsetBuffers.BufferUAVs[1], ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
624     Если (bDebugOffsets)
626       Вызывает UE_LOGF(LogGPUSort, Log, "\n========== UPSWEEP ==========")
627       Вызывает GSortOffsetBuffers.DumpOffsets(RHICmdList, 0)
631     Вызывает SetComputePipelineState(RHICmdList, SpineCS.GetComputeShader())
632     Вызывает SetShaderParametersLegacyCS(RHICmdList, SpineCS, GSortOffsetBuffers.BufferUAVs[1], GSortOffsetBuffers.BufferSRVs[0])
634     Вызывает DispatchComputeShader(RHICmdList, SpineCS.GetShader(), 1, 1, 1 )
636     Вызывает UnsetShaderParametersLegacyCS(RHICmdList, SpineCS)
638     Если (bDebugOffsets)
640       Вызывает UE_LOGF(LogGPUSort, Log, "\n========== SPINE ==========")
641       Вызывает GSortOffsetBuffers.DumpOffsets(RHICmdList, 1)
644     Вызывает RHICmdList.Transition({ FRHITransitionInfo(GSortOffsetBuffers.BufferUAVs[1], ERHIAccess::UAVCompute, ERHIAccess::SRVCompute), FRHITransitionInfo(SortBuffers.RemoteKeyUAVs[BufferIndex ^ 0x1], ERHIAccess::Unknown, ERHIAccess::UAVCompute), FRHITransitionInfo(SortBuffers.RemoteValueUAVs[BufferIndex ^ 0x1], ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
650     Объявляет — const bool bIsLastPass = ((PassBits << RADIX_BITS) & KeyMask) == 0;
652     Вызывает SetComputePipelineState(RHICmdList, DownsweepCS.GetComputeShader())
655     Объявляет — FRHIUnorderedAccessView* ValuesUAV = nullptr;
656     Если (bIsLastPass && SortBuffers.FinalValuesUAV)
658       Записывает в ValuesUAV значение SortBuffers.FinalValuesUAV
660       Вызывает RHICmdList.Transition(FRHITransitionInfo(ValuesUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
662     Иначе
664       Записывает в ValuesUAV значение SortBuffers.RemoteValueUAVs[BufferIndex ^ 0x1]
667     Объявляет — FRHIShaderResourceView* ValuesSRV = (PassIndex == 0 && SortBuffers.FirstValuesSRV) ? SortBuffers.FirstValuesSRV : SortBuffers.RemoteValueSRVs[BufferIndex];
669     Вызывает SetShaderParametersLegacyCS(RHICmdList, DownsweepCS, SortUniformBufferRef, SortBuffers.RemoteKeyUAVs[BufferIndex ^ 0x1], ValuesUAV, SortBuffers.RemoteKeySRVs[BufferIndex], ValuesSRV, GSortOffsetBuffers.BufferSRVs[1], GRadixSortParametersBuffer.SortParametersBufferSRV)
671     Вызывает DispatchComputeShader(RHICmdList, DownsweepCS.GetShader(), GroupCount, 1, 1 )
672     Вызывает UnsetShaderParametersLegacyCS(RHICmdList, DownsweepCS)
675     Вызывает RHICmdList.Transition({ FRHITransitionInfo(SortBuffers.RemoteKeyUAVs[BufferIndex ^ 0x1], ERHIAccess::UAVCompute, ERHIAccess::SRVCompute), FRHITransitionInfo(SortBuffers.RemoteValueUAVs[BufferIndex ^ 0x1], ERHIAccess::UAVCompute, ERHIAccess::SRVCompute) })
681     Обновляет BufferIndex операцией ^= с 0x1
683     Если (bDebugSort || bDebugOffsets)
685       Возвращает BufferIndex
690   Обновляет SortParameters.RadixShift операцией += с RADIX_BITS
691   Обновляет PassBits операцией <<= с RADIX_BITS
694 Возвращает BufferIndex
```

<a id="sym-1327314"></a>

## RunGPUSortTest

Source/Runtime/Engine/Private/GPUSort.cpp, строка 714 · function

```
bool RunGPUSortTest(FRHICommandListImmediate & RHICmdList,int32 TestSize,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 714–863

```
716 Объявляет — FRandomStream RandomStream(0x3819FFE4);
717 Объявляет — FGPUSortBuffers SortBuffers;
718 Объявляет — TArray<uint32> Keys;
719 Объявляет — TArray<uint32> RefSortedKeys;
720 Объявляет — TArray<uint32> SortedKeys;
721 Объявляет — TArray<uint32> SortedValues;
722 Объявляет — FBufferRHIRef KeysBufferRHI[2], ValuesBufferRHI[2];
723 Объявляет — FShaderResourceViewRHIRef KeysBufferSRV[2], ValuesBufferSRV[2];
724 Объявляет — FUnorderedAccessViewRHIRef KeysBufferUAV[2], ValuesBufferUAV[2];
725 Объявляет — int32 ResultBufferIndex;
726 Объявляет — int32 IncorrectKeyIndex = 0;
727 Объявляет — const int32 BufferSize = TestSize * sizeof(uint32);
728 Объявляет — const bool bDebugOffsets = GbSortDebugOffsets;
729 Объявляет — const bool bDebugSort = GbSortDebug;
732 Вызывает Keys.Reserve(TestSize)
733 Вызывает Keys.AddUninitialized(TestSize)
734 Цикл — for (int32 KeyIndex = 0; KeyIndex < TestSize; ++KeyIndex)
736   Записывает в Keys[KeyIndex] значение RandomStream.GetUnsignedInt()
740 Записывает в RefSortedKeys значение Keys
741 Вызывает RefSortedKeys.Sort()
744 Цикл — for ( int32 i=0; i < UE_ARRAY_COUNT(KeysBufferRHI); ++i )
746   Объявляет — const FRHIBufferCreateDesc KeysCreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("KeysBuffer"), BufferSize) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::UnorderedAccess) .SetInitActionInitializer() .DetermineInitialState();
752   Объявляет — FRHIBufferInitializer Initializer = RHICmdList.CreateBufferInitializer(KeysCreateDesc);
753   Вызывает Initializer.WriteData(Keys.GetData(), BufferSize)
754   Записывает в KeysBufferRHI[i] значение Initializer.Finalize()
757 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(ValuesBufferRHI); ++i)
759   Объявляет — const FRHIBufferCreateDesc ValuesCreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("ValuesBuffer"), BufferSize) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::UnorderedAccess) .SetInitActionInitializer() .DetermineInitialState();
765   Объявляет — FRHIBufferInitializer Initializer = RHICmdList.CreateBufferInitializer(ValuesCreateDesc);
766   Вызывает Initializer.WriteData(Keys.GetData(), BufferSize)
767   Записывает в ValuesBufferRHI[i] значение Initializer.Finalize()
771 Цикл — for (int32 BufferIndex = 0; BufferIndex < 2; ++BufferIndex)
773   Записывает в KeysBufferSRV[BufferIndex] значение RHICmdList.CreateShaderResourceView( KeysBufferRHI[BufferIndex], FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
778   Записывает в KeysBufferUAV[BufferIndex] значение RHICmdList.CreateUnorderedAccessView( KeysBufferRHI[BufferIndex], FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
784   Записывает в ValuesBufferSRV[BufferIndex] значение RHICmdList.CreateShaderResourceView( ValuesBufferRHI[BufferIndex], FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
789   Записывает в ValuesBufferUAV[BufferIndex] значение RHICmdList.CreateUnorderedAccessView( ValuesBufferRHI[BufferIndex], FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
797 Цикл — for (int32 BufferIndex = 0; BufferIndex < 2; ++BufferIndex)
799   Записывает в SortBuffers.RemoteKeySRVs[BufferIndex] значение KeysBufferSRV[BufferIndex]
800   Записывает в SortBuffers.RemoteKeyUAVs[BufferIndex] значение KeysBufferUAV[BufferIndex]
801   Записывает в SortBuffers.RemoteValueSRVs[BufferIndex] значение ValuesBufferSRV[BufferIndex]
802   Записывает в SortBuffers.RemoteValueUAVs[BufferIndex] значение ValuesBufferUAV[BufferIndex]
804 Записывает в ResultBufferIndex значение SortGPUBuffers(RHICmdList, SortBuffers, 0, 0xFFFFFFFF, TestSize, FeatureLevel)
808 Объявляет — uint32* Buffer;
810 Вызывает SortedKeys.Reserve(TestSize)
811 Вызывает SortedKeys.AddUninitialized(TestSize)
812 Вызывает SortedValues.Reserve(TestSize)
813 Вызывает SortedValues.AddUninitialized(TestSize)
815 Записывает в Buffer значение (uint32*)RHICmdList.LockBuffer(KeysBufferRHI[ResultBufferIndex], /*Offset=*/ 0, BufferSize, RLM_ReadOnly)
816 Вызывает FMemory::Memcpy(SortedKeys.GetData(), Buffer, BufferSize)
817 Вызывает RHICmdList.UnlockBuffer(KeysBufferRHI[ResultBufferIndex])
818 Записывает в Buffer значение (uint32*)RHICmdList.LockBuffer(ValuesBufferRHI[ResultBufferIndex], /*Offset=*/ 0, BufferSize, RLM_ReadOnly)
819 Вызывает FMemory::Memcpy(SortedValues.GetData(), Buffer, BufferSize)
820 Вызывает RHICmdList.UnlockBuffer(ValuesBufferRHI[ResultBufferIndex])
824 Объявляет — bool bSucceeded = true;
825 Цикл — for (int32 KeyIndex = 0; KeyIndex < TestSize; ++KeyIndex)
827   Если (SortedKeys[KeyIndex] != RefSortedKeys[KeyIndex] || SortedValues[KeyIndex] != RefSortedKeys[KeyIndex])
829     Записывает в IncorrectKeyIndex значение KeyIndex
830     Записывает в bSucceeded значение false
831     Выходит из ближайшего цикла или switch — break;
835 Если (bSucceeded)
837   Вызывает UE_LOGF(LogGPUSort, Log, "GPU Sort Test (%d keys+values) succeeded.", TestSize)
839 Иначе
841   Вызывает UE_LOGF(LogGPUSort, Log, "GPU Sort Test (%d keys+values) FAILED.", TestSize)
843   Если (bDebugSort || !bDebugOffsets)
845     Объявляет — const int32 FirstKeyIndex = FMath::Max<int32>(IncorrectKeyIndex - 8, 0);
846     Объявляет — const int32 LastKeyIndex = FMath::Min<int32>(FirstKeyIndex + 1024, TestSize - 1);
847     Вызывает UE_LOGF(LogGPUSort, Log, "       Input    : S.Keys   : S.Values : Ref Sorted Keys")
848     Цикл — for (int32 KeyIndex = FirstKeyIndex; KeyIndex <= LastKeyIndex; ++KeyIndex)
850       Вызывает UE_LOGF(LogGPUSort, Log, "%04u : %08X : %08X : %08X : %08X%ls", KeyIndex, Keys[KeyIndex], SortedKeys[KeyIndex], SortedValues[KeyIndex], RefSortedKeys[KeyIndex], (KeyIndex == IncorrectKeyIndex) ? TEXT(" <----") : TEXT("") )
862 Возвращает bSucceeded
```

<a id="sym-1327315"></a>

## RunGPUSortTestWithDebug

Source/Runtime/Engine/Private/GPUSort.cpp, строка 869 · function

```
void RunGPUSortTestWithDebug(FRHICommandListImmediate & RHICmdList,int32 TestSize,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 869–874

```
871 Объявляет — TGuardValue<bool> SortDebugOffsets(GbSortDebugOffsets, true);
872 Объявляет — TGuardValue<bool> SortDebug(GbSortDebug, true);
873 Вызывает RunGPUSortTest(RHICmdList, TestSize, FeatureLevel)
```

<a id="sym-1327316"></a>

## TestGPUSortForSize

Source/Runtime/Engine/Private/GPUSort.cpp, строка 881 · function

```
bool TestGPUSortForSize(FRHICommandListImmediate & RHICmdList,int32 TestSize,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 881–890

```
883 Вызывает check(IsInRenderingThread())
884 Объявляет — const bool bResult = RunGPUSortTest(RHICmdList, TestSize, FeatureLevel);
885 Если (bResult == false)
887   Вызывает RunGPUSortTestWithDebug(RHICmdList, TestSize, FeatureLevel)
889 Возвращает bResult
```

<a id="sym-1327317"></a>

## TestGPUSort_RenderThread

Source/Runtime/Engine/Private/GPUSort.cpp, строка 896 · function

```
bool TestGPUSort_RenderThread(FRHICommandListImmediate & RHICmdList,EGPUSortTest TestToRun,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 896–947

```
898 Вызывает check(IsInRenderingThread())
900 Выбор ветви — switch (TestToRun)
902   Ветка GPU_SORT_TEST_SMALL
903     Возвращает TestGPUSortForSize(RHICmdList, GPU_SORT_TEST_SIZE_SMALL, FeatureLevel)
905   Ветка GPU_SORT_TEST_LARGE
906     Возвращает TestGPUSortForSize(RHICmdList, GPU_SORT_TEST_SIZE_LARGE, FeatureLevel)
908   Ветка GPU_SORT_TEST_EXHAUSTIVE
911     Объявляет — int32 TestSize = GPU_SORT_TEST_SIZE_MIN;
912     Цикл с условием — while (TestSize <= GPU_SORT_TEST_SIZE_MAX)
914       Если (TestGPUSortForSize(RHICmdList, TestSize, FeatureLevel) == false)
916         Возвращает false
918       Обновляет TestSize операцией <<= с 1
922     Записывает в TestSize значение GPU_SORT_TEST_SIZE_MIN
923     Цикл с условием — while (TestSize <= GPU_SORT_TEST_SIZE_MAX)
925       Если (TestGPUSortForSize(RHICmdList, TestSize - 1, FeatureLevel) == false)
927         Возвращает false
929       Обновляет TestSize операцией <<= с 1
932     Возвращает true
934   Ветка GPU_SORT_TEST_RANDOM
935     Цикл — for ( int32 i = 0; i < 1000; ++i )
937       Объявляет — int32 TestSize = FMath::TruncToInt(FMath::SRand() * (float)(GPU_SORT_TEST_SIZE_MAX - GPU_SORT_TEST_SIZE_MIN)) + GPU_SORT_TEST_SIZE_MIN;
938       Если (TestGPUSortForSize(RHICmdList, (TestSize + 0xF) & 0xFFFFFFF0, FeatureLevel) == false)
940         Возвращает false
943     Возвращает true
946 Возвращает true
```

<a id="sym-1327318"></a>

## TestGPUSort

Source/Runtime/Engine/Private/GPUSort.cpp, строка 953 · function

```
void TestGPUSort(EGPUSortTest TestToRun,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 953–960

```
955 Вызывает ENQUEUE_RENDER_COMMAND(FTestGPUSortCommand)( [TestToRun, FeatureLevel](FRHICommandListImmediate& RHICmdList) { TestGPUSort_RenderThread(RHICmdList, TestToRun, FeatureLevel); })
```

<a id="sym-1327319"></a>

## TestGPUSort::__anon27dcf38c0202

Source/Runtime/Engine/Private/GPUSort.cpp, строка 957 · function

```
TestGPUSort::__anon27dcf38c0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 957–959

```
956 Захват лямбды — [TestToRun, FeatureLevel]
958 Вызывает TestGPUSort_RenderThread(RHICmdList, TestToRun, FeatureLevel)
```

<a id="sym-1327320"></a>

## GetPreferredGPUSortAlgorithm

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 75 · function

```
EGPUSortAlgorithm GetPreferredGPUSortAlgorithm(int32 Count)
```

AST · строки 75–88

```
77 Выбор ветви — switch (static_cast<EGPUSortAlgorithm>(GGPUSortAlgorithm))
79   Ветка EGPUSortAlgorithm::Bitonic
79     Возвращает EGPUSortAlgorithm::Bitonic
80   Ветка EGPUSortAlgorithm::Auto
82     Объявляет — const int32 ClampedLog2 = FMath::Clamp(GGPUSortBitonicAutoThresholdLog2, 0, 30);
83     Возвращает Count <= (1 << ClampedLog2) ? EGPUSortAlgorithm::Bitonic : EGPUSortAlgorithm::Radix
85   Ветка EGPUSortAlgorithm::Radix
86   Ветка default
86     Возвращает EGPUSortAlgorithm::Radix
```

<a id="sym-1327321"></a>

## FGPUSortDummyUAV::InitRHI

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 104 · function

```
void FGPUSortDummyUAV::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 104–107

```
106 Вызывает Buffer.Initialize(RHICmdList, TEXT("FGPUSortDummyUAV"), sizeof(int32), 1, EPixelFormat::PF_R32_UINT, BUF_Static)
```

<a id="sym-1327322"></a>

## FGPUSortDummyUAV::ReleaseRHI

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 109 · function

```
void FGPUSortDummyUAV::ReleaseRHI()
```

Передаёт управление Buffer.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает Buffer.Release()
```

<a id="sym-1327323"></a>

## FCopyUIntBufferCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 129 · prototype

```
FCopyUIntBufferCS::DECLARE_SHADER_TYPE(FCopyUIntBufferCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1327324"></a>

## FCopyUIntBufferCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 133 · function

```
void FCopyUIntBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 133–138

```
135 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
136 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), COPYUINTCS_THREAD_COUNT)
137 Вызывает OutEnvironment.SetDefine(TEXT("BUFFER_COUNT"), COPYUINTCS_BUFFER_COUNT)
```

<a id="sym-1327325"></a>

## FCopyUIntBufferCS::FCopyUIntBufferCS

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 141 · function

```
FCopyUIntBufferCS::FCopyUIntBufferCS()
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1327326"></a>

## FCopyUIntBufferCS::FCopyUIntBufferCS

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 144 · prototype

```
FCopyUIntBufferCS::FCopyUIntBufferCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327334)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1327327"></a>

## FCopyUIntBufferCS::SetParameters

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 149 · prototype

```
void FCopyUIntBufferCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHIShaderResourceView * InSourceData,FRHIUnorderedAccessView * const * InDestDatas,const int32 * InUsedIndexCounts,int32 StartingIndex,int32 DestCount)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327335)

Комментарий исходника

```
Set parameters.
```

<a id="sym-1327328"></a>

## FCopyUIntBufferCS::UnsetParameters

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 157 · prototype

```
void FCopyUIntBufferCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327336)

<a id="sym-1327329"></a>

## FCopyUIntBufferCS::Begin

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 159 · prototype

```
void FCopyUIntBufferCS::Begin(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327337)

<a id="sym-1327330"></a>

## FCopyUIntBufferCS::End

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 160 · prototype

```
void FCopyUIntBufferCS::End(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327338)

<a id="sym-1327331"></a>

## FCopyUIntBufferCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 165 · prototype

```
FCopyUIntBufferCS::LAYOUT_FIELD(FShaderParameter,CopyParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327332"></a>

## FCopyUIntBufferCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 166 · prototype

```
FCopyUIntBufferCS::LAYOUT_FIELD(FShaderResourceParameter,SourceData)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1327333"></a>

## FCopyUIntBufferCS::LAYOUT_ARRAY

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 167 · prototype

```
FCopyUIntBufferCS::LAYOUT_ARRAY(FShaderResourceParameter,DestData,COPYUINTCS_BUFFER_COUNT)
```

[Одноимённые определения макроса](macros.md#macro-1506)

<a id="sym-1327334"></a>

## FCopyUIntBufferCS::FCopyUIntBufferCS

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 176 · function

```
FCopyUIntBufferCS::FCopyUIntBufferCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 176–184

```
177 Инициализирует — : FGlobalShader(Initializer)
179 Вызывает CopyParams.Bind(Initializer.ParameterMap, TEXT("CopyParams"))
180 Вызывает SourceData.Bind(Initializer.ParameterMap, TEXT("SourceData"))
181 Вызывает DestData[0].Bind(Initializer.ParameterMap, TEXT("DestData0"))
182 Вызывает DestData[1].Bind(Initializer.ParameterMap, TEXT("DestData1"))
183 Вызывает DestData[2].Bind(Initializer.ParameterMap, TEXT("DestData2"))
```

<a id="sym-1327335"></a>

## FCopyUIntBufferCS::SetParameters

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 186 · function

```
void FCopyUIntBufferCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHIShaderResourceView * InSourceData,FRHIUnorderedAccessView * const * InDestDatas,const int32 * InUsedIndexCounts,int32 StartingIndex,int32 DestCount)
```

AST · строки 186–212

```
194 Вызывает check(DestCount > 0 && DestCount <= COPYUINTCS_BUFFER_COUNT)
196 Вызывает SetSRVParameter(BatchedParameters, SourceData, InSourceData)
198 Объявляет — FUintVector4 CopyParamsValue(StartingIndex, 0, 0, 0);
199 Цикл — for (int32 Index = 0; Index < DestCount; ++Index)
201   Вызывает SetUAVParameter(BatchedParameters, DestData[Index], InDestDatas[Index])
202   Записывает в CopyParamsValue[Index + 1] значение InUsedIndexCounts[Index]
205 Цикл — for (int32 Index = DestCount; Index < COPYUINTCS_BUFFER_COUNT; ++Index)
208   Вызывает SetUAVParameter(BatchedParameters, DestData[Index], NiagaraSortingDummyUAV[Index].Buffer.UAV)
211 Вызывает SetShaderValue(BatchedParameters, CopyParams, CopyParamsValue)
```

<a id="sym-1327336"></a>

## FCopyUIntBufferCS::UnsetParameters

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 214 · function

```
void FCopyUIntBufferCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

AST · строки 214–221

```
216 Вызывает UnsetSRVParameter(BatchedUnbinds, SourceData)
217 Цикл — for (int32 Index = 0; Index < COPYUINTCS_BUFFER_COUNT; ++Index)
219   Вызывает UnsetUAVParameter(BatchedUnbinds, DestData[Index])
```

<a id="sym-1327337"></a>

## FCopyUIntBufferCS::Begin

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 223 · function

```
void FCopyUIntBufferCS::Begin(FRHICommandList & RHICmdList)
```

AST · строки 223–231

```
225 Объявляет — FRHIUnorderedAccessView* Views[COPYUINTCS_BUFFER_COUNT];
226 Цикл — for (int32 Index = 0; Index < COPYUINTCS_BUFFER_COUNT; ++Index)
228   Записывает в Views[Index] значение NiagaraSortingDummyUAV[Index].Buffer.UAV
230 Вызывает RHICmdList.BeginUAVOverlap(Views)
```

<a id="sym-1327338"></a>

## FCopyUIntBufferCS::End

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 233 · function

```
void FCopyUIntBufferCS::End(FRHICommandList & RHICmdList)
```

AST · строки 233–241

```
235 Объявляет — FRHIUnorderedAccessView* Views[COPYUINTCS_BUFFER_COUNT];
236 Цикл — for (int32 Index = 0; Index < COPYUINTCS_BUFFER_COUNT; ++Index)
238   Записывает в Views[Index] значение NiagaraSortingDummyUAV[Index].Buffer.UAV
240 Вызывает RHICmdList.EndUAVOverlap(Views)
```

<a id="sym-1327339"></a>

## CopyUIntBufferToTargets

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 245 · function

```
void CopyUIntBufferToTargets(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIShaderResourceView * SourceSRV,FRHIUnorderedAccessView * const * TargetUAVs,int32 * TargetSizes,int32 StartingOffset,int32 NumTargets)
```

AST · строки 245–271

```
249 Объявляет — TShaderMapRef<FCopyUIntBufferCS> CopyBufferCS(GetGlobalShaderMap(FeatureLevel));
250 Вызывает SetComputePipelineState(RHICmdList, CopyBufferCS.GetComputeShader())
252 Вызывает CopyBufferCS->Begin(RHICmdList)
254 Объявляет — int32 Index0InPass = 0;
255 Цикл с условием — while (Index0InPass < NumTargets)
257   Объявляет — const int32 NumTargetsInPass = FMath::Min<int32>(NumTargets - Index0InPass, COPYUINTCS_BUFFER_COUNT);
258   Объявляет — const int32 NumElementsInPass = TargetSizes[Index0InPass + NumTargetsInPass - 1] - StartingOffset;
260   Вызывает SetShaderParametersLegacyCS(RHICmdList, CopyBufferCS, SourceSRV, TargetUAVs + Index0InPass, TargetSizes + Index0InPass, StartingOffset, NumTargetsInPass)
262   Вызывает DispatchComputeShader(RHICmdList, CopyBufferCS, FMath::DivideAndRoundUp(NumElementsInPass, COPYUINTCS_THREAD_COUNT), 1, 1)
264   Обновляет StartingOffset операцией += с NumElementsInPass
265   Обновляет Index0InPass операцией += с COPYUINTCS_BUFFER_COUNT
266 Операция — ;
268 Вызывает UnsetShaderParametersLegacyCS(RHICmdList, CopyBufferCS)
270 Вызывает CopyBufferCS->End(RHICmdList)
```

<a id="sym-1327340"></a>

## FGPUSortManager::FKeyGenInfo::FKeyGenInfo

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 277 · function

```
FGPUSortManager::FKeyGenInfo::FKeyGenInfo(uint32 NumElements,bool bHighPrecisionKeys)
```

Границы Ctags · строки 277–299

```
279 Записывает в ElementKeyMask значение (1 << FMath::CeilLogTwo(NumElements)) - 1
280 Записывает в ElementKeyShift значение 16
281 Записывает в SortKeyMask значение 0xFFFF
283 Записывает в SortKeyParams.X значение SortKeyMask
284 Записывает в SortKeyParams.Y значение 0
285 Записывает в SortKeyParams.Z значение 0x8000
286 Записывает в SortKeyParams.W значение 0
288 Если (bHighPrecisionKeys)
290   Записывает в ElementKeyMask значение FMath::Max<uint32>(ElementKeyMask , 1)
291   Объявляет — uint32 UnusedBits = FPlatformMath::CountLeadingZeros(ElementKeyMask << ElementKeyShift);
292   Обновляет ElementKeyShift операцией += с UnusedBits
293   Записывает в SortKeyMask значение ~(ElementKeyMask << ElementKeyShift)
295   Записывает в SortKeyParams.X значение SortKeyMask
296   Записывает в SortKeyParams.Y значение 16 - UnusedBits
297   Обновляет SortKeyParams.Z операцией <<= с UnusedBits
```

<a id="sym-1327341"></a>

## FGPUSortManager::FValueBuffer::FValueBuffer

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 305 · function

```
FGPUSortManager::FValueBuffer::FValueBuffer(FRHICommandListBase & RHICmdList,int32 InAllocatedCount,int32 InUsedCount,const FGPUSortManager::FSettings & InSettings)
```

Границы Ctags · строки 305–358

```
309 Вызывает check(InUsedCount >= 0 && InUsedCount <= InAllocatedCount)
311 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint32>(TEXT("ValueBuffer"), InAllocatedCount) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::UnorderedAccess) .SetInitialState(ERHIAccess::SRVGraphics);
316 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
318 Записывает в UInt32SRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
324 Записывает в UInt32UAV значение RHICmdList.CreateUnorderedAccessView( VertexBufferRHI, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
330 Если (EnumHasAnyFlags(InSettings.AllowedFlags, EGPUSortFlags::ValuesAsInt32))
332   Записывает в Int32SRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_SINT))
338   Записывает в Int32UAV значение RHICmdList.CreateUnorderedAccessView( VertexBufferRHI, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_SINT))
344 Если (EnumHasAnyFlags(InSettings.AllowedFlags, EGPUSortFlags::ValuesAsG16R16F))
346   Записывает в G16R16SRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_G16R16F))
352   Записывает в G16R16UAV значение RHICmdList.CreateUnorderedAccessView( VertexBufferRHI, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_G16R16F))
```

<a id="sym-1327342"></a>

## FGPUSortManager::FValueBuffer::Allocate

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 360 · function

```
void FGPUSortManager::FValueBuffer::Allocate(FAllocationInfo & OutInfo,int32 ValueCount,EGPUSortFlags Flags)
```

Границы Ctags · строки 360–375

```
362 Записывает в OutInfo.BufferOffset значение UsedCount
363 Обновляет UsedCount операцией += с ValueCount
364 Вызывает check(UsedCount <= AllocatedCount)
365 Если (EnumHasAnyFlags(Flags, EGPUSortFlags::ValuesAsInt32))
368   Записывает в OutInfo.BufferSRV значение UInt32SRV
370 Иначе
372   Вызывает checkSlow(EnumHasAnyFlags(Flags, EGPUSortFlags::ValuesAsG16R16F))
373   Записывает в OutInfo.BufferSRV значение G16R16SRV
```

<a id="sym-1327343"></a>

## FGPUSortManager::FValueBuffer::ReleaseRHI

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 377 · function

```
void FGPUSortManager::FValueBuffer::ReleaseRHI()
```

Границы Ctags · строки 377–389

```
379 Вызывает UInt32SRV.SafeRelease()
380 Вызывает UInt32UAV.SafeRelease()
381 Вызывает Int32SRV.SafeRelease()
382 Вызывает Int32UAV.SafeRelease()
383 Вызывает G16R16SRV.SafeRelease()
384 Вызывает G16R16UAV.SafeRelease()
385 Вызывает FVertexBuffer::ReleaseRHI()
387 Записывает в AllocatedCount значение 0
388 Записывает в UsedCount значение 0
```

<a id="sym-1327344"></a>

## FGPUSortManager::FDynamicValueBuffer::Allocate

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 395 · function

```
void FGPUSortManager::FDynamicValueBuffer::Allocate(FRHICommandListBase & RHICmdList,FAllocationInfo & OutInfo,const FGPUSortManager::FSettings & InSettings,int32 ValueCount,EGPUSortFlags Flags)
```

Границы Ctags · строки 395–424

```
397 Если (ValueBuffers.Num())
399   Объявляет — FValueBuffer& LastValueBuffer = ValueBuffers.Last();
400   Объявляет — const int32 RequiredCount = LastValueBuffer.UsedCount + ValueCount;
402   Если (RequiredCount <= LastValueBuffer.AllocatedCount)
404     Вызывает LastValueBuffer.Allocate(OutInfo, ValueCount, Flags)
406   Иначе
409     Объявляет — const int32 RawNewBufferSize = (int32)(RequiredCount * InSettings.BufferSlack);
410     Объявляет — const int32 NewBufferSize = (int32)FMath::RoundUpToPowerOfTwo((uint32)FMath::Max(RawNewBufferSize, RequiredCount));
411     Объявляет — FValueBuffer* NewValueBuffer = new FValueBuffer(RHICmdList, NewBufferSize, LastValueBuffer.UsedCount, InSettings);
412     Вызывает NewValueBuffer->Allocate(OutInfo, ValueCount, Flags)
413     Вызывает ValueBuffers.Add(NewValueBuffer)
416 Иначе
418   Объявляет — const int32 RawNewBufferSize = FMath::Max(InSettings.MinBufferSize, (int32)(ValueCount * InSettings.BufferSlack));
419   Объявляет — const int32 NewBufferSize = (int32)FMath::RoundUpToPowerOfTwo((uint32)FMath::Max(RawNewBufferSize, ValueCount));
420   Объявляет — FValueBuffer* NewValueBuffer = new FValueBuffer(RHICmdList, NewBufferSize, 0, InSettings);
421   Вызывает NewValueBuffer->Allocate(OutInfo, ValueCount, Flags)
422   Вызывает ValueBuffers.Add(NewValueBuffer)
```

<a id="sym-1327345"></a>

## FGPUSortManager::FDynamicValueBuffer::SkrinkAndReset

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 426 · function

```
void FGPUSortManager::FDynamicValueBuffer::SkrinkAndReset(FRHICommandListBase & RHICmdList,const FGPUSortManager::FSettings & InSettings)
```

Границы Ctags · строки 426–463

```
428 Объявляет — const int32 UsedCount = GetUsedCount();
429 Если (UsedCount > 0)
431   Объявляет — const int32 AllocatedCount = GetAllocatedCount();
433   Вызывает ValueBuffers.RemoveAt(0, ValueBuffers.Num() - 1)
435   Объявляет — const float RecommendedSize = FMath::Max<float>(InSettings.MinBufferSize, UsedCount * InSettings.BufferSlack);
436   Если (RecommendedSize * InSettings.BufferSlack < AllocatedCount)
438     Если (++NumFramesRequiringShrinking > InSettings.FrameCountBeforeShrinking)
440       Вызывает ValueBuffers.Empty()
442       Объявляет — const int32 ShrunkSize = (int32)FMath::RoundUpToPowerOfTwo((uint32)FMath::Max((int32)RecommendedSize, UsedCount));
443       Вызывает ValueBuffers.Add(new FValueBuffer(RHICmdList, ShrunkSize, 0, InSettings))
446   Иначе
448     Записывает в NumFramesRequiringShrinking значение 0
452   Записывает в ValueBuffers.Last().UsedCount значение 0
454 Иначе
456   Если (++NumFramesRequiringShrinking > InSettings.FrameCountBeforeShrinking)
458     Вызывает ValueBuffers.Empty()
462 Записывает в CurrentSortBatchId значение INDEX_NONE
```

<a id="sym-1327346"></a>

## FGPUSortManager::FDynamicValueBuffer::ReleaseRHI

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 465 · function

```
void FGPUSortManager::FDynamicValueBuffer::ReleaseRHI()
```

Границы Ctags · строки 465–471

```
467 Перебор — for (FValueBuffer& ValueBuffer : ValueBuffers)
469   Вызывает ValueBuffer.ReleaseRHI()
```

<a id="sym-1327347"></a>

## FGPUSortManager::FSortBatch::UpdateProcessingOrder

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 477 · function

```
void FGPUSortManager::FSortBatch::UpdateProcessingOrder()
```

Границы Ctags · строки 477–496

```
479 Если (EnumHasAnyFlags(Flags, EGPUSortFlags::SortAfterPreRender))
481   Вызывает check(!EnumHasAnyFlags(Flags, EGPUSortFlags::KeyGenAfterPostRenderOpaque))
482   Записывает в ProcessingOrder значение ESortBatchProcessingOrder::KeyGenAndSortAfterPreRender
484 Иначе
486   Вызывает check(EnumHasAnyFlags(Flags, EGPUSortFlags::SortAfterPostRenderOpaque))
487   Если (EnumHasAnyFlags(Flags, EGPUSortFlags::KeyGenAfterPreRender))
489     Записывает в ProcessingOrder значение ESortBatchProcessingOrder::KeyGenAfterPreRenderAndSortAfterPostRenderOpaque
491   Иначе
493     Записывает в ProcessingOrder значение ESortBatchProcessingOrder::KeyGenAndSortAfterPostRenderOpaque
```

<a id="sym-1327348"></a>

## FGPUSortManager::FSortBatch::GenerateKeys

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 498 · function

```
void FGPUSortManager::FSortBatch::GenerateKeys(FRHICommandListImmediate & RHICmdList,const FGPUSortManager::FCallbackArray & InCallbacks,EGPUSortFlags KeyGenLocation)
```

Границы Ctags · строки 498–524

```
500 Объявляет — const int32 InitialIndex = 0;
501 Объявляет — FRHIUnorderedAccessView* KeyValueUAVs[] = { SortBuffers->GetKeyBufferUAV(InitialIndex), DynamicValueBuffer->ValueBuffers.Last().UInt32UAV };
502 Объявляет — FRHITransitionInfo KeyValueUAVTransitions[] = { FRHITransitionInfo(SortBuffers->GetKeyBufferUAV(InitialIndex), ERHIAccess::Unknown, ERHIAccess::UAVCompute), FRHITransitionInfo(DynamicValueBuffer->ValueBuffers.Last().UInt32UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute), };
508 Вызывает RHICmdList.Transition(MakeArrayView(KeyValueUAVTransitions, UE_ARRAY_COUNT(KeyValueUAVTransitions)))
510 Перебор — for (const FCallbackInfo& Callback : InCallbacks)
512   Если (EnumHasAnyFlags(KeyGenLocation & Callback.Flags, EGPUSortFlags::AnyKeyGenLocation))
514     Вызывает SCOPED_DRAW_EVENTF(RHICmdList, GPUSortBatch, TEXT("KeyGen_%s"), Callback.Name)
515     Объявляет — const bool bAsInt32 = EnumHasAnyFlags(Callback.Flags, EGPUSortFlags::ValuesAsInt32);
516     Объявляет — FRHIUnorderedAccessView* TypedValueUAV = bAsInt32 ? DynamicValueBuffer->ValueBuffers.Last().Int32UAV : DynamicValueBuffer->ValueBuffers.Last().G16R16UAV;
518     Вызывает Callback.Delegate.Execute(RHICmdList, Id, NumElements, (Flags & EGPUSortFlags::AnyKeyPrecision) | KeyGenLocation, KeyValueUAVs[0], TypedValueUAV)
523 Вызывает RHICmdList.Transition(MakeArrayView(KeyValueUAVTransitions, UE_ARRAY_COUNT(KeyValueUAVTransitions)))
```

<a id="sym-1327349"></a>

## FGPUSortManager::FSortBatch::SortAndResolve

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 526 · function

```
void FGPUSortManager::FSortBatch::SortAndResolve(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type InFeatureLevel)
```

Границы Ctags · строки 526–591

```
528 Вызывает check(SortBuffers && DynamicValueBuffer)
529 Объявляет — const FValueBufferArray& ValueBuffers = DynamicValueBuffer->ValueBuffers;
530 Если (ValueBuffers.Num())
532   Объявляет — FGPUSortBuffers SortBuffer = SortBuffers->GetSortBuffers();
536   Записывает в SortBuffer.FirstValuesSRV значение ValueBuffers.Last().UInt32SRV
537   Записывает в SortBuffer.FinalValuesUAV значение ValueBuffers.Last().UInt32UAV
539   Вызывает RHICmdList.Transition(FRHITransitionInfo(SortBuffer.FinalValuesUAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute))
541   Объявляет — const int32 InitialIndex = 0;
542   Объявляет — const FGPUSortManager::FKeyGenInfo KeyGenInfo((uint32)NumElements, EnumHasAnyFlags(Flags, EGPUSortFlags::HighPrecisionKeys) != 0);
543   Объявляет — const uint32 KeyMask = (KeyGenInfo.ElementKeyMask << KeyGenInfo.ElementKeyShift) | KeyGenInfo.SortKeyMask;
544   Объявляет — const int32 SortCount = DynamicValueBuffer->GetUsedCount();
545   Объявляет — const EGPUSortAlgorithm Algorithm = GetPreferredGPUSortAlgorithm(SortCount);
547   Объявляет — int32 ResultIndex;
548   Если (Algorithm == EGPUSortAlgorithm::Bitonic)
550     Записывает в ResultIndex значение BitonicSortGPUBuffers(RHICmdList, SortBuffer, InitialIndex, SortCount, InFeatureLevel)
552   Иначе
554     Записывает в ResultIndex значение SortGPUBuffers(RHICmdList, SortBuffer, InitialIndex, KeyMask, SortCount, InFeatureLevel)
557   Если (ValueBuffers.Num() > 1)
559     Вызывает SCOPED_DRAW_EVENT(RHICmdList, CopyResults)
561     Объявляет — TArray<FRHIUnorderedAccessView*, TInlineAllocator<(COPYUINTCS_BUFFER_COUNT+1)>> TargetUAVs;
562     Объявляет — TArray<int32, TInlineAllocator<COPYUINTCS_BUFFER_COUNT>> TargetSizes;
563     Объявляет — TArray<FRHITransitionInfo, TInlineAllocator<(COPYUINTCS_BUFFER_COUNT + 1)>> UAVTransitions;
564     Объявляет — TArray<FRHITransitionInfo, TInlineAllocator<(COPYUINTCS_BUFFER_COUNT + 1)>> SRVTransitions;
565     Перебор — for (FValueBuffer& ValueBuffer : DynamicValueBuffer->ValueBuffers)
568       Если (ValueBuffer.UInt32UAV != SortBuffer.FinalValuesUAV)
570         Вызывает TargetUAVs.Add(ValueBuffer.UInt32UAV)
571         Вызывает TargetSizes.Add(ValueBuffer.UsedCount)
573         Вызывает UAVTransitions.Add(FRHITransitionInfo(ValueBuffer.UInt32UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
574         Вызывает SRVTransitions.Add(FRHITransitionInfo(ValueBuffer.UInt32UAV, ERHIAccess::Unknown, ERHIAccess::SRVMask))
579     Вызывает RHICmdList.Transition(FRHITransitionInfo(SortBuffer.FinalValuesUAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute))
580     Вызывает RHICmdList.Transition(MakeArrayView(UAVTransitions.GetData(), UAVTransitions.Num()))
582     Вызывает CopyUIntBufferToTargets(RHICmdList, InFeatureLevel, SortBuffer.FirstValuesSRV, TargetUAVs.GetData(), TargetSizes.GetData(), 0, TargetUAVs.Num())
585     Вызывает RHICmdList.Transition(MakeArrayView(SRVTransitions.GetData(), SRVTransitions.Num()))
589   Вызывает RHICmdList.Transition(FRHITransitionInfo(SortBuffer.FinalValuesUAV, ERHIAccess::Unknown, ERHIAccess::SRVMask))
```

<a id="sym-1327350"></a>

## FGPUSortManager::HasEither

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 597 · function

```
bool FGPUSortManager::HasEither(EGPUSortFlags Flags,EGPUSortFlags A,EGPUSortFlags B)
```

AST · строки 597–602

```
599 Объявляет — const bool bHasA = (Flags & A) != EGPUSortFlags::None;
600 Объявляет — const bool bHasB = (Flags & B) != EGPUSortFlags::None;
601 Возвращает bHasA != bHasB
```

<a id="sym-1327351"></a>

## FGPUSortManager::GetBatchFlags

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 604 · function

```
EGPUSortFlags FGPUSortManager::GetBatchFlags(EGPUSortFlags TaskFlags)
```

AST · строки 604–612

```
611 Возвращает TaskFlags & (EGPUSortFlags::AnyKeyPrecision | EGPUSortFlags::AnyKeyGenLocation | EGPUSortFlags::AnySortLocation)
```

<a id="sym-1327352"></a>

## FGPUSortManager::CombineBatchFlags

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 614 · function

```
EGPUSortFlags FGPUSortManager::CombineBatchFlags(EGPUSortFlags BatchFlags,EGPUSortFlags TaskFlags)
```

AST · строки 614–620

```
617 Возвращает ((BatchFlags & TaskFlags) & (EGPUSortFlags::AnyKeyPrecision | EGPUSortFlags::AnySortLocation)) | // KeyGen location increases and since each task only has one KeyGen location, compatible with the sort location, this is safe. ((BatchFlags | TaskFlags) & EGPUSortFlags::AnyKeyGenLocation)
```

<a id="sym-1327353"></a>

## FGPUSortManager::TestBatchFlags

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 622 · function

```
bool FGPUSortManager::TestBatchFlags(EGPUSortFlags BatchFlags,EGPUSortFlags TaskFlags)
```

AST · строки 622–626

```
625 Возвращает EnumHasAnyFlags(BatchFlags, TaskFlags & EGPUSortFlags::AnyKeyPrecision) && EnumHasAnyFlags(BatchFlags, TaskFlags & EGPUSortFlags::AnySortLocation)
```

<a id="sym-1327354"></a>

## __anon332fc3870102

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 629 · function

```
__anon332fc3870102
```

Тело лямбды · строки 629–631

```
630 Возвращает RHI_BREADCRUMB_FORCE_STRING_LITERAL(EnumHasAnyFlags(BatchFlags, EGPUSortFlags::LowPrecisionKeys) ? TEXT("LowPrecision") : TEXT("HighPrecision"))
```

<a id="sym-1327355"></a>

## FGPUSortManager::GetPrecisionString

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 628 · function

```
TCHAR const (&)[1]{}FGPUSortManager::FGPUSortManager (ERHIFeatureLevel::Type InFeatureLevel):FeatureLevel (InFeatureLevel) FGPUSortManager::GetPrecisionString(EGPUSortFlags BatchFlags)
```

AST · строки 628–642

```
630 Возвращает RHI_BREADCRUMB_FORCE_STRING_LITERAL(EnumHasAnyFlags(BatchFlags, EGPUSortFlags::LowPrecisionKeys) ? TEXT("LowPrecision") : TEXT("HighPrecision"))
```

<a id="sym-1327356"></a>

## FGPUSortManager::~FGPUSortManager

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 644 · function

```
FGPUSortManager::~FGPUSortManager()
```

AST · строки 644–656

```
646 Перебор — for (FSortBatch& SortBatch : SortBatches)
648   Если (SortBatch.SortBuffers)
650     Вызывает SortBuffersPool.Push(SortBatch.SortBuffers)
651     Записывает в SortBatch.SortBuffers значение nullptr
655 Вызывает ReleaseSortBuffers()
```

<a id="sym-1327357"></a>

## FGPUSortManager::Register

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 658 · function

```
void FGPUSortManager::Register(const FGPUSortKeyGenDelegate & CallbackDelegate,EGPUSortFlags UsedFlags,const FName & InName)
```

AST · строки 658–670

```
662 Вызывает check(HasEither(UsedFlags, EGPUSortFlags::ValuesAsInt32, EGPUSortFlags::ValuesAsG16R16F))
664 Обновляет Settings.AllowedFlags операцией |= с UsedFlags
666 Объявляет — FCallbackInfo& Callback = Callbacks.AddDefaulted_GetRef();
667 Записывает в Callback.Delegate значение CallbackDelegate
668 Записывает в Callback.Flags значение UsedFlags
669 Записывает в Callback.Name значение InName
```

<a id="sym-1327358"></a>

## FGPUSortManager::AddTask

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 672 · function

```
bool FGPUSortManager::AddTask(FRHICommandListBase & RHICmdList,FAllocationInfo & OutInfo,int32 ValueCount,EGPUSortFlags TaskFlags)
```

AST · строки 672–729

```
674 Если (!FXConsoleVariables::bAllowGPUSorting)
676   Возвращает false
679 Вызывает LLM_SCOPE(ELLMTag::GPUSort)
682 Вызывает check(EnumHasAllFlags(Settings.AllowedFlags, TaskFlags))
685 Вызывает checkSlow(EnumHasAnyFlags(TaskFlags, EGPUSortFlags::AnyKeyPrecision))
687 Вызывает checkSlow(HasEither(TaskFlags, EGPUSortFlags::KeyGenAfterPreRender, EGPUSortFlags::KeyGenAfterPostRenderOpaque))
689 Вызывает checkSlow(EnumHasAnyFlags(TaskFlags, EGPUSortFlags::AnySortLocation))
691 Вызывает checkSlow(HasEither(TaskFlags, EGPUSortFlags::ValuesAsInt32, EGPUSortFlags::ValuesAsG16R16F))
693 Вызывает checkSlow(!EnumHasAllFlags(TaskFlags, EGPUSortFlags::KeyGenAfterPostRenderOpaque | EGPUSortFlags::SortAfterPreRender))
695 Объявляет — UE::TScopeLock Lock(AddTaskMutex);
698 Перебор — for (FSortBatch& SortBatch : SortBatches)
701   Если (TestBatchFlags(SortBatch.Flags, TaskFlags))
703     Записывает в OutInfo.SortBatchId значение SortBatch.Id
704     Записывает в OutInfo.ElementIndex значение SortBatch.NumElements
706     Обновляет SortBatch.NumElements операцией += с 1
707     Записывает в SortBatch.Flags значение CombineBatchFlags(SortBatch.Flags, TaskFlags)
708     Вызывает SortBatch.DynamicValueBuffer->Allocate(RHICmdList, OutInfo, Settings, ValueCount, TaskFlags)
709     Возвращает true
714 Объявляет — const int32 BatchId = SortBatches.Num();
715 Записывает в OutInfo.SortBatchId значение BatchId
716 Записывает в OutInfo.ElementIndex значение 0
718 Объявляет — FSortBatch& SortBatch = SortBatches.AddDefaulted_GetRef();
719 Записывает в SortBatch.Id значение BatchId
720 Записывает в SortBatch.NumElements значение 1
721 Записывает в SortBatch.Flags значение GetBatchFlags(TaskFlags)
724 Записывает в SortBatch.DynamicValueBuffer значение GetDynamicValueBufferFromPool(TaskFlags, BatchId)
725 Вызывает checkSlow(SortBatch.DynamicValueBuffer)
726 Вызывает SortBatch.DynamicValueBuffer->Allocate(RHICmdList, OutInfo, Settings, ValueCount, TaskFlags)
728 Возвращает true
```

<a id="sym-1327359"></a>

## FGPUSortManager::FinalizeSortBatches

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 731 · function

```
void FGPUSortManager::FinalizeSortBatches()
```

AST с фрагментами · строки 731–762

```
736 Перебор — for (FSortBatch& SortBatch : SortBatches)
739   Если (EnumHasAllFlags(SortBatch.Flags, EGPUSortFlags::AnySortLocation))
742     Если (EnumHasAnyFlags(SortBatch.Flags, EGPUSortFlags::KeyGenAfterPostRenderOpaque))
744       Обновляет SortBatch.Flags операцией ^= с EGPUSortFlags::SortAfterPreRender
747     Иначе
749       Обновляет checkSlow(EnumHasAnyFlags(SortBatch.Flags, EGPUSortFlags::KeyGenAfterPreRender)) SortBatch.Flags операцией ^= с EGPUSortFlags::SortAfterPostRenderOpaque
753   Вызывает checkSlow(HasEither(SortBatch.Flags, EGPUSortFlags::SortAfterPreRender, EGPUSortFlags::SortAfterPostRenderOpaque))
756   Вызывает checkSlow(SortBatch.DynamicValueBuffer)
757   Записывает в SortBatch.DynamicValueBuffer->LastSortBatchFlags значение SortBatch.Flags
760   Вызывает SortBatch.UpdateProcessingOrder()
```

<a id="sym-1327360"></a>

## FGPUSortManager::UpdateSortBuffersPool

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 764 · function

```
void FGPUSortManager::UpdateSortBuffersPool(FRHICommandListBase & RHICmdList)
```

AST · строки 764–818

```
766 Объявляет — int32 NumSortBuffersRequired = DynamicValueBufferPool.Num() ? 1 : 0;
767 Объявляет — int32 MaxSortBuffersSizes = 0;
769 Объявляет — int32 NumDedicatedSortBuffersRequired = 0;
770 Перебор — for (const FDynamicValueBuffer& DynamicValueBuffer : DynamicValueBufferPool)
772   Записывает в MaxSortBuffersSizes значение FMath::Max<int32>(MaxSortBuffersSizes, DynamicValueBuffer.GetAllocatedCount())
775   Если (EnumHasAllFlags(DynamicValueBuffer.LastSortBatchFlags, EGPUSortFlags::KeyGenAfterPreRender | EGPUSortFlags::SortAfterPostRenderOpaque))
777     Операция — ++NumDedicatedSortBuffersRequired
781 Вызывает ensure(NumDedicatedSortBuffersRequired <= 1)
784 Записывает в NumSortBuffersRequired значение FMath::Max<int32>(NumSortBuffersRequired, NumDedicatedSortBuffersRequired)
787 Цикл — for (int32 SortBufferIndex = 0; SortBufferIndex < NumSortBuffersRequired; ++SortBufferIndex)
789   Если (SortBuffersPool.IsValidIndex(SortBufferIndex))
791     Объявляет — FParticleSortBuffers* SortBuffers = SortBuffersPool[SortBufferIndex];
792     Вызывает check(SortBuffers)
793     Если (SortBuffers->GetSize() != MaxSortBuffersSizes)
795       Вызывает SortBuffers->ReleaseRHI()
796       Вызывает SortBuffers->SetBufferSize(MaxSortBuffersSizes)
797       Вызывает SortBuffers->InitRHI(RHICmdList)
800   Иначе
802     Объявляет — FParticleSortBuffers* SortBuffers = new FParticleSortBuffers;
803     Вызывает SortBuffers->SetBufferSize(MaxSortBuffersSizes)
804     Вызывает SortBuffers->InitRHI(RHICmdList)
805     Вызывает SortBuffersPool.Add(SortBuffers)
810 Цикл с условием — while (SortBuffersPool.Num() > NumSortBuffersRequired)
812   Объявляет — FParticleSortBuffers* SortBuffers = SortBuffersPool.Pop();
813   Вызывает check(SortBuffers)
814   Вызывает SortBuffers->ReleaseRHI()
815   Вызывает SortBuffers->SetBufferSize(0)
816   Операция — delete SortBuffers
```

<a id="sym-1327361"></a>

## FGPUSortManager::OnPreRender

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 820 · function

```
void FGPUSortManager::OnPreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 820–876

```
822 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, GPUSort)
823 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
825 Вызывает AddPass( GraphBuilder, RDG_EVENT_NAME("FGPUSortManager::OnPreRender"), [this](FRHICommandListImmediate& RHICmdList) { LLM_SCOPE(ELLMTag::GPUSort); FinalizeSortBatches(); UpdateSortBuffersPool(RHICmdList); if (SortBatches.Num()) { // Sort batches so that the next batch to handle is at the end of the array. SortBatches.Sort([](const FSortBatch& A, const FSortBatch& B) { return (uint32)A.ProcessingOrder > (uint32)B.ProcessingOrder; }); RHI_BREADCRUMB_EVENT_STAT(RHICmdList, GPUKeyGenAndSort, "GPU KeyGen & Sort"); while (SortBatches.Num() && SortBatches.Last().ProcessingOrder == ESortBatchProcessingOrder::KeyGenAndSortAfterPreRender) { // Remove the SortBatch but don't remove the SortBuffers from the pool since it can be reused immediately. FSortBatch SortBatch = SortBatches.Pop(); FParticleSortBuffers* SortBuffers = SortBuffersPool.Last(); SortBatch.SortBuffers = SortBuffers; checkSlow(SortBuffers && SortBatch.GetUsedValueCount() <= SortBuffers->GetSize()); SCOPED_DRAW_EVENTF(RHICmdList, GPUSortBatch, TEXT("GPUSort_Batch%d(%s)"), SortBatch.Id, GetPrecisionString(SortBatch.Flags)); SortBatch.GenerateKeys(RHICmdList, Callbacks, EGPUSortFlags::KeyGenAfterPreRender); SortBatch.SortAndResolve(RHICmdList, FeatureLevel); // Release the sort batch. checkSlow(SortBatch.DynamicValueBuffer && SortBatch.DynamicValueBuffer->CurrentSortBatchId == SortBatch.Id); SortBatch.DynamicValueBuffer->CurrentSortBatchId = INDEX_NONE; SortBatch.SortBuffers = nullptr; } for (int32 BatchIndex = SortBatches.Num() - 1; BatchIndex >= 0 && SortBatches[BatchIndex].ProcessingOrder == ESortBatchProcessingOrder::KeyGenAfterPreRenderAndSortAfterPostRenderOpaque; --BatchIndex) { // Those sort batches will be processed again after PostRenderOpaque(). Because of this, the particle sort buffers can not be reused. FSortBatch& SortBatch = SortBatches[BatchIndex]; FParticleSortBuffers* SortBuffers = SortBuffersPool.Pop(); SortBatch.SortBuffers = SortBuffers; checkSlow(SortBuffers && SortBatch.GetUsedValueCount() <= SortBuffers->GetSize()); SCOPED_DRAW_EVENTF(RHICmdList, GPUSortBatchPreStep, TEXT("GPUSort_Batch%d(PreStep,%s)"), SortBatch.Id, GetPrecisionString(SortBatch.Flags)); SortBatch.GenerateKeys(RHICmdList, Callbacks, EGPUSortFlags::KeyGenAfterPreRender); } } PostPreRenderEvent.Broadcast(RHICmdList); } )
```

<a id="sym-1327362"></a>

## FGPUSortManager::OnPreRender::__anon332fc3870202

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 829 · function

```
FGPUSortManager::OnPreRender::__anon332fc3870202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 829–874

```
828 Захват лямбды — [this]
830 Вызывает LLM_SCOPE(ELLMTag::GPUSort)
831 Вызывает FinalizeSortBatches()
832 Вызывает UpdateSortBuffersPool(RHICmdList)
834 Если (SortBatches.Num())
837   Вызывает SortBatches.Sort([](const FSortBatch& A, const FSortBatch& B) { return (uint32)A.ProcessingOrder > (uint32)B.ProcessingOrder; })
839   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, GPUKeyGenAndSort, "GPU KeyGen & Sort")
841   Цикл с условием — while (SortBatches.Num() && SortBatches.Last().ProcessingOrder == ESortBatchProcessingOrder::KeyGenAndSortAfterPreRender)
844     Объявляет — FSortBatch SortBatch = SortBatches.Pop();
845     Объявляет — FParticleSortBuffers* SortBuffers = SortBuffersPool.Last();
846     Записывает в SortBatch.SortBuffers значение SortBuffers
847     Вызывает checkSlow(SortBuffers && SortBatch.GetUsedValueCount() <= SortBuffers->GetSize())
849     Вызывает SCOPED_DRAW_EVENTF(RHICmdList, GPUSortBatch, TEXT("GPUSort_Batch%d(%s)"), SortBatch.Id, GetPrecisionString(SortBatch.Flags))
851     Вызывает SortBatch.GenerateKeys(RHICmdList, Callbacks, EGPUSortFlags::KeyGenAfterPreRender)
852     Вызывает SortBatch.SortAndResolve(RHICmdList, FeatureLevel)
855     Вызывает checkSlow(SortBatch.DynamicValueBuffer && SortBatch.DynamicValueBuffer->CurrentSortBatchId == SortBatch.Id)
856     Записывает в SortBatch.DynamicValueBuffer->CurrentSortBatchId значение INDEX_NONE
857     Записывает в SortBatch.SortBuffers значение nullptr
860   Цикл — for (int32 BatchIndex = SortBatches.Num() - 1; BatchIndex >= 0 && SortBatches[BatchIndex].ProcessingOrder == ESortBatchProcessingOrder::KeyGenAfterPreRenderAndSortAfterPostRenderOpaque; --BatchIndex)
863     Объявляет — FSortBatch& SortBatch = SortBatches[BatchIndex];
864     Объявляет — FParticleSortBuffers* SortBuffers = SortBuffersPool.Pop();
865     Записывает в SortBatch.SortBuffers значение SortBuffers
866     Вызывает checkSlow(SortBuffers && SortBatch.GetUsedValueCount() <= SortBuffers->GetSize())
868     Вызывает SCOPED_DRAW_EVENTF(RHICmdList, GPUSortBatchPreStep, TEXT("GPUSort_Batch%d(PreStep,%s)"), SortBatch.Id, GetPrecisionString(SortBatch.Flags))
870     Вызывает SortBatch.GenerateKeys(RHICmdList, Callbacks, EGPUSortFlags::KeyGenAfterPreRender)
873 Вызывает PostPreRenderEvent.Broadcast(RHICmdList)
```

<a id="sym-1327363"></a>

## FGPUSortManager::OnPreRender::__anon332fc3870202::__anon332fc3870302

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 837 · function

```
FGPUSortManager::OnPreRender::__anon332fc3870202::__anon332fc3870302(const FSortBatch& A, const FSortBatch& B)
```

Лямбда AST · строки 837–837

```
837 Захват лямбды — []
837 Возвращает (uint32)A.ProcessingOrder > (uint32)B.ProcessingOrder
```

<a id="sym-1327364"></a>

## FGPUSortManager::OnPostRenderOpaque

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 878 · function

```
void FGPUSortManager::OnPostRenderOpaque(FRDGBuilder & GraphBuilder)
```

AST · строки 878–923

```
880 Вызывает LLM_SCOPE(ELLMTag::GPUSort)
881 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, GPUSort)
882 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
884 Вызывает AddPass( GraphBuilder, RDG_EVENT_NAME("FGPUSortManager::OnPostRenderOpaque"), [this](FRHICommandListImmediate& RHICmdList) { if (SortBatches.Num()) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, GPUKeyGenAndSort, "GPU KeyGen & Sort"); while (SortBatches.Num()) { // Remove the SortBatch but don't remove the SortBuffers from the pool since it can be reused immediately. FSortBatch SortBatch = SortBatches.Pop(); checkSlow((SortBatch.SortBuffers != nullptr) == (SortBatch.ProcessingOrder == ESortBatchProcessingOrder::KeyGenAfterPreRenderAndSortAfterPostRenderOpaque)); SCOPED_DRAW_EVENTF(RHICmdList, GPUSortBatch, TEXT("GPUSort_Batch%d(%s)"), SortBatch.Id, GetPrecisionString(SortBatch.Flags)); if (!SortBatch.SortBuffers) { FParticleSortBuffers* SortBuffers = SortBuffersPool.Pop(); SortBatch.SortBuffers = SortBuffers; checkSlow(SortBuffers && SortBatch.GetUsedValueCount() <= SortBuffers->GetSize()); } SortBatch.GenerateKeys(RHICmdList, Callbacks, EGPUSortFlags::KeyGenAfterPostRenderOpaque); SortBatch.SortAndResolve(RHICmdList, FeatureLevel); // Release the sort batch. checkSlow(SortBatch.DynamicValueBuffer && SortBatch.DynamicValueBuffer->CurrentSortBatchId == SortBatch.Id); SortBatch.DynamicValueBuffer->CurrentSortBatchId = INDEX_NONE; SortBuffersPool.Push(SortBatch.SortBuffers); SortBatch.SortBuffers = nullptr; } } PostPostRenderEvent.Broadcast(RHICmdList); ResetDynamicValuesBuffers(RHICmdList); } )
```

<a id="sym-1327365"></a>

## FGPUSortManager::OnPostRenderOpaque::__anon332fc3870402

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 888 · function

```
FGPUSortManager::OnPostRenderOpaque::__anon332fc3870402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 888–921

```
887 Захват лямбды — [this]
889 Если (SortBatches.Num())
891   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, GPUKeyGenAndSort, "GPU KeyGen & Sort")
893   Цикл с условием — while (SortBatches.Num())
896     Объявляет — FSortBatch SortBatch = SortBatches.Pop();
897     Вызывает checkSlow((SortBatch.SortBuffers != nullptr) == (SortBatch.ProcessingOrder == ESortBatchProcessingOrder::KeyGenAfterPreRenderAndSortAfterPostRenderOpaque))
899     Вызывает SCOPED_DRAW_EVENTF(RHICmdList, GPUSortBatch, TEXT("GPUSort_Batch%d(%s)"), SortBatch.Id, GetPrecisionString(SortBatch.Flags))
901     Если (!SortBatch.SortBuffers)
903       Объявляет — FParticleSortBuffers* SortBuffers = SortBuffersPool.Pop();
904       Записывает в SortBatch.SortBuffers значение SortBuffers
905       Вызывает checkSlow(SortBuffers && SortBatch.GetUsedValueCount() <= SortBuffers->GetSize())
908     Вызывает SortBatch.GenerateKeys(RHICmdList, Callbacks, EGPUSortFlags::KeyGenAfterPostRenderOpaque)
909     Вызывает SortBatch.SortAndResolve(RHICmdList, FeatureLevel)
912     Вызывает checkSlow(SortBatch.DynamicValueBuffer && SortBatch.DynamicValueBuffer->CurrentSortBatchId == SortBatch.Id)
913     Записывает в SortBatch.DynamicValueBuffer->CurrentSortBatchId значение INDEX_NONE
914     Вызывает SortBuffersPool.Push(SortBatch.SortBuffers)
915     Записывает в SortBatch.SortBuffers значение nullptr
918 Вызывает PostPostRenderEvent.Broadcast(RHICmdList)
920 Вызывает ResetDynamicValuesBuffers(RHICmdList)
```

<a id="sym-1327366"></a>

## FGPUSortManager::GetDynamicValueBufferFromPool

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 925 · function

```
FGPUSortManager::FDynamicValueBuffer * FGPUSortManager::GetDynamicValueBufferFromPool(EGPUSortFlags TaskFlags,int32 SortBatchId)
```

AST · строки 925–941

```
927 Перебор — for (FDynamicValueBuffer& DynamicValueBuffer : DynamicValueBufferPool)
930   Если (DynamicValueBuffer.CurrentSortBatchId == INDEX_NONE && TestBatchFlags(DynamicValueBuffer.LastSortBatchFlags, TaskFlags))
932     Записывает в DynamicValueBuffer.CurrentSortBatchId значение SortBatchId
933     Возвращает &DynamicValueBuffer
937 Объявляет — FDynamicValueBuffer* DynamicValueBuffer = new FDynamicValueBuffer;
938 Записывает в DynamicValueBuffer->CurrentSortBatchId значение SortBatchId
939 Вызывает DynamicValueBufferPool.Add(DynamicValueBuffer)
940 Возвращает DynamicValueBuffer
```

<a id="sym-1327367"></a>

## FGPUSortManager::ResetDynamicValuesBuffers

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 943 · function

```
void FGPUSortManager::ResetDynamicValuesBuffers(FRHICommandListBase & RHICmdList)
```

AST · строки 943–965

```
945 Вызывает check(!SortBatches.Num())
947 Если (!GGPUSortStressTest)
949   Цикл — for (int32 Index = 0; Index < DynamicValueBufferPool.Num(); ++Index)
951     Объявляет — FDynamicValueBuffer& DynamicValueBuffer = DynamicValueBufferPool[Index];
952     Вызывает DynamicValueBuffer.SkrinkAndReset(RHICmdList, Settings)
953     Если (DynamicValueBuffer.GetAllocatedCount() == 0)
955       Вызывает DynamicValueBufferPool.RemoveAtSwap(Index)
956       Операция — --Index
960 Иначе
962   Вызывает DynamicValueBufferPool.Empty()
963   Вызывает ReleaseSortBuffers()
```

<a id="sym-1327368"></a>

## FGPUSortManager::ReleaseSortBuffers

Source/Runtime/Engine/Private/GPUSortManager.cpp, строка 967 · function

```
void FGPUSortManager::ReleaseSortBuffers()
```

AST · строки 967–977

```
969 Перебор — for (FParticleSortBuffers* SortBuffers : SortBuffersPool)
971   Вызывает check(SortBuffers)
972   Вызывает SortBuffers->ReleaseRHI()
973   Операция — delete SortBuffers
976 Вызывает SortBuffersPool.Empty()
```

<a id="sym-1327369"></a>

## FGameDelegates::Get

Source/Runtime/Engine/Private/GameDelegates.cpp, строка 6 · function

```
FGameDelegates & FGameDelegates::Get()
```

Границы Ctags · строки 6–11

```
9 Объявляет — static FGameDelegates Singleton;
10 Возвращает Singleton
```

<a id="sym-1327370"></a>

## ParseResolution

Source/Runtime/Engine/Private/GameEngine.cpp, строка 112 · prototype

```
bool ParseResolution(const TCHAR * InResolution,uint32 & OutX,uint32 & OutY,int32 & WindowMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1327371"></a>

## RunSynthBenchmark

Source/Runtime/Engine/Private/GameEngine.cpp, строка 115 · function

```
void RunSynthBenchmark(const TArray<FString> & Args)
```

AST · строки 115–127

```
117 Объявляет — float WorkScale = 10.0f;
119 Если ( Args.Num() > 0 )
121   Записывает в WorkScale значение FCString::Atof(*Args[0])
122   Записывает в WorkScale значение FMath::Clamp(WorkScale, 1.0f, 1000.0f)
125 Объявляет — FSynthBenchmarkResults Result;
126 Вызывает ISynthBenchmark::Get().Run(Result, true, WorkScale)
```

<a id="sym-1327372"></a>

## GenerateConvenientWindowedResolutions

Source/Runtime/Engine/Private/GameEngine.cpp, строка 130 · function

```
void GenerateConvenientWindowedResolutions(int32 WorkAreaWidth,int32 WorkAreaHeight,TArray<FIntPoint> & OutResolutions)
```

AST · строки 130–185

```
132 Объявляет — bool bInPortraitMode = WorkAreaWidth < WorkAreaHeight;
135 Объявляет — static const float Scales[] = { 3.0f / 6.0f, 4.0f / 6.0f, 4.5f / 6.0f, 5.0f / 6.0f };
136 Объявляет — static const float Ratios[] = { 9.0f, 10.0f, 12.0f };
137 Объявляет — static const float MinWidth = 1280.0f;
138 Объявляет — static const float MinHeight = 720.0f;
140 Объявляет — static const uint32 NumScales = sizeof(Scales) / sizeof(float);
141 Объявляет — static const uint32 NumRatios = sizeof(Ratios) / sizeof(float);
143 Цикл — for (uint32 ScaleIndex = 0; ScaleIndex < NumScales; ++ScaleIndex)
145   Цикл — for (uint32 AspectIndex = 0; AspectIndex < NumRatios; ++AspectIndex)
147     Объявляет — float TargetWidth, TargetHeight;
148     Объявляет — float Aspect = Ratios[AspectIndex] / 16.0f;
150     Если (bInPortraitMode)
152       Записывает в TargetHeight значение FMath::RoundToFloat(WorkAreaHeight * Scales[ScaleIndex])
153       Записывает в TargetWidth значение TargetHeight * Aspect
155     Иначе
157       Записывает в TargetWidth значение FMath::RoundToFloat(WorkAreaWidth * Scales[ScaleIndex])
158       Записывает в TargetHeight значение TargetWidth * Aspect
161     Если (TargetWidth < WorkAreaWidth && TargetHeight < WorkAreaHeight && TargetWidth >= MinWidth && TargetHeight >= MinHeight)
163       Вызывает OutResolutions.Add(FIntPoint(TargetWidth, TargetHeight))
169 Если (OutResolutions.Num() == 0)
171   Если (WorkAreaHeight > MinHeight && WorkAreaWidth > MinWidth)
174     Вызывает OutResolutions.Add(FIntPoint(MinWidth, MinHeight))
176   Иначе
180     Объявляет — float TargetWidth = FMath::RoundToFloat((float)WorkAreaWidth) * Scales[NumScales - 1];
181     Объявляет — float TargetHeight = FMath::RoundToFloat((float)WorkAreaHeight) * Scales[NumScales - 1];
182     Вызывает OutResolutions.Add(FIntPoint(TargetWidth, TargetHeight))
```

<a id="sym-1327373"></a>

## GenerateConvenientWindowedResolutions

Source/Runtime/Engine/Private/GameEngine.cpp, строка 187 · function

```
void GenerateConvenientWindowedResolutions(const struct FDisplayMetrics & InDisplayMetrics,TArray<FIntPoint> & OutResolutions)
```

Передаёт управление GenerateConvenientWindowedResolutions с аргументами InDisplayMetrics.PrimaryDisplayWidth, InDisplayMetrics.PrimaryDisplayHeight, OutResolutions. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает GenerateConvenientWindowedResolutions(InDisplayMetrics.PrimaryDisplayWidth, InDisplayMetrics.PrimaryDisplayHeight, OutResolutions)
```

<a id="sym-1327374"></a>

## GetWindowModeType

Source/Runtime/Engine/Private/GameEngine.cpp, строка 199 · function

```
EWindowMode::Type GetWindowModeType(EWindowMode::Type WindowMode)
```

AST · строки 199–202

```
201 Возвращает FPlatformProperties::SupportsWindowedMode() ? WindowMode : EWindowMode::Fullscreen
```

<a id="sym-1327375"></a>

## UGameEngine::UGameEngine

Source/Runtime/Engine/Private/GameEngine.cpp, строка 204 · function

```
UGameEngine::UGameEngine(const FObjectInitializer & ObjectInitializer)
```

AST · строки 204–207

```
205 Инициализирует — : Super(ObjectInitializer)
206 Пустое тело функции.
```

<a id="sym-1327376"></a>

## UGameEngine::CreateGameViewportWidget

Source/Runtime/Engine/Private/GameEngine.cpp, строка 213 · function

```
TSharedRef<SViewport> UGameEngine::CreateGameViewportWidget()
```

AST · строки 213–226

```
215 Объявляет — bool bRenderDirectlyToWindow = (!StartupMovieCaptureHandle.IsValid() || IMovieSceneCaptureModule::Get().IsStereoAllowed()) && GIsDumpingMovie == 0;
217 Объявляет — const bool bStereoAllowed = bRenderDirectlyToWindow;
219 Возвращает SNew(SViewport) // Render directly to the window backbuffer unless capturing a movie or getting screenshots // @todo TEMP .RenderDirectlyToWindow(bRenderDirectlyToWindow) //gamma handled by the scene renderer .EnableGammaCorrection(false) .EnableStereoRendering(bStereoAllowed)
```

<a id="sym-1327377"></a>

## UGameEngine::CreateGameViewportWidget

Source/Runtime/Engine/Private/GameEngine.cpp, строка 228 · function

```
void UGameEngine::CreateGameViewportWidget(UGameViewportClient * GameViewportClient)
```

AST · строки 228–231

```
230 Записывает в GameViewportWidget значение CreateGameViewportWidget()
```

<a id="sym-1327378"></a>

## UGameEngine::CreateGameViewport

Source/Runtime/Engine/Private/GameEngine.cpp, строка 233 · function

```
void UGameEngine::CreateGameViewport(UGameViewportClient * GameViewportClient)
```

AST · строки 233–274

```
235 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateGameViewport)
236 Вызывает check(GameViewportWindow.IsValid())
237 Вызывает check(!SceneViewport.IsValid())
239 Если ( !GameViewportWidget.IsValid() )
241   Записывает в GameViewportWidget значение CreateGameViewportWidget()
243 Записывает в SceneViewport значение GameViewportClient->CreateViewport(GameViewportWidget)
245 Объявляет — auto Window = GameViewportWindow.Pin();
247 Вызывает Window->SetOnWindowClosed( FOnWindowClosed::CreateUObject( this, &UGameEngine::OnGameWindowClosed ) )
250 Объявляет — int32 SaveWinPos;
251 Если (FParse::Value(FCommandLine::Get(), TEXT("SAVEWINPOS="), SaveWinPos) && SaveWinPos > 0 )
254   Объявляет — const int32 SaveWinPosIndex = SaveWinPos - 1;
255   Объявляет — const int32 MaxSlots = GetGameUserSettings()->GetMaxNumWindowPositionSaveSlots();
257   Если (SaveWinPosIndex < MaxSlots)
259     Вызывает Window->SetOnWindowMoved(FOnWindowMoved::CreateWeakLambda(this, [SaveWinPosIndex, this](const TSharedRef<SWindow>& WindowBeingMoved) { this->OnGameWindowMoved_SavePosition(WindowBeingMoved, SaveWinPosIndex); }))
264   Иначе
266     Вызывает UE_LOGF(LogEngine, Warning, "SaveWinPos index %d exceeds the maximum of %d. See cvar GameUserSettings.WindowPositionsMaxSize. Window position won't be saved.", SaveWinPosIndex, MaxSlots - 1)
270 Вызывает RegisterViewport(SceneViewport.ToSharedRef())
273 Вызывает FViewport::ViewportResizedEvent.AddUObject(this, &UGameEngine::OnViewportResized)
```

<a id="sym-1327379"></a>

## UGameEngine::CreateGameViewport::__anon87f3cb480102

Source/Runtime/Engine/Private/GameEngine.cpp, строка 260 · function

```
UGameEngine::CreateGameViewport::__anon87f3cb480102(const TSharedRef<SWindow>& WindowBeingMoved)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [SaveWinPosIndex, this]
261 Вызывает this->OnGameWindowMoved_SavePosition(WindowBeingMoved, SaveWinPosIndex)
```

<a id="sym-1327380"></a>

## UGameEngine::GetGameSceneViewport

Source/Runtime/Engine/Private/GameEngine.cpp, строка 276 · function

```
FSceneViewport * UGameEngine::GetGameSceneViewport(UGameViewportClient * ViewportClient) const
```

Возвращает результат ViewportClient->GetGameViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает ViewportClient->GetGameViewport()
```

<a id="sym-1327381"></a>

## UGameEngine::EnableGameWindowSettingsOverride

Source/Runtime/Engine/Private/GameEngine.cpp, строка 281 · function

```
void UGameEngine::EnableGameWindowSettingsOverride(bool bEnabled)
```

AST · строки 281–285

```
283 Вызывает check(IsInGameThread())
284 Записывает в bGameWindowSettingsOverrideEnabled значение bEnabled
```

<a id="sym-1327382"></a>

## UGameEngine::ConditionallyOverrideSettings

Source/Runtime/Engine/Private/GameEngine.cpp, строка 287 · function

```
void UGameEngine::ConditionallyOverrideSettings(int32 & ResolutionX,int32 & ResolutionY,EWindowMode::Type & WindowMode,int32 MonitorIndex)
```

AST · строки 287–306

```
289 Если (bGameWindowSettingsOverrideEnabled)
291   Если (FParse::Param(FCommandLine::Get(), TEXT("Windowed")) || FParse::Param(FCommandLine::Get(), TEXT("SimMobile")))
294     Записывает в WindowMode значение EWindowMode::Windowed
296   Иначе
296     Если (FParse::Param(FCommandLine::Get(), TEXT("FullScreen")))
299       Объявляет — static auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FullScreenMode"));
300       Вызывает check(CVar)
301       Записывает в WindowMode значение CVar->GetValueOnGameThread() == 0 ? EWindowMode::Fullscreen : EWindowMode::WindowedFullscreen
305 Вызывает DetermineGameWindowResolution(ResolutionX, ResolutionY, WindowMode, false, MonitorIndex)
```

<a id="sym-1327383"></a>

## UGameEngine::DetermineGameWindowResolution

Source/Runtime/Engine/Private/GameEngine.cpp, строка 308 · function

```
void UGameEngine::DetermineGameWindowResolution(int32 & ResolutionX,int32 & ResolutionY,EWindowMode::Type & WindowMode,bool bUseWorkAreaForWindowed,int32 MonitorIndex)
```

AST · строки 308–462

```
310 Объявляет — FString ResolutionStr;
310 Операция — ;
311 Если (bGameWindowSettingsOverrideEnabled && FParse::Value(FCommandLine::Get(), TEXT("Res="), ResolutionStr))
313   Объявляет — uint32 ResX = 0;
314   Объявляет — uint32 ResY = 0;
315   Объявляет — int32 WinMode = EWindowMode::Windowed;
317   Если (ParseResolution(*ResolutionStr, ResX, ResY, WinMode))
319     Записывает в ResolutionX значение ResX
320     Записывает в ResolutionY значение ResY
321     Записывает в WindowMode значение EWindowMode::ConvertIntToWindowMode(WinMode)
324 Иначе
326   Объявляет — bool UserSpecifiedWidth = bGameWindowSettingsOverrideEnabled && FParse::Value(FCommandLine::Get(), TEXT("ResX="), ResolutionX);
327   Объявляет — bool UserSpecifiedHeight = bGameWindowSettingsOverrideEnabled && FParse::Value(FCommandLine::Get(), TEXT("ResY="), ResolutionY);
329   Объявляет — const float AspectRatio = 16.0f / 9.0f;
331   Если (UserSpecifiedWidth && !UserSpecifiedHeight)
333     Записывает в ResolutionY значение int32(ResolutionX / AspectRatio)
335   Иначе
335     Если (UserSpecifiedHeight && !UserSpecifiedWidth)
337       Записывает в ResolutionX значение int32(ResolutionY * AspectRatio)
342 Записывает в WindowMode значение (!FPlatformProperties::SupportsWindowedMode() && (WindowMode == EWindowMode::Windowed || WindowMode == EWindowMode::WindowedFullscreen)) ? EWindowMode::Fullscreen : WindowMode
345 Объявляет — FDisplayMetrics DisplayMetrics;
346 Если (FSlateApplication::IsInitialized())
348   Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
350 Иначе
352   Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
357 Объявляет — int32 MaxResolutionX = bUseWorkAreaForWindowed && WindowMode == EWindowMode::Windowed ? DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left : DisplayMetrics.PrimaryDisplayWidth;
358 Объявляет — int32 MaxResolutionY = bUseWorkAreaForWindowed && WindowMode == EWindowMode::Windowed ? DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top : DisplayMetrics.PrimaryDisplayHeight;
359 Объявляет — float DisplayAspect = (float)DisplayMetrics.PrimaryDisplayWidth / (float)DisplayMetrics.PrimaryDisplayHeight;
360 Если (DisplayMetrics.MonitorInfo.IsValidIndex(MonitorIndex))
363   Объявляет — const FMonitorInfo& Info = DisplayMetrics.MonitorInfo[MonitorIndex];
364   Объявляет — int32 MonitorWidth = Info.MaxResolution.X;
365   Объявляет — int32 MonitorHeight = Info.MaxResolution.Y;
366   Если (MonitorWidth == 0 || MonitorHeight == 0)
368     Записывает в MonitorWidth значение Info.NativeWidth
369     Записывает в MonitorHeight значение Info.NativeHeight
372   Записывает в DisplayAspect значение (float)MonitorWidth / (float)MonitorHeight
374   Если (bUseWorkAreaForWindowed && WindowMode == EWindowMode::Windowed)
376     Записывает в MaxResolutionX значение Info.WorkArea.Right - Info.WorkArea.Left
377     Записывает в MaxResolutionY значение Info.WorkArea.Bottom - Info.WorkArea.Top
379   Иначе
381     Записывает в MaxResolutionX значение MonitorWidth
382     Записывает в MaxResolutionY значение MonitorHeight
385 Иначе
385   Если (WindowMode == EWindowMode::Fullscreen && !DisplayMetrics.MonitorInfo.IsEmpty())
389     Записывает в MaxResolutionX значение DisplayMetrics.MonitorInfo[0].NativeWidth
390     Записывает в MaxResolutionY значение DisplayMetrics.MonitorInfo[0].NativeHeight
393     Перебор — for (const FMonitorInfo& MonitorInfo : DisplayMetrics.MonitorInfo)
395       Если (MonitorInfo.bIsPrimary)
398         Записывает в MaxResolutionX значение MonitorInfo.MaxResolution.X
399         Записывает в MaxResolutionY значение MonitorInfo.MaxResolution.Y
402         Если (MaxResolutionX == 0 || MaxResolutionY == 0)
404           Записывает в MaxResolutionX значение MonitorInfo.NativeWidth
405           Записывает в MaxResolutionY значение MonitorInfo.NativeHeight
408         Выходит из ближайшего цикла или switch — break;
414 Объявляет — const bool bForceRes = bGameWindowSettingsOverrideEnabled && FParse::Param(FCommandLine::Get(), TEXT("ForceRes"));
417 Если (!bForceRes && !IsRunningDedicatedServer() && ((ResolutionX <= 0 || ResolutionX > MaxResolutionX) || (ResolutionY <= 0 || ResolutionY > MaxResolutionY)))
419   Записывает в ResolutionX значение MaxResolutionX
420   Записывает в ResolutionY значение MaxResolutionY
423   Если (WindowMode == EWindowMode::Windowed)
425     Объявляет — TArray<FIntPoint> WindowedResolutions;
426     Вызывает GenerateConvenientWindowedResolutions(MaxResolutionX, MaxResolutionY, WindowedResolutions)
428     Если (WindowedResolutions.Num() > 0)
431       Записывает в ResolutionX значение WindowedResolutions[WindowedResolutions.Num() - 1].X
432       Записывает в ResolutionY значение WindowedResolutions[WindowedResolutions.Num() - 1].Y
435       Цикл — for (int32 i = WindowedResolutions.Num() - 1; i >= 0; --i)
437         Объявляет — float Aspect = (float)WindowedResolutions[i].X / (float)WindowedResolutions[i].Y;
438         Если (FMath::Abs(Aspect - DisplayAspect) < UE_KINDA_SMALL_NUMBER)
440           Записывает в ResolutionX значение WindowedResolutions[i].X
441           Записывает в ResolutionY значение WindowedResolutions[i].Y
442           Выходит из ближайшего цикла или switch — break;
450 Если (FPlatformProperties::HasFixedResolution())
453   Записывает в ResolutionX значение DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left
454   Записывает в ResolutionY значение DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top
455   Вызывает FSystemResolution::RequestResolutionChange(ResolutionX, ResolutionY, EWindowMode::Fullscreen)
458 Если (bGameWindowSettingsOverrideEnabled && FParse::Param(FCommandLine::Get(), TEXT("Portrait")))
460   Вызывает Swap(ResolutionX, ResolutionY)
```

<a id="sym-1327384"></a>

## UGameEngine::CreateGameWindow

Source/Runtime/Engine/Private/GameEngine.cpp, строка 464 · function

```
TSharedRef<SWindow> UGameEngine::CreateGameWindow()
```

AST · строки 464–727

```
466 Объявляет — FString DeviceLocalizedName;
467 Объявляет — int32 ResX = GSystemResolution.ResX;
468 Объявляет — int32 ResY = GSystemResolution.ResY;
469 Объявляет — EWindowMode::Type WindowMode = GSystemResolution.WindowMode;
470 Объявляет — const int32 MonitorIndex = GSystemResolution.MonitorIndex;
472 Вызывает ConditionallyOverrideSettings(ResX, ResY, WindowMode, MonitorIndex)
475 Если (ResX != GSystemResolution.ResX || ResY != GSystemResolution.ResY || WindowMode != GSystemResolution.WindowMode)
477   Вызывает FSystemResolution::RequestResolutionChange(ResX, ResY, WindowMode)
478   Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
487 Объявляет — FText WindowTitleOverride = FText();
488 Вызывает GConfig->GetText(TEXT("/Script/EngineSettings.GeneralProjectSettings"), TEXT("ProjectDisplayedTitle"), WindowTitleOverride, GGameIni)
489 Объявляет — const FText WindowTitleComponent = WindowTitleOverride.IsEmpty() ? NSLOCTEXT("UnrealEd", "GameWindowTitle", "{GameName}") : WindowTitleOverride;
491 Объявляет — FText WindowDebugInfoComponent = FText();
492 Ветка препроцессора — #if !UE_BUILD_SHIPPING
494   Объявляет — FText WindowDebugInfoOverride = FText();
495   Вызывает GConfig->GetText(TEXT("/Script/EngineSettings.GeneralProjectSettings"), TEXT("ProjectDebugTitleInfo"), WindowDebugInfoOverride, GGameIni)
496   Записывает в WindowDebugInfoComponent значение WindowDebugInfoOverride.IsEmpty() ? NSLOCTEXT("UnrealEd", "GameWindowTitleDebugInfo", "({PlatformArchitecture}-bit {BuildConfiguration} {RHIName})") : WindowDebugInfoOverride
500 Объявляет — const FText PlatformBits = FText::FromString( TEXT( "64" ) );
503 Объявляет — FFormatNamedArguments Args;
504 Вызывает Args.Add( TEXT("GameName"), FText::FromString( FApp::GetProjectName() ) )
505 Вызывает Args.Add( TEXT("PlatformArchitecture"), PlatformBits )
507 Объявляет — FText RHIName = FText::FromName(LegacyShaderPlatformToShaderFormat( GMaxRHIShaderPlatform ));
508 Ветка препроцессора — #if WITH_EDITOR
509   Объявляет — FString ShaderPlatformName;
511   Если (FParse::Value(FCommandLine::Get(), TEXT("OverrideSP="), ShaderPlatformName) && !ShaderPlatformName.IsEmpty())
513     Объявляет — EShaderPlatform OverrideShaderPlatform = FDataDrivenShaderPlatformInfo::GetShaderPlatformFromName(*ShaderPlatformName);
514     Если (OverrideShaderPlatform != SP_NumPlatforms)
516       Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(OverrideShaderPlatform))
518         Объявляет — FString DeviceProfileName;
519         Объявляет — FString FriendlyDeviceProfilePreviewName = FDataDrivenShaderPlatformInfo::GetFriendlyName(OverrideShaderPlatform).ToString();
521         Если (FParse::Value(FCommandLine::Get(), TEXT("dp.Override="), DeviceProfileName))
523           Обновляет FriendlyDeviceProfilePreviewName операцией += с TEXT(" DeviceProfile: ") + DeviceProfileName
525         Записывает в RHIName значение FText::FromName(FName(FriendlyDeviceProfilePreviewName))
530 Вызывает Args.Add( TEXT("RHIName"), RHIName)
531 Вызывает Args.Add( TEXT("BuildConfiguration"), FText::FromString(LexToString(FApp::GetBuildConfiguration()) ) )
536 Объявляет — const FText WindowTitleVar = FText::Format( FText::FromString(TEXT("{0} {1} {2}")), WindowTitleComponent, WindowDebugInfoComponent, FGlobalTabmanager::Get()->GetApplicationTitle() );
537 Объявляет — const FText WindowTitle = FText::Format(WindowTitleVar, Args);
539 Объявляет — auto GetProjectSettingBool = [](const FString& ParamName, bool Default) -> bool { bool Temp = Default; GConfig->GetBool(TEXT("/Script/EngineSettings.GeneralProjectSettings"), *ParamName, Temp, GGameIni); return Temp; };
546 Объявляет — auto GetProjectSettingInt = [](const FString& ParamName, int Default) -> int32 { int32 Temp = Default; GConfig->GetInt(TEXT("/Script/EngineSettings.GeneralProjectSettings"), *ParamName, Temp, GGameIni); return Temp; };
553 Объявляет — const bool bShouldPreserveAspectRatio = GetProjectSettingBool(TEXT("bShouldWindowPreserveAspectRatio"), true);
554 Объявляет — const bool bUseBorderlessWindow = GetProjectSettingBool(TEXT("bUseBorderlessWindow"), false) && PLATFORM_SUPPORTS_BORDERLESS_WINDOW;
555 Объявляет — const bool bAllowWindowResize = GetProjectSettingBool(TEXT("bAllowWindowResize"), true);
556 Объявляет — const bool bAllowClose = GetProjectSettingBool(TEXT("bAllowClose"), true);
557 Объявляет — const bool bAllowMaximize = GetProjectSettingBool(TEXT("bAllowMaximize"), true);
558 Объявляет — const bool bAllowMinimize = GetProjectSettingBool(TEXT("bAllowMinimize"), true);
560 Объявляет — const int32 MinWindowWidth = GetProjectSettingInt(TEXT("MinWindowWidth"), 640);
561 Объявляет — const int32 MinWindowHeight = GetProjectSettingInt(TEXT("MinWindowHeight"), 480);
564 Объявляет — EAutoCenter AutoCenterType = EAutoCenter::PrimaryWorkArea;
565 Объявляет — int32 WinX=0;
566 Объявляет — int32 WinY=0;
567 Если (FParse::Value(FCommandLine::Get(), TEXT("WinX="), WinX) && FParse::Value(FCommandLine::Get(), TEXT("WinY="), WinY))
569   Записывает в AutoCenterType значение EAutoCenter::None
573 Объявляет — int32 SaveWinPos;
574 Если (FParse::Value(FCommandLine::Get(), TEXT("SAVEWINPOS="), SaveWinPos) && SaveWinPos > 0)
577   Объявляет — FString ScriptEngineCategory = "/Script/Engine.Engine";
578   Объявляет — FString GameUserSettingsCategory = "/Script/Engine.GameUserSettings";
579   Вызывает GConfig->GetString(*ScriptEngineCategory, TEXT("GameUserSettingsClassName"), GameUserSettingsCategory, GEngineIni)
586   Если (GConfig->GetInt(*GameUserSettingsCategory, TEXT("WindowPosX"), WinX, GGameUserSettingsIni) && GConfig->GetInt(*GameUserSettingsCategory, TEXT("WindowPosY"), WinY, GGameUserSettingsIni))
589     Записывает в AutoCenterType значение EAutoCenter::None
591   Иначе
593     Объявляет — TArray<FString> PositionStrings;
594     Вызывает GConfig->GetArray(*GameUserSettingsCategory, TEXT("WindowPositions"), PositionStrings, GGameUserSettingsIni)
597     Объявляет — int32 Index = SaveWinPos - 1;
598     Если (PositionStrings.IsValidIndex(Index))
600       Объявляет — FIntPoint Position;
601       Если (Position.InitFromString(PositionStrings[Index]))
603         Записывает в WinX значение Position.X
604         Записывает в WinY значение Position.Y
605         Записывает в AutoCenterType значение EAutoCenter::None
607       Иначе
609         Вызывает UE_LOGF(LogEngine, Warning, "Saved position for SaveWinPos=%d invalid, ignoring.", SaveWinPos)
618 Объявляет — TOptional<float> MaxWindowWidth;
619 Объявляет — TOptional<float> MaxWindowHeight;
620 Если (WindowMode == EWindowMode::Windowed)
623   Объявляет — FDisplayMetrics DisplayMetrics;
624   Если (FSlateApplication::IsInitialized())
626     Вызывает FSlateApplication::Get().GetInitialDisplayMetrics(DisplayMetrics)
628   Иначе
630     Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
633   Записывает в MaxWindowWidth значение FMath::Max(DisplayMetrics.VirtualDisplayRect.Right - DisplayMetrics.VirtualDisplayRect.Left, ResX)
634   Записывает в MaxWindowHeight значение FMath::Max(DisplayMetrics.VirtualDisplayRect.Bottom - DisplayMetrics.VirtualDisplayRect.Top, ResY)
637 Если ((MonitorIndex != -1) && (AutoCenterType == EAutoCenter::PrimaryWorkArea))
639   Объявляет — FDisplayMetrics DisplayMetrics;
640   Если (FSlateApplication::IsInitialized())
642     Вызывает FSlateApplication::Get().GetInitialDisplayMetrics(DisplayMetrics)
644   Иначе
646     Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
649   Если (DisplayMetrics.MonitorInfo.IsValidIndex(MonitorIndex))
651     Записывает в AutoCenterType значение EAutoCenter::None
652     Записывает в WinX значение DisplayMetrics.MonitorInfo[MonitorIndex].WorkArea.Left
653     Записывает в WinY значение DisplayMetrics.MonitorInfo[MonitorIndex].WorkArea.Top
655     Если (WindowMode == EWindowMode::Windowed)
657       Объявляет — const FPlatformRect& WorkArea = DisplayMetrics.MonitorInfo[MonitorIndex].WorkArea;
658       Объявляет — const int32 WorkWidth = WorkArea.Right - WorkArea.Left;
659       Объявляет — const int32 WorkHeight = WorkArea.Bottom - WorkArea.Top;
661       Если (ResX < WorkWidth)
663         Обновляет WinX операцией += с (WorkWidth - ResX) / 2
666       Если (ResY < WorkHeight)
668         Обновляет WinY операцией += с (WorkHeight - ResY) / 2
674 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Style(bUseBorderlessWindow ? &FWindowStyle::GetBorderless() : &FCoreStyle::Get().GetWidgetStyle<FWindowStyle>("Window")) .ClientSize(FVector2D(ResX, ResY)) .AdjustInitialSizeAndPositionForDPIScale(false) .Title(WindowTitle) .AutoCenter(AutoCenterType) .ScreenPosition(FVector2D(WinX, WinY)) .MinWidth(MinWindowWidth) .MinHeight(MinWindowHeight) .MaxWidth(MaxWindowWidth) .MaxHeight(MaxWindowHeight) .FocusWhenFirstShown(true) .SaneWindowPlacement(AutoCenterType == EAutoCenter::None) .UseOSWindowBorder(!bUseBorderlessWindow) .CreateTitleBar(!bUseBorderlessWindow) .ShouldPreserveAspectRatio(bShouldPreserveAspectRatio) .LayoutBorder(bUseBorderlessWindow ? FMargin(0) : FMargin(5, 5, 5, 5)) .SizingRule(bAllowWindowResize ? ESizingRule::UserSized : ESizingRule::FixedSize) .HasCloseButton(bAllowClose) .SupportsMinimize(bAllowMinimize) .SupportsMaximize(bAllowMaximize);
695 Вызывает Window->SetAllowFastUpdate(true)
697 Объявляет — const bool bShowImmediately = false;
699 Вызывает FSlateApplication::Get().AddWindow( Window, bShowImmediately )
704 Если (WindowMode == EWindowMode::Fullscreen)
706   Вызывает Window->SetWindowMode(EWindowMode::WindowedFullscreen)
708 Иначе
710   Вызывает Window->SetWindowMode(WindowMode)
714 Если (FSlateApplication::Get().IsRenderingOffScreen() && !FNullPlatformApplicationMisc::IsUsingNullApplication())
716   Вызывает FSlateApplicationBase::Get().GetRenderer()->CreateViewport(Window)
718 Иначе
720   Вызывает Window->ShowWindow()
724 Вызывает FSlateApplication::Get().Tick()
726 Возвращает Window
```

<a id="sym-1327385"></a>

## UGameEngine::CreateGameWindow::__anon87f3cb480202

Source/Runtime/Engine/Private/GameEngine.cpp, строка 540 · function

```
bool UGameEngine::CreateGameWindow::__anon87f3cb480202(const FString& ParamName, bool Default)
```

Лямбда AST · строки 540–544

```
539 Захват лямбды — []
541 Объявляет — bool Temp = Default;
542 Вызывает GConfig->GetBool(TEXT("/Script/EngineSettings.GeneralProjectSettings"), *ParamName, Temp, GGameIni)
543 Возвращает Temp
```

<a id="sym-1327386"></a>

## UGameEngine::CreateGameWindow::__anon87f3cb480302

Source/Runtime/Engine/Private/GameEngine.cpp, строка 547 · function

```
int32 UGameEngine::CreateGameWindow::__anon87f3cb480302(const FString& ParamName, int Default)
```

Лямбда AST · строки 547–551

```
546 Захват лямбды — []
548 Объявляет — int32 Temp = Default;
549 Вызывает GConfig->GetInt(TEXT("/Script/EngineSettings.GeneralProjectSettings"), *ParamName, Temp, GGameIni)
550 Возвращает Temp
```

<a id="sym-1327387"></a>

## UGameEngine::SwitchGameWindowToUseGameViewport

Source/Runtime/Engine/Private/GameEngine.cpp, строка 729 · function

```
void UGameEngine::SwitchGameWindowToUseGameViewport()
```

AST · строки 729–766

```
731 Если (TSharedPtr<SWindow> GameViewportWindowPtr = GameViewportWindow.Pin())
733   Если (GameViewportWindowPtr->GetContent() != GameViewportWidget)
735     Если (!GameViewportWidget.IsValid())
737       Вызывает CreateGameViewport(GameViewport)
740     Если (GameViewportWidget.IsValid() && FSlateApplication::IsInitialized())
742       Вызывает GameViewportWindowPtr->SetContent(GameViewportWidget.ToSharedRef())
743       Вызывает GameViewportWindowPtr->SlatePrepass(FSlateApplication::Get().GetApplicationScale() * GameViewportWindowPtr->GetNativeWindow()->GetDPIScaleFactor())
745     Иначе
747       Вызывает UE_LOGF(LogEngine, Error, "The Game Viewport Widget is invalid.")
751     Если (SceneViewport.IsValid() && FSlateApplication::IsInitialized())
753       Вызывает SceneViewport->SetMonitorIndexForResize(GSystemResolution.MonitorIndex)
754       Вызывает SceneViewport->ResizeFrame((uint32)GSystemResolution.ResX, (uint32)GSystemResolution.ResY, GSystemResolution.WindowMode)
758       Если (GameViewportWidget.IsValid())
760         Вызывает FSlateApplication::Get().RegisterGameViewport(GameViewportWidget.ToSharedRef())
762       Вызывает FSlateApplication::Get().SetAllUserFocusToGameViewport(EFocusCause::SetDirectly)
```

<a id="sym-1327388"></a>

## UGameEngine::OnGameWindowClosed

Source/Runtime/Engine/Private/GameEngine.cpp, строка 768 · function

```
void UGameEngine::OnGameWindowClosed(const TSharedRef<SWindow> & WindowBeingClosed)
```

AST с фрагментами · строки 768–781

```
770 Вызывает FSlateApplication::Get().UnregisterGameViewport()
771 Ветка препроцессора — #if UE_BUILD_SHIPPING || WITH_EDITOR
773   Если (ensure(SceneViewport.IsValid()))
773     Операция — 
777 Вызывает GameViewport->CloseRequested(SceneViewport.Get())
778 Вызывает UnregisterViewport(SceneViewport.ToSharedRef())
779 Вызывает SceneViewport.Reset()
```

<a id="sym-1327389"></a>

## UGameEngine::OnGameWindowMoved_SavePosition

Source/Runtime/Engine/Private/GameEngine.cpp, строка 783 · function

```
void UGameEngine::OnGameWindowMoved_SavePosition(const TSharedRef<SWindow> & WindowBeingMoved,int32 SaveWinPosIndex)
```

AST · строки 783–794

```
785 Объявляет — const FSlateRect WindowRect = WindowBeingMoved->GetRectInScreen();
789 Вызывает GetGameUserSettings()->ReloadWindowPositions()
792 Вызывает GetGameUserSettings()->SetWindowPosition(WindowRect.Left, WindowRect.Top, SaveWinPosIndex)
793 Вызывает GetGameUserSettings()->SaveConfig()
```

<a id="sym-1327390"></a>

## UGameEngine::OnGameWindowMoved

Source/Runtime/Engine/Private/GameEngine.cpp, строка 796 · function

```
void UGameEngine::OnGameWindowMoved(const TSharedRef<SWindow> & WindowBeingMoved)
```

Передаёт управление OnGameWindowMoved_SavePosition с аргументами WindowBeingMoved, 0. Сам вызов записан как отдельная инструкция.

AST · строки 796–799

```
798 Вызывает OnGameWindowMoved_SavePosition(WindowBeingMoved, 0)
```

<a id="sym-1327391"></a>

## UGameEngine::RedrawViewports

Source/Runtime/Engine/Private/GameEngine.cpp, строка 801 · function

```
void UGameEngine::RedrawViewports(bool bShouldPresent)
```

AST · строки 801–808

```
803 Если ( GameViewport != NULL )
805   Вызывает GameViewport->LayoutPlayers()
807 Вызывает Super::RedrawViewports(bShouldPresent)
```

<a id="sym-1327392"></a>

## UGameEngine::OnViewportResized

Source/Runtime/Engine/Private/GameEngine.cpp, строка 810 · function

```
void UGameEngine::OnViewportResized(FViewport * Viewport,uint32 Unused)
```

AST · строки 810–827

```
812 Если (Viewport && Viewport == SceneViewport.Get() && GameViewportWindow.IsValid() && GameViewportWindow.Pin()->GetWindowMode() == EWindowMode::Windowed)
814   Объявляет — const FIntPoint ViewportSize = Viewport->GetSizeXY();
815   Если (ViewportSize.X > 0 && ViewportSize.Y > 0)
817     Записывает в GSystemResolution.ResX значение ViewportSize.X
818     Записывает в GSystemResolution.ResY значение ViewportSize.Y
819     Вызывает FSystemResolution::RequestResolutionChange(GSystemResolution.ResX, GSystemResolution.ResY, EWindowMode::Windowed)
821     Объявляет — UGameUserSettings* Settings = GetGameUserSettings();
822     Вызывает Settings->SetScreenResolution(ViewportSize)
823     Вызывает Settings->ConfirmVideoMode()
824     Вызывает Settings->RequestUIUpdate()
```

<a id="sym-1327393"></a>

## UGameEngine::OnGPUCrash

Source/Runtime/Engine/Private/GameEngine.cpp, строка 829 · function

```
void UGameEngine::OnGPUCrash()
```

AST · строки 829–873

```
831 Ветка препроцессора — #if PLATFORM_WINDOWS
832   Объявляет — static IConsoleVariable* ScreenshotOnCrash = IConsoleManager::Get().FindConsoleVariable(TEXT("WindowsPlatformCrashContext.ScreenshotOnGPUCrash"));
833   Если (GIsEditor || !ScreenshotOnCrash || !ScreenshotOnCrash->GetBool())
835     Завершает вызов без значения
839   Объявляет — uint32 Width = 0, Height = 0;
840   Объявляет — TArray<FColor> Pixels;
842   Объявляет — TSharedPtr<SWindow> Window = GameViewportWindow.Pin();
843   Если (Window)
845     Объявляет — TSharedPtr<FGenericWindow> NativeWindow = Window->GetNativeWindow();
846     Если (NativeWindow && NativeWindow->IsDefinitionValid())
848       Объявляет — const TSharedPtr<FWindowsWindow> WindowsWindow = StaticCastSharedPtr<FWindowsWindow>(NativeWindow);
849       Записывает в Pixels значение WindowsWindow->GetWindowPixels(Width, Height)
853   Если (!Pixels.IsEmpty())
855     Вызывает check(Width > 0 && Height > 0)
856     Объявляет — TArray64<uint8> JPGData;
857     Объявляет — FImageView Image((void*)Pixels.GetData(), Width, Height, ERawImageFormat::BGRA8);
858     Вызывает FImageUtils::CompressImage(JPGData, TEXT("jpg"), Image, 70)
860     Объявляет — FString ScreenshotPath = FPaths::Combine(FPaths::ProjectLogDir(), TEXT("CrashCapture.jpg"));
861     Если (FFileHelper::SaveArrayToFile(JPGData, *ScreenshotPath))
863       Вызывает FWindowsPlatformCrashContext::SetEngineData(TEXT("CrashScreenshotWidth"), FString::FromInt(Width))
864       Вызывает FWindowsPlatformCrashContext::SetEngineData(TEXT("CrashScreenshotHeight"), FString::FromInt(Height))
865       Вызывает FWindowsPlatformCrashContext::AddOptionalAttachment(ScreenshotPath)
867     Иначе
869       Вызывает UE_LOGF(LogEngine, Warning, "Error saving crash screenshot to file: %ls", *ScreenshotPath)
```

<a id="sym-1327394"></a>

## UEngine::UEngine

Source/Runtime/Engine/Private/GameEngine.cpp, строка 878 · function

```
UEngine::UEngine(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 878–941

```
879 Инициализирует — : Super(ObjectInitializer) , ViewExtensions( new FSceneViewExtensions() )
882 Записывает в C_WorldBox значение FColor(0, 0, 40, 255)
883 Записывает в C_BrushWire значение FColor(192, 0, 0, 255)
884 Записывает в C_AddWire значение FColor(127, 127, 255, 255)
885 Записывает в C_SubtractWire значение FColor(255, 127, 127, 255)
886 Записывает в C_SemiSolidWire значение FColor(127, 255, 0, 255)
887 Записывает в C_NonSolidWire значение FColor(63, 192, 32, 255)
888 Записывает в C_WireBackground значение FColor(0, 0, 0, 255)
889 Записывает в C_ScaleBoxHi значение FColor(223, 149, 157, 255)
890 Записывает в C_VolumeCollision значение FColor(149, 223, 157, 255)
891 Записывает в C_BSPCollision значение FColor(149, 157, 223, 255)
892 Записывает в C_OrthoBackground значение FColor(30, 30, 30, 255)
893 Записывает в C_Volume значение FColor(255, 196, 255, 255)
894 Записывает в C_BrushShape значение FColor(128, 255, 128, 255)
896 Записывает в SelectionHighlightIntensity значение 0.0f
897 Записывает в BSPSelectionHighlightIntensity значение 0.0f
899 Записывает в SelectionHighlightIntensityBillboards значение 0.25f
901 Записывает в bIsInitialized значение false
903 Записывает в BeginStreamingPauseDelegate значение NULL
904 Записывает в EndStreamingPauseDelegate значение NULL
906 Записывает в bCanBlueprintsTickByDefault значение true
907 Записывает в bOptimizeAnimBlueprintMemberVariableAccess значение true
908 Записывает в bAllowMultiThreadedAnimationUpdate значение true
910 Записывает в bUseFixedFrameRate значение false
911 Записывает в FixedFrameRate значение 30.f
913 Записывает в bIsVanillaProduct значение false
915 Записывает в bGenerateDefaultTimecode значение true
916 Записывает в GenerateDefaultTimecodeFrameRate значение FFrameRate(24, 1)
917 Записывает в GenerateDefaultTimecodeFrameDelay значение 0.f
919 Записывает в GameScreenshotSaveDirectory.Path значение FPaths::ScreenShotDir()
921 Записывает в LastGCFrame значение TNumericLimits<uint64>::Max()
923 Ветка препроцессора — #if !UE_SERVER
925   Записывает в bIsDynamicResolutionPaused значение false
926   Записывает в bDynamicResolutionEnableUserSetting значение false
927   Записывает в LastDynamicResolutionEvent значение EDynamicResolutionStateEvent::EndFrame
929   Если (!IsRunningDedicatedServer() && !IsRunningCommandlet())
931     Записывает в DynamicResolutionState значение NextDynamicResolutionState = FDynamicResolutionHeuristicProxy::CreateDefaultState()
937 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PreRenderDelegateEx.AddLambda([this](FRDGBuilder&) { PreRenderDelegate.Broadcast(); });
939 Вызывает PostRenderDelegateEx.AddLambda([this](FRDGBuilder&){ PostRenderDelegate.Broadcast(); })
940 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1327395"></a>

## UEngine::UEngine::__anon87f3cb480402

Source/Runtime/Engine/Private/GameEngine.cpp, строка 938 · function

```
UEngine::UEngine::__anon87f3cb480402(FRDGBuilder&)
```

Лямбда AST · строки 938–938

```
938 Захват лямбды — [this]
938 Вызывает PreRenderDelegate.Broadcast()
```

<a id="sym-1327396"></a>

## UEngine::UEngine::__anon87f3cb480502

Source/Runtime/Engine/Private/GameEngine.cpp, строка 939 · function

```
UEngine::UEngine::__anon87f3cb480502(FRDGBuilder&)
```

Лямбда AST · строки 939–939

```
939 Захват лямбды — [this]
939 Вызывает PostRenderDelegate.Broadcast()
```

<a id="sym-1327397"></a>

## FEmbeddedCommunicationExec::FEmbeddedCommunicationExec

Source/Runtime/Engine/Private/GameEngine.cpp, строка 956 · function

```
FEmbeddedCommunicationExec::FEmbeddedCommunicationExec()
```

AST с фрагментами · строки 956–1113

```
957 Инициализирует — : FSelfRegisteringExec()
960 Вызывает FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(TEXT("engine")).AddLambda([](const FEmbeddedCallParamsHelper& Message) { if (Message.Command == TEXT("StartUELive")) { FName Requester = *Message.Parameters.FindRef(TEXT("requester")); bool bTickOnly = Message.Parameters.FindRef(TEXT("tickonly")) == TEXT("true"); FEmbeddedCommunication::KeepAwake(Requester, !bTickOnly); Message.OnCompleteDelegate({}, TEXT("")); } else if (Message.Command == TEXT("StopUELive")) { FName Requester = *Message.Parameters.FindRef(TEXT("requester")); FEmbeddedCommunication::AllowSleep(Requester); Message.OnCompleteDelegate({}, TEXT("")); } else if (Message.Command == TEXT("devicesleep")) { bool bEnabled = Message.Parameters.FindRef(TEXT("enabled")).ToBool(); FPlatformApplicationMisc::ControlScreensaver(bEnabled ? FGenericPlatformApplicationMisc::Enable : FGenericPlatformApplicationMisc::Disable); Message.OnCompleteDelegate({}, TEXT("")); } else if (Message.Command == TEXT("shaderresumebatching")) { FShaderPipelineCache::ResumeBatching(); Message.OnCompleteDelegate({}, TEXT("")); } else if (Message.Command == TEXT("shaderpausebatching")) { FShaderPipelineCache::PauseBatching(); Message.OnCompleteDelegate({}, TEXT("")); } else if (Message.Command == TEXT("getmemorybucket")) { Message.OnCompleteDelegate({ { TEXT("bucket"), LexToString((int)FPlatformMemory::GetMemorySizeBucket()) } }, TEXT("")); } // disable things that are too scary to expose to a shipping external app/webview #if !UE_BUILD_SHIPPING // execute any console commands else if (Message.Command == TEXT("console")) { // executed too early, must fail if (GEngine == nullptr) { // call the completion delegate with all text output TArray<FString> Keys; Message.Parameters.GetKeys(Keys); Message.OnCompleteDelegate({ }, FString::Printf(TEXT("GEngine does not exist yet, unable to execute console command (%s)"), Keys.Num() ? *Keys[0] : TEXT("None"))); return; } // gather all of the output FStringOutputDevice Output; ULocalPlayer* LocalPlayer = GEngine->GetDebugLocalPlayer(); for (auto Pair : Message.Parameters) { if( LocalPlayer ) { LocalPlayer->Exec( LocalPlayer->GetWorld(), *Pair.Key, Output ); } // and fall back to UEngine otherwise. else { GEngine->Exec( GWorld, *Pair.Key, Output ); } } // call the completion delegate with all text output Message.OnCompleteDelegate({ { TEXT("output"), Output } }, TEXT("")); } else if (Message.Command == TEXT("setconfig")) { FString File = Message.Parameters.FindRef(TEXT("file")); FString Section = Message.Parameters.FindRef(TEXT("section")); FString Key = Message.Parameters.FindRef(TEXT("key")); FString Value = Message.Parameters.FindRef(TEXT("value")); bool bSkipSave = Message.Parameters.FindRef(TEXT("skipsave")) == TEXT("true"); FString& ConfigFile = GetConfigFromName(File); GConfig->SetString(*Section, *Key, *Value, ConfigFile); if (!bSkipSave) { GConfig->Flush(false, ConfigFile); } // send back empty reply, nothing to report Message.OnCompleteDelegate({ }, TEXT("")); } #endif else if (Message.Command == TEXT("getconfig")) { FString File = Message.Parameters.FindRef(TEXT("file")); FString Section = Message.Parameters.FindRef(TEXT("section")); FString Key = Message.Parameters.FindRef(TEXT("key")); FString ConfigFile = GetConfigFromName(File); FString Value; if (GConfig->GetString(*Section, *Key, Value, ConfigFile)) { // send back the value Message.OnCompleteDelegate({ {TEXT("value"), Value} }, TEXT("")); } else { Message.OnCompleteDelegate({ }, FString::Printf(TEXT("Config key [%s] : %s in %s was not found"), *Section, *Key, *File)); } } else if (Message.Command == TEXT("cvar")) { FString Name = Message.Parameters.FindRef(TEXT("name")); IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*Name); if (CVar) { // send back the value Message.OnCompleteDelegate({ {TEXT("value"), CVar->GetString()} }, TEXT("")); } else { Message.OnCompleteDelegate({ }, FString::Printf(TEXT("CVar %s not found"), *Name)); } } else if (Message.Command == TEXT("shareurl")) { FString URL = Message.Parameters.FindRef(TEXT("url")); FString Description = Message.Parameters.FindRef(TEXT("description")); FString Subject = Message.Parameters.FindRef(TEXT("title")); FString ParsedX = Message.Parameters.FindRef(TEXT("x")); FString ParsedY = Message.Parameters.FindRef(TEXT("y")); int ConvertedX = 0; int ConvertedY = 0; if ((!ParsedX.IsEmpty() && !ParsedY.IsEmpty())) { LexFromString(ConvertedX, *ParsedX); LexFromString(ConvertedY, *ParsedY); } FPlatformMisc::ShareURL(URL, FText::FromString(Description), ConvertedX, ConvertedY); } else { Message.OnCompleteDelegate({}, TEXT("Unknown command")); } })
```

<a id="sym-1327398"></a>

## FEmbeddedCommunicationExec::FEmbeddedCommunicationExec::__anon87f3cb480602

Source/Runtime/Engine/Private/GameEngine.cpp, строка 961 · function

```
FEmbeddedCommunicationExec::FEmbeddedCommunicationExec::__anon87f3cb480602(const FEmbeddedCallParamsHelper& Message)
```

Лямбда AST с фрагментами · строки 961–1110

```
960 Захват лямбды — []
962 Если (Message.Command == TEXT("StartUELive"))
964   Объявляет — FName Requester = *Message.Parameters.FindRef(TEXT("requester"));
965   Объявляет — bool bTickOnly = Message.Parameters.FindRef(TEXT("tickonly")) == TEXT("true");
967   Вызывает FEmbeddedCommunication::KeepAwake(Requester, !bTickOnly)
968   Вызывает Message.OnCompleteDelegate({}, TEXT(""))
970 Иначе
970   Если (Message.Command == TEXT("StopUELive"))
972     Объявляет — FName Requester = *Message.Parameters.FindRef(TEXT("requester"));
974     Вызывает FEmbeddedCommunication::AllowSleep(Requester)
975     Вызывает Message.OnCompleteDelegate({}, TEXT(""))
977   Иначе
977     Если (Message.Command == TEXT("devicesleep"))
979       Объявляет — bool bEnabled = Message.Parameters.FindRef(TEXT("enabled")).ToBool();
980       Вызывает FPlatformApplicationMisc::ControlScreensaver(bEnabled ? FGenericPlatformApplicationMisc::Enable : FGenericPlatformApplicationMisc::Disable)
981       Вызывает Message.OnCompleteDelegate({}, TEXT(""))
983     Иначе
983       Если (Message.Command == TEXT("shaderresumebatching"))
985         Вызывает FShaderPipelineCache::ResumeBatching()
986         Вызывает Message.OnCompleteDelegate({}, TEXT(""))
988       Иначе
988         Если (Message.Command == TEXT("shaderpausebatching"))
990           Вызывает FShaderPipelineCache::PauseBatching()
991           Вызывает Message.OnCompleteDelegate({}, TEXT(""))
993         Иначе
993           Если (Message.Command == TEXT("getmemorybucket"))
995             Вызывает Message.OnCompleteDelegate({ { TEXT("bucket"), LexToString((int)FPlatformMemory::GetMemorySizeBucket()) } }, TEXT(""))
999 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1001   Объявляет — else if (Message.Command == TEXT("console"))
1004   Если (GEngine == nullptr)
1007     Объявляет — TArray<FString> Keys;
1008     Вызывает Message.Parameters.GetKeys(Keys)
1009     Вызывает Message.OnCompleteDelegate({ }, FString::Printf(TEXT("GEngine does not exist yet, unable to execute console command (%s)"), Keys.Num() ? *Keys[0] : TEXT("None")))
1010     Завершает вызов без значения
1014   Объявляет — FStringOutputDevice Output;
1015   Объявляет — ULocalPlayer* LocalPlayer = GEngine->GetDebugLocalPlayer();
1017   Перебор — for (auto Pair : Message.Parameters)
1019     Если ( LocalPlayer )
1021       Вызывает LocalPlayer->Exec( LocalPlayer->GetWorld(), *Pair.Key, Output )
1024     Иначе
1026       Вызывает GEngine->Exec( GWorld, *Pair.Key, Output )
1031   Вызывает Message.OnCompleteDelegate({ { TEXT("output"), Output } }, TEXT(""))
1033   Объявляет — else if (Message.Command == TEXT("setconfig"))
1035   Объявляет — FString File = Message.Parameters.FindRef(TEXT("file"));
1036   Объявляет — FString Section = Message.Parameters.FindRef(TEXT("section"));
1037   Объявляет — FString Key = Message.Parameters.FindRef(TEXT("key"));
1038   Объявляет — FString Value = Message.Parameters.FindRef(TEXT("value"));
1039   Объявляет — bool bSkipSave = Message.Parameters.FindRef(TEXT("skipsave")) == TEXT("true");
1041   Объявляет — FString& ConfigFile = GetConfigFromName(File);
1043   Вызывает GConfig->SetString(*Section, *Key, *Value, ConfigFile)
1044   Если (!bSkipSave)
1046     Вызывает GConfig->Flush(false, ConfigFile)
1050   Вызывает Message.OnCompleteDelegate({ }, TEXT(""))
1053 Объявляет — else if (Message.Command == TEXT("getconfig"))
1055 Объявляет — FString File = Message.Parameters.FindRef(TEXT("file"));
1056 Объявляет — FString Section = Message.Parameters.FindRef(TEXT("section"));
1057 Объявляет — FString Key = Message.Parameters.FindRef(TEXT("key"));
1059 Объявляет — FString ConfigFile = GetConfigFromName(File);
1061 Объявляет — FString Value;
1062 Если (GConfig->GetString(*Section, *Key, Value, ConfigFile))
1065   Вызывает Message.OnCompleteDelegate({ {TEXT("value"), Value} }, TEXT(""))
1067 Иначе
1069   Вызывает Message.OnCompleteDelegate({ }, FString::Printf(TEXT("Config key [%s] : %s in %s was not found"), *Section, *Key, *File))
1072 Объявляет — else if (Message.Command == TEXT("cvar"))
1074 Объявляет — FString Name = Message.Parameters.FindRef(TEXT("name"));
1075 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*Name);
1076 Если (CVar)
1079   Вызывает Message.OnCompleteDelegate({ {TEXT("value"), CVar->GetString()} }, TEXT(""))
1081 Иначе
1083   Вызывает Message.OnCompleteDelegate({ }, FString::Printf(TEXT("CVar %s not found"), *Name))
1086 Объявляет — else if (Message.Command == TEXT("shareurl"))
1088 Объявляет — FString URL = Message.Parameters.FindRef(TEXT("url"));
1089 Объявляет — FString Description = Message.Parameters.FindRef(TEXT("description"));
1090 Объявляет — FString Subject = Message.Parameters.FindRef(TEXT("title"));
1092 Объявляет — FString ParsedX = Message.Parameters.FindRef(TEXT("x"));
1093 Объявляет — FString ParsedY = Message.Parameters.FindRef(TEXT("y"));
1095 Объявляет — int ConvertedX = 0;
1096 Объявляет — int ConvertedY = 0;
1097 Если ((!ParsedX.IsEmpty() && !ParsedY.IsEmpty()))
1100   Вызывает LexFromString(ConvertedX, *ParsedX)
1101   Вызывает LexFromString(ConvertedY, *ParsedY)
1104 Вызывает FPlatformMisc::ShareURL(URL, FText::FromString(Description), ConvertedX, ConvertedY)
1106 Операция — else { Message.OnCompleteDelegate({}, TEXT("Unknown command")); }
```

<a id="sym-1327399"></a>

## FEmbeddedCommunicationExec::GetConfigFromName

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1115 · function

```
FString & FEmbeddedCommunicationExec::GetConfigFromName(const FString & Name)
```

Границы Ctags · строки 1115–1138

```
1117 Если (Name == TEXT("Game"))
1119   Возвращает GGameIni
1121 Иначе
1121   Если (Name == TEXT("Input"))
1123     Возвращает GInputIni
1125   Иначе
1125     Если (Name == TEXT("GameUserSettings"))
1127       Возвращает GGameUserSettingsIni
1129     Иначе
1129       Если (Name == TEXT("Scalability"))
1131         Возвращает GScalabilityIni
1133       Иначе
1133         Если (Name == TEXT("Hardware"))
1135           Возвращает GHardwareIni
1137 Возвращает GEngineIni
```

<a id="sym-1327400"></a>

## FEmbeddedCommunicationExec::Exec

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1141 · function

```
bool FEmbeddedCommunicationExec::Exec(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1141–1216

```
1143 Если (FParse::Command(&Cmd, TEXT("exitembedded")))
1145   Объявляет — FEmbeddedCallParamsHelper Helper;
1146   Записывает в Helper.Command значение TEXT("exitembedded")
1147   Если (FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(TEXT("native")).IsBound())
1149     Вызывает FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(TEXT("native")).Broadcast(Helper)
1151   Возвращает true
1153 Иначе
1153   Если (FParse::Command(&Cmd, TEXT("DumpEmbedded")))
1155     Вызывает UE_LOGF(LogEngine, Display, "Embedded state: %ls", *FEmbeddedCommunication::GetDebugInfo())
1156     Возвращает true
1158   Иначе
1158     Если (FParse::Command(&Cmd, TEXT("webcall")))
1160       Объявляет — int CommandIndex = FCString::Atoi(Cmd);
1161       Объявляет — FString Key = FString::Printf(TEXT("Calls[%d]"), CommandIndex);
1162       Объявляет — FString Command;
1163       Если (GConfig->GetString(TEXT("WebCalls"), *Key, Command, GEngineIni))
1165         Объявляет — const TSharedRef< TJsonReader<> >& Reader = TJsonReaderFactory<>::Create(Command.Replace(TEXT("'"), TEXT("\"")));
1166         Объявляет — TSharedPtr<FJsonObject> CommandObject;
1167         Если (FJsonSerializer::Deserialize(Reader, CommandObject))
1169           Объявляет — FEmbeddedCallParamsHelper Helper;
1170           Объявляет — FString SubsystemString;
1171           Вызывает CommandObject->TryGetStringField(TEXT("Subsystem"), SubsystemString)
1172           Вызывает CommandObject->TryGetStringField(TEXT("Command"), Helper.Command)
1174           Объявляет — const TSharedPtr<FJsonObject>* Args = nullptr;
1175           Если (CommandObject->TryGetObjectField(TEXT("Args"), Args))
1177             Перебор — for (auto It : (*Args)->Values)
1179               Объявляет — FString ValueString;
1180               Если (!It.Value->TryGetString(ValueString))
1183                 Объявляет — const TArray< TSharedPtr<FJsonValue> >* ValueArray = nullptr;
1184                 Если (It.Value->TryGetArray(ValueArray))
1186                   Объявляет — TSharedRef< TJsonWriter<> > Writer = TJsonWriterFactory<>::Create(&ValueString);
1187                   Вызывает FJsonSerializer::Serialize(*ValueArray, Writer)
1189                 Иначе
1191                   Объявляет — const TSharedPtr<FJsonObject>* ValueObject = nullptr;
1192                   Если (It.Value->TryGetObject(ValueObject))
1194                     Объявляет — TSharedRef< TJsonWriter<> > Writer = TJsonWriterFactory<>::Create(&ValueString);
1195                     Вызывает FJsonSerializer::Serialize(ValueObject->ToSharedRef(), Writer)
1201               Вызывает Helper.Parameters.Add(FString(It.Key), ValueString)
1205           Записывает в Helper.OnCompleteDelegate значение [](const FEmbeddedCommunicationMap& InReturnValues, FString InError) {}
1206           Объявляет — FName Subsystem(*SubsystemString);
1207           Если (FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(Subsystem).IsBound())
1209             Вызывает FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(Subsystem).Broadcast(Helper)
1213       Возвращает true
1215 Возвращает false
```

<a id="sym-1327401"></a>

## FEmbeddedCommunicationExec::Exec::__anon87f3cb480702

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1205 · function

```
FEmbeddedCommunicationExec::Exec::__anon87f3cb480702(const FEmbeddedCommunicationMap& InReturnValues, FString InError)
```

Лямбда AST · строки 1205–1205

```
1205 Захват лямбды — []
1205 Пустое тело функции.
```

<a id="sym-1327402"></a>

## UGameEngine::Init

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1221 · function

```
void UGameEngine::Init(IEngineLoop * InEngineLoop)
```

AST · строки 1221–1331

```
1223 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameEngine::Init)
1224 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UGameEngine Init"), STAT_GameEngineStartup, STATGROUP_LoadTime)
1226 Если (!GIsEditor)
1228   Записывает в CmdExec значение MakePimpl<FEngineConsoleCommandExecutor>(this)
1232 Вызывает UEngine::Init(InEngineLoop)
1234 Ветка препроцессора — #if USE_NETWORK_PROFILER
1235   Объявляет — FString NetworkProfilerTag;
1236   Если ( FParse::Value(FCommandLine::Get(), TEXT("NETWORKPROFILER="), NetworkProfilerTag ) )
1238     Вызывает GNetworkProfiler.EnableTracking(true)
1244 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitGameUserSettings)
1247 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
1249 Вызывает GetGameUserSettings()->LoadSettings()
1250 Вызывает GetGameUserSettings()->ApplyNonResolutionSettings()
1255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitGameInstance)
1256 Объявляет — FSoftClassPath GameInstanceClassName = GetDefault<UGameMapsSettings>()->GameInstanceClass;
1257 Объявляет — UClass* GameInstanceClass = (GameInstanceClassName.IsValid() ? LoadObject<UClass>(NULL, *GameInstanceClassName.ToString()) : UGameInstance::StaticClass());
1259 Если (GameInstanceClass == nullptr)
1261   Вызывает UE_LOGF(LogEngine, Error, "Unable to load GameInstance Class '%ls'. Falling back to generic UGameInstance.", *GameInstanceClassName.ToString())
1262   Записывает в GameInstanceClass значение UGameInstance::StaticClass()
1265 Записывает в GameInstance значение NewObject<UGameInstance>(this, GameInstanceClass)
1267 Вызывает GameInstance->InitializeStandalone()
1273 Объявляет — IMovieSceneCaptureInterface* MovieSceneCaptureImpl = nullptr;
1274 Ветка препроцессора — #if WITH_EDITOR
1275   Если (!IsRunningDedicatedServer() && !IsRunningCommandlet())
1277     Записывает в MovieSceneCaptureImpl значение IMovieSceneCaptureModule::Get().InitializeFromCommandLine()
1278     Если (MovieSceneCaptureImpl)
1280       Записывает в StartupMovieCaptureHandle значение MovieSceneCaptureImpl->GetHandle()
1286 Объявляет — UGameViewportClient* ViewportClient = NULL;
1287 Если (GIsClient)
1289   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitGameViewPortClient)
1290   Записывает в ViewportClient значение NewObject<UGameViewportClient>(this, GameViewportClientClass)
1291   Вызывает ViewportClient->Init(*GameInstance->GetWorldContext(), GameInstance)
1292   Записывает в GameViewport значение ViewportClient
1293   Записывает в GameInstance->GetWorldContext()->GameViewport значение ViewportClient
1296 Записывает в LastTimeLogsFlushed значение FPlatformTime::Seconds()
1299 Если (ViewportClient)
1301   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AttachGameViewport)
1303   Объявляет — bool bWindowAlreadyExists = GameViewportWindow.IsValid();
1304   Если (!bWindowAlreadyExists)
1306     Вызывает UE_LOGF(LogEngine, Log, "GameWindow did not exist.  Was created")
1307     Записывает в GameViewportWindow значение CreateGameWindow()
1310   Вызывает CreateGameViewport( ViewportClient )
1312   Если ( !bWindowAlreadyExists )
1314     Вызывает SwitchGameWindowToUseGameViewport()
1317   Объявляет — FString Error;
1318   Если (ViewportClient->SetupInitialLocalPlayer(Error) == NULL)
1320     Вызывает UE_LOGF(LogEngine, Fatal,"%ls",*Error)
1323   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastOnViewPortCreated)
1324   Вызывает UGameViewportClient::OnViewportCreated().Broadcast()
1327 Вызывает UE_LOGF(LogInit, Display, "Game Engine Initialized." )
1330 Записывает в bIsInitialized значение true
```

<a id="sym-1327403"></a>

## UGameEngine::Start

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1333 · function

```
void UGameEngine::Start()
```

AST · строки 1333–1339

```
1335 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameEngine::Start)
1336 Вызывает UE_LOGF(LogInit, Display, "Starting Game.")
1338 Вызывает GameInstance->StartGameInstance()
```

<a id="sym-1327404"></a>

## UGameEngine::PreExit

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1341 · function

```
void UGameEngine::PreExit()
```

AST · строки 1341–1397

```
1343 Вызывает UE_LOGF(LogInit, Display, "PreExit Game.")
1345 Вызывает GetGameUserSettings()->SaveSettings()
1348 Вызывает NETWORK_PROFILER(GNetworkProfiler.EnableTracking(false))
1350 Вызывает CancelAllPending()
1353 Цикл — for (int32 WorldIndex = 0; WorldIndex < WorldList.Num(); ++WorldIndex)
1355   Объявляет — UWorld* const World = WorldList[WorldIndex].World();
1356   Если ( World != NULL )
1358     Вызывает World->BeginTearingDown()
1361     Вызывает CancelPending(World)
1364     Вызывает ShutdownWorldNetDriver(World)
1367     Записывает в World->bIsLevelStreamingFrozen значение false
1368     Вызывает World->SetShouldForceUnloadStreamingLevels(true)
1371     Вызывает World->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
1373     Вызывает World->EndPlay(EEndPlayReason::Quit)
1375     Если (World->GetGameInstance() != nullptr)
1377       Вызывает World->GetGameInstance()->Shutdown()
1380     Вызывает World->CleanupWorld()
1382   Иначе
1387     Вызывает CancelPending(WorldList[WorldIndex])
1389     Если (WorldList[WorldIndex].OwningGameInstance != nullptr)
1391       Вызывает WorldList[WorldIndex].OwningGameInstance->Shutdown()
1396 Вызывает Super::PreExit()
```

<a id="sym-1327405"></a>

## UGameEngine::FinishDestroy

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1399 · function

```
void UGameEngine::FinishDestroy()
```

AST · строки 1399–1410

```
1401 Если ( !HasAnyFlags(RF_ClassDefaultObject) )
1404   Вызывает UE_LOGF(LogExit, Log, "Game engine shut down" )
1407 Вызывает Super::FinishDestroy()
1409 Вызывает CmdExec.Reset()
```

<a id="sym-1327406"></a>

## UGameEngine::NetworkRemapPath

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1412 · function

```
bool UGameEngine::NetworkRemapPath(UNetConnection * Connection,FString & Str,bool bReading)
```

AST · строки 1412–1511

```
1414 Если (Connection == nullptr)
1416   Возвращает false
1419 Объявляет — UWorld* const World = Connection->GetWorld();
1421 Если (World == nullptr)
1423   Возвращает false
1426 Если (!bReading)
1428   Возвращает false
1434 Если (UNetDriver* Driver = Connection->GetDriver())
1436   Если (Driver->GetDuplicateLevelID() != INDEX_NONE)
1438     Объявляет — const FName PrefixedName = *UWorld::ConvertToPIEPackageName(Str, Driver->GetDuplicateLevelID());
1440     Перебор — for (const FLevelCollection& Collection : World->GetLevelCollections())
1442       Если (Collection.GetNetDriver() == Driver || Collection.GetDemoNetDriver() == Driver)
1444         Перебор — for (const ULevel* Level : Collection.GetLevels())
1446           Объявляет — const UPackage* const CachedOutermost = Level ? Level->GetOutermost() : nullptr;
1447           Если (CachedOutermost && CachedOutermost->GetFName() == PrefixedName)
1449             Записывает в Str значение PrefixedName.ToString()
1450             Возвращает true
1459 Если (Connection->IsInternalAck() && World->RemapCompiledScriptActor(Str))
1461   Возвращает true
1466 Объявляет — FWorldContext& Context = GetWorldContextFromWorldChecked(World);
1467 Если (Context.PIEInstance == INDEX_NONE)
1469   Если (WorldList.Num() > 1)
1472     Объявляет — const FString Stripped = UWorld::RemovePIEPrefix(Str);
1473     Если (!Stripped.Equals(Str, ESearchCase::CaseSensitive))
1475       Записывает в Str значение Stripped
1476       Возвращает true
1479   Возвращает false
1484 Объявляет — FString PackageNameOnly = Str;
1485 Вызывает FPackageName::TryConvertFilenameToLongPackageName(PackageNameOnly, PackageNameOnly)
1487 Объявляет — const FString PrefixedFullName = UWorld::ConvertToPIEPackageName(Str, Context.PIEInstance);
1488 Объявляет — const FString PrefixedPackageName = UWorld::ConvertToPIEPackageName(PackageNameOnly, Context.PIEInstance);
1489 Объявляет — const FString WorldPackageName = World->GetOutermost()->GetName();
1491 Если (WorldPackageName == PrefixedPackageName)
1493   Записывает в Str значение PrefixedFullName
1494   Возвращает true
1497 Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
1499   Если (StreamingLevel != nullptr)
1501     Объявляет — const FString StreamingLevelName = StreamingLevel->GetWorldAsset().GetLongPackageName();
1502     Если (StreamingLevelName == PrefixedPackageName)
1504       Записывает в Str значение PrefixedFullName
1505       Возвращает true
1510 Возвращает false
```

<a id="sym-1327407"></a>

## UGameEngine::ShouldDoAsyncEndOfFrameTasks

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1513 · function

```
bool UGameEngine::ShouldDoAsyncEndOfFrameTasks() const
```

AST · строки 1513–1516

```
1515 Возвращает FApp::ShouldUseThreadingForPerformance() && ENamedThreads::GetRenderThread() != ENamedThreads::GameThread && !!GDoAsyncEndOfFrameTasks
```

<a id="sym-1327408"></a>

## UGameEngine::Exec

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1523 · function

```
bool UGameEngine::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 1523–1676

```
1525 Если ( FParse::Command( &Cmd,TEXT("REATTACHCOMPONENTS")) || FParse::Command( &Cmd,TEXT("REREGISTERCOMPONENTS")))
1527   Вызывает UE_LOGF(LogConsoleResponse, Warning, "Deprectated command! Please use 'Reattach.Components' instead.")
1528   Возвращает true
1530 Иначе
1530   Если ( FParse::Command( &Cmd,TEXT("EXIT")) || FParse::Command(&Cmd,TEXT("QUIT")))
1532     Объявляет — FString CmdName = FParse::Token(Cmd, 0);
1533     Объявляет — bool Background = false;
1534     Объявляет — bool Forced = false;
1536     Если (!CmdName.IsEmpty())
1538       Если (!FCString::Stricmp(*CmdName, TEXT("background")))
1540         Записывает в Background значение true
1543       Ветка препроцессора — #if !UE_BUILD_SHIPPING
1545         Если (!FCString::Stricmp(*CmdName, TEXT("force")))
1547           Записывает в Forced значение true
1552     Если ( Background && FPlatformProperties::SupportsMinimize() )
1554       Возвращает HandleMinimizeCommand( Cmd, Ar )
1556     Иначе
1556       Если ( FPlatformProperties::SupportsQuit() || Forced )
1558         Возвращает HandleExitCommand( Cmd, Ar )
1560       Иначе
1563         Возвращает true
1566   Иначе
1566     Если ( FParse::Command( &Cmd, TEXT("GETMAXTICKRATE") ) )
1568       Возвращает HandleGetMaxTickRateCommand( Cmd, Ar )
1570     Иначе
1570       Если ( FParse::Command( &Cmd, TEXT("CANCEL") ) )
1572         Возвращает HandleCancelCommand( Cmd, Ar, InWorld )
1574       Иначе
1574         Если ( FParse::Command( &Cmd, TEXT("TOGGLECVAR") ) )
1576           Объявляет — FString CVarName;
1577           Вызывает FParse::Token(Cmd, CVarName, false)
1579           Объявляет — bool bEnoughParamsSupplied = false;
1580           Объявляет — IConsoleVariable * CVar = nullptr;
1582           Если (CVarName.Len() > 0)
1584             Записывает в CVar значение IConsoleManager::Get().FindConsoleVariable(*CVarName)
1587           Если (CVar)
1590             Объявляет — FString StringVal1, StringVal2;
1592             Если (FParse::Token(Cmd, StringVal1, false))
1594               Если (FParse::Token(Cmd, StringVal2, false))
1596                 Записывает в bEnoughParamsSupplied значение true
1597                 Объявляет — FString CurrentValue = CVar->GetString();
1599                 Объявляет — FString Command(FString::Printf(TEXT("%s %s"), *CVarName, (CurrentValue == StringVal1) ? *StringVal2 : *StringVal1));
1600                 Вызывает GEngine->Exec(InWorld, *Command)
1604           Иначе
1606             Вызывает Ar.Log(*FString::Printf(TEXT("TOGGLECVAR: cvar '%s' was not found"), *CVarName))
1607             Записывает в bEnoughParamsSupplied значение true
1610           Если (!bEnoughParamsSupplied)
1612             Вызывает Ar.Log(TEXT("Usage: TOGGLECVAR CVarName Value1 Value2"))
1615           Возвращает true
1617 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1618   Объявляет — else if( FParse::Command( &Cmd, TEXT("ApplyUserSettings") ) )
1620   Возвращает HandleApplyUserSettingsCommand( Cmd, Ar )
1623 Ветка препроцессора — #if WITH_EDITOR
1624   Объявляет — else if( FParse::Command(&Cmd,TEXT("STARTMOVIECAPTURE")) && GIsEditor )
1626   Объявляет — IMovieSceneCaptureInterface* CaptureInterface = IMovieSceneCaptureModule::Get().GetFirstActiveMovieSceneCapture();
1627   Если (CaptureInterface)
1629     Вызывает CaptureInterface->StartCapturing()
1630     Возвращает true
1632   Иначе
1632     Если (SceneViewport.IsValid())
1634       Если (IMovieSceneCaptureModule::Get().CreateMovieSceneCapture(SceneViewport))
1636         Возвращает true
1639   Возвращает false
1642 Объявляет — else if( InWorld && InWorld->Exec( InWorld, Cmd, Ar ) )
1644 Возвращает true
1646 Объявляет — else if( InWorld && InWorld->GetAuthGameMode() && InWorld->GetAuthGameMode()->ProcessConsoleExec(Cmd,Ar,NULL) )
1648 Возвращает true
1650 Фрагмент с неоднозначным синтаксисом — else {
1652 Ветка препроцессора — #if UE_BUILD_SHIPPING
1654   Если ((FParse::Command( &Cmd, TEXT("SET")) || FParse::Command( &Cmd, TEXT("SETNOPEC"))))
1656     Объявляет — FWorldContext &Context = GetWorldContextFromWorldChecked(InWorld);
1657     Если ( Context.PendingNetGame != NULL || InWorld->GetNetMode() != NM_Standalone)
1659       Возвращает true
1662     Записывает в GDisallowNetworkTravel значение true
1665 Если (UEngine::Exec(InWorld, Cmd, Ar))
1667   Возвращает true
1669 Иначе
1669   Если (UPlatformInterfaceBase::StaticExec(Cmd, Ar))
1671     Возвращает true
1674 Возвращает false
```

<a id="sym-1327409"></a>

## UGameEngine::HandleExitCommand

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1679 · function

```
bool UGameEngine::HandleExitCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1679–1687

```
1681 Вызывает Ar.Log( TEXT("Closing by request") )
1683 Вызывает FGameDelegates::Get().GetExitCommandDelegate().Broadcast()
1685 Вызывает FPlatformMisc::RequestExit(false, TEXT("UGameEngine::HandleExitCommand"))
1686 Возвращает true
```

<a id="sym-1327410"></a>

## UGameEngine::HandleMinimizeCommand

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1689 · function

```
bool UGameEngine::HandleMinimizeCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1689–1695

```
1691 Вызывает Ar.Log( TEXT("Minimize by request") )
1692 Вызывает FPlatformApplicationMisc::RequestMinimize()
1694 Возвращает true
```

<a id="sym-1327411"></a>

## UGameEngine::HandleGetMaxTickRateCommand

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1697 · function

```
bool UGameEngine::HandleGetMaxTickRateCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1697–1701

```
1699 Вызывает Ar.Logf( TEXT("%f"), GetMaxTickRate(0,false) )
1700 Возвращает true
```

<a id="sym-1327412"></a>

## UGameEngine::HandleCancelCommand

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1703 · function

```
bool UGameEngine::HandleCancelCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 1703–1707

```
1705 Вызывает CancelPending(GetWorldContextFromWorldChecked(InWorld))
1706 Возвращает true
```

<a id="sym-1327413"></a>

## UGameEngine::HandleApplyUserSettingsCommand

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1710 · function

```
bool UGameEngine::HandleApplyUserSettingsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1710–1714

```
1712 Вызывает GetGameUserSettings()->ApplySettings(false)
1713 Возвращает true
```

<a id="sym-1327414"></a>

## UGameEngine::GetMaxTickRate

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1719 · function

```
float UGameEngine::GetMaxTickRate(float DeltaTime,bool bAllowFrameRateSmoothing) const
```

AST · строки 1719–1765

```
1721 Объявляет — float MaxTickRate = 0.f;
1723 Если (FPlatformProperties::SupportsWindowedMode() || IsRunningDedicatedServer())
1727   Объявляет — UWorld* World = NULL;
1729   Цикл — for (int32 WorldIndex = 0; WorldIndex < WorldList.Num(); ++WorldIndex)
1731     Если (WorldList[WorldIndex].WorldType == EWorldType::Game)
1733       Записывает в World значение WorldList[WorldIndex].World()
1734       Выходит из ближайшего цикла или switch — break;
1738   Если ( World )
1740     Объявляет — UNetDriver* NetDriver = World->GetNetDriver();
1742     Если ( NetDriver && (NetDriver->GetNetMode() == NM_DedicatedServer || (NetDriver->GetNetMode() == NM_ListenServer && NetDriver->bClampListenServerTickRate)))
1745       Записывает в MaxTickRate значение FMath::Clamp( NetDriver->GetNetServerMaxTickRate(), 1, 1000 )
1758 Объявляет — float SuperTickRate = Super::GetMaxTickRate(DeltaTime, bAllowFrameRateSmoothing);
1759 Если (SuperTickRate != 0.0)
1761   Записывает в MaxTickRate значение SuperTickRate
1764 Возвращает MaxTickRate
```

<a id="sym-1327415"></a>

## UGameEngine::Tick

Source/Runtime/Engine/Private/GameEngine.cpp, строка 1768 · function

```
void UGameEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

AST · строки 1768–2117

```
1770 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EngineTickMisc)
1771 Вызывает SCOPE_TIME_GUARD(TEXT("UGameEngine::Tick"))
1772 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameEngineTick)
1773 Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackFrameBegin())
1779 Если ( DeltaSeconds < 0.0f )
1781   Ветка препроцессора — #if (UE_BUILD_SHIPPING && WITH_EDITOR)
1784     Вызывает UE_LOGF(LogEngine, Fatal,"Negative delta time!")
1785     Ветка препроцессора — #else
1787       Вызывает UE_LOGF(LogEngine, Fatal,"Negative delta time! Please see https://udn.epicgames.com/lists/showpost.php?list=ue3bugs&id=4364")
1791 Если ((GSlowFrameLoggingThreshold > 0.0f) && (DeltaSeconds > GSlowFrameLoggingThreshold))
1793   Вызывает UE_LOGF(LogEngine, Log, "Slow GT frame detected (GT frame %llu, delta time %f s)", GFrameCounter - 1, DeltaSeconds)
1796 Если (IsRunningDedicatedServer())
1798   Объявляет — double CurrentTime = FPlatformTime::Seconds();
1799   Если (CurrentTime - LastTimeLogsFlushed > static_cast<double>(ServerFlushLogInterval))
1801     Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(LogFlush)
1802     Вызывает GLog->Flush()
1804     Записывает в LastTimeLogsFlushed значение FPlatformTime::Seconds()
1807 Иначе
1807   Если (!IsRunningCommandlet() && FApp::CanEverRender())
1810     Вызывает CleanupGameViewport()
1814 Если (GIsClient && (GameViewport == nullptr) && FApp::CanEverRender())
1816   Вызывает UE_LOGF(LogEngine, Log, "All Windows Closed" )
1817   Вызывает FPlatformMisc::RequestExit(false, TEXT("UGameEngine::Tick.ViewportClosed"))
1818   Завершает вызов без значения
1821 Ветка препроцессора — #if !UE_SERVER
1823   Объявляет — static const FName MediaModuleName("Media");
1824   Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>(MediaModuleName);
1825   Если (MediaModule != nullptr)
1828     Объявляет — bool bWorldWillTickMediaFramework = false;
1829     Если (!bIdleMode)
1831       Цикл — for (int32 i = 0; i < WorldList.Num(); ++i)
1833         Объявляет — FWorldContext& Context = WorldList[i];
1834         Если (Context.World() != nullptr && Context.World()->ShouldTick() && Context.World()->IsMovieSceneSequenceTickHandlerBound())
1836           Записывает в bWorldWillTickMediaFramework значение true
1837           Выходит из ближайшего цикла или switch — break;
1841     Если (!bWorldWillTickMediaFramework)
1845       Вызывает MediaModule->TickPreEngine()
1850 Если (!GUseUnifiedTimeBudgetForStreaming)
1853   Вызывает SCOPE_TIME_GUARD(TEXT("UGameEngine::Tick - StaticTick"))
1854   Вызывает StaticTick(DeltaSeconds, !!GAsyncLoadingUseFullTimeLimit, GAsyncLoadingTimeLimit / 1000.f)
1858 Вызывает SCOPE_TIME_GUARD(TEXT("UGameEngine::Tick - Analytics"))
1859 Вызывает FEngineAnalytics::Tick(DeltaSeconds)
1862 Вызывает GConfig->Tick(DeltaSeconds)
1868 Объявляет — bool bIsAnyNonPreviewWorldUnpaused = false;
1870 Объявляет — FName OriginalGWorldContext = NAME_None;
1871 Цикл — for (int32 i=0; i < WorldList.Num(); ++i)
1873   Если (WorldList[i].World() == GWorld)
1875     Записывает в OriginalGWorldContext значение WorldList[i].ContextHandle
1876     Выходит из ближайшего цикла или switch — break;
1880 Цикл — for (int32 WorldIdx = 0; WorldIdx < WorldList.Num(); ++WorldIdx)
1882   Объявляет — FWorldContext &Context = WorldList[WorldIdx];
1883   Если (Context.World() == NULL || !Context.World()->ShouldTick())
1885     Переходит к следующей итерации — continue;
1888   Записывает в GWorld значение Context.World()
1892   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UGameEngine_Tick_TickWorldTravel)
1893   Вызывает TickWorldTravel(Context, DeltaSeconds)
1896   Если (!bIdleMode)
1898     Вызывает SCOPE_TIME_GUARD(TEXT("UGameEngine::Tick - WorldTick"))
1901     Вызывает Context.World()->Tick( LEVELTICK_All, DeltaSeconds )
1904   Если (!IsRunningDedicatedServer() && !IsRunningCommandlet())
1906     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UGameEngine_Tick_CheckCaptures)
1909     Если (USkyLightComponent::HasSkyCapturesToUpdate() || UReflectionCaptureComponent::HasReflectionCapturesToUpdate())
1913       Если (Context.World()->AreAlwaysLoadedLevelsLoaded())
1915         Объявляет — const bool bInsideTick = true;
1918         Вызывает USkyLightComponent::UpdateSkyCaptureContents(Context.World())
1919         Вызывает UReflectionCaptureComponent::UpdateReflectionCaptureContents(Context.World(), nullptr, false, false, bInsideTick)
1927   Если ( Context.World()->bWorldWasLoadedThisTick )
1929     Записывает в Context.World()->bWorldWasLoadedThisTick значение false
1931     Объявляет — const TCHAR* InitialExec = Context.LastURL.GetOption(TEXT("causeevent="),NULL);
1932     Объявляет — ULocalPlayer* GamePlayer = Context.OwningGameInstance ? Context.OwningGameInstance->GetFirstGamePlayer() : NULL;
1933     Если ( InitialExec && GamePlayer )
1935       Вызывает UE_LOGF(LogEngine, Log, "Issuing initial cause event passed from URL: %ls", InitialExec)
1936       Вызывает GamePlayer->Exec( GamePlayer->GetWorld(), *(FString("CAUSEEVENT ") + InitialExec), *GLog )
1939     Записывает в Context.World()->bTriggerPostLoadMap значение true
1942   Вызывает UpdateTransitionType(Context.World())
1945   Если (Context.World()->bRequestedBlockOnAsyncLoading)
1947     Вызывает BlockTillLevelStreamingCompleted(Context.World())
1948     Записывает в Context.World()->bRequestedBlockOnAsyncLoading значение false
1952   Если ( GIsServer == true && !GUseUnifiedTimeBudgetForStreaming)
1954     Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateLevelStreaming)
1955     Вызывает Context.World()->UpdateLevelStreaming()
1959   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UGameEngine_Tick_ConditionalCommitMapChange)
1960   Вызывает ConditionalCommitMapChange(Context)
1962   Если (Context.WorldType != EWorldType::EditorPreview && !Context.World()->IsPaused())
1964     Записывает в bIsAnyNonPreviewWorldUnpaused значение true
1972 Вызывает SCOPE_TIME_GUARD(TEXT("UGameEngine::Tick - TickObjects"))
1973 Вызывает FTickableGameObject::TickObjects(nullptr, LEVELTICK_All, false, DeltaSeconds)
1977 Если (OriginalGWorldContext != NAME_None)
1979   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UGameEngine_Tick_GetWorldContextFromHandleChecked)
1980   Записывает в GWorld значение GetWorldContextFromHandleChecked(OriginalGWorldContext).World()
1983 Ветка препроцессора — #if !UE_SERVER
1984   Если (MediaModule != nullptr)
1986     Вызывает MediaModule->TickPostEngine()
1990 Перебор — for (FWorldContext& Context : WorldList)
1992   Если (Context.World())
1994     Вызывает Context.World()->StartAsyncSendAllEndOfFrameUpdates()
1999 Если ( GameViewport != NULL && !bIdleMode )
2001   Вызывает SCOPE_TIME_GUARD(TEXT("UGameEngine::Tick - TickViewport"))
2002   Вызывает SCOPE_CYCLE_COUNTER(STAT_GameViewportTick)
2003   Вызывает GameViewport->Tick(DeltaSeconds)
2006 Вызывает FMoviePlayerProxy::BlockingForceFinished()
2007 Если (FPlatformProperties::SupportsWindowedMode())
2010   Объявляет — static bool bFirstTime = true;
2011   Если ( bFirstTime )
2013     Записывает в bFirstTime значение false
2014     Вызывает FPlatformSplash::Hide()
2015     Если ( GameViewportWindow.IsValid() )
2018       Если (!FSlateApplication::Get().IsRenderingOffScreen())
2020         Вызывает GameViewportWindow.Pin()->ShowWindow()
2022       Вызывает FSlateApplication::Get().RegisterGameViewport( GameViewportWidget.ToSharedRef() )
2027 Объявляет — const bool bRenderingSuspended = IsRenderingSuspended();
2028 Объявляет — const bool bIsRenderingScene = !bIdleMode && !IsRunningDedicatedServer() && !IsRunningCommandlet() && FEmbeddedCommunication::IsAwakeForRendering();
2030 Если (bIsRenderingScene && !bRenderingSuspended)
2032   Вызывает SCOPE_CYCLE_COUNTER(STAT_RedrawViewports)
2033   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ViewportMisc)
2034   Вызывает RedrawViewports()
2037 Перебор — for (FWorldContext& Context : WorldList)
2039   Если (Context.World())
2041     Вызывает Context.World()->FinishAsyncSendAllEndOfFrameUpdates()
2045 Если (GUseUnifiedTimeBudgetForStreaming)
2047   Вызывает HandleUnifiedStreaming(DeltaSeconds)
2050 Если (bIsRenderingScene)
2052   Если (!bRenderingSuspended)
2057     Если (GMinimizedSyncDrawToGPU && AreAllWindowsHidden())
2059       Вызывает ENQUEUE_RENDER_COMMAND(SubmitAndBlockUntilGPUIdle_MinimizedRealtime)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.SubmitAndBlockUntilGPUIdle(); })
2064     Иначе
2067       Вызывает GetRendererModule().PostRenderAllViewports()
2071   Если (!GUseUnifiedTimeBudgetForStreaming && !GIsServer && WorldList.Num() > 0)
2073     Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateLevelStreaming)
2074     Перебор — for (FWorldContext& Context : WorldList)
2076       Если (Context.World())
2078         Вызывает Context.World()->UpdateLevelStreaming()
2084 Если ( GIsClient )
2087   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UGameEngine_Tick_IStreamingManager)
2088   Вызывает IStreamingManager::Get().Tick( DeltaSeconds )
2092 Объявляет — FAudioDeviceManager* GameAudioDeviceManager = GEngine->GetAudioDeviceManager();
2093 Если (GameAudioDeviceManager)
2095   Вызывает SCOPE_TIME_GUARD(TEXT("UGameEngine::Tick - Update Audio"))
2096   Вызывает GameAudioDeviceManager->UpdateActiveAudioDevices(bIsAnyNonPreviewWorldUnpaused)
2099 Вызывает ENQUEUE_RENDER_COMMAND(TickPoolElements, LoopTick)([](FRHICommandListImmediate& RHICmdList) { GRenderTargetPool.TickPoolElements(); FRDGBuilder::TickPoolElements(); ICustomResourcePool::TickPoolElements(RHICmdList); })
2106 Если (bRenderingSuspended)
2108   Вызывает GetRendererModule().PerFrameCleanupIfSkipRenderer()
2111 Ветка препроцессора — #if WITH_EDITOR
2112   Вызывает BroadcastPostEditorTick(DeltaSeconds)
2115   Вызывает FAssetRegistryModule::TickAssetRegistry(DeltaSeconds)
```

<a id="sym-1327416"></a>

## UGameEngine::Tick::__anon87f3cb480802

Source/Runtime/Engine/Private/GameEngine.cpp, строка 2060 · function

```
UGameEngine::Tick::__anon87f3cb480802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2060–2062

```
2059 Захват лямбды — []
2061 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
```

<a id="sym-1327417"></a>

## UGameEngine::Tick::__anon87f3cb480902

Source/Runtime/Engine/Private/GameEngine.cpp, строка 2100 · function

```
UGameEngine::Tick::__anon87f3cb480902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2100–2104

```
2099 Захват лямбды — []
2101 Вызывает GRenderTargetPool.TickPoolElements()
2102 Вызывает FRDGBuilder::TickPoolElements()
2103 Вызывает ICustomResourcePool::TickPoolElements(RHICmdList)
```

<a id="sym-1327418"></a>

## UGameEngine::ProcessToggleFreezeCommand

Source/Runtime/Engine/Private/GameEngine.cpp, строка 2120 · function

```
void UGameEngine::ProcessToggleFreezeCommand(UWorld * InWorld)
```

AST · строки 2120–2126

```
2122 Если (GameViewport)
2124   Вызывает GameViewport->Viewport->ProcessToggleFreezeCommand()
```

<a id="sym-1327419"></a>

## UGameEngine::ProcessToggleFreezeStreamingCommand

Source/Runtime/Engine/Private/GameEngine.cpp, строка 2129 · function

```
void UGameEngine::ProcessToggleFreezeStreamingCommand(UWorld * InWorld)
```

AST · строки 2129–2139

```
2132 Если (!InWorld->bIsLevelStreamingFrozen)
2134   Вызывает FlushAsyncLoading()
2138 Записывает в InWorld->bIsLevelStreamingFrozen значение !InWorld->bIsLevelStreamingFrozen
```

<a id="sym-1327420"></a>

## UGameEngine::GetGameWorld

Source/Runtime/Engine/Private/GameEngine.cpp, строка 2142 · function

```
UWorld * UGameEngine::GetGameWorld()
```

AST · строки 2142–2156

```
2144 Цикл — for (auto It = WorldList.CreateConstIterator(); It; ++It)
2146   Объявляет — const FWorldContext& Context = *It;
2149   Если (Context.WorldType == EWorldType::Game && Context.World())
2151     Возвращает Context.World()
2155 Возвращает NULL
```

<a id="sym-1327421"></a>

## UGameEngine::HandleNetworkFailure_NotifyGameInstance

Source/Runtime/Engine/Private/GameEngine.cpp, строка 2158 · function

```
void UGameEngine::HandleNetworkFailure_NotifyGameInstance(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType)
```

AST · строки 2158–2169

```
2160 Если (GameInstance != nullptr)
2162   Объявляет — bool bIsServer = true;
2163   Если (NetDriver != nullptr)
2165     Записывает в bIsServer значение NetDriver->GetNetMode() != NM_Client
2167   Вызывает GameInstance->HandleNetworkError(FailureType, bIsServer)
```

<a id="sym-1327422"></a>

## UGameEngine::HandleTravelFailure_NotifyGameInstance

Source/Runtime/Engine/Private/GameEngine.cpp, строка 2171 · function

```
void UGameEngine::HandleTravelFailure_NotifyGameInstance(UWorld * World,ETravelFailure::Type FailureType)
```

AST · строки 2171–2177

```
2173 Если (GameInstance != nullptr)
2175   Вызывает GameInstance->HandleTravelError(FailureType)
```

<a id="sym-1327423"></a>

## UGameEngine::HandleBrowseToDefaultMapFailure

Source/Runtime/Engine/Private/GameEngine.cpp, строка 2179 · function

```
void UGameEngine::HandleBrowseToDefaultMapFailure(FWorldContext & Context,const FString & TextURL,const FString & Error)
```

AST · строки 2179–2183

```
2181 Вызывает Super::HandleBrowseToDefaultMapFailure(Context, TextURL, Error)
2182 Вызывает FPlatformMisc::RequestExit(false, TEXT("UGameEngine::HandleBrowseToDefaultMapFailure"))
```

<a id="sym-1327424"></a>

## UAsyncActionHandleSaveGame::AsyncSaveGameToSlot

Source/Runtime/Engine/Private/GameFramework/AsyncActionHandleSaveGame.cpp, строка 8 · function

```
UAsyncActionHandleSaveGame * UAsyncActionHandleSaveGame::AsyncSaveGameToSlot(UObject * WorldContextObject,USaveGame * SaveGameObject,const FString & SlotName,const int32 UserIndex)
```

AST · строки 8–18

```
10 Объявляет — UAsyncActionHandleSaveGame* Action = NewObject<UAsyncActionHandleSaveGame>();
11 Записывает в Action->Operation значение ESaveGameOperation::Save
12 Записывает в Action->SaveGameObject значение SaveGameObject
13 Записывает в Action->SlotName значение SlotName
14 Записывает в Action->UserIndex значение UserIndex
15 Вызывает Action->RegisterWithGameInstance(WorldContextObject)
17 Возвращает Action
```

<a id="sym-1327425"></a>

## UAsyncActionHandleSaveGame::AsyncLoadGameFromSlot

Source/Runtime/Engine/Private/GameFramework/AsyncActionHandleSaveGame.cpp, строка 20 · function

```
UAsyncActionHandleSaveGame * UAsyncActionHandleSaveGame::AsyncLoadGameFromSlot(UObject * WorldContextObject,const FString & SlotName,const int32 UserIndex)
```

AST · строки 20–30

```
22 Объявляет — UAsyncActionHandleSaveGame* Action = NewObject<UAsyncActionHandleSaveGame>();
23 Записывает в Action->Operation значение ESaveGameOperation::Load
24 Записывает в Action->SaveGameObject значение nullptr
25 Записывает в Action->SlotName значение SlotName
26 Записывает в Action->UserIndex значение UserIndex
27 Вызывает Action->RegisterWithGameInstance(WorldContextObject)
29 Возвращает Action
```

<a id="sym-1327426"></a>

## UAsyncActionHandleSaveGame::Activate

Source/Runtime/Engine/Private/GameFramework/AsyncActionHandleSaveGame.cpp, строка 32 · function

```
void UAsyncActionHandleSaveGame::Activate()
```

AST · строки 32–47

```
34 Выбор ветви — switch (Operation)
36   Ветка ESaveGameOperation::Save
37     Вызывает UGameplayStatics::AsyncSaveGameToSlot(SaveGameObject, SlotName, UserIndex, FAsyncSaveGameToSlotDelegate::CreateUObject(this, &UAsyncActionHandleSaveGame::HandleAsyncSave))
38     Завершает вызов без значения
39   Ветка ESaveGameOperation::Load
40     Вызывает UGameplayStatics::AsyncLoadGameFromSlot(SlotName, UserIndex, FAsyncLoadGameFromSlotDelegate::CreateUObject(this, &UAsyncActionHandleSaveGame::HandleAsyncLoad))
41     Завершает вызов без значения
44 Вызывает UE_LOGF(LogScript, Error, "UAsyncActionHandleSaveGame Created with invalid operation!")
46 Вызывает ExecuteCompleted(false)
```

<a id="sym-1327427"></a>

## UAsyncActionHandleSaveGame::HandleAsyncSave

Source/Runtime/Engine/Private/GameFramework/AsyncActionHandleSaveGame.cpp, строка 49 · function

```
void UAsyncActionHandleSaveGame::HandleAsyncSave(const FString & InSlotName,const int32 InUserIndex,bool bSuccess)
```

Передаёт управление ExecuteCompleted с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает ExecuteCompleted(bSuccess)
```

<a id="sym-1327428"></a>

## UAsyncActionHandleSaveGame::HandleAsyncLoad

Source/Runtime/Engine/Private/GameFramework/AsyncActionHandleSaveGame.cpp, строка 54 · function

```
void UAsyncActionHandleSaveGame::HandleAsyncLoad(const FString & InSlotName,const int32 InUserIndex,USaveGame * LoadedSave)
```

AST · строки 54–58

```
56 Записывает в SaveGameObject значение LoadedSave
57 Вызывает ExecuteCompleted(SaveGameObject != nullptr)
```

<a id="sym-1327429"></a>

## UAsyncActionHandleSaveGame::ExecuteCompleted

Source/Runtime/Engine/Private/GameFramework/AsyncActionHandleSaveGame.cpp, строка 60 · function

```
void UAsyncActionHandleSaveGame::ExecuteCompleted(bool bSuccess)
```

AST · строки 60–66

```
62 Вызывает Completed.Broadcast(SaveGameObject, bSuccess)
64 Записывает в SaveGameObject значение nullptr
65 Вызывает SetReadyToDestroy()
```

<a id="sym-1327430"></a>

## UE::Net::Private::CalculateRequiredWordCount

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 24 · function

```
uint32 UE::Net::Private::CalculateRequiredWordCount(uint32 NumBits)
```

AST · строки 24–24

```
24 Возвращает (NumBits + NumBitsPerDWORD - 1U) / NumBitsPerDWORD
```

<a id="sym-1327431"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Serialize

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 67 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327444)

<a id="sym-1327432"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Deserialize

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 68 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327446)

<a id="sym-1327433"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Quantize

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 70 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327447)

<a id="sym-1327434"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Dequantize

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 71 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327448)

<a id="sym-1327435"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::IsEqual

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 73 · prototype

```
bool UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327449)

<a id="sym-1327436"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Validate

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 74 · prototype

```
bool UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327450)

<a id="sym-1327437"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::CloneDynamicState

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 76 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327451)

<a id="sym-1327438"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 77 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327452)

<a id="sym-1327439"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::CollectNetReferences

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 79 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327453)

<a id="sym-1327440"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 85 · prototype

```
UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327457)

<a id="sym-1327441"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 88 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327458)

<a id="sym-1327442"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 91 · prototype

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FreeDynamicState(FNetSerializationContext &,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327445)

<a id="sym-1327443"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 97 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FCharacterNetworkSerializationPackedBitsNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1327444"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Serialize

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 102 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 102–124

```
105 Если (Context.IsInitializingDefaultState())
107   Завершает вызов без значения
110 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
112 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
115 Вызывает FIrisPackageMapExportsUtil::Serialize(Context, Value.QuantizedExports)
118 Объявляет — const uint32 NumDataBits = Value.NumDataBits;
119 Если (Writer->WriteBool(NumDataBits > 0))
121   Вызывает UE::Net::WritePackedUint32(Writer, NumDataBits)
122   Вызывает Writer->WriteBitStream(Value.DataBitsStorage.GetData(), 0, NumDataBits)
```

<a id="sym-1327445"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 126 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FreeDynamicState(FNetSerializationContext & Context,QuantizedType & Value)
```

AST · строки 126–133

```
129 Вызывает FIrisPackageMapExportsUtil::FreeDynamicState(Context, Value.QuantizedExports)
131 Вызывает Value.DataBitsStorage.Free(Context)
132 Записывает в Value.NumDataBits значение 0
```

<a id="sym-1327446"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Deserialize

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 135 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 135–176

```
138 Если (Context.IsInitializingDefaultState())
140   Завершает вызов без значения
143 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
144 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
146 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
149 Вызывает FIrisPackageMapExportsUtil::Deserialize(Context, TargetValue.QuantizedExports)
151 Объявляет — const bool bHasDataBits = Reader->ReadBool();
152 Если (bHasDataBits)
154   Объявляет — const uint32 NumDataBits = UE::Net::ReadPackedUint32(Reader);
156   Объявляет — const uint32 MaxNumDataBits = CVarNetPackedMovementMaxBits ? static_cast<uint32>(CVarNetPackedMovementMaxBits->GetInt()) : Config->MaxAllowedDataBits;
157   Если (NumDataBits > MaxNumDataBits)
159     Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
160     Вызывает UE_LOGF(LogNetPlayerMovement, Error, "FCharacterNetworkSerializationPackedBits::Deserialize: Invalidating move due to NumBits (%u) exceeding allowable limit (%u). See NetPackedMovementMaxBits.", NumDataBits, MaxNumDataBits)
161     Вызывает ensureMsgf(false, TEXT("Invalidating move due to NumBits exceeding allowable limit"))
162     Завершает вызов без значения
165   Объявляет — const uint32 RequiredWordCount = Private::CalculateRequiredWordCount(NumDataBits);
166   Вызывает TargetValue.DataBitsStorage.AdjustSize(Context, RequiredWordCount)
168   Вызывает Reader->ReadBitStream(TargetValue.DataBitsStorage.GetData(), NumDataBits)
169   Записывает в TargetValue.NumDataBits значение NumDataBits
171 Иначе
173   Вызывает TargetValue.DataBitsStorage.Free(Context)
174   Записывает в TargetValue.NumDataBits значение 0U
```

<a id="sym-1327447"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Quantize

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 178 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 178–205

```
180 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
181 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
184 Вызывает FIrisPackageMapExportsUtil::Quantize(Context, SourceValue.PackageMapExports, MakeArrayView(SourceValue.NetTokensPendingExport), TargetValue.QuantizedExports)
186 Объявляет — uint32 NumDataBits = SourceValue.DataBits.Num();
188 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
189 Объявляет — const uint32 MaxNumDataBits = CVarNetPackedMovementMaxBits ? static_cast<uint32>(CVarNetPackedMovementMaxBits->GetInt()) : Config->MaxAllowedDataBits;
191 Если (NumDataBits > MaxNumDataBits)
194   Вызывает UE_LOGF(LogNetPlayerMovement, Error, "FCharacterNetworkSerializationPackedBits::Quantize: Invalidating move due to NumBits (%u) exceeding allowable limit (%u). See NetPackedMovementMaxBits.", NumDataBits, MaxNumDataBits)
195   Записывает в NumDataBits значение 0U
196   Вызывает ensureMsgf(false, TEXT("Invalidating move due to NumBits exceeding allowable limit"))
199 Вызывает TargetValue.DataBitsStorage.AdjustSize(Context, Private::CalculateRequiredWordCount(NumDataBits))
200 Если (NumDataBits > 0)
202   Вызывает FMemory::Memcpy(TargetValue.DataBitsStorage.GetData(), SourceValue.DataBits.GetData(), (NumDataBits + 7U) / 8U)
204 Записывает в TargetValue.NumDataBits значение NumDataBits
```

<a id="sym-1327448"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Dequantize

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 207 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 207–218

```
209 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
210 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
213 Вызывает FIrisPackageMapExportsUtil::Dequantize(Context, Source.QuantizedExports, Target.PackageMapExports)
216 Вызывает Target.DataBits.SetNumUninitialized(Source.NumDataBits)
217 Вызывает Target.DataBits.SetRangeFromRange(0, Source.NumDataBits, Source.DataBitsStorage.GetData())
```

<a id="sym-1327449"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::IsEqual

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 220 · function

```
bool UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 220–252

```
222 Если (Args.bStateIsQuantized)
224   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
225   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
227   Если (Value0.NumDataBits != Value1.NumDataBits)
229     Возвращает false
233   Если (!FIrisPackageMapExportsUtil::IsEqual(Context, Value0.QuantizedExports, Value1.QuantizedExports))
235     Возвращает false
238   Объявляет — const uint32 RequiredWords = Private::CalculateRequiredWordCount(Value0.NumDataBits);
239   Если (RequiredWords > 0 && FMemory::Memcmp(Value0.DataBitsStorage.GetData(), Value1.DataBitsStorage.GetData(), sizeof(WordType) * RequiredWords) != 0)
241     Возвращает false
244 Иначе
246   Объявляет — const SourceType& Value0 = *reinterpret_cast<SourceType*>(Args.Source0);
247   Объявляет — const SourceType& Value1 = *reinterpret_cast<SourceType*>(Args.Source1);
248   Возвращает Value0.DataBits == Value1.DataBits
251 Возвращает true
```

<a id="sym-1327450"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Validate

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 254 · function

```
bool UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 254–266

```
256 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
257 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
259 Объявляет — const uint32 MaxNumDataBits = CVarNetPackedMovementMaxBits ? static_cast<uint32>(CVarNetPackedMovementMaxBits->GetInt()) : Config->MaxAllowedDataBits;
261 Если (!FIrisPackageMapExportsUtil::Validate(Context, SourceValue.QuantizedExports))
263   Возвращает false
265 Возвращает true
```

<a id="sym-1327451"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::CloneDynamicState

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 268 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 268–276

```
270 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
271 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
273 Вызывает FIrisPackageMapExportsUtil::CloneDynamicState(Context, TargetValue.QuantizedExports, SourceValue.QuantizedExports)
275 Вызывает TargetValue.DataBitsStorage.Clone(Context, SourceValue.DataBitsStorage)
```

<a id="sym-1327452"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 278 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 278–282

```
280 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
281 Вызывает FreeDynamicState(Context, Value)
```

<a id="sym-1327453"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::CollectNetReferences

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 284 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 284–291

```
286 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
287 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
288 Объявляет — FNetReferenceCollector& Collector = *reinterpret_cast<UE::Net::FNetReferenceCollector*>(Args.Collector);
290 Вызывает FIrisPackageMapExportsUtil::CollectNetReferences(Context, Value.QuantizedExports, Args.ChangeMaskInfo, Collector)
```

<a id="sym-1327454"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 296 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterMoveResponsePackedBits,FCharacterNetworkSerializationPackedBitsNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1327455"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 297 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterServerMovePackedBitsPackedBits,FCharacterNetworkSerializationPackedBitsNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1327456"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 298 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterNetworkSerializationPackedBits,FCharacterNetworkSerializationPackedBitsNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1327457"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 300 · function

```
UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Границы Ctags · строки 300–305

```
302 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterMoveResponsePackedBits)
303 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterServerMovePackedBitsPackedBits)
304 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterNetworkSerializationPackedBits)
```

<a id="sym-1327458"></a>

## UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/CharacterNetworkSerializationPackedBitsNetSerializer.cpp, строка 307 · function

```
void UE::Net::FCharacterNetworkSerializationPackedBitsNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Границы Ctags · строки 307–317

```
309 Записывает в FCharacterNetworkSerializationPackedBitsNetSerializer::CVarNetPackedMovementMaxBits значение IConsoleManager::Get().FindConsoleVariable(TEXT("p.NetPackedMovementMaxBits"), false)
310 Ветка препроцессора — #if WITH_SERVER_CODE
311   Вызывает ensureMsgf(CVarNetPackedMovementMaxBits != nullptr, TEXT("%s"), TEXT("Unable to find cvar p.NetPackedMovementMaxBits"))
314 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterMoveResponsePackedBits)
315 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterServerMovePackedBitsPackedBits)
316 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_CharacterNetworkSerializationPackedBits)
```

<a id="sym-1327459"></a>

## UForceFeedbackEffect::UForceFeedbackEffect

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 24 · function

```
UForceFeedbackEffect::UForceFeedbackEffect(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–30

```
25 Инициализирует — : Super(ObjectInitializer)
28 Объявляет — FForceFeedbackChannelDetails ChannelDetail;
29 Вызывает ChannelDetails.Add(ChannelDetail)
```

<a id="sym-1327460"></a>

## FForceFeedbackEffectOverridenChannelDetails::FForceFeedbackEffectOverridenChannelDetails

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 32 · function

```
FForceFeedbackEffectOverridenChannelDetails::FForceFeedbackEffectOverridenChannelDetails()
```

Передаёт управление ChannelDetails.AddDefaulted с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 32–36

```
35 Вызывает ChannelDetails.AddDefaulted(1)
```

<a id="sym-1327461"></a>

## UForceFeedbackEffect::PostEditChangeChainProperty

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 39 · function

```
void UForceFeedbackEffect::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 39–44

```
42 Вызывает GetDuration()
43 Вызывает GetTotalDevicePropertyDuration()
```

<a id="sym-1327462"></a>

## UForceFeedbackEffect::GetDuration

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 47 · function

```
float UForceFeedbackEffect::GetDuration()
```

AST · строки 47–70

```
50 Если (GIsEditor || ( Duration < UE_SMALL_NUMBER ) || UE::Input::Private::bShouldAlwaysEvaluateForceFeedbackDuration)
52   Записывает в Duration значение 0.f
55   Объявляет — const TArray<FForceFeedbackChannelDetails>& CurrentDetails = GetCurrentChannelDetails(IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser());
57   Объявляет — float MinTime, MaxTime;
58   Цикл — for (int32 Index = 0; Index < CurrentDetails.Num(); ++Index)
60     Вызывает CurrentDetails[Index].Curve.GetRichCurveConst()->GetTimeRange(MinTime, MaxTime)
62     Если (MaxTime > Duration)
64       Записывает в Duration значение MaxTime
69 Возвращает Duration
```

<a id="sym-1327463"></a>

## UForceFeedbackEffect::GetTotalDevicePropertyDuration

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 72 · function

```
float UForceFeedbackEffect::GetTotalDevicePropertyDuration()
```

AST · строки 72–90

```
74 Объявляет — float LongestDuration = 0.0f;
77 Перебор — for (const TObjectPtr<UInputDeviceProperty>& DeviceProperty : DeviceProperties)
79   Если (DeviceProperty)
81     Объявляет — const float PropertyDuration = DeviceProperty->RecalculateDuration();
82     Если (PropertyDuration > LongestDuration)
84       Записывает в LongestDuration значение PropertyDuration
89 Возвращает LongestDuration
```

<a id="sym-1327464"></a>

## UForceFeedbackEffect::GetValues

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 92 · function

```
void UForceFeedbackEffect::GetValues(const float EvalTime,FForceFeedbackValues & Values,const FPlatformUserId PlatformUser,const float ValueMultiplier) const
```

AST · строки 92–118

```
94 Объявляет — const TArray<FForceFeedbackChannelDetails>& CurrentDetails = GetCurrentChannelDetails(PlatformUser);
96 Цикл — for (int32 Index = 0; Index < CurrentDetails.Num(); ++Index)
98   Объявляет — const FForceFeedbackChannelDetails& Details = CurrentDetails[Index];
99   Объявляет — const float Value = Details.Curve.GetRichCurveConst()->Eval(EvalTime) * ValueMultiplier;
101   Если (Details.bAffectsLeftLarge)
103     Записывает в Values.LeftLarge значение FMath::Clamp(Value, Values.LeftLarge, 1.f)
105   Если (Details.bAffectsLeftSmall)
107     Записывает в Values.LeftSmall значение FMath::Clamp(Value, Values.LeftSmall, 1.f)
109   Если (Details.bAffectsRightLarge)
111     Записывает в Values.RightLarge значение FMath::Clamp(Value, Values.RightLarge, 1.f)
113   Если (Details.bAffectsRightSmall)
115     Записывает в Values.RightSmall значение FMath::Clamp(Value, Values.RightSmall, 1.f)
```

<a id="sym-1327465"></a>

## UForceFeedbackEffect::GetCurrentChannelDetails

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 120 · function

```
const TArray<FForceFeedbackChannelDetails> & UForceFeedbackEffect::GetCurrentChannelDetails(const FPlatformUserId PlatformUser) const
```

Границы Ctags · строки 120–133

```
122 Если (const UInputDeviceSubsystem* SubSystem = UInputDeviceSubsystem::Get())
124   Объявляет — FHardwareDeviceIdentifier Hardware = SubSystem->GetMostRecentlyUsedHardwareDevice(PlatformUser);
126   Если (const FForceFeedbackEffectOverridenChannelDetails* Details = PerDeviceOverrides.Find(Hardware.HardwareDeviceIdentifier))
128     Возвращает Details->ChannelDetails
132 Возвращает ChannelDetails
```

<a id="sym-1327466"></a>

## FActiveForceFeedbackEffect::~FActiveForceFeedbackEffect

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 135 · function

```
FActiveForceFeedbackEffect::~FActiveForceFeedbackEffect()
```

Передаёт управление ResetDeviceProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает ResetDeviceProperties()
```

<a id="sym-1327467"></a>

## FActiveForceFeedbackEffect::GetValues

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 140 · function

```
void FActiveForceFeedbackEffect::GetValues(FForceFeedbackValues & Values) const
```

AST · строки 140–152

```
142 Если (ForceFeedbackEffect)
144   Объявляет — const float Duration = ForceFeedbackEffect->GetDuration();
145   Объявляет — const float EvalTime = PlayTime - Duration * FMath::FloorToFloat(PlayTime / Duration);
146   Вызывает ForceFeedbackEffect->GetValues(EvalTime, Values, PlatformUser)
148 Иначе
150   Записывает в Values значение FForceFeedbackValues()
```

<a id="sym-1327468"></a>

## FActiveForceFeedbackEffect::Update

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 154 · function

```
bool FActiveForceFeedbackEffect::Update(const float DeltaTime,FForceFeedbackValues & Values)
```

AST · строки 154–184

```
156 Если (ForceFeedbackEffect == nullptr)
158   Возвращает false
161 Объявляет — const float EffectDuration = ForceFeedbackEffect->GetDuration();
164 Если (!bActivatedDeviceProperties)
166   Вызывает ActivateDeviceProperties()
169 Обновляет PlayTime операцией += с (Parameters.bIgnoreTimeDilation ? FApp::GetDeltaTime() : DeltaTime)
173 Если (PlayTime > EffectDuration && (!Parameters.bLooping || (EffectDuration == 0.0f)))
175   Возвращает false
178 Если (PlayTime <= EffectDuration || Parameters.bLooping)
180   Вызывает GetValues(Values)
183 Возвращает true
```

<a id="sym-1327469"></a>

## FActiveForceFeedbackEffect::ActivateDeviceProperties

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 186 · function

```
void FActiveForceFeedbackEffect::ActivateDeviceProperties()
```

AST · строки 186–208

```
188 Если (ensure(ForceFeedbackEffect))
190   Если (UInputDeviceSubsystem* System = UInputDeviceSubsystem::Get())
192     Перебор — for (const TObjectPtr<UInputDeviceProperty>& DeviceProp : ForceFeedbackEffect->DeviceProperties)
194       Если (DeviceProp)
196         Объявляет — FActivateDevicePropertyParams Params = {};
197         Записывает в Params.bIgnoreTimeDilation значение Parameters.bIgnoreTimeDilation
198         Записывает в Params.UserId значение PlatformUser
199         Записывает в Params.bPlayWhilePaused значение Parameters.bPlayWhilePaused
200         Записывает в Params.bLooping значение Parameters.bLooping
201         Вызывает ActiveDeviceProperties.Emplace(System->ActivateDeviceProperty(DeviceProp, Params))
206   Записывает в bActivatedDeviceProperties значение true
```

<a id="sym-1327470"></a>

## FActiveForceFeedbackEffect::ResetDeviceProperties

Source/Runtime/Engine/Private/GameFramework/ForceFeedbackEffect.cpp, строка 210 · function

```
void FActiveForceFeedbackEffect::ResetDeviceProperties()
```

AST · строки 210–220

```
212 Если (!ActiveDeviceProperties.IsEmpty())
214   Если (UInputDeviceSubsystem* System = UInputDeviceSubsystem::Get())
216     Вызывает System->RemoveDevicePropertyHandles(ActiveDeviceProperties)
217     Вызывает ActiveDeviceProperties.Empty()
```

<a id="sym-1327471"></a>

## FHUDHitBox::FHUDHitBox

Source/Runtime/Engine/Private/GameFramework/HUDHitBox.cpp, строка 8 · function

```
FHUDHitBox::FHUDHitBox(FVector2D InCoords,FVector2D InSize,const FName & InName,bool bInConsumesInput,int32 InPriority)
```

AST · строки 8–15

```
9 Инициализирует — : Coords(InCoords) , Size(InSize) , Name(InName) , bConsumesInput(bInConsumesInput) , Priority(InPriority)
14 Пустое тело функции.
```

<a id="sym-1327472"></a>

## FHUDHitBox::Contains

Source/Runtime/Engine/Private/GameFramework/HUDHitBox.cpp, строка 17 · function

```
bool FHUDHitBox::Contains(FVector2D InCoords) const
```

AST · строки 17–28

```
19 Объявляет — bool bResult = false;
20 Если ((InCoords.X >= Coords.X) && (InCoords.X <= (Coords.X + Size.X)))
22   Если ((InCoords.Y >= Coords.Y) && (InCoords.Y <= (Coords.Y + Size.Y)))
24     Записывает в bResult значение true
27 Возвращает bResult
```

<a id="sym-1327473"></a>

## FHUDHitBox::Draw

Source/Runtime/Engine/Private/GameFramework/HUDHitBox.cpp, строка 30 · function

```
void FHUDHitBox::Draw(FCanvas * InCanvas,const FLinearColor & InColor) const
```

AST · строки 30–37

```
32 Объявляет — FCanvasBoxItem BoxItem(Coords, Size);
33 Вызывает BoxItem.SetColor(InColor)
34 Вызывает InCanvas->DrawItem(BoxItem)
35 Объявляет — FCanvasTextItem TextItem(Coords, FText::FromName(Name), GEngine->GetSmallFont(), InColor);
36 Вызывает InCanvas->DrawItem(TextItem)
```

<a id="sym-1327474"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHaptics,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1327475"></a>

## FActiveHapticFeedbackEffect::Update

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 13 · function

```
bool FActiveHapticFeedbackEffect::Update(const float DeltaTime,FHapticFeedbackValues & Values)
```

AST · строки 13–50

```
15 Если (HapticEffect == nullptr)
17   Возвращает false
20 Объявляет — const float Duration = HapticEffect->GetDuration();
21 Обновляет PlayTime операцией += с DeltaTime
23 Если ((PlayTime > Duration) || (Duration == 0.f))
25   Возвращает false
28 Записывает в HapticBuffer.RawData значение nullptr
29 Записывает в Values.HapticBuffer значение &HapticBuffer
30 Вызывает HapticEffect->GetValues(PlayTime, Values)
34 Если (HapticBuffer.RawData == nullptr)
36   Записывает в Values.HapticBuffer значение nullptr
38 Обновляет Values.Amplitude операцией *= с Scale
39 Если (Values.HapticBuffer)
41   Записывает в Values.HapticBuffer->ScaleFactor значение Scale
42   Если (Values.HapticBuffer->bFinishedPlaying)
44     Записывает в Values.HapticBuffer значение nullptr
45     Возвращает false
49 Возвращает true
```

<a id="sym-1327476"></a>

## UHapticFeedbackEffect_Base::UHapticFeedbackEffect_Base

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 56 · function

```
UHapticFeedbackEffect_Base::UHapticFeedbackEffect_Base(const FObjectInitializer & ObjectInitializer)
```

AST · строки 56–60

```
57 Инициализирует — : Super(ObjectInitializer)
58 Пустое тело функции.
```

<a id="sym-1327477"></a>

## UHapticFeedbackEffect_Base::GetValues

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 62 · function

```
void UHapticFeedbackEffect_Base::GetValues(const float EvalTime,FHapticFeedbackValues & Values)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1327478"></a>

## UHapticFeedbackEffect_Base::GetDuration

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 66 · function

```
float UHapticFeedbackEffect_Base::GetDuration() const
```

AST · строки 66–69

```
68 Возвращает 0.f
```

<a id="sym-1327479"></a>

## UHapticFeedbackEffect_Curve::UHapticFeedbackEffect_Curve

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 75 · function

```
UHapticFeedbackEffect_Curve::UHapticFeedbackEffect_Curve(const FObjectInitializer & ObjectInitializer)
```

AST · строки 75–79

```
76 Инициализирует — : Super(ObjectInitializer)
77 Пустое тело функции.
```

<a id="sym-1327480"></a>

## UHapticFeedbackEffect_Curve::GetValues

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 81 · function

```
void UHapticFeedbackEffect_Curve::GetValues(const float EvalTime,FHapticFeedbackValues & Values)
```

AST · строки 81–85

```
83 Записывает в Values.Amplitude значение HapticDetails.Amplitude.GetRichCurveConst()->Eval(EvalTime)
84 Записывает в Values.Frequency значение HapticDetails.Frequency.GetRichCurveConst()->Eval(EvalTime)
```

<a id="sym-1327481"></a>

## UHapticFeedbackEffect_Curve::GetDuration

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 87 · function

```
float UHapticFeedbackEffect_Curve::GetDuration() const
```

AST · строки 87–96

```
89 Объявляет — float AmplitudeMinTime, AmplitudeMaxTime;
90 Объявляет — float FrequencyMinTime, FrequencyMaxTime;
92 Вызывает HapticDetails.Amplitude.GetRichCurveConst()->GetTimeRange(AmplitudeMinTime, AmplitudeMaxTime)
93 Вызывает HapticDetails.Frequency.GetRichCurveConst()->GetTimeRange(FrequencyMinTime, FrequencyMaxTime)
95 Возвращает FMath::Max(AmplitudeMaxTime, FrequencyMaxTime)
```

<a id="sym-1327482"></a>

## UHapticFeedbackEffect_Buffer::UHapticFeedbackEffect_Buffer

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 102 · function

```
UHapticFeedbackEffect_Buffer::UHapticFeedbackEffect_Buffer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 102–105

```
103 Инициализирует — : Super(ObjectInitializer)
104 Пустое тело функции.
```

<a id="sym-1327483"></a>

## UHapticFeedbackEffect_Buffer::~UHapticFeedbackEffect_Buffer

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 107 · function

```
UHapticFeedbackEffect_Buffer::~UHapticFeedbackEffect_Buffer()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1327484"></a>

## UHapticFeedbackEffect_Buffer::Initialize

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 112 · function

```
void UHapticFeedbackEffect_Buffer::Initialize(FHapticFeedbackBuffer & HapticBuffer)
```

AST · строки 112–120

```
114 Записывает в HapticBuffer.CurrentPtr значение 0
115 Записывает в HapticBuffer.SamplesSent значение 0
116 Записывает в HapticBuffer.bFinishedPlaying значение false
117 Записывает в HapticBuffer.RawData значение nullptr
118 Записывает в HapticBuffer.CurrentSampleIndex[0] значение 0
119 Записывает в HapticBuffer.CurrentSampleIndex[1] значение 0
```

<a id="sym-1327485"></a>

## UHapticFeedbackEffect_Buffer::GetValues

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 122 · function

```
void UHapticFeedbackEffect_Buffer::GetValues(const float EvalTime,FHapticFeedbackValues & Values)
```

AST · строки 122–128

```
124 Объявляет — int ampidx = EvalTime * SampleRate;
126 Записывает в Values.Frequency значение 1.0
127 Записывает в Values.Amplitude значение ampidx < Amplitudes.Num() ? (float)Amplitudes[ampidx] / 255.f : 0.f
```

<a id="sym-1327486"></a>

## UHapticFeedbackEffect_Buffer::GetDuration

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 130 · function

```
float UHapticFeedbackEffect_Buffer::GetDuration() const
```

AST · строки 130–133

```
132 Возвращает (float)Amplitudes.Num() / SampleRate
```

<a id="sym-1327487"></a>

## UHapticFeedbackEffect_SoundWave::UHapticFeedbackEffect_SoundWave

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 139 · function

```
UHapticFeedbackEffect_SoundWave::UHapticFeedbackEffect_SoundWave(const FObjectInitializer & ObjectInitializer)
```

AST · строки 139–143

```
140 Инициализирует — : Super(ObjectInitializer)
142 Записывает в bPrepared значение false
```

<a id="sym-1327488"></a>

## UHapticFeedbackEffect_SoundWave::~UHapticFeedbackEffect_SoundWave

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 145 · function

```
UHapticFeedbackEffect_SoundWave::~UHapticFeedbackEffect_SoundWave()
```

Передаёт управление RawData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает RawData.Empty()
```

<a id="sym-1327489"></a>

## UHapticFeedbackEffect_SoundWave::Initialize

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 150 · function

```
void UHapticFeedbackEffect_SoundWave::Initialize(FHapticFeedbackBuffer & HapticBuffer)
```

AST · строки 150–164

```
152 Если (!bPrepared)
154   Вызывает PrepareSoundWaveBuffer()
156 Записывает в HapticBuffer.BufferLength значение RawData.Num()
157 Записывает в HapticBuffer.CurrentPtr значение 0
158 Записывает в HapticBuffer.SamplesSent значение 0
159 Записывает в HapticBuffer.bFinishedPlaying значение false
160 Записывает в HapticBuffer.SamplingRate значение SoundWave->GetSampleRateForCurrentPlatform()
161 Записывает в HapticBuffer.bUseStereo значение bUseStereo
162 Записывает в HapticBuffer.CurrentSampleIndex[0] значение 0
163 Записывает в HapticBuffer.CurrentSampleIndex[1] значение 0
```

<a id="sym-1327490"></a>

## UHapticFeedbackEffect_SoundWave::GetValues

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 166 · function

```
void UHapticFeedbackEffect_SoundWave::GetValues(const float EvalTime,FHapticFeedbackValues & Values)
```

AST · строки 166–172

```
168 Объявляет — int ampidx = EvalTime * RawData.Num() / SoundWave->GetDuration();
169 Записывает в Values.Frequency значение 1.0
170 Записывает в Values.Amplitude значение ampidx < RawData.Num() ? (float)RawData[ampidx] / 255.f : 0.f
171 Записывает в Values.HapticBuffer->RawData значение RawData.GetData()
```

<a id="sym-1327491"></a>

## UHapticFeedbackEffect_SoundWave::GetDuration

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 174 · function

```
float UHapticFeedbackEffect_SoundWave::GetDuration() const
```

AST · строки 174–177

```
176 Возвращает SoundWave ? SoundWave->GetDuration() : 0.f
```

<a id="sym-1327492"></a>

## UHapticFeedbackEffect_SoundWave::PrepareSoundWaveBuffer

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 179 · function

```
void UHapticFeedbackEffect_SoundWave::PrepareSoundWaveBuffer()
```

AST · строки 179–207

```
181 Объявляет — FAudioDeviceHandle AD = GEngine->GetMainAudioDevice();
182 Если (!AD || !SoundWave)
184   Завершает вызов без значения
187 Если (SoundWave->LoadingBehavior != ESoundWaveLoadingBehavior::ForceInline)
189   Вызывает UE_LOGF(LogHaptics, Error, "The LoadingBehavior of a SoundWave needs to be 'ESoundWaveLoadingBehavior::ForceInline' for use in Haptic Feedback. ('%ls' requires a change)", *GetNameSafe(SoundWave))
190   Завершает вызов без значения
193 Вызывает AD->Precache(SoundWave, true, false, true)
195 Объявляет — uint8* PCMData = SoundWave->RawPCMData;
196 Объявляет — int32 RawPCMDataSize = SoundWave->RawPCMDataSize;
197 Вызывает check((PCMData != nullptr) || (RawPCMDataSize == 0))
198 Если (bUseStereo)
200   Вызывает PrepareSoundWaveStereoBuffer(PCMData, RawPCMDataSize)
202 Иначе
204   Вызывает PrepareSoundWaveMonoBuffer(PCMData, RawPCMDataSize)
206 Записывает в bPrepared значение true
```

<a id="sym-1327493"></a>

## UHapticFeedbackEffect_SoundWave::PrepareSoundWaveMonoBuffer

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 209 · function

```
void UHapticFeedbackEffect_SoundWave::PrepareSoundWaveMonoBuffer(uint8 * PCMData,int32 RawPCMDataSize)
```

AST · строки 209–230

```
212 Объявляет — int32 NumChannels = SoundWave->NumChannels;
213 Если (NumChannels > 1)
215   Вызывает UE_LOGF(LogHaptics, Warning, "%ls used for mono vibration has more than 1 channel. Only the first channel will be used.", *SoundWave->GetPathName())
216   Вызывает check(RawPCMDataSize % (sizeof(int16) * NumChannels) == 0)
217   Объявляет — int32 NumSamples = RawPCMDataSize / sizeof(int16) / NumChannels;
218   Вызывает RawData.AddUninitialized(NumSamples * sizeof(int16))
219   Объявляет — int16* SourceData = reinterpret_cast<int16*>(PCMData);
220   Объявляет — int16* DestData = reinterpret_cast<int16*>(RawData.GetData());
221   Цикл — for (int32 i = 0; i < NumSamples; i++)
223     Записывает в DestData[i] значение SourceData[i * NumChannels]
226 Иначе
228   Вызывает RawData.Append(PCMData, RawPCMDataSize)
```

<a id="sym-1327494"></a>

## UHapticFeedbackEffect_SoundWave::PrepareSoundWaveStereoBuffer

Source/Runtime/Engine/Private/GameFramework/HapticFeedbackEffect.cpp, строка 232 · function

```
void UHapticFeedbackEffect_SoundWave::PrepareSoundWaveStereoBuffer(uint8 * PCMData,int32 RawPCMDataSize)
```

AST · строки 232–256

```
235 Объявляет — int32 NumChannels = SoundWave->NumChannels;
236 Если (NumChannels < 2)
238   Объявляет — constexpr static int StereoChannels = 2;
239   Вызывает UE_LOGF(LogHaptics, Warning, "%ls used for stereo vibration has only 1 channel. The first channel will be copied into the second channel.", *SoundWave->GetPathName())
240   Вызывает check(RawPCMDataSize % (sizeof(int16)) == 0)
241   Объявляет — int32 NumSamples = RawPCMDataSize / sizeof(int16);
242   Вызывает RawData.AddUninitialized(NumSamples * StereoChannels * sizeof(int16))
243   Объявляет — int16* SourceData = reinterpret_cast<int16*>(PCMData);
244   Объявляет — int16* DestData = reinterpret_cast<int16*>(RawData.GetData());
246   Цикл — for (int32 i = 0; i < NumSamples; i++)
248     Записывает в DestData[i * StereoChannels] значение SourceData[i]
249     Записывает в DestData[i * StereoChannels + 1] значение SourceData[i]
252 Иначе
254   Вызывает RawData.Append(PCMData, RawPCMDataSize)
```

<a id="sym-1327495"></a>

## UInputDeviceProperty::UInputDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 15 · function

```
UInputDeviceProperty::UInputDeviceProperty(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Вызывает RecalculateDuration()
```

<a id="sym-1327496"></a>

## UInputDeviceProperty::ApplyDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 21 · function

```
void UInputDeviceProperty::ApplyDeviceProperty(const FPlatformUserId UserId,const FInputDeviceId DeviceId)
```

AST · строки 21–24

```
23 Вызывает UInputDeviceProperty::ApplyDeviceProperty_Internal(UserId, DeviceId, GetInternalDeviceProperty())
```

<a id="sym-1327497"></a>

## UInputDeviceProperty::ApplyDeviceProperty_Internal

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 26 · function

```
void UInputDeviceProperty::ApplyDeviceProperty_Internal(const FPlatformUserId UserId,const FInputDeviceId DeviceId,FInputDeviceProperty * RawProperty)
```

AST · строки 26–40

```
28 Если (ensure(RawProperty))
30   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().IsInitialized() ? FSlateApplication::Get().GetInputInterface() : nullptr;
31   Если (InputInterface)
33     Объявляет — int32 ControllerId = INDEX_NONE;
34     Вызывает IPlatformInputDeviceMapper::Get().RemapUserAndDeviceToControllerId(UserId, ControllerId, DeviceId)
37     Вызывает InputInterface->SetDeviceProperty(ControllerId, RawProperty)
```

<a id="sym-1327498"></a>

## UInputDeviceProperty::GetDuration

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 42 · function

```
float UInputDeviceProperty::GetDuration() const
```

AST · строки 42–45

```
44 Возвращает PropertyDuration
```

<a id="sym-1327499"></a>

## UInputDeviceProperty::RecalculateDuration

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 47 · function

```
float UInputDeviceProperty::RecalculateDuration()
```

AST · строки 47–50

```
49 Возвращает PropertyDuration
```

<a id="sym-1327500"></a>

## UInputDeviceProperty::PostEditChangeChainProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 53 · function

```
void UInputDeviceProperty::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 53–57

```
55 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
56 Вызывает RecalculateDuration()
```

<a id="sym-1327501"></a>

## UInputDeviceProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 60 · function

```
void UInputDeviceProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

AST · строки 60–63

```
61 Пустое тело функции.
```

<a id="sym-1327502"></a>

## UInputDeviceProperty::ResetDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 65 · function

```
void UInputDeviceProperty::ResetDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset)
```

AST · строки 65–68

```
66 Пустое тело функции.
```

<a id="sym-1327503"></a>

## UColorInputDeviceProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 73 · function

```
void UColorInputDeviceProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

AST · строки 73–87

```
76 Если (const FDeviceColorData* Data = GetDeviceSpecificData<FDeviceColorData>(PlatformUser, DeviceId, DeviceOverrideData))
78   Записывает в InternalProperty.bEnable значение Data->bEnable
79   Записывает в InternalProperty.Color значение Data->LightColor
82 Иначе
84   Записывает в InternalProperty.bEnable значение ColorData.bEnable
85   Записывает в InternalProperty.Color значение ColorData.LightColor
```

<a id="sym-1327504"></a>

## UColorInputDeviceProperty::ResetDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 89 · function

```
void UColorInputDeviceProperty::ResetDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset)
```

AST · строки 89–105

```
91 Объявляет — bool bReset = ColorData.bResetAfterCompletion;
92 Если (const FDeviceColorData* Data = GetDeviceSpecificData<FDeviceColorData>(PlatformUser, DeviceId, DeviceOverrideData))
94   Записывает в bReset значение Data->bResetAfterCompletion
97 Обновляет bReset операцией |= с bForceReset
99 Если (bReset)
102   Записывает в InternalProperty.bEnable значение false
103   Вызывает ApplyDeviceProperty(PlatformUser, DeviceId)
```

<a id="sym-1327505"></a>

## UColorInputDeviceProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 107 · function

```
FInputDeviceProperty * UColorInputDeviceProperty::GetInternalDeviceProperty()
```

Применяет унарный оператор & к InternalProperty и возвращает результат.

AST · строки 107–110

```
109 Возвращает &InternalProperty
```

<a id="sym-1327506"></a>

## UColorInputDeviceCurveProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 115 · function

```
void UColorInputDeviceCurveProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

AST · строки 115–139

```
118 Если (const FDeviceColorCurveData* Data = GetDeviceSpecificData<FDeviceColorCurveData>(PlatformUser, DeviceId, DeviceOverrideData))
120   Записывает в InternalProperty.bEnable значение Data->bEnable
122   Если (ensure(Data->DeviceColorCurve))
124     Объявляет — FLinearColor CurveColor = Data->DeviceColorCurve->GetLinearColorValue(Duration);
125     Записывает в InternalProperty.Color значение CurveColor.ToFColorSRGB()
129 Иначе
131   Записывает в InternalProperty.bEnable значение ColorData.bEnable
133   Если (ensure(ColorData.DeviceColorCurve))
135     Объявляет — FLinearColor CurveColor = ColorData.DeviceColorCurve->GetLinearColorValue(Duration);
136     Записывает в InternalProperty.Color значение CurveColor.ToFColorSRGB()
```

<a id="sym-1327507"></a>

## UColorInputDeviceCurveProperty::ResetDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 141 · function

```
void UColorInputDeviceCurveProperty::ResetDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset)
```

AST · строки 141–157

```
143 Объявляет — bool bReset = ColorData.bResetAfterCompletion;
144 Если (const FDeviceColorCurveData* Data = GetDeviceSpecificData<FDeviceColorCurveData>(PlatformUser, DeviceId, DeviceOverrideData))
146   Записывает в bReset значение Data->bResetAfterCompletion
149 Обновляет bReset операцией |= с bForceReset
151 Если (bReset)
154   Записывает в InternalProperty.bEnable значение false
155   Вызывает ApplyDeviceProperty(PlatformUser, DeviceId)
```

<a id="sym-1327508"></a>

## UColorInputDeviceCurveProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 159 · function

```
FInputDeviceProperty * UColorInputDeviceCurveProperty::GetInternalDeviceProperty()
```

Применяет унарный оператор & к InternalProperty и возвращает результат.

AST · строки 159–162

```
161 Возвращает &InternalProperty
```

<a id="sym-1327509"></a>

## UColorInputDeviceCurveProperty::RecalculateDuration

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 164 · function

```
float UColorInputDeviceCurveProperty::RecalculateDuration()
```

AST · строки 164–192

```
166 Объявляет — float MinTime = 0.f;
167 Объявляет — float MaxTime = 0.f;
169 Если (ColorData.DeviceColorCurve)
171   Вызывает ColorData.DeviceColorCurve->GetTimeRange(MinTime, MaxTime)
175 Перебор — for (const TPair<FName, FDeviceColorCurveData>& Pair : DeviceOverrideData)
177   Если (Pair.Value.DeviceColorCurve)
179     Объявляет — float DeviceSpecificMinTime = 0.f;
180     Объявляет — float DeviceSpecificMaxTime = 0.f;
181     Вызывает Pair.Value.DeviceColorCurve->GetTimeRange(DeviceSpecificMinTime, DeviceSpecificMaxTime)
182     Если (DeviceSpecificMaxTime > MaxTime)
184       Записывает в MaxTime значение DeviceSpecificMaxTime
189 Записывает в PropertyDuration значение MaxTime
191 Возвращает PropertyDuration
```

<a id="sym-1327510"></a>

## UInputDeviceTriggerEffect::GetInternalDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 197 · function

```
FInputDeviceProperty * UInputDeviceTriggerEffect::GetInternalDeviceProperty()
```

Применяет унарный оператор & к ResetProperty и возвращает результат.

AST · строки 197–200

```
199 Возвращает &ResetProperty
```

<a id="sym-1327511"></a>

## UInputDeviceTriggerEffect::ResetDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 202 · function

```
void UInputDeviceTriggerEffect::ResetDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset)
```

AST · строки 202–210

```
204 Если (bForceReset || (BaseTriggerData.bResetUponCompletion && BaseTriggerData.AffectedTriggers != EInputDeviceTriggerMask::None))
207   Записывает в ResetProperty.AffectedTriggers значение BaseTriggerData.AffectedTriggers
208   Вызывает ApplyDeviceProperty_Internal(PlatformUser, DeviceId, &ResetProperty)
```

<a id="sym-1327512"></a>

## UInputDeviceTriggerEffect::ApplyDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 212 · function

```
void UInputDeviceTriggerEffect::ApplyDeviceProperty(const FPlatformUserId UserId,const FInputDeviceId DeviceId)
```

AST · строки 212–223

```
215 Если (BaseTriggerData.AffectedTriggers != EInputDeviceTriggerMask::None)
217   Вызывает Super::ApplyDeviceProperty(UserId, DeviceId)
219 Иначе
221   Вызывает UE_LOGF(LogInputDevices, Warning, "The Affected Triggers is set to none on '%ls', nothing will happen!", *GetFName().ToString())
```

<a id="sym-1327513"></a>

## UInputDeviceTriggerFeedbackProperty::UInputDeviceTriggerFeedbackProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 228 · function

```
UInputDeviceTriggerFeedbackProperty::UInputDeviceTriggerFeedbackProperty()
```

AST · строки 228–232

```
229 Инициализирует — : UInputDeviceTriggerEffect()
231 Записывает в InternalProperty.AffectedTriggers значение BaseTriggerData.AffectedTriggers
```

<a id="sym-1327514"></a>

## UInputDeviceTriggerFeedbackProperty::GetPositionValue

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 234 · function

```
int32 UInputDeviceTriggerFeedbackProperty::GetPositionValue(const FDeviceTriggerFeedbackData * Data,const float Duration) const
```

AST · строки 234–243

```
236 Если (ensure(Data->FeedbackPositionCurve))
238   Объявляет — int32 Pos = Data->FeedbackPositionCurve->GetFloatValue(Duration);
239   Возвращает FMath::Clamp(Pos, 0, UInputPlatformSettings::Get()->MaxTriggerFeedbackPosition)
242 Возвращает 0
```

<a id="sym-1327515"></a>

## UInputDeviceTriggerFeedbackProperty::GetStrengthValue

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 245 · function

```
int32 UInputDeviceTriggerFeedbackProperty::GetStrengthValue(const FDeviceTriggerFeedbackData * Data,const float Duration) const
```

AST · строки 245–254

```
247 Если (ensure(Data->FeedbackStrenghCurve))
249   Объявляет — int32 Strength = Data->FeedbackStrenghCurve->GetFloatValue(Duration);
250   Возвращает FMath::Clamp(Strength, 0, UInputPlatformSettings::Get()->MaxTriggerFeedbackStrength)
253 Возвращает 0
```

<a id="sym-1327516"></a>

## UInputDeviceTriggerFeedbackProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 256 · function

```
void UInputDeviceTriggerFeedbackProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

AST · строки 256–269

```
258 Записывает в InternalProperty.AffectedTriggers значение BaseTriggerData.AffectedTriggers
260 Объявляет — const FDeviceTriggerFeedbackData* DataToUse = &TriggerData;
262 Если (const FDeviceTriggerFeedbackData* OverrideData = GetDeviceSpecificData<FDeviceTriggerFeedbackData>(PlatformUser, DeviceId, DeviceOverrideData))
264   Записывает в DataToUse значение OverrideData
267 Записывает в InternalProperty.Position значение GetPositionValue(DataToUse, Duration)
268 Записывает в InternalProperty.Strengh значение GetStrengthValue(DataToUse, Duration)
```

<a id="sym-1327517"></a>

## UInputDeviceTriggerFeedbackProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 271 · function

```
FInputDeviceProperty * UInputDeviceTriggerFeedbackProperty::GetInternalDeviceProperty()
```

Применяет унарный оператор & к InternalProperty и возвращает результат.

AST · строки 271–274

```
273 Возвращает &InternalProperty
```

<a id="sym-1327518"></a>

## UInputDeviceTriggerFeedbackProperty::RecalculateDuration

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 276 · function

```
float UInputDeviceTriggerFeedbackProperty::RecalculateDuration()
```

AST · строки 276–306

```
279 Объявляет — float MinTime, MaxTime = 0.0f;
280 Если (TriggerData.FeedbackPositionCurve)
282   Вызывает TriggerData.FeedbackPositionCurve->GetTimeRange(MinTime, MaxTime)
285 Если (TriggerData.FeedbackStrenghCurve)
287   Вызывает TriggerData.FeedbackStrenghCurve->GetTimeRange(MinTime, MaxTime)
291 Перебор — for (const TPair<FName, FDeviceTriggerFeedbackData>& Pair : DeviceOverrideData)
293   Если (Pair.Value.FeedbackPositionCurve)
295     Вызывает Pair.Value.FeedbackPositionCurve->GetTimeRange(MinTime, MaxTime)
298   Если (Pair.Value.FeedbackStrenghCurve)
300     Вызывает Pair.Value.FeedbackStrenghCurve->GetTimeRange(MinTime, MaxTime)
304 Записывает в PropertyDuration значение MaxTime
305 Возвращает PropertyDuration
```

<a id="sym-1327519"></a>

## UInputDeviceTriggerResistanceProperty::UInputDeviceTriggerResistanceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 311 · function

```
UInputDeviceTriggerResistanceProperty::UInputDeviceTriggerResistanceProperty()
```

AST · строки 311–315

```
312 Инициализирует — : UInputDeviceTriggerEffect()
314 Записывает в PropertyDuration значение 1.0f
```

<a id="sym-1327520"></a>

## UInputDeviceTriggerResistanceProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 317 · function

```
void UInputDeviceTriggerResistanceProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

AST · строки 317–335

```
319 Записывает в InternalProperty.AffectedTriggers значение BaseTriggerData.AffectedTriggers
321 Если (const FDeviceTriggerTriggerResistanceData* Data = GetDeviceSpecificData<FDeviceTriggerTriggerResistanceData>(PlatformUser, DeviceId, DeviceOverrideData))
323   Записывает в InternalProperty.StartPosition значение Data->StartPosition
324   Записывает в InternalProperty.StartStrengh значение Data->StartStrengh
325   Записывает в InternalProperty.EndPosition значение Data->EndPosition
326   Записывает в InternalProperty.EndStrengh значение Data->EndStrengh
328 Иначе
330   Записывает в InternalProperty.StartPosition значение TriggerData.StartPosition
331   Записывает в InternalProperty.StartStrengh значение TriggerData.StartStrengh
332   Записывает в InternalProperty.EndPosition значение TriggerData.EndPosition
333   Записывает в InternalProperty.EndStrengh значение TriggerData.EndStrengh
```

<a id="sym-1327521"></a>

## UInputDeviceTriggerResistanceProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 337 · function

```
FInputDeviceProperty * UInputDeviceTriggerResistanceProperty::GetInternalDeviceProperty()
```

Применяет унарный оператор & к InternalProperty и возвращает результат.

AST · строки 337–340

```
339 Возвращает &InternalProperty
```

<a id="sym-1327522"></a>

## UInputDeviceTriggerVibrationProperty::UInputDeviceTriggerVibrationProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 346 · function

```
UInputDeviceTriggerVibrationProperty::UInputDeviceTriggerVibrationProperty()
```

AST · строки 346–350

```
347 Инициализирует — : UInputDeviceTriggerEffect()
349 Записывает в PropertyDuration значение 1.0f
```

<a id="sym-1327523"></a>

## UInputDeviceTriggerVibrationProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 352 · function

```
void UInputDeviceTriggerVibrationProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

AST · строки 352–365

```
354 Объявляет — const FDeviceTriggerTriggerVibrationData* DataToUse = &TriggerData;
356 Если (const FDeviceTriggerTriggerVibrationData* OverrideData = GetDeviceSpecificData<FDeviceTriggerTriggerVibrationData>(PlatformUser, DeviceId, DeviceOverrideData))
358   Записывает в DataToUse значение OverrideData
361 Записывает в InternalProperty.AffectedTriggers значение BaseTriggerData.AffectedTriggers
362 Записывает в InternalProperty.TriggerPosition значение GetTriggerPositionValue(DataToUse, Duration)
363 Записывает в InternalProperty.VibrationFrequency значение GetVibrationFrequencyValue(DataToUse, Duration)
364 Записывает в InternalProperty.VibrationAmplitude значение GetVibrationAmplitudeValue(DataToUse, Duration)
```

<a id="sym-1327524"></a>

## UInputDeviceTriggerVibrationProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 367 · function

```
FInputDeviceProperty * UInputDeviceTriggerVibrationProperty::GetInternalDeviceProperty()
```

Применяет унарный оператор & к InternalProperty и возвращает результат.

AST · строки 367–370

```
369 Возвращает &InternalProperty
```

<a id="sym-1327525"></a>

## UInputDeviceTriggerVibrationProperty::RecalculateDuration

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 372 · function

```
float UInputDeviceTriggerVibrationProperty::RecalculateDuration()
```

AST · строки 372–403

```
375 Объявляет — float MaxTime = 0.0f;
377 Объявляет — auto EvaluateMaxTime = [&MaxTime](TObjectPtr<UCurveFloat> InCurve) { float MinCurveTime, MaxCurveTime = 0.0f; if (InCurve) { InCurve->GetTimeRange(MinCurveTime, MaxCurveTime); if (MaxCurveTime > MaxTime) { MaxTime = MaxCurveTime; } } };
390 Вызывает EvaluateMaxTime(TriggerData.TriggerPositionCurve)
391 Вызывает EvaluateMaxTime(TriggerData.VibrationFrequencyCurve)
392 Вызывает EvaluateMaxTime(TriggerData.VibrationAmplitudeCurve)
394 Перебор — for (const TPair<FName, FDeviceTriggerTriggerVibrationData>& Pair : DeviceOverrideData)
396   Вызывает EvaluateMaxTime(Pair.Value.TriggerPositionCurve)
397   Вызывает EvaluateMaxTime(Pair.Value.VibrationFrequencyCurve)
398   Вызывает EvaluateMaxTime(Pair.Value.VibrationAmplitudeCurve)
401 Записывает в PropertyDuration значение MaxTime
402 Возвращает PropertyDuration
```

<a id="sym-1327526"></a>

## UInputDeviceTriggerVibrationProperty::RecalculateDuration::__anon14c2b33c0102

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 378 · function

```
UInputDeviceTriggerVibrationProperty::RecalculateDuration::__anon14c2b33c0102(TObjectPtr<UCurveFloat> InCurve)
```

Лямбда AST · строки 378–388

```
377 Захват лямбды — [&MaxTime]
379 Объявляет — float MinCurveTime, MaxCurveTime = 0.0f;
380 Если (InCurve)
382   Вызывает InCurve->GetTimeRange(MinCurveTime, MaxCurveTime)
383   Если (MaxCurveTime > MaxTime)
385     Записывает в MaxTime значение MaxCurveTime
```

<a id="sym-1327527"></a>

## UInputDeviceTriggerVibrationProperty::GetTriggerPositionValue

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 405 · function

```
int32 UInputDeviceTriggerVibrationProperty::GetTriggerPositionValue(const FDeviceTriggerTriggerVibrationData * Data,const float Duration) const
```

AST · строки 405–414

```
407 Если (ensure(Data->TriggerPositionCurve))
409   Объявляет — int32 Strength = Data->TriggerPositionCurve->GetFloatValue(Duration);
410   Возвращает FMath::Clamp(Strength, 0, UInputPlatformSettings::Get()->MaxTriggerVibrationTriggerPosition)
413 Возвращает 0
```

<a id="sym-1327528"></a>

## UInputDeviceTriggerVibrationProperty::GetVibrationFrequencyValue

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 416 · function

```
int32 UInputDeviceTriggerVibrationProperty::GetVibrationFrequencyValue(const FDeviceTriggerTriggerVibrationData * Data,const float Duration) const
```

AST · строки 416–425

```
418 Если (ensure(Data->VibrationFrequencyCurve))
420   Объявляет — int32 Strength = Data->VibrationFrequencyCurve->GetFloatValue(Duration);
421   Возвращает FMath::Clamp(Strength, 0, UInputPlatformSettings::Get()->MaxTriggerVibrationFrequency)
424 Возвращает 0
```

<a id="sym-1327529"></a>

## UInputDeviceTriggerVibrationProperty::GetVibrationAmplitudeValue

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 427 · function

```
int32 UInputDeviceTriggerVibrationProperty::GetVibrationAmplitudeValue(const FDeviceTriggerTriggerVibrationData * Data,const float Duration) const
```

AST · строки 427–436

```
429 Если (ensure(Data->VibrationAmplitudeCurve))
431   Объявляет — int32 Strength = Data->VibrationAmplitudeCurve->GetFloatValue(Duration);
432   Возвращает FMath::Clamp(Strength, 0, UInputPlatformSettings::Get()->MaxTriggerVibrationAmplitude)
435 Возвращает 0
```

<a id="sym-1327530"></a>

## FAudioBasedVibrationData::FAudioBasedVibrationData

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 446 · function

```
FAudioBasedVibrationData::FAudioBasedVibrationData()
```

AST · строки 446–449

```
447 Инициализирует — : Sound(nullptr)
448 Пустое тело функции.
```

<a id="sym-1327531"></a>

## UInputDeviceAudioBasedVibrationProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 451 · function

```
void UInputDeviceAudioBasedVibrationProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

AST · строки 451–454

```
452 Пустое тело функции.
```

<a id="sym-1327532"></a>

## UInputDeviceAudioBasedVibrationProperty::ApplyDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 456 · function

```
void UInputDeviceAudioBasedVibrationProperty::ApplyDeviceProperty(const FPlatformUserId UserId,const FInputDeviceId DeviceId)
```

AST · строки 456–471

```
459 Если (const FAudioBasedVibrationData* DataToUse = GetRelevantData(UserId, DeviceId))
461   Если (DataToUse->Sound)
464     Если (APlayerController* PC = UInputDeviceLibrary::GetPlayerControllerFromPlatformUser(UserId))
467       Вызывает PC->ClientPlaySound(DataToUse->Sound)
```

<a id="sym-1327533"></a>

## UInputDeviceAudioBasedVibrationProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 473 · function

```
FInputDeviceProperty * UInputDeviceAudioBasedVibrationProperty::GetInternalDeviceProperty()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 473–476

```
475 Возвращает nullptr
```

<a id="sym-1327534"></a>

## UInputDeviceAudioBasedVibrationProperty::RecalculateDuration

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 478 · function

```
float UInputDeviceAudioBasedVibrationProperty::RecalculateDuration()
```

AST · строки 478–482

```
481 Возвращает 0.0f
```

<a id="sym-1327535"></a>

## UInputDeviceAudioBasedVibrationProperty::GetRelevantData

Source/Runtime/Engine/Private/GameFramework/InputDeviceProperties.cpp, строка 484 · function

```
const FAudioBasedVibrationData * UInputDeviceAudioBasedVibrationProperty::GetRelevantData(const FPlatformUserId UserId,const FInputDeviceId DeviceId) const
```

AST · строки 484–493

```
486 Объявляет — const FAudioBasedVibrationData* DataToUse = &Data;
488 Если (const FAudioBasedVibrationData* OverrideData = GetDeviceSpecificData<FAudioBasedVibrationData>(UserId, DeviceId, DeviceOverrideData))
490   Записывает в DataToUse значение OverrideData
492 Возвращает DataToUse
```

<a id="sym-1327536"></a>

## FInputDevicePropertyHandle::FInputDevicePropertyHandle

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 12 · function

```
FInputDevicePropertyHandle::FInputDevicePropertyHandle()
```

AST · строки 12–16

```
13 Инициализирует — : InternalId(0)
14 Пустое тело функции.
```

<a id="sym-1327537"></a>

## FInputDevicePropertyHandle::FInputDevicePropertyHandle

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 18 · function

```
FInputDevicePropertyHandle::FInputDevicePropertyHandle(uint32 InInternalID)
```

AST · строки 18–22

```
19 Инициализирует — : InternalId(InInternalID)
20 Пустое тело функции.
```

<a id="sym-1327538"></a>

## FInputDevicePropertyHandle::operator ==

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 24 · function

```
bool FInputDevicePropertyHandle::operator ==(const FInputDevicePropertyHandle & Other) const
```

Результат определяет оператор == для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 24–27

```
26 Возвращает InternalId == Other.InternalId
```

<a id="sym-1327539"></a>

## FInputDevicePropertyHandle::operator !=

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 29 · function

```
bool FInputDevicePropertyHandle::operator !=(const FInputDevicePropertyHandle & Other) const
```

Результат определяет оператор != для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 29–32

```
31 Возвращает InternalId != Other.InternalId
```

<a id="sym-1327540"></a>

## FInputDevicePropertyHandle::GetTypeHash

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 34 · function

```
uint32 FInputDevicePropertyHandle::GetTypeHash() const
```

AST · строки 34–37

```
36 Возвращает ::GetTypeHash(InternalId)
```

<a id="sym-1327541"></a>

## GetTypeHash

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 39 · function

```
uint32 GetTypeHash(const FInputDevicePropertyHandle & InHandle)
```

Возвращает результат InHandle.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает InHandle.GetTypeHash()
```

<a id="sym-1327542"></a>

## FInputDevicePropertyHandle::ToString

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 44 · function

```
FString FInputDevicePropertyHandle::ToString() const
```

AST · строки 44–47

```
46 Возвращает IsValid() ? FString::FromInt(InternalId) : TEXT("Invalid")
```

<a id="sym-1327543"></a>

## FInputDevicePropertyHandle::IsValid

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 49 · function

```
bool FInputDevicePropertyHandle::IsValid() const
```

Результат определяет оператор != для левого операнда InternalId и правого операнда FInputDevicePropertyHandle::InvalidHandle.InternalId.

AST · строки 49–52

```
51 Возвращает InternalId != FInputDevicePropertyHandle::InvalidHandle.InternalId
```

<a id="sym-1327544"></a>

## FInputDevicePropertyHandle::AcquireValidHandle

Source/Runtime/Engine/Private/GameFramework/InputDevicePropertyHandle.cpp, строка 54 · function

```
FInputDevicePropertyHandle FInputDevicePropertyHandle::AcquireValidHandle()
```

AST · строки 54–60

```
57 Объявляет — static uint32 GHandleIndex = 1;
59 Возвращает FInputDevicePropertyHandle(++GHandleIndex)
```

<a id="sym-1327545"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogInputDeviceProperties)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1327546"></a>

## FInputDeviceSubsystemProcessor::UpdateLatestDevice

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 44 · function

```
void FInputDeviceSubsystemProcessor::UpdateLatestDevice(const FKey Key,const FInputDeviceId InDeviceId)
```

AST · строки 44–82

```
46 Ветка препроцессора — #if WITH_EDITOR
51   Если (GIntraFrameDebuggingGameThread)
53     Завершает вызов без значения
57 Если (UInputDeviceSubsystem* SubSystem = UInputDeviceSubsystem::Get())
59   Если (const TOptional<FInputDeviceDescriptor> Desc = FInputDeviceRegistry::FindDescriptor(InDeviceId))
61     Если (const FHardwareDeviceIdentifier* Hardware = UInputPlatformSettings::Get()->GetHardwareDeviceForClassName(Desc->HardwareDeviceIdentifier))
63       Вызывает SubSystem->SetMostRecentlyUsedHardwareDevice(InDeviceId, *Hardware)
66     Иначе
68       Вызывает SubSystem->SetMostRecentlyUsedHardwareDevice(InDeviceId, { Desc->InputDeviceName, Desc->HardwareDeviceIdentifier })
72   Иначе
72     Если (!Key.IsGamepadKey())
75       Объявляет — const FHardwareDeviceIdentifier ExistingDevice = SubSystem->GetInputDeviceHardwareIdentifier(InDeviceId);
76       Если (ExistingDevice == FHardwareDeviceIdentifier::Invalid)
78         Вызывает SubSystem->SetMostRecentlyUsedHardwareDevice(InDeviceId, FHardwareDeviceIdentifier::DefaultKeyboardAndMouse)
```

<a id="sym-1327547"></a>

## FInputDeviceSubsystemProcessor::Tick

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 87 · function

```
void FInputDeviceSubsystemProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1327548"></a>

## FInputDeviceSubsystemProcessor::HandleKeyDownEvent

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 89 · function

```
bool FInputDeviceSubsystemProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InEvent)
```

AST · строки 89–93

```
91 Вызывает UpdateLatestDevice(InEvent.GetKey(), InEvent.GetInputDeviceId())
92 Возвращает false
```

<a id="sym-1327549"></a>

## FInputDeviceSubsystemProcessor::HandleAnalogInputEvent

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 95 · function

```
bool FInputDeviceSubsystemProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InEvent)
```

AST · строки 95–103

```
97 Если (!FMath::IsNearlyZero(InEvent.GetAnalogValue(), UE_KINDA_SMALL_NUMBER))
99   Вызывает UpdateLatestDevice(InEvent.GetKey(), InEvent.GetInputDeviceId())
102 Возвращает false
```

<a id="sym-1327550"></a>

## FInputDeviceSubsystemProcessor::HandleMouseMoveEvent

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 105 · function

```
bool FInputDeviceSubsystemProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & InEvent)
```

AST · строки 105–114

```
108 Если (!InEvent.GetCursorDelta().IsNearlyZero())
110   Вызывает UpdateLatestDevice(InEvent.GetEffectingButton(), InEvent.GetInputDeviceId())
113 Возвращает false
```

<a id="sym-1327551"></a>

## FInputDeviceSubsystemProcessor::HandleMouseButtonDownEvent

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 116 · function

```
bool FInputDeviceSubsystemProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & InEvent)
```

AST · строки 116–120

```
118 Вызывает UpdateLatestDevice(InEvent.GetEffectingButton(), InEvent.GetInputDeviceId())
119 Возвращает false
```

<a id="sym-1327552"></a>

## FInputDeviceSubsystemProcessor::HandleMouseButtonDoubleClickEvent

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 122 · function

```
bool FInputDeviceSubsystemProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & InEvent)
```

AST · строки 122–126

```
124 Вызывает UpdateLatestDevice(InEvent.GetEffectingButton(), InEvent.GetInputDeviceId())
125 Возвращает false
```

<a id="sym-1327553"></a>

## FInputDeviceSubsystemProcessor::HandleMouseWheelOrGestureEvent

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 128 · function

```
bool FInputDeviceSubsystemProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InEvent,const FPointerEvent * InGestureEvent)
```

AST · строки 128–132

```
130 Вызывает UpdateLatestDevice(InEvent.GetEffectingButton(), InEvent.GetInputDeviceId())
131 Возвращает false
```

<a id="sym-1327554"></a>

## FActiveDeviceProperty::FActiveDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 138 · function

```
FActiveDeviceProperty::FActiveDeviceProperty()
```

AST · строки 138–148

```
139 Инициализирует — : Property(nullptr) , EvaluatedDuration(0.0) , PlatformUser(PLATFORMUSERID_NONE) , DeviceId(INPUTDEVICEID_NONE) , PropertyHandle(FInputDevicePropertyHandle::InvalidHandle) , bLooping(false) , bIgnoreTimeDilation(false) , bPlayWhilePaused(false) , bHasBeenAppliedAtLeastOnce(false)
148 Пустое тело функции.
```

<a id="sym-1327555"></a>

## GetTypeHash

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 150 · function

```
uint32 GetTypeHash(const FActiveDeviceProperty & InProp)
```

Возвращает результат InProp.PropertyHandle.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает InProp.PropertyHandle.GetTypeHash()
```

<a id="sym-1327556"></a>

## operator ==

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 155 · function

```
bool operator ==(const FActiveDeviceProperty & ActiveProp,const FInputDevicePropertyHandle & Handle)
```

Результат определяет оператор == для левого операнда ActiveProp.PropertyHandle и правого операнда Handle.

AST · строки 155–158

```
157 Возвращает ActiveProp.PropertyHandle == Handle
```

<a id="sym-1327557"></a>

## operator !=

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 160 · function

```
bool operator !=(const FActiveDeviceProperty & ActiveProp,const FInputDevicePropertyHandle & Handle)
```

Результат определяет оператор != для левого операнда ActiveProp.PropertyHandle и правого операнда Handle.

AST · строки 160–163

```
162 Возвращает ActiveProp.PropertyHandle != Handle
```

<a id="sym-1327558"></a>

## FActiveDeviceProperty::operator ==

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 166 · function

```
bool FActiveDeviceProperty::operator ==(const FActiveDeviceProperty & Other) const
```

Результат определяет оператор == для левого операнда PropertyHandle и правого операнда Other.PropertyHandle.

AST · строки 166–169

```
168 Возвращает PropertyHandle == Other.PropertyHandle
```

<a id="sym-1327559"></a>

## FActiveDeviceProperty::operator !=

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 171 · function

```
bool FActiveDeviceProperty::operator !=(const FActiveDeviceProperty & Other) const
```

Результат определяет оператор != для левого операнда PropertyHandle и правого операнда Other.PropertyHandle.

AST · строки 171–174

```
173 Возвращает PropertyHandle != Other.PropertyHandle
```

<a id="sym-1327560"></a>

## FActivateDevicePropertyParams::FActivateDevicePropertyParams

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 179 · function

```
FActivateDevicePropertyParams::FActivateDevicePropertyParams()
```

AST · строки 179–189

```
180 Инициализирует — : UserId(FSlateApplicationBase::SlateAppPrimaryPlatformUser) // Set this Device Id to NONE by default. The subsystem will detect this being invalid and fall back // to the default device for the given platform user. This will let the default behavior of the system be // consistent, while still allowing for setting specific input devices if desired. , DeviceId(INPUTDEVICEID_NONE) , bLooping(false) , bIgnoreTimeDilation(false) , bPlayWhilePaused(false)
188 Пустое тело функции.
```

<a id="sym-1327561"></a>

## UInputDeviceSubsystem::Get

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 194 · function

```
UInputDeviceSubsystem * UInputDeviceSubsystem::Get()
```

AST · строки 194–197

```
196 Возвращает GEngine ? GEngine->GetEngineSubsystem<UInputDeviceSubsystem>() : nullptr
```

<a id="sym-1327562"></a>

## UInputDeviceSubsystem::Initialize

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 199 · function

```
void UInputDeviceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 199–224

```
201 Вызывает Super::Initialize(Collection)
204 Вызывает check(FSlateApplication::IsInitialized())
206 Записывает в InputPreprocessor значение MakeShared<FInputDeviceSubsystemProcessor>()
207 Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputPreprocessor, EInputPreProcessorType::Engine)
209 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceHardwareInfoAvailable().AddUObject(this, &UInputDeviceSubsystem::HandleDeviceConnectionChange)
216 Вызывает FInputDeviceRegistry::OnInputDeviceDescriptorChanged().AddUObject(this, &UInputDeviceSubsystem::HandleInputDeviceDescriptorChanged)
218 Ветка препроцессора — #if WITH_EDITOR
219   Вызывает FEditorDelegates::PreBeginPIE.AddUObject(this, &UInputDeviceSubsystem::OnPrePIEStarted)
220   Вызывает FEditorDelegates::PausePIE.AddUObject(this, &UInputDeviceSubsystem::OnPIEPaused)
221   Вызывает FEditorDelegates::ResumePIE.AddUObject(this, &UInputDeviceSubsystem::OnPIEResumed)
222   Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UInputDeviceSubsystem::OnPIEStopped)
```

<a id="sym-1327563"></a>

## UInputDeviceSubsystem::Deinitialize

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 226 · function

```
void UInputDeviceSubsystem::Deinitialize()
```

AST · строки 226–238

```
228 Вызывает Super::Deinitialize()
230 Если (FSlateApplication::IsInitialized())
232   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputPreprocessor)
234 Вызывает InputPreprocessor.Reset()
236 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceHardwareInfoAvailable().RemoveAll(this)
237 Вызывает FInputDeviceRegistry::OnInputDeviceDescriptorChanged().RemoveAll(this)
```

<a id="sym-1327564"></a>

## UInputDeviceSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 240 · function

```
bool UInputDeviceSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 240–252

```
243 Если (!FSlateApplication::IsInitialized() || // Commandlets and servers have no use for this subsystem IsRunningCommandlet() || IsRunningDedicatedServer())
248   Возвращает false
251 Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-1327565"></a>

## UInputDeviceSubsystem::GetTickableGameObjectWorld

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 254 · function

```
UWorld * UInputDeviceSubsystem::GetTickableGameObjectWorld() const
```

AST · строки 254–286

```
257 Объявляет — UWorld* World = GetWorld();
262 Если (!World && GEngine)
264   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
266     Объявляет — UWorld* ThisWorld = Context.World();
267     Если (!ThisWorld)
269       Переходит к следующей итерации — continue;
272     Иначе
272       Если (Context.WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Game)
274         Записывает в World значение ThisWorld
275         Выходит из ближайшего цикла или switch — break;
278       Иначе
278         Если (Context.WorldType == EWorldType::Editor)
280           Записывает в World значение ThisWorld
285 Возвращает World
```

<a id="sym-1327566"></a>

## UInputDeviceSubsystem::GetTickableTickType

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 288 · function

```
ETickableTickType UInputDeviceSubsystem::GetTickableTickType() const
```

AST · строки 288–291

```
290 Возвращает (IsTemplate() ? ETickableTickType::Never : ETickableTickType::Conditional)
```

<a id="sym-1327567"></a>

## UInputDeviceSubsystem::IsTickable

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 293 · function

```
bool UInputDeviceSubsystem::IsTickable() const
```

AST · строки 293–306

```
296 Объявляет — const bool bWantsTick = !ActiveProperties.IsEmpty() || !PropertiesPendingRemoval.IsEmpty();
297 Ветка препроцессора — #if WITH_EDITOR
299   Если (GEditor && (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld))
301     Возвращает bIsPIEPlaying && bWantsTick
305 Возвращает bWantsTick
```

<a id="sym-1327568"></a>

## UInputDeviceSubsystem::IsTickableInEditor

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 308 · function

```
bool UInputDeviceSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 308–312

```
311 Возвращает true
```

<a id="sym-1327569"></a>

## UInputDeviceSubsystem::GetStatId

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 314 · function

```
TStatId UInputDeviceSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UInputDeviceSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UInputDeviceSubsystem, STATGROUP_Tickables)
```

<a id="sym-1327570"></a>

## UInputDeviceSubsystem::Tick

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 319 · function

```
void UInputDeviceSubsystem::Tick(float InDeltaTime)
```

AST · строки 319–382

```
322 Объявляет — const double NonDialatedDeltaTime = FApp::GetDeltaTime();
324 Объявляет — const UWorld* World = GetTickableGameObjectWorld();
325 Объявляет — const bool bIsGamePaused = World ? World->IsPaused() : false;
327 Цикл — for (auto It = ActiveProperties.CreateIterator(); It; ++It)
329   Объявляет — FActiveDeviceProperty& ActiveProp = *It;
330   Если (!ActiveProp.Property.IsValid())
334     Вызывает It.RemoveCurrent()
335     Вызывает PropertiesPendingRemoval.Remove(ActiveProp.PropertyHandle)
336     Переходит к следующей итерации — continue;
339   Если (PropertiesPendingRemoval.Contains(ActiveProp.PropertyHandle))
341     Вызывает ActiveProp.Property->ResetDeviceProperty(ActiveProp.PlatformUser, ActiveProp.DeviceId)
342     Вызывает It.RemoveCurrent()
343     Вызывает PropertiesPendingRemoval.Remove(ActiveProp.PropertyHandle)
344     Переходит к следующей итерации — continue;
349   Если (bIsGamePaused && !ActiveProp.bPlayWhilePaused)
351     Переходит к следующей итерации — continue;
354   Объявляет — const double DeltaTime = ActiveProp.bIgnoreTimeDilation ? NonDialatedDeltaTime : static_cast<double>(InDeltaTime);
357   Обновляет ActiveProp.EvaluatedDuration операцией += с DeltaTime
361   Если (!ActiveProp.bLooping && ActiveProp.EvaluatedDuration > ActiveProp.Property->GetDuration() && ActiveProp.bHasBeenAppliedAtLeastOnce)
363     Вызывает ActiveProp.Property->ResetDeviceProperty(ActiveProp.PlatformUser, ActiveProp.DeviceId)
364     Вызывает PropertiesPendingRemoval.Remove(ActiveProp.PropertyHandle)
365     Вызывает It.RemoveCurrent()
366     Переходит к следующей итерации — continue;
369   Иначе
371     Вызывает ActiveProp.Property->EvaluateDeviceProperty(ActiveProp.PlatformUser, ActiveProp.DeviceId, DeltaTime, ActiveProp.EvaluatedDuration)
372     Вызывает ActiveProp.Property->ApplyDeviceProperty(ActiveProp.PlatformUser, ActiveProp.DeviceId)
375     Записывает в ActiveProp.bHasBeenAppliedAtLeastOnce значение true
381 Вызывает PropertiesPendingRemoval.Empty()
```

<a id="sym-1327571"></a>

## UInputDeviceSubsystem::ActivateDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 384 · function

```
FInputDevicePropertyHandle UInputDeviceSubsystem::ActivateDeviceProperty(UInputDeviceProperty * Property,const FActivateDevicePropertyParams & Params)
```

AST · строки 384–442

```
386 Если (!Property)
388   Вызывает UE_LOGF(LogInputDeviceProperties, Error, "Invalid Property passed into ActivateDeviceProperty! Nothing will happen.")
389   Возвращает FInputDevicePropertyHandle::InvalidHandle
392 Если (!Params.UserId.IsValid())
394   Вызывает UE_LOGF(LogInputDeviceProperties, Error, "Invalid Platform User Id '%d' given to ActivateDeviceProperty! Nothing will happen.", Params.UserId.GetInternalId())
395   Возвращает FInputDevicePropertyHandle::InvalidHandle
398 Объявляет — FInputDevicePropertyHandle OutHandle = FInputDevicePropertyHandle::AcquireValidHandle();
400 Если (ensureMsgf(OutHandle.IsValid(), TEXT("Unable to acquire a valid input device property handle! The input device property cannot be activated")))
402   Объявляет — FActiveDeviceProperty ActiveProp = {};
403   Записывает в ActiveProp.Property значение Property
404   Записывает в ActiveProp.PlatformUser значение Params.UserId
407   Записывает в ActiveProp.DeviceId значение Params.DeviceId.IsValid() ? Params.DeviceId : IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(Params.UserId)
410   Записывает в ActiveProp.PropertyHandle значение OutHandle
411   Записывает в ActiveProp.bLooping значение Params.bLooping
412   Записывает в ActiveProp.bIgnoreTimeDilation значение Params.bIgnoreTimeDilation
413   Записывает в ActiveProp.bPlayWhilePaused значение Params.bPlayWhilePaused
416   Вызывает ActiveProperties.Add(ActiveProp)
418   Ветка препроцессора — #if WITH_EDITORONLY_DATA
421     Если (bIsPIEPlaying)
423       Объявляет — const bool bAlreadyHasResetData = PropertyClassesRequiringReset.ContainsByPredicate([&ActiveProp](const FResetPIEData& Data) { return Data.DeviceId == ActiveProp.DeviceId && Data.UserId == ActiveProp.PlatformUser && Data.ClassToReset == ActiveProp.Property->GetClass(); });
429       Если (!bAlreadyHasResetData)
431         Объявляет — FResetPIEData ResetData = {};
432         Записывает в ResetData.ClassToReset значение ActiveProp.Property->GetClass()
433         Записывает в ResetData.DeviceId значение ActiveProp.DeviceId
434         Записывает в ResetData.UserId значение ActiveProp.PlatformUser
435         Вызывает PropertyClassesRequiringReset.Emplace(ResetData)
441 Возвращает OutHandle
```

<a id="sym-1327572"></a>

## UInputDeviceSubsystem::ActivateDeviceProperty::__anon8705147e0102

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 425 · function

```
UInputDeviceSubsystem::ActivateDeviceProperty::__anon8705147e0102(const FResetPIEData& Data)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [&ActiveProp]
426 Возвращает Data.DeviceId == ActiveProp.DeviceId && Data.UserId == ActiveProp.PlatformUser && Data.ClassToReset == ActiveProp.Property->GetClass()
```

<a id="sym-1327573"></a>

## UInputDeviceSubsystem::ActivateDevicePropertyOfClass

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 444 · function

```
FInputDevicePropertyHandle UInputDeviceSubsystem::ActivateDevicePropertyOfClass(TSubclassOf<UInputDeviceProperty> PropertyClass,const FActivateDevicePropertyParams & Params)
```

AST · строки 444–454

```
446 Если (!PropertyClass)
448   Вызывает UE_LOGF(LogInputDeviceProperties, Error, "Invalid PropertyClass passed into ActivateDeviceProperty! Nothing will happen.")
449   Возвращает FInputDevicePropertyHandle::InvalidHandle
453 Возвращает ActivateDeviceProperty(NewObject<UInputDeviceProperty>(/* Outer = */ this, /* Class */ PropertyClass), Params)
```

<a id="sym-1327574"></a>

## UInputDeviceSubsystem::GetActiveDeviceProperty

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 456 · function

```
UInputDeviceProperty * UInputDeviceSubsystem::GetActiveDeviceProperty(const FInputDevicePropertyHandle Handle) const
```

AST · строки 456–470

```
459 Если (!PropertiesPendingRemoval.Contains(Handle))
463   Если (const FActiveDeviceProperty* ExistingProp = ActiveProperties.FindByHash(Handle.GetTypeHash(), Handle))
465     Возвращает ExistingProp->Property.Get()
469 Возвращает nullptr
```

<a id="sym-1327575"></a>

## UInputDeviceSubsystem::IsPropertyActive

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 472 · function

```
bool UInputDeviceSubsystem::IsPropertyActive(const FInputDevicePropertyHandle Handle) const
```

AST · строки 472–475

```
474 Возвращает ActiveProperties.ContainsByHash(Handle.GetTypeHash(), Handle) && !PropertiesPendingRemoval.Contains(Handle)
```

<a id="sym-1327576"></a>

## UInputDeviceSubsystem::RemoveDevicePropertyByHandle

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 477 · function

```
void UInputDeviceSubsystem::RemoveDevicePropertyByHandle(const FInputDevicePropertyHandle HandleToRemove)
```

Передаёт управление PropertiesPendingRemoval.Add с аргументами HandleToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает PropertiesPendingRemoval.Add(HandleToRemove)
```

<a id="sym-1327577"></a>

## UInputDeviceSubsystem::RemoveDevicePropertyHandles

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 482 · function

```
void UInputDeviceSubsystem::RemoveDevicePropertyHandles(const TSet<FInputDevicePropertyHandle> & HandlesToRemove)
```

AST · строки 482–492

```
484 Если (!HandlesToRemove.IsEmpty())
486   Вызывает PropertiesPendingRemoval.Append(HandlesToRemove)
488 Иначе
490   Вызывает UE_LOGF(LogInputDeviceProperties, Warning, "Provided an empty set of handles to remove. Nothing will happen.")
```

<a id="sym-1327578"></a>

## UInputDeviceSubsystem::RemoveAllDeviceProperties

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 494 · function

```
void UInputDeviceSubsystem::RemoveAllDeviceProperties()
```

AST · строки 494–506

```
496 Перебор — for (FActiveDeviceProperty& ActiveProperty : ActiveProperties)
498   Если (ActiveProperty.Property.IsValid())
500     Вызывает ActiveProperty.Property->ResetDeviceProperty(ActiveProperty.PlatformUser, ActiveProperty.DeviceId)
504 Вызывает ActiveProperties.Empty()
505 Вызывает PropertiesPendingRemoval.Empty()
```

<a id="sym-1327579"></a>

## UInputDeviceSubsystem::GetMostRecentlyUsedHardwareDevice

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 508 · function

```
FHardwareDeviceIdentifier UInputDeviceSubsystem::GetMostRecentlyUsedHardwareDevice(const FPlatformUserId InUserId) const
```

AST · строки 508–519

```
510 Если (const FLatestInputDeviceData* FoundDevice = LatestUserDeviceIdentifiers.Find(InUserId))
512   Если (const FHardwareDeviceIdentifier* ExistingDeviceId = LatestInputDeviceIdentifiers.Find(FoundDevice->LatestDeviceId))
514     Возвращает *ExistingDeviceId
518 Возвращает FHardwareDeviceIdentifier::Invalid
```

<a id="sym-1327580"></a>

## UInputDeviceSubsystem::GetMostRecentlyUsedInputDeviceId

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 521 · function

```
FInputDeviceId UInputDeviceSubsystem::GetMostRecentlyUsedInputDeviceId(const FPlatformUserId InUserId,const EHardwareDevicePrimaryType OfType) const
```

AST · строки 521–539

```
523 Если (const FLatestInputDeviceData* FoundDevice = LatestUserDeviceIdentifiers.Find(InUserId))
526   Если (OfType == EHardwareDevicePrimaryType::Unspecified)
528     Возвращает FoundDevice->LatestDeviceId
532   Если (const FInputDeviceId* FoundDeviceOfType = FoundDevice->LatestDevices.Find(OfType))
534     Возвращает *FoundDeviceOfType
538 Возвращает INPUTDEVICEID_NONE
```

<a id="sym-1327581"></a>

## UInputDeviceSubsystem::GetLatestDeviceOfType

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 541 · function

```
FInputDeviceId UInputDeviceSubsystem::GetLatestDeviceOfType(const FPlatformUserId InUserId,const EHardwareDevicePrimaryType OfType) const
```

AST · строки 541–561

```
551 Если (const FLatestInputDeviceData* FoundDevice = LatestUserDeviceIdentifiers.Find(InUserId))
554   Если (const FInputDeviceId* FoundDeviceOfType = FoundDevice->LatestDevices.Find(OfType))
556     Возвращает *FoundDeviceOfType
560 Возвращает INPUTDEVICEID_NONE
```

<a id="sym-1327582"></a>

## UInputDeviceSubsystem::GetInputDeviceHardwareIdentifier

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 563 · function

```
FHardwareDeviceIdentifier UInputDeviceSubsystem::GetInputDeviceHardwareIdentifier(const FInputDeviceId InputDevice) const
```

AST · строки 563–571

```
565 Если (const FHardwareDeviceIdentifier* FoundDevice = LatestInputDeviceIdentifiers.Find(InputDevice))
567   Возвращает *FoundDevice
570 Возвращает FHardwareDeviceIdentifier::Invalid
```

<a id="sym-1327583"></a>

## UInputDeviceSubsystem::HandleDeviceConnectionChange

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 573 · function

```
void UInputDeviceSubsystem::HandleDeviceConnectionChange(EInputDeviceConnectionState NewState,FPlatformUserId User,FInputDeviceId DeviceId)
```

AST · строки 573–609

```
575 Если (!UE::bShouldUpdatedDeviceSubsystemOnConnection)
577   Завершает вызов без значения
581 Объявляет — const TOptional<FInputDeviceDescriptor> Desc = FInputDeviceRegistry::FindDescriptor(DeviceId);
583 Вызывает UE_LOGF(LogInputDeviceProperties, Log, "Input device connection change: NewState=%ls, DeviceId=%d, PlatformUser=%d, Device Info=%ls::%ls", *UEnum::GetValueAsString(NewState), DeviceId.GetId(), User.GetInternalId(), Desc.IsSet() ? *Desc->InputDeviceName.ToString() : TEXT("(unknown)"), Desc.IsSet() ? *Desc->HardwareDeviceIdentifier.ToString() : TEXT("(unknown)"))
590 Если (NewState != EInputDeviceConnectionState::Connected)
592   Завершает вызов без значения
596 Если (!Desc)
598   Завершает вызов без значения
601 Если (const FHardwareDeviceIdentifier* Hardware = UInputPlatformSettings::Get()->GetHardwareDeviceForClassName(Desc->HardwareDeviceIdentifier))
603   Вызывает SetMostRecentlyUsedHardwareDevice(DeviceId, *Hardware)
605 Иначе
607   Вызывает SetMostRecentlyUsedHardwareDevice(DeviceId, { Desc->InputDeviceName, Desc->HardwareDeviceIdentifier })
```

<a id="sym-1327584"></a>

## UInputDeviceSubsystem::HandleInputDeviceDescriptorChanged

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 611 · function

```
void UInputDeviceSubsystem::HandleInputDeviceDescriptorChanged(const FInputDeviceDescriptor & Descriptor)
```

AST · строки 611–634

```
617 Если (!UE::bShouldUpdateDeviceSubsystemOnDescriptorChanged)
619   Завершает вызов без значения
626 Если (const FHardwareDeviceIdentifier* Hardware = UInputPlatformSettings::Get()->GetHardwareDeviceForClassName(Descriptor.HardwareDeviceIdentifier))
628   Вызывает SetMostRecentlyUsedHardwareDevice(Descriptor.HardwareDeviceHandle, *Hardware)
630 Иначе
632   Вызывает SetMostRecentlyUsedHardwareDevice(Descriptor.HardwareDeviceHandle, { Descriptor.InputDeviceName, Descriptor.HardwareDeviceIdentifier })
```

<a id="sym-1327585"></a>

## UInputDeviceSubsystem::SetMostRecentlyUsedHardwareDevice

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 636 · function

```
void UInputDeviceSubsystem::SetMostRecentlyUsedHardwareDevice(const FInputDeviceId InDeviceId,const FHardwareDeviceIdentifier & InHardwareId)
```

AST · строки 636–687

```
638 Вызывает UE_LOGF(LogInputDeviceProperties, Verbose, "SetMostRecentlyUsedHardwareDevice: DeviceId=%d, Hardware=%ls", InDeviceId.GetId(), *InHardwareId.ToString())
645 Объявляет — const FHardwareDeviceIdentifier* PreviousHardwareForDevice = LatestInputDeviceIdentifiers.Find(InDeviceId);
646 Объявляет — const bool bHardwareIdentifierChanged = (PreviousHardwareForDevice == nullptr) || (*PreviousHardwareForDevice != InHardwareId);
651 Вызывает LatestInputDeviceIdentifiers.Add(InDeviceId, InHardwareId)
656 Объявляет — const FPlatformUserId OwningUserId = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(InDeviceId);
659 Объявляет — FLatestInputDeviceData& LatestUserData = LatestUserDeviceIdentifiers.FindOrAdd(OwningUserId);
661 Объявляет — const bool bUserLatestDeviceChanged = (LatestUserData.LatestDeviceId != InDeviceId);
664 Вызывает LatestUserData.LatestDevices.FindOrAdd(InHardwareId.PrimaryDeviceType, InDeviceId)
665 Записывает в LatestUserData.LatestDeviceId значение InDeviceId
676 Объявляет — const bool bRequiresDelegateUpdate = bUserLatestDeviceChanged || (UE::bShouldUpdateDeviceSubsystemOnDescriptorChanged && bHardwareIdentifierChanged);
679 Если (bRequiresDelegateUpdate)
681   Вызывает OnInputHardwareDeviceChangedNative.Broadcast(OwningUserId, InDeviceId)
682   Если (OnInputHardwareDeviceChanged.IsBound())
684     Вызывает OnInputHardwareDeviceChanged.Broadcast(OwningUserId, InDeviceId)
```

<a id="sym-1327586"></a>

## UInputDeviceSubsystem::OnPrePIEStarted

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 690 · function

```
void UInputDeviceSubsystem::OnPrePIEStarted(bool bSimulating)
```

AST · строки 690–698

```
693 Вызывает RemoveAllDeviceProperties()
694 Ветка препроцессора — #if WITH_EDITORONLY_DATA
695   Вызывает PropertyClassesRequiringReset.Reset()
697 Записывает в bIsPIEPlaying значение true
```

<a id="sym-1327587"></a>

## UInputDeviceSubsystem::OnPIEPaused

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 700 · function

```
void UInputDeviceSubsystem::OnPIEPaused(bool bSimulating)
```

Выполняет присваивание bIsPIEPlaying из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 700–703

```
702 Записывает в bIsPIEPlaying значение false
```

<a id="sym-1327588"></a>

## UInputDeviceSubsystem::OnPIEResumed

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 705 · function

```
void UInputDeviceSubsystem::OnPIEResumed(bool bSimulating)
```

Выполняет присваивание bIsPIEPlaying из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 705–708

```
707 Записывает в bIsPIEPlaying значение true
```

<a id="sym-1327589"></a>

## UInputDeviceSubsystem::OnPIEStopped

Source/Runtime/Engine/Private/GameFramework/InputDeviceSubsystem.cpp, строка 710 · function

```
void UInputDeviceSubsystem::OnPIEStopped(bool bSimulating)
```

AST · строки 710–727

```
713 Вызывает RemoveAllDeviceProperties()
715 Ветка препроцессора — #if WITH_EDITORONLY_DATA
717   Перебор — for (const FResetPIEData& ResetData : PropertyClassesRequiringReset)
719     Объявляет — UInputDeviceProperty* ToReset = NewObject<UInputDeviceProperty>(/* Outer = */ GetTransientPackage(), /* Class */ ResetData.ClassToReset);
720     Вызывает ToReset->ResetDeviceProperty(ResetData.UserId, ResetData.DeviceId, /* bForceReset= */ true)
723   Вызывает PropertyClassesRequiringReset.Reset()
726 Записывает в bIsPIEPlaying значение false
```

<a id="sym-1327590"></a>

## UPlayerStateCountLimiterConfig::UPlayerStateCountLimiterConfig

Source/Runtime/Engine/Private/GameFramework/PlayerStateCountLimiterConfig.cpp, строка 7 · function

```
UPlayerStateCountLimiterConfig::UPlayerStateCountLimiterConfig()
```

AST · строки 7–16

```
8 Инициализирует — : Super()
10 Записывает в Mode значение ENetObjectCountLimiterMode::Fill
11 Записывает в MaxObjectCount значение 2
12 Записывает в Priority значение 1.0f
14 Записывает в OwningConnectionPriority значение 2.0f
15 Записывает в bEnableOwnedObjectsFastLane значение true
```

<a id="sym-1327591"></a>

## UPrimitiveComponentUtilities::UPrimitiveComponentUtilities

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 13 · function

```
UPrimitiveComponentUtilities::UPrimitiveComponentUtilities(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1327592"></a>

## UPrimitiveComponentUtilities::AddVisibilityOwner

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 18 · function

```
void UPrimitiveComponentUtilities::AddVisibilityOwner(UPrimitiveComponent * Component,AActor * Owner)
```

AST · строки 18–27

```
20 Если (!Component || !Owner)
22   Завершает вызов без значения
25 Вызывает VisibilityOwners.AddOwner(Component, Owner)
26 Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1327593"></a>

## UPrimitiveComponentUtilities::AddVisibilityOwnerActor

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 29 · function

```
void UPrimitiveComponentUtilities::AddVisibilityOwnerActor(AActor * Actor,AActor * Owner,bool bRecursivelyIncludeAttachedActors)
```

AST · строки 29–40

```
31 Если (!Owner || !Actor)
33   Завершает вызов без значения
36 Вызывает ForEachActorPrimitiveComponent(Actor, [Owner](TObjectPtr<UPrimitiveComponent> Component) { AddVisibilityOwner(Component, Owner); }, bRecursivelyIncludeAttachedActors)
```

<a id="sym-1327594"></a>

## UPrimitiveComponentUtilities::AddVisibilityOwnerActor::__anon56f6ca770102

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 37 · function

```
UPrimitiveComponentUtilities::AddVisibilityOwnerActor::__anon56f6ca770102(TObjectPtr<UPrimitiveComponent> Component)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [Owner]
38 Вызывает AddVisibilityOwner(Component, Owner)
```

<a id="sym-1327595"></a>

## UPrimitiveComponentUtilities::RemoveVisibilityOwner

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 42 · function

```
void UPrimitiveComponentUtilities::RemoveVisibilityOwner(UPrimitiveComponent * Component,const AActor * Owner)
```

AST · строки 42–51

```
44 Если (!Component || !Owner)
46   Завершает вызов без значения
49 Вызывает VisibilityOwners.RemoveOwner(Component, Owner)
50 Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1327596"></a>

## UPrimitiveComponentUtilities::RemoveVisibilityOwnerActor

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 53 · function

```
void UPrimitiveComponentUtilities::RemoveVisibilityOwnerActor(AActor * Actor,AActor * Owner,bool bRecursivelyIncludeAttachedActors)
```

AST · строки 53–64

```
55 Если (!Actor || !Owner)
57   Завершает вызов без значения
60 Вызывает ForEachActorPrimitiveComponent(Actor, [Owner](TObjectPtr<UPrimitiveComponent> Component) { RemoveVisibilityOwner(Component, Owner); }, bRecursivelyIncludeAttachedActors)
```

<a id="sym-1327597"></a>

## UPrimitiveComponentUtilities::RemoveVisibilityOwnerActor::__anon56f6ca770202

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 61 · function

```
UPrimitiveComponentUtilities::RemoveVisibilityOwnerActor::__anon56f6ca770202(TObjectPtr<UPrimitiveComponent> Component)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [Owner]
62 Вызывает RemoveVisibilityOwner(Component, Owner)
```

<a id="sym-1327598"></a>

## UPrimitiveComponentUtilities::ClearVisibilityOwners

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 66 · function

```
void UPrimitiveComponentUtilities::ClearVisibilityOwners(UPrimitiveComponent * Component)
```

AST · строки 66–78

```
68 Если (!Component)
70   Завершает вызов без значения
73 Объявляет — TArray<const AActor*> Owners = GetVisibilityOwners(Component);
74 Перебор — for (const AActor* Owner : Owners)
76   Вызывает RemoveVisibilityOwner(Component, Owner)
```

<a id="sym-1327599"></a>

## UPrimitiveComponentUtilities::GetVisibilityOwners

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 80 · function

```
TArray<const AActor * > UPrimitiveComponentUtilities::GetVisibilityOwners(const UPrimitiveComponent * Component)
```

AST · строки 80–100

```
82 Объявляет — TArray<const AActor*> Result;
83 Если (!Component)
85   Возвращает Result
88 Объявляет — FAnnotationSparseActorList Annotation = VisibilityOwners.GetAnnotation(Component);
89 Вызывает Result.Reserve(Annotation.OwnerList.Num())
91 Перебор — for (TWeakObjectPtr<const AActor> WeakOwner : Annotation.OwnerList)
93   Если (const AActor* Owner = WeakOwner.Get())
95     Вызывает Result.Add(Owner)
99 Возвращает Result
```

<a id="sym-1327600"></a>

## UPrimitiveComponentUtilities::SetOnlyVisibleToOwner

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 102 · function

```
void UPrimitiveComponentUtilities::SetOnlyVisibleToOwner(AActor * Actor,bool bNewOnlyOwnerSee,bool bRecursivelyIncludeAttachedActors)
```

AST · строки 102–117

```
104 Если (!Actor)
106   Завершает вызов без значения
109 Вызывает ForEachActorPrimitiveComponent(Actor, [bNewOnlyOwnerSee](TObjectPtr<UPrimitiveComponent> Component) { if (Component) { Component->SetOnlyOwnerSee(bNewOnlyOwnerSee); Component->MarkRenderStateDirty(); } }, bRecursivelyIncludeAttachedActors)
```

<a id="sym-1327601"></a>

## UPrimitiveComponentUtilities::SetOnlyVisibleToOwner::__anon56f6ca770302

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 110 · function

```
UPrimitiveComponentUtilities::SetOnlyVisibleToOwner::__anon56f6ca770302(TObjectPtr<UPrimitiveComponent> Component)
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — [bNewOnlyOwnerSee]
111 Если (Component)
113   Вызывает Component->SetOnlyOwnerSee(bNewOnlyOwnerSee)
114   Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1327602"></a>

## UPrimitiveComponentUtilities::ForEachVisibilityOwner

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 119 · function

```
void UPrimitiveComponentUtilities::ForEachVisibilityOwner(const UPrimitiveComponent * Component,TFunctionRef<void (TObjectPtr<const AActor>)> Func)
```

AST · строки 119–134

```
121 Если (!Component)
123   Завершает вызов без значения
126 Объявляет — FAnnotationSparseActorList Annotation = VisibilityOwners.GetAnnotation(Component);
127 Перебор — for (TWeakObjectPtr<const AActor> WeakOwner : Annotation.OwnerList)
129   Если (const AActor* Owner = WeakOwner.Get())
131     Вызывает Func(Owner)
```

<a id="sym-1327603"></a>

## UPrimitiveComponentUtilities::ForEachActorPrimitiveComponent

Source/Runtime/Engine/Private/GameFramework/PrimitiveComponentUtilities.cpp, строка 136 · function

```
void UPrimitiveComponentUtilities::ForEachActorPrimitiveComponent(AActor * Actor,TFunctionRef<void (TObjectPtr<UPrimitiveComponent>)> Func,bool bRecursivelyIncludeAttachedActors)
```

AST · строки 136–162

```
138 Если (Actor != nullptr)
140   Объявляет — TArray<AActor*> AttachedActors;
141   Вызывает AttachedActors.Add(Actor)
143   Если (bRecursivelyIncludeAttachedActors)
145     Вызывает Actor->GetAttachedActors(AttachedActors, false, bRecursivelyIncludeAttachedActors)
148   Перебор — for (AActor* AttachedActor : AttachedActors)
150     Объявляет — TInlineComponentArray<UPrimitiveComponent*> Components;
151     Вызывает AttachedActor->GetComponents(Components)
153     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
155       Если (UPrimitiveComponent* PrimitiveComponent = Components[ComponentIndex])
157         Вызывает Func(PrimitiveComponent)
```

<a id="sym-1327604"></a>

## RootMotionSourceDebug::PrintOnScreen

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 31 · function

```
void RootMotionSourceDebug::PrintOnScreen(const ACharacter & InCharacter,const FString & InString)
```

AST с фрагментами · строки 31–60

```
34 Если (InCharacter.IsPlayerControlled())
36   Объявляет — const FString AdjustedDebugString = FString::Printf(TEXT("[%" UINT64_FMT "] [%s] %s"), (uint64)GFrameCounter, *InCharacter.GetName(), *InString);
39   Если (!InCharacter.IsLocallyControlled() && (InCharacter.GetLocalRole() == ROLE_Authority))
41     Цикл — for (FConstPlayerControllerIterator Iterator = InCharacter.GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
43       Если (const APlayerController* const PlayerController = Iterator->Get())
45         Если (ACharacter* const Character = PlayerController->GetCharacter())
47           Вызывает Character->RootMotionDebugClientPrintOnScreen(AdjustedDebugString)
52   Иначе
54     Объявляет — const FColor DebugColor = (InCharacter.IsLocallyControlled()) ? FColor::Green : FColor::Purple;
55     Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.f, DebugColor, AdjustedDebugString, false, FVector2D::UnitVector * 1.5f)
57     Вызывает UE_LOGF(LogRootMotion, Verbose, "%ls", *AdjustedDebugString)
```

<a id="sym-1327605"></a>

## RootMotionSourceDebug::PrintOnScreenServerMsg

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 62 · function

```
void RootMotionSourceDebug::PrintOnScreenServerMsg(const FString & InString)
```

AST · строки 62–68

```
64 Объявляет — const FColor DebugColor = FColor::Red;
65 Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.f, DebugColor, InString, false, FVector2D::UnitVector * 1.5f)
67 Вызывает UE_LOGF(LogRootMotion, Verbose, "%ls", *InString)
```

<a id="sym-1327606"></a>

## EvaluateFloatCurveAtFraction

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 76 · function

```
float EvaluateFloatCurveAtFraction(const UCurveFloat & Curve,const float Fraction)
```

AST · строки 76–83

```
78 Объявляет — float MinCurveTime(0.f);
79 Объявляет — float MaxCurveTime(1.f);
81 Вызывает Curve.GetTimeRange(MinCurveTime, MaxCurveTime)
82 Возвращает Curve.GetFloatValue(FMath::GetRangeValue(FVector2f(MinCurveTime, MaxCurveTime), Fraction))
```

<a id="sym-1327607"></a>

## EvaluateVectorCurveAtFraction

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 85 · function

```
FVector EvaluateVectorCurveAtFraction(const UCurveVector & Curve,const float Fraction)
```

AST · строки 85–92

```
87 Объявляет — float MinCurveTime(0.f);
88 Объявляет — float MaxCurveTime(1.f);
90 Вызывает Curve.GetTimeRange(MinCurveTime, MaxCurveTime)
91 Возвращает Curve.GetVectorValue(FMath::GetRangeValue(FVector2f(MinCurveTime, MaxCurveTime), Fraction))
```

<a id="sym-1327608"></a>

## FRootMotionServerToLocalIDMapping::FRootMotionServerToLocalIDMapping

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 99 · function

```
FRootMotionServerToLocalIDMapping::FRootMotionServerToLocalIDMapping()
```

AST · строки 99–104

```
100 Инициализирует — : ServerID(0) , LocalID(0) , TimeStamp(0.0f)
103 Пустое тело функции.
```

<a id="sym-1327609"></a>

## FRootMotionServerToLocalIDMapping::IsStillValid

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 106 · function

```
bool FRootMotionServerToLocalIDMapping::IsStillValid(float CurrentTimeStamp)
```

AST · строки 106–110

```
108 Объявляет — const float MappingValidityDuration = 3.0f;
109 Возвращает TimeStamp >= (CurrentTimeStamp - MappingValidityDuration)
```

<a id="sym-1327610"></a>

## FRootMotionSourceStatus::FRootMotionSourceStatus

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 116 · function

```
FRootMotionSourceStatus::FRootMotionSourceStatus()
```

AST · строки 116–119

```
117 Инициализирует — : Flags(0)
118 Пустое тело функции.
```

<a id="sym-1327611"></a>

## FRootMotionSourceStatus::Clear

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 121 · function

```
void FRootMotionSourceStatus::Clear()
```

Выполняет присваивание Flags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в Flags значение 0
```

<a id="sym-1327612"></a>

## FRootMotionSourceStatus::SetFlag

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 126 · function

```
void FRootMotionSourceStatus::SetFlag(ERootMotionSourceStatusFlags Flag)
```

AST · строки 126–129

```
128 Обновляет Flags операцией |= с (uint8)Flag
```

<a id="sym-1327613"></a>

## FRootMotionSourceStatus::UnSetFlag

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 131 · function

```
void FRootMotionSourceStatus::UnSetFlag(ERootMotionSourceStatusFlags Flag)
```

AST · строки 131–134

```
133 Обновляет Flags операцией &= с ~((uint8)Flag)
```

<a id="sym-1327614"></a>

## FRootMotionSourceStatus::HasFlag

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 136 · function

```
bool FRootMotionSourceStatus::HasFlag(ERootMotionSourceStatusFlags Flag) const
```

AST · строки 136–139

```
138 Возвращает (Flags & (uint8)Flag) != 0
```

<a id="sym-1327615"></a>

## FRootMotionSourceSettings::FRootMotionSourceSettings

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 145 · function

```
FRootMotionSourceSettings::FRootMotionSourceSettings()
```

AST · строки 145–148

```
146 Инициализирует — : Flags(0)
147 Пустое тело функции.
```

<a id="sym-1327616"></a>

## FRootMotionSourceSettings::Clear

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 150 · function

```
void FRootMotionSourceSettings::Clear()
```

Выполняет присваивание Flags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в Flags значение 0
```

<a id="sym-1327617"></a>

## FRootMotionSourceSettings::SetFlag

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 155 · function

```
void FRootMotionSourceSettings::SetFlag(ERootMotionSourceSettingsFlags Flag)
```

AST · строки 155–158

```
157 Обновляет Flags операцией |= с (uint8)Flag
```

<a id="sym-1327618"></a>

## FRootMotionSourceSettings::UnSetFlag

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 160 · function

```
void FRootMotionSourceSettings::UnSetFlag(ERootMotionSourceSettingsFlags Flag)
```

AST · строки 160–163

```
162 Обновляет Flags операцией &= с ~((uint8)Flag)
```

<a id="sym-1327619"></a>

## FRootMotionSourceSettings::HasFlag

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 165 · function

```
bool FRootMotionSourceSettings::HasFlag(ERootMotionSourceSettingsFlags Flag) const
```

AST · строки 165–168

```
167 Возвращает (Flags & (uint8)Flag) != 0
```

<a id="sym-1327620"></a>

## FRootMotionSourceSettings::operator +=

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 170 · function

```
FRootMotionSourceSettings & FRootMotionSourceSettings::operator +=(const FRootMotionSourceSettings & Other)
```

Границы Ctags · строки 170–174

```
172 Обновляет Flags операцией |= с Other.Flags
173 Возвращает *this
```

<a id="sym-1327621"></a>

## FRootMotionSource::FRootMotionSource

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 180 · function

```
FRootMotionSource::FRootMotionSource()
```

AST · строки 180–192

```
181 Инициализирует — : Priority(0) , LocalID((uint16)ERootMotionSourceID::Invalid) , StartTime(RootMotionSource_InvalidStartTime) , CurrentTime(0.0f) , PreviousTime(0.0f) , Duration(-1.0f) , AccumulateMode(ERootMotionAccumulateMode::Override) , bInLocalSpace(false) , bNeedsSimulatedCatchup(false) , bSimulatedNeedsSmoothing(false)
191 Пустое тело функции.
```

<a id="sym-1327622"></a>

## FRootMotionSource::GetTime

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 194 · function

```
float FRootMotionSource::GetTime() const
```

AST · строки 194–197

```
196 Возвращает CurrentTime
```

<a id="sym-1327623"></a>

## FRootMotionSource::GetStartTime

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 199 · function

```
float FRootMotionSource::GetStartTime() const
```

AST · строки 199–202

```
201 Возвращает StartTime
```

<a id="sym-1327624"></a>

## FRootMotionSource::IsStartTimeValid

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 204 · function

```
bool FRootMotionSource::IsStartTimeValid() const
```

AST · строки 204–207

```
206 Возвращает (StartTime != RootMotionSource_InvalidStartTime)
```

<a id="sym-1327625"></a>

## FRootMotionSource::GetDuration

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 209 · function

```
float FRootMotionSource::GetDuration() const
```

AST · строки 209–212

```
211 Возвращает Duration
```

<a id="sym-1327626"></a>

## FRootMotionSource::IsTimeOutEnabled

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 214 · function

```
bool FRootMotionSource::IsTimeOutEnabled() const
```

AST · строки 214–217

```
216 Возвращает Duration >= 0.f
```

<a id="sym-1327627"></a>

## FRootMotionSource::Clone

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 219 · function

```
FRootMotionSource * FRootMotionSource::Clone() const
```

AST · строки 219–224

```
222 Вызывает checkf(false, TEXT("FRootMotionSource::Clone() being called erroneously. This should always be overridden in child classes!"))
223 Возвращает nullptr
```

<a id="sym-1327628"></a>

## FRootMotionSource::IsActive

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 226 · function

```
bool FRootMotionSource::IsActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 226–229

```
228 Возвращает true
```

<a id="sym-1327629"></a>

## FRootMotionSource::Matches

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 231 · function

```
bool FRootMotionSource::Matches(const FRootMotionSource * Other) const
```

AST · строки 231–240

```
233 Возвращает Other != nullptr && GetScriptStruct() == Other->GetScriptStruct() && Priority == Other->Priority && AccumulateMode == Other->AccumulateMode && bInLocalSpace == Other->bInLocalSpace && InstanceName == Other->InstanceName && FMath::IsNearlyEqual(Duration, Other->Duration, UE_SMALL_NUMBER)
```

<a id="sym-1327630"></a>

## FRootMotionSource::MatchesAndHasSameState

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 242 · function

```
bool FRootMotionSource::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

AST · строки 242–252

```
245 Если (!Matches(Other))
247   Возвращает false
251 Возвращает Status.Flags == Other->Status.Flags && GetTime() == Other->GetTime()
```

<a id="sym-1327631"></a>

## FRootMotionSource::UpdateStateFrom

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 254 · function

```
bool FRootMotionSource::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup)
```

AST · строки 254–282

```
256 Если (SourceToTakeStateFrom != nullptr)
258   Если (GetScriptStruct() == SourceToTakeStateFrom->GetScriptStruct())
260     Записывает в bNeedsSimulatedCatchup значение bMarkForSimulatedCatchup
262     Объявляет — const bool bWasMarkedForRemoval = Status.HasFlag(ERootMotionSourceStatusFlags::MarkedForRemoval);
263     Записывает в Status значение SourceToTakeStateFrom->Status
265     Если (bWasMarkedForRemoval)
267       Вызывает Status.SetFlag(ERootMotionSourceStatusFlags::MarkedForRemoval)
270     Вызывает SetTime(SourceToTakeStateFrom->GetTime())
271     Возвращает true
273   Иначе
277     Вызывает checkf(false, TEXT("FRootMotionSource::UpdateStateFrom() is being updated from non-matching Source!"))
281 Возвращает false
```

<a id="sym-1327632"></a>

## FRootMotionSource::SetTime

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 284 · function

```
void FRootMotionSource::SetTime(float NewTime)
```

AST · строки 284–290

```
286 Записывает в PreviousTime значение CurrentTime
287 Записывает в CurrentTime значение NewTime
289 Вызывает CheckTimeOut()
```

<a id="sym-1327633"></a>

## FRootMotionSource::CheckTimeOut

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 292 · function

```
void FRootMotionSource::CheckTimeOut()
```

AST · строки 292–307

```
295 Если (IsTimeOutEnabled())
297   Объявляет — const bool bTimedOut = CurrentTime >= Duration;
298   Если (bTimedOut)
300     Вызывает Status.SetFlag(ERootMotionSourceStatusFlags::Finished)
302   Иначе
304     Вызывает Status.UnSetFlag(ERootMotionSourceStatusFlags::Finished)
```

<a id="sym-1327634"></a>

## FRootMotionSource::PrepareRootMotion

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 309 · function

```
void FRootMotionSource::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

Передаёт управление RootMotionParams.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 309–318

```
317 Вызывает RootMotionParams.Clear()
```

<a id="sym-1327635"></a>

## FRootMotionSource::NetSerialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 320 · function

```
bool FRootMotionSource::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 320–338

```
322 Операция — Ar << Priority
323 Операция — Ar << LocalID
325 Объявляет — uint8 AccumulateModeSerialize = (uint8) AccumulateMode;
326 Операция — Ar << AccumulateModeSerialize
327 Записывает в AccumulateMode значение (ERootMotionAccumulateMode) AccumulateModeSerialize
329 Операция — Ar << InstanceName
330 Операция — Ar << CurrentTime
331 Операция — Ar << Duration
332 Операция — Ar << Status.Flags
333 Операция — Ar << bInLocalSpace
336 Записывает в bOutSuccess значение true
337 Возвращает true
```

<a id="sym-1327636"></a>

## FRootMotionSource::GetScriptStruct

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 340 · function

```
UScriptStruct * FRootMotionSource::GetScriptStruct() const
```

Возвращает результат FRootMotionSource::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает FRootMotionSource::StaticStruct()
```

<a id="sym-1327637"></a>

## FRootMotionSource::ToSimpleString

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 345 · function

```
FString FRootMotionSource::ToSimpleString() const
```

AST · строки 345–348

```
347 Возвращает FString::Printf(TEXT("[ID:%u] FRootMotionSource %s"), LocalID, *InstanceName.GetPlainNameString())
```

<a id="sym-1327638"></a>

## FRootMotionSource_ConstantForce::FRootMotionSource_ConstantForce

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 354 · function

```
FRootMotionSource_ConstantForce::FRootMotionSource_ConstantForce()
```

AST · строки 354–362

```
355 Инициализирует — : Force(ForceInitToZero) , StrengthOverTime(nullptr)
361 Вызывает Settings.SetFlag(ERootMotionSourceSettingsFlags::DisablePartialEndTick)
```

<a id="sym-1327639"></a>

## FRootMotionSource_ConstantForce::Clone

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 364 · function

```
FRootMotionSource * FRootMotionSource_ConstantForce::Clone() const
```

AST · строки 364–368

```
366 Объявляет — FRootMotionSource_ConstantForce* CopyPtr = new FRootMotionSource_ConstantForce(*this);
367 Возвращает CopyPtr
```

<a id="sym-1327640"></a>

## FRootMotionSource_ConstantForce::Matches

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 370 · function

```
bool FRootMotionSource_ConstantForce::Matches(const FRootMotionSource * Other) const
```

AST · строки 370–382

```
372 Если (!FRootMotionSource::Matches(Other))
374   Возвращает false
378 Объявляет — const FRootMotionSource_ConstantForce* OtherCast = static_cast<const FRootMotionSource_ConstantForce*>(Other);
380 Возвращает FVector::PointsAreNear(Force, OtherCast->Force, 0.1f) && StrengthOverTime == OtherCast->StrengthOverTime
```

<a id="sym-1327641"></a>

## FRootMotionSource_ConstantForce::MatchesAndHasSameState

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 384 · function

```
bool FRootMotionSource_ConstantForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

AST · строки 384–393

```
387 Если (!FRootMotionSource::MatchesAndHasSameState(Other))
389   Возвращает false
392 Возвращает true
```

<a id="sym-1327642"></a>

## FRootMotionSource_ConstantForce::UpdateStateFrom

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 395 · function

```
bool FRootMotionSource_ConstantForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup)
```

AST · строки 395–403

```
397 Если (!FRootMotionSource::UpdateStateFrom(SourceToTakeStateFrom, bMarkForSimulatedCatchup))
399   Возвращает false
402 Возвращает true
```

<a id="sym-1327643"></a>

## FRootMotionSource_ConstantForce::PrepareRootMotion

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 405 · function

```
void FRootMotionSource_ConstantForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

AST · строки 405–445

```
413 Вызывает RootMotionParams.Clear()
415 Объявляет — FTransform NewTransform(Force);
418 Если (StrengthOverTime)
420   Объявляет — const float TimeValue = Duration > 0.f ? FMath::Clamp(GetTime() / Duration, 0.f, 1.f) : GetTime();
421   Объявляет — const float TimeFactor = StrengthOverTime->GetFloatValue(TimeValue);
422   Вызывает NewTransform.ScaleTranslation(TimeFactor)
430 Объявляет — const float Multiplier = (MovementTickTime > UE_SMALL_NUMBER) ? (SimulationTime / MovementTickTime) : 1.f;
431 Вызывает NewTransform.ScaleTranslation(Multiplier)
433 Ветка препроцессора — #if ROOT_MOTION_DEBUG
434   Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1)
436     Объявляет — FString AdjustedDebugString = FString::Printf(TEXT("FRootMotionSource_ConstantForce::PrepareRootMotion NewTransform(%s) Multiplier(%f)"), *NewTransform.GetTranslation().ToCompactString(), Multiplier);
438     Вызывает RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString)
442 Вызывает RootMotionParams.Set(NewTransform)
444 Вызывает SetTime(GetTime() + SimulationTime)
```

<a id="sym-1327644"></a>

## FRootMotionSource_ConstantForce::NetSerialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 447 · function

```
bool FRootMotionSource_ConstantForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 447–459

```
449 Если (!FRootMotionSource::NetSerialize(Ar, Map, bOutSuccess))
451   Возвращает false
454 Операция — Ar << Force
455 Операция — Ar << StrengthOverTime
457 Записывает в bOutSuccess значение true
458 Возвращает true
```

<a id="sym-1327645"></a>

## FRootMotionSource_ConstantForce::GetScriptStruct

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 461 · function

```
UScriptStruct * FRootMotionSource_ConstantForce::GetScriptStruct() const
```

Возвращает результат FRootMotionSource_ConstantForce::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает FRootMotionSource_ConstantForce::StaticStruct()
```

<a id="sym-1327646"></a>

## FRootMotionSource_ConstantForce::ToSimpleString

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 466 · function

```
FString FRootMotionSource_ConstantForce::ToSimpleString() const
```

AST · строки 466–469

```
468 Возвращает FString::Printf(TEXT("[ID:%u]FRootMotionSource_ConstantForce %s"), LocalID, *InstanceName.GetPlainNameString())
```

<a id="sym-1327647"></a>

## FRootMotionSource_ConstantForce::AddReferencedObjects

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 471 · function

```
void FRootMotionSource_ConstantForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 471–476

```
473 Вызывает Collector.AddReferencedObject(StrengthOverTime)
475 Вызывает FRootMotionSource::AddReferencedObjects(Collector)
```

<a id="sym-1327648"></a>

## FRootMotionSource_RadialForce::FRootMotionSource_RadialForce

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 482 · function

```
FRootMotionSource_RadialForce::FRootMotionSource_RadialForce()
```

AST · строки 482–494

```
483 Инициализирует — : Location(ForceInitToZero) , LocationActor(nullptr) , Radius(1.f) , Strength(0.f) , bIsPush(true) , bNoZForce(false) , StrengthDistanceFalloff(nullptr) , StrengthOverTime(nullptr) , bUseFixedWorldDirection(false) , FixedWorldDirection(ForceInitToZero)
493 Пустое тело функции.
```

<a id="sym-1327649"></a>

## FRootMotionSource_RadialForce::Clone

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 496 · function

```
FRootMotionSource * FRootMotionSource_RadialForce::Clone() const
```

AST · строки 496–500

```
498 Объявляет — FRootMotionSource_RadialForce* CopyPtr = new FRootMotionSource_RadialForce(*this);
499 Возвращает CopyPtr
```

<a id="sym-1327650"></a>

## FRootMotionSource_RadialForce::Matches

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 502 · function

```
bool FRootMotionSource_RadialForce::Matches(const FRootMotionSource * Other) const
```

AST · строки 502–522

```
504 Если (!FRootMotionSource::Matches(Other))
506   Возвращает false
510 Объявляет — const FRootMotionSource_RadialForce* OtherCast = static_cast<const FRootMotionSource_RadialForce*>(Other);
512 Возвращает bIsPush == OtherCast->bIsPush && bNoZForce == OtherCast->bNoZForce && bUseFixedWorldDirection == OtherCast->bUseFixedWorldDirection && StrengthDistanceFalloff == OtherCast->StrengthDistanceFalloff && StrengthOverTime == OtherCast->StrengthOverTime && (LocationActor == OtherCast->LocationActor || FVector::PointsAreNear(Location, OtherCast->Location, 1.0f)) && FMath::IsNearlyEqual(Radius, OtherCast->Radius, UE_SMALL_NUMBER) && FMath::IsNearlyEqual(Strength, OtherCast->Strength, UE_SMALL_NUMBER) && FixedWorldDirection.Equals(OtherCast->FixedWorldDirection, 3.0f)
```

<a id="sym-1327651"></a>

## FRootMotionSource_RadialForce::MatchesAndHasSameState

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 524 · function

```
bool FRootMotionSource_RadialForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

AST · строки 524–533

```
527 Если (!FRootMotionSource::MatchesAndHasSameState(Other))
529   Возвращает false
532 Возвращает true
```

<a id="sym-1327652"></a>

## FRootMotionSource_RadialForce::UpdateStateFrom

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 535 · function

```
bool FRootMotionSource_RadialForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup)
```

AST · строки 535–543

```
537 Если (!FRootMotionSource::UpdateStateFrom(SourceToTakeStateFrom, bMarkForSimulatedCatchup))
539   Возвращает false
542 Возвращает true
```

<a id="sym-1327653"></a>

## FRootMotionSource_RadialForce::PrepareRootMotion

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 545 · function

```
void FRootMotionSource_RadialForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

AST · строки 545–617

```
553 Вызывает RootMotionParams.Clear()
555 Объявляет — const FVector CharacterLocation = Character.GetActorLocation();
556 Объявляет — FVector Force = FVector::ZeroVector;
557 Объявляет — const FVector ForceLocation = LocationActor ? LocationActor->GetActorLocation() : Location;
558 Объявляет — float Distance = FVector::Dist(ForceLocation, CharacterLocation);
559 Если (Distance < Radius)
562   Объявляет — float CurrentStrength = Strength;
564   Объявляет — float AdditiveStrengthFactor = 1.f;
565   Если (StrengthDistanceFalloff)
567     Объявляет — const float DistanceFactor = StrengthDistanceFalloff->GetFloatValue(FMath::Clamp(Distance / Radius, 0.f, 1.f));
568     Обновляет AdditiveStrengthFactor операцией -= с (1.f - DistanceFactor)
571   Если (StrengthOverTime)
573     Объявляет — const float TimeValue = Duration > 0.f ? FMath::Clamp(GetTime() / Duration, 0.f, 1.f) : GetTime();
574     Объявляет — const float TimeFactor = StrengthOverTime->GetFloatValue(TimeValue);
575     Обновляет AdditiveStrengthFactor операцией -= с (1.f - TimeFactor)
578   Записывает в CurrentStrength значение Strength * FMath::Clamp(AdditiveStrengthFactor, 0.f, 1.f)
581   Если (bUseFixedWorldDirection)
583     Записывает в Force значение FixedWorldDirection.Vector() * CurrentStrength
585   Иначе
587     Записывает в Force значение (ForceLocation - CharacterLocation).GetSafeNormal() * CurrentStrength
589     Если (bIsPush)
591       Обновляет Force операцией *= с -1.f
596 Если (bNoZForce)
598   Записывает в Force.Z значение 0.f
601 Объявляет — FTransform NewTransform(Force);
608 Если (SimulationTime != MovementTickTime && MovementTickTime > UE_SMALL_NUMBER)
610   Объявляет — const float Multiplier = SimulationTime / MovementTickTime;
611   Вызывает NewTransform.ScaleTranslation(Multiplier)
614 Вызывает RootMotionParams.Set(NewTransform)
616 Вызывает SetTime(GetTime() + SimulationTime)
```

<a id="sym-1327654"></a>

## FRootMotionSource_RadialForce::NetSerialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 619 · function

```
bool FRootMotionSource_RadialForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 619–639

```
621 Если (!FRootMotionSource::NetSerialize(Ar, Map, bOutSuccess))
623   Возвращает false
626 Операция — Ar << Location
627 Операция — Ar << LocationActor
628 Операция — Ar << Radius
629 Операция — Ar << Strength
630 Операция — Ar << bIsPush
631 Операция — Ar << bNoZForce
632 Операция — Ar << StrengthDistanceFalloff
633 Операция — Ar << StrengthOverTime
634 Операция — Ar << bUseFixedWorldDirection
635 Операция — Ar << FixedWorldDirection
637 Записывает в bOutSuccess значение true
638 Возвращает true
```

<a id="sym-1327655"></a>

## FRootMotionSource_RadialForce::GetScriptStruct

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 641 · function

```
UScriptStruct * FRootMotionSource_RadialForce::GetScriptStruct() const
```

Возвращает результат FRootMotionSource_RadialForce::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает FRootMotionSource_RadialForce::StaticStruct()
```

<a id="sym-1327656"></a>

## FRootMotionSource_RadialForce::ToSimpleString

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 646 · function

```
FString FRootMotionSource_RadialForce::ToSimpleString() const
```

AST · строки 646–649

```
648 Возвращает FString::Printf(TEXT("[ID:%u]FRootMotionSource_RadialForce %s"), LocalID, *InstanceName.GetPlainNameString())
```

<a id="sym-1327657"></a>

## FRootMotionSource_RadialForce::AddReferencedObjects

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 651 · function

```
void FRootMotionSource_RadialForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 651–658

```
653 Вызывает Collector.AddReferencedObject(LocationActor)
654 Вызывает Collector.AddReferencedObject(StrengthDistanceFalloff)
655 Вызывает Collector.AddReferencedObject(StrengthOverTime)
657 Вызывает FRootMotionSource::AddReferencedObjects(Collector)
```

<a id="sym-1327658"></a>

## FRootMotionSource_MoveToForce::FRootMotionSource_MoveToForce

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 664 · function

```
FRootMotionSource_MoveToForce::FRootMotionSource_MoveToForce()
```

AST · строки 664–670

```
665 Инициализирует — : StartLocation(ForceInitToZero) , TargetLocation(ForceInitToZero) , bRestrictSpeedToExpected(false) , PathOffsetCurve(nullptr)
669 Пустое тело функции.
```

<a id="sym-1327659"></a>

## FRootMotionSource_MoveToForce::Clone

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 672 · function

```
FRootMotionSource * FRootMotionSource_MoveToForce::Clone() const
```

AST · строки 672–676

```
674 Объявляет — FRootMotionSource_MoveToForce* CopyPtr = new FRootMotionSource_MoveToForce(*this);
675 Возвращает CopyPtr
```

<a id="sym-1327660"></a>

## FRootMotionSource_MoveToForce::Matches

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 678 · function

```
bool FRootMotionSource_MoveToForce::Matches(const FRootMotionSource * Other) const
```

AST · строки 678–691

```
680 Если (!FRootMotionSource::Matches(Other))
682   Возвращает false
686 Объявляет — const FRootMotionSource_MoveToForce* OtherCast = static_cast<const FRootMotionSource_MoveToForce*>(Other);
688 Возвращает bRestrictSpeedToExpected == OtherCast->bRestrictSpeedToExpected && PathOffsetCurve == OtherCast->PathOffsetCurve && FVector::PointsAreNear(TargetLocation, OtherCast->TargetLocation, 0.1f)
```

<a id="sym-1327661"></a>

## FRootMotionSource_MoveToForce::MatchesAndHasSameState

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 693 · function

```
bool FRootMotionSource_MoveToForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

AST · строки 693–702

```
696 Если (!FRootMotionSource::MatchesAndHasSameState(Other))
698   Возвращает false
701 Возвращает true
```

<a id="sym-1327662"></a>

## FRootMotionSource_MoveToForce::UpdateStateFrom

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 704 · function

```
bool FRootMotionSource_MoveToForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup)
```

AST · строки 704–712

```
706 Если (!FRootMotionSource::UpdateStateFrom(SourceToTakeStateFrom, bMarkForSimulatedCatchup))
708   Возвращает false
711 Возвращает true
```

<a id="sym-1327663"></a>

## FRootMotionSource_MoveToForce::SetTime

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 714 · function

```
void FRootMotionSource_MoveToForce::SetTime(float NewTime)
```

Передаёт управление FRootMotionSource::SetTime с аргументами NewTime. Сам вызов записан как отдельная инструкция.

AST · строки 714–719

```
716 Вызывает FRootMotionSource::SetTime(NewTime)
```

<a id="sym-1327664"></a>

## FRootMotionSource_MoveToForce::GetPathOffsetInWorldSpace

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 721 · function

```
FVector FRootMotionSource_MoveToForce::GetPathOffsetInWorldSpace(const float MoveFraction) const
```

AST · строки 721–733

```
723 Если (PathOffsetCurve)
726   Объявляет — const FVector PathOffsetInFacingSpace = EvaluateVectorCurveAtFraction(*PathOffsetCurve, MoveFraction);
727   Объявляет — FRotator FacingRotation((TargetLocation-StartLocation).Rotation());
728   Записывает в FacingRotation.Pitch значение 0.f
729   Возвращает FacingRotation.RotateVector(PathOffsetInFacingSpace)
732 Возвращает FVector::ZeroVector
```

<a id="sym-1327665"></a>

## FRootMotionSource_MoveToForce::PrepareRootMotion

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 735 · function

```
void FRootMotionSource_MoveToForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

AST · строки 735–806

```
743 Вызывает RootMotionParams.Clear()
745 Если (Duration > UE_SMALL_NUMBER && MovementTickTime > UE_SMALL_NUMBER)
747   Объявляет — const float MoveFraction = (GetTime() + SimulationTime) / Duration;
749   Объявляет — FVector CurrentTargetLocation = FMath::Lerp<FVector, float>(StartLocation, TargetLocation, MoveFraction);
750   Обновляет CurrentTargetLocation операцией += с GetPathOffsetInWorldSpace(MoveFraction)
752   Объявляет — const FVector CurrentLocation = Character.GetActorLocation();
754   Объявляет — FVector Force = (CurrentTargetLocation - CurrentLocation) / MovementTickTime;
756   Если (bRestrictSpeedToExpected && !Force.IsNearlyZero(UE_KINDA_SMALL_NUMBER))
759     Объявляет — const float PreviousMoveFraction = GetTime() / Duration;
760     Объявляет — FVector CurrentExpectedLocation = FMath::Lerp<FVector, float>(StartLocation, TargetLocation, PreviousMoveFraction);
761     Обновляет CurrentExpectedLocation операцией += с GetPathOffsetInWorldSpace(PreviousMoveFraction)
764     Объявляет — const FVector ExpectedForce = (CurrentTargetLocation - CurrentExpectedLocation) / MovementTickTime;
765     Объявляет — const float ExpectedSpeed = ExpectedForce.Size();
766     Объявляет — const float CurrentSpeedSqr = Force.SizeSquared();
768     Объявляет — const float ErrorAllowance = 0.5f;
769     Если (CurrentSpeedSqr > FMath::Square(ExpectedSpeed + ErrorAllowance))
771       Вызывает Force.Normalize()
772       Обновляет Force операцией *= с ExpectedSpeed
777   Ветка препроцессора — #if ROOT_MOTION_DEBUG
778     Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnGameThread() != 0)
780       Объявляет — const FVector LocDiff = MoveComponent.UpdatedComponent->GetComponentLocation() - CurrentLocation;
781       Объявляет — const float DebugLifetime = CVarDebugRootMotionSourcesLifetime.GetValueOnGameThread();
784       Вызывает DrawDebugCapsule(Character.GetWorld(), MoveComponent.UpdatedComponent->GetComponentLocation(), Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Red, true, DebugLifetime)
787       Вызывает DrawDebugCapsule(Character.GetWorld(), CurrentTargetLocation + LocDiff, Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Green, true, DebugLifetime)
790       Вызывает DrawDebugCapsule(Character.GetWorld(), TargetLocation + LocDiff, Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Blue, true, DebugLifetime)
793       Вызывает DrawDebugLine(Character.GetWorld(), CurrentLocation, CurrentLocation+Force, FColor::Blue, true, DebugLifetime)
797   Объявляет — FTransform NewTransform(Force);
798   Вызывает RootMotionParams.Set(NewTransform)
800 Иначе
802   Вызывает checkf(Duration > UE_SMALL_NUMBER, TEXT("FRootMotionSource_MoveToForce prepared with invalid duration."))
805 Вызывает SetTime(GetTime() + SimulationTime)
```

<a id="sym-1327666"></a>

## FRootMotionSource_MoveToForce::NetSerialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 808 · function

```
bool FRootMotionSource_MoveToForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 808–822

```
810 Если (!FRootMotionSource::NetSerialize(Ar, Map, bOutSuccess))
812   Возвращает false
815 Операция — Ar << StartLocation
816 Операция — Ar << TargetLocation
817 Операция — Ar << bRestrictSpeedToExpected
818 Операция — Ar << PathOffsetCurve
820 Записывает в bOutSuccess значение true
821 Возвращает true
```

<a id="sym-1327667"></a>

## FRootMotionSource_MoveToForce::GetScriptStruct

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 824 · function

```
UScriptStruct * FRootMotionSource_MoveToForce::GetScriptStruct() const
```

Возвращает результат FRootMotionSource_MoveToForce::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает FRootMotionSource_MoveToForce::StaticStruct()
```

<a id="sym-1327668"></a>

## FRootMotionSource_MoveToForce::ToSimpleString

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 829 · function

```
FString FRootMotionSource_MoveToForce::ToSimpleString() const
```

AST · строки 829–832

```
831 Возвращает FString::Printf(TEXT("[ID:%u]FRootMotionSource_MoveToForce %s"), LocalID, *InstanceName.GetPlainNameString())
```

<a id="sym-1327669"></a>

## FRootMotionSource_MoveToForce::AddReferencedObjects

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 834 · function

```
void FRootMotionSource_MoveToForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 834–839

```
836 Вызывает Collector.AddReferencedObject(PathOffsetCurve)
838 Вызывает FRootMotionSource::AddReferencedObjects(Collector)
```

<a id="sym-1327670"></a>

## FRootMotionSource_MoveToDynamicForce::FRootMotionSource_MoveToDynamicForce

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 845 · function

```
FRootMotionSource_MoveToDynamicForce::FRootMotionSource_MoveToDynamicForce()
```

AST · строки 845–853

```
846 Инициализирует — : StartLocation(ForceInitToZero) , InitialTargetLocation(ForceInitToZero) , TargetLocation(ForceInitToZero) , bRestrictSpeedToExpected(false) , PathOffsetCurve(nullptr) , TimeMappingCurve(nullptr)
852 Пустое тело функции.
```

<a id="sym-1327671"></a>

## FRootMotionSource_MoveToDynamicForce::SetTargetLocation

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 855 · function

```
void FRootMotionSource_MoveToDynamicForce::SetTargetLocation(FVector NewTargetLocation)
```

Выполняет присваивание TargetLocation из NewTargetLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 855–858

```
857 Записывает в TargetLocation значение NewTargetLocation
```

<a id="sym-1327672"></a>

## FRootMotionSource_MoveToDynamicForce::Clone

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 860 · function

```
FRootMotionSource * FRootMotionSource_MoveToDynamicForce::Clone() const
```

AST · строки 860–864

```
862 Объявляет — FRootMotionSource_MoveToDynamicForce* CopyPtr = new FRootMotionSource_MoveToDynamicForce(*this);
863 Возвращает CopyPtr
```

<a id="sym-1327673"></a>

## FRootMotionSource_MoveToDynamicForce::Matches

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 866 · function

```
bool FRootMotionSource_MoveToDynamicForce::Matches(const FRootMotionSource * Other) const
```

AST · строки 866–879

```
868 Если (!FRootMotionSource::Matches(Other))
870   Возвращает false
874 Объявляет — const FRootMotionSource_MoveToDynamicForce* OtherCast = static_cast<const FRootMotionSource_MoveToDynamicForce*>(Other);
876 Возвращает bRestrictSpeedToExpected == OtherCast->bRestrictSpeedToExpected && PathOffsetCurve == OtherCast->PathOffsetCurve && TimeMappingCurve == OtherCast->TimeMappingCurve
```

<a id="sym-1327674"></a>

## FRootMotionSource_MoveToDynamicForce::MatchesAndHasSameState

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 881 · function

```
bool FRootMotionSource_MoveToDynamicForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

AST · строки 881–894

```
884 Если (!FRootMotionSource::MatchesAndHasSameState(Other))
886   Возвращает false
890 Объявляет — const FRootMotionSource_MoveToDynamicForce* OtherCast = static_cast<const FRootMotionSource_MoveToDynamicForce*>(Other);
892 Возвращает (StartLocation.Equals(OtherCast->StartLocation) && TargetLocation.Equals(OtherCast->TargetLocation))
```

<a id="sym-1327675"></a>

## FRootMotionSource_MoveToDynamicForce::UpdateStateFrom

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 896 · function

```
bool FRootMotionSource_MoveToDynamicForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup)
```

AST · строки 896–910

```
898 Если (!FRootMotionSource::UpdateStateFrom(SourceToTakeStateFrom, bMarkForSimulatedCatchup))
900   Возвращает false
904 Объявляет — const FRootMotionSource_MoveToDynamicForce* OtherCast = static_cast<const FRootMotionSource_MoveToDynamicForce*>(SourceToTakeStateFrom);
906 Записывает в StartLocation значение OtherCast->StartLocation
907 Записывает в TargetLocation значение OtherCast->TargetLocation
909 Возвращает true
```

<a id="sym-1327676"></a>

## FRootMotionSource_MoveToDynamicForce::SetTime

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 912 · function

```
void FRootMotionSource_MoveToDynamicForce::SetTime(float NewTime)
```

Передаёт управление FRootMotionSource::SetTime с аргументами NewTime. Сам вызов записан как отдельная инструкция.

AST · строки 912–917

```
914 Вызывает FRootMotionSource::SetTime(NewTime)
```

<a id="sym-1327677"></a>

## FRootMotionSource_MoveToDynamicForce::GetPathOffsetInWorldSpace

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 919 · function

```
FVector FRootMotionSource_MoveToDynamicForce::GetPathOffsetInWorldSpace(const float MoveFraction) const
```

AST · строки 919–931

```
921 Если (PathOffsetCurve)
924   Объявляет — const FVector PathOffsetInFacingSpace = EvaluateVectorCurveAtFraction(*PathOffsetCurve, MoveFraction);
925   Объявляет — FRotator FacingRotation((TargetLocation-StartLocation).Rotation());
926   Записывает в FacingRotation.Pitch значение 0.f
927   Возвращает FacingRotation.RotateVector(PathOffsetInFacingSpace)
930 Возвращает FVector::ZeroVector
```

<a id="sym-1327678"></a>

## FRootMotionSource_MoveToDynamicForce::PrepareRootMotion

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 933 · function

```
void FRootMotionSource_MoveToDynamicForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

AST · строки 933–1014

```
941 Вызывает RootMotionParams.Clear()
943 Если (Duration > UE_SMALL_NUMBER && MovementTickTime > UE_SMALL_NUMBER)
945   Объявляет — float MoveFraction = (GetTime() + SimulationTime) / Duration;
947   Если (TimeMappingCurve)
949     Записывает в MoveFraction значение EvaluateFloatCurveAtFraction(*TimeMappingCurve, MoveFraction)
952   Объявляет — FVector CurrentTargetLocation = FMath::Lerp<FVector, float>(StartLocation, TargetLocation, MoveFraction);
953   Обновляет CurrentTargetLocation операцией += с GetPathOffsetInWorldSpace(MoveFraction)
955   Объявляет — const FVector CurrentLocation = Character.GetActorLocation();
957   Объявляет — FVector Force = (CurrentTargetLocation - CurrentLocation) / MovementTickTime;
959   Если (bRestrictSpeedToExpected && !Force.IsNearlyZero(UE_KINDA_SMALL_NUMBER))
962     Объявляет — float PreviousMoveFraction = GetTime() / Duration;
963     Если (TimeMappingCurve)
965       Записывает в PreviousMoveFraction значение EvaluateFloatCurveAtFraction(*TimeMappingCurve, PreviousMoveFraction)
968     Объявляет — FVector CurrentExpectedLocation = FMath::Lerp<FVector, float>(StartLocation, TargetLocation, PreviousMoveFraction);
969     Обновляет CurrentExpectedLocation операцией += с GetPathOffsetInWorldSpace(PreviousMoveFraction)
972     Объявляет — const FVector ExpectedForce = (CurrentTargetLocation - CurrentExpectedLocation) / MovementTickTime;
973     Объявляет — const float ExpectedSpeed = ExpectedForce.Size();
974     Объявляет — const float CurrentSpeedSqr = Force.SizeSquared();
976     Объявляет — const float ErrorAllowance = 0.5f;
977     Если (CurrentSpeedSqr > FMath::Square(ExpectedSpeed + ErrorAllowance))
979       Вызывает Force.Normalize()
980       Обновляет Force операцией *= с ExpectedSpeed
985   Ветка препроцессора — #if ROOT_MOTION_DEBUG
986     Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnGameThread() != 0)
988       Объявляет — const FVector LocDiff = MoveComponent.UpdatedComponent->GetComponentLocation() - CurrentLocation;
989       Объявляет — const float DebugLifetime = CVarDebugRootMotionSourcesLifetime.GetValueOnGameThread();
992       Вызывает DrawDebugCapsule(Character.GetWorld(), MoveComponent.UpdatedComponent->GetComponentLocation(), Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Red, true, DebugLifetime)
995       Вызывает DrawDebugCapsule(Character.GetWorld(), CurrentTargetLocation + LocDiff, Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Green, true, DebugLifetime)
998       Вызывает DrawDebugCapsule(Character.GetWorld(), TargetLocation + LocDiff, Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Blue, true, DebugLifetime)
1001       Вызывает DrawDebugLine(Character.GetWorld(), CurrentLocation, CurrentLocation+Force, FColor::Blue, true, DebugLifetime)
1005   Объявляет — FTransform NewTransform(Force);
1006   Вызывает RootMotionParams.Set(NewTransform)
1008 Иначе
1010   Вызывает checkf(Duration > UE_SMALL_NUMBER, TEXT("FRootMotionSource_MoveToDynamicForce prepared with invalid duration."))
1013 Вызывает SetTime(GetTime() + SimulationTime)
```

<a id="sym-1327679"></a>

## FRootMotionSource_MoveToDynamicForce::NetSerialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1016 · function

```
bool FRootMotionSource_MoveToDynamicForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1016–1032

```
1018 Если (!FRootMotionSource::NetSerialize(Ar, Map, bOutSuccess))
1020   Возвращает false
1023 Операция — Ar << StartLocation
1024 Операция — Ar << InitialTargetLocation
1025 Операция — Ar << TargetLocation
1026 Операция — Ar << bRestrictSpeedToExpected
1027 Операция — Ar << PathOffsetCurve
1028 Операция — Ar << TimeMappingCurve
1030 Записывает в bOutSuccess значение true
1031 Возвращает true
```

<a id="sym-1327680"></a>

## FRootMotionSource_MoveToDynamicForce::GetScriptStruct

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1034 · function

```
UScriptStruct * FRootMotionSource_MoveToDynamicForce::GetScriptStruct() const
```

Возвращает результат FRootMotionSource_MoveToDynamicForce::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1037

```
1036 Возвращает FRootMotionSource_MoveToDynamicForce::StaticStruct()
```

<a id="sym-1327681"></a>

## FRootMotionSource_MoveToDynamicForce::ToSimpleString

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1039 · function

```
FString FRootMotionSource_MoveToDynamicForce::ToSimpleString() const
```

AST · строки 1039–1042

```
1041 Возвращает FString::Printf(TEXT("[ID:%u]FRootMotionSource_MoveToDynamicForce %s"), LocalID, *InstanceName.GetPlainNameString())
```

<a id="sym-1327682"></a>

## FRootMotionSource_MoveToDynamicForce::AddReferencedObjects

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1044 · function

```
void FRootMotionSource_MoveToDynamicForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 1044–1050

```
1046 Вызывает Collector.AddReferencedObject(PathOffsetCurve)
1047 Вызывает Collector.AddReferencedObject(TimeMappingCurve)
1049 Вызывает FRootMotionSource::AddReferencedObjects(Collector)
```

<a id="sym-1327683"></a>

## FRootMotionSource_JumpForce::FRootMotionSource_JumpForce

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1057 · function

```
FRootMotionSource_JumpForce::FRootMotionSource_JumpForce()
```

AST · строки 1057–1071

```
1058 Инициализирует — : Rotation(ForceInitToZero) , Distance(-1.0f) , Height(-1.0f) , bDisableTimeout(false) , PathOffsetCurve(nullptr) , TimeMappingCurve(nullptr) , SavedHalfwayLocation(FVector::ZeroVector)
1070 Вызывает Settings.SetFlag(ERootMotionSourceSettingsFlags::DisablePartialEndTick)
```

<a id="sym-1327684"></a>

## FRootMotionSource_JumpForce::IsTimeOutEnabled

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1073 · function

```
bool FRootMotionSource_JumpForce::IsTimeOutEnabled() const
```

AST · строки 1073–1080

```
1075 Если (bDisableTimeout)
1077   Возвращает false
1079 Возвращает FRootMotionSource::IsTimeOutEnabled()
```

<a id="sym-1327685"></a>

## FRootMotionSource_JumpForce::Clone

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1082 · function

```
FRootMotionSource * FRootMotionSource_JumpForce::Clone() const
```

AST · строки 1082–1086

```
1084 Объявляет — FRootMotionSource_JumpForce* CopyPtr = new FRootMotionSource_JumpForce(*this);
1085 Возвращает CopyPtr
```

<a id="sym-1327686"></a>

## FRootMotionSource_JumpForce::Matches

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1088 · function

```
bool FRootMotionSource_JumpForce::Matches(const FRootMotionSource * Other) const
```

AST · строки 1088–1104

```
1090 Если (!FRootMotionSource::Matches(Other))
1092   Возвращает false
1096 Объявляет — const FRootMotionSource_JumpForce* OtherCast = static_cast<const FRootMotionSource_JumpForce*>(Other);
1098 Возвращает bDisableTimeout == OtherCast->bDisableTimeout && PathOffsetCurve == OtherCast->PathOffsetCurve && TimeMappingCurve == OtherCast->TimeMappingCurve && FMath::IsNearlyEqual(Distance, OtherCast->Distance, UE_SMALL_NUMBER) && FMath::IsNearlyEqual(Height, OtherCast->Height, UE_SMALL_NUMBER) && Rotation.Equals(OtherCast->Rotation, 1.0f)
```

<a id="sym-1327687"></a>

## FRootMotionSource_JumpForce::MatchesAndHasSameState

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1106 · function

```
bool FRootMotionSource_JumpForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

AST · строки 1106–1115

```
1109 Если (!FRootMotionSource::MatchesAndHasSameState(Other))
1111   Возвращает false
1114 Возвращает true
```

<a id="sym-1327688"></a>

## FRootMotionSource_JumpForce::UpdateStateFrom

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1117 · function

```
bool FRootMotionSource_JumpForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup)
```

AST · строки 1117–1125

```
1119 Если (!FRootMotionSource::UpdateStateFrom(SourceToTakeStateFrom, bMarkForSimulatedCatchup))
1121   Возвращает false
1124 Возвращает true
```

<a id="sym-1327689"></a>

## FRootMotionSource_JumpForce::GetPathOffset

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1127 · function

```
FVector FRootMotionSource_JumpForce::GetPathOffset(const float MoveFraction) const
```

AST · строки 1127–1152

```
1129 Объявляет — FVector PathOffset(FVector::ZeroVector);
1130 Если (PathOffsetCurve)
1133   Записывает в PathOffset значение EvaluateVectorCurveAtFraction(*PathOffsetCurve, MoveFraction)
1135 Иначе
1140   Объявляет — const float Phi = 2.f*MoveFraction - 1;
1141   Объявляет — const float Z = -(Phi*Phi) + 1;
1142   Записывает в PathOffset.Z значение Z
1146 Если (Height >= 0.f)
1148   Обновляет PathOffset.Z операцией *= с Height
1151 Возвращает PathOffset
```

<a id="sym-1327690"></a>

## FRootMotionSource_JumpForce::GetRelativeLocation

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1154 · function

```
FVector FRootMotionSource_JumpForce::GetRelativeLocation(float MoveFraction) const
```

AST · строки 1154–1163

```
1157 Объявляет — FRotator FacingRotation(Rotation);
1158 Записывает в FacingRotation.Pitch значение 0.f
1160 Объявляет — FVector RelativeLocationFacingSpace = FVector(MoveFraction * Distance, 0.f, 0.f) + GetPathOffset(MoveFraction);
1162 Возвращает FacingRotation.RotateVector(RelativeLocationFacingSpace)
```

<a id="sym-1327691"></a>

## FRootMotionSource_JumpForce::PrepareRootMotion

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1165 · function

```
void FRootMotionSource_JumpForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

AST · строки 1165–1265

```
1173 Вызывает RootMotionParams.Clear()
1175 Если (Duration > UE_SMALL_NUMBER && MovementTickTime > UE_SMALL_NUMBER && SimulationTime > UE_SMALL_NUMBER)
1177   Объявляет — float CurrentTimeFraction = GetTime() / Duration;
1178   Объявляет — float TargetTimeFraction = (GetTime() + SimulationTime) / Duration;
1182   Если (TargetTimeFraction > 1.f)
1184     Объявляет — float TimeFractionPastAllowable = TargetTimeFraction - 1.0f;
1185     Обновляет TargetTimeFraction операцией -= с TimeFractionPastAllowable
1186     Обновляет CurrentTimeFraction операцией -= с TimeFractionPastAllowable
1189   Объявляет — float CurrentMoveFraction = CurrentTimeFraction;
1190   Объявляет — float TargetMoveFraction = TargetTimeFraction;
1192   Если (TimeMappingCurve)
1194     Записывает в CurrentMoveFraction значение EvaluateFloatCurveAtFraction(*TimeMappingCurve, CurrentMoveFraction)
1195     Записывает в TargetMoveFraction значение EvaluateFloatCurveAtFraction(*TimeMappingCurve, TargetMoveFraction)
1198   Объявляет — const FVector CurrentRelativeLocation = GetRelativeLocation(CurrentMoveFraction);
1199   Объявляет — const FVector TargetRelativeLocation = GetRelativeLocation(TargetMoveFraction);
1201   Объявляет — const FVector Force = (TargetRelativeLocation - CurrentRelativeLocation) / MovementTickTime;
1204   Ветка препроцессора — #if ROOT_MOTION_DEBUG
1205     Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnGameThread() != 0)
1207       Объявляет — const FVector CurrentLocation = Character.GetActorLocation();
1208       Объявляет — const FVector CurrentTargetLocation = CurrentLocation + (TargetRelativeLocation - CurrentRelativeLocation);
1209       Объявляет — const FVector LocDiff = MoveComponent.UpdatedComponent->GetComponentLocation() - CurrentLocation;
1210       Объявляет — const float DebugLifetime = CVarDebugRootMotionSourcesLifetime.GetValueOnGameThread();
1213       Вызывает DrawDebugCapsule(Character.GetWorld(), MoveComponent.UpdatedComponent->GetComponentLocation(), Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Red, true, DebugLifetime)
1216       Вызывает DrawDebugCapsule(Character.GetWorld(), CurrentTargetLocation + LocDiff, Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Green, true, DebugLifetime)
1219       Вызывает DrawDebugCapsule(Character.GetWorld(), CurrentTargetLocation + LocDiff, Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::Blue, true, DebugLifetime)
1222       Вызывает DrawDebugLine(Character.GetWorld(), CurrentLocation, CurrentLocation+Force, FColor::Blue, true, DebugLifetime)
1225       Объявляет — const FVector HalfwayLocation = CurrentLocation + (GetRelativeLocation(0.5f) - CurrentRelativeLocation);
1226       Если (SavedHalfwayLocation.IsNearlyZero())
1228         Записывает в SavedHalfwayLocation значение HalfwayLocation
1230       Если (FVector::DistSquared(SavedHalfwayLocation, HalfwayLocation) > 50.f*50.f)
1232         Вызывает UE_LOGF(LogRootMotion, Verbose, "RootMotion JumpForce drifted from saved halfway calculation!")
1233         Записывает в SavedHalfwayLocation значение HalfwayLocation
1235       Вызывает DrawDebugCapsule(Character.GetWorld(), HalfwayLocation + LocDiff, Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::White, true, DebugLifetime)
1238       Объявляет — const FVector DestinationLocation = CurrentLocation + (GetRelativeLocation(1.0f) - CurrentRelativeLocation);
1239       Вызывает DrawDebugCapsule(Character.GetWorld(), DestinationLocation + LocDiff, Character.GetSimpleCollisionHalfHeight(), Character.GetSimpleCollisionRadius(), FQuat::Identity, FColor::White, true, DebugLifetime)
1241       Вызывает UE_LOG(LogRootMotion, VeryVerbose, TEXT("RootMotionJumpForce %s %s preparing from %f to %f from (%s) to (%s) resulting force %s"), Character.GetLocalRole() == ROLE_AutonomousProxy ? TEXT("AUTONOMOUS") : TEXT("AUTHORITY"), Character.bClientUpdating ? TEXT("UPD") : TEXT("NOR"), GetTime(), GetTime() + SimulationTime, *CurrentLocation.ToString(), *CurrentTargetLocation.ToString(), *Force.ToString())
1249       Объявляет — FString AdjustedDebugString = FString::Printf(TEXT("    FRootMotionSource_JumpForce::Prep Force(%s) SimTime(%.3f) MoveTime(%.3f) StartP(%.3f) EndP(%.3f)"), *Force.ToCompactString(), SimulationTime, MovementTickTime, CurrentMoveFraction, TargetMoveFraction);
1251       Вызывает RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString)
1256   Объявляет — const FTransform NewTransform(Force);
1257   Вызывает RootMotionParams.Set(NewTransform)
1259 Иначе
1261   Вызывает checkf(Duration > UE_SMALL_NUMBER, TEXT("FRootMotionSource_JumpForce prepared with invalid duration."))
1264 Вызывает SetTime(GetTime() + SimulationTime)
```

<a id="sym-1327692"></a>

## FRootMotionSource_JumpForce::NetSerialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1267 · function

```
bool FRootMotionSource_JumpForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1267–1283

```
1269 Если (!FRootMotionSource::NetSerialize(Ar, Map, bOutSuccess))
1271   Возвращает false
1274 Операция — Ar << Rotation
1275 Операция — Ar << Distance
1276 Операция — Ar << Height
1277 Операция — Ar << bDisableTimeout
1278 Операция — Ar << PathOffsetCurve
1279 Операция — Ar << TimeMappingCurve
1281 Записывает в bOutSuccess значение true
1282 Возвращает true
```

<a id="sym-1327693"></a>

## FRootMotionSource_JumpForce::GetScriptStruct

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1285 · function

```
UScriptStruct * FRootMotionSource_JumpForce::GetScriptStruct() const
```

Возвращает результат FRootMotionSource_JumpForce::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1285–1288

```
1287 Возвращает FRootMotionSource_JumpForce::StaticStruct()
```

<a id="sym-1327694"></a>

## FRootMotionSource_JumpForce::ToSimpleString

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1290 · function

```
FString FRootMotionSource_JumpForce::ToSimpleString() const
```

AST · строки 1290–1293

```
1292 Возвращает FString::Printf(TEXT("[ID:%u]FRootMotionSource_JumpForce %s"), LocalID, *InstanceName.GetPlainNameString())
```

<a id="sym-1327695"></a>

## FRootMotionSource_JumpForce::AddReferencedObjects

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1295 · function

```
void FRootMotionSource_JumpForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 1295–1301

```
1297 Вызывает Collector.AddReferencedObject(PathOffsetCurve)
1298 Вызывает Collector.AddReferencedObject(TimeMappingCurve)
1300 Вызывает FRootMotionSource::AddReferencedObjects(Collector)
```

<a id="sym-1327696"></a>

## FRootMotionSourceGroup::FRootMotionSourceGroup

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1307 · function

```
FRootMotionSourceGroup::FRootMotionSourceGroup()
```

AST · строки 1307–1314

```
1308 Инициализирует — : bHasAdditiveSources(false) , bHasOverrideSources(false) , bHasOverrideSourcesWithIgnoreZAccumulate(false) , bIsAdditiveVelocityApplied(false) , LastPreAdditiveVelocity(ForceInitToZero)
1313 Пустое тело функции.
```

<a id="sym-1327697"></a>

## FRootMotionSourceGroup::HasActiveRootMotionSources

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1316 · function

```
bool FRootMotionSourceGroup::HasActiveRootMotionSources() const
```

AST · строки 1316–1319

```
1318 Возвращает RootMotionSources.Num() > 0 || PendingAddRootMotionSources.Num() > 0
```

<a id="sym-1327698"></a>

## FRootMotionSourceGroup::HasOverrideVelocity

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1321 · function

```
bool FRootMotionSourceGroup::HasOverrideVelocity() const
```

AST · строки 1321–1324

```
1323 Возвращает bHasOverrideSources
```

<a id="sym-1327699"></a>

## FRootMotionSourceGroup::HasOverrideVelocityWithIgnoreZAccumulate

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1326 · function

```
bool FRootMotionSourceGroup::HasOverrideVelocityWithIgnoreZAccumulate() const
```

AST · строки 1326–1329

```
1328 Возвращает bHasOverrideSourcesWithIgnoreZAccumulate
```

<a id="sym-1327700"></a>

## FRootMotionSourceGroup::HasAdditiveVelocity

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1331 · function

```
bool FRootMotionSourceGroup::HasAdditiveVelocity() const
```

AST · строки 1331–1334

```
1333 Возвращает bHasAdditiveSources
```

<a id="sym-1327701"></a>

## FRootMotionSourceGroup::HasVelocity

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1336 · function

```
bool FRootMotionSourceGroup::HasVelocity() const
```

AST · строки 1336–1339

```
1338 Возвращает HasOverrideVelocity() || HasAdditiveVelocity()
```

<a id="sym-1327702"></a>

## FRootMotionSourceGroup::HasRootMotionToApply

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1341 · function

```
bool FRootMotionSourceGroup::HasRootMotionToApply() const
```

Возвращает результат HasActiveRootMotionSources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1344

```
1343 Возвращает HasActiveRootMotionSources()
```

<a id="sym-1327703"></a>

## FRootMotionSourceGroup::CleanUpInvalidRootMotion

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1346 · function

```
void FRootMotionSourceGroup::CleanUpInvalidRootMotion(float DeltaTime,const ACharacter & Character,UCharacterMovementComponent & MoveComponent)
```

AST · строки 1346–1443

```
1349 Вызывает RootMotionSources.RemoveAll([this, DeltaTime, &Character, &MoveComponent](const TSharedPtr<FRootMotionSource>& RootSource) { if (RootSource.IsValid()) { if (!RootSource->Status.HasFlag(ERootMotionSourceStatusFlags::MarkedForRemoval) && !RootSource->Status.HasFlag(ERootMotionSourceStatusFlags::Finished)) { return false; } // When additive root motion sources are removed we add their effects back to Velocity // so that any maintained momentum/velocity that they were contributing affects character // velocity and it's not a sudden stop
			if (RootSource->AccumulateMode == ERootMotionAccumulateMode::Additive)
			{
				if (bIsAdditiveVelocityApplied)
				{
					const FVector PreviousLastPreAdditiveVelocity = LastPreAdditiveVelocity;
					AccumulateRootMotionVelocityFromSource(*RootSource, DeltaTime, Character, MoveComponent, LastPreAdditiveVelocity);

#if ROOT_MOTION_DEBUG
					if (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1)
					{
						FString AdjustedDebugString = FString::Printf(TEXT("PrepareRootMotion RemovingAdditiveSource LastPreAdditiveVelocity(%s) Old(%s)"),
							*LastPreAdditiveVelocity.ToCompactString(), *PreviousLastPreAdditiveVelocity.ToCompactString());
						RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString);
					}
#endif
				}
			}

			// Process FinishVelocity options when RootMotionSource is removed.
			if (RootSource->FinishVelocityParams.Mode == ERootMotionFinishVelocityMode::ClampVelocity)
			{
				// For Z, only clamp positive values to prevent shooting off, we don't want to slow down a fall. MoveComponent.Velocity = MoveComponent.Velocity.GetClampedToMaxSize2D(RootSource->FinishVelocityParams.ClampVelocity); MoveComponent.Velocity.Z = FMath::Min<FVector::FReal>(MoveComponent.Velocity.Z, RootSource->FinishVelocityParams.ClampVelocity); // if we have additive velocity applied, LastPreAdditiveVelocity will stomp velocity, so make sure it gets clamped too. if (bIsAdditiveVelocityApplied) { // For Z, only clamp positive values to prevent shooting off, we don't want to slow down a fall. LastPreAdditiveVelocity = LastPreAdditiveVelocity.GetClampedToMaxSize2D(RootSource->FinishVelocityParams.ClampVelocity); LastPreAdditiveVelocity.Z = FMath::Min<FVector::FReal>(LastPreAdditiveVelocity.Z, RootSource->FinishVelocityParams.ClampVelocity); } } else if (RootSource->FinishVelocityParams.Mode == ERootMotionFinishVelocityMode::SetVelocity) { MoveComponent.Velocity = RootSource->FinishVelocityParams.SetVelocity; // if we have additive velocity applied, LastPreAdditiveVelocity will stomp velocity, so make sure this gets set too. if (bIsAdditiveVelocityApplied) { LastPreAdditiveVelocity = RootSource->FinishVelocityParams.SetVelocity; } } UE_LOGF(LogRootMotion, VeryVerbose, "RootMotionSource being removed: %ls", *RootSource->ToSimpleString()); #if ROOT_MOTION_DEBUG if (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1) { FString AdjustedDebugString = FString::Printf(TEXT("PrepareRootMotion Removing RootMotionSource(%s)"), *RootSource->ToSimpleString()); RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString); } #endif } return true; })
1420 Вызывает PendingAddRootMotionSources.RemoveAll([&Character](const TSharedPtr<FRootMotionSource>& RootSource) { if (RootSource.IsValid()) { if (!RootSource->Status.HasFlag(ERootMotionSourceStatusFlags::MarkedForRemoval) && !RootSource->Status.HasFlag(ERootMotionSourceStatusFlags::Finished)) { return false; } UE_LOGF(LogRootMotion, VeryVerbose, "Pending RootMotionSource being removed: %ls", *RootSource->ToSimpleString()); #if ROOT_MOTION_DEBUG if (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1) { FString AdjustedDebugString = FString::Printf(TEXT("PrepareRootMotion Removing PendingAddRootMotionSource(%s)"), *RootSource->ToSimpleString()); RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString); } #endif } return true; })
```

<a id="sym-1327704"></a>

## FRootMotionSourceGroup::CleanUpInvalidRootMotion::__anon3b4f97da0102

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1350 · function

```
FRootMotionSourceGroup::CleanUpInvalidRootMotion::__anon3b4f97da0102(const TSharedPtr<FRootMotionSource>& RootSource)
```

Лямбда AST · строки 1350–1417

```
1349 Захват лямбды — [this, DeltaTime, &Character, &MoveComponent]
1351 Если (RootSource.IsValid())
1353   Если (!RootSource->Status.HasFlag(ERootMotionSourceStatusFlags::MarkedForRemoval) && !RootSource->Status.HasFlag(ERootMotionSourceStatusFlags::Finished))
1356     Возвращает false
1362   Если (RootSource->AccumulateMode == ERootMotionAccumulateMode::Additive)
1364     Если (bIsAdditiveVelocityApplied)
1366       Объявляет — const FVector PreviousLastPreAdditiveVelocity = LastPreAdditiveVelocity;
1367       Вызывает AccumulateRootMotionVelocityFromSource(*RootSource, DeltaTime, Character, MoveComponent, LastPreAdditiveVelocity)
1369       Ветка препроцессора — #if ROOT_MOTION_DEBUG
1370         Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1)
1372           Объявляет — FString AdjustedDebugString = FString::Printf(TEXT("PrepareRootMotion RemovingAdditiveSource LastPreAdditiveVelocity(%s) Old(%s)"), *LastPreAdditiveVelocity.ToCompactString(), *PreviousLastPreAdditiveVelocity.ToCompactString());
1374           Вызывает RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString)
1381   Если (RootSource->FinishVelocityParams.Mode == ERootMotionFinishVelocityMode::ClampVelocity)
1384     Записывает в MoveComponent.Velocity значение MoveComponent.Velocity.GetClampedToMaxSize2D(RootSource->FinishVelocityParams.ClampVelocity)
1385     Записывает в MoveComponent.Velocity.Z значение FMath::Min<FVector::FReal>(MoveComponent.Velocity.Z, RootSource->FinishVelocityParams.ClampVelocity)
1388     Если (bIsAdditiveVelocityApplied)
1391       Записывает в LastPreAdditiveVelocity значение LastPreAdditiveVelocity.GetClampedToMaxSize2D(RootSource->FinishVelocityParams.ClampVelocity)
1392       Записывает в LastPreAdditiveVelocity.Z значение FMath::Min<FVector::FReal>(LastPreAdditiveVelocity.Z, RootSource->FinishVelocityParams.ClampVelocity)
1395   Иначе
1395     Если (RootSource->FinishVelocityParams.Mode == ERootMotionFinishVelocityMode::SetVelocity)
1397       Записывает в MoveComponent.Velocity значение RootSource->FinishVelocityParams.SetVelocity
1399       Если (bIsAdditiveVelocityApplied)
1401         Записывает в LastPreAdditiveVelocity значение RootSource->FinishVelocityParams.SetVelocity
1405   Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "RootMotionSource being removed: %ls", *RootSource->ToSimpleString())
1407   Ветка препроцессора — #if ROOT_MOTION_DEBUG
1408     Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1)
1410       Объявляет — FString AdjustedDebugString = FString::Printf(TEXT("PrepareRootMotion Removing RootMotionSource(%s)"), *RootSource->ToSimpleString());
1412       Вызывает RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString)
1416 Возвращает true
```

<a id="sym-1327705"></a>

## FRootMotionSourceGroup::CleanUpInvalidRootMotion::__anon3b4f97da0202

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1421 · function

```
FRootMotionSourceGroup::CleanUpInvalidRootMotion::__anon3b4f97da0202(const TSharedPtr<FRootMotionSource>& RootSource)
```

Лямбда AST · строки 1421–1442

```
1420 Захват лямбды — [&Character]
1422 Если (RootSource.IsValid())
1424   Если (!RootSource->Status.HasFlag(ERootMotionSourceStatusFlags::MarkedForRemoval) && !RootSource->Status.HasFlag(ERootMotionSourceStatusFlags::Finished))
1427     Возвращает false
1430   Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "Pending RootMotionSource being removed: %ls", *RootSource->ToSimpleString())
1432   Ветка препроцессора — #if ROOT_MOTION_DEBUG
1433     Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1)
1435       Объявляет — FString AdjustedDebugString = FString::Printf(TEXT("PrepareRootMotion Removing PendingAddRootMotionSource(%s)"), *RootSource->ToSimpleString());
1437       Вызывает RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString)
1441 Возвращает true
```

<a id="sym-1327706"></a>

## FRootMotionSourceGroup::PrepareRootMotion

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1445 · function

```
void FRootMotionSourceGroup::PrepareRootMotion(float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,bool bForcePrepareAll)
```

AST · строки 1445–1651

```
1449 Вызывает RootMotionSources.Append(PendingAddRootMotionSources)
1450 Вызывает PendingAddRootMotionSources.Empty()
1454 Если (RootMotionSources.Num() > 1)
1456   Вызывает RootMotionSources.StableSort([](const TSharedPtr<FRootMotionSource>& SourceL, const TSharedPtr<FRootMotionSource>& SourceR) { if (SourceL.IsValid() && SourceR.IsValid()) { return SourceL->Priority > SourceR->Priority; } checkf(false, TEXT("RootMotionSources being sorted are invalid pointers")); return true; })
1469 Записывает в bHasOverrideSources значение false
1470 Записывает в bHasOverrideSourcesWithIgnoreZAccumulate значение false
1471 Записывает в bHasAdditiveSources значение false
1472 Вызывает LastAccumulatedSettings.Clear()
1475 Перебор — for (TSharedPtr<FRootMotionSource>& RootMotionSource : RootMotionSources)
1477   Если (RootMotionSource.IsValid())
1479     Если (!RootMotionSource->Status.HasFlag(ERootMotionSourceStatusFlags::Prepared) || bForcePrepareAll)
1481       Объявляет — float SimulationTime = DeltaTime;
1485       Если (RootMotionSource->bNeedsSimulatedCatchup)
1487         Объявляет — float CorrectionDelta = RootMotionSource->PreviousTime - RootMotionSource->CurrentTime;
1488         Если (CorrectionDelta > 0.f)
1504           Объявляет — const float MaxTimeDeltaCorrectionPercent = 0.5f;
1505           Объявляет — const float MaxTimeDeltaCorrectionAbsolute = 0.5f;
1507           Записывает в CorrectionDelta значение FMath::Min(CorrectionDelta * MaxTimeDeltaCorrectionPercent, MaxTimeDeltaCorrectionAbsolute)
1509           Объявляет — const float PreviousSimulationTime = SimulationTime;
1511           Обновляет SimulationTime операцией += с CorrectionDelta
1513           Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "Adjusting SimulationTime due to bNeedsSimulatedCatchup before Preparing RootMotionSource %ls from %f to %f", *RootMotionSource->ToSimpleString(), PreviousSimulationTime, SimulationTime)
1522       Объявляет — const bool bRootMotionHasNotStarted = RootMotionSource->GetTime() == 0.f;
1523       Объявляет — const bool bRootMotionHasValidStartTime = RootMotionSource->IsStartTimeValid();
1524       Если (bRootMotionHasNotStarted && bRootMotionHasValidStartTime)
1526         Объявляет — float CharacterMovementTime = -1.f;
1527         Если (Character.GetLocalRole() == ROLE_AutonomousProxy)
1529           Объявляет — const FNetworkPredictionData_Client_Character* ClientData = MoveComponent.HasPredictionData_Client() ? static_cast<FNetworkPredictionData_Client_Character*>(MoveComponent.GetPredictionData_Client()) : nullptr;
1530           Если (ClientData)
1532             Если (!Character.bClientUpdating)
1534               Записывает в CharacterMovementTime значение ClientData->CurrentTimeStamp
1536             Иначе
1547         Иначе
1547           Если (Character.GetLocalRole() == ROLE_Authority)
1549             Объявляет — const FNetworkPredictionData_Server_Character* ServerData = MoveComponent.HasPredictionData_Server() ? static_cast<FNetworkPredictionData_Server_Character*>(MoveComponent.GetPredictionData_Server()) : nullptr;
1550             Если (ServerData)
1552               Записывает в CharacterMovementTime значение ServerData->CurrentClientTimeStamp - DeltaTime
1556         Объявляет — const bool bHasValidMovementTime = CharacterMovementTime >= 0.f;
1557         Объявляет — const bool bHasSourceNotStarted = RootMotionSource->GetStartTime() > CharacterMovementTime;
1558         Если (bHasValidMovementTime && bHasSourceNotStarted)
1560           Объявляет — const float PreviousSimulationTime = SimulationTime;
1563           Объявляет — const float EndCharacterMovementTime = CharacterMovementTime + SimulationTime;
1564           Если (EndCharacterMovementTime <= RootMotionSource->GetStartTime())
1567             Записывает в SimulationTime значение 0.f
1568             Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "Adjusting SimulationTime due to StartTime not reachable this tick before Preparing RootMotionSource %ls from %f to %f", *RootMotionSource->ToSimpleString(), PreviousSimulationTime, SimulationTime)
1571           Иначе
1577             Записывает в SimulationTime значение EndCharacterMovementTime - RootMotionSource->GetStartTime()
1578             Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "Adjusting SimulationTime due to StartTime reachable partway through tick before Preparing RootMotionSource %ls from %f to %f", *RootMotionSource->ToSimpleString(), PreviousSimulationTime, SimulationTime)
1586       Если (RootMotionSource->IsTimeOutEnabled() && !RootMotionSource->Settings.HasFlag(ERootMotionSourceSettingsFlags::DisablePartialEndTick))
1588         Объявляет — const float Duration = RootMotionSource->GetDuration();
1589         Если (RootMotionSource->GetTime() + SimulationTime >= Duration)
1591           Объявляет — const float PreviousSimulationTime = SimulationTime;
1596           Записывает в SimulationTime значение Duration - RootMotionSource->GetTime() + UE_KINDA_SMALL_NUMBER
1597           Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "Adjusting SimulationTime due to Duration reachable partway through tick before Preparing RootMotionSource %ls from %f to %f", *RootMotionSource->ToSimpleString(), PreviousSimulationTime, SimulationTime)
1604       Записывает в SimulationTime значение FMath::Max(SimulationTime, 0.f)
1607       Записывает в RootMotionSource->bSimulatedNeedsSmoothing значение false
1608       Вызывает RootMotionSource->PrepareRootMotion(SimulationTime, DeltaTime, Character, MoveComponent)
1609       Обновляет LastAccumulatedSettings операцией += с RootMotionSource->Settings
1610       Вызывает RootMotionSource->Status.SetFlag(ERootMotionSourceStatusFlags::Prepared)
1612       Ветка препроцессора — #if ROOT_MOTION_DEBUG
1613         Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1)
1615           Объявляет — FString AdjustedDebugString = FString::Printf(TEXT("PrepareRootMotion Prepared RootMotionSource(%s)"), *RootMotionSource->ToSimpleString());
1617           Вызывает RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString)
1621       Записывает в RootMotionSource->bNeedsSimulatedCatchup значение false
1623     Иначе
1625       Ветка препроцессора — #if ROOT_MOTION_DEBUG
1626         Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnAnyThread() == 1)
1628           Объявляет — FString AdjustedDebugString = FString::Printf(TEXT("PrepareRootMotion AlreadyPrepared RootMotionSource(%s)"), *RootMotionSource->ToSimpleString());
1630           Вызывает RootMotionSourceDebug::PrintOnScreen(Character, AdjustedDebugString)
1635     Если (RootMotionSource->AccumulateMode == ERootMotionAccumulateMode::Additive)
1637       Записывает в bHasAdditiveSources значение true
1639     Иначе
1639       Если (RootMotionSource->AccumulateMode == ERootMotionAccumulateMode::Override)
1641         Записывает в bHasOverrideSources значение true
1643         Если (RootMotionSource->Settings.HasFlag(ERootMotionSourceSettingsFlags::IgnoreZAccumulate))
1645           Записывает в bHasOverrideSourcesWithIgnoreZAccumulate значение true
```

<a id="sym-1327707"></a>

## FRootMotionSourceGroup::PrepareRootMotion::__anon3b4f97da0302

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1457 · function

```
FRootMotionSourceGroup::PrepareRootMotion::__anon3b4f97da0302(const TSharedPtr<FRootMotionSource>& SourceL, const TSharedPtr<FRootMotionSource>& SourceR)
```

Лямбда AST · строки 1457–1464

```
1456 Захват лямбды — []
1458 Если (SourceL.IsValid() && SourceR.IsValid())
1460   Возвращает SourceL->Priority > SourceR->Priority
1462 Вызывает checkf(false, TEXT("RootMotionSources being sorted are invalid pointers"))
1463 Возвращает true
```

<a id="sym-1327708"></a>

## FRootMotionSourceGroup::AccumulateOverrideRootMotionVelocity

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1653 · function

```
void FRootMotionSourceGroup::AccumulateOverrideRootMotionVelocity(float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FVector & InOutVelocity) const
```

Передаёт управление AccumulateRootMotionVelocity с аргументами ERootMotionAccumulateMode::Override, DeltaTime, Character, MoveComponent, InOutVelocity. Сам вызов записан как отдельная инструкция.

AST · строки 1653–1662

```
1661 Вызывает AccumulateRootMotionVelocity(ERootMotionAccumulateMode::Override, DeltaTime, Character, MoveComponent, InOutVelocity)
```

<a id="sym-1327709"></a>

## FRootMotionSourceGroup::AccumulateAdditiveRootMotionVelocity

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1664 · function

```
void FRootMotionSourceGroup::AccumulateAdditiveRootMotionVelocity(float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FVector & InOutVelocity) const
```

Передаёт управление AccumulateRootMotionVelocity с аргументами ERootMotionAccumulateMode::Additive, DeltaTime, Character, MoveComponent, InOutVelocity. Сам вызов записан как отдельная инструкция.

AST · строки 1664–1673

```
1672 Вызывает AccumulateRootMotionVelocity(ERootMotionAccumulateMode::Additive, DeltaTime, Character, MoveComponent, InOutVelocity)
```

<a id="sym-1327710"></a>

## FRootMotionSourceGroup::AccumulateRootMotionVelocity

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1675 · function

```
void FRootMotionSourceGroup::AccumulateRootMotionVelocity(ERootMotionAccumulateMode RootMotionType,float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FVector & InOutVelocity) const
```

AST · строки 1675–1700

```
1684 Вызывает check(RootMotionType == ERootMotionAccumulateMode::Additive || RootMotionType == ERootMotionAccumulateMode::Override)
1687 Перебор — for (const auto& RootMotionSource : RootMotionSources)
1689   Если (RootMotionSource.IsValid() && RootMotionSource->AccumulateMode == RootMotionType)
1691     Вызывает AccumulateRootMotionVelocityFromSource(*RootMotionSource, DeltaTime, Character, MoveComponent, InOutVelocity)
1694     Если (RootMotionSource->AccumulateMode == ERootMotionAccumulateMode::Override)
1696       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1327711"></a>

## FRootMotionSourceGroup::AccumulateRootMotionVelocityFromSource

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1702 · function

```
void FRootMotionSourceGroup::AccumulateRootMotionVelocityFromSource(const FRootMotionSource & RootMotionSource,float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FVector & InOutVelocity) const
```

AST · строки 1702–1734

```
1711 Объявляет — FRootMotionMovementParams RootMotionParams = RootMotionSource.RootMotionParams;
1714 Если (RootMotionSource.bInLocalSpace && MoveComponent.UpdatedComponent)
1716   Вызывает RootMotionParams.Set( RootMotionParams.GetRootMotionTransform() * MoveComponent.UpdatedComponent->GetComponentToWorld().GetRotation() )
1719 Объявляет — const FVector RootMotionVelocity = RootMotionParams.GetRootMotionTransform().GetTranslation();
1721 Объявляет — const FVector InputVelocity = InOutVelocity;
1722 Если (RootMotionSource.AccumulateMode == ERootMotionAccumulateMode::Override)
1724   Записывает в InOutVelocity значение RootMotionVelocity
1726 Иначе
1726   Если (RootMotionSource.AccumulateMode == ERootMotionAccumulateMode::Additive)
1728     Обновляет InOutVelocity операцией += с RootMotionVelocity
1730 Если (RootMotionSource.Settings.HasFlag(ERootMotionSourceSettingsFlags::IgnoreZAccumulate))
1732   Записывает в InOutVelocity.Z значение InputVelocity.Z
```

<a id="sym-1327712"></a>

## FRootMotionSourceGroup::GetOverrideRootMotionRotation

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1736 · function

```
bool FRootMotionSourceGroup::GetOverrideRootMotionRotation(float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FQuat & OutRotation) const
```

AST · строки 1736–1753

```
1744 Перебор — for (const auto& RootMotionSource : RootMotionSources)
1746   Если (RootMotionSource.IsValid() && RootMotionSource->AccumulateMode == ERootMotionAccumulateMode::Override)
1748     Записывает в OutRotation значение RootMotionSource->RootMotionParams.GetRootMotionTransform().GetRotation()
1749     Возвращает !OutRotation.IsIdentity()
1752 Возвращает false
```

<a id="sym-1327713"></a>

## FRootMotionSourceGroup::NeedsSimulatedSmoothing

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1755 · function

```
bool FRootMotionSourceGroup::NeedsSimulatedSmoothing() const
```

AST · строки 1755–1765

```
1757 Перебор — for (const auto& RootMotionSource : RootMotionSources)
1759   Если (RootMotionSource.IsValid() && RootMotionSource->bSimulatedNeedsSmoothing)
1761     Возвращает true
1764 Возвращает false
```

<a id="sym-1327714"></a>

## FRootMotionSourceGroup::SetPendingRootMotionSourceMinStartTimes

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1767 · function

```
void FRootMotionSourceGroup::SetPendingRootMotionSourceMinStartTimes(float NewStartTime)
```

AST · строки 1767–1782

```
1769 Перебор — for (auto& RootMotionSource : PendingAddRootMotionSources)
1771   Если (RootMotionSource.IsValid())
1773     Объявляет — const float PreviousStartTime = RootMotionSource->StartTime;
1774     Объявляет — const float MinStartTime = NewStartTime;
1775     Записывает в RootMotionSource->StartTime значение FMath::Max(PreviousStartTime, NewStartTime)
1776     Если (PreviousStartTime != RootMotionSource->StartTime)
1778       Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "Pending RootMotionSource %ls starting time modification: previous: %f new: %f", *RootMotionSource->ToSimpleString(), PreviousStartTime, RootMotionSource->StartTime)
```

<a id="sym-1327715"></a>

## FRootMotionSourceGroup::ApplyTimeStampReset

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1784 · function

```
void FRootMotionSourceGroup::ApplyTimeStampReset(float DeltaTime)
```

AST · строки 1784–1807

```
1786 Вызывает check(-DeltaTime > RootMotionSource_InvalidStartTime)
1788 Перебор — for (auto& RootMotionSource : RootMotionSources)
1790   Если (RootMotionSource.IsValid() && RootMotionSource->IsStartTimeValid())
1792     Объявляет — const float PreviousStartTime = RootMotionSource->StartTime;
1793     Обновляет RootMotionSource->StartTime операцией -= с DeltaTime
1794     Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "Applying time stamp reset to RootMotionSource %ls StartTime: previous(%f), new(%f)", *RootMotionSource->ToSimpleString(), PreviousStartTime, RootMotionSource->StartTime)
1798 Перебор — for (auto& RootMotionSource : PendingAddRootMotionSources)
1800   Если (RootMotionSource.IsValid() && RootMotionSource->IsStartTimeValid())
1802     Объявляет — const float PreviousStartTime = RootMotionSource->StartTime;
1803     Обновляет RootMotionSource->StartTime операцией -= с DeltaTime
1804     Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "Applying time stamp reset to PendingAddRootMotionSource %ls StartTime: previous(%f), new(%f)", *RootMotionSource->ToSimpleString(), PreviousStartTime, RootMotionSource->StartTime)
```

<a id="sym-1327716"></a>

## FRootMotionSourceGroup::ApplyRootMotionSource

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1809 · function

```
uint16 FRootMotionSourceGroup::ApplyRootMotionSource(TSharedPtr<FRootMotionSource> SourcePtr)
```

AST · строки 1809–1835

```
1811 Если (ensure(SourcePtr.IsValid()))
1819   Объявляет — static uint16 LocalIDGenerator = 0;
1820   Объявляет — uint16 LocalID = ++LocalIDGenerator;
1821   Если (LocalID == (uint16)ERootMotionSourceID::Invalid)
1823     Записывает в LocalID значение ++LocalIDGenerator
1825   Записывает в SourcePtr->LocalID значение LocalID
1828   Вызывает PendingAddRootMotionSources.Add(SourcePtr)
1829   Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "RootMotionSource added to Pending: [%u] %ls", LocalID, *SourcePtr->ToSimpleString())
1831   Возвращает LocalID
1834 Возвращает (uint16)ERootMotionSourceID::Invalid
```

<a id="sym-1327717"></a>

## FRootMotionSourceGroup::GetRootMotionSource

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1837 · function

```
TSharedPtr<FRootMotionSource> FRootMotionSourceGroup::GetRootMotionSource(FName InstanceName)
```

AST · строки 1837–1856

```
1839 Перебор — for (const auto& RootMotionSource : RootMotionSources)
1841   Если (RootMotionSource.IsValid() && RootMotionSource->InstanceName == InstanceName)
1843     Возвращает TSharedPtr<FRootMotionSource>(RootMotionSource)
1847 Перебор — for (const auto& RootMotionSource : PendingAddRootMotionSources)
1849   Если (RootMotionSource.IsValid() && RootMotionSource->InstanceName == InstanceName)
1851     Возвращает TSharedPtr<FRootMotionSource>(RootMotionSource)
1855 Возвращает TSharedPtr<FRootMotionSource>(nullptr)
```

<a id="sym-1327718"></a>

## FRootMotionSourceGroup::GetRootMotionSourceByID

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1858 · function

```
TSharedPtr<FRootMotionSource> FRootMotionSourceGroup::GetRootMotionSourceByID(uint16 RootMotionSourceID)
```

AST · строки 1858–1877

```
1860 Перебор — for (const auto& RootMotionSource : RootMotionSources)
1862   Если (RootMotionSource.IsValid() && RootMotionSource->LocalID == RootMotionSourceID)
1864     Возвращает TSharedPtr<FRootMotionSource>(RootMotionSource)
1868 Перебор — for (const auto& RootMotionSource : PendingAddRootMotionSources)
1870   Если (RootMotionSource.IsValid() && RootMotionSource->LocalID == RootMotionSourceID)
1872     Возвращает TSharedPtr<FRootMotionSource>(RootMotionSource)
1876 Возвращает TSharedPtr<FRootMotionSource>(nullptr)
```

<a id="sym-1327719"></a>

## FRootMotionSourceGroup::RemoveRootMotionSource

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1879 · function

```
void FRootMotionSourceGroup::RemoveRootMotionSource(FName InstanceName)
```

AST · строки 1879–1899

```
1881 Если (!InstanceName.IsNone())
1883   Перебор — for (const auto& RootMotionSource : RootMotionSources)
1885     Если (RootMotionSource.IsValid() && RootMotionSource->InstanceName == InstanceName)
1887       Вызывает RootMotionSource->Status.SetFlag(ERootMotionSourceStatusFlags::MarkedForRemoval)
1891   Перебор — for (const auto& RootMotionSource : PendingAddRootMotionSources)
1893     Если (RootMotionSource.IsValid() && RootMotionSource->InstanceName == InstanceName)
1895       Вызывает RootMotionSource->Status.SetFlag(ERootMotionSourceStatusFlags::MarkedForRemoval)
```

<a id="sym-1327720"></a>

## FRootMotionSourceGroup::RemoveRootMotionSourceByID

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1901 · function

```
void FRootMotionSourceGroup::RemoveRootMotionSourceByID(uint16 RootMotionSourceID)
```

AST · строки 1901–1921

```
1903 Если (RootMotionSourceID != (uint16)ERootMotionSourceID::Invalid)
1905   Перебор — for (const auto& RootMotionSource : RootMotionSources)
1907     Если (RootMotionSource.IsValid() && RootMotionSource->LocalID == RootMotionSourceID)
1909       Вызывает RootMotionSource->Status.SetFlag(ERootMotionSourceStatusFlags::MarkedForRemoval)
1913   Перебор — for (const auto& RootMotionSource : PendingAddRootMotionSources)
1915     Если (RootMotionSource.IsValid() && RootMotionSource->LocalID == RootMotionSourceID)
1917       Вызывает RootMotionSource->Status.SetFlag(ERootMotionSourceStatusFlags::MarkedForRemoval)
```

<a id="sym-1327721"></a>

## FRootMotionSourceGroup::UpdateStateFrom

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1923 · function

```
void FRootMotionSourceGroup::UpdateStateFrom(const FRootMotionSourceGroup & GroupToTakeStateFrom,bool bMarkForSimulatedCatchup)
```

AST · строки 1923–2012

```
1925 Записывает в bIsAdditiveVelocityApplied значение GroupToTakeStateFrom.bIsAdditiveVelocityApplied
1926 Записывает в LastPreAdditiveVelocity значение GroupToTakeStateFrom.LastPreAdditiveVelocity
1929 Вызывает PendingAddRootMotionSources.RemoveAll([this, &GroupToTakeStateFrom](const TSharedPtr<FRootMotionSource>& RootSource) { if (RootSource.IsValid()) { if (RootSource->LocalID != (uint16)ERootMotionSourceID::Invalid) { for (const TSharedPtr<FRootMotionSource>& TakeFromRootMotionSource : GroupToTakeStateFrom.RootMotionSources) { if (TakeFromRootMotionSource.IsValid() && (RootSource->LocalID == TakeFromRootMotionSource->LocalID)) { // Matches, move to active and remove from pending UE_LOGF(LogRootMotion, VeryVerbose, "UpdateStateFream moving PendingAdd RMS to active: %ls", *RootSource->ToSimpleString()); RootMotionSources.Add(RootSource); return true; } } } } return false; })
1953 Перебор — for (const TSharedPtr<FRootMotionSource>& TakeFromRootMotionSource : GroupToTakeStateFrom.RootMotionSources)
1955   Если (TakeFromRootMotionSource.IsValid() && (TakeFromRootMotionSource->LocalID != (uint16)ERootMotionSourceID::Invalid))
1957     Перебор — for (const TSharedPtr<FRootMotionSource>& RootMotionSource : RootMotionSources)
1959       Если (RootMotionSource.IsValid() && (RootMotionSource->LocalID == TakeFromRootMotionSource->LocalID))
1963         Если (!RootMotionSource->Matches(TakeFromRootMotionSource.Get()))
1965           Вызывает ensureMsgf(false, TEXT("UpdateStateFrom RootMotionSource(%s) has the same LocalID(%d) as a non-matching TakeFromRootMotionSource(%s)!"), *RootMotionSource->ToSimpleString(), RootMotionSource->LocalID, *TakeFromRootMotionSource->ToSimpleString())
1969           Вызывает UE_LOGF(LogRootMotion, Warning, "Finding Matches by rules for TakeFromRootMotionSource(%ls)", *TakeFromRootMotionSource->ToSimpleString())
1970           Цикл — for (int32 Index=0; Index<RootMotionSources.Num(); Index++)
1972             Объявляет — const TSharedPtr<FRootMotionSource>& TestRootMotionSource = RootMotionSources[Index];
1973             Если (TestRootMotionSource.IsValid())
1975               Вызывает UE_LOGF(LogRootMotion, Warning, "[%d/%d] Matches(%ls) ? (%d)", Index + 1, RootMotionSources.Num(), *TestRootMotionSource->ToSimpleString(), TestRootMotionSource->Matches(TakeFromRootMotionSource.Get()))
1981           Вызывает UE_LOGF(LogRootMotion, Warning, "Finding Matches by ID for TakeFromRootMotionSource(%ls)", *TakeFromRootMotionSource->ToSimpleString())
1982           Цикл — for (int32 Index = 0; Index < RootMotionSources.Num(); Index++)
1984             Объявляет — const TSharedPtr<FRootMotionSource>& TestRootMotionSource = RootMotionSources[Index];
1985             Если (TestRootMotionSource.IsValid())
1987               Вызывает UE_LOGF(LogRootMotion, Warning, "[%d/%d] Matches(%ls) ? (%d)", Index + 1, RootMotionSources.Num(), *TestRootMotionSource->ToSimpleString(), TestRootMotionSource->LocalID == TakeFromRootMotionSource->LocalID)
1992           Переходит к следующей итерации — continue;
1995         Объявляет — const bool bSuccess = RootMotionSource->UpdateStateFrom(TakeFromRootMotionSource.Get(), bMarkForSimulatedCatchup);
1996         Если (bSuccess)
1999           Вызывает RootMotionSource->Status.UnSetFlag(ERootMotionSourceStatusFlags::Prepared)
2001           Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "RootMotionSource UpdatedState: %ls", *RootMotionSource->ToSimpleString())
2003         Иначе
2005           Вызывает RootMotionSource->Status.SetFlag(ERootMotionSourceStatusFlags::MarkedForRemoval)
2006           Вызывает UE_LOGF(LogRootMotion, Warning, "RootMotionSource failed to be updated from matching Source, marking for removal")
```

<a id="sym-1327722"></a>

## FRootMotionSourceGroup::UpdateStateFrom::__anon3b4f97da0402

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 1930 · function

```
FRootMotionSourceGroup::UpdateStateFrom::__anon3b4f97da0402(const TSharedPtr<FRootMotionSource>& RootSource)
```

Лямбда AST · строки 1930–1948

```
1929 Захват лямбды — [this, &GroupToTakeStateFrom]
1931 Если (RootSource.IsValid())
1933   Если (RootSource->LocalID != (uint16)ERootMotionSourceID::Invalid)
1935     Перебор — for (const TSharedPtr<FRootMotionSource>& TakeFromRootMotionSource : GroupToTakeStateFrom.RootMotionSources)
1937       Если (TakeFromRootMotionSource.IsValid() && (RootSource->LocalID == TakeFromRootMotionSource->LocalID))
1940         Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "UpdateStateFream moving PendingAdd RMS to active: %ls", *RootSource->ToSimpleString())
1941         Вызывает RootMotionSources.Add(RootSource)
1942         Возвращает true
1947 Возвращает false
```

<a id="sym-1327723"></a>

## FRootMotionSourceDeleter::operator ()

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2016 · function

```
void FRootMotionSourceDeleter::operator ()(FRootMotionSource * Object) const
```

AST · строки 2016–2023

```
2018 Вызывает check(Object)
2019 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
2020 Вызывает check(ScriptStruct)
2021 Вызывает ScriptStruct->DestroyStruct(Object)
2022 Вызывает FMemory::Free(Object)
```

<a id="sym-1327724"></a>

## FRootMotionSourceGroup::NetSerializeRMSArray

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2026 · function

```
void FRootMotionSourceGroup::NetSerializeRMSArray(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess,TArray<TSharedPtr<FRootMotionSource>> & RootMotionSourceArray,uint8 MaxNumRootMotionSourcesToSerialize)
```

AST · строки 2026–2113

```
2028 Объявляет — uint8 SourcesNum;
2029 Если (Ar.IsSaving())
2031   Вызывает UE_CLOGF(RootMotionSourceArray.Num() > MaxNumRootMotionSourcesToSerialize, LogRootMotion, Warning, "Too many root motion sources (%d!) to net serialize. Clamping to %d", RootMotionSourceArray.Num(), MaxNumRootMotionSourcesToSerialize)
2033   Записывает в SourcesNum значение FMath::Min<int32>(RootMotionSourceArray.Num(), MaxNumRootMotionSourcesToSerialize)
2035 Операция — Ar << SourcesNum
2036 Если (Ar.IsLoading())
2038   Вызывает RootMotionSourceArray.SetNumZeroed(SourcesNum)
2041 Цикл — for (int32 i = 0; i < SourcesNum && !Ar.IsError(); ++i)
2043   Объявляет — TCheckedObjPtr<UScriptStruct> ScriptStruct = RootMotionSourceArray[i].IsValid() ? RootMotionSourceArray[i]->GetScriptStruct() : nullptr;
2044   Объявляет — UScriptStruct* ScriptStructLocal = ScriptStruct.Get();
2045   Операция — Ar << ScriptStruct
2047   Если (ScriptStruct.IsValid())
2054     Объявляет — bool bIsDerivedFromBaseRMS = false;
2055     Объявляет — UStruct* CurrentSuperStruct = ScriptStruct->GetSuperStruct();
2056     Цикл с условием — while (CurrentSuperStruct)
2058       Если (CurrentSuperStruct == FRootMotionSource::StaticStruct())
2060         Записывает в bIsDerivedFromBaseRMS значение true
2061         Выходит из ближайшего цикла или switch — break;
2063       Записывает в CurrentSuperStruct значение CurrentSuperStruct->GetSuperStruct()
2066     Если (bIsDerivedFromBaseRMS)
2068       Если (Ar.IsLoading())
2070         Если (RootMotionSourceArray[i].IsValid() && ScriptStructLocal == ScriptStruct.Get())
2075         Иначе
2080           Объявляет — FRootMotionSource* NewSource = (FRootMotionSource*)FMemory::Malloc(ScriptStruct->GetCppStructOps()->GetSize());
2081           Вызывает ScriptStruct->InitializeStruct(NewSource)
2083           Записывает в RootMotionSourceArray[i] значение TSharedPtr<FRootMotionSource>(NewSource, FRootMotionSourceDeleter())
2087       Объявляет — void* ContainerPtr = RootMotionSourceArray[i].Get();
2089       Если (ScriptStruct->StructFlags & STRUCT_NetSerializeNative)
2091         Вызывает ScriptStruct->GetCppStructOps()->NetSerialize(Ar, Map, bOutSuccess, RootMotionSourceArray[i].Get())
2093       Иначе
2095         Вызывает checkf(false, TEXT("Serializing RootMotionSource without NetSerializeNative - not supported!"))
2098     Иначе
2100       Вызывает UE_LOGF(LogRootMotion, Error, "FRootMotionSourceGroup::NetSerialize: ScriptStruct not derived from FRootMotionSource attempted to serialize.")
2101       Вызывает Ar.SetError()
2102       Выходит из ближайшего цикла или switch — break;
2105   Иначе
2105     Если (ScriptStruct.IsError())
2107       Вызывает UE_LOGF(LogRootMotion, Error, "FRootMotionSourceGroup::NetSerialize: Invalid ScriptStruct serialized.")
2108       Вызывает Ar.SetError()
2109       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1327725"></a>

## FRootMotionSourceGroup::NetSerialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2115 · function

```
bool FRootMotionSourceGroup::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess,uint8 MaxNumRootMotionSourcesToSerialize)
```

AST · строки 2115–2152

```
2117 Вызывает FArchive_Serialize_BitfieldBool(Ar, bHasAdditiveSources)
2118 Вызывает FArchive_Serialize_BitfieldBool(Ar, bHasOverrideSources)
2119 Вызывает FArchive_Serialize_BitfieldBool(Ar, bHasOverrideSourcesWithIgnoreZAccumulate)
2120 Вызывает LastPreAdditiveVelocity.NetSerialize(Ar, Map, bOutSuccess)
2121 Вызывает FArchive_Serialize_BitfieldBool(Ar, bIsAdditiveVelocityApplied)
2122 Операция — Ar << LastAccumulatedSettings.Flags
2124 Объявляет — uint8 NumRootMotionSourcesToSerialize = FMath::Min<int32>(RootMotionSources.Num(), MaxNumRootMotionSourcesToSerialize);
2125 Объявляет — uint8 NumPendingAddRootMotionSourcesToSerialize = NumRootMotionSourcesToSerialize < MaxNumRootMotionSourcesToSerialize ? MaxNumRootMotionSourcesToSerialize - NumRootMotionSourcesToSerialize : 0;
2126 Вызывает NetSerializeRMSArray(Ar, Map, bOutSuccess, RootMotionSources, NumRootMotionSourcesToSerialize)
2127 Вызывает NetSerializeRMSArray(Ar, Map, bOutSuccess, PendingAddRootMotionSources, NumPendingAddRootMotionSourcesToSerialize)
2129 Если (Ar.IsError())
2132   Цикл — for (int32 i = RootMotionSources.Num() - 1; i >= 0; --i)
2134     Если (RootMotionSources[i].IsValid() == false)
2136       Вызывает RootMotionSources.RemoveAt(i)
2139   Цикл — for (int32 i = PendingAddRootMotionSources.Num() - 1; i >= 0; --i)
2141     Если (PendingAddRootMotionSources[i].IsValid() == false)
2143       Вызывает PendingAddRootMotionSources.RemoveAt(i)
2146   Записывает в bOutSuccess значение false
2147   Возвращает false
2150 Записывает в bOutSuccess значение true
2151 Возвращает true
```

<a id="sym-1327726"></a>

## FRootMotionSourceGroup::CullInvalidSources

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2154 · function

```
void FRootMotionSourceGroup::CullInvalidSources()
```

AST · строки 2154–2168

```
2156 Вызывает RootMotionSources.RemoveAll([](const TSharedPtr<FRootMotionSource>& RootSource) { if (RootSource.IsValid()) { if (RootSource->LocalID != (uint16)ERootMotionSourceID::Invalid) { return false; } UE_LOGF(LogRootMotion, VeryVerbose, "RootMotionSource being culled as invalid: %ls", *RootSource->ToSimpleString()); } return true; })
```

<a id="sym-1327727"></a>

## FRootMotionSourceGroup::CullInvalidSources::__anon3b4f97da0502

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2157 · function

```
FRootMotionSourceGroup::CullInvalidSources::__anon3b4f97da0502(const TSharedPtr<FRootMotionSource>& RootSource)
```

Лямбда AST · строки 2157–2167

```
2156 Захват лямбды — []
2158 Если (RootSource.IsValid())
2160   Если (RootSource->LocalID != (uint16)ERootMotionSourceID::Invalid)
2162     Возвращает false
2164   Вызывает UE_LOGF(LogRootMotion, VeryVerbose, "RootMotionSource being culled as invalid: %ls", *RootSource->ToSimpleString())
2166 Возвращает true
```

<a id="sym-1327728"></a>

## FRootMotionSourceGroup::Clear

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2170 · function

```
void FRootMotionSourceGroup::Clear()
```

AST · строки 2170–2179

```
2172 Вызывает RootMotionSources.Empty()
2173 Вызывает PendingAddRootMotionSources.Empty()
2174 Записывает в bIsAdditiveVelocityApplied значение false
2175 Записывает в bHasAdditiveSources значение false
2176 Записывает в bHasOverrideSources значение false
2177 Записывает в bHasOverrideSourcesWithIgnoreZAccumulate значение false
2178 Вызывает LastAccumulatedSettings.Clear()
```

<a id="sym-1327729"></a>

## FRootMotionSourceGroup::operator =

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2181 · function

```
FRootMotionSourceGroup & FRootMotionSourceGroup::operator =(const FRootMotionSourceGroup & Other)
```

Границы Ctags · строки 2181–2224

```
2184 Если (this != &Other)
2187   Вызывает RootMotionSources.Empty(Other.RootMotionSources.Num())
2188   Цикл — for (int i = 0; i < Other.RootMotionSources.Num(); ++i)
2190     Если (Other.RootMotionSources[i].IsValid())
2192       Объявляет — FRootMotionSource* CopyOfSourcePtr = Other.RootMotionSources[i]->Clone();
2193       Вызывает RootMotionSources.Add(TSharedPtr<FRootMotionSource>(CopyOfSourcePtr))
2195     Иначе
2197       Вызывает UE_LOGF(LogRootMotion, Warning, "RootMotionSourceGroup::operator= trying to copy bad Other RMS")
2202   Вызывает PendingAddRootMotionSources.Empty(Other.PendingAddRootMotionSources.Num())
2203   Цикл — for (int i = 0; i < Other.PendingAddRootMotionSources.Num(); ++i)
2205     Если (Other.PendingAddRootMotionSources[i].IsValid())
2207       Объявляет — FRootMotionSource* CopyOfSourcePtr = Other.PendingAddRootMotionSources[i]->Clone();
2208       Вызывает PendingAddRootMotionSources.Add(TSharedPtr<FRootMotionSource>(CopyOfSourcePtr))
2210     Иначе
2212       Вызывает UE_LOGF(LogRootMotion, Warning, "RootMotionSourceGroup::operator= trying to copy bad Other PendingAdd")
2216   Записывает в bHasAdditiveSources значение Other.bHasAdditiveSources
2217   Записывает в bHasOverrideSources значение Other.bHasOverrideSources
2218   Записывает в bHasOverrideSourcesWithIgnoreZAccumulate значение Other.bHasOverrideSourcesWithIgnoreZAccumulate
2219   Записывает в LastPreAdditiveVelocity значение Other.LastPreAdditiveVelocity
2220   Записывает в bIsAdditiveVelocityApplied значение Other.bIsAdditiveVelocityApplied
2221   Записывает в LastAccumulatedSettings значение Other.LastAccumulatedSettings
2223 Возвращает *this
```

<a id="sym-1327730"></a>

## FRootMotionSourceGroup::operator ==

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2226 · function

```
bool FRootMotionSourceGroup::operator ==(const FRootMotionSourceGroup & Other) const
```

AST · строки 2226–2281

```
2228 Если (bHasAdditiveSources != Other.bHasAdditiveSources || bHasOverrideSources != Other.bHasOverrideSources || bHasOverrideSourcesWithIgnoreZAccumulate != Other.bHasOverrideSourcesWithIgnoreZAccumulate || bIsAdditiveVelocityApplied != Other.bIsAdditiveVelocityApplied || !LastPreAdditiveVelocity.Equals(Other.LastPreAdditiveVelocity, 1.f))
2234   Возвращает false
2238 Если (RootMotionSources.Num() != Other.RootMotionSources.Num())
2240   Возвращает false
2242 Если (PendingAddRootMotionSources.Num() != Other.PendingAddRootMotionSources.Num())
2244   Возвращает false
2246 Цикл — for (int32 i = 0; i < RootMotionSources.Num(); ++i)
2248   Если (RootMotionSources[i].IsValid() == Other.RootMotionSources[i].IsValid())
2250     Если (RootMotionSources[i].IsValid())
2252       Если (!RootMotionSources[i]->MatchesAndHasSameState(Other.RootMotionSources[i].Get()))
2254         Возвращает false
2258   Иначе
2260     Возвращает false
2263 Цикл — for (int32 i = 0; i < PendingAddRootMotionSources.Num(); ++i)
2265   Если (PendingAddRootMotionSources[i].IsValid() == Other.PendingAddRootMotionSources[i].IsValid())
2267     Если (PendingAddRootMotionSources[i].IsValid())
2269       Если (!PendingAddRootMotionSources[i]->MatchesAndHasSameState(Other.PendingAddRootMotionSources[i].Get()))
2271         Возвращает false
2275   Иначе
2277     Возвращает false
2280 Возвращает true
```

<a id="sym-1327731"></a>

## FRootMotionSourceGroup::operator !=

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2283 · function

```
bool FRootMotionSourceGroup::operator !=(const FRootMotionSourceGroup & Other) const
```

AST · строки 2283–2286

```
2285 Возвращает !(FRootMotionSourceGroup::operator==(Other))
```

<a id="sym-1327732"></a>

## FRootMotionSourceGroup::AddStructReferencedObjects

Source/Runtime/Engine/Private/GameFramework/RootMotionSource.cpp, строка 2288 · function

```
void FRootMotionSourceGroup::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 2288–2305

```
2290 Перебор — for (const TSharedPtr<FRootMotionSource>& RootMotionSource : RootMotionSources)
2292   Если (RootMotionSource.IsValid())
2294     Вызывает RootMotionSource->AddReferencedObjects(Collector)
2298 Перебор — for (const TSharedPtr<FRootMotionSource>& RootMotionSource : PendingAddRootMotionSources)
2300   Если (RootMotionSource.IsValid())
2302     Вызывает RootMotionSource->AddReferencedObjects(Collector)
```

<a id="sym-1327733"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::GetRootMotionSources

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 28 · prototype

```
TArrayView<TSharedPtr<FRootMotionSource>> UE::Net::FRootMotionSourceGroupNetSerializer::GetRootMotionSources(FRootMotionSourceGroup & ArrayContainer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327768)

<a id="sym-1327734"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::SetRootMotionSourcesNum

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 29 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::SetRootMotionSourcesNum(FRootMotionSourceGroup & ArrayContainer,SIZE_T Num)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327769)

<a id="sym-1327735"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::GetPendingRootMotionSources

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 31 · prototype

```
TArrayView<TSharedPtr<FRootMotionSource>> UE::Net::FRootMotionSourceGroupNetSerializer::GetPendingRootMotionSources(FRootMotionSourceGroup & ArrayContainer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327770)

<a id="sym-1327736"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::SetPendingRootMotionSourcesNum

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 32 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::SetPendingRootMotionSourcesNum(FRootMotionSourceGroup & ArrayContainer,SIZE_T Num)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327771)

<a id="sym-1327737"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Serialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 82 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327756)

<a id="sym-1327738"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Deserialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 83 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327757)

<a id="sym-1327739"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::SerializeDelta

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 85 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327758)

<a id="sym-1327740"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::DeserializeDelta

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 86 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327759)

<a id="sym-1327741"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Quantize

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 88 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327760)

<a id="sym-1327742"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Dequantize

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 89 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327761)

<a id="sym-1327743"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::IsEqual

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 91 · prototype

```
bool UE::Net::FRootMotionSourceGroupNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327762)

<a id="sym-1327744"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Validate

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 92 · prototype

```
bool UE::Net::FRootMotionSourceGroupNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327763)

<a id="sym-1327745"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::CloneDynamicState

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 94 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327764)

<a id="sym-1327746"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 95 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327765)

<a id="sym-1327747"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::CollectNetReferences

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 97 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327766)

<a id="sym-1327748"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::InitTypeCache

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 99 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::InitTypeCache()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327767)

<a id="sym-1327749"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 105 · prototype

```
UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327772)

<a id="sym-1327750"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 106 · prototype

```
UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327773)

<a id="sym-1327751"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 109 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327774)

<a id="sym-1327752"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 110 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327775)

<a id="sym-1327753"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 111 · prototype

```
void UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327776)

<a id="sym-1327754"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 114 · prototype

```
UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RootMotionSourceGroup,FRootMotionSourceGroupNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1327755"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 127 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FRootMotionSourceGroupNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1327756"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Serialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 129 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 129–156

```
131 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
133 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
135 Вызывает Writer.WriteBits(Source.Flags.RootMotionSourceSettings, 8U)
136 Вызывает Writer.WriteBits(Source.Flags.PropertyFlags, EPropertyFlags::BitCount)
139 Объявляет — FNetSerializeArgs SerializeArgs = Args;
140 Записывает в SerializeArgs.Source значение NetSerializerValuePointer(&Source.LastPreAdditiveVelocity)
141 Записывает в SerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(QuantizedVectorNetSerializer->DefaultConfig)
142 Вызывает QuantizedVectorNetSerializer->Serialize(Context, SerializeArgs)
146 Объявляет — FNetSerializeArgs SerializeArgs = Args;
147 Записывает в SerializeArgs.Source значение NetSerializerValuePointer(&Source.RootMotionSources)
148 Вызывает RootMotionSourcesSerializer::Serialize(Context, SerializeArgs)
152 Объявляет — FNetSerializeArgs SerializeArgs = Args;
153 Записывает в SerializeArgs.Source значение NetSerializerValuePointer(&Source.PendingRootMotionSources)
154 Вызывает PendingRootMotionSourcesSerializer::Serialize(Context, SerializeArgs)
```

<a id="sym-1327757"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Deserialize

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 158 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 158–203

```
160 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
162 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
165 Записывает в Target.Flags.RootMotionSourceSettings значение Reader.ReadBits(8U)
166 Записывает в Target.Flags.PropertyFlags значение Reader.ReadBits(EPropertyFlags::BitCount)
167 Если (Context.HasErrorOrOverflow())
169   Завершает вызов без значения
174 Объявляет — FNetDeserializeArgs DeserializeArgs = Args;
175 Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&Target.LastPreAdditiveVelocity)
176 Записывает в DeserializeArgs.NetSerializerConfig значение NetSerializerConfigParam(QuantizedVectorNetSerializer->DefaultConfig)
177 Вызывает QuantizedVectorNetSerializer->Deserialize(Context, DeserializeArgs)
178 Если (Context.HasErrorOrOverflow())
180   Завершает вызов без значения
185 Объявляет — FNetDeserializeArgs DeserializeArgs = Args;
186 Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&Target.RootMotionSources)
187 Вызывает RootMotionSourcesSerializer::Deserialize(Context, DeserializeArgs)
188 Если (Context.HasErrorOrOverflow())
190   Завершает вызов без значения
195 Объявляет — FNetDeserializeArgs DeserializeArgs = Args;
196 Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&Target.PendingRootMotionSources)
197 Вызывает PendingRootMotionSourcesSerializer::Deserialize(Context, DeserializeArgs)
198 Если (Context.HasErrorOrOverflow())
200   Завершает вызов без значения
```

<a id="sym-1327758"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::SerializeDelta

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 205 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 205–240

```
207 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
208 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<const QuantizedType*>(Args.Prev);
210 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
212 Объявляет — const bool bFlagsAreDifferent = (Value.Flags.RootMotionSourceSettings != PrevValue.Flags.RootMotionSourceSettings) || (Value.Flags.PropertyFlags != PrevValue.Flags.PropertyFlags);
213 Если (Writer.WriteBool(bFlagsAreDifferent))
215   Вызывает Writer.WriteBits(Value.Flags.RootMotionSourceSettings, 8U)
216   Вызывает Writer.WriteBits(Value.Flags.PropertyFlags, EPropertyFlags::BitCount)
220 Объявляет — FNetSerializeDeltaArgs SerializeDeltaArgs = Args;
221 Записывает в SerializeDeltaArgs.Source значение NetSerializerValuePointer(&Value.LastPreAdditiveVelocity)
222 Записывает в SerializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.LastPreAdditiveVelocity)
223 Записывает в SerializeDeltaArgs.NetSerializerConfig значение NetSerializerConfigParam(QuantizedVectorNetSerializer->DefaultConfig)
224 Вызывает QuantizedVectorNetSerializer->SerializeDelta(Context, SerializeDeltaArgs)
228 Объявляет — FNetSerializeDeltaArgs SerializeDeltaArgs = Args;
229 Записывает в SerializeDeltaArgs.Source значение NetSerializerValuePointer(&Value.RootMotionSources)
230 Записывает в SerializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.RootMotionSources)
231 Вызывает RootMotionSourcesSerializer::SerializeDelta(Context, SerializeDeltaArgs)
235 Объявляет — FNetSerializeDeltaArgs SerializeDeltaArgs = Args;
236 Записывает в SerializeDeltaArgs.Source значение NetSerializerValuePointer(&Value.PendingRootMotionSources)
237 Записывает в SerializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.PendingRootMotionSources)
238 Вызывает PendingRootMotionSourcesSerializer::SerializeDelta(Context, SerializeDeltaArgs)
```

<a id="sym-1327759"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::DeserializeDelta

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 242 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 242–293

```
244 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
245 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<const QuantizedType*>(Args.Prev);
247 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
249 Записывает в Target.Flags значение PrevValue.Flags
250 Если (Reader.ReadBool())
252   Записывает в Target.Flags.RootMotionSourceSettings значение Reader.ReadBits(8U)
253   Записывает в Target.Flags.PropertyFlags значение Reader.ReadBits(EPropertyFlags::BitCount)
254   Если (Context.HasErrorOrOverflow())
256     Завершает вызов без значения
261 Объявляет — FNetDeserializeDeltaArgs DeserializeDeltaArgs = Args;
262 Записывает в DeserializeDeltaArgs.Target значение NetSerializerValuePointer(&Target.LastPreAdditiveVelocity)
263 Записывает в DeserializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.LastPreAdditiveVelocity)
264 Записывает в DeserializeDeltaArgs.NetSerializerConfig значение NetSerializerConfigParam(QuantizedVectorNetSerializer->DefaultConfig)
265 Вызывает QuantizedVectorNetSerializer->DeserializeDelta(Context, DeserializeDeltaArgs)
266 Если (Context.HasErrorOrOverflow())
268   Завершает вызов без значения
273 Объявляет — FNetDeserializeDeltaArgs DeserializeDeltaArgs = Args;
274 Записывает в DeserializeDeltaArgs.Target значение NetSerializerValuePointer(&Target.RootMotionSources)
275 Записывает в DeserializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.RootMotionSources)
276 Вызывает RootMotionSourcesSerializer::DeserializeDelta(Context, DeserializeDeltaArgs)
277 Если (Context.HasErrorOrOverflow())
279   Завершает вызов без значения
284 Объявляет — FNetDeserializeDeltaArgs DeserializeDeltaArgs = Args;
285 Записывает в DeserializeDeltaArgs.Target значение NetSerializerValuePointer(&Target.PendingRootMotionSources)
286 Записывает в DeserializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.PendingRootMotionSources)
287 Вызывает PendingRootMotionSourcesSerializer::DeserializeDelta(Context, DeserializeDeltaArgs)
288 Если (Context.HasErrorOrOverflow())
290   Завершает вызов без значения
```

<a id="sym-1327760"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Quantize

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 295 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 295–338

```
297 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
298 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
301 Записывает в Target.Flags.RootMotionSourceSettings значение Source.LastAccumulatedSettings.Flags
302 Записывает в Target.Flags.PropertyFlags значение 0U
303 Обновляет Target.Flags.PropertyFlags операцией |= с (Source.bHasAdditiveSources ? EPropertyFlags::HasAdditiveSources : 0U)
304 Обновляет Target.Flags.PropertyFlags операцией |= с (Source.bHasOverrideSources ? EPropertyFlags::HasOverrideSources : 0U)
305 Обновляет Target.Flags.PropertyFlags операцией |= с (Source.bHasOverrideSourcesWithIgnoreZAccumulate ? EPropertyFlags::HasOverrideSourcesWithIgnoreZAccumulate : 0U)
306 Обновляет Target.Flags.PropertyFlags операцией |= с (Source.bIsAdditiveVelocityApplied ? EPropertyFlags::IsAdditiveVelocityApplied : 0U)
310 Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
311 Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&Source.LastPreAdditiveVelocity)
312 Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&Target.LastPreAdditiveVelocity)
313 Записывает в QuantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(QuantizedVectorNetSerializer->DefaultConfig)
314 Вызывает QuantizedVectorNetSerializer->Quantize(Context, QuantizeArgs)
318 Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
320 Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&Target.RootMotionSources)
321 Вызывает RootMotionSourcesSerializer::Quantize(Context, QuantizeArgs)
322 Если (Context.HasError())
324   Завершает вызов без значения
329 Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
331 Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&Target.PendingRootMotionSources)
332 Вызывает PendingRootMotionSourcesSerializer::Quantize(Context, QuantizeArgs)
333 Если (Context.HasError())
335   Завершает вызов без значения
```

<a id="sym-1327761"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Dequantize

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 340 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 340–372

```
342 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
343 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
346 Записывает в Target.LastAccumulatedSettings.Flags значение Source.Flags.RootMotionSourceSettings
347 Записывает в Target.bHasAdditiveSources значение (Source.Flags.PropertyFlags & EPropertyFlags::HasAdditiveSources) != 0U
348 Записывает в Target.bHasOverrideSources значение (Source.Flags.PropertyFlags & EPropertyFlags::HasOverrideSources) != 0U
349 Записывает в Target.bHasOverrideSourcesWithIgnoreZAccumulate значение (Source.Flags.PropertyFlags & EPropertyFlags::HasOverrideSourcesWithIgnoreZAccumulate) != 0U
350 Записывает в Target.bIsAdditiveVelocityApplied значение (Source.Flags.PropertyFlags & EPropertyFlags::IsAdditiveVelocityApplied) != 0U
354 Объявляет — FNetDequantizeArgs DequantizeArgs = Args;
355 Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(&Source.LastPreAdditiveVelocity)
356 Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&Target.LastPreAdditiveVelocity)
357 Записывает в DequantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(QuantizedVectorNetSerializer->DefaultConfig)
358 Вызывает QuantizedVectorNetSerializer->Dequantize(Context, DequantizeArgs)
362 Объявляет — FNetDequantizeArgs DequantizeArgs = Args;
363 Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(&Source.RootMotionSources)
364 Вызывает RootMotionSourcesSerializer::Dequantize(Context, DequantizeArgs)
368 Объявляет — FNetDequantizeArgs DequantizeArgs = Args;
369 Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(&Source.PendingRootMotionSources)
370 Вызывает PendingRootMotionSourcesSerializer::Dequantize(Context, DequantizeArgs)
```

<a id="sym-1327762"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::IsEqual

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 374 · function

```
bool UE::Net::FRootMotionSourceGroupNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 374–423

```
376 Если (Args.bStateIsQuantized)
378   Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
379   Объявляет — const QuantizedType& ValueA = *reinterpret_cast<const QuantizedType*>(Args.Source0);
380   Объявляет — const QuantizedType& ValueB = *reinterpret_cast<const QuantizedType*>(Args.Source1);
382   Объявляет — bool bFlagsAreDifferent = false;
383   Обновляет bFlagsAreDifferent операцией |= с ValueA.Flags.RootMotionSourceSettings != ValueB.Flags.RootMotionSourceSettings
384   Обновляет bFlagsAreDifferent операцией |= с ValueA.Flags.PropertyFlags != ValueB.Flags.PropertyFlags
385   Если (bFlagsAreDifferent)
387     Возвращает false
390   Если (0 != FPlatformMemory::Memcmp(&ValueA.LastPreAdditiveVelocity, &ValueB.LastPreAdditiveVelocity, sizeof(FQuantizedVelocity)))
392     Возвращает false
396   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
397   Записывает в IsEqualArgs.Source0 значение NetSerializerValuePointer(&ValueA.RootMotionSources)
398   Записывает в IsEqualArgs.Source1 значение NetSerializerValuePointer(&ValueB.RootMotionSources)
399   Если (!RootMotionSourcesSerializer::IsEqual(Context, IsEqualArgs))
401     Возвращает false
406   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
407   Записывает в IsEqualArgs.Source0 значение NetSerializerValuePointer(&ValueA.PendingRootMotionSources)
408   Записывает в IsEqualArgs.Source1 значение NetSerializerValuePointer(&ValueB.PendingRootMotionSources)
409   Если (!PendingRootMotionSourcesSerializer::IsEqual(Context, IsEqualArgs))
411     Возвращает false
415 Иначе
417   Объявляет — const SourceType& ValueA = *reinterpret_cast<const SourceType*>(Args.Source0);
418   Объявляет — const SourceType& ValueB = *reinterpret_cast<const SourceType*>(Args.Source1);
419   Возвращает ValueA == ValueB
422 Возвращает true
```

<a id="sym-1327763"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::Validate

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 425 · function

```
bool UE::Net::FRootMotionSourceGroupNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 425–451

```
427 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
430 Объявляет — FNetValidateArgs ValidateArgs = Args;
431 Записывает в ValidateArgs.Source значение NetSerializerValuePointer(&Source.LastPreAdditiveVelocity)
432 Записывает в ValidateArgs.NetSerializerConfig значение NetSerializerConfigParam(QuantizedVectorNetSerializer->DefaultConfig)
433 Если (!QuantizedVectorNetSerializer->Validate(Context, ValidateArgs))
435   Возвращает false
440 Если (!RootMotionSourcesSerializer::Validate(Context, Args))
442   Возвращает false
445 Если (!PendingRootMotionSourcesSerializer::Validate(Context, Args))
447   Возвращает false
450 Возвращает true
```

<a id="sym-1327764"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::CloneDynamicState

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 453 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 453–471

```
455 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
456 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
459 Объявляет — FNetCloneDynamicStateArgs CloneArgs = Args;
460 Записывает в CloneArgs.Source значение NetSerializerValuePointer(&Source.RootMotionSources)
461 Записывает в CloneArgs.Target значение NetSerializerValuePointer(&Target.RootMotionSources)
462 Вызывает RootMotionSourcesSerializer::CloneDynamicState(Context, CloneArgs)
466 Объявляет — FNetCloneDynamicStateArgs CloneArgs = Args;
467 Записывает в CloneArgs.Source значение NetSerializerValuePointer(&Source.PendingRootMotionSources)
468 Записывает в CloneArgs.Target значение NetSerializerValuePointer(&Target.PendingRootMotionSources)
469 Вызывает PendingRootMotionSourcesSerializer::CloneDynamicState(Context, CloneArgs)
```

<a id="sym-1327765"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 473 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 473–488

```
475 Объявляет — QuantizedType& Source = *reinterpret_cast<QuantizedType*>(Args.Source);
478 Объявляет — FNetFreeDynamicStateArgs FreeArgs = Args;
479 Записывает в FreeArgs.Source значение NetSerializerValuePointer(&Source.RootMotionSources)
480 Вызывает RootMotionSourcesSerializer::FreeDynamicState(Context, FreeArgs)
484 Объявляет — FNetFreeDynamicStateArgs FreeArgs = Args;
485 Записывает в FreeArgs.Source значение NetSerializerValuePointer(&Source.PendingRootMotionSources)
486 Вызывает PendingRootMotionSourcesSerializer::FreeDynamicState(Context, FreeArgs)
```

<a id="sym-1327766"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::CollectNetReferences

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 490 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 490–505

```
492 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
495 Объявляет — FNetCollectReferencesArgs CollectNetReferencesArgs = Args;
496 Записывает в CollectNetReferencesArgs.Source значение NetSerializerValuePointer(&Source.RootMotionSources)
497 Вызывает RootMotionSourcesSerializer::CollectNetReferences(Context, CollectNetReferencesArgs)
501 Объявляет — FNetCollectReferencesArgs CollectNetReferencesArgs = Args;
502 Записывает в CollectNetReferencesArgs.Source значение NetSerializerValuePointer(&Source.PendingRootMotionSources)
503 Вызывает PendingRootMotionSourcesSerializer::CollectNetReferences(Context, CollectNetReferencesArgs)
```

<a id="sym-1327767"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::InitTypeCache

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 507 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::InitTypeCache()
```

AST · строки 507–515

```
510 Если (bIsPostFreezeCalled)
513   Вызывает RootMotionSourcesSerializer::InitTypeCache<FRootMotionSourceGroupNetSerializer>()
```

<a id="sym-1327768"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::GetRootMotionSources

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 517 · function

```
TArrayView<TSharedPtr<FRootMotionSource>> UE::Net::FRootMotionSourceGroupNetSerializer::GetRootMotionSources(FRootMotionSourceGroup & ArrayContainer)
```

Возвращает результат MakeArrayView с аргументами ArrayContainer.RootMotionSources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает MakeArrayView(ArrayContainer.RootMotionSources)
```

<a id="sym-1327769"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::SetRootMotionSourcesNum

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 522 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::SetRootMotionSourcesNum(FRootMotionSourceGroup & ArrayContainer,SIZE_T Num)
```

AST · строки 522–525

```
524 Вызывает ArrayContainer.RootMotionSources.SetNum(static_cast<SSIZE_T>(Num))
```

<a id="sym-1327770"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::GetPendingRootMotionSources

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 527 · function

```
TArrayView<TSharedPtr<FRootMotionSource>> UE::Net::FRootMotionSourceGroupNetSerializer::GetPendingRootMotionSources(FRootMotionSourceGroup & ArrayContainer)
```

Возвращает результат MakeArrayView с аргументами ArrayContainer.PendingAddRootMotionSources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает MakeArrayView(ArrayContainer.PendingAddRootMotionSources)
```

<a id="sym-1327771"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::SetPendingRootMotionSourcesNum

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 532 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::SetPendingRootMotionSourcesNum(FRootMotionSourceGroup & ArrayContainer,SIZE_T Num)
```

AST · строки 532–535

```
534 Вызывает ArrayContainer.PendingAddRootMotionSources.SetNum(static_cast<SSIZE_T>(Num))
```

<a id="sym-1327772"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 537 · function

```
UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

Границы Ctags · строки 537–540

```
539 Пустое тело функции.
```

<a id="sym-1327773"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 542 · function

```
UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_RootMotionSourceGroup. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 542–545

```
544 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RootMotionSourceGroup)
```

<a id="sym-1327774"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 547 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_RootMotionSourceGroup. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 547–550

```
549 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RootMotionSourceGroup)
```

<a id="sym-1327775"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 552 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Выполняет присваивание bIsPostFreezeCalled из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 552–555

```
554 Записывает в bIsPostFreezeCalled значение true
```

<a id="sym-1327776"></a>

## UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated

Source/Runtime/Engine/Private/GameFramework/RootMotionSourceGroupNetSerializer.cpp, строка 557 · function

```
void UE::Net::FRootMotionSourceGroupNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated()
```

Передаёт управление UE::Net::FRootMotionSourceGroupNetSerializer::InitTypeCache без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 557–560

```
559 Вызывает UE::Net::FRootMotionSourceGroupNetSerializer::InitTypeCache()
```

<a id="sym-1327777"></a>

## ULocalPlayerSaveGame::LoadOrCreateSaveGameForLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 10 · function

```
ULocalPlayerSaveGame * ULocalPlayerSaveGame::LoadOrCreateSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,APlayerController * LocalPlayerController,const FString & SlotName)
```

AST · строки 10–21

```
12 Объявляет — const ULocalPlayer* LocalPlayer = LocalPlayerController ? LocalPlayerController->GetLocalPlayer() : nullptr;
14 Если (!ensure(LocalPlayer))
16   Вызывает UE_LOGF(LogPlayerManagement, Error, "LoadOrCreateSaveGameForLocalPlayer called with null or remote player controller!")
17   Возвращает nullptr
20 Возвращает LoadOrCreateSaveGameForLocalPlayer(SaveGameClass, LocalPlayer, SlotName)
```

<a id="sym-1327778"></a>

## ULocalPlayerSaveGame::LoadOrCreateSaveGameForLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 23 · function

```
ULocalPlayerSaveGame * ULocalPlayerSaveGame::LoadOrCreateSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,const ULocalPlayer * LocalPlayer,const FString & SlotName)
```

AST · строки 23–56

```
25 Если (!ensure(LocalPlayer))
27   Вызывает UE_LOGF(LogPlayerManagement, Error, "LoadOrCreateSaveGame called with null local player!")
28   Возвращает nullptr
31 Если (!ensure(SaveGameClass))
33   Вызывает UE_LOGF(LogPlayerManagement, Error, "LoadOrCreateSaveGame called with null SaveGameClass!")
34   Возвращает nullptr
37 Если (!ensure(SlotName.Len() > 0))
39   Вызывает UE_LOGF(LogPlayerManagement, Error, "LoadOrCreateSaveGame called with empty slot name!")
40   Возвращает nullptr
43 Объявляет — int32 UserIndex = LocalPlayer->GetPlatformUserIndex();
46 Объявляет — ULocalPlayerSaveGame* LoadedSave = nullptr;
47 Объявляет — USaveGame* BaseSave = nullptr;
48 Если (UGameplayStatics::DoesSaveGameExist(SlotName, UserIndex))
50   Записывает в BaseSave значение UGameplayStatics::LoadGameFromSlot(SlotName, UserIndex)
53 Записывает в LoadedSave значение ProcessLoadedSave(BaseSave, SlotName, UserIndex, SaveGameClass, LocalPlayer)
55 Возвращает LoadedSave
```

<a id="sym-1327779"></a>

## ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 58 · function

```
bool ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,APlayerController * LocalPlayerController,const FString & SlotName,FOnLocalPlayerSaveGameLoaded Delegate)
```

AST · строки 58–76

```
60 Объявляет — const ULocalPlayer* LocalPlayer = LocalPlayerController ? LocalPlayerController->GetLocalPlayer() : nullptr;
62 Если (!ensure(LocalPlayer))
64   Вызывает UE_LOGF(LogPlayerManagement, Error, "AsyncLoadOrCreateSaveGameForLocalPlayer called with null or remote player controller!")
65   Возвращает false
69 Объявляет — FOnLocalPlayerSaveGameLoadedNative Lambda = FOnLocalPlayerSaveGameLoadedNative::CreateLambda([Delegate] (ULocalPlayerSaveGame* LoadedSave) { Delegate.ExecuteIfBound(LoadedSave); });
75 Возвращает AsyncLoadOrCreateSaveGameForLocalPlayer(SaveGameClass, LocalPlayer, SlotName, Lambda)
```

<a id="sym-1327780"></a>

## ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer::__anonac7f45380102

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 71 · function

```
ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer::__anonac7f45380102(ULocalPlayerSaveGame* LoadedSave)
```

Лямбда AST · строки 71–73

```
69 Захват лямбды — [Delegate]
72 Вызывает Delegate.ExecuteIfBound(LoadedSave)
```

<a id="sym-1327781"></a>

## ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 78 · function

```
bool ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,const ULocalPlayer * LocalPlayer,const FString & SlotName,FOnLocalPlayerSaveGameLoadedNative Delegate)
```

AST · строки 78–109

```
80 Если (!ensure(LocalPlayer))
82   Вызывает UE_LOGF(LogPlayerManagement, Error, "AsyncLoadOrCreateSaveGame called with null local player!")
83   Возвращает false
86 Если (!ensure(SaveGameClass))
88   Вызывает UE_LOGF(LogPlayerManagement, Error, "AsyncLoadOrCreateSaveGame called with null SaveGameClass!")
89   Возвращает false
92 Если (!ensure(SlotName.Len() > 0))
94   Вызывает UE_LOGF(LogPlayerManagement, Error, "AsyncLoadOrCreateSaveGame called with empty slot name!")
95   Возвращает false
98 Объявляет — FAsyncLoadGameFromSlotDelegate Lambda = FAsyncLoadGameFromSlotDelegate::CreateWeakLambda(LocalPlayer, [LocalPlayer, Delegate, SaveGameClass] (const FString& SlotName, const int32 UserIndex, USaveGame* BaseSave) { ULocalPlayerSaveGame* LoadedSave = ProcessLoadedSave(BaseSave, SlotName, UserIndex, SaveGameClass, LocalPlayer); Delegate.ExecuteIfBound(LoadedSave); });
106 Вызывает UGameplayStatics::AsyncLoadGameFromSlot(SlotName, LocalPlayer->GetPlatformUserIndex(), Lambda)
108 Возвращает true
```

<a id="sym-1327782"></a>

## ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer::__anonac7f45380202

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 100 · function

```
ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer::__anonac7f45380202(const FString& SlotName, const int32 UserIndex, USaveGame* BaseSave)
```

Лямбда AST · строки 100–104

```
98 Захват лямбды — [LocalPlayer, Delegate, SaveGameClass]
101 Объявляет — ULocalPlayerSaveGame* LoadedSave = ProcessLoadedSave(BaseSave, SlotName, UserIndex, SaveGameClass, LocalPlayer);
103 Вызывает Delegate.ExecuteIfBound(LoadedSave)
```

<a id="sym-1327783"></a>

## ULocalPlayerSaveGame::ProcessLoadedSave

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 111 · function

```
ULocalPlayerSaveGame * ULocalPlayerSaveGame::ProcessLoadedSave(USaveGame * BaseSave,const FString & SlotName,const int32 UserIndex,TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,const ULocalPlayer * LocalPlayer)
```

AST · строки 111–130

```
113 Объявляет — ULocalPlayerSaveGame* LoadedSave = Cast<ULocalPlayerSaveGame>(BaseSave);
114 Если (BaseSave && (!LoadedSave || !LoadedSave->IsA(SaveGameClass.Get())))
116   Вызывает UE_LOGF(LogPlayerManagement, Warning, "ProcessLoadedSave found invalid save game object %ls in slot %ls for player %d!", *GetNameSafe(LoadedSave), *SlotName, UserIndex)
117   Записывает в LoadedSave значение nullptr
120 Если (LoadedSave == nullptr)
122   Записывает в LoadedSave значение CreateNewSaveGameForLocalPlayer(SaveGameClass, LocalPlayer, SlotName)
124 Иначе
126   Вызывает LoadedSave->InitializeSaveGame(LocalPlayer, SlotName, true)
129 Возвращает LoadedSave
```

<a id="sym-1327784"></a>

## ULocalPlayerSaveGame::CreateNewSaveGameForLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 132 · function

```
ULocalPlayerSaveGame * ULocalPlayerSaveGame::CreateNewSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,const ULocalPlayer * LocalPlayer,const FString & SlotName)
```

AST · строки 132–140

```
134 Объявляет — ULocalPlayerSaveGame* LoadedSave = Cast<ULocalPlayerSaveGame>(UGameplayStatics::CreateSaveGameObject(SaveGameClass));
135 Если (ensure(LoadedSave))
137   Вызывает LoadedSave->InitializeSaveGame(LocalPlayer, SlotName, false)
139 Возвращает LoadedSave
```

<a id="sym-1327785"></a>

## ULocalPlayerSaveGame::SaveGameToSlotForLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 142 · function

```
bool ULocalPlayerSaveGame::SaveGameToSlotForLocalPlayer()
```

AST · строки 142–166

```
145 Если (!ensure(GetLocalPlayer()))
147   Вызывает UE_LOGF(LogPlayerManagement, Error, "SaveGameToSlotForLocalPlayer called with null local player!")
148   Возвращает false
151 Объявляет — int32 RequestUserIndex = GetPlatformUserIndex();
152 Объявляет — FString RequestSlotName = GetSaveSlotName();
153 Если (!ensure(RequestSlotName.Len() > 0))
155   Вызывает UE_LOGF(LogPlayerManagement, Error, "SaveGameToSlotForLocalPlayer called with empty slot name!")
156   Возвращает false
159 Вызывает HandlePreSave()
161 Объявляет — bool bSuccess = UGameplayStatics::SaveGameToSlot(this, RequestSlotName, RequestUserIndex);
163 Вызывает ProcessSaveComplete(RequestSlotName, RequestUserIndex, bSuccess, CurrentSaveRequest)
165 Возвращает true
```

<a id="sym-1327786"></a>

## ULocalPlayerSaveGame::AsyncSaveGameToSlotForLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 168 · function

```
bool ULocalPlayerSaveGame::AsyncSaveGameToSlotForLocalPlayer()
```

AST · строки 168–193

```
171 Если (!ensure(GetLocalPlayer()))
173   Вызывает UE_LOGF(LogPlayerManagement, Error, "AsyncSaveGameToSlotForLocalPlayer called with null local player!")
174   Возвращает false
177 Объявляет — int32 RequestUserIndex = GetPlatformUserIndex();
178 Объявляет — FString RequestSlotName = GetSaveSlotName();
179 Если (!ensure(RequestSlotName.Len() > 0))
181   Вызывает UE_LOGF(LogPlayerManagement, Error, "AsyncSaveGameToSlotForLocalPlayer called with empty slot name!")
182   Возвращает false
185 Вызывает HandlePreSave()
188 Объявляет — FAsyncSaveGameToSlotDelegate SavedDelegate;
189 Вызывает SavedDelegate.BindUObject(this, &ULocalPlayerSaveGame::ProcessSaveComplete, CurrentSaveRequest)
190 Вызывает UGameplayStatics::AsyncSaveGameToSlot(this, RequestSlotName, RequestUserIndex, SavedDelegate)
192 Возвращает true
```

<a id="sym-1327787"></a>

## ULocalPlayerSaveGame::ProcessSaveComplete

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 195 · function

```
void ULocalPlayerSaveGame::ProcessSaveComplete(const FString & SlotName,const int32 UserIndex,bool bSuccess,int32 SaveRequest)
```

AST · строки 195–211

```
199 Если (bSuccess)
201   Вызывает ensure(CurrentSaveRequest > LastSuccessfulSaveRequest)
202   Записывает в LastSuccessfulSaveRequest значение SaveRequest
204 Иначе
206   Вызывает ensure(CurrentSaveRequest > LastErrorSaveRequest)
207   Записывает в LastErrorSaveRequest значение SaveRequest
210 Вызывает HandlePostSave(bSuccess)
```

<a id="sym-1327788"></a>

## ULocalPlayerSaveGame::GetLocalPlayerController

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 213 · function

```
APlayerController * ULocalPlayerSaveGame::GetLocalPlayerController() const
```

AST · строки 213–221

```
215 Если (OwningPlayer)
217   Возвращает OwningPlayer->GetPlayerController(nullptr)
220 Возвращает nullptr
```

<a id="sym-1327789"></a>

## ULocalPlayerSaveGame::GetLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 223 · function

```
const ULocalPlayer * ULocalPlayerSaveGame::GetLocalPlayer() const
```

AST · строки 223–226

```
225 Возвращает OwningPlayer
```

<a id="sym-1327790"></a>

## ULocalPlayerSaveGame::SetLocalPlayer

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 228 · function

```
void ULocalPlayerSaveGame::SetLocalPlayer(const ULocalPlayer * LocalPlayer)
```

Выполняет присваивание OwningPlayer из LocalPlayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–231

```
230 Записывает в OwningPlayer значение LocalPlayer
```

<a id="sym-1327791"></a>

## ULocalPlayerSaveGame::GetPlatformUserId

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 233 · function

```
FPlatformUserId ULocalPlayerSaveGame::GetPlatformUserId() const
```

AST · строки 233–241

```
235 Если (OwningPlayer)
237   Возвращает OwningPlayer->GetPlatformUserId()
240 Возвращает FPlatformUserId()
```

<a id="sym-1327792"></a>

## ULocalPlayerSaveGame::GetPlatformUserIndex

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 243 · function

```
int32 ULocalPlayerSaveGame::GetPlatformUserIndex() const
```

AST · строки 243–251

```
245 Если (OwningPlayer)
247   Возвращает OwningPlayer->GetPlatformUserIndex()
250 Возвращает INDEX_NONE
```

<a id="sym-1327793"></a>

## ULocalPlayerSaveGame::GetSaveSlotName

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 253 · function

```
FString ULocalPlayerSaveGame::GetSaveSlotName() const
```

AST · строки 253–256

```
255 Возвращает SaveSlotName
```

<a id="sym-1327794"></a>

## ULocalPlayerSaveGame::SetSaveSlotName

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 258 · function

```
void ULocalPlayerSaveGame::SetSaveSlotName(const FString & SlotName)
```

Выполняет присваивание SaveSlotName из SlotName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в SaveSlotName значение SlotName
```

<a id="sym-1327795"></a>

## ULocalPlayerSaveGame::GetSavedDataVersion

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 263 · function

```
int32 ULocalPlayerSaveGame::GetSavedDataVersion() const
```

AST · строки 263–266

```
265 Возвращает SavedDataVersion
```

<a id="sym-1327796"></a>

## ULocalPlayerSaveGame::GetInvalidDataVersion

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 268 · function

```
int32 ULocalPlayerSaveGame::GetInvalidDataVersion() const
```

AST · строки 268–271

```
270 Возвращает -1
```

<a id="sym-1327797"></a>

## ULocalPlayerSaveGame::GetLatestDataVersion

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 273 · function

```
int32 ULocalPlayerSaveGame::GetLatestDataVersion() const
```

AST · строки 273–277

```
276 Возвращает 0
```

<a id="sym-1327798"></a>

## ULocalPlayerSaveGame::WasLoaded

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 279 · function

```
bool ULocalPlayerSaveGame::WasLoaded() const
```

AST · строки 279–282

```
281 Возвращает LoadedDataVersion != GetInvalidDataVersion()
```

<a id="sym-1327799"></a>

## ULocalPlayerSaveGame::IsSaveInProgress

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 284 · function

```
bool ULocalPlayerSaveGame::IsSaveInProgress() const
```

AST · строки 284–288

```
287 Возвращает (CurrentSaveRequest > LastErrorSaveRequest) && (CurrentSaveRequest > LastSuccessfulSaveRequest)
```

<a id="sym-1327800"></a>

## ULocalPlayerSaveGame::WasLastSaveSuccessful

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 290 · function

```
bool ULocalPlayerSaveGame::WasLastSaveSuccessful() const
```

AST · строки 290–293

```
292 Возвращает (WasSaveRequested() && LastSuccessfulSaveRequest > LastErrorSaveRequest)
```

<a id="sym-1327801"></a>

## ULocalPlayerSaveGame::WasSaveRequested

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 295 · function

```
bool ULocalPlayerSaveGame::WasSaveRequested() const
```

Результат определяет оператор > для левого операнда CurrentSaveRequest и правого операнда 0.

AST · строки 295–298

```
297 Возвращает CurrentSaveRequest > 0
```

<a id="sym-1327802"></a>

## ULocalPlayerSaveGame::InitializeSaveGame

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 300 · function

```
void ULocalPlayerSaveGame::InitializeSaveGame(const ULocalPlayer * LocalPlayer,FString InSlotName,bool bWasLoaded)
```

AST · строки 300–314

```
302 Вызывает SetLocalPlayer(LocalPlayer)
303 Вызывает SetSaveSlotName(InSlotName)
305 Если (bWasLoaded)
307   Записывает в LoadedDataVersion значение SavedDataVersion
308   Вызывает HandlePostLoad()
310 Иначе
312   Вызывает ResetToDefault()
```

<a id="sym-1327803"></a>

## ULocalPlayerSaveGame::ResetToDefault

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 316 · function

```
void ULocalPlayerSaveGame::ResetToDefault()
```

AST · строки 316–322

```
318 Записывает в SavedDataVersion значение GetInvalidDataVersion()
319 Записывает в LoadedDataVersion значение SavedDataVersion
321 Вызывает OnResetToDefault()
```

<a id="sym-1327804"></a>

## ULocalPlayerSaveGame::HandlePostLoad

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 324 · function

```
void ULocalPlayerSaveGame::HandlePostLoad()
```

Передаёт управление OnPostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 324–329

```
328 Вызывает OnPostLoad()
```

<a id="sym-1327805"></a>

## ULocalPlayerSaveGame::HandlePreSave

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 331 · function

```
void ULocalPlayerSaveGame::HandlePreSave()
```

AST · строки 331–341

```
333 Вызывает OnPreSave()
337 Записывает в SavedDataVersion значение GetLatestDataVersion()
338 Операция — CurrentSaveRequest++
340 Вызывает UE_LOGF(LogPlayerManagement, Verbose, "Starting to save game %ls request %d to slot %ls for user %d", *GetName(), CurrentSaveRequest, *GetSaveSlotName(), GetPlatformUserIndex())
```

<a id="sym-1327806"></a>

## ULocalPlayerSaveGame::HandlePostSave

Source/Runtime/Engine/Private/GameFramework/SaveGame.cpp, строка 343 · function

```
void ULocalPlayerSaveGame::HandlePostSave(bool bSuccess)
```

AST · строки 343–356

```
346 Если (bSuccess)
348   Вызывает UE_LOGF(LogPlayerManagement, Verbose, "Successfully saved game %ls request %d to slot %ls for user %d", *GetName(), LastSuccessfulSaveRequest, *GetSaveSlotName(), GetPlatformUserIndex())
350 Иначе
352   Вызывает UE_LOGF(LogPlayerManagement, Error, "Failed to save game %ls request %d to slot %ls for user %d!", *GetName(), LastErrorSaveRequest, *GetSaveSlotName(), GetPlatformUserIndex())
355 Вызывает OnPostSave(bSuccess)
```

<a id="sym-1327807"></a>

## FSimpleReticle::Draw

Source/Runtime/Engine/Private/GameFramework/SimpleReticle.cpp, строка 6 · function

```
void FSimpleReticle::Draw(UCanvas * InCanvas,FLinearColor InColor)
```

AST · строки 6–15

```
8 Объявляет — FVector2D CanvasCenter( InCanvas->OrgX + ((InCanvas->ClipX - InCanvas->OrgX) / 2.0f), InCanvas->OrgX + ((InCanvas->ClipY - InCanvas->OrgY) / 2.0f) );
9 Объявляет — FCanvasLineItem LineItem( CanvasCenter, FVector2D(0.0f, 0.0f) );
10 Вызывает LineItem.SetColor( InColor )
11 Вызывает LineItem.Draw( InCanvas->Canvas, CanvasCenter - HorizontalOffsetMin, CanvasCenter - HorizontalOffsetMax )
12 Вызывает LineItem.Draw( InCanvas->Canvas, CanvasCenter + HorizontalOffsetMin, CanvasCenter + HorizontalOffsetMax )
13 Вызывает LineItem.Draw( InCanvas->Canvas, CanvasCenter - VerticalOffsetMin, CanvasCenter - VerticalOffsetMax )
14 Вызывает LineItem.Draw( InCanvas->Canvas, CanvasCenter + VerticalOffsetMin, CanvasCenter + VerticalOffsetMax )
```

<a id="sym-1327808"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSpawnActorTimer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1327809"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogSpawnActorTimer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1327810"></a>

## FSpawnActorTimer::SpawnActorTimerCmdFunc

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 11 · function

```
void FSpawnActorTimer::SpawnActorTimerCmdFunc(const TArray<FString> & Args)
```

AST · строки 11–24

```
13 Если (Args.Num() == 1)
15   Если (Args[0].Compare(FString("start"), ESearchCase::IgnoreCase) == 0)
17     Вызывает Get().Start()
19   Иначе
19     Если (Args[0].Compare(FString("stop"), ESearchCase::IgnoreCase) == 0)
21       Вызывает Get().Stop()
```

<a id="sym-1327811"></a>

## FSpawnActorTimer::Start

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 26 · function

```
void FSpawnActorTimer::Start()
```

AST · строки 26–33

```
28 Если (!bIsRecordingSpawnActorTimes)
30   Записывает в bIsRecordingSpawnActorTimes значение true
31   Вызывает UE_LOGF(LogSpawnActorTimer, Log, "Starting SpawnActorTimer")
```

<a id="sym-1327812"></a>

## FSpawnActorTimer::Stop

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 35 · function

```
void FSpawnActorTimer::Stop()
```

AST · строки 35–49

```
37 Если (bIsRecordingSpawnActorTimes)
39   Вызывает OutputSpawnTimings()
42   Вызывает SpawnActorInfos.Empty()
43   Вызывает IncompleteSpawnActorMap.Empty()
44   Записывает в FrameCount значение 0
47   Записывает в bIsRecordingSpawnActorTimes значение false
```

<a id="sym-1327813"></a>

## FSpawnActorTimer::IncrementFrameCount

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 51 · function

```
void FSpawnActorTimer::IncrementFrameCount()
```

AST · строки 51–57

```
53 Если (bIsRecordingSpawnActorTimes)
55   Операция — FrameCount++
```

<a id="sym-1327814"></a>

## FSpawnActorTimer::OutputSpawnTimings

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 59 · function

```
void FSpawnActorTimer::OutputSpawnTimings()
```

AST · строки 59–119

```
61 Вызывает UE_LOGF(LogSpawnActorTimer, Log, "===============")
63 Объявляет — double SpawnActorTotalTime = 0.f;
66 Операция — struct FSpawnActorAggregateStats { FName ClassName; int32 NumSpawned; double TotalSpawnTime; double AverageSpawnTime; }
75 Объявляет — TArray<FSpawnActorAggregateStats> AggregateStats;
77 Объявляет — TMap<FName, int32> ClassNameToStatIndexMap;
80 Перебор — for (const FSpawnActorTimingInfo& Info : SpawnActorInfos)
83   Объявляет — int32* StatIndexPtr = ClassNameToStatIndexMap.Find(Info.ClassName);
84   Если (StatIndexPtr != nullptr)
86     Объявляет — FSpawnActorAggregateStats& AggStat = AggregateStats[*StatIndexPtr];
87     Вызывает check(AggStat.ClassName == Info.ClassName)
88     Операция — AggStat.NumSpawned++
89     Обновляет AggStat.TotalSpawnTime операцией += с Info.SpawnTime
90     Записывает в AggStat.AverageSpawnTime значение AggStat.TotalSpawnTime/(double)AggStat.NumSpawned
93   Иначе
95     Объявляет — FSpawnActorAggregateStats NewAggStat;
96     Записывает в NewAggStat.ClassName значение Info.ClassName
97     Записывает в NewAggStat.NumSpawned значение 1
98     Записывает в NewAggStat.TotalSpawnTime значение Info.SpawnTime
99     Записывает в NewAggStat.AverageSpawnTime значение Info.SpawnTime
102     Объявляет — int32 StatIndex = AggregateStats.Add(NewAggStat);
104     Вызывает ClassNameToStatIndexMap.Add(Info.ClassName, StatIndex)
107   Обновляет SpawnActorTotalTime операцией += с Info.SpawnTime
111 Перебор — for(FSpawnActorAggregateStats& AggStat : AggregateStats)
113   Вызывает UE_LOGF(LogSpawnActorTimer, Log, "%ls,%f,%f,%d", *AggStat.ClassName.ToString(), AggStat.AverageSpawnTime, AggStat.TotalSpawnTime, AggStat.NumSpawned)
116 Вызывает UE_LOGF(LogSpawnActorTimer, Log, "%d Spawns over %d frames", SpawnActorInfos.Num(), FrameCount)
117 Вызывает UE_LOGF(LogSpawnActorTimer, Log, "Average spawn time per frame: %f", (SpawnActorTotalTime/(double)FrameCount) * 1000.f)
118 Вызывает UE_LOGF(LogSpawnActorTimer, Log, "===============")
```

<a id="sym-1327815"></a>

## FSpawnActorTimer::Get

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 121 · function

```
FSpawnActorTimer & FSpawnActorTimer::Get()
```

Границы Ctags · строки 121–125

```
123 Объявляет — static FSpawnActorTimer Singleton;
124 Возвращает Singleton
```

<a id="sym-1327816"></a>

## FSpawnActorTimer::ReportSpawnActor

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.cpp, строка 127 · function

```
void FSpawnActorTimer::ReportSpawnActor(FName ClassName,FName ActorName,double SpawnTime,ESpawnActorTimingType SpawnActorType)
```

AST · строки 127–177

```
129 Если (bIsRecordingSpawnActorTimes && ActorName != NAME_None)
132   Если (SpawnActorType != ESpawnActorTimingType::FinishSpawning)
135     Объявляет — FSpawnActorTimingInfo NewInfo;
136     Записывает в NewInfo.ClassName значение ClassName
137     Записывает в NewInfo.SpawnTime значение SpawnTime
140     Если (SpawnActorType == ESpawnActorTimingType::SpawnActorDeferred)
142       Объявляет — FSpawnActorTimingInfo* ExistingInfo = IncompleteSpawnActorMap.Find(ActorName);
143       Если (ExistingInfo != nullptr)
145         Вызывает UE_LOGF(LogSpawnActorTimer, Warning, "Trying to start deferred spawn for '%ls', but already an incomplete entry!", *ActorName.ToString())
147       Иначе
149         Вызывает IncompleteSpawnActorMap.Add(ActorName, NewInfo)
153     Иначе
155       Вызывает SpawnActorInfos.Add(NewInfo)
159   Иначе
164     Объявляет — FSpawnActorTimingInfo* ExistingInfo = IncompleteSpawnActorMap.Find(ActorName);
165     Если (ExistingInfo != nullptr)
167       Объявляет — FSpawnActorTimingInfo NewInfo = *ExistingInfo;
169       Обновляет NewInfo.SpawnTime операцией += с SpawnTime
171       Вызывает SpawnActorInfos.Add(NewInfo)
173       Вызывает IncompleteSpawnActorMap.Remove(ActorName)
```

<a id="sym-1327817"></a>

## FSpawnActorTimer::FSpawnActorTimer

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 40 · function

```
FSpawnActorTimer::FSpawnActorTimer()
```

AST · строки 40–43

```
41 Инициализирует — : bIsRecordingSpawnActorTimes(false) , FrameCount(0)
43 Пустое тело функции.
```

<a id="sym-1327818"></a>

## FSpawnActorTimer::ReportSpawnActor

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 46 · prototype

```
void FSpawnActorTimer::ReportSpawnActor(FName ClassName,FName ActorName,double SpawnTime,ESpawnActorTimingType SpawnActorType)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327816)

Комментарий исходника

```
Tell the timer about a spawn event
```

<a id="sym-1327819"></a>

## FSpawnActorTimer::IncrementFrameCount

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 49 · prototype

```
void FSpawnActorTimer::IncrementFrameCount()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327813)

Комментарий исходника

```
Increment the current frame count while timing spawns
```

<a id="sym-1327820"></a>

## FSpawnActorTimer::Get

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 52 · prototype

```
FSpawnActorTimer & FSpawnActorTimer::Get()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327815)

Комментарий исходника

```
Static accessor for timer singleton
```

<a id="sym-1327821"></a>

## FSpawnActorTimer::SpawnActorTimerCmdFunc

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 55 · prototype

```
void FSpawnActorTimer::SpawnActorTimerCmdFunc(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327810)

Комментарий исходника

```
Handler for 'spawnactortimer' console command
```

<a id="sym-1327822"></a>

## FSpawnActorTimer::Start

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 60 · prototype

```
void FSpawnActorTimer::Start()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327811)

Комментарий исходника

```
Start recording
```

<a id="sym-1327823"></a>

## FSpawnActorTimer::Stop

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 62 · prototype

```
void FSpawnActorTimer::Stop()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327812)

Комментарий исходника

```
Stop recording
```

<a id="sym-1327824"></a>

## FSpawnActorTimer::OutputSpawnTimings

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 64 · prototype

```
void FSpawnActorTimer::OutputSpawnTimings()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327814)

Комментарий исходника

```
Output current spawn info to log
```

<a id="sym-1327825"></a>

## FScopedSpawnActorTimer::FScopedSpawnActorTimer

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 83 · function

```
FScopedSpawnActorTimer::FScopedSpawnActorTimer(FName InClassName,ESpawnActorTimingType InSpawnActorType)
```

AST · строки 83–89

```
84 Инициализирует — : StartTime(FPlatformTime::Seconds()) , ClassName(InClassName) , ActorName(NAME_None) , SpawnActorType(InSpawnActorType)
88 Пустое тело функции.
```

<a id="sym-1327826"></a>

## FScopedSpawnActorTimer::~FScopedSpawnActorTimer

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 91 · function

```
FScopedSpawnActorTimer::~FScopedSpawnActorTimer()
```

AST · строки 91–96

```
93 Объявляет — double StopTime = FPlatformTime::Seconds();
94 Объявляет — double ElapsedTime = StopTime - StartTime;
95 Вызывает FSpawnActorTimer::Get().ReportSpawnActor(ClassName, ActorName, ElapsedTime, SpawnActorType)
```

<a id="sym-1327827"></a>

## FScopedSpawnActorTimer::SetActorName

Source/Runtime/Engine/Private/GameFramework/SpawnActorTimer.h, строка 98 · function

```
void FScopedSpawnActorTimer::SetActorName(FName InActorName)
```

Выполняет присваивание ActorName из InActorName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в ActorName значение InActorName
```

<a id="sym-1327828"></a>

## USpringArmComponent::USpringArmComponent

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 18 · function

```
USpringArmComponent::USpringArmComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–47

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в PrimaryComponentTick.bCanEverTick значение true
22 Записывает в PrimaryComponentTick.TickGroup значение TG_PostPhysics
24 Записывает в bAutoActivate значение true
25 Записывает в bTickInEditor значение true
26 Записывает в bUsePawnControlRotation значение false
27 Записывает в bDoCollisionTest значение true
29 Записывает в bInheritPitch значение true
30 Записывает в bInheritYaw значение true
31 Записывает в bInheritRoll значение true
33 Записывает в TargetArmLength значение 300.0f
34 Записывает в ProbeSize значение 12.0f
35 Записывает в ProbeChannel значение ECC_Camera
37 Записывает в RelativeSocketRotation значение FQuat::Identity
39 Записывает в bUseCameraLagSubstepping значение true
40 Записывает в CameraLagSpeed значение 10.f
41 Записывает в CameraRotationLagSpeed значение 10.f
42 Записывает в CameraLagMaxTimeStep значение 1.f / 60.f
43 Записывает в CameraLagMaxDistance значение 0.f
44 Записывает в bClampToMaxPhysicsDeltaTime значение false
46 Записывает в UnfixedCameraPosition значение FVector::ZeroVector
```

<a id="sym-1327829"></a>

## USpringArmComponent::GetDesiredRotation

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 49 · function

```
FRotator USpringArmComponent::GetDesiredRotation() const
```

Возвращает результат GetComponentRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает GetComponentRotation()
```

<a id="sym-1327830"></a>

## USpringArmComponent::GetTargetRotation

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 54 · function

```
FRotator USpringArmComponent::GetTargetRotation() const
```

AST · строки 54–91

```
56 Объявляет — FRotator DesiredRot = GetDesiredRotation();
58 Если (bUsePawnControlRotation)
60   Если (APawn* OwningPawn = Cast<APawn>(GetOwner()))
62     Объявляет — const FRotator PawnViewRotation = OwningPawn->GetViewRotation();
63     Если (DesiredRot != PawnViewRotation)
65       Записывает в DesiredRot значение PawnViewRotation
71 Если (!IsUsingAbsoluteRotation())
73   Объявляет — const FRotator LocalRelativeRotation = GetRelativeRotation();
74   Если (!bInheritPitch)
76     Записывает в DesiredRot.Pitch значение LocalRelativeRotation.Pitch
79   Если (!bInheritYaw)
81     Записывает в DesiredRot.Yaw значение LocalRelativeRotation.Yaw
84   Если (!bInheritRoll)
86     Записывает в DesiredRot.Roll значение LocalRelativeRotation.Roll
90 Возвращает DesiredRot
```

<a id="sym-1327831"></a>

## USpringArmComponent::UpdateDesiredArmLocation

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 93 · function

```
void USpringArmComponent::UpdateDesiredArmLocation(bool bDoTrace,bool bDoLocationLag,bool bDoRotationLag,float DeltaTime)
```

AST · строки 93–225

```
95 Объявляет — FRotator DesiredRot = GetTargetRotation();
98 Если (bClampToMaxPhysicsDeltaTime)
101   Записывает в DeltaTime значение FMath::Min(DeltaTime, UPhysicsSettings::Get()->MaxPhysicsDeltaTime)
105 Если (bDoRotationLag)
107   Если (bUseCameraLagSubstepping && DeltaTime > CameraLagMaxTimeStep && CameraRotationLagSpeed > 0.f)
109     Объявляет — const FRotator ArmRotStep = (DesiredRot - PreviousDesiredRot).GetNormalized() * (1.f / DeltaTime);
110     Объявляет — FRotator LerpTarget = PreviousDesiredRot;
111     Объявляет — float RemainingTime = DeltaTime;
112     Цикл с условием — while (RemainingTime > UE_KINDA_SMALL_NUMBER)
114       Объявляет — const float LerpAmount = FMath::Min(CameraLagMaxTimeStep, RemainingTime);
115       Обновляет LerpTarget операцией += с ArmRotStep * LerpAmount
116       Обновляет RemainingTime операцией -= с LerpAmount
118       Записывает в DesiredRot значение FRotator(FMath::QInterpTo(FQuat(PreviousDesiredRot), FQuat(LerpTarget), LerpAmount, CameraRotationLagSpeed))
119       Записывает в PreviousDesiredRot значение DesiredRot
122   Иначе
124     Записывает в DesiredRot значение FRotator(FMath::QInterpTo(FQuat(PreviousDesiredRot), FQuat(DesiredRot), DeltaTime, CameraRotationLagSpeed))
127 Записывает в PreviousDesiredRot значение DesiredRot
130 Объявляет — FVector ArmOrigin = GetComponentLocation() + TargetOffset;
132 Объявляет — FVector DesiredLoc = ArmOrigin;
133 Если (bDoLocationLag)
135   Если (bUseCameraLagSubstepping && DeltaTime > CameraLagMaxTimeStep && CameraLagSpeed > 0.f)
137     Объявляет — const FVector ArmMovementStep = (DesiredLoc - PreviousDesiredLoc) * (1.f / DeltaTime);
138     Объявляет — FVector LerpTarget = PreviousDesiredLoc;
140     Объявляет — float RemainingTime = DeltaTime;
141     Цикл с условием — while (RemainingTime > UE_KINDA_SMALL_NUMBER)
143       Объявляет — const float LerpAmount = FMath::Min(CameraLagMaxTimeStep, RemainingTime);
144       Обновляет LerpTarget операцией += с ArmMovementStep * LerpAmount
145       Обновляет RemainingTime операцией -= с LerpAmount
147       Записывает в DesiredLoc значение FMath::VInterpTo(PreviousDesiredLoc, LerpTarget, LerpAmount, CameraLagSpeed)
148       Записывает в PreviousDesiredLoc значение DesiredLoc
151   Иначе
153     Записывает в DesiredLoc значение FMath::VInterpTo(PreviousDesiredLoc, DesiredLoc, DeltaTime, CameraLagSpeed)
157   Объявляет — bool bClampedDist = false;
158   Если (CameraLagMaxDistance > 0.f)
160     Объявляет — const FVector FromOrigin = DesiredLoc - ArmOrigin;
161     Если (FromOrigin.SizeSquared() > FMath::Square(CameraLagMaxDistance))
163       Записывает в DesiredLoc значение ArmOrigin + FromOrigin.GetClampedToMaxSize(CameraLagMaxDistance)
164       Записывает в bClampedDist значение true
168   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
169     Если (bDrawDebugLagMarkers)
171       Вызывает DrawDebugSphere(GetWorld(), ArmOrigin, 5.f, 8, FColor::Green)
172       Вызывает DrawDebugSphere(GetWorld(), DesiredLoc, 5.f, 8, FColor::Yellow)
174       Объявляет — const FVector ToOrigin = ArmOrigin - DesiredLoc;
175       Вызывает DrawDebugDirectionalArrow(GetWorld(), DesiredLoc, DesiredLoc + ToOrigin * 0.5f, 7.5f, bClampedDist ? FColor::Red : FColor::Green)
176       Вызывает DrawDebugDirectionalArrow(GetWorld(), DesiredLoc + ToOrigin * 0.5f, ArmOrigin, 7.5f, bClampedDist ? FColor::Red : FColor::Green)
181 Записывает в PreviousArmOrigin значение ArmOrigin
182 Записывает в PreviousDesiredLoc значение DesiredLoc
185 Обновляет DesiredLoc операцией -= с DesiredRot.Vector() * TargetArmLength
187 Обновляет DesiredLoc операцией += с FRotationMatrix(DesiredRot).TransformVector(SocketOffset)
190 Объявляет — FVector ResultLoc;
191 Если (bDoTrace && (TargetArmLength != 0.0f))
193   Записывает в bIsCameraFixed значение true
194   Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(SpringArm), false, GetOwner());
196   Объявляет — FHitResult Result;
197   Вызывает GetWorld()->SweepSingleByChannel(Result, ArmOrigin, DesiredLoc, FQuat::Identity, ProbeChannel, FCollisionShape::MakeSphere(ProbeSize), QueryParams)
199   Записывает в UnfixedCameraPosition значение DesiredLoc
201   Записывает в ResultLoc значение BlendLocations(DesiredLoc, Result.Location, Result.bBlockingHit, DeltaTime)
203   Если (ResultLoc == DesiredLoc)
205     Записывает в bIsCameraFixed значение false
208 Иначе
210   Записывает в ResultLoc значение DesiredLoc
211   Записывает в bIsCameraFixed значение false
212   Записывает в UnfixedCameraPosition значение ResultLoc
216 Объявляет — FTransform WorldCamTM(DesiredRot, ResultLoc);
218 Объявляет — FTransform RelCamTM = WorldCamTM.GetRelativeTransform(GetComponentTransform());
221 Записывает в RelativeSocketLocation значение RelCamTM.GetLocation()
222 Записывает в RelativeSocketRotation значение RelCamTM.GetRotation()
224 Вызывает UpdateChildTransforms()
```

<a id="sym-1327832"></a>

## USpringArmComponent::BlendLocations

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 227 · function

```
FVector USpringArmComponent::BlendLocations(const FVector & DesiredArmLocation,const FVector & TraceHitLocation,bool bHitSomething,float DeltaTime)
```

Выбирает возвращаемое выражение по условию bHitSomething. При истинном условии вычисляется TraceHitLocation, при ложном — DesiredArmLocation.

AST · строки 227–230

```
229 Возвращает bHitSomething ? TraceHitLocation : DesiredArmLocation
```

<a id="sym-1327833"></a>

## USpringArmComponent::ApplyWorldOffset

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 232 · function

```
void USpringArmComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 232–237

```
234 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
235 Обновляет PreviousDesiredLoc операцией += с InOffset
236 Обновляет PreviousArmOrigin операцией += с InOffset
```

<a id="sym-1327834"></a>

## USpringArmComponent::OnRegister

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 239 · function

```
void USpringArmComponent::OnRegister()
```

AST · строки 239–249

```
241 Вызывает Super::OnRegister()
244 Записывает в CameraLagMaxTimeStep значение FMath::Max(CameraLagMaxTimeStep, 1.f / 200.f)
245 Записывает в CameraLagSpeed значение FMath::Max(CameraLagSpeed, 0.f)
248 Вызывает UpdateDesiredArmLocation(false, false, false, 0.f)
```

<a id="sym-1327835"></a>

## USpringArmComponent::PostLoad

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 251 · function

```
void USpringArmComponent::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает Super::PostLoad()
```

<a id="sym-1327836"></a>

## USpringArmComponent::TickComponent

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 256 · function

```
void USpringArmComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 256–260

```
258 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
259 Вызывает UpdateDesiredArmLocation(bDoCollisionTest, bEnableCameraLag, bEnableCameraRotationLag, DeltaTime)
```

<a id="sym-1327837"></a>

## USpringArmComponent::GetSocketTransform

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 262 · function

```
FTransform USpringArmComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 262–287

```
264 Объявляет — FTransform RelativeTransform(RelativeSocketRotation, RelativeSocketLocation);
266 Выбор ветви — switch(TransformSpace)
268   Ветка RTS_World
270     Возвращает RelativeTransform * GetComponentTransform()
272   Ветка RTS_Actor
274     Если ( const AActor* Actor = GetOwner() )
276       Объявляет — FTransform SocketTransform = RelativeTransform * GetComponentTransform();
277       Возвращает SocketTransform.GetRelativeTransform(Actor->GetTransform())
279     Выходит из ближайшего цикла или switch — break;
281   Ветка RTS_Component
283     Возвращает RelativeTransform
286 Возвращает RelativeTransform
```

<a id="sym-1327838"></a>

## USpringArmComponent::HasAnySockets

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 289 · function

```
bool USpringArmComponent::HasAnySockets() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–292

```
291 Возвращает true
```

<a id="sym-1327839"></a>

## USpringArmComponent::QuerySupportedSockets

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 294 · function

```
void USpringArmComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 294–297

```
296 Операция — new (OutSockets) FComponentSocketDescription(SocketName, EComponentSocketType::Socket)
```

<a id="sym-1327840"></a>

## USpringArmComponent::GetUnfixedCameraPosition

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 299 · function

```
FVector USpringArmComponent::GetUnfixedCameraPosition() const
```

AST · строки 299–302

```
301 Возвращает UnfixedCameraPosition
```

<a id="sym-1327841"></a>

## USpringArmComponent::IsCollisionFixApplied

Source/Runtime/Engine/Private/GameFramework/SpringArmComponent.cpp, строка 304 · function

```
bool USpringArmComponent::IsCollisionFixApplied() const
```

AST · строки 304–307

```
306 Возвращает bIsCameraFixed
```

<a id="sym-1327842"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/GameFramework/Tests/HapticTests.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHapticTest,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1327843"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Source/Runtime/Engine/Private/GameFramework/Tests/HapticTests.cpp, строка 15 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FPlayAmplitudeFrequencyHapticLatentCommand,EControllerHand,Hand,float,Amplitude,float,Frequency)
```

[Одноимённые определения макроса](macros.md#macro-419)

Комментарий исходника

```
Play Low Level Haptic Effect by Amp/Freq
```

<a id="sym-1327844"></a>

## FPlayAmplitudeFrequencyHapticLatentCommand::Update

Source/Runtime/Engine/Private/GameFramework/Tests/HapticTests.cpp, строка 16 · function

```
bool FPlayAmplitudeFrequencyHapticLatentCommand::Update()
```

AST · строки 16–31

```
18 Объявляет — const int32 ControllerId = 0;
20 Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
21 Если (InputInterface)
23   Объявляет — FHapticFeedbackValues HapticValues;
24   Записывает в HapticValues.Amplitude значение Amplitude
25   Записывает в HapticValues.Frequency значение Frequency
27   Вызывает InputInterface->SetHapticFeedbackValues(ControllerId, (int32)Hand, HapticValues)
30 Возвращает true
```

<a id="sym-1327845"></a>

## FAmplitudeFrequencyHapticTest::RunTest

Source/Runtime/Engine/Private/GameFramework/Tests/HapticTests.cpp, строка 36 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAmplitudeFrequencyHapticTest,"System.VR.All.Haptics.AmplitudeAndFrequency",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAmplitudeFrequencyHapticTest::RunTest(const FString &)
```

AST · строки 36–68

```
38 Объявляет — float ActiveDuration = 1.0f;
39 Объявляет — uint32 MaxHand = ((uint32)EControllerHand::Right) + 1;
40 Цикл — for (uint32 HandIndex = 0; HandIndex < MaxHand; ++HandIndex)
43   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, .25f, 1.0f))
44   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(ActiveDuration))
45   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, .5f, 1.0f))
46   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(ActiveDuration))
47   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, .75f, 1.0f))
48   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(ActiveDuration))
49   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, 1.f, 1.0f))
50   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(ActiveDuration))
53   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, 1.0f, .25f))
54   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(ActiveDuration))
55   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, 1.0f, .5f))
56   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(ActiveDuration))
57   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, 1.0f, .75f))
58   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(ActiveDuration))
59   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, 1.0f, 1.f))
60   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(ActiveDuration))
63   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPlayAmplitudeFrequencyHapticLatentCommand((EControllerHand)HandIndex, 0.f, 0.0f))
67 Возвращает true
```

<a id="sym-1327846"></a>

## UTouchInterface::UTouchInterface

Source/Runtime/Engine/Private/GameFramework/TouchInterface.cpp, строка 10 · function

```
UTouchInterface::UTouchInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–22

```
11 Инициализирует — : Super(ObjectInitializer)
14 Записывает в ActiveOpacity значение 1.0f
15 Записывает в InactiveOpacity значение 0.1f
16 Записывает в TimeUntilDeactive значение 0.5f
17 Записывает в TimeUntilReset значение 2.0f
18 Записывает в ActivationDelay значение 0.f
19 Записывает в StartupDelay значение 0.f
21 Записывает в bPreventRecenter значение false
```

<a id="sym-1327847"></a>

## UTouchInterface::Activate

Source/Runtime/Engine/Private/GameFramework/TouchInterface.cpp, строка 24 · function

```
void UTouchInterface::Activate(TSharedPtr<SVirtualJoystick> VirtualJoystick)
```

AST · строки 24–56

```
26 Если (VirtualJoystick.IsValid())
28   Вызывает VirtualJoystick->SetGlobalParameters(ActiveOpacity, InactiveOpacity, TimeUntilDeactive, TimeUntilReset, ActivationDelay, bPreventRecenter, StartupDelay)
31   Объявляет — TArray<SVirtualJoystick::FControlInfo> SlateControls;
33   Цикл — for (int32 ControlIndex = 0; ControlIndex < Controls.Num(); ControlIndex++)
35     Объявляет — FTouchInputControl Control = Controls[ControlIndex];
36     Объявляет — SVirtualJoystick::FControlInfo* SlateControl = new(SlateControls)SVirtualJoystick::FControlInfo;
38     Записывает в SlateControl->bTreatAsButton значение Control.bTreatAsButton
39     Записывает в SlateControl->Image1 значение Control.Image1 ? StaticCastSharedRef<ISlateBrushSource>(FDeferredCleanupSlateBrush::CreateBrush(Control.Image1)) : TSharedPtr<ISlateBrushSource>()
40     Записывает в SlateControl->Image2 значение Control.Image2 ? StaticCastSharedRef<ISlateBrushSource>(FDeferredCleanupSlateBrush::CreateBrush(Control.Image2)) : TSharedPtr<ISlateBrushSource>()
41     Записывает в SlateControl->Center значение Control.Center
42     Записывает в SlateControl->VisualSize значение Control.VisualSize
43     Записывает в SlateControl->ThumbSize значение Control.ThumbSize
44     Если (Control.InputScale.SizeSquared() > FMath::Square(UE_DELTA))
46       Записывает в SlateControl->InputScale значение Control.InputScale
48     Записывает в SlateControl->InteractionSize значение Control.InteractionSize
49     Записывает в SlateControl->MainInputKey значение Control.MainInputKey
50     Записывает в SlateControl->AltInputKey значение Control.AltInputKey
54   Вызывает VirtualJoystick->SetControls(SlateControls)
```

<a id="sym-1327848"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Serialize

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 62 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327864)

<a id="sym-1327849"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Deserialize

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 63 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327865)

<a id="sym-1327850"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::SerializeDelta

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 65 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327866)

<a id="sym-1327851"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::DeserializeDelta

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 66 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327867)

<a id="sym-1327852"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Quantize

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 68 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327868)

<a id="sym-1327853"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Dequantize

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 69 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327869)

<a id="sym-1327854"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::IsEqual

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 71 · prototype

```
bool UE::Net::FUniqueNetIdReplNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327870)

<a id="sym-1327855"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Validate

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 72 · prototype

```
bool UE::Net::FUniqueNetIdReplNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327871)

<a id="sym-1327856"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::CloneDynamicState

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 74 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327872)

<a id="sym-1327857"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 75 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327873)

<a id="sym-1327858"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::CollectNetReferences

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 77 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327874)

<a id="sym-1327859"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 83 · prototype

```
UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327877)

<a id="sym-1327860"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 86 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327878)

<a id="sym-1327861"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 87 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327879)

<a id="sym-1327862"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 90 · prototype

```
void UE::Net::FUniqueNetIdReplNetSerializer::FreeDynamicState(FNetSerializationContext &,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327875)

<a id="sym-1327863"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 97 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUniqueNetIdReplNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1327864"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Serialize

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 105 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 105–138

```
107 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
109 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
110 Если (!Writer->WriteBool(Value.bIsValid))
112   Завершает вызов без значения
115 Вызывает Writer->WriteBits(Value.bIsString, 1U)
116 Вызывает Writer->WriteBits(Value.TypeHash, TypeHashBitCount)
118 Если (Value.bIsString)
120   Объявляет — FNetSerializeArgs SerializeArgs = {};
121   Записывает в SerializeArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
122   Записывает в SerializeArgs.Source значение NetSerializerValuePointer(&Value.QuantizedStringID)
123   Вызывает StructNetSerializer->Serialize(Context, SerializeArgs)
125 Иначе
128   Вызывает WriteUint64(Writer, Value.Number)
131 Если (Value.TypeHash == TypeHash_Other)
133   Объявляет — FNetSerializeArgs SerializeArgs = {};
134   Записывает в SerializeArgs.NetSerializerConfig значение &StructNetSerializerConfigForName
135   Записывает в SerializeArgs.Source значение NetSerializerValuePointer(&Value.QuantizedTypeName)
136   Вызывает StructNetSerializer->Serialize(Context, SerializeArgs)
```

<a id="sym-1327865"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Deserialize

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 140 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 140–180

```
142 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
143 Объявляет — QuantizedType TempValue = {};
145 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
146 Записывает в TempValue.bIsValid значение Reader->ReadBool()
147 Если (!TempValue.bIsValid)
150   Вызывает FreeDynamicState(Context, TargetValue)
151   Записывает в TargetValue значение TempValue
152   Завершает вызов без значения
155 Записывает в TempValue.bIsString значение Reader->ReadBits(1)
156 Записывает в TempValue.TypeHash значение Reader->ReadBits(TypeHashBitCount)
158 Если (TempValue.bIsString)
160   Объявляет — FNetDeserializeArgs DeserializeArgs = {};
161   Записывает в DeserializeArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
162   Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&TempValue.QuantizedStringID)
163   Вызывает StructNetSerializer->Deserialize(Context, DeserializeArgs)
165 Иначе
167   Записывает в TempValue.Number значение ReadUint64(Reader)
170 Если (TempValue.TypeHash == TypeHash_Other)
172   Объявляет — FNetDeserializeArgs DeserializeArgs = {};
173   Записывает в DeserializeArgs.NetSerializerConfig значение &StructNetSerializerConfigForName
174   Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&TempValue.QuantizedTypeName)
175   Вызывает StructNetSerializer->Deserialize(Context, DeserializeArgs)
178 Вызывает FreeDynamicState(Context, TargetValue)
179 Записывает в TargetValue значение TempValue
```

<a id="sym-1327866"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::SerializeDelta

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 182 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 182–185

```
184 Возвращает NetSerializeDeltaDefault<FUniqueNetIdReplNetSerializer::Serialize>(Context, Args)
```

<a id="sym-1327867"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::DeserializeDelta

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 187 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 187–190

```
189 Возвращает NetDeserializeDeltaDefault<FUniqueNetIdReplNetSerializer::Deserialize>(Context, Args)
```

<a id="sym-1327868"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Quantize

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 192 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 192–295

```
194 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
195 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
198 Если (TargetValue.bIsString)
200   Объявляет — FNetFreeDynamicStateArgs FreeArgs = {};
201   Записывает в FreeArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
202   Записывает в FreeArgs.Source значение NetSerializerValuePointer(&TargetValue.QuantizedStringID)
203   Вызывает StructNetSerializer->FreeDynamicState(Context, FreeArgs)
206 Если (TargetValue.TypeHash == TypeHash_Other)
208   Объявляет — FNetFreeDynamicStateArgs FreeArgs = {};
209   Записывает в FreeArgs.NetSerializerConfig значение &StructNetSerializerConfigForName
210   Записывает в FreeArgs.Source значение NetSerializerValuePointer(&TargetValue.QuantizedTypeName)
211   Вызывает StructNetSerializer->FreeDynamicState(Context, FreeArgs)
215 Записывает в TargetValue.bIsValid значение 0
216 Записывает в TargetValue.bIsString значение 0
217 Записывает в TargetValue.TypeHash значение 0
218 Записывает в TargetValue.Number значение 0
220 Если (!SourceValue.IsValid())
222   Завершает вызов без значения
225 Объявляет — const FString& StringID = SourceValue.ToString();
227 Если (StringID.IsEmpty())
229   Завершает вызов без значения
232 Объявляет — bool bIsNumber = StringID.Len() > 0;
233 Объявляет — uint64 StringAsNumber = 0;
236 Перебор — for (const TCHAR Char : StringID)
238   Записывает в bIsNumber значение FChar::IsDigit(Char)
239   Если (!bIsNumber)
241     Выходит из ближайшего цикла или switch — break;
244   Объявляет — const uint64 PrevStringAsNumber = StringAsNumber;
245   Записывает в StringAsNumber значение (StringAsNumber*10U) + (Char - TEXT('0'))
247   Если (StringAsNumber <= PrevStringAsNumber)
249     Записывает в bIsNumber значение false
250     Выходит из ближайшего цикла или switch — break;
255 Объявляет — const FName TypeName = SourceValue->GetType();
256 Объявляет — uint8 TypeHash = UOnlineEngineInterface::Get()->GetReplicationHashForSubsystem(TypeName);
257 Если (TypeHash >= TypeHash_Other)
259   Вызывает Context.SetError(GNetError_InvalidValue)
260   Завершает вызов без значения
263 Если (TypeHash == 0 && TypeName != NAME_None)
265   Записывает в TypeHash значение TypeHash_Other
269 Операция — TargetValue.bIsValid = 1U, TargetValue.bIsString = !bIsNumber
271 Если (bIsNumber)
273   Записывает в TargetValue.Number значение StringAsNumber
275 Иначе
278   Объявляет — FNetQuantizeArgs QuantizeArgs = {};
279   Записывает в QuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
280   Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&StringID)
281   Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&TargetValue.QuantizedStringID)
282   Вызывает StructNetSerializer->Quantize(Context, QuantizeArgs)
285 Записывает в TargetValue.TypeHash значение TypeHash
286 Если (TargetValue.TypeHash == TypeHash_Other)
289   Объявляет — FNetQuantizeArgs QuantizeArgs = {};
290   Записывает в QuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForName
291   Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&TypeName)
292   Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&TargetValue.QuantizedTypeName)
293   Вызывает StructNetSerializer->Quantize(Context, QuantizeArgs)
```

<a id="sym-1327869"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Dequantize

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 297 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST с фрагментами · строки 297–366

```
299 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
300 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
302 Если (!Source.bIsValid)
304   Объявляет — SourceType Empty;
305   Записывает в Target значение MoveTemp(Empty)
306   Завершает вызов без значения
309 Объявляет — const uint32 TypeHash = Source.TypeHash;
310 Объявляет — FName TypeName;
311 Если (TypeHash == TypeHash_Default)
314   Записывает в TypeName значение UOnlineEngineInterface::Get()->GetDefaultOnlineSubsystemName()
316 Иначе
316   Если (TypeHash == TypeHash_Other)
318     Объявляет — FNetDequantizeArgs DequantizeArgs = {};
319     Записывает в DequantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForName
320     Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(&Source.QuantizedTypeName)
321     Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&TypeName)
322     Вызывает StructNetSerializer->Dequantize(Context, DequantizeArgs)
323     Если (Context.HasError())
325       Завершает вызов без значения
328   Иначе
330     Записывает в TypeName значение UOnlineEngineInterface::Get()->GetSubsystemFromReplicationHash(TypeHash)
334 Если (TypeName.IsNone())
336   Вызывает Context.SetError(GNetError_InvalidValue)
337   Завершает вызов без значения
340 Объявляет — FString StringID;
341 Если (Source.bIsString)
343   Объявляет — FNetDequantizeArgs DequantizeArgs = {};
344   Записывает в DequantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
345   Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(&Source.QuantizedStringID)
346   Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&StringID)
347   Вызывает StructNetSerializer->Dequantize(Context, DequantizeArgs)
348   Если (Context.HasError())
350     Завершает вызов без значения
353 Иначе
355   Объявляет — FCString::CharType NumberAsStringBuffer[32];
356   Объявляет — const int32 CharCount = FCString::Sprintf(NumberAsStringBuffer, TEXT("%" UINT64_FMT), Source.Number);
358   Вызывает StringID.AppendChars(NumberAsStringBuffer, CharCount)
363 Объявляет — FUniqueNetIdWrapper UniqueNetIdWrapper = UOnlineEngineInterface::Get()->CreateUniquePlayerIdWrapper(StringID, TypeName);
364 Вызывает Target.SetUniqueNetId(UniqueNetIdWrapper.GetUniqueNetId())
```

<a id="sym-1327870"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::IsEqual

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 368 · function

```
bool UE::Net::FUniqueNetIdReplNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 368–414

```
370 Если (Args.bStateIsQuantized)
372   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
373   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
375   Если ((Value0.bIsValid != Value1.bIsValid) | (Value0.bIsString != Value1.bIsString) | (Value0.TypeHash != Value1.TypeHash) | (Value0.Number != Value1.Number))
377     Возвращает false
380   Если (Value0.bIsString)
382     Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
383     Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
384     Записывает в IsEqualArgs.Source0 значение NetSerializerValuePointer(&Value0.QuantizedStringID)
385     Записывает в IsEqualArgs.Source1 значение NetSerializerValuePointer(&Value1.QuantizedStringID)
386     Объявляет — const bool bIDIsEqual = StructNetSerializer->IsEqual(Context, IsEqualArgs);
387     Если (!bIDIsEqual)
389       Возвращает false
393   Если (Value0.TypeHash == TypeHash_Other)
395     Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
396     Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForName
397     Записывает в IsEqualArgs.Source0 значение NetSerializerValuePointer(&Value0.QuantizedTypeName)
398     Записывает в IsEqualArgs.Source1 значение NetSerializerValuePointer(&Value1.QuantizedTypeName)
399     Объявляет — const bool bTypeNameIsEqual = StructNetSerializer->IsEqual(Context, IsEqualArgs);
400     Если (!bTypeNameIsEqual)
402       Возвращает false
406 Иначе
408   Объявляет — const SourceType& Value0 = *reinterpret_cast<SourceType*>(Args.Source0);
409   Объявляет — const SourceType& Value1 = *reinterpret_cast<SourceType*>(Args.Source1);
410   Возвращает Value0 == Value1
413 Возвращает true
```

<a id="sym-1327871"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::Validate

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 416 · function

```
bool UE::Net::FUniqueNetIdReplNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 416–455

```
418 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
419 Если (!SourceValue.IsValid())
421   Возвращает true
424 Объявляет — const FString& StringID = SourceValue->ToString();
425 Если (StringID.IsEmpty())
427   Возвращает true
431 Объявляет — const FName TypeName = SourceValue->GetType();
432 Объявляет — uint8 TypeHash = UOnlineEngineInterface::Get()->GetReplicationHashForSubsystem(TypeName);
433 Если (TypeHash >= TypeHash_Other)
435   Возвращает false
444 Объявляет — FNetValidateArgs ValidateArgs = {};
445 Записывает в ValidateArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
446 Записывает в ValidateArgs.Source значение NetSerializerValuePointer(&StringID)
447 Объявляет — const bool bIsValid = StructNetSerializer->Validate(Context, ValidateArgs);
448 Если (!bIsValid)
450   Возвращает false
454 Возвращает true
```

<a id="sym-1327872"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::CloneDynamicState

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 457 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 457–484

```
459 Объявляет — const FQuantizedType& SourceValue = *reinterpret_cast<const FQuantizedType*>(Args.Source);
460 Объявляет — FQuantizedType& TargetValue = *reinterpret_cast<FQuantizedType*>(Args.Target);
462 Если (!SourceValue.bIsValid)
464   Завершает вызов без значения
467 Если (SourceValue.bIsString)
469   Объявляет — FNetCloneDynamicStateArgs CloneArgs = {};
470   Записывает в CloneArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
471   Записывает в CloneArgs.Source значение NetSerializerValuePointer(&SourceValue.QuantizedStringID)
472   Записывает в CloneArgs.Target значение NetSerializerValuePointer(&TargetValue.QuantizedStringID)
473   Вызывает StructNetSerializer->CloneDynamicState(Context, CloneArgs)
476 Если (SourceValue.TypeHash == TypeHash_Other)
478   Объявляет — FNetCloneDynamicStateArgs CloneArgs = {};
479   Записывает в CloneArgs.NetSerializerConfig значение &StructNetSerializerConfigForName
480   Записывает в CloneArgs.Source значение NetSerializerValuePointer(&SourceValue.QuantizedTypeName)
481   Записывает в CloneArgs.Target значение NetSerializerValuePointer(&TargetValue.QuantizedTypeName)
482   Вызывает StructNetSerializer->CloneDynamicState(Context, CloneArgs)
```

<a id="sym-1327873"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 486 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 486–490

```
488 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
489 Вызывает FreeDynamicState(Context, Value)
```

<a id="sym-1327874"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::CollectNetReferences

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 492 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

AST · строки 492–495

```
493 Пустое тело функции.
```

<a id="sym-1327875"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 497 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::FreeDynamicState(FNetSerializationContext & Context,QuantizedType & Value)
```

AST · строки 497–519

```
499 Если (!Value.bIsValid)
501   Завершает вызов без значения
504 Если (Value.bIsString)
506   Объявляет — FNetFreeDynamicStateArgs FreeArgs = {};
507   Записывает в FreeArgs.NetSerializerConfig значение &StructNetSerializerConfigForString
508   Записывает в FreeArgs.Source значение NetSerializerValuePointer(&Value.QuantizedStringID)
509   Вызывает StructNetSerializer->FreeDynamicState(Context, FreeArgs)
512 Если (Value.TypeHash == TypeHash_Other)
514   Объявляет — FNetFreeDynamicStateArgs FreeArgs = {};
515   Записывает в FreeArgs.NetSerializerConfig значение &StructNetSerializerConfigForName
516   Записывает в FreeArgs.Source значение NetSerializerValuePointer(&Value.QuantizedTypeName)
517   Вызывает StructNetSerializer->FreeDynamicState(Context, FreeArgs)
```

<a id="sym-1327876"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 522 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_UniqueNetIdRepl,FUniqueNetIdReplNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1327877"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 524 · function

```
UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_UniqueNetIdRepl. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 524–527

```
526 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_UniqueNetIdRepl)
```

<a id="sym-1327878"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 529 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_UniqueNetIdRepl. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 529–532

```
531 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_UniqueNetIdRepl)
```

<a id="sym-1327879"></a>

## UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/GameFramework/UniqueNetIdReplNetSerializer.cpp, строка 534 · function

```
void UE::Net::FUniqueNetIdReplNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 534–565

```
536 Объявляет — using namespace UE::Net;
539 Объявляет — const UStruct* StringStruct = FUniqueNetIdReplNetSerializerStringStruct::StaticStruct();
540 Записывает в StructNetSerializerConfigForString.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(StringStruct)
541 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForString.StateDescriptor.GetReference();
542 Вызывает check(Descriptor != nullptr)
545 Объявляет — constexpr SIZE_T OffsetOfQuantizedStringID = offsetof(FQuantizedType, QuantizedStringID);
546 Если ((sizeof(FQuantizedType::QuantizedTypeName) < Descriptor->InternalSize) || (((OffsetOfQuantizedStringID/Descriptor->InternalAlignment)*Descriptor->InternalAlignment) != OffsetOfQuantizedStringID))
548   Вызывает LowLevelFatalError(TEXT("FQuantizedType::QuantizedStringID has size %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType::QuantizedStringID)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
553 Объявляет — const UStruct* NameStruct = FUniqueNetIdReplNetSerializerNameStruct::StaticStruct();
554 Записывает в StructNetSerializerConfigForName.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(NameStruct)
555 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForName.StateDescriptor.GetReference();
556 Вызывает check(Descriptor != nullptr)
559 Объявляет — constexpr SIZE_T OffsetOfQuantizedTypeName = offsetof(FQuantizedType, QuantizedTypeName);
560 Если ((sizeof(FQuantizedType::QuantizedTypeName) < Descriptor->InternalSize) || (((OffsetOfQuantizedTypeName/Descriptor->InternalAlignment)*Descriptor->InternalAlignment) != OffsetOfQuantizedTypeName))
562   Вызывает LowLevelFatalError(TEXT("FQuantizedType::QuantizedTypeName has size %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType::QuantizedTypeName)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
```

<a id="sym-1327880"></a>

## FUpdateLevelVisibilityLevelInfo::FUpdateLevelVisibilityLevelInfo

Source/Runtime/Engine/Private/GameFramework/UpdateLevelVisibilityLevelInfo.cpp, строка 20 · function

```
FUpdateLevelVisibilityLevelInfo::FUpdateLevelVisibilityLevelInfo(const ULevel * const Level,const bool bInIsVisible,const bool bInTryMakeVisible)
```

AST · строки 20–39

```
21 Инициализирует — : CookPackageName(NAME_None) , bIsVisible(bInIsVisible) , bTryMakeVisible(bInTryMakeVisible) , bSkipCloseOnError(false)
28 Вызывает check(!bTryMakeVisible || (bIsVisible != bTryMakeVisible))
29 Объявляет — const UPackage* const LevelPackage = Level->GetOutermost();
30 Записывает в PackageName значение LevelPackage->GetFName()
31 Ветка препроцессора — #if WITH_EDITOR
32   Записывает в CookPackageName значение Level->GetCookPackageName()
37 Объявляет — FName LoadedPathName = LevelPackage->GetLoadedPath().GetPackageFName();
38 Записывает в FileName значение (LoadedPathName.IsNone()) ? PackageName : LoadedPathName
```

<a id="sym-1327881"></a>

## FUpdateLevelVisibilityLevelInfo::NetSerialize

Source/Runtime/Engine/Private/GameFramework/UpdateLevelVisibilityLevelInfo.cpp, строка 41 · function

```
bool FUpdateLevelVisibilityLevelInfo::NetSerialize(FArchive & Ar,UPackageMap * PackageMap,bool & bOutSuccess)
```

AST · строки 41–88

```
43 Объявляет — bool bArePackageAndFileTheSame = !!((PlayerControllerCVars::LevelVisibilityDontSerializeFileName) || (FileName == PackageName) || (FileName == NAME_None));
44 Объявляет — bool bLocalIsVisible = !!bIsVisible;
45 Объявляет — bool bLocalTryMakeVisible = !!bTryMakeVisible;
46 Объявляет — bool bArePackageAndCookPackageTheSame = (CookPackageName == PackageName);
47 Объявляет — bool bIsCookPackageNameNone = CookPackageName.IsNone();
49 Вызывает Ar.SerializeBits(&bArePackageAndFileTheSame, 1)
50 Вызывает Ar.SerializeBits(&bLocalIsVisible, 1)
51 Вызывает Ar.SerializeBits(&bLocalTryMakeVisible, 1)
52 Вызывает Ar.SerializeBits(&bArePackageAndCookPackageTheSame, 1)
53 Вызывает Ar.SerializeBits(&bIsCookPackageNameNone, 1)
54 Операция — Ar << PackageName
56 Если (!bArePackageAndFileTheSame)
58   Операция — Ar << FileName
60 Иначе
60   Если (Ar.IsLoading())
62     Записывает в FileName значение PackageName
65 Если (!bIsCookPackageNameNone)
67   Если (!bArePackageAndCookPackageTheSame)
69     Операция — Ar << CookPackageName
71   Иначе
71     Если (Ar.IsLoading())
73       Записывает в CookPackageName значение PackageName
76 Иначе
76   Если (Ar.IsLoading())
78     Записывает в CookPackageName значение NAME_None
81 Вызывает VisibilityRequestId.NetSerialize(Ar, PackageMap, bOutSuccess)
83 Записывает в bIsVisible значение bLocalIsVisible
84 Записывает в bTryMakeVisible значение bLocalTryMakeVisible
86 Записывает в bOutSuccess значение !Ar.IsError()
87 Возвращает true
```

<a id="sym-1327882"></a>

## FNetLevelVisibilityTransactionId::NetSerialize

Source/Runtime/Engine/Private/GameFramework/UpdateLevelVisibilityLevelInfo.cpp, строка 90 · function

```
bool FNetLevelVisibilityTransactionId::NetSerialize(FArchive & Ar,UPackageMap * PackageMap,bool & bOutSuccess)
```

AST · строки 90–113

```
92 Если (Ar.IsLoading())
94   Объявляет — bool bIsClientInstigator = false;
95   Объявляет — uint32 Value = 0U;
97   Вызывает Ar.SerializeBits(&bIsClientInstigator, 1)
98   Вызывает Ar.SerializeIntPacked(Value)
100   Записывает в *this значение FNetLevelVisibilityTransactionId(Value, bIsClientInstigator)
102 Иначе
104   Объявляет — bool bIsClientInstigator = IsClientTransaction();
105   Объявляет — uint32 Value = GetTransactionIndex();
107   Вызывает Ar.SerializeBits(&bIsClientInstigator, 1)
108   Вызывает Ar.SerializeIntPacked(Value)
111 Записывает в bOutSuccess значение !Ar.IsError()
112 Возвращает true
```

<a id="sym-1327883"></a>

## FGameInstancePIEParameters::FGameInstancePIEParameters

Source/Runtime/Engine/Private/GameInstance.cpp, строка 41 · function

```
FGameInstancePIEParameters::FGameInstancePIEParameters()
```

AST · строки 41–50

```
42 Инициализирует — : bSimulateInEditor(false) , bAnyBlueprintErrors(false) , bStartInSpectatorMode(false) , bRunAsDedicated(false) , bIsPrimaryPIEClient(false) , WorldFeatureLevel(ERHIFeatureLevel::Num) , EditorPlaySettings(nullptr) , NetMode(EPlayNetMode::PIE_Standalone)
50 Пустое тело функции.
```

<a id="sym-1327884"></a>

## UGameInstance::UGameInstance

Source/Runtime/Engine/Private/GameInstance.cpp, строка 53 · function

```
UGameInstance::UGameInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 53–58

```
54 Инициализирует — : Super(ObjectInitializer) , TimerManager(new FTimerManager(this)) , LatentActionManager(new FLatentActionManager())
57 Пустое тело функции.
```

<a id="sym-1327885"></a>

## UGameInstance::FinishDestroy

Source/Runtime/Engine/Private/GameInstance.cpp, строка 60 · function

```
void UGameInstance::FinishDestroy()
```

AST · строки 60–76

```
62 Если (TimerManager)
64   Операция — delete TimerManager
65   Записывает в TimerManager значение nullptr
69 Если (LatentActionManager)
71   Операция — delete LatentActionManager
72   Записывает в LatentActionManager значение nullptr
75 Вызывает Super::FinishDestroy()
```

<a id="sym-1327886"></a>

## UGameInstance::AddReferencedObjects

Source/Runtime/Engine/Private/GameInstance.cpp, строка 78 · function

```
void UGameInstance::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 78–85

```
80 Объявляет — UGameInstance* This = CastChecked<UGameInstance>(InThis);
82 Вызывает This->SubsystemCollection.AddReferencedObjects(This, Collector)
84 Вызывает UObject::AddReferencedObjects(This, Collector)
```

<a id="sym-1327887"></a>

## UGameInstance::GetWorld

Source/Runtime/Engine/Private/GameInstance.cpp, строка 87 · function

```
UWorld * UGameInstance::GetWorld() const
```

AST · строки 87–90

```
89 Возвращает WorldContext ? WorldContext->World() : NULL
```

<a id="sym-1327888"></a>

## UGameInstance::GetEngine

Source/Runtime/Engine/Private/GameInstance.cpp, строка 92 · function

```
UEngine * UGameInstance::GetEngine() const
```

AST · строки 92–95

```
94 Возвращает CastChecked<UEngine>(GetOuter())
```

<a id="sym-1327889"></a>

## UGameInstance::Init

Source/Runtime/Engine/Private/GameInstance.cpp, строка 97 · function

```
void UGameInstance::Init()
```

AST · строки 97–130

```
99 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameInstance::Init)
100 Вызывает ReceiveInit()
102 Если (!IsRunningCommandlet())
104   Объявляет — UClass* SpawnClass = GetOnlineSessionClass();
105   Записывает в OnlineSession значение NewObject<UOnlineSession>(this, SpawnClass)
106   Если (OnlineSession)
108     Вызывает OnlineSession->RegisterOnlineDelegates()
111   Если (!IsDedicatedServerInstance())
113     Объявляет — TSharedPtr<GenericApplication> App = FSlateApplication::Get().GetPlatformApplication();
114     Если (App.IsValid())
116       Вызывает App->RegisterConsoleCommandListener(GenericApplication::FOnConsoleCommandListener::CreateUObject(this, &ThisClass::OnConsoleInput))
120   Вызывает FNetDelegates::OnReceivedNetworkEncryptionToken.BindUObject(this, &ThisClass::ReceivedNetworkEncryptionToken)
121   Вызывает FNetDelegates::OnReceivedNetworkEncryptionAck.BindUObject(this, &ThisClass::ReceivedNetworkEncryptionAck)
122   Вызывает FNetDelegates::OnReceivedNetworkEncryptionFailure.BindUObject(this, &ThisClass::ReceivedNetworkEncryptionFailure)
124   Объявляет — IPlatformInputDeviceMapper& PlatformInputMapper = IPlatformInputDeviceMapper::Get();
125   Вызывает PlatformInputMapper.GetOnInputDeviceConnectionChange().AddUObject(this, &UGameInstance::HandleInputDeviceConnectionChange)
126   Вызывает PlatformInputMapper.GetOnInputDevicePairingChange().AddUObject(this, &UGameInstance::HandleInputDevicePairingChange)
129 Вызывает SubsystemCollection.Initialize(this)
```

<a id="sym-1327890"></a>

## UGameInstance::OnConsoleInput

Source/Runtime/Engine/Private/GameInstance.cpp, строка 132 · function

```
void UGameInstance::OnConsoleInput(const FString & Command)
```

AST · строки 132–145

```
134 Ветка препроцессора — #if !UE_BUILD_SHIPPING
135   Объявляет — UConsole* ViewportConsole = (GEngine->GameViewport != nullptr) ? GEngine->GameViewport->ViewportConsole : nullptr;
136   Если (ViewportConsole)
138     Вызывает ViewportConsole->ConsoleCommand(Command)
140   Иначе
142     Вызывает GEngine->Exec(GetWorld(), *Command)
```

<a id="sym-1327891"></a>

## UGameInstance::Shutdown

Source/Runtime/Engine/Private/GameInstance.cpp, строка 147 · function

```
void UGameInstance::Shutdown()
```

AST · строки 147–178

```
149 Вызывает ReceiveShutdown()
151 Если (OnlineSession)
153   Вызывает OnlineSession->ClearOnlineDelegates()
154   Записывает в OnlineSession значение nullptr
157 Цикл — for (int32 PlayerIdx = LocalPlayers.Num() - 1; PlayerIdx >= 0; --PlayerIdx)
159   Объявляет — ULocalPlayer* Player = LocalPlayers[PlayerIdx];
161   Если (Player)
163     Вызывает RemoveLocalPlayer(Player)
167 Вызывает SubsystemCollection.Deinitialize()
169 Вызывает FNetDelegates::OnReceivedNetworkEncryptionToken.Unbind()
170 Вызывает FNetDelegates::OnReceivedNetworkEncryptionAck.Unbind()
172 Объявляет — IPlatformInputDeviceMapper& PlatformInputMapper = IPlatformInputDeviceMapper::Get();
173 Вызывает PlatformInputMapper.GetOnInputDeviceConnectionChange().RemoveAll(this)
174 Вызывает PlatformInputMapper.GetOnInputDevicePairingChange().RemoveAll(this)
177 Записывает в WorldContext значение nullptr
```

<a id="sym-1327892"></a>

## UGameInstance::HandleInputDeviceConnectionChange

Source/Runtime/Engine/Private/GameInstance.cpp, строка 180 · function

```
void UGameInstance::HandleInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

Передаёт управление OnInputDeviceConnectionChange.Broadcast с аргументами NewConnectionState, PlatformUserId, InputDeviceId. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает OnInputDeviceConnectionChange.Broadcast(NewConnectionState, PlatformUserId, InputDeviceId)
```

<a id="sym-1327893"></a>

## UGameInstance::HandleInputDevicePairingChange

Source/Runtime/Engine/Private/GameInstance.cpp, строка 185 · function

```
void UGameInstance::HandleInputDevicePairingChange(FInputDeviceId InputDeviceId,FPlatformUserId NewUserPlatformId,FPlatformUserId OldUserPlatformId)
```

Передаёт управление OnUserInputDevicePairingChange.Broadcast с аргументами InputDeviceId, NewUserPlatformId, OldUserPlatformId. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает OnUserInputDevicePairingChange.Broadcast(InputDeviceId, NewUserPlatformId, OldUserPlatformId)
```

<a id="sym-1327894"></a>

## UGameInstance::InitializeStandalone

Source/Runtime/Engine/Private/GameInstance.cpp, строка 190 · function

```
void UGameInstance::InitializeStandalone(const FName InPackageName,UPackage * InWorldPackage)
```

AST · строки 190–202

```
193 Записывает в WorldContext значение &GetEngine()->CreateNewWorldContext(EWorldType::Game)
194 Записывает в WorldContext->OwningGameInstance значение this
197 Объявляет — UWorld* DummyWorld = UWorld::CreateWorld(EWorldType::Game, false, InPackageName, InWorldPackage);
198 Вызывает DummyWorld->SetGameInstance(this)
199 Вызывает WorldContext->SetCurrentWorld(DummyWorld)
201 Вызывает Init()
```

<a id="sym-1327895"></a>

## UGameInstance::InitializeForMinimalNetRPC

Source/Runtime/Engine/Private/GameInstance.cpp, строка 204 · function

```
void UGameInstance::InitializeForMinimalNetRPC(const FName InPackageName)
```

AST · строки 204–220

```
206 Вызывает check(!InPackageName.IsNone())
209 Записывает в WorldContext значение &GetEngine()->CreateNewWorldContext(EWorldType::GameRPC)
210 Записывает в WorldContext->OwningGameInstance значение this
212 Объявляет — UPackage* NetWorldPackage = nullptr;
213 Объявляет — UWorld* NetWorld = nullptr;
214 Вызывает CreateMinimalNetRPCWorld(InPackageName, NetWorldPackage, NetWorld)
216 Вызывает NetWorld->SetGameInstance(this)
217 Вызывает WorldContext->SetCurrentWorld(NetWorld)
219 Вызывает Init()
```

<a id="sym-1327896"></a>

## UGameInstance::CreateMinimalNetRPCWorld

Source/Runtime/Engine/Private/GameInstance.cpp, строка 222 · function

```
void UGameInstance::CreateMinimalNetRPCWorld(const FName InPackageName,UPackage * & OutWorldPackage,UWorld * & OutWorld)
```

AST · строки 222–246

```
224 Вызывает check(!InPackageName.IsNone())
226 Объявляет — const FName WorldName = FPackageName::GetShortFName(InPackageName);
229 Записывает в OutWorldPackage значение NewObject<UPackage>(nullptr, InPackageName, RF_Transient)
230 Вызывает OutWorldPackage->ThisContainsMap()
232 Записывает в OutWorld значение NewObject<UWorld>(OutWorldPackage, WorldName)
233 Записывает в OutWorld->WorldType значение EWorldType::GameRPC
234 Вызывает OutWorld->InitializeNewWorld(UWorld::InitializationValues() .InitializeScenes(false) .AllowAudioPlayback(false) .RequiresHitProxies(false) .CreatePhysicsScene(false) .CreateNavigation(false) .CreateAISystem(false) .ShouldSimulatePhysics(false) .EnableTraceCollision(false) .SetTransactional(false) .CreateFXSystem(false) )
```

<a id="sym-1327897"></a>

## GetNetModeFromPlayNetMode

Source/Runtime/Engine/Private/GameInstance.cpp, строка 249 · function

```
ENetMode GetNetModeFromPlayNetMode(const EPlayNetMode InPlayNetMode,const bool bInDedicatedServer)
```

AST · строки 249–277

```
251 Выбор ветви — switch (InPlayNetMode)
253   Ветка EPlayNetMode::PIE_Client
255     Возвращает NM_Client
257   Ветка EPlayNetMode::PIE_ListenServer
259     Если (bInDedicatedServer)
261       Возвращает NM_DedicatedServer
264     Возвращает NM_ListenServer
266   Ветка EPlayNetMode::PIE_Standalone
268     Возвращает NM_Standalone
270   Ветка default
272     Выходит из ближайшего цикла или switch — break;
276 Возвращает NM_Standalone
```

<a id="sym-1327898"></a>

## UGameInstance::InitializeForPlayInEditor

Source/Runtime/Engine/Private/GameInstance.cpp, строка 279 · function

```
FGameInstancePIEResult UGameInstance::InitializeForPlayInEditor(int32 PIEInstanceIndex,const FGameInstancePIEParameters & Params)
```

AST · строки 279–374

```
281 Вызывает FWorldDelegates::OnPIEStarted.Broadcast(this)
282 Вызывает FWorldDelegates::OnPIEMapCreated.Broadcast(this)
284 Объявляет — UEditorEngine* const EditorEngine = CastChecked<UEditorEngine>(GetEngine());
287 Записывает в WorldContext значение EditorEngine->GetWorldContextFromPIEInstance(PIEInstanceIndex)
289 Если (!WorldContext)
292   Записывает в WorldContext значение &EditorEngine->CreateNewWorldContext(EWorldType::PIE)
293   Записывает в WorldContext->PIEInstance значение PIEInstanceIndex
296 Записывает в WorldContext->PIEWorldFeatureLevel значение Params.WorldFeatureLevel
298 Записывает в WorldContext->RunAsDedicated значение Params.bRunAsDedicated
300 Записывает в WorldContext->bIsPrimaryPIEInstance значение Params.bIsPrimaryPIEClient
302 Записывает в WorldContext->OwningGameInstance значение this
304 Объявляет — UWorld* EditorWorld = EditorEngine->GetEditorWorldContext().World();
305 Объявляет — const FString WorldPackageName = EditorWorld->GetOutermost()->GetName();
308 Записывает в WorldContext->LastURL.Map значение WorldPackageName
309 Записывает в WorldContext->PIEPrefix значение WorldContext->PIEInstance != INDEX_NONE ? UWorld::BuildPIEPackagePrefix(WorldContext->PIEInstance) : FString()
313 Объявляет — UWorld* NewWorld = nullptr;
315 Объявляет — bool bNeedsGarbageCollection = false;
317 Если (Params.NetMode == EPlayNetMode::PIE_Client)
320   Записывает в NewWorld значение EditorEngine->CreatePIEWorldFromEntry(*WorldContext, EditorWorld, PIEMapName)
322 Иначе
324   Если (Params.OverrideMapURL.Len() > 0)
327     Объявляет — FSoftObjectPath TargetWorld = FSoftObjectPath(Params.OverrideMapURL);
328     Объявляет — UWorld* WorldToDuplicate = Cast<UWorld>(TargetWorld.TryLoad());
329     Если (WorldToDuplicate && EditorWorld->Scene != nullptr)
331       Вызывает WorldToDuplicate->ShaderPlatformChanged(EditorWorld->Scene->GetShaderPlatform(), false)
332       Записывает в NewWorld значение EditorEngine->CreatePIEWorldByDuplication(*WorldContext, WorldToDuplicate, PIEMapName)
335   Иначе
338     Записывает в NewWorld значение EditorEngine->CreatePIEWorldByDuplication(*WorldContext, EditorWorld, PIEMapName)
342   Записывает в bNeedsGarbageCollection значение true
346 Если (NewWorld == nullptr)
348   Возвращает FGameInstancePIEResult::Failure(NSLOCTEXT("UnrealEd", "Error_FailedCreateEditorPreviewWorld", "Failed to create editor preview world."))
351 Вызывает NewWorld->SetPlayInEditorInitialNetMode(GetNetModeFromPlayNetMode(Params.NetMode, Params.bRunAsDedicated))
352 Вызывает NewWorld->SetGameInstance(this)
353 Вызывает WorldContext->SetCurrentWorld(NewWorld)
354 Вызывает WorldContext->AddRef(static_cast<UWorld*&>(EditorEngine->PlayWorld))
355 Записывает в NewWorld->bKismetScriptError значение Params.bAnyBlueprintErrors
358 Если (bNeedsGarbageCollection)
360   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
364 Вызывает Init()
368 Вызывает EditorEngine->PostCreatePIEWorld(NewWorld)
370 Вызывает FWorldDelegates::OnPIEMapReady.Broadcast(this)
373 Возвращает FGameInstancePIEResult::Success()
```

<a id="sym-1327899"></a>

## UGameInstance::ReportPIEStartupTime

Source/Runtime/Engine/Private/GameInstance.cpp, строка 377 · function

```
void UGameInstance::ReportPIEStartupTime()
```

AST · строки 377–395

```
379 Если (!bReportedPIEStartupTime)
381   Объявляет — static bool bHasRunPIEThisSession = false;
383   Объявляет — bool bReportFirstTime = false;
385   Если (!bHasRunPIEThisSession)
387     Записывает в bReportFirstTime значение true
388     Записывает в bHasRunPIEThisSession значение true
391   Записывает в bReportedPIEStartupTime значение true
394 Вызывает FWorldDelegates::OnPIEReady.Broadcast(this)
```

<a id="sym-1327900"></a>

## UGameInstance::StartPlayInEditorGameInstance

Source/Runtime/Engine/Private/GameInstance.cpp, строка 398 · function

```
FGameInstancePIEResult UGameInstance::StartPlayInEditorGameInstance(ULocalPlayer * LocalPlayer,const FGameInstancePIEParameters & Params)
```

AST · строки 398–579

```
400 Если (!Params.EditorPlaySettings)
402   Возвращает FGameInstancePIEResult::Failure(NSLOCTEXT("UnrealEd", "Error_InvalidEditorPlaySettings", "Invalid Editor Play Settings!"))
405 Если (PIEStartTime == 0)
407   Записывает в PIEStartTime значение Params.PIEStartTime
410 Вызывает BroadcastOnStart()
412 Объявляет — UEditorEngine* const EditorEngine = CastChecked<UEditorEngine>(GetEngine());
415 Если (Params.NetMode == PIE_Client)
417   Объявляет — FString Error;
418   Объявляет — FURL BaseURL = WorldContext->LastURL;
420   Объявляет — FString URLString("127.0.0.1");
421   Объявляет — uint16 ServerPort = 0;
422   Если (Params.EditorPlaySettings->GetServerPort(ServerPort))
424     Обновляет URLString операцией += с FString::Printf(TEXT(":%hu"), ServerPort)
427   Если (Params.EditorPlaySettings->IsNetworkEmulationEnabled())
429     Если (Params.EditorPlaySettings->NetworkEmulationSettings.IsEmulationEnabledForTarget(NetworkEmulationTarget::Client))
431       Обновляет URLString операцией += с Params.EditorPlaySettings->NetworkEmulationSettings.BuildPacketSettingsForURL()
435   Если (EditorEngine->Browse(*WorldContext, FURL(&BaseURL, *URLString, (ETravelType)TRAVEL_Absolute), Error) == EBrowseReturnVal::Pending)
437     Записывает в EditorEngine->TransitionType значение ETransitionType::WaitingToConnect
439   Иначе
441     Возвращает FGameInstancePIEResult::Failure(FText::Format(NSLOCTEXT("UnrealEd", "Error_CouldntLaunchPIEClient", "Couldn't Launch PIE Client: {0}"), FText::FromString(Error)))
444 Иначе
446   Объявляет — FScopedSlowTask SlowTask(100, NSLOCTEXT("UnrealEd", "StartPlayInEditor", "Starting PIE..."));
450   Вызывает SlowTask.MakeDialogDelayed(1.0f, false, false)
453   Объявляет — UWorld* const PlayWorld = GetWorld();
455   Объявляет — FString ExtraURLOptions;
456   Если (Params.EditorPlaySettings->IsNetworkEmulationEnabled())
458     Объявляет — NetworkEmulationTarget CurrentTarget = Params.NetMode == PIE_ListenServer ? NetworkEmulationTarget::Server : NetworkEmulationTarget::Client;
459     Если (Params.EditorPlaySettings->NetworkEmulationSettings.IsEmulationEnabledForTarget(CurrentTarget))
461       Обновляет ExtraURLOptions операцией += с Params.EditorPlaySettings->NetworkEmulationSettings.BuildPacketSettingsForURL()
466   Объявляет — FURL URL;
468   Если (EditorEngine->UserEditedPlayWorldURL.Len() > 0 || Params.OverrideMapURL.Len() > 0)
470     Объявляет — FString UserURL = EditorEngine->UserEditedPlayWorldURL.Len() > 0 ? EditorEngine->UserEditedPlayWorldURL : Params.OverrideMapURL;
471     Обновляет UserURL операцией += с ExtraURLOptions
474     Записывает в URL значение FURL(NULL, *UserURL, TRAVEL_Absolute)
475     Если (URL.Map != PIEMapName)
478       Записывает в URL.Map значение PIEMapName
481   Иначе
484     Записывает в URL значение FURL(NULL, *EditorEngine->BuildPlayWorldURL(*PIEMapName, Params.bStartInSpectatorMode, ExtraURLOptions), TRAVEL_Absolute)
488   Вызывает SetPersistentTravelURL(URL)
491   Объявляет — AActor* PlayerStart = NULL;
492   Если (!EditorEngine->SpawnPlayFromHereStart(PlayWorld, PlayerStart))
495     Возвращает FGameInstancePIEResult::Failure(NSLOCTEXT("UnrealEd", "Error_FailedCreatePlayFromHerePlayerStart", "Failed to create PlayerStart at desired starting location."))
498   Если (!PlayWorld->SetGameMode(URL))
501     Возвращает FGameInstancePIEResult::Failure(NSLOCTEXT("UnrealEd", "Error_FailedCreateEditorPreviewWorld", "Failed to create editor preview world."))
504   Объявляет — FGameInstancePIEResult PostCreateGameModeResult = PostCreateGameModeForPIE(Params, PlayWorld->GetAuthGameMode<AGameModeBase>());
505   Если (!PostCreateGameModeResult.IsSuccess())
507     Возвращает PostCreateGameModeResult
510   Вызывает SlowTask.EnterProgressFrame(10, NSLOCTEXT("UnrealEd", "PIEFlushingLevelStreaming", "Starting PIE (Loading always loaded objects)..."))
513   Вызывает PlayWorld->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
515   Объявляет — UGameViewportClient* const GameViewport = GetGameViewportClient();
516   Если (GameViewport != NULL && GameViewport->Viewport != NULL)
518     Вызывает SlowTask.EnterProgressFrame(25, NSLOCTEXT("UnrealEd", "PIEWaitingForInitialLevelStreaming", "Starting PIE (Waiting for initial level streaming)..."))
520     Вызывает GEngine->BlockTillLevelStreamingCompleted(PlayWorld)
523   Вызывает SlowTask.EnterProgressFrame(10, NSLOCTEXT("UnrealEd", "PIECreatingAISystem", "Starting PIE (Creating AI System)..."))
524   Вызывает PlayWorld->CreateAISystem()
526   Вызывает SlowTask.EnterProgressFrame(10, NSLOCTEXT("UnrealEd", "PIEInitializingActors", "Starting PIE (Initializing Actors)..."))
528   Объявляет — FRegisterComponentContext Context(PlayWorld);
529   Вызывает PlayWorld->InitializeActorsForPlay(URL, true, &Context)
532   Вызывает FNavigationSystem::AddNavigationSystemToWorld(*PlayWorld, FNavigationSystemRunMode::PIEMode)
535   Если (LocalPlayer)
537     Объявляет — FString Error;
538     Если (!LocalPlayer->SpawnPlayActor(URL.ToString(1), Error, PlayWorld))
540       Возвращает FGameInstancePIEResult::Failure(FText::Format(NSLOCTEXT("UnrealEd", "Error_CouldntSpawnPlayer", "Couldn't spawn player: {0}"), FText::FromString(Error)))
543     Если (GameViewport != NULL && GameViewport->Viewport != NULL)
545       Вызывает SlowTask.EnterProgressFrame(25, NSLOCTEXT("UnrealEd", "PIEWaitingForLevelStreaming", "Starting PIE (Waiting for level streaming)..."))
547       Вызывает GEngine->BlockTillLevelStreamingCompleted(PlayWorld)
551   Если (Params.NetMode == PIE_ListenServer)
554     Объявляет — uint32 ListenPort = 0;
555     Объявляет — uint16 ServerPort = 0;
556     Если (Params.EditorPlaySettings->GetServerPort(ServerPort))
558       Записывает в ListenPort значение ServerPort
562     Вызывает ensureMsgf(EnableListenServer(true, ListenPort), TEXT("Starting Listen Server for Play in Editor failed!"))
565   Вызывает SlowTask.EnterProgressFrame(10, NSLOCTEXT("UnrealEd", "PIEBeginPlay", "Starting PIE (Begin play)..."))
566   Вызывает PlayWorld->BeginPlay()
568   Вызывает SlowTask.EnterProgressFrame(10)
569   Ветка препроцессора — #if WITH_EDITOR
570     Если (PlayWorld->WorldType == EWorldType::PIE)
572       Вызывает ReportPIEStartupTime()
578 Возвращает FGameInstancePIEResult::Success()
```

<a id="sym-1327901"></a>

## UGameInstance::PostCreateGameModeForPIE

Source/Runtime/Engine/Private/GameInstance.cpp, строка 581 · function

```
FGameInstancePIEResult UGameInstance::PostCreateGameModeForPIE(const FGameInstancePIEParameters & Params,AGameModeBase * GameMode)
```

Возвращает результат FGameInstancePIEResult::Success без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает FGameInstancePIEResult::Success()
```

<a id="sym-1327902"></a>

## UGameInstance::GetGameViewportClient

Source/Runtime/Engine/Private/GameInstance.cpp, строка 588 · function

```
UGameViewportClient * UGameInstance::GetGameViewportClient() const
```

AST · строки 588–592

```
590 Объявляет — FWorldContext* const WC = GetWorldContext();
591 Возвращает WC ? WC->GameViewport : nullptr
```

<a id="sym-1327903"></a>

## UGameInstance::OnWorldChanged

Source/Runtime/Engine/Private/GameInstance.cpp, строка 594 · function

```
void UGameInstance::OnWorldChanged(UWorld * OldWorld,UWorld * NewWorld)
```

AST · строки 594–619

```
596 Если (NewWorld)
599   Объявляет — FWorldContext* NewWorldContext = const_cast<FWorldContext*>(GEngine->GetWorldContextFromWorld(NewWorld));
601   Если (WorldContext == nullptr)
604     Записывает в WorldContext значение NewWorldContext
606   Иначе
606     Если (WorldContext != NewWorldContext)
608       Вызывает UE_LOGF(LogLoad, Warning, "GameInstance %ls changed from world %ls to world %ls with a different world context!", *GetName(), *GetPathNameSafe(OldWorld), *GetPathNameSafe(NewWorld))
609       Записывает в WorldContext значение NewWorldContext
612 Иначе
615   Записывает в WorldContext значение nullptr
618 Вызывает FWorldDelegates::OnGameInstanceWorldChanged.Broadcast(this, OldWorld, NewWorld)
```

<a id="sym-1327904"></a>

## UGameInstance::StartGameInstance

Source/Runtime/Engine/Private/GameInstance.cpp, строка 626 · function

```
void UGameInstance::StartGameInstance()
```

AST · строки 626–734

```
628 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameInstance::StartGameInstance)
629 Объявляет — UEngine* const Engine = GetEngine();
633 Объявляет — FURL DefaultURL;
634 Вызывает DefaultURL.LoadURLConfig(TEXT("DefaultPlayer"), GGameIni)
637 Объявляет — EBrowseReturnVal::Type BrowseRet = EBrowseReturnVal::Failure;
638 Объявляет — FString Error;
640 Объявляет — const TCHAR* Tmp = FCommandLine::Get();
642 Ветка препроцессора — #if UE_BUILD_SHIPPING && !UE_SERVER && !UE_ALLOW_MAP_OVERRIDE_IN_SHIPPING && !ENABLE_PGO_PROFILE
644   Записывает в Tmp значение TEXT("")
647 Ветка препроцессора — #if !UE_SERVER
649   Объявляет — FString ReplayCommand;
650   Если (FParse::Value(Tmp, TEXT("-REPLAY="), ReplayCommand))
652     Если (PlayReplay(ReplayCommand))
654       Завершает вызов без значения
657   Иначе
657     Если (FParse::Value(Tmp, TEXT("-REPLAYPLAYLIST="), ReplayCommand, false))
659       Объявляет — FReplayPlaylistParams Params;
660       Если (ReplayCommand.ParseIntoArray(Params.Playlist, TEXT(",")))
662         Если (PlayReplayPlaylist(Params))
664           Завершает вызов без значения
670 Объявляет — const UGameMapsSettings* GameMapsSettings = GetDefault<UGameMapsSettings>();
671 Объявляет — const FString& DefaultMap = GameMapsSettings->GetGameDefaultMap();
673 Объявляет — FString PackageName;
674 Если (!GetMapOverrideName(Tmp, PackageName))
676   Записывает в PackageName значение DefaultMap + GameMapsSettings->LocalMapOptions
682 Объявляет — FName InitialWorldContextHandle = WorldContext->ContextHandle;
684 Объявляет — FURL URL(&DefaultURL, *PackageName, TRAVEL_Partial);
685 Если (URL.Valid)
687   Записывает в BrowseRet значение Engine->Browse(*WorldContext, URL, Error)
691 Если (BrowseRet == EBrowseReturnVal::Failure)
693   Вызывает UE_LOGF(LogLoad, Error, "%ls", *FString::Printf(TEXT("Failed to enter %s: %s. Please check the log for errors."), *URL.Map, *Error))
696   Если (FCString::Stricmp(*PackageName, *DefaultMap) != 0)
699     Записывает в WorldContext значение &Engine->GetWorldContextFromHandleChecked(InitialWorldContextHandle)
701     Объявляет — const FText Message = FText::Format(NSLOCTEXT("Engine", "MapNotFound", "The map specified on the commandline '{0}' could not be found. Would you like to load the default map instead?"), FText::FromString(URL.Map));
702     Если ( FCString::Stricmp(*URL.Map, *DefaultMap) != 0 && FMessageDialog::Open(EAppMsgType::OkCancel, Message) != EAppReturnType::Ok)
706       Вызывает FPlatformMisc::RequestExit(false, TEXT("UGameInstance::StartGameInstance.Cancelled"))
707       Завершает вызов без значения
709     Иначе
711       Записывает в BrowseRet значение Engine->Browse(*WorldContext, FURL(&DefaultURL, *(DefaultMap + GameMapsSettings->LocalMapOptions), TRAVEL_Partial), Error)
714   Иначе
716     Объявляет — const FText Message = FText::Format(NSLOCTEXT("Engine", "MapNotFoundNoFallback", "The map specified on the commandline '{0}' could not be found. Exiting."), FText::FromString(URL.Map));
717     Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
718     Вызывает FPlatformMisc::RequestExit(false, TEXT("UGameInstance::StartGameInstance.MapNotFound"))
719     Завершает вызов без значения
724 Если (BrowseRet == EBrowseReturnVal::Failure)
726   Вызывает UE_LOGF(LogLoad, Error, "%ls", *FString::Printf(TEXT("Failed to enter %s: %s. Please check the log for errors."), *DefaultMap, *Error))
727   Объявляет — const FText Message = FText::Format(NSLOCTEXT("Engine", "DefaultMapNotFound", "The default map '{0}' could not be found. Exiting."), FText::FromString(DefaultMap));
728   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
729   Вызывает FPlatformMisc::RequestExit(false, TEXT("UGameInstance::StartGameInstance.BrowseFailure"))
730   Завершает вызов без значения
733 Вызывает BroadcastOnStart()
```

<a id="sym-1327905"></a>

## UGameInstance::BroadcastOnStart

Source/Runtime/Engine/Private/GameInstance.cpp, строка 736 · function

```
void UGameInstance::BroadcastOnStart()
```

AST · строки 736–740

```
738 Вызывает FWorldDelegates::OnStartGameInstance.Broadcast(this)
739 Вызывает OnStart()
```

<a id="sym-1327906"></a>

## UGameInstance::OnStart

Source/Runtime/Engine/Private/GameInstance.cpp, строка 742 · function

```
void UGameInstance::OnStart()
```

AST · строки 742–745

```
743 Пустое тело функции.
```

<a id="sym-1327907"></a>

## UGameInstance::GetMapOverrideName

Source/Runtime/Engine/Private/GameInstance.cpp, строка 747 · function

```
bool UGameInstance::GetMapOverrideName(const TCHAR * CmdLine,FString & OverrideMapName)
```

AST · строки 747–773

```
749 Объявляет — const TCHAR* ParsedCmdLine = CmdLine;
751 Цикл с условием — while (*ParsedCmdLine)
753   Объявляет — FString Token = FParse::Token(ParsedCmdLine, 0);
755   Если (Token.IsEmpty())
757     Переходит к следующей итерации — continue;
760   Если (Token[0] != TCHAR('-'))
762     Записывает в OverrideMapName значение Token
764     Возвращает true
766   Иначе
766     Если (FParse::Value(*Token, TEXT("-map="), OverrideMapName))
768       Возвращает true
772 Возвращает false
```

<a id="sym-1327908"></a>

## UGameInstance::HandleOpenCommand

Source/Runtime/Engine/Private/GameInstance.cpp, строка 775 · function

```
bool UGameInstance::HandleOpenCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 775–781

```
777 Вызывает check(WorldContext && WorldContext->World() == InWorld)
779 Объявляет — UEngine* const Engine = GetEngine();
780 Возвращает Engine->HandleOpenCommand(Cmd, Ar, InWorld)
```

<a id="sym-1327909"></a>

## UGameInstance::HandleDisconnectCommand

Source/Runtime/Engine/Private/GameInstance.cpp, строка 783 · function

```
bool UGameInstance::HandleDisconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 783–789

```
785 Вызывает check(WorldContext && WorldContext->World() == InWorld)
787 Объявляет — UEngine* const Engine = GetEngine();
788 Возвращает Engine->HandleDisconnectCommand(Cmd, Ar, InWorld)
```

<a id="sym-1327910"></a>

## UGameInstance::HandleReconnectCommand

Source/Runtime/Engine/Private/GameInstance.cpp, строка 791 · function

```
bool UGameInstance::HandleReconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 791–797

```
793 Вызывает check(WorldContext && WorldContext->World() == InWorld)
795 Объявляет — UEngine* const Engine = GetEngine();
796 Возвращает Engine->HandleReconnectCommand(Cmd, Ar, InWorld)
```

<a id="sym-1327911"></a>

## UGameInstance::HandleTravelCommand

Source/Runtime/Engine/Private/GameInstance.cpp, строка 799 · function

```
bool UGameInstance::HandleTravelCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 799–805

```
801 Вызывает check(WorldContext && WorldContext->World() == InWorld)
803 Объявляет — UEngine* const Engine = GetEngine();
804 Возвращает Engine->HandleTravelCommand(Cmd, Ar, InWorld)
```

<a id="sym-1327912"></a>

## UGameInstance::Exec

Source/Runtime/Engine/Private/GameInstance.cpp, строка 808 · function

```
bool UGameInstance::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 808–829

```
811 Если (FParse::Command(&Cmd, TEXT("OPEN")))
813   Возвращает HandleOpenCommand(Cmd, Ar, InWorld)
815 Иначе
815   Если (FParse::Command(&Cmd, TEXT("DISCONNECT")))
817     Возвращает HandleDisconnectCommand(Cmd, Ar, InWorld)
819   Иначе
819     Если (FParse::Command(&Cmd, TEXT("RECONNECT")))
821       Возвращает HandleReconnectCommand(Cmd, Ar, InWorld)
823     Иначе
823       Если (FParse::Command(&Cmd, TEXT("TRAVEL")))
825         Возвращает HandleTravelCommand(Cmd, Ar, InWorld)
828 Возвращает false
```

<a id="sym-1327913"></a>

## UGameInstance::CreateInitialPlayer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 832 · function

```
ULocalPlayer * UGameInstance::CreateInitialPlayer(FString & OutError)
```

AST · строки 832–835

```
834 Возвращает CreateLocalPlayer(IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser(), OutError, false)
```

<a id="sym-1327914"></a>

## UGameInstance::CreateLocalPlayer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 837 · function

```
ULocalPlayer * UGameInstance::CreateLocalPlayer(int32 ControllerId,FString & OutError,bool bSpawnPlayerController)
```

AST · строки 837–844

```
840 Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId);
841 Объявляет — FInputDeviceId DummyInputDevice = INPUTDEVICEID_NONE;
842 Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DummyInputDevice)
843 Возвращает CreateLocalPlayer(UserId, OutError, bSpawnPlayerController)
```

<a id="sym-1327915"></a>

## UGameInstance::CreateLocalPlayer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 846 · function

```
ULocalPlayer * UGameInstance::CreateLocalPlayer(FPlatformUserId UserId,FString & OutError,bool bSpawnPlayerController)
```

AST · строки 846–946

```
848 Вызывает check(GetEngine()->LocalPlayerClass != NULL)
850 Объявляет — ULocalPlayer* NewPlayer = NULL;
851 Объявляет — int32 InsertIndex = INDEX_NONE;
852 Объявляет — UGameViewportClient* GameViewport = GetGameViewportClient();
854 Если (GameViewport == nullptr)
856   Если (ensure(IsDedicatedServerInstance()))
858     Записывает в OutError значение FString::Printf(TEXT("Dedicated servers cannot have local players"))
859     Возвращает nullptr
863 Объявляет — const int32 MaxSplitscreenPlayers = GameViewport ? GameViewport->MaxSplitscreenPlayers : 1;
865 Если (FindLocalPlayerFromPlatformUserId(UserId) != NULL)
867   Записывает в OutError значение FString::Printf(TEXT("A local player already exists for PlatformUserId %d,"), UserId.GetInternalId())
869 Иначе
869   Если (LocalPlayers.Num() < MaxSplitscreenPlayers)
872     Если (!UserId.IsValid())
874       Цикл — for (int32 Id = 0; Id < MaxSplitscreenPlayers; ++Id)
877         Объявляет — FPlatformUserId DummyId = IPlatformInputDeviceMapper::Get().GetPlatformUserForUserIndex(Id);
879         Если (DummyId.IsValid())
881           Записывает в UserId значение DummyId
884         Если (FindLocalPlayerFromControllerId(Id) == nullptr)
886           Выходит из ближайшего цикла или switch — break;
889       Вызывает check(UserId.GetInternalId() < MaxSplitscreenPlayers)
891     Иначе
891       Если (UserId.GetInternalId() >= MaxSplitscreenPlayers)
893         Вызывает UE_LOGF(LogPlayerManagement, Warning, "Controller ID (%d) is unlikely to map to any physical device, so this player will not receive input", UserId.GetInternalId())
896     Записывает в NewPlayer значение NewObject<ULocalPlayer>(GetEngine(), GetEngine()->LocalPlayerClass)
898     Объявляет — static int32 NextLocalPlayerIdentifier = 0;
899     Вызывает NewPlayer->SetConnectionIdentifier(NextLocalPlayerIdentifier)
900     Операция — NextLocalPlayerIdentifier++
902     Записывает в InsertIndex значение AddLocalPlayer(NewPlayer, UserId)
903     Объявляет — UWorld* CurrentWorld = GetWorld();
904     Если (bSpawnPlayerController && InsertIndex != INDEX_NONE && CurrentWorld != nullptr)
906       Если (CurrentWorld->GetNetMode() != NM_Client)
909         Если (!NewPlayer->SpawnPlayActor("", OutError, CurrentWorld))
911           Вызывает RemoveLocalPlayer(NewPlayer)
912           Записывает в NewPlayer значение nullptr
915       Иначе
915         Если (CurrentWorld->IsPlayingReplay())
917           Если (UDemoNetDriver* DemoNetDriver = CurrentWorld->GetDemoNetDriver())
920             Если (!DemoNetDriver->SpawnSplitscreenViewer(NewPlayer, CurrentWorld))
922               Вызывает RemoveLocalPlayer(NewPlayer)
923               Записывает в NewPlayer значение nullptr
927         Иначе
930           Объявляет — TArray<FString> Options;
931           Вызывает NewPlayer->SendSplitJoin(Options)
935   Иначе
937     Записывает в OutError значение FString::Printf(TEXT( "Maximum number of players (%d) already created.  Unable to create more."), MaxSplitscreenPlayers)
940 Если (OutError != TEXT(""))
942   Вызывает UE_LOGF(LogPlayerManagement, Log, "UPlayer* creation failed with error: %ls", *OutError)
945 Возвращает NewPlayer
```

<a id="sym-1327916"></a>

## UGameInstance::AddLocalPlayer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 948 · function

```
int32 UGameInstance::AddLocalPlayer(ULocalPlayer * NewLocalPlayer,FPlatformUserId UserId)
```

AST · строки 948–972

```
950 Если (NewLocalPlayer == nullptr)
952   Возвращает INDEX_NONE
956 Объявляет — const int32 InsertIndex = LocalPlayers.AddUnique(NewLocalPlayer);
959 Вызывает NewLocalPlayer->PlayerAdded(GetGameViewportClient(), UserId)
962 Если ( GetGameViewportClient() != nullptr)
964   Вызывает GetGameViewportClient()->NotifyPlayerAdded(InsertIndex, NewLocalPlayer)
967 Вызывает UE_LOGF(LogPlayerManagement, Log, "UGameInstance::AddLocalPlayer: Added player %ls with PlatformUserId %d at index %d (%d remaining players)", *NewLocalPlayer->GetName(), NewLocalPlayer->GetPlatformUserId().GetInternalId(), InsertIndex, LocalPlayers.Num())
969 Вызывает OnLocalPlayerAddedEvent.Broadcast(NewLocalPlayer)
971 Возвращает InsertIndex
```

<a id="sym-1327917"></a>

## UGameInstance::RemoveLocalPlayer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 974 · function

```
bool UGameInstance::RemoveLocalPlayer(ULocalPlayer * ExistingPlayer)
```

AST · строки 974–1038

```
977 Если (ExistingPlayer->PlayerController != nullptr)
979   Объявляет — bool bShouldRemovePlayer = (ExistingPlayer->PlayerController->GetLocalRole() == ROLE_Authority);
982   Вызывает ExistingPlayer->PlayerController->CleanupGameViewport()
984   Объявляет — UWorld* CurrentWorld = GetWorld();
985   Если (CurrentWorld && CurrentWorld->IsPlayingReplay())
987     Если (UDemoNetDriver* DemoNetDriver = CurrentWorld->GetDemoNetDriver())
989       Если (!DemoNetDriver->RemoveSplitscreenViewer(ExistingPlayer->PlayerController))
991         Вызывает UE_LOGF(LogPlayerManagement, Warning, "UGameInstance::RemovePlayer: Did not remove player %ls with ControllerId %i as it was unable to be removed from the demo", *ExistingPlayer->GetName(), ExistingPlayer->GetControllerId())
996     Записывает в bShouldRemovePlayer значение true
1000   Если (bShouldRemovePlayer)
1003     Вызывает ExistingPlayer->PlayerController->Destroy(true)
1008 Объявляет — const int32 OldIndex = LocalPlayers.Find(ExistingPlayer);
1010 Если (ensure(OldIndex != INDEX_NONE))
1012   Вызывает ExistingPlayer->PlayerRemoved()
1013   Вызывает LocalPlayers.RemoveAt(OldIndex)
1016   Если (GetGameViewportClient() != nullptr)
1018     Вызывает GetGameViewportClient()->NotifyPlayerRemoved(OldIndex, ExistingPlayer)
1024 Записывает в ExistingPlayer->ViewportClient значение nullptr
1026 Вызывает UE_LOGF(LogPlayerManagement, Log, "UGameInstance::RemovePlayer: Removed player %ls with ControllerId %i at index %i (%i remaining players)", *ExistingPlayer->GetName(), ExistingPlayer->GetControllerId(), OldIndex, LocalPlayers.Num())
1028 Вызывает OnLocalPlayerRemovedEvent.Broadcast(ExistingPlayer)
1031 Если (!UObjectBaseUtility::IsGarbageEliminationEnabled())
1033   Вызывает ExistingPlayer->MarkAsGarbage()
1034   Вызывает GEngine->ForceGarbageCollection()
1037 Возвращает true
```

<a id="sym-1327918"></a>

## UGameInstance::DebugCreatePlayer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1040 · function

```
void UGameInstance::DebugCreatePlayer(int32 ControllerId)
```

AST · строки 1040–1063

```
1042 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1043   Объявляет — FString Error;
1044   Объявляет — const ULocalPlayer* LP = CreateLocalPlayer(ControllerId, Error, true);
1045   Если (Error.Len() > 0 || !LP)
1047     Вызывает UE_LOGF(LogPlayerManagement, Error, "Failed to DebugCreatePlayer: %ls", *Error)
1049   Иначе
1051     Объявляет — FPlatformUserId UserId = LP->GetPlatformUserId();
1052     Объявляет — FInputDeviceId InputDevice = INPUTDEVICEID_NONE;
1053     Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1054     Вызывает DeviceMapper.RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, InputDevice)
1057     Если (!DeviceMapper.GetUserForInputDevice(InputDevice).IsValid())
1059       Вызывает DeviceMapper.Internal_MapInputDeviceToUser(InputDevice, UserId, EInputDeviceConnectionState::Connected)
```

<a id="sym-1327919"></a>

## UGameInstance::DebugRemovePlayer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1065 · function

```
void UGameInstance::DebugRemovePlayer(int32 ControllerId)
```

AST · строки 1065–1075

```
1067 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1069   Объявляет — ULocalPlayer* const ExistingPlayer = FindLocalPlayerFromControllerId(ControllerId);
1070   Если (ExistingPlayer != NULL)
1072     Вызывает RemoveLocalPlayer(ExistingPlayer)
```

<a id="sym-1327920"></a>

## UGameInstance::GetNumLocalPlayers

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1077 · function

```
int32 UGameInstance::GetNumLocalPlayers() const
```

Возвращает результат LocalPlayers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1077–1080

```
1079 Возвращает LocalPlayers.Num()
```

<a id="sym-1327921"></a>

## UGameInstance::GetLocalPlayerByIndex

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1082 · function

```
ULocalPlayer * UGameInstance::GetLocalPlayerByIndex(const int32 Index) const
```

AST · строки 1082–1090

```
1084 Если (LocalPlayers.IsValidIndex(Index))
1086   Возвращает LocalPlayers[Index]
1089 Возвращает nullptr
```

<a id="sym-1327922"></a>

## UGameInstance::GetFirstLocalPlayerController

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1092 · function

```
APlayerController * UGameInstance::GetFirstLocalPlayerController(const UWorld * World) const
```

AST · строки 1092–1122

```
1095 Если (World == nullptr || World == GetWorld())
1097   Перебор — for (ULocalPlayer* Player : LocalPlayers)
1100     Если (Player && Player->PlayerController)
1103       Возвращает Player->PlayerController
1107 Иначе
1110   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
1112     Объявляет — APlayerController* PC = Iterator->Get();
1113     Если (PC && PC->IsLocalController())
1115       Возвращает PC
1121 Возвращает nullptr
```

<a id="sym-1327923"></a>

## UGameInstance::GetPrimaryPlayerController

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1124 · function

```
APlayerController * UGameInstance::GetPrimaryPlayerController(bool bRequiresValidUniqueId) const
```

AST · строки 1124–1143

```
1126 Объявляет — UWorld* World = GetWorld();
1128 Объявляет — APlayerController* PrimaryController = nullptr;
1129 Если (ensure(World))
1131   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
1133     Объявляет — APlayerController* NextPlayer = Iterator->Get();
1134     Если (NextPlayer && NextPlayer->PlayerState && NextPlayer->IsPrimaryPlayer() && (!bRequiresValidUniqueId || NextPlayer->PlayerState->GetUniqueId().IsValid()))
1136       Записывает в PrimaryController значение NextPlayer
1137       Выходит из ближайшего цикла или switch — break;
1142 Возвращает PrimaryController
```

<a id="sym-1327924"></a>

## UGameInstance::GetPrimaryPlayerUniqueIdRepl

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1145 · function

```
FUniqueNetIdRepl UGameInstance::GetPrimaryPlayerUniqueIdRepl() const
```

AST · строки 1145–1166

```
1147 Объявляет — ULocalPlayer* PrimaryLP = nullptr;
1149 Объявляет — TArray<ULocalPlayer*>::TConstIterator LocalPlayerIt = GetLocalPlayerIterator();
1150 Цикл — for (; LocalPlayerIt && *LocalPlayerIt; ++LocalPlayerIt)
1152   Записывает в PrimaryLP значение *LocalPlayerIt
1153   Если (PrimaryLP && PrimaryLP->PlayerController && PrimaryLP->PlayerController->IsPrimaryPlayer())
1155     Выходит из ближайшего цикла или switch — break;
1159 Объявляет — FUniqueNetIdRepl LocalUserId;
1160 Если (PrimaryLP)
1162   Записывает в LocalUserId значение PrimaryLP->GetPreferredUniqueNetId()
1165 Возвращает LocalUserId
```

<a id="sym-1327925"></a>

## UGameInstance::FindLocalPlayerFromControllerId

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1168 · function

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromControllerId(const int32 ControllerId) const
```

AST · строки 1168–1179

```
1170 Перебор — for (ULocalPlayer * LP : LocalPlayers)
1172   Если (LP && (LP->GetControllerId() == ControllerId))
1174     Возвращает LP
1178 Возвращает nullptr
```

<a id="sym-1327926"></a>

## UGameInstance::FindLocalPlayerFromPlatformUserId

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1181 · function

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromPlatformUserId(const FPlatformUserId UserId) const
```

AST · строки 1181–1192

```
1183 Перебор — for (ULocalPlayer* LP : LocalPlayers)
1185   Если (LP && (LP->GetPlatformUserId() == UserId))
1187     Возвращает LP
1191 Возвращает nullptr
```

<a id="sym-1327927"></a>

## UGameInstance::FindLocalPlayerFromDeviceId

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1194 · function

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromDeviceId(const FInputDeviceId DeviceID) const
```

AST · строки 1194–1198

```
1196 Объявляет — const FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(DeviceID);
1197 Возвращает FindLocalPlayerFromPlatformUserId(UserId)
```

<a id="sym-1327928"></a>

## UGameInstance::FindLocalPlayerFromUniqueNetId

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1200 · function

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

AST · строки 1200–1203

```
1202 Возвращает FindLocalPlayerFromUniqueNetId(FUniqueNetIdRepl(UniqueNetId.AsShared()))
```

<a id="sym-1327929"></a>

## UGameInstance::FindLocalPlayerFromUniqueNetId

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1205 · function

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromUniqueNetId(FUniqueNetIdPtr UniqueNetId) const
```

AST · строки 1205–1213

```
1207 Если (!UniqueNetId.IsValid())
1209   Возвращает nullptr
1212 Возвращает FindLocalPlayerFromUniqueNetId(*UniqueNetId)
```

<a id="sym-1327930"></a>

## UGameInstance::FindLocalPlayerFromUniqueNetId

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1215 · function

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromUniqueNetId(const FUniqueNetIdRepl & UniqueNetId) const
```

AST · строки 1215–1235

```
1217 Перебор — for (ULocalPlayer* Player : LocalPlayers)
1219   Если (Player == nullptr)
1221     Переходит к следующей итерации — continue;
1224   Объявляет — FUniqueNetIdRepl OtherUniqueNetId = Player->GetPreferredUniqueNetId();
1225   Если (OtherUniqueNetId.IsValid() && *OtherUniqueNetId == UniqueNetId)
1229     Возвращает Player
1234 Возвращает nullptr
```

<a id="sym-1327931"></a>

## UGameInstance::GetFirstGamePlayer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1237 · function

```
ULocalPlayer * UGameInstance::GetFirstGamePlayer() const
```

AST · строки 1237–1240

```
1239 Возвращает (LocalPlayers.Num() > 0) ? LocalPlayers[0] : nullptr
```

<a id="sym-1327932"></a>

## UGameInstance::CleanupGameViewport

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1242 · function

```
void UGameInstance::CleanupGameViewport()
```

AST · строки 1242–1254

```
1245 Цикл — for(int32 idx = LocalPlayers.Num()-1; idx >= 0; --idx)
1247   Объявляет — ULocalPlayer *Player = LocalPlayers[idx];
1249   Если (Player && Player->ViewportClient && !Player->ViewportClient->Viewport)
1251     Вызывает RemoveLocalPlayer( Player )
```

<a id="sym-1327933"></a>

## UGameInstance::GetLocalPlayerIterator

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1256 · function

```
TArray<class ULocalPlayer * >::TConstIterator UGameInstance::GetLocalPlayerIterator() const
```

AST · строки 1256–1259

```
1258 Возвращает ToRawPtrTArrayUnsafe(LocalPlayers).CreateConstIterator()
```

<a id="sym-1327934"></a>

## UGameInstance::GetLocalPlayers

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1261 · function

```
const TArray<class ULocalPlayer * > & UGameInstance::GetLocalPlayers() const
```

Границы Ctags · строки 1261–1264

```
1263 Возвращает LocalPlayers
```

<a id="sym-1327935"></a>

## UGameInstance::StartRecordingReplay

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1266 · function

```
void UGameInstance::StartRecordingReplay(const FString & Name,const FString & FriendlyName,const TArray<FString> & AdditionalOptions,TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

AST · строки 1266–1272

```
1268 Если (UReplaySubsystem* ReplaySubsystem = GetSubsystem<UReplaySubsystem>())
1270   Вызывает ReplaySubsystem->RecordReplay(Name, FriendlyName, AdditionalOptions, AnalyticsProvider)
```

<a id="sym-1327936"></a>

## UGameInstance::StopRecordingReplay

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1274 · function

```
void UGameInstance::StopRecordingReplay()
```

AST · строки 1274–1280

```
1276 Если (UReplaySubsystem* ReplaySubsystem = GetSubsystem<UReplaySubsystem>())
1278   Возвращает ReplaySubsystem->StopReplay()
```

<a id="sym-1327937"></a>

## UGameInstance::PlayReplay

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1282 · function

```
bool UGameInstance::PlayReplay(const FString & Name,UWorld * WorldOverride,const TArray<FString> & AdditionalOptions)
```

AST · строки 1282–1290

```
1284 Если (UReplaySubsystem* ReplaySubsystem = GetSubsystem<UReplaySubsystem>())
1286   Возвращает ReplaySubsystem->PlayReplay(Name, WorldOverride, AdditionalOptions)
1289 Возвращает false
```

<a id="sym-1327938"></a>

## UGameInstance::IsReplayDeferred

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1292 · function

```
bool UGameInstance::IsReplayDeferred(const FString & ReplayName) const
```

AST · строки 1292–1300

```
1294 Если (UReplaySubsystem* ReplaySubsystem = GetSubsystem<UReplaySubsystem>())
1296   Возвращает ReplaySubsystem->IsReplayDeferred(ReplayName)
1299 Возвращает false
```

<a id="sym-1327939"></a>

## FGameInstanceReplayPlaylistHelper::StartReplay

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1308 · function

```
const bool FGameInstanceReplayPlaylistHelper::StartReplay(const FReplayPlaylistParams & PlaylistParams,UGameInstance * GameInstance)
```

AST · строки 1308–1313

```
1312 Возвращает TSharedRef<FReplayPlaylistTracker>(new FReplayPlaylistTracker(PlaylistParams, GameInstance))->Start()
```

<a id="sym-1327940"></a>

## UGameInstance::PlayReplayPlaylist

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1316 · function

```
bool UGameInstance::PlayReplayPlaylist(const FReplayPlaylistParams & PlaylistParams)
```

AST · строки 1316–1321

```
1318 Вызывает LLM_SCOPE(ELLMTag::Replays)
1320 Возвращает FGameInstanceReplayPlaylistHelper::StartReplay(PlaylistParams, this)
```

<a id="sym-1327941"></a>

## UGameInstance::AddUserToReplay

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1323 · function

```
void UGameInstance::AddUserToReplay(const FString & UserString)
```

AST · строки 1323–1329

```
1325 Если (UReplaySubsystem* ReplaySubsystem = GetSubsystem<UReplaySubsystem>())
1327   Вызывает ReplaySubsystem->AddUserToReplay(UserString)
```

<a id="sym-1327942"></a>

## UGameInstance::SetPersistentTravelURL

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1331 · function

```
void UGameInstance::SetPersistentTravelURL(FURL InURL)
```

AST · строки 1331–1340

```
1333 Вызывает check(WorldContext)
1334 Записывает в WorldContext->LastURL значение InURL
1336 Ветка препроцессора — #if WITH_EDITOR
1338   Записывает в WorldContext->LastURL.Map значение UWorld::StripPIEPrefixFromPackageName(WorldContext->LastURL.Map, WorldContext->PIEPrefix)
```

<a id="sym-1327943"></a>

## UGameInstance::EnableListenServer

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1342 · function

```
bool UGameInstance::EnableListenServer(bool bEnable,int32 PortOverride)
```

AST · строки 1342–1400

```
1344 Объявляет — UWorld* World = GetWorld();
1346 Если (!World || !World->IsGameWorld())
1348   Возвращает false
1351 Объявляет — ENetMode ExistingMode = World->GetNetMode();
1353 Если (ExistingMode == NM_Client)
1356   Возвращает false
1359 Объявляет — int32 DefaultListenPort = FURL::UrlConfig.DefaultPort;
1360 Если (bEnable)
1363   Если (PortOverride != 0)
1365     Записывает в WorldContext->LastURL.Port значение PortOverride
1367   Вызывает WorldContext->LastURL.AddOption(TEXT("Listen"))
1369   Если (!World->GetNetDriver())
1372     Объявляет — FURL ListenURL = WorldContext->LastURL;
1373     Возвращает World->Listen(ListenURL)
1375   Иначе
1378     Возвращает true
1381 Иначе
1383   Если (ExistingMode == NM_DedicatedServer)
1385     Вызывает UE_LOGF(LogGameSession, Warning, "EnableListenServer: Dedicated servers always listen for connections")
1386     Возвращает false
1389   Вызывает WorldContext->LastURL.RemoveOption(TEXT("Listen"))
1390   Записывает в WorldContext->LastURL.Port значение FURL::UrlConfig.DefaultPort
1392   Если (ExistingMode == NM_ListenServer)
1395     Вызывает UE_LOGF(LogGameSession, Warning, "EnableListenServer: Disabling a listen server with active connections does not disconnect existing players by default")
1398   Возвращает true
```

<a id="sym-1327944"></a>

## UGameInstance::ReceivedNetworkEncryptionToken

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1402 · function

```
void UGameInstance::ReceivedNetworkEncryptionToken(const FString & EncryptionToken,const FOnEncryptionKeyResponse & Delegate)
```

AST · строки 1402–1406

```
1404 Объявляет — FEncryptionKeyResponse Response(EEncryptionResponse::Failure, TEXT("ReceivedNetworkEncryptionToken not implemented"));
1405 Вызывает Delegate.ExecuteIfBound(Response)
```

<a id="sym-1327945"></a>

## UGameInstance::ReceivedNetworkEncryptionAck

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1408 · function

```
void UGameInstance::ReceivedNetworkEncryptionAck(const FOnEncryptionKeyResponse & Delegate)
```

AST · строки 1408–1412

```
1410 Объявляет — FEncryptionKeyResponse Response(EEncryptionResponse::Failure, TEXT("ReceivedNetworkEncryptionAck not implemented"));
1411 Вызывает Delegate.ExecuteIfBound(Response)
```

<a id="sym-1327946"></a>

## UGameInstance::ReceivedNetworkEncryptionFailure

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1414 · function

```
EEncryptionFailureAction UGameInstance::ReceivedNetworkEncryptionFailure(UNetConnection * Connection)
```

AST · строки 1414–1417

```
1416 Возвращает EEncryptionFailureAction::Default
```

<a id="sym-1327947"></a>

## UGameInstance::GetOnlineSessionClass

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1419 · function

```
TSubclassOf<UOnlineSession> UGameInstance::GetOnlineSessionClass()
```

Возвращает результат UOnlineSession::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1419–1422

```
1421 Возвращает UOnlineSession::StaticClass()
```

<a id="sym-1327948"></a>

## UGameInstance::IsDedicatedServerInstance

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1424 · function

```
bool UGameInstance::IsDedicatedServerInstance() const
```

AST · строки 1424–1434

```
1426 Если (IsRunningDedicatedServer())
1428   Возвращает true
1430 Иначе
1432   Возвращает WorldContext ? WorldContext->RunAsDedicated : false
```

<a id="sym-1327949"></a>

## UGameInstance::GetOnlinePlatformName

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1436 · function

```
FName UGameInstance::GetOnlinePlatformName() const
```

AST · строки 1436–1439

```
1438 Возвращает UOnlineEngineInterface::Get()->GetDefaultOnlineSubsystemName()
```

<a id="sym-1327950"></a>

## UGameInstance::ClientTravelToSession

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1441 · function

```
bool UGameInstance::ClientTravelToSession(int32 ControllerId,FName InSessionName)
```

AST · строки 1441–1466

```
1443 Объявляет — UWorld* World = GetWorld();
1445 Объявляет — FString URL;
1446 Если (UOnlineEngineInterface::Get()->GetResolvedConnectString(World, InSessionName, URL))
1448   Объявляет — ULocalPlayer* LP = GEngine->GetLocalPlayerFromControllerId(World, ControllerId);
1449   Объявляет — APlayerController* PC = LP ? ToRawPtr(LP->PlayerController) : nullptr;
1450   Если (PC)
1452     Вызывает PC->ClientTravel(URL, TRAVEL_Absolute)
1453     Возвращает true
1455   Иначе
1457     Вызывает UE_LOGF(LogGameSession, Warning, "Failed to find local player for controller id %d", ControllerId)
1460 Иначе
1462   Вызывает UE_LOGF(LogGameSession, Warning, "Failed to resolve session connect string for %ls", *InSessionName.ToString())
1465 Возвращает false
```

<a id="sym-1327951"></a>

## UGameInstance::NotifyPreClientTravel

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1468 · function

```
void UGameInstance::NotifyPreClientTravel(const FString & PendingURL,ETravelType TravelType,bool bIsSeamlessTravel)
```

AST · строки 1468–1471

```
1470 Вызывает OnNotifyPreClientTravel().Broadcast(PendingURL, TravelType, bIsSeamlessTravel)
```

<a id="sym-1327952"></a>

## UGameInstance::GetDesiredReplicationSystem

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1473 · function

```
EReplicationSystem UGameInstance::GetDesiredReplicationSystem(FName InNetDriverDefinition) const
```

AST · строки 1473–1490

```
1475 Объявляет — EReplicationSystem DesiredRepSystem = EReplicationSystem::Default;
1477 Если (InNetDriverDefinition == NAME_GameNetDriver)
1479   Если (UWorld* World = GetWorld())
1482     Если (AGameModeBase* ServerGameMode = World->GetAuthGameMode())
1484       Возвращает ServerGameMode->GetGameNetDriverReplicationSystem()
1489 Возвращает DesiredRepSystem
```

<a id="sym-1327953"></a>

## UGameInstance::ReturnToMainMenu

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1492 · function

```
void UGameInstance::ReturnToMainMenu()
```

AST · строки 1492–1507

```
1494 Объявляет — UWorld* const World = GetWorld();
1496 Если (ensureMsgf(World != nullptr, TEXT("UGameInstance::ReturnToMainMenu requires a valid world.")))
1498   Если (UOnlineSession* const LocalOnlineSession = GetOnlineSession())
1500     Вызывает LocalOnlineSession->HandleDisconnect(World, World->GetNetDriver())
1502   Иначе
1504     Вызывает GetEngine()->HandleDisconnect(World, World->GetNetDriver())
```

<a id="sym-1327954"></a>

## UGameInstance::PreloadContentForURL

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1509 · function

```
void UGameInstance::PreloadContentForURL(FURL InURL)
```

AST · строки 1509–1512

```
1510 Пустое тело функции.
```

<a id="sym-1327955"></a>

## UGameInstance::CreateGameModeForURL

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1514 · function

```
AGameModeBase * UGameInstance::CreateGameModeForURL(FURL InURL,UWorld * InWorld)
```

AST · строки 1514–1619

```
1517 Объявляет — FString Options;
1518 Объявляет — FString GameParam;
1519 Цикл — for (int32 i = 0; i < InURL.Op.Num(); i++)
1521   Обновляет Options операцией += с TEXT("?")
1522   Обновляет Options операцией += с InURL.Op[i]
1523   Вызывает FParse::Value(*InURL.Op[i], TEXT("GAME="), GameParam)
1526 Объявляет — UWorld* World = InWorld ? InWorld : GetWorld();
1527 Объявляет — AWorldSettings* Settings = World->GetWorldSettings();
1528 Объявляет — UGameEngine* const GameEngine = Cast<UGameEngine>(GEngine);
1531 Объявляет — TSubclassOf<AGameModeBase> GameClass = Settings->DefaultGameMode;
1534 Если (!GameParam.IsEmpty())
1536   Объявляет — FString const GameClassName = UGameMapsSettings::GetGameModeForName(GameParam);
1539   Если (GameEngine)
1541     Вызывает GameEngine->LoadPackagesFully(World, FULLYLOAD_Game_PreLoadClass, *GameClassName)
1545   Объявляет — TSubclassOf<AGameModeBase> GameModeParamClass = LoadClass<AGameModeBase>(nullptr, *GameClassName);
1546   Если (GameModeParamClass)
1548     Записывает в GameClass значение GameModeParamClass
1550   Иначе
1552     Вызывает UE_LOGF(LogLoad, Warning, "Failed to load game mode '%ls' specified by URL options.", *GameClassName)
1557 Если (!GameClass)
1559   Объявляет — FString MapName = InURL.Map;
1560   Объявляет — FString MapNameNoPath = FPaths::GetBaseFilename(MapName);
1561   Если (MapNameNoPath.StartsWith(PLAYWORLD_PACKAGE_PREFIX))
1563     Объявляет — const int32 PrefixLen = UWorld::BuildPIEPackagePrefix(WorldContext->PIEInstance).Len();
1564     Вызывает MapNameNoPath.MidInline(PrefixLen, MAX_int32, EAllowShrinking::No)
1567   Объявляет — FString const GameClassName = UGameMapsSettings::GetGameModeForMapName(FString(MapNameNoPath));
1569   Если (!GameClassName.IsEmpty())
1571     Если (GameEngine)
1573       Вызывает GameEngine->LoadPackagesFully(World, FULLYLOAD_Game_PreLoadClass, *GameClassName)
1576     Объявляет — TSubclassOf<AGameModeBase> GameModeParamClass = LoadClass<AGameModeBase>(nullptr, *GameClassName);
1577     Если (GameModeParamClass)
1579       Записывает в GameClass значение GameModeParamClass
1581     Иначе
1583       Вызывает UE_LOGF(LogLoad, Warning, "Failed to load game mode '%ls' specified by prefixed map name %ls.", *GameClassName, *MapNameNoPath)
1589 Если (!GameClass)
1591   Записывает в GameClass значение LoadClass<AGameModeBase>(nullptr, *UGameMapsSettings::GetGlobalDefaultGameMode())
1594 Если (!GameClass)
1597   Записывает в GameClass значение AGameModeBase::StaticClass()
1599 Иначе
1602   Записывает в GameClass значение OverrideGameModeClass(GameClass, FPaths::GetBaseFilename(InURL.Map), Options, *InURL.Portal)
1606 Если (GameEngine)
1608   Вызывает GameEngine->LoadPackagesFully(World, FULLYLOAD_Game_PostLoadClass, GameClass->GetPathName())
1609   Вызывает GameEngine->LoadPackagesFully(World, FULLYLOAD_Game_PostLoadClass, TEXT("LoadForAllGameModes"))
1613 Вызывает UE_LOGF(LogLoad, Log, "Game class is '%ls'", *GameClass->GetName())
1614 Объявляет — FActorSpawnParameters SpawnInfo;
1615 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1616 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
1618 Возвращает World->SpawnActor<AGameModeBase>(GameClass, SpawnInfo)
```

<a id="sym-1327956"></a>

## UGameInstance::OverrideGameModeClass

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1621 · function

```
TSubclassOf<AGameModeBase> UGameInstance::OverrideGameModeClass(TSubclassOf<AGameModeBase> GameModeClass,const FString & MapName,const FString & Options,const FString & Portal) const
```

AST · строки 1621–1624

```
1623 Возвращает GameModeClass
```

<a id="sym-1327957"></a>

## UGameInstance::RegisterReferencedObject

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1626 · function

```
void UGameInstance::RegisterReferencedObject(UObject * ObjectToReference)
```

Передаёт управление ReferencedObjects.AddUnique с аргументами ObjectToReference. Сам вызов записан как отдельная инструкция.

AST · строки 1626–1629

```
1628 Вызывает ReferencedObjects.AddUnique(ObjectToReference)
```

<a id="sym-1327958"></a>

## UGameInstance::UnregisterReferencedObject

Source/Runtime/Engine/Private/GameInstance.cpp, строка 1631 · function

```
void UGameInstance::UnregisterReferencedObject(UObject * ObjectToReference)
```

Передаёт управление ReferencedObjects.RemoveSingleSwap с аргументами ObjectToReference. Сам вызов записан как отдельная инструкция.

AST · строки 1631–1634

```
1633 Вызывает ReferencedObjects.RemoveSingleSwap(ObjectToReference)
```

<a id="sym-1327959"></a>

## AGameMode::AGameMode

Source/Runtime/Engine/Private/GameMode.cpp, строка 34 · function

```
AGameMode::AGameMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–48

```
35 Инициализирует — : Super(ObjectInitializer)
37 Записывает в bDelayedStart значение false
40 Записывает в PrimaryActorTick.bCanEverTick значение true
41 Записывает в PrimaryActorTick.TickGroup значение TG_PrePhysics
42 Записывает в MatchState значение MatchState::EnteringMap
43 Записывает в EngineMessageClass значение UEngineMessage::StaticClass()
44 Записывает в GameStateClass значение AGameState::StaticClass()
45 Записывает в MinRespawnDelay значение 1.0f
46 Записывает в InactivePlayerStateLifeSpan значение 300.f
47 Записывает в MaxInactivePlayers значение 16
```

<a id="sym-1327960"></a>

## AGameMode::GetNetworkNumber

Source/Runtime/Engine/Private/GameMode.cpp, строка 50 · function

```
FString AGameMode::GetNetworkNumber()
```

AST · строки 50–54

```
52 Объявляет — UNetDriver* NetDriver = GetWorld()->GetNetDriver();
53 Возвращает NetDriver ? NetDriver->LowLevelGetNetworkNumber() : FString()
```

<a id="sym-1327961"></a>

## AGameMode::InitGame

Source/Runtime/Engine/Private/GameMode.cpp, строка 56 · function

```
void AGameMode::InitGame(const FString & MapName,const FString & Options,FString & ErrorMessage)
```

AST · строки 56–76

```
58 Вызывает Super::InitGame(MapName, Options, ErrorMessage)
59 Вызывает SetMatchState(MatchState::EnteringMap)
61 Если (GameStateClass == nullptr)
63   Вызывает UE_LOGF(LogGameMode, Error, "GameStateClass is not set, falling back to AGameState.")
64   Записывает в GameStateClass значение AGameState::StaticClass()
66 Иначе
66   Если (!GameStateClass->IsChildOf<AGameState>())
68     Вызывает UE_LOGF(LogGameMode, Error, "Mixing AGameStateBase with AGameMode is not compatible. Change AGameStateBase subclass (%ls) to derive from AGameState, or make both derive from Base", *GameStateClass->GetName())
72 Вызывает FGameDelegates::Get().GetPendingConnectionLostDelegate().AddUObject(this, &AGameMode::NotifyPendingConnectionLost)
73 Вызывает FGameDelegates::Get().GetPreCommitMapChangeDelegate().AddUObject(this, &AGameMode::PreCommitMapChange)
74 Вызывает FGameDelegates::Get().GetPostCommitMapChangeDelegate().AddUObject(this, &AGameMode::PostCommitMapChange)
75 Вызывает FGameDelegates::Get().GetHandleDisconnectDelegate().AddUObject(this, &AGameMode::HandleDisconnect)
```

<a id="sym-1327962"></a>

## AGameMode::RestartGame

Source/Runtime/Engine/Private/GameMode.cpp, строка 78 · function

```
void AGameMode::RestartGame()
```

AST · строки 78–89

```
80 Если ( GameSession->CanRestartGame() )
82   Если (GetMatchState() == MatchState::LeavingMap)
84     Завершает вызов без значения
87   Вызывает GetWorld()->ServerTravel("?Restart",GetTravelType())
```

<a id="sym-1327963"></a>

## AGameMode::PostLogin

Source/Runtime/Engine/Private/GameMode.cpp, строка 91 · function

```
void AGameMode::PostLogin(APlayerController * NewPlayer)
```

AST · строки 91–118

```
93 Объявляет — UWorld* World = GetWorld();
96 Если (MustSpectate(NewPlayer))
98   Операция — NumSpectators++
100 Иначе
100   Если (World->IsInSeamlessTravel() || NewPlayer->HasClientLoadedCurrentWorld())
102     Операция — NumPlayers++
104   Иначе
106     Операция — NumTravellingPlayers++
110 Объявляет — FString Address = NewPlayer->GetPlayerNetworkAddress();
111 Объявляет — int32 pos = Address.Find(TEXT(":"), ESearchCase::CaseSensitive);
112 Записывает в NewPlayer->PlayerState->SavedNetworkAddress значение (pos > 0) ? Address.Left(pos) : Address
115 Вызывает FindInactivePlayer(NewPlayer)
117 Вызывает Super::PostLogin(NewPlayer)
```

<a id="sym-1327964"></a>

## AGameMode::Logout

Source/Runtime/Engine/Private/GameMode.cpp, строка 120 · function

```
void AGameMode::Logout(AController * Exiting)
```

AST · строки 120–130

```
122 Объявляет — APlayerController* PC = Cast<APlayerController>(Exiting);
123 Если ( PC != nullptr )
125   Вызывает RemovePlayerControllerFromPlayerCount(PC)
126   Вызывает AddInactivePlayer(PC->PlayerState, PC)
129 Вызывает Super::Logout(Exiting)
```

<a id="sym-1327965"></a>

## AGameMode::StartPlay

Source/Runtime/Engine/Private/GameMode.cpp, строка 132 · function

```
void AGameMode::StartPlay()
```

AST · строки 132–146

```
136 Если (MatchState == MatchState::EnteringMap)
138   Вызывает SetMatchState(MatchState::WaitingToStart)
142 Если (MatchState == MatchState::WaitingToStart && ReadyToStartMatch())
144   Вызывает StartMatch()
```

<a id="sym-1327966"></a>

## AGameMode::HandleMatchIsWaitingToStart

Source/Runtime/Engine/Private/GameMode.cpp, строка 148 · function

```
void AGameMode::HandleMatchIsWaitingToStart()
```

AST · строки 148–161

```
150 Если (GameSession != nullptr)
152   Вызывает GameSession->HandleMatchIsWaitingToStart()
157 Если (!ReadyToStartMatch())
159   Вызывает GetWorldSettings()->NotifyBeginPlay()
```

<a id="sym-1327967"></a>

## AGameMode::ReadyToStartMatch_Implementation

Source/Runtime/Engine/Private/GameMode.cpp, строка 165 · function

```
bool AGameMode::ReadyToStartMatch_Implementation()
```

AST · строки 165–182

```
168 Если (bDelayedStart)
170   Возвращает false
174 Если (GetMatchState() == MatchState::WaitingToStart)
176   Если (NumPlayers + NumBots > 0)
178     Возвращает true
181 Возвращает false
```

<a id="sym-1327968"></a>

## AGameMode::StartMatch

Source/Runtime/Engine/Private/GameMode.cpp, строка 186 · function

```
void AGameMode::StartMatch()
```

AST · строки 186–201

```
188 Если (HasMatchStarted())
191   Завершает вызов без значения
195 Если (GameSession->HandleStartMatchRequest())
197   Завершает вызов без значения
200 Вызывает SetMatchState(MatchState::InProgress)
```

<a id="sym-1327969"></a>

## AGameMode::HandleMatchHasStarted

Source/Runtime/Engine/Private/GameMode.cpp, строка 203 · function

```
void AGameMode::HandleMatchHasStarted()
```

AST · строки 203–245

```
205 Вызывает GameSession->HandleMatchHasStarted()
208 Цикл — for( FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator )
210   Объявляет — APlayerController* PlayerController = Iterator->Get();
211   Если (PlayerController && (PlayerController->GetPawn() == nullptr) && PlayerCanRestart(PlayerController))
213     Вызывает RestartPlayer(PlayerController)
218 Вызывает GEngine->BlockTillLevelStreamingCompleted(GetWorld())
221 Вызывает GetWorldSettings()->NotifyBeginPlay()
224 Вызывает GetWorldSettings()->NotifyMatchStarted()
227 Объявляет — const FString BugLocString = UGameplayStatics::ParseOption(OptionsString, TEXT("BugLoc"));
228 Объявляет — const FString BugRotString = UGameplayStatics::ParseOption(OptionsString, TEXT("BugRot"));
229 Если ( !BugLocString.IsEmpty() || !BugRotString.IsEmpty() )
231   Цикл — for( FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator )
233     Объявляет — APlayerController* PlayerController = Iterator->Get();
234     Если (PlayerController && PlayerController->CheatManager != nullptr)
236       Вызывает PlayerController->CheatManager->BugItGoString( BugLocString, BugRotString )
241 Если (IsHandlingReplays() && GetGameInstance() != nullptr)
243   Вызывает GetGameInstance()->StartRecordingReplay(GetWorld()->GetMapName(), GetWorld()->GetMapName())
```

<a id="sym-1327970"></a>

## AGameMode::ReadyToEndMatch_Implementation

Source/Runtime/Engine/Private/GameMode.cpp, строка 249 · function

```
bool AGameMode::ReadyToEndMatch_Implementation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 249–253

```
252 Возвращает false
```

<a id="sym-1327971"></a>

## AGameMode::EndMatch

Source/Runtime/Engine/Private/GameMode.cpp, строка 257 · function

```
void AGameMode::EndMatch()
```

AST · строки 257–265

```
259 Если (!IsMatchInProgress())
261   Завершает вызов без значения
264 Вызывает SetMatchState(MatchState::WaitingPostMatch)
```

<a id="sym-1327972"></a>

## AGameMode::HandleMatchHasEnded

Source/Runtime/Engine/Private/GameMode.cpp, строка 267 · function

```
void AGameMode::HandleMatchHasEnded()
```

AST · строки 267–275

```
269 Вызывает GameSession->HandleMatchHasEnded()
271 Если (IsHandlingReplays() && GetGameInstance() != nullptr)
273   Вызывает GetGameInstance()->StopRecordingReplay()
```

<a id="sym-1327973"></a>

## AGameMode::StartToLeaveMap

Source/Runtime/Engine/Private/GameMode.cpp, строка 277 · function

```
void AGameMode::StartToLeaveMap()
```

Передаёт управление SetMatchState с аргументами MatchState::LeavingMap. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает SetMatchState(MatchState::LeavingMap)
```

<a id="sym-1327974"></a>

## AGameMode::HandleLeavingMap

Source/Runtime/Engine/Private/GameMode.cpp, строка 282 · function

```
void AGameMode::HandleLeavingMap()
```

AST · строки 282–285

```
283 Пустое тело функции.
```

<a id="sym-1327975"></a>

## AGameMode::AbortMatch

Source/Runtime/Engine/Private/GameMode.cpp, строка 287 · function

```
void AGameMode::AbortMatch()
```

Передаёт управление SetMatchState с аргументами MatchState::Aborted. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает SetMatchState(MatchState::Aborted)
```

<a id="sym-1327976"></a>

## AGameMode::HandleMatchAborted

Source/Runtime/Engine/Private/GameMode.cpp, строка 292 · function

```
void AGameMode::HandleMatchAborted()
```

AST · строки 292–295

```
293 Пустое тело функции.
```

<a id="sym-1327977"></a>

## AGameMode::HasMatchStarted

Source/Runtime/Engine/Private/GameMode.cpp, строка 297 · function

```
bool AGameMode::HasMatchStarted() const
```

AST · строки 297–305

```
299 Если (GetMatchState() == MatchState::EnteringMap || GetMatchState() == MatchState::WaitingToStart)
301   Возвращает false
304 Возвращает true
```

<a id="sym-1327978"></a>

## AGameMode::IsMatchInProgress

Source/Runtime/Engine/Private/GameMode.cpp, строка 307 · function

```
bool AGameMode::IsMatchInProgress() const
```

AST · строки 307–315

```
309 Если (GetMatchState() == MatchState::InProgress)
311   Возвращает true
314 Возвращает false
```

<a id="sym-1327979"></a>

## AGameMode::HasMatchEnded

Source/Runtime/Engine/Private/GameMode.cpp, строка 317 · function

```
bool AGameMode::HasMatchEnded() const
```

AST · строки 317–325

```
319 Если (GetMatchState() == MatchState::WaitingPostMatch || GetMatchState() == MatchState::LeavingMap)
321   Возвращает true
324 Возвращает false
```

<a id="sym-1327980"></a>

## AGameMode::SetMatchState

Source/Runtime/Engine/Private/GameMode.cpp, строка 327 · function

```
void AGameMode::SetMatchState(FName NewState)
```

AST · строки 327–348

```
329 Если (MatchState == NewState)
331   Завершает вызов без значения
334 Вызывает UE_LOGF(LogGameMode, Display, "Match State Changed from %ls to %ls", *MatchState.ToString(), *NewState.ToString())
335 Объявляет — FMoviePlayerProxyBlock MoviePlayerProxyBlock;
337 Записывает в MatchState значение NewState
339 Вызывает OnMatchStateSet()
341 Объявляет — AGameState* FullGameState = GetGameState<AGameState>();
342 Если (FullGameState)
344   Вызывает FullGameState->SetMatchState(NewState)
347 Вызывает K2_OnSetMatchState(NewState)
```

<a id="sym-1327981"></a>

## AGameMode::OnMatchStateSet

Source/Runtime/Engine/Private/GameMode.cpp, строка 350 · function

```
void AGameMode::OnMatchStateSet()
```

AST · строки 350–374

```
352 Вызывает FGameModeEvents::OnGameModeMatchStateSetEvent().Broadcast(MatchState)
354 Если (MatchState == MatchState::WaitingToStart)
356   Вызывает HandleMatchIsWaitingToStart()
358 Иначе
358   Если (MatchState == MatchState::InProgress)
360     Вызывает HandleMatchHasStarted()
362   Иначе
362     Если (MatchState == MatchState::WaitingPostMatch)
364       Вызывает HandleMatchHasEnded()
366     Иначе
366       Если (MatchState == MatchState::LeavingMap)
368         Вызывает HandleLeavingMap()
370       Иначе
370         Если (MatchState == MatchState::Aborted)
372           Вызывает HandleMatchAborted()
```

<a id="sym-1327982"></a>

## AGameMode::Tick

Source/Runtime/Engine/Private/GameMode.cpp, строка 376 · function

```
void AGameMode::Tick(float DeltaSeconds)
```

AST · строки 376–398

```
378 Вызывает Super::Tick(DeltaSeconds)
380 Если (GetMatchState() == MatchState::WaitingToStart)
383   Если (ReadyToStartMatch())
385     Вызывает UE_LOGF(LogGameMode, Log, "GameMode returned ReadyToStartMatch")
386     Вызывает StartMatch()
389 Если (GetMatchState() == MatchState::InProgress)
392   Если (ReadyToEndMatch())
394     Вызывает UE_LOGF(LogGameMode, Log, "GameMode returned ReadyToEndMatch")
395     Вызывает EndMatch()
```

<a id="sym-1327983"></a>

## AGameMode::HandleSeamlessTravelPlayer

Source/Runtime/Engine/Private/GameMode.cpp, строка 400 · function

```
void AGameMode::HandleSeamlessTravelPlayer(AController * & C)
```

AST · строки 400–459

```
402 Вызывает UE_LOGF(LogGameMode, Log, ">> GameMode::HandleSeamlessTravelPlayer: %ls ", *C->GetName())
404 Объявляет — APlayerController* PC = Cast<APlayerController>(C);
406 Объявляет — UClass* PCClassToSpawn = GetPlayerControllerClassToSpawnForSeamlessTravel(PC);
408 Если (PC && PC->GetClass() != PCClassToSpawn)
410   Если (PC->Player != nullptr)
413     Объявляет — APlayerController* const NewPC = SpawnPlayerControllerCommon(PC->IsLocalPlayerController() ? ROLE_SimulatedProxy : ROLE_AutonomousProxy, PC->GetFocalLocation(), PC->GetControlRotation(), PCClassToSpawn);
414     Если (NewPC == nullptr)
416       Вызывает UE_LOGF(LogGameMode, Warning, "Failed to spawn new PlayerController for %ls (old class %ls)", *PC->GetHumanReadableName(), *PC->GetClass()->GetName())
417       Вызывает PC->Destroy()
418       Завершает вызов без значения
420     Иначе
422       Вызывает PC->SeamlessTravelTo(NewPC)
423       Вызывает NewPC->SeamlessTravelFrom(PC)
424       Вызывает SwapPlayerControllers(PC, NewPC)
425       Записывает в PC значение NewPC
426       Записывает в C значение NewPC
429   Иначе
431     Вызывает PC->Destroy()
434 Иначе
437   Вызывает C->PlayerState->Reset()
439   Объявляет — APlayerState* OldPlayerState = C->PlayerState;
440   Вызывает C->InitPlayerState()
441   Вызывает OldPlayerState->SeamlessTravelTo(C->PlayerState)
444   Вызывает OldPlayerState->Destroy()
447 Вызывает InitSeamlessTravelPlayer(C)
450 Вызывает GenericPlayerInitialization(C)
452 Если (PC)
455   Вызывает HandleStartingNewPlayer(PC)
458 Вызывает UE_LOGF(LogGameMode, Log, "<< GameMode::HandleSeamlessTravelPlayer: %ls", *C->GetName())
```

<a id="sym-1327984"></a>

## AGameMode::InitSeamlessTravelPlayer

Source/Runtime/Engine/Private/GameMode.cpp, строка 461 · function

```
void AGameMode::InitSeamlessTravelPlayer(AController * NewController)
```

AST · строки 461–481

```
463 Вызывает Super::InitSeamlessTravelPlayer(NewController)
465 Объявляет — APlayerController* NewPC = Cast<APlayerController>(NewController);
467 Если (NewPC != nullptr)
469   Вызывает SetSeamlessTravelViewTarget(NewPC)
471   Если (!MustSpectate(NewPC))
473     Операция — NumPlayers++
474     Операция — NumTravellingPlayers--
477 Иначе
479   Операция — NumBots++
```

<a id="sym-1327985"></a>

## AGameMode::SetSeamlessTravelViewTarget

Source/Runtime/Engine/Private/GameMode.cpp, строка 483 · function

```
void AGameMode::SetSeamlessTravelViewTarget(APlayerController * PC)
```

Передаёт управление PC->SetViewTarget с аргументами PC. Сам вызов записан как отдельная инструкция.

AST · строки 483–486

```
485 Вызывает PC->SetViewTarget(PC)
```

<a id="sym-1327986"></a>

## AGameMode::PlayerSwitchedToSpectatorOnly

Source/Runtime/Engine/Private/GameMode.cpp, строка 488 · function

```
void AGameMode::PlayerSwitchedToSpectatorOnly(APlayerController * PC)
```

AST · строки 488–492

```
490 Вызывает RemovePlayerControllerFromPlayerCount(PC)
491 Операция — NumSpectators++
```

<a id="sym-1327987"></a>

## AGameMode::RemovePlayerControllerFromPlayerCount

Source/Runtime/Engine/Private/GameMode.cpp, строка 494 · function

```
void AGameMode::RemovePlayerControllerFromPlayerCount(APlayerController * PC)
```

AST · строки 494–514

```
496 Если ( PC )
498   Если ( MustSpectate(PC) )
500     Операция — NumSpectators--
502   Иначе
504     Если ( GetWorld()->IsInSeamlessTravel() || PC->HasClientLoadedCurrentWorld() )
506       Операция — NumPlayers--
508     Иначе
510       Операция — NumTravellingPlayers--
```

<a id="sym-1327988"></a>

## AGameMode::GetNumPlayers

Source/Runtime/Engine/Private/GameMode.cpp, строка 516 · function

```
int32 AGameMode::GetNumPlayers()
```

AST · строки 516–519

```
518 Возвращает NumPlayers + NumTravellingPlayers
```

<a id="sym-1327989"></a>

## AGameMode::GetNumSpectators

Source/Runtime/Engine/Private/GameMode.cpp, строка 521 · function

```
int32 AGameMode::GetNumSpectators()
```

AST · строки 521–524

```
523 Возвращает NumSpectators
```

<a id="sym-1327990"></a>

## AGameMode::HandleStartingNewPlayer_Implementation

Source/Runtime/Engine/Private/GameMode.cpp, строка 526 · function

```
void AGameMode::HandleStartingNewPlayer_Implementation(APlayerController * NewPlayer)
```

AST · строки 526–546

```
529 Если (!bStartPlayersAsSpectators && !MustSpectate(NewPlayer))
532   Если (IsMatchInProgress() && PlayerCanRestart(NewPlayer))
534     Вызывает RestartPlayer(NewPlayer)
537   Иначе
537     Если (GetMatchState() == MatchState::WaitingToStart)
540       Если (ReadyToStartMatch())
542         Вызывает StartMatch()
```

<a id="sym-1327991"></a>

## AGameMode::PlayerCanRestart_Implementation

Source/Runtime/Engine/Private/GameMode.cpp, строка 548 · function

```
bool AGameMode::PlayerCanRestart_Implementation(APlayerController * Player)
```

AST · строки 548–556

```
550 Если (!IsMatchInProgress())
552   Возвращает false
555 Возвращает Super::PlayerCanRestart_Implementation(Player)
```

<a id="sym-1327992"></a>

## AGameMode::GetTravelType

Source/Runtime/Engine/Private/GameMode.cpp, строка 558 · function

```
bool AGameMode::GetTravelType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 558–561

```
560 Возвращает false
```

<a id="sym-1327993"></a>

## AGameMode::Say

Source/Runtime/Engine/Private/GameMode.cpp, строка 563 · function

```
void AGameMode::Say(const FString & Msg)
```

Передаёт управление Broadcast с аргументами nullptr, Msg, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 563–566

```
565 Вызывает Broadcast(nullptr, Msg, NAME_None)
```

<a id="sym-1327994"></a>

## AGameMode::Broadcast

Source/Runtime/Engine/Private/GameMode.cpp, строка 568 · function

```
void AGameMode::Broadcast(AActor * Sender,const FString & Msg,FName Type)
```

AST · строки 568–587

```
570 Объявляет — APlayerState* SenderPlayerState = nullptr;
571 Если ( Cast<APawn>(Sender) != nullptr)
573   Записывает в SenderPlayerState значение Cast<APawn>(Sender)->GetPlayerState()
575 Иначе
575   Если ( Cast<AController>(Sender) != nullptr)
577     Записывает в SenderPlayerState значение Cast<AController>(Sender)->PlayerState
580 Цикл — for( FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator )
582   Если (APlayerController* PC = Iterator->Get())
584     Вызывает PC->ClientTeamMessage(SenderPlayerState, Msg, Type)
```

<a id="sym-1327995"></a>

## AGameMode::BroadcastLocalized

Source/Runtime/Engine/Private/GameMode.cpp, строка 590 · function

```
void AGameMode::BroadcastLocalized(AActor * Sender,TSubclassOf<ULocalMessage> Message,int32 Switch,APlayerState * RelatedPlayerState_1,APlayerState * RelatedPlayerState_2,UObject * OptionalObject)
```

AST · строки 590–599

```
592 Цикл — for( FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator )
594   Если (APlayerController* PC = Iterator->Get())
596     Вызывает PC->ClientReceiveLocalizedMessage(Message, Switch, RelatedPlayerState_1, RelatedPlayerState_2, OptionalObject)
```

<a id="sym-1327996"></a>

## AGameMode::AddInactivePlayer

Source/Runtime/Engine/Private/GameMode.cpp, строка 601 · function

```
void AGameMode::AddInactivePlayer(APlayerState * PlayerState,APlayerController * PC)
```

AST с фрагментами · строки 601–685

```
603 Операция — check(PlayerState) UWorld* LocalWorld = GetWorld()
606 Если (!PlayerState->IsFromPreviousLevel() && !MustSpectate(PC) && !LocalWorld->bIsTearingDown)
608   Объявляет — APlayerState* const NewPlayerState = PlayerState->Duplicate();
609   Если (NewPlayerState)
612     Вызывает GameState->RemovePlayerState(NewPlayerState)
615     Вызывает NewPlayerState->SetReplicates(false)
618     Вызывает NewPlayerState->SetLifeSpan(InactivePlayerStateLifeSpan)
621     Объявляет — const bool bIsConsole = !PLATFORM_DESKTOP;
623     Объявляет — const bool bHasValidUniqueId = NewPlayerState->GetUniqueId().IsValid();
625     Объявляет — const bool bHasValidNetworkAddress = !NewPlayerState->SavedNetworkAddress.IsEmpty();
626     Объявляет — const bool bUseUniqueIdCheck = bIsConsole || bHasValidUniqueId;
629     Цикл — for (int32 Idx = 0; Idx < InactivePlayerArray.Num(); ++Idx)
631       Объявляет — APlayerState* const CurrentPlayerState = InactivePlayerArray[Idx];
632       Если (!IsValid(CurrentPlayerState))
635         Вызывает InactivePlayerArray.RemoveAt(Idx, 1)
636         Операция — Idx--
638       Иначе
640         Объявляет — bool bDestroyPlayerState = false;
641         Если (!bUseUniqueIdCheck)
643           Если (bHasValidNetworkAddress && CurrentPlayerState->SavedNetworkAddress == NewPlayerState->SavedNetworkAddress)
645             Записывает в bDestroyPlayerState значение true
648         Иначе
648           Если (CurrentPlayerState->GetUniqueId() == NewPlayerState->GetUniqueId())
650             Записывает в bDestroyPlayerState значение true
653         Если (bDestroyPlayerState)
656           Вызывает CurrentPlayerState->Destroy()
657           Вызывает InactivePlayerArray.RemoveAt(Idx, 1)
658           Операция — Idx--
663     Вызывает InactivePlayerArray.Add(NewPlayerState)
666     Если ( InactivePlayerArray.Num() > MaxInactivePlayers )
668       Объявляет — int32 const NumToRemove = InactivePlayerArray.Num() - MaxInactivePlayers;
671       Цикл — for (int Idx = 0; Idx < NumToRemove; ++Idx)
673         Объявляет — APlayerState* const PS = InactivePlayerArray[Idx];
674         Если (PS != nullptr)
676           Вызывает PS->Destroy()
681       Вызывает InactivePlayerArray.RemoveAt(0, NumToRemove)
```

<a id="sym-1327997"></a>

## AGameMode::FindInactivePlayer

Source/Runtime/Engine/Private/GameMode.cpp, строка 687 · function

```
bool AGameMode::FindInactivePlayer(APlayerController * PC)
```

AST с фрагментами · строки 687–755

```
689 Вызывает check(PC && PC->PlayerState)
691 Если (InactivePlayerArray.Num() == 0)
693   Возвращает false
697 Если (MustSpectate(PC))
699   Возвращает false
702 Ветка препроцессора — #if PLATFORM_DESKTOP
703   Объявляет — const FString NewName = PC->PlayerState->GetPlayerName();
704   Объявляет — auto EvaluatePlayerState = [PC, &NewName](APlayerState* CurrentPlayerState) #else auto EvaluatePlayerState = [PC](APlayerState* CurrentPlayerState) #endif { // On console, we have to check the unique net id as network address isn't valid #if PLATFORM_DESKTOP // Assume valid unique ids means comparison should be via this method if (PC->PlayerState->GetUniqueId().IsValid()) #endif { return CurrentPlayerState->GetUniqueId() == PC->PlayerState->GetUniqueId(); } #if PLATFORM_DESKTOP const FString& NewNetworkAddress = PC->PlayerState->SavedNetworkAddress; const bool bHasValidNetworkAddress = !PC->PlayerState->SavedNetworkAddress.IsEmpty(); return bHasValidNetworkAddress && (FCString::Stricmp(*CurrentPlayerState->SavedNetworkAddress, *NewNetworkAddress) == 0) && (FCString::Stricmp(*CurrentPlayerState->GetPlayerName(), *NewName) == 0); #endif };
725   Цикл — for (int32 i=0; i < InactivePlayerArray.Num(); i++)
727     Объявляет — APlayerState* CurrentPlayerState = InactivePlayerArray[i];
728     Если ( !IsValid(CurrentPlayerState) )
730       Вызывает InactivePlayerArray.RemoveAt(i,1)
731       Операция — i--
733     Иначе
733       Если (EvaluatePlayerState(CurrentPlayerState))
736         Объявляет — APlayerState* OldPlayerState = PC->PlayerState;
737         Вызывает PC->SetPlayerState(CurrentPlayerState)
738         Вызывает PC->PlayerState->SetOwner(PC)
739         Вызывает PC->PlayerState->SetReplicates(true)
740         Вызывает PC->PlayerState->SetLifeSpan(0.0f)
741         Вызывает OverridePlayerState(PC, OldPlayerState)
742         Вызывает GameState->AddPlayerState(PC->PlayerState)
743         Вызывает InactivePlayerArray.RemoveAt(i, 1)
744         Вызывает OldPlayerState->SetIsInactive(true)
747         Вызывает OldPlayerState->SetUniqueId(FUniqueNetIdRepl())
748         Вызывает OldPlayerState->Destroy()
749         Вызывает PC->PlayerState->OnReactivated()
750         Возвращает true
754   Возвращает false
```

<a id="sym-1327998"></a>

## AGameMode::FindInactivePlayer::__anon272772170102

Source/Runtime/Engine/Private/GameMode.cpp, строка 708 · function

```
AGameMode::FindInactivePlayer::__anon272772170102(APlayerState* CurrentPlayerState)
```

Лямбда AST с фрагментами · строки 708–723

```
704 Захват лямбды — [PC, &NewName]
710 Ветка препроцессора — #if PLATFORM_DESKTOP
712   Если (PC->PlayerState->GetUniqueId().IsValid())
712     Операция — 
715 Возвращает CurrentPlayerState->GetUniqueId() == PC->PlayerState->GetUniqueId()
718 Ветка препроцессора — #if PLATFORM_DESKTOP
719   Объявляет — const FString& NewNetworkAddress = PC->PlayerState->SavedNetworkAddress;
720   Объявляет — const bool bHasValidNetworkAddress = !PC->PlayerState->SavedNetworkAddress.IsEmpty();
721   Возвращает bHasValidNetworkAddress && (FCString::Stricmp(*CurrentPlayerState->SavedNetworkAddress, *NewNetworkAddress) == 0) && (FCString::Stricmp(*CurrentPlayerState->GetPlayerName(), *NewName) == 0)
```

<a id="sym-1327999"></a>

## AGameMode::OverridePlayerState

Source/Runtime/Engine/Private/GameMode.cpp, строка 757 · function

```
void AGameMode::OverridePlayerState(APlayerController * PC,APlayerState * OldPlayerState)
```

Передаёт управление PC->PlayerState->DispatchOverrideWith с аргументами OldPlayerState. Сам вызов записан как отдельная инструкция.

AST · строки 757–760

```
759 Вызывает PC->PlayerState->DispatchOverrideWith(OldPlayerState)
```

<a id="sym-1328000"></a>

## AGameMode::CanServerTravel

Source/Runtime/Engine/Private/GameMode.cpp, строка 763 · function

```
bool AGameMode::CanServerTravel(const FString & URL,bool bAbsolute)
```

AST · строки 763–778

```
765 Если (!Super::CanServerTravel(URL, bAbsolute))
767   Возвращает false
771 Если (GetMatchState() == MatchState::Aborted)
773   Вызывает UE_LOGF(LogGameMode, Log, "Not traveling because of network error")
774   Возвращает false
777 Возвращает true
```


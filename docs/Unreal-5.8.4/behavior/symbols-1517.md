# Записи 1516001–1517000

[По модулям](README.md) · [Предыдущий том](symbols-1516.md) · [Следующий том](symbols-1518.md)

<a id="sym-1516001"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2132 · function

```
FRHICOMMAND_MACRO(FRHICommandEndTransitions)
```

AST с фрагментами · строки 2132–2142

```
2134 Объявляет — TArrayView<const FRHITransition*> Transitions;
2136 Вложенное определение — FRHICommandEndTransitions(TArrayView<const FRHITransition*> InTransitions)
2141 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516002"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2144 · function

```
FRHICOMMAND_MACRO(FRHICommandResourceTransition)
```

AST с фрагментами · строки 2144–2154

```
2146 Объявляет — FRHITransition* Transition;
2148 Вложенное определение — FRHICommandResourceTransition(FRHITransition* InTransition)
2153 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516003"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2156 · function

```
FRHICOMMAND_MACRO(FRHICommandSetTrackedAccess)
```

AST с фрагментами · строки 2156–2166

```
2158 Объявляет — TArrayView<const FRHITrackedAccessInfo> Infos;
2160 Вложенное определение — FRHICommandSetTrackedAccess(TArrayView<const FRHITrackedAccessInfo> InInfos)
2165 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516004"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2168 · function

```
FRHICOMMAND_MACRO(FRHICommandSetAsyncComputeBudget)
```

AST с фрагментами · строки 2168–2177

```
2170 Объявляет — EAsyncComputeBudget Budget;
2172 Вложенное определение — inline FRHICommandSetAsyncComputeBudget(EAsyncComputeBudget InBudget)
2176 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516005"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2179 · function

```
FRHICOMMAND_MACRO(FRHICommandSetComputeBudget)
```

AST с фрагментами · строки 2179–2188

```
2181 Объявляет — ESyncComputeBudget Budget;
2183 Вложенное определение — inline FRHICommandSetComputeBudget(ESyncComputeBudget InBudget)
2187 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1516006"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2190 · function

```
FRHICOMMAND_MACRO(FRHICommandCopyToStagingBuffer)
```

AST с фрагментами · строки 2190–2205

```
2192 Объявляет — FRHIBuffer* SourceBuffer;
2193 Объявляет — FRHIStagingBuffer* DestinationStagingBuffer;
2194 Объявляет — uint32 Offset;
2195 Объявляет — uint32 NumBytes;
2197 Вложенное определение — inline FRHICommandCopyToStagingBuffer(FRHIBuffer* InSourceBuffer, FRHIStagingBuffer* InDestinationStagingBuffer, uint32 InOffset, uint32 InNumBytes)
2204 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516007"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2207 · function

```
FRHICOMMAND_MACRO(FRHICommandWriteGPUFence)
```

AST с фрагментами · строки 2207–2220

```
2209 Объявляет — FRHIGPUFence* Fence;
2211 Вложенное определение — inline FRHICommandWriteGPUFence(FRHIGPUFence* InFence)
2219 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516008"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2222 · function

```
FRHICOMMAND_MACRO(FRHICommandSetStaticUniformBuffers)
```

AST с фрагментами · строки 2222–2231

```
2224 Объявляет — FUniformBufferStaticBindings UniformBuffers;
2226 Вложенное определение — inline FRHICommandSetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
2230 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1516009"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2233 · function

```
FRHICOMMAND_MACRO(FRHICommandSetStaticUniformBuffer)
```

AST с фрагментами · строки 2233–2244

```
2235 Объявляет — FRHIUniformBuffer* Buffer;
2236 Объявляет — FUniformBufferStaticSlot Slot;
2238 Вложенное определение — inline FRHICommandSetStaticUniformBuffer(FUniformBufferStaticSlot InSlot, FRHIUniformBuffer* InBuffer)
2243 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1516010"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2246 · function

```
FRHICOMMAND_MACRO(FRHICommandSetUniformBufferDynamicOffset)
```

AST с фрагментами · строки 2246–2257

```
2248 Объявляет — uint32 Offset;
2249 Объявляет — FUniformBufferStaticSlot Slot;
2251 Вложенное определение — inline FRHICommandSetUniformBufferDynamicOffset(FUniformBufferStaticSlot InSlot, uint32 InOffset)
2256 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516011"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2259 · function

```
FRHICOMMAND_MACRO(FRHICommandBeginRenderQuery)
```

AST с фрагментами · строки 2259–2268

```
2261 Объявляет — FRHIRenderQuery* RenderQuery;
2263 Вложенное определение — inline FRHICommandBeginRenderQuery(FRHIRenderQuery* InRenderQuery)
2267 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516012"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2270 · function

```
FRHICOMMAND_MACRO(FRHICommandEndRenderQuery)
```

AST с фрагментами · строки 2270–2279

```
2272 Объявляет — FRHIRenderQuery* RenderQuery;
2274 Вложенное определение — inline FRHICommandEndRenderQuery(FRHIRenderQuery* InRenderQuery)
2278 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516013"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2281 · function

```
FRHICOMMAND_MACRO(FRHICommandPostExternalCommandsReset)
```

AST с фрагментами · строки 2281–2284

```
2283 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516014"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2286 · function

```
FRHICOMMAND_MACRO(FRHICommandCopyBufferRegion)
```

AST с фрагментами · строки 2286–2303

```
2288 Объявляет — FRHIBuffer* DestBuffer;
2289 Объявляет — uint64 DstOffset;
2290 Объявляет — FRHIBuffer* SourceBuffer;
2291 Объявляет — uint64 SrcOffset;
2292 Объявляет — uint64 NumBytes;
2294 Вложенное определение — explicit FRHICommandCopyBufferRegion(FRHIBuffer* InDestBuffer, uint64 InDstOffset, FRHIBuffer* InSourceBuffer, uint64 InSrcOffset, uint64 InNumBytes)
2302 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516015"></a>

## FRHICOMMAND_UNNAMED

Source/Runtime/RHI/Public/RHICommandList.h, строка 2305 · function

```
FRHICOMMAND_UNNAMED(FRHICommandBindAccelerationStructureMemory)
```

AST с фрагментами · строки 2305–2318

```
2307 Объявляет — FRHIRayTracingScene* Scene;
2308 Объявляет — FRHIBuffer* Buffer;
2309 Объявляет — uint32 BufferOffset;
2311 Вложенное определение — FRHICommandBindAccelerationStructureMemory(FRHIRayTracingScene* InScene, FRHIBuffer* InBuffer, uint32 InBufferOffset)
2317 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516016"></a>

## FRHICOMMAND_UNNAMED

Source/Runtime/RHI/Public/RHICommandList.h, строка 2320 · function

```
FRHICOMMAND_UNNAMED(FRHICommandBuildSceneAccelerationStructures)
```

AST с фрагментами · строки 2320–2329

```
2322 Объявляет — TConstArrayView<FRayTracingSceneBuildParams> Params;
2324 Вложенное определение — explicit FRHICommandBuildSceneAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> InParams)
2328 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516017"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2331 · function

```
FRHICOMMAND_MACRO(FRHICommandCommitShaderBindingTable)
```

AST с фрагментами · строки 2331–2341

```
2333 Объявляет — FRHIShaderBindingTable* SBT;
2334 Объявляет — FRHIBuffer* InlineBindingDataBuffer;
2336 Вложенное определение — explicit FRHICommandCommitShaderBindingTable(FRHIShaderBindingTable* InSBT, FRHIBuffer* InInlineBindingDataBuffer)
2340 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516018"></a>

## FRHICOMMAND_UNNAMED

Source/Runtime/RHI/Public/RHICommandList.h, строка 2343 · function

```
FRHICOMMAND_UNNAMED(FRHICommandBuildAccelerationStructures)
```

AST с фрагментами · строки 2343–2356

```
2345 Объявляет — TConstArrayView<FRayTracingGeometryBuildParams> Params;
2346 Объявляет — FRHIBufferRange ScratchBufferRange;
2347 Объявляет — FRHIBuffer* ScratchBuffer;
2349 Вложенное определение — explicit FRHICommandBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> InParams, const FRHIBufferRange& ScratchBufferRange)
2355 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516019"></a>

## FRHICOMMAND_UNNAMED

Source/Runtime/RHI/Public/RHICommandList.h, строка 2358 · function

```
FRHICOMMAND_UNNAMED(FRHICommandExecuteMultiIndirectClusterOperation)
```

AST с фрагментами · строки 2358–2367

```
2360 Объявляет — FRayTracingClusterOperationParams Params;
2362 Вложенное определение — explicit FRHICommandExecuteMultiIndirectClusterOperation(const FRayTracingClusterOperationParams & InParams)
2366 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1516020"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2369 · function

```
FRHICOMMAND_MACRO(FRHICommandRayTraceDispatch)
```

AST с фрагментами · строки 2369–2430

```
2371 Объявляет — FRayTracingPipelineState* Pipeline;
2372 Объявляет — FRHIRayTracingScene* Scene;
2373 Объявляет — FRHIShaderBindingTable* SBT;
2374 Объявляет — FRayTracingShaderBindings GlobalResourceBindings;
2375 Объявляет — FRHIRayTracingShader* RayGenShader;
2376 Объявляет — FRHIBuffer* ArgumentBuffer;
2377 Объявляет — uint32 ArgumentOffset;
2378 Объявляет — uint32 Width;
2379 Объявляет — uint32 Height;
2381 Вложенное определение — FRHICommandRayTraceDispatch(FRayTracingPipelineState* InPipeline, FRHIRayTracingShader* InRayGenShader, FRHIRayTracingScene* InScene, const FRayTracingShaderBindings& InGlobalResourceBindings, uint32 InWidth, uint32 InHeight)
2393 Вложенное определение — FRHICommandRayTraceDispatch(FRayTracingPipelineState* InPipeline, FRHIRayTracingShader* InRayGenShader, FRHIShaderBindingTable* InSBT, const FRayTracingShaderBindings& InGlobalResourceBindings, uint32 InWidth, uint32 InHeight)
2405 Вложенное определение — FRHICommandRayTraceDispatch(FRayTracingPipelineState* InPipeline, FRHIRayTracingShader* InRayGenShader, FRHIRayTracingScene* InScene, const FRayTracingShaderBindings& InGlobalResourceBindings, FRHIBuffer* InArgumentBuffer, uint32 InArgumentOffset)
2417 Вложенное определение — FRHICommandRayTraceDispatch(FRayTracingPipelineState* InPipeline, FRHIRayTracingShader* InRayGenShader, FRHIShaderBindingTable* InSBT, const FRayTracingShaderBindings& InGlobalResourceBindings, FRHIBuffer* InArgumentBuffer, uint32 InArgumentOffset)
2429 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516021"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2432 · function

```
FRHICOMMAND_MACRO(FRHICommandSetBindingsOnShaderBindingTable)
```

AST с фрагментами · строки 2432–2464

```
2434 Объявляет — FRHIShaderBindingTable* SBT = nullptr;
2435 Объявляет — FRHIRayTracingScene* Scene = nullptr;
2436 Объявляет — FRayTracingPipelineState* Pipeline = nullptr;
2437 Объявляет — int32 NumBindings = -1;
2438 Объявляет — const FRayTracingLocalShaderBindings* Bindings = nullptr;
2439 Объявляет — ERayTracingBindingType BindingType = ERayTracingBindingType::HitGroup;
2442 Вложенное определение — FRHICommandSetBindingsOnShaderBindingTable(FRHIRayTracingScene* InScene, FRayTracingPipelineState* InPipeline, uint32 InNumBindings, const FRayTracingLocalShaderBindings* InBindings, ERayTracingBindingType InBindingType)
2453 Вложенное определение — FRHICommandSetBindingsOnShaderBindingTable(FRHIShaderBindingTable* InSBT, FRayTracingPipelineState* InPipeline, uint32 InNumBindings, const FRayTracingLocalShaderBindings* InBindings, ERayTracingBindingType InBindingType)
2463 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516022"></a>

## FRHICommandSetShaderParameters::Execute

Source/Runtime/RHI/Public/RHICommandList.h, строка 2466 · prototype

```
RHI_EXECUTE_API void FRHICommandSetShaderParameters::Execute(FRHICommandListBase & CmdList)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1517.md#sym-1516378) · [вариант 2](symbols-1517.md#sym-1516379)

<a id="sym-1516023"></a>

## FRHICommandSetShaderUnbinds::Execute

Source/Runtime/RHI/Public/RHICommandList.h, строка 2467 · prototype

```
RHI_EXECUTE_API void FRHICommandSetShaderUnbinds::Execute(FRHICommandListBase & CmdList)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1517.md#sym-1516380) · [вариант 2](symbols-1517.md#sym-1516381)

<a id="sym-1516024"></a>

## ExecuteSetComputePipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2469 · prototype

```
FRHIComputePipelineState * ExecuteSetComputePipelineState(FComputePipelineState * ComputePipelineState)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513874)

<a id="sym-1516025"></a>

## ExecuteSetGraphicsPipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2470 · prototype

```
FRHIGraphicsPipelineState * ExecuteSetGraphicsPipelineState(class FGraphicsPipelineState * GraphicsPipelineState)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513901)

<a id="sym-1516026"></a>

## FindComputePipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2471 · prototype

```
FComputePipelineState * FindComputePipelineState(const FComputePipelineStateInitializer & Initializer,bool bVerifyUse=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513734)

<a id="sym-1516027"></a>

## GetComputePipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2472 · prototype

```
FComputePipelineState * GetComputePipelineState(FRHIComputeCommandList & RHICmdList,const FComputePipelineStateInitializer & Initializer,bool bVerifyUse=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513735)

<a id="sym-1516028"></a>

## FindGraphicsPipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2473 · prototype

```
FGraphicsPipelineState * FindGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,bool bVerifyUse=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513737)

<a id="sym-1516029"></a>

## GetGraphicsPipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2474 · prototype

```
FGraphicsPipelineState * GetGraphicsPipelineState(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & Initializer,bool bVerifyUse=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513739)

<a id="sym-1516030"></a>

## GetRHIComputePipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2475 · prototype

```
FRHIComputePipelineState * GetRHIComputePipelineState(FComputePipelineState *)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513720)

<a id="sym-1516031"></a>

## GetRHIWorkGraphPipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2476 · prototype

```
FRHIWorkGraphPipelineState * GetRHIWorkGraphPipelineState(FWorkGraphPipelineState *)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513721)

<a id="sym-1516032"></a>

## GetRHIRayTracingPipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2477 · prototype

```
FRHIRayTracingPipelineState * GetRHIRayTracingPipelineState(FRayTracingPipelineState *)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513728)

<a id="sym-1516033"></a>

## GetRHIRayTracingPipelineStateMaxLocalBindingDataSize

Source/Runtime/RHI/Public/RHICommandList.h, строка 2478 · prototype

```
uint32 GetRHIRayTracingPipelineStateMaxLocalBindingDataSize(FRayTracingPipelineState *)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513729)

<a id="sym-1516034"></a>

## FindComputePipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2481 · function

```
FComputePipelineState * FindComputePipelineState(FRHIComputeShader * ComputeShader,bool bVerifyUse=true)
```

AST · строки 2481–2484

```
2483 Возвращает FindComputePipelineState(FComputePipelineStateInitializer(ComputeShader), bVerifyUse)
```

<a id="sym-1516035"></a>

## GetComputePipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2487 · function

```
FComputePipelineState * GetComputePipelineState(FRHIComputeCommandList & RHICmdList,FRHIComputeShader * ComputeShader,bool bVerifyUse=true)
```

AST · строки 2487–2490

```
2489 Возвращает GetComputePipelineState(RHICmdList, FComputePipelineStateInitializer(ComputeShader), bVerifyUse)
```

<a id="sym-1516036"></a>

## FRHIComputeCommandList::OnBoundShaderChanged

Source/Runtime/RHI/Public/RHICommandList.h, строка 2496 · function

```
void FRHIComputeCommandList::OnBoundShaderChanged(FRHIComputeShader * InBoundComputeShaderRHI)
```

Выполняет присваивание PersistentState.BoundComputeShaderRHI из InBoundComputeShaderRHI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2496–2499

```
2498 Записывает в PersistentState.BoundComputeShaderRHI значение InBoundComputeShaderRHI
```

<a id="sym-1516037"></a>

## FRHIComputeCommandList::FRHIComputeCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 2501 · function

```
FRHIComputeCommandList::FRHIComputeCommandList(FRHIGPUMask GPUMask,bool bImmediate)
```

AST · строки 2501–2503

```
2502 Инициализирует — : FRHICommandListBase(GPUMask, bImmediate)
2503 Пустое тело функции.
```

<a id="sym-1516038"></a>

## FRHIComputeCommandList::Get

Source/Runtime/RHI/Public/RHICommandList.h, строка 2506 · function

```
FRHIComputeCommandList & FRHIComputeCommandList::Get(FRHICommandListBase & RHICmdList)
```

Границы Ctags · строки 2506–2509

```
2508 Возвращает static_cast<FRHIComputeCommandList&>(RHICmdList)
```

<a id="sym-1516039"></a>

## FRHIComputeCommandList::FRHIComputeCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 2511 · function

```
FRHIComputeCommandList::FRHIComputeCommandList(FRHIGPUMask GPUMask=FRHIGPUMask::All ())
```

AST · строки 2511–2513

```
2512 Инициализирует — : FRHICommandListBase(GPUMask, false)
2513 Пустое тело функции.
```

<a id="sym-1516040"></a>

## FRHIComputeCommandList::FRHIComputeCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 2515 · function

```
FRHIComputeCommandList::FRHIComputeCommandList(FRHICommandListBase && Other)
```

AST · строки 2515–2517

```
2516 Инициализирует — : FRHICommandListBase(MoveTemp(Other))
2517 Пустое тело функции.
```

<a id="sym-1516041"></a>

## FRHIComputeCommandList::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 2520 · function

```
void FRHIComputeCommandList::EnqueueLambda(EThreadFence ThreadFence,const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 2520–2535

```
2522 Если (IsBottomOfPipe())
2524   Вызывает Lambda(*this)
2526 Иначе
2528   Вызывает ALLOC_COMMAND(TRHILambdaCommand<FRHIComputeCommandList, LAMBDA>)(Forward<LAMBDA>(Lambda), LambdaName)
2530   Если (ThreadFence == EThreadFence::Enabled)
2532     Вызывает RHIThreadFence(true)
```

<a id="sym-1516042"></a>

## FRHIComputeCommandList::EnqueueLambda_NoMarker

Source/Runtime/RHI/Public/RHICommandList.h, строка 2539 · function

```
void FRHIComputeCommandList::EnqueueLambda_NoMarker(LAMBDA && Lambda)
```

AST · строки 2539–2549

```
2541 Если (IsBottomOfPipe())
2543   Вызывает Lambda(*this)
2545 Иначе
2547   Вызывает ALLOC_COMMAND(TRHILambdaCommand_NoMarker<FRHIComputeCommandList, LAMBDA>)(Forward<LAMBDA>(Lambda))
```

<a id="sym-1516043"></a>

## FRHIComputeCommandList::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 2552 · function

```
void FRHIComputeCommandList::EnqueueLambda(const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 2552–2555

```
2554 Вызывает FRHIComputeCommandList::EnqueueLambda(EThreadFence::Disabled, LambdaName, Forward<LAMBDA>(Lambda))
```

<a id="sym-1516044"></a>

## FRHIComputeCommandList::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 2558 · function

```
void FRHIComputeCommandList::EnqueueLambda(LAMBDA && Lambda)
```

AST · строки 2558–2561

```
2560 Вызывает FRHIComputeCommandList::EnqueueLambda(TEXT("TRHILambdaCommand"), Forward<LAMBDA>(Lambda))
```

<a id="sym-1516045"></a>

## FRHIComputeCommandList::GetBoundComputeShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 2563 · function

```
FRHIComputeShader * FRHIComputeCommandList::GetBoundComputeShader() const
```

AST · строки 2563–2563

```
2563 Возвращает PersistentState.BoundComputeShaderRHI
```

<a id="sym-1516046"></a>

## FRHIComputeCommandList::SetStaticUniformBuffers

Source/Runtime/RHI/Public/RHICommandList.h, строка 2565 · function

```
void FRHIComputeCommandList::SetStaticUniformBuffers(const FUniformBufferStaticBindings & UniformBuffers)
```

AST · строки 2565–2573

```
2567 Если (Bypass())
2569   Вызывает GetComputeContext().RHISetStaticUniformBuffers(UniformBuffers)
2570   Завершает вызов без значения
2572 Вызывает ALLOC_COMMAND(FRHICommandSetStaticUniformBuffers)(UniformBuffers)
```

<a id="sym-1516047"></a>

## FRHIComputeCommandList::SetStaticUniformBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 2575 · function

```
void FRHIComputeCommandList::SetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * Buffer)
```

AST · строки 2575–2583

```
2577 Если (Bypass())
2579   Вызывает GetComputeContext().RHISetStaticUniformBuffer(Slot, Buffer)
2580   Завершает вызов без значения
2582 Вызывает ALLOC_COMMAND(FRHICommandSetStaticUniformBuffer)(Slot, Buffer)
```

<a id="sym-1516048"></a>

## FRHIComputeCommandList::SetUniformBufferDynamicOffset

Source/Runtime/RHI/Public/RHICommandList.h, строка 2585 · function

```
void FRHIComputeCommandList::SetUniformBufferDynamicOffset(FUniformBufferStaticSlot Slot,uint32 Offset)
```

AST · строки 2585–2593

```
2587 Если (Bypass())
2589   Вызывает GetContext().RHISetUniformBufferDynamicOffset(Slot, Offset)
2590   Завершает вызов без значения
2592 Вызывает ALLOC_COMMAND(FRHICommandSetUniformBufferDynamicOffset)(Slot, Offset)
```

<a id="sym-1516049"></a>

## FRHIComputeCommandList::SetShaderParameters

Source/Runtime/RHI/Public/RHICommandList.h, строка 2595 · function

```
void FRHIComputeCommandList::SetShaderParameters(FRHIComputeShader * InShader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 2595–2618

```
2603 Вызывает ValidateBoundShader(InShader)
2605 Если (Bypass())
2607   Вызывает GetComputeContext().RHISetShaderParameters(InShader, InParametersData, InParameters, InResourceParameters, InBindlessParameters)
2608   Завершает вызов без значения
2611 Вызывает ALLOC_COMMAND(FRHICommandSetShaderParameters<FRHIComputeShader>)( InShader , AllocArray(InParametersData) , AllocArray(InParameters) , AllocArray(InResourceParameters) , AllocArray(InBindlessParameters) )
```

<a id="sym-1516050"></a>

## FRHIComputeCommandList::SetBatchedShaderParameters

Source/Runtime/RHI/Public/RHICommandList.h, строка 2620 · function

```
void FRHIComputeCommandList::SetBatchedShaderParameters(FRHIComputeShader * InShader,FRHIBatchedShaderParameters & InBatchedParameters)
```

AST с фрагментами · строки 2620–2639

```
2622 Если (InBatchedParameters.HasParameters())
2624   Операция — ON_SCOPE_EXIT { InBatchedParameters.Reset(); }
2629   Если (Bypass())
2631     Вызывает GetComputeContext().RHISetShaderParameters(InShader, InBatchedParameters.ParametersData, InBatchedParameters.Parameters, InBatchedParameters.ResourceParameters, InBatchedParameters.BindlessParameters)
2632     Завершает вызов без значения
2635   Вызывает ValidateBoundShader(InShader)
2636   Вызывает ValidateShaderParameters(InBatchedParameters)
2637   Вызывает ALLOC_COMMAND(FRHICommandSetShaderParameters<FRHIComputeShader>)(InShader, InBatchedParameters.ParametersData, InBatchedParameters.Parameters, InBatchedParameters.ResourceParameters, InBatchedParameters.BindlessParameters)
```

<a id="sym-1516051"></a>

## FRHIComputeCommandList::SetShaderUnbinds

Source/Runtime/RHI/Public/RHICommandList.h, строка 2641 · function

```
void FRHIComputeCommandList::SetShaderUnbinds(FRHIComputeShader * InShader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 2641–2655

```
2643 Если (NeedsShaderUnbinds())
2645   Вызывает ValidateBoundShader(InShader)
2647   Если (Bypass())
2649     Вызывает GetComputeContext().RHISetShaderUnbinds(InShader, InUnbinds)
2650     Завершает вызов без значения
2653   Вызывает ALLOC_COMMAND(FRHICommandSetShaderUnbinds<FRHIComputeShader>)(InShader, AllocArray(InUnbinds))
```

<a id="sym-1516052"></a>

## FRHIComputeCommandList::SetBatchedShaderUnbinds

Source/Runtime/RHI/Public/RHICommandList.h, строка 2657 · function

```
void FRHIComputeCommandList::SetBatchedShaderUnbinds(FRHIComputeShader * InShader,FRHIBatchedShaderUnbinds & InBatchedUnbinds)
```

AST · строки 2657–2665

```
2659 Если (InBatchedUnbinds.HasParameters())
2661   Вызывает SetShaderUnbinds(InShader, InBatchedUnbinds.Unbinds)
2663   Вызывает InBatchedUnbinds.Reset()
```

<a id="sym-1516053"></a>

## FRHIComputeCommandList::SetComputePipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 2667 · function

```
void FRHIComputeCommandList::SetComputePipelineState(FComputePipelineState * ComputePipelineState,FRHIComputeShader * ComputeShader)
```

AST · строки 2667–2677

```
2669 Вызывает OnBoundShaderChanged(ComputeShader)
2670 Если (Bypass())
2672   Объявляет — FRHIComputePipelineState* RHIComputePipelineState = ExecuteSetComputePipelineState(ComputePipelineState);
2673   Вызывает GetComputeContext().RHISetComputePipelineState(RHIComputePipelineState)
2674   Завершает вызов без значения
2676 Вызывает ALLOC_COMMAND(FRHICommandSetComputePipelineState)(ComputePipelineState)
```

<a id="sym-1516054"></a>

## FRHIComputeCommandList::SetAsyncComputeBudget

Source/Runtime/RHI/Public/RHICommandList.h, строка 2679 · function

```
void FRHIComputeCommandList::SetAsyncComputeBudget(EAsyncComputeBudget Budget)
```

AST · строки 2679–2687

```
2681 Если (Bypass())
2683   Вызывает GetComputeContext().RHISetAsyncComputeBudget(Budget)
2684   Завершает вызов без значения
2686 Вызывает ALLOC_COMMAND(FRHICommandSetAsyncComputeBudget)(Budget)
```

<a id="sym-1516055"></a>

## FRHIComputeCommandList::SetComputeBudget

Source/Runtime/RHI/Public/RHICommandList.h, строка 2689 · function

```
void FRHIComputeCommandList::SetComputeBudget(ESyncComputeBudget Budget)
```

AST · строки 2689–2697

```
2691 Если (Bypass())
2693   Вызывает GetComputeContext().RHISetComputeBudget(Budget)
2694   Завершает вызов без значения
2696 Вызывает ALLOC_COMMAND(FRHICommandSetComputeBudget)(Budget)
```

<a id="sym-1516056"></a>

## FRHIComputeCommandList::DispatchComputeShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 2699 · function

```
void FRHIComputeCommandList::DispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 2699–2707

```
2701 Если (Bypass())
2703   Вызывает GetComputeContext().RHIDispatchComputeShader(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
2704   Завершает вызов без значения
2706 Вызывает ALLOC_COMMAND(FRHICommandDispatchComputeShader)(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
```

<a id="sym-1516057"></a>

## FRHIComputeCommandList::DispatchIndirectComputeShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 2709 · function

```
void FRHIComputeCommandList::DispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 2709–2717

```
2711 Если (Bypass())
2713   Вызывает GetComputeContext().RHIDispatchIndirectComputeShader(ArgumentBuffer, ArgumentOffset)
2714   Завершает вызов без значения
2716 Вызывает ALLOC_COMMAND(FRHICommandDispatchIndirectComputeShader)(ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1516058"></a>

## FRHIComputeCommandList::ClearUAVFloat

Source/Runtime/RHI/Public/RHICommandList.h, строка 2719 · function

```
void FRHIComputeCommandList::ClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 2719–2727

```
2721 Если (Bypass())
2723   Вызывает GetComputeContext().RHIClearUAVFloat(UnorderedAccessViewRHI, Values)
2724   Завершает вызов без значения
2726 Вызывает ALLOC_COMMAND(FRHICommandClearUAVFloat)(UnorderedAccessViewRHI, Values)
```

<a id="sym-1516059"></a>

## FRHIComputeCommandList::ClearUAVUint

Source/Runtime/RHI/Public/RHICommandList.h, строка 2729 · function

```
void FRHIComputeCommandList::ClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

AST · строки 2729–2737

```
2731 Если (Bypass())
2733   Вызывает GetComputeContext().RHIClearUAVUint(UnorderedAccessViewRHI, Values)
2734   Завершает вызов без значения
2736 Вызывает ALLOC_COMMAND(FRHICommandClearUAVUint)(UnorderedAccessViewRHI, Values)
```

<a id="sym-1516060"></a>

## FRHIComputeCommandList::BeginTransitions

Source/Runtime/RHI/Public/RHICommandList.h, строка 2739 · function

```
void FRHIComputeCommandList::BeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 2739–2757

```
2741 Если (Bypass())
2743   Вызывает GetComputeContext().RHIBeginTransitions(Transitions)
2745   Перебор — for (const FRHITransition* Transition : Transitions)
2747     Вызывает Transition->MarkBegin(GetPipeline())
2750 Иначе
2753   Объявляет — FRHITransition** DstTransitionArray = (FRHITransition**)Alloc(sizeof(FRHITransition*) * Transitions.Num(), alignof(FRHITransition*));
2754   Вызывает FMemory::Memcpy(DstTransitionArray, Transitions.GetData(), sizeof(FRHITransition*) * Transitions.Num())
2755   Вызывает ALLOC_COMMAND(FRHICommandBeginTransitions)(MakeArrayView((const FRHITransition**)DstTransitionArray, Transitions.Num()))
```

<a id="sym-1516061"></a>

## FRHIComputeCommandList::EndTransitions

Source/Runtime/RHI/Public/RHICommandList.h, строка 2759 · function

```
void FRHIComputeCommandList::EndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 2759–2778

```
2761 Если (Bypass())
2763   Вызывает GetComputeContext().RHIEndTransitions(Transitions)
2765   Перебор — for (const FRHITransition* Transition : Transitions)
2767     Вызывает Transition->MarkEnd(GetPipeline())
2770 Иначе
2773   Объявляет — FRHITransition** DstTransitionArray = (FRHITransition**)Alloc(sizeof(FRHITransition*) * Transitions.Num(), alignof(FRHITransition*));
2774   Вызывает FMemory::Memcpy(DstTransitionArray, Transitions.GetData(), sizeof(FRHITransition*) * Transitions.Num())
2776   Вызывает ALLOC_COMMAND(FRHICommandEndTransitions)(MakeArrayView((const FRHITransition**)DstTransitionArray, Transitions.Num()))
```

<a id="sym-1516062"></a>

## FRHIComputeCommandList::Transition

Source/Runtime/RHI/Public/RHICommandList.h, строка 2780 · prototype

```
void FRHIComputeCommandList::Transition(TArrayView<const FRHITransitionInfo> Infos,ERHITransitionCreateFlags CreateFlags=ERHITransitionCreateFlags::None)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514093)

<a id="sym-1516063"></a>

## FRHIComputeCommandList::BeginTransition

Source/Runtime/RHI/Public/RHICommandList.h, строка 2782 · function

```
void FRHIComputeCommandList::BeginTransition(const FRHITransition * Transition)
```

AST · строки 2782–2785

```
2784 Вызывает BeginTransitions(MakeArrayView(&Transition, 1))
```

<a id="sym-1516064"></a>

## FRHIComputeCommandList::EndTransition

Source/Runtime/RHI/Public/RHICommandList.h, строка 2787 · function

```
void FRHIComputeCommandList::EndTransition(const FRHITransition * Transition)
```

AST · строки 2787–2790

```
2789 Вызывает EndTransitions(MakeArrayView(&Transition, 1))
```

<a id="sym-1516065"></a>

## FRHIComputeCommandList::Transition

Source/Runtime/RHI/Public/RHICommandList.h, строка 2792 · function

```
void FRHIComputeCommandList::Transition(const FRHITransitionInfo & Info,ERHITransitionCreateFlags CreateFlags=ERHITransitionCreateFlags::None)
```

AST · строки 2792–2795

```
2794 Вызывает Transition(MakeArrayView(&Info, 1), CreateFlags)
```

<a id="sym-1516066"></a>

## FRHIComputeCommandList::Transition

Source/Runtime/RHI/Public/RHICommandList.h, строка 2801 · prototype

```
void FRHIComputeCommandList::Transition(TArrayView<const FRHITransitionInfo> Infos,ERHIPipeline SrcPipelines,ERHIPipeline DstPipelines,ERHITransitionCreateFlags TransitionCreateFlags=ERHITransitionCreateFlags::None)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514094)

Комментарий исходника

```

Performs an immediate transition with the option of broadcasting to multiple pipelines.
Uses both the immediate and async compute contexts. Falls back to graphics-only if async compute is not supported.
```

<a id="sym-1516067"></a>

## FRHIComputeCommandList::SetTrackedAccess

Source/Runtime/RHI/Public/RHICommandList.h, строка 2803 · function

```
void FRHIComputeCommandList::SetTrackedAccess(TArrayView<const FRHITrackedAccessInfo> Infos)
```

AST · строки 2803–2817

```
2805 Если (Bypass())
2807   Перебор — for (const FRHITrackedAccessInfo& Info : Infos)
2809     Вызывает GetComputeContext().SetTrackedAccess(Info)
2812 Иначе
2814   Вызывает ALLOC_COMMAND(FRHICommandSetTrackedAccess)(AllocArray(Infos))
2815   Вызывает RHIThreadFence(true)
```

<a id="sym-1516068"></a>

## FRHIComputeCommandList::SetTrackedAccess

Source/Runtime/RHI/Public/RHICommandList.h, строка 2819 · function

```
void FRHIComputeCommandList::SetTrackedAccess(TArrayView<const FRHITransitionInfo> Infos,ERHIPipeline PipelinesAfter)
```

AST · строки 2819–2838

```
2821 Объявляет — FRHITrackedAccessInfo* TrackedAccessInfos = reinterpret_cast<FRHITrackedAccessInfo*>(Alloc(sizeof(FRHITrackedAccessInfo) * Infos.Num(), alignof(FRHITrackedAccessInfo)));
2822 Объявляет — int32 NumTrackedAccessInfos = 0;
2824 Перебор — for (const FRHITransitionInfo& Info : Infos)
2826   Вызывает ensureMsgf(Info.IsWholeResource(), TEXT("The Transition method only supports whole resource transitions."))
2828   Если (FRHIViewableResource* Resource = GetViewableResource(Info))
2830     Операция — new (&TrackedAccessInfos[NumTrackedAccessInfos++]) FRHITrackedAccessInfo(Resource, Info.AccessAfter, PipelinesAfter)
2834 Если (NumTrackedAccessInfos > 0)
2836   Вызывает SetTrackedAccess(TArrayView<FRHITrackedAccessInfo>(TrackedAccessInfos, NumTrackedAccessInfos))
```

<a id="sym-1516069"></a>

## FRHIComputeCommandList::SetShaderRootConstants

Source/Runtime/RHI/Public/RHICommandList.h, строка 2840 · function

```
void FRHIComputeCommandList::SetShaderRootConstants(const FUint32Vector4 & Constants)
```

AST · строки 2840–2848

```
2842 Если (Bypass())
2844   Вызывает GetContext().RHISetShaderRootConstants(Constants)
2845   Завершает вызов без значения
2847 Вызывает ALLOC_COMMAND(FRHICommandSetShaderRootConstants)(Constants)
```

<a id="sym-1516070"></a>

## FRHIComputeCommandList::SetComputeShaderRootConstants

Source/Runtime/RHI/Public/RHICommandList.h, строка 2850 · function

```
void FRHIComputeCommandList::SetComputeShaderRootConstants(const FUint32Vector4 & Constants)
```

AST · строки 2850–2858

```
2852 Если (Bypass())
2854   Вызывает GetComputeContext().RHISetShaderRootConstants(Constants)
2855   Завершает вызов без значения
2857 Вызывает ALLOC_COMMAND(FRHICommandSetShaderRootConstants)(Constants)
```

<a id="sym-1516071"></a>

## FRHIComputeCommandList::DispatchComputeShaderBundle

Source/Runtime/RHI/Public/RHICommandList.h, строка 2860 · function

```
void FRHIComputeCommandList::DispatchComputeShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 2860–2877

```
2868 Записывает в bUsesShaderBundles значение true
2870 Если (Bypass())
2872   Вызывает GetContext().RHIDispatchComputeShaderBundle(ShaderBundle, RecordArgBuffer, SharedBindlessParameters, Dispatches, Method)
2873   Завершает вызов без значения
2875 Вызывает ValidateShaderBundleComputeDispatch(Dispatches)
2876 Вызывает ALLOC_COMMAND(FRHICommandDispatchComputeShaderBundle)(ShaderBundle, RecordArgBuffer, SharedBindlessParameters, Dispatches, Method)
```

<a id="sym-1516072"></a>

## FRHIComputeCommandList::DispatchComputeShaderBundle

Source/Runtime/RHI/Public/RHICommandList.h, строка 2879 · function

```
void FRHIComputeCommandList::DispatchComputeShaderBundle(TFunction<void (FRHICommandDispatchComputeShaderBundle &)> && RecordCallback)
```

AST · строки 2879–2898

```
2883 Записывает в bUsesShaderBundles значение true
2886 Если (Bypass())
2888   Объявляет — FRHICommandDispatchComputeShaderBundle DispatchBundleCommand;
2889   Вызывает RecordCallback(DispatchBundleCommand)
2890   Вызывает DispatchBundleCommand.Execute(*this)
2892 Иначе
2894   Объявляет — FRHICommandDispatchComputeShaderBundle& DispatchBundleCommand = *ALLOC_COMMAND_CL(*this, FRHICommandDispatchComputeShaderBundle);
2895   Вызывает RecordCallback(DispatchBundleCommand)
2896   Вызывает ValidateShaderBundleComputeDispatch(DispatchBundleCommand.Dispatches)
```

<a id="sym-1516073"></a>

## FRHIComputeCommandList::DispatchGraphicsShaderBundle

Source/Runtime/RHI/Public/RHICommandList.h, строка 2900 · function

```
void FRHIComputeCommandList::DispatchGraphicsShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 2900–2917

```
2909 Записывает в bUsesShaderBundles значение true
2911 Если (Bypass())
2913   Вызывает GetContext().RHIDispatchGraphicsShaderBundle(ShaderBundle, RecordArgBuffer, BundleState, SharedBindlessParameters, Dispatches, Method)
2914   Завершает вызов без значения
2916 Вызывает ALLOC_COMMAND(FRHICommandDispatchGraphicsShaderBundle)(ShaderBundle, RecordArgBuffer, BundleState, SharedBindlessParameters, Dispatches, Method)
```

<a id="sym-1516074"></a>

## FRHIComputeCommandList::DispatchGraphicsShaderBundle

Source/Runtime/RHI/Public/RHICommandList.h, строка 2919 · function

```
void FRHIComputeCommandList::DispatchGraphicsShaderBundle(TFunction<void (FRHICommandDispatchGraphicsShaderBundle &)> && RecordCallback)
```

AST · строки 2919–2937

```
2923 Записывает в bUsesShaderBundles значение true
2926 Если (Bypass())
2928   Объявляет — FRHICommandDispatchGraphicsShaderBundle DispatchBundleCommand;
2929   Вызывает RecordCallback(DispatchBundleCommand)
2930   Вызывает DispatchBundleCommand.Execute(*this)
2932 Иначе
2934   Объявляет — FRHICommandDispatchGraphicsShaderBundle& DispatchBundleCommand = *ALLOC_COMMAND_CL(*this, FRHICommandDispatchGraphicsShaderBundle);
2935   Вызывает RecordCallback(DispatchBundleCommand)
```

<a id="sym-1516075"></a>

## FRHIComputeCommandList::BeginUAVOverlap

Source/Runtime/RHI/Public/RHICommandList.h, строка 2939 · function

```
void FRHIComputeCommandList::BeginUAVOverlap()
```

AST · строки 2939–2949

```
2941 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
2942   Если (Bypass())
2944     Вызывает GetComputeContext().RHIBeginUAVOverlap()
2945     Завершает вызов без значения
2947   Вызывает ALLOC_COMMAND(FRHICommandBeginUAVOverlap)()
```

<a id="sym-1516076"></a>

## FRHIComputeCommandList::EndUAVOverlap

Source/Runtime/RHI/Public/RHICommandList.h, строка 2951 · function

```
void FRHIComputeCommandList::EndUAVOverlap()
```

AST · строки 2951–2961

```
2953 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
2954   Если (Bypass())
2956     Вызывает GetComputeContext().RHIEndUAVOverlap()
2957     Завершает вызов без значения
2959   Вызывает ALLOC_COMMAND(FRHICommandEndUAVOverlap)()
```

<a id="sym-1516077"></a>

## FRHIComputeCommandList::BeginUAVOverlap

Source/Runtime/RHI/Public/RHICommandList.h, строка 2963 · function

```
void FRHIComputeCommandList::BeginUAVOverlap(FRHIUnorderedAccessView * UAV)
```

AST · строки 2963–2969

```
2965 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
2966   Объявляет — FRHIUnorderedAccessView* UAVs[1] = { UAV };
2967   Вызывает BeginUAVOverlap(MakeArrayView(UAVs, 1))
```

<a id="sym-1516078"></a>

## FRHIComputeCommandList::EndUAVOverlap

Source/Runtime/RHI/Public/RHICommandList.h, строка 2971 · function

```
void FRHIComputeCommandList::EndUAVOverlap(FRHIUnorderedAccessView * UAV)
```

AST · строки 2971–2977

```
2973 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
2974   Объявляет — FRHIUnorderedAccessView* UAVs[1] = { UAV };
2975   Вызывает EndUAVOverlap(MakeArrayView(UAVs, 1))
```

<a id="sym-1516079"></a>

## FRHIComputeCommandList::BeginUAVOverlap

Source/Runtime/RHI/Public/RHICommandList.h, строка 2979 · function

```
void FRHIComputeCommandList::BeginUAVOverlap(TArrayView<FRHIUnorderedAccessView * const> UAVs)
```

AST · строки 2979–2993

```
2981 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
2982   Если (Bypass())
2984     Вызывает GetComputeContext().RHIBeginUAVOverlap(UAVs)
2985     Завершает вызов без значения
2988   Объявляет — const uint32 AllocSize = UAVs.Num() * sizeof(FRHIUnorderedAccessView*);
2989   Объявляет — FRHIUnorderedAccessView** InlineUAVs = (FRHIUnorderedAccessView**)Alloc(AllocSize, alignof(FRHIUnorderedAccessView*));
2990   Вызывает FMemory::Memcpy(InlineUAVs, UAVs.GetData(), AllocSize)
2991   Вызывает ALLOC_COMMAND(FRHICommandBeginSpecificUAVOverlap)(MakeArrayView(InlineUAVs, UAVs.Num()))
```

<a id="sym-1516080"></a>

## FRHIComputeCommandList::EndUAVOverlap

Source/Runtime/RHI/Public/RHICommandList.h, строка 2995 · function

```
void FRHIComputeCommandList::EndUAVOverlap(TArrayView<FRHIUnorderedAccessView * const> UAVs)
```

AST · строки 2995–3009

```
2997 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
2998   Если (Bypass())
3000     Вызывает GetComputeContext().RHIEndUAVOverlap(UAVs)
3001     Завершает вызов без значения
3004   Объявляет — const uint32 AllocSize = UAVs.Num() * sizeof(FRHIUnorderedAccessView*);
3005   Объявляет — FRHIUnorderedAccessView** InlineUAVs = (FRHIUnorderedAccessView**)Alloc(AllocSize, alignof(FRHIUnorderedAccessView*));
3006   Вызывает FMemory::Memcpy(InlineUAVs, UAVs.GetData(), AllocSize)
3007   Вызывает ALLOC_COMMAND(FRHICommandEndSpecificUAVOverlap)(MakeArrayView(InlineUAVs, UAVs.Num()))
```

<a id="sym-1516081"></a>

## FRHIComputeCommandList::GetBreadcrumbAllocator

Source/Runtime/RHI/Public/RHICommandList.h, строка 3012 · function

```
FRHIBreadcrumbAllocator & FRHIComputeCommandList::GetBreadcrumbAllocator()
```

Границы Ctags · строки 3012–3021

```
3014 Если (!BreadcrumbAllocator.IsValid())
3016   Записывает в BreadcrumbAllocator значение MakeShared<FRHIBreadcrumbAllocator>()
3017   Вызывает BreadcrumbAllocatorRefs.Add(BreadcrumbAllocator.ToSharedRef())
3020 Возвращает *BreadcrumbAllocator
```

<a id="sym-1516082"></a>

## FRHIComputeCommandList::BeginBreadcrumbCPU

Source/Runtime/RHI/Public/RHICommandList.h, строка 3023 · function

```
void FRHIComputeCommandList::BeginBreadcrumbCPU(FRHIBreadcrumbNode * Breadcrumb,bool bLink)
```

AST · строки 3023–3056

```
3025 Вызывает check(Breadcrumb && Breadcrumb != FRHIBreadcrumbNode::Sentinel)
3026 Вызывает BreadcrumbAllocatorRefs.AddUnique(Breadcrumb->Allocator)
3028 Если (IsTopOfPipe())
3031   Вызывает Breadcrumb->TraceBeginCPU()
3032   Записывает в PersistentState.LocalBreadcrumb значение Breadcrumb
3034   Если (bLink)
3036     Записывает в CPUBreadcrumbState.Current значение Breadcrumb
3038     Если (Breadcrumb->GetParent() == FRHIBreadcrumbNode::Sentinel)
3040       Вызывает CPUBreadcrumbState.UnknownParentList.Append(Breadcrumb)
3045 Вызывает EnqueueLambda_NoMarker([Breadcrumb, bLink](FRHICommandListBase& ExecutingCmdList) { // Translating thread ExecutingCmdList.PersistentState.LocalBreadcrumb = Breadcrumb; if (bLink) { ExecutingCmdList.CPUBreadcrumbState.Current = Breadcrumb; Breadcrumb->TraceBeginCPU(); } })
```

<a id="sym-1516083"></a>

## FRHIComputeCommandList::BeginBreadcrumbCPU::__anonb4c181ac0402

Source/Runtime/RHI/Public/RHICommandList.h, строка 3046 · function

```
FRHIComputeCommandList::BeginBreadcrumbCPU::__anonb4c181ac0402(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 3046–3055

```
3045 Захват лямбды — [Breadcrumb, bLink]
3048 Записывает в ExecutingCmdList.PersistentState.LocalBreadcrumb значение Breadcrumb
3050 Если (bLink)
3052   Записывает в ExecutingCmdList.CPUBreadcrumbState.Current значение Breadcrumb
3053   Вызывает Breadcrumb->TraceBeginCPU()
```

<a id="sym-1516084"></a>

## FRHIComputeCommandList::EndBreadcrumbCPU

Source/Runtime/RHI/Public/RHICommandList.h, строка 3058 · function

```
void FRHIComputeCommandList::EndBreadcrumbCPU(FRHIBreadcrumbNode * Breadcrumb,bool bLink)
```

AST · строки 3058–3089

```
3060 Вызывает check(Breadcrumb && Breadcrumb != FRHIBreadcrumbNode::Sentinel)
3061 Вызывает BreadcrumbAllocatorRefs.AddUnique(Breadcrumb->Allocator)
3063 Если (IsTopOfPipe())
3066   Вызывает Breadcrumb->TraceEndCPU()
3067   Записывает в PersistentState.LocalBreadcrumb значение Breadcrumb->GetParent()
3069   Если (bLink)
3071     Записывает в CPUBreadcrumbState.Current значение Breadcrumb->GetParent()
3075 Вызывает EnqueueLambda_NoMarker([Breadcrumb, bLink](FRHICommandListBase& ExecutingCmdList) { // Translating thread ExecutingCmdList.PersistentState.LocalBreadcrumb = Breadcrumb->GetParent(); check(ExecutingCmdList.PersistentState.LocalBreadcrumb != FRHIBreadcrumbNode::Sentinel); if (bLink) { ExecutingCmdList.CPUBreadcrumbState.Current = Breadcrumb->GetParent(); check(ExecutingCmdList.CPUBreadcrumbState.Current != FRHIBreadcrumbNode::Sentinel); Breadcrumb->TraceEndCPU(); } })
```

<a id="sym-1516085"></a>

## FRHIComputeCommandList::EndBreadcrumbCPU::__anonb4c181ac0502

Source/Runtime/RHI/Public/RHICommandList.h, строка 3076 · function

```
FRHIComputeCommandList::EndBreadcrumbCPU::__anonb4c181ac0502(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 3076–3088

```
3075 Захват лямбды — [Breadcrumb, bLink]
3078 Записывает в ExecutingCmdList.PersistentState.LocalBreadcrumb значение Breadcrumb->GetParent()
3079 Вызывает check(ExecutingCmdList.PersistentState.LocalBreadcrumb != FRHIBreadcrumbNode::Sentinel)
3081 Если (bLink)
3083   Записывает в ExecutingCmdList.CPUBreadcrumbState.Current значение Breadcrumb->GetParent()
3084   Вызывает check(ExecutingCmdList.CPUBreadcrumbState.Current != FRHIBreadcrumbNode::Sentinel)
3086   Вызывает Breadcrumb->TraceEndCPU()
```

<a id="sym-1516086"></a>

## FRHIComputeCommandList::BeginBreadcrumbGPU

Source/Runtime/RHI/Public/RHICommandList.h, строка 3091 · function

```
void FRHIComputeCommandList::BeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb,ERHIPipeline Pipeline)
```

AST · строки 3091–3118

```
3093 Вызывает check(Breadcrumb && Breadcrumb != FRHIBreadcrumbNode::Sentinel)
3094 Вызывает check(IsSingleRHIPipeline(Pipeline))
3095 Вызывает check(EnumHasAllFlags(ActivePipelines, Pipeline))
3096 Ветка препроцессора — #if DO_CHECK
3097   Вызывает check(!EnumHasAnyFlags(ERHIPipeline(Breadcrumb->BeginPipes.fetch_or(std::underlying_type_t<ERHIPipeline>(Pipeline))), Pipeline))
3100 Вызывает BreadcrumbAllocatorRefs.AddUnique(Breadcrumb->Allocator)
3102 Объявляет — auto& State = GPUBreadcrumbState[Pipeline];
3103 Записывает в State.Current значение Breadcrumb
3104 Записывает в State.Latest значение Breadcrumb
3106 Вызывает EnqueueLambda(TEXT("BeginBreadcrumbGPU"), [Breadcrumb, Pipeline](FRHICommandListBase& ExecutingCmdList) { auto& State = ExecutingCmdList.GPUBreadcrumbState[Pipeline]; State.Range.InsertAfter(Breadcrumb, State.Prev, Pipeline); State.Prev = Breadcrumb; State.Current = Breadcrumb; State.Latest = Breadcrumb; ExecutingCmdList.Contexts[Pipeline]->RHIBeginBreadcrumbGPU(Breadcrumb); })
```

<a id="sym-1516087"></a>

## FRHIComputeCommandList::BeginBreadcrumbGPU::__anonb4c181ac0602

Source/Runtime/RHI/Public/RHICommandList.h, строка 3107 · function

```
FRHIComputeCommandList::BeginBreadcrumbGPU::__anonb4c181ac0602(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 3107–3117

```
3106 Захват лямбды — [Breadcrumb, Pipeline]
3108 Объявляет — auto& State = ExecutingCmdList.GPUBreadcrumbState[Pipeline];
3110 Вызывает State.Range.InsertAfter(Breadcrumb, State.Prev, Pipeline)
3111 Записывает в State.Prev значение Breadcrumb
3113 Записывает в State.Current значение Breadcrumb
3114 Записывает в State.Latest значение Breadcrumb
3116 Вызывает ExecutingCmdList.Contexts[Pipeline]->RHIBeginBreadcrumbGPU(Breadcrumb)
```

<a id="sym-1516088"></a>

## FRHIComputeCommandList::EndBreadcrumbGPU

Source/Runtime/RHI/Public/RHICommandList.h, строка 3120 · function

```
void FRHIComputeCommandList::EndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb,ERHIPipeline Pipeline)
```

AST · строки 3120–3147

```
3122 Вызывает check(Breadcrumb && Breadcrumb != FRHIBreadcrumbNode::Sentinel)
3123 Вызывает check(IsSingleRHIPipeline(Pipeline))
3124 Вызывает check(EnumHasAllFlags(ActivePipelines, Pipeline))
3125 Ветка препроцессора — #if DO_CHECK
3126   Вызывает check(!EnumHasAnyFlags(ERHIPipeline(Breadcrumb->EndPipes.fetch_or(std::underlying_type_t<ERHIPipeline>(Pipeline))), Pipeline))
3129 Вызывает BreadcrumbAllocatorRefs.AddUnique(Breadcrumb->Allocator)
3131 Объявляет — auto& State = GPUBreadcrumbState[Pipeline];
3132 Записывает в State.Current значение Breadcrumb->GetParent()
3133 Записывает в State.Latest значение Breadcrumb->GetParent()
3135 Вызывает EnqueueLambda(TEXT("EndBreadcrumbGPU"), [Breadcrumb, Pipeline](FRHICommandListBase& ExecutingCmdList) { auto& State = ExecutingCmdList.GPUBreadcrumbState[Pipeline]; State.Current = Breadcrumb->GetParent(); check(State.Current != FRHIBreadcrumbNode::Sentinel); State.Latest = Breadcrumb->GetParent(); check(State.Latest != FRHIBreadcrumbNode::Sentinel); ExecutingCmdList.Contexts[Pipeline]->RHIEndBreadcrumbGPU(Breadcrumb); })
```

<a id="sym-1516089"></a>

## FRHIComputeCommandList::EndBreadcrumbGPU::__anonb4c181ac0702

Source/Runtime/RHI/Public/RHICommandList.h, строка 3136 · function

```
FRHIComputeCommandList::EndBreadcrumbGPU::__anonb4c181ac0702(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 3136–3146

```
3135 Захват лямбды — [Breadcrumb, Pipeline]
3137 Объявляет — auto& State = ExecutingCmdList.GPUBreadcrumbState[Pipeline];
3139 Записывает в State.Current значение Breadcrumb->GetParent()
3140 Вызывает check(State.Current != FRHIBreadcrumbNode::Sentinel)
3142 Записывает в State.Latest значение Breadcrumb->GetParent()
3143 Вызывает check(State.Latest != FRHIBreadcrumbNode::Sentinel)
3145 Вызывает ExecutingCmdList.Contexts[Pipeline]->RHIEndBreadcrumbGPU(Breadcrumb)
```

<a id="sym-1516090"></a>

## FRHIComputeCommandList::SubmitCommandsHint

Source/Runtime/RHI/Public/RHICommandList.h, строка 3151 · prototype

```
void FRHIComputeCommandList::SubmitCommandsHint()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516346)

<a id="sym-1516091"></a>

## FRHIComputeCommandList::CopyToStagingBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 3153 · function

```
void FRHIComputeCommandList::CopyToStagingBuffer(FRHIBuffer * SourceBuffer,FRHIStagingBuffer * DestinationStagingBuffer,uint32 Offset,uint32 NumBytes)
```

AST · строки 3153–3161

```
3155 Если (Bypass())
3157   Вызывает GetComputeContext().RHICopyToStagingBuffer(SourceBuffer, DestinationStagingBuffer, Offset, NumBytes)
3158   Завершает вызов без значения
3160 Вызывает ALLOC_COMMAND(FRHICommandCopyToStagingBuffer)(SourceBuffer, DestinationStagingBuffer, Offset, NumBytes)
```

<a id="sym-1516092"></a>

## FRHIComputeCommandList::WriteGPUFence

Source/Runtime/RHI/Public/RHICommandList.h, строка 3163 · function

```
void FRHIComputeCommandList::WriteGPUFence(FRHIGPUFence * Fence)
```

Передаёт управление GDynamicRHI->RHIWriteGPUFence_TopOfPipe с аргументами *this, Fence. Сам вызов записан как отдельная инструкция.

AST · строки 3163–3166

```
3165 Вызывает GDynamicRHI->RHIWriteGPUFence_TopOfPipe(*this, Fence)
```

<a id="sym-1516093"></a>

## FRHIComputeCommandList::SetGPUMask

Source/Runtime/RHI/Public/RHICommandList.h, строка 3168 · function

```
void FRHIComputeCommandList::SetGPUMask(FRHIGPUMask InGPUMask)
```

AST · строки 3168–3192

```
3170 Если (PersistentState.CurrentGPUMask != InGPUMask)
3172   Записывает в PersistentState.CurrentGPUMask значение InGPUMask
3173   Ветка препроцессора — #if WITH_MGPU
3174     Если (Bypass())
3177       Перебор — for (IRHIComputeContext* Context : Contexts)
3179         Если (Context)
3181           Вызывает Context->RHISetGPUMask(PersistentState.CurrentGPUMask)
3184       Завершает вызов без значения
3186     Иначе
3188       Вызывает ALLOC_COMMAND(FRHICommandSetGPUMask)(PersistentState.CurrentGPUMask)
```

<a id="sym-1516094"></a>

## FRHIComputeCommandList::TransferResources

Source/Runtime/RHI/Public/RHICommandList.h, строка 3194 · function

```
void FRHIComputeCommandList::TransferResources(TConstArrayView<FTransferResourceParams> Params)
```

AST · строки 3194–3274

```
3196 Ветка препроцессора — #if WITH_MGPU
3197   Объявляет — FRHIGPUMask PrevGPUMask = GetGPUMask();
3199   Если (NeedsExtraTransitions())
3201     Перебор — for (const FTransferResourceParams& Param : Params)
3203       Объявляет — FRHIGPUMask GPUMaskSrc = FRHIGPUMask::FromIndex(Param.SrcGPUIndex);
3204       Объявляет — FRHIGPUMask GPUMaskDest = FRHIGPUMask::FromIndex(Param.DestGPUIndex);
3206       Если (Param.Texture)
3208         Вызывает SetGPUMask(GPUMaskSrc)
3209         Вызывает TransitionInternal(FRHITransitionInfo(Param.Texture.GetReference(), ERHIAccess::Unknown, ERHIAccess::CopySrc, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3212         Вызывает SetGPUMask(GPUMaskDest)
3213         Вызывает TransitionInternal(FRHITransitionInfo(Param.Texture.GetReference(), ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3217       Иначе
3219         Вызывает SetGPUMask(GPUMaskSrc)
3220         Вызывает TransitionInternal(FRHITransitionInfo(Param.Buffer.GetReference(), ERHIAccess::Unknown, ERHIAccess::CopySrc, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3222         Вызывает SetGPUMask(GPUMaskDest)
3223         Вызывает TransitionInternal(FRHITransitionInfo(Param.Buffer.GetReference(), ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3229   Вызывает SetGPUMask(PrevGPUMask)
3231   Если (Bypass())
3233     Вызывает GetComputeContext().RHITransferResources(Params)
3235   Иначе
3237     Вызывает ALLOC_COMMAND(FRHICommandTransferResources)(AllocArray(Params))
3240   Если (NeedsExtraTransitions())
3242     Перебор — for (const FTransferResourceParams& Param : Params)
3244       Объявляет — FRHIGPUMask GPUMaskSrc = FRHIGPUMask::FromIndex(Param.SrcGPUIndex);
3245       Объявляет — FRHIGPUMask GPUMaskDest = FRHIGPUMask::FromIndex(Param.DestGPUIndex);
3247       Если (Param.Texture)
3249         Вызывает SetGPUMask(GPUMaskSrc)
3250         Вызывает TransitionInternal(FRHITransitionInfo(Param.Texture.GetReference(), ERHIAccess::CopySrc, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3253         Вызывает SetGPUMask(GPUMaskDest)
3254         Вызывает TransitionInternal(FRHITransitionInfo(Param.Texture.GetReference(), ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3258       Иначе
3260         Вызывает SetGPUMask(GPUMaskSrc)
3261         Вызывает TransitionInternal(FRHITransitionInfo(Param.Buffer.GetReference(), ERHIAccess::CopySrc, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3264         Вызывает SetGPUMask(GPUMaskDest)
3265         Вызывает TransitionInternal(FRHITransitionInfo(Param.Buffer.GetReference(), ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3271   Вызывает SetGPUMask(PrevGPUMask)
```

<a id="sym-1516095"></a>

## FRHIComputeCommandList::TransferResourceSignal

Source/Runtime/RHI/Public/RHICommandList.h, строка 3276 · function

```
void FRHIComputeCommandList::TransferResourceSignal(TConstArrayView<FTransferResourceFenceData * > FenceDatas,FRHIGPUMask SrcGPUMask)
```

AST · строки 3276–3288

```
3278 Ветка препроцессора — #if WITH_MGPU
3279   Если (Bypass())
3281     Вызывает GetComputeContext().RHITransferResourceSignal(FenceDatas, SrcGPUMask)
3283   Иначе
3285     Вызывает ALLOC_COMMAND(FRHICommandTransferResourceSignal)(AllocArray(FenceDatas), SrcGPUMask)
```

<a id="sym-1516096"></a>

## FRHIComputeCommandList::TransferResourceWait

Source/Runtime/RHI/Public/RHICommandList.h, строка 3290 · function

```
void FRHIComputeCommandList::TransferResourceWait(TConstArrayView<FTransferResourceFenceData * > FenceDatas)
```

AST · строки 3290–3302

```
3292 Ветка препроцессора — #if WITH_MGPU
3293   Если (Bypass())
3295     Вызывает GetComputeContext().RHITransferResourceWait(FenceDatas)
3297   Иначе
3299     Вызывает ALLOC_COMMAND(FRHICommandTransferResourceWait)(AllocArray(FenceDatas))
```

<a id="sym-1516097"></a>

## FRHIComputeCommandList::CrossGPUTransfer

Source/Runtime/RHI/Public/RHICommandList.h, строка 3304 · function

```
void FRHIComputeCommandList::CrossGPUTransfer(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer,TConstArrayView<FCrossGPUTransferFence * > PostTransfer)
```

AST · строки 3304–3364

```
3306 Ветка препроцессора — #if WITH_MGPU
3307   Объявляет — FRHIGPUMask PrevGPUMask = GetGPUMask();
3309   Если (NeedsExtraTransitions())
3311     Перебор — for (const FTransferResourceParams& Param : Params)
3313       Объявляет — FRHIGPUMask GPUMask = FRHIGPUMask::FromIndex(Param.SrcGPUIndex);
3314       Вызывает SetGPUMask(GPUMask)
3316       Если (Param.Texture)
3319         Вызывает TransitionInternal(FRHITransitionInfo(Param.Texture.GetReference(), ERHIAccess::Unknown, ERHIAccess::CopySrc, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3322       Иначе
3324         Вызывает TransitionInternal(FRHITransitionInfo(Param.Buffer.GetReference(), ERHIAccess::Unknown, ERHIAccess::CopySrc, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3330   Вызывает SetGPUMask(PrevGPUMask)
3332   Если (Bypass())
3334     Вызывает GetComputeContext().RHICrossGPUTransfer(Params, PreTransfer, PostTransfer)
3336   Иначе
3338     Вызывает ALLOC_COMMAND(FRHICommandCrossGPUTransfer)(AllocArray(Params), AllocArray(PreTransfer), AllocArray(PostTransfer))
3341   Если (NeedsExtraTransitions())
3343     Перебор — for (const FTransferResourceParams& Param : Params)
3345       Объявляет — FRHIGPUMask GPUMask = FRHIGPUMask::FromIndex(Param.SrcGPUIndex);
3346       Вызывает SetGPUMask(GPUMask)
3348       Если (Param.Texture)
3350         Вызывает TransitionInternal(FRHITransitionInfo(Param.Texture.GetReference(), ERHIAccess::CopySrc, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3353       Иначе
3355         Вызывает TransitionInternal(FRHITransitionInfo(Param.Buffer.GetReference(), ERHIAccess::CopySrc, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3361   Вызывает SetGPUMask(PrevGPUMask)
```

<a id="sym-1516098"></a>

## FRHIComputeCommandList::CrossGPUTransferSignal

Source/Runtime/RHI/Public/RHICommandList.h, строка 3366 · function

```
void FRHIComputeCommandList::CrossGPUTransferSignal(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer)
```

AST · строки 3366–3425

```
3368 Ветка препроцессора — #if WITH_MGPU
3370   Объявляет — FRHIGPUMask PrevGPUMask = GetGPUMask();
3372   Если (NeedsExtraTransitions())
3374     Перебор — for (const FTransferResourceParams& Param : Params)
3376       Объявляет — FRHIGPUMask GPUMask = FRHIGPUMask::FromIndex(Param.DestGPUIndex);
3377       Вызывает SetGPUMask(GPUMask)
3379       Если (Param.Texture)
3381         Вызывает TransitionInternal(FRHITransitionInfo(Param.Texture.GetReference(), ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3384       Иначе
3386         Вызывает TransitionInternal(FRHITransitionInfo(Param.Buffer.GetReference(), ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3392   Вызывает SetGPUMask(PrevGPUMask)
3394   Если (Bypass())
3396     Вызывает GetComputeContext().RHICrossGPUTransferSignal(Params, PreTransfer)
3398   Иначе
3400     Вызывает ALLOC_COMMAND(FRHICommandCrossGPUTransferSignal)(AllocArray(Params), AllocArray(PreTransfer))
3403   Если (NeedsExtraTransitions())
3405     Перебор — for (const FTransferResourceParams& Param : Params)
3407       Объявляет — FRHIGPUMask GPUMask = FRHIGPUMask::FromIndex(Param.DestGPUIndex);
3408       Вызывает SetGPUMask(GPUMask)
3410       Если (Param.Texture)
3412         Вызывает TransitionInternal(FRHITransitionInfo(Param.Texture.GetReference(), ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3415       Иначе
3417         Вызывает TransitionInternal(FRHITransitionInfo(Param.Buffer.GetReference(), ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
3423   Вызывает SetGPUMask(PrevGPUMask)
```

<a id="sym-1516099"></a>

## FRHIComputeCommandList::CrossGPUTransferWait

Source/Runtime/RHI/Public/RHICommandList.h, строка 3427 · function

```
void FRHIComputeCommandList::CrossGPUTransferWait(TConstArrayView<FCrossGPUTransferFence * > SyncPoints)
```

AST · строки 3427–3439

```
3429 Ветка препроцессора — #if WITH_MGPU
3430   Если (Bypass())
3432     Вызывает GetComputeContext().RHICrossGPUTransferWait(SyncPoints)
3434   Иначе
3436     Вызывает ALLOC_COMMAND(FRHICommandCrossGPUTransferWait)(AllocArray(SyncPoints))
```

<a id="sym-1516100"></a>

## FRHIComputeCommandList::RayTraceDispatch

Source/Runtime/RHI/Public/RHICommandList.h, строка 3441 · function

```
void FRHIComputeCommandList::RayTraceDispatch(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

AST · строки 3441–3452

```
3443 Вызывает check(SBT != nullptr)
3444 Если (Bypass())
3446   Вызывает GetComputeContext().RHIRayTraceDispatch(GetRHIRayTracingPipelineState(Pipeline), RayGenShader, SBT, GlobalResourceBindings, Width, Height)
3448 Иначе
3450   Вызывает ALLOC_COMMAND(FRHICommandRayTraceDispatch)(Pipeline, RayGenShader, SBT, GlobalResourceBindings, Width, Height)
```

<a id="sym-1516101"></a>

## FRHIComputeCommandList::RayTraceDispatch

Source/Runtime/RHI/Public/RHICommandList.h, строка 3458 · prototype

```
void FRHIComputeCommandList::RayTraceDispatch(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,FRHIBatchedShaderParameters & GlobalResourceBindings,uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514119)

Комментарий исходника

```
Compatibility adaptor that operates on the new FRHIBatchedShaderParameters instead of legacy FRayTracingShaderBindings (planned for deprecation).
This will become the default native code path in a future UE version.
```

<a id="sym-1516102"></a>

## FRHIComputeCommandList::RayTraceDispatchIndirect

Source/Runtime/RHI/Public/RHICommandList.h, строка 3460 · function

```
void FRHIComputeCommandList::RayTraceDispatchIndirect(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 3460–3471

```
3462 Вызывает check(SBT != nullptr)
3463 Если (Bypass())
3465   Вызывает GetComputeContext().RHIRayTraceDispatchIndirect(GetRHIRayTracingPipelineState(Pipeline), RayGenShader, SBT, GlobalResourceBindings, ArgumentBuffer, ArgumentOffset)
3467 Иначе
3469   Вызывает ALLOC_COMMAND(FRHICommandRayTraceDispatch)(Pipeline, RayGenShader, SBT, GlobalResourceBindings, ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1516103"></a>

## FRHIComputeCommandList::RayTraceDispatchIndirect

Source/Runtime/RHI/Public/RHICommandList.h, строка 3477 · prototype

```
void FRHIComputeCommandList::RayTraceDispatchIndirect(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,FRHIBatchedShaderParameters & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514120)

Комментарий исходника

```
Compatibility adaptor that operates on the new FRHIBatchedShaderParameters instead of legacy FRayTracingShaderBindings (planned for deprecation).
This will become the default native code path in a future UE version.
```

<a id="sym-1516104"></a>

## FRHIComputeCommandList::ExecuteMultiIndirectClusterOperation

Source/Runtime/RHI/Public/RHICommandList.h, строка 3479 · function

```
void FRHIComputeCommandList::ExecuteMultiIndirectClusterOperation(const FRayTracingClusterOperationParams & Params)
```

AST · строки 3479–3490

```
3481 Если (Bypass())
3483   Вызывает GetComputeContext().RHIExecuteMultiIndirectClusterOperation(Params)
3485 Иначе
3487   Вызывает ALLOC_COMMAND(FRHICommandExecuteMultiIndirectClusterOperation)(Params)
3488   Вызывает RHIThreadFence(true)
```

<a id="sym-1516105"></a>

## FRHIComputeCommandList::BuildAccelerationStructure

Source/Runtime/RHI/Public/RHICommandList.h, строка 3492 · prototype

```
void FRHIComputeCommandList::BuildAccelerationStructure(FRHIRayTracingGeometry * Geometry)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514095)

<a id="sym-1516106"></a>

## FRHIComputeCommandList::BuildAccelerationStructures

Source/Runtime/RHI/Public/RHICommandList.h, строка 3493 · prototype

```
void FRHIComputeCommandList::BuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514096)

<a id="sym-1516107"></a>

## FRHIComputeCommandList::BuildAccelerationStructures

Source/Runtime/RHI/Public/RHICommandList.h, строка 3495 · function

```
void FRHIComputeCommandList::BuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

AST · строки 3495–3519

```
3497 Если (Bypass())
3499   Вызывает GetComputeContext().RHIBuildAccelerationStructures(Params, ScratchBufferRange)
3501 Иначе
3505   Объявляет — size_t DataSize = sizeof(FRayTracingGeometryBuildParams) * Params.Num();
3506   Объявляет — FRayTracingGeometryBuildParams* InlineParams = (FRayTracingGeometryBuildParams*) Alloc(DataSize, alignof(FRayTracingGeometryBuildParams));
3507   Вызывает FMemory::Memcpy(InlineParams, Params.GetData(), DataSize)
3508   Цикл — for (int32 i=0; i<Params.Num(); ++i)
3510     Если (Params[i].Segments.Num())
3512       Записывает в InlineParams[i].Segments значение AllocArray(Params[i].Segments)
3515   Вызывает ALLOC_COMMAND(FRHICommandBuildAccelerationStructures)(MakeArrayView(InlineParams, Params.Num()), ScratchBufferRange)
3517   Вызывает RHIThreadFence(true)
```

<a id="sym-1516108"></a>

## FRHIComputeCommandList::BuildAccelerationStructure

Source/Runtime/RHI/Public/RHICommandList.h, строка 3521 · function

```
void FRHIComputeCommandList::BuildAccelerationStructure(const FRayTracingSceneBuildParams & SceneBuildParams)
```

AST · строки 3521–3524

```
3523 Вызывает BuildAccelerationStructures(MakeConstArrayView(&SceneBuildParams, 1))
```

<a id="sym-1516109"></a>

## FRHIComputeCommandList::BuildAccelerationStructures

Source/Runtime/RHI/Public/RHICommandList.h, строка 3526 · function

```
void FRHIComputeCommandList::BuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

AST · строки 3526–3558

```
3528 Если (Bypass())
3530   Вызывает GetComputeContext().RHIBuildAccelerationStructures(Params)
3532 Иначе
3536   Объявляет — size_t DataSize = sizeof(FRayTracingSceneBuildParams) * Params.Num();
3537   Объявляет — FRayTracingSceneBuildParams* InlineParams = (FRayTracingSceneBuildParams*)Alloc(DataSize, alignof(FRayTracingSceneBuildParams));
3538   Вызывает FMemory::Memcpy(InlineParams, Params.GetData(), DataSize)
3539   Цикл — for (int32 Index = 0; Index < Params.Num(); ++Index)
3541     Если (Params[Index].ReferencedGeometries.Num())
3543       Записывает в InlineParams[Index].ReferencedGeometries значение AllocArray(Params[Index].ReferencedGeometries)
3546     Если (Params[Index].ReferencedBuffers.Num())
3548       Записывает в InlineParams[Index].ReferencedBuffers значение AllocArray(Params[Index].ReferencedBuffers)
3552   Вызывает ALLOC_COMMAND(FRHICommandBuildSceneAccelerationStructures)(MakeConstArrayView(InlineParams, Params.Num()))
3556   Вызывает RHIThreadFence(true)
```

<a id="sym-1516110"></a>

## FRHIComputeCommandList::BindAccelerationStructureMemory

Source/Runtime/RHI/Public/RHICommandList.h, строка 3560 · function

```
void FRHIComputeCommandList::BindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

AST · строки 3560–3574

```
3562 Если (Bypass())
3564   Вызывает GetComputeContext().RHIBindAccelerationStructureMemory(Scene, Buffer, BufferOffset)
3566 Иначе
3568   Вызывает ALLOC_COMMAND(FRHICommandBindAccelerationStructureMemory)(Scene, Buffer, BufferOffset)
3572   Вызывает RHIThreadFence(true)
```

<a id="sym-1516111"></a>

## FRHIComputeCommandList::PostExternalCommandsReset

Source/Runtime/RHI/Public/RHICommandList.h, строка 3576 · function

```
void FRHIComputeCommandList::PostExternalCommandsReset()
```

AST · строки 3576–3584

```
3578 Если (Bypass())
3580   Вызывает GetContext().RHIPostExternalCommandsReset()
3581   Завершает вызов без значения
3583 Вызывает ALLOC_COMMAND(FRHICommandPostExternalCommandsReset)()
```

<a id="sym-1516112"></a>

## FRHICommandSetShaderParameters::Execute

Source/Runtime/RHI/Public/RHICommandList.h, строка 3587 · prototype

```
RHI_EXECUTE_API void FRHICommandSetShaderParameters::Execute(FRHICommandListBase & CmdList)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1517.md#sym-1516378) · [вариант 2](symbols-1517.md#sym-1516379)

<a id="sym-1516113"></a>

## FRHICommandSetShaderUnbinds::Execute

Source/Runtime/RHI/Public/RHICommandList.h, строка 3588 · prototype

```
RHI_EXECUTE_API void FRHICommandSetShaderUnbinds::Execute(FRHICommandListBase & CmdList)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1517.md#sym-1516380) · [вариант 2](symbols-1517.md#sym-1516381)

<a id="sym-1516114"></a>

## FRHICommandList::OnBoundShaderChanged

Source/Runtime/RHI/Public/RHICommandList.h, строка 3595 · function

```
void FRHICommandList::OnBoundShaderChanged(const FBoundShaderStateInput & InBoundShaderStateInput)
```

Выполняет присваивание PersistentState.BoundShaderInput из InBoundShaderStateInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3595–3598

```
3597 Записывает в PersistentState.BoundShaderInput значение InBoundShaderStateInput
```

<a id="sym-1516115"></a>

## FRHICommandList::FRHICommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 3600 · function

```
FRHICommandList::FRHICommandList(FRHIGPUMask GPUMask,bool bImmediate)
```

AST · строки 3600–3602

```
3601 Инициализирует — : FRHIComputeCommandList(GPUMask, bImmediate)
3602 Пустое тело функции.
```

<a id="sym-1516116"></a>

## FRHICommandList::Get

Source/Runtime/RHI/Public/RHICommandList.h, строка 3605 · function

```
FRHICommandList & FRHICommandList::Get(FRHICommandListBase & RHICmdList)
```

Границы Ctags · строки 3605–3608

```
3607 Возвращает static_cast<FRHICommandList&>(RHICmdList)
```

<a id="sym-1516117"></a>

## FRHICommandList::FRHICommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 3610 · function

```
FRHICommandList::FRHICommandList(FRHIGPUMask GPUMask=FRHIGPUMask::All ())
```

AST · строки 3610–3612

```
3611 Инициализирует — : FRHIComputeCommandList(GPUMask)
3612 Пустое тело функции.
```

<a id="sym-1516118"></a>

## FRHICommandList::FRHICommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 3614 · function

```
FRHICommandList::FRHICommandList(FRHICommandListBase && Other)
```

AST · строки 3614–3616

```
3615 Инициализирует — : FRHIComputeCommandList(MoveTemp(Other))
3616 Пустое тело функции.
```

<a id="sym-1516119"></a>

## FRHICommandList::GetBoundVertexShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 3618 · function

```
FRHIVertexShader * FRHICommandList::GetBoundVertexShader() const
```

AST · строки 3618–3618

```
3618 Возвращает PersistentState.BoundShaderInput.VertexShaderRHI
```

<a id="sym-1516120"></a>

## FRHICommandList::GetBoundMeshShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 3619 · function

```
FRHIMeshShader * FRHICommandList::GetBoundMeshShader() const
```

Возвращает результат PersistentState.BoundShaderInput.GetMeshShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3619–3619

```
3619 Возвращает PersistentState.BoundShaderInput.GetMeshShader()
```

<a id="sym-1516121"></a>

## FRHICommandList::GetBoundAmplificationShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 3620 · function

```
FRHIAmplificationShader * FRHICommandList::GetBoundAmplificationShader() const
```

Возвращает результат PersistentState.BoundShaderInput.GetAmplificationShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3620–3620

```
3620 Возвращает PersistentState.BoundShaderInput.GetAmplificationShader()
```

<a id="sym-1516122"></a>

## FRHICommandList::GetBoundPixelShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 3621 · function

```
FRHIPixelShader * FRHICommandList::GetBoundPixelShader() const
```

AST · строки 3621–3621

```
3621 Возвращает PersistentState.BoundShaderInput.PixelShaderRHI
```

<a id="sym-1516123"></a>

## FRHICommandList::GetBoundGeometryShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 3622 · function

```
FRHIGeometryShader * FRHICommandList::GetBoundGeometryShader() const
```

Возвращает результат PersistentState.BoundShaderInput.GetGeometryShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3622–3622

```
3622 Возвращает PersistentState.BoundShaderInput.GetGeometryShader()
```

<a id="sym-1516124"></a>

## FRHICommandList::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 3625 · function

```
void FRHICommandList::EnqueueLambda(EThreadFence ThreadFence,const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 3625–3640

```
3627 Если (IsBottomOfPipe())
3629   Вызывает Lambda(*this)
3631 Иначе
3633   Вызывает ALLOC_COMMAND(TRHILambdaCommand<FRHICommandList, LAMBDA>)(Forward<LAMBDA>(Lambda), LambdaName)
3635   Если (ThreadFence == EThreadFence::Enabled)
3637     Вызывает RHIThreadFence(true)
```

<a id="sym-1516125"></a>

## FRHICommandList::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 3643 · function

```
void FRHICommandList::EnqueueLambda(const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 3643–3646

```
3645 Вызывает FRHICommandList::EnqueueLambda(EThreadFence::Disabled, LambdaName, Forward<LAMBDA>(Lambda))
```

<a id="sym-1516126"></a>

## FRHICommandList::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 3649 · function

```
void FRHICommandList::EnqueueLambda(LAMBDA && Lambda)
```

AST · строки 3649–3652

```
3651 Вызывает FRHICommandList::EnqueueLambda(TEXT("TRHILambdaCommand"), Forward<LAMBDA>(Lambda))
```

<a id="sym-1516127"></a>

## FRHICommandList::SetShaderParameters

Source/Runtime/RHI/Public/RHICommandList.h, строка 3656 · function

```
void FRHICommandList::SetShaderParameters(FRHIGraphicsShader * InShader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 3656–3679

```
3664 Вызывает ValidateBoundShader(InShader)
3666 Если (Bypass())
3668   Вызывает GetContext().RHISetShaderParameters(InShader, InParametersData, InParameters, InResourceParameters, InBindlessParameters)
3669   Завершает вызов без значения
3672 Вызывает ALLOC_COMMAND(FRHICommandSetShaderParameters<FRHIGraphicsShader>)( InShader , AllocArray(InParametersData) , AllocArray(InParameters) , AllocArray(InResourceParameters) , AllocArray(InBindlessParameters) )
```

<a id="sym-1516128"></a>

## FRHICommandList::SetBatchedShaderParameters

Source/Runtime/RHI/Public/RHICommandList.h, строка 3683 · function

```
void FRHICommandList::SetBatchedShaderParameters(FRHIGraphicsShader * InShader,FRHIBatchedShaderParameters & InBatchedParameters)
```

AST с фрагментами · строки 3683–3702

```
3685 Если (InBatchedParameters.HasParameters())
3687   Операция — ON_SCOPE_EXIT { InBatchedParameters.Reset(); }
3692   Если (Bypass())
3694     Вызывает GetContext().RHISetShaderParameters(InShader, InBatchedParameters.ParametersData, InBatchedParameters.Parameters, InBatchedParameters.ResourceParameters, InBatchedParameters.BindlessParameters)
3695     Завершает вызов без значения
3698   Вызывает ValidateBoundShader(InShader)
3699   Вызывает ValidateShaderParameters(InBatchedParameters)
3700   Вызывает ALLOC_COMMAND(FRHICommandSetShaderParameters<FRHIGraphicsShader>)(InShader, InBatchedParameters.ParametersData, InBatchedParameters.Parameters, InBatchedParameters.ResourceParameters, InBatchedParameters.BindlessParameters)
```

<a id="sym-1516129"></a>

## FRHICommandList::SetShaderUnbinds

Source/Runtime/RHI/Public/RHICommandList.h, строка 3706 · function

```
void FRHICommandList::SetShaderUnbinds(FRHIGraphicsShader * InShader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 3706–3720

```
3708 Если (NeedsShaderUnbinds())
3710   Вызывает ValidateBoundShader(InShader)
3712   Если (Bypass())
3714     Вызывает GetContext().RHISetShaderUnbinds(InShader, InUnbinds)
3715     Завершает вызов без значения
3718   Вызывает ALLOC_COMMAND(FRHICommandSetShaderUnbinds<FRHIGraphicsShader>)(InShader, AllocArray(InUnbinds))
```

<a id="sym-1516130"></a>

## FRHICommandList::SetBatchedShaderUnbinds

Source/Runtime/RHI/Public/RHICommandList.h, строка 3724 · function

```
void FRHICommandList::SetBatchedShaderUnbinds(FRHIGraphicsShader * InShader,FRHIBatchedShaderUnbinds & InBatchedUnbinds)
```

AST · строки 3724–3732

```
3726 Если (InBatchedUnbinds.HasParameters())
3728   Вызывает SetShaderUnbinds(InShader, InBatchedUnbinds.Unbinds)
3730   Вызывает InBatchedUnbinds.Reset()
```

<a id="sym-1516131"></a>

## FRHICommandList::SetBlendFactor

Source/Runtime/RHI/Public/RHICommandList.h, строка 3734 · function

```
void FRHICommandList::SetBlendFactor(const FLinearColor & BlendFactor=FLinearColor::White)
```

AST · строки 3734–3743

```
3737 Если (Bypass())
3739   Вызывает GetContext().RHISetBlendFactor(BlendFactor)
3740   Завершает вызов без значения
3742 Вызывает ALLOC_COMMAND(FRHICommandSetBlendFactor)(BlendFactor)
```

<a id="sym-1516132"></a>

## FRHICommandList::DrawPrimitive

Source/Runtime/RHI/Public/RHICommandList.h, строка 3745 · function

```
void FRHICommandList::DrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 3745–3754

```
3748 Если (Bypass())
3750   Вызывает GetContext().RHIDrawPrimitive(BaseVertexIndex, NumPrimitives, NumInstances)
3751   Завершает вызов без значения
3753 Вызывает ALLOC_COMMAND(FRHICommandDrawPrimitive)(BaseVertexIndex, NumPrimitives, NumInstances)
```

<a id="sym-1516133"></a>

## FRHICommandList::DrawIndexedPrimitive

Source/Runtime/RHI/Public/RHICommandList.h, строка 3756 · function

```
void FRHICommandList::DrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 3756–3765

```
3759 Если (Bypass())
3761   Вызывает GetContext().RHIDrawIndexedPrimitive(IndexBuffer, BaseVertexIndex, FirstInstance, NumVertices, StartIndex, NumPrimitives, NumInstances)
3762   Завершает вызов без значения
3764 Вызывает ALLOC_COMMAND(FRHICommandDrawIndexedPrimitive)(IndexBuffer, BaseVertexIndex, FirstInstance, NumVertices, StartIndex, NumPrimitives, NumInstances)
```

<a id="sym-1516134"></a>

## FRHICommandList::SetStreamSource

Source/Runtime/RHI/Public/RHICommandList.h, строка 3767 · function

```
void FRHICommandList::SetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

AST · строки 3767–3775

```
3769 Если (Bypass())
3771   Вызывает GetContext().RHISetStreamSource(StreamIndex, VertexBuffer, Offset)
3772   Завершает вызов без значения
3774 Вызывает ALLOC_COMMAND(FRHICommandSetStreamSource)(StreamIndex, VertexBuffer, Offset)
```

<a id="sym-1516135"></a>

## FRHICommandList::SetStreamSourceSlot

Source/Runtime/RHI/Public/RHICommandList.h, строка 3777 · function

```
void FRHICommandList::SetStreamSourceSlot(uint32 StreamIndex,FRHIStreamSourceSlot * StreamSourceSlot,uint32 Offset)
```

AST · строки 3777–3784

```
3779 Вызывает EnqueueLambda([StreamIndex, StreamSourceSlot, Offset] (FRHICommandListBase& RHICmdList) { FRHICommandSetStreamSource Command(StreamIndex, StreamSourceSlot ? StreamSourceSlot->Buffer : nullptr, Offset); Command.Execute(RHICmdList); })
```

<a id="sym-1516136"></a>

## FRHICommandList::SetStreamSourceSlot::__anonb4c181ac0802

Source/Runtime/RHI/Public/RHICommandList.h, строка 3780 · function

```
FRHICommandList::SetStreamSourceSlot::__anonb4c181ac0802(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 3780–3783

```
3779 Захват лямбды — [StreamIndex, StreamSourceSlot, Offset]
3781 Объявляет — FRHICommandSetStreamSource Command(StreamIndex, StreamSourceSlot ? StreamSourceSlot->Buffer : nullptr, Offset);
3782 Вызывает Command.Execute(RHICmdList)
```

<a id="sym-1516137"></a>

## FRHICommandList::SetStencilRef

Source/Runtime/RHI/Public/RHICommandList.h, строка 3786 · function

```
void FRHICommandList::SetStencilRef(uint32 StencilRef)
```

AST · строки 3786–3796

```
3789 Если (Bypass())
3791   Вызывает GetContext().RHISetStencilRef(StencilRef)
3792   Завершает вызов без значения
3795 Вызывает ALLOC_COMMAND(FRHICommandSetStencilRef)(StencilRef)
```

<a id="sym-1516138"></a>

## FRHICommandList::SetViewport

Source/Runtime/RHI/Public/RHICommandList.h, строка 3798 · function

```
void FRHICommandList::SetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

AST · строки 3798–3807

```
3801 Если (Bypass())
3803   Вызывает GetContext().RHISetViewport(MinX, MinY, MinZ, MaxX, MaxY, MaxZ)
3804   Завершает вызов без значения
3806 Вызывает ALLOC_COMMAND(FRHICommandSetViewport)(MinX, MinY, MinZ, MaxX, MaxY, MaxZ)
```

<a id="sym-1516139"></a>

## FRHICommandList::SetStereoViewport

Source/Runtime/RHI/Public/RHICommandList.h, строка 3809 · function

```
void FRHICommandList::SetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

AST · строки 3809–3818

```
3812 Если (Bypass())
3814   Вызывает GetContext().RHISetStereoViewport(LeftMinX, RightMinX, LeftMinY, RightMinY, MinZ, LeftMaxX, RightMaxX, LeftMaxY, RightMaxY, MaxZ)
3815   Завершает вызов без значения
3817 Вызывает ALLOC_COMMAND(FRHICommandSetStereoViewport)(LeftMinX, RightMinX, LeftMinY, RightMinY, MinZ, LeftMaxX, RightMaxX, LeftMaxY, RightMaxY, MaxZ)
```

<a id="sym-1516140"></a>

## FRHICommandList::SetScissorRect

Source/Runtime/RHI/Public/RHICommandList.h, строка 3820 · function

```
void FRHICommandList::SetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

AST · строки 3820–3829

```
3823 Если (Bypass())
3825   Вызывает GetContext().RHISetScissorRect(bEnable, MinX, MinY, MaxX, MaxY)
3826   Завершает вызов без значения
3828 Вызывает ALLOC_COMMAND(FRHICommandSetScissorRect)(bEnable, MinX, MinY, MaxX, MaxY)
```

<a id="sym-1516141"></a>

## FRHICommandList::ApplyCachedRenderTargets

Source/Runtime/RHI/Public/RHICommandList.h, строка 3831 · function

```
void FRHICommandList::ApplyCachedRenderTargets(FGraphicsPipelineStateInitializer & GraphicsPSOInit)
```

AST · строки 3831–3881

```
3835 Записывает в GraphicsPSOInit.RenderTargetsEnabled значение PersistentState.CachedNumSimultanousRenderTargets
3837 Цикл — for (uint32 i = 0; i < GraphicsPSOInit.RenderTargetsEnabled; ++i)
3839   Если (PersistentState.CachedRenderTargets[i].Texture)
3841     Записывает в GraphicsPSOInit.RenderTargetFormats[i] значение UE_PIXELFORMAT_TO_UINT8(PersistentState.CachedRenderTargets[i].Texture->GetFormat())
3842     Записывает в GraphicsPSOInit.RenderTargetFlags[i] значение PersistentState.CachedRenderTargets[i].Texture->GetFlags()
3844   Иначе
3846     Записывает в GraphicsPSOInit.RenderTargetFormats[i] значение PF_Unknown
3849   Если (GraphicsPSOInit.RenderTargetFormats[i] != PF_Unknown)
3851     Записывает в GraphicsPSOInit.NumSamples значение static_cast<uint16>(PersistentState.CachedRenderTargets[i].Texture->GetNumSamples())
3855 Если (PersistentState.CachedDepthStencilTarget.Texture)
3857   Записывает в GraphicsPSOInit.DepthStencilTargetFormat значение PersistentState.CachedDepthStencilTarget.Texture->GetFormat()
3858   Записывает в GraphicsPSOInit.DepthStencilTargetFlag значение PersistentState.CachedDepthStencilTarget.Texture->GetFlags()
3859   Объявляет — const FRHITexture* TextureArray = PersistentState.CachedDepthStencilTarget.Texture->GetTexture2DArray();
3861 Иначе
3863   Записывает в GraphicsPSOInit.DepthStencilTargetFormat значение PF_Unknown
3866 Записывает в GraphicsPSOInit.DepthTargetLoadAction значение PersistentState.CachedDepthStencilTarget.DepthLoadAction
3867 Записывает в GraphicsPSOInit.DepthTargetStoreAction значение PersistentState.CachedDepthStencilTarget.DepthStoreAction
3868 Записывает в GraphicsPSOInit.StencilTargetLoadAction значение PersistentState.CachedDepthStencilTarget.StencilLoadAction
3869 Записывает в GraphicsPSOInit.StencilTargetStoreAction значение PersistentState.CachedDepthStencilTarget.GetStencilStoreAction()
3870 Записывает в GraphicsPSOInit.DepthStencilAccess значение PersistentState.CachedDepthStencilTarget.GetDepthStencilAccess()
3872 Если (GraphicsPSOInit.DepthStencilTargetFormat != PF_Unknown)
3874   Записывает в GraphicsPSOInit.NumSamples значение static_cast<uint16>(PersistentState.CachedDepthStencilTarget.Texture->GetNumSamples())
3877 Записывает в GraphicsPSOInit.SubpassHint значение PersistentState.SubpassHint
3878 Записывает в GraphicsPSOInit.SubpassIndex значение PersistentState.SubpassIndex
3879 Записывает в GraphicsPSOInit.MultiViewCount значение PersistentState.MultiViewCount
3880 Записывает в GraphicsPSOInit.bHasFragmentDensityAttachment значение PersistentState.bHasFragmentDensityAttachment
```

<a id="sym-1516142"></a>

## FRHICommandList::SetGraphicsPipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 3883 · function

```
void FRHICommandList::SetGraphicsPipelineState(class FGraphicsPipelineState * GraphicsPipelineState,const FBoundShaderStateInput & ShaderInput,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 3883–3894

```
3886 Вызывает OnBoundShaderChanged(ShaderInput)
3887 Если (Bypass())
3889   Объявляет — FRHIGraphicsPipelineState* RHIGraphicsPipelineState = ExecuteSetGraphicsPipelineState(GraphicsPipelineState);
3890   Вызывает GetContext().RHISetGraphicsPipelineState(RHIGraphicsPipelineState, StencilRef, bApplyAdditionalState)
3891   Завершает вызов без значения
3893 Вызывает ALLOC_COMMAND(FRHICommandSetGraphicsPipelineState)(GraphicsPipelineState, StencilRef, bApplyAdditionalState)
```

<a id="sym-1516143"></a>

## FRHICommandList::SetGraphicsPipelineState

Source/Runtime/RHI/Public/RHICommandList.h, строка 3897 · function

```
void FRHICommandList::SetGraphicsPipelineState(const FGraphicsPipelineStateInitializer & PsoInit,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 3897–3907

```
3900 Вызывает OnBoundShaderChanged(PsoInit.BoundShaderState)
3901 Если (Bypass())
3903   Вызывает GetContext().RHISetGraphicsPipelineState(PsoInit, StencilRef, bApplyAdditionalState)
3904   Завершает вызов без значения
3906 Вызывает ALLOC_COMMAND(FRHICommandSetGraphicsPipelineStateFromInitializer)(PsoInit, StencilRef, bApplyAdditionalState)
```

<a id="sym-1516144"></a>

## FRHICommandList::DrawPrimitiveIndirect

Source/Runtime/RHI/Public/RHICommandList.h, строка 3910 · function

```
void FRHICommandList::DrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 3910–3919

```
3913 Если (Bypass())
3915   Вызывает GetContext().RHIDrawPrimitiveIndirect(ArgumentBuffer, ArgumentOffset)
3916   Завершает вызов без значения
3918 Вызывает ALLOC_COMMAND(FRHICommandDrawPrimitiveIndirect)(ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1516145"></a>

## FRHICommandList::DrawIndexedPrimitiveIndirect

Source/Runtime/RHI/Public/RHICommandList.h, строка 3921 · function

```
void FRHICommandList::DrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentsBuffer,uint32 ArgumentOffset)
```

AST · строки 3921–3930

```
3924 Если (Bypass())
3926   Вызывает GetContext().RHIDrawIndexedPrimitiveIndirect(IndexBuffer, ArgumentsBuffer, ArgumentOffset)
3927   Завершает вызов без значения
3929 Вызывает ALLOC_COMMAND(FRHICommandDrawIndexedPrimitiveIndirect)(IndexBuffer, ArgumentsBuffer, ArgumentOffset)
```

<a id="sym-1516146"></a>

## FRHICommandList::MultiDrawIndexedPrimitiveIndirect

Source/Runtime/RHI/Public/RHICommandList.h, строка 3932 · function

```
void FRHICommandList::MultiDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentsBuffer,uint32 ArgumentOffset,FRHIBuffer * CountBuffer,uint32 CountBufferOffset,uint32 MaxDrawArguments)
```

AST · строки 3932–3941

```
3935 Если (Bypass())
3937   Вызывает GetContext().RHIMultiDrawIndexedPrimitiveIndirect(IndexBuffer, ArgumentsBuffer, ArgumentOffset, CountBuffer, CountBufferOffset, MaxDrawArguments)
3938   Завершает вызов без значения
3940 Вызывает ALLOC_COMMAND(FRHICommandMultiDrawIndexedPrimitiveIndirect)(IndexBuffer, ArgumentsBuffer, ArgumentOffset, CountBuffer, CountBufferOffset, MaxDrawArguments)
```

<a id="sym-1516147"></a>

## FRHICommandList::DispatchMeshShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 3943 · function

```
void FRHICommandList::DispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 3943–3951

```
3945 Если (Bypass())
3947   Вызывает GetContext().RHIDispatchMeshShader(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
3948   Завершает вызов без значения
3950 Вызывает ALLOC_COMMAND(FRHICommandDispatchMeshShader)(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
```

<a id="sym-1516148"></a>

## FRHICommandList::DispatchIndirectMeshShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 3953 · function

```
void FRHICommandList::DispatchIndirectMeshShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 3953–3961

```
3955 Если (Bypass())
3957   Вызывает GetContext().RHIDispatchIndirectMeshShader(ArgumentBuffer, ArgumentOffset)
3958   Завершает вызов без значения
3960 Вызывает ALLOC_COMMAND(FRHICommandDispatchIndirectMeshShader)(ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1516149"></a>

## FRHICommandList::SetDepthBounds

Source/Runtime/RHI/Public/RHICommandList.h, строка 3963 · function

```
void FRHICommandList::SetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 3963–3972

```
3966 Если (Bypass())
3968   Вызывает GetContext().RHISetDepthBounds(MinDepth, MaxDepth)
3969   Завершает вызов без значения
3971 Вызывает ALLOC_COMMAND(FRHICommandSetDepthBounds)(MinDepth, MaxDepth)
```

<a id="sym-1516150"></a>

## FRHICommandList::GpuHangCommandListCorruption

Source/Runtime/RHI/Public/RHICommandList.h, строка 3974 · function

```
void FRHICommandList::GpuHangCommandListCorruption()
```

AST · строки 3974–3982

```
3976 Если (Bypass())
3978   Вызывает GetContext().RHIGpuHangCommandListCorruption()
3979   Завершает вызов без значения
3981 Вызывает ALLOC_COMMAND(FRHIGpuHangCommandListCorruption)()
```

<a id="sym-1516151"></a>

## FRHICommandList::SetShadingRate

Source/Runtime/RHI/Public/RHICommandList.h, строка 3984 · function

```
void FRHICommandList::SetShadingRate(EVRSShadingRate ShadingRate,EVRSRateCombiner Combiner)
```

AST · строки 3984–3994

```
3986 Ветка препроцессора — #if PLATFORM_SUPPORTS_VARIABLE_RATE_SHADING
3987   Если (Bypass())
3989     Вызывает GetContext().RHISetShadingRate(ShadingRate, Combiner)
3990     Завершает вызов без значения
3992   Вызывает ALLOC_COMMAND(FRHICommandSetShadingRate)(ShadingRate, Combiner)
```

<a id="sym-1516152"></a>

## FRHICommandList::CopyTexture

Source/Runtime/RHI/Public/RHICommandList.h, строка 3996 · function

```
void FRHICommandList::CopyTexture(FRHITexture * SourceTextureRHI,FRHITexture * DestTextureRHI,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 3996–4008

```
3998 Вызывает check(SourceTextureRHI && DestTextureRHI)
3999 Вызывает check(SourceTextureRHI != DestTextureRHI)
4000 Вызывает check(IsOutsideRenderPass())
4002 Если (Bypass())
4004   Вызывает GetContext().RHICopyTexture(SourceTextureRHI, DestTextureRHI, CopyInfo)
4005   Завершает вызов без значения
4007 Вызывает ALLOC_COMMAND(FRHICommandCopyTexture)(SourceTextureRHI, DestTextureRHI, CopyInfo)
```

<a id="sym-1516153"></a>

## FRHICommandList::ResummarizeHTile

Source/Runtime/RHI/Public/RHICommandList.h, строка 4010 · function

```
void FRHICommandList::ResummarizeHTile(FRHITexture * DepthTexture)
```

AST · строки 4010–4018

```
4012 Если (Bypass())
4014   Вызывает GetContext().RHIResummarizeHTile(DepthTexture)
4015   Завершает вызов без значения
4017 Вызывает ALLOC_COMMAND(FRHICommandResummarizeHTile)(DepthTexture)
```

<a id="sym-1516154"></a>

## FRHICommandList::BeginRenderQuery

Source/Runtime/RHI/Public/RHICommandList.h, строка 4020 · function

```
void FRHICommandList::BeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

Передаёт управление GDynamicRHI->RHIBeginRenderQuery_TopOfPipe с аргументами *this, RenderQuery. Сам вызов записан как отдельная инструкция.

AST · строки 4020–4023

```
4022 Вызывает GDynamicRHI->RHIBeginRenderQuery_TopOfPipe(*this, RenderQuery)
```

<a id="sym-1516155"></a>

## FRHICommandList::EndRenderQuery

Source/Runtime/RHI/Public/RHICommandList.h, строка 4025 · function

```
void FRHICommandList::EndRenderQuery(FRHIRenderQuery * RenderQuery)
```

Передаёт управление GDynamicRHI->RHIEndRenderQuery_TopOfPipe с аргументами *this, RenderQuery. Сам вызов записан как отдельная инструкция.

AST · строки 4025–4028

```
4027 Вызывает GDynamicRHI->RHIEndRenderQuery_TopOfPipe(*this, RenderQuery)
```

<a id="sym-1516156"></a>

## FRHICommandList::BeginRenderPass

Source/Runtime/RHI/Public/RHICommandList.h, строка 4030 · function

```
void FRHICommandList::BeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * Name)
```

AST · строки 4030–4060

```
4032 Вызывает check(!IsInsideRenderPass())
4033 Вызывает check(!IsInsideComputePass())
4035 Вызывает InInfo.Validate()
4037 Если (Bypass())
4039   Вызывает GetContext().RHIBeginRenderPass(InInfo, Name)
4041 Иначе
4044   Объявляет — FRHIRenderPassInfo* InfoCopy = (FRHIRenderPassInfo*)Alloc(sizeof(FRHIRenderPassInfo), alignof(FRHIRenderPassInfo));
4045   Вызывает FMemory::Memcpy(InfoCopy, &InInfo, sizeof(InInfo))
4047   Объявляет — TCHAR* NameCopy = AllocString(Name);
4048   Вызывает ALLOC_COMMAND(FRHICommandBeginRenderPass)(*InfoCopy, NameCopy)
4051 Вызывает CacheActiveRenderTargets(InInfo)
4052 Вызывает ResetSubpass(InInfo.SubpassHint)
4053 Записывает в PersistentState.bInsideRenderPass значение true
4055 Если (InInfo.NumOcclusionQueries)
4057   Записывает в PersistentState.bInsideOcclusionQueryBatch значение true
4058   Вызывает GDynamicRHI->RHIBeginRenderQueryBatch_TopOfPipe(*this, RQT_Occlusion)
```

<a id="sym-1516157"></a>

## FRHICommandList::EndRenderPass

Source/Runtime/RHI/Public/RHICommandList.h, строка 4062 · function

```
void FRHICommandList::EndRenderPass()
```

AST · строки 4062–4083

```
4064 Вызывает check(IsInsideRenderPass())
4065 Вызывает check(!IsInsideComputePass())
4067 Если (PersistentState.bInsideOcclusionQueryBatch)
4069   Вызывает GDynamicRHI->RHIEndRenderQueryBatch_TopOfPipe(*this, RQT_Occlusion)
4070   Записывает в PersistentState.bInsideOcclusionQueryBatch значение false
4073 Если (Bypass())
4075   Вызывает GetContext().RHIEndRenderPass()
4077 Иначе
4079   Вызывает ALLOC_COMMAND(FRHICommandEndRenderPass)()
4081 Записывает в PersistentState.bInsideRenderPass значение false
4082 Вызывает ResetSubpass(ESubpassHint::None)
```

<a id="sym-1516158"></a>

## FRHICommandList::InsertParallelRenderPass

Source/Runtime/RHI/Public/RHICommandList.h, строка 4086 · function

```
void FRHICommandList::InsertParallelRenderPass(TSharedPtr<FRHIParallelRenderPassInfo> const & InInfo,TArray<FRHISubCommandList * > && SubCommandLists)
```

AST · строки 4086–4089

```
4088 Вызывает InsertParallelRenderPass_Base(InInfo, MoveTemp(SubCommandLists))
```

<a id="sym-1516159"></a>

## FRHICommandList::NextSubpass

Source/Runtime/RHI/Public/RHICommandList.h, строка 4091 · function

```
void FRHICommandList::NextSubpass()
```

AST · строки 4091–4103

```
4093 Вызывает check(IsInsideRenderPass())
4094 Если (Bypass())
4096   Вызывает GetContext().RHINextSubpass()
4098 Иначе
4100   Вызывает ALLOC_COMMAND(FRHICommandNextSubpass)()
4102 Вызывает IncrementSubpass()
```

<a id="sym-1516160"></a>

## FRHICommandList::CopyBufferRegion

Source/Runtime/RHI/Public/RHICommandList.h, строка 4105 · function

```
void FRHICommandList::CopyBufferRegion(FRHIBuffer * DestBuffer,uint64 DstOffset,FRHIBuffer * SourceBuffer,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 4105–4122

```
4108 Вызывает check(IsOutsideRenderPass())
4110 Вызывает RHI_BREADCRUMB_CHECK_SHIPPING(*this, SourceBuffer != DestBuffer)
4111 Вызывает RHI_BREADCRUMB_CHECK_SHIPPING(*this, DstOffset + NumBytes <= DestBuffer->GetSize())
4112 Вызывает RHI_BREADCRUMB_CHECK_SHIPPING(*this, SrcOffset + NumBytes <= SourceBuffer->GetSize())
4114 Если (Bypass())
4116   Вызывает GetContext().RHICopyBufferRegion(DestBuffer, DstOffset, SourceBuffer, SrcOffset, NumBytes)
4118 Иначе
4120   Вызывает ALLOC_COMMAND(FRHICommandCopyBufferRegion)(DestBuffer, DstOffset, SourceBuffer, SrcOffset, NumBytes)
```

<a id="sym-1516161"></a>

## FRHICommandList::CommitShaderBindingTable

Source/Runtime/RHI/Public/RHICommandList.h, строка 4126 · function

```
void FRHICommandList::CommitShaderBindingTable(FRHIShaderBindingTable * SBT)
```

AST · строки 4126–4130

```
4128 Вызывает checkf(!EnumHasAnyFlags(SBT->GetInitializer().ShaderBindingMode, ERayTracingShaderBindingMode::Inline), TEXT("Use CommitShaderBindingTable function which also provides the InlineBindingDataBuffer when SBT has inline binding mode set"))
4129 Вызывает CommitShaderBindingTable(SBT, nullptr)
```

<a id="sym-1516162"></a>

## FRHICommandList::CommitShaderBindingTable

Source/Runtime/RHI/Public/RHICommandList.h, строка 4132 · function

```
void FRHICommandList::CommitShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIBuffer * InlineBindingDataBuffer)
```

AST · строки 4132–4146

```
4134 Если (Bypass())
4136   Вызывает GetContext().RHICommitShaderBindingTable(SBT, InlineBindingDataBuffer)
4138 Иначе
4140   Вызывает ALLOC_COMMAND(FRHICommandCommitShaderBindingTable)(SBT, InlineBindingDataBuffer)
4144   Вызывает RHIThreadFence(true)
```

<a id="sym-1516163"></a>

## FRHICommandList::ClearShaderBindingTable

Source/Runtime/RHI/Public/RHICommandList.h, строка 4149 · function

```
void FRHICommandList::ClearShaderBindingTable(FRHIShaderBindingTable * SBT)
```

AST · строки 4149–4151

```
4150 Пустое тело функции.
```

<a id="sym-1516164"></a>

## FRHICommandList::SetBindingsOnShaderBindingTable

Source/Runtime/RHI/Public/RHICommandList.h, строка 4153 · function

```
void FRHICommandList::SetBindingsOnShaderBindingTable(FRHIShaderBindingTable * SBT,FRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType,bool bCopyDataToInlineStorage=true)
```

AST · строки 4153–4207

```
4159 Если (Bypass())
4161   Вызывает GetContext().RHISetBindingsOnShaderBindingTable(SBT, GetRHIRayTracingPipelineState(Pipeline), NumBindings, Bindings, BindingType)
4163 Иначе
4165   Вызывает check(GetRHIRayTracingPipelineStateMaxLocalBindingDataSize(Pipeline) <= SBT->GetInitializer().LocalBindingDataSize)
4167   Объявляет — FRayTracingLocalShaderBindings* InlineBindings = nullptr;
4171   Если (bCopyDataToInlineStorage)
4173     Если (NumBindings)
4175       Объявляет — uint32 Size = sizeof(FRayTracingLocalShaderBindings) * NumBindings;
4176       Записывает в InlineBindings значение (FRayTracingLocalShaderBindings*)Alloc(Size, alignof(FRayTracingLocalShaderBindings))
4177       Вызывает FMemory::Memcpy(InlineBindings, Bindings, Size)
4180     Цикл — for (uint32 i = 0; i < NumBindings; ++i)
4182       Если (InlineBindings[i].NumUniformBuffers)
4184         Записывает в InlineBindings[i].UniformBuffers значение (FRHIUniformBuffer**)Alloc(sizeof(FRHIUniformBuffer*) * InlineBindings[i].NumUniformBuffers, alignof(FRHIUniformBuffer*))
4185         Цикл — for (uint32 Index = 0; Index < InlineBindings[i].NumUniformBuffers; ++Index)
4187           Записывает в InlineBindings[i].UniformBuffers[Index] значение Bindings[i].UniformBuffers[Index]
4191       Если (InlineBindings[i].LooseParameterDataSize)
4193         Записывает в InlineBindings[i].LooseParameterData значение (uint8*)Alloc(InlineBindings[i].LooseParameterDataSize, 16)
4194         Вызывает FMemory::Memcpy(InlineBindings[i].LooseParameterData, Bindings[i].LooseParameterData, InlineBindings[i].LooseParameterDataSize)
4198     Вызывает ALLOC_COMMAND(FRHICommandSetBindingsOnShaderBindingTable)(SBT, Pipeline, NumBindings, InlineBindings, BindingType)
4200   Иначе
4202     Вызывает ALLOC_COMMAND(FRHICommandSetBindingsOnShaderBindingTable)(SBT, Pipeline, NumBindings, Bindings, BindingType)
4205   Вызывает RHIThreadFence(true)
```

<a id="sym-1516165"></a>

## FRHICommandList::SetRayTracingHitGroups

Source/Runtime/RHI/Public/RHICommandList.h, строка 4209 · function

```
void FRHICommandList::SetRayTracingHitGroups(FRHIShaderBindingTable * SBT,FRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,bool bCopyDataToInlineStorage=true)
```

Передаёт управление SetBindingsOnShaderBindingTable с аргументами SBT, Pipeline, NumBindings, Bindings, ERayTracingBindingType::HitGroup, bCopyDataToInlineStorage. Сам вызов записан как отдельная инструкция.

AST · строки 4209–4215

```
4214 Вызывает SetBindingsOnShaderBindingTable(SBT, Pipeline, NumBindings, Bindings, ERayTracingBindingType::HitGroup, bCopyDataToInlineStorage)
```

<a id="sym-1516166"></a>

## FRHICommandList::SetRayTracingCallableShaders

Source/Runtime/RHI/Public/RHICommandList.h, строка 4217 · function

```
void FRHICommandList::SetRayTracingCallableShaders(FRHIShaderBindingTable * SBT,FRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,bool bCopyDataToInlineStorage=true)
```

Передаёт управление SetBindingsOnShaderBindingTable с аргументами SBT, Pipeline, NumBindings, Bindings, ERayTracingBindingType::CallableShader, bCopyDataToInlineStorage. Сам вызов записан как отдельная инструкция.

AST · строки 4217–4223

```
4222 Вызывает SetBindingsOnShaderBindingTable(SBT, Pipeline, NumBindings, Bindings, ERayTracingBindingType::CallableShader, bCopyDataToInlineStorage)
```

<a id="sym-1516167"></a>

## FRHICommandList::SetRayTracingMissShaders

Source/Runtime/RHI/Public/RHICommandList.h, строка 4225 · function

```
void FRHICommandList::SetRayTracingMissShaders(FRHIShaderBindingTable * SBT,FRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,bool bCopyDataToInlineStorage=true)
```

Передаёт управление SetBindingsOnShaderBindingTable с аргументами SBT, Pipeline, NumBindings, Bindings, ERayTracingBindingType::MissShader, bCopyDataToInlineStorage. Сам вызов записан как отдельная инструкция.

AST · строки 4225–4231

```
4230 Вызывает SetBindingsOnShaderBindingTable(SBT, Pipeline, NumBindings, Bindings, ERayTracingBindingType::MissShader, bCopyDataToInlineStorage)
```

<a id="sym-1516168"></a>

## FRHICommandList::SetRayTracingHitGroup

Source/Runtime/RHI/Public/RHICommandList.h, строка 4233 · function

```
void FRHICommandList::SetRayTracingHitGroup(FRHIShaderBindingTable * SBT,uint32 RecordIndex,FRHIRayTracingGeometry * Geometry,uint32 GeometrySegmentIndex,FRayTracingPipelineState * Pipeline,uint32 HitGroupIndex,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData)
```

AST · строки 4233–4268

```
4240 Вызывает check(NumUniformBuffers <= UINT16_MAX)
4241 Вызывает check(LooseParameterDataSize <= UINT16_MAX)
4243 Объявляет — FRayTracingLocalShaderBindings* InlineBindings = new(Alloc<FRayTracingLocalShaderBindings>()) FRayTracingLocalShaderBindings();
4244 Записывает в InlineBindings->RecordIndex значение RecordIndex
4245 Записывает в InlineBindings->Geometry значение Geometry
4246 Записывает в InlineBindings->SegmentIndex значение GeometrySegmentIndex
4247 Записывает в InlineBindings->ShaderIndexInPipeline значение HitGroupIndex
4248 Записывает в InlineBindings->UserData значение UserData
4249 Записывает в InlineBindings->NumUniformBuffers значение (uint16)NumUniformBuffers
4250 Записывает в InlineBindings->LooseParameterDataSize значение (uint16)LooseParameterDataSize
4252 Если (NumUniformBuffers)
4254   Записывает в InlineBindings->UniformBuffers значение (FRHIUniformBuffer**)Alloc(sizeof(FRHIUniformBuffer*) * NumUniformBuffers, alignof(FRHIUniformBuffer*))
4255   Цикл — for (uint32 Index = 0; Index < NumUniformBuffers; ++Index)
4257     Записывает в InlineBindings->UniformBuffers[Index] значение UniformBuffers[Index]
4261 Если (LooseParameterDataSize)
4263   Записывает в InlineBindings->LooseParameterData значение (uint8*)Alloc(LooseParameterDataSize, 16)
4264   Вызывает FMemory::Memcpy(InlineBindings->LooseParameterData, LooseParameterData, LooseParameterDataSize)
4267 Вызывает SetBindingsOnShaderBindingTable(SBT, Pipeline, 1, InlineBindings, ERayTracingBindingType::HitGroup, /*bCopyDataToInlineStorage*/ false)
```

<a id="sym-1516169"></a>

## FRHICommandList::SetDefaultRayTracingHitGroup

Source/Runtime/RHI/Public/RHICommandList.h, строка 4270 · function

```
void FRHICommandList::SetDefaultRayTracingHitGroup(FRHIShaderBindingTable * SBT,FRayTracingPipelineState * Pipeline,uint32 HitGroupIndex)
```

AST · строки 4270–4278

```
4273 Объявляет — FRayTracingLocalShaderBindings* InlineBindings = new(Alloc<FRayTracingLocalShaderBindings>()) FRayTracingLocalShaderBindings();
4274 Записывает в InlineBindings->ShaderIndexInPipeline значение HitGroupIndex
4275 Записывает в InlineBindings->RecordIndex значение 0
4277 Вызывает SetBindingsOnShaderBindingTable(SBT, Pipeline, 1, InlineBindings, ERayTracingBindingType::HitGroup, /*bCopyDataToInlineStorage*/ false)
```

<a id="sym-1516170"></a>

## FRHICommandList::SetRayTracingCallableShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 4280 · function

```
void FRHICommandList::SetRayTracingCallableShader(FRHIShaderBindingTable * SBT,uint32 RecordIndex,FRayTracingPipelineState * Pipeline,uint32 ShaderIndexInPipeline,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 UserData)
```

AST · строки 4280–4302

```
4286 Объявляет — FRayTracingLocalShaderBindings* InlineBindings = new(Alloc<FRayTracingLocalShaderBindings>()) FRayTracingLocalShaderBindings();
4287 Записывает в InlineBindings->RecordIndex значение RecordIndex
4288 Записывает в InlineBindings->ShaderIndexInPipeline значение ShaderIndexInPipeline
4289 Записывает в InlineBindings->UserData значение UserData
4290 Записывает в InlineBindings->NumUniformBuffers значение (uint16)NumUniformBuffers
4292 Если (NumUniformBuffers)
4294   Записывает в InlineBindings->UniformBuffers значение (FRHIUniformBuffer**)Alloc(sizeof(FRHIUniformBuffer*) * NumUniformBuffers, alignof(FRHIUniformBuffer*))
4295   Цикл — for (uint32 Index = 0; Index < NumUniformBuffers; ++Index)
4297     Записывает в InlineBindings->UniformBuffers[Index] значение UniformBuffers[Index]
4301 Вызывает SetBindingsOnShaderBindingTable(SBT, Pipeline, 1, InlineBindings, ERayTracingBindingType::CallableShader, /*bCopyDataToInlineStorage*/ false)
```

<a id="sym-1516171"></a>

## FRHICommandList::SetRayTracingMissShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 4304 · function

```
void FRHICommandList::SetRayTracingMissShader(FRHIShaderBindingTable * SBT,uint32 RecordIndex,FRayTracingPipelineState * Pipeline,uint32 ShaderIndexInPipeline,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 UserData)
```

AST · строки 4304–4327

```
4310 Объявляет — FRayTracingLocalShaderBindings* InlineBindings = new(Alloc<FRayTracingLocalShaderBindings>()) FRayTracingLocalShaderBindings();
4311 Записывает в InlineBindings->RecordIndex значение RecordIndex
4312 Записывает в InlineBindings->ShaderIndexInPipeline значение ShaderIndexInPipeline
4313 Записывает в InlineBindings->UserData значение UserData
4314 Записывает в InlineBindings->NumUniformBuffers значение (uint16)NumUniformBuffers
4316 Если (NumUniformBuffers)
4318   Вызывает checkSlow(UniformBuffers)
4319   Записывает в InlineBindings->UniformBuffers значение (FRHIUniformBuffer**)Alloc(sizeof(FRHIUniformBuffer*) * NumUniformBuffers, alignof(FRHIUniformBuffer*))
4320   Цикл — for (uint32 Index = 0; Index < NumUniformBuffers; ++Index)
4322     Записывает в InlineBindings->UniformBuffers[Index] значение UniformBuffers[Index]
4326 Вызывает SetBindingsOnShaderBindingTable(SBT, Pipeline, 1, InlineBindings, ERayTracingBindingType::MissShader, /*bCopyDataToInlineStorage*/ false)
```

<a id="sym-1516172"></a>

## FScopedRHIThreadStaller::FScopedRHIThreadStaller

Source/Runtime/RHI/Public/RHICommandList.h, строка 4345 · prototype

```
FScopedRHIThreadStaller::FScopedRHIThreadStaller()
```

Явное объявление · строки 4345–4345

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516173"></a>

## FScopedRHIThreadStaller::FScopedRHIThreadStaller

Source/Runtime/RHI/Public/RHICommandList.h, строка 4346 · prototype

```
FScopedRHIThreadStaller::FScopedRHIThreadStaller(class FRHICommandListImmediate & InImmed,bool bDoStall=true)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516343)

<a id="sym-1516174"></a>

## FScopedRHIThreadStaller::~FScopedRHIThreadStaller

Source/Runtime/RHI/Public/RHICommandList.h, строка 4347 · prototype

```
FScopedRHIThreadStaller::~FScopedRHIThreadStaller()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516344)

<a id="sym-1516175"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Public/RHICommandList.h, строка 4350 · prototype

```
ERHIAccess RHIGetDefaultResourceState(ETextureCreateFlags InUsage,bool bInHasInitialData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1516176"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Public/RHICommandList.h, строка 4351 · prototype

```
ERHIAccess RHIGetDefaultResourceState(EBufferUsageFlags InUsage,bool bInHasInitialData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1516177"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHICommandList.h, строка 4386 · prototype

```
ENUM_CLASS_FLAGS(ERHISubmitFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516178"></a>

## FRHICommandListImmediate::FRHICommandListImmediate

Source/Runtime/RHI/Public/RHICommandList.h, строка 4395 · function

```
FRHICommandListImmediate::FRHICommandListImmediate()
```

AST · строки 4395–4401

```
4396 Инициализирует — : FRHICommandList(FRHIGPUMask::All(), true)
4398 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
4399   Записывает в PersistentState.LocalBreadcrumb значение nullptr
```

<a id="sym-1516179"></a>

## FRHICommandListImmediate::~FRHICommandListImmediate

Source/Runtime/RHI/Public/RHICommandList.h, строка 4403 · function

```
FRHICommandListImmediate::~FRHICommandListImmediate()
```

Передаёт управление FinishRecording без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4403–4406

```
4405 Вызывает FinishRecording()
```

<a id="sym-1516180"></a>

## FRHICommandListImmediate::Get

Source/Runtime/RHI/Public/RHICommandList.h, строка 4409 · prototype

```
FRHICommandListImmediate & FRHICommandListImmediate::Get()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516298)

<a id="sym-1516181"></a>

## FRHICommandListImmediate::Get

Source/Runtime/RHI/Public/RHICommandList.h, строка 4411 · function

```
FRHICommandListImmediate & FRHICommandListImmediate::Get(FRHICommandListBase & RHICmdList)
```

Границы Ctags · строки 4411–4415

```
4413 Вызывает check(RHICmdList.IsImmediate())
4414 Возвращает static_cast<FRHICommandListImmediate&>(RHICmdList)
```

<a id="sym-1516182"></a>

## FRHICommandListImmediate::BeginDrawingViewport

Source/Runtime/RHI/Public/RHICommandList.h, строка 4418 · function

```
void FRHICommandListImmediate::BeginDrawingViewport(FRHIViewport * Viewport,FRHITexture * RenderTargetRHI)
```

AST · строки 4418–4418

```
4418 Пустое тело функции.
```

<a id="sym-1516183"></a>

## FRHICommandListImmediate::EndDrawingViewport

Source/Runtime/RHI/Public/RHICommandList.h, строка 4421 · function

```
void FRHICommandListImmediate::EndDrawingViewport(FRHIViewport * Viewport,bool bPresent,bool bLockToVsync)
```

AST · строки 4421–4424

```
4423 Вызывает EndDrawingViewport(Viewport, FRHIPresentArgs(0, bPresent, bLockToVsync))
```

<a id="sym-1516184"></a>

## FRHICommandListImmediate::EndDrawingViewport

Source/Runtime/RHI/Public/RHICommandList.h, строка 4425 · prototype

```
void FRHICommandListImmediate::EndDrawingViewport(FRHIViewport * Viewport,const FRHIPresentArgs & InPresentArgs)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514089)

<a id="sym-1516185"></a>

## FRHICommandListImmediate::EndFrame

Source/Runtime/RHI/Public/RHICommandList.h, строка 4427 · prototype

```
void FRHICommandListImmediate::EndFrame()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514090)

<a id="sym-1516186"></a>

## FRHICommandListImmediate::FQueuedCommandList::FQueuedCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 4434 · prototype

```
FRHICommandListImmediate::FQueuedCommandList::FQueuedCommandList()
```

Явное объявление · строки 4434–4434

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516187"></a>

## FRHICommandListImmediate::FQueuedCommandList::FQueuedCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 4435 · function

```
FRHICommandListImmediate::FQueuedCommandList::FQueuedCommandList(FRHICommandListBase * InCmdList)
```

AST · строки 4435–4437

```
4436 Инициализирует — : CmdList(InCmdList)
4437 Пустое тело функции.
```

<a id="sym-1516188"></a>

## FRHICommandListImmediate::QueueAsyncCommandListSubmit

Source/Runtime/RHI/Public/RHICommandList.h, строка 4453 · prototype

```
void FRHICommandListImmediate::QueueAsyncCommandListSubmit(TArrayView<FQueuedCommandList> CommandLists,ETranslatePriority ParallelTranslatePriority=ETranslatePriority::Disabled,int32 MinDrawsPerTranslate=0)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514073)

Комментарий исходника

```
@todo dev-pr : deprecate
```

<a id="sym-1516189"></a>

## FRHICommandListImmediate::QueueAsyncCommandListSubmit

Source/Runtime/RHI/Public/RHICommandList.h, строка 4456 · function

```
void FRHICommandListImmediate::QueueAsyncCommandListSubmit(FQueuedCommandList QueuedCommandList,ETranslatePriority ParallelTranslatePriority=ETranslatePriority::Disabled,int32 MinDrawsPerTranslate=0)
```

AST · строки 4456–4459

```
4458 Вызывает QueueAsyncCommandListSubmit(MakeArrayView(&QueuedCommandList, 1), ParallelTranslatePriority, MinDrawsPerTranslate)
```

<a id="sym-1516190"></a>

## FRHICommandListImmediate::ImmediateFlush

Source/Runtime/RHI/Public/RHICommandList.h, строка 4465 · prototype

```
void FRHICommandListImmediate::ImmediateFlush(EImmediateFlushType::Type FlushType,ERHISubmitFlags SubmitFlags=ERHISubmitFlags::None)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514072)

Комментарий исходника

```

Dispatches work to the RHI thread and the GPU.
Also optionally waits for its completion on the RHI thread. Does not wait for the GPU.
```

<a id="sym-1516191"></a>

## FRHICommandListImmediate::StallRHIThread

Source/Runtime/RHI/Public/RHICommandList.h, строка 4467 · prototype

```
bool FRHICommandListImmediate::StallRHIThread()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514087)

<a id="sym-1516192"></a>

## FRHICommandListImmediate::UnStallRHIThread

Source/Runtime/RHI/Public/RHICommandList.h, строка 4468 · prototype

```
void FRHICommandListImmediate::UnStallRHIThread()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514088)

<a id="sym-1516193"></a>

## FRHICommandListImmediate::IsStalled

Source/Runtime/RHI/Public/RHICommandList.h, строка 4469 · prototype

```
bool FRHICommandListImmediate::IsStalled()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514086)

<a id="sym-1516194"></a>

## FRHICommandListImmediate::InitializeImmediateContexts

Source/Runtime/RHI/Public/RHICommandList.h, строка 4471 · prototype

```
void FRHICommandListImmediate::InitializeImmediateContexts()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514071)

<a id="sym-1516195"></a>

## FRHICommandListImmediate::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 4474 · function

```
void FRHICommandListImmediate::EnqueueLambda(EThreadFence ThreadFence,const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 4474–4489

```
4476 Если (IsBottomOfPipe())
4478   Вызывает Lambda(*this)
4480 Иначе
4482   Вызывает ALLOC_COMMAND(TRHILambdaCommand<FRHICommandListImmediate, LAMBDA>)(Forward<LAMBDA>(Lambda), LambdaName)
4484   Если (ThreadFence == EThreadFence::Enabled)
4486     Вызывает RHIThreadFence(true)
```

<a id="sym-1516196"></a>

## FRHICommandListImmediate::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 4492 · function

```
void FRHICommandListImmediate::EnqueueLambda(const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 4492–4495

```
4494 Вызывает FRHICommandListImmediate::EnqueueLambda(EThreadFence::Disabled, TEXT("TRHILambdaCommand"), Forward<LAMBDA>(Lambda))
```

<a id="sym-1516197"></a>

## FRHICommandListImmediate::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 4498 · function

```
void FRHICommandListImmediate::EnqueueLambda(LAMBDA && Lambda)
```

AST · строки 4498–4501

```
4500 Вызывает FRHICommandListImmediate::EnqueueLambda(TEXT("TRHILambdaCommand"), Forward<LAMBDA>(Lambda))
```

<a id="sym-1516198"></a>

## FRHICommandListImmediate::LockStagingBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 4503 · function

```
void * FRHICommandListImmediate::LockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

Возвращает результат GDynamicRHI->LockStagingBuffer_RenderThread с аргументами *this, StagingBuffer, Fence, Offset, SizeRHI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4503–4506

```
4505 Возвращает GDynamicRHI->LockStagingBuffer_RenderThread(*this, StagingBuffer, Fence, Offset, SizeRHI)
```

<a id="sym-1516199"></a>

## FRHICommandListImmediate::LockStagingBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 4508 · function

```
void * FRHICommandListImmediate::LockStagingBuffer(FRHIStagingBuffer * StagingBuffer,uint32 Offset,uint32 SizeRHI)
```

Возвращает результат LockStagingBuffer с аргументами StagingBuffer, nullptr, Offset, SizeRHI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4508–4511

```
4510 Возвращает LockStagingBuffer(StagingBuffer, nullptr, Offset, SizeRHI)
```

<a id="sym-1516200"></a>

## FRHICommandListImmediate::UnlockStagingBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 4513 · function

```
void FRHICommandListImmediate::UnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

Передаёт управление GDynamicRHI->UnlockStagingBuffer_RenderThread с аргументами *this, StagingBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 4513–4516

```
4515 Вызывает GDynamicRHI->UnlockStagingBuffer_RenderThread(*this, StagingBuffer)
```

<a id="sym-1516201"></a>

## FRHICommandListImmediate::GetTextureMemoryVisualizeData

Source/Runtime/RHI/Public/RHICommandList.h, строка 4518 · function

```
bool FRHICommandListImmediate::GetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

AST · строки 4518–4523

```
4520 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_GetTextureMemoryVisualizeData_Flush)
4521 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4522 Возвращает GDynamicRHI->RHIGetTextureMemoryVisualizeData(TextureData,SizeX,SizeY,Pitch,PixelSize)
```

<a id="sym-1516202"></a>

## FRHICommandListImmediate::AsyncReallocateTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 4525 · prototype

```
FTextureRHIRef FRHICommandListImmediate::AsyncReallocateTexture2D(FRHITexture * Texture2D,int32 NewMipCount,int32 NewSizeX,int32 NewSizeY,FThreadSafeCounter * RequestStatus)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514091)

<a id="sym-1516203"></a>

## FRHICommandListImmediate::LockTexture

Source/Runtime/RHI/Public/RHICommandList.h, строка 4527 · function

```
FRHILockTextureResult FRHICommandListImmediate::LockTexture(const FRHILockTextureArgs & Arguments)
```

AST · строки 4527–4531

```
4529 Вызывает LLM_SCOPE(ELLMTag::Textures)
4530 Возвращает GDynamicRHI->RHILockTexture(*this, Arguments)
```

<a id="sym-1516204"></a>

## FRHICommandListImmediate::UnlockTexture

Source/Runtime/RHI/Public/RHICommandList.h, строка 4533 · function

```
void FRHICommandListImmediate::UnlockTexture(const FRHILockTextureArgs & Arguments)
```

AST · строки 4533–4537

```
4535 Вызывает LLM_SCOPE(ELLMTag::Textures)
4536 Вызывает GDynamicRHI->RHIUnlockTexture(*this, Arguments)
```

<a id="sym-1516205"></a>

## FRHICommandListImmediate::LockTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 4540 · function

```
void * FRHICommandListImmediate::LockTexture2D(FRHITexture * Texture,uint32 MipIndex,EResourceLockMode LockMode,uint32 & DestStride,bool bLockWithinMiptail,bool bFlushRHIThread=true,uint64 * OutLockedByteCount=nullptr)
```

AST · строки 4540–4551

```
4542 Вызывает LLM_SCOPE(ELLMTag::Textures)
4544 Объявляет — const FRHILockTextureResult Result = LockTexture(FRHILockTextureArgs::Lock2D(Texture, MipIndex, LockMode, bLockWithinMiptail, bFlushRHIThread));
4545 Записывает в DestStride значение Result.Stride
4546 Если (OutLockedByteCount)
4548   Записывает в *OutLockedByteCount значение Result.ByteCount
4550 Возвращает Result.Data
```

<a id="sym-1516206"></a>

## FRHICommandListImmediate::UnlockTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 4554 · function

```
void FRHICommandListImmediate::UnlockTexture2D(FRHITexture * Texture,uint32 MipIndex,bool bLockWithinMiptail,bool bFlushRHIThread=true)
```

AST · строки 4554–4557

```
4556 Вызывает UnlockTexture(FRHILockTextureArgs::Lock2D(Texture, MipIndex, RLM_Num, bLockWithinMiptail, bFlushRHIThread))
```

<a id="sym-1516207"></a>

## FRHICommandListImmediate::LockTexture2DArray

Source/Runtime/RHI/Public/RHICommandList.h, строка 4560 · function

```
void * FRHICommandListImmediate::LockTexture2DArray(FRHITexture * Texture,uint32 ArrayIndex,uint32 MipIndex,EResourceLockMode LockMode,uint32 & DestStride,bool bLockWithinMiptail)
```

AST · строки 4560–4566

```
4562 Вызывает LLM_SCOPE(ELLMTag::Textures)
4563 Объявляет — const FRHILockTextureResult Result = LockTexture(FRHILockTextureArgs::Lock2DArray(Texture, ArrayIndex, MipIndex, LockMode, bLockWithinMiptail));
4564 Записывает в DestStride значение Result.Stride
4565 Возвращает Result.Data
```

<a id="sym-1516208"></a>

## FRHICommandListImmediate::UnlockTexture2DArray

Source/Runtime/RHI/Public/RHICommandList.h, строка 4569 · function

```
void FRHICommandListImmediate::UnlockTexture2DArray(FRHITexture * Texture,uint32 ArrayIndex,uint32 MipIndex,bool bLockWithinMiptail)
```

AST · строки 4569–4573

```
4571 Вызывает LLM_SCOPE(ELLMTag::Textures)
4572 Вызывает UnlockTexture(FRHILockTextureArgs::Lock2DArray(Texture, ArrayIndex, MipIndex, RLM_Num, bLockWithinMiptail))
```

<a id="sym-1516209"></a>

## FRHICommandListImmediate::LockTextureCubeFace

Source/Runtime/RHI/Public/RHICommandList.h, строка 4576 · function

```
void * FRHICommandListImmediate::LockTextureCubeFace(FRHITexture * Texture,uint32 FaceIndex,uint32 ArrayIndex,uint32 MipIndex,EResourceLockMode LockMode,uint32 & DestStride,bool bLockWithinMiptail)
```

AST · строки 4576–4582

```
4578 Вызывает LLM_SCOPE(ELLMTag::Textures)
4579 Объявляет — const FRHILockTextureResult Result = LockTexture(FRHILockTextureArgs::LockCubeFace(Texture, FaceIndex, ArrayIndex, MipIndex, LockMode, bLockWithinMiptail));
4580 Записывает в DestStride значение Result.Stride
4581 Возвращает Result.Data
```

<a id="sym-1516210"></a>

## FRHICommandListImmediate::UnlockTextureCubeFace

Source/Runtime/RHI/Public/RHICommandList.h, строка 4585 · function

```
void FRHICommandListImmediate::UnlockTextureCubeFace(FRHITexture * Texture,uint32 FaceIndex,uint32 ArrayIndex,uint32 MipIndex,bool bLockWithinMiptail)
```

AST · строки 4585–4589

```
4587 Вызывает LLM_SCOPE(ELLMTag::Textures)
4588 Вызывает UnlockTexture(FRHILockTextureArgs::LockCubeFace(Texture, FaceIndex, ArrayIndex, MipIndex, RLM_Num, bLockWithinMiptail))
```

<a id="sym-1516211"></a>

## FRHICommandListImmediate::BeginUpdateTexture3D

Source/Runtime/RHI/Public/RHICommandList.h, строка 4591 · function

```
FUpdateTexture3DData FRHICommandListImmediate::BeginUpdateTexture3D(FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

AST · строки 4591–4598

```
4593 Вызывает checkf(UpdateRegion.DestX + UpdateRegion.Width <= Texture->GetSizeX(), TEXT("UpdateTexture3D out of bounds on X. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestX, UpdateRegion.Width, Texture->GetSizeX())
4594 Вызывает checkf(UpdateRegion.DestY + UpdateRegion.Height <= Texture->GetSizeY(), TEXT("UpdateTexture3D out of bounds on Y. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestY, UpdateRegion.Height, Texture->GetSizeY())
4595 Вызывает checkf(UpdateRegion.DestZ + UpdateRegion.Depth <= Texture->GetSizeZ(), TEXT("UpdateTexture3D out of bounds on Z. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestZ, UpdateRegion.Depth, Texture->GetSizeZ())
4596 Вызывает LLM_SCOPE(ELLMTag::Textures)
4597 Возвращает GDynamicRHI->RHIBeginUpdateTexture3D(*this, Texture, MipIndex, UpdateRegion)
```

<a id="sym-1516212"></a>

## FRHICommandListImmediate::EndUpdateTexture3D

Source/Runtime/RHI/Public/RHICommandList.h, строка 4600 · function

```
void FRHICommandListImmediate::EndUpdateTexture3D(FUpdateTexture3DData & UpdateData)
```

AST · строки 4600–4604

```
4602 Вызывает LLM_SCOPE(ELLMTag::Textures)
4603 Вызывает GDynamicRHI->RHIEndUpdateTexture3D(*this, UpdateData)
```

<a id="sym-1516213"></a>

## FRHICommandListImmediate::EndMultiUpdateTexture3D

Source/Runtime/RHI/Public/RHICommandList.h, строка 4606 · function

```
void FRHICommandListImmediate::EndMultiUpdateTexture3D(TArray<FUpdateTexture3DData> & UpdateDataArray)
```

AST · строки 4606–4610

```
4608 Вызывает LLM_SCOPE(ELLMTag::Textures)
4609 Вызывает GDynamicRHI->RHIEndMultiUpdateTexture3D(*this, UpdateDataArray)
```

<a id="sym-1516214"></a>

## FRHICommandListImmediate::ReadSurfaceData

Source/Runtime/RHI/Public/RHICommandList.h, строка 4614 · function

```
void FRHICommandListImmediate::ReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 4614–4620

```
4616 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_ReadSurfaceData_Flush)
4617 Вызывает LLM_SCOPE(ELLMTag::Textures)
4618 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4619 Вызывает GDynamicRHI->RHIReadSurfaceData(Texture,Rect,OutData,InFlags)
```

<a id="sym-1516215"></a>

## FRHICommandListImmediate::ReadSurfaceData

Source/Runtime/RHI/Public/RHICommandList.h, строка 4625 · function

```
void FRHICommandListImmediate::ReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 4625–4631

```
4627 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_ReadSurfaceData_Flush)
4628 Вызывает LLM_SCOPE(ELLMTag::Textures)
4629 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4630 Вызывает GDynamicRHI->RHIReadSurfaceData(Texture, Rect, OutData, InFlags)
```

<a id="sym-1516216"></a>

## FRHICommandListImmediate::MapStagingSurface

Source/Runtime/RHI/Public/RHICommandList.h, строка 4633 · function

```
void FRHICommandListImmediate::MapStagingSurface(FRHITexture * Texture,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=INDEX_NONE)
```

AST · строки 4633–4637

```
4635 Вызывает LLM_SCOPE(ELLMTag::Textures)
4636 Вызывает GDynamicRHI->RHIMapStagingSurface_RenderThread(*this, Texture, GPUIndex, nullptr, OutData, OutWidth, OutHeight)
```

<a id="sym-1516217"></a>

## FRHICommandListImmediate::MapStagingSurface

Source/Runtime/RHI/Public/RHICommandList.h, строка 4639 · function

```
void FRHICommandListImmediate::MapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=INDEX_NONE)
```

AST · строки 4639–4643

```
4641 Вызывает LLM_SCOPE(ELLMTag::Textures)
4642 Вызывает GDynamicRHI->RHIMapStagingSurface_RenderThread(*this, Texture, GPUIndex, Fence, OutData, OutWidth, OutHeight)
```

<a id="sym-1516218"></a>

## FRHICommandListImmediate::UnmapStagingSurface

Source/Runtime/RHI/Public/RHICommandList.h, строка 4645 · function

```
void FRHICommandListImmediate::UnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex=INDEX_NONE)
```

AST · строки 4645–4649

```
4647 Вызывает LLM_SCOPE(ELLMTag::Textures)
4648 Вызывает GDynamicRHI->RHIUnmapStagingSurface_RenderThread(*this, Texture, GPUIndex)
```

<a id="sym-1516219"></a>

## FRHICommandListImmediate::ReadSurfaceFloatData

Source/Runtime/RHI/Public/RHICommandList.h, строка 4654 · function

```
void FRHICommandListImmediate::ReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 4654–4658

```
4656 Вызывает LLM_SCOPE(ELLMTag::Textures)
4657 Вызывает GDynamicRHI->RHIReadSurfaceFloatData_RenderThread(*this, Texture,Rect,OutData,CubeFace,ArrayIndex,MipIndex)
```

<a id="sym-1516220"></a>

## FRHICommandListImmediate::ReadSurfaceFloatData

Source/Runtime/RHI/Public/RHICommandList.h, строка 4660 · function

```
void FRHICommandListImmediate::ReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags Flags)
```

AST · строки 4660–4664

```
4662 Вызывает LLM_SCOPE(ELLMTag::Textures)
4663 Вызывает GDynamicRHI->RHIReadSurfaceFloatData_RenderThread(*this, Texture,Rect,OutData,Flags)
```

<a id="sym-1516221"></a>

## FRHICommandListImmediate::Read3DSurfaceFloatData

Source/Runtime/RHI/Public/RHICommandList.h, строка 4666 · function

```
void FRHICommandListImmediate::Read3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags Flags=FReadSurfaceDataFlags ())
```

AST · строки 4666–4672

```
4668 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_Read3DSurfaceFloatData_Flush)
4669 Вызывает LLM_SCOPE(ELLMTag::Textures)
4670 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4671 Вызывает GDynamicRHI->RHIRead3DSurfaceFloatData(Texture,Rect,ZMinMax,OutData,Flags)
```

<a id="sym-1516222"></a>

## FRHICommandListImmediate::SubmitAndBlockUntilGPUIdle

Source/Runtime/RHI/Public/RHICommandList.h, строка 4674 · function

```
void FRHICommandListImmediate::SubmitAndBlockUntilGPUIdle(const bool bDeleteResources=false)
```

AST · строки 4674–4685

```
4676 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_SubmitAndBlockUntilGPUIdle_Flush)
4678 Объявляет — const EImmediateFlushType::Type FlushType = bDeleteResources ? EImmediateFlushType::FlushRHIThreadFlushResources : EImmediateFlushType::FlushRHIThread;
4681 Вызывает ImmediateFlush(FlushType)
4684 Вызывает GDynamicRHI->RHIBlockUntilGPUIdle()
```

<a id="sym-1516223"></a>

## FRHICommandListImmediate::BlockUntilGPUIdle

Source/Runtime/RHI/Public/RHICommandList.h, строка 4688 · function

```
void FRHICommandListImmediate::BlockUntilGPUIdle()
```

Передаёт управление this->SubmitAndBlockUntilGPUIdle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4688–4691

```
4690 Вызывает this->SubmitAndBlockUntilGPUIdle()
```

<a id="sym-1516224"></a>

## FRHICommandListImmediate::SubmitCommandsAndFlushGPU

Source/Runtime/RHI/Public/RHICommandList.h, строка 4694 · function

```
void FRHICommandListImmediate::SubmitCommandsAndFlushGPU()
```

Передаёт управление this->SubmitAndBlockUntilGPUIdle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4694–4697

```
4696 Вызывает this->SubmitAndBlockUntilGPUIdle()
```

<a id="sym-1516225"></a>

## FRHICommandListImmediate::IsRenderingSuspended

Source/Runtime/RHI/Public/RHICommandList.h, строка 4699 · function

```
bool FRHICommandListImmediate::IsRenderingSuspended()
```

AST · строки 4699–4704

```
4701 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_IsRenderingSuspended_Flush)
4702 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4703 Возвращает GDynamicRHI->RHIIsRenderingSuspended()
```

<a id="sym-1516226"></a>

## FRHICommandListImmediate::VirtualTextureSetFirstMipInMemory

Source/Runtime/RHI/Public/RHICommandList.h, строка 4706 · function

```
void FRHICommandListImmediate::VirtualTextureSetFirstMipInMemory(FRHITexture * Texture,uint32 FirstMip)
```

Передаёт управление GDynamicRHI->RHIVirtualTextureSetFirstMipInMemory с аргументами *this, Texture, FirstMip. Сам вызов записан как отдельная инструкция.

AST · строки 4706–4709

```
4708 Вызывает GDynamicRHI->RHIVirtualTextureSetFirstMipInMemory(*this, Texture, FirstMip)
```

<a id="sym-1516227"></a>

## FRHICommandListImmediate::VirtualTextureSetFirstMipVisible

Source/Runtime/RHI/Public/RHICommandList.h, строка 4711 · function

```
void FRHICommandListImmediate::VirtualTextureSetFirstMipVisible(FRHITexture * Texture,uint32 FirstMip)
```

Передаёт управление GDynamicRHI->RHIVirtualTextureSetFirstMipVisible с аргументами *this, Texture, FirstMip. Сам вызов записан как отдельная инструкция.

AST · строки 4711–4714

```
4713 Вызывает GDynamicRHI->RHIVirtualTextureSetFirstMipVisible(*this, Texture, FirstMip)
```

<a id="sym-1516228"></a>

## FRHICommandListImmediate::SerializeAccelerationStructure

Source/Runtime/RHI/Public/RHICommandList.h, строка 4717 · function

```
void FRHICommandListImmediate::SerializeAccelerationStructure(FRHIRayTracingScene * Scene,const TCHAR * Path)
```

Передаёт управление GDynamicRHI->RHISerializeAccelerationStructure с аргументами *this, Scene, Path. Сам вызов записан как отдельная инструкция.

AST · строки 4717–4720

```
4719 Вызывает GDynamicRHI->RHISerializeAccelerationStructure(*this, Scene, Path)
```

<a id="sym-1516229"></a>

## FRHICommandListImmediate::GetNativeDevice

Source/Runtime/RHI/Public/RHICommandList.h, строка 4723 · function

```
void * FRHICommandListImmediate::GetNativeDevice()
```

AST · строки 4723–4729

```
4725 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_GetNativeDevice_Flush)
4726 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4728 Возвращает GDynamicRHI->RHIGetNativeDevice()
```

<a id="sym-1516230"></a>

## FRHICommandListImmediate::GetNativePhysicalDevice

Source/Runtime/RHI/Public/RHICommandList.h, строка 4732 · function

```
void * FRHICommandListImmediate::GetNativePhysicalDevice()
```

AST · строки 4732–4738

```
4734 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_GetNativePhysicalDevice_Flush)
4735 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4737 Возвращает GDynamicRHI->RHIGetNativePhysicalDevice()
```

<a id="sym-1516231"></a>

## FRHICommandListImmediate::GetNativeGraphicsQueue

Source/Runtime/RHI/Public/RHICommandList.h, строка 4741 · function

```
void * FRHICommandListImmediate::GetNativeGraphicsQueue()
```

AST · строки 4741–4747

```
4743 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_GetNativeGraphicsQueue_Flush)
4744 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4746 Возвращает GDynamicRHI->RHIGetNativeGraphicsQueue()
```

<a id="sym-1516232"></a>

## FRHICommandListImmediate::GetNativeComputeQueue

Source/Runtime/RHI/Public/RHICommandList.h, строка 4750 · function

```
void * FRHICommandListImmediate::GetNativeComputeQueue()
```

AST · строки 4750–4756

```
4752 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_GetNativeComputeQueue_Flush)
4753 Вызывает ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4755 Возвращает GDynamicRHI->RHIGetNativeComputeQueue()
```

<a id="sym-1516233"></a>

## FRHICommandListImmediate::GetNativeInstance

Source/Runtime/RHI/Public/RHICommandList.h, строка 4759 · function

```
void * FRHICommandListImmediate::GetNativeInstance()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 4759–4762

```
4761 Возвращает nullptr
```

<a id="sym-1516234"></a>

## FRHICommandListImmediate::GetNativeCommandBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 4768 · function

```
void * FRHICommandListImmediate::GetNativeCommandBuffer()
```

AST с фрагментами · строки 4768–4778

```
4770 Если (ensure(IsBottomOfPipe()))
4772   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetContext().RHIGetNativeCommandBuffer();
4774   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4777 Возвращает nullptr
```

<a id="sym-1516235"></a>

## FRHICommandListImmediate::SubmitCommandsHint

Source/Runtime/RHI/Public/RHICommandList.h, строка 4781 · function

```
void FRHICommandListImmediate::SubmitCommandsHint()
```

Передаёт управление ImmediateFlush с аргументами EImmediateFlushType::DispatchToRHIThread. Сам вызов записан как отдельная инструкция.

AST · строки 4781–4784

```
4783 Вызывает ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
```

<a id="sym-1516236"></a>

## FRHICommandListScopedFlushAndExecute::FRHICommandListScopedFlushAndExecute

Source/Runtime/RHI/Public/RHICommandList.h, строка 4797 · function

```
FRHICommandListScopedFlushAndExecute::FRHICommandListScopedFlushAndExecute(FRHICommandListImmediate & InRHICmdList)
```

AST · строки 4797–4803

```
4798 Инициализирует — : RHICmdList(InRHICmdList)
4800 Вызывает check(RHICmdList.IsTopOfPipe())
4801 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
4802 Записывает в RHICmdList.bExecuting значение true
```

<a id="sym-1516237"></a>

## FRHICommandListScopedFlushAndExecute::~FRHICommandListScopedFlushAndExecute

Source/Runtime/RHI/Public/RHICommandList.h, строка 4804 · function

```
FRHICommandListScopedFlushAndExecute::~FRHICommandListScopedFlushAndExecute()
```

Выполняет присваивание RHICmdList.bExecuting из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4804–4807

```
4806 Записывает в RHICmdList.bExecuting значение false
```

<a id="sym-1516238"></a>

## RHIResourceLifetimeAddRef

Source/Runtime/RHI/Public/RHICommandList.h, строка 4811 · prototype

```
void RHIResourceLifetimeAddRef(int32 NumRefs=1)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514154)

Комментарий исходника

```
Takes a reference to defer deletion of RHI resources.
```

<a id="sym-1516239"></a>

## RHIResourceLifetimeReleaseRef

Source/Runtime/RHI/Public/RHICommandList.h, строка 4814 · prototype

```
void RHIResourceLifetimeReleaseRef(FRHICommandListImmediate & RHICmdList,int32 NumRefs=1)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514155)

Комментарий исходника

```
Releases a reference to defer deletion of RHI resources. If the reference count hits zero, resources are queued for deletion.
```

<a id="sym-1516240"></a>

## FRHICommandListScopedExtendResourceLifetime::FRHICommandListScopedExtendResourceLifetime

Source/Runtime/RHI/Public/RHICommandList.h, строка 4819 · function

```
FRHICommandListScopedExtendResourceLifetime::FRHICommandListScopedExtendResourceLifetime(FRHICommandListImmediate & InRHICmdList)
```

AST · строки 4819–4823

```
4820 Инициализирует — : RHICmdList(InRHICmdList)
4822 Вызывает RHIResourceLifetimeAddRef()
```

<a id="sym-1516241"></a>

## FRHICommandListScopedExtendResourceLifetime::~FRHICommandListScopedExtendResourceLifetime

Source/Runtime/RHI/Public/RHICommandList.h, строка 4825 · function

```
FRHICommandListScopedExtendResourceLifetime::~FRHICommandListScopedExtendResourceLifetime()
```

Передаёт управление RHIResourceLifetimeReleaseRef с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 4825–4828

```
4827 Вызывает RHIResourceLifetimeReleaseRef(RHICmdList)
```

<a id="sym-1516242"></a>

## FRHICommandListScopedPipeline::FRHICommandListScopedPipeline

Source/Runtime/RHI/Public/RHICommandList.h, строка 4845 · function

```
FRHICommandListScopedPipeline::FRHICommandListScopedPipeline(FRHICommandListBase & RHICmdList,ERHIPipeline Pipeline)
```

AST · строки 4845–4849

```
4846 Инициализирует — : RHICmdList(RHICmdList) , PreviousPipeline(RHICmdList.SwitchPipeline(Pipeline))
4848 Пустое тело функции.
```

<a id="sym-1516243"></a>

## FRHICommandListScopedPipeline::~FRHICommandListScopedPipeline

Source/Runtime/RHI/Public/RHICommandList.h, строка 4851 · function

```
FRHICommandListScopedPipeline::~FRHICommandListScopedPipeline()
```

Передаёт управление RHICmdList.SwitchPipeline с аргументами PreviousPipeline. Сам вызов записан как отдельная инструкция.

AST · строки 4851–4854

```
4853 Вызывает RHICmdList.SwitchPipeline(PreviousPipeline)
```

<a id="sym-1516244"></a>

## FRHIScopedGPUMask::FRHIScopedGPUMask

Source/Runtime/RHI/Public/RHICommandList.h, строка 4862 · function

```
FRHIScopedGPUMask::FRHIScopedGPUMask(FRHIComputeCommandList & InRHICmdList,FRHIGPUMask InGPUMask)
```

AST · строки 4862–4867

```
4863 Инициализирует — : RHICmdList(InRHICmdList) , PrevGPUMask(InRHICmdList.GetGPUMask())
4866 Вызывает InRHICmdList.SetGPUMask(InGPUMask)
```

<a id="sym-1516245"></a>

## FRHIScopedGPUMask::~FRHIScopedGPUMask

Source/Runtime/RHI/Public/RHICommandList.h, строка 4869 · function

```
FRHIScopedGPUMask::~FRHIScopedGPUMask()
```

Передаёт управление RHICmdList.SetGPUMask с аргументами PrevGPUMask. Сам вызов записан как отдельная инструкция.

AST · строки 4869–4872

```
4871 Вызывает RHICmdList.SetGPUMask(PrevGPUMask)
```

<a id="sym-1516246"></a>

## FRHIScopedGPUMask::FRHIScopedGPUMask

Source/Runtime/RHI/Public/RHICommandList.h, строка 4874 · prototype

```
FRHIScopedGPUMask::FRHIScopedGPUMask(FRHIScopedGPUMask const &)
```

Явное объявление · строки 4874–4874

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516247"></a>

## FRHIScopedGPUMask::FRHIScopedGPUMask

Source/Runtime/RHI/Public/RHICommandList.h, строка 4875 · prototype

```
FRHIScopedGPUMask::FRHIScopedGPUMask(FRHIScopedGPUMask &&)
```

Явное объявление · строки 4875–4875

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516248"></a>

## FScopedUniformBufferStaticBindings::FScopedUniformBufferStaticBindings

Source/Runtime/RHI/Public/RHICommandList.h, строка 4886 · function

```
FScopedUniformBufferStaticBindings::FScopedUniformBufferStaticBindings(FRHIComputeCommandList & InRHICmdList,FUniformBufferStaticBindings UniformBuffers)
```

AST · строки 4886–4894

```
4887 Инициализирует — : RHICmdList(InRHICmdList)
4889 Ветка препроцессора — #if VALIDATE_UNIFORM_BUFFER_STATIC_BINDINGS
4890   Вызывает OnScopeEnter()
4893 Вызывает RHICmdList.SetStaticUniformBuffers(UniformBuffers)
```

<a id="sym-1516249"></a>

## FScopedUniformBufferStaticBindings::FScopedUniformBufferStaticBindings

Source/Runtime/RHI/Public/RHICommandList.h, строка 4897 · function

```
FScopedUniformBufferStaticBindings::FScopedUniformBufferStaticBindings(FRHIComputeCommandList & InRHICmdList,TArgs...Args)
```

AST · строки 4897–4899

```
4898 Инициализирует — : FScopedUniformBufferStaticBindings(InRHICmdList, FUniformBufferStaticBindings{ Args... })
4899 Пустое тело функции.
```

<a id="sym-1516250"></a>

## FScopedUniformBufferStaticBindings::~FScopedUniformBufferStaticBindings

Source/Runtime/RHI/Public/RHICommandList.h, строка 4901 · function

```
FScopedUniformBufferStaticBindings::~FScopedUniformBufferStaticBindings()
```

AST · строки 4901–4908

```
4903 Вызывает RHICmdList.SetStaticUniformBuffers(FUniformBufferStaticBindings())
4905 Ветка препроцессора — #if VALIDATE_UNIFORM_BUFFER_STATIC_BINDINGS
4906   Вызывает OnScopeExit()
```

<a id="sym-1516251"></a>

## FScopedUniformBufferStaticBindings::OnScopeEnter

Source/Runtime/RHI/Public/RHICommandList.h, строка 4914 · prototype

```
void FScopedUniformBufferStaticBindings::OnScopeEnter()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514017)

<a id="sym-1516252"></a>

## FScopedUniformBufferStaticBindings::OnScopeExit

Source/Runtime/RHI/Public/RHICommandList.h, строка 4915 · prototype

```
void FScopedUniformBufferStaticBindings::OnScopeExit()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514018)

<a id="sym-1516253"></a>

## FRHICommandList_RecursiveHazardous::FRHICommandList_RecursiveHazardous

Source/Runtime/RHI/Public/RHICommandList.h, строка 4926 · prototype

```
FRHICommandList_RecursiveHazardous::FRHICommandList_RecursiveHazardous(IRHICommandContext * Context)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514077)

<a id="sym-1516254"></a>

## FRHICommandList_RecursiveHazardous::~FRHICommandList_RecursiveHazardous

Source/Runtime/RHI/Public/RHICommandList.h, строка 4927 · prototype

```
FRHICommandList_RecursiveHazardous::~FRHICommandList_RecursiveHazardous()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514078)

<a id="sym-1516255"></a>

## TRHICommandList_RecursiveHazardous::TRHILambdaCommand::TRHILambdaCommand

Source/Runtime/RHI/Public/RHICommandList.h, строка 4940 · function

```
TRHICommandList_RecursiveHazardous::TRHILambdaCommand::TRHILambdaCommand(LAMBDA && InLambda)
```

AST · строки 4940–4942

```
4941 Инициализирует — : Lambda(Forward<LAMBDA>(InLambda))
4942 Пустое тело функции.
```

<a id="sym-1516256"></a>

## TRHICommandList_RecursiveHazardous::TRHILambdaCommand::ExecuteAndDestruct

Source/Runtime/RHI/Public/RHICommandList.h, строка 4944 · function

```
void TRHICommandList_RecursiveHazardous::TRHILambdaCommand::ExecuteAndDestruct(FRHICommandListBase & CmdList)
```

AST · строки 4944–4952

```
4947 Объявляет — ContextType& Context = static_cast<ContextType&>(CmdList.GetContext().GetLowestLevelContext());
4948 Вызывает Context.BeginRecursiveCommand()
4950 Вызывает Lambda(Context)
4951 Вызывает Lambda.~LAMBDA()
```

<a id="sym-1516257"></a>

## TRHICommandList_RecursiveHazardous::TRHICommandList_RecursiveHazardous

Source/Runtime/RHI/Public/RHICommandList.h, строка 4956 · function

```
TRHICommandList_RecursiveHazardous::TRHICommandList_RecursiveHazardous(ContextType * Context)
```

AST · строки 4956–4958

```
4957 Инициализирует — : FRHICommandList_RecursiveHazardous(Context)
4958 Пустое тело функции.
```

<a id="sym-1516258"></a>

## TRHICommandList_RecursiveHazardous::RunOnContext

Source/Runtime/RHI/Public/RHICommandList.h, строка 4961 · function

```
void TRHICommandList_RecursiveHazardous::RunOnContext(LAMBDA && Lambda)
```

AST · строки 4961–4975

```
4963 Если (Bypass())
4966   Объявляет — ContextType& Context = static_cast<ContextType&>(GetContext().GetLowestLevelContext());
4967   Вызывает Context.BeginRecursiveCommand()
4969   Вызывает Lambda(Context)
4971 Иначе
4973   Вызывает ALLOC_COMMAND(TRHILambdaCommand<LAMBDA>)(Forward<LAMBDA>(Lambda))
```

<a id="sym-1516259"></a>

## FRHIComputeCommandList_RecursiveHazardous::FRHIComputeCommandList_RecursiveHazardous

Source/Runtime/RHI/Public/RHICommandList.h, строка 4983 · prototype

```
FRHIComputeCommandList_RecursiveHazardous::FRHIComputeCommandList_RecursiveHazardous(IRHIComputeContext * Context)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514079)

<a id="sym-1516260"></a>

## FRHIComputeCommandList_RecursiveHazardous::~FRHIComputeCommandList_RecursiveHazardous

Source/Runtime/RHI/Public/RHICommandList.h, строка 4984 · prototype

```
FRHIComputeCommandList_RecursiveHazardous::~FRHIComputeCommandList_RecursiveHazardous()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514080)

<a id="sym-1516261"></a>

## TRHIComputeCommandList_RecursiveHazardous::TRHILambdaCommand::TRHILambdaCommand

Source/Runtime/RHI/Public/RHICommandList.h, строка 4997 · function

```
TRHIComputeCommandList_RecursiveHazardous::TRHILambdaCommand::TRHILambdaCommand(LAMBDA && InLambda)
```

AST · строки 4997–4999

```
4998 Инициализирует — : Lambda(Forward<LAMBDA>(InLambda))
4999 Пустое тело функции.
```

<a id="sym-1516262"></a>

## TRHIComputeCommandList_RecursiveHazardous::TRHILambdaCommand::ExecuteAndDestruct

Source/Runtime/RHI/Public/RHICommandList.h, строка 5001 · function

```
void TRHIComputeCommandList_RecursiveHazardous::TRHILambdaCommand::ExecuteAndDestruct(FRHICommandListBase & CmdList)
```

AST · строки 5001–5009

```
5004 Объявляет — ContextType& Context = static_cast<ContextType&>(CmdList.GetComputeContext().GetLowestLevelContext());
5005 Вызывает Context.BeginRecursiveCommand()
5007 Вызывает Lambda(Context)
5008 Вызывает Lambda.~LAMBDA()
```

<a id="sym-1516263"></a>

## TRHIComputeCommandList_RecursiveHazardous::TRHIComputeCommandList_RecursiveHazardous

Source/Runtime/RHI/Public/RHICommandList.h, строка 5013 · function

```
TRHIComputeCommandList_RecursiveHazardous::TRHIComputeCommandList_RecursiveHazardous(ContextType * Context)
```

AST · строки 5013–5015

```
5014 Инициализирует — : FRHIComputeCommandList_RecursiveHazardous(Context)
5015 Пустое тело функции.
```

<a id="sym-1516264"></a>

## TRHIComputeCommandList_RecursiveHazardous::RunOnContext

Source/Runtime/RHI/Public/RHICommandList.h, строка 5018 · function

```
void TRHIComputeCommandList_RecursiveHazardous::RunOnContext(LAMBDA && Lambda)
```

AST · строки 5018–5032

```
5020 Если (Bypass())
5023   Объявляет — ContextType& Context = static_cast<ContextType&>(GetComputeContext().GetLowestLevelContext());
5024   Вызывает Context.BeginRecursiveCommand()
5026   Вызывает Lambda(Context)
5028 Иначе
5030   Вызывает ALLOC_COMMAND(TRHILambdaCommand<LAMBDA>)(Forward<LAMBDA>(Lambda))
```

<a id="sym-1516265"></a>

## FRHISubCommandList::FRHISubCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 5038 · function

```
FRHISubCommandList::FRHISubCommandList(FRHIGPUMask GPUMask,TSharedPtr<FRHIParallelRenderPassInfo> const & RenderPassInfo)
```

AST · строки 5038–5044

```
5039 Инициализирует — : FRHICommandList(GPUMask)
5041 Вызывает RenderPassInfo->Validate()
5042 Записывает в SubRenderPassInfo значение RenderPassInfo
5043 Вызывает CacheActiveRenderTargets(*RenderPassInfo)
```

<a id="sym-1516266"></a>

## FRHICommandListExecutor::GetImmediateCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 5050 · prototype

```
FRHICommandListImmediate & FRHICommandListExecutor::GetImmediateCommandList()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516299)

<a id="sym-1516267"></a>

## FRHICommandListExecutor::LatchBypass

Source/Runtime/RHI/Public/RHICommandList.h, строка 5051 · prototype

```
void FRHICommandListExecutor::LatchBypass()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514081)

<a id="sym-1516268"></a>

## FRHICommandListExecutor::Submit

Source/Runtime/RHI/Public/RHICommandList.h, строка 5053 · prototype

```
FGraphEventRef FRHICommandListExecutor::Submit(TConstArrayView<FRHICommandListBase * > AdditionalCommandLists,ERHISubmitFlags SubmitFlags)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514067)

<a id="sym-1516269"></a>

## FRHICommandListExecutor::WaitOnRHIThreadFence

Source/Runtime/RHI/Public/RHICommandList.h, строка 5055 · prototype

```
void FRHICommandListExecutor::WaitOnRHIThreadFence(FGraphEventRef & Fence)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514084)

<a id="sym-1516270"></a>

## FRHICommandListExecutor::WaitForTasks

Source/Runtime/RHI/Public/RHICommandList.h, строка 5060 · function

```
void FRHICommandListExecutor::WaitForTasks()
```

Передаёт управление WaitForTasks с аргументами WaitOutstandingTasks. Сам вызов записан как отдельная инструкция.

AST · строки 5060–5063

```
5062 Вызывает WaitForTasks(WaitOutstandingTasks)
```

<a id="sym-1516271"></a>

## FRHICommandListExecutor::WaitForTasks

Source/Runtime/RHI/Public/RHICommandList.h, строка 5068 · prototype

```
void FRHICommandListExecutor::WaitForTasks(FGraphEventArray & OutstandingTasks)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514085)

Комментарий исходника

```

Blocks the calling thread until all specified tasks are completed.
```

<a id="sym-1516272"></a>

## FRHICommandListExecutor::CleanupGraphEvents

Source/Runtime/RHI/Public/RHICommandList.h, строка 5071 · prototype

```
void FRHICommandListExecutor::CleanupGraphEvents()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514115)

Комментарий исходника

```
Global graph events must be destroyed explicitly to avoid undefined order of static destruction, as they can be destroyed after their allocator.
```

<a id="sym-1516273"></a>

## FRHICommandListExecutor::Bypass

Source/Runtime/RHI/Public/RHICommandList.h, строка 5073 · function

```
bool FRHICommandListExecutor::Bypass() const
```

AST · строки 5073–5080

```
5075 Ветка препроцессора — #if CAN_TOGGLE_COMMAND_LIST_BYPASS
5076   Возвращает bLatchedBypass
5077   Ветка препроцессора — #else
5078     Возвращает false
```

<a id="sym-1516274"></a>

## FRHICommandListExecutor::UseParallelAlgorithms

Source/Runtime/RHI/Public/RHICommandList.h, строка 5082 · function

```
bool FRHICommandListExecutor::UseParallelAlgorithms() const
```

AST · строки 5082–5089

```
5084 Ветка препроцессора — #if CAN_TOGGLE_COMMAND_LIST_BYPASS
5085   Возвращает bLatchedUseParallelAlgorithms
5086   Ветка препроцессора — #else
5087     Возвращает FApp::ShouldUseThreadingForPerformance() && !Bypass() && (GSupportsParallelRenderingTasksWithSeparateRHIThread || !IsRunningRHIInSeparateThread())
```

<a id="sym-1516275"></a>

## FRHICommandListExecutor::AreRHITasksActive

Source/Runtime/RHI/Public/RHICommandList.h, строка 5097 · prototype

```
bool FRHICommandListExecutor::AreRHITasksActive()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514083)

Комментарий исходника

```

Returns true if any RHI dispatch, translate or submission tasks are currently running.
This works regardless of engine threading mode (i.e. with or without an RHI thread and parallel translate).

When this function returns false, we can be sure there are no threads active within the platform RHI, besides the render thread.
```

<a id="sym-1516276"></a>

## FRHICommandListExecutor::AddNextDispatchPrerequisite

Source/Runtime/RHI/Public/RHICommandList.h, строка 5104 · prototype

```
void FRHICommandListExecutor::AddNextDispatchPrerequisite(FGraphEventRef Prereq)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514049)

Комментарий исходника

```

Adds a prerequisite for subsequent Submit dispatch tasks.

This function should only be called from the render thread.
```

<a id="sym-1516277"></a>

## FRHICommandListExecutor::GetCompletionEvent

Source/Runtime/RHI/Public/RHICommandList.h, строка 5111 · function

```
const FGraphEventRef & FRHICommandListExecutor::GetCompletionEvent() const
```

Границы Ctags · строки 5111–5114

```
5113 Возвращает CompletionEvent
```

<a id="sym-1516278"></a>

## FRHICommandListExecutor::FTaskPipe::LaunchTask

Source/Runtime/RHI/Public/RHICommandList.h, строка 5141 · prototype

```
FGraphEventRef FRHICommandListExecutor::FTaskPipe::LaunchTask(FTask * Task) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514041)

<a id="sym-1516279"></a>

## FRHICommandListExecutor::FTaskPipe::Execute

Source/Runtime/RHI/Public/RHICommandList.h, строка 5142 · prototype

```
void FRHICommandListExecutor::FTaskPipe::Execute(FTask * Task,FGraphEventRef const & CurrentEvent) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514045)

<a id="sym-1516280"></a>

## FRHICommandListExecutor::FTaskPipe::ITask::ExtendTask

Source/Runtime/RHI/Public/RHICommandList.h, строка 5150 · prototype

```
void FRHICommandListExecutor::FTaskPipe::ITask::ExtendTask(FGraphEventArray && NewPrereqs,FFunc && NewLambda)
```

Явное объявление · строки 5150–5150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516281"></a>

## FRHICommandListExecutor::FTaskPipe::Enqueue

Source/Runtime/RHI/Public/RHICommandList.h, строка 5154 · prototype

```
void FRHICommandListExecutor::FTaskPipe::Enqueue(ENamedThreads::Type NamedThread,FGraphEventArray && Prereqs,FFunc && Lambda)
```

Комментарий исходника

```
Enqueues the given lambda to run on the named thread.
```

<a id="sym-1516282"></a>

## FRHICommandListExecutor::FTaskPipe::Close

Source/Runtime/RHI/Public/RHICommandList.h, строка 5157 · prototype

```
FGraphEventRef FRHICommandListExecutor::FTaskPipe::Close()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514044)

Комментарий исходника

```
Returns a graph event that will be signalled once all work submitted prior to calling Close() has completed.
```

<a id="sym-1516283"></a>

## FRHICommandListExecutor::FTaskPipe::CleanupGraphEvents

Source/Runtime/RHI/Public/RHICommandList.h, строка 5159 · function

```
void FRHICommandListExecutor::FTaskPipe::CleanupGraphEvents()
```

Выполняет присваивание LastEvent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5159–5162

```
5161 Записывает в LastEvent значение nullptr
```

<a id="sym-1516284"></a>

## FRHICommandListExecutor::FTranslateState::EnqueueTranslateTask

Source/Runtime/RHI/Public/RHICommandList.h, строка 5203 · prototype

```
FTaskPipe * FRHICommandListExecutor::FTranslateState::EnqueueTranslateTask(FGraphEventArray && Prereqs,FTaskPipe::FFunc && Lambda)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514051)

<a id="sym-1516285"></a>

## FRHICommandListExecutor::FTranslateState::Translate_ExecuteCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 5205 · prototype

```
void FRHICommandListExecutor::FTranslateState::Translate_ExecuteCommandList(FRHICommandListBase * CmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514062)

<a id="sym-1516286"></a>

## FRHICommandListExecutor::FTranslateState::Translate_CloseChain

Source/Runtime/RHI/Public/RHICommandList.h, строка 5206 · prototype

```
void FRHICommandListExecutor::FTranslateState::Translate_CloseChain()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514063)

<a id="sym-1516287"></a>

## FRHICommandListExecutor::FTranslateState::FTranslateState

Source/Runtime/RHI/Public/RHICommandList.h, строка 5208 · prototype

```
FRHICommandListExecutor::FTranslateState::FTranslateState(const FSubmitState & SubmitState,FRHICommandListBase * FirstCmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514053)

<a id="sym-1516288"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_ProcessCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 5252 · prototype

```
void FRHICommandListExecutor::FSubmitState::Dispatch_ProcessCommandList(FRHICommandListBase * CmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514054)

<a id="sym-1516289"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_PrepareBreadcrumbs

Source/Runtime/RHI/Public/RHICommandList.h, строка 5253 · prototype

```
void FRHICommandListExecutor::FSubmitState::Dispatch_PrepareBreadcrumbs(FRHICommandListBase * CmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514061)

<a id="sym-1516290"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_CloseTranslateChain

Source/Runtime/RHI/Public/RHICommandList.h, строка 5254 · prototype

```
FGraphEventRef FRHICommandListExecutor::FSubmitState::Dispatch_CloseTranslateChain(bool bLastChainInSubmission,uint32 RTSubmissionID)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514056)

<a id="sym-1516291"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_CloseSubmission

Source/Runtime/RHI/Public/RHICommandList.h, строка 5255 · prototype

```
void FRHICommandListExecutor::FSubmitState::Dispatch_CloseSubmission(TOptional<int64> LocalStatsFrame,uint32 RTSubmissionID)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514059)

<a id="sym-1516292"></a>

## FRHICommandListExecutor::FSubmitState::Submit_SubmitToGPU

Source/Runtime/RHI/Public/RHICommandList.h, строка 5257 · prototype

```
void FRHICommandListExecutor::FSubmitState::Submit_SubmitToGPU(FTranslateState * First,FTaskPipe::ITask & Task,uint64 TracingSubmissionID)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514064)

<a id="sym-1516293"></a>

## FRHICommandListExecutor::FSubmitState::Submit_Close

Source/Runtime/RHI/Public/RHICommandList.h, строка 5258 · prototype

```
void FRHICommandListExecutor::FSubmitState::Submit_Close(const FCloseArgs & Args)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514066)

<a id="sym-1516294"></a>

## FRHICommandListExecutor::EnqueueDispatchTask

Source/Runtime/RHI/Public/RHICommandList.h, строка 5269 · prototype

```
void FRHICommandListExecutor::EnqueueDispatchTask(FGraphEventArray && Prereqs,FTaskPipe::FFunc && Lambda)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514050)

<a id="sym-1516295"></a>

## FRHICommandListExecutor::EnqueueSubmitTask

Source/Runtime/RHI/Public/RHICommandList.h, строка 5270 · prototype

```
void FRHICommandListExecutor::EnqueueSubmitTask(FGraphEventArray && Prereqs,FTaskPipe::FFunc && Lambda)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514052)

<a id="sym-1516296"></a>

## FRHICommandListExecutor::AllowParallel

Source/Runtime/RHI/Public/RHICommandList.h, строка 5292 · prototype

```
bool FRHICommandListExecutor::AllowParallel() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514048)

<a id="sym-1516297"></a>

## FRenderTask::GetDesiredThread

Source/Runtime/RHI/Public/RHICommandList.h, строка 5302 · function

```
ENamedThreads::Type FRenderTask::GetDesiredThread()
```

Возвращает результат CPrio_SceneRenderingTask.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5302–5305

```
5304 Возвращает CPrio_SceneRenderingTask.Get()
```

<a id="sym-1516298"></a>

## FRHICommandListImmediate::Get

Source/Runtime/RHI/Public/RHICommandList.h, строка 5308 · function

```
FRHICommandListImmediate & FRHICommandListImmediate::Get()
```

Границы Ctags · строки 5308–5312

```
5310 Вызывает check(IsInRenderingThread())
5311 Возвращает FRHICommandListExecutor::GetImmediateCommandList()
```

<a id="sym-1516299"></a>

## FRHICommandListExecutor::GetImmediateCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 5314 · function

```
FRHICommandListImmediate & FRHICommandListExecutor::GetImmediateCommandList()
```

Границы Ctags · строки 5314–5319

```
5318 Возвращает GRHICommandList.CommandListImmediate
```

<a id="sym-1516300"></a>

## RHICreateTextureReference

Source/Runtime/RHI/Public/RHICommandList.h, строка 5322 · function

```
FTextureReferenceRHIRef RHICreateTextureReference(FRHITexture * InReferencedTexture=nullptr)
```

AST · строки 5322–5325

```
5324 Возвращает FRHICommandListImmediate::Get().CreateTextureReference(InReferencedTexture)
```

<a id="sym-1516301"></a>

## RHIUpdateTextureReference

Source/Runtime/RHI/Public/RHICommandList.h, строка 5328 · function

```
void RHIUpdateTextureReference(FRHITextureReference * TextureRef,FRHITexture * NewTexture)
```

AST · строки 5328–5331

```
5330 Вызывает FRHICommandListImmediate::Get().UpdateTextureReference(TextureRef, NewTexture)
```

<a id="sym-1516302"></a>

## RHIClearTextureReference

Source/Runtime/RHI/Public/RHICommandList.h, строка 5334 · function

```
void RHIClearTextureReference(FRHITextureReference * TextureRef)
```

AST · строки 5334–5337

```
5336 Вызывает FRHICommandListImmediate::Get().UpdateTextureReference(TextureRef, nullptr)
```

<a id="sym-1516303"></a>

## RHICreateTexture

Source/Runtime/RHI/Public/RHICommandList.h, строка 5340 · function

```
FTextureRHIRef RHICreateTexture(const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 5340–5343

```
5342 Возвращает FRHICommandListImmediate::Get().CreateTexture(CreateDesc)
```

<a id="sym-1516304"></a>

## RHIAsyncCreateTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5345 · function

```
FTextureRHIRef RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

AST · строки 5345–5350

```
5347 Вызывает LLM_SCOPE(EnumHasAnyFlags(Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable) ? ELLMTag::RenderTargets : ELLMTag::Textures)
5348 Объявляет — const ERHIAccess ResourceState = InResourceState == ERHIAccess::Unknown ? RHIGetDefaultResourceState((ETextureCreateFlags)Flags, InitialMipData != nullptr) : InResourceState;
5349 Возвращает GDynamicRHI->RHIAsyncCreateTexture2D(SizeX, SizeY, Format, NumMips, Flags, ResourceState, InitialMipData, NumInitialMips, DebugName, OutCompletionEvent)
```

<a id="sym-1516305"></a>

## RHIAsyncReallocateTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5353 · function

```
FTextureRHIRef RHIAsyncReallocateTexture2D(FRHITexture * Texture2D,int32 NewMipCount,int32 NewSizeX,int32 NewSizeY,FThreadSafeCounter * RequestStatus)
```

AST · строки 5353–5356

```
5355 Возвращает FRHICommandListExecutor::GetImmediateCommandList().AsyncReallocateTexture2D(Texture2D, NewMipCount, NewSizeX, NewSizeY, RequestStatus)
```

<a id="sym-1516306"></a>

## RHILockTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5359 · function

```
void * RHILockTexture2D(FRHITexture * Texture,uint32 MipIndex,EResourceLockMode LockMode,uint32 & DestStride,bool bLockWithinMiptail,bool bFlushRHIThread=true,uint64 * OutLockedByteCount=nullptr)
```

AST · строки 5359–5362

```
5361 Возвращает FRHICommandListExecutor::GetImmediateCommandList().LockTexture2D(Texture, MipIndex, LockMode, DestStride, bLockWithinMiptail, bFlushRHIThread, OutLockedByteCount)
```

<a id="sym-1516307"></a>

## RHIUnlockTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5365 · function

```
void RHIUnlockTexture2D(FRHITexture * Texture,uint32 MipIndex,bool bLockWithinMiptail,bool bFlushRHIThread=true)
```

AST · строки 5365–5368

```
5367 Вызывает FRHICommandListExecutor::GetImmediateCommandList().UnlockTexture2D(Texture, MipIndex, bLockWithinMiptail, bFlushRHIThread)
```

<a id="sym-1516308"></a>

## RHILockTexture2DArray

Source/Runtime/RHI/Public/RHICommandList.h, строка 5371 · function

```
void * RHILockTexture2DArray(FRHITexture * Texture,uint32 TextureIndex,uint32 MipIndex,EResourceLockMode LockMode,uint32 & DestStride,bool bLockWithinMiptail)
```

AST · строки 5371–5374

```
5373 Возвращает FRHICommandListExecutor::GetImmediateCommandList().LockTexture2DArray(Texture, TextureIndex, MipIndex, LockMode, DestStride, bLockWithinMiptail)
```

<a id="sym-1516309"></a>

## RHIUnlockTexture2DArray

Source/Runtime/RHI/Public/RHICommandList.h, строка 5377 · function

```
void RHIUnlockTexture2DArray(FRHITexture * Texture,uint32 TextureIndex,uint32 MipIndex,bool bLockWithinMiptail)
```

AST · строки 5377–5380

```
5379 Вызывает FRHICommandListExecutor::GetImmediateCommandList().UnlockTexture2DArray(Texture, TextureIndex, MipIndex, bLockWithinMiptail)
```

<a id="sym-1516310"></a>

## RHILockTextureCubeFace

Source/Runtime/RHI/Public/RHICommandList.h, строка 5383 · function

```
void * RHILockTextureCubeFace(FRHITexture * Texture,uint32 FaceIndex,uint32 ArrayIndex,uint32 MipIndex,EResourceLockMode LockMode,uint32 & DestStride,bool bLockWithinMiptail)
```

AST · строки 5383–5386

```
5385 Возвращает FRHICommandListExecutor::GetImmediateCommandList().LockTextureCubeFace(Texture, FaceIndex, ArrayIndex, MipIndex, LockMode, DestStride, bLockWithinMiptail)
```

<a id="sym-1516311"></a>

## RHIUnlockTextureCubeFace

Source/Runtime/RHI/Public/RHICommandList.h, строка 5389 · function

```
void RHIUnlockTextureCubeFace(FRHITexture * Texture,uint32 FaceIndex,uint32 ArrayIndex,uint32 MipIndex,bool bLockWithinMiptail)
```

AST · строки 5389–5392

```
5391 Вызывает FRHICommandListExecutor::GetImmediateCommandList().UnlockTextureCubeFace(Texture, FaceIndex, ArrayIndex, MipIndex, bLockWithinMiptail)
```

<a id="sym-1516312"></a>

## RHIUpdateTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5395 · function

```
void RHIUpdateTexture2D(FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST · строки 5395–5398

```
5397 Вызывает FRHICommandListExecutor::GetImmediateCommandList().UpdateTexture2D(Texture, MipIndex, UpdateRegion, SourcePitch, SourceData)
```

<a id="sym-1516313"></a>

## RHIBeginUpdateTexture3D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5401 · function

```
FUpdateTexture3DData RHIBeginUpdateTexture3D(FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

AST · строки 5401–5404

```
5403 Возвращает FRHICommandListExecutor::GetImmediateCommandList().BeginUpdateTexture3D(Texture, MipIndex, UpdateRegion)
```

<a id="sym-1516314"></a>

## RHIEndUpdateTexture3D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5407 · function

```
void RHIEndUpdateTexture3D(FUpdateTexture3DData & UpdateData)
```

AST · строки 5407–5410

```
5409 Вызывает FRHICommandListExecutor::GetImmediateCommandList().EndUpdateTexture3D(UpdateData)
```

<a id="sym-1516315"></a>

## RHIEndMultiUpdateTexture3D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5413 · function

```
void RHIEndMultiUpdateTexture3D(TArray<FUpdateTexture3DData> & UpdateDataArray)
```

AST · строки 5413–5416

```
5415 Вызывает FRHICommandListExecutor::GetImmediateCommandList().EndMultiUpdateTexture3D(UpdateDataArray)
```

<a id="sym-1516316"></a>

## RHIUpdateTexture3D

Source/Runtime/RHI/Public/RHICommandList.h, строка 5419 · function

```
void RHIUpdateTexture3D(FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

AST · строки 5419–5422

```
5421 Вызывает FRHICommandListExecutor::GetImmediateCommandList().UpdateTexture3D(Texture, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData)
```

<a id="sym-1516317"></a>

## RHIFlushResources

Source/Runtime/RHI/Public/RHICommandList.h, строка 5425 · function

```
void RHIFlushResources()
```

AST · строки 5425–5428

```
5427 Вызывает FRHICommandListExecutor::GetImmediateCommandList().ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-1516318"></a>

## RHIVirtualTextureSetFirstMipInMemory

Source/Runtime/RHI/Public/RHICommandList.h, строка 5431 · function

```
void RHIVirtualTextureSetFirstMipInMemory(FRHITexture * Texture,uint32 FirstMip)
```

AST · строки 5431–5434

```
5433 Вызывает FRHICommandListExecutor::GetImmediateCommandList().VirtualTextureSetFirstMipInMemory(Texture, FirstMip)
```

<a id="sym-1516319"></a>

## RHIVirtualTextureSetFirstMipVisible

Source/Runtime/RHI/Public/RHICommandList.h, строка 5437 · function

```
void RHIVirtualTextureSetFirstMipVisible(FRHITexture * Texture,uint32 FirstMip)
```

AST · строки 5437–5440

```
5439 Вызывает FRHICommandListExecutor::GetImmediateCommandList().VirtualTextureSetFirstMipVisible(Texture, FirstMip)
```

<a id="sym-1516320"></a>

## RHIGetNativeDevice

Source/Runtime/RHI/Public/RHICommandList.h, строка 5442 · function

```
void * RHIGetNativeDevice()
```

AST · строки 5442–5445

```
5444 Возвращает FRHICommandListExecutor::GetImmediateCommandList().GetNativeDevice()
```

<a id="sym-1516321"></a>

## RHIGetNativePhysicalDevice

Source/Runtime/RHI/Public/RHICommandList.h, строка 5448 · function

```
void * RHIGetNativePhysicalDevice()
```

AST с фрагментами · строки 5448–5453

```
5450 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FRHICommandListExecutor::GetImmediateCommandList().GetNativePhysicalDevice();
5452 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1516322"></a>

## RHIGetNativeGraphicsQueue

Source/Runtime/RHI/Public/RHICommandList.h, строка 5456 · function

```
void * RHIGetNativeGraphicsQueue()
```

AST с фрагментами · строки 5456–5461

```
5458 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FRHICommandListExecutor::GetImmediateCommandList().GetNativeGraphicsQueue();
5460 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1516323"></a>

## RHIGetNativeComputeQueue

Source/Runtime/RHI/Public/RHICommandList.h, строка 5464 · function

```
void * RHIGetNativeComputeQueue()
```

AST с фрагментами · строки 5464–5469

```
5466 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FRHICommandListExecutor::GetImmediateCommandList().GetNativeComputeQueue();
5468 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1516324"></a>

## RHIGetNativeInstance

Source/Runtime/RHI/Public/RHICommandList.h, строка 5472 · function

```
void * RHIGetNativeInstance()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 5472–5475

```
5474 Возвращает nullptr
```

<a id="sym-1516325"></a>

## RHIGetNativeCommandBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 5481 · function

```
void * RHIGetNativeCommandBuffer()
```

AST с фрагментами · строки 5481–5486

```
5483 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FRHICommandListExecutor::GetImmediateCommandList().GetNativeCommandBuffer();
5485 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1516326"></a>

## RHICreateShaderLibrary

Source/Runtime/RHI/Public/RHICommandList.h, строка 5488 · function

```
FRHIShaderLibraryRef RHICreateShaderLibrary(EShaderPlatform Platform,FString const & FilePath,FString const & Name)
```

Возвращает результат GDynamicRHI->RHICreateShaderLibrary с аргументами Platform, FilePath, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5488–5491

```
5490 Возвращает GDynamicRHI->RHICreateShaderLibrary(Platform, FilePath, Name)
```

<a id="sym-1516327"></a>

## RHILockStagingBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 5494 · function

```
void * RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,uint32 Offset,uint32 Size)
```

AST · строки 5494–5497

```
5496 Возвращает FRHICommandListExecutor::GetImmediateCommandList().LockStagingBuffer(StagingBuffer, Offset, Size)
```

<a id="sym-1516328"></a>

## RHILockStagingBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 5500 · function

```
void * RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 Size)
```

AST · строки 5500–5503

```
5502 Возвращает FRHICommandListExecutor::GetImmediateCommandList().LockStagingBuffer(StagingBuffer, Fence, Offset, Size)
```

<a id="sym-1516329"></a>

## RHIUnlockStagingBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 5506 · function

```
void RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

AST · строки 5506–5509

```
5508 Вызывает FRHICommandListExecutor::GetImmediateCommandList().UnlockStagingBuffer(StagingBuffer)
```

<a id="sym-1516330"></a>

## RHICreateRayTracingGeometry

Source/Runtime/RHI/Public/RHICommandList.h, строка 5511 · function

```
FRayTracingGeometryRHIRef RHICreateRayTracingGeometry(const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 5511–5514

```
5513 Возвращает FRHICommandListExecutor::GetImmediateCommandList().CreateRayTracingGeometry(Initializer)
```

<a id="sym-1516331"></a>

## RHICalcRayTracingGeometrySize

Source/Runtime/RHI/Public/RHICommandList.h, строка 5516 · function

```
FRayTracingAccelerationStructureSize RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

Возвращает результат GDynamicRHI->RHICalcRayTracingGeometrySize с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5516–5519

```
5518 Возвращает GDynamicRHI->RHICalcRayTracingGeometrySize(Initializer)
```

<a id="sym-1516332"></a>

## RHICalcRayTracingClusterOperationSize

Source/Runtime/RHI/Public/RHICommandList.h, строка 5521 · function

```
FRayTracingClusterOperationSize RHICalcRayTracingClusterOperationSize(const FRayTracingClusterOperationInitializer & Initializer)
```

Возвращает результат GDynamicRHI->RHICalcRayTracingClusterOperationSize с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5521–5524

```
5523 Возвращает GDynamicRHI->RHICalcRayTracingClusterOperationSize(Initializer)
```

<a id="sym-1516333"></a>

## RHIGetRayTracingGeometryOfflineMetadata

Source/Runtime/RHI/Public/RHICommandList.h, строка 5526 · function

```
FRayTracingAccelerationStructureOfflineMetadata RHIGetRayTracingGeometryOfflineMetadata(const FRayTracingGeometryOfflineDataHeader & OfflineDataHeader)
```

Возвращает результат GDynamicRHI->RHIGetRayTracingGeometryOfflineMetadata с аргументами OfflineDataHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5526–5529

```
5528 Возвращает GDynamicRHI->RHIGetRayTracingGeometryOfflineMetadata(OfflineDataHeader)
```

<a id="sym-1516334"></a>

## RHIBindDebugLabelName

Source/Runtime/RHI/Public/RHICommandList.h, строка 5532 · function

```
void RHIBindDebugLabelName(FRHITexture * Texture,const TCHAR * Name)
```

AST · строки 5532–5535

```
5534 Вызывает FRHICommandListImmediate::Get().BindDebugLabelName(Texture, Name)
```

<a id="sym-1516335"></a>

## RHIBindDebugLabelName

Source/Runtime/RHI/Public/RHICommandList.h, строка 5538 · function

```
void RHIBindDebugLabelName(FRHIBuffer * Buffer,const TCHAR * Name)
```

AST · строки 5538–5541

```
5540 Вызывает FRHICommandListImmediate::Get().BindDebugLabelName(Buffer, Name)
```

<a id="sym-1516336"></a>

## RHIBindDebugLabelName

Source/Runtime/RHI/Public/RHICommandList.h, строка 5544 · function

```
void RHIBindDebugLabelName(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const TCHAR * Name)
```

AST · строки 5544–5547

```
5546 Вызывает FRHICommandListImmediate::Get().BindDebugLabelName(UnorderedAccessViewRHI, Name)
```

<a id="sym-1516337"></a>

## UE::RHI::CopySharedMips

Source/Runtime/RHI/Public/RHICommandList.h, строка 5557 · prototype

```
void UE::RHI::CopySharedMips(FRHICommandList & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DstTexture)
```

[Разбор связанной реализации](symbols-1514.md#sym-1514000)

Комментарий исходника

```

Copies shared mip levels from one texture to another.
Both textures must have full mip chains, share the same format, and have the same aspect ratio.
The source texture must be in the CopySrc state, and the destination texture must be in the CopyDest state.
```

<a id="sym-1516338"></a>

## UE::RHI::CopySharedMips_AssumeSRVMaskState

Source/Runtime/RHI/Public/RHICommandList.h, строка 5565 · prototype

```
void UE::RHI::CopySharedMips_AssumeSRVMaskState(FRHICommandList & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DstTexture)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514001)

Комментарий исходника

```

Same as CopySharedMips(), but assumes both source and destination textures are in the SRVMask state.
Adds transitions to move the textures to/from the CopySrc/CopyDest states, restoring SRVMask when done.

Provided for backwards compatibility. Caller should prefer CopySharedMips() with optimally batched transitions.
```

<a id="sym-1516339"></a>

## UE::RHI::ConvertRayTracingShaderBindings

Source/Runtime/RHI/Public/RHICommandList.h, строка 5569 · prototype

```
FRayTracingShaderBindings UE::RHI::ConvertRayTracingShaderBindings(const FRHIBatchedShaderParameters & BatchedParameters)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514118)

Комментарий исходника

```
Backwards compatibility adaptor to convert new FRHIBatchedShaderParameters to legacy FRayTracingShaderBindings.
This function will be deprecated in a future release, once legacy FRayTracingShaderBindings is removed.
```

<a id="sym-1516340"></a>

## FRHICommandListBase::IsImmediate

Source/Runtime/RHI/Public/RHICommandList.inl, строка 16 · function

```
bool FRHICommandListBase::IsImmediate() const
```

AST · строки 16–19

```
18 Возвращает PersistentState.bImmediate
```

<a id="sym-1516341"></a>

## FRHICommandListBase::GetAsImmediate

Source/Runtime/RHI/Public/RHICommandList.inl, строка 21 · function

```
FRHICommandListImmediate & FRHICommandListBase::GetAsImmediate()
```

Границы Ctags · строки 21–25

```
23 Вызывает checkf(IsImmediate(), TEXT("This operation expects the immediate command list."))
24 Возвращает static_cast<FRHICommandListImmediate&>(*this)
```

<a id="sym-1516342"></a>

## FRHICommandListBase::Bypass

Source/Runtime/RHI/Public/RHICommandList.inl, строка 27 · function

```
bool FRHICommandListBase::Bypass() const
```

AST · строки 27–34

```
29 Ветка препроцессора — #if CAN_TOGGLE_COMMAND_LIST_BYPASS
30   Возвращает GRHICommandList.Bypass() && IsImmediate()
31   Ветка препроцессора — #else
32     Возвращает false
```

<a id="sym-1516343"></a>

## FScopedRHIThreadStaller::FScopedRHIThreadStaller

Source/Runtime/RHI/Public/RHICommandList.inl, строка 36 · function

```
FScopedRHIThreadStaller::FScopedRHIThreadStaller(class FRHICommandListImmediate & InImmed,bool bDoStall)
```

AST · строки 36–47

```
37 Инициализирует — : Immed(nullptr)
39 Если (bDoStall && IsRunningRHIInSeparateThread())
41   Вызывает check(IsInRenderingThread())
42   Если (InImmed.StallRHIThread())
44     Записывает в Immed значение &InImmed
```

<a id="sym-1516344"></a>

## FScopedRHIThreadStaller::~FScopedRHIThreadStaller

Source/Runtime/RHI/Public/RHICommandList.inl, строка 49 · function

```
FScopedRHIThreadStaller::~FScopedRHIThreadStaller()
```

AST · строки 49–55

```
51 Если (Immed)
53   Вызывает Immed->UnStallRHIThread()
```

<a id="sym-1516345"></a>

## PipelineStateCache::FlushResources

Source/Runtime/RHI/Public/RHICommandList.inl, строка 60 · prototype

```
void PipelineStateCache::FlushResources()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513852)

Комментарий исходника

```
Evicts unused state entries based on r.pso.evictiontime time. Called in RHICommandList::BeginFrame
```

<a id="sym-1516346"></a>

## FRHIComputeCommandList::SubmitCommandsHint

Source/Runtime/RHI/Public/RHICommandList.inl, строка 63 · function

```
void FRHIComputeCommandList::SubmitCommandsHint()
```

AST с фрагментами · строки 63–71

```
65 Если (IsImmediate())
67   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS static_cast<FRHICommandListImmediate&>(*this).SubmitCommandsHint();
69   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1516347"></a>

## FRHICommandListIterator::FRHICommandListIterator

Source/Runtime/RHI/Public/RHICommandList.inl, строка 77 · function

```
FRHICommandListIterator::FRHICommandListIterator(FRHICommandListBase & CmdList)
```

AST · строки 77–84

```
79 Записывает в CmdPtr значение CmdList.Root
80 Ветка препроцессора — #if DO_CHECK
81   Записывает в NumCommands значение 0
82   Записывает в CmdListNumCommands значение CmdList.NumCommands
```

<a id="sym-1516348"></a>

## FRHICommandListIterator::~FRHICommandListIterator

Source/Runtime/RHI/Public/RHICommandList.inl, строка 85 · function

```
FRHICommandListIterator::~FRHICommandListIterator()
```

AST · строки 85–90

```
87 Ветка препроцессора — #if DO_CHECK
88   Вызывает checkf(CmdListNumCommands == NumCommands, TEXT("Missed %d Commands!"), CmdListNumCommands - NumCommands)
```

<a id="sym-1516349"></a>

## FRHICommandListIterator::HasCommandsLeft

Source/Runtime/RHI/Public/RHICommandList.inl, строка 92 · function

```
bool FRHICommandListIterator::HasCommandsLeft() const
```

AST · строки 92–95

```
94 Возвращает !!CmdPtr
```

<a id="sym-1516350"></a>

## FRHICommandListIterator::NextCommand

Source/Runtime/RHI/Public/RHICommandList.inl, строка 97 · function

```
FRHICommandBase * FRHICommandListIterator::NextCommand()
```

AST · строки 97–105

```
99 Объявляет — FRHICommandBase* RHICmd = CmdPtr;
100 Записывает в CmdPtr значение RHICmd->Next
101 Ветка препроцессора — #if DO_CHECK
102   Операция — NumCommands++
104 Возвращает RHICmd
```

<a id="sym-1516351"></a>

## FRHICommandListScopedFence::FRHICommandListScopedFence

Source/Runtime/RHI/Public/RHICommandList.inl, строка 116 · function

```
FRHICommandListScopedFence::FRHICommandListScopedFence(FRHICommandListBase & RHICmdList)
```

AST · строки 116–121

```
117 Инициализирует — : RHICmdList(RHICmdList) , Previous(RHICmdList.PersistentState.CurrentFenceScope)
120 Записывает в RHICmdList.PersistentState.CurrentFenceScope значение this
```

<a id="sym-1516352"></a>

## FRHICommandListScopedFence::~FRHICommandListScopedFence

Source/Runtime/RHI/Public/RHICommandList.inl, строка 123 · function

```
FRHICommandListScopedFence::~FRHICommandListScopedFence()
```

AST · строки 123–132

```
125 Если (bFenceRequested)
127   Записывает в RHICmdList.PersistentState.CurrentFenceScope значение nullptr
128   Вызывает RHICmdList.RHIThreadFence(true)
131 Записывает в RHICmdList.PersistentState.CurrentFenceScope значение Previous
```

<a id="sym-1516353"></a>

## FRHICommandListScopedPipelineGuard::FRHICommandListScopedPipelineGuard

Source/Runtime/RHI/Public/RHICommandList.inl, строка 134 · function

```
FRHICommandListScopedPipelineGuard::FRHICommandListScopedPipelineGuard(FRHICommandListBase & RHICmdList)
```

AST · строки 134–142

```
135 Инициализирует — : RHICmdList(RHICmdList)
137 Если (RHICmdList.GetPipeline() == ERHIPipeline::None)
139   Вызывает RHICmdList.SwitchPipeline(ERHIPipeline::Graphics)
140   Записывает в bPipelineSet значение true
```

<a id="sym-1516354"></a>

## FRHICommandListScopedPipelineGuard::~FRHICommandListScopedPipelineGuard

Source/Runtime/RHI/Public/RHICommandList.inl, строка 144 · function

```
FRHICommandListScopedPipelineGuard::~FRHICommandListScopedPipelineGuard()
```

AST · строки 144–150

```
146 Если (bPipelineSet)
148   Вызывает RHICmdList.SwitchPipeline(ERHIPipeline::None)
```

<a id="sym-1516355"></a>

## FRHICommandListScopedAllowExtraTransitions::FRHICommandListScopedAllowExtraTransitions

Source/Runtime/RHI/Public/RHICommandList.inl, строка 152 · function

```
FRHICommandListScopedAllowExtraTransitions::FRHICommandListScopedAllowExtraTransitions(FRHICommandListBase & RHICmdList,bool bInAllowExtraTransitions)
```

AST · строки 152–156

```
153 Инициализирует — : RHICmdList(RHICmdList)
155 Записывает в bAllowExtraTransitions значение RHICmdList.SetAllowExtraTransitions(bInAllowExtraTransitions)
```

<a id="sym-1516356"></a>

## FRHICommandListScopedAllowExtraTransitions::~FRHICommandListScopedAllowExtraTransitions

Source/Runtime/RHI/Public/RHICommandList.inl, строка 158 · function

```
FRHICommandListScopedAllowExtraTransitions::~FRHICommandListScopedAllowExtraTransitions()
```

Передаёт управление RHICmdList.SetAllowExtraTransitions с аргументами bAllowExtraTransitions. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает RHICmdList.SetAllowExtraTransitions(bAllowExtraTransitions)
```

<a id="sym-1516357"></a>

## FRHIResourceReplaceBatcher::~FRHIResourceReplaceBatcher

Source/Runtime/RHI/Public/RHICommandList.inl, строка 163 · function

```
FRHIResourceReplaceBatcher::~FRHIResourceReplaceBatcher()
```

AST · строки 163–166

```
165 Вызывает RHICmdList.ReplaceResources(MoveTemp(Infos))
```

<a id="sym-1516358"></a>

## UE::RHI::Breadcrumbs::Private::GetRHICmdList

Source/Runtime/RHI/Public/RHICommandList.inl, строка 172 · function

```
FRHIComputeCommandList & UE::RHI::Breadcrumbs::Private::GetRHICmdList(FRHIComputeCommandList & RHICmdList)
```

Границы Ctags · строки 172–172

```
172 Возвращает RHICmdList
```

<a id="sym-1516359"></a>

## UE::RHI::Breadcrumbs::Private::GetRHICmdList

Source/Runtime/RHI/Public/RHICommandList.inl, строка 173 · function

```
FRHIComputeCommandList & UE::RHI::Breadcrumbs::Private::GetRHICmdList(IRHIComputeContext & RHIContext)
```

Границы Ctags · строки 173–173

```
173 Возвращает static_cast<FRHIComputeCommandList&>(RHIContext.GetExecutingCommandList())
```

<a id="sym-1516360"></a>

## UE::RHI::Breadcrumbs::Private::GetSafeBreadcrumbPath

Source/Runtime/RHI/Public/RHICommandList.inl, строка 175 · function

```
FString UE::RHI::Breadcrumbs::Private::GetSafeBreadcrumbPath(auto && RHICmdList_Or_RHIContext)
```

AST · строки 175–180

```
177 Объявляет — FRHICommandListBase& RHICmdList = GetRHICmdList(RHICmdList_Or_RHIContext);
178 Объявляет — FRHIBreadcrumbNode* Node = RHICmdList.GetCurrentBreadcrumbRef();
179 Возвращает Node ? Node->GetFullPath() : TEXT("NoBreadcrumb")
```

<a id="sym-1516361"></a>

## FRHIBreadcrumbAllocator::AllocBreadcrumb

Source/Runtime/RHI/Public/RHICommandList.inl, строка 184 · function

```
FRHIBreadcrumbNode * FRHIBreadcrumbAllocator::AllocBreadcrumb(TRHIBreadcrumbInitializer<TDesc,TValues...> const & Args)
```

AST · строки 184–202

```
186 Объявляет — TDesc const* Desc = std::get<0>(Args);
187 Если (!Desc)
189   Возвращает nullptr
192 Объявляет — UE::RHI::GPUProfiler::FGPUStat* GPUStat = std::get<2>(Args);
194 Возвращает std::apply([&](auto&&... Values) { using TType = UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb<TDesc>; static_assert(std::is_trivially_destructible<TType>::value, "Only trivially destructable types may be used with the RHI breadcrumb allocator."); void* Addr = Inner.Alloc(sizeof(TType), alignof(TType)); return new (Addr) TType(*this, *Desc, GPUStat, std::forward<decltype(Values)>(Values)...); }, std::get<1>(Args))
```

<a id="sym-1516362"></a>

## FRHIBreadcrumbAllocator::AllocBreadcrumb::__anoneb28af870102

Source/Runtime/RHI/Public/RHICommandList.inl, строка 195 · function

```
FRHIBreadcrumbAllocator::AllocBreadcrumb::__anoneb28af870102(auto&&... Values)
```

Лямбда AST · строки 195–201

```
194 Захват лямбды — [&]
196 Операция — using TType = UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb<TDesc>;
197 Операция — static_assert(std::is_trivially_destructible<TType>::value, "Only trivially destructable types may be used with the RHI breadcrumb allocator.");
199 Объявляет — void* Addr = Inner.Alloc(sizeof(TType), alignof(TType));
200 Возвращает new (Addr) TType(*this, *Desc, GPUStat, std::forward<decltype(Values)>(Values)...)
```

<a id="sym-1516363"></a>

## FRHIBreadcrumbScope::FRHIBreadcrumbScope

Source/Runtime/RHI/Public/RHICommandList.inl, строка 205 · function

```
FRHIBreadcrumbScope::FRHIBreadcrumbScope(FRHIComputeCommandList & RHICmdList,TRHIBreadcrumbInitializer<TDesc,TValues...> && Args)
```

AST · строки 205–207

```
206 Инициализирует — : FRHIBreadcrumbScope(RHICmdList, RHICmdList.GetBreadcrumbAllocator().AllocBreadcrumb(Args))
207 Пустое тело функции.
```

<a id="sym-1516364"></a>

## FRHIBreadcrumbScope::FRHIBreadcrumbScope

Source/Runtime/RHI/Public/RHICommandList.inl, строка 209 · function

```
FRHIBreadcrumbScope::FRHIBreadcrumbScope(FRHIComputeCommandList & RHICmdList,FRHIBreadcrumbNode * Node)
```

AST · строки 209–223

```
210 Инициализирует — : RHICmdList(RHICmdList) , Node(Node)
213 Если (Node)
215   Вызывает Node->SetParent(RHICmdList.PersistentState.LocalBreadcrumb)
216   Вызывает RHICmdList.BeginBreadcrumbCPU(Node, true)
218   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(RHICmdList.GetPipelines()))
220     Вызывает RHICmdList.BeginBreadcrumbGPU(Node, Pipeline)
```

<a id="sym-1516365"></a>

## FRHIBreadcrumbScope::~FRHIBreadcrumbScope

Source/Runtime/RHI/Public/RHICommandList.inl, строка 225 · function

```
FRHIBreadcrumbScope::~FRHIBreadcrumbScope()
```

AST · строки 225–236

```
227 Если (Node)
229   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(RHICmdList.GetPipelines()))
231     Вызывает RHICmdList.EndBreadcrumbGPU(Node, Pipeline)
234   Вызывает RHICmdList.EndBreadcrumbCPU(Node, true)
```

<a id="sym-1516366"></a>

## FRHIBreadcrumbEventManual::FRHIBreadcrumbEventManual

Source/Runtime/RHI/Public/RHICommandList.inl, строка 239 · function

```
FRHIBreadcrumbEventManual::FRHIBreadcrumbEventManual(FRHIComputeCommandList & RHICmdList,TRHIBreadcrumbInitializer<TDesc,TValues...> && Args)
```

AST · строки 239–253

```
240 Инициализирует — : Node(RHICmdList.GetBreadcrumbAllocator().AllocBreadcrumb(Args)) #if DO_CHECK , Pipeline(RHICmdList.GetPipeline()) , ThreadId(FPlatformTLS::GetCurrentThreadId())
246 Ветка препроцессора — #if DO_CHECK
247   Вызывает check(Pipeline != ERHIPipeline::None)
250 Вызывает Node->SetParent(RHICmdList.PersistentState.LocalBreadcrumb)
251 Вызывает RHICmdList.BeginBreadcrumbCPU(Node.Get(), true)
252 Вызывает RHICmdList.BeginBreadcrumbGPU(Node.Get(), RHICmdList.GetPipeline())
```

<a id="sym-1516367"></a>

## FRHIBreadcrumbEventManual::End

Source/Runtime/RHI/Public/RHICommandList.inl, строка 255 · function

```
void FRHIBreadcrumbEventManual::End(FRHIComputeCommandList & RHICmdList)
```

AST · строки 255–270

```
257 Вызывает checkf(Node, TEXT("Manual breadcrumb was already ended."))
258 Ветка препроцессора — #if DO_CHECK
259   Вызывает checkf(Pipeline == RHICmdList.GetPipeline(), TEXT("Manual breadcrumb was started and ended on different pipelines. Start: %s, End: %s") , *GetRHIPipelineName(Pipeline) , *GetRHIPipelineName(RHICmdList.GetPipeline()) )
264   Вызывает checkf(ThreadId == FPlatformTLS::GetCurrentThreadId(), TEXT("Manual breadcrumbs must be started and ended on the same thread."))
267 Вызывает RHICmdList.EndBreadcrumbGPU(Node.Get(), RHICmdList.GetPipeline())
268 Вызывает RHICmdList.EndBreadcrumbCPU(Node.Get(), true)
269 Записывает в Node значение {}
```

<a id="sym-1516368"></a>

## FRHIBreadcrumbEventManual::~FRHIBreadcrumbEventManual

Source/Runtime/RHI/Public/RHICommandList.inl, строка 272 · function

```
FRHIBreadcrumbEventManual::~FRHIBreadcrumbEventManual()
```

AST · строки 272–275

```
274 Вызывает checkf(!Node, TEXT("Manual breadcrumb was destructed before it was ended."))
```

<a id="sym-1516369"></a>

## TRHILambdaCommandMultiPipe::ExecuteAndDestruct

Source/Runtime/RHI/Public/RHICommandList.inl, строка 280 · function

```
void TRHILambdaCommandMultiPipe::ExecuteAndDestruct(FRHICommandListBase & CmdList)
```

AST · строки 280–294

```
282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_ON_CHANNEL(Name, RHICommandsChannel)
284 Объявляет — FRHIContextArray Contexts { InPlace, nullptr };
285 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(Pipelines))
287   Записывает в Contexts[Pipeline] значение CmdList.Contexts[Pipeline]
288   Вызывает check(Contexts[Pipeline])
292 Вызывает Lambda(static_cast<FRHIContextArray const&>(Contexts))
293 Вызывает Lambda.~LAMBDA()
```

<a id="sym-1516370"></a>

## FRHICommandSetGPUMask::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 55 · function

```
void FRHICommandSetGPUMask::Execute(FRHICommandListBase & CmdList)
```

AST · строки 55–70

```
57 Вызывает RHISTAT(SetGPUMask)
60 Записывает в CmdList.PersistentState.CurrentGPUMask значение GPUMask
63 Перебор — for (IRHIComputeContext* Context : CmdList.Contexts)
65   Если (Context)
67     Вызывает Context->RHISetGPUMask(GPUMask)
```

<a id="sym-1516371"></a>

## FRHICommandTransferResources::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 72 · function

```
void FRHICommandTransferResources::Execute(FRHICommandListBase & CmdList)
```

AST · строки 72–76

```
74 Вызывает RHISTAT(TransferResources)
75 Вызывает INTERNAL_DECORATOR_COMPUTE(RHITransferResources)(Params)
```

<a id="sym-1516372"></a>

## FRHICommandTransferResourceSignal::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 78 · function

```
void FRHICommandTransferResourceSignal::Execute(FRHICommandListBase & CmdList)
```

AST · строки 78–82

```
80 Вызывает RHISTAT(TransferResourceSignal)
81 Вызывает INTERNAL_DECORATOR_COMPUTE(RHITransferResourceSignal)(FenceDatas, SrcGPUMask)
```

<a id="sym-1516373"></a>

## FRHICommandTransferResourceWait::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 84 · function

```
void FRHICommandTransferResourceWait::Execute(FRHICommandListBase & CmdList)
```

AST · строки 84–88

```
86 Вызывает RHISTAT(TransferResourceWait)
87 Вызывает INTERNAL_DECORATOR_COMPUTE(RHITransferResourceWait)(FenceDatas)
```

<a id="sym-1516374"></a>

## FRHICommandCrossGPUTransfer::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 90 · function

```
void FRHICommandCrossGPUTransfer::Execute(FRHICommandListBase & CmdList)
```

AST · строки 90–94

```
92 Вызывает RHISTAT(CrossGPUTransfer)
93 Вызывает INTERNAL_DECORATOR_COMPUTE(RHICrossGPUTransfer)(Params, PreTransfer, PostTransfer)
```

<a id="sym-1516375"></a>

## FRHICommandCrossGPUTransferSignal::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 96 · function

```
void FRHICommandCrossGPUTransferSignal::Execute(FRHICommandListBase & CmdList)
```

AST · строки 96–100

```
98 Вызывает RHISTAT(CrossGPUTransferSignal)
99 Вызывает INTERNAL_DECORATOR_COMPUTE(RHICrossGPUTransferSignal)(Params, PreTransfer)
```

<a id="sym-1516376"></a>

## FRHICommandCrossGPUTransferWait::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 102 · function

```
void FRHICommandCrossGPUTransferWait::Execute(FRHICommandListBase & CmdList)
```

AST · строки 102–106

```
104 Вызывает RHISTAT(CrossGPUTransferWait)
105 Вызывает INTERNAL_DECORATOR_COMPUTE(RHICrossGPUTransferWait)(SyncPoints)
```

<a id="sym-1516377"></a>

## FRHICommandSetStencilRef::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 110 · function

```
void FRHICommandSetStencilRef::Execute(FRHICommandListBase & CmdList)
```

AST · строки 110–114

```
112 Вызывает RHISTAT(SetStencilRef)
113 Вызывает INTERNAL_DECORATOR(RHISetStencilRef)(StencilRef)
```

<a id="sym-1516378"></a>

## FRHICommandSetShaderParameters::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 116 · function

```
RHI_EXECUTE_API void FRHICommandSetShaderParameters::Execute(FRHICommandListBase & CmdList)
```

AST · строки 116–120

```
118 Вызывает RHISTAT(SetShaderParameters)
119 Вызывает INTERNAL_DECORATOR_COMPUTE(RHISetShaderParameters)(Shader, ParametersData, Parameters, ResourceParameters, BindlessParameters)
```

<a id="sym-1516379"></a>

## FRHICommandSetShaderParameters::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 122 · function

```
RHI_EXECUTE_API void FRHICommandSetShaderParameters::Execute(FRHICommandListBase & CmdList)
```

AST · строки 122–126

```
124 Вызывает RHISTAT(SetShaderParameters)
125 Вызывает INTERNAL_DECORATOR(RHISetShaderParameters)(Shader, ParametersData, Parameters, ResourceParameters, BindlessParameters)
```

<a id="sym-1516380"></a>

## FRHICommandSetShaderUnbinds::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 128 · function

```
RHI_EXECUTE_API void FRHICommandSetShaderUnbinds::Execute(FRHICommandListBase & CmdList)
```

AST · строки 128–132

```
130 Вызывает RHISTAT(SetShaderUnbinds)
131 Вызывает INTERNAL_DECORATOR_COMPUTE(RHISetShaderUnbinds)(Shader, Unbinds)
```

<a id="sym-1516381"></a>

## FRHICommandSetShaderUnbinds::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 134 · function

```
RHI_EXECUTE_API void FRHICommandSetShaderUnbinds::Execute(FRHICommandListBase & CmdList)
```

AST · строки 134–138

```
136 Вызывает RHISTAT(SetShaderUnbinds)
137 Вызывает INTERNAL_DECORATOR(RHISetShaderUnbinds)(Shader, Unbinds)
```

<a id="sym-1516382"></a>

## FRHICommandDrawPrimitive::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 140 · function

```
void FRHICommandDrawPrimitive::Execute(FRHICommandListBase & CmdList)
```

AST · строки 140–144

```
142 Вызывает RHISTAT(DrawPrimitive)
143 Вызывает INTERNAL_DECORATOR(RHIDrawPrimitive)(BaseVertexIndex, NumPrimitives, NumInstances)
```

<a id="sym-1516383"></a>

## FRHICommandDrawIndexedPrimitive::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 146 · function

```
void FRHICommandDrawIndexedPrimitive::Execute(FRHICommandListBase & CmdList)
```

AST · строки 146–150

```
148 Вызывает RHISTAT(DrawIndexedPrimitive)
149 Вызывает INTERNAL_DECORATOR(RHIDrawIndexedPrimitive)(IndexBuffer, BaseVertexIndex, FirstInstance, NumVertices, StartIndex, NumPrimitives, NumInstances)
```

<a id="sym-1516384"></a>

## FRHICommandSetBlendFactor::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 152 · function

```
void FRHICommandSetBlendFactor::Execute(FRHICommandListBase & CmdList)
```

AST · строки 152–156

```
154 Вызывает RHISTAT(SetBlendFactor)
155 Вызывает INTERNAL_DECORATOR(RHISetBlendFactor)(BlendFactor)
```

<a id="sym-1516385"></a>

## FRHICommandSetStreamSource::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 158 · function

```
void FRHICommandSetStreamSource::Execute(FRHICommandListBase & CmdList)
```

AST · строки 158–162

```
160 Вызывает RHISTAT(SetStreamSource)
161 Вызывает INTERNAL_DECORATOR(RHISetStreamSource)(StreamIndex, VertexBuffer, Offset)
```

<a id="sym-1516386"></a>

## FRHICommandSetViewport::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 164 · function

```
void FRHICommandSetViewport::Execute(FRHICommandListBase & CmdList)
```

AST · строки 164–168

```
166 Вызывает RHISTAT(SetViewport)
167 Вызывает INTERNAL_DECORATOR(RHISetViewport)(MinX, MinY, MinZ, MaxX, MaxY, MaxZ)
```

<a id="sym-1516387"></a>

## FRHICommandSetStereoViewport::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 170 · function

```
void FRHICommandSetStereoViewport::Execute(FRHICommandListBase & CmdList)
```

AST · строки 170–174

```
172 Вызывает RHISTAT(SetStereoViewport)
173 Вызывает INTERNAL_DECORATOR(RHISetStereoViewport)(LeftMinX, RightMinX, LeftMinY, RightMinY, MinZ, LeftMaxX, RightMaxX, LeftMaxY, RightMaxY, MaxZ)
```

<a id="sym-1516388"></a>

## FRHICommandSetScissorRect::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 176 · function

```
void FRHICommandSetScissorRect::Execute(FRHICommandListBase & CmdList)
```

AST · строки 176–180

```
178 Вызывает RHISTAT(SetScissorRect)
179 Вызывает INTERNAL_DECORATOR(RHISetScissorRect)(bEnable, MinX, MinY, MaxX, MaxY)
```

<a id="sym-1516389"></a>

## FRHICommandBeginRenderPass::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 182 · function

```
void FRHICommandBeginRenderPass::Execute(FRHICommandListBase & CmdList)
```

AST · строки 182–186

```
184 Вызывает RHISTAT(BeginRenderPass)
185 Вызывает INTERNAL_DECORATOR(RHIBeginRenderPass)(Info, Name)
```

<a id="sym-1516390"></a>

## FRHICommandEndRenderPass::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 188 · function

```
void FRHICommandEndRenderPass::Execute(FRHICommandListBase & CmdList)
```

AST · строки 188–192

```
190 Вызывает RHISTAT(EndRenderPass)
191 Вызывает INTERNAL_DECORATOR(RHIEndRenderPass)()
```

<a id="sym-1516391"></a>

## FRHICommandNextSubpass::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 194 · function

```
void FRHICommandNextSubpass::Execute(FRHICommandListBase & CmdList)
```

AST · строки 194–198

```
196 Вызывает RHISTAT(NextSubpass)
197 Вызывает INTERNAL_DECORATOR(RHINextSubpass)()
```

<a id="sym-1516392"></a>

## FRHICommandSetComputePipelineState::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 200 · function

```
void FRHICommandSetComputePipelineState::Execute(FRHICommandListBase & CmdList)
```

AST с фрагментами · строки 200–206

```
202 Вызывает RHISTAT(SetComputePipelineState)
203 Объявляет — extern RHI_API FRHIComputePipelineState* ExecuteSetComputePipelineState(FComputePipelineState* ComputePipelineState);
204 Объявляет — FRHIComputePipelineState* RHIComputePipelineState = ExecuteSetComputePipelineState(ComputePipelineState);
205 Вызывает INTERNAL_DECORATOR_COMPUTE(RHISetComputePipelineState)(RHIComputePipelineState)
```

<a id="sym-1516393"></a>

## FRHICommandSetGraphicsPipelineState::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 208 · function

```
void FRHICommandSetGraphicsPipelineState::Execute(FRHICommandListBase & CmdList)
```

AST · строки 208–214

```
210 Вызывает RHISTAT(SetGraphicsPipelineState)
211 Объявляет — extern FRHIGraphicsPipelineState* ExecuteSetGraphicsPipelineState(FGraphicsPipelineState* GraphicsPipelineState);
212 Объявляет — FRHIGraphicsPipelineState* RHIGraphicsPipelineState = ExecuteSetGraphicsPipelineState(GraphicsPipelineState);
213 Вызывает INTERNAL_DECORATOR(RHISetGraphicsPipelineState)(RHIGraphicsPipelineState, StencilRef, bApplyAdditionalState)
```

<a id="sym-1516394"></a>

## FRHICommandSetGraphicsPipelineStateFromInitializer::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 217 · function

```
void FRHICommandSetGraphicsPipelineStateFromInitializer::Execute(FRHICommandListBase & CmdList)
```

AST · строки 217–221

```
219 Вызывает RHISTAT(SetGraphicsPipelineStateFromInitializer)
220 Вызывает INTERNAL_DECORATOR(RHISetGraphicsPipelineState)(PsoInit, StencilRef, bApplyAdditionalState)
```

<a id="sym-1516395"></a>

## FRHICommandDispatchComputeShader::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 224 · function

```
void FRHICommandDispatchComputeShader::Execute(FRHICommandListBase & CmdList)
```

AST · строки 224–228

```
226 Вызывает RHISTAT(DispatchComputeShader)
227 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIDispatchComputeShader)(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
```

<a id="sym-1516396"></a>

## FRHICommandDispatchIndirectComputeShader::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 230 · function

```
void FRHICommandDispatchIndirectComputeShader::Execute(FRHICommandListBase & CmdList)
```

AST · строки 230–234

```
232 Вызывает RHISTAT(DispatchIndirectComputeShader)
233 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIDispatchIndirectComputeShader)(ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1516397"></a>

## FRHICommandDispatchComputeShaderBundle::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 236 · function

```
void FRHICommandDispatchComputeShaderBundle::Execute(FRHICommandListBase & CmdList)
```

AST с фрагментами · строки 236–251

```
238 Вызывает RHISTAT(DispatchShaderBundle)
239 Объявляет — extern RHI_API FRHIComputePipelineState* ExecuteSetComputePipelineState(FComputePipelineState* ComputePipelineState);
240 Цикл — for (int32 DispatchIndex = 0; DispatchIndex < Dispatches.Num(); ++DispatchIndex)
242   Объявляет — FRHIShaderBundleComputeDispatch& Dispatch = Dispatches[DispatchIndex];
243   Ветка препроцессора — #if !PLATFORM_USE_FALLBACK_PSO
244     Если (Dispatch.RecordIndex != ~uint32(0u) && Dispatch.PipelineState)
246       Записывает в Dispatch.RHIPipeline значение ExecuteSetComputePipelineState(Dispatch.PipelineState)
250 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIDispatchComputeShaderBundle)(ShaderBundle, RecordArgBuffer, SharedBindlessParameters, Dispatches, Method)
```

<a id="sym-1516398"></a>

## FRHICommandDispatchGraphicsShaderBundle::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 253 · function

```
void FRHICommandDispatchGraphicsShaderBundle::Execute(FRHICommandListBase & CmdList)
```

AST с фрагментами · строки 253–268

```
255 Вызывает RHISTAT(DispatchShaderBundle)
256 Объявляет — extern RHI_API FRHIGraphicsPipelineState* ExecuteSetGraphicsPipelineState(FGraphicsPipelineState* GraphicsPipelineState);
257 Цикл — for (int32 DispatchIndex = 0; DispatchIndex < Dispatches.Num(); ++DispatchIndex)
259   Объявляет — FRHIShaderBundleGraphicsDispatch& Dispatch = Dispatches[DispatchIndex];
260   Ветка препроцессора — #if !PLATFORM_USE_FALLBACK_PSO
261     Если (Dispatch.RecordIndex != ~uint32(0u) && Dispatch.PipelineState)
263       Записывает в Dispatch.RHIPipeline значение ExecuteSetGraphicsPipelineState(Dispatch.PipelineState)
267 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIDispatchGraphicsShaderBundle)(ShaderBundle, RecordArgBuffer, BundleState, SharedBindlessParameters, Dispatches, Method)
```

<a id="sym-1516399"></a>

## FRHICommandSetShaderRootConstants::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 270 · function

```
void FRHICommandSetShaderRootConstants::Execute(FRHICommandListBase & CmdList)
```

AST · строки 270–274

```
272 Вызывает RHISTAT(SetShaderRootConstants)
273 Вызывает INTERNAL_DECORATOR_COMPUTE(RHISetShaderRootConstants)(Constants)
```

<a id="sym-1516400"></a>

## FRHICommandBeginUAVOverlap::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 277 · function

```
void FRHICommandBeginUAVOverlap::Execute(FRHICommandListBase & CmdList)
```

AST · строки 277–281

```
279 Вызывает RHISTAT(BeginUAVOverlap)
280 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIBeginUAVOverlap)()
```

<a id="sym-1516401"></a>

## FRHICommandEndUAVOverlap::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 283 · function

```
void FRHICommandEndUAVOverlap::Execute(FRHICommandListBase & CmdList)
```

AST · строки 283–287

```
285 Вызывает RHISTAT(EndUAVOverlap)
286 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIEndUAVOverlap)()
```

<a id="sym-1516402"></a>

## FRHICommandBeginSpecificUAVOverlap::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 289 · function

```
void FRHICommandBeginSpecificUAVOverlap::Execute(FRHICommandListBase & CmdList)
```

AST · строки 289–293

```
291 Вызывает RHISTAT(BeginSpecificUAVOverlap)
292 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIBeginUAVOverlap)(UAVs)
```

<a id="sym-1516403"></a>

## FRHICommandEndSpecificUAVOverlap::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 295 · function

```
void FRHICommandEndSpecificUAVOverlap::Execute(FRHICommandListBase & CmdList)
```

AST · строки 295–299

```
297 Вызывает RHISTAT(EndSpecificUAVOverlap)
298 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIEndUAVOverlap)(UAVs)
```

<a id="sym-1516404"></a>

## FRHICommandDrawPrimitiveIndirect::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 302 · function

```
void FRHICommandDrawPrimitiveIndirect::Execute(FRHICommandListBase & CmdList)
```

AST · строки 302–306

```
304 Вызывает RHISTAT(DrawPrimitiveIndirect)
305 Вызывает INTERNAL_DECORATOR(RHIDrawPrimitiveIndirect)(ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1516405"></a>

## FRHICommandDrawIndexedPrimitiveIndirect::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 308 · function

```
void FRHICommandDrawIndexedPrimitiveIndirect::Execute(FRHICommandListBase & CmdList)
```

AST · строки 308–312

```
310 Вызывает RHISTAT(DrawIndexedPrimitiveIndirect)
311 Вызывает INTERNAL_DECORATOR(RHIDrawIndexedPrimitiveIndirect)(IndexBuffer, ArgumentsBuffer, ArgumentOffset)
```

<a id="sym-1516406"></a>

## FRHICommandMultiDrawIndexedPrimitiveIndirect::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 314 · function

```
void FRHICommandMultiDrawIndexedPrimitiveIndirect::Execute(FRHICommandListBase & CmdList)
```

AST · строки 314–318

```
316 Вызывает RHISTAT(MultiDrawIndexedPrimitiveIndirect)
317 Вызывает INTERNAL_DECORATOR(RHIMultiDrawIndexedPrimitiveIndirect)(IndexBuffer, ArgumentBuffer, ArgumentOffset, CountBuffer, CountBufferOffset, MaxDrawArguments)
```

<a id="sym-1516407"></a>

## FRHICommandDispatchMeshShader::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 320 · function

```
void FRHICommandDispatchMeshShader::Execute(FRHICommandListBase & CmdList)
```

AST · строки 320–324

```
322 Вызывает RHISTAT(DispatchMeshShader)
323 Вызывает INTERNAL_DECORATOR(RHIDispatchMeshShader)(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
```

<a id="sym-1516408"></a>

## FRHICommandDispatchIndirectMeshShader::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 326 · function

```
void FRHICommandDispatchIndirectMeshShader::Execute(FRHICommandListBase & CmdList)
```

AST · строки 326–330

```
328 Вызывает RHISTAT(DispatchIndirectMeshShader)
329 Вызывает INTERNAL_DECORATOR(RHIDispatchIndirectMeshShader)(ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1516409"></a>

## FRHICommandSetShadingRate::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 332 · function

```
void FRHICommandSetShadingRate::Execute(FRHICommandListBase & CmdList)
```

AST · строки 332–336

```
334 Вызывает RHISTAT(SetShadingRate)
335 Вызывает INTERNAL_DECORATOR(RHISetShadingRate)(ShadingRate, Combiner)
```

<a id="sym-1516410"></a>

## FRHICommandSetDepthBounds::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 338 · function

```
void FRHICommandSetDepthBounds::Execute(FRHICommandListBase & CmdList)
```

AST · строки 338–342

```
340 Вызывает RHISTAT(EnableDepthBoundsTest)
341 Вызывает INTERNAL_DECORATOR(RHISetDepthBounds)(MinDepth, MaxDepth)
```

<a id="sym-1516411"></a>

## FRHIGpuHangCommandListCorruption::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 344 · function

```
void FRHIGpuHangCommandListCorruption::Execute(FRHICommandListBase & CmdList)
```

AST · строки 344–348

```
346 Вызывает RHISTAT(GpuHangCommandListCorruption)
347 Вызывает INTERNAL_DECORATOR(RHIGpuHangCommandListCorruption)()
```

<a id="sym-1516412"></a>

## FRHICommandClearUAVFloat::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 350 · function

```
void FRHICommandClearUAVFloat::Execute(FRHICommandListBase & CmdList)
```

AST · строки 350–354

```
352 Вызывает RHISTAT(ClearUAV)
353 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIClearUAVFloat)(UnorderedAccessViewRHI, Values)
```

<a id="sym-1516413"></a>

## FRHICommandClearUAVUint::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 356 · function

```
void FRHICommandClearUAVUint::Execute(FRHICommandListBase & CmdList)
```

AST · строки 356–360

```
358 Вызывает RHISTAT(ClearUAV)
359 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIClearUAVUint)(UnorderedAccessViewRHI, Values)
```

<a id="sym-1516414"></a>

## FRHICommandCopyTexture::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 362 · function

```
void FRHICommandCopyTexture::Execute(FRHICommandListBase & CmdList)
```

AST · строки 362–366

```
364 Вызывает RHISTAT(CopyTexture)
365 Вызывает INTERNAL_DECORATOR(RHICopyTexture)(SourceTexture, DestTexture, CopyInfo)
```

<a id="sym-1516415"></a>

## FRHICommandResummarizeHTile::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 368 · function

```
void FRHICommandResummarizeHTile::Execute(FRHICommandListBase & CmdList)
```

AST · строки 368–372

```
370 Вызывает RHISTAT(ResummarizeHTile)
371 Вызывает INTERNAL_DECORATOR(RHIResummarizeHTile)(DepthTexture)
```

<a id="sym-1516416"></a>

## FRHICommandBeginTransitions::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 374 · function

```
void FRHICommandBeginTransitions::Execute(FRHICommandListBase & CmdList)
```

AST · строки 374–384

```
376 Вызывает RHISTAT(BeginTransitions)
378 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIBeginTransitions)(Transitions)
380 Перебор — for (const FRHITransition* Transition : Transitions)
382   Вызывает Transition->MarkBegin(CmdList.GetPipeline())
```

<a id="sym-1516417"></a>

## FRHICommandEndTransitions::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 386 · function

```
void FRHICommandEndTransitions::Execute(FRHICommandListBase & CmdList)
```

AST · строки 386–396

```
388 Вызывает RHISTAT(EndTransitions)
390 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIEndTransitions)(Transitions)
392 Перебор — for (const FRHITransition* Transition : Transitions)
394   Вызывает Transition->MarkEnd(CmdList.GetPipeline())
```

<a id="sym-1516418"></a>

## FRHICommandResourceTransition::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 398 · function

```
void FRHICommandResourceTransition::Execute(FRHICommandListBase & CmdList)
```

AST · строки 398–406

```
400 Вызывает RHISTAT(ResourceTransition)
402 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIBeginTransitions)(MakeArrayView((const FRHITransition**)&Transition, 1))
403 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIEndTransitions)(MakeArrayView((const FRHITransition**)&Transition, 1))
405 Вызывает Transition->Cleanup()
```

<a id="sym-1516419"></a>

## FRHICommandSetTrackedAccess::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 408 · function

```
void FRHICommandSetTrackedAccess::Execute(FRHICommandListBase & CmdList)
```

AST · строки 408–415

```
410 Вызывает RHISTAT(SetTrackedAccess)
411 Перебор — for (const FRHITrackedAccessInfo& Info : Infos)
413   Вызывает INTERNAL_DECORATOR_COMPUTE(SetTrackedAccess)(Info)
```

<a id="sym-1516420"></a>

## FRHICommandSetAsyncComputeBudget::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 417 · function

```
void FRHICommandSetAsyncComputeBudget::Execute(FRHICommandListBase & CmdList)
```

AST · строки 417–421

```
419 Вызывает RHISTAT(SetAsyncComputeBudget)
420 Вызывает INTERNAL_DECORATOR_COMPUTE(RHISetAsyncComputeBudget)(Budget)
```

<a id="sym-1516421"></a>

## FRHICommandSetComputeBudget::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 423 · function

```
void FRHICommandSetComputeBudget::Execute(FRHICommandListBase & CmdList)
```

AST · строки 423–427

```
425 Вызывает RHISTAT(SetComputeBudget)
426 Вызывает INTERNAL_DECORATOR(RHISetComputeBudget)(Budget)
```

<a id="sym-1516422"></a>

## FRHICommandCopyToStagingBuffer::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 429 · function

```
void FRHICommandCopyToStagingBuffer::Execute(FRHICommandListBase & CmdList)
```

AST · строки 429–433

```
431 Вызывает RHISTAT(EnqueueStagedRead)
432 Вызывает INTERNAL_DECORATOR_COMPUTE(RHICopyToStagingBuffer)(SourceBuffer, DestinationStagingBuffer, Offset, NumBytes)
```

<a id="sym-1516423"></a>

## FRHICommandWriteGPUFence::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 435 · function

```
void FRHICommandWriteGPUFence::Execute(FRHICommandListBase & CmdList)
```

AST · строки 435–443

```
437 Вызывает RHISTAT(WriteGPUFence)
438 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIWriteGPUFence)(Fence)
439 Если (Fence)
441   Вызывает Fence->NumPendingWriteCommands.Decrement()
```

<a id="sym-1516424"></a>

## FRHICommandSetStaticUniformBuffers::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 445 · function

```
void FRHICommandSetStaticUniformBuffers::Execute(FRHICommandListBase & CmdList)
```

AST · строки 445–449

```
447 Вызывает RHISTAT(SetStaticUniformBuffers)
448 Вызывает INTERNAL_DECORATOR_COMPUTE(RHISetStaticUniformBuffers)(UniformBuffers)
```

<a id="sym-1516425"></a>

## FRHICommandSetStaticUniformBuffer::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 451 · function

```
void FRHICommandSetStaticUniformBuffer::Execute(FRHICommandListBase & CmdList)
```

AST · строки 451–455

```
453 Вызывает RHISTAT(SetStaticUniformBuffer)
454 Вызывает INTERNAL_DECORATOR_COMPUTE(RHISetStaticUniformBuffer)(Slot, Buffer)
```

<a id="sym-1516426"></a>

## FRHICommandSetUniformBufferDynamicOffset::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 457 · function

```
void FRHICommandSetUniformBufferDynamicOffset::Execute(FRHICommandListBase & CmdList)
```

AST · строки 457–461

```
459 Вызывает RHISTAT(SetUniformBufferDynamicOffset)
460 Вызывает INTERNAL_DECORATOR(RHISetUniformBufferDynamicOffset)(Slot, Offset)
```

<a id="sym-1516427"></a>

## FRHICommandBeginRenderQuery::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 463 · function

```
void FRHICommandBeginRenderQuery::Execute(FRHICommandListBase & CmdList)
```

AST · строки 463–467

```
465 Вызывает RHISTAT(BeginRenderQuery)
466 Вызывает INTERNAL_DECORATOR(RHIBeginRenderQuery)(RenderQuery)
```

<a id="sym-1516428"></a>

## FRHICommandEndRenderQuery::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 469 · function

```
void FRHICommandEndRenderQuery::Execute(FRHICommandListBase & CmdList)
```

AST · строки 469–473

```
471 Вызывает RHISTAT(EndRenderQuery)
472 Вызывает INTERNAL_DECORATOR(RHIEndRenderQuery)(RenderQuery)
```

<a id="sym-1516429"></a>

## FRHICommandPostExternalCommandsReset::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 475 · function

```
void FRHICommandPostExternalCommandsReset::Execute(FRHICommandListBase & CmdList)
```

AST · строки 475–479

```
477 Вызывает RHISTAT(PostExternalCommandsReset)
478 Вызывает INTERNAL_DECORATOR(RHIPostExternalCommandsReset)()
```

<a id="sym-1516430"></a>

## FRHICommandCopyBufferRegion::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 481 · function

```
void FRHICommandCopyBufferRegion::Execute(FRHICommandListBase & CmdList)
```

AST · строки 481–484

```
483 Вызывает INTERNAL_DECORATOR(RHICopyBufferRegion)(DestBuffer, DstOffset, SourceBuffer, SrcOffset, NumBytes)
```

<a id="sym-1516431"></a>

## FRHICommandBindAccelerationStructureMemory::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 486 · function

```
void FRHICommandBindAccelerationStructureMemory::Execute(FRHICommandListBase & CmdList)
```

AST · строки 486–489

```
488 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIBindAccelerationStructureMemory)(Scene, Buffer, BufferOffset)
```

<a id="sym-1516432"></a>

## FRHICommandBuildSceneAccelerationStructures::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 491 · function

```
void FRHICommandBuildSceneAccelerationStructures::Execute(FRHICommandListBase & CmdList)
```

AST · строки 491–495

```
493 Вызывает RHISTAT(BuildAccelerationStructure)
494 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIBuildAccelerationStructures)(Params)
```

<a id="sym-1516433"></a>

## FRHICommandCommitShaderBindingTable::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 497 · function

```
void FRHICommandCommitShaderBindingTable::Execute(FRHICommandListBase & CmdList)
```

AST · строки 497–501

```
499 Вызывает RHISTAT(CommitShaderBindingTable)
500 Вызывает INTERNAL_DECORATOR(RHICommitShaderBindingTable)(SBT, InlineBindingDataBuffer)
```

<a id="sym-1516434"></a>

## FRHICommandBuildAccelerationStructures::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 503 · function

```
void FRHICommandBuildAccelerationStructures::Execute(FRHICommandListBase & CmdList)
```

AST · строки 503–507

```
505 Вызывает RHISTAT(BuildAccelerationStructure)
506 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIBuildAccelerationStructures)(Params, ScratchBufferRange)
```

<a id="sym-1516435"></a>

## FRHICommandExecuteMultiIndirectClusterOperation::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 509 · function

```
void FRHICommandExecuteMultiIndirectClusterOperation::Execute(FRHICommandListBase & CmdList)
```

AST · строки 509–513

```
511 Вызывает RHISTAT(ExecuteMultiIndirectClusterOperation)
512 Вызывает INTERNAL_DECORATOR_COMPUTE(RHIExecuteMultiIndirectClusterOperation)(Params)
```

<a id="sym-1516436"></a>

## FRHICommandRayTraceDispatch::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 515 · function

```
void FRHICommandRayTraceDispatch::Execute(FRHICommandListBase & CmdList)
```

AST с фрагментами · строки 515–530

```
517 Вызывает RHISTAT(RayTraceDispatch)
518 Объявляет — extern RHI_API FRHIRayTracingPipelineState* GetRHIRayTracingPipelineState(FRayTracingPipelineState*);
520 Объявляет — FRHIRayTracingPipelineState* RayTracingPipelineState = GetRHIRayTracingPipelineState(Pipeline);
522 Если (ArgumentBuffer)
524   Вызывает INTERNAL_DECORATOR_COMPUTE(RHIRayTraceDispatchIndirect)(RayTracingPipelineState, RayGenShader, SBT, GlobalResourceBindings, ArgumentBuffer, ArgumentOffset)
526 Иначе
528   Вызывает INTERNAL_DECORATOR_COMPUTE(RHIRayTraceDispatch)(RayTracingPipelineState, RayGenShader, SBT, GlobalResourceBindings, Width, Height)
```

<a id="sym-1516437"></a>

## FRHICommandSetBindingsOnShaderBindingTable::Execute

Source/Runtime/RHI/Public/RHICommandListCommandExecutes.inl, строка 532 · function

```
void FRHICommandSetBindingsOnShaderBindingTable::Execute(FRHICommandListBase & CmdList)
```

AST с фрагментами · строки 532–540

```
534 Вызывает RHISTAT(SetRayTracingHitGroup)
535 Объявляет — extern RHI_API FRHIRayTracingPipelineState* GetRHIRayTracingPipelineState(FRayTracingPipelineState*);
537 Объявляет — FRHIRayTracingPipelineState* RayTracingPipelineState = GetRHIRayTracingPipelineState(Pipeline);
539 Вызывает INTERNAL_DECORATOR(RHISetBindingsOnShaderBindingTable)(SBT, RayTracingPipelineState, NumBindings, Bindings, BindingType)
```

<a id="sym-1516438"></a>

## FUniformBufferStaticBindings::FUniformBufferStaticBindings

Source/Runtime/RHI/Public/RHIContext.h, строка 49 · prototype

```
FUniformBufferStaticBindings::FUniformBufferStaticBindings()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516439"></a>

## FUniformBufferStaticBindings::FUniformBufferStaticBindings

Source/Runtime/RHI/Public/RHIContext.h, строка 52 · function

```
FUniformBufferStaticBindings::FUniformBufferStaticBindings(TArgs...Args)
```

AST · строки 52–60

```
54 Объявляет — std::initializer_list<FRHIUniformBuffer*> InitList = { Args... };
56 Перебор — for (FRHIUniformBuffer* Buffer : InitList)
58   Вызывает AddUniformBuffer(Buffer)
```

<a id="sym-1516440"></a>

## FUniformBufferStaticBindings::FUniformBufferStaticBindings

Source/Runtime/RHI/Public/RHIContext.h, строка 62 · prototype

```
FUniformBufferStaticBindings::FUniformBufferStaticBindings(const FRHIShaderBindingLayout * InSRTDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514122)

<a id="sym-1516441"></a>

## FUniformBufferStaticBindings::AddUniformBuffer

Source/Runtime/RHI/Public/RHIContext.h, строка 64 · prototype

```
void FUniformBufferStaticBindings::AddUniformBuffer(FRHIUniformBuffer * UniformBuffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514123)

<a id="sym-1516442"></a>

## FUniformBufferStaticBindings::TryAddUniformBuffer

Source/Runtime/RHI/Public/RHIContext.h, строка 66 · function

```
void FUniformBufferStaticBindings::TryAddUniformBuffer(FRHIUniformBuffer * UniformBuffer)
```

AST · строки 66–72

```
68 Если (UniformBuffer)
70   Вызывает AddUniformBuffer(UniformBuffer)
```

<a id="sym-1516443"></a>

## FUniformBufferStaticBindings::GetUniformBufferCount

Source/Runtime/RHI/Public/RHIContext.h, строка 74 · function

```
int32 FUniformBufferStaticBindings::GetUniformBufferCount() const
```

Возвращает результат UniformBuffers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает UniformBuffers.Num()
```

<a id="sym-1516444"></a>

## FUniformBufferStaticBindings::GetUniformBuffer

Source/Runtime/RHI/Public/RHIContext.h, строка 79 · function

```
FRHIUniformBuffer * FUniformBufferStaticBindings::GetUniformBuffer(int32 Index) const
```

Возвращает результат индексирования UniformBuffers значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа UniformBuffers.

AST · строки 79–82

```
81 Возвращает UniformBuffers[Index]
```

<a id="sym-1516445"></a>

## FUniformBufferStaticBindings::GetSlot

Source/Runtime/RHI/Public/RHIContext.h, строка 84 · function

```
FUniformBufferStaticSlot FUniformBufferStaticBindings::GetSlot(int32 Index) const
```

Возвращает результат индексирования Slots значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Slots.

AST · строки 84–87

```
86 Возвращает Slots[Index]
```

<a id="sym-1516446"></a>

## FUniformBufferStaticBindings::GetSlotCount

Source/Runtime/RHI/Public/RHIContext.h, строка 89 · function

```
int32 FUniformBufferStaticBindings::GetSlotCount() const
```

AST · строки 89–92

```
91 Возвращает SlotCount
```

<a id="sym-1516447"></a>

## FUniformBufferStaticBindings::GetShaderBindingLayout

Source/Runtime/RHI/Public/RHIContext.h, строка 94 · function

```
const FRHIShaderBindingLayout * FUniformBufferStaticBindings::GetShaderBindingLayout() const
```

AST · строки 94–97

```
96 Возвращает ShaderBindingLayout
```

<a id="sym-1516448"></a>

## FUniformBufferStaticBindings::Bind

Source/Runtime/RHI/Public/RHIContext.h, строка 99 · prototype

```
void FUniformBufferStaticBindings::Bind(TArray<FRHIUniformBuffer * > & Bindings) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514124)

<a id="sym-1516449"></a>

## FTransferResourceFenceData::FTransferResourceFenceData

Source/Runtime/RHI/Public/RHIContext.h, строка 116 · function

```
FTransferResourceFenceData::FTransferResourceFenceData()
```

AST · строки 116–118

```
117 Инициализирует — : SyncPoints(InPlace, nullptr)
118 Пустое тело функции.
```

<a id="sym-1516450"></a>

## FCrossGPUTransferFence::FCrossGPUTransferFence

Source/Runtime/RHI/Public/RHIContext.h, строка 127 · prototype

```
FCrossGPUTransferFence::FCrossGPUTransferFence()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516451"></a>

## RHICreateTransferResourceFenceData

Source/Runtime/RHI/Public/RHIContext.h, строка 130 · function

```
FTransferResourceFenceData * RHICreateTransferResourceFenceData()
```

AST · строки 130–137

```
132 Ветка препроцессора — #if WITH_MGPU
133   Возвращает new FTransferResourceFenceData
134   Ветка препроцессора — #else
135     Возвращает nullptr
```

<a id="sym-1516452"></a>

## RHICreateCrossGPUTransferFence

Source/Runtime/RHI/Public/RHIContext.h, строка 139 · function

```
FCrossGPUTransferFence * RHICreateCrossGPUTransferFence()
```

AST · строки 139–146

```
141 Ветка препроцессора — #if WITH_MGPU
142   Возвращает new FCrossGPUTransferFence
143   Ветка препроцессора — #else
144     Возвращает nullptr
```

<a id="sym-1516453"></a>

## FTransferResourceParams::FTransferResourceParams

Source/Runtime/RHI/Public/RHIContext.h, строка 151 · function

```
FTransferResourceParams::FTransferResourceParams()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1516454"></a>

## FTransferResourceParams::FTransferResourceParams

Source/Runtime/RHI/Public/RHIContext.h, строка 153 · function

```
FTransferResourceParams::FTransferResourceParams(FRHITexture * InTexture,const FIntRect & InRect,uint32 InSrcGPUIndex,uint32 InDestGPUIndex,bool InPullData,bool InLockStepGPUs)
```

AST · строки 153–157

```
154 Инициализирует — : Texture(InTexture), Buffer(nullptr), Min(InRect.Min.X, InRect.Min.Y, 0), Max(InRect.Max.X, InRect.Max.Y, 1), SrcGPUIndex(InSrcGPUIndex), DestGPUIndex(InDestGPUIndex), bPullData(InPullData), bLockStepGPUs(InLockStepGPUs)
156 Вызывает check(InTexture)
```

<a id="sym-1516455"></a>

## FTransferResourceParams::FTransferResourceParams

Source/Runtime/RHI/Public/RHIContext.h, строка 159 · function

```
FTransferResourceParams::FTransferResourceParams(FRHITexture * InTexture,uint32 InSrcGPUIndex,uint32 InDestGPUIndex,bool InPullData,bool InLockStepGPUs)
```

AST · строки 159–163

```
160 Инициализирует — : Texture(InTexture), Buffer(nullptr), Min(0, 0, 0), Max(0, 0, 0), SrcGPUIndex(InSrcGPUIndex), DestGPUIndex(InDestGPUIndex), bPullData(InPullData), bLockStepGPUs(InLockStepGPUs)
162 Вызывает check(InTexture)
```

<a id="sym-1516456"></a>

## FTransferResourceParams::FTransferResourceParams

Source/Runtime/RHI/Public/RHIContext.h, строка 165 · function

```
FTransferResourceParams::FTransferResourceParams(FRHIBuffer * InBuffer,uint32 InSrcGPUIndex,uint32 InDestGPUIndex,bool InPullData,bool InLockStepGPUs)
```

AST · строки 165–169

```
166 Инициализирует — : Texture(nullptr), Buffer(InBuffer), Min(0, 0, 0), Max(0, 0, 0), SrcGPUIndex(InSrcGPUIndex), DestGPUIndex(InDestGPUIndex), bPullData(InPullData), bLockStepGPUs(InLockStepGPUs)
168 Вызывает check(InBuffer)
```

<a id="sym-1516457"></a>

## FTransferResourceParams::SetRect

Source/Runtime/RHI/Public/RHIContext.h, строка 171 · function

```
void FTransferResourceParams::SetRect(const FIntRect & Rect)
```

AST · строки 171–190

```
174 Если (!Texture)
176   Завершает вызов без значения
180 Если (Rect.IsEmpty() || (Rect.Min.X == 0 && Rect.Min.Y == 0 && Rect.Max.X == Texture->GetDesc().Extent.X && Rect.Max.Y == Texture->GetDesc().Extent.Y))
182   Записывает в Min значение FIntVector3(0)
183   Записывает в Max значение FIntVector3(0)
184   Завершает вызов без значения
188 Записывает в Min значение FIntVector3(Rect.Min.X, Rect.Min.Y, 0)
189 Записывает в Max значение FIntVector3(Rect.Max.X, Rect.Max.Y, 1)
```

<a id="sym-1516458"></a>

## IRHIPlatformCommandList::IRHIPlatformCommandList

Source/Runtime/RHI/Public/RHIContext.h, строка 234 · prototype

```
IRHIPlatformCommandList::IRHIPlatformCommandList(IRHIPlatformCommandList const &)
```

Явное объявление · строки 234–234

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516459"></a>

## IRHIPlatformCommandList::operator =

Source/Runtime/RHI/Public/RHIContext.h, строка 235 · prototype

```
IRHIPlatformCommandList & IRHIPlatformCommandList::operator =(IRHIPlatformCommandList const &)
```

Явное объявление · строки 235–235

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516460"></a>

## IRHIPlatformCommandList::IRHIPlatformCommandList

Source/Runtime/RHI/Public/RHIContext.h, строка 239 · prototype

```
IRHIPlatformCommandList::IRHIPlatformCommandList(IRHIPlatformCommandList &&)
```

Явное объявление · строки 239–239

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516461"></a>

## IRHIPlatformCommandList::operator =

Source/Runtime/RHI/Public/RHIContext.h, строка 240 · prototype

```
IRHIPlatformCommandList & IRHIPlatformCommandList::operator =(IRHIPlatformCommandList &&)
```

Явное объявление · строки 240–240

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516462"></a>

## IRHIPlatformCommandList::IRHIPlatformCommandList

Source/Runtime/RHI/Public/RHIContext.h, строка 243 · prototype

```
IRHIPlatformCommandList::IRHIPlatformCommandList()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516463"></a>

## IRHIPlatformCommandList::~IRHIPlatformCommandList

Source/Runtime/RHI/Public/RHIContext.h, строка 244 · prototype

```
IRHIPlatformCommandList::~IRHIPlatformCommandList()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516464"></a>

## IRHIComputeContext::~IRHIComputeContext

Source/Runtime/RHI/Public/RHIContext.h, строка 257 · prototype

```
IRHIComputeContext::~IRHIComputeContext()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516465"></a>

## IRHIComputeContext::GetPipeline

Source/Runtime/RHI/Public/RHIContext.h, строка 259 · function

```
ERHIPipeline IRHIComputeContext::GetPipeline() const
```

AST · строки 259–262

```
261 Возвращает ERHIPipeline::AsyncCompute
```

<a id="sym-1516466"></a>

## IRHIComputeContext::RHISetComputePipelineState

Source/Runtime/RHI/Public/RHIContext.h, строка 264 · prototype

```
void IRHIComputeContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516467"></a>

## IRHIComputeContext::RHIDispatchComputeShader

Source/Runtime/RHI/Public/RHIContext.h, строка 266 · prototype

```
void IRHIComputeContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516468"></a>

## IRHIComputeContext::RHIRayTraceDispatch

Source/Runtime/RHI/Public/RHIContext.h, строка 268 · function

```
void IRHIComputeContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–273

```
272 Вызывает checkNoEntry()
```

<a id="sym-1516469"></a>

## IRHIComputeContext::RHIRayTraceDispatchIndirect

Source/Runtime/RHI/Public/RHIContext.h, строка 275 · function

```
void IRHIComputeContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–280

```
279 Вызывает checkNoEntry()
```

<a id="sym-1516470"></a>

## IRHIComputeContext::RHIDispatchIndirectComputeShader

Source/Runtime/RHI/Public/RHIContext.h, строка 282 · prototype

```
void IRHIComputeContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516471"></a>

## IRHIComputeContext::RHISetAsyncComputeBudget

Source/Runtime/RHI/Public/RHIContext.h, строка 284 · function

```
void IRHIComputeContext::RHISetAsyncComputeBudget(EAsyncComputeBudget Budget)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1516472"></a>

## IRHIComputeContext::RHISetComputeBudget

Source/Runtime/RHI/Public/RHIContext.h, строка 285 · function

```
void IRHIComputeContext::RHISetComputeBudget(ESyncComputeBudget Budget)
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1516473"></a>

## IRHIComputeContext::RHIBeginTransitions

Source/Runtime/RHI/Public/RHIContext.h, строка 287 · prototype

```
void IRHIComputeContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516474"></a>

## IRHIComputeContext::RHIEndTransitions

Source/Runtime/RHI/Public/RHIContext.h, строка 289 · prototype

```
void IRHIComputeContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516475"></a>

## IRHIComputeContext::RHIClearUAVFloat

Source/Runtime/RHI/Public/RHIContext.h, строка 300 · prototype

```
void IRHIComputeContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516476"></a>

## IRHIComputeContext::RHIClearUAVUint

Source/Runtime/RHI/Public/RHIContext.h, строка 311 · prototype

```
void IRHIComputeContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516477"></a>

## IRHIComputeContext::RHISetShaderRootConstants

Source/Runtime/RHI/Public/RHIContext.h, строка 313 · function

```
void IRHIComputeContext::RHISetShaderRootConstants(const FUint32Vector4 & Constants)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает checkNoEntry()
```

<a id="sym-1516478"></a>

## IRHIComputeContext::RHIDispatchComputeShaderBundle

Source/Runtime/RHI/Public/RHIContext.h, строка 318 · function

```
void IRHIComputeContext::RHIDispatchComputeShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 318–323

```
323 Пустое тело функции.
```

<a id="sym-1516479"></a>

## IRHIComputeContext::RHIDispatchGraphicsShaderBundle

Source/Runtime/RHI/Public/RHIContext.h, строка 325 · function

```
void IRHIComputeContext::RHIDispatchGraphicsShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 325–331

```
331 Пустое тело функции.
```

<a id="sym-1516480"></a>

## IRHIComputeContext::RHIBeginUAVOverlap

Source/Runtime/RHI/Public/RHIContext.h, строка 334 · function

```
void IRHIComputeContext::RHIBeginUAVOverlap()
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-1516481"></a>

## IRHIComputeContext::RHIEndUAVOverlap

Source/Runtime/RHI/Public/RHIContext.h, строка 335 · function

```
void IRHIComputeContext::RHIEndUAVOverlap()
```

AST · строки 335–335

```
335 Пустое тело функции.
```

<a id="sym-1516482"></a>

## IRHIComputeContext::RHIBeginUAVOverlap

Source/Runtime/RHI/Public/RHIContext.h, строка 337 · function

```
void IRHIComputeContext::RHIBeginUAVOverlap(TConstArrayView<FRHIUnorderedAccessView * > UAVs)
```

AST · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-1516483"></a>

## IRHIComputeContext::RHIEndUAVOverlap

Source/Runtime/RHI/Public/RHIContext.h, строка 338 · function

```
void IRHIComputeContext::RHIEndUAVOverlap(TConstArrayView<FRHIUnorderedAccessView * > UAVs)
```

AST · строки 338–338

```
338 Пустое тело функции.
```

<a id="sym-1516484"></a>

## IRHIComputeContext::RHISetShaderParameters

Source/Runtime/RHI/Public/RHIContext.h, строка 341 · prototype

```
void IRHIComputeContext::RHISetShaderParameters(FRHIComputeShader * ComputeShader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516485"></a>

## IRHIComputeContext::RHISetBatchedShaderParameters

Source/Runtime/RHI/Public/RHIContext.h, строка 343 · function

```
void IRHIComputeContext::RHISetBatchedShaderParameters(FRHIComputeShader * InShader,FRHIBatchedShaderParameters & InBatchedParameters)
```

AST · строки 343–353

```
345 Вызывает RHISetShaderParameters( InShader, InBatchedParameters.ParametersData, InBatchedParameters.Parameters, InBatchedParameters.ResourceParameters, InBatchedParameters.BindlessParameters)
352 Вызывает InBatchedParameters.Reset()
```

<a id="sym-1516486"></a>

## IRHIComputeContext::RHISetShaderUnbinds

Source/Runtime/RHI/Public/RHIContext.h, строка 355 · function

```
void IRHIComputeContext::RHISetShaderUnbinds(FRHIComputeShader * ComputeShader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 355–358

```
357 Вызывает checkf(false, TEXT("RHISetShaderUnbinds called when the active RHI hasn't overridden it and GRHIGlobals.NeedsShaderUnbinds is set."))
```

<a id="sym-1516487"></a>

## IRHIComputeContext::RHISetStaticUniformBuffers

Source/Runtime/RHI/Public/RHIContext.h, строка 360 · prototype

```
void IRHIComputeContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516488"></a>

## IRHIComputeContext::RHISetStaticUniformBuffer

Source/Runtime/RHI/Public/RHIContext.h, строка 362 · prototype

```
void IRHIComputeContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * UniformBuffer)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516489"></a>

## IRHIComputeContext::RHISetUniformBufferDynamicOffset

Source/Runtime/RHI/Public/RHIContext.h, строка 364 · function

```
void IRHIComputeContext::RHISetUniformBufferDynamicOffset(FUniformBufferStaticSlot Slot,uint32 Offset)
```

AST · строки 364–367

```
365 Пустое тело функции.
```

<a id="sym-1516490"></a>

## IRHIComputeContext::RHIBeginBreadcrumbGPU

Source/Runtime/RHI/Public/RHIContext.h, строка 370 · prototype

```
void IRHIComputeContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516491"></a>

## IRHIComputeContext::RHIEndBreadcrumbGPU

Source/Runtime/RHI/Public/RHIContext.h, строка 371 · prototype

```
void IRHIComputeContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516492"></a>

## IRHIComputeContext::RHICopyToStagingBuffer

Source/Runtime/RHI/Public/RHIContext.h, строка 381 · function

```
void IRHIComputeContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 InOffset,uint32 InNumBytes)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает check(false)
```

<a id="sym-1516493"></a>

## IRHIComputeContext::RHIWriteGPUFence

Source/Runtime/RHI/Public/RHIContext.h, строка 390 · function

```
void IRHIComputeContext::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает check(false)
```

<a id="sym-1516494"></a>

## IRHIComputeContext::RHISetGPUMask

Source/Runtime/RHI/Public/RHIContext.h, строка 395 · function

```
void IRHIComputeContext::RHISetGPUMask(FRHIGPUMask GPUMask)
```

AST · строки 395–398

```
397 Вызывает ensure(GPUMask == FRHIGPUMask::GPU0())
```

<a id="sym-1516495"></a>

## IRHIComputeContext::RHIGetGPUMask

Source/Runtime/RHI/Public/RHIContext.h, строка 400 · function

```
FRHIGPUMask IRHIComputeContext::RHIGetGPUMask() const
```

Возвращает результат FRHIGPUMask::GPU0 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает FRHIGPUMask::GPU0()
```

<a id="sym-1516496"></a>

## IRHIComputeContext::RHITransferResources

Source/Runtime/RHI/Public/RHIContext.h, строка 410 · function

```
void IRHIComputeContext::RHITransferResources(TConstArrayView<FTransferResourceParams> Params)
```

AST · строки 410–413

```
411 Пустое тело функции.
```

<a id="sym-1516497"></a>

## IRHIComputeContext::RHITransferResourceSignal

Source/Runtime/RHI/Public/RHIContext.h, строка 421 · function

```
void IRHIComputeContext::RHITransferResourceSignal(TConstArrayView<FTransferResourceFenceData * > FenceDatas,FRHIGPUMask SrcGPUMask)
```

AST · строки 421–428

```
424 Перебор — for (FTransferResourceFenceData* FenceData : FenceDatas)
426   Операция — delete FenceData
```

<a id="sym-1516498"></a>

## IRHIComputeContext::RHITransferResourceWait

Source/Runtime/RHI/Public/RHIContext.h, строка 430 · function

```
void IRHIComputeContext::RHITransferResourceWait(TConstArrayView<FTransferResourceFenceData * > FenceDatas)
```

AST · строки 430–437

```
433 Перебор — for (FTransferResourceFenceData* FenceData : FenceDatas)
435   Операция — delete FenceData
```

<a id="sym-1516499"></a>

## IRHIComputeContext::RHICrossGPUTransfer

Source/Runtime/RHI/Public/RHIContext.h, строка 445 · function

```
void IRHIComputeContext::RHICrossGPUTransfer(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer,TConstArrayView<FCrossGPUTransferFence * > PostTransfer)
```

AST · строки 445–448

```
446 Пустое тело функции.
```

<a id="sym-1516500"></a>

## IRHIComputeContext::RHICrossGPUTransferSignal

Source/Runtime/RHI/Public/RHIContext.h, строка 450 · function

```
void IRHIComputeContext::RHICrossGPUTransferSignal(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer)
```

AST · строки 450–457

```
453 Перебор — for (FCrossGPUTransferFence* SyncPoint : PreTransfer)
455   Операция — delete SyncPoint
```

<a id="sym-1516501"></a>

## IRHIComputeContext::RHICrossGPUTransferWait

Source/Runtime/RHI/Public/RHIContext.h, строка 459 · function

```
void IRHIComputeContext::RHICrossGPUTransferWait(TConstArrayView<FCrossGPUTransferFence * > SyncPoints)
```

AST · строки 459–466

```
462 Перебор — for (FCrossGPUTransferFence* SyncPoint : SyncPoints)
464   Операция — delete SyncPoint
```

<a id="sym-1516502"></a>

## IRHIComputeContext::RHIExecuteMultiIndirectClusterOperation

Source/Runtime/RHI/Public/RHIContext.h, строка 469 · function

```
void IRHIComputeContext::RHIExecuteMultiIndirectClusterOperation(const FRayTracingClusterOperationParams & Params)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 469–472

```
471 Вызывает checkNoEntry()
```

<a id="sym-1516503"></a>

## IRHIComputeContext::RHIBuildAccelerationStructures

Source/Runtime/RHI/Public/RHIContext.h, строка 474 · function

```
void IRHIComputeContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает checkNoEntry()
```

<a id="sym-1516504"></a>

## IRHIComputeContext::RHIBuildAccelerationStructures

Source/Runtime/RHI/Public/RHIContext.h, строка 479 · function

```
void IRHIComputeContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает checkNoEntry()
```

<a id="sym-1516505"></a>

## IRHIComputeContext::RHIBindAccelerationStructureMemory

Source/Runtime/RHI/Public/RHIContext.h, строка 484 · function

```
void IRHIComputeContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает checkNoEntry()
```

<a id="sym-1516506"></a>

## IRHIComputeContext::GetLowestLevelContext

Source/Runtime/RHI/Public/RHIContext.h, строка 495 · function

```
IRHIComputeContext & IRHIComputeContext::GetLowestLevelContext()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 495–495

```
495 Возвращает *this
```

<a id="sym-1516507"></a>

## IRHIComputeContext::GetHighestLevelContext

Source/Runtime/RHI/Public/RHIContext.h, строка 498 · function

```
IRHIComputeContext const & IRHIComputeContext::GetHighestLevelContext() const
```

Границы Ctags · строки 498–498

```
498 Возвращает WrappingContext ? *WrappingContext : *this
```

<a id="sym-1516508"></a>

## IRHIComputeContext::GetHighestLevelContext

Source/Runtime/RHI/Public/RHIContext.h, строка 499 · function

```
IRHIComputeContext & IRHIComputeContext::GetHighestLevelContext()
```

Границы Ctags · строки 499–499

```
499 Возвращает WrappingContext ? *WrappingContext : *this
```

<a id="sym-1516509"></a>

## IRHIComputeContext::GetLowestLevelContext

Source/Runtime/RHI/Public/RHIContext.h, строка 504 · function

```
IRHIComputeContext & IRHIComputeContext::GetLowestLevelContext()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 504–504

```
504 Возвращает *this
```

<a id="sym-1516510"></a>

## IRHIComputeContext::GetHighestLevelContext

Source/Runtime/RHI/Public/RHIContext.h, строка 506 · function

```
IRHIComputeContext const & IRHIComputeContext::GetHighestLevelContext() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 506–506

```
506 Возвращает *this
```

<a id="sym-1516511"></a>

## IRHIComputeContext::GetHighestLevelContext

Source/Runtime/RHI/Public/RHIContext.h, строка 507 · function

```
IRHIComputeContext & IRHIComputeContext::GetHighestLevelContext()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 507–507

```
507 Возвращает *this
```

<a id="sym-1516512"></a>

## IRHIComputeContext::SetTrackedAccess

Source/Runtime/RHI/Public/RHIContext.h, строка 514 · function

```
void IRHIComputeContext::SetTrackedAccess(const FRHITrackedAccessInfo & Info)
```

Передаёт управление Info.Resource->SetTrackedAccessFromContext с аргументами Info. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает Info.Resource->SetTrackedAccessFromContext(Info)
```

<a id="sym-1516513"></a>

## IRHIComputeContext::GetTrackedAccess

Source/Runtime/RHI/Public/RHIContext.h, строка 519 · function

```
ERHIAccess IRHIComputeContext::GetTrackedAccess(const FRHIViewableResource * Resource) const
```

AST · строки 519–523

```
521 Вызывает check(Resource)
522 Возвращает Resource->TrackedAccess.Access
```

<a id="sym-1516514"></a>

## IRHIComputeContext::GetTrackedPipelines

Source/Runtime/RHI/Public/RHIContext.h, строка 525 · function

```
ERHIPipeline IRHIComputeContext::GetTrackedPipelines(const FRHIViewableResource * Resource) const
```

AST · строки 525–530

```
527 Вызывает check(Resource)
529 Возвращает Resource->TrackedAccess.Pipelines != ERHIPipeline::None ? Resource->TrackedAccess.Pipelines : ERHIPipeline::Graphics
```

<a id="sym-1516515"></a>

## IRHIComputeContext::RHIGetNativeCommandBuffer

Source/Runtime/RHI/Public/RHIContext.h, строка 533 · function

```
void * IRHIComputeContext::RHIGetNativeCommandBuffer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 533–533

```
533 Возвращает nullptr
```

<a id="sym-1516516"></a>

## IRHIComputeContext::RHIPostExternalCommandsReset

Source/Runtime/RHI/Public/RHIContext.h, строка 535 · function

```
void IRHIComputeContext::RHIPostExternalCommandsReset()
```

AST · строки 535–535

```
535 Пустое тело функции.
```

<a id="sym-1516517"></a>

## IRHIComputeContext::GetExecutingCommandList

Source/Runtime/RHI/Public/RHIContext.h, строка 543 · function

```
FRHICommandListBase & IRHIComputeContext::GetExecutingCommandList() const
```

Границы Ctags · строки 543–547

```
545 Вызывает check(ExecutingCmdList)
546 Возвращает *ExecutingCmdList
```

<a id="sym-1516518"></a>

## IRHIComputeContext::SetExecutingCommandList

Source/Runtime/RHI/Public/RHIContext.h, строка 550 · function

```
void IRHIComputeContext::SetExecutingCommandList(FRHICommandListBase * InCmdList)
```

Выполняет присваивание ExecutingCmdList из InCmdList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 550–553

```
552 Записывает в ExecutingCmdList значение InCmdList
```

<a id="sym-1516519"></a>

## IRHIComputeContext::ShouldEmitBreadcrumbs

Source/Runtime/RHI/Public/RHIContext.h, строка 560 · prototype

```
bool IRHIComputeContext::ShouldEmitBreadcrumbs() const
```

[Разбор связанной реализации](symbols-1516.md#sym-1515948)

Комментарий исходника

```

Returns true if RHI breadcrumb strings should be emitted to platform GPU profiling APIs.
Platform RHI implementations should check for this inside RHIBeginBreadcrumbGPU and RHIEndBreadcrumbGPU.
```

<a id="sym-1516520"></a>

## RHIGenerateCrossGPUPreTransferFences

Source/Runtime/RHI/Public/RHIContext.h, строка 574 · prototype

```
void RHIGenerateCrossGPUPreTransferFences(TConstArrayView<FTransferResourceParams> Params,TArray<FCrossGPUTransferFence * > & OutPreTransfer)
```

Комментарий исходника

```
Utility function to generate pre-transfer sync points to pass to CrossGPUTransferSignal and CrossGPUTransfer
```

<a id="sym-1516521"></a>

## IRHICommandContext::~IRHICommandContext

Source/Runtime/RHI/Public/RHIContext.h, строка 689 · prototype

```
IRHICommandContext::~IRHICommandContext()
```

Явное объявление · строки 689–689

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516522"></a>

## IRHICommandContext::GetPipeline

Source/Runtime/RHI/Public/RHIContext.h, строка 691 · function

```
ERHIPipeline IRHICommandContext::GetPipeline() const
```

AST · строки 691–694

```
693 Возвращает ERHIPipeline::Graphics
```

<a id="sym-1516523"></a>

## IRHICommandContext::RHIDispatchComputeShader

Source/Runtime/RHI/Public/RHIContext.h, строка 696 · prototype

```
void IRHICommandContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516524"></a>

## IRHICommandContext::RHIDispatchIndirectComputeShader

Source/Runtime/RHI/Public/RHIContext.h, строка 698 · prototype

```
void IRHICommandContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

Явное объявление · строки 698–698

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516525"></a>

## IRHICommandContext::RHISetMultipleViewports

Source/Runtime/RHI/Public/RHIContext.h, строка 703 · prototype

```
void IRHICommandContext::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

Явное объявление · строки 703–703

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516526"></a>

## IRHICommandContext::RHIResummarizeHTile

Source/Runtime/RHI/Public/RHIContext.h, строка 709 · function

```
void IRHICommandContext::RHIResummarizeHTile(FRHITexture * DepthTexture)
```

AST · строки 709–712

```
710 Пустое тело функции.
```

<a id="sym-1516527"></a>

## IRHICommandContext::RHIBeginRenderQuery

Source/Runtime/RHI/Public/RHIContext.h, строка 714 · prototype

```
void IRHICommandContext::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

Явное объявление · строки 714–714

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516528"></a>

## IRHICommandContext::RHIEndRenderQuery

Source/Runtime/RHI/Public/RHIContext.h, строка 716 · prototype

```
void IRHICommandContext::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

Явное объявление · строки 716–716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516529"></a>

## IRHICommandContext::RHISetStreamSource

Source/Runtime/RHI/Public/RHIContext.h, строка 718 · prototype

```
void IRHICommandContext::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516530"></a>

## IRHICommandContext::RHISetViewport

Source/Runtime/RHI/Public/RHIContext.h, строка 724 · prototype

```
void IRHICommandContext::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

Явное объявление · строки 724–724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516531"></a>

## IRHICommandContext::RHISetStereoViewport

Source/Runtime/RHI/Public/RHIContext.h, строка 726 · function

```
void IRHICommandContext::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

AST · строки 726–729

```
727 Пустое тело функции.
```

<a id="sym-1516532"></a>

## IRHICommandContext::RHISetScissorRect

Source/Runtime/RHI/Public/RHIContext.h, строка 735 · prototype

```
void IRHICommandContext::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

Явное объявление · строки 735–735

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516533"></a>

## IRHICommandContext::RHISetGraphicsPipelineState

Source/Runtime/RHI/Public/RHIContext.h, строка 737 · prototype

```
void IRHICommandContext::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

Явное объявление · строки 737–737

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516534"></a>

## IRHICommandContext::RHISetGraphicsPipelineState

Source/Runtime/RHI/Public/RHIContext.h, строка 740 · prototype

```
void IRHICommandContext::RHISetGraphicsPipelineState(const FGraphicsPipelineStateInitializer & PsoInit,uint32 StencilRef,bool bApplyAdditionalState)
```

Явное объявление · строки 740–740

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516535"></a>

## IRHICommandContext::RHISetShaderParameters

Source/Runtime/RHI/Public/RHIContext.h, строка 749 · prototype

```
void IRHICommandContext::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

Явное объявление · строки 749–749

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516536"></a>

## IRHICommandContext::RHISetBatchedShaderParameters

Source/Runtime/RHI/Public/RHIContext.h, строка 751 · function

```
void IRHICommandContext::RHISetBatchedShaderParameters(FRHIGraphicsShader * InShader,FRHIBatchedShaderParameters & InBatchedParameters)
```

AST · строки 751–761

```
753 Вызывает RHISetShaderParameters( InShader, InBatchedParameters.ParametersData, InBatchedParameters.Parameters, InBatchedParameters.ResourceParameters, InBatchedParameters.BindlessParameters)
760 Вызывает InBatchedParameters.Reset()
```

<a id="sym-1516537"></a>

## IRHICommandContext::RHISetShaderUnbinds

Source/Runtime/RHI/Public/RHIContext.h, строка 763 · function

```
void IRHICommandContext::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 763–766

```
765 Вызывает checkf(false, TEXT("RHISetShaderUnbinds called when the active RHI hasn't overridden it and GRHIGlobals.NeedsShaderUnbinds is set."))
```

<a id="sym-1516538"></a>

## IRHICommandContext::RHISetStencilRef

Source/Runtime/RHI/Public/RHIContext.h, строка 768 · function

```
void IRHICommandContext::RHISetStencilRef(uint32 StencilRef)
```

AST · строки 768–768

```
768 Пустое тело функции.
```

<a id="sym-1516539"></a>

## IRHICommandContext::RHISetBlendFactor

Source/Runtime/RHI/Public/RHIContext.h, строка 770 · function

```
void IRHICommandContext::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

AST · строки 770–770

```
770 Пустое тело функции.
```

<a id="sym-1516540"></a>

## IRHICommandContext::RHIDrawPrimitive

Source/Runtime/RHI/Public/RHIContext.h, строка 772 · prototype

```
void IRHICommandContext::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

Явное объявление · строки 772–772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516541"></a>

## IRHICommandContext::RHIDrawPrimitiveIndirect

Source/Runtime/RHI/Public/RHIContext.h, строка 774 · prototype

```
void IRHICommandContext::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

Явное объявление · строки 774–774

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516542"></a>

## IRHICommandContext::RHIDrawIndexedPrimitive

Source/Runtime/RHI/Public/RHIContext.h, строка 777 · prototype

```
void IRHICommandContext::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

Явное объявление · строки 777–777

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516543"></a>

## IRHICommandContext::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/RHI/Public/RHIContext.h, строка 779 · prototype

```
void IRHICommandContext::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

Явное объявление · строки 779–779

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516544"></a>

## IRHICommandContext::RHIMultiDrawIndexedPrimitiveIndirect

Source/Runtime/RHI/Public/RHIContext.h, строка 791 · function

```
void IRHICommandContext::RHIMultiDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset,FRHIBuffer * CountBuffer,uint32 CountBuffeOffset,uint32 MaxDrawArguments)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 791–794

```
793 Вызывает checkNoEntry()
```

<a id="sym-1516545"></a>

## IRHICommandContext::RHIDispatchMeshShader

Source/Runtime/RHI/Public/RHIContext.h, строка 796 · function

```
void IRHICommandContext::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 796–799

```
797 Пустое тело функции.
```

<a id="sym-1516546"></a>

## IRHICommandContext::RHIDispatchIndirectMeshShader

Source/Runtime/RHI/Public/RHIContext.h, строка 801 · function

```
void IRHICommandContext::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 801–804

```
802 Пустое тело функции.
```

<a id="sym-1516547"></a>

## IRHICommandContext::RHISetDepthBounds

Source/Runtime/RHI/Public/RHIContext.h, строка 812 · prototype

```
void IRHICommandContext::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

Явное объявление · строки 812–812

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516548"></a>

## IRHICommandContext::RHIGpuHangCommandListCorruption

Source/Runtime/RHI/Public/RHIContext.h, строка 814 · function

```
void IRHICommandContext::RHIGpuHangCommandListCorruption()
```

AST · строки 814–817

```
815 Пустое тело функции.
```

<a id="sym-1516549"></a>

## IRHICommandContext::RHISetShadingRate

Source/Runtime/RHI/Public/RHIContext.h, строка 819 · function

```
void IRHICommandContext::RHISetShadingRate(EVRSShadingRate ShadingRate,EVRSRateCombiner Combiner)
```

AST · строки 819–822

```
820 Пустое тело функции.
```

<a id="sym-1516550"></a>

## IRHICommandContext::RHIBeginParallelRenderPass

Source/Runtime/RHI/Public/RHIContext.h, строка 824 · function

```
void IRHICommandContext::RHIBeginParallelRenderPass(TSharedPtr<FRHIParallelRenderPassInfo> InInfo,const TCHAR * InName)
```

AST · строки 824–827

```
825 Пустое тело функции.
```

<a id="sym-1516551"></a>

## IRHICommandContext::RHIEndParallelRenderPass

Source/Runtime/RHI/Public/RHIContext.h, строка 829 · function

```
void IRHICommandContext::RHIEndParallelRenderPass()
```

AST · строки 829–832

```
830 Пустое тело функции.
```

<a id="sym-1516552"></a>

## IRHICommandContext::RHIBeginRenderPass

Source/Runtime/RHI/Public/RHIContext.h, строка 834 · prototype

```
void IRHICommandContext::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

Явное объявление · строки 834–834

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516553"></a>

## IRHICommandContext::RHIEndRenderPass

Source/Runtime/RHI/Public/RHIContext.h, строка 836 · prototype

```
void IRHICommandContext::RHIEndRenderPass()
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516554"></a>

## IRHICommandContext::RHINextSubpass

Source/Runtime/RHI/Public/RHIContext.h, строка 838 · function

```
void IRHICommandContext::RHINextSubpass()
```

AST · строки 838–840

```
839 Пустое тело функции.
```

<a id="sym-1516555"></a>

## IRHICommandContext::RHICopyTexture

Source/Runtime/RHI/Public/RHIContext.h, строка 842 · prototype

```
void IRHICommandContext::RHICopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516556"></a>

## IRHICommandContext::RHICopyBufferRegion

Source/Runtime/RHI/Public/RHIContext.h, строка 844 · prototype

```
void IRHICommandContext::RHICopyBufferRegion(FRHIBuffer * DestBuffer,uint64 DstOffset,FRHIBuffer * SourceBuffer,uint64 SrcOffset,uint64 NumBytes)
```

Явное объявление · строки 844–844

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516557"></a>

## IRHICommandContext::RHISetBindingsOnShaderBindingTable

Source/Runtime/RHI/Public/RHIContext.h, строка 846 · function

```
void IRHICommandContext::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 846–849

```
848 Вызывает checkNoEntry()
```

<a id="sym-1516558"></a>

## IRHICommandContext::RHICommitShaderBindingTable

Source/Runtime/RHI/Public/RHIContext.h, строка 851 · function

```
void IRHICommandContext::RHICommitShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIBuffer * InlineBindingDataBuffer)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 851–854

```
853 Вызывает checkNoEntry()
```

<a id="sym-1516559"></a>

## RHICreateBoundShaderState

Source/Runtime/RHI/Public/RHIContext.h, строка 862 · prototype

```
FBoundShaderStateRHIRef RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1516560"></a>

## RHICreateBoundShaderState

Source/Runtime/RHI/Public/RHIContext.h, строка 869 · prototype

```
FBoundShaderStateRHIRef RHICreateBoundShaderState(FRHIAmplificationShader * AmplificationShader,FRHIMeshShader * MeshShader,FRHIPixelShader * PixelShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1516561"></a>

## IRHICommandContextPSOFallback::RHISetBoundShaderState

Source/Runtime/RHI/Public/RHIContext.h, строка 880 · prototype

```
void IRHICommandContextPSOFallback::RHISetBoundShaderState(FRHIBoundShaderState * BoundShaderState)
```

Явное объявление · строки 880–880

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516562"></a>

## IRHICommandContextPSOFallback::RHISetDepthStencilState

Source/Runtime/RHI/Public/RHIContext.h, строка 881 · prototype

```
void IRHICommandContextPSOFallback::RHISetDepthStencilState(FRHIDepthStencilState * NewState,uint32 StencilRef)
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516563"></a>

## IRHICommandContextPSOFallback::RHISetRasterizerState

Source/Runtime/RHI/Public/RHIContext.h, строка 882 · prototype

```
void IRHICommandContextPSOFallback::RHISetRasterizerState(FRHIRasterizerState * NewState)
```

Явное объявление · строки 882–882

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516564"></a>

## IRHICommandContextPSOFallback::RHISetBlendState

Source/Runtime/RHI/Public/RHIContext.h, строка 883 · prototype

```
void IRHICommandContextPSOFallback::RHISetBlendState(FRHIBlendState * NewState,const FLinearColor & BlendFactor)
```

Явное объявление · строки 883–883

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516565"></a>

## IRHICommandContextPSOFallback::RHIEnableDepthBoundsTest

Source/Runtime/RHI/Public/RHIContext.h, строка 884 · prototype

```
void IRHICommandContextPSOFallback::RHIEnableDepthBoundsTest(bool bEnable)
```

Явное объявление · строки 884–884

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516566"></a>

## IRHICommandContextPSOFallback::RHISetComputeShader

Source/Runtime/RHI/Public/RHIContext.h, строка 885 · prototype

```
void IRHICommandContextPSOFallback::RHISetComputeShader(FRHIComputeShader * ComputeShader)
```

Явное объявление · строки 885–885

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516567"></a>

## IRHICommandContextPSOFallback::RHISetGraphicsPipelineState

Source/Runtime/RHI/Public/RHIContext.h, строка 891 · function

```
void IRHICommandContextPSOFallback::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 891–895

```
893 Объявляет — FRHIGraphicsPipelineStateFallBack* FallbackGraphicsState = static_cast<FRHIGraphicsPipelineStateFallBack*>(GraphicsState);
894 Вызывает SetGraphicsPipelineStateFromInitializer(FallbackGraphicsState->Initializer, StencilRef, bApplyAdditionalState)
```

<a id="sym-1516568"></a>

## IRHICommandContextPSOFallback::RHISetGraphicsPipelineState

Source/Runtime/RHI/Public/RHIContext.h, строка 898 · function

```
void IRHICommandContextPSOFallback::RHISetGraphicsPipelineState(const FGraphicsPipelineStateInitializer & PsoInit,uint32 StencilRef,bool bApplyAdditionalState)
```

Передаёт управление SetGraphicsPipelineStateFromInitializer с аргументами PsoInit, StencilRef, bApplyAdditionalState. Сам вызов записан как отдельная инструкция.

AST · строки 898–901

```
900 Вызывает SetGraphicsPipelineStateFromInitializer(PsoInit, StencilRef, bApplyAdditionalState)
```

<a id="sym-1516569"></a>

## IRHICommandContextPSOFallback::RHISetComputePipelineState

Source/Runtime/RHI/Public/RHIContext.h, строка 904 · function

```
void IRHICommandContextPSOFallback::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

AST · строки 904–910

```
906 Если (FRHIComputePipelineStateFallback* FallbackState = static_cast<FRHIComputePipelineStateFallback*>(ComputePipelineState))
908   Вызывает RHISetComputeShader(FallbackState->GetComputeShader())
```

<a id="sym-1516570"></a>

## IRHICommandContextPSOFallback::SetGraphicsPipelineStateFromInitializer

Source/Runtime/RHI/Public/RHIContext.h, строка 913 · prototype

```
void IRHICommandContextPSOFallback::SetGraphicsPipelineStateFromInitializer(const FGraphicsPipelineStateInitializer & PsoInit,uint32 StencilRef,bool bApplyAdditionalState)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514125)

<a id="sym-1516571"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRHI,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
RHI Logging.
```

<a id="sym-1516572"></a>

## FDebugName::FDebugName

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 98 · prototype

```
FDebugName::FDebugName()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513990)

<a id="sym-1516573"></a>

## FDebugName::FDebugName

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 99 · prototype

```
FDebugName::FDebugName(FName InName)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513991)

<a id="sym-1516574"></a>

## FDebugName::FDebugName

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 100 · prototype

```
FDebugName::FDebugName(FName InName,int32 InNumber)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513992)

<a id="sym-1516575"></a>

## FDebugName::operator =

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 102 · prototype

```
FDebugName & FDebugName::operator =(FName Other)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513993)

<a id="sym-1516576"></a>

## FDebugName::ToString

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 104 · prototype

```
FString FDebugName::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513994)

<a id="sym-1516577"></a>

## FDebugName::ToString

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 111 · function

```
uint32 FDebugName::ToString(TCHAR (& Out)[N]) const
```

AST · строки 111–118

```
113 Вызывает UE_STATIC_DEPRECATE(5.6, N < StringBufferSize, "FDebugName::ToString(TCHAR (&Out)[N]) requires a buffer of size of at least FDebugName::StringBufferSize. " "Use ToStringTruncate() if a smaller buffer is required and it is safe for the returned string to be truncated.")
117 Возвращает ToStringInternal(Out, N)
```

<a id="sym-1516578"></a>

## FDebugName::ToStringTruncate

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 127 · function

```
uint32 FDebugName::ToStringTruncate(TCHAR (& Out)[N]) const
```

AST · строки 127–131

```
129 Операция — static_assert(N > 0, "Out buffer must have at least one element.");
130 Возвращает ToStringInternal(Out, N)
```

<a id="sym-1516579"></a>

## FDebugName::IsNone

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 133 · function

```
bool FDebugName::IsNone() const
```

AST · строки 133–133

```
133 Возвращает Name.IsNone() && Number == NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1516580"></a>

## FDebugName::AppendString

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 134 · prototype

```
void FDebugName::AppendString(FStringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513996)

<a id="sym-1516581"></a>

## FDebugName::ToStringInternal

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 140 · prototype

```
uint32 FDebugName::ToStringInternal(TCHAR * Out,uint32 OutSize) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513995)

<a id="sym-1516582"></a>

## IsValidGraphicsFrequency

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 215 · function

```
bool IsValidGraphicsFrequency(EShaderFrequency InShaderFrequency)
```

AST · строки 215–228

```
217 Выбор ветви — switch (InShaderFrequency)
219   Ветка SF_Vertex
219     Возвращает true
220   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
221     Ветка SF_Mesh
221       Возвращает true
222     Ветка SF_Amplification
222       Возвращает true
224   Ветка SF_Pixel
224     Возвращает true
225   Ветка SF_Geometry
225     Возвращает true
227 Возвращает false
```

<a id="sym-1516583"></a>

## IsValidPreRasterizationFrequency

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 230 · function

```
bool IsValidPreRasterizationFrequency(EShaderFrequency InShaderFrequency)
```

AST · строки 230–234

```
233 Возвращает IsValidGraphicsFrequency(InShaderFrequency) && (InShaderFrequency != SF_Pixel)
```

<a id="sym-1516584"></a>

## IsComputeShaderFrequency

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 236 · function

```
bool IsComputeShaderFrequency(EShaderFrequency ShaderFrequency)
```

AST · строки 236–248

```
238 Выбор ветви — switch (ShaderFrequency)
240   Ветка SF_Compute
241   Ветка SF_RayGen
242   Ветка SF_RayMiss
243   Ветка SF_RayHitGroup
244   Ветка SF_RayCallable
245     Возвращает true
247 Возвращает false
```

<a id="sym-1516585"></a>

## uint32

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 369 · prototype

```
static_assert (<=(1U<<uint32 (ERasterizerDepthClipMode::NumBits)),"ERasterizerDepthClipMode::Num will not fit on ERasterizerDepthClipMode::NumBits") uint32(ERasterizerDepthClipMode::Num)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 101](symbols-1514.md#sym-1513279) · [строка 128](symbols-1514.md#sym-1513280) · [строка 42](symbols-1517.md#sym-1516721) · [строка 5872](symbols-1518.md#sym-1517408)

<a id="sym-1516586"></a>

## IsResourceBindingTypeSRV

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 582 · function

```
bool IsResourceBindingTypeSRV(EShaderCodeResourceBindingType Type)
```

AST · строки 582–620

```
584 Выбор ветви — switch (Type)
586   Ветка EShaderCodeResourceBindingType::Texture2D
587   Ветка EShaderCodeResourceBindingType::Texture2DArray
588   Ветка EShaderCodeResourceBindingType::Texture2DMultiView
589   Ветка EShaderCodeResourceBindingType::Texture2DMS
590   Ветка EShaderCodeResourceBindingType::TextureCube
591   Ветка EShaderCodeResourceBindingType::TextureCubeArray
592   Ветка EShaderCodeResourceBindingType::Texture3D
593   Ветка EShaderCodeResourceBindingType::ByteAddressBuffer
594   Ветка EShaderCodeResourceBindingType::StructuredBuffer
595   Ветка EShaderCodeResourceBindingType::Buffer
596   Ветка EShaderCodeResourceBindingType::RaytracingAccelerationStructure
597   Ветка EShaderCodeResourceBindingType::ResourceCollection
598     Возвращает true
599   Ветка EShaderCodeResourceBindingType::RWTexture2D
600   Ветка EShaderCodeResourceBindingType::RWTexture2DArray
601   Ветка EShaderCodeResourceBindingType::RWTexture2DMultiView
602   Ветка EShaderCodeResourceBindingType::RWTextureCube
603   Ветка EShaderCodeResourceBindingType::RWTexture3D
604   Ветка EShaderCodeResourceBindingType::RWByteAddressBuffer
605   Ветка EShaderCodeResourceBindingType::RWStructuredBuffer
606   Ветка EShaderCodeResourceBindingType::RWBuffer
607   Ветка EShaderCodeResourceBindingType::RasterizerOrderedTexture2D
608   Ветка EShaderCodeResourceBindingType::SamplerState
609   Ветка EShaderCodeResourceBindingType::TextureMetadata
610   Ветка EShaderCodeResourceBindingType::RWTextureMetadata
611   Ветка EShaderCodeResourceBindingType::DescriptorRange
612     Возвращает false
613   Ветка EShaderCodeResourceBindingType::MAX
614   Ветка EShaderCodeResourceBindingType::Invalid
615   Ветка default
616     Вызывает ensureMsgf(0, TEXT("Missing or invalid SRV or UAV Type"))
619 Возвращает false
```

<a id="sym-1516587"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 691 · prototype

```
ENUM_CLASS_FLAGS(EUniformBufferBindingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516588"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 713 · prototype

```
ENUM_CLASS_FLAGS(ERHIUniformBufferFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516589"></a>

## IsUniformBufferStaticSlotValid

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 725 · function

```
bool IsUniformBufferStaticSlotValid(const FUniformBufferStaticSlot Slot)
```

Результат определяет оператор < для левого операнда Slot и правого операнда MAX_UNIFORM_BUFFER_STATIC_SLOTS.

AST · строки 725–728

```
727 Возвращает Slot < MAX_UNIFORM_BUFFER_STATIC_SLOTS
```

<a id="sym-1516590"></a>

## FRHIResourceTableEntry::GetEndOfStreamToken

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 733 · function

```
uint32 FRHIResourceTableEntry::GetEndOfStreamToken()
```

AST · строки 733–736

```
735 Возвращает 0xffffffff
```

<a id="sym-1516591"></a>

## FRHIResourceTableEntry::Create

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 738 · function

```
uint32 FRHIResourceTableEntry::Create(uint16 UniformBufferIndex,uint16 ResourceIndex,uint16 BindIndex)
```

AST · строки 738–743

```
740 Возвращает ((UniformBufferIndex & RTD_Mask_UniformBufferIndex) << RTD_Shift_UniformBufferIndex) | ((ResourceIndex & RTD_Mask_ResourceIndex) << RTD_Shift_ResourceIndex) | ((BindIndex & RTD_Mask_BindIndex) << RTD_Shift_BindIndex)
```

<a id="sym-1516592"></a>

## FRHIResourceTableEntry::GetUniformBufferIndex

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 745 · function

```
uint16 FRHIResourceTableEntry::GetUniformBufferIndex(uint32 Data)
```

AST · строки 745–748

```
747 Возвращает (Data >> RTD_Shift_UniformBufferIndex) & RTD_Mask_UniformBufferIndex
```

<a id="sym-1516593"></a>

## FRHIResourceTableEntry::GetResourceIndex

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 750 · function

```
uint16 FRHIResourceTableEntry::GetResourceIndex(uint32 Data)
```

AST · строки 750–753

```
752 Возвращает (Data >> RTD_Shift_ResourceIndex) & RTD_Mask_ResourceIndex
```

<a id="sym-1516594"></a>

## FRHIResourceTableEntry::GetBindIndex

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 755 · function

```
uint16 FRHIResourceTableEntry::GetBindIndex(uint32 Data)
```

AST · строки 755–758

```
757 Возвращает (Data >> RTD_Shift_BindIndex) & RTD_Mask_BindIndex
```

<a id="sym-1516595"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 971 · prototype

```
ENUM_CLASS_FLAGS(EBufferUsageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516596"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1185 · prototype

```
ENUM_CLASS_FLAGS(ETextureCreateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516597"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1386 · prototype

```
ENUM_CLASS_FLAGS(ERHIDescriptorTypeMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516598"></a>

## RHIDescriptorTypeMaskFromType

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1388 · function

```
ERHIDescriptorTypeMask RHIDescriptorTypeMaskFromType(ERHIDescriptorType InType)
```

AST · строки 1388–1395

```
1390 Если (InType == ERHIDescriptorType::Invalid)
1392   Возвращает ERHIDescriptorTypeMask::None
1394 Возвращает static_cast<ERHIDescriptorTypeMask>(1 << static_cast<int32>(InType))
```

<a id="sym-1516599"></a>

## FRHIDescriptorHandle::FRHIDescriptorHandle

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1399 · prototype

```
FRHIDescriptorHandle::FRHIDescriptorHandle()
```

Явное объявление · строки 1399–1399

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516600"></a>

## FRHIDescriptorHandle::FRHIDescriptorHandle

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1401 · function

```
FRHIDescriptorHandle::FRHIDescriptorHandle(ERHIDescriptorType InType,uint32 InIndex)
```

AST · строки 1401–1405

```
1402 Инициализирует — : Index(InIndex) , Type(InType)
1404 Пустое тело функции.
```

<a id="sym-1516601"></a>

## FRHIDescriptorHandle::GetIndex

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1407 · function

```
uint32 FRHIDescriptorHandle::GetIndex() const
```

AST · строки 1407–1410

```
1409 Возвращает Index
```

<a id="sym-1516602"></a>

## FRHIDescriptorHandle::GetType

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1412 · function

```
ERHIDescriptorType FRHIDescriptorHandle::GetType() const
```

AST · строки 1412–1415

```
1414 Возвращает Type
```

<a id="sym-1516603"></a>

## FRHIDescriptorHandle::GetTypeMask

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1417 · function

```
ERHIDescriptorTypeMask FRHIDescriptorHandle::GetTypeMask() const
```

AST · строки 1417–1420

```
1419 Возвращает RHIDescriptorTypeMaskFromType(GetType())
```

<a id="sym-1516604"></a>

## FRHIDescriptorHandle::IsValid

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1422 · function

```
bool FRHIDescriptorHandle::IsValid() const
```

AST · строки 1422–1425

```
1424 Возвращает Index != MAX_uint32 && Type != ERHIDescriptorType::Invalid
```

<a id="sym-1516605"></a>

## IsBindlessDisabled

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1447 · function

```
bool IsBindlessDisabled(ERHIBindlessConfiguration Configuration)
```

Результат определяет оператор == для левого операнда Configuration и правого операнда ERHIBindlessConfiguration::Disabled.

AST · строки 1447–1450

```
1449 Возвращает Configuration == ERHIBindlessConfiguration::Disabled
```

<a id="sym-1516606"></a>

## IsBindlessEnabledForOnlyRayTracing

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1452 · function

```
bool IsBindlessEnabledForOnlyRayTracing(ERHIBindlessConfiguration Configuration)
```

Результат определяет оператор == для левого операнда Configuration и правого операнда ERHIBindlessConfiguration::RayTracing.

AST · строки 1452–1455

```
1454 Возвращает Configuration == ERHIBindlessConfiguration::RayTracing
```

<a id="sym-1516607"></a>

## IsBindlessEnabledForRayTracing

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1457 · function

```
bool IsBindlessEnabledForRayTracing(ERHIBindlessConfiguration Configuration)
```

Результат определяет оператор >= для левого операнда Configuration и правого операнда ERHIBindlessConfiguration::RayTracing.

AST · строки 1457–1460

```
1459 Возвращает Configuration >= ERHIBindlessConfiguration::RayTracing
```

<a id="sym-1516608"></a>

## IsBindlessEnabledForAnyGraphics

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1462 · function

```
bool IsBindlessEnabledForAnyGraphics(ERHIBindlessConfiguration Configuration)
```

Результат определяет оператор >= для левого операнда Configuration и правого операнда ERHIBindlessConfiguration::Minimal.

AST · строки 1462–1465

```
1464 Возвращает Configuration >= ERHIBindlessConfiguration::Minimal
```

<a id="sym-1516609"></a>

## IsBindlessFullyEnabled

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1467 · function

```
bool IsBindlessFullyEnabled(ERHIBindlessConfiguration Configuration)
```

Результат определяет оператор == для левого операнда Configuration и правого операнда ERHIBindlessConfiguration::All.

AST · строки 1467–1470

```
1469 Возвращает Configuration == ERHIBindlessConfiguration::All
```

<a id="sym-1516610"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1533 · prototype

```
ENUM_CLASS_FLAGS(ERHITransitionCreateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516611"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1545 · prototype

```
ENUM_CLASS_FLAGS(EResourceTransitionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516612"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1559 · prototype

```
ENUM_CLASS_FLAGS(ERequestedGPUCrash)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1516613"></a>

## IsRDGTextureReferenceShaderParameterType

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1562 · function

```
bool IsRDGTextureReferenceShaderParameterType(EUniformBufferBaseType BaseType)
```

AST · строки 1562–1571

```
1564 Возвращает BaseType == UBMT_RDG_TEXTURE || BaseType == UBMT_RDG_TEXTURE_SRV || BaseType == UBMT_RDG_TEXTURE_NON_PIXEL_SRV || BaseType == UBMT_RDG_TEXTURE_UAV || BaseType == UBMT_RDG_TEXTURE_ACCESS || BaseType == UBMT_RDG_TEXTURE_ACCESS_ARRAY
```

<a id="sym-1516614"></a>

## IsRDGBufferReferenceShaderParameterType

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1574 · function

```
bool IsRDGBufferReferenceShaderParameterType(EUniformBufferBaseType BaseType)
```

AST · строки 1574–1581

```
1576 Возвращает BaseType == UBMT_RDG_BUFFER_SRV || BaseType == UBMT_RDG_BUFFER_UAV || BaseType == UBMT_RDG_BUFFER_ACCESS || BaseType == UBMT_RDG_BUFFER_ACCESS_ARRAY
```

<a id="sym-1516615"></a>

## IsRDGResourceAccessType

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1584 · function

```
bool IsRDGResourceAccessType(EUniformBufferBaseType BaseType)
```

AST · строки 1584–1591

```
1586 Возвращает BaseType == UBMT_RDG_TEXTURE_ACCESS || BaseType == UBMT_RDG_TEXTURE_ACCESS_ARRAY || BaseType == UBMT_RDG_BUFFER_ACCESS || BaseType == UBMT_RDG_BUFFER_ACCESS_ARRAY
```

<a id="sym-1516616"></a>

## IsRDGResourceReferenceShaderParameterType

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1594 · function

```
bool IsRDGResourceReferenceShaderParameterType(EUniformBufferBaseType BaseType)
```

AST · строки 1594–1597

```
1596 Возвращает IsRDGTextureReferenceShaderParameterType(BaseType) || IsRDGBufferReferenceShaderParameterType(BaseType) || BaseType == UBMT_RDG_UNIFORM_BUFFER
```

<a id="sym-1516617"></a>

## IsShaderParameterTypeReadOnlyRHIResource

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1599 · function

```
bool IsShaderParameterTypeReadOnlyRHIResource(EUniformBufferBaseType BaseType)
```

AST · строки 1599–1607

```
1601 Возвращает BaseType == UBMT_TEXTURE || BaseType == UBMT_SRV || BaseType == UBMT_SAMPLER || BaseType == UBMT_RESOURCE_COLLECTION || BaseType == UBMT_DESCRIPTOR_RANGE
```

<a id="sym-1516618"></a>

## IsShaderParameterTypeRHIResource

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1609 · function

```
bool IsShaderParameterTypeRHIResource(EUniformBufferBaseType BaseType)
```

AST · строки 1609–1614

```
1611 Возвращает IsShaderParameterTypeReadOnlyRHIResource(BaseType) || BaseType == UBMT_UAV
```

<a id="sym-1516619"></a>

## IsShaderParameterTypeForUniformBufferLayout

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1617 · function

```
bool IsShaderParameterTypeForUniformBufferLayout(EUniformBufferBaseType BaseType)
```

AST · строки 1617–1629

```
1619 Возвращает // RHI resource referenced in shader parameter structures. IsShaderParameterTypeRHIResource(BaseType) || // RHI is able to access RHI resources from RDG. IsRDGResourceReferenceShaderParameterType(BaseType) || // Render graph uses FRHIUniformBufferLayout to walk pass' parameters. BaseType == UBMT_REFERENCED_STRUCT || BaseType == UBMT_RENDER_TARGET_BINDING_SLOTS
```

<a id="sym-1516620"></a>

## IsShaderParameterTypeIgnoredByRHI

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1632 · function

```
bool IsShaderParameterTypeIgnoredByRHI(EUniformBufferBaseType BaseType)
```

AST · строки 1632–1644

```
1634 Возвращает // Render targets bindings slots needs to be in FRHIUniformBufferLayout for render graph, but the RHI does not actually need to know about it. BaseType == UBMT_RENDER_TARGET_BINDING_SLOTS || // Custom access states are used by the render graph. IsRDGResourceAccessType(BaseType) || // #yuriy_todo: RHI is able to dereference uniform buffer in root shader parameter structures BaseType == UBMT_REFERENCED_STRUCT || BaseType == UBMT_RDG_UNIFORM_BUFFER
```

<a id="sym-1516621"></a>

## RHIConvertToGpuVendorId

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1646 · function

```
EGpuVendorId RHIConvertToGpuVendorId(uint32 VendorId)
```

AST · строки 1646–1674

```
1648 Выбор ветви — switch ((EGpuVendorId)VendorId)
1650   Ветка EGpuVendorId::NotQueried
1651     Возвращает EGpuVendorId::NotQueried
1653   Ветка EGpuVendorId::Amd
1654   Ветка EGpuVendorId::Kazan
1655   Ветка EGpuVendorId::Codeplay
1656   Ветка EGpuVendorId::Mesa
1657   Ветка EGpuVendorId::ImgTec
1658   Ветка EGpuVendorId::Nvidia
1659   Ветка EGpuVendorId::Arm
1660   Ветка EGpuVendorId::Broadcom
1661   Ветка EGpuVendorId::Qualcomm
1662   Ветка EGpuVendorId::Intel
1663   Ветка EGpuVendorId::Apple
1664   Ветка EGpuVendorId::Vivante
1665   Ветка EGpuVendorId::VeriSilicon
1666   Ветка EGpuVendorId::SamsungAMD
1667   Ветка EGpuVendorId::Microsoft
1668     Возвращает (EGpuVendorId)VendorId
1670   Ветка EGpuVendorId::Unknown
1671   Ветка default
1672     Возвращает EGpuVendorId::Unknown
```

<a id="sym-1516622"></a>

## IsGeometryPipelineShaderFrequency

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1676 · function

```
bool IsGeometryPipelineShaderFrequency(EShaderFrequency Frequency)
```

AST · строки 1676–1697

```
1678 Выбор ветви — switch (Frequency)
1680   Ветка SF_Mesh
1681   Ветка SF_Amplification
1682     Возвращает true
1683   Ветка SF_Vertex
1684   Ветка SF_Pixel
1685   Ветка SF_Geometry
1686   Ветка SF_Compute
1687   Ветка SF_RayGen
1688   Ветка SF_RayMiss
1689   Ветка SF_RayHitGroup
1690   Ветка SF_RayCallable
1691   Ветка SF_WorkGraphRoot
1692   Ветка SF_WorkGraphComputeNode
1693   Ветка SF_NumFrequencies
1694   Ветка default
1695     Возвращает false
```

<a id="sym-1516623"></a>

## IsRayTracingShaderFrequency

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1699 · function

```
bool IsRayTracingShaderFrequency(EShaderFrequency Frequency)
```

AST · строки 1699–1720

```
1701 Выбор ветви — switch (Frequency)
1703   Ветка SF_RayGen
1704   Ветка SF_RayMiss
1705   Ветка SF_RayHitGroup
1706   Ветка SF_RayCallable
1707     Возвращает true
1708   Ветка SF_Vertex
1709   Ветка SF_Mesh
1710   Ветка SF_Amplification
1711   Ветка SF_Pixel
1712   Ветка SF_Geometry
1713   Ветка SF_Compute
1714   Ветка SF_WorkGraphRoot
1715   Ветка SF_WorkGraphComputeNode
1716   Ветка SF_NumFrequencies
1717   Ветка default
1718     Возвращает false
```

<a id="sym-1516624"></a>

## IsWorkGraphShaderFrequency

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1722 · function

```
bool IsWorkGraphShaderFrequency(EShaderFrequency Frequency)
```

AST · строки 1722–1743

```
1724 Выбор ветви — switch (Frequency)
1726   Ветка SF_WorkGraphRoot
1727   Ветка SF_WorkGraphComputeNode
1728     Возвращает true
1729   Ветка SF_Vertex
1730   Ветка SF_Mesh
1731   Ветка SF_Amplification
1732   Ветка SF_Pixel
1733   Ветка SF_Geometry
1734   Ветка SF_Compute
1735   Ветка SF_RayGen
1736   Ветка SF_RayMiss
1737   Ветка SF_RayHitGroup
1738   Ветка SF_RayCallable
1739   Ветка SF_NumFrequencies
1740   Ветка default
1741     Возвращает false
```

<a id="sym-1516625"></a>

## GetRHIResourceType

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1746 · function

```
ERHIResourceType GetRHIResourceType(ETextureDimension)
```

AST · строки 1746–1749

```
1748 Возвращает ERHIResourceType::RRT_Texture
```

<a id="sym-1516626"></a>

## FRHIFlipDetails::FRHIFlipDetails

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1792 · function

```
FRHIFlipDetails::FRHIFlipDetails()
```

AST · строки 1792–1799

```
1793 Инициализирует — : PresentIndex(0) , FlipTimeInSeconds(0) , VBlankTimeInSeconds(0) , VBlankTimeInCycles(0) , Hz(0.f)
1798 Пустое тело функции.
```

<a id="sym-1516627"></a>

## FRHIFlipDetails::FRHIFlipDetails

Source/Runtime/RHI/Public/RHIDefinitions.h, строка 1801 · function

```
FRHIFlipDetails::FRHIFlipDetails(uint64 InPresentIndex,double InFlipTimeInSeconds,double InVBlankTimeInSeconds,uint64 InVBlankTimeInCycles,float InHz)
```

AST · строки 1801–1808

```
1802 Инициализирует — : PresentIndex(InPresentIndex) , FlipTimeInSeconds(InFlipTimeInSeconds) , VBlankTimeInSeconds(InVBlankTimeInSeconds) , VBlankTimeInCycles(InVBlankTimeInCycles) , Hz(InHz)
1807 Пустое тело функции.
```

<a id="sym-1516628"></a>

## FRHIDescriptorResource::FRHIDescriptorResource

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 74 · prototype

```
FRHIDescriptorResource::FRHIDescriptorResource()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516629"></a>

## FRHIDescriptorResource::FRHIDescriptorResource

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 75 · function

```
FRHIDescriptorResource::FRHIDescriptorResource(EType InType,FRHIResource * InResource)
```

AST · строки 75–79

```
76 Инициализирует — : Resource(InResource) , Type(InType)
78 Пустое тело функции.
```

<a id="sym-1516630"></a>

## FRHIDescriptorResource::FRHIDescriptorResource

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 80 · function

```
FRHIDescriptorResource::FRHIDescriptorResource(FRHITexture * InTexture)
```

AST · строки 80–83

```
81 Инициализирует — : FRHIDescriptorResource(FRHIDescriptorResource::EType::Texture, InTexture)
82 Пустое тело функции.
```

<a id="sym-1516631"></a>

## FRHIDescriptorResource::FRHIDescriptorResource

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 84 · function

```
FRHIDescriptorResource::FRHIDescriptorResource(FRHIShaderResourceView * InView)
```

AST · строки 84–87

```
85 Инициализирует — : FRHIDescriptorResource(FRHIDescriptorResource::EType::ResourceView, InView)
86 Пустое тело функции.
```

<a id="sym-1516632"></a>

## FRHIDescriptorResource::FRHIDescriptorResource

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 88 · function

```
FRHIDescriptorResource::FRHIDescriptorResource(FRHIUnorderedAccessView * InUAV)
```

AST · строки 88–91

```
89 Инициализирует — : FRHIDescriptorResource(FRHIDescriptorResource::EType::UnorderedAccessView, InUAV)
90 Пустое тело функции.
```

<a id="sym-1516633"></a>

## FRHIDescriptorResource::operator ==

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 93 · function

```
bool FRHIDescriptorResource::operator ==(const FRHIDescriptorResource & Other) const
```

AST · строки 93–97

```
95 Возвращает Resource == Other.Resource && Type == Other.Type
```

<a id="sym-1516634"></a>

## FRHIDescriptorRange::GetDesc

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 106 · function

```
const FRHIDescriptorRangeDesc & FRHIDescriptorRange::GetDesc() const
```

Границы Ctags · строки 106–109

```
108 Возвращает Desc
```

<a id="sym-1516635"></a>

## FRHIDescriptorRange::IsValid

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 111 · function

```
bool FRHIDescriptorRange::IsValid() const
```

AST · строки 111–114

```
113 Возвращает GetDesc().TypeMask != ERHIDescriptorTypeMask::None
```

<a id="sym-1516636"></a>

## FRHIDescriptorRange::GetShaderData

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 116 · prototype

```
FRHIDescriptorRangeShaderData FRHIDescriptorRange::GetShaderData() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516637"></a>

## FRHIDescriptorRange::GetResource

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 119 · function

```
FRHIDescriptorResource FRHIDescriptorRange::GetResource(int32 Index) const
```

AST · строки 119–123

```
121 Вызывает checkSlow(Index >= 0 && Index < Resources.Num())
122 Возвращает FRHIDescriptorResource(ResourceTypes[Index], Resources[Index].GetReference())
```

<a id="sym-1516638"></a>

## FRHIDescriptorRange::GetNumResources

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 125 · function

```
int32 FRHIDescriptorRange::GetNumResources() const
```

Возвращает результат Resources.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Resources.Num()
```

<a id="sym-1516639"></a>

## FRHIDescriptorRange::GetResourceTypes

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 130 · function

```
TConstArrayView<FRHIDescriptorResource::EType> FRHIDescriptorRange::GetResourceTypes() const
```

Возвращает результат MakeConstArrayView с аргументами ResourceTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает MakeConstArrayView(ResourceTypes)
```

<a id="sym-1516640"></a>

## FRHIDescriptorRange::FRHIDescriptorRange

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 136 · prototype

```
FRHIDescriptorRange::FRHIDescriptorRange(const FRHIDescriptorRangeDesc & InDesc,TConstArrayView<FRHIDescriptorResource> InResources)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514126)

<a id="sym-1516641"></a>

## FRHIDescriptorRange::~FRHIDescriptorRange

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 137 · prototype

```
FRHIDescriptorRange::~FRHIDescriptorRange()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514127)

<a id="sym-1516642"></a>

## FRHIDescriptorRange::FRHIDescriptorRange

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 140 · prototype

```
FRHIDescriptorRange::FRHIDescriptorRange(const FRHIDescriptorRange &)
```

Явное объявление · строки 140–140

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516643"></a>

## FRHIDescriptorRange::operator =

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 141 · prototype

```
FRHIDescriptorRange & FRHIDescriptorRange::operator =(const FRHIDescriptorRange &)
```

Явное объявление · строки 141–141

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1516644"></a>

## FRHIDescriptorRange::UpdateResource

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 144 · prototype

```
void FRHIDescriptorRange::UpdateResource(int32 Index,FRHIDescriptorResource InResource)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514128)

Комментарий исходника

```
Updates a single resource slot. Handles AddRef/Release for the old and new resource.
```

<a id="sym-1516645"></a>

## FRHIDescriptorRange::UpdateResources

Source/Runtime/RHI/Public/RHIDescriptorRange.h, строка 145 · prototype

```
void FRHIDescriptorRange::UpdateResources(int32 StartIndex,TConstArrayView<FRHIDescriptorResource> InResources)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514129)

<a id="sym-1516646"></a>

## FGenericStaticFeatureLevel::FGenericStaticFeatureLevel

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 60 · function

```
FGenericStaticFeatureLevel::FGenericStaticFeatureLevel(const ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 60–60

```
60 Инициализирует — : FeatureLevel(InFeatureLevel)
60 Пустое тело функции.
```

<a id="sym-1516647"></a>

## FGenericStaticFeatureLevel::FGenericStaticFeatureLevel

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 61 · function

```
FGenericStaticFeatureLevel::FGenericStaticFeatureLevel(const TEnumAsByte<ERHIFeatureLevel::Type> InFeatureLevel)
```

AST · строки 61–61

```
61 Инициализирует — : FeatureLevel(InFeatureLevel)
61 Пустое тело функции.
```

<a id="sym-1516648"></a>

## FGenericStaticFeatureLevel::operator ERHIFeatureLevel::Type

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 63 · function

```
FGenericStaticFeatureLevel::operator ERHIFeatureLevel::Type() const
```

Границы Ctags · строки 63–66

```
65 Возвращает FeatureLevel
```

<a id="sym-1516649"></a>

## FGenericStaticFeatureLevel::operator ==

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 68 · function

```
bool FGenericStaticFeatureLevel::operator ==(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор == для левого операнда Other и правого операнда FeatureLevel.

AST · строки 68–71

```
70 Возвращает Other == FeatureLevel
```

<a id="sym-1516650"></a>

## FGenericStaticFeatureLevel::operator !=

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 73 · function

```
bool FGenericStaticFeatureLevel::operator !=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор != для левого операнда Other и правого операнда FeatureLevel.

AST · строки 73–76

```
75 Возвращает Other != FeatureLevel
```

<a id="sym-1516651"></a>

## FGenericStaticFeatureLevel::operator <=

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 78 · function

```
bool FGenericStaticFeatureLevel::operator <=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор <= для левого операнда FeatureLevel и правого операнда Other.

AST · строки 78–81

```
80 Возвращает FeatureLevel <= Other
```

<a id="sym-1516652"></a>

## FGenericStaticFeatureLevel::operator <

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 83 · function

```
bool FGenericStaticFeatureLevel::operator <(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор < для левого операнда FeatureLevel и правого операнда Other.

AST · строки 83–86

```
85 Возвращает FeatureLevel < Other
```

<a id="sym-1516653"></a>

## FGenericStaticFeatureLevel::operator >=

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 88 · function

```
bool FGenericStaticFeatureLevel::operator >=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор >= для левого операнда FeatureLevel и правого операнда Other.

AST · строки 88–91

```
90 Возвращает FeatureLevel >= Other
```

<a id="sym-1516654"></a>

## FGenericStaticFeatureLevel::operator >

Source/Runtime/RHI/Public/RHIFeatureLevel.h, строка 93 · function

```
bool FGenericStaticFeatureLevel::operator >(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор > для левого операнда FeatureLevel и правого операнда Other.

AST · строки 93–96

```
95 Возвращает FeatureLevel > Other
```

<a id="sym-1516655"></a>

## FRHIGPUMemoryReadback::FRHIGPUMemoryReadback

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 24 · function

```
FRHIGPUMemoryReadback::FRHIGPUMemoryReadback(FName RequestName)
```

AST · строки 24–28

```
26 Записывает в Fence значение RHICreateGPUFence(RequestName)
27 Записывает в LastLockGPUIndex значение 0
```

<a id="sym-1516656"></a>

## FRHIGPUMemoryReadback::~FRHIGPUMemoryReadback

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 30 · prototype

```
FRHIGPUMemoryReadback::~FRHIGPUMemoryReadback()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516657"></a>

## FRHIGPUMemoryReadback::IsReady

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 33 · function

```
bool FRHIGPUMemoryReadback::IsReady()
```

AST · строки 33–36

```
35 Возвращает !Fence || (Fence->NumPendingWriteCommands.GetValue() == 0 && Fence->Poll())
```

<a id="sym-1516658"></a>

## FRHIGPUMemoryReadback::IsReady

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 39 · function

```
bool FRHIGPUMemoryReadback::IsReady(FRHIGPUMask GPUMask)
```

AST · строки 39–42

```
41 Возвращает !Fence || Fence->Poll(GPUMask)
```

<a id="sym-1516659"></a>

## FRHIGPUMemoryReadback::ResetReady

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 45 · function

```
void FRHIGPUMemoryReadback::ResetReady()
```

AST · строки 45–51

```
47 Если (Fence)
49   Вызывает Fence->Clear()
```

<a id="sym-1516660"></a>

## FRHIGPUMemoryReadback::Wait

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 53 · function

```
void FRHIGPUMemoryReadback::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

AST · строки 53–59

```
55 Если (Fence)
57   Вызывает Fence->Wait(RHICmdList, GPUMask)
```

<a id="sym-1516661"></a>

## FRHIGPUMemoryReadback::EnqueueCopy

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 67 · function

```
void FRHIGPUMemoryReadback::EnqueueCopy(FRHICommandList & RHICmdList,FRHIBuffer * SourceBuffer,uint32 NumBytes=0)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает unimplemented()
```

<a id="sym-1516662"></a>

## FRHIGPUMemoryReadback::EnqueueCopy

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 72 · function

```
void FRHIGPUMemoryReadback::EnqueueCopy(FRHICommandList & RHICmdList,FRHITexture * SourceTexture,const FIntVector & SourcePosition,uint32 SourceSlice,const FIntVector & Size)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает unimplemented()
```

<a id="sym-1516663"></a>

## FRHIGPUMemoryReadback::EnqueueCopy

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 77 · function

```
void FRHIGPUMemoryReadback::EnqueueCopy(FRHICommandList & RHICmdList,FRHITexture * SourceTexture,FResolveRect Rect=FResolveRect (),uint32 SourceSlice=0)
```

AST · строки 77–93

```
79 Объявляет — FIntVector SourcePosition, Size;
81 Если (Rect.IsValid())
83   Записывает в SourcePosition значение FIntVector(Rect.X1, Rect.Y1, 0)
84   Записывает в Size значение FIntVector(Rect.X2 - Rect.X1, Rect.Y2 - Rect.Y1, 1)
86 Иначе
88   Записывает в SourcePosition значение FIntVector::ZeroValue
89   Записывает в Size значение FIntVector::ZeroValue
92 Вызывает EnqueueCopy(RHICmdList, SourceTexture, SourcePosition, SourceSlice, Size)
```

<a id="sym-1516664"></a>

## FRHIGPUMemoryReadback::Lock

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 101 · function

```
void * FRHIGPUMemoryReadback::Lock(uint32 NumBytes)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–104

```
103 Возвращает nullptr
```

<a id="sym-1516665"></a>

## FRHIGPUMemoryReadback::Unlock

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 110 · function

```
void FRHIGPUMemoryReadback::Unlock()
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-1516666"></a>

## FRHIGPUMemoryReadback::GetLastCopyGPUMask

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 114 · function

```
const FRHIGPUMask & FRHIGPUMemoryReadback::GetLastCopyGPUMask() const
```

Границы Ctags · строки 114–114

```
114 Возвращает LastCopyGPUMask
```

<a id="sym-1516667"></a>

## FRHIGPUMemoryReadback::GetName

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 116 · function

```
FName FRHIGPUMemoryReadback::GetName() const
```

Возвращает результат Fence->GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает Fence->GetFName()
```

<a id="sym-1516668"></a>

## FRHIGPUBufferReadback::FRHIGPUBufferReadback

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 136 · prototype

```
FRHIGPUBufferReadback::FRHIGPUBufferReadback(FName RequestName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514132)

<a id="sym-1516669"></a>

## FRHIGPUBufferReadback::EnqueueCopy

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 138 · prototype

```
void FRHIGPUBufferReadback::EnqueueCopy(FRHICommandList & RHICmdList,FRHIBuffer * SourceBuffer,uint32 NumBytes=0)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514133)

<a id="sym-1516670"></a>

## FRHIGPUBufferReadback::Lock

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 139 · prototype

```
void * FRHIGPUBufferReadback::Lock(uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514134)

<a id="sym-1516671"></a>

## FRHIGPUBufferReadback::Unlock

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 140 · prototype

```
void FRHIGPUBufferReadback::Unlock()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514135)

<a id="sym-1516672"></a>

## FRHIGPUBufferReadback::GetGPUSizeBytes

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 141 · prototype

```
uint64 FRHIGPUBufferReadback::GetGPUSizeBytes() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514136)

<a id="sym-1516673"></a>

## FRHIGPUTextureReadback::FRHIGPUTextureReadback

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 154 · prototype

```
FRHIGPUTextureReadback::FRHIGPUTextureReadback(FName RequestName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514137)

<a id="sym-1516674"></a>

## FRHIGPUTextureReadback::EnqueueCopy

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 158 · prototype

```
void FRHIGPUTextureReadback::EnqueueCopy(FRHICommandList & RHICmdList,FRHITexture * SourceTexture,const FIntVector & SourcePosition,uint32 SourceSlice,const FIntVector & Size)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514138)

<a id="sym-1516675"></a>

## FRHIGPUTextureReadback::Lock

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 160 · prototype

```
void * FRHIGPUTextureReadback::Lock(int32 & OutRowPitchInPixels,int32 * OutBufferHeight=nullptr)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514139)

<a id="sym-1516676"></a>

## FRHIGPUTextureReadback::Unlock

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 161 · prototype

```
void FRHIGPUTextureReadback::Unlock()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514140)

<a id="sym-1516677"></a>

## FRHIGPUTextureReadback::GetGPUSizeBytes

Source/Runtime/RHI/Public/RHIGPUReadback.h, строка 163 · prototype

```
uint64 FRHIGPUTextureReadback::GetGPUSizeBytes() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514141)

<a id="sym-1516678"></a>

## FVertexElementTypeSupportInfo::FVertexElementTypeSupportInfo

Source/Runtime/RHI/Public/RHIGlobals.h, строка 27 · function

```
FVertexElementTypeSupportInfo::FVertexElementTypeSupportInfo()
```

AST · строки 27–27

```
27 Цикл — for (int32 i = 0; i < VET_MAX; i++)
27   Записывает в ElementCaps[i] значение true
```

<a id="sym-1516679"></a>

## FVertexElementTypeSupportInfo::IsSupported

Source/Runtime/RHI/Public/RHIGlobals.h, строка 28 · function

```
bool FVertexElementTypeSupportInfo::IsSupported(EVertexElementType ElementType)
```

Возвращает результат индексирования ElementCaps значением ElementType. Проверка допустимости индекса внутри оператора [] зависит от типа ElementCaps.

AST · строки 28–28

```
28 Возвращает ElementCaps[ElementType]
```

<a id="sym-1516680"></a>

## FVertexElementTypeSupportInfo::SetSupported

Source/Runtime/RHI/Public/RHIGlobals.h, строка 29 · function

```
void FVertexElementTypeSupportInfo::SetSupported(EVertexElementType ElementType,bool bIsSupported)
```

AST · строки 29–29

```
29 Записывает в ElementCaps[ElementType] значение bIsSupported
```

<a id="sym-1516681"></a>

## TRHIGlobal::TRHIGlobal

Source/Runtime/RHI/Public/RHIGlobals.h, строка 40 · prototype

```
TRHIGlobal::TRHIGlobal()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516682"></a>

## TRHIGlobal::TRHIGlobal

Source/Runtime/RHI/Public/RHIGlobals.h, строка 41 · function

```
TRHIGlobal::TRHIGlobal(const TValueType & InValue)
```

AST · строки 41–41

```
41 Инициализирует — : Value(InValue)
41 Пустое тело функции.
```

<a id="sym-1516683"></a>

## TRHIGlobal::operator =

Source/Runtime/RHI/Public/RHIGlobals.h, строка 43 · function

```
TRHIGlobal & TRHIGlobal::operator =(const TValueType & InValue)
```

Границы Ctags · строки 43–47

```
45 Записывает в Value значение InValue
46 Возвращает *this
```

<a id="sym-1516684"></a>

## TRHIGlobal::SetPreviewOverride

Source/Runtime/RHI/Public/RHIGlobals.h, строка 50 · function

```
void TRHIGlobal::SetPreviewOverride(const TValueType & InValue)
```

Выполняет присваивание PreviewValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в PreviewValue значение InValue
```

<a id="sym-1516685"></a>

## TRHIGlobal::operator TValueType

Source/Runtime/RHI/Public/RHIGlobals.h, строка 55 · function

```
TRHIGlobal::operator TValueType() const
```

Границы Ctags · строки 55–58

```
57 Возвращает PreviewValue.IsSet() ? GetPreviewValue() : Value
```

<a id="sym-1516686"></a>

## TRHIGlobal::operator TValueType

Source/Runtime/RHI/Public/RHIGlobals.h, строка 60 · function

```
TRHIGlobal::operator TValueType() const
```

Границы Ctags · строки 60–60

```
60 Возвращает Value
```

<a id="sym-1516687"></a>

## TRHIGlobal::GetPreviewValue

Source/Runtime/RHI/Public/RHIGlobals.h, строка 67 · function

```
TValueType TRHIGlobal::GetPreviewValue() const
```

Возвращает результат PreviewValue.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает PreviewValue.GetValue()
```

<a id="sym-1516688"></a>

## TRHIGlobal::GetPreviewValue

Source/Runtime/RHI/Public/RHIGlobals.h, строка 73 · function

```
int32 TRHIGlobal::GetPreviewValue() const
```

AST · строки 73–77

```
76 Возвращает FMath::Min(PreviewValue.GetValue(), Value)
```

<a id="sym-1516689"></a>

## TRHIGlobal::GetPreviewValue

Source/Runtime/RHI/Public/RHIGlobals.h, строка 80 · function

```
bool TRHIGlobal::GetPreviewValue() const
```

AST · строки 80–84

```
83 Возвращает PreviewValue.GetValue() && Value
```

<a id="sym-1516690"></a>

## FRHIGlobals::FRHIGlobals

Source/Runtime/RHI/Public/RHIGlobals.h, строка 89 · prototype

```
FRHIGlobals::FRHIGlobals()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514142)

<a id="sym-1516691"></a>

## FRHIGlobals::~FRHIGlobals

Source/Runtime/RHI/Public/RHIGlobals.h, строка 90 · prototype

```
FRHIGlobals::~FRHIGlobals()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514143)

<a id="sym-1516692"></a>

## GetMaxConstantBufferByteSize

Source/Runtime/RHI/Public/RHIGlobals.h, строка 980 · function

```
uint64 GetMaxConstantBufferByteSize()
```

AST · строки 980–983

```
982 Возвращает GRHIGlobals.MaxConstantBufferByteSize
```

<a id="sym-1516693"></a>

## GetMaxComputeSharedMemory

Source/Runtime/RHI/Public/RHIGlobals.h, строка 985 · function

```
uint64 GetMaxComputeSharedMemory()
```

AST · строки 985–988

```
987 Возвращает GRHIGlobals.MaxComputeSharedMemory
```

<a id="sym-1516694"></a>

## GetMax2DTextureDimension

Source/Runtime/RHI/Public/RHIGlobals.h, строка 990 · function

```
uint32 GetMax2DTextureDimension()
```

AST · строки 990–993

```
992 Возвращает GRHIGlobals.MaxTextureDimensions
```

<a id="sym-1516695"></a>

## GetMaxCubeTextureDimension

Source/Runtime/RHI/Public/RHIGlobals.h, строка 995 · function

```
uint32 GetMaxCubeTextureDimension()
```

AST · строки 995–998

```
997 Возвращает GRHIGlobals.MaxCubeTextureDimensions
```

<a id="sym-1516696"></a>

## GetMaxTextureArrayLayers

Source/Runtime/RHI/Public/RHIGlobals.h, строка 1000 · function

```
uint32 GetMaxTextureArrayLayers()
```

AST · строки 1000–1003

```
1002 Возвращает GRHIGlobals.MaxTextureArrayLayers
```

<a id="sym-1516697"></a>

## GetMaxTextureSamplers

Source/Runtime/RHI/Public/RHIGlobals.h, строка 1005 · function

```
uint32 GetMaxTextureSamplers()
```

AST · строки 1005–1008

```
1007 Возвращает GRHIGlobals.MaxTextureSamplers
```

<a id="sym-1516698"></a>

## GetMaxWorkGroupInvocations

Source/Runtime/RHI/Public/RHIGlobals.h, строка 1010 · function

```
uint32 GetMaxWorkGroupInvocations()
```

AST · строки 1010–1013

```
1012 Возвращает GRHIGlobals.MaxWorkGroupInvocations
```

<a id="sym-1516699"></a>

## GetFeatureLevelShaderPlatform

Source/Runtime/RHI/Public/RHIGlobals.h, строка 1016 · function

```
EShaderPlatform GetFeatureLevelShaderPlatform(const FStaticFeatureLevel InFeatureLevel)
```

AST · строки 1016–1019

```
1018 Возвращает InFeatureLevel == ERHIFeatureLevel::Num ? EShaderPlatform::SP_NumPlatforms: GRHIGlobals.ShaderPlatformForFeatureLevel[InFeatureLevel]
```

<a id="sym-1516700"></a>

## GetFeatureLevelShaderPlatform_Checked

Source/Runtime/RHI/Public/RHIGlobals.h, строка 1021 · function

```
EShaderPlatform GetFeatureLevelShaderPlatform_Checked(const FStaticFeatureLevel InFeatureLevel)
```

AST · строки 1021–1025

```
1023 Вызывает checkf(!IsRunningCookCommandlet(), TEXT("Calling GetFeatureLevelShaderPlatform while inside a cook commandlet is not correct, as it will return the cookers ShaderPlatform and not the ShaderPlatform you are cooking for"))
1024 Возвращает GetFeatureLevelShaderPlatform(InFeatureLevel)
```

<a id="sym-1516701"></a>

## FRHILockTracker::FTextureLockParams::FTextureLockParams

Source/Runtime/RHI/Public/RHILockTracker.h, строка 11 · prototype

```
FRHILockTracker::FTextureLockParams::FTextureLockParams()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516702"></a>

## FRHILockTracker::FTextureLockParams::FTextureLockParams

Source/Runtime/RHI/Public/RHILockTracker.h, строка 13 · function

```
FRHILockTracker::FTextureLockParams::FTextureLockParams(const FRHILockedTextureDesc & InDesc,EResourceLockMode InLockMode,void * InData,bool bInbDirectLock)
```

AST · строки 13–19

```
14 Инициализирует — : Desc(InDesc) , LockMode(InLockMode) , Data(InData) , bDirectLock(bInbDirectLock)
18 Пустое тело функции.
```

<a id="sym-1516703"></a>

## FRHILockTracker::Lock

Source/Runtime/RHI/Public/RHILockTracker.h, строка 31 · function

```
void FRHILockTracker::Lock(const FRHILockTextureArgs & InArguments,void * InData,bool bInDirectBufferWrite)
```

AST · строки 31–41

```
33 Объявляет — const FRHILockedTextureDesc& Desc = InArguments;
34 Ветка препроцессора — #if DO_CHECK
35   Перебор — for (const FTextureLockParams& OutstandingLock : OutstandingTextureLocks)
37     Вызывает check(Desc != OutstandingLock.Desc || (OutstandingLock.bDirectLock && bInDirectBufferWrite))
40 Вызывает OutstandingTextureLocks.Emplace(Desc, InArguments.LockMode, InData, bInDirectBufferWrite)
```

<a id="sym-1516704"></a>

## FRHILockTracker::Unlock

Source/Runtime/RHI/Public/RHILockTracker.h, строка 43 · function

```
FTextureLockParams FRHILockTracker::Unlock(const FRHILockedTextureDesc & InDesc)
```

AST · строки 43–56

```
45 Цикл — for (int32 Index = 0; Index < OutstandingTextureLocks.Num(); Index++)
47   Если (OutstandingTextureLocks[Index].Desc == InDesc)
49     Объявляет — FTextureLockParams Result = OutstandingTextureLocks[Index];
50     Вызывает OutstandingTextureLocks.RemoveAtSwap(Index, EAllowShrinking::No)
51     Возвращает Result
54 Вызывает RaiseMismatchError()
55 Возвращает FTextureLockParams()
```

<a id="sym-1516705"></a>

## FRHILockTracker::FLockParams::FLockParams

Source/Runtime/RHI/Public/RHILockTracker.h, строка 71 · function

```
FRHILockTracker::FLockParams::FLockParams(void * InRHIBuffer,void * InBuffer,uint32 InOffset,uint32 InBufferSize,EResourceLockMode InLockMode,bool bInbDirectLock,bool bInCreateLock)
```

AST · строки 71–80

```
72 Инициализирует — : RHIBuffer(InRHIBuffer) , Buffer(InBuffer) , BufferSize(InBufferSize) , Offset(InOffset) , LockMode(InLockMode) , bDirectLock(bInbDirectLock) , bCreateLock(bInCreateLock)
79 Пустое тело функции.
```

<a id="sym-1516706"></a>

## FRHILockTracker::FUnlockFenceParams::FUnlockFenceParams

Source/Runtime/RHI/Public/RHILockTracker.h, строка 85 · function

```
FRHILockTracker::FUnlockFenceParams::FUnlockFenceParams(void * InRHIBuffer,FGraphEventRef InUnlockEvent)
```

AST · строки 85–90

```
86 Инициализирует — : RHIBuffer(InRHIBuffer) , UnlockEvent(InUnlockEvent)
88 Пустое тело функции.
```

<a id="sym-1516707"></a>

## FRHILockTracker::FRHILockTracker

Source/Runtime/RHI/Public/RHILockTracker.h, строка 98 · function

```
FRHILockTracker::FRHILockTracker()
```

AST · строки 98–99

```
99 Пустое тело функции.
```

<a id="sym-1516708"></a>

## FRHILockTracker::Lock

Source/Runtime/RHI/Public/RHILockTracker.h, строка 101 · function

```
void FRHILockTracker::Lock(void * RHIBuffer,void * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode,bool bInDirectBufferWrite=false,bool bInCreateLock=false)
```

AST · строки 101–110

```
103 Ветка препроцессора — #if DO_CHECK
104   Перебор — for (auto& Parms : OutstandingLocks)
106     Вызывает check((Parms.RHIBuffer != RHIBuffer) || (Parms.bDirectLock && bInDirectBufferWrite) || Parms.Offset != Offset)
109 Вызывает OutstandingLocks.Add(FLockParams(RHIBuffer, Buffer, Offset, SizeRHI, LockMode, bInDirectBufferWrite, bInCreateLock))
```

<a id="sym-1516709"></a>

## FRHILockTracker::Unlock

Source/Runtime/RHI/Public/RHILockTracker.h, строка 111 · function

```
FLockParams FRHILockTracker::Unlock(void * RHIBuffer,uint32 Offset=0)
```

AST · строки 111–124

```
113 Цикл — for (int32 Index = 0; Index < OutstandingLocks.Num(); Index++)
115   Если (OutstandingLocks[Index].RHIBuffer == RHIBuffer && OutstandingLocks[Index].Offset == Offset)
117     Объявляет — FLockParams Result = OutstandingLocks[Index];
118     Вызывает OutstandingLocks.RemoveAtSwap(Index, EAllowShrinking::No)
119     Возвращает Result
122 Вызывает RaiseMismatchError()
123 Возвращает FLockParams(nullptr, nullptr, 0, 0, RLM_WriteOnly, false, false)
```

<a id="sym-1516710"></a>

## FRHILockTracker::AddUnlockFence

Source/Runtime/RHI/Public/RHILockTracker.h, строка 127 · function

```
void FRHILockTracker::AddUnlockFence(TIndexOrVertexBufferPointer * Buffer,FRHICommandListImmediate & RHICmdList,const FLockParams & LockParms)
```

AST · строки 127–133

```
129 Если (LockParms.LockMode != RLM_WriteOnly || !(Buffer->GetUsage() & BUF_Volatile))
131   Вызывает OutstandingUnlocks.Emplace(Buffer, RHICmdList.RHIThreadFence(true))
```

<a id="sym-1516711"></a>

## FRHILockTracker::WaitForUnlock

Source/Runtime/RHI/Public/RHILockTracker.h, строка 135 · function

```
void FRHILockTracker::WaitForUnlock(void * RHIBuffer)
```

AST · строки 135–146

```
137 Цикл — for (int32 Index = 0; Index < OutstandingUnlocks.Num(); Index++)
139   Если (OutstandingUnlocks[Index].RHIBuffer == RHIBuffer)
141     Вызывает FRHICommandListExecutor::WaitOnRHIThreadFence(OutstandingUnlocks[Index].UnlockEvent)
142     Вызывает OutstandingUnlocks.RemoveAtSwap(Index, EAllowShrinking::No)
143     Завершает вызов без значения
```

<a id="sym-1516712"></a>

## FRHILockTracker::FlushCompleteUnlocks

Source/Runtime/RHI/Public/RHILockTracker.h, строка 148 · function

```
void FRHILockTracker::FlushCompleteUnlocks()
```

AST · строки 148–160

```
150 Объявляет — uint32 Count = OutstandingUnlocks.Num();
151 Цикл — for (uint32 Index = 0; Index < Count; Index++)
153   Если (OutstandingUnlocks[Index].UnlockEvent->IsComplete())
155     Вызывает OutstandingUnlocks.RemoveAt(Index, 1)
156     Операция — --Count
157     Операция — --Index
```

<a id="sym-1516713"></a>

## FRHILockTracker::RaiseMismatchError

Source/Runtime/RHI/Public/RHILockTracker.h, строка 162 · prototype

```
void FRHILockTracker::RaiseMismatchError()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514144)

<a id="sym-1516714"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RHI/Public/RHIMemoryLayout.h, строка 9 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(EVertexElementType)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1516715"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RHI/Public/RHIMemoryLayout.h, строка 10 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(EUniformBufferBaseType)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1516716"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RHI/Public/RHIMemoryLayout.h, строка 11 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(EUniformBufferBindingFlags)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1516717"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RHI/Public/RHIMemoryLayout.h, строка 12 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(ERHIUniformBufferFlags)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1516718"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RHI/Public/RHIMemoryLayout.h, строка 13 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(ERHIFeatureLevel::Type)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1516719"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIPipeline.h, строка 21 · function

```
ENUM_CLASS_FLAGS(ERHIPipeline)
```

Границы Ctags · строки 21–26

```
25 Возвращает Pipelines != ERHIPipeline::None && FMath::IsPowerOfTwo(static_cast<std::underlying_type_t<ERHIPipeline>>(Pipelines))
```

<a id="sym-1516720"></a>

## GetRHIPipelineIndex

Source/Runtime/RHI/Public/RHIPipeline.h, строка 28 · function

```
uint32 GetRHIPipelineIndex(ERHIPipeline Pipeline)
```

AST · строки 28–38

```
30 Выбор ветви — switch (Pipeline)
32   Ветка default
33   Ветка ERHIPipeline::Graphics
34     Возвращает 0
35   Ветка ERHIPipeline::AsyncCompute
36     Возвращает 1
```

<a id="sym-1516721"></a>

## GetRHIPipelineCount

Source/Runtime/RHI/Public/RHIPipeline.h, строка 40 · function

```
uint32 GetRHIPipelineCount()
```

Возвращает результат uint32 с аргументами ERHIPipeline::Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает uint32(ERHIPipeline::Num)
```

<a id="sym-1516722"></a>

## GetEnabledRHIPipelines

Source/Runtime/RHI/Public/RHIPipeline.h, строка 45 · function

```
ERHIPipeline GetEnabledRHIPipelines()
```

Выбирает возвращаемое выражение по условию GRHIGlobals.SupportsEfficientAsyncCompute. При истинном условии вычисляется ERHIPipeline::All, при ложном — ERHIPipeline::Graphics.

AST · строки 45–50

```
47 Возвращает GRHIGlobals.SupportsEfficientAsyncCompute ? ERHIPipeline::All : ERHIPipeline::Graphics
```

<a id="sym-1516723"></a>

## TRHIPipelineArray::operator []

Source/Runtime/RHI/Public/RHIPipeline.h, строка 60 · function

```
ElementType & TRHIPipelineArray::operator [](int32 Index)
```

Границы Ctags · строки 60–63

```
62 Возвращает Base::operator[](Index)
```

<a id="sym-1516724"></a>

## TRHIPipelineArray::operator []

Source/Runtime/RHI/Public/RHIPipeline.h, строка 65 · function

```
const ElementType & TRHIPipelineArray::operator [](int32 Index) const
```

Границы Ctags · строки 65–68

```
67 Возвращает Base::operator[](Index)
```

<a id="sym-1516725"></a>

## TRHIPipelineArray::operator []

Source/Runtime/RHI/Public/RHIPipeline.h, строка 70 · function

```
ElementType & TRHIPipelineArray::operator [](ERHIPipeline Pipeline)
```

Границы Ctags · строки 70–73

```
72 Возвращает Base::operator[](GetRHIPipelineIndex(Pipeline))
```

<a id="sym-1516726"></a>

## TRHIPipelineArray::operator []

Source/Runtime/RHI/Public/RHIPipeline.h, строка 75 · function

```
const ElementType & TRHIPipelineArray::operator [](ERHIPipeline Pipeline) const
```

Границы Ctags · строки 75–78

```
77 Возвращает Base::operator[](GetRHIPipelineIndex(Pipeline))
```

<a id="sym-1516727"></a>

## FRHIResourceCollectionMember::FRHIResourceCollectionMember

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 18 · prototype

```
FRHIResourceCollectionMember::FRHIResourceCollectionMember()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516728"></a>

## FRHIResourceCollectionMember::FRHIResourceCollectionMember

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 19 · function

```
FRHIResourceCollectionMember::FRHIResourceCollectionMember(EType InType,FRHIResource * InResource)
```

AST · строки 19–23

```
20 Инициализирует — : Resource(InResource) , Type(InType)
22 Пустое тело функции.
```

<a id="sym-1516729"></a>

## FRHIResourceCollectionMember::FRHIResourceCollectionMember

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 24 · function

```
FRHIResourceCollectionMember::FRHIResourceCollectionMember(FRHITexture * InTexture)
```

AST · строки 24–27

```
25 Инициализирует — : FRHIResourceCollectionMember(FRHIResourceCollectionMember::EType::Texture, InTexture)
26 Пустое тело функции.
```

<a id="sym-1516730"></a>

## FRHIResourceCollectionMember::FRHIResourceCollectionMember

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 28 · function

```
FRHIResourceCollectionMember::FRHIResourceCollectionMember(FRHITextureReference * InTextureReference)
```

AST · строки 28–31

```
29 Инициализирует — : FRHIResourceCollectionMember(FRHIResourceCollectionMember::EType::TextureReference, InTextureReference)
30 Пустое тело функции.
```

<a id="sym-1516731"></a>

## FRHIResourceCollectionMember::FRHIResourceCollectionMember

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 32 · function

```
FRHIResourceCollectionMember::FRHIResourceCollectionMember(FRHIShaderResourceView * InView)
```

AST · строки 32–35

```
33 Инициализирует — : FRHIResourceCollectionMember(FRHIResourceCollectionMember::EType::ShaderResourceView, InView)
34 Пустое тело функции.
```

<a id="sym-1516732"></a>

## FRHIResourceCollectionMember::FRHIResourceCollectionMember

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 36 · function

```
FRHIResourceCollectionMember::FRHIResourceCollectionMember(FRHISamplerState * InSamplerState)
```

AST · строки 36–39

```
37 Инициализирует — : FRHIResourceCollectionMember(FRHIResourceCollectionMember::EType::Sampler, InSamplerState)
38 Пустое тело функции.
```

<a id="sym-1516733"></a>

## FRHIResourceCollection::FRHIResourceCollection

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 48 · prototype

```
FRHIResourceCollection::FRHIResourceCollection(TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514145)

<a id="sym-1516734"></a>

## FRHIResourceCollection::FRHIResourceCollection

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 49 · prototype

```
FRHIResourceCollection::FRHIResourceCollection(const FRHIResourceCollection &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516735"></a>

## FRHIResourceCollection::~FRHIResourceCollection

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 50 · prototype

```
FRHIResourceCollection::~FRHIResourceCollection()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514146)

<a id="sym-1516736"></a>

## FRHIResourceCollection::UpdateMember

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 52 · prototype

```
void FRHIResourceCollection::UpdateMember(int32 Index,FRHIResourceCollectionMember InMember)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514147)

<a id="sym-1516737"></a>

## FRHIResourceCollection::UpdateMembers

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 53 · prototype

```
void FRHIResourceCollection::UpdateMembers(int32 StartIndex,TConstArrayView<FRHIResourceCollectionMember> NewMembers)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514148)

<a id="sym-1516738"></a>

## FRHIResourceCollection::GetBindlessHandle

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 55 · prototype

```
FRHIDescriptorHandle FRHIResourceCollection::GetBindlessHandle() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514149)

<a id="sym-1516739"></a>

## FRHIResourceCollection::GetMembers

Source/Runtime/RHI/Public/RHIResourceCollection.h, строка 57 · function

```
TConstArrayView<FRHIResourceCollectionMember> FRHIResourceCollection::GetMembers() const
```

Возвращает результат MakeConstArrayView с аргументами Members. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MakeConstArrayView(Members)
```

<a id="sym-1516740"></a>

## FRHIResourceReplaceInfo::TPair::TPair

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 20 · function

```
FRHIResourceReplaceInfo::TPair::TPair(TType * Dst,TType * Src)
```

AST · строки 20–23

```
21 Инициализирует — : Dst(Dst) , Src(Src)
23 Пустое тело функции.
```

<a id="sym-1516741"></a>

## FRHIResourceReplaceInfo::GetType

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 37 · function

```
EType FRHIResourceReplaceInfo::GetType() const
```

AST · строки 37–37

```
37 Возвращает EType(Storage.GetIndex())
```

<a id="sym-1516742"></a>

## FRHIResourceReplaceInfo::GetBuffer

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 39 · function

```
FBuffer const & FRHIResourceReplaceInfo::GetBuffer() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Storage.Get<FBuffer >()
```

<a id="sym-1516743"></a>

## FRHIResourceReplaceInfo::GetRTGeometry

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 40 · function

```
FRTGeometry const & FRHIResourceReplaceInfo::GetRTGeometry() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Storage.Get<FRTGeometry>()
```

<a id="sym-1516744"></a>

## FRHIResourceReplaceInfo::FRHIResourceReplaceInfo

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 42 · function

```
FRHIResourceReplaceInfo::FRHIResourceReplaceInfo(FRHIBuffer * Dst,FRHIBuffer * Src)
```

AST · строки 42–44

```
43 Инициализирует — : Storage(TInPlaceType<FBuffer>(), Dst, Src)
44 Пустое тело функции.
```

<a id="sym-1516745"></a>

## FRHIResourceReplaceInfo::FRHIResourceReplaceInfo

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 46 · function

```
FRHIResourceReplaceInfo::FRHIResourceReplaceInfo(FRHIRayTracingGeometry * Dst,FRHIRayTracingGeometry * Src)
```

AST · строки 46–48

```
47 Инициализирует — : Storage(TInPlaceType<FRTGeometry>(), Dst, Src)
48 Пустое тело функции.
```

<a id="sym-1516746"></a>

## FRHIResourceReplaceBatcher::FRHIResourceReplaceBatcher

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 60 · function

```
FRHIResourceReplaceBatcher::FRHIResourceReplaceBatcher(FRHICommandListBase & RHICmdList,uint32 InitialCapacity=0)
```

AST · строки 60–67

```
61 Инициализирует — : RHICmdList(RHICmdList)
63 Если (InitialCapacity > 0)
65   Вызывает Infos.Reserve(InitialCapacity)
```

<a id="sym-1516747"></a>

## FRHIResourceReplaceBatcher::~FRHIResourceReplaceBatcher

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 69 · prototype

```
FRHIResourceReplaceBatcher::~FRHIResourceReplaceBatcher()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516357)

<a id="sym-1516748"></a>

## FRHIResourceReplaceBatcher::EnqueueReplace

Source/Runtime/RHI/Public/RHIResourceReplace.h, строка 72 · function

```
void FRHIResourceReplaceBatcher::EnqueueReplace(TArgs &&...Args)
```

AST · строки 72–75

```
74 Вызывает Infos.Emplace(Forward<TArgs>(Args)...)
```

<a id="sym-1516749"></a>

## UE::RHIResourceUtils::CreateBufferZeroed

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 11 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferZeroed(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & Desc)
```

AST · строки 11–14

```
13 Возвращает RHICmdList.CreateBuffer(FRHIBufferCreateDesc(Desc).SetInitActionZeroData())
```

<a id="sym-1516750"></a>

## UE::RHIResourceUtils::CreateBufferWithArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 17 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferWithArray(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & Desc,TConstArrayView<TElementType> Array)
```

AST · строки 17–21

```
19 Объявляет — FResourceArrayUploadArrayView UploadView(Array);
20 Возвращает RHICmdList.CreateBuffer(FRHIBufferCreateDesc(Desc).SetInitActionResourceArray(&UploadView))
```

<a id="sym-1516751"></a>

## UE::RHIResourceUtils::CreateBufferWithArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 24 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferWithArray(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & Desc,const TArray<TElementType> & Array)
```

AST · строки 24–27

```
26 Возвращает CreateBufferWithArray(RHICmdList, Desc, TConstArrayView<TElementType>(Array))
```

<a id="sym-1516752"></a>

## UE::RHIResourceUtils::CreateBufferWithArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 30 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferWithArray(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & Desc,const TElementType (& Array)[TCount])
```

AST · строки 30–33

```
32 Возвращает CreateBufferWithArray(RHICmdList, Desc, TConstArrayView<TElementType>(Array, TCount))
```

<a id="sym-1516753"></a>

## UE::RHIResourceUtils::CreateBufferWithValue

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 36 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferWithValue(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & Desc,const TElementType & Value)
```

AST · строки 36–39

```
38 Возвращает CreateBufferWithArray(RHICmdList, Desc, TConstArrayView<TElementType>(&Value, 1))
```

<a id="sym-1516754"></a>

## UE::RHIResourceUtils::CreateBufferFromArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 41 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferFromArray(FRHICommandListBase & RHICmdList,const TCHAR * Name,EBufferUsageFlags UsageFlags,uint32 InStride,const void * InData,uint32 InSizeInBytes)
```

AST · строки 41–51

```
43 Объявляет — FResourceArrayUploadArrayView UploadView(InData, InSizeInBytes);
45 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(Name, InSizeInBytes, InStride, UsageFlags) .DetermineInitialState() .SetInitActionResourceArray(&UploadView);
50 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1516755"></a>

## UE::RHIResourceUtils::CreateBufferFromArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 54 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferFromArray(FRHICommandListBase & RHICmdList,const TCHAR * Name,EBufferUsageFlags UsageFlags,uint32 InStride,ERHIAccess InitialState,TConstArrayView<TElementType> Array)
```

AST · строки 54–64

```
56 Объявляет — FResourceArrayUploadArrayView UploadView(Array);
58 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(Name, UploadView.GetResourceDataSize(), InStride, UsageFlags) .SetInitialState(InitialState) .SetInitActionResourceArray(&UploadView);
63 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1516756"></a>

## UE::RHIResourceUtils::CreateBufferFromArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 67 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferFromArray(FRHICommandListBase & RHICmdList,const TCHAR * Name,EBufferUsageFlags UsageFlags,ERHIAccess InitialState,TConstArrayView<TElementType> Array)
```

AST · строки 67–70

```
69 Возвращает CreateBufferFromArray(RHICmdList, Name, UsageFlags, Array.GetTypeSize(), InitialState, Array)
```

<a id="sym-1516757"></a>

## UE::RHIResourceUtils::CreateBufferFromArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 73 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateBufferFromArray(FRHICommandListBase & RHICmdList,const TCHAR * Name,EBufferUsageFlags UsageFlags,TConstArrayView<TElementType> Array)
```

AST · строки 73–76

```
75 Возвращает CreateBufferFromArray(RHICmdList, Name, UsageFlags, RHIGetDefaultResourceState(UsageFlags, false), Array)
```

<a id="sym-1516758"></a>

## UE::RHIResourceUtils::CreateVertexBufferFromArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 79 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateVertexBufferFromArray(FRHICommandListBase & RHICmdList,const TCHAR * Name,EBufferUsageFlags ExtraFlags,TConstArrayView<TElementType> Array)
```

AST · строки 79–84

```
81 Объявляет — const EBufferUsageFlags Usage = EBufferUsageFlags::VertexBuffer | ExtraFlags;
82 Объявляет — const ERHIAccess InitialState = RHIGetDefaultResourceState(Usage, false);
83 Возвращает CreateBufferFromArray<TElementType>(RHICmdList, Name, Usage, 0, InitialState, Array)
```

<a id="sym-1516759"></a>

## UE::RHIResourceUtils::CreateVertexBufferFromArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 87 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateVertexBufferFromArray(FRHICommandListBase & RHICmdList,const TCHAR * Name,TConstArrayView<TElementType> Array)
```

AST · строки 87–90

```
89 Возвращает CreateVertexBufferFromArray<TElementType>(RHICmdList, Name, EBufferUsageFlags::None, Array)
```

<a id="sym-1516760"></a>

## UE::RHIResourceUtils::CreateIndexBufferFromArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 93 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateIndexBufferFromArray(FRHICommandListBase & RHICmdList,const TCHAR * Name,EBufferUsageFlags ExtraFlags,TConstArrayView<TElementType> Array)
```

AST · строки 93–98

```
95 Объявляет — const EBufferUsageFlags Usage = EBufferUsageFlags::IndexBuffer | ExtraFlags;
96 Объявляет — const ERHIAccess InitialState = RHIGetDefaultResourceState(Usage, false);
97 Возвращает CreateBufferFromArray<TElementType>(RHICmdList, Name, Usage, InitialState, Array)
```

<a id="sym-1516761"></a>

## UE::RHIResourceUtils::CreateIndexBufferFromArray

Source/Runtime/RHI/Public/RHIResourceUtils.h, строка 101 · function

```
FBufferRHIRef UE::RHIResourceUtils::CreateIndexBufferFromArray(FRHICommandListBase & RHICmdList,const TCHAR * Name,TConstArrayView<TElementType> Array)
```

AST · строки 101–104

```
103 Возвращает CreateIndexBufferFromArray<TElementType>(RHICmdList, Name, EBufferUsageFlags::None, Array)
```

<a id="sym-1516762"></a>

## FRHIResource::FRHIResource

Source/Runtime/RHI/Public/RHIResources.h, строка 56 · prototype

```
FRHIResource::FRHIResource(ERHIResourceType InResourceType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514150)

<a id="sym-1516763"></a>

## FRHIResource::~FRHIResource

Source/Runtime/RHI/Public/RHIResources.h, строка 61 · prototype

```
FRHIResource::~FRHIResource()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514151)

Комментарий исходника

```
RHI resources should only be destructed via the deletion queue,
so this is protected to prevent others from 'delete'ing these directly.
```

<a id="sym-1516764"></a>

## FRHIResource::MarkForDelete

Source/Runtime/RHI/Public/RHIResources.h, строка 65 · prototype

```
void FRHIResource::MarkForDelete() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514152)

Комментарий исходника

```
Separate function to avoid force inlining this everywhere. Helps both for code size and performance.
```

<a id="sym-1516765"></a>

## FRHIResource::DeleteResources

Source/Runtime/RHI/Public/RHIResources.h, строка 69 · prototype

```
void FRHIResource::DeleteResources(TArray<FRHIResource * > const & Resources)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514153)

<a id="sym-1516766"></a>

## FRHIResource::GatherResourcesToDelete

Source/Runtime/RHI/Public/RHIResources.h, строка 70 · prototype

```
void FRHIResource::GatherResourcesToDelete(TArray<FRHIResource * > & OutResources,bool bIncludeExtendedLifetimeResources)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514156)

<a id="sym-1516767"></a>

## FRHIResource::AddRef

Source/Runtime/RHI/Public/RHIResources.h, строка 73 · function

```
uint32 FRHIResource::AddRef() const
```

AST · строки 73–78

```
75 Объявляет — int32 NewValue = AtomicFlags.AddRef(std::memory_order_acquire);
76 Вызывает checkSlow(NewValue > 0)
77 Возвращает uint32(NewValue)
```

<a id="sym-1516768"></a>

## FRHIResource::Release

Source/Runtime/RHI/Public/RHIResources.h, строка 80 · function

```
uint32 FRHIResource::Release() const
```

AST · строки 80–91

```
82 Объявляет — int32 NewValue = AtomicFlags.Release(std::memory_order_release);
83 Вызывает check(NewValue >= 0)
85 Если (NewValue == 0)
87   Вызывает MarkForDelete()
89 Вызывает checkSlow(NewValue >= 0)
90 Возвращает uint32(NewValue)
```

<a id="sym-1516769"></a>

## FRHIResource::GetRefCount

Source/Runtime/RHI/Public/RHIResources.h, строка 93 · function

```
uint32 FRHIResource::GetRefCount() const
```

AST · строки 93–98

```
95 Объявляет — int32 CurrentValue = AtomicFlags.GetNumRefs(std::memory_order_relaxed);
96 Вызывает checkSlow(CurrentValue >= 0)
97 Возвращает uint32(CurrentValue)
```

<a id="sym-1516770"></a>

## FRHIResource::IsValid

Source/Runtime/RHI/Public/RHIResources.h, строка 100 · function

```
bool FRHIResource::IsValid() const
```

Возвращает результат AtomicFlags.IsValid с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает AtomicFlags.IsValid(std::memory_order_relaxed)
```

<a id="sym-1516771"></a>

## FRHIResource::DisableLifetimeExtension

Source/Runtime/RHI/Public/RHIResources.h, строка 105 · function

```
void FRHIResource::DisableLifetimeExtension()
```

AST · строки 105–109

```
107 Вызывает ensureMsgf(IsValid(), TEXT("Resource is already marked for deletion. This call is a no-op. DisableLifetimeExtension must be called while still holding a live reference."))
108 Записывает в bAllowExtendLifetime значение false
```

<a id="sym-1516772"></a>

## FRHIResource::GetType

Source/Runtime/RHI/Public/RHIResources.h, строка 111 · function

```
ERHIResourceType FRHIResource::GetType() const
```

AST · строки 111–111

```
111 Возвращает ResourceType
```

<a id="sym-1516773"></a>

## FRHIResource::GetOwnerName

Source/Runtime/RHI/Public/RHIResources.h, строка 113 · function

```
FName FRHIResource::GetOwnerName() const
```

AST · строки 113–120

```
115 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
116   Возвращает OwnerName
117   Ветка препроцессора — #else
118     Возвращает NAME_None
```

<a id="sym-1516774"></a>

## FRHIResource::SetOwnerName

Source/Runtime/RHI/Public/RHIResources.h, строка 122 · function

```
void FRHIResource::SetOwnerName(FName InOwnerName)
```

AST · строки 122–127

```
124 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
125   Записывает в OwnerName значение InOwnerName
```

<a id="sym-1516775"></a>

## FRHIResource::GetResourceInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 132 · prototype

```
bool FRHIResource::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513944)

Комментарий исходника

```
Get resource info if available.
Should return true if the ResourceInfo was filled with data.
```

<a id="sym-1516776"></a>

## FRHIResource::BeginTrackingResource

Source/Runtime/RHI/Public/RHIResources.h, строка 134 · prototype

```
void FRHIResource::BeginTrackingResource(FRHIResource * InResource)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513945)

<a id="sym-1516777"></a>

## FRHIResource::EndTrackingResource

Source/Runtime/RHI/Public/RHIResources.h, строка 135 · prototype

```
void FRHIResource::EndTrackingResource(FRHIResource * InResource)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513946)

<a id="sym-1516778"></a>

## FRHIResource::StartTrackingAllResources

Source/Runtime/RHI/Public/RHIResources.h, строка 136 · prototype

```
void FRHIResource::StartTrackingAllResources()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513947)

<a id="sym-1516779"></a>

## FRHIResource::StopTrackingAllResources

Source/Runtime/RHI/Public/RHIResources.h, строка 137 · prototype

```
void FRHIResource::StopTrackingAllResources()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513948)

<a id="sym-1516780"></a>

## FRHIResource::FAtomicFlags::AddRef

Source/Runtime/RHI/Public/RHIResources.h, строка 150 · function

```
int32 FRHIResource::FAtomicFlags::AddRef(std::memory_order MemoryOrder)
```

AST · строки 150–157

```
152 Объявляет — uint32 OldPacked = Packed.fetch_add(1, MemoryOrder);
153 Вызывает checkf((OldPacked & DeletingBit) == 0, TEXT("Resource is being deleted."))
154 Объявляет — int32 NumRefs = (OldPacked & NumRefsMask) + 1;
155 Вызывает checkf(NumRefs < NumRefsMask, TEXT("Reference count has overflowed."))
156 Возвращает NumRefs
```

<a id="sym-1516781"></a>

## FRHIResource::FAtomicFlags::Release

Source/Runtime/RHI/Public/RHIResources.h, строка 159 · function

```
int32 FRHIResource::FAtomicFlags::Release(std::memory_order MemoryOrder)
```

AST · строки 159–166

```
161 Объявляет — uint32 OldPacked = Packed.fetch_sub(1, MemoryOrder);
162 Вызывает checkf((OldPacked & DeletingBit) == 0, TEXT("Resource is being deleted."))
163 Объявляет — int32 NumRefs = (OldPacked & NumRefsMask) - 1;
164 Вызывает checkf(NumRefs >= 0, TEXT("Reference count has underflowed."))
165 Возвращает NumRefs
```

<a id="sym-1516782"></a>

## FRHIResource::FAtomicFlags::MarkForDelete

Source/Runtime/RHI/Public/RHIResources.h, строка 168 · function

```
bool FRHIResource::FAtomicFlags::MarkForDelete(std::memory_order MemoryOrder)
```

AST · строки 168–173

```
170 Объявляет — uint32 OldPacked = Packed.fetch_or(MarkedForDeleteBit, MemoryOrder);
171 Вызывает check((OldPacked & DeletingBit) == 0)
172 Возвращает (OldPacked & MarkedForDeleteBit) != 0
```

<a id="sym-1516783"></a>

## FRHIResource::FAtomicFlags::UnmarkForDelete

Source/Runtime/RHI/Public/RHIResources.h, строка 175 · function

```
bool FRHIResource::FAtomicFlags::UnmarkForDelete(std::memory_order MemoryOrder)
```

AST · строки 175–182

```
177 Объявляет — uint32 OldPacked = Packed.fetch_xor(MarkedForDeleteBit, MemoryOrder);
178 Вызывает check((OldPacked & DeletingBit) == 0)
179 Объявляет — bool OldMarkedForDelete = (OldPacked & MarkedForDeleteBit) != 0;
180 Вызывает check(OldMarkedForDelete == true)
181 Возвращает OldMarkedForDelete
```

<a id="sym-1516784"></a>

## FRHIResource::FAtomicFlags::Deleting

Source/Runtime/RHI/Public/RHIResources.h, строка 184 · function

```
bool FRHIResource::FAtomicFlags::Deleting()
```

AST · строки 184–203

```
186 Объявляет — uint32 LocalPacked = Packed.load(std::memory_order_acquire);
187 Вызывает check((LocalPacked & MarkedForDeleteBit) != 0)
188 Вызывает check((LocalPacked & DeletingBit) == 0)
189 Объявляет — uint32 NumRefs = LocalPacked & NumRefsMask;
191 Если (NumRefs == 0)
193   Ветка препроцессора — #if DO_CHECK
194     Вызывает Packed.fetch_or(DeletingBit, std::memory_order_acquire)
196   Возвращает true
198 Иначе
200   Вызывает UnmarkForDelete(std::memory_order_release)
201   Возвращает false
```

<a id="sym-1516785"></a>

## FRHIResource::FAtomicFlags::IsValid

Source/Runtime/RHI/Public/RHIResources.h, строка 205 · function

```
bool FRHIResource::FAtomicFlags::IsValid(std::memory_order MemoryOrder)
```

AST · строки 205–209

```
207 Объявляет — uint32 LocalPacked = Packed.load(MemoryOrder);
208 Возвращает (LocalPacked & MarkedForDeleteBit) == 0 && (LocalPacked & NumRefsMask) != 0
```

<a id="sym-1516786"></a>

## FRHIResource::FAtomicFlags::IsMarkedForDelete

Source/Runtime/RHI/Public/RHIResources.h, строка 211 · function

```
bool FRHIResource::FAtomicFlags::IsMarkedForDelete(std::memory_order MemoryOrder)
```

AST · строки 211–214

```
213 Возвращает (Packed.load(MemoryOrder) & MarkedForDeleteBit) != 0
```

<a id="sym-1516787"></a>

## FRHIResource::FAtomicFlags::GetNumRefs

Source/Runtime/RHI/Public/RHIResources.h, строка 216 · function

```
int32 FRHIResource::FAtomicFlags::GetNumRefs(std::memory_order MemoryOrder)
```

AST · строки 216–219

```
218 Возвращает Packed.load(MemoryOrder) & NumRefsMask
```

<a id="sym-1516788"></a>

## FClearValueBinding::FClearValueBinding

Source/Runtime/RHI/Public/RHIResources.h, строка 253 · function

```
FClearValueBinding::FClearValueBinding()
```

AST · строки 253–260

```
254 Инициализирует — : ColorBinding(EClearBinding::EColorBound)
256 Записывает в Value.Color[0] значение 0.0f
257 Записывает в Value.Color[1] значение 0.0f
258 Записывает в Value.Color[2] значение 0.0f
259 Записывает в Value.Color[3] значение 0.0f
```

<a id="sym-1516789"></a>

## FClearValueBinding::FClearValueBinding

Source/Runtime/RHI/Public/RHIResources.h, строка 262 · function

```
FClearValueBinding::FClearValueBinding(EClearBinding NoBinding)
```

AST · строки 262–274

```
263 Инициализирует — : ColorBinding(NoBinding)
265 Вызывает check(ColorBinding == EClearBinding::ENoneBound)
267 Записывает в Value.Color[0] значение 0.0f
268 Записывает в Value.Color[1] значение 0.0f
269 Записывает в Value.Color[2] значение 0.0f
270 Записывает в Value.Color[3] значение 0.0f
272 Записывает в Value.DSValue.Depth значение 0.0f
273 Записывает в Value.DSValue.Stencil значение 0
```

<a id="sym-1516790"></a>

## FClearValueBinding::FClearValueBinding

Source/Runtime/RHI/Public/RHIResources.h, строка 276 · function

```
FClearValueBinding::FClearValueBinding(const FLinearColor & InClearColor)
```

AST · строки 276–283

```
277 Инициализирует — : ColorBinding(EClearBinding::EColorBound)
279 Записывает в Value.Color[0] значение InClearColor.R
280 Записывает в Value.Color[1] значение InClearColor.G
281 Записывает в Value.Color[2] значение InClearColor.B
282 Записывает в Value.Color[3] значение InClearColor.A
```

<a id="sym-1516791"></a>

## FClearValueBinding::FClearValueBinding

Source/Runtime/RHI/Public/RHIResources.h, строка 285 · function

```
FClearValueBinding::FClearValueBinding(float DepthClearValue,uint32 StencilClearValue=0)
```

AST · строки 285–290

```
286 Инициализирует — : ColorBinding(EClearBinding::EDepthStencilBound)
288 Записывает в Value.DSValue.Depth значение DepthClearValue
289 Записывает в Value.DSValue.Stencil значение StencilClearValue
```

<a id="sym-1516792"></a>

## FClearValueBinding::GetClearColor

Source/Runtime/RHI/Public/RHIResources.h, строка 292 · function

```
FLinearColor FClearValueBinding::GetClearColor() const
```

AST · строки 292–296

```
294 Вызывает ensure(ColorBinding == EClearBinding::EColorBound)
295 Возвращает FLinearColor(Value.Color[0], Value.Color[1], Value.Color[2], Value.Color[3])
```

<a id="sym-1516793"></a>

## FClearValueBinding::GetDepthStencil

Source/Runtime/RHI/Public/RHIResources.h, строка 298 · function

```
void FClearValueBinding::GetDepthStencil(float & OutDepth,uint32 & OutStencil) const
```

AST · строки 298–303

```
300 Вызывает ensure(ColorBinding == EClearBinding::EDepthStencilBound)
301 Записывает в OutDepth значение Value.DSValue.Depth
302 Записывает в OutStencil значение Value.DSValue.Stencil
```

<a id="sym-1516794"></a>

## FClearValueBinding::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 305 · function

```
bool FClearValueBinding::operator ==(const FClearValueBinding & Other) const
```

AST · строки 305–327

```
307 Если (ColorBinding == Other.ColorBinding)
309   Если (ColorBinding == EClearBinding::EColorBound)
311     Возвращает Value.Color[0] == Other.Value.Color[0] && Value.Color[1] == Other.Value.Color[1] && Value.Color[2] == Other.Value.Color[2] && Value.Color[3] == Other.Value.Color[3]
318   Если (ColorBinding == EClearBinding::EDepthStencilBound)
320     Возвращает Value.DSValue.Depth == Other.Value.DSValue.Depth && Value.DSValue.Stencil == Other.Value.DSValue.Stencil
324   Возвращает true
326 Возвращает false
```

<a id="sym-1516795"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 329 · function

```
uint32 GetTypeHash(FClearValueBinding const & Binding)
```

AST · строки 329–347

```
331 Объявляет — uint32 Hash = GetTypeHash(Binding.ColorBinding);
333 Если (Binding.ColorBinding == EClearBinding::EColorBound)
335   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Binding.Value.Color[0]))
336   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Binding.Value.Color[1]))
337   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Binding.Value.Color[2]))
338   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Binding.Value.Color[3]))
340 Иначе
340   Если (Binding.ColorBinding == EClearBinding::EDepthStencilBound)
342     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Binding.Value.DSValue.Depth ))
343     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Binding.Value.DSValue.Stencil))
346 Возвращает Hash
```

<a id="sym-1516796"></a>

## FExclusiveDepthStencil::FExclusiveDepthStencil

Source/Runtime/RHI/Public/RHIResources.h, строка 404 · function

```
FExclusiveDepthStencil::FExclusiveDepthStencil(Type InValue=DepthNop_StencilNop)
```

AST · строки 404–407

```
405 Инициализирует — : Value(InValue)
406 Пустое тело функции.
```

<a id="sym-1516797"></a>

## FExclusiveDepthStencil::IsUsingDepthStencil

Source/Runtime/RHI/Public/RHIResources.h, строка 409 · function

```
bool FExclusiveDepthStencil::IsUsingDepthStencil() const
```

Результат определяет оператор != для левого операнда Value и правого операнда DepthNop_StencilNop.

AST · строки 409–412

```
411 Возвращает Value != DepthNop_StencilNop
```

<a id="sym-1516798"></a>

## FExclusiveDepthStencil::IsUsingDepth

Source/Runtime/RHI/Public/RHIResources.h, строка 413 · function

```
bool FExclusiveDepthStencil::IsUsingDepth() const
```

AST · строки 413–416

```
415 Возвращает (ExtractDepth() != DepthNop)
```

<a id="sym-1516799"></a>

## FExclusiveDepthStencil::IsUsingStencil

Source/Runtime/RHI/Public/RHIResources.h, строка 417 · function

```
bool FExclusiveDepthStencil::IsUsingStencil() const
```

AST · строки 417–420

```
419 Возвращает (ExtractStencil() != StencilNop)
```

<a id="sym-1516800"></a>

## FExclusiveDepthStencil::IsDepthWrite

Source/Runtime/RHI/Public/RHIResources.h, строка 421 · function

```
bool FExclusiveDepthStencil::IsDepthWrite() const
```

AST · строки 421–424

```
423 Возвращает ExtractDepth() == DepthWrite
```

<a id="sym-1516801"></a>

## FExclusiveDepthStencil::IsDepthRead

Source/Runtime/RHI/Public/RHIResources.h, строка 425 · function

```
bool FExclusiveDepthStencil::IsDepthRead() const
```

AST · строки 425–428

```
427 Возвращает ExtractDepth() == DepthRead
```

<a id="sym-1516802"></a>

## FExclusiveDepthStencil::IsStencilWrite

Source/Runtime/RHI/Public/RHIResources.h, строка 429 · function

```
bool FExclusiveDepthStencil::IsStencilWrite() const
```

AST · строки 429–432

```
431 Возвращает ExtractStencil() == StencilWrite
```

<a id="sym-1516803"></a>

## FExclusiveDepthStencil::IsStencilRead

Source/Runtime/RHI/Public/RHIResources.h, строка 433 · function

```
bool FExclusiveDepthStencil::IsStencilRead() const
```

AST · строки 433–436

```
435 Возвращает ExtractStencil() == StencilRead
```

<a id="sym-1516804"></a>

## FExclusiveDepthStencil::IsAnyWrite

Source/Runtime/RHI/Public/RHIResources.h, строка 438 · function

```
bool FExclusiveDepthStencil::IsAnyWrite() const
```

AST · строки 438–441

```
440 Возвращает IsDepthWrite() || IsStencilWrite()
```

<a id="sym-1516805"></a>

## FExclusiveDepthStencil::SetDepthWrite

Source/Runtime/RHI/Public/RHIResources.h, строка 443 · function

```
void FExclusiveDepthStencil::SetDepthWrite()
```

AST · строки 443–446

```
445 Записывает в Value значение (Type)(ExtractStencil() | DepthWrite)
```

<a id="sym-1516806"></a>

## FExclusiveDepthStencil::SetStencilWrite

Source/Runtime/RHI/Public/RHIResources.h, строка 447 · function

```
void FExclusiveDepthStencil::SetStencilWrite()
```

AST · строки 447–450

```
449 Записывает в Value значение (Type)(ExtractDepth() | StencilWrite)
```

<a id="sym-1516807"></a>

## FExclusiveDepthStencil::SetDepthStencilWrite

Source/Runtime/RHI/Public/RHIResources.h, строка 451 · function

```
void FExclusiveDepthStencil::SetDepthStencilWrite(bool bDepth,bool bStencil)
```

AST · строки 451–463

```
453 Записывает в Value значение DepthNop_StencilNop
455 Если (bDepth)
457   Вызывает SetDepthWrite()
459 Если (bStencil)
461   Вызывает SetStencilWrite()
```

<a id="sym-1516808"></a>

## FExclusiveDepthStencil::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 464 · function

```
bool FExclusiveDepthStencil::operator ==(const FExclusiveDepthStencil & rhs) const
```

Результат определяет оператор == для левого операнда Value и правого операнда rhs.Value.

AST · строки 464–467

```
466 Возвращает Value == rhs.Value
```

<a id="sym-1516809"></a>

## FExclusiveDepthStencil::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 469 · function

```
bool FExclusiveDepthStencil::operator !=(const FExclusiveDepthStencil & RHS) const
```

Результат определяет оператор != для левого операнда Value и правого операнда RHS.Value.

AST · строки 469–472

```
471 Возвращает Value != RHS.Value
```

<a id="sym-1516810"></a>

## FExclusiveDepthStencil::IsValid

Source/Runtime/RHI/Public/RHIResources.h, строка 474 · function

```
bool FExclusiveDepthStencil::IsValid(FExclusiveDepthStencil & Current) const
```

AST · строки 474–491

```
476 Объявляет — Type Depth = ExtractDepth();
478 Если (Depth != DepthNop && Depth != Current.ExtractDepth())
480   Возвращает false
483 Объявляет — Type Stencil = ExtractStencil();
485 Если (Stencil != StencilNop && Stencil != Current.ExtractStencil())
487   Возвращает false
490 Возвращает true
```

<a id="sym-1516811"></a>

## FExclusiveDepthStencil::GetAccess

Source/Runtime/RHI/Public/RHIResources.h, строка 493 · function

```
void FExclusiveDepthStencil::GetAccess(ERHIAccess & DepthAccess,ERHIAccess & StencilAccess) const
```

AST · строки 493–517

```
495 Записывает в DepthAccess значение ERHIAccess::None
498 Объявляет — constexpr ERHIAccess DSVReadOnlyMask = ERHIAccess::DSVRead;
502 Объявляет — constexpr ERHIAccess DSVReadWriteMask = ERHIAccess::DSVRead | ERHIAccess::DSVWrite;
506 Если (IsUsingDepth())
508   Записывает в DepthAccess значение IsDepthWrite() ? DSVReadWriteMask : DSVReadOnlyMask
511 Записывает в StencilAccess значение ERHIAccess::None
513 Если (IsUsingStencil())
515   Записывает в StencilAccess значение IsStencilWrite() ? DSVReadWriteMask : DSVReadOnlyMask
```

<a id="sym-1516812"></a>

## FExclusiveDepthStencil::EnumerateSubresources

Source/Runtime/RHI/Public/RHIResources.h, строка 520 · function

```
void FExclusiveDepthStencil::EnumerateSubresources(TFunction Function) const
```

AST · строки 520–548

```
522 Если (!IsUsingDepthStencil())
524   Завершает вызов без значения
527 Объявляет — ERHIAccess DepthAccess = ERHIAccess::None;
528 Объявляет — ERHIAccess StencilAccess = ERHIAccess::None;
529 Вызывает GetAccess(DepthAccess, StencilAccess)
532 Если (DepthAccess == StencilAccess)
534   Вызывает Function(DepthAccess, FRHITransitionInfo::kAllSubresources)
537 Иначе
539   Если (DepthAccess != ERHIAccess::None)
541     Вызывает Function(DepthAccess, FRHITransitionInfo::kDepthPlaneSlice)
543   Если (StencilAccess != ERHIAccess::None)
545     Вызывает Function(StencilAccess, FRHITransitionInfo::kStencilPlaneSlice)
```

<a id="sym-1516813"></a>

## FExclusiveDepthStencil::GetReadableTransition

Source/Runtime/RHI/Public/RHIResources.h, строка 555 · function

```
FExclusiveDepthStencil FExclusiveDepthStencil::GetReadableTransition() const
```

AST · строки 555–566

```
557 Объявляет — FExclusiveDepthStencil::Type NewDepthState = IsDepthWrite() ? FExclusiveDepthStencil::DepthRead : FExclusiveDepthStencil::DepthNop;
561 Объявляет — FExclusiveDepthStencil::Type NewStencilState = IsStencilWrite() ? FExclusiveDepthStencil::StencilRead : FExclusiveDepthStencil::StencilNop;
565 Возвращает (FExclusiveDepthStencil::Type)(NewDepthState | NewStencilState)
```

<a id="sym-1516814"></a>

## FExclusiveDepthStencil::GetWritableTransition

Source/Runtime/RHI/Public/RHIResources.h, строка 573 · function

```
FExclusiveDepthStencil FExclusiveDepthStencil::GetWritableTransition() const
```

AST · строки 573–584

```
575 Объявляет — FExclusiveDepthStencil::Type NewDepthState = IsDepthRead() ? FExclusiveDepthStencil::DepthWrite : FExclusiveDepthStencil::DepthNop;
579 Объявляет — FExclusiveDepthStencil::Type NewStencilState = IsStencilRead() ? FExclusiveDepthStencil::StencilWrite : FExclusiveDepthStencil::StencilNop;
583 Возвращает (FExclusiveDepthStencil::Type)(NewDepthState | NewStencilState)
```

<a id="sym-1516815"></a>

## FExclusiveDepthStencil::GetIndex

Source/Runtime/RHI/Public/RHIResources.h, строка 586 · function

```
uint32 FExclusiveDepthStencil::GetIndex() const
```

AST · строки 586–614

```
592 Выбор ветви — switch (Value)
594   Ветка DepthWrite_StencilNop
595   Ветка DepthNop_StencilWrite
596   Ветка DepthWrite_StencilWrite
597   Ветка DepthNop_StencilNop
598     Возвращает 0
600   Ветка DepthRead_StencilNop
601   Ветка DepthRead_StencilWrite
602     Возвращает 1
604   Ветка DepthNop_StencilRead
605   Ветка DepthWrite_StencilRead
606     Возвращает 2
608   Ветка DepthRead_StencilRead
609     Возвращает 3
612 Вызывает check(0)
613 Возвращает -1
```

<a id="sym-1516816"></a>

## FExclusiveDepthStencil::ExtractDepth

Source/Runtime/RHI/Public/RHIResources.h, строка 618 · function

```
Type FExclusiveDepthStencil::ExtractDepth() const
```

AST · строки 618–621

```
620 Возвращает (Type)(Value & DepthMask)
```

<a id="sym-1516817"></a>

## FExclusiveDepthStencil::ExtractStencil

Source/Runtime/RHI/Public/RHIResources.h, строка 622 · function

```
Type FExclusiveDepthStencil::ExtractStencil() const
```

AST · строки 622–625

```
624 Возвращает (Type)(Value & StencilMask)
```

<a id="sym-1516818"></a>

## FRHISamplerState::FRHISamplerState

Source/Runtime/RHI/Public/RHIResources.h, строка 636 · function

```
FRHISamplerState::FRHISamplerState()
```

AST · строки 636–636

```
636 Инициализирует — : FRHIResource(RRT_SamplerState)
636 Пустое тело функции.
```

<a id="sym-1516819"></a>

## FRHISamplerState::IsImmutable

Source/Runtime/RHI/Public/RHIResources.h, строка 637 · function

```
bool FRHISamplerState::IsImmutable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 637–637

```
637 Возвращает false
```

<a id="sym-1516820"></a>

## FRHISamplerState::GetBindlessHandle

Source/Runtime/RHI/Public/RHIResources.h, строка 638 · function

```
FRHIDescriptorHandle FRHISamplerState::GetBindlessHandle() const
```

Возвращает результат FRHIDescriptorHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–638

```
638 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1516821"></a>

## FRHIRasterizerState::FRHIRasterizerState

Source/Runtime/RHI/Public/RHIResources.h, строка 644 · function

```
FRHIRasterizerState::FRHIRasterizerState()
```

AST · строки 644–644

```
644 Инициализирует — : FRHIResource(RRT_RasterizerState)
644 Пустое тело функции.
```

<a id="sym-1516822"></a>

## FRHIRasterizerState::GetInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 645 · function

```
bool FRHIRasterizerState::GetInitializer(struct FRasterizerStateInitializerRHI & Init)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 645–645

```
645 Возвращает false
```

<a id="sym-1516823"></a>

## FRHIDepthStencilState::FRHIDepthStencilState

Source/Runtime/RHI/Public/RHIResources.h, строка 651 · function

```
FRHIDepthStencilState::FRHIDepthStencilState()
```

AST · строки 651–651

```
651 Инициализирует — : FRHIResource(RRT_DepthStencilState)
651 Пустое тело функции.
```

<a id="sym-1516824"></a>

## FRHIDepthStencilState::GetInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 655 · function

```
bool FRHIDepthStencilState::GetInitializer(struct FDepthStencilStateInitializerRHI & Init)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 655–655

```
655 Возвращает false
```

<a id="sym-1516825"></a>

## FRHIBlendState::FRHIBlendState

Source/Runtime/RHI/Public/RHIResources.h, строка 661 · function

```
FRHIBlendState::FRHIBlendState()
```

AST · строки 661–661

```
661 Инициализирует — : FRHIResource(RRT_BlendState)
661 Пустое тело функции.
```

<a id="sym-1516826"></a>

## FRHIBlendState::GetInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 662 · function

```
bool FRHIBlendState::GetInitializer(class FBlendStateInitializerRHI & Init)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 662–662

```
662 Возвращает false
```

<a id="sym-1516827"></a>

## MatchRHIState

Source/Runtime/RHI/Public/RHIResources.h, строка 666 · function

```
bool MatchRHIState(RHIState * LHSState,RHIState * RHSState)
```

AST · строки 666–679

```
668 Объявляет — RHIStateInitializer LHSStateInitializerRHI;
669 Объявляет — RHIStateInitializer RHSStateInitializerRHI;
670 Если (LHSState)
672   Вызывает LHSState->GetInitializer(LHSStateInitializerRHI)
674 Если (RHSState)
676   Вызывает RHSState->GetInitializer(RHSStateInitializerRHI)
678 Возвращает LHSStateInitializerRHI == RHSStateInitializerRHI
```

<a id="sym-1516828"></a>

## FRHIVertexDeclaration::FRHIVertexDeclaration

Source/Runtime/RHI/Public/RHIResources.h, строка 690 · function

```
FRHIVertexDeclaration::FRHIVertexDeclaration()
```

AST · строки 690–690

```
690 Инициализирует — : FRHIResource(RRT_VertexDeclaration)
690 Пустое тело функции.
```

<a id="sym-1516829"></a>

## FRHIVertexDeclaration::GetInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 691 · function

```
bool FRHIVertexDeclaration::GetInitializer(FVertexDeclarationElementList & Init)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 691–691

```
691 Возвращает false
```

<a id="sym-1516830"></a>

## FRHIVertexDeclaration::GetPrecachePSOHash

Source/Runtime/RHI/Public/RHIResources.h, строка 692 · function

```
uint32 FRHIVertexDeclaration::GetPrecachePSOHash() const
```

AST · строки 692–692

```
692 Возвращает 0
```

<a id="sym-1516831"></a>

## FRHIBoundShaderState::FRHIBoundShaderState

Source/Runtime/RHI/Public/RHIResources.h, строка 698 · function

```
FRHIBoundShaderState::FRHIBoundShaderState()
```

AST · строки 698–698

```
698 Инициализирует — : FRHIResource(RRT_BoundShaderState)
698 Пустое тело функции.
```

<a id="sym-1516832"></a>

## operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 740 · function

```
bool operator ==(const FShaderResourceTable & A,const FShaderResourceTable & B)
```

AST · строки 740–763

```
742 Объявляет — bool bEqual = true;
743 Обновляет bEqual операцией &= с (A.ResourceTableBits == B.ResourceTableBits)
744 Обновляет bEqual операцией &= с (A.ShaderResourceViewMap .Num() == B.ShaderResourceViewMap .Num())
745 Обновляет bEqual операцией &= с (A.SamplerMap .Num() == B.SamplerMap .Num())
746 Обновляет bEqual операцией &= с (A.UnorderedAccessViewMap .Num() == B.UnorderedAccessViewMap .Num())
747 Обновляет bEqual операцией &= с (A.ResourceTableLayoutHashes.Num() == B.ResourceTableLayoutHashes.Num())
748 Обновляет bEqual операцией &= с (A.TextureMap .Num() == B.TextureMap .Num())
749 Обновляет bEqual операцией &= с (A.ResourceCollectionMap .Num() == B.ResourceCollectionMap .Num())
751 Если (!bEqual)
753   Возвращает false
756 Обновляет bEqual операцией &= с (FMemory::Memcmp(A.ShaderResourceViewMap .GetData(), B.ShaderResourceViewMap .GetData(), A.ShaderResourceViewMap .GetTypeSize() * A.ShaderResourceViewMap .Num()) == 0)
757 Обновляет bEqual операцией &= с (FMemory::Memcmp(A.SamplerMap .GetData(), B.SamplerMap .GetData(), A.SamplerMap .GetTypeSize() * A.SamplerMap .Num()) == 0)
758 Обновляет bEqual операцией &= с (FMemory::Memcmp(A.UnorderedAccessViewMap .GetData(), B.UnorderedAccessViewMap .GetData(), A.UnorderedAccessViewMap .GetTypeSize() * A.UnorderedAccessViewMap .Num()) == 0)
759 Обновляет bEqual операцией &= с (FMemory::Memcmp(A.ResourceTableLayoutHashes.GetData(), B.ResourceTableLayoutHashes.GetData(), A.ResourceTableLayoutHashes.GetTypeSize() * A.ResourceTableLayoutHashes.Num()) == 0)
760 Обновляет bEqual операцией &= с (FMemory::Memcmp(A.TextureMap .GetData(), B.TextureMap .GetData(), A.TextureMap .GetTypeSize() * A.TextureMap .Num()) == 0)
761 Обновляет bEqual операцией &= с (FMemory::Memcmp(A.ResourceCollectionMap .GetData(), B.ResourceCollectionMap .GetData(), A.ResourceCollectionMap .GetTypeSize() * A.ResourceCollectionMap .Num()) == 0)
762 Возвращает bEqual
```

<a id="sym-1516833"></a>

## operator <<

Source/Runtime/RHI/Public/RHIResources.h, строка 765 · function

```
FArchive & operator <<(FArchive & Ar,FShaderResourceTable & SRT)
```

Границы Ctags · строки 765–776

```
767 Операция — Ar << SRT.ResourceTableBits
768 Операция — Ar << SRT.ShaderResourceViewMap
769 Операция — Ar << SRT.SamplerMap
770 Операция — Ar << SRT.UnorderedAccessViewMap
771 Операция — Ar << SRT.ResourceTableLayoutHashes
772 Операция — Ar << SRT.TextureMap
773 Операция — Ar << SRT.ResourceCollectionMap
775 Возвращает Ar
```

<a id="sym-1516834"></a>

## UE::RHICore::InitStaticUniformBufferSlots

Source/Runtime/RHI/Public/RHIResources.h, строка 785 · prototype

```
void UE::RHICore::InitStaticUniformBufferSlots(FRHIShaderData * ShaderData)
```

Комментарий исходника

```
Workaround for layering issue. FShaderParametersMetadata is in RenderCore,
so we can't move the logic for initializing the StaticSlots array to the RHI module.
```

<a id="sym-1516835"></a>

## FRHICreateShaderDesc::FRHICreateShaderDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 797 · function

```
FRHICreateShaderDesc::FRHICreateShaderDesc(TConstArrayView<uint8> InCode,class FRHIShaderLibrary * InLibrary=nullptr)
```

AST · строки 797–801

```
798 Инициализирует — : Code(InCode) , Library(InLibrary)
800 Пустое тело функции.
```

<a id="sym-1516836"></a>

## FRHICreateShaderDesc::FRHICreateShaderDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 804 · function

```
FRHICreateShaderDesc::FRHICreateShaderDesc(TConstArrayView<uint8> InCode,DeleterType && InDeleter,class FRHIShaderLibrary * InLibrary=nullptr)
```

AST · строки 804–812

```
805 Инициализирует — : Code(InCode) // Giving the view data here serve two purposes: // - Hints on the intent that this ownership correspond to the data behind the View // - Make the Owner valid to differentiate between data that stay valid as long as we keep a reference to it versus temporary data , CodeOwner(MakeShareable((void*)InCode.GetData(), Forward<DeleterType>(InDeleter))) , Library(InLibrary)
811 Пустое тело функции.
```

<a id="sym-1516837"></a>

## FRHIShaderData::GetShaderResourceTable

Source/Runtime/RHI/Public/RHIResources.h, строка 818 · function

```
const FShaderResourceTable & FRHIShaderData::GetShaderResourceTable() const
```

Границы Ctags · строки 818–821

```
820 Возвращает ShaderResourceTable
```

<a id="sym-1516838"></a>

## FRHIShaderData::GetStaticSlots

Source/Runtime/RHI/Public/RHIResources.h, строка 823 · function

```
const TArray<FUniformBufferStaticSlot> & FRHIShaderData::GetStaticSlots() const
```

Границы Ctags · строки 823–826

```
825 Возвращает StaticSlots
```

<a id="sym-1516839"></a>

## FRHIShaderData::SerializeShaderResourceTable

Source/Runtime/RHI/Public/RHIResources.h, строка 828 · function

```
void FRHIShaderData::SerializeShaderResourceTable(FArchive & Ar)
```

AST · строки 828–831

```
830 Операция — Ar << ShaderResourceTable
```

<a id="sym-1516840"></a>

## FRHIShader::SetHash

Source/Runtime/RHI/Public/RHIResources.h, строка 845 · function

```
void FRHIShader::SetHash(const FShaderHash & InHash)
```

Выполняет присваивание Hash из InHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 845–845

```
845 Записывает в Hash значение InHash
```

<a id="sym-1516841"></a>

## FRHIShader::GetHash

Source/Runtime/RHI/Public/RHIResources.h, строка 846 · function

```
const FShaderHash & FRHIShader::GetHash() const
```

Границы Ctags · строки 846–846

```
846 Возвращает Hash
```

<a id="sym-1516842"></a>

## FRHIShader::HasShaderName

Source/Runtime/RHI/Public/RHIResources.h, строка 857 · function

```
bool FRHIShader::HasShaderName() const
```

AST · строки 857–857

```
857 Возвращает !Debug.ShaderName.IsEmpty()
```

<a id="sym-1516843"></a>

## FRHIShader::GetShaderName

Source/Runtime/RHI/Public/RHIResources.h, строка 859 · function

```
const TCHAR * FRHIShader::GetShaderName() const
```

AST · строки 859–864

```
861 Возвращает Debug.ShaderName.Len() ? *Debug.ShaderName : TEXT("<unknown>")
```

<a id="sym-1516844"></a>

## FRHIShader::GetUniformBufferName

Source/Runtime/RHI/Public/RHIResources.h, строка 866 · function

```
FString FRHIShader::GetUniformBufferName(uint32 Index) const
```

AST · строки 866–871

```
868 Возвращает Debug.UniformBufferNames.IsValidIndex(Index) ? Debug.UniformBufferNames[Index].ToString() : TEXT("<unknown>")
```

<a id="sym-1516845"></a>

## FRHIShader::HasShaderName

Source/Runtime/RHI/Public/RHIResources.h, строка 880 · function

```
bool FRHIShader::HasShaderName() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 880–880

```
880 Возвращает false
```

<a id="sym-1516846"></a>

## FRHIShader::GetShaderName

Source/Runtime/RHI/Public/RHIResources.h, строка 881 · function

```
const TCHAR * FRHIShader::GetShaderName() const
```

Возвращает результат TEXT с аргументами "<unknown>". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–881

```
881 Возвращает TEXT("<unknown>")
```

<a id="sym-1516847"></a>

## FRHIShader::GetUniformBufferName

Source/Runtime/RHI/Public/RHIResources.h, строка 882 · function

```
FString FRHIShader::GetUniformBufferName(uint32 Index) const
```

Возвращает результат TEXT с аргументами "<unknown>". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–882

```
882 Возвращает TEXT("<unknown>")
```

<a id="sym-1516848"></a>

## FRHIShader::FRHIShader

Source/Runtime/RHI/Public/RHIResources.h, строка 886 · prototype

```
FRHIShader::FRHIShader()
```

Явное объявление · строки 886–886

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516849"></a>

## FRHIShader::FRHIShader

Source/Runtime/RHI/Public/RHIResources.h, строка 887 · function

```
FRHIShader::FRHIShader(ERHIResourceType InResourceType,EShaderFrequency InFrequency)
```

AST · строки 887–896

```
888 Инициализирует — : FRHIResource(InResourceType) , Frequency(InFrequency) , bNoDerivativeOps(false) , bHasShaderBundleUsage(false) #if PLATFORM_SUPPORTS_SPECIALIZATION_CONSTANTS , bHasSpecializationConstants(false)
895 Пустое тело функции.
```

<a id="sym-1516850"></a>

## FRHIShader::~FRHIShader

Source/Runtime/RHI/Public/RHIResources.h, строка 899 · prototype

```
FRHIShader::~FRHIShader()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513500)

<a id="sym-1516851"></a>

## FRHIShader::SetInUseByPSOCompilation

Source/Runtime/RHI/Public/RHIResources.h, строка 900 · prototype

```
void FRHIShader::SetInUseByPSOCompilation(bool bInUse)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513501)

<a id="sym-1516852"></a>

## FRHIShader::GetFrequency

Source/Runtime/RHI/Public/RHIResources.h, строка 903 · function

```
EShaderFrequency FRHIShader::GetFrequency() const
```

AST · строки 903–906

```
905 Возвращает Frequency
```

<a id="sym-1516853"></a>

## FRHIShader::SetNoDerivativeOps

Source/Runtime/RHI/Public/RHIResources.h, строка 908 · function

```
void FRHIShader::SetNoDerivativeOps(bool bValue)
```

Выполняет присваивание bNoDerivativeOps из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 908–911

```
910 Записывает в bNoDerivativeOps значение bValue
```

<a id="sym-1516854"></a>

## FRHIShader::HasNoDerivativeOps

Source/Runtime/RHI/Public/RHIResources.h, строка 913 · function

```
bool FRHIShader::HasNoDerivativeOps() const
```

AST · строки 913–916

```
915 Возвращает bNoDerivativeOps
```

<a id="sym-1516855"></a>

## FRHIShader::SetShaderBundleUsage

Source/Runtime/RHI/Public/RHIResources.h, строка 918 · function

```
void FRHIShader::SetShaderBundleUsage(bool bValue)
```

Выполняет присваивание bHasShaderBundleUsage из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 918–921

```
920 Записывает в bHasShaderBundleUsage значение bValue
```

<a id="sym-1516856"></a>

## FRHIShader::HasShaderBundleUsage

Source/Runtime/RHI/Public/RHIResources.h, строка 923 · function

```
bool FRHIShader::HasShaderBundleUsage() const
```

AST · строки 923–926

```
925 Возвращает bHasShaderBundleUsage
```

<a id="sym-1516857"></a>

## FRHIShader::SetSpecializationConstants

Source/Runtime/RHI/Public/RHIResources.h, строка 929 · function

```
void FRHIShader::SetSpecializationConstants(bool bValue)
```

Выполняет присваивание bHasSpecializationConstants из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 929–932

```
931 Записывает в bHasSpecializationConstants значение bValue
```

<a id="sym-1516858"></a>

## FRHIShader::HasSpecializationConstants

Source/Runtime/RHI/Public/RHIResources.h, строка 934 · function

```
bool FRHIShader::HasSpecializationConstants() const
```

AST · строки 934–937

```
936 Возвращает bHasSpecializationConstants
```

<a id="sym-1516859"></a>

## FRHIShader::GetSpecializationExclusions

Source/Runtime/RHI/Public/RHIResources.h, строка 939 · function

```
const TMap<uint32,TArray<uint32>> & FRHIShader::GetSpecializationExclusions() const
```

Границы Ctags · строки 939–942

```
941 Возвращает SpecializationExclusions
```

<a id="sym-1516860"></a>

## FRHIShader::SetSpecializationExclusions

Source/Runtime/RHI/Public/RHIResources.h, строка 944 · function

```
void FRHIShader::SetSpecializationExclusions(TMap<uint32,TArray<uint32>> && Exclusions)
```

Выполняет присваивание SpecializationExclusions из Exclusions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 944–947

```
946 Записывает в SpecializationExclusions значение Exclusions
```

<a id="sym-1516861"></a>

## FRHIShader::IsExcludedFromSpecialization

Source/Runtime/RHI/Public/RHIResources.h, строка 949 · function

```
bool FRHIShader::IsExcludedFromSpecialization(uint32 BindPoint,uint32 SpecializationHash) const
```

AST · строки 949–959

```
951 Если (bHasSpecializationConstants)
953   Если (const TArray<uint32>* Array = SpecializationExclusions.Find(BindPoint))
955     Возвращает Array->Find(SpecializationHash) != INDEX_NONE
958 Возвращает false
```

<a id="sym-1516862"></a>

## FRHIShader::HasSpecializationConstants

Source/Runtime/RHI/Public/RHIResources.h, строка 961 · function

```
bool FRHIShader::HasSpecializationConstants() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 961–961

```
961 Возвращает false
```

<a id="sym-1516863"></a>

## FRHIGraphicsShader::FRHIGraphicsShader

Source/Runtime/RHI/Public/RHIResources.h, строка 983 · function

```
FRHIGraphicsShader::FRHIGraphicsShader(ERHIResourceType InResourceType,EShaderFrequency InFrequency)
```

AST · строки 983–984

```
984 Инициализирует — : FRHIShader(InResourceType, InFrequency)
984 Пустое тело функции.
```

<a id="sym-1516864"></a>

## FRHIVertexShader::FRHIVertexShader

Source/Runtime/RHI/Public/RHIResources.h, строка 990 · function

```
FRHIVertexShader::FRHIVertexShader()
```

AST · строки 990–990

```
990 Инициализирует — : FRHIGraphicsShader(RRT_VertexShader, SF_Vertex)
990 Пустое тело функции.
```

<a id="sym-1516865"></a>

## FRHIMeshShader::FRHIMeshShader

Source/Runtime/RHI/Public/RHIResources.h, строка 996 · function

```
FRHIMeshShader::FRHIMeshShader()
```

AST · строки 996–996

```
996 Инициализирует — : FRHIGraphicsShader(RRT_MeshShader, SF_Mesh)
996 Пустое тело функции.
```

<a id="sym-1516866"></a>

## FRHIAmplificationShader::FRHIAmplificationShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1002 · function

```
FRHIAmplificationShader::FRHIAmplificationShader()
```

AST · строки 1002–1002

```
1002 Инициализирует — : FRHIGraphicsShader(RRT_AmplificationShader, SF_Amplification)
1002 Пустое тело функции.
```

<a id="sym-1516867"></a>

## FRHIPixelShader::FRHIPixelShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1008 · function

```
FRHIPixelShader::FRHIPixelShader()
```

AST · строки 1008–1008

```
1008 Инициализирует — : FRHIGraphicsShader(RRT_PixelShader, SF_Pixel)
1008 Пустое тело функции.
```

<a id="sym-1516868"></a>

## FRHIGeometryShader::FRHIGeometryShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1014 · function

```
FRHIGeometryShader::FRHIGeometryShader()
```

AST · строки 1014–1014

```
1014 Инициализирует — : FRHIGraphicsShader(RRT_GeometryShader, SF_Geometry)
1014 Пустое тело функции.
```

<a id="sym-1516869"></a>

## FRHIRayTracingShader::FRHIRayTracingShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1020 · function

```
FRHIRayTracingShader::FRHIRayTracingShader(EShaderFrequency InFrequency)
```

AST · строки 1020–1020

```
1020 Инициализирует — : FRHIShader(RRT_RayTracingShader, InFrequency)
1020 Пустое тело функции.
```

<a id="sym-1516870"></a>

## FRHIRayGenShader::FRHIRayGenShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1030 · function

```
FRHIRayGenShader::FRHIRayGenShader()
```

AST · строки 1030–1030

```
1030 Инициализирует — : FRHIRayTracingShader(SF_RayGen)
1030 Пустое тело функции.
```

<a id="sym-1516871"></a>

## FRHIRayMissShader::FRHIRayMissShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1036 · function

```
FRHIRayMissShader::FRHIRayMissShader()
```

AST · строки 1036–1036

```
1036 Инициализирует — : FRHIRayTracingShader(SF_RayMiss)
1036 Пустое тело функции.
```

<a id="sym-1516872"></a>

## FRHIRayCallableShader::FRHIRayCallableShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1042 · function

```
FRHIRayCallableShader::FRHIRayCallableShader()
```

AST · строки 1042–1042

```
1042 Инициализирует — : FRHIRayTracingShader(SF_RayCallable)
1042 Пустое тело функции.
```

<a id="sym-1516873"></a>

## FRHIRayHitGroupShader::FRHIRayHitGroupShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1048 · function

```
FRHIRayHitGroupShader::FRHIRayHitGroupShader()
```

AST · строки 1048–1048

```
1048 Инициализирует — : FRHIRayTracingShader(SF_RayHitGroup)
1048 Пустое тело функции.
```

<a id="sym-1516874"></a>

## FRHIComputeShader::FRHIComputeShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1054 · function

```
FRHIComputeShader::FRHIComputeShader()
```

AST · строки 1054–1057

```
1054 Инициализирует — : FRHIShader(RRT_ComputeShader, SF_Compute) , Stats(nullptr)
1056 Пустое тело функции.
```

<a id="sym-1516875"></a>

## FRHIComputeShader::SetStats

Source/Runtime/RHI/Public/RHIResources.h, строка 1059 · function

```
void FRHIComputeShader::SetStats(struct FPipelineStateStats * Ptr)
```

Выполняет присваивание Stats из Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1059–1059

```
1059 Записывает в Stats значение Ptr
```

<a id="sym-1516876"></a>

## FRHIComputeShader::UpdateStats

Source/Runtime/RHI/Public/RHIResources.h, строка 1060 · prototype

```
void FRHIComputeShader::UpdateStats()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513502)

<a id="sym-1516877"></a>

## FRHIWorkGraphShader::FRHIWorkGraphShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1069 · function

```
FRHIWorkGraphShader::FRHIWorkGraphShader(EShaderFrequency InFrequency)
```

AST · строки 1069–1072

```
1070 Инициализирует — : FRHIShader(RRT_WorkGraphShader, InFrequency)
1071 Пустое тело функции.
```

<a id="sym-1516878"></a>

## FRHIWorkGraphRootShader::FRHIWorkGraphRootShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1078 · function

```
FRHIWorkGraphRootShader::FRHIWorkGraphRootShader()
```

AST · строки 1078–1078

```
1078 Инициализирует — : FRHIWorkGraphShader(SF_WorkGraphRoot)
1078 Пустое тело функции.
```

<a id="sym-1516879"></a>

## FRHIWorkGraphComputeNodeShader::FRHIWorkGraphComputeNodeShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1084 · function

```
FRHIWorkGraphComputeNodeShader::FRHIWorkGraphComputeNodeShader()
```

AST · строки 1084–1084

```
1084 Инициализирует — : FRHIWorkGraphShader(SF_WorkGraphComputeNode)
1084 Пустое тело функции.
```

<a id="sym-1516880"></a>

## FRHIGraphicsPipelineState::FRHIGraphicsPipelineState

Source/Runtime/RHI/Public/RHIResources.h, строка 1094 · function

```
FRHIGraphicsPipelineState::FRHIGraphicsPipelineState()
```

AST · строки 1094–1094

```
1094 Инициализирует — : FRHIResource(RRT_GraphicsPipelineState)
1094 Пустое тело функции.
```

<a id="sym-1516881"></a>

## FRHIGraphicsPipelineState::SetSortKey

Source/Runtime/RHI/Public/RHIResources.h, строка 1096 · function

```
void FRHIGraphicsPipelineState::SetSortKey(uint64 InSortKey)
```

Выполняет присваивание SortKey из InSortKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1096–1096

```
1096 Записывает в SortKey значение InSortKey
```

<a id="sym-1516882"></a>

## FRHIGraphicsPipelineState::GetSortKey

Source/Runtime/RHI/Public/RHIResources.h, строка 1097 · function

```
uint64 FRHIGraphicsPipelineState::GetSortKey() const
```

AST · строки 1097–1097

```
1097 Возвращает SortKey
```

<a id="sym-1516883"></a>

## FRHIGraphicsPipelineState::GetShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1099 · prototype

```
FRHIGraphicsShader * FRHIGraphicsPipelineState::GetShader(EShaderFrequency Frequency) const
```

Явное объявление · строки 1099–1099

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516884"></a>

## FRHIComputePipelineState::FRHIComputePipelineState

Source/Runtime/RHI/Public/RHIResources.h, строка 1114 · function

```
FRHIComputePipelineState::FRHIComputePipelineState(FRHIComputeShader * InComputeShader)
```

AST · строки 1114–1119

```
1114 Инициализирует — : FRHIResource(RRT_ComputePipelineState) , ComputeShader(InComputeShader)
1118 Вызывает check(InComputeShader)
```

<a id="sym-1516885"></a>

## FRHIComputePipelineState::SetValid

Source/Runtime/RHI/Public/RHIResources.h, строка 1121 · function

```
void FRHIComputePipelineState::SetValid(bool InIsValid)
```

Выполняет присваивание bIsValid из InIsValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1121–1121

```
1121 Записывает в bIsValid значение InIsValid
```

<a id="sym-1516886"></a>

## FRHIComputePipelineState::IsValid

Source/Runtime/RHI/Public/RHIResources.h, строка 1122 · function

```
bool FRHIComputePipelineState::IsValid() const
```

AST · строки 1122–1122

```
1122 Возвращает bIsValid
```

<a id="sym-1516887"></a>

## FRHIComputePipelineState::MarkUsed

Source/Runtime/RHI/Public/RHIResources.h, строка 1123 · function

```
void FRHIComputePipelineState::MarkUsed()
```

Выполняет присваивание bUsed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1123–1123

```
1123 Записывает в bUsed значение true
```

<a id="sym-1516888"></a>

## FRHIComputePipelineState::IsUsed

Source/Runtime/RHI/Public/RHIResources.h, строка 1124 · function

```
bool FRHIComputePipelineState::IsUsed()
```

AST · строки 1124–1124

```
1124 Возвращает bUsed
```

<a id="sym-1516889"></a>

## FRHIComputePipelineState::GetComputeShader

Source/Runtime/RHI/Public/RHIResources.h, строка 1126 · function

```
FRHIComputeShader * FRHIComputePipelineState::GetComputeShader() const
```

AST · строки 1126–1129

```
1128 Возвращает ComputeShader
```

<a id="sym-1516890"></a>

## FRHIWorkGraphPipelineState::FRHIWorkGraphPipelineState

Source/Runtime/RHI/Public/RHIResources.h, строка 1142 · function

```
FRHIWorkGraphPipelineState::FRHIWorkGraphPipelineState()
```

AST · строки 1142–1142

```
1142 Инициализирует — : FRHIResource(RRT_WorkGraphPipelineState)
1142 Пустое тело функции.
```

<a id="sym-1516891"></a>

## FRHIRayTracingPipelineState::FRHIRayTracingPipelineState

Source/Runtime/RHI/Public/RHIResources.h, строка 1151 · function

```
FRHIRayTracingPipelineState::FRHIRayTracingPipelineState(const FRayTracingPipelineStateInitializer & InInitializer)
```

AST · строки 1151–1155

```
1151 Инициализирует — : FRHIResource(RRT_RayTracingPipelineState) #if ENABLE_RHI_VALIDATION , RHIValidation::FRayTracingPipelineState(InInitializer)
1155 Пустое тело функции.
```

<a id="sym-1516892"></a>

## operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 1171 · function

```
bool operator ==(const FRHIUniformBufferResource & A,const FRHIUniformBufferResource & B)
```

AST · строки 1171–1175

```
1173 Возвращает A.MemberOffset == B.MemberOffset && A.MemberType == B.MemberType
```

<a id="sym-1516893"></a>

## FRHIUniformBufferLayout::FRHIUniformBufferLayout

Source/Runtime/RHI/Public/RHIResources.h, строка 1185 · prototype

```
FRHIUniformBufferLayout::FRHIUniformBufferLayout()
```

Явное объявление · строки 1185–1185

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516894"></a>

## FRHIUniformBufferLayout::FRHIUniformBufferLayout

Source/Runtime/RHI/Public/RHIResources.h, строка 1187 · prototype

```
FRHIUniformBufferLayout::FRHIUniformBufferLayout(const FRHIUniformBufferLayoutInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514173)

<a id="sym-1516895"></a>

## FRHIUniformBufferLayout::GetDebugName

Source/Runtime/RHI/Public/RHIResources.h, строка 1189 · function

```
const FString & FRHIUniformBufferLayout::GetDebugName() const
```

Границы Ctags · строки 1189–1192

```
1191 Возвращает Name
```

<a id="sym-1516896"></a>

## FRHIUniformBufferLayout::GetHash

Source/Runtime/RHI/Public/RHIResources.h, строка 1194 · function

```
uint32 FRHIUniformBufferLayout::GetHash() const
```

AST · строки 1194–1198

```
1196 Вызывает checkSlow(Hash != 0)
1197 Возвращает Hash
```

<a id="sym-1516897"></a>

## FRHIUniformBufferLayout::HasRenderTargets

Source/Runtime/RHI/Public/RHIResources.h, строка 1200 · function

```
bool FRHIUniformBufferLayout::HasRenderTargets() const
```

Результат определяет оператор != для левого операнда RenderTargetsOffset и правого операнда kUniformBufferInvalidOffset.

AST · строки 1200–1203

```
1202 Возвращает RenderTargetsOffset != kUniformBufferInvalidOffset
```

<a id="sym-1516898"></a>

## FRHIUniformBufferLayout::HasExternalOutputs

Source/Runtime/RHI/Public/RHIResources.h, строка 1205 · function

```
bool FRHIUniformBufferLayout::HasExternalOutputs() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ERHIUniformBufferFlags::HasNonGraphOutputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1205–1208

```
1207 Возвращает EnumHasAnyFlags(Flags, ERHIUniformBufferFlags::HasNonGraphOutputs)
```

<a id="sym-1516899"></a>

## FRHIUniformBufferLayout::HasStaticSlot

Source/Runtime/RHI/Public/RHIResources.h, строка 1210 · function

```
bool FRHIUniformBufferLayout::HasStaticSlot() const
```

Возвращает результат IsUniformBufferStaticSlotValid с аргументами StaticSlot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1213

```
1212 Возвращает IsUniformBufferStaticSlotValid(StaticSlot)
```

<a id="sym-1516900"></a>

## operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 1253 · function

```
bool operator ==(const FRHIUniformBufferLayout & A,const FRHIUniformBufferLayout & B)
```

AST · строки 1253–1259

```
1255 Возвращает A.ConstantBufferSize == B.ConstantBufferSize && A.StaticSlot == B.StaticSlot && A.BindingFlags == B.BindingFlags && A.Resources == B.Resources
```

<a id="sym-1516901"></a>

## FRHIUniformBuffer::FRHIUniformBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 1268 · prototype

```
FRHIUniformBuffer::FRHIUniformBuffer()
```

Явное объявление · строки 1268–1268

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516902"></a>

## FRHIUniformBuffer::FRHIUniformBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 1271 · function

```
FRHIUniformBuffer::FRHIUniformBuffer(const FRHIUniformBufferLayout * InLayout)
```

AST · строки 1271–1275

```
1272 Инициализирует — : FRHIResource(RRT_UniformBuffer) , Layout(InLayout) , LayoutConstantBufferSize(InLayout->ConstantBufferSize)
1275 Пустое тело функции.
```

<a id="sym-1516903"></a>

## FRHIUniformBuffer::GetSize

Source/Runtime/RHI/Public/RHIResources.h, строка 1278 · function

```
uint32 FRHIUniformBuffer::GetSize() const
```

AST · строки 1278–1282

```
1280 Вызывает check(LayoutConstantBufferSize == Layout->ConstantBufferSize)
1281 Возвращает LayoutConstantBufferSize
```

<a id="sym-1516904"></a>

## FRHIUniformBuffer::GetLayout

Source/Runtime/RHI/Public/RHIResources.h, строка 1283 · function

```
const FRHIUniformBufferLayout & FRHIUniformBuffer::GetLayout() const
```

Границы Ctags · строки 1283–1283

```
1283 Возвращает *Layout
```

<a id="sym-1516905"></a>

## FRHIUniformBuffer::GetLayoutPtr

Source/Runtime/RHI/Public/RHIResources.h, строка 1284 · function

```
const FRHIUniformBufferLayout * FRHIUniformBuffer::GetLayoutPtr() const
```

AST · строки 1284–1284

```
1284 Возвращает Layout
```

<a id="sym-1516906"></a>

## FRHIUniformBuffer::GetResourceTable

Source/Runtime/RHI/Public/RHIResources.h, строка 1286 · function

```
const TArray<TRefCountPtr<FRHIResource>> & FRHIUniformBuffer::GetResourceTable() const
```

Границы Ctags · строки 1286–1286

```
1286 Возвращает ResourceTable
```

<a id="sym-1516907"></a>

## FRHIUniformBuffer::GetBindlessHandle

Source/Runtime/RHI/Public/RHIResources.h, строка 1288 · function

```
FRHIDescriptorHandle FRHIUniformBuffer::GetBindlessHandle() const
```

Возвращает результат FRHIDescriptorHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1288–1291

```
1290 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1516908"></a>

## FRHIUniformBuffer::~FRHIUniformBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 1296 · prototype

```
FRHIUniformBuffer::~FRHIUniformBuffer()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514174)

<a id="sym-1516909"></a>

## UE::RHI::UniformBufferContentMap::Update

Source/Runtime/RHI/Public/RHIResources.h, строка 1308 · prototype

```
void UE::RHI::UniformBufferContentMap::Update(const FRHIUniformBuffer * InUniformBuffer,const void * Contents)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514175)

<a id="sym-1516910"></a>

## UE::RHI::UniformBufferContentMap::Remove

Source/Runtime/RHI/Public/RHIResources.h, строка 1309 · prototype

```
void UE::RHI::UniformBufferContentMap::Remove(const FRHIUniformBuffer * InUniformBuffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514176)

<a id="sym-1516911"></a>

## UE::RHI::UniformBufferContentMap::Get

Source/Runtime/RHI/Public/RHIResources.h, строка 1310 · prototype

```
const void * UE::RHI::UniformBufferContentMap::Get(const FRHIUniformBuffer * InUniformBuffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514177)

<a id="sym-1516912"></a>

## FRHIViewableResource::GetTrackedAccess_Unsafe

Source/Runtime/RHI/Public/RHIResources.h, строка 1317 · function

```
ERHIAccess FRHIViewableResource::GetTrackedAccess_Unsafe() const
```

AST · строки 1317–1320

```
1319 Возвращает TrackedAccess.Access
```

<a id="sym-1516913"></a>

## FRHIViewableResource::GetName

Source/Runtime/RHI/Public/RHIResources.h, строка 1322 · function

```
FName FRHIViewableResource::GetName() const
```

AST · строки 1322–1325

```
1324 Возвращает Name
```

<a id="sym-1516914"></a>

## FRHIViewableResource::GetValidationTrackerResource

Source/Runtime/RHI/Public/RHIResources.h, строка 1328 · prototype

```
RHIValidation::FResource * FRHIViewableResource::GetValidationTrackerResource()
```

Явное объявление · строки 1328–1328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1516915"></a>

## FRHIViewableResource::FRHIViewableResource

Source/Runtime/RHI/Public/RHIResources.h, строка 1332 · function

```
FRHIViewableResource::FRHIViewableResource(ERHIResourceType InResourceType,ERHIAccess InAccess,const TCHAR * InName,FName InOwnerName)
```

AST · строки 1332–1343

```
1333 Инициализирует — : FRHIResource(InResourceType) , TrackedAccess(InAccess)
1336 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
1337   Если (InName)
1339     Записывает в Name значение FName(InName)
1341   Вызывает SetOwnerName(InOwnerName)
```

<a id="sym-1516916"></a>

## FRHIViewableResource::SetTrackedAccessFromContext

Source/Runtime/RHI/Public/RHIResources.h, строка 1345 · function

```
void FRHIViewableResource::SetTrackedAccessFromContext(FRHITrackedAccess InTrackedAccess)
```

Выполняет присваивание TrackedAccess из InTrackedAccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1345–1348

```
1347 Записывает в TrackedAccess значение InTrackedAccess
```

<a id="sym-1516917"></a>

## FRHIViewableResource::TakeOwnership

Source/Runtime/RHI/Public/RHIResources.h, строка 1350 · function

```
void FRHIViewableResource::TakeOwnership(FRHIViewableResource & Other)
```

Выполняет присваивание TrackedAccess из Other.TrackedAccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1350–1353

```
1352 Записывает в TrackedAccess значение Other.TrackedAccess
```

<a id="sym-1516918"></a>

## FRHIViewableResource::ReleaseOwnership

Source/Runtime/RHI/Public/RHIResources.h, строка 1355 · function

```
void FRHIViewableResource::ReleaseOwnership()
```

Выполняет присваивание TrackedAccess из ERHIAccess::Unknown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1355–1358

```
1357 Записывает в TrackedAccess значение ERHIAccess::Unknown
```

<a id="sym-1516919"></a>

## FRHIBufferDesc::FRHIBufferDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1384 · prototype

```
FRHIBufferDesc::FRHIBufferDesc()
```

Явное объявление · строки 1384–1384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516920"></a>

## FRHIBufferDesc::FRHIBufferDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1385 · function

```
FRHIBufferDesc::FRHIBufferDesc(uint32 InSize,uint32 InStride,EBufferUsageFlags InUsage)
```

AST · строки 1385–1390

```
1386 Инициализирует — : Size (InSize) , Stride(InStride) , Usage (InUsage)
1389 Пустое тело функции.
```

<a id="sym-1516921"></a>

## FRHIBufferDesc::FRHIBufferDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1391 · function

```
FRHIBufferDesc::FRHIBufferDesc(uint32 InSize,uint32 InStride,EBufferUsageFlags InUsage,FRHIGPUMask InGPUMask)
```

AST · строки 1391–1397

```
1392 Инициализирует — : Size (InSize) , Stride (InStride) , Usage (InUsage) , GPUMask(InGPUMask)
1396 Пустое тело функции.
```

<a id="sym-1516922"></a>

## FRHIBufferDesc::Null

Source/Runtime/RHI/Public/RHIResources.h, строка 1399 · function

```
FRHIBufferDesc FRHIBufferDesc::Null()
```

Возвращает результат FRHIBufferDesc с аргументами 0, 0, EBufferUsageFlags::NullResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1399–1402

```
1401 Возвращает FRHIBufferDesc(0, 0, EBufferUsageFlags::NullResource)
```

<a id="sym-1516923"></a>

## FRHIBufferDesc::IsNull

Source/Runtime/RHI/Public/RHIResources.h, строка 1404 · function

```
bool FRHIBufferDesc::IsNull() const
```

AST · строки 1404–1414

```
1406 Если (EnumHasAnyFlags(Usage, EBufferUsageFlags::NullResource))
1409   Вызывает check(Size == 0 && Stride == 0 && Usage == EBufferUsageFlags::NullResource)
1410   Возвращает true
1413 Возвращает false
```

<a id="sym-1516924"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 1416 · function

```
uint32 GetTypeHash(const FRHIBufferDesc & Desc)
```

AST · строки 1416–1423

```
1418 Объявляет — uint32 Hash = GetTypeHash(Desc.Size);
1419 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Stride))
1420 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Usage))
1421 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.GPUMask.GetNative()))
1422 Возвращает Hash
```

<a id="sym-1516925"></a>

## FRHIBufferDesc::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 1425 · function

```
bool FRHIBufferDesc::operator ==(const FRHIBufferDesc & Other) const
```

AST · строки 1425–1431

```
1427 Возвращает Size == Other.Size && Stride == Other.Stride && Usage == Other.Usage && GPUMask == Other.GPUMask
```

<a id="sym-1516926"></a>

## FRHIBufferDesc::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 1433 · function

```
bool FRHIBufferDesc::operator !=(const FRHIBufferDesc & Other) const
```

AST · строки 1433–1436

```
1435 Возвращает !(*this == Other)
```

<a id="sym-1516927"></a>

## FRHIBufferDesc::operator =

Source/Runtime/RHI/Public/RHIResources.h, строка 1438 · function

```
FRHIBufferDesc & FRHIBufferDesc::operator =(const FRHIBufferDesc & Other)
```

Границы Ctags · строки 1438–1446

```
1440 Записывает в Size значение Other.Size
1441 Записывает в Stride значение Other.Stride
1442 Записывает в Usage значение Other.Usage
1443 Записывает в GPUMask значение Other.GPUMask
1445 Возвращает *this
```

<a id="sym-1516928"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Public/RHIResources.h, строка 1449 · prototype

```
ERHIAccess RHIGetDefaultResourceState(EBufferUsageFlags InUsage,bool bInHasInitialData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1516929"></a>

## FRHIBufferCreateDesc::Create

Source/Runtime/RHI/Public/RHIResources.h, строка 1468 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::Create(const TCHAR * InDebugName,EBufferUsageFlags InUsage)
```

Возвращает результат FRHIBufferCreateDesc с аргументами InDebugName, InUsage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1468–1471

```
1470 Возвращает FRHIBufferCreateDesc(InDebugName, InUsage)
```

<a id="sym-1516930"></a>

## FRHIBufferCreateDesc::Create

Source/Runtime/RHI/Public/RHIResources.h, строка 1473 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::Create(const TCHAR * InDebugName,uint32 InSize,uint32 InStride,EBufferUsageFlags InUsage)
```

Возвращает результат FRHIBufferCreateDesc с аргументами InDebugName, InSize, InStride, InUsage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1476

```
1475 Возвращает FRHIBufferCreateDesc(InDebugName, InSize, InStride, InUsage)
```

<a id="sym-1516931"></a>

## FRHIBufferCreateDesc::Create

Source/Runtime/RHI/Public/RHIResources.h, строка 1478 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::Create(const TCHAR * InDebugName,const FRHIBufferDesc & InDesc)
```

Возвращает результат FRHIBufferCreateDesc с аргументами InDebugName, InDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1478–1481

```
1480 Возвращает FRHIBufferCreateDesc(InDebugName, InDesc)
```

<a id="sym-1516932"></a>

## FRHIBufferCreateDesc::CreateNull

Source/Runtime/RHI/Public/RHIResources.h, строка 1483 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateNull(const TCHAR * InDebugName)
```

Возвращает результат Create с аргументами InDebugName, 0, 0, EBufferUsageFlags::NullResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1486

```
1485 Возвращает Create(InDebugName, 0, 0, EBufferUsageFlags::NullResource)
```

<a id="sym-1516933"></a>

## FRHIBufferCreateDesc::CreateVertex

Source/Runtime/RHI/Public/RHIResources.h, строка 1488 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateVertex(const TCHAR * InDebugName)
```

Возвращает результат Create с аргументами InDebugName, EBufferUsageFlags::VertexBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1488–1491

```
1490 Возвращает Create(InDebugName, EBufferUsageFlags::VertexBuffer)
```

<a id="sym-1516934"></a>

## FRHIBufferCreateDesc::CreateVertex

Source/Runtime/RHI/Public/RHIResources.h, строка 1493 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateVertex(const TCHAR * InDebugName,uint32 InSize)
```

Возвращает результат Create с аргументами InDebugName, InSize, 0, EBufferUsageFlags::VertexBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1493–1496

```
1495 Возвращает Create(InDebugName, InSize, 0, EBufferUsageFlags::VertexBuffer)
```

<a id="sym-1516935"></a>

## FRHIBufferCreateDesc::CreateVertex

Source/Runtime/RHI/Public/RHIResources.h, строка 1499 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateVertex(const TCHAR * InDebugName,uint32 InCount)
```

AST · строки 1499–1502

```
1501 Возвращает Create(InDebugName, InCount * sizeof(TVertexType), 0, EBufferUsageFlags::VertexBuffer)
```

<a id="sym-1516936"></a>

## FRHIBufferCreateDesc::CreateIndex

Source/Runtime/RHI/Public/RHIResources.h, строка 1504 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateIndex(const TCHAR * InDebugName)
```

Возвращает результат Create с аргументами InDebugName, EBufferUsageFlags::IndexBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1504–1507

```
1506 Возвращает Create(InDebugName, EBufferUsageFlags::IndexBuffer)
```

<a id="sym-1516937"></a>

## FRHIBufferCreateDesc::CreateIndex

Source/Runtime/RHI/Public/RHIResources.h, строка 1509 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateIndex(const TCHAR * InDebugName,uint32 InSize,uint32 InStride)
```

Возвращает результат Create с аргументами InDebugName, InSize, InStride, EBufferUsageFlags::IndexBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1509–1512

```
1511 Возвращает Create(InDebugName, InSize, InStride, EBufferUsageFlags::IndexBuffer)
```

<a id="sym-1516938"></a>

## FRHIBufferCreateDesc::CreateIndex

Source/Runtime/RHI/Public/RHIResources.h, строка 1515 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateIndex(const TCHAR * InDebugName,uint32 InCount)
```

AST · строки 1515–1518

```
1517 Возвращает Create(InDebugName, InCount * sizeof(TIndexType), sizeof(TIndexType), EBufferUsageFlags::IndexBuffer)
```

<a id="sym-1516939"></a>

## FRHIBufferCreateDesc::CreateStructured

Source/Runtime/RHI/Public/RHIResources.h, строка 1520 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateStructured(const TCHAR * InDebugName)
```

Возвращает результат Create с аргументами InDebugName, EBufferUsageFlags::StructuredBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1520–1523

```
1522 Возвращает Create(InDebugName, EBufferUsageFlags::StructuredBuffer)
```

<a id="sym-1516940"></a>

## FRHIBufferCreateDesc::CreateStructured

Source/Runtime/RHI/Public/RHIResources.h, строка 1525 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateStructured(const TCHAR * InDebugName,uint32 InSize,uint32 InStride)
```

Возвращает результат Create с аргументами InDebugName, InSize, InStride, EBufferUsageFlags::StructuredBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1525–1528

```
1527 Возвращает Create(InDebugName, InSize, InStride, EBufferUsageFlags::StructuredBuffer)
```

<a id="sym-1516941"></a>

## FRHIBufferCreateDesc::CreateStructured

Source/Runtime/RHI/Public/RHIResources.h, строка 1531 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateStructured(const TCHAR * InDebugName,uint32 InCount)
```

AST · строки 1531–1534

```
1533 Возвращает Create(InDebugName, InCount * sizeof(TStructureType), sizeof(TStructureType), EBufferUsageFlags::StructuredBuffer)
```

<a id="sym-1516942"></a>

## FRHIBufferCreateDesc::CreateByteAddress

Source/Runtime/RHI/Public/RHIResources.h, строка 1536 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateByteAddress(const TCHAR * InDebugName)
```

Возвращает результат Create с аргументами InDebugName, EBufferUsageFlags::ByteAddressBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1536–1539

```
1538 Возвращает Create(InDebugName, EBufferUsageFlags::ByteAddressBuffer)
```

<a id="sym-1516943"></a>

## FRHIBufferCreateDesc::CreateByteAddress

Source/Runtime/RHI/Public/RHIResources.h, строка 1541 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateByteAddress(const TCHAR * InDebugName,uint32 InSize,uint32 InStride)
```

Возвращает результат Create с аргументами InDebugName, InSize, InStride, EBufferUsageFlags::ByteAddressBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1541–1544

```
1543 Возвращает Create(InDebugName, InSize, InStride, EBufferUsageFlags::ByteAddressBuffer)
```

<a id="sym-1516944"></a>

## FRHIBufferCreateDesc::CreateUniform

Source/Runtime/RHI/Public/RHIResources.h, строка 1546 · function

```
FRHIBufferCreateDesc FRHIBufferCreateDesc::CreateUniform(const TCHAR * InDebugName)
```

Возвращает результат Create с аргументами InDebugName, EBufferUsageFlags::UniformBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1546–1549

```
1548 Возвращает Create(InDebugName, EBufferUsageFlags::UniformBuffer)
```

<a id="sym-1516945"></a>

## FRHIBufferCreateDesc::FRHIBufferCreateDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1551 · prototype

```
FRHIBufferCreateDesc::FRHIBufferCreateDesc()
```

Явное объявление · строки 1551–1551

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516946"></a>

## FRHIBufferCreateDesc::FRHIBufferCreateDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1553 · function

```
FRHIBufferCreateDesc::FRHIBufferCreateDesc(const TCHAR * InDebugName,EBufferUsageFlags InUsage)
```

AST · строки 1553–1557

```
1554 Инициализирует — : DebugName(InDebugName)
1556 Записывает в Usage значение InUsage
```

<a id="sym-1516947"></a>

## FRHIBufferCreateDesc::FRHIBufferCreateDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1559 · function

```
FRHIBufferCreateDesc::FRHIBufferCreateDesc(const TCHAR * InDebugName,uint32 InSize,uint32 InStride,EBufferUsageFlags InUsage)
```

AST · строки 1559–1563

```
1560 Инициализирует — : FRHIBufferDesc(InSize, InStride, InUsage) , DebugName(InDebugName)
1562 Пустое тело функции.
```

<a id="sym-1516948"></a>

## FRHIBufferCreateDesc::FRHIBufferCreateDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1565 · function

```
FRHIBufferCreateDesc::FRHIBufferCreateDesc(const TCHAR * InDebugName,const FRHIBufferDesc & InOtherDesc)
```

AST · строки 1565–1569

```
1566 Инициализирует — : FRHIBufferDesc(InOtherDesc) , DebugName(InDebugName)
1568 Пустое тело функции.
```

<a id="sym-1516949"></a>

## FRHIBufferCreateDesc::SetSize

Source/Runtime/RHI/Public/RHIResources.h, строка 1571 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetSize(uint32 InSize)
```

Границы Ctags · строки 1571–1571

```
1571 Записывает в Size значение InSize
1571 Возвращает *this
```

<a id="sym-1516950"></a>

## FRHIBufferCreateDesc::SetStride

Source/Runtime/RHI/Public/RHIResources.h, строка 1572 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetStride(uint32 InStride)
```

Границы Ctags · строки 1572–1572

```
1572 Записывает в Stride значение InStride
1572 Возвращает *this
```

<a id="sym-1516951"></a>

## FRHIBufferCreateDesc::SetUsage

Source/Runtime/RHI/Public/RHIResources.h, строка 1573 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetUsage(EBufferUsageFlags InUsage)
```

Границы Ctags · строки 1573–1573

```
1573 Записывает в Usage значение InUsage
1573 Возвращает *this
```

<a id="sym-1516952"></a>

## FRHIBufferCreateDesc::AddUsage

Source/Runtime/RHI/Public/RHIResources.h, строка 1574 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::AddUsage(EBufferUsageFlags InUsage)
```

Границы Ctags · строки 1574–1574

```
1574 Обновляет Usage операцией |= с InUsage
1574 Возвращает *this
```

<a id="sym-1516953"></a>

## FRHIBufferCreateDesc::SetGPUMask

Source/Runtime/RHI/Public/RHIResources.h, строка 1575 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetGPUMask(FRHIGPUMask InGPUMask)
```

Границы Ctags · строки 1575–1575

```
1575 Записывает в GPUMask значение InGPUMask
1575 Возвращает *this
```

<a id="sym-1516954"></a>

## FRHIBufferCreateDesc::SetDebugName

Source/Runtime/RHI/Public/RHIResources.h, строка 1577 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetDebugName(const TCHAR * InDebugName)
```

Границы Ctags · строки 1577–1577

```
1577 Записывает в DebugName значение InDebugName
1577 Возвращает *this
```

<a id="sym-1516955"></a>

## FRHIBufferCreateDesc::SetInitialState

Source/Runtime/RHI/Public/RHIResources.h, строка 1578 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetInitialState(ERHIAccess InInitialState)
```

Границы Ctags · строки 1578–1578

```
1578 Записывает в InitialState значение InInitialState
1578 Возвращает *this
```

<a id="sym-1516956"></a>

## FRHIBufferCreateDesc::DetermineInitialState

Source/Runtime/RHI/Public/RHIResources.h, строка 1579 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::DetermineInitialState()
```

Границы Ctags · строки 1579–1579

```
1579 Если (InitialState == ERHIAccess::Unknown)
1579   Записывает в InitialState значение RHIGetDefaultResourceState(Usage, false)
1579 Возвращает *this
```

<a id="sym-1516957"></a>

## FRHIBufferCreateDesc::SetInitAction

Source/Runtime/RHI/Public/RHIResources.h, строка 1580 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetInitAction(ERHIBufferInitAction InInitAction)
```

Границы Ctags · строки 1580–1580

```
1580 Записывает в InitAction значение InInitAction
1580 Возвращает *this
```

<a id="sym-1516958"></a>

## FRHIBufferCreateDesc::SetClassName

Source/Runtime/RHI/Public/RHIResources.h, строка 1581 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetClassName(FName InClassName)
```

Границы Ctags · строки 1581–1581

```
1581 Записывает в ClassName значение InClassName
1581 Возвращает *this
```

<a id="sym-1516959"></a>

## FRHIBufferCreateDesc::SetOwnerName

Source/Runtime/RHI/Public/RHIResources.h, строка 1582 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetOwnerName(FName InOwnerName)
```

Границы Ctags · строки 1582–1582

```
1582 Записывает в OwnerName значение InOwnerName
1582 Возвращает *this
```

<a id="sym-1516960"></a>

## FRHIBufferCreateDesc::SetInitActionNone

Source/Runtime/RHI/Public/RHIResources.h, строка 1584 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetInitActionNone()
```

Возвращает результат SetInitAction с аргументами ERHIBufferInitAction::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1584–1587

```
1586 Возвращает SetInitAction(ERHIBufferInitAction::Default)
```

<a id="sym-1516961"></a>

## FRHIBufferCreateDesc::SetInitActionZeroData

Source/Runtime/RHI/Public/RHIResources.h, строка 1588 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetInitActionZeroData()
```

Возвращает результат SetInitAction с аргументами ERHIBufferInitAction::Zeroed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1588–1591

```
1590 Возвращает SetInitAction(ERHIBufferInitAction::Zeroed)
```

<a id="sym-1516962"></a>

## FRHIBufferCreateDesc::SetInitActionInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 1592 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetInitActionInitializer()
```

Возвращает результат SetInitAction с аргументами ERHIBufferInitAction::Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1592–1595

```
1594 Возвращает SetInitAction(ERHIBufferInitAction::Initializer)
```

<a id="sym-1516963"></a>

## FRHIBufferCreateDesc::SetInitActionResourceArray

Source/Runtime/RHI/Public/RHIResources.h, строка 1596 · function

```
FRHIBufferCreateDesc & FRHIBufferCreateDesc::SetInitActionResourceArray(FResourceArrayUploadInterface * InInitialData)
```

Границы Ctags · строки 1596–1600

```
1598 Записывает в InitialData значение InInitialData
1599 Возвращает SetInitAction(ERHIBufferInitAction::ResourceArray)
```

<a id="sym-1516964"></a>

## FRHIBufferCreateDesc::GetTraceClassName

Source/Runtime/RHI/Public/RHIResources.h, строка 1602 · function

```
FName FRHIBufferCreateDesc::GetTraceClassName() const
```

AST · строки 1602–1606

```
1604 Объявляет — const static FLazyName FRHIBufferName(TEXT("FRHIBuffer"));
1605 Возвращает (ClassName == NAME_None) ? FRHIBufferName : ClassName
```

<a id="sym-1516965"></a>

## FRHIBuffer::FRHIBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 1633 · prototype

```
FRHIBuffer::FRHIBuffer()
```

Явное объявление · строки 1633–1633

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1516966"></a>

## FRHIBuffer::FRHIBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 1636 · prototype

```
FRHIBuffer::FRHIBuffer(const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514159)

Комментарий исходника

```
Initialization constructor. Should only be called by platform RHI implementations.
```

<a id="sym-1516967"></a>

## FRHIBuffer::GetDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1639 · function

```
const FRHIBufferDesc & FRHIBuffer::GetDesc() const
```

Границы Ctags · строки 1639–1642

```
1641 Возвращает Desc
```

<a id="sym-1516968"></a>

## FRHIBuffer::GetSize

Source/Runtime/RHI/Public/RHIResources.h, строка 1645 · function

```
uint32 FRHIBuffer::GetSize() const
```

AST · строки 1645–1648

```
1647 Возвращает Desc.Size
```

<a id="sym-1516969"></a>

## FRHIBuffer::GetStride

Source/Runtime/RHI/Public/RHIResources.h, строка 1651 · function

```
uint32 FRHIBuffer::GetStride() const
```

AST · строки 1651–1654

```
1653 Возвращает Desc.Stride
```

<a id="sym-1516970"></a>

## FRHIBuffer::GetUsage

Source/Runtime/RHI/Public/RHIResources.h, строка 1657 · function

```
EBufferUsageFlags FRHIBuffer::GetUsage() const
```

AST · строки 1657–1660

```
1659 Возвращает Desc.Usage
```

<a id="sym-1516971"></a>

## FRHIBuffer::SetName

Source/Runtime/RHI/Public/RHIResources.h, строка 1662 · function

```
void FRHIBuffer::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1662–1665

```
1664 Записывает в Name значение InName
```

<a id="sym-1516972"></a>

## FRHIBuffer::GetValidationTrackerResource

Source/Runtime/RHI/Public/RHIResources.h, строка 1668 · function

```
RHIValidation::FResource * FRHIBuffer::GetValidationTrackerResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1668–1671

```
1670 Возвращает this
```

<a id="sym-1516973"></a>

## FRHIBuffer::TakeOwnership

Source/Runtime/RHI/Public/RHIResources.h, строка 1675 · function

```
void FRHIBuffer::TakeOwnership(FRHIBuffer & Other)
```

AST · строки 1675–1679

```
1677 Вызывает FRHIViewableResource::TakeOwnership(Other)
1678 Записывает в Desc значение Other.Desc
```

<a id="sym-1516974"></a>

## FRHIBuffer::ReleaseOwnership

Source/Runtime/RHI/Public/RHIResources.h, строка 1681 · function

```
void FRHIBuffer::ReleaseOwnership()
```

AST · строки 1681–1685

```
1683 Вызывает FRHIViewableResource::ReleaseOwnership()
1684 Записывает в Desc значение FRHIBufferDesc::Null()
```

<a id="sym-1516975"></a>

## FRHIStreamSourceSlot::Create

Source/Runtime/RHI/Public/RHIResources.h, строка 1697 · function

```
TRefCountPtr<FRHIStreamSourceSlot> FRHIStreamSourceSlot::Create(FRHIBuffer * InBuffer)
```

AST · строки 1697–1700

```
1699 Возвращает new FRHIStreamSourceSlot(InBuffer)
```

<a id="sym-1516976"></a>

## FRHIStreamSourceSlot::FRHIStreamSourceSlot

Source/Runtime/RHI/Public/RHIResources.h, строка 1703 · function

```
FRHIStreamSourceSlot::FRHIStreamSourceSlot(FRHIBuffer * InBuffer)
```

AST · строки 1703–1706

```
1704 Инициализирует — : FRHIResource(RRT_StreamSourceSlot) , Buffer(InBuffer)
1706 Пустое тело функции.
```

<a id="sym-1516977"></a>

## FRHITextureDesc::FRHITextureDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1718 · prototype

```
FRHITextureDesc::FRHITextureDesc()
```

Явное объявление · строки 1718–1718

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1516978"></a>

## FRHITextureDesc::FRHITextureDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1720 · function

```
FRHITextureDesc::FRHITextureDesc(const FRHITextureDesc & Other)
```

AST · строки 1720–1723

```
1722 Записывает в *this значение Other
```

<a id="sym-1516979"></a>

## FRHITextureDesc::FRHITextureDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1725 · function

```
FRHITextureDesc::FRHITextureDesc(ETextureDimension InDimension)
```

AST · строки 1725–1727

```
1726 Инициализирует — : Dimension(InDimension)
1727 Пустое тело функции.
```

<a id="sym-1516980"></a>

## FRHITextureDesc::FRHITextureDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 1729 · function

```
FRHITextureDesc::FRHITextureDesc(ETextureDimension InDimension,ETextureCreateFlags InFlags,EPixelFormat InFormat,FClearValueBinding InClearValue,FIntPoint InExtent,uint16 InDepth,uint16 InArraySize,uint8 InNumMips,uint8 InNumSamples,uint32 InExtData)
```

AST · строки 1729–1751

```
1741 Инициализирует — : Flags (InFlags ) , ClearValue(InClearValue) , ExtData (InExtData ) , Extent (InExtent ) , Depth (InDepth ) , ArraySize (InArraySize ) , NumMips (InNumMips ) , NumSamples(InNumSamples) , Dimension (InDimension ) , Format (InFormat )
1751 Пустое тело функции.
```

<a id="sym-1516981"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 1753 · function

```
uint32 GetTypeHash(const FRHITextureDesc & Desc)
```

AST · строки 1753–1773

```
1755 Объявляет — uint32 Hash = GetTypeHash(Desc.Dimension);
1756 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Flags ))
1757 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Format ))
1758 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.UAVFormat ))
1759 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Extent ))
1760 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Depth ))
1761 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.ArraySize ))
1762 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.NumMips ))
1763 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.NumSamples))
1764 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.FastVRAMPercentage))
1765 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.ClearValue))
1766 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.ExtData ))
1767 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.GPUMask.GetNative()))
1768 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.AliasableFormats))
1771 Записывает в Hash значение HashCombine(Hash, GetTypeHash(GPixelFormats[Desc.Format].BlockBytes))
1772 Возвращает Hash
```

<a id="sym-1516982"></a>

## FRHITextureDesc::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 1775 · function

```
bool FRHITextureDesc::operator ==(const FRHITextureDesc & Other) const
```

AST · строки 1775–1791

```
1777 Возвращает Dimension == Other.Dimension && Flags == Other.Flags && Format == Other.Format && UAVFormat == Other.UAVFormat && Extent == Other.Extent && Depth == Other.Depth && ArraySize == Other.ArraySize && NumMips == Other.NumMips && NumSamples == Other.NumSamples && FastVRAMPercentage == Other.FastVRAMPercentage && ClearValue == Other.ClearValue && ExtData == Other.ExtData && GPUMask == Other.GPUMask && AliasableFormats == Other.AliasableFormats
```

<a id="sym-1516983"></a>

## FRHITextureDesc::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 1793 · function

```
bool FRHITextureDesc::operator !=(const FRHITextureDesc & Other) const
```

AST · строки 1793–1796

```
1795 Возвращает !(*this == Other)
```

<a id="sym-1516984"></a>

## FRHITextureDesc::operator =

Source/Runtime/RHI/Public/RHIResources.h, строка 1798 · function

```
FRHITextureDesc & FRHITextureDesc::operator =(const FRHITextureDesc & Other)
```

Границы Ctags · строки 1798–1816

```
1800 Записывает в Dimension значение Other.Dimension
1801 Записывает в Flags значение Other.Flags
1802 Записывает в Format значение Other.Format
1803 Записывает в UAVFormat значение Other.UAVFormat
1804 Записывает в Extent значение Other.Extent
1805 Записывает в Depth значение Other.Depth
1806 Записывает в ArraySize значение Other.ArraySize
1807 Записывает в NumMips значение Other.NumMips
1808 Записывает в NumSamples значение Other.NumSamples
1809 Записывает в ClearValue значение Other.ClearValue
1810 Записывает в ExtData значение Other.ExtData
1811 Записывает в FastVRAMPercentage значение Other.FastVRAMPercentage
1812 Записывает в GPUMask значение Other.GPUMask
1813 Записывает в AliasableFormats значение Other.AliasableFormats
1815 Возвращает *this
```

<a id="sym-1516985"></a>

## FRHITextureDesc::IsTexture2D

Source/Runtime/RHI/Public/RHIResources.h, строка 1818 · function

```
bool FRHITextureDesc::IsTexture2D() const
```

AST · строки 1818–1821

```
1820 Возвращает Dimension == ETextureDimension::Texture2D || Dimension == ETextureDimension::Texture2DArray
```

<a id="sym-1516986"></a>

## FRHITextureDesc::IsTexture3D

Source/Runtime/RHI/Public/RHIResources.h, строка 1823 · function

```
bool FRHITextureDesc::IsTexture3D() const
```

Результат определяет оператор == для левого операнда Dimension и правого операнда ETextureDimension::Texture3D.

AST · строки 1823–1826

```
1825 Возвращает Dimension == ETextureDimension::Texture3D
```

<a id="sym-1516987"></a>

## FRHITextureDesc::IsTextureCube

Source/Runtime/RHI/Public/RHIResources.h, строка 1828 · function

```
bool FRHITextureDesc::IsTextureCube() const
```

AST · строки 1828–1831

```
1830 Возвращает Dimension == ETextureDimension::TextureCube || Dimension == ETextureDimension::TextureCubeArray
```

<a id="sym-1516988"></a>

## FRHITextureDesc::IsTextureArray

Source/Runtime/RHI/Public/RHIResources.h, строка 1833 · function

```
bool FRHITextureDesc::IsTextureArray() const
```

AST · строки 1833–1836

```
1835 Возвращает Dimension == ETextureDimension::Texture2DArray || Dimension == ETextureDimension::TextureCubeArray
```

<a id="sym-1516989"></a>

## FRHITextureDesc::IsMipChain

Source/Runtime/RHI/Public/RHIResources.h, строка 1838 · function

```
bool FRHITextureDesc::IsMipChain() const
```

Результат определяет оператор > для левого операнда NumMips и правого операнда 1.

AST · строки 1838–1841

```
1840 Возвращает NumMips > 1
```

<a id="sym-1516990"></a>

## FRHITextureDesc::IsMultisample

Source/Runtime/RHI/Public/RHIResources.h, строка 1843 · function

```
bool FRHITextureDesc::IsMultisample() const
```

Результат определяет оператор > для левого операнда NumSamples и правого операнда 1.

AST · строки 1843–1846

```
1845 Возвращает NumSamples > 1
```

<a id="sym-1516991"></a>

## FRHITextureDesc::GetSize

Source/Runtime/RHI/Public/RHIResources.h, строка 1848 · function

```
FIntVector FRHITextureDesc::GetSize() const
```

Возвращает результат FIntVector с аргументами Extent.X, Extent.Y, Depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1848–1851

```
1850 Возвращает FIntVector(Extent.X, Extent.Y, Depth)
```

<a id="sym-1516992"></a>

## FRHITextureDesc::Reset

Source/Runtime/RHI/Public/RHIResources.h, строка 1853 · function

```
void FRHITextureDesc::Reset()
```

AST · строки 1853–1863

```
1856 Записывает в NumSamples значение 1
1859 Обновляет Flags операцией |= с TexCreate_RenderTargetable
1860 Обновляет Flags операцией &= с ~(TexCreate_UAV | TexCreate_ResolveTargetable | TexCreate_DepthStencilResolveTarget | TexCreate_Memoryless)
1862 Вызывает AliasableFormats.Empty()
```

<a id="sym-1516993"></a>

## FRHITextureDesc::IsValid

Source/Runtime/RHI/Public/RHIResources.h, строка 1866 · function

```
bool FRHITextureDesc::IsValid() const
```

AST · строки 1866–1869

```
1868 Возвращает FRHITextureDesc::Validate(*this, /* Name = */ TEXT(""), /* bFatal = */ false)
```

<a id="sym-1516994"></a>

## FRHITextureDesc::CheckValidity

Source/Runtime/RHI/Public/RHIResources.h, строка 1914 · function

```
bool FRHITextureDesc::CheckValidity(const FRHITextureDesc & Desc,const TCHAR * Name)
```

Возвращает результат FRHITextureDesc::Validate с аргументами Desc, Name, /* bFatal = */ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1914–1917

```
1916 Возвращает FRHITextureDesc::Validate(Desc, Name, /* bFatal = */ true)
```

<a id="sym-1516995"></a>

## FRHITextureDesc::CalcMemorySizeEstimate

Source/Runtime/RHI/Public/RHIResources.h, строка 1929 · prototype

```
uint64 FRHITextureDesc::CalcMemorySizeEstimate(uint32 FirstMipIndex,uint32 LastMipIndex) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513977)

Комментарий исходника

```
Returns an estimated total memory size the described texture will occupy in GPU memory.
This is an estimate because it only considers the dimensions / format etc of the texture, 
not any specifics about platform texture layout.

To get a true measure of a texture resource for the current running platform RHI, use RHICalcTexturePlatformSize().

@param FirstMipIndex - the index of the most detailed mip to consider in the memory size calculation. Must be < NumMips and <= LastMipIndex.
@param LastMipIndex  - the index of the least detailed mip to consider in the memory size calculation. Must be < NumMips and >= FirstMipIndex.
```

<a id="sym-1516996"></a>

## FRHITextureDesc::CalcMemorySizeEstimate

Source/Runtime/RHI/Public/RHIResources.h, строка 1931 · function

```
uint64 FRHITextureDesc::CalcMemorySizeEstimate(uint32 FirstMipIndex=0) const
```

Возвращает результат CalcMemorySizeEstimate с аргументами FirstMipIndex, NumMips - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1931–1934

```
1933 Возвращает CalcMemorySizeEstimate(FirstMipIndex, NumMips - 1)
```

<a id="sym-1516997"></a>

## FRHITextureDesc::GetSubresourceCount

Source/Runtime/RHI/Public/RHIResources.h, строка 1936 · function

```
uint16 FRHITextureDesc::GetSubresourceCount() const
```

AST · строки 1936–1942

```
1938 Объявляет — uint16 NumFaces = ((Dimension == ETextureDimension::TextureCube) || (Dimension == ETextureDimension::TextureCubeArray)) ? 6 : 1;
1939 Объявляет — uint16 NumPlanes = (IsStencilFormat(Format) || Format == PF_D24) ? 2 : 1;
1941 Возвращает (ArraySize * (NumMips * NumFaces) * NumPlanes)
```

<a id="sym-1516998"></a>

## FRHITextureDesc::Validate

Source/Runtime/RHI/Public/RHIResources.h, строка 1945 · prototype

```
bool FRHITextureDesc::Validate(const FRHITextureDesc & Desc,const TCHAR * Name,bool bFatal)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1707](symbols-1514.md#sym-1513977) · [строка 1868](symbols-1517.md#sym-1516993) · [строка 1916](symbols-1517.md#sym-1516994)

<a id="sym-1516999"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Public/RHIResources.h, строка 1951 · prototype

```
ERHIAccess RHIGetDefaultResourceState(ETextureCreateFlags InUsage,bool bInHasInitialData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1517000"></a>

## FRHITextureCreateDesc::Create

Source/Runtime/RHI/Public/RHIResources.h, строка 1967 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create(const TCHAR * InDebugName,ETextureDimension InDimension)
```

Возвращает результат FRHITextureCreateDesc с аргументами InDebugName, InDimension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1967–1970

```
1969 Возвращает FRHITextureCreateDesc(InDebugName, InDimension)
```


# Записи 1532001–1533000

[По модулям](README.md) · [Предыдущий том](symbols-1532.md) · [Следующий том](symbols-1534.md)

<a id="sym-1532001"></a>

## FInstanceCullingDeferredContext::ProcessBatched

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 989 · function

```
void FInstanceCullingDeferredContext::ProcessBatched(TArray<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FParameters * > PassParameters)
```

AST · строки 989–1023

```
991 Если (bProcessed)
993   Завершает вызов без значения
996 Вызывает MergeBatches()
998 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
1000   Если (MeshDrawCommandStatsIndirectArgsReadbackBuffer)
1002     Цикл — for (int32 BatchIndex = 0; BatchIndex < Batches.Num(); ++BatchIndex)
1004       Объявляет — const FBatchItem& BatchItem = Batches[BatchIndex];
1005       Если (BatchItem.Context->MeshDrawCommandPassStats)
1007         Вызывает BatchItem.Context->MeshDrawCommandPassStats->SetInstanceCullingGPUBufferReadback(MeshDrawCommandStatsIndirectArgsReadbackBuffer, BatchInfos[BatchIndex].IndirectArgsOffset)
1013 Записывает в bProcessed значение true
1016 Цикл — for (uint32 BinIndex = 0U; BinIndex < uint32(LoadBalancers.Num()); ++BinIndex)
1018   Записывает в PassParameters[BinIndex]->NumViewIds значение ViewIds.Num()
1019   Записывает в PassParameters[BinIndex]->LoadBalancerParameters.NumBatches значение LoadBalancers[BinIndex].GetBatches().Num()
1020   Записывает в PassParameters[BinIndex]->LoadBalancerParameters.NumItems значение LoadBalancers[BinIndex].GetItems().Num()
1021   Записывает в PassParameters[BinIndex]->LoadBalancerParameters.NumGroupsPerBatch значение 1
```

<a id="sym-1532002"></a>

## GetArrayDataSize

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1026 · function

```
int32 GetArrayDataSize(const TArrayView<const DataType> & Array)
```

AST · строки 1026–1029

```
1028 Возвращает Array.GetTypeSize() * Array.Num()
```

<a id="sym-1532003"></a>

## GetArrayDataSize

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1032 · function

```
int32 GetArrayDataSize(const TArray<DataType,AllocatorType> & Array)
```

AST · строки 1032–1035

```
1034 Возвращает Array.GetTypeSize() * Array.Num()
```

<a id="sym-1532004"></a>

## FInstanceCullingContext::CreateDeferredContext

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1037 · function

```
FInstanceCullingDeferredContext * FInstanceCullingContext::CreateDeferredContext(FRDGBuilder & GraphBuilder,const FGPUScene & GPUScene,FInstanceCullingManager & InstanceCullingManager)
```

AST · строки 1037–1353

```
1045 Объявляет — uint32 NumBins = FMath::Max(2, InstanceCullingManager.ViewPrevHZBs.Num() + 1);
1047 Операция — #define INST_CULL_CALLBACK_BIN_INDEX(CustomCode) \ [PassParameters, DeferredContext, BinIndex]() \ { \ DeferredContext->ProcessBatched(PassParameters); \ return CustomCode; \ }
1054 Операция — #define INST_CULL_CALLBACK(CustomCode) \ [PassParameters, DeferredContext]() \ { \ DeferredContext->ProcessBatched(PassParameters); \ return CustomCode; \ }
1061 Операция — #define INST_CULL_CREATE_STRUCT_BUFF_ARGS(ArrayName) \ GraphBuilder, \ TEXT("InstanceCulling.") TEXT(#ArrayName), \ DeferredContext->ArrayName.GetTypeSize(), \ INST_CULL_CALLBACK(DeferredContext->ArrayName.Num()), \ INST_CULL_CALLBACK(DeferredContext->ArrayName.GetData()), \ INST_CULL_CALLBACK(DeferredContext->ArrayName.Num() * DeferredContext->ArrayName.GetTypeSize())
1069 Операция — #define INST_CULL_CREATE_STRUCT_BUFF_ARGS_BIN_INDEX(ArrayName) \ GraphBuilder, \ TEXT("InstanceCulling.") TEXT(#ArrayName), \ sizeof(DeferredContext->ArrayName[BinIndex][0]), \ INST_CULL_CALLBACK_BIN_INDEX(DeferredContext->ArrayName[BinIndex].Num()), \ INST_CULL_CALLBACK_BIN_INDEX(DeferredContext->ArrayName[BinIndex].GetData()), \ INST_CULL_CALLBACK_BIN_INDEX(DeferredContext->ArrayName[BinIndex].Num() * sizeof(DeferredContext->ArrayName[BinIndex][0]))
1077 Объявляет — const EShaderPlatform ShaderPlatform = GPUScene.GetShaderPlatform();
1079 Объявляет — FInstanceCullingDeferredContext* DeferredContext = GraphBuilder.AllocObject<FInstanceCullingDeferredContext>(ShaderPlatform, &InstanceCullingManager, NumBins);
1081 Объявляет — const bool bCullInstances = CVarCullInstances.GetValueOnRenderThread() != 0;
1082 Объявляет — const bool bAllowWPODisable = true;
1084 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, BuildRenderingCommandsDeferred, "BuildRenderingCommandsDeferred(Culling=%s)", bCullInstances ? TEXT("On") : TEXT("Off"))
1086 Объявляет — TArray<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FParameters*> PassParameters;
1087 Вызывает PassParameters.SetNum(NumBins)
1088 Цикл — for (uint32 BinIndex = 0U; BinIndex < NumBins; ++BinIndex)
1090   Записывает в PassParameters[BinIndex] значение GraphBuilder.AllocParameters<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FParameters>()
1094 Объявляет — const bool bEnableInstanceCompaction = IsInstanceOrderPreservationAllowed(ShaderPlatform);
1095 Объявляет — FRDGBufferSRVRef DrawCommandCompactionDataSRV = nullptr;
1096 Объявляет — FRDGBufferRef CompactInstanceIdsBuffer = nullptr;
1097 Объявляет — FRDGBufferUAVRef CompactInstanceIdsUAV = nullptr;
1098 Объявляет — FRDGBufferRef CompactionBlockCountsBuffer = nullptr;
1099 Объявляет — FRDGBufferUAVRef CompactionBlockCountsUAV = nullptr;
1101 Если (bEnableInstanceCompaction)
1103   Записывает в DrawCommandCompactionDataSRV значение GraphBuilder.CreateSRV(CreateStructuredBuffer(INST_CULL_CREATE_STRUCT_BUFF_ARGS(DrawCommandCompactionData)))
1104   Записывает в CompactInstanceIdsBuffer значение CreateStructuredBuffer( GraphBuilder, TEXT("InstanceCulling.Compaction.TempInstanceIdsBuffer"), sizeof(uint32), INST_CULL_CALLBACK(FMath::Max(DeferredContext->TotalCompactionInstances, 1)), INST_CULL_CALLBACK(nullptr), INST_CULL_CALLBACK(0))
1111   Записывает в CompactInstanceIdsUAV значение GraphBuilder.CreateUAV(CompactInstanceIdsBuffer)
1112   Записывает в CompactionBlockCountsBuffer значение CreateStructuredBuffer( GraphBuilder, TEXT("InstanceCulling.Compaction.BlockInstanceCounts"), sizeof(uint32), INST_CULL_CALLBACK(FMath::Max(DeferredContext->TotalCompactionBlocks, 1)), INST_CULL_CALLBACK(nullptr), INST_CULL_CALLBACK(0))
1119   Записывает в CompactionBlockCountsUAV значение GraphBuilder.CreateUAV(CompactionBlockCountsBuffer)
1123   Вызывает AddClearUAVPass(GraphBuilder, CompactionBlockCountsUAV, 0)
1126 Объявляет — FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FParameters PassParametersTmp = {};
1128 Объявляет — FRDGBufferRef DrawCommandDescsRDG = CreateStructuredBuffer(INST_CULL_CREATE_STRUCT_BUFF_ARGS(DrawCommandDescs));
1129 Объявляет — FRDGBufferRef InstanceCullingPayloadsRDG = CreateStructuredBuffer(INST_CULL_CREATE_STRUCT_BUFF_ARGS(PayloadData));
1130 Объявляет — FRDGBufferRef ViewIdsRDG = CreateStructuredBuffer(INST_CULL_CREATE_STRUCT_BUFF_ARGS(ViewIds));
1131 Объявляет — FRDGBufferRef BatchInfosRDG = CreateStructuredBuffer(INST_CULL_CREATE_STRUCT_BUFF_ARGS(BatchInfos));
1133 Записывает в DeferredContext->DrawIndirectArgsBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc(), TEXT("InstanceCulling.DrawIndirectArgsBuffer"), INST_CULL_CALLBACK(IndirectArgsNumWords * DeferredContext->IndirectArgs.Num()))
1134 Вызывает GraphBuilder.QueueBufferUpload(DeferredContext->DrawIndirectArgsBuffer, INST_CULL_CALLBACK(DeferredContext->IndirectArgs.GetData()), INST_CULL_CALLBACK(GetArrayDataSize(DeferredContext->IndirectArgs)))
1136 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(ShaderPlatform);
1139 Вызывает AddClearIndirectArgInstanceCountPass(GraphBuilder, ShaderMap, DeferredContext->DrawIndirectArgsBuffer, INST_CULL_CALLBACK(DeferredContext->IndirectArgs.Num()))
1142 Объявляет — FRDGBufferRef InstanceIdOffsetBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), 1), TEXT("InstanceCulling.InstanceIdOffsetBuffer"), INST_CULL_CALLBACK(DeferredContext->InstanceIdOffsets.Num()));
1143 Вызывает GraphBuilder.QueueBufferUpload(InstanceIdOffsetBuffer, INST_CULL_CALLBACK(DeferredContext->InstanceIdOffsets.GetData()), INST_CULL_CALLBACK(DeferredContext->InstanceIdOffsets.GetTypeSize() * DeferredContext->InstanceIdOffsets.Num()))
1145 Объявляет — FRDGBufferRef InstanceIdsBuffer = GraphBuilder.CreateBuffer( CreateInstanceIdBufferDesc(ShaderPlatform, 1), TEXT("InstanceCulling.InstanceIdsBuffer"), INST_CULL_CALLBACK(GetInstanceIdBufferSize(DeferredContext->ShaderPlatform, DeferredContext->InstanceIdBufferElements)) );
1150 Объявляет — FRDGBufferUAVRef InstanceIdsBufferUAV = GraphBuilder.CreateUAV(InstanceIdsBuffer, ERDGUnorderedAccessViewFlags::SkipBarrier);
1151 Записывает в DeferredContext->InstanceDataBuffer значение InstanceIdOffsetBuffer
1158 Записывает в PassParametersTmp.Scene значение InstanceCullingManager.SceneUniforms.GetBuffer(GraphBuilder)
1159 Записывает в PassParametersTmp.GPUSceneParameters значение GPUScene.GetShaderParameters(GraphBuilder)
1161 Записывает в PassParametersTmp.DrawCommandDescs значение GraphBuilder.CreateSRV(DrawCommandDescsRDG)
1162 Записывает в PassParametersTmp.InstanceCullingPayloads значение GraphBuilder.CreateSRV(InstanceCullingPayloadsRDG)
1163 Записывает в PassParametersTmp.BatchInfos значение GraphBuilder.CreateSRV(BatchInfosRDG)
1164 Записывает в PassParametersTmp.ViewIds значение GraphBuilder.CreateSRV(ViewIdsRDG)
1166 Записывает в PassParametersTmp.InstanceIdsBufferOut значение InstanceIdsBufferUAV
1167 Записывает в PassParametersTmp.InstanceIdsBufferOutMobile значение InstanceIdsBufferUAV
1169 Записывает в PassParametersTmp.DrawIndirectArgsBufferOut значение GraphBuilder.CreateUAV(DeferredContext->DrawIndirectArgsBuffer, PF_R32_UINT, ERDGUnorderedAccessViewFlags::SkipBarrier)
1170 Записывает в PassParametersTmp.InstanceIdOffsetBuffer значение GraphBuilder.CreateSRV(InstanceIdOffsetBuffer, PF_R32_UINT)
1171 Если (bCullInstances || bAllowWPODisable)
1173   Записывает в PassParametersTmp.ViewDataCullingParameters значение InstanceCullingManager.ViewDataManager.GetCullingParameters(GraphBuilder)
1175 Записывает в PassParametersTmp.DynamicBoundsParameters значение GetDynamicMeshBoundsShaderParameters(GraphBuilder)
1178 Записывает в PassParametersTmp.DrawCommandCompactionData значение DrawCommandCompactionDataSRV
1179 Записывает в PassParametersTmp.CompactInstanceIdsBufferOut значение CompactInstanceIdsUAV
1180 Записывает в PassParametersTmp.CompactionBlockCounts значение CompactionBlockCountsUAV
1182 Если (InstanceCullingManager.InstanceOcclusionQueryBuffer)
1184   Записывает в PassParametersTmp.InstanceOcclusionQueryBuffer значение GraphBuilder.CreateSRV( InstanceCullingManager.InstanceOcclusionQueryBuffer, InstanceCullingManager.InstanceOcclusionQueryBufferFormat)
1188 Иначе
1190   Объявляет — FRDGBufferRef DummyBuffer = GSystemTextures.GetDefaultBuffer(GraphBuilder, 4, 0u);
1191   Записывает в PassParametersTmp.InstanceOcclusionQueryBuffer значение GraphBuilder.CreateSRV(DummyBuffer, PF_R32_UINT)
1195 Записывает в DeferredContext->NumCullingViews значение InstanceCullingManager.ViewDataManager.GetNumCullingViews()
1197 Цикл — for (uint32 BinIndex = 0U; BinIndex < NumBins; ++BinIndex)
1199   Записывает в *PassParameters[BinIndex] значение PassParametersTmp
1201   Объявляет — FRDGBufferRef BatchIndsRDG = CreateStructuredBuffer(INST_CULL_CREATE_STRUCT_BUFF_ARGS_BIN_INDEX(BatchInds));
1202   Записывает в PassParameters[BinIndex]->BatchInds значение GraphBuilder.CreateSRV(BatchIndsRDG)
1205   Объявляет — EBatchProcessingMode CurrentBatchProcessingMode = (BinIndex == 0) ? EBatchProcessingMode::UnCulled : EBatchProcessingMode::Generic;
1207   Объявляет — FInstanceProcessingGPULoadBalancer::FGPUData Result;
1208   Объявляет — FRDGBufferRef BatchBuffer = CreateStructuredBuffer( GraphBuilder, TEXT("InstanceCullingLoadBalancer.Batches"), sizeof(FInstanceProcessingGPULoadBalancer::FPackedBatch), INST_CULL_CALLBACK_BIN_INDEX(DeferredContext->LoadBalancers[BinIndex].GetBatches().Num()), INST_CULL_CALLBACK_BIN_INDEX(DeferredContext->LoadBalancers[BinIndex].GetBatches().GetData()), INST_CULL_CALLBACK_BIN_INDEX(GetArrayDataSize(DeferredContext->LoadBalancers[BinIndex].GetBatches())));
1216   Объявляет — FRDGBufferRef ItemBuffer = CreateStructuredBuffer( GraphBuilder, TEXT("InstanceCullingLoadBalancer.Items"), sizeof(FInstanceProcessingGPULoadBalancer::FPackedItem), INST_CULL_CALLBACK_BIN_INDEX(DeferredContext->LoadBalancers[BinIndex].GetItems().Num()), INST_CULL_CALLBACK_BIN_INDEX(DeferredContext->LoadBalancers[BinIndex].GetItems().GetData()), INST_CULL_CALLBACK_BIN_INDEX(GetArrayDataSize(DeferredContext->LoadBalancers[BinIndex].GetItems())));
1224   Записывает в PassParameters[BinIndex]->LoadBalancerParameters.BatchBuffer значение GraphBuilder.CreateSRV(BatchBuffer)
1225   Записывает в PassParameters[BinIndex]->LoadBalancerParameters.ItemBuffer значение GraphBuilder.CreateSRV(ItemBuffer)
1226   Записывает в PassParameters[BinIndex]->LoadBalancerParameters.NumGroupsPerBatch значение 1
1227   Записывает в PassParameters[BinIndex]->CurrentBatchProcessingMode значение static_cast<uint32>(CurrentBatchProcessingMode)
1229   Объявляет — FRDGTextureRef ViewPrevHZB = nullptr;
1231   Если (BinIndex > 0 && InstanceCullingManager.ViewPrevHZBs.Num() >= (int32)BinIndex)
1233     Записывает в ViewPrevHZB значение GraphBuilder.RegisterExternalTexture(InstanceCullingManager.ViewPrevHZBs[BinIndex - 1])
1236   Объявляет — bool bOcclusionCullInstances = ViewPrevHZB != nullptr && FInstanceCullingContext::IsOcclusionCullingEnabled();
1238   Если (bOcclusionCullInstances)
1240     Записывает в PassParameters[BinIndex]->HZBTexture значение ViewPrevHZB
1241     Записывает в PassParameters[BinIndex]->HZBSize значение ViewPrevHZB->Desc.Extent
1242     Записывает в PassParameters[BinIndex]->HZBSampler значение TStaticSamplerState< SF_Point, AM_Clamp, AM_Clamp, AM_Clamp >::GetRHI()
1245   Объявляет — FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FPermutationDomain PermutationVector;
1246   Вызывает PermutationVector.Set<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FBatchedDim>(true)
1247   Вызывает PermutationVector.Set<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FSingleInstanceModeDim>(CurrentBatchProcessingMode == EBatchProcessingMode::UnCulled)
1248   Вызывает PermutationVector.Set<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FCullInstancesDim>(bCullInstances && CurrentBatchProcessingMode != EBatchProcessingMode::UnCulled)
1249   Вызывает PermutationVector.Set<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FAllowWPODisableDim>(bAllowWPODisable)
1250   Вызывает PermutationVector.Set<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FOcclusionCullInstancesDim>(bOcclusionCullInstances)
1251   Вызывает PermutationVector.Set<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs::FInstanceCompactionDim>(bEnableInstanceCompaction)
1253   Объявляет — auto ComputeShader = ShaderMap->GetShader<FBuildInstanceIdBufferAndCommandsFromPrimitiveIdsCs>(PermutationVector);
1255   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CullInstances(%s). Bin %d", BatchProcessingModeStr[uint32(CurrentBatchProcessingMode)], BinIndex), ComputeShader, PassParameters[BinIndex], INST_CULL_CALLBACK_BIN_INDEX(DeferredContext->LoadBalancers[BinIndex].GetWrappedCsGroupCount()))
1265 Если (bEnableInstanceCompaction)
1267   Объявляет — FRDGBufferRef BlockDestInstanceOffsets = CreateStructuredBuffer( GraphBuilder, TEXT("InstanceCulling.Compaction.BlockDestInstanceOffsets"), sizeof(uint32), INST_CULL_CALLBACK(FMath::Max<uint32>(DeferredContext->TotalCompactionBlocks, 1U)), INST_CULL_CALLBACK(nullptr), INST_CULL_CALLBACK(0));
1277   Объявляет — auto PassParameters2 = GraphBuilder.AllocParameters<FCalculateCompactBlockInstanceOffsetsCs::FParameters>();
1278   Записывает в PassParameters2->DrawCommandCompactionData значение DrawCommandCompactionDataSRV
1279   Записывает в PassParameters2->BlockInstanceCounts значение GraphBuilder.CreateSRV(CompactionBlockCountsBuffer)
1280   Записывает в PassParameters2->BlockDestInstanceOffsetsOut значение GraphBuilder.CreateUAV(BlockDestInstanceOffsets)
1281   Записывает в PassParameters2->DrawIndirectArgsBufferOut значение PassParametersTmp.DrawIndirectArgsBufferOut
1283   Объявляет — auto ComputeShader = ShaderMap->GetShader<FCalculateCompactBlockInstanceOffsetsCs>();
1285   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Instance Compaction Phase 1"), ComputeShader, PassParameters2, [DeferredContext]() { return FComputeShaderUtils::GetGroupCountWrapped(DeferredContext->TotalCompactionDrawCommands); })
1298   Объявляет — FRDGBufferRef BlockDrawCommandIndices = CreateStructuredBuffer(INST_CULL_CREATE_STRUCT_BUFF_ARGS(CompactionBlockDataIndices));
1300   Объявляет — auto PassParameters2 = GraphBuilder.AllocParameters<FCompactVisibleInstancesCs::FParameters>();
1301   Записывает в PassParameters2->DrawCommandCompactionData значение DrawCommandCompactionDataSRV
1302   Записывает в PassParameters2->BlockDrawCommandIndices значение GraphBuilder.CreateSRV(BlockDrawCommandIndices)
1303   Записывает в PassParameters2->InstanceIdsBufferIn значение GraphBuilder.CreateSRV(CompactInstanceIdsBuffer)
1304   Записывает в PassParameters2->BlockDestInstanceOffsets значение GraphBuilder.CreateSRV(BlockDestInstanceOffsets)
1305   Записывает в PassParameters2->InstanceIdsBufferOut значение InstanceIdsBufferUAV
1306   Записывает в PassParameters2->InstanceIdsBufferOutMobile значение InstanceIdsBufferUAV
1308   Объявляет — auto ComputeShader = ShaderMap->GetShader<FCompactVisibleInstancesCs>();
1310   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Instance Compaction Phase 2"), ComputeShader, PassParameters2, [PassParameters2, DeferredContext]() { return FComputeShaderUtils::GetGroupCountWrapped(DeferredContext->TotalCompactionBlocks); })
1322 Если (PlatformGPUSceneUsesUniformBufferView(ShaderPlatform))
1324   Объявляет — FBatchedPrimitiveParameters* BatchedPrimitiveParameters = GraphBuilder.AllocParameters<FBatchedPrimitiveParameters>();
1325   Записывает в BatchedPrimitiveParameters->Data значение GraphBuilder.CreateSRV(InstanceIdsBuffer)
1326   Записывает в DeferredContext->BatchedPrimitive значение GraphBuilder.CreateUniformBuffer(BatchedPrimitiveParameters)
1328 Иначе
1330   Объявляет — FInstanceCullingGlobalUniforms* UniformParameters = GraphBuilder.AllocParameters<FInstanceCullingGlobalUniforms>();
1331   Записывает в UniformParameters->InstanceIdsBuffer значение GraphBuilder.CreateSRV(InstanceIdsBuffer)
1332   Записывает в UniformParameters->PageInfoBuffer значение GraphBuilder.CreateSRV(InstanceIdsBuffer)
1333   Записывает в UniformParameters->BufferCapacity значение 0U
1334   Записывает в DeferredContext->UniformBuffer значение GraphBuilder.CreateUniformBuffer(UniformParameters)
1337 Операция — #undef INST_CULL_CREATE_STRUCT_BUFF_ARGS
1338 Операция — #undef INST_CULL_CALLBACK
1339 Операция — #undef INST_CULL_CALLBACK_MODE
1340 Операция — #undef INST_CULL_CREATE_STRUCT_BUFF_ARGS_MODE
1342 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
1343   Если (FMeshDrawCommandStatsManager* Instance = FMeshDrawCommandStatsManager::Get())
1345     Если (Instance->CollectStats())
1347       Записывает в DeferredContext->MeshDrawCommandStatsIndirectArgsReadbackBuffer значение Instance->QueueDrawRDGIndirectArgsReadback(GraphBuilder, DeferredContext->DrawIndirectArgsBuffer)
1347       Операция — ;
1352 Возвращает DeferredContext
```

<a id="sym-1532005"></a>

## FInstanceCullingContext::CreateDeferredContext::__anon9e6241730102

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1291 · function

```
FInstanceCullingContext::CreateDeferredContext::__anon9e6241730102()
```

Лямбда AST · строки 1291–1293

```
1290 Захват лямбды — [DeferredContext]
1292 Возвращает FComputeShaderUtils::GetGroupCountWrapped(DeferredContext->TotalCompactionDrawCommands)
```

<a id="sym-1532006"></a>

## FInstanceCullingContext::CreateDeferredContext::__anon9e6241730202

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1316 · function

```
FInstanceCullingContext::CreateDeferredContext::__anon9e6241730202()
```

Лямбда AST · строки 1316–1318

```
1315 Захват лямбды — [PassParameters2, DeferredContext]
1317 Возвращает FComputeShaderUtils::GetGroupCountWrapped(DeferredContext->TotalCompactionBlocks)
```

<a id="sym-1532007"></a>

## FInstanceCullingContext::SetDeferredContextCullingParams

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1355 · function

```
void FInstanceCullingContext::SetDeferredContextCullingParams(const FInstanceCullingDeferredContext & DeferredContext,FInstanceCullingDrawParams & Parameters)
```

AST · строки 1355–1361

```
1357 Записывает в Parameters.DrawIndirectArgsBuffer значение DeferredContext.DrawIndirectArgsBuffer
1358 Записывает в Parameters.InstanceIdOffsetBuffer значение DeferredContext.InstanceDataBuffer
1359 Записывает в Parameters.InstanceCulling значение DeferredContext.UniformBuffer
1360 Записывает в Parameters.BatchedPrimitive значение DeferredContext.BatchedPrimitive
```

<a id="sym-1532008"></a>

## FClearIndirectArgInstanceCountCs::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1365 · prototype

```
FClearIndirectArgInstanceCountCs::DECLARE_GLOBAL_SHADER(FClearIndirectArgInstanceCountCs)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532009"></a>

## FClearIndirectArgInstanceCountCs::ShouldCompilePermutation

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1371 · function

```
bool FClearIndirectArgInstanceCountCs::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат UseGPUScene с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1371–1374

```
1373 Возвращает UseGPUScene(Parameters.Platform)
```

<a id="sym-1532010"></a>

## FClearIndirectArgInstanceCountCs::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1376 · function

```
void FClearIndirectArgInstanceCountCs::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1376–1384

```
1378 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1379 Вызывает FInstanceProcessingGPULoadBalancer::SetShaderDefines(OutEnvironment)
1381 Вызывает OutEnvironment.SetDefine(TEXT("INDIRECT_ARGS_NUM_WORDS"), FInstanceCullingContext::IndirectArgsNumWords)
1382 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_PER_GROUP"), NumThreadsPerGroup)
1383 Вызывает OutEnvironment.SetDefine(TEXT("COMPACTION_BLOCK_NUM_INSTANCES"), FCompactVisibleInstancesBaseCs::CompactionBlockNumInstances)
```

<a id="sym-1532011"></a>

## FInstanceCullingContext::AddClearIndirectArgInstanceCountPass

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1394 · function

```
void FInstanceCullingContext::AddClearIndirectArgInstanceCountPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,FRDGBufferRef DrawIndirectArgsBuffer,TFunction<int32 ()> NumIndirectArgsCallback)
```

AST · строки 1394–1435

```
1396 Объявляет — FClearIndirectArgInstanceCountCs::FParameters* PassParameters = GraphBuilder.AllocParameters<FClearIndirectArgInstanceCountCs::FParameters>();
1398 Записывает в PassParameters->DrawIndirectArgsBufferOut значение GraphBuilder.CreateUAV(DrawIndirectArgsBuffer, PF_R32_UINT)
1399 Записывает в PassParameters->NumIndirectArgs значение DrawIndirectArgsBuffer->Desc.NumElements / FInstanceCullingContext::IndirectArgsNumWords
1401 Объявляет — auto ComputeShader = ShaderMap->GetShader<FClearIndirectArgInstanceCountCs>();
1403 Если (NumIndirectArgsCallback)
1405   Объявляет — const FShaderParametersMetadata* ParametersMetadata = FClearIndirectArgInstanceCountCs::FParameters::FTypeInfo::GetStructMetadata();
1406   Вызывает ClearUnusedGraphResources(ComputeShader, ParametersMetadata, PassParameters)
1408   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearIndirectArgInstanceCount"), ParametersMetadata, PassParameters, ERDGPassFlags::Compute, [ParametersMetadata, PassParameters, ComputeShader, NumIndirectArgsCallback = MoveTemp(NumIndirectArgsCallback)](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { int32 NumIndirectArgs = NumIndirectArgsCallback(); PassParameters->NumIndirectArgs = NumIndirectArgs; const FIntVector GroupCount = FComputeShaderUtils::GetGroupCountWrapped(NumIndirectArgs, FClearIndirectArgInstanceCountCs::NumThreadsPerGroup); if (GroupCount.X > 0 && GroupCount.Y > 0 && GroupCount.Z > 0) { FComputeShaderUtils::ValidateGroupCount(GroupCount); FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, ParametersMetadata, *PassParameters, GroupCount); } })
1425 Иначе
1427   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ClearIndirectArgInstanceCount"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(PassParameters->NumIndirectArgs, FClearIndirectArgInstanceCountCs::NumThreadsPerGroup) )
```

<a id="sym-1532012"></a>

## FInstanceCullingContext::AddClearIndirectArgInstanceCountPass::__anon9e6241730302

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1414 · function

```
FInstanceCullingContext::AddClearIndirectArgInstanceCountPass::__anon9e6241730302(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 1414–1423

```
1413 Захват лямбды — [ParametersMetadata, PassParameters, ComputeShader, NumIndirectArgsCallback = MoveTemp(NumIndirectArgsCallback)]
1415 Объявляет — int32 NumIndirectArgs = NumIndirectArgsCallback();
1416 Записывает в PassParameters->NumIndirectArgs значение NumIndirectArgs
1417 Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCountWrapped(NumIndirectArgs, FClearIndirectArgInstanceCountCs::NumThreadsPerGroup);
1418 Если (GroupCount.X > 0 && GroupCount.Y > 0 && GroupCount.Z > 0)
1420   Вызывает FComputeShaderUtils::ValidateGroupCount(GroupCount)
1421   Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, ParametersMetadata, *PassParameters, GroupCount)
```

<a id="sym-1532013"></a>

## UnpackScreenSizeHelper

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1437 · function

```
float UnpackScreenSizeHelper(uint32 PackedScreenSize,EMeshDrawCommandCullingPayloadFlags CurrentFlags,EMeshDrawCommandCullingPayloadFlags TestFlag,float DefaultValue)
```

AST · строки 1437–1445

```
1439 Если (EnumHasAnyFlags(CurrentFlags, TestFlag))
1441   Возвращает FMeshDrawCommandCullingPayload::UnpackScreenSize(PackedScreenSize)
1444 Возвращает DefaultValue
```

<a id="sym-1532014"></a>

## FInstanceCullingContext::SetupDrawCommands

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1453 · function

```
void FInstanceCullingContext::SetupDrawCommands(FMeshCommandOneFrameArray & VisibleMeshDrawCommandsInOut,bool bInCompactIdenticalCommands,const FScene * Scene,int32 & MaxInstances,int32 & VisibleMeshDrawCommandsNum,int32 & NewPassVisibleMeshDrawCommandsNum)
```

AST с фрагментами · строки 1453–1725

```
1462 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BuildMeshDrawCommandPrimitiveIdBuffer)
1464 Операция — FVisibleMeshDrawCommand* RESTRICT PassVisibleMeshDrawCommands = VisibleMeshDrawCommandsInOut.GetData()
1467 Объявляет — const bool bForceGenericProcessing = false;
1468 Объявляет — const bool bMultiView = ViewIds.Num() > 1 && !(ViewIds.Num() == 2 && InstanceCullingMode == EInstanceCullingMode::Stereo);
1469 Если (bMultiView || bForceGenericProcessing)
1472   Записывает в SingleInstanceProcessingMode значение EBatchProcessingMode::Generic
1475 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DynamicInstancingOfVisibleMeshDrawCommands)
1477 Вызывает ResetCommands(VisibleMeshDrawCommandsInOut.Num())
1478 Перебор — for (auto& LoadBalancer : LoadBalancers)
1480   Если (LoadBalancer == nullptr)
1482     Записывает в LoadBalancer значение new FInstanceProcessingGPULoadBalancer
1484   Ветка препроцессора — #if DO_CHECK
1485     Если (InstanceCullingMode == EInstanceCullingMode::Stereo)
1487       Вызывает check(ViewIds.Num() == 2)
1489     Иначе
1491       Вызывает check(LoadBalancer->IsEmpty())
1496 Объявляет — int32 CurrentStateBucketId = -1;
1497 Объявляет — EMeshDrawCommandCullingPayloadFlags CurrentCullingPayloadFlags = EMeshDrawCommandCullingPayloadFlags::Default;
1498 Объявляет — FMeshDrawCommandCullingPayload CurrentCullingPayload;
1499 Записывает в MaxInstances значение 1
1501 Объявляет — uint32 CurrentAutoInstanceCount = 1;
1503 Объявляет — const int32 NumDrawCommandsIn = VisibleMeshDrawCommandsInOut.Num();
1504 Объявляет — int32 NumDrawCommandsOut = 0;
1505 Объявляет — uint32 CurrentIndirectArgsOffset = 0U;
1506 Объявляет — const int32 NumViews = ViewIds.Num();
1507 Объявляет — const bool bAlwaysUseIndirectDraws = (SingleInstanceProcessingMode != EBatchProcessingMode::UnCulled);
1508 Объявляет — const bool bOrderPreservationEnabled = IsInstanceOrderPreservationEnabled();
1509 Объявляет — const uint32 MaxGenericBatchSize = bUsesUniformBufferView ? PLATFORM_MAX_UNIFORM_BUFFER_RANGE / UniformViewInstanceStride[0] : MAX_uint32;
1510 Объявляет — const uint32 MaxPrimitiveBatchSize = bUsesUniformBufferView ? PLATFORM_MAX_UNIFORM_BUFFER_RANGE / UniformViewInstanceStride[1] : MAX_uint32;
1515 Объявляет — bool bPrevUseIndirectDraw = false;
1518 Цикл — for (int32 DrawCommandIndex = 0; DrawCommandIndex < NumDrawCommandsIn; ++DrawCommandIndex)
1520   Объявляет — const FVisibleMeshDrawCommand& RESTRICT VisibleMeshDrawCommand = PassVisibleMeshDrawCommands[DrawCommandIndex];
1521   Объявляет — const FMeshDrawCommand* RESTRICT MeshDrawCommand = VisibleMeshDrawCommand.MeshDrawCommand;
1523   Объявляет — const bool bFetchInstanceCountFromScene = EnumHasAnyFlags(VisibleMeshDrawCommand.Flags, EFVisibleMeshDrawCommandFlags::FetchInstanceCountFromScene);
1524   Вызывает check(!bFetchInstanceCountFromScene || Scene != nullptr)
1526   Объявляет — const bool bSupportsGPUSceneInstancing = EnumHasAnyFlags(VisibleMeshDrawCommand.Flags, EFVisibleMeshDrawCommandFlags::HasPrimitiveIdStreamIndex);
1527   Объявляет — const bool bMaterialUsesWorldPositionOffset = EnumHasAnyFlags(VisibleMeshDrawCommand.Flags, EFVisibleMeshDrawCommandFlags::MaterialUsesWorldPositionOffset);
1528   Объявляет — const bool bMaterialAlwaysEvaluatesWorldPositionOffset = EnumHasAnyFlags(VisibleMeshDrawCommand.Flags, EFVisibleMeshDrawCommandFlags::MaterialAlwaysEvaluatesWorldPositionOffset);
1529   Объявляет — const bool bForceInstanceCulling = EnumHasAnyFlags(VisibleMeshDrawCommand.Flags, EFVisibleMeshDrawCommandFlags::ForceInstanceCulling) || (GOcclusionForceInstanceCulling != 0);
1530   Объявляет — const bool bPreserveInstanceOrder = bOrderPreservationEnabled && EnumHasAnyFlags(VisibleMeshDrawCommand.Flags, EFVisibleMeshDrawCommandFlags::PreserveInstanceOrder);
1531   Объявляет — const bool bUseIndirectDraw = bFetchInstanceCountFromScene || bAlwaysUseIndirectDraws || bForceInstanceCulling || (VisibleMeshDrawCommand.NumRuns > 0 || MeshDrawCommand->NumInstances > 1);
1533   Объявляет — const bool bCompactIdenticalCommands = bInCompactIdenticalCommands && !(bUseIndirectDraw && bPreserveInstanceOrder) && (bUsesUniformBufferView ? (CurrentAutoInstanceCount < MaxPrimitiveBatchSize && !bUseIndirectDraw) : true);
1536   Объявляет — const bool bChangedDrawMode = bPrevUseIndirectDraw != bUseIndirectDraw;
1537   Записывает в bPrevUseIndirectDraw значение bUseIndirectDraw
1539   Объявляет — bool bMeshDrawCommandMatch = VisibleMeshDrawCommand.StateBucketId == CurrentStateBucketId && VisibleMeshDrawCommand.CullingPayloadFlags == CurrentCullingPayloadFlags && VisibleMeshDrawCommand.CullingPayload.PackedData == CurrentCullingPayload.PackedData;
1543   Если (bCompactIdenticalCommands && CurrentStateBucketId != -1 && bMeshDrawCommandMatch && !bChangedDrawMode)
1547     Операция — CurrentAutoInstanceCount++
1548     Записывает в MaxInstances значение FMath::Max<int32>(CurrentAutoInstanceCount, MaxInstances)
1550     Операция — FMeshDrawCommandInfo& RESTRICT DrawCmd = MeshDrawCommandInfos.Last()
1551     Если (DrawCmd.bUseIndirect == 0)
1553       Обновляет DrawCmd.IndirectArgsOffsetOrNumInstances операцией += с 1
1559   Иначе
1562     Записывает в CurrentAutoInstanceCount значение 1
1565     Операция — FMeshDrawCommandInfo& RESTRICT DrawCmd = MeshDrawCommandInfos.AddZeroed_GetRef()
1566     Записывает в DrawCmd.NumBatches значение 1
1567     Записывает в DrawCmd.BatchDataStride значение PLATFORM_MAX_UNIFORM_BUFFER_RANGE
1574     Записывает в DrawCmd.bUseIndirect значение bUseIndirectDraw
1576     Записывает в CurrentIndirectArgsOffset значение AllocateIndirectArgs(MeshDrawCommand)
1578     Вызывает DrawCommandDescs.Add( PackDrawCommandDesc( bMaterialUsesWorldPositionOffset, bMaterialAlwaysEvaluatesWorldPositionOffset, VisibleMeshDrawCommand.CullingPayload, VisibleMeshDrawCommand.CullingPayloadFlags ) )
1587     Если (bUseIndirectDraw)
1589       Записывает в bHasAnyIndirectDraw значение true
1590       Записывает в DrawCmd.IndirectArgsOffsetOrNumInstances значение CurrentIndirectArgsOffset * FInstanceCullingContext::IndirectArgsNumWords * sizeof(uint32)
1592     Иначе
1594       Записывает в DrawCmd.IndirectArgsOffsetOrNumInstances значение 1
1597     Объявляет — const uint32 CurrentNumDraws = InstanceIdOffsets.Num();
1599     Записывает в DrawCmd.InstanceDataByteOffset значение StepInstanceDataOffsetBytes(CurrentNumDraws)
1600     Вызывает InstanceIdOffsets.Emplace(GetInstanceIdNumElements())
1604     Записывает в CurrentStateBucketId значение VisibleMeshDrawCommand.StateBucketId
1605     Записывает в CurrentCullingPayloadFlags значение VisibleMeshDrawCommand.CullingPayloadFlags
1606     Записывает в CurrentCullingPayload значение VisibleMeshDrawCommand.CullingPayload
1609     Если (DrawCommandIndex > NumDrawCommandsOut)
1611       Записывает в PassVisibleMeshDrawCommands[NumDrawCommandsOut] значение PassVisibleMeshDrawCommands[DrawCommandIndex]
1613     Операция — NumDrawCommandsOut++
1616   Если (bSupportsGPUSceneInstancing)
1618     Объявляет — EInstanceFlags InstanceFlags = EInstanceFlags::None;
1619     Если (VisibleMeshDrawCommand.PrimitiveIdInfo.bIsDynamicPrimitive)
1621       Вызывает EnumAddFlags(InstanceFlags, EInstanceFlags::DynamicInstanceDataOffset)
1623     Если (bForceInstanceCulling)
1625       Вызывает EnumAddFlags(InstanceFlags, EInstanceFlags::ForceInstanceCulling)
1627     Если (bPreserveInstanceOrder)
1629       Вызывает EnumAddFlags(InstanceFlags, EInstanceFlags::PreserveInstanceOrder)
1632     Объявляет — const uint32 InstanceOffset = TotalInstances;
1636     Если (VisibleMeshDrawCommand.RunArray)
1638       Вызывает AddInstanceRunsToDrawCommand(CurrentIndirectArgsOffset, VisibleMeshDrawCommand.PrimitiveIdInfo.InstanceSceneDataOffset, VisibleMeshDrawCommand.RunArray, VisibleMeshDrawCommand.NumRuns, InstanceFlags, MaxGenericBatchSize)
1640     Иначе
1640       Если (bFetchInstanceCountFromScene)
1642         Вызывает check(Scene != nullptr)
1643         Вызывает check(!VisibleMeshDrawCommand.PrimitiveIdInfo.bIsDynamicPrimitive)
1645         Объявляет — const FPrimitiveSceneInfo* RESTRICT PrimitiveSceneInfo = Scene->Primitives[VisibleMeshDrawCommand.PrimitiveIdInfo.ScenePrimitiveId];
1646         Объявляет — uint32 NumInstances = uint32(PrimitiveSceneInfo->GetNumInstanceSceneDataEntries());
1647         Если (NumInstances > 0u)
1649           Если (const FSceneCulling::FPrimitiveCullingInfo* PrimitiveCullingData = CullingQuery ? CullingQuery->GetCullingInfo(PrimitiveSceneInfo->GetPersistentIndex()) : nullptr)
1651             Объявляет — FVector2f MinMaxLODScreenSize( UnpackScreenSizeHelper(VisibleMeshDrawCommand.CullingPayload.MinScreenSize, CurrentCullingPayloadFlags, EMeshDrawCommandCullingPayloadFlags::MinScreenSizeCull, std::numeric_limits<float>::lowest()), UnpackScreenSizeHelper(VisibleMeshDrawCommand.CullingPayload.MaxScreenSize, CurrentCullingPayloadFlags, EMeshDrawCommandCullingPayloadFlags::MaxScreenSizeCull, std::numeric_limits<float>::max()) );
1656             Объявляет — int32 NumInstancesDrawn = 0;
1657             Объявляет — int32 FirstInstance = 0;
1658             Цикл — for (int32 ItemIndex = 0; ItemIndex < PrimitiveCullingData->Items.Num(); ++ItemIndex)
1660               Объявляет — const auto& Item = PrimitiveCullingData->Items[ItemIndex];
1661               Объявляет — bool bIsVisible = CullingQuery->IsVisible(*PrimitiveCullingData, ItemIndex);
1664               Если (bIsVisible && CullingQuery->IsLODVisible(*PrimitiveCullingData, ItemIndex, MinMaxLODScreenSize))
1666                 Вызывает AddInstancesToDrawCommand(CurrentIndirectArgsOffset, VisibleMeshDrawCommand.PrimitiveIdInfo.InstanceSceneDataOffset + FirstInstance, NumInstancesDrawn, Item.NumInstances, InstanceFlags, MaxGenericBatchSize)
1667                 Обновляет NumInstancesDrawn операцией += с Item.NumInstances
1669               Обновляет FirstInstance операцией += с Item.NumInstances
1672           Иначе
1674             Вызывает AddInstancesToDrawCommand(CurrentIndirectArgsOffset, VisibleMeshDrawCommand.PrimitiveIdInfo.InstanceSceneDataOffset, 0, NumInstances, InstanceFlags, MaxGenericBatchSize)
1678       Иначе
1680         Если (Scene != nullptr)
1683           Вызывает checkSlow(VisibleMeshDrawCommand.PrimitiveIdInfo.bIsDynamicPrimitive || !bSupportsGPUSceneInstancing || VisibleMeshDrawCommand.MeshDrawCommand->NumInstances == uint32(Scene->Primitives[VisibleMeshDrawCommand.PrimitiveIdInfo.ScenePrimitiveId]->GetNumInstanceSceneDataEntries()))
1687           Вызывает checkSlow(!Scene->Primitives[VisibleMeshDrawCommand.PrimitiveIdInfo.ScenePrimitiveId]->Proxy->DoesMeshBatchesUseSceneInstanceCount())
1689         Вызывает AddInstancesToDrawCommand(CurrentIndirectArgsOffset, VisibleMeshDrawCommand.PrimitiveIdInfo.InstanceSceneDataOffset, 0, VisibleMeshDrawCommand.MeshDrawCommand->NumInstances, InstanceFlags, MaxGenericBatchSize)
1692     Объявляет — const uint32 NumInstancesAdded = TotalInstances - InstanceOffset;
1693     Если (bPreserveInstanceOrder && NumInstancesAdded > 0)
1695       Объявляет — const uint32 CompactionDataIndex = uint32(DrawCommandCompactionData.Num());
1696       Вызывает DrawCommandCompactionData.Emplace( NumInstancesAdded, NumViews, uint32(CompactionBlockDataIndices.Num()), CurrentIndirectArgsOffset, NumCompactionInstances, InstanceIdOffsets.Last())
1704       Объявляет — const int32 FirstBlock = CompactionBlockDataIndices.Num();
1705       Объявляет — const uint32 NumCompactionBlocksThisCommand = FMath::DivideAndRoundUp(NumInstancesAdded, CompactionBlockNumInstances);
1706       Вызывает CompactionBlockDataIndices.AddUninitialized(NumCompactionBlocksThisCommand)
1707       Цикл — for (int32 Block = FirstBlock; Block < CompactionBlockDataIndices.Num(); ++Block)
1709         Записывает в CompactionBlockDataIndices[Block] значение CompactionDataIndex
1712       Обновляет NumCompactionInstances операцией += с NumInstancesAdded * NumViews
1716 Вызывает check(bInCompactIdenticalCommands || NumDrawCommandsIn == NumDrawCommandsOut)
1717 Вызывает checkf(NumDrawCommandsOut == MeshDrawCommandInfos.Num(), TEXT("There must be a 1:1 mapping between MeshDrawCommandInfos and mesh draw commands, as this assumption is made in SubmitDrawCommands."))
1720 Записывает в VisibleMeshDrawCommandsNum значение VisibleMeshDrawCommandsInOut.Num()
1721 Записывает в NewPassVisibleMeshDrawCommandsNum значение NumDrawCommandsOut
1724 Вызывает VisibleMeshDrawCommandsInOut.SetNum(NumDrawCommandsOut, EAllowShrinking::No)
```

<a id="sym-1532015"></a>

## FInstanceCullingContext::SubmitDrawCommands

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingContext.cpp, строка 1727 · function

```
void FInstanceCullingContext::SubmitDrawCommands(const FMeshCommandOneFrameArray & VisibleMeshDrawCommands,const FGraphicsMinimalPipelineStateSet & GraphicsMinimalPipelineStateSet,const FMeshDrawCommandOverrideArgs & OverrideArgs,int32 StartIndex,int32 NumMeshDrawCommands,uint32 InInstanceFactor,FRHICommandList & RHICmdList) const
```

AST · строки 1727–1813

```
1736 Если (VisibleMeshDrawCommands.Num() == 0)
1739   Завершает вызов без значения
1742 Если (IsEnabled())
1744   Вызывает check(MeshDrawCommandInfos.Num() >= (StartIndex + NumMeshDrawCommands))
1746   Объявляет — FMeshDrawCommandSceneArgs SceneArgs;
1747   Записывает в SceneArgs.PrimitiveIdsBuffer значение OverrideArgs.InstanceBuffer
1748   Записывает в SceneArgs.RootConstants значение OverrideArgs.RootConstants
1750   Если (IsUniformBufferStaticSlotValid(InstanceCullingStaticSlot))
1752     Если (bUsesUniformBufferView)
1754       Записывает в SceneArgs.BatchedPrimitiveSlot значение InstanceCullingStaticSlot
1758     Вызывает RHICmdList.SetStaticUniformBuffer(InstanceCullingStaticSlot, OverrideArgs.InstanceCullingStaticUB)
1761   Объявляет — FMeshDrawCommandStateCache StateCache;
1762   Вызывает INC_DWORD_STAT_BY(STAT_MeshDrawCalls, NumMeshDrawCommands)
1764   Цикл — for (int32 DrawCommandIndex = StartIndex; DrawCommandIndex < StartIndex + NumMeshDrawCommands; DrawCommandIndex++)
1767     Объявляет — const FVisibleMeshDrawCommand& VisibleMeshDrawCommand = VisibleMeshDrawCommands[DrawCommandIndex];
1768     Объявляет — const FMeshDrawCommandInfo& DrawCommandInfo = MeshDrawCommandInfos[DrawCommandIndex];
1770     Объявляет — uint32 InstanceFactor = InInstanceFactor;
1771     Записывает в SceneArgs.IndirectArgsByteOffset значение 0u
1772     Записывает в SceneArgs.IndirectArgsBuffer значение nullptr
1773     Если (DrawCommandInfo.bUseIndirect)
1775       Записывает в SceneArgs.IndirectArgsByteOffset значение OverrideArgs.IndirectArgsByteOffset + DrawCommandInfo.IndirectArgsOffsetOrNumInstances
1776       Записывает в SceneArgs.IndirectArgsBuffer значение OverrideArgs.IndirectArgsBuffer
1778     Иначе
1781       Записывает в InstanceFactor значение InInstanceFactor * DrawCommandInfo.IndirectArgsOffsetOrNumInstances
1784     Записывает в SceneArgs.PrimitiveIdOffset значение OverrideArgs.InstanceDataByteOffset + DrawCommandInfo.InstanceDataByteOffset
1786     Ветка препроцессора — #if WANTS_DRAW_MESH_EVENTS
1787       Вызывает RHI_BREADCRUMB_EVENT_CONDITIONAL_F(RHICmdList, GShowMaterialDrawEvents != 0, "MaterialDrawEvent", "%s %s (%u instances)" , VisibleMeshDrawCommand.MeshDrawCommand->GetDebugData().MaterialRenderProxyName , VisibleMeshDrawCommand.MeshDrawCommand->GetDebugData().ResourceName , VisibleMeshDrawCommand.MeshDrawCommand->NumInstances * InstanceFactor )
1793     Объявляет — const bool bAllowSkipDrawCommand = true;
1794     Если (FMeshDrawCommand::SubmitDrawBegin(*VisibleMeshDrawCommand.MeshDrawCommand, GraphicsMinimalPipelineStateSet, SceneArgs, InstanceFactor, RHICmdList, StateCache, bAllowSkipDrawCommand))
1796       Вызывает FMeshDrawCommand::SubmitDrawEnd(*VisibleMeshDrawCommand.MeshDrawCommand, SceneArgs, InstanceFactor, RHICmdList)
1799       Цикл — for (uint32 BatchIdx = 1; BatchIdx < DrawCommandInfo.NumBatches; ++BatchIdx)
1801         Обновляет SceneArgs.PrimitiveIdOffset операцией += с DrawCommandInfo.BatchDataStride
1802         Обновляет SceneArgs.IndirectArgsByteOffset операцией += с sizeof(FRHIDrawIndexedIndirectParameters)
1803         Вызывает FMeshDrawCommand::SubmitDrawEnd(*VisibleMeshDrawCommand.MeshDrawCommand, SceneArgs, InstanceFactor, RHICmdList)
1808 Иначе
1810   Объявляет — FMeshDrawCommandSceneArgs SceneArgs;
1811   Вызывает SubmitMeshDrawCommandsRange(VisibleMeshDrawCommands, GraphicsMinimalPipelineStateSet, SceneArgs, 0, false, StartIndex, NumMeshDrawCommands, InInstanceFactor, RHICmdList)
```

<a id="sym-1532016"></a>

## FInstanceCullingLoadBalancerBase::SetShaderDefines

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.cpp, строка 7 · function

```
void FInstanceCullingLoadBalancerBase::SetShaderDefines(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 7–14

```
9 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_PER_GROUP"), ThreadGroupSize)
10 Вызывает OutEnvironment.SetDefine(TEXT("NUM_INSTANCES_ITEM_BITS"), NumInstancesItemBits)
11 Вызывает OutEnvironment.SetDefine(TEXT("NUM_INSTANCES_ITEM_MASK"), NumInstancesItemMask)
12 Вызывает OutEnvironment.SetDefine(TEXT("PREFIX_BITS"), PrefixBits)
13 Вызывает OutEnvironment.SetDefine(TEXT("PREFIX_BIT_MASK"), PrefixBitMask)
```

<a id="sym-1532017"></a>

## FInstanceCullingLoadBalancerBase::FGPUData::GetShaderParameters

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.cpp, строка 16 · function

```
void FInstanceCullingLoadBalancerBase::FGPUData::GetShaderParameters(FRDGBuilder & GraphBuilder,FShaderParameters & ShaderParameters) const
```

Границы Ctags · строки 16–23

```
18 Записывает в ShaderParameters.BatchBuffer значение GraphBuilder.CreateSRV(BatchBuffer)
19 Записывает в ShaderParameters.ItemBuffer значение GraphBuilder.CreateSRV(ItemBuffer)
20 Записывает в ShaderParameters.NumBatches значение NumBatches
21 Записывает в ShaderParameters.NumItems значение NumItems
22 Записывает в ShaderParameters.NumGroupsPerBatch значение NumGroupsPerBatch
```

<a id="sym-1532018"></a>

## FInstanceCullingLoadBalancerBase::Upload

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.cpp, строка 25 · function

```
FInstanceCullingLoadBalancerBase::FGPUData FInstanceCullingLoadBalancerBase::Upload(FRDGBuilder & GraphBuilder,TConstArrayView<FPackedBatch> Batches,TConstArrayView<FPackedItem> Items,ERDGInitialDataFlags RDGInitialDataFlags,int32 NumGroupsPerBatch) const
```

AST · строки 25–35

```
27 Объявляет — FGPUData Result;
28 Записывает в Result.BatchBuffer значение CreateStructuredBuffer(GraphBuilder, TEXT("InstanceCullingLoadBalancer.Batches"), Batches, RDGInitialDataFlags)
29 Записывает в Result.ItemBuffer значение CreateStructuredBuffer(GraphBuilder, TEXT("InstanceCullingLoadBalancer.Items"), Items, RDGInitialDataFlags)
30 Записывает в Result.NumBatches значение Batches.Num()
31 Записывает в Result.NumItems значение Items.Num()
32 Записывает в Result.NumGroupsPerBatch значение NumGroupsPerBatch
34 Возвращает Result
```

<a id="sym-1532019"></a>

## FInstanceCullingLoadBalancerBase::GetWrappedCsGroupCount

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.cpp, строка 37 · function

```
FIntVector FInstanceCullingLoadBalancerBase::GetWrappedCsGroupCount(TConstArrayView<FPackedBatch> Batches,int32 NumGroupsPerBatch) const
```

AST · строки 37–40

```
39 Возвращает FComputeShaderUtils::GetGroupCountWrapped(Batches.Num() * NumGroupsPerBatch)
```

<a id="sym-1532020"></a>

## FInstanceCullingLoadBalancerBase::PackBatch

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 38 · function

```
FPackedBatch FInstanceCullingLoadBalancerBase::PackBatch(uint32 FirstItem,uint32 NumItems)
```

AST · строки 38–44

```
40 Вызывает checkSlow(NumItems < (1U << NumInstancesItemBits))
41 Вызывает checkSlow(FirstItem < (1U << (32U - NumInstancesItemBits)))
43 Возвращает FPackedBatch{ (FirstItem << NumInstancesItemBits) | (NumItems & NumInstancesItemMask) }
```

<a id="sym-1532021"></a>

## FInstanceCullingLoadBalancerBase::PackItem

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 53 · function

```
FPackedItem FInstanceCullingLoadBalancerBase::PackItem(uint32 InstanceDataOffset,uint32 NumInstances,uint32 Payload,uint32 BatchPrefixSum)
```

AST · строки 53–65

```
55 Вызывает checkSlow(NumInstances < (1U << NumInstancesItemBits))
56 Вызывает checkSlow(InstanceDataOffset < (1U << (32U - NumInstancesItemBits)))
57 Вызывает checkSlow(BatchPrefixSum < (1U << PrefixBits))
58 Вызывает checkSlow(Payload < (1U << (32U - PrefixBits)))
60 Возвращает FPackedItem { (InstanceDataOffset << NumInstancesItemBits) | (NumInstances & NumInstancesItemMask), (Payload << PrefixBits) | (BatchPrefixSum & PrefixBitMask) }
```

<a id="sym-1532022"></a>

## FInstanceCullingLoadBalancerBase::SHADER_PARAMETER_RDG_BUFFER_SRV

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 68 · prototype

```
FShaderParameters, FInstanceCullingLoadBalancerBase::SHADER_PARAMETER_RDG_BUFFER_SRV(StructuredBuffer<FPackedBatch>,BatchBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-1532023"></a>

## FInstanceCullingLoadBalancerBase::FGPUData::GetShaderParameters

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 90 · prototype

```
void FInstanceCullingLoadBalancerBase::FGPUData::GetShaderParameters(FRDGBuilder & GraphBuilder,FShaderParameters & ShaderParameters) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532017)

<a id="sym-1532024"></a>

## FInstanceCullingLoadBalancerBase::FGPUData::AddPass

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 97 · function

```
FRDGPassRef FInstanceCullingLoadBalancerBase::FGPUData::AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,const TShaderRef<TShaderClass> & ComputeShader,typename TShaderClass::FParameters * Parameters) const
```

AST · строки 97–105

```
103 Вызывает GetShaderParameters(GraphBuilder, Parameters->LoadBalancerParameters)
104 Возвращает FComputeShaderUtils::AddPass(GraphBuilder, Forward<FRDGEventName>(PassName), ComputeShader, Parameters, GetWrappedCsGroupCount())
```

<a id="sym-1532025"></a>

## FInstanceCullingLoadBalancerBase::FGPUData::GetWrappedCsGroupCount

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 107 · function

```
FIntVector FInstanceCullingLoadBalancerBase::FGPUData::GetWrappedCsGroupCount() const
```

Возвращает результат FComputeShaderUtils::GetGroupCountWrapped с аргументами NumBatches. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает FComputeShaderUtils::GetGroupCountWrapped(NumBatches)
```

<a id="sym-1532026"></a>

## FInstanceCullingLoadBalancerBase::Upload

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 111 · prototype

```
FGPUData FInstanceCullingLoadBalancerBase::Upload(FRDGBuilder & GraphBuilder,TConstArrayView<FPackedBatch> Batches,TConstArrayView<FPackedItem> Items,ERDGInitialDataFlags RDGInitialDataFlags,int32 NumGroupsPerBatch) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532018)

<a id="sym-1532027"></a>

## FInstanceCullingLoadBalancerBase::GetWrappedCsGroupCount

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 113 · prototype

```
FIntVector FInstanceCullingLoadBalancerBase::GetWrappedCsGroupCount(TConstArrayView<FPackedBatch> Batches,int32 NumGroupsPerBatch) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532019)

<a id="sym-1532028"></a>

## TInstanceCullingLoadBalancer::ReserveStorage

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 125 · function

```
void TInstanceCullingLoadBalancer::ReserveStorage(int32 NumBatches,int32 NumItems)
```

AST · строки 125–129

```
127 Вызывает Data->Batches.Empty(NumBatches)
128 Вызывает Data->Items.Empty(NumItems)
```

<a id="sym-1532029"></a>

## TInstanceCullingLoadBalancer::Add

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 134 · function

```
void TInstanceCullingLoadBalancer::Add(uint32 InstanceDataOffset,uint32 NumInstanceDataEntries,uint32 Payload)
```

AST · строки 134–167

```
136 Объявляет — uint32 InstancesAdded = 0;
137 Цикл с условием — while (InstancesAdded < NumInstanceDataEntries)
139   Объявляет — uint32 MaxInstancesThisBatch = ThreadGroupSize - CurrentBatchPrefixSum;
141   Если (MaxInstancesThisBatch > 0)
143     Объявляет — const uint32 NumInstancesThisItem = FMath::Min(MaxInstancesThisBatch, NumInstanceDataEntries - InstancesAdded);
145     Вызывает Data->Items.Add(PackItem(InstanceDataOffset + InstancesAdded, NumInstancesThisItem, Payload, CurrentBatchPrefixSum))
146     Если (CurrentBatchNumItems * PrefixBits < sizeof(CurrentBatchPackedPrefixSum) * 8U)
148       Обновляет CurrentBatchPackedPrefixSum операцией |= с CurrentBatchPackedPrefixSum << (PrefixBits * CurrentBatchNumItems)
150     Обновляет CurrentBatchNumItems операцией += с 1U
151     Обновляет InstancesAdded операцией += с NumInstancesThisItem
152     Обновляет CurrentBatchPrefixSum операцией += с NumInstancesThisItem
157   Если (MaxInstancesThisBatch <= 0U || CurrentBatchPrefixSum >= ThreadGroupSize)
159     Вызывает Data->Batches.Add(PackBatch(CurrentBatchFirstItem, CurrentBatchNumItems))
160     Записывает в CurrentBatchFirstItem значение uint32(Data->Items.Num())
161     Записывает в CurrentBatchPrefixSum значение 0u
162     Записывает в CurrentBatchNumItems значение 0U
163     Записывает в CurrentBatchPackedPrefixSum значение 0U
166 Обновляет TotalInstances операцией += с InstancesAdded
```

<a id="sym-1532030"></a>

## TInstanceCullingLoadBalancer::IsEmpty

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 169 · function

```
bool TInstanceCullingLoadBalancer::IsEmpty() const
```

Возвращает результат Data->Items.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Data->Items.IsEmpty()
```

<a id="sym-1532031"></a>

## TInstanceCullingLoadBalancer::Upload

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 174 · function

```
FGPUData TInstanceCullingLoadBalancer::Upload(FRDGBuilder & GraphBuilder,int32 NumGroupsPerBatch=1)
```

AST · строки 174–184

```
176 Вызывает FinalizeBatches()
178 Объявляет — const auto& LocalBatches = Data->Batches;
179 Объявляет — const auto& LocalItems = Data->Items;
181 Вызывает GraphBuilder.AllocObject<TRefCountPtr<FData>>(Data)
183 Возвращает FInstanceCullingLoadBalancerBase::Upload(GraphBuilder, LocalBatches, LocalItems, ERDGInitialDataFlags::NoCopy, NumGroupsPerBatch)
```

<a id="sym-1532032"></a>

## TInstanceCullingLoadBalancer::UploadFinalized

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 187 · function

```
FGPUData TInstanceCullingLoadBalancer::UploadFinalized(FRDGBuilder & GraphBuilder,int32 NumGroupsPerBatch=1) const
```

AST · строки 187–197

```
189 Вызывает check(CurrentBatchNumItems == 0)
191 Объявляет — const auto& LocalBatches = Data->Batches;
192 Объявляет — const auto& LocalItems = Data->Items;
194 Вызывает GraphBuilder.AllocObject<TRefCountPtr<FData>>(Data)
196 Возвращает FInstanceCullingLoadBalancerBase::Upload(GraphBuilder, LocalBatches, LocalItems, ERDGInitialDataFlags::NoCopy, NumGroupsPerBatch)
```

<a id="sym-1532033"></a>

## TInstanceCullingLoadBalancer::FinalizeBatches

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 202 · function

```
void TInstanceCullingLoadBalancer::FinalizeBatches()
```

AST · строки 202–209

```
204 Если (CurrentBatchNumItems != 0)
206   Вызывает Data->Batches.Add(PackBatch(CurrentBatchFirstItem, CurrentBatchNumItems))
207   Записывает в CurrentBatchNumItems значение 0
```

<a id="sym-1532034"></a>

## TInstanceCullingLoadBalancer::GetWrappedCsGroupCount

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 216 · function

```
FIntVector TInstanceCullingLoadBalancer::GetWrappedCsGroupCount(int32 NumGroupsPerBatch=1) const
```

Возвращает результат FInstanceCullingLoadBalancerBase::GetWrappedCsGroupCount с аргументами Data->Batches, NumGroupsPerBatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает FInstanceCullingLoadBalancerBase::GetWrappedCsGroupCount(Data->Batches, NumGroupsPerBatch)
```

<a id="sym-1532035"></a>

## TInstanceCullingLoadBalancer::GetBatches

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 221 · function

```
const TArray<FPackedBatch,AllocatorType> & TInstanceCullingLoadBalancer::GetBatches() const
```

Границы Ctags · строки 221–225

```
223 Вызывает check(CurrentBatchNumItems == 0)
224 Возвращает Data->Batches
```

<a id="sym-1532036"></a>

## TInstanceCullingLoadBalancer::GetItems

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 227 · function

```
const TArray<FPackedItem,AllocatorType> & TInstanceCullingLoadBalancer::GetItems() const
```

Границы Ctags · строки 227–231

```
229 Вызывает check(CurrentBatchNumItems == 0)
230 Возвращает Data->Items
```

<a id="sym-1532037"></a>

## TInstanceCullingLoadBalancer::GetTotalNumInstances

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 233 · function

```
uint32 TInstanceCullingLoadBalancer::GetTotalNumInstances() const
```

AST · строки 233–233

```
233 Возвращает TotalInstances
```

<a id="sym-1532038"></a>

## TInstanceCullingLoadBalancer::AppendData

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 236 · function

```
void TInstanceCullingLoadBalancer::AppendData(const TInstanceCullingLoadBalancer<AllocatorType> & Other)
```

AST · строки 236–241

```
238 Вызывает Data->Batches.Append(Other.GetBatches().GetData(), Other.GetBatches().Num())
239 Вызывает Data->Items.Append(Other.GetItems().GetData(), Other.GetItems().Num())
240 Обновляет TotalInstances операцией += с Other.GetTotalNumInstances()
```

<a id="sym-1532039"></a>

## TInstanceCullingLoadBalancer::HasSingleInstanceItemsOnly

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingLoadBalancer.h, строка 243 · function

```
bool TInstanceCullingLoadBalancer::HasSingleInstanceItemsOnly() const
```

AST · строки 243–246

```
245 Возвращает TotalInstances == Data->Items.Num()
```

<a id="sym-1532040"></a>

## FInstanceCullingManager::FInstanceCullingManager

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.cpp, строка 24 · function

```
FInstanceCullingManager::FInstanceCullingManager(FRDGBuilder & GraphBuilder,const FScene & InScene,FSceneUniformBuffer & InSceneUniforms,FRendererViewDataManager & InViewDataManager)
```

AST · строки 24–38

```
25 Инициализирует — : Scene(InScene), GPUScene(InScene.GPUScene), SceneUniforms(InSceneUniforms), ViewDataManager(InViewDataManager), bIsEnabled(GPUScene.IsEnabled())
27 Записывает в DummyUniformBuffer значение FInstanceCullingContext::CreateDummyInstanceCullingUniformBuffer(GraphBuilder)
29 Перебор — for (FViewInfo *ViewInfo : ViewDataManager.GetRegisteredPrimaryViews())
31   Если (ViewInfo->PrevViewInfo.HZB != nullptr)
33     Вызывает check(IsInRenderingThread())
35     Вызывает ViewPrevHZBs.AddUnique(ViewInfo->PrevViewInfo.HZB)
```

<a id="sym-1532041"></a>

## FInstanceCullingManager::~FInstanceCullingManager

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.cpp, строка 40 · function

```
FInstanceCullingManager::~FInstanceCullingManager()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1532042"></a>

## FInstanceCullingManager::AllocateViews

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.cpp, строка 44 · function

```
void FInstanceCullingManager::AllocateViews(int32 NumViews)
```

Возвращает результат ViewDataManager.AllocateViews с аргументами NumViews. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает ViewDataManager.AllocateViews(NumViews)
```

<a id="sym-1532043"></a>

## FInstanceCullingManager::RegisterView

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.cpp, строка 49 · function

```
int32 FInstanceCullingManager::RegisterView(const Nanite::FPackedViewParams & Params)
```

Возвращает результат ViewDataManager.RegisterView с аргументами Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ViewDataManager.RegisterView(Params)
```

<a id="sym-1532044"></a>

## FInstanceCullingManager::GetBinIndex

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.cpp, строка 55 · function

```
int32 FInstanceCullingManager::GetBinIndex(EBatchProcessingMode Mode,const TRefCountPtr<IPooledRenderTarget> & HZB)
```

AST · строки 55–79

```
57 Если (Mode == EBatchProcessingMode::UnCulled)
59   Возвращает 0
62 Объявляет — int32 BinIndex;
64 Если (!HZB.IsValid())
66   Возвращает 1
69 Если (!ViewPrevHZBs.Find(HZB, BinIndex))
72   Возвращает -1
76 Обновляет BinIndex операцией += с 1
78 Возвращает BinIndex
```

<a id="sym-1532045"></a>

## FInstanceCullingManager::SetDummyCullingParams

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.cpp, строка 81 · function

```
void FInstanceCullingManager::SetDummyCullingParams(FRDGBuilder & GraphBuilder,FInstanceCullingDrawParams & Parameters)
```

AST · строки 81–92

```
83 Записывает в Parameters.Scene значение SceneUniforms.GetBuffer(GraphBuilder)
84 Записывает в Parameters.InstanceCulling значение GetDummyInstanceCullingUniformBuffer()
88 Если (DeferredContext && IsMobilePlatform(Scene.GetShaderPlatform()))
90   Вызывает FInstanceCullingContext::SetDeferredContextCullingParams(*DeferredContext, Parameters)
```

<a id="sym-1532046"></a>

## FInstanceCullingManager::AllowBatchedBuildRenderingCommands

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.cpp, строка 94 · function

```
bool FInstanceCullingManager::AllowBatchedBuildRenderingCommands(const FGPUScene & GPUScene)
```

AST · строки 94–97

```
96 Возвращает GPUScene.IsEnabled() && GAllowBatchedBuildRenderingCommands != 0 && !FRDGBuilder::IsImmediateMode()
```

<a id="sym-1532047"></a>

## FInstanceCullingManager::BeginDeferredCulling

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.cpp, строка 99 · function

```
void FInstanceCullingManager::BeginDeferredCulling(FRDGBuilder & GraphBuilder)
```

AST · строки 99–122

```
101 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInstanceCullingManager::BeginDeferredCulling)
104 Вызывает Scene.AddGPUSkinCacheAsyncComputeWait(GraphBuilder)
107 Вызывает ViewDataManager.FlushRegisteredViews(GraphBuilder)
110 Если (!AllowBatchedBuildRenderingCommands(GPUScene))
112   Завершает вызов без значения
116 Если (GPUScene.GetNumInstances() == 0 || ViewDataManager.GetNumCullingViews() == 0)
118   Завершает вызов без значения
121 Записывает в DeferredContext значение FInstanceCullingContext::CreateDeferredContext(GraphBuilder, GPUScene, *this)
```

<a id="sym-1532048"></a>

## FInstanceCullingResult::GetDrawParameters

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 33 · function

```
void FInstanceCullingResult::GetDrawParameters(FInstanceCullingDrawParams & OutParams) const
```

Выполняет присваивание OutParams из Parameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в OutParams значение Parameters
```

<a id="sym-1532049"></a>

## FInstanceCullingManager::FInstanceCullingManager

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 50 · prototype

```
FInstanceCullingManager::FInstanceCullingManager(FRDGBuilder & GraphBuilder,const FScene & InScene,FSceneUniformBuffer & InSceneUniforms,FRendererViewDataManager & InViewDataManager)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532040)

Комментарий исходника

```
Construct the instance culling manager for a scene renderer with the set of primary views that are used.
```

<a id="sym-1532050"></a>

## FInstanceCullingManager::~FInstanceCullingManager

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 52 · prototype

```
FInstanceCullingManager::~FInstanceCullingManager()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532041)

<a id="sym-1532051"></a>

## FInstanceCullingManager::IsEnabled

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 54 · function

```
bool FInstanceCullingManager::IsEnabled() const
```

AST · строки 54–54

```
54 Возвращает bIsEnabled
```

<a id="sym-1532052"></a>

## FInstanceCullingManager::RegisterView

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 57 · prototype

```
int32 FInstanceCullingManager::RegisterView(const Nanite::FPackedViewParams & Params)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532043)

Комментарий исходника

```
Register a non-primary view for culling, returns integer ID of the view.
```

<a id="sym-1532053"></a>

## FInstanceCullingManager::AllocateViews

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 60 · prototype

```
void FInstanceCullingManager::AllocateViews(int32 NumViews)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532042)

Комментарий исходника

```
Allocate space for views ahead of time prior to calling RegisterView.
```

<a id="sym-1532054"></a>

## FInstanceCullingManager::GetDummyInstanceCullingUniformBuffer

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 62 · function

```
const TRDGUniformBufferRef<FInstanceCullingGlobalUniforms> FInstanceCullingManager::GetDummyInstanceCullingUniformBuffer() const
```

AST · строки 62–62

```
62 Возвращает DummyUniformBuffer
```

<a id="sym-1532055"></a>

## FInstanceCullingManager::AllowBatchedBuildRenderingCommands

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 64 · prototype

```
bool FInstanceCullingManager::AllowBatchedBuildRenderingCommands(const FGPUScene & GPUScene)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532046)

<a id="sym-1532056"></a>

## FInstanceCullingManager::BeginDeferredCulling

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 74 · prototype

```
void FInstanceCullingManager::BeginDeferredCulling(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532047)

Комментарий исходника

```
Add a deferred, batched, gpu culling pass. Each batch represents a BuildRenderingCommands call from a mesh pass.
Batches are collected as we walk through the main render setup and call BuildRenderingCommands, and are processed when RDG Execute or Drain is called.
This implicitly ends the deferred context, so if Drain is used, it should be paired with a new call to BeginDeferredCulling.
Can be called multiple times, and will collect subsequent BuildRenderingCommands. Care must be taken that the views referenced in the build rendering commands
have been registered before BeginDeferredCulling.
Calls FlushRegisteredViews that uploads the registered views to the GPU.
```

<a id="sym-1532057"></a>

## FInstanceCullingManager::IsDeferredCullingActive

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 78 · function

```
bool FInstanceCullingManager::IsDeferredCullingActive() const
```

Результат определяет оператор != для левого операнда DeferredContext и правого операнда nullptr.

AST · строки 78–78

```
78 Возвращает DeferredContext != nullptr
```

<a id="sym-1532058"></a>

## FInstanceCullingManager::GetBinIndex

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 88 · prototype

```
int32 FInstanceCullingManager::GetBinIndex(EBatchProcessingMode Mode,const TRefCountPtr<IPooledRenderTarget> & HZB)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532044)

Комментарий исходника

```
to support merging of multiple contexts with different HZBs, we use separate bins (LoadBalancers) in the InstanceCullingDeferredContext
bin 0 is reserved for UnCulled batches. Bins >= 1 are for the different HZBs.
```

<a id="sym-1532059"></a>

## FInstanceCullingManager::SetDummyCullingParams

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 90 · prototype

```
void FInstanceCullingManager::SetDummyCullingParams(FRDGBuilder & GraphBuilder,FInstanceCullingDrawParams & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532045)

<a id="sym-1532060"></a>

## FInstanceCullingManager::FInstanceCullingManager

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 98 · prototype

```
FInstanceCullingManager::FInstanceCullingManager()
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1532061"></a>

## FInstanceCullingManager::FInstanceCullingManager

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingManager.h, строка 99 · prototype

```
FInstanceCullingManager::FInstanceCullingManager(FInstanceCullingManager &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1532062"></a>

## FInstanceCullingMergedContext::FInstanceCullingMergedContext

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.cpp, строка 8 · function

```
FInstanceCullingMergedContext::FInstanceCullingMergedContext(EShaderPlatform InShaderPlatform,bool bInMustAddAllContexts,int32 InNumBins)
```

AST · строки 8–19

```
9 Инициализирует — : ShaderPlatform(InShaderPlatform) , bMustAddAllContexts(bInMustAddAllContexts)
13 Вызывает check(InNumBins >= 2)
15 Вызывает LoadBalancers.SetNum(InNumBins)
16 Вызывает BatchInds.SetNum(InNumBins)
17 Вызывает TotalBatches.SetNumZeroed(InNumBins)
18 Вызывает TotalItems.SetNumZeroed(InNumBins)
```

<a id="sym-1532063"></a>

## FInstanceCullingMergedContext::GetLoadBalancerIndex

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.cpp, строка 21 · function

```
int32 FInstanceCullingMergedContext::GetLoadBalancerIndex(EBatchProcessingMode Mode,const FBatchItem & BatchItem)
```

AST · строки 21–28

```
23 Объявляет — int32 BinIndex = (Mode == EBatchProcessingMode::UnCulled) ? 0 : BatchItem.GenericBinIndex;
25 Вызывает check(BinIndex >= 0 && BinIndex < LoadBalancers.Num())
27 Возвращает BinIndex
```

<a id="sym-1532064"></a>

## FInstanceCullingMergedContext::MergeBatches

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.cpp, строка 30 · function

```
void FInstanceCullingMergedContext::MergeBatches()
```

AST · строки 30–160

```
32 Перебор — for (FBatchItem& AsyncBatchItem : AsyncBatches)
34   Вызывает AsyncBatchItem.Context->WaitForSetupTask()
35   Вызывает check(AsyncBatchItem.Context->DynamicInstanceIdOffset >= 0)
36   Вызывает check(AsyncBatchItem.Context->DynamicInstanceIdNum >= 0)
38   Вызывает AddBatchItem(AsyncBatchItem)
40 Вызывает AsyncBatches.Reset()
42 Цикл — for (uint32 BinIndex = 0U; BinIndex < uint32(LoadBalancers.Num()); ++BinIndex)
44   Вызывает LoadBalancers[BinIndex].ReserveStorage(TotalBatches[BinIndex], TotalItems[BinIndex])
47 Вызывает IndirectArgs.Empty(TotalIndirectArgs)
48 Вызывает DrawCommandDescs.Empty(TotalIndirectArgs)
49 Вызывает InstanceIdOffsets.Empty(TotalIndirectArgs)
50 Вызывает PayloadData.Empty(TotalPayloads)
51 Вызывает ViewIds.Empty(TotalViewIds)
52 Вызывает DrawCommandCompactionData.Empty(TotalCompactionDrawCommands)
53 Вызывает CompactionBlockDataIndices.Empty(TotalCompactionBlocks)
55 Вызывает BatchInfos.Reserve(Batches.Num())
56 Объявляет — uint32 InstanceIdBufferOffset = 0U;
57 Объявляет — uint32 InstanceDataByteOffset = 0U;
58 Объявляет — uint32 TempCompactionInstanceOffset = 0U;
61 Цикл — for (int32 BatchIndex = 0; BatchIndex < Batches.Num(); ++BatchIndex)
63   Объявляет — const FBatchItem& BatchItem = Batches[BatchIndex];
64   Объявляет — const FInstanceCullingContext& InstanceCullingContext = *BatchItem.Context;
67   Вызывает check(InstanceCullingContext.HasCullingCommands())
69   Объявляет — int32 BatchInfoIndex = BatchInfos.Num();
70   Объявляет — FContextBatchInfoPacked& BatchInfo = BatchInfos.AddDefaulted_GetRef();
72   Записывает в BatchInfo.IndirectArgsOffset значение IndirectArgs.Num()
74   Вызывает check(InstanceCullingContext.DrawCommandDescs.Num() == InstanceCullingContext.IndirectArgs.Num())
75   Вызывает IndirectArgs.Append(InstanceCullingContext.IndirectArgs)
76   Вызывает DrawCommandDescs.Append(InstanceCullingContext.DrawCommandDescs)
78   Записывает в BatchInfo.PayloadDataOffset значение PayloadData.Num()
79   Вызывает PayloadData.Append(InstanceCullingContext.PayloadData)
81   Вызывает check(InstanceCullingContext.InstanceIdOffsets.Num() == InstanceCullingContext.IndirectArgs.Num())
82   Вызывает InstanceIdOffsets.AddDefaulted(InstanceCullingContext.InstanceIdOffsets.Num())
85   Цикл — for (int32 Index = 0; Index < InstanceCullingContext.InstanceIdOffsets.Num(); ++Index)
87     Записывает в InstanceIdOffsets[BatchInfo.IndirectArgsOffset + Index] значение InstanceCullingContext.InstanceIdOffsets[Index] + InstanceIdBufferOffset
90   Записывает в BatchInfo.ViewIdsOffset значение ViewIds.Num()
91   Записывает в BatchInfo.NumViewIds_Flags значение uint32(InstanceCullingContext.ViewIds.Num()) << INSTANCE_CULLING_FLAGS_BITS
92   Если (InstanceCullingContext.PrevHZB.IsValid())
94     Обновляет BatchInfo.NumViewIds_Flags операцией |= с INSTANCE_CULLING_FLAGS_ALLOW_OCCLUSION_CULLING
96   Если (EnumHasAnyFlags(InstanceCullingContext.Flags, EInstanceCullingFlags::DrawOnlySelected))
98     Обновляет BatchInfo.NumViewIds_Flags операцией |= с INSTANCE_CULLING_FLAGS_DRAW_ONLY_SELECTED
100   Вызывает ViewIds.Append(InstanceCullingContext.ViewIds)
102   Вызывает check(InstanceCullingContext.DynamicInstanceIdOffset >= 0)
103   Вызывает check(InstanceCullingContext.DynamicInstanceIdNum >= 0)
105   Записывает в BatchInfo.DynamicInstanceIdOffset значение InstanceCullingContext.DynamicInstanceIdOffset
106   Записывает в BatchInfo.DynamicInstanceIdMax значение InstanceCullingContext.DynamicInstanceIdOffset + InstanceCullingContext.DynamicInstanceIdNum
108   Цикл — for (uint32 Mode = 0U; Mode < uint32(EBatchProcessingMode::Num); ++Mode)
110     Объявляет — int32 BinIndex = GetLoadBalancerIndex(static_cast<EBatchProcessingMode>(Mode), BatchItem);
112     Объявляет — int32 StartIndex = BatchInds[BinIndex].Num();
113     Объявляет — TInstanceCullingLoadBalancer<SceneRenderingAllocator>* MergedLoadBalancer = &LoadBalancers[BinIndex];
115     Записывает в BatchInfo.ItemDataOffset[Mode] значение MergedLoadBalancer->GetItems().Num()
116     Объявляет — FInstanceProcessingGPULoadBalancer* LoadBalancer = InstanceCullingContext.LoadBalancers[Mode];
117     Вызывает LoadBalancer->FinalizeBatches()
120     Вызывает check(EBatchProcessingMode(Mode) != EBatchProcessingMode::UnCulled || LoadBalancer->HasSingleInstanceItemsOnly())
122     Вызывает BatchInds[BinIndex].AddDefaulted(LoadBalancer->GetBatches().Num())
124     Вызывает MergedLoadBalancer->AppendData(*LoadBalancer)
125     Цикл — for (int32 Index = StartIndex; Index < BatchInds[BinIndex].Num(); ++Index)
127       Записывает в BatchInds[BinIndex][Index] значение BatchInfoIndex
130   Объявляет — const uint32 BatchTotalInstances = InstanceCullingContext.TotalInstances * InstanceCullingContext.ViewIds.Num();
131   Объявляет — const uint32 BatchTotalDraws = InstanceCullingContext.InstanceIdOffsets.Num();
133   Объявляет — FInstanceCullingDrawParams& Result = *BatchItem.Result;
134   Записывает в Result.InstanceDataByteOffset значение InstanceDataByteOffset
135   Записывает в Result.IndirectArgsByteOffset значение BatchInfo.IndirectArgsOffset * FInstanceCullingContext::IndirectArgsNumWords * sizeof(uint32)
137   Записывает в BatchInfo.InstanceDataWriteOffset значение InstanceIdBufferOffset
140   Записывает в BatchInfo.CompactionDataOffset значение DrawCommandCompactionData.Num()
141   Объявляет — const uint32 CompactionBlockOffset = CompactionBlockDataIndices.Num();
142   Перебор — for (auto CompactionData : InstanceCullingContext.DrawCommandCompactionData)
144     Обновляет CompactionData.BlockOffset операцией += с CompactionBlockOffset
145     Обновляет CompactionData.IndirectArgsIndex операцией += с BatchInfo.IndirectArgsOffset
146     Обновляет CompactionData.SrcInstanceIdOffset операцией += с TempCompactionInstanceOffset
147     Обновляет CompactionData.DestInstanceIdOffset операцией += с InstanceIdBufferOffset
148     Вызывает DrawCommandCompactionData.Add(CompactionData)
150   Перебор — for (uint32 CompactionDataIndex : InstanceCullingContext.CompactionBlockDataIndices)
152     Вызывает CompactionBlockDataIndices.Add(CompactionDataIndex + BatchInfo.CompactionDataOffset)
154   Обновляет TempCompactionInstanceOffset операцией += с InstanceCullingContext.NumCompactionInstances
157   Обновляет InstanceIdBufferOffset операцией += с InstanceCullingContext.GetInstanceIdNumElements()
158   Обновляет InstanceDataByteOffset операцией += с InstanceCullingContext.StepInstanceDataOffsetBytes(BatchTotalDraws)
```

<a id="sym-1532065"></a>

## FInstanceCullingMergedContext::AddBatch

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.cpp, строка 162 · function

```
void FInstanceCullingMergedContext::AddBatch(FRDGBuilder & GraphBuilder,FInstanceCullingContext * Context,FInstanceCullingDrawParams * InstanceCullingDrawParams)
```

AST · строки 162–189

```
164 Вызывает checkfSlow(Batches.FindByPredicate([InstanceCullingDrawParams](const FBatchItem& Item) { return Item.Result == InstanceCullingDrawParams; }) == nullptr, TEXT("Output draw paramters registered twice."))
166 Объявляет — const bool bOcclusionCullInstances = Context->PrevHZB.IsValid() && FInstanceCullingContext::IsOcclusionCullingEnabled();
170 Объявляет — int32 BinIndex = 1;
171 Если (bOcclusionCullInstances)
173   Записывает в BinIndex значение Context->InstanceCullingManager->GetBinIndex(EBatchProcessingMode::Generic, Context->PrevHZB)
176   Вызывает check(BinIndex > 0)
179 Если (Context->SyncPrerequisitesFunc)
181   Вызывает AsyncBatches.Add(FBatchItem{ Context, InstanceCullingDrawParams, BinIndex })
184 Иначе
186   Вызывает AddBatchItem(FBatchItem{ Context, InstanceCullingDrawParams, BinIndex })
```

<a id="sym-1532066"></a>

## FInstanceCullingMergedContext::AddBatch::__anon7bc7f0c70102

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.cpp, строка 164 · function

```
FInstanceCullingMergedContext::AddBatch::__anon7bc7f0c70102(const FBatchItem& Item)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [InstanceCullingDrawParams]
164 Возвращает Item.Result == InstanceCullingDrawParams
```

<a id="sym-1532067"></a>

## FInstanceCullingMergedContext::AddBatchItem

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.cpp, строка 191 · function

```
void FInstanceCullingMergedContext::AddBatchItem(const FBatchItem & BatchItem)
```

AST с фрагментами · строки 191–230

```
193 Объявляет — const FInstanceCullingContext* Context = BatchItem.Context;
194 Если (Context->HasCullingCommands())
196   Вызывает Batches.Add(BatchItem)
199   Цикл — for (uint32 Mode = 0U; Mode < uint32(EBatchProcessingMode::Num); ++Mode)
201     Вызывает Context->LoadBalancers[Mode]->FinalizeBatches()
203     Объявляет — int32 BinIndex = GetLoadBalancerIndex(static_cast<EBatchProcessingMode>(Mode), BatchItem);
205     Обновляет TotalBatches[BinIndex] операцией += с Context->LoadBalancers[Mode]->GetBatches().Max()
206     Обновляет TotalItems[BinIndex] операцией += с Context->LoadBalancers[Mode]->GetItems().Max()
208   Ветка препроцессора — #if DO_CHECK
209     Перебор — for (int32 ViewId : Context->ViewIds)
211       Вызывает checkf(NumCullingViews < 0 || ViewId < NumCullingViews, TEXT("Attempting to defer a culling context that references a view that has not been uploaded yet."))
215   Обновляет TotalIndirectArgs операцией += с Context->IndirectArgs.Num()
216   Обновляет TotalPayloads операцией += с Context->PayloadData.Num()
217   Обновляет TotalViewIds операцией += с Context->ViewIds.Num()
218   Обновляет InstanceIdBufferElements операцией += с Context->GetInstanceIdNumElements()
219   Обновляет TotalInstances операцией += с Context->TotalInstances
220   Обновляет TotalCompactionDrawCommands операцией += с Context->DrawCommandCompactionData.Num()
221   Обновляет TotalCompactionBlocks операцией += с Context->CompactionBlockDataIndices.Num()
222   Обновляет TotalCompactionInstances операцией += с Context->NumCompactionInstances
224 Ветка препроцессора — #if DO_CHECK
225   Операция — else { check(!bMustAddAllContexts); }
```

<a id="sym-1532068"></a>

## FInstanceCullingMergedContext::FInstanceCullingMergedContext

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.h, строка 12 · prototype

```
FInstanceCullingMergedContext::FInstanceCullingMergedContext(EShaderPlatform InShaderPlatform,bool bInMustAddAllContexts=false,int32 InNumBins=2)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532062)

<a id="sym-1532069"></a>

## FInstanceCullingMergedContext::MergeBatches

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.h, строка 83 · prototype

```
void FInstanceCullingMergedContext::MergeBatches()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532064)

Комментарий исходника

```
Merge the queued batches and populate the derived data.
```

<a id="sym-1532070"></a>

## FInstanceCullingMergedContext::AddBatch

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.h, строка 86 · prototype

```
void FInstanceCullingMergedContext::AddBatch(FRDGBuilder & GraphBuilder,FInstanceCullingContext * Context,FInstanceCullingDrawParams * InstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532065)

<a id="sym-1532071"></a>

## FInstanceCullingMergedContext::AddBatchItem

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.h, строка 89 · prototype

```
void FInstanceCullingMergedContext::AddBatchItem(const FBatchItem & BatchItem)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532067)

<a id="sym-1532072"></a>

## FInstanceCullingMergedContext::GetLoadBalancerIndex

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingMergedContext.h, строка 91 · prototype

```
int32 FInstanceCullingMergedContext::GetLoadBalancerIndex(EBatchProcessingMode Mode,const FBatchItem & BatchItem)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532063)

<a id="sym-1532073"></a>

## __anone44869b30111::GetPreferredVisibilityMaskFormat

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 48 · function

```
EPixelFormat __anone44869b30111::GetPreferredVisibilityMaskFormat()
```

AST · строки 48–66

```
50 Объявляет — EPixelFormat PossibleFormats[] = { PF_R8_UINT, // may be available if typed UAV load/store is supported on current hardware PF_R32_UINT, // guaranteed to be supported };
56 Перебор — for (EPixelFormat Format : PossibleFormats)
58   Объявляет — EPixelFormatCapabilities Capabilities = GPixelFormats[Format].Capabilities;
59   Если (EnumHasAllFlags(Capabilities, EPixelFormatCapabilities::TypedUAVLoad | EPixelFormatCapabilities::TypedUAVStore))
61     Возвращает Format
65 Возвращает PF_Unknown
```

<a id="sym-1532074"></a>

## FInstanceCullingOcclusionQueryCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 75 · prototype

```
FInstanceCullingOcclusionQueryCS::DECLARE_GLOBAL_SHADER(FInstanceCullingOcclusionQueryCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532075"></a>

## FInstanceCullingOcclusionQueryCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 76 · prototype

```
FInstanceCullingOcclusionQueryCS::SHADER_USE_PARAMETER_STRUCT(FInstanceCullingOcclusionQueryCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532076"></a>

## FInstanceCullingOcclusionQueryCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 84 · function

```
bool FInstanceCullingOcclusionQueryCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs(Parameters.Platform)
```

<a id="sym-1532077"></a>

## FInstanceCullingOcclusionQueryCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 91 · function

```
void FInstanceCullingOcclusionQueryCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 91–105

```
93 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
94 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
97 Если (PermutationVector.Get<FUseLoadBalancerDim>())
99   Вызывает FInstanceProcessingGPULoadBalancer::SetShaderDefines(OutEnvironment)
102 Вызывает OutEnvironment.SetDefine(TEXT("USE_GLOBAL_GPU_SCENE_DATA"), 1)
103 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
104 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_PER_GROUP_DEFAULT"), NumThreadsPerGroup)
```

<a id="sym-1532078"></a>

## FInstanceCullingOcclusionQueryVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 126 · prototype

```
FInstanceCullingOcclusionQueryVS::DECLARE_GLOBAL_SHADER(FInstanceCullingOcclusionQueryVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532079"></a>

## FInstanceCullingOcclusionQueryVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 127 · prototype

```
FInstanceCullingOcclusionQueryVS::SHADER_USE_PARAMETER_STRUCT(FInstanceCullingOcclusionQueryVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532080"></a>

## FInstanceCullingOcclusionQueryVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 134 · function

```
bool FInstanceCullingOcclusionQueryVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs(Parameters.Platform)
```

<a id="sym-1532081"></a>

## FInstanceCullingOcclusionQueryVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 139 · function

```
void FInstanceCullingOcclusionQueryVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 139–144

```
141 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
142 Вызывает OutEnvironment.SetDefine(TEXT("USE_GLOBAL_GPU_SCENE_DATA"), 1)
143 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
```

<a id="sym-1532082"></a>

## FInstanceCullingOcclusionQueryPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 160 · prototype

```
FInstanceCullingOcclusionQueryPS::DECLARE_GLOBAL_SHADER(FInstanceCullingOcclusionQueryPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532083"></a>

## FInstanceCullingOcclusionQueryPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 161 · prototype

```
FInstanceCullingOcclusionQueryPS::SHADER_USE_PARAMETER_STRUCT(FInstanceCullingOcclusionQueryPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532084"></a>

## FInstanceCullingOcclusionQueryPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 164 · function

```
bool FInstanceCullingOcclusionQueryPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs(Parameters.Platform)
```

<a id="sym-1532085"></a>

## FInstanceCullingOcclusionQueryPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 169 · function

```
void FInstanceCullingOcclusionQueryPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-1532086"></a>

## FInstanceCullingOcclusionQueryBox::~FInstanceCullingOcclusionQueryBox

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 195 · function

```
FInstanceCullingOcclusionQueryBox::~FInstanceCullingOcclusionQueryBox()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1532087"></a>

## FInstanceCullingOcclusionQueryBox::InitRHI

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 197 · function

```
void FInstanceCullingOcclusionQueryBox::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 197–233

```
199 Объявляет — static const uint16 BoxIndexBufferData[] = { // Tri list 0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 1, 4, 7, 1, 7, 2, 5, 0, 3, 5, 3, 6, 5, 4, 1, 5, 1, 0, 3, 2, 7, 3, 7, 6, // Line list 0, 1, 0, 3, 0, 5, 7, 2, 7, 6, 7, 4, 3, 2, 1, 2, 3, 6, 5, 6, 5, 4, 1, 4 };
215 Объявляет — static const FVector3f BoxVertexBufferData[] = { FVector3f(-1.0f, +1.0f, +1.0f), FVector3f(+1.0f, +1.0f, +1.0f), FVector3f(+1.0f, -1.0f, +1.0f), FVector3f(-1.0f, -1.0f, +1.0f), FVector3f(+1.0f, +1.0f, -1.0f), FVector3f(-1.0f, +1.0f, -1.0f), FVector3f(-1.0f, -1.0f, -1.0f), FVector3f(+1.0f, -1.0f, -1.0f), };
227 Записывает в IndexBuffer значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FInstanceCullingOcclusionQueryBox_IndexBuffer"), MakeConstArrayView(BoxIndexBufferData))
228 Записывает в VertexBuffer значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FInstanceCullingOcclusionQueryBox_VertexBuffer"), MakeConstArrayView(BoxVertexBufferData))
230 Объявляет — FVertexDeclarationElementList VertexDeclarationElements;
231 Вызывает VertexDeclarationElements.Add(FVertexElement(0, 0, VET_Float3, 0, 12))
232 Записывает в VertexDeclaration значение PipelineStateCache::GetOrCreateVertexDeclaration(VertexDeclarationElements)
```

<a id="sym-1532088"></a>

## FInstanceCullingOcclusionQueryBox::ReleaseRHI

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 235 · function

```
void FInstanceCullingOcclusionQueryBox::ReleaseRHI()
```

AST · строки 235–240

```
237 Вызывает IndexBuffer.SafeRelease()
238 Вызывает VertexBuffer.SafeRelease()
239 Вызывает VertexDeclaration.SafeRelease()
```

<a id="sym-1532089"></a>

## RenderInstanceOcclusionCulling

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 245 · function

```
void RenderInstanceOcclusionCulling(FRHICommandList & RHICmdList,FViewInfo & View,FOcclusionInstanceCullingParameters * PassParameters,bool bMultiView)
```

AST · строки 245–285

```
251 Объявляет — FInstanceCullingOcclusionQueryVS::FPermutationDomain VSPermutationVector;
252 Вызывает VSPermutationVector.Set<FInstanceCullingOcclusionQueryVS::FMultiView>(bMultiView)
253 Объявляет — TShaderMapRef<FInstanceCullingOcclusionQueryVS> VertexShader(View.ShaderMap, VSPermutationVector);
255 Объявляет — TShaderMapRef<FInstanceCullingOcclusionQueryPS> PixelShader(View.ShaderMap);
257 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
258 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
260 Объявляет — FIntVector4 ViewRect = FIntVector4(View.ViewRect.Min.X, View.ViewRect.Min.Y, View.ViewRect.Max.X, View.ViewRect.Max.Y);
261 Вызывает RHICmdList.SetViewport(ViewRect.X, ViewRect.Y, 0.0f, ViewRect.Z, ViewRect.W, 1.0f)
263 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GInstanceCullingOcclusionQueryBox.VertexDeclaration
264 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
265 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
266 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
267 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
268 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI()
269 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
271 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
273 Вызывает ClearUnusedGraphResources(VertexShader, &PassParameters->VS)
274 Вызывает ClearUnusedGraphResources(PixelShader, &PassParameters->PS)
276 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
277 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
279 Вызывает RHICmdList.SetStreamSource(0, GInstanceCullingOcclusionQueryBox.VertexBuffer, 0)
281 Объявляет — FRDGBufferRef IndirectArgsBuffer = PassParameters->VS.IndirectDrawArgsBuffer;
282 Вызывает IndirectArgsBuffer->MarkResourceAsUsed()
284 Вызывает RHICmdList.DrawIndexedPrimitiveIndirect(GInstanceCullingOcclusionQueryBox.IndexBuffer, IndirectArgsBuffer->GetRHI(), 0)
```

<a id="sym-1532090"></a>

## FInstanceCullingOcclusionQueryDeferredContext::FInstanceCullingOcclusionQueryDeferredContext

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 294 · function

```
FInstanceCullingOcclusionQueryDeferredContext::FInstanceCullingOcclusionQueryDeferredContext(const FViewInfo * InView,int32 InNumGPUSceneInstances,EMeshPass::Type InMeshPass,FInstanceCullingContext * InInstanceCullingContext)
```

AST · строки 294–300

```
295 Инициализирует — : View(InView) , NumGPUSceneInstances(InNumGPUSceneInstances) , MeshPass(InMeshPass) , InstanceCullingContext(InInstanceCullingContext)
299 Пустое тело функции.
```

<a id="sym-1532091"></a>

## FInstanceCullingOcclusionQueryDeferredContext::IsRelevantCommand

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 302 · function

```
bool FInstanceCullingOcclusionQueryDeferredContext::IsRelevantCommand(const FVisibleMeshDrawCommand & VisibleCommand)
```

AST · строки 302–321

```
307 Объявляет — const EMeshDrawCommandCullingPayloadFlags Flags = VisibleCommand.CullingPayloadFlags;
308 Объявляет — const bool bCompatibleFlags = Flags == EMeshDrawCommandCullingPayloadFlags::Default || Flags == EMeshDrawCommandCullingPayloadFlags::MinScreenSizeCull;
312 Объявляет — const bool bSupportsGPUSceneInstancing = EnumHasAnyFlags(VisibleCommand.Flags, EFVisibleMeshDrawCommandFlags::HasPrimitiveIdStreamIndex);
317 Возвращает bCompatibleFlags && bSupportsGPUSceneInstancing && VisibleCommand.PrimitiveIdInfo.InstanceSceneDataOffset != INDEX_NONE && VisibleCommand.NumRuns == 0
```

<a id="sym-1532092"></a>

## FInstanceCullingOcclusionQueryDeferredContext::GetCommandNumInstances

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 323 · function

```
uint32 FInstanceCullingOcclusionQueryDeferredContext::GetCommandNumInstances(const FVisibleMeshDrawCommand & VisibleMeshDrawCommand,const FScene * Scene)
```

AST · строки 323–333

```
325 Объявляет — const bool bFetchInstanceCountFromScene = EnumHasAnyFlags(VisibleMeshDrawCommand.Flags, EFVisibleMeshDrawCommandFlags::FetchInstanceCountFromScene);
326 Если (bFetchInstanceCountFromScene)
328   Вызывает check(Scene != nullptr)
329   Вызывает check(!VisibleMeshDrawCommand.PrimitiveIdInfo.bIsDynamicPrimitive)
330   Возвращает uint32(Scene->Primitives[VisibleMeshDrawCommand.PrimitiveIdInfo.ScenePrimitiveId]->GetNumInstanceSceneDataEntries())
332 Возвращает VisibleMeshDrawCommand.MeshDrawCommand->NumInstances
```

<a id="sym-1532093"></a>

## FInstanceCullingOcclusionQueryDeferredContext::Execute

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 335 · function

```
void FInstanceCullingOcclusionQueryDeferredContext::Execute()
```

AST с фрагментами · строки 335–410

```
337 Если (bFunctionExecuted)
339   Завершает вызов без значения
342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInstanceCullingOcclusionQueryDeferredContext::Execute)
344 Записывает в bFunctionExecuted значение true
346 Если (!View->ParallelMeshDrawCommandPasses[MeshPass])
348   Завершает вызов без значения
351 Объявляет — FParallelMeshDrawCommandPass& MeshDrawCommandPass = *View->ParallelMeshDrawCommandPasses[MeshPass];
355 Вызывает MeshDrawCommandPass.WaitForSetupTask()
357 Если (InstanceCullingContext != nullptr)
359   Записывает в InstanceProcessingGPULoadBalancer значение InstanceCullingContext->LoadBalancers[int(EBatchProcessingMode::Generic)]
360   Записывает в bValid значение (InstanceProcessingGPULoadBalancer != nullptr)
361   Объявляет — static FInstanceProcessingGPULoadBalancer Dummy;
363   Если (!bValid)
365     Записывает в InstanceProcessingGPULoadBalancer значение &Dummy
369   Записывает в AlignedNumInstances значение FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup
370   Вызывает VisibleInstanceIds.SetNumZeroed(AlignedNumInstances)
371   Вызывает InstanceProcessingGPULoadBalancer->FinalizeBatches()
372   Объявляет — FIntVector LoadBalancerNumThreadGroups = InstanceProcessingGPULoadBalancer->GetWrappedCsGroupCount();
374   Записывает в AlignedNumInstances значение LoadBalancerNumThreadGroups.X * LoadBalancerNumThreadGroups.Y * LoadBalancerNumThreadGroups.Z * FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup
376   Завершает вызов без значения
379 Объявляет — const FMeshCommandOneFrameArray& VisibleMeshDrawCommands = MeshDrawCommandPass.GetMeshDrawCommands();
381 Объявляет — const FScene *Scene = View->Family->Scene->GetRenderScene();
383 Записывает в NumInstances значение CountVisibleInstances(VisibleMeshDrawCommands, Scene)
385 Записывает в NumThreadGroups значение FComputeShaderUtils::GetGroupCount(NumInstances, FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup)
387 Объявляет — const int32 MaxSupportedInstances = GRHIGlobals.MaxDispatchThreadGroupsPerDimension.X * FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup;
388 Если (!ensureMsgf(NumThreadGroups.X * FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup <= MaxSupportedInstances, TEXT("Number of instances (%d) is greater than currently supported by FInstanceCullingOcclusionQueryRenderer (%d). ") TEXT("Per-instance occlusion queries will be disabled. ") TEXT("Increase FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup or implement wrapped group count support."), NumInstances, MaxSupportedInstances))
394   Завершает вызов без значения
398 Записывает в AlignedNumInstances значение NumThreadGroups.X * FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup
400 Если (AlignedNumInstances == 0)
402   Завершает вызов без значения
405 Объявляет — const uint32 DynamicPrimitiveInstanceOffset = View->DynamicPrimitiveCollector.GetInstanceSceneDataOffset();
407 Вызывает FillVisibleInstanceIds(VisibleMeshDrawCommands, DynamicPrimitiveInstanceOffset, Scene)
409 Записывает в bValid значение true
```

<a id="sym-1532094"></a>

## FInstanceCullingOcclusionQueryDeferredContext::CountVisibleInstances

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 412 · function

```
uint32 FInstanceCullingOcclusionQueryDeferredContext::CountVisibleInstances(const FMeshCommandOneFrameArray & VisibleMeshDrawCommands,const FScene * Scene) const
```

AST · строки 412–428

```
414 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInstanceCullingOcclusionQueryDeferredContext::CountVisibleInstances)
416 Объявляет — uint32 Result = 0;
418 Перебор — for (const FVisibleMeshDrawCommand& VisibleCommand : VisibleMeshDrawCommands)
420   Если (!IsRelevantCommand(VisibleCommand))
422     Переходит к следующей итерации — continue;
424   Обновляет Result операцией += с GetCommandNumInstances(VisibleCommand, Scene)
427 Возвращает Result
```

<a id="sym-1532095"></a>

## FInstanceCullingOcclusionQueryDeferredContext::FillVisibleInstanceIds

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 430 · function

```
void FInstanceCullingOcclusionQueryDeferredContext::FillVisibleInstanceIds(const FMeshCommandOneFrameArray & VisibleMeshDrawCommands,const uint32 DynamicPrimitiveInstanceOffset,const FScene * Scene)
```

AST · строки 430–475

```
432 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInstanceCullingOcclusionQueryDeferredContext::FillVisibleInstanceIds)
434 Вызывает check(AlignedNumInstances != 0)
437 Вызывает VisibleInstanceIds.SetNumUninitialized(AlignedNumInstances)
438 Объявляет — uint32* ResultData = VisibleInstanceIds.GetData();
439 Объявляет — uint32* ResultCursor = ResultData;
441 Перебор — for (const FVisibleMeshDrawCommand& VisibleCommand : VisibleMeshDrawCommands)
443   Если (!IsRelevantCommand(VisibleCommand))
445     Переходит к следующей итерации — continue;
447   Объявляет — uint32 CommandNumInstances = GetCommandNumInstances(VisibleCommand, Scene);
448   Если (CommandNumInstances == 0u)
450     Переходит к следующей итерации — continue;
453   Объявляет — uint32 InstanceBaseIndex = VisibleCommand.PrimitiveIdInfo.InstanceSceneDataOffset;
454   Если (VisibleCommand.PrimitiveIdInfo.bIsDynamicPrimitive)
456     Обновляет InstanceBaseIndex операцией += с DynamicPrimitiveInstanceOffset
459   Вызывает check(InstanceBaseIndex + CommandNumInstances <= uint32(NumGPUSceneInstances))
461   Цикл — for (uint32 i = 0; i < CommandNumInstances; ++i)
463     Записывает в *ResultCursor значение InstanceBaseIndex + i
464     Операция — ++ResultCursor
468 Цикл — for (int32 i = NumInstances; i < AlignedNumInstances; ++i)
470   Записывает в *ResultCursor значение 0
471   Операция — ++ResultCursor
474 Вызывает check(ResultCursor == ResultData + AlignedNumInstances)
```

<a id="sym-1532096"></a>

## FInstanceCullingOcclusionQueryDeferredContext::DeferredAlignedNumInstancesOutputCulling

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 477 · function

```
FRDGBufferNumElementsCallback FInstanceCullingOcclusionQueryDeferredContext::DeferredAlignedNumInstancesOutputCulling()
```

AST · строки 477–484

```
479 Возвращает [Context = this]() -> uint32 { Context->Execute(); return Context->AlignedNumInstances; }
```

<a id="sym-1532097"></a>

## FInstanceCullingOcclusionQueryDeferredContext::DeferredAlignedNumInstancesOutputCulling::__anone44869b30202

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 480 · function

```
uint32 FInstanceCullingOcclusionQueryDeferredContext::DeferredAlignedNumInstancesOutputCulling::__anone44869b30202()
```

Лямбда AST · строки 480–483

```
479 Захват лямбды — [Context = this]
481 Вызывает Context->Execute()
482 Возвращает Context->AlignedNumInstances
```

<a id="sym-1532098"></a>

## FInstanceCullingOcclusionQueryDeferredContext::DeferredNumInstanceIdData

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 486 · function

```
FRDGBufferNumElementsCallback FInstanceCullingOcclusionQueryDeferredContext::DeferredNumInstanceIdData()
```

AST · строки 486–493

```
488 Возвращает [Context = this]() -> uint32 { Context->Execute(); return Context->VisibleInstanceIds.Num(); }
```

<a id="sym-1532099"></a>

## FInstanceCullingOcclusionQueryDeferredContext::DeferredNumInstanceIdData::__anone44869b30302

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 489 · function

```
uint32 FInstanceCullingOcclusionQueryDeferredContext::DeferredNumInstanceIdData::__anone44869b30302()
```

Лямбда AST · строки 489–492

```
488 Захват лямбды — [Context = this]
490 Вызывает Context->Execute()
491 Возвращает Context->VisibleInstanceIds.Num()
```

<a id="sym-1532100"></a>

## FInstanceCullingOcclusionQueryDeferredContext::DeferredInstanceIdData

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 495 · function

```
FRDGBufferInitialDataCallback FInstanceCullingOcclusionQueryDeferredContext::DeferredInstanceIdData()
```

AST · строки 495–502

```
497 Возвращает [Context = this]() -> const void* { Context->Execute(); return Context->VisibleInstanceIds.GetData(); }
```

<a id="sym-1532101"></a>

## FInstanceCullingOcclusionQueryDeferredContext::DeferredInstanceIdData::__anone44869b30402

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 498 · function

```
const void * FInstanceCullingOcclusionQueryDeferredContext::DeferredInstanceIdData::__anone44869b30402()
```

Лямбда AST · строки 498–501

```
497 Захват лямбды — [Context = this]
499 Вызывает Context->Execute()
500 Возвращает Context->VisibleInstanceIds.GetData()
```

<a id="sym-1532102"></a>

## FInstanceCullingOcclusionQueryDeferredContext::DeferredInstanceIdDataSize

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 504 · function

```
FRDGBufferInitialDataSizeCallback FInstanceCullingOcclusionQueryDeferredContext::DeferredInstanceIdDataSize()
```

AST · строки 504–511

```
506 Возвращает [Context = this]() -> uint64 { Context->Execute(); return Context->VisibleInstanceIds.Num() * Context->VisibleInstanceIds.GetTypeSize(); }
```

<a id="sym-1532103"></a>

## FInstanceCullingOcclusionQueryDeferredContext::DeferredInstanceIdDataSize::__anone44869b30502

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 507 · function

```
uint64 FInstanceCullingOcclusionQueryDeferredContext::DeferredInstanceIdDataSize::__anone44869b30502()
```

Лямбда AST · строки 507–510

```
506 Захват лямбды — [Context = this]
508 Вызывает Context->Execute()
509 Возвращает Context->VisibleInstanceIds.Num() * Context->VisibleInstanceIds.GetTypeSize()
```

<a id="sym-1532104"></a>

## CreateLoadBalancerGPUDataDeferred

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 531 · function

```
void CreateLoadBalancerGPUDataDeferred(FRDGBuilder & GraphBuilder,FInstanceCullingOcclusionQueryCS::FParameters * PassParameters,FInstanceCullingOcclusionQueryDeferredContext * DeferredContext)
```

AST · строки 531–548

```
533 Записывает в PassParameters->LoadBalancerParameters.BatchBuffer значение GraphBuilder.CreateSRV( CreateStructuredBuffer(GraphBuilder, TEXT("InstanceCullingLoadBalancer.Batches"), [DeferredContext]() -> const TArray<FInstanceCullingLoadBalancerBase::FPackedBatch>& { DeferredContext->Execute(); return DeferredContext->InstanceProcessingGPULoadBalancer->GetBatches(); }))
541 Записывает в PassParameters->LoadBalancerParameters.ItemBuffer значение GraphBuilder.CreateSRV( CreateStructuredBuffer(GraphBuilder, TEXT("InstanceCullingLoadBalancer.Items"), [DeferredContext]() -> const TArray<FInstanceCullingLoadBalancerBase::FPackedItem>& { DeferredContext->Execute(); return DeferredContext->InstanceProcessingGPULoadBalancer->GetItems(); }))
```

<a id="sym-1532105"></a>

## CreateLoadBalancerGPUDataDeferred::__anone44869b30602

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 536 · function

```
const TArray<FInstanceCullingLoadBalancerBase::FPackedBatch> & CreateLoadBalancerGPUDataDeferred::__anone44869b30602()
```

Лямбда AST · строки 536–539

```
534 Захват лямбды — [DeferredContext]
537 Вызывает DeferredContext->Execute()
538 Возвращает DeferredContext->InstanceProcessingGPULoadBalancer->GetBatches()
```

<a id="sym-1532106"></a>

## CreateLoadBalancerGPUDataDeferred::__anone44869b30702

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 544 · function

```
const TArray<FInstanceCullingLoadBalancerBase::FPackedItem> & CreateLoadBalancerGPUDataDeferred::__anone44869b30702()
```

Лямбда AST · строки 544–547

```
542 Захват лямбды — [DeferredContext]
545 Вызывает DeferredContext->Execute()
546 Возвращает DeferredContext->InstanceProcessingGPULoadBalancer->GetItems()
```

<a id="sym-1532107"></a>

## FInstanceCullingOcclusionQueryRenderer::Render

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 550 · function

```
uint32 FInstanceCullingOcclusionQueryRenderer::Render(FRDGBuilder & GraphBuilder,FGPUScene & GPUScene,FViewInfo & View)
```

AST · строки 550–752

```
555 Если (!IsCompatibleWithView(View))
557   Возвращает 0
560 Объявляет — const uint32 ViewMask = FindOrAddViewSlot(View);
562 Если (ViewMask == 0)
565   Возвращает 0
568 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInstanceCullingOcclusionQueryRenderer::Render)
571 Объявляет — const bool bMultiView = CurrentRenderedViewIDs.Num() > 1;
573 Объявляет — const int32 NumGPUSceneInstances = GPUScene.GetNumInstances();
575 Объявляет — FInstanceCullingContext* InstanceCullingContext = nullptr;
576 Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::BasePass]; Pass && GInstanceCullingUseLoadBalancer > 0)
579   Записывает в InstanceCullingContext значение Pass->GetInstanceCullingContext()
582 Объявляет — FInstanceCullingOcclusionQueryDeferredContext* DeferredContext = GraphBuilder.AllocObject<FInstanceCullingOcclusionQueryDeferredContext>(&View, NumGPUSceneInstances, EMeshPass::BasePass, InstanceCullingContext);
585 Объявляет — FRDGTextureRef DepthTexture = View.GetSceneTextures().Depth.Target;
587 Вызывает checkf(DepthTexture && IsHZBValid(View, EHZBType::FurthestHZB), TEXT("Occlusion query instance culling pass requires scene depth texture and HZB. See FInstanceCullingOcclusionQueryRenderer::IsCompatibleWithView()"))
590 Объявляет — const FGPUSceneResourceParameters GPUSceneParameters = GPUScene.GetShaderParameters(GraphBuilder);
592 Объявляет — const FIntPoint ViewRectSize = View.ViewRect.Size();
594 Объявляет — EPixelFormat VisibilityMaskFormat = GetPreferredVisibilityMaskFormat();
595 Объявляет — int32 VisibilityMaskStride = GPixelFormats[VisibilityMaskFormat].BlockBytes;
598 Если (!CurrentInstanceOcclusionQueryBuffer)
600   Объявляет — const int32 AlignedNumGPUSceneInstances = FMath::DivideAndRoundUp(NumGPUSceneInstances, FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup) * FInstanceCullingOcclusionQueryCS::NumThreadsPerGroup;
604   Записывает в CurrentInstanceOcclusionQueryBuffer значение GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateBufferDesc(VisibilityMaskStride, AlignedNumGPUSceneInstances), TEXT("FInstanceCullingOcclusionQueryRenderer_VisibleInstanceMask"))
608   Записывает в InstanceOcclusionQueryBufferFormat значение VisibilityMaskFormat
610   Записывает в AllocatedNumInstances значение NumGPUSceneInstances
613   Объявляет — FRDGBufferUAVRef UAV = GraphBuilder.CreateUAV(CurrentInstanceOcclusionQueryBuffer, PF_R32G32B32A32_UINT);
614   Вызывает AddClearUAVPass(GraphBuilder, UAV, 0xFFFFFFFF)
617 Вызывает checkf(uint32(NumGPUSceneInstances) == AllocatedNumInstances, TEXT("Number of instances in GPUScene is not expected change to during the frame"))
619 Объявляет — FRDGBufferRef VisibleInstanceMaskBuffer = CurrentInstanceOcclusionQueryBuffer;
620 Объявляет — FRDGBufferUAVRef VisibilityMaskUAV = GraphBuilder.CreateUAV(VisibleInstanceMaskBuffer, VisibilityMaskFormat);
622 Объявляет — FRDGBufferRef IndirectArgsBuffer = GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateIndirectDesc<FRHIDrawIndexedIndirectParameters>(1), TEXT("FInstanceCullingOcclusionQueryRenderer_IndirectArgsBuffer"));
625 Объявляет — FRDGBufferUAVRef IndirectArgsUAV = GraphBuilder.CreateUAV(IndirectArgsBuffer, PF_R32_UINT);
628 Объявляет — FRDGBufferRef SetupInstanceIdBuffer;
631 Если (InstanceCullingContext == nullptr)
633   Записывает в SetupInstanceIdBuffer значение GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), 1 /*real size is provided via callback later*/), TEXT("FInstanceCullingOcclusionQueryRenderer_SetupInstanceIdBuffer"), DeferredContext->DeferredNumInstanceIdData())
637   Вызывает GraphBuilder.QueueBufferUpload(SetupInstanceIdBuffer, DeferredContext->DeferredInstanceIdData(), DeferredContext->DeferredInstanceIdDataSize())
641 Иначе
643   Записывает в SetupInstanceIdBuffer значение GSystemTextures.GetDefaultBuffer(GraphBuilder, 4)
646 Объявляет — FRDGBufferSRVRef SetupInstanceIdBufferSRV = GraphBuilder.CreateSRV(SetupInstanceIdBuffer, PF_R32_UINT);
649 Объявляет — FRDGBufferRef InstanceIdBuffer = GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), 1 /*real size is provided via callback later*/), TEXT("FInstanceCullingOcclusionQueryRenderer_InstanceIdBuffer"), DeferredContext->DeferredAlignedNumInstancesOutputCulling());
654 Объявляет — FRDGBufferUAVRef InstanceIdUAV = GraphBuilder.CreateUAV(InstanceIdBuffer, PF_R32_UINT);
655 Объявляет — FRDGBufferSRVRef InstanceIdSRV = GraphBuilder.CreateSRV(InstanceIdBuffer, PF_R32_UINT);
657 Вызывает AddClearUAVPass(GraphBuilder, IndirectArgsUAV, 0)
661 Объявляет — FInstanceCullingOcclusionQueryCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FInstanceCullingOcclusionQueryCS::FParameters>();
664 Объявляет — bool bUseGPULoadBalancer = false;
665 Если (InstanceCullingContext != nullptr)
667   Вызывает CreateLoadBalancerGPUDataDeferred(GraphBuilder, PassParameters, DeferredContext)
668   Записывает в bUseGPULoadBalancer значение true
671 Записывает в PassParameters->OutIndirectArgsBuffer значение IndirectArgsUAV
672 Записывает в PassParameters->OutInstanceIdBuffer значение InstanceIdUAV
673 Записывает в PassParameters->RWVisibilityMask значение VisibilityMaskUAV
674 Записывает в PassParameters->View значение View.ViewUniformBuffer
675 Записывает в PassParameters->HZBParameters значение GetHZBParameters(GraphBuilder, View, EHZBType::FurthestHZB)
676 Записывает в PassParameters->OcclusionSlop значение OCCLUSION_SLOP
677 Записывает в PassParameters->GPUSceneParameters значение GPUSceneParameters
678 Записывает в PassParameters->NumInstances значение 0
679 Записывает в PassParameters->InstanceIdBuffer значение SetupInstanceIdBufferSRV
680 Записывает в PassParameters->ViewMask значение ViewMask
682 Объявляет — FInstanceCullingOcclusionQueryCS::FPermutationDomain CSPermutationVector;
683 Вызывает CSPermutationVector.Set<FInstanceCullingOcclusionQueryCS::FMultiView>(bMultiView)
684 Вызывает CSPermutationVector.Set<FInstanceCullingOcclusionQueryCS::FUseLoadBalancerDim>(bUseGPULoadBalancer)
685 Объявляет — TShaderMapRef<FInstanceCullingOcclusionQueryCS> ComputeShader(View.ShaderMap, CSPermutationVector);
687 Вызывает ClearUnusedGraphResources(ComputeShader, PassParameters)
689 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("InstanceCullingOcclusionQueryRenderer_Setup"), PassParameters, ERDGPassFlags::Compute, [PassParameters, DeferredContext, ComputeShader](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { if (!DeferredContext->bValid) { return; } PassParameters->NumInstances = DeferredContext->NumInstances; FIntVector CullingNumThreadGroups(DeferredContext->NumThreadGroups); FInstanceProcessingGPULoadBalancer* DeferredContextInstanceProcessingGPULoadBalancer = DeferredContext->InstanceProcessingGPULoadBalancer; if (DeferredContextInstanceProcessingGPULoadBalancer) { PassParameters->LoadBalancerParameters.NumBatches = DeferredContextInstanceProcessingGPULoadBalancer->GetBatches().Num(); PassParameters->LoadBalancerParameters.NumItems = DeferredContextInstanceProcessingGPULoadBalancer->GetItems().Num(); CullingNumThreadGroups = DeferredContextInstanceProcessingGPULoadBalancer->GetWrappedCsGroupCount(); } FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, *PassParameters, CullingNumThreadGroups); })
721 Объявляет — FOcclusionInstanceCullingParameters* PassParameters = GraphBuilder.AllocParameters<FOcclusionInstanceCullingParameters>();
723 Записывает в PassParameters->VS.IndirectDrawArgsBuffer значение IndirectArgsBuffer
724 Записывает в PassParameters->VS.View значение View.ViewUniformBuffer
725 Записывает в PassParameters->VS.HZBParameters значение GetHZBParameters(GraphBuilder, View, EHZBType::FurthestHZB)
726 Записывает в PassParameters->VS.OcclusionSlop значение OCCLUSION_SLOP
727 Записывает в PassParameters->VS.GPUSceneParameters значение GPUSceneParameters
728 Записывает в PassParameters->VS.InstanceIdBuffer значение InstanceIdSRV
729 Записывает в PassParameters->VS.ViewMask значение ViewMask
730 Записывает в PassParameters->VS.RWVisibilityMask значение VisibilityMaskUAV
731 Записывает в PassParameters->PS.RWVisibilityMask значение VisibilityMaskUAV
732 Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(DepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthRead_StencilNop)
737 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("InstanceCullingOcclusionQueryRenderer_Draw"), PassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [PassParameters, DeferredContext, bMultiView, &View](FRDGAsyncTask, FRHICommandList& RHICmdList) { if (!DeferredContext->bValid) { return; } RenderInstanceOcclusionCulling(RHICmdList, View, PassParameters, bMultiView); })
751 Возвращает ViewMask
```

<a id="sym-1532108"></a>

## FInstanceCullingOcclusionQueryRenderer::Render::__anone44869b30802

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 694 · function

```
FInstanceCullingOcclusionQueryRenderer::Render::__anone44869b30802(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 694–716

```
693 Захват лямбды — [PassParameters, DeferredContext, ComputeShader]
695 Если (!DeferredContext->bValid)
697   Завершает вызов без значения
700 Записывает в PassParameters->NumInstances значение DeferredContext->NumInstances
702 Объявляет — FIntVector CullingNumThreadGroups(DeferredContext->NumThreadGroups);
703 Объявляет — FInstanceProcessingGPULoadBalancer* DeferredContextInstanceProcessingGPULoadBalancer = DeferredContext->InstanceProcessingGPULoadBalancer;
704 Если (DeferredContextInstanceProcessingGPULoadBalancer)
706   Записывает в PassParameters->LoadBalancerParameters.NumBatches значение DeferredContextInstanceProcessingGPULoadBalancer->GetBatches().Num()
707   Записывает в PassParameters->LoadBalancerParameters.NumItems значение DeferredContextInstanceProcessingGPULoadBalancer->GetItems().Num()
708   Записывает в CullingNumThreadGroups значение DeferredContextInstanceProcessingGPULoadBalancer->GetWrappedCsGroupCount()
711 Вызывает FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, *PassParameters, CullingNumThreadGroups)
```

<a id="sym-1532109"></a>

## FInstanceCullingOcclusionQueryRenderer::Render::__anone44869b30902

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 741 · function

```
FInstanceCullingOcclusionQueryRenderer::Render::__anone44869b30902(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 741–748

```
740 Захват лямбды — [PassParameters, DeferredContext, bMultiView, &View]
742 Если (!DeferredContext->bValid)
744   Завершает вызов без значения
747 Вызывает RenderInstanceOcclusionCulling(RHICmdList, View, PassParameters, bMultiView)
```

<a id="sym-1532110"></a>

## FInstanceCullingOcclusionQueryRenderer::MarkInstancesVisible

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 754 · function

```
void FInstanceCullingOcclusionQueryRenderer::MarkInstancesVisible(FRDGBuilder & GraphBuilder,TConstArrayView<FGPUSceneInstanceRange> Ranges)
```

AST · строки 754–779

```
756 Если (!InstanceOcclusionQueryBuffer)
759   Завершает вызов без значения
762 Объявляет — EPixelFormat VisibilityMaskFormat = GetPreferredVisibilityMaskFormat();
764 Объявляет — FRDGBufferRef Buffer = GraphBuilder.RegisterExternalBuffer(InstanceOcclusionQueryBuffer);
768 Объявляет — FRDGBufferUAVRef UAV = GraphBuilder.CreateUAV(Buffer, VisibilityMaskFormat, ERDGUnorderedAccessViewFlags::SkipBarrier);
771 Перебор — for (FGPUSceneInstanceRange Range : Ranges)
773   Объявляет — FMemsetResourceParams MemsetParams;
774   Записывает в MemsetParams.Value значение 0xFFFFFFFF
775   Записывает в MemsetParams.Count значение Range.NumInstanceSceneDataEntries
776   Записывает в MemsetParams.DstOffset значение Range.InstanceSceneDataOffset
777   Вызывает MemsetResource(GraphBuilder, UAV, MemsetParams)
```

<a id="sym-1532111"></a>

## FInstanceCullingOcclusionQueryRenderer::EndFrame

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 781 · function

```
void FInstanceCullingOcclusionQueryRenderer::EndFrame(FRDGBuilder & GraphBuilder)
```

AST · строки 781–790

```
783 Если (CurrentInstanceOcclusionQueryBuffer)
785   Вызывает GraphBuilder.QueueBufferExtraction(CurrentInstanceOcclusionQueryBuffer, &InstanceOcclusionQueryBuffer, ERHIAccess::SRVMask)
786   Записывает в CurrentInstanceOcclusionQueryBuffer значение {}
787   Записывает в AllocatedNumInstances значение 0
789 Вызывает CurrentRenderedViewIDs.Empty()
```

<a id="sym-1532112"></a>

## FInstanceCullingOcclusionQueryRenderer::FindOrAddViewSlot

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 792 · function

```
uint32 FInstanceCullingOcclusionQueryRenderer::FindOrAddViewSlot(const FViewInfo & View)
```

AST · строки 792–806

```
794 Объявляет — const uint32 ViewKey = View.GetViewKey();
796 Если (CurrentRenderedViewIDs.Num() < MaxViews && ViewKey != 0)
798   Объявляет — int32 Index = CurrentRenderedViewIDs.AddUnique(ViewKey);
799   Вызывает check(Index >= 0 && Index < MaxViews)
800   Возвращает 1u << Index
802 Иначе
804   Возвращает 0
```

<a id="sym-1532113"></a>

## FInstanceCullingOcclusionQueryRenderer::IsCompatibleWithView

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 808 · function

```
bool FInstanceCullingOcclusionQueryRenderer::IsCompatibleWithView(const FViewInfo & View)
```

AST · строки 808–817

```
810 Объявляет — EPixelFormat VisibilityMaskFormat = GetPreferredVisibilityMaskFormat();
811 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs(View.GetShaderPlatform()) && View.GetViewKey() != 0 && View.GetSceneTextures().Depth.Target && IsHZBValid(View, EHZBType::FurthestHZB) && VisibilityMaskFormat != PF_Unknown && CVarInstanceCullingOcclusionQueries.GetValueOnRenderThread() != 0
```

<a id="sym-1532114"></a>

## FInstanceCullingOcclusionQueryDebugVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 823 · prototype

```
FInstanceCullingOcclusionQueryDebugVS::DECLARE_GLOBAL_SHADER(FInstanceCullingOcclusionQueryDebugVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532115"></a>

## FInstanceCullingOcclusionQueryDebugVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 824 · prototype

```
FInstanceCullingOcclusionQueryDebugVS::SHADER_USE_PARAMETER_STRUCT(FInstanceCullingOcclusionQueryDebugVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532116"></a>

## FInstanceCullingOcclusionQueryDebugVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 827 · function

```
bool FInstanceCullingOcclusionQueryDebugVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs(Parameters.Platform)
```

<a id="sym-1532117"></a>

## FInstanceCullingOcclusionQueryDebugVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 832 · function

```
void FInstanceCullingOcclusionQueryDebugVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 832–837

```
834 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
835 Вызывает OutEnvironment.SetDefine(TEXT("USE_GLOBAL_GPU_SCENE_DATA"), 1)
836 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
```

<a id="sym-1532118"></a>

## FInstanceCullingOcclusionQueryDebugPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 852 · prototype

```
FInstanceCullingOcclusionQueryDebugPS::DECLARE_GLOBAL_SHADER(FInstanceCullingOcclusionQueryDebugPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532119"></a>

## FInstanceCullingOcclusionQueryDebugPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 853 · prototype

```
FInstanceCullingOcclusionQueryDebugPS::SHADER_USE_PARAMETER_STRUCT(FInstanceCullingOcclusionQueryDebugPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532120"></a>

## FInstanceCullingOcclusionQueryDebugPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 856 · function

```
bool FInstanceCullingOcclusionQueryDebugPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–859

```
858 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs(Parameters.Platform)
```

<a id="sym-1532121"></a>

## FInstanceCullingOcclusionQueryDebugPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 861 · function

```
void FInstanceCullingOcclusionQueryDebugPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 861–863

```
862 Пустое тело функции.
```

<a id="sym-1532122"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 873 · function

```
FOcclusionInstanceCullingDebugParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FInstanceCullingOcclusionQueryDebugVS::FParameters,VS)
```

Границы Ctags · строки 873–913

```
885 Объявляет — TShaderMapRef<FInstanceCullingOcclusionQueryDebugVS> VertexShader(View.ShaderMap);
886 Объявляет — TShaderMapRef<FInstanceCullingOcclusionQueryDebugPS> PixelShader(View.ShaderMap);
888 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
889 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
891 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
893 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GInstanceCullingOcclusionQueryBox.VertexDeclaration
894 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
895 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
896 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI()
897 Записывает в GraphicsPSOInit.DepthStencilAccess значение FExclusiveDepthStencil::DepthWrite_StencilNop
898 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_SourceAlpha, BF_DestAlpha>::GetRHI()
899 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
900 Записывает в GraphicsPSOInit.PrimitiveType значение PT_LineList
902 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
904 Вызывает ClearUnusedGraphResources(VertexShader, &PassParameters->VS)
905 Вызывает ClearUnusedGraphResources(PixelShader, &PassParameters->PS)
907 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
908 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
910 Вызывает RHICmdList.SetStreamSource(0, GInstanceCullingOcclusionQueryBox.VertexBuffer, 0)
912 Вызывает RHICmdList.DrawIndexedPrimitive(GInstanceCullingOcclusionQueryBox.IndexBuffer, 0, 0, 24, 36, 12, NumInstances)
```

<a id="sym-1532123"></a>

## FInstanceCullingOcclusionQueryRenderer::RenderDebug

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 915 · function

```
void FInstanceCullingOcclusionQueryRenderer::RenderDebug(FRDGBuilder & GraphBuilder,FGPUScene & GPUScene,const FViewInfo & View,const FIntRect & ViewRect,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth)
```

AST · строки 915–959

```
917 Если (!IsCompatibleWithView(View) || !InstanceOcclusionQueryBuffer)
919   Завершает вызов без значения
922 Вызывает check(SceneColor)
924 Объявляет — const uint32 ViewMask = FindOrAddViewSlot(View);
926 Объявляет — FRDGBufferRef InstanceOcclusionQueryBufferRDG = GraphBuilder.RegisterExternalBuffer(InstanceOcclusionQueryBuffer);
928 Объявляет — FRDGTextureRef DepthTexture = View.GetSceneTextures().Depth.Target;
930 Вызывает checkf(DepthTexture && IsHZBValid(View, EHZBType::FurthestHZB), TEXT("Occlusion query instance culling requires scene depth texture and HZB. See FInstanceCullingOcclusionQueryRenderer::IsCompatibleWithView()"))
933 Объявляет — const int32 NumInstances = GPUScene.GetNumInstances();
934 Объявляет — const FGPUSceneResourceParameters GPUSceneParameters = GPUScene.GetShaderParameters(GraphBuilder);
936 Объявляет — FOcclusionInstanceCullingDebugParameters* PassParameters = GraphBuilder.AllocParameters<FOcclusionInstanceCullingDebugParameters>();
938 Записывает в PassParameters->VS.OcclusionSlop значение OCCLUSION_SLOP
939 Записывает в PassParameters->VS.View значение View.ViewUniformBuffer
940 Записывает в PassParameters->VS.GPUSceneParameters значение GPUSceneParameters
941 Записывает в PassParameters->VS.InstanceOcclusionQueryBuffer значение GraphBuilder.CreateSRV(InstanceOcclusionQueryBufferRDG, InstanceOcclusionQueryBufferFormat)
942 Записывает в PassParameters->VS.HZBParameters значение GetHZBParameters(GraphBuilder, View, EHZBType::FurthestHZB)
943 Записывает в PassParameters->VS.ViewMask значение ViewMask
944 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneColor, ERenderTargetLoadAction::ELoad)
945 Если (SceneDepth)
947   Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneDepth, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop)
952 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("InstanceCullingOcclusionQueryRenderer_Draw"), PassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [PassParameters, NumInstances, &View, ViewRect](FRDGAsyncTask, FRHICommandList& RHICmdList) { RenderInstanceOcclusionCullingDebug(RHICmdList, View, ViewRect, PassParameters, NumInstances); })
```

<a id="sym-1532124"></a>

## FInstanceCullingOcclusionQueryRenderer::RenderDebug::__anone44869b30a02

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.cpp, строка 956 · function

```
FInstanceCullingOcclusionQueryRenderer::RenderDebug::__anone44869b30a02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 956–958

```
955 Захват лямбды — [PassParameters, NumInstances, &View, ViewRect]
957 Вызывает RenderInstanceOcclusionCullingDebug(RHICmdList, View, ViewRect, PassParameters, NumInstances)
```

<a id="sym-1532125"></a>

## FInstanceCullingOcclusionQueryRenderer::Render

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.h, строка 28 · prototype

```
uint32 FInstanceCullingOcclusionQueryRenderer::Render(FRDGBuilder & GraphBuilder,FGPUScene & GPUScene,FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532107)

Комментарий исходника

```
Perform per-instance occlusion culling using HZB and software occlusion queries.
Returns view-specific bit mask that should be used when interpreting query result buffer, since it contains 1 bit per view.
```

<a id="sym-1532126"></a>

## FInstanceCullingOcclusionQueryRenderer::RenderDebug

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.h, строка 33 · prototype

```
void FInstanceCullingOcclusionQueryRenderer::RenderDebug(FRDGBuilder & GraphBuilder,FGPUScene & GPUScene,const FViewInfo & View,const FIntRect & ViewRect,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532123)

Комментарий исходника

```
Render object bounding boxes, color-coded based on visibility
```

<a id="sym-1532127"></a>

## FInstanceCullingOcclusionQueryRenderer::MarkInstancesVisible

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.h, строка 40 · prototype

```
void FInstanceCullingOcclusionQueryRenderer::MarkInstancesVisible(FRDGBuilder & GraphBuilder,TConstArrayView<FGPUSceneInstanceRange> Ranges)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532110)

Комментарий исходника

```
Mark blocks of occlusion query buffer entries as visible in all views.
Required, for example, when GPUScene instances are invalidated betwen frames,
i.e. when when GPUScene instance buffer slot is re-allocated.
```

<a id="sym-1532128"></a>

## FInstanceCullingOcclusionQueryRenderer::EndFrame

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.h, строка 46 · prototype

```
void FInstanceCullingOcclusionQueryRenderer::EndFrame(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532111)

Комментарий исходника

```
Perform various book-keeping tasks that must run at the end of each frame
Saves view ID mapping data, extracts result buffer to be available next frame, etc.
```

<a id="sym-1532129"></a>

## FInstanceCullingOcclusionQueryRenderer::IsCompatibleWithView

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.h, строка 64 · prototype

```
bool FInstanceCullingOcclusionQueryRenderer::IsCompatibleWithView(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532113)

Комментарий исходника

```
Returns true if per-instance occlusion queries can be rendered for the view.
```

<a id="sym-1532130"></a>

## FInstanceCullingOcclusionQueryRenderer::FindOrAddViewSlot

Source/Runtime/Renderer/Private/InstanceCulling/InstanceCullingOcclusionQuery.h, строка 73 · prototype

```
uint32 FInstanceCullingOcclusionQueryRenderer::FindOrAddViewSlot(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532112)

Комментарий исходника

```
Allocates a slot in the output buffer for this view. Views are automatically registered during Render().
Returns bit mask with a single set bit that should be used to access the occlusion results.
Returns 0 if maximum number of supported views is reached, falling back to no-occlusion-query code path.
```

<a id="sym-1532131"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 26 · prototype

```
DECLARE_GPU_STAT(LightFunctionAtlasGeneration)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1532132"></a>

## LightFunctionAtlas::GetLightFunctionAtlasSetup

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 125 · function

```
FLightFunctionAtlasSetup LightFunctionAtlas::GetLightFunctionAtlasSetup()
```

AST · строки 125–150

```
129 Объявляет — const uint32 MaxEdgeSize = 16;
130 Вызывает check((MaxEdgeSize * MaxEdgeSize) <= LIGHT_FUNCTION_ATLAS_MAX_LIGHT_FUNCTION_COUNT)
132 Объявляет — uint32 RequestedEdgeSize = FMath::Clamp(CVarLightFunctionAtlasSize.GetValueOnRenderThread(), 2, MaxEdgeSize);
133 Объявляет — uint32 RequestedSlotResolution = FMath::Max(CVarLightFunctionAtlasSlotResolution.GetValueOnRenderThread(), 32);
136 Объявляет — const uint32 MaxAtlasResolution = 32 * 1024;
137 Объявляет — const uint32 Max2DTextureDimension = GetMax2DTextureDimension();
138 Если ((RequestedEdgeSize * RequestedSlotResolution) > Max2DTextureDimension)
140   Записывает в RequestedSlotResolution значение Max2DTextureDimension / RequestedEdgeSize
144 Вызывает check((RequestedSlotResolution * RequestedEdgeSize) <= MaxAtlasResolution)
146 Объявляет — FLightFunctionAtlasSetup AtlasSetup;
147 Записывает в AtlasSetup.EdgeSize значение RequestedEdgeSize
148 Записывает в AtlasSetup.SlotResolution значение RequestedSlotResolution
149 Возвращает AtlasSetup
```

<a id="sym-1532133"></a>

## LightFunctionAtlas::FLightFunctionAtlasSlotPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 158 · prototype

```
LightFunctionAtlas::FLightFunctionAtlasSlotPS::DECLARE_SHADER_TYPE(FLightFunctionAtlasSlotPS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1532134"></a>

## LightFunctionAtlas::FLightFunctionAtlasSlotPS::SHADER_PARAMETER

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 163 · function

```
FParameters, LightFunctionAtlas::FLightFunctionAtlasSlotPS::SHADER_PARAMETER(FVector4f,SvPositionToUVScaleBias)
```

Границы Ctags · строки 163–168

```
168 Пустое тело функции.
```

<a id="sym-1532135"></a>

## LightFunctionAtlas::FLightFunctionAtlasSlotPS::FLightFunctionAtlasSlotPS

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 170 · function

```
LightFunctionAtlas::FLightFunctionAtlasSlotPS::FLightFunctionAtlasSlotPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 170–180

```
171 Инициализирует — : FMaterialShader(Initializer)
173 Вызывает Bindings.BindForLegacyShaderParameters( this, Initializer.PermutationId, Initializer.ParameterMap, *FParameters::FTypeInfo::GetStructMetadata(), // Don't require full bindings, we use FMaterialShader::SetParameters false)
```

<a id="sym-1532136"></a>

## LightFunctionAtlas::FLightFunctionAtlasSlotPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 182 · function

```
bool LightFunctionAtlas::FLightFunctionAtlasSlotPS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

Результат определяет оператор == для левого операнда Parameters.MaterialParameters.MaterialDomain и правого операнда MD_LightFunction.

AST · строки 182–185

```
184 Возвращает Parameters.MaterialParameters.MaterialDomain == MD_LightFunction
```

<a id="sym-1532137"></a>

## LightFunctionAtlas::FLightFunctionAtlasSlotPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 187 · function

```
void LightFunctionAtlas::FLightFunctionAtlasSlotPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 187–192

```
189 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
191 Вызывает OutEnvironment.SetDefine(TEXT("LIGHT_ATLAS"), 1)
```

<a id="sym-1532138"></a>

## LightFunctionAtlas::FLightFunctionAtlasSlotPS::SetParameters

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 194 · function

```
void LightFunctionAtlas::FLightFunctionAtlasSlotPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FMaterialRenderProxy * MaterialProxy)
```

AST · строки 194–198

```
196 Объявляет — const FMaterial& Material = MaterialProxy->GetMaterialWithFallback(View.GetFeatureLevel(), MaterialProxy);
197 Вызывает FMaterialShader::SetParameters(BatchedParameters, MaterialProxy, Material, View)
```

<a id="sym-1532139"></a>

## LightFunctionAtlas::FLightFunctionAtlasSlotPS::GetParameters

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 200 · function

```
FParameters LightFunctionAtlas::FLightFunctionAtlasSlotPS::GetParameters(const FVector2f & LightFunctionTexelSize,const FVector4f & SvPositionToUVScaleBias)
```

AST · строки 200–207

```
202 Объявляет — FParameters PS;
203 Записывает в PS.SvPositionToUVScaleBias значение SvPositionToUVScaleBias
204 Записывает в PS.LightFunctionTexelSize значение LightFunctionTexelSize
205 Записывает в PS.PrimitiveUniformBuffer значение GIdentityPrimitiveUniformBuffer.GetUniformBufferRef()
206 Возвращает PS
```

<a id="sym-1532140"></a>

## LightFunctionAtlas::FLightFunctionSlotKey::FLightFunctionSlotKey

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 216 · function

```
LightFunctionAtlas::FLightFunctionSlotKey::FLightFunctionSlotKey(FLightSceneInfo * InLightSceneInfo)
```

AST · строки 216–225

```
218 Объявляет — const FMaterialRenderProxy* LightFunctionMaterial = InLightSceneInfo->Proxy->GetLightFunctionMaterial();
219 Если (LightFunctionMaterial != nullptr)
221   Объявляет — const UMaterialInterface* LightFunctionMaterialInterface = LightFunctionMaterial->GetMaterialInterface();
222   Записывает в LFMaterialUniqueID значение LightFunctionMaterialInterface->GetUniqueID()
```

<a id="sym-1532141"></a>

## LightFunctionAtlas::FLightFunctionAtlas::FLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 231 · function

```
LightFunctionAtlas::FLightFunctionAtlas::FLightFunctionAtlas()
```

Передаёт управление RegisteredLights.Reserve с аргументами 64. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает RegisteredLights.Reserve(64)
```

<a id="sym-1532142"></a>

## LightFunctionAtlas::FLightFunctionAtlas::~FLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 236 · function

```
LightFunctionAtlas::FLightFunctionAtlas::~FLightFunctionAtlas()
```

AST · строки 236–238

```
237 Пустое тело функции.
```

<a id="sym-1532143"></a>

## LightFunctionAtlas::FLightFunctionAtlas::UpdateRegisterLightSceneInfo

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 240 · function

```
void LightFunctionAtlas::FLightFunctionAtlas::UpdateRegisterLightSceneInfo(FLightSceneInfo * LightSceneInfo)
```

AST · строки 240–253

```
242 Если (LightSceneInfo->Proxy->GetLightFunctionMaterial() != nullptr && IsLightFunctionAtlasEnabled())
244   Ветка препроцессора — #if !UE_BUILD_SHIPPING
245     Вызывает check(!RegisteredLights.Contains(LightSceneInfo))
247   Вызывает RegisteredLights.Push(LightSceneInfo)
249 Иначе
251   Вызывает LightSceneInfo->Proxy->SetLightFunctionAtlasIndices(0)
```

<a id="sym-1532144"></a>

## LightFunctionAtlas::FLightFunctionAtlas::ClearEmptySceneFrame

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 255 · function

```
void LightFunctionAtlas::FLightFunctionAtlas::ClearEmptySceneFrame(FViewInfo * View,uint32 ViewIndex,FLightFunctionAtlasSceneData * LightFunctionAtlasSceneData)
```

AST · строки 255–274

```
257 Вызывает RegisteredLights.Empty(64)
258 Записывает в DefaultLightFunctionAtlasGlobalParameters значение nullptr
259 Записывает в DefaultLightFunctionAtlasGlobalParametersUB значение nullptr
260 Вызывает ViewLightFunctionAtlasGlobalParametersArray.Empty(4)
261 Вызывает ViewLightFunctionAtlasGlobalParametersUBArray.Empty(4)
263 Записывает в bLightFunctionAtlasEnabled значение false
264 Если (LightFunctionAtlasSceneData)
266   Вызывает LightFunctionAtlasSceneData->SetData(this, false)
267   Вызывает LightFunctionAtlasSceneData->ClearSystems()
270 Если (View && LightFunctionAtlasSceneData)
272   Записывает в View->LightFunctionAtlasViewData значение FLightFunctionAtlasViewData(LightFunctionAtlasSceneData, ViewIndex)
```

<a id="sym-1532145"></a>

## LightFunctionAtlas::FLightFunctionAtlas::BeginSceneFrame

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 276 · function

```
void LightFunctionAtlas::FLightFunctionAtlas::BeginSceneFrame(const FViewFamilyInfo & ViewFamily,TArray<FViewInfo> & Views,FLightFunctionAtlasSceneData & LightFunctionAtlasSceneData,bool bShouldRenderVolumetricFog)
```

AST · строки 276–331

```
279 Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
281 Вызывает ClearEmptySceneFrame(nullptr, 0, &LightFunctionAtlasSceneData)
283 Записывает в AtlasSetup значение GetLightFunctionAtlasSetup()
286 Записывает в bLightFunctionAtlasEnabled значение CVarLightFunctionAtlas.GetValueOnRenderThread() > 0 && ViewFamily.EngineShowFlags.LightFunctions
287 Ветка препроцессора — #if !UE_BUILD_SHIPPING
288   Записывает в LightCountSkippedDueToMissingAtlasSlot значение 0
289   Вызывает SkippedLightFunctionsSet.Empty()
291 Ветка препроцессора — #if WITH_EDITOR
292   Записывает в LightCountWithLFMaterialsNotSamplingAtlas значение 0
293   Вызывает NonCompatibleLightFunctionMaterials.Reset()
297 Объявляет — bool bVolumetricFogRequestsLF = false;
298 Объявляет — bool bDeferredlightingRequestsLF = false;
299 Объявляет — bool bMegaLightsRequestsLF = false;
300 Объявляет — bool bLumenRequestsLF = false;
301 Если (bLightFunctionAtlasEnabled)
303   Записывает в bVolumetricFogRequestsLF значение bShouldRenderVolumetricFog && GVolumetricFogUsesLightFunctionAtlas > 0
304   Записывает в bDeferredlightingRequestsLF значение GDeferredUsesLightFunctionAtlas > 0
305   Записывает в bMegaLightsRequestsLF значение MegaLights::IsUsingLightFunctions(ViewFamily)
306   Записывает в bLumenRequestsLF значение GLumenUsesLightFunctionAtlas > 0
308   Записывает в bLightFunctionAtlasEnabled значение bLightFunctionAtlasEnabled && (bVolumetricFogRequestsLF || bDeferredlightingRequestsLF || bMegaLightsRequestsLF || bLumenRequestsLF || GetSingleLayerWaterUsesLightFunctionAtlas() || GetTranslucentUsesLightFunctionAtlas())
318 Вызывает LightFunctionAtlasSceneData.SetData(this, bLightFunctionAtlasEnabled)
319 Если (bLightFunctionAtlasEnabled)
321   Если (bVolumetricFogRequestsLF)
321     Вызывает LightFunctionAtlasSceneData.AddSystem(ELightFunctionAtlasSystem::VolumetricFog)
322   Если (bDeferredlightingRequestsLF)
322     Вызывает LightFunctionAtlasSceneData.AddSystem(ELightFunctionAtlasSystem::DeferredLighting)
323   Если (bMegaLightsRequestsLF)
323     Вызывает LightFunctionAtlasSceneData.AddSystem(ELightFunctionAtlasSystem::MegaLights)
324   Если (bLumenRequestsLF)
324     Вызывает LightFunctionAtlasSceneData.AddSystem(ELightFunctionAtlasSystem::Lumen)
327 Цикл — for (uint32 ViewIndex=0,ViewCount=Views.Num();ViewIndex<ViewCount;++ViewIndex)
329   Записывает в Views[ViewIndex].LightFunctionAtlasViewData значение FLightFunctionAtlasViewData(&LightFunctionAtlasSceneData, ViewIndex)
```

<a id="sym-1532146"></a>

## LightFunctionAtlas::FLightFunctionAtlas::UpdateLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 333 · function

```
void LightFunctionAtlas::FLightFunctionAtlas::UpdateLightFunctionAtlas(const TArray<FViewInfo> & Views)
```

AST · строки 333–341

```
335 Если (!IsLightFunctionAtlasEnabled())
337   Завершает вызов без значения
340 Вызывает AllocateAtlasSlots(Views)
```

<a id="sym-1532147"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 343 · function

```
void LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots(const TArray<FViewInfo> & Views)
```

AST с фрагментами · строки 343–528

```
345 Если (Views.Num() == 0)
347   Завершает вызов без значения
349 Объявляет — const FViewInfo& View = Views[0];
350 Объявляет — ERHIFeatureLevel::Type FeatureLevel = View.GetFeatureLevel();
355 Операция — struct FSortedRegisteredLights { float MinDistanceToViews; uint32 RegisteredLightIndex; FORCEINLINE bool operator!=(FSortedRegisteredLights B) const { return MinDistanceToViews != B.MinDistanceToViews; } FORCEINLINE bool operator<(FSortedRegisteredLights B) const { return MinDistanceToViews < B.MinDistanceToViews; } }
369 Объявляет — TArray<FSortedRegisteredLights> SortedRegisteredLights;
370 Объявляет — const uint32 ViewCount = Views.Num();
372 Вызывает SortedRegisteredLights.Reserve(RegisteredLights.Num())
374 Объявляет — const FVector View0Pos = Views[0].ViewMatrices.GetViewOrigin();
375 Объявляет — uint32 RegisteredLightCount = RegisteredLights.Num();
376 Цикл — for (uint32 RegisteredLightIndex = 0; RegisteredLightIndex < RegisteredLightCount; ++RegisteredLightIndex)
378   Объявляет — const FLightSceneInfo* LightSceneInfo = RegisteredLights[RegisteredLightIndex];
379   Объявляет — FLightSceneProxy* Proxy = LightSceneInfo->Proxy;
381   Если (Proxy->GetLightType() == LightType_Directional)
384     Вызывает SortedRegisteredLights.Push({ 0.0f, RegisteredLightIndex })
386   Иначе
388     Объявляет — const FVector ProxyPos = FVector(Proxy->GetPosition());
389     Объявляет — float MinDistanceToViews = (View0Pos - ProxyPos).SquaredLength();
390     Цикл — for (uint32 ViewId = 1; ViewId < ViewCount; ++ViewId)
392       Объявляет — FVector ViewXPos = Views[ViewId].ViewMatrices.GetViewOrigin();
393       Записывает в MinDistanceToViews значение FMath::Min(MinDistanceToViews, (ViewXPos - Proxy->GetPosition()).SquaredLength())
395     Вызывает SortedRegisteredLights.Push({ MinDistanceToViews, RegisteredLightIndex })
400 Вызывает SortedRegisteredLights.Sort()
406 Объявляет — const uint32 AtlasSlotResolution = AtlasSetup.SlotResolution;
407 Объявляет — const float AtlasEdgeSize = AtlasSetup.EdgeSize;
408 Объявляет — const float AtlasResolution = AtlasSlotResolution * AtlasEdgeSize;
409 Вызывает check(AtlasEdgeSize * AtlasEdgeSize <= LIGHT_FUNCTION_ATLAS_MAX_LIGHT_FUNCTION_COUNT)
410 Объявляет — const uint32 AtlasMaxLightFunctionCount = AtlasEdgeSize * AtlasEdgeSize;
412 Вызывает EffectiveLightFunctionSlotArray.Reset()
413 Вызывает EffectiveLightFunctionSlotArray.Reserve(AtlasMaxLightFunctionCount)
415 Вызывает EffectiveLocalLightSlotArray.Reset()
416 Вызывает EffectiveLocalLightSlotArray.Reserve(SortedRegisteredLights.Num())
418 Вызывает LightFunctionsSet.Reset()
419 Вызывает LightFunctionsSet.Reserve(AtlasMaxLightFunctionCount)
421 Объявляет — uint32 NextAtlasSlotX = 0;
422 Объявляет — uint32 NextAtlasSlotY = 0;
423 Объявляет — auto AddAtlasSlot = [&](FLightFunctionSlotKey Key, const FMaterialRenderProxy* LightFunctionMaterial) { check(uint32(LightFunctionsSet.Num()) < AtlasMaxLightFunctionCount); const uint32 NewSlotIndex = EffectiveLightFunctionSlotArray.Num(); Key.EffectiveLightFunctionSlotIndex = NewSlotIndex; LightFunctionsSet.Add(Key); EffectiveLightFunctionSlot& NewAtlasSlot = EffectiveLightFunctionSlotArray.Emplace_GetRef(); NewAtlasSlot.Min = FIntPoint(NextAtlasSlotX * AtlasSlotResolution, NextAtlasSlotY * AtlasSlotResolution); NewAtlasSlot.Max = NewAtlasSlot.Min + FIntPoint(AtlasSlotResolution, AtlasSlotResolution); NewAtlasSlot.MinU = (float(NewAtlasSlot.Min.X) + 0.5f) / AtlasResolution; NewAtlasSlot.MinV = (float(NewAtlasSlot.Min.Y) + 0.5f) / AtlasResolution; NewAtlasSlot.LightFunctionMaterial = LightFunctionMaterial; NextAtlasSlotX++; if (NextAtlasSlotX == AtlasEdgeSize) { NextAtlasSlotX = 0; NextAtlasSlotY++; } return NewSlotIndex; };
450 Объявляет — uint32 LocalLightWithLightFunctionCount = 0;
451 Объявляет — auto AddLightSlot = [&](FLightSceneInfo* LightSceneInfo, uint8 LightFunctionAtlasSlotIndex) { EffectiveLocalLightSlot& NewLightSlot = EffectiveLocalLightSlotArray.Emplace_GetRef(); NewLightSlot.LightSceneInfo = LightSceneInfo; NewLightSlot.LightFunctionAtlasSlotIndex = LightFunctionAtlasSlotIndex; const uint32 LightSlotIndex = LocalLightWithLightFunctionCount; LocalLightWithLightFunctionCount++; return LightSlotIndex; };
462 Вызывает AddLightSlot(nullptr, 0)
464 Объявляет — int32 MaxLightCount = CVarLightFunctionAtlasMaxLightCount.GetValueOnRenderThread();
465 Перебор — for (FSortedRegisteredLights& SortedRegisteredLight : SortedRegisteredLights)
467   Объявляет — FLightSceneInfo* LightSceneInfo = RegisteredLights[SortedRegisteredLight.RegisteredLightIndex];
468   Объявляет — FLightSceneProxy* Proxy = LightSceneInfo->Proxy;
469   Объявляет — const FMaterialRenderProxy* LightFunctionMaterial = LightSceneInfo->Proxy->GetLightFunctionMaterial();
471   Если ((MaxLightCount >= 0 && int32(LocalLightWithLightFunctionCount) >= MaxLightCount) || LightFunctionMaterial == nullptr)
474     Вызывает Proxy->SetLightFunctionAtlasIndices(0)
475     Переходит к следующей итерации — continue;
478   Если (LightFunctionMaterial != nullptr)
480     Объявляет — const FMaterial& Material = LightFunctionMaterial->GetIncompleteMaterialWithFallback(FeatureLevel);
481     Если (!Material.MaterialIsLightFunctionAtlasCompatible_RenderThread())
483       Ветка препроцессора — #if WITH_EDITOR
484         Объявляет — const UMaterialInterface* LightFunctionMaterialInterface = LightFunctionMaterial->GetMaterialInterface();
485         Если (LightFunctionMaterialInterface)
487           Вызывает NonCompatibleLightFunctionMaterials.Add(LightFunctionMaterialInterface->GetUniqueID(), LightFunctionMaterialInterface)
489         Операция — LightCountWithLFMaterialsNotSamplingAtlas++
491       Вызывает Proxy->SetLightFunctionAtlasIndices(0)
492       Переходит к следующей итерации — continue;
496   Объявляет — FLightFunctionSlotKey NewKey = FLightFunctionSlotKey(LightSceneInfo);
498   Объявляет — FLightFunctionSlotKey* ExistingKey = LightFunctionsSet.Find(NewKey);
500   Ветка препроцессора — #if !UE_BUILD_SHIPPING
501     Если (ExistingKey == nullptr && (uint32(LightFunctionsSet.Num()) >= AtlasMaxLightFunctionCount))
504       Операция — LightCountSkippedDueToMissingAtlasSlot++
505       Вызывает SkippedLightFunctionsSet.Add(NewKey)
509   Если (ExistingKey == nullptr && (uint32(LightFunctionsSet.Num()) < AtlasMaxLightFunctionCount))
512     Вызывает Proxy->SetLightFunctionAtlasIndices(AddLightSlot(LightSceneInfo, AddAtlasSlot(NewKey, LightFunctionMaterial)))
515   Иначе
515     Если (ExistingKey != nullptr)
518       Вызывает Proxy->SetLightFunctionAtlasIndices(AddLightSlot(LightSceneInfo, ExistingKey->EffectiveLightFunctionSlotIndex))
520     Иначе
523       Вызывает Proxy->SetLightFunctionAtlasIndices(0)
```

<a id="sym-1532148"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots::FSortedRegisteredLights::operator !=

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 359 · function

```
bool LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots::FSortedRegisteredLights::operator !=(FSortedRegisteredLights B) const
```

Результат определяет оператор != для левого операнда MinDistanceToViews и правого операнда B.MinDistanceToViews.

AST · строки 359–362

```
361 Возвращает MinDistanceToViews != B.MinDistanceToViews
```

<a id="sym-1532149"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots::FSortedRegisteredLights::operator <

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 364 · function

```
bool LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots::FSortedRegisteredLights::operator <(FSortedRegisteredLights B) const
```

Результат определяет оператор < для левого операнда MinDistanceToViews и правого операнда B.MinDistanceToViews.

AST · строки 364–367

```
366 Возвращает MinDistanceToViews < B.MinDistanceToViews
```

<a id="sym-1532150"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots::__anon0f853a8c0102

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 424 · function

```
LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots::__anon0f853a8c0102(FLightFunctionSlotKey Key, const FMaterialRenderProxy* LightFunctionMaterial)
```

Лямбда AST · строки 424–448

```
423 Захват лямбды — [&]
425 Вызывает check(uint32(LightFunctionsSet.Num()) < AtlasMaxLightFunctionCount)
426 Объявляет — const uint32 NewSlotIndex = EffectiveLightFunctionSlotArray.Num();
428 Записывает в Key.EffectiveLightFunctionSlotIndex значение NewSlotIndex
430 Вызывает LightFunctionsSet.Add(Key)
432 Объявляет — EffectiveLightFunctionSlot& NewAtlasSlot = EffectiveLightFunctionSlotArray.Emplace_GetRef();
434 Записывает в NewAtlasSlot.Min значение FIntPoint(NextAtlasSlotX * AtlasSlotResolution, NextAtlasSlotY * AtlasSlotResolution)
435 Записывает в NewAtlasSlot.Max значение NewAtlasSlot.Min + FIntPoint(AtlasSlotResolution, AtlasSlotResolution)
436 Записывает в NewAtlasSlot.MinU значение (float(NewAtlasSlot.Min.X) + 0.5f) / AtlasResolution
437 Записывает в NewAtlasSlot.MinV значение (float(NewAtlasSlot.Min.Y) + 0.5f) / AtlasResolution
439 Записывает в NewAtlasSlot.LightFunctionMaterial значение LightFunctionMaterial
441 Операция — NextAtlasSlotX++
442 Если (NextAtlasSlotX == AtlasEdgeSize)
444   Записывает в NextAtlasSlotX значение 0
445   Операция — NextAtlasSlotY++
447 Возвращает NewSlotIndex
```

<a id="sym-1532151"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots::__anon0f853a8c0202

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 452 · function

```
LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots::__anon0f853a8c0202(FLightSceneInfo* LightSceneInfo, uint8 LightFunctionAtlasSlotIndex)
```

Лямбда AST · строки 452–459

```
451 Захват лямбды — [&]
453 Объявляет — EffectiveLocalLightSlot& NewLightSlot = EffectiveLocalLightSlotArray.Emplace_GetRef();
454 Записывает в NewLightSlot.LightSceneInfo значение LightSceneInfo
455 Записывает в NewLightSlot.LightFunctionAtlasSlotIndex значение LightFunctionAtlasSlotIndex
456 Объявляет — const uint32 LightSlotIndex = LocalLightWithLightFunctionCount;
457 Операция — LocalLightWithLightFunctionCount++
458 Возвращает LightSlotIndex
```

<a id="sym-1532152"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetLightFunctionAtlasGlobalParametersStruct

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 530 · function

```
FLightFunctionAtlasGlobalParameters * LightFunctionAtlas::FLightFunctionAtlas::GetLightFunctionAtlasGlobalParametersStruct(FRDGBuilder & GraphBuilder,uint32 ViewIndex)
```

AST · строки 530–543

```
532 Если (IsLightFunctionAtlasEnabled())
534   Объявляет — const bool bViewIndexIsValid = ViewIndex < uint32(ViewLightFunctionAtlasGlobalParametersUBArray.Num());
535   Вызывает check(bViewIndexIsValid)
536   Если (bViewIndexIsValid)
538     Возвращает ViewLightFunctionAtlasGlobalParametersArray[ViewIndex]
542 Возвращает GetDefaultLightFunctionAtlasGlobalParametersStruct(GraphBuilder)
```

<a id="sym-1532153"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetLightFunctionAtlasGlobalParameters

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 545 · function

```
TRDGUniformBufferRef<FLightFunctionAtlasGlobalParameters> LightFunctionAtlas::FLightFunctionAtlas::GetLightFunctionAtlasGlobalParameters(FRDGBuilder & GraphBuilder,uint32 ViewIndex)
```

AST · строки 545–558

```
547 Если (IsLightFunctionAtlasEnabled())
549   Объявляет — const bool bViewIndexIsValid = ViewIndex < uint32(ViewLightFunctionAtlasGlobalParametersUBArray.Num());
550   Вызывает check(bViewIndexIsValid)
551   Если (bViewIndexIsValid)
553     Возвращает ViewLightFunctionAtlasGlobalParametersUBArray[ViewIndex]
557 Возвращает GetDefaultLightFunctionAtlasGlobalParameters(GraphBuilder)
```

<a id="sym-1532154"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParametersStruct

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 560 · function

```
FLightFunctionAtlasGlobalParameters * LightFunctionAtlas::FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParametersStruct(FRDGBuilder & GraphBuilder)
```

AST · строки 560–568

```
562 Объявляет — FLightFunctionAtlasGlobalParameters* DefaultLightFunctionAtlasGlobalParameters = GraphBuilder.AllocParameters<FLightFunctionAtlasGlobalParameters>();
563 Записывает в DefaultLightFunctionAtlasGlobalParameters->LightFunctionAtlasTexture значение GSystemTextures.GetWhiteDummy(GraphBuilder)
564 Записывает в DefaultLightFunctionAtlasGlobalParameters->LightFunctionAtlasSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
565 Записывает в DefaultLightFunctionAtlasGlobalParameters->LightInfoDataBuffer значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f) * 1, 0.0f), PF_A32B32G32R32F)
566 Записывает в DefaultLightFunctionAtlasGlobalParameters->Slot_UVSize значение 1.0f
567 Возвращает DefaultLightFunctionAtlasGlobalParameters
```

<a id="sym-1532155"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParameters

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 570 · function

```
TRDGUniformBufferRef<FLightFunctionAtlasGlobalParameters> LightFunctionAtlas::FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParameters(FRDGBuilder & GraphBuilder)
```

AST · строки 570–578

```
572 Если (DefaultLightFunctionAtlasGlobalParametersUB == nullptr)
574   Объявляет — FLightFunctionAtlasGlobalParameters* DefaultLightFunctionAtlasGlobalParametersStruct = GetDefaultLightFunctionAtlasGlobalParametersStruct(GraphBuilder);
575   Записывает в DefaultLightFunctionAtlasGlobalParametersUB значение GraphBuilder.CreateUniformBuffer(DefaultLightFunctionAtlasGlobalParametersStruct)
577 Возвращает DefaultLightFunctionAtlasGlobalParametersUB
```

<a id="sym-1532156"></a>

## LightFunctionAtlas::FLightFunctionAtlas::RenderLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 580 · function

```
void LightFunctionAtlas::FLightFunctionAtlas::RenderLightFunctionAtlas(FRDGBuilder & GraphBuilder,TArray<FViewInfo> & Views)
```

AST · строки 580–691

```
582 Если (!IsLightFunctionAtlasEnabled())
584   Завершает вызов без значения
587 Вызывает QUICK_SCOPE_CYCLE_COUNTER(RenderLightFunctionAtlas)
592 Вызывает RenderAtlasSlots(GraphBuilder, Views)
597 Цикл — for (uint32 ViewIndex = 0; ViewIndex < uint32(Views.Num()); ++ViewIndex)
599   Объявляет — FViewInfo& View = Views[ViewIndex];
601   Объявляет — FLightFunctionAtlasGlobalParameters* LightFunctionAtlasGlobalParameters = GraphBuilder.AllocParameters<FLightFunctionAtlasGlobalParameters>();
603   Вызывает check(RDGAtlasTexture2D != nullptr)
604   Записывает в LightFunctionAtlasGlobalParameters->LightFunctionAtlasTexture значение RDGAtlasTexture2D
605   Записывает в LightFunctionAtlasGlobalParameters->LightFunctionAtlasSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
607   Объявляет — const uint32 AtlasSlotResolution = AtlasSetup.SlotResolution;
608   Объявляет — const float AtlasEdgeSize = AtlasSetup.EdgeSize;
609   Объявляет — float AtlasResolution = AtlasSlotResolution * AtlasEdgeSize;
610   Записывает в LightFunctionAtlasGlobalParameters->Slot_UVSize значение (AtlasSlotResolution - 1.0f) / AtlasResolution
612   Объявляет — const FIntPoint LightFunctionResolution = FIntPoint(AtlasSlotResolution, AtlasSlotResolution);
616   Объявляет — const uint32 InitialLightInfoDataLightCount = FMath::DivideAndRoundUp(uint32(EffectiveLocalLightSlotArray.Num()), 32u) * 32u;
617   Объявляет — const uint32 InitialLightInfoDataSize = InitialLightInfoDataLightCount * sizeof(FAtlasLightInfoData);
618   Объявляет — FAtlasLightInfoData* LightInfoDataBufferPtr = (FAtlasLightInfoData*)GraphBuilder.Alloc(InitialLightInfoDataSize, 16);
619   Объявляет — uint32 OutputBufferLightIndex = 0;
620   Перебор — for (EffectiveLocalLightSlot& LightSlot : EffectiveLocalLightSlotArray)
622     Объявляет — FLightSceneInfo* LightSceneInfo = LightSlot.LightSceneInfo;
623     Объявляет — const bool bIsDefaultSlot = LightSceneInfo == nullptr;
624     Если (bIsDefaultSlot)
626       Записывает в LightInfoDataBufferPtr[OutputBufferLightIndex].Parameters значение FVector4f(1.0f, 1.0f, 1.0f, 0.0f)
627       Операция — OutputBufferLightIndex++
628       Переходит к следующей итерации — continue;
631     Объявляет — const uint8 LightFunctionAtlasSlotIndex = LightSlot.LightFunctionAtlasSlotIndex;
632     Вызывает check(LightSceneInfo)
633     Объявляет — const FLightSceneProxy* Proxy = LightSceneInfo->Proxy;
635     Объявляет — float ShadowFadeFraction = 1.0f;
637     Объявляет — FMatrix44f TranslatedWorldToLight;
640     Объявляет — const FVector Scale = Proxy->GetLightFunctionScale();
642     Объявляет — const FVector InverseScale = FVector(1.f / Scale.Z, 1.f / Scale.Y, 1.f / Scale.X);
643     Объявляет — const FMatrix WorldToLight = Proxy->GetWorldToLight() * FScaleMatrix(FVector(InverseScale));
644     Записывает в TranslatedWorldToLight значение FMatrix44f(FTranslationMatrix(-View.ViewMatrices.GetPreViewTranslation()) * WorldToLight)
647     Записывает в LightInfoDataBufferPtr[OutputBufferLightIndex].Transform значение TranslatedWorldToLight
649     Объявляет — uint8 LightType = Proxy->GetLightType();
651     Объявляет — FFloat16 PackedDisabledBrightness(Proxy->GetLightFunctionDisabledBrightness());
652     Объявляет — uint32 PackedLightInfoDataParams = uint32(LightType) | (uint32(PackedDisabledBrightness.Encoded) << 8);
654     Объявляет — const EffectiveLightFunctionSlot& AtlasSlot = EffectiveLightFunctionSlotArray[LightFunctionAtlasSlotIndex];
656     Объявляет — const uint32 PackedAtlasSlotMinU = uint32(round(AtlasSlot.MinU * 65536.0f));
657     Объявляет — const uint32 PackedAtlasSlotMinV = uint32(round(AtlasSlot.MinV * 65536.0f));
658     Объявляет — const uint32 PackedAtlasSlotMinUV = (PackedAtlasSlotMinU | (PackedAtlasSlotMinV << 16));
660     Объявляет — const float IntegerUVTolerance = 0.5f / 65536.0f;
661     Вызывает ensure(FMath::IsNearlyEqual((PackedAtlasSlotMinUV & 0xFFFF) / 65536.0f, AtlasSlot.MinU, IntegerUVTolerance))
662     Вызывает ensure(FMath::IsNearlyEqual(((PackedAtlasSlotMinUV >> 16) & 0xFFFF) / 65536.0f, AtlasSlot.MinV, IntegerUVTolerance))
664     Объявляет — float TanOuterAngle = LightType == LightType_Spot ? FMath::Tan(LightSceneInfo->Proxy->GetOuterConeAngle()) : -1.0f;
665     Если (LightType == LightType_Rect)
667       Объявляет — FRectLightSceneProxy* RectLightProxy = (FRectLightSceneProxy*)LightSceneInfo->Proxy;
668       Если (RectLightProxy->LightFunctionConeAngleTangent > 0.0f)
670         Записывает в TanOuterAngle значение RectLightProxy->LightFunctionConeAngleTangent
675     Записывает в LightInfoDataBufferPtr[OutputBufferLightIndex].Parameters значение FVector4f(Proxy->GetLightFunctionFadeDistance(), FMath::AsFloat(PackedLightInfoDataParams), FMath::AsFloat(PackedAtlasSlotMinUV), TanOuterAngle)
677     Операция — OutputBufferLightIndex++
681   Объявляет — const uint32 Float4Count = sizeof(FAtlasLightInfoData) / sizeof(FVector4f);
682   Записывает в RDGLightInfoDataBuffer значение CreateStructuredBuffer( GraphBuilder, TEXT("LightFunctionAtlasLightInfoData"), sizeof(FVector4f), Float4Count * InitialLightInfoDataLightCount, reinterpret_cast<void*>(LightInfoDataBufferPtr), InitialLightInfoDataSize, ERDGInitialDataFlags::NoCopy)
686   Записывает в LightFunctionAtlasGlobalParameters->LightInfoDataBuffer значение GraphBuilder.CreateSRV(RDGLightInfoDataBuffer, PF_A32B32G32R32F)
688   Вызывает ViewLightFunctionAtlasGlobalParametersArray.Add(LightFunctionAtlasGlobalParameters)
689   Вызывает ViewLightFunctionAtlasGlobalParametersUBArray.Add(GraphBuilder.CreateUniformBuffer(LightFunctionAtlasGlobalParameters))
```

<a id="sym-1532157"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AllocateTexture2DAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 693 · function

```
void LightFunctionAtlas::FLightFunctionAtlas::AllocateTexture2DAtlas(FRDGBuilder & GraphBuilder)
```

AST · строки 693–710

```
695 Объявляет — const uint32 AtlasSlotResolution = AtlasSetup.SlotResolution;
696 Объявляет — const float AtlasEdgeSize = AtlasSetup.EdgeSize;
697 Объявляет — uint32 AtlasResolution = AtlasSlotResolution * AtlasEdgeSize;
698 Объявляет — const uint32 MipCount = 1;
700 Объявляет — int32 LightFunctionAtlasFormat = GetLightFunctionAtlasFormat();
702 Записывает в RDGAtlasTexture2D значение GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D( FIntPoint(AtlasResolution, AtlasResolution), LightFunctionAtlasFormat == 0 ? PF_R8 : PF_R8G8B8A8, FClearValueBinding::Black, ETextureCreateFlags::UAV | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable, MipCount), TEXT("LightFunction.Atlas"), ERDGTextureFlags::MultiFrame)
```

<a id="sym-1532158"></a>

## LightFunctionAtlas::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 713 · function

```
FLightFunctionAtlasRenderParameters, LightFunctionAtlas::SHADER_PARAMETER_STRUCT_INCLUDE(FViewShaderParameters,View)
```

Границы Ctags · строки 713–795

```
719 Вызывает AllocateTexture2DAtlas(GraphBuilder)
721 Вызывает SCOPED_NAMED_EVENT(LightFunctionAtlasGeneration, FColor::Emerald)
722 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, LightFunctionAtlasGeneration, "LightFunctionAtlasGeneration")
723 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, LightFunctionAtlasGeneration)
725 Объявляет — FLightFunctionAtlasRenderParameters* PassParameters = GraphBuilder.AllocParameters<FLightFunctionAtlasRenderParameters>();
726 Записывает в PassParameters->View значение Views[0].GetShaderParameters()
727 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(RDGAtlasTexture2D, ERenderTargetLoadAction::ENoAction)
728 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LightFunctionAtlas Generation"), PassParameters, ERDGPassFlags::Raster, [PassParameters, &Views, this](FRDGAsyncTask, FRHICommandList& RHICmdList) { const uint32 AtlasSlotResolution = AtlasSetup.SlotResolution; const float AtlasEdgeSize = AtlasSetup.EdgeSize; uint32 AtlasResolution = AtlasSlotResolution * AtlasEdgeSize; // This always work because in this case we do not need anything from any view. const FViewInfo& View = Views[0]; // Render all light functions and update light info for (EffectiveLightFunctionSlot& Slot : EffectiveLightFunctionSlotArray) { const FMaterialRenderProxy* MaterialProxyForRendering = Slot.LightFunctionMaterial; if (MaterialProxyForRendering == nullptr) { continue; // This is to skip the unused slot at index 0 because index 0 disable the sampling from the light function atlas. } const FMaterial& Material = MaterialProxyForRendering->GetMaterialWithFallback(View.GetFeatureLevel(), MaterialProxyForRendering); RHICmdList.SetViewport(0.f, 0.f, 0.f, AtlasResolution, AtlasResolution, 1.f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; const FMaterialShaderMap* MaterialShaderMap = Material.GetRenderingThreadShaderMap(); TShaderMapRef<FPostProcessVS> VertexShader(View.ShaderMap); FLightFunctionAtlasSlotPS::FPermutationDomain PermutationVector; TShaderRef<FLightFunctionAtlasSlotPS> PixelShader = MaterialShaderMap->GetShader<FLightFunctionAtlasSlotPS>(PermutationVector); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); FVector2f LightFunctionTexelSize = FVector2f(1.0f / AtlasSlotResolution, 1.0f / AtlasSlotResolution); FVector4f SvPositionToUVScaleBias = FVector4f( 1.0f / float(AtlasSlotResolution - 1), 1.0f / float(AtlasSlotResolution - 1), float(Slot.Min.X) + 0.5f, float(Slot.Min.Y) + 0.5f); FLightFunctionAtlasSlotPS::FParameters PS = PixelShader->GetParameters(LightFunctionTexelSize, SvPositionToUVScaleBias); ClearUnusedGraphResources(PixelShader, &PS); SetShaderParametersMixedPS(RHICmdList, PixelShader, PS, View, MaterialProxyForRendering); FIntPoint RectSize = FIntPoint(Slot.Max.X - Slot.Min.X, Slot.Max.Y - Slot.Min.Y); DrawRectangle( RHICmdList, Slot.Min.X, Slot.Min.Y, RectSize.X, RectSize.Y, Slot.Min.X, Slot.Min.Y, RectSize.X, RectSize.Y, AtlasResolution, AtlasSlotResolution, VertexShader); } } )
```

<a id="sym-1532159"></a>

## LightFunctionAtlas::SHADER_PARAMETER_STRUCT_INCLUDE::__anon0f853a8c0302

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 733 · function

```
LightFunctionAtlas::SHADER_PARAMETER_STRUCT_INCLUDE::__anon0f853a8c0302(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 733–793

```
732 Захват лямбды — [PassParameters, &Views, this]
734 Объявляет — const uint32 AtlasSlotResolution = AtlasSetup.SlotResolution;
735 Объявляет — const float AtlasEdgeSize = AtlasSetup.EdgeSize;
736 Объявляет — uint32 AtlasResolution = AtlasSlotResolution * AtlasEdgeSize;
739 Объявляет — const FViewInfo& View = Views[0];
742 Перебор — for (EffectiveLightFunctionSlot& Slot : EffectiveLightFunctionSlotArray)
744   Объявляет — const FMaterialRenderProxy* MaterialProxyForRendering = Slot.LightFunctionMaterial;
745   Если (MaterialProxyForRendering == nullptr)
747     Переходит к следующей итерации — continue;
749   Объявляет — const FMaterial& Material = MaterialProxyForRendering->GetMaterialWithFallback(View.GetFeatureLevel(), MaterialProxyForRendering);
751   Вызывает RHICmdList.SetViewport(0.f, 0.f, 0.f, AtlasResolution, AtlasResolution, 1.f)
753   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
754   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
755   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
756   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
757   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
758   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
760   Объявляет — const FMaterialShaderMap* MaterialShaderMap = Material.GetRenderingThreadShaderMap();
761   Объявляет — TShaderMapRef<FPostProcessVS> VertexShader(View.ShaderMap);
763   Объявляет — FLightFunctionAtlasSlotPS::FPermutationDomain PermutationVector;
764   Объявляет — TShaderRef<FLightFunctionAtlasSlotPS> PixelShader = MaterialShaderMap->GetShader<FLightFunctionAtlasSlotPS>(PermutationVector);
766   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
767   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
768   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
770   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
772   Объявляет — FVector2f LightFunctionTexelSize = FVector2f(1.0f / AtlasSlotResolution, 1.0f / AtlasSlotResolution);
773   Объявляет — FVector4f SvPositionToUVScaleBias = FVector4f( 1.0f / float(AtlasSlotResolution - 1), 1.0f / float(AtlasSlotResolution - 1), float(Slot.Min.X) + 0.5f, float(Slot.Min.Y) + 0.5f);
777   Объявляет — FLightFunctionAtlasSlotPS::FParameters PS = PixelShader->GetParameters(LightFunctionTexelSize, SvPositionToUVScaleBias);
779   Вызывает ClearUnusedGraphResources(PixelShader, &PS)
780   Вызывает SetShaderParametersMixedPS(RHICmdList, PixelShader, PS, View, MaterialProxyForRendering)
782   Объявляет — FIntPoint RectSize = FIntPoint(Slot.Max.X - Slot.Min.X, Slot.Max.Y - Slot.Min.Y);
783   Вызывает DrawRectangle( RHICmdList, Slot.Min.X, Slot.Min.Y, RectSize.X, RectSize.Y, Slot.Min.X, Slot.Min.Y, RectSize.X, RectSize.Y, AtlasResolution, AtlasSlotResolution, VertexShader)
```

<a id="sym-1532160"></a>

## LightFunctionAtlas::FLightFunctionAtlas::IsOutOfSlots

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 797 · function

```
bool LightFunctionAtlas::FLightFunctionAtlas::IsOutOfSlots()
```

AST · строки 797–804

```
799 Ветка препроцессора — #if !UE_BUILD_SHIPPING
800   Возвращает LightCountSkippedDueToMissingAtlasSlot > 0
801   Ветка препроцессора — #else
802     Возвращает false
```

<a id="sym-1532161"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetOutOfSlotWarningMessage

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 806 · function

```
FString LightFunctionAtlas::FLightFunctionAtlas::GetOutOfSlotWarningMessage()
```

AST · строки 806–825

```
808 Ветка препроцессора — #if !UE_BUILD_SHIPPING
809   Если (!IsLightFunctionAtlasEnabled() || !GAreScreenMessagesEnabled)
811     Возвращает FString()
815   Если (LightCountSkippedDueToMissingAtlasSlot > 0)
817     Объявляет — FString Text = FString::Printf(TEXT("Light Functions Atlas:\n"));
818     Обновляет Text операцией += с FString::Printf(TEXT("  - %d light(s) will skip light functions due to out of atlas slot (see r.LightFunctionAtlas.Size).\n"), LightCountSkippedDueToMissingAtlasSlot)
819     Обновляет Text операцией += с FString::Printf(TEXT("  - %d light function material(s) have been skipped.\n"), SkippedLightFunctionsSet.Num())
821     Возвращает Text
824 Возвращает FString()
```

<a id="sym-1532162"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AddDebugVisualizationPasses

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 827 · function

```
FScreenPassTexture LightFunctionAtlas::FLightFunctionAtlas::AddDebugVisualizationPasses(FRDGBuilder & GraphBuilder,const FViewInfo & View,FScreenPassTexture & ScreenPassSceneColor,FScreenPassRenderTarget & OverrideOutput) const
```

AST · строки 827–1014

```
829 Объявляет — FScreenPassRenderTarget OutputRT = OverrideOutput;
831 Ветка препроцессора — #if WITH_EDITOR
833   Если (!IsLightFunctionAtlasEnabled())
835     Возвращает MoveTemp(OutputRT)
838   Если (!OutputRT.IsValid())
840     Записывает в OutputRT значение FScreenPassRenderTarget::CreateFromInput(GraphBuilder, ScreenPassSceneColor, View.GetOverwriteLoadAction(), TEXT("VisualizeLightFunctionAtlas"))
843   Если (ScreenPassSceneColor.Texture != OutputRT.GetRenderTargetBinding().GetTexture())
846     Вызывает AddDrawTexturePass( GraphBuilder, View, ScreenPassSceneColor.Texture, OutputRT.GetRenderTargetBinding().GetTexture(), FIntPoint::ZeroValue, OutputRT.GetRenderTargetBinding().GetTexture()->Desc.Extent, FIntPoint::ZeroValue, OutputRT.GetRenderTargetBinding().GetTexture()->Desc.Extent)
857   Объявляет — const uint32 AtlasSlotResolution = AtlasSetup.SlotResolution;
858   Объявляет — const float AtlasEdgeSize = AtlasSetup.EdgeSize;
859   Объявляет — const uint32 AtlasResolution = AtlasSlotResolution * AtlasEdgeSize;
861   Объявляет — const FIntPoint SrcPoint = FIntPoint::ZeroValue;
862   Объявляет — const FIntPoint SrcSize = FIntPoint(1, 1);
863   Объявляет — const FIntPoint DstPoint = FIntPoint(100, 100);
864   Объявляет — const FIntPoint DstSize = FIntPoint(512, 512);
866   Объявляет — const float DisplayResolutionRatio = float(DstSize.X) / float(AtlasResolution);
869   Вызывает AddDrawTexturePass( GraphBuilder, View, GSystemTextures.GetMidGreyDummy(GraphBuilder), OutputRT.GetRenderTargetBinding().GetTexture(), SrcPoint, SrcSize, DstPoint, DstSize)
879   Перебор — for (auto& AtlasSlot : EffectiveLightFunctionSlotArray)
881     Объявляет — const FIntPoint SlotDstPoint = FIntPoint(DstPoint.X + float(AtlasSlot.Min.X) * DisplayResolutionRatio, DstPoint.Y + float(AtlasSlot.Min.Y) * DisplayResolutionRatio);
882     Объявляет — const FIntPoint SlotDstSize = AtlasSlotResolution * DisplayResolutionRatio;
883     Вызывает AddDrawTexturePass( GraphBuilder, View, RDGAtlasTexture2D, OutputRT.GetRenderTargetBinding().GetTexture(), AtlasSlot.Min, AtlasSlot.Max-AtlasSlot.Min, SlotDstPoint, SlotDstSize)
895   Вызывает AddDrawCanvasPass(GraphBuilder, {}, View, FScreenPassRenderTarget(OutputRT, ERenderTargetLoadAction::ELoad), [&View, this, DstPoint, DstSize, AtlasResolution, DisplayResolutionRatio](FCanvas& Canvas) { FString Text; const float ViewPortWidth = float(View.ViewRect.Width()); const float ViewPortHeight = float(View.ViewRect.Height()); float DrawPosX = float(DstPoint.X + DstSize.X) + 30.0f; float DrawPosY = float(DstPoint.Y) + 10.0f; const float DPIScale = Canvas.GetDPIScale(); Canvas.SetBaseTransform(FMatrix(FScaleMatrix(DPIScale) * Canvas.CalcBaseTransform2D(Canvas.GetViewRect().Width(), Canvas.GetViewRect().Height()))); Canvas.DrawShadowedString(DstPoint.X + 180.0f, DstPoint.Y - 40.0f, TEXT("LIGHT FUNCTION ATLAS"), GEngine->GetLargeFont(), FLinearColor::White); Text = FString::Printf(TEXT("Slot Resolution = %dx%d  -  Size = %dx%d"), AtlasSetup.SlotResolution, AtlasSetup.SlotResolution, AtlasSetup.EdgeSize, AtlasSetup.EdgeSize); Canvas.DrawShadowedString(DstPoint.X + 130.0f, DstPoint.Y - 20.0f, *Text, GEngine->GetLargeFont(), FLinearColor::White); Text = FString::Printf(TEXT("Light Functions in atlas:         %d"), EffectiveLightFunctionSlotArray.Num()); Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), FLinearColor::White); DrawPosY += 20.0f; Text = FString::Printf(TEXT("Local Lights sampling atlas: %d"), EffectiveLocalLightSlotArray.Num() - 1); // minus one because we add a dummy light at slot 0 using AddLightSlot(nullptr, 0); Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), FLinearColor::White); DrawPosY += 40.0f; uint32 LightFunctionAtlasSlotIndex = 0; for (auto& AtlasSlot : EffectiveLightFunctionSlotArray) { const FMaterialRenderProxy* LightFunctionMaterial = AtlasSlot.LightFunctionMaterial; check(LightFunctionMaterial); const FString& MaterialName = LightFunctionMaterial->GetMaterialName(); const uint32 LFMaterialUniqueID = LightFunctionMaterial->GetMaterialInterface() ? MurmurFinalize32(MurmurFinalize32(LightFunctionMaterial->GetMaterialInterface()->GetUniqueID())) : 0xFFFFFFFF; const FLinearColor MaterialColor(FColor(LFMaterialUniqueID & 0xFF, (LFMaterialUniqueID >> 8) & 0xFF, (LFMaterialUniqueID >> 16) & 0xFF)); const FLinearColor WarningColor(1.0f, 100.0f / 255.0f, 20.0f / 255.0f); uint32 LightCountUsingThisMaterial = 0; for (auto& LocalLight : EffectiveLocalLightSlotArray) { LightCountUsingThisMaterial += ((LocalLight.LightSceneInfo != nullptr) && (LocalLight.LightFunctionAtlasSlotIndex == LightFunctionAtlasSlotIndex)) ? 1 : 0; } // Draw the light function material Canvas.DrawTile(DrawPosX - 20.0f, DrawPosY, 15.0f, 15.0f, 0.0f, 0.0f, 1.0f, 1.0f, MaterialColor, nullptr, false); Text = FString::Printf(TEXT("%2d"), LightCountUsingThisMaterial); Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), MaterialColor); FString MaterialDetails; const bool bDefaultMaterialSpecified = LightFunctionMaterial->GetFallback(View.GetFeatureLevel()) == nullptr; if (bDefaultMaterialSpecified) { MaterialDetails = TEXT("[Default Material]   "); } const bool bMaterialCompilationFailed= !bDefaultMaterialSpecified && LightFunctionMaterial->GetIncompleteMaterialWithFallback(View.GetFeatureLevel()).IsDefaultMaterial(); if (bMaterialCompilationFailed) { MaterialDetails = TEXT("[Compilation Failed] "); } Text = FString::Printf(TEXT("lights - %s"), *MaterialName); if (!MaterialDetails.IsEmpty()) { Canvas.DrawShadowedString(DrawPosX + 20, DrawPosY, *MaterialDetails, GEngine->GetLargeFont(), WarningColor); Canvas.DrawShadowedString(DrawPosX + 140, DrawPosY, *Text, GEngine->GetLargeFont(), MaterialColor); } else { Canvas.DrawShadowedString(DrawPosX + 20, DrawPosY, *Text, GEngine->GetLargeFont(), MaterialColor); } // Draw a line around the corresponding atlas tile auto OutLineAtlasSlot = [&](float X0, float Y0, float X1, float Y1) { FCanvasLineItem LineItem( FIntPoint(DstPoint.X + X0 * DisplayResolutionRatio, DstPoint.Y + Y0 * DisplayResolutionRatio), FIntPoint(DstPoint.X + X1 * DisplayResolutionRatio, DstPoint.Y + Y1 * DisplayResolutionRatio)); LineItem.LineThickness = 4.0f; LineItem.SetColor(MaterialColor); Canvas.DrawItem(LineItem); }; OutLineAtlasSlot(AtlasSlot.Min.X + 2, AtlasSlot.Min.Y + 2, AtlasSlot.Max.X - 2, AtlasSlot.Min.Y + 2); OutLineAtlasSlot(AtlasSlot.Max.X - 2, AtlasSlot.Min.Y + 2, AtlasSlot.Max.X - 2, AtlasSlot.Max.Y - 2); OutLineAtlasSlot(AtlasSlot.Max.X - 2, AtlasSlot.Max.Y - 2, AtlasSlot.Min.X + 2, AtlasSlot.Max.Y - 2); OutLineAtlasSlot(AtlasSlot.Min.X + 2, AtlasSlot.Max.Y - 2, AtlasSlot.Min.X + 2, AtlasSlot.Min.Y + 2); DrawPosY += 20.0f; LightFunctionAtlasSlotIndex++; } DrawPosY += 50.0f; // Now display incompatible materials Text = FString::Printf(TEXT("Light functions not compatible with the atlas:   %d"), NonCompatibleLightFunctionMaterials.Num()); Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), FLinearColor::White); DrawPosY += 20.0f; Text = FString::Printf(TEXT("Local Lights with light function not in the atlas: %d"), LightCountWithLFMaterialsNotSamplingAtlas); Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), FLinearColor::White); DrawPosY += 40.0f; for (auto& NotCompatibleMaterial : NonCompatibleLightFunctionMaterials) { const uint32 LFMaterialUniqueID = MurmurFinalize32(MurmurFinalize32(NotCompatibleMaterial.Value->GetUniqueID())); const FLinearColor MaterialColor(FColor(LFMaterialUniqueID & 0xFF, (LFMaterialUniqueID >> 8) & 0xFF, (LFMaterialUniqueID >> 16) & 0xFF)); Canvas.DrawTile(DrawPosX - 20.0f, DrawPosY, 15.0f, 15.0f, 0.0f, 0.0f, 1.0f, 1.0f, MaterialColor, nullptr, false); Text = FString::Printf(TEXT("lights - %s"), *NotCompatibleMaterial.Value->GetRenderProxy()->GetMaterialName()); Canvas.DrawShadowedString(DrawPosX + 20, DrawPosY, *Text, GEngine->GetLargeFont(), MaterialColor); DrawPosY += 20.0f; } })
1013 Возвращает MoveTemp(OutputRT)
```

<a id="sym-1532163"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AddDebugVisualizationPasses::__anon0f853a8c0402

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 897 · function

```
LightFunctionAtlas::FLightFunctionAtlas::AddDebugVisualizationPasses::__anon0f853a8c0402(FCanvas& Canvas)
```

Лямбда AST · строки 897–1009

```
896 Захват лямбды — [&View, this, DstPoint, DstSize, AtlasResolution, DisplayResolutionRatio]
898 Объявляет — FString Text;
900 Объявляет — const float ViewPortWidth = float(View.ViewRect.Width());
901 Объявляет — const float ViewPortHeight = float(View.ViewRect.Height());
902 Объявляет — float DrawPosX = float(DstPoint.X + DstSize.X) + 30.0f;
903 Объявляет — float DrawPosY = float(DstPoint.Y) + 10.0f;
905 Объявляет — const float DPIScale = Canvas.GetDPIScale();
906 Вызывает Canvas.SetBaseTransform(FMatrix(FScaleMatrix(DPIScale) * Canvas.CalcBaseTransform2D(Canvas.GetViewRect().Width(), Canvas.GetViewRect().Height())))
908 Вызывает Canvas.DrawShadowedString(DstPoint.X + 180.0f, DstPoint.Y - 40.0f, TEXT("LIGHT FUNCTION ATLAS"), GEngine->GetLargeFont(), FLinearColor::White)
910 Записывает в Text значение FString::Printf(TEXT("Slot Resolution = %dx%d  -  Size = %dx%d"), AtlasSetup.SlotResolution, AtlasSetup.SlotResolution, AtlasSetup.EdgeSize, AtlasSetup.EdgeSize)
911 Вызывает Canvas.DrawShadowedString(DstPoint.X + 130.0f, DstPoint.Y - 20.0f, *Text, GEngine->GetLargeFont(), FLinearColor::White)
913 Записывает в Text значение FString::Printf(TEXT("Light Functions in atlas:         %d"), EffectiveLightFunctionSlotArray.Num())
914 Вызывает Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), FLinearColor::White)
915 Обновляет DrawPosY операцией += с 20.0f
917 Записывает в Text значение FString::Printf(TEXT("Local Lights sampling atlas: %d"), EffectiveLocalLightSlotArray.Num() - 1)
918 Вызывает Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), FLinearColor::White)
919 Обновляет DrawPosY операцией += с 40.0f
921 Объявляет — uint32 LightFunctionAtlasSlotIndex = 0;
922 Перебор — for (auto& AtlasSlot : EffectiveLightFunctionSlotArray)
924   Объявляет — const FMaterialRenderProxy* LightFunctionMaterial = AtlasSlot.LightFunctionMaterial;
925   Вызывает check(LightFunctionMaterial)
927   Объявляет — const FString& MaterialName = LightFunctionMaterial->GetMaterialName();
928   Объявляет — const uint32 LFMaterialUniqueID = LightFunctionMaterial->GetMaterialInterface() ? MurmurFinalize32(MurmurFinalize32(LightFunctionMaterial->GetMaterialInterface()->GetUniqueID())) : 0xFFFFFFFF;
930   Объявляет — const FLinearColor MaterialColor(FColor(LFMaterialUniqueID & 0xFF, (LFMaterialUniqueID >> 8) & 0xFF, (LFMaterialUniqueID >> 16) & 0xFF));
931   Объявляет — const FLinearColor WarningColor(1.0f, 100.0f / 255.0f, 20.0f / 255.0f);
933   Объявляет — uint32 LightCountUsingThisMaterial = 0;
934   Перебор — for (auto& LocalLight : EffectiveLocalLightSlotArray)
936     Обновляет LightCountUsingThisMaterial операцией += с ((LocalLight.LightSceneInfo != nullptr) && (LocalLight.LightFunctionAtlasSlotIndex == LightFunctionAtlasSlotIndex)) ? 1 : 0
940   Вызывает Canvas.DrawTile(DrawPosX - 20.0f, DrawPosY, 15.0f, 15.0f, 0.0f, 0.0f, 1.0f, 1.0f, MaterialColor, nullptr, false)
942   Записывает в Text значение FString::Printf(TEXT("%2d"), LightCountUsingThisMaterial)
943   Вызывает Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), MaterialColor)
945   Объявляет — FString MaterialDetails;
946   Объявляет — const bool bDefaultMaterialSpecified = LightFunctionMaterial->GetFallback(View.GetFeatureLevel()) == nullptr;
947   Если (bDefaultMaterialSpecified)
949     Записывает в MaterialDetails значение TEXT("[Default Material]   ")
951   Объявляет — const bool bMaterialCompilationFailed= !bDefaultMaterialSpecified && LightFunctionMaterial->GetIncompleteMaterialWithFallback(View.GetFeatureLevel()).IsDefaultMaterial();
952   Если (bMaterialCompilationFailed)
954     Записывает в MaterialDetails значение TEXT("[Compilation Failed] ")
957   Записывает в Text значение FString::Printf(TEXT("lights - %s"), *MaterialName)
958   Если (!MaterialDetails.IsEmpty())
960     Вызывает Canvas.DrawShadowedString(DrawPosX + 20, DrawPosY, *MaterialDetails, GEngine->GetLargeFont(), WarningColor)
961     Вызывает Canvas.DrawShadowedString(DrawPosX + 140, DrawPosY, *Text, GEngine->GetLargeFont(), MaterialColor)
963   Иначе
965     Вызывает Canvas.DrawShadowedString(DrawPosX + 20, DrawPosY, *Text, GEngine->GetLargeFont(), MaterialColor)
969   Объявляет — auto OutLineAtlasSlot = [&](float X0, float Y0, float X1, float Y1) { FCanvasLineItem LineItem( FIntPoint(DstPoint.X + X0 * DisplayResolutionRatio, DstPoint.Y + Y0 * DisplayResolutionRatio), FIntPoint(DstPoint.X + X1 * DisplayResolutionRatio, DstPoint.Y + Y1 * DisplayResolutionRatio)); LineItem.LineThickness = 4.0f; LineItem.SetColor(MaterialColor); Canvas.DrawItem(LineItem); };
978   Вызывает OutLineAtlasSlot(AtlasSlot.Min.X + 2, AtlasSlot.Min.Y + 2, AtlasSlot.Max.X - 2, AtlasSlot.Min.Y + 2)
979   Вызывает OutLineAtlasSlot(AtlasSlot.Max.X - 2, AtlasSlot.Min.Y + 2, AtlasSlot.Max.X - 2, AtlasSlot.Max.Y - 2)
980   Вызывает OutLineAtlasSlot(AtlasSlot.Max.X - 2, AtlasSlot.Max.Y - 2, AtlasSlot.Min.X + 2, AtlasSlot.Max.Y - 2)
981   Вызывает OutLineAtlasSlot(AtlasSlot.Min.X + 2, AtlasSlot.Max.Y - 2, AtlasSlot.Min.X + 2, AtlasSlot.Min.Y + 2)
983   Обновляет DrawPosY операцией += с 20.0f
984   Операция — LightFunctionAtlasSlotIndex++
987 Обновляет DrawPosY операцией += с 50.0f
990 Записывает в Text значение FString::Printf(TEXT("Light functions not compatible with the atlas:   %d"), NonCompatibleLightFunctionMaterials.Num())
991 Вызывает Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), FLinearColor::White)
992 Обновляет DrawPosY операцией += с 20.0f
994 Записывает в Text значение FString::Printf(TEXT("Local Lights with light function not in the atlas: %d"), LightCountWithLFMaterialsNotSamplingAtlas)
995 Вызывает Canvas.DrawShadowedString(DrawPosX, DrawPosY, *Text, GEngine->GetLargeFont(), FLinearColor::White)
996 Обновляет DrawPosY операцией += с 40.0f
998 Перебор — for (auto& NotCompatibleMaterial : NonCompatibleLightFunctionMaterials)
1000   Объявляет — const uint32 LFMaterialUniqueID = MurmurFinalize32(MurmurFinalize32(NotCompatibleMaterial.Value->GetUniqueID()));
1001   Объявляет — const FLinearColor MaterialColor(FColor(LFMaterialUniqueID & 0xFF, (LFMaterialUniqueID >> 8) & 0xFF, (LFMaterialUniqueID >> 16) & 0xFF));
1003   Вызывает Canvas.DrawTile(DrawPosX - 20.0f, DrawPosY, 15.0f, 15.0f, 0.0f, 0.0f, 1.0f, 1.0f, MaterialColor, nullptr, false)
1005   Записывает в Text значение FString::Printf(TEXT("lights - %s"), *NotCompatibleMaterial.Value->GetRenderProxy()->GetMaterialName())
1006   Вызывает Canvas.DrawShadowedString(DrawPosX + 20, DrawPosY, *Text, GEngine->GetLargeFont(), MaterialColor)
1007   Обновляет DrawPosY операцией += с 20.0f
```

<a id="sym-1532164"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AddDebugVisualizationPasses::__anon0f853a8c0402::__anon0f853a8c0502

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 970 · function

```
LightFunctionAtlas::FLightFunctionAtlas::AddDebugVisualizationPasses::__anon0f853a8c0402::__anon0f853a8c0502(float X0, float Y0, float X1, float Y1)
```

Лямбда AST · строки 970–977

```
969 Захват лямбды — [&]
971 Объявляет — FCanvasLineItem LineItem( FIntPoint(DstPoint.X + X0 * DisplayResolutionRatio, DstPoint.Y + Y0 * DisplayResolutionRatio), FIntPoint(DstPoint.X + X1 * DisplayResolutionRatio, DstPoint.Y + Y1 * DisplayResolutionRatio));
974 Записывает в LineItem.LineThickness значение 4.0f
975 Вызывает LineItem.SetColor(MaterialColor)
976 Вызывает Canvas.DrawItem(LineItem)
```

<a id="sym-1532165"></a>

## LightFunctionAtlas::IsEnabled

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 1016 · function

```
bool LightFunctionAtlas::IsEnabled(const FViewInfo & InView,ELightFunctionAtlasSystem In)
```

Возвращает результат InView.LightFunctionAtlasViewData.UsesLightFunctionAtlas с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1016–1019

```
1018 Возвращает InView.LightFunctionAtlasViewData.UsesLightFunctionAtlas(In)
```

<a id="sym-1532166"></a>

## LightFunctionAtlas::IsEnabled

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 1021 · function

```
bool LightFunctionAtlas::IsEnabled(const FScene & InScene,ELightFunctionAtlasSystem In)
```

Возвращает результат InScene.LightFunctionAtlasSceneData.UsesLightFunctionAtlas с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает InScene.LightFunctionAtlasSceneData.UsesLightFunctionAtlas(In)
```

<a id="sym-1532167"></a>

## LightFunctionAtlas::OnRenderBegin

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 1026 · function

```
void LightFunctionAtlas::OnRenderBegin(FLightFunctionAtlas & In,FScene & InScene,TArray<FViewInfo> & InViews,const FViewFamilyInfo & InViewFamily)
```

AST · строки 1026–1029

```
1028 Вызывает In.BeginSceneFrame(InViewFamily, InViews, InScene.LightFunctionAtlasSceneData, ShouldRenderVolumetricFog(&InScene, InViewFamily))
```

<a id="sym-1532168"></a>

## LightFunctionAtlas::BindGlobalParameters

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 1031 · function

```
TRDGUniformBufferRef<FLightFunctionAtlasGlobalParameters> LightFunctionAtlas::BindGlobalParameters(FRDGBuilder & GraphBuilder,const FViewInfo & InView)
```

AST · строки 1031–1034

```
1033 Возвращает InView.LightFunctionAtlasViewData.GetLightFunctionAtlas()->GetLightFunctionAtlasGlobalParameters(GraphBuilder, InView.LightFunctionAtlasViewData.GetViewIndex())
```

<a id="sym-1532169"></a>

## LightFunctionAtlas::GetGlobalParametersStruct

Source/Runtime/Renderer/Private/LightFunctionAtlas.cpp, строка 1036 · function

```
FLightFunctionAtlasGlobalParameters * LightFunctionAtlas::GetGlobalParametersStruct(FRDGBuilder & GraphBuilder,const FViewInfo & InView)
```

AST · строки 1036–1046

```
1038 Если (FLightFunctionAtlas* LightFunctionAtlas = InView.LightFunctionAtlasViewData.GetLightFunctionAtlas())
1040   Возвращает LightFunctionAtlas->GetLightFunctionAtlasGlobalParametersStruct(GraphBuilder, InView.LightFunctionAtlasViewData.GetViewIndex())
1042 Иначе
1044   Возвращает FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParametersStruct(GraphBuilder)
```

<a id="sym-1532170"></a>

## LightFunctionAtlas::FLightFunctionAtlasSceneData::SetData

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 50 · function

```
void LightFunctionAtlas::FLightFunctionAtlasSceneData::SetData(FLightFunctionAtlas * InLightFunctionAtlas,bool bInLightFunctionAtlasEnabled)
```

AST · строки 50–54

```
52 Записывает в LightFunctionAtlas значение InLightFunctionAtlas
53 Записывает в bLightFunctionAtlasEnabled значение bInLightFunctionAtlasEnabled
```

<a id="sym-1532171"></a>

## LightFunctionAtlas::FLightFunctionAtlasSceneData::AddSystem

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 56 · function

```
void LightFunctionAtlas::FLightFunctionAtlasSceneData::AddSystem(ELightFunctionAtlasSystem In)
```

AST · строки 56–59

```
58 Обновляет SystemFlags операцией |= с 1u << uint32(In)
```

<a id="sym-1532172"></a>

## LightFunctionAtlas::FLightFunctionAtlasSceneData::ClearSystems

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 61 · function

```
void LightFunctionAtlas::FLightFunctionAtlasSceneData::ClearSystems()
```

Выполняет присваивание SystemFlags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в SystemFlags значение 0
```

<a id="sym-1532173"></a>

## LightFunctionAtlas::FLightFunctionAtlasSceneData::GetLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 66 · function

```
FLightFunctionAtlas * LightFunctionAtlas::FLightFunctionAtlasSceneData::GetLightFunctionAtlas() const
```

AST · строки 66–66

```
66 Возвращает LightFunctionAtlas
```

<a id="sym-1532174"></a>

## LightFunctionAtlas::FLightFunctionAtlasSceneData::UsesLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 67 · function

```
bool LightFunctionAtlas::FLightFunctionAtlasSceneData::UsesLightFunctionAtlas(ELightFunctionAtlasSystem In) const
```

AST · строки 67–67

```
67 Возвращает (SystemFlags & (1u<<uint32(In))) != 0
```

<a id="sym-1532175"></a>

## LightFunctionAtlas::FLightFunctionAtlasSceneData::GetLightFunctionAtlasEnabled

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 68 · function

```
bool LightFunctionAtlas::FLightFunctionAtlasSceneData::GetLightFunctionAtlasEnabled() const
```

AST · строки 68–68

```
68 Возвращает bLightFunctionAtlasEnabled
```

<a id="sym-1532176"></a>

## LightFunctionAtlas::FLightFunctionAtlasViewData::FLightFunctionAtlasViewData

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 78 · function

```
LightFunctionAtlas::FLightFunctionAtlasViewData::FLightFunctionAtlasViewData()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1532177"></a>

## LightFunctionAtlas::FLightFunctionAtlasViewData::FLightFunctionAtlasViewData

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 79 · function

```
LightFunctionAtlas::FLightFunctionAtlasViewData::FLightFunctionAtlasViewData(FLightFunctionAtlasSceneData * InSceneData,uint32 InViewIndex)
```

AST · строки 79–79

```
79 Инициализирует — : SceneData(InSceneData), ViewIndex(InViewIndex)
79 Пустое тело функции.
```

<a id="sym-1532178"></a>

## LightFunctionAtlas::FLightFunctionAtlasViewData::GetLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 81 · function

```
FLightFunctionAtlas * LightFunctionAtlas::FLightFunctionAtlasViewData::GetLightFunctionAtlas() const
```

AST · строки 81–81

```
81 Возвращает SceneData ? SceneData->GetLightFunctionAtlas() : nullptr
```

<a id="sym-1532179"></a>

## LightFunctionAtlas::FLightFunctionAtlasViewData::GetLightFunctionAtlasEnabled

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 82 · function

```
bool LightFunctionAtlas::FLightFunctionAtlasViewData::GetLightFunctionAtlasEnabled() const
```

AST · строки 82–82

```
82 Возвращает SceneData ? SceneData->GetLightFunctionAtlasEnabled() : false
```

<a id="sym-1532180"></a>

## LightFunctionAtlas::FLightFunctionAtlasViewData::UsesLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 83 · function

```
bool LightFunctionAtlas::FLightFunctionAtlasViewData::UsesLightFunctionAtlas(ELightFunctionAtlasSystem In) const
```

AST · строки 83–83

```
83 Возвращает SceneData ? SceneData->UsesLightFunctionAtlas(In) : false
```

<a id="sym-1532181"></a>

## LightFunctionAtlas::FLightFunctionAtlasViewData::GetViewIndex

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 84 · function

```
uint32 LightFunctionAtlas::FLightFunctionAtlasViewData::GetViewIndex() const
```

AST · строки 84–84

```
84 Возвращает ViewIndex
```

<a id="sym-1532182"></a>

## LightFunctionAtlas::FLightFunctionSlotKey::FLightFunctionSlotKey

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 97 · function

```
LightFunctionAtlas::FLightFunctionSlotKey::FLightFunctionSlotKey()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1532183"></a>

## LightFunctionAtlas::FLightFunctionSlotKey::FLightFunctionSlotKey

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 99 · prototype

```
LightFunctionAtlas::FLightFunctionSlotKey::FLightFunctionSlotKey(FLightSceneInfo * InLightSceneInfo)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532140)

<a id="sym-1532184"></a>

## LightFunctionAtlas::FLightFunctionSlotKey::operator ==

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 101 · function

```
bool LightFunctionAtlas::FLightFunctionSlotKey::operator ==(const FLightFunctionSlotKey & Other) const
```

Результат определяет оператор == для левого операнда Other.LFMaterialUniqueID и правого операнда LFMaterialUniqueID.

AST · строки 101–104

```
103 Возвращает Other.LFMaterialUniqueID == LFMaterialUniqueID
```

<a id="sym-1532185"></a>

## LightFunctionAtlas::GetTypeHash

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 107 · function

```
uint32 LightFunctionAtlas::GetTypeHash(FLightFunctionSlotKey Key)
```

AST · строки 107–110

```
109 Возвращает ::GetTypeHash(Key.LFMaterialUniqueID)
```

<a id="sym-1532186"></a>

## LightFunctionAtlas::FLightFunctionAtlas::FLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 138 · prototype

```
LightFunctionAtlas::FLightFunctionAtlas::FLightFunctionAtlas()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532141)

<a id="sym-1532187"></a>

## LightFunctionAtlas::FLightFunctionAtlas::~FLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 139 · prototype

```
LightFunctionAtlas::FLightFunctionAtlas::~FLightFunctionAtlas()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532142)

<a id="sym-1532188"></a>

## LightFunctionAtlas::FLightFunctionAtlas::IsLightFunctionAtlasEnabled

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 141 · function

```
bool LightFunctionAtlas::FLightFunctionAtlas::IsLightFunctionAtlasEnabled() const
```

AST · строки 141–141

```
141 Возвращает bLightFunctionAtlasEnabled
```

<a id="sym-1532189"></a>

## LightFunctionAtlas::FLightFunctionAtlas::ClearEmptySceneFrame

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 143 · prototype

```
void LightFunctionAtlas::FLightFunctionAtlas::ClearEmptySceneFrame(FViewInfo * View=nullptr,uint32 ViewIndex=0,FLightFunctionAtlasSceneData * LightFunctionAtlasSceneData=nullptr)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532144)

<a id="sym-1532190"></a>

## LightFunctionAtlas::FLightFunctionAtlas::BeginSceneFrame

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 145 · prototype

```
void LightFunctionAtlas::FLightFunctionAtlas::BeginSceneFrame(const FViewFamilyInfo & ViewFamily,TArray<FViewInfo> & Views,FLightFunctionAtlasSceneData & LightFunctionAtlasSceneData,bool bShouldRenderVolumetricFog)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532145)

<a id="sym-1532191"></a>

## LightFunctionAtlas::FLightFunctionAtlas::UpdateRegisterLightSceneInfo

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 147 · prototype

```
void LightFunctionAtlas::FLightFunctionAtlas::UpdateRegisterLightSceneInfo(FLightSceneInfo * LightSceneInfo)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532143)

<a id="sym-1532192"></a>

## LightFunctionAtlas::FLightFunctionAtlas::UpdateLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 149 · prototype

```
void LightFunctionAtlas::FLightFunctionAtlas::UpdateLightFunctionAtlas(const TArray<FViewInfo> & Views)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532146)

<a id="sym-1532193"></a>

## LightFunctionAtlas::FLightFunctionAtlas::RenderLightFunctionAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 151 · prototype

```
void LightFunctionAtlas::FLightFunctionAtlas::RenderLightFunctionAtlas(FRDGBuilder & GraphBuilder,TArray<FViewInfo> & Views)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532156)

<a id="sym-1532194"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AddDebugVisualizationPasses

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 154 · prototype

```
FScreenPassTexture LightFunctionAtlas::FLightFunctionAtlas::AddDebugVisualizationPasses(FRDGBuilder & GraphBuilder,const FViewInfo & View,FScreenPassTexture & ScreenPassSceneColor,FScreenPassRenderTarget & OverrideOutput) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532162)

<a id="sym-1532195"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetLightFunctionAtlasGlobalParametersStruct

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 156 · prototype

```
FLightFunctionAtlasGlobalParameters * LightFunctionAtlas::FLightFunctionAtlas::GetLightFunctionAtlasGlobalParametersStruct(FRDGBuilder & GraphBuilder,uint32 ViewIndex)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532152)

<a id="sym-1532196"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetLightFunctionAtlasGlobalParameters

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 157 · prototype

```
TRDGUniformBufferRef<FLightFunctionAtlasGlobalParameters> LightFunctionAtlas::FLightFunctionAtlas::GetLightFunctionAtlasGlobalParameters(FRDGBuilder & GraphBuilder,uint32 ViewIndex)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532153)

<a id="sym-1532197"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParametersStruct

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 159 · prototype

```
FLightFunctionAtlasGlobalParameters * LightFunctionAtlas::FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParametersStruct(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532154)

<a id="sym-1532198"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParameters

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 160 · prototype

```
TRDGUniformBufferRef<FLightFunctionAtlasGlobalParameters> LightFunctionAtlas::FLightFunctionAtlas::GetDefaultLightFunctionAtlasGlobalParameters(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532155)

<a id="sym-1532199"></a>

## LightFunctionAtlas::FLightFunctionAtlas::IsOutOfSlots

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 162 · prototype

```
bool LightFunctionAtlas::FLightFunctionAtlas::IsOutOfSlots()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532160)

<a id="sym-1532200"></a>

## LightFunctionAtlas::FLightFunctionAtlas::GetOutOfSlotWarningMessage

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 163 · prototype

```
FString LightFunctionAtlas::FLightFunctionAtlas::GetOutOfSlotWarningMessage()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532161)

<a id="sym-1532201"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 167 · prototype

```
void LightFunctionAtlas::FLightFunctionAtlas::AllocateAtlasSlots(const TArray<FViewInfo> & Views)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532147)

<a id="sym-1532202"></a>

## LightFunctionAtlas::FLightFunctionAtlas::AllocateTexture2DAtlas

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 169 · prototype

```
void LightFunctionAtlas::FLightFunctionAtlas::AllocateTexture2DAtlas(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532157)

<a id="sym-1532203"></a>

## LightFunctionAtlas::FLightFunctionAtlas::RenderAtlasSlots

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 171 · prototype

```
void LightFunctionAtlas::FLightFunctionAtlas::RenderAtlasSlots(FRDGBuilder & GraphBuilder,const TArray<FViewInfo> & Views)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 592](symbols-1533.md#sym-1532156)

<a id="sym-1532204"></a>

## LightFunctionAtlas::IsEnabled

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 222 · prototype

```
bool LightFunctionAtlas::IsEnabled(const FViewInfo & InView,ELightFunctionAtlasSystem In)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532165)

<a id="sym-1532205"></a>

## LightFunctionAtlas::IsEnabled

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 223 · prototype

```
bool LightFunctionAtlas::IsEnabled(const FScene & InScene,ELightFunctionAtlasSystem In)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532166)

<a id="sym-1532206"></a>

## LightFunctionAtlas::OnRenderBegin

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 224 · prototype

```
void LightFunctionAtlas::OnRenderBegin(FLightFunctionAtlas & In,FScene & InScene,TArray<FViewInfo> & Views,const FViewFamilyInfo & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532167)

<a id="sym-1532207"></a>

## LightFunctionAtlas::BindGlobalParameters

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 227 · prototype

```
TRDGUniformBufferRef<FLightFunctionAtlasGlobalParameters> LightFunctionAtlas::BindGlobalParameters(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532168)

<a id="sym-1532208"></a>

## LightFunctionAtlas::GetGlobalParametersStruct

Source/Runtime/Renderer/Private/LightFunctionAtlas.h, строка 228 · prototype

```
FLightFunctionAtlasGlobalParameters * LightFunctionAtlas::GetGlobalParametersStruct(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532169)

<a id="sym-1532209"></a>

## FLightFunctionVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 41 · prototype

```
FLightFunctionVS::DECLARE_SHADER_TYPE(FLightFunctionVS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1532210"></a>

## FLightFunctionVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 49 · function

```
bool FLightFunctionVS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

AST · строки 49–52

```
51 Возвращает Parameters.MaterialParameters.MaterialDomain == MD_LightFunction && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532211"></a>

## FLightFunctionVS::FLightFunctionVS

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 54 · function

```
FLightFunctionVS::FLightFunctionVS()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1532212"></a>

## FLightFunctionVS::FLightFunctionVS

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 55 · function

```
FLightFunctionVS::FLightFunctionVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 55–59

```
56 Инициализирует — : FMaterialShader(Initializer)
58 Вызывает StencilingGeometryParameters.Bind(Initializer.ParameterMap)
```

<a id="sym-1532213"></a>

## FLightFunctionVS::SetParameters

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 61 · function

```
void FLightFunctionVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FLightSceneInfo * LightSceneInfo)
```

AST · строки 61–76

```
63 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
67 Объявляет — FSphere LightBounds = LightSceneInfo->Proxy->GetBoundingSphere();
68 Если (LightSceneInfo->Proxy->GetLightType() == LightType_Directional)
70   Записывает в LightBounds.Center значение View.ViewMatrices.GetViewOrigin()
73 Объявляет — FVector4f StencilingSpherePosAndScale;
74 Вызывает StencilingGeometry::GStencilSphereVertexBuffer.CalcTransform(StencilingSpherePosAndScale, LightBounds, View.ViewMatrices.GetPreViewTranslation())
75 Вызывает StencilingGeometryParameters.Set(BatchedParameters, (FVector4f)StencilingSpherePosAndScale)
```

<a id="sym-1532214"></a>

## FLightFunctionVS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 79 · prototype

```
FLightFunctionVS::LAYOUT_FIELD(FStencilingGeometryShaderParameters,StencilingGeometryParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532215"></a>

## LightFunctionSvPositionToLightTransform

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 84 · function

```
void LightFunctionSvPositionToLightTransform(FMatrix44f & OutMatrix,const FViewInfo & View,const FLightSceneInfo & LightSceneInfo)
```

AST · строки 84–111

```
86 Объявляет — const FVector Scale = LightSceneInfo.Proxy->GetLightFunctionScale();
88 Объявляет — const FVector InverseScale = FVector(1.0 / Scale.Z, 1.0 / Scale.Y, 1.0 / Scale.X);
89 Объявляет — const FMatrix WorldToLight = LightSceneInfo.Proxy->GetWorldToLight() * FScaleMatrix(InverseScale);
90 Объявляет — const FVector2D InvViewSize = FVector2D(1.0 / View.ViewRect.Width(), 1.0 / View.ViewRect.Height());
96 Объявляет — const double Mx = 2.0 * InvViewSize.X;
97 Объявляет — const double My = -2.0 * InvViewSize.Y;
98 Объявляет — const double Ax = -1.0 - 2.0 * View.ViewRect.Min.X * InvViewSize.X;
99 Объявляет — const double Ay = 1.0 + 2.0 * View.ViewRect.Min.Y * InvViewSize.Y;
102 Объявляет — const FMatrix SvPositionToLightValue = FMatrix( FPlane(Mx, 0, 0, 0), FPlane(0, My, 0, 0), FPlane(0, 0, 1, 0), FPlane(Ax, Ay, 0, 1) ) * View.ViewMatrices.GetClipToWorld() * WorldToLight;
110 Записывает в OutMatrix значение FMatrix44f(SvPositionToLightValue)
```

<a id="sym-1532216"></a>

## GetCamRelativeLightPosition

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 113 · function

```
FVector3f GetCamRelativeLightPosition(const FViewMatrices & ViewMatrices,const FLightSceneInfo & LightSceneInfo)
```

AST · строки 113–123

```
115 Если (LightSceneInfo.Type == LightType_Directional)
117   Возвращает FVector3f::Zero()
120 Объявляет — FVector CameraPosition = ViewMatrices.GetViewOrigin();
121 Объявляет — FVector LightOrigin = LightSceneInfo.Proxy->GetOrigin();
122 Возвращает FVector3f(LightOrigin - CameraPosition)
```

<a id="sym-1532217"></a>

## FLightFunctionPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 130 · prototype

```
FLightFunctionPS::DECLARE_SHADER_TYPE(FLightFunctionPS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1532218"></a>

## FLightFunctionPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 137 · function

```
bool FLightFunctionPS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

AST · строки 137–140

```
139 Возвращает Parameters.MaterialParameters.MaterialDomain == MD_LightFunction && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532219"></a>

## FLightFunctionPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 142 · function

```
void FLightFunctionPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 142–147

```
144 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
145 Вызывает OutEnvironment.SetDefine(TEXT("SUBSTRATE_INLINE_SHADING"), 1)
146 Вызывает OutEnvironment.SetDefine(TEXT("HAIR_STRANDS_SUPPORTED"), IsHairStrandsSupported(EHairStrandsShaderType::Strands, Parameters.Platform) ? 1 : 0)
```

<a id="sym-1532220"></a>

## FLightFunctionPS::FLightFunctionPS

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 149 · function

```
FLightFunctionPS::FLightFunctionPS()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1532221"></a>

## FLightFunctionPS::FLightFunctionPS

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 150 · function

```
FLightFunctionPS::FLightFunctionPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 150–158

```
151 Инициализирует — : FMaterialShader(Initializer)
153 Вызывает SvPositionToLight.Bind(Initializer.ParameterMap,TEXT("SvPositionToLight"))
154 Вызывает LightFunctionParameters.Bind(Initializer.ParameterMap)
155 Вызывает LightFunctionParameters2.Bind(Initializer.ParameterMap,TEXT("LightFunctionParameters2"))
156 Вызывает HairOnlyDepthTexture.Bind(Initializer.ParameterMap, TEXT("HairOnlyDepthTexture"))
157 Вызывает CameraRelativeLightPosition.Bind(Initializer.ParameterMap, TEXT("CameraRelativeLightPosition"))
```

<a id="sym-1532222"></a>

## FLightFunctionPS::SetParameters

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 160 · function

```
void FLightFunctionPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FViewInfo & View,const FLightSceneInfo * LightSceneInfo,const FMaterialRenderProxy * MaterialProxy,const FMaterial & Material,bool bRenderingPreviewShadowIndicator,float ShadowFadeFraction,bool bUseHairStrands,FRHITexture * InHairOnlyDepthTexture)
```

AST · строки 160–196

```
162 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
163 Вызывает FMaterialShader::SetParameters(BatchedParameters, MaterialProxy, Material, View)
166 Если ( SvPositionToLight.IsBound() )
168   Объявляет — FMatrix44f SvPositionToLightValue;
169   Вызывает LightFunctionSvPositionToLightTransform(SvPositionToLightValue, View, *LightSceneInfo)
170   Вызывает SetShaderValue(BatchedParameters, SvPositionToLight, SvPositionToLightValue)
173 Вызывает LightFunctionParameters.Set(BatchedParameters, LightSceneInfo, ShadowFadeFraction)
175 Вызывает SetShaderValue(BatchedParameters, LightFunctionParameters2, FVector4f( LightSceneInfo->Proxy->GetLightFunctionFadeDistance(), LightSceneInfo->Proxy->GetLightFunctionDisabledBrightness(), bRenderingPreviewShadowIndicator ? 1.0f : 0.0f, bUseHairStrands ? 1.0f : 0.0f))
181 Если (HairOnlyDepthTexture.IsBound() && InHairOnlyDepthTexture)
183   Вызывает SetTextureParameter(BatchedParameters, HairOnlyDepthTexture, InHairOnlyDepthTexture)
186 Если (CameraRelativeLightPosition.IsBound())
188   Вызывает SetShaderValue(BatchedParameters, CameraRelativeLightPosition, GetCamRelativeLightPosition(View.ViewMatrices, *LightSceneInfo))
191 Объявляет — auto DeferredLightParameter = GetUniformBufferParameter<FDeferredLightUniformStruct>();
192 Если (DeferredLightParameter.IsBound())
194   Вызывает SetDeferredLightParameters(BatchedParameters, DeferredLightParameter, LightSceneInfo, View, LightFunctionAtlas::IsEnabled(View, ELightFunctionAtlasSystem::DeferredLighting))
```

<a id="sym-1532223"></a>

## FLightFunctionPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 199 · prototype

```
FLightFunctionPS::LAYOUT_FIELD(FShaderParameter,SvPositionToLight)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532224"></a>

## FLightFunctionPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 200 · prototype

```
FLightFunctionPS::LAYOUT_FIELD(FLightFunctionSharedParameters,LightFunctionParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532225"></a>

## FLightFunctionPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 201 · prototype

```
FLightFunctionPS::LAYOUT_FIELD(FShaderParameter,LightFunctionParameters2)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532226"></a>

## FLightFunctionPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 202 · prototype

```
FLightFunctionPS::LAYOUT_FIELD(FShaderResourceParameter,HairOnlyDepthTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532227"></a>

## FLightFunctionPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 203 · prototype

```
FLightFunctionPS::LAYOUT_FIELD(FShaderParameter,CameraRelativeLightPosition)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532228"></a>

## GetLightFunctionFadeFraction

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 208 · function

```
float GetLightFunctionFadeFraction(const FViewInfo & View,FSphere LightBounds)
```

AST · строки 208–234

```
210 Объявляет — extern float CalculateShadowFadeAlpha(const float MaxUnclampedResolution, const uint32 ShadowFadeResolution, const uint32 MinShadowResolution);
213 Объявляет — static auto CVarMinShadowResolution = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Shadow.MinResolution"));
214 Объявляет — static auto CVarShadowFadeResolution = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Shadow.FadeResolution"));
216 Объявляет — const uint32 MinShadowResolution = FMath::Max<int32>(0, CVarMinShadowResolution->GetValueOnRenderThread());
217 Объявляет — const uint32 ShadowFadeResolution = FMath::Max<int32>(0, CVarShadowFadeResolution->GetValueOnRenderThread());
220 Объявляет — const FVector4 ScreenPosition = View.WorldToScreen(LightBounds.Center);
222 Объявляет — int32 SizeX = View.ViewRect.Width();
223 Объявляет — int32 SizeY = View.ViewRect.Height();
224 Объявляет — const float ScreenRadius = FMath::Max( SizeX / 2.0f * View.ViewMatrices.GetViewToClip().M[0][0], SizeY / 2.0f * View.ViewMatrices.GetViewToClip().M[1][1]) * LightBounds.W / FMath::Max(ScreenPosition.W, 1.0f);
230 Объявляет — static auto CVarShadowTexelsPerPixel = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.Shadow.TexelsPerPixel"));
231 Объявляет — const float UnclampedResolution = ScreenRadius * CVarShadowTexelsPerPixel->GetValueOnRenderThread();
232 Объявляет — const float ResolutionFadeAlpha = CalculateShadowFadeAlpha(UnclampedResolution, ShadowFadeResolution, MinShadowResolution);
233 Возвращает ResolutionFadeAlpha
```

<a id="sym-1532229"></a>

## FSceneRenderer::CheckForLightFunction

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 242 · function

```
bool FSceneRenderer::CheckForLightFunction(const FLightSceneInfo * LightSceneInfo) const
```

AST · строки 242–267

```
245 Если ( LightSceneInfo->Proxy->GetLightFunctionMaterial() && LightSceneInfo->Proxy->GetLightFunctionMaterial()->GetIncompleteMaterialWithFallback(Scene->GetFeatureLevel()).IsLightFunction())
248   Объявляет — FSphere LightBounds = LightSceneInfo->Proxy->GetBoundingSphere();
249   Цикл — for (int32 ViewIndex = 0;ViewIndex < Views.Num();ViewIndex++)
251     Объявляет — const FViewInfo& View = Views[ViewIndex];
253     Если (LightSceneInfo->Proxy->GetLightType() == LightType_Directional)
255       Записывает в LightBounds.Center значение View.ViewMatrices.GetViewOrigin()
258     Если (View.VisibleLightInfos[LightSceneInfo->Id].bInViewFrustum // Only draw the light function if it hasn't completely faded out && GetLightFunctionFadeFraction(View, LightBounds) > 1.0f / 256.0f)
262       Возвращает true
266 Возвращает false
```

<a id="sym-1532230"></a>

## FDeferredShadingSceneRenderer::RenderLightFunction

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 274 · function

```
bool FDeferredShadingSceneRenderer::RenderLightFunction(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,const FLightSceneInfo * LightSceneInfo,FRDGTextureRef ScreenShadowMaskTexture,bool bLightAttenuationCleared,bool bProjectingForForwardShading,bool bUseHairStrands)
```

AST · строки 274–289

```
283 Если (ViewFamily.EngineShowFlags.LightFunctions)
285   Возвращает RenderLightFunctionForMaterial(GraphBuilder, SceneTextures, LightSceneInfo, ScreenShadowMaskTexture, LightSceneInfo->Proxy->GetLightFunctionMaterial(), bLightAttenuationCleared, bProjectingForForwardShading, false, bUseHairStrands)
288 Возвращает false
```

<a id="sym-1532231"></a>

## FDeferredShadingSceneRenderer::RenderPreviewShadowsIndicator

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 291 · function

```
bool FDeferredShadingSceneRenderer::RenderPreviewShadowsIndicator(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,const FLightSceneInfo * LightSceneInfo,FRDGTextureRef ScreenShadowMaskTexture,bool bLightAttenuationCleared,bool bUseHairStrands)
```

AST · строки 291–305

```
299 Если (GEngine->PreviewShadowsIndicatorMaterial)
301   Возвращает RenderLightFunctionForMaterial(GraphBuilder, SceneTextures, LightSceneInfo, ScreenShadowMaskTexture, GEngine->PreviewShadowsIndicatorMaterial->GetRenderProxy(), bLightAttenuationCleared, false, true, bUseHairStrands)
304 Возвращает false
```

<a id="sym-1532232"></a>

## SHADER_PARAMETER_RDG_UNIFORM_BUFFER

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 308 · function

```
FRenderLightFunctionForMaterialParameters, SHADER_PARAMETER_RDG_UNIFORM_BUFFER(FSceneTextureUniformParameters,SceneTextures)
```

Границы Ctags · строки 308–331

```
315 Цикл с условием — while (OutMaterialProxy)
317   Записывает в OutMaterial значение OutMaterialProxy->GetMaterialNoFallback(InFeatureLevel)
318   Если (OutMaterial && OutMaterial->IsLightFunction())
320     Объявляет — FMaterialShaderTypes ShaderTypes;
321     Вызывает ShaderTypes.AddShaderType<FLightFunctionVS>()
322     Вызывает ShaderTypes.AddShaderType<FLightFunctionPS>()
323     Если (OutMaterial->TryGetShaders(ShaderTypes, nullptr, OutShaders))
325       Возвращает true
328   Записывает в OutMaterialProxy значение OutMaterialProxy->GetFallback(InFeatureLevel)
330 Возвращает false
```

<a id="sym-1532233"></a>

## FDeferredShadingSceneRenderer::RenderLightFunctionForMaterial

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 333 · function

```
bool FDeferredShadingSceneRenderer::RenderLightFunctionForMaterial(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,const FLightSceneInfo * LightSceneInfo,FRDGTextureRef ScreenShadowMaskTexture,const FMaterialRenderProxy * MaterialProxy,bool bLightAttenuationCleared,bool bProjectingForForwardShading,bool bRenderingPreviewShadowsIndicator,bool bUseHairStrands)
```

AST · строки 333–489

```
344 Вызывает check(ScreenShadowMaskTexture)
345 Вызывает check(LightSceneInfo)
347 Объявляет — FMaterialShaders MaterialShaders;
348 Объявляет — const FMaterialRenderProxy* MaterialProxyForRendering = MaterialProxy;
349 Объявляет — const FMaterial* MaterialForRendering = nullptr;
350 Если (!TryGetLightFunctionShaders(Scene->GetFeatureLevel(), MaterialProxyForRendering, MaterialForRendering, MaterialShaders))
352   Возвращает false
355 Объявляет — const FLightSceneProxy* LightSceneProxy = LightSceneInfo->Proxy;
358 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
360   Объявляет — const FViewInfo& View = Views[ViewIndex];
362   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
363   Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
365   Если (View.VisibleLightInfos[LightSceneInfo->Id].bInViewFrustum)
367     Если (bUseHairStrands && !View.HairStrandsViewData.bIsValid)
371       Переходит к следующей итерации — continue;
374     Объявляет — FRenderLightFunctionForMaterialParameters* PassParameters = GraphBuilder.AllocParameters<FRenderLightFunctionForMaterialParameters>();
375     Записывает в PassParameters->SceneTextures значение SceneTextures.UniformBuffer
376     Записывает в PassParameters->HairOnlyDepthTexture значение (View.HairStrandsViewData.bIsValid && View.HairStrandsViewData.VisibilityData.HairOnlyDepthTexture) ? View.HairStrandsViewData.VisibilityData.HairOnlyDepthTexture : GSystemTextures.GetDepthDummy(GraphBuilder)
377     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(ScreenShadowMaskTexture, bLightAttenuationCleared ? ERenderTargetLoadAction::ELoad : ERenderTargetLoadAction::ENoAction)
378     Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneTextures.Depth.Target, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite)
379     Записывает в PassParameters->RenderTargets.ShadingRateTexture значение GVRSImageManager.GetVariableRateShadingImage(GraphBuilder, View, FVariableRateShadingImageManager::EVRSPassType::LightFunctions)
382     Если (bUseHairStrands)
384       Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(View.HairStrandsViewData.VisibilityData.HairOnlyDepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite)
387     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LightFunction Material=%s", *MaterialForRendering->GetFriendlyName()), PassParameters, ERDGPassFlags::Raster, [&View, PassParameters, LightSceneInfo, LightSceneProxy, MaterialProxyForRendering, MaterialForRendering, MaterialShaders, bLightAttenuationCleared, bProjectingForForwardShading, bRenderingPreviewShadowsIndicator, bUseHairStrands](FRDGAsyncTask, FRHICommandList& RHICmdList) { FSphere LightBounds = LightSceneProxy->GetBoundingSphere(); if (LightSceneProxy->GetLightType() == LightType_Directional) { LightBounds.Center = View.ViewMatrices.GetViewOrigin(); } const float FadeAlpha = GetLightFunctionFadeFraction(View, LightBounds); // Don't draw the light function if it has completely faded out
				if (FadeAlpha < 1.0f / 256.0f)
				{
					if (!bLightAttenuationCleared)
					{
						LightSceneProxy->SetScissorRect(RHICmdList, View, View.ViewRect);
						DrawClearQuad(RHICmdList, FLinearColor::White);
					}
				}
				else
				{
					// Set the device viewport for the view.
					RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f);

					// Set the states to modulate the light function with the render target.
					TShaderRef<FLightFunctionVS> VertexShader;
					TShaderRef<FLightFunctionPS> PixelShader;
					MaterialShaders.TryGetVertexShader(VertexShader);
					MaterialShaders.TryGetPixelShader(PixelShader);

					FGraphicsPipelineStateInitializer GraphicsPSOInit;
					RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit);

					GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector4();
					GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader();
					GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader();
					GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI();
					GraphicsPSOInit.PrimitiveType = PT_TriangleList;

					if (bLightAttenuationCleared)
					{
						if (bRenderingPreviewShadowsIndicator)
						{
							GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Max, BF_One, BF_One, BO_Max, BF_One, BF_One>::GetRHI();
						}
						else
						{
							GraphicsPSOInit.BlendState = FProjectedShadowInfo::GetBlendStateForProjection(
								LightSceneInfo->GetDynamicShadowMapChannel(),
								false,
								false,
								bProjectingForForwardShading,
								false);
						}
					}
					else
					{
						GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA>::GetRHI();
					}

					if (((FVector)View.ViewMatrices.GetViewOrigin() - LightBounds.Center).SizeSquared() < FMath::Square(LightBounds.W * 1.05f + View.NearClippingDistance * 2.0f))
					{
						// Render backfaces with depth tests disabled since the camera is inside (or close to inside) the light function geometry
						GraphicsPSOInit.RasterizerState = View.bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI();
					}
					else
					{
						// Render frontfaces with depth tests on to get the speedup from HiZ since the camera is outside the light function geometry
						GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI();
						GraphicsPSOInit.RasterizerState = View.bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI();
					}

					// Set the light's scissor rectangle. FIntRect ClippedViewRect = View.ViewRect; LightSceneProxy->SetScissorRect(RHICmdList, View, View.ViewRect, &ClippedViewRect); if (bUseHairStrands) { FIntRect TotalRect = ComputeVisibleHairStrandsMacroGroupsRect(View, View.ViewRect, View.HairStrandsViewData.MacroGroupDatas); TotalRect.Clip(ClippedViewRect); RHICmdList.SetScissorRect(true, TotalRect.Min.X, TotalRect.Min.Y, TotalRect.Max.X, TotalRect.Max.Y); } // Render a bounding light sphere. SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyVS(RHICmdList, VertexShader, View, LightSceneInfo); SetShaderParametersLegacyPS(RHICmdList, PixelShader, View, LightSceneInfo, MaterialProxyForRendering, *MaterialForRendering, bRenderingPreviewShadowsIndicator, FadeAlpha, bUseHairStrands, PassParameters->HairOnlyDepthTexture->GetRHI()); // Project the light function using a sphere around the light //@todo - could use a cone for spotlights StencilingGeometry::DrawSphere(RHICmdList); } RHICmdList.SetScissorRect(false, 0, 0, 0, 0); })
488 Возвращает true
```

<a id="sym-1532234"></a>

## FDeferredShadingSceneRenderer::RenderLightFunctionForMaterial::__anon16b771350102

Source/Runtime/Renderer/Private/LightFunctionRendering.cpp, строка 392 · function

```
FDeferredShadingSceneRenderer::RenderLightFunctionForMaterial::__anon16b771350102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 392–484

```
391 Захват лямбды — [&View, PassParameters, LightSceneInfo, LightSceneProxy, MaterialProxyForRendering, MaterialForRendering, MaterialShaders, bLightAttenuationCleared, bProjectingForForwardShading, bRenderingPreviewShadowsIndicator, bUseHairStrands]
393 Объявляет — FSphere LightBounds = LightSceneProxy->GetBoundingSphere();
395 Если (LightSceneProxy->GetLightType() == LightType_Directional)
397   Записывает в LightBounds.Center значение View.ViewMatrices.GetViewOrigin()
399 Объявляет — const float FadeAlpha = GetLightFunctionFadeFraction(View, LightBounds);
401 Если (FadeAlpha < 1.0f / 256.0f)
403   Если (!bLightAttenuationCleared)
405     Вызывает LightSceneProxy->SetScissorRect(RHICmdList, View, View.ViewRect)
406     Вызывает DrawClearQuad(RHICmdList, FLinearColor::White)
409 Иначе
412   Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f)
415   Объявляет — TShaderRef<FLightFunctionVS> VertexShader;
416   Объявляет — TShaderRef<FLightFunctionPS> PixelShader;
417   Вызывает MaterialShaders.TryGetVertexShader(VertexShader)
418   Вызывает MaterialShaders.TryGetPixelShader(PixelShader)
420   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
421   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
423   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
424   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
425   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
426   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
427   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
429   Если (bLightAttenuationCleared)
431     Если (bRenderingPreviewShadowsIndicator)
433       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Max, BF_One, BF_One, BO_Max, BF_One, BF_One>::GetRHI()
435     Иначе
437       Записывает в GraphicsPSOInit.BlendState значение FProjectedShadowInfo::GetBlendStateForProjection( LightSceneInfo->GetDynamicShadowMapChannel(), false, false, bProjectingForForwardShading, false)
445   Иначе
447     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA>::GetRHI()
450   Если (((FVector)View.ViewMatrices.GetViewOrigin() - LightBounds.Center).SizeSquared() < FMath::Square(LightBounds.W * 1.05f + View.NearClippingDistance * 2.0f))
453     Записывает в GraphicsPSOInit.RasterizerState значение View.bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI()
455   Иначе
458     Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
459     Записывает в GraphicsPSOInit.RasterizerState значение View.bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI()
463   Объявляет — FIntRect ClippedViewRect = View.ViewRect;
464   Вызывает LightSceneProxy->SetScissorRect(RHICmdList, View, View.ViewRect, &ClippedViewRect)
465   Если (bUseHairStrands)
467     Объявляет — FIntRect TotalRect = ComputeVisibleHairStrandsMacroGroupsRect(View, View.ViewRect, View.HairStrandsViewData.MacroGroupDatas);
468     Вызывает TotalRect.Clip(ClippedViewRect)
469     Вызывает RHICmdList.SetScissorRect(true, TotalRect.Min.X, TotalRect.Min.Y, TotalRect.Max.X, TotalRect.Max.Y)
473   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
475   Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, View, LightSceneInfo)
476   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, View, LightSceneInfo, MaterialProxyForRendering, *MaterialForRendering, bRenderingPreviewShadowsIndicator, FadeAlpha, bUseHairStrands, PassParameters->HairOnlyDepthTexture->GetRHI())
480   Вызывает StencilingGeometry::DrawSphere(RHICmdList)
483 Вызывает RHICmdList.SetScissorRect(false, 0, 0, 0, 0)
```

<a id="sym-1532235"></a>

## LightFunctionSvPositionToLightTransform

Source/Runtime/Renderer/Private/LightFunctionRendering.h, строка 12 · prototype

```
void LightFunctionSvPositionToLightTransform(FMatrix44f & OutMatrix,const FViewInfo & View,const FLightSceneInfo & LightSceneInfo)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532215)

Комментарий исходника

```
Computes a matrix to transform float4(SvPosition.xyz,1) directly to coordinate system of the given light
```

<a id="sym-1532236"></a>

## GetCamRelativeLightPosition

Source/Runtime/Renderer/Private/LightFunctionRendering.h, строка 14 · prototype

```
FVector3f GetCamRelativeLightPosition(const FViewMatrices & ViewMatrices,const FLightSceneInfo & LightSceneInfo)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532216)

<a id="sym-1532237"></a>

## GetLightFunctionFadeFraction

Source/Runtime/Renderer/Private/LightFunctionRendering.h, строка 17 · prototype

```
float GetLightFunctionFadeFraction(const FViewInfo & View,FSphere LightBounds)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532228)

Комментарий исходника

```
Returns a fade fraction for a light function and a given view based on the appropriate fade settings.
```

<a id="sym-1532238"></a>

## FLightGridSceneExtension::CreateUpdater

Source/Runtime/Renderer/Private/LightGrid.h, строка 18 · prototype

```
ISceneExtensionUpdater * FLightGridSceneExtension::CreateUpdater()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532263)

Комментарий исходника

```
~ Begin ISceneExtension Interface.
```

<a id="sym-1532239"></a>

## FLightGridSceneExtension::GetViewData

Source/Runtime/Renderer/Private/LightGrid.h, строка 31 · prototype

```
FViewData * FLightGridSceneExtension::GetViewData(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532264)

<a id="sym-1532240"></a>

## UseSpecializationConstants

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 197 · function

```
bool UseSpecializationConstants(EShaderPlatform ShaderPlatform)
```

AST · строки 197–201

```
199 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants(ShaderPlatform) && CVarLightGridInjectionUseSpecializationConstants.GetValueOnAnyThread() == 1
```

<a id="sym-1532241"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 204 · prototype

```
DECLARE_GPU_STAT(LightGrid)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1532242"></a>

## LightGridFeedbackStatus

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 207 · prototype

```
void LightGridFeedbackStatus(FRDGBuilder & GraphBuilder,FViewInfo & View,FRDGBufferRef CulledLightDataAllocatorBuffer,uint32 NumCulledLightDataEntries,FRDGBufferRef CulledLightLinkAllocatorBuffer,uint32 NumCulledLightLinks,bool bUseAsyncCompute)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532309)

<a id="sym-1532243"></a>

## ShouldVisualizeLightGrid

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 217 · function

```
bool ShouldVisualizeLightGrid(EShaderPlatform InShaderPlatform)
```

AST · строки 217–227

```
219 Объявляет — const bool bEnabled = GForwardLightGridDebug > 0;
221 Если (bEnabled && !GIsEditor)
223   Вызывает GEngine->AddOnScreenDebugMessage(uint64(0xA2985F1D), 1.f, FColor::Red, TEXT("Light grid visualization is only support in editor builds."))
226 Возвращает bEnabled && ShaderPrint::IsSupported(InShaderPlatform) && GIsEditor
```

<a id="sym-1532244"></a>

## LightGridUses16BitBuffers

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 230 · function

```
bool LightGridUses16BitBuffers(EShaderPlatform Platform)
```

AST · строки 230–234

```
233 Возвращает RHISupportsBufferLoadTypeConversion(Platform) && !IsMobilePlatform(Platform)
```

<a id="sym-1532245"></a>

## SetupDummyForwardLightUniformParameters

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 236 · function

```
void SetupDummyForwardLightUniformParameters(FRDGBuilder & GraphBuilder,FForwardLightUniformParameters & ForwardLightUniformParameters,EShaderPlatform ShaderPlatform)
```

AST · строки 236–272

```
238 Объявляет — FRDGBufferRef ForwardLightBuffer = GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f));
239 Записывает в ForwardLightUniformParameters.ForwardLightBuffer значение GraphBuilder.CreateSRV(ForwardLightBuffer)
241 Объявляет — FRDGBufferRef NumCulledLightsGrid = GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(uint32));
242 Записывает в ForwardLightUniformParameters.NumCulledLightsGrid значение GraphBuilder.CreateSRV(NumCulledLightsGrid)
244 Объявляет — const bool bLightGridUses16BitBuffers = LightGridUses16BitBuffers(ShaderPlatform);
245 Объявляет — FRDGBufferSRVRef CulledLightDataGridSRV = nullptr;
246 Если (bLightGridUses16BitBuffers)
248   Объявляет — FRDGBufferRef CulledLightDataGrid = GSystemTextures.GetDefaultBuffer(GraphBuilder, sizeof(uint16));
249   Записывает в CulledLightDataGridSRV значение GraphBuilder.CreateSRV(CulledLightDataGrid, PF_R16_UINT)
251 Иначе
253   Объявляет — FRDGBufferRef CulledLightDataGrid = GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(uint32));
254   Записывает в CulledLightDataGridSRV значение GraphBuilder.CreateSRV(CulledLightDataGrid)
256 Записывает в ForwardLightUniformParameters.CulledLightDataGrid32Bit значение CulledLightDataGridSRV
257 Записывает в ForwardLightUniformParameters.CulledLightDataGrid16Bit значение CulledLightDataGridSRV
259 Записывает в ForwardLightUniformParameters.DirectionalLightLightFunctionAtlasLightIndex значение 0
261 Записывает в ForwardLightUniformParameters.DirectionalLightAffectsTranslucentLighting значение 0
263 Объявляет — FRDGBufferRef DirectionalLightIndicesBuffer = GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(uint32));
264 Записывает в ForwardLightUniformParameters.DirectionalLightIndices значение GraphBuilder.CreateSRV(DirectionalLightIndicesBuffer)
266 Объявляет — FRDGBufferRef LightViewDataBuffer = GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FLightViewData));
267 Записывает в ForwardLightUniformParameters.LightViewData значение GraphBuilder.CreateSRV(LightViewDataBuffer)
269 Объявляет — FRDGBufferRef LightNamesBuffer = GSystemTextures.GetDefaultByteAddressBuffer(GraphBuilder, sizeof(uint32));
270 Записывает в ForwardLightUniformParameters.LightNamesBuffer значение GraphBuilder.CreateSRV(LightNamesBuffer)
271 Записывает в ForwardLightUniformParameters.LightNameDwords значение 0
```

<a id="sym-1532246"></a>

## SetupDummyForwardDirLightShadowParameters

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 274 · function

```
void SetupDummyForwardDirLightShadowParameters(FRDGBuilder & GraphBuilder,FForwardDirectionalLightShadowMapParameters & ShadowParameters)
```

AST · строки 274–279

```
276 Объявляет — const FRDGSystemTextures& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
277 Записывает в ShadowParameters.DirectionalLightShadowmapAtlas значение SystemTextures.Black
278 Записывает в ShadowParameters.DirectionalLightStaticShadowmap значение GBlackTexture->TextureRHI
```

<a id="sym-1532247"></a>

## CreateDummyForwardLightUniformBuffer

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 281 · function

```
TRDGUniformBufferRef<FForwardLightUniformParameters> CreateDummyForwardLightUniformBuffer(FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform)
```

AST · строки 281–286

```
283 Объявляет — FForwardLightUniformParameters* ForwardLightUniformParameters = GraphBuilder.AllocParameters<FForwardLightUniformParameters>();
284 Вызывает SetupDummyForwardLightUniformParameters(GraphBuilder, *ForwardLightUniformParameters, ShaderPlatform)
285 Возвращает GraphBuilder.CreateUniformBuffer(ForwardLightUniformParameters)
```

<a id="sym-1532248"></a>

## CreateDummyForwardDirLightShadowUniformBuffer

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 288 · function

```
TRDGUniformBufferRef<FForwardDirectionalLightShadowMapParameters> CreateDummyForwardDirLightShadowUniformBuffer(FRDGBuilder & GraphBuilder)
```

AST · строки 288–293

```
290 Объявляет — FForwardDirectionalLightShadowMapParameters* ShadowParameters = GraphBuilder.AllocParameters<FForwardDirectionalLightShadowMapParameters>();
291 Вызывает SetupDummyForwardDirLightShadowParameters(GraphBuilder, *ShadowParameters)
292 Возвращает GraphBuilder.CreateUniformBuffer(ShadowParameters)
```

<a id="sym-1532249"></a>

## SetDummyForwardLightUniformBufferOnViews

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 295 · function

```
void SetDummyForwardLightUniformBufferOnViews(FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform,TArray<FViewInfo> & Views)
```

AST · строки 295–304

```
297 Объявляет — TRDGUniformBufferRef<FForwardLightUniformParameters> ForwardLightUniformBuffer = CreateDummyForwardLightUniformBuffer(GraphBuilder, ShaderPlatform);
298 Объявляет — TRDGUniformBufferRef<FForwardDirectionalLightShadowMapParameters> ForwardDirLightShadowUniformBuffer = CreateDummyForwardDirLightShadowUniformBuffer(GraphBuilder);
299 Перебор — for (auto& View : Views)
301   Вызывает View.ForwardLightingResources.SetUniformBuffer(ForwardLightUniformBuffer)
302   Вызывает View.ForwardLightingResources.SetShadowUniformBuffer(ForwardDirLightShadowUniformBuffer)
```

<a id="sym-1532250"></a>

## SetForwardLightUniformParametersFromView

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 306 · function

```
void SetForwardLightUniformParametersFromView(FRDGBuilder & GraphBuilder,const FViewInfo & View,FForwardLightUniformParameters & ForwardLightUniformParameters)
```

AST · строки 306–316

```
308 Если (View.ForwardLightingResources.ForwardLightUniformParameters)
310   Записывает в ForwardLightUniformParameters значение *View.ForwardLightingResources.ForwardLightUniformParameters
312 Иначе
314   Вызывает SetupDummyForwardLightUniformParameters(GraphBuilder, ForwardLightUniformParameters, View.GetShaderPlatform())
```

<a id="sym-1532251"></a>

## SetForwardDirLightShadowParametersFromView

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 318 · function

```
void SetForwardDirLightShadowParametersFromView(FRDGBuilder & GraphBuilder,const FViewInfo & View,FForwardDirectionalLightShadowMapParameters & Parameters)
```

AST · строки 318–328

```
320 Если (View.ForwardLightingResources.ForwardDirLightShadowParameters)
322   Записывает в Parameters значение *View.ForwardLightingResources.ForwardDirLightShadowParameters
324 Иначе
326   Вызывает SetupDummyForwardDirLightShadowParameters(GraphBuilder, Parameters)
```

<a id="sym-1532252"></a>

## FForwardLightUniformParameters::FForwardLightUniformParameters

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 332 · function

```
FForwardLightUniformParameters::FForwardLightUniformParameters()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1532253"></a>

## FForwardDirectionalLightShadowMapParameters::FForwardDirectionalLightShadowMapParameters

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 339 · function

```
FForwardDirectionalLightShadowMapParameters::FForwardDirectionalLightShadowMapParameters()
```

AST · строки 339–345

```
341 Вызывает FMemory::Memzero(*this)
342 Записывает в ShadowmapSampler значение TStaticSamplerState<SF_Point,AM_Clamp,AM_Clamp,AM_Clamp>::GetRHI()
343 Записывает в DirectionalLightStaticShadowmap значение GBlackTexture->TextureRHI
344 Записывает в StaticShadowmapSampler значение TStaticSamplerState<SF_Bilinear,AM_Clamp,AM_Clamp,AM_Clamp>::GetRHI()
```

<a id="sym-1532254"></a>

## IMPLEMENT_SCENE_EXTENSION

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 347 · prototype

```
IMPLEMENT_SCENE_EXTENSION(FLightGridSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-665)

<a id="sym-1532255"></a>

## FLightGridSceneExtensionUpdater::DECLARE_SCENE_EXTENSION_UPDATER

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 351 · prototype

```
FLightGridSceneExtensionUpdater::DECLARE_SCENE_EXTENSION_UPDATER(FLightGridSceneExtensionUpdater,FLightGridSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-362)

<a id="sym-1532256"></a>

## FLightGridSceneExtensionUpdater::FLightGridSceneExtensionUpdater

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 354 · function

```
FLightGridSceneExtensionUpdater::FLightGridSceneExtensionUpdater(FLightGridSceneExtension & InSceneExtension)
```

AST · строки 354–354

```
354 Инициализирует — : SceneExtension(InSceneExtension)
354 Пустое тело функции.
```

<a id="sym-1532257"></a>

## FLightGridSceneExtensionUpdater::PreLightsUpdate

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 356 · prototype

```
void FLightGridSceneExtensionUpdater::PreLightsUpdate(FRDGBuilder & GraphBuilder,const FLightSceneChangeSet & LightSceneChangeSet)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532260)

<a id="sym-1532258"></a>

## FLightGridSceneExtensionUpdater::PreSceneUpdate

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 357 · prototype

```
void FLightGridSceneExtensionUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532261)

<a id="sym-1532259"></a>

## FLightGridSceneExtensionUpdater::PostSceneUpdate

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 358 · prototype

```
void FLightGridSceneExtensionUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532262)

<a id="sym-1532260"></a>

## FLightGridSceneExtensionUpdater::PreLightsUpdate

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 366 · function

```
void FLightGridSceneExtensionUpdater::PreLightsUpdate(FRDGBuilder & GraphBuilder,const FLightSceneChangeSet & LightSceneChangeSet)
```

AST · строки 366–381

```
368 Если (LightSceneChangeSet.RemovedLightIds.Num() > 0)
370   Перебор — for (FLightGridSceneExtension::FViewData& ViewData : SceneExtension.ViewDatas)
372     Перебор — for (FLightSceneId Id : LightSceneChangeSet.RemovedLightIds)
374       Если (ViewData.LightSceneIdToForwardLightIndex.IsValidIndex(Id.GetIndex()))
376         Записывает в ViewData.LightSceneIdToForwardLightIndex[Id.GetIndex()] значение INDEX_NONE
```

<a id="sym-1532261"></a>

## FLightGridSceneExtensionUpdater::PreSceneUpdate

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 383 · function

```
void FLightGridSceneExtensionUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

AST · строки 383–393

```
385 Если (ChangeSet.ViewUpdateChangeSet)
387   Перебор — for (FPersistentViewId ViewId : ChangeSet.ViewUpdateChangeSet->RemovedViewIds)
389     Вызывает check(SceneExtension.ViewDatas.IsAllocated(ViewId.Index))
390     Вызывает SceneExtension.ViewDatas.RemoveAt(ViewId.Index)
```

<a id="sym-1532262"></a>

## FLightGridSceneExtensionUpdater::PostSceneUpdate

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 395 · function

```
void FLightGridSceneExtensionUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

AST · строки 395–407

```
397 Если (ChangeSet.ViewUpdateChangeSet)
399   Перебор — for (FPersistentViewId ViewId : ChangeSet.ViewUpdateChangeSet->AddedViewIds)
401     Если (!SceneExtension.ViewDatas.IsValidIndex(ViewId.Index))
403       Вызывает SceneExtension.ViewDatas.EmplaceAt(ViewId.Index)
```

<a id="sym-1532263"></a>

## FLightGridSceneExtension::CreateUpdater

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 409 · function

```
ISceneExtensionUpdater * FLightGridSceneExtension::CreateUpdater()
```

AST · строки 409–412

```
411 Возвращает new FLightGridSceneExtensionUpdater(*this)
```

<a id="sym-1532264"></a>

## FLightGridSceneExtension::GetViewData

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 414 · function

```
FLightGridSceneExtension::FViewData * FLightGridSceneExtension::GetViewData(const FViewInfo & View)
```

AST · строки 414–423

```
416 Если (View.PersistentViewId.IsValid())
418   Вызывает check(ViewDatas.IsAllocated(View.PersistentViewId.Index))
419   Возвращает &ViewDatas[View.PersistentViewId.Index]
422 Возвращает nullptr
```

<a id="sym-1532265"></a>

## FLightGridInjectionCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 437 · prototype

```
FLightGridInjectionCS::DECLARE_GLOBAL_SHADER(FLightGridInjectionCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532266"></a>

## FLightGridInjectionCS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 450 · function

```
FParameters, FLightGridInjectionCS::SHADER_PARAMETER_STRUCT_REF(FReflectionCaptureShaderData,ReflectionCapture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 450–498

```
497 Возвращает true
```

<a id="sym-1532267"></a>

## FLightGridInjectionCS::ShouldPrecachePermutation

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 500 · function

```
EShaderPermutationPrecacheRequest FLightGridInjectionCS::ShouldPrecachePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 500–511

```
503 Если (UseSpecializationConstants(Parameters.Platform))
505   Возвращает EShaderPermutationPrecacheRequest::NotPrecached
507 Иначе
509   Возвращает FGlobalShader::ShouldPrecachePermutation(Parameters)
```

<a id="sym-1532268"></a>

## FLightGridInjectionCS::GetGroupSize

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 513 · function

```
FIntVector FLightGridInjectionCS::GetGroupSize(FPermutationDomain PermutationVector)
```

AST · строки 513–523

```
515 Если (PermutationVector.Get<FUseThreadGroupSize32>())
517   Возвращает FIntVector(4, 4, 2)
519 Иначе
521   Возвращает FIntVector(4, 4, 4)
```

<a id="sym-1532269"></a>

## FLightGridInjectionCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 525 · function

```
void FLightGridInjectionCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 525–539

```
527 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
528 Вызывает FForwardLightingParameters::ModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
529 Вызывает OutEnvironment.SetDefine(TEXT("LIGHT_LINK_STRIDE"), LightLinkStride)
531 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
533 Объявляет — FIntVector GroupSize = GetGroupSize(PermutationVector);
535 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GroupSize.X * GroupSize.Y * GroupSize.Z)
536 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), GroupSize.X)
537 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_Y"), GroupSize.Y)
538 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_Z"), GroupSize.Z)
```

<a id="sym-1532270"></a>

## FLightGridInjectionSpecConstCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 549 · prototype

```
FLightGridInjectionSpecConstCS::DECLARE_GLOBAL_SHADER(FLightGridInjectionSpecConstCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532271"></a>

## FLightGridInjectionSpecConstCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 563 · function

```
bool FLightGridInjectionSpecConstCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants(Parameters.Platform)
```

<a id="sym-1532272"></a>

## FLightGridInjectionSpecConstCS::ShouldPrecachePermutation

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 568 · function

```
EShaderPermutationPrecacheRequest FLightGridInjectionSpecConstCS::ShouldPrecachePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 568–579

```
571 Если (UseSpecializationConstants(Parameters.Platform))
573   Возвращает FGlobalShader::ShouldPrecachePermutation(Parameters)
575 Иначе
577   Возвращает EShaderPermutationPrecacheRequest::NotPrecached
```

<a id="sym-1532273"></a>

## FLightGridInjectionSpecConstCS::GetGroupSize

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 581 · function

```
FIntVector FLightGridInjectionSpecConstCS::GetGroupSize(FPermutationDomain PermutationVector)
```

AST · строки 581–591

```
583 Если (PermutationVector.Get<FUseThreadGroupSize32>())
585   Возвращает FIntVector(4, 4, 2)
587 Иначе
589   Возвращает FIntVector(4, 4, 4)
```

<a id="sym-1532274"></a>

## FLightGridInjectionSpecConstCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 593 · function

```
void FLightGridInjectionSpecConstCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 593–607

```
595 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
596 Вызывает FForwardLightingParameters::ModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
597 Вызывает OutEnvironment.SetDefine(TEXT("LIGHT_LINK_STRIDE"), LightLinkStride)
599 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
601 Объявляет — const FIntVector GroupSize = GetGroupSize(PermutationVector);
603 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GroupSize.X * GroupSize.Y * GroupSize.Z)
604 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), GroupSize.X)
605 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_Y"), GroupSize.Y)
606 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_Z"), GroupSize.Z)
```

<a id="sym-1532275"></a>

## GetTanRadAngleOrZero

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 616 · function

```
float GetTanRadAngleOrZero(float coneAngle)
```

AST · строки 616–624

```
618 Если (coneAngle < PI / 2.001f)
620   Возвращает FMath::Tan(coneAngle)
623 Возвращает 0.0f
```

<a id="sym-1532276"></a>

## GetLightGridZParams

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 627 · function

```
FVector GetLightGridZParams(float NearPlane,float FarPlane)
```

AST · строки 627–634

```
630 Объявляет — float DepthDistributionScale = 4.05f;
633 Возвращает CalculateGridZParams(NearPlane, FarPlane, DepthDistributionScale, GLightGridSizeZ - 1)
```

<a id="sym-1532277"></a>

## PackRG16

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 636 · function

```
uint32 PackRG16(float In0,float In1)
```

AST · строки 636–639

```
638 Возвращает uint32(FFloat16(In0).Encoded) | (uint32(FFloat16(In1).Encoded) << 16)
```

<a id="sym-1532278"></a>

## PackRGB10

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 641 · function

```
uint32 PackRGB10(float In0,float In1,float In2)
```

AST · строки 641–647

```
643 Возвращает (uint32(FMath::Clamp(In0 * 1023u, 0u, 1023u)) )| (uint32(FMath::Clamp(In1 * 1023u, 0u, 1023u)) << 10)| (uint32(FMath::Clamp(In2 * 1023u, 0u, 1023u)) << 20)
```

<a id="sym-1532279"></a>

## PackLightColor

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 649 · function

```
FVector2f PackLightColor(const FVector3f & LightColor)
```

AST · строки 649–665

```
651 Объявляет — FVector3f LightColorDir;
652 Объявляет — float LightColorLength;
653 Вызывает LightColor.ToDirectionAndLength(LightColorDir, LightColorLength)
655 Объявляет — FVector2f LightColorPacked;
656 Объявляет — uint32 LightColorDirPacked = ((static_cast<uint32>(LightColorDir.X * 0x3FF) & 0x3FF) << 0) | ((static_cast<uint32>(LightColorDir.Y * 0x3FF) & 0x3FF) << 10) | ((static_cast<uint32>(LightColorDir.Z * 0x3FF) & 0x3FF) << 20);
661 Записывает в LightColorPacked.X значение LightColorLength / 0x3FF
662 Записывает в *(uint32*)(&LightColorPacked.Y) значение LightColorDirPacked
664 Возвращает LightColorPacked
```

<a id="sym-1532280"></a>

## PackVirtualShadowMapIdAndPrevLocalLightIndex

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 667 · function

```
uint32 PackVirtualShadowMapIdAndPrevLocalLightIndex(int32 VirtualShadowMapId,int32 PrevLocalLightIndex)
```

AST · строки 667–678

```
671 Объявляет — uint32 VSMPacked = VirtualShadowMapId < 0 ? 0 : uint32(VirtualShadowMapId + 1);
672 Объявляет — uint32 PrevPacked = PrevLocalLightIndex < 0 ? 0 : uint32(PrevLocalLightIndex + 1);
675 Вызывает check(VSMPacked <= MAX_uint16)
676 Вызывает check(PrevPacked <= MAX_uint16)
677 Возвращает (VSMPacked << 16) | (PrevPacked & 0xFFFF)
```

<a id="sym-1532281"></a>

## PackLightData

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 680 · function

```
void PackLightData(FForwardLightData & Out,const FViewInfo & View,const FSimpleLightEntry & SimpleLight,const FSimpleLightPerViewEntry & SimpleLightPerViewData,FLinearColor SimpleLightColor,int32 PrevLocalLightIndex,bool bHandledByMegaLights,const float RayEndBias)
```

AST · строки 680–740

```
691 Объявляет — FLightingChannels SimpleLightLightingChannels;
692 Записывает в SimpleLightLightingChannels.bChannel0 значение SimpleLightLightingChannels.bChannel1 = SimpleLightLightingChannels.bChannel2 = true
694 Объявляет — const uint32 SimpleLightLightingChannelMask = GetLightingChannelMaskForStruct(SimpleLightLightingChannels);
695 Объявляет — const FVector3f LightTranslatedWorldPosition(View.ViewMatrices.GetPreViewTranslation() + SimpleLightPerViewData.Position);
698 Объявляет — uint32 LightSceneInfoExtraDataPacked = 0;
699 Обновляет LightSceneInfoExtraDataPacked операцией |= с SimpleLightLightingChannelMask << LIGHT_EXTRA_DATA_BIT_OFFSET_LIGHTING_CHANNEL_MASK
700 Обновляет LightSceneInfoExtraDataPacked операцией |= с uint32(LightType_Point) << LIGHT_EXTRA_DATA_BIT_OFFSET_LIGHT_TYPE
701 Обновляет LightSceneInfoExtraDataPacked операцией |= с (bHandledByMegaLights && SimpleLight.bMegaLightsCastShadows ? 1u : 0u) << LIGHT_EXTRA_DATA_BIT_OFFSET_CAST_SHADOW
702 Обновляет LightSceneInfoExtraDataPacked операцией |= с (SimpleLight.bAffectTranslucency ? 1u : 0u) << LIGHT_EXTRA_DATA_BIT_OFFSET_AFFECT_TRANSLUCENT_LIGHTING
703 Обновляет LightSceneInfoExtraDataPacked операцией |= с (bHandledByMegaLights ? 1u : 0u) << LIGHT_EXTRA_DATA_BIT_OFFSET_MEGA_LIGHT
704 Обновляет LightSceneInfoExtraDataPacked операцией |= с (bHandledByMegaLights ? 0u : 1u) << LIGHT_EXTRA_DATA_BIT_OFFSET_CLUSTERED_DEFERRED_SUPPORTED
706 Объявляет — const float SourceRadius = 0;
707 Объявляет — const float SourceSoftRadius = 0;
708 Объявляет — const float SimpleLightSourceLength = 0;
710 Объявляет — const uint32 Packed0 = PackRG16(SimpleLight.Exponent, RayEndBias);
711 Объявляет — const uint32 Packed1 = PackRG16(SourceRadius, SourceSoftRadius);
712 Объявляет — const uint32 Packed2 = PackRG16(SimpleLightSourceLength, SimpleLight.VolumetricScatteringIntensity);
715 Объявляет — const uint32 RectPackedX = 0;
716 Объявляет — const uint32 RectPackedY = 0;
717 Объявляет — const uint32 RectPackedZ = FFloat16(-2.f).Encoded;
721 Объявляет — const float SpecularScale = SimpleLight.SpecularScale > 1.0f ? FMath::Max(1.0f / SimpleLight.SpecularScale, 1.f / 1023.f) : SimpleLight.SpecularScale;
722 Объявляет — const float DiffuseScale = SimpleLight.DiffuseScale > 1.0f ? FMath::Max(1.0f / SimpleLight.DiffuseScale, 1.f / 1023.f) : SimpleLight.DiffuseScale;
723 Объявляет — const float IESAtlasIndex = INDEX_NONE;
726 Объявляет — const uint32 SpecularScale_DiffuseScale_IESData = PackRGB10(SpecularScale, DiffuseScale, (IESAtlasIndex + 1) * (1.f / 1023.f)) | (SimpleLight.SpecularScale > 1.0f ? 1u << 30u : 0u) | (SimpleLight.DiffuseScale > 1.0f ? 1u << 31u : 0u);
730 Объявляет — const FVector2f LightColorPacked = PackLightColor(FVector3f(SimpleLightColor));
732 Объявляет — const uint32 VirtualShadowMapIdAndPrevLocalLightIndex = PackVirtualShadowMapIdAndPrevLocalLightIndex(INDEX_NONE, PrevLocalLightIndex);
734 Записывает в Out.LightPositionAndInvRadius значение FVector4f(LightTranslatedWorldPosition, 1.0f / FMath::Max(SimpleLight.Radius, KINDA_SMALL_NUMBER))
735 Записывает в Out.LightColorAndIdAndFalloffExponentAndRayEndBias значение FVector4f(LightColorPacked.X, LightColorPacked.Y, INDEX_NONE, FMath::AsFloat(Packed0))
736 Записывает в Out.LightDirectionAndSceneInfoExtraDataPacked значение FVector4f(FVector3f(1, 0, 0), FMath::AsFloat(LightSceneInfoExtraDataPacked))
737 Записывает в Out.SpotAnglesAndSourceRadiusPacked значение FVector4f(-2, 1, FMath::AsFloat(Packed1), FMath::AsFloat(Packed2))
738 Записывает в Out.LightTangentAndIESDataAndSpecularScale значение FVector4f(1.0f, 0.0f, 0.0f, FMath::AsFloat(SpecularScale_DiffuseScale_IESData))
739 Записывает в Out.RectDataAndVirtualShadowMapIdOrPrevLocalLightIndex значение FVector4f(FMath::AsFloat(RectPackedX), FMath::AsFloat(RectPackedY), FMath::AsFloat(RectPackedZ), FMath::AsFloat(VirtualShadowMapIdAndPrevLocalLightIndex))
```

<a id="sym-1532282"></a>

## PackLightData

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 742 · function

```
void PackLightData(FForwardLightData & Out,const FViewInfo & View,const FLightRenderParameters & LightParameters,const uint32 LightSceneInfoExtraDataPacked,const int32 LightSceneId,const int32 VirtualShadowMapId,const int32 PrevLocalLightIndex,const float VolumetricScatteringIntensity,const float RayEndBias)
```

AST · строки 742–784

```
753 Объявляет — const FVector3f LightTranslatedWorldPosition(View.ViewMatrices.GetPreViewTranslation() + LightParameters.WorldPosition);
755 Объявляет — const uint32 Packed0 = PackRG16(LightParameters.FalloffExponent, RayEndBias);
756 Объявляет — const uint32 Packed1 = PackRG16(LightParameters.SourceRadius, LightParameters.SoftSourceRadius);
757 Объявляет — const uint32 Packed2 = PackRG16(LightParameters.SourceLength, VolumetricScatteringIntensity);
760 Объявляет — uint32 RectPackedX = PackRG16(LightParameters.RectLightAtlasUVOffset.X, LightParameters.RectLightAtlasUVOffset.Y);
761 Объявляет — uint32 RectPackedY = PackRG16(LightParameters.RectLightAtlasUVScale.X, LightParameters.RectLightAtlasUVScale.Y);
762 Объявляет — uint32 RectPackedZ = 0;
763 Обновляет RectPackedZ операцией |= с FFloat16(LightParameters.RectLightBarnLength).Encoded
764 Обновляет RectPackedZ операцией |= с uint32(FMath::Clamp(LightParameters.RectLightBarnCosAngle, 0.f, 1.0f) * 0x3FF) << 16
765 Обновляет RectPackedZ операцией |= с uint32(FMath::Clamp(LightParameters.RectLightAtlasMaxLevel, 0.f, 63.f)) << 26
770 Объявляет — const uint32 SpecularScale_DiffuseScale_IESData = PackRGB10(LightParameters.SpecularScale, LightParameters.DiffuseScale, (LightParameters.IESAtlasIndex + 1) * (1.f / 1023.f));
772 Объявляет — const FVector2f LightColorPacked = PackLightColor(FVector3f(LightParameters.Color));
774 Объявляет — const uint32 VirtualShadowMapIdAndPrevLocalLightIndex = PackVirtualShadowMapIdAndPrevLocalLightIndex(VirtualShadowMapId, PrevLocalLightIndex);
778 Записывает в Out.LightPositionAndInvRadius значение FVector4f(LightTranslatedWorldPosition, LightParameters.InvRadius)
779 Записывает в Out.LightColorAndIdAndFalloffExponentAndRayEndBias значение FVector4f(LightColorPacked.X, LightColorPacked.Y, LightSceneId, FMath::AsFloat(Packed0))
780 Записывает в Out.LightDirectionAndSceneInfoExtraDataPacked значение FVector4f(LightParameters.Direction, FMath::AsFloat(LightSceneInfoExtraDataPacked))
781 Записывает в Out.SpotAnglesAndSourceRadiusPacked значение FVector4f(LightParameters.SpotAngles.X, LightParameters.SpotAngles.Y, FMath::AsFloat(Packed1), FMath::AsFloat(Packed2))
782 Записывает в Out.LightTangentAndIESDataAndSpecularScale значение FVector4f(LightParameters.Tangent, FMath::AsFloat(SpecularScale_DiffuseScale_IESData))
783 Записывает в Out.RectDataAndVirtualShadowMapIdOrPrevLocalLightIndex значение FVector4f(FMath::AsFloat(RectPackedX), FMath::AsFloat(RectPackedY), FMath::AsFloat(RectPackedZ), FMath::AsFloat(VirtualShadowMapIdAndPrevLocalLightIndex))
```

<a id="sym-1532283"></a>

## CalculateRectLightCullingPlanes

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 788 · function

```
void CalculateRectLightCullingPlanes(const FRectLightSceneProxy * RectProxy,TArray<FPlane,TInlineAllocator<NUM_PLANES_PER_RECT_LIGHT>> & OutPlanes)
```

AST · строки 788–820

```
790 Объявляет — const float BarnMaxAngle = GetRectLightBarnDoorMaxAngle();
791 Объявляет — const float AngleRad = FMath::DegreesToRadians(FMath::Clamp(RectProxy->BarnDoorAngle, 0.f, BarnMaxAngle));
795 Объявляет — float HorizontalBarnExtent;
796 Объявляет — float HorizontalBarnDepth;
797 Вызывает CalculateRectLightCullingBarnExtentAndDepth(RectProxy->SourceWidth, RectProxy->BarnDoorLength, AngleRad, RectProxy->Radius, HorizontalBarnExtent, HorizontalBarnDepth)
799 Объявляет — TStaticArray<FVector, 8> Corners;
800 Вызывает CalculateRectLightBarnCorners(RectProxy->SourceWidth, RectProxy->SourceHeight, HorizontalBarnExtent, HorizontalBarnDepth, Corners)
802 Вызывает OutPlanes.Add(FPlane(Corners[1], Corners[0], Corners[3]))
803 Вызывает OutPlanes.Add(FPlane(Corners[5], Corners[7], Corners[4]))
808 Объявляет — float VerticalBarnExtent;
809 Объявляет — float VerticalBarnDepth;
810 Вызывает CalculateRectLightCullingBarnExtentAndDepth(RectProxy->SourceHeight, RectProxy->BarnDoorLength, AngleRad, RectProxy->Radius, VerticalBarnExtent, VerticalBarnDepth)
812 Объявляет — TStaticArray<FVector, 8> Corners;
813 Вызывает CalculateRectLightBarnCorners(RectProxy->SourceWidth, RectProxy->SourceHeight, VerticalBarnExtent, VerticalBarnDepth, Corners)
815 Вызывает OutPlanes.Add(FPlane(Corners[4], Corners[6], Corners[0]))
816 Вызывает OutPlanes.Add(FPlane(Corners[1], Corners[3], Corners[5]))
819 Вызывает check(OutPlanes.Num() == NUM_PLANES_PER_RECT_LIGHT)
```

<a id="sym-1532284"></a>

## LightGridInjection

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 828 · function

```
FLightGrid LightGridInjection(FRDGBuilder & GraphBuilder,FViewInfo & View,FIntVector GridSize,uint32 LightGridPixelSizeShift,uint32 ZSliceScale,uint32 MaxNumCells,FVector3f ZParams,uint32 LightGridCullMarginXY,uint32 LightGridCullMarginZ,FVector3f LightGridCullMarginZParams,uint32 LightGridCullMaxZ,uint32 NumLocalLights,uint32 NumReflectionCaptures,uint32 MegaLightsSupportedStartIndex,bool bUse16BitBuffers,bool bRefineRectLightBounds,FRDGBufferSRVRef LightViewSpacePositionAndRadiusSRV,FRDGBufferSRVRef LightViewSpaceDirAndPreprocAngleSRV,FRDGBufferSRVRef LightViewSpaceRectPlanesSRV,FRDGBufferSRVRef LightViewSpaceWeightEstimateSRV,FRDGBufferSRVRef IndirectionIndicesSRV,bool bThreadGroupPerCell,bool bThreadGroupSize32,FRDGBufferSRVRef ParentNumCulledLightsGridSRV,FRDGBufferSRVRef ParentCulledLightDataGridSRV,uint32 ParentGridSizeFactor)
```

AST · строки 828–1070

```
857 Объявляет — const uint32 NumCulledLightEntries = MaxNumCells * GMaxCulledLightsPerCell;
859 Объявляет — uint32 NumCulledLightLinks = MaxNumCells * GMaxCulledLightsPerCell;
861 Если (bThreadGroupPerCell)
863   Вызывает ensureMsgf(NumLocalLights <= LIGHT_GRID_CELL_WRITER_MAX_NUM_PRIMITIVES, TEXT("NumLocalLights limited to 16M by FCellWriter."))
864   Вызывает ensureMsgf(NumReflectionCaptures <= LIGHT_GRID_CELL_WRITER_MAX_NUM_PRIMITIVES, TEXT("NumLocalLights limited to 16M by FCellWriter."))
866   Записывает в NumCulledLightLinks значение FMath::Min(NumCulledLightLinks, (uint32)LIGHT_GRID_CELL_WRITER_MAX_NUM_LINKS)
869 Объявляет — const FIntVector ParentGridSize = FIntVector::DivideAndRoundUp(GridSize, ParentGridSizeFactor);
871 Объявляет — FRDGBufferRef CulledLightLinksBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), NumCulledLightLinks * LightLinkStride), TEXT("CulledLightLinks"));
872 Объявляет — FRDGBufferUAVRef CulledLightLinksUAV = GraphBuilder.CreateUAV(CulledLightLinksBuffer);
874 Объявляет — FRDGBufferRef CulledLightLinkAllocatorBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), 1), TEXT("CulledLightLinkAllocator"));
875 Объявляет — FRDGBufferUAVRef CulledLightLinkAllocatorUAV = GraphBuilder.CreateUAV(CulledLightLinkAllocatorBuffer);
877 Объявляет — FRDGBufferRef CulledLightDataAllocatorBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), 1), TEXT("CulledLightDataAllocator"));
878 Объявляет — FRDGBufferUAVRef CulledLightDataAllocatorUAV = GraphBuilder.CreateUAV(CulledLightDataAllocatorBuffer);
880 Объявляет — const FViewInfo* AssociatedSecondaryView = nullptr;
881 Объявляет — const FViewInfo* AssociatedPrimaryView = nullptr;
882 Если (View.bIsSinglePassStereo)
884   Если (View.StereoPass == EStereoscopicPass::eSSP_PRIMARY)
886     Записывает в AssociatedSecondaryView значение View.GetInstancedView()
888   Иначе
888     Если (View.StereoPass == EStereoscopicPass::eSSP_SECONDARY)
890       Записывает в AssociatedPrimaryView значение View.GetPrimaryView()
894 Объявляет — FRDGBufferSRVRef NumCulledLightsGridSRV;
895 Объявляет — FRDGBufferUAVRef NumCulledLightsGridUAV;
896 Объявляет — FRDGBufferSRVRef CulledLightDataGridSRV;
897 Объявляет — FRDGBufferUAVRef CulledLightDataGridUAV;
898 Если (AssociatedPrimaryView)
901   Записывает в CulledLightDataGridSRV значение AssociatedPrimaryView->ForwardLightingResources.CulledLightDataGridSRV
902   Записывает в CulledLightDataGridUAV значение AssociatedPrimaryView->ForwardLightingResources.CulledLightDataGridUAV
903   Записывает в NumCulledLightsGridSRV значение AssociatedPrimaryView->ForwardLightingResources.NumCulledLightsGridSRV
904   Записывает в NumCulledLightsGridUAV значение AssociatedPrimaryView->ForwardLightingResources.NumCulledLightsGridUAV
906 Иначе
909   Объявляет — int32 StereoMultiplier = AssociatedSecondaryView ? 2 : 1;
911   Объявляет — FRDGBufferRef NumCulledLightsGrid = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), MaxNumCells * StereoMultiplier * NumCulledLightsGridStride), TEXT("NumCulledLightsGrid"));
912   Записывает в NumCulledLightsGridUAV значение GraphBuilder.CreateUAV(NumCulledLightsGrid)
913   Записывает в NumCulledLightsGridSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(NumCulledLightsGrid))
915   Если (bUse16BitBuffers)
917     Объявляет — const SIZE_T LightIndexTypeSize = sizeof(FLightIndexType);
918     Объявляет — const EPixelFormat CulledLightDataGridFormat = PF_R16_UINT;
919     Объявляет — FRDGBufferRef CulledLightDataGrid = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(LightIndexTypeSize, NumCulledLightEntries * StereoMultiplier), TEXT("CulledLightDataGrid"));
920     Записывает в CulledLightDataGridSRV значение GraphBuilder.CreateSRV(CulledLightDataGrid, CulledLightDataGridFormat)
921     Записывает в CulledLightDataGridUAV значение GraphBuilder.CreateUAV(CulledLightDataGrid, CulledLightDataGridFormat)
923   Иначе
925     Объявляет — const SIZE_T LightIndexTypeSize = sizeof(FLightIndexType32);
926     Объявляет — const EPixelFormat CulledLightDataGridFormat = PF_R32_UINT;
927     Объявляет — FRDGBufferRef CulledLightDataGrid = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(LightIndexTypeSize, NumCulledLightEntries * StereoMultiplier), TEXT("CulledLightDataGrid"));
928     Записывает в CulledLightDataGridSRV значение GraphBuilder.CreateSRV(CulledLightDataGrid)
929     Записывает в CulledLightDataGridUAV значение GraphBuilder.CreateUAV(CulledLightDataGrid)
932 Записывает в View.ForwardLightingResources.CulledLightDataGridSRV значение CulledLightDataGridSRV
933 Записывает в View.ForwardLightingResources.CulledLightDataGridUAV значение CulledLightDataGridUAV
934 Записывает в View.ForwardLightingResources.NumCulledLightsGridSRV значение NumCulledLightsGridSRV
935 Записывает в View.ForwardLightingResources.NumCulledLightsGridUAV значение NumCulledLightsGridUAV
937 Объявляет — const bool bUseAsyncCompute = CVarLightGridAsyncCompute.GetValueOnRenderThread();
938 Объявляет — const ERDGPassFlags RDGPassFlags = bUseAsyncCompute ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute;
939 Вызывает AddClearUAVPass(GraphBuilder, CulledLightLinkAllocatorUAV, 0, RDGPassFlags)
940 Вызывает AddClearUAVPass(GraphBuilder, CulledLightDataAllocatorUAV, 0, RDGPassFlags)
941 Если (!AssociatedPrimaryView)
943   Вызывает AddClearUAVPass(GraphBuilder, NumCulledLightsGridUAV, 0, RDGPassFlags)
946 Объявляет — FLightGridInjectionCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FLightGridInjectionCS::FParameters>();
948 Записывает в PassParameters->View значение View.ViewUniformBuffer
950 Если (IsMobilePlatform(View.GetShaderPlatform()))
952   Записывает в PassParameters->MobileReflectionCaptureData значение View.MobileReflectionCaptureUniformBuffer
954 Иначе
956   Записывает в PassParameters->ReflectionCapture значение View.ReflectionCaptureUniformBuffer
959 Записывает в PassParameters->RWNumCulledLightsGrid значение NumCulledLightsGridUAV
960 Записывает в PassParameters->RWCulledLightDataGrid32Bit значение CulledLightDataGridUAV
961 Записывает в PassParameters->RWCulledLightDataGrid16Bit значение CulledLightDataGridUAV
962 Записывает в PassParameters->RWCulledLightLinkAllocator значение CulledLightLinkAllocatorUAV
963 Записывает в PassParameters->RWCulledLightDataAllocator значение CulledLightDataAllocatorUAV
964 Записывает в PassParameters->RWCulledLightLinks значение CulledLightLinksUAV
965 Записывает в PassParameters->CulledGridSize значение GridSize
966 Записывает в PassParameters->LightGridZParams значение ZParams
967 Записывает в PassParameters->NumReflectionCaptures значение NumReflectionCaptures
968 Записывает в PassParameters->NumLocalLights значение NumLocalLights
969 Записывает в PassParameters->MaxCulledLightsPerCell значение GMaxCulledLightsPerCell
970 Записывает в PassParameters->NumAvailableLinks значение NumCulledLightLinks
971 Записывает в PassParameters->NumGridCells значение GridSize.X * GridSize.Y * GridSize.Z
972 Записывает в PassParameters->LightGridPixelSizeShift значение LightGridPixelSizeShift
973 Записывает в PassParameters->LightGridZSliceScale значение ZSliceScale
974 Записывает в PassParameters->LightGridCullMarginXY значение LightGridCullMarginXY
975 Записывает в PassParameters->LightGridCullMarginZ значение LightGridCullMarginZ
976 Записывает в PassParameters->LightGridCullMarginZParams значение LightGridCullMarginZParams
977 Записывает в PassParameters->LightGridCullMaxZ значение LightGridCullMaxZ
978 Записывает в PassParameters->MegaLightsSupportedStartIndex значение MegaLightsSupportedStartIndex
979 Записывает в PassParameters->MinSampleWeightEstimate значение MegaLights::GetMinSampleWeightEstimate()
980 Записывает в PassParameters->ViewCulledDataOffset значение AssociatedPrimaryView ? MaxNumCells * GMaxCulledLightsPerCell : 0
981 Записывает в PassParameters->ViewGridCellOffset значение AssociatedPrimaryView ? MaxNumCells : 0
983 Записывает в PassParameters->ParentNumCulledLightsGrid значение ParentNumCulledLightsGridSRV
984 Записывает в PassParameters->ParentCulledLightDataGrid32Bit значение ParentCulledLightDataGridSRV
985 Записывает в PassParameters->ParentCulledLightDataGrid16Bit значение ParentCulledLightDataGridSRV
986 Записывает в PassParameters->ParentGridSize значение ParentGridSize
987 Записывает в PassParameters->NumParentGridCells значение ParentGridSize.X * ParentGridSize.Y * ParentGridSize.Z
988 Записывает в PassParameters->ParentGridSizeFactor значение ParentGridSizeFactor
990 Записывает в PassParameters->LightViewSpacePositionAndRadius значение LightViewSpacePositionAndRadiusSRV
991 Записывает в PassParameters->LightViewSpaceDirAndPreprocAngle значение LightViewSpaceDirAndPreprocAngleSRV
992 Записывает в PassParameters->LightViewSpaceRectPlanes значение LightViewSpaceRectPlanesSRV
993 Записывает в PassParameters->LightViewSpaceWeightEstimate значение LightViewSpaceWeightEstimateSRV
994 Записывает в PassParameters->IndirectionIndices значение IndirectionIndicesSRV
996 Объявляет — const bool bIsHZBValid = IsHZBValid(View, EHZBType::FurthestHZB);
997 Если (bIsHZBValid)
999   Записывает в PassParameters->HZBParameters значение GetHZBParameters(GraphBuilder, View, EHZBType::FurthestHZB)
1001 Иначе
1003   Записывает в PassParameters->HZBParameters значение GetDummyHZBParameters(GraphBuilder)
1006 Если (UseSpecializationConstants(View.GetShaderPlatform()))
1008   Объявляет — FLightGridInjectionSpecConstCS::FPermutationDomain PermutationVector;
1009   Вызывает PermutationVector.Set<FLightGridInjectionSpecConstCS::FUseLinkedList>(GLightLinkedListCulling != 0)
1010   Вызывает PermutationVector.Set<FLightGridInjectionSpecConstCS::FRefineRectLightBounds>(bRefineRectLightBounds)
1011   Вызывает PermutationVector.Set<FLightGridInjectionSpecConstCS::FUseHZBCull>(GLightGridHZBCull != 0 && bIsHZBValid)
1012   Вызывает PermutationVector.Set<FLightGridInjectionSpecConstCS::FUseParentLightGrid>(ParentNumCulledLightsGridSRV != nullptr && ParentCulledLightDataGridSRV != nullptr)
1013   Вызывает PermutationVector.Set<FLightGridInjectionSpecConstCS::FUseThreadGroupPerCell>(bThreadGroupPerCell)
1014   Вызывает PermutationVector.Set<FLightGridInjectionSpecConstCS::FUseThreadGroupSize32>(bThreadGroupSize32)
1015   Вызывает PermutationVector.Set<FLightGridInjectionSpecConstCS::FApplyIndirection>(IndirectionIndicesSRV != nullptr)
1016   Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FLightGridInjectionSpecConstCS>(PermutationVector);
1018   Объявляет — const FIntVector NumGroups = bThreadGroupPerCell ? GridSize : FComputeShaderUtils::GetGroupCount(GridSize, FLightGridInjectionSpecConstCS::GetGroupSize(PermutationVector));
1020   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("LightGridInject SpecConsts %s %s %s %s %s", PermutationVector.Get<FLightGridInjectionSpecConstCS::FUseLinkedList>() ? TEXT("LinkedList") : TEXT("NoLinkedList"), PermutationVector.Get<FLightGridInjectionSpecConstCS::FRefineRectLightBounds>() ? TEXT("RefineRectLightBounds") : TEXT(""), PermutationVector.Get<FLightGridInjectionSpecConstCS::FUseHZBCull>() ? TEXT("UseHZBCull") : TEXT(""), PermutationVector.Get<FLightGridInjectionSpecConstCS::FUseParentLightGrid>() ? TEXT("UseParentLightGrid") : TEXT(""), PermutationVector.Get<FLightGridInjectionSpecConstCS::FUseThreadGroupPerCell>() ? TEXT("ThreadGroup") : TEXT("SingleThread")), RDGPassFlags, ComputeShader, PassParameters, NumGroups)
1033 Иначе
1035   Объявляет — FLightGridInjectionCS::FPermutationDomain PermutationVector;
1036   Вызывает PermutationVector.Set<FLightGridInjectionCS::FUseLinkedList>(GLightLinkedListCulling != 0)
1037   Вызывает PermutationVector.Set<FLightGridInjectionCS::FRefineRectLightBounds>(bRefineRectLightBounds)
1038   Вызывает PermutationVector.Set<FLightGridInjectionCS::FUseHZBCull>(GLightGridHZBCull != 0 && bIsHZBValid)
1039   Вызывает PermutationVector.Set<FLightGridInjectionCS::FUseParentLightGrid>(ParentNumCulledLightsGridSRV != nullptr && ParentCulledLightDataGridSRV != nullptr)
1040   Вызывает PermutationVector.Set<FLightGridInjectionCS::FUseThreadGroupPerCell>(bThreadGroupPerCell)
1041   Вызывает PermutationVector.Set<FLightGridInjectionCS::FUseThreadGroupSize32>(bThreadGroupSize32)
1042   Вызывает PermutationVector.Set<FLightGridInjectionCS::FApplyIndirection>(IndirectionIndicesSRV != nullptr)
1043   Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FLightGridInjectionCS>(PermutationVector);
1045   Объявляет — const FIntVector NumGroups = bThreadGroupPerCell ? GridSize : FComputeShaderUtils::GetGroupCount(GridSize, FLightGridInjectionCS::GetGroupSize(PermutationVector));
1047   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("LightGridInject %s %s %s %s %s", PermutationVector.Get<FLightGridInjectionCS::FUseLinkedList>() ? TEXT("LinkedList") : TEXT("NoLinkedList"), PermutationVector.Get<FLightGridInjectionCS::FRefineRectLightBounds>() ? TEXT("RefineRectLightBounds") : TEXT(""), PermutationVector.Get<FLightGridInjectionCS::FUseHZBCull>() ? TEXT("UseHZBCull") : TEXT(""), PermutationVector.Get<FLightGridInjectionCS::FUseParentLightGrid>() ? TEXT("UseParentLightGrid") : TEXT(""), PermutationVector.Get<FLightGridInjectionCS::FUseThreadGroupPerCell>() ? TEXT("ThreadGroup") : TEXT("SingleThread")), RDGPassFlags, ComputeShader, PassParameters, NumGroups)
1061 Объявляет — FLightGrid Output;
1062 Записывает в Output.CulledLightDataGridSRV значение CulledLightDataGridSRV
1063 Записывает в Output.NumCulledLightsGridSRV значение NumCulledLightsGridSRV
1065 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1066   Вызывает LightGridFeedbackStatus(GraphBuilder, View, CulledLightDataAllocatorBuffer, NumCulledLightEntries, CulledLightLinkAllocatorBuffer, NumCulledLightLinks, bUseAsyncCompute)
1069 Возвращает Output
```

<a id="sym-1532285"></a>

## GetSimpleLightColor

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 1072 · function

```
FLinearColor GetSimpleLightColor(const FViewInfo & View,const FSimpleLightEntry & SimpleLight)
```

AST · строки 1072–1075

```
1074 Возвращает SimpleLight.Color * FLightRenderParameters::GetLightExposureScale(View.GetLastEyeAdaptationExposure(), SimpleLight.InverseExposureBlend)
```

<a id="sym-1532286"></a>

## FSceneRenderer::ComputeLightGrid

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 1077 · function

```
FComputeLightGridOutput FSceneRenderer::ComputeLightGrid(FRDGBuilder & GraphBuilder,bool bCullLightsToGrid,const FSortedLightSetSceneInfo & SortedLightSet,FComputeLightGridArray<FForwardLightUniformParameters * > & PerViewForwardLightUniformParameters,FComputeLightGridArray<FForwardDirectionalLightShadowMapParameters * > & PerViewForwardDirLightShadowParameters)
```

AST · строки 1077–1911

```
1079 Объявляет — FComputeLightGridOutput Result = {};
1081 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ComputeLightGrid)
1082 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, ComputeLightGrid)
1083 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, LightGrid, "ComputeLightGrid")
1085 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
1086 Объявляет — const bool bLightGridUses16BitBuffers = LightGridUses16BitBuffers(ShaderPlatform);
1087 Объявляет — const bool bRenderRectLightsAsSpotLights = RenderRectLightsAsSpotLights(FeatureLevel);
1089 Объявляет — const FRDGSystemTextures& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
1091 Ветка препроцессора — #if WITH_EDITOR
1092   Объявляет — bool bMultipleDirLightsConflictForForwardShading = false;
1095 Объявляет — static const auto RayEndBiasCVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.MegaLights.HardwareRayTracing.EndBias"));
1096 Объявляет — const float GlobalRayEndBias = RayEndBiasCVar ? RayEndBiasCVar->GetValueOnRenderThread() : 0.0f;
1098 Объявляет — FLightGridSceneExtension& LightGridExtension = Scene->GetExtension<FLightGridSceneExtension>();
1100 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1102   Объявляет — FViewInfo& View = Views[ViewIndex];
1104   Объявляет — FLightGridSceneExtension::FViewData* LightGridViewData = LightGridExtension.GetViewData(View);
1107   Объявляет — const FViewInfo* AssociatedSecondaryView = nullptr;
1108   Объявляет — const FViewInfo* AssociatedPrimaryView = nullptr;
1109   Если (View.bIsSinglePassStereo)
1111     Если (View.StereoPass == EStereoscopicPass::eSSP_PRIMARY)
1113       Записывает в AssociatedSecondaryView значение View.GetInstancedView()
1115     Иначе
1115       Если (View.StereoPass == EStereoscopicPass::eSSP_SECONDARY)
1117         Записывает в AssociatedPrimaryView значение View.GetPrimaryView()
1121   Записывает в View.ForwardLightingResources.SelectedForwardDirectionalLightProxy значение nullptr
1123   Объявляет — FForwardLightUniformParameters* ForwardLightUniformParameters = PerViewForwardLightUniformParameters[ViewIndex];
1124   Объявляет — FForwardDirectionalLightShadowMapParameters* DirLightShadowParameters = PerViewForwardDirLightShadowParameters[ViewIndex];
1125   Записывает в DirLightShadowParameters->DirectionalLightShadowmapAtlas значение SystemTextures.Black
1126   Записывает в DirLightShadowParameters->DirectionalLightStaticShadowmap значение GBlackTexture->TextureRHI
1128   Объявляет — TArray<FForwardLightData, SceneRenderingAllocator> ForwardLightData;
1129   Объявляет — TArray<int32, SceneRenderingAllocator> DirectionalLightIndices;
1131   Объявляет — TArray<FVector4f, SceneRenderingAllocator> ViewSpacePosAndRadiusData;
1132   Объявляет — TArray<FVector4f, SceneRenderingAllocator> ViewSpaceDirAndPreprocAngleData;
1133   Объявляет — TArray<FVector4f, SceneRenderingAllocator> ViewSpaceRectPlanesData;
1134   Объявляет — TArray<FVector4f, SceneRenderingAllocator> ViewSpaceWeightEstimateData;
1136   Объявляет — TArray<int32, SceneRenderingAllocator> IndirectionIndices;
1138   Объявляет — TArray<uint8, SceneRenderingAllocator> LightNames;
1139   Объявляет — const bool bNeedsLightNames = MegaLights::IsUsingLightNames(View);
1140   Объявляет — const uint32 LightNameDwords = 16;
1141   Объявляет — const uint32 LightNameBytes = LightNameDwords * sizeof(uint32);
1142   Записывает в ForwardLightUniformParameters->LightNameDwords значение LightNameDwords
1144   Объявляет — TArray<VisualizeLightShape::FSortKey> VisualizeLightShapeSortKeys;
1145   Объявляет — const bool bVisualizeLightShape = VisualizeLightShape::UpdateLastToggleTime(View);
1147   Объявляет — float FurthestLight = 1000;
1149   Объявляет — int32 ConflictingLightCountForForwardShading = 0;
1152   Объявляет — int32 SimpleLightsEnd = 0;
1153   Объявляет — int32 MegaLightsSupportedStart = 0;
1154   Объявляет — int32 DirectionalMegaLightsSupportedStart = 0;
1156   Объявляет — bool bHasRectLights = false;
1157   Объявляет — bool bHasTexturedLights = false;
1158   Объявляет — uint8 LightGridLightingChannelAndMask = 0xFF;
1160   Объявляет — const float Exposure = View.GetLastEyeAdaptationExposure();
1162   Если (bCullLightsToGrid)
1164     Если (GLightBufferMode == (int32)ELightBufferMode::VisibleLightsStableIndices)
1168       Объявляет — const int32 MaxLightId = Scene->GPUScene.GetMaxLightId();
1169       Вызывает ForwardLightData.AddUninitialized(FMath::Max(1, MaxLightId))
1171       Если (bNeedsLightNames)
1173         Вызывает LightNames.AddUninitialized(FMath::Max(1, MaxLightId) * LightNameBytes)
1178     Записывает в SimpleLightsEnd значение SortedLightSet.SimpleLightsEnd
1181     Если (SimpleLightsEnd > 0)
1183       Вызывает IndirectionIndices.AddUninitialized(SimpleLightsEnd)
1185       Вызывает ViewSpacePosAndRadiusData.AddUninitialized(SimpleLightsEnd)
1186       Вызывает ViewSpaceDirAndPreprocAngleData.AddZeroed(SimpleLightsEnd)
1187       Вызывает ViewSpaceRectPlanesData.AddZeroed(SimpleLightsEnd * NUM_PLANES_PER_RECT_LIGHT)
1188       Вызывает ViewSpaceWeightEstimateData.AddZeroed(SimpleLightsEnd)
1190       Если (bVisualizeLightShape)
1192         Вызывает VisualizeLightShapeSortKeys.AddUninitialized(SimpleLightsEnd)
1196     Объявляет — const uint32 LightShaderParameterFlags = bRenderRectLightsAsSpotLights ? ELightShaderParameterFlags::RectAsSpotLight : 0u;
1197     Объявляет — float SelectedForwardDirectionalLightIntensitySq = 0.0f;
1198     Объявляет — int32 SelectedForwardDirectionalLightPriority = -1;
1199     Объявляет — const TArray<FSortedLightSceneInfo, SceneRenderingAllocator>& SortedLights = SortedLightSet.SortedLights;
1200     Записывает в MegaLightsSupportedStart значение MAX_int32
1201     Записывает в DirectionalMegaLightsSupportedStart значение MAX_int32
1203     Объявляет — TMap<FSimpleLightId, int32> NewSimpleLightIdToForwardLightIndex;
1204     Если (LightGridViewData)
1206       Вызывает NewSimpleLightIdToForwardLightIndex.Reserve(LightGridViewData->SimpleLightIdToForwardLightIndex.Num())
1210     Цикл — for (int32 SortedIndex = SimpleLightsEnd; SortedIndex < SortedLights.Num(); ++SortedIndex)
1212       Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLights[SortedIndex];
1215       Если (!SortedLightInfo.SortKey.Fields.bIsNotSimpleLight)
1217         Вызывает check(SortedLightInfo.SortKey.Fields.bHandledByMegaLights && !SortedLightInfo.LightSceneInfo && SortedLightInfo.SimpleLightIndex >= 0)
1219         Если (SortedIndex == SortedLightSet.MegaLightsLightStart)
1221           Объявляет — const int32 NumMegaSimpleLights = SortedLightSet.MegaLightsSimpleLightsEnd - SortedLightSet.MegaLightsLightStart;
1222           Вызывает ForwardLightData.Reserve(ForwardLightData.Num() + NumMegaSimpleLights)
1223           Вызывает ViewSpacePosAndRadiusData.Reserve(ViewSpacePosAndRadiusData.Num() + NumMegaSimpleLights)
1224           Вызывает ViewSpaceDirAndPreprocAngleData.Reserve(ViewSpaceDirAndPreprocAngleData.Num() + NumMegaSimpleLights)
1225           Вызывает ViewSpaceRectPlanesData.Reserve(ViewSpaceRectPlanesData.Num() + NumMegaSimpleLights * NUM_PLANES_PER_RECT_LIGHT)
1226           Вызывает ViewSpaceWeightEstimateData.Reserve(ViewSpaceWeightEstimateData.Num() + NumMegaSimpleLights)
1227           Вызывает IndirectionIndices.Reserve(IndirectionIndices.Num() + NumMegaSimpleLights)
1229           Если (bVisualizeLightShape)
1231             Вызывает VisualizeLightShapeSortKeys.Reserve(VisualizeLightShapeSortKeys.Num() + NumMegaSimpleLights)
1234           Если (bNeedsLightNames)
1236             Вызывает LightNames.Reserve(LightNames.Num() + NumMegaSimpleLights * LightNameBytes)
1240         Если (MegaLightsSupportedStart == MAX_int32)
1242           Записывает в MegaLightsSupportedStart значение ViewSpacePosAndRadiusData.Num()
1245         Объявляет — const int32 SimpleLightIndex = SortedLightInfo.SimpleLightIndex;
1248         Объявляет — const int32 IndexInBuffer = ForwardLightData.AddUninitialized(1);
1249         Объявляет — FForwardLightData& LightData = ForwardLightData[IndexInBuffer];
1251         Объявляет — const FSimpleLightEntry& SimpleLight = SortedLightSet.SimpleLights.InstanceData[SimpleLightIndex];
1252         Объявляет — const FSimpleLightPerViewEntry& SimpleLightPerViewData = SortedLightSet.SimpleLights.GetViewDependentData(SimpleLightIndex, ViewIndex, Views.Num());
1254         Объявляет — int32 PrevForwardLightIndex = INDEX_NONE;
1255         Если (LightGridViewData && SimpleLight.LightId.IsValid())
1257           Записывает в PrevForwardLightIndex значение LightGridViewData->SimpleLightIdToForwardLightIndex.FindRef(SimpleLight.LightId, INDEX_NONE)
1258           Вызывает NewSimpleLightIdToForwardLightIndex.Add(SimpleLight.LightId, IndexInBuffer)
1261         Объявляет — const FLinearColor SimpleLightColor = GetSimpleLightColor(View, SimpleLight);
1262         Вызывает PackLightData(LightData, View, SimpleLight, SimpleLightPerViewData, SimpleLightColor, PrevForwardLightIndex, true /*bHandledByMegaLights*/, GlobalRayEndBias)
1264         Объявляет — const FVector4f ViewSpacePosAndRadius(FVector4f(View.ViewMatrices.GetWorldToView().TransformPosition(SimpleLightPerViewData.Position)), SimpleLight.Radius);
1265         Вызывает ViewSpacePosAndRadiusData.Add(ViewSpacePosAndRadius)
1266         Вызывает ViewSpaceDirAndPreprocAngleData.AddZeroed()
1267         Вызывает ViewSpaceRectPlanesData.AddZeroed(NUM_PLANES_PER_RECT_LIGHT)
1269         Объявляет — FVector4f WeightEstimateData;
1270         Записывает в WeightEstimateData.X значение SimpleLightColor.GetLuminance() * FMath::Max(SimpleLight.DiffuseScale, SimpleLight.SpecularScale)
1271         Записывает в WeightEstimateData.Y значение SimpleLight.Exponent
1272         Записывает в WeightEstimateData.Z значение 0.0f
1273         Записывает в WeightEstimateData.W значение 0.0f
1274         Вызывает ViewSpaceWeightEstimateData.Add(WeightEstimateData)
1276         Вызывает IndirectionIndices.Add(IndexInBuffer)
1278         Если (bVisualizeLightShape)
1280           Объявляет — VisualizeLightShape::FSortKey& SortKey = VisualizeLightShapeSortKeys[VisualizeLightShapeSortKeys.AddUninitialized()];
1281           Записывает в SortKey.LightData.ForwardLightIndex значение IndexInBuffer
1282           Записывает в SortKey.LightData.LightType значение LightType_Point
1283           Записывает в SortKey.Distance значение FVector3f(ViewSpacePosAndRadius).SizeSquared()
1286         Если (bNeedsLightNames)
1288           Объявляет — const int32 FirstCharIndex = LightNames.AddUninitialized(LightNameBytes);
1289           Объявляет — uint8* Dest = &LightNames[FirstCharIndex];
1290           Объявляет — const FAnsiString LightName = FAnsiString::Printf("Simple_%d_%d", SimpleLight.LightId.SourcePrimitiveId, SimpleLight.LightId.LocalId);
1291           Объявляет — const int32 CharsToCopy = FMath::Min<int32>(LightName.Len(), LightNameBytes - 1);
1293           Вызывает FMemory::Memcpy(Dest, *LightName, CharsToCopy)
1294           Записывает в Dest[CharsToCopy] значение 0
1297         Переходит к следующей итерации — continue;
1300       Объявляет — const FLightSceneInfo* const LightSceneInfo = SortedLightInfo.LightSceneInfo;
1301       Объявляет — const FLightSceneProxy* LightProxy = LightSceneInfo->Proxy;
1303       Если (LightSceneInfo->ShouldRenderLight(View) || (AssociatedSecondaryView && LightSceneInfo->ShouldRenderLight(*AssociatedSecondaryView)) || (AssociatedPrimaryView && LightSceneInfo->ShouldRenderLight(*AssociatedPrimaryView)))
1307         Объявляет — FLightRenderParameters LightParameters;
1308         Вызывает LightProxy->GetLightShaderParameters(LightParameters, LightShaderParameterFlags)
1310         Если (LightProxy->IsInverseSquared())
1312           Записывает в LightParameters.FalloffExponent значение 0
1316         Если (View.bIsReflectionCapture)
1318           Обновляет LightParameters.Color операцией *= с LightProxy->GetIndirectLightingScale()
1321         Объявляет — uint32 LightSceneInfoExtraDataPacked = LightSceneInfo->PackExtraData( bAllowStaticLighting, SortedLightInfo.SortKey.Fields.bLightFunction, SortedLightInfo.SortKey.Fields.bHandledByMegaLights, !SortedLightInfo.SortKey.Fields.bClusteredDeferredNotSupported);
1327         Объявляет — const bool bDynamicShadows = ViewFamily.EngineShowFlags.DynamicShadows && VisibleLightInfos.IsValidIndex(LightSceneInfo->Id);
1328         Объявляет — const int32 VirtualShadowMapId = bDynamicShadows ? VisibleLightInfos[LightSceneInfo->Id].GetVirtualShadowMapId( &View ) : INDEX_NONE;
1329         Объявляет — int32 IndexInBuffer = INDEX_NONE;
1332         Если ((SortedLightInfo.SortKey.Fields.LightType == LightType_Point && ViewFamily.EngineShowFlags.PointLights) || (SortedLightInfo.SortKey.Fields.LightType == LightType_Spot && ViewFamily.EngineShowFlags.SpotLights) || (SortedLightInfo.SortKey.Fields.LightType == LightType_Rect && ViewFamily.EngineShowFlags.RectLights) || (GLightBufferMode != (int32)ELightBufferMode::VisibleLocalLights && SortedLightInfo.SortKey.Fields.LightType == LightType_Directional && ViewFamily.EngineShowFlags.DirectionalLights))
1337           Записывает в IndexInBuffer значение GLightBufferMode == (int32)ELightBufferMode::VisibleLightsStableIndices ? LightSceneInfo->Id.GetIndex() : ForwardLightData.AddUninitialized(1)
1338           Объявляет — FForwardLightData& LightData = ForwardLightData[IndexInBuffer];
1340           Объявляет — int32 PrevForwardLightIndex = INDEX_NONE;
1341           Если (LightGridViewData)
1343             Если (LightGridViewData->LightSceneIdToForwardLightIndex.IsValidIndex(LightSceneInfo->Id.GetIndex()))
1345               Записывает в PrevForwardLightIndex значение LightGridViewData->LightSceneIdToForwardLightIndex[LightSceneInfo->Id.GetIndex()]
1347             Иначе
1349               Записывает в PrevForwardLightIndex значение INDEX_NONE
1351               Объявляет — const int32 OldSize = LightGridViewData->LightSceneIdToForwardLightIndex.Num();
1352               Вызывает LightGridViewData->LightSceneIdToForwardLightIndex.SetNumUninitialized(LightSceneInfo->Id.GetIndex() + 1)
1354               Цикл — for (int32 Index = OldSize; Index < LightGridViewData->LightSceneIdToForwardLightIndex.Num(); ++Index)
1356                 Записывает в LightGridViewData->LightSceneIdToForwardLightIndex[Index] значение INDEX_NONE
1359             Записывает в LightGridViewData->LightSceneIdToForwardLightIndex[LightSceneInfo->Id.GetIndex()] значение IndexInBuffer
1362           Если (SortedLightInfo.SortKey.Fields.LightType != LightType_Directional)
1364             Вызывает IndirectionIndices.Add(IndexInBuffer)
1366           Иначе
1368             Объявляет — uint32 DirectionalLightIndex = DirectionalLightIndices.Add(IndexInBuffer);
1370             Если (SortedLightInfo.SortKey.Fields.bHandledByMegaLights && DirectionalMegaLightsSupportedStart == MAX_int32)
1372               Записывает в DirectionalMegaLightsSupportedStart значение DirectionalLightIndex
1376           Объявляет — const float LightFade = GetLightFadeFactor(View, LightProxy);
1377           Обновляет LightParameters.Color операцией *= с LightFade
1378           Обновляет LightParameters.Color операцией *= с LightParameters.GetLightExposureScale(Exposure)
1380           Объявляет — float VolumetricScatteringIntensity = LightProxy->GetVolumetricScatteringIntensity();
1381           Если (LightNeedsSeparateInjectionIntoVolumetricFogForOpaqueShadow(View, LightSceneInfo, VisibleLightInfos[LightSceneInfo->Id], *Scene))
1384             Записывает в VolumetricScatteringIntensity значение 0
1387           Объявляет — float RayEndBias = LightProxy->GetRayEndBias();
1388           Если (RayEndBias < 0.0f)
1390             Записывает в RayEndBias значение GlobalRayEndBias
1393           Вызывает PackLightData( LightData, View, LightParameters, LightSceneInfoExtraDataPacked, LightSceneInfo->Id.GetIndex(), VirtualShadowMapId, PrevForwardLightIndex, VolumetricScatteringIntensity, RayEndBias)
1404           Если (bNeedsLightNames)
1406             Объявляет — const int32 FirstCharIndex = GLightBufferMode == (int32)ELightBufferMode::VisibleLightsStableIndices ? LightSceneInfo->Id.GetIndex() * LightNameBytes : LightNames.AddUninitialized(LightNameBytes);
1409             Объявляет — uint8* Dest = &LightNames[FirstCharIndex];
1410             Объявляет — const FAnsiString LightName = FAnsiString::Printf("%s/%s", StringCast<ANSICHAR>(*LightProxy->GetOwnerNameOrLabel()).Get(), StringCast<ANSICHAR>(*LightProxy->GetComponentFName().ToString()).Get());
1413             Объявляет — const int32 CharsToCopy = FMath::Min<int32>(LightName.Len(), LightNameBytes - 1);
1415             Вызывает FMemory::Memcpy(Dest, *LightName, CharsToCopy)
1416             Записывает в Dest[CharsToCopy] значение 0
1420         Если ((SortedLightInfo.SortKey.Fields.LightType == LightType_Point && ViewFamily.EngineShowFlags.PointLights) || (SortedLightInfo.SortKey.Fields.LightType == LightType_Spot && ViewFamily.EngineShowFlags.SpotLights) || (SortedLightInfo.SortKey.Fields.LightType == LightType_Rect && ViewFamily.EngineShowFlags.RectLights))
1424           Объявляет — const int32 LocalLightIndex = ViewSpacePosAndRadiusData.Num();
1426           Если (SortedLightInfo.SortKey.Fields.bHandledByMegaLights && MegaLightsSupportedStart == MAX_int32)
1428             Записывает в MegaLightsSupportedStart значение LocalLightIndex
1431           Объявляет — const FSphere BoundingSphere = LightProxy->GetBoundingSphere();
1432           Объявляет — const FVector ViewSpaceBoundingSphereCenter(View.ViewMatrices.GetWorldToView().TransformPosition(BoundingSphere.Center));
1433           Объявляет — const float Distance = ViewSpaceBoundingSphereCenter.Z + BoundingSphere.W;
1434           Записывает в FurthestLight значение FMath::Max(FurthestLight, Distance)
1436           Объявляет — const FVector3f LightViewPosition = FVector4f(View.ViewMatrices.GetWorldToView().TransformPosition(LightParameters.WorldPosition));
1437           Объявляет — const FVector3f LightViewDirection = FVector4f(View.ViewMatrices.GetWorldToView().TransformVector((FVector)LightParameters.Direction));
1440           Объявляет — FVector4f ViewSpacePosAndRadius(LightViewPosition, 1.0f / LightParameters.InvRadius);
1441           Вызывает ViewSpacePosAndRadiusData.Add(ViewSpacePosAndRadius)
1443           Объявляет — const bool bIsRectLight = !bRenderRectLightsAsSpotLights && LightProxy->IsRectLight();
1444           Объявляет — const bool bUseTightRectLightCulling = bIsRectLight && LightParameters.RectLightBarnLength > 0.5f && LightParameters.RectLightBarnCosAngle > FMath::Cos(FMath::DegreesToRadians(GetRectLightBarnDoorMaxAngle()));
1447           Объявляет — const float PreProcAngle = SortedLightInfo.SortKey.Fields.LightType == LightType_Spot ? GetTanRadAngleOrZero(LightProxy->GetOuterConeAngle()) : 0.0f;
1448           Объявляет — const uint32 PackedPreProcAngleAndFlags = (FMath::AsUInt(PreProcAngle) & 0xFFFFFFF8) | (LightProxy->HasSourceTexture() ? 0x4 : 0) | (bUseTightRectLightCulling ? 0x2 : 0) | (bIsRectLight ? 0x1 : 0);
1449           Объявляет — FVector4f ViewSpaceDirAndPreprocAngleAndFlags(LightViewDirection, FMath::AsFloat(PackedPreProcAngleAndFlags));
1450           Вызывает ViewSpaceDirAndPreprocAngleData.Add(ViewSpaceDirAndPreprocAngleAndFlags)
1452           Если (bUseTightRectLightCulling)
1454             Объявляет — const FRectLightSceneProxy* RectProxy = (const FRectLightSceneProxy*)LightProxy;
1456             Объявляет — TArray<FPlane, TInlineAllocator<NUM_PLANES_PER_RECT_LIGHT>> Planes;
1458             Вызывает CalculateRectLightCullingPlanes(RectProxy, Planes)
1460             Перебор — for (FPlane& Plane : Planes)
1462               Объявляет — const FPlane4f ViewPlane(Plane.TransformBy(LightProxy->GetLightToWorld() * View.ViewMatrices.GetWorldToView()));
1463               Вызывает ViewSpaceRectPlanesData.Add(FVector4f(FVector3f(ViewPlane), -ViewPlane.W))
1466           Иначе
1468             Вызывает ViewSpaceRectPlanesData.AddZeroed(NUM_PLANES_PER_RECT_LIGHT)
1471           Объявляет — FVector4f WeightEstimateData;
1472           Записывает в WeightEstimateData.X значение LightParameters.Color.GetLuminance() * FMath::Max(LightParameters.DiffuseScale, LightParameters.SpecularScale)
1473           Если (bIsRectLight)
1475             Обновляет WeightEstimateData.X операцией *= с 2.0f * LightParameters.SourceRadius * 2.0f * LightParameters.SourceLength
1477           Записывает в WeightEstimateData.Y значение LightProxy->IsInverseSquared() ? 0.0f : LightParameters.FalloffExponent
1478           Записывает в WeightEstimateData.Z значение 0.0f
1479           Записывает в WeightEstimateData.W значение 0.0f
1480           Вызывает ViewSpaceWeightEstimateData.Add(WeightEstimateData)
1482           Если (bVisualizeLightShape)
1484             Объявляет — VisualizeLightShape::FSortKey& SortKey = VisualizeLightShapeSortKeys[VisualizeLightShapeSortKeys.AddUninitialized()];
1485             Записывает в SortKey.LightData.ForwardLightIndex значение IndexInBuffer
1486             Записывает в SortKey.LightData.LightType значение SortedLightInfo.SortKey.Fields.LightType
1487             Записывает в SortKey.Distance значение (float)ViewSpaceBoundingSphereCenter.SizeSquared()
1490           Обновляет bHasRectLights операцией |= с bIsRectLight
1491           Обновляет bHasTexturedLights операцией |= с LightProxy->HasSourceTexture()
1492           Обновляет LightGridLightingChannelAndMask операцией &= с LightProxy->GetLightingChannelMask()
1494         Иначе
1494           Если (SortedLightInfo.SortKey.Fields.LightType == LightType_Directional && ViewFamily.EngineShowFlags.DirectionalLights)
1499             Объявляет — const float LightIntensitySq = FVector3f(LightParameters.Color).SizeSquared();
1500             Объявляет — const int32 LightForwardShadingPriority = LightProxy->GetDirectionalLightForwardShadingPriority();
1501             Ветка препроцессора — #if WITH_EDITOR
1502               Если (LightForwardShadingPriority > SelectedForwardDirectionalLightPriority)
1505                 Записывает в ConflictingLightCountForForwardShading значение 1
1507               Иначе
1507                 Если (LightForwardShadingPriority == SelectedForwardDirectionalLightPriority)
1510                   Операция — ConflictingLightCountForForwardShading++
1513             Если (LightForwardShadingPriority > SelectedForwardDirectionalLightPriority || (LightForwardShadingPriority == SelectedForwardDirectionalLightPriority && LightIntensitySq > SelectedForwardDirectionalLightIntensitySq))
1517               Записывает в SelectedForwardDirectionalLightPriority значение LightForwardShadingPriority
1518               Записывает в SelectedForwardDirectionalLightIntensitySq значение LightIntensitySq
1519               Записывает в View.ForwardLightingResources.SelectedForwardDirectionalLightProxy значение LightProxy
1520               Записывает в View.ForwardLightingResources.SelectedForwardDirectionalLightIndex значение IndexInBuffer
1522               Записывает в ForwardLightUniformParameters->HasDirectionalLight значение 1
1523               Записывает в ForwardLightUniformParameters->DirectionalLightColor значение FVector3f(LightParameters.Color)
1524               Если (LightProxy->GetUsePerPixelAtmosphereTransmittance())
1529                 Обновляет ForwardLightUniformParameters->DirectionalLightColor операцией *= с FVector3f(LightProxy->GetAtmosphereTransmittanceTowardSun())
1531               Записывает в ForwardLightUniformParameters->DirectionalLightVolumetricScatteringIntensity значение LightProxy->GetVolumetricScatteringIntensity()
1532               Записывает в ForwardLightUniformParameters->DirectionalLightSpecularScale значение FMath::Clamp(LightProxy->GetSpecularScale(), 0.f, 1.f)
1533               Записывает в ForwardLightUniformParameters->DirectionalLightDiffuseScale значение FMath::Clamp(LightProxy->GetDiffuseScale(), 0.f, 1.f)
1534               Записывает в ForwardLightUniformParameters->DirectionalLightDirection значение LightParameters.Direction
1535               Записывает в ForwardLightUniformParameters->DirectionalLightSourceRadius значение LightParameters.SourceRadius
1536               Записывает в ForwardLightUniformParameters->DirectionalLightSoftSourceRadius значение LightParameters.SoftSourceRadius
1537               Записывает в ForwardLightUniformParameters->DirectionalLightSceneInfoExtraDataPacked значение LightSceneInfoExtraDataPacked
1538               Записывает в ForwardLightUniformParameters->DirectionalLightVSM значение INDEX_NONE
1539               Записывает в ForwardLightUniformParameters->DirectionalLightLightFunctionAtlasLightIndex значение LightParameters.LightFunctionAtlasLightIndex
1540               Записывает в ForwardLightUniformParameters->DirectionalLightAffectsTranslucentLighting значение LightParameters.bAffectsTranslucentLighting ? 1 : 0
1541               Записывает в ForwardLightUniformParameters->DirectionalLightHandledByMegaLights значение SortedLightInfo.SortKey.Fields.bHandledByMegaLights ? 1 : 0
1543               Объявляет — const FVector2D FadeParams = LightProxy->GetDirectionalLightDistanceFadeParameters(View.GetFeatureLevel(), LightSceneInfo->IsPrecomputedLightingValid(), View.MaxShadowCascades);
1545               Записывает в ForwardLightUniformParameters->DirectionalLightDistanceFadeMAD значение FVector2f(FadeParams.Y, -FadeParams.X * FadeParams.Y)
1547               Объявляет — const FMatrix TranslatedWorldToWorld = FTranslationMatrix(-View.ViewMatrices.GetPreViewTranslation());
1549               Если (bDynamicShadows)
1551                 Объявляет — const TArray<FProjectedShadowInfo*, SceneRenderingAllocator>& DirectionalLightShadowInfos = VisibleLightInfos[LightSceneInfo->Id].AllProjectedShadows;
1553                 Записывает в ForwardLightUniformParameters->DirectionalLightVSM значение VirtualShadowMapId
1555                 Записывает в DirLightShadowParameters->NumDirectionalLightCascades значение 0
1557                 Записывает в DirLightShadowParameters->CascadeEndDepths значение FVector4f(MAX_FLT, MAX_FLT, MAX_FLT, MAX_FLT)
1559                 Перебор — for (const FProjectedShadowInfo* ShadowInfo : DirectionalLightShadowInfos)
1561                   Если (ShadowInfo->DependentView)
1564                     Если (ShadowInfo->DependentView != &View && ShadowInfo->DependentView != View.GetPrimaryView())
1566                       Переходит к следующей итерации — continue;
1570                   Объявляет — const int32 CascadeIndex = ShadowInfo->CascadeSettings.ShadowSplitIndex;
1572                   Если (ShadowInfo->IsWholeSceneDirectionalShadow() && !ShadowInfo->HasVirtualShadowMap() && ShadowInfo->bAllocated && CascadeIndex < GMaxForwardShadowCascades)
1574                     Объявляет — const FMatrix WorldToShadow = ShadowInfo->GetWorldToShadowMatrix(DirLightShadowParameters->DirectionalLightShadowmapMinMax[CascadeIndex]);
1575                     Объявляет — const FMatrix44f TranslatedWorldToShadow = FMatrix44f(TranslatedWorldToWorld * WorldToShadow);
1577                     Операция — DirLightShadowParameters->NumDirectionalLightCascades++
1578                     Записывает в DirLightShadowParameters->DirectionalLightTranslatedWorldToShadowMatrix[CascadeIndex] значение TranslatedWorldToShadow
1579                     Записывает в DirLightShadowParameters->CascadeEndDepths[CascadeIndex] значение ShadowInfo->CascadeSettings.SplitFar
1581                     Если (CascadeIndex == 0)
1583                       Записывает в DirLightShadowParameters->DirectionalLightShadowmapAtlas значение GraphBuilder.RegisterExternalTexture(ShadowInfo->RenderTargets.DepthTarget)
1584                       Записывает в DirLightShadowParameters->DirectionalLightDepthBias значение ShadowInfo->GetShaderDepthBias()
1585                       Объявляет — FVector2D AtlasSize = DirLightShadowParameters->DirectionalLightShadowmapAtlas->Desc.Extent;
1586                       Записывает в DirLightShadowParameters->DirectionalLightShadowmapAtlasBufferSize значение FVector4f(AtlasSize.X, AtlasSize.Y, 1.0f / AtlasSize.X, 1.0f / AtlasSize.Y)
1592               Объявляет — const FStaticShadowDepthMap* StaticShadowDepthMap = LightSceneInfo->Proxy->GetStaticShadowDepthMap();
1593               Объявляет — const uint32 bStaticallyShadowedValue = LightSceneInfo->IsPrecomputedLightingValid() && StaticShadowDepthMap && StaticShadowDepthMap->Data && !StaticShadowDepthMap->Data->WorldToLight.ContainsNaN() && StaticShadowDepthMap->TextureRHI ? 1 : 0;
1598               Записывает в DirLightShadowParameters->DirectionalLightUseStaticShadowing значение bStaticallyShadowedValue
1599               Если (bStaticallyShadowedValue)
1601                 Объявляет — const FMatrix44f TranslatedWorldToShadow = FMatrix44f(TranslatedWorldToWorld * StaticShadowDepthMap->Data->WorldToLight);
1602                 Записывает в DirLightShadowParameters->DirectionalLightStaticShadowBufferSize значение FVector4f(StaticShadowDepthMap->Data->ShadowMapSizeX, StaticShadowDepthMap->Data->ShadowMapSizeY, 1.0f / StaticShadowDepthMap->Data->ShadowMapSizeX, 1.0f / StaticShadowDepthMap->Data->ShadowMapSizeY)
1603                 Записывает в DirLightShadowParameters->DirectionalLightTranslatedWorldToStaticShadow значение TranslatedWorldToShadow
1604                 Записывает в DirLightShadowParameters->DirectionalLightStaticShadowmap значение StaticShadowDepthMap->TextureRHI
1606               Иначе
1608                 Записывает в DirLightShadowParameters->DirectionalLightStaticShadowBufferSize значение FVector4f(0, 0, 0, 0)
1609                 Записывает в DirLightShadowParameters->DirectionalLightTranslatedWorldToStaticShadow значение FMatrix44f::Identity
1610                 Записывает в DirLightShadowParameters->DirectionalLightStaticShadowmap значение GWhiteTexture->TextureRHI
1617     Если (LightGridViewData)
1619       Записывает в LightGridViewData->SimpleLightIdToForwardLightIndex значение MoveTemp(NewSimpleLightIdToForwardLightIndex)
1623     Если (SimpleLightsEnd > 0)
1625       Вызывает ForwardLightData.Reserve(ForwardLightData.Num() + SimpleLightsEnd)
1627       Объявляет — const FSimpleLightArray& SimpleLights = SortedLightSet.SimpleLights;
1629       Цикл — for (int32 SortedIndex = 0; SortedIndex < SimpleLightsEnd; ++SortedIndex)
1631         Вызывает check(SortedLightSet.SortedLights[SortedIndex].LightSceneInfo == nullptr)
1632         Вызывает check(!SortedLightSet.SortedLights[SortedIndex].SortKey.Fields.bIsNotSimpleLight)
1634         Объявляет — int32 SimpleLightIndex = SortedLightSet.SortedLights[SortedIndex].SimpleLightIndex;
1636         Объявляет — const int32 IndexInBuffer = ForwardLightData.AddUninitialized(1);
1637         Объявляет — FForwardLightData& LightData = ForwardLightData[IndexInBuffer];
1639         Объявляет — const FSimpleLightEntry& SimpleLight = SimpleLights.InstanceData[SimpleLightIndex];
1640         Объявляет — const FSimpleLightPerViewEntry& SimpleLightPerViewData = SimpleLights.GetViewDependentData(SimpleLightIndex, ViewIndex, Views.Num());
1641         Объявляет — const FLinearColor SimpleLightColor = GetSimpleLightColor(View, SimpleLight);
1642         Вызывает PackLightData(LightData, View, SimpleLight, SimpleLightPerViewData, SimpleLightColor, INDEX_NONE /*PrevLocalLightIndex*/, false /*bHandledByMegaLights*/, GlobalRayEndBias)
1644         Объявляет — FVector4f ViewSpacePosAndRadius(FVector4f(View.ViewMatrices.GetWorldToView().TransformPosition(SimpleLightPerViewData.Position)), SimpleLight.Radius);
1645         Записывает в ViewSpacePosAndRadiusData[SortedIndex] значение ViewSpacePosAndRadius
1647         Записывает в IndirectionIndices[SortedIndex] значение IndexInBuffer
1649         Если (bVisualizeLightShape)
1651           Объявляет — VisualizeLightShape::FSortKey& SortKey = VisualizeLightShapeSortKeys[SortedIndex];
1652           Записывает в SortKey.LightData.ForwardLightIndex значение IndexInBuffer
1653           Записывает в SortKey.LightData.LightType значение LightType_Point
1654           Записывает в SortKey.Distance значение FVector3f(ViewSpacePosAndRadius).SizeSquared()
1660   Ветка препроцессора — #if WITH_EDITOR
1662     Обновляет bMultipleDirLightsConflictForForwardShading операцией |= с ConflictingLightCountForForwardShading >= 2
1665   Объявляет — const int32 NumLightsFinal = ForwardLightData.Num();
1666   Объявляет — const int32 NumVisibleLocalLights = ViewSpacePosAndRadiusData.Num();
1668   Записывает в MegaLightsSupportedStart значение FMath::Min<int32>(MegaLightsSupportedStart, NumVisibleLocalLights)
1672   Операция — static_assert(sizeof(FForwardLightData) % sizeof(FVector4f) == 0, "ForwardLightBuffer is used as a StructuredBuffer<float4> in the shader");
1673   Объявляет — const uint32 ForwardLightDataSizeNumFloat4 = (NumLightsFinal * sizeof(FForwardLightData)) / sizeof(FVector4f);
1675   Объявляет — FRDGBufferRef DirectionalLightIndicesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("DirectionalLightIndicesBuffer"), DirectionalLightIndices);
1677   Записывает в View.bLightGridHasRectLights значение bHasRectLights
1678   Записывает в View.bLightGridHasTexturedLights значение bHasTexturedLights
1679   Записывает в View.LightGridLightingChannelAndMask значение LightGridLightingChannelAndMask
1681   Объявляет — const FIntPoint LightGridSizeXY = FIntPoint::DivideAndRoundUp(View.ViewRect.Size(), GLightGridPixelSize);
1682   Если (AssociatedPrimaryView)
1686     Вызывает check(PerViewForwardLightUniformParameters[View.PrimaryViewIndex]->NumLocalLights == NumVisibleLocalLights)
1687     Записывает в ForwardLightUniformParameters->ForwardLightBuffer значение PerViewForwardLightUniformParameters[View.PrimaryViewIndex]->ForwardLightBuffer
1688     Записывает в ForwardLightUniformParameters->LightNamesBuffer значение PerViewForwardLightUniformParameters[View.PrimaryViewIndex]->LightNamesBuffer
1690   Иначе
1692     Объявляет — FRDGBufferRef ForwardLightBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("ForwardLightBuffer"), TConstArrayView<FVector4f>(reinterpret_cast<const FVector4f*>(ForwardLightData.GetData()), ForwardLightDataSizeNumFloat4));
1694     Записывает в ForwardLightUniformParameters->ForwardLightBuffer значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(ForwardLightBuffer))
1696     Объявляет — FRDGBufferRef LightNamesBuffer = CreateByteAddressBuffer(GraphBuilder, bNeedsLightNames ? TEXT("LightNamesBuffer") : TEXT("DummyLightNamesBuffer"), MoveTemp(LightNames));
1697     Записывает в ForwardLightUniformParameters->LightNamesBuffer значение GraphBuilder.CreateSRV(LightNamesBuffer)
1700   Если (AssociatedSecondaryView)
1703     Записывает в ForwardLightUniformParameters->PreViewTranslationOffsetISR значение FVector4f(FVector3f(AssociatedSecondaryView->ViewMatrices.GetPreViewTranslation() - View.ViewMatrices.GetPreViewTranslation()), 0.0f)
1705   Иначе
1705     Если (AssociatedPrimaryView)
1708       Записывает в ForwardLightUniformParameters->PreViewTranslationOffsetISR значение FVector4f(FVector3f(View.ViewMatrices.GetPreViewTranslation() - AssociatedPrimaryView->ViewMatrices.GetPreViewTranslation()), 0.0f)
1710     Иначе
1712       Записывает в ForwardLightUniformParameters->PreViewTranslationOffsetISR значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
1715   Записывает в ForwardLightUniformParameters->DirectionalLightIndices значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(DirectionalLightIndicesBuffer))
1716   Записывает в ForwardLightUniformParameters->NumLocalLights значение NumVisibleLocalLights
1717   Записывает в ForwardLightUniformParameters->NumDirectionalLights значение DirectionalLightIndices.Num()
1718   Записывает в ForwardLightUniformParameters->NumReflectionCaptures значение View.NumBoxReflectionCaptures + View.NumSphereReflectionCaptures
1719   Записывает в ForwardLightUniformParameters->NumGridCells значение LightGridSizeXY.X * LightGridSizeXY.Y * GLightGridSizeZ
1720   Записывает в ForwardLightUniformParameters->CulledGridSize значение FIntVector(LightGridSizeXY.X, LightGridSizeXY.Y, GLightGridSizeZ)
1721   Записывает в ForwardLightUniformParameters->MaxCulledLightsPerCell значение GLightLinkedListCulling ? NumVisibleLocalLights : GMaxCulledLightsPerCell
1722   Записывает в ForwardLightUniformParameters->LightGridPixelSizeShift значение FMath::FloorLog2(GLightGridPixelSize)
1723   Записывает в ForwardLightUniformParameters->DirectionalMegaLightsSupportedStartIndex значение DirectionalMegaLightsSupportedStart
1724   Записывает в ForwardLightUniformParameters->DirectLightingShowFlag значение (ViewFamily.EngineShowFlags.Lighting && ViewFamily.EngineShowFlags.DirectLighting) ? 1 : 0
1727   Объявляет — const float KilometersToCentimeters = 100000.0f;
1728   Объявляет — const float LightCullingMaxDistance = GLightCullingMaxDistanceOverrideKilometers <= 0.0f ? (float)UE_OLD_HALF_WORLD_MAX / 5.0f : GLightCullingMaxDistanceOverrideKilometers * KilometersToCentimeters;
1729   Объявляет — float FarPlane = FMath::Min(FMath::Max(FurthestLight, View.FurthestReflectionCaptureDistance), LightCullingMaxDistance);
1730   Объявляет — FVector ZParams = GetLightGridZParams(View.NearClippingDistance, FarPlane + 10.f);
1731   Записывает в ForwardLightUniformParameters->LightGridZParams значение (FVector3f)ZParams
1733   Объявляет — const uint64 NumIndexableLights = !bLightGridUses16BitBuffers ? (1llu << (sizeof(FLightIndexType32) * 8llu)) : (1llu << (sizeof(FLightIndexType) * 8llu));
1735   Если ((uint64)ForwardLightData.Num() > NumIndexableLights)
1737     Объявляет — static bool bWarned = false;
1739     Если (!bWarned)
1741       Вызывает UE_LOGF(LogRenderer, Warning, "Exceeded indexable light count, glitches will be visible (%u / %llu)", ForwardLightData.Num(), NumIndexableLights)
1742       Записывает в bWarned значение true
1746   Вызывает check(ViewSpacePosAndRadiusData.Num() == NumVisibleLocalLights)
1747   Вызывает check(ViewSpaceDirAndPreprocAngleData.Num() == NumVisibleLocalLights)
1748   Вызывает check(ViewSpaceRectPlanesData.Num() == NumVisibleLocalLights * NUM_PLANES_PER_RECT_LIGHT)
1749   Вызывает check(ViewSpaceWeightEstimateData.Num() == NumVisibleLocalLights)
1750   Вызывает check(IndirectionIndices.Num() == NumVisibleLocalLights)
1752   Если (bVisualizeLightShape && VisualizeLightShapeSortKeys.Num() > 0)
1754     Объявляет — FRDGUploadData<VisualizeLightShape::FLightInfo> VisualizeLightShapeLightInfo(GraphBuilder, VisualizeLightShapeSortKeys.Num());
1756     Вызывает GraphBuilder.AddSetupTask([SortKeys = MoveTemp(VisualizeLightShapeSortKeys), VisualizeLightShapeLightInfo]() { SCOPED_NAMED_EVENT(VisualizeLightShapeSortLights, FColor::Emerald); Algo::Sort(SortKeys, TGreater<>()); for (int32 Index = 0; Index < SortKeys.Num(); ++Index) { VisualizeLightShapeLightInfo[Index] = SortKeys[Index].LightData; } })
1768     Записывает в View.ForwardLightingResources.VisualizeLightShapeLightInfos значение TConstArrayView<VisualizeLightShape::FLightInfo>(VisualizeLightShapeLightInfo.GetData(), VisualizeLightShapeLightInfo.Num())
1769     Записывает в View.ForwardLightingResources.VisualizeLightShapeLightInfoBuffer значение CreateUploadBuffer(GraphBuilder, TEXT("VisualizeLightShape.LightInfos"), VisualizeLightShapeLightInfo)
1772   Объявляет — FRDGBufferRef LightViewSpacePositionAndRadius = CreateStructuredBuffer(GraphBuilder, TEXT("ViewSpacePosAndRadiusData"), TConstArrayView<FVector4f>(ViewSpacePosAndRadiusData));
1773   Объявляет — FRDGBufferRef LightViewSpaceDirAndPreprocAngle = CreateStructuredBuffer(GraphBuilder, TEXT("ViewSpaceDirAndPreprocAngleData"), TConstArrayView<FVector4f>(ViewSpaceDirAndPreprocAngleData));
1774   Объявляет — FRDGBufferRef LightViewSpaceRectPlanes = CreateStructuredBuffer(GraphBuilder, TEXT("ViewSpaceRectPlanesData"), TConstArrayView<FVector4f>(ViewSpaceRectPlanesData));
1775   Объявляет — FRDGBufferRef LightViewSpaceWeightEstimate = CreateStructuredBuffer(GraphBuilder, TEXT("ViewSpaceWeightEstimateData"), TConstArrayView<FVector4f>(ViewSpaceWeightEstimateData));
1777   Объявляет — FRDGBufferSRVRef LightViewSpacePositionAndRadiusSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(LightViewSpacePositionAndRadius));
1778   Объявляет — FRDGBufferSRVRef LightViewSpaceDirAndPreprocAngleSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(LightViewSpaceDirAndPreprocAngle));
1779   Объявляет — FRDGBufferSRVRef LightViewSpaceRectPlanesSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(LightViewSpaceRectPlanes));
1780   Объявляет — FRDGBufferSRVRef LightViewSpaceWeightEstimateSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(LightViewSpaceWeightEstimate));
1782   Объявляет — FRDGBufferRef IndirectionIndicesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("IndirectionIndices"), TConstArrayView<int32>(IndirectionIndices));
1783   Объявляет — FRDGBufferSRVRef IndirectionIndicesSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(IndirectionIndicesBuffer));
1786   Объявляет — const FIntPoint MaxLightGridSizeXY = FIntPoint::DivideAndRoundUp(View.GetSceneTexturesConfig().Extent, GLightGridPixelSize);
1788   Объявляет — const int32 MaxNumCells = MaxLightGridSizeXY.X * MaxLightGridSizeXY.Y * GLightGridSizeZ * NumCulledGridPrimitiveTypes;
1790   Объявляет — uint32 LightGridCullMarginXY = MegaLights::IsEnabled(ViewFamily) ? MegaLights::GetSampleMargin() : 0;
1791   Объявляет — uint32 LightGridCullMarginZ = 0;
1792   Объявляет — FVector3f LightGridCullMarginZParams = FVector3f::ZeroVector;
1793   Объявляет — uint32 LightGridCullMaxZ = 0;
1794   Если (ShouldRenderVolumetricFog())
1796     Объявляет — uint32 MarginInVolumetricFogGridCells = 1 + (MegaLights::IsEnabled(ViewFamily) && MegaLights::UseVolume() ? MegaLights::GetSampleMargin() : 0);
1797     Записывает в LightGridCullMarginXY значение MarginInVolumetricFogGridCells * GetVolumetricFogGridPixelSize()
1798     Записывает в LightGridCullMarginZ значение MarginInVolumetricFogGridCells
1800     Объявляет — FVolumetricFogGlobalData VolumetricFogParamaters;
1801     Вызывает SetupVolumetricFogGlobalData(View, VolumetricFogParamaters)
1802     Записывает в LightGridCullMarginZParams значение VolumetricFogParamaters.GridZParams
1803     Записывает в LightGridCullMaxZ значение VolumetricFogParamaters.ViewGridSize.Z
1806   Записывает в ForwardLightUniformParameters->CulledBufferOffsetISR значение MaxNumCells
1808   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "CullLights %ux%ux%u NumLights %u NumCaptures %u", ForwardLightUniformParameters->CulledGridSize.X, ForwardLightUniformParameters->CulledGridSize.Y, ForwardLightUniformParameters->CulledGridSize.Z, ForwardLightUniformParameters->NumLocalLights, ForwardLightUniformParameters->NumReflectionCaptures)
1815   Объявляет — FLightGrid ParentLightGrid;
1816   Объявляет — uint32 ParentLightGridFactor = 1;
1818   Если (CVarLightCullingTwoLevel.GetValueOnRenderThread() && (int32)ForwardLightUniformParameters->NumLocalLights > CVarLightCullingTwoLevelThreshold.GetValueOnRenderThread())
1820     Записывает в ParentLightGridFactor значение (uint32)FMath::Pow(2.0f, FMath::Clamp(CVarLightCullingTwoLevelExponent.GetValueOnRenderThread(), 1, 4))
1822     Объявляет — FIntVector ParentLightGridSize = FIntVector::DivideAndRoundUp(ForwardLightUniformParameters->CulledGridSize, ParentLightGridFactor);
1824     Записывает в ParentLightGrid значение LightGridInjection( GraphBuilder, View, ParentLightGridSize, FMath::FloorLog2(GLightGridPixelSize * ParentLightGridFactor), ParentLightGridFactor, MaxNumCells, // TODO: could potentially be reduced on coarse grid ForwardLightUniformParameters->LightGridZParams, LightGridCullMarginXY, LightGridCullMarginZ, LightGridCullMarginZParams, LightGridCullMaxZ, ForwardLightUniformParameters->NumLocalLights, ForwardLightUniformParameters->NumReflectionCaptures, MegaLightsSupportedStart, bLightGridUses16BitBuffers, bHasRectLights && (GLightGridRefineRectLightBounds != 0), LightViewSpacePositionAndRadiusSRV, LightViewSpaceDirAndPreprocAngleSRV, LightViewSpaceRectPlanesSRV, LightViewSpaceWeightEstimateSRV, nullptr, /*bThreadGroupPerCell*/ true, /*bThreadGroupSize32*/ false, nullptr, nullptr, 1)
1853   Объявляет — const int32 WorkloadDistributionMode = CVarLightCullingWorkloadDistributionMode.GetValueOnRenderThread();
1855   Объявляет — uint32 NumThreadsPerCell = 1;
1857   Если (WorkloadDistributionMode == 1)
1859     Записывает в NumThreadsPerCell значение 64
1861   Иначе
1861     Если (WorkloadDistributionMode == 2 && GRHIMinimumWaveSize <= 32)
1863       Записывает в NumThreadsPerCell значение 32
1866   Объявляет — FLightGrid LightGrid = LightGridInjection( GraphBuilder, View, ForwardLightUniformParameters->CulledGridSize, ForwardLightUniformParameters->LightGridPixelSizeShift, 1, MaxNumCells, ForwardLightUniformParameters->LightGridZParams, LightGridCullMarginXY, LightGridCullMarginZ, LightGridCullMarginZParams, LightGridCullMaxZ, ForwardLightUniformParameters->NumLocalLights, ForwardLightUniformParameters->NumReflectionCaptures, MegaLightsSupportedStart, bLightGridUses16BitBuffers, bHasRectLights && (GLightGridRefineRectLightBounds != 0), LightViewSpacePositionAndRadiusSRV, LightViewSpaceDirAndPreprocAngleSRV, LightViewSpaceRectPlanesSRV, LightViewSpaceWeightEstimateSRV, IndirectionIndicesSRV, NumThreadsPerCell > 1, NumThreadsPerCell == 32, ParentLightGrid.NumCulledLightsGridSRV, ParentLightGrid.CulledLightDataGridSRV, ParentLightGridFactor);
1894   Записывает в ForwardLightUniformParameters->CulledLightDataGrid32Bit значение LightGrid.CulledLightDataGridSRV
1895   Записывает в ForwardLightUniformParameters->CulledLightDataGrid16Bit значение LightGrid.CulledLightDataGridSRV
1896   Записывает в ForwardLightUniformParameters->NumCulledLightsGrid значение LightGrid.NumCulledLightsGridSRV
1899 Ветка препроцессора — #if WITH_EDITOR
1900   Если (bMultipleDirLightsConflictForForwardShading)
1902     Вызывает OnGetOnScreenMessages.AddLambda([](FScreenMessageWriter& ScreenMessageWriter)->void { static const FText Message = NSLOCTEXT("Renderer", "MultipleDirLightsConflictForForwardShading", "Multiple directional lights are competing to be the single one used for forward shading, translucent, water or volumetric fog. Please adjust their ForwardShadingPriority.\nAs a fallback, the main directional light will be selected based on overall brightness."); ScreenMessageWriter.DrawLine(Message, 10, FColor::Orange); })
1910 Возвращает Result
```

<a id="sym-1532287"></a>

## FSceneRenderer::ComputeLightGrid::__anon1b1c5fba0102

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 1757 · function

```
FSceneRenderer::ComputeLightGrid::__anon1b1c5fba0102()
```

Лямбда AST · строки 1757–1766

```
1756 Захват лямбды — [SortKeys = MoveTemp(VisualizeLightShapeSortKeys), VisualizeLightShapeLightInfo]
1758 Вызывает SCOPED_NAMED_EVENT(VisualizeLightShapeSortLights, FColor::Emerald)
1760 Вызывает Algo::Sort(SortKeys, TGreater<>())
1762 Цикл — for (int32 Index = 0; Index < SortKeys.Num(); ++Index)
1764   Записывает в VisualizeLightShapeLightInfo[Index] значение SortKeys[Index].LightData
```

<a id="sym-1532288"></a>

## FSceneRenderer::ComputeLightGrid::__anon1b1c5fba0202

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 1903 · function

```
void FSceneRenderer::ComputeLightGrid::__anon1b1c5fba0202(FScreenMessageWriter& ScreenMessageWriter)
```

Лямбда AST · строки 1903–1906

```
1902 Захват лямбды — []
1904 Объявляет — static const FText Message = NSLOCTEXT("Renderer", "MultipleDirLightsConflictForForwardShading", "Multiple directional lights are competing to be the single one used for forward shading, translucent, water or volumetric fog. Please adjust their ForwardShadingPriority.\nAs a fallback, the main directional light will be selected based on overall brightness.");
1905 Вызывает ScreenMessageWriter.DrawLine(Message, 10, FColor::Orange)
```

<a id="sym-1532289"></a>

## FSceneRenderer::PrepareForwardLightData

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 1913 · function

```
FComputeLightGridOutput FSceneRenderer::PrepareForwardLightData(FRDGBuilder & GraphBuilder,bool bCullLightsToGrid,const FSortedLightSetSceneInfo & SortedLightSet)
```

AST · строки 1913–2043

```
1915 Вызывает SCOPED_NAMED_EVENT(PrepareForwardLightData, FColor::Emerald)
1917 Объявляет — FComputeLightGridArray<FForwardLightUniformParameters*> PerViewForwardLightUniformParameters;
1918 Вызывает PerViewForwardLightUniformParameters.Reserve(Views.Num())
1920 Объявляет — FComputeLightGridArray<FForwardDirectionalLightShadowMapParameters*> PerViewForwardDirLightShadowParameters;
1921 Вызывает PerViewForwardDirLightShadowParameters.Reserve(Views.Num())
1923 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
1925   Вызывает PerViewForwardLightUniformParameters.Add(GraphBuilder.AllocParameters<FForwardLightUniformParameters>())
1926   Вызывает PerViewForwardDirLightShadowParameters.Add(GraphBuilder.AllocParameters<FForwardDirectionalLightShadowMapParameters>())
1932 Объявляет — const bool bRenderRectLightsAsSpotLights = RenderRectLightsAsSpotLights(FeatureLevel);
1933 Объявляет — const uint32 LightShaderParameterFlags = bRenderRectLightsAsSpotLights ? ELightShaderParameterFlags::RectAsSpotLight : 0u;
1935 Объявляет — UE::Tasks::FTask PrerequisiteTask;
1937 Объявляет — const int32 MaxLightId = Scene->GPUScene.GetMaxLightId();
1939 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
1941   Объявляет — const FViewInfo& View = Views[ViewIndex];
1943   Объявляет — const float Exposure = View.GetLastEyeAdaptationExposure();
1945   Объявляет — FRDGUploadData<FLightViewData> LightViewData(GraphBuilder, FMath::Max(1, MaxLightId));
1947   Вызывает GraphBuilder.AddSetupTask([this, &View, &SortedLightSet, LightViewData, LightShaderParameterFlags, Exposure] { SCOPED_NAMED_EVENT(PrepareLightViewData, FColor::Green); const bool bAllowStaticLighting = IsStaticLightingAllowed(); for (int32 SortedIndex = SortedLightSet.SimpleLightsEnd; SortedIndex < SortedLightSet.SortedLights.Num(); ++SortedIndex) { const FSortedLightSceneInfo& SortedLightInfo = SortedLightSet.SortedLights[SortedIndex]; // We can have simple lights past SimpleLightsEnd if they are handled by MegaLights if (!SortedLightInfo.LightSceneInfo) { check(!SortedLightInfo.SortKey.Fields.bIsNotSimpleLight && SortedLightInfo.SortKey.Fields.bHandledByMegaLights); continue; } const FLightSceneInfo* const LightSceneInfo = SortedLightInfo.LightSceneInfo; const FLightSceneProxy* LightProxy = LightSceneInfo->Proxy; const FLightSceneId LightSceneId = LightSceneInfo->Id; if (!ensureMsgf(LightViewData.IsValidIndex(LightSceneId.GetIndex()), TEXT("Visible light is missing from GPU Scene."))) { continue; } if (!ensureMsgf(Scene->Lights.IsValidIndex(LightSceneId), TEXT("Visible light is missing from GPU Scene."))) { continue; } if (!ensureMsgf(VisibleLightInfos.IsValidIndex(LightSceneId), TEXT("Visible light doesn't have valid info."))) { continue; } FLightViewData& CurrentLightViewData = LightViewData[LightSceneId.GetIndex()]; if (LightSceneInfo->ShouldRenderLight(View)) { FLightRenderParameters LightParameters; LightProxy->GetLightShaderParameters(LightParameters, LightShaderParameterFlags); const float LightFade = GetLightFadeFactor(View, LightProxy); float VolumetricScatteringIntensity = LightProxy->GetVolumetricScatteringIntensity(); if (LightNeedsSeparateInjectionIntoVolumetricFogForOpaqueShadow(View, LightSceneInfo, VisibleLightInfos[LightSceneId], *Scene)) { // Disable this lights forward shading volumetric scattering contribution VolumetricScatteringIntensity = 0; } const int32 VirtualShadowMapId = ViewFamily.EngineShowFlags.DynamicShadows ? VisibleLightInfos[LightSceneId].GetVirtualShadowMapId(&View) : INDEX_NONE; CurrentLightViewData.TranslatedWorldPosition = FVector3f(LightParameters.WorldPosition + View.ViewMatrices.GetPreViewTranslation()); CurrentLightViewData.Color = FVector3f(LightParameters.Color) * LightFade * LightParameters.GetLightExposureScale(Exposure); CurrentLightViewData.VolumetricScatteringIntensity = VolumetricScatteringIntensity; CurrentLightViewData.VirtualShadowMapId = VirtualShadowMapId; CurrentLightViewData.LightSceneInfoExtraDataPacked = LightSceneInfo->PackExtraData(bAllowStaticLighting, false, false, false); // TODO: bLightFunction, bMegaLight, bClusteredDeferredSupported CurrentLightViewData.RectLightAtlasUVOffset = LightParameters.RectLightAtlasUVOffset; CurrentLightViewData.RectLightAtlasUVScale = LightParameters.RectLightAtlasUVScale; CurrentLightViewData.RectLightAtlasMaxLevel = LightParameters.RectLightAtlasMaxLevel; CurrentLightViewData.IESAtlasIndex = LightParameters.IESAtlasIndex; } else { CurrentLightViewData.TranslatedWorldPosition = FVector3f::ZeroVector; CurrentLightViewData.Color = FVector3f::ZeroVector; CurrentLightViewData.VolumetricScatteringIntensity = 0.0f; CurrentLightViewData.VirtualShadowMapId = INDEX_NONE; CurrentLightViewData.LightSceneInfoExtraDataPacked = 0; CurrentLightViewData.RectLightAtlasUVOffset = FVector2f::ZeroVector; CurrentLightViewData.RectLightAtlasUVScale = FVector2f::ZeroVector; CurrentLightViewData.RectLightAtlasMaxLevel = FLightRenderParameters::GetRectLightAtlasInvalidMIPLevel(); CurrentLightViewData.IESAtlasIndex = INDEX_NONE; } } }, PrerequisiteTask)
2027   Объявляет — FRDGBufferRef LightViewDataBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("LightViewData"), LightViewData);
2029   Объявляет — FForwardLightUniformParameters* ForwardLightUniformParameters = PerViewForwardLightUniformParameters[ViewIndex];
2030   Записывает в ForwardLightUniformParameters->LightViewData значение GraphBuilder.CreateSRV(LightViewDataBuffer)
2033 Объявляет — FComputeLightGridOutput Result = ComputeLightGrid(GraphBuilder, bCullLightsToGrid, SortedLightSet, PerViewForwardLightUniformParameters, PerViewForwardDirLightShadowParameters);
2035 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
2037   Объявляет — FViewInfo& View = Views[ViewIndex];
2038   Вызывает View.ForwardLightingResources.SetUniformBuffer(GraphBuilder.CreateUniformBuffer(PerViewForwardLightUniformParameters[ViewIndex]))
2039   Вызывает View.ForwardLightingResources.SetShadowUniformBuffer(GraphBuilder.CreateUniformBuffer(PerViewForwardDirLightShadowParameters[ViewIndex]))
2042 Возвращает Result
```

<a id="sym-1532290"></a>

## FSceneRenderer::PrepareForwardLightData::__anon1b1c5fba0302

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 1948 · function

```
FSceneRenderer::PrepareForwardLightData::__anon1b1c5fba0302
```

Лямбда AST · строки 1948–2025

```
1947 Захват лямбды — [this, &View, &SortedLightSet, LightViewData, LightShaderParameterFlags, Exposure]
1949 Вызывает SCOPED_NAMED_EVENT(PrepareLightViewData, FColor::Green)
1951 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
1953 Цикл — for (int32 SortedIndex = SortedLightSet.SimpleLightsEnd; SortedIndex < SortedLightSet.SortedLights.Num(); ++SortedIndex)
1955   Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLightSet.SortedLights[SortedIndex];
1958   Если (!SortedLightInfo.LightSceneInfo)
1960     Вызывает check(!SortedLightInfo.SortKey.Fields.bIsNotSimpleLight && SortedLightInfo.SortKey.Fields.bHandledByMegaLights)
1961     Переходит к следующей итерации — continue;
1964   Объявляет — const FLightSceneInfo* const LightSceneInfo = SortedLightInfo.LightSceneInfo;
1965   Объявляет — const FLightSceneProxy* LightProxy = LightSceneInfo->Proxy;
1967   Объявляет — const FLightSceneId LightSceneId = LightSceneInfo->Id;
1969   Если (!ensureMsgf(LightViewData.IsValidIndex(LightSceneId.GetIndex()), TEXT("Visible light is missing from GPU Scene.")))
1971     Переходит к следующей итерации — continue;
1974   Если (!ensureMsgf(Scene->Lights.IsValidIndex(LightSceneId), TEXT("Visible light is missing from GPU Scene.")))
1976     Переходит к следующей итерации — continue;
1979   Если (!ensureMsgf(VisibleLightInfos.IsValidIndex(LightSceneId), TEXT("Visible light doesn't have valid info.")))
1981     Переходит к следующей итерации — continue;
1984   Объявляет — FLightViewData& CurrentLightViewData = LightViewData[LightSceneId.GetIndex()];
1986   Если (LightSceneInfo->ShouldRenderLight(View))
1988     Объявляет — FLightRenderParameters LightParameters;
1989     Вызывает LightProxy->GetLightShaderParameters(LightParameters, LightShaderParameterFlags)
1991     Объявляет — const float LightFade = GetLightFadeFactor(View, LightProxy);
1993     Объявляет — float VolumetricScatteringIntensity = LightProxy->GetVolumetricScatteringIntensity();
1994     Если (LightNeedsSeparateInjectionIntoVolumetricFogForOpaqueShadow(View, LightSceneInfo, VisibleLightInfos[LightSceneId], *Scene))
1997       Записывает в VolumetricScatteringIntensity значение 0
2000     Объявляет — const int32 VirtualShadowMapId = ViewFamily.EngineShowFlags.DynamicShadows ? VisibleLightInfos[LightSceneId].GetVirtualShadowMapId(&View) : INDEX_NONE;
2002     Записывает в CurrentLightViewData.TranslatedWorldPosition значение FVector3f(LightParameters.WorldPosition + View.ViewMatrices.GetPreViewTranslation())
2003     Записывает в CurrentLightViewData.Color значение FVector3f(LightParameters.Color) * LightFade * LightParameters.GetLightExposureScale(Exposure)
2004     Записывает в CurrentLightViewData.VolumetricScatteringIntensity значение VolumetricScatteringIntensity
2005     Записывает в CurrentLightViewData.VirtualShadowMapId значение VirtualShadowMapId
2006     Записывает в CurrentLightViewData.LightSceneInfoExtraDataPacked значение LightSceneInfo->PackExtraData(bAllowStaticLighting, false, false, false)
2007     Записывает в CurrentLightViewData.RectLightAtlasUVOffset значение LightParameters.RectLightAtlasUVOffset
2008     Записывает в CurrentLightViewData.RectLightAtlasUVScale значение LightParameters.RectLightAtlasUVScale
2009     Записывает в CurrentLightViewData.RectLightAtlasMaxLevel значение LightParameters.RectLightAtlasMaxLevel
2010     Записывает в CurrentLightViewData.IESAtlasIndex значение LightParameters.IESAtlasIndex
2012   Иначе
2014     Записывает в CurrentLightViewData.TranslatedWorldPosition значение FVector3f::ZeroVector
2015     Записывает в CurrentLightViewData.Color значение FVector3f::ZeroVector
2016     Записывает в CurrentLightViewData.VolumetricScatteringIntensity значение 0.0f
2017     Записывает в CurrentLightViewData.VirtualShadowMapId значение INDEX_NONE
2018     Записывает в CurrentLightViewData.LightSceneInfoExtraDataPacked значение 0
2019     Записывает в CurrentLightViewData.RectLightAtlasUVOffset значение FVector2f::ZeroVector
2020     Записывает в CurrentLightViewData.RectLightAtlasUVScale значение FVector2f::ZeroVector
2021     Записывает в CurrentLightViewData.RectLightAtlasMaxLevel значение FLightRenderParameters::GetRectLightAtlasInvalidMIPLevel()
2022     Записывает в CurrentLightViewData.IESAtlasIndex значение INDEX_NONE
```

<a id="sym-1532291"></a>

## FDeferredShadingSceneRenderer::RenderForwardShadowProjections

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2045 · function

```
void FDeferredShadingSceneRenderer::RenderForwardShadowProjections(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef & OutForwardScreenSpaceShadowMask,FRDGTextureRef & OutForwardScreenSpaceShadowMaskSubPixel)
```

AST · строки 2045–2146

```
2051 Вызывает CheckShadowDepthRenderCompleted()
2053 Объявляет — const bool bIsHairEnable = HairStrands::HasViewHairStrandsData(Views);
2054 Объявляет — bool bScreenShadowMaskNeeded = false;
2056 Объявляет — FRDGTextureRef SceneDepthTexture = SceneTextures.Depth.Target;
2058 Перебор — for (const FLightSceneInfoCompact& LightSceneInfoCompact : Scene->Lights)
2060   Объявляет — const FLightSceneInfo* const LightSceneInfo = LightSceneInfoCompact.LightSceneInfo;
2061   Объявляет — const FVisibleLightInfo& VisibleLightInfo = VisibleLightInfos[LightSceneInfo->Id];
2063   Обновляет bScreenShadowMaskNeeded операцией |= с VisibleLightInfo.ShadowsToProject.Num() > 0 || VisibleLightInfo.CapsuleShadowsToProject.Num() > 0 || LightSceneInfo->Proxy->GetLightFunctionMaterial() != nullptr
2066 Если (bScreenShadowMaskNeeded)
2068   Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, RenderForwardShadingShadowProjections)
2070   Объявляет — FRDGTextureMSAA ForwardScreenSpaceShadowMask;
2071   Объявляет — FRDGTextureMSAA ForwardScreenSpaceShadowMaskSubPixel;
2074   Объявляет — FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(SceneTextures.Config.Extent, PF_B8G8R8A8, FClearValueBinding::White, TexCreate_RenderTargetable | TexCreate_ShaderResource));
2075   Записывает в Desc.NumSamples значение SceneDepthTexture->Desc.NumSamples
2076   Записывает в ForwardScreenSpaceShadowMask значение CreateTextureMSAA(GraphBuilder, Desc, TEXT("ShadowMaskTextureMS"), TEXT("ShadowMaskTextureResolve"), GFastVRamConfig.ScreenSpaceShadowMask)
2077   Если (bIsHairEnable)
2079     Записывает в Desc.NumSamples значение 1
2080     Записывает в ForwardScreenSpaceShadowMaskSubPixel значение CreateTextureMSAA(GraphBuilder, Desc, TEXT("ShadowMaskSubPixelTextureMS"), TEXT("ShadowMaskSubPixelTexture"), GFastVRamConfig.ScreenSpaceShadowMask)
2084   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, ShadowProjection, "ShadowProjectionOnOpaque")
2087   Вызывает AddClearRenderTargetPass(GraphBuilder, ForwardScreenSpaceShadowMask.Target)
2088   Если (bIsHairEnable)
2090     Вызывает AddClearRenderTargetPass(GraphBuilder, ForwardScreenSpaceShadowMaskSubPixel.Target)
2093   Объявляет — const bool bProjectingForForwardShading = true;
2095   Перебор — for (const FLightSceneInfoCompact& LightSceneInfoCompact : Scene->Lights)
2097     Объявляет — const FLightSceneInfo* const LightSceneInfo = LightSceneInfoCompact.LightSceneInfo;
2098     Объявляет — FVisibleLightInfo& VisibleLightInfo = VisibleLightInfos[LightSceneInfo->Id];
2100     Объявляет — const bool bIssueLightDrawEvent = VisibleLightInfo.ShadowsToProject.Num() > 0 || VisibleLightInfo.CapsuleShadowsToProject.Num() > 0;
2102     Объявляет — FString LightNameWithLevel;
2103     Вызывает GetLightNameForDrawEvent(LightSceneInfo->Proxy, LightNameWithLevel)
2104     Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, bIssueLightDrawEvent, "%s", *LightNameWithLevel)
2106     Если (VisibleLightInfo.ShadowsToProject.Num() > 0)
2108       Вызывает RenderShadowProjections( GraphBuilder, SceneTextures, ForwardScreenSpaceShadowMask.Target, ForwardScreenSpaceShadowMaskSubPixel.Target, LightSceneInfo, bProjectingForForwardShading)
2116       Если (bIsHairEnable)
2118         Вызывает RenderHairStrandsShadowMask(GraphBuilder, Views, LightSceneInfo, VisibleLightInfos, bProjectingForForwardShading, ForwardScreenSpaceShadowMask.Target)
2122     Вызывает RenderCapsuleDirectShadows(GraphBuilder, *LightSceneInfo, ForwardScreenSpaceShadowMask.Target, VisibleLightInfo.CapsuleShadowsToProject, bProjectingForForwardShading)
2124     Если (LightSceneInfo->GetDynamicShadowMapChannel() >= 0 && LightSceneInfo->GetDynamicShadowMapChannel() < 4)
2126       Вызывает RenderLightFunction( GraphBuilder, SceneTextures, LightSceneInfo, ForwardScreenSpaceShadowMask.Target, true, true, false)
2135   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
2136   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(ForwardScreenSpaceShadowMask.Target, ForwardScreenSpaceShadowMask.Resolve, ERenderTargetLoadAction::ELoad)
2137   Записывает в OutForwardScreenSpaceShadowMask значение ForwardScreenSpaceShadowMask.Resolve
2139   Если (bIsHairEnable)
2141     Записывает в OutForwardScreenSpaceShadowMaskSubPixel значение ForwardScreenSpaceShadowMaskSubPixel.Target
2144   Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("ResolveScreenSpaceShadowMask"), PassParameters, ERDGPassFlags::Raster, [](FRDGAsyncTask, FRHICommandList&) {})
```

<a id="sym-1532292"></a>

## FDeferredShadingSceneRenderer::RenderForwardShadowProjections::__anon1b1c5fba0402

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2144 · function

```
FDeferredShadingSceneRenderer::RenderForwardShadowProjections::__anon1b1c5fba0402(FRDGAsyncTask, FRHICommandList&)
```

Лямбда AST · строки 2144–2144

```
2144 Захват лямбды — []
2144 Пустое тело функции.
```

<a id="sym-1532293"></a>

## FDebugLightGridPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2150 · prototype

```
FDebugLightGridPS::DECLARE_GLOBAL_SHADER(FDebugLightGridPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532294"></a>

## FDebugLightGridPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2151 · prototype

```
FDebugLightGridPS::SHADER_USE_PARAMETER_STRUCT(FDebugLightGridPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532295"></a>

## FDebugLightGridPS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2156 · function

```
FParameters, FDebugLightGridPS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,ViewUniformBuffer)
```

Границы Ctags · строки 2156–2170

```
2169 Возвращает PermutationVector
```

<a id="sym-1532296"></a>

## FDebugLightGridPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2172 · function

```
bool FDebugLightGridPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 2172–2175

```
2174 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShaderPrint::IsSupported(Parameters.Platform)
```

<a id="sym-1532297"></a>

## FDebugLightGridPS::ShouldPrecachePermutation

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2177 · function

```
EShaderPermutationPrecacheRequest FDebugLightGridPS::ShouldPrecachePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 2177–2180

```
2179 Возвращает EShaderPermutationPrecacheRequest::NotPrecached
```

<a id="sym-1532298"></a>

## FDebugLightGridPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2182 · function

```
void FDebugLightGridPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 2182–2193

```
2184 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
2185 Вызывает ShaderPrint::ModifyCompilationEnvironment(Parameters, OutEnvironment)
2188 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_Debug)
2189 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
2190 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_DEBUG_LIGHT_GRID_PS"), 1)
2191 Вызывает OutEnvironment.SetDefine(TEXT("LIGHT_LINK_STRIDE"), LightLinkStride)
2192 Вызывает FForwardLightingParameters::ModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
```

<a id="sym-1532299"></a>

## AddVisualizeLightGridPass

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2197 · function

```
FScreenPassTexture AddVisualizeLightGridPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,FScreenPassTexture ScreenPassSceneColor,FScreenPassTexture SceneDepthTexture)
```

AST · строки 2197–2230

```
2199 Вызывает checkf(ShouldVisualizeLightGrid(View.Family->GetShaderPlatform()), TEXT("Must check ShouldVisualizeLightGrid(...) before calling AddVisualizeLightGridPass(...)."))
2201 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "VisualizeLightGrid")
2204 Вызывает ShaderPrint::SetEnabled(true)
2206 Вызывает ShaderPrint::RequestSpaceForLines(128)
2207 Вызывает ShaderPrint::RequestSpaceForCharacters(128)
2209 Объявляет — FDebugLightGridPS::FPermutationDomain PermutationVector;
2210 Объявляет — TShaderMapRef<FDebugLightGridPS> PixelShader(View.ShaderMap, PermutationVector);
2211 Объявляет — FDebugLightGridPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FDebugLightGridPS::FParameters>();
2212 Записывает в PassParameters->ViewUniformBuffer значение View.ViewUniformBuffer
2213 Записывает в PassParameters->ForwardLightStruct значение View.ForwardLightingResources.ForwardLightUniformBuffer
2214 Вызывает ShaderPrint::SetParameters(GraphBuilder, View.ShaderPrintData, PassParameters->ShaderPrintParameters)
2215 Записывает в PassParameters->DepthTexture значение SceneDepthTexture.IsValid() ? SceneDepthTexture.Texture : GSystemTextures.GetMaxFP16Depth(GraphBuilder)
2216 Записывает в PassParameters->ScreenToPrimaryScreenPos значение ( FScreenTransform::ChangeTextureBasisFromTo(ScreenPassSceneColor, FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(SceneDepthTexture, FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TexelPosition))
2219 Записывает в PassParameters->MiniFontTexture значение GetMiniFontTexture()
2220 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(ScreenPassSceneColor.Texture, ERenderTargetLoadAction::ELoad)
2221 Записывает в PassParameters->DebugMode значение GForwardLightGridDebug
2222 Записывает в PassParameters->MaxThreshold значение GForwardLightGridDebugMaxThreshold
2224 Объявляет — FRHIBlendState* PreMultipliedColorTransmittanceBlend = TStaticBlendState<CW_RGB, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI();
2226 Вызывает FPixelShaderUtils::AddFullscreenPass<FDebugLightGridPS>(GraphBuilder, View.ShaderMap, RDG_EVENT_NAME("DebugLightGridCS"), PixelShader, PassParameters, ScreenPassSceneColor.ViewRect, PreMultipliedColorTransmittanceBlend)
2229 Возвращает MoveTemp(ScreenPassSceneColor)
```

<a id="sym-1532300"></a>

## FLightGridFeedbackStatusCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2234 · prototype

```
FLightGridFeedbackStatusCS::DECLARE_GLOBAL_SHADER(FLightGridFeedbackStatusCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532301"></a>

## FLightGridFeedbackStatusCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2235 · prototype

```
FLightGridFeedbackStatusCS::SHADER_USE_PARAMETER_STRUCT(FLightGridFeedbackStatusCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532302"></a>

## FLightGridFeedbackStatus::~FLightGridFeedbackStatus

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2254 · function

```
FLightGridFeedbackStatus::~FLightGridFeedbackStatus()
```

AST · строки 2254–2254

```
2254 Пустое тело функции.
```

<a id="sym-1532303"></a>

## FLightGridFeedbackStatus::InitRHI

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2256 · prototype

```
void FLightGridFeedbackStatus::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532306)

<a id="sym-1532304"></a>

## FLightGridFeedbackStatus::ReleaseRHI

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2258 · prototype

```
void FLightGridFeedbackStatus::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532308)

<a id="sym-1532305"></a>

## FLightGridFeedbackStatus::GetStatusMessageId

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2260 · function

```
uint32 FLightGridFeedbackStatus::GetStatusMessageId() const
```

AST · строки 2260–2260

```
2260 Возвращает StatusFeedbackSocket.GetMessageId().GetIndex()
```

<a id="sym-1532306"></a>

## FLightGridFeedbackStatus::InitRHI

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2269 · function

```
void FLightGridFeedbackStatus::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 2269–2304

```
2271 Записывает в StatusFeedbackSocket значение GPUMessage::RegisterHandler(TEXT("LightGrid.StatusFeedback"), [this](GPUMessage::FReader Message) { const uint32 AllocatedEntries = Message.Read<uint32>(0); const uint32 MaxEntries = Message.Read<uint32>(0); const uint32 AllocatedLinks = Message.Read<uint32>(0); const uint32 MaxLinks = Message.Read<uint32>(0); if (AllocatedEntries > MaxEntries) { bool bWarn = MaxEntries > MaxEntriesHighWaterMark; if (bWarn) { UE_LOGF(LogRenderer, Warning, "Building light grid exceeded number of available entries (%u / %u). " "Increase r.Forward.MaxCulledLightsPerCell to prevent potential visual artifacts.", AllocatedEntries, MaxEntries); } MaxEntriesHighWaterMark = FMath::Max(MaxEntriesHighWaterMark, MaxEntries); } if (AllocatedLinks > MaxLinks) { static bool bWarn = true; if (bWarn) { UE_LOGF(LogRenderer, Warning, "Building light grid exceeded number of available links, glitches will be visible (%u / %u).", AllocatedLinks, MaxLinks); bWarn = false; } } })
```

<a id="sym-1532307"></a>

## FLightGridFeedbackStatus::InitRHI::__anon1b1c5fba0502

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2273 · function

```
FLightGridFeedbackStatus::InitRHI::__anon1b1c5fba0502(GPUMessage::FReader Message)
```

Лямбда AST · строки 2273–2303

```
2272 Захват лямбды — [this]
2274 Объявляет — const uint32 AllocatedEntries = Message.Read<uint32>(0);
2275 Объявляет — const uint32 MaxEntries = Message.Read<uint32>(0);
2277 Объявляет — const uint32 AllocatedLinks = Message.Read<uint32>(0);
2278 Объявляет — const uint32 MaxLinks = Message.Read<uint32>(0);
2280 Если (AllocatedEntries > MaxEntries)
2282   Объявляет — bool bWarn = MaxEntries > MaxEntriesHighWaterMark;
2284   Если (bWarn)
2286     Вызывает UE_LOGF(LogRenderer, Warning, "Building light grid exceeded number of available entries (%u / %u). " "Increase r.Forward.MaxCulledLightsPerCell to prevent potential visual artifacts.", AllocatedEntries, MaxEntries)
2290   Записывает в MaxEntriesHighWaterMark значение FMath::Max(MaxEntriesHighWaterMark, MaxEntries)
2293 Если (AllocatedLinks > MaxLinks)
2295   Объявляет — static bool bWarn = true;
2297   Если (bWarn)
2299     Вызывает UE_LOGF(LogRenderer, Warning, "Building light grid exceeded number of available links, glitches will be visible (%u / %u).", AllocatedLinks, MaxLinks)
2300     Записывает в bWarn значение false
```

<a id="sym-1532308"></a>

## FLightGridFeedbackStatus::ReleaseRHI

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2306 · function

```
void FLightGridFeedbackStatus::ReleaseRHI()
```

AST · строки 2306–2309

```
2307 Пустое тело функции.
```

<a id="sym-1532309"></a>

## LightGridFeedbackStatus

Source/Runtime/Renderer/Private/LightGridInjection.cpp, строка 2311 · function

```
void LightGridFeedbackStatus(FRDGBuilder & GraphBuilder,FViewInfo & View,FRDGBufferRef CulledLightDataAllocatorBuffer,uint32 NumCulledLightDataEntries,FRDGBufferRef CulledLightLinkAllocatorBuffer,uint32 NumCulledLightLinks,bool bUseAsyncCompute)
```

AST · строки 2311–2341

```
2320 Объявляет — FLightGridFeedbackStatusCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FLightGridFeedbackStatusCS::FParameters>();
2322 Записывает в PassParameters->CulledLightDataAllocatorBuffer значение GraphBuilder.CreateSRV(CulledLightDataAllocatorBuffer)
2323 Записывает в PassParameters->NumCulledLightDataEntries значение NumCulledLightDataEntries
2325 Записывает в PassParameters->CulledLightLinkAllocatorBuffer значение GraphBuilder.CreateSRV(CulledLightLinkAllocatorBuffer)
2326 Записывает в PassParameters->NumAvailableLinks значение NumCulledLightLinks
2328 Записывает в PassParameters->GPUMessageParams значение GPUMessage::GetShaderParameters(GraphBuilder)
2329 Записывает в PassParameters->StatusMessageId значение GLightGridFeedbackStatus.GetStatusMessageId()
2331 Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FLightGridFeedbackStatusCS>();
2333 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("LightGridFeedbackStatus"), bUseAsyncCompute ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute, ComputeShader, PassParameters, FIntVector(1, 1, 1) )
```

<a id="sym-1532310"></a>

## IMPLEMENT_DENSITY_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 31 · prototype

```
IMPLEMENT_DENSITY_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_NO_LIGHTMAP>,FNoLightMapPolicy)
```

[Одноимённые определения макроса](macros.md#macro-638)

<a id="sym-1532311"></a>

## IMPLEMENT_DENSITY_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 32 · prototype

```
IMPLEMENT_DENSITY_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_DUMMY>,FDummyLightMapPolicy)
```

[Одноимённые определения макроса](macros.md#macro-638)

<a id="sym-1532312"></a>

## IMPLEMENT_DENSITY_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 33 · prototype

```
IMPLEMENT_DENSITY_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_LQ_LIGHTMAP>,TLightMapPolicyLQ)
```

[Одноимённые определения макроса](macros.md#macro-638)

<a id="sym-1532313"></a>

## IMPLEMENT_DENSITY_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 34 · prototype

```
IMPLEMENT_DENSITY_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_HQ_LIGHTMAP>,TLightMapPolicyHQ)
```

[Одноимённые определения макроса](macros.md#macro-638)

<a id="sym-1532314"></a>

## SHADER_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 39 · prototype

```
FLightmapDensityPassUniformParameters, SHADER_PARAMETER_STRUCT(FSceneTextureUniformParameters,SceneTextures)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-1532315"></a>

## SetupLightmapDensityPassUniformBuffer

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 49 · function

```
void SetupLightmapDensityPassUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,ERHIFeatureLevel::Type FeatureLevel,FLightmapDensityPassUniformParameters & LightmapDensityPassParameters)
```

AST · строки 49–65

```
51 Вызывает SetupSceneTextureUniformParameters(GraphBuilder, SceneTextures, FeatureLevel, ESceneTextureSetupMode::None, LightmapDensityPassParameters.SceneTextures)
53 Записывает в LightmapDensityPassParameters.GridTexture значение GEngine->LightMapDensityTexture->GetResource()->TextureRHI
54 Записывает в LightmapDensityPassParameters.GridTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
56 Записывает в LightmapDensityPassParameters.LightMapDensity значение FVector4f( 1.0f, GEngine->MinLightMapDensity * GEngine->MinLightMapDensity, GEngine->IdealLightMapDensity * GEngine->IdealLightMapDensity, GEngine->MaxLightMapDensity * GEngine->MaxLightMapDensity)
62 Записывает в LightmapDensityPassParameters.DensitySelectedColor значение GEngine->LightMapDensitySelectedColor
64 Записывает в LightmapDensityPassParameters.VertexMappedColor значение GEngine->LightMapDensityVertexMappedColor
```

<a id="sym-1532316"></a>

## CreateLightmapDensityPassUniformBuffer

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 67 · function

```
TRDGUniformBufferRef<FLightmapDensityPassUniformParameters> CreateLightmapDensityPassUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 67–72

```
69 Объявляет — auto* UniformBufferParameters = GraphBuilder.AllocParameters<FLightmapDensityPassUniformParameters>();
70 Вызывает SetupLightmapDensityPassUniformBuffer(GraphBuilder, SceneTextures, FeatureLevel, *UniformBufferParameters)
71 Возвращает GraphBuilder.CreateUniformBuffer(UniformBufferParameters)
```

<a id="sym-1532317"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 75 · function

```
FLightMapDensitiesPassParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FViewShaderParameters,View)
```

Границы Ctags · строки 75–118

```
86 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "LightMapDensity")
89 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
91   Объявляет — FViewInfo& View = const_cast<FViewInfo&>(Views[ViewIndex]);
93   Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::LightmapDensity])
95     Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
96     Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
97     Вызывает View.BeginRenderView()
99     Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FLightMapDensitiesPassParameters>();
100     Записывает в PassParameters->View значение View.GetShaderParameters()
101     Записывает в PassParameters->Pass значение CreateLightmapDensityPassUniformBuffer(GraphBuilder, View.GetSceneTexturesChecked(), View.GetFeatureLevel())
102     Записывает в PassParameters->RenderTargets значение RenderTargets
103     Объявляет — FScene* Scene = View.Family->Scene->GetRenderScene();
104     Вызывает check(Scene != nullptr)
105     Вызывает Pass->BuildRenderingCommands(GraphBuilder, Scene->GPUScene, PassParameters->InstanceCullingDrawParams)
107     Вызывает GraphBuilder.AddPass( {}, PassParameters, ERDGPassFlags::Raster, [&View, Pass, PassParameters](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1); Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams); })
```

<a id="sym-1532318"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anonc0ebf4ad0102

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 112 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anonc0ebf4ad0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 112–115

```
111 Захват лямбды — [&View, Pass, PassParameters]
113 Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1)
114 Вызывает Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1532319"></a>

## FLightmapDensityMeshProcessor::Process

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 121 · function

```
bool FLightmapDensityMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,const LightMapPolicyType & RESTRICT LightMapPolicy,const typename LightMapPolicyType::ElementDataType & RESTRICT LightMapElementData,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 121–250

```
133 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
134 Объявляет — FVertexFactoryType* VertexFactoryType = VertexFactory->GetType();
136 Объявляет — FMaterialShaderTypes ShaderTypes;
137 Вызывает ShaderTypes.AddShaderType<TLightMapDensityVS<LightMapPolicyType>>()
138 Вызывает ShaderTypes.AddShaderType<TLightMapDensityPS<LightMapPolicyType>>()
140 Объявляет — FMaterialShaders Shaders;
141 Если (!MaterialResource.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
143   Возвращает false
146 Объявляет — TMeshProcessorShaders< TLightMapDensityVS<LightMapPolicyType>, TLightMapDensityPS<LightMapPolicyType>> LightmapDensityPassShaders;
149 Вызывает Shaders.TryGetVertexShader(LightmapDensityPassShaders.VertexShader)
150 Вызывает Shaders.TryGetPixelShader(LightmapDensityPassShaders.PixelShader)
152 Объявляет — TLightMapDensityElementData<LightMapPolicyType> ShaderElementData(LightMapElementData);
153 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, true)
157 Записывает в ShaderElementData.BuiltLightingAndSelectedFlags значение FVector3f(0.0f, 0.0f, 0.0f)
159 Записывает в ShaderElementData.LightMapResolutionScale значение FVector2f::UnitVector
161 Объявляет — bool bHighQualityLightMaps = AllowHighQualityLightmaps(FeatureLevel);
163 Записывает в ShaderElementData.bTextureMapped значение false
165 Если (MeshBatch.LCI && MeshBatch.LCI->GetLightMapInteraction(FeatureLevel).GetType() == LMIT_Texture && (MeshBatch.LCI->GetLightMapInteraction(FeatureLevel).GetTexture(bHighQualityLightMaps) || MeshBatch.LCI->GetLightMapInteraction(FeatureLevel).GetVirtualTexture()))
169   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VirtualTexturedLightmaps"));
170   Если (CVar->GetValueOnRenderThread() == 1)
172     Объявляет — IAllocatedVirtualTexture* AllocatedVT = MeshBatch.LCI->GetResourceCluster()->AllocatedVT;
173     Если (AllocatedVT)
175       Записывает в ShaderElementData.LightMapResolutionScale.X значение AllocatedVT->GetWidthInPixels()
176       Записывает в ShaderElementData.LightMapResolutionScale.Y значение AllocatedVT->GetHeightInPixels() * 2.0f
179   Иначе
181     Записывает в ShaderElementData.LightMapResolutionScale.X значение MeshBatch.LCI->GetLightMapInteraction(FeatureLevel).GetTexture(bHighQualityLightMaps)->GetSizeX()
182     Записывает в ShaderElementData.LightMapResolutionScale.Y значение MeshBatch.LCI->GetLightMapInteraction(FeatureLevel).GetTexture(bHighQualityLightMaps)->GetSizeY()
185   Записывает в ShaderElementData.bTextureMapped значение true
187   Записывает в ShaderElementData.BuiltLightingAndSelectedFlags.X значение 1.0f
188   Записывает в ShaderElementData.BuiltLightingAndSelectedFlags.Y значение 0.0f
190 Иначе
190   Если (PrimitiveSceneProxy)
192     Объявляет — int32 LightMapResolution = PrimitiveSceneProxy->GetLightMapResolution();
193     Ветка препроцессора — #if WITH_EDITOR
194       Если (GLightmassDebugOptions.bPadMappings)
196         Обновляет LightMapResolution операцией -= с 2
199     Если (PrimitiveSceneProxy->IsStatic() && LightMapResolution > 0)
201       Записывает в ShaderElementData.bTextureMapped значение true
202       Записывает в ShaderElementData.LightMapResolutionScale значение FVector2f(LightMapResolution, LightMapResolution)
203       Если (bHighQualityLightMaps)
205         Обновляет ShaderElementData.LightMapResolutionScale.Y операцией *= с 2.f
207       Записывает в ShaderElementData.BuiltLightingAndSelectedFlags.X значение 1.0f
208       Записывает в ShaderElementData.BuiltLightingAndSelectedFlags.Y значение 0.0f
210     Иначе
212       Записывает в ShaderElementData.LightMapResolutionScale значение FVector2f::ZeroVector
213       Записывает в ShaderElementData.BuiltLightingAndSelectedFlags.X значение 0.0f
214       Записывает в ShaderElementData.BuiltLightingAndSelectedFlags.Y значение 1.0f
218 Если (PrimitiveSceneProxy && PrimitiveSceneProxy->IsSelected())
220   Записывает в ShaderElementData.BuiltLightingAndSelectedFlags.Z значение 1.0f
222 Иначе
224   Записывает в ShaderElementData.BuiltLightingAndSelectedFlags.Z значение 0.0f
228 Обновляет ShaderElementData.LightMapResolutionScale операцией *= с 0.5f
231 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
233 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(LightmapDensityPassShaders.VertexShader, LightmapDensityPassShaders.PixelShader);
235 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, PassDrawRenderState, LightmapDensityPassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
249 Возвращает true
```

<a id="sym-1532320"></a>

## FLightmapDensityMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 252 · function

```
bool FLightmapDensityMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & InMaterialRenderProxy,const FMaterial & InMaterial)
```

AST · строки 252–369

```
261 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = &InMaterialRenderProxy;
262 Объявляет — const FMaterial* Material = &InMaterial;
263 Объявляет — const bool bMaterialMasked = Material->IsMasked();
264 Объявляет — const bool bTranslucentBlendMode = IsTranslucentBlendMode(*Material);
265 Объявляет — const bool bIsLitMaterial = Material->GetShadingModels().IsLit();
266 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
267 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(*Material, OverrideSettings);
268 Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(*Material, OverrideSettings);
269 Объявляет — const FLightMapInteraction LightMapInteraction = (MeshBatch.LCI && bIsLitMaterial) ? MeshBatch.LCI->GetLightMapInteraction(FeatureLevel) : FLightMapInteraction();
272 Объявляет — bool bAllowHighQualityLightMaps = AllowHighQualityLightmaps(FeatureLevel) && LightMapInteraction.AllowsHighQualityLightmaps();
274 Объявляет — static const auto SupportLowQualityLightmapsVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportLowQualityLightmaps"));
275 Объявляет — const bool bAllowLowQualityLightMaps = (!SupportLowQualityLightmapsVar) || (SupportLowQualityLightmapsVar->GetValueOnAnyThread() != 0);
277 Если ((!bTranslucentBlendMode || ViewIfDynamicMeshCommand->Family->EngineShowFlags.Wireframe) && ShouldIncludeMaterialInDefaultOpaquePass(*Material))
280   Если (!bMaterialMasked && !Material->MaterialModifiesMeshPosition_RenderThread())
283     Записывает в MaterialRenderProxy значение GEngine->LevelColorationLitMaterial->GetRenderProxy()
285     Записывает в Material значение MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel)
286     Если (!Material)
288       Возвращает false
292   Если (!MaterialRenderProxy)
294     Записывает в MaterialRenderProxy значение MeshBatch.MaterialRenderProxy
297   Вызывает check(Material && MaterialRenderProxy)
299   Если (bIsLitMaterial && PrimitiveSceneProxy && (LightMapInteraction.GetType() == LMIT_Texture || (PrimitiveSceneProxy->IsStatic() && PrimitiveSceneProxy->GetLightMapResolution() > 0)))
302     Объявляет — bool bUseDummyLightMapPolicy = MeshBatch.LCI == nullptr || MeshBatch.LCI->GetLightMapInteraction(FeatureLevel).GetType() != LMIT_Texture;
305     Обновляет bUseDummyLightMapPolicy операцией |= с (!bAllowHighQualityLightMaps && !bAllowLowQualityLightMaps)
306     Если (!bUseDummyLightMapPolicy)
308       Если (bAllowHighQualityLightMaps)
310         Возвращает Process<TUniformLightMapPolicy<LMP_HQ_LIGHTMAP>>( MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material, TUniformLightMapPolicy<LMP_HQ_LIGHTMAP>(), MeshBatch.LCI, MeshFillMode, MeshCullMode)
322       Иначе
324         Возвращает Process<TUniformLightMapPolicy<LMP_LQ_LIGHTMAP>>( MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material, TUniformLightMapPolicy<LMP_LQ_LIGHTMAP>(), MeshBatch.LCI, MeshFillMode, MeshCullMode)
337     Иначе
339       Возвращает Process<TUniformLightMapPolicy<LMP_DUMMY>>( MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material, TUniformLightMapPolicy<LMP_DUMMY>(), MeshBatch.LCI, MeshFillMode, MeshCullMode)
352   Иначе
354     Возвращает Process<TUniformLightMapPolicy<LMP_NO_LIGHTMAP>>( MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material, TUniformLightMapPolicy<LMP_NO_LIGHTMAP>(), MeshBatch.LCI, MeshFillMode, MeshCullMode)
368 Возвращает true
```

<a id="sym-1532321"></a>

## FLightmapDensityMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 371 · function

```
void FLightmapDensityMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 371–390

```
373 Если (FeatureLevel >= ERHIFeatureLevel::SM5 && ViewIfDynamicMeshCommand->Family->EngineShowFlags.LightMapDensity && AllowDebugViewmodes() && MeshBatch.bUseForMaterial)
375   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
376   Цикл с условием — while (MaterialRenderProxy)
378     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
379     Если (Material)
381       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material))
383         Выходит из ближайшего цикла или switch — break;
387     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1532322"></a>

## FLightmapDensityMeshProcessor::FLightmapDensityMeshProcessor

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 392 · function

```
FLightmapDensityMeshProcessor::FLightmapDensityMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 392–398

```
393 Инициализирует — : FMeshPassProcessor(EMeshPass::LightmapDensity, Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext)
396 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
397 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
```

<a id="sym-1532323"></a>

## CreateLightmapDensityPassProcessor

Source/Runtime/Renderer/Private/LightMapDensityRendering.cpp, строка 400 · function

```
FMeshPassProcessor * CreateLightmapDensityPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 400–403

```
402 Возвращает new FLightmapDensityMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext)
```

<a id="sym-1532324"></a>

## TLightMapDensityElementData::TLightMapDensityElementData

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 28 · function

```
TLightMapDensityElementData::TLightMapDensityElementData(const typename LightMapPolicyType::ElementDataType & InLightMapPolicyElementData)
```

AST · строки 28–30

```
28 Инициализирует — : LightMapPolicyElementData(InLightMapPolicyElementData)
30 Пустое тело функции.
```

<a id="sym-1532325"></a>

## TLightMapDensityVS::DECLARE_SHADER_TYPE_EXPLICIT_BASES

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 45 · prototype

```
TLightMapDensityVS::DECLARE_SHADER_TYPE_EXPLICIT_BASES(TLightMapDensityVS,MeshMaterial,FMeshMaterialShader,typename LightMapPolicyType::VertexParametersType)
```

[Одноимённые определения макроса](macros.md#macro-364)

<a id="sym-1532326"></a>

## TLightMapDensityVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 49 · function

```
bool TLightMapDensityVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 49–56

```
51 Возвращает AllowDebugViewmodes(Parameters.Platform) && IsStaticLightingAllowed() && (Parameters.MaterialParameters.bIsSpecialEngineMaterial || Parameters.MaterialParameters.bIsMasked || Parameters.MaterialParameters.bMaterialMayModifyMeshPosition) && LightMapPolicyType::ShouldCompilePermutation(Parameters) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532327"></a>

## TLightMapDensityVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 58 · function

```
void TLightMapDensityVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 58–62

```
60 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
61 Вызывает LightMapPolicyType::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532328"></a>

## TLightMapDensityVS::TLightMapDensityVS

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 65 · function

```
TLightMapDensityVS::TLightMapDensityVS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 65–69

```
65 Инициализирует — : FMeshMaterialShader(Initializer)
68 Вызывает LightMapPolicyType::VertexParametersType::Bind(Initializer.ParameterMap)
```

<a id="sym-1532329"></a>

## TLightMapDensityVS::TLightMapDensityVS

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 70 · function

```
TLightMapDensityVS::TLightMapDensityVS()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1532330"></a>

## TLightMapDensityVS::GetShaderBindings

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 72 · function

```
void TLightMapDensityVS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TLightMapDensityElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 72–88

```
81 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
83 Вызывает LightMapPolicyType::GetVertexShaderBindings( PrimitiveSceneProxy, ShaderElementData.LightMapPolicyElementData, this, ShaderBindings)
```

<a id="sym-1532331"></a>

## TLightMapDensityPS::DECLARE_SHADER_TYPE_EXPLICIT_BASES

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 98 · prototype

```
TLightMapDensityPS::DECLARE_SHADER_TYPE_EXPLICIT_BASES(TLightMapDensityPS,MeshMaterial,FMeshMaterialShader,typename LightMapPolicyType::PixelParametersType)
```

[Одноимённые определения макроса](macros.md#macro-364)

<a id="sym-1532332"></a>

## TLightMapDensityPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 101 · function

```
bool TLightMapDensityPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 101–108

```
103 Возвращает AllowDebugViewmodes(Parameters.Platform) && IsStaticLightingAllowed() && (Parameters.MaterialParameters.bIsSpecialEngineMaterial || Parameters.MaterialParameters.bIsMasked || Parameters.MaterialParameters.bMaterialMayModifyMeshPosition) && LightMapPolicyType::ShouldCompilePermutation(Parameters) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532333"></a>

## TLightMapDensityPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 110 · function

```
void TLightMapDensityPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 110–114

```
112 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
113 Вызывает LightMapPolicyType::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532334"></a>

## TLightMapDensityPS::TLightMapDensityPS

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 117 · function

```
TLightMapDensityPS::TLightMapDensityPS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 117–124

```
117 Инициализирует — : FMeshMaterialShader(Initializer)
120 Вызывает LightMapPolicyType::PixelParametersType::Bind(Initializer.ParameterMap)
121 Вызывает BuiltLightingAndSelectedFlags.Bind(Initializer.ParameterMap,TEXT("BuiltLightingAndSelectedFlags"))
122 Вызывает LightMapResolutionScale.Bind(Initializer.ParameterMap,TEXT("LightMapResolutionScale"))
123 Вызывает LightMapDensityDisplayOptions.Bind(Initializer.ParameterMap,TEXT("LightMapDensityDisplayOptions"))
```

<a id="sym-1532335"></a>

## TLightMapDensityPS::TLightMapDensityPS

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 125 · function

```
TLightMapDensityPS::TLightMapDensityPS()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1532336"></a>

## TLightMapDensityPS::GetShaderBindings

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 127 · function

```
void TLightMapDensityPS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TLightMapDensityElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 127–154

```
136 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
138 Вызывает LightMapPolicyType::GetPixelShaderBindings( PrimitiveSceneProxy, ShaderElementData.LightMapPolicyElementData, this, ShaderBindings)
144 Вызывает ShaderBindings.Add(BuiltLightingAndSelectedFlags, ShaderElementData.BuiltLightingAndSelectedFlags)
145 Вызывает ShaderBindings.Add(LightMapResolutionScale, ShaderElementData.LightMapResolutionScale)
147 Объявляет — FVector4f OptionsParameter( GEngine->bRenderLightMapDensityGrayscale ? GEngine->RenderLightMapDensityGrayscaleScale : 0.0f, GEngine->bRenderLightMapDensityGrayscale ? 0.0f : GEngine->RenderLightMapDensityColorScale, (ShaderElementData.bTextureMapped == true) ? 1.0f : 0.0f, (ShaderElementData.bTextureMapped == false) ? 1.0f : 0.0f );
153 Вызывает ShaderBindings.Add(LightMapDensityDisplayOptions, OptionsParameter)
```

<a id="sym-1532337"></a>

## TLightMapDensityPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 157 · prototype

```
TLightMapDensityPS::LAYOUT_FIELD(FShaderParameter,BuiltLightingAndSelectedFlags)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532338"></a>

## TLightMapDensityPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 158 · prototype

```
TLightMapDensityPS::LAYOUT_FIELD(FShaderParameter,LightMapResolutionScale)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532339"></a>

## TLightMapDensityPS::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 159 · prototype

```
TLightMapDensityPS::LAYOUT_FIELD(FShaderParameter,LightMapDensityDisplayOptions)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532340"></a>

## FLightmapDensityMeshProcessor::FLightmapDensityMeshProcessor

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 167 · prototype

```
FLightmapDensityMeshProcessor::FLightmapDensityMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532322)

<a id="sym-1532341"></a>

## FLightmapDensityMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 169 · prototype

```
void FLightmapDensityMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532321)

<a id="sym-1532342"></a>

## FLightmapDensityMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 174 · prototype

```
bool FLightmapDensityMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532320)

<a id="sym-1532343"></a>

## FLightmapDensityMeshProcessor::Process

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 183 · prototype

```
bool FLightmapDensityMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,const LightMapPolicyType & RESTRICT LightMapPolicy,const typename LightMapPolicyType::ElementDataType & RESTRICT LightMapElementData,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532319)

<a id="sym-1532344"></a>

## RenderLightMapDensities

Source/Runtime/Renderer/Private/LightMapDensityRendering.h, строка 198 · prototype

```
void RenderLightMapDensities(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,const FRenderTargetBindingSlots & RenderTargets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1532345"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 17 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FUniformLightMapPolicyShaderParametersType)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1532346"></a>

## MobileUseCSMShaderBranch

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 21 · function

```
bool MobileUseCSMShaderBranch()
```

AST · строки 21–25

```
23 Объявляет — static const auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.UseCSMShaderBranch"));
24 Возвращает (CVar && CVar->GetValueOnAnyThread() != 0)
```

<a id="sym-1532347"></a>

## LightMapPolicyImpl::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 42 · function

```
void LightMapPolicyImpl::ModifyCompilationEnvironment(ELightmapQuality LightmapQuality,const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 42–49

```
44 Вызывает OutEnvironment.SetDefine(GLightmapDefineName[LightmapQuality], TEXT("1"))
45 Вызывает OutEnvironment.SetDefine(TEXT("NUM_LIGHTMAP_COEFFICIENTS"), GNumLightmapCoefficients[LightmapQuality])
47 Объявляет — const bool VirtualTextureLightmaps = UseVirtualTextureLightmap(Parameters.Platform);
48 Вызывает OutEnvironment.SetDefine(TEXT("LIGHTMAP_VT_ENABLED"), VirtualTextureLightmaps)
```

<a id="sym-1532348"></a>

## LightMapPolicyImpl::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 51 · function

```
bool LightMapPolicyImpl::ShouldCompilePermutation(ELightmapQuality LightmapQuality,const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 51–68

```
53 Объявляет — static const auto CVarProjectCanHaveLowQualityLightmaps = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportLowQualityLightmaps"));
54 Объявляет — static const auto CVarSupportAllShadersPermutations = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportAllShaderPermutations"));
55 Объявляет — const bool bForceAllPermutations = CVarSupportAllShadersPermutations && CVarSupportAllShadersPermutations->GetValueOnAnyThread() != 0;
58 Объявляет — const bool bProjectCanHaveLowQualityLightmaps = bForceAllPermutations || (!CVarProjectCanHaveLowQualityLightmaps) || (CVarProjectCanHaveLowQualityLightmaps->GetValueOnAnyThread() != 0);
60 Объявляет — const bool bShouldCacheQuality = (LightmapQuality != ELightmapQuality::LQ_LIGHTMAP) || bProjectCanHaveLowQualityLightmaps;
63 Возвращает (Parameters.MaterialParameters.ShadingModels.IsLit()) && bShouldCacheQuality && Parameters.VertexFactoryType->SupportsStaticLighting() && IsStaticLightingAllowed() && (Parameters.MaterialParameters.bIsUsedWithStaticLighting || Parameters.MaterialParameters.bIsSpecialEngineMaterial)
```

<a id="sym-1532349"></a>

## DistanceFieldShadowsAndLightMapPolicyImpl::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 70 · function

```
void DistanceFieldShadowsAndLightMapPolicyImpl::ModifyCompilationEnvironment(ELightmapQuality LightmapQuality,const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 70–75

```
72 Вызывает OutEnvironment.SetDefine(TEXT("STATICLIGHTING_TEXTUREMASK"), 1)
73 Вызывает OutEnvironment.SetDefine(TEXT("STATICLIGHTING_SIGNEDDISTANCEFIELD"), 1)
74 Вызывает LightMapPolicyImpl::ModifyCompilationEnvironment(LightmapQuality, Parameters, OutEnvironment)
```

<a id="sym-1532350"></a>

## FDummyLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 77 · function

```
bool FDummyLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 77–80

```
79 Возвращает Parameters.MaterialParameters.ShadingModels.IsLit() && Parameters.VertexFactoryType->SupportsStaticLighting()
```

<a id="sym-1532351"></a>

## FSelfShadowedTranslucencyPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 82 · function

```
bool FSelfShadowedTranslucencyPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 82–87

```
84 Возвращает Parameters.MaterialParameters.ShadingModels.IsLit() && IsTranslucentBlendMode(Parameters.MaterialParameters) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532352"></a>

## FSelfShadowedTranslucencyPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 89 · function

```
void FSelfShadowedTranslucencyPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 89–92

```
91 Вызывает OutEnvironment.SetDefine(TEXT("TRANSLUCENT_SELF_SHADOWING"), TEXT("1"))
```

<a id="sym-1532353"></a>

## FSelfShadowedTranslucencyPolicy::FSelfShadowedTranslucencyPolicy

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 94 · function

```
FSelfShadowedTranslucencyPolicy::FSelfShadowedTranslucencyPolicy()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-1532354"></a>

## FSelfShadowedTranslucencyPolicy::GetVertexShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 98 · function

```
void FSelfShadowedTranslucencyPolicy::GetVertexShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const VertexParametersType * VertexShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 98–104

```
103 Пустое тело функции.
```

<a id="sym-1532355"></a>

## FSelfShadowedTranslucencyPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 106 · function

```
void FSelfShadowedTranslucencyPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

Передаёт управление ShaderBindings.Add с аргументами PixelShaderParameters->TranslucentSelfShadowBufferParameter, ShaderElementData. Сам вызов записан как отдельная инструкция.

AST · строки 106–113

```
112 Вызывает ShaderBindings.Add(PixelShaderParameters->TranslucentSelfShadowBufferParameter, ShaderElementData)
```

<a id="sym-1532356"></a>

## FSelfShadowedTranslucencyPolicy::GetComputeShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 115 · function

```
void FSelfShadowedTranslucencyPolicy::GetComputeShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const ComputeParametersType * ComputeShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

Передаёт управление ShaderBindings.Add с аргументами ComputeShaderParameters->TranslucentSelfShadowBufferParameter, ShaderElementData. Сам вызов записан как отдельная инструкция.

AST · строки 115–122

```
121 Вызывает ShaderBindings.Add(ComputeShaderParameters->TranslucentSelfShadowBufferParameter, ShaderElementData)
```

<a id="sym-1532357"></a>

## FPrecomputedVolumetricLightmapLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 124 · function

```
bool FPrecomputedVolumetricLightmapLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 124–127

```
126 Возвращает Parameters.MaterialParameters.ShadingModels.IsLit() && IsStaticLightingAllowed()
```

<a id="sym-1532358"></a>

## FPrecomputedVolumetricLightmapLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 129 · function

```
void FPrecomputedVolumetricLightmapLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 129–132

```
131 Вызывает OutEnvironment.SetDefine(TEXT("PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING"), TEXT("1"))
```

<a id="sym-1532359"></a>

## FCachedVolumeIndirectLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 134 · function

```
bool FCachedVolumeIndirectLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 134–140

```
136 Возвращает Parameters.MaterialParameters.ShadingModels.IsLit() && !IsTranslucentBlendMode(Parameters.MaterialParameters) && IsStaticLightingAllowed() && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532360"></a>

## FCachedVolumeIndirectLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 142 · function

```
void FCachedVolumeIndirectLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 142–145

```
144 Вызывает OutEnvironment.SetDefine(TEXT("CACHED_VOLUME_INDIRECT_LIGHTING"), TEXT("1"))
```

<a id="sym-1532361"></a>

## FCachedPointIndirectLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 147 · function

```
bool FCachedPointIndirectLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 147–150

```
149 Возвращает Parameters.MaterialParameters.ShadingModels.IsLit() && IsStaticLightingAllowed()
```

<a id="sym-1532362"></a>

## FCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 152 · function

```
void FCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 152–155

```
154 Вызывает OutEnvironment.SetDefine(TEXT("CACHED_POINT_INDIRECT_LIGHTING"),TEXT("1"))
```

<a id="sym-1532363"></a>

## FMobileDirectionalLightAndCSMPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 157 · function

```
void FMobileDirectionalLightAndCSMPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 157–160

```
159 Вызывает OutEnvironment.SetDefine(TEXT("DIRECTIONAL_LIGHT_CSM"), TEXT("1"))
```

<a id="sym-1532364"></a>

## FMobileDirectionalLightAndCSMPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 162 · function

```
bool FMobileDirectionalLightAndCSMPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 162–179

```
164 Если (IsMobileDeferredShadingEnabled(Parameters.Platform) && !(Parameters.MaterialParameters.ShadingModels.HasShadingModel(MSM_SingleLayerWater) || Parameters.MaterialParameters.bIsTranslucentSurfaceLighting))
167   Возвращает false
170 Если (!IsStaticLightingAllowed() && MobileUseCSMShaderBranch())
173   Возвращает false
176 Возвращает Parameters.MaterialParameters.ShadingModels.IsLit() && (!IsTranslucentBlendMode(Parameters.MaterialParameters) || !!Parameters.MaterialParameters.bIsTranslucentSurfaceLighting) && // receive CSM when opaque or translucent surface lighting (!IsStaticLightingAllowed() || FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers())
```

<a id="sym-1532365"></a>

## FMobileDistanceFieldShadowsAndLQLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 181 · function

```
bool FMobileDistanceFieldShadowsAndLQLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 181–189

```
183 Объявляет — static auto* CVarMobileAllowDistanceFieldShadows = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.AllowDistanceFieldShadows"));
184 Объявляет — const bool bMobileAllowDistanceFieldShadows = CVarMobileAllowDistanceFieldShadows->GetValueOnAnyThread() == 1;
186 Возвращает bMobileAllowDistanceFieldShadows && (!IsTranslucentBlendMode(Parameters.MaterialParameters) || !!Parameters.MaterialParameters.bIsTranslucentSurfaceLighting) && // receive CSM when opaque or translucent surface lighting Super::ShouldCompilePermutation(Parameters)
```

<a id="sym-1532366"></a>

## FMobileDistanceFieldShadowsAndLQLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 191 · function

```
void FMobileDistanceFieldShadowsAndLQLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление Super::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532367"></a>

## FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 196 · function

```
bool FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 196–204

```
198 Если (IsMobileDeferredShadingEnabled(Parameters.Platform))
200   Возвращает false
203 Возвращает FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers() && Super::ShouldCompilePermutation(Parameters)
```

<a id="sym-1532368"></a>

## FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 206 · function

```
void FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 206–211

```
208 Вызывает OutEnvironment.SetDefine(TEXT("DIRECTIONAL_LIGHT_CSM"), TEXT("1"))
210 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532369"></a>

## FMobileDirectionalLightCSMAndLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 213 · function

```
bool FMobileDirectionalLightCSMAndLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 213–223

```
215 Если (IsMobileDeferredShadingEnabled(Parameters.Platform) && !Parameters.MaterialParameters.bIsTranslucentSurfaceLighting)
218   Возвращает false
221 Возвращает (!IsTranslucentBlendMode(Parameters.MaterialParameters) || !!Parameters.MaterialParameters.bIsTranslucentSurfaceLighting) && // receive CSM when opaque or translucent surface lighting Super::ShouldCompilePermutation(Parameters)
```

<a id="sym-1532370"></a>

## FMobileDirectionalLightCSMAndLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 225 · function

```
void FMobileDirectionalLightCSMAndLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 225–230

```
227 Вызывает OutEnvironment.SetDefine(TEXT("DIRECTIONAL_LIGHT_CSM"), TEXT("1"))
229 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532371"></a>

## FMobileDirectionalLightAndSHIndirectPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 232 · function

```
bool FMobileDirectionalLightAndSHIndirectPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 232–235

```
234 Возвращает IsStaticLightingAllowed() && Parameters.MaterialParameters.ShadingModels.IsLit() && FCachedPointIndirectLightingPolicy::ShouldCompilePermutation(Parameters)
```

<a id="sym-1532372"></a>

## FMobileDirectionalLightAndSHIndirectPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 237 · function

```
void FMobileDirectionalLightAndSHIndirectPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает FCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532373"></a>

## FMobileDirectionalLightCSMAndSHIndirectPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 242 · function

```
bool FMobileDirectionalLightCSMAndSHIndirectPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 242–253

```
244 Если (IsMobileDeferredShadingEnabled(Parameters.Platform) && !Parameters.MaterialParameters.ShadingModels.HasShadingModel(MSM_SingleLayerWater))
247   Возвращает false
250 Возвращает FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers() && (!IsTranslucentBlendMode(Parameters.MaterialParameters) || !!Parameters.MaterialParameters.bIsTranslucentSurfaceLighting) && // receive CSM when opaque or translucent surface lighting Super::ShouldCompilePermutation(Parameters)
```

<a id="sym-1532374"></a>

## FMobileDirectionalLightCSMAndSHIndirectPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 255 · function

```
void FMobileDirectionalLightCSMAndSHIndirectPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 255–260

```
257 Вызывает OutEnvironment.SetDefine(TEXT("DIRECTIONAL_LIGHT_CSM"), TEXT("1"))
259 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532375"></a>

## FMobileSingleLayerWaterPolicy::FMobileSingleLayerWaterPolicy

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 262 · function

```
FMobileSingleLayerWaterPolicy::FMobileSingleLayerWaterPolicy()
```

AST · строки 262–264

```
263 Пустое тело функции.
```

<a id="sym-1532376"></a>

## FMobileSingleLayerWaterPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 266 · function

```
bool FMobileSingleLayerWaterPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 266–273

```
268 Возвращает IsMobilePlatform(Parameters.Platform) && !IsOpenGLPlatform(Parameters.Platform) // not enough samplers && IsMobileDeferredShadingEnabled(Parameters.Platform) && !FReadOnlyCVARCache::MobileAllowFramebufferFetch(Parameters.Platform) && Parameters.MaterialParameters.ShadingModels.HasShadingModel(MSM_SingleLayerWater)
```

<a id="sym-1532377"></a>

## FMobileSingleLayerWaterPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 275 · function

```
void FMobileSingleLayerWaterPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 275–280

```
277 Вызывает OutEnvironment.SetDefine(TEXT("DIRECTIONAL_LIGHT_CSM"), TEXT("1"))
278 Вызывает OutEnvironment.SetDefine(TEXT("MOBILE_SINGLELAYERWATER_FALLBACK"), 0u)
279 Вызывает OutEnvironment.SetDefine(TEXT("MOBILE_SSR_ENABLED"), 1u)
```

<a id="sym-1532378"></a>

## FMobileSingleLayerWaterPolicy::GetVertexShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 282 · function

```
void FMobileSingleLayerWaterPolicy::GetVertexShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const VertexParametersType * VertexShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 282–288

```
287 Пустое тело функции.
```

<a id="sym-1532379"></a>

## FMobileSingleLayerWaterPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 290 · function

```
void FMobileSingleLayerWaterPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 290–296

```
295 Пустое тело функции.
```

<a id="sym-1532380"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 298 · function

```
bool FSelfShadowedCachedPointIndirectLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 298–304

```
300 Возвращает Parameters.MaterialParameters.ShadingModels.IsLit() && IsTranslucentBlendMode(Parameters.MaterialParameters) && IsStaticLightingAllowed() && FSelfShadowedTranslucencyPolicy::ShouldCompilePermutation(Parameters)
```

<a id="sym-1532381"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 306 · function

```
void FSelfShadowedCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 306–310

```
308 Вызывает OutEnvironment.SetDefine(TEXT("CACHED_POINT_INDIRECT_LIGHTING"),TEXT("1"))
309 Вызывает FSelfShadowedTranslucencyPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532382"></a>

## SetupLCIUniformBuffers

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 312 · function

```
void SetupLCIUniformBuffers(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FLightCacheInterface * LCI,FRHIUniformBuffer * & PrecomputedLightingBuffer,FRHIUniformBuffer * & LightmapResourceClusterBuffer,FRHIUniformBuffer * & IndirectLightingCacheBuffer)
```

AST · строки 312–344

```
314 Если (LCI)
316   Записывает в PrecomputedLightingBuffer значение LCI->GetPrecomputedLightingBuffer()
319 Если (LCI && LCI->GetResourceCluster())
321   Вызывает check(LCI->GetResourceCluster()->UniformBuffer)
322   Записывает в LightmapResourceClusterBuffer значение LCI->GetResourceCluster()->UniformBuffer
325 Если (!PrecomputedLightingBuffer)
327   Записывает в PrecomputedLightingBuffer значение GEmptyPrecomputedLightingUniformBuffer.GetUniformBufferRHI()
330 Если (!LightmapResourceClusterBuffer)
332   Записывает в LightmapResourceClusterBuffer значение GDefaultLightmapResourceClusterUniformBuffer.GetUniformBufferRHI()
335 Если (PrimitiveSceneProxy && PrimitiveSceneProxy->GetPrimitiveSceneInfo())
337   Записывает в IndirectLightingCacheBuffer значение PrimitiveSceneProxy->GetPrimitiveSceneInfo()->IndirectLightingCacheUniformBuffer
340 Если (!IndirectLightingCacheBuffer)
342   Записывает в IndirectLightingCacheBuffer значение GEmptyIndirectLightingCacheUniformBuffer.GetUniformBufferRHI()
```

<a id="sym-1532383"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 346 · function

```
void FSelfShadowedCachedPointIndirectLightingPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 346–363

```
352 Объявляет — FRHIUniformBuffer* PrecomputedLightingBuffer = nullptr;
353 Объявляет — FRHIUniformBuffer* LightmapResourceClusterBuffer = nullptr;
354 Объявляет — FRHIUniformBuffer* IndirectLightingCacheBuffer = nullptr;
356 Вызывает SetupLCIUniformBuffers(PrimitiveSceneProxy, ShaderElementData.LCI, PrecomputedLightingBuffer, LightmapResourceClusterBuffer, IndirectLightingCacheBuffer)
358 Вызывает ShaderBindings.Add(PixelShaderParameters->PrecomputedLightingBufferParameter, PrecomputedLightingBuffer)
359 Вызывает ShaderBindings.Add(PixelShaderParameters->IndirectLightingCacheParameter, IndirectLightingCacheBuffer)
360 Вызывает ShaderBindings.Add(PixelShaderParameters->LightmapResourceCluster, LightmapResourceClusterBuffer)
362 Вызывает FSelfShadowedTranslucencyPolicy::GetPixelShaderBindings(PrimitiveSceneProxy, ShaderElementData.SelfShadowTranslucencyUniformBuffer, PixelShaderParameters, ShaderBindings)
```

<a id="sym-1532384"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::GetComputeShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 365 · function

```
void FSelfShadowedCachedPointIndirectLightingPolicy::GetComputeShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const ComputeParametersType * ComputeShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 365–382

```
371 Объявляет — FRHIUniformBuffer* PrecomputedLightingBuffer = nullptr;
372 Объявляет — FRHIUniformBuffer* LightmapResourceClusterBuffer = nullptr;
373 Объявляет — FRHIUniformBuffer* IndirectLightingCacheBuffer = nullptr;
375 Вызывает SetupLCIUniformBuffers(PrimitiveSceneProxy, ShaderElementData.LCI, PrecomputedLightingBuffer, LightmapResourceClusterBuffer, IndirectLightingCacheBuffer)
377 Вызывает ShaderBindings.Add(ComputeShaderParameters->PrecomputedLightingBufferParameter, PrecomputedLightingBuffer)
378 Вызывает ShaderBindings.Add(ComputeShaderParameters->IndirectLightingCacheParameter, IndirectLightingCacheBuffer)
379 Вызывает ShaderBindings.Add(ComputeShaderParameters->LightmapResourceCluster, LightmapResourceClusterBuffer)
381 Вызывает FSelfShadowedTranslucencyPolicy::GetComputeShaderBindings(PrimitiveSceneProxy, ShaderElementData.SelfShadowTranslucencyUniformBuffer, ComputeShaderParameters, ShaderBindings)
```

<a id="sym-1532385"></a>

## FSelfShadowedVolumetricLightmapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 384 · function

```
bool FSelfShadowedVolumetricLightmapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 384–390

```
386 Возвращает Parameters.MaterialParameters.ShadingModels.IsLit() && IsTranslucentBlendMode(Parameters.MaterialParameters) && IsStaticLightingAllowed() && FSelfShadowedTranslucencyPolicy::ShouldCompilePermutation(Parameters)
```

<a id="sym-1532386"></a>

## FSelfShadowedVolumetricLightmapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 392 · function

```
void FSelfShadowedVolumetricLightmapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 392–396

```
394 Вызывает OutEnvironment.SetDefine(TEXT("PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING"), TEXT("1"))
395 Вызывает FSelfShadowedTranslucencyPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532387"></a>

## FSelfShadowedVolumetricLightmapPolicy::FSelfShadowedVolumetricLightmapPolicy

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 399 · function

```
FSelfShadowedVolumetricLightmapPolicy::FSelfShadowedVolumetricLightmapPolicy()
```

AST · строки 399–399

```
399 Пустое тело функции.
```

<a id="sym-1532388"></a>

## FSelfShadowedVolumetricLightmapPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 401 · function

```
void FSelfShadowedVolumetricLightmapPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 401–418

```
407 Объявляет — FRHIUniformBuffer* PrecomputedLightingBuffer = nullptr;
408 Объявляет — FRHIUniformBuffer* LightmapResourceClusterBuffer = nullptr;
409 Объявляет — FRHIUniformBuffer* IndirectLightingCacheBuffer = nullptr;
411 Вызывает SetupLCIUniformBuffers(PrimitiveSceneProxy, ShaderElementData.LCI, PrecomputedLightingBuffer, LightmapResourceClusterBuffer, IndirectLightingCacheBuffer)
413 Вызывает ShaderBindings.Add(PixelShaderParameters->PrecomputedLightingBufferParameter, PrecomputedLightingBuffer)
414 Вызывает ShaderBindings.Add(PixelShaderParameters->IndirectLightingCacheParameter, IndirectLightingCacheBuffer)
415 Вызывает ShaderBindings.Add(PixelShaderParameters->LightmapResourceCluster, LightmapResourceClusterBuffer)
417 Вызывает FSelfShadowedTranslucencyPolicy::GetPixelShaderBindings(PrimitiveSceneProxy, ShaderElementData.SelfShadowTranslucencyUniformBuffer, PixelShaderParameters, ShaderBindings)
```

<a id="sym-1532389"></a>

## FSelfShadowedVolumetricLightmapPolicy::GetComputeShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 420 · function

```
void FSelfShadowedVolumetricLightmapPolicy::GetComputeShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const ComputeParametersType * ComputeShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 420–437

```
426 Объявляет — FRHIUniformBuffer* PrecomputedLightingBuffer = nullptr;
427 Объявляет — FRHIUniformBuffer* LightmapResourceClusterBuffer = nullptr;
428 Объявляет — FRHIUniformBuffer* IndirectLightingCacheBuffer = nullptr;
430 Вызывает SetupLCIUniformBuffers(PrimitiveSceneProxy, ShaderElementData.LCI, PrecomputedLightingBuffer, LightmapResourceClusterBuffer, IndirectLightingCacheBuffer)
432 Вызывает ShaderBindings.Add(ComputeShaderParameters->PrecomputedLightingBufferParameter, PrecomputedLightingBuffer)
433 Вызывает ShaderBindings.Add(ComputeShaderParameters->IndirectLightingCacheParameter, IndirectLightingCacheBuffer)
434 Вызывает ShaderBindings.Add(ComputeShaderParameters->LightmapResourceCluster, LightmapResourceClusterBuffer)
436 Вызывает FSelfShadowedTranslucencyPolicy::GetComputeShaderBindings(PrimitiveSceneProxy, ShaderElementData.SelfShadowTranslucencyUniformBuffer, ComputeShaderParameters, ShaderBindings)
```

<a id="sym-1532390"></a>

## FUniformLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 439 · function

```
bool FUniformLightMapPolicy::ShouldCompilePermutation(ELightMapPolicyType Policy,const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 439–482

```
441 Вызывает CA_SUPPRESS(6326)
442 Выбор ветви — switch (Policy)
444   Ветка LMP_NO_LIGHTMAP
445     Возвращает FNoLightMapPolicy::ShouldCompilePermutation(Parameters)
446   Ветка LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING
447     Возвращает FPrecomputedVolumetricLightmapLightingPolicy::ShouldCompilePermutation(Parameters)
448   Ветка LMP_CACHED_VOLUME_INDIRECT_LIGHTING
449     Возвращает FCachedVolumeIndirectLightingPolicy::ShouldCompilePermutation(Parameters)
450   Ветка LMP_CACHED_POINT_INDIRECT_LIGHTING
451     Возвращает FCachedPointIndirectLightingPolicy::ShouldCompilePermutation(Parameters)
452   Ветка LMP_LQ_LIGHTMAP
453     Возвращает TLightMapPolicy<LQ_LIGHTMAP>::ShouldCompilePermutation(Parameters)
454   Ветка LMP_HQ_LIGHTMAP
455     Возвращает TLightMapPolicy<HQ_LIGHTMAP>::ShouldCompilePermutation(Parameters)
456   Ветка LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP
457     Возвращает TDistanceFieldShadowsAndLightMapPolicy<HQ_LIGHTMAP>::ShouldCompilePermutation(Parameters)
460   Ветка LMP_MOBILE_DISTANCE_FIELD_SHADOWS_AND_LQ_LIGHTMAP
461     Возвращает FMobileDistanceFieldShadowsAndLQLightMapPolicy::ShouldCompilePermutation(Parameters)
462   Ветка LMP_MOBILE_DISTANCE_FIELD_SHADOWS_LIGHTMAP_AND_CSM
463     Возвращает FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ShouldCompilePermutation(Parameters)
464   Ветка LMP_MOBILE_DIRECTIONAL_LIGHT_CSM_AND_LIGHTMAP
465     Возвращает FMobileDirectionalLightCSMAndLightMapPolicy::ShouldCompilePermutation(Parameters)
466   Ветка LMP_MOBILE_DIRECTIONAL_LIGHT_AND_SH_INDIRECT
467     Возвращает FMobileDirectionalLightAndSHIndirectPolicy::ShouldCompilePermutation(Parameters)
468   Ветка LMP_MOBILE_DIRECTIONAL_LIGHT_CSM_AND_SH_INDIRECT
469     Возвращает FMobileDirectionalLightCSMAndSHIndirectPolicy::ShouldCompilePermutation(Parameters)
470   Ветка LMP_MOBILE_DIRECTIONAL_LIGHT_CSM
471     Возвращает FMobileDirectionalLightAndCSMPolicy::ShouldCompilePermutation(Parameters)
475   Ветка LMP_DUMMY
476     Возвращает FDummyLightMapPolicy::ShouldCompilePermutation(Parameters)
478   Ветка default
479     Вызывает check(false)
480     Возвращает false
481 Операция — ;
```

<a id="sym-1532391"></a>

## FUniformLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 484 · function

```
void FUniformLightMapPolicy::ModifyCompilationEnvironment(ELightMapPolicyType Policy,const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 484–543

```
486 Вызывает OutEnvironment.SetDefine(TEXT("MAX_NUM_LIGHTMAP_COEF"), MAX_NUM_LIGHTMAP_COEF)
488 Вызывает CA_SUPPRESS(6326)
489 Выбор ветви — switch (Policy)
491   Ветка LMP_NO_LIGHTMAP
492     Вызывает FNoLightMapPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
493     Выходит из ближайшего цикла или switch — break;
494   Ветка LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING
495     Вызывает FPrecomputedVolumetricLightmapLightingPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
496     Выходит из ближайшего цикла или switch — break;
497   Ветка LMP_CACHED_VOLUME_INDIRECT_LIGHTING
498     Вызывает FCachedVolumeIndirectLightingPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
499     Выходит из ближайшего цикла или switch — break;
500   Ветка LMP_CACHED_POINT_INDIRECT_LIGHTING
501     Вызывает FCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
502     Выходит из ближайшего цикла или switch — break;
503   Ветка LMP_LQ_LIGHTMAP
504     Вызывает TLightMapPolicy<LQ_LIGHTMAP>::ModifyCompilationEnvironment(Parameters, OutEnvironment)
505     Выходит из ближайшего цикла или switch — break;
506   Ветка LMP_HQ_LIGHTMAP
507     Вызывает TLightMapPolicy<HQ_LIGHTMAP>::ModifyCompilationEnvironment(Parameters, OutEnvironment)
508     Выходит из ближайшего цикла или switch — break;
509   Ветка LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP
510     Вызывает TDistanceFieldShadowsAndLightMapPolicy<HQ_LIGHTMAP>::ModifyCompilationEnvironment(Parameters, OutEnvironment)
511     Выходит из ближайшего цикла или switch — break;
514   Ветка LMP_MOBILE_DISTANCE_FIELD_SHADOWS_AND_LQ_LIGHTMAP
515     Вызывает FMobileDistanceFieldShadowsAndLQLightMapPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
516     Выходит из ближайшего цикла или switch — break;
517   Ветка LMP_MOBILE_DISTANCE_FIELD_SHADOWS_LIGHTMAP_AND_CSM
518     Вызывает FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
519     Выходит из ближайшего цикла или switch — break;
520   Ветка LMP_MOBILE_DIRECTIONAL_LIGHT_CSM_AND_LIGHTMAP
521     Вызывает FMobileDirectionalLightCSMAndLightMapPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
522     Выходит из ближайшего цикла или switch — break;
523   Ветка LMP_MOBILE_DIRECTIONAL_LIGHT_AND_SH_INDIRECT
524     Вызывает FMobileDirectionalLightAndSHIndirectPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
525     Выходит из ближайшего цикла или switch — break;
526   Ветка LMP_MOBILE_DIRECTIONAL_LIGHT_CSM_AND_SH_INDIRECT
527     Вызывает FMobileDirectionalLightCSMAndSHIndirectPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
528     Выходит из ближайшего цикла или switch — break;
529   Ветка LMP_MOBILE_DIRECTIONAL_LIGHT_CSM
530     Вызывает FMobileDirectionalLightAndCSMPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
531     Выходит из ближайшего цикла или switch — break;
535   Ветка LMP_DUMMY
536     Вызывает FDummyLightMapPolicy::ModifyCompilationEnvironment(Parameters, OutEnvironment)
537     Выходит из ближайшего цикла или switch — break;
539   Ветка default
540     Вызывает check(false)
541     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1532392"></a>

## FUniformLightMapPolicy::GetVertexShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 545 · function

```
void FUniformLightMapPolicy::GetVertexShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const VertexParametersType * VertexShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 545–560

```
551 Объявляет — FRHIUniformBuffer* PrecomputedLightingBuffer = nullptr;
552 Объявляет — FRHIUniformBuffer* LightmapResourceClusterBuffer = nullptr;
553 Объявляет — FRHIUniformBuffer* IndirectLightingCacheBuffer = nullptr;
555 Вызывает SetupLCIUniformBuffers(PrimitiveSceneProxy, ShaderElementData, PrecomputedLightingBuffer, LightmapResourceClusterBuffer, IndirectLightingCacheBuffer)
557 Вызывает ShaderBindings.Add(VertexShaderParameters->PrecomputedLightingBufferParameter, PrecomputedLightingBuffer)
558 Вызывает ShaderBindings.Add(VertexShaderParameters->IndirectLightingCacheParameter, IndirectLightingCacheBuffer)
559 Вызывает ShaderBindings.Add(VertexShaderParameters->LightmapResourceCluster, LightmapResourceClusterBuffer)
```

<a id="sym-1532393"></a>

## FUniformLightMapPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 562 · function

```
void FUniformLightMapPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 562–577

```
568 Объявляет — FRHIUniformBuffer* PrecomputedLightingBuffer = nullptr;
569 Объявляет — FRHIUniformBuffer* LightmapResourceClusterBuffer = nullptr;
570 Объявляет — FRHIUniformBuffer* IndirectLightingCacheBuffer = nullptr;
572 Вызывает SetupLCIUniformBuffers(PrimitiveSceneProxy, ShaderElementData, PrecomputedLightingBuffer, LightmapResourceClusterBuffer, IndirectLightingCacheBuffer)
574 Вызывает ShaderBindings.Add(PixelShaderParameters->PrecomputedLightingBufferParameter, PrecomputedLightingBuffer)
575 Вызывает ShaderBindings.Add(PixelShaderParameters->IndirectLightingCacheParameter, IndirectLightingCacheBuffer)
576 Вызывает ShaderBindings.Add(PixelShaderParameters->LightmapResourceCluster, LightmapResourceClusterBuffer)
```

<a id="sym-1532394"></a>

## FUniformLightMapPolicy::GetRayHitGroupShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 580 · function

```
void FUniformLightMapPolicy::GetRayHitGroupShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FLightCacheInterface * LCI,const RayHitGroupParametersType * RayHitGroupShaderParameters,FMeshDrawSingleShaderBindings & RayHitGroupBindings) const
```

AST · строки 580–596

```
587 Объявляет — FRHIUniformBuffer* PrecomputedLightingBuffer = nullptr;
588 Объявляет — FRHIUniformBuffer* LightmapResourceClusterBuffer = nullptr;
589 Объявляет — FRHIUniformBuffer* IndirectLightingCacheBuffer = nullptr;
591 Вызывает SetupLCIUniformBuffers(PrimitiveSceneProxy, LCI, PrecomputedLightingBuffer, LightmapResourceClusterBuffer, IndirectLightingCacheBuffer)
593 Вызывает RayHitGroupBindings.Add(RayHitGroupShaderParameters->PrecomputedLightingBufferParameter, PrecomputedLightingBuffer)
594 Вызывает RayHitGroupBindings.Add(RayHitGroupShaderParameters->IndirectLightingCacheParameter, IndirectLightingCacheBuffer)
595 Вызывает RayHitGroupBindings.Add(RayHitGroupShaderParameters->LightmapResourceCluster, LightmapResourceClusterBuffer)
```

<a id="sym-1532395"></a>

## FUniformLightMapPolicy::GetComputeShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 599 · function

```
void FUniformLightMapPolicy::GetComputeShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const ComputeParametersType * ComputeShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 599–614

```
605 Объявляет — FRHIUniformBuffer* PrecomputedLightingBuffer = nullptr;
606 Объявляет — FRHIUniformBuffer* LightmapResourceClusterBuffer = nullptr;
607 Объявляет — FRHIUniformBuffer* IndirectLightingCacheBuffer = nullptr;
609 Вызывает SetupLCIUniformBuffers(PrimitiveSceneProxy, ShaderElementData, PrecomputedLightingBuffer, LightmapResourceClusterBuffer, IndirectLightingCacheBuffer)
611 Вызывает ShaderBindings.Add(ComputeShaderParameters->PrecomputedLightingBufferParameter, PrecomputedLightingBuffer)
612 Вызывает ShaderBindings.Add(ComputeShaderParameters->IndirectLightingCacheParameter, IndirectLightingCacheBuffer)
613 Вызывает ShaderBindings.Add(ComputeShaderParameters->LightmapResourceCluster, LightmapResourceClusterBuffer)
```

<a id="sym-1532396"></a>

## InterpolateVolumetricLightmap

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 616 · function

```
void InterpolateVolumetricLightmap(FVector LookupPosition,const FVolumetricLightmapSceneData & VolumetricLightmapSceneData,FVolumetricLightmapInterpolation & OutInterpolation)
```

AST · строки 616–711

```
621 Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateVolumetricLightmapOnCPU)
623 Вызывает checkSlow(VolumetricLightmapSceneData.HasData())
624 Объявляет — const FPrecomputedVolumetricLightmapData& GlobalVolumetricLightmapData = *VolumetricLightmapSceneData.GetLevelVolumetricLightmap()->Data;
626 Объявляет — const FVector IndirectionDataSourceCoordinate = ComputeIndirectionCoordinate(LookupPosition, GlobalVolumetricLightmapData.GetBounds(), GlobalVolumetricLightmapData.IndirectionTextureDimensions);
628 Вызывает check(GlobalVolumetricLightmapData.IndirectionTexture.Data.Num() > 0)
629 Вызывает checkSlow(GPixelFormats[GlobalVolumetricLightmapData.IndirectionTexture.Format].BlockBytes == sizeof(uint8) * 4)
630 Объявляет — const int32 NumIndirectionTexels = GlobalVolumetricLightmapData.IndirectionTextureDimensions.X * GlobalVolumetricLightmapData.IndirectionTextureDimensions.Y * GlobalVolumetricLightmapData.IndirectionTextureDimensions.Z;
631 Вызывает check(GlobalVolumetricLightmapData.IndirectionTexture.Data.Num() * GlobalVolumetricLightmapData.IndirectionTexture.Data.GetTypeSize() == NumIndirectionTexels * sizeof(uint8) * 4)
633 Объявляет — FIntVector IndirectionBrickOffset;
634 Объявляет — int32 IndirectionBrickSize;
635 Объявляет — int32 SubLevelIndex;
636 Вызывает SampleIndirectionTextureWithSubLevel(IndirectionDataSourceCoordinate, GlobalVolumetricLightmapData.IndirectionTextureDimensions, GlobalVolumetricLightmapData.IndirectionTexture.Data.GetData(), GlobalVolumetricLightmapData.CPUSubLevelIndirectionTable, IndirectionBrickOffset, IndirectionBrickSize, SubLevelIndex)
638 Объявляет — const FPrecomputedVolumetricLightmapData& VolumetricLightmapData = *GlobalVolumetricLightmapData.CPUSubLevelBrickDataList[SubLevelIndex];
640 Объявляет — const FVector BrickTextureCoordinate = ComputeBrickTextureCoordinate(IndirectionDataSourceCoordinate, IndirectionBrickOffset, IndirectionBrickSize, VolumetricLightmapData.BrickSize);
642 Объявляет — const FVector AmbientVector = (FVector)FilteredVolumeLookup<FFloat3Packed>(BrickTextureCoordinate, VolumetricLightmapData.BrickDataDimensions, (const FFloat3Packed*)VolumetricLightmapData.BrickData.AmbientVector.Data.GetData());
644 Объявляет — auto ReadSHCoefficient = [&BrickTextureCoordinate, &VolumetricLightmapData, &AmbientVector](uint32 CoefficientIndex) { check(CoefficientIndex < UE_ARRAY_COUNT(VolumetricLightmapData.BrickData.SHCoefficients)); // Undo normalization done in FIrradianceBrickData::SetFromVolumeLightingSample const FLinearColor SHDenormalizationScales0( 0.488603f / 0.282095f, 0.488603f / 0.282095f, 0.488603f / 0.282095f, 1.092548f / 0.282095f); const FLinearColor SHDenormalizationScales1( 1.092548f / 0.282095f, 4.0f * 0.315392f / 0.282095f, 1.092548f / 0.282095f, 2.0f * 0.546274f / 0.282095f); FLinearColor SHCoefficientEncoded = FilteredVolumeLookup<FColor>(BrickTextureCoordinate, VolumetricLightmapData.BrickDataDimensions, (const FColor*)VolumetricLightmapData.BrickData.SHCoefficients[CoefficientIndex].Data.GetData()); //Swap R and B channel because it was swapped at ImportVolumetricLightmap for changing format from BGRA to RGBA Swap(SHCoefficientEncoded.R, SHCoefficientEncoded.B); const FLinearColor& DenormalizationScales = ((CoefficientIndex & 1) == 0) ? SHDenormalizationScales0 : SHDenormalizationScales1; return FVector4f((SHCoefficientEncoded * 2.0f - FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)) * AmbientVector[CoefficientIndex / 2] * DenormalizationScales); };
669 Объявляет — auto GetSHVector3 = [](float Ambient, const FVector4f& Coeffs0, const FVector4f& Coeffs1 ) { FSHVector3 Result; Result.V[0] = Ambient; FMemory::Memcpy(&Result.V[1], &Coeffs0, sizeof(Coeffs0)); FMemory::Memcpy(&Result.V[5], &Coeffs1, sizeof(Coeffs1)); return Result; };
678 Объявляет — FSHVectorRGB3 LQSH;
679 Записывает в LQSH.R значение GetSHVector3(AmbientVector.X, ReadSHCoefficient(0), ReadSHCoefficient(1))
680 Записывает в LQSH.G значение GetSHVector3(AmbientVector.Y, ReadSHCoefficient(2), ReadSHCoefficient(3))
681 Записывает в LQSH.B значение GetSHVector3(AmbientVector.Z, ReadSHCoefficient(4), ReadSHCoefficient(5))
684 Записывает в OutInterpolation.IndirectLightingSHCoefficients0[0] значение FVector4f(LQSH.R.V[0], LQSH.R.V[1], LQSH.R.V[2], LQSH.R.V[3]) * INV_PI
685 Записывает в OutInterpolation.IndirectLightingSHCoefficients0[1] значение FVector4f(LQSH.G.V[0], LQSH.G.V[1], LQSH.G.V[2], LQSH.G.V[3]) * INV_PI
686 Записывает в OutInterpolation.IndirectLightingSHCoefficients0[2] значение FVector4f(LQSH.B.V[0], LQSH.B.V[1], LQSH.B.V[2], LQSH.B.V[3]) * INV_PI
687 Записывает в OutInterpolation.IndirectLightingSHCoefficients1[0] значение FVector4f(LQSH.R.V[4], LQSH.R.V[5], LQSH.R.V[6], LQSH.R.V[7]) * INV_PI
688 Записывает в OutInterpolation.IndirectLightingSHCoefficients1[1] значение FVector4f(LQSH.G.V[4], LQSH.G.V[5], LQSH.G.V[6], LQSH.G.V[7]) * INV_PI
689 Записывает в OutInterpolation.IndirectLightingSHCoefficients1[2] значение FVector4f(LQSH.B.V[4], LQSH.B.V[5], LQSH.B.V[6], LQSH.B.V[7]) * INV_PI
690 Записывает в OutInterpolation.IndirectLightingSHCoefficients2 значение FVector4f(LQSH.R.V[8], LQSH.G.V[8], LQSH.B.V[8], 0.0f) * INV_PI
693 Записывает в OutInterpolation.IndirectLightingSHSingleCoefficient значение FVector4f(AmbientVector.X, AmbientVector.Y, AmbientVector.Z) / FSHVector2::ConstantBasisIntegral
695 Если (VolumetricLightmapData.BrickData.SkyBentNormal.Data.Num() > 0)
697   Объявляет — const FLinearColor SkyBentNormalUnpacked = FilteredVolumeLookup<FColor>(BrickTextureCoordinate, VolumetricLightmapData.BrickDataDimensions, (const FColor*)VolumetricLightmapData.BrickData.SkyBentNormal.Data.GetData());
698   Объявляет — const FVector SkyBentNormal(SkyBentNormalUnpacked.R, SkyBentNormalUnpacked.G, SkyBentNormalUnpacked.B);
699   Объявляет — const float BentNormalLength = SkyBentNormal.Size();
700   Записывает в OutInterpolation.PointSkyBentNormal значение FVector4f((FVector3f)SkyBentNormal / FMath::Max(BentNormalLength, .0001f), BentNormalLength)
702   Вызывает Swap(OutInterpolation.PointSkyBentNormal.X, OutInterpolation.PointSkyBentNormal.Z)
704 Иначе
706   Записывает в OutInterpolation.PointSkyBentNormal значение FVector4f(0, 0, 1, 1)
709 Объявляет — const FLinearColor DirectionalLightShadowingUnpacked = FilteredVolumeLookup<uint8>(BrickTextureCoordinate, VolumetricLightmapData.BrickDataDimensions, (const uint8*)VolumetricLightmapData.BrickData.DirectionalLightShadowing.Data.GetData());
710 Записывает в OutInterpolation.DirectionalLightShadowing значение DirectionalLightShadowingUnpacked.R
```

<a id="sym-1532397"></a>

## InterpolateVolumetricLightmap::__anon2c0c9e8d0102

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 645 · function

```
InterpolateVolumetricLightmap::__anon2c0c9e8d0102(uint32 CoefficientIndex)
```

Лямбда AST · строки 645–667

```
644 Захват лямбды — [&BrickTextureCoordinate, &VolumetricLightmapData, &AmbientVector]
646 Вызывает check(CoefficientIndex < UE_ARRAY_COUNT(VolumetricLightmapData.BrickData.SHCoefficients))
649 Объявляет — const FLinearColor SHDenormalizationScales0( 0.488603f / 0.282095f, 0.488603f / 0.282095f, 0.488603f / 0.282095f, 1.092548f / 0.282095f);
655 Объявляет — const FLinearColor SHDenormalizationScales1( 1.092548f / 0.282095f, 4.0f * 0.315392f / 0.282095f, 1.092548f / 0.282095f, 2.0f * 0.546274f / 0.282095f);
661 Объявляет — FLinearColor SHCoefficientEncoded = FilteredVolumeLookup<FColor>(BrickTextureCoordinate, VolumetricLightmapData.BrickDataDimensions, (const FColor*)VolumetricLightmapData.BrickData.SHCoefficients[CoefficientIndex].Data.GetData());
663 Вызывает Swap(SHCoefficientEncoded.R, SHCoefficientEncoded.B)
665 Объявляет — const FLinearColor& DenormalizationScales = ((CoefficientIndex & 1) == 0) ? SHDenormalizationScales0 : SHDenormalizationScales1;
666 Возвращает FVector4f((SHCoefficientEncoded * 2.0f - FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)) * AmbientVector[CoefficientIndex / 2] * DenormalizationScales)
```

<a id="sym-1532398"></a>

## InterpolateVolumetricLightmap::__anon2c0c9e8d0202

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 670 · function

```
InterpolateVolumetricLightmap::__anon2c0c9e8d0202(float Ambient, const FVector4f& Coeffs0, const FVector4f& Coeffs1 )
```

Лямбда AST · строки 670–676

```
669 Захват лямбды — []
671 Объявляет — FSHVector3 Result;
672 Записывает в Result.V[0] значение Ambient
673 Вызывает FMemory::Memcpy(&Result.V[1], &Coeffs0, sizeof(Coeffs0))
674 Вызывает FMemory::Memcpy(&Result.V[5], &Coeffs1, sizeof(Coeffs1))
675 Возвращает Result
```

<a id="sym-1532399"></a>

## FEmptyPrecomputedLightingUniformBuffer::InitRHI

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 713 · function

```
void FEmptyPrecomputedLightingUniformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 713–720

```
715 Объявляет — FPrecomputedLightingUniformParameters Parameters;
716 Вызывает GetPrecomputedLightingParameters(GMaxRHIFeatureLevel, Parameters, NULL)
717 Вызывает SetContentsNoUpdate(Parameters)
719 Вызывает Super::InitRHI(RHICmdList)
```

<a id="sym-1532400"></a>

## GetIndirectLightingCacheParameters

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 725 · function

```
void GetIndirectLightingCacheParameters(ERHIFeatureLevel::Type FeatureLevel,FIndirectLightingCacheUniformParameters & Parameters,const FIndirectLightingCache * LightingCache,const FIndirectLightingCacheAllocation * LightingAllocation,FVector VolumetricLightmapLookupPosition,uint32 SceneFrameNumber,FVolumetricLightmapSceneData * VolumetricLightmapSceneData)
```

AST · строки 725–827

```
737 Если (VolumetricLightmapSceneData && VolumetricLightmapSceneData->HasData())
739   Объявляет — FVolumetricLightmapInterpolation* Interpolation = VolumetricLightmapSceneData->CPUInterpolationCache.Find(VolumetricLightmapLookupPosition);
741   Если (!Interpolation)
743     Записывает в Interpolation значение &VolumetricLightmapSceneData->CPUInterpolationCache.Add(VolumetricLightmapLookupPosition)
744     Вызывает InterpolateVolumetricLightmap(VolumetricLightmapLookupPosition, *VolumetricLightmapSceneData, *Interpolation)
747   Записывает в Interpolation->LastUsedSceneFrameNumber значение SceneFrameNumber
749   Записывает в Parameters.PointSkyBentNormal значение Interpolation->PointSkyBentNormal
750   Записывает в Parameters.DirectionalLightShadowing значение Interpolation->DirectionalLightShadowing
752   Цикл — for (int32 i = 0; i < 3; i++)
754     Записывает в Parameters.IndirectLightingSHCoefficients0[i] значение Interpolation->IndirectLightingSHCoefficients0[i]
755     Записывает в Parameters.IndirectLightingSHCoefficients1[i] значение Interpolation->IndirectLightingSHCoefficients1[i]
758   Записывает в Parameters.IndirectLightingSHCoefficients2 значение Interpolation->IndirectLightingSHCoefficients2
759   Записывает в Parameters.IndirectLightingSHSingleCoefficient значение Interpolation->IndirectLightingSHSingleCoefficient
762   Записывает в Parameters.IndirectLightingCachePrimitiveAdd значение FVector3f::ZeroVector
763   Записывает в Parameters.IndirectLightingCachePrimitiveScale значение FVector3f::OneVector
764   Записывает в Parameters.IndirectLightingCacheMinUV значение FVector3f::ZeroVector
765   Записывает в Parameters.IndirectLightingCacheMaxUV значение FVector3f::OneVector
767 Иначе
767   Если (LightingAllocation)
769     Записывает в Parameters.IndirectLightingCachePrimitiveAdd значение (FVector3f)LightingAllocation->Add
770     Записывает в Parameters.IndirectLightingCachePrimitiveScale значение (FVector3f)LightingAllocation->Scale
771     Записывает в Parameters.IndirectLightingCacheMinUV значение (FVector3f)LightingAllocation->MinUV
772     Записывает в Parameters.IndirectLightingCacheMaxUV значение (FVector3f)LightingAllocation->MaxUV
773     Записывает в Parameters.PointSkyBentNormal значение LightingAllocation->CurrentSkyBentNormal
774     Записывает в Parameters.DirectionalLightShadowing значение LightingAllocation->CurrentDirectionalShadowing
776     Цикл — for (uint32 i = 0; i < 3; ++i) // RGB
778       Записывает в Parameters.IndirectLightingSHCoefficients0[i] значение LightingAllocation->SingleSamplePacked0[i]
779       Записывает в Parameters.IndirectLightingSHCoefficients1[i] значение LightingAllocation->SingleSamplePacked1[i]
781     Записывает в Parameters.IndirectLightingSHCoefficients2 значение LightingAllocation->SingleSamplePacked2
783     Записывает в Parameters.IndirectLightingSHSingleCoefficient значение FVector4f(LightingAllocation->SingleSamplePacked0[0].X, LightingAllocation->SingleSamplePacked0[1].X, LightingAllocation->SingleSamplePacked0[2].X) / FSHVector2::ConstantBasisIntegral
785   Иначе
787     Записывает в Parameters.IndirectLightingCachePrimitiveAdd значение FVector3f::ZeroVector
788     Записывает в Parameters.IndirectLightingCachePrimitiveScale значение FVector3f::OneVector
789     Записывает в Parameters.IndirectLightingCacheMinUV значение FVector3f::ZeroVector
790     Записывает в Parameters.IndirectLightingCacheMaxUV значение FVector3f::OneVector
791     Записывает в Parameters.PointSkyBentNormal значение FVector4f(0, 0, 1, 1)
792     Записывает в Parameters.DirectionalLightShadowing значение 1
794     Цикл — for (uint32 i = 0; i < 3; ++i) // RGB
796       Записывает в Parameters.IndirectLightingSHCoefficients0[i] значение FVector4f(0, 0, 0, 0)
797       Записывает в Parameters.IndirectLightingSHCoefficients1[i] значение FVector4f(0, 0, 0, 0)
799     Записывает в Parameters.IndirectLightingSHCoefficients2 значение FVector4f(0, 0, 0, 0)
800     Записывает в Parameters.IndirectLightingSHSingleCoefficient значение FVector4f(0, 0, 0, 0)
806 Если (FeatureLevel >= ERHIFeatureLevel::SM5 && LightingCache && LightingCache->IsInitialized() && RHISupportsVolumeTextureRendering(GetFeatureLevelShaderPlatform(FeatureLevel)))
808   Записывает в Parameters.IndirectLightingCacheTexture0 значение const_cast<FIndirectLightingCache*>(LightingCache)->GetTexture0()
809   Записывает в Parameters.IndirectLightingCacheTexture1 значение const_cast<FIndirectLightingCache*>(LightingCache)->GetTexture1()
810   Записывает в Parameters.IndirectLightingCacheTexture2 значение const_cast<FIndirectLightingCache*>(LightingCache)->GetTexture2()
812   Записывает в Parameters.IndirectLightingCacheTextureSampler0 значение TStaticSamplerState<SF_Bilinear,AM_Clamp,AM_Clamp,AM_Clamp>::GetRHI()
813   Записывает в Parameters.IndirectLightingCacheTextureSampler1 значение TStaticSamplerState<SF_Bilinear,AM_Clamp,AM_Clamp,AM_Clamp>::GetRHI()
814   Записывает в Parameters.IndirectLightingCacheTextureSampler2 значение TStaticSamplerState<SF_Bilinear,AM_Clamp,AM_Clamp,AM_Clamp>::GetRHI()
816 Иначе
818   Записывает в Parameters.IndirectLightingCacheTexture0 значение GBlackVolumeTexture->TextureRHI
819   Записывает в Parameters.IndirectLightingCacheTexture1 значение GBlackVolumeTexture->TextureRHI
820   Записывает в Parameters.IndirectLightingCacheTexture2 значение GBlackVolumeTexture->TextureRHI
822   Записывает в Parameters.IndirectLightingCacheTextureSampler0 значение GBlackVolumeTexture->SamplerStateRHI
823   Записывает в Parameters.IndirectLightingCacheTextureSampler1 значение GBlackVolumeTexture->SamplerStateRHI
824   Записывает в Parameters.IndirectLightingCacheTextureSampler2 значение GBlackVolumeTexture->SamplerStateRHI
```

<a id="sym-1532401"></a>

## FEmptyIndirectLightingCacheUniformBuffer::InitRHI

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 829 · function

```
void FEmptyIndirectLightingCacheUniformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 829–836

```
831 Объявляет — FIndirectLightingCacheUniformParameters Parameters;
832 Вызывает GetIndirectLightingCacheParameters(GMaxRHIFeatureLevel, Parameters, nullptr, nullptr, FVector(0, 0, 0), 0, nullptr)
833 Вызывает SetContentsNoUpdate(Parameters)
835 Вызывает Super::InitRHI(RHICmdList)
```

<a id="sym-1532402"></a>

## FNoLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 841 · function

```
bool FNoLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 841–844

```
843 Возвращает true
```

<a id="sym-1532403"></a>

## FNoLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.cpp, строка 846 · function

```
void FNoLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 846–853

```
848 Если (IsMobilePlatform(Parameters.Platform) && !IsStaticLightingAllowed() && MobileUseCSMShaderBranch())
850   Вызывает OutEnvironment.SetDefine(TEXT("DIRECTIONAL_LIGHT_CSM"), TEXT("1"))
851   Вызывает OutEnvironment.SetDefine(TEXT("MOBILE_USE_CSM_BRANCH"), TEXT("1"))
```

<a id="sym-1532404"></a>

## MobileUsesNoLightMapPermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 20 · prototype

```
bool MobileUsesNoLightMapPermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1532405"></a>

## MobileUseCSMShaderBranch

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 22 · prototype

```
bool MobileUseCSMShaderBranch()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532346)

<a id="sym-1532406"></a>

## FEmptyPrecomputedLightingUniformBuffer::InitRHI

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 50 · prototype

```
void FEmptyPrecomputedLightingUniformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532399)

<a id="sym-1532407"></a>

## GetIndirectLightingCacheParameters

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 56 · prototype

```
void GetIndirectLightingCacheParameters(ERHIFeatureLevel::Type FeatureLevel,FIndirectLightingCacheUniformParameters & Parameters,const class FIndirectLightingCache * LightingCache,const class FIndirectLightingCacheAllocation * LightingAllocation,FVector VolumetricLightmapLookupPosition,uint32 SceneFrameNumber,class FVolumetricLightmapSceneData * VolumetricLightmapSceneData)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532400)

<a id="sym-1532408"></a>

## FEmptyIndirectLightingCacheUniformBuffer::InitRHI

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 72 · prototype

```
void FEmptyIndirectLightingCacheUniformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532401)

<a id="sym-1532409"></a>

## FNoLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 83 · prototype

```
bool FNoLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532402)

<a id="sym-1532410"></a>

## FNoLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 84 · prototype

```
void FNoLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532403)

<a id="sym-1532411"></a>

## LightMapPolicyImpl::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 95 · prototype

```
void LightMapPolicyImpl::ModifyCompilationEnvironment(ELightmapQuality LightmapQuality,const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532347)

<a id="sym-1532412"></a>

## LightMapPolicyImpl::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 96 · prototype

```
bool LightMapPolicyImpl::ShouldCompilePermutation(ELightmapQuality LightmapQuality,const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532348)

<a id="sym-1532413"></a>

## TLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 105 · function

```
void TLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление LightMapPolicyImpl::ModifyCompilationEnvironment с аргументами LightmapQuality, Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает LightMapPolicyImpl::ModifyCompilationEnvironment(LightmapQuality, Parameters, OutEnvironment)
```

<a id="sym-1532414"></a>

## TLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 110 · function

```
bool TLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат LightMapPolicyImpl::ShouldCompilePermutation с аргументами LightmapQuality, Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает LightMapPolicyImpl::ShouldCompilePermutation(LightmapQuality, Parameters)
```

<a id="sym-1532415"></a>

## DistanceFieldShadowsAndLightMapPolicyImpl::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 118 · prototype

```
void DistanceFieldShadowsAndLightMapPolicyImpl::ModifyCompilationEnvironment(ELightmapQuality LightmapQuality,const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532349)

<a id="sym-1532416"></a>

## TDistanceFieldShadowsAndLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 125 · function

```
void TDistanceFieldShadowsAndLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление DistanceFieldShadowsAndLightMapPolicyImpl::ModifyCompilationEnvironment с аргументами LightmapQuality, Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает DistanceFieldShadowsAndLightMapPolicyImpl::ModifyCompilationEnvironment(LightmapQuality, Parameters, OutEnvironment)
```

<a id="sym-1532417"></a>

## FDummyLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 136 · prototype

```
bool FDummyLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532350)

<a id="sym-1532418"></a>

## FSelfShadowedTranslucencyPolicy::VertexParametersType::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 150 · prototype

```
FSelfShadowedTranslucencyPolicy::VertexParametersType::DECLARE_INLINE_TYPE_LAYOUT(VertexParametersType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1532419"></a>

## FSelfShadowedTranslucencyPolicy::VertexParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 152 · function

```
void FSelfShadowedTranslucencyPolicy::VertexParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1532420"></a>

## FSelfShadowedTranslucencyPolicy::VertexParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 153 · function

```
void FSelfShadowedTranslucencyPolicy::VertexParametersType::Serialize(FArchive & Ar)
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1532421"></a>

## FSelfShadowedTranslucencyPolicy::PixelParametersType::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 158 · prototype

```
FSelfShadowedTranslucencyPolicy::PixelParametersType::DECLARE_INLINE_TYPE_LAYOUT(PixelParametersType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1532422"></a>

## FSelfShadowedTranslucencyPolicy::PixelParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 160 · function

```
void FSelfShadowedTranslucencyPolicy::PixelParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 160–163

```
162 Вызывает TranslucentSelfShadowBufferParameter.Bind(ParameterMap, TEXT("TranslucentSelfShadow"))
```

<a id="sym-1532423"></a>

## FSelfShadowedTranslucencyPolicy::PixelParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 165 · function

```
void FSelfShadowedTranslucencyPolicy::PixelParametersType::Serialize(FArchive & Ar)
```

AST · строки 165–168

```
167 Операция — Ar << TranslucentSelfShadowBufferParameter
```

<a id="sym-1532424"></a>

## FSelfShadowedTranslucencyPolicy::PixelParametersType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 170 · prototype

```
FSelfShadowedTranslucencyPolicy::PixelParametersType::LAYOUT_FIELD(FShaderUniformBufferParameter,TranslucentSelfShadowBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532425"></a>

## FSelfShadowedTranslucencyPolicy::ComputeParametersType::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 175 · prototype

```
FSelfShadowedTranslucencyPolicy::ComputeParametersType::DECLARE_INLINE_TYPE_LAYOUT(ComputeParametersType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1532426"></a>

## FSelfShadowedTranslucencyPolicy::ComputeParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 177 · function

```
void FSelfShadowedTranslucencyPolicy::ComputeParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 177–180

```
179 Вызывает TranslucentSelfShadowBufferParameter.Bind(ParameterMap, TEXT("TranslucentSelfShadow"))
```

<a id="sym-1532427"></a>

## FSelfShadowedTranslucencyPolicy::ComputeParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 182 · function

```
void FSelfShadowedTranslucencyPolicy::ComputeParametersType::Serialize(FArchive & Ar)
```

AST · строки 182–185

```
184 Операция — Ar << TranslucentSelfShadowBufferParameter
```

<a id="sym-1532428"></a>

## FSelfShadowedTranslucencyPolicy::ComputeParametersType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 187 · prototype

```
FSelfShadowedTranslucencyPolicy::ComputeParametersType::LAYOUT_FIELD(FShaderUniformBufferParameter,TranslucentSelfShadowBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532429"></a>

## FSelfShadowedTranslucencyPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 190 · prototype

```
bool FSelfShadowedTranslucencyPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532351)

<a id="sym-1532430"></a>

## FSelfShadowedTranslucencyPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 191 · prototype

```
void FSelfShadowedTranslucencyPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532352)

<a id="sym-1532431"></a>

## FSelfShadowedTranslucencyPolicy::FSelfShadowedTranslucencyPolicy

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 194 · prototype

```
FSelfShadowedTranslucencyPolicy::FSelfShadowedTranslucencyPolicy()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532353)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1532432"></a>

## FSelfShadowedTranslucencyPolicy::GetVertexShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 196 · prototype

```
void FSelfShadowedTranslucencyPolicy::GetVertexShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const VertexParametersType * VertexShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532354)

<a id="sym-1532433"></a>

## FSelfShadowedTranslucencyPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 202 · prototype

```
void FSelfShadowedTranslucencyPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532355)

<a id="sym-1532434"></a>

## FSelfShadowedTranslucencyPolicy::GetComputeShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 208 · prototype

```
void FSelfShadowedTranslucencyPolicy::GetComputeShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const ComputeParametersType * ComputeShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532356)

<a id="sym-1532435"></a>

## operator ==

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 214 · function

```
bool operator ==(const FSelfShadowedTranslucencyPolicy A,const FSelfShadowedTranslucencyPolicy B)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 214–217

```
216 Возвращает true
```

<a id="sym-1532436"></a>

## FPrecomputedVolumetricLightmapLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 225 · prototype

```
bool FPrecomputedVolumetricLightmapLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532357)

<a id="sym-1532437"></a>

## FPrecomputedVolumetricLightmapLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 226 · prototype

```
void FPrecomputedVolumetricLightmapLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532358)

<a id="sym-1532438"></a>

## FCachedVolumeIndirectLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 234 · prototype

```
bool FCachedVolumeIndirectLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532359)

<a id="sym-1532439"></a>

## FCachedVolumeIndirectLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 235 · prototype

```
void FCachedVolumeIndirectLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532360)

<a id="sym-1532440"></a>

## FCachedPointIndirectLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 243 · prototype

```
bool FCachedPointIndirectLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532361)

<a id="sym-1532441"></a>

## FCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 244 · prototype

```
void FCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532362)

<a id="sym-1532442"></a>

## FMobileDirectionalLightAndCSMPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 250 · prototype

```
void FMobileDirectionalLightAndCSMPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532363)

<a id="sym-1532443"></a>

## FMobileDirectionalLightAndCSMPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 251 · prototype

```
bool FMobileDirectionalLightAndCSMPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532364)

<a id="sym-1532444"></a>

## FMobileDistanceFieldShadowsAndLQLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 260 · prototype

```
bool FMobileDistanceFieldShadowsAndLQLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532365)

<a id="sym-1532445"></a>

## FMobileDistanceFieldShadowsAndLQLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 261 · prototype

```
void FMobileDistanceFieldShadowsAndLQLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532366)

<a id="sym-1532446"></a>

## FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 270 · prototype

```
bool FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532367)

<a id="sym-1532447"></a>

## FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 271 · prototype

```
void FMobileDistanceFieldShadowsLightMapAndCSMLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532368)

<a id="sym-1532448"></a>

## FMobileDirectionalLightCSMAndLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 280 · prototype

```
bool FMobileDirectionalLightCSMAndLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532369)

<a id="sym-1532449"></a>

## FMobileDirectionalLightCSMAndLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 281 · prototype

```
void FMobileDirectionalLightCSMAndLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532370)

<a id="sym-1532450"></a>

## FMobileDirectionalLightAndSHIndirectPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 287 · prototype

```
bool FMobileDirectionalLightAndSHIndirectPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532371)

<a id="sym-1532451"></a>

## FMobileDirectionalLightAndSHIndirectPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 288 · prototype

```
void FMobileDirectionalLightAndSHIndirectPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532372)

<a id="sym-1532452"></a>

## FMobileDirectionalLightCSMAndSHIndirectPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 297 · prototype

```
bool FMobileDirectionalLightCSMAndSHIndirectPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532373)

<a id="sym-1532453"></a>

## FMobileDirectionalLightCSMAndSHIndirectPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 298 · prototype

```
void FMobileDirectionalLightCSMAndSHIndirectPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532374)

<a id="sym-1532454"></a>

## FMobileSingleLayerWaterPolicy::FMobileSingleLayerWaterPolicy

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 305 · prototype

```
FMobileSingleLayerWaterPolicy::FMobileSingleLayerWaterPolicy()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532375)

<a id="sym-1532455"></a>

## FMobileSingleLayerWaterPolicy::VertexParametersType::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 311 · prototype

```
FMobileSingleLayerWaterPolicy::VertexParametersType::DECLARE_INLINE_TYPE_LAYOUT(VertexParametersType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1532456"></a>

## FMobileSingleLayerWaterPolicy::VertexParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 313 · function

```
void FMobileSingleLayerWaterPolicy::VertexParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1532457"></a>

## FMobileSingleLayerWaterPolicy::VertexParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 314 · function

```
void FMobileSingleLayerWaterPolicy::VertexParametersType::Serialize(FArchive & Ar)
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1532458"></a>

## FMobileSingleLayerWaterPolicy::PixelParametersType::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 319 · prototype

```
FMobileSingleLayerWaterPolicy::PixelParametersType::DECLARE_INLINE_TYPE_LAYOUT(PixelParametersType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1532459"></a>

## FMobileSingleLayerWaterPolicy::PixelParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 321 · function

```
void FMobileSingleLayerWaterPolicy::PixelParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-1532460"></a>

## FMobileSingleLayerWaterPolicy::PixelParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 322 · function

```
void FMobileSingleLayerWaterPolicy::PixelParametersType::Serialize(FArchive & Ar)
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-1532461"></a>

## FMobileSingleLayerWaterPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 326 · prototype

```
bool FMobileSingleLayerWaterPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532376)

<a id="sym-1532462"></a>

## FMobileSingleLayerWaterPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 327 · prototype

```
void FMobileSingleLayerWaterPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532377)

<a id="sym-1532463"></a>

## FMobileSingleLayerWaterPolicy::GetVertexShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 329 · prototype

```
void FMobileSingleLayerWaterPolicy::GetVertexShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const VertexParametersType * VertexShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532378)

<a id="sym-1532464"></a>

## FMobileSingleLayerWaterPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 335 · prototype

```
void FMobileSingleLayerWaterPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532379)

<a id="sym-1532465"></a>

## operator ==

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 341 · function

```
bool operator ==(const FMobileSingleLayerWaterPolicy A,const FMobileSingleLayerWaterPolicy B)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 341–344

```
343 Возвращает true
```

<a id="sym-1532466"></a>

## FUniformLightMapPolicyShaderParametersType::DECLARE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 370 · prototype

```
FUniformLightMapPolicyShaderParametersType::DECLARE_TYPE_LAYOUT(FUniformLightMapPolicyShaderParametersType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1532467"></a>

## FUniformLightMapPolicyShaderParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 372 · function

```
void FUniformLightMapPolicyShaderParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 372–377

```
374 Вызывает PrecomputedLightingBufferParameter.Bind(ParameterMap, TEXT("PrecomputedLightingBuffer"))
375 Вызывает IndirectLightingCacheParameter.Bind(ParameterMap, TEXT("IndirectLightingCache"))
376 Вызывает LightmapResourceCluster.Bind(ParameterMap, TEXT("LightmapResourceCluster"))
```

<a id="sym-1532468"></a>

## FUniformLightMapPolicyShaderParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 379 · function

```
void FUniformLightMapPolicyShaderParametersType::Serialize(FArchive & Ar)
```

AST · строки 379–384

```
381 Операция — Ar << PrecomputedLightingBufferParameter
382 Операция — Ar << IndirectLightingCacheParameter
383 Операция — Ar << LightmapResourceCluster
```

<a id="sym-1532469"></a>

## FUniformLightMapPolicyShaderParametersType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 386 · prototype

```
FUniformLightMapPolicyShaderParametersType::LAYOUT_FIELD(FShaderUniformBufferParameter,PrecomputedLightingBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532470"></a>

## FUniformLightMapPolicyShaderParametersType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 387 · prototype

```
FUniformLightMapPolicyShaderParametersType::LAYOUT_FIELD(FShaderUniformBufferParameter,IndirectLightingCacheParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532471"></a>

## FUniformLightMapPolicyShaderParametersType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 388 · prototype

```
FUniformLightMapPolicyShaderParametersType::LAYOUT_FIELD(FShaderUniformBufferParameter,LightmapResourceCluster)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1532472"></a>

## FUniformLightMapPolicy::FUniformLightMapPolicy

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 404 · function

```
FUniformLightMapPolicy::FUniformLightMapPolicy(ELightMapPolicyType InIndirectPolicy)
```

AST · строки 404–404

```
404 Инициализирует — : IndirectPolicy(InIndirectPolicy)
404 Пустое тело функции.
```

<a id="sym-1532473"></a>

## FUniformLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 406 · prototype

```
bool FUniformLightMapPolicy::ShouldCompilePermutation(ELightMapPolicyType Policy,const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532390)

<a id="sym-1532474"></a>

## FUniformLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 407 · prototype

```
void FUniformLightMapPolicy::ModifyCompilationEnvironment(ELightMapPolicyType Policy,const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532391)

<a id="sym-1532475"></a>

## FUniformLightMapPolicy::GetVertexShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 409 · prototype

```
void FUniformLightMapPolicy::GetVertexShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const VertexParametersType * VertexShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532392)

<a id="sym-1532476"></a>

## FUniformLightMapPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 415 · prototype

```
void FUniformLightMapPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532393)

<a id="sym-1532477"></a>

## FUniformLightMapPolicy::GetRayHitGroupShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 422 · prototype

```
void FUniformLightMapPolicy::GetRayHitGroupShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FLightCacheInterface * ElementData,const RayHitGroupParametersType * RayHitGroupShaderParameters,FMeshDrawSingleShaderBindings & RayHitGroupBindings) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532394)

<a id="sym-1532478"></a>

## FUniformLightMapPolicy::GetComputeShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 430 · prototype

```
void FUniformLightMapPolicy::GetComputeShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const ComputeParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532395)

<a id="sym-1532479"></a>

## operator ==

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 436 · function

```
bool operator ==(const FUniformLightMapPolicy A,const FUniformLightMapPolicy B)
```

Результат определяет оператор == для левого операнда A.IndirectPolicy и правого операнда B.IndirectPolicy.

AST · строки 436–439

```
438 Возвращает A.IndirectPolicy == B.IndirectPolicy
```

<a id="sym-1532480"></a>

## FUniformLightMapPolicy::GetIndirectPolicy

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 441 · function

```
ELightMapPolicyType FUniformLightMapPolicy::GetIndirectPolicy() const
```

AST · строки 441–441

```
441 Возвращает IndirectPolicy
```

<a id="sym-1532481"></a>

## TUniformLightMapPolicy::TUniformLightMapPolicy

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 451 · function

```
TUniformLightMapPolicy::TUniformLightMapPolicy()
```

AST · строки 451–451

```
451 Инициализирует — : FUniformLightMapPolicy(Policy)
451 Пустое тело функции.
```

<a id="sym-1532482"></a>

## TUniformLightMapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 453 · function

```
bool TUniformLightMapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат FUniformLightMapPolicy::ShouldCompilePermutation с аргументами Policy, Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает FUniformLightMapPolicy::ShouldCompilePermutation(Policy, Parameters)
```

<a id="sym-1532483"></a>

## TUniformLightMapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 458 · function

```
void TUniformLightMapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FUniformLightMapPolicy::ModifyCompilationEnvironment с аргументами Policy, Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает FUniformLightMapPolicy::ModifyCompilationEnvironment(Policy, Parameters, OutEnvironment)
```

<a id="sym-1532484"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::PixelParametersType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 480 · prototype

```
FSelfShadowedCachedPointIndirectLightingPolicy::PixelParametersType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(PixelParametersType,NonVirtual,FUniformLightMapPolicyShaderParametersType,FSelfShadowedTranslucencyPolicy::PixelParametersType)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1532485"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::PixelParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 482 · function

```
void FSelfShadowedCachedPointIndirectLightingPolicy::PixelParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 482–486

```
484 Вызывает FUniformLightMapPolicyShaderParametersType::Bind(ParameterMap)
485 Вызывает FSelfShadowedTranslucencyPolicy::PixelParametersType::Bind(ParameterMap)
```

<a id="sym-1532486"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::PixelParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 488 · function

```
void FSelfShadowedCachedPointIndirectLightingPolicy::PixelParametersType::Serialize(FArchive & Ar)
```

AST · строки 488–492

```
490 Вызывает FUniformLightMapPolicyShaderParametersType::Serialize(Ar)
491 Вызывает FSelfShadowedTranslucencyPolicy::PixelParametersType::Serialize(Ar)
```

<a id="sym-1532487"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::ComputeParametersType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 497 · prototype

```
FSelfShadowedCachedPointIndirectLightingPolicy::ComputeParametersType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(ComputeParametersType,NonVirtual,FUniformLightMapPolicyShaderParametersType,FSelfShadowedTranslucencyPolicy::ComputeParametersType)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1532488"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::ComputeParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 499 · function

```
void FSelfShadowedCachedPointIndirectLightingPolicy::ComputeParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 499–503

```
501 Вызывает FUniformLightMapPolicyShaderParametersType::Bind(ParameterMap)
502 Вызывает FSelfShadowedTranslucencyPolicy::ComputeParametersType::Bind(ParameterMap)
```

<a id="sym-1532489"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::ComputeParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 505 · function

```
void FSelfShadowedCachedPointIndirectLightingPolicy::ComputeParametersType::Serialize(FArchive & Ar)
```

AST · строки 505–509

```
507 Вызывает FUniformLightMapPolicyShaderParametersType::Serialize(Ar)
508 Вызывает FSelfShadowedTranslucencyPolicy::ComputeParametersType::Serialize(Ar)
```

<a id="sym-1532490"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 512 · prototype

```
bool FSelfShadowedCachedPointIndirectLightingPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532380)

<a id="sym-1532491"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 513 · prototype

```
void FSelfShadowedCachedPointIndirectLightingPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532381)

<a id="sym-1532492"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::FSelfShadowedCachedPointIndirectLightingPolicy

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 516 · function

```
FSelfShadowedCachedPointIndirectLightingPolicy::FSelfShadowedCachedPointIndirectLightingPolicy()
```

AST · строки 516–516

```
516 Пустое тело функции.
```

<a id="sym-1532493"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::GetVertexShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 518 · function

```
void FSelfShadowedCachedPointIndirectLightingPolicy::GetVertexShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const VertexParametersType * VertexShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 518–522

```
522 Пустое тело функции.
```

<a id="sym-1532494"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 524 · prototype

```
void FSelfShadowedCachedPointIndirectLightingPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532383)

<a id="sym-1532495"></a>

## FSelfShadowedCachedPointIndirectLightingPolicy::GetComputeShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 530 · prototype

```
void FSelfShadowedCachedPointIndirectLightingPolicy::GetComputeShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const ComputeParametersType * ComputeShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532384)

<a id="sym-1532496"></a>

## FSelfShadowedVolumetricLightmapPolicy::PixelParametersType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 544 · prototype

```
FSelfShadowedVolumetricLightmapPolicy::PixelParametersType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(PixelParametersType,NonVirtual,FUniformLightMapPolicyShaderParametersType,FSelfShadowedTranslucencyPolicy::PixelParametersType)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1532497"></a>

## FSelfShadowedVolumetricLightmapPolicy::PixelParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 546 · function

```
void FSelfShadowedVolumetricLightmapPolicy::PixelParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 546–550

```
548 Вызывает FUniformLightMapPolicyShaderParametersType::Bind(ParameterMap)
549 Вызывает FSelfShadowedTranslucencyPolicy::PixelParametersType::Bind(ParameterMap)
```

<a id="sym-1532498"></a>

## FSelfShadowedVolumetricLightmapPolicy::PixelParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 552 · function

```
void FSelfShadowedVolumetricLightmapPolicy::PixelParametersType::Serialize(FArchive & Ar)
```

AST · строки 552–556

```
554 Вызывает FUniformLightMapPolicyShaderParametersType::Serialize(Ar)
555 Вызывает FSelfShadowedTranslucencyPolicy::PixelParametersType::Serialize(Ar)
```

<a id="sym-1532499"></a>

## FSelfShadowedVolumetricLightmapPolicy::ComputeParametersType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 561 · prototype

```
FSelfShadowedVolumetricLightmapPolicy::ComputeParametersType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(ComputeParametersType,NonVirtual,FUniformLightMapPolicyShaderParametersType,FSelfShadowedTranslucencyPolicy::ComputeParametersType)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1532500"></a>

## FSelfShadowedVolumetricLightmapPolicy::ComputeParametersType::Bind

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 563 · function

```
void FSelfShadowedVolumetricLightmapPolicy::ComputeParametersType::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 563–567

```
565 Вызывает FUniformLightMapPolicyShaderParametersType::Bind(ParameterMap)
566 Вызывает FSelfShadowedTranslucencyPolicy::ComputeParametersType::Bind(ParameterMap)
```

<a id="sym-1532501"></a>

## FSelfShadowedVolumetricLightmapPolicy::ComputeParametersType::Serialize

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 569 · function

```
void FSelfShadowedVolumetricLightmapPolicy::ComputeParametersType::Serialize(FArchive & Ar)
```

AST · строки 569–573

```
571 Вызывает FUniformLightMapPolicyShaderParametersType::Serialize(Ar)
572 Вызывает FSelfShadowedTranslucencyPolicy::ComputeParametersType::Serialize(Ar)
```

<a id="sym-1532502"></a>

## FSelfShadowedVolumetricLightmapPolicy::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 576 · prototype

```
bool FSelfShadowedVolumetricLightmapPolicy::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532385)

<a id="sym-1532503"></a>

## FSelfShadowedVolumetricLightmapPolicy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 577 · prototype

```
void FSelfShadowedVolumetricLightmapPolicy::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532386)

<a id="sym-1532504"></a>

## FSelfShadowedVolumetricLightmapPolicy::FSelfShadowedVolumetricLightmapPolicy

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 580 · prototype

```
FSelfShadowedVolumetricLightmapPolicy::FSelfShadowedVolumetricLightmapPolicy()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532387)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1532505"></a>

## FSelfShadowedVolumetricLightmapPolicy::GetVertexShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 582 · function

```
void FSelfShadowedVolumetricLightmapPolicy::GetVertexShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const VertexParametersType * VertexShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 582–586

```
586 Пустое тело функции.
```

<a id="sym-1532506"></a>

## FSelfShadowedVolumetricLightmapPolicy::GetPixelShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 588 · prototype

```
void FSelfShadowedVolumetricLightmapPolicy::GetPixelShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const PixelParametersType * PixelShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532388)

<a id="sym-1532507"></a>

## FSelfShadowedVolumetricLightmapPolicy::GetComputeShaderBindings

Source/Runtime/Renderer/Private/LightMapRendering.h, строка 594 · prototype

```
void FSelfShadowedVolumetricLightmapPolicy::GetComputeShaderBindings(const FPrimitiveSceneProxy * PrimitiveSceneProxy,const ElementDataType & ShaderElementData,const ComputeParametersType * ComputeShaderParameters,FMeshDrawSingleShaderBindings & ShaderBindings)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532389)

<a id="sym-1532508"></a>

## DECLARE_GPU_DRAWCALL_STAT

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 56 · prototype

```
DECLARE_GPU_DRAWCALL_STAT(Lights)
```

[Одноимённые определения макроса](macros.md#macro-316)

<a id="sym-1532509"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 58 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FLightFunctionSharedParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1532510"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 59 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FStencilingGeometryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1532511"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 60 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FOnePassPointShadowProjectionShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1532512"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 61 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShadowProjectionShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1532513"></a>

## IsExperimentalToonUnifiedDiffuseEnabled

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 219 · function

```
bool IsExperimentalToonUnifiedDiffuseEnabled()
```

AST · строки 219–223

```
221 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Substrate.Experimental.ToonUnifiedDiffuse"));
222 Возвращает CVar && CVar->GetInt() > 0
```

<a id="sym-1532514"></a>

## ShouldRenderRayTracingShadowsForLightType

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 227 · function

```
bool ShouldRenderRayTracingShadowsForLightType(ELightComponentType LightType)
```

AST · строки 227–242

```
229 Выбор ветви — switch(LightType)
231   Ветка LightType_Directional
232     Возвращает !!CVarRayTracingShadowsDirectionalLight.GetValueOnRenderThread()
233   Ветка LightType_Point
234     Возвращает !!CVarRayTracingShadowsPointLight.GetValueOnRenderThread()
235   Ветка LightType_Spot
236     Возвращает !!CVarRayTracingShadowsSpotLight.GetValueOnRenderThread()
237   Ветка LightType_Rect
238     Возвращает !!CVarRayTracingShadowsRectLight.GetValueOnRenderThread()
239   Ветка default
240     Возвращает true
```

<a id="sym-1532515"></a>

## ShouldRenderRayTracingShadows

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 244 · function

```
bool ShouldRenderRayTracingShadows(const FSceneViewFamily & ViewFamily)
```

AST · строки 244–251

```
246 Возвращает ShouldRenderRayTracingEffect( (CVarRayTracingOcclusion.GetValueOnRenderThread() > 0), ERayTracingPipelineCompatibilityFlags::FullPipeline | ERayTracingPipelineCompatibilityFlags::Inline, ViewFamily )
```

<a id="sym-1532516"></a>

## ShouldRenderRayTracingShadowsForLight

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 253 · function

```
bool ShouldRenderRayTracingShadowsForLight(const FSceneViewFamily & ViewFamily,ELightComponentType LightType,ECastRayTracedShadow::Type CastRayTracedShadow)
```

AST · строки 253–272

```
255 Если ( !ShouldRenderRayTracingEffect(true, ERayTracingPipelineCompatibilityFlags::FullPipeline | ERayTracingPipelineCompatibilityFlags::Inline, ViewFamily) || !ShouldRenderRayTracingShadowsForLightType(LightType))
258   Возвращает false
261 Выбор ветви — switch (CastRayTracedShadow)
263   Ветка ECastRayTracedShadow::Enabled
264     Возвращает true
266   Ветка ECastRayTracedShadow::UseProjectSetting
267     Возвращает ShouldRenderRayTracingShadows(ViewFamily)
269   Ветка default
270     Возвращает false
```

<a id="sym-1532517"></a>

## ShouldRenderRayTracingShadowsForLight

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 274 · function

```
bool ShouldRenderRayTracingShadowsForLight(const FSceneViewFamily & ViewFamily,const FLightSceneProxy & LightProxy)
```

AST · строки 274–277

```
276 Возвращает ShouldRenderRayTracingShadowsForLight(ViewFamily, ELightComponentType(LightProxy.GetLightType()), LightProxy.CastsRaytracedShadow())
```

<a id="sym-1532518"></a>

## ShouldRenderRayTracingShadowsForLight

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 279 · function

```
bool ShouldRenderRayTracingShadowsForLight(const FSceneViewFamily & ViewFamily,const FLightSceneInfoCompact & LightInfo)
```

AST · строки 279–282

```
281 Возвращает ShouldRenderRayTracingShadowsForLight(ViewFamily, ELightComponentType(LightInfo.LightType), LightInfo.CastRaytracedShadow)
```

<a id="sym-1532519"></a>

## GetLightContactShadowParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 285 · function

```
void GetLightContactShadowParameters(const FLightSceneProxy * Proxy,float & OutLength,bool & bOutLengthInWS,float & OutCastingIntensity,float & OutNonCastingIntensity)
```

AST · строки 285–313

```
287 Записывает в OutLength значение Proxy->GetContactShadowLength()
288 Записывает в bOutLengthInWS значение Proxy->IsContactShadowLengthInWS()
289 Записывает в OutCastingIntensity значение Proxy->GetContactShadowCastingIntensity()
290 Записывает в OutNonCastingIntensity значение Proxy->GetContactShadowNonCastingIntensity()
292 Если (CVarContactShadowsOverrideLength.GetValueOnAnyThread() >= 0.0f)
294   Записывает в OutLength значение CVarContactShadowsOverrideLength.GetValueOnAnyThread()
295   Записывает в bOutLengthInWS значение CVarContactShadowsOverrideLengthInWS.GetValueOnAnyThread()
298 Если (CVarContactShadowsOverrideShadowCastingIntensity.GetValueOnAnyThread() >= 0.0f)
300   Записывает в OutCastingIntensity значение CVarContactShadowsOverrideShadowCastingIntensity.GetValueOnAnyThread()
303 Если (CVarContactShadowsOverrideNonShadowCastingIntensity.GetValueOnAnyThread() >= 0.0f)
305   Записывает в OutNonCastingIntensity значение CVarContactShadowsOverrideNonShadowCastingIntensity.GetValueOnAnyThread()
308 Если (!bOutLengthInWS)
311   Обновляет OutLength операцией *= с 2.0f
```

<a id="sym-1532520"></a>

## FLightFunctionSharedParameters::Bind

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 315 · function

```
void FLightFunctionSharedParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 315–318

```
317 Вызывает LightFunctionParameters.Bind(ParameterMap, TEXT("LightFunctionParameters"))
```

<a id="sym-1532521"></a>

## FLightFunctionSharedParameters::GetLightFunctionSharedParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 320 · function

```
FVector4f FLightFunctionSharedParameters::GetLightFunctionSharedParameters(const FLightSceneInfo * LightSceneInfo,float ShadowFadeFraction)
```

AST · строки 320–343

```
322 Объявляет — bool bIsSpotLight = LightSceneInfo->Proxy->GetLightType() == LightType_Spot;
323 Объявляет — const bool bIsPointLight = LightSceneInfo->Proxy->GetLightType() == LightType_Point;
324 Объявляет — float TanOuterAngle = bIsSpotLight ? FMath::Tan(LightSceneInfo->Proxy->GetOuterConeAngle()) : 1.0f;
326 Если (LightSceneInfo->Proxy->GetLightType() == LightType_Rect)
329   Объявляет — FRectLightSceneProxy* RectLightProxy = (FRectLightSceneProxy*)LightSceneInfo->Proxy;
330   Если (RectLightProxy->LightFunctionConeAngleTangent > 0.0f)
332     Записывает в bIsSpotLight значение true
333     Записывает в TanOuterAngle значение RectLightProxy->LightFunctionConeAngleTangent
335   Иначе
337     Записывает в bIsSpotLight значение false
338     Записывает в TanOuterAngle значение 0.0f
342 Возвращает FVector4f(TanOuterAngle, ShadowFadeFraction, bIsSpotLight ? 1.0f : 0.0f, bIsPointLight ? 1.0f : 0.0f)
```

<a id="sym-1532522"></a>

## FStencilConeIndexBuffer::InitRHI

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 355 · function

```
void FStencilConeIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 355–404

```
357 Объявляет — TArray<uint16> Indices;
359 Вызывает Indices.Empty((NumSlices - 1) * NumSides * 12)
361 Цикл — for (int32 SliceIndex = 0; SliceIndex < NumSlices - 1; SliceIndex++)
363   Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
365     Объявляет — const int32 CurrentIndex = SliceIndex * NumSides + SideIndex % NumSides;
366     Объявляет — const int32 NextSideIndex = SliceIndex * NumSides + (SideIndex + 1) % NumSides;
367     Объявляет — const int32 NextSliceIndex = (SliceIndex + 1) * NumSides + SideIndex % NumSides;
368     Объявляет — const int32 NextSliceAndSideIndex = (SliceIndex + 1) * NumSides + (SideIndex + 1) % NumSides;
370     Вызывает Indices.Add(CurrentIndex)
371     Вызывает Indices.Add(NextSideIndex)
372     Вызывает Indices.Add(NextSliceIndex)
373     Вызывает Indices.Add(NextSliceIndex)
374     Вызывает Indices.Add(NextSideIndex)
375     Вызывает Indices.Add(NextSliceAndSideIndex)
380 Объявляет — const int32 CapIndexStart = NumSides * NumSlices;
382 Цикл — for (int32 SliceIndex = 0; SliceIndex < NumSlices - 1; SliceIndex++)
384   Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
386     Объявляет — const int32 CurrentIndex = SliceIndex * NumSides + SideIndex % NumSides + CapIndexStart;
387     Объявляет — const int32 NextSideIndex = SliceIndex * NumSides + (SideIndex + 1) % NumSides + CapIndexStart;
388     Объявляет — const int32 NextSliceIndex = (SliceIndex + 1) * NumSides + SideIndex % NumSides + CapIndexStart;
389     Объявляет — const int32 NextSliceAndSideIndex = (SliceIndex + 1) * NumSides + (SideIndex + 1) % NumSides + CapIndexStart;
391     Вызывает Indices.Add(CurrentIndex)
392     Вызывает Indices.Add(NextSliceIndex)
393     Вызывает Indices.Add(NextSideIndex)
394     Вызывает Indices.Add(NextSideIndex)
395     Вызывает Indices.Add(NextSliceIndex)
396     Вызывает Indices.Add(NextSliceAndSideIndex)
400 Записывает в NumIndices значение Indices.Num()
403 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FStencilConeIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
```

<a id="sym-1532523"></a>

## FStencilConeIndexBuffer::GetIndexCount

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 406 · function

```
int32 FStencilConeIndexBuffer::GetIndexCount() const
```

AST · строки 406–406

```
406 Возвращает NumIndices
```

<a id="sym-1532524"></a>

## FStencilConeVertexBuffer::InitRHI

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 426 · function

```
void FStencilConeVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 426–436

```
428 Объявляет — TArray<FVector4f> Verts;
429 Вызывает Verts.Empty(NumVerts)
430 Цикл — for (int32 s = 0; s < NumVerts; s++)
432   Вызывает Verts.Emplace(0, 0, 0, 0)
435 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FStencilConeVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Verts))
```

<a id="sym-1532525"></a>

## FStencilConeVertexBuffer::GetVertexCount

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 438 · function

```
int32 FStencilConeVertexBuffer::GetVertexCount() const
```

AST · строки 438–438

```
438 Возвращает NumVerts
```

<a id="sym-1532526"></a>

## FStencilingGeometryShaderParameters::Bind

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 444 · function

```
void FStencilingGeometryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 444–449

```
446 Вызывает StencilGeometryPosAndScale.Bind(ParameterMap, TEXT("StencilingGeometryPosAndScale"))
447 Вызывает StencilConeParameters.Bind(ParameterMap, TEXT("StencilingConeParameters"))
448 Вызывает StencilConeTransform.Bind(ParameterMap, TEXT("StencilingConeTransform"))
```

<a id="sym-1532527"></a>

## FStencilingGeometryShaderParameters::Set

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 451 · function

```
void FStencilingGeometryShaderParameters::Set(FRHIBatchedShaderParameters & BatchedParameters,const FVector4f & InStencilingGeometryPosAndScale) const
```

AST · строки 451–456

```
453 Объявляет — const FParameters P = GetParameters(InStencilingGeometryPosAndScale);
454 Вызывает SetShaderValue(BatchedParameters, StencilGeometryPosAndScale, P.StencilingGeometryPosAndScale)
455 Вызывает SetShaderValue(BatchedParameters, StencilConeParameters, P.StencilingConeParameters)
```

<a id="sym-1532528"></a>

## FStencilingGeometryShaderParameters::Set

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 458 · function

```
void FStencilingGeometryShaderParameters::Set(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FLightSceneInfo * LightSceneInfo) const
```

AST · строки 458–472

```
460 Объявляет — const FParameters P = GetParameters(View, LightSceneInfo);
461 Если (LightSceneInfo->Proxy->GetLightType() == LightType_Point || LightSceneInfo->Proxy->GetLightType() == LightType_Rect)
464   Вызывает SetShaderValue(BatchedParameters, StencilGeometryPosAndScale, P.StencilingGeometryPosAndScale)
465   Вызывает SetShaderValue(BatchedParameters, StencilConeParameters, P.StencilingConeParameters)
467 Иначе
467   Если (LightSceneInfo->Proxy->GetLightType() == LightType_Spot)
469     Вызывает SetShaderValue(BatchedParameters, StencilConeTransform, P.StencilingConeTransform)
470     Вызывает SetShaderValue(BatchedParameters, StencilConeParameters, P.StencilingConeParameters)
```

<a id="sym-1532529"></a>

## FStencilingGeometryShaderParameters::GetParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 474 · function

```
FStencilingGeometryShaderParameters::FParameters FStencilingGeometryShaderParameters::GetParameters(const FVector4f & InStencilingGeometryPosAndScale)
```

AST · строки 474–481

```
476 Объявляет — FParameters Out;
477 Записывает в Out.StencilingGeometryPosAndScale значение InStencilingGeometryPosAndScale
478 Записывает в Out.StencilingConeParameters значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
479 Записывает в Out.StencilingConeTransform значение FMatrix44f::Identity
480 Возвращает Out
```

<a id="sym-1532530"></a>

## FStencilingGeometryShaderParameters::GetParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 483 · function

```
FStencilingGeometryShaderParameters::FParameters FStencilingGeometryShaderParameters::GetParameters(const FSceneView & View,const FLightSceneInfo * LightSceneInfo)
```

AST · строки 483–506

```
485 Объявляет — FParameters Out;
486 Если (LightSceneInfo->Proxy->GetLightType() == LightType_Point || LightSceneInfo->Proxy->GetLightType() == LightType_Rect)
489   Вызывает StencilingGeometry::GStencilSphereVertexBuffer.CalcTransform(Out.StencilingGeometryPosAndScale, LightSceneInfo->Proxy->GetBoundingSphere(), View.ViewMatrices.GetPreViewTranslation())
490   Записывает в Out.StencilingConeParameters значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
491   Записывает в Out.StencilingConeTransform значение FMatrix44f::Identity
493 Иначе
493   Если (LightSceneInfo->Proxy->GetLightType() == LightType_Spot)
495     Объявляет — const FMatrix WorldToTranslatedWorld = FTranslationMatrix(View.ViewMatrices.GetPreViewTranslation());
496     Записывает в Out.StencilingGeometryPosAndScale значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
497     Записывает в Out.StencilingConeTransform значение FMatrix44f(LightSceneInfo->Proxy->GetLightToWorld() * WorldToTranslatedWorld)
498     Записывает в Out.StencilingConeParameters значение FVector4f( FStencilConeIndexBuffer::NumSides, FStencilConeIndexBuffer::NumSlices, LightSceneInfo->Proxy->GetOuterConeAngle(), LightSceneInfo->Proxy->GetRadius())
505 Возвращает Out
```

<a id="sym-1532531"></a>

## FDeferredLightVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 508 · function

```
bool FDeferredLightVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 508–517

```
510 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
511 Если (PermutationVector.Get<FRadialLight>())
513   Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) || IsMobileDeferredShadingEnabled(Parameters.Platform)
516 Возвращает true
```

<a id="sym-1532532"></a>

## FDeferredLightVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 519 · function

```
void FDeferredLightVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532533"></a>

## FDeferredLightVS::GetFullScreenRectParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 524 · function

```
FDrawFullScreenRectangleParameters FDeferredLightVS::GetFullScreenRectParameters(float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint InTargetSize,FIntPoint InTextureSize)
```

AST · строки 524–539

```
532 Объявляет — FDrawFullScreenRectangleParameters Out;
533 Записывает в Out.PosScaleBias значение FVector4f(SizeX, SizeY, X, Y)
534 Записывает в Out.UVScaleBias значение FVector4f(SizeU, SizeV, U, V)
535 Записывает в Out.InvTargetSizeAndTextureSize значение FVector4f( 1.0f / InTargetSize.X, 1.0f / InTargetSize.Y, 1.0f / InTextureSize.X, 1.0f / InTextureSize.Y)
538 Возвращает Out
```

<a id="sym-1532534"></a>

## FDeferredLightVS::GetParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 541 · function

```
FDeferredLightVS::FParameters FDeferredLightVS::GetParameters(const FViewInfo & View,float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint TargetSize,FIntPoint TextureSize,bool bBindViewUniform)
```

AST · строки 541–558

```
550 Объявляет — FParameters Out;
551 Если (bBindViewUniform)
553   Записывает в Out.View значение View.ViewUniformBuffer
555 Записывает в Out.Geometry значение FStencilingGeometryShaderParameters::GetParameters(FVector4f(0, 0, 0, 0))
556 Записывает в Out.FullScreenRect значение GetFullScreenRectParameters(X, Y, SizeX, SizeY, U, V, SizeU, SizeV, TargetSize, TextureSize)
557 Возвращает Out
```

<a id="sym-1532535"></a>

## FDeferredLightVS::GetParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 560 · function

```
FDeferredLightVS::FParameters FDeferredLightVS::GetParameters(const FViewInfo & View,bool bBindViewUniform)
```

AST · строки 560–577

```
562 Объявляет — FParameters Out;
563 Если (bBindViewUniform)
565   Записывает в Out.View значение View.ViewUniformBuffer
567 Записывает в Out.Geometry значение FStencilingGeometryShaderParameters::GetParameters(FVector4f(0, 0, 0, 0))
568 Записывает в Out.FullScreenRect значение GetFullScreenRectParameters( 0, 0, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Min.X, View.ViewRect.Min.Y, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Size(), View.GetSceneTexturesConfig().Extent)
576 Возвращает Out
```

<a id="sym-1532536"></a>

## FDeferredLightVS::GetParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 579 · function

```
FDeferredLightVS::FParameters FDeferredLightVS::GetParameters(const FViewInfo & View,const FSphere & LightBounds,bool bBindViewUniform)
```

AST · строки 579–592

```
581 Объявляет — FVector4f StencilingSpherePosAndScale;
582 Вызывает StencilingGeometry::GStencilSphereVertexBuffer.CalcTransform(StencilingSpherePosAndScale, LightBounds, View.ViewMatrices.GetPreViewTranslation())
584 Объявляет — FParameters Out;
585 Если (bBindViewUniform)
587   Записывает в Out.View значение View.ViewUniformBuffer
589 Записывает в Out.Geometry значение FStencilingGeometryShaderParameters::GetParameters((FVector4f)StencilingSpherePosAndScale)
590 Записывает в Out.FullScreenRect значение GetFullScreenRectParameters(0, 0, 0, 0, 0, 0, 0, 0, FIntPoint(1, 1), FIntPoint(1, 1))
591 Возвращает Out
```

<a id="sym-1532537"></a>

## FDeferredLightVS::GetParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 594 · function

```
FDeferredLightVS::FParameters FDeferredLightVS::GetParameters(const FViewInfo & View,const FLightSceneInfo * LightSceneInfo,bool bBindViewUniform)
```

AST · строки 594–604

```
596 Объявляет — FParameters Out;
597 Если (bBindViewUniform)
599   Записывает в Out.View значение View.ViewUniformBuffer
601 Записывает в Out.Geometry значение FStencilingGeometryShaderParameters::GetParameters(View, LightSceneInfo)
602 Записывает в Out.FullScreenRect значение GetFullScreenRectParameters(0, 0, 0, 0, 0, 0, 0, 0, FIntPoint(1, 1), FIntPoint(1, 1))
603 Возвращает Out
```

<a id="sym-1532538"></a>

## RenderLight

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 606 · prototype

```
void RenderLight(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const FMinimalSceneTextures & SceneTextures,const FLightSceneInfo * LightSceneInfo,FRDGTextureRef ScreenShadowMaskTexture,FRDGTextureRef LightingChannelsTexture,bool bRenderOverlap,bool bCloudShadow,const bool bCanLightUsesAtlasForUnbatchedLight=false,TRDGUniformBufferRef<FVirtualShadowMapUniformParameters> VirtualShadowMapUniformBuffer=nullptr,FRDGTextureRef ShadowMaskBits=nullptr,int32 VirtualShadowMapId=INDEX_NONE,ESubstrateTileType SubstrateTileType=ESubstrateTileType::ECount,bool bFirstPass=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2643](symbols-1533.md#sym-1532585)

<a id="sym-1532539"></a>

## GetShadowedBits

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 623 · function

```
uint32 GetShadowedBits(const FSceneView & View,const FLightSceneInfo & LightSceneInfo,bool bUseLightFunctionAtlas)
```

AST · строки 623–631

```
625 Объявляет — uint32 ShadowedBits = 0;
626 Объявляет — const bool bDynamicShadows = View.Family->EngineShowFlags.DynamicShadows && GetShadowQuality() > 0;
627 Объявляет — const bool bHasLightFunction = LightSceneInfo.Proxy->GetLightFunctionMaterial() != NULL && (!bUseLightFunctionAtlas || !LightSceneInfo.Proxy->HasValidLightFunctionAtlasSlot());
628 Записывает в ShadowedBits значение LightSceneInfo.Proxy->CastsStaticShadow() || bHasLightFunction ? 1 : 0
629 Обновляет ShadowedBits операцией |= с LightSceneInfo.Proxy->CastsDynamicShadow() && View.Family->EngineShowFlags.DynamicShadows ? 3 : 0
630 Возвращает ShadowedBits
```

<a id="sym-1532540"></a>

## GetDeferredLightParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 633 · function

```
FDeferredLightUniformStruct GetDeferredLightParameters(const FSceneView & View,const FLightSceneInfo & LightSceneInfo,bool bUseLightFunctionAtlas,uint32 LightFlags)
```

AST · строки 633–710

```
635 Объявляет — FDeferredLightUniformStruct Out;
637 Объявляет — FLightRenderParameters LightParameters;
638 Вызывает LightSceneInfo.Proxy->GetLightShaderParameters(LightParameters, LightFlags)
639 Вызывает LightParameters.MakeShaderParameters(View.ViewMatrices, View.GetLastEyeAdaptationExposure(), Out.LightParameters)
641 Объявляет — const bool bIsRayTracedLight = ShouldRenderRayTracingShadowsForLight(*View.Family, *LightSceneInfo.Proxy);
643 Объявляет — const FVector2D FadeParams = LightSceneInfo.Proxy->GetDirectionalLightDistanceFadeParameters(View.GetFeatureLevel(), !bIsRayTracedLight && LightSceneInfo.IsPrecomputedLightingValid(), View.MaxShadowCascades);
646 Записывает в Out.DistanceFadeMAD значение FVector2f(FadeParams.Y, -FadeParams.X * FadeParams.Y)
648 Объявляет — int32 ShadowMapChannel = LightSceneInfo.Proxy->GetShadowMapChannel();
650 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
652 Если (!bAllowStaticLighting)
654   Записывает в ShadowMapChannel значение INDEX_NONE
655   Записывает в Out.ShadowMapChannelMask значение FVector4f(0)
657 Иначе
659   Записывает в Out.ShadowMapChannelMask значение FVector4f( ShadowMapChannel == 0 ? 1 : 0, ShadowMapChannel == 1 ? 1 : 0, ShadowMapChannel == 2 ? 1 : 0, ShadowMapChannel == 3 ? 1 : 0)
666 Записывает в Out.ShadowedBits значение GetShadowedBits(View, LightSceneInfo, bUseLightFunctionAtlas)
667 Записывает в Out.VolumetricScatteringIntensity значение LightSceneInfo.Proxy->GetVolumetricScatteringIntensity()
669 Объявляет — static auto* ContactShadowsCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ContactShadows"));
671 Записывает в Out.ContactShadowLength значение 0
672 Записывает в Out.ContactShadowCastingIntensity значение 1.0f
673 Записывает в Out.ContactShadowNonCastingIntensity значение 0.0f
675 Если (ContactShadowsCVar && ContactShadowsCVar->GetValueOnRenderThread() != 0 && View.Family->EngineShowFlags.ContactShadows)
677   Объявляет — float ContactShadowLength;
678   Объявляет — bool bContactShadowLengthInWS;
679   Объявляет — float ContactShadowCastingIntensity;
680   Объявляет — float ContactShadowNonCastingIntensity;
681   Вызывает GetLightContactShadowParameters(LightSceneInfo.Proxy, ContactShadowLength, bContactShadowLengthInWS, ContactShadowCastingIntensity, ContactShadowNonCastingIntensity)
683   Записывает в Out.ContactShadowLength значение ContactShadowLength
685   Обновляет Out.ContactShadowLength операцией *= с bContactShadowLengthInWS ? -1.0f : 1.0f
686   Записывает в Out.ContactShadowCastingIntensity значение ContactShadowCastingIntensity
687   Записывает в Out.ContactShadowNonCastingIntensity значение ContactShadowNonCastingIntensity
691 Если (View.bIsReflectionCapture)
693   Обновляет Out.LightParameters.Color операцией *= с LightSceneInfo.Proxy->GetIndirectLightingScale()
696 Объявляет — const ELightComponentType LightType = (ELightComponentType)LightSceneInfo.Proxy->GetLightType();
697 Если ((LightType == LightType_Point || LightType == LightType_Spot || LightType == LightType_Rect) && View.IsPerspectiveProjection())
699   Обновляет Out.LightParameters.Color операцией *= с GetLightFadeFactor(View, LightSceneInfo.Proxy)
702 Записывает в Out.LightingChannelMask значение LightSceneInfo.Proxy->GetLightingChannelMask()
705 Если (LightSceneInfo.Proxy->IsInverseSquared())
707   Записывает в Out.LightParameters.FalloffExponent значение 0.0f
709 Возвращает Out
```

<a id="sym-1532541"></a>

## GetSimpleDeferredLightParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 712 · function

```
FDeferredLightUniformStruct GetSimpleDeferredLightParameters(const FSceneView & View,const FSimpleLightEntry & SimpleLight,const FVector & LightWorldPosition)
```

AST · строки 712–748

```
717 Объявляет — FDeferredLightUniformStruct Out;
718 Записывает в Out.ShadowMapChannelMask значение FVector4f(0, 0, 0, 0)
719 Записывает в Out.DistanceFadeMAD значение FVector2f(0, 0)
720 Записывает в Out.ContactShadowLength значение 0.0f
721 Записывает в Out.ContactShadowCastingIntensity значение 1.f
722 Записывает в Out.ContactShadowNonCastingIntensity значение 0.f
723 Записывает в Out.VolumetricScatteringIntensity значение SimpleLight.VolumetricScatteringIntensity
724 Записывает в Out.ShadowedBits значение 0
725 Записывает в Out.LightingChannelMask значение 0
727 Записывает в Out.LightParameters.TranslatedWorldPosition значение FVector3f(LightWorldPosition + View.ViewMatrices.GetPreViewTranslation())
728 Записывает в Out.LightParameters.InvRadius значение 1.0f / FMath::Max(SimpleLight.Radius, KINDA_SMALL_NUMBER)
729 Записывает в Out.LightParameters.Color значение (FVector3f)SimpleLight.Color * FLightRenderParameters::GetLightExposureScale(View.GetLastEyeAdaptationExposure(), SimpleLight.InverseExposureBlend)
730 Записывает в Out.LightParameters.FalloffExponent значение SimpleLight.Exponent
731 Записывает в Out.LightParameters.Direction значение FVector3f(1, 0, 0)
732 Записывает в Out.LightParameters.Tangent значение FVector3f(1, 0, 0)
733 Записывает в Out.LightParameters.SpotAngles значение FVector2f(-2, 1)
734 Записывает в Out.LightParameters.SpecularScale значение SimpleLight.SpecularScale
735 Записывает в Out.LightParameters.DiffuseScale значение SimpleLight.DiffuseScale
736 Записывает в Out.LightParameters.SourceRadius значение 0.0f
737 Записывает в Out.LightParameters.SoftSourceRadius значение 0.0f
738 Записывает в Out.LightParameters.SourceLength значение 0.0f
739 Записывает в Out.LightParameters.RectLightBarnCosAngle значение 0
740 Записывает в Out.LightParameters.RectLightBarnLength значение -2.0f
741 Записывает в Out.LightParameters.RectLightAtlasUVOffset значение FVector2f::ZeroVector
742 Записывает в Out.LightParameters.RectLightAtlasUVScale значение FVector2f::ZeroVector
743 Записывает в Out.LightParameters.RectLightAtlasMaxLevel значение FLightRenderParameters::GetRectLightAtlasInvalidMIPLevel()
744 Записывает в Out.LightParameters.IESAtlasIndex значение INDEX_NONE
745 Записывает в Out.LightParameters.LightFunctionAtlasLightIndex значение 0
746 Записывает в Out.LightParameters.bAffectsTranslucentLighting значение 0
747 Возвращает Out
```

<a id="sym-1532542"></a>

## GetSimpleDeferredLightParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 749 · function

```
FDeferredLightUniformStruct GetSimpleDeferredLightParameters(const FSceneView & View,const FSimpleLightEntry & SimpleLight,const FSimpleLightPerViewEntry & SimpleLightPerViewData)
```

Возвращает результат GetSimpleDeferredLightParameters с аргументами View, SimpleLight, SimpleLightPerViewData.Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–755

```
754 Возвращает GetSimpleDeferredLightParameters(View, SimpleLight, SimpleLightPerViewData.Position)
```

<a id="sym-1532543"></a>

## GetLightOcclusionType

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 757 · function

```
ELightOcclusionType GetLightOcclusionType(const FLightSceneProxy & Proxy,const FSceneViewFamily & ViewFamily)
```

AST · строки 757–771

```
759 Объявляет — bool bUseRaytracing = false;
760 Ветка препроцессора — #if RHI_RAYTRACING
761   Записывает в bUseRaytracing значение ShouldRenderRayTracingShadowsForLight(ViewFamily, Proxy)
763 Объявляет — EMegaLightsMode MegaLightsMode = MegaLights::GetMegaLightsMode(ViewFamily, Proxy.GetLightType(), Proxy.AllowMegaLights(), Proxy.GetMegaLightsShadowMethod());
765 Если (MegaLightsMode != EMegaLightsMode::Disabled)
767   Возвращает MegaLightsMode == EMegaLightsMode::EnabledVSM ? ELightOcclusionType::MegaLightsVSM : ELightOcclusionType::MegaLights
770 Возвращает bUseRaytracing ? ELightOcclusionType::Raytraced : ELightOcclusionType::Shadowmap
```

<a id="sym-1532544"></a>

## GetLightOcclusionType

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 773 · function

```
ELightOcclusionType GetLightOcclusionType(const FLightSceneInfoCompact & LightInfo,const FSceneViewFamily & ViewFamily)
```

AST · строки 773–787

```
775 Объявляет — bool bUseRaytracing = false;
776 Ветка препроцессора — #if RHI_RAYTRACING
777   Записывает в bUseRaytracing значение ShouldRenderRayTracingShadowsForLight(ViewFamily, LightInfo)
779 Объявляет — EMegaLightsMode MegaLightsMode = MegaLights::GetMegaLightsMode(ViewFamily, LightInfo.LightType, LightInfo.bAllowMegaLights, LightInfo.MegaLightsShadowMethod);
781 Если (MegaLightsMode != EMegaLightsMode::Disabled)
783   Возвращает MegaLightsMode == EMegaLightsMode::EnabledVSM ? ELightOcclusionType::MegaLightsVSM : ELightOcclusionType::MegaLights
786 Возвращает bUseRaytracing ? ELightOcclusionType::Raytraced : ELightOcclusionType::Shadowmap
```

<a id="sym-1532545"></a>

## __anon2b4cb14f0102

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 796 · function

```
__anon2b4cb14f0102(IConsoleVariable* CVar)
```

Лямбда AST · строки 796–804

```
795 Захват лямбды — []
797 Объявляет — bool bValue = CVar->GetInt() != 0;
798 Если (bValue)
800   Вызывает UE_LOGF(LogRenderer, Warning, "r.LightMaxDrawDistanceScale.UseLegacyFadeBehavior_WillBeRemoved can produce undesirable light fading behavior." "This variable is deprecated and will be removed in a future version.")
```

<a id="sym-1532546"></a>

## GetLightFadeFactor

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 809 · function

```
float GetLightFadeFactor(const FSceneView & View,const FLightSceneProxy * Proxy)
```

AST · строки 809–831

```
812 Объявляет — FSphere Bounds = Proxy->GetBoundingSphere();
814 Объявляет — const float DistanceSquared = (Bounds.Center - View.ViewMatrices.GetViewOrigin()).SizeSquared();
815 Объявляет — extern float GMinScreenRadiusForLights;
816 Объявляет — float SizeFade = FMath::Square(FMath::Min(0.0002f, GMinScreenRadiusForLights / Bounds.W) * View.LODDistanceFactor) * DistanceSquared;
817 Записывает в SizeFade значение FMath::Clamp(6.0f - 6.0f * SizeFade, 0.0f, 1.0f)
819 Объявляет — extern float GLightMaxDrawDistanceScale;
820 Объявляет — float ProxyMaxDist = Proxy->GetMaxDrawDistance();
821 Объявляет — float ScaledMaxDist = ProxyMaxDist * GLightMaxDrawDistanceScale;
822 Объявляет — float Range = FMath::Max(0.001f, Proxy->GetFadeRange() * GLightMaxDrawDistanceScale);
824 Если (CVarLightMaxDrawDistanceScaleLegacyFade.GetValueOnRenderThread())
826   Записывает в Range значение Proxy->GetFadeRange()
828 Объявляет — float DistanceFade = ProxyMaxDist > 0.0f ? (ScaledMaxDist - FMath::Sqrt(DistanceSquared)) / Range : 1.0f;
829 Записывает в DistanceFade значение FMath::Clamp(DistanceFade, 0.0f, 1.0f)
830 Возвращает SizeFade * DistanceFade
```

<a id="sym-1532547"></a>

## StencilingGeometry::DrawSphere

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 833 · function

```
void StencilingGeometry::DrawSphere(FRHICommandList & RHICmdList,uint32 InstanceCount)
```

AST · строки 833–839

```
835 Вызывает RHICmdList.SetStreamSource(0, StencilingGeometry::GStencilSphereVertexBuffer.VertexBufferRHI, 0)
836 Вызывает RHICmdList.DrawIndexedPrimitive(StencilingGeometry::GStencilSphereIndexBuffer.IndexBufferRHI, 0, 0, StencilingGeometry::GStencilSphereVertexBuffer.GetVertexCount(), 0, StencilingGeometry::GStencilSphereIndexBuffer.GetIndexCount() / 3, InstanceCount)
```

<a id="sym-1532548"></a>

## StencilingGeometry::DrawSphere

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 841 · function

```
void StencilingGeometry::DrawSphere(FRHICommandList & RHICmdList)
```

Передаёт управление DrawSphere с аргументами RHICmdList, 1. Сам вызов записан как отдельная инструкция.

AST · строки 841–844

```
843 Вызывает DrawSphere(RHICmdList, 1)
```

<a id="sym-1532549"></a>

## StencilingGeometry::DrawVectorSphere

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 846 · function

```
void StencilingGeometry::DrawVectorSphere(FRHICommandList & RHICmdList)
```

AST · строки 846–852

```
848 Вызывает RHICmdList.SetStreamSource(0, StencilingGeometry::GStencilSphereVectorBuffer.VertexBufferRHI, 0)
849 Вызывает RHICmdList.DrawIndexedPrimitive(StencilingGeometry::GStencilSphereIndexBuffer.IndexBufferRHI, 0, 0, StencilingGeometry::GStencilSphereVectorBuffer.GetVertexCount(), 0, StencilingGeometry::GStencilSphereIndexBuffer.GetIndexCount() / 3, 1)
```

<a id="sym-1532550"></a>

## StencilingGeometry::DrawCone

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 854 · function

```
void StencilingGeometry::DrawCone(FRHICommandList & RHICmdList)
```

AST · строки 854–861

```
857 Вызывает RHICmdList.SetStreamSource(0, GStencilConeVertexBuffer.VertexBufferRHI, 0)
859 Вызывает RHICmdList.DrawIndexedPrimitive(GStencilConeIndexBuffer.IndexBufferRHI, 0, 0, FStencilConeIndexBuffer::NumVerts, 0, GStencilConeIndexBuffer.GetIndexCount() / 3, 1)
```

<a id="sym-1532551"></a>

## FDeferredLightHairVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 878 · prototype

```
FDeferredLightHairVS::DECLARE_SHADER_TYPE(FDeferredLightHairVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1532552"></a>

## FDeferredLightHairVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 879 · prototype

```
FDeferredLightHairVS::SHADER_USE_PARAMETER_STRUCT(FDeferredLightHairVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532553"></a>

## FDeferredLightHairVS::SHADER_PARAMETER_RDG_UNIFORM_BUFFER

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 882 · function

```
FParameters, FDeferredLightHairVS::SHADER_PARAMETER_RDG_UNIFORM_BUFFER(FHairStrandsViewUniformParameters,HairStrands)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 882–888

```
887 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532554"></a>

## FDeferredLightHairVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 890 · function

```
void FDeferredLightHairVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 890–894

```
892 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
893 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_HAIR"), 1)
```

<a id="sym-1532555"></a>

## FDeferredLightPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 912 · prototype

```
FDeferredLightPS::DECLARE_SHADER_TYPE(FDeferredLightPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1532556"></a>

## FDeferredLightPS::SHADER_PARAMETER_RDG_UNIFORM_BUFFER

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 948 · function

```
FParameters, FDeferredLightPS::SHADER_PARAMETER_RDG_UNIFORM_BUFFER(FSceneTextureUniformParameters,SceneTextures)
```

Возвращает результат IsHairStrandsSupported с аргументами EHairStrandsShaderType::All, InPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 948–980

```
979 Возвращает IsHairStrandsSupported(EHairStrandsShaderType::All, InPlatform)
```

<a id="sym-1532557"></a>

## FDeferredLightPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 982 · function

```
bool FDeferredLightPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 982–1124

```
984 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
987 Если (PermutationVector.Get< FVisualizeCullingDim >() && ( PermutationVector.Get< FSourceTextureDim >() || PermutationVector.Get< FIESProfileDim >() || PermutationVector.Get< FLightFunctionAtlasDim >() || PermutationVector.Get< FTransmissionDim >() || PermutationVector.Get< FHairLighting >() || PermutationVector.Get< FHairComplexTransmittance >() || PermutationVector.Get< FAtmosphereTransmittance >() || PermutationVector.Get< FCloudTransmittance >() || PermutationVector.Get< FAnistropicMaterials >() || PermutationVector.Get< FVirtualShadowMapMask >() || PermutationVector.Get< FUbershader >()))
1000   Возвращает false
1004 Если (PermutationVector.Get< FUbershader >())
1006   Объявляет — const ESubstrateTileType UberShaderTileType = Substrate::IsSubstrateEnabled() ? (Substrate::ShouldCompileSubstrateTileTypePermutations(ESubstrateTileType::EComplexSpecial, Parameters.Platform) ? ESubstrateTileType::EComplexSpecial : ESubstrateTileType::EComplex) : ESubstrateTileType::ESimple;
1007   Если (PermutationVector.Get< FSourceTextureDim >() && PermutationVector.Get< FIESProfileDim >() && PermutationVector.Get< FLightFunctionAtlasDim >() && PermutationVector.Get< FLightingChannelsDim >() && PermutationVector.Get< FTransmissionDim >() && PermutationVector.Get< FHairComplexTransmittance >() && PermutationVector.Get< FAtmosphereTransmittance >() && PermutationVector.Get< FCloudTransmittance >() && PermutationVector.Get< FAnistropicMaterials >() && PermutationVector.Get< FVirtualShadowMapMask >() && PermutationVector.Get< Substrate::FSubstrateTileType >() == UberShaderTileType)
1019     Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
1021   Иначе
1023     Возвращает false
1027 Если (PermutationVector.Get< FSourceShapeDim >() == ELightSourceShape::Directional && PermutationVector.Get< FIESProfileDim >())
1029   Возвращает false
1032 Если (PermutationVector.Get< FSourceShapeDim >() != ELightSourceShape::Directional && (PermutationVector.Get<FAtmosphereTransmittance>() || PermutationVector.Get<FCloudTransmittance>()))
1034   Возвращает false
1038 Если (PermutationVector.Get< FSourceShapeDim >() == ELightSourceShape::Directional && PermutationVector.Get< FVirtualShadowMapMask >())
1040   Возвращает false
1043 Если ( PermutationVector.Get< FSourceShapeDim >() != ELightSourceShape::Rect && PermutationVector.Get< FSourceTextureDim >())
1045   Возвращает false
1048 Если (PermutationVector.Get< FHairLighting >() && PermutationVector.Get< FTransmissionDim >())
1050   Возвращает false
1054 Если (Substrate::IsSubstrateEnabled())
1056   Если (!PermutationVector.Get<FDeferredLightPS::FHairComplexTransmittance>() && !PermutationVector.Get< FVisualizeCullingDim >())
1058     Возвращает false
1061 Иначе
1064   Если (PermutationVector.Get<FHairLighting>() == 1 && !PermutationVector.Get<FDeferredLightPS::FHairComplexTransmittance>())
1066     Возвращает false
1069   Если (PermutationVector.Get<FHairLighting>() == 0 && PermutationVector.Get<FDeferredLightPS::FHairComplexTransmittance>() && !SupportsHairComplexTransmittance(Parameters.Platform))
1071     Возвращает false
1075 Если (Substrate::IsSubstrateEnabled() && PermutationVector.Get<FHairLighting>() == 1 && PermutationVector.Get<Substrate::FSubstrateTileType>() != ESubstrateTileType::EComplex)
1077   Возвращает false
1080 Если (PermutationVector.Get<FDeferredLightPS::FAnistropicMaterials>())
1083   Если (PermutationVector.Get<FSourceShapeDim>() == ELightSourceShape::Rect || PermutationVector.Get<FSourceTextureDim>())
1085     Возвращает false
1089   Если (PermutationVector.Get<FHairLighting>() == 1)
1091     Возвращает false
1094   Если (!FDataDrivenShaderPlatformInfo::GetSupportsAnisotropicMaterials(Parameters.Platform))
1096     Возвращает false
1100 Если (!DoesPlatformSupportVirtualShadowMaps(Parameters.Platform) && PermutationVector.Get<FVirtualShadowMapMask>() != 0)
1102   Возвращает false
1105 Если (!Substrate::ShouldCompileSubstrateTileTypePermutations(PermutationVector.Get<Substrate::FSubstrateTileType>(), Parameters.Platform))
1107   Возвращает false
1111 Если (Substrate::IsSubstrateEnabled() && PermutationVector.Get<Substrate::FSubstrateTileType>() < ESubstrateTileType::EComplex && PermutationVector.Get<FAnistropicMaterials>() == 1)
1114   Возвращает false
1118 Если (Substrate::IsSubstrateEnabled() && Substrate::IsSubstrateBlendableGBufferEnabled(Parameters.Platform) && PermutationVector.Get<Substrate::FSubstrateTileType>() == ESubstrateTileType::EComplexSpecial)
1120   Возвращает false
1123 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532558"></a>

## FDeferredLightPS::RemapPermutation

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1126 · function

```
FPermutationDomain FDeferredLightPS::RemapPermutation(FPermutationDomain PermutationVector,EShaderPlatform Platform)
```

AST · строки 1126–1180

```
1129 Если (PermutationVector.Get< FVisualizeCullingDim >())
1131   Вызывает PermutationVector.Set< FSourceTextureDim >(false)
1132   Вызывает PermutationVector.Set< FIESProfileDim >(false)
1133   Вызывает PermutationVector.Set< FLightFunctionAtlasDim >(false)
1134   Вызывает PermutationVector.Set< FTransmissionDim >(false)
1135   Вызывает PermutationVector.Set< FHairLighting >(false)
1136   Вызывает PermutationVector.Set< FAtmosphereTransmittance >(false)
1137   Вызывает PermutationVector.Set< FCloudTransmittance >(false)
1138   Вызывает PermutationVector.Set< FAnistropicMaterials >(false)
1139   Вызывает PermutationVector.Set< FVirtualShadowMapMask >(false)
1140   Вызывает PermutationVector.Set< FHairComplexTransmittance >(false)
1141   Вызывает PermutationVector.Set< FUbershader >(false)
1144 Если (Substrate::IsSubstrateEnabled())
1147   Если (PermutationVector.Get<Substrate::FSubstrateTileType>() < ESubstrateTileType::EComplex)
1149     Вызывает PermutationVector.Set<FAnistropicMaterials>(false)
1153   Если (!PermutationVector.Get<FVisualizeCullingDim>())
1155     Вызывает PermutationVector.Set<FHairComplexTransmittance>(true)
1159 Если (PermutationVector.Get< FUbershader>())
1161   Объявляет — const ESubstrateTileType UberShaderTileType = Substrate::IsSubstrateEnabled() ? (Substrate::ShouldCompileSubstrateTileTypePermutations(ESubstrateTileType::EComplexSpecial, Platform) ? ESubstrateTileType::EComplexSpecial : ESubstrateTileType::EComplex) : ESubstrateTileType::ESimple;
1166   Вызывает PermutationVector.Set< FSourceTextureDim >(true)
1167   Вызывает PermutationVector.Set< FIESProfileDim >(true)
1168   Вызывает PermutationVector.Set< FLightFunctionAtlasDim >(true)
1169   Вызывает PermutationVector.Set< FLightingChannelsDim >(true)
1170   Вызывает PermutationVector.Set< FTransmissionDim >(true)
1171   Вызывает PermutationVector.Set< FHairComplexTransmittance >(true)
1172   Вызывает PermutationVector.Set< FAtmosphereTransmittance >(true)
1173   Вызывает PermutationVector.Set< FCloudTransmittance >(true)
1174   Вызывает PermutationVector.Set< FAnistropicMaterials >(true)
1175   Вызывает PermutationVector.Set< FVirtualShadowMapMask >(true)
1176   Вызывает PermutationVector.Set< Substrate::FSubstrateTileType >(UberShaderTileType)
1179 Возвращает PermutationVector
```

<a id="sym-1532559"></a>

## FDeferredLightPS::ShouldPrecachePermutation

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1182 · function

```
EShaderPermutationPrecacheRequest FDeferredLightPS::ShouldPrecachePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1182–1195

```
1184 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
1185 Если (PermutationVector.Get<FVisualizeCullingDim>())
1187   Возвращает EShaderPermutationPrecacheRequest::NotPrecached
1190 Если (!PermutationVector.Get<FUbershader>())
1192   Возвращает EShaderPermutationPrecacheRequest::NotPrecached
1194 Возвращает FGlobalShader::ShouldPrecachePermutation(Parameters)
```

<a id="sym-1532560"></a>

## FDeferredLightPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1197 · function

```
void FDeferredLightPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1197–1215

```
1199 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
1201 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1202 Если (PermutationVector.Get< FVirtualShadowMapMask >() != 0)
1204   Вызывает FVirtualShadowMapArray::SetShaderDefines(OutEnvironment)
1205   Вызывает FForwardLightingParameters::ModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
1208 Вызывает OutEnvironment.SetDefine(TEXT("SSS_SUPPORT_SEPARATED_SUBSURFACE_DIFFUSE"), PlatformSupportsSeparatedSubsurfaceDiffuse(Parameters.Platform) ? 1 : 0)
1211 Если (Substrate::IsSubstrateEnabled() && FDataDrivenShaderPlatformInfo::GetSupportsDxc(Parameters.Platform))
1213   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-1532561"></a>

## FDeferredLightPS::GetOverrideJobPriority

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1217 · function

```
EShaderCompileJobPriority FDeferredLightPS::GetOverrideJobPriority()
```

AST · строки 1217–1221

```
1220 Возвращает EShaderCompileJobPriority::ExtraHigh
```

<a id="sym-1532562"></a>

## FDeferredLightPS::SetParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1223 · function

```
void FDeferredLightPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FDeferredLightUniformStruct & DeferredLightUniformsValue)
```

AST · строки 1223–1226

```
1225 Вызывает SetUniformBufferParameterImmediate(BatchedParameters, GetUniformBufferParameter<FDeferredLightUniformStruct>(), DeferredLightUniformsValue)
```

<a id="sym-1532563"></a>

## FDeferredLightApplyToonDiffusePS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1234 · prototype

```
FDeferredLightApplyToonDiffusePS::DECLARE_SHADER_TYPE(FDeferredLightApplyToonDiffusePS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1532564"></a>

## FDeferredLightApplyToonDiffusePS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1250 · function

```
bool FDeferredLightApplyToonDiffusePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1250–1253

```
1252 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532565"></a>

## FDeferredLightApplyToonDiffusePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1255 · function

```
void FDeferredLightApplyToonDiffusePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1255–1259

```
1257 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1258 Вызывает OutEnvironment.SetDefine(TEXT("USE_HAIR_LIGHTING"), -1)
```

<a id="sym-1532566"></a>

## FDeferredLightOverlapPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1267 · prototype

```
FDeferredLightOverlapPS::DECLARE_SHADER_TYPE(FDeferredLightOverlapPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1532567"></a>

## FDeferredLightOverlapPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1283 · function

```
bool FDeferredLightOverlapPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1283–1286

```
1285 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532568"></a>

## FDeferredLightOverlapPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1288 · function

```
void FDeferredLightOverlapPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 1288–1291

```
1290 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1532569"></a>

## FSceneRenderer::GatherSimpleLights

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1297 · function

```
void FSceneRenderer::GatherSimpleLights(const FSceneViewFamily & ViewFamily,const TArray<FViewInfo> & Views,FSimpleLightArray & SimpleLights)
```

AST · строки 1297–1320

```
1299 Объявляет — TArray<const FPrimitiveSceneInfo*, SceneRenderingAllocator> PrimitivesWithSimpleLights;
1302 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1304   Объявляет — const FViewInfo& View = Views[ViewIndex];
1305   Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < View.VisibleDynamicPrimitivesWithSimpleLights.Num(); PrimitiveIndex++)
1307     Объявляет — const FPrimitiveSceneInfo* PrimitiveSceneInfo = View.VisibleDynamicPrimitivesWithSimpleLights[PrimitiveIndex];
1310     Вызывает PrimitivesWithSimpleLights.AddUnique(PrimitiveSceneInfo)
1315 Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < PrimitivesWithSimpleLights.Num(); PrimitiveIndex++)
1317   Объявляет — const FPrimitiveSceneInfo* Primitive = PrimitivesWithSimpleLights[PrimitiveIndex];
1318   Вызывает Primitive->Proxy->GatherSimpleLights(ViewFamily, SimpleLights)
```

<a id="sym-1532570"></a>

## FSceneRenderer::GetLightNameForDrawEvent

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1323 · function

```
void FSceneRenderer::GetLightNameForDrawEvent(const FLightSceneProxy * LightProxy,FString & LightNameWithLevel)
```

AST · строки 1323–1341

```
1325 Ветка препроцессора — #if WANTS_DRAW_MESH_EVENTS
1326   Если (GetEmitDrawEvents())
1328     Объявляет — FString FullLevelName = LightProxy->GetLevelName().ToString();
1329     Объявляет — const int32 LastSlashIndex = FullLevelName.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
1331     Если (LastSlashIndex != INDEX_NONE)
1335       Вызывает FullLevelName.MidInline(LastSlashIndex + 1, FullLevelName.Len() - (LastSlashIndex + 1), EAllowShrinking::No)
1338     Записывает в LightNameWithLevel значение FullLevelName + TEXT(".") + LightProxy->GetOwnerNameOrLabel()
```

<a id="sym-1532571"></a>

## GetShadowQuality

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1343 · prototype

```
uint32 GetShadowQuality()
```

Реализация для этой записи пока не установлена.

<a id="sym-1532572"></a>

## LightRequiresDenoiser

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1345 · function

```
bool LightRequiresDenoiser(const FLightSceneInfo & LightSceneInfo)
```

AST · строки 1345–1365

```
1347 Объявляет — ELightComponentType LightType = ELightComponentType(LightSceneInfo.Proxy->GetLightType());
1348 Если (LightType == LightType_Directional)
1350   Возвращает LightSceneInfo.Proxy->GetLightSourceAngle() > 0
1352 Иначе
1352   Если (LightType == LightType_Point || LightType == LightType_Spot)
1354     Возвращает LightSceneInfo.Proxy->GetSourceRadius() > 0
1356   Иначе
1356     Если (LightType == LightType_Rect)
1358       Возвращает true
1360     Иначе
1362       Вызывает check(0)
1364 Возвращает false
```

<a id="sym-1532573"></a>

## FSceneRenderer::AllowSimpleLights

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1367 · function

```
bool FSceneRenderer::AllowSimpleLights() const
```

Результат определяет оператор == для левого операнда bAllowSimpleLights и правого операнда 1.

AST · строки 1367–1370

```
1369 Возвращает bAllowSimpleLights == 1
```

<a id="sym-1532574"></a>

## CanLightUsesAtlasForUnbatchedLight

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1372 · function

```
bool CanLightUsesAtlasForUnbatchedLight(ERHIFeatureLevel::Type FeatureLevel,const FLightSceneProxy * Proxy)
```

AST · строки 1372–1392

```
1374 Если (!Proxy)
1376   Возвращает false
1383 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = Proxy->GetLightFunctionMaterial();
1384 Если (MaterialRenderProxy)
1386   Объявляет — const FMaterial& LFMaterial = Proxy->GetLightFunctionMaterial()->GetIncompleteMaterialWithFallback(FeatureLevel);
1388   Возвращает LFMaterial.MaterialIsLightFunctionAtlasCompatible_RenderThread()
1391 Возвращает false
```

<a id="sym-1532575"></a>

## FSceneRenderer::UpdateLightFunctionAtlasTaskFunction

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1394 · function

```
void FSceneRenderer::UpdateLightFunctionAtlasTaskFunction()
```

AST · строки 1394–1407

```
1396 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateLightFunctionAtlas)
1397 Вызывает SCOPED_NAMED_EVENT_TEXT("UpdateLightFunctionAtlas", FColor::Yellow)
1399 Перебор — for (const FLightSceneInfoCompact& LightSceneInfoCompact : Scene->Lights)
1402   Вызывает LightFunctionAtlas.UpdateRegisterLightSceneInfo(LightSceneInfoCompact.LightSceneInfo)
1406 Вызывает LightFunctionAtlas.UpdateLightFunctionAtlas(Views)
```

<a id="sym-1532576"></a>

## FSceneRenderer::GatherAndSortLights

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1409 · function

```
void FSceneRenderer::GatherAndSortLights(FSortedLightSetSceneInfo & OutSortedLights,bool bShadowedLightsInClustered)
```

AST с фрагментами · строки 1409–1623

```
1411 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherAndSortLights)
1413 Если (AllowSimpleLights())
1415   Вызывает GatherSimpleLights(ViewFamily, Views, OutSortedLights.SimpleLights)
1417 Объявляет — FSimpleLightArray& SimpleLights = OutSortedLights.SimpleLights;
1418 Объявляет — TArray<FSortedLightSceneInfo, SceneRenderingAllocator>& SortedLights = OutSortedLights.SortedLights;
1421 Вызывает SortedLights.Empty(Scene->Lights.Num() + SimpleLights.InstanceData.Num())
1423 Объявляет — bool bAnyViewbUsesLightingChannels = false;
1425 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1427   Если (Views[ViewIndex].bUsesLightingChannels)
1429     Записывает в bAnyViewbUsesLightingChannels значение true
1433 Объявляет — const bool bUseLightFunctionAtlas = LightFunctionAtlas::IsEnabled(*Scene, ELightFunctionAtlasSystem::DeferredLighting);
1434 Объявляет — bool bDynamicShadows = ViewFamily.EngineShowFlags.DynamicShadows && GetShadowQuality() > 0;
1436 Ветка препроцессора — #if ENABLE_DEBUG_DISCARD_PROP
1437   Объявляет — int32 Total = Scene->Lights.Num() + SimpleLights.InstanceData.Num();
1438   Объявляет — int32 NumToKeep = int32(float(Total) * (1.0f - GDebugLightDiscardProp));
1439   Объявляет — const float DebugDiscardStride = float(NumToKeep) / float(Total);
1440   Объявляет — float DebugDiscardCounter = 0.0f;
1443 Перебор — for (const FLightSceneInfoCompact& LightSceneInfoCompact : Scene->Lights)
1445   Объявляет — const FLightSceneInfo* const LightSceneInfo = LightSceneInfoCompact.LightSceneInfo;
1447   Ветка препроцессора — #if ENABLE_DEBUG_DISCARD_PROP
1449     Объявляет — int32 PrevCounter = int32(DebugDiscardCounter);
1450     Обновляет DebugDiscardCounter операцией += с DebugDiscardStride
1451     Если (PrevCounter >= int32(DebugDiscardCounter))
1453       Переходит к следующей итерации — continue;
1458   Если (LightSceneInfo->ShouldRenderLightViewIndependent() // Reflection override skips direct specular because it tends to be blindingly bright with a perfectly smooth surface && !ViewFamily.EngineShowFlags.ReflectionOverride)
1463     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1465       Если (LightSceneInfo->ShouldRenderLight(Views[ViewIndex]))
1467         Объявляет — FSortedLightSceneInfo* SortedLightInfo = new(SortedLights) FSortedLightSceneInfo(LightSceneInfo);
1470         Записывает в SortedLightInfo->SortKey.Fields.LightType значение LightSceneInfoCompact.LightType
1471         Записывает в SortedLightInfo->SortKey.Fields.bIESProfile значение ViewFamily.EngineShowFlags.TexturedLightProfiles && (LightSceneInfo->Proxy->GetIESTextureResource() != 0)
1472         Записывает в SortedLightInfo->SortKey.Fields.bShadowed значение bDynamicShadows && CheckForProjectedShadows(LightSceneInfo)
1473         Записывает в SortedLightInfo->SortKey.Fields.bLightFunction значение ViewFamily.EngineShowFlags.LightFunctions && CheckForLightFunction(LightSceneInfo)
1474         Записывает в SortedLightInfo->SortKey.Fields.bUsesLightingChannels значение LightSceneInfo->Proxy->GetLightingChannelMask() != GetDefaultLightingChannelMask()
1477         Записывает в SortedLightInfo->bIsCompatibleWithLightFunctionAtlas значение CanLightUsesAtlasForUnbatchedLight(FeatureLevel, LightSceneInfo->Proxy)
1480         Записывает в SortedLightInfo->SortKey.Fields.bIsNotSimpleLight значение 1
1483         Объявляет — const bool bHandledByMegaLights = MegaLights::GetMegaLightsMode(ViewFamily, LightSceneInfoCompact.LightType, LightSceneInfoCompact.bAllowMegaLights, LightSceneInfoCompact.MegaLightsShadowMethod) != EMegaLightsMode::Disabled;
1485         Объявляет — const bool bCastsFirstPersonSelfShadow = LightCastsFirstPersonSelfShadow(*LightSceneInfo);
1493         Объявляет — const bool bClusteredDeferredSupported = (!SortedLightInfo->SortKey.Fields.bShadowed || bShadowedLightsInClustered) && (!SortedLightInfo->SortKey.Fields.bLightFunction || (bUseLightFunctionAtlas && SortedLightInfo->bIsCompatibleWithLightFunctionAtlas)) // If not compatible with the LightFunctionAtlas, light with light function materials must go the unbatched route. && LightSceneInfoCompact.LightType != LightType_Directional && LightSceneInfo->Proxy->GetContactShadowLength() == 0 && !bCastsFirstPersonSelfShadow && !bHandledByMegaLights;
1502         Если (SortedLightInfo->SortKey.Fields.LightType == LightType_Rect)
1502           Записывает в OutSortedLights.bHasRectLights значение true
1503         Если (SortedLightInfo->SortKey.Fields.bUsesLightingChannels)
1503           Записывает в OutSortedLights.bHasLightChannels значение true
1504         Если (SortedLightInfo->SortKey.Fields.bLightFunction)
1504           Записывает в OutSortedLights.bHasLightFunctions значение true
1505         Если (bCastsFirstPersonSelfShadow)
1505           Записывает в OutSortedLights.bHasFirstPersonSelfShadowLights значение true
1507         Записывает в SortedLightInfo->SortKey.Fields.bClusteredDeferredNotSupported значение !bClusteredDeferredSupported
1509         Если (bHandledByMegaLights)
1511           Записывает в SortedLightInfo->SortKey.Fields.LightSceneId значение LightSceneInfo->Id.GetIndex() & LIGHT_ID_MASK
1512           Записывает в SortedLightInfo->SortKey.Fields.bHandledByMegaLights значение true
1515         Выходит из ближайшего цикла или switch — break;
1521 Цикл — for (int32 SimpleLightIndex = 0; SimpleLightIndex < SimpleLights.InstanceData.Num(); SimpleLightIndex++)
1523   Ветка препроцессора — #if ENABLE_DEBUG_DISCARD_PROP
1525     Объявляет — int32 PrevCounter = int32(DebugDiscardCounter);
1526     Обновляет DebugDiscardCounter операцией += с DebugDiscardStride
1527     Если (PrevCounter >= int32(DebugDiscardCounter))
1529       Переходит к следующей итерации — continue;
1534   Объявляет — const int32 MegaLightsSimpleLightMode = CVarMegaLightsSimpleLightMode.GetValueOnRenderThread();
1535   Объявляет — const bool bLightAllowsMegaLights = MegaLightsSimpleLightMode != 0 && (MegaLightsSimpleLightMode == 2 || SimpleLights.InstanceData[SimpleLightIndex].bAllowMegaLights);
1536   Объявляет — const bool bHandledByMegaLights = MegaLights::GetMegaLightsMode(ViewFamily, LightType_Point, bLightAllowsMegaLights, EMegaLightsShadowMethod::Default) != EMegaLightsMode::Disabled;
1538   Объявляет — FSortedLightSceneInfo* SortedLightInfo = new(SortedLights) FSortedLightSceneInfo(SimpleLightIndex);
1539   Записывает в SortedLightInfo->SortKey.Fields.LightType значение LightType_Point
1540   Записывает в SortedLightInfo->SortKey.Fields.bShadowed значение 0
1541   Записывает в SortedLightInfo->SortKey.Fields.bLightFunction значение 0
1542   Записывает в SortedLightInfo->SortKey.Fields.bUsesLightingChannels значение 0
1545   Записывает в SortedLightInfo->SortKey.Fields.bIsNotSimpleLight значение 0
1548   Записывает в SortedLightInfo->SortKey.Fields.bClusteredDeferredNotSupported значение bHandledByMegaLights
1549   Записывает в SortedLightInfo->SortKey.Fields.bHandledByMegaLights значение bHandledByMegaLights
1553 Операция — struct FCompareFSortedLightSceneInfo { FORCEINLINE bool operator()( const FSortedLightSceneInfo& A, const FSortedLightSceneInfo& B ) const { return A.SortKey.Packed < B.SortKey.Packed; } }
1560 Вызывает SortedLights.Sort( FCompareFSortedLightSceneInfo() )
1563 Записывает в OutSortedLights.SimpleLightsEnd значение SortedLights.Num()
1564 Записывает в OutSortedLights.ClusteredSupportedEnd значение SortedLights.Num()
1565 Записывает в OutSortedLights.UnbatchedLightStart значение SortedLights.Num()
1566 Записывает в OutSortedLights.MegaLightsLightStart значение SortedLights.Num()
1567 Записывает в OutSortedLights.MegaLightsSimpleLightsEnd значение SortedLights.Num()
1570 Цикл — for (int32 LightIndex = 0; LightIndex < SortedLights.Num(); LightIndex++)
1572   Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLights[LightIndex];
1573   Объявляет — const bool bDrawShadows = SortedLightInfo.SortKey.Fields.bShadowed;
1574   Объявляет — const bool bLightingChannels = bAnyViewbUsesLightingChannels && SortedLightInfo.SortKey.Fields.bUsesLightingChannels;
1579   Объявляет — const bool bDrawLightFunction = SortedLightInfo.SortKey.Fields.bLightFunction && (!bUseLightFunctionAtlas || !SortedLightInfo.bIsCompatibleWithLightFunctionAtlas);
1581   Если (SortedLightInfo.SortKey.Fields.bHandledByMegaLights && OutSortedLights.MegaLightsLightStart == SortedLights.Num())
1584     Записывает в OutSortedLights.MegaLightsLightStart значение LightIndex
1587   Если (SortedLightInfo.SortKey.Fields.bHandledByMegaLights && SortedLightInfo.SortKey.Fields.bIsNotSimpleLight && OutSortedLights.MegaLightsSimpleLightsEnd == SortedLights.Num())
1590     Записывает в OutSortedLights.MegaLightsSimpleLightsEnd значение LightIndex
1593   Если ((SortedLightInfo.SortKey.Fields.bIsNotSimpleLight || SortedLightInfo.SortKey.Fields.bHandledByMegaLights) && OutSortedLights.SimpleLightsEnd == SortedLights.Num())
1596     Записывает в OutSortedLights.SimpleLightsEnd значение LightIndex
1599   Если (SortedLightInfo.SortKey.Fields.bClusteredDeferredNotSupported && OutSortedLights.ClusteredSupportedEnd == SortedLights.Num())
1602     Записывает в OutSortedLights.ClusteredSupportedEnd значение LightIndex
1605   Если ((bDrawShadows || bDrawLightFunction || bLightingChannels) && SortedLightInfo.SortKey.Fields.bClusteredDeferredNotSupported && !SortedLightInfo.SortKey.Fields.bHandledByMegaLights && OutSortedLights.UnbatchedLightStart == SortedLights.Num())
1610     Записывает в OutSortedLights.UnbatchedLightStart значение LightIndex
1615 Вызывает check(OutSortedLights.ClusteredSupportedEnd >= OutSortedLights.SimpleLightsEnd)
1616 Вызывает check(OutSortedLights.UnbatchedLightStart >= OutSortedLights.ClusteredSupportedEnd)
1617 Вызывает check(OutSortedLights.MegaLightsSimpleLightsEnd >= OutSortedLights.MegaLightsLightStart)
1619 Если (OutSortedLights.UnbatchedLightStart > OutSortedLights.MegaLightsLightStart)
1621   Записывает в OutSortedLights.UnbatchedLightStart значение OutSortedLights.MegaLightsLightStart
```

<a id="sym-1532577"></a>

## FSceneRenderer::GatherAndSortLights::FCompareFSortedLightSceneInfo::operator ()

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1555 · function

```
bool FSceneRenderer::GatherAndSortLights::FCompareFSortedLightSceneInfo::operator ()(const FSortedLightSceneInfo & A,const FSortedLightSceneInfo & B) const
```

Результат определяет оператор < для левого операнда A.SortKey.Packed и правого операнда B.SortKey.Packed.

AST · строки 1555–1558

```
1557 Возвращает A.SortKey.Packed < B.SortKey.Packed
```

<a id="sym-1532578"></a>

## CreateDummyHairStrandsTransmittanceMaskData

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1625 · prototype

```
FHairStrandsTransmittanceMaskData CreateDummyHairStrandsTransmittanceMaskData(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1532579"></a>

## FDeferredShadingSceneRenderer::RenderLights

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1627 · function

```
void FDeferredShadingSceneRenderer::RenderLights(FRDGBuilder & GraphBuilder,FSceneTextures & SceneTextures,FRDGTextureRef LightingChannelsTexture,const FSortedLightSetSceneInfo & SortedLightSet)
```

AST с фрагментами · строки 1627–2611

```
1633 Объявляет — FSubstrateSceneData& SubstrateSceneData = *SceneTextures.SubstrateSceneData.Get();
1635 Объявляет — const bool bUseHairLighting = HairStrands::HasViewHairStrandsData(Views);
1636 Ветка препроцессора — #if RHI_RAYTRACING
1637   Объявляет — const bool bEnableRayTracing = true;
1638   Ветка препроцессора — #else
1639     Объявляет — const bool bEnableRayTracing = false;
1641 Объявляет — const bool bUseLightFunctionAtlas = LightFunctionAtlas::IsEnabled(*Scene, ELightFunctionAtlasSystem::DeferredLighting);
1643 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, Lights, "Lights")
1645 Вызывает SCOPED_NAMED_EVENT(FDeferredShadingSceneRenderer_RenderLights, FColor::Emerald)
1646 Вызывает SCOPE_CYCLE_COUNTER(STAT_LightingDrawTime)
1647 Вызывает SCOPE_CYCLE_COUNTER(STAT_LightRendering)
1649 Объявляет — const TArray<FSortedLightSceneInfo, SceneRenderingAllocator>& SortedLights = SortedLightSet.SortedLights;
1650 Объявляет — const int32 SimpleLightsEnd = SortedLightSet.SimpleLightsEnd;
1651 Объявляет — const int32 UnbatchedLightStart = SortedLightSet.UnbatchedLightStart;
1652 Объявляет — const int32 MegaLightsLightStart = SortedLightSet.MegaLightsLightStart;
1654 Объявляет — FHairStrandsTransmittanceMaskData DummyTransmittanceMaskData;
1655 Если (bUseHairLighting && Views.Num() > 0)
1657   Записывает в DummyTransmittanceMaskData значение CreateDummyHairStrandsTransmittanceMaskData(GraphBuilder, Views[0].ShaderMap)
1661 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "DirectLighting")
1664 Если (ViewFamily.EngineShowFlags.DirectLighting && Substrate::IsSubstrateEnabled() && Substrate::GetStencilPassStage() == Substrate::EStencilPassStage::Standalone)
1666   Вызывает Substrate::AddSubstrateStencilPass(GraphBuilder, Scene, Views, SceneTextures, SubstrateSceneData)
1670 Объявляет — FShadowSceneRenderer& ShadowSceneRenderer = GetSceneExtensionsRenderers().GetRenderer<FShadowSceneRenderer>();
1672 Если (ViewFamily.EngineShowFlags.DirectLighting)
1674   Вызывает ShadowSceneRenderer.RenderVirtualShadowMapProjectionMaskBits(GraphBuilder, SceneTextures)
1676   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "BatchedLights")
1677   Вызывает INC_DWORD_STAT_BY(STAT_NumBatchedLights, UnbatchedLightStart)
1680   Объявляет — int32 StandardDeferredStart = SortedLightSet.SimpleLightsEnd;
1682   Объявляет — bool bRenderSimpleLightsStandardDeferred = SortedLightSet.SimpleLights.InstanceData.Num() > 0;
1684   Вызывает UE_CLOGF(ShouldUseClusteredDeferredShading(ViewFamily.GetShaderPlatform()) && !AreLightsInLightGrid(), LogRenderer, Warning, "Clustered deferred shading is enabled, but lights were not injected in grid, falling back to other methods (hint 'r.LightCulling.Quality' may cause this).")
1688   Если (ShouldUseClusteredDeferredShading(ViewFamily.GetShaderPlatform()) && AreLightsInLightGrid())
1692     Записывает в StandardDeferredStart значение SortedLightSet.ClusteredSupportedEnd
1694     Записывает в bRenderSimpleLightsStandardDeferred значение false
1696     Вызывает AddClusteredDeferredShadingPass(GraphBuilder, SceneTextures, SortedLightSet, ShadowSceneRenderer.VirtualShadowMapMaskBits, ShadowSceneRenderer.VirtualShadowMapMaskBitsHairStrands, LightingChannelsTexture)
1699   Если (bRenderSimpleLightsStandardDeferred)
1701     Вызывает RenderSimpleLightsStandardDeferred(GraphBuilder, SceneTextures, SortedLightSet, SubstrateSceneData)
1704   Объявляет — const bool bHasBatchedLights = StandardDeferredStart < UnbatchedLightStart;
1705   Если (bHasBatchedLights)
1709     Если (Substrate::IsSubstrateEnabled() && Substrate::GetStencilPassStage() == Substrate::EStencilPassStage::StandaloneAdaptive)
1711       Вызывает Substrate::AddSubstrateStencilPass(GraphBuilder, Scene, Views, SceneTextures, SubstrateSceneData)
1715     Цикл — for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex)
1717       Объявляет — const FViewInfo& View = Views[ViewIndex];
1718       Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, ViewCount > 1, "View%d", ViewIndex)
1719       Вызывает SCOPED_GPU_MASK(GraphBuilder.RHICmdList, View.GPUMask)
1721       Если (Substrate::IsSubstrateEnabled())
1724         Объявляет — ESubstrateTileType TileType = ESubstrateTileType::EComplexSpecial;
1725         Объявляет — bool bFirstPass = true;
1726         Цикл с условием — while(true)
1728           Если (Substrate::GetSubstrateUsesTileType(View, TileType))
1730             Цикл — for (int32 LightIndex = StandardDeferredStart; LightIndex < UnbatchedLightStart; LightIndex++)
1733               Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLights[LightIndex];
1734               Объявляет — const FLightSceneInfo* LightSceneInfo = SortedLightInfo.LightSceneInfo;
1735               Вызывает RenderLight(GraphBuilder, Scene, View, SceneTextures, LightSceneInfo, nullptr, LightingChannelsTexture, false /*bRenderOverlap*/, false /*bCloudShadow*/, SortedLightInfo.bIsCompatibleWithLightFunctionAtlas, nullptr, nullptr, INDEX_NONE, TileType, bFirstPass)
1738               Записывает в bFirstPass значение false
1741           Если (TileType == ESubstrateTileType::ESimple)
1742             Выходит из ближайшего цикла или switch — break;
1744           Записывает в TileType значение ESubstrateTileType(TileType - 1u)
1747       Иначе
1749         Цикл — for (int32 LightIndex = StandardDeferredStart; LightIndex < UnbatchedLightStart; LightIndex++)
1752           Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLights[LightIndex];
1753           Объявляет — const FLightSceneInfo* LightSceneInfo = SortedLightInfo.LightSceneInfo;
1754           Вызывает RenderLight(GraphBuilder, Scene, View, SceneTextures, LightSceneInfo, nullptr, LightingChannelsTexture, false /*bRenderOverlap*/, false /*bCloudShadow*/, SortedLightInfo.bIsCompatibleWithLightFunctionAtlas)
1761     Если (bUseHairLighting)
1763       Объявляет — FRDGTextureRef NullScreenShadowMaskSubPixelTexture = nullptr;
1764       Цикл — for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex)
1766         Объявляет — FViewInfo& View = Views[ViewIndex];
1767         Если (HairStrands::HasViewHairStrandsData(View))
1770           Цикл — for (int32 LightIndex = StandardDeferredStart; LightIndex < UnbatchedLightStart; LightIndex++)
1772             Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLights[LightIndex];
1773             Объявляет — const FLightSceneInfo* LightSceneInfo = SortedLightInfo.LightSceneInfo;
1774             Вызывает RenderLightForHair(GraphBuilder, View, SceneTextures, LightSceneInfo, NullScreenShadowMaskSubPixelTexture, LightingChannelsTexture, DummyTransmittanceMaskData, false /*bForwardRendering*/, SortedLightInfo.bIsCompatibleWithLightFunctionAtlas)
1785 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "UnbatchedLights")
1787 Объявляет — const int32 DenoiserMode = CVarShadowUseDenoiser.GetValueOnRenderThread();
1789 Объявляет — const IScreenSpaceDenoiser* DefaultDenoiser = IScreenSpaceDenoiser::GetDefaultDenoiser();
1790 Объявляет — const IScreenSpaceDenoiser* DenoiserToUse = DenoiserMode == 1 ? DefaultDenoiser : GScreenSpaceDenoiser;
1792 Объявляет — TArray<FRDGTextureRef, SceneRenderingAllocator> PreprocessedShadowMaskTextures;
1793 Объявляет — TArray<FRDGTextureRef, SceneRenderingAllocator> PreprocessedShadowMaskSubPixelTextures;
1795 Объявляет — const int32 MaxDenoisingBatchSize = FMath::Clamp(CVarMaxShadowDenoisingBatchSize.GetValueOnRenderThread(), 1, IScreenSpaceDenoiser::kMaxBatchSize);
1796 Объявляет — const int32 MaxRTShadowBatchSize = CVarMaxShadowRayTracingBatchSize.GetValueOnRenderThread();
1797 Объявляет — const bool bDoShadowDenoisingBatching = DenoiserMode != 0 && MaxDenoisingBatchSize > 1;
1800 Объявляет — const bool bDoShadowBatching = (bDoShadowDenoisingBatching || MaxRTShadowBatchSize > 1) && Views.Num() == 1;
1805 Если (bEnableRayTracing && bDoShadowBatching)
1807   Объявляет — const uint32 ViewIndex = 0;
1808   Объявляет — FViewInfo& View = Views[ViewIndex];
1810   Объявляет — const int32 NumShadowedLights = MegaLightsLightStart - UnbatchedLightStart;
1813   Если (!View.bStatePrevViewInfoIsReadOnly)
1815     Вызывает View.ViewState->PrevFrameViewInfo.ShadowHistories.Empty()
1816     Вызывает View.ViewState->PrevFrameViewInfo.ShadowHistories.Reserve(NumShadowedLights)
1819   Вызывает PreprocessedShadowMaskTextures.SetNum(NumShadowedLights)
1822   Вызывает PreprocessedShadowMaskTextures.SetNum(NumShadowedLights)
1824   Если (HairStrands::HasViewHairStrandsData(View))
1826     Вызывает PreprocessedShadowMaskSubPixelTextures.SetNum(NumShadowedLights)
1830 Объявляет — const bool bDirectLighting = ViewFamily.EngineShowFlags.DirectLighting;
1832 Объявляет — FFirstPersonSelfShadowInputs FirstPersonSelfShadowInputs;
1833 Если (SortedLightSet.bHasFirstPersonSelfShadowLights && ShouldRenderFirstPersonSelfShadow(ViewFamily))
1835   Записывает в FirstPersonSelfShadowInputs значение CreateFirstPersonSelfShadowInputs(GraphBuilder, Views, SceneTextures)
1838 Объявляет — FRDGTextureRef SharedScreenShadowMaskTexture = nullptr;
1839 Объявляет — FRDGTextureRef SharedScreenShadowMaskSubPixelTexture = nullptr;
1842 Объявляет — auto UnbatchedLightsPass = [&](bool bIsHairPass) { for (int32 LightIndex = UnbatchedLightStart; LightIndex < MegaLightsLightStart; LightIndex++) { const FSortedLightSceneInfo& SortedLightInfo = SortedLights[LightIndex]; const FLightSceneInfo& LightSceneInfo = *SortedLightInfo.LightSceneInfo; const FLightSceneProxy& LightSceneProxy = *LightSceneInfo.Proxy; const FVisibleLightInfo& VisibleLightInfo = VisibleLightInfos[LightSceneInfo.Id]; const ELightOcclusionType OcclusionType = GetLightOcclusionType(LightSceneProxy, ViewFamily); const bool bDrawShadows = SortedLightInfo.SortKey.Fields.bShadowed; const bool bDrawLightFunction = SortedLightInfo.SortKey.Fields.bLightFunction && (!bUseLightFunctionAtlas || !SortedLightInfo.bIsCompatibleWithLightFunctionAtlas); const bool bDrawPreviewIndicator = ViewFamily.EngineShowFlags.PreviewShadowsIndicator && !LightSceneInfo.IsPrecomputedLightingValid() && LightSceneProxy.HasStaticShadowing(); const bool bDrawHairShadow = bDrawShadows && bUseHairLighting; const bool bUseHairDeepShadow = bDrawShadows && bUseHairLighting && LightSceneProxy.CastsHairStrandsDeepShadow(); const bool bRunHairLighting = bUseHairLighting && (bIsHairPass || OcclusionType == ELightOcclusionType::Raytraced); const bool bDrawFirstPersonSelfShadow = bDrawShadows && !bIsHairPass && ShouldRenderFirstPersonSelfShadowForLight(*this, ViewFamily, Views, LightSceneInfo); const bool bShouldHeterogeneousVolumesCastShadows = ShouldHeterogeneousVolumesCastShadows(); bool bUsedShadowMaskTexture = false; bool bElideScreenShadowMask = false; bool bElideScreenShadowMaskSubPixel = false; // Raytraced shadow light for hair are handled/interleaved with regular light, as the raytraced shadow masks // for gbuffer & hair are computed by the same single pass. if (bIsHairPass && OcclusionType == ELightOcclusionType::Raytraced) { continue; } FScopeCycleCounter Context(LightSceneProxy.GetStatId()); FRDGTextureRef ScreenShadowMaskTexture = nullptr; FRDGTextureRef ScreenShadowMaskSubPixelTexture = nullptr; if (bDrawShadows || bDrawLightFunction || bDrawPreviewIndicator) { // In certain cases we can skip creating the screen shadow mask texture // In particular right now this is true if we are doing one pass projection with only a virtual shadow map // with no light functions, as in that case we can directly sample the shadow mask bits in the lighting shader. bElideScreenShadowMask = CVarOnePassProjectionSkipScreenShadowMask.GetValueOnRenderThread() != 0 && ShadowSceneRenderer.UsePackedShadowMaskBits() && OcclusionType == ELightOcclusionType::Shadowmap && !(bDirectLighting && bDrawLightFunction) && !bDrawPreviewIndicator && SortedLightInfo.SortKey.Fields.LightType != LightType_Directional && VisibleLightInfo.ContainsOnlyVirtualShadowMaps() && !bDrawFirstPersonSelfShadow && !bShouldHeterogeneousVolumesCastShadows; bElideScreenShadowMaskSubPixel = bElideScreenShadowMask && CVarHairStrandsAllowOneTransmittancePass.GetValueOnRenderThread() > 0; if (!SharedScreenShadowMaskTexture || !SharedScreenShadowMaskSubPixelTexture) { const FRDGTextureDesc SharedScreenShadowMaskTextureDesc(FRDGTextureDesc::Create2D(SceneTextures.Config.Extent, PF_B8G8R8A8, FClearValueBinding::White, TexCreate_RenderTargetable | TexCreate_ShaderResource | GFastVRamConfig.ScreenSpaceShadowMask)); if (!SharedScreenShadowMaskTexture && !bElideScreenShadowMask) { SharedScreenShadowMaskTexture = GraphBuilder.CreateTexture(SharedScreenShadowMaskTextureDesc, TEXT("ShadowMaskTexture")); } if (!SharedScreenShadowMaskSubPixelTexture && bRunHairLighting && !bElideScreenShadowMaskSubPixel) { SharedScreenShadowMaskSubPixelTexture = GraphBuilder.CreateTexture(SharedScreenShadowMaskTextureDesc, TEXT("ShadowMaskSubPixelTexture")); } } ScreenShadowMaskTexture = bElideScreenShadowMask ? nullptr : SharedScreenShadowMaskTexture; ScreenShadowMaskSubPixelTexture = bElideScreenShadowMaskSubPixel ? nullptr : SharedScreenShadowMaskSubPixelTexture; } FString LightNameWithLevel; GetLightNameForDrawEvent(&LightSceneProxy, LightNameWithLevel); RDG_EVENT_SCOPE(GraphBuilder, "%s", *LightNameWithLevel); if (bDrawShadows) { INC_DWORD_STAT(STAT_NumShadowedLights); // Inline ray traced shadow batching, launches shadow batches when needed // reduces memory overhead while keeping shadows batched to optimize costs #if RHI_RAYTRACING { const uint32 ViewIndex = 0; FViewInfo& View = Views[ViewIndex]; IScreenSpaceDenoiser::FShadowRayTracingConfig RayTracingConfig; RayTracingConfig.RayCountPerPixel = GShadowRayTracingSamplesPerPixel > -1? GShadowRayTracingSamplesPerPixel : LightSceneProxy.GetSamplesPerPixel(); const bool bDenoiserCompatible = !LightRequiresDenoiser(LightSceneInfo) || IScreenSpaceDenoiser::EShadowRequirements::PenumbraAndClosestOccluder == DenoiserToUse->GetShadowRequirements(View, LightSceneInfo, RayTracingConfig); const bool bWantsBatchedShadow = OcclusionType == ELightOcclusionType::Raytraced && bDoShadowBatching && bDenoiserCompatible && SortedLightInfo.SortKey.Fields.bShadowed; // determine if this light doesn't yet have a precomputed shadow and execute a batch to amortize costs if one is needed
						if (bWantsBatchedShadow &&
							(PreprocessedShadowMaskTextures.Num() == 0 || !PreprocessedShadowMaskTextures[LightIndex - UnbatchedLightStart]))
						{
							RDG_EVENT_SCOPE(GraphBuilder, "ShadowBatch");
							TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityParameters, IScreenSpaceDenoiser::kMaxBatchSize> DenoisingQueue;
							TStaticArray<int32, IScreenSpaceDenoiser::kMaxBatchSize> LightIndices;

							FSceneTextureParameters SceneTextureParameters = GetSceneTextureParameters(GraphBuilder, SceneTextures.UniformBuffer);

							int32 ProcessShadows = 0;

							const auto QuickOffDenoisingBatch = [&]
							{
								int32 InputParameterCount = 0;
								for (int32 i = 0; i < IScreenSpaceDenoiser::kMaxBatchSize; i++)
								{
									InputParameterCount += DenoisingQueue[i].LightSceneInfo != nullptr ? 1 : 0;
								}

								check(InputParameterCount >= 1);

								TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityOutputs, IScreenSpaceDenoiser::kMaxBatchSize> Outputs;

								RDG_EVENT_SCOPE(GraphBuilder, "%s%s(Shadow BatchSize=%d) %dx%d",
									DenoiserToUse != DefaultDenoiser ? TEXT("ThirdParty ") : TEXT(""),
									DenoiserToUse->GetDebugName(),
									InputParameterCount,
									View.ViewRect.Width(), View.ViewRect.Height());

								DenoiserToUse->DenoiseShadowVisibilityMasks(
									GraphBuilder,
									View,
									&View.PrevViewInfo,
									SceneTextureParameters,
									DenoisingQueue,
									InputParameterCount,
									Outputs);

								for (int32 i = 0; i < InputParameterCount; i++)
								{
									const FLightSceneInfo* LocalLightSceneInfo = DenoisingQueue[i].LightSceneInfo;

									int32 LocalLightIndex = LightIndices[i];
									FRDGTextureRef& RefDestination = PreprocessedShadowMaskTextures[LocalLightIndex - UnbatchedLightStart];
									check(RefDestination == nullptr);
									RefDestination = Outputs[i].Mask;
									DenoisingQueue[i].LightSceneInfo = nullptr;
								}
							}; // QuickOffDenoisingBatch

							// Ray trace shadows of lights, and quick off denoising batch.
							for (int32 LightBatchIndex = LightIndex; LightBatchIndex < MegaLightsLightStart; LightBatchIndex++)
							{
								const FSortedLightSceneInfo& BatchSortedLightInfo = SortedLights[LightBatchIndex];
								const FLightSceneInfo& BatchLightSceneInfo = *BatchSortedLightInfo.LightSceneInfo;

								// Denoiser does not support texture rect light important sampling.
								const bool bBatchDrawShadows = BatchSortedLightInfo.SortKey.Fields.bShadowed;

								if (!bBatchDrawShadows)
								{
									continue;
								}

								const ELightOcclusionType BatchOcclusionType = GetLightOcclusionType(*BatchLightSceneInfo.Proxy, ViewFamily);
								if (BatchOcclusionType != ELightOcclusionType::Raytraced)
								{
									continue;
								}

								const bool bRequiresDenoiser = LightRequiresDenoiser(BatchLightSceneInfo) && DenoiserMode > 0;

								IScreenSpaceDenoiser::FShadowRayTracingConfig BatchRayTracingConfig;
								BatchRayTracingConfig.RayCountPerPixel = GShadowRayTracingSamplesPerPixel > -1 ? GShadowRayTracingSamplesPerPixel : BatchLightSceneInfo.Proxy->GetSamplesPerPixel();

								IScreenSpaceDenoiser::EShadowRequirements DenoiserRequirements = bRequiresDenoiser ?
									DenoiserToUse->GetShadowRequirements(View, BatchLightSceneInfo, BatchRayTracingConfig) :
									IScreenSpaceDenoiser::EShadowRequirements::Bailout;

								// Not worth batching and increase memory pressure if the denoiser do not support this ray tracing config.
								// TODO: add suport for batch with multiple SPP.
								if (bRequiresDenoiser && DenoiserRequirements != IScreenSpaceDenoiser::EShadowRequirements::PenumbraAndClosestOccluder)
								{
									continue;
								}

								// Ray trace the shadow.
								//#dxr_todo: support multiview for the batching case
								FRDGTextureRef RayTracingShadowMaskTexture;
								{
									FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(
										SceneTextures.Config.Extent,
										PF_FloatRGBA,
										FClearValueBinding::Black,
										TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
									RayTracingShadowMaskTexture = GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusion"));
								}

								FRDGTextureRef RayDistanceTexture;
								{
									FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(
										SceneTextures.Config.Extent,
										PF_R16F,
										FClearValueBinding::Black,
										TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
									RayDistanceTexture = GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusionDistance"));
								}

								FRDGTextureRef SubPixelRayTracingShadowMaskTexture = nullptr;
								FRDGTextureUAV* SubPixelRayTracingShadowMaskUAV = nullptr;
								if (bUseHairLighting)
								{
									FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(
										SceneTextures.Config.Extent,
										PF_FloatRGBA,
										FClearValueBinding::Black,
										TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
									SubPixelRayTracingShadowMaskTexture = GraphBuilder.CreateTexture(Desc, TEXT("SubPixelRayTracingOcclusion"));
									SubPixelRayTracingShadowMaskUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SubPixelRayTracingShadowMaskTexture));
								}

								FString BatchLightNameWithLevel;
								GetLightNameForDrawEvent(BatchLightSceneInfo.Proxy, BatchLightNameWithLevel);

								FRDGTextureUAV* RayTracingShadowMaskUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RayTracingShadowMaskTexture));
								FRDGTextureUAV* RayHitDistanceUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RayDistanceTexture));
								{
									RDG_EVENT_SCOPE(GraphBuilder, "%s", *BatchLightNameWithLevel);

									// Ray trace the shadow cast by opaque geometries on to hair strands geometries
									// Note: No denoiser is required on this output, as the hair strands are geometrically noisy, which make it hard to denoise
									RenderRayTracingShadows(
										GraphBuilder,
										SceneTextureParameters,
										View,
										BatchLightSceneInfo,
										BatchRayTracingConfig,
										DenoiserRequirements,
										LightingChannelsTexture,
										RayTracingShadowMaskUAV,
										RayHitDistanceUAV,
										SubPixelRayTracingShadowMaskUAV);
									
									if (HairStrands::HasViewHairStrandsData(View))
									{
										FRDGTextureRef& RefDestination = PreprocessedShadowMaskSubPixelTextures[LightBatchIndex - UnbatchedLightStart];
										check(RefDestination == nullptr);
										RefDestination = SubPixelRayTracingShadowMaskTexture;
									}
								}

								bool bBatchFull = false;

								if (bRequiresDenoiser)
								{
									// Queue the ray tracing output for shadow denoising.
									for (int32 i = 0; i < IScreenSpaceDenoiser::kMaxBatchSize; i++)
									{
										if (DenoisingQueue[i].LightSceneInfo == nullptr)
										{
											DenoisingQueue[i].LightSceneInfo = &BatchLightSceneInfo;
											DenoisingQueue[i].RayTracingConfig = RayTracingConfig;
											DenoisingQueue[i].InputTextures.Mask = RayTracingShadowMaskTexture;
											DenoisingQueue[i].InputTextures.ClosestOccluder = RayDistanceTexture;
											LightIndices[i] = LightBatchIndex;

											// If queue for this light type is full, quick of the batch.
											if ((i + 1) == MaxDenoisingBatchSize)
											{
												QuickOffDenoisingBatch();
												bBatchFull = true;
											}
											break;
										}
										else
										{
											check((i - 1) < IScreenSpaceDenoiser::kMaxBatchSize);
										}
									}
								}
								else
								{
									PreprocessedShadowMaskTextures[LightBatchIndex - UnbatchedLightStart] = RayTracingShadowMaskTexture;
								}

								// terminate batch if we filled a denoiser batch or hit our max light batch
								ProcessShadows++;
								if (bBatchFull || ProcessShadows == MaxRTShadowBatchSize)
								{
									break;
								}
							}

							// Ensures all denoising queues are processed.
							if (DenoisingQueue[0].LightSceneInfo)
							{
								QuickOffDenoisingBatch();
							}
						}
					} // end inline batched raytraced shadow

					if (PreprocessedShadowMaskTextures.Num() > 0 && PreprocessedShadowMaskTextures[LightIndex - UnbatchedLightStart])
					{
						const uint32 ShadowMaskIndex = LightIndex - UnbatchedLightStart;
						ScreenShadowMaskTexture = PreprocessedShadowMaskTextures[ShadowMaskIndex];
						PreprocessedShadowMaskTextures[ShadowMaskIndex] = nullptr;

						// Sub-pixel shadow for hair strands geometries
						if (bRunHairLighting && ShadowMaskIndex < uint32(PreprocessedShadowMaskSubPixelTextures.Num()))
						{
							ScreenShadowMaskSubPixelTexture = PreprocessedShadowMaskSubPixelTextures[ShadowMaskIndex];
							PreprocessedShadowMaskSubPixelTextures[ShadowMaskIndex] = nullptr;
						}

						// Inject deep shadow mask if the light supports it
						if (bUseHairDeepShadow)
						{
							RenderHairStrandsDeepShadowMask(GraphBuilder, Views, &LightSceneInfo, VisibleLightInfos, ScreenShadowMaskTexture);
						}
					}
					else 
#endif // RHI_RAYTRACING
					if (OcclusionType == ELightOcclusionType::Raytraced)
					{
						FSceneTextureParameters SceneTextureParameters = GetSceneTextureParameters(GraphBuilder, SceneTextures.UniformBuffer);

						FRDGTextureRef RayTracingShadowMaskTexture;
						{
							FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(
								SceneTextures.Config.Extent,
								PF_FloatRGBA,
								FClearValueBinding::Black,
								TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
							RayTracingShadowMaskTexture = GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusion"));
						}

						FRDGTextureRef RayDistanceTexture;
						{
							FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(
								SceneTextures.Config.Extent,
								PF_R16F,
								FClearValueBinding::Black,
								TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
							RayDistanceTexture = GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusionDistance"));
						}

						FRDGTextureUAV* RayTracingShadowMaskUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RayTracingShadowMaskTexture));
						FRDGTextureUAV* RayHitDistanceUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RayDistanceTexture));

						FRDGTextureRef SubPixelRayTracingShadowMaskTexture = nullptr;
						FRDGTextureUAV* SubPixelRayTracingShadowMaskUAV = nullptr;
						if (bRunHairLighting)
						{
							FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(
								SceneTextures.Config.Extent,
								PF_FloatRGBA,
								FClearValueBinding::Black,
								TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
							SubPixelRayTracingShadowMaskTexture = GraphBuilder.CreateTexture(Desc, TEXT("SubPixelRayTracingOcclusion"));
							SubPixelRayTracingShadowMaskUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SubPixelRayTracingShadowMaskTexture));
						}

						FRDGTextureRef RayTracingShadowMaskTileTexture;
						{
							FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(
								SceneTextures.Config.Extent,
								PF_FloatRGBA,
								FClearValueBinding::Black,
								TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
							RayTracingShadowMaskTileTexture = GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusionTile"));
						}

						bool bIsMultiview = Views.Num() > 0;

						for (FViewInfo& View : Views)
						{
							RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask);

							IScreenSpaceDenoiser::FShadowRayTracingConfig RayTracingConfig;
							RayTracingConfig.RayCountPerPixel = GShadowRayTracingSamplesPerPixel > -1 ? GShadowRayTracingSamplesPerPixel : LightSceneProxy.GetSamplesPerPixel();

							IScreenSpaceDenoiser::EShadowRequirements DenoiserRequirements = IScreenSpaceDenoiser::EShadowRequirements::Bailout;
							if (DenoiserMode != 0 && LightRequiresDenoiser(LightSceneInfo))
							{
								DenoiserRequirements = DenoiserToUse->GetShadowRequirements(View, LightSceneInfo, RayTracingConfig);
							}

							RenderRayTracingShadows(
								GraphBuilder,
								SceneTextureParameters,
								View,
								LightSceneInfo,
								RayTracingConfig,
								DenoiserRequirements,
								LightingChannelsTexture,
								RayTracingShadowMaskUAV,
								RayHitDistanceUAV,
								SubPixelRayTracingShadowMaskUAV);

							if (DenoiserRequirements != IScreenSpaceDenoiser::EShadowRequirements::Bailout)
							{
								TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityParameters, IScreenSpaceDenoiser::kMaxBatchSize> InputParameters;
								TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityOutputs, IScreenSpaceDenoiser::kMaxBatchSize> Outputs;

								InputParameters[0].InputTextures.Mask = RayTracingShadowMaskTexture;
								InputParameters[0].InputTextures.ClosestOccluder = RayDistanceTexture;
								InputParameters[0].LightSceneInfo = &LightSceneInfo;
								InputParameters[0].RayTracingConfig = RayTracingConfig;

								int32 InputParameterCount = 1;

								RDG_EVENT_SCOPE(GraphBuilder, "%s%s(Shadow BatchSize=%d) %dx%d",
									DenoiserToUse != DefaultDenoiser ? TEXT("ThirdParty ") : TEXT(""),
									DenoiserToUse->GetDebugName(),
									InputParameterCount,
									View.ViewRect.Width(), View.ViewRect.Height());

								DenoiserToUse->DenoiseShadowVisibilityMasks(
									GraphBuilder,
									View,
									&View.PrevViewInfo,
									SceneTextureParameters,
									InputParameters,
									InputParameterCount,
									Outputs);

								if (bIsMultiview)
								{
									AddDrawTexturePass(GraphBuilder, View, Outputs[0].Mask, RayTracingShadowMaskTileTexture, View.ViewRect.Min, View.ViewRect.Min, View.ViewRect.Size());
									ScreenShadowMaskTexture = RayTracingShadowMaskTileTexture;
								}
								else
								{
									ScreenShadowMaskTexture = Outputs[0].Mask;
								}
							}
							else
							{
								ScreenShadowMaskTexture = RayTracingShadowMaskTexture;
							}

							if (HairStrands::HasViewHairStrandsData(View))
							{
								ScreenShadowMaskSubPixelTexture = SubPixelRayTracingShadowMaskTexture;
							}
						}

						// Inject deep shadow mask if the light supports it
						if (bUseHairDeepShadow)
						{
							RenderHairStrandsShadowMask(GraphBuilder, Views, &LightSceneInfo, VisibleLightInfos, false /*bForwardShading*/, ScreenShadowMaskTexture);
						}
					}
					else // (OcclusionType == FOcclusionType::Shadowmap)
					{					
						const auto ClearShadowMask = [&](FRDGTextureRef InScreenShadowMaskTexture)
						{
							// Clear light attenuation for local lights with a quad covering their extents
							const bool bClearLightScreenExtentsOnly = CVarAllowClearLightSceneExtentsOnly.GetValueOnRenderThread() && SortedLightInfo.SortKey.Fields.LightType != LightType_Directional;

							if (bClearLightScreenExtentsOnly)
							{
								FRenderTargetParameters* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
								PassParameters->RenderTargets[0] = FRenderTargetBinding(InScreenShadowMaskTexture, ERenderTargetLoadAction::ENoAction);

								GraphBuilder.AddPass(
									RDG_EVENT_NAME("ClearQuad"),
									PassParameters,
									ERDGPassFlags::Raster,
									[this, &LightSceneProxy](FRDGAsyncTask, FRHICommandList& RHICmdList)
								{
									for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
									{
										const FViewInfo& View = Views[ViewIndex];
										SCOPED_GPU_MASK(RHICmdList, View.GPUMask);

										FIntRect ScissorRect;
										if (!LightSceneProxy.GetScissorRect(ScissorRect, View, View.ViewRect))
										{
											ScissorRect = View.ViewRect;
										}

										if (ScissorRect.Min.X < ScissorRect.Max.X && ScissorRect.Min.Y < ScissorRect.Max.Y)
										{
											RHICmdList.SetViewport(ScissorRect.Min.X, ScissorRect.Min.Y, 0.0f, ScissorRect.Max.X, ScissorRect.Max.Y, 1.0f);
											DrawClearQuad(RHICmdList, true, FLinearColor(1, 1, 1, 1), false, 0, false, 0);
										}
										else
										{
											LightSceneProxy.GetScissorRect(ScissorRect, View, View.ViewRect);
										}
									}
								});
							}
							else
							{
								AddClearRenderTargetPass(GraphBuilder, InScreenShadowMaskTexture);
							}
						};

						// Skip clearing if it doesn't exist (due to being elided by VSM projection) if (ScreenShadowMaskTexture) { ClearShadowMask(ScreenShadowMaskTexture); } if (ScreenShadowMaskSubPixelTexture) { ClearShadowMask(ScreenShadowMaskSubPixelTexture); } if (bIsHairPass) { RenderDeferredShadowProjections(GraphBuilder, SceneTextures, &LightSceneInfo, nullptr, ScreenShadowMaskSubPixelTexture); } else { RenderDeferredShadowProjections(GraphBuilder, SceneTextures, &LightSceneInfo, ScreenShadowMaskTexture, nullptr); } } // First person self shadow if (bDrawFirstPersonSelfShadow) { RenderFirstPersonSelfShadow(GraphBuilder, *this, Views, ScreenShadowMaskTexture, FirstPersonSelfShadowInputs, LightSceneInfo); } if (bShouldHeterogeneousVolumesCastShadows && ShouldRenderVolumetricShadowMaskForLight(GraphBuilder, Views, &LightSceneInfo)) { RenderVolumetricShadowMaskForLight(GraphBuilder, SceneTextures.Config, Views, LightSceneInfo.Type, &LightSceneInfo, ScreenShadowMaskTexture); } bUsedShadowMaskTexture = true; } // if (bDrawShadows) // Render light function to the attenuation buffer. if (bDirectLighting) { if (bDrawLightFunction) { if (!bIsHairPass) { const bool bLightFunctionRendered = RenderLightFunction(GraphBuilder, SceneTextures, &LightSceneInfo, ScreenShadowMaskTexture, bDrawShadows, false, false); bUsedShadowMaskTexture |= bLightFunctionRendered; } // * When using non-raytraced shadows, the light function for hair is evaluated during the hair pass (bIsHairPass=true). // * When using ray traced shadows, hair lighting runs in the non-hair pass (bIsHairPass=false). // The light function must also be rendered to ScreenShadowMaskSubPixelTexture for hair, // since non-atlas-compatible light functions (e.g. those using AbsoluteWorldPosition) // are not sampled via the light function atlas in the hair deferred light shader. if (bRunHairLighting && CVarAppliedLightFunctionOnHair.GetValueOnRenderThread() > 0 && ScreenShadowMaskSubPixelTexture) { const bool bLightFunctionRendered = RenderLightFunction(GraphBuilder, SceneTextures, &LightSceneInfo, ScreenShadowMaskSubPixelTexture, bDrawShadows, false, true); bUsedShadowMaskTexture |= bLightFunctionRendered; } } if (bDrawPreviewIndicator) { bUsedShadowMaskTexture |= RenderPreviewShadowsIndicator(GraphBuilder, SceneTextures, &LightSceneInfo, ScreenShadowMaskTexture, bUsedShadowMaskTexture, false); } if (!bDrawShadows) { INC_DWORD_STAT(STAT_NumLightFunctionOnlyLights); } } // If we never rendered into the mask, don't attempt to read from it. if (!bUsedShadowMaskTexture) { ScreenShadowMaskTexture = nullptr; ScreenShadowMaskSubPixelTexture = nullptr; } // Render the light to the scene color buffer, conditionally using the attenuation buffer or a 1x1 white texture as input if (bDirectLighting && !bIsHairPass) { // Update the stencil buffer, marking single/simple/complex Substrate material only if not already done. if (Substrate::IsSubstrateEnabled() && Substrate::GetStencilPassStage() == Substrate::EStencilPassStage::StandaloneAdaptive) { Substrate::AddSubstrateStencilPass(GraphBuilder, Scene, Views, SceneTextures, SubstrateSceneData); } for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex) { const FViewInfo& View = Views[ViewIndex]; // If the light elided the screen space shadow mask, sample directly from the packed shadow mask int32 VirtualShadowMapId = INDEX_NONE; if (bElideScreenShadowMask) { INC_DWORD_STAT(STAT_VSMLocalProjectionOnePassFast); VirtualShadowMapId = VisibleLightInfo.GetVirtualShadowMapId(&View); } RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, ViewCount > 1, "View%d", ViewIndex); SCOPED_GPU_MASK(GraphBuilder.RHICmdList, View.GPUMask); RenderLight( GraphBuilder, Scene, View, SceneTextures, &LightSceneInfo, VirtualShadowMapId != INDEX_NONE ? nullptr : ScreenShadowMaskTexture, LightingChannelsTexture, false /*bRenderOverlap*/, true /*bCloudShadow*/, SortedLightInfo.bIsCompatibleWithLightFunctionAtlas, VirtualShadowMapArray.GetUniformBuffer(ViewIndex), ShadowSceneRenderer.VirtualShadowMapMaskBits, VirtualShadowMapId); } } if (bRunHairLighting) { for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex) { FViewInfo& View = Views[ViewIndex]; if (HairStrands::HasViewHairStrandsData(View)) { // If the light elided the screen space shadow mask, sample directly from the packed shadow mask // Note: this is only used when VSM one pass is enable AND hair one pass transmittance is enabled. // Hence the condition using bElideScreenShadowMaskSubPixel, instead of bElideScreenShadowMask for // computing VirtualShadowMapId int32 VirtualShadowMapId = INDEX_NONE; if (bElideScreenShadowMaskSubPixel) { INC_DWORD_STAT(STAT_VSMLocalProjectionOnePassFast); VirtualShadowMapId = VisibleLightInfo.GetVirtualShadowMapId(&View); } FHairStrandsTransmittanceMaskData TransmittanceMaskData; FRDGTextureRef HairShadowMask = nullptr; if (bDrawHairShadow && VirtualShadowMapId != INDEX_NONE) { if (ShadowSceneRenderer.HairTransmittanceMaskBits.IsValidIndex(ViewIndex)) { TransmittanceMaskData.TransmittanceMask = ShadowSceneRenderer.HairTransmittanceMaskBits[ViewIndex]; } HairShadowMask = nullptr; check(ScreenShadowMaskSubPixelTexture == nullptr); } else if (bDrawHairShadow) { TransmittanceMaskData = RenderHairStrandsTransmittanceMask(GraphBuilder, View, ViewIndex, &LightSceneInfo, false, ScreenShadowMaskSubPixelTexture); HairShadowMask = ScreenShadowMaskSubPixelTexture; } if (TransmittanceMaskData.TransmittanceMask == nullptr) { TransmittanceMaskData = DummyTransmittanceMaskData; } // Note: ideally the light should still be evaluated for hair when not casting shadow, but for preserving the old behavior, and not adding // any perf. regression, we disable this light for hair rendering RenderLightForHair( GraphBuilder, View, SceneTextures, &LightSceneInfo, VirtualShadowMapId != INDEX_NONE ? nullptr : HairShadowMask, LightingChannelsTexture, TransmittanceMaskData, false /*bForwardRendering*/, SortedLightInfo.bIsCompatibleWithLightFunctionAtlas, VirtualShadowMapArray.GetUniformBuffer(ViewIndex), ShadowSceneRenderer.VirtualShadowMapMaskBitsHairStrands, VirtualShadowMapId); } } } }};
2498 Вызывает UnbatchedLightsPass(false/*bIsHairPass*/)
2499 Если (bUseHairLighting)
2501   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "UnbatchedLights(Hair)")
2502   Вызывает UnbatchedLightsPass(true/*bIsHairPass*/)
2506 Если (Substrate::IsSubstrateEnabled() && IsExperimentalToonUnifiedDiffuseEnabled())
2508   Цикл — for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex)
2510     Объявляет — FViewInfo& View = Views[ViewIndex];
2512     Объявляет — FDeferredLightApplyToonDiffusePS::FParameters* ToonPassParameters = GraphBuilder.AllocParameters<FDeferredLightApplyToonDiffusePS::FParameters>();
2514     Записывает в ToonPassParameters->View значение View.ViewUniformBuffer
2515     Записывает в ToonPassParameters->SceneTextures значение SceneTextures.UniformBuffer
2516     Записывает в ToonPassParameters->Substrate значение Substrate::BindSubstrateGlobalUniformParameters(View)
2519     Записывает в ToonPassParameters->ToonDataTexture0 значение SubstrateSceneData.SubstrateSceneToonData0
2520     Записывает в ToonPassParameters->ToonDataTexture1 значение SubstrateSceneData.SubstrateSceneToonData1
2522     Записывает в ToonPassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneTextures.Color.Target, ERenderTargetLoadAction::ELoad)
2523     Если (SceneTextures.Depth.Target)
2525       Записывает в ToonPassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneTextures.Depth.Resolve, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilRead)
2528     Объявляет — FRHIBlendState* BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI();
2530     Объявляет — FDeferredLightVS::FPermutationDomain PermutationVectorVS;
2531     Вызывает PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(false)
2532     Объявляет — TShaderMapRef<FDeferredLightVS> VertexShader(View.ShaderMap, PermutationVectorVS);
2534     Объявляет — Substrate::FSubstrateTilePassVS::FPermutationDomain VSPermutationVector;
2535     Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableDebug >(false)
2536     Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableTexCoordScreenVector >(true)
2537     Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FClassificationTileSize16 >(Substrate::UseTileSize16())
2538     Объявляет — TShaderMapRef<Substrate::FSubstrateTilePassVS> TileVertexShader(View.ShaderMap, VSPermutationVector);
2540     Цикл — for (uint32 TileType = ESubstrateTileType::EComplex; TileType <= ESubstrateTileType::EComplexSpecial; ++TileType)
2542       Объявляет — const ESubstrateTileType SubstrateTileType = ESubstrateTileType(TileType);
2544       Если (!Substrate::GetSubstrateUsesTileType(View, SubstrateTileType))
2546         Переходит к следующей итерации — continue;
2548       Объявляет — const bool bEnableSubstrateTiledPass = SubstrateTileType != ESubstrateTileType::ECount && Substrate::IsSubstrateEnabled() && Substrate::AreLightingPassesTiled();
2550       Объявляет — FDeferredLightApplyToonDiffusePS::FPermutationDomain ToonPermutationVector;
2551       Вызывает ToonPermutationVector.Set<Substrate::FSubstrateTileType>(SubstrateTileType)
2552       Объявляет — TShaderMapRef<FDeferredLightApplyToonDiffusePS> ToonPixelShader(View.ShaderMap, ToonPermutationVector);
2554       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("Light::ApplyToonDiffuse"), ToonPassParameters, ERDGPassFlags::Raster, [&View, ToonPixelShader, ToonPassParameters, SubstrateTileType, BlendState, VertexShader, TileVertexShader, bEnableSubstrateTiledPass](FRDGAsyncTask, FRHICommandList& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f); RHICmdList.SetStreamSource(0, nullptr, 0); uint32 StencilRef = 0; Substrate::GetSubstrateTiledDepthStencilStateRead(SubstrateTileType, CF_Always, GraphicsPSOInit, StencilRef); GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BlendState = BlendState; GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.bDepthBounds = false; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = bEnableSubstrateTiledPass ? TileVertexShader.GetVertexShader() : VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = ToonPixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef); SetShaderParameters(RHICmdList, ToonPixelShader, ToonPixelShader.GetPixelShader(), *ToonPassParameters); if (bEnableSubstrateTiledPass) { check(Substrate::IsSubstrateEnabled()); Substrate::FSubstrateTilePassVS::FParameters VSParameters = Substrate::SetTileParameters(View, SubstrateTileType, GraphicsPSOInit.PrimitiveType); SetShaderParameters(RHICmdList, TileVertexShader, TileVertexShader.GetVertexShader(), VSParameters); // Render tiles for current complexity only, with stencil test. RHICmdList.DrawPrimitiveIndirect(VSParameters.TileIndirectBuffer->GetIndirectRHICallBuffer(), Substrate::TileTypeDrawIndirectArgOffset(SubstrateTileType)); } else { FDeferredLightVS::FParameters VSParameters2 = FDeferredLightVS::GetParameters(View); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters2); // Render as full screen rectangle only leveraging stencil test for better performance. DrawRectangle( RHICmdList, 0, 0, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Min.X, View.ViewRect.Min.Y, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Size(), View.GetSceneTexturesConfig().Extent, VertexShader, EDRF_UseTriangleOptimization); } })
2610 Вызывает GraphBuilder.FlushSetupQueue()
```

<a id="sym-1532580"></a>

## FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0202

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1843 · function

```
FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0202(bool bIsHairPass)
```

Лямбда AST с фрагментами · строки 1843–2493

```
1842 Захват лямбды — [&]
1844 Цикл — for (int32 LightIndex = UnbatchedLightStart; LightIndex < MegaLightsLightStart; LightIndex++)
1846   Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLights[LightIndex];
1847   Объявляет — const FLightSceneInfo& LightSceneInfo = *SortedLightInfo.LightSceneInfo;
1848   Объявляет — const FLightSceneProxy& LightSceneProxy = *LightSceneInfo.Proxy;
1849   Объявляет — const FVisibleLightInfo& VisibleLightInfo = VisibleLightInfos[LightSceneInfo.Id];
1850   Объявляет — const ELightOcclusionType OcclusionType = GetLightOcclusionType(LightSceneProxy, ViewFamily);
1852   Объявляет — const bool bDrawShadows = SortedLightInfo.SortKey.Fields.bShadowed;
1853   Объявляет — const bool bDrawLightFunction = SortedLightInfo.SortKey.Fields.bLightFunction && (!bUseLightFunctionAtlas || !SortedLightInfo.bIsCompatibleWithLightFunctionAtlas);
1854   Объявляет — const bool bDrawPreviewIndicator = ViewFamily.EngineShowFlags.PreviewShadowsIndicator && !LightSceneInfo.IsPrecomputedLightingValid() && LightSceneProxy.HasStaticShadowing();
1855   Объявляет — const bool bDrawHairShadow = bDrawShadows && bUseHairLighting;
1856   Объявляет — const bool bUseHairDeepShadow = bDrawShadows && bUseHairLighting && LightSceneProxy.CastsHairStrandsDeepShadow();
1857   Объявляет — const bool bRunHairLighting = bUseHairLighting && (bIsHairPass || OcclusionType == ELightOcclusionType::Raytraced);
1858   Объявляет — const bool bDrawFirstPersonSelfShadow = bDrawShadows && !bIsHairPass && ShouldRenderFirstPersonSelfShadowForLight(*this, ViewFamily, Views, LightSceneInfo);
1859   Объявляет — const bool bShouldHeterogeneousVolumesCastShadows = ShouldHeterogeneousVolumesCastShadows();
1861   Объявляет — bool bUsedShadowMaskTexture = false;
1863   Объявляет — bool bElideScreenShadowMask = false;
1864   Объявляет — bool bElideScreenShadowMaskSubPixel = false;
1868   Если (bIsHairPass && OcclusionType == ELightOcclusionType::Raytraced)
1870     Переходит к следующей итерации — continue;
1873   Объявляет — FScopeCycleCounter Context(LightSceneProxy.GetStatId());
1875   Объявляет — FRDGTextureRef ScreenShadowMaskTexture = nullptr;
1876   Объявляет — FRDGTextureRef ScreenShadowMaskSubPixelTexture = nullptr;
1878   Если (bDrawShadows || bDrawLightFunction || bDrawPreviewIndicator)
1883     Записывает в bElideScreenShadowMask значение CVarOnePassProjectionSkipScreenShadowMask.GetValueOnRenderThread() != 0 && ShadowSceneRenderer.UsePackedShadowMaskBits() && OcclusionType == ELightOcclusionType::Shadowmap && !(bDirectLighting && bDrawLightFunction) && !bDrawPreviewIndicator && SortedLightInfo.SortKey.Fields.LightType != LightType_Directional && VisibleLightInfo.ContainsOnlyVirtualShadowMaps() && !bDrawFirstPersonSelfShadow && !bShouldHeterogeneousVolumesCastShadows
1893     Записывает в bElideScreenShadowMaskSubPixel значение bElideScreenShadowMask && CVarHairStrandsAllowOneTransmittancePass.GetValueOnRenderThread() > 0
1895     Если (!SharedScreenShadowMaskTexture || !SharedScreenShadowMaskSubPixelTexture)
1897       Объявляет — const FRDGTextureDesc SharedScreenShadowMaskTextureDesc(FRDGTextureDesc::Create2D(SceneTextures.Config.Extent, PF_B8G8R8A8, FClearValueBinding::White, TexCreate_RenderTargetable | TexCreate_ShaderResource | GFastVRamConfig.ScreenSpaceShadowMask));
1899       Если (!SharedScreenShadowMaskTexture && !bElideScreenShadowMask)
1901         Записывает в SharedScreenShadowMaskTexture значение GraphBuilder.CreateTexture(SharedScreenShadowMaskTextureDesc, TEXT("ShadowMaskTexture"))
1903       Если (!SharedScreenShadowMaskSubPixelTexture && bRunHairLighting && !bElideScreenShadowMaskSubPixel)
1905         Записывает в SharedScreenShadowMaskSubPixelTexture значение GraphBuilder.CreateTexture(SharedScreenShadowMaskTextureDesc, TEXT("ShadowMaskSubPixelTexture"))
1908     Записывает в ScreenShadowMaskTexture значение bElideScreenShadowMask ? nullptr : SharedScreenShadowMaskTexture
1909     Записывает в ScreenShadowMaskSubPixelTexture значение bElideScreenShadowMaskSubPixel ? nullptr : SharedScreenShadowMaskSubPixelTexture
1912   Объявляет — FString LightNameWithLevel;
1913   Вызывает GetLightNameForDrawEvent(&LightSceneProxy, LightNameWithLevel)
1914   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "%s", *LightNameWithLevel)
1916   Если (bDrawShadows)
1918     Вызывает INC_DWORD_STAT(STAT_NumShadowedLights)
1922     Ветка препроцессора — #if RHI_RAYTRACING
1924       Объявляет — const uint32 ViewIndex = 0;
1925       Объявляет — FViewInfo& View = Views[ViewIndex];
1927       Объявляет — IScreenSpaceDenoiser::FShadowRayTracingConfig RayTracingConfig;
1928       Записывает в RayTracingConfig.RayCountPerPixel значение GShadowRayTracingSamplesPerPixel > -1? GShadowRayTracingSamplesPerPixel : LightSceneProxy.GetSamplesPerPixel()
1930       Объявляет — const bool bDenoiserCompatible = !LightRequiresDenoiser(LightSceneInfo) || IScreenSpaceDenoiser::EShadowRequirements::PenumbraAndClosestOccluder == DenoiserToUse->GetShadowRequirements(View, LightSceneInfo, RayTracingConfig);
1932       Объявляет — const bool bWantsBatchedShadow = OcclusionType == ELightOcclusionType::Raytraced && bDoShadowBatching && bDenoiserCompatible && SortedLightInfo.SortKey.Fields.bShadowed;
1938       Если (bWantsBatchedShadow && (PreprocessedShadowMaskTextures.Num() == 0 || !PreprocessedShadowMaskTextures[LightIndex - UnbatchedLightStart]))
1941         Вызывает RDG_EVENT_SCOPE(GraphBuilder, "ShadowBatch")
1942         Объявляет — TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityParameters, IScreenSpaceDenoiser::kMaxBatchSize> DenoisingQueue;
1943         Объявляет — TStaticArray<int32, IScreenSpaceDenoiser::kMaxBatchSize> LightIndices;
1945         Объявляет — FSceneTextureParameters SceneTextureParameters = GetSceneTextureParameters(GraphBuilder, SceneTextures.UniformBuffer);
1947         Объявляет — int32 ProcessShadows = 0;
1949         Объявляет — const auto QuickOffDenoisingBatch = [&] { int32 InputParameterCount = 0; for (int32 i = 0; i < IScreenSpaceDenoiser::kMaxBatchSize; i++) { InputParameterCount += DenoisingQueue[i].LightSceneInfo != nullptr ? 1 : 0; } check(InputParameterCount >= 1); TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityOutputs, IScreenSpaceDenoiser::kMaxBatchSize> Outputs; RDG_EVENT_SCOPE(GraphBuilder, "%s%s(Shadow BatchSize=%d) %dx%d", DenoiserToUse != DefaultDenoiser ? TEXT("ThirdParty ") : TEXT(""), DenoiserToUse->GetDebugName(), InputParameterCount, View.ViewRect.Width(), View.ViewRect.Height()); DenoiserToUse->DenoiseShadowVisibilityMasks( GraphBuilder, View, &View.PrevViewInfo, SceneTextureParameters, DenoisingQueue, InputParameterCount, Outputs); for (int32 i = 0; i < InputParameterCount; i++) { const FLightSceneInfo* LocalLightSceneInfo = DenoisingQueue[i].LightSceneInfo; int32 LocalLightIndex = LightIndices[i]; FRDGTextureRef& RefDestination = PreprocessedShadowMaskTextures[LocalLightIndex - UnbatchedLightStart]; check(RefDestination == nullptr); RefDestination = Outputs[i].Mask; DenoisingQueue[i].LightSceneInfo = nullptr; } };
1989         Цикл — for (int32 LightBatchIndex = LightIndex; LightBatchIndex < MegaLightsLightStart; LightBatchIndex++)
1991           Объявляет — const FSortedLightSceneInfo& BatchSortedLightInfo = SortedLights[LightBatchIndex];
1992           Объявляет — const FLightSceneInfo& BatchLightSceneInfo = *BatchSortedLightInfo.LightSceneInfo;
1995           Объявляет — const bool bBatchDrawShadows = BatchSortedLightInfo.SortKey.Fields.bShadowed;
1997           Если (!bBatchDrawShadows)
1999             Переходит к следующей итерации — continue;
2002           Объявляет — const ELightOcclusionType BatchOcclusionType = GetLightOcclusionType(*BatchLightSceneInfo.Proxy, ViewFamily);
2003           Если (BatchOcclusionType != ELightOcclusionType::Raytraced)
2005             Переходит к следующей итерации — continue;
2008           Объявляет — const bool bRequiresDenoiser = LightRequiresDenoiser(BatchLightSceneInfo) && DenoiserMode > 0;
2010           Объявляет — IScreenSpaceDenoiser::FShadowRayTracingConfig BatchRayTracingConfig;
2011           Записывает в BatchRayTracingConfig.RayCountPerPixel значение GShadowRayTracingSamplesPerPixel > -1 ? GShadowRayTracingSamplesPerPixel : BatchLightSceneInfo.Proxy->GetSamplesPerPixel()
2013           Объявляет — IScreenSpaceDenoiser::EShadowRequirements DenoiserRequirements = bRequiresDenoiser ? DenoiserToUse->GetShadowRequirements(View, BatchLightSceneInfo, BatchRayTracingConfig) : IScreenSpaceDenoiser::EShadowRequirements::Bailout;
2019           Если (bRequiresDenoiser && DenoiserRequirements != IScreenSpaceDenoiser::EShadowRequirements::PenumbraAndClosestOccluder)
2021             Переходит к следующей итерации — continue;
2026           Объявляет — FRDGTextureRef RayTracingShadowMaskTexture;
2028           Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( SceneTextures.Config.Extent, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
2033           Записывает в RayTracingShadowMaskTexture значение GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusion"))
2036           Объявляет — FRDGTextureRef RayDistanceTexture;
2038           Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( SceneTextures.Config.Extent, PF_R16F, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
2043           Записывает в RayDistanceTexture значение GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusionDistance"))
2046           Объявляет — FRDGTextureRef SubPixelRayTracingShadowMaskTexture = nullptr;
2047           Объявляет — FRDGTextureUAV* SubPixelRayTracingShadowMaskUAV = nullptr;
2048           Если (bUseHairLighting)
2050             Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( SceneTextures.Config.Extent, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
2055             Записывает в SubPixelRayTracingShadowMaskTexture значение GraphBuilder.CreateTexture(Desc, TEXT("SubPixelRayTracingOcclusion"))
2056             Записывает в SubPixelRayTracingShadowMaskUAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SubPixelRayTracingShadowMaskTexture))
2059           Объявляет — FString BatchLightNameWithLevel;
2060           Вызывает GetLightNameForDrawEvent(BatchLightSceneInfo.Proxy, BatchLightNameWithLevel)
2062           Объявляет — FRDGTextureUAV* RayTracingShadowMaskUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RayTracingShadowMaskTexture));
2063           Объявляет — FRDGTextureUAV* RayHitDistanceUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RayDistanceTexture));
2065           Вызывает RDG_EVENT_SCOPE(GraphBuilder, "%s", *BatchLightNameWithLevel)
2069           Вызывает RenderRayTracingShadows( GraphBuilder, SceneTextureParameters, View, BatchLightSceneInfo, BatchRayTracingConfig, DenoiserRequirements, LightingChannelsTexture, RayTracingShadowMaskUAV, RayHitDistanceUAV, SubPixelRayTracingShadowMaskUAV)
2081           Если (HairStrands::HasViewHairStrandsData(View))
2083             Объявляет — FRDGTextureRef& RefDestination = PreprocessedShadowMaskSubPixelTextures[LightBatchIndex - UnbatchedLightStart];
2084             Вызывает check(RefDestination == nullptr)
2085             Записывает в RefDestination значение SubPixelRayTracingShadowMaskTexture
2089           Объявляет — bool bBatchFull = false;
2091           Если (bRequiresDenoiser)
2094             Цикл — for (int32 i = 0; i < IScreenSpaceDenoiser::kMaxBatchSize; i++)
2096               Если (DenoisingQueue[i].LightSceneInfo == nullptr)
2098                 Записывает в DenoisingQueue[i].LightSceneInfo значение &BatchLightSceneInfo
2099                 Записывает в DenoisingQueue[i].RayTracingConfig значение RayTracingConfig
2100                 Записывает в DenoisingQueue[i].InputTextures.Mask значение RayTracingShadowMaskTexture
2101                 Записывает в DenoisingQueue[i].InputTextures.ClosestOccluder значение RayDistanceTexture
2102                 Записывает в LightIndices[i] значение LightBatchIndex
2105                 Если ((i + 1) == MaxDenoisingBatchSize)
2107                   Вызывает QuickOffDenoisingBatch()
2108                   Записывает в bBatchFull значение true
2110                 Выходит из ближайшего цикла или switch — break;
2112               Иначе
2114                 Вызывает check((i - 1) < IScreenSpaceDenoiser::kMaxBatchSize)
2118           Иначе
2120             Записывает в PreprocessedShadowMaskTextures[LightBatchIndex - UnbatchedLightStart] значение RayTracingShadowMaskTexture
2124           Операция — ProcessShadows++
2125           Если (bBatchFull || ProcessShadows == MaxRTShadowBatchSize)
2127             Выходит из ближайшего цикла или switch — break;
2132         Если (DenoisingQueue[0].LightSceneInfo)
2134           Вызывает QuickOffDenoisingBatch()
2139       Если (PreprocessedShadowMaskTextures.Num() > 0 && PreprocessedShadowMaskTextures[LightIndex - UnbatchedLightStart])
2141         Объявляет — const uint32 ShadowMaskIndex = LightIndex - UnbatchedLightStart;
2142         Записывает в ScreenShadowMaskTexture значение PreprocessedShadowMaskTextures[ShadowMaskIndex]
2143         Записывает в PreprocessedShadowMaskTextures[ShadowMaskIndex] значение nullptr
2146         Если (bRunHairLighting && ShadowMaskIndex < uint32(PreprocessedShadowMaskSubPixelTextures.Num()))
2148           Записывает в ScreenShadowMaskSubPixelTexture значение PreprocessedShadowMaskSubPixelTextures[ShadowMaskIndex]
2149           Записывает в PreprocessedShadowMaskSubPixelTextures[ShadowMaskIndex] значение nullptr
2153         Если (bUseHairDeepShadow)
2155           Вызывает RenderHairStrandsDeepShadowMask(GraphBuilder, Views, &LightSceneInfo, VisibleLightInfos, ScreenShadowMaskTexture)
2158       Фрагмент с неоднозначным синтаксисом — else
2160     Если (OcclusionType == ELightOcclusionType::Raytraced)
2162       Объявляет — FSceneTextureParameters SceneTextureParameters = GetSceneTextureParameters(GraphBuilder, SceneTextures.UniformBuffer);
2164       Объявляет — FRDGTextureRef RayTracingShadowMaskTexture;
2166       Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( SceneTextures.Config.Extent, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
2171       Записывает в RayTracingShadowMaskTexture значение GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusion"))
2174       Объявляет — FRDGTextureRef RayDistanceTexture;
2176       Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( SceneTextures.Config.Extent, PF_R16F, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
2181       Записывает в RayDistanceTexture значение GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusionDistance"))
2184       Объявляет — FRDGTextureUAV* RayTracingShadowMaskUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RayTracingShadowMaskTexture));
2185       Объявляет — FRDGTextureUAV* RayHitDistanceUAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RayDistanceTexture));
2187       Объявляет — FRDGTextureRef SubPixelRayTracingShadowMaskTexture = nullptr;
2188       Объявляет — FRDGTextureUAV* SubPixelRayTracingShadowMaskUAV = nullptr;
2189       Если (bRunHairLighting)
2191         Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( SceneTextures.Config.Extent, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
2196         Записывает в SubPixelRayTracingShadowMaskTexture значение GraphBuilder.CreateTexture(Desc, TEXT("SubPixelRayTracingOcclusion"))
2197         Записывает в SubPixelRayTracingShadowMaskUAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(SubPixelRayTracingShadowMaskTexture))
2200       Объявляет — FRDGTextureRef RayTracingShadowMaskTileTexture;
2202       Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( SceneTextures.Config.Extent, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV);
2207       Записывает в RayTracingShadowMaskTileTexture значение GraphBuilder.CreateTexture(Desc, TEXT("RayTracingOcclusionTile"))
2210       Объявляет — bool bIsMultiview = Views.Num() > 0;
2212       Перебор — for (FViewInfo& View : Views)
2214         Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
2216         Объявляет — IScreenSpaceDenoiser::FShadowRayTracingConfig RayTracingConfig;
2217         Записывает в RayTracingConfig.RayCountPerPixel значение GShadowRayTracingSamplesPerPixel > -1 ? GShadowRayTracingSamplesPerPixel : LightSceneProxy.GetSamplesPerPixel()
2219         Объявляет — IScreenSpaceDenoiser::EShadowRequirements DenoiserRequirements = IScreenSpaceDenoiser::EShadowRequirements::Bailout;
2220         Если (DenoiserMode != 0 && LightRequiresDenoiser(LightSceneInfo))
2222           Записывает в DenoiserRequirements значение DenoiserToUse->GetShadowRequirements(View, LightSceneInfo, RayTracingConfig)
2225         Вызывает RenderRayTracingShadows( GraphBuilder, SceneTextureParameters, View, LightSceneInfo, RayTracingConfig, DenoiserRequirements, LightingChannelsTexture, RayTracingShadowMaskUAV, RayHitDistanceUAV, SubPixelRayTracingShadowMaskUAV)
2237         Если (DenoiserRequirements != IScreenSpaceDenoiser::EShadowRequirements::Bailout)
2239           Объявляет — TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityParameters, IScreenSpaceDenoiser::kMaxBatchSize> InputParameters;
2240           Объявляет — TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityOutputs, IScreenSpaceDenoiser::kMaxBatchSize> Outputs;
2242           Записывает в InputParameters[0].InputTextures.Mask значение RayTracingShadowMaskTexture
2243           Записывает в InputParameters[0].InputTextures.ClosestOccluder значение RayDistanceTexture
2244           Записывает в InputParameters[0].LightSceneInfo значение &LightSceneInfo
2245           Записывает в InputParameters[0].RayTracingConfig значение RayTracingConfig
2247           Объявляет — int32 InputParameterCount = 1;
2249           Вызывает RDG_EVENT_SCOPE(GraphBuilder, "%s%s(Shadow BatchSize=%d) %dx%d", DenoiserToUse != DefaultDenoiser ? TEXT("ThirdParty ") : TEXT(""), DenoiserToUse->GetDebugName(), InputParameterCount, View.ViewRect.Width(), View.ViewRect.Height())
2255           Вызывает DenoiserToUse->DenoiseShadowVisibilityMasks( GraphBuilder, View, &View.PrevViewInfo, SceneTextureParameters, InputParameters, InputParameterCount, Outputs)
2264           Если (bIsMultiview)
2266             Вызывает AddDrawTexturePass(GraphBuilder, View, Outputs[0].Mask, RayTracingShadowMaskTileTexture, View.ViewRect.Min, View.ViewRect.Min, View.ViewRect.Size())
2267             Записывает в ScreenShadowMaskTexture значение RayTracingShadowMaskTileTexture
2269           Иначе
2271             Записывает в ScreenShadowMaskTexture значение Outputs[0].Mask
2274         Иначе
2276           Записывает в ScreenShadowMaskTexture значение RayTracingShadowMaskTexture
2279         Если (HairStrands::HasViewHairStrandsData(View))
2281           Записывает в ScreenShadowMaskSubPixelTexture значение SubPixelRayTracingShadowMaskTexture
2286       Если (bUseHairDeepShadow)
2288         Вызывает RenderHairStrandsShadowMask(GraphBuilder, Views, &LightSceneInfo, VisibleLightInfos, false /*bForwardShading*/, ScreenShadowMaskTexture)
2291     Иначе
2293       Объявляет — const auto ClearShadowMask = [&](FRDGTextureRef InScreenShadowMaskTexture) { // Clear light attenuation for local lights with a quad covering their extents const bool bClearLightScreenExtentsOnly = CVarAllowClearLightSceneExtentsOnly.GetValueOnRenderThread() && SortedLightInfo.SortKey.Fields.LightType != LightType_Directional; if (bClearLightScreenExtentsOnly) { FRenderTargetParameters* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>(); PassParameters->RenderTargets[0] = FRenderTargetBinding(InScreenShadowMaskTexture, ERenderTargetLoadAction::ENoAction); GraphBuilder.AddPass( RDG_EVENT_NAME("ClearQuad"), PassParameters, ERDGPassFlags::Raster, [this, &LightSceneProxy](FRDGAsyncTask, FRHICommandList& RHICmdList) { for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { const FViewInfo& View = Views[ViewIndex]; SCOPED_GPU_MASK(RHICmdList, View.GPUMask); FIntRect ScissorRect; if (!LightSceneProxy.GetScissorRect(ScissorRect, View, View.ViewRect)) { ScissorRect = View.ViewRect; } if (ScissorRect.Min.X < ScissorRect.Max.X && ScissorRect.Min.Y < ScissorRect.Max.Y) { RHICmdList.SetViewport(ScissorRect.Min.X, ScissorRect.Min.Y, 0.0f, ScissorRect.Max.X, ScissorRect.Max.Y, 1.0f); DrawClearQuad(RHICmdList, true, FLinearColor(1, 1, 1, 1), false, 0, false, 0); } else { LightSceneProxy.GetScissorRect(ScissorRect, View, View.ViewRect); } } }); } else { AddClearRenderTargetPass(GraphBuilder, InScreenShadowMaskTexture); } };
2339       Если (ScreenShadowMaskTexture)
2341         Вызывает ClearShadowMask(ScreenShadowMaskTexture)
2343       Если (ScreenShadowMaskSubPixelTexture)
2345         Вызывает ClearShadowMask(ScreenShadowMaskSubPixelTexture)
2348       Если (bIsHairPass)
2350         Вызывает RenderDeferredShadowProjections(GraphBuilder, SceneTextures, &LightSceneInfo, nullptr, ScreenShadowMaskSubPixelTexture)
2352       Иначе
2354         Вызывает RenderDeferredShadowProjections(GraphBuilder, SceneTextures, &LightSceneInfo, ScreenShadowMaskTexture, nullptr)
2359     Если (bDrawFirstPersonSelfShadow)
2361       Вызывает RenderFirstPersonSelfShadow(GraphBuilder, *this, Views, ScreenShadowMaskTexture, FirstPersonSelfShadowInputs, LightSceneInfo)
2364     Если (bShouldHeterogeneousVolumesCastShadows && ShouldRenderVolumetricShadowMaskForLight(GraphBuilder, Views, &LightSceneInfo))
2366       Вызывает RenderVolumetricShadowMaskForLight(GraphBuilder, SceneTextures.Config, Views, LightSceneInfo.Type, &LightSceneInfo, ScreenShadowMaskTexture)
2369     Записывает в bUsedShadowMaskTexture значение true
2373   Если (bDirectLighting)
2375     Если (bDrawLightFunction)
2377       Если (!bIsHairPass)
2379         Объявляет — const bool bLightFunctionRendered = RenderLightFunction(GraphBuilder, SceneTextures, &LightSceneInfo, ScreenShadowMaskTexture, bDrawShadows, false, false);
2380         Обновляет bUsedShadowMaskTexture операцией |= с bLightFunctionRendered
2388       Если (bRunHairLighting && CVarAppliedLightFunctionOnHair.GetValueOnRenderThread() > 0 && ScreenShadowMaskSubPixelTexture)
2390         Объявляет — const bool bLightFunctionRendered = RenderLightFunction(GraphBuilder, SceneTextures, &LightSceneInfo, ScreenShadowMaskSubPixelTexture, bDrawShadows, false, true);
2391         Обновляет bUsedShadowMaskTexture операцией |= с bLightFunctionRendered
2395     Если (bDrawPreviewIndicator)
2397       Обновляет bUsedShadowMaskTexture операцией |= с RenderPreviewShadowsIndicator(GraphBuilder, SceneTextures, &LightSceneInfo, ScreenShadowMaskTexture, bUsedShadowMaskTexture, false)
2400     Если (!bDrawShadows)
2402       Вызывает INC_DWORD_STAT(STAT_NumLightFunctionOnlyLights)
2407   Если (!bUsedShadowMaskTexture)
2409     Записывает в ScreenShadowMaskTexture значение nullptr
2410     Записывает в ScreenShadowMaskSubPixelTexture значение nullptr
2414   Если (bDirectLighting && !bIsHairPass)
2417     Если (Substrate::IsSubstrateEnabled() && Substrate::GetStencilPassStage() == Substrate::EStencilPassStage::StandaloneAdaptive)
2419       Вызывает Substrate::AddSubstrateStencilPass(GraphBuilder, Scene, Views, SceneTextures, SubstrateSceneData)
2422     Цикл — for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex)
2424       Объявляет — const FViewInfo& View = Views[ViewIndex];
2427       Объявляет — int32 VirtualShadowMapId = INDEX_NONE;
2428       Если (bElideScreenShadowMask)
2430         Вызывает INC_DWORD_STAT(STAT_VSMLocalProjectionOnePassFast)
2431         Записывает в VirtualShadowMapId значение VisibleLightInfo.GetVirtualShadowMapId(&View)
2434       Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, ViewCount > 1, "View%d", ViewIndex)
2435       Вызывает SCOPED_GPU_MASK(GraphBuilder.RHICmdList, View.GPUMask)
2436       Вызывает RenderLight( GraphBuilder, Scene, View, SceneTextures, &LightSceneInfo, VirtualShadowMapId != INDEX_NONE ? nullptr : ScreenShadowMaskTexture, LightingChannelsTexture, false /*bRenderOverlap*/, true /*bCloudShadow*/, SortedLightInfo.bIsCompatibleWithLightFunctionAtlas, VirtualShadowMapArray.GetUniformBuffer(ViewIndex), ShadowSceneRenderer.VirtualShadowMapMaskBits, VirtualShadowMapId)
2443   Если (bRunHairLighting)
2445     Цикл — for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex)
2447       Объявляет — FViewInfo& View = Views[ViewIndex];
2449       Если (HairStrands::HasViewHairStrandsData(View))
2455         Объявляет — int32 VirtualShadowMapId = INDEX_NONE;
2456         Если (bElideScreenShadowMaskSubPixel)
2458           Вызывает INC_DWORD_STAT(STAT_VSMLocalProjectionOnePassFast)
2459           Записывает в VirtualShadowMapId значение VisibleLightInfo.GetVirtualShadowMapId(&View)
2462         Объявляет — FHairStrandsTransmittanceMaskData TransmittanceMaskData;
2463         Объявляет — FRDGTextureRef HairShadowMask = nullptr;
2464         Если (bDrawHairShadow && VirtualShadowMapId != INDEX_NONE)
2466           Если (ShadowSceneRenderer.HairTransmittanceMaskBits.IsValidIndex(ViewIndex))
2468             Записывает в TransmittanceMaskData.TransmittanceMask значение ShadowSceneRenderer.HairTransmittanceMaskBits[ViewIndex]
2470           Записывает в HairShadowMask значение nullptr
2471           Вызывает check(ScreenShadowMaskSubPixelTexture == nullptr)
2473         Иначе
2473           Если (bDrawHairShadow)
2475             Записывает в TransmittanceMaskData значение RenderHairStrandsTransmittanceMask(GraphBuilder, View, ViewIndex, &LightSceneInfo, false, ScreenShadowMaskSubPixelTexture)
2476             Записывает в HairShadowMask значение ScreenShadowMaskSubPixelTexture
2478         Если (TransmittanceMaskData.TransmittanceMask == nullptr)
2480           Записывает в TransmittanceMaskData значение DummyTransmittanceMaskData
2485         Вызывает RenderLightForHair( GraphBuilder, View, SceneTextures, &LightSceneInfo, VirtualShadowMapId != INDEX_NONE ? nullptr : HairShadowMask, LightingChannelsTexture, TransmittanceMaskData, false /*bForwardRendering*/, SortedLightInfo.bIsCompatibleWithLightFunctionAtlas, VirtualShadowMapArray.GetUniformBuffer(ViewIndex), ShadowSceneRenderer.VirtualShadowMapMaskBitsHairStrands, VirtualShadowMapId)
```

<a id="sym-1532581"></a>

## FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0202::__anon2b4cb14f0302

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 1950 · function

```
FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0202::__anon2b4cb14f0302
```

Лямбда AST · строки 1950–1986

```
1949 Захват лямбды — [&]
1951 Объявляет — int32 InputParameterCount = 0;
1952 Цикл — for (int32 i = 0; i < IScreenSpaceDenoiser::kMaxBatchSize; i++)
1954   Обновляет InputParameterCount операцией += с DenoisingQueue[i].LightSceneInfo != nullptr ? 1 : 0
1957 Вызывает check(InputParameterCount >= 1)
1959 Объявляет — TStaticArray<IScreenSpaceDenoiser::FShadowVisibilityOutputs, IScreenSpaceDenoiser::kMaxBatchSize> Outputs;
1961 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "%s%s(Shadow BatchSize=%d) %dx%d", DenoiserToUse != DefaultDenoiser ? TEXT("ThirdParty ") : TEXT(""), DenoiserToUse->GetDebugName(), InputParameterCount, View.ViewRect.Width(), View.ViewRect.Height())
1967 Вызывает DenoiserToUse->DenoiseShadowVisibilityMasks( GraphBuilder, View, &View.PrevViewInfo, SceneTextureParameters, DenoisingQueue, InputParameterCount, Outputs)
1976 Цикл — for (int32 i = 0; i < InputParameterCount; i++)
1978   Объявляет — const FLightSceneInfo* LocalLightSceneInfo = DenoisingQueue[i].LightSceneInfo;
1980   Объявляет — int32 LocalLightIndex = LightIndices[i];
1981   Объявляет — FRDGTextureRef& RefDestination = PreprocessedShadowMaskTextures[LocalLightIndex - UnbatchedLightStart];
1982   Вызывает check(RefDestination == nullptr)
1983   Записывает в RefDestination значение Outputs[i].Mask
1984   Записывает в DenoisingQueue[i].LightSceneInfo значение nullptr
```

<a id="sym-1532582"></a>

## FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0202::__anon2b4cb14f0402

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2294 · function

```
FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0202::__anon2b4cb14f0402(FRDGTextureRef InScreenShadowMaskTexture)
```

Лямбда AST · строки 2294–2336

```
2293 Захват лямбды — [&]
2296 Объявляет — const bool bClearLightScreenExtentsOnly = CVarAllowClearLightSceneExtentsOnly.GetValueOnRenderThread() && SortedLightInfo.SortKey.Fields.LightType != LightType_Directional;
2298 Если (bClearLightScreenExtentsOnly)
2300   Объявляет — FRenderTargetParameters* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
2301   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(InScreenShadowMaskTexture, ERenderTargetLoadAction::ENoAction)
2303   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearQuad"), PassParameters, ERDGPassFlags::Raster, [this, &LightSceneProxy](FRDGAsyncTask, FRHICommandList& RHICmdList) { for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { const FViewInfo& View = Views[ViewIndex]; SCOPED_GPU_MASK(RHICmdList, View.GPUMask); FIntRect ScissorRect; if (!LightSceneProxy.GetScissorRect(ScissorRect, View, View.ViewRect)) { ScissorRect = View.ViewRect; } if (ScissorRect.Min.X < ScissorRect.Max.X && ScissorRect.Min.Y < ScissorRect.Max.Y) { RHICmdList.SetViewport(ScissorRect.Min.X, ScissorRect.Min.Y, 0.0f, ScissorRect.Max.X, ScissorRect.Max.Y, 1.0f); DrawClearQuad(RHICmdList, true, FLinearColor(1, 1, 1, 1), false, 0, false, 0); } else { LightSceneProxy.GetScissorRect(ScissorRect, View, View.ViewRect); } } })
2332 Иначе
2334   Вызывает AddClearRenderTargetPass(GraphBuilder, InScreenShadowMaskTexture)
```

<a id="sym-1532583"></a>

## FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0202::__anon2b4cb14f0402::__anon2b4cb14f0502

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2308 · function

```
FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0202::__anon2b4cb14f0402::__anon2b4cb14f0502(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2308–2330

```
2307 Захват лямбды — [this, &LightSceneProxy]
2309 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
2311   Объявляет — const FViewInfo& View = Views[ViewIndex];
2312   Вызывает SCOPED_GPU_MASK(RHICmdList, View.GPUMask)
2314   Объявляет — FIntRect ScissorRect;
2315   Если (!LightSceneProxy.GetScissorRect(ScissorRect, View, View.ViewRect))
2317     Записывает в ScissorRect значение View.ViewRect
2320   Если (ScissorRect.Min.X < ScissorRect.Max.X && ScissorRect.Min.Y < ScissorRect.Max.Y)
2322     Вызывает RHICmdList.SetViewport(ScissorRect.Min.X, ScissorRect.Min.Y, 0.0f, ScissorRect.Max.X, ScissorRect.Max.Y, 1.0f)
2323     Вызывает DrawClearQuad(RHICmdList, true, FLinearColor(1, 1, 1, 1), false, 0, false, 0)
2325   Иначе
2327     Вызывает LightSceneProxy.GetScissorRect(ScissorRect, View, View.ViewRect)
```

<a id="sym-1532584"></a>

## FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0602

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2559 · function

```
FDeferredShadingSceneRenderer::RenderLights::__anon2b4cb14f0602(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2559–2604

```
2558 Захват лямбды — [&View, ToonPixelShader, ToonPassParameters, SubstrateTileType, BlendState, VertexShader, TileVertexShader, bEnableSubstrateTiledPass]
2560 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
2561 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
2563 Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f)
2564 Вызывает RHICmdList.SetStreamSource(0, nullptr, 0)
2566 Объявляет — uint32 StencilRef = 0;
2567 Вызывает Substrate::GetSubstrateTiledDepthStencilStateRead(SubstrateTileType, CF_Always, GraphicsPSOInit, StencilRef)
2568 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
2569 Записывает в GraphicsPSOInit.BlendState значение BlendState
2570 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
2571 Записывает в GraphicsPSOInit.bDepthBounds значение false
2572 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
2573 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение bEnableSubstrateTiledPass ? TileVertexShader.GetVertexShader() : VertexShader.GetVertexShader()
2574 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ToonPixelShader.GetPixelShader()
2576 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
2578 Вызывает SetShaderParameters(RHICmdList, ToonPixelShader, ToonPixelShader.GetPixelShader(), *ToonPassParameters)
2580 Если (bEnableSubstrateTiledPass)
2582   Вызывает check(Substrate::IsSubstrateEnabled())
2583   Объявляет — Substrate::FSubstrateTilePassVS::FParameters VSParameters = Substrate::SetTileParameters(View, SubstrateTileType, GraphicsPSOInit.PrimitiveType);
2584   Вызывает SetShaderParameters(RHICmdList, TileVertexShader, TileVertexShader.GetVertexShader(), VSParameters)
2586   Вызывает RHICmdList.DrawPrimitiveIndirect(VSParameters.TileIndirectBuffer->GetIndirectRHICallBuffer(), Substrate::TileTypeDrawIndirectArgOffset(SubstrateTileType))
2588 Иначе
2590   Объявляет — FDeferredLightVS::FParameters VSParameters2 = FDeferredLightVS::GetParameters(View);
2591   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters2)
2593   Вызывает DrawRectangle( RHICmdList, 0, 0, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Min.X, View.ViewRect.Min.Y, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Size(), View.GetSceneTexturesConfig().Extent, VertexShader, EDRF_UseTriangleOptimization)
```

<a id="sym-1532585"></a>

## RenderLightArrayForOverlapViewmode

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2613 · function

```
void RenderLightArrayForOverlapViewmode(FRDGBuilder & GraphBuilder,const FScene * Scene,const TArray<FViewInfo> & Views,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef LightingChannelsTexture,const FSceneLightInfoArray & LightArray)
```

AST · строки 2613–2646

```
2621 Перебор — for (const FLightSceneInfoCompact& LightSceneInfoCompact : LightArray)
2623   Объявляет — const FLightSceneInfo* LightSceneInfo = LightSceneInfoCompact.LightSceneInfo;
2626   Если (LightSceneInfoCompact.Color.IsAlmostBlack())
2628     Переходит к следующей итерации — continue;
2632   Если (!LightSceneInfo->Proxy->HasStaticShadowing() || LightSceneInfo->Proxy->HasStaticLighting() || !LightSceneInfo->Proxy->CastsStaticShadow())
2636     Переходит к следующей итерации — continue;
2640   Перебор — for (const FViewInfo& View : Views)
2642     Вызывает SCOPED_GPU_MASK(GraphBuilder.RHICmdList, View.GPUMask)
2643     Вызывает RenderLight(GraphBuilder, Scene, View, SceneTextures, LightSceneInfo, nullptr, LightingChannelsTexture, true /*bRenderOverlap*/, false /*bCloudShadow*/, false/*bIsCompatibleWithLightFunctionAtlas*/)
```

<a id="sym-1532586"></a>

## FDeferredShadingSceneRenderer::RenderStationaryLightOverlap

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2648 · function

```
void FDeferredShadingSceneRenderer::RenderStationaryLightOverlap(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef LightingChannelsTexture)
```

AST · строки 2648–2664

```
2653 Если (Scene->bIsEditorScene)
2656   Вызывает AddClearRenderTargetPass(GraphBuilder, SceneTextures.Color.Target, FLinearColor::Black)
2658   Вызывает RenderLightArrayForOverlapViewmode(GraphBuilder, Scene, Views, SceneTextures, LightingChannelsTexture, Scene->Lights)
2662   Вызывает RenderLightArrayForOverlapViewmode(GraphBuilder, Scene, Views, SceneTextures, LightingChannelsTexture, Scene->InvisibleLights)
```

<a id="sym-1532587"></a>

## InternalSetBoundingGeometryRasterizerState

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2666 · function

```
void InternalSetBoundingGeometryRasterizerState(FGraphicsPipelineStateInitializer & GraphicsPSOInit,bool bReverseCulling,bool bCameraInsideLightGeometry)
```

AST · строки 2666–2678

```
2668 Если (bCameraInsideLightGeometry)
2671   Записывает в GraphicsPSOInit.RasterizerState значение bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI()
2673 Иначе
2676   Записывает в GraphicsPSOInit.RasterizerState значение bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI()
```

<a id="sym-1532588"></a>

## GetSubstrateTiledDepthStencilStateNoDepthTest

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2681 · function

```
void GetSubstrateTiledDepthStencilStateNoDepthTest(ESubstrateTileType InTileType,FGraphicsPipelineStateInitializer & GraphicsPSOInit,uint32 & OutStencilRef)
```

Возвращает результат Substrate::GetSubstrateTiledDepthStencilStateRead с аргументами InTileType, CF_Always, GraphicsPSOInit, OutStencilRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2681–2684

```
2683 Возвращает Substrate::GetSubstrateTiledDepthStencilStateRead(InTileType, CF_Always, GraphicsPSOInit, OutStencilRef)
```

<a id="sym-1532589"></a>

## InternalSetBoundingGeometryDepthState

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2687 · function

```
uint32 InternalSetBoundingGeometryDepthState(FGraphicsPipelineStateInitializer & GraphicsPSOInit,ESubstrateTileType TileType)
```

AST · строки 2687–2701

```
2691 Объявляет — uint32 StencilRef = 0u;
2692 Если (TileType != ESubstrateTileType::ECount)
2694   Вызывает Substrate::GetSubstrateTiledDepthStencilStateRead(TileType, CompareFunction, GraphicsPSOInit, StencilRef)
2696 Иначе
2698   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CompareFunction>::GetRHI()
2700 Возвращает StencilRef
```

<a id="sym-1532590"></a>

## SetBoundingGeometryRasterizerAndDepthState

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2704 · function

```
uint32 SetBoundingGeometryRasterizerAndDepthState(FGraphicsPipelineStateInitializer & GraphicsPSOInit,bool bReverseCulling,bool bCameraInsideLightGeometry,ESubstrateTileType TileType)
```

AST · строки 2704–2718

```
2706 Объявляет — uint32 StencilRef = 0u;
2707 Вызывает InternalSetBoundingGeometryRasterizerState(GraphicsPSOInit, bReverseCulling, bCameraInsideLightGeometry)
2708 Если (bCameraInsideLightGeometry)
2710   Записывает в StencilRef значение InternalSetBoundingGeometryDepthState<CF_Always>(GraphicsPSOInit, TileType)
2712 Иначе
2714   Записывает в StencilRef значение InternalSetBoundingGeometryDepthState<CF_DepthNearOrEqual>(GraphicsPSOInit, TileType)
2717 Возвращает StencilRef
```

<a id="sym-1532591"></a>

## CalculateLightNearFarDepthFromBounds

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2721 · function

```
void CalculateLightNearFarDepthFromBounds(const FViewInfo & View,const FSphere & LightBounds,float & NearDepth,float & FarDepth)
```

AST · строки 2721–2749

```
2723 Объявляет — const FMatrix ViewProjection = View.ViewMatrices.GetWorldToClip();
2724 Объявляет — const FVector ViewDirection = View.GetViewDirection();
2727 Объявляет — const FVector FarPoint = LightBounds.Center + LightBounds.W * ViewDirection;
2728 Объявляет — const FVector4 FarPoint4 = FVector4(FarPoint, 1.f);
2729 Объявляет — const FVector4 FarPoint4Clip = ViewProjection.TransformFVector4(FarPoint4);
2730 Записывает в FarDepth значение FarPoint4Clip.Z / FarPoint4Clip.W
2733 Объявляет — const FVector NearPoint = LightBounds.Center - LightBounds.W * ViewDirection;
2734 Объявляет — const FVector4 NearPoint4 = FVector4(NearPoint, 1.f);
2735 Объявляет — const FVector4 NearPoint4Clip = ViewProjection.TransformFVector4(NearPoint4);
2736 Записывает в NearDepth значение NearPoint4Clip.Z / NearPoint4Clip.W
2740 Если (NearPoint4Clip.W < 0)
2741   Записывает в NearDepth значение 1
2743 Если (FarPoint4Clip.W < 0)
2744   Записывает в FarDepth значение 1
2746 Записывает в NearDepth значение FMath::Clamp(NearDepth, 0.0f, 1.0f)
2747 Записывает в FarDepth значение FMath::Clamp(FarDepth, 0.0f, 1.0f)
```

<a id="sym-1532592"></a>

## CreateDeferredLightUniformBuffer

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2751 · function

```
TRDGUniformBufferRef<FDeferredLightUniformStruct> CreateDeferredLightUniformBuffer(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FLightSceneInfo & LightSceneInfo)
```

AST · строки 2751–2756

```
2753 Объявляет — auto* DeferredLightStruct = GraphBuilder.AllocParameters<FDeferredLightUniformStruct>();
2754 Записывает в *DeferredLightStruct значение GetDeferredLightParameters(View, LightSceneInfo, LightFunctionAtlas::IsEnabled(View, ELightFunctionAtlasSystem::DeferredLighting))
2755 Возвращает GraphBuilder.CreateUniformBuffer(DeferredLightStruct)
```

<a id="sym-1532593"></a>

## CreateDeferredLightUniformBuffer

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2758 · function

```
TRDGUniformBufferRef<FDeferredLightUniformStruct> CreateDeferredLightUniformBuffer(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FSimpleLightEntry & SimpleLight,const FVector & SimpleLightPosition)
```

AST · строки 2758–2763

```
2760 Объявляет — auto* DeferredLightStruct = GraphBuilder.AllocParameters<FDeferredLightUniformStruct>();
2761 Записывает в *DeferredLightStruct значение GetSimpleDeferredLightParameters(View, SimpleLight, SimpleLightPosition)
2762 Возвращает GraphBuilder.CreateUniformBuffer(DeferredLightStruct)
```

<a id="sym-1532594"></a>

## MayRenderSubstrateToon

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2765 · function

```
bool MayRenderSubstrateToon(ESubstrateTileType SubstrateTileType)
```

AST · строки 2765–2771

```
2767 Объявляет — static const bool bSubstrateEnable = Substrate::IsSubstrateEnabled();
2768 Объявляет — static const bool bToonUnifiedDiffuseEnable = IsExperimentalToonUnifiedDiffuseEnabled();
2769 Возвращает bSubstrateEnable && bToonUnifiedDiffuseEnable && (SubstrateTileType == ESubstrateTileType::EComplex || SubstrateTileType == ESubstrateTileType::EComplexSpecial)
```

<a id="sym-1532595"></a>

## GetDeferredLightPSParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2773 · function

```
FDeferredLightPS::FParameters GetDeferredLightPSParameters(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const FLightSceneInfo * LightSceneInfo,FRDGTextureRef SceneColorTexture,FRDGTextureRef SceneDepthTexture,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTexturesUniformBuffer,TRDGUniformBufferRef<FHairStrandsViewUniformParameters> HairStrandsUniformBuffer,FRDGTextureRef ShadowMaskTexture,FRDGTextureRef LightingChannelsTexture,bool bCloudShadow,TRDGUniformBufferRef<FVirtualShadowMapUniformParameters> VirtualShadowMapUniformBuffer=nullptr,FRDGTextureRef ShadowMaskBits=nullptr,int32 VirtualShadowMapId=INDEX_NONE)
```

AST · строки 2773–2854

```
2789 Объявляет — FDeferredLightPS::FParameters Out;
2791 Объявляет — const ELightComponentType LightType = (ELightComponentType)LightSceneInfo->Proxy->GetLightType();
2792 Объявляет — const bool bIsDirectional = LightType == LightType_Directional;
2794 Объявляет — FRDGTextureRef WhiteDummy = GSystemTextures.GetWhiteDummy(GraphBuilder);
2795 Объявляет — FRDGBufferRef BufferDummy = GSystemTextures.GetDefaultBuffer(GraphBuilder, 4, 0u);
2796 Объявляет — FRDGBufferSRVRef BufferDummySRV = GraphBuilder.CreateSRV(BufferDummy, PF_R32_UINT);
2799 Объявляет — const FVolumetricCloudRenderSceneInfo* CloudInfo = bCloudShadow ? Scene->GetVolumetricCloudSceneInfo() : nullptr;
2800 Записывает в Out.SceneTextures значение SceneTexturesUniformBuffer
2801 Записывает в Out.HairStrands значение HairStrandsUniformBuffer
2802 Записывает в Out.ForwardLightStruct значение View.ForwardLightingResources.ForwardLightUniformBuffer
2803 Записывает в Out.Substrate значение Substrate::BindSubstrateGlobalUniformParameters(View)
2804 Записывает в Out.bLightingChannelEnabled значение LightingChannelsTexture ? 1u : 0u
2805 Записывает в Out.LightingChannelsTexture значение LightingChannelsTexture ? LightingChannelsTexture : GSystemTextures.GetZeroUIntDummy(GraphBuilder)
2806 Записывает в Out.LightingChannelsSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2807 Записывает в Out.CloudShadowAO значение GetCloudShadowAOParameters(GraphBuilder, View, CloudInfo)
2808 Записывает в Out.bCloudShadowEnabled значение SetupLightCloudTransmittanceParameters(GraphBuilder, Scene, View, LightSceneInfo, Out.CloudShadow) ? 1 : 0
2809 Записывает в Out.bAtmosphereTransmittanceEnabled значение IsLightAtmospherePerPixelTransmittanceEnabled(Scene, View, LightSceneInfo) ? 1 : 0
2810 Записывает в Out.LightAttenuationTexture значение ShadowMaskTexture ? ShadowMaskTexture : WhiteDummy
2811 Записывает в Out.LightAttenuationTextureSampler значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
2812 Записывает в Out.View значение View.ViewUniformBuffer
2813 Записывает в Out.DeferredLight значение CreateDeferredLightUniformBuffer(GraphBuilder, View, *LightSceneInfo)
2815 Записывает в Out.ScreenShadowMaskSubPixelTexture значение WhiteDummy
2816 Записывает в Out.HairTransmittanceBuffer значение BufferDummySRV
2817 Записывает в Out.HairTransmittanceBufferMaxCount значение 0
2818 Записывает в Out.HairShadowMaskValid значение false
2819 Записывает в Out.ShadowChannelMask значение FVector4f(1, 1, 1, 1)
2821 Записывает в Out.VirtualShadowMap значение VirtualShadowMapUniformBuffer
2822 Записывает в Out.VirtualShadowMapId значение VirtualShadowMapId
2823 Записывает в Out.ShadowMaskBits значение ShadowMaskBits ? ShadowMaskBits : GSystemTextures.GetZeroUIntDummy(GraphBuilder)
2826 Записывает в Out.LightFunctionAtlas значение LightFunctionAtlas::BindGlobalParameters(GraphBuilder, View)
2829 Записывает в Out.RenderTargets[0] значение FRenderTargetBinding(SceneColorTexture, ERenderTargetLoadAction::ELoad)
2830 Если (Substrate::IsOpaqueRoughRefractionEnabled(View.GetShaderPlatform()) && Substrate::UsesSubstrateMaterialBuffer(View.GetShaderPlatform()))
2832   Объявляет — const FSubstrateSceneData& SubstrateSceneData = *View.GetSceneTextures().SubstrateSceneData;
2833   Записывает в Out.RenderTargets[1] значение FRenderTargetBinding(SubstrateSceneData.SeparatedOpaqueRoughRefractionSceneColor, ERenderTargetLoadAction::ELoad)
2834   Записывает в Out.RenderTargets[2] значение FRenderTargetBinding(SubstrateSceneData.SeparatedSubSurfaceSceneColor, ERenderTargetLoadAction::ELoad)
2836 Иначе
2836   Если (UseSeparatedSubsurfaceDiffuse(View.GetShaderPlatform()))
2838     Объявляет — FRDGTextureRef SeparatedSubsurfaceDiffuse = View.GetSceneTextures().SeparatedSubsurfaceDiffuse;
2839     Записывает в Out.RenderTargets[1] значение FRenderTargetBinding(SeparatedSubsurfaceDiffuse, ERenderTargetLoadAction::ELoad)
2842 Если (SceneDepthTexture)
2844   Записывает в Out.RenderTargets.DepthStencil значение FDepthStencilBinding(SceneDepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite)
2847 Если (!VirtualShadowMapUniformBuffer)
2849   Записывает в Out.VirtualShadowMap значение FVirtualShadowMapArray::CreateDummySamplingParameters(GraphBuilder).VirtualShadowMap
2850   Записывает в Out.VirtualShadowMapId значение INDEX_NONE
2853 Возвращает Out
```

<a id="sym-1532596"></a>

## SetupLightGraphicsPSOState

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2856 · function

```
uint32 SetupLightGraphicsPSOState(bool bDirectional,bool bCameraInsideLightGeometry,bool bReverseCulling,ESubstrateTileType SubstrateTileMaterialType,FGraphicsPipelineStateInitializer & GraphicsPSOInit,EShaderPlatform ShaderPlatform)
```

AST · строки 2856–2922

```
2864 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
2865 Если (MayRenderSubstrateToon(SubstrateTileMaterialType))
2867   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState< CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RGB, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RG, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
2873   Вызывает check(!Substrate::IsOpaqueRoughRefractionEnabled(ShaderPlatform))
2875 Иначе
2875   Если (Substrate::IsOpaqueRoughRefractionEnabled(ShaderPlatform))
2877     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState< CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
2882   Иначе
2882     Если (UseSeparatedSubsurfaceDiffuse(ShaderPlatform))
2884       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState< CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One, CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
2888     Иначе
2890       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
2893 Объявляет — uint32 StencilRef = 0;
2894 Если (bDirectional)
2897   Записывает в GraphicsPSOInit.bDepthBounds значение false
2898   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
2899   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
2901   Если (SubstrateTileMaterialType != ESubstrateTileType::ECount && Substrate::IsSubstrateEnabled() && !Substrate::AreLightingPassesTiled())
2904     Записывает в StencilRef значение InternalSetBoundingGeometryDepthState<CF_Always>(GraphicsPSOInit, SubstrateTileMaterialType)
2906   Иначе
2908     Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
2911 Иначе
2915   Записывает в GraphicsPSOInit.bDepthBounds значение GSupportsDepthBoundsTest && GAllowDepthBoundsTest != 0
2917   Записывает в StencilRef значение SetBoundingGeometryRasterizerAndDepthState(GraphicsPSOInit, bReverseCulling, bCameraInsideLightGeometry, SubstrateTileMaterialType)
2918   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
2921 Возвращает StencilRef
```

<a id="sym-1532597"></a>

## GetUberDeferredLightPS

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2924 · function

```
TShaderMapRef<FDeferredLightPS> GetUberDeferredLightPS(FGlobalShaderMap * GlobalShaderMap,EShaderPlatform ShaderPlatform,const FDeferredLightPS::FPermutationDomain & PermutationVector)
```

AST · строки 2924–2932

```
2926 Объявляет — FDeferredLightPS::FPermutationDomain UberPermutationVector = PermutationVector;
2927 Вызывает UberPermutationVector.Set < FDeferredLightPS::FUbershader > (true)
2928 Записывает в UberPermutationVector значение FDeferredLightPS::RemapPermutation(UberPermutationVector, ShaderPlatform)
2929 Объявляет — TShaderMapRef<FDeferredLightPS> UberPixelShader(GlobalShaderMap, UberPermutationVector);
2930 Вызывает check(UberPixelShader.IsValid())
2931 Возвращает UberPixelShader
```

<a id="sym-1532598"></a>

## ValidatePSOPrecacheState

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2934 · function

```
void ValidatePSOPrecacheState(const FGraphicsPipelineStateInitializer & GraphicsPSOInit)
```

AST · строки 2934–2943

```
2936 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
2937   Если (PSOCollectorStats::IsFullPrecachingValidationEnabled())
2939     Объявляет — static const int32 GlobalPSOCollectorIndex = FGlobalPSOCollectorManager::GetIndex(DeferredLightGlobalPSOCollectorName);
2940     Вызывает PSOCollectorStats::CheckGlobalGraphicsPipelineStateInCache(GraphicsPSOInit, GlobalPSOCollectorIndex)
```

<a id="sym-1532599"></a>

## InternalRenderLight

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2947 · function

```
void InternalRenderLight(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const FLightSceneInfo * LightSceneInfo,TShaderType & PixelShader,TShaderType & UberPixelShader,TParametersType * PassParameters,ESubstrateTileType SubstrateTileMaterialType,const TCHAR * ShaderName)
```

AST с фрагментами · строки 2947–3096

```
2958 Объявляет — const FLightSceneProxy* RESTRICT LightProxy = LightSceneInfo->Proxy;
2959 Объявляет — const bool bTransmission = LightProxy->Transmission();
2960 Объявляет — const FSphere LightBounds = LightProxy->GetBoundingSphere();
2961 Объявляет — const ELightComponentType LightType = (ELightComponentType)LightProxy->GetLightType();
2963 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("RenderLight %s: %s", ShaderName, *LightProxy->GetOwnerNameOrLabel()), PassParameters, ERDGPassFlags::Raster, [Scene, &View, PixelShader, UberPixelShader, LightSceneInfo, PassParameters, LightBounds, LightType, SubstrateTileMaterialType](FRDGAsyncTask, FRHICommandList& RHICmdList) { const bool bIsRadial = LightType != LightType_Directional; const bool bEnableSubstrateStencilTest = SubstrateTileMaterialType != ESubstrateTileType::ECount && bIsRadial; FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); const bool bCameraInsideLightGeometry = ((FVector)View.ViewMatrices.GetViewOrigin() - LightBounds.Center).SizeSquared() < FMath::Square(LightBounds.W * 1.05f + View.NearClippingDistance * 2.0f) //const bool bCameraInsideLightGeometry = LightProxy->AffectsBounds( FSphere( View.ViewMatrices.GetViewOrigin(), View.NearClippingDistance * 2.0f ) ) // Always draw backfaces in ortho //@todo - accurate ortho camera / light intersection || !View.IsPerspectiveProjection(); const uint32 StencilRef = SetupLightGraphicsPSOState(LightType == LightType_Directional, bCameraInsideLightGeometry, View.bReverseCulling, SubstrateTileMaterialType, GraphicsPSOInit, View.GetShaderPlatform()); // Set the device viewport for the view. RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f); if (LightType == LightType_Directional) { const bool bEnableSubstrateTiledPass = SubstrateTileMaterialType != ESubstrateTileType::ECount && Substrate::IsSubstrateEnabled() && Substrate::AreLightingPassesTiled(); FDeferredLightVS::FPermutationDomain PermutationVectorVS; PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(false); TShaderMapRef<FDeferredLightVS> VertexShader(View.ShaderMap, PermutationVectorVS); Substrate::FSubstrateTilePassVS::FPermutationDomain VSPermutationVector; VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableDebug >(false); VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableTexCoordScreenVector >(true); VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FClassificationTileSize16 >(Substrate::UseTileSize16()); TShaderMapRef<Substrate::FSubstrateTilePassVS> TileVertexShader(View.ShaderMap, VSPermutationVector); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = bEnableSubstrateTiledPass ? TileVertexShader.GetVertexShader() : VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); TShaderType UsedPixelShader = PixelShader; if (!PrecachePSO(GraphicsPSOInit)) { UsedPixelShader = UberPixelShader; GraphicsPSOInit.BoundShaderState.PixelShaderRHI = UsedPixelShader.GetPixelShader(); ValidatePSOPrecacheState(GraphicsPSOInit); } Substrate::FSubstrateTilePassVS::FParameters VSParameters; if (Substrate::IsSubstrateEnabled()) { VSParameters = Substrate::SetTileParameters(View, SubstrateTileMaterialType, GraphicsPSOInit.PrimitiveType); } SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef); SetShaderParameters(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS); if (bEnableSubstrateTiledPass) { check(Substrate::IsSubstrateEnabled()); SetShaderParameters(RHICmdList, TileVertexShader, TileVertexShader.GetVertexShader(), VSParameters); RHICmdList.DrawPrimitiveIndirect(VSParameters.TileIndirectBuffer->GetIndirectRHICallBuffer(), Substrate::TileTypeDrawIndirectArgOffset(SubstrateTileMaterialType)); } else { FDeferredLightVS::FParameters VSParameters2 = FDeferredLightVS::GetParameters(View); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters2); // Apply the directional light as a full screen quad DrawRectangle( RHICmdList, 0, 0, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Min.X, View.ViewRect.Min.Y, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Size(), View.GetSceneTexturesConfig().Extent, VertexShader, EDRF_UseTriangleOptimization); } } else // Radial light (LightType_Point, LightType_Spot, LightType_Rect) { FDeferredLightVS::FPermutationDomain PermutationVectorVS; PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(true); TShaderMapRef<FDeferredLightVS> VertexShader(View.ShaderMap, PermutationVectorVS); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); TShaderType UsedPixelShader = PixelShader; if (!PrecachePSO(GraphicsPSOInit)) { UsedPixelShader = UberPixelShader; GraphicsPSOInit.BoundShaderState.PixelShaderRHI = UsedPixelShader.GetPixelShader(); ValidatePSOPrecacheState(GraphicsPSOInit); } SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef); SetShaderParameters(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS); FDeferredLightVS::FParameters VSParameters2 = FDeferredLightVS::GetParameters(View, LightSceneInfo); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters2); // Use DBT to allow work culling on shadow lights if (GraphicsPSOInit.bDepthBounds) { // Can use the depth bounds test to skip work for pixels which won't be touched by the light (i.e outside the depth range)
				float NearDepth = 1.f;
				float FarDepth = 0.f;
				CalculateLightNearFarDepthFromBounds(View,LightBounds,NearDepth,FarDepth);
				if (NearDepth <= FarDepth)
				{
					NearDepth = 1.0f;
					FarDepth = 0.0f;
				}

				// UE uses reversed depth, so far < near
				RHICmdList.SetDepthBounds(FarDepth, NearDepth);
			}

			if( LightType == LightType_Point || LightType == LightType_Rect )
			{
				// Apply the point or spot light with some approximate bounding geometry,
				// So we can get speedups from depth testing and not processing pixels outside of the light's influence. StencilingGeometry::DrawSphere(RHICmdList); } else if (LightType == LightType_Spot) { StencilingGeometry::DrawCone(RHICmdList); } } })
```

<a id="sym-1532600"></a>

## InternalRenderLight::__anon2b4cb14f0702

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 2968 · function

```
InternalRenderLight::__anon2b4cb14f0702(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2968–3095

```
2967 Захват лямбды — [Scene, &View, PixelShader, UberPixelShader, LightSceneInfo, PassParameters, LightBounds, LightType, SubstrateTileMaterialType]
2969 Объявляет — const bool bIsRadial = LightType != LightType_Directional;
2970 Объявляет — const bool bEnableSubstrateStencilTest = SubstrateTileMaterialType != ESubstrateTileType::ECount && bIsRadial;
2972 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
2973 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
2975 Объявляет — const bool bCameraInsideLightGeometry = ((FVector)View.ViewMatrices.GetViewOrigin() - LightBounds.Center).SizeSquared() < FMath::Square(LightBounds.W * 1.05f + View.NearClippingDistance * 2.0f) //const bool bCameraInsideLightGeometry = LightProxy->AffectsBounds( FSphere( View.ViewMatrices.GetViewOrigin(), View.NearClippingDistance * 2.0f ) ) // Always draw backfaces in ortho //@todo - accurate ortho camera / light intersection || !View.IsPerspectiveProjection();
2981 Объявляет — const uint32 StencilRef = SetupLightGraphicsPSOState(LightType == LightType_Directional, bCameraInsideLightGeometry, View.bReverseCulling, SubstrateTileMaterialType, GraphicsPSOInit, View.GetShaderPlatform());
2984 Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f)
2986 Если (LightType == LightType_Directional)
2988   Объявляет — const bool bEnableSubstrateTiledPass = SubstrateTileMaterialType != ESubstrateTileType::ECount && Substrate::IsSubstrateEnabled() && Substrate::AreLightingPassesTiled();
2990   Объявляет — FDeferredLightVS::FPermutationDomain PermutationVectorVS;
2991   Вызывает PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(false)
2992   Объявляет — TShaderMapRef<FDeferredLightVS> VertexShader(View.ShaderMap, PermutationVectorVS);
2994   Объявляет — Substrate::FSubstrateTilePassVS::FPermutationDomain VSPermutationVector;
2995   Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableDebug >(false)
2996   Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableTexCoordScreenVector >(true)
2997   Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FClassificationTileSize16 >(Substrate::UseTileSize16())
2998   Объявляет — TShaderMapRef<Substrate::FSubstrateTilePassVS> TileVertexShader(View.ShaderMap, VSPermutationVector);
3000   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение bEnableSubstrateTiledPass ? TileVertexShader.GetVertexShader() : VertexShader.GetVertexShader()
3001   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
3003   Объявляет — TShaderType UsedPixelShader = PixelShader;
3004   Если (!PrecachePSO(GraphicsPSOInit))
3006     Записывает в UsedPixelShader значение UberPixelShader
3007     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение UsedPixelShader.GetPixelShader()
3008     Вызывает ValidatePSOPrecacheState(GraphicsPSOInit)
3011   Объявляет — Substrate::FSubstrateTilePassVS::FParameters VSParameters;
3012   Если (Substrate::IsSubstrateEnabled())
3014     Записывает в VSParameters значение Substrate::SetTileParameters(View, SubstrateTileMaterialType, GraphicsPSOInit.PrimitiveType)
3017   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
3018   Вызывает SetShaderParameters(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS)
3020   Если (bEnableSubstrateTiledPass)
3022     Вызывает check(Substrate::IsSubstrateEnabled())
3023     Вызывает SetShaderParameters(RHICmdList, TileVertexShader, TileVertexShader.GetVertexShader(), VSParameters)
3024     Вызывает RHICmdList.DrawPrimitiveIndirect(VSParameters.TileIndirectBuffer->GetIndirectRHICallBuffer(), Substrate::TileTypeDrawIndirectArgOffset(SubstrateTileMaterialType))
3026   Иначе
3028     Объявляет — FDeferredLightVS::FParameters VSParameters2 = FDeferredLightVS::GetParameters(View);
3029     Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters2)
3032     Вызывает DrawRectangle( RHICmdList, 0, 0, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Min.X, View.ViewRect.Min.Y, View.ViewRect.Width(), View.ViewRect.Height(), View.ViewRect.Size(), View.GetSceneTexturesConfig().Extent, VertexShader, EDRF_UseTriangleOptimization)
3044 Иначе
3046   Объявляет — FDeferredLightVS::FPermutationDomain PermutationVectorVS;
3047   Вызывает PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(true)
3048   Объявляет — TShaderMapRef<FDeferredLightVS> VertexShader(View.ShaderMap, PermutationVectorVS);
3050   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
3051   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
3053   Объявляет — TShaderType UsedPixelShader = PixelShader;
3054   Если (!PrecachePSO(GraphicsPSOInit))
3056     Записывает в UsedPixelShader значение UberPixelShader
3057     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение UsedPixelShader.GetPixelShader()
3058     Вызывает ValidatePSOPrecacheState(GraphicsPSOInit)
3061   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
3062   Вызывает SetShaderParameters(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS)
3064   Объявляет — FDeferredLightVS::FParameters VSParameters2 = FDeferredLightVS::GetParameters(View, LightSceneInfo);
3065   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters2)
3068   Если (GraphicsPSOInit.bDepthBounds)
3071     Объявляет — float NearDepth = 1.f;
3072     Объявляет — float FarDepth = 0.f;
3073     Вызывает CalculateLightNearFarDepthFromBounds(View,LightBounds,NearDepth,FarDepth)
3074     Если (NearDepth <= FarDepth)
3076       Записывает в NearDepth значение 1.0f
3077       Записывает в FarDepth значение 0.0f
3081     Вызывает RHICmdList.SetDepthBounds(FarDepth, NearDepth)
3084   Если ( LightType == LightType_Point || LightType == LightType_Rect )
3088     Вызывает StencilingGeometry::DrawSphere(RHICmdList)
3090   Иначе
3090     Если (LightType == LightType_Spot)
3092       Вызывает StencilingGeometry::DrawCone(RHICmdList)
```

<a id="sym-1532601"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3102 · function

```
FRenderLightParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FDeferredLightPS::FParameters,PS)
```

Границы Ctags с фрагментами · строки 3102–3337

```
3136 Если (!LightSceneInfo->ShouldRenderLight(View))
3138   Завершает вызов без значения
3141 Вызывает SCOPE_CYCLE_COUNTER(STAT_DirectLightRenderingTime)
3143 Если (bFirstPass)
3145   Вызывает INC_DWORD_STAT(STAT_NumLightsUsingStandardDeferred)
3148 Объявляет — const FLightSceneProxy* RESTRICT LightProxy = LightSceneInfo->Proxy;
3149 Объявляет — const bool bUseIESTexture = View.Family->EngineShowFlags.TexturedLightProfiles && (LightSceneInfo->Proxy->GetIESTextureResource() != 0);
3150 Объявляет — const bool bTransmission = LightProxy->Transmission();
3151 Объявляет — const FSphere LightBounds = LightProxy->GetBoundingSphere();
3152 Объявляет — const ELightComponentType LightType = (ELightComponentType)LightProxy->GetLightType();
3153 Объявляет — const bool bIsRadial = LightType != LightType_Directional;
3154 Объявляет — const bool bUseVirtualShadowMapMask = VirtualShadowMapId != INDEX_NONE && ShadowMaskBits;
3155 Объявляет — const bool bNeedComplexTransmittanceSupport = View.HairCardsMeshElements.Num() && FDeferredLightPS::SupportsHairComplexTransmittance(View.GetShaderPlatform());
3157 Объявляет — const bool bSupportAnisotropyPermutation = ShouldRenderAnisotropicLighting(View);
3159 Вызывает check(!bUseVirtualShadowMapMask || bIsRadial)
3162 Если (bRenderOverlap)
3164   Объявляет — FRenderLightOverlapParameters* PassParameters = GraphBuilder.AllocParameters<FRenderLightOverlapParameters>();
3166   Записывает в PassParameters->PS.bHasValidChannel значение LightSceneInfo->Proxy->GetPreviewShadowMapChannel() == INDEX_NONE ? 0.0f : 1.0f
3167   Записывает в PassParameters->PS.View значение View.ViewUniformBuffer
3168   Записывает в PassParameters->PS.DeferredLight значение CreateDeferredLightUniformBuffer(GraphBuilder, View, *LightSceneInfo)
3169   Записывает в PassParameters->PS.SceneTextures значение SceneTextures.UniformBuffer
3170   Записывает в PassParameters->PS.RenderTargets[0] значение FRenderTargetBinding(SceneTextures.Color.Target, ERenderTargetLoadAction::ELoad)
3171   Если (SceneTextures.Depth.Target)
3173     Записывает в PassParameters->PS.RenderTargets.DepthStencil значение FDepthStencilBinding(SceneTextures.Depth.Target, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite)
3176   Если (bIsRadial)
3178     Записывает в PassParameters->VS значение FDeferredLightVS::GetParameters(View, LightSceneInfo, false)
3180   Иначе
3182     Записывает в PassParameters->VS значение FDeferredLightVS::GetParameters(View, false)
3185   Объявляет — FDeferredLightOverlapPS::FPermutationDomain PermutationVector;
3186   Вызывает PermutationVector.Set<FDeferredLightOverlapPS::FRadialAttenuation>(bIsRadial)
3187   Объявляет — TShaderMapRef<FDeferredLightOverlapPS> PixelShader(View.ShaderMap, PermutationVector);
3188   Вызывает InternalRenderLight(GraphBuilder, Scene, View, LightSceneInfo, PixelShader, PixelShader, PassParameters, ESubstrateTileType::ECount, TEXT("Light::StandardDeferred(Overlap)"))
3191 Иначе
3193   Объявляет — FRenderLightParameters* PassParameters = GraphBuilder.AllocParameters<FRenderLightParameters>();
3195   Записывает в PassParameters->PS значение GetDeferredLightPSParameters( GraphBuilder, Scene, View, LightSceneInfo, SceneTextures.Color.Target, SceneTextures.Depth.Target, SceneTextures.UniformBuffer, View.HairStrandsViewData.UniformBuffer, ScreenShadowMaskTexture, LightingChannelsTexture, bCloudShadow, VirtualShadowMapUniformBuffer, ShadowMaskBits, VirtualShadowMapId)
3199   Если (bIsRadial)
3201     Записывает в PassParameters->VS значение FDeferredLightVS::GetParameters(View, LightSceneInfo, false)
3203   Иначе
3205     Записывает в PassParameters->VS значение FDeferredLightVS::GetParameters(View, false)
3208   Если (Substrate::IsSubstrateEnabled())
3212     Записывает в PassParameters->SubstrateTileSimple значение Substrate::SetTileParameters(GraphBuilder, View, ESubstrateTileType::ESingle)
3213     Записывает в PassParameters->SubstrateTileSingle значение Substrate::SetTileParameters(GraphBuilder, View, ESubstrateTileType::ESimple)
3214     Записывает в PassParameters->SubstrateTileComplex значение Substrate::SetTileParameters(GraphBuilder, View, ESubstrateTileType::EComplex)
3215     Записывает в PassParameters->SubstrateTileSpectialComplex значение Substrate::SetTileParameters(GraphBuilder, View, ESubstrateTileType::EComplexSpecial)
3218   Объявляет — FDeferredLightPS::FPermutationDomain PermutationVector;
3219   Вызывает PermutationVector.Set< FDeferredLightPS::FTransmissionDim >(bTransmission)
3220   Вызывает PermutationVector.Set< FDeferredLightPS::FHairLighting>(0)
3221   Вызывает PermutationVector.Set< FDeferredLightPS::FLightingChannelsDim >(View.bUsesLightingChannels)
3222   Вызывает PermutationVector.Set< FDeferredLightPS::FVisualizeCullingDim >(View.Family->EngineShowFlags.VisualizeLightCulling)
3223   Вызывает PermutationVector.Set< FDeferredLightPS::FVirtualShadowMapMask >(bUseVirtualShadowMapMask)
3224   Вызывает PermutationVector.Set< Substrate::FSubstrateTileType >(0)
3225   Вызывает PermutationVector.Set< FDeferredLightPS::FHairComplexTransmittance >(bNeedComplexTransmittanceSupport)
3226   Вызывает PermutationVector.Set< FDeferredLightPS::FLightFunctionAtlasDim >( LightFunctionAtlas::IsEnabled(View, ELightFunctionAtlasSystem::DeferredLighting) && LightSceneInfo->Proxy->HasValidLightFunctionAtlasSlot() && LightSceneInfo->Proxy->GetLightFunctionMaterial() != nullptr && !View.Family->EngineShowFlags.VisualizeLightCulling && bCanLightUsesAtlasForUnbatchedLight)
3230   Если (bIsRadial)
3232     Вызывает PermutationVector.Set< FDeferredLightPS::FSourceShapeDim >(LightProxy->IsRectLight() ? ELightSourceShape::Rect : ELightSourceShape::Capsule)
3233     Вызывает PermutationVector.Set< FDeferredLightPS::FSourceTextureDim >(LightProxy->IsRectLight() && LightProxy->HasSourceTexture())
3234     Вызывает PermutationVector.Set< FDeferredLightPS::FIESProfileDim >(bUseIESTexture)
3235     Вызывает PermutationVector.Set< FDeferredLightPS::FAnistropicMaterials >(bSupportAnisotropyPermutation && !LightSceneInfo->Proxy->IsRectLight())
3236     Вызывает PermutationVector.Set< FDeferredLightPS::FAtmosphereTransmittance >(false)
3237     Вызывает PermutationVector.Set< FDeferredLightPS::FCloudTransmittance >(false)
3239   Иначе
3241     Вызывает PermutationVector.Set< FDeferredLightPS::FSourceShapeDim >(ELightSourceShape::Directional)
3242     Вызывает PermutationVector.Set< FDeferredLightPS::FSourceTextureDim >(false)
3243     Вызывает PermutationVector.Set< FDeferredLightPS::FIESProfileDim >(false)
3244     Вызывает PermutationVector.Set< FDeferredLightPS::FAnistropicMaterials >(bSupportAnisotropyPermutation)
3246     Вызывает PermutationVector.Set< FDeferredLightPS::FAtmosphereTransmittance >(PassParameters->PS.bAtmosphereTransmittanceEnabled > 0)
3247     Вызывает PermutationVector.Set< FDeferredLightPS::FCloudTransmittance >(PassParameters->PS.bCloudShadowEnabled > 0)
3254   Если (Substrate::IsSubstrateEnabled())
3256     Объявляет — const auto ShouldRenderTileType = [&View, SubstrateTileType](ESubstrateTileType InTileType) { return (InTileType == SubstrateTileType || SubstrateTileType == ESubstrateTileType::ECount) && Substrate::GetSubstrateUsesTileType(View, InTileType); };
3261     Объявляет — FRenderLightParameters* PassParametersForToon = nullptr;
3262     Объявляет — const auto SelectComplexPassParameters = [&PassParametersForToon, &PassParameters, &GraphBuilder, &View](ESubstrateTileType InTileType) { if (MayRenderSubstrateToon(InTileType)) { if(PassParametersForToon == nullptr) { // Copy the parameters once for all the tile types that can render PassParametersForToon = GraphBuilder.AllocParameters<FRenderLightParameters>(); *PassParametersForToon = *PassParameters; // And setup the needed toon render target const FSubstrateSceneData& SubstrateSceneData = *View.GetSceneTextures().SubstrateSceneData; PassParametersForToon->PS.RenderTargets[1] = FRenderTargetBinding(SubstrateSceneData.SubstrateSceneToonData0, ERenderTargetLoadAction::ELoad); PassParametersForToon->PS.RenderTargets[2] = FRenderTargetBinding(SubstrateSceneData.SubstrateSceneToonData1, ERenderTargetLoadAction::ELoad); // As of today, OpaqueRoughRefraction cannot be used together with experimental toon features. This is reflected in the implementation of IsOpaqueRoughRefractionEnabled(). check(!Substrate::IsOpaqueRoughRefractionEnabled(View.GetShaderPlatform())); } return PassParametersForToon; } return PassParameters; };
3284     Если (ShouldRenderTileType(ESubstrateTileType::EComplexSpecial))
3286       Объявляет — const ESubstrateTileType TileType = ESubstrateTileType::EComplexSpecial;
3287       Вызывает PermutationVector.Set<Substrate::FSubstrateTileType>(TileType)
3288       Объявляет — FDeferredLightPS::FPermutationDomain PermutationVectorRemap = FDeferredLightPS::RemapPermutation(PermutationVector, View.GetShaderPlatform());
3289       Объявляет — TShaderMapRef< FDeferredLightPS > PixelShader(View.ShaderMap, PermutationVectorRemap);
3290       Объявляет — TShaderMapRef< FDeferredLightPS > UberPixelShader = GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVectorRemap);
3292       Объявляет — FRenderLightParameters* SelectedPassParameters = SelectComplexPassParameters(TileType);
3293       Вызывает InternalRenderLight(GraphBuilder, Scene, View, LightSceneInfo, PixelShader, UberPixelShader, SelectedPassParameters, TileType, TEXT("Light::StandardDeferred(ComplexSpecial)"))
3295     Если (ShouldRenderTileType(ESubstrateTileType::EComplex))
3297       Объявляет — const ESubstrateTileType TileType = ESubstrateTileType::EComplex;
3298       Вызывает PermutationVector.Set<Substrate::FSubstrateTileType>(TileType)
3299       Объявляет — FDeferredLightPS::FPermutationDomain PermutationVectorRemap = FDeferredLightPS::RemapPermutation(PermutationVector, View.GetShaderPlatform());
3300       Объявляет — TShaderMapRef< FDeferredLightPS > PixelShader(View.ShaderMap, PermutationVectorRemap);
3301       Объявляет — TShaderMapRef< FDeferredLightPS > UberPixelShader = GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVectorRemap);
3303       Объявляет — FRenderLightParameters* SelectedPassParameters = SelectComplexPassParameters(TileType);
3304       Вызывает InternalRenderLight(GraphBuilder, Scene, View, LightSceneInfo, PixelShader, UberPixelShader, SelectedPassParameters, TileType, TEXT("Light::StandardDeferred(Complex)"))
3306     Если (ShouldRenderTileType(ESubstrateTileType::ESingle))
3308       Объявляет — const ESubstrateTileType TileType = ESubstrateTileType::ESingle;
3309       Вызывает PermutationVector.Set<Substrate::FSubstrateTileType>(TileType)
3310       Объявляет — FDeferredLightPS::FPermutationDomain PermutationVectorRemap = FDeferredLightPS::RemapPermutation(PermutationVector, View.GetShaderPlatform());
3311       Объявляет — TShaderMapRef< FDeferredLightPS > PixelShader(View.ShaderMap, PermutationVectorRemap);
3312       Объявляет — TShaderMapRef< FDeferredLightPS > UberPixelShader = GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVectorRemap);
3314       Вызывает InternalRenderLight(GraphBuilder, Scene, View, LightSceneInfo, PixelShader, UberPixelShader, PassParameters, TileType, TEXT("Light::StandardDeferred(Single)"))
3316     Если (ShouldRenderTileType(ESubstrateTileType::ESimple))
3318       Объявляет — const ESubstrateTileType TileType = ESubstrateTileType::ESimple;
3319       Вызывает PermutationVector.Set<Substrate::FSubstrateTileType>(TileType)
3320       Объявляет — FDeferredLightPS::FPermutationDomain PermutationVectorRemap = FDeferredLightPS::RemapPermutation(PermutationVector, View.GetShaderPlatform());
3321       Объявляет — TShaderMapRef< FDeferredLightPS > PixelShader(View.ShaderMap, PermutationVectorRemap);
3322       Объявляет — TShaderMapRef< FDeferredLightPS > UberPixelShader = GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVectorRemap);
3324       Вызывает InternalRenderLight(GraphBuilder, Scene, View, LightSceneInfo, PixelShader, UberPixelShader, PassParameters, TileType, TEXT("Light::StandardDeferred(Simple)"))
3327   Иначе
3329     Вызывает PermutationVector.Set< Substrate::FSubstrateTileType>(0)
3330     Записывает в PermutationVector значение FDeferredLightPS::RemapPermutation(PermutationVector, View.GetShaderPlatform())
3331     Объявляет — TShaderMapRef< FDeferredLightPS > PixelShader(View.ShaderMap, PermutationVector);
3332     Объявляет — TShaderMapRef< FDeferredLightPS > UberPixelShader = GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVector);
3334     Вызывает InternalRenderLight(GraphBuilder, Scene, View, LightSceneInfo, PixelShader, UberPixelShader, PassParameters, ESubstrateTileType::ECount, TEXT("Light::StandardDeferred"))
```

<a id="sym-1532602"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anon2b4cb14f0802

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3257 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anon2b4cb14f0802(ESubstrateTileType InTileType)
```

Лямбда AST · строки 3257–3259

```
3256 Захват лямбды — [&View, SubstrateTileType]
3258 Возвращает (InTileType == SubstrateTileType || SubstrateTileType == ESubstrateTileType::ECount) && Substrate::GetSubstrateUsesTileType(View, InTileType)
```

<a id="sym-1532603"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anon2b4cb14f0902

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3263 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anon2b4cb14f0902(ESubstrateTileType InTileType)
```

Лямбда AST · строки 3263–3282

```
3262 Захват лямбды — [&PassParametersForToon, &PassParameters, &GraphBuilder, &View]
3264 Если (MayRenderSubstrateToon(InTileType))
3266   Если (PassParametersForToon == nullptr)
3269     Записывает в PassParametersForToon значение GraphBuilder.AllocParameters<FRenderLightParameters>()
3270     Записывает в *PassParametersForToon значение *PassParameters
3272     Объявляет — const FSubstrateSceneData& SubstrateSceneData = *View.GetSceneTextures().SubstrateSceneData;
3273     Записывает в PassParametersForToon->PS.RenderTargets[1] значение FRenderTargetBinding(SubstrateSceneData.SubstrateSceneToonData0, ERenderTargetLoadAction::ELoad)
3274     Записывает в PassParametersForToon->PS.RenderTargets[2] значение FRenderTargetBinding(SubstrateSceneData.SubstrateSceneToonData1, ERenderTargetLoadAction::ELoad)
3276     Вызывает check(!Substrate::IsOpaqueRoughRefractionEnabled(View.GetShaderPlatform()))
3279   Возвращает PassParametersForToon
3281 Возвращает PassParameters
```

<a id="sym-1532604"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3341 · function

```
FRenderLightForHairParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FDeferredLightHairVS::FParameters,VS)
```

Границы Ctags · строки 3341–3353

```
3347 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Max, BF_One, BF_One>::GetRHI()
3348 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
3349 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
3350 Записывает в GraphicsPSOInit.bDepthBounds значение false
3351 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
3352 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
```

<a id="sym-1532605"></a>

## FDeferredShadingSceneRenderer::RenderLightForHair

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3355 · function

```
void FDeferredShadingSceneRenderer::RenderLightForHair(FRDGBuilder & GraphBuilder,FViewInfo & View,const FMinimalSceneTextures & SceneTextures,const FLightSceneInfo * LightSceneInfo,FRDGTextureRef HairShadowMaskTexture,FRDGTextureRef LightingChannelsTexture,const FHairStrandsTransmittanceMaskData & InTransmittanceMaskData,const bool bForwardRendering,const bool bCanLightUsesAtlasForUnbatchedLight,TRDGUniformBufferRef<FVirtualShadowMapUniformParameters> VirtualShadowMapUniformBuffer,FRDGTextureRef ShadowMaskBits,int32 VirtualShadowMapId)
```

AST · строки 3355–3493

```
3370 Объявляет — const bool bHairRenderingEnabled = HairStrands::HasViewHairStrandsData(View);
3371 Если (!bHairRenderingEnabled || !LightSceneInfo->ShouldRenderLight(View) || View.HairStrandsViewData.VisibilityData.SampleLightingTexture == nullptr || View.Family->EngineShowFlags.VisualizeLightCulling)
3373   Завершает вызов без значения
3377 Вызывает check(InTransmittanceMaskData.TransmittanceMask)
3379 Вызывает SCOPE_CYCLE_COUNTER(STAT_DirectLightRenderingTime)
3380 Вызывает INC_DWORD_STAT(STAT_NumLightsUsingStandardDeferred)
3381 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
3383 Объявляет — const bool bIsDirectional = LightSceneInfo->Proxy->GetLightType() == LightType_Directional;
3384 Объявляет — const bool bCloudShadow = bIsDirectional;
3385 Объявляет — const bool bUseVirtualShadowMapMask = VirtualShadowMapId != INDEX_NONE && ShadowMaskBits;
3387 Объявляет — FRenderLightForHairParameters* PassParameters = GraphBuilder.AllocParameters<FRenderLightForHairParameters>();
3389 Записывает в PassParameters->VS.HairStrands значение HairStrands::BindHairStrandsViewUniformParameters(View)
3391 Записывает в PassParameters->PS значение GetDeferredLightPSParameters( GraphBuilder, Scene, View, LightSceneInfo, SceneTextures.Color.Target, SceneTextures.Depth.Target, SceneTextures.UniformBuffer, HairStrands::BindHairStrandsViewUniformParameters(View), HairShadowMaskTexture, LightingChannelsTexture, bCloudShadow, VirtualShadowMapUniformBuffer, ShadowMaskBits, VirtualShadowMapId)
3408 Объявляет — const FIntPoint SampleLightingViewportResolution = View.HairStrandsViewData.VisibilityData.SampleLightingViewportResolution;
3409 Записывает в PassParameters->PS.HairTransmittanceBuffer значение GraphBuilder.CreateSRV(InTransmittanceMaskData.TransmittanceMask, FHairStrandsTransmittanceMaskData::Format)
3410 Записывает в PassParameters->PS.HairTransmittanceBufferMaxCount значение InTransmittanceMaskData.TransmittanceMask ? InTransmittanceMaskData.TransmittanceMask->Desc.NumElements : 0
3411 Записывает в PassParameters->PS.ShadowChannelMask значение FVector4f(1, 1, 1, 1)
3412 Записывает в PassParameters->PS.LightSceneId значение LightSceneInfo->Id.GetIndex()
3413 Если (HairShadowMaskTexture)
3415   Записывает в PassParameters->PS.ScreenShadowMaskSubPixelTexture значение HairShadowMaskTexture
3416   Записывает в PassParameters->PS.HairShadowMaskValid значение true
3418 Если (bForwardRendering)
3420   Записывает в PassParameters->PS.ShadowChannelMask значение FVector4f(0, 0, 0, 0)
3421   Записывает в PassParameters->PS.ShadowChannelMask[FMath::Clamp(LightSceneInfo->GetDynamicShadowMapChannel(), 0, 3)] значение 1.f
3423 Записывает в PassParameters->PS.RenderTargets[0] значение FRenderTargetBinding(View.HairStrandsViewData.VisibilityData.SampleLightingTexture, ERenderTargetLoadAction::ELoad)
3424 Записывает в PassParameters->PS.RenderTargets[1] значение FRenderTargetBinding()
3425 Записывает в PassParameters->PS.RenderTargets[2] значение FRenderTargetBinding()
3426 Записывает в PassParameters->PS.RenderTargets.DepthStencil значение FDepthStencilBinding(nullptr, ERenderTargetLoadAction::ENoAction, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthNop_StencilNop)
3428 Объявляет — FDeferredLightPS::FPermutationDomain PermutationVector;
3429 Вызывает PermutationVector.Set< FDeferredLightPS::FLightingChannelsDim >(View.bUsesLightingChannels)
3430 Вызывает PermutationVector.Set< FDeferredLightPS::FVisualizeCullingDim >(false)
3431 Вызывает PermutationVector.Set< FDeferredLightPS::FTransmissionDim >(false)
3432 Вызывает PermutationVector.Set< FDeferredLightPS::FHairLighting>(1)
3433 Вызывает PermutationVector.Set< FDeferredLightPS::FHairComplexTransmittance>(true)
3434 Вызывает PermutationVector.Set< FDeferredLightPS::FVirtualShadowMapMask >(bUseVirtualShadowMapMask)
3435 Вызывает PermutationVector.Set< Substrate::FSubstrateTileType>(Substrate::IsSubstrateEnabled() ? ESubstrateTileType::EComplex : 0)
3436 Вызывает PermutationVector.Set< FDeferredLightPS::FLightFunctionAtlasDim >( LightFunctionAtlas::IsEnabled(View, ELightFunctionAtlasSystem::DeferredLighting) && LightSceneInfo->Proxy->HasValidLightFunctionAtlasSlot() && LightSceneInfo->Proxy->GetLightFunctionMaterial() != nullptr && !View.Family->EngineShowFlags.VisualizeLightCulling && bCanLightUsesAtlasForUnbatchedLight)
3439 Если (bIsDirectional)
3441   Вызывает PermutationVector.Set< FDeferredLightPS::FSourceShapeDim >(ELightSourceShape::Directional)
3442   Вызывает PermutationVector.Set< FDeferredLightPS::FSourceTextureDim >(false)
3443   Вызывает PermutationVector.Set< FDeferredLightPS::FIESProfileDim >(false)
3444   Вызывает PermutationVector.Set< FDeferredLightPS::FAtmosphereTransmittance >(PassParameters->PS.bAtmosphereTransmittanceEnabled > 0.f)
3445   Вызывает PermutationVector.Set< FDeferredLightPS::FCloudTransmittance >(PassParameters->PS.bCloudShadowEnabled > 0.f)
3447 Иначе
3449   Объявляет — const bool bUseIESTexture = View.Family->EngineShowFlags.TexturedLightProfiles && LightSceneInfo->Proxy->GetIESTextureResource() != 0;
3450   Вызывает PermutationVector.Set< FDeferredLightPS::FSourceShapeDim >(LightSceneInfo->Proxy->IsRectLight() ? ELightSourceShape::Rect : ELightSourceShape::Capsule)
3451   Вызывает PermutationVector.Set< FDeferredLightPS::FSourceTextureDim >(LightSceneInfo->Proxy->IsRectLight() && LightSceneInfo->Proxy->HasSourceTexture())
3452   Вызывает PermutationVector.Set< FDeferredLightPS::FIESProfileDim >(bUseIESTexture)
3453   Вызывает PermutationVector.Set< FDeferredLightPS::FAtmosphereTransmittance >(false)
3454   Вызывает PermutationVector.Set< FDeferredLightPS::FCloudTransmittance >(false)
3457 Записывает в PermutationVector значение FDeferredLightPS::RemapPermutation(PermutationVector, View.GetShaderPlatform())
3458 Объявляет — TShaderMapRef<FDeferredLightHairVS> VertexShader(View.ShaderMap);
3459 Объявляет — TShaderMapRef<FDeferredLightPS> PixelShader(View.ShaderMap, PermutationVector);
3461 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("StandardDeferredLighting_Hair"), PassParameters, ERDGPassFlags::Raster, [this, VertexShader, PixelShader, PermutationVector, &View, PassParameters, SampleLightingViewportResolution](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(0, 0, 0.0f, SampleLightingViewportResolution.X, SampleLightingViewportResolution.Y, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); SetupLightForHairGraphicsPSOState(GraphicsPSOInit); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); TShaderMapRef< FDeferredLightPS > UsedPixelShader = PixelShader; if (!PrecachePSO(GraphicsPSOInit)) { UsedPixelShader = GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVector); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = UsedPixelShader.GetPixelShader(); ValidatePSOPrecacheState(GraphicsPSOInit); } SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); SetShaderParameters(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS); RHICmdList.SetStreamSource(0, nullptr, 0); RHICmdList.DrawPrimitive(0, 1, 1); })
```

<a id="sym-1532606"></a>

## FDeferredShadingSceneRenderer::RenderLightForHair::__anon2b4cb14f0a02

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3466 · function

```
FDeferredShadingSceneRenderer::RenderLightForHair::__anon2b4cb14f0a02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 3466–3492

```
3465 Захват лямбды — [this, VertexShader, PixelShader, PermutationVector, &View, PassParameters, SampleLightingViewportResolution]
3467 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, SampleLightingViewportResolution.X, SampleLightingViewportResolution.Y, 1.0f)
3469 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
3470 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
3472 Вызывает SetupLightForHairGraphicsPSOState(GraphicsPSOInit)
3474 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
3475 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
3477 Объявляет — TShaderMapRef< FDeferredLightPS > UsedPixelShader = PixelShader;
3478 Если (!PrecachePSO(GraphicsPSOInit))
3480   Записывает в UsedPixelShader значение GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVector)
3481   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение UsedPixelShader.GetPixelShader()
3482   Вызывает ValidatePSOPrecacheState(GraphicsPSOInit)
3485 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
3487 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
3488 Вызывает SetShaderParameters(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS)
3490 Вызывает RHICmdList.SetStreamSource(0, nullptr, 0)
3491 Вызывает RHICmdList.DrawPrimitive(0, 1, 1)
```

<a id="sym-1532607"></a>

## FDeferredShadingSceneRenderer::RenderLightsForHair

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3496 · function

```
void FDeferredShadingSceneRenderer::RenderLightsForHair(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,const FSortedLightSetSceneInfo & SortedLightSet,FRDGTextureRef ScreenShadowMaskSubPixelTexture,FRDGTextureRef LightingChannelsTexture)
```

AST · строки 3496–3548

```
3503 Объявляет — const TArray<FSortedLightSceneInfo, SceneRenderingAllocator>& SortedLights = SortedLightSet.SortedLights;
3504 Объявляет — const int32 UnbatchedLightStart = SortedLightSet.UnbatchedLightStart;
3505 Объявляет — const int32 SimpleLightsEnd = SortedLightSet.SimpleLightsEnd;
3507 Если (ViewFamily.EngineShowFlags.DirectLighting)
3509   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "DirectLighting")
3511   Цикл — for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex)
3513     Объявляет — FViewInfo& View = Views[ViewIndex];
3515     Если (!HairStrands::HasViewHairStrandsData(View))
3517       Переходит к следующей итерации — continue;
3520     Объявляет — FHairStrandsTransmittanceMaskData DummyTransmittanceMaskData = CreateDummyHairStrandsTransmittanceMaskData(GraphBuilder, View.ShaderMap);
3521     Цикл — for (int32 LightIndex = UnbatchedLightStart; LightIndex < SortedLights.Num(); LightIndex++)
3523       Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLights[LightIndex];
3524       Объявляет — const FLightSceneInfo& LightSceneInfo = *SortedLightInfo.LightSceneInfo;
3525       Если (LightSceneInfo.Proxy)
3527         Объявляет — const bool bDrawHairShadow = SortedLightInfo.SortKey.Fields.bShadowed;
3528         Объявляет — FHairStrandsTransmittanceMaskData TransmittanceMaskData = DummyTransmittanceMaskData;
3529         Если (bDrawHairShadow)
3531           Записывает в TransmittanceMaskData значение RenderHairStrandsTransmittanceMask(GraphBuilder, View, ViewIndex, &LightSceneInfo, true, ScreenShadowMaskSubPixelTexture)
3534         Вызывает RenderLightForHair( GraphBuilder, View, SceneTextures, &LightSceneInfo, ScreenShadowMaskSubPixelTexture, LightingChannelsTexture, TransmittanceMaskData, true /*bForwardRendering*/, SortedLightInfo.bIsCompatibleWithLightFunctionAtlas)
```

<a id="sym-1532608"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3551 · function

```
FSimpleLightsStandardDeferredParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FDeferredLightPS::FParameters,PS)
```

Границы Ctags · строки 3551–3611

```
3568 Объявляет — FDeferredLightPS::FParameters Out;
3570 Объявляет — FRDGTextureRef WhiteDummy = GSystemTextures.GetWhiteDummy(GraphBuilder);
3571 Объявляет — FRDGBufferRef BufferDummy = GSystemTextures.GetDefaultBuffer(GraphBuilder, 4, 0u);
3572 Объявляет — FRDGBufferSRVRef BufferDummySRV = GraphBuilder.CreateSRV(BufferDummy, PF_R32_UINT);
3575 Записывает в Out.SceneTextures значение SceneTextures.UniformBuffer
3576 Записывает в Out.HairStrands значение View.HairStrandsViewData.UniformBuffer
3577 Записывает в Out.ForwardLightStruct значение View.ForwardLightingResources.ForwardLightUniformBuffer
3578 Записывает в Out.Substrate значение Substrate::BindSubstrateGlobalUniformParameters(View)
3579 Записывает в Out.bLightingChannelEnabled значение 0u
3580 Записывает в Out.LightingChannelsTexture значение GSystemTextures.GetZeroUIntDummy(GraphBuilder)
3581 Записывает в Out.LightingChannelsSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
3582 Записывает в Out.CloudShadowAO значение GetCloudShadowAOParameters(GraphBuilder, View, nullptr)
3583 Записывает в Out.bCloudShadowEnabled значение SetupLightCloudTransmittanceParameters(GraphBuilder, nullptr, View, nullptr, Out.CloudShadow)
3584 Записывает в Out.bAtmosphereTransmittanceEnabled значение 0
3585 Записывает в Out.LightAttenuationTexture значение WhiteDummy
3586 Записывает в Out.LightAttenuationTextureSampler значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
3587 Записывает в Out.View значение View.ViewUniformBuffer
3588 Записывает в Out.DeferredLight значение CreateDeferredLightUniformBuffer(GraphBuilder, View, SimpleLight, SimpleLightPosition)
3590 Записывает в Out.ScreenShadowMaskSubPixelTexture значение WhiteDummy
3591 Записывает в Out.HairTransmittanceBuffer значение BufferDummySRV
3592 Записывает в Out.HairTransmittanceBufferMaxCount значение 0
3593 Записывает в Out.HairShadowMaskValid значение false
3594 Записывает в Out.ShadowChannelMask значение FVector4f(1, 1, 1, 1)
3596 Записывает в Out.VirtualShadowMap значение FVirtualShadowMapArray::CreateDummySamplingParameters(GraphBuilder).VirtualShadowMap
3597 Записывает в Out.VirtualShadowMapId значение INDEX_NONE
3598 Записывает в Out.ShadowMaskBits значение GSystemTextures.GetZeroUIntDummy(GraphBuilder)
3601 Записывает в Out.LightFunctionAtlas значение LightFunctionAtlas::BindGlobalParameters(GraphBuilder, View)
3604 Записывает в Out.RenderTargets[0] значение FRenderTargetBinding(SceneTextures.Color.Target, ERenderTargetLoadAction::ELoad)
3605 Если (SceneTextures.Depth.Target)
3607   Записывает в Out.RenderTargets.DepthStencil значение FDepthStencilBinding(SceneTextures.Depth.Target, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite)
3610 Возвращает Out
```

<a id="sym-1532609"></a>

## GetRenderLightSimpleParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3613 · function

```
FSimpleLightsStandardDeferredParameters GetRenderLightSimpleParameters(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const FMinimalSceneTextures & SceneTextures,const FSimpleLightEntry & SimpleLight,const FVector & SimpleLightPosition)
```

AST · строки 3613–3631

```
3621 Объявляет — FSimpleLightsStandardDeferredParameters Out;
3623 Записывает в Out.PS значение GetRenderLightSimplePSParameters(GraphBuilder, Scene, View, SceneTextures, SimpleLight, SimpleLightPosition)
3626 Объявляет — FSphere SphereLight;
3627 Записывает в SphereLight.Center значение SimpleLightPosition
3628 Записывает в SphereLight.W значение SimpleLight.Radius
3629 Записывает в Out.VS значение FDeferredLightVS::GetParameters(View, SphereLight, false)
3630 Возвращает Out
```

<a id="sym-1532610"></a>

## GetRenderLightSimpleForHairParameters

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3632 · function

```
FSimpleLightsForHairParameters GetRenderLightSimpleForHairParameters(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const FMinimalSceneTextures & SceneTextures,const FSimpleLightEntry & SimpleLight,const FVector & SimpleLightPosition)
```

AST · строки 3632–3654

```
3640 Объявляет — FSimpleLightsForHairParameters Out;
3642 Записывает в Out.PS значение GetRenderLightSimplePSParameters(GraphBuilder, Scene, View, SceneTextures, SimpleLight, SimpleLightPosition)
3645 Записывает в Out.VS.HairStrands значение HairStrands::BindHairStrandsViewUniformParameters(View)
3648 Записывает в Out.PS.RenderTargets[0] значение FRenderTargetBinding(View.HairStrandsViewData.VisibilityData.SampleLightingTexture, ERenderTargetLoadAction::ELoad)
3649 Записывает в Out.PS.RenderTargets[1] значение FRenderTargetBinding()
3650 Записывает в Out.PS.RenderTargets[2] значение FRenderTargetBinding()
3651 Записывает в Out.PS.RenderTargets.DepthStencil значение FDepthStencilBinding(nullptr, ERenderTargetLoadAction::ENoAction, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthNop_StencilNop)
3653 Возвращает Out
```

<a id="sym-1532611"></a>

## InternalRenderSimpleLightsForHair

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3656 · function

```
void InternalRenderSimpleLightsForHair(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const uint32 ViewIndex,const uint32 NumViews,const FMinimalSceneTextures & SceneTextures,const FSortedLightSetSceneInfo & SortedLightSet)
```

AST · строки 3656–3742

```
3665 Объявляет — FSimpleLightsForHairParameters* PassParameters = GraphBuilder.AllocParameters<FSimpleLightsForHairParameters>();
3666 Записывает в *PassParameters значение GetRenderLightSimpleForHairParameters( GraphBuilder, Scene, View, SceneTextures, SortedLightSet.SimpleLights.InstanceData[0], // Use a dummy light to create the PassParameter buffer. The light data will be FVector(0, 0, 0))
3674 Объявляет — FDeferredLightPS::FPermutationDomain PermutationVector;
3675 Вызывает PermutationVector.Set< FDeferredLightPS::FSourceShapeDim >(ELightSourceShape::Capsule)
3676 Вызывает PermutationVector.Set< FDeferredLightPS::FIESProfileDim >(false)
3677 Вызывает PermutationVector.Set< FDeferredLightPS::FLightFunctionAtlasDim>(false)
3678 Вызывает PermutationVector.Set< FDeferredLightPS::FVisualizeCullingDim >(false)
3679 Вызывает PermutationVector.Set< FDeferredLightPS::FLightingChannelsDim >(false)
3680 Вызывает PermutationVector.Set< FDeferredLightPS::FAnistropicMaterials >(false)
3681 Вызывает PermutationVector.Set< FDeferredLightPS::FTransmissionDim >(false)
3682 Вызывает PermutationVector.Set< FDeferredLightPS::FHairLighting>(1)
3683 Вызывает PermutationVector.Set< FDeferredLightPS::FHairComplexTransmittance>(true /*bNeedComplexTransmittanceSupport*/)
3684 Вызывает PermutationVector.Set< FDeferredLightPS::FAtmosphereTransmittance >(false)
3685 Вызывает PermutationVector.Set< FDeferredLightPS::FCloudTransmittance >(false)
3686 Вызывает PermutationVector.Set< Substrate::FSubstrateTileType>(Substrate::IsSubstrateEnabled() ? ESubstrateTileType::EComplex : 0)
3688 Записывает в PermutationVector значение FDeferredLightPS::RemapPermutation(PermutationVector, View.GetShaderPlatform())
3689 Объявляет — TShaderMapRef<FDeferredLightPS> PixelShader(View.ShaderMap, PermutationVector);
3690 Объявляет — TShaderMapRef<FDeferredLightHairVS> VertexShader(View.ShaderMap);
3692 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("Light::DeferredSimpleLights(Hair)"), PassParameters, ERDGPassFlags::Raster, [&View, &SortedLightSet, ViewIndex, NumViews, PassParameters, PixelShader, VertexShader, PermutationVector](FRDGAsyncTask, FRHICommandList& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); SetupLightForHairGraphicsPSOState(GraphicsPSOInit); // Use additive blending for color GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; const int32 GlobalPSOCollectorIndex = FGlobalPSOCollectorManager::GetIndex(DeferredLightGlobalPSOCollectorName); const FIntPoint SampleLightingViewportResolution = View.HairStrandsViewData.VisibilityData.SampleLightingViewportResolution; RHICmdList.SetViewport(0, 0, 0.0f, SampleLightingViewportResolution.X, SampleLightingViewportResolution.Y, 1.0f); for (int32 SortedLightIndex = 0; SortedLightIndex < SortedLightSet.SimpleLightsEnd; SortedLightIndex++) { const FSortedLightSceneInfo& SortedLightInfo = SortedLightSet.SortedLights[SortedLightIndex]; const int32 SimpleLightIndex = SortedLightInfo.SimpleLightIndex; const FSimpleLightEntry& SimpleLight = SortedLightSet.SimpleLights.InstanceData[SimpleLightIndex]; const FSimpleLightPerViewEntry& SimpleLightPerViewData = SortedLightSet.SimpleLights.GetViewDependentData(SimpleLightIndex, ViewIndex, NumViews); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); TShaderMapRef< FDeferredLightPS > UsedPixelShader = PixelShader; if (!PrecachePSO(GraphicsPSOInit)) { UsedPixelShader = GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVector); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = UsedPixelShader.GetPixelShader(); ValidatePSOPrecacheState(GraphicsPSOInit); } SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0/*StencilRef*/); // Update the light parameters with a custom uniform buffer FDeferredLightUniformStruct DeferredLightUniformsValue = GetSimpleDeferredLightParameters(View, SimpleLight, SimpleLightPerViewData); SetShaderParametersMixed(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS, DeferredLightUniformsValue); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); RHICmdList.SetStreamSource(0, nullptr, 0); RHICmdList.DrawPrimitive(0, 1, 1); } })
```

<a id="sym-1532612"></a>

## InternalRenderSimpleLightsForHair::__anon2b4cb14f0b02

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3697 · function

```
InternalRenderSimpleLightsForHair::__anon2b4cb14f0b02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 3697–3741

```
3696 Захват лямбды — [&View, &SortedLightSet, ViewIndex, NumViews, PassParameters, PixelShader, VertexShader, PermutationVector]
3698 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
3699 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
3701 Вызывает SetupLightForHairGraphicsPSOState(GraphicsPSOInit)
3704 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
3705 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
3707 Объявляет — const int32 GlobalPSOCollectorIndex = FGlobalPSOCollectorManager::GetIndex(DeferredLightGlobalPSOCollectorName);
3708 Объявляет — const FIntPoint SampleLightingViewportResolution = View.HairStrandsViewData.VisibilityData.SampleLightingViewportResolution;
3709 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, SampleLightingViewportResolution.X, SampleLightingViewportResolution.Y, 1.0f)
3711 Цикл — for (int32 SortedLightIndex = 0; SortedLightIndex < SortedLightSet.SimpleLightsEnd; SortedLightIndex++)
3713   Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLightSet.SortedLights[SortedLightIndex];
3715   Объявляет — const int32 SimpleLightIndex = SortedLightInfo.SimpleLightIndex;
3716   Объявляет — const FSimpleLightEntry& SimpleLight = SortedLightSet.SimpleLights.InstanceData[SimpleLightIndex];
3718   Объявляет — const FSimpleLightPerViewEntry& SimpleLightPerViewData = SortedLightSet.SimpleLights.GetViewDependentData(SimpleLightIndex, ViewIndex, NumViews);
3719   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
3720   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
3722   Объявляет — TShaderMapRef< FDeferredLightPS > UsedPixelShader = PixelShader;
3723   Если (!PrecachePSO(GraphicsPSOInit))
3725     Записывает в UsedPixelShader значение GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVector)
3726     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение UsedPixelShader.GetPixelShader()
3727     Вызывает ValidatePSOPrecacheState(GraphicsPSOInit)
3730   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0/*StencilRef*/)
3733   Объявляет — FDeferredLightUniformStruct DeferredLightUniformsValue = GetSimpleDeferredLightParameters(View, SimpleLight, SimpleLightPerViewData);
3735   Вызывает SetShaderParametersMixed(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS, DeferredLightUniformsValue)
3736   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
3738   Вызывает RHICmdList.SetStreamSource(0, nullptr, 0)
3739   Вызывает RHICmdList.DrawPrimitive(0, 1, 1)
```

<a id="sym-1532613"></a>

## InternalRenderSimpleLightsStandardDeferred

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3744 · function

```
void InternalRenderSimpleLightsStandardDeferred(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const uint32 ViewIndex,const uint32 NumViews,const FMinimalSceneTextures & SceneTextures,const FSortedLightSetSceneInfo & SortedLightSet,ESubstrateTileType TileType)
```

AST · строки 3744–3847

```
3754 Объявляет — FSimpleLightsStandardDeferredParameters* PassParameters = GraphBuilder.AllocParameters<FSimpleLightsStandardDeferredParameters>();
3755 Записывает в *PassParameters значение GetRenderLightSimpleParameters( GraphBuilder, Scene, View, SceneTextures, SortedLightSet.SimpleLights.InstanceData[0], // Use a dummy light to create the PassParameter buffer. The light data will be FVector(0, 0, 0))
3763 Объявляет — const bool bNeedComplexTransmittanceSupport = View.HairCardsMeshElements.Num() && FDeferredLightPS::SupportsHairComplexTransmittance(View.GetShaderPlatform());
3765 Объявляет — FDeferredLightPS::FPermutationDomain PermutationVector;
3766 Вызывает PermutationVector.Set< FDeferredLightPS::FSourceShapeDim >(ELightSourceShape::Capsule)
3767 Вызывает PermutationVector.Set< FDeferredLightPS::FIESProfileDim >(false)
3768 Вызывает PermutationVector.Set< FDeferredLightPS::FLightFunctionAtlasDim>(false)
3769 Вызывает PermutationVector.Set< FDeferredLightPS::FVisualizeCullingDim >(View.Family->EngineShowFlags.VisualizeLightCulling)
3770 Вызывает PermutationVector.Set< FDeferredLightPS::FLightingChannelsDim >(false)
3771 Вызывает PermutationVector.Set< FDeferredLightPS::FAnistropicMaterials >(false)
3772 Вызывает PermutationVector.Set< FDeferredLightPS::FTransmissionDim >(false)
3773 Вызывает PermutationVector.Set< FDeferredLightPS::FHairLighting>(0)
3774 Вызывает PermutationVector.Set< FDeferredLightPS::FHairComplexTransmittance>(bNeedComplexTransmittanceSupport)
3775 Вызывает PermutationVector.Set< FDeferredLightPS::FAtmosphereTransmittance >(false)
3776 Вызывает PermutationVector.Set< FDeferredLightPS::FCloudTransmittance >(false)
3777 Вызывает PermutationVector.Set< Substrate::FSubstrateTileType>(TileType != ESubstrateTileType::ECount ? TileType : 0)
3779 Записывает в PermutationVector значение FDeferredLightPS::RemapPermutation(PermutationVector, View.GetShaderPlatform())
3780 Объявляет — TShaderMapRef<FDeferredLightPS> PixelShader(View.ShaderMap, PermutationVector);
3782 Объявляет — FDeferredLightVS::FPermutationDomain PermutationVectorVS;
3783 Вызывает PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(true)
3784 Объявляет — TShaderMapRef<FDeferredLightVS> VertexShader(View.ShaderMap, PermutationVectorVS);
3786 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("Light::DeferredSimpleLights(Substrate:%s,Tile:%s)", Substrate::IsSubstrateEnabled() ? TEXT("True") : TEXT("False"), Substrate::IsSubstrateEnabled() ? ToString(TileType) : TEXT("None")), PassParameters, ERDGPassFlags::Raster, [&View, &SortedLightSet, ViewIndex, NumViews, PassParameters, PixelShader, VertexShader, PermutationVector, TileType](FRDGAsyncTask, FRHICommandList& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); // Use additive blending for color GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; for (int32 SortedLightIndex = 0; SortedLightIndex < SortedLightSet.SimpleLightsEnd; SortedLightIndex++) { const FSortedLightSceneInfo& SortedLightInfo = SortedLightSet.SortedLights[SortedLightIndex]; const int32 SimpleLightIndex = SortedLightInfo.SimpleLightIndex; const FSimpleLightEntry& SimpleLight = SortedLightSet.SimpleLights.InstanceData[SimpleLightIndex]; const FSimpleLightPerViewEntry& SimpleLightPerViewData = SortedLightSet.SimpleLights.GetViewDependentData(SimpleLightIndex, ViewIndex, NumViews); const FSphere LightBounds(SimpleLightPerViewData.Position, SimpleLight.Radius); // Set the device viewport for the view. RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f); const bool bCameraInsideLightGeometry = ((FVector)View.ViewMatrices.GetViewOrigin() - LightBounds.Center).SizeSquared() < FMath::Square(LightBounds.W * 1.05f + View.NearClippingDistance * 2.0f) // Always draw backfaces in ortho //@todo - accurate ortho camera / light intersection || !View.IsPerspectiveProjection(); const uint32 StencilRef = SetBoundingGeometryRasterizerAndDepthState(GraphicsPSOInit, View.bReverseCulling, bCameraInsideLightGeometry, TileType); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector4(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); TShaderMapRef< FDeferredLightPS > UsedPixelShader = PixelShader; if (!PrecachePSO(GraphicsPSOInit)) { UsedPixelShader = GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVector); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = UsedPixelShader.GetPixelShader(); ValidatePSOPrecacheState(GraphicsPSOInit); } SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef); // Update the light parameters with a custom uniform buffer FDeferredLightUniformStruct DeferredLightUniformsValue = GetSimpleDeferredLightParameters(View, SimpleLight, SimpleLightPerViewData); SetShaderParametersMixed(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS, DeferredLightUniformsValue); // Update vertex shader parameters with custom parameters/uniform buffer FDeferredLightVS::FParameters ParametersVS = FDeferredLightVS::GetParameters(View, LightBounds); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), ParametersVS /*PassParameters->VS*/); // Apply the point or spot light with some approximately bounding geometry, // So we can get speedups from depth testing and not processing pixels outside of the light's influence. StencilingGeometry::DrawSphere(RHICmdList); } })
```

<a id="sym-1532614"></a>

## InternalRenderSimpleLightsStandardDeferred::__anon2b4cb14f0c02

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3791 · function

```
InternalRenderSimpleLightsStandardDeferred::__anon2b4cb14f0c02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 3791–3846

```
3790 Захват лямбды — [&View, &SortedLightSet, ViewIndex, NumViews, PassParameters, PixelShader, VertexShader, PermutationVector, TileType]
3792 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
3793 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
3796 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
3797 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
3799 Цикл — for (int32 SortedLightIndex = 0; SortedLightIndex < SortedLightSet.SimpleLightsEnd; SortedLightIndex++)
3801   Объявляет — const FSortedLightSceneInfo& SortedLightInfo = SortedLightSet.SortedLights[SortedLightIndex];
3803   Объявляет — const int32 SimpleLightIndex = SortedLightInfo.SimpleLightIndex;
3804   Объявляет — const FSimpleLightEntry& SimpleLight = SortedLightSet.SimpleLights.InstanceData[SimpleLightIndex];
3806   Объявляет — const FSimpleLightPerViewEntry& SimpleLightPerViewData = SortedLightSet.SimpleLights.GetViewDependentData(SimpleLightIndex, ViewIndex, NumViews);
3807   Объявляет — const FSphere LightBounds(SimpleLightPerViewData.Position, SimpleLight.Radius);
3811   Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f)
3813   Объявляет — const bool bCameraInsideLightGeometry = ((FVector)View.ViewMatrices.GetViewOrigin() - LightBounds.Center).SizeSquared() < FMath::Square(LightBounds.W * 1.05f + View.NearClippingDistance * 2.0f) // Always draw backfaces in ortho //@todo - accurate ortho camera / light intersection || !View.IsPerspectiveProjection();
3818   Объявляет — const uint32 StencilRef = SetBoundingGeometryRasterizerAndDepthState(GraphicsPSOInit, View.bReverseCulling, bCameraInsideLightGeometry, TileType);
3819   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
3820   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
3821   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
3823   Объявляет — TShaderMapRef< FDeferredLightPS > UsedPixelShader = PixelShader;
3824   Если (!PrecachePSO(GraphicsPSOInit))
3826     Записывает в UsedPixelShader значение GetUberDeferredLightPS(View.ShaderMap, View.GetShaderPlatform(), PermutationVector)
3827     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение UsedPixelShader.GetPixelShader()
3828     Вызывает ValidatePSOPrecacheState(GraphicsPSOInit)
3831   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
3834   Объявляет — FDeferredLightUniformStruct DeferredLightUniformsValue = GetSimpleDeferredLightParameters(View, SimpleLight, SimpleLightPerViewData);
3836   Вызывает SetShaderParametersMixed(RHICmdList, UsedPixelShader, UsedPixelShader.GetPixelShader(), PassParameters->PS, DeferredLightUniformsValue)
3839   Объявляет — FDeferredLightVS::FParameters ParametersVS = FDeferredLightVS::GetParameters(View, LightBounds);
3840   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), ParametersVS /*PassParameters->VS*/)
3844   Вызывает StencilingGeometry::DrawSphere(RHICmdList)
```

<a id="sym-1532615"></a>

## FDeferredShadingSceneRenderer::RenderSimpleLightsStandardDeferred

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3849 · function

```
void FDeferredShadingSceneRenderer::RenderSimpleLightsStandardDeferred(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,const FSortedLightSetSceneInfo & SortedLightSet,FSubstrateSceneData & SubstrateSceneData)
```

AST · строки 3849–3910

```
3855 Объявляет — const int32 NumSimpleLights = SortedLightSet.SimpleLightsEnd;
3857 Если (NumSimpleLights == 0)
3859   Завершает вызов без значения
3862 Вызывает SCOPE_CYCLE_COUNTER(STAT_DirectLightRenderingTime)
3863 Вызывает INC_DWORD_STAT_BY(STAT_NumLightsUsingStandardDeferred, NumSimpleLights)
3866 Если (Substrate::IsSubstrateEnabled() && Substrate::GetStencilPassStage() == Substrate::EStencilPassStage::StandaloneAdaptive)
3868   Вызывает Substrate::AddSubstrateStencilPass(GraphBuilder, Scene, Views, SceneTextures, SubstrateSceneData)
3872 Цикл — for (int32 ViewIndex = 0, NumViews = Views.Num(); ViewIndex < NumViews; ViewIndex++)
3874   Объявляет — const FViewInfo& View = Views[ViewIndex];
3876   Если (Substrate::IsSubstrateEnabled())
3878     Если (Substrate::GetSubstrateUsesTileType(View, ESubstrateTileType::EComplexSpecial))
3880       Вызывает InternalRenderSimpleLightsStandardDeferred(GraphBuilder, Scene, View, ViewIndex, NumViews, SceneTextures, SortedLightSet, ESubstrateTileType::EComplexSpecial)
3882     Если (Substrate::GetSubstrateUsesTileType(View, ESubstrateTileType::EComplex))
3884       Вызывает InternalRenderSimpleLightsStandardDeferred(GraphBuilder, Scene, View, ViewIndex, NumViews, SceneTextures, SortedLightSet, ESubstrateTileType::EComplex)
3886     Если (Substrate::GetSubstrateUsesTileType(View, ESubstrateTileType::ESingle))
3888       Вызывает InternalRenderSimpleLightsStandardDeferred(GraphBuilder, Scene, View, ViewIndex, NumViews, SceneTextures, SortedLightSet, ESubstrateTileType::ESingle)
3890     Если (Substrate::GetSubstrateUsesTileType(View, ESubstrateTileType::ESimple))
3892       Вызывает InternalRenderSimpleLightsStandardDeferred(GraphBuilder, Scene, View, ViewIndex, NumViews, SceneTextures, SortedLightSet, ESubstrateTileType::ESimple)
3895   Иначе
3897     Вызывает InternalRenderSimpleLightsStandardDeferred(GraphBuilder, Scene, View, ViewIndex, NumViews, SceneTextures, SortedLightSet, ESubstrateTileType::ECount)
3902 Если (HairStrands::HasViewHairStrandsData(Views) && CVarHairStrandsSimpleLightEnable.GetValueOnRenderThread() > 0)
3904   Цикл — for (int32 ViewIndex = 0, NumViews = Views.Num(); ViewIndex < NumViews; ViewIndex++)
3906     Объявляет — const FViewInfo& View = Views[ViewIndex];
3907     Вызывает InternalRenderSimpleLightsForHair(GraphBuilder, Scene, View, ViewIndex, NumViews, SceneTextures, SortedLightSet)
```

<a id="sym-1532616"></a>

## FCopyStencilToLightingChannelsPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3915 · prototype

```
FCopyStencilToLightingChannelsPS::DECLARE_GLOBAL_SHADER(FCopyStencilToLightingChannelsPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532617"></a>

## FCopyStencilToLightingChannelsPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3916 · prototype

```
FCopyStencilToLightingChannelsPS::SHADER_USE_PARAMETER_STRUCT(FCopyStencilToLightingChannelsPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532618"></a>

## FCopyStencilToLightingChannelsPS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3922 · function

```
FParameters, FCopyStencilToLightingChannelsPS::SHADER_PARAMETER_STRUCT_INCLUDE(FViewShaderParameters,View)
```

Границы Ctags · строки 3922–3939

```
3931 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
3933 Если (!DoesPlatformSupportNanite(Parameters.Platform) && PermutationVector.Get<FNaniteCompositeDim>() != 0)
3935   Возвращает false
3938 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532619"></a>

## FCopyStencilToLightingChannelsPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3941 · function

```
void FCopyStencilToLightingChannelsPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 3941–3946

```
3943 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
3944 Вызывает OutEnvironment.SetDefine(TEXT("STENCIL_LIGHTING_CHANNELS_SHIFT"), STENCIL_LIGHTING_CHANNELS_BIT_ID)
3945 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_R16_UINT)
```

<a id="sym-1532620"></a>

## FDeferredShadingSceneRenderer::CopyStencilToLightingChannelTexture

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 3951 · function

```
FRDGTextureRef FDeferredShadingSceneRenderer::CopyStencilToLightingChannelTexture(FRDGBuilder & GraphBuilder,FRDGTextureSRVRef SceneStencilTexture,const TArrayView<FRDGTextureRef> NaniteShadingMasks)
```

AST · строки 3951–4010

```
3957 Объявляет — bool bNeedToCopyStencilToTexture = false;
3959 Перебор — for (const FViewInfo& View : Views)
3961   Если (View.bUsesLightingChannels || (GetViewPipelineState(View).DiffuseIndirectMethod == EDiffuseIndirectMethod::Lumen && Lumen::IsUsingDistanceFieldRepresentationBit(View)) || (MegaLights::IsEnabled(*View.Family)))
3965     Записывает в bNeedToCopyStencilToTexture значение true
3969 Объявляет — FRDGTextureRef LightingChannelsTexture = nullptr;
3971 Если (bNeedToCopyStencilToTexture)
3974   Вызывает check(SceneStencilTexture && SceneStencilTexture->Desc.Texture)
3975   Объявляет — const FIntPoint TextureExtent = SceneStencilTexture->Desc.Texture->Desc.Extent;
3976   Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(TextureExtent, PF_R8_UINT, FClearValueBinding::None, TexCreate_RenderTargetable | TexCreate_ShaderResource);
3977   Записывает в LightingChannelsTexture значение GraphBuilder.CreateTexture(Desc, TEXT("LightingChannels"))
3980   Объявляет — const ERenderTargetLoadAction LoadAction = ERenderTargetLoadAction::ENoAction;
3982   Объявляет — const bool bNaniteComposite = NaniteShadingMasks.Num() == Views.Num();
3984   Цикл — for (int32 ViewIndex = 0, ViewCount = Views.Num(); ViewIndex < ViewCount; ++ViewIndex)
3986     Объявляет — const FViewInfo& View = Views[ViewIndex];
3987     Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
3989     Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FCopyStencilToLightingChannelsPS::FParameters>();
3990     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(LightingChannelsTexture, View.DecayLoadAction(LoadAction))
3991     Записывает в PassParameters->SceneStencilTexture значение SceneStencilTexture
3992     Записывает в PassParameters->NaniteShadingMask значение bNaniteComposite ? NaniteShadingMasks[ViewIndex] : nullptr
3993     Записывает в PassParameters->View значение View.GetShaderParameters()
3996     Объявляет — const static bool bSubstrateDGufferPassEnabled = Substrate::IsSubstrateEnabled() && Substrate::IsDBufferPassEnabled(GShaderPlatformForFeatureLevel[FeatureLevel]);
3997     Записывает в PassParameters->bStencilHasCastShadowBit значение bSubstrateDGufferPassEnabled ? 0 : 1
3999     Объявляет — const FScreenPassTextureViewport Viewport(LightingChannelsTexture, View.ViewRect);
4001     Объявляет — FCopyStencilToLightingChannelsPS::FPermutationDomain PermutationVector;
4002     Вызывает PermutationVector.Set<FCopyStencilToLightingChannelsPS::FNaniteCompositeDim>(PassParameters->NaniteShadingMask != nullptr)
4003     Объявляет — TShaderMapRef<FCopyStencilToLightingChannelsPS> PixelShader(View.ShaderMap, PermutationVector);
4005     Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("CopyStencilToLightingChannels View%d", ViewIndex), View, Viewport, Viewport, PixelShader, PassParameters)
4009 Возвращает LightingChannelsTexture
```

<a id="sym-1532621"></a>

## DeferredLightGlobalPSOCollector

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 4012 · function

```
void DeferredLightGlobalPSOCollector(const FSceneTexturesConfig & SceneTexturesConfig,int32 GlobalPSOCollectorIndex,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 4012–4164

```
4014 Объявляет — EShaderPlatform ShaderPlatform = SceneTexturesConfig.ShaderPlatform;
4015 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(ShaderPlatform);
4017 Объявляет — auto AddPSOInitializer = [&](bool bIsHairShader, bool bSimpleLight, bool bCameraInsideLightGeometry, bool bReverseCulling, bool bIsDirectional, ESubstrateTileType SubstrateTileMaterialType, FRHIPixelShader* PixelShaderRHI) { FGraphicsPipelineStateInitializer GraphicsPSOInit; FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo; RenderTargetsInfo.NumSamples = 1; if (bIsHairShader) { SetupLightForHairGraphicsPSOState(GraphicsPSOInit); AddRenderTargetInfo(GetHairLightSampleFormat(), ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV | ETextureCreateFlags::ShaderResource, RenderTargetsInfo); TShaderMapRef<FDeferredLightHairVS> VertexShader(GlobalShaderMap); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShaderRHI; } else { SetupLightGraphicsPSOState(bIsDirectional, bCameraInsideLightGeometry, bReverseCulling, SubstrateTileMaterialType, GraphicsPSOInit, ShaderPlatform); if (bIsDirectional) { FDeferredLightVS::FPermutationDomain PermutationVectorVS; PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(false); TShaderMapRef<FDeferredLightVS> VertexShader(GlobalShaderMap, PermutationVectorVS); Substrate::FSubstrateTilePassVS::FPermutationDomain VSPermutationVector; VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableDebug >(false); VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableTexCoordScreenVector >(true); VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FClassificationTileSize16 >(Substrate::UseTileSize16()); TShaderMapRef<Substrate::FSubstrateTilePassVS> TileVertexShader(GlobalShaderMap, VSPermutationVector); const bool bEnableSubstrateTiledPass = SubstrateTileMaterialType != ESubstrateTileType::ECount && Substrate::IsSubstrateEnabled() && Substrate::AreLightingPassesTiled(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = bEnableSubstrateTiledPass ? TileVertexShader.GetVertexShader() : VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShaderRHI; } else // Radial light (LightType_Point, LightType_Spot, LightType_Rect) { FDeferredLightVS::FPermutationDomain PermutationVectorVS; PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(true); TShaderMapRef<FDeferredLightVS> VertexShader(GlobalShaderMap, PermutationVectorVS); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShaderRHI; if (bSimpleLight) { GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI(); GraphicsPSOInit.bDepthBounds = false; } } AddRenderTargetInfo(SceneTexturesConfig.ColorFormat, SceneTexturesConfig.ColorCreateFlags, RenderTargetsInfo); if (Substrate::IsOpaqueRoughRefractionEnabled(ShaderPlatform) && Substrate::UsesSubstrateMaterialBuffer(ShaderPlatform)) { // TODO: find out the render target info for substrate here //Out.RenderTargets[1] = FRenderTargetBinding(Scene->SubstrateSceneData.SeparatedOpaqueRoughRefractionSceneColor, ERenderTargetLoadAction::ELoad); //Out.RenderTargets[2] = FRenderTargetBinding(Scene->SubstrateSceneData.SeparatedSubSurfaceSceneColor, ERenderTargetLoadAction::ELoad); return; } if (UseSeparatedSubsurfaceDiffuse(ShaderPlatform) && !IsExperimentalToonUnifiedDiffuseEnabled()) { // Consistent to the texture SeparatedSubsurfaceDiffuse AddRenderTargetInfo(PF_R16F, TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV, RenderTargetsInfo); } ETextureCreateFlags DepthStencilCreateFlags = SceneTexturesConfig.DepthCreateFlags; SetupDepthStencilInfo(PF_DepthStencil, DepthStencilCreateFlags, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite, RenderTargetsInfo); } GraphicsPSOInit.StatePrecachePSOHash = RHIComputeStatePrecachePSOHash(GraphicsPSOInit); ApplyTargetsInfo(GraphicsPSOInit, RenderTargetsInfo); FPSOPrecacheData PSOPrecacheData; PSOPrecacheData.bRequired = true; PSOPrecacheData.Priority = EPSOPrecachePriority::High; PSOPrecacheData.Type = FPSOPrecacheData::EType::Graphics; PSOPrecacheData.GraphicsPSOInitializer = GraphicsPSOInit; #if PSO_PRECACHING_VALIDATE PSOPrecacheData.PSOCollectorIndex = GlobalPSOCollectorIndex; PSOPrecacheData.VertexFactoryType = nullptr; #endif // PSO_PRECACHING_VALIDATE PSOInitializers.Add(MoveTemp(PSOPrecacheData)); };
4104 Объявляет — auto PSOInitializerForSubstrateTileType = [ & ](FRHIPixelShader* RHIPixelShader, FDeferredLightPS::FPermutationDomain& PermutationVector, ESubstrateTileType TileType) { // Extract useful information from the permutation vector bool bIsDirectional = (PermutationVector.Get< FDeferredLightPS::FSourceShapeDim >() == ELightSourceShape::Directional); bool bIsHairShader = PermutationVector.Get<FDeferredLightPS::FHairLighting>() > 0; AddPSOInitializer(bIsHairShader, false /* bSimpleLight*/, true /*bCameraInsideLightGeometry*/, true /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader); AddPSOInitializer(bIsHairShader, false /* bSimpleLight*/, true /*bCameraInsideLightGeometry*/, false /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader); if (!bIsDirectional) { AddPSOInitializer(bIsHairShader, false /* bSimpleLight*/, false /*bCameraInsideLightGeometry*/, true /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader); AddPSOInitializer(bIsHairShader, false /* bSimpleLight*/, false /*bCameraInsideLightGeometry*/, false /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader); AddPSOInitializer(bIsHairShader, true /* bSimpleLight*/, false /*bCameraInsideLightGeometry*/, true /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader); AddPSOInitializer(bIsHairShader, true /* bSimpleLight*/, false /*bCameraInsideLightGeometry*/, false /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader); AddPSOInitializer(bIsHairShader, true /* bSimpleLight*/, true /*bCameraInsideLightGeometry*/, true /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader); AddPSOInitializer(bIsHairShader, true /* bSimpleLight*/, true /*bCameraInsideLightGeometry*/, false /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader); } };
4126 Объявляет — const bool bRequired = false;
4128 Объявляет — EShaderPermutationFlags PermutationFlags = EShaderPermutationFlags::None;
4130 Объявляет — FShaderType* ShaderType = FShaderType::GetShaderTypeByName(FDeferredLightPS::GetStaticType().GetName());
4131 Объявляет — FGlobalShaderType* GlobalShaderType = ShaderType->GetGlobalShaderType();
4132 Цикл — for (int32 PermutationId = 0; PermutationId < GlobalShaderType->GetPermutationCount(); PermutationId++)
4134   Если (GlobalShaderType->ShouldCompilePermutation(ShaderPlatform, PermutationId, PermutationFlags) && GlobalShaderType->ShouldPrecachePermutation(ShaderPlatform, PermutationId, PermutationFlags) == EShaderPermutationPrecacheRequest::Precached)
4137     Объявляет — TShaderRef<FShader> GlobalShader = GlobalShaderMap->GetShader(GlobalShaderType, PermutationId);
4139     Объявляет — FRHIPixelShader* RHIPixelShader = static_cast<FRHIPixelShader*>(GlobalShader.GetRHIShaderBase(SF_Pixel, bRequired));
4140     Если (RHIPixelShader)
4142       Объявляет — FDeferredLightPS::FPermutationDomain PermutationVector(PermutationId);
4145       Если (!PermutationVector.Get < FDeferredLightPS::FUbershader > ())
4147         Переходит к следующей итерации — continue;
4150       Если (Substrate::IsSubstrateEnabled())
4152         Цикл — for (int32 TypeIndex = 0; TypeIndex <= (int32)ESubstrateTileType::EComplexSpecial; ++TypeIndex)
4154           Вызывает PSOInitializerForSubstrateTileType(RHIPixelShader, PermutationVector, (ESubstrateTileType) TypeIndex)
4157       Иначе
4159         Вызывает PSOInitializerForSubstrateTileType(RHIPixelShader, PermutationVector, ESubstrateTileType::ECount)
```

<a id="sym-1532622"></a>

## DeferredLightGlobalPSOCollector::__anon2b4cb14f0d02

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 4018 · function

```
DeferredLightGlobalPSOCollector::__anon2b4cb14f0d02(bool bIsHairShader, bool bSimpleLight, bool bCameraInsideLightGeometry, bool bReverseCulling, bool bIsDirectional, ESubstrateTileType SubstrateTileMaterialType, FRHIPixelShader* PixelShaderRHI)
```

Лямбда AST · строки 4018–4102

```
4017 Захват лямбды — [&]
4019 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
4021 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
4022 Записывает в RenderTargetsInfo.NumSamples значение 1
4023 Если (bIsHairShader)
4025   Вызывает SetupLightForHairGraphicsPSOState(GraphicsPSOInit)
4026   Вызывает AddRenderTargetInfo(GetHairLightSampleFormat(), ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV | ETextureCreateFlags::ShaderResource, RenderTargetsInfo)
4028   Объявляет — TShaderMapRef<FDeferredLightHairVS> VertexShader(GlobalShaderMap);
4029   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
4030   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShaderRHI
4032 Иначе
4034   Вызывает SetupLightGraphicsPSOState(bIsDirectional, bCameraInsideLightGeometry, bReverseCulling, SubstrateTileMaterialType, GraphicsPSOInit, ShaderPlatform)
4036   Если (bIsDirectional)
4038     Объявляет — FDeferredLightVS::FPermutationDomain PermutationVectorVS;
4039     Вызывает PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(false)
4040     Объявляет — TShaderMapRef<FDeferredLightVS> VertexShader(GlobalShaderMap, PermutationVectorVS);
4042     Объявляет — Substrate::FSubstrateTilePassVS::FPermutationDomain VSPermutationVector;
4043     Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableDebug >(false)
4044     Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FEnableTexCoordScreenVector >(true)
4045     Вызывает VSPermutationVector.Set< Substrate::FSubstrateTilePassVS::FClassificationTileSize16 >(Substrate::UseTileSize16())
4046     Объявляет — TShaderMapRef<Substrate::FSubstrateTilePassVS> TileVertexShader(GlobalShaderMap, VSPermutationVector);
4048     Объявляет — const bool bEnableSubstrateTiledPass = SubstrateTileMaterialType != ESubstrateTileType::ECount && Substrate::IsSubstrateEnabled() && Substrate::AreLightingPassesTiled();
4049     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение bEnableSubstrateTiledPass ? TileVertexShader.GetVertexShader() : VertexShader.GetVertexShader()
4050     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShaderRHI
4052   Иначе
4054     Объявляет — FDeferredLightVS::FPermutationDomain PermutationVectorVS;
4055     Вызывает PermutationVectorVS.Set<FDeferredLightVS::FRadialLight>(true)
4056     Объявляет — TShaderMapRef<FDeferredLightVS> VertexShader(GlobalShaderMap, PermutationVectorVS);
4058     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
4059     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShaderRHI
4061     Если (bSimpleLight)
4063       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
4064       Записывает в GraphicsPSOInit.bDepthBounds значение false
4068   Вызывает AddRenderTargetInfo(SceneTexturesConfig.ColorFormat, SceneTexturesConfig.ColorCreateFlags, RenderTargetsInfo)
4069   Если (Substrate::IsOpaqueRoughRefractionEnabled(ShaderPlatform) && Substrate::UsesSubstrateMaterialBuffer(ShaderPlatform))
4074     Завершает вызов без значения
4077   Если (UseSeparatedSubsurfaceDiffuse(ShaderPlatform) && !IsExperimentalToonUnifiedDiffuseEnabled())
4080     Вызывает AddRenderTargetInfo(PF_R16F, TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV, RenderTargetsInfo)
4083   Объявляет — ETextureCreateFlags DepthStencilCreateFlags = SceneTexturesConfig.DepthCreateFlags;
4084   Вызывает SetupDepthStencilInfo(PF_DepthStencil, DepthStencilCreateFlags, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite, RenderTargetsInfo)
4088 Записывает в GraphicsPSOInit.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(GraphicsPSOInit)
4089 Вызывает ApplyTargetsInfo(GraphicsPSOInit, RenderTargetsInfo)
4091 Объявляет — FPSOPrecacheData PSOPrecacheData;
4092 Записывает в PSOPrecacheData.bRequired значение true
4093 Записывает в PSOPrecacheData.Priority значение EPSOPrecachePriority::High
4094 Записывает в PSOPrecacheData.Type значение FPSOPrecacheData::EType::Graphics
4095 Записывает в PSOPrecacheData.GraphicsPSOInitializer значение GraphicsPSOInit
4096 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
4097   Записывает в PSOPrecacheData.PSOCollectorIndex значение GlobalPSOCollectorIndex
4098   Записывает в PSOPrecacheData.VertexFactoryType значение nullptr
4101 Вызывает PSOInitializers.Add(MoveTemp(PSOPrecacheData))
```

<a id="sym-1532623"></a>

## DeferredLightGlobalPSOCollector::__anon2b4cb14f0e02

Source/Runtime/Renderer/Private/LightRendering.cpp, строка 4105 · function

```
DeferredLightGlobalPSOCollector::__anon2b4cb14f0e02(FRHIPixelShader* RHIPixelShader, FDeferredLightPS::FPermutationDomain& PermutationVector, ESubstrateTileType TileType)
```

Лямбда AST · строки 4105–4123

```
4104 Захват лямбды — [ & ]
4107 Объявляет — bool bIsDirectional = (PermutationVector.Get< FDeferredLightPS::FSourceShapeDim >() == ELightSourceShape::Directional);
4108 Объявляет — bool bIsHairShader = PermutationVector.Get<FDeferredLightPS::FHairLighting>() > 0;
4110 Вызывает AddPSOInitializer(bIsHairShader, false /* bSimpleLight*/, true /*bCameraInsideLightGeometry*/, true /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader)
4111 Вызывает AddPSOInitializer(bIsHairShader, false /* bSimpleLight*/, true /*bCameraInsideLightGeometry*/, false /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader)
4112 Если (!bIsDirectional)
4114   Вызывает AddPSOInitializer(bIsHairShader, false /* bSimpleLight*/, false /*bCameraInsideLightGeometry*/, true /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader)
4115   Вызывает AddPSOInitializer(bIsHairShader, false /* bSimpleLight*/, false /*bCameraInsideLightGeometry*/, false /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader)
4117   Вызывает AddPSOInitializer(bIsHairShader, true /* bSimpleLight*/, false /*bCameraInsideLightGeometry*/, true /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader)
4118   Вызывает AddPSOInitializer(bIsHairShader, true /* bSimpleLight*/, false /*bCameraInsideLightGeometry*/, false /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader)
4120   Вызывает AddPSOInitializer(bIsHairShader, true /* bSimpleLight*/, true /*bCameraInsideLightGeometry*/, true /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader)
4121   Вызывает AddPSOInitializer(bIsHairShader, true /* bSimpleLight*/, true /*bCameraInsideLightGeometry*/, false /*bReverCulling*/, bIsDirectional, TileType, RHIPixelShader)
```

<a id="sym-1532624"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Private/LightRendering.h, строка 24 · prototype

```
FDeferredLightUniformStruct, SHADER_PARAMETER(FVector4f,ShadowMapChannelMask)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1532625"></a>

## GetLightFadeFactor

Source/Runtime/Renderer/Private/LightRendering.h, строка 37 · prototype

```
float GetLightFadeFactor(const FSceneView & View,const FLightSceneProxy * Proxy)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532546)

<a id="sym-1532626"></a>

## GetShadowedBits

Source/Runtime/Renderer/Private/LightRendering.h, строка 39 · prototype

```
uint32 GetShadowedBits(const FSceneView & View,const FLightSceneInfo & LightSceneInfo,bool bUseLightFunctionAtlas=false)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532539)

<a id="sym-1532627"></a>

## GetDeferredLightParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 40 · prototype

```
FDeferredLightUniformStruct GetDeferredLightParameters(const FSceneView & View,const FLightSceneInfo & LightSceneInfo,bool bUseLightFunctionAtlas=false,uint32 LightFlags=0)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532540)

<a id="sym-1532628"></a>

## SetDeferredLightParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 42 · function

```
void SetDeferredLightParameters(FRHIBatchedShaderParameters & BatchedParameters,const TShaderUniformBufferParameter<FDeferredLightUniformStruct> & DeferredLightUniformBufferParameter,const FLightSceneInfo * LightSceneInfo,const FSceneView & View,bool bUseLightFunctionAtlas)
```

AST · строки 42–50

```
49 Вызывает SetUniformBufferParameterImmediate(BatchedParameters, DeferredLightUniformBufferParameter, GetDeferredLightParameters(View, *LightSceneInfo, bUseLightFunctionAtlas))
```

<a id="sym-1532629"></a>

## GetSimpleDeferredLightParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 52 · prototype

```
FDeferredLightUniformStruct GetSimpleDeferredLightParameters(const FSceneView & View,const FSimpleLightEntry & SimpleLight,const FSimpleLightPerViewEntry & SimpleLightPerViewData)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532542)

<a id="sym-1532630"></a>

## SetSimpleDeferredLightParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 57 · function

```
void SetSimpleDeferredLightParameters(FRHIBatchedShaderParameters & BatchedParameters,const TShaderUniformBufferParameter<FDeferredLightUniformStruct> & DeferredLightUniformBufferParameter,const FSimpleLightEntry & SimpleLight,const FSimpleLightPerViewEntry & SimpleLightPerViewData,const FSceneView & View)
```

AST · строки 57–66

```
64 Объявляет — FDeferredLightUniformStruct DeferredLightUniformsValue = GetSimpleDeferredLightParameters(View, SimpleLight, SimpleLightPerViewData);
65 Вызывает SetUniformBufferParameterImmediate(BatchedParameters, DeferredLightUniformBufferParameter, DeferredLightUniformsValue)
```

<a id="sym-1532631"></a>

## FLightFunctionSharedParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightRendering.h, строка 71 · prototype

```
FLightFunctionSharedParameters::DECLARE_TYPE_LAYOUT(FLightFunctionSharedParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1532632"></a>

## FLightFunctionSharedParameters::Bind

Source/Runtime/Renderer/Private/LightRendering.h, строка 73 · prototype

```
void FLightFunctionSharedParameters::Bind(const FShaderParameterMap & ParameterMap)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532520)

<a id="sym-1532633"></a>

## FLightFunctionSharedParameters::GetLightFunctionSharedParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 75 · prototype

```
FVector4f FLightFunctionSharedParameters::GetLightFunctionSharedParameters(const FLightSceneInfo * LightSceneInfo,float ShadowFadeFraction)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532521)

<a id="sym-1532634"></a>

## FLightFunctionSharedParameters::Set

Source/Runtime/Renderer/Private/LightRendering.h, строка 77 · function

```
void FLightFunctionSharedParameters::Set(FRHIBatchedShaderParameters & BatchedParameters,const FLightSceneInfo * LightSceneInfo,float ShadowFadeFraction) const
```

AST · строки 77–80

```
79 Вызывает SetShaderValue(BatchedParameters, LightFunctionParameters, GetLightFunctionSharedParameters(LightSceneInfo, ShadowFadeFraction))
```

<a id="sym-1532635"></a>

## operator <<

Source/Runtime/Renderer/Private/LightRendering.h, строка 83 · function

```
FArchive & operator <<(FArchive & Ar,FLightFunctionSharedParameters & P)
```

Границы Ctags · строки 83–87

```
85 Операция — Ar << P.LightFunctionParameters
86 Возвращает Ar
```

<a id="sym-1532636"></a>

## StencilingGeometry::DrawSphere

Source/Runtime/Renderer/Private/LightRendering.h, строка 100 · prototype

```
void StencilingGeometry::DrawSphere(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532548)

Комментарий исходника

```
Draws a sphere using RHIDrawIndexedPrimitive, useful as approximate bounding geometry for deferred passes.
Note: The sphere will be of unit size unless transformed by the shader.
```

<a id="sym-1532637"></a>

## StencilingGeometry::DrawSphere

Source/Runtime/Renderer/Private/LightRendering.h, строка 106 · prototype

```
void StencilingGeometry::DrawSphere(FRHICommandList & RHICmdList,uint32 InstanceCount)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532547)

Комментарий исходника

```
Draws a sphere using RHIDrawIndexedPrimitive, useful as approximate bounding geometry for deferred passes.
Compatible with instanced rendering.
Note: The sphere will be of unit size unless transformed by the shader.
```

<a id="sym-1532638"></a>

## StencilingGeometry::DrawVectorSphere

Source/Runtime/Renderer/Private/LightRendering.h, строка 108 · prototype

```
void StencilingGeometry::DrawVectorSphere(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532549)

Комментарий исходника

```
Draws exactly the same as above, but uses FVector rather than FVector4f vertex data.
```

<a id="sym-1532639"></a>

## StencilingGeometry::DrawCone

Source/Runtime/Renderer/Private/LightRendering.h, строка 110 · prototype

```
void StencilingGeometry::DrawCone(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532550)

Комментарий исходника

```
Renders a cone with a spherical cap, used for rendering spot lights in deferred passes.
```

<a id="sym-1532640"></a>

## StencilingGeometry::TStencilSphereVertexBuffer::GetNumRings

Source/Runtime/Renderer/Private/LightRendering.h, строка 121 · function

```
int32 StencilingGeometry::TStencilSphereVertexBuffer::GetNumRings() const
```

AST · строки 121–124

```
123 Возвращает NumSphereRings
```

<a id="sym-1532641"></a>

## StencilingGeometry::TStencilSphereVertexBuffer::InitRHI

Source/Runtime/Renderer/Private/LightRendering.h, строка 129 · function

```
void StencilingGeometry::TStencilSphereVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 129–167

```
131 Объявляет — const int32 NumSides = NumSphereSides;
132 Объявляет — const int32 NumRings = NumSphereRings;
133 Объявляет — const int32 NumVerts = (NumSides + 1) * (NumRings + 1);
135 Объявляет — const float RadiansPerRingSegment = UE_PI / (float)NumRings;
136 Объявляет — float Radius = 1;
138 Объявляет — TArray<VectorType, TInlineAllocator<NumRings + 1> > ArcVerts;
139 Вызывает ArcVerts.Empty(NumRings + 1)
141 Цикл — for (int32 i = 0; i < NumRings + 1; i++)
143   Объявляет — const float Angle = i * RadiansPerRingSegment;
144   Вызывает ArcVerts.Add(FVector3f(0.0f, FMath::Sin(Angle), FMath::Cos(Angle)))
147 Объявляет — TArray<VectorType> Verts;
148 Вызывает Verts.Empty(NumVerts)
150 Объявляет — const FVector3f Center = FVector3f(0,0,0);
151 Цикл — for (int32 s = 0; s < NumSides + 1; s++)
153   Объявляет — FRotator3f ArcRotator(0, 360.f * ((float)s / NumSides), 0);
154   Объявляет — FRotationMatrix44f ArcRot( ArcRotator );
156   Цикл — for (int32 v = 0; v < NumRings + 1; v++)
158     Объявляет — const int32 VIx = (NumRings + 1) * s + v;
159     Вызывает Verts.Add(Center + Radius * ArcRot.TransformPosition(ArcVerts[v]))
163 Записывает в NumSphereVerts значение Verts.Num()
166 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("TStencilSphereVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Verts))
```

<a id="sym-1532642"></a>

## StencilingGeometry::TStencilSphereVertexBuffer::GetVertexCount

Source/Runtime/Renderer/Private/LightRendering.h, строка 169 · function

```
int32 StencilingGeometry::TStencilSphereVertexBuffer::GetVertexCount() const
```

AST · строки 169–169

```
169 Возвращает NumSphereVerts
```

<a id="sym-1532643"></a>

## StencilingGeometry::TStencilSphereVertexBuffer::CalcTransform

Source/Runtime/Renderer/Private/LightRendering.h, строка 179 · function

```
void StencilingGeometry::TStencilSphereVertexBuffer::CalcTransform(FVector4f & OutPosAndScale,const FSphere & Sphere,const FVector & PreViewTranslation,bool bConservativelyBoundSphere=true)
```

AST · строки 179–193

```
181 Объявляет — float Radius = Sphere.W;
182 Если (bConservativelyBoundSphere)
184   Объявляет — const int32 NumRings = NumSphereRings;
185   Объявляет — const float RadiansPerRingSegment = UE_PI / (float)NumRings;
188   Обновляет Radius операцией /= с FMath::Cos(RadiansPerRingSegment)
191 Объявляет — const FVector3f Translate(Sphere.Center + PreViewTranslation);
192 Записывает в OutPosAndScale значение FVector4f(Translate, Radius)
```

<a id="sym-1532644"></a>

## StencilingGeometry::TStencilSphereIndexBuffer::InitRHI

Source/Runtime/Renderer/Private/LightRendering.h, строка 209 · function

```
void StencilingGeometry::TStencilSphereIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 209–237

```
211 Объявляет — const int32 NumSides = NumSphereSides;
212 Объявляет — const int32 NumRings = NumSphereRings;
213 Объявляет — TArray<uint16> Indices;
214 Вызывает Indices.Reserve(NumSides * NumRings * 6)
217 Цикл — for (int32 s = 0; s < NumSides; s++)
219   Объявляет — const int32 a0start = (s + 0) * (NumRings + 1);
220   Объявляет — const int32 a1start = (s + 1) * (NumRings + 1);
222   Цикл — for (int32 r = 0; r < NumRings; r++)
224     Вызывает Indices.Add(a0start + r + 0)
225     Вызывает Indices.Add(a1start + r + 0)
226     Вызывает Indices.Add(a0start + r + 1)
227     Вызывает Indices.Add(a1start + r + 0)
228     Вызывает Indices.Add(a1start + r + 1)
229     Вызывает Indices.Add(a0start + r + 1)
233 Записывает в NumIndices значение Indices.Num()
236 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("TStencilSphereIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
```

<a id="sym-1532645"></a>

## StencilingGeometry::TStencilSphereIndexBuffer::GetIndexCount

Source/Runtime/Renderer/Private/LightRendering.h, строка 239 · function

```
int32 StencilingGeometry::TStencilSphereIndexBuffer::GetIndexCount() const
```

AST · строки 239–239

```
239 Возвращает NumIndices
```

<a id="sym-1532646"></a>

## FStencilingGeometryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/LightRendering.h, строка 258 · prototype

```
FStencilingGeometryShaderParameters::DECLARE_TYPE_LAYOUT(FStencilingGeometryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1532647"></a>

## FStencilingGeometryShaderParameters::SHADER_PARAMETER

Source/Runtime/Renderer/Private/LightRendering.h, строка 263 · prototype

```
FParameters, FStencilingGeometryShaderParameters::SHADER_PARAMETER(FVector4f,StencilingGeometryPosAndScale)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1532648"></a>

## FStencilingGeometryShaderParameters::Set

Source/Runtime/Renderer/Private/LightRendering.h, строка 269 · prototype

```
void FStencilingGeometryShaderParameters::Set(FRHIBatchedShaderParameters & BatchedParameters,const FVector4f & InStencilingGeometryPosAndScale) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532527)

<a id="sym-1532649"></a>

## FStencilingGeometryShaderParameters::Set

Source/Runtime/Renderer/Private/LightRendering.h, строка 270 · prototype

```
void FStencilingGeometryShaderParameters::Set(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FLightSceneInfo * LightSceneInfo) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532528)

<a id="sym-1532650"></a>

## FStencilingGeometryShaderParameters::GetParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 272 · prototype

```
FParameters FStencilingGeometryShaderParameters::GetParameters(const FVector4f & InStencilingGeometryPosAndScale)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532529)

<a id="sym-1532651"></a>

## FStencilingGeometryShaderParameters::GetParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 273 · prototype

```
FParameters FStencilingGeometryShaderParameters::GetParameters(const FSceneView & View,const FLightSceneInfo * LightSceneInfo)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532530)

<a id="sym-1532652"></a>

## operator <<

Source/Runtime/Renderer/Private/LightRendering.h, строка 276 · function

```
FArchive & operator <<(FArchive & Ar,FStencilingGeometryShaderParameters & P)
```

Границы Ctags · строки 276–282

```
278 Операция — Ar << P.StencilGeometryPosAndScale
279 Операция — Ar << P.StencilConeParameters
280 Операция — Ar << P.StencilConeTransform
281 Возвращает Ar
```

<a id="sym-1532653"></a>

## FDeferredLightVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/LightRendering.h, строка 301 · prototype

```
FDeferredLightVS::DECLARE_SHADER_TYPE(FDeferredLightVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1532654"></a>

## FDeferredLightVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightRendering.h, строка 302 · prototype

```
FDeferredLightVS::SHADER_USE_PARAMETER_STRUCT(FDeferredLightVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532655"></a>

## FDeferredLightVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightRendering.h, строка 314 · prototype

```
bool FDeferredLightVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532531)

<a id="sym-1532656"></a>

## FDeferredLightVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightRendering.h, строка 315 · prototype

```
void FDeferredLightVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532532)

<a id="sym-1532657"></a>

## FDeferredLightVS::GetFullScreenRectParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 317 · prototype

```
FDrawFullScreenRectangleParameters FDeferredLightVS::GetFullScreenRectParameters(float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint InTargetSize,FIntPoint InTextureSize)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532533)

<a id="sym-1532658"></a>

## FDeferredLightVS::GetParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 325 · prototype

```
FParameters FDeferredLightVS::GetParameters(const FViewInfo & View,float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint TargetSize,FIntPoint TextureSize,bool bBindViewUniform=true)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532534)

<a id="sym-1532659"></a>

## FDeferredLightVS::GetParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 334 · prototype

```
FParameters FDeferredLightVS::GetParameters(const FViewInfo & View,bool bBindViewUniform=true)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532535)

<a id="sym-1532660"></a>

## FDeferredLightVS::GetParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 336 · prototype

```
FParameters FDeferredLightVS::GetParameters(const FViewInfo & View,const FSphere & LightBounds,bool bBindViewUniform=true)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532536)

<a id="sym-1532661"></a>

## FDeferredLightVS::GetParameters

Source/Runtime/Renderer/Private/LightRendering.h, строка 338 · prototype

```
FParameters FDeferredLightVS::GetParameters(const FViewInfo & View,const FLightSceneInfo * LightSceneInfo,bool bBindViewUniform=true)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532537)

<a id="sym-1532662"></a>

## GetLightOcclusionType

Source/Runtime/Renderer/Private/LightRendering.h, строка 349 · prototype

```
ELightOcclusionType GetLightOcclusionType(const FLightSceneProxy & Proxy,const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532543)

<a id="sym-1532663"></a>

## GetLightOcclusionType

Source/Runtime/Renderer/Private/LightRendering.h, строка 350 · prototype

```
ELightOcclusionType GetLightOcclusionType(const FLightSceneInfoCompact & LightInfo,const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532544)

<a id="sym-1532664"></a>

## FLightSceneInfoCompact::Init

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 39 · function

```
void FLightSceneInfoCompact::Init(FLightSceneInfo * InLightSceneInfo)
```

AST · строки 39–57

```
41 Записывает в LightSceneInfo значение InLightSceneInfo
42 Объявляет — FSphere BoundingSphere = InLightSceneInfo->Proxy->GetBoundingSphere();
43 Записывает в BoundingSphere.W значение BoundingSphere.W > 0.0f ? BoundingSphere.W : FLT_MAX
44 Вызывает FMemory::Memcpy(&BoundingSphereVector,&BoundingSphere,sizeof(BoundingSphereVector))
45 Записывает в Color значение InLightSceneInfo->Proxy->GetColor()
46 Записывает в LightType значение InLightSceneInfo->Proxy->GetLightType()
48 Записывает в bCastDynamicShadow значение InLightSceneInfo->Proxy->CastsDynamicShadow()
49 Записывает в bCastStaticShadow значение InLightSceneInfo->Proxy->CastsStaticShadow()
50 Записывает в bStaticLighting значение InLightSceneInfo->Proxy->HasStaticLighting()
51 Записывает в bAffectReflection значение InLightSceneInfo->Proxy->AffectReflection()
52 Записывает в bAffectGlobalIllumination значение InLightSceneInfo->Proxy->AffectGlobalIllumination()
53 Записывает в bIsMovable значение InLightSceneInfo->Proxy->IsMovable()
54 Записывает в CastRaytracedShadow значение InLightSceneInfo->Proxy->CastsRaytracedShadow()
55 Записывает в bAllowMegaLights значение InLightSceneInfo->Proxy->AllowMegaLights()
56 Записывает в MegaLightsShadowMethod значение InLightSceneInfo->Proxy->GetMegaLightsShadowMethod()
```

<a id="sym-1532665"></a>

## FLightSceneInfo::FLightSceneInfo

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 59 · function

```
FLightSceneInfo::FLightSceneInfo(FLightSceneProxy * InProxy,bool InbVisible)
```

AST · строки 59–77

```
60 Инициализирует — : bRecordInteractionShadowPrimitives(!!GRecordInteractionShadowPrimitives && InProxy->GetLightType() != ELightComponentType::LightType_Directional) , DynamicInteractionOftenMovingPrimitiveList(NULL) , DynamicInteractionStaticPrimitiveList(NULL) , Proxy(InProxy) , Type((ELightComponentType)InProxy->GetLightType()) , DynamicShadowMapChannel(-1) , bPrecomputedLightingIsValid(InProxy->IsPrecomputedLightingValid()) , bVisible(InbVisible) , bEnableLightShaftBloom(InProxy->IsLightShaftBloomEnabled()) , BloomScale(InProxy->GetBloomScale()) , BloomThreshold(InProxy->GetBloomThreshold()) , BloomMaxBrightness(InProxy->GetBloomMaxBrightness()) , BloomTint(InProxy->GetBloomTint()) , NumUnbuiltInteractions(0) , bCreatePerObjectShadowsForDynamicObjects(Proxy->ShouldCreatePerObjectShadowsForDynamicObjects()) , Scene(static_cast<FScene*>(InProxy->GetSceneInterface()))
76 Пустое тело функции.
```

<a id="sym-1532666"></a>

## FLightSceneInfo::AddToScene

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 79 · function

```
void FLightSceneInfo::AddToScene()
```

AST · строки 79–122

```
81 Объявляет — const FLightSceneInfoCompact& LightSceneInfoCompact = Scene->Lights[Id];
83 Объявляет — bool bIsValidLightTypeMobile = false;
84 Если (Scene->GetShadingPath() == EShadingPath::Mobile && ShouldRenderLightViewIndependent())
86   Объявляет — const uint8 LightType = Proxy->GetLightType();
87   Записывает в bIsValidLightTypeMobile значение LightType == LightType_Rect || LightType == LightType_Point || LightType == LightType_Spot
92 Если (Proxy->CastsDynamicShadow() || Proxy->CastsStaticShadow() // Lights that should be baked need to check for interactions to track unbuilt state correctly || Proxy->HasStaticLighting() // Mobile path supports dynamic point/spot lights in the base pass using forward rendering, so we need to know the primitives || bIsValidLightTypeMobile)
100   Если (LightSceneInfoCompact.LightType == LightType_Directional)
103     Вызывает Scene->DirectionalShadowCastingLightIDs.Add(Id)
106     Перебор — for (FPrimitiveSceneInfo *PrimitiveSceneInfo : Scene->Primitives)
108       Вызывает CreateLightPrimitiveInteraction(LightSceneInfoCompact, PrimitiveSceneInfo)
111   Иначе
114     Вызывает Scene->LocalShadowCastingLightOctree.AddElement(LightSceneInfoCompact)
116     Вызывает Scene->PrimitiveOctree.FindElementsWithBoundsTest(GetBoundingBox(), [&LightSceneInfoCompact, this](const FPrimitiveSceneInfoCompact& PrimitiveSceneInfoCompact) { CreateLightPrimitiveInteraction(LightSceneInfoCompact, PrimitiveSceneInfoCompact); })
```

<a id="sym-1532667"></a>

## FLightSceneInfo::AddToScene::__anon292be2cb0102

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 117 · function

```
FLightSceneInfo::AddToScene::__anon292be2cb0102(const FPrimitiveSceneInfoCompact& PrimitiveSceneInfoCompact)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [&LightSceneInfoCompact, this]
118 Вызывает CreateLightPrimitiveInteraction(LightSceneInfoCompact, PrimitiveSceneInfoCompact)
```

<a id="sym-1532668"></a>

## FLightSceneInfo::ShouldCreateLightPrimitiveInteraction

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 124 · function

```
bool FLightSceneInfo::ShouldCreateLightPrimitiveInteraction(const FLightSceneInfoCompact & LightSceneInfoCompact,const FPrimitiveSceneInfoCompact & PrimitiveSceneInfoCompact)
```

AST · строки 124–132

```
126 Если (LightSceneInfoCompact.AffectsPrimitive(FBoxSphereBounds(PrimitiveSceneInfoCompact.Bounds), PrimitiveSceneInfoCompact.Proxy))
129   Возвращает FLightPrimitiveInteraction::ShouldCreate(this, PrimitiveSceneInfoCompact.PrimitiveSceneInfo).bShouldCreate
131 Возвращает false
```

<a id="sym-1532669"></a>

## FLightSceneInfo::CreateLightPrimitiveInteraction

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 134 · function

```
void FLightSceneInfo::CreateLightPrimitiveInteraction(const FLightSceneInfoCompact & LightSceneInfoCompact,const FPrimitiveSceneInfoCompact & PrimitiveSceneInfoCompact)
```

AST · строки 134–141

```
136 Если (LightSceneInfoCompact.AffectsPrimitive(FBoxSphereBounds(PrimitiveSceneInfoCompact.Bounds), PrimitiveSceneInfoCompact.Proxy))
139   Вызывает FLightPrimitiveInteraction::Create(this,PrimitiveSceneInfoCompact.PrimitiveSceneInfo)
```

<a id="sym-1532670"></a>

## FLightSceneInfo::RemoveFromScene

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 143 · function

```
void FLightSceneInfo::RemoveFromScene()
```

AST · строки 143–158

```
145 Если (OctreeId.IsValidId())
148   Вызывает Scene->LocalShadowCastingLightOctree.RemoveElement(OctreeId)
149   Записывает в OctreeId значение FOctreeElementId2()
151 Иначе
153   Вызывает Scene->DirectionalShadowCastingLightIDs.RemoveSwap(Id)
157 Вызывает Detach()
```

<a id="sym-1532671"></a>

## FLightSceneInfo::Detach

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 160 · function

```
void FLightSceneInfo::Detach()
```

AST · строки 160–176

```
162 Вызывает check(IsInRenderingThread())
164 Вызывает InteractionShadowPrimitives.Empty()
167 Цикл с условием — while(DynamicInteractionOftenMovingPrimitiveList)
169   Вызывает FLightPrimitiveInteraction::Destroy(DynamicInteractionOftenMovingPrimitiveList)
172 Цикл с условием — while(DynamicInteractionStaticPrimitiveList)
174   Вызывает FLightPrimitiveInteraction::Destroy(DynamicInteractionStaticPrimitiveList)
```

<a id="sym-1532672"></a>

## FLightSceneInfo::GetBoundingBox

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 178 · function

```
FBoxCenterAndExtent FLightSceneInfo::GetBoundingBox() const
```

AST · строки 178–182

```
180 Объявляет — FSphere BoundingSphere = Proxy->GetBoundingSphere();
181 Возвращает FBoxCenterAndExtent(BoundingSphere.Center, FVector(BoundingSphere.W, BoundingSphere.W, BoundingSphere.W))
```

<a id="sym-1532673"></a>

## IsInDesiredSceneSubset

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 184 · function

```
bool IsInDesiredSceneSubset(const FViewInfo & View,FLightSceneProxy * Proxy)
```

AST · строки 184–199

```
186 Если (!View.bStaticSceneOnly)
188   Возвращает true
191 Если (GTestMobilityForStaticSceneMembership)
193   Возвращает !Proxy->IsMovable()
195 Иначе
197   Возвращает Proxy->HasStaticShadowing()
```

<a id="sym-1532674"></a>

## FLightSceneInfo::ShouldRenderLight

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 201 · function

```
bool FLightSceneInfo::ShouldRenderLight(const FViewInfo & View,bool bOffscreen) const
```

AST · строки 201–243

```
204 Объявляет — bool bLocalVisible = bVisible && (bOffscreen ? View.VisibleLightInfos[Id].bInDrawRange : View.VisibleLightInfos[Id].bInViewFrustum);
206 Если (bLocalVisible)
208   Выбор ветви — switch(Type)
210     Ветка LightType_Directional
211       Если (!View.Family->EngineShowFlags.DirectionalLights)
213         Записывает в bLocalVisible значение false
215       Выходит из ближайшего цикла или switch — break;
216     Ветка LightType_Point
217       Если (!View.Family->EngineShowFlags.PointLights)
219         Записывает в bLocalVisible значение false
221       Выходит из ближайшего цикла или switch — break;
222     Ветка LightType_Spot
223       Если (!View.Family->EngineShowFlags.SpotLights)
225         Записывает в bLocalVisible значение false
227       Выходит из ближайшего цикла или switch — break;
228     Ветка LightType_Rect
229       Если (!View.Family->EngineShowFlags.RectLights)
231         Записывает в bLocalVisible значение false
233       Выходит из ближайшего цикла или switch — break;
237 Возвращает bLocalVisible // Only render lights with static shadowing for reflection captures, since they are only captured at edit time && IsInDesiredSceneSubset(View, Proxy) && (Proxy->GetViewLightingChannelMask() & View.ViewLightingChannelMask) // Only render lights in the default channel, or if there are any primitives outside the default channel && (Proxy->GetLightingChannelMask() & GetDefaultLightingChannelMask() || View.bUsesLightingChannels || bOffscreen)
```

<a id="sym-1532675"></a>

## FLightSceneInfo::ShouldRenderLightViewIndependent

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 245 · function

```
bool FLightSceneInfo::ShouldRenderLightViewIndependent() const
```

AST · строки 245–250

```
247 Возвращает !Proxy->GetColor().IsAlmostBlack() // Only render lights with dynamic lighting or unbuilt static lights && (!Proxy->HasStaticLighting() || !IsPrecomputedLightingValid())
```

<a id="sym-1532676"></a>

## FLightSceneInfo::ShouldRenderViewIndependentWholeSceneShadows

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 252 · function

```
bool FLightSceneInfo::ShouldRenderViewIndependentWholeSceneShadows() const
```

AST · строки 252–265

```
254 Объявляет — bool bShouldRenderLight = ShouldRenderLightViewIndependent();
255 Объявляет — bool bCastDynamicShadow = Proxy->CastsDynamicShadow();
258 Объявляет — const bool bCreateShadowToPreviewStaticLight = Proxy->HasStaticShadowing() && bCastDynamicShadow && !IsPrecomputedLightingValid();
263 Объявляет — bool bShouldRenderShadow = bShouldRenderLight && bCastDynamicShadow && (!Proxy->HasStaticLighting() || bCreateShadowToPreviewStaticLight);
264 Возвращает bShouldRenderShadow
```

<a id="sym-1532677"></a>

## FLightSceneInfo::IsPrecomputedLightingValid

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 267 · function

```
bool FLightSceneInfo::IsPrecomputedLightingValid() const
```

AST · строки 267–270

```
269 Возвращает (bPrecomputedLightingIsValid && NumUnbuiltInteractions < GWholeSceneShadowUnbuiltInteractionThreshold) || !Proxy->HasStaticShadowing()
```

<a id="sym-1532678"></a>

## FLightSceneInfo::SetDynamicShadowMapChannel

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 272 · function

```
void FLightSceneInfo::SetDynamicShadowMapChannel(int32 NewChannel)
```

AST · строки 272–283

```
274 Если (Proxy->HasStaticShadowing())
279 Иначе
281   Записывает в DynamicShadowMapChannel значение NewChannel
```

<a id="sym-1532679"></a>

## FLightSceneInfo::GetDynamicShadowMapChannel

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 285 · function

```
int32 FLightSceneInfo::GetDynamicShadowMapChannel() const
```

AST · строки 285–295

```
287 Если (Proxy->HasStaticShadowing())
290   Возвращает Proxy->GetPreviewShadowMapChannel()
294 Возвращает DynamicShadowMapChannel
```

<a id="sym-1532680"></a>

## FLightSceneInfo::GetInteractionShadowPrimitives

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 297 · function

```
const TArray<FLightPrimitiveInteraction * > * FLightSceneInfo::GetInteractionShadowPrimitives() const
```

AST · строки 297–300

```
299 Возвращает bRecordInteractionShadowPrimitives ? &InteractionShadowPrimitives : nullptr
```

<a id="sym-1532681"></a>

## FLightSceneInfo::GetDynamicInteractionOftenMovingPrimitiveList

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 302 · function

```
FLightPrimitiveInteraction * FLightSceneInfo::GetDynamicInteractionOftenMovingPrimitiveList() const
```

AST · строки 302–305

```
304 Возвращает DynamicInteractionOftenMovingPrimitiveList
```

<a id="sym-1532682"></a>

## FLightSceneInfo::GetDynamicInteractionStaticPrimitiveList

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 307 · function

```
FLightPrimitiveInteraction * FLightSceneInfo::GetDynamicInteractionStaticPrimitiveList() const
```

AST · строки 307–310

```
309 Возвращает DynamicInteractionStaticPrimitiveList
```

<a id="sym-1532683"></a>

## FLightSceneInfo::IsAValidShadowPointLight

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 312 · function

```
bool FLightSceneInfo::IsAValidShadowPointLight(const FViewInfo & View,const FVisibleLightInfoArray & VisibleLightInfos,EShaderPlatform ShaderPlatform) const
```

AST · строки 312–330

```
314 Если (Proxy->GetLightType() != LightType_Point)
316   Возвращает false
319 Если (!FReadOnlyCVARCache::EnablePointLightShadows(ShaderPlatform))
321   Возвращает false
324 Объявляет — bool bShouldCastPointShadow = View.Family->EngineShowFlags.DynamicShadows && GetShadowQuality() > 0 && VisibleLightInfos[GetPersistentIndex()].AllProjectedShadows.Num() > 0 && VisibleLightInfos[GetPersistentIndex()].AllProjectedShadows.Last()->bAllocated;
329 Возвращает bShouldCastPointShadow
```

<a id="sym-1532684"></a>

## FLightSceneInfo::SetupMobileMovableLocalSpotLightShadowParameters

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 332 · function

```
bool FLightSceneInfo::SetupMobileMovableLocalSpotLightShadowParameters(const FViewInfo & View,const FVisibleLightInfoArray & VisibleLightInfos,FMobileMovableLocalLightShadowParameters & MobileMovableLocalLightShadowParameters) const
```

AST · строки 332–373

```
334 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FLightSceneProxy_SetupMobileMovableLocalLightShadowParameters)
336 Вызывает check(Proxy->IsLocalLight())
337 Объявляет — const uint8 LightType = Proxy->GetLightType();
339 Объявляет — bool bShouldCastShadow = View.Family->EngineShowFlags.DynamicShadows && GetShadowQuality() > 0 && LightType == LightType_Spot && VisibleLightInfos[Id].AllProjectedShadows.Num() > 0 && VisibleLightInfos[Id].AllProjectedShadows.Last()->bAllocated;
345 Если (bShouldCastShadow)
347   Объявляет — FProjectedShadowInfo* ProjectedShadowInfo = VisibleLightInfos[Id].AllProjectedShadows.Last();
348   Вызывает checkSlow(ProjectedShadowInfo && ProjectedShadowInfo->CacheMode != SDCM_StaticPrimitivesOnly)
350   Объявляет — const float TransitionSize = ProjectedShadowInfo->ComputeTransitionSize();
351   Вызывает checkSlow(TransitionSize > 0.0f)
353   Объявляет — float SoftTransitionScale = 1.0f / TransitionSize;
354   Объявляет — float ShadowFadeFraction = ProjectedShadowInfo->FadeAlphas[0];
356   Записывает в MobileMovableLocalLightShadowParameters.SpotLightShadowSharpenAndFadeFractionAndReceiverDepthBiasAndSoftTransitionScale значение FVector4f(Proxy->GetShadowSharpen() * 7.0f + 1.0f, ShadowFadeFraction, ProjectedShadowInfo->GetShaderReceiverDepthBias(), SoftTransitionScale)
358   Объявляет — const FMatrix WorldToShadowMatrix = ProjectedShadowInfo->GetWorldToShadowMatrix(MobileMovableLocalLightShadowParameters.SpotLightShadowmapMinMax);
359   Объявляет — FLightRenderParameters LightParameters;
360   Вызывает Proxy->GetLightShaderParameters(LightParameters)
362   Записывает в MobileMovableLocalLightShadowParameters.SpotLightShadowWorldToShadowMatrix значение FMatrix44f(FTranslationMatrix(LightParameters.WorldPosition) * WorldToShadowMatrix)
364   Объявляет — const FIntPoint ShadowBufferResolution = ProjectedShadowInfo->GetShadowBufferResolution();
365   Записывает в MobileMovableLocalLightShadowParameters.LocalLightShadowBufferSize значение FVector4f(ShadowBufferResolution.X, ShadowBufferResolution.Y, 1.0f / ShadowBufferResolution.X, 1.0f / ShadowBufferResolution.Y)
366   Записывает в MobileMovableLocalLightShadowParameters.LocalLightShadowTexture значение ProjectedShadowInfo->RenderTargets.DepthTarget->GetRHI()
367   Записывает в MobileMovableLocalLightShadowParameters.LocalLightShadowSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
370 Записывает в MobileMovableLocalLightShadowParameters.ShadowedBits значение GetShadowedBits(View, *this)
372 Возвращает bShouldCastShadow
```

<a id="sym-1532685"></a>

## FLightSceneInfo::ShouldRecordShadowSubjectsForMobile

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 375 · function

```
bool FLightSceneInfo::ShouldRecordShadowSubjectsForMobile() const
```

AST · строки 375–399

```
377 Если (Proxy == nullptr)
379   Возвращает false
383 Объявляет — const bool bCombinedStaticAndCSMEnabled = FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers();
384 Объявляет — const bool bMobileEnableMovableLightCSMShaderCulling = FReadOnlyCVARCache::MobileEnableMovableLightCSMShaderCulling();
386 Объявляет — static auto* CVarMobileCSMShaderCullingMethod = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.Shadow.CSMShaderCullingMethod"));
387 Объявляет — const uint32 MobileCSMCullingMode = CVarMobileCSMShaderCullingMethod->GetValueOnAnyThread() & 0xF;
389 Объявляет — const FLightSceneProxy* LightSceneProxy = Proxy;
391 Объявляет — bool bRenderMovableDirectionalLightCSM = LightSceneProxy->IsMovable() && ShouldRenderViewIndependentWholeSceneShadows();
393 Объявляет — bool bLightHasCombinedStaticAndCSMEnabled = bCombinedStaticAndCSMEnabled && LightSceneProxy->UseCSMForDynamicObjects();
394 Объявляет — bool bMovableLightUsingCSM = bMobileEnableMovableLightCSMShaderCulling && bRenderMovableDirectionalLightCSM;
396 Объявляет — bool bShouldRecordShadowSubjectsForMobile = (MobileCSMCullingMode == 2 || MobileCSMCullingMode == 3) && (bLightHasCombinedStaticAndCSMEnabled || bMovableLightUsingCSM);
398 Возвращает bShouldRecordShadowSubjectsForMobile
```

<a id="sym-1532686"></a>

## FLightSceneInfo::PackExtraData

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 401 · function

```
uint32 FLightSceneInfo::PackExtraData(bool bAllowStaticLighting,bool bLightFunction,bool bMegaLight,bool bClusteredDeferredSupported) const
```

AST · строки 401–457

```
403 Объявляет — uint32 Result = 0;
406 Объявляет — int32 ShadowMapChannel = Proxy->GetShadowMapChannel();
407 Объявляет — int32 CurrentDynamicShadowMapChannel = GetDynamicShadowMapChannel();
409 Если (!bAllowStaticLighting)
411   Записывает в ShadowMapChannel значение INDEX_NONE
415 Объявляет — uint32 ShadowMapChannelMask = (ShadowMapChannel == 0 ? 1 : 0) | (ShadowMapChannel == 1 ? 2 : 0) | (ShadowMapChannel == 2 ? 4 : 0) | (ShadowMapChannel == 3 ? 8 : 0) | (CurrentDynamicShadowMapChannel == 0 ? 16 : 0) | (CurrentDynamicShadowMapChannel == 1 ? 32 : 0) | (CurrentDynamicShadowMapChannel == 2 ? 64 : 0) | (CurrentDynamicShadowMapChannel == 3 ? 128 : 0);
425 Обновляет Result операцией |= с ShadowMapChannelMask << LIGHT_EXTRA_DATA_BIT_OFFSET_SHADOW_MAP_CHANNEL_MASK
428 Обновляет Result операцией |= с Proxy->GetLightingChannelMask() << LIGHT_EXTRA_DATA_BIT_OFFSET_LIGHTING_CHANNEL_MASK
431 Обновляет Result операцией |= с ((uint32)Proxy->GetLightType()) << LIGHT_EXTRA_DATA_BIT_OFFSET_LIGHT_TYPE
433 Объявляет — const uint32 CastShadows = Proxy->CastsDynamicShadow() ? 1 : 0;
434 Обновляет Result операцией |= с CastShadows << LIGHT_EXTRA_DATA_BIT_OFFSET_CAST_SHADOW
436 Объявляет — uint32 HasLightFunction = bLightFunction ? 1 : 0;
437 Обновляет Result операцией |= с HasLightFunction << LIGHT_EXTRA_DATA_BIT_OFFSET_HAS_LIGHT_FUNCTION
439 Обновляет Result операцией |= с Proxy->LightFunctionAtlasLightIndex << LIGHT_EXTRA_DATA_BIT_OFFSET_LIGHT_FUNCTION_ATLAS_LIGHT_INDEX
441 Объявляет — uint32 AffectsTranslucentLighting = Proxy->AffectsTranslucentLighting() ? 1 : 0;
442 Обновляет Result операцией |= с AffectsTranslucentLighting << LIGHT_EXTRA_DATA_BIT_OFFSET_AFFECT_TRANSLUCENT_LIGHTING
444 Объявляет — uint32 MegaLight = bMegaLight ? 1 : 0;
445 Обновляет Result операцией |= с MegaLight << LIGHT_EXTRA_DATA_BIT_OFFSET_MEGA_LIGHT
447 Объявляет — uint32 ClusteredDeferredSupported = bClusteredDeferredSupported ? 1 : 0;
448 Обновляет Result операцией |= с ClusteredDeferredSupported << LIGHT_EXTRA_DATA_BIT_OFFSET_CLUSTERED_DEFERRED_SUPPORTED
450 Объявляет — const uint32 CastVolumetricShadows = Proxy->CastsVolumetricShadow() ? 1 : 0;
451 Обновляет Result операцией |= с CastVolumetricShadows << LIGHT_EXTRA_DATA_BIT_OFFSET_CAST_VOLUMETRIC_SHADOWS
453 Объявляет — const uint32 UseTransmission = Proxy->Transmission() ? 1 : 0;
454 Обновляет Result операцией |= с UseTransmission << LIGHT_EXTRA_DATA_BIT_OFFSET_USE_TRANSMISSION
456 Возвращает Result
```

<a id="sym-1532687"></a>

## AreSpheresNotIntersecting

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 460 · function

```
bool AreSpheresNotIntersecting(const VectorRegister & A_XYZ,const VectorRegister & A_Radius,const VectorRegister & B_XYZ,const VectorRegister & B_Radius)
```

AST · строки 460–472

```
467 Объявляет — const VectorRegister DeltaVector = VectorSubtract(A_XYZ,B_XYZ);
468 Объявляет — const VectorRegister DistanceSquared = VectorDot3(DeltaVector,DeltaVector);
469 Объявляет — const VectorRegister MaxDistance = VectorAdd(A_Radius,B_Radius);
470 Объявляет — const VectorRegister MaxDistanceSquared = VectorMultiply(MaxDistance,MaxDistance);
471 Возвращает !!VectorAnyGreaterThan(DistanceSquared,MaxDistanceSquared)
```

<a id="sym-1532688"></a>

## FLightSceneInfoCompact::AffectsPrimitive

Source/Runtime/Renderer/Private/LightSceneInfo.cpp, строка 481 · function

```
bool FLightSceneInfoCompact::AffectsPrimitive(const FBoxSphereBounds & PrimitiveBounds,const FPrimitiveSceneProxy * PrimitiveSceneProxy) const
```

AST · строки 481–513

```
485 Если (LightType != LightType_Directional && AreSpheresNotIntersecting( BoundingSphereVector, VectorReplicate(BoundingSphereVector,3), VectorLoadFloat3(&PrimitiveBounds.Origin), VectorLoadFloat1(&PrimitiveBounds.SphereRadius) ))
492   Возвращает false
497 Если (!LightSceneInfo->Proxy->AffectsBounds(PrimitiveBounds))
499   Возвращает false
502 Если (LightSceneInfo->Proxy->CastsShadowsFromCinematicObjectsOnly() && !PrimitiveSceneProxy->CastsCinematicShadow())
504   Возвращает false
507 Если (!(LightSceneInfo->Proxy->GetLightingChannelMask() & PrimitiveSceneProxy->GetLightingChannelMask()))
509   Возвращает false
512 Возвращает true
```

<a id="sym-1532689"></a>

## FLightSceneInfoCompact::Init

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 56 · prototype

```
void FLightSceneInfoCompact::Init(FLightSceneInfo * InLightSceneInfo)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532664)

Комментарий исходника

```
Initializes the compact scene info from the light's full scene info.
```

<a id="sym-1532690"></a>

## FLightSceneInfoCompact::FLightSceneInfoCompact

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 59 · function

```
FLightSceneInfoCompact::FLightSceneInfoCompact()
```

AST · строки 59–61

```
59 Инициализирует — : LightSceneInfo(NULL)
61 Пустое тело функции.
```

<a id="sym-1532691"></a>

## FLightSceneInfoCompact::FLightSceneInfoCompact

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 64 · function

```
FLightSceneInfoCompact::FLightSceneInfoCompact(FLightSceneInfo * InLightSceneInfo)
```

Передаёт управление Init с аргументами InLightSceneInfo. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Init(InLightSceneInfo)
```

<a id="sym-1532692"></a>

## FLightSceneInfoCompact::AffectsPrimitive

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 76 · prototype

```
bool FLightSceneInfoCompact::AffectsPrimitive(const FBoxSphereBounds & PrimitiveBounds,const FPrimitiveSceneProxy * PrimitiveSceneProxy) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532688)

Комментарий исходника

```
Tests whether this light affects the given primitive.  This checks both the primitive and light settings for light relevance
and also calls AffectsBounds.

@param CompactPrimitiveSceneInfo - The primitive to test.
@return True if the light affects the primitive.
```

<a id="sym-1532693"></a>

## FSortedLightSceneInfo::FSortedLightSceneInfo

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 120 · function

```
FSortedLightSceneInfo::FSortedLightSceneInfo(const FLightSceneInfo * InLightSceneInfo)
```

AST · строки 120–127

```
121 Инициализирует — : LightSceneInfo(InLightSceneInfo), SimpleLightIndex(-1), bIsCompatibleWithLightFunctionAtlas(false)
125 Записывает в SortKey.Packed значение 0
126 Записывает в SortKey.Fields.bIsNotSimpleLight значение 1
```

<a id="sym-1532694"></a>

## FSortedLightSceneInfo::FSortedLightSceneInfo

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 129 · function

```
FSortedLightSceneInfo::FSortedLightSceneInfo(int32 InSimpleLightIndex)
```

AST · строки 129–136

```
130 Инициализирует — : LightSceneInfo(nullptr), SimpleLightIndex(InSimpleLightIndex), bIsCompatibleWithLightFunctionAtlas(false)
134 Записывает в SortKey.Packed значение 0
135 Записывает в SortKey.Fields.bIsNotSimpleLight значение 0
```

<a id="sym-1532695"></a>

## GetTypeHash

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 184 · function

```
uint32 GetTypeHash(const FPersistentShadowStateKey & Key)
```

AST · строки 184–187

```
186 Возвращает HashCombine(HashCombine((uint32)Key.AtlasIndex, (uint32)Key.ProjectionId), (uint32)Key.SubjectPrimitiveComponentIndex)
```

<a id="sym-1532696"></a>

## operator ==

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 189 · function

```
bool operator ==(const FPersistentShadowStateKey & A,const FPersistentShadowStateKey & B)
```

AST · строки 189–192

```
191 Возвращает A.AtlasIndex == B.AtlasIndex && A.ProjectionId == B.ProjectionId && A.SubjectPrimitiveComponentIndex == B.SubjectPrimitiveComponentIndex
```

<a id="sym-1532697"></a>

## FLightSceneInfo::GetPersistentIndex

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 237 · function

```
FPersistentId FLightSceneInfo::GetPersistentIndex() const
```

AST · строки 237–237

```
237 Возвращает Id
```

<a id="sym-1532698"></a>

## FLightSceneInfo::FLightSceneInfo

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 286 · prototype

```
FLightSceneInfo::FLightSceneInfo(FLightSceneProxy * InProxy,bool InbVisible)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532665)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1532699"></a>

## FLightSceneInfo::AddToScene

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 289 · prototype

```
void FLightSceneInfo::AddToScene()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532666)

Комментарий исходника

```
Adds the light to the scene.
```

<a id="sym-1532700"></a>

## FLightSceneInfo::ShouldCreateLightPrimitiveInteraction

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 296 · prototype

```
bool FLightSceneInfo::ShouldCreateLightPrimitiveInteraction(const FLightSceneInfoCompact & LightSceneInfoCompact,const FPrimitiveSceneInfoCompact & PrimitiveSceneInfoCompact)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532668)

Комментарий исходника

```
Returns true if the light affects the primitive
@param LightSceneInfoCompact Compact representation of the light
@param PrimitiveSceneInfoCompact Compact representation of the primitive
```

<a id="sym-1532701"></a>

## FLightSceneInfo::CreateLightPrimitiveInteraction

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 303 · prototype

```
void FLightSceneInfo::CreateLightPrimitiveInteraction(const FLightSceneInfoCompact & LightSceneInfoCompact,const FPrimitiveSceneInfoCompact & PrimitiveSceneInfoCompact)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532669)

Комментарий исходника

```
If the light affects the primitive, create an interaction, and process children 
@param LightSceneInfoCompact Compact representation of the light
@param PrimitiveSceneInfoCompact Compact representation of the primitive
```

<a id="sym-1532702"></a>

## FLightSceneInfo::RemoveFromScene

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 306 · prototype

```
void FLightSceneInfo::RemoveFromScene()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532670)

Комментарий исходника

```
Removes the light from the scene.
```

<a id="sym-1532703"></a>

## FLightSceneInfo::Detach

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 309 · prototype

```
void FLightSceneInfo::Detach()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532671)

Комментарий исходника

```
Detaches the light from the primitives it affects.
```

<a id="sym-1532704"></a>

## FLightSceneInfo::GetBoundingBox

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 312 · prototype

```
FBoxCenterAndExtent FLightSceneInfo::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532672)

Комментарий исходника

```
Octree bounds setup.
```

<a id="sym-1532705"></a>

## FLightSceneInfo::ShouldRenderLight

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 314 · prototype

```
bool FLightSceneInfo::ShouldRenderLight(const FViewInfo & View,bool bOffscreen=false) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532674)

<a id="sym-1532706"></a>

## FLightSceneInfo::ShouldRenderLightViewIndependent

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 317 · prototype

```
bool FLightSceneInfo::ShouldRenderLightViewIndependent() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532675)

Комментарий исходника

```
Encapsulates all View-Independent reasons to have this light render.
```

<a id="sym-1532707"></a>

## FLightSceneInfo::ShouldRenderViewIndependentWholeSceneShadows

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 320 · prototype

```
bool FLightSceneInfo::ShouldRenderViewIndependentWholeSceneShadows() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532676)

Комментарий исходника

```
Encapsulates all View-Independent reasons to render ViewIndependentWholeSceneShadows for this light
```

<a id="sym-1532708"></a>

## FLightSceneInfo::IsPrecomputedLightingValid

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 322 · prototype

```
bool FLightSceneInfo::IsPrecomputedLightingValid() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532677)

<a id="sym-1532709"></a>

## FLightSceneInfo::SetDynamicShadowMapChannel

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 324 · prototype

```
void FLightSceneInfo::SetDynamicShadowMapChannel(int32 NewChannel)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532678)

<a id="sym-1532710"></a>

## FLightSceneInfo::GetDynamicShadowMapChannel

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 326 · prototype

```
int32 FLightSceneInfo::GetDynamicShadowMapChannel() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532679)

<a id="sym-1532711"></a>

## FLightSceneInfo::GetInteractionShadowPrimitives

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 328 · prototype

```
const TArray<FLightPrimitiveInteraction * > * FLightSceneInfo::GetInteractionShadowPrimitives() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532680)

<a id="sym-1532712"></a>

## FLightSceneInfo::GetDynamicInteractionOftenMovingPrimitiveList

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 330 · prototype

```
FLightPrimitiveInteraction * FLightSceneInfo::GetDynamicInteractionOftenMovingPrimitiveList() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532681)

<a id="sym-1532713"></a>

## FLightSceneInfo::GetDynamicInteractionStaticPrimitiveList

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 332 · prototype

```
FLightPrimitiveInteraction * FLightSceneInfo::GetDynamicInteractionStaticPrimitiveList() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532682)

<a id="sym-1532714"></a>

## GetTypeHash

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 335 · function

```
uint32 GetTypeHash(const FLightSceneInfo * LightSceneInfo)
```

Возвращает результат GetTypeHash с аргументами LightSceneInfo->Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает GetTypeHash(LightSceneInfo->Id)
```

<a id="sym-1532715"></a>

## FLightSceneInfo::IsAValidShadowPointLight

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 340 · prototype

```
bool FLightSceneInfo::IsAValidShadowPointLight(const FViewInfo & View,const FVisibleLightInfoArray & VisibleLightInfos,EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532683)

<a id="sym-1532716"></a>

## FLightSceneInfo::SetupMobileMovableLocalSpotLightShadowParameters

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 342 · prototype

```
bool FLightSceneInfo::SetupMobileMovableLocalSpotLightShadowParameters(const FViewInfo & View,const FVisibleLightInfoArray & VisibleLightInfos,FMobileMovableLocalLightShadowParameters & MobileMovableLocalLightShadowParameters) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532684)

<a id="sym-1532717"></a>

## FLightSceneInfo::ShouldRecordShadowSubjectsForMobile

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 344 · prototype

```
bool FLightSceneInfo::ShouldRecordShadowSubjectsForMobile() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532685)

<a id="sym-1532718"></a>

## FLightSceneInfo::PackExtraData

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 348 · prototype

```
uint32 FLightSceneInfo::PackExtraData(bool bAllowStaticLighting,bool bLightFunction,bool bMegaLight,bool bClusteredDeferredSupported) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532686)

Комментарий исходника

```
Extra data such as shadow channel masks, light type and flags packed into a uint32.
Unpacked in shader using helper functions defined in LightData.ush
```

<a id="sym-1532719"></a>

## FLightOctreeSemantics::GetBoundingBox

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 360 · function

```
FBoxCenterAndExtent FLightOctreeSemantics::GetBoundingBox(const FLightSceneInfoCompact & Element)
```

Возвращает результат Element.LightSceneInfo->GetBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает Element.LightSceneInfo->GetBoundingBox()
```

<a id="sym-1532720"></a>

## FLightOctreeSemantics::AreElementsEqual

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 365 · function

```
bool FLightOctreeSemantics::AreElementsEqual(const FLightSceneInfoCompact & A,const FLightSceneInfoCompact & B)
```

Результат определяет оператор == для левого операнда A.LightSceneInfo и правого операнда B.LightSceneInfo.

AST · строки 365–368

```
367 Возвращает A.LightSceneInfo == B.LightSceneInfo
```

<a id="sym-1532721"></a>

## FLightOctreeSemantics::SetElementId

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 370 · function

```
void FLightOctreeSemantics::SetElementId(const FLightSceneInfoCompact & Element,FOctreeElementId2 Id)
```

Выполняет присваивание Element.LightSceneInfo->OctreeId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–373

```
372 Записывает в Element.LightSceneInfo->OctreeId значение Id
```

<a id="sym-1532722"></a>

## FLightOctreeSemantics::ApplyOffset

Source/Runtime/Renderer/Private/LightSceneInfo.h, строка 375 · function

```
void FLightOctreeSemantics::ApplyOffset(FLightSceneInfoCompact & Element,FVector Offset)
```

AST · строки 375–379

```
377 Объявляет — VectorRegister OffsetReg = VectorLoadFloat3_W0(&Offset);
378 Записывает в Element.BoundingSphereVector значение VectorAdd(Element.BoundingSphereVector, OffsetReg)
```

<a id="sym-1532723"></a>

## GetLightShaftDownsampleFactor

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 73 · function

```
int32 GetLightShaftDownsampleFactor()
```

Возвращает результат FMath::Clamp с аргументами GLightShaftDownsampleFactor, 1, 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FMath::Clamp(GLightShaftDownsampleFactor, 1, 8)
```

<a id="sym-1532724"></a>

## GetLightScreenPosition

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 78 · function

```
FVector4f GetLightScreenPosition(const FViewInfo & View,const FLightSceneProxy & LightSceneProxy)
```

AST · строки 78–81

```
80 Возвращает (FVector4f)View.WorldToScreen(LightSceneProxy.GetLightPositionForLightShafts(View.ViewMatrices.GetViewOrigin()))
```

<a id="sym-1532725"></a>

## GetMobileLightShaftInfo

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 83 · function

```
FMobileLightShaftInfo GetMobileLightShaftInfo(const FViewInfo & View,const FLightSceneInfo & LightSceneInfo)
```

AST · строки 83–97

```
85 Объявляет — const FLightSceneProxy& LightSceneProxy = *LightSceneInfo.Proxy;
86 Объявляет — const FLinearColor BloomScale(LightSceneInfo.BloomScale, LightSceneInfo.BloomScale, LightSceneInfo.BloomScale, 1.0f);
87 Объявляет — const FVector4f LightScreenPosition = GetLightScreenPosition(View, LightSceneProxy);
89 Объявляет — FMobileLightShaftInfo LightShaft;
90 Записывает в LightShaft.Center значение FVector2D(LightScreenPosition.X / LightScreenPosition.W, LightScreenPosition.Y / LightScreenPosition.W)
91 Записывает в LightShaft.ColorMask значение LightSceneInfo.BloomTint
92 Записывает в LightShaft.ColorApply значение LightSceneInfo.BloomTint
93 Обновляет LightShaft.ColorMask операцией *= с BloomScale
94 Обновляет LightShaft.ColorApply операцией *= с BloomScale
95 Записывает в LightShaft.BloomMaxBrightness значение LightSceneInfo.BloomMaxBrightness
96 Возвращает LightShaft
```

<a id="sym-1532726"></a>

## GetLightShaftBloomOutput

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 105 · function

```
ELightShaftBloomOutput GetLightShaftBloomOutput(const FSceneViewFamily & ViewFamily)
```

AST · строки 105–108

```
107 Возвращает (ViewFamily.AllowTranslucencyAfterDOF() && GLightShaftRenderAfterDOF) ? ELightShaftBloomOutput::SeparateTranslucency : ELightShaftBloomOutput::SceneColor
```

<a id="sym-1532727"></a>

## ShouldRenderLightShafts

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 110 · function

```
bool ShouldRenderLightShafts(const FSceneViewFamily & ViewFamily)
```

AST · строки 110–120

```
112 Возвращает GLightShafts && ViewFamily.EngineShowFlags.LightShafts && ViewFamily.EngineShowFlags.Lighting && !ViewFamily.UseDebugViewPS() && !ViewFamily.EngineShowFlags.VisualizeDOF && !ViewFamily.EngineShowFlags.VisualizeBuffer && !ViewFamily.EngineShowFlags.VisualizeHDR && !ViewFamily.EngineShowFlags.VisualizeMotionBlur
```

<a id="sym-1532728"></a>

## ShouldRenderLightShaftsForLight

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 122 · function

```
bool ShouldRenderLightShaftsForLight(const FViewInfo & View,const FLightSceneProxy & LightSceneProxy)
```

AST · строки 122–130

```
124 Если (LightSceneProxy.GetLightType() == LightType_Directional)
127   Возвращает GetLightScreenPosition(View, LightSceneProxy).W > 0.0f
129 Возвращает false
```

<a id="sym-1532729"></a>

## SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 139 · function

```
FLightShaftPixelShaderParameters, SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 139–190

```
154 Объявляет — const FLightSceneProxy& LightSceneProxy = *LightSceneInfo.Proxy;
155 Объявляет — const FScreenPassTextureViewportParameters SceneViewportParameters = GetScreenPassTextureViewportParameters(SceneViewport);
156 Объявляет — const FScreenPassTextureViewportParameters LightShaftParameters = GetScreenPassTextureViewportParameters(LightShaftViewport);
158 Объявляет — const FVector2D LightShaftRectToExtentRatio = LightShaftViewport.GetRectToExtentRatio();
159 Объявляет — const FVector2f LightShaftAspectRatio(LightShaftRectToExtentRatio.X, (float)LightShaftViewport.Extent.X * LightShaftRectToExtentRatio.Y / LightShaftViewport.Extent.Y);
160 Объявляет — const FVector2f LightShaftAspectRatioInverse = FVector2f(1.0f) / LightShaftAspectRatio;
162 Объявляет — FLightShaftPixelShaderParameters Parameters;
163 Записывает в Parameters.View значение View.ViewUniformBuffer
164 Записывает в Parameters.AspectRatioAndInvAspectRatio значение FVector4f(LightShaftAspectRatio, LightShaftAspectRatioInverse)
167 Объявляет — const FVector4f LightScreenPosition = GetLightScreenPosition(View, LightSceneProxy);
168 Объявляет — const float InvW = 1.0f / LightScreenPosition.W;
169 Объявляет — const float Y = (GProjectionSignY > 0.0f) ? LightScreenPosition.Y : 1.0f - LightScreenPosition.Y;
170 Объявляет — const FVector2f ScreenSpaceBlurOrigin( View.ViewRect.Min.X + (0.5f + LightScreenPosition.X * 0.5f * InvW) * View.ViewRect.Width(), View.ViewRect.Min.Y + (0.5f - Y * 0.5f * InvW) * View.ViewRect.Height());
174 Записывает в Parameters.TextureSpaceBlurOrigin значение ScreenSpaceBlurOrigin * SceneViewportParameters.ExtentInverse * LightShaftAspectRatioInverse
177 Записывает в Parameters.UVMinMax значение FVector4f(LightShaftParameters.UVViewportBilinearMin, LightShaftParameters.UVViewportBilinearMax)
179 Объявляет — const FLinearColor BloomTint = LightSceneInfo.BloomTint;
180 Записывает в Parameters.BloomTintAndThreshold значение FVector4f(BloomTint.R, BloomTint.G, BloomTint.B, LightSceneInfo.BloomThreshold)
181 Записывает в Parameters.BloomMaxBrightness значение LightSceneInfo.BloomMaxBrightness
183 Объявляет — float OcclusionMaskDarkness;
184 Объявляет — float OcclusionDepthRange;
185 Вызывает LightSceneProxy.GetLightShaftOcclusionParameters(OcclusionMaskDarkness, OcclusionDepthRange)
187 Записывает в Parameters.LightShaftParameters значение FVector4f(1.0f / OcclusionDepthRange, LightSceneInfo.BloomScale, 1, OcclusionMaskDarkness)
189 Возвращает Parameters
```

<a id="sym-1532730"></a>

## FDownsampleLightShaftsVertexShader::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 195 · prototype

```
FDownsampleLightShaftsVertexShader::DECLARE_GLOBAL_SHADER(FDownsampleLightShaftsVertexShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532731"></a>

## FDownsampleLightShaftsVertexShader::SHADER_USE_PARAMETER_STRUCT_WITH_LEGACY_BASE

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 196 · prototype

```
FDownsampleLightShaftsVertexShader::SHADER_USE_PARAMETER_STRUCT_WITH_LEGACY_BASE(FDownsampleLightShaftsVertexShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1796)

<a id="sym-1532732"></a>

## FDownsampleLightShaftsVertexShader::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 199 · function

```
FParameters, FDownsampleLightShaftsVertexShader::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 199–205

```
204 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532733"></a>

## FDownsampleLightShaftsPixelShader::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 213 · prototype

```
FDownsampleLightShaftsPixelShader::DECLARE_GLOBAL_SHADER(FDownsampleLightShaftsPixelShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532734"></a>

## FDownsampleLightShaftsPixelShader::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 214 · prototype

```
FDownsampleLightShaftsPixelShader::SHADER_USE_PARAMETER_STRUCT(FDownsampleLightShaftsPixelShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532735"></a>

## FDownsampleLightShaftsPixelShader::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 225 · function

```
bool FDownsampleLightShaftsPixelShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532736"></a>

## FBlurLightShaftsPixelShader::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 236 · prototype

```
FBlurLightShaftsPixelShader::DECLARE_GLOBAL_SHADER(FBlurLightShaftsPixelShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532737"></a>

## FBlurLightShaftsPixelShader::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 237 · prototype

```
FBlurLightShaftsPixelShader::SHADER_USE_PARAMETER_STRUCT(FBlurLightShaftsPixelShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532738"></a>

## FBlurLightShaftsPixelShader::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 240 · function

```
FParameters, FBlurLightShaftsPixelShader::SHADER_PARAMETER_STRUCT_INCLUDE(FLightShaftPixelShaderParameters,LightShafts)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 240–249

```
248 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532739"></a>

## FBlurLightShaftsPixelShader::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 251 · function

```
void FBlurLightShaftsPixelShader::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 251–254

```
253 Вызывает OutEnvironment.SetDefine(TEXT("NUM_SAMPLES"), GLightShaftBlurNumSamples)
```

<a id="sym-1532740"></a>

## FFinishOcclusionPixelShader::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 262 · prototype

```
FFinishOcclusionPixelShader::DECLARE_GLOBAL_SHADER(FFinishOcclusionPixelShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532741"></a>

## FFinishOcclusionPixelShader::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 263 · prototype

```
FFinishOcclusionPixelShader::SHADER_USE_PARAMETER_STRUCT(FFinishOcclusionPixelShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532742"></a>

## FFinishOcclusionPixelShader::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 266 · function

```
FParameters, FFinishOcclusionPixelShader::SHADER_PARAMETER_STRUCT_INCLUDE(FLightShaftPixelShaderParameters,LightShafts)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 266–274

```
273 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532743"></a>

## FApplyLightShaftsPixelShader::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 282 · prototype

```
FApplyLightShaftsPixelShader::DECLARE_GLOBAL_SHADER(FApplyLightShaftsPixelShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532744"></a>

## FApplyLightShaftsPixelShader::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 283 · prototype

```
FApplyLightShaftsPixelShader::SHADER_USE_PARAMETER_STRUCT(FApplyLightShaftsPixelShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532745"></a>

## FApplyLightShaftsPixelShader::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 286 · function

```
FParameters, FApplyLightShaftsPixelShader::SHADER_PARAMETER_STRUCT_INCLUDE(FLightShaftPixelShaderParameters,LightShafts)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 286–294

```
293 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1532746"></a>

## CreateLightShaftTexture

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 299 · function

```
FScreenPassRenderTarget CreateLightShaftTexture(FRDGBuilder & GraphBuilder,FScreenPassTextureViewport Viewport,const TCHAR * Name)
```

AST · строки 299–303

```
301 Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(Viewport.Extent, PF_FloatRGB, FClearValueBinding::White, TexCreate_ShaderResource | TexCreate_RenderTargetable);
302 Возвращает FScreenPassRenderTarget(GraphBuilder.CreateTexture(Desc, Name), Viewport.Rect, ERenderTargetLoadAction::ENoAction)
```

<a id="sym-1532747"></a>

## AddDownsamplePass

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 305 · function

```
FScreenPassTexture AddDownsamplePass(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FLightShaftPixelShaderParameters & LightShaftParameters,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTextures,FScreenPassTextureViewport SceneViewport,FScreenPassTextureViewport OutputViewport,ELightComponentType LightComponentType,ELightShaftTechnique LightShaftTechnique)
```

AST · строки 305–345

```
315 Объявляет — const FScreenPassRenderTarget Output = CreateLightShaftTexture(GraphBuilder, OutputViewport, TEXT("LightShaftDownsample"));
317 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FDownsampleLightShaftsPixelShader::FParameters>();
318 Записывает в PassParameters->LightShafts значение LightShaftParameters
319 Записывает в PassParameters->SceneTextures значение SceneTextures
320 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
322 Объявляет — FDownsampleLightShaftsPixelShader::FPermutationDomain PixelPermutationVector;
323 Вызывает PixelPermutationVector.Set<FDownsampleLightShaftsPixelShader::FOcclusionTerm>(LightShaftTechnique == ELightShaftTechnique::Occlusion)
325 Объявляет — TShaderMapRef<FDownsampleLightShaftsPixelShader> PixelShader(View.ShaderMap, PixelPermutationVector);
326 Объявляет — TShaderMapRef<FDownsampleLightShaftsVertexShader> VertexShader(View.ShaderMap);
328 Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("Downsample %dx%d", OutputViewport.Rect.Width(), OutputViewport.Rect.Height()), View, OutputViewport, SceneViewport, FScreenPassPipelineState(VertexShader, PixelShader), PassParameters, [VertexShader, PixelShader, PassParameters](FRHICommandList& RHICmdList) { FDownsampleLightShaftsVertexShader::FParameters VertexParameters; VertexParameters.View = PassParameters->LightShafts.View; SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VertexParameters); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); })
344 Возвращает FScreenPassTexture(Output)
```

<a id="sym-1532748"></a>

## AddDownsamplePass::__anon861828850102

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 337 · function

```
AddDownsamplePass::__anon861828850102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 337–342

```
336 Захват лямбды — [VertexShader, PixelShader, PassParameters]
338 Объявляет — FDownsampleLightShaftsVertexShader::FParameters VertexParameters;
339 Записывает в VertexParameters.View значение PassParameters->LightShafts.View
340 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VertexParameters)
341 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
```

<a id="sym-1532749"></a>

## AddTemporalAAPass

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 347 · function

```
FScreenPassTexture AddTemporalAAPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,const TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTextures,FTemporalAAHistory * HistoryState,FScreenPassTexture LightShafts)
```

AST · строки 347–368

```
354 Если (IsTemporalAccumulationBasedMethod(View.AntiAliasingMethod) && HistoryState && GLightShaftAllowTAA)
356   Объявляет — const FSceneTextureParameters SceneTextureParameters = GetSceneTextureParameters(GraphBuilder, SceneTextures);
358   Объявляет — FTAAPassParameters TAAParameters(View);
359   Записывает в TAAParameters.Pass значение ETAAPassConfig::LightShaft
360   Записывает в TAAParameters.SceneDepthTexture значение SceneTextureParameters.SceneDepthTexture
361   Записывает в TAAParameters.SceneVelocityTexture значение SceneTextureParameters.GBufferVelocityTexture
362   Вызывает TAAParameters.SetupViewRect(View, GetLightShaftDownsampleFactor())
363   Записывает в TAAParameters.SceneColorInput значение LightShafts.Texture
365   Записывает в LightShafts.Texture значение AddTemporalAAPass(GraphBuilder, View, TAAParameters, *HistoryState, HistoryState).SceneColor
367 Возвращает LightShafts
```

<a id="sym-1532750"></a>

## AddRadialBlurPass

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 370 · function

```
FScreenPassTexture AddRadialBlurPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FLightShaftPixelShaderParameters & LightShaftParameters,FScreenPassTexture LightShafts)
```

AST · строки 370–394

```
376 Объявляет — const uint32 NumPasses = FMath::Max(GLightShaftBlurPasses, 0);
378 Цикл — for (uint32 PassIndex = 0; PassIndex < NumPasses; PassIndex++)
380   Объявляет — const FScreenPassRenderTarget Output = CreateLightShaftTexture(GraphBuilder, FScreenPassTextureViewport(LightShafts), TEXT("LightShaftBlur"));
382   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FBlurLightShaftsPixelShader::FParameters>();
383   Записывает в PassParameters->LightShafts значение LightShaftParameters
384   Записывает в PassParameters->SourceTexture значение LightShafts.Texture
385   Записывает в PassParameters->RadialBlurParameters значение FVector4f(GLightShaftBlurNumSamples, GLightShaftFirstPassDistance, PassIndex)
386   Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
388   Объявляет — TShaderMapRef<FBlurLightShaftsPixelShader> PixelShader(View.ShaderMap);
389   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("RadialBlur(%d)", PassIndex), View, FScreenPassTextureViewport(Output), FScreenPassTextureViewport(LightShafts), PixelShader, PassParameters)
390   Записывает в LightShafts значение Output
393 Возвращает LightShafts
```

<a id="sym-1532751"></a>

## AddLightShaftSetupPass

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 396 · function

```
FScreenPassTexture AddLightShaftSetupPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FLightShaftPixelShaderParameters & LightShaftParameters,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTextures,FScreenPassTextureViewport SceneViewport,FScreenPassTextureViewport LightShaftViewport,FTemporalAAHistory * LightShaftTemporalHistory,ELightComponentType LightComponentType,ELightShaftTechnique LightShaftTechnique)
```

AST · строки 396–412

```
407 Объявляет — FScreenPassTexture LightShafts;
408 Записывает в LightShafts значение AddDownsamplePass(GraphBuilder, View, LightShaftParameters, SceneTextures, SceneViewport, LightShaftViewport, LightComponentType, LightShaftTechnique)
409 Записывает в LightShafts значение AddTemporalAAPass(GraphBuilder, View, SceneTextures, LightShaftTemporalHistory, LightShafts)
410 Записывает в LightShafts значение AddRadialBlurPass(GraphBuilder, View, LightShaftParameters, LightShafts)
411 Возвращает LightShafts
```

<a id="sym-1532752"></a>

## AddOcclusionTermPass

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 414 · function

```
void AddOcclusionTermPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FLightShaftPixelShaderParameters & LightShaftParameters,FScreenPassTexture LightShafts,FScreenPassRenderTarget Output)
```

AST · строки 414–428

```
421 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FFinishOcclusionPixelShader::FParameters>();
422 Записывает в PassParameters->LightShafts значение LightShaftParameters
423 Записывает в PassParameters->SourceTexture значение LightShafts.Texture
424 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
426 Объявляет — TShaderMapRef<FFinishOcclusionPixelShader> PixelShader(View.ShaderMap);
427 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("FinishOcclusionTerm"), View, FScreenPassTextureViewport(Output), FScreenPassTextureViewport(LightShafts), PixelShader, PassParameters)
```

<a id="sym-1532753"></a>

## FDeferredShadingSceneRenderer::RenderLightShaftOcclusion

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 430 · function

```
FRDGTextureRef FDeferredShadingSceneRenderer::RenderLightShaftOcclusion(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures)
```

AST · строки 430–512

```
434 Объявляет — FScreenPassRenderTarget Output;
436 Если (ShouldRenderLightShafts(ViewFamily))
438   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "LightShafts (Occlusion)")
440   Перебор — for (const FLightSceneInfoCompact& LightSceneInfoCompact : Scene->Lights)
442     Объявляет — const FLightSceneInfo& LightSceneInfo = *LightSceneInfoCompact.LightSceneInfo;
443     Объявляет — const FLightSceneProxy& LightSceneProxy = *LightSceneInfo.Proxy;
444     Объявляет — const ELightComponentType LightComponentType = static_cast<ELightComponentType>(LightSceneProxy.GetLightType());
446     Если (LightComponentType != LightType_Directional)
448       Переходит к следующей итерации — continue;
451     Объявляет — float OcclusionMaskDarkness;
452     Объявляет — float OcclusionDepthRange;
453     Объявляет — const bool bEnableOcclusion = LightSceneProxy.GetLightShaftOcclusionParameters(OcclusionMaskDarkness, OcclusionDepthRange);
455     Если (bEnableOcclusion)
457       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
459         Объявляет — const FViewInfo& View = Views[ViewIndex];
461         Если (ShouldRenderLightShaftsForLight(View, LightSceneProxy))
463           Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
464           Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
465           Вызывает INC_DWORD_STAT(STAT_LightShaftsLights)
467           Объявляет — const FScreenPassTextureViewport SceneViewport(SceneTextures.Config.Extent, View.ViewRect);
468           Объявляет — const FScreenPassTextureViewport OutputViewport(GetDownscaledViewport(SceneViewport, GetLightShaftDownsampleFactor()));
469           Объявляет — const FLightShaftPixelShaderParameters LightShaftParameters = GetLightShaftParameters(View, LightSceneInfo, SceneViewport, OutputViewport);
470           Объявляет — FTemporalAAHistory* TemporalHistory = nullptr;
472           Если (!Output.IsValid())
474             Записывает в Output значение CreateLightShaftTexture(GraphBuilder, OutputViewport, TEXT("LightShaftOcclusion"))
477             Записывает в Output.LoadAction значение Views.Num() > 1 ? ERenderTargetLoadAction::EClear : Output.LoadAction
479           Иначе
481             Записывает в Output.ViewRect значение OutputViewport.Rect
482             Вызывает Output.UpdateVisualizeTextureExtent()
485           Если (View.State)
487             Записывает в TemporalHistory значение &static_cast<FSceneViewState*>(View.State)->LightShaftOcclusionHistory
490           Объявляет — FScreenPassTexture LightShafts = AddLightShaftSetupPass( GraphBuilder, View, LightShaftParameters, SceneTextures.UniformBuffer, SceneViewport, OutputViewport, TemporalHistory, LightComponentType, ELightShaftTechnique::Occlusion);
501           Вызывает AddOcclusionTermPass(GraphBuilder, View, LightShaftParameters, LightShafts, Output)
504           Записывает в Output.LoadAction значение ERenderTargetLoadAction::ELoad
511 Возвращает Output.Texture
```

<a id="sym-1532754"></a>

## AddLightShaftBloomPass

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 514 · function

```
void AddLightShaftBloomPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FLightShaftPixelShaderParameters & LightShaftParameters,FScreenPassTexture LightShafts,FScreenPassTextureViewport OutputViewport,FRenderTargetBinding OutputBinding)
```

AST · строки 514–534

```
522 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FApplyLightShaftsPixelShader::FParameters>();
523 Записывает в PassParameters->LightShafts значение LightShaftParameters
524 Записывает в PassParameters->SourceTexture значение LightShafts.Texture
525 Записывает в PassParameters->RenderTargets[0] значение OutputBinding
526 Записывает в PassParameters->RenderTargets.ResolveRect значение FResolveRect(OutputViewport.Rect)
528 Объявляет — const FScreenPassTextureViewport InputViewport(LightShafts);
530 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(View.ShaderMap);
531 Объявляет — TShaderMapRef<FApplyLightShaftsPixelShader> PixelShader(View.ShaderMap);
532 Объявляет — FRHIBlendState* BlendState = TStaticBlendState<CW_RGB, BO_Add, BF_One, BF_One>::GetRHI();
533 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("Bloom"), View, OutputViewport, InputViewport, VertexShader, PixelShader, BlendState, PassParameters)
```

<a id="sym-1532755"></a>

## FDeferredShadingSceneRenderer::RenderLightShaftBloom

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 536 · function

```
void FDeferredShadingSceneRenderer::RenderLightShaftBloom(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FTranslucencyPassResourcesMap & OutTranslucencyResourceMap)
```

AST · строки 536–666

```
541 Если (ShouldRenderLightShafts(ViewFamily))
543   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "LightShafts (Bloom)")
545   Объявляет — TBitArray<TInlineAllocator<1, SceneRenderingBitArrayAllocator>> ViewsToRender(false, Views.Num());
547   Перебор — for (const FLightSceneInfoCompact& LightSceneInfoCompact : Scene->Lights)
549     Объявляет — const FLightSceneInfo& LightSceneInfo = *LightSceneInfoCompact.LightSceneInfo;
550     Объявляет — const FLightSceneProxy& LightSceneProxy = *LightSceneInfo.Proxy;
551     Объявляет — const ELightComponentType LightComponentType = static_cast<ELightComponentType>(LightSceneProxy.GetLightType());
553     Если (LightSceneInfo.bEnableLightShaftBloom)
555       Объявляет — bool bWillRenderLightShafts = false;
557       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
559         Объявляет — const FViewInfo& View = Views[ViewIndex];
560         Объявляет — const bool bRenderLight = ShouldRenderLightShaftsForLight(View, LightSceneProxy);
561         Записывает в ViewsToRender[ViewIndex] значение bRenderLight
562         Обновляет bWillRenderLightShafts операцией |= с bRenderLight
565       Если (bWillRenderLightShafts)
568         Объявляет — FRDGTextureMSAA OutputTexture(SceneTextures.Color.Target);
569         Объявляет — ERenderTargetLoadAction OutputLoadAction = ERenderTargetLoadAction::ELoad;
570         Объявляет — float OutputViewRectScale = 1.0f;
573         Объявляет — const ELightShaftBloomOutput BloomOutput = GetLightShaftBloomOutput(ViewFamily);
574         Объявляет — bool bUpdateViewsSeparateTranslucency = false;
575         Если (BloomOutput == ELightShaftBloomOutput::SeparateTranslucency)
577           Объявляет — FTranslucencyPassResources& TranslucencyPassResources = OutTranslucencyResourceMap.Get(/* ViewIndex = */ 0, ETranslucencyPass::TPT_TranslucencyAfterDOF);
579           Если (!TranslucencyPassResources.IsValid())
581             Записывает в OutputLoadAction значение ERenderTargetLoadAction::EClear
583             Объявляет — const bool bIsModulate = false;
584             Записывает в OutputTexture значение CreatePostDOFTranslucentTexture(GraphBuilder, ETranslucencyPass::TPT_TranslucencyAfterDOF, SeparateTranslucencyDimensions, bIsModulate, ShaderPlatform)
587             Записывает в bUpdateViewsSeparateTranslucency значение true
589           Иначе
591             Записывает в OutputTexture значение TranslucencyPassResources.ColorTexture
593           Записывает в OutputViewRectScale значение SeparateTranslucencyDimensions.Scale
596         Объявляет — const FRenderTargetBinding OutputBinding(OutputTexture.Target, OutputTexture.Resolve, OutputLoadAction);
598         Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
600           Объявляет — const FViewInfo& View = Views[ViewIndex];
602           Если (ViewsToRender[ViewIndex])
604             Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
605             Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
606             Вызывает INC_DWORD_STAT(STAT_LightShaftsLights)
608             Объявляет — const FScreenPassTextureViewport SceneViewport(SceneTextures.Config.Extent, View.ViewRect);
609             Объявляет — const FScreenPassTextureViewport LightShaftViewport(GetDownscaledViewport(SceneViewport, GetLightShaftDownsampleFactor()));
610             Объявляет — const FScreenPassTextureViewport OutputViewport(OutputTexture.Target, GetScaledRect(View.ViewRect, OutputViewRectScale));
611             Объявляет — const FLightShaftPixelShaderParameters LightShaftParameters = GetLightShaftParameters(View, LightSceneInfo, SceneViewport, LightShaftViewport);
612             Объявляет — FTemporalAAHistory* TemporalHistory = nullptr;
614             Если (View.State)
616               Объявляет — FSceneViewState* ViewState = static_cast<FSceneViewState*>(View.State);
617               Объявляет — TUniquePtr<FTemporalAAHistory>* Entry = ViewState->LightShaftBloomHistoryRTs.Find(LightSceneProxy.GetLightComponentId());
618               Если (Entry == nullptr)
620                 Записывает в TemporalHistory значение new FTemporalAAHistory
621                 Вызывает ViewState->LightShaftBloomHistoryRTs.Emplace(LightSceneProxy.GetLightComponentId(), TemporalHistory)
623               Иначе
625                 Записывает в TemporalHistory значение Entry->Get()
629             Объявляет — FScreenPassTexture LightShafts = AddLightShaftSetupPass( GraphBuilder, View, LightShaftParameters, SceneTextures.UniformBuffer, SceneViewport, LightShaftViewport, TemporalHistory, LightComponentType, ELightShaftTechnique::Bloom);
640             Вызывает AddLightShaftBloomPass(GraphBuilder, View, LightShaftParameters, LightShafts, OutputViewport, OutputBinding)
641             Записывает в OutputLoadAction значение ERenderTargetLoadAction::ELoad
643             Объявляет — FTranslucencyPassResources& TranslucencyPassResources = OutTranslucencyResourceMap.Get(ViewIndex, ETranslucencyPass::TPT_TranslucencyAfterDOF);
644             Если (bUpdateViewsSeparateTranslucency)
646               Записывает в TranslucencyPassResources.ViewRect значение OutputViewport.Rect
647               Записывает в TranslucencyPassResources.ColorTexture значение OutputTexture
649             Иначе
649               Если (TranslucencyPassResources.IsValid())
651                 Если (BloomOutput == ELightShaftBloomOutput::SeparateTranslucency)
653                   Вызывает ensure(TranslucencyPassResources.ViewRect == OutputViewport.Rect)
655                 Иначе
657                   Вызывает ensure(View.ViewRect == OutputViewport.Rect)
```

<a id="sym-1532756"></a>

## FSceneViewState::TrimHistoryRenderTargets

Source/Runtime/Renderer/Private/LightShaftRendering.cpp, строка 669 · function

```
void FSceneViewState::TrimHistoryRenderTargets(const FScene * InScene)
```

AST · строки 669–693

```
671 Цикл — for (TMap<FLightComponentId, TUniquePtr<FTemporalAAHistory>>::TIterator It(LightShaftBloomHistoryRTs); It; ++It)
673   Объявляет — bool bLightIsUsed = false;
675   Перебор — for (const FLightSceneInfoCompact& LightSceneInfoCompact : InScene->Lights)
677     Объявляет — const FLightSceneInfo* const LightSceneInfo = LightSceneInfoCompact.LightSceneInfo;
679     Если (LightSceneInfo->Proxy->GetLightComponentId() == It.Key())
681       Записывает в bLightIsUsed значение true
682       Выходит из ближайшего цикла или switch — break;
686   Если (!bLightIsUsed)
690     Вызывает It.RemoveCurrent()
```

<a id="sym-1532757"></a>

## GetMobileLightShaftInfo

Source/Runtime/Renderer/Private/LightShaftRendering.h, строка 23 · prototype

```
FMobileLightShaftInfo GetMobileLightShaftInfo(const FViewInfo & View,const FLightSceneInfo & LightSceneInfo)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532725)

Комментарий исходника

```
Returns mobile light shaft info for the light.
```

<a id="sym-1532758"></a>

## ShouldRenderLightShafts

Source/Runtime/Renderer/Private/LightShaftRendering.h, строка 26 · prototype

```
bool ShouldRenderLightShafts(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532727)

Комментарий исходника

```
Returns whether light shafts globally are enabled.
```

<a id="sym-1532759"></a>

## ShouldRenderLightShaftsForLight

Source/Runtime/Renderer/Private/LightShaftRendering.h, строка 29 · prototype

```
bool ShouldRenderLightShaftsForLight(const FViewInfo & View,const FLightSceneProxy & LightSceneProxy)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532728)

Комментарий исходника

```
Returns whether the light proxy is eligible for light shaft rendering. Assumes light shafts are enabled.
```

<a id="sym-1532760"></a>

## GetLightShaftDownsampleFactor

Source/Runtime/Renderer/Private/LightShaftRendering.h, строка 32 · prototype

```
int32 GetLightShaftDownsampleFactor()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532723)

Комментарий исходника

```
Returns the current downsample factor for the light shaft render target.
```

<a id="sym-1532761"></a>

## GetLocalFogVolumeTilePixelSize

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 84 · function

```
uint32 GetLocalFogVolumeTilePixelSize()
```

AST · строки 84–87

```
86 Возвращает FMath::Max(8u, FMath::Min(512u, (uint32)CVarLocalFogVolumeTilePixelSize.GetValueOnRenderThread()))
```

<a id="sym-1532762"></a>

## GetLocalFogVolumeTileCullingUseAsync

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 89 · function

```
bool GetLocalFogVolumeTileCullingUseAsync()
```

AST · строки 89–92

```
91 Возвращает GSupportsEfficientAsyncCompute && CVarLocalFogVolumeTileCullingUseAsync.GetValueOnRenderThread() > 0
```

<a id="sym-1532763"></a>

## GetLocalFogVolumeMaxDensityIntoVolumetricFog

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 94 · function

```
float GetLocalFogVolumeMaxDensityIntoVolumetricFog()
```

AST · строки 94–97

```
96 Возвращает FMath::Max(0.0f, CVarLocalFogVolumeMaxDensityIntoVolumetricFog.GetValueOnRenderThread())
```

<a id="sym-1532764"></a>

## GetLocalFogVolumeTileMaxInstanceCount

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 99 · function

```
uint32 GetLocalFogVolumeTileMaxInstanceCount()
```

AST · строки 99–103

```
102 Возвращает FMath::Max(1u, FMath::Min(256u, (uint32)CVarLocalFogVolumeTileMaxInstanceCount.GetValueOnRenderThread()))
```

<a id="sym-1532765"></a>

## GetLocalFogVolumeTileDebugMode

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 105 · function

```
int32 GetLocalFogVolumeTileDebugMode(const FEngineShowFlags & EngineShowFlags)
```

AST · строки 105–108

```
107 Возвращает EngineShowFlags.VisualizeLocalFogVolumes ? 2 : FMath::Clamp(CVarLocalFogVolumeTileDebug.GetValueOnRenderThread(), 0, 2)
```

<a id="sym-1532766"></a>

## ProjectSupportsLocalFogVolumes

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 110 · function

```
bool ProjectSupportsLocalFogVolumes()
```

AST · строки 110–113

```
112 Возвращает CVarSupportLocalFogVolumes.GetValueOnRenderThread() > 0
```

<a id="sym-1532767"></a>

## ShouldRenderLocalFogVolume

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 115 · function

```
bool ShouldRenderLocalFogVolume(const FScene * Scene,const FSceneViewFamily & SceneViewFamily)
```

AST · строки 115–123

```
117 Объявляет — const FEngineShowFlags& EngineShowFlags = SceneViewFamily.EngineShowFlags;
118 Если (Scene && Scene->HasAnyLocalFogVolume() && EngineShowFlags.Fog && !SceneViewFamily.UseDebugViewPS())
120   Возвращает ProjectSupportsLocalFogVolumes() && (CVarLocalFogVolume.GetValueOnRenderThread() > 0)
122 Возвращает false
```

<a id="sym-1532768"></a>

## ShouldRenderLocalFogVolumeDuringHeightFogPass

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 125 · function

```
bool ShouldRenderLocalFogVolumeDuringHeightFogPass(const FScene * Scene,const FSceneViewFamily & SceneViewFamily)
```

AST · строки 125–132

```
127 Если (ShouldRenderLocalFogVolume(Scene, SceneViewFamily))
129   Возвращает CVarLocalFogVolumeRenderDuringHeightFogPass.GetValueOnRenderThread() > 0
131 Возвращает false
```

<a id="sym-1532769"></a>

## ShouldRenderLocalFogVolumeInVolumetricFog

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 134 · function

```
bool ShouldRenderLocalFogVolumeInVolumetricFog(const FScene * Scene,const FSceneViewFamily & SceneViewFamily,bool bShouldRenderVolumetricFog)
```

AST · строки 134–141

```
136 Если (ShouldRenderLocalFogVolume(Scene, SceneViewFamily) && bShouldRenderVolumetricFog)
138   Возвращает CVarLocalFogVolumeRenderIntoVolumetricFog.GetValueOnRenderThread() > 0
140 Возвращает false
```

<a id="sym-1532770"></a>

## ShouldRenderLocalFogVolumeVisualizationPass

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 143 · function

```
bool ShouldRenderLocalFogVolumeVisualizationPass(const FScene * Scene,const FSceneViewFamily & SceneViewFamily)
```

AST · строки 143–152

```
145 Если (ShouldRenderLocalFogVolume(Scene, SceneViewFamily) && !SceneViewFamily.EngineShowFlags.VisualizeLocalFogVolumes)
148   Объявляет — const FEngineShowFlags& EngineShowFlags = SceneViewFamily.EngineShowFlags;
149   Возвращает GetLocalFogVolumeTileDebugMode(EngineShowFlags) > 0
151 Возвращает false
```

<a id="sym-1532771"></a>

## GetLocalFogVolumeGlobalStartDistance

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 154 · function

```
float GetLocalFogVolumeGlobalStartDistance()
```

AST · строки 154–157

```
156 Возвращает FMath::Max(10.0f, CVarLocalFogVolumeGlobalStartDistance.GetValueOnRenderThread())
```

<a id="sym-1532772"></a>

## GetLocalFogVolumeViewStartDistance

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 159 · function

```
float GetLocalFogVolumeViewStartDistance(const FViewInfo & View)
```

AST · строки 159–163

```
161 Объявляет — const float FinalStartDistance = FMath::Max(GetLocalFogVolumeGlobalStartDistance(), View.LocalFogVolumeViewData.DepthBoundStartDistance);
162 Возвращает FinalStartDistance
```

<a id="sym-1532773"></a>

## IsLocalFogVolumeHalfResolution

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 165 · function

```
bool IsLocalFogVolumeHalfResolution()
```

AST · строки 165–168

```
167 Возвращает CVarLocalFogVolumeHalfResolution.GetValueOnRenderThread() > 0
```

<a id="sym-1532774"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 170 · prototype

```
DECLARE_GPU_STAT(LocalFogVolumeVolumes)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1532775"></a>

## SetDummyLocalFogVolumeUniformParametersStruct

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 175 · function

```
void SetDummyLocalFogVolumeUniformParametersStruct(FRDGBuilder & GraphBuilder,FLocalFogVolumeUniformParameters & UniformParametersStruct)
```

AST · строки 175–193

```
177 Записывает в UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTileDataTextureResolution значение FUintVector2(1, 1)
178 Записывает в UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeInstanceCount значение 0
179 Записывает в UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTilePixelSize значение GetLocalFogVolumeTilePixelSize()
180 Записывает в UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeMaxDensityIntoVolumetricFog значение GetLocalFogVolumeMaxDensityIntoVolumetricFog()
181 Записывает в UniformParametersStruct.LocalFogVolumeCommon.ShouldRenderLocalFogVolumeInVolumetricFog значение 0
182 Записывает в UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightColor значение FVector3f::Zero()
183 Записывает в UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightDirection значение FVector3f::Zero()
184 Записывает в UniformParametersStruct.LocalFogVolumeCommon.GlobalStartDistance значение 0.0f
185 Записывает в UniformParametersStruct.LocalFogVolumeCommon.HalfResTextureSizeAndInvSize значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
187 Записывает в UniformParametersStruct.LocalFogVolumeTileDataTexture значение GraphBuilder.CreateSRV(GSystemTextures.GetZeroUIntArrayDummy(GraphBuilder))
189 Объявляет — static FLocalFogVolumeGPUInstanceData DummyData;
190 Объявляет — FRDGBufferRef GPUInstanceDataBuffer = CreateVertexBuffer(GraphBuilder, TEXT("DUMMYLocalFogVolumeGPUInstanceDataBuffer"), FRDGBufferDesc::CreateBufferDesc(SizeOfUintVec4, UintVec4CountInLocalFogVolumeGPUInstanceData), &DummyData, sizeof(FLocalFogVolumeGPUInstanceData) * 1, ERDGInitialDataFlags::NoCopy);
192 Записывает в UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeInstances значение GraphBuilder.CreateSRV(GPUInstanceDataBuffer, PF_A32B32G32R32F)
```

<a id="sym-1532776"></a>

## SetDummyLocalFogVolumeForView

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 195 · function

```
void SetDummyLocalFogVolumeForView(FRDGBuilder & GraphBuilder,FViewInfo & View)
```

AST · строки 195–244

```
198 Операция — static_assert(sizeof(FLocalFogVolumeGPUInstanceData) == UintVec4CountInLocalFogVolumeGPUInstanceData * SizeOfUintVec4);
200 Записывает в View.LocalFogVolumeViewData.GPUInstanceCount значение 0
201 Записывает в View.LocalFogVolumeViewData.DepthBoundStartDistance значение FLT_MAX
203 Объявляет — static FLocalFogVolumeGPUInstanceData DummyData;
204 Записывает в View.LocalFogVolumeViewData.GPUInstanceDataBuffer значение CreateVertexBuffer(GraphBuilder, TEXT("DUMMYLocalFogVolumeGPUInstanceDataBuffer"), FRDGBufferDesc::CreateBufferDesc(SizeOfUintVec4, UintVec4CountInLocalFogVolumeGPUInstanceData), &DummyData, sizeof(FLocalFogVolumeGPUInstanceData) * 1, ERDGInitialDataFlags::NoCopy)
206 Записывает в View.LocalFogVolumeViewData.GPUInstanceDataBufferSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.GPUInstanceDataBuffer, PF_A32B32G32R32F)
208 Объявляет — static FVector4f DummyCullingData(EForceInit::ForceInitToZero);
209 Записывает в View.LocalFogVolumeViewData.GPUInstanceCullingDataBuffer значение CreateVertexBuffer(GraphBuilder, TEXT("DUMMYLocalFogVolumeGPUInstanceCullingDataBuffer"), FRDGBufferDesc::CreateBufferDesc(sizeof(FVector4f), 1), &DummyCullingData, sizeof(FVector4f) * 1, ERDGInitialDataFlags::NoCopy)
211 Записывает в View.LocalFogVolumeViewData.GPUInstanceCullingDataBufferSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.GPUInstanceCullingDataBuffer, PF_A32B32G32R32F)
213 Записывает в View.LocalFogVolumeViewData.TileDataTextureArray значение GSystemTextures.GetZeroUIntArrayDummy(GraphBuilder)
214 Записывает в View.LocalFogVolumeViewData.TileDataTextureArraySRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.TileDataTextureArray)
215 Записывает в View.LocalFogVolumeViewData.TileDataTextureArrayUAV значение nullptr
217 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTileDataTextureResolution значение FUintVector2(1, 1)
218 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeInstanceCount значение View.LocalFogVolumeViewData.GPUInstanceCount
219 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTilePixelSize значение GetLocalFogVolumeTilePixelSize()
220 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeMaxDensityIntoVolumetricFog значение GetLocalFogVolumeMaxDensityIntoVolumetricFog()
221 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.ShouldRenderLocalFogVolumeInVolumetricFog значение 0
222 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeInstances значение View.LocalFogVolumeViewData.GPUInstanceDataBufferSRV
223 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightColor значение FVector3f::Zero()
224 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightDirection значение FVector3f::Zero()
225 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.GlobalStartDistance значение 0.0f
226 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.HalfResTextureSizeAndInvSize значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
227 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeTileDataTexture значение View.LocalFogVolumeViewData.TileDataTextureArraySRV
228 Записывает в View.LocalFogVolumeViewData.UniformBuffer значение GraphBuilder.CreateUniformBuffer(&View.LocalFogVolumeViewData.UniformParametersStruct)
231 Записывает в View.LocalFogVolumeViewData.GPUTileDataBuffer значение CreateVertexBuffer( GraphBuilder, TEXT("LocalFogVolume.GPUTileDataBuffer"), FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), 1 * 1 * sizeof(uint32)), nullptr, 0)
233 Записывает в View.LocalFogVolumeViewData.GPUTileDataBufferSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.GPUTileDataBuffer, PF_R32_UINT)
234 Записывает в View.LocalFogVolumeViewData.GPUTileDataBufferUAV значение nullptr
236 Записывает в View.LocalFogVolumeViewData.GPUTileDrawIndirectBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc<FRHIDrawIndirectParameters>(), TEXT("LocalFogVolume.DispatchIndirectBuffer"))
237 Записывает в View.LocalFogVolumeViewData.GPUTileDrawIndirectBufferUAV значение nullptr
239 Записывает в View.LocalFogVolumeViewData.bUseHalfResLocalFogVolume значение false
240 Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeView значение GSystemTextures.GetBlackAlphaOneDummy(GraphBuilder)
241 Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeViewSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.HalfResLocalFogVolumeView)
242 Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepth значение GSystemTextures.GetBlackDummy(GraphBuilder)
243 Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepthSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepth)
```

<a id="sym-1532777"></a>

## SetDummyLocalFogVolumeForViews

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 246 · function

```
void SetDummyLocalFogVolumeForViews(FRDGBuilder & GraphBuilder,TArray<FViewInfo> & Views)
```

AST · строки 246–252

```
248 Перебор — for (FViewInfo& View : Views)
250   Вызывает SetDummyLocalFogVolumeForView(GraphBuilder, View)
```

<a id="sym-1532778"></a>

## SetDummyLocalFogVolumeForViews

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 254 · function

```
void SetDummyLocalFogVolumeForViews(FRDGBuilder & GraphBuilder,TArray<FViewInfo * > & Views)
```

AST · строки 254–260

```
256 Перебор — for (FViewInfo* View : Views)
258   Вызывает SetDummyLocalFogVolumeForView(GraphBuilder, *View)
```

<a id="sym-1532779"></a>

## FScene::AddLocalFogVolume

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 267 · function

```
void FScene::AddLocalFogVolume(class FLocalFogVolumeSceneProxy * FogProxy)
```

AST · строки 267–278

```
269 Вызывает check(FogProxy)
270 Объявляет — FScene* Scene = this;
272 Вызывает ENQUEUE_RENDER_COMMAND(FAddLocalFogVolumeCommand)( [Scene, FogProxy](FRHICommandListImmediate& RHICmdList) { check(!Scene->LocalFogVolumes.Contains(FogProxy)); Scene->LocalFogVolumes.Push(FogProxy); } )
```

<a id="sym-1532780"></a>

## FScene::AddLocalFogVolume::__anona1bb0af60102

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 274 · function

```
FScene::AddLocalFogVolume::__anona1bb0af60102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 274–277

```
273 Захват лямбды — [Scene, FogProxy]
275 Вызывает check(!Scene->LocalFogVolumes.Contains(FogProxy))
276 Вызывает Scene->LocalFogVolumes.Push(FogProxy)
```

<a id="sym-1532781"></a>

## FScene::RemoveLocalFogVolume

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 280 · function

```
void FScene::RemoveLocalFogVolume(class FLocalFogVolumeSceneProxy * FogProxy)
```

AST · строки 280–290

```
282 Вызывает check(FogProxy)
283 Объявляет — FScene* Scene = this;
285 Вызывает ENQUEUE_RENDER_COMMAND(FRemoveLocalFogVolumeCommand)( [Scene, FogProxy](FRHICommandListImmediate& RHICmdList) { Scene->LocalFogVolumes.RemoveSingle(FogProxy); } )
```

<a id="sym-1532782"></a>

## FScene::RemoveLocalFogVolume::__anona1bb0af60202

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 287 · function

```
FScene::RemoveLocalFogVolume::__anona1bb0af60202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [Scene, FogProxy]
288 Вызывает Scene->LocalFogVolumes.RemoveSingle(FogProxy)
```

<a id="sym-1532783"></a>

## FScene::HasAnyLocalFogVolume

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 292 · function

```
bool FScene::HasAnyLocalFogVolume() const
```

AST · строки 292–295

```
294 Возвращает LocalFogVolumes.Num() > 0
```

<a id="sym-1532784"></a>

## FLocalFogVolumeTiledCullingCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 304 · prototype

```
FLocalFogVolumeTiledCullingCS::DECLARE_GLOBAL_SHADER(FLocalFogVolumeTiledCullingCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532785"></a>

## FLocalFogVolumeTiledCullingCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 305 · prototype

```
FLocalFogVolumeTiledCullingCS::SHADER_USE_PARAMETER_STRUCT(FLocalFogVolumeTiledCullingCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532786"></a>

## FLocalFogVolumeTiledCullingCS::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 314 · function

```
FParameters, FLocalFogVolumeTiledCullingCS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 314–333

```
331 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
332 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), GroupSize)
```

<a id="sym-1532787"></a>

## LocalFogVolumeViewTiledCullingPass

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 337 · function

```
void LocalFogVolumeViewTiledCullingPass(FViewInfo & View,FRDGBuilder & GraphBuilder)
```

AST · строки 337–400

```
339 Вызывает check(View.LocalFogVolumeViewData.GPUInstanceCount > 0)
340 Объявляет — FIntVector TileDataTextureSize = View.LocalFogVolumeViewData.TileDataTextureArray->Desc.GetSize();
342 Объявляет — FLocalFogVolumeTiledCullingCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FLocalFogVolumeTiledCullingCS::FParameters>();
343 Записывает в PassParameters->View значение View.ViewUniformBuffer
344 Записывает в PassParameters->LFV значение View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon
345 Записывает в PassParameters->LocalFogVolumeCullingDataBuffer значение View.LocalFogVolumeViewData.GPUInstanceCullingDataBufferSRV
346 Записывает в PassParameters->LocalFogVolumeTileDataTextureUAV значение View.LocalFogVolumeViewData.TileDataTextureArrayUAV
347 Записывает в PassParameters->TileDataBufferUAV значение View.LocalFogVolumeViewData.GPUTileDataBufferUAV
348 Записывает в PassParameters->TileDrawIndirectBufferUAV значение View.LocalFogVolumeViewData.GPUTileDrawIndirectBufferUAV
349 Записывает в PassParameters->HZBParameters значение GetHZBParameters(GraphBuilder, View, EHZBType::FurthestHZB)
351 Объявляет — auto ConvertPlanToVector4f = [&](FVector4f& OutVec4f, auto& Plane, bool bFlipPlane) { OutVec4f.X = Plane.X; OutVec4f.Y = Plane.Y; OutVec4f.Z = Plane.Z; OutVec4f.W = Plane.W; if (bFlipPlane) { // We swap some of the planes normal so that they are lerpable while avoiding potential null normal and precision issue at the middle of the frustum. OutVec4f.X *= -1.0f; OutVec4f.Y *= -1.0f; OutVec4f.Z *= -1.0f; OutVec4f.W *= -1.0f; } };
368 Если (View.ViewFrustum.Planes.Num() >= 4)
371   Вызывает ConvertPlanToVector4f(PassParameters->LeftPlane, View.ViewFrustum.Planes[0], false)
372   Вызывает ConvertPlanToVector4f(PassParameters->RightPlane, View.ViewFrustum.Planes[1], true)
373   Вызывает ConvertPlanToVector4f(PassParameters->TopPlane, View.ViewFrustum.Planes[2], true)
374   Вызывает ConvertPlanToVector4f(PassParameters->BottomPlane, View.ViewFrustum.Planes[3], false)
376 Иначе
379   Записывает в PassParameters->LeftPlane значение FVector4f::Zero()
380   Записывает в PassParameters->RightPlane значение FVector4f::Zero()
381   Записывает в PassParameters->TopPlane значение FVector4f::Zero()
382   Записывает в PassParameters->BottomPlane значение FVector4f::Zero()
384 Вызывает ConvertPlanToVector4f(PassParameters->NearPlane, View.NearClippingPlane, false)
386 Объявляет — float TileCoveredResolutionX = View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTilePixelSize * View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTileDataTextureResolution.X;
387 Объявляет — float TileCoveredResolutionY = View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTilePixelSize * View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTileDataTextureResolution.Y;
388 Записывает в PassParameters->ViewToTileSpaceRatio значение FVector2f(TileCoveredResolutionX * View.CachedViewUniformShaderParameters->ViewSizeAndInvSize.Z, TileCoveredResolutionY * View.CachedViewUniformShaderParameters->ViewSizeAndInvSize.W)
390 Объявляет — ERDGPassFlags PassFlag = GetLocalFogVolumeTileCullingUseAsync() ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute;
392 Записывает в TileDataTextureSize.Z значение 1
393 Объявляет — const FIntVector NumGroups = FIntVector::DivideAndRoundUp(TileDataTextureSize, FLocalFogVolumeTiledCullingCS::GroupSize);
396 Объявляет — FLocalFogVolumeTiledCullingCS::FPermutationDomain PermutationVector;
397 Вызывает PermutationVector.Set<FLocalFogVolumeTiledCullingCS::FUseHZB>(IsHZBValid(View, EHZBType::FurthestHZB) && CVarLocalFogVolumeUseHZB.GetValueOnRenderThread())
398 Объявляет — TShaderMapRef<FLocalFogVolumeTiledCullingCS> ComputeShader(View.ShaderMap, PermutationVector);
399 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("LocalFogVolume.TiledCulling"), PassFlag, ComputeShader, PassParameters, NumGroups)
```

<a id="sym-1532788"></a>

## LocalFogVolumeViewTiledCullingPass::__anona1bb0af60302

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 352 · function

```
LocalFogVolumeViewTiledCullingPass::__anona1bb0af60302(FVector4f& OutVec4f, auto& Plane, bool bFlipPlane)
```

Лямбда AST · строки 352–365

```
351 Захват лямбды — [&]
353 Записывает в OutVec4f.X значение Plane.X
354 Записывает в OutVec4f.Y значение Plane.Y
355 Записывает в OutVec4f.Z значение Plane.Z
356 Записывает в OutVec4f.W значение Plane.W
357 Если (bFlipPlane)
360   Обновляет OutVec4f.X операцией *= с -1.0f
361   Обновляет OutVec4f.Y операцией *= с -1.0f
362   Обновляет OutVec4f.Z операцией *= с -1.0f
363   Обновляет OutVec4f.W операцией *= с -1.0f
```

<a id="sym-1532789"></a>

## GetLocalFogVolumeViewSortingData

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 408 · function

```
void GetLocalFogVolumeViewSortingData(const FScene * Scene,const FViewInfo & View,FRDGBuilder & GraphBuilder,FLocalFogVolumeSortingData & Out)
```

AST · строки 408–503

```
410 Вызывает check(Scene->LocalFogVolumes.Num() > 0)
413 Записывает в Out.LocalFogVolumeInstanceCount значение Scene->LocalFogVolumes.Num()
414 Записывает в Out.LocalFogVolumeInstanceCountFinal значение 0
415 Записывает в Out.LocalFogVolumeGPUInstanceData значение (FLocalFogVolumeGPUInstanceData*)GraphBuilder.Alloc(sizeof(FLocalFogVolumeGPUInstanceData) * Out.LocalFogVolumeInstanceCount, 16)
416 Записывает в Out.LocalFogVolumeCenterPos значение (FVector*)GraphBuilder.Alloc(sizeof(FVector) * Out.LocalFogVolumeInstanceCount, 16)
417 Записывает в Out.LocalFogVolumeStartDistanceAndUniformScale значение (FVector2f*)GraphBuilder.Alloc(sizeof(FVector2f) * Out.LocalFogVolumeInstanceCount, 16)
418 Вызывает Out.LocalFogVolumeSortKeys.SetNumUninitialized(Out.LocalFogVolumeInstanceCount)
419 Перебор — for (FLocalFogVolumeSceneProxy* LHF : Scene->LocalFogVolumes)
421   Если (LHF->RadialFogExtinction <= 0.0f && LHF->HeightFogExtinction <= 0.0f)
423     Переходит к следующей итерации — continue;
426   Объявляет — FLocalFogVolumeGPUInstanceData* LocalFogVolumeGPUInstanceDataIt = &Out.LocalFogVolumeGPUInstanceData[Out.LocalFogVolumeInstanceCountFinal];
429   Объявляет — const float SafeFalloffThreshold = 1.0f;
430   Объявляет — const float FalloffScaleUI = 0.01f;
431   Объявляет — const float SafeFallOff = FMath::Max(LHF->HeightFogFalloff, SafeFalloffThreshold) * FalloffScaleUI;
433   Объявляет — FTransform RotationScaleMatrix = LHF->FogTransform;
434   Вызывает RotationScaleMatrix.SetTranslation(FVector::ZeroVector)
435   Объявляет — FMatrix44f InvTransform = FMatrix44f(RotationScaleMatrix.ToMatrixWithScale().Inverse());
437   Объявляет — FVector3f XVec(InvTransform.M[0][0], InvTransform.M[0][1], InvTransform.M[0][2]);
438   Объявляет — FVector3f YVec(InvTransform.M[1][0], InvTransform.M[1][1], InvTransform.M[1][2]);
439   Объявляет — FVector3f TranslatedWorldPosition(View.ViewMatrices.GetPreViewTranslation() + LHF->FogTransform.GetTranslation());
442   Объявляет — const float NormalizeTolerance = 1.e-32f;
443   Вызывает XVec.Normalize(NormalizeTolerance)
444   Вызывает YVec.Normalize(NormalizeTolerance)
446   Объявляет — auto AsUint32 = [](float X) { union { float F; uint32 U; } FU = { X }; return FU.U; };
452   Объявляет — auto AsFloat111110 = [](float x, float y, float z) { FVector2DHalf HalfXY(x, y); FVector2DHalf HalfZ0(z, 0.0f); uint32 r = (uint32(HalfXY.X.Encoded) << 17) & 0xFFE00000; uint32 g = (uint32(HalfXY.Y.Encoded) << 6) & 0x001FFC00; uint32 b = (uint32(HalfZ0.X.Encoded) >> 5) & 0x000003FF; return r | g | b; };
463   Объявляет — auto AsUNorm8888 = [](float x, float y, float z, float w) { uint32 r = (uint32(FMath::Clamp(x * 255.0f, 0.0f, 255.0f)) & 0xFFu); uint32 g = (uint32(FMath::Clamp(y * 255.0f, 0.0f, 255.0f)) & 0xFFu) << 8u; uint32 b = (uint32(FMath::Clamp(z * 255.0f, 0.0f, 255.0f)) & 0xFFu) << 16u; uint32 a = (uint32(FMath::Clamp(w * 255.0f, 0.0f, 255.0f)) & 0xFFu) << 24u; return r | g | b | a; };
473   Записывает в LocalFogVolumeGPUInstanceDataIt->Data0[0] значение AsUint32(TranslatedWorldPosition.X)
474   Записывает в LocalFogVolumeGPUInstanceDataIt->Data0[1] значение AsUint32(TranslatedWorldPosition.Y)
475   Записывает в LocalFogVolumeGPUInstanceDataIt->Data0[2] значение AsUint32(TranslatedWorldPosition.Z)
476   Записывает в LocalFogVolumeGPUInstanceDataIt->Data0[3] значение AsUint32(LHF->FogUniformScale)
479   Записывает в LocalFogVolumeGPUInstanceDataIt->Data1[0] значение FVector2DHalf(XVec.X, XVec.Y).AsUInt32()
480   Записывает в LocalFogVolumeGPUInstanceDataIt->Data1[1] значение FVector2DHalf(XVec.Z, YVec.X).AsUInt32()
481   Записывает в LocalFogVolumeGPUInstanceDataIt->Data1[2] значение FVector2DHalf(YVec.Y, YVec.Z).AsUInt32()
482   Записывает в LocalFogVolumeGPUInstanceDataIt->Data1[3] значение AsUint32(LHF->FogStartDistance)
485   Записывает в LocalFogVolumeGPUInstanceDataIt->Data2[0] значение AsFloat111110( LHF->RadialFogExtinction, LHF->HeightFogExtinction, SafeFallOff)
486   Записывает в LocalFogVolumeGPUInstanceDataIt->Data2[1] значение AsFloat111110( LHF->FogEmissive.R, LHF->FogEmissive.G, LHF->FogEmissive.B)
487   Записывает в LocalFogVolumeGPUInstanceDataIt->Data2[2] значение AsUNorm8888( LHF->FogAlbedo.R, LHF->FogAlbedo.G, LHF->FogAlbedo.B, LHF->FogPhaseG)
488   Записывает в LocalFogVolumeGPUInstanceDataIt->Data2[3] значение AsUint32( LHF->HeightFogOffset)
491   Записывает в Out.LocalFogVolumeCenterPos[Out.LocalFogVolumeInstanceCountFinal] значение LHF->FogTransform.GetTranslation()
492   Записывает в Out.LocalFogVolumeStartDistanceAndUniformScale[Out.LocalFogVolumeInstanceCountFinal] значение FVector2f(LHF->FogStartDistance, LHF->FogUniformScale)
494   Объявляет — FLocalFogVolumeSortKey* LocalFogVolumeSortKeysIt= &Out.LocalFogVolumeSortKeys[Out.LocalFogVolumeInstanceCountFinal];
495   Записывает в LocalFogVolumeSortKeysIt->FogVolume.Index значение Out.LocalFogVolumeInstanceCountFinal
496   Записывает в LocalFogVolumeSortKeysIt->FogVolume.Distance значение 0
497   Записывает в LocalFogVolumeSortKeysIt->FogVolume.Priority значение LHF->FogSortPriority
499   Операция — Out.LocalFogVolumeInstanceCountFinal++
502 Вызывает Out.LocalFogVolumeSortKeys.SetNum(Out.LocalFogVolumeInstanceCountFinal, EAllowShrinking::No)
```

<a id="sym-1532790"></a>

## GetLocalFogVolumeViewSortingData::__anona1bb0af60402

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 447 · function

```
GetLocalFogVolumeViewSortingData::__anona1bb0af60402(float X)
```

Лямбда AST · строки 447–450

```
446 Захват лямбды — []
448 Объявляет — union { float F; uint32 U; } FU = { X };
449 Возвращает FU.U
```

<a id="sym-1532791"></a>

## GetLocalFogVolumeViewSortingData::__anona1bb0af60602

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 453 · function

```
GetLocalFogVolumeViewSortingData::__anona1bb0af60602(float x, float y, float z)
```

Лямбда AST · строки 453–461

```
452 Захват лямбды — []
454 Объявляет — FVector2DHalf HalfXY(x, y);
455 Объявляет — FVector2DHalf HalfZ0(z, 0.0f);
457 Объявляет — uint32 r = (uint32(HalfXY.X.Encoded) << 17) & 0xFFE00000;
458 Объявляет — uint32 g = (uint32(HalfXY.Y.Encoded) << 6) & 0x001FFC00;
459 Объявляет — uint32 b = (uint32(HalfZ0.X.Encoded) >> 5) & 0x000003FF;
460 Возвращает r | g | b
```

<a id="sym-1532792"></a>

## GetLocalFogVolumeViewSortingData::__anona1bb0af60702

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 464 · function

```
GetLocalFogVolumeViewSortingData::__anona1bb0af60702(float x, float y, float z, float w)
```

Лямбда AST · строки 464–470

```
463 Захват лямбды — []
465 Объявляет — uint32 r = (uint32(FMath::Clamp(x * 255.0f, 0.0f, 255.0f)) & 0xFFu);
466 Объявляет — uint32 g = (uint32(FMath::Clamp(y * 255.0f, 0.0f, 255.0f)) & 0xFFu) << 8u;
467 Объявляет — uint32 b = (uint32(FMath::Clamp(z * 255.0f, 0.0f, 255.0f)) & 0xFFu) << 16u;
468 Объявляет — uint32 a = (uint32(FMath::Clamp(w * 255.0f, 0.0f, 255.0f)) & 0xFFu) << 24u;
469 Возвращает r | g | b | a
```

<a id="sym-1532793"></a>

## CreateViewLocalFogVolumeBufferSRV

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 505 · function

```
void CreateViewLocalFogVolumeBufferSRV(const FScene * Scene,FViewInfo & View,FRDGBuilder & GraphBuilder,FLocalFogVolumeSortingData & SortingData,bool bShouldRenderLocalFogVolumeInVolumetricFog,bool bUseHalfResLocalFogVolume)
```

AST · строки 505–683

```
507 Если (SortingData.LocalFogVolumeInstanceCountFinal == 0)
509   Вызывает SetDummyLocalFogVolumeForView(GraphBuilder, View)
510   Завершает вызов без значения
514 Объявляет — const FVector ViewOrigin = View.ViewMatrices.GetViewOrigin();
515 Объявляет — float DepthBoundStartDistance = FLT_MAX;
516 Цикл — for (uint32 i = 0; i < SortingData.LocalFogVolumeInstanceCountFinal; ++i)
518   Объявляет — const uint64 Index = SortingData.LocalFogVolumeSortKeys[i].FogVolume.Index;
519   Объявляет — const FVector FogCenterPos = SortingData.LocalFogVolumeCenterPos[Index];
520   Объявляет — const FVector2f FogStartDistanceAndUniformScale = SortingData.LocalFogVolumeStartDistanceAndUniformScale[Index];
521   Объявляет — const float FogStartDistance = float(FogStartDistanceAndUniformScale.X);
522   Объявляет — const float FogUniformScale = float(FogStartDistanceAndUniformScale.Y);
524   Объявляет — const float DistanceToView = float((FogCenterPos - ViewOrigin).Size());
525   Записывает в SortingData.LocalFogVolumeSortKeys[i].FogVolume.Distance значение BitCast<uint32>(DistanceToView)
529   Записывает в DepthBoundStartDistance значение FMath::Min(DepthBoundStartDistance, FMath::Max(FogStartDistance, DistanceToView - FogUniformScale))
531 Вызывает SortingData.LocalFogVolumeSortKeys.Sort()
534 Объявляет — const uint32 LocalFogVolumeTileMaxInstanceCount = GetLocalFogVolumeTileMaxInstanceCount();
535 Объявляет — const uint32 DiscardedOffset = (uint32)FMath::Max(0, int32(SortingData.LocalFogVolumeInstanceCountFinal) - int32(LocalFogVolumeTileMaxInstanceCount));
536 Записывает в SortingData.LocalFogVolumeInstanceCountFinal значение FMath::Min(SortingData.LocalFogVolumeInstanceCountFinal, LocalFogVolumeTileMaxInstanceCount)
539 Объявляет — FLocalFogVolumeGPUInstanceData* LocalFogVolumeGPUSortedInstanceData = (FLocalFogVolumeGPUInstanceData*)GraphBuilder.Alloc(sizeof(FLocalFogVolumeGPUInstanceData) * SortingData.LocalFogVolumeInstanceCountFinal, 16);
540 Объявляет — FVector4f* LocalFogVolumeGPUSortedInstanceCullingData = (FVector4f*)GraphBuilder.Alloc(sizeof(FVector4f) * SortingData.LocalFogVolumeInstanceCountFinal, 16);
541 Цикл — for (uint32 i = 0; i < SortingData.LocalFogVolumeInstanceCountFinal; i++)
543   Объявляет — FLocalFogVolumeSortKey LFVKey = SortingData.LocalFogVolumeSortKeys[i + DiscardedOffset];
546   Записывает в LocalFogVolumeGPUSortedInstanceData[i] значение SortingData.LocalFogVolumeGPUInstanceData[LFVKey.FogVolume.Index]
548   Объявляет — const FVector& LFVPosition = SortingData.LocalFogVolumeCenterPos[LFVKey.FogVolume.Index];
549   Записывает в LocalFogVolumeGPUSortedInstanceCullingData[i] значение FVector4f(LFVPosition.X, LFVPosition.Y, LFVPosition.Z, LocalFogVolumeGPUSortedInstanceData[i].GetUniformScale())
553 Объявляет — const uint32 AllLocalFogVolumeInstanceBytesFinal = sizeof(FLocalFogVolumeGPUInstanceData) * SortingData.LocalFogVolumeInstanceCountFinal;
555 Записывает в View.LocalFogVolumeViewData.GPUInstanceCount значение SortingData.LocalFogVolumeInstanceCountFinal
556 Записывает в View.LocalFogVolumeViewData.DepthBoundStartDistance значение DepthBoundStartDistance
558 Записывает в View.LocalFogVolumeViewData.GPUInstanceDataBuffer значение CreateVertexBuffer( GraphBuilder, TEXT("LocalFogVolume.GPUInstanceDataBuffer"), FRDGBufferDesc::CreateBufferDesc(SizeOfUintVec4, SortingData.LocalFogVolumeInstanceCountFinal * UintVec4CountInLocalFogVolumeGPUInstanceData), LocalFogVolumeGPUSortedInstanceData, AllLocalFogVolumeInstanceBytesFinal, ERDGInitialDataFlags::NoCopy)
562 Записывает в View.LocalFogVolumeViewData.GPUInstanceDataBufferSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.GPUInstanceDataBuffer, PF_A32B32G32R32F)
564 Записывает в View.LocalFogVolumeViewData.GPUInstanceCullingDataBuffer значение CreateVertexBuffer( GraphBuilder, TEXT("LocalFogVolume.GPUInstanceCullingDataBuffer"), FRDGBufferDesc::CreateBufferDesc(sizeof(FVector4f), SortingData.LocalFogVolumeInstanceCountFinal), LocalFogVolumeGPUSortedInstanceCullingData, SortingData.LocalFogVolumeInstanceCountFinal * sizeof(FVector4f), ERDGInitialDataFlags::NoCopy)
568 Записывает в View.LocalFogVolumeViewData.GPUInstanceCullingDataBufferSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.GPUInstanceCullingDataBuffer, PF_A32B32G32R32F)
571 Объявляет — const uint32 LocalFogVolumeTilePixelSize = GetLocalFogVolumeTilePixelSize();
573 Объявляет — const FIntPoint TileDataTextureResolutionUnsafe = FIntPoint::DivideAndRoundUp(View.ViewRect.Size(), FIntPoint(LocalFogVolumeTilePixelSize, LocalFogVolumeTilePixelSize));
574 Объявляет — const FIntPoint TileDataTextureResolution = FIntPoint(FMath::Max(1, TileDataTextureResolutionUnsafe.X), FMath::Max(1, TileDataTextureResolutionUnsafe.Y));
575 Объявляет — const uint32 TileDataTextureSliceCount = LocalFogVolumeTileMaxInstanceCount + 1;
577 Объявляет — EPixelFormat TileDataFormat = PF_R8_UINT;
578 Если (!UE::PixelFormat::HasCapabilities(TileDataFormat, EPixelFormatCapabilities::UAV))
581   Записывает в TileDataFormat значение PF_R8G8B8A8_UINT
582   Вызывает check(UE::PixelFormat::HasCapabilities(TileDataFormat, EPixelFormatCapabilities::UAV))
585 Объявляет — FRDGTextureDesc Texture2DArrayDesc(FRDGTextureDesc::Create2DArray(TileDataTextureResolution, TileDataFormat, FClearValueBinding(EClearBinding::ENoneBound), TexCreate_ShaderResource | TexCreate_UAV | TexCreate_ReduceMemoryWithTilingMode | TexCreate_3DTiling, TileDataTextureSliceCount));
588 Записывает в View.LocalFogVolumeViewData.TileDataTextureArray значение GraphBuilder.CreateTexture(Texture2DArrayDesc, TEXT("LocalFogVolume.CullingDataTexture"))
589 Записывает в View.LocalFogVolumeViewData.TileDataTextureArraySRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(View.LocalFogVolumeViewData.TileDataTextureArray))
590 Записывает в View.LocalFogVolumeViewData.TileDataTextureArrayUAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(View.LocalFogVolumeViewData.TileDataTextureArray))
592 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTileDataTextureResolution значение FUintVector2(TileDataTextureResolution.X, TileDataTextureResolution.Y)
593 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeInstanceCount значение View.LocalFogVolumeViewData.GPUInstanceCount
594 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTilePixelSize значение LocalFogVolumeTilePixelSize
595 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeMaxDensityIntoVolumetricFog значение GetLocalFogVolumeMaxDensityIntoVolumetricFog()
596 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.ShouldRenderLocalFogVolumeInVolumetricFog значение bShouldRenderLocalFogVolumeInVolumetricFog ? 1 : 0
597 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeInstances значение View.LocalFogVolumeViewData.GPUInstanceDataBufferSRV
598 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.GlobalStartDistance значение GetLocalFogVolumeGlobalStartDistance()
599 Объявляет — const FLightSceneProxy* ApproximatePerPixelTransmittanceProxy = nullptr;
600 Если (IsMobilePlatform(View.GetShaderPlatform()))
605   Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightColor значение FVector3f::Zero()
606   Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightDirection значение FVector3f::Zero()
607   Цикл — for (uint32 ChannelIdx = 0; ChannelIdx < UE_ARRAY_COUNT(Scene->MobileDirectionalLights); ChannelIdx++)
609     Объявляет — FLightSceneInfo* Light = Scene->GetMobileDirectionalLightForView(ChannelIdx, View);
610     Если (Light != nullptr)
612       Записывает в ApproximatePerPixelTransmittanceProxy значение Light->Proxy
613       Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightColor значение FVector3f( Light->Proxy->GetSunIlluminanceAccountingForSkyAtmospherePerPixelTransmittance())
614       Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightDirection значение FVector3f(-Light->Proxy->GetDirection())
615       Выходит из ближайшего цикла или switch — break;
619 Иначе
619   Если (View.ForwardLightingResources.SelectedForwardDirectionalLightProxy)
621     Объявляет — const FLightSceneProxy* SelectedForwardDirectionalLightProxy = View.ForwardLightingResources.SelectedForwardDirectionalLightProxy;
622     Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightColor значение FVector3f( SelectedForwardDirectionalLightProxy->GetSunIlluminanceAccountingForSkyAtmospherePerPixelTransmittance())
623     Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightDirection значение FVector3f(-SelectedForwardDirectionalLightProxy->GetDirection())
624     Записывает в ApproximatePerPixelTransmittanceProxy значение SelectedForwardDirectionalLightProxy
626   Иначе
628     Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightColor значение FVector3f(View.CachedViewUniformShaderParameters->DirectionalLightColor)
629     Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightDirection значение View.CachedViewUniformShaderParameters->DirectionalLightDirection
632 Если (ApproximatePerPixelTransmittanceProxy && ApproximatePerPixelTransmittanceProxy->GetUsePerPixelAtmosphereTransmittance())
637   Обновляет View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.DirectionalLightColor операцией *= с FVector3f(ApproximatePerPixelTransmittanceProxy->GetAtmosphereTransmittanceTowardSun())
641 Записывает в View.LocalFogVolumeViewData.GPUTileDataBuffer значение CreateVertexBuffer( GraphBuilder, TEXT("LocalFogVolume.GPUTileDataBuffer"), FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), TileDataTextureResolution.X * TileDataTextureResolution.Y * sizeof(uint32)), nullptr, 0)
644 Записывает в View.LocalFogVolumeViewData.GPUTileDataBufferSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.GPUTileDataBuffer, PF_R32_UINT)
645 Записывает в View.LocalFogVolumeViewData.GPUTileDataBufferUAV значение GraphBuilder.CreateUAV(View.LocalFogVolumeViewData.GPUTileDataBuffer, PF_R32_UINT)
647 Записывает в View.LocalFogVolumeViewData.GPUTileDrawIndirectBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc<FRHIDrawIndirectParameters>(), TEXT("LocalFogVolume.DispatchIndirectBuffer"))
648 Записывает в View.LocalFogVolumeViewData.GPUTileDrawIndirectBufferUAV значение GraphBuilder.CreateUAV(View.LocalFogVolumeViewData.GPUTileDrawIndirectBuffer, PF_R32_UINT)
649 Вызывает AddClearUAVPass(GraphBuilder, View.LocalFogVolumeViewData.GPUTileDrawIndirectBufferUAV, 0, GetLocalFogVolumeTileCullingUseAsync() ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute)
651 Записывает в View.LocalFogVolumeViewData.bUseHalfResLocalFogVolume значение bUseHalfResLocalFogVolume
652 Если (View.LocalFogVolumeViewData.bUseHalfResLocalFogVolume)
654   Объявляет — FIntRect ViewRectAtOrigin = View.ViewRect;
655   Обновляет ViewRectAtOrigin.Max операцией -= с ViewRectAtOrigin.Min
656   Обновляет ViewRectAtOrigin.Min операцией -= с ViewRectAtOrigin.Min
657   Объявляет — FIntRect HalfResRect = GetDownscaledViewport(FScreenPassTextureViewport(ViewRectAtOrigin), FIntPoint(2, 2)).Rect;
658   Записывает в View.LocalFogVolumeViewData.HalfResResolution значение HalfResRect.Max - HalfResRect.Min
660   Объявляет — const FIntPoint& HalfResSize = View.LocalFogVolumeViewData.HalfResResolution;
661   Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.HalfResTextureSizeAndInvSize значение FVector4f(HalfResSize.X, HalfResSize.Y, 1.0f/float(HalfResSize.X), 1.0f/float(HalfResSize.Y))
663   Объявляет — FRDGTextureDesc Texture2DHalfResLFVDesc(FRDGTextureDesc::Create2D(View.LocalFogVolumeViewData.HalfResResolution, PF_FloatRGBA, FClearValueBinding(EClearBinding::ENoneBound), TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_ReduceMemoryWithTilingMode | TexCreate_NoFastClear));
665   Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeView значение GraphBuilder.CreateTexture(Texture2DHalfResLFVDesc, TEXT("LocalFogVolume.HalfResLocalFogVolumeView"))
666   Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeViewSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(View.LocalFogVolumeViewData.HalfResLocalFogVolumeView))
668   Записывает в Texture2DHalfResLFVDesc.Format значение PF_R16F
669   Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepth значение GraphBuilder.CreateTexture(Texture2DHalfResLFVDesc, TEXT("LocalFogVolume.HalfResLocalFogVolumeDepth"))
670   Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepthSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepth))
672 Иначе
674   Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.HalfResTextureSizeAndInvSize значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
675   Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeView значение GSystemTextures.GetBlackAlphaOneDummy(GraphBuilder)
676   Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeViewSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.HalfResLocalFogVolumeView)
677   Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepth значение GSystemTextures.GetBlackDummy(GraphBuilder)
678   Записывает в View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepthSRV значение GraphBuilder.CreateSRV(View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepth)
681 Записывает в View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeTileDataTexture значение View.LocalFogVolumeViewData.TileDataTextureArraySRV
682 Записывает в View.LocalFogVolumeViewData.UniformBuffer значение GraphBuilder.CreateUniformBuffer(&View.LocalFogVolumeViewData.UniformParametersStruct)
```

<a id="sym-1532794"></a>

## InitLocalFogVolumesForViews

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 685 · function

```
void InitLocalFogVolumesForViews(const FScene * Scene,TArray<FViewInfo> & Views,const FSceneViewFamily & SceneViewFamily,FRDGBuilder & GraphBuilder,bool bShouldRenderVolumetricFog,bool bUseHalfResLocalFogVolume)
```

AST · строки 685–716

```
693 Объявляет — const uint32 LocalFogVolumeInstanceCount = Scene->LocalFogVolumes.Num();
694 Объявляет — const bool bShouldRenderLocalFogVolume = ShouldRenderLocalFogVolume(Scene, SceneViewFamily);
695 Если (LocalFogVolumeInstanceCount > 0 && bShouldRenderLocalFogVolume)
697   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, LocalFogVolumeVolumes, "LocalFogVolumeVolumes")
699   Перебор — for (FViewInfo& View : Views)
701     Объявляет — FLocalFogVolumeSortingData SortingData;
702     Вызывает GetLocalFogVolumeViewSortingData(Scene, View, GraphBuilder, SortingData)
704     Вызывает CreateViewLocalFogVolumeBufferSRV(Scene, View, GraphBuilder, SortingData, ShouldRenderLocalFogVolumeInVolumetricFog(Scene, SceneViewFamily, bShouldRenderVolumetricFog), bUseHalfResLocalFogVolume)
706     Если (View.LocalFogVolumeViewData.GPUInstanceCount > 0)
708       Вызывает LocalFogVolumeViewTiledCullingPass(View, GraphBuilder)
712 Иначе
714   Вызывает SetDummyLocalFogVolumeForViews(GraphBuilder, Views)
```

<a id="sym-1532795"></a>

## FLocalFogVolumeTiledRenderVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 724 · prototype

```
FLocalFogVolumeTiledRenderVS::DECLARE_GLOBAL_SHADER(FLocalFogVolumeTiledRenderVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532796"></a>

## FLocalFogVolumeTiledRenderVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 725 · prototype

```
FLocalFogVolumeTiledRenderVS::SHADER_USE_PARAMETER_STRUCT(FLocalFogVolumeTiledRenderVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532797"></a>

## FLocalFogVolumeTiledRenderVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 736 · function

```
bool FLocalFogVolumeTiledRenderVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 736–743

```
738 Если (IsMobilePlatform(Parameters.Platform))
740   Возвращает false
742 Возвращает true
```

<a id="sym-1532798"></a>

## FLocalFogVolumeTiledRenderVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 745 · function

```
void FLocalFogVolumeTiledRenderVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 745–749

```
747 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
748 Вызывает OutEnvironment.SetDefine(TEXT("LFV_TILED_VS"), 1)
```

<a id="sym-1532799"></a>

## FLocalFogVolumeTiledRenderPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 756 · prototype

```
FLocalFogVolumeTiledRenderPS::DECLARE_GLOBAL_SHADER(FLocalFogVolumeTiledRenderPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532800"></a>

## FLocalFogVolumeTiledRenderPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 757 · prototype

```
FLocalFogVolumeTiledRenderPS::SHADER_USE_PARAMETER_STRUCT(FLocalFogVolumeTiledRenderPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532801"></a>

## FLocalFogVolumeTiledRenderPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 768 · function

```
bool FLocalFogVolumeTiledRenderPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 768–775

```
770 Если (IsMobilePlatform(Parameters.Platform))
772   Возвращает false
774 Возвращает true
```

<a id="sym-1532802"></a>

## FLocalFogVolumeTiledRenderPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 777 · function

```
void FLocalFogVolumeTiledRenderPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 777–781

```
779 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
780 Вызывает OutEnvironment.SetDefine(TEXT("LFV_TILED_PS"), 1)
```

<a id="sym-1532803"></a>

## GetDepthBoundSetup

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 802 · function

```
FDepthBoundSetup GetDepthBoundSetup(float FogStartDistance,FMatrix ViewProjectionMatrix,FMatrix ViewInvProjectionMatrix)
```

AST · строки 802–827

```
804 Объявляет — FDepthBoundSetup DepthBoundSetup;
815 Объявляет — FVector ViewSpaceCorner = ViewInvProjectionMatrix.TransformFVector4(FVector4(1, 1, 1, 1));
816 Объявляет — float Ratio = ViewSpaceCorner.Z / ViewSpaceCorner.Size();
817 Объявляет — FVector ViewSpaceStartFogPoint(0.0f, 0.0f, FogStartDistance * Ratio);
818 Объявляет — FVector4f ClipSpaceMaxDistance = (FVector4f)ViewProjectionMatrix.TransformPosition(ViewSpaceStartFogPoint);
819 Объявляет — float FogClipSpaceZ = ClipSpaceMaxDistance.Z / ClipSpaceMaxDistance.W;
820 Записывает в DepthBoundSetup.FogClipDeviceZ значение FMath::Clamp(FogClipSpaceZ, 0.f, 1.f)
822 Записывает в DepthBoundSetup.bEnabled значение GSupportsDepthBoundsTest
823 Записывает в DepthBoundSetup.MinDeviceZ значение 0.0f
824 Записывает в DepthBoundSetup.MaxDeviceZ значение DepthBoundSetup.FogClipDeviceZ
826 Возвращает DepthBoundSetup
```

<a id="sym-1532804"></a>

## RenderLocalFogVolumeForView

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 829 · function

```
void RenderLocalFogVolumeForView(const FViewInfo & View,FRDGBuilder & GraphBuilder,int32 LocalFogVolumeTileDebugMode,FRDGTextureRef SceneColorTexture,FRDGTextureRef SceneDepthTexture,FRDGTextureRef LightShaftOcclusionTexture,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTextures,bool bVisualizationPass)
```

AST · строки 829–944

```
839 Объявляет — const bool bRenderLocalFogVolumes = View.LocalFogVolumeViewData.GPUInstanceCount == 0;
840 Если (bRenderLocalFogVolumes)
842   Завершает вызов без значения
845 Вызывает RDG_EVENT_SCOPE_CONDITIONAL_STAT(GraphBuilder, bRenderLocalFogVolumes, LocalFogVolumeVolumes, "%s", bVisualizationPass ? TEXT("LocalFogVolume.Visualization") : TEXT("LocalFogVolume.Render"))
848 Объявляет — const float FinalStartDistance = GetLocalFogVolumeViewStartDistance(View);
850 Объявляет — const FIntRect ViewRect = View.ViewRect;
851 Объявляет — const FMatrix ViewProjectionMatrix = View.ViewMatrices.GetViewToClip();
852 Объявляет — const FMatrix ViewInvProjectionMatrix = View.ViewMatrices.GetClipToView();
853 Объявляет — FDepthBoundSetup DepthBoundSetup = GetDepthBoundSetup(FinalStartDistance, ViewProjectionMatrix, ViewInvProjectionMatrix);
855 Объявляет — FLocalFogVolumeTiledPassParameters* PassParameters = GraphBuilder.AllocParameters<FLocalFogVolumeTiledPassParameters>();
857 Записывает в PassParameters->VS.View значение GetShaderBinding(View.ViewUniformBuffer)
858 Записывает в PassParameters->VS.LFV значение View.LocalFogVolumeViewData.UniformParametersStruct
859 Записывает в PassParameters->VS.TileDataBuffer значение View.LocalFogVolumeViewData.GPUTileDataBufferSRV
860 Записывает в PassParameters->VS.StartDepthZ значение DepthBoundSetup.FogClipDeviceZ
862 Записывает в PassParameters->PS.View значение GetShaderBinding(View.ViewUniformBuffer)
863 Записывает в PassParameters->PS.LFV значение View.LocalFogVolumeViewData.UniformParametersStruct
864 Записывает в PassParameters->PS.LocalFogVolumeTileDebug значение LocalFogVolumeTileDebugMode
866 Записывает в PassParameters->SceneTextures значение SceneTextures
867 Записывает в PassParameters->TileDrawIndirectBuffer значение View.LocalFogVolumeViewData.GPUTileDrawIndirectBuffer
868 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneColorTexture, ERenderTargetLoadAction::ENoAction)
869 Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneDepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite)
871 Объявляет — FLocalFogVolumeTiledRenderVS::FPermutationDomain VSPermutationVector;
872 Объявляет — auto VertexShader = View.ShaderMap->GetShader< FLocalFogVolumeTiledRenderVS >(VSPermutationVector);
874 Объявляет — FLocalFogVolumeTiledRenderPS::FPermutationDomain PsPermutationVector;
875 Вызывает PsPermutationVector.Set<FLocalFogVolumeTiledRenderPS::FVisualizationPass>(bVisualizationPass)
876 Объявляет — auto PixelShader = View.ShaderMap->GetShader< FLocalFogVolumeTiledRenderPS >(PsPermutationVector);
878 Вызывает ClearUnusedGraphResources(VertexShader, &PassParameters->VS)
879 Вызывает ClearUnusedGraphResources(PixelShader, &PassParameters->PS)
881 Объявляет — FUintVector2& LocalFogVolumeTileDataTextureResolution = View.LocalFogVolumeViewData.UniformParametersStruct.LocalFogVolumeCommon.LocalFogVolumeTileDataTextureResolution;
883 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LocalFogVolume.Tiled (%u x %u)", LocalFogVolumeTileDataTextureResolution.X, LocalFogVolumeTileDataTextureResolution.Y), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, PassParameters, ViewRect, DepthBoundSetup](FRDGAsyncTask, FRHICommandList& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); // Render back faces only since camera may intersect GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_SourceAlpha>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; // LFV_TODO check if rects are supported and use them if so GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.bDepthBounds = DepthBoundSetup.bEnabled; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); RHICmdList.SetDepthBounds(DepthBoundSetup.MinDeviceZ, DepthBoundSetup.MaxDeviceZ); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS); RHICmdList.SetStreamSource(0, nullptr, 0); RHICmdList.DrawPrimitiveIndirect(PassParameters->TileDrawIndirectBuffer->GetIndirectRHICallBuffer(), 0); })
917 Если (bVisualizationPass)
919   Объявляет — const float LFVGlobalStartDistance = GetLocalFogVolumeGlobalStartDistance();
920   Объявляет — const float LFVInstancesStartDistance = View.LocalFogVolumeViewData.DepthBoundStartDistance;
922   Вызывает AddDrawCanvasPass(GraphBuilder, {}, View, FScreenPassRenderTarget(SceneColorTexture, ERenderTargetLoadAction::ELoad), [&View, LFVGlobalStartDistance, LFVInstancesStartDistance, FinalStartDistance](FCanvas& Canvas) { FString Text; const float DPIScale = Canvas.GetDPIScale(); Canvas.SetBaseTransform(FMatrix(FScaleMatrix(DPIScale) * Canvas.CalcBaseTransform2D(Canvas.GetViewRect().Width(), Canvas.GetViewRect().Height()))); Canvas.DrawShadowedString(50.0, 50.0, TEXT("LOCAL FOG VOLUME DEBUG VIEW"), GEngine->GetLargeFont(), FLinearColor::White); Canvas.DrawShadowedString(50.0, 70.0, TEXT("Global Start Distance"), GEngine->GetLargeFont(), FLinearColor::White); Text = FString::Printf(TEXT("= %.1f"), LFVGlobalStartDistance); Canvas.DrawShadowedString(200.0, 70.0, *Text, GEngine->GetLargeFont(), FLinearColor::White); Canvas.DrawShadowedString(50.0, 85.0, TEXT("Instances Start Distance"), GEngine->GetLargeFont(), FLinearColor::White); Text = FString::Printf(TEXT("= %.1f"), LFVInstancesStartDistance); Canvas.DrawShadowedString(200.0, 85.0, *Text, GEngine->GetLargeFont(), FLinearColor::White); Canvas.DrawShadowedString(50.0, 100.0, TEXT("Final Start Distance"), GEngine->GetLargeFont(), FLinearColor::White); Text = FString::Printf(TEXT("= %.1f"), FinalStartDistance); Canvas.DrawShadowedString(200.0, 100.0, *Text, GEngine->GetLargeFont(), FLinearColor::White); })
```

<a id="sym-1532805"></a>

## RenderLocalFogVolumeForView::__anona1bb0af60802

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 888 · function

```
RenderLocalFogVolumeForView::__anona1bb0af60802(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 888–915

```
887 Захват лямбды — [VertexShader, PixelShader, PassParameters, ViewRect, DepthBoundSetup]
889 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
890 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
892 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
895 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
896 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
897 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_SourceAlpha>::GetRHI()
898 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
900 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
901 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
902 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
904 Записывает в GraphicsPSOInit.bDepthBounds значение DepthBoundSetup.bEnabled
906 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
908 Вызывает RHICmdList.SetDepthBounds(DepthBoundSetup.MinDeviceZ, DepthBoundSetup.MaxDeviceZ)
910 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
911 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
913 Вызывает RHICmdList.SetStreamSource(0, nullptr, 0)
914 Вызывает RHICmdList.DrawPrimitiveIndirect(PassParameters->TileDrawIndirectBuffer->GetIndirectRHICallBuffer(), 0)
```

<a id="sym-1532806"></a>

## RenderLocalFogVolumeForView::__anona1bb0af60902

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 924 · function

```
RenderLocalFogVolumeForView::__anona1bb0af60902(FCanvas& Canvas)
```

Лямбда AST · строки 924–942

```
923 Захват лямбды — [&View, LFVGlobalStartDistance, LFVInstancesStartDistance, FinalStartDistance]
925 Объявляет — FString Text;
926 Объявляет — const float DPIScale = Canvas.GetDPIScale();
927 Вызывает Canvas.SetBaseTransform(FMatrix(FScaleMatrix(DPIScale) * Canvas.CalcBaseTransform2D(Canvas.GetViewRect().Width(), Canvas.GetViewRect().Height())))
929 Вызывает Canvas.DrawShadowedString(50.0, 50.0, TEXT("LOCAL FOG VOLUME DEBUG VIEW"), GEngine->GetLargeFont(), FLinearColor::White)
931 Вызывает Canvas.DrawShadowedString(50.0, 70.0, TEXT("Global Start Distance"), GEngine->GetLargeFont(), FLinearColor::White)
932 Записывает в Text значение FString::Printf(TEXT("= %.1f"), LFVGlobalStartDistance)
933 Вызывает Canvas.DrawShadowedString(200.0, 70.0, *Text, GEngine->GetLargeFont(), FLinearColor::White)
935 Вызывает Canvas.DrawShadowedString(50.0, 85.0, TEXT("Instances Start Distance"), GEngine->GetLargeFont(), FLinearColor::White)
936 Записывает в Text значение FString::Printf(TEXT("= %.1f"), LFVInstancesStartDistance)
937 Вызывает Canvas.DrawShadowedString(200.0, 85.0, *Text, GEngine->GetLargeFont(), FLinearColor::White)
939 Вызывает Canvas.DrawShadowedString(50.0, 100.0, TEXT("Final Start Distance"), GEngine->GetLargeFont(), FLinearColor::White)
940 Записывает в Text значение FString::Printf(TEXT("= %.1f"), FinalStartDistance)
941 Вызывает Canvas.DrawShadowedString(200.0, 100.0, *Text, GEngine->GetLargeFont(), FLinearColor::White)
```

<a id="sym-1532807"></a>

## RenderLocalFogVolume

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 946 · function

```
void RenderLocalFogVolume(const FScene * Scene,TArray<FViewInfo> & Views,const FSceneViewFamily & SceneViewFamily,FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef LightShaftOcclusionTexture,bool bVisualizationPass)
```

AST · строки 946–981

```
955 Объявляет — uint32 LocalFogVolumeInstanceCount = Scene->LocalFogVolumes.Num();
956 Если (LocalFogVolumeInstanceCount > 0 && ShouldRenderLocalFogVolume(Scene, SceneViewFamily))
958   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, LocalFogVolumeVolumes, "%s", bVisualizationPass ? TEXT("LocalFogVolume.Visualization") : TEXT("LocalFogVolume.Render"))
960   Объявляет — FRDGTextureRef SceneColorTexture = SceneTextures.Color.Resolve;
961   Объявляет — FRDGTextureRef SceneDepthTexture = SceneTextures.Depth.Target;
963   Перебор — for (FViewInfo& View : Views)
965     Если (View.LocalFogVolumeViewData.GPUInstanceCount == 0)
967       Переходит к следующей итерации — continue;
970     Вызывает RenderLocalFogVolumeForView( View, GraphBuilder, GetLocalFogVolumeTileDebugMode(SceneViewFamily.EngineShowFlags), SceneColorTexture, SceneDepthTexture, LightShaftOcclusionTexture, SceneTextures.UniformBuffer, bVisualizationPass)
```

<a id="sym-1532808"></a>

## RenderLocalFogVolumeVisualization

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 983 · function

```
void RenderLocalFogVolumeVisualization(const FScene * Scene,TArray<FViewInfo> & Views,const FSceneViewFamily & SceneViewFamily,FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures)
```

AST · строки 983–998

```
990 Ветка препроцессора — #if !UE_BUILD_SHIPPING
991   Объявляет — const bool bVisualizationPass = true;
992   Объявляет — FRDGTexture* LightShaftOcclusionTexture = GSystemTextures.GetBlackDummy(GraphBuilder);
993   Если (ShouldRenderLocalFogVolume(Scene, SceneViewFamily))
995     Вызывает RenderLocalFogVolume(Scene, Views, SceneViewFamily, GraphBuilder, SceneTextures, LightShaftOcclusionTexture, bVisualizationPass)
```

<a id="sym-1532809"></a>

## RenderLocalFogVolumeVisualizationPostProcess

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1001 · function

```
FScreenPassTexture RenderLocalFogVolumeVisualizationPostProcess(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FScreenPassTexture & ScreenPassSceneColor,const FScreenPassTexture & SceneDepth,const FScreenPassRenderTarget & OverrideOutput)
```

AST · строки 1001–1047

```
1008 Объявляет — FScreenPassRenderTarget OutputRT = OverrideOutput;
1010 Ветка препроцессора — #if WITH_EDITOR
1012   Если (!OutputRT.IsValid())
1014     Записывает в OutputRT значение FScreenPassRenderTarget::CreateFromInput(GraphBuilder, ScreenPassSceneColor, View.GetOverwriteLoadAction(), TEXT("VisualizeLightFunctionAtlas"))
1017   Если (ScreenPassSceneColor.Texture != OutputRT.GetRenderTargetBinding().GetTexture())
1020     Вызывает AddDrawTexturePass( GraphBuilder, View, ScreenPassSceneColor.Texture, OutputRT.GetRenderTargetBinding().GetTexture(), FIntPoint::ZeroValue, OutputRT.GetRenderTargetBinding().GetTexture()->Desc.Extent, FIntPoint::ZeroValue, OutputRT.GetRenderTargetBinding().GetTexture()->Desc.Extent)
1031   Вызывает check(View.Family)
1032   Объявляет — FRDGTexture* LightShaftOcclusionTexture = GSystemTextures.GetBlackDummy(GraphBuilder);
1033   Объявляет — const bool bVisualizationPass = true;
1034   Вызывает RenderLocalFogVolumeForView( View, GraphBuilder, GetLocalFogVolumeTileDebugMode(View.Family->EngineShowFlags), OutputRT.Texture, SceneDepth.Texture, LightShaftOcclusionTexture, View.GetSceneTextures().UniformBuffer, bVisualizationPass)
1046 Возвращает OutputRT
```

<a id="sym-1532810"></a>

## FMobileLocalFogVolumeTiledRenderVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1055 · prototype

```
FMobileLocalFogVolumeTiledRenderVS::DECLARE_GLOBAL_SHADER(FMobileLocalFogVolumeTiledRenderVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532811"></a>

## FMobileLocalFogVolumeTiledRenderVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1056 · prototype

```
FMobileLocalFogVolumeTiledRenderVS::SHADER_USE_PARAMETER_STRUCT(FMobileLocalFogVolumeTiledRenderVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532812"></a>

## FMobileLocalFogVolumeTiledRenderVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1068 · function

```
bool FMobileLocalFogVolumeTiledRenderVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1068–1075

```
1070 Если (!IsMobilePlatform(Parameters.Platform))
1072   Возвращает false
1074 Возвращает true
```

<a id="sym-1532813"></a>

## FMobileLocalFogVolumeTiledRenderVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1077 · function

```
void FMobileLocalFogVolumeTiledRenderVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1077–1083

```
1079 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1080 Объявляет — const bool bMobileForceDepthRead = MobileUsesFullDepthPrepass(Parameters.Platform);
1081 Вызывает OutEnvironment.SetDefine(TEXT("LFV_TILED_VS"), 1)
1082 Вызывает OutEnvironment.SetDefine(TEXT("IS_MOBILE_DEPTHREAD_SUBPASS"), bMobileForceDepthRead ? 0u : 1u)
```

<a id="sym-1532814"></a>

## FMobileLocalFogVolumeTiledRenderPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1090 · prototype

```
FMobileLocalFogVolumeTiledRenderPS::DECLARE_GLOBAL_SHADER(FMobileLocalFogVolumeTiledRenderPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532815"></a>

## FMobileLocalFogVolumeTiledRenderPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1091 · prototype

```
FMobileLocalFogVolumeTiledRenderPS::SHADER_USE_PARAMETER_STRUCT(FMobileLocalFogVolumeTiledRenderPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532816"></a>

## FMobileLocalFogVolumeTiledRenderPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1102 · function

```
bool FMobileLocalFogVolumeTiledRenderPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1102–1109

```
1104 Если (!IsMobilePlatform(Parameters.Platform))
1106   Возвращает false
1108 Возвращает true
```

<a id="sym-1532817"></a>

## FMobileLocalFogVolumeTiledRenderPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1111 · function

```
void FMobileLocalFogVolumeTiledRenderPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1111–1117

```
1113 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1114 Объявляет — const bool bMobileForceDepthRead = MobileUsesFullDepthPrepass(Parameters.Platform);
1115 Вызывает OutEnvironment.SetDefine(TEXT("LFV_TILED_PS"), 1)
1116 Вызывает OutEnvironment.SetDefine(TEXT("IS_MOBILE_DEPTHREAD_SUBPASS"), bMobileForceDepthRead ? 0u : 1u)
```

<a id="sym-1532818"></a>

## FMobileLocalFogVolumeTiledRenderHalfResPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1124 · prototype

```
FMobileLocalFogVolumeTiledRenderHalfResPS::DECLARE_GLOBAL_SHADER(FMobileLocalFogVolumeTiledRenderHalfResPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1532819"></a>

## FMobileLocalFogVolumeTiledRenderHalfResPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1125 · prototype

```
FMobileLocalFogVolumeTiledRenderHalfResPS::SHADER_USE_PARAMETER_STRUCT(FMobileLocalFogVolumeTiledRenderHalfResPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1532820"></a>

## FMobileLocalFogVolumeTiledRenderHalfResPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1138 · function

```
bool FMobileLocalFogVolumeTiledRenderHalfResPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1138–1145

```
1140 Если (!IsMobilePlatform(Parameters.Platform))
1142   Возвращает false
1144 Возвращает true
```

<a id="sym-1532821"></a>

## FMobileLocalFogVolumeTiledRenderHalfResPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1147 · function

```
void FMobileLocalFogVolumeTiledRenderHalfResPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1147–1154

```
1149 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1150 Объявляет — const bool bMobileForceDepthRead = MobileUsesFullDepthPrepass(Parameters.Platform);
1151 Вызывает OutEnvironment.SetDefine(TEXT("LFV_TILED_PS"), 1)
1152 Вызывает OutEnvironment.SetDefine(TEXT("LFV_HALFRES_PS"), 1)
1153 Вызывает OutEnvironment.SetDefine(TEXT("IS_MOBILE_DEPTHREAD_SUBPASS"), bMobileForceDepthRead ? 0u : 1u)
```

<a id="sym-1532822"></a>

## RenderLocalFogVolumeMobile

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1159 · function

```
void RenderLocalFogVolumeMobile(FRHICommandList & RHICmdList,const FViewInfo & View)
```

AST · строки 1159–1227

```
1163 Если (View.LocalFogVolumeViewData.GPUInstanceCount == 0)
1165   Завершает вызов без значения
1168 Вызывает SCOPED_DRAW_EVENT(RHICmdList, LocalFogVolumeVolumes)
1170 Объявляет — FMobileLocalFogVolumeTiledRenderVS::FPermutationDomain VSPermutationVector;
1171 Объявляет — auto VertexShader = View.ShaderMap->GetShader< FMobileLocalFogVolumeTiledRenderVS >(VSPermutationVector);
1173 Объявляет — FMobileLocalFogVolumeTiledRenderPS::FPermutationDomain PsPermutationVector;
1174 Объявляет — auto PixelShader = View.ShaderMap->GetShader< FMobileLocalFogVolumeTiledRenderPS >(PsPermutationVector);
1176 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1177 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1179 Объявляет — const FIntRect ViewRect = View.ViewRect;
1180 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1183 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
1184 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
1185 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_SourceAlpha, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
1194 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
1196 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
1197 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1198 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1201 Объявляет — const float FinalStartDistance = GetLocalFogVolumeViewStartDistance(View);
1203 Объявляет — FDepthBoundSetup DepthBoundSetup = GetDepthBoundSetup(FinalStartDistance, View.ViewMatrices.GetViewToClip(), View.ViewMatrices.GetClipToView());
1204 Записывает в GraphicsPSOInit.bDepthBounds значение DepthBoundSetup.bEnabled
1206 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1208 Вызывает RHICmdList.SetDepthBounds(DepthBoundSetup.MinDeviceZ, DepthBoundSetup.MaxDeviceZ)
1210 Объявляет — FMobileLocalFogVolumeTiledRenderVS::FParameters VSParameters;
1211 Записывает в VSParameters.View значение View.GetShaderParameters()
1212 Записывает в VSParameters.LFV значение View.LocalFogVolumeViewData.UniformParametersStruct
1213 Записывает в VSParameters.TileDataBuffer значение View.LocalFogVolumeViewData.GPUTileDataBufferSRV
1214 Записывает в VSParameters.TileDrawIndirectBuffer значение View.LocalFogVolumeViewData.GPUTileDrawIndirectBuffer
1215 Записывает в VSParameters.StartDepthZ значение DepthBoundSetup.FogClipDeviceZ
1216 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters)
1218 Объявляет — FMobileLocalFogVolumeTiledRenderPS::FParameters PSParameters;
1219 Записывает в PSParameters.View значение View.GetShaderParameters()
1220 Записывает в PSParameters.LFV значение View.LocalFogVolumeViewData.UniformParametersStruct
1221 Записывает в PSParameters.LocalFogVolumeTileDebug значение GetLocalFogVolumeTileDebugMode(View.Family->EngineShowFlags)
1223 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParameters)
1225 Вызывает RHICmdList.SetStreamSource(0, nullptr, 0)
1226 Вызывает RHICmdList.DrawPrimitiveIndirect(View.LocalFogVolumeViewData.GPUTileDrawIndirectBuffer->GetIndirectRHICallBuffer(), 0)
```

<a id="sym-1532823"></a>

## RenderLocalFogVolumeHalfResMobile

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.cpp, строка 1229 · function

```
void RenderLocalFogVolumeHalfResMobile(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

AST · строки 1229–1258

```
1233 Если (View.LocalFogVolumeViewData.GPUInstanceCount == 0)
1235   Завершает вызов без значения
1237 Объявляет — FMobileLocalFogVolumeTiledRenderHalfResPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FMobileLocalFogVolumeTiledRenderHalfResPS::FParameters>();
1241 Объявляет — const EMobileBasePass BasePass = EMobileBasePass::DepthPrePass;
1243 Записывает в PassParameters->View значение View.GetShaderParameters()
1244 Записывает в PassParameters->LFV значение View.LocalFogVolumeViewData.UniformParametersStruct
1245 Записывает в PassParameters->LocalFogVolumeTileDebug значение GetLocalFogVolumeTileDebugMode(View.Family->EngineShowFlags)
1246 Записывает в PassParameters->MobileBasePass значение CreateMobileBasePassUniformBuffer(GraphBuilder, View, BasePass, EMobileSceneTextureSetupMode::SceneDepth)
1247 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(View.LocalFogVolumeViewData.HalfResLocalFogVolumeView, ERenderTargetLoadAction::ENoAction)
1248 Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(View.LocalFogVolumeViewData.HalfResLocalFogVolumeDepth, ERenderTargetLoadAction::ENoAction)
1250 Объявляет — FMobileLocalFogVolumeTiledRenderHalfResPS::FPermutationDomain PsPermutationVector;
1251 Объявляет — auto PixelShader = View.ShaderMap->GetShader< FMobileLocalFogVolumeTiledRenderHalfResPS >(PsPermutationVector);
1252 Вызывает ClearUnusedGraphResources(PixelShader, PassParameters)
1254 Объявляет — const FIntPoint HalfResolution = View.LocalFogVolumeViewData.HalfResResolution;
1255 Вызывает FPixelShaderUtils::AddFullscreenPass<FMobileLocalFogVolumeTiledRenderHalfResPS>( GraphBuilder, View.ShaderMap, RDG_EVENT_NAME("LocalFogVolume.HalfRes"), PixelShader, PassParameters, FIntRect(0, 0, HalfResolution.X, HalfResolution.Y))
```

<a id="sym-1532824"></a>

## FLocalFogVolumeGPUInstanceData::GetUniformScale

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 52 · function

```
float FLocalFogVolumeGPUInstanceData::GetUniformScale()
```

AST · строки 52–56

```
54 Объявляет — union { uint32 U; float F; } FU = { Data0[3] };
55 Возвращает FU.F
```

<a id="sym-1532825"></a>

## FLocalFogVolumeSortKey::operator !=

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 74 · function

```
bool FLocalFogVolumeSortKey::operator !=(FLocalFogVolumeSortKey B) const
```

Результат определяет оператор != для левого операнда PackedData и правого операнда B.PackedData.

AST · строки 74–77

```
76 Возвращает PackedData != B.PackedData
```

<a id="sym-1532826"></a>

## FLocalFogVolumeSortKey::operator <

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 79 · function

```
bool FLocalFogVolumeSortKey::operator <(FLocalFogVolumeSortKey B) const
```

Результат определяет оператор > для левого операнда PackedData и правого операнда B.PackedData.

AST · строки 79–82

```
81 Возвращает PackedData > B.PackedData
```

<a id="sym-1532827"></a>

## ProjectSupportsLocalFogVolumes

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 133 · prototype

```
bool ProjectSupportsLocalFogVolumes()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532766)

<a id="sym-1532828"></a>

## ShouldRenderLocalFogVolume

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 134 · prototype

```
bool ShouldRenderLocalFogVolume(const FScene * Scene,const FSceneViewFamily & SceneViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532767)

<a id="sym-1532829"></a>

## ShouldRenderLocalFogVolumeDuringHeightFogPass

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 135 · prototype

```
bool ShouldRenderLocalFogVolumeDuringHeightFogPass(const FScene * Scene,const FSceneViewFamily & SceneViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532768)

<a id="sym-1532830"></a>

## ShouldRenderLocalFogVolumeInVolumetricFog

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 136 · prototype

```
bool ShouldRenderLocalFogVolumeInVolumetricFog(const FScene * Scene,const FSceneViewFamily & SceneViewFamily,bool bShouldRenderVolumetricFog)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532769)

<a id="sym-1532831"></a>

## ShouldRenderLocalFogVolumeVisualizationPass

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 137 · prototype

```
bool ShouldRenderLocalFogVolumeVisualizationPass(const FScene * Scene,const FSceneViewFamily & SceneViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532770)

<a id="sym-1532832"></a>

## GetLocalFogVolumeGlobalStartDistance

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 138 · prototype

```
float GetLocalFogVolumeGlobalStartDistance()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532771)

<a id="sym-1532833"></a>

## GetLocalFogVolumeViewStartDistance

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 139 · prototype

```
float GetLocalFogVolumeViewStartDistance(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532772)

<a id="sym-1532834"></a>

## IsLocalFogVolumeHalfResolution

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 140 · prototype

```
bool IsLocalFogVolumeHalfResolution()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532773)

<a id="sym-1532835"></a>

## GetLocalFogVolumeViewSortingData

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 142 · prototype

```
void GetLocalFogVolumeViewSortingData(const FScene * Scene,const FViewInfo & View,FRDGBuilder & GraphBuilder,FLocalFogVolumeSortingData & Out)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532789)

<a id="sym-1532836"></a>

## SetDummyLocalFogVolumeForViews

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 144 · prototype

```
void SetDummyLocalFogVolumeForViews(FRDGBuilder & GraphBuilder,TArray<FViewInfo> & Views)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532777)

<a id="sym-1532837"></a>

## SetDummyLocalFogVolumeForViews

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 145 · prototype

```
void SetDummyLocalFogVolumeForViews(FRDGBuilder & GraphBuilder,TArray<FViewInfo * > & Views)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532778)

<a id="sym-1532838"></a>

## SetDummyLocalFogVolumeForView

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 146 · prototype

```
void SetDummyLocalFogVolumeForView(FRDGBuilder & GraphBuilder,FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532776)

<a id="sym-1532839"></a>

## SetDummyLocalFogVolumeUniformParametersStruct

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 147 · prototype

```
void SetDummyLocalFogVolumeUniformParametersStruct(FRDGBuilder & GraphBuilder,FLocalFogVolumeUniformParameters & UniformParametersStruct)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532775)

<a id="sym-1532840"></a>

## InitLocalFogVolumesForViews

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 149 · prototype

```
void InitLocalFogVolumesForViews(const FScene * Scene,TArray<FViewInfo> & Views,const FSceneViewFamily & SceneViewFamily,FRDGBuilder & GraphBuilder,bool bShouldRenderVolumetricFog,bool bUseHalfResLocalFogVolume)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532794)

<a id="sym-1532841"></a>

## RenderLocalFogVolume

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 157 · prototype

```
void RenderLocalFogVolume(const FScene * Scene,TArray<FViewInfo> & Views,const FSceneViewFamily & SceneViewFamily,FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef LightShaftOcclusionTexture,bool bVisualizationPass=false)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532807)

<a id="sym-1532842"></a>

## RenderLocalFogVolumeMobile

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 166 · prototype

```
void RenderLocalFogVolumeMobile(FRHICommandList & RHICmdList,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532822)

<a id="sym-1532843"></a>

## RenderLocalFogVolumeHalfResMobile

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 169 · prototype

```
void RenderLocalFogVolumeHalfResMobile(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532823)

<a id="sym-1532844"></a>

## RenderLocalFogVolumeVisualization

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 173 · prototype

```
void RenderLocalFogVolumeVisualization(const FScene * Scene,TArray<FViewInfo> & Views,const FSceneViewFamily & SceneViewFamily,FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532808)

<a id="sym-1532845"></a>

## RenderLocalFogVolumeVisualizationPostProcess

Source/Runtime/Renderer/Private/LocalFogVolumeRendering.h, строка 183 · prototype

```
FScreenPassTexture RenderLocalFogVolumeVisualizationPostProcess(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FScreenPassTexture & ScreenPassSceneColor,const FScreenPassTexture & SceneDepth,const FScreenPassRenderTarget & OverrideOutput)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532809)

<a id="sym-1532846"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Renderer/Private/LogRenderer.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRenderer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1532847"></a>

## DoesRuntimePlatformSupportLumen

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 63 · function

```
bool DoesRuntimePlatformSupportLumen()
```

Возвращает результат UE::PixelFormat::HasCapabilities с аргументами PF_R16_UINT, EPixelFormatCapabilities::TypedUAVLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает UE::PixelFormat::HasCapabilities(PF_R16_UINT, EPixelFormatCapabilities::TypedUAVLoad)
```

<a id="sym-1532848"></a>

## Lumen::UseAsyncCompute

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 68 · function

```
bool Lumen::UseAsyncCompute(const FViewFamilyInfo & ViewFamily)
```

AST · строки 68–80

```
70 Объявляет — bool bUseAsync = GSupportsEfficientAsyncCompute && CVarLumenAsyncCompute.GetValueOnRenderThread() != 0;
73 Если (Lumen::UseHardwareRayTracing(ViewFamily))
76   Обновляет bUseAsync операцией &= с CVarLumenAsyncCompute.GetValueOnRenderThread() != 0 && (GRHIGlobals.RayTracing.SupportsAsyncRayTraceDispatch || Lumen::UseHardwareInlineRayTracing(ViewFamily))
79 Возвращает bUseAsync
```

<a id="sym-1532849"></a>

## Lumen::UseWaveOps

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 82 · function

```
bool Lumen::UseWaveOps(EShaderPlatform ShaderPlatform)
```

AST · строки 82–87

```
84 Возвращает CVarLumenWaveOps.GetValueOnRenderThread() != 0 && GRHISupportsWaveOperations && RHISupportsWaveOperations(ShaderPlatform)
```

<a id="sym-1532850"></a>

## Lumen::UseThreadGroupSize32

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 89 · function

```
bool Lumen::UseThreadGroupSize32()
```

AST · строки 89–92

```
91 Возвращает GRHISupportsWaveOperations && GRHIMinimumWaveSize <= 32 && CVarLumenThreadGroupSize32.GetValueOnAnyThread() != 0
```

<a id="sym-1532851"></a>

## Lumen::GetLightingDataFormat

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 94 · function

```
EPixelFormat Lumen::GetLightingDataFormat()
```

AST · строки 94–108

```
96 Если (CVarLumenLightingDataFormat.GetValueOnRenderThread() == 2)
98   Возвращает PF_A32B32G32R32F
100 Иначе
100   Если (CVarLumenLightingDataFormat.GetValueOnRenderThread() == 1)
102     Возвращает PF_FloatRGBA
104   Иначе
106     Возвращает PF_FloatR11G11B10
```

<a id="sym-1532852"></a>

## Lumen::GetLightingQuantizationError

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 110 · function

```
FVector3f Lumen::GetLightingQuantizationError()
```

AST · строки 110–113

```
112 Возвращает ComputePixelFormatQuantizationError(GetLightingDataFormat())
```

<a id="sym-1532853"></a>

## Lumen::GetCachedLightingPreExposure

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 115 · function

```
float Lumen::GetCachedLightingPreExposure()
```

Возвращает результат EyeAdaptation::GetCachedLightingPreExposure без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает EyeAdaptation::GetCachedLightingPreExposure()
```

<a id="sym-1532854"></a>

## Lumen::AnyLumenHardwareRayTracingPassEnabled

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 122 · function

```
bool Lumen::AnyLumenHardwareRayTracingPassEnabled(const FScene * Scene,const FViewInfo & View)
```

AST · строки 122–177

```
124 Ветка препроцессора — #if RHI_RAYTRACING
127   Объявляет — bool bLumenGI = false;
128   Цикл — for (int32 ViewIndex = 0; ViewIndex < View.Family->Views.Num(); ++ViewIndex)
130     Объявляет — const FSceneView* SceneView = View.Family->Views[ViewIndex];
132     Если (SceneView && SceneView->bIsViewInfo)
134       Объявляет — const FViewInfo& OtherView = *(const FViewInfo*)SceneView;
136       Если (ShouldRenderLumenDiffuseGI(Scene, OtherView))
138         Записывает в bLumenGI значение true
139         Выходит из ближайшего цикла или switch — break;
144   Объявляет — const bool bLumenReflections = ShouldRenderLumenReflections(View);
146   Если (bLumenGI && (UseHardwareRayTracedScreenProbeGather(*View.Family) || UseHardwareRayTracedRadianceCache(*View.Family) || UseHardwareRayTracedDirectLighting(*View.Family) || UseHardwareRayTracedTranslucencyVolume(*View.Family)))
152     Возвращает true
155   Если (bLumenReflections && UseHardwareRayTracedReflections(*View.Family))
158     Возвращает true
161   Если ((bLumenGI || bLumenReflections) && Lumen::ShouldVisualizeHardwareRayTracing(*View.Family))
163     Возвращает true
166   Если ((bLumenGI || bLumenReflections) && Lumen::ShouldRenderRadiosityHardwareRayTracing(*View.Family))
168     Возвращает true
171   Если (RayTracedTranslucency::IsEnabled(View))
173     Возвращает true
176 Возвращает false
```

<a id="sym-1532855"></a>

## Lumen::AnyLumenHardwareInlineRayTracingPassEnabled

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 179 · function

```
bool Lumen::AnyLumenHardwareInlineRayTracingPassEnabled(const FScene * Scene,const FViewInfo & View)
```

AST · строки 179–187

```
181 Если (!AnyLumenHardwareRayTracingPassEnabled(Scene, View))
183   Возвращает false
186 Возвращает Lumen::UseHardwareInlineRayTracing(*View.Family)
```

<a id="sym-1532856"></a>

## Lumen::SupportsMultipleClosureEvaluation

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 189 · function

```
bool Lumen::SupportsMultipleClosureEvaluation(EShaderPlatform ShaderPlatform)
```

AST · строки 189–192

```
191 Возвращает Substrate::IsSubstrateEnabled() && !Substrate::IsSubstrateBlendableGBufferEnabled(ShaderPlatform)
```

<a id="sym-1532857"></a>

## Lumen::SupportsMultipleClosureEvaluation

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 194 · function

```
bool Lumen::SupportsMultipleClosureEvaluation(const FViewInfo & View)
```

AST · строки 194–197

```
196 Возвращает SupportsMultipleClosureEvaluation(View.GetShaderPlatform()) && View.SubstrateViewData.SceneData->ViewsMaxClosurePerPixel > 1
```

<a id="sym-1532858"></a>

## Lumen::GetFinalGatherMethod

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 199 · function

```
ELumenFinalGatherMethod Lumen::GetFinalGatherMethod(const FSceneViewFamily & ViewFamily,EShaderPlatform ShaderPlatform)
```

AST · строки 199–213

```
201 Если (UseIrradianceFieldGather())
203   Возвращает ELumenFinalGatherMethod::IrradianceFieldGather
205 Иначе
205   Если (Lumen::UseReSTIRGather(ViewFamily, ShaderPlatform))
207     Возвращает ELumenFinalGatherMethod::ReSTIRGather
209   Иначе
211     Возвращает ELumenFinalGatherMethod::ScreenProbeGather
```

<a id="sym-1532859"></a>

## Lumen::UseIrradianceFieldGather

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 215 · function

```
bool Lumen::UseIrradianceFieldGather()
```

AST · строки 215–218

```
217 Возвращает CVarLumenFinalGatherMethod.GetValueOnRenderThread() == 0
```

<a id="sym-1532860"></a>

## Lumen::IsUsingDistanceFieldRepresentationBit

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 221 · function

```
bool Lumen::IsUsingDistanceFieldRepresentationBit(const FViewInfo & View)
```

AST · строки 221–226

```
225 Возвращает !Lumen::UseHardwareRayTracedScreenProbeGather(*View.Family) && !IsRayTracingEnabled()
```

<a id="sym-1532861"></a>

## Lumen::ShouldHandleSkyLight

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 228 · function

```
bool Lumen::ShouldHandleSkyLight(const FScene * Scene,const FSceneViewFamily & ViewFamily)
```

AST · строки 228–235

```
230 Возвращает Scene->SkyLight && (Scene->SkyLight->ProcessedTexture || Scene->SkyLight->bRealTimeCaptureEnabled) && ViewFamily.EngineShowFlags.SkyLighting && DoesPlatformSupportLumenGI(Scene->GetShaderPlatform(), /*bSkipProjectCheck*/ false) && !ViewFamily.EngineShowFlags.VisualizeLightCulling
```

<a id="sym-1532862"></a>

## ShouldRenderLumenForViewFamily

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 237 · function

```
bool ShouldRenderLumenForViewFamily(const FScene * Scene,const FSceneViewFamily & ViewFamily,bool bSkipProjectCheck)
```

AST · строки 237–243

```
239 Возвращает Scene && Scene->DefaultLumenSceneData != nullptr && (ViewFamily.Views.Num() <= LUMEN_MAX_VIEWS || ViewFamily.Views[0]->bIsSceneCaptureCube) && DoesPlatformSupportLumenGI(Scene->GetShaderPlatform(), bSkipProjectCheck)
```

<a id="sym-1532863"></a>

## Lumen::IsSoftwareRayTracingSupported

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 245 · function

```
bool Lumen::IsSoftwareRayTracingSupported()
```

Возвращает результат DoesProjectSupportDistanceFields без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает DoesProjectSupportDistanceFields()
```

<a id="sym-1532864"></a>

## Lumen::IsLumenFeatureAllowedForView

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 250 · function

```
bool Lumen::IsLumenFeatureAllowedForView(const FScene * Scene,const FSceneView & View,bool bSkipTracingDataCheck,bool bSkipProjectCheck)
```

AST · строки 250–260

```
252 Возвращает View.Family && DoesRuntimePlatformSupportLumen() && ShouldRenderLumenForViewFamily(Scene, *View.Family, bSkipProjectCheck) // Don't update scene lighting for secondary views && !View.bIsPlanarReflection && !View.bIsReflectionCapture && View.State && (bSkipTracingDataCheck || Lumen::UseHardwareRayTracing(*View.Family) || IsSoftwareRayTracingSupported())
```

<a id="sym-1532865"></a>

## Lumen::UseGlobalSDFObjectGrid

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 262 · function

```
bool Lumen::UseGlobalSDFObjectGrid(const FSceneViewFamily & ViewFamily)
```

AST · строки 262–281

```
264 Если (!Lumen::IsSoftwareRayTracingSupported())
266   Возвращает false
270 Если (Lumen::UseHardwareRayTracedSceneLighting(ViewFamily) && Lumen::UseHardwareRayTracedScreenProbeGather(ViewFamily) && Lumen::UseHardwareRayTracedReflections(ViewFamily) && Lumen::UseHardwareRayTracedRadianceCache(ViewFamily) && Lumen::UseHardwareRayTracedTranslucencyVolume(ViewFamily) && Lumen::UseHardwareRayTracedVisualize(ViewFamily))
277   Возвращает false
280 Возвращает true
```

<a id="sym-1532866"></a>

## Lumen::GetMeshCardDistanceBin

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 283 · function

```
uint32 Lumen::GetMeshCardDistanceBin(float Distance)
```

AST · строки 283–288

```
285 Объявляет — uint32 OffsetDistance = FMath::Max(1, (int32)(Distance - 1000));
286 Объявляет — uint32 Bin = FMath::Min(FMath::FloorLog2(OffsetDistance), Lumen::NumDistanceBuckets - 1);
287 Возвращает Bin
```

<a id="sym-1532867"></a>

## Lumen::WriteWarnings

Source/Runtime/Renderer/Private/Lumen/Lumen.cpp, строка 290 · function

```
bool Lumen::WriteWarnings(const FScene * Scene,const FEngineShowFlags & ShowFlags,const TArray<FViewInfo> & Views,FScreenMessageWriter * Writer)
```

AST · строки 290–359

```
292 Объявляет — bool bEnabledButHasNoDataForTracing = false;
293 Объявляет — bool bEnabledButDisabledForTheProject = false;
294 Объявляет — bool bVisualizeButDisabled = false;
296 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
298   Объявляет — const FViewInfo& View = Views[ViewIndex];
300   Записывает в bEnabledButHasNoDataForTracing значение bEnabledButHasNoDataForTracing || (!ShouldRenderLumenDiffuseGI(Scene, View) && ShouldRenderLumenDiffuseGI(Scene, View, /*bSkipTracingDataCheck*/ true)) || (!ShouldRenderLumenReflections(View) && ShouldRenderLumenReflections(View, /*bSkipTracingDataCheck*/ true))
304   Записывает в bEnabledButDisabledForTheProject значение bEnabledButDisabledForTheProject || (!ShouldRenderLumenDiffuseGI(Scene, View) && ShouldRenderLumenDiffuseGI(Scene, View, /*bSkipTracingDataCheck*/ false, /*bSkipProjectCheck*/ true)) || (!ShouldRenderLumenReflections(View) && ShouldRenderLumenReflections(View, /*bSkipTracingDataCheck*/ false, /*bSkipProjectCheck*/ true))
308   Записывает в bVisualizeButDisabled значение ShouldVisualizeScene(ShowFlags) && !(ShouldRenderLumenDiffuseGI(Scene, View) || ShouldRenderLumenReflections(View))
311 Объявляет — bool bSurfaceCacheAtlasOversubscribed = false;
312 Объявляет — int32 PhysicalAtlasTexels = 0;
313 Объявляет — int32 DesiredAtlasTexels = 0;
315 Если (Views.Num() > 0)
317   Объявляет — const FLumenSceneData* LumenSceneData = Scene->GetLumenSceneData(Views[0]);
319   Если (LumenSceneData)
321     Объявляет — const FIntPoint PhysicalAtlasSize = LumenSceneData->GetPhysicalAtlasSize();
323     Записывает в PhysicalAtlasTexels значение PhysicalAtlasSize.X * PhysicalAtlasSize.Y
324     Записывает в DesiredAtlasTexels значение LumenSceneData->NumDesiredSurfaceCacheTexels
325     Записывает в bSurfaceCacheAtlasOversubscribed значение DesiredAtlasTexels > PhysicalAtlasTexels
329 Если (Writer)
331   Если (bEnabledButHasNoDataForTracing)
333     Объявляет — static const FText Message = NSLOCTEXT("Renderer", "LumenCantDisplay", "Lumen is enabled, but has no ray tracing data and won't operate correctly.\nEither configure Lumen to use software distance field ray tracing and enable 'Generate Mesh Distancefields' in project settings\nor configure Lumen to use Hardware Ray Tracing and enable 'Support Hardware Ray Tracing' in project settings.");
334     Вызывает Writer->DrawLine(Message)
337   Если (bEnabledButDisabledForTheProject)
339     Объявляет — static const FText Message = NSLOCTEXT("Renderer", "LumenDisabledForProject", "Lumen is enabled but cannot render, because the project has Lumen disabled in an ini (r.Lumen.Supported = 0)");
340     Вызывает Writer->DrawLine(Message)
343   Если (bVisualizeButDisabled)
345     Объявляет — static const FText Message = NSLOCTEXT("Renderer", "LumenCantVisualize", "Lumen visualization is enabled but cannot render, because Lumen is disabled.");
346     Вызывает Writer->DrawLine(Message)
349   Если (bSurfaceCacheAtlasOversubscribed)
351     Объявляет — const float OverSubscribePercent = float(DesiredAtlasTexels - PhysicalAtlasTexels) / PhysicalAtlasTexels * 100.0f;
352     Объявляет — const FString OverSubscribePercentStr = FString::Printf(TEXT("%.2f"), OverSubscribePercent);
353     Объявляет — const FText Message = FText::Format(NSLOCTEXT("Renderer", "LumenAtlasFull", "Lumen surface cache atlas oversubscribed by {0}%. Consider increasing r.LumenScene.SurfaceCache.AtlasSize."), FText::FromString(OverSubscribePercentStr));
354     Вызывает Writer->DrawLine(Message)
358 Возвращает bEnabledButHasNoDataForTracing || bEnabledButDisabledForTheProject || bVisualizeButDisabled || bSurfaceCacheAtlasOversubscribed
```

<a id="sym-1532868"></a>

## ShouldRenderLumenDiffuseGI

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 20 · prototype

```
bool ShouldRenderLumenDiffuseGI(const FScene * Scene,const FSceneView & View,bool bSkipTracingDataCheck=false,bool bSkipProjectCheck=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 304](symbols-1533.md#sym-1532949)

<a id="sym-1532869"></a>

## ShouldRenderLumenReflections

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 21 · prototype

```
bool ShouldRenderLumenReflections(const FSceneView & View,bool bSkipTracingDataCheck=false,bool bSkipProjectCheck=false,bool bIncludeStandalone=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1532870"></a>

## ShouldRenderLumenReflectionsWater

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 22 · prototype

```
bool ShouldRenderLumenReflectionsWater(const FViewInfo & View,bool bSkipTracingDataCheck=false,bool bSkipProjectCheck=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1532871"></a>

## ShouldRenderLumenDirectLighting

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 23 · prototype

```
bool ShouldRenderLumenDirectLighting(const FScene * Scene,const FSceneView & View)
```

Реализация для этой записи пока не установлена.

<a id="sym-1532872"></a>

## ShouldRenderAOWithLumenGI

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 24 · prototype

```
bool ShouldRenderAOWithLumenGI()
```

Реализация для этой записи пока не установлена.

<a id="sym-1532873"></a>

## ShouldUseStereoLumenOptimizations

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 25 · prototype

```
bool ShouldUseStereoLumenOptimizations()
```

Реализация для этой записи пока не установлена.

<a id="sym-1532874"></a>

## BoxSurfaceArea

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 30 · function

```
double BoxSurfaceArea(FVector Extent)
```

AST · строки 30–33

```
32 Возвращает 2.0 * (Extent.X * Extent.Y + Extent.Y * Extent.Z + Extent.Z * Extent.X)
```

<a id="sym-1532875"></a>

## Lumen::GetFinalGatherMethod

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 67 · prototype

```
ELumenFinalGatherMethod Lumen::GetFinalGatherMethod(const FSceneViewFamily & ViewFamily,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532858)

<a id="sym-1532876"></a>

## Lumen::UseIrradianceFieldGather

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 68 · prototype

```
bool Lumen::UseIrradianceFieldGather()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532859)

<a id="sym-1532877"></a>

## Lumen::DebugResetSurfaceCache

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 70 · prototype

```
void Lumen::DebugResetSurfaceCache()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534133)

<a id="sym-1532878"></a>

## Lumen::GetMaxTraceDistance

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 72 · prototype

```
float Lumen::GetMaxTraceDistance(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532945)

<a id="sym-1532879"></a>

## Lumen::IsLumenFeatureAllowedForView

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 73 · prototype

```
bool Lumen::IsLumenFeatureAllowedForView(const FScene * Scene,const FSceneView & View,bool bSkipTracingDataCheck=false,bool bSkipProjectCheck=false)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532864)

<a id="sym-1532880"></a>

## Lumen::ShouldVisualizeScene

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 74 · prototype

```
bool Lumen::ShouldVisualizeScene(const FEngineShowFlags & ShowFlags)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534663)

<a id="sym-1532881"></a>

## Lumen::ShouldVisualizeHardwareRayTracing

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 75 · prototype

```
bool Lumen::ShouldVisualizeHardwareRayTracing(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534709)

<a id="sym-1532882"></a>

## Lumen::ShouldHandleSkyLight

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 76 · prototype

```
bool Lumen::ShouldHandleSkyLight(const FScene * Scene,const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532861)

<a id="sym-1532883"></a>

## Lumen::ShouldUpdateLumenSceneViewOrigin

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 78 · prototype

```
bool Lumen::ShouldUpdateLumenSceneViewOrigin()
```

[Разбор связанной реализации](symbols-1534.md#sym-1533585)

<a id="sym-1532884"></a>

## Lumen::GetLumenSceneViewOrigin

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 79 · prototype

```
FVector Lumen::GetLumenSceneViewOrigin(const FViewInfo & View,int32 ClipmapIndex)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533586)

<a id="sym-1532885"></a>

## Lumen::GetGlobalDFResolution

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 82 · prototype

```
int32 Lumen::GetGlobalDFResolution()
```

[Разбор связанной реализации](symbols-1534.md#sym-1533582)

Комментарий исходника

```
Global Distance Field
```

<a id="sym-1532886"></a>

## Lumen::GetGlobalDFClipmapExtent

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 83 · prototype

```
float Lumen::GetGlobalDFClipmapExtent(int32 ClipmapIndex)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533583)

<a id="sym-1532887"></a>

## Lumen::GetNumGlobalDFClipmaps

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 84 · prototype

```
int32 Lumen::GetNumGlobalDFClipmaps(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533584)

<a id="sym-1532888"></a>

## Lumen::UseAsyncCompute

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 87 · prototype

```
bool Lumen::UseAsyncCompute(const FViewFamilyInfo & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532848)

Комментарий исходника

```
Features
```

<a id="sym-1532889"></a>

## Lumen::UseWaveOps

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 88 · prototype

```
bool Lumen::UseWaveOps(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532849)

<a id="sym-1532890"></a>

## Lumen::UseThreadGroupSize32

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 89 · prototype

```
bool Lumen::UseThreadGroupSize32()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532850)

<a id="sym-1532891"></a>

## Lumen::GetLightingDataFormat

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 90 · prototype

```
EPixelFormat Lumen::GetLightingDataFormat()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532851)

<a id="sym-1532892"></a>

## Lumen::GetLightingQuantizationError

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 91 · prototype

```
FVector3f Lumen::GetLightingQuantizationError()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532852)

<a id="sym-1532893"></a>

## Lumen::GetCachedLightingPreExposure

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 92 · prototype

```
float Lumen::GetCachedLightingPreExposure()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532853)

<a id="sym-1532894"></a>

## Lumen::IsSurfaceCacheFrozen

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 95 · prototype

```
bool Lumen::IsSurfaceCacheFrozen()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534134)

Комментарий исходника

```
Surface cache
```

<a id="sym-1532895"></a>

## Lumen::IsSurfaceCacheUpdateFrameFrozen

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 96 · prototype

```
bool Lumen::IsSurfaceCacheUpdateFrameFrozen()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534135)

<a id="sym-1532896"></a>

## Lumen::IsSoftwareRayTracingSupported

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 99 · prototype

```
bool Lumen::IsSoftwareRayTracingSupported()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532863)

Комментарий исходника

```
Software ray tracing
```

<a id="sym-1532897"></a>

## Lumen::UseMeshSDFTracing

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 100 · prototype

```
bool Lumen::UseMeshSDFTracing(const FEngineShowFlags & EngineShowFlags)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532941)

<a id="sym-1532898"></a>

## Lumen::UseGlobalSDFTracing

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 101 · prototype

```
bool Lumen::UseGlobalSDFTracing(const FEngineShowFlags & EngineShowFlags)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532942)

<a id="sym-1532899"></a>

## Lumen::UseGlobalSDFSimpleCoverageBasedExpand

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 102 · prototype

```
bool Lumen::UseGlobalSDFSimpleCoverageBasedExpand()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532943)

<a id="sym-1532900"></a>

## Lumen::UseGlobalSDFObjectGrid

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 103 · prototype

```
bool Lumen::UseGlobalSDFObjectGrid(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532865)

<a id="sym-1532901"></a>

## Lumen::UseHeightfieldTracing

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 104 · prototype

```
bool Lumen::UseHeightfieldTracing(const FSceneViewFamily & ViewFamily,const FLumenSceneData & LumenSceneData)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533033)

<a id="sym-1532902"></a>

## Lumen::UseHeightfieldTracingForVoxelLighting

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 105 · prototype

```
bool Lumen::UseHeightfieldTracingForVoxelLighting(const FLumenSceneData & LumenSceneData)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533032)

<a id="sym-1532903"></a>

## Lumen::GetHeightfieldMaxTracingSteps

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 106 · prototype

```
int32 Lumen::GetHeightfieldMaxTracingSteps()
```

[Разбор связанной реализации](symbols-1534.md#sym-1533034)

<a id="sym-1532904"></a>

## Lumen::IsUsingGlobalSDF

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 107 · prototype

```
bool Lumen::IsUsingGlobalSDF(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532944)

<a id="sym-1532905"></a>

## Lumen::IsUsingDistanceFieldRepresentationBit

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 108 · prototype

```
bool Lumen::IsUsingDistanceFieldRepresentationBit(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532860)

<a id="sym-1532906"></a>

## Lumen::AnyLumenHardwareRayTracingPassEnabled

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 111 · prototype

```
bool Lumen::AnyLumenHardwareRayTracingPassEnabled(const FScene * Scene,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532854)

Комментарий исходника

```
Hardware ray tracing
```

<a id="sym-1532907"></a>

## Lumen::AnyLumenHardwareInlineRayTracingPassEnabled

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 112 · prototype

```
bool Lumen::AnyLumenHardwareInlineRayTracingPassEnabled(const FScene * Scene,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532855)

<a id="sym-1532908"></a>

## Lumen::UseHardwareRayTracing

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 113 · prototype

```
bool Lumen::UseHardwareRayTracing(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532959)

<a id="sym-1532909"></a>

## Lumen::UseHardwareRayTracedSceneLighting

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 114 · prototype

```
bool Lumen::UseHardwareRayTracedSceneLighting(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534063)

<a id="sym-1532910"></a>

## Lumen::UseHardwareRayTracedDirectLighting

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 115 · prototype

```
bool Lumen::UseHardwareRayTracedDirectLighting(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533966)

<a id="sym-1532911"></a>

## Lumen::UseHardwareRayTracedReflections

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 116 · prototype

```
bool Lumen::UseHardwareRayTracedReflections(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533420)

<a id="sym-1532912"></a>

## Lumen::UseReSTIRGather

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 117 · prototype

```
bool Lumen::UseReSTIRGather(const FSceneViewFamily & ViewFamily,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533390)

<a id="sym-1532913"></a>

## Lumen::UseHardwareRayTracedScreenProbeGather

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 118 · prototype

```
bool Lumen::UseHardwareRayTracedScreenProbeGather(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534342)

<a id="sym-1532914"></a>

## Lumen::UseHardwareRayTracedShortRangeAO

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 119 · prototype

```
bool Lumen::UseHardwareRayTracedShortRangeAO(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534424)

<a id="sym-1532915"></a>

## Lumen::UseHardwareRayTracedRadianceCache

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 120 · prototype

```
bool Lumen::UseHardwareRayTracedRadianceCache(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533298)

<a id="sym-1532916"></a>

## Lumen::UseHardwareRayTracedRadiosity

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 121 · prototype

```
bool Lumen::UseHardwareRayTracedRadiosity(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533333)

<a id="sym-1532917"></a>

## Lumen::UseHardwareRayTracedVisualize

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 122 · prototype

```
bool Lumen::UseHardwareRayTracedVisualize(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534708)

<a id="sym-1532918"></a>

## Lumen::IsUsingRayTracingLightingGrid

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 123 · prototype

```
bool Lumen::IsUsingRayTracingLightingGrid(const FSceneViewFamily & ViewFamily,const FViewInfo & View,EDiffuseIndirectMethod DiffuseIndirectMethod)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532963)

<a id="sym-1532919"></a>

## Lumen::ShouldRenderRadiosityHardwareRayTracing

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 125 · prototype

```
bool Lumen::ShouldRenderRadiosityHardwareRayTracing(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533334)

<a id="sym-1532920"></a>

## Lumen::ShouldVisualizeHardwareRayTracing

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 126 · prototype

```
bool Lumen::ShouldVisualizeHardwareRayTracing(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534709)

<a id="sym-1532921"></a>

## Lumen::ShouldPrecachePSOs

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 128 · prototype

```
bool Lumen::ShouldPrecachePSOs(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532946)

<a id="sym-1532922"></a>

## Lumen::UseHardwareInlineRayTracing

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 130 · prototype

```
bool Lumen::UseHardwareInlineRayTracing(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532972)

<a id="sym-1532923"></a>

## Lumen::IsHardwareRayTracedHitLightingSupported

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 131 · prototype

```
bool Lumen::IsHardwareRayTracedHitLightingSupported()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532973)

<a id="sym-1532924"></a>

## Lumen::GetHardwareRayTracingPullbackBias

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 140 · prototype

```
float Lumen::GetHardwareRayTracingPullbackBias()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532984)

<a id="sym-1532925"></a>

## Lumen::UseFarField

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 142 · prototype

```
bool Lumen::UseFarField(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533576)

<a id="sym-1532926"></a>

## Lumen::UseFarFieldOcclusionOnly

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 143 · prototype

```
bool Lumen::UseFarFieldOcclusionOnly()
```

[Разбор связанной реализации](symbols-1534.md#sym-1533577)

<a id="sym-1532927"></a>

## Lumen::GetFarFieldMaxTraceDistance

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 144 · prototype

```
float Lumen::GetFarFieldMaxTraceDistance()
```

[Разбор связанной реализации](symbols-1534.md#sym-1533578)

<a id="sym-1532928"></a>

## Lumen::GetNearFieldMaxTraceDistanceDitherScale

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 145 · prototype

```
float Lumen::GetNearFieldMaxTraceDistanceDitherScale(bool bUseFarField)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533579)

<a id="sym-1532929"></a>

## Lumen::GetNearFieldSceneRadius

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 146 · prototype

```
float Lumen::GetNearFieldSceneRadius(const FViewInfo & View,bool bUseFarField)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533580)

<a id="sym-1532930"></a>

## Lumen::GetMeshCardDistanceBin

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 148 · prototype

```
uint32 Lumen::GetMeshCardDistanceBin(float Distance)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532866)

<a id="sym-1532931"></a>

## Lumen::GetHeightfieldReceiverBias

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 150 · prototype

```
float Lumen::GetHeightfieldReceiverBias()
```

[Разбор связанной реализации](symbols-1534.md#sym-1533035)

<a id="sym-1532932"></a>

## Lumen::Shutdown

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 151 · prototype

```
void Lumen::Shutdown()
```

[Разбор связанной реализации](symbols-1534.md#sym-1533551)

<a id="sym-1532933"></a>

## Lumen::WriteWarnings

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 153 · prototype

```
bool Lumen::WriteWarnings(const FScene * Scene,const FEngineShowFlags & ShowFlags,const TArray<FViewInfo> & Views,FScreenMessageWriter * Writer)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532867)

<a id="sym-1532934"></a>

## Lumen::SupportsMultipleClosureEvaluation

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 155 · prototype

```
bool Lumen::SupportsMultipleClosureEvaluation(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532856)

<a id="sym-1532935"></a>

## Lumen::SupportsMultipleClosureEvaluation

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 156 · prototype

```
bool Lumen::SupportsMultipleClosureEvaluation(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532857)

<a id="sym-1532936"></a>

## LLM_DECLARE_TAG

Source/Runtime/Renderer/Private/Lumen/Lumen.h, строка 161 · prototype

```
LLM_DECLARE_TAG(Lumen)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-1532937"></a>

## FLumenGatherCvarState::FLumenGatherCvarState

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 21 · function

```
FLumenGatherCvarState::FLumenGatherCvarState()
```

AST · строки 21–28

```
23 Записывает в TraceMeshSDFs значение 1
24 Записывает в MeshSDFTraceDistance значение 180.0f
25 Записывает в SurfaceBias значение 5.0f
26 Записывает в VoxelTracingMode значение 0
27 Записывает в DirectLighting значение 0
```

<a id="sym-1532938"></a>

## __anond1dcf6620102

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 35 · function

```
__anond1dcf6620102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — []
36 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1532939"></a>

## LumenDiffuseIndirect::IsAllowed

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 183 · function

```
bool LumenDiffuseIndirect::IsAllowed()
```

AST · строки 183–186

```
185 Возвращает CVarLumenGlobalIllumination.GetValueOnAnyThread() != 0
```

<a id="sym-1532940"></a>

## LumenDiffuseIndirect::UseAsyncCompute

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 188 · function

```
bool LumenDiffuseIndirect::UseAsyncCompute(const FViewFamilyInfo & ViewFamily,EDiffuseIndirectMethod DiffuseIndirectMethod)
```

AST · строки 188–203

```
191 Если (!GRHIGlobals.RayTracing.SupportsAsyncRayTraceDispatch && Lumen::UseHardwareRayTracing(ViewFamily))
193   Вызывает check(ViewFamily.Views.Num() > 0 && ViewFamily.Views[0]->bIsViewInfo)
194   Объявляет — const FViewInfo& View = *(const FViewInfo*)ViewFamily.Views[0];
196   Если (LumenScreenProbeGather::UseHitLighting(View, DiffuseIndirectMethod) || LumenRadianceCache::UseHitLighting(View, DiffuseIndirectMethod))
198     Возвращает false
202 Возвращает Lumen::UseAsyncCompute(ViewFamily) && CVarLumenDiffuseIndirectAsyncCompute.GetValueOnRenderThread() != 0
```

<a id="sym-1532941"></a>

## Lumen::UseMeshSDFTracing

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 205 · function

```
bool Lumen::UseMeshSDFTracing(const FEngineShowFlags & EngineShowFlags)
```

AST · строки 205–210

```
207 Возвращает GLumenTraceMeshSDFs != 0 && GLumenAllowTracingMeshSDFs != 0 && EngineShowFlags.LumenDetailTraces
```

<a id="sym-1532942"></a>

## Lumen::UseGlobalSDFTracing

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 212 · function

```
bool Lumen::UseGlobalSDFTracing(const FEngineShowFlags & EngineShowFlags)
```

AST · строки 212–215

```
214 Возвращает EngineShowFlags.LumenGlobalTraces
```

<a id="sym-1532943"></a>

## Lumen::UseGlobalSDFSimpleCoverageBasedExpand

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 217 · function

```
bool Lumen::UseGlobalSDFSimpleCoverageBasedExpand()
```

Результат определяет оператор != для левого операнда GLumenSceneGlobalSDFSimpleCoverageBasedExpand и правого операнда 0.

AST · строки 217–220

```
219 Возвращает GLumenSceneGlobalSDFSimpleCoverageBasedExpand != 0
```

<a id="sym-1532944"></a>

## Lumen::IsUsingGlobalSDF

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 222 · function

```
bool Lumen::IsUsingGlobalSDF(const FSceneViewFamily & ViewFamily)
```

AST · строки 222–226

```
224 Возвращает UseGlobalSDFTracing(ViewFamily.EngineShowFlags) && !UseHardwareRayTracing(ViewFamily)
```

<a id="sym-1532945"></a>

## Lumen::GetMaxTraceDistance

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 228 · function

```
float Lumen::GetMaxTraceDistance(const FViewInfo & View)
```

Возвращает результат FMath::Clamp с аргументами View.FinalPostProcessSettings.LumenMaxTraceDistance * GLumenTraceDistanceScale, .01f, Lumen::MaxTraceDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FMath::Clamp(View.FinalPostProcessSettings.LumenMaxTraceDistance * GLumenTraceDistanceScale, .01f, Lumen::MaxTraceDistance)
```

<a id="sym-1532946"></a>

## Lumen::ShouldPrecachePSOs

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 233 · function

```
bool Lumen::ShouldPrecachePSOs(EShaderPlatform Platform)
```

AST · строки 233–236

```
235 Возвращает DoesPlatformSupportLumenGI(Platform) && CVarLumenGlobalIllumination.GetValueOnAnyThread()
```

<a id="sym-1532947"></a>

## FHemisphereDirectionSampleGenerator::GenerateSamples

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 238 · function

```
void FHemisphereDirectionSampleGenerator::GenerateSamples(int32 TargetNumSamples,int32 InPowerOfTwoDivisor,int32 InSeed,bool bInFullSphere,bool bInCosineDistribution)
```

AST · строки 238–288

```
240 Объявляет — int32 NumThetaSteps = FMath::Max(FMath::TruncToInt(FMath::Sqrt(TargetNumSamples / ((float)PI))), 1);
242 Объявляет — int32 NumPhiSteps = FMath::DivideAndRoundDown(TargetNumSamples, NumThetaSteps);
243 Записывает в NumPhiSteps значение FMath::Max(FMath::DivideAndRoundDown(NumPhiSteps, InPowerOfTwoDivisor), 1) * InPowerOfTwoDivisor
245 Если (SampleDirections.Num() != NumThetaSteps * NumPhiSteps || PowerOfTwoDivisor != InPowerOfTwoDivisor || Seed != InSeed || bInFullSphere != bFullSphere)
247   Вызывает SampleDirections.Empty(NumThetaSteps * NumPhiSteps)
248   Объявляет — FRandomStream RandomStream(InSeed);
250   Цикл — for (int32 ThetaIndex = 0; ThetaIndex < NumThetaSteps; ThetaIndex++)
252     Цикл — for (int32 PhiIndex = 0; PhiIndex < NumPhiSteps; PhiIndex++)
254       Объявляет — const float U1 = RandomStream.GetFraction();
255       Объявляет — const float U2 = RandomStream.GetFraction();
257       Объявляет — float Fraction1 = (ThetaIndex + U1) / (float)NumThetaSteps;
259       Если (bInFullSphere)
261         Записывает в Fraction1 значение Fraction1 * 2 - 1
264       Объявляет — const float Fraction2 = (PhiIndex + U2) / (float)NumPhiSteps;
265       Объявляет — const float Phi = 2.0f * (float)PI * Fraction2;
267       Если (bInCosineDistribution)
269         Объявляет — const float CosTheta = FMath::Sqrt(Fraction1);
270         Объявляет — const float SinTheta = FMath::Sqrt(1.0f - CosTheta * CosTheta);
271         Вызывает SampleDirections.Add(FVector4f(FMath::Cos(Phi) * SinTheta, FMath::Sin(Phi) * SinTheta, CosTheta))
273       Иначе
275         Объявляет — const float CosTheta = Fraction1;
276         Объявляет — const float SinTheta = FMath::Sqrt(1.0f - CosTheta * CosTheta);
277         Вызывает SampleDirections.Add(FVector4f(FMath::Cos(Phi) * SinTheta, FMath::Sin(Phi) * SinTheta, CosTheta))
282   Записывает в ConeHalfAngle значение FMath::Acos(1 - 1.0f / (float)SampleDirections.Num())
283   Записывает в Seed значение InSeed
284   Записывает в PowerOfTwoDivisor значение InPowerOfTwoDivisor
285   Записывает в bFullSphere значение bInFullSphere
286   Записывает в bCosineDistribution значение bInCosineDistribution
```

<a id="sym-1532948"></a>

## ShouldRenderLumenDiffuseGI

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 290 · function

```
bool ShouldRenderLumenDiffuseGI(const FScene * Scene,const FSceneView & View,bool bSkipTracingDataCheck,bool bSkipProjectCheck)
```

AST · строки 290–300

```
292 Возвращает Lumen::IsLumenFeatureAllowedForView(Scene, View, bSkipTracingDataCheck, bSkipProjectCheck) && View.FinalPostProcessSettings.DynamicGlobalIlluminationMethod == EDynamicGlobalIlluminationMethod::Lumen && CVarLumenGlobalIllumination.GetValueOnAnyThread() && View.Family->EngineShowFlags.GlobalIllumination && View.Family->EngineShowFlags.LumenGlobalIllumination && !View.Family->EngineShowFlags.PathTracing && !View.Family->EngineShowFlags.RayTracingDebug && (bSkipTracingDataCheck || Lumen::UseHardwareRayTracedScreenProbeGather(*View.Family) || Lumen::IsSoftwareRayTracingSupported())
```

<a id="sym-1532949"></a>

## ShouldRenderLumenDirectLighting

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 302 · function

```
bool ShouldRenderLumenDirectLighting(const FScene * Scene,const FSceneView & View)
```

AST · строки 302–307

```
304 Возвращает ShouldRenderLumenDiffuseGI(Scene, View) && GLumenGatherCvars.DirectLighting && !Lumen::UseIrradianceFieldGather()
```

<a id="sym-1532950"></a>

## ShouldRenderAOWithLumenGI

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 309 · function

```
bool ShouldRenderAOWithLumenGI()
```

AST · строки 309–313

```
311 Объявляет — extern int32 GLumenShortRangeAmbientOcclusion;
312 Возвращает GLumenDiffuseIndirectApplySSAO != 0 && GLumenShortRangeAmbientOcclusion == 0
```

<a id="sym-1532951"></a>

## ShouldUseStereoLumenOptimizations

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 315 · function

```
bool ShouldUseStereoLumenOptimizations()
```

Результат определяет оператор != для левого операнда GLumenShouldUseStereoOptimizations и правого операнда 0.

AST · строки 315–318

```
317 Возвращает GLumenShouldUseStereoOptimizations != 0
```

<a id="sym-1532952"></a>

## SetupLumenDiffuseTracingParameters

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 320 · function

```
void SetupLumenDiffuseTracingParameters(float MaxTraceDistance,float OrthoMaxDimension,FLumenIndirectTracingParameters & OutParameters)
```

AST · строки 320–347

```
322 Записывает в OutParameters.StepFactor значение FMath::Clamp(GDiffuseTraceStepFactor, .1f, 10.0f)
324 Записывает в OutParameters.MinSampleRadius значение FMath::Clamp(GLumenDiffuseMinSampleRadius, .01f, 100.0f)
325 Записывает в OutParameters.MinTraceDistance значение FMath::Clamp(GLumenDiffuseMinTraceDistance, .01f, 1000.0f)
326 Записывает в OutParameters.MaxTraceDistance значение MaxTraceDistance
327 Если (OrthoMaxDimension != 0.0f && CVarOrthoOverrideMeshDFTraceDistances.GetValueOnAnyThread())
329   Объявляет — float TraceSDFDistance = FMath::Clamp(OrthoMaxDimension, OutParameters.MinTraceDistance, OutParameters.MaxTraceDistance);
330   Записывает в OutParameters.MaxMeshSDFTraceDistance значение TraceSDFDistance
331   Записывает в OutParameters.CardTraceEndDistanceFromCamera значение FMath::Max(GDiffuseCardTraceEndDistanceFromCamera, TraceSDFDistance)
333 Иначе
335   Записывает в OutParameters.MaxMeshSDFTraceDistance значение FMath::Clamp(GLumenGatherCvars.MeshSDFTraceDistance, OutParameters.MinTraceDistance, OutParameters.MaxTraceDistance)
336   Записывает в OutParameters.CardTraceEndDistanceFromCamera значение GDiffuseCardTraceEndDistanceFromCamera
339 Записывает в OutParameters.SurfaceBias значение FMath::Clamp(GLumenGatherCvars.SurfaceBias, .01f, 100.0f)
340 Записывает в OutParameters.CardInterpolateInfluenceRadius значение FMath::Clamp(GLumenDiffuseCardInterpolateInfluenceRadius, .01f, 1000.0f)
341 Записывает в OutParameters.HeightfieldMaxTracingSteps значение Lumen::GetHeightfieldMaxTracingSteps()
343 Записывает в OutParameters.DiffuseConeHalfAngle значение 0.1f
344 Записывает в OutParameters.TanDiffuseConeHalfAngle значение FMath::Tan(OutParameters.DiffuseConeHalfAngle)
345 Записывает в OutParameters.SpecularFromDiffuseRoughnessStart значение 0.0f
346 Записывает в OutParameters.SpecularFromDiffuseRoughnessEnd значение 0.0f
```

<a id="sym-1532953"></a>

## SetupLumenDiffuseTracingParametersForProbe

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 349 · function

```
void SetupLumenDiffuseTracingParametersForProbe(float MaxTraceDistance,float OrthoMaxDimension,FLumenIndirectTracingParameters & OutParameters,float DiffuseConeHalfAngle)
```

AST · строки 349–362

```
351 Вызывает SetupLumenDiffuseTracingParameters(MaxTraceDistance, OrthoMaxDimension, OutParameters)
354 Записывает в OutParameters.SurfaceBias значение 0.0f
355 Записывает в OutParameters.MinTraceDistance значение FMath::Clamp(FMath::Max(GLumenGatherCvars.SurfaceBias, GLumenDiffuseMinTraceDistance), .01f, 1000.0f)
357 Если (DiffuseConeHalfAngle >= 0.0f)
359   Записывает в OutParameters.DiffuseConeHalfAngle значение DiffuseConeHalfAngle
360   Записывает в OutParameters.TanDiffuseConeHalfAngle значение FMath::Tan(DiffuseConeHalfAngle)
```

<a id="sym-1532954"></a>

## SetupLumenDiffuseTracingParameters

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 364 · function

```
void SetupLumenDiffuseTracingParameters(const FViewInfo & View,FLumenIndirectTracingParameters & OutParameters)
```

AST · строки 364–367

```
366 Вызывает SetupLumenDiffuseTracingParameters(Lumen::GetMaxTraceDistance(View), View.ViewMatrices.GetOrthoDimensions().GetMax(), OutParameters)
```

<a id="sym-1532955"></a>

## SetupLumenDiffuseTracingParametersForProbe

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 369 · function

```
void SetupLumenDiffuseTracingParametersForProbe(const FViewInfo & View,FLumenIndirectTracingParameters & OutParameters,float DiffuseConeHalfAngle)
```

AST · строки 369–372

```
371 Вызывает SetupLumenDiffuseTracingParametersForProbe(Lumen::GetMaxTraceDistance(View), View.ViewMatrices.GetOrthoDimensions().GetMax(), OutParameters, DiffuseConeHalfAngle)
```

<a id="sym-1532956"></a>

## GetCardGridZParams

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 374 · function

```
void GetCardGridZParams(float InNearPlane,float InFarPlane,FVector & OutZParams,int32 & OutGridSizeZ)
```

AST · строки 374–380

```
376 Объявляет — float NearPlane = FMath::Min(InFarPlane, InNearPlane);
377 Объявляет — float FarPlane = FMath::Max(InFarPlane, InNearPlane);
378 Записывает в OutGridSizeZ значение FMath::Max(FMath::TruncToInt(FMath::Log2((FarPlane - NearPlane) * GCardGridDistributionLogZScale) * GCardGridDistributionZScale), 0) + 1
379 Записывает в OutZParams значение FVector(GCardGridDistributionLogZScale, GCardGridDistributionLogZOffset, GCardGridDistributionZScale)
```

<a id="sym-1532957"></a>

## CullForCardTracing

Source/Runtime/Renderer/Private/Lumen/LumenDiffuseIndirect.cpp, строка 382 · function

```
void CullForCardTracing(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const FLumenSceneFrameTemporaries & FrameTemporaries,const FLumenIndirectTracingParameters & IndirectTracingParameters,FLumenMeshSDFGridParameters & MeshSDFGridParameters,ERDGPassFlags ComputePassFlags)
```

AST · строки 382–416

```
391 Вызывает LLM_SCOPE_BYTAG(Lumen)
393 Объявляет — FVector ZParams;
394 Объявляет — int32 CardGridSizeZ;
395 Вызывает GetCardGridZParams(View.NearClippingDistance, IndirectTracingParameters.CardTraceEndDistanceFromCamera, ZParams, CardGridSizeZ)
397 Записывает в MeshSDFGridParameters.CardGridPixelSizeShift значение FMath::FloorLog2(GCardFroxelGridPixelSize)
398 Записывает в MeshSDFGridParameters.CardGridZParams значение (FVector3f)ZParams
400 Объявляет — const FIntPoint CardGridSizeXY = FIntPoint::DivideAndRoundUp(View.ViewRect.Size(), GCardFroxelGridPixelSize);
401 Объявляет — const FIntVector CullGridSize(CardGridSizeXY.X, CardGridSizeXY.Y, CardGridSizeZ);
402 Записывает в MeshSDFGridParameters.CullGridSize значение CullGridSize
404 Вызывает CullMeshObjectsToViewGrid( View, Scene, FrameTemporaries, IndirectTracingParameters.MaxMeshSDFTraceDistance, IndirectTracingParameters.CardTraceEndDistanceFromCamera, GCardFroxelGridPixelSize, CardGridSizeZ, ZParams, GraphBuilder, MeshSDFGridParameters, ComputePassFlags)
```

<a id="sym-1532958"></a>

## __anon7ba3bfd50102

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 24 · function

```
__anon7ba3bfd50102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — []
26 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1532959"></a>

## Lumen::UseHardwareRayTracing

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 174 · function

```
bool Lumen::UseHardwareRayTracing(const FSceneViewFamily & ViewFamily)
```

AST · строки 174–184

```
176 Ветка препроцессора — #if RHI_RAYTRACING
177   Возвращает IsRayTracingEnabled(ViewFamily.GetShaderPlatform()) && (LumenHardwareRayTracing::IsInlineSupported() || LumenHardwareRayTracing::IsRayGenSupported()) && CVarLumenUseHardwareRayTracing.GetValueOnAnyThread() != 0 && ViewFamily.Views[0]->IsRayTracingAllowedForView()
181   Ветка препроцессора — #else
182     Возвращает false
```

<a id="sym-1532960"></a>

## LumenHardwareRayTracing::IsInlineSupported

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 186 · function

```
bool LumenHardwareRayTracing::IsInlineSupported()
```

AST · строки 186–189

```
188 Возвращает GRHISupportsInlineRayTracing
```

<a id="sym-1532961"></a>

## LumenHardwareRayTracing::IsRayGenSupported

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 191 · function

```
bool LumenHardwareRayTracing::IsRayGenSupported()
```

AST · строки 191–195

```
194 Возвращает GRHISupportsRayTracingShaders && GRHISupportsRayTracingDispatchIndirect
```

<a id="sym-1532962"></a>

## LumenHardwareRayTracing::GetAvoidSelfIntersectionsMode

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 197 · function

```
LumenHardwareRayTracing::EAvoidSelfIntersectionsMode LumenHardwareRayTracing::GetAvoidSelfIntersectionsMode()
```

AST · строки 197–209

```
199 Объявляет — int32 Mode = CVarLumenRadiosityHardwareRayTracingAvoidSelfIntersections.GetValueOnAnyThread();
201 Если (Mode == 3)
203   Возвращает GRHIGlobals.RayTracing.SupportsInlinedCallbacks ? LumenHardwareRayTracing::EAvoidSelfIntersectionsMode::AHS : LumenHardwareRayTracing::EAvoidSelfIntersectionsMode::Retrace
205 Иначе
207   Возвращает (LumenHardwareRayTracing::EAvoidSelfIntersectionsMode)FMath::Clamp(Mode, 0, (uint32)LumenHardwareRayTracing::EAvoidSelfIntersectionsMode::MAX - 1)
```

<a id="sym-1532963"></a>

## Lumen::IsUsingRayTracingLightingGrid

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 211 · function

```
bool Lumen::IsUsingRayTracingLightingGrid(const FSceneViewFamily & ViewFamily,const FViewInfo & View,EDiffuseIndirectMethod DiffuseIndirectMethod)
```

AST · строки 211–224

```
213 Если (UseHardwareRayTracing(ViewFamily) && (LumenReflections::UseHitLighting(View, DiffuseIndirectMethod) || LumenVisualize::UseHitLighting(View, DiffuseIndirectMethod) || LumenScreenProbeGather::UseHitLighting(View, DiffuseIndirectMethod) || LumenRadianceCache::UseHitLighting(View, DiffuseIndirectMethod) || RayTracedTranslucency::IsEnabled(View)))
220   Возвращает true
223 Возвращает false
```

<a id="sym-1532964"></a>

## LumenHardwareRayTracing::SetRayTracingSceneOptions

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 226 · function

```
void LumenHardwareRayTracing::SetRayTracingSceneOptions(const FViewInfo & View,EDiffuseIndirectMethod DiffuseIndirectMethod,EReflectionsMethod ReflectionsMethod,RayTracing::FSceneOptions & SceneOptions)
```

AST · строки 226–239

```
228 Если (ReflectionsMethod == EReflectionsMethod::Lumen && LumenReflections::UseHitLighting(View, DiffuseIndirectMethod) && LumenReflections::UseTranslucentRayTracing(View))
232   Записывает в SceneOptions.bTranslucentGeometry значение true
235 Если (RayTracedTranslucency::IsEnabled(View))
237   Записывает в SceneOptions.bTranslucentGeometry значение true
```

<a id="sym-1532965"></a>

## LumenHardwareRayTracing::GetHitLightingMode

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 241 · function

```
LumenHardwareRayTracing::EHitLightingMode LumenHardwareRayTracing::GetHitLightingMode(const FViewInfo & View,EDiffuseIndirectMethod DiffuseIndirectMethod)
```

AST · строки 241–277

```
243 Ветка препроцессора — #if RHI_RAYTRACING
244   Если (!LumenHardwareRayTracing::IsRayGenSupported())
246     Возвращает LumenHardwareRayTracing::EHitLightingMode::SurfaceCache
249   Если (DiffuseIndirectMethod != EDiffuseIndirectMethod::Lumen)
252     Возвращает LumenHardwareRayTracing::EHitLightingMode::HitLightingForReflections
255   Объявляет — int32 LightingModeInt = CVarLumenHardwareRayTracingLightingMode.GetValueOnAnyThread();
258   Если (View.FinalPostProcessSettings.LumenRayLightingMode == ELumenRayLightingModeOverride::SurfaceCache || !Lumen::IsHardwareRayTracedHitLightingSupported())
261     Записывает в LightingModeInt значение static_cast<int32>(LumenHardwareRayTracing::EHitLightingMode::SurfaceCache)
263   Иначе
263     Если (View.FinalPostProcessSettings.LumenRayLightingMode == ELumenRayLightingModeOverride::HitLightingForReflections)
265       Записывает в LightingModeInt значение static_cast<int32>(LumenHardwareRayTracing::EHitLightingMode::HitLightingForReflections)
267     Иначе
267       Если (View.FinalPostProcessSettings.LumenRayLightingMode == ELumenRayLightingModeOverride::HitLighting)
269         Записывает в LightingModeInt значение static_cast<int32>(LumenHardwareRayTracing::EHitLightingMode::HitLighting)
272   Записывает в LightingModeInt значение FMath::Clamp<int32>(LightingModeInt, 0, (int32)LumenHardwareRayTracing::EHitLightingMode::MAX - 1)
273   Возвращает static_cast<LumenHardwareRayTracing::EHitLightingMode>(LightingModeInt)
274   Ветка препроцессора — #else
275     Возвращает LumenHardwareRayTracing::EHitLightingMode::SurfaceCache
```

<a id="sym-1532966"></a>

## LumenHardwareRayTracing::GetHitLightingShadowMode

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 279 · function

```
uint32 LumenHardwareRayTracing::GetHitLightingShadowMode()
```

AST · строки 279–282

```
281 Возвращает FMath::Clamp(CVarLumenHardwareRayTracingHitLightingShadowMode.GetValueOnRenderThread(), RAY_TRACING_SHADOWS_TYPE_OFF, RAY_TRACING_SHADOWS_TYPE_SOFT)
```

<a id="sym-1532967"></a>

## LumenHardwareRayTracing::GetHitLightingShadowTranslucencyMode

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 284 · function

```
uint32 LumenHardwareRayTracing::GetHitLightingShadowTranslucencyMode()
```

AST · строки 284–287

```
286 Возвращает FMath::Clamp(CVarLumenHardwareRayTracingHitLightingShadowTranslucencyMode.GetValueOnRenderThread(), RAY_TRACING_SHADOWS_TRANSLUCENCY_TYPE_OPAQUE, RAY_TRACING_SHADOWS_TRANSLUCENCY_TYPE_FRACTIONAL_VISIBILITY)
```

<a id="sym-1532968"></a>

## LumenHardwareRayTracing::UseHitLightingForceOpaque

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 289 · function

```
bool LumenHardwareRayTracing::UseHitLightingForceOpaque()
```

AST · строки 289–292

```
291 Возвращает CVarLumenHardwareRayTracingHitLightingForceOpaque.GetValueOnRenderThread() != 0
```

<a id="sym-1532969"></a>

## LumenHardwareRayTracing::UseHitLightingDirectLighting

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 294 · function

```
bool LumenHardwareRayTracing::UseHitLightingDirectLighting()
```

AST · строки 294–297

```
296 Возвращает CVarLumenHardwareRayTracingHitLightingDirectLighting.GetValueOnRenderThread() != 0
```

<a id="sym-1532970"></a>

## LumenHardwareRayTracing::UseHitLightingSkylight

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 299 · function

```
bool LumenHardwareRayTracing::UseHitLightingSkylight(EDiffuseIndirectMethod DiffuseIndirectMethod)
```

AST · строки 299–308

```
301 Если (CVarLumenHardwareRayTracingHitLightingSkylight.GetValueOnRenderThread() == 2)
304   Возвращает DiffuseIndirectMethod != EDiffuseIndirectMethod::Lumen
307 Возвращает CVarLumenHardwareRayTracingHitLightingSkylight.GetValueOnRenderThread() != 0
```

<a id="sym-1532971"></a>

## LumenHardwareRayTracing::UseReflectionCapturesForHitLighting

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 310 · function

```
bool LumenHardwareRayTracing::UseReflectionCapturesForHitLighting()
```

AST · строки 310–314

```
312 Объявляет — int32 UseReflectionCaptures = CVarLumenHardwareRayTracingHitLightingReflectionCaptures.GetValueOnRenderThread();
313 Возвращает UseReflectionCaptures != 0
```

<a id="sym-1532972"></a>

## Lumen::UseHardwareInlineRayTracing

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 316 · function

```
bool Lumen::UseHardwareInlineRayTracing(const FSceneViewFamily & ViewFamily)
```

AST · строки 316–329

```
318 Ветка препроцессора — #if RHI_RAYTRACING
319   Если (Lumen::UseHardwareRayTracing(ViewFamily) && LumenHardwareRayTracing::IsInlineSupported() // Can't disable inline tracing if RayGen isn't supported && (CVarLumenUseHardwareRayTracingInline.GetValueOnRenderThread() != 0 || !LumenHardwareRayTracing::IsRayGenSupported()))
324     Возвращает true
328 Возвращает false
```

<a id="sym-1532973"></a>

## Lumen::IsHardwareRayTracedHitLightingSupported

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 331 · function

```
bool Lumen::IsHardwareRayTracedHitLightingSupported()
```

AST · строки 331–334

```
333 Возвращает LumenHardwareRayTracing::IsRayGenSupported() && CVarLumenHardwareRayTracingHitLightingAllowed.GetValueOnAnyThread() != 0
```

<a id="sym-1532974"></a>

## LumenHardwareRayTracing::UseShaderExecutionReordering

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 336 · function

```
bool LumenHardwareRayTracing::UseShaderExecutionReordering()
```

AST · строки 336–340

```
339 Возвращает GRHIGlobals.SupportsShaderExecutionReordering && CVarLumenHardwareRayTracingShaderExecutionReordering.GetValueOnAnyThread()
```

<a id="sym-1532975"></a>

## LumenHardwareRayTracing::GetFarFieldBias

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 342 · function

```
float LumenHardwareRayTracing::GetFarFieldBias()
```

AST · строки 342–345

```
344 Возвращает FMath::Max(CVarLumenHardwareRayTracingFarFieldBias.GetValueOnRenderThread(), 0.0f)
```

<a id="sym-1532976"></a>

## FLumenHardwareRayTracingShaderBase::FLumenHardwareRayTracingShaderBase

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 349 · prototype

```
FLumenHardwareRayTracingShaderBase::FLumenHardwareRayTracingShaderBase()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1532977"></a>

## FLumenHardwareRayTracingShaderBase::FLumenHardwareRayTracingShaderBase

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 350 · function

```
FLumenHardwareRayTracingShaderBase::FLumenHardwareRayTracingShaderBase(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 350–353

```
351 Инициализирует — : FGlobalShader(Initializer)
352 Пустое тело функции.
```

<a id="sym-1532978"></a>

## FLumenHardwareRayTracingShaderBase::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 355 · function

```
void FLumenHardwareRayTracingShaderBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,Lumen::ERayTracingShaderDispatchType ShaderDispatchType,Lumen::ESurfaceCacheSampling SurfaceCacheSampling,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 355–371

```
357 Вызывает OutEnvironment.SetDefine(TEXT("SURFACE_CACHE_FEEDBACK"), SurfaceCacheSampling == Lumen::ESurfaceCacheSampling::AlwaysResidentPagesWithoutFeedback ? 0 : 1)
358 Вызывает OutEnvironment.SetDefine(TEXT("SURFACE_CACHE_HIGH_RES_PAGES"), SurfaceCacheSampling == Lumen::ESurfaceCacheSampling::HighResPages ? 1 : 0)
359 Вызывает OutEnvironment.SetDefine(TEXT("LUMEN_HARDWARE_RAYTRACING"), 1)
362 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
365 Объявляет — const bool bInlineRayTracing = ShaderDispatchType == Lumen::ERayTracingShaderDispatchType::Inline;
366 Если (bInlineRayTracing)
368   Вызывает OutEnvironment.SetDefine(TEXT("LUMEN_HARDWARE_INLINE_RAYTRACING"), 1)
369   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_InlineRayTracing)
```

<a id="sym-1532979"></a>

## FLumenHardwareRayTracingShaderBase::ModifyCompilationEnvironmentInternal

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 373 · function

```
void FLumenHardwareRayTracingShaderBase::ModifyCompilationEnvironmentInternal(Lumen::ERayTracingShaderDispatchType ShaderDispatchType,bool UseThreadGroupSize64,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 373–380

```
375 Объявляет — const bool bInlineRayTracing = ShaderDispatchType == Lumen::ERayTracingShaderDispatchType::Inline;
376 Если (bInlineRayTracing && !UseThreadGroupSize64)
378   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_Wave32)
```

<a id="sym-1532980"></a>

## FLumenHardwareRayTracingShaderBase::GetThreadGroupSizeInternal

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 382 · function

```
FIntPoint FLumenHardwareRayTracingShaderBase::GetThreadGroupSizeInternal(Lumen::ERayTracingShaderDispatchType ShaderDispatchType,bool UseThreadGroupSize64)
```

AST · строки 382–392

```
385 Объявляет — const bool bInlineRayTracing = ShaderDispatchType == Lumen::ERayTracingShaderDispatchType::Inline;
386 Если (bInlineRayTracing)
388   Возвращает UseThreadGroupSize64 ? FIntPoint(64, 1) : FIntPoint(32, 1)
391 Возвращает FIntPoint(1, 1)
```

<a id="sym-1532981"></a>

## FLumenHardwareRayTracingShaderBase::ShouldCompilePermutation

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 394 · function

```
bool FLumenHardwareRayTracingShaderBase::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters,Lumen::ERayTracingShaderDispatchType ShaderDispatchType)
```

AST · строки 394–405

```
396 Объявляет — const bool bInlineRayTracing = ShaderDispatchType == Lumen::ERayTracingShaderDispatchType::Inline;
397 Если (bInlineRayTracing)
399   Возвращает IsRayTracingEnabledForProject(Parameters.Platform) && RHISupportsRayTracing(Parameters.Platform) && RHISupportsInlineRayTracing(Parameters.Platform)
401 Иначе
403   Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-1532982"></a>

## FLumenHardwareRayTracingShaderBase::UseThreadGroupSize64

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 407 · function

```
bool FLumenHardwareRayTracingShaderBase::UseThreadGroupSize64(EShaderPlatform ShaderPlatform)
```

AST · строки 407–410

```
409 Возвращает !Lumen::UseThreadGroupSize32() && RHISupportsWaveSize64(ShaderPlatform)
```

<a id="sym-1532983"></a>

## Lumen::GetRayTracedNormalModeName

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 414 · function

```
const TCHAR * Lumen::GetRayTracedNormalModeName(int NormalMode)
```

AST · строки 414–422

```
416 Если (NormalMode == 0)
418   Возвращает TEXT("SDF")
421 Возвращает TEXT("Geometry")
```

<a id="sym-1532984"></a>

## Lumen::GetHardwareRayTracingPullbackBias

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 424 · function

```
float Lumen::GetHardwareRayTracingPullbackBias()
```

Возвращает результат CVarLumenHardwareRayTracingPullbackBias.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает CVarLumenHardwareRayTracingPullbackBias.GetValueOnRenderThread()
```

<a id="sym-1532985"></a>

## SetLumenHardwareRayTracingSharedParameters

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.cpp, строка 430 · function

```
void SetLumenHardwareRayTracingSharedParameters(FRDGBuilder & GraphBuilder,const FSceneTextureParameters & SceneTextures,const FViewInfo & View,const FLumenCardTracingParameters & TracingParameters,FLumenHardwareRayTracingShaderBase::FSharedParameters * SharedParameters)
```

AST · строки 430–465

```
437 Записывает в SharedParameters->SceneTextures значение SceneTextures
438 Записывает в SharedParameters->SceneTexturesStruct значение View.GetSceneTextures().UniformBuffer
439 Записывает в SharedParameters->Substrate значение Substrate::BindSubstrateGlobalUniformParameters(View)
442 Вызывает checkf(View.HasRayTracingScene(), TEXT("TLAS does not exist. Verify that the current pass is represented in Lumen::AnyLumenHardwareRayTracingPassEnabled()."))
443 Записывает в SharedParameters->TLAS значение View.GetRayTracingSceneLayerViewChecked(ERayTracingSceneLayer::Base)
444 Записывает в SharedParameters->FarFieldTLAS значение View.GetRayTracingSceneLayerViewChecked(ERayTracingSceneLayer::FarField)
447 Записывает в SharedParameters->LightGridParameters значение View.RayTracingLightGridUniformBuffer
448 Записывает в SharedParameters->ReflectionCapture значение View.ReflectionCaptureUniformBuffer
449 Записывает в SharedParameters->ForwardLightStruct значение View.ForwardLightingResources.ForwardLightUniformBuffer
452 Записывает в SharedParameters->HitGroupData значение View.LumenHardwareRayTracingHitDataBuffer ? GraphBuilder.CreateSRV(View.LumenHardwareRayTracingHitDataBuffer) : nullptr
453 Записывает в SharedParameters->LumenHardwareRayTracingUniformBuffer значение View.LumenHardwareRayTracingUniformBuffer
454 Записывает в SharedParameters->RayTracingSceneMetadata значение View.InlineRayTracingBindingDataBuffer ? GraphBuilder.CreateSRV(View.InlineRayTracingBindingDataBuffer) : nullptr
455 Записывает в SharedParameters->RWInstanceHitCountBuffer значение View.GetRayTracingInstanceHitCountUAV(GraphBuilder)
456 Записывает в SharedParameters->NaniteRayTracing значение Nanite::GRayTracingManager.GetUniformBuffer()
459 Записывает в SharedParameters->TracingParameters значение TracingParameters
460 Записывает в SharedParameters->MaxTraversalIterations значение FMath::Max(CVarLumenHardwareRayTracingMaxIterations.GetValueOnRenderThread(), 1)
461 Записывает в SharedParameters->MinTraceDistanceToSampleSurfaceCache значение CVarLumenHardwareRayTracingMinTraceDistanceToSampleSurfaceCache.GetValueOnRenderThread()
462 Записывает в SharedParameters->SurfaceCacheSamplingDepthBias значение CVarLumenHardwareRayTracingSurfaceCacheSamplingDepthBias.GetValueOnRenderThread()
463 Записывает в SharedParameters->MeshSectionVisibilityTest значение CVarLumenHardwareRayTracingMeshSectionVisibilityTest.GetValueOnRenderThread()
464 Записывает в SharedParameters->FarFieldBias значение LumenHardwareRayTracing::GetFarFieldBias()
```

<a id="sym-1532986"></a>

## LumenHardwareRayTracing::IsInlineSupported

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 41 · prototype

```
bool LumenHardwareRayTracing::IsInlineSupported()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532960)

<a id="sym-1532987"></a>

## LumenHardwareRayTracing::IsRayGenSupported

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 42 · prototype

```
bool LumenHardwareRayTracing::IsRayGenSupported()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532961)

<a id="sym-1532988"></a>

## LumenHardwareRayTracing::GetFarFieldBias

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 43 · prototype

```
float LumenHardwareRayTracing::GetFarFieldBias()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532975)

<a id="sym-1532989"></a>

## LumenHardwareRayTracing::GetAvoidSelfIntersectionsMode

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 44 · prototype

```
EAvoidSelfIntersectionsMode LumenHardwareRayTracing::GetAvoidSelfIntersectionsMode()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532962)

<a id="sym-1532990"></a>

## LumenHardwareRayTracing::GetHitLightingMode

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 47 · prototype

```
EHitLightingMode LumenHardwareRayTracing::GetHitLightingMode(const FViewInfo & View,EDiffuseIndirectMethod DiffuseIndirectMethod)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532965)

Комментарий исходника

```
Hit Lighting
```

<a id="sym-1532991"></a>

## LumenHardwareRayTracing::GetHitLightingShadowMode

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 48 · prototype

```
uint32 LumenHardwareRayTracing::GetHitLightingShadowMode()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532966)

<a id="sym-1532992"></a>

## LumenHardwareRayTracing::GetHitLightingShadowTranslucencyMode

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 49 · prototype

```
uint32 LumenHardwareRayTracing::GetHitLightingShadowTranslucencyMode()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532967)

<a id="sym-1532993"></a>

## LumenHardwareRayTracing::UseHitLightingForceOpaque

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 50 · prototype

```
bool LumenHardwareRayTracing::UseHitLightingForceOpaque()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532968)

<a id="sym-1532994"></a>

## LumenHardwareRayTracing::UseHitLightingDirectLighting

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 51 · prototype

```
bool LumenHardwareRayTracing::UseHitLightingDirectLighting()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532969)

<a id="sym-1532995"></a>

## LumenHardwareRayTracing::UseHitLightingSkylight

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 52 · prototype

```
bool LumenHardwareRayTracing::UseHitLightingSkylight(EDiffuseIndirectMethod DiffuseIndirectMethod)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532970)

<a id="sym-1532996"></a>

## LumenHardwareRayTracing::UseReflectionCapturesForHitLighting

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 53 · prototype

```
bool LumenHardwareRayTracing::UseReflectionCapturesForHitLighting()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532971)

<a id="sym-1532997"></a>

## LumenHardwareRayTracing::UseShaderExecutionReordering

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 55 · prototype

```
bool LumenHardwareRayTracing::UseShaderExecutionReordering()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532974)

<a id="sym-1532998"></a>

## LumenHardwareRayTracing::SetRayTracingSceneOptions

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 57 · prototype

```
void LumenHardwareRayTracing::SetRayTracingSceneOptions(const FViewInfo & View,EDiffuseIndirectMethod DiffuseIndirectMethod,EReflectionsMethod ReflectionsMethod,RayTracing::FSceneOptions & SceneOptions)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532964)

<a id="sym-1532999"></a>

## FLumenHardwareRayTracingShaderBase::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 82 · prototype

```
FSharedParameters, FLumenHardwareRayTracingShaderBase::SHADER_PARAMETER_STRUCT_INCLUDE(FSceneTextureParameters,SceneTextures)
```

[Одноимённые определения макроса](macros.md#macro-1789)

Комментарий исходника

```
Scene includes
```

<a id="sym-1533000"></a>

## FLumenHardwareRayTracingShaderBase::FLumenHardwareRayTracingShaderBase

Source/Runtime/Renderer/Private/Lumen/LumenHardwareRayTracingCommon.h, строка 114 · prototype

```
FLumenHardwareRayTracingShaderBase::FLumenHardwareRayTracingShaderBase(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532977)


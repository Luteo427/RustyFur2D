# Записи 1515001–1516000

[По модулям](README.md) · [Предыдущий том](symbols-1515.md) · [Следующий том](symbols-1517.md)

<a id="sym-1515001"></a>

## FDynamicRHI::RHIGetUploadContext

Source/Runtime/RHI/Public/DynamicRHI.h, строка 823 · function

```
IRHIUploadContext * FDynamicRHI::RHIGetUploadContext()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 823–826

```
825 Возвращает nullptr
```

<a id="sym-1515002"></a>

## FDynamicRHI::RHIFinalizeContexts

Source/Runtime/RHI/Public/DynamicRHI.h, строка 848 · prototype

```
FRHIFinalizeContextsResult FDynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

Явное объявление · строки 848–848

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515003"></a>

## FDynamicRHI::RHICloseTranslateChain

Source/Runtime/RHI/Public/DynamicRHI.h, строка 864 · function

```
FRHICloseTranslateChainResult FDynamicRHI::RHICloseTranslateChain(FRHICloseTranslateChainArgs && Args)
```

AST · строки 864–869

```
866 Возвращает Args.bShouldFinalize ? RHIFinalizeContexts(MoveTemp(Args)) : FRHICloseTranslateChainResult()
```

<a id="sym-1515004"></a>

## FDynamicRHI::RHISubmitCommandLists

Source/Runtime/RHI/Public/DynamicRHI.h, строка 881 · prototype

```
void FDynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515005"></a>

## FDynamicRHI::RHIProcessDeleteQueue

Source/Runtime/RHI/Public/DynamicRHI.h, строка 887 · function

```
void FDynamicRHI::RHIProcessDeleteQueue()
```

AST · строки 887–887

```
887 Пустое тело функции.
```

<a id="sym-1515006"></a>

## FDynamicRHI::RHIBeginUpdateTexture3D

Source/Runtime/RHI/Public/DynamicRHI.h, строка 889 · prototype

```
FUpdateTexture3DData FDynamicRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514107)

<a id="sym-1515007"></a>

## FDynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/RHI/Public/DynamicRHI.h, строка 890 · prototype

```
void FDynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514108)

<a id="sym-1515008"></a>

## FDynamicRHI::RHIEndMultiUpdateTexture3D

Source/Runtime/RHI/Public/DynamicRHI.h, строка 892 · prototype

```
void FDynamicRHI::RHIEndMultiUpdateTexture3D(FRHICommandListBase & RHICmdList,TArray<FUpdateTexture3DData> & UpdateDataArray)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514109)

<a id="sym-1515009"></a>

## FDynamicRHI::RHIMapStagingSurface_RenderThread

Source/Runtime/RHI/Public/DynamicRHI.h, строка 894 · prototype

```
void FDynamicRHI::RHIMapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 GPUIndex,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514110)

<a id="sym-1515010"></a>

## FDynamicRHI::RHIUnmapStagingSurface_RenderThread

Source/Runtime/RHI/Public/DynamicRHI.h, строка 895 · prototype

```
void FDynamicRHI::RHIUnmapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 GPUIndex)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514111)

<a id="sym-1515011"></a>

## FDynamicRHI::RHIReadSurfaceFloatData_RenderThread

Source/Runtime/RHI/Public/DynamicRHI.h, строка 896 · prototype

```
void FDynamicRHI::RHIReadSurfaceFloatData_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514112)

<a id="sym-1515012"></a>

## FDynamicRHI::RHIReadSurfaceFloatData_RenderThread

Source/Runtime/RHI/Public/DynamicRHI.h, строка 897 · prototype

```
void FDynamicRHI::RHIReadSurfaceFloatData_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags Flags)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514113)

<a id="sym-1515013"></a>

## FDynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/RHI/Public/DynamicRHI.h, строка 900 · function

```
void * FDynamicRHI::LockBuffer_BottomOfPipe(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 900–905

```
903 Вызывает checkNoEntry()
904 Возвращает nullptr
```

<a id="sym-1515014"></a>

## FDynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/RHI/Public/DynamicRHI.h, строка 907 · function

```
void FDynamicRHI::UnlockBuffer_BottomOfPipe(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 907–911

```
910 Вызывает checkNoEntry()
```

<a id="sym-1515015"></a>

## FDynamicRHI::EnableIdealGPUCaptureOptions

Source/Runtime/RHI/Public/DynamicRHI.h, строка 914 · prototype

```
void FDynamicRHI::EnableIdealGPUCaptureOptions(bool bEnable)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513302)

Комментарий исходника

```
Utilities
```

<a id="sym-1515016"></a>

## FDynamicRHI::RHIWaitForFlip

Source/Runtime/RHI/Public/DynamicRHI.h, строка 916 · function

```
FRHIFlipDetails FDynamicRHI::RHIWaitForFlip(double TimeoutInSeconds)
```

Возвращает результат FRHIFlipDetails без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–916

```
916 Возвращает FRHIFlipDetails()
```

<a id="sym-1515017"></a>

## FDynamicRHI::RHISignalFlipEvent

Source/Runtime/RHI/Public/DynamicRHI.h, строка 917 · function

```
void FDynamicRHI::RHISignalFlipEvent()
```

AST · строки 917–917

```
917 Пустое тело функции.
```

<a id="sym-1515018"></a>

## FDynamicRHI::RHIGetPlatformTextureMaxSampleCount

Source/Runtime/RHI/Public/DynamicRHI.h, строка 920 · function

```
uint16 FDynamicRHI::RHIGetPlatformTextureMaxSampleCount()
```

AST · строки 920–920

```
920 Возвращает 8
```

<a id="sym-1515019"></a>

## FDynamicRHI::RHICalcRayTracingSceneSize

Source/Runtime/RHI/Public/DynamicRHI.h, строка 922 · function

```
FRayTracingAccelerationStructureSize FDynamicRHI::RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

AST · строки 922–926

```
924 Вызывает checkNoEntry()
925 Возвращает {}
```

<a id="sym-1515020"></a>

## FDynamicRHI::RHICalcRayTracingGeometrySize

Source/Runtime/RHI/Public/DynamicRHI.h, строка 928 · function

```
FRayTracingAccelerationStructureSize FDynamicRHI::RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 928–932

```
930 Вызывает checkNoEntry()
931 Возвращает {}
```

<a id="sym-1515021"></a>

## FDynamicRHI::RHICalcRayTracingClusterOperationSize

Source/Runtime/RHI/Public/DynamicRHI.h, строка 934 · function

```
FRayTracingClusterOperationSize FDynamicRHI::RHICalcRayTracingClusterOperationSize(const FRayTracingClusterOperationInitializer & Initializer)
```

AST · строки 934–938

```
936 Вызывает checkNoEntry()
937 Возвращает {}
```

<a id="sym-1515022"></a>

## FDynamicRHI::RHIGetRayTracingGeometryOfflineMetadata

Source/Runtime/RHI/Public/DynamicRHI.h, строка 940 · function

```
FRayTracingAccelerationStructureOfflineMetadata FDynamicRHI::RHIGetRayTracingGeometryOfflineMetadata(const FRayTracingGeometryOfflineDataHeader & OfflineDataHeader)
```

AST · строки 940–944

```
942 Вызывает checkNoEntry()
943 Возвращает {}
```

<a id="sym-1515023"></a>

## FDynamicRHI::RHICreateRayTracingGeometry

Source/Runtime/RHI/Public/DynamicRHI.h, строка 946 · function

```
FRayTracingGeometryRHIRef FDynamicRHI::RHICreateRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 946–950

```
948 Вызывает checkNoEntry()
949 Возвращает nullptr
```

<a id="sym-1515024"></a>

## FDynamicRHI::RHICreateRayTracingScene

Source/Runtime/RHI/Public/DynamicRHI.h, строка 952 · function

```
FRayTracingSceneRHIRef FDynamicRHI::RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

AST · строки 952–956

```
954 Вызывает checkNoEntry()
955 Возвращает nullptr
```

<a id="sym-1515025"></a>

## FDynamicRHI::RHICreateRayTracingShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 958 · function

```
FRayTracingShaderRHIRef FDynamicRHI::RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

AST · строки 958–962

```
960 Вызывает checkNoEntry()
961 Возвращает nullptr
```

<a id="sym-1515026"></a>

## FDynamicRHI::RHICreateRayTracingPipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 964 · function

```
FRayTracingPipelineStateRHIRef FDynamicRHI::RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 964–968

```
966 Вызывает checkNoEntry()
967 Возвращает nullptr
```

<a id="sym-1515027"></a>

## FDynamicRHI::RHICreateShaderBindingTable

Source/Runtime/RHI/Public/DynamicRHI.h, строка 970 · function

```
FShaderBindingTableRHIRef FDynamicRHI::RHICreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer)
```

AST · строки 970–974

```
972 Вызывает checkNoEntry()
973 Возвращает nullptr
```

<a id="sym-1515028"></a>

## FDynamicRHI::RHISerializeAccelerationStructure

Source/Runtime/RHI/Public/DynamicRHI.h, строка 977 · function

```
void FDynamicRHI::RHISerializeAccelerationStructure(FRHICommandListImmediate & RHICmdList,FRHIRayTracingScene * Scene,const TCHAR * Path)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 977–980

```
979 Вызывает checkNoEntry()
```

<a id="sym-1515029"></a>

## FDynamicRHI::RHICreateShaderBundle

Source/Runtime/RHI/Public/DynamicRHI.h, строка 983 · function

```
FShaderBundleRHIRef FDynamicRHI::RHICreateShaderBundle(const FShaderBundleCreateInfo & CreateInfo)
```

AST · строки 983–987

```
985 Вызывает checkNoEntry()
986 Возвращает nullptr
```

<a id="sym-1515030"></a>

## FDynamicRHI::RHIWriteResourceGPUAddresses

Source/Runtime/RHI/Public/DynamicRHI.h, строка 989 · function

```
void FDynamicRHI::RHIWriteResourceGPUAddresses(FRHICommandListBase & RHICmdList,uint32 GPUIndex,TConstArrayView<FRHIResource * > Resources,uint64 * AddressesPtr)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 989–992

```
991 Вызывает checkNoEntry()
```

<a id="sym-1515031"></a>

## FDynamicRHIPSOFallback::RHICreateGraphicsPipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1006 · function

```
FGraphicsPipelineStateRHIRef FDynamicRHIPSOFallback::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 1006–1009

```
1008 Возвращает new FRHIGraphicsPipelineStateFallBack(Initializer)
```

<a id="sym-1515032"></a>

## FDynamicRHIPSOFallback::RHICreateComputePipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1011 · function

```
FComputePipelineStateRHIRef FDynamicRHIPSOFallback::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 1011–1014

```
1013 Возвращает new FRHIComputePipelineStateFallback(Initializer.ComputeShader)
```

<a id="sym-1515033"></a>

## RHIGetInterfaceType

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1017 · function

```
ERHIInterfaceType RHIGetInterfaceType()
```

Возвращает результат GDynamicRHI->GetInterfaceType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1017–1020

```
1019 Возвращает GDynamicRHI->GetInterfaceType()
```

<a id="sym-1515034"></a>

## CastDynamicRHI

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1023 · function

```
TRHI * CastDynamicRHI(FDynamicRHI * InDynamicRHI)
```

AST · строки 1023–1026

```
1025 Возвращает static_cast<TRHI*>(InDynamicRHI->GetNonValidationRHI())
```

<a id="sym-1515035"></a>

## GetDynamicRHI

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1029 · function

```
TRHI * GetDynamicRHI()
```

AST · строки 1029–1032

```
1031 Возвращает CastDynamicRHI<TRHI>(GDynamicRHI)
```

<a id="sym-1515036"></a>

## RHICreatePixelShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1034 · function

```
FPixelShaderRHIRef RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1034–1038

```
1036 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1037 Возвращает GDynamicRHI->RHICreatePixelShader(CreateShaderDesc)
```

<a id="sym-1515037"></a>

## RHICreateVertexShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1040 · function

```
FVertexShaderRHIRef RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1040–1044

```
1042 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1043 Возвращает GDynamicRHI->RHICreateVertexShader(CreateShaderDesc)
```

<a id="sym-1515038"></a>

## RHICreateMeshShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1046 · function

```
FMeshShaderRHIRef RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1046–1050

```
1048 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1049 Возвращает GDynamicRHI->RHICreateMeshShader(CreateShaderDesc)
```

<a id="sym-1515039"></a>

## RHICreateAmplificationShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1052 · function

```
FAmplificationShaderRHIRef RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1052–1056

```
1054 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1055 Возвращает GDynamicRHI->RHICreateAmplificationShader(CreateShaderDesc)
```

<a id="sym-1515040"></a>

## RHICreateGeometryShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1058 · function

```
FGeometryShaderRHIRef RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1058–1062

```
1060 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1061 Возвращает GDynamicRHI->RHICreateGeometryShader(CreateShaderDesc)
```

<a id="sym-1515041"></a>

## RHICreateComputeShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1064 · function

```
FComputeShaderRHIRef RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1064–1068

```
1066 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1067 Возвращает GDynamicRHI->RHICreateComputeShader(CreateShaderDesc)
```

<a id="sym-1515042"></a>

## RHICreateWorkGraphShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1070 · function

```
FWorkGraphShaderRHIRef RHICreateWorkGraphShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

AST · строки 1070–1074

```
1072 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1073 Возвращает GDynamicRHI->RHICreateWorkGraphShader(CreateShaderDesc, ShaderFrequency)
```

<a id="sym-1515043"></a>

## RHICreateGPUFence

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1076 · function

```
FGPUFenceRHIRef RHICreateGPUFence(const FName & Name)
```

Возвращает результат GDynamicRHI->RHICreateGPUFence с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1076–1079

```
1078 Возвращает GDynamicRHI->RHICreateGPUFence(Name)
```

<a id="sym-1515044"></a>

## RHICreateStagingBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1081 · function

```
FStagingBufferRHIRef RHICreateStagingBuffer()
```

Возвращает результат GDynamicRHI->RHICreateStagingBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1084

```
1083 Возвращает GDynamicRHI->RHICreateStagingBuffer()
```

<a id="sym-1515045"></a>

## RHICreateSamplerState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1086 · function

```
FSamplerStateRHIRef RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 1086–1090

```
1088 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateSamplerState"))
1089 Возвращает GDynamicRHI->RHICreateSamplerState(Initializer)
```

<a id="sym-1515046"></a>

## RHICreateRasterizerState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1092 · function

```
FRasterizerStateRHIRef RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 1092–1096

```
1094 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateRasterizerState"))
1095 Возвращает GDynamicRHI->RHICreateRasterizerState(Initializer)
```

<a id="sym-1515047"></a>

## RHICreateDepthStencilState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1098 · function

```
FDepthStencilStateRHIRef RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 1098–1102

```
1100 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateDepthStencilState"))
1101 Возвращает GDynamicRHI->RHICreateDepthStencilState(Initializer)
```

<a id="sym-1515048"></a>

## RHICreateBlendState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1104 · function

```
FBlendStateRHIRef RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 1104–1108

```
1106 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateBlendState"))
1107 Возвращает GDynamicRHI->RHICreateBlendState(Initializer)
```

<a id="sym-1515049"></a>

## RHICreateBoundShaderState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1110 · function

```
FBoundShaderStateRHIRef RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

AST · строки 1110–1114

```
1112 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1113 Возвращает GDynamicRHI->RHICreateBoundShaderState(VertexDeclaration, VertexShader, PixelShader, GeometryShader)
```

<a id="sym-1515050"></a>

## RHICreateBoundShaderState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1117 · function

```
FBoundShaderStateRHIRef RHICreateBoundShaderState(FRHIAmplificationShader * AmplificationShader,FRHIMeshShader * MeshShader,FRHIPixelShader * PixelShader)
```

AST · строки 1117–1121

```
1119 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1120 Возвращает GDynamicRHI->RHICreateBoundShaderState(AmplificationShader, MeshShader, PixelShader)
```

<a id="sym-1515051"></a>

## RHICreateGraphicsPipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1125 · function

```
FGraphicsPipelineStateRHIRef RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 1125–1129

```
1127 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1128 Возвращает GDynamicRHI->RHICreateGraphicsPipelineState(Initializer)
```

<a id="sym-1515052"></a>

## RHICreateVertexDeclaration

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1132 · function

```
FVertexDeclarationRHIRef RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

Возвращает результат GDynamicRHI->RHICreateVertexDeclaration с аргументами Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1135

```
1134 Возвращает GDynamicRHI->RHICreateVertexDeclaration(Elements)
```

<a id="sym-1515053"></a>

## RHICreateComputePipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1137 · function

```
FComputePipelineStateRHIRef RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 1137–1141

```
1139 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1140 Возвращает GDynamicRHI->RHICreateComputePipelineState(Initializer)
```

<a id="sym-1515054"></a>

## RHICreateWorkGraphPipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1143 · function

```
TRefCountPtr<FRHIWorkGraphPipelineState> RHICreateWorkGraphPipelineState(const FWorkGraphPipelineStateInitializer & Initializer)
```

AST · строки 1143–1147

```
1145 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1146 Возвращает GDynamicRHI->RHICreateWorkGraphPipelineState(Initializer)
```

<a id="sym-1515055"></a>

## RHICreateRenderQuery

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1149 · function

```
FRenderQueryRHIRef RHICreateRenderQuery(ERenderQueryType QueryType)
```

Возвращает результат GDynamicRHI->RHICreateRenderQuery с аргументами QueryType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1149–1152

```
1151 Возвращает GDynamicRHI->RHICreateRenderQuery(QueryType)
```

<a id="sym-1515056"></a>

## RHICreateRayTracingPipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1154 · function

```
TRefCountPtr<FRHIRayTracingPipelineState> RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

Возвращает результат GDynamicRHI->RHICreateRayTracingPipelineState с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1154–1157

```
1156 Возвращает GDynamicRHI->RHICreateRayTracingPipelineState(Initializer)
```

<a id="sym-1515057"></a>

## RHICreateUniformBufferLayout

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1159 · function

```
FUniformBufferLayoutRHIRef RHICreateUniformBufferLayout(const FRHIUniformBufferLayoutInitializer & Initializer)
```

AST · строки 1159–1163

```
1161 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateUniformBufferLayout"))
1162 Возвращает new FRHIUniformBufferLayout(Initializer)
```

<a id="sym-1515058"></a>

## RHICreateUniformBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1165 · function

```
FUniformBufferRHIRef RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation=EUniformBufferValidation::ValidateResources)
```

AST · строки 1165–1173

```
1167 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateUniformBuffer"))
1168 Объявляет — FUniformBufferRHIRef Result = GDynamicRHI->RHICreateUniformBuffer(Contents, Layout, Usage, Validation);
1169 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1170   Вызывает UE::RHI::UniformBufferContentMap::Update(Result.GetReference(), Contents)
1172 Возвращает Result
```

<a id="sym-1515059"></a>

## RHICalcTexturePlatformSize

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1175 · function

```
FRHICalcTextureSizeResult RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex=0)
```

AST · строки 1175–1185

```
1177 Если ( ! Desc.IsValid() )
1180   Объявляет — FRHICalcTextureSizeResult ZeroResult{};
1181   Возвращает ZeroResult
1184 Возвращает GDynamicRHI->RHICalcTexturePlatformSize(Desc, FirstMipIndex)
```

<a id="sym-1515060"></a>

## RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1187 · function

```
uint64 RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

Возвращает результат GDynamicRHI->RHIGetMinimumAlignmentForBufferBackedSRV с аргументами Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1187–1190

```
1189 Возвращает GDynamicRHI->RHIGetMinimumAlignmentForBufferBackedSRV(Format)
```

<a id="sym-1515061"></a>

## RHIGetTextureMemoryStats

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1192 · function

```
void RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

Передаёт управление GDynamicRHI->RHIGetTextureMemoryStats с аргументами OutStats. Сам вызов записан как отдельная инструкция.

AST · строки 1192–1195

```
1194 Вызывает GDynamicRHI->RHIGetTextureMemoryStats(OutStats)
```

<a id="sym-1515062"></a>

## RHIComputeMemorySize

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1197 · function

```
uint32 RHIComputeMemorySize(FRHITexture * TextureRHI)
```

Возвращает результат GDynamicRHI->RHIComputeMemorySize с аргументами TextureRHI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1197–1200

```
1199 Возвращает GDynamicRHI->RHIComputeMemorySize(TextureRHI)
```

<a id="sym-1515063"></a>

## RHIGetMemoryStats

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1202 · function

```
void RHIGetMemoryStats(FRHIMemoryStats & OutStats)
```

Передаёт управление GDynamicRHI->RHIGetMemoryStats с аргументами OutStats. Сам вызов записан как отдельная инструкция.

AST · строки 1202–1205

```
1204 Вызывает GDynamicRHI->RHIGetMemoryStats(OutStats)
```

<a id="sym-1515064"></a>

## RHIGetRenderQueryResult

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1207 · function

```
bool RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

AST · строки 1207–1211

```
1209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_CONDITIONAL(RHIGetRenderQueryResult_GPU_Wait, bWait)
1210 Возвращает GDynamicRHI->RHIGetRenderQueryResult(RenderQuery, OutResult, bWait, GPUIndex)
```

<a id="sym-1515065"></a>

## RHIGetViewportNextPresentGPUIndex

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1213 · function

```
uint32 RHIGetViewportNextPresentGPUIndex(FRHIViewport * Viewport)
```

Возвращает результат GDynamicRHI->RHIGetViewportNextPresentGPUIndex с аргументами Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1216

```
1215 Возвращает GDynamicRHI->RHIGetViewportNextPresentGPUIndex(Viewport)
```

<a id="sym-1515066"></a>

## RHIGetViewportBackBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1218 · function

```
FTextureRHIRef RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

Возвращает результат GDynamicRHI->RHIGetViewportBackBuffer с аргументами Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1218–1221

```
1220 Возвращает GDynamicRHI->RHIGetViewportBackBuffer(Viewport)
```

<a id="sym-1515067"></a>

## RHIGetViewportBackBufferAtLayerIndex

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1223 · function

```
FTextureRHIRef RHIGetViewportBackBufferAtLayerIndex(FRHIViewport * Viewport,uint32 DrawLayerIndex)
```

Возвращает результат GDynamicRHI->RHIGetViewportBackBufferAtLayerIndex с аргументами Viewport, DrawLayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1223–1226

```
1225 Возвращает GDynamicRHI->RHIGetViewportBackBufferAtLayerIndex(Viewport, DrawLayerIndex)
```

<a id="sym-1515068"></a>

## RHIGetViewportBackBufferUAV

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1229 · function

```
FUnorderedAccessViewRHIRef RHIGetViewportBackBufferUAV(FRHIViewport * Viewport)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1229–1232

```
1231 Возвращает nullptr
```

<a id="sym-1515069"></a>

## RHIGetHTilePlatformConfig

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1235 · function

```
uint32 RHIGetHTilePlatformConfig(uint32 DepthWidth,uint32 DepthHeight)
```

Возвращает результат GDynamicRHI->RHIGetHTilePlatformConfig с аргументами DepthWidth, DepthHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1235–1238

```
1237 Возвращает GDynamicRHI->RHIGetHTilePlatformConfig(DepthWidth, DepthHeight)
```

<a id="sym-1515070"></a>

## RHIGetHTilePlatformConfig

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1240 · function

```
uint32 RHIGetHTilePlatformConfig(const FRHITextureDesc & DepthDesc)
```

Возвращает результат GDynamicRHI->RHIGetHTilePlatformConfig с аргументами DepthDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1243

```
1242 Возвращает GDynamicRHI->RHIGetHTilePlatformConfig(DepthDesc)
```

<a id="sym-1515071"></a>

## RHIAdvanceFrameForGetViewportBackBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1246 · function

```
void RHIAdvanceFrameForGetViewportBackBuffer(FRHIViewport * Viewport)
```

AST · строки 1246–1248

```
1247 Пустое тело функции.
```

<a id="sym-1515072"></a>

## RHIGetGPUFrameCycles

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1250 · prototype

```
uint32 RHIGetGPUFrameCycles(uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513462)

<a id="sym-1515073"></a>

## RHICreateViewport

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1252 · function

```
FViewportRHIRef RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 1252–1256

```
1254 Вызывает LLM_SCOPE(ELLMTag::RenderTargets)
1255 Возвращает GDynamicRHI->RHICreateViewport(WindowHandle, SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1515074"></a>

## RHIResizeViewport

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1258 · function

```
void RHIResizeViewport(FRHIViewport * Viewport,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 1258–1262

```
1260 Вызывает LLM_SCOPE(ELLMTag::RenderTargets)
1261 Вызывает GDynamicRHI->RHIResizeViewport(Viewport, SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1515075"></a>

## RHIGetColorSpace

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1265 · function

```
EColorSpaceAndEOTF RHIGetColorSpace(FRHIViewport * Viewport)
```

AST · строки 1265–1268

```
1267 Возвращает EColorSpaceAndEOTF::ERec709_sRGB
```

<a id="sym-1515076"></a>

## RHICheckViewportHDRStatus

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1271 · function

```
void RHICheckViewportHDRStatus(FRHIViewport * Viewport)
```

AST · строки 1271–1273

```
1272 Пустое тело функции.
```

<a id="sym-1515077"></a>

## RHIHandleDisplayChange

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1275 · function

```
void RHIHandleDisplayChange()
```

Передаёт управление GDynamicRHI->RHIHandleDisplayChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1275–1278

```
1277 Вызывает GDynamicRHI->RHIHandleDisplayChange()
```

<a id="sym-1515078"></a>

## RHITick

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1280 · function

```
void RHITick(float DeltaTime)
```

AST · строки 1280–1284

```
1282 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/RHITick"))
1283 Вызывает GDynamicRHI->RHITick(DeltaTime)
```

<a id="sym-1515079"></a>

## RHIBeginSuspendRendering

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1286 · function

```
void RHIBeginSuspendRendering()
```

Передаёт управление GDynamicRHI->RHIBeginSuspendRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1286–1289

```
1288 Вызывает GDynamicRHI->RHIBeginSuspendRendering()
```

<a id="sym-1515080"></a>

## RHISuspendRendering

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1291 · function

```
void RHISuspendRendering()
```

Передаёт управление GDynamicRHI->RHISuspendRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1291–1294

```
1293 Вызывает GDynamicRHI->RHISuspendRendering()
```

<a id="sym-1515081"></a>

## RHIResumeRendering

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1296 · function

```
void RHIResumeRendering()
```

Передаёт управление GDynamicRHI->RHIResumeRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1296–1299

```
1298 Вызывает GDynamicRHI->RHIResumeRendering()
```

<a id="sym-1515082"></a>

## RHIGetAvailableResolutions

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1301 · function

```
bool RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

Возвращает результат GDynamicRHI->RHIGetAvailableResolutions с аргументами Resolutions, bIgnoreRefreshRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1301–1304

```
1303 Возвращает GDynamicRHI->RHIGetAvailableResolutions(Resolutions, bIgnoreRefreshRate)
```

<a id="sym-1515083"></a>

## RHIGetAvailableResolutionsForDisplay

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1306 · function

```
bool RHIGetAvailableResolutionsForDisplay(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate,void * NativeMonitorHandle)
```

Возвращает результат GDynamicRHI->RHIGetAvailableResolutionsForDisplay с аргументами Resolutions, bIgnoreRefreshRate, NativeMonitorHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1306–1309

```
1308 Возвращает GDynamicRHI->RHIGetAvailableResolutionsForDisplay(Resolutions, bIgnoreRefreshRate, NativeMonitorHandle)
```

<a id="sym-1515084"></a>

## RHIGetSupportedResolution

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1311 · function

```
void RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

Передаёт управление GDynamicRHI->RHIGetSupportedResolution с аргументами Width, Height. Сам вызов записан как отдельная инструкция.

AST · строки 1311–1314

```
1313 Вызывает GDynamicRHI->RHIGetSupportedResolution(Width, Height)
```

<a id="sym-1515085"></a>

## RHIGetDefaultContext

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1317 · function

```
class:IRHICommandContext * RHIGetDefaultContext()
```

Возвращает результат GDynamicRHI->RHIGetDefaultContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1317–1320

```
1319 Возвращает GDynamicRHI->RHIGetDefaultContext()
```

<a id="sym-1515086"></a>

## RHICreateRenderQueryPool

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1322 · prototype

```
FRenderQueryPoolRHIRef RHICreateRenderQueryPool(ERenderQueryType QueryType,uint32 NumQueries=UINT32_MAX)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513315)

<a id="sym-1515087"></a>

## RHICreateTransition

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1324 · prototype

```
FRHITransition * RHICreateTransition(const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513316)

<a id="sym-1515088"></a>

## RHIReleaseTransition

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1326 · function

```
void RHIReleaseTransition(FRHITransition * Transition)
```

Передаёт управление GDynamicRHI->RHIReleaseTransition с аргументами Transition. Сам вызов записан как отдельная инструкция.

AST · строки 1326–1329

```
1328 Вызывает GDynamicRHI->RHIReleaseTransition(Transition)
```

<a id="sym-1515089"></a>

## RHICreateTransientResourceAllocator

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1331 · function

```
IRHITransientResourceAllocator * RHICreateTransientResourceAllocator()
```

Возвращает результат GDynamicRHI->RHICreateTransientResourceAllocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1331–1334

```
1333 Возвращает GDynamicRHI->RHICreateTransientResourceAllocator()
```

<a id="sym-1515090"></a>

## RHIGetDisplaysInformation

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1336 · function

```
void RHIGetDisplaysInformation(FDisplayInformationArray & OutDisplayInformation)
```

Передаёт управление GDynamicRHI->RHIGetDisplaysInformation с аргументами OutDisplayInformation. Сам вызов записан как отдельная инструкция.

AST · строки 1336–1339

```
1338 Вызывает GDynamicRHI->RHIGetDisplaysInformation(OutDisplayInformation)
```

<a id="sym-1515091"></a>

## RHIComputeStatePrecachePSOHash

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1341 · function

```
uint64 RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

Возвращает результат GDynamicRHI->RHIComputeStatePrecachePSOHash с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1344

```
1343 Возвращает GDynamicRHI->RHIComputeStatePrecachePSOHash(Initializer)
```

<a id="sym-1515092"></a>

## RHIComputePrecachePSOHash

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1346 · function

```
uint64 RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

Возвращает результат GDynamicRHI->RHIComputePrecachePSOHash с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1346–1349

```
1348 Возвращает GDynamicRHI->RHIComputePrecachePSOHash(Initializer)
```

<a id="sym-1515093"></a>

## RHIMatchPrecachePSOInitializers

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1351 · function

```
bool RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

Возвращает результат GDynamicRHI->RHIMatchPrecachePSOInitializers с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1351–1354

```
1353 Возвращает GDynamicRHI->RHIMatchPrecachePSOInitializers(LHS, RHS)
```

<a id="sym-1515094"></a>

## RHICalcRayTracingSceneSize

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1356 · function

```
FRayTracingAccelerationStructureSize RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

Возвращает результат GDynamicRHI->RHICalcRayTracingSceneSize с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1356–1359

```
1358 Возвращает GDynamicRHI->RHICalcRayTracingSceneSize(Initializer)
```

<a id="sym-1515095"></a>

## RHICreateRayTracingScene

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1361 · function

```
FRayTracingSceneRHIRef RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

AST · строки 1361–1364

```
1363 Возвращает GDynamicRHI->RHICreateRayTracingScene(MoveTemp(Initializer))
```

<a id="sym-1515096"></a>

## RHICreateRayTracingShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1366 · function

```
FRayTracingShaderRHIRef RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

Возвращает результат GDynamicRHI->RHICreateRayTracingShader с аргументами CreateShaderDesc, ShaderFrequency. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1366–1369

```
1368 Возвращает GDynamicRHI->RHICreateRayTracingShader(CreateShaderDesc, ShaderFrequency)
```

<a id="sym-1515097"></a>

## RHICreatePixelShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1371 · function

```
FPixelShaderRHIRef RHICreatePixelShader(TArrayView<const uint8> Code,const FShaderHash & Hash)
```

AST · строки 1371–1374

```
1373 Возвращает RHICreatePixelShader(FRHICreateShaderDesc(Code))
```

<a id="sym-1515098"></a>

## RHICreateVertexShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1376 · function

```
FVertexShaderRHIRef RHICreateVertexShader(TArrayView<const uint8> Code,const FShaderHash & Hash)
```

AST · строки 1376–1379

```
1378 Возвращает RHICreateVertexShader(FRHICreateShaderDesc(Code))
```

<a id="sym-1515099"></a>

## RHICreateMeshShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1381 · function

```
FMeshShaderRHIRef RHICreateMeshShader(TArrayView<const uint8> Code,const FShaderHash & Hash)
```

AST · строки 1381–1384

```
1383 Возвращает RHICreateMeshShader(FRHICreateShaderDesc(Code))
```

<a id="sym-1515100"></a>

## RHICreateAmplificationShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1386 · function

```
FAmplificationShaderRHIRef RHICreateAmplificationShader(TArrayView<const uint8> Code,const FShaderHash & Hash)
```

AST · строки 1386–1389

```
1388 Возвращает RHICreateAmplificationShader(FRHICreateShaderDesc(Code))
```

<a id="sym-1515101"></a>

## RHICreateGeometryShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1391 · function

```
FGeometryShaderRHIRef RHICreateGeometryShader(TArrayView<const uint8> Code,const FShaderHash & Hash)
```

AST · строки 1391–1394

```
1393 Возвращает RHICreateGeometryShader(FRHICreateShaderDesc(Code))
```

<a id="sym-1515102"></a>

## RHICreateComputeShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1396 · function

```
FComputeShaderRHIRef RHICreateComputeShader(TArrayView<const uint8> Code,const FShaderHash & Hash)
```

AST · строки 1396–1399

```
1398 Возвращает RHICreateComputeShader(FRHICreateShaderDesc(Code))
```

<a id="sym-1515103"></a>

## RHICreateWorkGraphShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1401 · function

```
FWorkGraphShaderRHIRef RHICreateWorkGraphShader(TArrayView<const uint8> Code,const FShaderHash & Hash,EShaderFrequency ShaderFrequency)
```

AST · строки 1401–1404

```
1403 Возвращает RHICreateWorkGraphShader(FRHICreateShaderDesc(Code), ShaderFrequency)
```

<a id="sym-1515104"></a>

## RHICreateRayTracingShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1406 · function

```
FRayTracingShaderRHIRef RHICreateRayTracingShader(TArrayView<const uint8> Code,const FShaderHash & Hash,EShaderFrequency ShaderFrequency)
```

AST · строки 1406–1409

```
1408 Возвращает RHICreateRayTracingShader(FRHICreateShaderDesc(Code), ShaderFrequency)
```

<a id="sym-1515105"></a>

## RHICreateShaderBundle

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1411 · function

```
FShaderBundleRHIRef RHICreateShaderBundle(const FShaderBundleCreateInfo & CreateInfo)
```

Возвращает результат GDynamicRHI->RHICreateShaderBundle с аргументами CreateInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1411–1414

```
1413 Возвращает GDynamicRHI->RHICreateShaderBundle(CreateInfo)
```

<a id="sym-1515106"></a>

## appDefragmentTexturePool

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1419 · function

```
void appDefragmentTexturePool()
```

AST · строки 1419–1419

```
1419 Пустое тело функции.
```

<a id="sym-1515107"></a>

## appIsPoolTexture

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1424 · function

```
bool appIsPoolTexture(FRHITexture * TextureRHI)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1424–1424

```
1424 Возвращает false
```

<a id="sym-1515108"></a>

## appDumpTextureMemoryStats

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1431 · function

```
void appDumpTextureMemoryStats(const TCHAR *)
```

AST · строки 1431–1431

```
1431 Пустое тело функции.
```

<a id="sym-1515109"></a>

## FRHIGPUUsageFractions::GetUnused

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1452 · function

```
float FRHIGPUUsageFractions::GetUnused()
```

Возвращает результат FMath::Clamp с аргументами 1.0f - CurrentProcessMHz - ExternalProcessesMHz, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1452–1455

```
1454 Возвращает FMath::Clamp(1.0f - CurrentProcessMHz - ExternalProcessesMHz, 0.0f, 1.0f)
```

<a id="sym-1515110"></a>

## IDynamicRHIModule::IsSupported

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1471 · prototype

```
bool IDynamicRHIModule::IsSupported()
```

Явное объявление · строки 1471–1471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515111"></a>

## IDynamicRHIModule::IsSupported

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1473 · function

```
bool IDynamicRHIModule::IsSupported(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

Возвращает результат IsSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1473

```
1473 Возвращает IsSupported()
```

<a id="sym-1515112"></a>

## IDynamicRHIModule::CreateRHI

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1476 · prototype

```
FDynamicRHI * IDynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel=ERHIFeatureLevel::Num)
```

Явное объявление · строки 1476–1476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515113"></a>

## PlatformCreateDynamicRHI

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1483 · prototype

```
FDynamicRHI * PlatformCreateDynamicRHI()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513489)

Комментарий исходника

```
Each platform that utilizes dynamic RHIs should implement this function
Called to create the instance of the dynamic RHI.
```

<a id="sym-1515114"></a>

## GetSelectedDynamicRHIModuleName

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1487 · prototype

```
const TCHAR * GetSelectedDynamicRHIModuleName(bool bCleanup=true)
```

Комментарий исходника

```
Name of the RHI module that will be created when PlatformCreateDynamicRHI is called
NOTE: This function is very slow when called before RHIInit
```

<a id="sym-1515115"></a>

## FScopedRHIThreadOwnership::FScopedRHIThreadOwnership

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1501 · function

```
FScopedRHIThreadOwnership::FScopedRHIThreadOwnership(bool bCondition)
```

AST · строки 1501–1509

```
1502 Инициализирует — : bCondition(bCondition)
1504 Если (bCondition)
1506   Вызывает SCOPED_NAMED_EVENT(RHIAcquireThreadOwnership, FColor::Red)
1507   Вызывает GDynamicRHI->RHIAcquireThreadOwnership()
```

<a id="sym-1515116"></a>

## FScopedRHIThreadOwnership::~FScopedRHIThreadOwnership

Source/Runtime/RHI/Public/DynamicRHI.h, строка 1511 · function

```
FScopedRHIThreadOwnership::~FScopedRHIThreadOwnership()
```

AST · строки 1511–1518

```
1513 Если (bCondition)
1515   Вызывает SCOPED_NAMED_EVENT(RHIReleaseThreadOwnership, FColor::Red)
1516   Вызывает GDynamicRHI->RHIReleaseThreadOwnership()
```

<a id="sym-1515117"></a>

## FGPUDefragAllocator::FSettings::FSettings

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 54 · function

```
FGPUDefragAllocator::FSettings::FSettings()
```

AST · строки 54–59

```
55 Инициализирует — : MaxDefragRelocations(128 * 1024) , MaxDefragDownShift(32 * 1024) , OverlappedBandwidthScale(1)
58 Пустое тело функции.
```

<a id="sym-1515118"></a>

## FGPUDefragAllocator::FMemoryLayoutElement::FMemoryLayoutElement

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 82 · function

```
FGPUDefragAllocator::FMemoryLayoutElement::FMemoryLayoutElement()
```

AST · строки 82–86

```
83 Инициализирует — : Size(0) , Type(MET_Allocated)
85 Пустое тело функции.
```

<a id="sym-1515119"></a>

## FGPUDefragAllocator::FMemoryLayoutElement::FMemoryLayoutElement

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 87 · function

```
FGPUDefragAllocator::FMemoryLayoutElement::FMemoryLayoutElement(int32 InSize,EMemoryElementType InType)
```

AST · строки 87–91

```
88 Инициализирует — : Size(InSize) , Type(InType)
90 Пустое тело функции.
```

<a id="sym-1515120"></a>

## FGPUDefragAllocator::operator <<

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 95 · function

```
FArchive & FGPUDefragAllocator::operator <<(FArchive & Ar,FMemoryLayoutElement & Element)
```

Границы Ctags · строки 95–102

```
97 Операция — Ar << Element.Size
98 Объявляет — uint32 ElementType = Element.Type;
99 Операция — Ar << ElementType
100 Записывает в Element.Type значение EMemoryElementType(ElementType)
101 Возвращает Ar
```

<a id="sym-1515121"></a>

## FGPUDefragAllocator::FRelocationStats::FRelocationStats

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 110 · function

```
FGPUDefragAllocator::FRelocationStats::FRelocationStats()
```

AST · строки 110–118

```
111 Инициализирует — : NumBytesRelocated(0) , NumBytesDownShifted(0) , LargestHoleSize(0) , NumRelocations(0) , NumHoles(0) , NumLockedChunks(0)
117 Пустое тело функции.
```

<a id="sym-1515122"></a>

## FGPUDefragAllocator::FMemoryChunk::FMemoryChunk

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 153 · function

```
FGPUDefragAllocator::FMemoryChunk::FMemoryChunk(uint8 * InBase,int64 InSize,FGPUDefragAllocator & InBestFitAllocator,FMemoryChunk * & ChunkToInsertAfter,TStatId InStat)
```

AST · строки 153–170

```
154 Инициализирует — : Base(InBase) , Size(InSize) , OrigSize(0) , bIsAvailable(false) , LockCount(0) , DefragCounter(0) , BestFitAllocator(InBestFitAllocator) , SyncIndex(0) , SyncSize(0) , UserPayload(0) , Stat(InStat) , bTail(false)
167 Вызывает Link(ChunkToInsertAfter)
169 Вызывает LinkFree(ChunkToInsertAfter)
```

<a id="sym-1515123"></a>

## FGPUDefragAllocator::FMemoryChunk::~FMemoryChunk

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 175 · function

```
FGPUDefragAllocator::FMemoryChunk::~FMemoryChunk()
```

AST · строки 175–181

```
178 Вызывает Unlink()
179 Вызывает UnlinkFree()
```

<a id="sym-1515124"></a>

## FGPUDefragAllocator::FMemoryChunk::IsLocked

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 183 · function

```
bool FGPUDefragAllocator::FMemoryChunk::IsLocked() const
```

AST · строки 183–186

```
185 Возвращает (LockCount != 0)
```

<a id="sym-1515125"></a>

## FGPUDefragAllocator::FMemoryChunk::Link

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 193 · function

```
void FGPUDefragAllocator::FMemoryChunk::Link(FMemoryChunk * & ChunkToInsertAfter)
```

AST · строки 193–216

```
195 Если (ChunkToInsertAfter)
197   Записывает в NextChunk значение ChunkToInsertAfter->NextChunk
198   Записывает в PreviousChunk значение ChunkToInsertAfter
199   Записывает в ChunkToInsertAfter->NextChunk значение this
200   Если (NextChunk)
202     Записывает в NextChunk->PreviousChunk значение this
204   Иначе
206     Записывает в BestFitAllocator.LastChunk значение this
209 Иначе
211   Записывает в PreviousChunk значение nullptr
212   Записывает в NextChunk значение nullptr
213   Записывает в ChunkToInsertAfter значение this
214   Записывает в BestFitAllocator.LastChunk значение this
```

<a id="sym-1515126"></a>

## FGPUDefragAllocator::FMemoryChunk::LinkFree

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 221 · prototype

```
void FGPUDefragAllocator::FMemoryChunk::LinkFree(FMemoryChunk * FirstFreeChunkToSearch)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513328)

Комментарий исходника

```
Inserts this chunk at the head of the free chunk list.
```

<a id="sym-1515127"></a>

## FGPUDefragAllocator::FMemoryChunk::Unlink

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 226 · function

```
void FGPUDefragAllocator::FMemoryChunk::Unlink()
```

AST · строки 226–248

```
228 Если (PreviousChunk)
230   Записывает в PreviousChunk->NextChunk значение NextChunk
232 Иначе
234   Записывает в BestFitAllocator.FirstChunk значение NextChunk
237 Если (NextChunk)
239   Записывает в NextChunk->PreviousChunk значение PreviousChunk
241 Иначе
243   Записывает в BestFitAllocator.LastChunk значение PreviousChunk
246 Записывает в PreviousChunk значение nullptr
247 Записывает в NextChunk значение nullptr
```

<a id="sym-1515128"></a>

## FGPUDefragAllocator::FMemoryChunk::UnlinkFree

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 253 · function

```
void FGPUDefragAllocator::FMemoryChunk::UnlinkFree()
```

AST · строки 253–274

```
255 Вызывает check(bIsAvailable)
256 Записывает в bIsAvailable значение false
258 Если (PreviousFreeChunk)
260   Записывает в PreviousFreeChunk->NextFreeChunk значение NextFreeChunk
262 Иначе
264   Записывает в BestFitAllocator.FirstFreeChunk значение NextFreeChunk
267 Если (NextFreeChunk)
269   Записывает в NextFreeChunk->PreviousFreeChunk значение PreviousFreeChunk
272 Записывает в PreviousFreeChunk значение nullptr
273 Записывает в NextFreeChunk значение nullptr
```

<a id="sym-1515129"></a>

## FGPUDefragAllocator::FMemoryChunk::IsRelocating

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 279 · function

```
bool FGPUDefragAllocator::FMemoryChunk::IsRelocating() const
```

Результат определяет оператор > для левого операнда SyncIndex и правого операнда BestFitAllocator.CompletedSyncIndex.

AST · строки 279–282

```
281 Возвращает SyncIndex > BestFitAllocator.CompletedSyncIndex
```

<a id="sym-1515130"></a>

## FGPUDefragAllocator::FMemoryChunk::GetAvailableSize

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 287 · function

```
int64 FGPUDefragAllocator::FMemoryChunk::GetAvailableSize() const
```

AST · строки 287–297

```
289 Если (bIsAvailable)
291   Возвращает IsRelocating() ? (Size - SyncSize) : Size
293 Иначе
295   Возвращает 0
```

<a id="sym-1515131"></a>

## FGPUDefragAllocator::FMemoryChunk::GetFinalSize

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 302 · prototype

```
int64 FGPUDefragAllocator::FMemoryChunk::GetFinalSize() const
```

[Разбор связанной реализации](symbols-1516.md#sym-1515223)

Комментарий исходника

```
Returns the current size (in uint8s), or the final size if it has a reallocating request.
```

<a id="sym-1515132"></a>

## FGPUDefragAllocator::FMemoryChunk::SetSyncIndex

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 309 · function

```
void FGPUDefragAllocator::FMemoryChunk::SetSyncIndex(uint32 InSyncIndex,int64 InSyncSize)
```

AST · строки 309–313

```
311 Записывает в SyncIndex значение InSyncIndex
312 Записывает в SyncSize значение InSyncSize
```

<a id="sym-1515133"></a>

## FGPUDefragAllocator::FMemoryChunk::GetSyncIndex

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 318 · function

```
uint32 FGPUDefragAllocator::FMemoryChunk::GetSyncIndex() const
```

AST · строки 318–321

```
320 Возвращает SyncIndex
```

<a id="sym-1515134"></a>

## FGPUDefragAllocator::FMemoryChunk::Compare

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 326 · function

```
uint64 FGPUDefragAllocator::FMemoryChunk::Compare(const FMemoryChunk * A,const FMemoryChunk * B)
```

AST · строки 326–329

```
328 Возвращает B->Base - A->Base
```

<a id="sym-1515135"></a>

## FGPUDefragAllocator::FMemoryChunk::operator new

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 333 · prototype

```
void * FGPUDefragAllocator::FMemoryChunk::operator new(size_t Size)
```

Комментарий исходника

```
Custom new/delete
```

<a id="sym-1515136"></a>

## FGPUDefragAllocator::FMemoryChunk::operator delete

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 334 · prototype

```
void FGPUDefragAllocator::FMemoryChunk::operator delete(void * RawMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1515137"></a>

## FGPUDefragAllocator::FGPUDefragAllocator

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 374 · function

```
FGPUDefragAllocator::FGPUDefragAllocator()
```

AST · строки 374–402

```
375 Инициализирует — : MemorySize(0) , MemoryBase(nullptr) , AllocationAlignment(0) , FirstChunk(nullptr) , LastChunk(nullptr) , FirstFreeChunk(nullptr) , TimeSpentInAllocator(0.0) , PaddingWasteSize(0) , AllocatedMemorySize(0) , AvailableMemorySize(0) , PendingMemoryAdjustment(0) , CurrentSyncIndex(1) , CompletedSyncIndex(0) , NumRelocationsInProgress(0) , PlatformSyncFence(0) , CurrentLargestHole(0) , CurrentNumHoles(0) , TotalNumRelocations(0) , TotalNumBytesRelocated(0) , MinLargestHole(MAX_int64) , MaxNumHoles(0) , NumFinishedAsyncReallocations(0) , NumFinishedAsyncAllocations(0) , NumCanceledAsyncRequests(0) , BlockedCycles(0) , NumLockedChunks(0) , bBenchmarkMode(false)
402 Пустое тело функции.
```

<a id="sym-1515138"></a>

## FGPUDefragAllocator::~FGPUDefragAllocator

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 404 · prototype

```
FGPUDefragAllocator::~FGPUDefragAllocator()
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515139"></a>

## FGPUDefragAllocator::Initialize

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 413 · function

```
void FGPUDefragAllocator::Initialize(uint8 * InMemoryBase,int64 InMemorySize,int32 InAllocationAlignment)
```

AST · строки 413–426

```
416 Записывает в MemoryBase значение InMemoryBase
417 Записывает в MemorySize значение InMemorySize
418 Записывает в AllocationAlignment значение InAllocationAlignment
419 Вызывает check(Align(MemoryBase, AllocationAlignment) == MemoryBase)
422 Вызывает FPlatformAtomics::InterlockedExchange(&AvailableMemorySize, MemorySize)
424 Записывает в FirstChunk значение new FMemoryChunk(MemoryBase, MemorySize, *this, FirstChunk, TStatId())
425 Записывает в LastChunk значение FirstChunk
```

<a id="sym-1515140"></a>

## FGPUDefragAllocator::Initialize

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 428 · function

```
void FGPUDefragAllocator::Initialize(uint8 * InMemoryBase,int64 InMemorySize)
```

Передаёт управление Initialize с аргументами InMemoryBase, InMemorySize, 64. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает Initialize(InMemoryBase, InMemorySize, 64)
```

<a id="sym-1515141"></a>

## FGPUDefragAllocator::GetSettings

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 438 · function

```
void FGPUDefragAllocator::GetSettings(FSettings & OutSettings)
```

Выполняет присваивание OutSettings из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 438–441

```
440 Записывает в OutSettings значение Settings
```

<a id="sym-1515142"></a>

## FGPUDefragAllocator::SetSettings

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 448 · function

```
void FGPUDefragAllocator::SetSettings(const FSettings & InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 448–451

```
450 Записывает в Settings значение InSettings
```

<a id="sym-1515143"></a>

## FGPUDefragAllocator::IsInitialized

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 456 · function

```
bool FGPUDefragAllocator::IsInitialized()
```

Результат определяет оператор != для левого операнда MemoryBase и правого операнда nullptr.

AST · строки 456–459

```
458 Возвращает MemoryBase != nullptr
```

<a id="sym-1515144"></a>

## FGPUDefragAllocator::Allocate

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 468 · prototype

```
void * FGPUDefragAllocator::Allocate(int64 AllocationSize,int32 Alignment,TStatId InStat,bool bAllowFailure)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513329)

Комментарий исходника

```
Allocate physical memory.

@param	AllocationSize	Size of allocation
@param	bAllowFailure	Whether to allow allocation failure or not
@return	Pointer to allocated memory
```

<a id="sym-1515145"></a>

## FGPUDefragAllocator::Free

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 475 · prototype

```
void FGPUDefragAllocator::Free(void * Pointer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513332)

Комментарий исходника

```
Frees allocation associated with the specified Pointer.

@param Pointer		Pointer to free.
```

<a id="sym-1515146"></a>

## FGPUDefragAllocator::Lock

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 482 · prototype

```
void FGPUDefragAllocator::Lock(const void * Pointer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513333)

Комментарий исходника

```
Locks an FMemoryChunk

@param Pointer		Pointer indicating which chunk to lock
```

<a id="sym-1515147"></a>

## FGPUDefragAllocator::Unlock

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 489 · prototype

```
void FGPUDefragAllocator::Unlock(const void * Pointer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513334)

Комментарий исходника

```
Unlocks an FMemoryChunk

@param Pointer		Pointer indicating which chunk to unlock
```

<a id="sym-1515148"></a>

## FGPUDefragAllocator::SetUserPayload

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 497 · prototype

```
void FGPUDefragAllocator::SetUserPayload(const void * Pointer,void * UserPayload)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513335)

Комментарий исходника

```
Sets the user payload for an FMemoryChunk

@param Pointer		Pointer indicating a chunk
@param UserPayload	User payload to set
```

<a id="sym-1515149"></a>

## FGPUDefragAllocator::GetUserPayload

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 505 · prototype

```
void * FGPUDefragAllocator::GetUserPayload(const void * Pointer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513336)

Комментарий исходника

```
Returns the user payload for an FMemoryChunk

@param Pointer		Pointer indicating a chunk
return				The chunk's user payload
```

<a id="sym-1515150"></a>

## FGPUDefragAllocator::GetAllocatedSize

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 513 · prototype

```
int64 FGPUDefragAllocator::GetAllocatedSize(void * Pointer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513337)

Комментарий исходника

```
Returns the amount of memory allocated for the specified address.

@param Pointer		Pointer to check.
@return				Number of uint8s allocated
```

<a id="sym-1515151"></a>

## FGPUDefragAllocator::Reallocate

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 523 · prototype

```
void * FGPUDefragAllocator::Reallocate(void * OldBaseAddress,int64 NewSize)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513338)

Комментарий исходника

```
Tries to reallocate texture memory in-place (without relocating),
by adjusting the base address of the allocation but keeping the end address the same.
Note: Newly freed memory due to shrinking won't be available for allocation right away (need GPU sync).

@param	OldBaseAddress	Pointer to the original allocation
@return	New base address if it succeeded, otherwise nullptr
```

<a id="sym-1515152"></a>

## FGPUDefragAllocator::IsValidPoolMemory

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 525 · function

```
bool FGPUDefragAllocator::IsValidPoolMemory(const void * Pointer) const
```

AST · строки 525–528

```
527 Возвращает (Pointer != nullptr) && (Pointer >= MemoryBase) && (Pointer < (MemoryBase + MemorySize))
```

<a id="sym-1515153"></a>

## FGPUDefragAllocator::DumpAllocs

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 545 · prototype

```
void FGPUDefragAllocator::DumpAllocs(FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513359)

Комментарий исходника

```
Dump allocation information.
```

<a id="sym-1515154"></a>

## FGPUDefragAllocator::GetMemoryStats

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 554 · function

```
void FGPUDefragAllocator::GetMemoryStats(int64 & OutAllocatedMemorySize,int64 & OutAvailableMemorySize,int64 & OutPendingMemoryAdjustment,int64 & OutPaddingWasteSize)
```

AST · строки 554–560

```
556 Записывает в OutAllocatedMemorySize значение AllocatedMemorySize
557 Записывает в OutAvailableMemorySize значение AvailableMemorySize
558 Записывает в OutPendingMemoryAdjustment значение PendingMemoryAdjustment
559 Записывает в OutPaddingWasteSize значение PaddingWasteSize
```

<a id="sym-1515155"></a>

## FGPUDefragAllocator::GetTotalSize

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 562 · function

```
int64 FGPUDefragAllocator::GetTotalSize() const
```

AST · строки 562–565

```
564 Возвращает MemorySize
```

<a id="sym-1515156"></a>

## FGPUDefragAllocator::GetLargestAvailableAllocation

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 573 · prototype

```
int32 FGPUDefragAllocator::GetLargestAvailableAllocation(int32 * OutNumFreeChunks=nullptr)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513364)

Комментарий исходника

```
Scans the free chunks and returns the largest size you can allocate.

@param OutNumFreeChunks	Upon return, contains the total number of free chunks. May be nullptr.
@return					The largest size of all free chunks.
```

<a id="sym-1515157"></a>

## FGPUDefragAllocator::GetBlockedCycles

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 578 · function

```
uint32 FGPUDefragAllocator::GetBlockedCycles() const
```

AST · строки 578–581

```
580 Возвращает BlockedCycles
```

<a id="sym-1515158"></a>

## FGPUDefragAllocator::InBenchmarkMode

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 586 · function

```
bool FGPUDefragAllocator::InBenchmarkMode() const
```

AST · строки 586–589

```
588 Возвращает bBenchmarkMode
```

<a id="sym-1515159"></a>

## FGPUDefragAllocator::GetTextureMemoryVisualizeData

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 602 · prototype

```
bool FGPUDefragAllocator::GetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,const int32 PixelSize)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513361)

Комментарий исходника

```
Fills a texture with to visualize the texture pool memory.

@param	TextureData		Start address
@param	SizeX			Number of pixels along X
@param	SizeY			Number of pixels along Y
@param	Pitch			Number of uint8s between each row
@param	PixelSize		Number of uint8s each pixel represents

@return true if successful, false otherwise
```

<a id="sym-1515160"></a>

## FGPUDefragAllocator::GetMemoryLayout

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 604 · prototype

```
void FGPUDefragAllocator::GetMemoryLayout(TArray<FMemoryLayoutElement> & MemoryLayout)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513362)

<a id="sym-1515161"></a>

## FGPUDefragAllocator::GetChunkType

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 606 · prototype

```
EMemoryElementType FGPUDefragAllocator::GetChunkType(FMemoryChunk * Chunk) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513363)

<a id="sym-1515162"></a>

## FGPUDefragAllocator::DefragmentMemory

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 613 · prototype

```
void FGPUDefragAllocator::DefragmentMemory(FRelocationStats & Stats)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513365)

Комментарий исходника

```
Fully defragments the memory and blocks until it's done.

@param Stats			[out] Stats
```

<a id="sym-1515163"></a>

## FGPUDefragAllocator::Tick

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 623 · prototype

```
int32 FGPUDefragAllocator::Tick(FRelocationStats & Stats,bool bPanicDefrag)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513358)

Комментарий исходника

```
Partially defragments the memory and tries to process all async reallocation requests at the same time.
Call this once per frame.

@param Stats			[out] Stats
@param bPanicDefrag	If true, performs a full defrag and ignores all reallocation requests
@return				Num bytes relocated.
```

<a id="sym-1515164"></a>

## FGPUDefragAllocator::FinishAllRelocations

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 630 · prototype

```
bool FGPUDefragAllocator::FinishAllRelocations()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513348)

Комментарий исходника

```
Blocks the calling thread until all relocations and reallocations that were initiated by Tick() have completed.

@return		true if there were any relocations in progress before this call
```

<a id="sym-1515165"></a>

## FGPUDefragAllocator::BlockOnAsyncReallocation

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 637 · prototype

```
void FGPUDefragAllocator::BlockOnAsyncReallocation(FAsyncReallocationRequest * Request)
```

[Разбор связанной реализации](symbols-1516.md#sym-1515225)

Комментарий исходника

```
Blocks the calling thread until the specified request has been completed.

@param Request	Request to wait for. Must be a valid request.
```

<a id="sym-1515166"></a>

## FGPUDefragAllocator::CancelAsyncReallocation

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 648 · prototype

```
void FGPUDefragAllocator::CancelAsyncReallocation(FAsyncReallocationRequest * Request,const void * CurrentBaseAddress)
```

Комментарий исходника

```
Cancels the specified reallocation request.
Note that the allocator doesn't keep track of requests after it's been completed,
so the user must provide the current base address. This may not match any of the
addresses in the (old) request since the memory may have been relocated since then.

@param Request				Request to cancel. Must be a valid request.
@param CurrentBaseAddress	Current baseaddress used by the allocation.
```

<a id="sym-1515167"></a>

## FGPUDefragAllocator::Benchmark

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 661 · prototype

```
void FGPUDefragAllocator::Benchmark(int32 MinChunkSize,int32 MaxChunkSize,float FreeRatio,float LockRatio,bool bFullDefrag,bool bSaveImages,const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513367)

Комментарий исходника

```
Performs a benchmark of the allocator and outputs the result to the log.

@param MinChunkSize	Minimum number of uint8s per random chunk
@param MaxChunkSize	Maximum number of uint8s per random chunk
@param FreeRatio		Free 0.0-1.0 of the memory before benchmarking
@param LockRatio		Lock 0.0-1.0 % of the memory before benchmarking
@param bFullDefrag	Whether to test full defrag (true) or continuous defrag (false)
@param bSaveImages	Whether to save before/after images to hard disk (TexturePoolBenchmark-*.bmp)
@param Filename		[opt] Filename to a previously saved memory layout to use for benchmarking, or nullptr
```

<a id="sym-1515168"></a>

## FGPUDefragAllocator::IsAligned

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 663 · function

```
bool FGPUDefragAllocator::IsAligned(const volatile void * Ptr,const uint32 Alignment)
```

AST · строки 663–666

```
665 Возвращает !(UPTRINT(Ptr) & (Alignment - 1))
```

<a id="sym-1515169"></a>

## FGPUDefragAllocator::GetAllocationAlignment

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 668 · function

```
int32 FGPUDefragAllocator::GetAllocationAlignment() const
```

AST · строки 668–671

```
670 Возвращает AllocationAlignment
```

<a id="sym-1515170"></a>

## FGPUDefragAllocator::FRelocationEntry::FRelocationEntry

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 678 · prototype

```
FGPUDefragAllocator::FRelocationEntry::FRelocationEntry(const uint8 * InOldBase,const uint8 * InNewBase,uint64 InSize,uint64 InSyncIndex)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513327)

<a id="sym-1515171"></a>

## FGPUDefragAllocator::ValidateRelocations

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 686 · prototype

```
void FGPUDefragAllocator::ValidateRelocations(uint8 * UsedBaseAddress,uint64 Size)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513346)

<a id="sym-1515172"></a>

## FGPUDefragAllocator::FMemProtectTracker::FMemProtectTracker

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 694 · function

```
FGPUDefragAllocator::FMemProtectTracker::FMemProtectTracker(const void * InMemory,const void * InUserPayload,uint64 InBlockSize,uint32 InSyncIndex)
```

AST · строки 694–701

```
695 Инициализирует — : Memory(InMemory) , UserPayload(InUserPayload) , BlockSize(InBlockSize) , SyncIndex(InSyncIndex)
699 Пустое тело функции.
```

<a id="sym-1515173"></a>

## FGPUDefragAllocator::SetStaticMemoryPrivileges

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 715 · prototype

```
void FGPUDefragAllocator::SetStaticMemoryPrivileges()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513350)

Комментарий исходника

```
Sets Static memory privileges on blocks that have completed relocations.
```

<a id="sym-1515174"></a>

## FGPUDefragAllocator::PlatformSetNoMemoryPrivileges

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 718 · function

```
void FGPUDefragAllocator::PlatformSetNoMemoryPrivileges(const FMemProtectTracker & Block)
```

Границы Ctags · строки 718–718

```
718 Пустое тело функции.
```

<a id="sym-1515175"></a>

## FGPUDefragAllocator::PlatformSetStandardMemoryPrivileges

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 721 · function

```
void FGPUDefragAllocator::PlatformSetStandardMemoryPrivileges(const FMemProtectTracker & Block)
```

Границы Ctags · строки 721–721

```
721 Пустое тело функции.
```

<a id="sym-1515176"></a>

## FGPUDefragAllocator::PlatformSetStaticMemoryPrivileges

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 724 · function

```
void FGPUDefragAllocator::PlatformSetStaticMemoryPrivileges(const FMemProtectTracker & BlocksToAllow)
```

Границы Ctags · строки 724–724

```
724 Пустое тело функции.
```

<a id="sym-1515177"></a>

## FGPUDefragAllocator::PlatformSetRelocationMemoryPrivileges

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 727 · function

```
void FGPUDefragAllocator::PlatformSetRelocationMemoryPrivileges(const FMemProtectTracker & BlocksToAllow)
```

Границы Ctags · строки 727–727

```
727 Пустое тело функции.
```

<a id="sym-1515178"></a>

## FGPUDefragAllocator::PlatformSetRelocationMemoryPrivileges

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 728 · function

```
void FGPUDefragAllocator::PlatformSetRelocationMemoryPrivileges(const TArray<FMemProtectTracker> & BlocksToRemove)
```

Границы Ctags · строки 728–728

```
728 Пустое тело функции.
```

<a id="sym-1515179"></a>

## FGPUDefragAllocator::PlatformRelocate

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 742 · prototype

```
void FGPUDefragAllocator::PlatformRelocate(void * Dest,const void * Source,int64 Size,void * UserPayload)
```

Явное объявление · строки 742–742

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515180"></a>

## FGPUDefragAllocator::PlatformInsertFence

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 753 · prototype

```
uint64 FGPUDefragAllocator::PlatformInsertFence()
```

Явное объявление · строки 753–753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515181"></a>

## FGPUDefragAllocator::PlatformBlockOnFence

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 761 · prototype

```
void FGPUDefragAllocator::PlatformBlockOnFence(uint64 Fence)
```

Явное объявление · строки 761–761

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515182"></a>

## FGPUDefragAllocator::PlatformCanRelocate

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 770 · prototype

```
bool FGPUDefragAllocator::PlatformCanRelocate(const void * Source,void * UserPayload) const
```

Явное объявление · строки 770–770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515183"></a>

## FGPUDefragAllocator::PlatformNotifyReallocationFinished

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 778 · prototype

```
void FGPUDefragAllocator::PlatformNotifyReallocationFinished(FAsyncReallocationRequest * FinishedRequest,void * UserPayload)
```

Явное объявление · строки 778–778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515184"></a>

## FGPUDefragAllocator::Relocate

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 792 · function

```
void FGPUDefragAllocator::Relocate(FRelocationStats & Stats,FMemoryChunk * Dest,int64 DestOffset,const void * Source,int64 Size,void * UserPayload)
```

AST · строки 792–815

```
794 Вызывает MemoryTrace_ReallocFree((uint64)Source)
795 Вызывает MemoryTrace_ReallocAlloc((uint64)Dest->Base, Size, 4)
796 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAllocMoved(ELLMTracker::Default, Dest->Base, Source))
798 Объявляет — uint8* DestAddr = Dest->Base + DestOffset;
799 Объявляет — int64 MemDistance = (int64)(DestAddr) - (int64)(Source);
800 Объявляет — int64 AbsDistance = FMath::Abs(MemDistance);
801 Объявляет — bool bOverlappedMove = AbsDistance < Size;
803 Если (!bBenchmarkMode)
805   Ветка препроцессора — #if VALIDATE_MEMORY_PROTECTION
806     Вызывает BlocksToProtect.Emplace(DestAddr, UserPayload, Size, CurrentSyncIndex)
807     Вызывает BlocksToProtect.Emplace(Source, UserPayload, Size, CurrentSyncIndex)
809   Вызывает PlatformRelocate(DestAddr, Source, Size, UserPayload)
811 Объявляет — int64 RelocateSize = bOverlappedMove ? (Size * Settings.MaxDefragRelocations) : Size;
812 Записывает в Dest->UserPayload значение UserPayload
813 Обновляет Stats.NumBytesRelocated операцией += с RelocateSize
814 Операция — Stats.NumRelocations++
```

<a id="sym-1515185"></a>

## FGPUDefragAllocator::GetCurrentSyncIndex

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 820 · function

```
uint32 FGPUDefragAllocator::GetCurrentSyncIndex() const
```

AST · строки 820–823

```
822 Возвращает CurrentSyncIndex
```

<a id="sym-1515186"></a>

## FGPUDefragAllocator::PartialDefragmentationFast

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 831 · prototype

```
void FGPUDefragAllocator::PartialDefragmentationFast(FRelocationStats & Stats,double StartTime)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513354)

Комментарий исходника

```
Performs a partial defrag doing fast checks only. Adjacency and freelist walk.

@param Stats			[out] Stats
@param StartTime		Start time, used for limiting the Tick() time
```

<a id="sym-1515187"></a>

## FGPUDefragAllocator::PartialDefragmentationSlow

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 840 · prototype

```
void FGPUDefragAllocator::PartialDefragmentationSlow(FRelocationStats & Stats,double StartTime)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513355)

Комментарий исходника

```
Performs a partial defrag doing slow all chunk search to find used chunks to move that are surrounded by other used chunks
That a freechunk walk won't find.

@param Stats			[out] Stats
@param StartTime		Start time, used for limiting the Tick() time
```

<a id="sym-1515188"></a>

## FGPUDefragAllocator::PartialDefragmentationDownshift

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 849 · prototype

```
void FGPUDefragAllocator::PartialDefragmentationDownshift(FRelocationStats & Stats,double StartTime)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513356)

Комментарий исходника

```
Performs a partial defrag by shifting down memory to fill holes, in a brute-force manner.
Takes consideration to async reallocations, but processes the all memory in order.

@param Stats			[out] Stats
@param StartTime		Start time, used for limiting the Tick() time
```

<a id="sym-1515189"></a>

## FGPUDefragAllocator::FullDefragmentation

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 856 · prototype

```
void FGPUDefragAllocator::FullDefragmentation(FRelocationStats & Stats)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513357)

Комментарий исходника

```
Performs a full defrag and ignores all reallocation requests.

@param Stats			[out] Stats
```

<a id="sym-1515190"></a>

## FGPUDefragAllocator::Grow

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 865 · prototype

```
FMemoryChunk * FGPUDefragAllocator::Grow(FMemoryChunk * Chunk,int64 GrowAmount)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513339)

Комментарий исходника

```
Tries to immediately grow a memory chunk by moving the base address, without relocating any memory.

@param Chunk			Chunk to grow
@param GrowAmount	Number of uint8s to grow by
@return				nullptr if it failed, otherwise the new grown chunk
```

<a id="sym-1515191"></a>

## FGPUDefragAllocator::Shrink

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 875 · prototype

```
FMemoryChunk * FGPUDefragAllocator::Shrink(FMemoryChunk * Chunk,int64 ShrinkAmount)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513340)

Комментарий исходника

```
Immediately shrinks a memory chunk by moving the base address, without relocating any memory.
Always succeeds.

@param Chunk			Chunk to shrink
@param ShrinkAmount	Number of uint8s to shrink by
@return				The new shrunken chunk
```

<a id="sym-1515192"></a>

## FGPUDefragAllocator::CheckForErrors

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 882 · prototype

```
void FGPUDefragAllocator::CheckForErrors(bool bCheckSortedFreeList)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513345)

Комментарий исходника

```
Checks the int32ernal state for errors. (Slow)

@param bCheckSortedFreeList	If true, also checks that the freelist is sorted
```

<a id="sym-1515193"></a>

## FGPUDefragAllocator::CanRelocate

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 891 · prototype

```
bool FGPUDefragAllocator::CanRelocate(const FMemoryChunk * Chunk) const
```

[Разбор связанной реализации](symbols-1516.md#sym-1515224)

Комментарий исходника

```
Returns true if the specified chunk is allowed to relocate at this time.
Will also call PlatformCanRelocate().

@param Chunk		Chunk to check
@return			true if the allocation can be relocated at this time
```

<a id="sym-1515194"></a>

## FGPUDefragAllocator::InsertFence

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 896 · prototype

```
void FGPUDefragAllocator::InsertFence()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513349)

Комментарий исходника

```
Inserts a platform fence and updates the allocator sync index to match.
```

<a id="sym-1515195"></a>

## FGPUDefragAllocator::BlockOnFence

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 901 · prototype

```
void FGPUDefragAllocator::BlockOnFence()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513351)

Комментарий исходника

```
Blocks the calling thread until the current sync fence has been completed.
```

<a id="sym-1515196"></a>

## FGPUDefragAllocator::BlockOnSyncIndex

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 908 · prototype

```
void FGPUDefragAllocator::BlockOnSyncIndex(uint32 SyncIndex)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513352)

Комментарий исходника

```
Blocks the calling thread until the specified sync index has been completed.

@param SyncIndex		Sync index to wait for
```

<a id="sym-1515197"></a>

## FGPUDefragAllocator::Split

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 918 · function

```
void FGPUDefragAllocator::Split(FMemoryChunk * BaseChunk,int64 FirstSize)
```

AST · строки 918–949

```
920 Вызывает check(BaseChunk)
921 Вызывает check(FirstSize < BaseChunk->Size)
922 Вызывает check(FirstSize > 0)
932 Объявляет — int64 SecondSize = BaseChunk->Size - FirstSize;
937 Объявляет — FMemoryChunk* NewFreeChunk = new FMemoryChunk(BaseChunk->Base + FirstSize, SecondSize, *this, BaseChunk, TStatId());
940 Если (BaseChunk->IsRelocating() && BaseChunk->SyncSize > FirstSize)
942   Объявляет — int64 SecondSyncSize = BaseChunk->SyncSize - FirstSize;
943   Вызывает NewFreeChunk->SetSyncIndex(BaseChunk->SyncIndex, SecondSyncSize)
945 Вызывает BaseChunk->SetSyncIndex(BaseChunk->SyncIndex, FMath::Min((int64)FirstSize, BaseChunk->SyncSize))
948 Записывает в BaseChunk->Size значение FirstSize
```

<a id="sym-1515198"></a>

## FGPUDefragAllocator::AllocateChunk

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 960 · prototype

```
FMemoryChunk * FGPUDefragAllocator::AllocateChunk(FMemoryChunk * FreeChunk,int64 AllocationSize,bool bAsync,bool bDoValidation=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513330)

Комментарий исходника

```
Marks the specified chunk as 'allocated' and updates tracking variables.
Splits the chunk if only a portion of it is allocated.

@param FreeChunk			Chunk to allocate
@param AllocationSize	Number of uint8s to allocate
@param bAsync			If true, allows allocating from relocating chunks and maint32ains the free-list sort order.
@return					The memory chunk that was allocated (the original chunk could've been split).
```

<a id="sym-1515199"></a>

## FGPUDefragAllocator::FreeChunk

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 968 · prototype

```
void FGPUDefragAllocator::FreeChunk(FMemoryChunk * Chunk)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513331)

Комментарий исходника

```
Marks the specified chunk as 'free' and updates tracking variables.
Calls LinkFreeChunk() to coalesce adjacent free memory.

@param Chunk						Chunk to free
```

<a id="sym-1515200"></a>

## FGPUDefragAllocator::LinkFreeChunk

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 977 · function

```
void FGPUDefragAllocator::LinkFreeChunk(FMemoryChunk * Chunk)
```

AST · строки 977–984

```
979 Вызывает check(Chunk)
981 Вызывает Chunk->LinkFree(nullptr)
983 Вызывает Coalesce(Chunk)
```

<a id="sym-1515201"></a>

## FGPUDefragAllocator::Coalesce

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 992 · prototype

```
void FGPUDefragAllocator::Coalesce(FMemoryChunk * FreedChunk)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513366)

Комментарий исходника

```
Merges any adjacent free chunks into the specified free chunk.
Doesn't affect the free-list sort order.

@param FreedChunk	Chunk that just became available.
```

<a id="sym-1515202"></a>

## FGPUDefragAllocator::SortFreeList

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1000 · prototype

```
void FGPUDefragAllocator::SortFreeList(int32 & NumFreeChunks,int64 & LargestFreeChunk)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513341)

Комментарий исходника

```
Sorts the freelist based on increasing base address.

@param NumFreeChunks		[out] Number of free chunks
@param LargestFreeChunk	[out] Size of the largest free chunk, in uint8s
```

<a id="sym-1515203"></a>

## FGPUDefragAllocator::FindAdjacent

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1010 · prototype

```
FMemoryChunk * FGPUDefragAllocator::FindAdjacent(FMemoryChunk * UsedChunk,bool bAnyChunkType)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513342)

Комментарий исходника

```
Defrag helper function. Checks if the specified allocation fits within
the adjacent free chunk(s).

@param UsedChunk		Allocated chunk to check for a fit
@param bAnyChunkType	If false, only succeeds if 'UsedChunk' has a reallocation request and fits
@return				Returns 'UsedChunk' if it fits the criteria, otherwise nullptr
```

<a id="sym-1515204"></a>

## FGPUDefragAllocator::FindAdjacentToHole

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1021 · prototype

```
FMemoryChunk * FGPUDefragAllocator::FindAdjacentToHole(FMemoryChunk * FreeChunk)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513343)

Комментарий исходника

```
Searches for an allocated chunk that would fit within the specified free chunk.
The allocated chunk must be adjacent to a free chunk and have a larger
base address than 'FreeChunk'.
Starts searching from the end of the texture pool.

@param FreeChunk		Free chunk we're trying to fill up
@return				Pointer to a suitable chunk, or nullptr
```

<a id="sym-1515205"></a>

## FGPUDefragAllocator::FindAny

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1031 · prototype

```
FMemoryChunk * FGPUDefragAllocator::FindAny(FMemoryChunk * FreeChunk)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513344)

Комментарий исходника

```
Searches for an allocated chunk that would fit within the specified free chunk.
Any chunk that fits and has a larger base address than 'FreeChunk' is accepted.
Starts searching from the end of the texture pool.

@param FreeChunk		Free chunk we're trying to fill up
@return				Pointer to a suitable chunk, or nullptr
```

<a id="sym-1515206"></a>

## FGPUDefragAllocator::RelocateIntoFreeChunk

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1042 · prototype

```
FMemoryChunk * FGPUDefragAllocator::RelocateIntoFreeChunk(FRelocationStats & Stats,FMemoryChunk * FreeChunk,FMemoryChunk * UsedChunk)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513347)

Комментарий исходника

```
Initiates an async relocation of an allocated chunk into a free chunk.
Takes potential reallocation request into account.

@param Stats			[out] Stats
@param FreeChunk		Destination chunk (free memory)
@param UsedChunk		Source chunk (allocated memory)
@return				Next Free chunk to try to fill up
```

<a id="sym-1515207"></a>

## FGPUDefragAllocator::RelocateAllowed

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1044 · prototype

```
FMemoryChunk * FGPUDefragAllocator::RelocateAllowed(FMemoryChunk * FreeChunk,FMemoryChunk * UsedChunk)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513353)

<a id="sym-1515208"></a>

## FScopedGPUDefragLock::FScopedGPUDefragLock

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1129 · function

```
FScopedGPUDefragLock::FScopedGPUDefragLock(FGPUDefragAllocator & InDefragAllocator)
```

AST · строки 1129–1133

```
1130 Инициализирует — : DefragAllocator(InDefragAllocator)
1132 Вызывает DefragAllocator.SynchronizationObject.Lock()
```

<a id="sym-1515209"></a>

## FScopedGPUDefragLock::~FScopedGPUDefragLock

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1135 · function

```
FScopedGPUDefragLock::~FScopedGPUDefragLock()
```

Передаёт управление DefragAllocator.SynchronizationObject.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1135–1138

```
1137 Вызывает DefragAllocator.SynchronizationObject.Unlock()
```

<a id="sym-1515210"></a>

## FAsyncReallocationRequest::FAsyncReallocationRequest

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1158 · function

```
FAsyncReallocationRequest::FAsyncReallocationRequest(void * InCurrentBaseAddress,int32 InNewSize,FThreadSafeCounter * InRequestStatus)
```

AST · строки 1158–1168

```
1159 Инициализирует — : OldAddress(InCurrentBaseAddress) , NewAddress(nullptr) , OldSize(0) // Set by AsyncReallocate() , NewSize(InNewSize) , int32ernalRequestStatus(1) , ExternalRequestStatus(InRequestStatus) , bIsCanceled(false) , MemoryChunk(nullptr)
1167 Пустое тело функции.
```

<a id="sym-1515211"></a>

## FAsyncReallocationRequest::~FAsyncReallocationRequest

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1171 · function

```
FAsyncReallocationRequest::~FAsyncReallocationRequest()
```

AST · строки 1171–1174

```
1173 Вызывает check(!HasStarted() || IsCanceled() || HasCompleted())
```

<a id="sym-1515212"></a>

## FAsyncReallocationRequest::IsAllocation

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1177 · function

```
bool FAsyncReallocationRequest::IsAllocation() const
```

AST · строки 1177–1180

```
1179 Возвращает OldAddress == nullptr && OldSize == 0
```

<a id="sym-1515213"></a>

## FAsyncReallocationRequest::IsReallocation

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1183 · function

```
bool FAsyncReallocationRequest::IsReallocation() const
```

Результат определяет оператор != для левого операнда OldAddress и правого операнда nullptr.

AST · строки 1183–1186

```
1185 Возвращает OldAddress != nullptr
```

<a id="sym-1515214"></a>

## FAsyncReallocationRequest::IsCanceled

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1189 · function

```
bool FAsyncReallocationRequest::IsCanceled() const
```

AST · строки 1189–1192

```
1191 Возвращает bIsCanceled
```

<a id="sym-1515215"></a>

## FAsyncReallocationRequest::HasCompleted

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1195 · function

```
bool FAsyncReallocationRequest::HasCompleted() const
```

AST · строки 1195–1200

```
1197 Объявляет — bool bHasCompleted = int32ernalRequestStatus.GetValue() == 0;
1198 Вызывает check(!bHasCompleted || NewAddress || bIsCanceled)
1199 Возвращает bHasCompleted
```

<a id="sym-1515216"></a>

## FAsyncReallocationRequest::HasStarted

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1203 · function

```
bool FAsyncReallocationRequest::HasStarted() const
```

Выбирает возвращаемое выражение по условию NewAddress. При истинном условии вычисляется true, при ложном — false.

AST · строки 1203–1206

```
1205 Возвращает NewAddress ? true : false
```

<a id="sym-1515217"></a>

## FAsyncReallocationRequest::GetOldBaseAddress

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1209 · function

```
void * FAsyncReallocationRequest::GetOldBaseAddress() const
```

AST · строки 1209–1212

```
1211 Возвращает OldAddress
```

<a id="sym-1515218"></a>

## FAsyncReallocationRequest::GetNewBaseAddress

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1215 · function

```
void * FAsyncReallocationRequest::GetNewBaseAddress() const
```

AST · строки 1215–1218

```
1217 Возвращает NewAddress
```

<a id="sym-1515219"></a>

## FAsyncReallocationRequest::GetNewSize

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1221 · function

```
int32 FAsyncReallocationRequest::GetNewSize() const
```

AST · строки 1221–1224

```
1223 Возвращает NewSize
```

<a id="sym-1515220"></a>

## FAsyncReallocationRequest::FAsyncReallocationRequest

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1228 · function

```
FAsyncReallocationRequest::FAsyncReallocationRequest(const FAsyncReallocationRequest & Other)
```

AST · строки 1228–1228

```
1228 Вызывает FMemory::Memcpy(this, &Other, sizeof(FAsyncReallocationRequest))
```

<a id="sym-1515221"></a>

## FAsyncReallocationRequest::operator =

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1229 · function

```
void FAsyncReallocationRequest::operator =(const FAsyncReallocationRequest & Other)
```

AST · строки 1229–1229

```
1229 Вызывает FMemory::Memcpy(this, &Other, sizeof(FAsyncReallocationRequest))
```

<a id="sym-1515222"></a>

## FAsyncReallocationRequest::MarkCompleted

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1234 · function

```
void FAsyncReallocationRequest::MarkCompleted()
```

AST · строки 1234–1242

```
1236 Вызывает check(int32ernalRequestStatus.GetValue() == 1)
1237 Вызывает int32ernalRequestStatus.Decrement()
1238 Если (ExternalRequestStatus)
1240   Вызывает ExternalRequestStatus->Decrement()
```

<a id="sym-1515223"></a>

## FGPUDefragAllocator::FMemoryChunk::GetFinalSize

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1272 · function

```
int64 FGPUDefragAllocator::FMemoryChunk::GetFinalSize() const
```

Границы Ctags · строки 1272–1275

```
1274 Возвращает Size
```

<a id="sym-1515224"></a>

## FGPUDefragAllocator::CanRelocate

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1284 · function

```
bool FGPUDefragAllocator::CanRelocate(const FMemoryChunk * Chunk) const
```

AST · строки 1284–1299

```
1286 Если (Chunk->IsLocked())
1288   Возвращает false
1291 Если (!bBenchmarkMode)
1293   Возвращает PlatformCanRelocate(Chunk->Base, Chunk->UserPayload)
1295 Иначе
1297   Возвращает true
```

<a id="sym-1515225"></a>

## FGPUDefragAllocator::BlockOnAsyncReallocation

Source/Runtime/RHI/Public/GPUDefragAllocator.h, строка 1306 · function

```
void FGPUDefragAllocator::BlockOnAsyncReallocation(FAsyncReallocationRequest * Request)
```

AST · строки 1306–1313

```
1308 Вызывает check(Request->HasStarted())
1309 Если (!Request->HasCompleted())
1311   Вызывает BlockOnSyncIndex(Request->MemoryChunk->SyncIndex)
```

<a id="sym-1515226"></a>

## UE::RHI::GPUProfiler::FQueue::FQueue

Source/Runtime/RHI/Public/GPUProfiler.h, строка 46 · prototype

```
UE::RHI::GPUProfiler::FQueue::FQueue()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515227"></a>

## UE::RHI::GPUProfiler::FQueue::FQueue

Source/Runtime/RHI/Public/GPUProfiler.h, строка 48 · function

```
UE::RHI::GPUProfiler::FQueue::FQueue(EType Type,uint8 GPU,uint8 Index)
```

AST · строки 48–53

```
49 Инициализирует — : Type (Type) , GPU (GPU) , Index (Index) , Padding(0)
53 Пустое тело функции.
```

<a id="sym-1515228"></a>

## UE::RHI::GPUProfiler::FQueue::operator ==

Source/Runtime/RHI/Public/GPUProfiler.h, строка 55 · function

```
bool UE::RHI::GPUProfiler::FQueue::operator ==(FQueue const & RHS) const
```

Результат определяет оператор == для левого операнда Value и правого операнда RHS.Value.

AST · строки 55–58

```
57 Возвращает Value == RHS.Value
```

<a id="sym-1515229"></a>

## UE::RHI::GPUProfiler::FQueue::operator !=

Source/Runtime/RHI/Public/GPUProfiler.h, строка 60 · function

```
bool UE::RHI::GPUProfiler::FQueue::operator !=(FQueue const & RHS) const
```

AST · строки 60–63

```
62 Возвращает !(*this == RHS)
```

<a id="sym-1515230"></a>

## UE::RHI::GPUProfiler::GetTypeHash

Source/Runtime/RHI/Public/GPUProfiler.h, строка 65 · function

```
uint32 UE::RHI::GPUProfiler::GetTypeHash(FQueue const & Queue)
```

Возвращает результат GetTypeHash с аргументами Queue.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает GetTypeHash(Queue.Value)
```

<a id="sym-1515231"></a>

## UE::RHI::GPUProfiler::FQueue::GetTypeString

Source/Runtime/RHI/Public/GPUProfiler.h, строка 70 · function

```
TCHAR const * UE::RHI::GPUProfiler::FQueue::GetTypeString() const
```

AST · строки 70–80

```
72 Выбор ветви — switch (Type)
74   Ветка EType::Graphics
74     Возвращает TEXT("Graphics")
75   Ветка EType::Compute
75     Возвращает TEXT("Compute")
76   Ветка EType::Copy
76     Возвращает TEXT("Copy")
77   Ветка EType::SwapChain
77     Возвращает TEXT("Swapchain")
78   Ветка default
78     Возвращает TEXT("<unknown>")
```

<a id="sym-1515232"></a>

## UE::RHI::GPUProfiler::FEvent::FFrameBoundary::FFrameBoundary

Source/Runtime/RHI/Public/GPUProfiler.h, строка 115 · prototype

```
UE::RHI::GPUProfiler::FEvent::FFrameBoundary::FFrameBoundary(ERHIPipeline Pipeline,FRHIEndFrameArgs const & Args,uint64 CPUTimestamp)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513371)

<a id="sym-1515233"></a>

## UE::RHI::GPUProfiler::FEvent::FFrameTime::FFrameTime

Source/Runtime/RHI/Public/GPUProfiler.h, строка 125 · function

```
UE::RHI::GPUProfiler::FEvent::FFrameTime::FFrameTime(uint64 InTotalGPUTime)
```

AST · строки 125–127

```
126 Инициализирует — : TotalGPUTime(InTotalGPUTime)
127 Пустое тело функции.
```

<a id="sym-1515234"></a>

## UE::RHI::GPUProfiler::FEvent::FBeginBreadcrumb::FBeginBreadcrumb

Source/Runtime/RHI/Public/GPUProfiler.h, строка 136 · function

```
UE::RHI::GPUProfiler::FEvent::FBeginBreadcrumb::FBeginBreadcrumb(FRHIBreadcrumbNode * Breadcrumb,uint64 GPUTimestampTOP=0)
```

AST · строки 136–139

```
137 Инициализирует — : Breadcrumb(Breadcrumb) , GPUTimestampTOP(GPUTimestampTOP)
139 Пустое тело функции.
```

<a id="sym-1515235"></a>

## UE::RHI::GPUProfiler::FEvent::FEndBreadcrumb::FEndBreadcrumb

Source/Runtime/RHI/Public/GPUProfiler.h, строка 147 · function

```
UE::RHI::GPUProfiler::FEvent::FEndBreadcrumb::FEndBreadcrumb(FRHIBreadcrumbNode * Breadcrumb,uint64 GPUTimestampBOP=0)
```

AST · строки 147–150

```
148 Инициализирует — : Breadcrumb(Breadcrumb) , GPUTimestampBOP(GPUTimestampBOP)
150 Пустое тело функции.
```

<a id="sym-1515236"></a>

## UE::RHI::GPUProfiler::FEvent::FBeginWork::FBeginWork

Source/Runtime/RHI/Public/GPUProfiler.h, строка 163 · function

```
UE::RHI::GPUProfiler::FEvent::FBeginWork::FBeginWork(uint64 CPUTimestamp,uint64 GPUTimestampTOP=0)
```

AST · строки 163–166

```
164 Инициализирует — : CPUTimestamp(CPUTimestamp) , GPUTimestampTOP(GPUTimestampTOP)
166 Пустое тело функции.
```

<a id="sym-1515237"></a>

## UE::RHI::GPUProfiler::FEvent::FEndWork::FEndWork

Source/Runtime/RHI/Public/GPUProfiler.h, строка 174 · function

```
UE::RHI::GPUProfiler::FEvent::FEndWork::FEndWork(uint64 GPUTimestampBOP=0)
```

AST · строки 174–176

```
175 Инициализирует — : GPUTimestampBOP(GPUTimestampBOP)
176 Пустое тело функции.
```

<a id="sym-1515238"></a>

## UE::RHI::GPUProfiler::FEvent::FStats::operator +=

Source/Runtime/RHI/Public/GPUProfiler.h, строка 186 · function

```
FStats & UE::RHI::GPUProfiler::FEvent::FStats::operator +=(FStats const & RHS)
```

Границы Ctags · строки 186–193

```
188 Обновляет NumDraws операцией += с RHS.NumDraws
189 Обновляет NumDispatches операцией += с RHS.NumDispatches
190 Обновляет NumPrimitives операцией += с RHS.NumPrimitives
191 Обновляет NumVertices операцией += с RHS.NumVertices
192 Возвращает *this
```

<a id="sym-1515239"></a>

## UE::RHI::GPUProfiler::FEvent::FStats::operator bool

Source/Runtime/RHI/Public/GPUProfiler.h, строка 195 · function

```
UE::RHI::GPUProfiler::FEvent::FStats::operator bool() const
```

Границы Ctags · строки 195–201

```
197 Возвращает NumDraws > 0 || NumDispatches > 0 || NumPrimitives > 0 || NumVertices > 0
```

<a id="sym-1515240"></a>

## UE::RHI::GPUProfiler::FEvent::FSignalFence::FSignalFence

Source/Runtime/RHI/Public/GPUProfiler.h, строка 218 · function

```
UE::RHI::GPUProfiler::FEvent::FSignalFence::FSignalFence(uint64 CPUTimestamp,uint64 Value)
```

AST · строки 218–221

```
219 Инициализирует — : CPUTimestamp(CPUTimestamp) , Value(Value)
221 Пустое тело функции.
```

<a id="sym-1515241"></a>

## UE::RHI::GPUProfiler::FEvent::FWaitFence::FWaitFence

Source/Runtime/RHI/Public/GPUProfiler.h, строка 236 · function

```
UE::RHI::GPUProfiler::FEvent::FWaitFence::FWaitFence(uint64 CPUTimestamp,uint64 Value,FQueue Queue)
```

AST · строки 236–240

```
237 Инициализирует — : CPUTimestamp(CPUTimestamp) , Value(Value) , Queue(Queue)
240 Пустое тело функции.
```

<a id="sym-1515242"></a>

## UE::RHI::GPUProfiler::FEvent::GetType

Source/Runtime/RHI/Public/GPUProfiler.h, строка 288 · function

```
EType UE::RHI::GPUProfiler::FEvent::GetType() const
```

AST · строки 288–291

```
290 Возвращает static_cast<EType>(Value.GetIndex())
```

<a id="sym-1515243"></a>

## UE::RHI::GPUProfiler::FEvent::FEvent

Source/Runtime/RHI/Public/GPUProfiler.h, строка 294 · function

```
UE::RHI::GPUProfiler::FEvent::FEvent(T const & Value)
```

AST · строки 294–296

```
295 Инициализирует — : Value(TInPlaceType<T>(), Value)
296 Пустое тело функции.
```

<a id="sym-1515244"></a>

## UE::RHI::GPUProfiler::FEvent::FEvent

Source/Runtime/RHI/Public/GPUProfiler.h, строка 298 · prototype

```
UE::RHI::GPUProfiler::FEvent::FEvent(FEvent const &)
```

Явное объявление · строки 298–298

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515245"></a>

## UE::RHI::GPUProfiler::FEvent::FEvent

Source/Runtime/RHI/Public/GPUProfiler.h, строка 299 · prototype

```
UE::RHI::GPUProfiler::FEvent::FEvent(FEvent &&)
```

Явное объявление · строки 299–299

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515246"></a>

## UE::RHI::GPUProfiler::FEventStream::FChunk::operator new

Source/Runtime/RHI/Public/GPUProfiler.h, строка 326 · function

```
void * UE::RHI::GPUProfiler::FEventStream::FChunk::operator new(size_t Size)
```

AST · строки 326–340

```
328 Вызывает check(Size == sizeof(FChunk))
330 Объявляет — void* Memory = MemoryPool.Pop();
331 Если (!Memory)
333   Записывает в Memory значение FMemory::Malloc(sizeof(FChunk), alignof(FChunk))
337 Вызывает FMemory::Memset(Memory, 0xf7, sizeof(FChunk))
339 Возвращает Memory
```

<a id="sym-1515247"></a>

## UE::RHI::GPUProfiler::FEventStream::FChunk::operator delete

Source/Runtime/RHI/Public/GPUProfiler.h, строка 342 · function

```
void UE::RHI::GPUProfiler::FEventStream::FChunk::operator delete(void * Pointer)
```

AST · строки 342–348

```
345 Вызывает FMemory::Memset(Pointer, 0xe5, sizeof(FChunk))
347 Вызывает MemoryPool.Push(Pointer)
```

<a id="sym-1515248"></a>

## UE::RHI::GPUProfiler::FEventStream::FChunk::GetElement

Source/Runtime/RHI/Public/GPUProfiler.h, строка 350 · function

```
FEvent * UE::RHI::GPUProfiler::FEventStream::FChunk::GetElement(uint32 Index)
```

AST · строки 350–353

```
352 Возвращает Elements[Index].GetTypedPtr()
```

<a id="sym-1515249"></a>

## UE::RHI::GPUProfiler::FEventStream::FEventStream

Source/Runtime/RHI/Public/GPUProfiler.h, строка 364 · function

```
UE::RHI::GPUProfiler::FEventStream::FEventStream(FQueue const Queue)
```

AST · строки 364–366

```
365 Инициализирует — : Queue(Queue)
366 Пустое тело функции.
```

<a id="sym-1515250"></a>

## UE::RHI::GPUProfiler::FEventStream::FEventStream

Source/Runtime/RHI/Public/GPUProfiler.h, строка 368 · prototype

```
UE::RHI::GPUProfiler::FEventStream::FEventStream(FEventStream const &)
```

Явное объявление · строки 368–368

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515251"></a>

## UE::RHI::GPUProfiler::FEventStream::FEventStream

Source/Runtime/RHI/Public/GPUProfiler.h, строка 370 · function

```
UE::RHI::GPUProfiler::FEventStream::FEventStream(FEventStream && Other)
```

AST · строки 370–377

```
371 Инициализирует — : First (Other.First) , Current(Other.Current) , Queue (Other.Queue)
375 Записывает в Other.First значение nullptr
376 Записывает в Other.Current значение nullptr
```

<a id="sym-1515252"></a>

## UE::RHI::GPUProfiler::FEventStream::~FEventStream

Source/Runtime/RHI/Public/GPUProfiler.h, строка 379 · function

```
UE::RHI::GPUProfiler::FEventStream::~FEventStream()
```

AST · строки 379–387

```
381 Цикл с условием — while (First)
383   Объявляет — FChunk* Next = First->Header.Next;
384   Операция — delete First
385   Записывает в First значение Next
```

<a id="sym-1515253"></a>

## UE::RHI::GPUProfiler::FEventStream::Emplace

Source/Runtime/RHI/Public/GPUProfiler.h, строка 390 · function

```
TEventType & UE::RHI::GPUProfiler::FEventStream::Emplace(TArgs &&...Args)
```

Границы Ctags · строки 390–432

```
392 Операция — static_assert(std::is_trivially_destructible_v<TEventType>, "Destructors are not called on GPU profiler events, so the types must be trivially destructible.");
394 Если (!Current)
396   Записывает в Current значение new FChunk
397   Если (!First)
399     Записывает в First значение Current
403 Если (Current->Header.Num >= FChunk::MaxEventsPerChunk)
405   Объявляет — FChunk* NewChunk = new FChunk;
406   Записывает в Current->Header.Next значение NewChunk
407   Записывает в Current значение NewChunk
410 Объявляет — FEvent* Event = Current->GetElement(Current->Header.Num++);
411 Операция — new (Event) FEvent(TEventType(Forward<TArgs>(Args)...))
413 Объявляет — TEventType& Data = Event->Value.Get<TEventType>();
415 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
416   Если ( std::is_same_v<UE::RHI::GPUProfiler::FEvent::FBeginBreadcrumb, TEventType> || std::is_same_v<UE::RHI::GPUProfiler::FEvent::FEndBreadcrumb , TEventType> || std::is_same_v<UE::RHI::GPUProfiler::FEvent::FFrameBoundary , TEventType> )
422     Если (Data.Breadcrumb)
426       Вызывает Current->Header.BreadcrumbAllocators.AddUnique(Data.Breadcrumb->Allocator)
431 Возвращает Data
```

<a id="sym-1515254"></a>

## UE::RHI::GPUProfiler::FEventStream::IsEmpty

Source/Runtime/RHI/Public/GPUProfiler.h, строка 434 · function

```
bool UE::RHI::GPUProfiler::FEventStream::IsEmpty() const
```

Результат определяет оператор == для левого операнда First и правого операнда nullptr.

AST · строки 434–437

```
436 Возвращает First == nullptr
```

<a id="sym-1515255"></a>

## UE::RHI::GPUProfiler::FEventStream::Append

Source/Runtime/RHI/Public/GPUProfiler.h, строка 439 · function

```
void UE::RHI::GPUProfiler::FEventStream::Append(FEventStream && Other)
```

AST · строки 439–456

```
441 Вызывает check(Queue == Other.Queue)
443 Если (IsEmpty())
445   Записывает в Current значение Other.Current
446   Записывает в First значение Other.First
448 Иначе
448   Если (!Other.IsEmpty())
450     Записывает в Current->Header.Next значение Other.First
451     Записывает в Current значение Other.Current
454 Записывает в Other.Current значение nullptr
455 Записывает в Other.First значение nullptr
```

<a id="sym-1515256"></a>

## UE::RHI::GPUProfiler::FEventStream::Peek

Source/Runtime/RHI/Public/GPUProfiler.h, строка 461 · prototype

```
FEvent const * UE::RHI::GPUProfiler::FEventStream::Peek() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513372)

<a id="sym-1515257"></a>

## UE::RHI::GPUProfiler::FEventStream::Pop

Source/Runtime/RHI/Public/GPUProfiler.h, строка 462 · prototype

```
void UE::RHI::GPUProfiler::FEventStream::Pop()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513373)

<a id="sym-1515258"></a>

## UE::RHI::GPUProfiler::ProcessEvents

Source/Runtime/RHI/Public/GPUProfiler.h, строка 465 · prototype

```
void UE::RHI::GPUProfiler::ProcessEvents(TArrayView<FEventStream> EventStreams)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513454)

<a id="sym-1515259"></a>

## UE::RHI::GPUProfiler::InitializeQueues

Source/Runtime/RHI/Public/GPUProfiler.h, строка 466 · prototype

```
void UE::RHI::GPUProfiler::InitializeQueues(TConstArrayView<FQueue> Queues)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513455)

<a id="sym-1515260"></a>

## UE::RHI::GPUProfiler::FGPUStat::GetIDString

Source/Runtime/RHI/Public/GPUProfiler.h, строка 487 · prototype

```
FString UE::RHI::GPUProfiler::FGPUStat::GetIDString(FQueue Queue,bool bFriendly)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513404)

<a id="sym-1515261"></a>

## UE::RHI::GPUProfiler::FGPUStat::GetTypeString

Source/Runtime/RHI/Public/GPUProfiler.h, строка 488 · prototype

```
TCHAR const * UE::RHI::GPUProfiler::FGPUStat::GetTypeString(EType Type)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513403)

<a id="sym-1515262"></a>

## UE::RHI::GPUProfiler::FGPUStat::FStatCategory::FStatCategory

Source/Runtime/RHI/Public/GPUProfiler.h, строка 495 · prototype

```
UE::RHI::GPUProfiler::FGPUStat::FStatCategory::FStatCategory(FQueue Queue)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513406)

<a id="sym-1515263"></a>

## UE::RHI::GPUProfiler::FGPUStat::GetStatInstance

Source/Runtime/RHI/Public/GPUProfiler.h, строка 515 · prototype

```
FStatInstance::FInner & UE::RHI::GPUProfiler::FGPUStat::GetStatInstance(FQueue Queue,EType Type)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513405)

<a id="sym-1515264"></a>

## UE::RHI::GPUProfiler::FGPUStat::FGPUStat

Source/Runtime/RHI/Public/GPUProfiler.h, строка 521 · function

```
UE::RHI::GPUProfiler::FGPUStat::FGPUStat(TCHAR const * StatName,TCHAR const * DisplayName,FRHIDrawStatsCategory const * DrawStatsCategory)
```

AST · строки 521–525

```
522 Инициализирует — : StatName (StatName) , DisplayName (DisplayName) , DrawStatsCategory(DrawStatsCategory)
525 Пустое тело функции.
```

<a id="sym-1515265"></a>

## UE::RHI::GPUProfiler::FGPUStat::~FGPUStat

Source/Runtime/RHI/Public/GPUProfiler.h, строка 527 · prototype

```
UE::RHI::GPUProfiler::FGPUStat::~FGPUStat()
```

Явное объявление · строки 527–527

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515266"></a>

## UE::RHI::GPUProfiler::FGPUStat::OnTimingResults

Source/Runtime/RHI/Public/GPUProfiler.h, строка 535 · function

```
EOnTimingResultsAction UE::RHI::GPUProfiler::FGPUStat::OnTimingResults(FQueue Queue,double BusyMs,double IdleMs,double WaitMs)
```

AST · строки 535–535

```
535 Возвращает EOnTimingResultsAction::Keep
```

<a id="sym-1515267"></a>

## UE::RHI::GPUProfiler::FGPUStat::GetStatId

Source/Runtime/RHI/Public/GPUProfiler.h, строка 538 · prototype

```
TStatId UE::RHI::GPUProfiler::FGPUStat::GetStatId(FQueue Queue,EType Type)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513407)

<a id="sym-1515268"></a>

## UE::RHI::GPUProfiler::TGPUStat::TGPUStat

Source/Runtime/RHI/Public/GPUProfiler.h, строка 545 · function

```
UE::RHI::GPUProfiler::TGPUStat::TGPUStat(FRHIDrawStatsCategory const * DrawStatsCategory=nullptr)
```

AST · строки 545–547

```
546 Инициализирует — : FGPUStat(TNameProvider::GetStatName(), TNameProvider::GetDisplayName(), DrawStatsCategory)
547 Пустое тело функции.
```

<a id="sym-1515269"></a>

## UE::RHI::GPUProfiler::TGPUStatWithDrawcallCategory::TGPUStatWithDrawcallCategory

Source/Runtime/RHI/Public/GPUProfiler.h, строка 556 · function

```
UE::RHI::GPUProfiler::TGPUStatWithDrawcallCategory::TGPUStatWithDrawcallCategory()
```

AST · строки 556–559

```
557 Инициализирует — : TGPUStat<TNameProvider>(&DrawStatsCategory) , DrawStatsCategory(FName(TNameProvider::GetStatName()))
559 Пустое тело функции.
```

<a id="sym-1515270"></a>

## UE::RHI::GPUProfiler::IsProfiling

Source/Runtime/RHI/Public/GPUProfiler.h, строка 563 · prototype

```
bool UE::RHI::GPUProfiler::IsProfiling()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513457)

<a id="sym-1515271"></a>

## UE::RHI::GPUProfiler::ShouldProfileNextFrame

Source/Runtime/RHI/Public/GPUProfiler.h, строка 565 · prototype

```
bool UE::RHI::GPUProfiler::ShouldProfileNextFrame()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513458)

<a id="sym-1515272"></a>

## FRHIGPUFrameTimeHistory::FState::PopFrameCycles

Source/Runtime/RHI/Public/GPUProfiler.h, строка 599 · prototype

```
EResult FRHIGPUFrameTimeHistory::FState::PopFrameCycles(uint64 & OutCycles64)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513459)

<a id="sym-1515273"></a>

## FRHIGPUFrameTimeHistory::PopFrameCycles

Source/Runtime/RHI/Public/GPUProfiler.h, строка 611 · prototype

```
EResult FRHIGPUFrameTimeHistory::PopFrameCycles(FState & State,uint64 & OutCycles64)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513460)

<a id="sym-1515274"></a>

## FRHIGPUFrameTimeHistory::PushFrameCycles

Source/Runtime/RHI/Public/GPUProfiler.h, строка 615 · prototype

```
void FRHIGPUFrameTimeHistory::PushFrameCycles(double GPUFrequency,uint64 GPUCycles)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513461)

Комментарий исходника

```
Called by platform RHIs to submit new GPU timing data
```

<a id="sym-1515275"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::FMetadataSerializer

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 25 · prototype

```
UE::RHI::GPUProfiler::FMetadataSerializer::FMetadataSerializer()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513476)

<a id="sym-1515276"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::~FMetadataSerializer

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 26 · prototype

```
UE::RHI::GPUProfiler::FMetadataSerializer::~FMetadataSerializer()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513477)

<a id="sym-1515277"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 28 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const ANSICHAR * Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513478)

<a id="sym-1515278"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 29 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const WIDECHAR * Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513479)

<a id="sym-1515279"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 30 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const UTF8CHAR * Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513480)

<a id="sym-1515280"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 31 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(uint64 Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513481)

<a id="sym-1515281"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 32 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(int64 Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513482)

<a id="sym-1515282"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 33 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(bool Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513484)

<a id="sym-1515283"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 34 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const FName & Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513485)

<a id="sym-1515284"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 35 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const FString & Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513487)

<a id="sym-1515285"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 36 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const FDebugName & Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513486)

<a id="sym-1515286"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 37 · prototype

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(double Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513483)

<a id="sym-1515287"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 39 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(int32 Value)
```

AST · строки 39–42

```
41 Вызывает AppendValue((int64)Value)
```

<a id="sym-1515288"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 43 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(int16 Value)
```

AST · строки 43–46

```
45 Вызывает AppendValue((int64)Value)
```

<a id="sym-1515289"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 47 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(int8 Value)
```

AST · строки 47–50

```
49 Вызывает AppendValue((int64)Value)
```

<a id="sym-1515290"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 51 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(uint32 Value)
```

AST · строки 51–54

```
53 Вызывает AppendValue((uint64)Value)
```

<a id="sym-1515291"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 55 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(uint16 Value)
```

AST · строки 55–58

```
57 Вызывает AppendValue((uint64)Value)
```

<a id="sym-1515292"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 59 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(uint8 Value)
```

AST · строки 59–62

```
61 Вызывает AppendValue((uint64)Value)
```

<a id="sym-1515293"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 64 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(float Value)
```

AST · строки 64–67

```
66 Вызывает AppendValue((double)Value)
```

<a id="sym-1515294"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::GetData

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 69 · function

```
const TArray<uint8> & UE::RHI::GPUProfiler::FMetadataSerializer::GetData() const
```

Границы Ctags · строки 69–69

```
69 Возвращает CborData
```

<a id="sym-1515295"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::InternalBreadcrumbSpec

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 82 · prototype

```
uint32 UE::RHI::GPUProfiler::FGpuProfilerTrace::InternalBreadcrumbSpec(const TCHAR * StaticName,const TCHAR * NameFormat,const TArray<uint8> & FieldNames)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513473)

<a id="sym-1515296"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::IsAvailable

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 91 · prototype

```
bool UE::RHI::GPUProfiler::FGpuProfilerTrace::IsAvailable()
```

Комментарий исходника

```
Returns true if the Gpu channel is enabled.
```

<a id="sym-1515297"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::Initialize

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 96 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::Initialize()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513464)

Комментарий исходника

```
Initialize Gpu Profiling Trace. Must only be called once.
```

<a id="sym-1515298"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::InitializeQueue

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 101 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::InitializeQueue(uint32 QueueId,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513465)

Комментарий исходника

```
Trace an initialization event for a Gpu Queue.
```

<a id="sym-1515299"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::FrameBoundary

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 106 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::FrameBoundary(uint32 QueueId,uint32 FrameId)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513466)

Комментарий исходника

```
Trace a frame boundary for a Gpu Queue.
```

<a id="sym-1515300"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::BreadcrumbSpec

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 112 · function

```
uint32 UE::RHI::GPUProfiler::FGpuProfilerTrace::BreadcrumbSpec(const TCHAR * StaticName,const TCHAR * NameFormat,const std::array<const TCHAR *,Size> & FieldNames)
```

AST · строки 112–121

```
114 Объявляет — FMetadataSerializer Serializer;
115 Перебор — for (const TCHAR* FieldName : FieldNames)
117   Вызывает Serializer.AppendValue(FieldName)
120 Возвращает InternalBreadcrumbSpec(StaticName, NameFormat, Serializer.GetData())
```

<a id="sym-1515301"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginBreadcrumb

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 123 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginBreadcrumb(uint32 SpecId,uint32 QueueId,uint64 GPUTimestampTOP,const TArray<uint8> & CborData)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513474)

<a id="sym-1515302"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::EndBreadcrumb

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 128 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::EndBreadcrumb(uint32 QueueId,uint64 GPUTimestampBOP)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513475)

Комментарий исходника

```
Trace the end of a breadcrumb on a Gpu Queue.
```

<a id="sym-1515303"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginWork

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 133 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginWork(uint32 QueueId,uint64 GPUTimestampTOP,uint64 CPUTimestamp)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513467)

Комментарий исходника

```
Trace the start of a work event on a Gpu Queue.
```

<a id="sym-1515304"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::EndWork

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 138 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::EndWork(uint32 QueueId,uint64 GPUTimestampBOP)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513468)

Комментарий исходника

```
Trace the end of a work event on a Gpu Queue.
```

<a id="sym-1515305"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::TraceWait

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 143 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::TraceWait(uint32 QueueId,uint64 StartTime,uint64 EndTime)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513469)

Комментарий исходника

```
Trace a wait event on a Gpu Queue.
```

<a id="sym-1515306"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::Stats

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 148 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::Stats(uint32 QueueId,uint32 NumDraws,uint32 NumPrimitives)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513470)

Комментарий исходника

```
Trace Gpu stats.
```

<a id="sym-1515307"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::SignalFence

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 153 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::SignalFence(uint32 QueueId,uint64 ResolvedTimestamp,uint64 Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513471)

Комментарий исходника

```
Trace a signal fence event on a Gpu Queue.
```

<a id="sym-1515308"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::WaitFence

Source/Runtime/RHI/Public/GpuProfilerTrace.h, строка 158 · prototype

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::WaitFence(uint32 QueueId,uint64 ResolvedTimestamp,uint32 QueueToWaitForId,uint64 Value)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513472)

Комментарий исходника

```
Trace a wait fence event on a Gpu Queue.
```

<a id="sym-1515309"></a>

## FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING

Source/Runtime/RHI/Public/IOS/IOSDataDrivenShaderPlatformInfo.inl, строка 8 · prototype

```
FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING(GetTargetsTiledGPU,true)
```

[Одноимённые определения макроса](macros.md#macro-636)

<a id="sym-1515310"></a>

## FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING

Source/Runtime/RHI/Public/IOS/IOSDataDrivenShaderPlatformInfo.inl, строка 9 · prototype

```
FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING(GetSupportsUniformBufferObjects,false)
```

[Одноимённые определения макроса](macros.md#macro-636)

<a id="sym-1515311"></a>

## FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING

Source/Runtime/RHI/Public/IOS/IOSDataDrivenShaderPlatformInfo.inl, строка 10 · prototype

```
FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING(GetSupportsManualVertexFetch,false)
```

[Одноимённые определения макроса](macros.md#macro-636)

<a id="sym-1515312"></a>

## FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING_WITH_RETURN_TYPE

Source/Runtime/RHI/Public/IOS/IOSDataDrivenShaderPlatformInfo.inl, строка 13 · prototype

```
FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING_WITH_RETURN_TYPE(ERHIFeatureLevel::Type,GetMaxFeatureLevel,FStaticFeatureLevel (UE_IOS_STATIC_FEATURE_LEVEL))
```

[Одноимённые определения макроса](macros.md#macro-637)

<a id="sym-1515313"></a>

## FStaticFeatureLevel::FStaticFeatureLevel

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 13 · function

```
FStaticFeatureLevel::FStaticFeatureLevel(const ERHIFeatureLevel::Type InFeatureLevel)
```

Передаёт управление checkSlow с аргументами InFeatureLevel == UE_IOS_STATIC_FEATURE_LEVEL. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает checkSlow(InFeatureLevel == UE_IOS_STATIC_FEATURE_LEVEL)
```

<a id="sym-1515314"></a>

## FStaticFeatureLevel::FStaticFeatureLevel

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 18 · function

```
FStaticFeatureLevel::FStaticFeatureLevel(const TEnumAsByte<ERHIFeatureLevel::Type> InFeatureLevel)
```

AST · строки 18–21

```
20 Вызывает checkSlow(InFeatureLevel.GetValue() == UE_IOS_STATIC_FEATURE_LEVEL)
```

<a id="sym-1515315"></a>

## FStaticFeatureLevel::operator ERHIFeatureLevel::Type

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 23 · function

```
FStaticFeatureLevel::operator ERHIFeatureLevel::Type() const
```

Границы Ctags · строки 23–26

```
25 Возвращает UE_IOS_STATIC_FEATURE_LEVEL
```

<a id="sym-1515316"></a>

## FStaticFeatureLevel::operator ==

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 28 · function

```
bool FStaticFeatureLevel::operator ==(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор == для левого операнда Other и правого операнда UE_IOS_STATIC_FEATURE_LEVEL.

AST · строки 28–31

```
30 Возвращает Other == UE_IOS_STATIC_FEATURE_LEVEL
```

<a id="sym-1515317"></a>

## FStaticFeatureLevel::operator !=

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 33 · function

```
bool FStaticFeatureLevel::operator !=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор != для левого операнда Other и правого операнда UE_IOS_STATIC_FEATURE_LEVEL.

AST · строки 33–36

```
35 Возвращает Other != UE_IOS_STATIC_FEATURE_LEVEL
```

<a id="sym-1515318"></a>

## FStaticFeatureLevel::operator <=

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 38 · function

```
bool FStaticFeatureLevel::operator <=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор <= для левого операнда UE_IOS_STATIC_FEATURE_LEVEL и правого операнда Other.

AST · строки 38–41

```
40 Возвращает UE_IOS_STATIC_FEATURE_LEVEL <= Other
```

<a id="sym-1515319"></a>

## FStaticFeatureLevel::operator <

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 43 · function

```
bool FStaticFeatureLevel::operator <(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор < для левого операнда UE_IOS_STATIC_FEATURE_LEVEL и правого операнда Other.

AST · строки 43–46

```
45 Возвращает UE_IOS_STATIC_FEATURE_LEVEL < Other
```

<a id="sym-1515320"></a>

## FStaticFeatureLevel::operator >=

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 48 · function

```
bool FStaticFeatureLevel::operator >=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор >= для левого операнда UE_IOS_STATIC_FEATURE_LEVEL и правого операнда Other.

AST · строки 48–51

```
50 Возвращает UE_IOS_STATIC_FEATURE_LEVEL >= Other
```

<a id="sym-1515321"></a>

## FStaticFeatureLevel::operator >

Source/Runtime/RHI/Public/IOS/IOSStaticFeatureLevel.inl, строка 53 · function

```
bool FStaticFeatureLevel::operator >(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор > для левого операнда UE_IOS_STATIC_FEATURE_LEVEL и правого операнда Other.

AST · строки 53–56

```
55 Возвращает UE_IOS_STATIC_FEATURE_LEVEL > Other
```

<a id="sym-1515322"></a>

## FStaticShaderPlatform::FStaticShaderPlatform

Source/Runtime/RHI/Public/IOS/IOSStaticShaderPlatform.inl, строка 21 · function

```
FStaticShaderPlatform::FStaticShaderPlatform(const EShaderPlatform InPlatform)
```

Передаёт управление checkSlow с аргументами UE_IOS_STATIC_SHADER_PLATFORM == InPlatform. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает checkSlow(UE_IOS_STATIC_SHADER_PLATFORM == InPlatform)
```

<a id="sym-1515323"></a>

## FStaticShaderPlatform::operator EShaderPlatform

Source/Runtime/RHI/Public/IOS/IOSStaticShaderPlatform.inl, строка 26 · function

```
FStaticShaderPlatform::operator EShaderPlatform() const
```

Границы Ctags · строки 26–29

```
28 Возвращает UE_IOS_STATIC_SHADER_PLATFORM
```

<a id="sym-1515324"></a>

## FStaticShaderPlatform::operator ==

Source/Runtime/RHI/Public/IOS/IOSStaticShaderPlatform.inl, строка 31 · function

```
bool FStaticShaderPlatform::operator ==(const EShaderPlatform Other) const
```

Результат определяет оператор == для левого операнда Other и правого операнда UE_IOS_STATIC_SHADER_PLATFORM.

AST · строки 31–34

```
33 Возвращает Other == UE_IOS_STATIC_SHADER_PLATFORM
```

<a id="sym-1515325"></a>

## FStaticShaderPlatform::operator !=

Source/Runtime/RHI/Public/IOS/IOSStaticShaderPlatform.inl, строка 36 · function

```
bool FStaticShaderPlatform::operator !=(const EShaderPlatform Other) const
```

Результат определяет оператор != для левого операнда Other и правого операнда UE_IOS_STATIC_SHADER_PLATFORM.

AST · строки 36–39

```
38 Возвращает Other != UE_IOS_STATIC_SHADER_PLATFORM
```

<a id="sym-1515326"></a>

## FRHIGPUMask::GetMask

Source/Runtime/RHI/Public/MultiGPU.h, строка 37 · function

```
GPUMASK_CONSTEXPR uint32 FRHIGPUMask::GetMask() const
```

AST · строки 37–40

```
39 Возвращает GPUMask
```

<a id="sym-1515327"></a>

## FRHIGPUMask::FRHIGPUMask

Source/Runtime/RHI/Public/MultiGPU.h, строка 50 · function

```
GPUMASK_CONSTEXPR FRHIGPUMask::FRHIGPUMask(uint32 InGPUMask)
```

AST · строки 50–54

```
51 Инициализирует — : GPUMask(InGPUMask)
53 Вызывает checkSlow(InGPUMask != 0)
```

<a id="sym-1515328"></a>

## FRHIGPUMask::FRHIGPUMask

Source/Runtime/RHI/Public/MultiGPU.h, строка 56 · function

```
GPUMASK_CONSTEXPR FRHIGPUMask::FRHIGPUMask(uint32 InGPUMask)
```

Передаёт управление checkSlow с аргументами InGPUMask == 1. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает checkSlow(InGPUMask == 1)
```

<a id="sym-1515329"></a>

## FRHIGPUMask::FRHIGPUMask

Source/Runtime/RHI/Public/MultiGPU.h, строка 63 · function

```
GPUMASK_CONSTEXPR FRHIGPUMask::FRHIGPUMask()
```

AST · строки 63–66

```
65 Пустое тело функции.
```

<a id="sym-1515330"></a>

## FRHIGPUMask::ToIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 69 · function

```
uint32 FRHIGPUMask::ToIndex() const
```

AST · строки 69–73

```
71 Вызывает checkSlow(HasSingleIndex())
72 Возвращает FMath::CountTrailingZeros(GetMask())
```

<a id="sym-1515331"></a>

## FRHIGPUMask::HasSingleIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 75 · function

```
SGPU_CONSTEXPR bool FRHIGPUMask::HasSingleIndex() const
```

AST · строки 75–78

```
77 Возвращает FMath::IsPowerOfTwo(GetMask())
```

<a id="sym-1515332"></a>

## FRHIGPUMask::GetNumActive

Source/Runtime/RHI/Public/MultiGPU.h, строка 80 · function

```
SGPU_CONSTEXPR uint32 FRHIGPUMask::GetNumActive() const
```

AST · строки 80–83

```
82 Возвращает FPlatformMath::CountBits(GetMask())
```

<a id="sym-1515333"></a>

## FRHIGPUMask::GetLastIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 85 · function

```
SGPU_CONSTEXPR uint32 FRHIGPUMask::GetLastIndex() const
```

AST · строки 85–88

```
87 Возвращает FPlatformMath::FloorLog2(GetMask())
```

<a id="sym-1515334"></a>

## FRHIGPUMask::GetFirstIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 90 · function

```
SGPU_CONSTEXPR uint32 FRHIGPUMask::GetFirstIndex() const
```

AST · строки 90–93

```
92 Возвращает FPlatformMath::CountTrailingZeros(GetMask())
```

<a id="sym-1515335"></a>

## FRHIGPUMask::ToIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 95 · function

```
uint32 FRHIGPUMask::ToIndex() const
```

AST · строки 95–98

```
97 Возвращает 0
```

<a id="sym-1515336"></a>

## FRHIGPUMask::HasSingleIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 100 · function

```
bool FRHIGPUMask::HasSingleIndex() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–103

```
102 Возвращает true
```

<a id="sym-1515337"></a>

## FRHIGPUMask::GetNumActive

Source/Runtime/RHI/Public/MultiGPU.h, строка 105 · function

```
uint32 FRHIGPUMask::GetNumActive() const
```

AST · строки 105–108

```
107 Возвращает 1
```

<a id="sym-1515338"></a>

## FRHIGPUMask::GetLastIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 110 · function

```
uint32 FRHIGPUMask::GetLastIndex() const
```

AST · строки 110–113

```
112 Возвращает 0
```

<a id="sym-1515339"></a>

## FRHIGPUMask::GetFirstIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 115 · function

```
uint32 FRHIGPUMask::GetFirstIndex() const
```

AST · строки 115–118

```
117 Возвращает 0
```

<a id="sym-1515340"></a>

## FRHIGPUMask::Contains

Source/Runtime/RHI/Public/MultiGPU.h, строка 121 · function

```
SGPU_CONSTEXPR bool FRHIGPUMask::Contains(uint32 GPUIndex) const
```

AST · строки 121–124

```
123 Возвращает (GetMask() & (1 << GPUIndex)) != 0
```

<a id="sym-1515341"></a>

## FRHIGPUMask::ContainsAll

Source/Runtime/RHI/Public/MultiGPU.h, строка 126 · function

```
SGPU_CONSTEXPR bool FRHIGPUMask::ContainsAll(FRHIGPUMask Rhs) const
```

AST · строки 126–129

```
128 Возвращает (GetMask() & Rhs.GetMask()) == Rhs.GetMask()
```

<a id="sym-1515342"></a>

## FRHIGPUMask::Intersects

Source/Runtime/RHI/Public/MultiGPU.h, строка 131 · function

```
SGPU_CONSTEXPR bool FRHIGPUMask::Intersects(FRHIGPUMask Rhs) const
```

AST · строки 131–134

```
133 Возвращает (GetMask() & Rhs.GetMask()) != 0
```

<a id="sym-1515343"></a>

## FRHIGPUMask::operator ==

Source/Runtime/RHI/Public/MultiGPU.h, строка 136 · function

```
SGPU_CONSTEXPR bool FRHIGPUMask::operator ==(FRHIGPUMask Rhs) const
```

AST · строки 136–139

```
138 Возвращает GetMask() == Rhs.GetMask()
```

<a id="sym-1515344"></a>

## FRHIGPUMask::operator !=

Source/Runtime/RHI/Public/MultiGPU.h, строка 141 · function

```
SGPU_CONSTEXPR bool FRHIGPUMask::operator !=(FRHIGPUMask Rhs) const
```

AST · строки 141–144

```
143 Возвращает GetMask() != Rhs.GetMask()
```

<a id="sym-1515345"></a>

## FRHIGPUMask::operator |=

Source/Runtime/RHI/Public/MultiGPU.h, строка 146 · function

```
SGPU_CONSTEXPR void FRHIGPUMask::operator |=(FRHIGPUMask Rhs)
```

AST · строки 146–151

```
148 Ветка препроцессора — #if WITH_MGPU
149   Обновляет GPUMask операцией |= с Rhs.GetMask()
```

<a id="sym-1515346"></a>

## FRHIGPUMask::operator &=

Source/Runtime/RHI/Public/MultiGPU.h, строка 153 · function

```
SGPU_CONSTEXPR void FRHIGPUMask::operator &=(FRHIGPUMask Rhs)
```

AST · строки 153–158

```
155 Ветка препроцессора — #if WITH_MGPU
156   Обновляет GPUMask операцией &= с Rhs.GetMask()
```

<a id="sym-1515347"></a>

## FRHIGPUMask::GetNative

Source/Runtime/RHI/Public/MultiGPU.h, строка 160 · function

```
SGPU_CONSTEXPR uint32 FRHIGPUMask::GetNative() const
```

AST · строки 160–163

```
162 Возвращает GVirtualMGPU ? 1 : GetMask()
```

<a id="sym-1515348"></a>

## FRHIGPUMask::GetForDisplay

Source/Runtime/RHI/Public/MultiGPU.h, строка 166 · function

```
SGPU_CONSTEXPR uint32 FRHIGPUMask::GetForDisplay() const
```

Возвращает результат GetMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает GetMask()
```

<a id="sym-1515349"></a>

## FRHIGPUMask::operator &

Source/Runtime/RHI/Public/MultiGPU.h, строка 171 · function

```
SGPU_CONSTEXPR FRHIGPUMask FRHIGPUMask::operator &(FRHIGPUMask Rhs) const
```

AST · строки 171–174

```
173 Возвращает FRHIGPUMask(GetMask() & Rhs.GetMask())
```

<a id="sym-1515350"></a>

## FRHIGPUMask::operator |

Source/Runtime/RHI/Public/MultiGPU.h, строка 176 · function

```
SGPU_CONSTEXPR FRHIGPUMask FRHIGPUMask::operator |(FRHIGPUMask Rhs) const
```

AST · строки 176–179

```
178 Возвращает FRHIGPUMask(GetMask() | Rhs.GetMask())
```

<a id="sym-1515351"></a>

## FRHIGPUMask::FromIndex

Source/Runtime/RHI/Public/MultiGPU.h, строка 181 · function

```
GPUMASK_CONSTEXPR FRHIGPUMask FRHIGPUMask::FromIndex(uint32 GPUIndex)
```

Возвращает результат FRHIGPUMask с аргументами 1 << GPUIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FRHIGPUMask(1 << GPUIndex)
```

<a id="sym-1515352"></a>

## FRHIGPUMask::GPU0

Source/Runtime/RHI/Public/MultiGPU.h, строка 186 · function

```
GPUMASK_CONSTEXPR FRHIGPUMask FRHIGPUMask::GPU0()
```

Возвращает результат FRHIGPUMask с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FRHIGPUMask(1)
```

<a id="sym-1515353"></a>

## FRHIGPUMask::All

Source/Runtime/RHI/Public/MultiGPU.h, строка 191 · function

```
SGPU_CONSTEXPR FRHIGPUMask FRHIGPUMask::All()
```

AST · строки 191–194

```
193 Возвращает FRHIGPUMask((1 << GNumExplicitGPUsForRendering) - 1)
```

<a id="sym-1515354"></a>

## FRHIGPUMask::FilterGPUsBefore

Source/Runtime/RHI/Public/MultiGPU.h, строка 196 · function

```
SGPU_CONSTEXPR FRHIGPUMask FRHIGPUMask::FilterGPUsBefore(uint32 GPUIndex)
```

AST · строки 196–199

```
198 Возвращает FRHIGPUMask(~((1u << GPUIndex) - 1)) & All()
```

<a id="sym-1515355"></a>

## FRHIGPUMask::Invert

Source/Runtime/RHI/Public/MultiGPU.h, строка 202 · function

```
bool FRHIGPUMask::Invert(FRHIGPUMask & OutInverse) const
```

AST · строки 202–214

```
204 Если (*this == All())
206   Записывает в OutInverse значение FRHIGPUMask::GPU0()
207   Возвращает false
209 Иначе
211   Записывает в OutInverse значение FRHIGPUMask(~GetMask()) & All()
212   Возвращает true
```

<a id="sym-1515356"></a>

## FRHIGPUMask::FIterator::FIterator

Source/Runtime/RHI/Public/MultiGPU.h, строка 218 · function

```
FRHIGPUMask::FIterator::FIterator(const uint32 InGPUMask)
```

AST · строки 218–224

```
219 Инициализирует — : GPUMask(InGPUMask) #if WITH_MGPU , FirstGPUIndexInMask(FPlatformMath::CountTrailingZeros(InGPUMask))
223 Пустое тело функции.
```

<a id="sym-1515357"></a>

## FRHIGPUMask::FIterator::FIterator

Source/Runtime/RHI/Public/MultiGPU.h, строка 226 · function

```
FRHIGPUMask::FIterator::FIterator(FRHIGPUMask InGPUMask)
```

AST · строки 226–229

```
227 Инициализирует — : FIterator(InGPUMask.GetMask())
228 Пустое тело функции.
```

<a id="sym-1515358"></a>

## FRHIGPUMask::FIterator::operator ++

Source/Runtime/RHI/Public/MultiGPU.h, строка 231 · function

```
FIterator & FRHIGPUMask::FIterator::operator ++()
```

Границы Ctags · строки 231–240

```
233 Ветка препроцессора — #if WITH_MGPU
234   Обновляет GPUMask операцией &= с ~(1 << FirstGPUIndexInMask)
235   Записывает в FirstGPUIndexInMask значение FPlatformMath::CountTrailingZeros(GPUMask)
236   Ветка препроцессора — #else
237     Записывает в GPUMask значение 0
239 Возвращает *this
```

<a id="sym-1515359"></a>

## FRHIGPUMask::FIterator::operator ++

Source/Runtime/RHI/Public/MultiGPU.h, строка 242 · function

```
FIterator FRHIGPUMask::FIterator::operator ++(int)
```

AST · строки 242–247

```
244 Объявляет — FIterator Copy(*this);
245 Операция — ++*this
246 Возвращает Copy
```

<a id="sym-1515360"></a>

## FRHIGPUMask::FIterator::operator *

Source/Runtime/RHI/Public/MultiGPU.h, строка 249 · function

```
uint32 FRHIGPUMask::FIterator::operator *() const
```

Возвращает результат GetFirstIndexInMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает GetFirstIndexInMask()
```

<a id="sym-1515361"></a>

## FRHIGPUMask::FIterator::operator !=

Source/Runtime/RHI/Public/MultiGPU.h, строка 254 · function

```
bool FRHIGPUMask::FIterator::operator !=(const FIterator & Rhs) const
```

AST · строки 254–257

```
256 Возвращает GetMask() != Rhs.GetMask()
```

<a id="sym-1515362"></a>

## FRHIGPUMask::FIterator::operator bool

Source/Runtime/RHI/Public/MultiGPU.h, строка 259 · function

```
FRHIGPUMask::FIterator::operator bool() const
```

Границы Ctags · строки 259–262

```
261 Возвращает GetMask() != 0
```

<a id="sym-1515363"></a>

## FRHIGPUMask::FIterator::operator !

Source/Runtime/RHI/Public/MultiGPU.h, строка 264 · function

```
bool FRHIGPUMask::FIterator::operator !() const
```

AST · строки 264–267

```
266 Возвращает !(bool)*this
```

<a id="sym-1515364"></a>

## FRHIGPUMask::FIterator::GetMask

Source/Runtime/RHI/Public/MultiGPU.h, строка 273 · function

```
uint32 FRHIGPUMask::FIterator::GetMask() const
```

AST · строки 273–276

```
275 Возвращает GPUMask
```

<a id="sym-1515365"></a>

## FRHIGPUMask::FIterator::GetFirstIndexInMask

Source/Runtime/RHI/Public/MultiGPU.h, строка 280 · function

```
uint32 FRHIGPUMask::FIterator::GetFirstIndexInMask() const
```

AST · строки 280–283

```
282 Возвращает FirstGPUIndexInMask
```

<a id="sym-1515366"></a>

## FRHIGPUMask::FIterator::GetFirstIndexInMask

Source/Runtime/RHI/Public/MultiGPU.h, строка 285 · function

```
uint32 FRHIGPUMask::FIterator::GetFirstIndexInMask() const
```

AST · строки 285–288

```
287 Возвращает 0
```

<a id="sym-1515367"></a>

## begin

Source/Runtime/RHI/Public/MultiGPU.h, строка 292 · function

```
FRHIGPUMask::FIterator begin(FRHIGPUMask NodeMask)
```

Границы Ctags · строки 292–295

```
294 Возвращает FRHIGPUMask::FIterator(NodeMask.GetMask())
```

<a id="sym-1515368"></a>

## end

Source/Runtime/RHI/Public/MultiGPU.h, строка 297 · function

```
FRHIGPUMask::FIterator end(FRHIGPUMask NodeMask)
```

Возвращает результат FRHIGPUMask::FIterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 297–300

```
299 Возвращает FRHIGPUMask::FIterator(0)
```

<a id="sym-1515369"></a>

## FPipelineFileCacheRasterizerState::FPipelineFileCacheRasterizerState

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 33 · function

```
FPipelineFileCacheRasterizerState::FPipelineFileCacheRasterizerState()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1515370"></a>

## FPipelineFileCacheRasterizerState::FPipelineFileCacheRasterizerState

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 34 · function

```
FPipelineFileCacheRasterizerState::FPipelineFileCacheRasterizerState(FRasterizerStateInitializerRHI const & Other)
```

AST с фрагментами · строки 34–34

```
34 Фрагмент с неоднозначным синтаксисом — operator=(Other)
34 Операция — ;
```

<a id="sym-1515371"></a>

## FPipelineFileCacheRasterizerState::operator =

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 43 · function

```
FPipelineFileCacheRasterizerState & FPipelineFileCacheRasterizerState::operator =(FRasterizerStateInitializerRHI const & Other)
```

Границы Ctags · строки 43–52

```
45 Записывает в DepthBias значение Other.DepthBias
46 Записывает в SlopeScaleDepthBias значение Other.SlopeScaleDepthBias
47 Записывает в FillMode значение Other.FillMode
48 Записывает в CullMode значение Other.CullMode
49 Записывает в DepthClipMode значение Other.DepthClipMode
50 Записывает в bAllowMSAA значение Other.bAllowMSAA
51 Возвращает *this
```

<a id="sym-1515372"></a>

## FPipelineFileCacheRasterizerState::operator FRasterizerStateInitializerRHI

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 54 · function

```
FPipelineFileCacheRasterizerState::operator FRasterizerStateInitializerRHI() const
```

Границы Ctags · строки 54–58

```
56 Объявляет — FRasterizerStateInitializerRHI Initializer(FillMode, CullMode, DepthBias, SlopeScaleDepthBias, DepthClipMode, bAllowMSAA);
57 Возвращает Initializer
```

<a id="sym-1515373"></a>

## GetTypeHash

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 62 · function

```
uint32 GetTypeHash(const FPipelineFileCacheRasterizerState & Key)
```

AST · строки 62–70

```
64 Объявляет — uint32 KeyHash = (*((uint32*)&Key.DepthBias) ^ *((uint32*)&Key.SlopeScaleDepthBias));
65 Обновляет KeyHash операцией ^= с (Key.FillMode << 8)
66 Обновляет KeyHash операцией ^= с Key.CullMode
67 Обновляет KeyHash операцией ^= с Key.DepthClipMode == ERasterizerDepthClipMode::DepthClamp ? 0x951f4c3b : 0
68 Обновляет KeyHash операцией ^= с Key.bAllowMSAA ? 0x694ea601 : 0
69 Возвращает KeyHash
```

<a id="sym-1515374"></a>

## FPipelineFileCacheRasterizerState::ToString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 71 · prototype

```
FString FPipelineFileCacheRasterizerState::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513511)

<a id="sym-1515375"></a>

## FPipelineFileCacheRasterizerState::FromString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 72 · prototype

```
void FPipelineFileCacheRasterizerState::FromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513512)

<a id="sym-1515376"></a>

## FPipelineStateStats::FPipelineStateStats

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 84 · function

```
FPipelineStateStats::FPipelineStateStats()
```

AST · строки 84–91

```
85 Инициализирует — : FirstFrameUsed(-1) , LastFrameUsed(-1) , CreateCount(0) , TotalBindCount(0) , PSOHash(0)
90 Пустое тело функции.
```

<a id="sym-1515377"></a>

## FPipelineStateStats::~FPipelineStateStats

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 93 · prototype

```
FPipelineStateStats::~FPipelineStateStats()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515378"></a>

## FPipelineStateStats::UpdateStats

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 95 · prototype

```
void FPipelineStateStats::UpdateStats(FPipelineStateStats * Stats)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513503)

<a id="sym-1515379"></a>

## FPipelineCacheFileFormatPSO::ComputeDescriptor::ToString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 114 · prototype

```
FString FPipelineCacheFileFormatPSO::ComputeDescriptor::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513514)

<a id="sym-1515380"></a>

## FPipelineCacheFileFormatPSO::ComputeDescriptor::AddToReadableString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 115 · prototype

```
void FPipelineCacheFileFormatPSO::ComputeDescriptor::AddToReadableString(TReadableStringBuilder & OutBuilder) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513515)

<a id="sym-1515381"></a>

## FPipelineCacheFileFormatPSO::ComputeDescriptor::HeaderLine

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 116 · prototype

```
FString FPipelineCacheFileFormatPSO::ComputeDescriptor::HeaderLine()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513517)

<a id="sym-1515382"></a>

## FPipelineCacheFileFormatPSO::ComputeDescriptor::FromString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 117 · prototype

```
void FPipelineCacheFileFormatPSO::ComputeDescriptor::FromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513516)

<a id="sym-1515383"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ToString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 157 · prototype

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513530)

<a id="sym-1515384"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddToReadableString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 158 · prototype

```
void FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddToReadableString(TReadableStringBuilder & OutBuilder) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513531)

<a id="sym-1515385"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::HeaderLine

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 159 · prototype

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::HeaderLine()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513533)

<a id="sym-1515386"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::FromString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 160 · prototype

```
bool FPipelineCacheFileFormatPSO::GraphicsDescriptor::FromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513532)

<a id="sym-1515387"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersToString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 162 · prototype

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513518)

<a id="sym-1515388"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddShadersToReadableString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 163 · prototype

```
void FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddShadersToReadableString(TReadableStringBuilder & OutBuilder) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513519)

<a id="sym-1515389"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShaderHeaderLine

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 165 · prototype

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShaderHeaderLine()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513522)

<a id="sym-1515390"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersFromString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 166 · prototype

```
void FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersFromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513520)

<a id="sym-1515391"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateToString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 168 · prototype

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513523)

<a id="sym-1515392"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddStateToReadableString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 169 · prototype

```
void FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddStateToReadableString(TReadableStringBuilder & OutBuilder) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513524)

<a id="sym-1515393"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateHeaderLine

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 170 · prototype

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateHeaderLine()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513529)

<a id="sym-1515394"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateFromString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 171 · prototype

```
bool FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateFromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513525)

<a id="sym-1515395"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceRTFlags

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 174 · prototype

```
ETextureCreateFlags FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceRTFlags(ETextureCreateFlags InFlags)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513527)

Комментарий исходника

```
Not all RT flags make sense for the replayed PSO, only those that can influence the RT formats
```

<a id="sym-1515396"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceDSFlags

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 177 · prototype

```
ETextureCreateFlags FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceDSFlags(ETextureCreateFlags InFlags)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513528)

Комментарий исходника

```
Not all DepthStencil flags make sense for the replayed PSO, only those that can influence the actual format
```

<a id="sym-1515397"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FPipelineFileCacheRayTracingDesc

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 186 · prototype

```
FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FPipelineFileCacheRayTracingDesc()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515398"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FPipelineFileCacheRayTracingDesc

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 187 · prototype

```
FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FPipelineFileCacheRayTracingDesc(const FRayTracingPipelineStateInitializer & Initializer,const FRHIRayTracingShader * ShaderRHI)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513621)

<a id="sym-1515399"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::ToString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 189 · prototype

```
FString FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513623)

<a id="sym-1515400"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::AddToReadableString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 190 · prototype

```
void FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::AddToReadableString(TReadableStringBuilder & OutBuilder) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513624)

<a id="sym-1515401"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::HeaderLine

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 191 · prototype

```
FString FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::HeaderLine() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513622)

<a id="sym-1515402"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FromString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 192 · prototype

```
void FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FromString(const FString & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513625)

<a id="sym-1515403"></a>

## FPipelineCacheFileFormatPSO::GetTypeHash

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 194 · function

```
uint32 FPipelineCacheFileFormatPSO::GetTypeHash(const FPipelineFileCacheRayTracingDesc & Desc)
```

AST · строки 194–197

```
196 Возвращает HashCombineFast(GetTypeHash(Desc.ShaderHash), HashCombineFast(GetTypeHash(Desc.Frequency), GetTypeHash(Desc.ShaderBindingLayout)))
```

<a id="sym-1515404"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::operator ==

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 199 · function

```
bool FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::operator ==(const FPipelineFileCacheRayTracingDesc & Other) const
```

AST · строки 199–204

```
201 Возвращает ShaderHash == Other.ShaderHash && Frequency == Other.Frequency && ShaderBindingLayout == Other.ShaderBindingLayout
```

<a id="sym-1515405"></a>

## FPipelineCacheFileFormatPSO::FPipelineCacheFileFormatPSO

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 224 · prototype

```
FPipelineCacheFileFormatPSO::FPipelineCacheFileFormatPSO()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513542)

<a id="sym-1515406"></a>

## FPipelineCacheFileFormatPSO::~FPipelineCacheFileFormatPSO

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 225 · prototype

```
FPipelineCacheFileFormatPSO::~FPipelineCacheFileFormatPSO()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513547)

<a id="sym-1515407"></a>

## FPipelineCacheFileFormatPSO::operator =

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 227 · prototype

```
FPipelineCacheFileFormatPSO & FPipelineCacheFileFormatPSO::operator =(const FPipelineCacheFileFormatPSO & Other)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513550)

<a id="sym-1515408"></a>

## FPipelineCacheFileFormatPSO::FPipelineCacheFileFormatPSO

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 228 · prototype

```
FPipelineCacheFileFormatPSO::FPipelineCacheFileFormatPSO(const FPipelineCacheFileFormatPSO & Other)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513549)

<a id="sym-1515409"></a>

## FPipelineCacheFileFormatPSO::operator ==

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 230 · prototype

```
bool FPipelineCacheFileFormatPSO::operator ==(const FPipelineCacheFileFormatPSO & Other) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513548)

<a id="sym-1515410"></a>

## FPipelineCacheFileFormatPSO::Init

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 235 · prototype

```
bool FPipelineCacheFileFormatPSO::Init(FPipelineCacheFileFormatPSO & PSO,FComputePipelineStateInitializer const & Init,EPSOPrecacheResult PSOPrecacheResult)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513543)

<a id="sym-1515411"></a>

## FPipelineCacheFileFormatPSO::Init

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 236 · prototype

```
bool FPipelineCacheFileFormatPSO::Init(FPipelineCacheFileFormatPSO & PSO,FGraphicsPipelineStateInitializer const & Init,EPSOPrecacheResult PSOPrecacheResult)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513544)

<a id="sym-1515412"></a>

## FPipelineCacheFileFormatPSO::Init

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 237 · prototype

```
bool FPipelineCacheFileFormatPSO::Init(FPipelineCacheFileFormatPSO & PSO,FPipelineFileCacheRayTracingDesc const & Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1515413"></a>

## FPipelineCacheFileFormatPSO::SortVertexElements

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 239 · prototype

```
void FPipelineCacheFileFormatPSO::SortVertexElements(FVertexDeclarationElementList & VertexElements)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513545)

<a id="sym-1515414"></a>

## FPipelineCacheFileFormatPSO::CommonToString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 241 · prototype

```
FString FPipelineCacheFileFormatPSO::CommonToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513535)

<a id="sym-1515415"></a>

## FPipelineCacheFileFormatPSO::CommonHeaderLine

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 242 · prototype

```
FString FPipelineCacheFileFormatPSO::CommonHeaderLine()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513534)

<a id="sym-1515416"></a>

## FPipelineCacheFileFormatPSO::CommonFromString

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 243 · prototype

```
void FPipelineCacheFileFormatPSO::CommonFromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513537)

<a id="sym-1515417"></a>

## FPipelineCacheFileFormatPSO::ToStringReadable

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 246 · prototype

```
FString FPipelineCacheFileFormatPSO::ToStringReadable() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513536)

Комментарий исходника

```
Prints out human-readable representation of the PSO, for any type
```

<a id="sym-1515418"></a>

## FPipelineCacheFileFormatPSO::Verify

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 249 · prototype

```
bool FPipelineCacheFileFormatPSO::Verify() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513539)

Комментарий исходника

```
Potential cases for seperating verify logic if requiired: RunTime-Logging, RunTime-UserCaching, RunTime-PreCompile, CommandLet-Cooking
```

<a id="sym-1515419"></a>

## FPipelineCacheFileFormatPSORead::FPipelineCacheFileFormatPSORead

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 254 · function

```
FPipelineCacheFileFormatPSORead::FPipelineCacheFileFormatPSORead()
```

AST · строки 254–259

```
255 Инициализирует — : Ar(nullptr) , Hash(0) , bReadCompleted(false) , bValid(false)
259 Пустое тело функции.
```

<a id="sym-1515420"></a>

## FPipelineCacheFileFormatPSORead::~FPipelineCacheFileFormatPSORead

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 261 · function

```
FPipelineCacheFileFormatPSORead::~FPipelineCacheFileFormatPSORead()
```

AST · строки 261–268

```
263 Если (Ar != nullptr)
265   Операция — delete Ar
266   Записывает в Ar значение nullptr
```

<a id="sym-1515421"></a>

## FPSOUsageData::FPSOUsageData

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 307 · function

```
FPSOUsageData::FPSOUsageData()
```

AST · строки 307–307

```
307 Инициализирует — : UsageMask(0), PSOHash(0), EngineFlags(0)
307 Пустое тело функции.
```

<a id="sym-1515422"></a>

## FPSOUsageData::FPSOUsageData

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 308 · function

```
FPSOUsageData::FPSOUsageData(uint32 InPSOHash,uint64 InUsageMask,uint16 InEngineFlags)
```

AST · строки 308–308

```
308 Инициализирует — : UsageMask(InUsageMask), PSOHash(InPSOHash), EngineFlags(InEngineFlags)
308 Пустое тело функции.
```

<a id="sym-1515423"></a>

## FPipelineFileCacheManager::Initialize

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 333 · prototype

```
void FPipelineFileCacheManager::Initialize(uint32 GameVersion)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513590)

<a id="sym-1515424"></a>

## FPipelineFileCacheManager::Shutdown

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 334 · prototype

```
void FPipelineFileCacheManager::Shutdown()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513596)

<a id="sym-1515425"></a>

## FPipelineFileCacheManager::LoadPipelineFileCacheInto

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 336 · prototype

```
bool FPipelineFileCacheManager::LoadPipelineFileCacheInto(FString const & Path,TSet<FPipelineCacheFileFormatPSO> & PSOs)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513618)

<a id="sym-1515426"></a>

## FPipelineFileCacheManager::SavePipelineFileCacheFrom

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 337 · prototype

```
bool FPipelineFileCacheManager::SavePipelineFileCacheFrom(uint32 GameVersion,EShaderPlatform Platform,FString const & Path,const TSet<FPipelineCacheFileFormatPSO> & PSOs)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513619)

<a id="sym-1515427"></a>

## FPipelineFileCacheManager::MergePipelineFileCaches

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 338 · prototype

```
bool FPipelineFileCacheManager::MergePipelineFileCaches(FString const & PathA,FString const & PathB,FPipelineFileCacheManager::PSOOrder Order,FString const & OutputPath)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513620)

<a id="sym-1515428"></a>

## FPipelineFileCacheManager::OpenPipelineFileCache

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 341 · prototype

```
bool FPipelineFileCacheManager::OpenPipelineFileCache(const FString & Key,const FString & CacheName,EShaderPlatform Platform,FGuid & OutGameFileGuid)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513598)

Комментарий исходника

```
Open the pipeline file cache for the specfied name and platform. If successful, the GUID of the game file will be returned in OutGameFileGuid
```

<a id="sym-1515429"></a>

## FPipelineFileCacheManager::OpenUserPipelineFileCache

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 347 · prototype

```
bool FPipelineFileCacheManager::OpenUserPipelineFileCache(const FString & Key,const FString & CacheName,EShaderPlatform Platform,FGuid & OutGameFileGuid)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513599)

Комментарий исходника

```
Open the user pipeline file cache for the specified name and platform. The user cache is always created even if the file was not present when opened.
Name is the name used when opening the file, the key value for the user cache is held within UserCacheName.
returns true if the file was opened.
```

<a id="sym-1515430"></a>

## FPipelineFileCacheManager::SavePipelineFileCache

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 349 · prototype

```
bool FPipelineFileCacheManager::SavePipelineFileCache(SaveMode Mode)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513601)

<a id="sym-1515431"></a>

## FPipelineFileCacheManager::CloseUserPipelineFileCache

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 351 · prototype

```
void FPipelineFileCacheManager::CloseUserPipelineFileCache()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513600)

<a id="sym-1515432"></a>

## FPipelineFileCacheManager::CacheGraphicsPSO

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 353 · prototype

```
void FPipelineFileCacheManager::CacheGraphicsPSO(uint32 RunTimeHash,FGraphicsPipelineStateInitializer const & Initializer,EPSOPrecacheResult PSOPrecacheResult,FPipelineStateStats ** OutStats=nullptr)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513608)

<a id="sym-1515433"></a>

## FPipelineFileCacheManager::CacheComputePSO

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 354 · prototype

```
void FPipelineFileCacheManager::CacheComputePSO(uint32 RunTimeHash,FComputePipelineStateInitializer const & Initializer,EPSOPrecacheResult PSOPrecacheResult,FPipelineStateStats ** OutStats=nullptr)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513609)

<a id="sym-1515434"></a>

## FPipelineFileCacheManager::CacheRayTracingPSO

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 355 · prototype

```
void FPipelineFileCacheManager::CacheRayTracingPSO(const FRayTracingPipelineStateInitializer & Initializer,ERayTracingPipelineCacheFlags Flags)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513610)

<a id="sym-1515435"></a>

## FPipelineFileCacheManager::HasPipelineFileCache

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 358 · prototype

```
bool FPipelineFileCacheManager::HasPipelineFileCache(const FString & PSOCacheKey)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513597)

Комментарий исходника

```
true if the named PSOFC is currently open.
```

<a id="sym-1515436"></a>

## FPipelineFileCacheManager::RegisterPSOCompileFailure

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 364 · prototype

```
void FPipelineFileCacheManager::RegisterPSOCompileFailure(uint32 RunTimeHash,FGraphicsPipelineStateInitializer const & Initializer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513611)

Комментарий исходника

```
This PSO has failed compile and is invalid - this cache should not return this invalid PSO from subsequent calls for PreCompile requests.
Note: Not implementated for Compute that has no flag to say it came from this cache - don't want to consume failures that didn't propagate from this cache.
```

<a id="sym-1515437"></a>

## FPipelineFileCacheManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 369 · prototype

```
FPipelineFileCacheManager::DECLARE_MULTICAST_DELEGATE_OneParam(FPipelineStateLoggedEvent,const FPipelineCacheFileFormatPSO &)
```

Явное объявление · строки 369–369

```
Объявляет многоадресный делегат. Аргументы объявления — (FPipelineStateLoggedEvent,const FPipelineCacheFileFormatPSO &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1515438"></a>

## FPipelineFileCacheManager::OnPipelineStateLogged

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 374 · prototype

```
FPipelineStateLoggedEvent & FPipelineFileCacheManager::OnPipelineStateLogged()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513617)

Комментарий исходника

```
Gets the event delegate to register for pipeline state logging events.
```

<a id="sym-1515439"></a>

## FPipelineFileCacheManager::BroadcastNewPSOsDelegate

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 380 · prototype

```
void FPipelineFileCacheManager::BroadcastNewPSOsDelegate()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513606)

Комментарий исходника

```
If the delegate is set, broadcasts any new PSOs that were encountered since the last time the delegate was broadcast.
The broadcast is scheduled to be run on the game thread.
```

<a id="sym-1515440"></a>

## FPipelineFileCacheManager::GetOrderedPSOHashes

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 382 · prototype

```
void FPipelineFileCacheManager::GetOrderedPSOHashes(const FString & PSOCacheKey,TArray<FPipelineCachePSOHeader> & PSOHashes,PSOOrder Order,int64 MinBindCount,TSet<uint32> const & AlreadyCompiledHashes)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513613)

<a id="sym-1515441"></a>

## FPipelineFileCacheManager::FetchPSODescriptors

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 383 · prototype

```
void FPipelineFileCacheManager::FetchPSODescriptors(const FString & PSOCacheKey,TDoubleLinkedList<FPipelineCacheFileFormatPSORead * > & LoadedBatch)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513614)

<a id="sym-1515442"></a>

## FPipelineFileCacheManager::GetTotalPSOCount

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 385 · prototype

```
int32 FPipelineFileCacheManager::GetTotalPSOCount(const FString & PSOCacheKey)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513594)

<a id="sym-1515443"></a>

## FPipelineFileCacheManager::NumPSOsLogged

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 387 · prototype

```
uint32 FPipelineFileCacheManager::NumPSOsLogged()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513616)

<a id="sym-1515444"></a>

## FPipelineFileCacheManager::IsPipelineFileCacheEnabled

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 389 · prototype

```
bool FPipelineFileCacheManager::IsPipelineFileCacheEnabled()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513586)

<a id="sym-1515445"></a>

## FPipelineFileCacheManager::LogPSOtoFileCache

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 390 · prototype

```
bool FPipelineFileCacheManager::LogPSOtoFileCache()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513587)

<a id="sym-1515446"></a>

## FPipelineFileCacheManager::ReportNewPSOs

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 391 · prototype

```
bool FPipelineFileCacheManager::ReportNewPSOs()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513588)

<a id="sym-1515447"></a>

## FPipelineFileCacheManager::LogPSODetails

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 393 · prototype

```
bool FPipelineFileCacheManager::LogPSODetails()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513589)

Комментарий исходника

```
Report additional data about new PSOs to the log.
```

<a id="sym-1515448"></a>

## FPipelineFileCacheManager::SetGameUsageMaskWithComparison

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 401 · prototype

```
uint64 FPipelineFileCacheManager::SetGameUsageMaskWithComparison(uint64 GameUsageMask,FPSOMaskComparisonFn InComparisonFnPtr)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513595)

Комментарий исходника

```
Define the Current Game Usage Mask and a comparison function to compare this mask against the recorded mask in each PSO
@param GameUsageMask Current Game Usage Mask to set, typically from user quality settings
@param InComparisonFnPtr Pointer to the comparsion function - see above FPSOMaskComparisonFn definition for details
@returns the old mask
```

<a id="sym-1515449"></a>

## FPipelineFileCacheManager::GetGameUsageMask

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 402 · function

```
uint64 FPipelineFileCacheManager::GetGameUsageMask()
```

AST · строки 402–402

```
402 Возвращает GameUsageMask
```

<a id="sym-1515450"></a>

## FPipelineFileCacheManager::IsGameUsageMaskSet

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 403 · function

```
bool FPipelineFileCacheManager::IsGameUsageMaskSet()
```

AST · строки 403–403

```
403 Возвращает GameUsageMaskSet
```

<a id="sym-1515451"></a>

## FPipelineFileCacheManager::PreCompileComplete

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 405 · prototype

```
void FPipelineFileCacheManager::PreCompileComplete()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513592)

<a id="sym-1515452"></a>

## FPipelineFileCacheManager::SetNewPSOConsoleAndCSVLogging

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 410 · function

```
void FPipelineFileCacheManager::SetNewPSOConsoleAndCSVLogging(bool bEnabled)
```

Выполняет присваивание LogNewPSOsToConsoleAndCSV из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 410–410

```
410 Записывает в LogNewPSOsToConsoleAndCSV значение bEnabled
```

<a id="sym-1515453"></a>

## FPipelineFileCacheManager::RegisterPSOUsageDataUpdateForNextSave

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 413 · prototype

```
void FPipelineFileCacheManager::RegisterPSOUsageDataUpdateForNextSave(FPSOUsageData & UsageData)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513602)

<a id="sym-1515454"></a>

## FPipelineFileCacheManager::ClearOSPipelineCache

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 414 · prototype

```
void FPipelineFileCacheManager::ClearOSPipelineCache()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513593)

<a id="sym-1515455"></a>

## FPipelineFileCacheManager::ShouldEnableFileCache

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 415 · prototype

```
bool FPipelineFileCacheManager::ShouldEnableFileCache()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513591)

<a id="sym-1515456"></a>

## FPipelineFileCacheManager::IsBSSEquivalentPSOEntryCached

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 417 · prototype

```
bool FPipelineFileCacheManager::IsBSSEquivalentPSOEntryCached(FPipelineCacheFileFormatPSO const & NewEntry)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513584)

<a id="sym-1515457"></a>

## FPipelineFileCacheManager::IsPSOEntryCached

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 418 · prototype

```
bool FPipelineFileCacheManager::IsPSOEntryCached(FPipelineCacheFileFormatPSO const & NewEntry,FPSOUsageData * EntryData=nullptr)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513585)

<a id="sym-1515458"></a>

## FPipelineFileCacheManager::LogNewGraphicsPSOToConsoleAndCSV

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 420 · prototype

```
void FPipelineFileCacheManager::LogNewGraphicsPSOToConsoleAndCSV(FPipelineCacheFileFormatPSO & PSO,uint32 PSOHash,EPSOPrecacheResult PSOPrecacheResult)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513603)

<a id="sym-1515459"></a>

## FPipelineFileCacheManager::LogNewComputePSOToConsoleAndCSV

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 421 · prototype

```
void FPipelineFileCacheManager::LogNewComputePSOToConsoleAndCSV(FPipelineCacheFileFormatPSO & PSO,uint32 PSOHash,EPSOPrecacheResult PSOPrecacheResult)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513604)

<a id="sym-1515460"></a>

## FPipelineFileCacheManager::LogNewRaytracingPSOToConsole

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 422 · prototype

```
void FPipelineFileCacheManager::LogNewRaytracingPSOToConsole(FPipelineCacheFileFormatPSO & PSO,uint32 PSOHash,bool bIsNonBlockingPSO)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513605)

<a id="sym-1515461"></a>

## FPipelineFileCacheManager::RegisterPSOStatsInternal

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 424 · prototype

```
FPipelineStateStats * FPipelineFileCacheManager::RegisterPSOStatsInternal(class FRWScopeLock & Lock,uint32 RunTimeHash)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513612)

<a id="sym-1515462"></a>

## FPipelineFileCacheManager::GetPipelineCacheFileFromKey

Source/Runtime/RHI/Public/PipelineFileCache.h, строка 437 · function

```
class:FPipelineCacheFile * FPipelineFileCacheManager::GetPipelineCacheFileFromKey(const FString & PSOCacheKey)
```

AST · строки 437–441

```
439 Объявляет — TUniquePtr<FPipelineCacheFile>* FileCacheFound = FileCacheMap.Find(PSOCacheKey);
440 Возвращает FileCacheFound ? FileCacheFound->Get() : nullptr
```

<a id="sym-1515463"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 27 · prototype

```
ENUM_CLASS_FLAGS(EApplyRendertargetOption)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1515464"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 76 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingPipelineCacheFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1515465"></a>

## LexToString

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 89 · prototype

```
const TCHAR * LexToString(EPSOPrecacheResult Result)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513639)

<a id="sym-1515466"></a>

## FPSOPrecacheRequestID::FPSOPrecacheRequestID

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 101 · function

```
FPSOPrecacheRequestID::FPSOPrecacheRequestID()
```

AST · строки 101–101

```
101 Инициализирует — : Type((uint32)EType::Invalid), RequestID(0)
101 Пустое тело функции.
```

<a id="sym-1515467"></a>

## FPSOPrecacheRequestID::GetType

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 103 · function

```
EType FPSOPrecacheRequestID::GetType() const
```

AST · строки 103–103

```
103 Возвращает (EType)Type
```

<a id="sym-1515468"></a>

## FPSOPrecacheRequestID::IsValid

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 104 · function

```
bool FPSOPrecacheRequestID::IsValid() const
```

AST · строки 104–107

```
106 Возвращает Type != (uint32)EType::Invalid
```

<a id="sym-1515469"></a>

## FPSOPrecacheRequestID::operator ==

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 108 · function

```
bool FPSOPrecacheRequestID::operator ==(const FPSOPrecacheRequestID & Other) const
```

AST · строки 108–111

```
110 Возвращает Type == Other.Type && RequestID == Other.RequestID
```

<a id="sym-1515470"></a>

## FPSOPrecacheRequestID::operator !=

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 112 · function

```
bool FPSOPrecacheRequestID::operator !=(const FPSOPrecacheRequestID & rhs) const
```

AST · строки 112–115

```
114 Возвращает !(*this == rhs)
```

<a id="sym-1515471"></a>

## FPSOPrecacheRequestResult::IsValid

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 124 · function

```
bool FPSOPrecacheRequestResult::IsValid() const
```

Возвращает результат RequestID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает RequestID.IsValid()
```

<a id="sym-1515472"></a>

## FPSOPrecacheRequestResult::operator ==

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 125 · function

```
bool FPSOPrecacheRequestResult::operator ==(const FPSOPrecacheRequestResult & Other) const
```

AST · строки 125–128

```
127 Возвращает RequestID == Other.RequestID && AsyncCompileEvent == Other.AsyncCompileEvent
```

<a id="sym-1515473"></a>

## FPSOPrecacheRequestResult::operator !=

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 129 · function

```
bool FPSOPrecacheRequestResult::operator !=(const FPSOPrecacheRequestResult & rhs) const
```

AST · строки 129–132

```
131 Возвращает !(*this == rhs)
```

<a id="sym-1515474"></a>

## SetComputePipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 163 · prototype

```
void SetComputePipelineState(FRHIComputeCommandList & RHICmdList,const FComputePipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513736)

<a id="sym-1515475"></a>

## SetGraphicsPipelineStateCheckApply

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 164 · prototype

```
void SetGraphicsPipelineStateCheckApply(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & Initializer,uint32 StencilRef,bool bApplyAdditionalState=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513741)

<a id="sym-1515476"></a>

## SetGraphicsPipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 165 · prototype

```
void SetGraphicsPipelineState(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & Initializer,uint32 StencilRef,EApplyRendertargetOption ApplyFlags=EApplyRendertargetOption::CheckApply,bool bApplyAdditionalState=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513740)

<a id="sym-1515477"></a>

## SetComputePipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 168 · function

```
void SetComputePipelineState(FRHIComputeCommandList & RHICmdList,FRHIComputeShader * ComputeShader)
```

AST · строки 168–171

```
170 Вызывает SetComputePipelineState(RHICmdList, FComputePipelineStateInitializer(ComputeShader))
```

<a id="sym-1515478"></a>

## PipelineStateCache::RetrieveGraphicsPipelineStateSortKey

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 175 · prototype

```
uint64 PipelineStateCache::RetrieveGraphicsPipelineStateSortKey(const FGraphicsPipelineState * GraphicsPipelineState)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513854)

<a id="sym-1515479"></a>

## PipelineStateCache::GetAndOrCreateComputePipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 177 · prototype

```
FComputePipelineState * PipelineStateCache::GetAndOrCreateComputePipelineState(FRHIComputeCommandList & RHICmdList,const FComputePipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513858)

<a id="sym-1515480"></a>

## PipelineStateCache::GetAndOrCreateComputePipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 180 · function

```
FComputePipelineState * PipelineStateCache::GetAndOrCreateComputePipelineState(FRHIComputeCommandList & RHICmdList,FRHIComputeShader * ComputeShader,bool bFromFileCache)
```

AST · строки 180–185

```
182 Объявляет — FComputePipelineStateInitializer ComputeInitializer(ComputeShader);
183 Записывает в ComputeInitializer.bFromPSOFileCache значение bFromFileCache
184 Возвращает GetAndOrCreateComputePipelineState(RHICmdList, ComputeInitializer)
```

<a id="sym-1515481"></a>

## PipelineStateCache::GetAndOrCreateWorkGraphPipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 187 · prototype

```
FWorkGraphPipelineState * PipelineStateCache::GetAndOrCreateWorkGraphPipelineState(FRHIComputeCommandList & RHICmdList,const FWorkGraphPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513861)

<a id="sym-1515482"></a>

## PipelineStateCache::GetAndOrCreateGraphicsPipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 189 · prototype

```
FGraphicsPipelineState * PipelineStateCache::GetAndOrCreateGraphicsPipelineState(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & OriginalInitializer,EApplyRendertargetOption ApplyFlags)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513877)

<a id="sym-1515483"></a>

## PipelineStateCache::FindComputePipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 191 · prototype

```
FComputePipelineState * PipelineStateCache::FindComputePipelineState(const FComputePipelineStateInitializer & Initializer,bool bVerifyUse=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513878)

<a id="sym-1515484"></a>

## PipelineStateCache::FindComputePipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 194 · function

```
FComputePipelineState * PipelineStateCache::FindComputePipelineState(FRHIComputeShader * ComputeShader,bool bVerifyUse)
```

AST · строки 194–197

```
196 Возвращает PipelineStateCache::FindComputePipelineState(FComputePipelineStateInitializer(ComputeShader), bVerifyUse)
```

<a id="sym-1515485"></a>

## PipelineStateCache::FindWorkGraphPipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 199 · prototype

```
FWorkGraphPipelineState * PipelineStateCache::FindWorkGraphPipelineState(const FWorkGraphPipelineStateInitializer & Initializer,bool bVerifyUse=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513879)

<a id="sym-1515486"></a>

## PipelineStateCache::FindGraphicsPipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 201 · prototype

```
FGraphicsPipelineState * PipelineStateCache::FindGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,bool bVerifyUse=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513880)

<a id="sym-1515487"></a>

## PipelineStateCache::GetPipelineStates

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 203 · prototype

```
void PipelineStateCache::GetPipelineStates(TArray<TRefCountPtr<FRHIResource>> & Out,bool bConsolidateCaches=true,UE::FTimeout ConsolidationTimeout=UE::FTimeout::Never ())
```

[Разбор связанной реализации](symbols-1514.md#sym-1513907)

<a id="sym-1515488"></a>

## PipelineStateCache::GetOrCreateVertexDeclaration

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 205 · prototype

```
FRHIVertexDeclaration * PipelineStateCache::GetOrCreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513906)

<a id="sym-1515489"></a>

## PipelineStateCache::GetAndOrCreateRayTracingPipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 209 · prototype

```
FRayTracingPipelineState * PipelineStateCache::GetAndOrCreateRayTracingPipelineState(FRHICommandList & RHICmdList,const FRayTracingPipelineStateInitializer & Initializer,ERayTracingPipelineCacheFlags Flags=ERayTracingPipelineCacheFlags::Default)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513872)

Комментарий исходника

```
Retrieves RTPSO object from cache or adds a task to create it, which will be waited on by RHI thread.
May return NULL in non-blocking mode if pipeline is not already in cache.
```

<a id="sym-1515490"></a>

## PipelineStateCache::GetRayTracingPipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 215 · prototype

```
FRayTracingPipelineState * PipelineStateCache::GetRayTracingPipelineState(const FRayTracingPipelineStateSignature & Signature)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513873)

Комментарий исходника

```
Retrieves RTPSO object from cache or returns NULL if it's not found.
```

<a id="sym-1515491"></a>

## PipelineStateCache::FlushResources

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 218 · prototype

```
void PipelineStateCache::FlushResources()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513852)

Комментарий исходника

```
Evicts unused state entries based on r.pso.evictiontime time. Called in RHICommandList::BeginFrame
```

<a id="sym-1515492"></a>

## PipelineStateCache::ReportFrameHitchToCSV

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 220 · prototype

```
void PipelineStateCache::ReportFrameHitchToCSV()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513851)

<a id="sym-1515493"></a>

## PipelineStateCache::WaitForAllTasks

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 223 · prototype

```
void PipelineStateCache::WaitForAllTasks()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513903)

Комментарий исходника

```
Waits for any pending tasks to complete.
```

<a id="sym-1515494"></a>

## PipelineStateCache::Init

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 226 · prototype

```
void PipelineStateCache::Init()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513904)

Комментарий исходника

```
Initializes any required component.
```

<a id="sym-1515495"></a>

## PipelineStateCache::Shutdown

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 229 · prototype

```
void PipelineStateCache::Shutdown()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513905)

Комментарий исходника

```
Clears all pipeline cached state. Called on shutdown, calling GetAndOrCreate after this will recreate state
```

<a id="sym-1515496"></a>

## PipelineStateCache::PreCompileComplete

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 232 · prototype

```
void PipelineStateCache::PreCompileComplete()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513650)

Комментарий исходника

```
Called when PSO precompile has completed
```

<a id="sym-1515497"></a>

## PipelineStateCache::GetNumActivePipelinePrecompileTasks

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 235 · prototype

```
int32 PipelineStateCache::GetNumActivePipelinePrecompileTasks()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513836)

Комментарий исходника

```
Returns the number of PSO precompiles currently in progress
```

<a id="sym-1515498"></a>

## PipelineStateCache::IsPSOPrecachingEnabled

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 238 · prototype

```
bool PipelineStateCache::IsPSOPrecachingEnabled()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513881)

Комментарий исходника

```
Is precaching currently enabled - can help to skip certain time critical code when precaching is disabled
```

<a id="sym-1515499"></a>

## PipelineStateCache::PrecacheComputePipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 241 · prototype

```
FPSOPrecacheRequestResult PipelineStateCache::PrecacheComputePipelineState(const FComputePipelineStateInitializer & ComputeInitializer,const FPSOPrecacheRequestParams & RequestParams)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513884)

Комментарий исходника

```
Precache the compute shader and return a request ID if precached async
```

<a id="sym-1515500"></a>

## PipelineStateCache::PrecacheGraphicsPipelineState

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 244 · prototype

```
FPSOPrecacheRequestResult PipelineStateCache::PrecacheGraphicsPipelineState(const FGraphicsPipelineStateInitializer & PipelineStateInitializer,const FPSOPrecacheRequestParams & RequestParams)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513887)

Комментарий исходника

```
Precache the graphics PSO and return an optional graph event if precached async
```

<a id="sym-1515501"></a>

## PipelineStateCache::CheckPipelineStateInCache

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 247 · prototype

```
EPSOPrecacheResult PipelineStateCache::CheckPipelineStateInCache(const FGraphicsPipelineStateInitializer & PipelineStateInitializer,FGraphEventRef & OutCompletionEvent,FPSOPrecacheRequestID & OutPSOPrecacheRequestID)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513888)

Комментарий исходника

```
Retrieve the current PSO precache result state (slightly slower than IsPrecaching)
```

<a id="sym-1515502"></a>

## PipelineStateCache::CheckPipelineStateInCache

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 248 · function

```
EPSOPrecacheResult PipelineStateCache::CheckPipelineStateInCache(const FGraphicsPipelineStateInitializer & PipelineStateInitializer)
```

AST · строки 248–253

```
250 Объявляет — FGraphEventRef CompletionEvent;
251 Объявляет — FPSOPrecacheRequestID PSOPrecacheRequestID;
252 Возвращает CheckPipelineStateInCache(PipelineStateInitializer, CompletionEvent, PSOPrecacheRequestID)
```

<a id="sym-1515503"></a>

## PipelineStateCache::CheckPipelineStateInCache

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 256 · prototype

```
EPSOPrecacheResult PipelineStateCache::CheckPipelineStateInCache(FRHIComputeShader * ComputeShader,FGraphEventRef & OutCompletionEvent,FPSOPrecacheRequestID & OutPSOPrecacheRequestID)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513889)

Комментарий исходника

```
Retrieve the current PSO precache result state (slightly slower than IsPrecaching)
```

<a id="sym-1515504"></a>

## PipelineStateCache::CheckPipelineStateInCache

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 257 · function

```
EPSOPrecacheResult PipelineStateCache::CheckPipelineStateInCache(FRHIComputeShader * ComputeShader)
```

AST · строки 257–262

```
259 Объявляет — FGraphEventRef CompletionEvent;
260 Объявляет — FPSOPrecacheRequestID PSOPrecacheRequestID;
261 Возвращает CheckPipelineStateInCache(ComputeShader, CompletionEvent, PSOPrecacheRequestID)
```

<a id="sym-1515505"></a>

## PipelineStateCache::ReleasePrecachedPSO

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 265 · prototype

```
bool PipelineStateCache::ReleasePrecachedPSO(const FPSOPrecacheRequestID & PSORequest)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513891)

Комментарий исходника

```
Release the precached PSOs - returns true when PSO is queued for deletion, otherwise only the refcount was decremented
```

<a id="sym-1515506"></a>

## PipelineStateCache::GetPrecachePSOCompilationTime

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 268 · prototype

```
uint64 PipelineStateCache::GetPrecachePSOCompilationTime(bool bGraphics,uint64 PSOPrecacheHash)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513890)

Комментарий исходника

```
Retrieve the the time it took to compile this precache PSO
```

<a id="sym-1515507"></a>

## PipelineStateCache::IsPrecaching

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 271 · prototype

```
bool PipelineStateCache::IsPrecaching(const FPSOPrecacheRequestID & PSOPrecacheRequestID)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513892)

Комментарий исходника

```
Is the given PSO still precaching?
```

<a id="sym-1515508"></a>

## PipelineStateCache::IsPrecaching

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 274 · prototype

```
bool PipelineStateCache::IsPrecaching(const FGraphicsPipelineStateInitializer & PipelineStateInitializer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513893)

Комментарий исходника

```
Is the given PSO initializer still precaching?
```

<a id="sym-1515509"></a>

## PipelineStateCache::IsPrecaching

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 277 · prototype

```
bool PipelineStateCache::IsPrecaching(FRHIComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513894)

Комментарий исходника

```
Is the given PSO initializer still precaching?
```

<a id="sym-1515510"></a>

## PipelineStateCache::IsPrecaching

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 280 · prototype

```
bool PipelineStateCache::IsPrecaching()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513895)

Комментарий исходника

```
Any async precaching operations still busy
```

<a id="sym-1515511"></a>

## PipelineStateCache::BoostPrecachePriority

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 283 · prototype

```
void PipelineStateCache::BoostPrecachePriority(EPSOPrecachePriority PSOPrecachePriority,const FPSOPrecacheRequestID & PSOPrecacheRequestID)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513896)

Комментарий исходника

```
Boost the priority of the given PSO request ID
```

<a id="sym-1515512"></a>

## PipelineStateCache::NumActivePrecacheRequests

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 286 · prototype

```
uint32 PipelineStateCache::NumActivePrecacheRequests()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513898)

Комментарий исходника

```
Return number of active or pending PSO precache requests
```

<a id="sym-1515513"></a>

## PipelineStateCache::PrecachePSOsBoostToHighestPriority

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 289 · prototype

```
void PipelineStateCache::PrecachePSOsBoostToHighestPriority(bool bForceHighest)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513897)

Комментарий исходника

```
Set all subsequent high priority requests to highest priority, useful in non-interactive scenarios where maximum PSO throughput is preferable.
```

<a id="sym-1515514"></a>

## PipelineStateCache::GetPSORuntimeCreationStats

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 292 · prototype

```
FPSORuntimeCreationStats PipelineStateCache::GetPSORuntimeCreationStats()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513899)

Комментарий исходника

```
Return stats on PSOs created at runtime, including slow PSO creation stats.
```

<a id="sym-1515515"></a>

## PipelineStateCache::ResetPSOHitchTrackingStats

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 295 · prototype

```
void PipelineStateCache::ResetPSOHitchTrackingStats()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513900)

Комментарий исходника

```
Reset the PSO hitch tracking counters
```

<a id="sym-1515516"></a>

## FindRayTracingHitGroupIndex

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 300 · prototype

```
int32 FindRayTracingHitGroupIndex(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * HitGroupShader,bool bRequired=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513730)

Комментарий исходника

```
Returns the shader index within the ray tracing pipeline or INDEX_NONE if given shader does not exist.
Asserts if shader is not found but bRequired is true.
```

<a id="sym-1515517"></a>

## FindRayTracingCallableShaderIndex

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 301 · prototype

```
int32 FindRayTracingCallableShaderIndex(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * CallableShader,bool bRequired=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513731)

<a id="sym-1515518"></a>

## FindRayTracingMissShaderIndex

Source/Runtime/RHI/Public/PipelineStateCache.h, строка 302 · prototype

```
int32 FindRayTracingMissShaderIndex(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * MissShader,bool bRequired=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513732)

<a id="sym-1515519"></a>

## TPsoLruCache::FCacheEntry::FCacheEntry

Source/Runtime/RHI/Public/PsoLruCache.h, строка 38 · function

```
TPsoLruCache::FCacheEntry::FCacheEntry(const KeyType & InKey,const ValueType & InValue)
```

AST · строки 38–43

```
39 Инициализирует — : Key(InKey) , LessRecent(nullptr) , MoreRecent(nullptr) , Value(InValue)
43 Пустое тело функции.
```

<a id="sym-1515520"></a>

## TPsoLruCache::FCacheEntry::LinkBefore

Source/Runtime/RHI/Public/PsoLruCache.h, строка 46 · function

```
void TPsoLruCache::FCacheEntry::LinkBefore(FCacheEntry * Other)
```

AST · строки 46–54

```
48 Записывает в LessRecent значение Other
50 Если (Other != nullptr)
52   Записывает в Other->MoreRecent значение this
```

<a id="sym-1515521"></a>

## TPsoLruCache::FCacheEntry::Unlink

Source/Runtime/RHI/Public/PsoLruCache.h, строка 57 · function

```
void TPsoLruCache::FCacheEntry::Unlink()
```

AST · строки 57–71

```
59 Если (LessRecent != nullptr)
61   Записывает в LessRecent->MoreRecent значение MoreRecent
64 Если (MoreRecent != nullptr)
66   Записывает в MoreRecent->LessRecent значение LessRecent
69 Записывает в LessRecent значение nullptr
70 Записывает в MoreRecent значение nullptr
```

<a id="sym-1515522"></a>

## TPsoLruCache::FKeyFuncs::GetSetKey

Source/Runtime/RHI/Public/PsoLruCache.h, строка 77 · function

```
const KeyType & TPsoLruCache::FKeyFuncs::GetSetKey(const FCacheEntry * Entry)
```

Границы Ctags · строки 77–80

```
79 Возвращает Entry->Key
```

<a id="sym-1515523"></a>

## TPsoLruCache::FKeyFuncs::Matches

Source/Runtime/RHI/Public/PsoLruCache.h, строка 82 · function

```
bool TPsoLruCache::FKeyFuncs::Matches(KeyType A,KeyType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 82–85

```
84 Возвращает A == B
```

<a id="sym-1515524"></a>

## TPsoLruCache::FKeyFuncs::GetKeyHash

Source/Runtime/RHI/Public/PsoLruCache.h, строка 87 · function

```
uint32 TPsoLruCache::FKeyFuncs::GetKeyHash(KeyType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetTypeHash(Key)
```

<a id="sym-1515525"></a>

## TPsoLruCache::TPsoLruCache

Source/Runtime/RHI/Public/PsoLruCache.h, строка 96 · function

```
TPsoLruCache::TPsoLruCache()
```

AST · строки 96–100

```
97 Инициализирует — : LeastRecent(nullptr) , MostRecent(nullptr) , MaxNumElements(0)
100 Пустое тело функции.
```

<a id="sym-1515526"></a>

## TPsoLruCache::TPsoLruCache

Source/Runtime/RHI/Public/PsoLruCache.h, строка 107 · function

```
TPsoLruCache::TPsoLruCache(int32 InMaxNumElements)
```

AST · строки 107–113

```
108 Инициализирует — : LeastRecent(nullptr) , MostRecent(nullptr) , MaxNumElements(InMaxNumElements)
112 Вызывает Empty(InMaxNumElements)
```

<a id="sym-1515527"></a>

## TPsoLruCache::~TPsoLruCache

Source/Runtime/RHI/Public/PsoLruCache.h, строка 116 · function

```
TPsoLruCache::~TPsoLruCache()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Empty()
```

<a id="sym-1515528"></a>

## TPsoLruCache::Add

Source/Runtime/RHI/Public/PsoLruCache.h, строка 136 · function

```
FSetElementId TPsoLruCache::Add(const KeyType & Key,const ValueType & Value)
```

AST · строки 136–152

```
138 Вызывает check(MaxNumElements > 0 && "Cannot add values to zero size FOpenGLLruCache")
139 Вызывает check(!LookupSet.Contains(Key))
141 Вызывает check(LookupSet.Num() < MaxNumElements)
143 Объявляет — FCacheEntry* NewEntry = new FCacheEntry(Key, Value);
144 Вызывает NewEntry->LinkBefore(MostRecent)
145 Записывает в MostRecent значение NewEntry
147 Если (LeastRecent == nullptr)
149   Записывает в LeastRecent значение NewEntry
151 Возвращает LookupSet.Add(NewEntry)
```

<a id="sym-1515529"></a>

## TPsoLruCache::Contains

Source/Runtime/RHI/Public/PsoLruCache.h, строка 161 · function

```
bool TPsoLruCache::Contains(const KeyType & Key) const
```

Возвращает результат LookupSet.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает LookupSet.Contains(Key)
```

<a id="sym-1515530"></a>

## TPsoLruCache::ContainsByPredicate

Source/Runtime/RHI/Public/PsoLruCache.h, строка 174 · function

```
bool TPsoLruCache::ContainsByPredicate(Predicate Pred) const
```

AST · строки 174–185

```
176 Перебор — for (const FCacheEntry* Entry : LookupSet)
178   Если (Pred(Entry->Key, Entry->Value))
180     Возвращает true
184 Возвращает false
```

<a id="sym-1515531"></a>

## TPsoLruCache::Empty

Source/Runtime/RHI/Public/PsoLruCache.h, строка 193 · function

```
void TPsoLruCache::Empty(int32 InMaxNumElements=0)
```

AST · строки 193–207

```
195 Вызывает check(InMaxNumElements >= 0)
197 Перебор — for (FCacheEntry* Entry : LookupSet)
199   Операция — delete Entry
202 Записывает в MaxNumElements значение InMaxNumElements
203 Вызывает LookupSet.Empty(MaxNumElements)
205 Записывает в MostRecent значение nullptr
206 Записывает в LeastRecent значение nullptr
```

<a id="sym-1515532"></a>

## TPsoLruCache::FilterByPredicate

Source/Runtime/RHI/Public/PsoLruCache.h, строка 217 · function

```
TArray<ValueType> TPsoLruCache::FilterByPredicate(Predicate Pred) const
```

AST · строки 217–230

```
219 Объявляет — TArray<ValueType> Result;
221 Перебор — for (const FCacheEntry* Entry : LookupSet)
223   Если (Pred(Entry->Key, Entry->Value))
225     Вызывает Result.Add(Entry->Value)
229 Возвращает Result
```

<a id="sym-1515533"></a>

## TPsoLruCache::Find

Source/Runtime/RHI/Public/PsoLruCache.h, строка 239 · function

```
const ValueType * TPsoLruCache::Find(const KeyType & Key) const
```

AST · строки 239–249

```
241 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
243 Если (EntryPtr != nullptr)
245   Возвращает &(*EntryPtr)->Value
248 Возвращает nullptr
```

<a id="sym-1515534"></a>

## TPsoLruCache::FindAndTouch

Source/Runtime/RHI/Public/PsoLruCache.h, строка 258 · function

```
const ValueType * TPsoLruCache::FindAndTouch(const KeyType & Key)
```

AST · строки 258–270

```
260 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
262 Если (EntryPtr == nullptr)
264   Возвращает nullptr
267 Вызывает MarkAsRecent(**EntryPtr)
269 Возвращает &(*EntryPtr)->Value
```

<a id="sym-1515535"></a>

## TPsoLruCache::FindByPredicate

Source/Runtime/RHI/Public/PsoLruCache.h, строка 280 · function

```
const ValueType * TPsoLruCache::FindByPredicate(Predicate Pred) const
```

AST · строки 280–291

```
282 Перебор — for (const FCacheEntry* Entry : LookupSet)
284   Если (Pred(Entry->Key, Entry->Value))
286     Возвращает &Entry->Value
290 Возвращает nullptr
```

<a id="sym-1515536"></a>

## TPsoLruCache::GetKeys

Source/Runtime/RHI/Public/PsoLruCache.h, строка 299 · function

```
void TPsoLruCache::GetKeys(TArray<KeyType> & OutKeys) const
```

AST · строки 299–305

```
301 Перебор — for (const FCacheEntry* Entry : LookupSet)
303   Вызывает OutKeys.Add(Entry->Key)
```

<a id="sym-1515537"></a>

## TPsoLruCache::Max

Source/Runtime/RHI/Public/PsoLruCache.h, строка 313 · function

```
int32 TPsoLruCache::Max() const
```

AST · строки 313–316

```
315 Возвращает MaxNumElements
```

<a id="sym-1515538"></a>

## TPsoLruCache::Num

Source/Runtime/RHI/Public/PsoLruCache.h, строка 324 · function

```
int32 TPsoLruCache::Num() const
```

Возвращает результат LookupSet.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает LookupSet.Num()
```

<a id="sym-1515539"></a>

## TPsoLruCache::Remove

Source/Runtime/RHI/Public/PsoLruCache.h, строка 335 · function

```
void TPsoLruCache::Remove(const KeyType & Key)
```

AST · строки 335–343

```
337 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
339 Если (EntryPtr != nullptr)
341   Вызывает Remove(*EntryPtr)
```

<a id="sym-1515540"></a>

## TPsoLruCache::Remove

Source/Runtime/RHI/Public/PsoLruCache.h, строка 345 · function

```
bool TPsoLruCache::Remove(const KeyType & Key,ValueType & RemovedValue)
```

AST · строки 345–356

```
347 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
349 Если (EntryPtr != nullptr)
351   Записывает в RemovedValue значение MoveTemp((*EntryPtr)->Value)
352   Вызывает Remove(*EntryPtr)
353   Возвращает true
355 Возвращает false
```

<a id="sym-1515541"></a>

## TPsoLruCache::RemoveByPredicate

Source/Runtime/RHI/Public/PsoLruCache.h, строка 366 · function

```
int32 TPsoLruCache::RemoveByPredicate(Predicate Pred)
```

AST · строки 366–380

```
368 Объявляет — int32 NumRemoved = 0;
370 Перебор — for (const FCacheEntry* Entry : LookupSet)
372   Если (Pred(Entry->Key, Entry->Value))
374     Вызывает Remove(Entry)
375     Операция — ++NumRemoved
379 Возвращает NumRemoved
```

<a id="sym-1515542"></a>

## TPsoLruCache::RemoveLeastRecent

Source/Runtime/RHI/Public/PsoLruCache.h, строка 387 · function

```
ValueType TPsoLruCache::RemoveLeastRecent()
```

AST · строки 387–393

```
389 Вызывает check(LeastRecent)
390 Объявляет — ValueType LeastRecentElement = MoveTemp(LeastRecent->Value);
391 Вызывает Remove(LeastRecent)
392 Возвращает LeastRecentElement
```

<a id="sym-1515543"></a>

## TPsoLruCache::GetLeastRecent

Source/Runtime/RHI/Public/PsoLruCache.h, строка 400 · function

```
const ValueType TPsoLruCache::GetLeastRecent() const
```

AST · строки 400–404

```
402 Вызывает check(LeastRecent)
403 Возвращает LeastRecent->Value
```

<a id="sym-1515544"></a>

## TPsoLruCache::RemoveMostRecent

Source/Runtime/RHI/Public/PsoLruCache.h, строка 411 · function

```
ValueType TPsoLruCache::RemoveMostRecent()
```

AST · строки 411–417

```
413 Вызывает check(MostRecent)
414 Объявляет — ValueType MostRecentElement = MoveTemp(MostRecent->Value);
415 Вызывает Remove(MostRecent)
416 Возвращает MostRecentElement
```

<a id="sym-1515545"></a>

## TPsoLruCache::MarkAsRecent

Source/Runtime/RHI/Public/PsoLruCache.h, строка 419 · function

```
void TPsoLruCache::MarkAsRecent(const FSetElementId & LRUNode)
```

Передаёт управление MarkAsRecent с аргументами *LookupSet[LRUNode]. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает MarkAsRecent(*LookupSet[LRUNode])
```

<a id="sym-1515546"></a>

## TPsoLruCache::TBaseIterator::TBaseIterator

Source/Runtime/RHI/Public/PsoLruCache.h, строка 436 · function

```
TPsoLruCache::TBaseIterator::TBaseIterator()
```

AST · строки 436–438

```
437 Инициализирует — : CurrentEntry(nullptr)
438 Пустое тело функции.
```

<a id="sym-1515547"></a>

## TPsoLruCache::TBaseIterator::TBaseIterator

Source/Runtime/RHI/Public/PsoLruCache.h, строка 440 · function

```
TPsoLruCache::TBaseIterator::TBaseIterator(const TPsoLruCache & Cache)
```

AST · строки 440–442

```
441 Инициализирует — : CurrentEntry(Cache.MostRecent)
442 Пустое тело функции.
```

<a id="sym-1515548"></a>

## TPsoLruCache::TBaseIterator::operator ++

Source/Runtime/RHI/Public/PsoLruCache.h, строка 446 · function

```
TBaseIterator & TPsoLruCache::TBaseIterator::operator ++()
```

Границы Ctags · строки 446–450

```
448 Вызывает Increment()
449 Возвращает *this
```

<a id="sym-1515549"></a>

## TPsoLruCache::operator ==

Source/Runtime/RHI/Public/PsoLruCache.h, строка 452 · function

```
bool TPsoLruCache::operator ==(const TBaseIterator & Lhs,const TBaseIterator & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.CurrentEntry и правого операнда Rhs.CurrentEntry.

AST · строки 452–455

```
454 Возвращает Lhs.CurrentEntry == Rhs.CurrentEntry
```

<a id="sym-1515550"></a>

## TPsoLruCache::operator !=

Source/Runtime/RHI/Public/PsoLruCache.h, строка 457 · function

```
bool TPsoLruCache::operator !=(const TBaseIterator & Lhs,const TBaseIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.CurrentEntry и правого операнда Rhs.CurrentEntry.

AST · строки 457–460

```
459 Возвращает Lhs.CurrentEntry != Rhs.CurrentEntry
```

<a id="sym-1515551"></a>

## TPsoLruCache::TBaseIterator::operator ->

Source/Runtime/RHI/Public/PsoLruCache.h, строка 462 · function

```
ValueType & TPsoLruCache::TBaseIterator::operator ->() const
```

Границы Ctags · строки 462–466

```
464 Вызывает check(CurrentEntry != nullptr)
465 Возвращает CurrentEntry->Value
```

<a id="sym-1515552"></a>

## TPsoLruCache::TBaseIterator::operator *

Source/Runtime/RHI/Public/PsoLruCache.h, строка 468 · function

```
ValueType & TPsoLruCache::TBaseIterator::operator *() const
```

Границы Ctags · строки 468–472

```
470 Вызывает check(CurrentEntry != nullptr)
471 Возвращает CurrentEntry->Value
```

<a id="sym-1515553"></a>

## TPsoLruCache::TBaseIterator::operator bool

Source/Runtime/RHI/Public/PsoLruCache.h, строка 474 · function

```
TPsoLruCache::TBaseIterator::operator bool() const
```

Границы Ctags · строки 474–477

```
476 Возвращает (CurrentEntry != nullptr)
```

<a id="sym-1515554"></a>

## TPsoLruCache::TBaseIterator::operator !

Source/Runtime/RHI/Public/PsoLruCache.h, строка 479 · function

```
bool TPsoLruCache::TBaseIterator::operator !() const
```

AST · строки 479–482

```
481 Возвращает !(bool)*this
```

<a id="sym-1515555"></a>

## TPsoLruCache::TBaseIterator::Key

Source/Runtime/RHI/Public/PsoLruCache.h, строка 486 · function

```
KeyType & TPsoLruCache::TBaseIterator::Key() const
```

Границы Ctags · строки 486–490

```
488 Вызывает check(CurrentEntry != nullptr)
489 Возвращает CurrentEntry->Key
```

<a id="sym-1515556"></a>

## TPsoLruCache::TBaseIterator::Value

Source/Runtime/RHI/Public/PsoLruCache.h, строка 492 · function

```
ValueType & TPsoLruCache::TBaseIterator::Value() const
```

Границы Ctags · строки 492–496

```
494 Вызывает check(CurrentEntry != nullptr)
495 Возвращает CurrentEntry->Value
```

<a id="sym-1515557"></a>

## TPsoLruCache::TBaseIterator::GetCurrentEntry

Source/Runtime/RHI/Public/PsoLruCache.h, строка 500 · function

```
FCacheEntry * TPsoLruCache::TBaseIterator::GetCurrentEntry()
```

AST · строки 500–503

```
502 Возвращает CurrentEntry
```

<a id="sym-1515558"></a>

## TPsoLruCache::TBaseIterator::Increment

Source/Runtime/RHI/Public/PsoLruCache.h, строка 505 · function

```
void TPsoLruCache::TBaseIterator::Increment()
```

AST · строки 505–509

```
507 Вызывает check(CurrentEntry != nullptr)
508 Записывает в CurrentEntry значение CurrentEntry->LessRecent
```

<a id="sym-1515559"></a>

## TPsoLruCache::TConstIterator::TConstIterator

Source/Runtime/RHI/Public/PsoLruCache.h, строка 525 · function

```
TPsoLruCache::TConstIterator::TConstIterator()
```

AST · строки 525–527

```
526 Инициализирует — : TBaseIterator<true>()
527 Пустое тело функции.
```

<a id="sym-1515560"></a>

## TPsoLruCache::TConstIterator::TConstIterator

Source/Runtime/RHI/Public/PsoLruCache.h, строка 529 · function

```
TPsoLruCache::TConstIterator::TConstIterator(const TPsoLruCache & Cache)
```

AST · строки 529–531

```
530 Инициализирует — : TBaseIterator<true>(Cache)
531 Пустое тело функции.
```

<a id="sym-1515561"></a>

## TPsoLruCache::TIterator::TIterator

Source/Runtime/RHI/Public/PsoLruCache.h, строка 543 · function

```
TPsoLruCache::TIterator::TIterator()
```

AST · строки 543–546

```
544 Инициализирует — : TBaseIterator<false>() , Cache(nullptr)
546 Пустое тело функции.
```

<a id="sym-1515562"></a>

## TPsoLruCache::TIterator::TIterator

Source/Runtime/RHI/Public/PsoLruCache.h, строка 548 · function

```
TPsoLruCache::TIterator::TIterator(TPsoLruCache & InCache)
```

AST · строки 548–551

```
549 Инициализирует — : TBaseIterator<false>(InCache) , Cache(&InCache)
551 Пустое тело функции.
```

<a id="sym-1515563"></a>

## TPsoLruCache::TIterator::RemoveCurrentAndIncrement

Source/Runtime/RHI/Public/PsoLruCache.h, строка 554 · function

```
void TPsoLruCache::TIterator::RemoveCurrentAndIncrement()
```

AST · строки 554–561

```
556 Вызывает check(Cache != nullptr)
558 Объявляет — FCacheEntry* MoreRecentEntry = this->GetCurrentEntry();
559 Вызывает this->Increment()
560 Вызывает Cache->Remove(MoreRecentEntry)
```

<a id="sym-1515564"></a>

## TPsoLruCache::MarkAsRecent

Source/Runtime/RHI/Public/PsoLruCache.h, строка 575 · function

```
void TPsoLruCache::MarkAsRecent(FCacheEntry & Entry)
```

AST · строки 575–593

```
577 Вызывает check(LeastRecent != nullptr)
578 Вызывает check(MostRecent != nullptr)
581 Если ((&Entry == LeastRecent) && (LeastRecent->MoreRecent != nullptr))
583   Записывает в LeastRecent значение LeastRecent->MoreRecent
587 Если (&Entry != MostRecent)
589   Вызывает Entry.Unlink()
590   Вызывает Entry.LinkBefore(MostRecent)
591   Записывает в MostRecent значение &Entry
```

<a id="sym-1515565"></a>

## TPsoLruCache::Remove

Source/Runtime/RHI/Public/PsoLruCache.h, строка 600 · function

```
void TPsoLruCache::Remove(FCacheEntry * Entry)
```

AST · строки 600–621

```
602 Если (Entry == nullptr)
604   Завершает вызов без значения
607 Вызывает LookupSet.Remove(Entry->Key)
609 Если (Entry == LeastRecent)
611   Записывает в LeastRecent значение Entry->MoreRecent
614 Если (Entry == MostRecent)
616   Записывает в MostRecent значение Entry->LessRecent
619 Вызывает Entry->Unlink()
620 Операция — delete Entry
```

<a id="sym-1515566"></a>

## begin

Source/Runtime/RHI/Public/PsoLruCache.h, строка 625 · function

```
TIterator begin(TPsoLruCache & Cache)
```

Возвращает результат TIterator с аргументами Cache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–625

```
625 Возвращает TIterator(Cache)
```

<a id="sym-1515567"></a>

## begin

Source/Runtime/RHI/Public/PsoLruCache.h, строка 626 · function

```
TConstIterator begin(const TPsoLruCache & Cache)
```

Возвращает результат TConstIterator с аргументами Cache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–626

```
626 Возвращает TConstIterator(Cache)
```

<a id="sym-1515568"></a>

## end

Source/Runtime/RHI/Public/PsoLruCache.h, строка 627 · function

```
TIterator end(TPsoLruCache & Cache)
```

Возвращает результат TIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–627

```
627 Возвращает TIterator()
```

<a id="sym-1515569"></a>

## end

Source/Runtime/RHI/Public/PsoLruCache.h, строка 628 · function

```
TConstIterator end(const TPsoLruCache & Cache)
```

Возвращает результат TConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–628

```
628 Возвращает TConstIterator()
```

<a id="sym-1515570"></a>

## IsRHIDeviceAMD

Source/Runtime/RHI/Public/RHI.h, строка 34 · prototype

```
bool IsRHIDeviceAMD()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513962)

Комментарий исходника

```
to trigger GPU specific optimizations and fallbacks
```

<a id="sym-1515571"></a>

## IsRHIDeviceIntel

Source/Runtime/RHI/Public/RHI.h, строка 37 · prototype

```
bool IsRHIDeviceIntel()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513963)

Комментарий исходника

```
to trigger GPU specific optimizations and fallbacks
```

<a id="sym-1515572"></a>

## IsRHIDeviceNVIDIA

Source/Runtime/RHI/Public/RHI.h, строка 40 · prototype

```
bool IsRHIDeviceNVIDIA()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513964)

Комментарий исходника

```
to trigger GPU specific optimizations and fallbacks
```

<a id="sym-1515573"></a>

## IsRHIDeviceQualcomm

Source/Runtime/RHI/Public/RHI.h, строка 43 · prototype

```
bool IsRHIDeviceQualcomm()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513965)

Комментарий исходника

```
to trigger GPU specific optimizations and fallbacks
```

<a id="sym-1515574"></a>

## IsRHIDeviceApple

Source/Runtime/RHI/Public/RHI.h, строка 46 · prototype

```
bool IsRHIDeviceApple()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513966)

Комментарий исходника

```
to trigger GPU specific optimizations and fallbacks
```

<a id="sym-1515575"></a>

## GetRHIDeviceVendorId

Source/Runtime/RHI/Public/RHI.h, строка 48 · prototype

```
EGpuVendorId GetRHIDeviceVendorId()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513967)

<a id="sym-1515576"></a>

## UE::RHI::UseGPUCrashDebugging

Source/Runtime/RHI/Public/RHI.h, строка 53 · prototype

```
bool UE::RHI::UseGPUCrashDebugging()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513997)

Комментарий исходника

```
Returns true when GPU crash debugging is enabled.
```

<a id="sym-1515577"></a>

## UE::RHI::UseGPUCrashBreadcrumbs

Source/Runtime/RHI/Public/RHI.h, строка 56 · prototype

```
bool UE::RHI::UseGPUCrashBreadcrumbs()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513999)

Комментарий исходника

```
True when using engine-managed GPU breadcrumb tracking
```

<a id="sym-1515578"></a>

## UE::RHI::ShouldEnableGPUCrashFeature

Source/Runtime/RHI/Public/RHI.h, строка 59 · prototype

```
bool UE::RHI::ShouldEnableGPUCrashFeature(IConsoleVariable & CVar,TCHAR const * CommandLineSwitch)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513998)

Комментарий исходника

```
Used to determine whether specific GPU crash debugging features are enabled given the combination of command line switches and console variable settings
```

<a id="sym-1515579"></a>

## RHIGetMetalShaderLanguageVersion

Source/Runtime/RHI/Public/RHI.h, строка 63 · prototype

```
uint32 RHIGetMetalShaderLanguageVersion(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513968)

Комментарий исходника

```
helper to return the shader language version for Metal shader.
```

<a id="sym-1515580"></a>

## RHIGetPreviewFeatureLevel

Source/Runtime/RHI/Public/RHI.h, строка 66 · prototype

```
bool RHIGetPreviewFeatureLevel(ERHIFeatureLevel::Type & PreviewFeatureLevelOUT)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513970)

Комментарий исходника

```
helper to check if a preview feature level has been requested.
```

<a id="sym-1515581"></a>

## RHIPreferredPixelFormatHint

Source/Runtime/RHI/Public/RHI.h, строка 70 · prototype

```
EPixelFormat RHIPreferredPixelFormatHint(EPixelFormat PreferredPixelFormat)
```

Комментарий исходника

```
helper to check if preferred EPixelFormat is supported, return one if it is not
```

<a id="sym-1515582"></a>

## RHIGetPreferredClearUAVRectPSResourceType

Source/Runtime/RHI/Public/RHI.h, строка 73 · prototype

```
int32 RHIGetPreferredClearUAVRectPSResourceType(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513971)

Комментарий исходника

```
helper to check which resource type should be used for clear (UAV) replacement shaders.
```

<a id="sym-1515583"></a>

## RHIDumpResourceMemoryToCSV

Source/Runtime/RHI/Public/RHI.h, строка 76 · prototype

```
void RHIDumpResourceMemoryToCSV()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513960)

Комментарий исходника

```
helper to force dump all RHI resource to CSV file
```

<a id="sym-1515584"></a>

## RHISupportsVolumeTextureRendering

Source/Runtime/RHI/Public/RHI.h, строка 79 · prototype

```
bool RHISupportsVolumeTextureRendering(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513972)

Комментарий исходника

```
helper to check whether rendering to volume textures is supported. This takes both GSupportsVolumeTextureRendering and DDPI entries into account as this is dependent on the preview platform.
```

<a id="sym-1515585"></a>

## FRHIResourceStats::FRHIResourceStats

Source/Runtime/RHI/Public/RHI.h, строка 98 · function

```
FRHIResourceStats::FRHIResourceStats(const FName & InName,const FName & InOwnerName,const FString & InType,const FString & InFlags,const uint64 & InSizeInBytes,bool bInResident,bool bInMarkedForDelete,bool bInTransient,bool bInStreaming,bool bInRT,bool bInDS,bool bInUAV,bool bInRTAS,bool bInHasFlags)
```

AST · строки 98–114

```
100 Инициализирует — : Name(InName) , OwnerName(InOwnerName) , Type(InType) , Flags(InFlags) , SizeInBytes(InSizeInBytes) , bResident(bInResident) , bMarkedForDelete(bInMarkedForDelete) , bTransient(bInTransient) , bStreaming(bInStreaming) , bRenderTarget(bInRT) , bDepthStencil(bInDS) , bUnorderedAccessView(bInUAV) , bRayTracingAccelerationStructure(bInRTAS) , bHasFlags(bInHasFlags)
114 Пустое тело функции.
```

<a id="sym-1515586"></a>

## RHIGetTrackedResourceStats

Source/Runtime/RHI/Public/RHI.h, строка 117 · prototype

```
void RHIGetTrackedResourceStats(TArray<TSharedPtr<FRHIResourceStats>> & OutResourceStats)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513956)

<a id="sym-1515587"></a>

## CalculateMSAASampleArrayIndex

Source/Runtime/RHI/Public/RHI.h, строка 122 · prototype

```
int32 CalculateMSAASampleArrayIndex(int32 NumSamples,int32 SampleIndex)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513979)

Комментарий исходника

```
Calculate the index of the sample in GRHIDefaultMSAASampleOffsets
```

<a id="sym-1515588"></a>

## GetMSAASampleOffsets

Source/Runtime/RHI/Public/RHI.h, строка 125 · function

```
FVector2f GetMSAASampleOffsets(int32 NumSamples,int32 SampleIndex)
```

AST · строки 125–128

```
127 Возвращает GRHIDefaultMSAASampleOffsets[CalculateMSAASampleArrayIndex(NumSamples, SampleIndex)]
```

<a id="sym-1515589"></a>

## RHIInitDefaultPixelFormatCapabilities

Source/Runtime/RHI/Public/RHI.h, строка 131 · prototype

```
void RHIInitDefaultPixelFormatCapabilities()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513980)

Комментарий исходника

```
Initialize the 'best guess' pixel format capabilities. Platform formats and support must be filled out before calling this.
```

<a id="sym-1515590"></a>

## RHIPixelFormatHasCapabilities

Source/Runtime/RHI/Public/RHI.h, строка 133 · function

```
bool RHIPixelFormatHasCapabilities(EPixelFormat InFormat,EPixelFormatCapabilities InCapabilities)
```

Возвращает результат UE::PixelFormat::HasCapabilities с аргументами InFormat, InCapabilities. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает UE::PixelFormat::HasCapabilities(InFormat, InCapabilities)
```

<a id="sym-1515591"></a>

## RHIIsTypedUAVLoadSupported

Source/Runtime/RHI/Public/RHI.h, строка 138 · function

```
bool RHIIsTypedUAVLoadSupported(EPixelFormat InFormat)
```

Возвращает результат UE::PixelFormat::HasCapabilities с аргументами InFormat, EPixelFormatCapabilities::TypedUAVLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает UE::PixelFormat::HasCapabilities(InFormat, EPixelFormatCapabilities::TypedUAVLoad)
```

<a id="sym-1515592"></a>

## RHIIsTypedUAVStoreSupported

Source/Runtime/RHI/Public/RHI.h, строка 143 · function

```
bool RHIIsTypedUAVStoreSupported(EPixelFormat InFormat)
```

Возвращает результат UE::PixelFormat::HasCapabilities с аргументами InFormat, EPixelFormatCapabilities::TypedUAVStore. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает UE::PixelFormat::HasCapabilities(InFormat, EPixelFormatCapabilities::TypedUAVStore)
```

<a id="sym-1515593"></a>

## CalculateImageBytes

Source/Runtime/RHI/Public/RHI.h, строка 152 · prototype

```
SIZE_T CalculateImageBytes(uint32 SizeX,uint32 SizeY,uint32 SizeZ,uint8 Format)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513981)

Комментарий исходника

```
Returns the memory required to store an image in the given pixel format (EPixelFormat). Use
GPixelFormats[Format].Get2D/3DImageSizeInBytes instead, unless you need PF_A1.
```

<a id="sym-1515594"></a>

## AdjustProjectionMatrixForRHI

Source/Runtime/RHI/Public/RHI.h, строка 161 · function

```
FMatrix AdjustProjectionMatrixForRHI(const FMatrix & InProjectionMatrix)
```

AST · строки 161–166

```
163 Объявляет — FScaleMatrix ClipSpaceFixScale(FVector(1.0f, GProjectionSignY, 1.0f - GMinClipZ));
164 Объявляет — FTranslationMatrix ClipSpaceFixTranslate(FVector(0.0f, 0.0f, GMinClipZ));
165 Возвращает InProjectionMatrix * ClipSpaceFixScale * ClipSpaceFixTranslate
```

<a id="sym-1515595"></a>

## RHISetMobilePreviewFeatureLevel

Source/Runtime/RHI/Public/RHI.h, строка 169 · prototype

```
void RHISetMobilePreviewFeatureLevel(ERHIFeatureLevel::Type MobilePreviewFeatureLevel)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513969)

Комментарий исходника

```
Set runtime selection of mobile feature level preview.
```

<a id="sym-1515596"></a>

## FVertexElement::FVertexElement

Source/Runtime/RHI/Public/RHI.h, строка 184 · function

```
FVertexElement::FVertexElement()
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-1515597"></a>

## FVertexElement::FVertexElement

Source/Runtime/RHI/Public/RHI.h, строка 185 · function

```
FVertexElement::FVertexElement(uint8 InStreamIndex,uint8 InOffset,EVertexElementType InType,uint8 InAttributeIndex,uint16 InStride,bool bInUseInstanceIndex=false)
```

AST · строки 185–192

```
185 Инициализирует — : StreamIndex(InStreamIndex), Offset(InOffset), Type(InType), AttributeIndex(InAttributeIndex), Stride(InStride), bUseInstanceIndex(bInUseInstanceIndex)
192 Пустое тело функции.
```

<a id="sym-1515598"></a>

## FVertexElement::operator ==

Source/Runtime/RHI/Public/RHI.h, строка 194 · function

```
bool FVertexElement::operator ==(const FVertexElement & Other) const
```

AST · строки 194–202

```
196 Возвращает (StreamIndex == Other.StreamIndex && Offset == Other.Offset && Type == Other.Type && AttributeIndex == Other.AttributeIndex && Stride == Other.Stride && bUseInstanceIndex == Other.bUseInstanceIndex)
```

<a id="sym-1515599"></a>

## operator <<

Source/Runtime/RHI/Public/RHI.h, строка 204 · function

```
FArchive & operator <<(FArchive & Ar,FVertexElement & Element)
```

Границы Ctags · строки 204–213

```
206 Операция — Ar << Element.StreamIndex
207 Операция — Ar << Element.Offset
208 Операция — Ar << Element.Type
209 Операция — Ar << Element.AttributeIndex
210 Операция — Ar << Element.Stride
211 Операция — Ar << Element.bUseInstanceIndex
212 Возвращает Ar
```

<a id="sym-1515600"></a>

## FVertexElement::ToString

Source/Runtime/RHI/Public/RHI.h, строка 214 · prototype

```
FString FVertexElement::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513919)

<a id="sym-1515601"></a>

## FVertexElement::FromString

Source/Runtime/RHI/Public/RHI.h, строка 215 · prototype

```
void FVertexElement::FromString(const FString & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513920)

<a id="sym-1515602"></a>

## FVertexElement::FromString

Source/Runtime/RHI/Public/RHI.h, строка 216 · prototype

```
void FVertexElement::FromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513921)

<a id="sym-1515603"></a>

## FSamplerStateInitializerRHI::FSamplerStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 223 · function

```
FSamplerStateInitializerRHI::FSamplerStateInitializerRHI()
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1515604"></a>

## FSamplerStateInitializerRHI::FSamplerStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 224 · function

```
FSamplerStateInitializerRHI::FSamplerStateInitializerRHI(ESamplerFilter InFilter,ESamplerAddressMode InAddressU=AM_Wrap,ESamplerAddressMode InAddressV=AM_Wrap,ESamplerAddressMode InAddressW=AM_Wrap,float InMipBias=0,int32 InMaxAnisotropy=0,float InMinMipLevel=0,float InMaxMipLevel=FLT_MAX,uint32 InBorderColor=0,ESamplerCompareFunction InSamplerComparisonFunction=SCF_Never)
```

AST · строки 224–248

```
237 Инициализирует — : Filter(InFilter) , AddressU(InAddressU) , AddressV(InAddressV) , AddressW(InAddressW) , MipBias(InMipBias) , MinMipLevel(InMinMipLevel) , MaxMipLevel(InMaxMipLevel) , MaxAnisotropy(InMaxAnisotropy) , BorderColor(InBorderColor) , SamplerComparisonFunction(InSamplerComparisonFunction)
247 Пустое тело функции.
```

<a id="sym-1515605"></a>

## FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 277 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI()
```

Явное объявление · строки 277–277

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515606"></a>

## FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 278 · prototype

```
FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI(const FRasterizerStateInitializerRHI &)
```

Явное объявление · строки 278–278

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515607"></a>

## FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 279 · prototype

```
FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI(FRasterizerStateInitializerRHI &&)
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515608"></a>

## FRasterizerStateInitializerRHI::operator =

Source/Runtime/RHI/Public/RHI.h, строка 280 · prototype

```
FRasterizerStateInitializerRHI & FRasterizerStateInitializerRHI::operator =(const FRasterizerStateInitializerRHI &)
```

Явное объявление · строки 280–280

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1515609"></a>

## FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 283 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI(ERasterizerFillMode InFillMode,ERasterizerCullMode InCullMode,bool bInAllowMSAA)
```

AST · строки 283–288

```
284 Инициализирует — : FillMode(InFillMode) , CullMode(InCullMode) , bAllowMSAA(bInAllowMSAA)
287 Пустое тело функции.
```

<a id="sym-1515610"></a>

## FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 290 · function

```
FRasterizerStateInitializerRHI::FRasterizerStateInitializerRHI(ERasterizerFillMode InFillMode,ERasterizerCullMode InCullMode,float InDepthBias,float InSlopeScaleDepthBias,ERasterizerDepthClipMode InDepthClipMode,bool bInAllowMSAA)
```

AST · строки 290–298

```
291 Инициализирует — : FillMode(InFillMode) , CullMode(InCullMode) , DepthBias(InDepthBias) , SlopeScaleDepthBias(InSlopeScaleDepthBias) , DepthClipMode(InDepthClipMode) , bAllowMSAA(bInAllowMSAA)
297 Пустое тело функции.
```

<a id="sym-1515611"></a>

## operator <<

Source/Runtime/RHI/Public/RHI.h, строка 300 · function

```
FArchive & operator <<(FArchive & Ar,FRasterizerStateInitializerRHI & RasterizerStateInitializer)
```

Границы Ctags · строки 300–309

```
302 Операция — Ar << RasterizerStateInitializer.FillMode
303 Операция — Ar << RasterizerStateInitializer.CullMode
304 Операция — Ar << RasterizerStateInitializer.DepthBias
305 Операция — Ar << RasterizerStateInitializer.SlopeScaleDepthBias
306 Операция — Ar << RasterizerStateInitializer.DepthClipMode
307 Операция — Ar << RasterizerStateInitializer.bAllowMSAA
308 Возвращает Ar
```

<a id="sym-1515612"></a>

## FDepthStencilStateInitializerRHI::FDepthStencilStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 333 · function

```
FDepthStencilStateInitializerRHI::FDepthStencilStateInitializerRHI(bool bInEnableDepthWrite=true,ECompareFunction InDepthTest=CF_LessEqual,bool bInEnableFrontFaceStencil=false,ECompareFunction InFrontFaceStencilTest=CF_Always,EStencilOp InFrontFaceStencilFailStencilOp=SO_Keep,EStencilOp InFrontFaceDepthFailStencilOp=SO_Keep,EStencilOp InFrontFacePassStencilOp=SO_Keep,bool bInEnableBackFaceStencil=false,ECompareFunction InBackFaceStencilTest=CF_Always,EStencilOp InBackFaceStencilFailStencilOp=SO_Keep,EStencilOp InBackFaceDepthFailStencilOp=SO_Keep,EStencilOp InBackFacePassStencilOp=SO_Keep,uint8 InStencilReadMask=0xFF,uint8 InStencilWriteMask=0xFF)
```

AST · строки 333–363

```
349 Инициализирует — : bEnableDepthWrite(bInEnableDepthWrite) , DepthTest(InDepthTest) , bEnableFrontFaceStencil(bInEnableFrontFaceStencil) , FrontFaceStencilTest(InFrontFaceStencilTest) , FrontFaceStencilFailStencilOp(InFrontFaceStencilFailStencilOp) , FrontFaceDepthFailStencilOp(InFrontFaceDepthFailStencilOp) , FrontFacePassStencilOp(InFrontFacePassStencilOp) , bEnableBackFaceStencil(bInEnableBackFaceStencil) , BackFaceStencilTest(InBackFaceStencilTest) , BackFaceStencilFailStencilOp(InBackFaceStencilFailStencilOp) , BackFaceDepthFailStencilOp(InBackFaceDepthFailStencilOp) , BackFacePassStencilOp(InBackFacePassStencilOp) , StencilReadMask(InStencilReadMask) , StencilWriteMask(InStencilWriteMask)
363 Пустое тело функции.
```

<a id="sym-1515613"></a>

## operator <<

Source/Runtime/RHI/Public/RHI.h, строка 365 · function

```
FArchive & operator <<(FArchive & Ar,FDepthStencilStateInitializerRHI & DepthStencilStateInitializer)
```

Границы Ctags · строки 365–382

```
367 Операция — Ar << DepthStencilStateInitializer.bEnableDepthWrite
368 Операция — Ar << DepthStencilStateInitializer.DepthTest
369 Операция — Ar << DepthStencilStateInitializer.bEnableFrontFaceStencil
370 Операция — Ar << DepthStencilStateInitializer.FrontFaceStencilTest
371 Операция — Ar << DepthStencilStateInitializer.FrontFaceStencilFailStencilOp
372 Операция — Ar << DepthStencilStateInitializer.FrontFaceDepthFailStencilOp
373 Операция — Ar << DepthStencilStateInitializer.FrontFacePassStencilOp
374 Операция — Ar << DepthStencilStateInitializer.bEnableBackFaceStencil
375 Операция — Ar << DepthStencilStateInitializer.BackFaceStencilTest
376 Операция — Ar << DepthStencilStateInitializer.BackFaceStencilFailStencilOp
377 Операция — Ar << DepthStencilStateInitializer.BackFaceDepthFailStencilOp
378 Операция — Ar << DepthStencilStateInitializer.BackFacePassStencilOp
379 Операция — Ar << DepthStencilStateInitializer.StencilReadMask
380 Операция — Ar << DepthStencilStateInitializer.StencilWriteMask
381 Возвращает Ar
```

<a id="sym-1515614"></a>

## FDepthStencilStateInitializerRHI::ToString

Source/Runtime/RHI/Public/RHI.h, строка 387 · prototype

```
FString FDepthStencilStateInitializerRHI::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513929)

<a id="sym-1515615"></a>

## FDepthStencilStateInitializerRHI::FromString

Source/Runtime/RHI/Public/RHI.h, строка 388 · prototype

```
void FDepthStencilStateInitializerRHI::FromString(const FString & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513930)

<a id="sym-1515616"></a>

## FDepthStencilStateInitializerRHI::FromString

Source/Runtime/RHI/Public/RHI.h, строка 389 · prototype

```
void FDepthStencilStateInitializerRHI::FromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513931)

<a id="sym-1515617"></a>

## FBlendStateInitializerRHI::FRenderTarget::FRenderTarget

Source/Runtime/RHI/Public/RHI.h, строка 410 · function

```
FBlendStateInitializerRHI::FRenderTarget::FRenderTarget(EBlendOperation InColorBlendOp=BO_Add,EBlendFactor InColorSrcBlend=BF_One,EBlendFactor InColorDestBlend=BF_Zero,EBlendOperation InAlphaBlendOp=BO_Add,EBlendFactor InAlphaSrcBlend=BF_One,EBlendFactor InAlphaDestBlend=BF_Zero,EColorWriteMask InColorWriteMask=CW_RGBA)
```

AST · строки 410–426

```
419 Инициализирует — : ColorBlendOp(InColorBlendOp) , ColorSrcBlend(InColorSrcBlend) , ColorDestBlend(InColorDestBlend) , AlphaBlendOp(InAlphaBlendOp) , AlphaSrcBlend(InAlphaSrcBlend) , AlphaDestBlend(InAlphaDestBlend) , ColorWriteMask(InColorWriteMask)
426 Пустое тело функции.
```

<a id="sym-1515618"></a>

## FBlendStateInitializerRHI::operator <<

Source/Runtime/RHI/Public/RHI.h, строка 428 · function

```
FArchive & FBlendStateInitializerRHI::operator <<(FArchive & Ar,FRenderTarget & RenderTarget)
```

Границы Ctags · строки 428–438

```
430 Операция — Ar << RenderTarget.ColorBlendOp
431 Операция — Ar << RenderTarget.ColorSrcBlend
432 Операция — Ar << RenderTarget.ColorDestBlend
433 Операция — Ar << RenderTarget.AlphaBlendOp
434 Операция — Ar << RenderTarget.AlphaSrcBlend
435 Операция — Ar << RenderTarget.AlphaDestBlend
436 Операция — Ar << RenderTarget.ColorWriteMask
437 Возвращает Ar
```

<a id="sym-1515619"></a>

## FBlendStateInitializerRHI::FRenderTarget::ToString

Source/Runtime/RHI/Public/RHI.h, строка 440 · prototype

```
FString FBlendStateInitializerRHI::FRenderTarget::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513939)

<a id="sym-1515620"></a>

## FBlendStateInitializerRHI::FRenderTarget::FromString

Source/Runtime/RHI/Public/RHI.h, строка 441 · prototype

```
void FBlendStateInitializerRHI::FRenderTarget::FromString(const TArray<FString> & Parts,int32 Index)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513940)

<a id="sym-1515621"></a>

## FBlendStateInitializerRHI::FRenderTarget::FromString

Source/Runtime/RHI/Public/RHI.h, строка 442 · prototype

```
void FBlendStateInitializerRHI::FRenderTarget::FromString(TArrayView<const FStringView> Parts)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513941)

<a id="sym-1515622"></a>

## FBlendStateInitializerRHI::FBlendStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 445 · function

```
FBlendStateInitializerRHI::FBlendStateInitializerRHI()
```

AST · строки 445–445

```
445 Пустое тело функции.
```

<a id="sym-1515623"></a>

## FBlendStateInitializerRHI::FBlendStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 447 · function

```
FBlendStateInitializerRHI::FBlendStateInitializerRHI(const FRenderTarget & InRenderTargetBlendState,bool bInUseAlphaToCoverage=false)
```

AST · строки 447–452

```
448 Инициализирует — : bUseIndependentRenderTargetBlendStates(false) , bUseAlphaToCoverage(bInUseAlphaToCoverage)
451 Записывает в RenderTargets[0] значение InRenderTargetBlendState
```

<a id="sym-1515624"></a>

## FBlendStateInitializerRHI::FBlendStateInitializerRHI

Source/Runtime/RHI/Public/RHI.h, строка 455 · function

```
FBlendStateInitializerRHI::FBlendStateInitializerRHI(const TStaticArray<FRenderTarget,NumRenderTargets> & InRenderTargetBlendStates,bool bInUseAlphaToCoverage=false)
```

AST · строки 455–465

```
456 Инициализирует — : bUseIndependentRenderTargetBlendStates(NumRenderTargets > 1) , bUseAlphaToCoverage(bInUseAlphaToCoverage)
459 Операция — static_assert(NumRenderTargets <= MaxSimultaneousRenderTargets, "Too many render target blend states.");
461 Цикл — for(uint32 RenderTargetIndex = 0;RenderTargetIndex < NumRenderTargets;++RenderTargetIndex)
463   Записывает в RenderTargets[RenderTargetIndex] значение InRenderTargetBlendStates[RenderTargetIndex]
```

<a id="sym-1515625"></a>

## operator <<

Source/Runtime/RHI/Public/RHI.h, строка 471 · function

```
FArchive & operator <<(FArchive & Ar,FBlendStateInitializerRHI & BlendStateInitializer)
```

Границы Ctags · строки 471–477

```
473 Операция — Ar << BlendStateInitializer.RenderTargets
474 Операция — Ar << BlendStateInitializer.bUseIndependentRenderTargetBlendStates
475 Операция — Ar << BlendStateInitializer.bUseAlphaToCoverage
476 Возвращает Ar
```

<a id="sym-1515626"></a>

## FBlendStateInitializerRHI::ToString

Source/Runtime/RHI/Public/RHI.h, строка 485 · prototype

```
FString FBlendStateInitializerRHI::ToString() const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513933)

<a id="sym-1515627"></a>

## FBlendStateInitializerRHI::FromString

Source/Runtime/RHI/Public/RHI.h, строка 486 · prototype

```
void FBlendStateInitializerRHI::FromString(const FString & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513934)

<a id="sym-1515628"></a>

## FBlendStateInitializerRHI::FromString

Source/Runtime/RHI/Public/RHI.h, строка 487 · prototype

```
void FBlendStateInitializerRHI::FromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513935)

<a id="sym-1515629"></a>

## FViewportBounds::FViewportBounds

Source/Runtime/RHI/Public/RHI.h, строка 505 · function

```
FViewportBounds::FViewportBounds()
```

AST · строки 505–505

```
505 Пустое тело функции.
```

<a id="sym-1515630"></a>

## FViewportBounds::FViewportBounds

Source/Runtime/RHI/Public/RHI.h, строка 507 · function

```
FViewportBounds::FViewportBounds(float InTopLeftX,float InTopLeftY,float InWidth,float InHeight,float InMinDepth=0.0f,float InMaxDepth=1.0f)
```

AST · строки 507–510

```
508 Инициализирует — :TopLeftX(InTopLeftX), TopLeftY(InTopLeftY), Width(InWidth), Height(InHeight), MinDepth(InMinDepth), MaxDepth(InMaxDepth)
509 Пустое тело функции.
```

<a id="sym-1515631"></a>

## FVRamAllocation::FVRamAllocation

Source/Runtime/RHI/Public/RHI.h, строка 517 · prototype

```
FVRamAllocation::FVRamAllocation()
```

Явное объявление · строки 517–517

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515632"></a>

## FVRamAllocation::FVRamAllocation

Source/Runtime/RHI/Public/RHI.h, строка 518 · function

```
FVRamAllocation::FVRamAllocation(uint64 InAllocationStart,uint64 InAllocationSize)
```

AST · строки 518–522

```
519 Инициализирует — : AllocationStart(InAllocationStart) , AllocationSize(InAllocationSize)
521 Пустое тело функции.
```

<a id="sym-1515633"></a>

## FVRamAllocation::IsValid

Source/Runtime/RHI/Public/RHI.h, строка 524 · function

```
bool FVRamAllocation::IsValid() const
```

Результат определяет оператор > для левого операнда AllocationSize и правого операнда 0.

AST · строки 524–524

```
524 Возвращает AllocationSize > 0
```

<a id="sym-1515634"></a>

## RHIInit

Source/Runtime/RHI/Public/RHI.h, строка 583 · prototype

```
void RHIInit(bool bHasEditorToken)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513294)

Комментарий исходника

```
Initializes the RHI.
```

<a id="sym-1515635"></a>

## RHIPostInit

Source/Runtime/RHI/Public/RHI.h, строка 586 · prototype

```
void RHIPostInit(const TArray<uint32> & InPixelFormatByteWidth)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513295)

Комментарий исходника

```
Performs additional RHI initialization before the render thread starts.
```

<a id="sym-1515636"></a>

## RHIExit

Source/Runtime/RHI/Public/RHI.h, строка 589 · prototype

```
void RHIExit()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513296)

Комментарий исходника

```
Shuts down the RHI.
```

<a id="sym-1515637"></a>

## RHIDetectAndWarnOfBadDrivers

Source/Runtime/RHI/Public/RHI.h, строка 593 · prototype

```
void RHIDetectAndWarnOfBadDrivers(bool bHasEditorToken)
```

Комментарий исходника

```
Detect whether the current driver is denylisted and show a message box
prompting to update it if necessary.
```

<a id="sym-1515638"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/RHI/Public/RHI.h, строка 596 · prototype

```
DECLARE_DELEGATE_OneParam(FRHIPanicEvent,const FName &)
```

Явное объявление · строки 596–596

```
Объявляет одноадресный делегат. Аргументы объявления — (FRHIPanicEvent,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1515639"></a>

## RHIGetPanicDelegate

Source/Runtime/RHI/Public/RHI.h, строка 597 · prototype

```
FRHIPanicEvent & RHIGetPanicDelegate()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513978)

<a id="sym-1515640"></a>

## GetExpectedFeatureLevelMaxTextureSamplers

Source/Runtime/RHI/Public/RHI.h, строка 602 · function

```
uint32 GetExpectedFeatureLevelMaxTextureSamplers(const FStaticFeatureLevel FeatureLevel)
```

AST · строки 602–605

```
604 Возвращает 16
```

<a id="sym-1515641"></a>

## RHIGetForcedBindlessConfiguration

Source/Runtime/RHI/Public/RHI.h, строка 608 · prototype

```
TOptional<ERHIBindlessConfiguration> RHIGetForcedBindlessConfiguration()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513961)

Комментарий исходника

```
Get the bindless configuration specified via the command line
```

<a id="sym-1515642"></a>

## RHIGetShaderPlatformConfigurationInt

Source/Runtime/RHI/Public/RHI.h, строка 611 · function

```
bool RHIGetShaderPlatformConfigurationInt(int32 & OutSetting,FConfigCacheIni * Config,EShaderPlatform Platform,const TCHAR * SettingName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 611–614

```
613 Возвращает false
```

<a id="sym-1515643"></a>

## RHIGetShaderPlatformConfigurationString

Source/Runtime/RHI/Public/RHI.h, строка 617 · function

```
bool RHIGetShaderPlatformConfigurationString(FString & OutSetting,FConfigCacheIni * Config,EShaderPlatform Platform,const TCHAR * SettingName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 617–620

```
619 Возвращает false
```

<a id="sym-1515644"></a>

## RHIParseBindlessConfiguration

Source/Runtime/RHI/Public/RHI.h, строка 623 · function

```
ERHIBindlessConfiguration RHIParseBindlessConfiguration(EShaderPlatform Platform,const FString & ConfigSetting,const FString & CvarSetting)
```

AST · строки 623–626

```
625 Возвращает ERHIBindlessConfiguration::Disabled
```

<a id="sym-1515645"></a>

## RHIGetRuntimeBindlessConfiguration

Source/Runtime/RHI/Public/RHI.h, строка 629 · function

```
ERHIBindlessConfiguration RHIGetRuntimeBindlessConfiguration(EShaderPlatform Platform)
```

AST · строки 629–632

```
631 Возвращает ERHIBindlessConfiguration::Disabled
```

<a id="sym-1515646"></a>

## RHIGetRuntimeBindlessResourcesConfiguration

Source/Runtime/RHI/Public/RHI.h, строка 635 · function

```
ERHIBindlessConfiguration RHIGetRuntimeBindlessResourcesConfiguration(EShaderPlatform Platform)
```

AST · строки 635–638

```
637 Возвращает ERHIBindlessConfiguration::Disabled
```

<a id="sym-1515647"></a>

## RHIGetRuntimeBindlessSamplersConfiguration

Source/Runtime/RHI/Public/RHI.h, строка 641 · function

```
ERHIBindlessConfiguration RHIGetRuntimeBindlessSamplersConfiguration(EShaderPlatform Platform)
```

AST · строки 641–644

```
643 Возвращает ERHIBindlessConfiguration::Disabled
```

<a id="sym-1515648"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIAccess.h, строка 86 · function

```
ENUM_CLASS_FLAGS(ERHIAccess)
```

Границы Ctags · строки 86–91

```
90 Возвращает EnumHasAnyFlags(Access, ERHIAccess::ReadOnlyExclusiveMask) && !EnumHasAnyFlags(Access, ~ERHIAccess::ReadOnlyExclusiveMask)
```

<a id="sym-1515649"></a>

## IsReadOnlyAccess

Source/Runtime/RHI/Public/RHIAccess.h, строка 93 · function

```
bool IsReadOnlyAccess(ERHIAccess Access)
```

AST · строки 93–96

```
95 Возвращает EnumHasAnyFlags(Access, ERHIAccess::ReadOnlyMask) && !EnumHasAnyFlags(Access, ~ERHIAccess::ReadOnlyMask)
```

<a id="sym-1515650"></a>

## IsWriteOnlyAccess

Source/Runtime/RHI/Public/RHIAccess.h, строка 98 · function

```
bool IsWriteOnlyAccess(ERHIAccess Access)
```

AST · строки 98–101

```
100 Возвращает EnumHasAnyFlags(Access, ERHIAccess::WriteOnlyMask) && !EnumHasAnyFlags(Access, ~ERHIAccess::WriteOnlyMask)
```

<a id="sym-1515651"></a>

## IsWritableAccess

Source/Runtime/RHI/Public/RHIAccess.h, строка 103 · function

```
bool IsWritableAccess(ERHIAccess Access)
```

Возвращает результат EnumHasAnyFlags с аргументами Access, ERHIAccess::WritableMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает EnumHasAnyFlags(Access, ERHIAccess::WritableMask)
```

<a id="sym-1515652"></a>

## IsReadableAccess

Source/Runtime/RHI/Public/RHIAccess.h, строка 108 · function

```
bool IsReadableAccess(ERHIAccess Access)
```

Возвращает результат EnumHasAnyFlags с аргументами Access, ERHIAccess::ReadableMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает EnumHasAnyFlags(Access, ERHIAccess::ReadableMask)
```

<a id="sym-1515653"></a>

## IsInvalidAccess

Source/Runtime/RHI/Public/RHIAccess.h, строка 113 · function

```
bool IsInvalidAccess(ERHIAccess Access)
```

AST · строки 113–118

```
115 Возвращает ((EnumHasAnyFlags(Access, ERHIAccess::ReadOnlyExclusiveMask) && EnumHasAnyFlags(Access, ERHIAccess::WritableMask)) || (EnumHasAnyFlags(Access, ERHIAccess::WriteOnlyExclusiveMask) && EnumHasAnyFlags(Access, ERHIAccess::ReadableMask)))
```

<a id="sym-1515654"></a>

## IsValidAccess

Source/Runtime/RHI/Public/RHIAccess.h, строка 120 · function

```
bool IsValidAccess(ERHIAccess Access)
```

AST · строки 120–123

```
122 Возвращает !IsInvalidAccess(Access)
```

<a id="sym-1515655"></a>

## FRHIBreadcrumbData_Location::FRHIBreadcrumbData_Location

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 58 · function

```
FRHIBreadcrumbData_Location::FRHIBreadcrumbData_Location(ANSICHAR const * File,uint32 Line)
```

Границы Ctags · строки 58–63

```
63 Пустое тело функции.
```

<a id="sym-1515656"></a>

## FRHIBreadcrumbData::FRHIBreadcrumbData

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 81 · function

```
FRHIBreadcrumbData::FRHIBreadcrumbData(TCHAR const (& StaticName)[N],ANSICHAR const * File,uint32 Line)
```

AST · строки 81–85

```
82 Инициализирует — : FRHIBreadcrumbData_Location(File, Line) , StaticName(StaticName) , Color(FLinearColor::IntToDistinctColor(UE::HashStringFNV1a<uint32>(MakeStringView(StaticName, N - 1))).ToFColor(true))
85 Пустое тело функции.
```

<a id="sym-1515657"></a>

## FRHIBreadcrumbState::FQueueID::operator ==

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 110 · function

```
bool FRHIBreadcrumbState::FQueueID::operator ==(FQueueID const & RHS) const
```

AST · строки 110–113

```
112 Возвращает DeviceIndex == RHS.DeviceIndex && Pipeline == RHS.Pipeline
```

<a id="sym-1515658"></a>

## FRHIBreadcrumbState::FQueueID::operator !=

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 115 · function

```
bool FRHIBreadcrumbState::FQueueID::operator !=(FQueueID const & RHS) const
```

AST · строки 115–118

```
117 Возвращает !(*this == RHS)
```

<a id="sym-1515659"></a>

## FRHIBreadcrumbState::GetTypeHash

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 120 · function

```
uint32 FRHIBreadcrumbState::GetTypeHash(FQueueID const & ID)
```

AST · строки 120–123

```
122 Возвращает HashCombineFast(GetTypeHash(ID.DeviceIndex), GetTypeHash(ID.Pipeline))
```

<a id="sym-1515660"></a>

## FRHIBreadcrumbState::DumpActiveBreadcrumbs

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 133 · prototype

```
void FRHIBreadcrumbState::DumpActiveBreadcrumbs(TMap<FQueueID,TArray<FRHIBreadcrumbRange>> const & QueueRanges,EVerbosity Verbosity=EVerbosity::Error) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514011)

<a id="sym-1515661"></a>

## FRHIBreadcrumbNode::FRHIBreadcrumbNode

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 165 · function

```
FRHIBreadcrumbNode::FRHIBreadcrumbNode(FRHIBreadcrumbData const & Data,FRHIBreadcrumbAllocator & Allocator,UE::RHI::GPUProfiler::FGPUStat * InGPUStat=nullptr)
```

AST · строки 165–176

```
166 Инициализирует — : Allocator(&Allocator) , Data(Data) #if HAS_GPU_STATS , GPUStat(InGPUStat) #endif , ID(NextID.fetch_add(1, std::memory_order_relaxed) | 0x80000000)
173 Ветка препроцессора — #if !HAS_GPU_STATS
174   Операция — (void)InGPUStat
```

<a id="sym-1515662"></a>

## FRHIBreadcrumbNode::GetNextPtr

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 178 · function

```
FRHIBreadcrumbNode * & FRHIBreadcrumbNode::GetNextPtr(ERHIPipeline Pipeline)
```

Границы Ctags · строки 178–178

```
178 Возвращает NextPtrs[GetRHIPipelineIndex(Pipeline)]
```

<a id="sym-1515663"></a>

## FRHIBreadcrumbNode::GetNextPtr

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 179 · function

```
FRHIBreadcrumbNode * const & FRHIBreadcrumbNode::GetNextPtr(ERHIPipeline Pipeline) const
```

Границы Ctags · строки 179–179

```
179 Возвращает NextPtrs[GetRHIPipelineIndex(Pipeline)]
```

<a id="sym-1515664"></a>

## FRHIBreadcrumbNode::GetParent

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 181 · function

```
FRHIBreadcrumbNode * FRHIBreadcrumbNode::GetParent() const
```

AST · строки 181–181

```
181 Возвращает Parent
```

<a id="sym-1515665"></a>

## FRHIBreadcrumbNode::SetParent

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 182 · prototype

```
void FRHIBreadcrumbNode::SetParent(FRHIBreadcrumbNode * Node)
```

[Разбор связанной реализации](symbols-1516.md#sym-1515712)

<a id="sym-1515666"></a>

## FRHIBreadcrumbNode::TraceBeginGPU

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 184 · prototype

```
void FRHIBreadcrumbNode::TraceBeginGPU(uint32 QueueId,uint64 GPUTimestampTOP) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515667"></a>

## FRHIBreadcrumbNode::TraceEndGPU

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 185 · prototype

```
void FRHIBreadcrumbNode::TraceEndGPU(uint32 QueueId,uint64 GPUTimestampTOP) const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515668"></a>

## FRHIBreadcrumbNode::TraceBeginCPU

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 187 · prototype

```
void FRHIBreadcrumbNode::TraceBeginCPU() const
```

[Разбор связанной реализации](symbols-1516.md#sym-1515713)

<a id="sym-1515669"></a>

## FRHIBreadcrumbNode::TraceEndCPU

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 188 · prototype

```
void FRHIBreadcrumbNode::TraceEndCPU() const
```

[Разбор связанной реализации](symbols-1516.md#sym-1515714)

<a id="sym-1515670"></a>

## FRHIBreadcrumbNode::WalkIn

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 192 · prototype

```
void FRHIBreadcrumbNode::WalkIn(FRHIBreadcrumbNode const * Node)
```

[Разбор связанной реализации](symbols-1516.md#sym-1515715)

Комментарий исходника

```
Calls BeginCPU() on all the breadcrumb nodes between the root and the specified node.
Only valid to call from the bottom-of-pipe, after the dispatch thread has fixed up the breadcrumb tree.
```

<a id="sym-1515671"></a>

## FRHIBreadcrumbNode::WalkInRange

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 195 · prototype

```
void FRHIBreadcrumbNode::WalkInRange(FRHIBreadcrumbNode const * Leaf,FRHIBreadcrumbNode const * Root)
```

[Разбор связанной реализации](symbols-1516.md#sym-1515717)

Комментарий исходника

```
Same as WalkIn, but the root node is specified, allowing it to be called from the top-of-pipe.
```

<a id="sym-1515672"></a>

## FRHIBreadcrumbNode::WalkOut

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 199 · prototype

```
void FRHIBreadcrumbNode::WalkOut(FRHIBreadcrumbNode const * Node)
```

[Разбор связанной реализации](symbols-1516.md#sym-1515719)

Комментарий исходника

```
Calls EndCPU() on all the breadcrumb nodes between the specified node and the root.
Only valid to call from the bottom-of-pipe, after the dispatch thread has fixed up the breadcrumb tree.
```

<a id="sym-1515673"></a>

## FRHIBreadcrumbNode::WalkOutRange

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 202 · prototype

```
void FRHIBreadcrumbNode::WalkOutRange(FRHIBreadcrumbNode const * Leaf,FRHIBreadcrumbNode const * Root)
```

[Разбор связанной реализации](symbols-1516.md#sym-1515720)

Комментарий исходника

```
Same as WalkOut, but the root node is specified, allowing it to be called from the top-of-pipe.
```

<a id="sym-1515674"></a>

## FRHIBreadcrumbNode::WriteCrashData

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 210 · prototype

```
void FRHIBreadcrumbNode::WriteCrashData(struct FCrashContextExtendedWriter & Writer,const TCHAR * ThreadName) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514010)

Комментарий исходника

```
Logs the stack of breadcrumbs to the crash context, starting from the current node.
```

<a id="sym-1515675"></a>

## FRHIBreadcrumbNode::GetFullPath

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 213 · prototype

```
FString FRHIBreadcrumbNode::GetFullPath() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514008)

<a id="sym-1515676"></a>

## FRHIBreadcrumbNode::FindCommonAncestor

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 215 · prototype

```
FRHIBreadcrumbNode const * FRHIBreadcrumbNode::FindCommonAncestor(FRHIBreadcrumbNode const * Node0,FRHIBreadcrumbNode const * Node1)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514007)

<a id="sym-1515677"></a>

## FRHIBreadcrumbNode::GetLevel

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 216 · prototype

```
uint32 FRHIBreadcrumbNode::GetLevel(FRHIBreadcrumbNode const * Node)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514005)

<a id="sym-1515678"></a>

## FRHIBreadcrumbNode::GetNonNullRoot

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 218 · prototype

```
FRHIBreadcrumbNode const * FRHIBreadcrumbNode::GetNonNullRoot(FRHIBreadcrumbNode const * Node)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514006)

<a id="sym-1515679"></a>

## FRHIBreadcrumbNode::GetTCHAR

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 232 · prototype

```
TCHAR const * FRHIBreadcrumbNode::GetTCHAR(FBuffer & Buffer) const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515680"></a>

## FRHIBreadcrumbNode::GetTCHARNoFormat

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 234 · function

```
TCHAR const * FRHIBreadcrumbNode::GetTCHARNoFormat() const
```

AST · строки 234–237

```
236 Возвращает Data.StaticName
```

<a id="sym-1515681"></a>

## FRHIBreadcrumbNode::FRHIBreadcrumbNode

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 241 · prototype

```
FRHIBreadcrumbNode::FRHIBreadcrumbNode(FRHIBreadcrumbData const & Data)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514003)

Комментарий исходника

```
Constructor for the sentinel value
```

<a id="sym-1515682"></a>

## FRHIBreadcrumbAllocatorArray::AddUnique

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 254 · prototype

```
void FRHIBreadcrumbAllocatorArray::AddUnique(FRHIBreadcrumbAllocator * Allocator)
```

[Разбор связанной реализации](symbols-1516.md#sym-1515687)

<a id="sym-1515683"></a>

## FRHIBreadcrumbAllocatorArray::Contains

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 255 · prototype

```
bool FRHIBreadcrumbAllocatorArray::Contains(FRHIBreadcrumbAllocator * Allocator)
```

[Разбор связанной реализации](symbols-1516.md#sym-1515688)

<a id="sym-1515684"></a>

## FRHIBreadcrumbAllocator::~FRHIBreadcrumbAllocator

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 269 · prototype

```
FRHIBreadcrumbAllocator::~FRHIBreadcrumbAllocator()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514002)

<a id="sym-1515685"></a>

## FRHIBreadcrumbAllocator::GetParents

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 271 · function

```
FRHIBreadcrumbAllocatorArray const & FRHIBreadcrumbAllocator::GetParents() const
```

Границы Ctags · строки 271–271

```
271 Возвращает Parents
```

<a id="sym-1515686"></a>

## FRHIBreadcrumbAllocator::AllocBreadcrumb

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 274 · prototype

```
FRHIBreadcrumbNode * FRHIBreadcrumbAllocator::AllocBreadcrumb(TRHIBreadcrumbInitializer<TDesc,TValues...> const & Args)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516361)

<a id="sym-1515687"></a>

## FRHIBreadcrumbAllocatorArray::AddUnique

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 282 · function

```
void FRHIBreadcrumbAllocatorArray::AddUnique(FRHIBreadcrumbAllocator * Allocator)
```

AST · строки 282–288

```
284 Если (!Contains(Allocator))
286   Вызывает Add(Allocator->AsShared())
```

<a id="sym-1515688"></a>

## FRHIBreadcrumbAllocatorArray::Contains

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 290 · function

```
bool FRHIBreadcrumbAllocatorArray::Contains(FRHIBreadcrumbAllocator * Allocator)
```

AST · строки 290–301

```
292 Перебор — for (TSharedRef<FRHIBreadcrumbAllocator> const& Existing : *this)
294   Если (Allocator == &Existing.Get())
296     Возвращает true
300 Возвращает false
```

<a id="sym-1515689"></a>

## FRHIBreadcrumbList::Append

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 312 · function

```
void FRHIBreadcrumbList::Append(FRHIBreadcrumbNode * Node)
```

AST · строки 312–327

```
314 Вызывает check(Node && Node != FRHIBreadcrumbNode::Sentinel)
315 Вызывает check(!Node->ListLink)
317 Если (!First)
319   Записывает в First значение Node
322 Если (Last)
324   Записывает в Last->ListLink значение Node
326 Записывает в Last значение Node
```

<a id="sym-1515690"></a>

## FRHIBreadcrumbList::IterateAndUnlink

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 329 · function

```
auto FRHIBreadcrumbList::IterateAndUnlink()
```

AST · строки 329–381

```
331 Операция — struct FResult { FRHIBreadcrumbNode* First; auto begin() const { struct FIterator { FRHIBreadcrumbNode* Current; FRHIBreadcrumbNode* Next; FIterator& operator++() { Current = Next; if (Current) { Next = Current->ListLink; Current->ListLink = nullptr; } else { Next = nullptr; } return *this; } bool operator != (std::nullptr_t) const { return Current != nullptr; } FRHIBreadcrumbNode* operator*() const { return Current; } }; FIterator Iterator { nullptr, First }; ++Iterator; return Iterator; } std::nullptr_t end() const { return nullptr; } }
377 Объявляет — FResult Result { First };
378 Записывает в First значение nullptr
379 Записывает в Last значение nullptr
380 Возвращает Result
```

<a id="sym-1515691"></a>

## FRHIBreadcrumbList::IterateAndUnlink::FResult::begin

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 335 · function

```
auto FRHIBreadcrumbList::IterateAndUnlink::FResult::begin() const
```

AST · строки 335–372

```
337 Операция — struct FIterator { FRHIBreadcrumbNode* Current; FRHIBreadcrumbNode* Next; FIterator& operator++() { Current = Next; if (Current) { Next = Current->ListLink; Current->ListLink = nullptr; } else { Next = nullptr; } return *this; } bool operator != (std::nullptr_t) const { return Current != nullptr; } FRHIBreadcrumbNode* operator*() const { return Current; } }
369 Объявляет — FIterator Iterator { nullptr, First };
370 Операция — ++Iterator
371 Возвращает Iterator
```

<a id="sym-1515692"></a>

## FRHIBreadcrumbList::IterateAndUnlink::FResult::begin::FIterator::operator ++

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 342 · function

```
FIterator & FRHIBreadcrumbList::IterateAndUnlink::FResult::begin::FIterator::operator ++()
```

Границы Ctags · строки 342–356

```
344 Записывает в Current значение Next
345 Если (Current)
347   Записывает в Next значение Current->ListLink
348   Записывает в Current->ListLink значение nullptr
350 Иначе
352   Записывает в Next значение nullptr
355 Возвращает *this
```

<a id="sym-1515693"></a>

## FRHIBreadcrumbList::IterateAndUnlink::FResult::begin::FIterator::operator !=

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 358 · function

```
bool FRHIBreadcrumbList::IterateAndUnlink::FResult::begin::FIterator::operator !=(std::nullptr_t) const
```

Результат определяет оператор != для левого операнда Current и правого операнда nullptr.

AST · строки 358–361

```
360 Возвращает Current != nullptr
```

<a id="sym-1515694"></a>

## FRHIBreadcrumbList::IterateAndUnlink::FResult::begin::FIterator::operator *

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 363 · function

```
FRHIBreadcrumbNode * FRHIBreadcrumbList::IterateAndUnlink::FResult::begin::FIterator::operator *() const
```

AST · строки 363–366

```
365 Возвращает Current
```

<a id="sym-1515695"></a>

## FRHIBreadcrumbList::IterateAndUnlink::FResult::end

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 374 · function

```
std::nullptr_t FRHIBreadcrumbList::IterateAndUnlink::FResult::end() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 374–374

```
374 Возвращает nullptr
```

<a id="sym-1515696"></a>

## FRHIBreadcrumbRange::FRHIBreadcrumbRange

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 393 · prototype

```
FRHIBreadcrumbRange::FRHIBreadcrumbRange()
```

Явное объявление · строки 393–393

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515697"></a>

## FRHIBreadcrumbRange::FRHIBreadcrumbRange

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 395 · function

```
FRHIBreadcrumbRange::FRHIBreadcrumbRange(FRHIBreadcrumbNode * SingleNode)
```

AST · строки 395–398

```
396 Инициализирует — : First(SingleNode) , Last(SingleNode)
398 Пустое тело функции.
```

<a id="sym-1515698"></a>

## FRHIBreadcrumbRange::FRHIBreadcrumbRange

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 400 · function

```
FRHIBreadcrumbRange::FRHIBreadcrumbRange(FRHIBreadcrumbNode * First,FRHIBreadcrumbNode * Last)
```

AST · строки 400–403

```
401 Инициализирует — : First(First) , Last(Last)
403 Пустое тело функции.
```

<a id="sym-1515699"></a>

## FRHIBreadcrumbRange::InsertAfter

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 409 · function

```
void FRHIBreadcrumbRange::InsertAfter(FRHIBreadcrumbRange const & Other,FRHIBreadcrumbNode * Prev,ERHIPipeline Pipeline)
```

AST · строки 409–452

```
412 Вызывает check(!Other.First == !Other.Last)
413 Вызывает check(!First == !Last)
415 Если (!Other.First)
418   Завершает вызов без значения
422 Вызывает check(!Other.Last->GetNextPtr(Pipeline))
424 Если (!Prev)
427   Записывает в Other.Last->GetNextPtr(Pipeline) значение First
428   Записывает в First значение Other.First
430   Если (!Last)
432     Записывает в Last значение Other.Last
435 Иначе
440   Вызывает check(First)
442   Объявляет — FRHIBreadcrumbNode* Next = Prev->GetNextPtr(Pipeline);
443   Записывает в Prev->GetNextPtr(Pipeline) значение Other.First
444   Записывает в Other.Last->GetNextPtr(Pipeline) значение Next
446   Если (Last == Prev)
449     Записывает в Last значение Other.Last
```

<a id="sym-1515700"></a>

## FRHIBreadcrumbRange::Enumerate

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 455 · prototype

```
FOuter FRHIBreadcrumbRange::Enumerate(ERHIPipeline Pipeline) const
```

[Разбор связанной реализации](symbols-1516.md#sym-1515711)

<a id="sym-1515701"></a>

## FRHIBreadcrumbRange::operator bool

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 457 · function

```
FRHIBreadcrumbRange::operator bool() const
```

Результат определяет оператор != для левого операнда First и правого операнда nullptr.

Границы Ctags · строки 457–457

```
457 Возвращает First != nullptr
```

<a id="sym-1515702"></a>

## FRHIBreadcrumbRange::operator ==

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 459 · function

```
bool FRHIBreadcrumbRange::operator ==(FRHIBreadcrumbRange const & RHS) const
```

AST · строки 459–462

```
461 Возвращает First == RHS.First && Last == RHS.Last
```

<a id="sym-1515703"></a>

## FRHIBreadcrumbRange::operator !=

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 464 · function

```
bool FRHIBreadcrumbRange::operator !=(FRHIBreadcrumbRange const & RHS) const
```

AST · строки 464–467

```
466 Возвращает !(*this == RHS)
```

<a id="sym-1515704"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 469 · function

```
uint32 GetTypeHash(FRHIBreadcrumbRange const & Range)
```

AST · строки 469–472

```
471 Возвращает HashCombineFast(GetTypeHash(Range.First), GetTypeHash(Range.Last))
```

<a id="sym-1515705"></a>

## FRHIBreadcrumbRange::FOuter::FOuter

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 481 · function

```
FRHIBreadcrumbRange::FOuter::FOuter(FRHIBreadcrumbRange const & Range,ERHIPipeline Pipeline)
```

AST · строки 481–484

```
482 Инициализирует — : Range(Range) , Pipeline(Pipeline)
484 Пустое тело функции.
```

<a id="sym-1515706"></a>

## FRHIBreadcrumbRange::FOuter::begin

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 486 · function

```
auto FRHIBreadcrumbRange::FOuter::begin() const
```

AST с фрагментами · строки 486–536

```
488 Операция — struct FIterator { FRHIBreadcrumbNode* Current; FRHIBreadcrumbNode* const Last; #if DO_CHECK FRHIBreadcrumbNode* const First; #endif ERHIPipeline const Pipeline; bool operator != (std::nullptr_t) const { return Current != nullptr; } FRHIBreadcrumbNode* operator*() const { return Current; } FIterator& operator++() { if (Current == Last) { Current = nullptr; } else { FRHIBreadcrumbNode* Next = Current->GetNextPtr(Pipeline); // Next should never be null here. When iterating a non-empty range, we should always expect to reach 'Last' rather than nullptr. checkf(Next, TEXT("Nullptr 'Next' breadcrumb found before reaching the 'Last' breadcrumb in the range. (First: 0x%p, Last: 0x%p, Current: 0x%p)"), First, Last, Current); Current = Next; } return *this; } }
527 Возвращает FIterator { Range.First , Range.Last #if DO_CHECK , Range.First #endif , Pipeline }
```

<a id="sym-1515707"></a>

## FRHIBreadcrumbRange::FOuter::begin::FIterator::operator !=

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 497 · function

```
bool FRHIBreadcrumbRange::FOuter::begin::FIterator::operator !=(std::nullptr_t) const
```

Результат определяет оператор != для левого операнда Current и правого операнда nullptr.

AST · строки 497–500

```
499 Возвращает Current != nullptr
```

<a id="sym-1515708"></a>

## FRHIBreadcrumbRange::FOuter::begin::FIterator::operator *

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 502 · function

```
FRHIBreadcrumbNode * FRHIBreadcrumbRange::FOuter::begin::FIterator::operator *() const
```

AST · строки 502–505

```
504 Возвращает Current
```

<a id="sym-1515709"></a>

## FRHIBreadcrumbRange::FOuter::begin::FIterator::operator ++

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 507 · function

```
FIterator & FRHIBreadcrumbRange::FOuter::begin::FIterator::operator ++()
```

Границы Ctags · строки 507–524

```
509 Если (Current == Last)
511   Записывает в Current значение nullptr
513 Иначе
515   Объявляет — FRHIBreadcrumbNode* Next = Current->GetNextPtr(Pipeline);
518   Вызывает checkf(Next, TEXT("Nullptr 'Next' breadcrumb found before reaching the 'Last' breadcrumb in the range. (First: 0x%p, Last: 0x%p, Current: 0x%p)"), First, Last, Current)
520   Записывает в Current значение Next
523 Возвращает *this
```

<a id="sym-1515710"></a>

## FRHIBreadcrumbRange::FOuter::end

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 538 · function

```
std::nullptr_t FRHIBreadcrumbRange::FOuter::end() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 538–541

```
540 Возвращает nullptr
```

<a id="sym-1515711"></a>

## FRHIBreadcrumbRange::Enumerate

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 544 · function

```
FRHIBreadcrumbRange::FOuter FRHIBreadcrumbRange::Enumerate(ERHIPipeline Pipeline) const
```

AST · строки 544–550

```
547 Вызывает check(!First == !Last)
549 Возвращает FOuter { *this, Pipeline }
```

<a id="sym-1515712"></a>

## FRHIBreadcrumbNode::SetParent

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 552 · function

```
void FRHIBreadcrumbNode::SetParent(FRHIBreadcrumbNode * Node)
```

AST · строки 552–561

```
554 Вызывает check(Parent == nullptr || Parent == FRHIBreadcrumbNode::Sentinel)
555 Записывает в Parent значение Node
557 Если (Parent && Parent != FRHIBreadcrumbNode::Sentinel && Parent->Allocator != Allocator)
559   Вызывает Allocator->Parents.AddUnique(Parent->Allocator)
```

<a id="sym-1515713"></a>

## FRHIBreadcrumbNode::TraceBeginCPU

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 563 · function

```
void FRHIBreadcrumbNode::TraceBeginCPU() const
```

AST · строки 563–578

```
565 Ветка препроцессора — #if RHI_BREADCRUMBS_EMIT_CPU
566   Если (TraceCpuSpecId)
568     Если (TraceCpuMetadataId > 0)
570       Вызывает FCpuProfilerTrace::OutputBeginEventWithMetadata(TraceCpuMetadataId)
572     Иначе
574       Вызывает FCpuProfilerTrace::OutputBeginEvent(TraceCpuSpecId)
```

<a id="sym-1515714"></a>

## FRHIBreadcrumbNode::TraceEndCPU

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 579 · function

```
void FRHIBreadcrumbNode::TraceEndCPU() const
```

AST · строки 579–594

```
581 Ветка препроцессора — #if RHI_BREADCRUMBS_EMIT_CPU
582   Если (TraceCpuSpecId)
584     Если (TraceCpuMetadataId > 0)
586       Вызывает FCpuProfilerTrace::OutputEndEventWithMetadata()
588     Иначе
590       Вызывает FCpuProfilerTrace::OutputEndEvent()
```

<a id="sym-1515715"></a>

## FRHIBreadcrumbNode::WalkIn

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 596 · function

```
void FRHIBreadcrumbNode::WalkIn(FRHIBreadcrumbNode const * Node)
```

AST · строки 596–612

```
598 Ветка препроцессора — #if RHI_BREADCRUMBS_EMIT_CPU
599   Если (TRACE_CPUPROFILER_EVENT_MANUAL_IS_ENABLED())
601     Объявляет — auto Recurse = [](auto const& Recurse, FRHIBreadcrumbNode const* Current) -> void { if (!Current || Current == Sentinel) return; Recurse(Recurse, Current->GetParent()); Current->TraceBeginCPU(); };
609     Вызывает Recurse(Recurse, Node)
```

<a id="sym-1515716"></a>

## FRHIBreadcrumbNode::WalkIn::__anon690b25bb0102

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 602 · function

```
void FRHIBreadcrumbNode::WalkIn::__anon690b25bb0102(auto const& Recurse, FRHIBreadcrumbNode const* Current)
```

Лямбда AST · строки 602–608

```
601 Захват лямбды — []
603 Если (!Current || Current == Sentinel)
604   Завершает вызов без значения
606 Вызывает Recurse(Recurse, Current->GetParent())
607 Вызывает Current->TraceBeginCPU()
```

<a id="sym-1515717"></a>

## FRHIBreadcrumbNode::WalkInRange

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 614 · function

```
void FRHIBreadcrumbNode::WalkInRange(FRHIBreadcrumbNode const * Leaf,FRHIBreadcrumbNode const * Root)
```

AST · строки 614–633

```
616 Вызывает check(Leaf && Root)
618 Ветка препроцессора — #if RHI_BREADCRUMBS_EMIT_CPU
619   Если (TRACE_CPUPROFILER_EVENT_MANUAL_IS_ENABLED())
621     Объявляет — auto Recurse = [&](auto const& Recurse, FRHIBreadcrumbNode const* Current) -> void { if (Current != Root) { Recurse(Recurse, Current->GetParent()); } Current->TraceBeginCPU(); };
630     Вызывает Recurse(Recurse, Leaf)
```

<a id="sym-1515718"></a>

## FRHIBreadcrumbNode::WalkInRange::__anon690b25bb0202

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 622 · function

```
void FRHIBreadcrumbNode::WalkInRange::__anon690b25bb0202(auto const& Recurse, FRHIBreadcrumbNode const* Current)
```

Лямбда AST · строки 622–629

```
621 Захват лямбды — [&]
623 Если (Current != Root)
625   Вызывает Recurse(Recurse, Current->GetParent())
628 Вызывает Current->TraceBeginCPU()
```

<a id="sym-1515719"></a>

## FRHIBreadcrumbNode::WalkOut

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 635 · function

```
void FRHIBreadcrumbNode::WalkOut(FRHIBreadcrumbNode const * Node)
```

AST · строки 635–647

```
637 Ветка препроцессора — #if RHI_BREADCRUMBS_EMIT_CPU
638   Если (TRACE_CPUPROFILER_EVENT_MANUAL_IS_ENABLED())
640     Цикл с условием — while (Node && Node != Sentinel)
642       Вызывает Node->TraceEndCPU()
643       Записывает в Node значение Node->GetParent()
```

<a id="sym-1515720"></a>

## FRHIBreadcrumbNode::WalkOutRange

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 649 · function

```
void FRHIBreadcrumbNode::WalkOutRange(FRHIBreadcrumbNode const * Leaf,FRHIBreadcrumbNode const * Root)
```

AST · строки 649–666

```
651 Вызывает check(Leaf && Root)
653 Ветка препроцессора — #if RHI_BREADCRUMBS_EMIT_CPU
654   Если (TRACE_CPUPROFILER_EVENT_MANUAL_IS_ENABLED())
656     Цикл с условием — while (true)
658       Вызывает Leaf->TraceEndCPU()
659       Если (Leaf == Root)
660         Выходит из ближайшего цикла или switch — break;
662       Записывает в Leaf значение Leaf->GetParent()
```

<a id="sym-1515721"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 694 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue(TArg const & Value)
```

AST · строки 694–698

```
695 Инициализирует — : Value(Value)
697 Операция — static_assert(bValidType || TFalse<TArg>::Value, "Type is not compatible with RHI breadcrumbs.");
```

<a id="sym-1515722"></a>

## UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 703 · function

```
UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert(TValue const & Value)
```

AST · строки 703–705

```
704 Инициализирует — : Inner(Value.Value)
705 Пустое тело функции.
```

<a id="sym-1515723"></a>

## UE::RHI::Breadcrumbs::Private::TValue::Serialize

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 708 · function

```
void UE::RHI::Breadcrumbs::Private::TValue::Serialize(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

Передаёт управление Serializer.AppendValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 708–711

```
710 Вызывает Serializer.AppendValue(Value)
```

<a id="sym-1515724"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 721 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue(TArgs &&...)
```

AST · строки 721–735

```
723 Если (std::is_same_v<std::remove_const_t<T>, TCHAR>)
725   Операция — static_assert(TFalse<TArgs...>::Value, "Do not use raw TCHAR pointers with RHI breadcrumbs. Pass the FString, FName, or string literal instead. If you are certain your TCHAR pointer is a string literal " "(e.g. from a function returning a literal) and you cannot pass that literal directly to an RHI breadcrumb, use the RHI_BREADCRUMB_FORCE_STRING_LITERAL macro to silence " "this static assert. Incorrect use of RHI_BREADCRUMB_FORCE_STRING_LITERAL will lead to use-after-free, as only the raw pointer is retained by the breadcrumb." );
731 Иначе
733   Операция — static_assert(TFalse<TArgs...>::Value, "RHI breadcrumbs do not support arbitrary pointer types.");
```

<a id="sym-1515725"></a>

## UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 741 · function

```
UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert(TArgs &&...)
```

AST · строки 741–743

```
742 Инициализирует — : Inner(0)
743 Пустое тело функции.
```

<a id="sym-1515726"></a>

## UE::RHI::Breadcrumbs::Private::TValue::Serialize

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 746 · function

```
void UE::RHI::Breadcrumbs::Private::TValue::Serialize(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

AST · строки 746–746

```
746 Пустое тело функции.
```

<a id="sym-1515727"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 757 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue(TCHAR const (& Value)[N])
```

AST · строки 757–759

```
758 Инициализирует — : Value(Value)
759 Пустое тело функции.
```

<a id="sym-1515728"></a>

## UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 764 · function

```
UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert(TValue const & Value)
```

AST · строки 764–766

```
765 Инициализирует — : Inner(Value.Value)
766 Пустое тело функции.
```

<a id="sym-1515729"></a>

## UE::RHI::Breadcrumbs::Private::TValue::Serialize

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 769 · function

```
void UE::RHI::Breadcrumbs::Private::TValue::Serialize(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

Передаёт управление Serializer.AppendValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 769–772

```
771 Вызывает Serializer.AppendValue(Value)
```

<a id="sym-1515730"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 782 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue(FName const & Value)
```

AST · строки 782–784

```
783 Инициализирует — : Value(Value)
784 Пустое тело функции.
```

<a id="sym-1515731"></a>

## UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 789 · function

```
UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert(TValue const & Name)
```

Передаёт управление Name.Value.ToStringTruncate с аргументами Inner. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает Name.Value.ToStringTruncate(Inner)
```

<a id="sym-1515732"></a>

## UE::RHI::Breadcrumbs::Private::TValue::Serialize

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 795 · function

```
void UE::RHI::Breadcrumbs::Private::TValue::Serialize(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

Передаёт управление Serializer.AppendValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает Serializer.AppendValue(Value)
```

<a id="sym-1515733"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 808 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue(FDebugName const & Value)
```

AST · строки 808–810

```
809 Инициализирует — : Value(Value)
810 Пустое тело функции.
```

<a id="sym-1515734"></a>

## UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 815 · function

```
UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert(TValue const & Name)
```

Передаёт управление Name.Value.ToStringTruncate с аргументами Inner. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает Name.Value.ToStringTruncate(Inner)
```

<a id="sym-1515735"></a>

## UE::RHI::Breadcrumbs::Private::TValue::Serialize

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 821 · function

```
void UE::RHI::Breadcrumbs::Private::TValue::Serialize(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

Передаёт управление Serializer.AppendValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 821–824

```
823 Вызывает Serializer.AppendValue(Value)
```

<a id="sym-1515736"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 834 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue(FString const & Value)
```

AST · строки 834–837

```
836 Вызывает FCString::Strncpy(Buffer, *Value, UE_ARRAY_COUNT(Buffer))
```

<a id="sym-1515737"></a>

## UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 842 · function

```
UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert(TValue const & String)
```

AST · строки 842–844

```
843 Инициализирует — : Inner(String.Buffer)
844 Пустое тело функции.
```

<a id="sym-1515738"></a>

## UE::RHI::Breadcrumbs::Private::TValue::Serialize

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 847 · function

```
void UE::RHI::Breadcrumbs::Private::TValue::Serialize(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

Передаёт управление Serializer.AppendValue с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 847–850

```
849 Вызывает Serializer.AppendValue(Buffer)
```

<a id="sym-1515739"></a>

## UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 890 · function

```
TValueRef UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue(auto && Arg)
```

AST · строки 890–890

```
890 Возвращает std::forward<TValueRef>(Arg)
```

<a id="sym-1515740"></a>

## UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 891 · function

```
TValueRef UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue(auto && Arg)
```

AST · строки 891–891

```
891 Возвращает std::forward<TValueRef>(Arg)
```

<a id="sym-1515741"></a>

## UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 892 · function

```
TValueRef UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue(auto && Arg)
```

AST · строки 892–892

```
892 Возвращает std::forward<TValueRef>(Arg)
```

<a id="sym-1515742"></a>

## UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 893 · function

```
TValueRef UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue(auto && Arg)
```

AST · строки 893–893

```
893 Возвращает std::forward<TValueRef>(std::get<1>(Arg))
```

<a id="sym-1515743"></a>

## UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 894 · function

```
TValueRef UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue(auto && Arg)
```

AST · строки 894–894

```
894 Возвращает std::forward<TValueRef>(std::get<1>(Arg))
```

<a id="sym-1515744"></a>

## UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 895 · function

```
TValueRef UE::RHI::Breadcrumbs::Private::TFieldTraits::ForwardValue(auto && Arg)
```

AST · строки 895–895

```
895 Возвращает std::forward<TValueRef>(std::get<1>(Arg))
```

<a id="sym-1515745"></a>

## UE::RHI::Breadcrumbs::Private::GetRHICmdList

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 898 · prototype

```
FRHIComputeCommandList & UE::RHI::Breadcrumbs::Private::GetRHICmdList(FRHIComputeCommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516358)

Комментарий исходника

```
The breadcrumb macros work with both RHI command lists and RHI contexts. This helper retrieves the relevant RHI command list from both types.
```

<a id="sym-1515746"></a>

## UE::RHI::Breadcrumbs::Private::GetRHICmdList

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 899 · prototype

```
FRHIComputeCommandList & UE::RHI::Breadcrumbs::Private::GetRHICmdList(IRHIComputeContext & RHIContext)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516359)

<a id="sym-1515747"></a>

## UE::RHI::Breadcrumbs::Private::GetSafeBreadcrumbPath

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 903 · prototype

```
FString UE::RHI::Breadcrumbs::Private::GetSafeBreadcrumbPath(auto && RHICmdList_Or_RHIContext)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516360)

Комментарий исходника

```
Returns the full path string for the breadcrumb currently at the top of the CPU stack,
for either RHI command lists or RHI contexts. Used by the breadcrumb check macros.
```

<a id="sym-1515748"></a>

## UE::RHI::Breadcrumbs::Private::TFormatString::TFormatString

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 910 · function

```
UE::RHI::Breadcrumbs::Private::TFormatString::TFormatString(TCHAR const (& FormatString)[Size])
```

AST · строки 910–912

```
911 Инициализирует — : FormatString(FormatString)
912 Пустое тело функции.
```

<a id="sym-1515749"></a>

## UE::RHI::Breadcrumbs::Private::TFormatString::ToStringImpl

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 916 · function

```
TCHAR const * UE::RHI::Breadcrumbs::Private::TFormatString::ToStringImpl(TCHAR const * StaticName,FRHIBreadcrumbNode::FBuffer & Buffer,TValuesTuple const & Values,std::index_sequence<Indices...>) const
```

AST · строки 916–932

```
919 Объявляет — std::tuple<typename std::tuple_element_t<Indices, TValuesTuple>::FConvert...> Converted { std::get<Indices>(Values)... };
924 Вызывает FCString::Snprintf( Buffer.Data , UE_ARRAY_COUNT(Buffer.Data) , FormatString , (std::get<Indices>(Converted).Inner)... )
931 Возвращает Buffer.Data
```

<a id="sym-1515750"></a>

## UE::RHI::Breadcrumbs::Private::TFormatString::TFormatString

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 942 · function

```
UE::RHI::Breadcrumbs::Private::TFormatString::TFormatString(std::nullptr_t)
```

AST · строки 942–943

```
943 Пустое тело функции.
```

<a id="sym-1515751"></a>

## UE::RHI::Breadcrumbs::Private::TFormatString::TFormatString

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 945 · function

```
UE::RHI::Breadcrumbs::Private::TFormatString::TFormatString(FForceNoSprintf &&)
```

AST · строки 945–946

```
946 Пустое тело функции.
```

<a id="sym-1515752"></a>

## UE::RHI::Breadcrumbs::Private::TFormatString::ToStringImpl

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 949 · function

```
TCHAR const * UE::RHI::Breadcrumbs::Private::TFormatString::ToStringImpl(TCHAR const * StaticName,FRHIBreadcrumbNode::FBuffer & Buffer,TValuesTuple const & Values,std::index_sequence<Indices...>) const
```

AST · строки 949–970

```
951 Если (std::tuple_size_v<TValuesTuple> == 1)
953   Операция — using TConvert = typename std::tuple_element_t<0, TValuesTuple>::FConvert;
955   Если (std::is_same_v<decltype(std::declval<TConvert>().Inner), TCHAR const*>)
959     Возвращает TConvert(std::get<0>(Values)).Inner
961   Иначе
963     Возвращает StaticName
966 Иначе
968   Возвращает StaticName
```

<a id="sym-1515753"></a>

## UE::RHI::Breadcrumbs::Private::TFormatString::TFormatString

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 976 · function

```
UE::RHI::Breadcrumbs::Private::TFormatString::TFormatString(std::nullptr_t)
```

AST · строки 976–977

```
977 Пустое тело функции.
```

<a id="sym-1515754"></a>

## UE::RHI::Breadcrumbs::Private::TFormatString::ToStringImpl

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 980 · function

```
TCHAR const * UE::RHI::Breadcrumbs::Private::TFormatString::ToStringImpl(TCHAR const * StaticName,FRHIBreadcrumbNode::FBuffer & Buffer,TValuesTuple const & Values,std::index_sequence<Indices...>) const
```

AST · строки 980–983

```
982 Возвращает StaticName
```

<a id="sym-1515755"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::ExtractFieldNames

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1002 · function

```
auto UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::ExtractFieldNames(TTuple && Tuple,std::index_sequence<Indices...>)
```

AST · строки 1002–1008

```
1004 Возвращает std::array<TCHAR const*, sizeof...(Indices)> { std::get<0>(std::get<Indices>(Tuple))... }
```

<a id="sym-1515756"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::TRHIBreadcrumbDesc

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1032 · function

```
UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::TRHIBreadcrumbDesc(FRHIBreadcrumbData && BaseData,TFormatString FormatString,TInnerValues &&...Values)
```

AST · строки 1032–1036

```
1033 Инициализирует — : FRHIBreadcrumbData(MoveTemp(BaseData)) , TFormatString(FormatString) , FieldNames(ExtractFieldNames(std::forward_as_tuple(Values...), TFieldsIndexSequence()))
1036 Пустое тело функции.
```

<a id="sym-1515757"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::ToString

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1038 · function

```
TCHAR const * UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::ToString(FRHIBreadcrumbNode::FBuffer & Buffer,TValuesTuple const & Values) const
```

AST · строки 1038–1041

```
1040 Возвращает TFormatString::ToStringImpl(StaticName, Buffer, Values, TValuesIndexSequence())
```

<a id="sym-1515758"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::SerializeValues

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1043 · function

```
void UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::SerializeValues(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer,TValuesTuple const & Values) const
```

AST · строки 1043–1049

```
1045 Вызывает std::apply([&](const auto&... Value) { (SerializeValue(Value, Serializer), ...); }, Values)
```

<a id="sym-1515759"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::SerializeValues::__anon690b25bb0302

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1046 · function

```
UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::SerializeValues::__anon690b25bb0302(const auto&... Value)
```

Лямбда AST · строки 1046–1048

```
1045 Захват лямбды — [&]
1047 Операция — (SerializeValue(Value, Serializer), ...)
```

<a id="sym-1515760"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::GetTraceGpuSpec

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1051 · function

```
uint32 UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::GetTraceGpuSpec() const
```

AST · строки 1051–1066

```
1053 Если (TraceGpuSpecId == 0 && UE::RHI::GPUProfiler::FGpuProfilerTrace::IsAvailable())
1055   Если (FormatStringSize > 0)
1057     Записывает в TraceGpuSpecId значение UE::RHI::GPUProfiler::FGpuProfilerTrace::BreadcrumbSpec(StaticName, TFormatString::FormatString, FieldNames)
1059   Иначе
1061     Записывает в TraceGpuSpecId значение UE::RHI::GPUProfiler::FGpuProfilerTrace::BreadcrumbSpec(StaticName, TEXT(""), FieldNames)
1065 Возвращает TraceGpuSpecId
```

<a id="sym-1515761"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::GetTraceCpuSpec

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1068 · function

```
uint32 UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::GetTraceCpuSpec() const
```

AST с фрагментами · строки 1068–1096

```
1070 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1071   Если (TraceCpuSpecId == 0 && bool(CpuChannel))
1073     Объявляет — FScopeLock Lock(&Cs);
1075     Если (TraceCpuSpecId == 0)
1077       Записывает в TraceCpuSpecId значение FCpuProfilerTrace::OutputEventType(StaticName #if RHI_BREADCRUMBS_EMIT_LOCATION , File, Line #endif )
1083       Если (FormatStringSize > 0)
1085         Объявляет — UE::RHI::GPUProfiler::FMetadataSerializer Serializer;
1086         Перебор — for (const TCHAR* FieldName : FieldNames)
1088           Вызывает Serializer.AppendValue(FieldName)
1090         Вызывает FCpuProfilerTrace::OutputEventMetadataSpec(TraceCpuSpecId, StaticName, TFormatString::FormatString, Serializer.GetData())
1095 Возвращает TraceCpuSpecId
```

<a id="sym-1515762"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::SerializeValue

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1100 · function

```
void UE::RHI::Breadcrumbs::Private::TRHIBreadcrumbDesc::SerializeValue(const T & Item,UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

Передаёт управление Item.Serialize с аргументами Serializer. Сам вызов записан как отдельная инструкция.

AST · строки 1100–1103

```
1102 Вызывает Item.Serialize(Serializer)
```

<a id="sym-1515763"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TRHIBreadcrumb

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1116 · prototype

```
UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TRHIBreadcrumb(TRHIBreadcrumb const &)
```

Явное объявление · строки 1116–1116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515764"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TRHIBreadcrumb

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1117 · prototype

```
UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TRHIBreadcrumb(TRHIBreadcrumb &&)
```

Явное объявление · строки 1117–1117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515765"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TRHIBreadcrumb

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1121 · function

```
UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TRHIBreadcrumb(FRHIBreadcrumbAllocator & Allocator,TDesc const & Desc,UE::RHI::GPUProfiler::FGPUStat * InGPUStat,TValues &&...Values)
```

AST · строки 1121–1141

```
1122 Инициализирует — : FRHIBreadcrumbNode(Desc, Allocator, InGPUStat) , TDesc::TValuesTuple(Forward<TValues>(Values)...) , Desc(Desc)
1126 Ветка препроцессора — #if RHI_BREADCRUMBS_EMIT_CPU
1127   Если (bool(CpuChannel))
1129     Записывает в TraceCpuSpecId значение Desc.GetTraceCpuSpec()
1130     Если (TraceCpuSpecId)
1132       Если (Desc.NumValues > 0)
1134         Объявляет — UE::RHI::GPUProfiler::FMetadataSerializer Serializer;
1135         Вызывает Desc.SerializeValues(Serializer, *this)
1136         Записывает в TraceCpuMetadataId значение FCpuProfilerTrace::OutputMetadata(TraceCpuSpecId, Serializer.GetData())
```

<a id="sym-1515766"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::GetTCHAR

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1143 · function

```
TCHAR const * UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::GetTCHAR(FBuffer & Buffer) const
```

Возвращает результат Desc.ToString с аргументами Buffer, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1146

```
1145 Возвращает Desc.ToString(Buffer, *this)
```

<a id="sym-1515767"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TraceBeginGPU

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1148 · function

```
void UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TraceBeginGPU(uint32 QueueId,uint64 GPUTimestampTOP) const
```

AST · строки 1148–1156

```
1150 Если (uint32 SpecId = Desc.GetTraceGpuSpec())
1152   Объявляет — UE::RHI::GPUProfiler::FMetadataSerializer Serializer;
1153   Вызывает Desc.SerializeValues(Serializer, *this)
1154   Вызывает UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginBreadcrumb(SpecId, QueueId, GPUTimestampTOP, Serializer.GetData())
```

<a id="sym-1515768"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TraceEndGPU

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1158 · function

```
void UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TraceEndGPU(uint32 QueueId,uint64 GPUTimestampBOP) const
```

AST · строки 1158–1164

```
1160 Если (Desc.TraceGpuSpecId)
1162   Вызывает UE::RHI::GPUProfiler::FGpuProfilerTrace::EndBreadcrumb(QueueId, GPUTimestampBOP)
```

<a id="sym-1515769"></a>

## UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TRHIBreadcrumb

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1168 · function

```
UE::RHI::Breadcrumbs::Private::TRHIBreadcrumb::TRHIBreadcrumb(TDesc const & Desc)
```

AST · строки 1168–1171

```
1169 Инициализирует — : FRHIBreadcrumbNode(Desc) , Desc(Desc)
1171 Пустое тело функции.
```

<a id="sym-1515770"></a>

## FRHIBreadcrumbNodeRef::FRHIBreadcrumbNodeRef

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1182 · prototype

```
FRHIBreadcrumbNodeRef::FRHIBreadcrumbNodeRef()
```

Явное объявление · строки 1182–1182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515771"></a>

## FRHIBreadcrumbNodeRef::FRHIBreadcrumbNodeRef

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1183 · function

```
FRHIBreadcrumbNodeRef::FRHIBreadcrumbNodeRef(FRHIBreadcrumbNode * Node)
```

AST · строки 1183–1190

```
1184 Инициализирует — : Node(Node)
1186 Если (Node && Node != FRHIBreadcrumbNode::Sentinel)
1188   Записывает в AllocatorRef значение Node->Allocator->AsShared()
```

<a id="sym-1515772"></a>

## FRHIBreadcrumbNodeRef::operator FRHIBreadcrumbNode*

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1192 · function

```
FRHIBreadcrumbNodeRef::operator FRHIBreadcrumbNode*() const
```

Границы Ctags · строки 1192–1192

```
1192 Возвращает Node
```

<a id="sym-1515773"></a>

## FRHIBreadcrumbNodeRef::operator bool

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1193 · function

```
FRHIBreadcrumbNodeRef::operator bool() const
```

Границы Ctags · строки 1193–1193

```
1193 Возвращает !!Node
```

<a id="sym-1515774"></a>

## FRHIBreadcrumbNodeRef::operator ->

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1195 · function

```
FRHIBreadcrumbNode * FRHIBreadcrumbNodeRef::operator ->() const
```

AST · строки 1195–1195

```
1195 Возвращает Node
```

<a id="sym-1515775"></a>

## FRHIBreadcrumbNodeRef::Get

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1196 · function

```
FRHIBreadcrumbNode * FRHIBreadcrumbNodeRef::Get() const
```

AST · строки 1196–1196

```
1196 Возвращает Node
```

<a id="sym-1515776"></a>

## FRHIBreadcrumbScope::FRHIBreadcrumbScope

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1205 · prototype

```
FRHIBreadcrumbScope::FRHIBreadcrumbScope(FRHIComputeCommandList & RHICmdList,FRHIBreadcrumbNode * Node)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516364)

<a id="sym-1515777"></a>

## FRHIBreadcrumbScope::FRHIBreadcrumbScope

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1209 · prototype

```
FRHIBreadcrumbScope::FRHIBreadcrumbScope(FRHIComputeCommandList & RHICmdList,TRHIBreadcrumbInitializer<TDesc,TValues...> && Args)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516363)

<a id="sym-1515778"></a>

## FRHIBreadcrumbScope::~FRHIBreadcrumbScope

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1210 · prototype

```
FRHIBreadcrumbScope::~FRHIBreadcrumbScope()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516365)

<a id="sym-1515779"></a>

## FRHIBreadcrumbEventManual::FRHIBreadcrumbEventManual

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1227 · prototype

```
FRHIBreadcrumbEventManual::FRHIBreadcrumbEventManual(FRHIComputeCommandList & RHICmdList,FRHIBreadcrumbNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1515780"></a>

## FRHIBreadcrumbEventManual::FRHIBreadcrumbEventManual

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1231 · prototype

```
FRHIBreadcrumbEventManual::FRHIBreadcrumbEventManual(FRHIComputeCommandList & RHICmdList,TRHIBreadcrumbInitializer<TDesc,TValues...> && Args)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516366)

<a id="sym-1515781"></a>

## FRHIBreadcrumbEventManual::End

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1233 · prototype

```
void FRHIBreadcrumbEventManual::End(FRHIComputeCommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516367)

<a id="sym-1515782"></a>

## FRHIBreadcrumbEventManual::~FRHIBreadcrumbEventManual

Source/Runtime/RHI/Public/RHIBreadcrumbs.h, строка 1235 · prototype

```
FRHIBreadcrumbEventManual::~FRHIBreadcrumbEventManual()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516368)

<a id="sym-1515783"></a>

## FRHIBufferInitializer::FRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 13 · prototype

```
FRHIBufferInitializer::FRHIBufferInitializer()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515784"></a>

## FRHIBufferInitializer::FRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 14 · function

```
FRHIBufferInitializer::FRHIBufferInitializer(FRHIBufferInitializer && InOther)
```

AST · строки 14–22

```
15 Инициализирует — : FinalizeCallback(MoveTemp(InOther.FinalizeCallback)) , CommandList(InOther.CommandList) , Buffer(InOther.Buffer) , WritableData(InOther.WritableData) , WritableSize(InOther.WritableSize)
21 Вызывает InOther.Reset()
```

<a id="sym-1515785"></a>

## FRHIBufferInitializer::~FRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 23 · function

```
FRHIBufferInitializer::~FRHIBufferInitializer()
```

AST · строки 23–29

```
25 Если (CommandList && Buffer)
27   Вызывает RemovePendingBufferUpload()
```

<a id="sym-1515786"></a>

## FRHIBufferInitializer::WriteDataOffset

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 31 · function

```
void FRHIBufferInitializer::WriteDataOffset(uint64 Offset,const void * Source,size_t Size)
```

AST · строки 31–35

```
33 Вызывает check(Offset < GetWritableDataSize() && (Offset + Size) <= GetWritableDataSize())
34 Вызывает FMemory::Memcpy(reinterpret_cast<uint8*>(WritableData) + Offset, Source, Size)
```

<a id="sym-1515787"></a>

## FRHIBufferInitializer::WriteData

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 37 · function

```
void FRHIBufferInitializer::WriteData(const void * Source,size_t Size)
```

AST · строки 37–41

```
39 Вызывает check(Size <= GetWritableDataSize())
40 Вызывает FMemory::Memcpy(WritableData, Source, Size)
```

<a id="sym-1515788"></a>

## FRHIBufferInitializer::WriteDataParallel

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 43 · function

```
void FRHIBufferInitializer::WriteDataParallel(const void * Source,size_t Size)
```

AST · строки 43–47

```
45 Вызывает check(Size <= GetWritableDataSize())
46 Вызывает FMemory::ParallelMemcpy(WritableData, Source, Size, EMemcpyCachePolicy::StoreUncached)
```

<a id="sym-1515789"></a>

## FRHIBufferInitializer::FillWithValue

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 49 · function

```
void FRHIBufferInitializer::FillWithValue(uint8 Value)
```

AST · строки 49–52

```
51 Вызывает FMemory::Memset(WritableData, Value, GetWritableDataSize())
```

<a id="sym-1515790"></a>

## FRHIBufferInitializer::GetWritableDataSize

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 54 · function

```
size_t FRHIBufferInitializer::GetWritableDataSize() const
```

AST · строки 54–57

```
56 Возвращает WritableSize
```

<a id="sym-1515791"></a>

## FRHIBufferInitializer::GetWriteView

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 60 · function

```
TArrayView<TElement> FRHIBufferInitializer::GetWriteView()
```

AST · строки 60–63

```
62 Возвращает TArrayView<TElement>(reinterpret_cast<TElement*>(WritableData), GetWritableDataSize() / sizeof(TElement))
```

<a id="sym-1515792"></a>

## FRHIBufferInitializer::Finalize

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 65 · prototype

```
FBufferRHIRef FRHIBufferInitializer::Finalize()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514015)

<a id="sym-1515793"></a>

## FRHIBufferInitializer::FRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 72 · prototype

```
FRHIBufferInitializer::FRHIBufferInitializer(FRHICommandListBase & RHICmdList,FRHIBuffer * InBuffer,void * InWritableData,uint64 InWritableSize,FFinalizeCallback && InFinalizeCallback)
```

Комментарий исходника

```
Should only be called by RHI derived types.
```

<a id="sym-1515794"></a>

## FRHIBufferInitializer::RemovePendingBufferUpload

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 75 · prototype

```
void FRHIBufferInitializer::RemovePendingBufferUpload()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514016)

Комментарий исходника

```
Remove the buffer from the command list. Has to be in cpp file to prevent circular header dependency.
```

<a id="sym-1515795"></a>

## FRHIBufferInitializer::FRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 78 · prototype

```
FRHIBufferInitializer::FRHIBufferInitializer(const FRHIBufferInitializer &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515796"></a>

## FRHIBufferInitializer::operator =

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 79 · prototype

```
FRHIBufferInitializer & FRHIBufferInitializer::operator =(const FRHIBufferInitializer &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1515797"></a>

## FRHIBufferInitializer::operator =

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 80 · prototype

```
FRHIBufferInitializer & FRHIBufferInitializer::operator =(FRHIBufferInitializer &&)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1515798"></a>

## FRHIBufferInitializer::Reset

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 82 · function

```
void FRHIBufferInitializer::Reset()
```

AST · строки 82–89

```
84 Записывает в FinalizeCallback значение {}
85 Записывает в CommandList значение {}
86 Записывает в Buffer значение {}
87 Записывает в WritableData значение {}
88 Записывает в WritableSize значение {}
```

<a id="sym-1515799"></a>

## TRHIBufferInitializer::TRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 111 · prototype

```
TRHIBufferInitializer::TRHIBufferInitializer()
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515800"></a>

## TRHIBufferInitializer::TRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 112 · prototype

```
TRHIBufferInitializer::TRHIBufferInitializer(TRHIBufferInitializer &&)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515801"></a>

## TRHIBufferInitializer::TRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 113 · prototype

```
TRHIBufferInitializer::TRHIBufferInitializer(const TRHIBufferInitializer &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515802"></a>

## TRHIBufferInitializer::TRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 114 · prototype

```
TRHIBufferInitializer::TRHIBufferInitializer(const FRHIBufferInitializer & InInitializer)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515803"></a>

## TRHIBufferInitializer::TRHIBufferInitializer

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 116 · function

```
TRHIBufferInitializer::TRHIBufferInitializer(FRHIBufferInitializer && InInitializer)
```

AST · строки 116–119

```
117 Инициализирует — : FRHIBufferInitializer(MoveTemp(InInitializer))
118 Пустое тело функции.
```

<a id="sym-1515804"></a>

## TRHIBufferInitializer::GetWritableData

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 121 · function

```
ElementType * TRHIBufferInitializer::GetWritableData()
```

AST · строки 121–124

```
123 Возвращает reinterpret_cast<ElementType*>(WritableData)
```

<a id="sym-1515805"></a>

## TRHIBufferInitializer::GetWritableElementCount

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 126 · function

```
uint64 TRHIBufferInitializer::GetWritableElementCount() const
```

AST · строки 126–129

```
128 Возвращает GetWritableDataSize() / sizeof(ElementType)
```

<a id="sym-1515806"></a>

## TRHIBufferInitializer::GetWriteView

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 131 · function

```
TArrayView<ElementType> TRHIBufferInitializer::GetWriteView()
```

AST · строки 131–134

```
133 Возвращает TArrayView<ElementType>(GetWritableData(), GetWritableElementCount())
```

<a id="sym-1515807"></a>

## TRHIBufferInitializer::WriteArray

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 136 · function

```
void TRHIBufferInitializer::WriteArray(size_t ElementOffset,TConstArrayView<ElementType> InData)
```

AST · строки 136–139

```
138 Вызывает WriteDataOffset(ElementOffset * sizeof(ElementType), InData.GetData(), InData.NumBytes())
```

<a id="sym-1515808"></a>

## TRHIBufferInitializer::WriteArray

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 141 · function

```
void TRHIBufferInitializer::WriteArray(TConstArrayView<ElementType> InData)
```

AST · строки 141–144

```
143 Вызывает WriteData(InData.GetData(), InData.GetTypeSize() * InData.Num())
```

<a id="sym-1515809"></a>

## TRHIBufferInitializer::WriteArray

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 147 · function

```
void TRHIBufferInitializer::WriteArray(const ElementType (& InData)[TCount])
```

AST · строки 147–150

```
149 Вызывает WriteData(InData, sizeof(ElementType) * TCount)
```

<a id="sym-1515810"></a>

## TRHIBufferInitializer::WriteValue

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 152 · function

```
void TRHIBufferInitializer::WriteValue(const ElementType & InElement)
```

AST · строки 152–155

```
154 Вызывает WriteData(&InElement, sizeof(InElement))
```

<a id="sym-1515811"></a>

## TRHIBufferInitializer::WriteValueAtIndex

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 157 · function

```
void TRHIBufferInitializer::WriteValueAtIndex(uint32 Index,const ElementType & InElement)
```

AST · строки 157–161

```
159 Вызывает checkSlow(Index < GetWritableElementCount())
160 Записывает в GetWritableData()[Index] значение InElement
```

<a id="sym-1515812"></a>

## TRHIBufferInitializer::operator []

Source/Runtime/RHI/Public/RHIBufferInitializer.h, строка 163 · function

```
ElementType & TRHIBufferInitializer::operator [](int32 Index)
```

Границы Ctags · строки 163–167

```
165 Вызывает checkSlow(Index < GetWritableElementCount())
166 Возвращает GetWritableData()[Index]
```

<a id="sym-1515813"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Public/RHICommandList.h, строка 48 · prototype

```
ERHIAccess RHIGetDefaultResourceState(ETextureCreateFlags InUsage,bool bInHasInitialData)
```

Комментарий исходника

```
Get the best default resource state for the given texture creation flags
```

<a id="sym-1515814"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Public/RHICommandList.h, строка 51 · prototype

```
ERHIAccess RHIGetDefaultResourceState(EBufferUsageFlags InUsage,bool bInHasInitialData)
```

Комментарий исходника

```
Get the best default resource state for the given buffer creation flags
```

<a id="sym-1515815"></a>

## FRenderThreadIdleScope::FRenderThreadIdleScope

Source/Runtime/RHI/Public/RHICommandList.h, строка 131 · function

```
FRenderThreadIdleScope::FRenderThreadIdleScope(ERenderThreadIdleTypes::Type Type,bool bInCondition=true)
```

AST · строки 131–136

```
132 Инициализирует — : RHIThreadIdleScope(!(bInCondition && IsInRHIThread())) , Type(Type) , bCondition(bInCondition && IsInRenderingThread()) , Start(bCondition ? FPlatformTime::Cycles() : 0)
136 Пустое тело функции.
```

<a id="sym-1515816"></a>

## FRenderThreadIdleScope::~FRenderThreadIdleScope

Source/Runtime/RHI/Public/RHICommandList.h, строка 138 · function

```
FRenderThreadIdleScope::~FRenderThreadIdleScope()
```

AST · строки 138–144

```
140 Если (bCondition)
142   Обновляет GRenderThreadIdle[Type] операцией += с FPlatformTime::Cycles() - Start
```

<a id="sym-1515817"></a>

## IsRunningRHIInSeparateThread

Source/Runtime/RHI/Public/RHICommandList.h, строка 158 · function

```
bool IsRunningRHIInSeparateThread()
```

AST · строки 158–161

```
160 Возвращает GIsRunningRHIInSeparateThread_InternalUseOnly
```

<a id="sym-1515818"></a>

## IsRunningRHIInDedicatedThread

Source/Runtime/RHI/Public/RHICommandList.h, строка 166 · function

```
bool IsRunningRHIInDedicatedThread()
```

AST · строки 166–169

```
168 Возвращает GIsRunningRHIInDedicatedThread_InternalUseOnly
```

<a id="sym-1515819"></a>

## IsRunningRHIInTaskThread

Source/Runtime/RHI/Public/RHICommandList.h, строка 174 · function

```
bool IsRunningRHIInTaskThread()
```

AST · строки 174–177

```
176 Возвращает GIsRunningRHIInTaskThread_InternalUseOnly
```

<a id="sym-1515820"></a>

## FRHICopyTextureInfo::GetSourceRect

Source/Runtime/RHI/Public/RHICommandList.h, строка 183 · function

```
FIntRect FRHICopyTextureInfo::GetSourceRect() const
```

Возвращает результат FIntRect с аргументами SourcePosition.X, SourcePosition.Y, SourcePosition.X + Size.X, SourcePosition.Y + Size.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает FIntRect(SourcePosition.X, SourcePosition.Y, SourcePosition.X + Size.X, SourcePosition.Y + Size.Y)
```

<a id="sym-1515821"></a>

## FRHICopyTextureInfo::GetDestRect

Source/Runtime/RHI/Public/RHICommandList.h, строка 188 · function

```
FIntRect FRHICopyTextureInfo::GetDestRect() const
```

Возвращает результат FIntRect с аргументами DestPosition.X, DestPosition.Y, DestPosition.X + Size.X, DestPosition.Y + Size.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает FIntRect(DestPosition.X, DestPosition.Y, DestPosition.X + Size.X, DestPosition.Y + Size.Y)
```

<a id="sym-1515822"></a>

## FUpdateTexture3DData::FUpdateTexture3DData

Source/Runtime/RHI/Public/RHICommandList.h, строка 220 · function

```
FUpdateTexture3DData::FUpdateTexture3DData(FRHITexture * InTexture,uint32 InMipIndex,const struct FUpdateTextureRegion3D & InUpdateRegion,uint32 InSourceRowPitch,uint32 InSourceDepthPitch,uint8 * InSourceData,uint32 InDataSizeBytes,uint32 InFrameNumber)
```

AST · строки 220–230

```
221 Инициализирует — : Texture(InTexture) , MipIndex(InMipIndex) , UpdateRegion(InUpdateRegion) , RowPitch(InSourceRowPitch) , DepthPitch(InSourceDepthPitch) , Data(InSourceData) , DataSizeBytes(InDataSizeBytes) , FrameNumber(InFrameNumber)
229 Пустое тело функции.
```

<a id="sym-1515823"></a>

## FUpdateTexture3DData::FUpdateTexture3DData

Source/Runtime/RHI/Public/RHICommandList.h, строка 243 · prototype

```
FUpdateTexture3DData::FUpdateTexture3DData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1515824"></a>

## FLockTracker::FLockParams::FLockParams

Source/Runtime/RHI/Public/RHICommandList.h, строка 296 · function

```
FLockTracker::FLockParams::FLockParams(void * InRHIBuffer,void * InBuffer,uint32 InOffset,uint32 InBufferSize,EResourceLockMode InLockMode)
```

AST · строки 296–303

```
297 Инициализирует — : RHIBuffer(InRHIBuffer) , Buffer(InBuffer) , BufferSize(InBufferSize) , Offset(InOffset) , LockMode(InLockMode)
302 Пустое тело функции.
```

<a id="sym-1515825"></a>

## FLockTracker::FLockTracker

Source/Runtime/RHI/Public/RHICommandList.h, строка 309 · function

```
FLockTracker::FLockTracker()
```

AST · строки 309–311

```
310 Пустое тело функции.
```

<a id="sym-1515826"></a>

## FLockTracker::Lock

Source/Runtime/RHI/Public/RHICommandList.h, строка 313 · function

```
void FLockTracker::Lock(void * RHIBuffer,void * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 313–323

```
315 Объявляет — FScopeLock Lock(&CriticalSection);
316 Ветка препроцессора — #if DO_CHECK
317   Перебор — for (auto& Parms : OutstandingLocks)
319     Вызывает check(Parms.RHIBuffer != RHIBuffer)
322 Вызывает OutstandingLocks.Add(FLockParams(RHIBuffer, Buffer, Offset, SizeRHI, LockMode))
```

<a id="sym-1515827"></a>

## FLockTracker::Unlock

Source/Runtime/RHI/Public/RHICommandList.h, строка 324 · function

```
FLockParams FLockTracker::Unlock(void * RHIBuffer)
```

AST · строки 324–338

```
326 Объявляет — FScopeLock Lock(&CriticalSection);
327 Цикл — for (int32 Index = 0; Index < OutstandingLocks.Num(); Index++)
329   Если (OutstandingLocks[Index].RHIBuffer == RHIBuffer)
331     Объявляет — FLockParams Result = OutstandingLocks[Index];
332     Вызывает OutstandingLocks.RemoveAtSwap(Index, EAllowShrinking::No)
333     Возвращает Result
336 Вызывает check(!"Mismatched RHI buffer locks.")
337 Возвращает FLockParams(nullptr, nullptr, 0, 0, RLM_WriteOnly)
```

<a id="sym-1515828"></a>

## FRHICommandBase::ExecuteAndDestruct

Source/Runtime/RHI/Public/RHICommandList.h, строка 350 · prototype

```
void FRHICommandBase::ExecuteAndDestruct(FRHICommandListBase & CmdList)
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515829"></a>

## TRHILambdaCommand::TRHILambdaCommand

Source/Runtime/RHI/Public/RHICommandList.h, строка 361 · function

```
TRHILambdaCommand::TRHILambdaCommand(LAMBDA && InLambda,const TCHAR * InName)
```

AST · строки 361–366

```
362 Инициализирует — : Lambda(Forward<LAMBDA>(InLambda)) #if CPUPROFILERTRACE_ENABLED , Name(InName)
366 Пустое тело функции.
```

<a id="sym-1515830"></a>

## TRHILambdaCommand::ExecuteAndDestruct

Source/Runtime/RHI/Public/RHICommandList.h, строка 368 · function

```
void TRHILambdaCommand::ExecuteAndDestruct(FRHICommandListBase & CmdList)
```

AST · строки 368–373

```
370 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_ON_CHANNEL(Name, RHICommandsChannel)
371 Вызывает Lambda(*static_cast<RHICmdListType*>(&CmdList))
372 Вызывает Lambda.~LAMBDA()
```

<a id="sym-1515831"></a>

## TRHILambdaCommand_NoMarker::TRHILambdaCommand_NoMarker

Source/Runtime/RHI/Public/RHICommandList.h, строка 381 · function

```
TRHILambdaCommand_NoMarker::TRHILambdaCommand_NoMarker(LAMBDA && InLambda)
```

AST · строки 381–383

```
382 Инициализирует — : Lambda(Forward<LAMBDA>(InLambda))
383 Пустое тело функции.
```

<a id="sym-1515832"></a>

## TRHILambdaCommand_NoMarker::ExecuteAndDestruct

Source/Runtime/RHI/Public/RHICommandList.h, строка 385 · function

```
void TRHILambdaCommand_NoMarker::ExecuteAndDestruct(FRHICommandListBase & CmdList)
```

AST · строки 385–389

```
387 Вызывает Lambda(*static_cast<RHICmdListType*>(&CmdList))
388 Вызывает Lambda.~LAMBDA()
```

<a id="sym-1515833"></a>

## TRHILambdaCommandMultiPipe::TRHILambdaCommandMultiPipe

Source/Runtime/RHI/Public/RHICommandList.h, строка 401 · function

```
TRHILambdaCommandMultiPipe::TRHILambdaCommandMultiPipe(LAMBDA && InLambda,const TCHAR * InName,ERHIPipeline InPipelines)
```

AST · строки 401–407

```
402 Инициализирует — : Lambda(Forward<LAMBDA>(InLambda)) #if CPUPROFILERTRACE_ENABLED , Name(InName) #endif , Pipelines(InPipelines)
407 Пустое тело функции.
```

<a id="sym-1515834"></a>

## TRHILambdaCommandMultiPipe::ExecuteAndDestruct

Source/Runtime/RHI/Public/RHICommandList.h, строка 409 · prototype

```
void TRHILambdaCommandMultiPipe::ExecuteAndDestruct(FRHICommandListBase & CmdList)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516369)

<a id="sym-1515835"></a>

## FRHICommandListScopedFence::FRHICommandListScopedFence

Source/Runtime/RHI/Public/RHICommandList.h, строка 429 · prototype

```
FRHICommandListScopedFence::FRHICommandListScopedFence(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516351)

<a id="sym-1515836"></a>

## FRHICommandListScopedFence::~FRHICommandListScopedFence

Source/Runtime/RHI/Public/RHICommandList.h, строка 430 · prototype

```
FRHICommandListScopedFence::~FRHICommandListScopedFence()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516352)

<a id="sym-1515837"></a>

## FRHICommandListScopedPipelineGuard::FRHICommandListScopedPipelineGuard

Source/Runtime/RHI/Public/RHICommandList.h, строка 439 · prototype

```
FRHICommandListScopedPipelineGuard::FRHICommandListScopedPipelineGuard(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516353)

<a id="sym-1515838"></a>

## FRHICommandListScopedPipelineGuard::~FRHICommandListScopedPipelineGuard

Source/Runtime/RHI/Public/RHICommandList.h, строка 440 · prototype

```
FRHICommandListScopedPipelineGuard::~FRHICommandListScopedPipelineGuard()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516354)

<a id="sym-1515839"></a>

## FRHICommandListScopedAllowExtraTransitions::FRHICommandListScopedAllowExtraTransitions

Source/Runtime/RHI/Public/RHICommandList.h, строка 449 · prototype

```
FRHICommandListScopedAllowExtraTransitions::FRHICommandListScopedAllowExtraTransitions(FRHICommandListBase & RHICmdList,bool bAllowExtraTransitions)
```

[Разбор связанной реализации](symbols-1517.md#sym-1516355)

<a id="sym-1515840"></a>

## FRHICommandListScopedAllowExtraTransitions::~FRHICommandListScopedAllowExtraTransitions

Source/Runtime/RHI/Public/RHICommandList.h, строка 450 · prototype

```
FRHICommandListScopedAllowExtraTransitions::~FRHICommandListScopedAllowExtraTransitions()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516356)

<a id="sym-1515841"></a>

## FRHICommandListBase::FRHICommandListBase

Source/Runtime/RHI/Public/RHICommandList.h, строка 458 · prototype

```
FRHICommandListBase::FRHICommandListBase(FRHIGPUMask InGPUMask,bool bInImmediate)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514020)

<a id="sym-1515842"></a>

## FRHICommandListBase::FRHICommandListBase

Source/Runtime/RHI/Public/RHICommandList.h, строка 462 · prototype

```
FRHICommandListBase::FRHICommandListBase(FRHICommandListBase const &)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1515843"></a>

## FRHICommandListBase::FRHICommandListBase

Source/Runtime/RHI/Public/RHICommandList.h, строка 463 · prototype

```
FRHICommandListBase::FRHICommandListBase(FRHICommandListBase && Other)
```

Явное объявление · строки 463–463

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515844"></a>

## FRHICommandListBase::~FRHICommandListBase

Source/Runtime/RHI/Public/RHICommandList.h, строка 465 · prototype

```
FRHICommandListBase::~FRHICommandListBase()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514022)

<a id="sym-1515845"></a>

## FRHICommandListBase::IsImmediate

Source/Runtime/RHI/Public/RHICommandList.h, строка 467 · prototype

```
bool FRHICommandListBase::IsImmediate() const
```

[Разбор связанной реализации](symbols-1517.md#sym-1516340)

<a id="sym-1515846"></a>

## FRHICommandListBase::GetAsImmediate

Source/Runtime/RHI/Public/RHICommandList.h, строка 468 · prototype

```
FRHICommandListImmediate & FRHICommandListBase::GetAsImmediate()
```

[Разбор связанной реализации](symbols-1517.md#sym-1516341)

<a id="sym-1515847"></a>

## FRHICommandListBase::GetUsedMemory

Source/Runtime/RHI/Public/RHICommandList.h, строка 469 · prototype

```
const int32 FRHICommandListBase::GetUsedMemory() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514026)

<a id="sym-1515848"></a>

## FRHICommandListBase::AllowParallelTranslate

Source/Runtime/RHI/Public/RHICommandList.h, строка 471 · function

```
bool FRHICommandListBase::AllowParallelTranslate() const
```

AST · строки 471–501

```
476 Если (!bAllowParallelTranslate)
478   Возвращает false
483 Если (PersistentState.bImmediate)
485   Возвращает false
489 Если (bUsesLockFence)
491   Возвращает false
495 Если (bUsesShaderBundles && !GRHISupportsShaderBundleParallel)
497   Возвращает false
500 Возвращает true
```

<a id="sym-1515849"></a>

## FRHICommandListBase::AddDispatchPrerequisite

Source/Runtime/RHI/Public/RHICommandList.h, строка 509 · prototype

```
void FRHICommandListBase::AddDispatchPrerequisite(const FGraphEventRef & Prereq)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514027)

Комментарий исходника

```

Adds a graph event as a dispatch dependency. The command list will not be dispatched to the
RHI / parallel translate threads until all its dispatch prerequisites have been completed.

Not safe to call after FinishRecording().
```

<a id="sym-1515850"></a>

## FRHICommandListBase::FinishRecording

Source/Runtime/RHI/Public/RHICommandList.h, строка 519 · prototype

```
void FRHICommandListBase::FinishRecording()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514028)

Комментарий исходника

```

Marks the RHI command list as completed, allowing it to be dispatched to the RHI / parallel translate threads.

Must be called as the last command in a parallel rendering task. It is not safe to continue using the command
list after FinishRecording() has been called.

Never call on the immediate command list.
```

<a id="sym-1515851"></a>

## FRHICommandListBase::Alloc

Source/Runtime/RHI/Public/RHICommandList.h, строка 521 · function

```
void * FRHICommandListBase::Alloc(int64 AllocSize,int64 Alignment)
```

Возвращает результат MemManager.Alloc с аргументами AllocSize, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает MemManager.Alloc(AllocSize, Alignment)
```

<a id="sym-1515852"></a>

## FRHICommandListBase::AllocCopy

Source/Runtime/RHI/Public/RHICommandList.h, строка 526 · function

```
void * FRHICommandListBase::AllocCopy(const void * InSourceData,int64 AllocSize,int64 Alignment)
```

AST · строки 526–531

```
528 Объявляет — void* NewData = Alloc(AllocSize, Alignment);
529 Вызывает FMemory::Memcpy(NewData, InSourceData, AllocSize)
530 Возвращает NewData
```

<a id="sym-1515853"></a>

## FRHICommandListBase::Alloc

Source/Runtime/RHI/Public/RHICommandList.h, строка 534 · function

```
T * FRHICommandListBase::Alloc()
```

AST · строки 534–537

```
536 Возвращает (T*)Alloc(sizeof(T), alignof(T))
```

<a id="sym-1515854"></a>

## FRHICommandListBase::AllocArrayUninitialized

Source/Runtime/RHI/Public/RHICommandList.h, строка 540 · function

```
const TArrayView<T> FRHICommandListBase::AllocArrayUninitialized(uint32 Num)
```

AST · строки 540–543

```
542 Возвращает TArrayView<T>((T*)Alloc(Num * sizeof(T), alignof(T)), Num)
```

<a id="sym-1515855"></a>

## FRHICommandListBase::AllocArray

Source/Runtime/RHI/Public/RHICommandList.h, строка 546 · function

```
const TArrayView<T> FRHICommandListBase::AllocArray(TConstArrayView<T> InArray)
```

AST · строки 546–556

```
548 Если (InArray.Num() == 0)
550   Возвращает TArrayView<T>()
554 Объявляет — void* NewArray = AllocCopy(InArray.GetData(), InArray.Num() * sizeof(T), alignof(T));
555 Возвращает TArrayView<T>((T*) NewArray, InArray.Num())
```

<a id="sym-1515856"></a>

## FRHICommandListBase::AllocString

Source/Runtime/RHI/Public/RHICommandList.h, строка 558 · function

```
TCHAR * FRHICommandListBase::AllocString(const TCHAR * Name)
```

AST · строки 558–564

```
560 Объявляет — int32 Len = FCString::Strlen(Name) + 1;
561 Объявляет — TCHAR* NameCopy = (TCHAR*)Alloc(Len * (int32)sizeof(TCHAR), (int32)sizeof(TCHAR));
562 Вызывает FCString::Strncpy(NameCopy, Name, Len)
563 Возвращает NameCopy
```

<a id="sym-1515857"></a>

## FRHICommandListBase::AllocCommand

Source/Runtime/RHI/Public/RHICommandList.h, строка 566 · function

```
void * FRHICommandListBase::AllocCommand(int32 AllocSize,int32 Alignment)
```

AST · строки 566–575

```
568 Вызывает checkSlow(!IsExecuting())
569 Вызывает checkfSlow(!Bypass(), TEXT("Invalid attempt to record commands in bypass mode."))
570 Объявляет — FRHICommandBase* Result = (FRHICommandBase*) MemManager.Alloc(AllocSize, Alignment);
571 Операция — ++NumCommands
572 Записывает в *CommandLink значение Result
573 Записывает в CommandLink значение &Result->Next
574 Возвращает Result
```

<a id="sym-1515858"></a>

## FRHICommandListBase::AllocCommand

Source/Runtime/RHI/Public/RHICommandList.h, строка 578 · function

```
void * FRHICommandListBase::AllocCommand()
```

AST · строки 578–581

```
580 Возвращает AllocCommand(sizeof(TCmd), alignof(TCmd))
```

<a id="sym-1515859"></a>

## FRHICommandListBase::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 590 · function

```
void FRHICommandListBase::EnqueueLambda(EThreadFence ThreadFence,const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 590–605

```
592 Если (IsBottomOfPipe())
594   Вызывает Lambda(*this)
596 Иначе
598   Вызывает ALLOC_COMMAND(TRHILambdaCommand<FRHICommandListBase, LAMBDA>)(Forward<LAMBDA>(Lambda), LambdaName)
600   Если (ThreadFence == EThreadFence::Enabled)
602     Вызывает RHIThreadFence(true)
```

<a id="sym-1515860"></a>

## FRHICommandListBase::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 608 · function

```
void FRHICommandListBase::EnqueueLambda(const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 608–611

```
610 Вызывает FRHICommandListBase::EnqueueLambda(EThreadFence::Disabled, LambdaName, Forward<LAMBDA>(Lambda))
```

<a id="sym-1515861"></a>

## FRHICommandListBase::EnqueueLambda

Source/Runtime/RHI/Public/RHICommandList.h, строка 614 · function

```
void FRHICommandListBase::EnqueueLambda(LAMBDA && Lambda)
```

AST · строки 614–617

```
616 Вызывает FRHICommandListBase::EnqueueLambda(TEXT("TRHILambdaCommand"), Forward<LAMBDA>(Lambda))
```

<a id="sym-1515862"></a>

## FRHICommandListBase::EnqueueLambdaMultiPipe

Source/Runtime/RHI/Public/RHICommandList.h, строка 620 · function

```
void FRHICommandListBase::EnqueueLambdaMultiPipe(ERHIPipeline Pipelines,EThreadFence ThreadFence,const TCHAR * LambdaName,LAMBDA && Lambda)
```

AST · строки 620–650

```
622 Вызывает checkf(IsTopOfPipe() || Bypass(), TEXT("Cannot enqueue a multi-pipe lambda from the bottom of pipe."))
624 Объявляет — ERHIPipeline OldPipeline = ActivePipelines;
625 Вызывает ActivatePipelines(Pipelines)
627 Если (IsBottomOfPipe())
629   Объявляет — FRHIContextArray LocalContexts { InPlace, nullptr };
630   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(Pipelines))
632     Записывает в LocalContexts[Pipeline] значение Contexts[Pipeline]
633     Вызывает check(LocalContexts[Pipeline])
637   Вызывает Lambda(static_cast<FRHIContextArray const&>(LocalContexts))
639 Иначе
641   Вызывает ALLOC_COMMAND(TRHILambdaCommandMultiPipe<FRHICommandListBase, LAMBDA>)(Forward<LAMBDA>(Lambda), LambdaName, Pipelines)
644 Вызывает ActivatePipelines(OldPipeline)
646 Если (ThreadFence == EThreadFence::Enabled)
648   Вызывает RHIThreadFence(true)
```

<a id="sym-1515863"></a>

## FRHICommandListBase::HasCommands

Source/Runtime/RHI/Public/RHICommandList.h, строка 652 · function

```
bool FRHICommandListBase::HasCommands() const
```

AST · строки 652–656

```
655 Возвращает !MemManager.IsEmpty()
```

<a id="sym-1515864"></a>

## FRHICommandListBase::IsExecuting

Source/Runtime/RHI/Public/RHICommandList.h, строка 658 · function

```
bool FRHICommandListBase::IsExecuting() const
```

AST · строки 658–661

```
660 Возвращает bExecuting
```

<a id="sym-1515865"></a>

## FRHICommandListBase::IsBottomOfPipe

Source/Runtime/RHI/Public/RHICommandList.h, строка 663 · function

```
bool FRHICommandListBase::IsBottomOfPipe() const
```

AST · строки 663–666

```
665 Возвращает Bypass() || IsExecuting()
```

<a id="sym-1515866"></a>

## FRHICommandListBase::IsTopOfPipe

Source/Runtime/RHI/Public/RHICommandList.h, строка 668 · function

```
bool FRHICommandListBase::IsTopOfPipe() const
```

AST · строки 668–671

```
670 Возвращает !IsBottomOfPipe()
```

<a id="sym-1515867"></a>

## FRHICommandListBase::IsGraphics

Source/Runtime/RHI/Public/RHICommandList.h, строка 673 · function

```
bool FRHICommandListBase::IsGraphics() const
```

Результат определяет оператор == для левого операнда ActivePipelines и правого операнда ERHIPipeline::Graphics.

AST · строки 673–677

```
676 Возвращает ActivePipelines == ERHIPipeline::Graphics
```

<a id="sym-1515868"></a>

## FRHICommandListBase::IsAsyncCompute

Source/Runtime/RHI/Public/RHICommandList.h, строка 679 · function

```
bool FRHICommandListBase::IsAsyncCompute() const
```

Результат определяет оператор == для левого операнда ActivePipelines и правого операнда ERHIPipeline::AsyncCompute.

AST · строки 679–683

```
682 Возвращает ActivePipelines == ERHIPipeline::AsyncCompute
```

<a id="sym-1515869"></a>

## FRHICommandListBase::GetPipeline

Source/Runtime/RHI/Public/RHICommandList.h, строка 685 · function

```
ERHIPipeline FRHICommandListBase::GetPipeline() const
```

AST · строки 685–689

```
687 Вызывает check(ActivePipelines == ERHIPipeline::None || IsSingleRHIPipeline(ActivePipelines))
688 Возвращает ActivePipelines
```

<a id="sym-1515870"></a>

## FRHICommandListBase::GetPipelines

Source/Runtime/RHI/Public/RHICommandList.h, строка 691 · function

```
ERHIPipeline FRHICommandListBase::GetPipelines() const
```

AST · строки 691–694

```
693 Возвращает ActivePipelines
```

<a id="sym-1515871"></a>

## FRHICommandListBase::GetContext

Source/Runtime/RHI/Public/RHICommandList.h, строка 696 · function

```
IRHICommandContext & FRHICommandListBase::GetContext()
```

Границы Ctags · строки 696–701

```
698 Вызывает checkf(IsSingleRHIPipeline(ActivePipelines), TEXT("Exactly one pipeline must be active to call GetContext(). Current pipeline mask is '0x%02x'."), static_cast<std::underlying_type_t<ERHIPipeline>>(ActivePipelines))
699 Вызывает checkf(GraphicsContext, TEXT("There is no active graphics context on this command list. There may be a missing call to SwitchPipeline()."))
700 Возвращает *GraphicsContext
```

<a id="sym-1515872"></a>

## FRHICommandListBase::GetComputeContext

Source/Runtime/RHI/Public/RHICommandList.h, строка 703 · function

```
IRHIComputeContext & FRHICommandListBase::GetComputeContext()
```

Границы Ctags · строки 703–708

```
705 Вызывает checkf(IsSingleRHIPipeline(ActivePipelines), TEXT("Exactly one pipeline must be active to call GetComputeContext(). Current pipeline mask is '0x%02x'."), static_cast<std::underlying_type_t<ERHIPipeline>>(ActivePipelines))
706 Вызывает checkf(ComputeContext, TEXT("There is no active compute context on this command list. There may be a missing call to SwitchPipeline()."))
707 Возвращает *ComputeContext
```

<a id="sym-1515873"></a>

## FRHICommandListBase::GetUploadContext

Source/Runtime/RHI/Public/RHICommandList.h, строка 710 · function

```
IRHIUploadContext & FRHICommandListBase::GetUploadContext()
```

Границы Ctags · строки 710–717

```
712 Если (!UploadContext)
714   Записывает в UploadContext значение GDynamicRHI->RHIGetUploadContext()
716 Возвращает *UploadContext
```

<a id="sym-1515874"></a>

## FRHICommandListBase::Bypass

Source/Runtime/RHI/Public/RHICommandList.h, строка 719 · prototype

```
bool FRHICommandListBase::Bypass() const
```

[Разбор связанной реализации](symbols-1517.md#sym-1516342)

<a id="sym-1515875"></a>

## FRHICommandListBase::IsSubCommandList

Source/Runtime/RHI/Public/RHICommandList.h, строка 721 · function

```
bool FRHICommandListBase::IsSubCommandList() const
```

Возвращает результат SubRenderPassInfo.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–724

```
723 Возвращает SubRenderPassInfo.IsValid()
```

<a id="sym-1515876"></a>

## FRHICommandListBase::InvalidBufferFatalError

Source/Runtime/RHI/Public/RHICommandList.h, строка 727 · prototype

```
void FRHICommandListBase::InvalidBufferFatalError(const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514116)

<a id="sym-1515877"></a>

## FRHICommandListBase::ActivatePipelines

Source/Runtime/RHI/Public/RHICommandList.h, строка 730 · prototype

```
void FRHICommandListBase::ActivatePipelines(ERHIPipeline Pipelines)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514030)

<a id="sym-1515878"></a>

## FRHICommandListBase::InsertParallelRenderPass_Base

Source/Runtime/RHI/Public/RHICommandList.h, строка 733 · prototype

```
void FRHICommandListBase::InsertParallelRenderPass_Base(TSharedPtr<FRHIParallelRenderPassInfo> const & InInfo,TArray<FRHISubCommandList * > && SubCommandLists)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514023)

Комментарий исходника

```
Takes the array of sub command lists and inserts them logically into a render pass at this point in time.
```

<a id="sym-1515879"></a>

## FRHICommandListBase::TransitionInternal

Source/Runtime/RHI/Public/RHICommandList.h, строка 736 · prototype

```
void FRHICommandListBase::TransitionInternal(TConstArrayView<FRHITransitionInfo> Infos,ERHITransitionCreateFlags CreateFlags=ERHITransitionCreateFlags::None)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514117)

<a id="sym-1515880"></a>

## FRHICommandListBase::TransitionInternal

Source/Runtime/RHI/Public/RHICommandList.h, строка 737 · function

```
void FRHICommandListBase::TransitionInternal(const FRHITransitionInfo & Info,ERHITransitionCreateFlags CreateFlags=ERHITransitionCreateFlags::None)
```

AST · строки 737–740

```
739 Вызывает TransitionInternal(MakeArrayView(&Info, 1), CreateFlags)
```

<a id="sym-1515881"></a>

## FRHICommandListBase::SwitchPipeline

Source/Runtime/RHI/Public/RHICommandList.h, строка 742 · prototype

```
ERHIPipeline FRHICommandListBase::SwitchPipeline(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514033)

<a id="sym-1515882"></a>

## FRHICommandListBase::GetGPUMask

Source/Runtime/RHI/Public/RHICommandList.h, строка 744 · function

```
FRHIGPUMask FRHICommandListBase::GetGPUMask() const
```

AST · строки 744–744

```
744 Возвращает PersistentState.CurrentGPUMask
```

<a id="sym-1515883"></a>

## FRHICommandListBase::IsRecursive

Source/Runtime/RHI/Public/RHICommandList.h, строка 746 · function

```
bool FRHICommandListBase::IsRecursive() const
```

AST · строки 746–746

```
746 Возвращает PersistentState.bRecursive
```

<a id="sym-1515884"></a>

## FRHICommandListBase::IsOutsideRenderPass

Source/Runtime/RHI/Public/RHICommandList.h, строка 747 · function

```
bool FRHICommandListBase::IsOutsideRenderPass() const
```

Возвращает результат применения оператора ! к PersistentState.bInsideRenderPass.

AST · строки 747–747

```
747 Возвращает !PersistentState.bInsideRenderPass
```

<a id="sym-1515885"></a>

## FRHICommandListBase::IsInsideRenderPass

Source/Runtime/RHI/Public/RHICommandList.h, строка 748 · function

```
bool FRHICommandListBase::IsInsideRenderPass() const
```

AST · строки 748–748

```
748 Возвращает PersistentState.bInsideRenderPass
```

<a id="sym-1515886"></a>

## FRHICommandListBase::IsInsideComputePass

Source/Runtime/RHI/Public/RHICommandList.h, строка 749 · function

```
bool FRHICommandListBase::IsInsideComputePass() const
```

AST · строки 749–749

```
749 Возвращает PersistentState.bInsideComputePass
```

<a id="sym-1515887"></a>

## FRHICommandListBase::RHIThreadFence

Source/Runtime/RHI/Public/RHICommandList.h, строка 751 · prototype

```
FGraphEventRef FRHICommandListBase::RHIThreadFence(bool bSetLockFence=false)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514074)

<a id="sym-1515888"></a>

## FRHICommandListBase::LockBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 753 · function

```
void * FRHICommandListBase::LockBuffer(FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 753–759

```
755 Вызывает checkf(IsTopOfPipe() || Bypass(), TEXT("Buffers may only be locked while recording RHI command lists, not during RHI command list execution."))
757 Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*this);
758 Возвращает GDynamicRHI->RHILockBuffer(*this, Buffer, Offset, SizeRHI, LockMode)
```

<a id="sym-1515889"></a>

## FRHICommandListBase::UnlockBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 761 · function

```
void FRHICommandListBase::UnlockBuffer(FRHIBuffer * Buffer)
```

AST · строки 761–767

```
763 Вызывает checkf(IsTopOfPipe() || Bypass(), TEXT("Buffers may only be unlocked while recording RHI command lists, not during RHI command list execution."))
765 Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*this);
766 Вызывает GDynamicRHI->RHIUnlockBuffer(*this, Buffer)
```

<a id="sym-1515890"></a>

## FRHICommandListBase::UpdateAllocationTags

Source/Runtime/RHI/Public/RHICommandList.h, строка 770 · prototype

```
void FRHICommandListBase::UpdateAllocationTags(FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514075)

<a id="sym-1515891"></a>

## FRHICommandListBase::LockBufferMGPU

Source/Runtime/RHI/Public/RHICommandList.h, строка 783 · function

```
void * FRHICommandListBase::LockBufferMGPU(FRHIBuffer * Buffer,uint32 GPUIndex,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 783–788

```
785 Вызывает checkf(IsTopOfPipe() || Bypass(), TEXT("Buffers may only be locked while recording RHI command lists, not during RHI command list execution."))
787 Возвращает GDynamicRHI->RHILockBufferMGPU(*this, Buffer, GPUIndex, Offset, SizeRHI, LockMode)
```

<a id="sym-1515892"></a>

## FRHICommandListBase::UnlockBufferMGPU

Source/Runtime/RHI/Public/RHICommandList.h, строка 790 · function

```
void FRHICommandListBase::UnlockBufferMGPU(FRHIBuffer * Buffer,uint32 GPUIndex)
```

AST · строки 790–795

```
792 Вызывает checkf(IsTopOfPipe() || Bypass(), TEXT("Buffers may only be unlocked while recording RHI command lists, not during RHI command list execution."))
794 Вызывает GDynamicRHI->RHIUnlockBufferMGPU(*this, Buffer, GPUIndex)
```

<a id="sym-1515893"></a>

## FRHICommandListBase::CreateBufferInitializer

Source/Runtime/RHI/Public/RHICommandList.h, строка 798 · function

```
FRHIBufferInitializer FRHICommandListBase::CreateBufferInitializer(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 798–802

```
800 Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*this);
801 Возвращает GDynamicRHI->RHICreateBufferInitializer(*this, CreateDesc)
```

<a id="sym-1515894"></a>

## FRHICommandListBase::CreateBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 806 · function

```
FBufferRHIRef FRHICommandListBase::CreateBuffer(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 806–818

```
808 Если (CreateDesc.Size == 0 && !CreateDesc.IsNull())
810   Вызывает InvalidBufferFatalError(CreateDesc)
813 Вызывает checkf(CreateDesc.InitAction != ERHIBufferInitAction::Initializer, TEXT("Buffer InitAction set to Initializer when calling CreateBuffer which doesn't write to its initializer"))
815 Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*this);
816 Объявляет — FRHIBufferInitializer Initializer = GDynamicRHI->RHICreateBufferInitializer(*this, CreateDesc);
817 Возвращает Initializer.Finalize()
```

<a id="sym-1515895"></a>

## FRHICommandListBase::UpdateUniformBuffer

Source/Runtime/RHI/Public/RHICommandList.h, строка 820 · function

```
void FRHICommandListBase::UpdateUniformBuffer(FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

AST · строки 820–827

```
822 Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*this);
823 Вызывает GDynamicRHI->RHIUpdateUniformBuffer(*this, UniformBufferRHI, Contents)
824 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
825   Вызывает UE::RHI::UniformBufferContentMap::Update(UniformBufferRHI, Contents)
```

<a id="sym-1515896"></a>

## FRHICommandListBase::UpdateStreamSourceSlot

Source/Runtime/RHI/Public/RHICommandList.h, строка 829 · function

```
void FRHICommandListBase::UpdateStreamSourceSlot(FRHIStreamSourceSlot * StreamSourceSlotRHI,FRHIBuffer * BufferRHI)
```

AST · строки 829–844

```
831 Вызывает check(StreamSourceSlotRHI)
832 Если (Bypass())
834   Записывает в StreamSourceSlotRHI->Buffer значение BufferRHI
836 Иначе
838   Вызывает EnqueueLambda(EThreadFence::Enabled, TEXT("UpdateStreamSourceSlot"), [this, StreamSourceSlotRHI, BufferRHI](FRHICommandListBase&) { StreamSourceSlotRHI->Buffer = BufferRHI; })
```

<a id="sym-1515897"></a>

## FRHICommandListBase::UpdateStreamSourceSlot::__anonb4c181ac0102

Source/Runtime/RHI/Public/RHICommandList.h, строка 840 · function

```
FRHICommandListBase::UpdateStreamSourceSlot::__anonb4c181ac0102(FRHICommandListBase&)
```

Лямбда AST · строки 840–842

```
839 Захват лямбды — [this, StreamSourceSlotRHI, BufferRHI]
841 Записывает в StreamSourceSlotRHI->Buffer значение BufferRHI
```

<a id="sym-1515898"></a>

## FRHICommandListBase::UpdateTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 846 · function

```
void FRHICommandListBase::UpdateTexture2D(FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST · строки 846–854

```
848 Вызывает checkf(UpdateRegion.DestX + UpdateRegion.Width <= Texture->GetSizeX(), TEXT("UpdateTexture2D out of bounds on X. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestX, UpdateRegion.Width, Texture->GetSizeX())
849 Вызывает checkf(UpdateRegion.DestY + UpdateRegion.Height <= Texture->GetSizeY(), TEXT("UpdateTexture2D out of bounds on Y. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestY, UpdateRegion.Height, Texture->GetSizeY())
850 Вызывает LLM_SCOPE(ELLMTag::Textures)
852 Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*this);
853 Вызывает GDynamicRHI->RHIUpdateTexture2D(*this, Texture, MipIndex, UpdateRegion, SourcePitch, SourceData)
```

<a id="sym-1515899"></a>

## FRHICommandListBase::CreateTextureInitializer

Source/Runtime/RHI/Public/RHICommandList.h, строка 857 · function

```
FRHITextureInitializer FRHICommandListBase::CreateTextureInitializer(const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 857–871

```
859 Вызывает LLM_SCOPE(EnumHasAnyFlags(CreateDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable) ? ELLMTag::RenderTargets : ELLMTag::Textures)
861 Если (CreateDesc.InitialState == ERHIAccess::Unknown)
864   Объявляет — FRHITextureCreateDesc NewCreateDesc(CreateDesc);
865   Вызывает NewCreateDesc.SetInitialState(RHIGetDefaultResourceState(CreateDesc.Flags, CreateDesc.BulkData != nullptr))
867   Возвращает GDynamicRHI->RHICreateTextureInitializer(*this, NewCreateDesc)
870 Возвращает GDynamicRHI->RHICreateTextureInitializer(*this, CreateDesc)
```

<a id="sym-1515900"></a>

## FRHICommandListBase::CreateTexture

Source/Runtime/RHI/Public/RHICommandList.h, строка 873 · function

```
FTextureRHIRef FRHICommandListBase::CreateTexture(const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 873–877

```
875 Объявляет — FRHITextureInitializer Initializer = CreateTextureInitializer(CreateDesc);
876 Возвращает Initializer.Finalize()
```

<a id="sym-1515901"></a>

## FRHICommandListBase::UpdateFromBufferTexture2D

Source/Runtime/RHI/Public/RHICommandList.h, строка 879 · function

```
void FRHICommandListBase::UpdateFromBufferTexture2D(FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,FRHIBuffer * Buffer,uint32 BufferOffset)
```

AST · строки 879–887

```
881 Вызывает checkf(UpdateRegion.DestX + UpdateRegion.Width <= Texture->GetSizeX(), TEXT("UpdateFromBufferTexture2D out of bounds on X. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestX, UpdateRegion.Width, Texture->GetSizeX())
882 Вызывает checkf(UpdateRegion.DestY + UpdateRegion.Height <= Texture->GetSizeY(), TEXT("UpdateFromBufferTexture2D out of bounds on Y. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestY, UpdateRegion.Height, Texture->GetSizeY())
883 Вызывает LLM_SCOPE(ELLMTag::Textures)
885 Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*this);
886 Вызывает GDynamicRHI->RHIUpdateFromBufferTexture2D(*this, Texture, MipIndex, UpdateRegion, SourcePitch, Buffer, BufferOffset)
```

<a id="sym-1515902"></a>

## FRHICommandListBase::UpdateTexture3D

Source/Runtime/RHI/Public/RHICommandList.h, строка 889 · function

```
void FRHICommandListBase::UpdateTexture3D(FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

AST · строки 889–898

```
891 Вызывает checkf(UpdateRegion.DestX + UpdateRegion.Width <= Texture->GetSizeX(), TEXT("UpdateTexture3D out of bounds on X. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestX, UpdateRegion.Width, Texture->GetSizeX())
892 Вызывает checkf(UpdateRegion.DestY + UpdateRegion.Height <= Texture->GetSizeY(), TEXT("UpdateTexture3D out of bounds on Y. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestY, UpdateRegion.Height, Texture->GetSizeY())
893 Вызывает checkf(UpdateRegion.DestZ + UpdateRegion.Depth <= Texture->GetSizeZ(), TEXT("UpdateTexture3D out of bounds on Z. Texture: %s, %i, %i, %i"), *Texture->GetName().ToString(), UpdateRegion.DestZ, UpdateRegion.Depth, Texture->GetSizeZ())
894 Вызывает LLM_SCOPE(ELLMTag::Textures)
896 Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*this);
897 Вызывает GDynamicRHI->RHIUpdateTexture3D(*this, Texture, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData)
```

<a id="sym-1515903"></a>

## FRHICommandListBase::CreateTextureReference

Source/Runtime/RHI/Public/RHICommandList.h, строка 900 · function

```
FTextureReferenceRHIRef FRHICommandListBase::CreateTextureReference(FRHITexture * InReferencedTexture=nullptr)
```

Возвращает результат GDynamicRHI->RHICreateTextureReference с аргументами *this, InReferencedTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–903

```
902 Возвращает GDynamicRHI->RHICreateTextureReference(*this, InReferencedTexture)
```

<a id="sym-1515904"></a>

## FRHICommandListBase::UpdateTextureReference

Source/Runtime/RHI/Public/RHICommandList.h, строка 905 · prototype

```
void FRHICommandListBase::UpdateTextureReference(FRHITextureReference * TextureRef,FRHITexture * NewTexture)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514114)

<a id="sym-1515905"></a>

## FRHICommandListBase::CreateShaderResourceView

Source/Runtime/RHI/Public/RHICommandList.h, строка 907 · function

```
FShaderResourceViewRHIRef FRHICommandListBase::CreateShaderResourceView(FRHIBuffer * Buffer,FRHIViewDesc::FBufferSRV::FInitializer const & ViewDesc)
```

AST · строки 907–911

```
909 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateShaderResourceView"))
910 Возвращает GDynamicRHI->RHICreateShaderResourceView(*this, Buffer, ViewDesc)
```

<a id="sym-1515906"></a>

## FRHICommandListBase::CreateShaderResourceView

Source/Runtime/RHI/Public/RHICommandList.h, строка 913 · function

```
FShaderResourceViewRHIRef FRHICommandListBase::CreateShaderResourceView(FRHITexture * Texture,FRHIViewDesc::FTextureSRV::FInitializer const & ViewDesc)
```

AST · строки 913–919

```
915 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateShaderResourceView"))
916 Вызывает checkf(Texture->GetTextureReference() == nullptr, TEXT("Creating a shader resource view of an FRHITextureReference is not supported."))
918 Возвращает GDynamicRHI->RHICreateShaderResourceView(*this, Texture, ViewDesc)
```

<a id="sym-1515907"></a>

## FRHICommandListBase::CreateUnorderedAccessView

Source/Runtime/RHI/Public/RHICommandList.h, строка 921 · function

```
FUnorderedAccessViewRHIRef FRHICommandListBase::CreateUnorderedAccessView(FRHIBuffer * Buffer,FRHIViewDesc::FBufferUAV::FInitializer const & ViewDesc)
```

AST · строки 921–925

```
923 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateUnorderedAccessView"))
924 Возвращает GDynamicRHI->RHICreateUnorderedAccessView(*this, Buffer, ViewDesc)
```

<a id="sym-1515908"></a>

## FRHICommandListBase::CreateUnorderedAccessView

Source/Runtime/RHI/Public/RHICommandList.h, строка 927 · function

```
FUnorderedAccessViewRHIRef FRHICommandListBase::CreateUnorderedAccessView(FRHITexture * Texture,FRHIViewDesc::FTextureUAV::FInitializer const & ViewDesc)
```

AST · строки 927–933

```
929 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateUnorderedAccessView"))
930 Вызывает checkf(Texture->GetTextureReference() == nullptr, TEXT("Creating an unordered access view of an FRHITextureReference is not supported."))
932 Возвращает GDynamicRHI->RHICreateUnorderedAccessView(*this, Texture, ViewDesc)
```

<a id="sym-1515909"></a>

## FRHICommandListBase::CreateShaderResourceView

Source/Runtime/RHI/Public/RHICommandList.h, строка 935 · function

```
FShaderResourceViewRHIRef FRHICommandListBase::CreateShaderResourceView(const FShaderResourceViewInitializer & Initializer)
```

Возвращает результат CreateShaderResourceView с аргументами Initializer.Buffer, Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 935–938

```
937 Возвращает CreateShaderResourceView(Initializer.Buffer, Initializer)
```

<a id="sym-1515910"></a>

## FRHICommandListBase::CreateResourceCollection

Source/Runtime/RHI/Public/RHICommandList.h, строка 940 · function

```
FRHIResourceCollectionRef FRHICommandListBase::CreateResourceCollection(TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

AST · строки 940–944

```
942 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateResourceCollection"))
943 Возвращает GDynamicRHI->RHICreateResourceCollection(*this, InMembers)
```

<a id="sym-1515911"></a>

## FRHICommandListBase::UpdateResourceCollection

Source/Runtime/RHI/Public/RHICommandList.h, строка 946 · function

```
void FRHICommandListBase::UpdateResourceCollection(FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

Возвращает результат GDynamicRHI->RHIUpdateResourceCollection с аргументами *this, InResourceCollection, InStartIndex, InMemberUpdates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–949

```
948 Возвращает GDynamicRHI->RHIUpdateResourceCollection(*this, InResourceCollection, InStartIndex, InMemberUpdates)
```

<a id="sym-1515912"></a>

## FRHICommandListBase::CreateDescriptorRange

Source/Runtime/RHI/Public/RHICommandList.h, строка 951 · function

```
FDescriptorRangeRHIRef FRHICommandListBase::CreateDescriptorRange(const FRHIDescriptorRangeDesc & Desc,TConstArrayView<FRHIDescriptorResource> InitialResources)
```

Возвращает результат GDynamicRHI->RHICreateDescriptorRange с аргументами *this, Desc, InitialResources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–954

```
953 Возвращает GDynamicRHI->RHICreateDescriptorRange(*this, Desc, InitialResources)
```

<a id="sym-1515913"></a>

## FRHICommandListBase::UpdateDescriptorRange

Source/Runtime/RHI/Public/RHICommandList.h, строка 956 · function

```
void FRHICommandListBase::UpdateDescriptorRange(FRHIDescriptorRange * DescriptorRange,uint32 FirstResourceIndex,TConstArrayView<FRHIDescriptorResource> NewResources)
```

Передаёт управление GDynamicRHI->RHIUpdateDescriptorRange с аргументами *this, DescriptorRange, FirstResourceIndex, NewResources. Сам вызов записан как отдельная инструкция.

AST · строки 956–959

```
958 Вызывает GDynamicRHI->RHIUpdateDescriptorRange(*this, DescriptorRange, FirstResourceIndex, NewResources)
```

<a id="sym-1515914"></a>

## FRHICommandListBase::CreateRayTracingGeometry

Source/Runtime/RHI/Public/RHICommandList.h, строка 961 · function

```
FRayTracingGeometryRHIRef FRHICommandListBase::CreateRayTracingGeometry(const FRayTracingGeometryInitializer & Initializer)
```

Возвращает результат GDynamicRHI->RHICreateRayTracingGeometry с аргументами *this, Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–964

```
963 Возвращает GDynamicRHI->RHICreateRayTracingGeometry(*this, Initializer)
```

<a id="sym-1515915"></a>

## FRHICommandListBase::CreateRayTracingShaderBindingTable

Source/Runtime/RHI/Public/RHICommandList.h, строка 966 · function

```
FShaderBindingTableRHIRef FRHICommandListBase::CreateRayTracingShaderBindingTable(const FRayTracingShaderBindingTableInitializer & Initializer)
```

Возвращает результат GDynamicRHI->RHICreateShaderBindingTable с аргументами *this, Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–969

```
968 Возвращает GDynamicRHI->RHICreateShaderBindingTable(*this, Initializer)
```

<a id="sym-1515916"></a>

## FRHICommandListBase::ReplaceResources

Source/Runtime/RHI/Public/RHICommandList.h, строка 971 · function

```
void FRHICommandListBase::ReplaceResources(TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

AST · строки 971–979

```
973 Если (ReplaceInfos.Num() == 0)
975   Завершает вызов без значения
978 Вызывает GDynamicRHI->RHIReplaceResources(*this, MoveTemp(ReplaceInfos))
```

<a id="sym-1515917"></a>

## FRHICommandListBase::BindDebugLabelName

Source/Runtime/RHI/Public/RHICommandList.h, строка 981 · function

```
void FRHICommandListBase::BindDebugLabelName(FRHITexture * Texture,const TCHAR * Name)
```

Передаёт управление GDynamicRHI->RHIBindDebugLabelName с аргументами *this, Texture, Name. Сам вызов записан как отдельная инструкция.

AST · строки 981–984

```
983 Вызывает GDynamicRHI->RHIBindDebugLabelName(*this, Texture, Name)
```

<a id="sym-1515918"></a>

## FRHICommandListBase::BindDebugLabelName

Source/Runtime/RHI/Public/RHICommandList.h, строка 986 · function

```
void FRHICommandListBase::BindDebugLabelName(FRHIBuffer * Buffer,const TCHAR * Name)
```

Передаёт управление GDynamicRHI->RHIBindDebugLabelName с аргументами *this, Buffer, Name. Сам вызов записан как отдельная инструкция.

AST · строки 986–989

```
988 Вызывает GDynamicRHI->RHIBindDebugLabelName(*this, Buffer, Name)
```

<a id="sym-1515919"></a>

## FRHICommandListBase::BindDebugLabelName

Source/Runtime/RHI/Public/RHICommandList.h, строка 991 · function

```
void FRHICommandListBase::BindDebugLabelName(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const TCHAR * Name)
```

Передаёт управление GDynamicRHI->RHIBindDebugLabelName с аргументами *this, UnorderedAccessViewRHI, Name. Сам вызов записан как отдельная инструкция.

AST · строки 991–994

```
993 Вызывает GDynamicRHI->RHIBindDebugLabelName(*this, UnorderedAccessViewRHI, Name)
```

<a id="sym-1515920"></a>

## FRHICommandListBase::GetScratchShaderParameters

Source/Runtime/RHI/Public/RHICommandList.h, строка 996 · function

```
FRHIBatchedShaderParameters & FRHICommandListBase::GetScratchShaderParameters()
```

Границы Ctags · строки 996–1011

```
998 Объявляет — FRHIBatchedShaderParameters*& ScratchShaderParameters = ShaderParameterState.ScratchShaderParameters;
1000 Если (!ScratchShaderParameters)
1002   Записывает в ScratchShaderParameters значение new (MemManager) FRHIBatchedShaderParameters(*CreateBatchedShaderParameterAllocator(ERHIBatchedShaderParameterAllocatorPageSize::Small))
1005 Если (!ensureMsgf(!ScratchShaderParameters->HasParameters(), TEXT("Scratch shader parameters left without committed parameters")))
1007   Вызывает ScratchShaderParameters->Reset()
1010 Возвращает *ScratchShaderParameters
```

<a id="sym-1515921"></a>

## FRHICommandListBase::GetScratchShaderUnbinds

Source/Runtime/RHI/Public/RHICommandList.h, строка 1013 · function

```
FRHIBatchedShaderUnbinds & FRHICommandListBase::GetScratchShaderUnbinds()
```

Границы Ctags · строки 1013–1020

```
1015 Если (!ensureMsgf(!ScratchShaderUnbinds.HasParameters(), TEXT("Scratch shader parameters left without committed parameters")))
1017   Вызывает ScratchShaderUnbinds.Reset()
1019 Возвращает ScratchShaderUnbinds
```

<a id="sym-1515922"></a>

## FRHICommandListBase::NeedsShaderUnbinds

Source/Runtime/RHI/Public/RHICommandList.h, строка 1023 · function

```
bool FRHICommandListBase::NeedsShaderUnbinds() const
```

AST · строки 1023–1026

```
1025 Возвращает GRHIGlobals.NeedsShaderUnbinds
```

<a id="sym-1515923"></a>

## FRHICommandListBase::NeedsExtraTransitions

Source/Runtime/RHI/Public/RHICommandList.h, строка 1029 · function

```
bool FRHICommandListBase::NeedsExtraTransitions() const
```

AST · строки 1029–1032

```
1031 Возвращает GRHIGlobals.NeedsExtraTransitions && bAllowExtraTransitions
```

<a id="sym-1515924"></a>

## FRHICommandListBase::SetAllowExtraTransitions

Source/Runtime/RHI/Public/RHICommandList.h, строка 1035 · function

```
bool FRHICommandListBase::SetAllowExtraTransitions(bool NewState)
```

AST · строки 1035–1040

```
1037 Объявляет — bool OldState = bAllowExtraTransitions;
1038 Записывает в bAllowExtraTransitions значение NewState
1039 Возвращает OldState
```

<a id="sym-1515925"></a>

## FRHICommandListBase::CreateBatchedShaderParameterAllocator

Source/Runtime/RHI/Public/RHICommandList.h, строка 1042 · function

```
FRHIBatchedShaderParametersAllocator * FRHICommandListBase::CreateBatchedShaderParameterAllocator(ERHIBatchedShaderParameterAllocatorPageSize PageSize)
```

AST · строки 1042–1045

```
1044 Возвращает new (MemManager) FRHIBatchedShaderParametersAllocator(ShaderParameterState.AllocatorsRoot, *this, PageSize)
```

<a id="sym-1515926"></a>

## FRHICommandListBase::WriteResourceGPUAddresses

Source/Runtime/RHI/Public/RHICommandList.h, строка 1051 · function

```
void FRHICommandListBase::WriteResourceGPUAddresses(TConstArrayView<FRHIResource * > Resources,FRHIBuffer * OutputBuffer)
```

AST · строки 1051–1070

```
1053 Если (!Bypass())
1055   Записывает в Resources значение AllocArray(Resources)
1058 Перебор — for (uint32 GPUIndex : GetGPUMask())
1060   Объявляет — uint64* AddressesPtr = (uint64*)LockBufferMGPU( OutputBuffer, GPUIndex, 0, Resources.Num() * sizeof(uint64), RLM_WriteOnly);
1066   Вызывает GDynamicRHI->RHIWriteResourceGPUAddresses(*this, GPUIndex, Resources, AddressesPtr)
1068   Вызывает UnlockBufferMGPU(OutputBuffer, GPUIndex)
```

<a id="sym-1515927"></a>

## FRHICommandListBase::GetAllocator

Source/Runtime/RHI/Public/RHICommandList.h, строка 1073 · function

```
FMemStackBase & FRHICommandListBase::GetAllocator()
```

Границы Ctags · строки 1073–1073

```
1073 Возвращает MemManager
```

<a id="sym-1515928"></a>

## FRHICommandListBase::ValidateBoundShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 1075 · function

```
void FRHICommandListBase::ValidateBoundShader(const FRHIComputeShader * ShaderRHI)
```

Передаёт управление checkSlow с аргументами PersistentState.BoundComputeShaderRHI == ShaderRHI. Сам вызов записан как отдельная инструкция.

AST · строки 1075–1078

```
1077 Вызывает checkSlow(PersistentState.BoundComputeShaderRHI == ShaderRHI)
```

<a id="sym-1515929"></a>

## FRHICommandListBase::ValidateBoundShader

Source/Runtime/RHI/Public/RHICommandList.h, строка 1080 · function

```
void FRHICommandListBase::ValidateBoundShader(const FRHIGraphicsShader * ShaderRHI)
```

AST · строки 1080–1093

```
1082 Ветка препроцессора — #if DO_GUARD_SLOW
1083   Выбор ветви — switch (ShaderRHI->GetFrequency())
1085     Ветка SF_Vertex
1085       Вызывает checkSlow(PersistentState.BoundShaderInput.GetVertexShader() == ShaderRHI)
1085       Выходит из ближайшего цикла или switch — break;
1086     Ветка SF_Mesh
1086       Вызывает checkSlow(PersistentState.BoundShaderInput.GetMeshShader() == ShaderRHI)
1086       Выходит из ближайшего цикла или switch — break;
1087     Ветка SF_Amplification
1087       Вызывает checkSlow(PersistentState.BoundShaderInput.GetAmplificationShader() == ShaderRHI)
1087       Выходит из ближайшего цикла или switch — break;
1088     Ветка SF_Pixel
1088       Вызывает checkSlow(PersistentState.BoundShaderInput.GetPixelShader() == ShaderRHI)
1088       Выходит из ближайшего цикла или switch — break;
1089     Ветка SF_Geometry
1089       Вызывает checkSlow(PersistentState.BoundShaderInput.GetGeometryShader() == ShaderRHI)
1089       Выходит из ближайшего цикла или switch — break;
1090     Ветка default
1090       Вызывает checkfSlow(false, TEXT("Unexpected shader type %d"), ShaderRHI->GetFrequency())
```

<a id="sym-1515930"></a>

## FRHICommandListBase::ValidateShaderParameters

Source/Runtime/RHI/Public/RHICommandList.h, строка 1095 · function

```
void FRHICommandListBase::ValidateShaderParameters(const FRHIBatchedShaderParameters & ShaderParameters)
```

AST · строки 1095–1100

```
1097 Ветка препроцессора — #if RHI_VALIDATE_BATCHED_SHADER_PARAMETERS
1098   Вызывает check(this == &ShaderParameters.Allocator.RHICmdList)
```

<a id="sym-1515931"></a>

## FRHICommandListBase::ValidateShaderBundleComputeDispatch

Source/Runtime/RHI/Public/RHICommandList.h, строка 1102 · function

```
void FRHICommandListBase::ValidateShaderBundleComputeDispatch(TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches)
```

AST · строки 1102–1113

```
1104 Ветка препроцессора — #if RHI_VALIDATE_BATCHED_SHADER_PARAMETERS
1105   Перебор — for (const FRHIShaderBundleComputeDispatch& Dispatch : Dispatches)
1107     Если (Dispatch.IsValid())
1109       Вызывает ValidateShaderParameters(*Dispatch.Parameters)
```

<a id="sym-1515932"></a>

## FRHICommandListBase::CacheActiveRenderTargets

Source/Runtime/RHI/Public/RHICommandList.h, строка 1115 · function

```
void FRHICommandListBase::CacheActiveRenderTargets(const FRHIRenderPassInfo & Info)
```

AST · строки 1115–1129

```
1117 Объявляет — FRHISetRenderTargetsInfo RTInfo;
1118 Вызывает Info.ConvertToRenderTargetsInfo(RTInfo)
1120 Цикл — for (int32 RTIdx = 0; RTIdx < RTInfo.NumColorRenderTargets; ++RTIdx)
1122   Записывает в PersistentState.CachedRenderTargets[RTIdx] значение RTInfo.ColorRenderTarget[RTIdx]
1125 Записывает в PersistentState.CachedNumSimultanousRenderTargets значение RTInfo.NumColorRenderTargets
1126 Записывает в PersistentState.CachedDepthStencilTarget значение RTInfo.DepthStencilRenderTarget
1127 Записывает в PersistentState.bHasFragmentDensityAttachment значение RTInfo.ShadingRateTexture != nullptr
1128 Записывает в PersistentState.MultiViewCount значение RTInfo.MultiViewCount
```

<a id="sym-1515933"></a>

## FRHICommandListBase::IncrementSubpass

Source/Runtime/RHI/Public/RHICommandList.h, строка 1131 · function

```
void FRHICommandListBase::IncrementSubpass()
```

AST · строки 1131–1134

```
1133 Операция — PersistentState.SubpassIndex++
```

<a id="sym-1515934"></a>

## FRHICommandListBase::ResetSubpass

Source/Runtime/RHI/Public/RHICommandList.h, строка 1136 · function

```
void FRHICommandListBase::ResetSubpass(ESubpassHint SubpassHint)
```

AST · строки 1136–1140

```
1138 Записывает в PersistentState.SubpassHint значение SubpassHint
1139 Записывает в PersistentState.SubpassIndex значение 0
```

<a id="sym-1515935"></a>

## FRHICommandListBase::AddPendingBufferUpload

Source/Runtime/RHI/Public/RHICommandList.h, строка 1142 · function

```
void FRHICommandListBase::AddPendingBufferUpload(FRHIBuffer * InBuffer)
```

Передаёт управление PendingBufferUploads.Emplace с аргументами InBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 1142–1145

```
1144 Вызывает PendingBufferUploads.Emplace(InBuffer)
```

<a id="sym-1515936"></a>

## FRHICommandListBase::RemovePendingBufferUpload

Source/Runtime/RHI/Public/RHICommandList.h, строка 1147 · function

```
void FRHICommandListBase::RemovePendingBufferUpload(FRHIBuffer * InBuffer)
```

AST · строки 1147–1151

```
1149 Вызывает check(PendingBufferUploads.Contains(InBuffer))
1150 Вызывает PendingBufferUploads.Remove(InBuffer)
```

<a id="sym-1515937"></a>

## FRHICommandListBase::AddPendingTextureUpload

Source/Runtime/RHI/Public/RHICommandList.h, строка 1153 · function

```
void FRHICommandListBase::AddPendingTextureUpload(FRHITexture * InTexture)
```

Передаёт управление PendingTextureUploads.Emplace с аргументами InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 1153–1156

```
1155 Вызывает PendingTextureUploads.Emplace(InTexture)
```

<a id="sym-1515938"></a>

## FRHICommandListBase::RemovePendingTextureUpload

Source/Runtime/RHI/Public/RHICommandList.h, строка 1158 · function

```
void FRHICommandListBase::RemovePendingTextureUpload(FRHITexture * InTexture)
```

AST · строки 1158–1162

```
1160 Вызывает check(PendingTextureUploads.Contains(InTexture))
1161 Вызывает PendingTextureUploads.Remove(InTexture)
```

<a id="sym-1515939"></a>

## FRHICommandListBase::FShaderParameterState::FShaderParameterState

Source/Runtime/RHI/Public/RHICommandList.h, строка 1215 · prototype

```
FRHICommandListBase::FShaderParameterState::FShaderParameterState()
```

Явное объявление · строки 1215–1215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1515940"></a>

## FRHICommandListBase::FShaderParameterState::FShaderParameterState

Source/Runtime/RHI/Public/RHICommandList.h, строка 1217 · function

```
FRHICommandListBase::FShaderParameterState::FShaderParameterState(FShaderParameterState && RHS)
```

AST · строки 1217–1223

```
1219 Записывает в AllocatorsRoot значение RHS.AllocatorsRoot
1220 Записывает в ScratchShaderParameters значение RHS.ScratchShaderParameters
1221 Записывает в RHS.AllocatorsRoot значение nullptr
1222 Записывает в RHS.ScratchShaderParameters значение nullptr
```

<a id="sym-1515941"></a>

## FRHICommandListBase::FShaderParameterState::~FShaderParameterState

Source/Runtime/RHI/Public/RHICommandList.h, строка 1225 · function

```
FRHICommandListBase::FShaderParameterState::~FShaderParameterState()
```

AST · строки 1225–1238

```
1227 Если (ScratchShaderParameters)
1229   Вызывает ScratchShaderParameters->~FRHIBatchedShaderParameters()
1230   Записывает в ScratchShaderParameters значение nullptr
1233 Цикл — for (FRHIBatchedShaderParametersAllocator* Node = AllocatorsRoot; Node; Node = Node->Next)
1235   Вызывает Node->~FRHIBatchedShaderParametersAllocator()
1237 Записывает в AllocatorsRoot значение nullptr
```

<a id="sym-1515942"></a>

## FRHICommandListBase::FPersistentState::FPersistentState

Source/Runtime/RHI/Public/RHICommandList.h, строка 1314 · function

```
FRHICommandListBase::FPersistentState::FPersistentState(FRHIGPUMask InInitialGPUMask,bool bInImmediate=false,bool bTrackResources=true)
```

AST · строки 1314–1324

```
1315 Инициализирует — : bHasFragmentDensityAttachment(0) , bInsideRenderPass(0) , bInsideComputePass(0) , bInsideOcclusionQueryBatch(0) , bRecursive(0) , bImmediate(bInImmediate) , bAllowResourceStateTracking(bTrackResources) , CurrentGPUMask(InInitialGPUMask) , InitialGPUMask(InInitialGPUMask)
1324 Пустое тело функции.
```

<a id="sym-1515943"></a>

## FRHICommandListBase::GetCurrentBreadcrumbRef

Source/Runtime/RHI/Public/RHICommandList.h, строка 1336 · function

```
FRHIBreadcrumbNode * & FRHICommandListBase::GetCurrentBreadcrumbRef()
```

Границы Ctags · строки 1336–1339

```
1338 Возвращает PersistentState.LocalBreadcrumb
```

<a id="sym-1515944"></a>

## FRHICommandListBase::AttachBreadcrumbSubTree

Source/Runtime/RHI/Public/RHICommandList.h, строка 1341 · prototype

```
void FRHICommandListBase::AttachBreadcrumbSubTree(FRHIBreadcrumbAllocator & Allocator,FRHIBreadcrumbList & Nodes)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514029)

<a id="sym-1515945"></a>

## FRHICommandListBase::GetQueryBatchData

Source/Runtime/RHI/Public/RHICommandList.h, строка 1344 · function

```
TStaticArray<void *,MAX_NUM_GPUS> & FRHICommandListBase::GetQueryBatchData(ERenderQueryType QueryType)
```

Границы Ctags · строки 1344–1352

```
1346 Выбор ветви — switch (QueryType)
1348   Ветка default
1348     Вызывает checkNoEntry()
1348     Операция — [[fallthrough]];
1349   Ветка RQT_AbsoluteTime
1349     Возвращает PersistentState.QueryBatchData_Timestamp
1350   Ветка RQT_Occlusion
1350     Возвращает PersistentState.QueryBatchData_Occlusion
```

<a id="sym-1515946"></a>

## FRHICommandListBase::FRHICommandListBase

Source/Runtime/RHI/Public/RHICommandList.h, строка 1355 · prototype

```
FRHICommandListBase::FRHICommandListBase(FPersistentState const & InPersistentState)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514021)

<a id="sym-1515947"></a>

## FRHICommandListBase::Execute

Source/Runtime/RHI/Public/RHICommandList.h, строка 1358 · prototype

```
RHI_EXECUTE_API void FRHICommandListBase::Execute()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514034)

Комментарий исходника

```
Replays recorded commands. Used internally, do not call directly.
```

<a id="sym-1515948"></a>

## IRHIComputeContext::ShouldEmitBreadcrumbs

Source/Runtime/RHI/Public/RHICommandList.h, строка 1387 · function

```
bool IRHIComputeContext::ShouldEmitBreadcrumbs() const
```

AST · строки 1387–1394

```
1389 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS_FULL
1390   Возвращает GetExecutingCommandList().CPUBreadcrumbState.bEmitBreadcrumbs
1391   Ветка препроцессора — #else
1392     Возвращает false
```

<a id="sym-1515949"></a>

## FUnnamedRhiCommand::TStr

Source/Runtime/RHI/Public/RHICommandList.h, строка 1399 · function

```
const TCHAR * FUnnamedRhiCommand::TStr()
```

Возвращает результат TEXT с аргументами "FUnnamedRhiCommand". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1399–1399

```
1399 Возвращает TEXT("FUnnamedRhiCommand")
```

<a id="sym-1515950"></a>

## FRHICommand::FRHICommand

Source/Runtime/RHI/Public/RHICommandList.h, строка 1408 · function

```
FRHICommand::FRHICommand()
```

Передаёт управление FPlatformStackWalk::CaptureStackBackTrace с аргументами StackFrames, 16. Сам вызов записан как отдельная инструкция.

AST · строки 1408–1411

```
1410 Вызывает FPlatformStackWalk::CaptureStackBackTrace(StackFrames, 16)
```

<a id="sym-1515951"></a>

## FRHICommand::ExecuteAndDestruct

Source/Runtime/RHI/Public/RHICommandList.h, строка 1414 · function

```
void FRHICommand::ExecuteAndDestruct(FRHICommandListBase & CmdList)
```

AST · строки 1414–1422

```
1416 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CommandList/ExecuteAndDestruct"))
1417 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR(NameType::TStr(), RHICommandsChannel)
1419 Объявляет — TCmd* ThisCmd = static_cast<TCmd*>(this);
1420 Вызывает ThisCmd->Execute(CmdList)
1421 Вызывает ThisCmd->~TCmd()
```

<a id="sym-1515952"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1447 · function

```
FRHICOMMAND_MACRO(FRHICommandBeginUpdateMultiFrameResource)
```

AST с фрагментами · строки 1447–1455

```
1449 Объявляет — FRHITexture* Texture;
1450 Вложенное определение — inline FRHICommandBeginUpdateMultiFrameResource(FRHITexture* InTexture)
1454 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515953"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1457 · function

```
FRHICOMMAND_MACRO(FRHICommandEndUpdateMultiFrameResource)
```

AST с фрагментами · строки 1457–1465

```
1459 Объявляет — FRHITexture* Texture;
1460 Вложенное определение — inline FRHICommandEndUpdateMultiFrameResource(FRHITexture* InTexture)
1464 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515954"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1467 · function

```
FRHICOMMAND_MACRO(FRHICommandBeginUpdateMultiFrameUAV)
```

AST с фрагментами · строки 1467–1475

```
1469 Объявляет — FRHIUnorderedAccessView* UAV;
1470 Вложенное определение — inline FRHICommandBeginUpdateMultiFrameUAV(FRHIUnorderedAccessView* InUAV)
1474 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515955"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1477 · function

```
FRHICOMMAND_MACRO(FRHICommandEndUpdateMultiFrameUAV)
```

AST с фрагментами · строки 1477–1485

```
1479 Объявляет — FRHIUnorderedAccessView* UAV;
1480 Вложенное определение — inline FRHICommandEndUpdateMultiFrameUAV(FRHIUnorderedAccessView* InUAV)
1484 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515956"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1488 · function

```
FRHICOMMAND_MACRO(FRHICommandSetGPUMask)
```

AST с фрагментами · строки 1488–1496

```
1490 Объявляет — FRHIGPUMask GPUMask;
1491 Вложенное определение — inline FRHICommandSetGPUMask(FRHIGPUMask InGPUMask)
1495 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515957"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1498 · function

```
FRHICOMMAND_MACRO(FRHICommandTransferResources)
```

AST с фрагментами · строки 1498–1508

```
1500 Объявляет — TConstArrayView<FTransferResourceParams> Params;
1502 Вложенное определение — inline FRHICommandTransferResources(TConstArrayView<FTransferResourceParams> InParams)
1507 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515958"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1510 · function

```
FRHICOMMAND_MACRO(FRHICommandTransferResourceSignal)
```

AST с фрагментами · строки 1510–1522

```
1512 Объявляет — TConstArrayView<FTransferResourceFenceData*> FenceDatas;
1513 Объявляет — FRHIGPUMask SrcGPUMask;
1515 Вложенное определение — inline FRHICommandTransferResourceSignal(TConstArrayView<FTransferResourceFenceData*> InFenceDatas, FRHIGPUMask InSrcGPUMask)
1521 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515959"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1524 · function

```
FRHICOMMAND_MACRO(FRHICommandTransferResourceWait)
```

AST с фрагментами · строки 1524–1534

```
1526 Объявляет — TConstArrayView<FTransferResourceFenceData*> FenceDatas;
1528 Вложенное определение — inline FRHICommandTransferResourceWait(TConstArrayView<FTransferResourceFenceData*> InFenceDatas)
1533 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515960"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1536 · function

```
FRHICOMMAND_MACRO(FRHICommandCrossGPUTransfer)
```

AST с фрагментами · строки 1536–1550

```
1538 Объявляет — TConstArrayView<FTransferResourceParams> Params;
1539 Объявляет — TConstArrayView<FCrossGPUTransferFence*> PreTransfer;
1540 Объявляет — TConstArrayView<FCrossGPUTransferFence*> PostTransfer;
1542 Вложенное определение — inline FRHICommandCrossGPUTransfer(TConstArrayView<FTransferResourceParams> InParams, TConstArrayView<FCrossGPUTransferFence*> InPreTransfer, TConstArrayView<FCrossGPUTransferFence*> InPostTransfer)
1549 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515961"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1552 · function

```
FRHICOMMAND_MACRO(FRHICommandCrossGPUTransferSignal)
```

AST с фрагментами · строки 1552–1564

```
1554 Объявляет — TConstArrayView<FTransferResourceParams> Params;
1555 Объявляет — TConstArrayView<FCrossGPUTransferFence*> PreTransfer;
1557 Вложенное определение — inline FRHICommandCrossGPUTransferSignal(TConstArrayView<FTransferResourceParams> InParams, TConstArrayView<FCrossGPUTransferFence*> InPreTransfer)
1563 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515962"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1566 · function

```
FRHICOMMAND_MACRO(FRHICommandCrossGPUTransferWait)
```

AST с фрагментами · строки 1566–1576

```
1568 Объявляет — TConstArrayView<FCrossGPUTransferFence*> SyncPoints;
1570 Вложенное определение — inline FRHICommandCrossGPUTransferWait(TConstArrayView<FCrossGPUTransferFence*> InSyncPoints)
1575 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515963"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1579 · function

```
FRHICOMMAND_MACRO(FRHICommandSetStencilRef)
```

AST с фрагментами · строки 1579–1587

```
1581 Объявляет — uint32 StencilRef;
1582 Вложенное определение — inline FRHICommandSetStencilRef(uint32 InStencilRef)
1586 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515964"></a>

## FRHICOMMAND_MACRO_TPL

Source/Runtime/RHI/Public/RHICommandList.h, строка 1589 · function

```
FRHICOMMAND_MACRO_TPL(TRHIShader,FRHICommandSetShaderParameters)
```

AST с фрагментами · строки 1589–1612

```
1591 Объявляет — TRHIShader* Shader;
1592 Объявляет — TConstArrayView<uint8> ParametersData;
1593 Объявляет — TConstArrayView<FRHIShaderParameter> Parameters;
1594 Объявляет — TConstArrayView<FRHIShaderParameterResource> ResourceParameters;
1595 Объявляет — TConstArrayView<FRHIShaderParameterResource> BindlessParameters;
1597 Вложенное определение — inline FRHICommandSetShaderParameters(
1611 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515965"></a>

## FRHICOMMAND_MACRO_TPL

Source/Runtime/RHI/Public/RHICommandList.h, строка 1614 · function

```
FRHICOMMAND_MACRO_TPL(TRHIShader,FRHICommandSetShaderUnbinds)
```

AST с фрагментами · строки 1614–1625

```
1616 Объявляет — TRHIShader* Shader;
1617 Объявляет — TConstArrayView<FRHIShaderParameterUnbind> Unbinds;
1619 Вложенное определение — inline FRHICommandSetShaderUnbinds(TRHIShader * InShader, TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
1624 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515966"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1627 · function

```
FRHICOMMAND_MACRO(FRHICommandDrawPrimitive)
```

AST с фрагментами · строки 1627–1639

```
1629 Объявляет — uint32 BaseVertexIndex;
1630 Объявляет — uint32 NumPrimitives;
1631 Объявляет — uint32 NumInstances;
1632 Вложенное определение — inline FRHICommandDrawPrimitive(uint32 InBaseVertexIndex, uint32 InNumPrimitives, uint32 InNumInstances)
1638 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515967"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1641 · function

```
FRHICOMMAND_MACRO(FRHICommandDrawIndexedPrimitive)
```

AST с фрагментами · строки 1641–1661

```
1643 Объявляет — FRHIBuffer* IndexBuffer;
1644 Объявляет — int32 BaseVertexIndex;
1645 Объявляет — uint32 FirstInstance;
1646 Объявляет — uint32 NumVertices;
1647 Объявляет — uint32 StartIndex;
1648 Объявляет — uint32 NumPrimitives;
1649 Объявляет — uint32 NumInstances;
1650 Вложенное определение — inline FRHICommandDrawIndexedPrimitive(FRHIBuffer* InIndexBuffer, int32 InBaseVertexIndex, uint32 InFirstInstance, uint32 InNumVertices, uint32 InStartIndex, uint32 InNumPrimitives, uint32 InNumInstances)
1660 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515968"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1663 · function

```
FRHICOMMAND_MACRO(FRHICommandSetBlendFactor)
```

AST с фрагментами · строки 1663–1671

```
1665 Объявляет — FLinearColor BlendFactor;
1666 Вложенное определение — inline FRHICommandSetBlendFactor(const FLinearColor& InBlendFactor)
1670 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515969"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1673 · function

```
FRHICOMMAND_MACRO(FRHICommandSetStreamSource)
```

AST с фрагментами · строки 1673–1685

```
1675 Объявляет — uint32 StreamIndex;
1676 Объявляет — FRHIBuffer* VertexBuffer;
1677 Объявляет — uint32 Offset;
1678 Вложенное определение — inline FRHICommandSetStreamSource(uint32 InStreamIndex, FRHIBuffer* InVertexBuffer, uint32 InOffset)
1684 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515970"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1687 · function

```
FRHICOMMAND_MACRO(FRHICommandSetViewport)
```

AST с фрагментами · строки 1687–1705

```
1689 Объявляет — float MinX;
1690 Объявляет — float MinY;
1691 Объявляет — float MinZ;
1692 Объявляет — float MaxX;
1693 Объявляет — float MaxY;
1694 Объявляет — float MaxZ;
1695 Вложенное определение — inline FRHICommandSetViewport(float InMinX, float InMinY, float InMinZ, float InMaxX, float InMaxY, float InMaxZ)
1704 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515971"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1707 · function

```
FRHICOMMAND_MACRO(FRHICommandSetStereoViewport)
```

AST с фрагментами · строки 1707–1733

```
1709 Объявляет — float LeftMinX;
1710 Объявляет — float RightMinX;
1711 Объявляет — float LeftMinY;
1712 Объявляет — float RightMinY;
1713 Объявляет — float MinZ;
1714 Объявляет — float LeftMaxX;
1715 Объявляет — float RightMaxX;
1716 Объявляет — float LeftMaxY;
1717 Объявляет — float RightMaxY;
1718 Объявляет — float MaxZ;
1719 Вложенное определение — inline FRHICommandSetStereoViewport(float InLeftMinX, float InRightMinX, float InLeftMinY, float InRightMinY, float InMinZ, float InLeftMaxX, float InRightMaxX, float InLeftMaxY, float InRightMaxY, float InMaxZ)
1732 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515972"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1735 · function

```
FRHICOMMAND_MACRO(FRHICommandSetScissorRect)
```

AST с фрагментами · строки 1735–1751

```
1737 Объявляет — bool bEnable;
1738 Объявляет — uint32 MinX;
1739 Объявляет — uint32 MinY;
1740 Объявляет — uint32 MaxX;
1741 Объявляет — uint32 MaxY;
1742 Вложенное определение — inline FRHICommandSetScissorRect(bool InbEnable, uint32 InMinX, uint32 InMinY, uint32 InMaxX, uint32 InMaxY)
1750 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515973"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1753 · function

```
FRHICOMMAND_MACRO(FRHICommandBeginRenderPass)
```

AST с фрагментами · строки 1753–1765

```
1755 Объявляет — FRHIRenderPassInfo& Info;
1756 Объявляет — const TCHAR* Name;
1758 Вложенное определение — FRHICommandBeginRenderPass(FRHIRenderPassInfo& InInfo, const TCHAR* InName)
1764 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515974"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1767 · function

```
FRHICOMMAND_MACRO(FRHICommandEndRenderPass)
```

AST с фрагментами · строки 1767–1774

```
1769 Вложенное определение — FRHICommandEndRenderPass()
1773 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515975"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1776 · function

```
FRHICOMMAND_MACRO(FRHICommandNextSubpass)
```

AST с фрагментами · строки 1776–1783

```
1778 Вложенное определение — FRHICommandNextSubpass()
1782 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515976"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1785 · function

```
FRHICOMMAND_MACRO(FRHICommandSetComputePipelineState)
```

AST с фрагментами · строки 1785–1793

```
1787 Объявляет — FComputePipelineState* ComputePipelineState;
1788 Вложенное определение — inline FRHICommandSetComputePipelineState(FComputePipelineState* InComputePipelineState)
1792 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515977"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1795 · function

```
FRHICOMMAND_MACRO(FRHICommandSetGraphicsPipelineState)
```

AST с фрагментами · строки 1795–1807

```
1797 Объявляет — FGraphicsPipelineState* GraphicsPipelineState;
1798 Объявляет — uint32 StencilRef;
1799 Объявляет — bool bApplyAdditionalState;
1800 Вложенное определение — inline FRHICommandSetGraphicsPipelineState(FGraphicsPipelineState* InGraphicsPipelineState, uint32 InStencilRef, bool bInApplyAdditionalState)
1806 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515978"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1810 · function

```
FRHICOMMAND_MACRO(FRHICommandSetGraphicsPipelineStateFromInitializer)
```

AST с фрагментами · строки 1810–1822

```
1812 Объявляет — FGraphicsPipelineStateInitializer PsoInit;
1813 Объявляет — uint32 StencilRef;
1814 Объявляет — bool bApplyAdditionalState;
1815 Вложенное определение — inline FRHICommandSetGraphicsPipelineStateFromInitializer(const FGraphicsPipelineStateInitializer& InPsoInit, uint32 InStencilRef, bool bInApplyAdditionalState)
1821 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515979"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1825 · function

```
FRHICOMMAND_MACRO(FRHICommandDispatchComputeShader)
```

AST с фрагментами · строки 1825–1837

```
1827 Объявляет — uint32 ThreadGroupCountX;
1828 Объявляет — uint32 ThreadGroupCountY;
1829 Объявляет — uint32 ThreadGroupCountZ;
1830 Вложенное определение — inline FRHICommandDispatchComputeShader(uint32 InThreadGroupCountX, uint32 InThreadGroupCountY, uint32 InThreadGroupCountZ)
1836 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515980"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1839 · function

```
FRHICOMMAND_MACRO(FRHICommandDispatchIndirectComputeShader)
```

AST с фрагментами · строки 1839–1849

```
1841 Объявляет — FRHIBuffer* ArgumentBuffer;
1842 Объявляет — uint32 ArgumentOffset;
1843 Вложенное определение — inline FRHICommandDispatchIndirectComputeShader(FRHIBuffer* InArgumentBuffer, uint32 InArgumentOffset)
1848 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515981"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1854 · function

```
FRHICOMMAND_MACRO(FRHICommandDispatchComputeShaderBundle)
```

AST с фрагментами · строки 1854–1882

```
1856 Объявляет — FRHIShaderBundle* ShaderBundle;
1857 Объявляет — FRHIBuffer* RecordArgBuffer;
1858 Объявляет — TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters;
1859 Объявляет — TArray<FRHIShaderBundleComputeDispatch> Dispatches;
1860 Объявляет — ERHIShaderBundleMethod Method;
1861 Вложенное определение — inline FRHICommandDispatchComputeShaderBundle()
1867 Вложенное определение — inline FRHICommandDispatchComputeShaderBundle(
1881 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515982"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1884 · function

```
FRHICOMMAND_MACRO(FRHICommandDispatchGraphicsShaderBundle)
```

AST с фрагментами · строки 1884–1915

```
1886 Объявляет — FRHIShaderBundle* ShaderBundle;
1887 Объявляет — FRHIBuffer* RecordArgBuffer;
1888 Объявляет — FRHIShaderBundleGraphicsState BundleState;
1889 Объявляет — TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters;
1890 Объявляет — TArray<FRHIShaderBundleGraphicsDispatch> Dispatches;
1891 Объявляет — ERHIShaderBundleMethod Method;
1892 Вложенное определение — inline FRHICommandDispatchGraphicsShaderBundle()
1898 Вложенное определение — inline FRHICommandDispatchGraphicsShaderBundle(
1914 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515983"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1917 · function

```
FRHICOMMAND_MACRO(FRHICommandSetShaderRootConstants)
```

AST с фрагментами · строки 1917–1931

```
1919 Объявляет — const FUint32Vector4 Constants;
1920 Вложенное определение — inline FRHICommandSetShaderRootConstants()
1924 Вложенное определение — inline FRHICommandSetShaderRootConstants(
1930 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515984"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1934 · function

```
FRHICOMMAND_MACRO(FRHICommandBeginUAVOverlap)
```

AST с фрагментами · строки 1934–1937

```
1936 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515985"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1939 · function

```
FRHICOMMAND_MACRO(FRHICommandEndUAVOverlap)
```

AST с фрагментами · строки 1939–1942

```
1941 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515986"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1944 · function

```
FRHICOMMAND_MACRO(FRHICommandBeginSpecificUAVOverlap)
```

AST с фрагментами · строки 1944–1949

```
1946 Объявляет — TArrayView<FRHIUnorderedAccessView* const> UAVs;
1947 Вложенное определение — inline FRHICommandBeginSpecificUAVOverlap(TArrayView<FRHIUnorderedAccessView* const> InUAVs) : UAVs(InUAVs) {}
1948 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515987"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1951 · function

```
FRHICOMMAND_MACRO(FRHICommandEndSpecificUAVOverlap)
```

AST с фрагментами · строки 1951–1956

```
1953 Объявляет — TArrayView<FRHIUnorderedAccessView* const> UAVs;
1954 Вложенное определение — inline FRHICommandEndSpecificUAVOverlap(TArrayView<FRHIUnorderedAccessView* const> InUAVs) : UAVs(InUAVs) {}
1955 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515988"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1959 · function

```
FRHICOMMAND_MACRO(FRHICommandDrawPrimitiveIndirect)
```

AST с фрагментами · строки 1959–1969

```
1961 Объявляет — FRHIBuffer* ArgumentBuffer;
1962 Объявляет — uint32 ArgumentOffset;
1963 Вложенное определение — inline FRHICommandDrawPrimitiveIndirect(FRHIBuffer* InArgumentBuffer, uint32 InArgumentOffset)
1968 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515989"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1971 · function

```
FRHICOMMAND_MACRO(FRHICommandDrawIndexedPrimitiveIndirect)
```

AST с фрагментами · строки 1971–1984

```
1973 Объявляет — FRHIBuffer* IndexBuffer;
1974 Объявляет — FRHIBuffer* ArgumentsBuffer;
1975 Объявляет — uint32 ArgumentOffset;
1977 Вложенное определение — inline FRHICommandDrawIndexedPrimitiveIndirect(FRHIBuffer* InIndexBuffer, FRHIBuffer* InArgumentsBuffer, uint32 InArgumentOffset)
1983 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515990"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 1986 · function

```
FRHICOMMAND_MACRO(FRHICommandMultiDrawIndexedPrimitiveIndirect)
```

AST с фрагментами · строки 1986–2004

```
1988 Объявляет — FRHIBuffer* IndexBuffer;
1989 Объявляет — FRHIBuffer* ArgumentBuffer;
1990 Объявляет — uint32 ArgumentOffset;
1991 Объявляет — FRHIBuffer* CountBuffer;
1992 Объявляет — uint32 CountBufferOffset;
1993 Объявляет — uint32 MaxDrawArguments;
1994 Вложенное определение — inline FRHICommandMultiDrawIndexedPrimitiveIndirect(FRHIBuffer* InIndexBuffer, FRHIBuffer* InArgumentBuffer, uint32 InArgumentOffset, FRHIBuffer* InCountBuffer, uint32 InCountBufferOffset, uint32 InMaxDrawArguments)
2003 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515991"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2006 · function

```
FRHICOMMAND_MACRO(FRHICommandDispatchMeshShader)
```

AST с фрагментами · строки 2006–2019

```
2008 Объявляет — uint32 ThreadGroupCountX;
2009 Объявляет — uint32 ThreadGroupCountY;
2010 Объявляет — uint32 ThreadGroupCountZ;
2012 Вложенное определение — inline FRHICommandDispatchMeshShader(uint32 InThreadGroupCountX, uint32 InThreadGroupCountY, uint32 InThreadGroupCountZ)
2018 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515992"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2021 · function

```
FRHICOMMAND_MACRO(FRHICommandDispatchIndirectMeshShader)
```

AST с фрагментами · строки 2021–2032

```
2023 Объявляет — FRHIBuffer* ArgumentBuffer;
2024 Объявляет — uint32 ArgumentOffset;
2026 Вложенное определение — inline FRHICommandDispatchIndirectMeshShader(FRHIBuffer * InArgumentBuffer, uint32 InArgumentOffset)
2031 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515993"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2034 · function

```
FRHICOMMAND_MACRO(FRHICommandSetDepthBounds)
```

AST с фрагментами · строки 2034–2045

```
2036 Объявляет — float MinDepth;
2037 Объявляет — float MaxDepth;
2039 Вложенное определение — inline FRHICommandSetDepthBounds(float InMinDepth, float InMaxDepth)
2044 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515994"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2047 · function

```
FRHICOMMAND_MACRO(FRHIGpuHangCommandListCorruption)
```

AST с фрагментами · строки 2047–2051

```
2049 Вложенное определение — inline FRHIGpuHangCommandListCorruption(){}
2050 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase & CmdList);
```

<a id="sym-1515995"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2053 · function

```
FRHICOMMAND_MACRO(FRHICommandSetShadingRate)
```

AST с фрагментами · строки 2053–2064

```
2055 Объявляет — EVRSShadingRate ShadingRate;
2056 Объявляет — EVRSRateCombiner Combiner;
2058 Вложенное определение — inline FRHICommandSetShadingRate(EVRSShadingRate InShadingRate, EVRSRateCombiner InCombiner)
2063 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515996"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2066 · function

```
FRHICOMMAND_MACRO(FRHICommandClearUAVFloat)
```

AST с фрагментами · строки 2066–2077

```
2068 Объявляет — FRHIUnorderedAccessView* UnorderedAccessViewRHI;
2069 Объявляет — FVector4f Values;
2071 Вложенное определение — inline FRHICommandClearUAVFloat(FRHIUnorderedAccessView* InUnorderedAccessViewRHI, const FVector4f& InValues)
2076 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515997"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2079 · function

```
FRHICOMMAND_MACRO(FRHICommandClearUAVUint)
```

AST с фрагментами · строки 2079–2090

```
2081 Объявляет — FRHIUnorderedAccessView* UnorderedAccessViewRHI;
2082 Объявляет — FUintVector4 Values;
2084 Вложенное определение — inline FRHICommandClearUAVUint(FRHIUnorderedAccessView* InUnorderedAccessViewRHI, const FUintVector4& InValues)
2089 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515998"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2092 · function

```
FRHICOMMAND_MACRO(FRHICommandCopyTexture)
```

AST с фрагментами · строки 2092–2107

```
2094 Объявляет — FRHICopyTextureInfo CopyInfo;
2095 Объявляет — FRHITexture* SourceTexture;
2096 Объявляет — FRHITexture* DestTexture;
2098 Вложенное определение — inline FRHICommandCopyTexture(FRHITexture* InSourceTexture, FRHITexture* InDestTexture, const FRHICopyTextureInfo& InCopyInfo)
2106 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1515999"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2109 · function

```
FRHICOMMAND_MACRO(FRHICommandResummarizeHTile)
```

AST с фрагментами · строки 2109–2118

```
2111 Объявляет — FRHITexture* DepthTexture;
2113 Вложенное определение — inline FRHICommandResummarizeHTile(FRHITexture* InDepthTexture)
2117 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```

<a id="sym-1516000"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Public/RHICommandList.h, строка 2120 · function

```
FRHICOMMAND_MACRO(FRHICommandBeginTransitions)
```

AST с фрагментами · строки 2120–2130

```
2122 Объявляет — TArrayView<const FRHITransition*> Transitions;
2124 Вложенное определение — FRHICommandBeginTransitions(TArrayView<const FRHITransition*> InTransitions)
2129 Объявляет — RHI_EXECUTE_API void Execute(FRHICommandListBase& CmdList);
```


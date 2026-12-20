# Записи 1524001–1525000

[По модулям](README.md) · [Предыдущий том](symbols-1524.md) · [Следующий том](symbols-1526.md)

<a id="sym-1524001"></a>

## FRDGBuilder::WaitForParallelSetupTasks

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 996 · prototype

```
void FRDGBuilder::WaitForParallelSetupTasks(ERDGSetupTaskWaitPoint WaitPoint)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520406)

<a id="sym-1524002"></a>

## FRDGBuilder::FParallelExecute::IsEnabled

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1013 · function

```
bool FRDGBuilder::FParallelExecute::IsEnabled() const
```

Результат определяет оператор != для левого операнда TaskMode и правого операнда ERDGPassTaskMode::Inline.

AST · строки 1013–1013

```
1013 Возвращает TaskMode != ERDGPassTaskMode::Inline
```

<a id="sym-1524003"></a>

## FRDGBuilder::SetupParallelExecute

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1019 · prototype

```
void FRDGBuilder::SetupParallelExecute(TStaticArray<void *,MAX_NUM_GPUS> const & QueryBatchData)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520447)

<a id="sym-1524004"></a>

## FRDGBuilder::SetupDispatchPassExecute

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1020 · prototype

```
void FRDGBuilder::SetupDispatchPassExecute()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520451)

<a id="sym-1524005"></a>

## FRDGBuilder::FUploadedBuffer::FUploadedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1027 · prototype

```
FRDGBuilder::FUploadedBuffer::FUploadedBuffer()
```

Явное объявление · строки 1027–1027

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524006"></a>

## FRDGBuilder::FUploadedBuffer::FUploadedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1029 · function

```
FRDGBuilder::FUploadedBuffer::FUploadedBuffer(FRDGBuffer * InBuffer,const void * InData,uint64 InDataSize)
```

AST · строки 1029–1033

```
1030 Инициализирует — : Buffer(InBuffer) , Data(InData) , DataSize(InDataSize)
1033 Пустое тело функции.
```

<a id="sym-1524007"></a>

## FRDGBuilder::FUploadedBuffer::FUploadedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1035 · function

```
FRDGBuilder::FUploadedBuffer::FUploadedBuffer(FRDGBuffer * InBuffer,FRDGBufferInitialDataFillCallback && InDataFillCallback)
```

AST · строки 1035–1038

```
1036 Инициализирует — : Buffer(InBuffer) , DataFillCallback(MoveTemp(InDataFillCallback))
1038 Пустое тело функции.
```

<a id="sym-1524008"></a>

## FRDGBuilder::FUploadedBuffer::FUploadedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1040 · function

```
FRDGBuilder::FUploadedBuffer::FUploadedBuffer(FRDGBuffer * InBuffer,const void * InData,uint64 InDataSize,FRDGBufferInitialDataFreeCallback && InDataFreeCallback)
```

AST · строки 1040–1046

```
1041 Инициализирует — : bUseFreeCallbacks(true) , Buffer(InBuffer) , Data(InData) , DataSize(InDataSize) , DataFreeCallback(MoveTemp(InDataFreeCallback))
1046 Пустое тело функции.
```

<a id="sym-1524009"></a>

## FRDGBuilder::FUploadedBuffer::FUploadedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1048 · function

```
FRDGBuilder::FUploadedBuffer::FUploadedBuffer(FRDGBuffer * InBuffer,FRDGBufferInitialDataCallback && InDataCallback,FRDGBufferInitialDataSizeCallback && InDataSizeCallback)
```

AST · строки 1048–1053

```
1049 Инициализирует — : bUseDataCallbacks(true) , Buffer(InBuffer) , DataCallback(MoveTemp(InDataCallback)) , DataSizeCallback(MoveTemp(InDataSizeCallback))
1053 Пустое тело функции.
```

<a id="sym-1524010"></a>

## FRDGBuilder::FUploadedBuffer::FUploadedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1055 · function

```
FRDGBuilder::FUploadedBuffer::FUploadedBuffer(FRDGBuffer * InBuffer,FRDGBufferInitialDataCallback && InDataCallback,FRDGBufferInitialDataSizeCallback && InDataSizeCallback,FRDGBufferInitialDataFreeCallback && InDataFreeCallback)
```

AST · строки 1055–1062

```
1056 Инициализирует — : bUseDataCallbacks(true) , bUseFreeCallbacks(true) , Buffer(InBuffer) , DataCallback(MoveTemp(InDataCallback)) , DataSizeCallback(MoveTemp(InDataSizeCallback)) , DataFreeCallback(MoveTemp(InDataFreeCallback))
1062 Пустое тело функции.
```

<a id="sym-1524011"></a>

## FRDGBuilder::SubmitBufferUploads

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1081 · prototype

```
void FRDGBuilder::SubmitBufferUploads(FRHICommandList & InRHICmdList,UE::Tasks::FTaskEvent * AllocateUploadBuffersTask=nullptr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520446)

<a id="sym-1524012"></a>

## FRDGBuilder::FlushAccessModeQueue

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1090 · prototype

```
void FRDGBuilder::FlushAccessModeQueue()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520384)

<a id="sym-1524013"></a>

## FRDGBuilder::BeginFlushResourcesRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1104 · prototype

```
void FRDGBuilder::BeginFlushResourcesRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520358)

<a id="sym-1524014"></a>

## FRDGBuilder::EndFlushResourcesRHI

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1105 · prototype

```
void FRDGBuilder::EndFlushResourcesRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520359)

<a id="sym-1524015"></a>

## FRDGBuilder::FAuxiliaryPass::IsDumpAllowed

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1118 · function

```
bool FRDGBuilder::FAuxiliaryPass::IsDumpAllowed() const
```

Результат определяет оператор == для левого операнда Dump и правого операнда 0.

AST · строки 1118–1118

```
1118 Возвращает Dump == 0
```

<a id="sym-1524016"></a>

## FRDGBuilder::FAuxiliaryPass::IsVisualizeAllowed

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1119 · function

```
bool FRDGBuilder::FAuxiliaryPass::IsVisualizeAllowed() const
```

Результат определяет оператор == для левого операнда Visualize и правого операнда 0.

AST · строки 1119–1119

```
1119 Возвращает Visualize == 0
```

<a id="sym-1524017"></a>

## FRDGBuilder::FAuxiliaryPass::IsClobberAllowed

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1120 · function

```
bool FRDGBuilder::FAuxiliaryPass::IsClobberAllowed() const
```

Результат определяет оператор == для левого операнда Clobber и правого операнда 0.

AST · строки 1120–1120

```
1120 Возвращает Clobber == 0
```

<a id="sym-1524018"></a>

## FRDGBuilder::FAuxiliaryPass::IsFlushAccessModeQueueAllowed

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1121 · function

```
bool FRDGBuilder::FAuxiliaryPass::IsFlushAccessModeQueueAllowed() const
```

Результат определяет оператор == для левого операнда FlushAccessModeQueue и правого операнда 0.

AST · строки 1121–1121

```
1121 Возвращает FlushAccessModeQueue == 0
```

<a id="sym-1524019"></a>

## FRDGBuilder::FAuxiliaryPass::IsActive

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1123 · function

```
bool FRDGBuilder::FAuxiliaryPass::IsActive() const
```

AST · строки 1123–1123

```
1123 Возвращает Clobber > 0 || Visualize > 0 || Dump > 0 || FlushAccessModeQueue > 0
```

<a id="sym-1524020"></a>

## FRDGBuilder::SetupAuxiliaryPasses

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1127 · prototype

```
void FRDGBuilder::SetupAuxiliaryPasses(FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520442)

<a id="sym-1524021"></a>

## FRDGBuilder::DumpNewGraphBuilder

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1130 · prototype

```
void FRDGBuilder::DumpNewGraphBuilder()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519777)

<a id="sym-1524022"></a>

## FRDGBuilder::DumpResourcePassOutputs

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1131 · prototype

```
void FRDGBuilder::DumpResourcePassOutputs(const FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519778)

<a id="sym-1524023"></a>

## FRDGBuilder::VisualizePassOutputs

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1135 · prototype

```
void FRDGBuilder::VisualizePassOutputs(const FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520512)

<a id="sym-1524024"></a>

## FRDGBuilder::ClobberPassOutputs

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1136 · prototype

```
void FRDGBuilder::ClobberPassOutputs(const FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520515)

<a id="sym-1524025"></a>

## FRDGBuilder::ForceCopyCrossGPU

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1146 · prototype

```
void FRDGBuilder::ForceCopyCrossGPU()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520521)

<a id="sym-1524026"></a>

## FRDGBuilder::IF_RDG_ENABLE_TRACE

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1152 · prototype

```
FRDGBuilder::IF_RDG_ENABLE_TRACE(FRDGTrace Trace)
```

[Одноимённые определения макроса](macros.md#macro-625)

Употребления имени в той же области · [строка 1118](symbols-1521.md#sym-1520388) · [строка 1154](symbols-1521.md#sym-1520390) · [строка 2040](symbols-1521.md#sym-1520408) · [строка 3909](symbols-1521.md#sym-1520477)

<a id="sym-1524027"></a>

## FRDGAsyncComputeBudgetScopeGuard::FRDGAsyncComputeBudgetScopeGuard

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1171 · function

```
FRDGAsyncComputeBudgetScopeGuard::FRDGAsyncComputeBudgetScopeGuard(FRDGBuilder & InGraphBuilder,EAsyncComputeBudget InAsyncComputeBudget)
```

AST · строки 1171–1175

```
1172 Инициализирует — : GraphBuilder(InGraphBuilder)
1173 Пустое тело функции.
```

<a id="sym-1524028"></a>

## FRDGAsyncComputeBudgetScopeGuard::~FRDGAsyncComputeBudgetScopeGuard

Source/Runtime/RenderCore/Public/RenderGraphBuilder.h, строка 1177 · prototype

```
FRDGAsyncComputeBudgetScopeGuard::~FRDGAsyncComputeBudgetScopeGuard()
```

Явное объявление · строки 1177–1177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524029"></a>

## FRDGBuilder::FindExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 5 · function

```
FRDGTexture * FRDGBuilder::FindExternalTexture(FRHITexture * ExternalTexture) const
```

AST · строки 5–12

```
7 Если (FRDGTexture* const* FoundTexturePtr = ExternalTextures.Find(ExternalTexture))
9   Возвращает *FoundTexturePtr
11 Возвращает nullptr
```

<a id="sym-1524030"></a>

## FRDGBuilder::FindExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 14 · function

```
FRDGTexture * FRDGBuilder::FindExternalTexture(IPooledRenderTarget * ExternalTexture) const
```

AST · строки 14–21

```
16 Если (ExternalTexture)
18   Возвращает FindExternalTexture(ExternalTexture->GetRHI())
20 Возвращает nullptr
```

<a id="sym-1524031"></a>

## FRDGBuilder::FindExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 23 · function

```
FRDGBuffer * FRDGBuilder::FindExternalBuffer(FRHIBuffer * ExternalBuffer) const
```

AST · строки 23–30

```
25 Если (FRDGBuffer* const* FoundBufferPtr = ExternalBuffers.Find(ExternalBuffer))
27   Возвращает *FoundBufferPtr
29 Возвращает nullptr
```

<a id="sym-1524032"></a>

## FRDGBuilder::FindExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 32 · function

```
FRDGBuffer * FRDGBuilder::FindExternalBuffer(FRDGPooledBuffer * ExternalBuffer) const
```

AST · строки 32–39

```
34 Если (ExternalBuffer)
36   Возвращает FindExternalBuffer(ExternalBuffer->GetRHI())
38 Возвращает nullptr
```

<a id="sym-1524033"></a>

## FRDGBuilder::CreateTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 41 · function

```
FRDGTextureRef FRDGBuilder::CreateTexture(const FRDGTextureDesc & Desc,const TCHAR * Name,ERDGTextureFlags Flags)
```

AST · строки 41–63

```
46 Объявляет — FRDGTextureDesc OverrideDesc = Desc;
48 Ветка препроцессора — #if !UE_BUILD_SHIPPING
49   Вызывает ensureMsgf(OverrideDesc.Extent.X >= 1, TEXT("CreateTexture %s X size too small: %i, Min: %i, clamping"), Name ? Name : TEXT(""), OverrideDesc.Extent.X, 1)
50   Вызывает ensureMsgf(OverrideDesc.Extent.Y >= 1, TEXT("CreateTexture %s Y size too small: %i, Min: %i, clamping"), Name ? Name : TEXT(""), OverrideDesc.Extent.Y, 1)
51   Вызывает ensureMsgf(((uint32)OverrideDesc.Extent.X) <= GetMax2DTextureDimension(), TEXT("CreateTexture %s X size too large: %i, Max: %i, clamping"), Name ? Name : TEXT(""), OverrideDesc.Extent.X, GetMax2DTextureDimension())
52   Вызывает ensureMsgf(((uint32)OverrideDesc.Extent.Y) <= GetMax2DTextureDimension(), TEXT("CreateTexture %s Y size too large: %i, Max: %i, clamping"), Name ? Name : TEXT(""), OverrideDesc.Extent.Y, GetMax2DTextureDimension())
55 Записывает в OverrideDesc.Extent.X значение FMath::Clamp<int32>(OverrideDesc.Extent.X, 1, GetMax2DTextureDimension())
56 Записывает в OverrideDesc.Extent.Y значение FMath::Clamp<int32>(OverrideDesc.Extent.Y, 1, GetMax2DTextureDimension())
58 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateTexture(OverrideDesc, Name, Flags))
59 Объявляет — FRDGTextureRef Texture = Textures.Allocate(Allocators.Root, Name, OverrideDesc, Flags);
60 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateTexture(Texture))
61 Вызывает IF_RDG_ENABLE_TRACE(Trace.AddResource(Texture))
62 Возвращает Texture
```

<a id="sym-1524034"></a>

## FRDGBuilder::CreateBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 65 · function

```
FRDGBufferRef FRDGBuilder::CreateBuffer(const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGBufferFlags Flags)
```

AST · строки 65–82

```
70 Объявляет — FRDGBufferDesc OverrideDesc = Desc;
72 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateBuffer(OverrideDesc, Name, Flags))
75 Записывает в OverrideDesc.BytesPerElement значение FMath::Max<uint32>(1u, OverrideDesc.BytesPerElement)
76 Записывает в OverrideDesc.NumElements значение FMath::Max<uint32>(1u, OverrideDesc.NumElements)
78 Объявляет — FRDGBufferRef Buffer = Buffers.Allocate(Allocators.Root, Name, OverrideDesc, Flags);
79 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateBuffer(Buffer))
80 Вызывает IF_RDG_ENABLE_TRACE(Trace.AddResource(Buffer))
81 Возвращает Buffer
```

<a id="sym-1524035"></a>

## FRDGBuilder::CreateBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 84 · function

```
FRDGBufferRef FRDGBuilder::CreateBuffer(const FRDGBufferDesc & Desc,const TCHAR * Name,FRDGBufferNumElementsCallback && InNumElementsCallback,ERDGBufferFlags Flags)
```

AST · строки 84–100

```
91 Объявляет — FRDGBufferDesc OverrideDesc = Desc;
93 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateBuffer(Desc, Name, Flags))
94 Объявляет — FRDGBufferNumElementsCallback* NumElementsCallback = InNumElementsCallback ? Allocators.Root.AllocNoDestruct<FRDGBufferNumElementsCallback>(MoveTemp(InNumElementsCallback)) : nullptr;
95 Объявляет — FRDGBufferRef Buffer = Buffers.Allocate(Allocators.Root, Name, OverrideDesc, Flags, NumElementsCallback);
96 Вызывает NumElementsCallbackBuffers.Emplace(Buffer)
97 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateBuffer(Buffer))
98 Вызывает IF_RDG_ENABLE_TRACE(Trace.AddResource(Buffer))
99 Возвращает Buffer
```

<a id="sym-1524036"></a>

## FRDGBuilder::CreateSRV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 102 · function

```
FRDGTextureSRVRef FRDGBuilder::CreateSRV(const FRDGTextureSRVDesc & Desc)
```

AST · строки 102–108

```
104 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateSRV(Desc))
105 Объявляет — FRDGTextureSRVRef SRV = Views.Allocate<FRDGTextureSRV>(Allocators.Root, Desc.Texture->Name, Desc);
106 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateSRV(SRV))
107 Возвращает SRV
```

<a id="sym-1524037"></a>

## FRDGBuilder::CreateSRV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 110 · function

```
FRDGBufferSRVRef FRDGBuilder::CreateSRV(const FRDGBufferSRVDesc & Desc)
```

AST · строки 110–116

```
112 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateSRV(Desc))
113 Объявляет — FRDGBufferSRVRef SRV = Views.Allocate<FRDGBufferSRV>(Allocators.Root, Desc.Buffer->Name, Desc);
114 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateSRV(SRV))
115 Возвращает SRV
```

<a id="sym-1524038"></a>

## FRDGBuilder::CreateUAV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 118 · function

```
FRDGTextureUAVRef FRDGBuilder::CreateUAV(const FRDGTextureUAVDesc & Desc,ERDGUnorderedAccessViewFlags InFlags)
```

AST · строки 118–124

```
120 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateUAV(Desc))
121 Объявляет — FRDGTextureUAVRef UAV = Views.Allocate<FRDGTextureUAV>(Allocators.Root, Desc.Texture->Name, Desc, InFlags);
122 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateUAV(UAV))
123 Возвращает UAV
```

<a id="sym-1524039"></a>

## FRDGBuilder::CreateUAV

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 126 · function

```
FRDGBufferUAVRef FRDGBuilder::CreateUAV(const FRDGBufferUAVDesc & Desc,ERDGUnorderedAccessViewFlags InFlags)
```

AST · строки 126–132

```
128 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateUAV(Desc))
129 Объявляет — FRDGBufferUAVRef UAV = Views.Allocate<FRDGBufferUAV>(Allocators.Root, Desc.Buffer->Name, Desc, InFlags);
130 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateUAV(UAV))
131 Возвращает UAV
```

<a id="sym-1524040"></a>

## FRDGBuilder::Alloc

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 134 · function

```
void * FRDGBuilder::Alloc(uint64 SizeInBytes,uint32 AlignInBytes)
```

Возвращает результат Allocators.Root.Alloc с аргументами SizeInBytes, AlignInBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Allocators.Root.Alloc(SizeInBytes, AlignInBytes)
```

<a id="sym-1524041"></a>

## FRDGBuilder::AllocPOD

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 140 · function

```
PODType * FRDGBuilder::AllocPOD()
```

AST · строки 140–143

```
142 Возвращает Allocators.Root.AllocUninitialized<PODType>()
```

<a id="sym-1524042"></a>

## FRDGBuilder::AllocPODArray

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 146 · function

```
PODType * FRDGBuilder::AllocPODArray(uint32 Count)
```

AST · строки 146–149

```
148 Возвращает Allocators.Root.AllocUninitialized<PODType>(Count)
```

<a id="sym-1524043"></a>

## FRDGBuilder::AllocPODArrayView

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 152 · function

```
TArrayView<PODType> FRDGBuilder::AllocPODArrayView(uint32 Count)
```

AST · строки 152–155

```
154 Возвращает TArrayView<PODType>(AllocPODArray<PODType>(Count), Count)
```

<a id="sym-1524044"></a>

## FRDGBuilder::AllocObject

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 158 · function

```
ObjectType * FRDGBuilder::AllocObject(TArgs &&...Args)
```

AST · строки 158–161

```
160 Возвращает Allocators.Root.Alloc<ObjectType>(Forward<TArgs&&>(Args)...)
```

<a id="sym-1524045"></a>

## FRDGBuilder::AllocArray

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 164 · function

```
TArray<ObjectType,SceneRenderingAllocator> & FRDGBuilder::AllocArray()
```

Границы Ctags · строки 164–167

```
166 Возвращает *Allocators.Root.Alloc<TArray<ObjectType, SceneRenderingAllocator>>()
```

<a id="sym-1524046"></a>

## FRDGBuilder::AllocParameters

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 170 · function

```
ParameterStructType * FRDGBuilder::AllocParameters()
```

AST · строки 170–173

```
172 Возвращает Allocators.Root.Alloc<ParameterStructType>()
```

<a id="sym-1524047"></a>

## FRDGBuilder::AllocParameters

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 176 · function

```
ParameterStructType * FRDGBuilder::AllocParameters(const ParameterStructType * StructToCopy)
```

AST · строки 176–181

```
178 Объявляет — ParameterStructType* Struct = Allocators.Root.Alloc<ParameterStructType>();
179 Записывает в *Struct значение *StructToCopy
180 Возвращает Struct
```

<a id="sym-1524048"></a>

## FRDGBuilder::AllocParameters

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 184 · function

```
BaseParameterStructType * FRDGBuilder::AllocParameters(const FShaderParametersMetadata * ParametersMetadata)
```

AST · строки 184–187

```
186 Возвращает &AllocParameters<BaseParameterStructType>(ParametersMetadata, 1)[0]
```

<a id="sym-1524049"></a>

## FRDGBuilder::AllocParameters

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 190 · function

```
TStridedView<BaseParameterStructType> FRDGBuilder::AllocParameters(const FShaderParametersMetadata * ParametersMetadata,uint32 NumStructs)
```

AST · строки 190–221

```
193 Объявляет — const int32 Stride = ParametersMetadata->GetSize();
194 Объявляет — BaseParameterStructType* Contents = reinterpret_cast<BaseParameterStructType*>(Allocators.Root.Alloc(Stride * NumStructs, SHADER_PARAMETER_STRUCT_ALIGNMENT));
195 Вызывает FMemory::Memset(Contents, 0, Stride * NumStructs)
196 Объявляет — TStridedView<BaseParameterStructType> ParameterArray(Stride, Contents, NumStructs);
198 Операция — struct FClearUniformBuffers { public: FClearUniformBuffers(TStridedView<BaseParameterStructType> InParameterArray, const FRHIUniformBufferLayout& InLayout) : ParameterArray(InParameterArray) , Layout(&InLayout) {} ~FClearUniformBuffers() { for (BaseParameterStructType& ParameterStruct : ParameterArray) { FRDGParameterStruct::ClearUniformBuffers(&ParameterStruct, Layout); } } private: TStridedView<BaseParameterStructType> ParameterArray; const FRHIUniformBufferLayout* Layout; }
219 Вызывает AllocObject<FClearUniformBuffers>(ParameterArray, ParametersMetadata->GetLayout())
220 Возвращает ParameterArray
```

<a id="sym-1524050"></a>

## FRDGBuilder::AllocParameters::FClearUniformBuffers::FClearUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 201 · function

```
FRDGBuilder::AllocParameters::FClearUniformBuffers::FClearUniformBuffers(TStridedView<BaseParameterStructType> InParameterArray,const FRHIUniformBufferLayout & InLayout)
```

AST · строки 201–204

```
202 Инициализирует — : ParameterArray(InParameterArray) , Layout(&InLayout)
204 Пустое тело функции.
```

<a id="sym-1524051"></a>

## FRDGBuilder::AllocParameters::FClearUniformBuffers::~FClearUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 206 · function

```
FRDGBuilder::AllocParameters::FClearUniformBuffers::~FClearUniformBuffers()
```

AST · строки 206–212

```
208 Перебор — for (BaseParameterStructType& ParameterStruct : ParameterArray)
210   Вызывает FRDGParameterStruct::ClearUniformBuffers(&ParameterStruct, Layout)
```

<a id="sym-1524052"></a>

## FRDGBuilder::AllocSubresource

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 223 · function

```
FRDGSubresourceState * FRDGBuilder::AllocSubresource(const FRDGSubresourceState & Other)
```

AST · строки 223–226

```
225 Возвращает Allocators.Transition.AllocNoDestruct<FRDGSubresourceState>(Other)
```

<a id="sym-1524053"></a>

## FRDGBuilder::AllocSubresource

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 228 · function

```
FRDGSubresourceState * FRDGBuilder::AllocSubresource()
```

AST · строки 228–231

```
230 Возвращает Allocators.Transition.AllocNoDestruct<FRDGSubresourceState>()
```

<a id="sym-1524054"></a>

## FRDGBuilder::CreateUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 234 · function

```
TRDGUniformBufferRef<ParameterStructType> FRDGBuilder::CreateUniformBuffer(const ParameterStructType * ParameterStruct)
```

AST · строки 234–245

```
236 Ветка препроцессора — #if !USE_NULL_RHI
237   Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateUniformBuffer(ParameterStruct, ParameterStructType::FTypeInfo::GetStructMetadata()))
238   Объявляет — auto* UniformBuffer = UniformBuffers.Allocate<TRDGUniformBuffer<ParameterStructType>>(Allocators.Root, ParameterStruct, ParameterStructType::FTypeInfo::GetStructMetadata()->GetShaderVariableName());
239   Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCreateUniformBuffer(UniformBuffer))
240   Возвращает UniformBuffer
241   Ветка препроцессора — #else
242     Вызывает checkNoEntry()
243     Возвращает nullptr
```

<a id="sym-1524055"></a>

## FRDGBuilder::AddPassInternal

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 249 · function

```
FRDGPass * FRDGBuilder::AddPassInternal(FRDGEventName && Name,const FShaderParametersMetadata * ParametersMetadata,const ParameterStructType * ParameterStruct,ERDGPassFlags Flags,ExecuteLambdaType && ExecuteLambda)
```

AST · строки 249–271

```
256 Операция — using LambdaPassType = TRDGLambdaPass<ParameterStructType, ExecuteLambdaType>;
257 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddPass(ParameterStruct, ParametersMetadata, Name, Flags))
258 Вызывает FlushAccessModeQueue()
259 Объявляет — const TCHAR* NameString = Name.GetTCHAR();
260 Объявляет — FRDGPass* Pass = Allocators.Root.AllocNoDestruct<LambdaPassType>( Forward<FRDGEventName&&>(Name), ParametersMetadata, ParameterStruct, OverridePassFlags(NameString, Flags), Forward<ExecuteLambdaType&&>(ExecuteLambda));
267 Вызывает IF_RDG_ENABLE_DEBUG(ClobberPassOutputs(Pass))
268 Вызывает Passes.Insert(Pass)
269 Вызывает SetupParameterPass(Pass)
270 Возвращает Pass
```

<a id="sym-1524056"></a>

## FRDGBuilder::AddPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 275 · function

```
FRDGPass * FRDGBuilder::AddPass(FRDGEventName && Name,ERDGPassFlags Flags,ExecuteLambdaType && ExecuteLambda)
```

AST · строки 275–292

```
280 Ветка препроцессора — #if !USE_NULL_RHI
281   Операция — using LambdaPassType = TRDGEmptyLambdaPass<ExecuteLambdaType>;
282   Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddPass(Name, Flags))
283   Обновляет Flags операцией |= с ERDGPassFlags::NeverCull
284   Вызывает FlushAccessModeQueue()
285   Объявляет — LambdaPassType* Pass = Passes.Allocate<LambdaPassType>(Allocators.Root, Forward<FRDGEventName&&>(Name), Flags, Forward<ExecuteLambdaType&&>(ExecuteLambda));
286   Вызывает SetupEmptyPass(Pass)
287   Возвращает Pass
288   Ветка препроцессора — #else
289     Вызывает checkNoEntry()
290     Возвращает nullptr
```

<a id="sym-1524057"></a>

## FRDGBuilder::AddPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 295 · function

```
FRDGPass * FRDGBuilder::AddPass(FRDGEventName && Name,const FShaderParametersMetadata * ParametersMetadata,const void * ParameterStruct,ERDGPassFlags Flags,ExecuteLambdaType && ExecuteLambda)
```

AST · строки 295–308

```
302 Ветка препроцессора — #if !USE_NULL_RHI
303   Возвращает AddPassInternal(Forward<FRDGEventName&&>(Name), ParametersMetadata, ParameterStruct, Flags, Forward<ExecuteLambdaType&&>(ExecuteLambda))
304   Ветка препроцессора — #else
305     Вызывает checkNoEntry()
306     Возвращает nullptr
```

<a id="sym-1524058"></a>

## FRDGBuilder::AddPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 311 · function

```
FRDGPass * FRDGBuilder::AddPass(FRDGEventName && Name,const ParameterStructType * ParameterStruct,ERDGPassFlags Flags,ExecuteLambdaType && ExecuteLambda)
```

AST · строки 311–323

```
317 Ветка препроцессора — #if !USE_NULL_RHI
318   Возвращает AddPassInternal(Forward<FRDGEventName&&>(Name), ParameterStructType::FTypeInfo::GetStructMetadata(), ParameterStruct, Flags, Forward<ExecuteLambdaType&&>(ExecuteLambda))
319   Ветка препроцессора — #else
320     Вызывает checkNoEntry()
321     Возвращает nullptr
```

<a id="sym-1524059"></a>

## FRDGBuilder::AddDispatchPass

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 326 · function

```
FRDGPass * FRDGBuilder::AddDispatchPass(FRDGEventName && Name,const ParameterStructType * ParameterStruct,ERDGPassFlags Flags,LaunchLambdaType && LaunchLambda)
```

AST · строки 326–363

```
332 Ветка препроцессора — #if !USE_NULL_RHI
333   Операция — using DispatchPassType = TRDGDispatchPass<ParameterStructType, LaunchLambdaType>;
334   Объявляет — const FShaderParametersMetadata* ParametersMetadata = ParameterStructType::FTypeInfo::GetStructMetadata();
336   Если (EnumHasAnyFlags(Flags, ERDGPassFlags::Raster))
338     Обновляет Flags операцией |= с ERDGPassFlags::SkipRenderPass
341   Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateAddPass(ParameterStruct, ParametersMetadata, Name, Flags))
343   Вызывает FlushAccessModeQueue()
345   Объявляет — const TCHAR* NameString = Name.GetTCHAR();
347   Объявляет — FRDGDispatchPass* Pass = Allocators.Root.AllocNoDestruct<DispatchPassType>( Forward<FRDGEventName&&>(Name), ParametersMetadata, ParameterStruct, OverridePassFlags(NameString, Flags), Forward<LaunchLambdaType&&>(LaunchLambda));
354   Вызывает IF_RDG_ENABLE_DEBUG(ClobberPassOutputs(Pass))
355   Вызывает Passes.Insert(Pass)
356   Вызывает DispatchPasses.Emplace(Pass)
357   Вызывает SetupParameterPass(Pass)
358   Возвращает Pass
359   Ветка препроцессора — #else
360     Вызывает checkNoEntry()
361     Возвращает nullptr
```

<a id="sym-1524060"></a>

## FRDGBuilder::SetPassWorkload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 365 · function

```
void FRDGBuilder::SetPassWorkload(FRDGPass * Pass,uint32 Workload)
```

Выполняет присваивание Pass->Workload из Workload. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–368

```
367 Записывает в Pass->Workload значение Workload
```

<a id="sym-1524061"></a>

## FRDGBuilder::SkipInitialAsyncComputeFence

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 370 · function

```
void FRDGBuilder::SkipInitialAsyncComputeFence()
```

Выполняет присваивание bInitialAsyncComputeFence из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–373

```
372 Записывает в bInitialAsyncComputeFence значение false
```

<a id="sym-1524062"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 375 · function

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags)
```

AST · строки 375–388

```
377 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateUploadBuffer(Buffer, InitialData, InitialDataSize))
379 Если (InitialDataSize > 0 && !EnumHasAnyFlags(InitialDataFlags, ERDGInitialDataFlags::NoCopy))
381   Объявляет — void* InitialDataCopy = Alloc(InitialDataSize, 16);
382   Вызывает FMemory::Memcpy(InitialDataCopy, InitialData, InitialDataSize)
383   Записывает в InitialData значение InitialDataCopy
386 Вызывает UploadedBuffers.Emplace(Buffer, InitialData, InitialDataSize)
387 Записывает в Buffer->bQueuedForUpload значение 1
```

<a id="sym-1524063"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 390 · function

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,const void * InitialData,uint64 InitialDataSize,FRDGBufferInitialDataFreeCallback && InitialDataFreeCallback)
```

AST · строки 390–401

```
392 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateUploadBuffer(Buffer, InitialData, InitialDataSize))
394 Если (InitialDataSize == 0)
396   Завершает вызов без значения
399 Вызывает UploadedBuffers.Emplace(Buffer, InitialData, InitialDataSize, MoveTemp(InitialDataFreeCallback))
400 Записывает в Buffer->bQueuedForUpload значение 1
```

<a id="sym-1524064"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 403 · function

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,FRDGBufferInitialDataFillCallback && InitialDataFillCallback)
```

AST · строки 403–409

```
405 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateUploadBuffer(Buffer, InitialDataFillCallback))
407 Вызывает UploadedBuffers.Emplace(Buffer, MoveTemp(InitialDataFillCallback))
408 Записывает в Buffer->bQueuedForUpload значение 1
```

<a id="sym-1524065"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 411 · function

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback)
```

AST · строки 411–417

```
413 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateUploadBuffer(Buffer, InitialDataCallback, InitialDataSizeCallback))
415 Вызывает UploadedBuffers.Emplace(Buffer, MoveTemp(InitialDataCallback), MoveTemp(InitialDataSizeCallback))
416 Записывает в Buffer->bQueuedForUpload значение 1
```

<a id="sym-1524066"></a>

## FRDGBuilder::QueueBufferUpload

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 419 · function

```
void FRDGBuilder::QueueBufferUpload(FRDGBufferRef Buffer,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback,FRDGBufferInitialDataFreeCallback && InitialDataFreeCallback)
```

AST · строки 419–425

```
421 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateUploadBuffer(Buffer, InitialDataCallback, InitialDataSizeCallback, InitialDataFreeCallback))
423 Вызывает UploadedBuffers.Emplace(Buffer, MoveTemp(InitialDataCallback), MoveTemp(InitialDataSizeCallback), MoveTemp(InitialDataFreeCallback))
424 Записывает в Buffer->bQueuedForUpload значение 1
```

<a id="sym-1524067"></a>

## FRDGBuilder::QueueCommitReservedBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 427 · function

```
void FRDGBuilder::QueueCommitReservedBuffer(FRDGBufferRef Buffer,uint64 CommitSizeInBytes)
```

AST · строки 427–439

```
429 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateCommitBuffer(Buffer, CommitSizeInBytes))
430 Если (!AsyncSetupQueue.bEnabled)
432   Записывает в Buffer->PendingCommitSize значение CommitSizeInBytes
434 Иначе
436   Вызывает AsyncSetupQueue.Push(FAsyncSetupOp::ReservedBufferCommit(Buffer, CommitSizeInBytes))
438 Вызывает Buffer->PooledBuffer->SetCommittedSize(CommitSizeInBytes)
```

<a id="sym-1524068"></a>

## FRDGBuilder::QueueTextureExtraction

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 441 · function

```
void FRDGBuilder::QueueTextureExtraction(FRDGTextureRef Texture,TRefCountPtr<IPooledRenderTarget> * OutTexturePtr,ERHIAccess AccessFinal,ERDGResourceExtractionFlags Flags)
```

AST · строки 441–445

```
443 Вызывает QueueTextureExtraction(Texture, OutTexturePtr, Flags)
444 Вызывает SetTextureAccessFinal(Texture, AccessFinal)
```

<a id="sym-1524069"></a>

## FRDGBuilder::QueueTextureExtraction

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 447 · function

```
void FRDGBuilder::QueueTextureExtraction(FRDGTextureRef Texture,TRefCountPtr<IPooledRenderTarget> * OutTexturePtr,ERDGResourceExtractionFlags Flags)
```

AST · строки 447–475

```
449 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExtractTexture(Texture, OutTexturePtr))
451 Записывает в *OutTexturePtr значение nullptr
453 Объявляет — const bool bWasExtracted = Texture->bExtracted;
455 Записывает в Texture->bExtracted значение true
457 Если (EnumHasAnyFlags(Flags, ERDGResourceExtractionFlags::AllowTransient))
459   Если (Texture->TransientExtractionHint != FRDGTexture::ETransientExtractionHint::Disable)
461     Записывает в Texture->TransientExtractionHint значение FRDGTexture::ETransientExtractionHint::Enable
464 Иначе
466   Записывает в Texture->TransientExtractionHint значение FRDGTexture::ETransientExtractionHint::Disable
469 Вызывает ExtractedTextures.Emplace(Texture, OutTexturePtr)
471 Если (!bWasExtracted)
473   Вызывает AsyncSetupQueue.Push(FAsyncSetupOp::CullRootTexture(Texture))
```

<a id="sym-1524070"></a>

## FRDGBuilder::QueueBufferExtraction

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 477 · function

```
void FRDGBuilder::QueueBufferExtraction(FRDGBufferRef Buffer,TRefCountPtr<FRDGPooledBuffer> * OutBufferPtr)
```

AST · строки 477–493

```
479 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateExtractBuffer(Buffer, OutBufferPtr))
481 Записывает в *OutBufferPtr значение nullptr
483 Объявляет — const bool bWasExtracted = Buffer->bExtracted;
485 Записывает в Buffer->bExtracted значение true
486 Записывает в Buffer->bForceNonTransient значение true
487 Вызывает ExtractedBuffers.Emplace(Buffer, OutBufferPtr)
489 Если (!bWasExtracted)
491   Вызывает AsyncSetupQueue.Push(FAsyncSetupOp::CullRootBuffer(Buffer))
```

<a id="sym-1524071"></a>

## FRDGBuilder::QueueBufferExtraction

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 495 · function

```
void FRDGBuilder::QueueBufferExtraction(FRDGBufferRef Buffer,TRefCountPtr<FRDGPooledBuffer> * OutBufferPtr,ERHIAccess AccessFinal)
```

AST · строки 495–499

```
497 Вызывает QueueBufferExtraction(Buffer, OutBufferPtr)
498 Вызывает SetBufferAccessFinal(Buffer, AccessFinal)
```

<a id="sym-1524072"></a>

## FRDGBuilder::AddDispatchHint

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 501 · function

```
void FRDGBuilder::AddDispatchHint()
```

AST · строки 501–511

```
503 Если (IsImmediateMode())
505   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
507 Иначе
507   Если (Passes.Num() > 0)
509     Записывает в Passes[Passes.Last()]->bDispatchAfterExecute значение 1
```

<a id="sym-1524073"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 514 · function

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambdaType && TaskLambda,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 514–517

```
516 Возвращает AddSetupTask(MoveTemp(TaskLambda), nullptr, TArray<UE::Tasks::FTask>{}, UE::Tasks::ETaskPriority::Normal, bCondition, WaitPoint)
```

<a id="sym-1524074"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 520 · function

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambdaType && TaskLambda,UE::Tasks::ETaskPriority Priority,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 520–523

```
522 Возвращает AddSetupTask(MoveTemp(TaskLambda), nullptr, TArray<UE::Tasks::FTask>{}, Priority, bCondition, WaitPoint)
```

<a id="sym-1524075"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 526 · function

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambdaType && TaskLambda,UE::Tasks::FPipe * Pipe,UE::Tasks::ETaskPriority Priority,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 526–534

```
533 Возвращает AddSetupTask(MoveTemp(TaskLambda), Pipe, TArray<UE::Tasks::FTask>{}, Priority, bCondition)
```

<a id="sym-1524076"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 537 · function

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambdaType && TaskLambda,PrerequisitesCollectionType && Prerequisites,UE::Tasks::ETaskPriority Priority,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 537–545

```
544 Возвращает AddSetupTask(MoveTemp(TaskLambda), nullptr, Forward<PrerequisitesCollectionType&&>(Prerequisites), Priority, bCondition)
```

<a id="sym-1524077"></a>

## UE::RDG::IsCompleted

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 550 · function

```
bool UE::RDG::IsCompleted(const TaskCollectionType & Tasks)
```

AST · строки 550–560

```
552 Перебор — for (const UE::Tasks::FTask& Task : Tasks)
554   Если (!Task.IsCompleted())
556     Возвращает false
559 Возвращает true
```

<a id="sym-1524078"></a>

## UE::RDG::IsCompleted

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 563 · function

```
bool UE::RDG::IsCompleted(const TaskType & Task)
```

Возвращает результат Task.IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает Task.IsCompleted()
```

<a id="sym-1524079"></a>

## UE::RDG::Wait

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 569 · function

```
void UE::RDG::Wait(const TaskCollectionType & Tasks)
```

AST · строки 569–575

```
571 Если (!Tasks.IsEmpty())
573   Вызывает UE::Tasks::Wait(Tasks)
```

<a id="sym-1524080"></a>

## UE::RDG::Wait

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 578 · function

```
void UE::RDG::Wait(const TaskType & Task)
```

Передаёт управление Task.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает Task.Wait()
```

<a id="sym-1524081"></a>

## FRDGBuilder::AddSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 585 · function

```
UE::Tasks::FTask FRDGBuilder::AddSetupTask(TaskLambdaType && TaskLambda,UE::Tasks::FPipe * Pipe,PrerequisitesCollectionType && Prerequisites,UE::Tasks::ETaskPriority Priority,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 585–629

```
593 Объявляет — UE::Tasks::FTask Task;
595 Если (!bCondition || IsImmediateMode())
597   Вызывает UE::RDG::Wait(Prerequisites)
600 Объявляет — auto OuterLambda = [TaskLambda = MoveTemp(TaskLambda)]() mutable { FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); TaskLambda(); };
606 Объявляет — const UE::Tasks::EExtendedTaskPriority ExtendedTaskPriority = ParallelSetup.bEnabled ? UE::Tasks::EExtendedTaskPriority::None : UE::Tasks::EExtendedTaskPriority::Inline;
608 Объявляет — const bool bParallelEnabled = bCompiling ? bParallelCompileEnabled : ParallelSetup.bEnabled;
610 Если (!bCondition || (!bParallelEnabled && UE::RDG::IsCompleted(Prerequisites)))
612   Вызывает OuterLambda()
614 Иначе
614   Если (Pipe)
616     Записывает в Task значение Pipe->Launch(TEXT("FRDGBuilder::AddSetupTask"), MoveTemp(OuterLambda), Forward<PrerequisitesCollectionType&&>(Prerequisites), ParallelSetup.GetTaskPriority(Priority), ExtendedTaskPriority)
618   Иначе
620     Записывает в Task значение UE::Tasks::Launch(TEXT("FRDGBuilder::AddSetupTask"), MoveTemp(OuterLambda), Forward<PrerequisitesCollectionType&&>(Prerequisites), ParallelSetup.GetTaskPriority(Priority), ExtendedTaskPriority)
623 Если (Task.IsValid())
625   Вызывает ParallelSetup.Tasks[(int32)WaitPoint].Emplace(Task)
628 Возвращает Task
```

<a id="sym-1524082"></a>

## FRDGBuilder::AddSetupTask::__anon6b9e6e880102

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 601 · function

```
FRDGBuilder::AddSetupTask::__anon6b9e6e880102()
```

Лямбда AST · строки 601–604

```
600 Захват лямбды — [TaskLambda = MoveTemp(TaskLambda)]
602 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
603 Вызывает TaskLambda()
```

<a id="sym-1524083"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 632 · function

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambdaType && TaskLambda,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 632–635

```
634 Возвращает AddCommandListSetupTask(MoveTemp(TaskLambda), nullptr, TArray<UE::Tasks::FTask>{}, UE::Tasks::ETaskPriority::Normal, bCondition, WaitPoint)
```

<a id="sym-1524084"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 638 · function

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambdaType && TaskLambda,UE::Tasks::ETaskPriority TaskPriority,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 638–641

```
640 Возвращает AddCommandListSetupTask(MoveTemp(TaskLambda), nullptr, TArray<UE::Tasks::FTask>{}, TaskPriority, bCondition, WaitPoint)
```

<a id="sym-1524085"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 644 · function

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambdaType && TaskLambda,UE::Tasks::FPipe * Pipe,UE::Tasks::ETaskPriority Priority,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 644–652

```
651 Возвращает AddCommandListSetupTask(MoveTemp(TaskLambda), Pipe, TArray<UE::Tasks::FTask>{}, Priority, bCondition, WaitPoint)
```

<a id="sym-1524086"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 655 · function

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambdaType && TaskLambda,PrerequisitesCollectionType && Prerequisites,UE::Tasks::ETaskPriority Priority,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 655–663

```
662 Возвращает AddCommandListSetupTask(MoveTemp(TaskLambda), nullptr, Forward<PrerequisitesCollectionType&&>(Prerequisites), Priority, bCondition, WaitPoint)
```

<a id="sym-1524087"></a>

## FRDGBuilder::AddCommandListSetupTask

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 666 · function

```
UE::Tasks::FTask FRDGBuilder::AddCommandListSetupTask(TaskLambdaType && TaskLambda,UE::Tasks::FPipe * Pipe,PrerequisitesCollectionType && Prerequisites,UE::Tasks::ETaskPriority Priority,bool bCondition,ERDGSetupTaskWaitPoint WaitPoint)
```

AST · строки 666–733

```
674 Объявляет — UE::Tasks::FTask Task;
676 Если (!bCondition || IsImmediateMode())
678   Вызывает UE::RDG::Wait(Prerequisites)
681 Объявляет — const bool bParallelEnabled = bCompiling ? bParallelCompileEnabled : ParallelSetup.bEnabled;
684 Объявляет — const bool bAllocateCommandListForTask = bCondition && (bParallelEnabled || !UE::RDG::IsCompleted(Prerequisites));
686 Объявляет — FRHICommandList* RHICmdListTask = &RHICmdList;
688 Если (bAllocateCommandListForTask)
690   Вызывает SCOPED_NAMED_EVENT(CreateCommandList, FColor::Emerald)
691   Записывает в RHICmdListTask значение new FRHICommandList(RHICmdList.GetGPUMask())
692   Вызывает RHICmdList.QueueAsyncCommandListSubmit(RHICmdListTask)
695 Объявляет — auto OuterLambda = [this, TaskLambda = MoveTemp(TaskLambda), RHICmdListTask, bAllocateCommandListForTask]() mutable { FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); if (bAllocateCommandListForTask) { RHICmdListTask->SwitchPipeline(ERHIPipeline::Graphics); } TaskLambda(*RHICmdListTask); if (bAllocateCommandListForTask) { RHICmdListTask->FinishRecording(); } };
712 Объявляет — const UE::Tasks::EExtendedTaskPriority ExtendedTaskPriority = bCondition ? UE::Tasks::EExtendedTaskPriority::None : UE::Tasks::EExtendedTaskPriority::Inline;
714 Если (!bAllocateCommandListForTask)
716   Вызывает OuterLambda()
718 Иначе
718   Если (Pipe)
720     Записывает в Task значение Pipe->Launch(TEXT("FRDGBuilder::AddCommandListSetupTask"), MoveTemp(OuterLambda), Forward<PrerequisitesCollectionType&&>(Prerequisites), ParallelSetup.GetTaskPriority(Priority), ExtendedTaskPriority)
722   Иначе
724     Записывает в Task значение UE::Tasks::Launch(TEXT("FRDGBuilder::AddCommandListSetupTask"), MoveTemp(OuterLambda), Forward<PrerequisitesCollectionType&&>(Prerequisites), ParallelSetup.GetTaskPriority(Priority), ExtendedTaskPriority)
727 Если (Task.IsValid())
729   Вызывает ParallelSetup.Tasks[(int32)WaitPoint].Emplace(Task)
732 Возвращает Task
```

<a id="sym-1524088"></a>

## FRDGBuilder::AddCommandListSetupTask::__anon6b9e6e880202

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 696 · function

```
FRDGBuilder::AddCommandListSetupTask::__anon6b9e6e880202()
```

Лямбда AST · строки 696–710

```
695 Захват лямбды — [this, TaskLambda = MoveTemp(TaskLambda), RHICmdListTask, bAllocateCommandListForTask]
697 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
699 Если (bAllocateCommandListForTask)
701   Вызывает RHICmdListTask->SwitchPipeline(ERHIPipeline::Graphics)
704 Вызывает TaskLambda(*RHICmdListTask)
706 Если (bAllocateCommandListForTask)
708   Вызывает RHICmdListTask->FinishRecording()
```

<a id="sym-1524089"></a>

## FRDGBuilder::GetPooledTexture

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 735 · function

```
const TRefCountPtr<IPooledRenderTarget> & FRDGBuilder::GetPooledTexture(FRDGTextureRef Texture) const
```

Границы Ctags · строки 735–739

```
737 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateGetPooledTexture(Texture))
738 Возвращает Texture->Allocation
```

<a id="sym-1524090"></a>

## FRDGBuilder::GetPooledBuffer

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 741 · function

```
const TRefCountPtr<FRDGPooledBuffer> & FRDGBuilder::GetPooledBuffer(FRDGBufferRef Buffer) const
```

Границы Ctags · строки 741–745

```
743 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateGetPooledBuffer(Buffer))
744 Возвращает Buffer->Allocation
```

<a id="sym-1524091"></a>

## FRDGBuilder::SetTextureAccessFinal

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 747 · function

```
void FRDGBuilder::SetTextureAccessFinal(FRDGTextureRef Texture,ERHIAccess AccessFinal)
```

AST · строки 747–751

```
749 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateSetAccessFinal(Texture, AccessFinal))
750 Записывает в Texture->EpilogueAccess значение AccessFinal
```

<a id="sym-1524092"></a>

## FRDGBuilder::SetBufferAccessFinal

Source/Runtime/RenderCore/Public/RenderGraphBuilder.inl, строка 753 · function

```
void FRDGBuilder::SetBufferAccessFinal(FRDGBufferRef Buffer,ERHIAccess AccessFinal)
```

AST · строки 753–757

```
755 Вызывает IF_RDG_ENABLE_DEBUG(UserValidation.ValidateSetAccessFinal(Buffer, AccessFinal))
756 Записывает в Buffer->EpilogueAccess значение AccessFinal
```

<a id="sym-1524093"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 126 · prototype

```
ENUM_CLASS_FLAGS(ERDGBuilderFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1524094"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 161 · prototype

```
ENUM_CLASS_FLAGS(ERDGPassFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1524095"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 183 · prototype

```
ENUM_CLASS_FLAGS(ERDGBufferFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1524096"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 208 · prototype

```
ENUM_CLASS_FLAGS(ERDGTextureFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1524097"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 229 · prototype

```
ENUM_CLASS_FLAGS(ERDGUnorderedAccessViewFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1524098"></a>

## GetParentType

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 249 · function

```
ERDGViewableResourceType GetParentType(ERDGViewType ViewType)
```

AST · строки 249–262

```
251 Выбор ветви — switch (ViewType)
253   Ветка ERDGViewType::TextureUAV
254   Ветка ERDGViewType::TextureSRV
255     Возвращает ERDGViewableResourceType::Texture
256   Ветка ERDGViewType::BufferUAV
257   Ветка ERDGViewType::BufferSRV
258     Возвращает ERDGViewableResourceType::Buffer
260 Вызывает checkNoEntry()
261 Возвращает ERDGViewableResourceType::MAX
```

<a id="sym-1524099"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 273 · prototype

```
ENUM_CLASS_FLAGS(ERDGResourceExtractionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1524100"></a>

## GetViewableResourceType

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 304 · function

```
ERDGViewableResourceType GetViewableResourceType(ERDGViewType ViewType)
```

AST · строки 304–318

```
306 Выбор ветви — switch (ViewType)
308   Ветка ERDGViewType::TextureUAV
309   Ветка ERDGViewType::TextureSRV
310     Возвращает ERDGViewableResourceType::Texture
311   Ветка ERDGViewType::BufferUAV
312   Ветка ERDGViewType::BufferSRV
313     Возвращает ERDGViewableResourceType::Buffer
314   Ветка default
315     Вызывает checkNoEntry()
316     Возвращает ERDGViewableResourceType::MAX
```

<a id="sym-1524101"></a>

## GetResourceTransitionPlaneForMetadataAccess

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 323 · function

```
int32 GetResourceTransitionPlaneForMetadataAccess(ERDGTextureMetaDataAccess Metadata)
```

AST · строки 323–336

```
325 Выбор ветви — switch (Metadata)
327   Ветка ERDGTextureMetaDataAccess::CompressedSurface
328   Ветка ERDGTextureMetaDataAccess::HTile
329   Ветка ERDGTextureMetaDataAccess::Depth
330     Возвращает FRHITransitionInfo::kDepthPlaneSlice
331   Ветка ERDGTextureMetaDataAccess::Stencil
332     Возвращает FRHITransitionInfo::kStencilPlaneSlice
333   Ветка default
334     Возвращает 0
```

<a id="sym-1524102"></a>

## TRDGHandle::TRDGHandle

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 352 · prototype

```
TRDGHandle::TRDGHandle()
```

Явное объявление · строки 352–352

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524103"></a>

## TRDGHandle::TRDGHandle

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 354 · function

```
TRDGHandle::TRDGHandle(uint32 InIndex)
```

AST · строки 354–358

```
356 Вызывает check(InIndex >= 0 && InIndex <= kNullIndex)
357 Записывает в Index значение (IndexType)InIndex
```

<a id="sym-1524104"></a>

## TRDGHandle::GetIndex

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 360 · function

```
IndexType TRDGHandle::GetIndex() const
```

AST · строки 360–360

```
360 Вызывает check(IsValid())
360 Возвращает Index
```

<a id="sym-1524105"></a>

## TRDGHandle::GetIndexUnchecked

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 361 · function

```
IndexType TRDGHandle::GetIndexUnchecked() const
```

AST · строки 361–361

```
361 Возвращает Index
```

<a id="sym-1524106"></a>

## TRDGHandle::IsNull

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 362 · function

```
bool TRDGHandle::IsNull() const
```

Результат определяет оператор == для левого операнда Index и правого операнда kNullIndex.

AST · строки 362–362

```
362 Возвращает Index == kNullIndex
```

<a id="sym-1524107"></a>

## TRDGHandle::IsValid

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 363 · function

```
bool TRDGHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда kNullIndex.

AST · строки 363–363

```
363 Возвращает Index != kNullIndex
```

<a id="sym-1524108"></a>

## TRDGHandle::operator ==

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 364 · function

```
bool TRDGHandle::operator ==(TRDGHandle Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 364–364

```
364 Возвращает Index == Other.Index
```

<a id="sym-1524109"></a>

## TRDGHandle::operator !=

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 365 · function

```
bool TRDGHandle::operator !=(TRDGHandle Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 365–365

```
365 Возвращает Index != Other.Index
```

<a id="sym-1524110"></a>

## TRDGHandle::operator <=

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 366 · function

```
bool TRDGHandle::operator <=(TRDGHandle Other) const
```

AST · строки 366–366

```
366 Вызывает check(IsValid() && Other.IsValid())
366 Возвращает Index <= Other.Index
```

<a id="sym-1524111"></a>

## TRDGHandle::operator >=

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 367 · function

```
bool TRDGHandle::operator >=(TRDGHandle Other) const
```

AST · строки 367–367

```
367 Вызывает check(IsValid() && Other.IsValid())
367 Возвращает Index >= Other.Index
```

<a id="sym-1524112"></a>

## TRDGHandle::operator <

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 368 · function

```
bool TRDGHandle::operator <(TRDGHandle Other) const
```

AST · строки 368–368

```
368 Вызывает check(IsValid() && Other.IsValid())
368 Возвращает Index < Other.Index
```

<a id="sym-1524113"></a>

## TRDGHandle::operator >

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 369 · function

```
bool TRDGHandle::operator >(TRDGHandle Other) const
```

AST · строки 369–369

```
369 Вызывает check(IsValid() && Other.IsValid())
369 Возвращает Index > Other.Index
```

<a id="sym-1524114"></a>

## TRDGHandle::operator +=

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 371 · function

```
TRDGHandle & TRDGHandle::operator +=(int32 Increment)
```

Границы Ctags · строки 371–376

```
373 Вызывает check(int64(Index + Increment) <= int64(kNullIndex))
374 Обновляет Index операцией += с (IndexType)Increment
375 Возвращает *this
```

<a id="sym-1524115"></a>

## TRDGHandle::operator -=

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 378 · function

```
TRDGHandle & TRDGHandle::operator -=(int32 Decrement)
```

Границы Ctags · строки 378–383

```
380 Вызывает check(int64(Index - Decrement) > 0)
381 Обновляет Index операцией -= с (IndexType)Decrement
382 Возвращает *this
```

<a id="sym-1524116"></a>

## TRDGHandle::operator -

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 385 · function

```
TRDGHandle TRDGHandle::operator -(int32 Subtract) const
```

AST · строки 385–390

```
387 Объявляет — TRDGHandle Handle = *this;
388 Обновляет Handle операцией -= с Subtract
389 Возвращает Handle
```

<a id="sym-1524117"></a>

## TRDGHandle::operator +

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 392 · function

```
TRDGHandle TRDGHandle::operator +(int32 Add) const
```

AST · строки 392–397

```
394 Объявляет — TRDGHandle Handle = *this;
395 Обновляет Handle операцией += с Add
396 Возвращает Handle
```

<a id="sym-1524118"></a>

## TRDGHandle::operator ++

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 399 · function

```
TRDGHandle & TRDGHandle::operator ++()
```

Границы Ctags · строки 399–404

```
401 Вызывает check(IsValid())
402 Операция — ++Index
403 Возвращает *this
```

<a id="sym-1524119"></a>

## TRDGHandle::operator --

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 406 · function

```
TRDGHandle & TRDGHandle::operator --()
```

Границы Ctags · строки 406–411

```
408 Вызывает check(IsValid())
409 Операция — --Index
410 Возвращает *this
```

<a id="sym-1524120"></a>

## TRDGHandle::Min

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 414 · function

```
TRDGHandle TRDGHandle::Min(TRDGHandle A,TRDGHandle B)
```

AST · строки 414–418

```
417 Возвращает A.Index < B.Index ? A : B
```

<a id="sym-1524121"></a>

## TRDGHandle::Max

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 421 · function

```
TRDGHandle TRDGHandle::Max(TRDGHandle A,TRDGHandle B)
```

AST · строки 421–425

```
424 Возвращает (IndexType)(A.Index + 1) > (IndexType)(B.Index + 1) ? A : B
```

<a id="sym-1524122"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 431 · function

```
uint32 GetTypeHash(TRDGHandle Handle)
```

Возвращает результат Handle.GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает Handle.GetIndex()
```

<a id="sym-1524123"></a>

## TRDGHandleRegistry::TRDGHandleRegistry

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 454 · prototype

```
TRDGHandleRegistry::TRDGHandleRegistry()
```

Явное объявление · строки 454–454

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524124"></a>

## TRDGHandleRegistry::TRDGHandleRegistry

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 455 · prototype

```
TRDGHandleRegistry::TRDGHandleRegistry(const TRDGHandleRegistry &)
```

Явное объявление · строки 455–455

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1524125"></a>

## TRDGHandleRegistry::TRDGHandleRegistry

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 456 · prototype

```
TRDGHandleRegistry::TRDGHandleRegistry(TRDGHandleRegistry &&)
```

Явное объявление · строки 456–456

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524126"></a>

## TRDGHandleRegistry::operator =

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 457 · prototype

```
TRDGHandleRegistry & TRDGHandleRegistry::operator =(TRDGHandleRegistry &&)
```

Явное объявление · строки 457–457

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1524127"></a>

## TRDGHandleRegistry::operator =

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 458 · prototype

```
TRDGHandleRegistry & TRDGHandleRegistry::operator =(const TRDGHandleRegistry &)
```

Явное объявление · строки 458–458

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1524128"></a>

## TRDGHandleRegistry::~TRDGHandleRegistry

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 460 · function

```
TRDGHandleRegistry::~TRDGHandleRegistry()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает Clear()
```

<a id="sym-1524129"></a>

## TRDGHandleRegistry::Insert

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 465 · function

```
void TRDGHandleRegistry::Insert(ObjectType * Object)
```

AST · строки 465–469

```
467 Вызывает Array.Emplace(Object)
468 Записывает в Object->Handle значение Last()
```

<a id="sym-1524130"></a>

## TRDGHandleRegistry::Allocate

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 472 · function

```
DerivedType * TRDGHandleRegistry::Allocate(FRDGAllocator & Allocator,TArgs &&...Args)
```

AST · строки 472–486

```
474 Операция — static_assert(TIsDerivedFrom<DerivedType, ObjectType>::Value, "You must specify a type that derives from ObjectType");
475 Объявляет — DerivedType* Object;
476 Если (DestructPolicy == ERDGHandleRegistryDestructPolicy::Allocator)
478   Записывает в Object значение Allocator.Alloc<DerivedType>(Forward<TArgs>(Args)...)
480 Иначе
482   Записывает в Object значение Allocator.AllocNoDestruct<DerivedType>(Forward<TArgs>(Args)...)
484 Вызывает Insert(Object)
485 Возвращает Object
```

<a id="sym-1524131"></a>

## TRDGHandleRegistry::Clear

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 488 · function

```
void TRDGHandleRegistry::Clear()
```

AST · строки 488–498

```
490 Если (DestructPolicy == ERDGHandleRegistryDestructPolicy::Registry)
492   Цикл — for (int32 Index = Array.Num() - 1; Index >= 0; --Index)
494     Вызывает Array[Index]->~ObjectType()
497 Вызывает Array.Empty()
```

<a id="sym-1524132"></a>

## TRDGHandleRegistry::Enumerate

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 501 · function

```
void TRDGHandleRegistry::Enumerate(FunctionType Function)
```

AST · строки 501–507

```
503 Перебор — for (ObjectType* Object : Array)
505   Вызывает Function(Object)
```

<a id="sym-1524133"></a>

## TRDGHandleRegistry::Enumerate

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 510 · function

```
void TRDGHandleRegistry::Enumerate(FunctionType Function) const
```

AST · строки 510–516

```
512 Перебор — for (const ObjectType* Object : Array)
514   Вызывает Function(Object)
```

<a id="sym-1524134"></a>

## TRDGHandleRegistry::Get

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 518 · function

```
const ObjectType * TRDGHandleRegistry::Get(HandleType Handle) const
```

AST · строки 518–521

```
520 Возвращает Array[Handle.GetIndex()]
```

<a id="sym-1524135"></a>

## TRDGHandleRegistry::Get

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 523 · function

```
ObjectType * TRDGHandleRegistry::Get(HandleType Handle)
```

AST · строки 523–526

```
525 Возвращает Array[Handle.GetIndex()]
```

<a id="sym-1524136"></a>

## TRDGHandleRegistry::operator [] 

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 528 · function

```
const ObjectType * TRDGHandleRegistry::operator [] (HandleType Handle) const
```

Возвращает результат Get с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает Get(Handle)
```

<a id="sym-1524137"></a>

## TRDGHandleRegistry::operator [] 

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 533 · function

```
ObjectType * TRDGHandleRegistry::operator [] (HandleType Handle)
```

Возвращает результат Get с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает Get(Handle)
```

<a id="sym-1524138"></a>

## TRDGHandleRegistry::Begin

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 538 · function

```
HandleType TRDGHandleRegistry::Begin() const
```

Возвращает результат HandleType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает HandleType(0)
```

<a id="sym-1524139"></a>

## TRDGHandleRegistry::End

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 543 · function

```
HandleType TRDGHandleRegistry::End() const
```

AST · строки 543–546

```
545 Возвращает HandleType(Array.Num())
```

<a id="sym-1524140"></a>

## TRDGHandleRegistry::Last

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 548 · function

```
HandleType TRDGHandleRegistry::Last() const
```

AST · строки 548–551

```
550 Возвращает HandleType(Array.Num() - 1)
```

<a id="sym-1524141"></a>

## TRDGHandleRegistry::Num

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 553 · function

```
int32 TRDGHandleRegistry::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает Array.Num()
```

<a id="sym-1524142"></a>

## TRDGHandleBitArray::operator []

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 570 · function

```
FBitReference TRDGHandleBitArray::operator [](HandleType Handle)
```

AST · строки 570–573

```
572 Возвращает Base::operator[](Handle.GetIndex())
```

<a id="sym-1524143"></a>

## TRDGHandleBitArray::operator []

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 575 · function

```
const FConstBitReference TRDGHandleBitArray::operator [](HandleType Handle) const
```

AST · строки 575–578

```
577 Возвращает Base::operator[](Handle.GetIndex())
```

<a id="sym-1524144"></a>

## TRDGHandleUniqueFilter::TRDGHandleUniqueFilter

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 590 · prototype

```
TRDGHandleUniqueFilter::TRDGHandleUniqueFilter()
```

Явное объявление · строки 590–590

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524145"></a>

## TRDGHandleUniqueFilter::TRDGHandleUniqueFilter

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 592 · function

```
TRDGHandleUniqueFilter::TRDGHandleUniqueFilter(HandleType InHandle)
```

Передаёт управление AddHandle с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 592–595

```
594 Вызывает AddHandle(InHandle)
```

<a id="sym-1524146"></a>

## TRDGHandleUniqueFilter::Reset

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 597 · function

```
void TRDGHandleUniqueFilter::Reset()
```

Выполняет присваивание Handle из HandleType::Null. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 597–600

```
599 Записывает в Handle значение HandleType::Null
```

<a id="sym-1524147"></a>

## TRDGHandleUniqueFilter::AddHandle

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 602 · function

```
void TRDGHandleUniqueFilter::AddHandle(HandleType InHandle)
```

AST · строки 602–610

```
604 Вызывает checkf(InHandle != NotUniqueHandle, TEXT("Overflowed TRDGHandleUniqueFilter"))
606 Если (Handle != InHandle && InHandle.IsValid())
608   Записывает в Handle значение Handle.IsNull() ? InHandle : NotUniqueHandle
```

<a id="sym-1524148"></a>

## TRDGHandleUniqueFilter::GetUniqueHandle

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 612 · function

```
HandleType TRDGHandleUniqueFilter::GetUniqueHandle() const
```

AST · строки 612–615

```
614 Возвращает Handle != NotUniqueHandle ? Handle : HandleType::Null
```

<a id="sym-1524149"></a>

## FRDGTextureDesc::Create2D

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 630 · function

```
FRDGTextureDesc FRDGTextureDesc::Create2D(FIntPoint Size,EPixelFormat Format,FClearValueBinding ClearValue,ETextureCreateFlags Flags,uint8 NumMips=1,uint8 NumSamples=1,uint32 ExtData=0)
```

AST · строки 630–643

```
640 Объявляет — const uint16 Depth = 1;
641 Объявляет — const uint16 ArraySize = 1;
642 Возвращает FRDGTextureDesc(ETextureDimension::Texture2D, Flags, Format, ClearValue, { Size.X, Size.Y }, Depth, ArraySize, NumMips, NumSamples, ExtData)
```

<a id="sym-1524150"></a>

## FRDGTextureDesc::Create2DArray

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 645 · function

```
FRDGTextureDesc FRDGTextureDesc::Create2DArray(FIntPoint Size,EPixelFormat Format,FClearValueBinding ClearValue,ETextureCreateFlags Flags,uint16 ArraySize,uint8 NumMips=1,uint8 NumSamples=1,uint32 ExtData=0)
```

AST · строки 645–658

```
656 Объявляет — const uint16 Depth = 1;
657 Возвращает FRDGTextureDesc(ETextureDimension::Texture2DArray, Flags, Format, ClearValue, { Size.X, Size.Y }, Depth, ArraySize, NumMips, NumSamples, ExtData)
```

<a id="sym-1524151"></a>

## FRDGTextureDesc::Create3D

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 660 · function

```
FRDGTextureDesc FRDGTextureDesc::Create3D(FIntVector Size,EPixelFormat Format,FClearValueBinding ClearValue,ETextureCreateFlags Flags,uint8 NumMips=1,uint32 ExtData=0)
```

AST · строки 660–675

```
669 Объявляет — const uint16 ArraySize = 1;
670 Объявляет — const uint8 LocalNumSamples = 1;
672 Вызывает checkf(Size.Z <= TNumericLimits<decltype(FRDGTextureDesc::Depth)>::Max(), TEXT("Depth parameter (Size.Z) exceeds valid range"))
674 Возвращает FRDGTextureDesc(ETextureDimension::Texture3D, Flags, Format, ClearValue, { Size.X, Size.Y }, (uint16)Size.Z, ArraySize, NumMips, LocalNumSamples, ExtData)
```

<a id="sym-1524152"></a>

## FRDGTextureDesc::CreateCube

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 677 · function

```
FRDGTextureDesc FRDGTextureDesc::CreateCube(uint32 Size,EPixelFormat Format,FClearValueBinding ClearValue,ETextureCreateFlags Flags,uint8 NumMips=1,uint8 NumSamples=1,uint32 ExtData=0)
```

AST · строки 677–692

```
687 Вызывает checkf(Size <= (uint32)TNumericLimits<int32>::Max(), TEXT("Size parameter exceeds valid range"))
689 Объявляет — const uint16 Depth = 1;
690 Объявляет — const uint16 ArraySize = 1;
691 Возвращает FRDGTextureDesc(ETextureDimension::TextureCube, Flags, Format, ClearValue, { (int32)Size, (int32)Size }, Depth, ArraySize, NumMips, NumSamples, ExtData)
```

<a id="sym-1524153"></a>

## FRDGTextureDesc::CreateCubeArray

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 694 · function

```
FRDGTextureDesc FRDGTextureDesc::CreateCubeArray(uint32 Size,EPixelFormat Format,FClearValueBinding ClearValue,ETextureCreateFlags Flags,uint16 ArraySize,uint8 NumMips=1,uint8 NumSamples=1,uint32 ExtData=0)
```

AST · строки 694–709

```
705 Вызывает checkf(Size <= (uint32)TNumericLimits<int32>::Max(), TEXT("Size parameter exceeds valid range"))
707 Объявляет — const uint16 Depth = 1;
708 Возвращает FRDGTextureDesc(ETextureDimension::TextureCubeArray, Flags, Format, ClearValue, { (int32)Size, (int32)Size }, Depth, ArraySize, NumMips, NumSamples, ExtData)
```

<a id="sym-1524154"></a>

## FRDGTextureDesc::CreateRenderTargetTextureDesc

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 711 · function

```
FRDGTextureDesc FRDGTextureDesc::CreateRenderTargetTextureDesc(FIntPoint Size,EPixelFormat Format,FClearValueBinding ClearValue,ETextureCreateFlags Flags,const bool bRequireMultiView,uint16 MobileMultiViewRenderTargetNumLayers=2)
```

AST · строки 711–724

```
718 Если (bRequireMultiView)
720   Возвращает FRDGTextureDesc::Create2DArray(Size, Format, ClearValue, Flags, MobileMultiViewRenderTargetNumLayers)
723 Возвращает FRDGTextureDesc::Create2D(Size, Format, ClearValue, Flags)
```

<a id="sym-1524155"></a>

## FRDGTextureDesc::FRDGTextureDesc

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 726 · prototype

```
FRDGTextureDesc::FRDGTextureDesc()
```

Явное объявление · строки 726–726

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524156"></a>

## FRDGTextureDesc::FRDGTextureDesc

Source/Runtime/RenderCore/Public/RenderGraphDefinitions.h, строка 727 · function

```
FRDGTextureDesc::FRDGTextureDesc(ETextureDimension InDimension,ETextureCreateFlags InFlags,EPixelFormat InFormat,FClearValueBinding InClearValue,FIntPoint InExtent,uint16 InDepth,uint16 InArraySize,uint8 InNumMips,uint8 InNumSamples,uint32 InExtData)
```

AST · строки 727–741

```
739 Инициализирует — : FRHITextureDesc(InDimension, InFlags, InFormat, InClearValue, InExtent, InDepth, InArraySize, InNumMips, InNumSamples, InExtData)
740 Пустое тело функции.
```

<a id="sym-1524157"></a>

## FRDGEventName::FRDGEventName

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 51 · prototype

```
FRDGEventName::FRDGEventName()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524158"></a>

## FRDGEventName::FRDGEventName

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 54 · prototype

```
FRDGEventName::FRDGEventName(const TCHAR * EventFormat,...)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520542)

Комментарий исходника

```
Constructors require a string that matches the RDG builder lifetime, as copies are not made in all configurations.
```

<a id="sym-1524159"></a>

## FRDGEventName::FRDGEventName

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 55 · prototype

```
FRDGEventName::FRDGEventName(int32 NonVariadic,const TCHAR * EventName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520541)

<a id="sym-1524160"></a>

## FRDGEventName::FRDGEventName

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 57 · prototype

```
FRDGEventName::FRDGEventName(const FRDGEventName & Other)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524161"></a>

## FRDGEventName::operator =

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 58 · prototype

```
FRDGEventName & FRDGEventName::operator =(const FRDGEventName & Other)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1524162"></a>

## FRDGEventName::GetTCHAR

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 60 · prototype

```
const TCHAR * FRDGEventName::GetTCHAR() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520543)

<a id="sym-1524163"></a>

## FRDGEventName::HasFormattedString

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 62 · function

```
bool FRDGEventName::HasFormattedString() const
```

AST · строки 62–69

```
64 Ветка препроцессора — #if RDG_EVENTS == RDG_EVENTS_STRING_COPY
65   Возвращает !FormattedEventName.IsEmpty()
66   Ветка препроцессора — #else
67     Возвращает false
```

<a id="sym-1524164"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 97 · prototype

```
ENUM_CLASS_FLAGS(ERDGScopeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1524165"></a>

## FRDGScope_CSVExclusive::FRDGScope_CSVExclusive

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 104 · function

```
FRDGScope_CSVExclusive::FRDGScope_CSVExclusive(FRDGScopeState &,const char * StatName)
```

AST · строки 104–108

```
105 Инициализирует — : StatName(StatName)
107 Вызывает FCsvProfiler::BeginExclusiveStat(StatName)
```

<a id="sym-1524166"></a>

## FRDGScope_CSVExclusive::ImmediateEnd

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 110 · function

```
void FRDGScope_CSVExclusive::ImmediateEnd(FRDGScopeState &)
```

Передаёт управление FCsvProfiler::EndExclusiveStat с аргументами StatName. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает FCsvProfiler::EndExclusiveStat(StatName)
```

<a id="sym-1524167"></a>

## FRDGScope_CSVExclusive::BeginCPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 115 · function

```
void FRDGScope_CSVExclusive::BeginCPU(FRHIComputeCommandList & RHICmdList,bool bPreScope)
```

Передаёт управление FCsvProfiler::BeginExclusiveStat с аргументами StatName. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает FCsvProfiler::BeginExclusiveStat(StatName)
```

<a id="sym-1524168"></a>

## FRDGScope_CSVExclusive::EndCPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 120 · function

```
void FRDGScope_CSVExclusive::EndCPU(FRHIComputeCommandList & RHICmdList,bool bPreScope)
```

Передаёт управление FCsvProfiler::EndExclusiveStat с аргументами StatName. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает FCsvProfiler::EndExclusiveStat(StatName)
```

<a id="sym-1524169"></a>

## FRDGScope_CSVExclusive::BeginGPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 125 · function

```
void FRDGScope_CSVExclusive::BeginGPU(FRHIComputeCommandList & RHICmdList)
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1524170"></a>

## FRDGScope_CSVExclusive::EndGPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 129 · function

```
void FRDGScope_CSVExclusive::EndGPU(FRHIComputeCommandList & RHICmdList)
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-1524171"></a>

## FRDGScope_Budget::FRDGScope_Budget

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 141 · prototype

```
FRDGScope_Budget::FRDGScope_Budget(FRDGScopeState & State,DynamicRenderScaling::FBudget const & Budget)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520545)

<a id="sym-1524172"></a>

## FRDGScope_Budget::ImmediateEnd

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 142 · prototype

```
void FRDGScope_Budget::ImmediateEnd(FRDGScopeState & State)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520546)

<a id="sym-1524173"></a>

## FRDGScope_Budget::BeginCPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 144 · function

```
void FRDGScope_Budget::BeginCPU(FRHIComputeCommandList & RHICmdList,bool bPreScope)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1524174"></a>

## FRDGScope_Budget::EndCPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 145 · function

```
void FRDGScope_Budget::EndCPU(FRHIComputeCommandList & RHICmdList,bool bPreScope)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1524175"></a>

## FRDGScope_Budget::BeginGPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 147 · prototype

```
void FRDGScope_Budget::BeginGPU(FRHIComputeCommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520547)

<a id="sym-1524176"></a>

## FRDGScope_Budget::EndGPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 148 · prototype

```
void FRDGScope_Budget::EndGPU(FRHIComputeCommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520548)

<a id="sym-1524177"></a>

## FRDGScope_RHI::FRDGScope_RHI

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 158 · prototype

```
FRDGScope_RHI::FRDGScope_RHI(FRDGScopeState & State,FRHIBreadcrumbNode * Node)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524224)

<a id="sym-1524178"></a>

## FRDGScope_RHI::FRDGScope_RHI

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 162 · prototype

```
FRDGScope_RHI::FRDGScope_RHI(FRDGScopeState & State,TRHIBreadcrumbInitializer<TDesc,TValues...> && Args)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524223)

<a id="sym-1524179"></a>

## FRDGScope_RHI::ImmediateEnd

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 164 · prototype

```
void FRDGScope_RHI::ImmediateEnd(FRDGScopeState & State)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524225)

<a id="sym-1524180"></a>

## FRDGScope_RHI::BeginCPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 166 · function

```
void FRDGScope_RHI::BeginCPU(FRHIComputeCommandList & RHICmdList,bool bPreScope)
```

AST · строки 166–176

```
168 Если (Node)
170   Вызывает RHICmdList.BeginBreadcrumbCPU(Node, !bPreScope)
171   Если (!bPreScope)
173     Вызывает RHICmdList.BeginBreadcrumbGPU(Node, RHICmdList.GetPipeline())
```

<a id="sym-1524181"></a>

## FRDGScope_RHI::EndCPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 178 · function

```
void FRDGScope_RHI::EndCPU(FRHIComputeCommandList & RHICmdList,bool bPreScope)
```

AST · строки 178–188

```
180 Если (Node)
182   Если (!bPreScope)
184     Вызывает RHICmdList.EndBreadcrumbGPU(Node, RHICmdList.GetPipeline())
186   Вызывает RHICmdList.EndBreadcrumbCPU(Node, !bPreScope)
```

<a id="sym-1524182"></a>

## FRDGScope_RHI::BeginGPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 192 · function

```
void FRDGScope_RHI::BeginGPU(FRHIComputeCommandList & RHICmdList)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1524183"></a>

## FRDGScope_RHI::EndGPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 193 · function

```
void FRDGScope_RHI::EndGPU(FRHIComputeCommandList & RHICmdList)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-1524184"></a>

## FRDGScope_RHI::GetTCHAR

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 195 · function

```
TCHAR const * FRDGScope_RHI::GetTCHAR(FRHIBreadcrumb::FBuffer & Buffer) const
```

Возвращает результат Node->GetTCHAR с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает Node->GetTCHAR(Buffer)
```

<a id="sym-1524185"></a>

## FRDGScope::TStorage::Dispatch

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 234 · function

```
void FRDGScope::TStorage::Dispatch(TCallback && Callback)
```

AST · строки 234–239

```
236 Объявляет — size_t Index = Impl.GetIndex();
237 Вызывает check(Index > 0)
238 Операция — ((Index == Impl.template IndexOfType<TTypes>() ? Callback(Impl.template Get<TTypes>()),0 : 0), ...)
```

<a id="sym-1524186"></a>

## FRDGScope::TStorage::Emplace

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 242 · function

```
void FRDGScope::TStorage::Emplace(TArgs &&...Args)
```

AST · строки 242–245

```
244 Вызывает Impl.template Emplace<TScopeType>(Forward<TArgs>(Args)...)
```

<a id="sym-1524187"></a>

## FRDGScope::TStorage::GetTypeIndex

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 248 · function

```
SIZE_T FRDGScope::TStorage::GetTypeIndex()
```

AST · строки 248–251

```
250 Возвращает TImpl::template IndexOfType<TScopeType>()
```

<a id="sym-1524188"></a>

## FRDGScope::TStorage::Get

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 254 · function

```
TScopeType * FRDGScope::TStorage::Get()
```

AST · строки 254–259

```
256 Возвращает Impl.GetIndex() == Impl.template IndexOfType<TScopeType>() ? &Impl.template Get<TScopeType>() : nullptr
```

<a id="sym-1524189"></a>

## FRDGScope::TStorage::Get

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 262 · function

```
TScopeType const * FRDGScope::TStorage::Get() const
```

AST · строки 262–265

```
264 Возвращает const_cast<TStorage&>(*this).Get<TScopeType>()
```

<a id="sym-1524190"></a>

## FRDGScope::GetTypeMask

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 281 · function

```
uint32 FRDGScope::GetTypeMask()
```

AST · строки 281–284

```
283 Возвращает 1u << FStorage::GetTypeIndex<TScopeType>()
```

<a id="sym-1524191"></a>

## FRDGScope::FRDGScope

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 290 · function

```
FRDGScope::FRDGScope(FRDGScope * Parent)
```

AST · строки 290–292

```
291 Инициализирует — : Parent(Parent)
292 Пустое тело функции.
```

<a id="sym-1524192"></a>

## FRDGScope::ImmediateEnd

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 294 · function

```
void FRDGScope::ImmediateEnd(FRDGScopeState & State)
```

AST · строки 294–294

```
294 Вызывает Impl.Dispatch([&](auto& Scope) { Scope.ImmediateEnd(State); })
```

<a id="sym-1524193"></a>

## FRDGScope::ImmediateEnd::__anon22efe6e80102

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 294 · function

```
FRDGScope::ImmediateEnd::__anon22efe6e80102(auto& Scope)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [&]
294 Вызывает Scope.ImmediateEnd(State)
```

<a id="sym-1524194"></a>

## FRDGScope::BeginCPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 296 · function

```
void FRDGScope::BeginCPU(FRHIComputeCommandList & RHICmdList,bool bPreScope)
```

AST · строки 296–296

```
296 Вызывает Impl.Dispatch([&](auto& Scope) { Scope.BeginCPU(RHICmdList, bPreScope); })
```

<a id="sym-1524195"></a>

## FRDGScope::BeginCPU::__anon22efe6e80202

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 296 · function

```
FRDGScope::BeginCPU::__anon22efe6e80202(auto& Scope)
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — [&]
296 Вызывает Scope.BeginCPU(RHICmdList, bPreScope)
```

<a id="sym-1524196"></a>

## FRDGScope::BeginGPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 297 · function

```
void FRDGScope::BeginGPU(FRHIComputeCommandList & RHICmdList)
```

AST · строки 297–297

```
297 Вызывает Impl.Dispatch([&](auto& Scope) { Scope.BeginGPU(RHICmdList ); })
```

<a id="sym-1524197"></a>

## FRDGScope::BeginGPU::__anon22efe6e80302

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 297 · function

```
FRDGScope::BeginGPU::__anon22efe6e80302(auto& Scope)
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [&]
297 Вызывает Scope.BeginGPU(RHICmdList )
```

<a id="sym-1524198"></a>

## FRDGScope::EndCPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 298 · function

```
void FRDGScope::EndCPU(FRHIComputeCommandList & RHICmdList,bool bPreScope)
```

AST · строки 298–298

```
298 Вызывает Impl.Dispatch([&](auto& Scope) { Scope.EndCPU (RHICmdList, bPreScope); })
```

<a id="sym-1524199"></a>

## FRDGScope::EndCPU::__anon22efe6e80402

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 298 · function

```
FRDGScope::EndCPU::__anon22efe6e80402(auto& Scope)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [&]
298 Вызывает Scope.EndCPU (RHICmdList, bPreScope)
```

<a id="sym-1524200"></a>

## FRDGScope::EndGPU

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 299 · function

```
void FRDGScope::EndGPU(FRHIComputeCommandList & RHICmdList)
```

AST · строки 299–299

```
299 Вызывает Impl.Dispatch([&](auto& Scope) { Scope.EndGPU (RHICmdList ); })
```

<a id="sym-1524201"></a>

## FRDGScope::EndGPU::__anon22efe6e80502

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 299 · function

```
FRDGScope::EndGPU::__anon22efe6e80502(auto& Scope)
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [&]
299 Вызывает Scope.EndGPU (RHICmdList )
```

<a id="sym-1524202"></a>

## FRDGScope::Get

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 301 · function

```
TScopeType * FRDGScope::Get()
```

AST · строки 301–301

```
301 Возвращает Impl.Get<TScopeType>()
```

<a id="sym-1524203"></a>

## FRDGScope::Get

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 302 · function

```
TScopeType const * FRDGScope::Get() const
```

AST · строки 302–302

```
302 Возвращает Impl.Get<TScopeType>()
```

<a id="sym-1524204"></a>

## FRDGScope::GetFullPath

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 304 · prototype

```
FString FRDGScope::GetFullPath(FRDGEventName const & PassName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520544)

<a id="sym-1524205"></a>

## TRDGEventScopeGuard::TRDGEventScopeGuard

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 313 · prototype

```
TRDGEventScopeGuard::TRDGEventScopeGuard(TRDGEventScopeGuard const &)
```

Явное объявление · строки 313–313

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1524206"></a>

## TRDGEventScopeGuard::TRDGEventScopeGuard

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 314 · prototype

```
TRDGEventScopeGuard::TRDGEventScopeGuard(TRDGEventScopeGuard &&)
```

Явное объявление · строки 314–314

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1524207"></a>

## TRDGEventScopeGuard::TRDGEventScopeGuard

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 318 · prototype

```
TRDGEventScopeGuard::TRDGEventScopeGuard(FRDGScopeState & State,ERDGScopeFlags Flags,TArgs &&...Args)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524226)

<a id="sym-1524208"></a>

## TRDGEventScopeGuard::~TRDGEventScopeGuard

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 319 · prototype

```
TRDGEventScopeGuard::~TRDGEventScopeGuard()
```

[Разбор связанной реализации](symbols-1525.md#sym-1524227)

<a id="sym-1524209"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 344 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue(FRDGEventName const & Value)
```

AST · строки 344–356

```
346 Если (Value.HasFormattedString())
349   Вызывает FCString::Strncpy(StringStorage, Value.GetTCHAR(), UE_ARRAY_COUNT(StringStorage))
350   Записывает в StringPointer значение StringStorage
352 Иначе
354   Записывает в StringPointer значение Value.GetTCHAR()
```

<a id="sym-1524210"></a>

## UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 361 · function

```
UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert(TValue const & Value)
```

AST · строки 361–363

```
362 Инициализирует — : Inner(Value.StringPointer)
363 Пустое тело функции.
```

<a id="sym-1524211"></a>

## UE::RHI::Breadcrumbs::Private::TValue::Serialize

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 366 · function

```
void UE::RHI::Breadcrumbs::Private::TValue::Serialize(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

Передаёт управление Serializer.AppendValue с аргументами StringPointer. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает Serializer.AppendValue(StringPointer)
```

<a id="sym-1524212"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 382 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue(std::tuple<FRDGFormatTag &,TValues...> const & Wrapper)
```

AST · строки 382–388

```
384 Вызывает std::apply([this](FRDGFormatTag&, auto&& FormatString, auto&&... Values) { FCString::Snprintf(Value, UE_ARRAY_COUNT(Value), FormatString, std::forward<decltype(Values)>(Values)...); }, Wrapper)
```

<a id="sym-1524213"></a>

## UE::RHI::Breadcrumbs::Private::TValue::TValue::__anon22efe6e80602

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 385 · function

```
UE::RHI::Breadcrumbs::Private::TValue::TValue::__anon22efe6e80602(FRDGFormatTag&, auto&& FormatString, auto&&... Values)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [this]
386 Вызывает FCString::Snprintf(Value, UE_ARRAY_COUNT(Value), FormatString, std::forward<decltype(Values)>(Values)...)
```

<a id="sym-1524214"></a>

## UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 393 · function

```
UE::RHI::Breadcrumbs::Private::TValue::FConvert::FConvert(TValue const & Value)
```

AST · строки 393–395

```
394 Инициализирует — : Inner(Value.Value)
395 Пустое тело функции.
```

<a id="sym-1524215"></a>

## UE::RHI::Breadcrumbs::Private::TValue::Serialize

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 398 · function

```
void UE::RHI::Breadcrumbs::Private::TValue::Serialize(UE::RHI::GPUProfiler::FMetadataSerializer & Serializer) const
```

Передаёт управление Serializer.AppendValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает Serializer.AppendValue(Value)
```

<a id="sym-1524216"></a>

## DynamicRenderScaling::FRDGScope::FRDGScope

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 541 · function

```
DynamicRenderScaling::FRDGScope::FRDGScope(FRDGScopeState & State,FBudget const & Budget)
```

AST · строки 541–543

```
542 Инициализирует — : TRDGEventScopeGuard(State, ERDGScopeFlags::AlwaysEnable, Budget)
543 Пустое тело функции.
```

<a id="sym-1524217"></a>

## FRDGScopeState::FState::FState

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 575 · prototype

```
FRDGScopeState::FState::FState(bool bInImmediate,bool bInParallelExecute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520623)

<a id="sym-1524218"></a>

## FRDGScopeState::__anon22efe6e80708::GetByteCount

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 590 · function

```
int32 FRDGScopeState::__anon22efe6e80708::GetByteCount() const
```

AST · строки 590–593

```
592 Возвращает Root.GetByteCount() + Task.GetByteCount() + Transition.GetByteCount()
```

<a id="sym-1524219"></a>

## FRDGScopeState::GetBreadcrumbAllocator

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 611 · function

```
FRHIBreadcrumbAllocator & FRDGScopeState::GetBreadcrumbAllocator()
```

Границы Ctags · строки 611–626

```
613 Если (ScopeState.bImmediate)
615   Возвращает RHICmdList.GetBreadcrumbAllocator()
617 Иначе
619   Если (!LocalBreadcrumbAllocator.IsValid())
621     Записывает в LocalBreadcrumbAllocator значение MakeShared<FRHIBreadcrumbAllocator>()
624   Возвращает *LocalBreadcrumbAllocator
```

<a id="sym-1524220"></a>

## FRDGScopeState::FRDGScopeState

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 631 · function

```
FRDGScopeState::FRDGScopeState(FRHICommandListImmediate & InRHICmdList,bool bImmediate,bool bParallelExecute)
```

AST · строки 631–637

```
632 Инициализирует — : ScopeState(bImmediate, bParallelExecute) , RHICmdList(InRHICmdList) #if WITH_RHI_BREADCRUMBS , CurrentBreadcrumbRef(bImmediate ? InRHICmdList.GetCurrentBreadcrumbRef() : LocalCurrentBreadcrumb)
637 Пустое тело функции.
```

<a id="sym-1524221"></a>

## FRDGScopeState::ShouldEmitEvents

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 639 · function

```
bool FRDGScopeState::ShouldEmitEvents() const
```

Результат определяет оператор != для левого операнда ScopeState.ScopeMode и правого операнда ERDGScopeMode::Disabled.

AST · строки 639–642

```
641 Возвращает ScopeState.ScopeMode != ERDGScopeMode::Disabled
```

<a id="sym-1524222"></a>

## FRDGScopeState::ShouldAllocScope

Source/Runtime/RenderCore/Public/RenderGraphEvent.h, строка 645 · prototype

```
bool FRDGScopeState::ShouldAllocScope(TOptional<TRDGEventScopeGuard<TScopeType>> const &,ERDGScopeFlags Flags) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524228)

<a id="sym-1524223"></a>

## FRDGScope_RHI::FRDGScope_RHI

Source/Runtime/RenderCore/Public/RenderGraphEvent.inl, строка 8 · function

```
FRDGScope_RHI::FRDGScope_RHI(FRDGScopeState & State,TRHIBreadcrumbInitializer<TDesc,TValues...> && Args)
```

AST · строки 8–10

```
9 Инициализирует — : FRDGScope_RHI(State, State.GetBreadcrumbAllocator().AllocBreadcrumb(MoveTemp(Args)))
10 Пустое тело функции.
```

<a id="sym-1524224"></a>

## FRDGScope_RHI::FRDGScope_RHI

Source/Runtime/RenderCore/Public/RenderGraphEvent.inl, строка 12 · function

```
FRDGScope_RHI::FRDGScope_RHI(FRDGScopeState & State,FRHIBreadcrumbNode * Node)
```

AST · строки 12–27

```
13 Инициализирует — : Node(Node)
15 Если (Node)
17   Вызывает Node->SetParent(State.CurrentBreadcrumbRef)
18   Записывает в State.CurrentBreadcrumbRef значение Node
19   Вызывает Node->TraceBeginCPU()
21   Если (!State.ScopeState.bImmediate)
24     Вызывает State.LocalBreadcrumbList.Append(Node)
```

<a id="sym-1524225"></a>

## FRDGScope_RHI::ImmediateEnd

Source/Runtime/RenderCore/Public/RenderGraphEvent.inl, строка 29 · function

```
void FRDGScope_RHI::ImmediateEnd(FRDGScopeState & State)
```

AST · строки 29–38

```
31 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
32   Если (Node)
34     Вызывает Node->TraceEndCPU()
35     Записывает в State.CurrentBreadcrumbRef значение Node->GetParent()
```

<a id="sym-1524226"></a>

## TRDGEventScopeGuard::TRDGEventScopeGuard

Source/Runtime/RenderCore/Public/RenderGraphEvent.inl, строка 44 · function

```
TRDGEventScopeGuard::TRDGEventScopeGuard(FRDGScopeState & State,ERDGScopeFlags Flags,TArgs &&...Args)
```

AST · строки 44–63

```
45 Инициализирует — : State(State) , Scope(State.Allocators.Root.Alloc<FRDGScope>(State.ScopeState.Current))
48 Если (EnumHasAnyFlags(Flags, ERDGScopeFlags::Final))
51   Обновляет State.ScopeState.Mask операцией |= с FRDGScope::GetTypeMask<TScopeType>()
54 Записывает в State.ScopeState.Current значение Scope
56 Вызывает Scope->Impl.Emplace<TScopeType>(State, Forward<TArgs>(Args)...)
58 Если (State.ScopeState.bImmediate)
60   Вызывает Scope->BeginCPU(State.RHICmdList, false)
61   Вызывает Scope->BeginGPU(State.RHICmdList)
```

<a id="sym-1524227"></a>

## TRDGEventScopeGuard::~TRDGEventScopeGuard

Source/Runtime/RenderCore/Public/RenderGraphEvent.inl, строка 66 · function

```
TRDGEventScopeGuard::~TRDGEventScopeGuard()
```

AST · строки 66–81

```
68 Если (Scope)
70   Если (State.ScopeState.bImmediate)
72     Вызывает Scope->EndGPU(State.RHICmdList)
73     Вызывает Scope->EndCPU(State.RHICmdList, false)
76   Вызывает Scope->ImmediateEnd(State)
78   Обновляет State.ScopeState.Mask операцией &= с ~(FRDGScope::GetTypeMask<TScopeType>())
79   Записывает в State.ScopeState.Current значение State.ScopeState.Current->Parent
```

<a id="sym-1524228"></a>

## FRDGScopeState::ShouldAllocScope

Source/Runtime/RenderCore/Public/RenderGraphEvent.inl, строка 84 · function

```
bool FRDGScopeState::ShouldAllocScope(TOptional<TRDGEventScopeGuard<TScopeType>> const &,ERDGScopeFlags Flags) const
```

AST · строки 84–97

```
86 Если (ScopeState.ScopeMode == ERDGScopeMode::Disabled && !EnumHasAnyFlags(Flags, ERDGScopeFlags::AlwaysEnable))
88   Возвращает false
91 Если (ScopeState.ScopeMode == ERDGScopeMode::TopLevelOnly && (ScopeState.Mask & FRDGScope::GetTypeMask<TScopeType>()))
93   Возвращает false
96 Возвращает true
```

<a id="sym-1524229"></a>

## FRDGParameter::FRDGParameter

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 12 · prototype

```
FRDGParameter::FRDGParameter()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524230"></a>

## FRDGParameter::IsResource

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 14 · function

```
bool FRDGParameter::IsResource() const
```

AST · строки 14–17

```
16 Возвращает !IsRenderTargetBindingSlots() && !IsResourceAccessArray()
```

<a id="sym-1524231"></a>

## FRDGParameter::IsSRV

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 19 · function

```
bool FRDGParameter::IsSRV() const
```

AST · строки 19–22

```
21 Возвращает MemberType == UBMT_RDG_TEXTURE_SRV || MemberType == UBMT_RDG_TEXTURE_NON_PIXEL_SRV || MemberType == UBMT_RDG_BUFFER_SRV
```

<a id="sym-1524232"></a>

## FRDGParameter::IsUAV

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 24 · function

```
bool FRDGParameter::IsUAV() const
```

AST · строки 24–27

```
26 Возвращает MemberType == UBMT_RDG_TEXTURE_UAV || MemberType == UBMT_RDG_BUFFER_UAV
```

<a id="sym-1524233"></a>

## FRDGParameter::IsView

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 29 · function

```
bool FRDGParameter::IsView() const
```

AST · строки 29–32

```
31 Возвращает IsSRV() || IsUAV()
```

<a id="sym-1524234"></a>

## FRDGParameter::IsTexture

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 34 · function

```
bool FRDGParameter::IsTexture() const
```

AST · строки 34–39

```
36 Возвращает MemberType == UBMT_RDG_TEXTURE || MemberType == UBMT_RDG_TEXTURE_ACCESS
```

<a id="sym-1524235"></a>

## FRDGParameter::IsTextureAccess

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 41 · function

```
bool FRDGParameter::IsTextureAccess() const
```

Результат определяет оператор == для левого операнда MemberType и правого операнда UBMT_RDG_TEXTURE_ACCESS.

AST · строки 41–44

```
43 Возвращает MemberType == UBMT_RDG_TEXTURE_ACCESS
```

<a id="sym-1524236"></a>

## FRDGParameter::IsTextureAccessArray

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 46 · function

```
bool FRDGParameter::IsTextureAccessArray() const
```

Результат определяет оператор == для левого операнда MemberType и правого операнда UBMT_RDG_TEXTURE_ACCESS_ARRAY.

AST · строки 46–49

```
48 Возвращает MemberType == UBMT_RDG_TEXTURE_ACCESS_ARRAY
```

<a id="sym-1524237"></a>

## FRDGParameter::IsBuffer

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 51 · function

```
bool FRDGParameter::IsBuffer() const
```

Результат определяет оператор == для левого операнда MemberType и правого операнда UBMT_RDG_BUFFER_ACCESS.

AST · строки 51–54

```
53 Возвращает MemberType == UBMT_RDG_BUFFER_ACCESS
```

<a id="sym-1524238"></a>

## FRDGParameter::IsBufferAccess

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 56 · function

```
bool FRDGParameter::IsBufferAccess() const
```

Результат определяет оператор == для левого операнда MemberType и правого операнда UBMT_RDG_BUFFER_ACCESS.

AST · строки 56–59

```
58 Возвращает MemberType == UBMT_RDG_BUFFER_ACCESS
```

<a id="sym-1524239"></a>

## FRDGParameter::IsBufferAccessArray

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 61 · function

```
bool FRDGParameter::IsBufferAccessArray() const
```

Результат определяет оператор == для левого операнда MemberType и правого операнда UBMT_RDG_BUFFER_ACCESS_ARRAY.

AST · строки 61–64

```
63 Возвращает MemberType == UBMT_RDG_BUFFER_ACCESS_ARRAY
```

<a id="sym-1524240"></a>

## FRDGParameter::IsResourceAccessArray

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 66 · function

```
bool FRDGParameter::IsResourceAccessArray() const
```

AST · строки 66–69

```
68 Возвращает IsBufferAccessArray() || IsTextureAccessArray()
```

<a id="sym-1524241"></a>

## FRDGParameter::IsUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 71 · function

```
bool FRDGParameter::IsUniformBuffer() const
```

Результат определяет оператор == для левого операнда MemberType и правого операнда UBMT_RDG_UNIFORM_BUFFER.

AST · строки 71–74

```
73 Возвращает MemberType == UBMT_RDG_UNIFORM_BUFFER
```

<a id="sym-1524242"></a>

## FRDGParameter::IsViewableResource

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 76 · function

```
bool FRDGParameter::IsViewableResource() const
```

AST · строки 76–79

```
78 Возвращает IsTexture() || IsBuffer()
```

<a id="sym-1524243"></a>

## FRDGParameter::IsRenderTargetBindingSlots

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 81 · function

```
bool FRDGParameter::IsRenderTargetBindingSlots() const
```

Результат определяет оператор == для левого операнда MemberType и правого операнда UBMT_RENDER_TARGET_BINDING_SLOTS.

AST · строки 81–84

```
83 Возвращает MemberType == UBMT_RENDER_TARGET_BINDING_SLOTS
```

<a id="sym-1524244"></a>

## FRDGParameter::GetType

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 86 · function

```
EUniformBufferBaseType FRDGParameter::GetType() const
```

AST · строки 86–89

```
88 Возвращает MemberType
```

<a id="sym-1524245"></a>

## FRDGParameter::GetAsResource

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 91 · function

```
FRDGResourceRef FRDGParameter::GetAsResource() const
```

AST · строки 91–95

```
93 Вызывает check(IsResource())
94 Возвращает *GetAs<FRDGResourceRef>()
```

<a id="sym-1524246"></a>

## FRDGParameter::GetAsUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 97 · function

```
FRDGUniformBufferBinding FRDGParameter::GetAsUniformBuffer() const
```

AST · строки 97–101

```
99 Вызывает check(IsUniformBuffer())
100 Возвращает *GetAs<FRDGUniformBufferBinding>()
```

<a id="sym-1524247"></a>

## FRDGParameter::GetAsViewableResource

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 103 · function

```
FRDGViewableResource * FRDGParameter::GetAsViewableResource() const
```

AST · строки 103–107

```
105 Вызывает check(IsViewableResource())
106 Возвращает *GetAs<FRDGViewableResource*>()
```

<a id="sym-1524248"></a>

## FRDGParameter::GetAsView

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 109 · function

```
FRDGViewRef FRDGParameter::GetAsView() const
```

AST · строки 109–113

```
111 Вызывает check(IsView())
112 Возвращает *GetAs<FRDGViewRef>()
```

<a id="sym-1524249"></a>

## FRDGParameter::GetAsSRV

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 115 · function

```
FRDGShaderResourceViewRef FRDGParameter::GetAsSRV() const
```

AST · строки 115–119

```
117 Вызывает check(IsSRV())
118 Возвращает *GetAs<FRDGShaderResourceViewRef>()
```

<a id="sym-1524250"></a>

## FRDGParameter::GetAsUAV

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 121 · function

```
FRDGUnorderedAccessViewRef FRDGParameter::GetAsUAV() const
```

AST · строки 121–125

```
123 Вызывает check(IsUAV())
124 Возвращает *GetAs<FRDGUnorderedAccessViewRef>()
```

<a id="sym-1524251"></a>

## FRDGParameter::GetAsTexture

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 127 · function

```
FRDGTextureRef FRDGParameter::GetAsTexture() const
```

AST · строки 127–131

```
129 Вызывает check(IsTexture())
130 Возвращает *GetAs<FRDGTextureRef>()
```

<a id="sym-1524252"></a>

## FRDGParameter::GetAsTextureAccess

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 133 · function

```
FRDGTextureAccess FRDGParameter::GetAsTextureAccess() const
```

AST · строки 133–137

```
135 Вызывает check(MemberType == UBMT_RDG_TEXTURE_ACCESS)
136 Возвращает *GetAs<FRDGTextureAccess>()
```

<a id="sym-1524253"></a>

## FRDGParameter::GetAsTextureAccessArray

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 139 · function

```
const FRDGTextureAccessArray & FRDGParameter::GetAsTextureAccessArray() const
```

Границы Ctags · строки 139–143

```
141 Вызывает check(MemberType == UBMT_RDG_TEXTURE_ACCESS_ARRAY)
142 Возвращает *GetAs<FRDGTextureAccessArray>()
```

<a id="sym-1524254"></a>

## FRDGParameter::GetAsBuffer

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 145 · function

```
FRDGBufferRef FRDGParameter::GetAsBuffer() const
```

AST · строки 145–149

```
147 Вызывает check(IsBuffer())
148 Возвращает *GetAs<FRDGBufferRef>()
```

<a id="sym-1524255"></a>

## FRDGParameter::GetAsBufferAccess

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 151 · function

```
FRDGBufferAccess FRDGParameter::GetAsBufferAccess() const
```

AST · строки 151–155

```
153 Вызывает check(MemberType == UBMT_RDG_BUFFER_ACCESS)
154 Возвращает *GetAs<FRDGBufferAccess>()
```

<a id="sym-1524256"></a>

## FRDGParameter::GetAsBufferAccessArray

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 157 · function

```
const FRDGBufferAccessArray & FRDGParameter::GetAsBufferAccessArray() const
```

Границы Ctags · строки 157–161

```
159 Вызывает check(MemberType == UBMT_RDG_BUFFER_ACCESS_ARRAY)
160 Возвращает *GetAs<FRDGBufferAccessArray>()
```

<a id="sym-1524257"></a>

## FRDGParameter::GetAsTextureSRV

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 163 · function

```
FRDGTextureSRVRef FRDGParameter::GetAsTextureSRV() const
```

AST · строки 163–167

```
165 Вызывает check(MemberType == UBMT_RDG_TEXTURE_SRV || MemberType == UBMT_RDG_TEXTURE_NON_PIXEL_SRV)
166 Возвращает *GetAs<FRDGTextureSRVRef>()
```

<a id="sym-1524258"></a>

## FRDGParameter::GetAsBufferSRV

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 169 · function

```
FRDGBufferSRVRef FRDGParameter::GetAsBufferSRV() const
```

AST · строки 169–173

```
171 Вызывает check(MemberType == UBMT_RDG_BUFFER_SRV)
172 Возвращает *GetAs<FRDGBufferSRVRef>()
```

<a id="sym-1524259"></a>

## FRDGParameter::GetAsTextureUAV

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 175 · function

```
FRDGTextureUAVRef FRDGParameter::GetAsTextureUAV() const
```

AST · строки 175–179

```
177 Вызывает check(MemberType == UBMT_RDG_TEXTURE_UAV)
178 Возвращает *GetAs<FRDGTextureUAVRef>()
```

<a id="sym-1524260"></a>

## FRDGParameter::GetAsBufferUAV

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 181 · function

```
FRDGBufferUAVRef FRDGParameter::GetAsBufferUAV() const
```

AST · строки 181–185

```
183 Вызывает check(MemberType == UBMT_RDG_BUFFER_UAV)
184 Возвращает *GetAs<FRDGBufferUAVRef>()
```

<a id="sym-1524261"></a>

## FRDGParameter::GetAsRenderTargetBindingSlots

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 187 · function

```
const FRenderTargetBindingSlots & FRDGParameter::GetAsRenderTargetBindingSlots() const
```

Границы Ctags · строки 187–191

```
189 Вызывает check(IsRenderTargetBindingSlots())
190 Возвращает *GetAs<FRenderTargetBindingSlots>()
```

<a id="sym-1524262"></a>

## FRDGParameter::FRDGParameter

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 194 · function

```
FRDGParameter::FRDGParameter(EUniformBufferBaseType InMemberType,void * InMemberPtr)
```

AST · строки 194–197

```
195 Инициализирует — : MemberType(InMemberType) , MemberPtr(InMemberPtr)
197 Пустое тело функции.
```

<a id="sym-1524263"></a>

## FRDGParameter::GetAs

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 200 · function

```
T * FRDGParameter::GetAs() const
```

AST · строки 200–203

```
202 Возвращает reinterpret_cast<T*>(MemberPtr)
```

<a id="sym-1524264"></a>

## FRDGParameterStruct::FRDGParameterStruct

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 216 · function

```
FRDGParameterStruct::FRDGParameterStruct(const ParameterStructType * Parameters,const FShaderParametersMetadata * InParameterMetadata)
```

AST · строки 216–220

```
217 Инициализирует — : Contents(reinterpret_cast<const uint8*>(Parameters)) , Layout(InParameterMetadata->GetLayoutPtr()) , Metadata(InParameterMetadata)
220 Пустое тело функции.
```

<a id="sym-1524265"></a>

## FRDGParameterStruct::FRDGParameterStruct

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 222 · function

```
FRDGParameterStruct::FRDGParameterStruct(const void * InContents,const FRHIUniformBufferLayout * InLayout)
```

AST · строки 222–227

```
223 Инициализирует — : Contents(reinterpret_cast<const uint8*>(InContents)) , Layout(InLayout)
226 Вызывает checkf(Contents && Layout, TEXT("Pass parameter struct created with null inputs."))
```

<a id="sym-1524266"></a>

## FRDGParameterStruct::GetContents

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 230 · function

```
const uint8 * FRDGParameterStruct::GetContents() const
```

AST · строки 230–230

```
230 Возвращает Contents
```

<a id="sym-1524267"></a>

## FRDGParameterStruct::GetLayout

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 233 · function

```
const FRHIUniformBufferLayout & FRDGParameterStruct::GetLayout() const
```

Границы Ctags · строки 233–233

```
233 Возвращает *Layout
```

<a id="sym-1524268"></a>

## FRDGParameterStruct::GetLayoutPtr

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 234 · function

```
const FRHIUniformBufferLayout * FRDGParameterStruct::GetLayoutPtr() const
```

AST · строки 234–234

```
234 Возвращает Layout
```

<a id="sym-1524269"></a>

## FRDGParameterStruct::GetMetadata

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 236 · function

```
const FShaderParametersMetadata * FRDGParameterStruct::GetMetadata() const
```

AST · строки 236–236

```
236 Возвращает Metadata
```

<a id="sym-1524270"></a>

## FRDGParameterStruct::HasRenderTargets

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 239 · function

```
bool FRDGParameterStruct::HasRenderTargets() const
```

Возвращает результат Layout->HasRenderTargets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает Layout->HasRenderTargets()
```

<a id="sym-1524271"></a>

## FRDGParameterStruct::HasExternalOutputs

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 240 · function

```
bool FRDGParameterStruct::HasExternalOutputs() const
```

Возвращает результат Layout->HasExternalOutputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает Layout->HasExternalOutputs()
```

<a id="sym-1524272"></a>

## FRDGParameterStruct::HasStaticSlot

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 241 · function

```
bool FRDGParameterStruct::HasStaticSlot() const
```

Возвращает результат Layout->HasStaticSlot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает Layout->HasStaticSlot()
```

<a id="sym-1524273"></a>

## FRDGParameterStruct::GetBufferParameterCount

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 244 · function

```
uint32 FRDGParameterStruct::GetBufferParameterCount() const
```

Возвращает результат Layout->GraphBuffers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает Layout->GraphBuffers.Num()
```

<a id="sym-1524274"></a>

## FRDGParameterStruct::GetTextureParameterCount

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 247 · function

```
uint32 FRDGParameterStruct::GetTextureParameterCount() const
```

Возвращает результат Layout->GraphTextures.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает Layout->GraphTextures.Num()
```

<a id="sym-1524275"></a>

## FRDGParameterStruct::GetUniformBufferParameterCount

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 250 · function

```
uint32 FRDGParameterStruct::GetUniformBufferParameterCount() const
```

Возвращает результат Layout->GraphUniformBuffers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает Layout->GraphUniformBuffers.Num()
```

<a id="sym-1524276"></a>

## FRDGParameterStruct::GetRenderTargets

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 253 · function

```
const FRenderTargetBindingSlots & FRDGParameterStruct::GetRenderTargets() const
```

Границы Ctags · строки 253–257

```
255 Вызывает check(HasRenderTargets())
256 Возвращает *reinterpret_cast<const FRenderTargetBindingSlots*>(Contents + Layout->RenderTargetsOffset)
```

<a id="sym-1524277"></a>

## FRDGParameterStruct::Enumerate

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 264 · prototype

```
void FRDGParameterStruct::Enumerate(FunctionType Function) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524291)

Комментарий исходника

```
Enumerates all graph parameters on the layout. Graph uniform buffers are traversed recursively but are
 also included in the enumeration.
 Expected function signature: void(FRDGParameter).
```

<a id="sym-1524278"></a>

## FRDGParameterStruct::EnumerateTextures

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 268 · prototype

```
void FRDGParameterStruct::EnumerateTextures(FunctionType Function) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524293)

Комментарий исходника

```
Same as Enumerate, but only texture parameters are included.
```

<a id="sym-1524279"></a>

## FRDGParameterStruct::EnumerateBuffers

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 272 · prototype

```
void FRDGParameterStruct::EnumerateBuffers(FunctionType Function) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524295)

Комментарий исходника

```
Same as Enumerate, but only buffer parameters are included.
```

<a id="sym-1524280"></a>

## FRDGParameterStruct::EnumerateUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 276 · prototype

```
void FRDGParameterStruct::EnumerateUniformBuffers(FunctionType Function) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524297)

Комментарий исходника

```
Enumerates all non-null uniform buffers. Expected function signature: void(FRDGUniformBufferBinding).
```

<a id="sym-1524281"></a>

## FRDGParameterStruct::GetStaticUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 279 · prototype

```
FUniformBufferStaticBindings FRDGParameterStruct::GetStaticUniformBuffers() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520549)

Комментарий исходника

```
Returns a set of static uniform buffer bindings for the parameter struct.
```

<a id="sym-1524282"></a>

## FRDGParameterStruct::GetRenderPassInfo

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 282 · prototype

```
FRHIRenderPassInfo FRDGParameterStruct::GetRenderPassInfo() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520551)

Комментарий исходника

```
Returns the render pass info generated from the render target binding slots.
```

<a id="sym-1524283"></a>

## FRDGParameterStruct::ClearUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 285 · prototype

```
void FRDGParameterStruct::ClearUniformBuffers(void * Contents,const FRHIUniformBufferLayout * Layout)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524298)

Комментарий исходника

```
Clears out all uniform buffer references in the parameter struct.
```

<a id="sym-1524284"></a>

## FRDGParameterStruct::GetParameterInternal

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 288 · function

```
FRDGParameter FRDGParameterStruct::GetParameterInternal(TArrayView<const FRHIUniformBufferResource> Parameters,uint32 ParameterIndex) const
```

AST · строки 288–294

```
290 Вызывает checkf(ParameterIndex < static_cast<uint32>(Parameters.Num()), TEXT("Attempted to access RDG pass parameter outside of index for Layout '%s'"), *Layout->GetDebugName())
291 Объявляет — const EUniformBufferBaseType MemberType = Parameters[ParameterIndex].MemberType;
292 Объявляет — const uint16 MemberOffset = Parameters[ParameterIndex].MemberOffset;
293 Возвращает FRDGParameter(MemberType, const_cast<uint8*>(Contents + MemberOffset))
```

<a id="sym-1524285"></a>

## TRDGParameterStruct::TRDGParameterStruct

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 308 · function

```
TRDGParameterStruct::TRDGParameterStruct(ParameterStructType * Parameters)
```

AST · строки 308–310

```
309 Инициализирует — : FRDGParameterStruct(Parameters, &ParameterStructType::FTypeInfo::GetStructMetadata()->GetLayout())
310 Пустое тело функции.
```

<a id="sym-1524286"></a>

## TRDGParameterStruct::GetContents

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 313 · function

```
const ParameterStructType * TRDGParameterStruct::GetContents() const
```

AST · строки 313–316

```
315 Возвращает reinterpret_cast<const ParameterStructType*>(FRDGParameterStruct::GetContents())
```

<a id="sym-1524287"></a>

## TRDGParameterStruct::operator ->

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 318 · function

```
const ParameterStructType * TRDGParameterStruct::operator ->() const
```

Возвращает результат GetContents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает GetContents()
```

<a id="sym-1524288"></a>

## GetRenderPassInfo

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 330 · function

```
FRHIRenderPassInfo GetRenderPassInfo(TParameterStruct * Parameters)
```

AST · строки 330–333

```
332 Возвращает FRDGParameterStruct(Parameters, TParameterStruct::FTypeInfo::GetStructMetadata()).GetRenderPassInfo()
```

<a id="sym-1524289"></a>

## HasRenderPassInfo

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 336 · function

```
bool HasRenderPassInfo(TParameterStruct * Parameters)
```

AST · строки 336–339

```
338 Возвращает FRDGParameterStruct(Parameters, TParameterStruct::FTypeInfo::GetStructMetadata()).HasRenderTargets()
```

<a id="sym-1524290"></a>

## GetStaticUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphParameter.h, строка 343 · function

```
FUniformBufferStaticBindings GetStaticUniformBuffers(TParameterStruct * Parameters)
```

AST · строки 343–346

```
345 Возвращает FRDGParameterStruct(Parameters, TParameterStruct::FTypeInfo::GetStructMetadata()).GetStaticUniformBuffers()
```

<a id="sym-1524291"></a>

## FRDGParameterStruct::Enumerate

Source/Runtime/RenderCore/Public/RenderGraphParameters.inl, строка 6 · function

```
void FRDGParameterStruct::Enumerate(FunctionType Function) const
```

AST · строки 6–17

```
8 Вызывает EnumerateUniformBuffers([&](FRDGUniformBufferBinding UniformBuffer) { UniformBuffer->GetParameters().Enumerate(Function); })
13 Цикл — for (uint32 Index = 0, Count = Layout->GraphResources.Num(); Index < Count; ++Index)
15   Вызывает Function(GetParameterInternal(Layout->GraphResources, Index))
```

<a id="sym-1524292"></a>

## FRDGParameterStruct::Enumerate::__anon0f01b0350102

Source/Runtime/RenderCore/Public/RenderGraphParameters.inl, строка 9 · function

```
FRDGParameterStruct::Enumerate::__anon0f01b0350102(FRDGUniformBufferBinding UniformBuffer)
```

Лямбда AST · строки 9–11

```
8 Захват лямбды — [&]
10 Вызывает UniformBuffer->GetParameters().Enumerate(Function)
```

<a id="sym-1524293"></a>

## FRDGParameterStruct::EnumerateTextures

Source/Runtime/RenderCore/Public/RenderGraphParameters.inl, строка 20 · function

```
void FRDGParameterStruct::EnumerateTextures(FunctionType Function) const
```

AST · строки 20–31

```
22 Вызывает EnumerateUniformBuffers([&](FRDGUniformBufferBinding UniformBuffer) { UniformBuffer->GetParameters().EnumerateTextures(Function); })
27 Цикл — for (uint32 Index = 0, Count = Layout->GraphTextures.Num(); Index < Count; ++Index)
29   Вызывает Function(GetParameterInternal(Layout->GraphTextures, Index))
```

<a id="sym-1524294"></a>

## FRDGParameterStruct::EnumerateTextures::__anon0f01b0350202

Source/Runtime/RenderCore/Public/RenderGraphParameters.inl, строка 23 · function

```
FRDGParameterStruct::EnumerateTextures::__anon0f01b0350202(FRDGUniformBufferBinding UniformBuffer)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [&]
24 Вызывает UniformBuffer->GetParameters().EnumerateTextures(Function)
```

<a id="sym-1524295"></a>

## FRDGParameterStruct::EnumerateBuffers

Source/Runtime/RenderCore/Public/RenderGraphParameters.inl, строка 34 · function

```
void FRDGParameterStruct::EnumerateBuffers(FunctionType Function) const
```

AST · строки 34–45

```
36 Вызывает EnumerateUniformBuffers([&](FRDGUniformBufferBinding UniformBuffer) { UniformBuffer->GetParameters().EnumerateBuffers(Function); })
41 Цикл — for (uint32 Index = 0, Count = Layout->GraphBuffers.Num(); Index < Count; ++Index)
43   Вызывает Function(GetParameterInternal(Layout->GraphBuffers, Index))
```

<a id="sym-1524296"></a>

## FRDGParameterStruct::EnumerateBuffers::__anon0f01b0350302

Source/Runtime/RenderCore/Public/RenderGraphParameters.inl, строка 37 · function

```
FRDGParameterStruct::EnumerateBuffers::__anon0f01b0350302(FRDGUniformBufferBinding UniformBuffer)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [&]
38 Вызывает UniformBuffer->GetParameters().EnumerateBuffers(Function)
```

<a id="sym-1524297"></a>

## FRDGParameterStruct::EnumerateUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphParameters.inl, строка 48 · function

```
void FRDGParameterStruct::EnumerateUniformBuffers(FunctionType Function) const
```

AST · строки 48–59

```
50 Цикл — for (uint32 Index = 0, Count = Layout->GraphUniformBuffers.Num(); Index < Count; ++Index)
52   Объявляет — const FRDGParameter Parameter = GetParameterInternal(Layout->GraphUniformBuffers, Index);
54   Если (FRDGUniformBufferBinding UniformBuffer = Parameter.GetAsUniformBuffer())
56     Вызывает Function(UniformBuffer)
```

<a id="sym-1524298"></a>

## FRDGParameterStruct::ClearUniformBuffers

Source/Runtime/RenderCore/Public/RenderGraphParameters.inl, строка 61 · function

```
void FRDGParameterStruct::ClearUniformBuffers(void * Contents,const FRHIUniformBufferLayout * Layout)
```

AST · строки 61–74

```
63 Объявляет — FRDGParameterStruct Parameters(Contents, Layout);
65 Цикл — for (uint32 Index = 0, Count = Layout->UniformBuffers.Num(); Index < Count; ++Index)
67   Объявляет — const FRDGParameter Parameter = Parameters.GetParameterInternal(Layout->UniformBuffers, Index);
69   Если (FUniformBufferBinding* UniformBuffer = Parameter.GetAs<FUniformBufferBinding>())
71     Записывает в *UniformBuffer значение {}
```

<a id="sym-1524299"></a>

## FRDGBarrierBatchBeginId::FRDGBarrierBatchBeginId

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 35 · prototype

```
FRDGBarrierBatchBeginId::FRDGBarrierBatchBeginId()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524300"></a>

## FRDGBarrierBatchBeginId::operator ==

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 37 · function

```
bool FRDGBarrierBatchBeginId::operator ==(FRDGBarrierBatchBeginId Other) const
```

AST · строки 37–40

```
39 Возвращает Passes == Other.Passes && PipelinesAfter == Other.PipelinesAfter
```

<a id="sym-1524301"></a>

## FRDGBarrierBatchBeginId::operator !=

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 42 · function

```
bool FRDGBarrierBatchBeginId::operator !=(FRDGBarrierBatchBeginId Other) const
```

AST · строки 42–45

```
44 Возвращает !(*this == Other)
```

<a id="sym-1524302"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 47 · function

```
uint32 GetTypeHash(FRDGBarrierBatchBeginId Id)
```

AST · строки 47–52

```
49 Операция — static_assert(sizeof(Id.Passes) <= 8);
50 Объявляет — uint32 Hash = GetTypeHash(*(const uint64*)Id.Passes.GetData());
51 Возвращает HashCombineFast(Hash, (uint32)Id.PipelinesAfter)
```

<a id="sym-1524303"></a>

## FRDGBarrierBatchEndId::FRDGBarrierBatchEndId

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 88 · prototype

```
FRDGBarrierBatchEndId::FRDGBarrierBatchEndId()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524304"></a>

## FRDGBarrierBatchEndId::FRDGBarrierBatchEndId

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 89 · function

```
FRDGBarrierBatchEndId::FRDGBarrierBatchEndId(FRDGPassHandle InPassHandle,ERDGBarrierLocation InBarrierLocation)
```

AST · строки 89–92

```
90 Инициализирует — : PassHandle(InPassHandle) , BarrierLocation(InBarrierLocation)
92 Пустое тело функции.
```

<a id="sym-1524305"></a>

## FRDGBarrierBatchEndId::operator ==

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 94 · function

```
bool FRDGBarrierBatchEndId::operator ==(FRDGBarrierBatchEndId Other) const
```

AST · строки 94–97

```
96 Возвращает PassHandle == Other.PassHandle && BarrierLocation == Other.BarrierLocation
```

<a id="sym-1524306"></a>

## FRDGBarrierBatchEndId::operator !=

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 99 · function

```
bool FRDGBarrierBatchEndId::operator !=(FRDGBarrierBatchEndId Other) const
```

AST · строки 99–102

```
101 Возвращает *this == Other
```

<a id="sym-1524307"></a>

## FRDGBarrierBatchBegin::FRDGBarrierBatchBegin

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 111 · prototype

```
FRDGBarrierBatchBegin::FRDGBarrierBatchBegin(ERHIPipeline PipelinesToBegin,ERHIPipeline PipelinesToEnd,const TCHAR * Name,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520556)

<a id="sym-1524308"></a>

## FRDGBarrierBatchBegin::FRDGBarrierBatchBegin

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 112 · prototype

```
FRDGBarrierBatchBegin::FRDGBarrierBatchBegin(ERHIPipeline PipelinesToBegin,ERHIPipeline PipelinesToEnd,const TCHAR * Name,FRDGPassesByPipeline Passes)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520557)

<a id="sym-1524309"></a>

## FRDGBarrierBatchBegin::AddTransition

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 114 · prototype

```
void FRDGBarrierBatchBegin::AddTransition(FRDGViewableResource * Resource,FRDGTransitionInfo Info)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520558)

<a id="sym-1524310"></a>

## FRDGBarrierBatchBegin::AddAlias

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 116 · prototype

```
void FRDGBarrierBatchBegin::AddAlias(FRDGViewableResource * Resource,const FRHITransientAliasingInfo & Info)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520559)

<a id="sym-1524311"></a>

## FRDGBarrierBatchBegin::SetUseCrossPipelineFence

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 118 · function

```
void FRDGBarrierBatchBegin::SetUseCrossPipelineFence(bool bUseSeparateTransition)
```

AST · строки 118–129

```
120 Если (bUseSeparateTransition)
122   Записывает в bSeparateFenceTransitionNeeded значение true
124 Иначе
126   Вызывает EnumRemoveFlags(TransitionFlags, ERHITransitionCreateFlags::NoFence)
128 Записывает в bTransitionNeeded значение true
```

<a id="sym-1524312"></a>

## FRDGBarrierBatchBegin::CreateTransition

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 131 · prototype

```
void FRDGBarrierBatchBegin::CreateTransition(TConstArrayView<FRHITransitionInfo> TransitionsRHI)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520560)

<a id="sym-1524313"></a>

## FRDGBarrierBatchBegin::Submit

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 133 · prototype

```
void FRDGBarrierBatchBegin::Submit(FRHIComputeCommandList & RHICmdList,ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520564)

<a id="sym-1524314"></a>

## FRDGBarrierBatchBegin::Submit

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 134 · prototype

```
void FRDGBarrierBatchBegin::Submit(FRHIComputeCommandList & RHICmdList,ERHIPipeline Pipeline,FRDGTransitionQueue & TransitionsToBegin)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520561)

<a id="sym-1524315"></a>

## FRDGBarrierBatchBegin::Reserve

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 136 · function

```
void FRDGBarrierBatchBegin::Reserve(uint32 TransitionCount)
```

AST · строки 136–140

```
138 Вызывает Transitions.Reserve(TransitionCount)
139 Вызывает Aliases.Reserve(TransitionCount)
```

<a id="sym-1524316"></a>

## FRDGBarrierBatchBegin::IsTransitionNeeded

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 142 · function

```
bool FRDGBarrierBatchBegin::IsTransitionNeeded() const
```

AST · строки 142–145

```
144 Возвращает bTransitionNeeded
```

<a id="sym-1524317"></a>

## FRDGBarrierBatchEnd::FRDGBarrierBatchEnd

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 188 · function

```
FRDGBarrierBatchEnd::FRDGBarrierBatchEnd(FRDGPass * InPass,ERDGBarrierLocation InBarrierLocation)
```

AST · строки 188–191

```
189 Инициализирует — : Pass(InPass) , BarrierLocation(InBarrierLocation)
191 Пустое тело функции.
```

<a id="sym-1524318"></a>

## FRDGBarrierBatchEnd::AddDependency

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 194 · prototype

```
void FRDGBarrierBatchEnd::AddDependency(FRDGBarrierBatchBegin * BeginBatch)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520565)

Комментарий исходника

```
Inserts a dependency on a begin batch. A begin batch can be inserted into more than one end batch.
```

<a id="sym-1524319"></a>

## FRDGBarrierBatchEnd::Submit

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 196 · prototype

```
void FRDGBarrierBatchEnd::Submit(FRHIComputeCommandList & RHICmdList,ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520566)

<a id="sym-1524320"></a>

## FRDGBarrierBatchEnd::Reserve

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 198 · function

```
void FRDGBarrierBatchEnd::Reserve(uint32 TransitionBatchCount)
```

Передаёт управление Dependencies.Reserve с аргументами TransitionBatchCount. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Dependencies.Reserve(TransitionBatchCount)
```

<a id="sym-1524321"></a>

## FRDGBarrierBatchEnd::GetId

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 203 · prototype

```
FRDGBarrierBatchEndId FRDGBarrierBatchEnd::GetId() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520562)

<a id="sym-1524322"></a>

## FRDGBarrierBatchEnd::IsPairedWith

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 205 · prototype

```
bool FRDGBarrierBatchEnd::IsPairedWith(const FRDGBarrierBatchBegin & BeginBatch) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520563)

<a id="sym-1524323"></a>

## FRDGPass::FRDGPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 220 · prototype

```
FRDGPass::FRDGPass(FRDGEventName && InName,FRDGParameterStruct InParameterStruct,ERDGPassFlags InFlags,ERDGPassTaskMode InTaskMode)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520573)

<a id="sym-1524324"></a>

## FRDGPass::FRDGPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 221 · prototype

```
FRDGPass::FRDGPass(const FRDGPass &)
```

Явное объявление · строки 221–221

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1524325"></a>

## FRDGPass::~FRDGPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 222 · prototype

```
FRDGPass::~FRDGPass()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524326"></a>

## FRDGPass::GetName

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 225 · prototype

```
const TCHAR * FRDGPass::GetName() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520574)

<a id="sym-1524327"></a>

## FRDGPass::GetName

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 227 · function

```
const TCHAR * FRDGPass::GetName() const
```

Возвращает результат Name.GetTCHAR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает Name.GetTCHAR()
```

<a id="sym-1524328"></a>

## FRDGPass::GetEventName

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 233 · function

```
const FRDGEventName & FRDGPass::GetEventName() const
```

Границы Ctags · строки 233–236

```
235 Возвращает Name
```

<a id="sym-1524329"></a>

## FRDGPass::GetFlags

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 238 · function

```
ERDGPassFlags FRDGPass::GetFlags() const
```

AST · строки 238–241

```
240 Возвращает Flags
```

<a id="sym-1524330"></a>

## FRDGPass::GetPipeline

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 243 · function

```
ERHIPipeline FRDGPass::GetPipeline() const
```

AST · строки 243–246

```
245 Возвращает Pipeline
```

<a id="sym-1524331"></a>

## FRDGPass::GetParameters

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 248 · function

```
FRDGParameterStruct FRDGPass::GetParameters() const
```

AST · строки 248–251

```
250 Возвращает ParameterStruct
```

<a id="sym-1524332"></a>

## FRDGPass::GetHandle

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 253 · function

```
FRDGPassHandle FRDGPass::GetHandle() const
```

AST · строки 253–256

```
255 Возвращает Handle
```

<a id="sym-1524333"></a>

## FRDGPass::GetWorkload

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 258 · function

```
uint32 FRDGPass::GetWorkload() const
```

AST · строки 258–261

```
260 Возвращает Workload
```

<a id="sym-1524334"></a>

## FRDGPass::GetTaskMode

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 263 · function

```
ERDGPassTaskMode FRDGPass::GetTaskMode() const
```

AST · строки 263–266

```
265 Возвращает TaskMode
```

<a id="sym-1524335"></a>

## FRDGPass::IsParallelExecuteAllowed

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 268 · function

```
bool FRDGPass::IsParallelExecuteAllowed() const
```

Результат определяет оператор != для левого операнда TaskMode и правого операнда ERDGPassTaskMode::Inline.

AST · строки 268–271

```
270 Возвращает TaskMode != ERDGPassTaskMode::Inline
```

<a id="sym-1524336"></a>

## FRDGPass::IsMergedRenderPassBegin

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 273 · function

```
bool FRDGPass::IsMergedRenderPassBegin() const
```

AST · строки 273–276

```
275 Возвращает !bSkipRenderPassBegin && bSkipRenderPassEnd
```

<a id="sym-1524337"></a>

## FRDGPass::IsMergedRenderPassEnd

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 278 · function

```
bool FRDGPass::IsMergedRenderPassEnd() const
```

AST · строки 278–281

```
280 Возвращает bSkipRenderPassBegin && !bSkipRenderPassEnd
```

<a id="sym-1524338"></a>

## FRDGPass::SkipRenderPassBegin

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 283 · function

```
bool FRDGPass::SkipRenderPassBegin() const
```

AST · строки 283–286

```
285 Возвращает bSkipRenderPassBegin
```

<a id="sym-1524339"></a>

## FRDGPass::SkipRenderPassEnd

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 288 · function

```
bool FRDGPass::SkipRenderPassEnd() const
```

AST · строки 288–291

```
290 Возвращает bSkipRenderPassEnd
```

<a id="sym-1524340"></a>

## FRDGPass::IsAsyncCompute

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 293 · function

```
bool FRDGPass::IsAsyncCompute() const
```

Результат определяет оператор == для левого операнда Pipeline и правого операнда ERHIPipeline::AsyncCompute.

AST · строки 293–296

```
295 Возвращает Pipeline == ERHIPipeline::AsyncCompute
```

<a id="sym-1524341"></a>

## FRDGPass::IsAsyncComputeBegin

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 298 · function

```
bool FRDGPass::IsAsyncComputeBegin() const
```

AST · строки 298–301

```
300 Возвращает bAsyncComputeBegin
```

<a id="sym-1524342"></a>

## FRDGPass::IsAsyncComputeEnd

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 303 · function

```
bool FRDGPass::IsAsyncComputeEnd() const
```

AST · строки 303–306

```
305 Возвращает bAsyncComputeEnd
```

<a id="sym-1524343"></a>

## FRDGPass::IsGraphicsFork

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 308 · function

```
bool FRDGPass::IsGraphicsFork() const
```

AST · строки 308–311

```
310 Возвращает bGraphicsFork
```

<a id="sym-1524344"></a>

## FRDGPass::IsGraphicsJoin

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 313 · function

```
bool FRDGPass::IsGraphicsJoin() const
```

AST · строки 313–316

```
315 Возвращает bGraphicsJoin
```

<a id="sym-1524345"></a>

## FRDGPass::IsCulled

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 318 · function

```
bool FRDGPass::IsCulled() const
```

AST · строки 318–321

```
320 Возвращает bCulled
```

<a id="sym-1524346"></a>

## FRDGPass::IsSentinel

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 323 · function

```
bool FRDGPass::IsSentinel() const
```

AST · строки 323–326

```
325 Возвращает bSentinel
```

<a id="sym-1524347"></a>

## FRDGPass::GetGraphicsForkPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 329 · function

```
FRDGPassHandle FRDGPass::GetGraphicsForkPass() const
```

AST · строки 329–332

```
331 Возвращает GraphicsForkPass
```

<a id="sym-1524348"></a>

## FRDGPass::GetGraphicsJoinPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 335 · function

```
FRDGPassHandle FRDGPass::GetGraphicsJoinPass() const
```

AST · строки 335–338

```
337 Возвращает GraphicsJoinPass
```

<a id="sym-1524349"></a>

## FRDGPass::GetScope

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 340 · function

```
FRDGScope const * FRDGPass::GetScope() const
```

AST · строки 340–343

```
342 Возвращает Scope
```

<a id="sym-1524350"></a>

## FRDGPass::GetGPUMask

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 345 · function

```
FRHIGPUMask FRDGPass::GetGPUMask() const
```

AST · строки 345–352

```
347 Ветка препроцессора — #if WITH_MGPU
348   Возвращает GPUMask
349   Ветка препроцессора — #else
350     Возвращает FRHIGPUMask()
```

<a id="sym-1524351"></a>

## FRDGPass::GetPrologueBarriersToBegin

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 355 · prototype

```
FRDGBarrierBatchBegin & FRDGPass::GetPrologueBarriersToBegin(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520567)

<a id="sym-1524352"></a>

## FRDGPass::GetEpilogueBarriersToBeginForGraphics

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 356 · prototype

```
FRDGBarrierBatchBegin & FRDGPass::GetEpilogueBarriersToBeginForGraphics(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520568)

<a id="sym-1524353"></a>

## FRDGPass::GetEpilogueBarriersToBeginForAsyncCompute

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 357 · prototype

```
FRDGBarrierBatchBegin & FRDGPass::GetEpilogueBarriersToBeginForAsyncCompute(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520569)

<a id="sym-1524354"></a>

## FRDGPass::GetEpilogueBarriersToBeginForAll

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 358 · prototype

```
FRDGBarrierBatchBegin & FRDGPass::GetEpilogueBarriersToBeginForAll(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520570)

<a id="sym-1524355"></a>

## FRDGPass::GetEpilogueBarriersToBeginFor

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 360 · function

```
FRDGBarrierBatchBegin & FRDGPass::GetEpilogueBarriersToBeginFor(FRDGAllocator & Allocator,FRDGTransitionCreateQueue & CreateQueue,ERHIPipeline PipelineForEnd)
```

Границы Ctags · строки 360–377

```
362 Выбор ветви — switch (PipelineForEnd)
364   Ветка default
365     Вызывает checkNoEntry()
368   Ветка ERHIPipeline::Graphics
369     Возвращает GetEpilogueBarriersToBeginForGraphics(Allocator, CreateQueue)
371   Ветка ERHIPipeline::AsyncCompute
372     Возвращает GetEpilogueBarriersToBeginForAsyncCompute(Allocator, CreateQueue)
374   Ветка ERHIPipeline::All
375     Возвращает GetEpilogueBarriersToBeginForAll(Allocator, CreateQueue)
```

<a id="sym-1524356"></a>

## FRDGPass::GetPrologueBarriersToEnd

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 379 · prototype

```
FRDGBarrierBatchEnd & FRDGPass::GetPrologueBarriersToEnd(FRDGAllocator & Allocator)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520571)

<a id="sym-1524357"></a>

## FRDGPass::GetEpilogueBarriersToEnd

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 380 · prototype

```
FRDGBarrierBatchEnd & FRDGPass::GetEpilogueBarriersToEnd(FRDGAllocator & Allocator)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520572)

<a id="sym-1524358"></a>

## FRDGPass::Execute

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 382 · function

```
void FRDGPass::Execute(FRHIComputeCommandList & RHICmdList)
```

AST · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-1524359"></a>

## FRDGPass::LaunchDispatchPassTasks

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 383 · function

```
void FRDGPass::LaunchDispatchPassTasks(FRDGDispatchPassBuilder & DispatchPassBuilder)
```

AST · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-1524360"></a>

## FRDGPass::IF_RDG_ENABLE_DEBUG

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 386 · prototype

```
FRDGPass::IF_RDG_ENABLE_DEBUG(FString FullPathIfDebug)
```

[Одноимённые определения макроса](macros.md#macro-624)

Комментарий исходника

```
When r.RDG.Debug is enabled, this will include a full namespace path with event scopes included.
```

<a id="sym-1524361"></a>

## FRDGPass::FTextureState::FTextureState

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 482 · prototype

```
FRDGPass::FTextureState::FTextureState()
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524362"></a>

## FRDGPass::FTextureState::FTextureState

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 484 · function

```
FRDGPass::FTextureState::FTextureState(FRDGTextureRef InTexture)
```

AST · строки 484–490

```
485 Инициализирует — : Texture(InTexture)
487 Объявляет — const uint32 SubresourceCount = Texture->GetSubresourceCount();
488 Вызывает State.SetNum(SubresourceCount)
489 Вызывает MergeState.SetNum(SubresourceCount)
```

<a id="sym-1524363"></a>

## FRDGPass::FBufferState::FBufferState

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 500 · prototype

```
FRDGPass::FBufferState::FBufferState()
```

Явное объявление · строки 500–500

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524364"></a>

## FRDGPass::FBufferState::FBufferState

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 502 · function

```
FRDGPass::FBufferState::FBufferState(FRDGBufferRef InBuffer)
```

AST · строки 502–504

```
503 Инициализирует — : Buffer(InBuffer)
504 Пустое тело функции.
```

<a id="sym-1524365"></a>

## FRDGPass::FExternalAccessOp::FExternalAccessOp

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 520 · prototype

```
FRDGPass::FExternalAccessOp::FExternalAccessOp()
```

Явное объявление · строки 520–520

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524366"></a>

## FRDGPass::FExternalAccessOp::FExternalAccessOp

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 522 · function

```
FRDGPass::FExternalAccessOp::FExternalAccessOp(FRDGViewableResource * InResource,FRDGViewableResource::EAccessMode InMode)
```

AST · строки 522–525

```
523 Инициализирует — : Resource(InResource) , Mode(InMode)
525 Пустое тело функции.
```

<a id="sym-1524367"></a>

## TRDGLambdaPass::TRDGLambdaPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 655 · function

```
TRDGLambdaPass::TRDGLambdaPass(FRDGEventName && InName,const FShaderParametersMetadata * InParameterMetadata,const ParameterStructType * InParameterStruct,ERDGPassFlags InPassFlags,ExecuteLambdaType && InExecuteLambda)
```

AST · строки 655–666

```
661 Инициализирует — : FRDGPass(MoveTemp(InName), FRDGParameterStruct(InParameterStruct, InParameterMetadata), InPassFlags, ExecuteLambdaTraits::TaskMode) , ExecuteLambda(MoveTemp(InExecuteLambda)) #if RDG_ENABLE_DEBUG , DebugParameterStruct(InParameterStruct)
666 Пустое тело функции.
```

<a id="sym-1524368"></a>

## TRDGLambdaPass::ExecuteLambdaFunc

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 671 · function

```
AUTORTFM_INFER void TRDGLambdaPass::ExecuteLambdaFunc(FRHIComputeCommandList & RHICmdList)
```

AST · строки 671–695

```
673 Если (ExecuteLambdaTraits::TaskMode == ERDGPassTaskMode::Async)
675   Если (ExecuteLambdaTraits::bIsPassArgValid)
677     Вызывает ExecuteLambda(this, FRDGAsyncTask(), static_cast<typename ExecuteLambdaTraits::TRHICommandList&>(RHICmdList))
679   Иначе
681     Вызывает ExecuteLambda(FRDGAsyncTask(), static_cast<typename ExecuteLambdaTraits::TRHICommandList&>(RHICmdList))
684 Иначе
686   Если (ExecuteLambdaTraits::bIsPassArgValid)
688     Вызывает ExecuteLambda(this, static_cast<typename ExecuteLambdaTraits::TRHICommandList&>(RHICmdList))
690   Иначе
692     Вызывает ExecuteLambda(static_cast<typename ExecuteLambdaTraits::TRHICommandList&>(RHICmdList))
```

<a id="sym-1524369"></a>

## TRDGLambdaPass::Execute

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 697 · function

```
AUTORTFM_INFER void TRDGLambdaPass::Execute(FRHIComputeCommandList & RHICmdList)
```

AST · строки 697–708

```
699 Ветка препроцессора — #if !USE_NULL_RHI
700   Вызывает DECLARE_CYCLE_STAT_WITH_FLAGS(TEXT("FRDGPass Execute"), STAT_FRDGPass_Execute, STATGROUP_RHI, EStatFlags::Verbose)
702   Вызывает SCOPE_CYCLE_COUNTER(STAT_FRDGPass_Execute)
703   Вызывает RHICmdList.SetStaticUniformBuffers(ParameterStruct.GetStaticUniformBuffers())
704   Вызывает ExecuteLambdaFunc(static_cast<typename ExecuteLambdaTraits::TRHICommandList&>(RHICmdList))
705   Ветка препроцессора — #else
706     Вызывает checkNoEntry()
```

<a id="sym-1524370"></a>

## TRDGLambdaPass::IF_RDG_ENABLE_DEBUG

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 712 · prototype

```
TRDGLambdaPass::IF_RDG_ENABLE_DEBUG(const ParameterStructType * DebugParameterStruct)
```

[Одноимённые определения макроса](macros.md#macro-624)

<a id="sym-1524371"></a>

## FRDGDispatchPass::FRDGDispatchPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 719 · function

```
FRDGDispatchPass::FRDGDispatchPass(FRDGEventName && InName,FRDGParameterStruct InParameterStruct,ERDGPassFlags InFlags)
```

AST · строки 719–723

```
720 Инициализирует — : FRDGPass(MoveTemp(InName), InParameterStruct, InFlags, ERDGPassTaskMode::Async)
722 Записывает в bDispatchPass значение 1
```

<a id="sym-1524372"></a>

## FRDGDispatchPass::Execute

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 726 · function

```
void FRDGDispatchPass::Execute(FRHIComputeCommandList & RHICmdList)
```

AST · строки 726–729

```
728 Вызывает RHICmdList.GetAsImmediate().QueueAsyncCommandListSubmit(MoveTemp(CommandLists))
```

<a id="sym-1524373"></a>

## FRDGDispatchPassBuilder::CreateCommandList

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 742 · prototype

```
FRHICommandList * FRDGDispatchPassBuilder::CreateCommandList()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520553)

Комментарий исходника

```
Create a new command list to record into and inserts it. Call FinishRecording() on the task when done.
```

<a id="sym-1524374"></a>

## FRDGDispatchPassBuilder::AddPrerequisite

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 745 · prototype

```
void FRDGDispatchPassBuilder::AddPrerequisite(const UE::Tasks::FTask & Task)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520554)

Комментарий исходника

```
Adds a task that the graph will wait on during execution, alongside other async execution tasks.
```

<a id="sym-1524375"></a>

## FRDGDispatchPassBuilder::FRDGDispatchPassBuilder

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 748 · function

```
FRDGDispatchPassBuilder::FRDGDispatchPassBuilder(FRDGDispatchPass * InPass)
```

AST · строки 748–756

```
749 Инициализирует — : Pass(InPass) , StaticUniformBuffers(Pass->ParameterStruct.GetStaticUniformBuffers())
752 Если (Pass->ParameterStruct.HasRenderTargets())
754   Записывает в RenderPassInfo значение MakeShared<FRHIParallelRenderPassInfo, ESPMode::ThreadSafe>(Pass->ParameterStruct.GetRenderPassInfo(), TEXT("DispatchPass"))
```

<a id="sym-1524376"></a>

## FRDGDispatchPassBuilder::Finish

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 758 · prototype

```
void FRDGDispatchPassBuilder::Finish()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520555)

<a id="sym-1524377"></a>

## TRDGDispatchPass::TRDGDispatchPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 779 · function

```
TRDGDispatchPass::TRDGDispatchPass(FRDGEventName && InName,const FShaderParametersMetadata * InParameterMetadata,const ParameterStructType * InParameterStruct,ERDGPassFlags InPassFlags,LaunchLambdaType && InLaunchLambda)
```

AST · строки 779–790

```
785 Инициализирует — : FRDGDispatchPass(MoveTemp(InName), FRDGParameterStruct(InParameterStruct, InParameterMetadata), InPassFlags) , LaunchLambda(MoveTemp(InLaunchLambda)) #if RDG_ENABLE_DEBUG , DebugParameterStruct(InParameterStruct)
790 Пустое тело функции.
```

<a id="sym-1524378"></a>

## TRDGDispatchPass::LaunchDispatchPassTasks

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 795 · function

```
void TRDGDispatchPass::LaunchDispatchPassTasks(FRDGDispatchPassBuilder & DispatchPassBuilder)
```

Передаёт управление LaunchLambda с аргументами DispatchPassBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает LaunchLambda(DispatchPassBuilder)
```

<a id="sym-1524379"></a>

## TRDGDispatchPass::IF_RDG_ENABLE_DEBUG

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 800 · prototype

```
TRDGDispatchPass::IF_RDG_ENABLE_DEBUG(const ParameterStructType * DebugParameterStruct)
```

[Одноимённые определения макроса](macros.md#macro-624)

<a id="sym-1524380"></a>

## TRDGEmptyLambdaPass::TRDGEmptyLambdaPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 808 · function

```
TRDGEmptyLambdaPass::TRDGEmptyLambdaPass(FRDGEventName && InName,ERDGPassFlags InPassFlags,ExecuteLambdaType && InExecuteLambda)
```

AST · строки 808–810

```
809 Инициализирует — : TRDGLambdaPass<FEmptyShaderParameters, ExecuteLambdaType>(MoveTemp(InName), FEmptyShaderParameters::FTypeInfo::GetStructMetadata(), &EmptyShaderParameters, InPassFlags, MoveTemp(InExecuteLambda))
810 Пустое тело функции.
```

<a id="sym-1524381"></a>

## FRDGSentinelPass::FRDGSentinelPass

Source/Runtime/RenderCore/Public/RenderGraphPass.h, строка 825 · function

```
FRDGSentinelPass::FRDGSentinelPass(FRDGEventName && Name,ERDGPassFlags InPassFlagsToAdd=ERDGPassFlags::None)
```

AST · строки 825–829

```
826 Инициализирует — : FRDGPass(MoveTemp(Name), FRDGParameterStruct(&EmptyShaderParameters, FEmptyShaderParameters::FTypeInfo::GetStructMetadata()), ERDGPassFlags::NeverCull | InPassFlagsToAdd, ERDGPassTaskMode::Async)
828 Записывает в bSentinel значение 1
```

<a id="sym-1524382"></a>

## FRDGSubresourceState::IsTransitionRequired

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 75 · prototype

```
bool FRDGSubresourceState::IsTransitionRequired(const FRDGSubresourceState & Previous,const FRDGSubresourceState & Next)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520722)

Комментарий исходника

```
Given a before and after state, returns whether a resource barrier is required.
```

<a id="sym-1524383"></a>

## FRDGSubresourceState::IsMergeAllowed

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 78 · prototype

```
bool FRDGSubresourceState::IsMergeAllowed(ERDGViewableResourceType ResourceType,const FRDGSubresourceState & Previous,const FRDGSubresourceState & Next)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520721)

Комментарий исходника

```
Given a before and after state, returns whether they can be merged into a single state.
```

<a id="sym-1524384"></a>

## FRDGSubresourceState::FRDGSubresourceState

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 80 · prototype

```
FRDGSubresourceState::FRDGSubresourceState()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524385"></a>

## FRDGSubresourceState::FRDGSubresourceState

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 82 · function

```
FRDGSubresourceState::FRDGSubresourceState(ERHIAccess InAccess)
```

AST · строки 82–84

```
83 Инициализирует — : Access(InAccess)
84 Пустое тело функции.
```

<a id="sym-1524386"></a>

## FRDGSubresourceState::FRDGSubresourceState

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 86 · function

```
FRDGSubresourceState::FRDGSubresourceState(ERHIPipeline Pipeline,FRDGPassHandle PassHandle)
```

Передаёт управление SetPass с аргументами Pipeline, PassHandle. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает SetPass(Pipeline, PassHandle)
```

<a id="sym-1524387"></a>

## FRDGSubresourceState::SetPass

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 92 · prototype

```
void FRDGSubresourceState::SetPass(ERHIPipeline Pipeline,FRDGPassHandle PassHandle)
```

Комментарий исходника

```
Initializes the first and last pass and the pipeline. Clears any other pass state.
```

<a id="sym-1524388"></a>

## FRDGSubresourceState::Validate

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 95 · prototype

```
void FRDGSubresourceState::Validate()
```

[Разбор связанной реализации](symbols-1525.md#sym-1524557)

Комментарий исходника

```
Validates that the state is in a correct configuration for use.
```

<a id="sym-1524389"></a>

## FRDGSubresourceState::IsUsedBy

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 98 · prototype

```
bool FRDGSubresourceState::IsUsedBy(ERHIPipeline Pipeline) const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524558)

Комментарий исходника

```
Returns whether the state is used by the pipeline.
```

<a id="sym-1524390"></a>

## FRDGSubresourceState::GetLastPass

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 101 · prototype

```
FRDGPassHandle FRDGSubresourceState::GetLastPass() const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524559)

Комментарий исходника

```
Returns the last pass across either pipe.
```

<a id="sym-1524391"></a>

## FRDGSubresourceState::GetFirstPass

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 104 · prototype

```
FRDGPassHandle FRDGSubresourceState::GetFirstPass() const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524560)

Комментарий исходника

```
Returns the first pass across either pipe.
```

<a id="sym-1524392"></a>

## FRDGSubresourceState::GetPipelines

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 107 · prototype

```
ERHIPipeline FRDGSubresourceState::GetPipelines() const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524561)

Комментарий исходника

```
Returns the pipeline mask this state is used on.
```

<a id="sym-1524393"></a>

## FRDGResource::FRDGResource

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 137 · prototype

```
FRDGResource::FRDGResource(const FRDGResource &)
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1524394"></a>

## FRDGResource::~FRDGResource

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 138 · prototype

```
FRDGResource::~FRDGResource()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524395"></a>

## FRDGResource::MarkResourceAsUsed

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 148 · prototype

```
void FRDGResource::MarkResourceAsUsed()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1521.md#sym-1520817) · [вариант 2](symbols-1525.md#sym-1524396)

Употребления имени в той же области · [строка 56](symbols-1521.md#sym-1520819)

<a id="sym-1524396"></a>

## FRDGResource::MarkResourceAsUsed

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 150 · function

```
void FRDGResource::MarkResourceAsUsed()
```

Внешние ветви препроцессора по исходному тексту

```
#if RDG_ENABLE_DEBUG → #else
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1524397"></a>

## FRDGResource::GetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 153 · function

```
FRHIResource * FRDGResource::GetRHI() const
```

AST · строки 153–157

```
155 Вызывает IF_RDG_ENABLE_DEBUG(ValidateRHIAccess())
156 Возвращает ResourceRHI
```

<a id="sym-1524398"></a>

## FRDGResource::GetRHIUnchecked

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 161 · function

```
FRHIResource * FRDGResource::GetRHIUnchecked() const
```

AST · строки 161–164

```
163 Возвращает ResourceRHI
```

<a id="sym-1524399"></a>

## FRDGResource::FRDGResource

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 167 · function

```
FRDGResource::FRDGResource(const TCHAR * InName)
```

AST · строки 167–172

```
168 Инициализирует — : Name(InName) #if RDG_ENABLE_DEBUG , bAllowRHIAccess(0)
172 Пустое тело функции.
```

<a id="sym-1524400"></a>

## FRDGResource::HasRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 174 · function

```
bool FRDGResource::HasRHI() const
```

Результат определяет оператор != для левого операнда ResourceRHI и правого операнда nullptr.

AST · строки 174–177

```
176 Возвращает ResourceRHI != nullptr
```

<a id="sym-1524401"></a>

## FRDGResource::ValidateRHIAccess

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 182 · prototype

```
void FRDGResource::ValidateRHIAccess() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520818)

<a id="sym-1524402"></a>

## FRDGUniformBuffer::~FRDGUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 200 · prototype

```
FRDGUniformBuffer::~FRDGUniformBuffer()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520725)

<a id="sym-1524403"></a>

## FRDGUniformBuffer::GetParameters

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 202 · function

```
const FRDGParameterStruct & FRDGUniformBuffer::GetParameters() const
```

Границы Ctags · строки 202–205

```
204 Возвращает ParameterStruct
```

<a id="sym-1524404"></a>

## FRDGUniformBuffer::GetLayoutName

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 207 · function

```
const TCHAR * FRDGUniformBuffer::GetLayoutName() const
```

AST · строки 207–210

```
209 Возвращает *ParameterStruct.GetLayout().GetDebugName()
```

<a id="sym-1524405"></a>

## FRDGUniformBuffer::MarkResourceAsUsed

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 213 · prototype

```
void FRDGUniformBuffer::MarkResourceAsUsed()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1521.md#sym-1520819) · [вариант 2](symbols-1525.md#sym-1524406)

<a id="sym-1524406"></a>

## FRDGUniformBuffer::MarkResourceAsUsed

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 215 · function

```
void FRDGUniformBuffer::MarkResourceAsUsed()
```

Внешние ветви препроцессора по исходному тексту

```
#if RDG_ENABLE_DEBUG → #else
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1524407"></a>

## FRDGUniformBuffer::GetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 221 · function

```
FRHIUniformBuffer * FRDGUniformBuffer::GetRHI() const
```

AST · строки 221–224

```
223 Возвращает static_cast<FRHIUniformBuffer*>(FRDGResource::GetRHI())
```

<a id="sym-1524408"></a>

## FRDGUniformBuffer::GetRHIUnchecked

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 228 · function

```
FRHIUniformBuffer * FRDGUniformBuffer::GetRHIUnchecked() const
```

AST · строки 228–231

```
230 Возвращает static_cast<FRHIUniformBuffer*>(FRDGResource::GetRHIUnchecked())
```

<a id="sym-1524409"></a>

## FRDGUniformBuffer::FRDGUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 235 · function

```
FRDGUniformBuffer::FRDGUniformBuffer(const TParameterStruct * InParameters,const TCHAR * InName)
```

AST · строки 235–238

```
236 Инициализирует — : FRDGResource(InName) , ParameterStruct(InParameters, TParameterStruct::FTypeInfo::GetStructMetadata())
238 Пустое тело функции.
```

<a id="sym-1524410"></a>

## FRDGUniformBuffer::InitRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 241 · prototype

```
void FRDGUniformBuffer::InitRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520726)

<a id="sym-1524411"></a>

## TRDGUniformBuffer::~TRDGUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 257 · prototype

```
TRDGUniformBuffer::~TRDGUniformBuffer()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524412"></a>

## TRDGUniformBuffer::GetParameters

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 259 · function

```
const TRDGParameterStruct<ParameterStructType> & TRDGUniformBuffer::GetParameters() const
```

Границы Ctags · строки 259–262

```
261 Возвращает static_cast<const TRDGParameterStruct<ParameterStructType>&>(FRDGUniformBuffer::GetParameters())
```

<a id="sym-1524413"></a>

## TRDGUniformBuffer::GetContents

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 264 · function

```
const ParameterStructType * TRDGUniformBuffer::GetContents() const
```

AST · строки 264–267

```
266 Возвращает Parameters
```

<a id="sym-1524414"></a>

## TRDGUniformBuffer::GetRHIRef

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 269 · function

```
TUniformBufferRef<ParameterStructType> TRDGUniformBuffer::GetRHIRef() const
```

AST · строки 269–272

```
271 Возвращает TUniformBufferRef<ParameterStructType>(GetRHI())
```

<a id="sym-1524415"></a>

## TRDGUniformBuffer::operator ->

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 274 · function

```
const ParameterStructType * TRDGUniformBuffer::operator ->() const
```

AST · строки 274–277

```
276 Возвращает Parameters
```

<a id="sym-1524416"></a>

## TRDGUniformBuffer::TRDGUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 280 · function

```
TRDGUniformBuffer::TRDGUniformBuffer(const ParameterStructType * InParameters,const TCHAR * InName)
```

AST · строки 280–283

```
281 Инициализирует — : FRDGUniformBuffer(InParameters, InName) , Parameters(InParameters)
283 Пустое тело функции.
```

<a id="sym-1524417"></a>

## FRDGViewableResource::~FRDGViewableResource

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 298 · function

```
FRDGViewableResource::~FRDGViewableResource()
```

AST · строки 298–304

```
300 Если (bHeapAllocatedDebugName)
302   Операция — delete[] Name
```

<a id="sym-1524418"></a>

## FRDGViewableResource::IsExternal

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 311 · function

```
bool FRDGViewableResource::IsExternal() const
```

AST · строки 311–314

```
313 Возвращает bExternal
```

<a id="sym-1524419"></a>

## FRDGViewableResource::IsExtracted

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 317 · function

```
bool FRDGViewableResource::IsExtracted() const
```

AST · строки 317–320

```
319 Возвращает bExtracted
```

<a id="sym-1524420"></a>

## FRDGViewableResource::HasBeenProduced

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 325 · function

```
bool FRDGViewableResource::HasBeenProduced() const
```

AST · строки 325–328

```
327 Возвращает bProduced
```

<a id="sym-1524421"></a>

## FRDGViewableResource::SetOwnerName

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 330 · function

```
void FRDGViewableResource::SetOwnerName(const FName & InOwnerName)
```

AST · строки 330–335

```
332 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
333   Записывает в OwnerName значение InOwnerName
```

<a id="sym-1524422"></a>

## FRDGViewableResource::SetDebugNameIsHeapAllocated

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 338 · function

```
void FRDGViewableResource::SetDebugNameIsHeapAllocated()
```

Выполняет присваивание bHeapAllocatedDebugName из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 338–341

```
340 Записывает в bHeapAllocatedDebugName значение 1
```

<a id="sym-1524423"></a>

## FRDGViewableResource::IsDebugNameHeapAllocated

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 344 · function

```
bool FRDGViewableResource::IsDebugNameHeapAllocated() const
```

AST · строки 344–351

```
346 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
347   Возвращает bHeapAllocatedDebugName
348   Ветка препроцессора — #else
349     Возвращает false
```

<a id="sym-1524424"></a>

## FRDGViewableResource::FRDGViewableResource

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 354 · prototype

```
FRDGViewableResource::FRDGViewableResource(const TCHAR * InName,ERDGViewableResourceType InType,bool bSkipTracking,bool bImmediateFirstBarrier)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520720)

<a id="sym-1524425"></a>

## FRDGViewableResource::IsCullRoot

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 356 · function

```
bool FRDGViewableResource::IsCullRoot() const
```

AST · строки 356–359

```
358 Возвращает bExternal || bExtracted
```

<a id="sym-1524426"></a>

## FRDGViewableResource::FAccessModeState::IsExternalAccess

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 419 · function

```
bool FRDGViewableResource::FAccessModeState::IsExternalAccess() const
```

Результат определяет оператор == для левого операнда ActiveMode и правого операнда EAccessMode::External.

AST · строки 419–419

```
419 Возвращает ActiveMode == EAccessMode::External
```

<a id="sym-1524427"></a>

## FRDGViewableResource::FAccessModeState::FAccessModeState

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 421 · function

```
FRDGViewableResource::FAccessModeState::FAccessModeState()
```

AST · строки 421–426

```
422 Инициализирует — : Pipelines(ERHIPipeline::None) , Mode(EAccessMode::Internal) , bLocked(0) , bQueued(0)
426 Пустое тело функции.
```

<a id="sym-1524428"></a>

## FRDGViewableResource::SetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 459 · function

```
void FRDGViewableResource::SetRHI(FRHIResource * Resource)
```

AST · строки 459–467

```
461 Вызывает check(!ResourceRHI)
462 Записывает в ResourceRHI значение Resource
464 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
465   Вызывает ResourceRHI->SetOwnerName(OwnerName)
```

<a id="sym-1524429"></a>

## FRDGViewableResource::SetExternalAccessMode

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 469 · function

```
void FRDGViewableResource::SetExternalAccessMode(ERHIAccess InAccess,ERHIPipeline InPipelines)
```

AST · строки 469–478

```
471 Вызывает check(!AccessModeState.bLocked)
473 Записывает в AccessModeState.Mode значение EAccessMode::External
474 Записывает в AccessModeState.Access значение InAccess
475 Записывает в AccessModeState.Pipelines значение InPipelines
477 Записывает в EpilogueAccess значение InAccess
```

<a id="sym-1524430"></a>

## FRDGView::GetParent

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 508 · prototype

```
FRDGViewableResource * FRDGView::GetParent() const
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1524431"></a>

## FRDGView::GetParentType

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 510 · function

```
ERDGViewableResourceType FRDGView::GetParentType() const
```

AST · строки 510–513

```
512 Возвращает ::GetParentType(Type)
```

<a id="sym-1524432"></a>

## FRDGView::GetHandle

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 515 · function

```
FRDGViewHandle FRDGView::GetHandle() const
```

AST · строки 515–518

```
517 Возвращает Handle
```

<a id="sym-1524433"></a>

## FRDGView::FRDGView

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 521 · function

```
FRDGView::FRDGView(const TCHAR * Name,ERDGViewType InType)
```

AST · строки 521–524

```
522 Инициализирует — : FRDGResource(Name) , Type(InType)
524 Пустое тело функции.
```

<a id="sym-1524434"></a>

## Translate

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 536 · prototype

```
FRDGTextureDesc Translate(const FPooledRenderTargetDesc & InDesc)
```

Комментарий исходника

```
Translates from a pooled render target descriptor to an RDG texture descriptor.
```

<a id="sym-1524435"></a>

## Translate

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 539 · prototype

```
FPooledRenderTargetDesc Translate(const FRHITextureDesc & InDesc)
```

Комментарий исходника

```
Translates from an RHI/RDG texture descriptor to a pooled render target descriptor.
```

<a id="sym-1524436"></a>

## FRDGPooledTexture::FRDGPooledTexture

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 545 · function

```
FRDGPooledTexture::FRDGPooledTexture(FRHITexture * InTexture)
```

AST · строки 545–549

```
546 Инициализирует — : Texture(InTexture)
548 Вызывает Fences.Emplace()
```

<a id="sym-1524437"></a>

## FRDGPooledTexture::GetOrCreateUAV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 552 · function

```
FRHIUnorderedAccessView * FRDGPooledTexture::GetOrCreateUAV(FRHICommandListBase & RHICmdList,const FRHITextureUAVCreateInfo & UAVDesc)
```

Возвращает результат ViewCache.GetOrCreateUAV с аргументами RHICmdList, Texture, UAVDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает ViewCache.GetOrCreateUAV(RHICmdList, Texture, UAVDesc)
```

<a id="sym-1524438"></a>

## FRDGPooledTexture::GetOrCreateSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 555 · function

```
FRHIShaderResourceView * FRDGPooledTexture::GetOrCreateSRV(FRHICommandListBase & RHICmdList,const FRHITextureSRVCreateInfo & SRVDesc)
```

Возвращает результат ViewCache.GetOrCreateSRV с аргументами RHICmdList, Texture, SRVDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–555

```
555 Возвращает ViewCache.GetOrCreateSRV(RHICmdList, Texture, SRVDesc)
```

<a id="sym-1524439"></a>

## FRDGPooledTexture::GetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 557 · function

```
FRHITexture * FRDGPooledTexture::GetRHI() const
```

AST · строки 557–557

```
557 Возвращает Texture
```

<a id="sym-1524440"></a>

## FRDGTexture::GetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 582 · function

```
FRHITexture * FRDGTexture::GetRHI() const
```

AST · строки 582–585

```
584 Возвращает static_cast<FRHITexture*>(FRDGResource::GetRHI())
```

<a id="sym-1524441"></a>

## FRDGTexture::GetRHIUnchecked

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 590 · function

```
FRHITexture * FRDGTexture::GetRHIUnchecked() const
```

AST · строки 590–593

```
592 Возвращает static_cast<FRHITexture*>(FRDGResource::GetRHIUnchecked())
```

<a id="sym-1524442"></a>

## FRDGTexture::GetHandle

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 595 · function

```
FRDGTextureHandle FRDGTexture::GetHandle() const
```

AST · строки 595–598

```
597 Возвращает Handle
```

<a id="sym-1524443"></a>

## FRDGTexture::GetSubresourceLayout

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 600 · function

```
FRDGTextureSubresourceLayout FRDGTexture::GetSubresourceLayout() const
```

AST · строки 600–603

```
602 Возвращает Layout
```

<a id="sym-1524444"></a>

## FRDGTexture::GetSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 605 · function

```
FRDGTextureSubresourceRange FRDGTexture::GetSubresourceRange() const
```

AST · строки 605–608

```
607 Возвращает WholeRange
```

<a id="sym-1524445"></a>

## FRDGTexture::GetSubresourceCount

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 610 · function

```
uint32 FRDGTexture::GetSubresourceCount() const
```

AST · строки 610–613

```
612 Возвращает SubresourceCount
```

<a id="sym-1524446"></a>

## FRDGTexture::GetSubresource

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 615 · function

```
FRDGTextureSubresource FRDGTexture::GetSubresource(uint32 SubresourceIndex) const
```

Возвращает результат Layout.GetSubresource с аргументами SubresourceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает Layout.GetSubresource(SubresourceIndex)
```

<a id="sym-1524447"></a>

## FRDGTexture::GetSubresourceRangeSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 620 · prototype

```
FRDGTextureSubresourceRange FRDGTexture::GetSubresourceRangeSRV() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520727)

<a id="sym-1524448"></a>

## FRDGTexture::IsCulled

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 622 · function

```
bool FRDGTexture::IsCulled() const
```

Результат определяет оператор == для левого операнда ReferenceCount и правого операнда 0.

AST · строки 622–625

```
624 Возвращает ReferenceCount == 0
```

<a id="sym-1524449"></a>

## FRDGTexture::FRDGTexture

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 628 · prototype

```
FRDGTexture::FRDGTexture(const TCHAR * InName,const FRDGTextureDesc & InDesc,ERDGTextureFlags InFlags)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520717)

<a id="sym-1524450"></a>

## FRDGTexture::EncloseVisualizeExtent

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 669 · function

```
void FRDGTexture::EncloseVisualizeExtent(const FIntPoint & Point)
```

AST · строки 669–673

```
671 Записывает в VisualizeTextureExtent.X значение FMath::Max(VisualizeTextureExtent.X, Point.X)
672 Записывает в VisualizeTextureExtent.Y значение FMath::Max(VisualizeTextureExtent.Y, Point.Y)
```

<a id="sym-1524451"></a>

## FRDGTexture::GetVisualizeExtent

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 674 · function

```
FIntPoint FRDGTexture::GetVisualizeExtent() const
```

AST · строки 674–677

```
676 Возвращает VisualizeTextureExtent
```

<a id="sym-1524452"></a>

## FRDGShaderResourceView::GetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 701 · function

```
FRHIShaderResourceView * FRDGShaderResourceView::GetRHI() const
```

AST · строки 701–704

```
703 Возвращает static_cast<FRHIShaderResourceView*>(FRDGResource::GetRHI())
```

<a id="sym-1524453"></a>

## FRDGShaderResourceView::FRDGShaderResourceView

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 707 · function

```
FRDGShaderResourceView::FRDGShaderResourceView(const TCHAR * InName,ERDGViewType InType)
```

AST · строки 707–709

```
708 Инициализирует — : FRDGView(InName, InType)
709 Пустое тело функции.
```

<a id="sym-1524454"></a>

## FRDGShaderResourceView::GetRHIUnchecked

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 712 · function

```
FRHIShaderResourceView * FRDGShaderResourceView::GetRHIUnchecked() const
```

AST · строки 712–715

```
714 Возвращает static_cast<FRHIShaderResourceView*>(FRDGResource::GetRHIUnchecked())
```

<a id="sym-1524455"></a>

## FRDGUnorderedAccessView::GetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 726 · function

```
FRHIUnorderedAccessView * FRDGUnorderedAccessView::GetRHI() const
```

AST · строки 726–729

```
728 Возвращает static_cast<FRHIUnorderedAccessView*>(FRDGResource::GetRHI())
```

<a id="sym-1524456"></a>

## FRDGUnorderedAccessView::FRDGUnorderedAccessView

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 732 · function

```
FRDGUnorderedAccessView::FRDGUnorderedAccessView(const TCHAR * InName,ERDGViewType InType,ERDGUnorderedAccessViewFlags InFlags)
```

AST · строки 732–735

```
733 Инициализирует — : FRDGView(InName, InType) , Flags(InFlags)
735 Пустое тело функции.
```

<a id="sym-1524457"></a>

## FRDGUnorderedAccessView::GetRHIUnchecked

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 738 · function

```
FRHIUnorderedAccessView * FRDGUnorderedAccessView::GetRHIUnchecked() const
```

AST · строки 738–741

```
740 Возвращает static_cast<FRHIUnorderedAccessView*>(FRDGResource::GetRHIUnchecked())
```

<a id="sym-1524458"></a>

## FRDGTextureSRVDesc::FRDGTextureSRVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 749 · prototype

```
FRDGTextureSRVDesc::FRDGTextureSRVDesc()
```

Явное объявление · строки 749–749

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524459"></a>

## FRDGTextureSRVDesc::FRDGTextureSRVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 751 · function

```
FRDGTextureSRVDesc::FRDGTextureSRVDesc(FRDGTexture * InTexture)
```

AST · строки 751–759

```
753 Записывает в Texture значение InTexture
754 Записывает в NumMipLevels значение InTexture->Desc.NumMips
755 Если (InTexture->Desc.IsTextureArray())
757   Записывает в NumArraySlices значение InTexture->Desc.ArraySize
```

<a id="sym-1524460"></a>

## FRDGTextureSRVDesc::Create

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 762 · function

```
FRDGTextureSRVDesc FRDGTextureSRVDesc::Create(FRDGTextureRef Texture)
```

Возвращает результат FRDGTextureSRVDesc с аргументами Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 762–765

```
764 Возвращает FRDGTextureSRVDesc(Texture)
```

<a id="sym-1524461"></a>

## FRDGTextureSRVDesc::CreateForMipLevel

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 768 · function

```
FRDGTextureSRVDesc FRDGTextureSRVDesc::CreateForMipLevel(FRDGTextureRef Texture,int32 MipLevel)
```

AST · строки 768–775

```
770 Вызывает check(MipLevel >= -1 && MipLevel <= TNumericLimits<int8>::Max())
771 Объявляет — FRDGTextureSRVDesc Desc = FRDGTextureSRVDesc::Create(Texture);
772 Записывает в Desc.MipLevel значение (int8)MipLevel
773 Записывает в Desc.NumMipLevels значение 1
774 Возвращает Desc
```

<a id="sym-1524462"></a>

## FRDGTextureSRVDesc::CreateForSlice

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 778 · function

```
FRDGTextureSRVDesc FRDGTextureSRVDesc::CreateForSlice(FRDGTextureRef Texture,int32 SliceIndex)
```

AST · строки 778–790

```
780 Вызывает check(Texture)
781 Вызывает check(Texture->Desc.Dimension == ETextureDimension::Texture2DArray)
782 Вызывает check(SliceIndex >= 0 && SliceIndex < Texture->Desc.ArraySize)
784 Объявляет — FRDGTextureSRVDesc Desc = FRDGTextureSRVDesc::Create(Texture);
785 Записывает в Desc.FirstArraySlice значение (uint16)SliceIndex
786 Записывает в Desc.NumArraySlices значение 1
787 Записывает в Desc.DimensionOverride значение ETextureDimension::Texture2D
789 Возвращает Desc
```

<a id="sym-1524463"></a>

## FRDGTextureSRVDesc::CreateWithPixelFormat

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 793 · function

```
FRDGTextureSRVDesc FRDGTextureSRVDesc::CreateWithPixelFormat(FRDGTextureRef Texture,EPixelFormat PixelFormat)
```

AST · строки 793–798

```
795 Объявляет — FRDGTextureSRVDesc Desc = FRDGTextureSRVDesc::Create(Texture);
796 Записывает в Desc.Format значение PixelFormat
797 Возвращает Desc
```

<a id="sym-1524464"></a>

## FRDGTextureSRVDesc::CreateForMetaData

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 801 · function

```
FRDGTextureSRVDesc FRDGTextureSRVDesc::CreateForMetaData(FRDGTextureRef Texture,ERDGTextureMetaDataAccess MetaData)
```

AST · строки 801–806

```
803 Объявляет — FRDGTextureSRVDesc Desc = FRDGTextureSRVDesc::Create(Texture);
804 Записывает в Desc.MetaData значение MetaData
805 Возвращает Desc
```

<a id="sym-1524465"></a>

## FRDGTextureSRVDesc::operator ==

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 808 · function

```
bool FRDGTextureSRVDesc::operator ==(const FRDGTextureSRVDesc & Other) const
```

AST · строки 808–811

```
810 Возвращает Texture == Other.Texture && FRHITextureSRVCreateInfo::operator==(Other)
```

<a id="sym-1524466"></a>

## FRDGTextureSRVDesc::operator !=

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 813 · function

```
bool FRDGTextureSRVDesc::operator !=(const FRDGTextureSRVDesc & Other) const
```

AST · строки 813–816

```
815 Возвращает !(*this == Other)
```

<a id="sym-1524467"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 818 · function

```
uint32 GetTypeHash(const FRDGTextureSRVDesc & Desc)
```

AST · строки 818–821

```
820 Возвращает HashCombine(GetTypeHash(static_cast<const FRHITextureSRVCreateInfo&>(Desc)), GetTypeHash(Desc.Texture))
```

<a id="sym-1524468"></a>

## FRDGTextureSRVDesc::IsValid

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 824 · function

```
bool FRDGTextureSRVDesc::IsValid() const
```

AST · строки 824–831

```
826 Если (!Texture)
828   Возвращает false
830 Возвращает FRHITextureSRVCreateInfo::Validate(Texture->Desc, *this, Texture->Name, /* bFatal = */ false)
```

<a id="sym-1524469"></a>

## FRDGTextureSRV::GetParent

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 846 · function

```
FRDGTextureRef FRDGTextureSRV::GetParent() const
```

AST · строки 846–849

```
848 Возвращает Desc.Texture
```

<a id="sym-1524470"></a>

## FRDGTextureSRV::GetSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 851 · prototype

```
FRDGTextureSubresourceRange FRDGTextureSRV::GetSubresourceRange() const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524565)

<a id="sym-1524471"></a>

## FRDGTextureSRV::FRDGTextureSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 854 · function

```
FRDGTextureSRV::FRDGTextureSRV(const TCHAR * InName,const FRDGTextureSRVDesc & InDesc)
```

AST · строки 854–857

```
855 Инициализирует — : FRDGShaderResourceView(InName, ERDGViewType::TextureSRV) , Desc(InDesc)
857 Пустое тело функции.
```

<a id="sym-1524472"></a>

## FRDGTextureUAVDesc::FRDGTextureUAVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 869 · prototype

```
FRDGTextureUAVDesc::FRDGTextureUAVDesc()
```

Явное объявление · строки 869–869

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524473"></a>

## FRDGTextureUAVDesc::FRDGTextureUAVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 871 · function

```
FRDGTextureUAVDesc::FRDGTextureUAVDesc(FRDGTextureRef InTexture,uint8 InMipLevel=0,EPixelFormat InFormat=PF_Unknown,uint16 InFirstArraySlice=0,uint16 InNumArraySlices=0)
```

AST · строки 871–874

```
872 Инициализирует — : FRHITextureUAVCreateInfo(InMipLevel, InFormat != PF_Unknown ? InFormat : InTexture->Desc.UAVFormat, InFirstArraySlice, InNumArraySlices) , Texture(InTexture)
874 Пустое тело функции.
```

<a id="sym-1524474"></a>

## FRDGTextureUAVDesc::CreateForMetaData

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 877 · function

```
FRDGTextureUAVDesc FRDGTextureUAVDesc::CreateForMetaData(FRDGTextureRef Texture,ERDGTextureMetaDataAccess MetaData)
```

AST · строки 877–882

```
879 Объявляет — FRDGTextureUAVDesc Desc = FRDGTextureUAVDesc(Texture, 0);
880 Записывает в Desc.MetaData значение MetaData
881 Возвращает Desc
```

<a id="sym-1524475"></a>

## FRDGTextureUAVDesc::operator ==

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 884 · function

```
bool FRDGTextureUAVDesc::operator ==(const FRDGTextureUAVDesc & Other) const
```

AST · строки 884–887

```
886 Возвращает Texture == Other.Texture && FRHITextureUAVCreateInfo::operator==(Other)
```

<a id="sym-1524476"></a>

## FRDGTextureUAVDesc::operator !=

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 889 · function

```
bool FRDGTextureUAVDesc::operator !=(const FRDGTextureUAVDesc & Other) const
```

AST · строки 889–892

```
891 Возвращает !(*this == Other)
```

<a id="sym-1524477"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 894 · function

```
uint32 GetTypeHash(const FRDGTextureUAVDesc & Desc)
```

AST · строки 894–897

```
896 Возвращает HashCombine(GetTypeHash(static_cast<const FRHITextureUAVCreateInfo&>(Desc)), GetTypeHash(Desc.Texture))
```

<a id="sym-1524478"></a>

## FRDGTextureUAV::GetParent

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 912 · function

```
FRDGTextureRef FRDGTextureUAV::GetParent() const
```

AST · строки 912–915

```
914 Возвращает Desc.Texture
```

<a id="sym-1524479"></a>

## FRDGTextureUAV::GetParentRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 919 · function

```
FRHITexture * FRDGTextureUAV::GetParentRHI() const
```

AST · строки 919–923

```
921 Вызывает IF_RDG_ENABLE_DEBUG(ValidateRHIAccess())
922 Возвращает Desc.Texture->GetRHIUnchecked()
```

<a id="sym-1524480"></a>

## FRDGTextureUAV::GetSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 925 · prototype

```
FRDGTextureSubresourceRange FRDGTextureUAV::GetSubresourceRange() const
```

[Разбор связанной реализации](symbols-1525.md#sym-1524566)

<a id="sym-1524481"></a>

## FRDGTextureUAV::FRDGTextureUAV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 928 · function

```
FRDGTextureUAV::FRDGTextureUAV(const TCHAR * InName,const FRDGTextureUAVDesc & InDesc,ERDGUnorderedAccessViewFlags InFlags)
```

AST · строки 928–931

```
929 Инициализирует — : FRDGUnorderedAccessView(InName, ERDGViewType::TextureUAV, InFlags) , Desc(InDesc)
931 Пустое тело функции.
```

<a id="sym-1524482"></a>

## FRDGBufferDesc::CreateByteAddressDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 941 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateByteAddressDesc(uint32 NumBytes)
```

AST · строки 941–949

```
943 Вызывает check(NumBytes % 4 == 0)
944 Объявляет — FRDGBufferDesc Desc;
945 Записывает в Desc.Usage значение EBufferUsageFlags::Static | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::ByteAddressBuffer
946 Записывает в Desc.BytesPerElement значение 4
947 Записывает в Desc.NumElements значение NumBytes / 4
948 Возвращает Desc
```

<a id="sym-1524483"></a>

## FRDGBufferDesc::CreateByteAddressDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 952 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateByteAddressDesc(uint32 NumElements)
```

AST · строки 952–957

```
954 Объявляет — FRDGBufferDesc Desc = CreateByteAddressDesc(sizeof(ParameterStruct) * NumElements);
955 Записывает в Desc.Metadata значение ParameterStruct::FTypeInfo::GetStructMetadata()
956 Возвращает Desc
```

<a id="sym-1524484"></a>

## FRDGBufferDesc::CreateIndirectDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 959 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateIndirectDesc(uint32 BytesPerElement,uint32 NumElements)
```

AST · строки 959–966

```
961 Объявляет — FRDGBufferDesc Desc;
962 Записывает в Desc.Usage значение EBufferUsageFlags::Static | EBufferUsageFlags::DrawIndirect | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::VertexBuffer
963 Записывает в Desc.BytesPerElement значение BytesPerElement
964 Записывает в Desc.NumElements значение NumElements
965 Возвращает Desc
```

<a id="sym-1524485"></a>

## FRDGBufferDesc::CreateRawIndirectDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 968 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateRawIndirectDesc(uint32 NumBytes)
```

AST · строки 968–973

```
970 Объявляет — FRDGBufferDesc Desc = CreateByteAddressDesc(NumBytes);
971 Обновляет Desc.Usage операцией |= с EBufferUsageFlags::DrawIndirect
972 Возвращает Desc
```

<a id="sym-1524486"></a>

## FRDGBufferDesc::CreateIndirectDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 983 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateIndirectDesc(uint32 NumElements=1)
```

AST · строки 983–986

```
985 Возвращает CreateIndirectDesc(sizeof(IndirectParameterStruct), NumElements)
```

<a id="sym-1524487"></a>

## FRDGBufferDesc::CreateIndirectDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 988 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateIndirectDesc(uint32 NumElements=1)
```

Возвращает результат CreateIndirectDesc с аргументами 4u, NumElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает CreateIndirectDesc(4u, NumElements)
```

<a id="sym-1524488"></a>

## FRDGBufferDesc::CreateStructuredDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 993 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateStructuredDesc(uint32 BytesPerElement,uint32 NumElements)
```

AST · строки 993–1000

```
995 Объявляет — FRDGBufferDesc Desc;
996 Записывает в Desc.Usage значение EBufferUsageFlags::Static | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::StructuredBuffer
997 Записывает в Desc.BytesPerElement значение BytesPerElement
998 Записывает в Desc.NumElements значение NumElements
999 Возвращает Desc
```

<a id="sym-1524489"></a>

## FRDGBufferDesc::CreateStructuredDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1003 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateStructuredDesc(uint32 NumElements)
```

AST · строки 1003–1008

```
1005 Объявляет — FRDGBufferDesc Desc = CreateStructuredDesc(sizeof(ParameterStruct), NumElements);
1006 Записывает в Desc.Metadata значение ParameterStruct::FTypeInfo::GetStructMetadata()
1007 Возвращает Desc
```

<a id="sym-1524490"></a>

## FRDGBufferDesc::CreateBufferDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1010 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateBufferDesc(uint32 BytesPerElement,uint32 NumElements)
```

AST · строки 1010–1017

```
1012 Объявляет — FRDGBufferDesc Desc;
1013 Записывает в Desc.Usage значение EBufferUsageFlags::Static | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::VertexBuffer
1014 Записывает в Desc.BytesPerElement значение BytesPerElement
1015 Записывает в Desc.NumElements значение NumElements
1016 Возвращает Desc
```

<a id="sym-1524491"></a>

## FRDGBufferDesc::CreateBufferDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1020 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateBufferDesc(uint32 NumElements)
```

AST · строки 1020–1025

```
1022 Объявляет — FRDGBufferDesc Desc = CreateBufferDesc(sizeof(ParameterStruct), NumElements);
1023 Записывает в Desc.Metadata значение ParameterStruct::FTypeInfo::GetStructMetadata()
1024 Возвращает Desc
```

<a id="sym-1524492"></a>

## FRDGBufferDesc::CreateUploadDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1027 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateUploadDesc(uint32 BytesPerElement,uint32 NumElements)
```

AST · строки 1027–1034

```
1029 Объявляет — FRDGBufferDesc Desc;
1030 Записывает в Desc.Usage значение EBufferUsageFlags::ShaderResource | EBufferUsageFlags::VertexBuffer
1031 Записывает в Desc.BytesPerElement значение BytesPerElement
1032 Записывает в Desc.NumElements значение NumElements
1033 Возвращает Desc
```

<a id="sym-1524493"></a>

## FRDGBufferDesc::CreateUploadDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1037 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateUploadDesc(uint32 NumElements)
```

AST · строки 1037–1042

```
1039 Объявляет — FRDGBufferDesc Desc = CreateUploadDesc(sizeof(ParameterStruct), NumElements);
1040 Записывает в Desc.Metadata значение ParameterStruct::FTypeInfo::GetStructMetadata()
1041 Возвращает Desc
```

<a id="sym-1524494"></a>

## FRDGBufferDesc::CreateStructuredUploadDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1044 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateStructuredUploadDesc(uint32 BytesPerElement,uint32 NumElements)
```

AST · строки 1044–1051

```
1046 Объявляет — FRDGBufferDesc Desc;
1047 Записывает в Desc.Usage значение EBufferUsageFlags::ShaderResource | EBufferUsageFlags::StructuredBuffer
1048 Записывает в Desc.BytesPerElement значение BytesPerElement
1049 Записывает в Desc.NumElements значение NumElements
1050 Возвращает Desc
```

<a id="sym-1524495"></a>

## FRDGBufferDesc::CreateStructuredUploadDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1054 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateStructuredUploadDesc(uint32 NumElements)
```

AST · строки 1054–1059

```
1056 Объявляет — FRDGBufferDesc Desc = CreateStructuredUploadDesc(sizeof(ParameterStruct), NumElements);
1057 Записывает в Desc.Metadata значение ParameterStruct::FTypeInfo::GetStructMetadata()
1058 Возвращает Desc
```

<a id="sym-1524496"></a>

## FRDGBufferDesc::CreateByteAddressUploadDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1061 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateByteAddressUploadDesc(uint32 NumBytes)
```

AST · строки 1061–1069

```
1063 Вызывает check(NumBytes % 4 == 0)
1064 Объявляет — FRDGBufferDesc Desc;
1065 Записывает в Desc.Usage значение EBufferUsageFlags::ShaderResource | EBufferUsageFlags::ByteAddressBuffer | EBufferUsageFlags::StructuredBuffer
1066 Записывает в Desc.BytesPerElement значение 4
1067 Записывает в Desc.NumElements значение NumBytes / 4
1068 Возвращает Desc
```

<a id="sym-1524497"></a>

## FRDGBufferDesc::CreateByteAddressUploadDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1072 · function

```
FRDGBufferDesc FRDGBufferDesc::CreateByteAddressUploadDesc(uint32 NumElements)
```

AST · строки 1072–1077

```
1074 Объявляет — FRDGBufferDesc Desc = CreateByteAddressUploadDesc(sizeof(ParameterStruct) * NumElements);
1075 Записывает в Desc.Metadata значение ParameterStruct::FTypeInfo::GetStructMetadata()
1076 Возвращает Desc
```

<a id="sym-1524498"></a>

## FRDGBufferDesc::GetSize

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1080 · function

```
uint32 FRDGBufferDesc::GetSize() const
```

AST · строки 1080–1083

```
1082 Возвращает BytesPerElement * NumElements
```

<a id="sym-1524499"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1085 · function

```
uint32 GetTypeHash(const FRDGBufferDesc & Desc)
```

AST · строки 1085–1092

```
1087 Объявляет — uint32 Hash = GetTypeHash(Desc.BytesPerElement);
1088 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.NumElements))
1089 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Usage))
1090 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Metadata))
1091 Возвращает Hash
```

<a id="sym-1524500"></a>

## FRDGBufferDesc::operator ==

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1094 · function

```
bool FRDGBufferDesc::operator ==(const FRDGBufferDesc & Other) const
```

AST · строки 1094–1100

```
1096 Возвращает BytesPerElement == Other.BytesPerElement && NumElements == Other.NumElements && Usage == Other.Usage
```

<a id="sym-1524501"></a>

## FRDGBufferDesc::operator !=

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1102 · function

```
bool FRDGBufferDesc::operator !=(const FRDGBufferDesc & Other) const
```

AST · строки 1102–1105

```
1104 Возвращает !(*this == Other)
```

<a id="sym-1524502"></a>

## FRDGBufferSRVDesc::FRDGBufferSRVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1123 · prototype

```
FRDGBufferSRVDesc::FRDGBufferSRVDesc()
```

Явное объявление · строки 1123–1123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524503"></a>

## FRDGBufferSRVDesc::FRDGBufferSRVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1125 · prototype

```
FRDGBufferSRVDesc::FRDGBufferSRVDesc(FRDGBufferRef InBuffer)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524567)

<a id="sym-1524504"></a>

## FRDGBufferSRVDesc::FRDGBufferSRVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1127 · function

```
FRDGBufferSRVDesc::FRDGBufferSRVDesc(FRDGBufferRef InBuffer,EPixelFormat InFormat)
```

AST · строки 1127–1131

```
1128 Инициализирует — : FRHIBufferSRVCreateInfo(InFormat) , Buffer(InBuffer)
1130 Пустое тело функции.
```

<a id="sym-1524505"></a>

## FRDGBufferSRVDesc::FRDGBufferSRVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1133 · function

```
FRDGBufferSRVDesc::FRDGBufferSRVDesc(FRDGBufferRef InBuffer,uint32 InStartOffsetBytes,uint32 InNumElements)
```

AST · строки 1133–1136

```
1134 Инициализирует — : FRHIBufferSRVCreateInfo(InStartOffsetBytes, InNumElements) , Buffer(InBuffer)
1136 Пустое тело функции.
```

<a id="sym-1524506"></a>

## FRDGBufferSRVDesc::FRDGBufferSRVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1138 · function

```
FRDGBufferSRVDesc::FRDGBufferSRVDesc(FRDGBufferRef InBuffer,FRHIRayTracingScene * InRayTracingScene,uint32 InStartOffsetBytes)
```

AST · строки 1138–1141

```
1139 Инициализирует — : FRHIBufferSRVCreateInfo(InRayTracingScene, InStartOffsetBytes) , Buffer(InBuffer)
1141 Пустое тело функции.
```

<a id="sym-1524507"></a>

## FRDGBufferSRVDesc::operator ==

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1143 · function

```
bool FRDGBufferSRVDesc::operator ==(const FRDGBufferSRVDesc & Other) const
```

AST · строки 1143–1146

```
1145 Возвращает Buffer == Other.Buffer && FRHIBufferSRVCreateInfo::operator==(Other)
```

<a id="sym-1524508"></a>

## FRDGBufferSRVDesc::operator !=

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1148 · function

```
bool FRDGBufferSRVDesc::operator !=(const FRDGBufferSRVDesc & Other) const
```

AST · строки 1148–1151

```
1150 Возвращает !(*this == Other)
```

<a id="sym-1524509"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1153 · function

```
uint32 GetTypeHash(const FRDGBufferSRVDesc & Desc)
```

AST · строки 1153–1156

```
1155 Возвращает HashCombine(GetTypeHash(static_cast<const FRHIBufferSRVCreateInfo&>(Desc)), GetTypeHash(Desc.Buffer))
```

<a id="sym-1524510"></a>

## FRDGBufferUAVDesc::FRDGBufferUAVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1164 · prototype

```
FRDGBufferUAVDesc::FRDGBufferUAVDesc()
```

Явное объявление · строки 1164–1164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524511"></a>

## FRDGBufferUAVDesc::FRDGBufferUAVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1166 · prototype

```
FRDGBufferUAVDesc::FRDGBufferUAVDesc(FRDGBufferRef InBuffer)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524568)

<a id="sym-1524512"></a>

## FRDGBufferUAVDesc::FRDGBufferUAVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1168 · function

```
FRDGBufferUAVDesc::FRDGBufferUAVDesc(FRDGBufferRef InBuffer,EPixelFormat InFormat)
```

AST · строки 1168–1171

```
1169 Инициализирует — : FRHIBufferUAVCreateInfo(InFormat) , Buffer(InBuffer)
1171 Пустое тело функции.
```

<a id="sym-1524513"></a>

## FRDGBufferUAVDesc::operator ==

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1173 · function

```
bool FRDGBufferUAVDesc::operator ==(const FRDGBufferUAVDesc & Other) const
```

AST · строки 1173–1176

```
1175 Возвращает Buffer == Other.Buffer && FRHIBufferUAVCreateInfo::operator==(Other)
```

<a id="sym-1524514"></a>

## FRDGBufferUAVDesc::operator !=

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1178 · function

```
bool FRDGBufferUAVDesc::operator !=(const FRDGBufferUAVDesc & Other) const
```

AST · строки 1178–1181

```
1180 Возвращает !(*this == Other)
```

<a id="sym-1524515"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1183 · function

```
uint32 GetTypeHash(const FRDGBufferUAVDesc & Desc)
```

AST · строки 1183–1186

```
1185 Возвращает HashCombine(GetTypeHash(static_cast<const FRHIBufferUAVCreateInfo&>(Desc)), GetTypeHash(Desc.Buffer))
```

<a id="sym-1524516"></a>

## Translate

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1192 · prototype

```
FRHIBufferCreateInfo Translate(const FRDGBufferDesc & InDesc)
```

Комментарий исходника

```
Translates from a RDG buffer descriptor to a RHI buffer creation info
```

<a id="sym-1524517"></a>

## FRDGPooledBuffer::FRDGPooledBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1198 · function

```
FRDGPooledBuffer::FRDGPooledBuffer(FRHICommandListBase & RHICmdList,TRefCountPtr<FRHIBuffer> InBuffer,const FRDGBufferDesc & InDesc,uint32 InNumAllocatedElements,const TCHAR * InName)
```

AST · строки 1198–1210

```
1199 Инициализирует — : Desc(InDesc) , Buffer(MoveTemp(InBuffer)) , Name(InName) , NumAllocatedElements(InNumAllocatedElements)
1204 Если (EnumHasAnyFlags(InDesc.Usage, EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::ByteAddressBuffer))
1206   Записывает в CachedSRV значение GetOrCreateSRV(RHICmdList, FRHIBufferSRVCreateInfo())
1209 Вызывает Fences.Emplace()
```

<a id="sym-1524518"></a>

## FRDGPooledBuffer::FRDGPooledBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1212 · prototype

```
FRDGPooledBuffer::FRDGPooledBuffer(TRefCountPtr<FRHIBuffer> InBuffer,const FRDGBufferDesc & InDesc,uint32 InNumAllocatedElements,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520723)

<a id="sym-1524519"></a>

## FRDGPooledBuffer::GetOrCreateUAV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1217 · function

```
FRHIUnorderedAccessView * FRDGPooledBuffer::GetOrCreateUAV(FRHICommandListBase & RHICmdList,const FRHIBufferUAVCreateInfo & UAVDesc)
```

Возвращает результат ViewCache.GetOrCreateUAV с аргументами RHICmdList, Buffer, UAVDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1217–1217

```
1217 Возвращает ViewCache.GetOrCreateUAV(RHICmdList, Buffer, UAVDesc)
```

<a id="sym-1524520"></a>

## FRDGPooledBuffer::GetOrCreateSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1220 · function

```
FRHIShaderResourceView * FRDGPooledBuffer::GetOrCreateSRV(FRHICommandListBase & RHICmdList,const FRHIBufferSRVCreateInfo & SRVDesc)
```

Возвращает результат ViewCache.GetOrCreateSRV с аргументами RHICmdList, Buffer, SRVDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1220–1220

```
1220 Возвращает ViewCache.GetOrCreateSRV(RHICmdList, Buffer, SRVDesc)
```

<a id="sym-1524521"></a>

## FRDGPooledBuffer::GetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1223 · function

```
FRHIBuffer * FRDGPooledBuffer::GetRHI() const
```

AST · строки 1223–1223

```
1223 Возвращает Buffer
```

<a id="sym-1524522"></a>

## FRDGPooledBuffer::GetSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1226 · function

```
FRHIShaderResourceView * FRDGPooledBuffer::GetSRV()
```

AST · строки 1226–1230

```
1228 Вызывает checkf(CachedSRV, TEXT("Only byte address and structured buffers can use the default GetSRV call"))
1229 Возвращает CachedSRV
```

<a id="sym-1524523"></a>

## FRDGPooledBuffer::GetSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1232 · function

```
FRHIShaderResourceView * FRDGPooledBuffer::GetSRV(FRHICommandListBase & RHICmdList,const FRHIBufferSRVCreateInfo & SRVDesc)
```

Возвращает результат GetOrCreateSRV с аргументами RHICmdList, SRVDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1232–1235

```
1234 Возвращает GetOrCreateSRV(RHICmdList, SRVDesc)
```

<a id="sym-1524524"></a>

## FRDGPooledBuffer::GetSize

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1237 · function

```
uint32 FRDGPooledBuffer::GetSize() const
```

Возвращает результат Desc.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1240

```
1239 Возвращает Desc.GetSize()
```

<a id="sym-1524525"></a>

## FRDGPooledBuffer::GetAlignedSize

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1242 · function

```
uint32 FRDGPooledBuffer::GetAlignedSize() const
```

AST · строки 1242–1245

```
1244 Возвращает Desc.BytesPerElement * NumAllocatedElements
```

<a id="sym-1524526"></a>

## FRDGPooledBuffer::GetCommittedSize

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1247 · function

```
uint64 FRDGPooledBuffer::GetCommittedSize() const
```

AST · строки 1247–1250

```
1249 Возвращает FMath::Min<uint64>(CommittedSizeInBytes, GetSize())
```

<a id="sym-1524527"></a>

## FRDGPooledBuffer::GetName

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1252 · function

```
const TCHAR * FRDGPooledBuffer::GetName() const
```

AST · строки 1252–1255

```
1254 Возвращает Name
```

<a id="sym-1524528"></a>

## FRDGPooledBuffer::GetAlignedDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1262 · function

```
FRDGBufferDesc FRDGPooledBuffer::GetAlignedDesc() const
```

AST · строки 1262–1267

```
1264 Объявляет — FRDGBufferDesc AlignedDesc = Desc;
1265 Записывает в AlignedDesc.NumElements значение NumAllocatedElements
1266 Возвращает AlignedDesc
```

<a id="sym-1524529"></a>

## FRDGPooledBuffer::SetDebugLabelName

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1269 · prototype

```
void FRDGPooledBuffer::SetDebugLabelName(FRHICommandListBase & RHICmdList,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520724)

<a id="sym-1524530"></a>

## FRDGPooledBuffer::SetCommittedSize

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1273 · function

```
void FRDGPooledBuffer::SetCommittedSize(uint64 InCommittedSizeInBytes)
```

AST · строки 1273–1284

```
1275 Если (InCommittedSizeInBytes == UINT64_MAX)
1277   Записывает в InCommittedSizeInBytes значение GetSize()
1280 Вызывает checkf(EnumHasAllFlags(Desc.Usage, EBufferUsageFlags::ReservedResource), TEXT("CommitReservedResource() may only be used on reserved buffers"))
1281 Вызывает checkf(InCommittedSizeInBytes <= GetSize(), TEXT("Attempting to commit more memory than was reserved for this buffer during creation"))
1283 Записывает в CommittedSizeInBytes значение InCommittedSizeInBytes
```

<a id="sym-1524531"></a>

## FRDGBuffer::GetRHI

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1320 · function

```
FRHIBuffer * FRDGBuffer::GetRHI() const
```

AST · строки 1320–1323

```
1322 Возвращает static_cast<FRHIBuffer*>(FRDGViewableResource::GetRHI())
```

<a id="sym-1524532"></a>

## FRDGBuffer::GetIndirectRHICallBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1326 · function

```
FRHIBuffer * FRDGBuffer::GetIndirectRHICallBuffer() const
```

AST · строки 1326–1330

```
1328 Вызывает checkf(Desc.Usage & BUF_DrawIndirect, TEXT("Buffer %s was not flagged for indirect draw usage."), Name)
1329 Возвращает GetRHI()
```

<a id="sym-1524533"></a>

## FRDGBuffer::GetRHIUnchecked

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1334 · function

```
FRHIBuffer * FRDGBuffer::GetRHIUnchecked() const
```

AST · строки 1334–1337

```
1336 Возвращает static_cast<FRHIBuffer*>(FRDGResource::GetRHIUnchecked())
```

<a id="sym-1524534"></a>

## FRDGBuffer::GetHandle

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1339 · function

```
FRDGBufferHandle FRDGBuffer::GetHandle() const
```

AST · строки 1339–1342

```
1341 Возвращает Handle
```

<a id="sym-1524535"></a>

## FRDGBuffer::GetSize

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1344 · function

```
uint32 FRDGBuffer::GetSize() const
```

Возвращает результат Desc.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1344–1347

```
1346 Возвращает Desc.GetSize()
```

<a id="sym-1524536"></a>

## FRDGBuffer::GetStride

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1349 · function

```
uint32 FRDGBuffer::GetStride() const
```

AST · строки 1349–1352

```
1351 Возвращает Desc.BytesPerElement
```

<a id="sym-1524537"></a>

## FRDGBuffer::GetCommittedSize

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1354 · function

```
uint64 FRDGBuffer::GetCommittedSize() const
```

AST · строки 1354–1357

```
1356 Возвращает PooledBuffer ? PooledBuffer->GetCommittedSize() : 0
```

<a id="sym-1524538"></a>

## FRDGBuffer::IsCulled

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1359 · function

```
bool FRDGBuffer::IsCulled() const
```

AST · строки 1359–1362

```
1361 Возвращает ReferenceCount == 0 && PendingCommitSize == 0
```

<a id="sym-1524539"></a>

## FRDGBuffer::FRDGBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1365 · prototype

```
FRDGBuffer::FRDGBuffer(const TCHAR * InName,const FRDGBufferDesc & InDesc,ERDGBufferFlags InFlags)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520718)

<a id="sym-1524540"></a>

## FRDGBuffer::FRDGBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1366 · prototype

```
FRDGBuffer::FRDGBuffer(const TCHAR * InName,const FRDGBufferDesc & InDesc,ERDGBufferFlags InFlags,FRDGBufferNumElementsCallback * InNumElementsCallback)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520719)

<a id="sym-1524541"></a>

## FRDGBuffer::FinalizeDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1369 · prototype

```
void FRDGBuffer::FinalizeDesc()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520728)

Комментарий исходника

```
Finalizes any pending field of the buffer descriptor.
```

<a id="sym-1524542"></a>

## FRDGBufferSRV::GetParent

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1426 · function

```
FRDGBufferRef FRDGBufferSRV::GetParent() const
```

AST · строки 1426–1429

```
1428 Возвращает Desc.Buffer
```

<a id="sym-1524543"></a>

## FRDGBufferSRV::FRDGBufferSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1432 · function

```
FRDGBufferSRV::FRDGBufferSRV(const TCHAR * InName,const FRDGBufferSRVDesc & InDesc)
```

AST · строки 1432–1435

```
1433 Инициализирует — : FRDGShaderResourceView(InName, ERDGViewType::BufferSRV) , Desc(InDesc)
1435 Пустое тело функции.
```

<a id="sym-1524544"></a>

## FRDGBufferUAV::GetParent

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1452 · function

```
FRDGBufferRef FRDGBufferUAV::GetParent() const
```

AST · строки 1452–1455

```
1454 Возвращает Desc.Buffer
```

<a id="sym-1524545"></a>

## FRDGBufferUAV::FRDGBufferUAV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1458 · function

```
FRDGBufferUAV::FRDGBufferUAV(const TCHAR * InName,const FRDGBufferUAVDesc & InDesc,ERDGUnorderedAccessViewFlags InFlags)
```

AST · строки 1458–1461

```
1459 Инициализирует — : FRDGUnorderedAccessView(InName, ERDGViewType::BufferUAV, InFlags) , Desc(InDesc)
1461 Пустое тело функции.
```

<a id="sym-1524546"></a>

## GetAs

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1469 · function

```
ViewableResourceType * GetAs(FRDGViewableResource * Resource)
```

AST · строки 1469–1473

```
1471 Вызывает check(ViewableResourceType::StaticType == Resource->Type)
1472 Возвращает static_cast<ViewableResourceType*>(Resource)
```

<a id="sym-1524547"></a>

## GetAs

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1476 · function

```
ViewType * GetAs(FRDGView * View)
```

AST · строки 1476–1480

```
1478 Вызывает check(ViewType::StaticType == View->Type)
1479 Возвращает static_cast<ViewType*>(View)
```

<a id="sym-1524548"></a>

## GetAsBuffer

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1482 · function

```
FRDGBuffer * GetAsBuffer(FRDGViewableResource * Resource)
```

AST · строки 1482–1485

```
1484 Возвращает GetAs<FRDGBuffer>(Resource)
```

<a id="sym-1524549"></a>

## GetAsTexture

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1487 · function

```
FRDGTexture * GetAsTexture(FRDGViewableResource * Resource)
```

AST · строки 1487–1490

```
1489 Возвращает GetAs<FRDGTexture>(Resource)
```

<a id="sym-1524550"></a>

## GetAsBufferUAV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1492 · function

```
FRDGBufferUAV * GetAsBufferUAV(FRDGView * View)
```

AST · строки 1492–1495

```
1494 Возвращает GetAs<FRDGBufferUAV>(View)
```

<a id="sym-1524551"></a>

## GetAsBufferSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1497 · function

```
FRDGBufferSRV * GetAsBufferSRV(FRDGView * View)
```

AST · строки 1497–1500

```
1499 Возвращает GetAs<FRDGBufferSRV>(View)
```

<a id="sym-1524552"></a>

## GetAsTextureUAV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1502 · function

```
FRDGTextureUAV * GetAsTextureUAV(FRDGView * View)
```

AST · строки 1502–1505

```
1504 Возвращает GetAs<FRDGTextureUAV>(View)
```

<a id="sym-1524553"></a>

## GetAsTextureSRV

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1507 · function

```
FRDGTextureSRV * GetAsTextureSRV(FRDGView * View)
```

AST · строки 1507–1510

```
1509 Возвращает GetAs<FRDGTextureSRV>(View)
```

<a id="sym-1524554"></a>

## ExtractRenderTargetsInfo

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1512 · prototype

```
FGraphicsPipelineRenderTargetsInfo ExtractRenderTargetsInfo(const FRDGParameterStruct & ParameterStruct)
```

Реализация для этой записи пока не установлена.

<a id="sym-1524555"></a>

## ExtractRenderTargetsInfo

Source/Runtime/RenderCore/Public/RenderGraphResources.h, строка 1513 · prototype

```
FGraphicsPipelineRenderTargetsInfo ExtractRenderTargetsInfo(const FRenderTargetBindingSlots & RenderTargets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1524556"></a>

## FRDGSubresourceState::SetPass

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 7 · function

```
PGO_LINK_DISABLE_WARNINGS void FRDGSubresourceState::SetPass(ERHIPipeline Pipeline,FRDGPassHandle PassHandle)
```

AST · строки 7–13

```
9 Записывает в FirstPass значение {}
10 Записывает в LastPass значение {}
11 Записывает в FirstPass[Pipeline] значение PassHandle
12 Записывает в LastPass[Pipeline] значение PassHandle
```

<a id="sym-1524557"></a>

## FRDGSubresourceState::Validate

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 15 · function

```
void FRDGSubresourceState::Validate()
```

AST · строки 15–23

```
17 Ветка препроцессора — #if RDG_ENABLE_DEBUG
18   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
20     Вызывает checkf(FirstPass[Pipeline].IsValid() == LastPass[Pipeline].IsValid(), TEXT("Subresource state has unset first or last pass on '%s."), *GetRHIPipelineName(Pipeline))
```

<a id="sym-1524558"></a>

## FRDGSubresourceState::IsUsedBy

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 25 · function

```
bool FRDGSubresourceState::IsUsedBy(ERHIPipeline Pipeline) const
```

AST · строки 25–29

```
27 Вызывает check(FirstPass[Pipeline].IsValid() == LastPass[Pipeline].IsValid())
28 Возвращает FirstPass[Pipeline].IsValid()
```

<a id="sym-1524559"></a>

## FRDGSubresourceState::GetLastPass

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 31 · function

```
FRDGPassHandle FRDGSubresourceState::GetLastPass() const
```

Возвращает результат FRDGPassHandle::Max с аргументами LastPass[ERHIPipeline::Graphics], LastPass[ERHIPipeline::AsyncCompute]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FRDGPassHandle::Max(LastPass[ERHIPipeline::Graphics], LastPass[ERHIPipeline::AsyncCompute])
```

<a id="sym-1524560"></a>

## FRDGSubresourceState::GetFirstPass

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 36 · function

```
FRDGPassHandle FRDGSubresourceState::GetFirstPass() const
```

Возвращает результат FRDGPassHandle::Min с аргументами FirstPass[ERHIPipeline::Graphics], FirstPass[ERHIPipeline::AsyncCompute]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FRDGPassHandle::Min(FirstPass[ERHIPipeline::Graphics], FirstPass[ERHIPipeline::AsyncCompute])
```

<a id="sym-1524561"></a>

## FRDGSubresourceState::GetPipelines

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 41 · function

```
ERHIPipeline FRDGSubresourceState::GetPipelines() const
```

AST · строки 41–47

```
43 Объявляет — ERHIPipeline Pipelines = ERHIPipeline::None;
44 Обновляет Pipelines операцией |= с FirstPass[ERHIPipeline::Graphics].IsValid() ? ERHIPipeline::Graphics : ERHIPipeline::None
45 Обновляет Pipelines операцией |= с FirstPass[ERHIPipeline::AsyncCompute].IsValid() ? ERHIPipeline::AsyncCompute : ERHIPipeline::None
46 Возвращает Pipelines
```

<a id="sym-1524562"></a>

## Translate

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 49 · function

```
FPooledRenderTargetDesc Translate(const FRHITextureDesc & InDesc)
```

AST · строки 49–71

```
51 Вызывает check(InDesc.IsValid())
53 Объявляет — FPooledRenderTargetDesc OutDesc;
54 Записывает в OutDesc.ClearValue значение InDesc.ClearValue
55 Записывает в OutDesc.Flags значение InDesc.Flags
56 Записывает в OutDesc.Format значение InDesc.Format
57 Записывает в OutDesc.UAVFormat значение InDesc.UAVFormat
58 Записывает в OutDesc.Extent.X значение InDesc.Extent.X
59 Записывает в OutDesc.Extent.Y значение InDesc.Extent.Y
60 Записывает в OutDesc.Depth значение InDesc.Dimension == ETextureDimension::Texture3D ? InDesc.Depth : 0
61 Записывает в OutDesc.ArraySize значение InDesc.ArraySize
62 Записывает в OutDesc.NumMips значение InDesc.NumMips
63 Записывает в OutDesc.NumSamples значение InDesc.NumSamples
64 Записывает в OutDesc.bIsArray значение InDesc.IsTextureArray()
65 Записывает в OutDesc.bIsCubemap значение InDesc.IsTextureCube()
66 Записывает в OutDesc.FastVRAMPercentage значение InDesc.FastVRAMPercentage
67 Записывает в OutDesc.AliasableFormats значение InDesc.AliasableFormats
69 Вызывает check(OutDesc.IsValid())
70 Возвращает OutDesc
```

<a id="sym-1524563"></a>

## Translate

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 73 · function

```
FRHIBufferCreateInfo Translate(const FRDGBufferDesc & InDesc)
```

AST · строки 73–94

```
75 Объявляет — FRHIBufferCreateInfo CreateInfo;
76 Записывает в CreateInfo.Size значение InDesc.GetSize()
78 Если (EnumHasAnyFlags(InDesc.Usage, EBufferUsageFlags::VertexBuffer))
80   Записывает в CreateInfo.Stride значение 0
81   Записывает в CreateInfo.Usage значение InDesc.Usage | BUF_VertexBuffer
83 Иначе
83   Если (EnumHasAnyFlags(InDesc.Usage, EBufferUsageFlags::StructuredBuffer))
85     Записывает в CreateInfo.Stride значение InDesc.BytesPerElement
86     Записывает в CreateInfo.Usage значение InDesc.Usage | BUF_StructuredBuffer
88   Иначе
90     Вызывает check(0)
93 Возвращает CreateInfo
```

<a id="sym-1524564"></a>

## Translate

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 96 · function

```
FRDGTextureDesc Translate(const FPooledRenderTargetDesc & InDesc)
```

AST · строки 96–131

```
98 Вызывает check(InDesc.IsValid())
100 Объявляет — FRDGTextureDesc OutDesc;
101 Записывает в OutDesc.ClearValue значение InDesc.ClearValue
102 Записывает в OutDesc.Format значение InDesc.Format
103 Записывает в OutDesc.UAVFormat значение InDesc.UAVFormat
104 Записывает в OutDesc.Extent значение InDesc.Extent
105 Записывает в OutDesc.ArraySize значение InDesc.ArraySize
106 Записывает в OutDesc.NumMips значение InDesc.NumMips
107 Записывает в OutDesc.NumSamples значение InDesc.NumSamples
109 Если (InDesc.Depth > 0)
111   Записывает в OutDesc.Depth значение InDesc.Depth
112   Записывает в OutDesc.Dimension значение ETextureDimension::Texture3D
114 Иначе
114   Если (InDesc.bIsCubemap)
116     Записывает в OutDesc.Dimension значение InDesc.bIsArray ? ETextureDimension::TextureCubeArray : ETextureDimension::TextureCube
118   Иначе
118     Если (InDesc.bIsArray)
120       Записывает в OutDesc.Dimension значение ETextureDimension::Texture2DArray
123 Записывает в OutDesc.Flags значение InDesc.Flags
126 Записывает в OutDesc.FastVRAMPercentage значение InDesc.FastVRAMPercentage
127 Записывает в OutDesc.AliasableFormats значение InDesc.AliasableFormats
128 Вызывает check(OutDesc.IsValid())
130 Возвращает OutDesc
```

<a id="sym-1524565"></a>

## FRDGTextureSRV::GetSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 133 · function

```
FRDGTextureSubresourceRange FRDGTextureSRV::GetSubresourceRange() const
```

AST · строки 133–163

```
135 Объявляет — FRDGTextureSubresourceRange Range = GetParent()->GetSubresourceRange();
136 Записывает в Range.MipIndex значение Desc.MipLevel
137 Записывает в Range.ArraySlice значение Desc.FirstArraySlice
138 Записывает в Range.PlaneSlice значение GetResourceTransitionPlaneForMetadataAccess(Desc.MetaData)
140 Если (Desc.MetaData == ERDGTextureMetaDataAccess::None && Desc.Texture && Desc.Texture->Desc.Format == PF_DepthStencil)
143   Записывает в Range.PlaneSlice значение Desc.Format == PF_X24_G8 ? FRHITransitionInfo::kStencilPlaneSlice : FRHITransitionInfo::kDepthPlaneSlice
144   Записывает в Range.NumPlaneSlices значение 1
147 Если (Desc.NumMipLevels != 0)
149   Записывает в Range.NumMips значение Desc.NumMipLevels
152 Если (Desc.NumArraySlices != 0)
154   Записывает в Range.NumArraySlices значение Desc.NumArraySlices
157 Если (Desc.MetaData != ERDGTextureMetaDataAccess::None)
159   Записывает в Range.NumPlaneSlices значение 1
162 Возвращает Range
```

<a id="sym-1524566"></a>

## FRDGTextureUAV::GetSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 165 · function

```
FRDGTextureSubresourceRange FRDGTextureUAV::GetSubresourceRange() const
```

AST · строки 165–184

```
167 Объявляет — FRDGTextureSubresourceRange Range = GetParent()->GetSubresourceRange();
168 Записывает в Range.MipIndex значение Desc.MipLevel
169 Записывает в Range.ArraySlice значение Desc.FirstArraySlice
170 Записывает в Range.NumMips значение 1
171 Записывает в Range.PlaneSlice значение GetResourceTransitionPlaneForMetadataAccess(Desc.MetaData)
173 Если (Desc.NumArraySlices != 0)
175   Записывает в Range.NumArraySlices значение Desc.NumArraySlices
178 Если (Desc.MetaData != ERDGTextureMetaDataAccess::None)
180   Записывает в Range.NumPlaneSlices значение 1
183 Возвращает Range
```

<a id="sym-1524567"></a>

## FRDGBufferSRVDesc::FRDGBufferSRVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 186 · function

```
FRDGBufferSRVDesc::FRDGBufferSRVDesc(FRDGBufferRef InBuffer)
```

AST · строки 186–197

```
187 Инициализирует — : Buffer(InBuffer)
189 Если (EnumHasAnyFlags(Buffer->Desc.Usage, EBufferUsageFlags::DrawIndirect))
191   Записывает в Format значение PF_R32_UINT
193 Иначе
193   Если (EnumHasAnyFlags(Buffer->Desc.Usage, EBufferUsageFlags::AccelerationStructure))
```

<a id="sym-1524568"></a>

## FRDGBufferUAVDesc::FRDGBufferUAVDesc

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 199 · function

```
FRDGBufferUAVDesc::FRDGBufferUAVDesc(FRDGBufferRef InBuffer)
```

AST · строки 199–206

```
200 Инициализирует — : Buffer(InBuffer)
202 Если (EnumHasAnyFlags(Buffer->Desc.Usage, EBufferUsageFlags::DrawIndirect))
204   Записывает в Format значение PF_R32_UINT
```

<a id="sym-1524569"></a>

## ExtractRenderTargetsInfo

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 208 · function

```
FGraphicsPipelineRenderTargetsInfo ExtractRenderTargetsInfo(const FRDGParameterStruct & ParameterStruct)
```

AST · строки 208–211

```
210 Возвращает ExtractRenderTargetsInfo(ParameterStruct.GetRenderTargets())
```

<a id="sym-1524570"></a>

## ExtractRenderTargetsInfo

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 213 · function

```
FGraphicsPipelineRenderTargetsInfo ExtractRenderTargetsInfo(const FRenderTargetBindingSlots & RenderTargets)
```

AST · строки 213–264

```
215 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
216 Объявляет — uint32 RenderTargetIndex = 0;
218 Записывает в RenderTargetsInfo.NumSamples значение 1
220 Вызывает RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); RenderTargetsInfo.RenderTargetFormats[RenderTargetIndex] = (uint8)Texture->Desc.Format; RenderTargetsInfo.RenderTargetFlags[RenderTargetIndex] = Texture->Desc.Flags; RenderTargetsInfo.NumSamples |= Texture->Desc.NumSamples; ++RenderTargetIndex; })
230 Записывает в RenderTargetsInfo.RenderTargetsEnabled значение RenderTargetIndex
231 Цикл — for (; RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex)
233   Записывает в RenderTargetsInfo.RenderTargetFormats[RenderTargetIndex] значение PF_Unknown
236 Объявляет — const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil;
237 Если (FRDGTextureRef DepthTexture = DepthStencil.GetTexture())
239   Записывает в RenderTargetsInfo.DepthStencilTargetFormat значение DepthTexture->Desc.Format
240   Записывает в RenderTargetsInfo.DepthStencilTargetFlag значение DepthTexture->Desc.Flags
241   Обновляет RenderTargetsInfo.NumSamples операцией |= с DepthTexture->Desc.NumSamples
243   Записывает в RenderTargetsInfo.DepthTargetLoadAction значение DepthStencil.GetDepthLoadAction()
244   Записывает в RenderTargetsInfo.StencilTargetLoadAction значение DepthStencil.GetStencilLoadAction()
246   Записывает в RenderTargetsInfo.DepthStencilAccess значение DepthStencil.GetDepthStencilAccess()
247   Объявляет — ERenderTargetStoreAction StoreAction = EnumHasAnyFlags(DepthTexture->Desc.Flags, TexCreate_Memoryless) ? ERenderTargetStoreAction::ENoAction : ERenderTargetStoreAction::EStore;
248   Если (DepthStencil.GetResolveTexture())
250     Записывает в StoreAction значение ERenderTargetStoreAction::EMultisampleResolve
252   Записывает в RenderTargetsInfo.DepthTargetStoreAction значение RenderTargetsInfo.DepthStencilAccess.IsUsingDepth() ? StoreAction : ERenderTargetStoreAction::ENoAction
253   Записывает в RenderTargetsInfo.StencilTargetStoreAction значение RenderTargetsInfo.DepthStencilAccess.IsUsingStencil() ? StoreAction : ERenderTargetStoreAction::ENoAction
255 Иначе
257   Записывает в RenderTargetsInfo.DepthStencilTargetFormat значение PF_Unknown
260 Записывает в RenderTargetsInfo.MultiViewCount значение RenderTargets.MultiViewCount
261 Записывает в RenderTargetsInfo.bHasFragmentDensityAttachment значение RenderTargets.ShadingRateTexture != nullptr
263 Возвращает RenderTargetsInfo
```

<a id="sym-1524571"></a>

## ExtractRenderTargetsInfo::__anonaf3d14dc0102

Source/Runtime/RenderCore/Public/RenderGraphResources.inl, строка 221 · function

```
ExtractRenderTargetsInfo::__anonaf3d14dc0102(FRenderTargetBinding RenderTarget)
```

Лямбда AST · строки 221–228

```
220 Захват лямбды — [&]
222 Объявляет — FRDGTextureRef Texture = RenderTarget.GetTexture();
224 Записывает в RenderTargetsInfo.RenderTargetFormats[RenderTargetIndex] значение (uint8)Texture->Desc.Format
225 Записывает в RenderTargetsInfo.RenderTargetFlags[RenderTargetIndex] значение Texture->Desc.Flags
226 Обновляет RenderTargetsInfo.NumSamples операцией |= с Texture->Desc.NumSamples
227 Операция — ++RenderTargetIndex
```

<a id="sym-1524572"></a>

## FRDGTextureSubresource::FRDGTextureSubresource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 12 · function

```
FRDGTextureSubresource::FRDGTextureSubresource()
```

AST · строки 12–16

```
13 Инициализирует — : MipIndex(0) , PlaneSlice(0) , ArraySlice(0)
16 Пустое тело функции.
```

<a id="sym-1524573"></a>

## FRDGTextureSubresource::FRDGTextureSubresource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 18 · function

```
FRDGTextureSubresource::FRDGTextureSubresource(uint32 InMipIndex,uint32 InArraySlice,uint32 InPlaneSlice)
```

AST · строки 18–22

```
19 Инициализирует — : MipIndex(InMipIndex) , PlaneSlice(InPlaneSlice) , ArraySlice(InArraySlice)
22 Пустое тело функции.
```

<a id="sym-1524574"></a>

## FRDGTextureSubresource::operator ==

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 24 · function

```
bool FRDGTextureSubresource::operator ==(const FRDGTextureSubresource & RHS) const
```

AST · строки 24–29

```
26 Возвращает MipIndex == RHS.MipIndex && PlaneSlice == RHS.PlaneSlice && ArraySlice == RHS.ArraySlice
```

<a id="sym-1524575"></a>

## FRDGTextureSubresource::operator !=

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 31 · function

```
bool FRDGTextureSubresource::operator !=(const FRDGTextureSubresource & RHS) const
```

AST · строки 31–34

```
33 Возвращает !(*this == RHS)
```

<a id="sym-1524576"></a>

## FRDGTextureSubresource::operator <

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 36 · function

```
bool FRDGTextureSubresource::operator <(const FRDGTextureSubresource & RHS) const
```

AST · строки 36–41

```
38 Возвращает MipIndex < RHS.MipIndex && PlaneSlice < RHS.PlaneSlice && ArraySlice < RHS.ArraySlice
```

<a id="sym-1524577"></a>

## FRDGTextureSubresource::operator <=

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 43 · function

```
bool FRDGTextureSubresource::operator <=(const FRDGTextureSubresource & RHS) const
```

AST · строки 43–48

```
45 Возвращает MipIndex <= RHS.MipIndex && PlaneSlice <= RHS.PlaneSlice && ArraySlice <= RHS.ArraySlice
```

<a id="sym-1524578"></a>

## FRDGTextureSubresource::operator >

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 50 · function

```
bool FRDGTextureSubresource::operator >(const FRDGTextureSubresource & RHS) const
```

AST · строки 50–55

```
52 Возвращает MipIndex > RHS.MipIndex && PlaneSlice > RHS.PlaneSlice && ArraySlice > RHS.ArraySlice
```

<a id="sym-1524579"></a>

## FRDGTextureSubresource::operator >=

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 57 · function

```
bool FRDGTextureSubresource::operator >=(const FRDGTextureSubresource & RHS) const
```

AST · строки 57–62

```
59 Возвращает MipIndex >= RHS.MipIndex && PlaneSlice >= RHS.PlaneSlice && ArraySlice >= RHS.ArraySlice
```

<a id="sym-1524580"></a>

## FRDGTextureSubresourceLayout::FRDGTextureSubresourceLayout

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 71 · function

```
FRDGTextureSubresourceLayout::FRDGTextureSubresourceLayout()
```

AST · строки 71–75

```
72 Инициализирует — : NumMips(0) , NumPlaneSlices(0) , NumArraySlices(0)
75 Пустое тело функции.
```

<a id="sym-1524581"></a>

## FRDGTextureSubresourceLayout::FRDGTextureSubresourceLayout

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 77 · function

```
FRDGTextureSubresourceLayout::FRDGTextureSubresourceLayout(uint32 InNumMips,uint32 InNumArraySlices,uint32 InNumPlaneSlices)
```

AST · строки 77–81

```
78 Инициализирует — : NumMips(InNumMips) , NumPlaneSlices(InNumPlaneSlices) , NumArraySlices(InNumArraySlices)
81 Пустое тело функции.
```

<a id="sym-1524582"></a>

## FRDGTextureSubresourceLayout::FRDGTextureSubresourceLayout

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 83 · function

```
FRDGTextureSubresourceLayout::FRDGTextureSubresourceLayout(const FRHITextureDesc & Desc)
```

AST · строки 83–85

```
84 Инициализирует — : FRDGTextureSubresourceLayout(Desc.NumMips, Desc.ArraySize * (Desc.IsTextureCube() ? 6 : 1), IsStencilFormat(Desc.Format) ? 2 : 1)
85 Пустое тело функции.
```

<a id="sym-1524583"></a>

## FRDGTextureSubresourceLayout::GetSubresourceCount

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 87 · function

```
uint32 FRDGTextureSubresourceLayout::GetSubresourceCount() const
```

AST · строки 87–90

```
89 Возвращает NumMips * NumArraySlices * NumPlaneSlices
```

<a id="sym-1524584"></a>

## FRDGTextureSubresourceLayout::GetSubresourceIndex

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 92 · function

```
uint32 FRDGTextureSubresourceLayout::GetSubresourceIndex(FRDGTextureSubresource Subresource) const
```

AST · строки 92–96

```
94 Вызывает check(Subresource < GetMaxSubresource())
95 Возвращает Subresource.MipIndex + (Subresource.ArraySlice * NumMips) + (Subresource.PlaneSlice * NumMips * NumArraySlices)
```

<a id="sym-1524585"></a>

## FRDGTextureSubresourceLayout::GetSubresource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 98 · function

```
FRDGTextureSubresource FRDGTextureSubresourceLayout::GetSubresource(uint32 Index) const
```

AST · строки 98–105

```
100 Объявляет — FRDGTextureSubresource Subresource;
101 Записывает в Subresource.MipIndex значение Index % NumMips
102 Записывает в Subresource.ArraySlice значение (Index / NumMips) % NumArraySlices
103 Записывает в Subresource.PlaneSlice значение Index / (NumMips * NumArraySlices)
104 Возвращает Subresource
```

<a id="sym-1524586"></a>

## FRDGTextureSubresourceLayout::GetMaxSubresource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 107 · function

```
FRDGTextureSubresource FRDGTextureSubresourceLayout::GetMaxSubresource() const
```

Возвращает результат FRDGTextureSubresource с аргументами NumMips, NumArraySlices, NumPlaneSlices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает FRDGTextureSubresource(NumMips, NumArraySlices, NumPlaneSlices)
```

<a id="sym-1524587"></a>

## FRDGTextureSubresourceLayout::operator ==

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 112 · function

```
bool FRDGTextureSubresourceLayout::operator ==(FRDGTextureSubresourceLayout const & RHS) const
```

AST · строки 112–117

```
114 Возвращает NumMips == RHS.NumMips && NumPlaneSlices == RHS.NumPlaneSlices && NumArraySlices == RHS.NumArraySlices
```

<a id="sym-1524588"></a>

## FRDGTextureSubresourceLayout::operator !=

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 119 · function

```
bool FRDGTextureSubresourceLayout::operator !=(FRDGTextureSubresourceLayout const & RHS) const
```

AST · строки 119–122

```
121 Возвращает !(*this == RHS)
```

<a id="sym-1524589"></a>

## FRDGTextureSubresourceRange::FRDGTextureSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 131 · function

```
FRDGTextureSubresourceRange::FRDGTextureSubresourceRange()
```

AST · строки 131–138

```
132 Инициализирует — : MipIndex(0) , PlaneSlice(0) , ArraySlice(0) , NumMips(0) , NumPlaneSlices(0) , NumArraySlices(0)
138 Пустое тело функции.
```

<a id="sym-1524590"></a>

## FRDGTextureSubresourceRange::FRDGTextureSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 140 · function

```
FRDGTextureSubresourceRange::FRDGTextureSubresourceRange(FRDGTextureSubresourceLayout Layout)
```

AST · строки 140–147

```
141 Инициализирует — : MipIndex(0) , PlaneSlice(0) , ArraySlice(0) , NumMips(Layout.NumMips) , NumPlaneSlices(Layout.NumPlaneSlices) , NumArraySlices(Layout.NumArraySlices)
147 Пустое тело функции.
```

<a id="sym-1524591"></a>

## FRDGTextureSubresourceRange::operator ==

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 149 · function

```
bool FRDGTextureSubresourceRange::operator ==(FRDGTextureSubresourceRange const & RHS) const
```

AST · строки 149–157

```
151 Возвращает MipIndex == RHS.MipIndex && PlaneSlice == RHS.PlaneSlice && ArraySlice == RHS.ArraySlice && NumMips == RHS.NumMips && NumPlaneSlices == RHS.NumPlaneSlices && NumArraySlices == RHS.NumArraySlices
```

<a id="sym-1524592"></a>

## FRDGTextureSubresourceRange::operator !=

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 159 · function

```
bool FRDGTextureSubresourceRange::operator !=(FRDGTextureSubresourceRange const & RHS) const
```

AST · строки 159–162

```
161 Возвращает !(*this == RHS)
```

<a id="sym-1524593"></a>

## FRDGTextureSubresourceRange::GetSubresourceCount

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 164 · function

```
uint32 FRDGTextureSubresourceRange::GetSubresourceCount() const
```

AST · строки 164–167

```
166 Возвращает NumMips * NumArraySlices * NumPlaneSlices
```

<a id="sym-1524594"></a>

## FRDGTextureSubresourceRange::GetMinSubresource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 169 · function

```
FRDGTextureSubresource FRDGTextureSubresourceRange::GetMinSubresource() const
```

Возвращает результат FRDGTextureSubresource с аргументами MipIndex, ArraySlice, PlaneSlice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает FRDGTextureSubresource(MipIndex, ArraySlice, PlaneSlice)
```

<a id="sym-1524595"></a>

## FRDGTextureSubresourceRange::GetMaxSubresource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 174 · function

```
FRDGTextureSubresource FRDGTextureSubresourceRange::GetMaxSubresource() const
```

Возвращает результат FRDGTextureSubresource с аргументами MipIndex + NumMips, ArraySlice + NumArraySlices, PlaneSlice + NumPlaneSlices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FRDGTextureSubresource(MipIndex + NumMips, ArraySlice + NumArraySlices, PlaneSlice + NumPlaneSlices)
```

<a id="sym-1524596"></a>

## FRDGTextureSubresourceRange::EnumerateSubresources

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 180 · function

```
void FRDGTextureSubresourceRange::EnumerateSubresources(TFunction Function) const
```

AST · строки 180–195

```
182 Объявляет — const FRDGTextureSubresource MaxSubresource = GetMaxSubresource();
183 Объявляет — const FRDGTextureSubresource MinSubresource = GetMinSubresource();
185 Цикл — for (uint32 LocalPlaneSlice = MinSubresource.PlaneSlice; LocalPlaneSlice < MaxSubresource.PlaneSlice; ++LocalPlaneSlice)
187   Цикл — for (uint32 LocalArraySlice = MinSubresource.ArraySlice; LocalArraySlice < MaxSubresource.ArraySlice; ++LocalArraySlice)
189     Цикл — for (uint32 LocalMipIndex = MinSubresource.MipIndex; LocalMipIndex < MaxSubresource.MipIndex; ++LocalMipIndex)
191       Вызывает Function(FRDGTextureSubresource(LocalMipIndex, LocalArraySlice, LocalPlaneSlice))
```

<a id="sym-1524597"></a>

## FRDGTextureSubresourceRange::IsWholeResource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 197 · function

```
bool FRDGTextureSubresourceRange::IsWholeResource(const FRDGTextureSubresourceLayout & Layout) const
```

AST · строки 197–205

```
199 Возвращает MipIndex == 0 && PlaneSlice == 0 && ArraySlice == 0 && NumMips == Layout.NumMips && NumPlaneSlices == Layout.NumPlaneSlices && NumArraySlices == Layout.NumArraySlices
```

<a id="sym-1524598"></a>

## FRDGTextureSubresourceRange::IsValid

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 207 · function

```
bool FRDGTextureSubresourceRange::IsValid(const FRDGTextureSubresourceLayout & Layout) const
```

AST · строки 207–212

```
209 Возвращает MipIndex + NumMips <= Layout.NumMips && PlaneSlice + NumPlaneSlices <= Layout.NumPlaneSlices && ArraySlice + NumArraySlices <= Layout.NumArraySlices
```

<a id="sym-1524599"></a>

## VerifyLayout

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 223 · function

```
void VerifyLayout(const TRDGTextureSubresourceArray<ElementType,AllocatorType> & SubresourceArray,const FRDGTextureSubresourceLayout & Layout)
```

AST · строки 223–227

```
225 Вызывает checkf(Layout.GetSubresourceCount() > 0, TEXT("Subresource layout has no subresources."))
226 Вызывает checkf(SubresourceArray.Num() == Layout.GetSubresourceCount(), TEXT("Subresource array does not match the subresource layout."))
```

<a id="sym-1524600"></a>

## InitTextureSubresources

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 230 · function

```
void InitTextureSubresources(TRDGTextureSubresourceArray<ElementType,AllocatorType> & SubresourceArray,const FRDGTextureSubresourceLayout & Layout,const ElementType & Element={})
```

AST · строки 230–238

```
232 Объявляет — const uint32 SubresourceCount = Layout.GetSubresourceCount();
233 Вызывает SubresourceArray.SetNumUninitialized(SubresourceCount, EAllowShrinking::No)
234 Цикл — for (uint32 SubresourceIndex = 0; SubresourceIndex < SubresourceCount; ++SubresourceIndex)
236   Записывает в SubresourceArray[SubresourceIndex] значение Element
```

<a id="sym-1524601"></a>

## GetSubresource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 241 · function

```
const ElementType & GetSubresource(const TRDGTextureSubresourceArray<ElementType,AllocatorType> & SubresourceArray,const FRDGTextureSubresourceLayout & Layout,FRDGTextureSubresource Subresource)
```

Границы Ctags · строки 241–245

```
243 Вызывает VerifyLayout(SubresourceArray, Layout)
244 Возвращает SubresourceArray[Layout.GetSubresourceIndex(Subresource)]
```

<a id="sym-1524602"></a>

## GetSubresource

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 248 · function

```
ElementType & GetSubresource(TRDGTextureSubresourceArray<ElementType,AllocatorType> & SubresourceArray,const FRDGTextureSubresourceLayout & Layout,FRDGTextureSubresource Subresource)
```

Границы Ctags · строки 248–252

```
250 Вызывает VerifyLayout(SubresourceArray, Layout)
251 Возвращает SubresourceArray[Layout.GetSubresourceIndex(Subresource)]
```

<a id="sym-1524603"></a>

## EnumerateSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 255 · function

```
void EnumerateSubresourceRange(TRDGTextureSubresourceArray<ElementType,AllocatorType> & SubresourceArray,const FRDGTextureSubresourceLayout & Layout,const FRDGTextureSubresourceRange & Range,FunctionType Function)
```

AST · строки 255–262

```
257 Вызывает VerifyLayout(SubresourceArray, Layout)
258 Вызывает Range.EnumerateSubresources([&](FRDGTextureSubresource Subresource) { Function(GetSubresource(SubresourceArray, Layout, Subresource)); })
```

<a id="sym-1524604"></a>

## EnumerateSubresourceRange::__anon28dc0e690102

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 259 · function

```
EnumerateSubresourceRange::__anon28dc0e690102(FRDGTextureSubresource Subresource)
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [&]
260 Вызывает Function(GetSubresource(SubresourceArray, Layout, Subresource))
```

<a id="sym-1524605"></a>

## EnumerateSubresourceRange

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 265 · function

```
void EnumerateSubresourceRange(const TRDGTextureSubresourceArray<ElementType,AllocatorType> & SubresourceArray,const FRDGTextureSubresourceLayout & Layout,const FRDGTextureSubresourceRange & Range,FunctionType Function)
```

AST · строки 265–272

```
267 Вызывает VerifyLayout(SubresourceArray, Layout)
268 Вызывает Range.EnumerateSubresources([&](FRDGTextureSubresource Subresource) { Function(GetSubresource(SubresourceArray, Layout, Subresource)); })
```

<a id="sym-1524606"></a>

## EnumerateSubresourceRange::__anon28dc0e690202

Source/Runtime/RenderCore/Public/RenderGraphTextureSubresource.h, строка 269 · function

```
EnumerateSubresourceRange::__anon28dc0e690202(FRDGTextureSubresource Subresource)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [&]
270 Вызывает Function(GetSubresource(SubresourceArray, Layout, Subresource))
```

<a id="sym-1524607"></a>

## FRDGTrace::FRDGTrace

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 28 · prototype

```
FRDGTrace::FRDGTrace()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520730)

<a id="sym-1524608"></a>

## FRDGTrace::OutputGraphBegin

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 30 · prototype

```
void FRDGTrace::OutputGraphBegin()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520732)

<a id="sym-1524609"></a>

## FRDGTrace::OutputGraphEnd

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 31 · prototype

```
void FRDGTrace::OutputGraphEnd(const FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520733)

<a id="sym-1524610"></a>

## FRDGTrace::AddResource

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 33 · prototype

```
void FRDGTrace::AddResource(FRDGViewableResource * Resource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520738)

<a id="sym-1524611"></a>

## FRDGTrace::AddTexturePassDependency

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 34 · prototype

```
void FRDGTrace::AddTexturePassDependency(FRDGTexture * Texture,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520739)

<a id="sym-1524612"></a>

## FRDGTrace::AddBufferPassDependency

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 35 · prototype

```
void FRDGTrace::AddBufferPassDependency(FRDGBuffer * Buffer,FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520740)

<a id="sym-1524613"></a>

## FRDGTrace::IsEnabled

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 39 · prototype

```
bool FRDGTrace::IsEnabled() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520731)

<a id="sym-1524614"></a>

## RenderTracing::BeginExecuteRDGPass

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 54 · prototype

```
void RenderTracing::BeginExecuteRDGPass(const FRDGPass & Pass,const FRHICommandListBase & CmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520743)

<a id="sym-1524615"></a>

## RenderTracing::EndExecuteRDGPass

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 55 · prototype

```
void RenderTracing::EndExecuteRDGPass(const FRDGPass & Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520744)

<a id="sym-1524616"></a>

## RenderTracing::BeginExecuteDispatchPass

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 56 · prototype

```
void RenderTracing::BeginExecuteDispatchPass(const FRDGDispatchPass & Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520745)

<a id="sym-1524617"></a>

## RenderTracing::AddDispatchPassCommandList

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 57 · prototype

```
void RenderTracing::AddDispatchPassCommandList(const FRDGDispatchPass & Pass,const FRHICommandListBase & CmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520746)

<a id="sym-1524618"></a>

## RenderTracing::EndExecuteDispatchPass

Source/Runtime/RenderCore/Public/RenderGraphTrace.h, строка 58 · prototype

```
void RenderTracing::EndExecuteDispatchPass(const FRDGDispatchPass & Pass,const FRHICommandListBase * EpilogueCmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520747)

<a id="sym-1524619"></a>

## HasBeenProduced

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 51 · function

```
bool HasBeenProduced(FRDGViewableResource * Resource)
```

AST · строки 51–54

```
53 Возвращает Resource && Resource->HasBeenProduced()
```

<a id="sym-1524620"></a>

## GetIfProduced

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 57 · function

```
FRDGTextureRef GetIfProduced(FRDGTextureRef Texture,FRDGTextureRef FallbackTexture=nullptr)
```

AST · строки 57–60

```
59 Возвращает HasBeenProduced(Texture) ? Texture : FallbackTexture
```

<a id="sym-1524621"></a>

## GetIfProduced

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 63 · function

```
FRDGBufferRef GetIfProduced(FRDGBufferRef Buffer,FRDGBufferRef FallbackBuffer=nullptr)
```

AST · строки 63–66

```
65 Возвращает HasBeenProduced(Buffer) ? Buffer : FallbackBuffer
```

<a id="sym-1524622"></a>

## GetLoadActionIfProduced

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 69 · function

```
ERenderTargetLoadAction GetLoadActionIfProduced(FRDGTextureRef Texture,ERenderTargetLoadAction ActionIfNotProduced)
```

AST · строки 69–72

```
71 Возвращает HasBeenProduced(Texture) ? ERenderTargetLoadAction::ELoad : ActionIfNotProduced
```

<a id="sym-1524623"></a>

## GetLoadBindingIfProduced

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 75 · function

```
FRenderTargetBinding GetLoadBindingIfProduced(FRDGTextureRef Texture,ERenderTargetLoadAction ActionIfNotProduced)
```

AST · строки 75–78

```
77 Возвращает FRenderTargetBinding(Texture, GetLoadActionIfProduced(Texture, ActionIfNotProduced))
```

<a id="sym-1524624"></a>

## TryGetRHI

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 81 · function

```
FRHITexture * TryGetRHI(FRDGTextureRef Texture)
```

AST · строки 81–84

```
83 Возвращает Texture ? Texture->GetRHI() : nullptr
```

<a id="sym-1524625"></a>

## TryGetRHI

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 86 · function

```
FRHIBuffer * TryGetRHI(FRDGBuffer * Buffer)
```

AST · строки 86–89

```
88 Возвращает Buffer ? Buffer->GetRHI() : nullptr
```

<a id="sym-1524626"></a>

## TryGetRHI

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 91 · function

```
FRHIBuffer * TryGetRHI(FRDGPooledBuffer * Buffer)
```

AST · строки 91–94

```
93 Возвращает Buffer ? Buffer->GetRHI() : nullptr
```

<a id="sym-1524627"></a>

## TryGetSRV

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 96 · function

```
FRHIShaderResourceView * TryGetSRV(FRDGPooledBuffer * Buffer)
```

AST · строки 96–99

```
98 Возвращает Buffer ? Buffer->GetSRV() : 0
```

<a id="sym-1524628"></a>

## TryGetSize

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 101 · function

```
uint64 TryGetSize(const FRDGBuffer * Buffer)
```

AST · строки 101–104

```
103 Возвращает Buffer ? Buffer->GetSize() : 0
```

<a id="sym-1524629"></a>

## TryGetSize

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 106 · function

```
uint64 TryGetSize(const FRDGPooledBuffer * Buffer)
```

AST · строки 106–109

```
108 Возвращает Buffer ? Buffer->GetSize() : 0
```

<a id="sym-1524630"></a>

## IsRegistered

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 111 · function

```
bool IsRegistered(FRDGBuilder & GraphBuilder,const TRefCountPtr<IPooledRenderTarget> & RenderTarget)
```

AST · строки 111–114

```
113 Возвращает GraphBuilder.FindExternalTexture(RenderTarget) != nullptr
```

<a id="sym-1524631"></a>

## IsRegistered

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 116 · function

```
bool IsRegistered(FRDGBuilder & GraphBuilder,const TRefCountPtr<FRDGPooledBuffer> & Buffer)
```

AST · строки 116–119

```
118 Возвращает GraphBuilder.FindExternalBuffer(Buffer) != nullptr
```

<a id="sym-1524632"></a>

## GetRenderTargetBindings

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 121 · function

```
FRenderTargetBindingSlots GetRenderTargetBindings(ERenderTargetLoadAction ColorLoadAction,TArrayView<FRDGTextureRef> ColorTextures)
```

AST · строки 121–132

```
123 Вызывает check(ColorTextures.Num() <= MaxSimultaneousRenderTargets)
125 Объявляет — FRenderTargetBindingSlots BindingSlots;
126 Цикл — for (int32 Index = 0, Count = ColorTextures.Num(); Index < Count; ++Index)
128   Вызывает check(ColorTextures[Index])
129   Записывает в BindingSlots[Index] значение FRenderTargetBinding(ColorTextures[Index], ColorLoadAction)
131 Возвращает BindingSlots
```

<a id="sym-1524633"></a>

## FTextureRenderTargetBinding::FTextureRenderTargetBinding

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 140 · function

```
FTextureRenderTargetBinding::FTextureRenderTargetBinding()
```

AST · строки 140–144

```
141 Инициализирует — : Texture(nullptr) , ArraySlice(-1) , bNeverClear(false)
144 Пустое тело функции.
```

<a id="sym-1524634"></a>

## FTextureRenderTargetBinding::FTextureRenderTargetBinding

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 146 · function

```
FTextureRenderTargetBinding::FTextureRenderTargetBinding(FRDGTextureRef InTexture,bool bInNeverClear)
```

AST · строки 146–150

```
147 Инициализирует — : Texture(InTexture) , ArraySlice(-1) , bNeverClear(bInNeverClear)
150 Пустое тело функции.
```

<a id="sym-1524635"></a>

## FTextureRenderTargetBinding::FTextureRenderTargetBinding

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 152 · function

```
FTextureRenderTargetBinding::FTextureRenderTargetBinding(FRDGTextureRef InTexture,int16 InArraySlice=-1,bool bInNeverClear=false)
```

AST · строки 152–156

```
153 Инициализирует — : Texture(InTexture) , ArraySlice(InArraySlice) , bNeverClear(bInNeverClear)
156 Пустое тело функции.
```

<a id="sym-1524636"></a>

## GetRenderTargetBindings

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 158 · function

```
FRenderTargetBindingSlots GetRenderTargetBindings(ERenderTargetLoadAction ColorLoadAction,TArrayView<FTextureRenderTargetBinding> ColorTextures)
```

AST · строки 158–173

```
160 Вызывает check(ColorTextures.Num() <= MaxSimultaneousRenderTargets)
162 Объявляет — FRenderTargetBindingSlots BindingSlots;
163 Цикл — for (int32 Index = 0, Count = ColorTextures.Num(); Index < Count; ++Index)
165   Вызывает check(ColorTextures[Index].Texture)
166   Записывает в BindingSlots[Index] значение FRenderTargetBinding(ColorTextures[Index].Texture, ColorLoadAction, 0, ColorTextures[Index].ArraySlice)
167   Если (ColorLoadAction == ERenderTargetLoadAction::EClear && ColorTextures[Index].bNeverClear)
169     Вызывает BindingSlots[Index].SetLoadAction(ERenderTargetLoadAction::ELoad)
172 Возвращает BindingSlots
```

<a id="sym-1524637"></a>

## ClearUnusedGraphResourcesImpl

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 181 · prototype

```
void ClearUnusedGraphResourcesImpl(const FShaderParameterBindings & ShaderBindings,const FShaderParametersMetadata * ParametersMetadata,void * InoutParameters,std::initializer_list<FRDGResourceRef> ExcludeList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520748)

Комментарий исходника

```
Clears all render graph tracked resources that are not bound by a shader.
Excludes any resources on the ExcludeList from being cleared regardless of whether the 
shader binds them or not. This is needed for resources that are used outside of shader
bindings such as indirect arguments buffers.
```

<a id="sym-1524638"></a>

## ClearUnusedGraphResourcesImpl

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 188 · prototype

```
void ClearUnusedGraphResourcesImpl(TArrayView<const FShaderParameterBindings * > ShaderBindingsList,const FShaderParametersMetadata * ParametersMetadata,void * InoutParameters,std::initializer_list<FRDGResourceRef> ExcludeList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520749)

Комментарий исходника

```
Similar to the function above, but takes a list of shader bindings and only clears if none of the shaders contain the resource.
```

<a id="sym-1524639"></a>

## ClearUnusedGraphResources

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 195 · function

```
void ClearUnusedGraphResources(const TShaderRef<TShaderClass> & Shader,const FShaderParametersMetadata * ParametersMetadata,typename TShaderClass::FParameters * InoutParameters,std::initializer_list<FRDGResourceRef> ExcludeList={})
```

AST · строки 195–208

```
204 Вызывает ValidateShaderParameters(Shader, ParametersMetadata, InoutParameters)
207 Возвращает ClearUnusedGraphResourcesImpl(Shader->Bindings, ParametersMetadata, InoutParameters, ExcludeList)
```

<a id="sym-1524640"></a>

## ClearUnusedGraphResources

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 211 · function

```
void ClearUnusedGraphResources(const TShaderRef<TShaderClass> & Shader,typename TShaderClass::FParameters * InoutParameters,std::initializer_list<FRDGResourceRef> ExcludeList={})
```

AST · строки 211–218

```
216 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
217 Возвращает ClearUnusedGraphResources(Shader, ParametersMetadata, InoutParameters, MoveTemp(ExcludeList))
```

<a id="sym-1524641"></a>

## ClearUnusedGraphResources

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 221 · function

```
void ClearUnusedGraphResources(const TShaderRef<TShaderClassA> & ShaderA,const TShaderRef<TShaderClassB> & ShaderB,TPassParameterStruct * InoutParameters,std::initializer_list<FRDGResourceRef> ExcludeList={})
```

AST · строки 221–240

```
227 Операция — static_assert(std::is_same_v<typename TShaderClassA::FParameters, TPassParameterStruct>, "First shader FParameter type must match pass parameters.");
228 Операция — static_assert(std::is_same_v<typename TShaderClassB::FParameters, TPassParameterStruct>, "Second shader FParameter type must match pass parameters.");
229 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TPassParameterStruct::FTypeInfo::GetStructMetadata();
234 Вызывает ValidateShaderParameters(ShaderA, ParametersMetadata, InoutParameters)
235 Вызывает ValidateShaderParameters(ShaderB, ParametersMetadata, InoutParameters)
238 Объявляет — const FShaderParameterBindings* ShaderBindings[] = { &ShaderA->Bindings, &ShaderB->Bindings };
239 Возвращает ClearUnusedGraphResourcesImpl(ShaderBindings, ParametersMetadata, InoutParameters, ExcludeList)
```

<a id="sym-1524642"></a>

## RegisterExternalTextureWithFallback

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 248 · prototype

```
FRDGTextureRef RegisterExternalTextureWithFallback(FRDGBuilder & GraphBuilder,const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,const TRefCountPtr<IPooledRenderTarget> & FallbackPooledTexture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520750)

Комментарий исходника

```
Register external texture with fallback if the resource is invalid.

CAUTION: use this function very wisely. It may actually remove shader parameter validation
failure when a pass is actually trying to access a resource not yet or no longer available.
```

<a id="sym-1524643"></a>

## TryRegisterExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 254 · function

```
FRDGTextureRef TryRegisterExternalTexture(FRDGBuilder & GraphBuilder,const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,ERDGTextureFlags Flags=ERDGTextureFlags::None)
```

AST · строки 254–260

```
259 Возвращает ExternalPooledTexture ? GraphBuilder.RegisterExternalTexture(ExternalPooledTexture, Flags) : nullptr
```

<a id="sym-1524644"></a>

## TryRegisterExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 263 · function

```
FRDGBufferRef TryRegisterExternalBuffer(FRDGBuilder & GraphBuilder,const TRefCountPtr<FRDGPooledBuffer> & ExternalPooledBuffer,ERDGBufferFlags Flags=ERDGBufferFlags::None)
```

AST · строки 263–269

```
268 Возвращает ExternalPooledBuffer ? GraphBuilder.RegisterExternalBuffer(ExternalPooledBuffer, Flags) : nullptr
```

<a id="sym-1524645"></a>

## RegisterExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 271 · function

```
FRDGTextureRef RegisterExternalTexture(FRDGBuilder & GraphBuilder,FRHITexture * Texture,const TCHAR * NameIfUnregistered,ERDGTextureFlags Flags)
```

AST · строки 271–279

```
273 Если (FRDGTextureRef FoundTexture = GraphBuilder.FindExternalTexture(Texture))
275   Возвращает FoundTexture
278 Возвращает GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Texture, NameIfUnregistered), Flags)
```

<a id="sym-1524646"></a>

## RegisterExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 281 · function

```
FRDGTextureRef RegisterExternalTexture(FRDGBuilder & GraphBuilder,FRHITexture * Texture,const TCHAR * NameIfUnregistered)
```

Возвращает результат RegisterExternalTexture с аргументами GraphBuilder, Texture, NameIfUnregistered, ERDGTextureFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает RegisterExternalTexture(GraphBuilder, Texture, NameIfUnregistered, ERDGTextureFlags::None)
```

<a id="sym-1524647"></a>

## FRDGTextureMSAA::FRDGTextureMSAA

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 289 · prototype

```
FRDGTextureMSAA::FRDGTextureMSAA()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524648"></a>

## FRDGTextureMSAA::FRDGTextureMSAA

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 291 · function

```
FRDGTextureMSAA::FRDGTextureMSAA(FRDGTextureRef InTarget,FRDGTextureRef InResolve)
```

AST · строки 291–294

```
292 Инициализирует — : Target(InTarget) , Resolve(InResolve)
294 Пустое тело функции.
```

<a id="sym-1524649"></a>

## FRDGTextureMSAA::FRDGTextureMSAA

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 296 · function

```
FRDGTextureMSAA::FRDGTextureMSAA(FRDGTextureRef InTexture)
```

AST · строки 296–299

```
297 Инициализирует — : Target(InTexture) , Resolve(InTexture)
299 Пустое тело функции.
```

<a id="sym-1524650"></a>

## FRDGTextureMSAA::IsValid

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 301 · function

```
bool FRDGTextureMSAA::IsValid() const
```

AST · строки 301–304

```
303 Возвращает Target != nullptr && Resolve != nullptr
```

<a id="sym-1524651"></a>

## FRDGTextureMSAA::IsSeparate

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 306 · function

```
bool FRDGTextureMSAA::IsSeparate() const
```

Результат определяет оператор != для левого операнда Target и правого операнда Resolve.

AST · строки 306–309

```
308 Возвращает Target != Resolve
```

<a id="sym-1524652"></a>

## FRDGTextureMSAA::operator ==

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 311 · function

```
bool FRDGTextureMSAA::operator ==(FRDGTextureMSAA Other) const
```

AST · строки 311–314

```
313 Возвращает Target == Other.Target && Resolve == Other.Resolve
```

<a id="sym-1524653"></a>

## FRDGTextureMSAA::operator !=

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 316 · function

```
bool FRDGTextureMSAA::operator !=(FRDGTextureMSAA Other) const
```

AST · строки 316–319

```
318 Возвращает !(*this == Other)
```

<a id="sym-1524654"></a>

## CreateTextureMSAA

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 325 · prototype

```
FRDGTextureMSAA CreateTextureMSAA(FRDGBuilder & GraphBuilder,FRDGTextureDesc Desc,const TCHAR * NameMultisampled,const TCHAR * NameResolved,ETextureCreateFlags ResolveFlagsToAdd=TexCreate_None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520751)

<a id="sym-1524655"></a>

## FComputeShaderUtils::GetGroupCount

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 339 · function

```
FIntVector FComputeShaderUtils::GetGroupCount(const int32 ThreadCount,const int32 GroupSize)
```

AST · строки 339–345

```
341 Возвращает FIntVector( FMath::DivideAndRoundUp(ThreadCount, GroupSize), 1, 1)
```

<a id="sym-1524656"></a>

## FComputeShaderUtils::GetGroupCount

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 346 · function

```
FIntVector FComputeShaderUtils::GetGroupCount(const FIntPoint & ThreadCount,const FIntPoint & GroupSize)
```

AST · строки 346–352

```
348 Возвращает FIntVector( FMath::DivideAndRoundUp(ThreadCount.X, GroupSize.X), FMath::DivideAndRoundUp(ThreadCount.Y, GroupSize.Y), 1)
```

<a id="sym-1524657"></a>

## FComputeShaderUtils::GetGroupCount

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 353 · function

```
FIntVector FComputeShaderUtils::GetGroupCount(const FIntPoint & ThreadCount,const int32 GroupSize)
```

AST · строки 353–359

```
355 Возвращает FIntVector( FMath::DivideAndRoundUp(ThreadCount.X, GroupSize), FMath::DivideAndRoundUp(ThreadCount.Y, GroupSize), 1)
```

<a id="sym-1524658"></a>

## FComputeShaderUtils::GetGroupCount

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 360 · function

```
FIntVector FComputeShaderUtils::GetGroupCount(const FIntVector & ThreadCount,const FIntVector & GroupSize)
```

AST · строки 360–366

```
362 Возвращает FIntVector( FMath::DivideAndRoundUp(ThreadCount.X, GroupSize.X), FMath::DivideAndRoundUp(ThreadCount.Y, GroupSize.Y), FMath::DivideAndRoundUp(ThreadCount.Z, GroupSize.Z))
```

<a id="sym-1524659"></a>

## FComputeShaderUtils::GetGroupCount

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 367 · function

```
FIntVector FComputeShaderUtils::GetGroupCount(const FIntVector & ThreadCount,const int32 GroupSize)
```

AST · строки 367–373

```
369 Возвращает FIntVector( FMath::DivideAndRoundUp(ThreadCount.X, GroupSize), FMath::DivideAndRoundUp(ThreadCount.Y, GroupSize), FMath::DivideAndRoundUp(ThreadCount.Z, GroupSize))
```

<a id="sym-1524660"></a>

## FComputeShaderUtils::GetGroupCountWrapped

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 388 · function

```
FIntVector FComputeShaderUtils::GetGroupCountWrapped(const int32 TargetGroupCount)
```

AST · строки 388–408

```
390 Вызывает check(GRHIMaxDispatchThreadGroupsPerDimension.X >= WrappedGroupStride && GRHIMaxDispatchThreadGroupsPerDimension.Y >= WrappedGroupStride)
392 Объявляет — FIntVector GroupCount(TargetGroupCount, 1, 1);
394 Если (GroupCount.X > GRHIMaxDispatchThreadGroupsPerDimension.X)
396   Записывает в GroupCount.Y значение FMath::DivideAndRoundUp(GroupCount.X, WrappedGroupStride)
397   Записывает в GroupCount.X значение WrappedGroupStride
399 Если (GroupCount.Y > GRHIMaxDispatchThreadGroupsPerDimension.Y)
401   Записывает в GroupCount.Z значение FMath::DivideAndRoundUp(GroupCount.Y, WrappedGroupStride)
402   Записывает в GroupCount.Y значение WrappedGroupStride
405 Вызывает check(TargetGroupCount <= GroupCount.X * GroupCount.Y * GroupCount.Z)
407 Возвращает GroupCount
```

<a id="sym-1524661"></a>

## FComputeShaderUtils::GetGroupCountWrapped

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 416 · function

```
FIntVector FComputeShaderUtils::GetGroupCountWrapped(const int32 ThreadCount,const int32 GroupSize)
```

AST · строки 416–419

```
418 Возвращает GetGroupCountWrapped(FMath::DivideAndRoundUp(ThreadCount, GroupSize))
```

<a id="sym-1524662"></a>

## FComputeShaderUtils::ValidateGroupCount

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 421 · function

```
void FComputeShaderUtils::ValidateGroupCount(const FIntVector & GroupCount)
```

AST · строки 421–426

```
423 Вызывает ensure(GroupCount.X <= GRHIMaxDispatchThreadGroupsPerDimension.X)
424 Вызывает ensure(GroupCount.Y <= GRHIMaxDispatchThreadGroupsPerDimension.Y)
425 Вызывает ensure(GroupCount.Z <= GRHIMaxDispatchThreadGroupsPerDimension.Z)
```

<a id="sym-1524663"></a>

## FComputeShaderUtils::ValidateIndirectArgsBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 428 · function

```
void FComputeShaderUtils::ValidateIndirectArgsBuffer(uint32 IndirectArgsBufferSize,uint32 IndirectArgOffset)
```

AST · строки 428–439

```
430 Объявляет — constexpr uint32 IndirectArgsSize = sizeof(FRHIDispatchIndirectParametersNoPadding);
431 Вызывает checkf((IndirectArgOffset % 4) == 0, TEXT("IndirectArgOffset for compute shader indirect dispatch needs to be a multiple of 4."))
432 Вызывает checkf( (IndirectArgOffset + IndirectArgsSize) <= IndirectArgsBufferSize, TEXT("Indirect parameters buffer for compute shader indirect dispatch at byte offset %d doesn't have enough room for one element."), IndirectArgOffset)
436 Ветка препроцессора — #if PLATFORM_DISPATCH_INDIRECT_ARGUMENT_BOUNDARY_SIZE != 0
437   Вызывает checkf(IndirectArgOffset / PLATFORM_DISPATCH_INDIRECT_ARGUMENT_BOUNDARY_SIZE == (IndirectArgOffset + IndirectArgsSize - 1) / PLATFORM_DISPATCH_INDIRECT_ARGUMENT_BOUNDARY_SIZE, TEXT("Compute indirect dispatch arguments cannot cross %d byte boundary."), PLATFORM_DISPATCH_INDIRECT_ARGUMENT_BOUNDARY_SIZE)
```

<a id="sym-1524664"></a>

## FComputeShaderUtils::ValidateIndirectArgsBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 441 · function

```
void FComputeShaderUtils::ValidateIndirectArgsBuffer(const FRDGBufferRef IndirectArgsBuffer,uint32 IndirectArgOffset)
```

AST · строки 441–446

```
443 Вызывает checkf(EnumHasAnyFlags(IndirectArgsBuffer->Desc.Usage, EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::ByteAddressBuffer), TEXT("The buffer %s needs to be a vertex or byte address buffer to be used as an indirect dispatch parameters"), IndirectArgsBuffer->Name)
444 Вызывает checkf(EnumHasAnyFlags(IndirectArgsBuffer->Desc.Usage, EBufferUsageFlags::DrawIndirect), TEXT("The buffer %s for indirect dispatch parameters was not flagged with BUF_DrawIndirect"), IndirectArgsBuffer->Name)
445 Вызывает ValidateIndirectArgsBuffer(IndirectArgsBuffer->GetSize(), IndirectArgOffset)
```

<a id="sym-1524665"></a>

## FComputeShaderUtils::Private::PrepareDispatch

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 451 · function

```
void FComputeShaderUtils::Private::PrepareDispatch(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const FShaderParametersMetadata * ParametersMetadata,const typename TShaderClass::FParameters & Parameters)
```

AST · строки 451–460

```
457 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
458 Вызывает SetComputePipelineState(RHICmdList, { ShaderRHI, ComputeShader.GetSpecializationConstants() })
459 Вызывает SetShaderParameters(RHICmdList, ComputeShader, ShaderRHI, ParametersMetadata, Parameters)
```

<a id="sym-1524666"></a>

## FComputeShaderUtils::Private::PrepareDispatch

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 463 · function

```
void FComputeShaderUtils::Private::PrepareDispatch(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const typename TShaderClass::FParameters & Parameters)
```

AST · строки 463–470

```
468 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
469 Вызывает PrepareDispatch(RHICmdList, ComputeShader, ParametersMetadata, Parameters)
```

<a id="sym-1524667"></a>

## FComputeShaderUtils::Private::AfterDispatch

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 473 · function

```
void FComputeShaderUtils::Private::AfterDispatch(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader)
```

AST · строки 473–476

```
475 Вызывает UnsetShaderUAVs(RHICmdList, ComputeShader, ComputeShader.GetComputeShader())
```

<a id="sym-1524668"></a>

## FComputeShaderUtils::Dispatch

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 481 · function

```
void FComputeShaderUtils::Dispatch(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const FShaderParametersMetadata * ParametersMetadata,const typename TShaderClass::FParameters & Parameters,FIntVector GroupCount)
```

AST · строки 481–493

```
488 Вызывает ValidateGroupCount(GroupCount)
490 Вызывает Private::PrepareDispatch(RHICmdList, ComputeShader, ParametersMetadata, Parameters)
491 Вызывает RHICmdList.DispatchComputeShader(GroupCount.X, GroupCount.Y, GroupCount.Z)
492 Вызывает Private::AfterDispatch(RHICmdList, ComputeShader)
```

<a id="sym-1524669"></a>

## FComputeShaderUtils::Dispatch

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 496 · function

```
void FComputeShaderUtils::Dispatch(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const typename TShaderClass::FParameters & Parameters,FIntVector GroupCount)
```

AST · строки 496–504

```
502 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
503 Вызывает Dispatch(RHICmdList, ComputeShader, ParametersMetadata, Parameters, GroupCount)
```

<a id="sym-1524670"></a>

## FComputeShaderUtils::DispatchIndirect

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 508 · function

```
void FComputeShaderUtils::DispatchIndirect(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const typename TShaderClass::FParameters & Parameters,FRHIBuffer * IndirectArgsBuffer,uint32 IndirectArgOffset)
```

AST · строки 508–520

```
515 Вызывает ValidateIndirectArgsBuffer(IndirectArgsBuffer->GetSize(), IndirectArgOffset)
517 Вызывает Private::PrepareDispatch(RHICmdList, ComputeShader, Parameters)
518 Вызывает RHICmdList.DispatchIndirectComputeShader(IndirectArgsBuffer, IndirectArgOffset)
519 Вызывает Private::AfterDispatch(RHICmdList, ComputeShader)
```

<a id="sym-1524671"></a>

## FComputeShaderUtils::DispatchIndirect

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 524 · function

```
void FComputeShaderUtils::DispatchIndirect(FRHIComputeCommandList & RHICmdList,const TShaderRef<TShaderClass> & ComputeShader,const typename TShaderClass::FParameters & Parameters,FRDGBufferRef IndirectArgsBuffer,uint32 IndirectArgOffset)
```

AST · строки 524–536

```
531 Вызывает ValidateIndirectArgsBuffer(IndirectArgsBuffer, IndirectArgOffset)
533 Вызывает Private::PrepareDispatch(RHICmdList, ComputeShader, Parameters)
534 Вызывает RHICmdList.DispatchIndirectComputeShader(IndirectArgsBuffer->GetIndirectRHICallBuffer(), IndirectArgOffset)
535 Вызывает Private::AfterDispatch(RHICmdList, ComputeShader)
```

<a id="sym-1524672"></a>

## FComputeShaderUtils::AddPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 540 · function

```
FRDGPassRef FComputeShaderUtils::AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,ERDGPassFlags PassFlags,const TShaderRef<TShaderClass> & ComputeShader,const FShaderParametersMetadata * ParametersMetadata,typename TShaderClass::FParameters * Parameters,FIntVector GroupCount)
```

AST · строки 540–565

```
549 Вызывает checkf( EnumHasAnyFlags(PassFlags, ERDGPassFlags::Compute | ERDGPassFlags::AsyncCompute) && !EnumHasAnyFlags(PassFlags, ERDGPassFlags::Copy | ERDGPassFlags::Raster), TEXT("AddPass only supports 'Compute' or 'AsyncCompute'."))
553 Вызывает ValidateGroupCount(GroupCount)
554 Вызывает ClearUnusedGraphResources(ComputeShader, ParametersMetadata, Parameters)
556 Возвращает GraphBuilder.AddPass( Forward<FRDGEventName>(PassName), ParametersMetadata, Parameters, PassFlags, [ParametersMetadata, Parameters, ComputeShader, GroupCount](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, ParametersMetadata, *Parameters, GroupCount); })
```

<a id="sym-1524673"></a>

## FComputeShaderUtils::AddPass::__anonee30a6b70102

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 562 · function

```
FComputeShaderUtils::AddPass::__anonee30a6b70102(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 562–564

```
561 Захват лямбды — [ParametersMetadata, Parameters, ComputeShader, GroupCount]
563 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, ParametersMetadata, *Parameters, GroupCount)
```

<a id="sym-1524674"></a>

## FComputeShaderUtils::AddPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 571 · function

```
FRDGPassRef FComputeShaderUtils::AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,ERDGPassFlags PassFlags,const TShaderRef<TShaderClass> & ComputeShader,const FShaderParametersMetadata * ParametersMetadata,typename TShaderClass::FParameters * Parameters,FRDGDispatchGroupCountCallback && GroupCountCallback)
```

AST · строки 571–600

```
580 Вызывает checkf( EnumHasAnyFlags(PassFlags, ERDGPassFlags::Compute | ERDGPassFlags::AsyncCompute) && !EnumHasAnyFlags(PassFlags, ERDGPassFlags::Copy | ERDGPassFlags::Raster), TEXT("AddPass only supports 'Compute' or 'AsyncCompute'."))
584 Вызывает ClearUnusedGraphResources(ComputeShader, ParametersMetadata, Parameters)
586 Возвращает GraphBuilder.AddPass( Forward<FRDGEventName>(PassName), ParametersMetadata, Parameters, PassFlags, [ParametersMetadata, Parameters, ComputeShader, GroupCountCallback = MoveTemp(GroupCountCallback)](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { const FIntVector GroupCount = GroupCountCallback(); if (GroupCount.X > 0 && GroupCount.Y > 0 && GroupCount.Z > 0) { ValidateGroupCount(GroupCount); FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, ParametersMetadata, *Parameters, GroupCount); } })
```

<a id="sym-1524675"></a>

## FComputeShaderUtils::AddPass::__anonee30a6b70202

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 592 · function

```
FComputeShaderUtils::AddPass::__anonee30a6b70202(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 592–599

```
591 Захват лямбды — [ParametersMetadata, Parameters, ComputeShader, GroupCountCallback = MoveTemp(GroupCountCallback)]
593 Объявляет — const FIntVector GroupCount = GroupCountCallback();
594 Если (GroupCount.X > 0 && GroupCount.Y > 0 && GroupCount.Z > 0)
596   Вызывает ValidateGroupCount(GroupCount)
597   Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, ParametersMetadata, *Parameters, GroupCount)
```

<a id="sym-1524676"></a>

## FComputeShaderUtils::AddPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 603 · function

```
FRDGPassRef FComputeShaderUtils::AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,ERDGPassFlags PassFlags,const TShaderRef<TShaderClass> & ComputeShader,typename TShaderClass::FParameters * Parameters,FIntVector GroupCount)
```

AST · строки 603–613

```
611 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
612 Возвращает AddPass(GraphBuilder, Forward<FRDGEventName>(PassName), PassFlags, ComputeShader, ParametersMetadata, Parameters, GroupCount)
```

<a id="sym-1524677"></a>

## FComputeShaderUtils::AddPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 616 · function

```
FRDGPassRef FComputeShaderUtils::AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,const TShaderRef<TShaderClass> & ComputeShader,typename TShaderClass::FParameters * Parameters,FIntVector GroupCount)
```

AST · строки 616–625

```
623 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
624 Возвращает AddPass(GraphBuilder, Forward<FRDGEventName>(PassName), ERDGPassFlags::Compute, ComputeShader, ParametersMetadata, Parameters, GroupCount)
```

<a id="sym-1524678"></a>

## FComputeShaderUtils::AddPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 628 · function

```
FRDGPassRef FComputeShaderUtils::AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,const TShaderRef<TShaderClass> & ComputeShader,typename TShaderClass::FParameters * Parameters,FRDGDispatchGroupCountCallback && GroupCountCallback)
```

AST · строки 628–637

```
635 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
636 Возвращает AddPass(GraphBuilder, Forward<FRDGEventName>(PassName), ERDGPassFlags::Compute, ComputeShader, ParametersMetadata, Parameters, MoveTemp(GroupCountCallback))
```

<a id="sym-1524679"></a>

## FComputeShaderUtils::AddPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 641 · function

```
FRDGPassRef FComputeShaderUtils::AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,ERDGPassFlags PassFlags,const TShaderRef<TShaderClass> & ComputeShader,typename TShaderClass::FParameters * Parameters,FRDGBufferRef IndirectArgsBuffer,uint32 IndirectArgsOffset,FRDGDispatchLateParamCallback && DispatchLateParamCallback=FRDGDispatchLateParamCallback ())
```

AST · строки 641–673

```
651 Вызывает checkf(PassFlags == ERDGPassFlags::Compute || PassFlags == ERDGPassFlags::AsyncCompute, TEXT("AddPass only supports 'Compute' or 'AsyncCompute'."))
652 Вызывает checkf(IndirectArgsBuffer->Desc.Usage & BUF_DrawIndirect, TEXT("The buffer %s was not flagged for indirect draw parameters"), IndirectArgsBuffer->Name)
654 Вызывает ValidateIndirectArgsBuffer(IndirectArgsBuffer, IndirectArgsOffset)
655 Вызывает ClearUnusedGraphResources(ComputeShader, Parameters, { IndirectArgsBuffer })
657 Возвращает GraphBuilder.AddPass( Forward<FRDGEventName>(PassName), Parameters, PassFlags, [Parameters, ComputeShader, IndirectArgsBuffer, IndirectArgsOffset, DispatchLateParamCallback = MoveTemp(DispatchLateParamCallback)](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { // Marks the indirect draw parameter as used by the pass manually, given it can't be bound directly by any of the shader,
			// meaning SetShaderParameters() won't be able to do it. IndirectArgsBuffer->MarkResourceAsUsed(); if (DispatchLateParamCallback) { DispatchLateParamCallback(); } FComputeShaderUtils::DispatchIndirect(RHICmdList, ComputeShader, *Parameters, IndirectArgsBuffer->GetIndirectRHICallBuffer(), IndirectArgsOffset); })
```

<a id="sym-1524680"></a>

## FComputeShaderUtils::AddPass::__anonee30a6b70302

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 662 · function

```
FComputeShaderUtils::AddPass::__anonee30a6b70302(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 662–672

```
661 Захват лямбды — [Parameters, ComputeShader, IndirectArgsBuffer, IndirectArgsOffset, DispatchLateParamCallback = MoveTemp(DispatchLateParamCallback)]
665 Вызывает IndirectArgsBuffer->MarkResourceAsUsed()
667 Если (DispatchLateParamCallback)
669   Вызывает DispatchLateParamCallback()
671 Вызывает FComputeShaderUtils::DispatchIndirect(RHICmdList, ComputeShader, *Parameters, IndirectArgsBuffer->GetIndirectRHICallBuffer(), IndirectArgsOffset)
```

<a id="sym-1524681"></a>

## FComputeShaderUtils::AddPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 676 · function

```
FRDGPassRef FComputeShaderUtils::AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,const TShaderRef<TShaderClass> & ComputeShader,typename TShaderClass::FParameters * Parameters,FRDGBufferRef IndirectArgsBuffer,uint32 IndirectArgsOffset,FRDGDispatchLateParamCallback && DispatchLateParamCallback=FRDGDispatchLateParamCallback ())
```

AST · строки 676–686

```
685 Возвращает AddPass(GraphBuilder, Forward<FRDGEventName>(PassName), ERDGPassFlags::Compute, ComputeShader, Parameters, IndirectArgsBuffer, IndirectArgsOffset, MoveTemp(DispatchLateParamCallback))
```

<a id="sym-1524682"></a>

## FComputeShaderUtils::AddIndirectArgsSetupCsPass1D

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 693 · prototype

```
FRDGBufferRef FComputeShaderUtils::AddIndirectArgsSetupCsPass1D(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGBuffer * InputCountBuffer,const TCHAR * OutputBufferName,uint32 Divisor,uint32 InputCountOffset=0U,uint32 Multiplier=1U)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520801)

Комментарий исходника

```
Create and set up an 1D indirect dispatch argument from some GPU-side integer in a buffer (InputCountBuffer).
	Sets up a group count as (InputCountBuffer[InputCountOffset] * Multiplier + Divisor - 1U) / Divisor;
 Commonly use Divisor <=> number of threads per group.
```

<a id="sym-1524683"></a>

## AddCopyTexturePass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 699 · prototype

```
void AddCopyTexturePass(FRDGBuilder & GraphBuilder,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520754)

Комментарий исходника

```
Adds a render graph pass to copy a region from one texture to another. Uses RHICopyTexture under the hood.
 Formats of the two textures must match. The output and output texture regions be within the respective extents.
```

<a id="sym-1524684"></a>

## AddCopyTexturePass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 711 · function

```
void AddCopyTexturePass(FRDGBuilder & GraphBuilder,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture,FIntPoint InputPosition=FIntPoint::ZeroValue,FIntPoint OutputPosition=FIntPoint::ZeroValue,FIntPoint Size=FIntPoint::ZeroValue)
```

AST · строки 711–729

```
719 Объявляет — FRHICopyTextureInfo CopyInfo;
720 Записывает в CopyInfo.SourcePosition.X значение InputPosition.X
721 Записывает в CopyInfo.SourcePosition.Y значение InputPosition.Y
722 Записывает в CopyInfo.DestPosition.X значение OutputPosition.X
723 Записывает в CopyInfo.DestPosition.Y значение OutputPosition.Y
724 Если (Size != FIntPoint::ZeroValue)
726   Записывает в CopyInfo.Size значение FIntVector(Size.X, Size.Y, 1)
728 Вызывает AddCopyTexturePass(GraphBuilder, InputTexture, OutputTexture, CopyInfo)
```

<a id="sym-1524685"></a>

## AddDrawTexturePass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 750 · prototype

```
void AddDrawTexturePass(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * ShaderMap,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture,const FRDGDrawTextureInfo & DrawInfo)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520756)

<a id="sym-1524686"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 758 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef BufferUAV,uint32 Value,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

Употребления имени в той же области · [строка 594](symbols-1521.md#sym-1520781)

Комментарий исходника

```
Adds a render graph pass to clear a texture or buffer UAV with a single typed value.
```

<a id="sym-1524687"></a>

## AddClearUAVFloatPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 760 · prototype

```
void AddClearUAVFloatPass(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef BufferUAV,float Value,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520762)

<a id="sym-1524688"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 762 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,float ClearValue,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520772)

<a id="sym-1524689"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 764 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,uint32 ClearValue,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520771)

<a id="sym-1524690"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 766 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FIntPoint & ClearValue,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520774)

<a id="sym-1524691"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 768 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FVector2D & ClearValue,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520775)

<a id="sym-1524692"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 770 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FVector & ClearValue,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520773)

<a id="sym-1524693"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 772 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FUintVector4 & ClearValues,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 594](symbols-1521.md#sym-1520781)

<a id="sym-1524694"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 774 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FVector4 & ClearValues,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 594](symbols-1521.md#sym-1520781)

<a id="sym-1524695"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 776 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const float (& ClearValues)[4],ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520769)

<a id="sym-1524696"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 778 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const uint32 (& ClearValues)[4],ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520768)

<a id="sym-1524697"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 780 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef TextureUAV,const FLinearColor & ClearColor,ERDGPassFlags ComputePassFlags=ERDGPassFlags::Compute)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520770)

<a id="sym-1524698"></a>

## AddClearUAVPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 783 · prototype

```
void AddClearUAVPass(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureUAVRef TextureUAV,const uint32 (& ClearValues)[4],FRDGBufferSRVRef RectMinMaxBufferSRV,uint32 NumRects)
```

Употребления имени в той же области · [строка 594](symbols-1521.md#sym-1520781)

Комментарий исходника

```
Clears parts of UAV specified by an array of screen rects. If no rects are specific, then it falls back to a standard UAV clear.
```

<a id="sym-1524699"></a>

## AddClearRenderTargetPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 786 · prototype

```
void AddClearRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520782)

Комментарий исходника

```
Adds a render graph pass to clear a render target to its clear value (single mip, single slice)
```

<a id="sym-1524700"></a>

## AddClearRenderTargetPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 789 · prototype

```
void AddClearRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,const FLinearColor & ClearColor)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520783)

Комментарий исходника

```
Adds a render graph pass to clear a render target (single mip, single slice). Uses render pass clear actions if the clear color matches the fast clear color.
```

<a id="sym-1524701"></a>

## AddClearRenderTargetPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 792 · prototype

```
void AddClearRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,const FLinearColor & ClearColor,FIntRect Viewport)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520784)

Комментарий исходника

```
Adds a render graph pass to clear a part of a render target (single mip, single slice). Draws a quad to the requested viewport.
```

<a id="sym-1524702"></a>

## FRDGTextureClearInfo::FRDGTextureClearInfo

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 796 · prototype

```
FRDGTextureClearInfo::FRDGTextureClearInfo()
```

Явное объявление · строки 796–796

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524703"></a>

## AddClearRenderTargetPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 814 · prototype

```
void AddClearRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,const FRDGTextureClearInfo & TextureClearInfo)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520785)

Комментарий исходника

```
Adds a render graph pass to clear a render target to its clear value.
```

<a id="sym-1524704"></a>

## AddClearDepthStencilPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 817 · prototype

```
void AddClearDepthStencilPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,bool bClearDepth,float Depth,bool bClearStencil,uint8 Stencil)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520788)

Комментарий исходника

```
Adds a render graph pass to clear a depth stencil target. Prefer to use clear actions if possible.
```

<a id="sym-1524705"></a>

## AddClearDepthStencilPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 826 · prototype

```
void AddClearDepthStencilPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,ERenderTargetLoadAction DepthLoadAction=ERenderTargetLoadAction::EClear,ERenderTargetLoadAction StencilLoadAction=ERenderTargetLoadAction::EClear)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520790)

Комментарий исходника

```
Adds a render graph pass to clear a depth stencil target to its optimized clear value using a raster pass.
```

<a id="sym-1524706"></a>

## AddClearStencilPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 833 · prototype

```
void AddClearStencilPass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520792)

Комментарий исходника

```
Adds a render graph pass to clear the stencil portion of a depth / stencil target to its fast clear value.
```

<a id="sym-1524707"></a>

## AddResummarizeHTilePass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 836 · prototype

```
void AddResummarizeHTilePass(FRDGBuilder & GraphBuilder,FRDGTextureRef DepthTexture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520794)

Комментарий исходника

```
Adds a render graph pass to resummarize the htile plane.
```

<a id="sym-1524708"></a>

## AddCopyBufferPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 839 · prototype

```
void AddCopyBufferPass(FRDGBuilder & GraphBuilder,FRDGBufferRef DstBuffer,uint64 DstOffset,FRDGBufferRef SrcBuffer,uint64 SrcOffset,uint64 NumBytes)
```

Комментарий исходника

```
Adds a render graph pass to copy SrcBuffer content into DstBuffer.
```

<a id="sym-1524709"></a>

## AddCopyBufferPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 841 · prototype

```
void AddCopyBufferPass(FRDGBuilder & GraphBuilder,FRDGBufferRef DstBuffer,FRDGBufferRef SrcBuffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520759)

<a id="sym-1524710"></a>

## AddEnqueueCopyPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 844 · prototype

```
void AddEnqueueCopyPass(FRDGBuilder & GraphBuilder,FRHIGPUTextureReadback * Readback,FRDGTextureRef SourceTexture,FResolveRect Rect=FResolveRect (),uint32 SourceSlice=0)
```

Комментарий исходника

```
Adds a pass to readback contents of an RDG texture.
```

<a id="sym-1524711"></a>

## AddEnqueueCopyPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 847 · prototype

```
void AddEnqueueCopyPass(FRDGBuilder & GraphBuilder,FRHIGPUBufferReadback * Readback,FRDGBufferRef SourceBuffer,uint32 NumBytes)
```

Комментарий исходника

```
Adds a pass to readback contents of an RDG buffer.
```

<a id="sym-1524712"></a>

## FRDGUploadData::FRDGUploadData

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 855 · prototype

```
FRDGUploadData::FRDGUploadData()
```

Явное объявление · строки 855–855

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1524713"></a>

## FRDGUploadData::FRDGUploadData

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 856 · function

```
FRDGUploadData::FRDGUploadData(FRDGBuilder & GraphBuilder,uint32 InCount)
```

AST · строки 856–859

```
857 Инициализирует — : TArrayView<InElementType, int32>(GraphBuilder.AllocPODArray<InElementType>(InCount), InCount)
858 Пустое тело функции.
```

<a id="sym-1524714"></a>

## FRDGUploadData::GetTotalSize

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 861 · function

```
int32 FRDGUploadData::GetTotalSize() const
```

AST · строки 861–861

```
861 Возвращает this->Num() * this->GetTypeSize()
```

<a id="sym-1524715"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 865 · prototype

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 BytesPerElement,uint32 NumElements,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520802)

Комментарий исходника

```
Creates a structured buffer with initial data by creating an upload pass.
```

<a id="sym-1524716"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 878 · prototype

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 BytesPerElement,FRDGBufferNumElementsCallback && NumElementsCallback,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520803)

Комментарий исходника

```
A variant where NumElements, InitialData, and InitialDataSize are supplied through callbacks. This allows creating a buffer with
 information unknown at creation time. Though, data must be ready before the most recent RDG pass that references the buffer
 is executed.
```

<a id="sym-1524717"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 890 · function

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,const TArray<ElementType,AllocatorType> & InitialData,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

AST · строки 890–902

```
896 Объявляет — static const ElementType DummyElement = ElementType();
897 Если (InitialData.Num() == 0)
899   Возвращает CreateStructuredBuffer(GraphBuilder, Name, InitialData.GetTypeSize(), 1, &DummyElement, InitialData.GetTypeSize(), ERDGInitialDataFlags::NoCopy)
901 Возвращает CreateStructuredBuffer(GraphBuilder, Name, InitialData.GetTypeSize(), InitialData.Num(), InitialData.GetData(), InitialData.Num() * InitialData.GetTypeSize(), InitialDataFlags)
```

<a id="sym-1524718"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 908 · function

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,TArray<ElementType,AllocatorType> && InitialData)
```

AST · строки 908–922

```
913 Объявляет — static const ElementType DummyElement = ElementType();
914 Если (InitialData.Num() == 0)
916   Возвращает CreateStructuredBuffer(GraphBuilder, Name, InitialData.GetTypeSize(), 1, &DummyElement, InitialData.GetTypeSize(), ERDGInitialDataFlags::NoCopy)
920 Объявляет — TArray<ElementType, AllocatorType>& UploadData = *GraphBuilder.AllocObject<TArray<ElementType, AllocatorType> >(MoveTemp(InitialData));
921 Возвращает CreateStructuredBuffer(GraphBuilder, Name, UploadData.GetTypeSize(), UploadData.Num(), UploadData.GetData(), UploadData.Num() * UploadData.GetTypeSize(), ERDGInitialDataFlags::NoCopy)
```

<a id="sym-1524719"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 928 · function

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,TConstArrayView<ElementType> InitialData,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

AST · строки 928–940

```
934 Объявляет — static const ElementType DummyElement = ElementType();
935 Если (InitialData.Num() == 0)
937   Возвращает CreateStructuredBuffer(GraphBuilder, Name, InitialData.GetTypeSize(), 1, &DummyElement, InitialData.GetTypeSize(), ERDGInitialDataFlags::NoCopy)
939 Возвращает CreateStructuredBuffer(GraphBuilder, Name, InitialData.GetTypeSize(), InitialData.Num(), InitialData.GetData(), InitialData.Num() * InitialData.GetTypeSize(), InitialDataFlags)
```

<a id="sym-1524720"></a>

## CreateStructuredBuffer_Impl

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 947 · function

```
FRDGBufferRef CreateStructuredBuffer_Impl(FRDGBuilder & GraphBuilder,const TCHAR * Name,TRDGBufferArrayCallback<ArrayType> && ArrayCallback)
```

AST · строки 947–956

```
952 Возвращает CreateStructuredBuffer(GraphBuilder, Name, sizeof(typename std::remove_reference_t<ArrayType>::ElementType), /*NumElementsCallback = */[ArrayCallback]() { return ArrayCallback().Num(); }, /*InitialDataCallback = */[ArrayCallback]() { return ArrayCallback().GetData(); }, /*InitialDataSizeCallback = */[ArrayCallback]() { return ArrayCallback().Num() * ArrayCallback().GetTypeSize(); })
```

<a id="sym-1524721"></a>

## CreateStructuredBuffer_Impl::__anonee30a6b70402

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 953 · function

```
CreateStructuredBuffer_Impl::__anonee30a6b70402()
```

Лямбда AST · строки 953–953

```
953 Захват лямбды — [ArrayCallback]
953 Возвращает ArrayCallback().Num()
```

<a id="sym-1524722"></a>

## CreateStructuredBuffer_Impl::__anonee30a6b70502

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 954 · function

```
CreateStructuredBuffer_Impl::__anonee30a6b70502()
```

Лямбда AST · строки 954–954

```
954 Захват лямбды — [ArrayCallback]
954 Возвращает ArrayCallback().GetData()
```

<a id="sym-1524723"></a>

## CreateStructuredBuffer_Impl::__anonee30a6b70602

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 955 · function

```
CreateStructuredBuffer_Impl::__anonee30a6b70602()
```

Лямбда AST · строки 955–955

```
955 Захват лямбды — [ArrayCallback]
955 Возвращает ArrayCallback().Num() * ArrayCallback().GetTypeSize()
```

<a id="sym-1524724"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 963 · function

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,GetArrayRefCallback && ArrayCallback)
```

AST · строки 963–969

```
968 Возвращает CreateStructuredBuffer_Impl<Type>(GraphBuilder, Name, MoveTemp(ArrayCallback))
```

<a id="sym-1524725"></a>

## CreateStructuredBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 972 · function

```
FRDGBufferRef CreateStructuredBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,const FRDGUploadData<ElementType> & InitialData)
```

AST · строки 972–983

```
977 Объявляет — static const ElementType DummyElement = ElementType();
978 Если (InitialData.Num() == 0)
980   Возвращает CreateStructuredBuffer(GraphBuilder, Name, InitialData.GetTypeSize(), 1, &DummyElement, InitialData.GetTypeSize(), ERDGInitialDataFlags::NoCopy)
982 Возвращает CreateStructuredBuffer(GraphBuilder, Name, InitialData.GetTypeSize(), InitialData.Num(), InitialData.GetData(), InitialData.GetTotalSize(), ERDGInitialDataFlags::NoCopy)
```

<a id="sym-1524726"></a>

## CreateByteAddressBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 986 · prototype

```
FRDGBufferRef CreateByteAddressBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 NumBytes,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520804)

Комментарий исходника

```
Creates a byte address buffer with initial data by creating an upload pass.
```

<a id="sym-1524727"></a>

## CreateByteAddressBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 998 · prototype

```
FRDGBufferRef CreateByteAddressBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,FRDGBufferNumElementsCallback && NumElementsCallback,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520805)

Комментарий исходника

```
A variant where NumElements, InitialData, and InitialDataSize are supplied through callbacks. This allows creating a buffer with
 information unknown at creation time. Though, data must be ready before the most recent RDG pass that references the buffer
 is executed. For byte address buffers, NumElements must be Size / 4.
```

<a id="sym-1524728"></a>

## CreateByteAddressBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1009 · function

```
FRDGBufferRef CreateByteAddressBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,TArray<ElementType,AllocatorType> && InitialData)
```

AST · строки 1009–1023

```
1014 Объявляет — static const uint32 DummyElement = 0;
1015 Если (InitialData.Num() == 0)
1017   Возвращает CreateByteAddressBuffer(GraphBuilder, Name, 4, &DummyElement, 4, ERDGInitialDataFlags::NoCopy)
1021 Объявляет — TArray<ElementType, AllocatorType>& UploadData = *GraphBuilder.AllocObject<TArray<ElementType, AllocatorType> >(MoveTemp(InitialData));
1022 Возвращает CreateByteAddressBuffer(GraphBuilder, Name, UploadData.Num() * UploadData.GetTypeSize(), UploadData.GetData(), UploadData.Num() * UploadData.GetTypeSize(), ERDGInitialDataFlags::NoCopy)
```

<a id="sym-1524729"></a>

## CreateByteAddressBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1029 · function

```
FRDGBufferRef CreateByteAddressBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,TConstArrayView<ElementType> InitialData,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

AST · строки 1029–1041

```
1035 Объявляет — static const ElementType DummyElement = ElementType();
1036 Если (InitialData.Num() == 0)
1038   Возвращает CreateByteAddressBuffer(GraphBuilder, Name, InitialData.GetTypeSize(), &DummyElement, InitialData.GetTypeSize(), ERDGInitialDataFlags::NoCopy)
1040 Возвращает CreateByteAddressBuffer(GraphBuilder, Name, InitialData.Num() * InitialData.GetTypeSize(), InitialData.GetData(), InitialData.Num() * InitialData.GetTypeSize(), InitialDataFlags)
```

<a id="sym-1524730"></a>

## CreateByteAddressBuffer_Impl

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1048 · function

```
FRDGBufferRef CreateByteAddressBuffer_Impl(FRDGBuilder & GraphBuilder,const TCHAR * Name,TRDGBufferArrayCallback<ArrayType> && ArrayCallback)
```

AST · строки 1048–1057

```
1053 Возвращает CreateByteAddressBuffer(GraphBuilder, Name, /*NumElementsCallback = */[ArrayCallback]() { const auto& Array = ArrayCallback(); return Array.Num() * Array.GetTypeSize() / 4; }, /*InitialDataCallback = */[ArrayCallback]() { return ArrayCallback().GetData(); }, /*InitialDataSizeCallback = */[ArrayCallback]() { const auto& Array = ArrayCallback(); return Array.Num() * Array.GetTypeSize(); })
```

<a id="sym-1524731"></a>

## CreateByteAddressBuffer_Impl::__anonee30a6b70702

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1054 · function

```
CreateByteAddressBuffer_Impl::__anonee30a6b70702()
```

Лямбда AST · строки 1054–1054

```
1054 Захват лямбды — [ArrayCallback]
1054 Объявляет — const auto& Array = ArrayCallback();
1054 Возвращает Array.Num() * Array.GetTypeSize() / 4
```

<a id="sym-1524732"></a>

## CreateByteAddressBuffer_Impl::__anonee30a6b70802

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1055 · function

```
CreateByteAddressBuffer_Impl::__anonee30a6b70802()
```

Лямбда AST · строки 1055–1055

```
1055 Захват лямбды — [ArrayCallback]
1055 Возвращает ArrayCallback().GetData()
```

<a id="sym-1524733"></a>

## CreateByteAddressBuffer_Impl::__anonee30a6b70902

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1056 · function

```
CreateByteAddressBuffer_Impl::__anonee30a6b70902()
```

Лямбда AST · строки 1056–1056

```
1056 Захват лямбды — [ArrayCallback]
1056 Объявляет — const auto& Array = ArrayCallback();
1056 Возвращает Array.Num() * Array.GetTypeSize()
```

<a id="sym-1524734"></a>

## CreateByteAddressBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1064 · function

```
FRDGBufferRef CreateByteAddressBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,GetArrayRefCallback && ArrayCallback)
```

AST · строки 1064–1070

```
1069 Возвращает CreateByteAddressBuffer_Impl<Type>(GraphBuilder, Name, MoveTemp(ArrayCallback))
```

<a id="sym-1524735"></a>

## CreateByteAddressBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1073 · function

```
FRDGBufferRef CreateByteAddressBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,const FRDGUploadData<ElementType> & InitialData)
```

AST · строки 1073–1084

```
1078 Объявляет — static const uint32 DummyElement = 0;
1079 Если (InitialData.Num() == 0)
1081   Возвращает CreateByteAddressBuffer(GraphBuilder, Name, 4, &DummyElement, 4, ERDGInitialDataFlags::NoCopy)
1083 Возвращает CreateByteAddressBuffer(GraphBuilder, Name, InitialData.Num() * InitialData.GetTypeSize(), InitialData.GetData(), InitialData.GetTotalSize(), ERDGInitialDataFlags::NoCopy)
```

<a id="sym-1524736"></a>

## CreateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1086 · prototype

```
FRDGBufferRef CreateUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 BytesPerElement,uint32 NumElements,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520806)

<a id="sym-1524737"></a>

## CreateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1096 · function

```
FRDGBufferRef CreateUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,uint32 BytesPerElement,uint32 NumElements,const FRDGUploadData<ElementType> & InitialData)
```

AST · строки 1096–1104

```
1103 Возвращает CreateUploadBuffer(GraphBuilder, Name, BytesPerElement, NumElements, InitialData.GetData(), InitialData.GetTotalSize(), ERDGInitialDataFlags::NoCopy)
```

<a id="sym-1524738"></a>

## CreateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1107 · function

```
FRDGBufferRef CreateUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,const FRDGUploadData<ElementType> & InitialData)
```

AST · строки 1107–1113

```
1112 Возвращает CreateUploadBuffer(GraphBuilder, Name, sizeof(ElementType), InitialData.Num(), InitialData)
```

<a id="sym-1524739"></a>

## CreateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1116 · function

```
FRDGBufferRef CreateUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,TConstArrayView<ElementType> InitialData,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

AST · строки 1116–1128

```
1122 Объявляет — static const uint32 DummyElement = 0;
1123 Если (InitialData.Num() == 0)
1125   Возвращает CreateUploadBuffer(GraphBuilder, Name, 4, 1, &DummyElement, 4, ERDGInitialDataFlags::NoCopy)
1127 Возвращает CreateUploadBuffer(GraphBuilder, Name, sizeof(ElementType), InitialData.Num(), InitialData.GetData(), sizeof(ElementType) * InitialData.Num(), InitialDataFlags)
```

<a id="sym-1524740"></a>

## CreateStructuredUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1135 · function

```
FRDGBufferRef CreateStructuredUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,const TArray<ElementType,AllocatorType> & InitialData,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

AST · строки 1135–1144

```
1141 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredUploadDesc(sizeof(ElementType), InitialData.Num()), Name);
1142 Вызывает GraphBuilder.QueueBufferUpload(Buffer, TConstArrayView<ElementType>(InitialData), InitialDataFlags)
1143 Возвращает Buffer
```

<a id="sym-1524741"></a>

## CreateByteAddressUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1151 · function

```
FRDGBufferRef CreateByteAddressUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,const TArray<ElementType,AllocatorType> & InitialData,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

AST · строки 1151–1160

```
1157 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressUploadDesc(sizeof(ElementType) * InitialData.Num()), Name);
1158 Вызывает GraphBuilder.QueueBufferUpload(Buffer, TConstArrayView<ElementType>(InitialData), InitialDataFlags)
1159 Возвращает Buffer
```

<a id="sym-1524742"></a>

## CreateByteAddressUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1166 · function

```
FRDGBufferRef CreateByteAddressUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,FRDGBufferNumElementsCallback && NumElementsCallback,FRDGBufferInitialDataCallback && InitialDataCallback,FRDGBufferInitialDataSizeCallback && InitialDataSizeCallback)
```

AST · строки 1166–1176

```
1173 Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressUploadDesc(4), Name, MoveTemp(NumElementsCallback));
1174 Вызывает GraphBuilder.QueueBufferUpload(Buffer, MoveTemp(InitialDataCallback), MoveTemp(InitialDataSizeCallback))
1175 Возвращает Buffer
```

<a id="sym-1524743"></a>

## CreateByteAddressUploadBuffer_Impl

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1183 · function

```
FRDGBufferRef CreateByteAddressUploadBuffer_Impl(FRDGBuilder & GraphBuilder,const TCHAR * Name,TRDGBufferArrayCallback<ArrayType> && ArrayCallback)
```

AST · строки 1183–1192

```
1188 Возвращает CreateByteAddressUploadBuffer(GraphBuilder, Name, /*NumElementsCallback = */[ArrayCallback]() { const auto& Array = ArrayCallback(); return Array.Num() * Array.GetTypeSize() / 4; }, /*InitialDataCallback = */[ArrayCallback]() { return ArrayCallback().GetData(); }, /*InitialDataSizeCallback = */[ArrayCallback]() { const auto& Array = ArrayCallback(); return Array.Num() * Array.GetTypeSize(); })
```

<a id="sym-1524744"></a>

## CreateByteAddressUploadBuffer_Impl::__anonee30a6b70a02

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1189 · function

```
CreateByteAddressUploadBuffer_Impl::__anonee30a6b70a02()
```

Лямбда AST · строки 1189–1189

```
1189 Захват лямбды — [ArrayCallback]
1189 Объявляет — const auto& Array = ArrayCallback();
1189 Возвращает Array.Num() * Array.GetTypeSize() / 4
```

<a id="sym-1524745"></a>

## CreateByteAddressUploadBuffer_Impl::__anonee30a6b70b02

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1190 · function

```
CreateByteAddressUploadBuffer_Impl::__anonee30a6b70b02()
```

Лямбда AST · строки 1190–1190

```
1190 Захват лямбды — [ArrayCallback]
1190 Возвращает ArrayCallback().GetData()
```

<a id="sym-1524746"></a>

## CreateByteAddressUploadBuffer_Impl::__anonee30a6b70c02

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1191 · function

```
CreateByteAddressUploadBuffer_Impl::__anonee30a6b70c02()
```

Лямбда AST · строки 1191–1191

```
1191 Захват лямбды — [ArrayCallback]
1191 Объявляет — const auto& Array = ArrayCallback();
1191 Возвращает Array.Num() * Array.GetTypeSize()
```

<a id="sym-1524747"></a>

## CreateByteAddressUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1199 · function

```
FRDGBufferRef CreateByteAddressUploadBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,GetArrayRefCallback && ArrayCallback)
```

AST · строки 1199–1205

```
1204 Возвращает CreateByteAddressUploadBuffer_Impl<Type>(GraphBuilder, Name, MoveTemp(ArrayCallback))
```

<a id="sym-1524748"></a>

## CreateVertexBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1208 · prototype

```
FRDGBufferRef CreateVertexBuffer(FRDGBuilder & GraphBuilder,const TCHAR * Name,const FRDGBufferDesc & Desc,const void * InitialData,uint64 InitialDataSize,ERDGInitialDataFlags InitialDataFlags=ERDGInitialDataFlags::None)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520807)

Комментарий исходника

```
Creates a vertex buffer with initial data by creating an upload pass.
```

<a id="sym-1524749"></a>

## AddPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1218 · function

```
void AddPass(FRDGBuilder & GraphBuilder,FRDGEventName && Name,ExecuteLambdaType && ExecuteLambda)
```

AST · строки 1218–1221

```
1220 Вызывает GraphBuilder.AddPass(MoveTemp(Name), ERDGPassFlags::None, MoveTemp(ExecuteLambda))
```

<a id="sym-1524750"></a>

## AddPassIfDebug

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1224 · function

```
void AddPassIfDebug(FRDGBuilder & GraphBuilder,FRDGEventName && Name,ExecuteLambdaType && ExecuteLambda)
```

AST · строки 1224–1229

```
1226 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1227   Вызывает AddPass(GraphBuilder, MoveTemp(Name), MoveTemp(ExecuteLambda))
```

<a id="sym-1524751"></a>

## AddDispatchToRHIThreadPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1231 · function

```
void AddDispatchToRHIThreadPass(FRDGBuilder & GraphBuilder)
```

Передаёт управление GraphBuilder.AddDispatchHint без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1231–1234

```
1233 Вызывает GraphBuilder.AddDispatchHint()
```

<a id="sym-1524752"></a>

## RDG_TEXTURE_ACCESS

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1237 · function

```
FReadbackTextureParameters, RDG_TEXTURE_ACCESS(Texture,ERHIAccess::CopySrc)
```

Границы Ctags · строки 1237–1246

```
1243 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FReadbackTextureParameters>();
1244 Записывает в PassParameters->Texture значение Texture
1245 Вызывает GraphBuilder.AddPass(MoveTemp(Name), PassParameters, ERDGPassFlags::Readback, MoveTemp(ExecuteLambda))
```

<a id="sym-1524753"></a>

## RDG_BUFFER_ACCESS

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1249 · function

```
FReadbackBufferParameters, RDG_BUFFER_ACCESS(Buffer,ERHIAccess::CopySrc)
```

Границы Ctags · строки 1249–1258

```
1255 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FReadbackBufferParameters>();
1256 Записывает в PassParameters->Buffer значение Buffer
1257 Вызывает GraphBuilder.AddPass(MoveTemp(Name), PassParameters, ERDGPassFlags::Readback, MoveTemp(ExecuteLambda))
```

<a id="sym-1524754"></a>

## FRDGExternalAccessQueue::FRDGExternalAccessQueue

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1264 · prototype

```
FRDGExternalAccessQueue::FRDGExternalAccessQueue()
```

Явное объявление · строки 1264–1264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524755"></a>

## FRDGExternalAccessQueue::~FRDGExternalAccessQueue

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1266 · function

```
FRDGExternalAccessQueue::~FRDGExternalAccessQueue()
```

AST · строки 1266–1269

```
1268 Вызывает checkf(IsEmpty(), TEXT("Submit must be called before destruction."))
```

<a id="sym-1524756"></a>

## FRDGExternalAccessQueue::Reserve

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1271 · function

```
void FRDGExternalAccessQueue::Reserve(uint32 ResourceCount)
```

Передаёт управление Resources.Reserve с аргументами ResourceCount. Сам вызов записан как отдельная инструкция.

AST · строки 1271–1274

```
1273 Вызывает Resources.Reserve(ResourceCount)
```

<a id="sym-1524757"></a>

## FRDGExternalAccessQueue::Add

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1276 · function

```
void FRDGExternalAccessQueue::Add(FRDGViewableResource * Resource,ERHIAccess Access=ERHIAccess::SRVMask,ERHIPipeline Pipelines=ERHIPipeline::Graphics)
```

AST · строки 1276–1285

```
1278 Если (!Resource)
1280   Завершает вызов без значения
1283 Вызывает Validate(Resource, Access, Pipelines)
1284 Вызывает Resources.Emplace(Resource, Access, Pipelines)
```

<a id="sym-1524758"></a>

## FRDGExternalAccessQueue::AddUnique

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1287 · function

```
void FRDGExternalAccessQueue::AddUnique(FRDGViewableResource * Resource,ERHIAccess Access=ERHIAccess::SRVMask,ERHIPipeline Pipelines=ERHIPipeline::Graphics)
```

AST · строки 1287–1302

```
1289 Если (!Resource)
1291   Завершает вызов без значения
1294 Вызывает Validate(Resource, Access, Pipelines)
1296 Если (Contains(Resource))
1298   Завершает вызов без значения
1301 Вызывает Resources.Emplace(Resource, Access, Pipelines)
```

<a id="sym-1524759"></a>

## FRDGExternalAccessQueue::Submit

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1304 · prototype

```
void FRDGExternalAccessQueue::Submit(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520808)

<a id="sym-1524760"></a>

## FRDGExternalAccessQueue::Contains

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1306 · function

```
bool FRDGExternalAccessQueue::Contains(FRDGViewableResource * Resource)
```

AST · строки 1306–1309

```
1308 Возвращает Resources.ContainsByPredicate([&](const FResource& InResource) { return InResource.Resource == Resource; })
```

<a id="sym-1524761"></a>

## FRDGExternalAccessQueue::Contains::__anonee30a6b70d02

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1308 · function

```
FRDGExternalAccessQueue::Contains::__anonee30a6b70d02(const FResource& InResource)
```

Лямбда AST · строки 1308–1308

```
1308 Захват лямбды — [&]
1308 Возвращает InResource.Resource == Resource
```

<a id="sym-1524762"></a>

## FRDGExternalAccessQueue::IsEmpty

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1311 · function

```
bool FRDGExternalAccessQueue::IsEmpty() const
```

Возвращает результат Resources.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1311–1314

```
1313 Возвращает Resources.IsEmpty()
```

<a id="sym-1524763"></a>

## FRDGExternalAccessQueue::Validate

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1317 · function

```
void FRDGExternalAccessQueue::Validate(FRDGViewableResource * Resource,ERHIAccess Access,ERHIPipeline Pipelines)
```

AST · строки 1317–1321

```
1319 Вызывает checkf(IsValidAccess(Access) && Access != ERHIAccess::Unknown, TEXT("Attempted to finalize texture %s with an invalid access %s."), Resource->Name, *GetRHIAccessName(Access))
1320 Вызывает check(Pipelines != ERHIPipeline::None)
```

<a id="sym-1524764"></a>

## FRDGExternalAccessQueue::FResource::FResource

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1325 · prototype

```
FRDGExternalAccessQueue::FResource::FResource()
```

Явное объявление · строки 1325–1325

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524765"></a>

## FRDGExternalAccessQueue::FResource::FResource

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1327 · function

```
FRDGExternalAccessQueue::FResource::FResource(FRDGViewableResource * InResource,ERHIAccess InAccess,ERHIPipeline InPipelines)
```

AST · строки 1327–1331

```
1328 Инициализирует — : Resource(InResource) , Access(InAccess) , Pipelines(InPipelines)
1331 Пустое тело функции.
```

<a id="sym-1524766"></a>

## ConvertToExternalAccessTexture

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1341 · function

```
const TRefCountPtr<IPooledRenderTarget> & ConvertToExternalAccessTexture(FRDGBuilder & GraphBuilder,FRDGTexture * Texture,ERHIAccess Access=ERHIAccess::SRVMask,ERHIPipeline Pipelines=ERHIPipeline::Graphics)
```

Границы Ctags · строки 1341–1350

```
1347 Объявляет — const TRefCountPtr<IPooledRenderTarget>& PooledTexture = GraphBuilder.ConvertToExternalTexture(Texture);
1348 Вызывает GraphBuilder.UseExternalAccessMode(Texture, Access, Pipelines)
1349 Возвращает PooledTexture
```

<a id="sym-1524767"></a>

## ConvertToExternalAccessBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1352 · function

```
const TRefCountPtr<FRDGPooledBuffer> & ConvertToExternalAccessBuffer(FRDGBuilder & GraphBuilder,FRDGBuffer * Buffer,ERHIAccess Access=ERHIAccess::SRVMask,ERHIPipeline Pipelines=ERHIPipeline::Graphics)
```

Границы Ctags · строки 1352–1361

```
1358 Объявляет — const TRefCountPtr<FRDGPooledBuffer>& PooledBuffer = GraphBuilder.ConvertToExternalBuffer(Buffer);
1359 Вызывает GraphBuilder.UseExternalAccessMode(Buffer, Access, Pipelines)
1360 Возвращает PooledBuffer
```

<a id="sym-1524768"></a>

## ConvertToExternalAccessTexture

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1363 · function

```
const TRefCountPtr<IPooledRenderTarget> & ConvertToExternalAccessTexture(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,FRDGTexture * Texture,ERHIAccess Access=ERHIAccess::SRVMask,ERHIPipeline Pipelines=ERHIPipeline::Graphics)
```

Границы Ctags · строки 1363–1372

```
1370 Вызывает ExternalAccessQueue.Add(Texture, Access, Pipelines)
1371 Возвращает GraphBuilder.ConvertToExternalTexture(Texture)
```

<a id="sym-1524769"></a>

## ConvertToExternalAccessBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1374 · function

```
const TRefCountPtr<FRDGPooledBuffer> & ConvertToExternalAccessBuffer(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,FRDGBuffer * Buffer,ERHIAccess Access=ERHIAccess::SRVMask,ERHIPipeline Pipelines=ERHIPipeline::Graphics)
```

Границы Ctags · строки 1374–1383

```
1381 Вызывает ExternalAccessQueue.Add(Buffer, Access, Pipelines)
1382 Возвращает GraphBuilder.ConvertToExternalBuffer(Buffer)
```

<a id="sym-1524770"></a>

## AllocatePooledBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1386 · prototype

```
bool AllocatePooledBuffer(const FRDGBufferDesc & Desc,TRefCountPtr<FRDGPooledBuffer> & Out,const TCHAR * Name,ERDGPooledBufferAlignment Alignment=ERDGPooledBufferAlignment::Page)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520809)

Комментарий исходника

```
Allocates an RDG pooled buffer instance. Attempts to reuse allocation if Out has a value. Returns true a new instance was allocated, or false if the existing allocation was reused.
```

<a id="sym-1524771"></a>

## AllocatePooledBuffer

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1392 · prototype

```
TRefCountPtr<FRDGPooledBuffer> AllocatePooledBuffer(const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGPooledBufferAlignment Alignment=ERDGPooledBufferAlignment::Page)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520810)

<a id="sym-1524772"></a>

## AllocatePooledBufferCurrentLLMTag

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1399 · prototype

```
TRefCountPtr<FRDGPooledBuffer> AllocatePooledBufferCurrentLLMTag(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGPooledBufferAlignment Alignment=ERDGPooledBufferAlignment::Page)
```

[Разбор связанной реализации](symbols-1525.md#sym-1524773)

<a id="sym-1524773"></a>

## AllocatePooledBufferCurrentLLMTag

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1405 · function

```
TRefCountPtr<FRDGPooledBuffer> AllocatePooledBufferCurrentLLMTag(FRHICommandListBase & RHICmdList,const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGPooledBufferAlignment Alignment=ERDGPooledBufferAlignment::Page)
```

Возвращает результат AllocatePooledBuffer с аргументами Desc, Name, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1405–1412

```
1411 Возвращает AllocatePooledBuffer(Desc, Name, Alignment)
```

<a id="sym-1524774"></a>

## AllocatePooledTexture

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1415 · prototype

```
bool AllocatePooledTexture(const FRDGTextureDesc & Desc,TRefCountPtr<IPooledRenderTarget> & Out,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520811)

<a id="sym-1524775"></a>

## AllocatePooledTexture

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1420 · prototype

```
TRefCountPtr<IPooledRenderTarget> AllocatePooledTexture(const FRDGTextureDesc & Desc,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520812)

<a id="sym-1524776"></a>

## AddBarrierPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1439 · prototype

```
void AddBarrierPass(FRDGBuilder & GraphBuilder,ERDGPassFlags PassFlags,FRDGTextureAccessArray Textures,FRDGBufferAccessArray Buffers)
```

Комментарий исходника

```
Inserts a pass that transitions the resources into the requested state early. This can be used to move barriers to occur earlier in the graph.
This works if the state matches the state in a later pass. For example:

Prepare(A)
Prepare(B)
AddBarrierPass(A, B) <- Barriers are flushed here.
Dispatch(A)
Dispatch(B)

On platforms without split barriers, the barriers would otherwise be interleaved:

Prepare(A)
Prepare(B)
Dispatch(A) <- Wait for A
Dispatch(B) <- Wait for B
```

<a id="sym-1524777"></a>

## AddBarrierPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1441 · function

```
void AddBarrierPass(FRDGBuilder & GraphBuilder,ERDGPassFlags PassFlags,FRDGBufferAccessArray Buffers)
```

AST · строки 1441–1444

```
1443 Вызывает AddBarrierPass(GraphBuilder, PassFlags, {}, MoveTemp(Buffers))
```

<a id="sym-1524778"></a>

## AddBarrierPass

Source/Runtime/RenderCore/Public/RenderGraphUtils.h, строка 1446 · function

```
void AddBarrierPass(FRDGBuilder & GraphBuilder,ERDGPassFlags PassFlags,FRDGTextureAccessArray Textures)
```

AST · строки 1446–1449

```
1448 Вызывает AddBarrierPass(GraphBuilder, PassFlags, MoveTemp(Textures), {})
```

<a id="sym-1524779"></a>

## FRDGUserValidation::FRDGUserValidation

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 43 · prototype

```
FRDGUserValidation::FRDGUserValidation(FRDGAllocator & Allocator)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520821)

<a id="sym-1524780"></a>

## FRDGUserValidation::FRDGUserValidation

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 44 · prototype

```
FRDGUserValidation::FRDGUserValidation(const FRDGUserValidation &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1524781"></a>

## FRDGUserValidation::~FRDGUserValidation

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 45 · prototype

```
FRDGUserValidation::~FRDGUserValidation()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520822)

<a id="sym-1524782"></a>

## FRDGUserValidation::ValidateCreateTexture

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 48 · prototype

```
void FRDGUserValidation::ValidateCreateTexture(const FRDGTextureDesc & Desc,const TCHAR * Name,ERDGTextureFlags Flags)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520837)

Комментарий исходника

```
Tracks and validates inputs into resource creation functions.
```

<a id="sym-1524783"></a>

## FRDGUserValidation::ValidateCreateBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 49 · prototype

```
void FRDGUserValidation::ValidateCreateBuffer(const FRDGBufferDesc & Desc,const TCHAR * Name,ERDGBufferFlags Flags)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520838)

<a id="sym-1524784"></a>

## FRDGUserValidation::ValidateCreateSRV

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 50 · prototype

```
void FRDGUserValidation::ValidateCreateSRV(const FRDGTextureSRVDesc & Desc)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520839)

<a id="sym-1524785"></a>

## FRDGUserValidation::ValidateCreateSRV

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 51 · prototype

```
void FRDGUserValidation::ValidateCreateSRV(const FRDGBufferSRVDesc & Desc)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520840)

<a id="sym-1524786"></a>

## FRDGUserValidation::ValidateCreateUAV

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 52 · prototype

```
void FRDGUserValidation::ValidateCreateUAV(const FRDGTextureUAVDesc & Desc)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520841)

<a id="sym-1524787"></a>

## FRDGUserValidation::ValidateCreateUAV

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 53 · prototype

```
void FRDGUserValidation::ValidateCreateUAV(const FRDGBufferUAVDesc & Desc)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520842)

<a id="sym-1524788"></a>

## FRDGUserValidation::ValidateCreateUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 54 · prototype

```
void FRDGUserValidation::ValidateCreateUniformBuffer(const void * ParameterStruct,const FShaderParametersMetadata * Metadata)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520843)

<a id="sym-1524789"></a>

## FRDGUserValidation::ValidateCreateTexture

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 57 · prototype

```
void FRDGUserValidation::ValidateCreateTexture(FRDGTextureRef Texture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520826)

Комментарий исходника

```
Tracks and validates the creation of a new externally created / registered resource instances.
```

<a id="sym-1524790"></a>

## FRDGUserValidation::ValidateCreateBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 58 · prototype

```
void FRDGUserValidation::ValidateCreateBuffer(FRDGBufferRef Buffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520827)

<a id="sym-1524791"></a>

## FRDGUserValidation::ValidateCreateSRV

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 59 · prototype

```
void FRDGUserValidation::ValidateCreateSRV(FRDGTextureSRVRef SRV)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520828)

<a id="sym-1524792"></a>

## FRDGUserValidation::ValidateCreateSRV

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 60 · prototype

```
void FRDGUserValidation::ValidateCreateSRV(FRDGBufferSRVRef SRV)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520829)

<a id="sym-1524793"></a>

## FRDGUserValidation::ValidateCreateUAV

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 61 · prototype

```
void FRDGUserValidation::ValidateCreateUAV(FRDGTextureUAVRef UAV)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520830)

<a id="sym-1524794"></a>

## FRDGUserValidation::ValidateCreateUAV

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 62 · prototype

```
void FRDGUserValidation::ValidateCreateUAV(FRDGBufferUAVRef UAV)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520831)

<a id="sym-1524795"></a>

## FRDGUserValidation::ValidateCreateUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 63 · prototype

```
void FRDGUserValidation::ValidateCreateUniformBuffer(FRDGUniformBufferRef UniformBuffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520832)

<a id="sym-1524796"></a>

## FRDGUserValidation::ValidateRegisterExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 65 · prototype

```
void FRDGUserValidation::ValidateRegisterExternalTexture(const TRefCountPtr<IPooledRenderTarget> & ExternalPooledTexture,const TCHAR * Name,ERDGTextureFlags Flags)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520833)

<a id="sym-1524797"></a>

## FRDGUserValidation::ValidateRegisterExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 70 · prototype

```
void FRDGUserValidation::ValidateRegisterExternalBuffer(const TRefCountPtr<FRDGPooledBuffer> & ExternalPooledBuffer,const TCHAR * Name,ERDGBufferFlags Flags)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520834)

<a id="sym-1524798"></a>

## FRDGUserValidation::ValidateRegisterExternalTexture

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 75 · prototype

```
void FRDGUserValidation::ValidateRegisterExternalTexture(FRDGTextureRef Texture)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520835)

<a id="sym-1524799"></a>

## FRDGUserValidation::ValidateRegisterExternalBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 76 · prototype

```
void FRDGUserValidation::ValidateRegisterExternalBuffer(FRDGBufferRef Buffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520836)

<a id="sym-1524800"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 78 · prototype

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const void * InitialData,uint64 InitialDataSize)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520844)

<a id="sym-1524801"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 79 · prototype

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const void * InitialData,uint64 InitialDataSize,const FRDGBufferInitialDataFreeCallback & InitialDataFreeCallback)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520845)

<a id="sym-1524802"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 80 · prototype

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const FRDGBufferInitialDataFillCallback & InitialDataFillCallback)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520846)

<a id="sym-1524803"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 81 · prototype

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const FRDGBufferInitialDataCallback & InitialDataCallback,const FRDGBufferInitialDataSizeCallback & InitialDataSizeCallback)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520847)

<a id="sym-1524804"></a>

## FRDGUserValidation::ValidateUploadBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 82 · prototype

```
void FRDGUserValidation::ValidateUploadBuffer(FRDGBufferRef Buffer,const FRDGBufferInitialDataCallback & InitialDataCallback,const FRDGBufferInitialDataSizeCallback & InitialDataSizeCallback,const FRDGBufferInitialDataFreeCallback & InitialDataFreeCallback)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520848)

<a id="sym-1524805"></a>

## FRDGUserValidation::ValidateCommitBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 84 · prototype

```
void FRDGUserValidation::ValidateCommitBuffer(FRDGBufferRef Buffer,uint64 CommitSizeInBytes)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520849)

<a id="sym-1524806"></a>

## FRDGUserValidation::ValidateExtractTexture

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 87 · prototype

```
void FRDGUserValidation::ValidateExtractTexture(FRDGTextureRef Texture,TRefCountPtr<IPooledRenderTarget> * OutTexturePtr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520850)

Комментарий исходника

```
Validates a resource extraction operation.
```

<a id="sym-1524807"></a>

## FRDGUserValidation::ValidateExtractBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 88 · prototype

```
void FRDGUserValidation::ValidateExtractBuffer(FRDGBufferRef Buffer,TRefCountPtr<FRDGPooledBuffer> * OutBufferPtr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520851)

<a id="sym-1524808"></a>

## FRDGUserValidation::ValidateConvertToExternalResource

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 90 · prototype

```
void FRDGUserValidation::ValidateConvertToExternalResource(FRDGViewableResource * Resource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520853)

<a id="sym-1524809"></a>

## FRDGUserValidation::ValidateConvertToExternalUniformBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 91 · prototype

```
void FRDGUserValidation::ValidateConvertToExternalUniformBuffer(FRDGUniformBuffer * UniformBuffer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520854)

<a id="sym-1524810"></a>

## FRDGUserValidation::ValidateAddPass

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 98 · prototype

```
void FRDGUserValidation::ValidateAddPass(const void * ParameterStruct,const FShaderParametersMetadata * Metadata,const FRDGEventName & Name,ERDGPassFlags Flags)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520864)

Комментарий исходника

```
Tracks and validates the addition of a new pass to the graph.
 @param bSkipPassAccessMarking Skips marking the pass as a producer or incrementing the pass access. Useful when
     the builder needs to inject a pass for debugging while preserving error messages and warnings for the original
     graph structure.
```

<a id="sym-1524811"></a>

## FRDGUserValidation::ValidateAddPass

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 99 · prototype

```
void FRDGUserValidation::ValidateAddPass(const FRDGEventName & Name,ERDGPassFlags Flags)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520863)

<a id="sym-1524812"></a>

## FRDGUserValidation::ValidateAddPass

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 100 · prototype

```
void FRDGUserValidation::ValidateAddPass(const FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520865)

<a id="sym-1524813"></a>

## FRDGUserValidation::ValidateExecutePassBegin

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 103 · prototype

```
void FRDGUserValidation::ValidateExecutePassBegin(const FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520877)

Комментарий исходника

```
Validate pass state before and after execution.
```

<a id="sym-1524814"></a>

## FRDGUserValidation::ValidateExecutePassEnd

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 104 · prototype

```
void FRDGUserValidation::ValidateExecutePassEnd(const FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520878)

<a id="sym-1524815"></a>

## FRDGUserValidation::ValidateExecuteBegin

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 107 · prototype

```
void FRDGUserValidation::ValidateExecuteBegin()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520875)

Комментарий исходника

```
Validate graph state before and after execution.
```

<a id="sym-1524816"></a>

## FRDGUserValidation::ValidateExecuteEnd

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 108 · prototype

```
void FRDGUserValidation::ValidateExecuteEnd()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520876)

<a id="sym-1524817"></a>

## FRDGUserValidation::TryMarkForClobber

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 111 · prototype

```
bool FRDGUserValidation::TryMarkForClobber(FRDGViewableResource * Resource) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520855)

Комментарий исходника

```
Attempts to mark a resource for clobbering. If already marked, returns false.
```

<a id="sym-1524818"></a>

## FRDGUserValidation::ValidateGetPooledTexture

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 113 · prototype

```
void FRDGUserValidation::ValidateGetPooledTexture(FRDGTextureRef Texture) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520856)

<a id="sym-1524819"></a>

## FRDGUserValidation::ValidateGetPooledBuffer

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 114 · prototype

```
void FRDGUserValidation::ValidateGetPooledBuffer(FRDGBufferRef Buffer) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520857)

<a id="sym-1524820"></a>

## FRDGUserValidation::ValidateSetAccessFinal

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 116 · prototype

```
void FRDGUserValidation::ValidateSetAccessFinal(FRDGViewableResource * Resource,ERHIAccess AccessFinal)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520858)

<a id="sym-1524821"></a>

## FRDGUserValidation::ValidateAddSubresourceAccess

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 118 · prototype

```
void FRDGUserValidation::ValidateAddSubresourceAccess(FRDGViewableResource * Resource,const FRDGSubresourceState & Subresource,ERHIAccess Access)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520862)

<a id="sym-1524822"></a>

## FRDGUserValidation::ValidateUseExternalAccessMode

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 120 · prototype

```
void FRDGUserValidation::ValidateUseExternalAccessMode(FRDGViewableResource * Resource,ERHIAccess ReadOnlyAccess,ERHIPipeline Pipelines)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520859)

<a id="sym-1524823"></a>

## FRDGUserValidation::ValidateUseInternalAccessMode

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 121 · prototype

```
void FRDGUserValidation::ValidateUseInternalAccessMode(FRDGViewableResource * Resaource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520860)

<a id="sym-1524824"></a>

## FRDGUserValidation::ValidateExternalAccess

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 123 · prototype

```
void FRDGUserValidation::ValidateExternalAccess(FRDGViewableResource * Resource,ERHIAccess Access,const FRDGPass * Pass)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520861)

<a id="sym-1524825"></a>

## FRDGUserValidation::SetAllowRHIAccess

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 126 · prototype

```
void FRDGUserValidation::SetAllowRHIAccess(const FRDGPass * Pass,bool bAllowAccess)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520879)

Комментарий исходника

```
Traverses all resources in the pass and marks whether they are externally accessible by user pass implementations.
```

<a id="sym-1524826"></a>

## FRDGUserValidation::SetParallelExecuteEnabled

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 128 · function

```
void FRDGUserValidation::SetParallelExecuteEnabled(bool bInParallelExecuteEnabled)
```

Выполняет присваивание bParallelExecuteEnabled из bInParallelExecuteEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в bParallelExecuteEnabled значение bInParallelExecuteEnabled
```

<a id="sym-1524827"></a>

## FRDGUserValidation::ValidateCreateViewableResource

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 134 · prototype

```
void FRDGUserValidation::ValidateCreateViewableResource(FRDGViewableResource * Resource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520825)

<a id="sym-1524828"></a>

## FRDGUserValidation::ValidateCreateResource

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 135 · prototype

```
void FRDGUserValidation::ValidateCreateResource(FRDGResourceRef Resource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520824)

<a id="sym-1524829"></a>

## FRDGUserValidation::ValidateExtractResource

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 136 · prototype

```
void FRDGUserValidation::ValidateExtractResource(FRDGViewableResource * Resource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520852)

<a id="sym-1524830"></a>

## FRDGUserValidation::ExecuteGuard

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 149 · prototype

```
void FRDGUserValidation::ExecuteGuard(const TCHAR * Operation,const TCHAR * ResourceName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520823)

<a id="sym-1524831"></a>

## FRDGBarrierValidation::FRDGBarrierValidation

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 156 · prototype

```
FRDGBarrierValidation::FRDGBarrierValidation(const FRDGPassRegistry * InPasses,const FRDGEventName & InGraphName)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520882)

<a id="sym-1524832"></a>

## FRDGBarrierValidation::FRDGBarrierValidation

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 157 · prototype

```
FRDGBarrierValidation::FRDGBarrierValidation(const FRDGBarrierValidation &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1524833"></a>

## FRDGBarrierValidation::ValidateBarrierBatchBegin

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 160 · prototype

```
void FRDGBarrierValidation::ValidateBarrierBatchBegin(const FRDGPass * Pass,const FRDGBarrierBatchBegin & Batch)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520883)

Комментарий исходника

```
Validates a begin barrier batch just prior to submission to the command list.
```

<a id="sym-1524834"></a>

## FRDGBarrierValidation::ValidateBarrierBatchEnd

Source/Runtime/RenderCore/Public/RenderGraphValidation.h, строка 163 · prototype

```
void FRDGBarrierValidation::ValidateBarrierBatchEnd(const FRDGPass * Pass,const FRDGBarrierBatchEnd & Batch)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520885)

Комментарий исходника

```
Validates an end barrier batch just prior to submission to the command list.
```

<a id="sym-1524835"></a>

## GetBasisDeterminantSign

Source/Runtime/RenderCore/Public/RenderMath.h, строка 16 · function

```
float GetBasisDeterminantSign(const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis)
```

AST · строки 16–27

```
18 Объявляет — FMatrix Basis( FPlane(XAxis, 0), FPlane(YAxis, 0), FPlane(ZAxis, 0), FPlane(0, 0, 0, 1) );
26 Возвращает (Basis.RotDeterminant() < 0) ? -1.0f : +1.0f
```

<a id="sym-1524836"></a>

## GetBasisDeterminantSignByte

Source/Runtime/RenderCore/Public/RenderMath.h, строка 37 · function

```
int8 GetBasisDeterminantSignByte(const FPackedNormal & XAxis,const FPackedNormal & YAxis,const FPackedNormal & ZAxis)
```

AST · строки 37–40

```
39 Возвращает GetBasisDeterminantSign(XAxis.ToFVector(), YAxis.ToFVector(), ZAxis.ToFVector()) < 0 ? -127 : 127
```

<a id="sym-1524837"></a>

## GenerateYAxis

Source/Runtime/RenderCore/Public/RenderMath.h, строка 49 · function

```
FVector GenerateYAxis(const VectorType & XAxis,const VectorType & ZAxis)
```

AST · строки 49–56

```
51 Операция — static_assert(std::is_same_v<VectorType, FPackedNormal> || std::is_same_v<VectorType, FPackedRGBA16N>, "ERROR: Must be FPackedNormal or FPackedRGBA16N");
53 Объявляет — FVector x = XAxis.ToFVector();
54 Объявляет — FVector4 z = ZAxis.ToFVector4();
55 Возвращает (FVector(z) ^ x) * z.W
```

<a id="sym-1524838"></a>

## FRenderResource::ReleaseRHIForAllResources

Source/Runtime/RenderCore/Public/RenderResource.h, строка 50 · prototype

```
void FRenderResource::ReleaseRHIForAllResources()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520894)

Комментарий исходника

```
Release all render resources that are currently initialized.
```

<a id="sym-1524839"></a>

## FRenderResource::InitPreRHIResources

Source/Runtime/RenderCore/Public/RenderResource.h, строка 53 · prototype

```
void FRenderResource::InitPreRHIResources()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520896)

Комментарий исходника

```
Initialize all resources initialized before the RHI was initialized.
```

<a id="sym-1524840"></a>

## FRenderResource::ChangeFeatureLevel

Source/Runtime/RenderCore/Public/RenderResource.h, строка 56 · prototype

```
void FRenderResource::ChangeFeatureLevel(ERHIFeatureLevel::Type NewFeatureLevel)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520898)

Комментарий исходника

```
Reinitializes render resources at a new feature level.
```

<a id="sym-1524841"></a>

## FRenderResource::SetScopeName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 59 · prototype

```
FName FRenderResource::SetScopeName(FName Name)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520901)

Комментарий исходника

```
Set the scoped (thread local) resource name, used for error reporting
```

<a id="sym-1524842"></a>

## FRenderResource::FRenderResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 64 · prototype

```
FRenderResource::FRenderResource()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520906)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1524843"></a>

## FRenderResource::FRenderResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 67 · prototype

```
FRenderResource::FRenderResource(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520907)

Комментарий исходника

```
Constructor when we know what feature level this resource should support
```

<a id="sym-1524844"></a>

## FRenderResource::FRenderResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 70 · prototype

```
FRenderResource::FRenderResource(const FRenderResource &)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520908)

Комментарий исходника

```
Misc copy/assignment
```

<a id="sym-1524845"></a>

## FRenderResource::FRenderResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 71 · prototype

```
FRenderResource::FRenderResource(FRenderResource &&)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520909)

<a id="sym-1524846"></a>

## FRenderResource::operator =

Source/Runtime/RenderCore/Public/RenderResource.h, строка 72 · prototype

```
FRenderResource & FRenderResource::operator =(const FRenderResource & Other)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520910)

<a id="sym-1524847"></a>

## FRenderResource::operator =

Source/Runtime/RenderCore/Public/RenderResource.h, строка 73 · prototype

```
FRenderResource & FRenderResource::operator =(FRenderResource && Other)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520911)

<a id="sym-1524848"></a>

## FRenderResource::~FRenderResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 76 · prototype

```
FRenderResource::~FRenderResource()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520912)

Комментарий исходника

```
Destructor used to catch unreleased resources.
```

<a id="sym-1524849"></a>

## FRenderResource::InitRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 83 · function

```
void FRenderResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1524850"></a>

## FRenderResource::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 90 · function

```
void FRenderResource::ReleaseRHI()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1524851"></a>

## FRenderResource::InitResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 96 · prototype

```
void FRenderResource::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520903)

Комментарий исходника

```
Initializes the resource.
This is only called by the rendering thread.
```

<a id="sym-1524852"></a>

## FRenderResource::ReleaseResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 102 · prototype

```
void FRenderResource::ReleaseResource()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520904)

Комментарий исходника

```
Prepares the resource for deletion.
This is only called by the rendering thread.
```

<a id="sym-1524853"></a>

## FRenderResource::UpdateRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 108 · prototype

```
void FRenderResource::UpdateRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520905)

Комментарий исходника

```
If the resource's RHI resources have been initialized, then release and reinitialize it.  Otherwise, do nothing.
This is only called by the rendering thread.
```

<a id="sym-1524854"></a>

## FRenderResource::GetFriendlyName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 111 · function

```
FString FRenderResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "undefined". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает TEXT("undefined")
```

<a id="sym-1524855"></a>

## FRenderResource::IsInitialized

Source/Runtime/RenderCore/Public/RenderResource.h, строка 114 · function

```
bool FRenderResource::IsInitialized() const
```

Результат определяет оператор != для левого операнда ListIndex и правого операнда INDEX_NONE.

AST · строки 114–114

```
114 Возвращает ListIndex != INDEX_NONE
```

<a id="sym-1524856"></a>

## FRenderResource::GetListIndex

Source/Runtime/RenderCore/Public/RenderResource.h, строка 116 · function

```
int32 FRenderResource::GetListIndex() const
```

AST · строки 116–116

```
116 Возвращает ListIndex
```

<a id="sym-1524857"></a>

## FRenderResource::GetInitPhase

Source/Runtime/RenderCore/Public/RenderResource.h, строка 117 · function

```
EInitPhase FRenderResource::GetInitPhase() const
```

AST · строки 117–117

```
117 Возвращает InitPhase
```

<a id="sym-1524858"></a>

## FRenderResource::SetOwnerName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 120 · function

```
void FRenderResource::SetOwnerName(FName InOwnerName)
```

AST · строки 120–125

```
122 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
123   Записывает в OwnerName значение InOwnerName
```

<a id="sym-1524859"></a>

## FRenderResource::GetOwnerName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 127 · function

```
FName FRenderResource::GetOwnerName() const
```

AST · строки 127–134

```
129 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
130   Возвращает OwnerName
131   Ветка препроцессора — #else
132     Возвращает NAME_None
```

<a id="sym-1524860"></a>

## FRenderResource::SetResourceName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 136 · function

```
void FRenderResource::SetResourceName(FName InResourceName)
```

AST · строки 136–141

```
138 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
139   Записывает в ResourceName значение InResourceName
```

<a id="sym-1524861"></a>

## FRenderResource::GetResourceName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 143 · function

```
FName FRenderResource::GetResourceName() const
```

AST · строки 143–150

```
145 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
146   Возвращает ResourceName
147   Ветка препроцессора — #else
148     Возвращает NAME_None
```

<a id="sym-1524862"></a>

## FRenderResource::SetFeatureLevel

Source/Runtime/RenderCore/Public/RenderResource.h, строка 154 · function

```
void FRenderResource::SetFeatureLevel(const FStaticFeatureLevel InFeatureLevel)
```

AST · строки 154–154

```
154 Записывает в FeatureLevel значение (ERHIFeatureLevel::Type)InFeatureLevel
```

<a id="sym-1524863"></a>

## FRenderResource::GetFeatureLevel

Source/Runtime/RenderCore/Public/RenderResource.h, строка 155 · function

```
const FStaticFeatureLevel FRenderResource::GetFeatureLevel() const
```

AST · строки 155–155

```
155 Возвращает FeatureLevel == ERHIFeatureLevel::Num ? FStaticFeatureLevel(GMaxRHIFeatureLevel) : FeatureLevel
```

<a id="sym-1524864"></a>

## FRenderResource::HasValidFeatureLevel

Source/Runtime/RenderCore/Public/RenderResource.h, строка 156 · function

```
bool FRenderResource::HasValidFeatureLevel() const
```

Результат определяет оператор < для левого операнда FeatureLevel и правого операнда ERHIFeatureLevel::Num.

AST · строки 156–156

```
156 Возвращает FeatureLevel < ERHIFeatureLevel::Num
```

<a id="sym-1524865"></a>

## FRenderResource::CreateRHIBuffer

Source/Runtime/RenderCore/Public/RenderResource.h, строка 160 · function

```
FBufferRHIRef FRenderResource::CreateRHIBuffer(FRHICommandListBase & RHICmdList,T & InOutResourceObject,uint32 ResourceCount,EBufferUsageFlags InBufferUsageFlags,const TCHAR * InDebugName)
```

AST с фрагментами · строки 160–178

```
162 Объявляет — FBufferRHIRef Buffer;
164 Операция — FResourceArrayInterface* RESTRICT ResourceArray = InOutResourceObject ? InOutResourceObject->GetResourceArray() : nullptr
165 Если (ResourceCount != 0)
167   Записывает в Buffer значение CreateRHIBufferInternal(RHICmdList, InDebugName, GetOwnerName(), ResourceCount, InBufferUsageFlags, ResourceArray, InOutResourceObject == nullptr)
171 Если (ShouldFreeResourceObject(InOutResourceObject, ResourceArray))
173   Операция — delete InOutResourceObject
174   Записывает в InOutResourceObject значение nullptr
177 Возвращает Buffer
```

<a id="sym-1524866"></a>

## FRenderResource::GetImmediateCommandList

Source/Runtime/RenderCore/Public/RenderResource.h, строка 180 · prototype

```
FRHICommandListBase & FRenderResource::GetImmediateCommandList()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520902)

<a id="sym-1524867"></a>

## FRenderResource::SetInitPhase

Source/Runtime/RenderCore/Public/RenderResource.h, строка 182 · function

```
void FRenderResource::SetInitPhase(EInitPhase InInitPhase)
```

AST · строки 182–187

```
184 Вызывает check(InInitPhase != EInitPhase::MAX)
185 Вызывает check(!IsInitialized())
186 Записывает в InitPhase значение InInitPhase
```

<a id="sym-1524868"></a>

## FRenderResource::ShouldFreeResourceObject

Source/Runtime/RenderCore/Public/RenderResource.h, строка 190 · prototype

```
bool FRenderResource::ShouldFreeResourceObject(void * ResourceObject,FResourceArrayInterface * ResourceArray)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520913)

<a id="sym-1524869"></a>

## FRenderResource::CreateRHIBufferInternal

Source/Runtime/RenderCore/Public/RenderResource.h, строка 191 · prototype

```
FBufferRHIRef FRenderResource::CreateRHIBufferInternal(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,const FName & InOwnerName,uint32 ResourceCount,EBufferUsageFlags InBufferUsageFlags,FResourceArrayInterface * ResourceArray,bool bWithoutNativeResource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520914)

<a id="sym-1524870"></a>

## BeginInitResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 218 · prototype

```
void BeginInitResource(FRenderResource * Resource,FRenderCommandPipe * RenderCommandPipe=nullptr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520915)

Комментарий исходника

```
Sends a message to the rendering thread to initialize a resource.
This is called in the game thread.
```

<a id="sym-1524871"></a>

## BeginInitResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 220 · function

```
void BeginInitResource(FName OwnerName,FRenderResource * Resource,FRenderCommandPipe * RenderCommandPipe=nullptr)
```

AST · строки 220–227

```
222 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
223   Вызывает Resource->SetOwnerName(OwnerName)
226 Вызывает BeginInitResource(Resource, RenderCommandPipe)
```

<a id="sym-1524872"></a>

## BeginUpdateResourceRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 233 · prototype

```
void BeginUpdateResourceRHI(FRenderResource * Resource,FRenderCommandPipe * RenderCommandPipe=nullptr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520917)

Комментарий исходника

```
Sends a message to the rendering thread to update a resource.
This is called in the game thread.
```

<a id="sym-1524873"></a>

## BeginReleaseResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 239 · prototype

```
void BeginReleaseResource(FRenderResource * Resource,FRenderCommandPipe * RenderCommandPipe=nullptr)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520925)

Комментарий исходника

```
Sends a message to the rendering thread to release a resource.
This is called in the game thread.
```

<a id="sym-1524874"></a>

## StartBatchedRelease

Source/Runtime/RenderCore/Public/RenderResource.h, строка 245 · prototype

```
void StartBatchedRelease()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520923)

Комментарий исходника

```
Enables the batching of calls to BeginReleaseResource
This is called in the game thread.
```

<a id="sym-1524875"></a>

## EndBatchedRelease

Source/Runtime/RenderCore/Public/RenderResource.h, строка 251 · prototype

```
void EndBatchedRelease()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520924)

Комментарий исходника

```
Disables the batching of calls to BeginReleaseResource
This is called in the game thread.
```

<a id="sym-1524876"></a>

## ReleaseResourceAndFlush

Source/Runtime/RenderCore/Public/RenderResource.h, строка 257 · prototype

```
void ReleaseResourceAndFlush(FRenderResource * Resource)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520927)

Комментарий исходника

```
Sends a message to the rendering thread to release a resource, and spins until the rendering thread has processed the message.
This is called in the game thread.
```

<a id="sym-1524877"></a>

## FTexture::FTexture

Source/Runtime/RenderCore/Public/RenderResource.h, строка 298 · prototype

```
FTexture::FTexture()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520930)

<a id="sym-1524878"></a>

## FTexture::~FTexture

Source/Runtime/RenderCore/Public/RenderResource.h, строка 299 · prototype

```
FTexture::~FTexture()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520931)

<a id="sym-1524879"></a>

## FTexture::FTexture

Source/Runtime/RenderCore/Public/RenderResource.h, строка 300 · prototype

```
FTexture::FTexture(const FTexture &)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520932)

<a id="sym-1524880"></a>

## FTexture::FTexture

Source/Runtime/RenderCore/Public/RenderResource.h, строка 301 · prototype

```
FTexture::FTexture(FTexture &&)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520933)

<a id="sym-1524881"></a>

## FTexture::operator =

Source/Runtime/RenderCore/Public/RenderResource.h, строка 302 · prototype

```
FTexture & FTexture::operator =(const FTexture & Other)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520934)

<a id="sym-1524882"></a>

## FTexture::operator =

Source/Runtime/RenderCore/Public/RenderResource.h, строка 303 · prototype

```
FTexture & FTexture::operator =(FTexture && Other)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520935)

<a id="sym-1524883"></a>

## FTexture::GetTextureRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 305 · function

```
const FTextureRHIRef & FTexture::GetTextureRHI()
```

Границы Ctags · строки 305–305

```
305 Возвращает TextureRHI
```

<a id="sym-1524884"></a>

## FTexture::GetSizeX

Source/Runtime/RenderCore/Public/RenderResource.h, строка 308 · prototype

```
uint32 FTexture::GetSizeX() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520936)

Комментарий исходника

```
Returns the width of the texture in pixels.
```

<a id="sym-1524885"></a>

## FTexture::GetSizeY

Source/Runtime/RenderCore/Public/RenderResource.h, строка 311 · prototype

```
uint32 FTexture::GetSizeY() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520937)

Комментарий исходника

```
Returns the height of the texture in pixels.
```

<a id="sym-1524886"></a>

## FTexture::GetSizeZ

Source/Runtime/RenderCore/Public/RenderResource.h, строка 314 · prototype

```
uint32 FTexture::GetSizeZ() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520938)

Комментарий исходника

```
Returns the depth of the texture in pixels.
```

<a id="sym-1524887"></a>

## FTexture::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 317 · prototype

```
void FTexture::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520939)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1524888"></a>

## FTexture::GetFriendlyName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 318 · prototype

```
FString FTexture::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520940)

<a id="sym-1524889"></a>

## FTexture::GetOrCreateSamplerState

Source/Runtime/RenderCore/Public/RenderResource.h, строка 321 · prototype

```
FRHISamplerState * FTexture::GetOrCreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520941)

<a id="sym-1524890"></a>

## FTextureWithSRV::FTextureWithSRV

Source/Runtime/RenderCore/Public/RenderResource.h, строка 328 · prototype

```
FTextureWithSRV::FTextureWithSRV()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520942)

<a id="sym-1524891"></a>

## FTextureWithSRV::~FTextureWithSRV

Source/Runtime/RenderCore/Public/RenderResource.h, строка 329 · prototype

```
FTextureWithSRV::~FTextureWithSRV()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520943)

<a id="sym-1524892"></a>

## FTextureWithSRV::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 331 · prototype

```
void FTextureWithSRV::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520944)

<a id="sym-1524893"></a>

## FTextureReference::FTextureReference

Source/Runtime/RenderCore/Public/RenderResource.h, строка 350 · prototype

```
FTextureReference::FTextureReference()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520945)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1524894"></a>

## FTextureReference::~FTextureReference

Source/Runtime/RenderCore/Public/RenderResource.h, строка 353 · prototype

```
FTextureReference::~FTextureReference()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520946)

Комментарий исходника

```
Destructor
```

<a id="sym-1524895"></a>

## FTextureReference::GetLastRenderTime

Source/Runtime/RenderCore/Public/RenderResource.h, строка 356 · prototype

```
double FTextureReference::GetLastRenderTime() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520949)

Комментарий исходника

```
Returns the last time the texture has been rendered via this reference.
```

<a id="sym-1524896"></a>

## FTextureReference::InvalidateLastRenderTime

Source/Runtime/RenderCore/Public/RenderResource.h, строка 359 · prototype

```
void FTextureReference::InvalidateLastRenderTime()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520950)

Комментарий исходника

```
Invalidates the last render time.
```

<a id="sym-1524897"></a>

## FTextureReference::IsInitialized_GameThread

Source/Runtime/RenderCore/Public/RenderResource.h, строка 362 · function

```
bool FTextureReference::IsInitialized_GameThread() const
```

AST · строки 362–362

```
362 Возвращает bInitialized_GameThread
```

<a id="sym-1524898"></a>

## FTextureReference::BeginInit_GameThread

Source/Runtime/RenderCore/Public/RenderResource.h, строка 365 · prototype

```
void FTextureReference::BeginInit_GameThread()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520947)

Комментарий исходника

```
Kicks off the initialization process on the game thread.
```

<a id="sym-1524899"></a>

## FTextureReference::BeginRelease_GameThread

Source/Runtime/RenderCore/Public/RenderResource.h, строка 368 · prototype

```
void FTextureReference::BeginRelease_GameThread()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520948)

Комментарий исходника

```
Kicks off the release process on the game thread.
```

<a id="sym-1524900"></a>

## FTextureReference::InitRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 371 · prototype

```
void FTextureReference::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520951)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1524901"></a>

## FTextureReference::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 372 · prototype

```
void FTextureReference::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520952)

<a id="sym-1524902"></a>

## FTextureReference::GetFriendlyName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 373 · prototype

```
FString FTextureReference::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520953)

<a id="sym-1524903"></a>

## FVertexBuffer::FVertexBuffer

Source/Runtime/RenderCore/Public/RenderResource.h, строка 380 · prototype

```
FVertexBuffer::FVertexBuffer()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520954)

<a id="sym-1524904"></a>

## FVertexBuffer::FVertexBuffer

Source/Runtime/RenderCore/Public/RenderResource.h, строка 381 · prototype

```
FVertexBuffer::FVertexBuffer(const FVertexBuffer &)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520955)

<a id="sym-1524905"></a>

## FVertexBuffer::operator =

Source/Runtime/RenderCore/Public/RenderResource.h, строка 382 · prototype

```
FVertexBuffer & FVertexBuffer::operator =(const FVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520956)

<a id="sym-1524906"></a>

## FVertexBuffer::~FVertexBuffer

Source/Runtime/RenderCore/Public/RenderResource.h, строка 383 · prototype

```
FVertexBuffer::~FVertexBuffer()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520957)

<a id="sym-1524907"></a>

## FVertexBuffer::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 386 · prototype

```
void FVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520958)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1524908"></a>

## FVertexBuffer::GetFriendlyName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 387 · prototype

```
FString FVertexBuffer::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520959)

<a id="sym-1524909"></a>

## FVertexBuffer::GetRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 389 · function

```
const FBufferRHIRef & FVertexBuffer::GetRHI() const
```

Границы Ctags · строки 389–389

```
389 Возвращает VertexBufferRHI
```

<a id="sym-1524910"></a>

## FVertexBuffer::SetRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 391 · prototype

```
void FVertexBuffer::SetRHI(const FBufferRHIRef & BufferRHI)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520960)

<a id="sym-1524911"></a>

## FVertexBufferWithSRV::FVertexBufferWithSRV

Source/Runtime/RenderCore/Public/RenderResource.h, строка 399 · prototype

```
FVertexBufferWithSRV::FVertexBufferWithSRV()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520961)

<a id="sym-1524912"></a>

## FVertexBufferWithSRV::~FVertexBufferWithSRV

Source/Runtime/RenderCore/Public/RenderResource.h, строка 400 · prototype

```
FVertexBufferWithSRV::~FVertexBufferWithSRV()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520962)

<a id="sym-1524913"></a>

## FVertexBufferWithSRV::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 402 · prototype

```
void FVertexBufferWithSRV::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520963)

<a id="sym-1524914"></a>

## FIndexBuffer::FIndexBuffer

Source/Runtime/RenderCore/Public/RenderResource.h, строка 415 · prototype

```
FIndexBuffer::FIndexBuffer()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520964)

<a id="sym-1524915"></a>

## FIndexBuffer::FIndexBuffer

Source/Runtime/RenderCore/Public/RenderResource.h, строка 416 · prototype

```
FIndexBuffer::FIndexBuffer(const FIndexBuffer &)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520965)

<a id="sym-1524916"></a>

## FIndexBuffer::operator =

Source/Runtime/RenderCore/Public/RenderResource.h, строка 417 · prototype

```
FIndexBuffer & FIndexBuffer::operator =(const FIndexBuffer & Other)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520966)

<a id="sym-1524917"></a>

## FIndexBuffer::~FIndexBuffer

Source/Runtime/RenderCore/Public/RenderResource.h, строка 418 · prototype

```
FIndexBuffer::~FIndexBuffer()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520967)

<a id="sym-1524918"></a>

## FIndexBuffer::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 421 · prototype

```
void FIndexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520968)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1524919"></a>

## FIndexBuffer::GetFriendlyName

Source/Runtime/RenderCore/Public/RenderResource.h, строка 422 · prototype

```
FString FIndexBuffer::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520969)

<a id="sym-1524920"></a>

## FIndexBuffer::GetRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 424 · function

```
const FBufferRHIRef & FIndexBuffer::GetRHI() const
```

Границы Ctags · строки 424–424

```
424 Возвращает IndexBufferRHI
```

<a id="sym-1524921"></a>

## FIndexBuffer::SetRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 426 · prototype

```
void FIndexBuffer::SetRHI(const FBufferRHIRef & BufferRHI)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520970)

<a id="sym-1524922"></a>

## FBufferWithRDG::FBufferWithRDG

Source/Runtime/RenderCore/Public/RenderResource.h, строка 434 · prototype

```
FBufferWithRDG::FBufferWithRDG()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520971)

<a id="sym-1524923"></a>

## FBufferWithRDG::FBufferWithRDG

Source/Runtime/RenderCore/Public/RenderResource.h, строка 435 · prototype

```
FBufferWithRDG::FBufferWithRDG(const FBufferWithRDG & Other)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520972)

<a id="sym-1524924"></a>

## FBufferWithRDG::operator =

Source/Runtime/RenderCore/Public/RenderResource.h, строка 436 · prototype

```
FBufferWithRDG & FBufferWithRDG::operator =(const FBufferWithRDG & Other)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520973)

<a id="sym-1524925"></a>

## FBufferWithRDG::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderResource.h, строка 439 · prototype

```
void FBufferWithRDG::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520975)

<a id="sym-1524926"></a>

## TGlobalResource::TGlobalResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 450 · function

```
TGlobalResource::TGlobalResource()
```

Передаёт управление InitGlobalResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 450–453

```
452 Вызывает InitGlobalResource()
```

<a id="sym-1524927"></a>

## TGlobalResource::TGlobalResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 457 · function

```
TGlobalResource::TGlobalResource(Args...InArgs)
```

AST · строки 457–461

```
458 Инициализирует — : ResourceType(InArgs...)
460 Вызывает InitGlobalResource()
```

<a id="sym-1524928"></a>

## TGlobalResource::~TGlobalResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 464 · function

```
TGlobalResource::~TGlobalResource()
```

Передаёт управление ReleaseGlobalResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает ReleaseGlobalResource()
```

<a id="sym-1524929"></a>

## TGlobalResource::InitGlobalResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 474 · function

```
void TGlobalResource::InitGlobalResource()
```

AST · строки 474–488

```
476 Вызывает ResourceType::SetInitPhase(InInitPhase)
478 Если (IsInRenderingThread())
481   Вызывает ((ResourceType*)this)->InitResource(FRenderResource::GetImmediateCommandList())
483 Иначе
486   Вызывает BeginInitResource((ResourceType*)this)
```

<a id="sym-1524930"></a>

## TGlobalResource::ReleaseGlobalResource

Source/Runtime/RenderCore/Public/RenderResource.h, строка 493 · function

```
void TGlobalResource::ReleaseGlobalResource()
```

AST · строки 493–504

```
498 Ветка препроцессора — #if 0
499   Вызывает check(IsInRenderingThread())
503 Вызывает ((ResourceType*)this)->ReleaseResource()
```

<a id="sym-1524931"></a>

## FRenderResourceNameScope::FRenderResourceNameScope

Source/Runtime/RenderCore/Public/RenderResource.h, строка 510 · function

```
FRenderResourceNameScope::FRenderResourceNameScope(FName Name)
```

AST · строки 510–513

```
512 Записывает в PreviousName значение FRenderResource::SetScopeName(Name)
```

<a id="sym-1524932"></a>

## FRenderResourceNameScope::~FRenderResourceNameScope

Source/Runtime/RenderCore/Public/RenderResource.h, строка 515 · function

```
FRenderResourceNameScope::~FRenderResourceNameScope()
```

Передаёт управление FRenderResource::SetScopeName с аргументами PreviousName. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает FRenderResource::SetScopeName(PreviousName)
```

<a id="sym-1524933"></a>

## FPooledRenderTarget::FPooledRenderTarget

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 28 · function

```
FPooledRenderTarget::FPooledRenderTarget(FRHITexture * Texture,const FPooledRenderTargetDesc & InDesc,FRenderTargetPool * InRenderTargetPool)
```

AST · строки 28–34

```
29 Инициализирует — : RenderTargetPool(InRenderTargetPool) , Desc(InDesc) , PooledTexture(Texture)
33 Записывает в RenderTargetItem.TargetableTexture значение RenderTargetItem.ShaderResourceTexture = Texture
```

<a id="sym-1524934"></a>

## FPooledRenderTarget::GetUnusedForNFrames

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 36 · function

```
uint32 FPooledRenderTarget::GetUnusedForNFrames() const
```

AST · строки 36–39

```
38 Возвращает UnusedForNFrames
```

<a id="sym-1524935"></a>

## FPooledRenderTarget::GetDesc

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 41 · function

```
const FPooledRenderTargetDesc & FPooledRenderTarget::GetDesc() const
```

Границы Ctags · строки 41–41

```
41 Возвращает Desc
```

<a id="sym-1524936"></a>

## FPooledRenderTarget::AddRef

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 43 · function

```
uint32 FPooledRenderTarget::AddRef() const
```

AST · строки 43–46

```
45 Возвращает NumRefs.fetch_add(1, std::memory_order_relaxed) + 1
```

<a id="sym-1524937"></a>

## FPooledRenderTarget::Release

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 48 · function

```
uint32 FPooledRenderTarget::Release()
```

AST · строки 48–58

```
50 Объявляет — const uint32 OldNumRefs = NumRefs.fetch_sub(1, std::memory_order_release);
51 Вызывает check(OldNumRefs > 0)
52 Если (OldNumRefs == 1)
54   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
55   Операция — delete this
57 Возвращает OldNumRefs - 1
```

<a id="sym-1524938"></a>

## FPooledRenderTarget::GetRefCount

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 60 · function

```
uint32 FPooledRenderTarget::GetRefCount() const
```

Возвращает результат NumRefs.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает NumRefs.load(std::memory_order_relaxed)
```

<a id="sym-1524939"></a>

## FPooledRenderTarget::IsFree

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 65 · prototype

```
bool FPooledRenderTarget::IsFree() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521006)

<a id="sym-1524940"></a>

## FPooledRenderTarget::IsTracked

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 66 · function

```
bool FPooledRenderTarget::IsTracked() const
```

Результат определяет оператор != для левого операнда RenderTargetPool и правого операнда nullptr.

AST · строки 66–66

```
66 Возвращает RenderTargetPool != nullptr
```

<a id="sym-1524941"></a>

## FPooledRenderTarget::ComputeMemorySize

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 67 · prototype

```
uint32 FPooledRenderTarget::ComputeMemorySize() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521005)

<a id="sym-1524942"></a>

## FPooledRenderTarget::SetDebugLabelName

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 70 · prototype

```
void FPooledRenderTarget::SetDebugLabelName(FRHICommandListBase & RHICmdList,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521004)

<a id="sym-1524943"></a>

## FPooledRenderTarget::OnFrameStart

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 88 · prototype

```
bool FPooledRenderTarget::OnFrameStart()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521003)

Комментарий исходника

```
@return true:release this one, false otherwise
```

<a id="sym-1524944"></a>

## FRenderTargetPool::FRenderTargetPool

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 101 · prototype

```
FRenderTargetPool::FRenderTargetPool()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524945"></a>

## FRenderTargetPool::FindFreeElement

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 103 · prototype

```
TRefCountPtr<IPooledRenderTarget> FRenderTargetPool::FindFreeElement(FRHICommandListBase & RHICmdList,FRHITextureCreateInfo Desc,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520989)

<a id="sym-1524946"></a>

## FRenderTargetPool::FindFreeElement

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 105 · prototype

```
bool FRenderTargetPool::FindFreeElement(FRHICommandListBase & RHICmdList,const FRHITextureCreateInfo & Desc,TRefCountPtr<IPooledRenderTarget> & Out,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520990)

<a id="sym-1524947"></a>

## FRenderTargetPool::FindFreeElement

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 107 · function

```
TRefCountPtr<IPooledRenderTarget> FRenderTargetPool::FindFreeElement(FRHITextureCreateInfo Desc,const TCHAR * Name)
```

AST · строки 107–110

```
109 Возвращает FindFreeElement(FRHICommandListImmediate::Get(), Desc, Name)
```

<a id="sym-1524948"></a>

## FRenderTargetPool::FindFreeElement

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 112 · function

```
bool FRenderTargetPool::FindFreeElement(const FRHITextureCreateInfo & Desc,TRefCountPtr<IPooledRenderTarget> & Out,const TCHAR * Name)
```

AST · строки 112–115

```
114 Возвращает FindFreeElement(FRHICommandListImmediate::Get(), Desc, Out, Name)
```

<a id="sym-1524949"></a>

## FRenderTargetPool::FindFreeElement

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 123 · function

```
bool FRenderTargetPool::FindFreeElement(FRHICommandListBase & RHICmdList,const FPooledRenderTargetDesc & Desc,TRefCountPtr<IPooledRenderTarget> & Out,const TCHAR * InDebugName)
```

AST · строки 123–130

```
129 Возвращает FindFreeElement(RHICmdList, Translate(Desc), Out, InDebugName)
```

<a id="sym-1524950"></a>

## FRenderTargetPool::CreateUntrackedElement

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 132 · prototype

```
void FRenderTargetPool::CreateUntrackedElement(const FPooledRenderTargetDesc & Desc,TRefCountPtr<IPooledRenderTarget> & Out,const FSceneRenderTargetItem & Item)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520991)

<a id="sym-1524951"></a>

## FRenderTargetPool::GetStats

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 135 · prototype

```
void FRenderTargetPool::GetStats(uint32 & OutWholeCount,uint32 & OutWholePoolInKB,uint32 & OutUsedInKB) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520992)

Комментарий исходника

```
Only to get statistics on usage and free elements. Normally only called in renderthread or if FlushRenderingCommands was called()
```

<a id="sym-1524952"></a>

## FRenderTargetPool::TickPoolElements

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 140 · prototype

```
void FRenderTargetPool::TickPoolElements()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520993)

Комментарий исходника

```
Can release RT, should be called once per frame.
call from RenderThread only
```

<a id="sym-1524953"></a>

## FRenderTargetPool::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 142 · prototype

```
void FRenderTargetPool::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1521.md#sym-1521000)

Комментарий исходника

```
Free renderer resources
```

<a id="sym-1524954"></a>

## FRenderTargetPool::FreeUnusedResource

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 145 · prototype

```
void FRenderTargetPool::FreeUnusedResource(TRefCountPtr<IPooledRenderTarget> & In)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520996)

Комментарий исходника

```
Allows to remove a resource so it cannot be shared and gets released immediately instead a/some frame[s] later.
```

<a id="sym-1524955"></a>

## FRenderTargetPool::FreeUnusedResources

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 148 · prototype

```
void FRenderTargetPool::FreeUnusedResources()
```

[Разбор связанной реализации](symbols-1521.md#sym-1520997)

Комментарий исходника

```
Good to call between levels or before memory intense operations.
```

<a id="sym-1524956"></a>

## FRenderTargetPool::GetElementById

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 152 · prototype

```
FPooledRenderTarget * FRenderTargetPool::GetElementById(uint32 Id) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521001)

Комментарий исходника

```
for debugging purpose, assumes you call FlushRenderingCommands() be
@return can be 0, that doesn't mean iteration is done
```

<a id="sym-1524957"></a>

## FRenderTargetPool::GetElementCount

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 154 · function

```
uint32 FRenderTargetPool::GetElementCount() const
```

Возвращает результат PooledRenderTargets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает PooledRenderTargets.Num()
```

<a id="sym-1524958"></a>

## FRenderTargetPool::FindIndex

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 157 · prototype

```
int32 FRenderTargetPool::FindIndex(IPooledRenderTarget * In) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520994)

Комментарий исходника

```
@return -1 if not found
```

<a id="sym-1524959"></a>

## FRenderTargetPool::DumpMemoryUsage

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 160 · prototype

```
void FRenderTargetPool::DumpMemoryUsage(FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520999)

Комментарий исходника

```
Logs out usage information.
```

<a id="sym-1524960"></a>

## FRenderTargetPool::FreeElementAtIndex

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 163 · prototype

```
void FRenderTargetPool::FreeElementAtIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520995)

<a id="sym-1524961"></a>

## FRenderTargetPool::CreateRenderTarget

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 165 · prototype

```
FPooledRenderTarget * FRenderTargetPool::CreateRenderTarget(FRHICommandListBase & RHICmdList,const FRHITextureCreateInfo & Desc,uint32 DescHash,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520983)

<a id="sym-1524962"></a>

## FRenderTargetPool::TryFindRenderTarget

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 168 · prototype

```
FPooledRenderTarget * FRenderTargetPool::TryFindRenderTarget(const FRHITextureCreateInfo & Desc,uint32 DescHash,T && Predicate) const
```

[Разбор связанной реализации](symbols-1521.md#sym-1520984)

<a id="sym-1524963"></a>

## FRenderTargetPool::TryFindRenderTarget

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 170 · function

```
FPooledRenderTarget * FRenderTargetPool::TryFindRenderTarget(const FRHITextureCreateInfo & Desc,uint32 DescHash) const
```

AST · строки 170–173

```
172 Возвращает TryFindRenderTarget(Desc, DescHash, [](FPooledRenderTarget*) { return true; })
```

<a id="sym-1524964"></a>

## FRenderTargetPool::TryFindRenderTarget::__anonf5b445f50102

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 172 · function

```
FRenderTargetPool::TryFindRenderTarget::__anonf5b445f50102(FPooledRenderTarget*)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Возвращает true
```

<a id="sym-1524965"></a>

## FRenderTargetPool::ScheduleAllocation

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 178 · prototype

```
FPooledRenderTarget * FRenderTargetPool::ScheduleAllocation(FRHICommandListBase & RHICmdList,FRHITextureCreateInfo Desc,const TCHAR * Name,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520985)

<a id="sym-1524966"></a>

## FRenderTargetPool::ScheduleDeallocation

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 184 · prototype

```
void FRenderTargetPool::ScheduleDeallocation(FPooledRenderTarget * RenderTarget,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520987)

<a id="sym-1524967"></a>

## FRenderTargetPool::FinishSchedule

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 186 · prototype

```
void FRenderTargetPool::FinishSchedule(FRHICommandListBase & RHICmdList,FPooledRenderTarget * RenderTarget,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520988)

<a id="sym-1524968"></a>

## FRenderTargetPool::CompactPool

Source/Runtime/RenderCore/Public/RenderTargetPool.h, строка 204 · prototype

```
void FRenderTargetPool::CompactPool()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521002)

Комментарий исходника

```
could be done on the fly but that makes the RenderTargetPoolEvents harder to read
```

<a id="sym-1524969"></a>

## FRenderTransform::FRenderTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 28 · prototype

```
FRenderTransform::FRenderTransform()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524970"></a>

## FRenderTransform::FRenderTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 29 · prototype

```
FRenderTransform::FRenderTransform(FRenderTransform &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524971"></a>

## FRenderTransform::FRenderTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 30 · prototype

```
FRenderTransform::FRenderTransform(const FRenderTransform &)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1524972"></a>

## FRenderTransform::operator =

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 31 · prototype

```
FRenderTransform & FRenderTransform::operator =(FRenderTransform &&)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1524973"></a>

## FRenderTransform::operator =

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 32 · prototype

```
FRenderTransform & FRenderTransform::operator =(const FRenderTransform &)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1524974"></a>

## FRenderTransform::FRenderTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 34 · function

```
FRenderTransform::FRenderTransform(const FVector3f & InXAxis,const FVector3f & InYAxis,const FVector3f & InZAxis,const FVector3f & InOrigin)
```

AST · строки 34–40

```
36 Записывает в TransformRows[0] значение InXAxis
37 Записывает в TransformRows[1] значение InYAxis
38 Записывает в TransformRows[2] значение InZAxis
39 Записывает в Origin значение InOrigin
```

<a id="sym-1524975"></a>

## FRenderTransform::FRenderTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 42 · function

```
FRenderTransform::FRenderTransform(const FMatrix44f & M)
```

AST · строки 42–48

```
44 Записывает в TransformRows[0] значение FVector3f(M.M[0][0], M.M[0][1], M.M[0][2])
45 Записывает в TransformRows[1] значение FVector3f(M.M[1][0], M.M[1][1], M.M[1][2])
46 Записывает в TransformRows[2] значение FVector3f(M.M[2][0], M.M[2][1], M.M[2][2])
47 Записывает в Origin значение FVector3f(M.M[3][0], M.M[3][1], M.M[3][2])
```

<a id="sym-1524976"></a>

## FRenderTransform::FRenderTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 50 · function

```
FRenderTransform::FRenderTransform(const FMatrix44d & M)
```

AST · строки 50–57

```
53 Записывает в TransformRows[0] значение FVector3f((float)M.M[0][0], (float)M.M[0][1], (float)M.M[0][2])
54 Записывает в TransformRows[1] значение FVector3f((float)M.M[1][0], (float)M.M[1][1], (float)M.M[1][2])
55 Записывает в TransformRows[2] значение FVector3f((float)M.M[2][0], (float)M.M[2][1], (float)M.M[2][2])
56 Записывает в Origin значение FVector3f((float)M.M[3][0], (float)M.M[3][1], (float)M.M[3][2])
```

<a id="sym-1524977"></a>

## FRenderTransform::operator =

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 59 · function

```
FRenderTransform & FRenderTransform::operator =(const FMatrix44f & From)
```

Границы Ctags · строки 59–66

```
61 Записывает в TransformRows[0] значение FVector3f(From.M[0][0], From.M[0][1], From.M[0][2])
62 Записывает в TransformRows[1] значение FVector3f(From.M[1][0], From.M[1][1], From.M[1][2])
63 Записывает в TransformRows[2] значение FVector3f(From.M[2][0], From.M[2][1], From.M[2][2])
64 Записывает в Origin значение FVector3f(From.M[3][0], From.M[3][1], From.M[3][2])
65 Возвращает *this
```

<a id="sym-1524978"></a>

## FRenderTransform::operator =

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 68 · function

```
FRenderTransform & FRenderTransform::operator =(const FMatrix44d & From)
```

Границы Ctags · строки 68–76

```
71 Записывает в TransformRows[0] значение FVector3f((float)From.M[0][0], (float)From.M[0][1], (float)From.M[0][2])
72 Записывает в TransformRows[1] значение FVector3f((float)From.M[1][0], (float)From.M[1][1], (float)From.M[1][2])
73 Записывает в TransformRows[2] значение FVector3f((float)From.M[2][0], (float)From.M[2][1], (float)From.M[2][2])
74 Записывает в Origin значение FVector3f((float)From.M[3][0], (float)From.M[3][1], (float)From.M[3][2])
75 Возвращает *this
```

<a id="sym-1524979"></a>

## FRenderTransform::Equals

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 78 · function

```
bool FRenderTransform::Equals(const FRenderTransform & Other,float Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 78–85

```
80 Возвращает TransformRows[0].Equals(Other.TransformRows[0], Tolerance) && TransformRows[1].Equals(Other.TransformRows[1], Tolerance) && TransformRows[2].Equals(Other.TransformRows[2], Tolerance) && Origin.Equals(Other.Origin, Tolerance)
```

<a id="sym-1524980"></a>

## FRenderTransform::ToMatrix44f

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 87 · function

```
FMatrix44f FRenderTransform::ToMatrix44f() const
```

AST с фрагментами · строки 87–120

```
89 Объявляет — FMatrix44f Matrix;
90 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
91   Объявляет — VectorRegister4Float Row0 = VectorSet_W0(VectorLoad(&TransformRows[0].X));
92   Объявляет — VectorRegister4Float Row1 = VectorSet_W0(VectorLoad(&TransformRows[1].X));
93   Объявляет — VectorRegister4Float Row2 = VectorSet_W0(VectorLoad(&TransformRows[2].X));
94   Объявляет — VectorRegister4Float Row3 = MakeVectorRegisterFloat(Origin.X, Origin.Y, Origin.Z, 1.0f);
96   Объявляет — float* RESTRICT Dest = &Matrix.M[0][0];
97   Вызывает VectorStore(Row0, &Dest[0])
98   Вызывает VectorStore(Row1, &Dest[4])
99   Вызывает VectorStore(Row2, &Dest[8])
100   Вызывает VectorStore(Row3, &Dest[12])
101   Ветка препроцессора — #else
102     Записывает в Matrix.M[0][0] значение TransformRows[0].X
103     Записывает в Matrix.M[0][1] значение TransformRows[0].Y
104     Записывает в Matrix.M[0][2] значение TransformRows[0].Z
105     Записывает в Matrix.M[0][3] значение 0.0f
106     Записывает в Matrix.M[1][0] значение TransformRows[1].X
107     Записывает в Matrix.M[1][1] значение TransformRows[1].Y
108     Записывает в Matrix.M[1][2] значение TransformRows[1].Z
109     Записывает в Matrix.M[1][3] значение 0.0f
110     Записывает в Matrix.M[2][0] значение TransformRows[2].X
111     Записывает в Matrix.M[2][1] значение TransformRows[2].Y
112     Записывает в Matrix.M[2][2] значение TransformRows[2].Z
113     Записывает в Matrix.M[2][3] значение 0.0f
114     Записывает в Matrix.M[3][0] значение Origin.X
115     Записывает в Matrix.M[3][1] значение Origin.Y
116     Записывает в Matrix.M[3][2] значение Origin.Z
117     Записывает в Matrix.M[3][3] значение 1.0f
119 Возвращает Matrix
```

<a id="sym-1524981"></a>

## FRenderTransform::ToMatrix

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 122 · function

```
FMatrix FRenderTransform::ToMatrix() const
```

AST · строки 122–125

```
124 Возвращает (FMatrix)ToMatrix44f()
```

<a id="sym-1524982"></a>

## FRenderTransform::To3x4MatrixTranspose

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 127 · function

```
void FRenderTransform::To3x4MatrixTranspose(float * Result) const
```

AST с фрагментами · строки 127–165

```
129 Объявляет — float* RESTRICT Dest = Result;
131 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
132   Объявляет — VectorRegister4Float InRow0 = VectorLoad(&TransformRows[0].X);
133   Объявляет — VectorRegister4Float InRow1 = VectorLoad(&TransformRows[1].X);
134   Объявляет — VectorRegister4Float InRow2 = VectorLoad(&TransformRows[2].X);
135   Объявляет — VectorRegister4Float InRow3 = MakeVectorRegisterFloat(Origin.X, Origin.Y, Origin.Z, 0.0f);
137   Объявляет — VectorRegister4Float Temp0 = VectorCombineLow( InRow0, InRow1);
138   Объявляет — VectorRegister4Float Temp1 = VectorCombineLow( InRow2, InRow3);
139   Объявляет — VectorRegister4Float Temp2 = VectorCombineHigh(InRow0, InRow1);
140   Объявляет — VectorRegister4Float Temp3 = VectorCombineHigh(InRow2, InRow3);
142   Объявляет — VectorRegister4Float Row0, Row1, Row2, Row3;
143   Вызывает VectorDeinterleave(Row0, Row1, Temp0, Temp1)
144   Вызывает VectorDeinterleave(Row2, Row3, Temp2, Temp3)
146   Вызывает VectorStore(Row0, &Dest[0])
147   Вызывает VectorStore(Row1, &Dest[4])
148   Вызывает VectorStore(Row2, &Dest[8])
149   Ветка препроцессора — #else
150     Записывает в Dest[ 0] значение TransformRows[0].X
151     Записывает в Dest[ 1] значение TransformRows[1].X
152     Записывает в Dest[ 2] значение TransformRows[2].X
153     Записывает в Dest[ 3] значение Origin.X
155     Записывает в Dest[ 4] значение TransformRows[0].Y
156     Записывает в Dest[ 5] значение TransformRows[1].Y
157     Записывает в Dest[ 6] значение TransformRows[2].Y
158     Записывает в Dest[ 7] значение Origin.Y
160     Записывает в Dest[ 8] значение TransformRows[0].Z
161     Записывает в Dest[ 9] значение TransformRows[1].Z
162     Записывает в Dest[10] значение TransformRows[2].Z
163     Записывает в Dest[11] значение Origin.Z
```

<a id="sym-1524983"></a>

## FRenderTransform::operator *

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 167 · function

```
FRenderTransform FRenderTransform::operator *(const FRenderTransform & Other) const
```

AST · строки 167–173

```
170 Объявляет — const FMatrix44f LHS = ToMatrix44f();
171 Объявляет — const FMatrix44f RHS = Other.ToMatrix44f();
172 Возвращает (LHS * RHS)
```

<a id="sym-1524984"></a>

## FRenderTransform::operator *

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 175 · function

```
FRenderTransform FRenderTransform::operator *(const FMatrix44f & Other) const
```

AST · строки 175–180

```
178 Объявляет — const FMatrix44f LHS = ToMatrix44f();
179 Возвращает (LHS * Other)
```

<a id="sym-1524985"></a>

## FRenderTransform::RotDeterminant

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 182 · function

```
float FRenderTransform::RotDeterminant() const
```

AST · строки 182–188

```
184 Возвращает TransformRows[0].X * (TransformRows[1].Y * TransformRows[2].Z - TransformRows[1].Z * TransformRows[2].Y) - TransformRows[1].X * (TransformRows[0].Y * TransformRows[2].Z - TransformRows[0].Z * TransformRows[2].Y) + TransformRows[2].X * (TransformRows[0].Y * TransformRows[1].Z - TransformRows[0].Z * TransformRows[1].Y)
```

<a id="sym-1524986"></a>

## FRenderTransform::Inverse

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 190 · function

```
FRenderTransform FRenderTransform::Inverse() const
```

AST · строки 190–194

```
193 Возвращает ToMatrix44f().Inverse()
```

<a id="sym-1524987"></a>

## FRenderTransform::InverseFast

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 196 · function

```
FRenderTransform FRenderTransform::InverseFast() const
```

AST · строки 196–200

```
199 Возвращает ToMatrix44f().InverseFast()
```

<a id="sym-1524988"></a>

## FRenderTransform::GetScale

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 202 · function

```
FVector3f FRenderTransform::GetScale() const
```

AST · строки 202–210

```
205 Объявляет — FVector3f Scale;
206 Записывает в Scale.X значение TransformRows[0].Size()
207 Записывает в Scale.Y значение TransformRows[1].Size()
208 Записывает в Scale.Z значение TransformRows[2].Size()
209 Возвращает Scale
```

<a id="sym-1524989"></a>

## FRenderTransform::IsScaleNonUniform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 212 · function

```
bool FRenderTransform::IsScaleNonUniform() const
```

AST · строки 212–221

```
214 Объявляет — const FVector3f Scale = GetScale();
215 Возвращает ( !FMath::IsNearlyEqual(Scale.X, Scale.Y) || !FMath::IsNearlyEqual(Scale.X, Scale.Z) || !FMath::IsNearlyEqual(Scale.Y, Scale.Z) )
```

<a id="sym-1524990"></a>

## FRenderTransform::Orthogonalize

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 223 · function

```
void FRenderTransform::Orthogonalize()
```

AST · строки 223–242

```
225 Объявляет — FVector3f X = TransformRows[0];
226 Объявляет — FVector3f Y = TransformRows[1];
227 Объявляет — FVector3f Z = TransformRows[2];
229 Если (X.IsZero() || Y.IsZero())
231   Завершает вызов без значения
235 Обновляет Y операцией -= с (Y | X) / (X | X) * X
236 Обновляет Z операцией -= с (Z | X) / (X | X) * X
237 Обновляет Z операцией -= с (Z | Y) / (Y | Y) * Y
239 Записывает в TransformRows[0] значение X
240 Записывает в TransformRows[1] значение Y
241 Записывает в TransformRows[2] значение Z
```

<a id="sym-1524991"></a>

## FRenderTransform::SetIdentity

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 244 · function

```
void FRenderTransform::SetIdentity()
```

AST · строки 244–250

```
246 Записывает в TransformRows[0] значение FVector3f(1.0f, 0.0f, 0.0f)
247 Записывает в TransformRows[1] значение FVector3f(0.0f, 1.0f, 0.0f)
248 Записывает в TransformRows[2] значение FVector3f(0.0f, 0.0f, 1.0f)
249 Записывает в Origin значение FVector3f::ZeroVector
```

<a id="sym-1524992"></a>

## operator <<

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 259 · function

```
FArchive & operator <<(FArchive & Ar,FRenderTransform & T)
```

Границы Ctags · строки 259–266

```
261 Операция — Ar << T.TransformRows[0].X << T.TransformRows[0].Y << T.TransformRows[0].Z
262 Операция — Ar << T.TransformRows[1].X << T.TransformRows[1].Y << T.TransformRows[1].Z
263 Операция — Ar << T.TransformRows[2].X << T.TransformRows[2].Y << T.TransformRows[2].Z
264 Операция — Ar << T.Origin.X << T.Origin.Y << T.Origin.Z
265 Возвращает Ar
```

<a id="sym-1524993"></a>

## FRenderBounds::FRenderBounds

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 277 · function

```
FRenderBounds::FRenderBounds()
```

AST · строки 277–281

```
278 Инициализирует — : Min( MAX_flt, MAX_flt, MAX_flt) , Max(-MAX_flt, -MAX_flt, -MAX_flt)
280 Пустое тело функции.
```

<a id="sym-1524994"></a>

## FRenderBounds::FRenderBounds

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 283 · function

```
FRenderBounds::FRenderBounds(const FVector3f & InMin,const FVector3f & InMax)
```

AST · строки 283–287

```
284 Инициализирует — : Min(InMin) , Max(InMax)
286 Пустое тело функции.
```

<a id="sym-1524995"></a>

## FRenderBounds::FRenderBounds

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 289 · function

```
FRenderBounds::FRenderBounds(const FBox & Box)
```

AST · строки 289–293

```
291 Записывает в Min значение FVector3f(Box.Min)
292 Записывает в Max значение FVector3f(Box.Max)
```

<a id="sym-1524996"></a>

## FRenderBounds::FRenderBounds

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 295 · function

```
FRenderBounds::FRenderBounds(const FBoxSphereBounds & Bounds)
```

AST · строки 295–299

```
297 Записывает в Min значение FVector3f(Bounds.Origin - Bounds.BoxExtent)
298 Записывает в Max значение FVector3f(Bounds.Origin + Bounds.BoxExtent)
```

<a id="sym-1524997"></a>

## FRenderBounds::ToBox

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 301 · function

```
FBox FRenderBounds::ToBox() const
```

AST · строки 301–304

```
303 Возвращает FBox(FVector(Min), FVector(Max))
```

<a id="sym-1524998"></a>

## FRenderBounds::ToBoxSphereBounds

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 306 · function

```
FBoxSphereBounds FRenderBounds::ToBoxSphereBounds() const
```

AST · строки 306–309

```
308 Возвращает FBoxSphereBounds(ToBox())
```

<a id="sym-1524999"></a>

## FRenderBounds::operator ==

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 311 · prototype

```
bool FRenderBounds::operator ==(const FRenderBounds & Other) const
```

Явное объявление · строки 311–311

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1525000"></a>

## FRenderBounds::operator =

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 313 · function

```
FRenderBounds & FRenderBounds::operator =(const FVector3f & Other)
```

Границы Ctags · строки 313–318

```
315 Записывает в Min значение Other
316 Записывает в Max значение Other
317 Возвращает *this
```


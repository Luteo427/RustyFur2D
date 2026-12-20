# Записи 57001–58000

[По модулям](README.md) · [Предыдущий том](symbols-0057.md) · [Следующий том](symbols-0059.md)

<a id="sym-57001"></a>

## FOptimusMorphTargetDataProviderProxy::GatherPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceMorphTarget.h, строка 68 · prototype

```
void FOptimusMorphTargetDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0057.md#sym-56984)

<a id="sym-57002"></a>

## FOptimusMorphTargetDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceMorphTarget.h, строка 69 · prototype

```
void FOptimusMorphTargetDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0057.md#sym-56985)

<a id="sym-57003"></a>

## UOptimusRawBufferDataInterface::GetComponentSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 20 · function

```
const UOptimusComponentSource * UOptimusRawBufferDataInterface::GetComponentSource() const
```

AST · строки 20–27

```
22 Если (const UOptimusComponentSourceBinding* ComponentSourceBindingPtr = ComponentSourceBinding.Get())
24   Возвращает ComponentSourceBindingPtr->GetComponentSource()
26 Возвращает nullptr
```

<a id="sym-57004"></a>

## UOptimusRawBufferDataInterface::SupportsAtomics

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 29 · function

```
bool UOptimusRawBufferDataInterface::SupportsAtomics() const
```

AST · строки 29–41

```
31 Объявляет — TArray<FOptimusDataTypeHandle> Types = FOptimusDataTypeRegistry::Get().GetAllTypesWithAtomicSupport();
32 Перебор — for (FOptimusDataTypeHandle Type : Types)
34   Если (Type->ShaderValueType == ValueType)
36     Возвращает true
40 Возвращает false
```

<a id="sym-57005"></a>

## UOptimusRawBufferDataInterface::GetRawType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 43 · function

```
FString UOptimusRawBufferDataInterface::GetRawType() const
```

AST · строки 43–52

```
47 Если (ValueType->DimensionType == EShaderFundamentalDimensionType::Vector && ValueType->VectorElemCount == 3)
49   Возвращает FShaderValueType::Get(ValueType->Type)->ToString()
51 Возвращает {}
```

<a id="sym-57006"></a>

## UOptimusRawBufferDataInterface::GetRawStride

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 54 · function

```
int32 UOptimusRawBufferDataInterface::GetRawStride() const
```

AST · строки 54–63

```
58 Если (ValueType->DimensionType == EShaderFundamentalDimensionType::Vector && ValueType->VectorElemCount == 3)
60   Возвращает 4
62 Возвращает 0
```

<a id="sym-57007"></a>

## UOptimusRawBufferDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 65 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusRawBufferDataInterface::GetPinDefinitions() const
```

AST · строки 65–72

```
68 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
69 Вызывает Defs.Add({"ValueIn", "ReadValue", DataDomain.DimensionNames[0], "ReadNumValues"})
70 Вызывает Defs.Add({"ValueOut", "WriteValue", DataDomain.DimensionNames[0], "ReadNumValues"})
71 Возвращает Defs
```

<a id="sym-57008"></a>

## UOptimusRawBufferDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 74 · function

```
TSubclassOf<UActorComponent> UOptimusRawBufferDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USceneComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает USceneComponent::StaticClass()
```

<a id="sym-57009"></a>

## UOptimusRawBufferDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 79 · function

```
void UOptimusRawBufferDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 79–95

```
82 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumValues")) .AddReturnType(EShaderFundamentalType::Uint)
86 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValue")) .AddReturnType(ValueType) .AddParam(EShaderFundamentalType::Uint)
91 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueUAV")) .AddReturnType(ValueType) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-57010"></a>

## UOptimusRawBufferDataInterface::GetSupportedOutputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 97 · function

```
void UOptimusRawBufferDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 97–122

```
100 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteValue")) .AddParam(EShaderFundamentalType::Uint) .AddParam(ValueType)
105 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteAtomicAdd")) .AddReturnType(ValueType) .AddParam(EShaderFundamentalType::Uint) .AddParam(ValueType)
111 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteAtomicMin")) .AddReturnType(ValueType) .AddParam(EShaderFundamentalType::Uint) .AddParam(ValueType)
117 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteAtomicMax")) .AddReturnType(ValueType) .AddParam(EShaderFundamentalType::Uint) .AddParam(ValueType)
```

<a id="sym-57011"></a>

## UOptimusRawBufferDataInterface::GetReadValueInputIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 124 · function

```
int32 UOptimusRawBufferDataInterface::GetReadValueInputIndex(EOptimusBufferReadType ReadType)
```

AST · строки 124–127

```
126 Возвращает (int32)ReadType
```

<a id="sym-57012"></a>

## UOptimusRawBufferDataInterface::GetWriteValueOutputIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 129 · function

```
int32 UOptimusRawBufferDataInterface::GetWriteValueOutputIndex(EOptimusBufferWriteType WriteType)
```

AST · строки 129–132

```
131 Возвращает (int32)WriteType
```

<a id="sym-57013"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 135 · function

```
FTransientBufferDataInterfaceParameters, SHADER_PARAMETER(uint32,BufferSize)
```

Границы Ctags · строки 135–143

```
142 Вызывает InOutBuilder.AddNestedStruct<FTransientBufferDataInterfaceParameters>(UID)
```

<a id="sym-57014"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 146 · function

```
FImplicitPersistentBufferDataInterfaceParameters, SHADER_PARAMETER(uint32,BufferSize)
```

Границы Ctags · строки 146–155

```
154 Вызывает InOutBuilder.AddNestedStruct<FImplicitPersistentBufferDataInterfaceParameters>(UID)
```

<a id="sym-57015"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 158 · function

```
FPersistentBufferDataInterfaceParameters, SHADER_PARAMETER(uint32,BufferSize)
```

Границы Ctags · строки 158–165

```
164 Вызывает InOutBuilder.AddNestedStruct<FPersistentBufferDataInterfaceParameters>(UID)
```

<a id="sym-57016"></a>

## UOptimusRawBufferDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 169 · function

```
TCHAR const * UOptimusRawBufferDataInterface::GetShaderVirtualPath() const
```

AST · строки 169–172

```
171 Возвращает TemplateFilePath
```

<a id="sym-57017"></a>

## UOptimusRawBufferDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 174 · function

```
void UOptimusRawBufferDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 174–177

```
176 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57018"></a>

## UOptimusRawBufferDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 179 · function

```
void UOptimusRawBufferDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 179–198

```
181 Объявляет — const FString PublicType = ValueType->ToString();
182 Объявляет — const FString RawType = GetRawType();
183 Объявляет — const bool bUseRawType = !RawType.IsEmpty();
185 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, { TEXT("PublicType"), PublicType }, { TEXT("BufferType"), bUseRawType ? RawType : PublicType }, { TEXT("BufferTypeRaw"), bUseRawType }, { TEXT("SupportAtomic"), SupportsAtomics() ? 1 : 0 }, { TEXT("SplitReadWrite"), UseSplitBuffers() ? 1 : 0 }, };
195 Объявляет — FString TemplateFile;
196 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
197 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57019"></a>

## UOptimusTransientBufferDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 200 · function

```
FString UOptimusTransientBufferDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Transient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает TEXT("Transient")
```

<a id="sym-57020"></a>

## UOptimusTransientBufferDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 205 · function

```
UComputeDataProvider * UOptimusTransientBufferDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 205–212

```
209 Объявляет — UOptimusTransientBufferDataProvider *Provider = CreateProvider<UOptimusTransientBufferDataProvider>(InBinding);
210 Записывает в Provider->bZeroInitForAtomicWrites значение bZeroInitForAtomicWrites
211 Возвращает Provider
```

<a id="sym-57021"></a>

## UOptimusImplicitPersistentBufferDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 215 · function

```
FString UOptimusImplicitPersistentBufferDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "ImplicitPersistent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает TEXT("ImplicitPersistent")
```

<a id="sym-57022"></a>

## UOptimusImplicitPersistentBufferDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 220 · function

```
UComputeDataProvider * UOptimusImplicitPersistentBufferDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 220–227

```
223 Объявляет — UOptimusImplicitPersistentBufferDataProvider *Provider = CreateProvider<UOptimusImplicitPersistentBufferDataProvider>(InBinding);
224 Записывает в Provider->DataInterfaceName значение this->GetFName()
225 Записывает в Provider->bZeroInitForAtomicWrites значение bZeroInitForAtomicWrites
226 Возвращает Provider
```

<a id="sym-57023"></a>

## UOptimusPersistentBufferDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 230 · function

```
FString UOptimusPersistentBufferDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Persistent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает TEXT("Persistent")
```

<a id="sym-57024"></a>

## UOptimusPersistentBufferDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 236 · function

```
UComputeDataProvider * UOptimusPersistentBufferDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 236–245

```
240 Объявляет — UOptimusPersistentBufferDataProvider *Provider = CreateProvider<UOptimusPersistentBufferDataProvider>(InBinding);
242 Записывает в Provider->ResourceName значение ResourceName
244 Возвращает Provider
```

<a id="sym-57025"></a>

## UOptimusRawBufferDataProvider::GetLodAndInvocationElementCounts

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 248 · function

```
bool UOptimusRawBufferDataProvider::GetLodAndInvocationElementCounts(int32 & OutLodIndex,TArray<int32> & OutInvocationElementCounts) const
```

AST · строки 248–268

```
253 Объявляет — const UOptimusComponentSource* ComponentSourcePtr = ComponentSource.Get();
254 Если (!ComponentSourcePtr)
256   Возвращает false
259 Объявляет — const UActorComponent* ComponentPtr = Component.Get();
260 Если (!ComponentPtr)
262   Возвращает false
265 Записывает в OutLodIndex значение ComponentSourcePtr->GetLodIndex(ComponentPtr)
267 Возвращает Optimus::EvaluateExecutionDomainExpressionParseResult(DataDomainExpressionParseResult, ComponentSource, Component, OutInvocationElementCounts)
```

<a id="sym-57026"></a>

## UOptimusTransientBufferDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 270 · function

```
FComputeDataProviderRenderProxy * UOptimusTransientBufferDataProvider::GetRenderProxy()
```

AST · строки 270–281

```
272 Объявляет — int32 LodIndex;
273 Объявляет — TArray<int32> InvocationCounts;
275 Если (!GetLodAndInvocationElementCounts(LodIndex, InvocationCounts))
277   Вызывает InvocationCounts.Reset()
280 Возвращает new FOptimusTransientBufferDataProviderProxy(InvocationCounts, ElementStride, RawStride, bZeroInitForAtomicWrites)
```

<a id="sym-57027"></a>

## UOptimusImplicitPersistentBufferDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 283 · function

```
FComputeDataProviderRenderProxy * UOptimusImplicitPersistentBufferDataProvider::GetRenderProxy()
```

AST · строки 283–298

```
285 Объявляет — int32 LodIndex;
286 Объявляет — TArray<int32> InvocationCounts;
288 Если (!GetLodAndInvocationElementCounts(LodIndex, InvocationCounts))
290   Вызывает InvocationCounts.Reset()
293 Возвращает new FOptimusImplicitPersistentBufferDataProviderProxy( InvocationCounts, ElementStride, RawStride, bZeroInitForAtomicWrites, BufferPool, DataInterfaceName, LodIndex)
```

<a id="sym-57028"></a>

## UOptimusPersistentBufferDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 301 · function

```
FComputeDataProviderRenderProxy * UOptimusPersistentBufferDataProvider::GetRenderProxy()
```

AST · строки 301–311

```
303 Объявляет — int32 LodIndex = 0;
304 Объявляет — TArray<int32> InvocationCounts;
305 Если (!GetLodAndInvocationElementCounts(LodIndex, InvocationCounts))
307   Вызывает InvocationCounts.Reset()
310 Возвращает new FOptimusPersistentBufferDataProviderProxy(InvocationCounts, ElementStride, RawStride, BufferPool, ResourceName, LodIndex)
```

<a id="sym-57029"></a>

## FOptimusTransientBufferDataProviderProxy::FOptimusTransientBufferDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 314 · function

```
FOptimusTransientBufferDataProviderProxy::FOptimusTransientBufferDataProviderProxy(TArray<int32> InInvocationElementCounts,int32 InElementStride,int32 InRawStride,bool bInZeroInitForAtomicWrites)
```

AST · строки 314–330

```
319 Инициализирует — : InvocationElementCounts(InInvocationElementCounts), TotalElementCount(0), ElementStride(InElementStride), RawStride(InRawStride), bZeroInitForAtomicWrites(bInZeroInitForAtomicWrites)
326 Перебор — for (int32 NumElements : InvocationElementCounts)
328   Обновляет TotalElementCount операцией += с NumElements
```

<a id="sym-57030"></a>

## FOptimusTransientBufferDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 332 · function

```
bool FOptimusTransientBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 332–345

```
334 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
336   Возвращает false
339 Если (TotalElementCount <= 0)
341   Возвращает false
344 Возвращает true
```

<a id="sym-57031"></a>

## FOptimusTransientBufferDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 347 · function

```
void FOptimusTransientBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 347–362

```
350 Вызывает check(RawStride == 0 || ElementStride % RawStride == 0)
351 Объявляет — const int32 Stride = RawStride ? RawStride : ElementStride;
352 Объявляет — const int32 ElementStrideMultiplier = RawStride ? ElementStride / RawStride : 1;
354 Записывает в Buffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(Stride, TotalElementCount * ElementStrideMultiplier), TEXT("TransientBuffer"), ERDGBufferFlags::None)
355 Записывает в BufferSRV значение GraphBuilder.CreateSRV(Buffer)
356 Записывает в BufferUAV значение GraphBuilder.CreateUAV(Buffer, ERDGUnorderedAccessViewFlags::SkipBarrier)
358 Если (bZeroInitForAtomicWrites)
360   Вызывает AddClearUAVPass(GraphBuilder, BufferUAV, 0)
```

<a id="sym-57032"></a>

## FOptimusTransientBufferDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 364 · function

```
void FOptimusTransientBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 364–374

```
366 Объявляет — TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
367 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
369   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
370   Записывает в Parameters.BufferSize значение TotalElementCount
371   Записывает в Parameters.BufferSRV значение BufferSRV
372   Записывает в Parameters.BufferUAV значение BufferUAV
```

<a id="sym-57033"></a>

## FOptimusImplicitPersistentBufferDataProviderProxy::FOptimusImplicitPersistentBufferDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 376 · function

```
FOptimusImplicitPersistentBufferDataProviderProxy::FOptimusImplicitPersistentBufferDataProviderProxy(TArray<int32> InInvocationElementCounts,int32 InElementStride,int32 InRawStride,bool bInZeroInitForAtomicWrites,TSharedPtr<FOptimusPersistentBufferPool> InBufferPool,FName InDataInterfaceName,int32 InLODIndex)
```

AST · строки 376–398

```
384 Инициализирует — : InvocationElementCounts(InInvocationElementCounts), TotalElementCount(0), ElementStride(InElementStride), RawStride(InRawStride), bZeroInitForAtomicWrites(bInZeroInitForAtomicWrites), BufferPool(InBufferPool), DataInterfaceName(InDataInterfaceName), LODIndex(InLODIndex)
394 Перебор — for (int32 NumElements : InvocationElementCounts)
396   Обновляет TotalElementCount операцией += с NumElements
```

<a id="sym-57034"></a>

## FOptimusImplicitPersistentBufferDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 400 · function

```
bool FOptimusImplicitPersistentBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 400–418

```
402 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
404   Возвращает false
407 Если (TotalElementCount <= 0)
409   Возвращает false
412 Если (DataInterfaceName == NAME_None)
414   Возвращает false
417 Возвращает true
```

<a id="sym-57035"></a>

## FOptimusImplicitPersistentBufferDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 420 · function

```
void FOptimusImplicitPersistentBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 420–438

```
422 Объявляет — TArray<int32> Count;
423 Вызывает Count.Add(TotalElementCount)
424 Объявляет — TArray<FRDGBufferRef> Buffers;
425 Объявляет — bool bJustAllocated = false;
426 Вызывает BufferPool->GetImplicitPersistentBuffers(GraphBuilder, DataInterfaceName, LODIndex, ElementStride, RawStride, Count, Buffers, bJustAllocated)
428 Вызывает ensure(Buffers.Num() == 1)
429 Записывает в Buffer значение Buffers[0]
431 Записывает в BufferSRV значение GraphBuilder.CreateSRV(Buffer)
432 Записывает в BufferUAV значение GraphBuilder.CreateUAV(Buffer, ERDGUnorderedAccessViewFlags::SkipBarrier)
434 Если (bZeroInitForAtomicWrites && bJustAllocated)
436   Вызывает AddClearUAVPass(GraphBuilder, BufferUAV, 0)
```

<a id="sym-57036"></a>

## FOptimusImplicitPersistentBufferDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 440 · function

```
void FOptimusImplicitPersistentBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 440–450

```
442 Объявляет — TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
443 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
445   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
446   Записывает в Parameters.BufferSize значение TotalElementCount
447   Записывает в Parameters.BufferSRV значение BufferSRV
448   Записывает в Parameters.BufferUAV значение BufferUAV
```

<a id="sym-57037"></a>

## FOptimusPersistentBufferDataProviderProxy::FOptimusPersistentBufferDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 453 · function

```
FOptimusPersistentBufferDataProviderProxy::FOptimusPersistentBufferDataProviderProxy(TArray<int32> InInvocationElementCounts,int32 InElementStride,int32 InRawStride,TSharedPtr<FOptimusPersistentBufferPool> InBufferPool,FName InResourceName,int32 InLODIndex)
```

AST · строки 453–473

```
460 Инициализирует — : InvocationElementCounts(InInvocationElementCounts), TotalElementCount(0), ElementStride(InElementStride), RawStride(InRawStride), BufferPool(InBufferPool), ResourceName(InResourceName), LODIndex(InLODIndex)
469 Перебор — for (int32 NumElements : InvocationElementCounts)
471   Обновляет TotalElementCount операцией += с NumElements
```

<a id="sym-57038"></a>

## FOptimusPersistentBufferDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 475 · function

```
bool FOptimusPersistentBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 475–488

```
477 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
479   Возвращает false
482 Если (TotalElementCount <= 0)
484   Возвращает false
487 Возвращает true
```

<a id="sym-57039"></a>

## FOptimusPersistentBufferDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 490 · function

```
void FOptimusPersistentBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 490–509

```
492 Объявляет — TArray<int32> Count;
493 Вызывает Count.Add(TotalElementCount)
494 Объявляет — TArray<FRDGBufferRef> Buffers;
495 Объявляет — bool bJustAllocated = false;
496 Вызывает BufferPool->GetResourceBuffers(GraphBuilder, ResourceName, LODIndex, ElementStride, RawStride, Count, Buffers, bJustAllocated)
498 Вызывает ensure(Buffers.Num() == 1)
499 Записывает в Buffer значение Buffers[0]
504 Вызывает BufferUAVs.Reserve(InAllocationData.NumGraphKernels)
505 Цикл — for (int32 BufferIndex = 0; BufferIndex < InAllocationData.NumGraphKernels; ++BufferIndex)
507   Вызывает BufferUAVs.Add(GraphBuilder.CreateUAV(Buffer, ERDGUnorderedAccessViewFlags::SkipBarrier))
```

<a id="sym-57040"></a>

## FOptimusPersistentBufferDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.cpp, строка 511 · function

```
void FOptimusPersistentBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 511–520

```
513 Объявляет — TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
514 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
516   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
517   Записывает в Parameters.BufferSize значение TotalElementCount
518   Записывает в Parameters.BufferUAV значение BufferUAVs[InDispatchData.GraphKernelIndex]
```

<a id="sym-57041"></a>

## UOptimusRawBufferDataInterface::GetReadValueInputIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 51 · prototype

```
UE_API int32 UOptimusRawBufferDataInterface::GetReadValueInputIndex(EOptimusBufferReadType ReadType=EOptimusBufferReadType::Default)
```

[Разбор связанной реализации](symbols-0058.md#sym-57011)

<a id="sym-57042"></a>

## UOptimusRawBufferDataInterface::GetWriteValueOutputIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 52 · prototype

```
UE_API int32 UOptimusRawBufferDataInterface::GetWriteValueOutputIndex(EOptimusBufferWriteType WriteType)
```

[Разбор связанной реализации](symbols-0058.md#sym-57012)

<a id="sym-57043"></a>

## UOptimusRawBufferDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 55 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UOptimusRawBufferDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57007)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57044"></a>

## UOptimusRawBufferDataInterface::IsVisible

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 56 · function

```
bool UOptimusRawBufferDataInterface::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-57045"></a>

## UOptimusRawBufferDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 57 · prototype

```
UE_API TSubclassOf<UActorComponent> UOptimusRawBufferDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57008)

<a id="sym-57046"></a>

## UOptimusRawBufferDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 61 · prototype

```
UE_API void UOptimusRawBufferDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57009)

Комментарий исходника

```
~ Begin UComputeDataInterface Interface
```

<a id="sym-57047"></a>

## UOptimusRawBufferDataInterface::GetSupportedOutputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 62 · prototype

```
UE_API void UOptimusRawBufferDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57010)

<a id="sym-57048"></a>

## UOptimusRawBufferDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 63 · prototype

```
UE_API TCHAR const * UOptimusRawBufferDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57016)

<a id="sym-57049"></a>

## UOptimusRawBufferDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 64 · prototype

```
UE_API void UOptimusRawBufferDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57017)

<a id="sym-57050"></a>

## UOptimusRawBufferDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 65 · prototype

```
UE_API void UOptimusRawBufferDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57018)

<a id="sym-57051"></a>

## UOptimusRawBufferDataInterface::UseSplitBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 84 · function

```
bool UOptimusRawBufferDataInterface::UseSplitBuffers() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-57052"></a>

## UOptimusRawBufferDataInterface::GetRawStride

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 86 · prototype

```
UE_API int32 UOptimusRawBufferDataInterface::GetRawStride() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57006)

<a id="sym-57053"></a>

## UOptimusRawBufferDataInterface::CreateProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 89 · function

```
U * UOptimusRawBufferDataInterface::CreateProvider(TObjectPtr<UObject> InBinding) const
```

AST · строки 89–101

```
91 Объявляет — U *Provider = NewObject<U>();
92 Если (UActorComponent* Component = Cast<UActorComponent>(InBinding))
94   Записывает в Provider->Component значение Component
95   Записывает в Provider->ComponentSource значение GetComponentSource()
96   Записывает в Provider->ElementStride значение ValueType->GetResourceElementSize()
97   Записывает в Provider->RawStride значение GetRawStride()
98   Записывает в Provider->DataDomainExpressionParseResult значение Optimus::ParseExecutionDomainExpression(DataDomain.AsExpression().Get({}), Provider->ComponentSource)
100 Возвращает Provider
```

<a id="sym-57054"></a>

## UOptimusRawBufferDataInterface::GetComponentSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 106 · prototype

```
UE_API const UOptimusComponentSource * UOptimusRawBufferDataInterface::GetComponentSource() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57003)

<a id="sym-57055"></a>

## UOptimusRawBufferDataInterface::SupportsAtomics

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 107 · prototype

```
UE_API bool UOptimusRawBufferDataInterface::SupportsAtomics() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57004)

<a id="sym-57056"></a>

## UOptimusRawBufferDataInterface::GetRawType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 108 · prototype

```
UE_API FString UOptimusRawBufferDataInterface::GetRawType() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57005)

<a id="sym-57057"></a>

## UOptimusTransientBufferDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 120 · prototype

```
UE_API FString UOptimusTransientBufferDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57019)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57058"></a>

## UOptimusTransientBufferDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 124 · function

```
TCHAR const * UOptimusTransientBufferDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "TransientBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает TEXT("TransientBuffer")
```

<a id="sym-57059"></a>

## UOptimusTransientBufferDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 125 · function

```
bool UOptimusTransientBufferDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-57060"></a>

## UOptimusTransientBufferDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 126 · prototype

```
UE_API void UOptimusTransientBufferDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57061"></a>

## UOptimusTransientBufferDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 127 · prototype

```
UE_API UComputeDataProvider * UOptimusTransientBufferDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57020)

<a id="sym-57062"></a>

## UOptimusImplicitPersistentBufferDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 142 · prototype

```
UE_API FString UOptimusImplicitPersistentBufferDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57021)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57063"></a>

## UOptimusImplicitPersistentBufferDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 147 · function

```
TCHAR const * UOptimusImplicitPersistentBufferDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "ImplicitPersistentBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает TEXT("ImplicitPersistentBuffer")
```

<a id="sym-57064"></a>

## UOptimusImplicitPersistentBufferDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 148 · function

```
bool UOptimusImplicitPersistentBufferDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–148

```
148 Возвращает true
```

<a id="sym-57065"></a>

## UOptimusImplicitPersistentBufferDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 149 · prototype

```
UE_API void UOptimusImplicitPersistentBufferDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57066"></a>

## UOptimusImplicitPersistentBufferDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 150 · prototype

```
UE_API UComputeDataProvider * UOptimusImplicitPersistentBufferDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57022)

<a id="sym-57067"></a>

## UOptimusPersistentBufferDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 167 · prototype

```
UE_API FString UOptimusPersistentBufferDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57023)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57068"></a>

## UOptimusPersistentBufferDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 171 · function

```
TCHAR const * UOptimusPersistentBufferDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PersistentBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает TEXT("PersistentBuffer")
```

<a id="sym-57069"></a>

## UOptimusPersistentBufferDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 172 · function

```
bool UOptimusPersistentBufferDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-57070"></a>

## UOptimusPersistentBufferDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 173 · prototype

```
UE_API void UOptimusPersistentBufferDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57071"></a>

## UOptimusPersistentBufferDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 174 · prototype

```
UE_API UComputeDataProvider * UOptimusPersistentBufferDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57024)

<a id="sym-57072"></a>

## UOptimusPersistentBufferDataInterface::UseSplitBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 182 · function

```
bool UOptimusPersistentBufferDataInterface::UseSplitBuffers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–182

```
182 Возвращает false
```

<a id="sym-57073"></a>

## UOptimusRawBufferDataProvider::GetLodAndInvocationElementCounts

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 198 · prototype

```
UE_API bool UOptimusRawBufferDataProvider::GetLodAndInvocationElementCounts(int32 & OutLodIndex,TArray<int32> & OutInvocationElementCounts) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57025)

Комментарий исходника

```
Helper function to calculate the element count for each section invocation of the given skinned/skeletal mesh
 object and a data domain. Uses the execution domains to compute the information. Returns false if the
 data domain is not valid for computation.
```

<a id="sym-57074"></a>

## UOptimusTransientBufferDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 224 · prototype

```
UE_API FComputeDataProviderRenderProxy * UOptimusTransientBufferDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57026)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57075"></a>

## UOptimusImplicitPersistentBufferDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 241 · prototype

```
UE_API FComputeDataProviderRenderProxy * UOptimusImplicitPersistentBufferDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57027)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57076"></a>

## UOptimusImplicitPersistentBufferDataProvider::SetBufferPool

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 245 · function

```
void UOptimusImplicitPersistentBufferDataProvider::SetBufferPool(TSharedPtr<FOptimusPersistentBufferPool> InBufferPool)
```

Выполняет присваивание BufferPool из InBufferPool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в BufferPool значение InBufferPool
```

<a id="sym-57077"></a>

## UOptimusPersistentBufferDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 268 · prototype

```
UE_API FComputeDataProviderRenderProxy * UOptimusPersistentBufferDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57028)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57078"></a>

## UOptimusPersistentBufferDataProvider::SetBufferPool

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 272 · function

```
void UOptimusPersistentBufferDataProvider::SetBufferPool(TSharedPtr<FOptimusPersistentBufferPool> InBufferPool)
```

Выполняет присваивание BufferPool из InBufferPool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–272

```
272 Записывает в BufferPool значение InBufferPool
```

<a id="sym-57079"></a>

## FOptimusTransientBufferDataProviderProxy::FOptimusTransientBufferDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 289 · prototype

```
FOptimusTransientBufferDataProviderProxy::FOptimusTransientBufferDataProviderProxy(TArray<int32> InInvocationElementCounts,int32 InElementStride,int32 InRawStride,bool bInZeroInitForAtomicWrites)
```

[Разбор связанной реализации](symbols-0058.md#sym-57029)

<a id="sym-57080"></a>

## FOptimusTransientBufferDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 297 · prototype

```
bool FOptimusTransientBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57030)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57081"></a>

## FOptimusTransientBufferDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 298 · prototype

```
void FOptimusTransientBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57031)

<a id="sym-57082"></a>

## FOptimusTransientBufferDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 299 · prototype

```
void FOptimusTransientBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57032)

<a id="sym-57083"></a>

## FOptimusImplicitPersistentBufferDataProviderProxy::FOptimusImplicitPersistentBufferDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 320 · prototype

```
FOptimusImplicitPersistentBufferDataProviderProxy::FOptimusImplicitPersistentBufferDataProviderProxy(TArray<int32> InInvocationElementCounts,int32 InElementStride,int32 InRawStride,bool bInZeroInitForAtomicWrites,TSharedPtr<FOptimusPersistentBufferPool> InBufferPool,FName InDataInterfaceName,int32 InLODIndex)
```

[Разбор связанной реализации](symbols-0058.md#sym-57033)

<a id="sym-57084"></a>

## FOptimusImplicitPersistentBufferDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 331 · prototype

```
bool FOptimusImplicitPersistentBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57034)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57085"></a>

## FOptimusImplicitPersistentBufferDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 332 · prototype

```
void FOptimusImplicitPersistentBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57035)

<a id="sym-57086"></a>

## FOptimusImplicitPersistentBufferDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 333 · prototype

```
void FOptimusImplicitPersistentBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57036)

<a id="sym-57087"></a>

## FOptimusPersistentBufferDataProviderProxy::FOptimusPersistentBufferDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 358 · prototype

```
FOptimusPersistentBufferDataProviderProxy::FOptimusPersistentBufferDataProviderProxy(TArray<int32> InInvocationElementCounts,int32 InElementStride,int32 InRawStride,TSharedPtr<FOptimusPersistentBufferPool> InBufferPool,FName InResourceName,int32 InLODIndex)
```

[Разбор связанной реализации](symbols-0058.md#sym-57037)

<a id="sym-57088"></a>

## FOptimusPersistentBufferDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 368 · prototype

```
bool FOptimusPersistentBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57038)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57089"></a>

## FOptimusPersistentBufferDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 369 · prototype

```
void FOptimusPersistentBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57039)

<a id="sym-57090"></a>

## FOptimusPersistentBufferDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceRawBuffer.h, строка 370 · prototype

```
void FOptimusPersistentBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57040)

<a id="sym-57091"></a>

## UOptimusSceneDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 16 · function

```
FString UOptimusSceneDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Scene Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("Scene Data")
```

<a id="sym-57092"></a>

## UOptimusSceneDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 21 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSceneDataInterface::GetPinDefinitions() const
```

AST · строки 21–28

```
23 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
24 Вызывает Defs.Add({"GameTime", "ReadGameTime"})
25 Вызывает Defs.Add({"GameTimeDelta", "ReadGameTimeDelta"})
26 Вызывает Defs.Add({"FrameNumber", "ReadFrameNumber"})
27 Возвращает Defs
```

<a id="sym-57093"></a>

## UOptimusSceneDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 31 · function

```
TSubclassOf<UActorComponent> UOptimusSceneDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USceneComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает USceneComponent::StaticClass()
```

<a id="sym-57094"></a>

## UOptimusSceneDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 37 · function

```
void UOptimusSceneDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 37–50

```
39 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadGameTime")) .AddReturnType(EShaderFundamentalType::Float)
43 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadGameTimeDelta")) .AddReturnType(EShaderFundamentalType::Float)
47 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadFrameNumber")) .AddReturnType(EShaderFundamentalType::Uint)
```

<a id="sym-57095"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 53 · function

```
FSceneDataInterfaceParameters, SHADER_PARAMETER(float,GameTime)
```

Границы Ctags · строки 53–61

```
60 Вызывает InOutBuilder.AddNestedStruct<FSceneDataInterfaceParameters>(UID)
```

<a id="sym-57096"></a>

## UOptimusSceneDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 65 · function

```
TCHAR const * UOptimusSceneDataInterface::GetShaderVirtualPath() const
```

AST · строки 65–68

```
67 Возвращает TemplateFilePath
```

<a id="sym-57097"></a>

## UOptimusSceneDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 70 · function

```
void UOptimusSceneDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 70–73

```
72 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57098"></a>

## UOptimusSceneDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 75 · function

```
void UOptimusSceneDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 75–85

```
77 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
82 Объявляет — FString TemplateFile;
83 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
84 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57099"></a>

## UOptimusSceneDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 87 · function

```
UComputeDataProvider * UOptimusSceneDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 87–92

```
89 Объявляет — UOptimusSceneDataProvider* Provider = NewObject<UOptimusSceneDataProvider>();
90 Записывает в Provider->SceneComponent значение Cast<USceneComponent>(InBinding)
91 Возвращает Provider
```

<a id="sym-57100"></a>

## UOptimusSceneDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 95 · function

```
FComputeDataProviderRenderProxy * UOptimusSceneDataProvider::GetRenderProxy()
```

AST · строки 95–98

```
97 Возвращает new FOptimusSceneDataProviderProxy(SceneComponent.Get())
```

<a id="sym-57101"></a>

## FOptimusSceneDataProviderProxy::FOptimusSceneDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 101 · function

```
FOptimusSceneDataProviderProxy::FOptimusSceneDataProviderProxy(USceneComponent * SceneComponent)
```

AST · строки 101–116

```
103 Записывает в bIsValid значение SceneComponent != nullptr
105 Объявляет — bool bUseSceneTime = bIsValid;
106 Ветка препроцессора — #if WITH_EDITOR
108   Если (GIsEditor && bUseSceneTime)
110     Записывает в bUseSceneTime значение SceneComponent->GetWorld() != nullptr && SceneComponent->GetWorld()->WorldType != EWorldType::Editor
113 Записывает в GameTime значение bUseSceneTime ? SceneComponent->GetWorld()->TimeSeconds : 0
114 Записывает в GameTimeDelta значение bUseSceneTime ? SceneComponent->GetWorld()->DeltaTimeSeconds : 0
115 Записывает в FrameNumber значение bUseSceneTime ? SceneComponent->GetScene()->GetFrameNumber() : 0
```

<a id="sym-57102"></a>

## FOptimusSceneDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 118 · function

```
bool FOptimusSceneDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 118–126

```
120 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
122   Возвращает false
125 Возвращает bIsValid
```

<a id="sym-57103"></a>

## FOptimusSceneDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.cpp, строка 128 · function

```
void FOptimusSceneDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 128–138

```
130 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
131 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
133   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
134   Записывает в Parameters.GameTime значение GameTime
135   Записывает в Parameters.GameTimeDelta значение GameTimeDelta
136   Записывает в Parameters.FrameNumber значение FrameNumber
```

<a id="sym-57104"></a>

## UOptimusSceneDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 20 · prototype

```
FString UOptimusSceneDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57091)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57105"></a>

## UOptimusSceneDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 21 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusSceneDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57092)

<a id="sym-57106"></a>

## UOptimusSceneDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 22 · prototype

```
TSubclassOf<UActorComponent> UOptimusSceneDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57093)

<a id="sym-57107"></a>

## UOptimusSceneDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 26 · function

```
TCHAR const * UOptimusSceneDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "Scene". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("Scene")
```

<a id="sym-57108"></a>

## UOptimusSceneDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 27 · function

```
bool UOptimusSceneDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-57109"></a>

## UOptimusSceneDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 28 · prototype

```
void UOptimusSceneDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57094)

<a id="sym-57110"></a>

## UOptimusSceneDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 29 · prototype

```
void UOptimusSceneDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57111"></a>

## UOptimusSceneDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 30 · prototype

```
TCHAR const * UOptimusSceneDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57096)

<a id="sym-57112"></a>

## UOptimusSceneDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 31 · prototype

```
void UOptimusSceneDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57097)

<a id="sym-57113"></a>

## UOptimusSceneDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 32 · prototype

```
void UOptimusSceneDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57098)

<a id="sym-57114"></a>

## UOptimusSceneDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 33 · prototype

```
UComputeDataProvider * UOptimusSceneDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57099)

<a id="sym-57115"></a>

## UOptimusSceneDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 50 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSceneDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57100)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57116"></a>

## FOptimusSceneDataProviderProxy::FOptimusSceneDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 57 · prototype

```
FOptimusSceneDataProviderProxy::FOptimusSceneDataProviderProxy(USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57101)

<a id="sym-57117"></a>

## FOptimusSceneDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 60 · prototype

```
bool FOptimusSceneDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57102)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57118"></a>

## FOptimusSceneDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceScene.h, строка 61 · prototype

```
void FOptimusSceneDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57103)

<a id="sym-57119"></a>

## UOptimusSceneComponentDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 14 · function

```
FString UOptimusSceneComponentDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Scene Component Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает TEXT("Scene Component Data")
```

<a id="sym-57120"></a>

## UOptimusSceneComponentDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 19 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSceneComponentDataInterface::GetPinDefinitions() const
```

AST · строки 19–24

```
21 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
22 Вызывает Defs.Add({ "WorldTransform", "ReadWorldTransform" })
23 Возвращает Defs
```

<a id="sym-57121"></a>

## UOptimusSceneComponentDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 27 · function

```
TSubclassOf<UActorComponent> UOptimusSceneComponentDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USceneComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает USceneComponent::StaticClass()
```

<a id="sym-57122"></a>

## UOptimusSceneComponentDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 33 · function

```
void UOptimusSceneComponentDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 33–38

```
35 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadWorldTransform")) .AddReturnType(EShaderFundamentalType::Float, 4, 4)
```

<a id="sym-57123"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 41 · function

```
FSceneComponentDataInterfaceParameters, SHADER_PARAMETER(FMatrix44f,WorldTransform)
```

Границы Ctags · строки 41–47

```
46 Вызывает InOutBuilder.AddNestedStruct<FSceneComponentDataInterfaceParameters>(UID)
```

<a id="sym-57124"></a>

## UOptimusSceneComponentDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 51 · function

```
TCHAR const * UOptimusSceneComponentDataInterface::GetShaderVirtualPath() const
```

AST · строки 51–54

```
53 Возвращает TemplateFilePath
```

<a id="sym-57125"></a>

## UOptimusSceneComponentDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 56 · function

```
void UOptimusSceneComponentDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 56–59

```
58 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57126"></a>

## UOptimusSceneComponentDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 61 · function

```
void UOptimusSceneComponentDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 61–71

```
63 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
68 Объявляет — FString TemplateFile;
69 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
70 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57127"></a>

## UOptimusSceneComponentDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 73 · function

```
UComputeDataProvider * UOptimusSceneComponentDataInterface::CreateDataProvider() const
```

AST · строки 73–76

```
75 Возвращает NewObject<UOptimusSceneComponentDataProvider>()
```

<a id="sym-57128"></a>

## UOptimusSceneComponentDataProvider::Initialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 78 · function

```
void UOptimusSceneComponentDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 78–81

```
80 Записывает в SceneComponent значение Cast<USceneComponent>(InBinding)
```

<a id="sym-57129"></a>

## UOptimusSceneComponentDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 83 · function

```
FComputeDataProviderRenderProxy * UOptimusSceneComponentDataProvider::GetRenderProxy()
```

AST · строки 83–86

```
85 Возвращает new FOptimusSceneComponentDataProviderProxy(SceneComponent.Get())
```

<a id="sym-57130"></a>

## FOptimusSceneComponentDataProviderProxy::FOptimusSceneComponentDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 89 · function

```
FOptimusSceneComponentDataProviderProxy::FOptimusSceneComponentDataProviderProxy(USceneComponent * SceneComponent)
```

AST · строки 89–96

```
91 Записывает в bIsValid значение SceneComponent != nullptr
92 Если (bIsValid)
94   Записывает в WorldTransform значение SceneComponent->GetComponentTransform()
```

<a id="sym-57131"></a>

## FOptimusSceneComponentDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 98 · function

```
bool FOptimusSceneComponentDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 98–106

```
100 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
102   Возвращает false
105 Возвращает bIsValid
```

<a id="sym-57132"></a>

## FOptimusSceneComponentDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.cpp, строка 108 · function

```
void FOptimusSceneComponentDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 108–116

```
110 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
111 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
113   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
114   Записывает в Parameters.WorldTransform значение Optimus::ConvertFTransformToFMatrix44f(WorldTransform)
```

<a id="sym-57133"></a>

## UOptimusSceneComponentDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 20 · prototype

```
FString UOptimusSceneComponentDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57119)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57134"></a>

## UOptimusSceneComponentDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 21 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusSceneComponentDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57120)

<a id="sym-57135"></a>

## UOptimusSceneComponentDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 22 · prototype

```
TSubclassOf<UActorComponent> UOptimusSceneComponentDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57121)

<a id="sym-57136"></a>

## UOptimusSceneComponentDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 26 · function

```
TCHAR const * UOptimusSceneComponentDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "SceneComponent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("SceneComponent")
```

<a id="sym-57137"></a>

## UOptimusSceneComponentDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 27 · function

```
bool UOptimusSceneComponentDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-57138"></a>

## UOptimusSceneComponentDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 28 · prototype

```
void UOptimusSceneComponentDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57122)

<a id="sym-57139"></a>

## UOptimusSceneComponentDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 29 · prototype

```
void UOptimusSceneComponentDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57140"></a>

## UOptimusSceneComponentDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 30 · prototype

```
TCHAR const * UOptimusSceneComponentDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57124)

<a id="sym-57141"></a>

## UOptimusSceneComponentDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 31 · prototype

```
void UOptimusSceneComponentDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57125)

<a id="sym-57142"></a>

## UOptimusSceneComponentDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 32 · prototype

```
void UOptimusSceneComponentDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57126)

<a id="sym-57143"></a>

## UOptimusSceneComponentDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 33 · prototype

```
UComputeDataProvider * UOptimusSceneComponentDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57127)

<a id="sym-57144"></a>

## UOptimusSceneComponentDataProvider::Initialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 50 · prototype

```
void UOptimusSceneComponentDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0058.md#sym-57128)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57145"></a>

## UOptimusSceneComponentDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 51 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSceneComponentDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57129)

<a id="sym-57146"></a>

## FOptimusSceneComponentDataProviderProxy::FOptimusSceneComponentDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 58 · prototype

```
FOptimusSceneComponentDataProviderProxy::FOptimusSceneComponentDataProviderProxy(USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57130)

<a id="sym-57147"></a>

## FOptimusSceneComponentDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 61 · prototype

```
bool FOptimusSceneComponentDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57131)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57148"></a>

## FOptimusSceneComponentDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSceneComponent.h, строка 62 · prototype

```
void FOptimusSceneComponentDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57132)

<a id="sym-57149"></a>

## UOptimusSkeletonDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 18 · function

```
FString UOptimusSkeletonDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Skeleton". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает TEXT("Skeleton")
```

<a id="sym-57150"></a>

## UOptimusSkeletonDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 23 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSkeletonDataInterface::GetPinDefinitions() const
```

AST · строки 23–31

```
25 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
26 Вызывает Defs.Add({"NumBones", "ReadNumBones", Optimus::DomainName::Vertex, "ReadNumVertices"})
27 Вызывает Defs.Add({"BoneMatrix", "ReadBoneMatrix", {{Optimus::DomainName::Vertex, "ReadNumVertices"}, {Optimus::DomainName::Bone, "ReadNumBones"}}})
28 Вызывает Defs.Add({"BoneWeight", "ReadBoneWeight", {{Optimus::DomainName::Vertex, "ReadNumVertices"}, {Optimus::DomainName::Bone, "ReadNumBones"}}})
29 Вызывает Defs.Add({"WeightedBoneMatrix", "ReadWeightedBoneMatrix", Optimus::DomainName::Vertex, "ReadNumVertices" })
30 Возвращает Defs
```

<a id="sym-57151"></a>

## UOptimusSkeletonDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 34 · function

```
TSubclassOf<UActorComponent> UOptimusSkeletonDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-57152"></a>

## UOptimusSkeletonDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 40 · function

```
void UOptimusSkeletonDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 40–67

```
42 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
46 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumBones")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
51 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoneMatrix")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
57 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoneWeight")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadWeightedBoneMatrix")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-57153"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 70 · function

```
FSkeletonDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 70–82

```
81 Вызывает InOutBuilder.AddNestedStruct<FSkeletonDataInterfaceParameters>(UID)
```

<a id="sym-57154"></a>

## UOptimusSkeletonDataInterface::GetPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 84 · function

```
void UOptimusSkeletonDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 84–92

```
88 Вызывает OutPermutationVector.AddPermutation(TEXT("ENABLE_DEFORMER_BONES"), 2)
89 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"), 2)
90 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_BONE_INDEX_UINT16"), 2)
91 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_BONE_WEIGHTS_UINT16"), 2)
```

<a id="sym-57155"></a>

## UOptimusSkeletonDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 96 · function

```
TCHAR const * UOptimusSkeletonDataInterface::GetShaderVirtualPath() const
```

AST · строки 96–99

```
98 Возвращает TemplateFilePath
```

<a id="sym-57156"></a>

## UOptimusSkeletonDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 101 · function

```
void UOptimusSkeletonDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 101–104

```
103 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57157"></a>

## UOptimusSkeletonDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 106 · function

```
void UOptimusSkeletonDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 106–116

```
108 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
113 Объявляет — FString TemplateFile;
114 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
115 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57158"></a>

## UOptimusSkeletonDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 118 · function

```
UComputeDataProvider * UOptimusSkeletonDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 118–123

```
120 Объявляет — UOptimusSkeletonDataProvider* Provider = NewObject<UOptimusSkeletonDataProvider>();
121 Записывает в Provider->SkinnedMesh значение Cast<USkinnedMeshComponent>(InBinding)
122 Возвращает Provider
```

<a id="sym-57159"></a>

## UOptimusSkeletonDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 126 · function

```
FComputeDataProviderRenderProxy * UOptimusSkeletonDataProvider::GetRenderProxy()
```

AST · строки 126–129

```
128 Возвращает new FOptimusSkeletonDataProviderProxy(SkinnedMesh.Get())
```

<a id="sym-57160"></a>

## FOptimusSkeletonDataProviderProxy::FOptimusSkeletonDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 132 · function

```
FOptimusSkeletonDataProviderProxy::FOptimusSkeletonDataProviderProxy(USkinnedMeshComponent * SkinnedMeshComponent)
```

AST · строки 132–140

```
134 Если (SkinnedMeshComponent != nullptr && SkinnedMeshComponent->IsRegistered())
136   Записывает в SceneInterface значение SkinnedMeshComponent->GetScene()
137   Записывает в ComponentId значение SkinnedMeshComponent->GetPrimitiveSceneId()
139 Записывает в BoneRevisionNumber значение SkinnedMeshComponent != nullptr ? SkinnedMeshComponent->GetBoneTransformRevisionNumber() : 0
```

<a id="sym-57161"></a>

## FOptimusSkeletonDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 142 · function

```
bool FOptimusSkeletonDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 142–160

```
144 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
146   Возвращает false
149 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
150 Если (!SkeletalMeshObject)
152   Возвращает false
154 Если (SkeletalMeshObject->GetSkeletalMeshRenderData().LODRenderData[SkeletalMeshObject->GetLOD()].RenderSections.Num() != InValidationData.NumInvocations)
156   Возвращает false
159 Возвращает true
```

<a id="sym-57162"></a>

## FSkeletonDataInterfacePermutationIds::FSkeletonDataInterfacePermutationIds

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 169 · function

```
FSkeletonDataInterfacePermutationIds::FSkeletonDataInterfacePermutationIds(FComputeKernelPermutationVector const & PermutationVector)
```

AST · строки 169–191

```
172 Объявляет — static FString Name(TEXT("ENABLE_DEFORMER_BONES"));
173 Объявляет — static uint32 Hash = GetTypeHash(Name);
174 Записывает в EnableDeformerBones значение PermutationVector.GetPermutationBits(Name, Hash, 1)
177 Объявляет — static FString Name(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"));
178 Объявляет — static uint32 Hash = GetTypeHash(Name);
179 Записывает в UnlimitedBoneInfluence значение PermutationVector.GetPermutationBits(Name, Hash, 1)
182 Объявляет — static FString Name(TEXT("GPUSKIN_BONE_INDEX_UINT16"));
183 Объявляет — static uint32 Hash = GetTypeHash(Name);
184 Записывает в BoneIndexUint16 значение PermutationVector.GetPermutationBits(Name, Hash, 1)
187 Объявляет — static FString Name(TEXT("GPUSKIN_BONE_WEIGHTS_UINT16"));
188 Объявляет — static uint32 Hash = GetTypeHash(Name);
189 Записывает в BoneWeightsUint16 значение PermutationVector.GetPermutationBits(Name, Hash, 1)
```

<a id="sym-57163"></a>

## FOptimusSkeletonDataProviderProxy::GatherPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 194 · function

```
void FOptimusSkeletonDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 194–224

```
196 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
198 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
199 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
200 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
202 Объявляет — FSkeletonDataInterfacePermutationIds PermutationIds(InOutPermutationData.PermutationVector);
203 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InOutPermutationData.NumInvocations; ++InvocationIndex)
205   Объявляет — FSkelMeshRenderSection const& RenderSection = LodRenderData->RenderSections[InvocationIndex];
207   Объявляет — const bool bPreviousFrame = false;
208   Объявляет — FRHIShaderResourceView* BoneBufferSRV = FSkeletalMeshDeformerHelpers::GetBoneBufferForReading(SkeletalMeshObject, LodIndex, InvocationIndex, bPreviousFrame);
210   Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
211   Вызывает check(WeightBuffer != nullptr)
212   Объявляет — FRHIShaderResourceView* SkinWeightBufferSRV = WeightBuffer->GetDataVertexBuffer()->GetSRV();
213   Объявляет — const bool bUnlimitedBoneInfluences = WeightBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence;
214   Объявляет — FRHIShaderResourceView* InputWeightLookupStreamSRV = bUnlimitedBoneInfluences ? WeightBuffer->GetLookupVertexBuffer()->GetSRV() : nullptr;
215   Объявляет — const bool bValidBones = (BoneBufferSRV != nullptr) && (SkinWeightBufferSRV != nullptr) && (!bUnlimitedBoneInfluences || InputWeightLookupStreamSRV != nullptr);
216   Объявляет — const bool bUse16BitBoneIndex = WeightBuffer->Use16BitBoneIndex();
217   Объявляет — const bool bUse16BitBoneWeights = WeightBuffer->Use16BitBoneWeight();
219   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bValidBones ? PermutationIds.EnableDeformerBones : 0)
220   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUnlimitedBoneInfluences ? PermutationIds.UnlimitedBoneInfluence : 0)
221   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUse16BitBoneIndex ? PermutationIds.BoneIndexUint16 : 0)
222   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUse16BitBoneWeights ? PermutationIds.BoneWeightsUint16 : 0)
```

<a id="sym-57164"></a>

## FOptimusSkeletonDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.cpp, строка 226 · function

```
void FOptimusSkeletonDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 226–257

```
228 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
230 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
231 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
232 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
234 Объявляет — FRHIShaderResourceView* NullSRVBinding = GWhiteVertexBufferWithSRV->ShaderResourceViewRHI.GetReference();
236 Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
237 Вызывает check(WeightBuffer != nullptr)
238 Объявляет — FRHIShaderResourceView* SkinWeightBufferSRV = WeightBuffer->GetDataVertexBuffer()->GetSRV();
239 Объявляет — const bool bUnlimitedBoneInfluences = WeightBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence;
240 Объявляет — FRHIShaderResourceView* InputWeightLookupStreamSRV = bUnlimitedBoneInfluences ? WeightBuffer->GetLookupVertexBuffer()->GetSRV() : nullptr;
242 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
243 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
245   Объявляет — const bool bPreviousFrame = false;
246   Объявляет — FRHIShaderResourceView* BoneBufferSRV = FSkeletalMeshDeformerHelpers::GetBoneBufferForReading(SkeletalMeshObject, LodIndex, InvocationIndex, bPreviousFrame);
248   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
249   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
250   Записывает в Parameters.NumBoneInfluences значение WeightBuffer->GetMaxBoneInfluences()
251   Записывает в Parameters.InputWeightStride значение WeightBuffer->GetConstantInfluencesVertexStride()
252   Записывает в Parameters.InputWeightIndexSize значение WeightBuffer->GetBoneIndexByteSize() | (WeightBuffer->GetBoneWeightByteSize() << 8)
253   Записывает в Parameters.BoneMatrices значение BoneBufferSRV != nullptr ? BoneBufferSRV : NullSRVBinding
254   Записывает в Parameters.InputWeightStream значение SkinWeightBufferSRV != nullptr ? SkinWeightBufferSRV : NullSRVBinding
255   Записывает в Parameters.InputWeightLookupStream значение InputWeightLookupStreamSRV != nullptr ? InputWeightLookupStreamSRV : NullSRVBinding
```

<a id="sym-57165"></a>

## UOptimusSkeletonDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 26 · prototype

```
UE_API FString UOptimusSkeletonDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57149)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57166"></a>

## UOptimusSkeletonDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 27 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UOptimusSkeletonDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57150)

<a id="sym-57167"></a>

## UOptimusSkeletonDataInterface::IsVisible

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 29 · function

```
bool UOptimusSkeletonDataInterface::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-57168"></a>

## UOptimusSkeletonDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 30 · prototype

```
UE_API TSubclassOf<UActorComponent> UOptimusSkeletonDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57151)

<a id="sym-57169"></a>

## UOptimusSkeletonDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 34 · function

```
TCHAR const * UOptimusSkeletonDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "Skeleton". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("Skeleton")
```

<a id="sym-57170"></a>

## UOptimusSkeletonDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 35 · prototype

```
UE_API void UOptimusSkeletonDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57152)

<a id="sym-57171"></a>

## UOptimusSkeletonDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 36 · prototype

```
UE_API void UOptimusSkeletonDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57172"></a>

## UOptimusSkeletonDataInterface::GetPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 37 · prototype

```
UE_API void UOptimusSkeletonDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57154)

<a id="sym-57173"></a>

## UOptimusSkeletonDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 38 · prototype

```
UE_API TCHAR const * UOptimusSkeletonDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57155)

<a id="sym-57174"></a>

## UOptimusSkeletonDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 39 · prototype

```
UE_API void UOptimusSkeletonDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57156)

<a id="sym-57175"></a>

## UOptimusSkeletonDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 40 · prototype

```
UE_API void UOptimusSkeletonDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57157)

<a id="sym-57176"></a>

## UOptimusSkeletonDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 41 · prototype

```
UE_API UComputeDataProvider * UOptimusSkeletonDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57158)

<a id="sym-57177"></a>

## UOptimusSkeletonDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 58 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSkeletonDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57159)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57178"></a>

## FOptimusSkeletonDataProviderProxy::FOptimusSkeletonDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 65 · prototype

```
FOptimusSkeletonDataProviderProxy::FOptimusSkeletonDataProviderProxy(USkinnedMeshComponent * SkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57160)

<a id="sym-57179"></a>

## FOptimusSkeletonDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 68 · prototype

```
bool FOptimusSkeletonDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57161)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57180"></a>

## FOptimusSkeletonDataProviderProxy::GatherPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 69 · prototype

```
void FOptimusSkeletonDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57163)

<a id="sym-57181"></a>

## FOptimusSkeletonDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkeleton.h, строка 70 · prototype

```
void FOptimusSkeletonDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57164)

<a id="sym-57182"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetSkinWeightProfilePropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 22 · function

```
FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetSkinWeightProfilePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusSkinWeightsAsVertexMaskDataInterface, SkinWeightProfile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusSkinWeightsAsVertexMaskDataInterface, SkinWeightProfile)
```

<a id="sym-57183"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetBoneNamesPropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 27 · function

```
FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetBoneNamesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusSkinWeightsAsVertexMaskDataInterface, BoneNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusSkinWeightsAsVertexMaskDataInterface, BoneNames)
```

<a id="sym-57184"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsRootPropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 32 · function

```
FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsRootPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusSkinWeightsAsVertexMaskDataInterface, ExpandTowardsRoot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusSkinWeightsAsVertexMaskDataInterface, ExpandTowardsRoot)
```

<a id="sym-57185"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsLeafPropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 37 · function

```
FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsLeafPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusSkinWeightsAsVertexMaskDataInterface, ExpandTowardsLeaf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusSkinWeightsAsVertexMaskDataInterface, ExpandTowardsLeaf)
```

<a id="sym-57186"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetDebugDrawIncludedBonesPropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 42 · function

```
FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetDebugDrawIncludedBonesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusSkinWeightsAsVertexMaskDataInterface, bDebugDrawIncludedBones. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusSkinWeightsAsVertexMaskDataInterface, bDebugDrawIncludedBones)
```

<a id="sym-57187"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 47 · function

```
FString UOptimusSkinWeightsAsVertexMaskDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Skin Weights as Vertex Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT("Skin Weights as Vertex Mask")
```

<a id="sym-57188"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 52 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSkinWeightsAsVertexMaskDataInterface::GetPinDefinitions() const
```

AST · строки 52–58

```
54 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
55 Вызывает Defs.Add({"Mask", "ReadMask", Optimus::DomainName::Vertex, "ReadNumVertices" })
57 Возвращает Defs
```

<a id="sym-57189"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetPropertyPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 60 · function

```
TArray<FOptimusCDIPropertyPinDefinition> UOptimusSkinWeightsAsVertexMaskDataInterface::GetPropertyPinDefinitions() const
```

AST · строки 60–76

```
62 Объявляет — TArray<FOptimusCDIPropertyPinDefinition> Defs;
64 Объявляет — const FOptimusDataTypeHandle NameType = FOptimusDataTypeRegistry::Get().FindType(*FNameProperty::StaticClass());
65 Объявляет — const FOptimusDataTypeHandle NameArrayType = FOptimusDataTypeRegistry::Get().FindArrayType(*FNameProperty::StaticClass());
66 Объявляет — const FOptimusDataTypeHandle IntType = FOptimusDataTypeRegistry::Get().FindType(*FIntProperty::StaticClass());
67 Объявляет — const FOptimusDataTypeHandle BoolType = FOptimusDataTypeRegistry::Get().FindType(*FBoolProperty::StaticClass());
69 Вызывает Defs.Add({GetSkinWeightProfilePropertyName(), NameType})
70 Вызывает Defs.Add({GetBoneNamesPropertyName(), NameArrayType})
71 Вызывает Defs.Add({GetExpandTowardsRootPropertyName(), IntType})
72 Вызывает Defs.Add({GetExpandTowardsLeafPropertyName(), IntType})
73 Вызывает Defs.Add({GetDebugDrawIncludedBonesPropertyName(), BoolType})
75 Возвращает Defs
```

<a id="sym-57190"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 78 · function

```
TSubclassOf<UActorComponent> UOptimusSkinWeightsAsVertexMaskDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkeletalMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает USkeletalMeshComponent::StaticClass()
```

<a id="sym-57191"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::RegisterPropertyChangeDelegatesForOwningNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 83 · function

```
void UOptimusSkinWeightsAsVertexMaskDataInterface::RegisterPropertyChangeDelegatesForOwningNode(UOptimusNode * InNode)
```

AST · строки 83–91

```
85 Если (InNode)
87   Вызывает OnPinDefinitionChangedDelegate.BindUObject(InNode, &UOptimusNode::RecreatePinsFromPinDefinitions)
88   Вызывает OnPinDefinitionRenamedDelegate.BindUObject(InNode, &UOptimusNode::RenamePinFromPinDefinition)
89   Вызывает OnDisplayNameChangedDelegate.BindUObject(InNode, &UOptimusNode::UpdateDisplayNameFromDataInterface)
```

<a id="sym-57192"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 93 · function

```
void UOptimusSkinWeightsAsVertexMaskDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 93–103

```
95 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
99 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadMask")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-57193"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 106 · function

```
FSkinWeightsAsVertexMaskDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 106–120

```
119 Вызывает InOutBuilder.AddNestedStruct<FSkinWeightsAsVertexMaskDataInterfaceParameters>(UID)
```

<a id="sym-57194"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 122 · function

```
void UOptimusSkinWeightsAsVertexMaskDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 122–130

```
126 Вызывает OutPermutationVector.AddPermutation(TEXT("ENABLE_DEFORMER_BONES"), 2)
127 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"), 2)
128 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_BONE_INDEX_UINT16"), 2)
129 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_BONE_WEIGHTS_UINT16"), 2)
```

<a id="sym-57195"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 134 · function

```
void UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 134–137

```
136 Возвращает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57196"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 139 · function

```
TCHAR const * UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderVirtualPath() const
```

AST · строки 139–142

```
141 Возвращает TemplateFilePath
```

<a id="sym-57197"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 144 · function

```
void UOptimusSkinWeightsAsVertexMaskDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 144–154

```
146 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
151 Объявляет — FString TemplateFile;
152 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
153 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57198"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 156 · function

```
UComputeDataProvider * UOptimusSkinWeightsAsVertexMaskDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 156–162

```
159 Объявляет — UOptimusSkinWeightsAsVertexMaskDataProvider* Provider = NewObject<UOptimusSkinWeightsAsVertexMaskDataProvider>();
160 Вызывает Provider->Init(this, Cast<USkeletalMeshComponent>(InBinding))
161 Возвращает Provider
```

<a id="sym-57199"></a>

## UOptimusSkinWeightsAsVertexMaskDataProvider::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 165 · function

```
void UOptimusSkinWeightsAsVertexMaskDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

Выполняет присваивание WeakDeformerInstance из InInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в WeakDeformerInstance значение InInstance
```

<a id="sym-57200"></a>

## UOptimusSkinWeightsAsVertexMaskDataProvider::Init

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 170 · function

```
void UOptimusSkinWeightsAsVertexMaskDataProvider::Init(const UOptimusSkinWeightsAsVertexMaskDataInterface * InDataInterface,USkeletalMeshComponent * InSkeletalMesh)
```

AST · строки 170–185

```
172 Записывает в WeakDataInterface значение InDataInterface
173 Записывает в SkeletalMesh значение InSkeletalMesh
175 Записывает в SkinWeightProfile значение InDataInterface->SkinWeightProfile
176 Записывает в BoneNames значение InDataInterface->BoneNames
177 Записывает в ExpandTowardsRoot значение InDataInterface->ExpandTowardsRoot
178 Записывает в ExpandTowardsLeaf значение InDataInterface->ExpandTowardsLeaf
179 Записывает в bDebugDrawIncludedBones значение InDataInterface->bDebugDrawIncludedBones
180 Записывает в DebugDrawColor значение InDataInterface->DebugDrawColor
184 Вызывает Optimus::RequestSkinWeightProfileForDeformer(InSkeletalMesh, SkinWeightProfile)
```

<a id="sym-57201"></a>

## UOptimusSkinWeightsAsVertexMaskDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 187 · function

```
FComputeDataProviderRenderProxy * UOptimusSkinWeightsAsVertexMaskDataProvider::GetRenderProxy()
```

AST · строки 187–440

```
189 Объявляет — FOptimusSkinWeightsAsVertexMaskDataProviderProxy* Proxy = new FOptimusSkinWeightsAsVertexMaskDataProviderProxy();
191 Если (SkeletalMesh.Get() && SkeletalMesh->MeshObject)
193   Объявляет — const UOptimusSkinWeightsAsVertexMaskDataInterface* DataInterface = WeakDataInterface.Get();
194   Объявляет — UOptimusDeformerInstance* DeformerInstance = WeakDeformerInstance.Get();
195   Если (DeformerInstance && DataInterface)
198     Объявляет — const FOptimusValueContainerStruct ValueContainer = DeformerInstance->GetDataInterfacePropertyOverride( DataInterface, UOptimusSkinWeightsAsVertexMaskDataInterface::GetSkinWeightProfilePropertyName() );
201     Объявляет — TValueOrError<FName, EPropertyBagResult> Value = ValueContainer.Value.GetValueName(FOptimusValueContainerStruct::ValuePropertyName);
202     Если (Value.HasValue())
204       Записывает в SkinWeightProfile значение Value.GetValue()
209     Объявляет — const FOptimusValueContainerStruct ValueContainer = DeformerInstance->GetDataInterfacePropertyOverride( DataInterface, UOptimusSkinWeightsAsVertexMaskDataInterface::GetBoneNamesPropertyName());
212     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Value = ValueContainer.Value.GetArrayRef(FOptimusValueContainerStruct::ValuePropertyName);
213     Если (Value.HasValue())
215       Объявляет — TArray<FName> NewBoneNames;
216       Вызывает NewBoneNames.SetNum(Value.GetValue().Num())
217       Цикл — for (int32 Index = 0 ; Index < NewBoneNames.Num(); Index++)
219         Записывает в NewBoneNames[Index] значение Value.GetValue().GetValueName(Index).GetValue()
222       Если (NewBoneNames != BoneNames)
224         Записывает в bIsInitialized значение false
225         Записывает в BoneNames значение MoveTemp(NewBoneNames)
231     Объявляет — const FOptimusValueContainerStruct ValueContainer = DeformerInstance->GetDataInterfacePropertyOverride( DataInterface, UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsRootPropertyName());
234     Объявляет — TValueOrError<int32 , EPropertyBagResult> Value = ValueContainer.Value.GetValueInt32(FOptimusValueContainerStruct::ValuePropertyName);
235     Если (Value.HasValue())
237       Если (ExpandTowardsRoot != Value.GetValue())
239         Записывает в bIsInitialized значение false
240         Записывает в ExpandTowardsRoot значение Value.GetValue()
246     Объявляет — const FOptimusValueContainerStruct ValueContainer = DeformerInstance->GetDataInterfacePropertyOverride( DataInterface, UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsLeafPropertyName());
249     Объявляет — TValueOrError<int32 , EPropertyBagResult> Value = ValueContainer.Value.GetValueInt32(FOptimusValueContainerStruct::ValuePropertyName);
250     Если (Value.HasValue())
252       Если (ExpandTowardsLeaf != Value.GetValue())
254         Записывает в bIsInitialized значение false
255         Записывает в ExpandTowardsLeaf значение Value.GetValue()
261     Объявляет — const FOptimusValueContainerStruct ValueContainer = DeformerInstance->GetDataInterfacePropertyOverride( DataInterface, UOptimusSkinWeightsAsVertexMaskDataInterface::GetDebugDrawIncludedBonesPropertyName());
264     Объявляет — TValueOrError<bool, EPropertyBagResult> Value = ValueContainer.Value.GetValueBool(FOptimusValueContainerStruct::ValuePropertyName);
265     Если (Value.HasValue())
267       Если (bDebugDrawIncludedBones != Value.GetValue())
269         Записывает в bDebugDrawIncludedBones значение Value.GetValue()
275   Записывает в ExpandTowardsRoot значение FMath::Max(0, ExpandTowardsRoot)
276   Записывает в ExpandTowardsLeaf значение FMath::Max(0, ExpandTowardsLeaf)
278   Объявляет — FSkeletalMeshObject* SkeletalMeshObject = SkeletalMesh->MeshObject;
281   Объявляет — const int32 CurrentLodIndex = SkeletalMesh->GetPredictedLODLevel();
282   Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
283   Объявляет — FSkeletalMeshLODRenderData const& CurrentLodRenderData = SkeletalMeshRenderData.LODRenderData[CurrentLodIndex];
285   Если (!Optimus::IsSkinWeightProfileAvailable(CurrentLodRenderData, SkinWeightProfile))
287     Вызывает Optimus::RequestSkinWeightProfileForDeformer(SkeletalMesh.Get(), SkinWeightProfile, CurrentLodIndex)
289   Иначе
291     Если (!bIsInitialized)
293       Записывает в bIsInitialized значение true
295       Вызывает CachedSelectedBones.Reset()
296       Вызывает CachedBoneIsSelectedPerSectionPerLod.Reset()
298       Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetSkinnedAsset()->GetRefSkeleton();
299       Объявляет — const bool bUnifiedBoneMap = SkeletalMeshRenderData.HasUnifiedBoneMap();
303       Объявляет — TArray<TOptional<int32>> BoneDistance;
304       Вызывает BoneDistance.SetNum(RefSkeleton.GetNum())
307       Перебор — for (const FName& BoneName : BoneNames)
309         Объявляет — int32 Index = RefSkeleton.FindBoneIndex(BoneName);
311         Объявляет — int32 Distance = 0;
312         Цикл с условием — while (Index != INDEX_NONE && FMath::Abs(Distance) <= ExpandTowardsRoot)
314           Если (BoneDistance[Index].IsSet() && BoneDistance[Index].GetValue() <= Distance)
317             Выходит из ближайшего цикла или switch — break;
320           Вызывает CachedSelectedBones.Add(Index)
321           Записывает в BoneDistance[Index] значение Distance
322           Операция — Distance--
323           Записывает в Index значение RefSkeleton.GetParentIndex(Index)
328       Цикл — for (int32 Index = 0; Index < RefSkeleton.GetNum(); Index++)
330         Если (!BoneDistance[Index].IsSet())
332           Объявляет — int32 Parent = RefSkeleton.GetParentIndex(Index);
333           Если (Parent != INDEX_NONE)
335             Если (BoneDistance[Parent].IsSet())
337               Объявляет — int32 ParentDist = BoneDistance[Parent].GetValue();
340               Если (ParentDist < 0)
342                 Если (FMath::Abs(ParentDist) < ExpandTowardsRoot)
344                   Записывает в BoneDistance[Index] значение ParentDist - 1
345                   Вызывает CachedSelectedBones.Add(Index)
348               Иначе
351                 Если (ParentDist < ExpandTowardsLeaf)
353                   Записывает в BoneDistance[Index] значение ParentDist + 1
354                   Вызывает CachedSelectedBones.Add(Index)
362       Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMeshRenderData.LODRenderData.Num(); LODIndex++)
364         Объявляет — FSkeletalMeshLODRenderData const& LocalLodRenderData = SkeletalMeshRenderData.LODRenderData[LODIndex];
366         Объявляет — TArray<TArray<uint32>>& CachedBoneIsSelectedPerSectionRef = CachedBoneIsSelectedPerSectionPerLod.AddDefaulted_GetRef();
367         Цикл — for (int32 SectionIndex = 0; SectionIndex < LocalLodRenderData.RenderSections.Num(); ++SectionIndex)
369           Объявляет — TArray<uint32>& BoneIsSelectedRef = CachedBoneIsSelectedPerSectionRef.AddDefaulted_GetRef();
371           Объявляет — FSkelMeshRenderSection const& RenderSection = LocalLodRenderData.RenderSections[SectionIndex];
372           Объявляет — const int32 NumBones = RenderSection.BoneMap.Num();
373           Вызывает BoneIsSelectedRef.Init(false, NumBones)
375           Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
377             Объявляет — int32 FinalBoneIndex = RenderSection.BoneMap[BoneIndex];
378             Если (CachedSelectedBones.Contains(FinalBoneIndex))
380               Записывает в BoneIsSelectedRef[BoneIndex] значение true
385           Если (bUnifiedBoneMap)
387             Выходит из ближайшего цикла или switch — break;
392         Если (bUnifiedBoneMap)
394           Выходит из ближайшего цикла или switch — break;
399     Если (bDebugDrawIncludedBones)
401       Ветка препроцессора — #if WITH_EDITOR
402         Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ WeakThis = TWeakObjectPtr(this)]() { if (WeakThis.IsValid()) { if (USkeletalMeshComponent* Mesh = WeakThis->SkeletalMesh.Get()) { const FReferenceSkeleton& RefSkeleton = Mesh->GetSkinnedAsset()->GetRefSkeleton(); const TArray<FTransform>& CurrentComponentSpaceBoneMatrix = Mesh->GetComponentSpaceTransforms(); for (int32 Index = 0; Index < CurrentComponentSpaceBoneMatrix.Num(); Index++) { int32 ParentIndex = RefSkeleton.GetParentIndex(Index); if (ParentIndex != INDEX_NONE && WeakThis->CachedSelectedBones.Contains(ParentIndex)) { const FTransform& Child = CurrentComponentSpaceBoneMatrix[Index] * Mesh->GetComponentTransform(); const FTransform& Parent = CurrentComponentSpaceBoneMatrix[ParentIndex] * Mesh->GetComponentTransform(); DrawDebugLine(Mesh->GetWorld(), Child.GetLocation(), Parent.GetLocation(), WeakThis->DebugDrawColor, false, -1, SDPG_Foreground); } } } } })
429     Если (SkeletalMesh.IsValid() && SkeletalMesh->IsRegistered())
431       Записывает в Proxy->SceneInterface значение SkeletalMesh->GetScene()
432       Записывает в Proxy->ComponentId значение SkeletalMesh->GetPrimitiveSceneId()
434     Записывает в Proxy->SkinWeightProfile значение SkinWeightProfile
435     Записывает в Proxy->BoneIsSelectedPerSectionPerLod значение CachedBoneIsSelectedPerSectionPerLod
439 Возвращает Proxy
```

<a id="sym-57202"></a>

## UOptimusSkinWeightsAsVertexMaskDataProvider::GetRenderProxy::__anon9ce1b4950102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 403 · function

```
UOptimusSkinWeightsAsVertexMaskDataProvider::GetRenderProxy::__anon9ce1b4950102()
```

Лямбда AST · строки 403–424

```
402 Захват лямбды — [ WeakThis = TWeakObjectPtr(this)]
404 Если (WeakThis.IsValid())
406   Если (USkeletalMeshComponent* Mesh = WeakThis->SkeletalMesh.Get())
408     Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetSkinnedAsset()->GetRefSkeleton();
410     Объявляет — const TArray<FTransform>& CurrentComponentSpaceBoneMatrix = Mesh->GetComponentSpaceTransforms();
412     Цикл — for (int32 Index = 0; Index < CurrentComponentSpaceBoneMatrix.Num(); Index++)
414       Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(Index);
415       Если (ParentIndex != INDEX_NONE && WeakThis->CachedSelectedBones.Contains(ParentIndex))
417         Объявляет — const FTransform& Child = CurrentComponentSpaceBoneMatrix[Index] * Mesh->GetComponentTransform();
418         Объявляет — const FTransform& Parent = CurrentComponentSpaceBoneMatrix[ParentIndex] * Mesh->GetComponentTransform();
419         Вызывает DrawDebugLine(Mesh->GetWorld(), Child.GetLocation(), Parent.GetLocation(), WeakThis->DebugDrawColor, false, -1, SDPG_Foreground)
```

<a id="sym-57203"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 444 · function

```
bool FOptimusSkinWeightsAsVertexMaskDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 444–484

```
446 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
447 Если (!SkeletalMeshObject)
449   Возвращает false
451 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
453   Возвращает false
455 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
456 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
457 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
461 Если (LodRenderData->RenderSections.Num() != InValidationData.NumInvocations)
463   Возвращает false
466 Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
467 Если (LodRenderData->SkinWeightProfilesData.ContainsProfile(SkinWeightProfile))
469   Объявляет — const FSkinWeightProfileStack ProfileStack{SkinWeightProfile};
470   Записывает в WeightBuffer значение LodRenderData->SkinWeightProfilesData.GetOverrideBuffer(ProfileStack)
473 Если (WeightBuffer == nullptr)
475   Возвращает false
478 Если (BoneIsSelectedPerSectionPerLod.IsEmpty())
480   Возвращает false
483 Возвращает true
```

<a id="sym-57204"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 486 · function

```
void FOptimusSkinWeightsAsVertexMaskDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 486–517

```
488 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
489 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
490 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
491 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
492 Объявляет — const bool bUnifiedBoneMap = SkeletalMeshRenderData.HasUnifiedBoneMap();
493 Объявляет — const int32 NumUniqueSections = bUnifiedBoneMap ? 1 : LodRenderData->RenderSections.Num();
495 Вызывает BoneIsSelectedBuffersPerSection.AddDefaulted(NumUniqueSections)
496 Вызывает BoneIsSelectedBufferSRVsPerSection.AddDefaulted(NumUniqueSections)
498 Цикл — for (int32 InvocationIndex = 0 ; InvocationIndex < NumUniqueSections; InvocationIndex++)
500   Объявляет — const TArray<uint32>& BoneIsSelected = bUnifiedBoneMap ? BoneIsSelectedPerSectionPerLod[0][0] : BoneIsSelectedPerSectionPerLod[LodIndex][InvocationIndex];
504   Объявляет — int32 NumBones = FMath::Min(LodRenderData->RenderSections[InvocationIndex].BoneMap.Num(), BoneIsSelected.Num());
506   Объявляет — int32 Stride = sizeof(uint32);
507   Объявляет — int32 ByteSize = NumBones * Stride;
509   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(Stride, NumBones), TEXT("BoneIsSelectedBuffer"), ERDGBufferFlags::None);
510   Объявляет — FRDGBufferSRVRef BufferSRV = GraphBuilder.CreateSRV(Buffer);
512   Записывает в BoneIsSelectedBuffersPerSection[InvocationIndex] значение Buffer
513   Записывает в BoneIsSelectedBufferSRVsPerSection[InvocationIndex] значение BufferSRV
515   Вызывает GraphBuilder.QueueBufferUpload(Buffer, BoneIsSelected.GetData(), ByteSize, ERDGInitialDataFlags::None)
```

<a id="sym-57205"></a>

## FSkinWeightsAsVertexMaskDataInterfacePermutationIds::FSkinWeightsAsVertexMaskDataInterfacePermutationIds

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 526 · function

```
FSkinWeightsAsVertexMaskDataInterfacePermutationIds::FSkinWeightsAsVertexMaskDataInterfacePermutationIds(FComputeKernelPermutationVector const & PermutationVector)
```

AST · строки 526–548

```
529 Объявляет — static FString Name(TEXT("ENABLE_DEFORMER_BONES"));
530 Объявляет — static uint32 Hash = GetTypeHash(Name);
531 Записывает в EnableDeformerBones значение PermutationVector.GetPermutationBits(Name, Hash, 1)
534 Объявляет — static FString Name(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"));
535 Объявляет — static uint32 Hash = GetTypeHash(Name);
536 Записывает в UnlimitedBoneInfluence значение PermutationVector.GetPermutationBits(Name, Hash, 1)
539 Объявляет — static FString Name(TEXT("GPUSKIN_BONE_INDEX_UINT16"));
540 Объявляет — static uint32 Hash = GetTypeHash(Name);
541 Записывает в BoneIndexUint16 значение PermutationVector.GetPermutationBits(Name, Hash, 1)
544 Объявляет — static FString Name(TEXT("GPUSKIN_BONE_WEIGHTS_UINT16"));
545 Объявляет — static uint32 Hash = GetTypeHash(Name);
546 Записывает в BoneWeightsUint16 значение PermutationVector.GetPermutationBits(Name, Hash, 1)
```

<a id="sym-57206"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::GatherPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 551 · function

```
void FOptimusSkinWeightsAsVertexMaskDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 551–584

```
553 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
554 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
555 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
556 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
558 Объявляет — FSkinWeightsAsVertexMaskDataInterfacePermutationIds PermutationIds(InOutPermutationData.PermutationVector);
559 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InOutPermutationData.NumInvocations; ++InvocationIndex)
561   Объявляет — const bool bPreviousFrame = false;
562   Объявляет — FRHIShaderResourceView* BoneBufferSRV = FSkeletalMeshDeformerHelpers::GetBoneBufferForReading(SkeletalMeshObject, LodIndex, InvocationIndex, bPreviousFrame);
564   Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
565   Если (LodRenderData->SkinWeightProfilesData.ContainsProfile(SkinWeightProfile))
567     Объявляет — const FSkinWeightProfileStack ProfileStack{SkinWeightProfile};
568     Записывает в WeightBuffer значение LodRenderData->SkinWeightProfilesData.GetOverrideBuffer(ProfileStack)
571   Вызывает check(WeightBuffer != nullptr)
572   Объявляет — FRHIShaderResourceView* SkinWeightBufferSRV = WeightBuffer->GetDataVertexBuffer()->GetSRV();
573   Объявляет — const bool bUnlimitedBoneInfluences = WeightBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence;
574   Объявляет — FRHIShaderResourceView* InputWeightLookupStreamSRV = bUnlimitedBoneInfluences ? WeightBuffer->GetLookupVertexBuffer()->GetSRV() : nullptr;
575   Объявляет — const bool bValidBones = (BoneBufferSRV != nullptr) && (SkinWeightBufferSRV != nullptr) && (!bUnlimitedBoneInfluences || InputWeightLookupStreamSRV != nullptr);
576   Объявляет — const bool bUse16BitBoneIndex = WeightBuffer->Use16BitBoneIndex();
577   Объявляет — const bool bUse16BitBoneWeights = WeightBuffer->Use16BitBoneWeight();
579   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bValidBones ? PermutationIds.EnableDeformerBones : 0)
580   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUnlimitedBoneInfluences ? PermutationIds.UnlimitedBoneInfluence : 0)
581   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUse16BitBoneIndex ? PermutationIds.BoneIndexUint16 : 0)
582   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUse16BitBoneWeights ? PermutationIds.BoneWeightsUint16 : 0)
```

<a id="sym-57207"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.cpp, строка 586 · function

```
void FOptimusSkinWeightsAsVertexMaskDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 586–620

```
588 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
589 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
590 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
591 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
592 Объявляет — const bool bUnifiedBoneMap = SkeletalMeshRenderData.HasUnifiedBoneMap();
594 Объявляет — FRHIShaderResourceView* NullSRVBinding = GWhiteVertexBufferWithSRV->ShaderResourceViewRHI.GetReference();
596 Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
597 Если (LodRenderData->SkinWeightProfilesData.ContainsProfile(SkinWeightProfile))
599   Объявляет — const FSkinWeightProfileStack ProfileStack{SkinWeightProfile};
600   Записывает в WeightBuffer значение LodRenderData->SkinWeightProfilesData.GetOverrideBuffer(ProfileStack)
602 Вызывает check(WeightBuffer != nullptr)
603 Объявляет — FRHIShaderResourceView* SkinWeightBufferSRV = WeightBuffer->GetDataVertexBuffer()->GetSRV();
604 Объявляет — const bool bUnlimitedBoneInfluences = WeightBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence;
605 Объявляет — FRHIShaderResourceView* InputWeightLookupStreamSRV = bUnlimitedBoneInfluences ? WeightBuffer->GetLookupVertexBuffer()->GetSRV() : nullptr;
608 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
609 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InDispatchData.NumInvocations; ++InvocationIndex)
611   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
612   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
613   Записывает в Parameters.NumBoneInfluences значение WeightBuffer->GetMaxBoneInfluences()
614   Записывает в Parameters.InputWeightStride значение WeightBuffer->GetConstantInfluencesVertexStride()
615   Записывает в Parameters.InputWeightIndexSize значение WeightBuffer->GetBoneIndexByteSize() | (WeightBuffer->GetBoneWeightByteSize() << 8)
616   Записывает в Parameters.InputWeightStream значение SkinWeightBufferSRV != nullptr ? SkinWeightBufferSRV : NullSRVBinding
617   Записывает в Parameters.InputWeightLookupStream значение InputWeightLookupStreamSRV != nullptr ? InputWeightLookupStreamSRV : NullSRVBinding
618   Записывает в Parameters.BoneIsSelected значение BoneIsSelectedBufferSRVsPerSection[bUnifiedBoneMap ? 0 : InvocationIndex]
```

<a id="sym-57208"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 32 · prototype

```
UE_API FString UOptimusSkinWeightsAsVertexMaskDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57187)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57209"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 33 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UOptimusSkinWeightsAsVertexMaskDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57188)

<a id="sym-57210"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetPropertyPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 34 · prototype

```
UE_API TArray<FOptimusCDIPropertyPinDefinition> UOptimusSkinWeightsAsVertexMaskDataInterface::GetPropertyPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57189)

<a id="sym-57211"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 35 · prototype

```
UE_API TSubclassOf<UActorComponent> UOptimusSkinWeightsAsVertexMaskDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57190)

<a id="sym-57212"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::RegisterPropertyChangeDelegatesForOwningNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 37 · prototype

```
UE_API void UOptimusSkinWeightsAsVertexMaskDataInterface::RegisterPropertyChangeDelegatesForOwningNode(UOptimusNode * InNode)
```

[Разбор связанной реализации](symbols-0058.md#sym-57191)

<a id="sym-57213"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 42 · function

```
TCHAR const * UOptimusSkinWeightsAsVertexMaskDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "SkinWeightMask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("SkinWeightMask")
```

<a id="sym-57214"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 43 · function

```
bool UOptimusSkinWeightsAsVertexMaskDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-57215"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 44 · prototype

```
UE_API void UOptimusSkinWeightsAsVertexMaskDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57192)

<a id="sym-57216"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 45 · prototype

```
UE_API void UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57217"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 46 · prototype

```
UE_API void UOptimusSkinWeightsAsVertexMaskDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57194)

<a id="sym-57218"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 47 · prototype

```
UE_API void UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57195)

<a id="sym-57219"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 48 · prototype

```
UE_API TCHAR const * UOptimusSkinWeightsAsVertexMaskDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57196)

<a id="sym-57220"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 49 · prototype

```
UE_API void UOptimusSkinWeightsAsVertexMaskDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57197)

<a id="sym-57221"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 50 · prototype

```
UE_API UComputeDataProvider * UOptimusSkinWeightsAsVertexMaskDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57198)

<a id="sym-57222"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetSkinWeightProfilePropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 76 · prototype

```
UE_API FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetSkinWeightProfilePropertyName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57182)

<a id="sym-57223"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetBoneNamesPropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 77 · prototype

```
UE_API FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetBoneNamesPropertyName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57183)

<a id="sym-57224"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsRootPropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 78 · prototype

```
UE_API FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsRootPropertyName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57184)

<a id="sym-57225"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsLeafPropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 79 · prototype

```
UE_API FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetExpandTowardsLeafPropertyName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57185)

<a id="sym-57226"></a>

## UOptimusSkinWeightsAsVertexMaskDataInterface::GetDebugDrawIncludedBonesPropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 80 · prototype

```
UE_API FName UOptimusSkinWeightsAsVertexMaskDataInterface::GetDebugDrawIncludedBonesPropertyName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57186)

<a id="sym-57227"></a>

## UOptimusSkinWeightsAsVertexMaskDataProvider::Init

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 99 · prototype

```
void UOptimusSkinWeightsAsVertexMaskDataProvider::Init(const UOptimusSkinWeightsAsVertexMaskDataInterface * InDataInterface,USkeletalMeshComponent * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0058.md#sym-57200)

<a id="sym-57228"></a>

## UOptimusSkinWeightsAsVertexMaskDataProvider::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 101 · prototype

```
void UOptimusSkinWeightsAsVertexMaskDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

[Разбор связанной реализации](symbols-0058.md#sym-57199)

<a id="sym-57229"></a>

## UOptimusSkinWeightsAsVertexMaskDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 118 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSkinWeightsAsVertexMaskDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57201)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57230"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::FOptimusSkinWeightsAsVertexMaskDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 131 · prototype

```
FOptimusSkinWeightsAsVertexMaskDataProviderProxy::FOptimusSkinWeightsAsVertexMaskDataProviderProxy()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-57231"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 134 · prototype

```
bool FOptimusSkinWeightsAsVertexMaskDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57203)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57232"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 135 · prototype

```
void FOptimusSkinWeightsAsVertexMaskDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57204)

<a id="sym-57233"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::GatherPermutations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 136 · prototype

```
void FOptimusSkinWeightsAsVertexMaskDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57206)

<a id="sym-57234"></a>

## FOptimusSkinWeightsAsVertexMaskDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinWeightsAsVertexMask.h, строка 137 · prototype

```
void FOptimusSkinWeightsAsVertexMaskDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57207)

<a id="sym-57235"></a>

## UOptimusSkinnedMeshDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 21 · function

```
FString UOptimusSkinnedMeshDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Skinned Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("Skinned Mesh")
```

<a id="sym-57236"></a>

## UOptimusSkinnedMeshDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 26 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSkinnedMeshDataInterface::GetPinDefinitions() const
```

AST · строки 26–42

```
28 Объявляет — FName Vertex(UOptimusSkinnedMeshComponentSource::Domains::Vertex);
29 Объявляет — FName Triangle(UOptimusSkinnedMeshComponentSource::Domains::Triangle);
31 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
32 Вызывает Defs.Add({"NumVertices", "ReadNumVertices", false})
33 Вызывает Defs.Add({"Position", "ReadPosition", Vertex, "ReadNumVertices", false})
34 Вызывает Defs.Add({"TangentX", "ReadTangentX", Vertex, "ReadNumVertices", false})
35 Вызывает Defs.Add({"TangentZ", "ReadTangentZ", Vertex, "ReadNumVertices", false})
36 Вызывает Defs.Add({"NumUVChannels", "ReadNumUVChannels", false})
37 Вызывает Defs.Add({"UV", "ReadUV", {{Vertex, "ReadNumVertices"}, {Optimus::DomainName::UVChannel, "ReadNumUVChannels"}}, false})
38 Вызывает Defs.Add({"Color", "ReadColor", Vertex, "ReadColor", false})
39 Вызывает Defs.Add({"NumTriangles", "ReadNumTriangles", false})
40 Вызывает Defs.Add({"IndexBuffer", "ReadIndexBuffer", Triangle, 3, "ReadNumTriangles", false})
41 Возвращает Defs
```

<a id="sym-57237"></a>

## UOptimusSkinnedMeshDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 45 · function

```
TSubclassOf<UActorComponent> UOptimusSkinnedMeshDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-57238"></a>

## UOptimusSkinnedMeshDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 51 · function

```
void UOptimusSkinnedMeshDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 51–95

```
53 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
57 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumTriangles")) .AddReturnType(EShaderFundamentalType::Uint)
61 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumUVChannels")) .AddReturnType(EShaderFundamentalType::Uint)
65 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadIndexBuffer")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
70 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPosition")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
75 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadTangentX")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
80 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadTangentZ")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
85 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadUV")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
91 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadColor")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-57239"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 98 · function

```
FSkinnedMeshDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 98–112

```
111 Вызывает InOutBuilder.AddNestedStruct<FSkinnedMeshDataInterfaceParameters>(UID)
```

<a id="sym-57240"></a>

## UOptimusSkinnedMeshDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 116 · function

```
TCHAR const * UOptimusSkinnedMeshDataInterface::GetShaderVirtualPath() const
```

AST · строки 116–119

```
118 Возвращает TemplateFilePath
```

<a id="sym-57241"></a>

## UOptimusSkinnedMeshDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 121 · function

```
void UOptimusSkinnedMeshDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 121–124

```
123 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57242"></a>

## UOptimusSkinnedMeshDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 126 · function

```
void UOptimusSkinnedMeshDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 126–136

```
128 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
133 Объявляет — FString TemplateFile;
134 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
135 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57243"></a>

## UOptimusSkinnedMeshDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 138 · function

```
UComputeDataProvider * UOptimusSkinnedMeshDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 138–143

```
140 Объявляет — UOptimusSkinnedMeshDataProvider* Provider = NewObject<UOptimusSkinnedMeshDataProvider>();
141 Записывает в Provider->SkinnedMesh значение Cast<USkinnedMeshComponent>(InBinding)
142 Возвращает Provider
```

<a id="sym-57244"></a>

## UOptimusSkinnedMeshDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 146 · function

```
FComputeDataProviderRenderProxy * UOptimusSkinnedMeshDataProvider::GetRenderProxy()
```

AST · строки 146–149

```
148 Возвращает new FOptimusSkinnedMeshDataProviderProxy(SkinnedMesh.Get())
```

<a id="sym-57245"></a>

## FOptimusSkinnedMeshDataProviderProxy::FOptimusSkinnedMeshDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 152 · function

```
FOptimusSkinnedMeshDataProviderProxy::FOptimusSkinnedMeshDataProviderProxy(USkinnedMeshComponent * SkinnedMeshComponent)
```

AST · строки 152–159

```
154 Если (SkinnedMeshComponent && SkinnedMeshComponent->IsRegistered())
156   Записывает в SceneInterface значение SkinnedMeshComponent->GetScene()
157   Записывает в ComponentId значение SkinnedMeshComponent->GetPrimitiveSceneId()
```

<a id="sym-57246"></a>

## FOptimusSkinnedMeshDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 161 · function

```
bool FOptimusSkinnedMeshDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 161–174

```
163 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
164 Если (!SkeletalMeshObject)
166   Возвращает false
168 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
170   Возвращает false
173 Возвращает true
```

<a id="sym-57247"></a>

## FOptimusSkinnedMeshDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 176 · function

```
void FOptimusSkinnedMeshDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 176–192

```
178 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
180 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
181 Объявляет — FSkeletalMeshRenderData& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
182 Объявляет — FSkeletalMeshLODRenderData* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
184 Объявляет — FRawStaticIndexBuffer16or32Interface* IndexBufferInterface = LodRenderData->MultiSizeIndexContainer.GetIndexBuffer();
186 Записывает в IndexBufferSRV значение IndexBufferInterface->GetOrCreateSRV(GraphBuilder.RHICmdList)
187 Записывает в TangentsSRV значение LodRenderData->StaticVertexBuffers.StaticMeshVertexBuffer.GetOrCreateTangentsSRV(GraphBuilder.RHICmdList)
188 Записывает в TexCoordsSRV значение LodRenderData->StaticVertexBuffers.StaticMeshVertexBuffer.GetOrCreateTexCoordsSRV(GraphBuilder.RHICmdList)
191 Записывает в ColorsSRV значение LodRenderData->StaticVertexBuffers.ColorVertexBuffer.GetColorComponentsSRV()
```

<a id="sym-57248"></a>

## FOptimusSkinnedMeshDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.cpp, строка 194 · function

```
void FOptimusSkinnedMeshDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 194–231

```
196 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
198 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
199 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
200 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
202 Объявляет — FRHIShaderResourceView* NullSRVBinding = GWhiteVertexBufferWithSRV->ShaderResourceViewRHI.GetReference();
204 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
205 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
207   Объявляет — FRHIShaderResourceView* MeshIndexBufferSRV = IndexBufferSRV;
208   Объявляет — FRHIShaderResourceView* MeshVertexBufferSRV = LodRenderData->StaticVertexBuffers.PositionVertexBuffer.GetSRV();
209   Объявляет — FRHIShaderResourceView* MeshTangentBufferSRV = TangentsSRV;
210   Объявляет — FRHIShaderResourceView* MeshUVBufferSRV = TexCoordsSRV;
211   Объявляет — FRHIShaderResourceView* MeshColorBufferSRV = ColorsSRV;
213   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
214   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
215   Записывает в Parameters.NumTriangles значение LodRenderData->GetTotalFaces()
216   Записывает в Parameters.NumUVChannels значение LodRenderData->StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
217   Записывает в Parameters.IndexBuffer значение MeshIndexBufferSRV != nullptr ? MeshIndexBufferSRV : NullSRVBinding
218   Записывает в Parameters.PositionInputBuffer значение MeshVertexBufferSRV != nullptr ? MeshVertexBufferSRV : NullSRVBinding
219   Записывает в Parameters.TangentInputBuffer значение MeshTangentBufferSRV != nullptr ? MeshTangentBufferSRV : NullSRVBinding
220   Записывает в Parameters.UVInputBuffer значение MeshUVBufferSRV != nullptr ? MeshUVBufferSRV : NullSRVBinding
221   Записывает в Parameters.ColorInputBuffer значение MeshColorBufferSRV != nullptr ? MeshColorBufferSRV : NullSRVBinding
229   Записывает в Parameters.ColorIndexMask значение MeshColorBufferSRV != nullptr ? ~0u : 0
```

<a id="sym-57249"></a>

## UOptimusSkinnedMeshDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 27 · prototype

```
UE_API FString UOptimusSkinnedMeshDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57235)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57250"></a>

## UOptimusSkinnedMeshDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 28 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UOptimusSkinnedMeshDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57236)

<a id="sym-57251"></a>

## UOptimusSkinnedMeshDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 29 · prototype

```
UE_API TSubclassOf<UActorComponent> UOptimusSkinnedMeshDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57237)

<a id="sym-57252"></a>

## UOptimusSkinnedMeshDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 33 · function

```
TCHAR const * UOptimusSkinnedMeshDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "SkinnedMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("SkinnedMesh")
```

<a id="sym-57253"></a>

## UOptimusSkinnedMeshDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 34 · function

```
bool UOptimusSkinnedMeshDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-57254"></a>

## UOptimusSkinnedMeshDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 35 · prototype

```
UE_API void UOptimusSkinnedMeshDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57238)

<a id="sym-57255"></a>

## UOptimusSkinnedMeshDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 36 · prototype

```
UE_API void UOptimusSkinnedMeshDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57256"></a>

## UOptimusSkinnedMeshDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 37 · prototype

```
UE_API TCHAR const * UOptimusSkinnedMeshDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57240)

<a id="sym-57257"></a>

## UOptimusSkinnedMeshDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 38 · prototype

```
UE_API void UOptimusSkinnedMeshDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57241)

<a id="sym-57258"></a>

## UOptimusSkinnedMeshDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 39 · prototype

```
UE_API void UOptimusSkinnedMeshDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57242)

<a id="sym-57259"></a>

## UOptimusSkinnedMeshDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 40 · prototype

```
UE_API UComputeDataProvider * UOptimusSkinnedMeshDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57243)

<a id="sym-57260"></a>

## UOptimusSkinnedMeshDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 57 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSkinnedMeshDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57244)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57261"></a>

## FOptimusSkinnedMeshDataProviderProxy::FOptimusSkinnedMeshDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 64 · prototype

```
FOptimusSkinnedMeshDataProviderProxy::FOptimusSkinnedMeshDataProviderProxy(USkinnedMeshComponent * SkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57245)

<a id="sym-57262"></a>

## FOptimusSkinnedMeshDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 67 · prototype

```
bool FOptimusSkinnedMeshDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57246)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57263"></a>

## FOptimusSkinnedMeshDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 68 · prototype

```
void FOptimusSkinnedMeshDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57247)

<a id="sym-57264"></a>

## FOptimusSkinnedMeshDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMesh.h, строка 69 · prototype

```
void FOptimusSkinnedMeshDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57248)

<a id="sym-57265"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 16 · function

```
FString UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Execute Skinned Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("Execute Skinned Mesh")
```

<a id="sym-57266"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 21 · function

```
FName UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetCategory() const
```

AST · строки 21–24

```
23 Возвращает CategoryName::ExecutionDataInterfaces
```

<a id="sym-57267"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 26 · function

```
TArray<FOptimusCDIPinDefinition> UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetPinDefinitions() const
```

AST · строки 26–31

```
28 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
29 Вызывает Defs.Add({ "NumThreads", "ReadNumThreads" })
30 Возвращает Defs
```

<a id="sym-57268"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 34 · function

```
TSubclassOf<UActorComponent> UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-57269"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 40 · function

```
void UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 40–45

```
42 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumThreads")) .AddReturnType(EShaderFundamentalType::Int, 3)
```

<a id="sym-57270"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 49 · function

```
FSkinedMeshExecDataInterfaceParameters, SHADER_PARAMETER(FIntVector,NumThreads)
```

Границы Ctags · строки 49–55

```
54 Вызывает InOutBuilder.AddNestedStruct<FSkinedMeshExecDataInterfaceParameters>(UID)
```

<a id="sym-57271"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 59 · function

```
TCHAR const * UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderVirtualPath() const
```

AST · строки 59–62

```
61 Возвращает TemplateFilePath
```

<a id="sym-57272"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 64 · function

```
void UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 64–67

```
66 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57273"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 69 · function

```
void UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 69–79

```
71 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
76 Объявляет — FString TemplateFile;
77 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
78 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57274"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 81 · function

```
UComputeDataProvider * UDEPRECATED_OptimusSkinnedMeshExecDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–84

```
83 Возвращает nullptr
```

<a id="sym-57275"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetSelectedExecutionDomainName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.cpp, строка 86 · function

```
FName UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetSelectedExecutionDomainName() const
```

AST · строки 86–99

```
88 Если (Domain == EOptimusSkinnedMeshExecDomain::Vertex)
90   Возвращает UOptimusSkinnedMeshComponentSource::Domains::Vertex
93 Если (Domain == EOptimusSkinnedMeshExecDomain::Triangle)
95   Возвращает UOptimusSkinnedMeshComponentSource::Domains::Triangle
98 Возвращает NAME_None
```

<a id="sym-57276"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 39 · prototype

```
UE_API FString UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57265)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57277"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 40 · prototype

```
UE_API FName UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetCategory() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57266)

<a id="sym-57278"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::IsVisible

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 41 · function

```
bool UDEPRECATED_OptimusSkinnedMeshExecDataInterface::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-57279"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 42 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57267)

<a id="sym-57280"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 43 · prototype

```
UE_API TSubclassOf<UActorComponent> UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57268)

<a id="sym-57281"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 47 · function

```
TCHAR const * UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "SkinnedMeshExec". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает TEXT("SkinnedMeshExec")
```

<a id="sym-57282"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::IsExecutionInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 48 · function

```
bool UDEPRECATED_OptimusSkinnedMeshExecDataInterface::IsExecutionInterface() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-57283"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 49 · function

```
bool UDEPRECATED_OptimusSkinnedMeshExecDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-57284"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 50 · prototype

```
UE_API void UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57269)

<a id="sym-57285"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 51 · prototype

```
UE_API void UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57286"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 52 · prototype

```
UE_API TCHAR const * UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57271)

<a id="sym-57287"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 53 · prototype

```
UE_API void UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57272)

<a id="sym-57288"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 54 · prototype

```
UE_API void UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57273)

<a id="sym-57289"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 55 · prototype

```
UE_API UComputeDataProvider * UDEPRECATED_OptimusSkinnedMeshExecDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57274)

<a id="sym-57290"></a>

## UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetSelectedExecutionDomainName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshExec.h, строка 59 · prototype

```
UE_API FName UDEPRECATED_OptimusSkinnedMeshExecDataInterface::GetSelectedExecutionDomainName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57275)

Комментарий исходника

```
~ Begin IOptimusDeprecatedExecutionDataInterface Interface
```

<a id="sym-57291"></a>

## UOptimusSkinnedMeshReadDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 24 · function

```
FString UOptimusSkinnedMeshReadDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Read Skinned Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TEXT("Read Skinned Mesh")
```

<a id="sym-57292"></a>

## UOptimusSkinnedMeshReadDataInterface::GetCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 29 · function

```
FName UOptimusSkinnedMeshReadDataInterface::GetCategory() const
```

AST · строки 29–32

```
31 Возвращает CategoryName::DataInterfaces
```

<a id="sym-57293"></a>

## UOptimusSkinnedMeshReadDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 34 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSkinnedMeshReadDataInterface::GetPinDefinitions() const
```

AST · строки 34–42

```
36 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
37 Вызывает Defs.Add({ "Position", "ReadPosition", Optimus::DomainName::Vertex, "ReadNumVertices" })
38 Вызывает Defs.Add({ "TangentX", "ReadTangentX", Optimus::DomainName::Vertex, "ReadNumVertices" })
39 Вызывает Defs.Add({ "TangentZ", "ReadTangentZ", Optimus::DomainName::Vertex, "ReadNumVertices" })
40 Вызывает Defs.Add({ "Color", "ReadColor", Optimus::DomainName::Vertex, "ReadNumVertices" })
41 Возвращает Defs
```

<a id="sym-57294"></a>

## UOptimusSkinnedMeshReadDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 45 · function

```
TSubclassOf<UActorComponent> UOptimusSkinnedMeshReadDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-57295"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 59 · prototype

```
ENUM_CLASS_FLAGS(ESkinnedMeshReadDataInterfaceInputSelectorMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-57296"></a>

## UOptimusSkinnedMeshReadDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 61 · function

```
void UOptimusSkinnedMeshReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 61–86

```
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
67 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPosition")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
72 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadTangentX")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
77 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadTangentZ")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
82 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadColor")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-57297"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 89 · function

```
FSkinnedMeshReadDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 89–103

```
102 Вызывает InOutBuilder.AddNestedStruct<FSkinnedMeshReadDataInterfaceParameters>(UID)
```

<a id="sym-57298"></a>

## UOptimusSkinnedMeshReadDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 107 · function

```
TCHAR const * UOptimusSkinnedMeshReadDataInterface::GetShaderVirtualPath() const
```

AST · строки 107–110

```
109 Возвращает TemplateFilePath
```

<a id="sym-57299"></a>

## UOptimusSkinnedMeshReadDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 112 · function

```
void UOptimusSkinnedMeshReadDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 112–115

```
114 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57300"></a>

## UOptimusSkinnedMeshReadDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 117 · function

```
void UOptimusSkinnedMeshReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 117–127

```
119 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
124 Объявляет — FString TemplateFile;
125 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
126 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57301"></a>

## UOptimusSkinnedMeshReadDataInterface::GetDefines

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 129 · function

```
void UOptimusSkinnedMeshReadDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

AST · строки 129–140

```
131 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition( TEXT("OPTIMUS_SKINNED_MESH_READ_POSITION"), FString::FromInt(static_cast<uint32>(EMeshDeformerOutputBuffer::SkinnedMeshPosition))))
134 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition( TEXT("OPTIMUS_SKINNED_MESH_READ_TANGENTS"), FString::FromInt(static_cast<uint32>(EMeshDeformerOutputBuffer::SkinnedMeshTangents))))
137 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition( TEXT("OPTIMUS_SKINNED_MESH_READ_COLOR"), FString::FromInt(static_cast<uint32>(EMeshDeformerOutputBuffer::SkinnedMeshVertexColor))))
```

<a id="sym-57302"></a>

## UOptimusSkinnedMeshReadDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 142 · function

```
UComputeDataProvider * UOptimusSkinnedMeshReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 142–148

```
144 Объявляет — UOptimusSkinnedMeshReadDataProvider* Provider = NewObject<UOptimusSkinnedMeshReadDataProvider>();
145 Записывает в Provider->SkinnedMesh значение Cast<USkinnedMeshComponent>(InBinding)
146 Записывает в Provider->InputMask значение InInputMask
147 Возвращает Provider
```

<a id="sym-57303"></a>

## UOptimusSkinnedMeshReadDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 150 · function

```
FComputeDataProviderRenderProxy * UOptimusSkinnedMeshReadDataProvider::GetRenderProxy()
```

AST · строки 150–163

```
152 Объявляет — bool bIsPrimary = true;
153 Объявляет — FName ExecGroup;
155 Если (WeakDeformerInstance.IsValid())
157   Объявляет — UOptimusDeformerInstance* Instance = WeakDeformerInstance.Get();
158   Записывает в bIsPrimary значение (SkinnedMesh.Get() == Instance->GetMeshComponent())
159   Записывает в ExecGroup значение Instance->CurrentExecutionGroupName
162 Возвращает new FOptimusSkinnedMeshReadDataProviderProxy(SkinnedMesh.Get(), InputMask, bIsPrimary, ExecGroup)
```

<a id="sym-57304"></a>

## UOptimusSkinnedMeshReadDataProvider::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 165 · function

```
void UOptimusSkinnedMeshReadDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

Выполняет присваивание WeakDeformerInstance из InInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в WeakDeformerInstance значение InInstance
```

<a id="sym-57305"></a>

## FOptimusSkinnedMeshReadDataProviderProxy::FOptimusSkinnedMeshReadDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 170 · function

```
FOptimusSkinnedMeshReadDataProviderProxy::FOptimusSkinnedMeshReadDataProviderProxy(USkinnedMeshComponent * InSkinnedMeshComponent,uint64 InInputMask,bool bInIsPrimaryComponent,FName InReaderExecutionGroup)
```

AST · строки 170–180

```
172 Если (InSkinnedMeshComponent && InSkinnedMeshComponent->IsRegistered())
174   Записывает в SceneInterface значение InSkinnedMeshComponent->GetScene()
175   Записывает в ComponentId значение InSkinnedMeshComponent->GetPrimitiveSceneId()
177 Записывает в InputMask значение InInputMask
178 Записывает в bIsPrimaryComponent значение bInIsPrimaryComponent
179 Записывает в ReaderExecutionGroup значение InReaderExecutionGroup
```

<a id="sym-57306"></a>

## FOptimusSkinnedMeshReadDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 182 · function

```
bool FOptimusSkinnedMeshReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 182–201

```
184 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
186   Возвращает false
189 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
190 Если (!SkeletalMeshObject)
192   Возвращает false
195 Если (FSkeletalMeshDeformerHelpers::GetIndexOfFirstAvailableSection(SkeletalMeshObject, SkeletalMeshObject->GetLOD()) == INDEX_NONE)
197   Возвращает false
200 Возвращает true
```

<a id="sym-57307"></a>

## FOptimusSkinnedMeshReadDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 203 · function

```
void FOptimusSkinnedMeshReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 203–239

```
205 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
207 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
208 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
209 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
211 Записывает в TangentsSRV значение LodRenderData->StaticVertexBuffers.StaticMeshVertexBuffer.GetOrCreateTangentsSRV(GraphBuilder.RHICmdList)
214 Записывает в ColorsSRV значение LodRenderData->StaticVertexBuffers.ColorVertexBuffer.GetColorComponentsSRV()
219 Объявляет — FRDGBuffer* White = GraphBuilder.RegisterExternalBuffer(GWhiteVertexBufferWithRDG->Buffer);
221 Объявляет — FRDGBuffer* DeformedPositionBuffer = (InputMask & static_cast<uint64>(ESkinnedMeshReadDataInterfaceInputSelectorMask::Position)) ? FSkeletalMeshDeformerHelpers::GetAllocatedPositionBuffer(GraphBuilder, SkeletalMeshObject, LodIndex) : nullptr;
224 Записывает в PositionBufferSRV значение GraphBuilder.CreateSRV(DeformedPositionBuffer ? DeformedPositionBuffer : White, PF_R32_FLOAT)
227 Объявляет — const EPixelFormat TangentsFormat = IsOpenGLPlatform(GMaxRHIShaderPlatform) ? PF_R16G16B16A16_SINT : PF_R16G16B16A16_SNORM;
229 Объявляет — FRDGBuffer* DeformedTangentBuffer = ((InputMask & static_cast<uint64>(ESkinnedMeshReadDataInterfaceInputSelectorMask::TangentX)) || (InputMask & static_cast<uint64>(ESkinnedMeshReadDataInterfaceInputSelectorMask::TangentZ))) ? FSkeletalMeshDeformerHelpers::GetAllocatedTangentBuffer(GraphBuilder, SkeletalMeshObject, LodIndex) : nullptr;
233 Записывает в TangentBufferSRV значение GraphBuilder.CreateSRV(DeformedTangentBuffer ? DeformedTangentBuffer : White, TangentsFormat)
235 Объявляет — FRDGBuffer* DeformedColorBuffer = (InputMask & static_cast<uint64>(ESkinnedMeshReadDataInterfaceInputSelectorMask::Color)) ? FSkeletalMeshDeformerHelpers::GetAllocatedColorBuffer(GraphBuilder, SkeletalMeshObject, LodIndex) : nullptr;
238 Записывает в ColorBufferSRV значение GraphBuilder.CreateSRV(DeformedColorBuffer ? DeformedColorBuffer : White, PF_R8G8B8A8)
```

<a id="sym-57308"></a>

## FOptimusSkinnedMeshReadDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.cpp, строка 241 · function

```
void FOptimusSkinnedMeshReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 241–285

```
243 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
245 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
246 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
247 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
252 Объявляет — const EMeshDeformerOutputBuffer ReadableBuffers = FOptimusSkinnedMeshTrackingExtension::GetReadableDeformedBuffers( SceneInterface, ComponentId, ReaderExecutionGroup, bIsPrimaryComponent);
255 Объявляет — FRHIShaderResourceView* NullSRVBinding = GWhiteVertexBufferWithSRV->ShaderResourceViewRHI.GetReference();
257 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
258 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
260   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
261   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
263   Записывает в Parameters.PositionBufferSRV значение PositionBufferSRV
264   Записывает в Parameters.TangentBufferSRV значение TangentBufferSRV
265   Записывает в Parameters.ColorBufferSRV значение ColorBufferSRV
267   Объявляет — FRHIShaderResourceView* MeshVertexBufferSRV = LodRenderData->StaticVertexBuffers.PositionVertexBuffer.GetSRV();
268   Объявляет — FRHIShaderResourceView* MeshTangentBufferSRV = TangentsSRV;
269   Объявляет — FRHIShaderResourceView* MeshColorBufferSRV = ColorsSRV;
271   Записывает в Parameters.PositionStaticBuffer значение MeshVertexBufferSRV != nullptr ? MeshVertexBufferSRV : NullSRVBinding
272   Записывает в Parameters.TangentStaticBuffer значение MeshTangentBufferSRV != nullptr ? MeshTangentBufferSRV : NullSRVBinding
273   Записывает в Parameters.ColorStaticBuffer значение MeshColorBufferSRV != nullptr ? MeshColorBufferSRV : NullSRVBinding
281   Записывает в Parameters.ColorIndexMask значение MeshColorBufferSRV != nullptr ? ~0u : 0
283   Записывает в Parameters.ReadableOutputBuffers значение static_cast<uint32>(ReadableBuffers)
283   Операция — ;
```

<a id="sym-57309"></a>

## UOptimusSkinnedMeshReadDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 32 · prototype

```
UE_API FString UOptimusSkinnedMeshReadDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57291)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57310"></a>

## UOptimusSkinnedMeshReadDataInterface::GetCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 33 · prototype

```
UE_API FName UOptimusSkinnedMeshReadDataInterface::GetCategory() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57292)

<a id="sym-57311"></a>

## UOptimusSkinnedMeshReadDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 34 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UOptimusSkinnedMeshReadDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57293)

<a id="sym-57312"></a>

## UOptimusSkinnedMeshReadDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 35 · prototype

```
UE_API TSubclassOf<UActorComponent> UOptimusSkinnedMeshReadDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57294)

<a id="sym-57313"></a>

## UOptimusSkinnedMeshReadDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 39 · function

```
TCHAR const * UOptimusSkinnedMeshReadDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "SkinnedMeshRead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает TEXT("SkinnedMeshRead")
```

<a id="sym-57314"></a>

## UOptimusSkinnedMeshReadDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 40 · function

```
bool UOptimusSkinnedMeshReadDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-57315"></a>

## UOptimusSkinnedMeshReadDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 41 · prototype

```
UE_API void UOptimusSkinnedMeshReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57296)

<a id="sym-57316"></a>

## UOptimusSkinnedMeshReadDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 42 · prototype

```
UE_API void UOptimusSkinnedMeshReadDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57317"></a>

## UOptimusSkinnedMeshReadDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 43 · prototype

```
UE_API TCHAR const * UOptimusSkinnedMeshReadDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57298)

<a id="sym-57318"></a>

## UOptimusSkinnedMeshReadDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 44 · prototype

```
UE_API void UOptimusSkinnedMeshReadDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57299)

<a id="sym-57319"></a>

## UOptimusSkinnedMeshReadDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 45 · prototype

```
UE_API void UOptimusSkinnedMeshReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57300)

<a id="sym-57320"></a>

## UOptimusSkinnedMeshReadDataInterface::GetDefines

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 46 · prototype

```
UE_API void UOptimusSkinnedMeshReadDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57301)

<a id="sym-57321"></a>

## UOptimusSkinnedMeshReadDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 47 · prototype

```
UE_API UComputeDataProvider * UOptimusSkinnedMeshReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57302)

<a id="sym-57322"></a>

## UOptimusSkinnedMeshReadDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 68 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSkinnedMeshReadDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57303)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57323"></a>

## UOptimusSkinnedMeshReadDataProvider::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 72 · prototype

```
void UOptimusSkinnedMeshReadDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

[Разбор связанной реализации](symbols-0058.md#sym-57304)

Комментарий исходника

```
~ Begin IOptimusDeformerInstanceAccessor Interface
```

<a id="sym-57324"></a>

## FOptimusSkinnedMeshReadDataProviderProxy::FOptimusSkinnedMeshReadDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 82 · prototype

```
FOptimusSkinnedMeshReadDataProviderProxy::FOptimusSkinnedMeshReadDataProviderProxy(USkinnedMeshComponent * InSkinnedMeshComponent,uint64 InInputMask,bool bInIsPrimaryComponent,FName InReaderExecutionGroup)
```

[Разбор связанной реализации](symbols-0058.md#sym-57305)

<a id="sym-57325"></a>

## FOptimusSkinnedMeshReadDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 85 · prototype

```
bool FOptimusSkinnedMeshReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57306)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57326"></a>

## FOptimusSkinnedMeshReadDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 86 · prototype

```
void FOptimusSkinnedMeshReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57307)

<a id="sym-57327"></a>

## FOptimusSkinnedMeshReadDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshRead.h, строка 87 · prototype

```
void FOptimusSkinnedMeshReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57308)

<a id="sym-57328"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetAttributeNamePropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 20 · function

```
FName UOptimusSkinnedMeshVertexAttributeDataInterface::GetAttributeNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusSkinnedMeshVertexAttributeDataInterface, AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusSkinnedMeshVertexAttributeDataInterface, AttributeName)
```

<a id="sym-57329"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetDefaultValuePropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 25 · function

```
FName UOptimusSkinnedMeshVertexAttributeDataInterface::GetDefaultValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusSkinnedMeshVertexAttributeDataInterface, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusSkinnedMeshVertexAttributeDataInterface, DefaultValue)
```

<a id="sym-57330"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 30 · function

```
FString UOptimusSkinnedMeshVertexAttributeDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Skinned Mesh Vertex Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("Skinned Mesh Vertex Attribute")
```

<a id="sym-57331"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 36 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSkinnedMeshVertexAttributeDataInterface::GetPinDefinitions() const
```

AST · строки 36–42

```
38 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
39 Вызывает Defs.Add({"NumVertices", "ReadNumVertices", false})
40 Вызывает Defs.Add({"Value", "ReadValue", UOptimusSkinnedMeshComponentSource::Domains::Vertex, "ReadNumVertices", false})
41 Возвращает Defs
```

<a id="sym-57332"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetPropertyPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 44 · function

```
TArray<FOptimusCDIPropertyPinDefinition> UOptimusSkinnedMeshVertexAttributeDataInterface::GetPropertyPinDefinitions() const
```

AST · строки 44–52

```
46 Объявляет — TArray<FOptimusCDIPropertyPinDefinition> Defs;
47 Объявляет — const FOptimusDataTypeHandle NameType = FOptimusDataTypeRegistry::Get().FindType(*FNameProperty::StaticClass());
48 Вызывает Defs.Add({GetAttributeNamePropertyName(), NameType})
49 Вызывает Defs.Add({GetDefaultValuePropertyName(), FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass())})
51 Возвращает Defs
```

<a id="sym-57333"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 55 · function

```
TSubclassOf<UActorComponent> UOptimusSkinnedMeshVertexAttributeDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-57334"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 61 · function

```
void UOptimusSkinnedMeshVertexAttributeDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 61–71

```
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
67 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValue")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-57335"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 74 · function

```
FSkinnedMeshVertexAttributeDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 74–88

```
87 Вызывает InOutBuilder.AddNestedStruct<FSkinnedMeshVertexAttributeDataInterfaceParameters>(InUID)
```

<a id="sym-57336"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 91 · function

```
void UOptimusSkinnedMeshVertexAttributeDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 91–101

```
93 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
98 Объявляет — FString TemplateFile;
99 Вызывает LoadShaderSourceFile(TEXT("/Plugin/Optimus/Private/DataInterfaceSkinnedMeshVertexAttribute.ush"), EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
100 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57337"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 104 · function

```
void UOptimusSkinnedMeshVertexAttributeDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 104–107

```
106 Вызывает GetShaderFileHash(TEXT("/Plugin/Optimus/Private/DataInterfaceSkinnedMeshVertexAttribute.ush"), EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57338"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 110 · function

```
UComputeDataProvider * UOptimusSkinnedMeshVertexAttributeDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 110–123

```
116 Объявляет — UOptimusSkinnedMeshVertexAttributeDataProvider* Provider = NewObject<UOptimusSkinnedMeshVertexAttributeDataProvider>();
117 Записывает в Provider->SkinnedMeshComponent значение Cast<USkinnedMeshComponent>(InBinding)
118 Записывает в Provider->AttributeName значение AttributeName
119 Записывает в Provider->DefaultValue значение DefaultValue
120 Записывает в Provider->WeakDataInterface значение this
122 Возвращает Provider
```

<a id="sym-57339"></a>

## UOptimusSkinnedMeshVertexAttributeDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 126 · function

```
FComputeDataProviderRenderProxy * UOptimusSkinnedMeshVertexAttributeDataProvider::GetRenderProxy()
```

AST · строки 126–162

```
128 Объявляет — const UOptimusSkinnedMeshVertexAttributeDataInterface* DataInterface = WeakDataInterface.Get();
129 Объявляет — UOptimusDeformerInstance* DeformerInstance = WeakDeformerInstance.Get();
130 Если (DeformerInstance && DataInterface)
133   Объявляет — FOptimusValueContainerStruct ValueContainer = DeformerInstance->GetDataInterfacePropertyOverride( DataInterface, UOptimusSkinnedMeshVertexAttributeDataInterface::GetAttributeNamePropertyName() );
139   Объявляет — TValueOrError<FName, EPropertyBagResult> Value = ValueContainer.Value.GetValueName(FOptimusValueContainerStruct::ValuePropertyName);
140   Если (Value.HasValue())
142     Записывает в AttributeName значение Value.GetValue()
147   Объявляет — FOptimusValueContainerStruct ValueContainer = DeformerInstance->GetDataInterfacePropertyOverride( DataInterface, UOptimusSkinnedMeshVertexAttributeDataInterface::GetDefaultValuePropertyName() );
153   Объявляет — TValueOrError<float, EPropertyBagResult> Value = ValueContainer.Value.GetValueFloat(FOptimusValueContainerStruct::ValuePropertyName);
154   Если (Value.HasValue())
156     Записывает в DefaultValue значение Value.GetValue()
161 Возвращает new FOptimusSkinnedMeshVertexAttributeDataProviderProxy(SkinnedMeshComponent.Get(), AttributeName, DefaultValue)
```

<a id="sym-57340"></a>

## UOptimusSkinnedMeshVertexAttributeDataProvider::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 164 · function

```
void UOptimusSkinnedMeshVertexAttributeDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

Выполняет присваивание WeakDeformerInstance из InInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в WeakDeformerInstance значение InInstance
```

<a id="sym-57341"></a>

## FOptimusSkinnedMeshVertexAttributeDataProviderProxy::FOptimusSkinnedMeshVertexAttributeDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 170 · function

```
FOptimusSkinnedMeshVertexAttributeDataProviderProxy::FOptimusSkinnedMeshVertexAttributeDataProviderProxy(USkinnedMeshComponent * InSkinnedMeshComponent,FName InAttributeName,float InDefaultValue)
```

AST · строки 170–183

```
176 Если (InSkinnedMeshComponent && InSkinnedMeshComponent->IsRegistered())
178   Записывает в SceneInterface значение InSkinnedMeshComponent->GetScene()
179   Записывает в ComponentId значение InSkinnedMeshComponent->GetPrimitiveSceneId()
181 Записывает в AttributeName значение InAttributeName
182 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-57342"></a>

## FOptimusSkinnedMeshVertexAttributeDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 186 · function

```
bool FOptimusSkinnedMeshVertexAttributeDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 186–199

```
188 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
189 Если (!SkeletalMeshObject)
191   Возвращает false
193 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
195   Возвращает false
198 Возвращает true
```

<a id="sym-57343"></a>

## FOptimusSkinnedMeshVertexAttributeDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.cpp, строка 202 · function

```
void FOptimusSkinnedMeshVertexAttributeDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 202–226

```
206 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
207 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
208 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
209 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
211 Объявляет — const TStridedView<FSkinnedMeshVertexAttributeDataInterfaceParameters> ParameterArray = MakeStridedParameterView<FSkinnedMeshVertexAttributeDataInterfaceParameters>(InDispatchData);
214 Объявляет — FRHIShaderResourceView* NullSRVBinding = GWhiteVertexBufferWithSRV->ShaderResourceViewRHI.GetReference();
215 Объявляет — const FSkeletalMeshAttributeVertexBuffer* AttributeBuffer = LodRenderData->VertexAttributeBuffers.GetAttributeBuffer(AttributeName);
216 Объявляет — FRHIShaderResourceView *AttributeSRV = AttributeBuffer ? AttributeBuffer->GetSRV() : NullSRVBinding;
218 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
220   Объявляет — FSkinnedMeshVertexAttributeDataInterfaceParameters& Parameters = ParameterArray[InvocationIndex];
221   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
222   Записывает в Parameters.ValueBuffer значение AttributeSRV
223   Записывает в Parameters.bIsValid значение AttributeBuffer != nullptr
224   Записывает в Parameters.DefaultValue значение DefaultValue
```

<a id="sym-57344"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 26 · prototype

```
FString UOptimusSkinnedMeshVertexAttributeDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57330)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57345"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 27 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusSkinnedMeshVertexAttributeDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57331)

<a id="sym-57346"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetPropertyPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 28 · prototype

```
TArray<FOptimusCDIPropertyPinDefinition> UOptimusSkinnedMeshVertexAttributeDataInterface::GetPropertyPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57332)

<a id="sym-57347"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 29 · prototype

```
TSubclassOf<UActorComponent> UOptimusSkinnedMeshVertexAttributeDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57333)

<a id="sym-57348"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 33 · function

```
TCHAR const * UOptimusSkinnedMeshVertexAttributeDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "VertexAttribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("VertexAttribute")
```

<a id="sym-57349"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 34 · function

```
bool UOptimusSkinnedMeshVertexAttributeDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-57350"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 35 · prototype

```
void UOptimusSkinnedMeshVertexAttributeDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57334)

<a id="sym-57351"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 36 · prototype

```
void UOptimusSkinnedMeshVertexAttributeDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57352"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 37 · prototype

```
void UOptimusSkinnedMeshVertexAttributeDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57336)

<a id="sym-57353"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 38 · prototype

```
void UOptimusSkinnedMeshVertexAttributeDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57337)

<a id="sym-57354"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 39 · prototype

```
UComputeDataProvider * UOptimusSkinnedMeshVertexAttributeDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57338)

<a id="sym-57355"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetAttributeNamePropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 49 · prototype

```
FName UOptimusSkinnedMeshVertexAttributeDataInterface::GetAttributeNamePropertyName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57328)

<a id="sym-57356"></a>

## UOptimusSkinnedMeshVertexAttributeDataInterface::GetDefaultValuePropertyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 50 · prototype

```
FName UOptimusSkinnedMeshVertexAttributeDataInterface::GetDefaultValuePropertyName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57329)

<a id="sym-57357"></a>

## UOptimusSkinnedMeshVertexAttributeDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 74 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSkinnedMeshVertexAttributeDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57339)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57358"></a>

## UOptimusSkinnedMeshVertexAttributeDataProvider::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 77 · prototype

```
void UOptimusSkinnedMeshVertexAttributeDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

[Разбор связанной реализации](symbols-0058.md#sym-57340)

<a id="sym-57359"></a>

## FOptimusSkinnedMeshVertexAttributeDataProviderProxy::FOptimusSkinnedMeshVertexAttributeDataProviderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 87 · prototype

```
FOptimusSkinnedMeshVertexAttributeDataProviderProxy::FOptimusSkinnedMeshVertexAttributeDataProviderProxy(USkinnedMeshComponent * InSkinnedMeshComponent,FName InAttributeName,float InDefaultValue)
```

[Разбор связанной реализации](symbols-0058.md#sym-57341)

<a id="sym-57360"></a>

## FOptimusSkinnedMeshVertexAttributeDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 93 · prototype

```
bool FOptimusSkinnedMeshVertexAttributeDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57342)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57361"></a>

## FOptimusSkinnedMeshVertexAttributeDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshVertexAttribute.h, строка 94 · prototype

```
void FOptimusSkinnedMeshVertexAttributeDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57343)

<a id="sym-57362"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 34 · function

```
FString UOptimusSkinnedMeshWriteDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Write Skinned Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает TEXT("Write Skinned Mesh")
```

<a id="sym-57363"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 39 · function

```
FName UOptimusSkinnedMeshWriteDataInterface::GetCategory() const
```

AST · строки 39–42

```
41 Возвращает CategoryName::OutputDataInterfaces
```

<a id="sym-57364"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 44 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusSkinnedMeshWriteDataInterface::GetPinDefinitions() const
```

AST · строки 44–52

```
46 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
47 Вызывает Defs.Add({ "Position", "WritePosition", Optimus::DomainName::Vertex, "ReadNumVertices" })
48 Вызывает Defs.Add({ "TangentX", "WriteTangentX", Optimus::DomainName::Vertex, "ReadNumVertices" })
49 Вызывает Defs.Add({ "TangentZ", "WriteTangentZ", Optimus::DomainName::Vertex, "ReadNumVertices" })
50 Вызывает Defs.Add({ "Color", "WriteColor", Optimus::DomainName::Vertex, "ReadNumVertices" })
51 Возвращает Defs
```

<a id="sym-57365"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 55 · function

```
TSubclassOf<UActorComponent> UOptimusSkinnedMeshWriteDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-57366"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 61 · function

```
void UOptimusSkinnedMeshWriteDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 61–66

```
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
```

<a id="sym-57367"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 76 · prototype

```
ENUM_CLASS_FLAGS(ESkinnedMeshWriteDataInterfaceOutputSelectorMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-57368"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetSupportedOutputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 79 · function

```
void UOptimusSkinnedMeshWriteDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 79–100

```
81 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WritePosition")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
86 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteTangentX")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4)
91 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteTangentZ")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4)
96 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteColor")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4)
```

<a id="sym-57369"></a>

## SHADER_PARAMETER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 103 · function

```
FSkinedMeshWriteDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 103–112

```
111 Вызывает InOutBuilder.AddNestedStruct<FSkinedMeshWriteDataInterfaceParameters>(UID)
```

<a id="sym-57370"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 116 · function

```
TCHAR const * UOptimusSkinnedMeshWriteDataInterface::GetShaderVirtualPath() const
```

AST · строки 116–119

```
118 Возвращает TemplateFilePath
```

<a id="sym-57371"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 121 · function

```
void UOptimusSkinnedMeshWriteDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 121–124

```
123 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-57372"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 126 · function

```
void UOptimusSkinnedMeshWriteDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 126–136

```
128 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
133 Объявляет — FString TemplateFile;
134 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
135 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-57373"></a>

## UOptimusSkinnedMeshWriteDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 138 · function

```
UComputeDataProvider * UOptimusSkinnedMeshWriteDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 138–144

```
140 Объявляет — UOptimusSkinnedMeshWriteDataProvider* Provider = NewObject<UOptimusSkinnedMeshWriteDataProvider>();
141 Записывает в Provider->SkinnedMesh значение Cast<USkinnedMeshComponent>(InBinding)
142 Записывает в Provider->OutputMask значение InOutputMask
143 Возвращает Provider
```

<a id="sym-57374"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetOutputBuffer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 146 · function

```
EMeshDeformerOutputBuffer UOptimusSkinnedMeshWriteDataInterface::GetOutputBuffer(int32 InBoundOutputFunctionIndex) const
```

AST · строки 146–163

```
149 Если (InBoundOutputFunctionIndex == 0)
151   Возвращает EMeshDeformerOutputBuffer::SkinnedMeshPosition
153 Если (InBoundOutputFunctionIndex == 1 || InBoundOutputFunctionIndex == 2)
155   Возвращает EMeshDeformerOutputBuffer::SkinnedMeshTangents
157 Если (InBoundOutputFunctionIndex == 3)
159   Возвращает EMeshDeformerOutputBuffer::SkinnedMeshVertexColor
162 Возвращает EMeshDeformerOutputBuffer::None
```

<a id="sym-57375"></a>

## UOptimusSkinnedMeshWriteDataProvider::UOptimusSkinnedMeshWriteDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 166 · function

```
UOptimusSkinnedMeshWriteDataProvider::UOptimusSkinnedMeshWriteDataProvider(FVTableHelper & Helper)
```

AST · строки 166–169

```
167 Инициализирует — : Super(Helper)
168 Пустое тело функции.
```

<a id="sym-57376"></a>

## UOptimusSkinnedMeshWriteDataProvider::InitializePerKernelInputOutputMasks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 171 · function

```
void UOptimusSkinnedMeshWriteDataProvider::InitializePerKernelInputOutputMasks(TMap<int32,FInputOutputMask> && InPerKernelMasks)
```

AST · строки 171–174

```
173 Записывает в PerKernelMasks значение MoveTemp(InPerKernelMasks)
```

<a id="sym-57377"></a>

## UOptimusSkinnedMeshWriteDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 176 · function

```
FComputeDataProviderRenderProxy * UOptimusSkinnedMeshWriteDataProvider::GetRenderProxy()
```

AST · строки 176–205

```
178 Объявляет — FOptimusSkinnedMeshWriteDataProviderProxy* Proxy = new FOptimusSkinnedMeshWriteDataProviderProxy();
180 Если (SkinnedMesh.IsValid() && SkinnedMesh->IsRegistered())
182   Записывает в Proxy->SceneInterface значение SkinnedMesh->GetScene()
183   Записывает в Proxy->ComponentId значение SkinnedMesh->GetPrimitiveSceneId()
185 Записывает в Proxy->OutputMask значение OutputMask
186 Записывает в Proxy->PerKernelMasks значение PerKernelMasks
188 Если (WeakDeformerInstance.IsValid())
190   Записывает в Proxy->ExecutionGroup значение WeakDeformerInstance->CurrentExecutionGroupName
193 Ветка препроцессора — #if WITH_EDITORONLY_DATA
194   Записывает в Proxy->FrameNumber значение GFrameNumber
195   Записывает в Proxy->SkeletalMeshAsset значение Cast<USkeletalMesh>(SkinnedMesh->GetSkinnedAsset())
196   Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : GeometryReadbackRequests)
198     Вызывает Proxy->GeometryReadbackRequests.Add(MoveTemp(Request))
201   Вызывает GeometryReadbackRequests.Empty()
204 Возвращает Proxy
```

<a id="sym-57378"></a>

## UOptimusSkinnedMeshWriteDataProvider::RequestReadbackDeformerGeometry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 207 · function

```
bool UOptimusSkinnedMeshWriteDataProvider::RequestReadbackDeformerGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

AST · строки 207–212

```
209 Вызывает GeometryReadbackRequests.Add(MoveTemp(InRequest))
211 Возвращает true
```

<a id="sym-57379"></a>

## UOptimusSkinnedMeshWriteDataProvider::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 215 · function

```
void UOptimusSkinnedMeshWriteDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

Выполняет присваивание WeakDeformerInstance из InInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в WeakDeformerInstance значение InInstance
```

<a id="sym-57380"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 220 · function

```
bool FOptimusSkinnedMeshWriteDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 220–250

```
222 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
224   Возвращает false
227 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
228 Если (!SkeletalMeshObject)
230   Возвращает false
233 Если (FSkeletalMeshDeformerHelpers::GetIndexOfFirstAvailableSection(SkeletalMeshObject, SkeletalMeshObject->GetLOD()) == INDEX_NONE)
235   Возвращает false
238 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
239 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
240 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
244 Если (LodRenderData->RenderSections.Num() != InValidationData.NumInvocations)
246   Возвращает false
249 Возвращает true
```

<a id="sym-57381"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 252 · function

```
void FOptimusSkinnedMeshWriteDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 252–318

```
254 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
257 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
259 Если (OutputMask & static_cast<uint64>(ESkinnedMeshWriteDataInterfaceOutputSelectorMask::Position))
261   Записывает в PositionBuffer значение FSkeletalMeshDeformerHelpers::AllocateVertexFactoryPositionBuffer(GraphBuilder, InAllocationData.ExternalAccessQueue, SkeletalMeshObject, LodIndex, TEXT("OptimusSkinnedMeshPosition"))
262   Записывает в PositionBufferUAV значение GraphBuilder.CreateUAV(PositionBuffer, PF_R32_FLOAT, ERDGUnorderedAccessViewFlags::SkipBarrier)
264 Иначе
266   Ветка препроцессора — #if WITH_EDITORONLY_DATA
267     Если (GeometryReadbackRequests.Num() > 0)
269       Записывает в PositionBuffer значение FSkeletalMeshDeformerHelpers::GetAllocatedPositionBuffer(GraphBuilder, SkeletalMeshObject, LodIndex)
274   Записывает в PositionBufferUAV значение GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalBuffer(GWhiteVertexBufferWithRDG->Buffer), PF_R32_FLOAT)
278 Объявляет — const EPixelFormat TangentsFormat = IsOpenGLPlatform(GMaxRHIShaderPlatform) ? PF_R16G16B16A16_SINT : PF_R16G16B16A16_SNORM;
280 Если ((OutputMask & static_cast<uint64>(ESkinnedMeshWriteDataInterfaceOutputSelectorMask::TangentX)) || (OutputMask & static_cast<uint64>(ESkinnedMeshWriteDataInterfaceOutputSelectorMask::TangentZ)))
283   Записывает в TangentBuffer значение FSkeletalMeshDeformerHelpers::AllocateVertexFactoryTangentBuffer(GraphBuilder, InAllocationData.ExternalAccessQueue, SkeletalMeshObject, LodIndex, TEXT("OptimusSkinnedMeshTangent"))
284   Записывает в TangentBufferUAV значение GraphBuilder.CreateUAV(TangentBuffer, TangentsFormat, ERDGUnorderedAccessViewFlags::SkipBarrier)
286 Иначе
288   Ветка препроцессора — #if WITH_EDITORONLY_DATA
289     Если (GeometryReadbackRequests.Num() > 0)
291       Записывает в TangentBuffer значение FSkeletalMeshDeformerHelpers::GetAllocatedTangentBuffer(GraphBuilder, SkeletalMeshObject, LodIndex)
296   Записывает в TangentBufferUAV значение GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalBuffer(GWhiteVertexBufferWithRDG->Buffer), TangentsFormat)
299 Если (OutputMask & static_cast<uint64>(ESkinnedMeshWriteDataInterfaceOutputSelectorMask::Color))
301   Записывает в ColorBuffer значение FSkeletalMeshDeformerHelpers::AllocateVertexFactoryColorBuffer(GraphBuilder, InAllocationData.ExternalAccessQueue, SkeletalMeshObject, LodIndex, TEXT("OptimusSkinnedMeshColor"))
303   Записывает в ColorBufferUAV значение GraphBuilder.CreateUAV(ColorBuffer, PF_R8G8B8A8, ERDGUnorderedAccessViewFlags::SkipBarrier)
305 Иначе
307   Ветка препроцессора — #if WITH_EDITORONLY_DATA
308     Если (GeometryReadbackRequests.Num() > 0)
310       Записывает в ColorBuffer значение FSkeletalMeshDeformerHelpers::GetAllocatedColorBuffer(GraphBuilder, SkeletalMeshObject, LodIndex)
315   Записывает в ColorBufferUAV значение GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalBuffer(GWhiteVertexBufferWithRDG->Buffer), PF_A32B32G32R32F)
```

<a id="sym-57382"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::PostSubmit

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 320 · function

```
void FOptimusSkinnedMeshWriteDataProviderProxy::PostSubmit(FComputeContext & Context) const
```

AST · строки 320–347

```
322 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
323 Если (!SkeletalMeshObject)
325   Завершает вызов без значения
328 Объявляет — const uint64 KernelOutputMask = PerKernelMasks.FindChecked(Context.GraphKernelIndex).OutputMask;
330 Объявляет — EMeshDeformerOutputBuffer DeformerOutputBuffers = EMeshDeformerOutputBuffer::None;
332 Если (KernelOutputMask & static_cast<uint64>(ESkinnedMeshWriteDataInterfaceOutputSelectorMask::Position))
334   Обновляет DeformerOutputBuffers операцией |= с EMeshDeformerOutputBuffer::SkinnedMeshPosition
336 Если ((KernelOutputMask & static_cast<uint64>(ESkinnedMeshWriteDataInterfaceOutputSelectorMask::TangentX)) || (KernelOutputMask & static_cast<uint64>(ESkinnedMeshWriteDataInterfaceOutputSelectorMask::TangentZ)))
339   Обновляет DeformerOutputBuffers операцией |= с EMeshDeformerOutputBuffer::SkinnedMeshTangents
341 Если (KernelOutputMask & static_cast<uint64>(ESkinnedMeshWriteDataInterfaceOutputSelectorMask::Color))
343   Обновляет DeformerOutputBuffers операцией |= с EMeshDeformerOutputBuffer::SkinnedMeshVertexColor
346 Вызывает FOptimusSkinnedMeshTrackingExtension::MarkDeformed(Context.GraphBuilder, SceneInterface, ComponentId, SkeletalMeshObject, DeformerOutputBuffers, ExecutionGroup)
```

<a id="sym-57383"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 349 · function

```
void FOptimusSkinnedMeshWriteDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 349–366

```
351 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
353 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
354 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
355 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
357 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
358 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
360   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
361   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
362   Записывает в Parameters.PositionBufferUAV значение PositionBufferUAV
363   Записывает в Parameters.TangentBufferUAV значение TangentBufferUAV
364   Записывает в Parameters.ColorBufferUAV значение ColorBufferUAV
```

<a id="sym-57384"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::GetReadbackData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 368 · function

```
void FOptimusSkinnedMeshWriteDataProviderProxy::GetReadbackData(TArray<FReadbackData> & OutReadbackData) const
```

AST · строки 368–422

```
370 Ветка препроцессора — #if WITH_EDITORONLY_DATA
371   Если (GeometryReadbackRequests.Num() > 0)
374     Операция — using FGeometryReadback = FOptimusGeometryReadbackProcessor::FGeometryReadback;
375     Операция — using FBufferReadback = FOptimusGeometryReadbackProcessor::FBufferReadback;
376     Операция — using FReadbackProcessor = FOptimusGeometryReadbackProcessor;
378     Объявляет — TSharedPtr<FGeometryReadback> GeometryReadback = MakeShared<FGeometryReadback>();
380     Записывает в GeometryReadback->FrameNumber значение FrameNumber
381     Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : GeometryReadbackRequests)
383       Вызывает GeometryReadback->GeometryReadbackRequests.Add(MoveTemp(Request))
385     Вызывает GeometryReadbackRequests.Reset()
386     Записывает в GeometryReadback->SkeletalMesh значение SkeletalMeshAsset
387     Объявляет — FSkeletalMeshObject* ReadbackMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
388     Записывает в GeometryReadback->LodIndex значение ReadbackMeshObject ? ReadbackMeshObject->GetLOD() : 0
390     Объявляет — auto SetupBufferReadback = [&OutReadbackData, this](FRDGBuffer* GPUBuffer, FBufferReadback& BufferReadback) { if (GPUBuffer) { BufferReadback.bShouldReadback = true; BufferReadback.OnReadbackCompleted_RenderThread = [&ReadbackData = BufferReadback.ReadbackData](const void* InData, int InNumBytes) { if (ensure(InNumBytes > 0)) { check(ReadbackData.Num() == 0); ReadbackData.SetNumUninitialized(InNumBytes); FPlatformMemory::Memcpy(ReadbackData.GetData(), InData, InNumBytes); } FReadbackProcessor::Get().ProcessCompletedGeometryReadback_RenderThread(); }; // Raw buffer readback request to the compute worker FComputeDataProviderRenderProxy::FReadbackData& BufferReadbackRequestRef = OutReadbackData.AddDefaulted_GetRef(); BufferReadbackRequestRef.Buffer = GPUBuffer; BufferReadbackRequestRef.NumBytes = GPUBuffer->Desc.GetSize(); BufferReadbackRequestRef.ReadbackCallback_RenderThread = &BufferReadback.OnReadbackCompleted_RenderThread; } };
415     Вызывает SetupBufferReadback(PositionBuffer, GeometryReadback->Position)
416     Вызывает SetupBufferReadback(TangentBuffer, GeometryReadback->Tangent)
417     Вызывает SetupBufferReadback(ColorBuffer, GeometryReadback->Color)
419     Вызывает FReadbackProcessor::Get().Add(GeometryReadback)
```

<a id="sym-57385"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::GetReadbackData::__anonb67e880b0102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 391 · function

```
FOptimusSkinnedMeshWriteDataProviderProxy::GetReadbackData::__anonb67e880b0102(FRDGBuffer* GPUBuffer, FBufferReadback& BufferReadback)
```

Лямбда AST · строки 391–413

```
390 Захват лямбды — [&OutReadbackData, this]
392 Если (GPUBuffer)
394   Записывает в BufferReadback.bShouldReadback значение true
395   Записывает в BufferReadback.OnReadbackCompleted_RenderThread значение [&ReadbackData = BufferReadback.ReadbackData](const void* InData, int InNumBytes) { if (ensure(InNumBytes > 0)) { check(ReadbackData.Num() == 0); ReadbackData.SetNumUninitialized(InNumBytes); FPlatformMemory::Memcpy(ReadbackData.GetData(), InData, InNumBytes); } FReadbackProcessor::Get().ProcessCompletedGeometryReadback_RenderThread(); }
408   Объявляет — FComputeDataProviderRenderProxy::FReadbackData& BufferReadbackRequestRef = OutReadbackData.AddDefaulted_GetRef();
409   Записывает в BufferReadbackRequestRef.Buffer значение GPUBuffer
410   Записывает в BufferReadbackRequestRef.NumBytes значение GPUBuffer->Desc.GetSize()
411   Записывает в BufferReadbackRequestRef.ReadbackCallback_RenderThread значение &BufferReadback.OnReadbackCompleted_RenderThread
```

<a id="sym-57386"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::GetReadbackData::__anonb67e880b0102::__anonb67e880b0202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.cpp, строка 396 · function

```
FOptimusSkinnedMeshWriteDataProviderProxy::GetReadbackData::__anonb67e880b0102::__anonb67e880b0202(const void* InData, int InNumBytes)
```

Лямбда AST · строки 396–405

```
395 Захват лямбды — [&ReadbackData = BufferReadback.ReadbackData]
397 Если (ensure(InNumBytes > 0))
399   Вызывает check(ReadbackData.Num() == 0)
400   Вызывает ReadbackData.SetNumUninitialized(InNumBytes)
401   Вызывает FPlatformMemory::Memcpy(ReadbackData.GetData(), InData, InNumBytes)
404 Вызывает FReadbackProcessor::Get().ProcessCompletedGeometryReadback_RenderThread()
```

<a id="sym-57387"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 39 · prototype

```
UE_API FString UOptimusSkinnedMeshWriteDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57362)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-57388"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 40 · prototype

```
UE_API FName UOptimusSkinnedMeshWriteDataInterface::GetCategory() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57363)

<a id="sym-57389"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 41 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UOptimusSkinnedMeshWriteDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57364)

<a id="sym-57390"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 42 · prototype

```
UE_API TSubclassOf<UActorComponent> UOptimusSkinnedMeshWriteDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57365)

<a id="sym-57391"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetClassName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 46 · function

```
TCHAR const * UOptimusSkinnedMeshWriteDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "SkinnedMeshWrite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("SkinnedMeshWrite")
```

<a id="sym-57392"></a>

## UOptimusSkinnedMeshWriteDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 47 · function

```
bool UOptimusSkinnedMeshWriteDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-57393"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetSupportedInputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 48 · prototype

```
UE_API void UOptimusSkinnedMeshWriteDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57366)

<a id="sym-57394"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetSupportedOutputs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 49 · prototype

```
UE_API void UOptimusSkinnedMeshWriteDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57368)

<a id="sym-57395"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetShaderParameters

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 50 · prototype

```
UE_API void UOptimusSkinnedMeshWriteDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57396"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetShaderVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 51 · prototype

```
UE_API TCHAR const * UOptimusSkinnedMeshWriteDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57370)

<a id="sym-57397"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetShaderHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 52 · prototype

```
UE_API void UOptimusSkinnedMeshWriteDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57371)

<a id="sym-57398"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetHLSL

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 53 · prototype

```
UE_API void UOptimusSkinnedMeshWriteDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57372)

<a id="sym-57399"></a>

## UOptimusSkinnedMeshWriteDataInterface::CreateDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 54 · prototype

```
UE_API UComputeDataProvider * UOptimusSkinnedMeshWriteDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57373)

<a id="sym-57400"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetRequiresReadback

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 55 · function

```
bool UOptimusSkinnedMeshWriteDataInterface::GetRequiresReadback() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-57401"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetRequiresPostSubmitCall

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 56 · function

```
bool UOptimusSkinnedMeshWriteDataInterface::GetRequiresPostSubmitCall() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-57402"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetRequiresPerKernelInputOutputMasks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 59 · function

```
bool UOptimusSkinnedMeshWriteDataInterface::GetRequiresPerKernelInputOutputMasks() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-57403"></a>

## UOptimusSkinnedMeshWriteDataInterface::GetOutputBuffer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 63 · prototype

```
UE_API EMeshDeformerOutputBuffer UOptimusSkinnedMeshWriteDataInterface::GetOutputBuffer(int32 InBoundOutputFunctionIndex) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57374)

Комментарий исходника

```
~ Begin IOptimusOutputBufferWriter Interface
```

<a id="sym-57404"></a>

## UOptimusSkinnedMeshWriteDataProvider::UOptimusSkinnedMeshWriteDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 81 · prototype

```
UOptimusSkinnedMeshWriteDataProvider::UOptimusSkinnedMeshWriteDataProvider()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-57405"></a>

## UOptimusSkinnedMeshWriteDataProvider::~UOptimusSkinnedMeshWriteDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 82 · prototype

```
UOptimusSkinnedMeshWriteDataProvider::~UOptimusSkinnedMeshWriteDataProvider()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-57406"></a>

## UOptimusSkinnedMeshWriteDataProvider::UOptimusSkinnedMeshWriteDataProvider

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 83 · prototype

```
UOptimusSkinnedMeshWriteDataProvider::UOptimusSkinnedMeshWriteDataProvider(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0058.md#sym-57375)

<a id="sym-57407"></a>

## UOptimusSkinnedMeshWriteDataProvider::GetRenderProxy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 92 · prototype

```
FComputeDataProviderRenderProxy * UOptimusSkinnedMeshWriteDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57377)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-57408"></a>

## UOptimusSkinnedMeshWriteDataProvider::InitializePerKernelInputOutputMasks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 93 · prototype

```
void UOptimusSkinnedMeshWriteDataProvider::InitializePerKernelInputOutputMasks(TMap<int32,FInputOutputMask> && InPerKernelMasks)
```

[Разбор связанной реализации](symbols-0058.md#sym-57376)

<a id="sym-57409"></a>

## UOptimusSkinnedMeshWriteDataProvider::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 97 · prototype

```
void UOptimusSkinnedMeshWriteDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

[Разбор связанной реализации](symbols-0058.md#sym-57379)

Комментарий исходника

```
~ Begin IOptimusDeformerInstanceAccessor Interface
```

<a id="sym-57410"></a>

## UOptimusSkinnedMeshWriteDataProvider::RequestReadbackDeformerGeometry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 102 · prototype

```
bool UOptimusSkinnedMeshWriteDataProvider::RequestReadbackDeformerGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

[Разбор связанной реализации](symbols-0058.md#sym-57378)

Комментарий исходника

```
~ Begin IOptimusDeformerGeometryReadbackProvider Interface
```

<a id="sym-57411"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 118 · prototype

```
bool FOptimusSkinnedMeshWriteDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57380)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-57412"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 119 · prototype

```
void FOptimusSkinnedMeshWriteDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57381)

<a id="sym-57413"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::GatherDispatchData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 120 · prototype

```
void FOptimusSkinnedMeshWriteDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0058.md#sym-57383)

<a id="sym-57414"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::PostSubmit

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 121 · prototype

```
void FOptimusSkinnedMeshWriteDataProviderProxy::PostSubmit(FComputeContext & Context) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57382)

<a id="sym-57415"></a>

## FOptimusSkinnedMeshWriteDataProviderProxy::GetReadbackData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/DataInterfaces/OptimusDataInterfaceSkinnedMeshWrite.h, строка 122 · prototype

```
void FOptimusSkinnedMeshWriteDataProviderProxy::GetReadbackData(TArray<FReadbackData> & OutReadbackData) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57384)

<a id="sym-57416"></a>

## UOptimusNode_AnimAttributeDataInterface::UOptimusNode_AnimAttributeDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 17 · function

```
UOptimusNode_AnimAttributeDataInterface::UOptimusNode_AnimAttributeDataInterface()
```

AST · строки 17–21

```
17 Инициализирует — : Super()
20 Вызывает EnableDynamicPins()
```

<a id="sym-57417"></a>

## UOptimusNode_AnimAttributeDataInterface::SetDataInterfaceClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 23 · function

```
void UOptimusNode_AnimAttributeDataInterface::SetDataInterfaceClass(TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass)
```

AST · строки 23–37

```
26 Вызывает Super::SetDataInterfaceClass(InDataInterfaceClass)
28 Если (UOptimusAnimAttributeDataInterface* Interface = Cast<UOptimusAnimAttributeDataInterface>(DataInterfaceData))
31   Вызывает Interface->AddAnimAttribute(TEXT("EmptyName"), NAME_None, FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass()) )
36 Вызывает DataInterfaceData->SetFlags(RF_Transactional)
```

<a id="sym-57418"></a>

## UOptimusNode_AnimAttributeDataInterface::PostEditChangeChainProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 40 · function

```
void UOptimusNode_AnimAttributeDataInterface::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 40–78

```
42 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
44 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Unspecified)
46   Объявляет — static FProperty* NameProperty = FOptimusAnimAttributeDescription::StaticStruct()->FindPropertyByName( GET_MEMBER_NAME_STRING_CHECKED(FOptimusAnimAttributeDescription, Name) );
51   Объявляет — static FProperty* BoneNameProperty = FOptimusAnimAttributeDescription::StaticStruct()->FindPropertyByName( GET_MEMBER_NAME_STRING_CHECKED(FOptimusAnimAttributeDescription, BoneName) );
56   Объявляет — static FProperty* DataTypeNameProperty = FOptimusDataTypeRef::StaticStruct()->FindPropertyByName( GET_MEMBER_NAME_STRING_CHECKED(FOptimusDataTypeRef, TypeName) );
61   Если (PropertyChangedEvent.PropertyChain.Contains(NameProperty)|| PropertyChangedEvent.PropertyChain.Contains(BoneNameProperty) || PropertyChangedEvent.PropertyChain.Contains(DataTypeNameProperty))
65     Вызывает UpdatePinNames()
68   Если (PropertyChangedEvent.PropertyChain.Contains(DataTypeNameProperty))
70     Вызывает UpdatePinTypes()
73   Если (PropertyChangedEvent.PropertyChain.GetTail()->GetValue()->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusAnimAttributeArray, InnerArray))
75     Вызывает RefreshOutputPins()
```

<a id="sym-57419"></a>

## UOptimusNode_AnimAttributeDataInterface::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 82 · function

```
void UOptimusNode_AnimAttributeDataInterface::OnDataTypeChanged(FName InTypeName)
```

AST · строки 82–88

```
84 Вызывает Super::OnDataTypeChanged(InTypeName)
86 Объявляет — UOptimusAnimAttributeDataInterface* Interface = Cast<UOptimusAnimAttributeDataInterface>(DataInterfaceData);
87 Вызывает Interface->OnDataTypeChanged(InTypeName)
```

<a id="sym-57420"></a>

## UOptimusNode_AnimAttributeDataInterface::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 90 · function

```
void UOptimusNode_AnimAttributeDataInterface::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

Передаёт управление Super::PostDuplicate с аргументами DuplicateMode. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Super::PostDuplicate(DuplicateMode)
```

<a id="sym-57421"></a>

## UOptimusNode_AnimAttributeDataInterface::UpdatePinTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 96 · function

```
void UOptimusNode_AnimAttributeDataInterface::UpdatePinTypes()
```

AST · строки 96–126

```
98 Объявляет — UOptimusAnimAttributeDataInterface* Interface = Cast<UOptimusAnimAttributeDataInterface>(DataInterfaceData);
99 Объявляет — const int32 NumAttributes = Interface->AttributeArray.Num();
102 Объявляет — TArrayView<UOptimusNodePin* const> NodePins = GetPins();
104 Объявляет — const TArray<UOptimusNodePin*> OutputPins = NodePins.FilterByPredicate( [](UOptimusNodePin* const InPin) { if (InPin->GetDirection() == EOptimusNodePinDirection::Output) { return true; } return false; } );
116 Если (ensure(NumAttributes == OutputPins.Num()))
118   Цикл — for (int32 Index = 0; Index < OutputPins.Num(); Index++)
120     Если (OutputPins[Index]->GetDataType() != Interface->AttributeArray[Index].DataType.Resolve())
122       Вызывает SetPinDataType(OutputPins[Index], Interface->AttributeArray[Index].DataType)
```

<a id="sym-57422"></a>

## UOptimusNode_AnimAttributeDataInterface::UpdatePinTypes::__anon0156fd000102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 106 · function

```
UOptimusNode_AnimAttributeDataInterface::UpdatePinTypes::__anon0156fd000102(UOptimusNodePin* const InPin)
```

Лямбда AST · строки 106–113

```
105 Захват лямбды — []
107 Если (InPin->GetDirection() == EOptimusNodePinDirection::Output)
109   Возвращает true
112 Возвращает false
```

<a id="sym-57423"></a>

## UOptimusNode_AnimAttributeDataInterface::UpdatePinNames

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 129 · function

```
void UOptimusNode_AnimAttributeDataInterface::UpdatePinNames()
```

AST · строки 129–160

```
131 Объявляет — UOptimusAnimAttributeDataInterface* Interface = Cast<UOptimusAnimAttributeDataInterface>(DataInterfaceData);
133 Объявляет — TArray<FOptimusCDIPinDefinition> PinDefinitions = Interface->GetPinDefinitions();
136 Объявляет — TArrayView<UOptimusNodePin* const> NodePins = GetPins();
138 Объявляет — const TArray<UOptimusNodePin*> OutputPins = NodePins.FilterByPredicate( [](UOptimusNodePin* const InPin) { if (InPin->GetDirection() == EOptimusNodePinDirection::Output) { return true; } return false; } );
150 Если (ensure(PinDefinitions.Num() == OutputPins.Num()))
152   Цикл — for (int32 Index = 0; Index < OutputPins.Num(); Index++)
154     Если (OutputPins[Index]->GetFName() != PinDefinitions[Index].PinName)
156       Вызывает SetPinName(OutputPins[Index], PinDefinitions[Index].PinName)
```

<a id="sym-57424"></a>

## UOptimusNode_AnimAttributeDataInterface::UpdatePinNames::__anon0156fd000202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 140 · function

```
UOptimusNode_AnimAttributeDataInterface::UpdatePinNames::__anon0156fd000202(UOptimusNodePin* const InPin)
```

Лямбда AST · строки 140–147

```
139 Захват лямбды — []
141 Если (InPin->GetDirection() == EOptimusNodePinDirection::Output)
143   Возвращает true
146 Возвращает false
```

<a id="sym-57425"></a>

## UOptimusNode_AnimAttributeDataInterface::ClearOutputPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 163 · function

```
void UOptimusNode_AnimAttributeDataInterface::ClearOutputPins()
```

AST · строки 163–169

```
165 Перебор — for (UOptimusNodePin* Pin : GetPinsByDirection(EOptimusNodePinDirection::Output, false))
167   Вызывает RemovePin(Pin)
```

<a id="sym-57426"></a>

## UOptimusNode_AnimAttributeDataInterface::RefreshOutputPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.cpp, строка 171 · function

```
void UOptimusNode_AnimAttributeDataInterface::RefreshOutputPins()
```

AST · строки 171–205

```
174 Объявляет — TMap<FName, TArray<UOptimusNodePin*>> ConnectedPinsMap;
176 Перебор — for (const UOptimusNodePin* Pin : GetPins())
178   Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
180     Записывает в ConnectedPinsMap.Add(Pin->GetFName()) значение Pin->GetConnectedPins()
184 Вызывает ClearOutputPins()
186 Объявляет — UOptimusAnimAttributeDataInterface* Interface = Cast<UOptimusAnimAttributeDataInterface>(DataInterfaceData);
187 Перебор — for (const FOptimusAnimAttributeDescription& Attribute : Interface->AttributeArray)
189   Вызывает AddPin(Attribute.PinName, EOptimusNodePinDirection::Output, {}, Attribute.DataType)
192 Перебор — for (UOptimusNodePin* AddedPin : GetPins())
194   Если (AddedPin->GetDirection() == EOptimusNodePinDirection::Output)
196     Если (TArray<UOptimusNodePin*>* ConnectedPins = ConnectedPinsMap.Find(AddedPin->GetFName()))
198       Перебор — for (UOptimusNodePin* ConnectedPin : *ConnectedPins)
200         Вызывает GetOwningGraph()->AddLink(AddedPin, ConnectedPin)
```

<a id="sym-57427"></a>

## UOptimusNode_AnimAttributeDataInterface::UOptimusNode_AnimAttributeDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 17 · prototype

```
UOptimusNode_AnimAttributeDataInterface::UOptimusNode_AnimAttributeDataInterface()
```

[Разбор связанной реализации](symbols-0058.md#sym-57416)

<a id="sym-57428"></a>

## UOptimusNode_AnimAttributeDataInterface::SetDataInterfaceClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 20 · prototype

```
void UOptimusNode_AnimAttributeDataInterface::SetDataInterfaceClass(TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass)
```

[Разбор связанной реализации](symbols-0058.md#sym-57417)

Комментарий исходника

```
UOptimusNode_DataInterface overrides
```

<a id="sym-57429"></a>

## UOptimusNode_AnimAttributeDataInterface::PostEditChangeChainProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 23 · prototype

```
void UOptimusNode_AnimAttributeDataInterface::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57418)

<a id="sym-57430"></a>

## UOptimusNode_AnimAttributeDataInterface::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 27 · prototype

```
void UOptimusNode_AnimAttributeDataInterface::OnDataTypeChanged(FName InTypeName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57419)

<a id="sym-57431"></a>

## UOptimusNode_AnimAttributeDataInterface::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 31 · prototype

```
void UOptimusNode_AnimAttributeDataInterface::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0058.md#sym-57420)

Комментарий исходника

```
UObject overrides
```

<a id="sym-57432"></a>

## UOptimusNode_AnimAttributeDataInterface::UpdatePinTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 34 · prototype

```
void UOptimusNode_AnimAttributeDataInterface::UpdatePinTypes()
```

[Разбор связанной реализации](symbols-0058.md#sym-57421)

<a id="sym-57433"></a>

## UOptimusNode_AnimAttributeDataInterface::UpdatePinNames

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 35 · prototype

```
void UOptimusNode_AnimAttributeDataInterface::UpdatePinNames()
```

[Разбор связанной реализации](symbols-0058.md#sym-57423)

<a id="sym-57434"></a>

## UOptimusNode_AnimAttributeDataInterface::ClearOutputPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 37 · prototype

```
void UOptimusNode_AnimAttributeDataInterface::ClearOutputPins()
```

[Разбор связанной реализации](symbols-0058.md#sym-57425)

<a id="sym-57435"></a>

## UOptimusNode_AnimAttributeDataInterface::RefreshOutputPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_AnimAttributeDataInterface.h, строка 39 · prototype

```
void UOptimusNode_AnimAttributeDataInterface::RefreshOutputPins()
```

[Разбор связанной реализации](symbols-0058.md#sym-57426)

<a id="sym-57436"></a>

## UOptimusNode_ComponentSource::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.cpp, строка 15 · function

```
void UOptimusNode_ComponentSource::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 15–61

```
17 Вызывает Super::PostDuplicate(DuplicateMode)
19 Если (!GetOwningGraph())
21   Завершает вызов без значения
24 Объявляет — const UOptimusDeformer* NewBindingOwner = Cast<UOptimusDeformer>(GetOwningGraph()->GetCollectionRoot());
26 Если (!NewBindingOwner)
28   Завершает вызов без значения
31 Если (Binding)
33   Объявляет — const UOptimusDeformer* OldBindingOwner = Binding->GetOwningDeformer();
36   Если (OldBindingOwner == NewBindingOwner)
38     Завершает вызов без значения
42   Записывает в Binding значение NewBindingOwner->ResolveComponentBinding(Binding->GetFName())
44 Иначе
44   Если (!DuplicationInfo.BindingName.IsNone())
48     Записывает в Binding значение NewBindingOwner->ResolveComponentBinding(DuplicationInfo.BindingName)
50     Если (Binding)
54       Вызывает check(GetPins().IsEmpty())
55       Вызывает ConstructNode()
59     Записывает в DuplicationInfo значение FOptimusNode_ComponentSource_DuplicationInfo()
```

<a id="sym-57437"></a>

## UOptimusNode_ComponentSource::ExportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.cpp, строка 63 · function

```
void UOptimusNode_ComponentSource::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 63–72

```
65 Если (ensure(Binding))
67   Объявляет — FString ExportText;
69   Вызывает Out.Logf(TEXT("%sCustomProperties ComponentSourceBinding BindingName=%s ComponentType=%s\n"), FCString::Spc(Indent), *Binding->BindingName.ToString(), *Binding->ComponentType->GetStructPathName().ToString())
```

<a id="sym-57438"></a>

## UOptimusNode_ComponentSource::ImportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.cpp, строка 75 · function

```
void UOptimusNode_ComponentSource::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST · строки 75–100

```
77 Если (FParse::Command(&SourceText, TEXT("ComponentSourceBinding")))
79   Объявляет — FName BindingName;
80   Если (!FParse::Value(SourceText, TEXT("BindingName="), BindingName))
82     Завершает вызов без значения
85   Объявляет — FString ComponentTypeClassPath;
86   Если (!FParse::Value(SourceText, TEXT("ComponentType="), ComponentTypeClassPath))
88     Завершает вызов без значения
91   Объявляет — UClass* ComponentSourceClass = Cast<UClass>(StaticFindObject(UClass::StaticClass(), FTopLevelAssetPath(ComponentTypeClassPath), EFindObjectFlags::None));
92   Если (!ComponentSourceClass)
94     Завершает вызов без значения
97   Записывает в DuplicationInfo.BindingName значение BindingName
98   Записывает в DuplicationInfo.ComponentType значение ComponentSourceClass
```

<a id="sym-57439"></a>

## UOptimusNode_ComponentSource::SetComponentSourceBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.cpp, строка 102 · function

```
void UOptimusNode_ComponentSource::SetComponentSourceBinding(UOptimusComponentSourceBinding * InBinding)
```

AST · строки 102–109

```
106 Записывает в Binding значение InBinding
108 Вызывает SetDisplayName(FText::FromName(Binding->BindingName))
```

<a id="sym-57440"></a>

## UOptimusNode_ComponentSource::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.cpp, строка 112 · function

```
FName UOptimusNode_ComponentSource::GetNodeCategory() const
```

AST · строки 112–116

```
114 Объявляет — static FName ComponentCategory("Component");
115 Возвращает ComponentCategory
```

<a id="sym-57441"></a>

## UOptimusNode_ComponentSource::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.cpp, строка 119 · function

```
void UOptimusNode_ComponentSource::ConstructNode()
```

AST · строки 119–131

```
121 Объявляет — const FOptimusDataTypeRegistry& TypeRegistry = FOptimusDataTypeRegistry::Get();
122 Объявляет — FOptimusDataTypeRef ComponentSourceType = TypeRegistry.FindType(*UOptimusComponentSourceBinding::StaticClass());
125 Если (ensure(ComponentSourceType.IsValid()) && Binding && ensure(Binding->ComponentType))
129   Вызывает AddPinDirect(Binding->GetComponentSource()->GetBindingName(), EOptimusNodePinDirection::Output, {}, ComponentSourceType)
```

<a id="sym-57442"></a>

## UOptimusNode_ComponentSource::PreDuplicateRequirementActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.cpp, строка 133 · function

```
void UOptimusNode_ComponentSource::PreDuplicateRequirementActions(const UOptimusNodeGraph * InTargetGraph,FOptimusCompoundAction * InCompoundAction)
```

AST · строки 133–170

```
135 Если (DuplicationInfo.BindingName.IsNone())
137   Завершает вызов без значения
141 Объявляет — UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(InTargetGraph->GetCollectionRoot());
143 Перебор — for (const UOptimusComponentSourceBinding* ExistingBinding: Deformer->GetComponentBindings())
145   Если (ExistingBinding->BindingName == DuplicationInfo.BindingName && ExistingBinding->ComponentType == DuplicationInfo.ComponentType)
149     Завершает вызов без значения
154 Объявляет — bool bFoundDuplicate = false;
155 Тело цикла — do
157   Записывает в bFoundDuplicate значение false
158   Перебор — for (const UOptimusComponentSourceBinding* ExistingBinding: Deformer->GetComponentBindings())
160     Если (ExistingBinding->BindingName == DuplicationInfo.BindingName)
162       Вызывает DuplicationInfo.BindingName.SetNumber(DuplicationInfo.BindingName.GetNumber() + 1)
163       Записывает в bFoundDuplicate значение true
155 Условие продолжения — (bFoundDuplicate)
169 Вызывает InCompoundAction->AddSubAction<FOptimusComponentBindingAction_AddBinding>(DuplicationInfo.ComponentType->GetDefaultObject<UOptimusComponentSource>(), DuplicationInfo.BindingName)
```

<a id="sym-57443"></a>

## UOptimusNode_ComponentSource::GetComponentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.cpp, строка 172 · function

```
UOptimusNodePin * UOptimusNode_ComponentSource::GetComponentPin() const
```

AST · строки 172–179

```
174 Если (ensure(!GetPins().IsEmpty()))
176   Возвращает GetPins()[0]
178 Возвращает nullptr
```

<a id="sym-57444"></a>

## UOptimusNode_ComponentSource::SetComponentSourceBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 33 · prototype

```
void UOptimusNode_ComponentSource::SetComponentSourceBinding(UOptimusComponentSourceBinding * InBinding)
```

[Разбор связанной реализации](symbols-0058.md#sym-57439)

<a id="sym-57445"></a>

## UOptimusNode_ComponentSource::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 38 · prototype

```
FName UOptimusNode_ComponentSource::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57440)

Комментарий исходника

```
UOptimusNode overrides
```

<a id="sym-57446"></a>

## UOptimusNode_ComponentSource::GetComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 41 · function

```
UOptimusComponentSourceBinding * UOptimusNode_ComponentSource::GetComponentBinding(const FOptimusPinTraversalContext & InContext={}) const
```

AST · строки 41–44

```
43 Возвращает Binding
```

<a id="sym-57447"></a>

## UOptimusNode_ComponentSource::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 50 · prototype

```
void UOptimusNode_ComponentSource::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57441)

Комментарий исходника

```
UOptimusNode overrides
```

<a id="sym-57448"></a>

## UOptimusNode_ComponentSource::PreDuplicateRequirementActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 51 · prototype

```
void UOptimusNode_ComponentSource::PreDuplicateRequirementActions(const UOptimusNodeGraph * InTargetGraph,FOptimusCompoundAction * InCompoundAction)
```

[Разбор связанной реализации](symbols-0058.md#sym-57442)

<a id="sym-57449"></a>

## UOptimusNode_ComponentSource::GetComponentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 56 · prototype

```
UOptimusNodePin * UOptimusNode_ComponentSource::GetComponentPin() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57443)

Комментарий исходника

```
Accessor to allow the UOptimusDeformer class to hook up data interface nodes to binding nodes automatically
 for backcomp.
```

<a id="sym-57450"></a>

## UOptimusNode_ComponentSource::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 59 · prototype

```
void UOptimusNode_ComponentSource::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0058.md#sym-57436)

Комментарий исходника

```
UObject overrides
```

<a id="sym-57451"></a>

## UOptimusNode_ComponentSource::ExportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 60 · prototype

```
void UOptimusNode_ComponentSource::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57437)

<a id="sym-57452"></a>

## UOptimusNode_ComponentSource::ImportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComponentSource.h, строка 61 · prototype

```
void UOptimusNode_ComponentSource::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0058.md#sym-57438)

<a id="sym-57453"></a>

## GetShaderParamPinValueString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 29 · function

```
FString GetShaderParamPinValueString(const UOptimusNodePin * InPin)
```

AST · строки 29–47

```
33 Возвращает InPin->GetDataType()->ShaderValueType->GetZeroValueAsString()
34 Ветка препроцессора — #if 0
36   Объявляет — const FShaderValueType& ValueType = *InPin->GetDataType()->ShaderValueType;
37   Объявляет — TArrayView<UOptimusNodePin* const> SubPins = InPin->GetSubPins();
38   Объявляет — TArray<FString> ValueArray;
39   Если (SubPins.IsEmpty())
41     Вызывает ValueArray.Add(InPin->GetValueAsString())
45   Возвращает FString::Printf(TEXT("%s(%s)"), *ValueType.ToString(), *InPin->GetValueAsString())
```

<a id="sym-57454"></a>

## CopyValueType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 50 · function

```
void CopyValueType(FShaderValueTypeHandle InValueType,FShaderParamTypeDefinition & OutParamDef)
```

AST · строки 50–55

```
52 Записывает в OutParamDef.ValueType значение InValueType
53 Записывает в OutParamDef.ArrayElementCount значение 0
54 Вызывает OutParamDef.ResetTypeDeclaration()
```

<a id="sym-57455"></a>

## UOptimusNode_ComputeKernelBase::CreateComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 58 · function

```
FOptimus_ComputeKernelResult UOptimusNode_ComputeKernelBase::CreateComputeKernel(UObject * InKernelSourceOuter,const FOptimusPinTraversalContext & InTraversalContext,const FOptimus_KernelInputMap & InKernelInputs,const FOptimus_KernelOutputMap & InKernelOutputs,UComputeDataInterface * InOutKernelDataInterface,FOptimus_InterfaceBindingMap & OutInputDataBindings,FOptimus_InterfaceBindingMap & OutOutputDataBindings) const
```

AST · строки 58–265

```
69 Объявляет — TMap<FName, FName> StructTypeDefs;
71 Объявляет — auto ReturnError = [](FText InErrorText) -> FOptimus_ComputeKernelResult { return FOptimus_ComputeKernelResult(TInPlaceType<FText>(), InErrorText); };
76 Объявляет — auto GetStructTypeDefFromPin = [&StructTypeDefs](const UOptimusNodePin* InPin) -> TOptional<FText> { const FOptimusDataTypeHandle TypeHandle = InPin->GetDataType(); const FShaderValueTypeHandle ShaderValueType = TypeHandle->ShaderValueType; // Only process shader struct types if (ShaderValueType->Type != EShaderFundamentalType::Struct) { return {}; } TArray<FShaderValueTypeHandle> StructTypes = ShaderValueType->GetMemberStructTypes(); StructTypes.Add(ShaderValueType); for (const FShaderValueTypeHandle StructType : StructTypes) { const FOptimusDataTypeHandle StructOptimusType = FOptimusDataTypeRegistry::Get().FindType(StructType->Name); if (ensure(StructOptimusType)) { if (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(StructOptimusType->TypeObject)) { const FName UniqueName = StructType->Name; const FName FriendlyNameForKernel = Optimus::GetTypeName(ScriptStruct, false); if (FName* FoundUniqueName = StructTypeDefs.Find(FriendlyNameForKernel)) { // The same friendly name cannot be claimed by two unique types; if (*FoundUniqueName != UniqueName) { return FText::Format(LOCTEXT("InvalidPinFriendlyName", "Invalid unique friendly name on pin '{0}'"), FText::FromName(InPin->GetUniqueName())); } // Type is already in the map, no more actions needed return {}; } StructTypeDefs.Add(FriendlyNameForKernel) = UniqueName; } } } return {}; };
119 Перебор — for (const UOptimusNodePin* Pin: GetPins())
121   Если (Pin->IsGroupingPin())
123     Перебор — for (const UOptimusNodePin* SubPin: Pin->GetSubPins())
125       Если (TOptional<FText> Result = GetStructTypeDefFromPin(SubPin); Result.IsSet())
127         Возвращает ReturnError(Result.GetValue())
131   Иначе
133     Если (TOptional<FText> Result = GetStructTypeDefFromPin(Pin); Result.IsSet())
135       Возвращает ReturnError(Result.GetValue())
140 Объявляет — TSet<UOptimusComponentSourceBinding*> PrimaryBindings = GetPrimaryGroupPin()->GetComponentSourceBindingsRecursively(InTraversalContext);
143 Если (!ensure(PrimaryBindings.Num() == 1))
145   Возвращает ReturnError(LOCTEXT("ZeroOrMultiplePrimaryBindings", "Primary Group has zero or more than one Component Bindings"))
148 Объявляет — UOptimusComponentSourceBinding* PrimaryBinding = *(PrimaryBindings.CreateIterator());
150 Объявляет — UOptimusKernelSource* KernelSource = NewObject<UOptimusKernelSource>(InKernelSourceOuter);
154 Объявляет — TArray<FString> GeneratedFunctions;
156 Объявляет — bool bSupportUnifiedDispatchOnly = false;
158 Вложенное определение — check(InOutKernelDataInterface)
176 Объявляет — bool bIsUnifiedDispatch = true;
178 Объявляет — int32 GroupIndex = 0;
179 Перебор — for (const UOptimusNodePin* Pin: GetPins())
181   Если (Pin->IsGroupingPin())
183     Перебор — for (const UOptimusNodePin* SubPin: Pin->GetSubPins())
185       Объявляет — TOptional<FText> Result = ProcessInputPinForComputeKernel( bSupportUnifiedDispatchOnly, InTraversalContext, SubPin, GroupIndex == 0 ? FString() : Pin->GetName(), InKernelInputs, KernelSource, GeneratedFunctions, OutInputDataBindings, bIsUnifiedDispatch );
191       Если (Result.IsSet())
193         Возвращает ReturnError(Result.GetValue())
197     Операция — GroupIndex++
199   Иначе
199     Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
201       Объявляет — TOptional<FText> Result = ProcessOutputPinForComputeKernel( bSupportUnifiedDispatchOnly, InTraversalContext, Pin, InKernelOutputs, KernelSource, GeneratedFunctions, OutInputDataBindings, OutOutputDataBindings, bIsUnifiedDispatch );
208       Если (Result.IsSet())
210         Возвращает ReturnError(Result.GetValue())
217 Объявляет — FString CookedSource;
218 Обновляет CookedSource операцией += с FString::Join(GeneratedFunctions, TEXT("\n"))
219 Обновляет CookedSource операцией += с "\n\n"
220 Обновляет CookedSource операцией += с GetKernelSourceText(bIsUnifiedDispatch)
222 Вызывает KernelSource->SetSource(CookedSource)
223 Записывает в KernelSource->EntryPoint значение GetKernelHlslName()
224 Записывает в KernelSource->GroupSize значение GetGroupSize()
225 Записывает в KernelSource->AdditionalSources значение GetAdditionalSources()
227 Перебор — for (const TTuple<FName, FName>& NamePair : StructTypeDefs)
229   Если (NamePair.Key != NamePair.Value)
231     Вызывает KernelSource->DefinitionsSet.Defines.Add(FComputeKernelDefinition(NamePair.Key.ToString(), NamePair.Value.ToString()))
235 Ветка препроцессора — #if 0
236   Вызывает UE_LOGF(LogOptimusCore, Log, "Kernel: %ls [%ls]", *GetNodePath(), *GetNodeName().ToString())
237   Вызывает UE_LOGF(LogOptimusCore, Log, "Cooked Source:\n%ls\n", *CookedSource)
238   Если (!OutInputDataBindings.IsEmpty())
240     Вызывает UE_LOGF(LogOptimusCore, Log, "Input Bindings:")
241     Перебор — for (const TPair<int32, FOptimus_InterfaceBinding>& Binding: OutInputDataBindings)
243       Объявляет — TArray<FShaderFunctionDefinition> Defs;
244       Вызывает Binding.Value.DataInterface->GetSupportedInputs(Defs)
245       Вызывает UE_LOGF(LogOptimusCore, Log, "  K[%d] %ls -> %ls@%d [%ls]", Binding.Key, *Binding.Value.BindingFunctionName, *Binding.Value.DataInterface->GetName(), Binding.Value.DataInterfaceBindingIndex, Defs.IsValidIndex(Binding.Value.DataInterfaceBindingIndex) ? *Defs[Binding.Value.DataInterfaceBindingIndex].Name : TEXT("<undefined>"))
250   Если (!OutOutputDataBindings.IsEmpty())
252     Вызывает UE_LOGF(LogOptimusCore, Log, "Output Bindings:")
253     Перебор — for (const TPair<int32, FOptimus_InterfaceBinding>& Binding: OutOutputDataBindings)
255       Объявляет — TArray<FShaderFunctionDefinition> Defs;
256       Вызывает Binding.Value.DataInterface->GetSupportedOutputs(Defs)
257       Вызывает UE_LOGF(LogOptimusCore, Log, "  K[%d] %ls -> %ls@%d [%ls]", Binding.Key, *Binding.Value.BindingFunctionName, *Binding.Value.DataInterface->GetName(), Binding.Value.DataInterfaceBindingIndex, Defs.IsValidIndex(Binding.Value.DataInterfaceBindingIndex) ? *Defs[Binding.Value.DataInterfaceBindingIndex].Name : TEXT("<undefined>"))
264 Возвращает FOptimus_ComputeKernelResult(TInPlaceType<UOptimusKernelSource*>(), KernelSource)
```

<a id="sym-57456"></a>

## UOptimusNode_ComputeKernelBase::CreateComputeKernel::__anone2bfc2150102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 72 · function

```
FOptimus_ComputeKernelResult UOptimusNode_ComputeKernelBase::CreateComputeKernel::__anone2bfc2150102(FText InErrorText)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает FOptimus_ComputeKernelResult(TInPlaceType<FText>(), InErrorText)
```

<a id="sym-57457"></a>

## UOptimusNode_ComputeKernelBase::CreateComputeKernel::__anone2bfc2150202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 77 · function

```
TOptional<FText> UOptimusNode_ComputeKernelBase::CreateComputeKernel::__anone2bfc2150202(const UOptimusNodePin* InPin)
```

Лямбда AST · строки 77–117

```
76 Захват лямбды — [&StructTypeDefs]
78 Объявляет — const FOptimusDataTypeHandle TypeHandle = InPin->GetDataType();
79 Объявляет — const FShaderValueTypeHandle ShaderValueType = TypeHandle->ShaderValueType;
82 Если (ShaderValueType->Type != EShaderFundamentalType::Struct)
84   Возвращает {}
87 Объявляет — TArray<FShaderValueTypeHandle> StructTypes = ShaderValueType->GetMemberStructTypes();
88 Вызывает StructTypes.Add(ShaderValueType)
90 Перебор — for (const FShaderValueTypeHandle StructType : StructTypes)
92   Объявляет — const FOptimusDataTypeHandle StructOptimusType = FOptimusDataTypeRegistry::Get().FindType(StructType->Name);
93   Если (ensure(StructOptimusType))
95     Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(StructOptimusType->TypeObject))
97       Объявляет — const FName UniqueName = StructType->Name;
98       Объявляет — const FName FriendlyNameForKernel = Optimus::GetTypeName(ScriptStruct, false);
100       Если (FName* FoundUniqueName = StructTypeDefs.Find(FriendlyNameForKernel))
103         Если (*FoundUniqueName != UniqueName)
105           Возвращает FText::Format(LOCTEXT("InvalidPinFriendlyName", "Invalid unique friendly name on pin '{0}'"), FText::FromName(InPin->GetUniqueName()))
109         Возвращает {}
112       Записывает в StructTypeDefs.Add(FriendlyNameForKernel) значение UniqueName
116 Возвращает {}
```

<a id="sym-57458"></a>

## UOptimusNode_ComputeKernelBase::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 268 · function

```
TOptional<FText> UOptimusNode_ComputeKernelBase::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 268–351

```
270 Если (!GetExecutionDomain().IsDefined())
272   Возвращает LOCTEXT("NoExecutionDomain", "Kernel has undefined Execution Domain, please use the Details panel to select a valid domain")
275 Объявляет — auto GetStructTypeDefFromPin = [](const UOptimusNodePin* InPin) -> TOptional<FText> { const FOptimusDataTypeHandle TypeHandle = InPin->GetDataType(); if (!TypeHandle.IsValid()) { return FText::Format(LOCTEXT("InvalidPinType", "Invalid data type on pin '{0}'"), FText::FromName(InPin->GetUniqueName())); } const FShaderValueTypeHandle ShaderValueType = TypeHandle->ShaderValueType; if (!ShaderValueType.IsValid()) { return FText::Format(LOCTEXT("InvalidPinValueType", "Invalid shader value type on pin '{0}'"), FText::FromName(InPin->GetUniqueName())); } return {}; };
293 Объявляет — auto VerifyPinBindings = [InContext](TSet<UOptimusComponentSourceBinding*> &InCollectedBindings, const UOptimusNodePin* InPin)-> TOptional<FText> { // Check for all pins, even if the data domain is singleton, it can have different values per invocation // UOptimusNode_DataInterface::ValidateForCompile also double checks const TSet<UOptimusComponentSourceBinding*> PinBindings = InPin->GetComponentSourceBindings(InContext); if (PinBindings.Num() > 1) { return FText::Format(LOCTEXT("MultipleBindingsOnPin", "Multiple component bindings arriving into pin '{0}'"), FText::FromName(InPin->GetUniqueName())); } if (InCollectedBindings.IsEmpty()) { InCollectedBindings = PinBindings; } else if (!PinBindings.IsEmpty()) { if (InCollectedBindings.Num() != PinBindings.Num() || !InCollectedBindings.Includes(PinBindings)) { return FText::Format(LOCTEXT("IncompatibleBindingsPinGroup", "Component binding for pin '{0}' is different from the component bindings of the other pins in its group"), FText::FromName(InPin->GetUniqueName())); } } return {}; };
316 Объявляет — TArray<TSet<UOptimusComponentSourceBinding*>> BindingsPerGroup;
318 Перебор — for (const UOptimusNodePin* Pin: GetPins())
320   Если (Pin->IsGroupingPin())
322     Объявляет — TSet<UOptimusComponentSourceBinding*>& Bindings = BindingsPerGroup.AddDefaulted_GetRef();
324     Если (TOptional<FText> Result = VerifyPinBindings(Bindings, Pin); Result.IsSet())
326       Возвращает Result
329     Перебор — for (const UOptimusNodePin* SubPin: Pin->GetSubPins())
331       Если (TOptional<FText> Result = VerifyPinBindings(Bindings, SubPin); Result.IsSet())
333         Возвращает Result
336       Если (TOptional<FText> Result = GetStructTypeDefFromPin(SubPin); Result.IsSet())
338         Возвращает Result
345 Если (ensure(BindingsPerGroup.Num() >= 1) && BindingsPerGroup[0].Num() == 0)
347   Возвращает LOCTEXT("NoPrimaryBinding", "Primary Group has no Component Binding")
350 Возвращает {}
```

<a id="sym-57459"></a>

## UOptimusNode_ComputeKernelBase::ValidateForCompile::__anone2bfc2150302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 276 · function

```
TOptional<FText> UOptimusNode_ComputeKernelBase::ValidateForCompile::__anone2bfc2150302(const UOptimusNodePin* InPin)
```

Лямбда AST · строки 276–290

```
275 Захват лямбды — []
277 Объявляет — const FOptimusDataTypeHandle TypeHandle = InPin->GetDataType();
278 Если (!TypeHandle.IsValid())
280   Возвращает FText::Format(LOCTEXT("InvalidPinType", "Invalid data type on pin '{0}'"), FText::FromName(InPin->GetUniqueName()))
283 Объявляет — const FShaderValueTypeHandle ShaderValueType = TypeHandle->ShaderValueType;
284 Если (!ShaderValueType.IsValid())
286   Возвращает FText::Format(LOCTEXT("InvalidPinValueType", "Invalid shader value type on pin '{0}'"), FText::FromName(InPin->GetUniqueName()))
289 Возвращает {}
```

<a id="sym-57460"></a>

## UOptimusNode_ComputeKernelBase::ValidateForCompile::__anone2bfc2150402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 294 · function

```
TOptional<FText> UOptimusNode_ComputeKernelBase::ValidateForCompile::__anone2bfc2150402(TSet<UOptimusComponentSourceBinding*> &InCollectedBindings, const UOptimusNodePin* InPin)
```

Лямбда AST · строки 294–314

```
293 Захват лямбды — [InContext]
297 Объявляет — const TSet<UOptimusComponentSourceBinding*> PinBindings = InPin->GetComponentSourceBindings(InContext);
298 Если (PinBindings.Num() > 1)
300   Возвращает FText::Format(LOCTEXT("MultipleBindingsOnPin", "Multiple component bindings arriving into pin '{0}'"), FText::FromName(InPin->GetUniqueName()))
302 Если (InCollectedBindings.IsEmpty())
304   Записывает в InCollectedBindings значение PinBindings
306 Иначе
306   Если (!PinBindings.IsEmpty())
308     Если (InCollectedBindings.Num() != PinBindings.Num() || !InCollectedBindings.Includes(PinBindings))
310       Возвращает FText::Format(LOCTEXT("IncompatibleBindingsPinGroup", "Component binding for pin '{0}' is different from the component bindings of the other pins in its group"), FText::FromName(InPin->GetUniqueName()))
313 Возвращает {}
```

<a id="sym-57461"></a>

## UOptimusNode_ComputeKernelBase::GetAtomicWriteFunctionName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 358 · function

```
FString UOptimusNode_ComputeKernelBase::GetAtomicWriteFunctionName(EOptimusBufferWriteType InWriteType,const FString & InBindingName)
```

AST · строки 358–382

```
363 Объявляет — FString FunctionName;
365 Выбор ветви — switch(InWriteType)
367   Ветка EOptimusBufferWriteType::WriteAtomicAdd
368     Записывает в FunctionName значение FString::Printf(TEXT("AtomicAdd%s"), *InBindingName)
369     Выходит из ближайшего цикла или switch — break;
370   Ветка EOptimusBufferWriteType::WriteAtomicMin
371     Записывает в FunctionName значение FString::Printf(TEXT("AtomicMin%s"), *InBindingName)
372     Выходит из ближайшего цикла или switch — break;
373   Ветка EOptimusBufferWriteType::WriteAtomicMax
374     Записывает в FunctionName значение FString::Printf(TEXT("AtomicMax%s"), *InBindingName)
375     Выходит из ближайшего цикла или switch — break;
376   Ветка default
377     Вызывает checkNoEntry()
378     Выходит из ближайшего цикла или switch — break;
381 Возвращает FunctionName
```

<a id="sym-57462"></a>

## UOptimusNode_ComputeKernelBase::GetReadFunctionName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 384 · function

```
FString UOptimusNode_ComputeKernelBase::GetReadFunctionName(const FString & InBindingName)
```

AST · строки 384–387

```
386 Возвращает FString::Printf(TEXT("Read%s"), *InBindingName)
```

<a id="sym-57463"></a>

## UOptimusNode_ComputeKernelBase::GetNumThreadsReservedName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 389 · function

```
const TCHAR * UOptimusNode_ComputeKernelBase::GetNumThreadsReservedName()
```

AST · строки 389–393

```
391 Объявляет — static const TCHAR* NumThreadsReservedName = TEXT("NumThreads");
392 Возвращает NumThreadsReservedName
```

<a id="sym-57464"></a>

## UOptimusNode_ComputeKernelBase::ProcessInputPinForComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 396 · function

```
TOptional<FText> UOptimusNode_ComputeKernelBase::ProcessInputPinForComputeKernel(bool bSupportUnifiedDispatchOnly,const FOptimusPinTraversalContext & InTraversalContext,const UOptimusNodePin * InInputPin,const FString & InGroupName,const FOptimus_KernelInputMap & InKernelInputs,UOptimusKernelSource * InKernelSource,TArray<FString> & OutGeneratedFunctions,FOptimus_InterfaceBindingMap & OutInputDataBindings,bool & bOutIsUnifiedDispatch) const
```

AST · строки 396–545

```
409 Объявляет — FShaderParamTypeDefinition IndexParamDef;
410 Вызывает CopyValueType(FShaderValueType::Get(EShaderFundamentalType::Uint), IndexParamDef)
412 Объявляет — const FShaderValueTypeHandle ValueType = InInputPin->GetDataType()->ShaderValueType;
414 Если (const FOptimus_KernelConnection* InputConnection = InKernelInputs.Find(InInputPin))
416   Объявляет — const UOptimusNodePin* OutputPin = InputConnection->ConnectedPin;
417   Объявляет — const UOptimusNode* OutputNode = OutputPin->GetOwningNode();
418   Объявляет — UComputeDataInterface* DataInterface = InputConnection->DataInterface;
420   Если (!DataInterface->CanSupportUnifiedDispatch() )
422     Если (!InGroupName.IsEmpty())
424       Возвращает FText::Format(LOCTEXT("SecondaryGroupOnlySupportsDataInterfaceUnifiedDispatch", "Cannot connect Secondary group input binding pin '{0}' to a data interface that does not support unified dispatch, consider inserting a kernel inbetween"), FText::FromName(InInputPin->GetUniqueName()))
427     Если (bSupportUnifiedDispatchOnly)
429       Возвращает FText::Format(LOCTEXT("InvalidInput_KernelOnlySupportsDataInterfaceUnifiedDispatch", "Cannot connect input binding pin '{0}' to a data interface that does not support unified dispatch, consider using a simple kernel execution domain or inserting a kernel inbetween"), FText::FromName(InInputPin->GetUniqueName()))
432     Записывает в bOutIsUnifiedDispatch значение false
435   Объявляет — int32 DataInterfaceFuncIndex = INDEX_NONE;
437   Если (Cast<const IOptimusComputeKernelProvider>(OutputNode))
439     Если (ensure(Cast<UOptimusRawBufferDataInterface>(DataInterface)))
441       Записывает в DataInterfaceFuncIndex значение UOptimusRawBufferDataInterface::GetReadValueInputIndex(EOptimusBufferReadType::Default)
444   Иначе
444     Если (const IOptimusDataInterfaceProvider* InterfaceProvider = Cast<const IOptimusDataInterfaceProvider>(OutputNode))
446       Если (ensure(Cast<UOptimusComputeDataInterface>(DataInterface)))
448         Записывает в DataInterfaceFuncIndex значение InterfaceProvider->GetDataFunctionIndexFromPin(OutputPin)
451     Иначе
451       Если (const IOptimusValueProvider* ValueProvider = Cast<const IOptimusValueProvider>(OutputNode))
453         Объявляет — UOptimusGraphDataInterface* GraphDataInterface = Cast<UOptimusGraphDataInterface>(DataInterface);
454         Если (ensure(GraphDataInterface))
456           Записывает в DataInterfaceFuncIndex значение GraphDataInterface->FindFunctionIndex(ValueProvider->GetValueIdentifier())
457           Вызывает check(DataInterfaceFuncIndex != INDEX_NONE)
460       Иначе
460         Если (Cast<const UOptimusNode_LoopTerminal>(OutputNode))
462           Если (ensure(Cast<const UOptimusLoopTerminalDataInterface>(DataInterface)))
464             Записывает в DataInterfaceFuncIndex значение UOptimusNode_LoopTerminal::GetDataFunctionIndexFromPin(OutputPin)
468   Объявляет — TArray<FShaderFunctionDefinition> ReadFunctions;
469   Вызывает DataInterface->GetSupportedInputs(ReadFunctions)
470   Объявляет — FString DataFunctionName = ReadFunctions[DataInterfaceFuncIndex].Name;
474   Объявляет — FShaderFunctionDefinition FuncDef;
475   Записывает в FuncDef.Name значение DataFunctionName
476   Записывает в FuncDef.bHasReturnType значение true
478   Объявляет — FShaderParamTypeDefinition ParamDef;
479   Вызывает CopyValueType(ValueType, ParamDef)
480   Вызывает FuncDef.ParamTypes.Emplace(ParamDef)
483   Если (!InInputPin->GetDataDomain().IsSingleton())
485     Цикл — for (int32 Count = 0; Count < InInputPin->GetDataDomain().NumDimensions(); Count++)
487       Вызывает FuncDef.ParamTypes.Add(IndexParamDef)
491   Объявляет — FOptimus_InterfaceBinding InterfaceBinding;
492   Записывает в InterfaceBinding.DataInterface значение DataInterface
493   Записывает в InterfaceBinding.DataInterfaceBindingIndex значение DataInterfaceFuncIndex
494   Записывает в InterfaceBinding.BindingFunctionName значение FString::Printf(TEXT("Read%s"), *InInputPin->GetName())
495   Записывает в InterfaceBinding.BindingFunctionNamespace значение InGroupName
497   Вызывает OutInputDataBindings.Add(InKernelSource->ExternalInputs.Num(), InterfaceBinding)
499   Вызывает InKernelSource->ExternalInputs.Emplace(FuncDef)
501 Иначе
504   Объявляет — FString ValueStr;
505   Объявляет — FString OptionalParamStr;
506   Если (InInputPin->GetDataDomain().IsSingleton())
509     Если (ValueType->Type == EShaderFundamentalType::Struct)
511       Возвращает FText::Format(LOCTEXT("DisconnectedStructPinUnsupported", "Disconnected struct type pin '{0}' is not supported"), FText::FromName(InInputPin->GetUniqueName()))
514     Записывает в ValueStr значение GetShaderParamPinValueString(InInputPin)
516   Иначе
518     Записывает в ValueStr значение InInputPin->GetDataType()->ShaderValueType->GetZeroValueAsString()
522     Объявляет — TArray<FString> StubIndexes;
524     Перебор — for (const FString &IndexName: GetIndexNamesFromDataDomain(InInputPin->GetDataDomain()))
526       Вызывает StubIndexes.Add(*FString::Printf(TEXT("uint %s"), *IndexName))
529     Записывает в OptionalParamStr значение *FString::Join(StubIndexes, TEXT(", "))
532   Объявляет — FString NamespacePrefix, NamespaceSuffix;
533   Если (!InGroupName.IsEmpty())
535     Записывает в NamespacePrefix значение FString::Printf(TEXT("namespace %s { "), *InGroupName)
536     Записывает в NamespaceSuffix значение TEXT(" }")
539   Вызывает OutGeneratedFunctions.Add( FString::Printf(TEXT("%s%s Read%s(%s) { return %s; }%s"), *NamespacePrefix, *ValueType->ToString(), *InInputPin->GetName(), *OptionalParamStr, *ValueStr, *NamespaceSuffix))
544 Возвращает {}
```

<a id="sym-57465"></a>

## UOptimusNode_ComputeKernelBase::ProcessOutputPinForComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 548 · function

```
TOptional<FText> UOptimusNode_ComputeKernelBase::ProcessOutputPinForComputeKernel(bool bSupportUnifiedDispatchOnly,const FOptimusPinTraversalContext & InTraversalContext,const UOptimusNodePin * InOutputPin,const FOptimus_KernelOutputMap & InKernelOutputs,UOptimusKernelSource * InKernelSource,TArray<FString> & OutGeneratedFunctions,FOptimus_InterfaceBindingMap & OutInputDataBindings,FOptimus_InterfaceBindingMap & OutOutputDataBindings,bool & bOutIsUnifiedDispatch) const
```

AST · строки 548–760

```
560 Объявляет — FShaderParamTypeDefinition IndexParamDef;
561 Вызывает CopyValueType(FShaderValueType::Get(EShaderFundamentalType::Uint), IndexParamDef)
563 Объявляет — TArray<FString> IndexNames = GetIndexNamesFromDataDomain(InOutputPin->GetDataDomain());
565 Объявляет — const FShaderValueTypeHandle ValueType = InOutputPin->GetDataType()->ShaderValueType;
567 Если (const TArray<FOptimus_KernelConnection>* KernelConnections = InKernelOutputs.Find(InOutputPin))
572   Операция — struct FWriteConnectionDef { const UComputeDataInterface* DataInterface = nullptr; FString DataFunctionName; FString WriteToName; }
578   Объявляет — TArray<FWriteConnectionDef> WriteConnectionDefs;
581   Объявляет — UComputeDataInterface* SharedRawBufferDI = nullptr;
583   Перебор — for (const FOptimus_KernelConnection& KernelConnection: *KernelConnections)
585     Объявляет — const UOptimusNodePin* ConnectedPin = KernelConnection.ConnectedPin;
586     Объявляет — const UOptimusNode *ConnectedNode = ConnectedPin ? ConnectedPin->GetOwningNode() : nullptr;
587     Объявляет — UComputeDataInterface* DataInterface = KernelConnection.DataInterface;
589     Объявляет — TArray<FShaderFunctionDefinition> WriteFunctions;
590     Вызывает DataInterface->GetSupportedOutputs(WriteFunctions)
592     Если (!DataInterface->CanSupportUnifiedDispatch())
594       Если (bSupportUnifiedDispatchOnly)
596         Возвращает FText::Format(LOCTEXT("InvalidOutput_KernelOnlySupportsDataInterfaceUnifiedDispatch", "Cannot connect output binding pin '{0}' to a data interface that does not support unified dispatch, consider using to a simple kernel execution domain or inserting a kernel inbetween"), FText::FromName(InOutputPin->GetUniqueName()))
599       Записывает в bOutIsUnifiedDispatch значение false
602     Если (!ConnectedNode)
605       Если (const UOptimusRawBufferDataInterface* RawBufferDataInterface = Cast<const UOptimusRawBufferDataInterface>(DataInterface); ensure(RawBufferDataInterface))
608         Объявляет — const int32 OutputIndex = UOptimusRawBufferDataInterface::GetWriteValueOutputIndex(EOptimusBufferWriteType::Write);
609         Вызывает WriteConnectionDefs.Add({RawBufferDataInterface, WriteFunctions[OutputIndex].Name, TEXT("RawBuffer")})
612     Иначе
614       Если (const IOptimusDataInterfaceProvider* InterfaceProvider = Cast<const IOptimusDataInterfaceProvider>(ConnectedNode); ensure(InterfaceProvider))
617         Объявляет — int32 DataFunctionIndex = InterfaceProvider->GetDataFunctionIndexFromPin(ConnectedPin);
618         Объявляет — TArray<FShaderFunctionDefinition> FunctionDefinitions;
619         Вызывает DataInterface->GetSupportedOutputs(FunctionDefinitions)
620         Объявляет — FString DataFunctionName = FunctionDefinitions[DataFunctionIndex].Name;
622         Вызывает WriteConnectionDefs.Add({DataInterface, DataFunctionName, ConnectedPin->GetName()})
627   Объявляет — TArray<FString> WrapFunctionNameCalls;
629   Цикл — for (int32 WriteConnectionIndex = 0; WriteConnectionIndex < WriteConnectionDefs.Num(); ++WriteConnectionIndex)
631     Объявляет — const FWriteConnectionDef& WriteConnectionDef = WriteConnectionDefs[WriteConnectionIndex];
632     Объявляет — const FString DataFunctionName = WriteConnectionDef.DataFunctionName;
633     Объявляет — FShaderFunctionDefinition FuncDef;
634     Записывает в FuncDef.Name значение DataFunctionName
635     Записывает в FuncDef.bHasReturnType значение false
637     Объявляет — FShaderParamTypeDefinition ParamDef;
638     Вызывает CopyValueType(ValueType, ParamDef)
639     Цикл — for (int32 Count = 0; Count < IndexNames.Num(); Count++)
641       Вызывает FuncDef.ParamTypes.Add(IndexParamDef)
643     Вызывает FuncDef.ParamTypes.Emplace(ParamDef)
645     Объявляет — TArray<FShaderFunctionDefinition> WriteFunctions;
646     Вызывает WriteConnectionDef.DataInterface->GetSupportedOutputs(WriteFunctions)
647     Объявляет — int32 DataInterfaceFuncIndex = WriteFunctions.IndexOfByPredicate([DataFunctionName](const FShaderFunctionDefinition &InDef) { return DataFunctionName == InDef.Name; });
649     Объявляет — FString WrapFunctionName;
650     Если (WriteConnectionDefs.Num() > 1)
652       Записывает в WrapFunctionName значение FString::Printf(TEXT("Write%sTo%s%d"), *InOutputPin->GetName(), *WriteConnectionDef.WriteToName, WriteConnectionIndex)
653       Вызывает WrapFunctionNameCalls.Add(FString::Printf(TEXT("    %s(%s, Value)"), *WrapFunctionName, *FString::Join(IndexNames, TEXT(", "))))
655     Иначе
657       Записывает в WrapFunctionName значение FString::Printf(TEXT("Write%s"), *InOutputPin->GetName())
660     Объявляет — FOptimus_InterfaceBinding InterfaceBinding;
661     Записывает в InterfaceBinding.DataInterface значение WriteConnectionDef.DataInterface
662     Записывает в InterfaceBinding.DataInterfaceBindingIndex значение DataInterfaceFuncIndex
663     Записывает в InterfaceBinding.BindingFunctionName значение WrapFunctionName
665     Вызывает OutOutputDataBindings.Add(InKernelSource->ExternalOutputs.Num(), InterfaceBinding)
666     Вызывает InKernelSource->ExternalOutputs.Emplace(FuncDef)
669   Если (!WrapFunctionNameCalls.IsEmpty())
671     Объявляет — TArray<FString> IndexParamNames;
672     Перебор — for (const FString& IndexName: IndexNames)
674       Вызывает IndexParamNames.Add(FString::Printf(TEXT("uint %s"), *IndexName))
678     Вызывает OutGeneratedFunctions.Add( FString::Printf(TEXT("void Write%s(%s, %s Value)\n{\n%s;\n}"), *InOutputPin->GetName(), *FString::Join(IndexParamNames, TEXT(", ")), *ValueType->ToString(), *FString::Join(WrapFunctionNameCalls, TEXT(";\n"))))
683   Если (DoesOutputPinSupportAtomic(InOutputPin) || DoesOutputPinSupportRead(InOutputPin))
686     Если (ensure(KernelConnections->Num() > 0))
689       Если (UOptimusRawBufferDataInterface* RawBufferDataInterface = Cast<UOptimusRawBufferDataInterface>((*KernelConnections)[0].DataInterface))
691         Если (DoesOutputPinSupportAtomic(InOutputPin))
693           Объявляет — TArray<FShaderFunctionDefinition> WriteFunctions;
694           Вызывает RawBufferDataInterface->GetSupportedOutputs(WriteFunctions)
696           Цикл — for (uint8 WriteType = uint8(EOptimusBufferWriteType::Write) + 1; WriteType < uint8(EOptimusBufferWriteType::Count); WriteType++)
699             Объявляет — FString WrapFunctionName = GetAtomicWriteFunctionName((EOptimusBufferWriteType)WriteType, InOutputPin->GetName());
701             Объявляет — const int32 OutputIndex = UOptimusRawBufferDataInterface::GetWriteValueOutputIndex((EOptimusBufferWriteType)WriteType);
703             Объявляет — FShaderFunctionDefinition FuncDef = WriteFunctions[OutputIndex];
704             Цикл — for (int32 Index = 0; Index < FuncDef.ParamTypes.Num(); Index++)
706               Вызывает FuncDef.ParamTypes[Index].ResetTypeDeclaration()
709             Объявляет — FOptimus_InterfaceBinding InterfaceBinding;
710             Записывает в InterfaceBinding.DataInterface значение RawBufferDataInterface
711             Записывает в InterfaceBinding.DataInterfaceBindingIndex значение OutputIndex
712             Записывает в InterfaceBinding.BindingFunctionName значение WrapFunctionName
714             Вызывает OutOutputDataBindings.Add(InKernelSource->ExternalOutputs.Num(), InterfaceBinding)
715             Вызывает InKernelSource->ExternalOutputs.Emplace(FuncDef)
719         Если (DoesOutputPinSupportRead(InOutputPin))
721           Объявляет — TArray<FShaderFunctionDefinition> ReadFunctions;
722           Вызывает RawBufferDataInterface->GetSupportedInputs(ReadFunctions)
723           Объявляет — int32 InputIndex = UOptimusRawBufferDataInterface::GetReadValueInputIndex(EOptimusBufferReadType::ForceUAV);
725           Объявляет — FShaderFunctionDefinition FuncDef = ReadFunctions[InputIndex];
726           Цикл — for (int32 Index = 0; Index < FuncDef.ParamTypes.Num(); Index++)
728             Вызывает FuncDef.ParamTypes[Index].ResetTypeDeclaration()
731           Объявляет — FOptimus_InterfaceBinding InterfaceBinding;
732           Записывает в InterfaceBinding.DataInterface значение RawBufferDataInterface
733           Записывает в InterfaceBinding.DataInterfaceBindingIndex значение InputIndex
734           Записывает в InterfaceBinding.BindingFunctionName значение GetReadFunctionName(InOutputPin->GetName())
736           Вызывает OutInputDataBindings.Add(InKernelSource->ExternalInputs.Num(), InterfaceBinding)
737           Вызывает InKernelSource->ExternalInputs.Emplace(FuncDef)
743 Иначе
747   Объявляет — TArray<FString> StubIndexes;
749   Перебор — for (const FString &IndexName: IndexNames)
751     Вызывает StubIndexes.Add(*FString::Printf(TEXT("uint %s"), *IndexName))
754   Вызывает OutGeneratedFunctions.Add( FString::Printf(TEXT("void Write%s(%s, %s Value) { }"), *InOutputPin->GetName(), *FString::Join(StubIndexes, TEXT(", ")), *ValueType->ToString()))
759 Возвращает {}
```

<a id="sym-57466"></a>

## UOptimusNode_ComputeKernelBase::ProcessOutputPinForComputeKernel::__anone2bfc2150502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 647 · function

```
UOptimusNode_ComputeKernelBase::ProcessOutputPinForComputeKernel::__anone2bfc2150502(const FShaderFunctionDefinition &InDef)
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — [DataFunctionName]
647 Возвращает DataFunctionName == InDef.Name
```

<a id="sym-57467"></a>

## UOptimusNode_ComputeKernelBase::BindKernelDataInterfaceForComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.cpp, строка 762 · function

```
TOptional<FText> UOptimusNode_ComputeKernelBase::BindKernelDataInterfaceForComputeKernel(const UOptimusComponentSourceBinding * InKernelPrimaryComponentSourceBinding,UComputeDataInterface * InOutKernelDataInterface,UOptimusKernelSource * InKernelSource,FOptimus_InterfaceBindingMap & OutInputDataBindings,TArray<FString> & OutGeneratedFunctions,bool & bOutUnifiedDispatchOnly) const
```

AST · строки 762–819

```
771 Вызывает check(InOutKernelDataInterface)
772 Вызывает check(InKernelPrimaryComponentSourceBinding)
774 Объявляет — IOptimusComputeKernelDataInterface* KernelDataInterface = Cast<IOptimusComputeKernelDataInterface>(InOutKernelDataInterface);
775 Вызывает check(KernelDataInterface)
776 Объявляет — FString NumThreadsExpression = GetExecutionDomain().AsExpression();
777 Вызывает KernelDataInterface->SetExecutionDomain(NumThreadsExpression)
778 Вызывает KernelDataInterface->SetComponentBinding(InKernelPrimaryComponentSourceBinding)
780 Объявляет — TVariant<bool, FText> UnifiedDispatchResult = Optimus::IsExecutionDomainUnifiedDispatchOnly(NumThreadsExpression,InKernelPrimaryComponentSourceBinding->GetComponentSource());
782 Если (UnifiedDispatchResult.IsType<FText>())
784   Возвращает UnifiedDispatchResult.Get<FText>()
787 Записывает в bOutUnifiedDispatchOnly значение UnifiedDispatchResult.Get<bool>()
789 Объявляет — TArray<FShaderFunctionDefinition> ReadFunctions;
790 Вызывает InOutKernelDataInterface->GetSupportedInputs(ReadFunctions)
793 Цикл — for (int32 FuncIndex = 0; FuncIndex < ReadFunctions.Num(); FuncIndex++)
795   Объявляет — FShaderFunctionDefinition FuncDef = ReadFunctions[FuncIndex];
797   Перебор — for (FShaderParamTypeDefinition& ParamType : FuncDef.ParamTypes)
800     Вызывает CopyValueType(ParamType.ValueType, ParamType)
803   Объявляет — FOptimus_InterfaceBinding InterfaceBinding;
804   Записывает в InterfaceBinding.DataInterface значение InOutKernelDataInterface
805   Записывает в InterfaceBinding.DataInterfaceBindingIndex значение FuncIndex
806   Записывает в InterfaceBinding.BindingFunctionName значение FuncDef.Name
807   Записывает в InterfaceBinding.BindingFunctionNamespace значение Optimus::GetKernelInternalNamespaceName()
809   Вызывает OutInputDataBindings.Add(InKernelSource->ExternalInputs.Num(), InterfaceBinding)
811   Вызывает InKernelSource->ExternalInputs.Emplace(FuncDef)
814 Вызывает OutGeneratedFunctions.Add(FString::Printf( TEXT("uint3 Read%s() { return %s::%s(); }"), GetNumThreadsReservedName(), Optimus::GetKernelInternalNamespaceName(), KernelDataInterface->GetReadNumThreadsFunctionName() ))
818 Возвращает {}
```

<a id="sym-57468"></a>

## UOptimusNode_ComputeKernelBase::GetKernelHlslName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 27 · function

```
FString UOptimusNode_ComputeKernelBase::GetKernelHlslName() const
```

Границы Ctags · строки 27–36

```
36 Возвращает {}
```

<a id="sym-57469"></a>

## UOptimusNode_ComputeKernelBase::CreateComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 40 · prototype

```
FOptimus_ComputeKernelResult UOptimusNode_ComputeKernelBase::CreateComputeKernel(UObject * InKernelSourceOuter,const FOptimusPinTraversalContext & InTraversalContext,const FOptimus_KernelInputMap & InKernelInputs,const FOptimus_KernelOutputMap & InKernelOutputs,UComputeDataInterface * InOutKernelDataInterface,FOptimus_InterfaceBindingMap & OutInputDataBindings,FOptimus_InterfaceBindingMap & OutOutputDataBindings) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57455)

Комментарий исходника

```
IOptimusComputeKernelProvider
```

<a id="sym-57470"></a>

## UOptimusNode_ComputeKernelBase::GetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 51 · prototype

```
FOptimusExecutionDomain UOptimusNode_ComputeKernelBase::GetExecutionDomain() const
```

Реализация для этой записи пока не установлена.

<a id="sym-57471"></a>

## UOptimusNode_ComputeKernelBase::GetPrimaryGroupPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 52 · prototype

```
const UOptimusNodePin * UOptimusNode_ComputeKernelBase::GetPrimaryGroupPin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-57472"></a>

## UOptimusNode_ComputeKernelBase::MakeKernelDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 53 · prototype

```
UComputeDataInterface * UOptimusNode_ComputeKernelBase::MakeKernelDataInterface(UObject * InOuter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57473"></a>

## UOptimusNode_ComputeKernelBase::DoesOutputPinSupportAtomic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 54 · prototype

```
bool UOptimusNode_ComputeKernelBase::DoesOutputPinSupportAtomic(const UOptimusNodePin * InPin) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57474"></a>

## UOptimusNode_ComputeKernelBase::DoesOutputPinSupportRead

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 55 · prototype

```
bool UOptimusNode_ComputeKernelBase::DoesOutputPinSupportRead(const UOptimusNodePin * InPin) const
```

Реализация для этой записи пока не установлена.

<a id="sym-57475"></a>

## UOptimusNode_ComputeKernelBase::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 58 · prototype

```
TOptional<FText> UOptimusNode_ComputeKernelBase::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57458)

Комментарий исходника

```
-- UOptimusNode overrides
```

<a id="sym-57476"></a>

## UOptimusNode_ComputeKernelBase::GetIndexNamesFromDataDomainLevels

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 61 · function

```
TArray<FString> UOptimusNode_ComputeKernelBase::GetIndexNamesFromDataDomainLevels(const TArray<FName> & InLevelNames)
```

AST · строки 61–72

```
65 Объявляет — TArray<FString> IndexNames;
67 Перебор — for (FName DomainName: InLevelNames)
69   Вызывает IndexNames.Add(FString::Printf(TEXT("%sIndex"), *DomainName.ToString()))
71 Возвращает IndexNames
```

<a id="sym-57477"></a>

## UOptimusNode_ComputeKernelBase::GetIndexNamesFromDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 74 · function

```
TArray<FString> UOptimusNode_ComputeKernelBase::GetIndexNamesFromDataDomain(const FOptimusDataDomain & InDomain)
```

AST · строки 74–95

```
78 Объявляет — TArray<FString> IndexNames;
80 Если (InDomain.Type == EOptimusDataDomainType::Dimensional)
82   Объявляет — TArray<FName> LevelNames = InDomain.DimensionNames;
83   Записывает в IndexNames значение GetIndexNamesFromDataDomainLevels(LevelNames)
85 Иначе
85   Если (InDomain.Type == EOptimusDataDomainType::Expression)
87     Записывает в IndexNames значение {TEXT("Index")}
89   Иначе
91     Вызывает checkNoEntry()
94 Возвращает IndexNames
```

<a id="sym-57478"></a>

## UOptimusNode_ComputeKernelBase::GetAtomicWriteFunctionName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 97 · prototype

```
FString UOptimusNode_ComputeKernelBase::GetAtomicWriteFunctionName(EOptimusBufferWriteType InWriteType,const FString & InBindingName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57461)

<a id="sym-57479"></a>

## UOptimusNode_ComputeKernelBase::GetReadFunctionName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 98 · prototype

```
FString UOptimusNode_ComputeKernelBase::GetReadFunctionName(const FString & InBindingName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57462)

<a id="sym-57480"></a>

## UOptimusNode_ComputeKernelBase::GetNumThreadsReservedName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 99 · prototype

```
const TCHAR * UOptimusNode_ComputeKernelBase::GetNumThreadsReservedName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57463)

<a id="sym-57481"></a>

## UOptimusNode_ComputeKernelBase::BindKernelDataInterfaceForComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 103 · prototype

```
TOptional<FText> UOptimusNode_ComputeKernelBase::BindKernelDataInterfaceForComputeKernel(const UOptimusComponentSourceBinding * InKernelPrimaryComponentSourceBinding,UComputeDataInterface * InOutKernelDataInterface,UOptimusKernelSource * InKernelSource,FOptimus_InterfaceBindingMap & OutInputDataBindings,TArray<FString> & OutGeneratedFunctions,bool & bOutUnifiedDispatchOnly) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57467)

<a id="sym-57482"></a>

## UOptimusNode_ComputeKernelBase::ProcessInputPinForComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 112 · prototype

```
TOptional<FText> UOptimusNode_ComputeKernelBase::ProcessInputPinForComputeKernel(bool bSupportUnifiedDispatchOnly,const FOptimusPinTraversalContext & InTraversalContext,const UOptimusNodePin * InInputPin,const FString & InGroupName,const FOptimus_KernelInputMap & InKernelInputs,UOptimusKernelSource * InKernelSource,TArray<FString> & OutGeneratedFunctions,FOptimus_InterfaceBindingMap & OutInputDataBindings,bool & bOutIsUnifiedDispatch) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57464)

<a id="sym-57483"></a>

## UOptimusNode_ComputeKernelBase::ProcessOutputPinForComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelBase.h, строка 124 · prototype

```
TOptional<FText> UOptimusNode_ComputeKernelBase::ProcessOutputPinForComputeKernel(bool bSupportUnifiedDispatchOnly,const FOptimusPinTraversalContext & InTraversalContext,const UOptimusNodePin * InOutputPin,const FOptimus_KernelOutputMap & InKernelOutputs,UOptimusKernelSource * InKernelSource,TArray<FString> & OutGeneratedFunctions,FOptimus_InterfaceBindingMap & OutInputDataBindings,FOptimus_InterfaceBindingMap & OutOutputDataBindings,bool & bOutIsUnifiedDispatch) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57465)

<a id="sym-57484"></a>

## UOptimusNode_ComputeKernelFunctionGeneratorClass::CreateNodeClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 14 · function

```
UClass * UOptimusNode_ComputeKernelFunctionGeneratorClass::CreateNodeClass(UObject * InPackage,FName InCategory,FName InKernelName,FIntVector InGroupSize,const TArray<FOptimusParameterBinding> & InInputBindings,const TArray<FOptimusParameterBinding> & InOutputBindings,const FString & InShaderSource)
```

AST · строки 14–117

```
24 Если (!ensure(InPackage) || !ensure(!InCategory.IsNone()) || !ensure(!InKernelName.IsNone()) || !ensure(InGroupSize.GetMin() > 0) || !ensure(!InShaderSource.IsEmpty()))
27   Возвращает nullptr
31 Если (!ensure(InInputBindings.Num() >= 1) || !ensure(InOutputBindings.Num() >= 1))
33   Возвращает nullptr
36 Перебор — for (const FOptimusParameterBinding& Binding: InInputBindings)
38   Если (!ensure(Binding.IsValid()))
40     Возвращает nullptr
43 Перебор — for (const FOptimusParameterBinding& Binding: InOutputBindings)
45   Если (!ensure(Binding.IsValid()))
47     Возвращает nullptr
51 Объявляет — FName ClassName(TEXT("Optimus_ComputeKernel_") + InKernelName.ToString());
53 Записывает в ClassName значение Optimus::GetUniqueNameForScope(InPackage, ClassName)
55 Объявляет — UClass *ParentClass = UOptimusNode_ComputeKernelFunction::StaticClass();
57 Объявляет — UOptimusNode_ComputeKernelFunctionGeneratorClass* KernelClass = NewObject<UOptimusNode_ComputeKernelFunctionGeneratorClass>(InPackage, ClassName, RF_Standalone|RF_Public);
59 Вызывает KernelClass->SetSuperStruct(ParentClass)
60 Записывает в KernelClass->PropertyLink значение ParentClass->PropertyLink
63 Записывает в KernelClass->Category значение InCategory
64 Записывает в KernelClass->KernelName значение InKernelName
65 Записывает в KernelClass->GroupSize значение InGroupSize
66 Записывает в KernelClass->InputBindings значение InInputBindings
67 Записывает в KernelClass->OutputBindings значение InOutputBindings
68 Записывает в KernelClass->ShaderSource значение InShaderSource
71 Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&KernelClass->ChildProperties);
72 Вызывает PropertyListBuilder.MoveToEnd()
75 Перебор — for (const FOptimusParameterBinding& InputBinding: InInputBindings)
77   Если (InputBinding.DataDomain.IsSingleton())
79     Объявляет — FProperty *Property = InputBinding.DataType->CreateProperty(KernelClass, InputBinding.Name);
82     Обновляет Property->PropertyFlags операцией |= с CPF_Edit
83     Ветка препроцессора — #if WITH_EDITOR
84       Вызывает Property->SetMetaData(TEXT("Category"), InKernelName.ToString() + TEXT(" Settings"))
95     Вызывает PropertyListBuilder.AppendNoTerminate(*Property)
100 Вызывает KernelClass->Bind()
101 Вызывает KernelClass->StaticLink(true)
102 Вызывает KernelClass->AddToRoot()
116 Возвращает KernelClass
```

<a id="sym-57485"></a>

## UOptimusNode_ComputeKernelFunctionGeneratorClass::InitPropertiesFromCustomList

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 123 · function

```
void UOptimusNode_ComputeKernelFunctionGeneratorClass::InitPropertiesFromCustomList(uint8 * InObjectPtr,const uint8 * InCDOPtr)
```

AST · строки 123–140

```
128 Если (!InObjectPtr || !InCDOPtr || !ensure(InObjectPtr != static_cast<const void*>(GetDefaultObject())))
130   Завершает вызов без значения
134 Цикл — for (TFieldIterator<FProperty> PropIt(this); PropIt; ++PropIt)
136   Объявляет — const FProperty* Property = *PropIt;
138   Вызывает Property->CopyCompleteValue_InContainer(InObjectPtr, InCDOPtr)
```

<a id="sym-57486"></a>

## UOptimusNode_ComputeKernelFunctionGeneratorClass::Link

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 143 · function

```
void UOptimusNode_ComputeKernelFunctionGeneratorClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 143–150

```
145 Вызывает UClass::Link(Ar, bRelinkExistingProperties)
149 Вызывает AssembleReferenceTokenStream(/*bForce=*/true)
```

<a id="sym-57487"></a>

## UOptimusNode_ComputeKernelFunction::UOptimusNode_ComputeKernelFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 153 · function

```
UOptimusNode_ComputeKernelFunction::UOptimusNode_ComputeKernelFunction()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-57488"></a>

## UOptimusNode_ComputeKernelFunction::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 158 · function

```
FText UOptimusNode_ComputeKernelFunction::GetDisplayName() const
```

AST · строки 158–161

```
160 Возвращает FText::FromString(FName::NameToDisplayString(GetGeneratorClass()->KernelName.ToString(), false))
```

<a id="sym-57489"></a>

## UOptimusNode_ComputeKernelFunction::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 164 · function

```
FName UOptimusNode_ComputeKernelFunction::GetNodeCategory() const
```

AST · строки 164–167

```
166 Возвращает GetGeneratorClass()->Category
```

<a id="sym-57490"></a>

## UOptimusNode_ComputeKernelFunction::GetKernelHlslName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 170 · function

```
FString UOptimusNode_ComputeKernelFunction::GetKernelHlslName() const
```

AST · строки 170–173

```
172 Возвращает GetGeneratorClass()->KernelName.ToString()
```

<a id="sym-57491"></a>

## UOptimusNode_ComputeKernelFunction::GetGroupSize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 176 · function

```
FIntVector UOptimusNode_ComputeKernelFunction::GetGroupSize() const
```

AST · строки 176–179

```
178 Возвращает GetGeneratorClass()->GroupSize
```

<a id="sym-57492"></a>

## UOptimusNode_ComputeKernelFunction::GetKernelSourceText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 182 · function

```
FString UOptimusNode_ComputeKernelFunction::GetKernelSourceText(bool bInIsUnifiedDispatch) const
```

AST · строки 182–186

```
184 Вызывает checkNoEntry()
185 Возвращает {}
```

<a id="sym-57493"></a>

## UOptimusNode_ComputeKernelFunction::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 189 · function

```
void UOptimusNode_ComputeKernelFunction::ConstructNode()
```

AST · строки 189–201

```
191 Объявляет — UOptimusNode_ComputeKernelFunctionGeneratorClass *NodeClass = GetGeneratorClass();
193 Перебор — for (const FOptimusParameterBinding& Binding: NodeClass->InputBindings)
195   Вызывает AddPinDirect(Binding.Name, EOptimusNodePinDirection::Input, Binding.DataDomain, Binding.DataType)
197 Перебор — for (const FOptimusParameterBinding& Binding: NodeClass->OutputBindings)
199   Вызывает AddPinDirect(Binding.Name, EOptimusNodePinDirection::Output, Binding.DataDomain, Binding.DataType)
```

<a id="sym-57494"></a>

## UOptimusNode_ComputeKernelFunction::GetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 204 · function

```
FOptimusExecutionDomain UOptimusNode_ComputeKernelFunction::GetExecutionDomain() const
```

AST · строки 204–207

```
206 Возвращает GetGeneratorClass()->ExecutionDomain
```

<a id="sym-57495"></a>

## UOptimusNode_ComputeKernelFunction::GetGeneratorClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.cpp, строка 210 · function

```
UOptimusNode_ComputeKernelFunctionGeneratorClass * UOptimusNode_ComputeKernelFunction::GetGeneratorClass() const
```

AST · строки 210–213

```
212 Возвращает Cast<UOptimusNode_ComputeKernelFunctionGeneratorClass>(GetClass())
```

<a id="sym-57496"></a>

## UOptimusNode_ComputeKernelFunctionGeneratorClass::CreateNodeClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 20 · prototype

```
UClass * UOptimusNode_ComputeKernelFunctionGeneratorClass::CreateNodeClass(UObject * InPackage,FName InCategory,FName InKernelName,FIntVector InGroupSize,const TArray<FOptimusParameterBinding> & InInputBindings,const TArray<FOptimusParameterBinding> & InOutputBindings,const FString & InShaderSource)
```

[Разбор связанной реализации](symbols-0058.md#sym-57484)

<a id="sym-57497"></a>

## UOptimusNode_ComputeKernelFunctionGeneratorClass::InitPropertiesFromCustomList

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 31 · prototype

```
void UOptimusNode_ComputeKernelFunctionGeneratorClass::InitPropertiesFromCustomList(uint8 * InObjectPtr,const uint8 * InCDOPtr)
```

[Разбор связанной реализации](symbols-0058.md#sym-57485)

Комментарий исходника

```
UClass overrides
```

<a id="sym-57498"></a>

## UOptimusNode_ComputeKernelFunctionGeneratorClass::Link

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 32 · prototype

```
void UOptimusNode_ComputeKernelFunctionGeneratorClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-0058.md#sym-57486)

<a id="sym-57499"></a>

## UOptimusNode_ComputeKernelFunction::UOptimusNode_ComputeKernelFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 67 · prototype

```
UE_API UOptimusNode_ComputeKernelFunction::UOptimusNode_ComputeKernelFunction()
```

[Разбор связанной реализации](symbols-0058.md#sym-57487)

<a id="sym-57500"></a>

## UOptimusNode_ComputeKernelFunction::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 70 · prototype

```
UE_API FText UOptimusNode_ComputeKernelFunction::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57488)

Комментарий исходника

```
UOptimusNode overrides
```

<a id="sym-57501"></a>

## UOptimusNode_ComputeKernelFunction::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 71 · prototype

```
UE_API FName UOptimusNode_ComputeKernelFunction::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57489)

<a id="sym-57502"></a>

## UOptimusNode_ComputeKernelFunction::GetKernelHlslName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 74 · prototype

```
UE_API FString UOptimusNode_ComputeKernelFunction::GetKernelHlslName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57490)

Комментарий исходника

```
UOptimusNode_ComputeKernelBase overrides
```

<a id="sym-57503"></a>

## UOptimusNode_ComputeKernelFunction::GetGroupSize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 75 · prototype

```
UE_API FIntVector UOptimusNode_ComputeKernelFunction::GetGroupSize() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57491)

<a id="sym-57504"></a>

## UOptimusNode_ComputeKernelFunction::GetKernelSourceText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 76 · prototype

```
UE_API FString UOptimusNode_ComputeKernelFunction::GetKernelSourceText(bool bInIsUnifiedDispatch) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57492)

<a id="sym-57505"></a>

## UOptimusNode_ComputeKernelFunction::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 78 · prototype

```
UE_API void UOptimusNode_ComputeKernelFunction::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57493)

<a id="sym-57506"></a>

## UOptimusNode_ComputeKernelFunction::GetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 81 · prototype

```
UE_API FOptimusExecutionDomain UOptimusNode_ComputeKernelFunction::GetExecutionDomain() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57494)

Комментарий исходника

```
IOptimusComputeKernelProvider
```

<a id="sym-57507"></a>

## UOptimusNode_ComputeKernelFunction::GetPrimaryGroupPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 82 · function

```
const UOptimusNodePin * UOptimusNode_ComputeKernelFunction::GetPrimaryGroupPin() const
```

AST · строки 82–82

```
82 Возвращает {}
```

<a id="sym-57508"></a>

## UOptimusNode_ComputeKernelFunction::MakeKernelDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 83 · function

```
UComputeDataInterface * UOptimusNode_ComputeKernelFunction::MakeKernelDataInterface(UObject * InOuter) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 83–83

```
83 Возвращает nullptr
```

<a id="sym-57509"></a>

## UOptimusNode_ComputeKernelFunction::DoesOutputPinSupportAtomic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 84 · function

```
bool UOptimusNode_ComputeKernelFunction::DoesOutputPinSupportAtomic(const UOptimusNodePin * InPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-57510"></a>

## UOptimusNode_ComputeKernelFunction::DoesOutputPinSupportRead

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 85 · function

```
bool UOptimusNode_ComputeKernelFunction::DoesOutputPinSupportRead(const UOptimusNodePin * InPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-57511"></a>

## UOptimusNode_ComputeKernelFunction::GetGeneratorClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ComputeKernelFunction.h, строка 87 · prototype

```
UE_API UOptimusNode_ComputeKernelFunctionGeneratorClass * UOptimusNode_ComputeKernelFunction::GetGeneratorClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57495)

<a id="sym-57512"></a>

## UOptimusNode_ConstantValueGeneratorClass::Link

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 15 · function

```
void UOptimusNode_ConstantValueGeneratorClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 15–22

```
17 Вызывает Super::Link(Ar, bRelinkExistingProperties)
21 Вызывает AssembleReferenceTokenStream(/*bForce=*/true)
```

<a id="sym-57513"></a>

## UOptimusNode_ConstantValueGeneratorClass::GetClassForType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 25 · function

```
UClass * UOptimusNode_ConstantValueGeneratorClass::GetClassForType(UPackage * InPackage,FOptimusDataTypeRef InDataType)
```

AST · строки 25–73

```
27 Объявляет — const FString ClassName = TEXT("OptimusNode_ConstantValue_") + InDataType.TypeName.ToString();
30 Объявляет — UOptimusNode_ConstantValueGeneratorClass *TypeClass = FindObject<UOptimusNode_ConstantValueGeneratorClass>(InPackage, *ClassName);
31 Если (!TypeClass)
33   Объявляет — UClass *ParentClass = UOptimusNode_ConstantValue::StaticClass();
35   Записывает в TypeClass значение NewObject<UOptimusNode_ConstantValueGeneratorClass>(InPackage, *ClassName, RF_Standalone|RF_Public)
36   Вызывает TypeClass->SetSuperStruct(ParentClass)
37   Записывает в TypeClass->PropertyLink значение ParentClass->PropertyLink
40   Обновляет TypeClass->ClassFlags операцией |= с CLASS_Hidden
43   Записывает в TypeClass->DataType значение InDataType
46   Объявляет — FProperty* InputValueProp = InDataType->CreateProperty(TypeClass, "Value");
47   Обновляет InputValueProp->PropertyFlags операцией |= с CPF_Edit
48   Ветка препроцессора — #if WITH_EDITOR
49     Вызывает InputValueProp->SetMetaData(UOptimusNode::PropertyMeta::Input, TEXT("1"))
50     Вызывает InputValueProp->SetMetaData(UOptimusNode::PropertyMeta::Category, TEXT("Value"))
54   Объявляет — FProperty* OutputValueProp = InDataType->CreateProperty(TypeClass, "Out");
56   Ветка препроцессора — #if WITH_EDITOR
57     Вызывает OutputValueProp->SetMetaData(UOptimusNode::PropertyMeta::Output, TEXT("1"))
61   Вызывает TypeClass->AddCppProperty(OutputValueProp)
62   Вызывает TypeClass->AddCppProperty(InputValueProp)
65   Вызывает TypeClass->Bind()
66   Вызывает TypeClass->StaticLink(true)
67   Вызывает TypeClass->AddToRoot()
70   Операция — (void)TypeClass->GetDefaultObject()
72 Возвращает TypeClass
```

<a id="sym-57514"></a>

## UOptimusNode_ConstantValue::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 76 · function

```
void UOptimusNode_ConstantValue::PostLoadNodeSpecificData()
```

AST · строки 76–86

```
78 Вызывает Super::PostLoadNodeSpecificData()
80 Если (!GetClass()->GetOuter()->IsA<UPackage>())
84   Вызывает Optimus::RenameObject(GetClass(), nullptr, GetPackage())
```

<a id="sym-57515"></a>

## UOptimusNode_ConstantValue::GetValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 88 · function

```
FOptimusValueContainerStruct UOptimusNode_ConstantValue::GetValue() const
```

AST · строки 88–107

```
90 Объявляет — FOptimusValueContainerStruct ValueContainer;
92 Объявляет — const UOptimusNodePin *ValuePin = FindPinFromPath({TEXT("Value")});
93 Если (ensure(ValuePin))
95   Объявляет — const FProperty *ValueProperty = ValuePin->GetPropertyFromPin();
96   Объявляет — FOptimusDataTypeRef DataType = GetValueDataType();
97   Если (ensure(ValueProperty) && ensure(DataType.IsValid()))
99     Объявляет — TArrayView<const uint8> ValueData(ValueProperty->ContainerPtrToValuePtr<uint8>(this), ValueProperty->GetSize());
101     Вызывает ValueContainer.SetType(DataType)
102     Вызывает ValueContainer.SetValue(DataType, ValueData)
106 Возвращает ValueContainer
```

<a id="sym-57516"></a>

## UOptimusNode_ConstantValue::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 112 · function

```
void UOptimusNode_ConstantValue::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 112–122

```
114 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
116 Объявляет — UOptimusNodeGraph* Graph = GetOwningGraph();
117 Если (UOptimusNodePin* ValuePin = FindPinFromPath({ TEXT("Value") }))
119   Вызывает Graph->Notify(EOptimusGraphNotifyType::PinValueChanged, ValuePin)
121 Вызывает Graph->GlobalNotify(EOptimusGlobalNotifyType::ConstantValueChanged, this)
```

<a id="sym-57517"></a>

## UOptimusNode_ConstantValue::GetValueIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 127 · function

```
FOptimusValueIdentifier UOptimusNode_ConstantValue::GetValueIdentifier() const
```

AST · строки 127–130

```
129 Возвращает {EOptimusValueType::Constant, Optimus::GetSanitizedNameForHlsl(*GetNodePath())}
```

<a id="sym-57518"></a>

## UOptimusNode_ConstantValue::GetValueDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 132 · function

```
FOptimusDataTypeRef UOptimusNode_ConstantValue::GetValueDataType() const
```

AST · строки 132–140

```
134 Объявляет — const UOptimusNode_ConstantValueGeneratorClass* Class = GetGeneratorClass();
135 Если (ensure(Class))
137   Возвращает Class->DataType
139 Возвращает {}
```

<a id="sym-57519"></a>

## UOptimusNode_ConstantValue::GetAssetPathForClassDefiner

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 142 · function

```
FTopLevelAssetPath UOptimusNode_ConstantValue::GetAssetPathForClassDefiner() const
```

AST · строки 142–145

```
144 Возвращает StaticClass()->GetClassPathName()
```

<a id="sym-57520"></a>

## UOptimusNode_ConstantValue::GetClassCreationString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 148 · function

```
FString UOptimusNode_ConstantValue::GetClassCreationString() const
```

AST · строки 148–155

```
150 Если (GetGeneratorClass())
152   Возвращает FString::Printf(TEXT("DataType=%s"), *GetGeneratorClass()->DataType->TypeName.ToString())
154 Возвращает {}
```

<a id="sym-57521"></a>

## UOptimusNode_ConstantValue::GetClassFromCreationString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 158 · function

```
UClass * UOptimusNode_ConstantValue::GetClassFromCreationString(UPackage * InPackage,const TCHAR * InCreationString) const
```

AST · строки 158–176

```
163 Объявляет — FName DataTypeName;
164 Если (!FParse::Value(InCreationString, TEXT("DataType="), DataTypeName))
166   Возвращает nullptr
169 Объявляет — FOptimusDataTypeHandle FoundDataType = FOptimusDataTypeRegistry::Get().FindType(DataTypeName);
170 Если (!FoundDataType.IsValid())
172   Возвращает nullptr
175 Возвращает UOptimusNode_ConstantValueGeneratorClass::GetClassForType(InPackage, FoundDataType)
```

<a id="sym-57522"></a>

## UOptimusNode_ConstantValue::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 179 · function

```
void UOptimusNode_ConstantValue::ConstructNode()
```

AST · строки 179–184

```
181 Вызывает SetDisplayName(FText::Format(FText::FromString(TEXT("{0} Constant")), GetValueDataType()->DisplayName))
183 Вызывает UOptimusNode::ConstructNode()
```

<a id="sym-57523"></a>

## UOptimusNode_ConstantValue::GetGeneratorClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.cpp, строка 187 · function

```
UOptimusNode_ConstantValueGeneratorClass * UOptimusNode_ConstantValue::GetGeneratorClass() const
```

AST · строки 187–190

```
189 Возвращает Cast<UOptimusNode_ConstantValueGeneratorClass>(GetClass())
```

<a id="sym-57524"></a>

## UOptimusNode_ConstantValueGeneratorClass::Link

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 32 · prototype

```
void UOptimusNode_ConstantValueGeneratorClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-0058.md#sym-57512)

Комментарий исходника

```
UClass overrides
```

<a id="sym-57525"></a>

## UOptimusNode_ConstantValueGeneratorClass::GetClassForType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 34 · prototype

```
UClass * UOptimusNode_ConstantValueGeneratorClass::GetClassForType(UPackage * InPackage,FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0058.md#sym-57513)

<a id="sym-57526"></a>

## UOptimusNode_ConstantValue::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 54 · function

```
FName UOptimusNode_ConstantValue::GetNodeCategory() const
```

AST · строки 54–57

```
56 Возвращает CategoryName::Values
```

<a id="sym-57527"></a>

## UOptimusNode_ConstantValue::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 60 · prototype

```
void UOptimusNode_ConstantValue::PostLoadNodeSpecificData()
```

[Разбор связанной реализации](symbols-0058.md#sym-57514)

<a id="sym-57528"></a>

## UOptimusNode_ConstantValue::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 63 · prototype

```
void UOptimusNode_ConstantValue::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57516)

<a id="sym-57529"></a>

## UOptimusNode_ConstantValue::GetValueIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 67 · prototype

```
FOptimusValueIdentifier UOptimusNode_ConstantValue::GetValueIdentifier() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57517)

Комментарий исходника

```
IOptimusValueProvider overrides
```

<a id="sym-57530"></a>

## UOptimusNode_ConstantValue::GetValueDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 68 · prototype

```
FOptimusDataTypeRef UOptimusNode_ConstantValue::GetValueDataType() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57518)

<a id="sym-57531"></a>

## UOptimusNode_ConstantValue::GetValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 69 · prototype

```
FOptimusValueContainerStruct UOptimusNode_ConstantValue::GetValue() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57515)

<a id="sym-57532"></a>

## UOptimusNode_ConstantValue::GetAssetPathForClassDefiner

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 72 · prototype

```
FTopLevelAssetPath UOptimusNode_ConstantValue::GetAssetPathForClassDefiner() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57519)

Комментарий исходника

```
IOptimusGeneratedClassDefiner implementation
```

<a id="sym-57533"></a>

## UOptimusNode_ConstantValue::GetClassCreationString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 73 · prototype

```
FString UOptimusNode_ConstantValue::GetClassCreationString() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57520)

<a id="sym-57534"></a>

## UOptimusNode_ConstantValue::GetClassFromCreationString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 74 · prototype

```
UClass * UOptimusNode_ConstantValue::GetClassFromCreationString(UPackage * InPackage,const TCHAR * InCreationString) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57521)

<a id="sym-57535"></a>

## UOptimusNode_ConstantValue::GetOutputPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 80 · function

```
EOptimusPinMutability UOptimusNode_ConstantValue::GetOutputPinMutability(const UOptimusNodePin * InPin) const
```

AST · строки 80–80

```
80 Возвращает EOptimusPinMutability::Immutable
```

<a id="sym-57536"></a>

## UOptimusNode_ConstantValue::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 84 · prototype

```
void UOptimusNode_ConstantValue::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57522)

<a id="sym-57537"></a>

## UOptimusNode_ConstantValue::GetGeneratorClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ConstantValue.h, строка 86 · prototype

```
UOptimusNode_ConstantValueGeneratorClass * UOptimusNode_ConstantValue::GetGeneratorClass() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57523)

<a id="sym-57538"></a>

## GetShaderValueTypeFriendlyName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 38 · function

```
FString GetShaderValueTypeFriendlyName(const FOptimusDataTypeRef & InDataType)
```

AST · строки 38–46

```
40 Объявляет — FName FriendlyName = NAME_None;
41 Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InDataType->TypeObject))
43   Записывает в FriendlyName значение Optimus::GetTypeName(UserDefinedStruct, false)
45 Возвращает InDataType->ShaderValueType->ToString(FriendlyName)
```

<a id="sym-57539"></a>

## IsConnectableInputDataPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 49 · function

```
bool IsConnectableInputDataPin(const UOptimusNodePin * InPin)
```

AST · строки 49–52

```
51 Возвращает InPin->GetDirection() == EOptimusNodePinDirection::Input && !InPin->IsGroupingPin()
```

<a id="sym-57540"></a>

## IsConnectableOutputPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 54 · function

```
bool IsConnectableOutputPin(const UOptimusNodePin * InPin)
```

AST · строки 54–57

```
56 Возвращает InPin->GetDirection() == EOptimusNodePinDirection::Output && !InPin->IsGroupingPin()
```

<a id="sym-57541"></a>

## IsGroupingInputPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 59 · function

```
bool IsGroupingInputPin(const UOptimusNodePin * InPin)
```

AST · строки 59–62

```
61 Возвращает InPin->GetDirection() == EOptimusNodePinDirection::Input && InPin->IsGroupingPin()
```

<a id="sym-57542"></a>

## IsSecondaryGroupInputPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 64 · function

```
bool IsSecondaryGroupInputPin(const UOptimusNodePin * InPin)
```

AST · строки 64–67

```
66 Возвращает InPin->GetName() != PrimaryGroupPinName && InPin->GetDirection() == EOptimusNodePinDirection::Input && InPin->IsGroupingPin()
```

<a id="sym-57543"></a>

## DoesBindingSupportAtomic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 69 · function

```
bool DoesBindingSupportAtomic(const FOptimusParameterBinding & InBinding)
```

AST · строки 69–72

```
71 Возвращает InBinding.bSupportAtomicIfCompatibleDataType && FOptimusDataTypeRegistry::Get().DoesTypeSupportAtomic(InBinding.DataType.Resolve())
```

<a id="sym-57544"></a>

## UOptimusNode_CustomComputeKernel::DoesSourceSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 74 · function

```
bool UOptimusNode_CustomComputeKernel::DoesSourceSupportUnifiedDispatch(const UOptimusNodePin & InOtherNodesPin)
```

AST · строки 74–91

```
76 Если (InOtherNodesPin.GetDirection() == EOptimusNodePinDirection::Output )
78   Если (const UOptimusNode_DataInterface* DataInterfaceNode = Cast<UOptimusNode_DataInterface>(InOtherNodesPin.GetOwningNode()))
80     Если (const UOptimusComputeDataInterface* DataInterface = DataInterfaceNode->GetDataInterface(GetTransientPackage()))
82       Если (!DataInterface->CanSupportUnifiedDispatch())
84         Возвращает false
90 Возвращает true
```

<a id="sym-57545"></a>

## UOptimusNode_CustomComputeKernel::UOptimusNode_CustomComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 94 · function

```
UOptimusNode_CustomComputeKernel::UOptimusNode_CustomComputeKernel()
```

AST · строки 94–100

```
96 Вызывает EnableDynamicPins()
97 Вызывает UpdatePreamble()
99 Записывает в KernelName значение DefaultKernelName
```

<a id="sym-57546"></a>

## UOptimusNode_CustomComputeKernel::GetKernelSourceText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 103 · function

```
FString UOptimusNode_CustomComputeKernel::GetKernelSourceText(bool bInIsUnifiedDispatch) const
```

AST · строки 103–116

```
105 Операция — using UKernelDI = UOptimusCustomComputeKernelDataInterface;
107 Возвращает Optimus::GetCookedKernelSource( GetPathName(), ShaderSource.ShaderText, GetKernelHlslName(), GroupSize, UKernelDI::StaticClass()->GetDefaultObject<UKernelDI>()->GetReadNumThreadsPerInvocationFunctionName(), UKernelDI::StaticClass()->GetDefaultObject<UKernelDI>()->GetReadThreadIndexOffsetFunctionName(), bInIsUnifiedDispatch )
```

<a id="sym-57547"></a>

## UOptimusNode_CustomComputeKernel::GetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 118 · function

```
FOptimusExecutionDomain UOptimusNode_CustomComputeKernel::GetExecutionDomain() const
```

AST · строки 118–121

```
120 Возвращает ExecutionDomain
```

<a id="sym-57548"></a>

## UOptimusNode_CustomComputeKernel::GetPrimaryGroupPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 123 · function

```
const UOptimusNodePin * UOptimusNode_CustomComputeKernel::GetPrimaryGroupPin() const
```

Возвращает результат GetPrimaryGroupPin_Internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает GetPrimaryGroupPin_Internal()
```

<a id="sym-57549"></a>

## UOptimusNode_CustomComputeKernel::MakeKernelDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 128 · function

```
UComputeDataInterface * UOptimusNode_CustomComputeKernel::MakeKernelDataInterface(UObject * InOuter) const
```

AST · строки 128–133

```
130 Объявляет — UOptimusCustomComputeKernelDataInterface* KernelDataInterface = NewObject<UOptimusCustomComputeKernelDataInterface>(InOuter);
132 Возвращает KernelDataInterface
```

<a id="sym-57550"></a>

## UOptimusNode_CustomComputeKernel::DoesOutputPinSupportAtomic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 135 · function

```
bool UOptimusNode_CustomComputeKernel::DoesOutputPinSupportAtomic(const UOptimusNodePin * InPin) const
```

AST · строки 135–150

```
137 Если (ensure(InPin->GetDirection() == EOptimusNodePinDirection::Output))
139   Если (const FOptimusParameterBinding* Binding = OutputBindingArray.FindByPredicate( [InPin](const FOptimusParameterBinding& InBinding) { return InBinding.Name == InPin->GetFName(); }))
145     Возвращает DoesBindingSupportAtomic(*Binding)
149 Возвращает false
```

<a id="sym-57551"></a>

## UOptimusNode_CustomComputeKernel::DoesOutputPinSupportAtomic::__anon2f3019b50102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 141 · function

```
UOptimusNode_CustomComputeKernel::DoesOutputPinSupportAtomic::__anon2f3019b50102(const FOptimusParameterBinding& InBinding)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [InPin]
142 Возвращает InBinding.Name == InPin->GetFName()
```

<a id="sym-57552"></a>

## UOptimusNode_CustomComputeKernel::DoesOutputPinSupportRead

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 152 · function

```
bool UOptimusNode_CustomComputeKernel::DoesOutputPinSupportRead(const UOptimusNodePin * InPin) const
```

AST · строки 152–167

```
154 Если (ensure(InPin->GetDirection() == EOptimusNodePinDirection::Output))
156   Если (const FOptimusParameterBinding* Binding = OutputBindingArray.FindByPredicate( [InPin](const FOptimusParameterBinding& InBinding) { return InBinding.Name == InPin->GetFName(); }))
162     Возвращает Binding->bSupportRead
166 Возвращает false
```

<a id="sym-57553"></a>

## UOptimusNode_CustomComputeKernel::DoesOutputPinSupportRead::__anon2f3019b50202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 158 · function

```
UOptimusNode_CustomComputeKernel::DoesOutputPinSupportRead::__anon2f3019b50202(const FOptimusParameterBinding& InBinding)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [InPin]
159 Возвращает InBinding.Name == InPin->GetFName()
```

<a id="sym-57554"></a>

## UOptimusNode_CustomComputeKernel::GetNameForShaderTextEditor

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 171 · function

```
FString UOptimusNode_CustomComputeKernel::GetNameForShaderTextEditor() const
```

Возвращает результат KernelName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает KernelName.ToString()
```

<a id="sym-57555"></a>

## UOptimusNode_CustomComputeKernel::GetDeclarations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 176 · function

```
FString UOptimusNode_CustomComputeKernel::GetDeclarations() const
```

AST · строки 176–179

```
178 Возвращает ShaderSource.Declarations
```

<a id="sym-57556"></a>

## UOptimusNode_CustomComputeKernel::GetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 181 · function

```
FString UOptimusNode_CustomComputeKernel::GetShaderText() const
```

AST · строки 181–184

```
183 Возвращает ShaderSource.ShaderText
```

<a id="sym-57557"></a>

## UOptimusNode_CustomComputeKernel::SetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 186 · function

```
void UOptimusNode_CustomComputeKernel::SetShaderText(const FString & NewText)
```

AST · строки 186–196

```
188 Вызывает PreEditChange(nullptr)
190 Вызывает Modify()
191 Записывает в ShaderSource.ShaderText значение NewText
193 Объявляет — FPropertyChangedEvent PropertyChangedEvent(FindFProperty<FProperty>(StaticClass(), GET_MEMBER_NAME_CHECKED(UOptimusNode_CustomComputeKernel, ShaderSource)), EPropertyChangeType::ValueSet);
195 Вызывает PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-57558"></a>

## UOptimusNode_CustomComputeKernel::IsShaderTextReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 198 · function

```
bool UOptimusNode_CustomComputeKernel::IsShaderTextReadOnly() const
```

AST · строки 198–201

```
200 Возвращает GetOwningGraph()->IsReadOnly()
```

<a id="sym-57559"></a>

## UOptimusNode_CustomComputeKernel::GetBindingDeclaration

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 205 · function

```
FString UOptimusNode_CustomComputeKernel::GetBindingDeclaration(FName BindingName) const
```

AST · строки 205–236

```
209 Объявляет — auto ParameterBindingPredicate = [BindingName](const FOptimusParameterBinding& InBinding) { if (InBinding.Name == BindingName) { return true; } return false; };
219 Если (const FOptimusParameterBinding* Binding = InputBindingArray.FindByPredicate(ParameterBindingPredicate))
221   Возвращает GetDeclarationForBinding(*Binding, true)
223 Если (const FOptimusParameterBinding* Binding = OutputBindingArray.FindByPredicate(ParameterBindingPredicate))
225   Возвращает GetDeclarationForBinding(*Binding, false)
227 Перебор — for (const FOptimusSecondaryInputBindingsGroup& InputGroup: SecondaryInputBindingGroups)
229   Если (const FOptimusParameterBinding* Binding = InputGroup.BindingArray.FindByPredicate(ParameterBindingPredicate))
231     Возвращает GetDeclarationForBinding(*Binding, true)
235 Возвращает FString()
```

<a id="sym-57560"></a>

## UOptimusNode_CustomComputeKernel::GetBindingDeclaration::__anon2f3019b50302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 210 · function

```
UOptimusNode_CustomComputeKernel::GetBindingDeclaration::__anon2f3019b50302(const FOptimusParameterBinding& InBinding)
```

Лямбда AST · строки 210–217

```
209 Захват лямбды — [BindingName]
211 Если (InBinding.Name == BindingName)
213   Возвращает true
216 Возвращает false
```

<a id="sym-57561"></a>

## UOptimusNode_CustomComputeKernel::GetBindingSupportAtomicCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 238 · function

```
bool UOptimusNode_CustomComputeKernel::GetBindingSupportAtomicCheckBoxVisibility(FName BindingName) const
```

AST · строки 238–259

```
240 Объявляет — auto ParameterBindingPredicate = [BindingName](const FOptimusParameterBinding& InBinding) { if (InBinding.Name == BindingName) { return true; } return false; };
250 Если (const FOptimusParameterBinding* Binding = OutputBindingArray.FindByPredicate(ParameterBindingPredicate))
252   Если (FOptimusDataTypeRegistry::Get().DoesTypeSupportAtomic(Binding->DataType.Resolve()))
254     Возвращает true
258 Возвращает false
```

<a id="sym-57562"></a>

## UOptimusNode_CustomComputeKernel::GetBindingSupportAtomicCheckBoxVisibility::__anon2f3019b50402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 241 · function

```
UOptimusNode_CustomComputeKernel::GetBindingSupportAtomicCheckBoxVisibility::__anon2f3019b50402(const FOptimusParameterBinding& InBinding)
```

Лямбда AST · строки 241–248

```
240 Захват лямбды — [BindingName]
242 Если (InBinding.Name == BindingName)
244   Возвращает true
247 Возвращает false
```

<a id="sym-57563"></a>

## UOptimusNode_CustomComputeKernel::GetBindingSupportReadCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 261 · function

```
bool UOptimusNode_CustomComputeKernel::GetBindingSupportReadCheckBoxVisibility(FName BindingName) const
```

AST · строки 261–279

```
263 Объявляет — auto ParameterBindingPredicate = [BindingName](const FOptimusParameterBinding& InBinding) { if (InBinding.Name == BindingName) { return true; } return false; };
273 Если (const FOptimusParameterBinding* Binding = OutputBindingArray.FindByPredicate(ParameterBindingPredicate))
275   Возвращает true
278 Возвращает false
```

<a id="sym-57564"></a>

## UOptimusNode_CustomComputeKernel::GetBindingSupportReadCheckBoxVisibility::__anon2f3019b50502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 264 · function

```
UOptimusNode_CustomComputeKernel::GetBindingSupportReadCheckBoxVisibility::__anon2f3019b50502(const FOptimusParameterBinding& InBinding)
```

Лямбда AST · строки 264–271

```
263 Захват лямбды — [BindingName]
265 Если (InBinding.Name == BindingName)
267   Возвращает true
270 Возвращает false
```

<a id="sym-57565"></a>

## UOptimusNode_CustomComputeKernel::GetTypeUsageFlags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 281 · function

```
EOptimusDataTypeUsageFlags UOptimusNode_CustomComputeKernel::GetTypeUsageFlags(const FOptimusDataDomain & InDataDomain) const
```

AST · строки 281–289

```
283 Если (InDataDomain.IsSingleton())
285   Возвращает EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::AnimAttributes | EOptimusDataTypeUsageFlags::DataInterfaceOutput
288 Возвращает EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::PerBoneAnimAttribute
```

<a id="sym-57566"></a>

## UOptimusNode_CustomComputeKernel::GetAvailableAdderPinActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 292 · function

```
TArray<IOptimusNodeAdderPinProvider::FAdderPinAction> UOptimusNode_CustomComputeKernel::GetAvailableAdderPinActions(const UOptimusNodePin * InSourcePin,EOptimusNodePinDirection InNewPinDirection,FString * OutReason) const
```

AST · строки 292–458

```
298 Если (InSourcePin->GetDataType().IsValid())
300   Если (!EnumHasAnyFlags(InSourcePin->GetDataType()->UsageFlags, GetTypeUsageFlags(InSourcePin->GetDataDomain())))
302     Если (OutReason)
304       Записывает в *OutReason значение TEXT("Can't add pin with this type")
307     Возвращает {}
312 Объявляет — TSet<UOptimusComponentSourceBinding*> SourceComponentBindings = InSourcePin->GetComponentSourceBindings({});
314 Объявляет — TArray<UOptimusNodePin*> GroupPins;
316 Перебор — for (UOptimusNodePin* GroupPin: GetPins())
318   Если (IsGroupingInputPin(GroupPin))
320     Вызывает GroupPins.Add(GroupPin)
324 Если (InNewPinDirection == EOptimusNodePinDirection::Output)
326   Если (InSourcePin->GetDataDomain().IsSingleton())
328     Если (OutReason)
330       Записывает в *OutReason значение TEXT("Can't add parameter pin as output")
333     Возвращает {}
336   Объявляет — FAdderPinAction Action;
338   Записывает в Action.DisplayName значение NAME_None
339   Записывает в Action.NewPinDirection значение InNewPinDirection
340   Записывает в Action.Key значение NAME_None
341   Записывает в Action.ToolTip значение FText::GetEmpty()
342   Записывает в Action.bCanAutoLink значение false
344   Если (InSourcePin->GetDirection() != InNewPinDirection)
346     Объявляет — const UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin();
347     Объявляет — TSet<UOptimusComponentSourceBinding*> PrimaryGroupComponentBindings = PrimaryGroupPin->GetComponentSourceBindingsRecursively({});
348     Объявляет — TSet<UOptimusComponentSourceBinding*> MatchingBindings = PrimaryGroupComponentBindings.Intersect(SourceComponentBindings);
350     Если (MatchingBindings.Num() > 0 || SourceComponentBindings.Num() == 0 || // Source-less pin can be added to kernel PrimaryGroupComponentBindings.Num() == 0)
354       Записывает в Action.bCanAutoLink значение true
358   Возвращает { Action }
360 Иначе
360   Если (InNewPinDirection == EOptimusNodePinDirection::Input)
362     Если (InSourcePin->GetDirection() == EOptimusNodePinDirection::Input)
366       Объявляет — TArray<FAdderPinAction> Actions;
368       Перебор — for (UOptimusNodePin* GroupPin: GroupPins)
370         Объявляет — FAdderPinAction Action;
371         Записывает в Action.NewPinDirection значение InNewPinDirection
372         Записывает в Action.DisplayName значение GroupPin->GetFName()
373         Записывает в Action.Key значение GroupPin->GetFName()
375         Записывает в Action.bCanAutoLink значение false
376         Записывает в Action.ToolTip значение LOCTEXT("AdderPinToolTipDirectionMismatch", "Add pin only, can't link input to input")
378         Вызывает Actions.Add(Action)
381       Возвращает Actions
383     Иначе
383       Если (InSourcePin->GetDirection() == EOptimusNodePinDirection::Output)
385         Объявляет — TArray<FAdderPinAction> Actions;
387         Объявляет — const bool bSourceSupportUnifiedDispatch = DoesSourceSupportUnifiedDispatch(*InSourcePin);
389         Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupPins.Num(); GroupIndex++)
391           Объявляет — UOptimusNodePin* GroupPin = GroupPins[GroupIndex];
392           Объявляет — FAdderPinAction Action;
393           Записывает в Action.NewPinDirection значение InNewPinDirection
394           Записывает в Action.DisplayName значение GroupPin->GetFName()
395           Записывает в Action.Key значение GroupPin->GetFName()
397           Объявляет — TSet<UOptimusComponentSourceBinding*> ComponentBindingsForGroup = GroupPin->GetComponentSourceBindingsRecursively({});
398           Объявляет — TSet<UOptimusComponentSourceBinding*> MatchingBindings = ComponentBindingsForGroup.Intersect(SourceComponentBindings);
400           Если (MatchingBindings.Num() > 0 || SourceComponentBindings.Num() == 0 || // Source-less pin can be added to any group ComponentBindingsForGroup.Num() == 0)
404             Записывает в Action.bCanAutoLink значение true
406           Иначе
408             Записывает в Action.bCanAutoLink значение false
409             Записывает в Action.ToolTip значение LOCTEXT("AdderPinToolTipComponentMismatch", "Add pin only, can't auto-link due to group's component binding not matching that of the source pin")
414           Если (GroupIndex >= 1 && !bSourceSupportUnifiedDispatch)
416             Записывает в Action.bCanAutoLink значение false
417             Записывает в Action.ToolTip значение LOCTEXT("AdderPinToolTipCannotLinkNonUnified", "Add pin only, can't link due to data interface not supporting unified dispatch, consider insert kernel inbetween")
420           Вызывает Actions.Add(Action)
423         Объявляет — bool bHasAutoLinkAction = false;
424         Перебор — for (const FAdderPinAction& Action : Actions)
426           Если (Action.bCanAutoLink)
428             Записывает в bHasAutoLinkAction значение true
429             Выходит из ближайшего цикла или switch — break;
433         Если (!bHasAutoLinkAction && bSourceSupportUnifiedDispatch)
435           Объявляет — FAdderPinAction AddNewGroupAction;
436           Записывает в AddNewGroupAction.DisplayName значение TEXT("Add a New Group")
437           Записывает в AddNewGroupAction.NewPinDirection значение InNewPinDirection
438           Записывает в AddNewGroupAction.Key значение AdderPinActionKeyAddNewGroup
439           Записывает в AddNewGroupAction.bCanAutoLink значение true
441           Вызывает Actions.Add(AddNewGroupAction)
444         Перебор — for (FAdderPinAction& Action : Actions)
446           Если (Action.bCanAutoLink)
448             Записывает в Action.ToolTip значение LOCTEXT("AdderPinToolTipAutoLink", "Group accepts pin connection")
449             Выходит из ближайшего цикла или switch — break;
453         Возвращает Actions
457 Возвращает {}
```

<a id="sym-57567"></a>

## UOptimusNode_CustomComputeKernel::TryAddPinFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 460 · function

```
TArray<UOptimusNodePin * > UOptimusNode_CustomComputeKernel::TryAddPinFromPin(const FAdderPinAction & InSelectedAction,UOptimusNodePin * InSourcePin,FName InNameToUse)
```

AST · строки 460–564

```
466 Объявляет — TArray<UOptimusNodePin*> AddedPins;
468 Объявляет — TArray<FOptimusParameterBinding>* BindingArray = nullptr;
469 Объявляет — UOptimusNodePin* ParentPin = nullptr;
470 Объявляет — UOptimusNodePin* BeforePin = nullptr;
472 Если (InSelectedAction.NewPinDirection == EOptimusNodePinDirection::Output)
474   Записывает в BindingArray значение &OutputBindingArray.InnerArray
476 Иначе
476   Если (InSelectedAction.NewPinDirection == EOptimusNodePinDirection::Input)
478     Если (InSelectedAction.Key == AdderPinActionKeyAddNewGroup)
482       Объявляет — TSet<UOptimusComponentSourceBinding*> ComponentBindings = InSourcePin->GetComponentSourceBindings({});
484       Вызывает check(ComponentBindings.Num() != 0)
486       Объявляет — UOptimusComponentSourceBinding* ComponentBinding = *ComponentBindings.begin();
488       Объявляет — FName GroupName = GetSanitizedNewPinName(nullptr, ComponentBinding->GetFName());
490       Записывает в SecondaryInputBindingGroups.AddDefaulted_GetRef().GroupName значение GroupName
491       Записывает в BindingArray значение &SecondaryInputBindingGroups.Last().BindingArray.InnerArray
493       Вызывает AddedPins.Add(AddGroupingPinDirect(GroupName, EOptimusNodePinDirection::Input))
494       Записывает в ParentPin значение AddedPins.Last()
496     Иначе
500       Объявляет — TArray<UOptimusNodePin*> GroupPins;
501       Перебор — for (UOptimusNodePin* GroupPin: GetPins())
503         Если (IsGroupingInputPin(GroupPin))
505           Вызывает GroupPins.Add(GroupPin)
509       Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupPins.Num(); GroupIndex++)
511         Объявляет — UOptimusNodePin* GroupPin = GroupPins[GroupIndex];
513         Если (GroupPin->GetFName() == InSelectedAction.Key)
515           Записывает в ParentPin значение GroupPin
517           Если (GroupIndex == 0)
519             Записывает в BindingArray значение &InputBindingArray.InnerArray
521           Иначе
524             Объявляет — FOptimusSecondaryInputBindingsGroup* Group = SecondaryInputBindingGroups.FindByPredicate( [ParentPin](const FOptimusSecondaryInputBindingsGroup& InGroup) { return InGroup.GroupName == ParentPin->GetFName(); });
530             Если (!ensure(Group))
532               Возвращает {}
535             Записывает в BindingArray значение &Group->BindingArray.InnerArray
537           Выходит из ближайшего цикла или switch — break;
543 Если (!ensure(BindingArray))
545   Возвращает {}
548 Если (ParentPin)
550   Вызывает ParentPin->SetIsExpanded(true)
553 Объявляет — FOptimusParameterBinding Binding;
554 Записывает в Binding.Name значение GetSanitizedNewPinName(ParentPin, InNameToUse)
555 Записывает в Binding.DataType значение {InSourcePin->GetDataType()}
556 Записывает в Binding.DataDomain значение InSourcePin->GetDataDomain()
558 Вызывает BindingArray->Add(Binding)
559 Вызывает UpdatePreamble()
561 Вызывает AddedPins.Add(AddPinDirect(Binding.Name, InSelectedAction.NewPinDirection, Binding.DataDomain, Binding.DataType, BeforePin, ParentPin))
563 Возвращает AddedPins
```

<a id="sym-57568"></a>

## UOptimusNode_CustomComputeKernel::TryAddPinFromPin::__anon2f3019b50602

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 526 · function

```
UOptimusNode_CustomComputeKernel::TryAddPinFromPin::__anon2f3019b50602(const FOptimusSecondaryInputBindingsGroup& InGroup)
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — [ParentPin]
527 Возвращает InGroup.GroupName == ParentPin->GetFName()
```

<a id="sym-57569"></a>

## UOptimusNode_CustomComputeKernel::RemoveAddedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 567 · function

```
bool UOptimusNode_CustomComputeKernel::RemoveAddedPins(TConstArrayView<UOptimusNodePin * > InAddedPinsToRemove)
```

AST · строки 567–635

```
571 Если (InAddedPinsToRemove.Num() == 0)
573   Возвращает true
577 Если (!ensure(InAddedPinsToRemove.Num() <= 2))
579   Возвращает false
582 Если (InAddedPinsToRemove.Num() == 1)
584   Объявляет — UOptimusNodePin* PinToRemove = InAddedPinsToRemove[0];
586   Объявляет — TArray<FOptimusParameterBinding>* BindingArray = PinToRemove->GetDirection() == EOptimusNodePinDirection::Input ? &InputBindingArray.InnerArray : &OutputBindingArray.InnerArray;
590   Если (UOptimusNodePin* GroupPin = PinToRemove->GetParentPin())
592     Если (GroupPin->GetFName() != PrimaryGroupPinName)
594       Объявляет — FOptimusSecondaryInputBindingsGroup* Group = SecondaryInputBindingGroups.FindByPredicate( [GroupPin](const FOptimusSecondaryInputBindingsGroup& InGroup) { return InGroup.GroupName == GroupPin->GetFName(); });
600       Если (!ensure(Group))
602         Возвращает false
605       Записывает в BindingArray значение &Group->BindingArray.InnerArray
610   Вызывает BindingArray->RemoveAll( [PinToRemove](const FOptimusParameterBinding& Binding) { return Binding.Name == PinToRemove->GetFName(); })
615   Вызывает UpdatePreamble()
616   Возвращает RemovePinDirect(PinToRemove)
619 Вызывает check(InAddedPinsToRemove.Num() == 2)
621 Объявляет — UOptimusNodePin* GroupPin = InAddedPinsToRemove[0];
622 Вызывает check(GroupPin->GetDirection() == EOptimusNodePinDirection::Input)
623 Вызывает check(GroupPin->GetSubPins().Num() == 1)
624 Вызывает check(GroupPin->GetSubPins()[0] == InAddedPinsToRemove[1])
626 Вызывает SecondaryInputBindingGroups.RemoveAll( [GroupPin](const FOptimusSecondaryInputBindingsGroup& InGroup) { return InGroup.GroupName == GroupPin->GetFName(); })
632 Вызывает UpdatePreamble()
634 Возвращает RemovePinDirect(GroupPin)
```

<a id="sym-57570"></a>

## UOptimusNode_CustomComputeKernel::RemoveAddedPins::__anon2f3019b50702

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 596 · function

```
UOptimusNode_CustomComputeKernel::RemoveAddedPins::__anon2f3019b50702(const FOptimusSecondaryInputBindingsGroup& InGroup)
```

Лямбда AST · строки 596–598

```
595 Захват лямбды — [GroupPin]
597 Возвращает InGroup.GroupName == GroupPin->GetFName()
```

<a id="sym-57571"></a>

## UOptimusNode_CustomComputeKernel::RemoveAddedPins::__anon2f3019b50802

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 612 · function

```
UOptimusNode_CustomComputeKernel::RemoveAddedPins::__anon2f3019b50802(const FOptimusParameterBinding& Binding)
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [PinToRemove]
613 Возвращает Binding.Name == PinToRemove->GetFName()
```

<a id="sym-57572"></a>

## UOptimusNode_CustomComputeKernel::RemoveAddedPins::__anon2f3019b50902

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 628 · function

```
UOptimusNode_CustomComputeKernel::RemoveAddedPins::__anon2f3019b50902(const FOptimusSecondaryInputBindingsGroup& InGroup)
```

Лямбда AST · строки 628–630

```
627 Захват лямбды — [GroupPin]
629 Возвращает InGroup.GroupName == GroupPin->GetFName()
```

<a id="sym-57573"></a>

## UOptimusNode_CustomComputeKernel::GetSanitizedNewPinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 638 · function

```
FName UOptimusNode_CustomComputeKernel::GetSanitizedNewPinName(UOptimusNodePin * InParentPin,FName InPinName)
```

AST · строки 638–666

```
643 Объявляет — FName NewName = Optimus::GetSanitizedNameForHlsl(InPinName);
646 Если (NewName == GetNumThreadsReservedName())
648   Вызывает NewName.SetNumber(1)
651 Объявляет — UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal();
653 Если (InParentPin && InParentPin != PrimaryGroupPin)
655   Записывает в NewName значение GetAvailablePinNameStable(InParentPin, NewName)
657 Иначе
660   Записывает в NewName значение GetAvailablePinNameStable(this, NewName)
661   Записывает в NewName значение GetAvailablePinNameStable(PrimaryGroupPin, NewName)
665 Возвращает NewName
```

<a id="sym-57574"></a>

## UOptimusNode_CustomComputeKernel::GetExecutionDomains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 668 · function

```
TArray<FName> UOptimusNode_CustomComputeKernel::GetExecutionDomains() const
```

AST · строки 668–682

```
672 Объявляет — TSet<UOptimusComponentSourceBinding*> PrimaryBindings = GetPrimaryGroupPin()->GetComponentSourceBindingsRecursively({});
674 Если (PrimaryBindings.Num() == 1)
676   Возвращает PrimaryBindings.Array()[0]->GetComponentSource()->GetExecutionDomains()
678 Иначе
680   Возвращает UOptimusComponentSource::GetAllExecutionDomains().Array()
```

<a id="sym-57575"></a>

## UOptimusNode_CustomComputeKernel::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 684 · function

```
void UOptimusNode_CustomComputeKernel::OnDataTypeChanged(FName InTypeName)
```

AST · строки 684–689

```
686 Вызывает Super::OnDataTypeChanged(InTypeName)
688 Вызывает UpdatePreamble()
```

<a id="sym-57576"></a>

## UOptimusNode_CustomComputeKernel::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 691 · function

```
void UOptimusNode_CustomComputeKernel::PostLoadNodeSpecificData()
```

AST с фрагментами · строки 691–735

```
693 Вызывает Super::PostLoadNodeSpecificData()
695 Если (GetLinkerCustomVersion(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::SwitchToParameterBindingArrayStruct)
697   Вызывает Modify()
698   Записывает в InputBindingArray.InnerArray значение InputBindings_DEPRECATED
699   Записывает в OutputBindingArray.InnerArray значение OutputBindings_DEPRECATED
702 Если (!Parameters_DEPRECATED.IsEmpty())
704   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FOptimusParameterBinding> ParameterInputBindings;
707   Перебор — for (const FOptimus_ShaderBinding& OldBinding: Parameters_DEPRECATED)
709     Объявляет — FOptimusParameterBinding NewBinding;
710     Записывает в NewBinding.Name значение OldBinding.Name
711     Записывает в NewBinding.DataType значение OldBinding.DataType
712     Записывает в NewBinding.DataDomain значение FOptimusDataDomain()
714     Вызывает ParameterInputBindings.Add(NewBinding)
717   Вызывает InputBindingArray.InnerArray.Insert(ParameterInputBindings, 0)
719   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
723 Если (GetLinkerCustomVersion(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::KernelDataInterface)
725   Вызывает PostLoadExtractExecutionDomain()
726   Вызывает PostLoadAddMissingPrimaryGroupPin()
729 Если (GetLinkerCustomVersion(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::KernelParameterBindingToggleAtomic)
731   Вызывает PostLoadExtractAtomicModeFromConnectedResource()
734 Вызывает SetDisplayName(FText::FromName(KernelName))
```

<a id="sym-57577"></a>

## UOptimusNode_CustomComputeKernel::GetKernelHlslName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 737 · function

```
FString UOptimusNode_CustomComputeKernel::GetKernelHlslName() const
```

AST · строки 737–745

```
744 Возвращает KernelName.ToString() + TEXT("_") + GetName()
```

<a id="sym-57578"></a>

## UOptimusNode_CustomComputeKernel::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 748 · function

```
void UOptimusNode_CustomComputeKernel::Serialize(FArchive & Ar)
```

AST · строки 748–752

```
750 Вызывает Super::Serialize(Ar)
751 Вызывает Ar.UsingCustomVersion(FOptimusObjectVersion::GUID)
```

<a id="sym-57579"></a>

## UOptimusNode_CustomComputeKernel::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 756 · function

```
void UOptimusNode_CustomComputeKernel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 756–790

```
760 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
762 Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet)
764   Если (CastField<FArrayProperty>(PropertyChangedEvent.Property) && PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.GetPropertyName().ToString()) == INDEX_NONE)
767     Вызывает PropertyArrayPasted(PropertyChangedEvent)
769   Иначе
771     Вызывает PropertyValueChanged(PropertyChangedEvent)
774 Иначе
774   Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayAdd)
776     Вызывает PropertyArrayItemAdded(PropertyChangedEvent)
778   Иначе
778     Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayRemove)
780       Вызывает PropertyArrayItemRemoved(PropertyChangedEvent)
782     Иначе
782       Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayClear)
784         Вызывает PropertyArrayCleared(PropertyChangedEvent)
786       Иначе
786         Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayMove)
788           Вызывает PropertyArrayItemMoved(PropertyChangedEvent)
```

<a id="sym-57580"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayPasted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 792 · function

```
void UOptimusNode_CustomComputeKernel::PropertyArrayPasted(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 792–865

```
794 Объявляет — auto RemoveAllPinsByPredicate = [this]( TArrayView<UOptimusNodePin* const> InPins, TFunction<bool(const UOptimusNodePin*)> InPredicate) { // Make a copy of the pins, since we're removing from the array represented by the view. for (UOptimusNodePin* Pin: TArray<UOptimusNodePin*>(InPins)) { if (InPredicate(Pin)) { RemovePin(Pin); } } };
808 Вызывает FOptimusActionScope(*GetActionStack(), TEXT("Paste Bindings"))
810 Если (InPropertyChangedEvent.GetMemberPropertyName() == ExtraInputBindingGroupsName)
817   Вызывает RemoveAllPinsByPredicate(GetPins(), IsSecondaryGroupInputPin)
819   Перебор — for (const FOptimusSecondaryInputBindingsGroup& InputGroup: SecondaryInputBindingGroups)
821     Объявляет — UOptimusNodePin* GroupPin = AddGroupingPin(InputGroup.GroupName, EOptimusNodePinDirection::Input);
823     Перебор — for (const FOptimusParameterBinding& Binding: InputGroup.BindingArray)
825       Вызывает AddPin(Binding.Name, EOptimusNodePinDirection::Input, Binding.DataDomain, Binding.DataType, nullptr, GroupPin)
828     Если (InputGroup.BindingArray.Num() > 0)
831       Вызывает GroupPin->SetIsExpanded(true)
835   Вызывает UpdatePreamble()
837 Иначе
837   Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsName)
839     Объявляет — UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal();
840     Вызывает RemoveAllPinsByPredicate(PrimaryGroupPin->GetSubPins() , IsConnectableInputDataPin)
842     Перебор — for (const FOptimusParameterBinding& Binding: InputBindingArray)
844       Вызывает AddPin(Binding.Name, EOptimusNodePinDirection::Input, Binding.DataDomain, Binding.DataType, nullptr, PrimaryGroupPin)
847     Если (InputBindingArray.Num() > 0)
849       Вызывает PrimaryGroupPin->SetIsExpanded(true)
852     Вызывает UpdatePreamble()
854   Иначе
854     Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsName)
856       Вызывает RemoveAllPinsByPredicate(GetPins(), IsConnectableOutputPin)
858       Перебор — for (const FOptimusParameterBinding& Binding: OutputBindingArray)
860         Вызывает AddPin(Binding.Name, EOptimusNodePinDirection::Output, Binding.DataDomain, Binding.DataType)
863       Вызывает UpdatePreamble()
```

<a id="sym-57581"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayPasted::__anon2f3019b50a02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 797 · function

```
UOptimusNode_CustomComputeKernel::PropertyArrayPasted::__anon2f3019b50a02( TArrayView<UOptimusNodePin* const> InPins, TFunction<bool(const UOptimusNodePin*)> InPredicate)
```

Лямбда AST · строки 797–806

```
794 Захват лямбды — [this]
799 Перебор — for (UOptimusNodePin* Pin: TArray<UOptimusNodePin*>(InPins))
801   Если (InPredicate(Pin))
803     Вызывает RemovePin(Pin)
```

<a id="sym-57582"></a>

## UOptimusNode_CustomComputeKernel::PropertyValueChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 867 · function

```
void UOptimusNode_CustomComputeKernel::PropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 867–1036

```
871 Объявляет — auto UpdatePinsFromBindings = [this]( UOptimusNodePin* InParentPin, TArrayView<UOptimusNodePin* const> InPins, TFunction<bool(const UOptimusNodePin*)> InPinFilter, FOptimusParameterBindingArray &InBindings, TFunction<void(UOptimusNodePin*, FOptimusParameterBinding&, UOptimusNodePin*)> InApplyFunc ) { int32 Index = 0; for (UOptimusNodePin* Pin: InPins) { if (InPinFilter(Pin)) { FOptimusParameterBinding& Binding = InBindings[Index]; InApplyFunc(InParentPin, Binding, Pin); Index++; } } };
893 Объявляет — auto UpdateAllBindings = [&]( TFunction<void(UOptimusNodePin*, FOptimusParameterBinding&, UOptimusNodePin*)> InApplyFunc ) -> bool { if (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsName) { UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal(); UpdatePinsFromBindings(PrimaryGroupPin, PrimaryGroupPin->GetSubPins(), IsConnectableInputDataPin, InputBindingArray, InApplyFunc); return true; } if (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsName) { UpdatePinsFromBindings(nullptr, GetPins(), IsConnectableOutputPin, OutputBindingArray, InApplyFunc); return true; } if (InPropertyChangedEvent.GetMemberPropertyName() == ExtraInputBindingGroupsName) { int32 GroupIndex = 0; for (UOptimusNodePin* GroupPin: GetPins()) { if (IsSecondaryGroupInputPin(GroupPin)) { FOptimusSecondaryInputBindingsGroup& BindingsGroup = SecondaryInputBindingGroups[GroupIndex]; UpdatePinsFromBindings(GroupPin, GroupPin->GetSubPins(), IsConnectableInputDataPin, BindingsGroup.BindingArray, InApplyFunc); GroupIndex++; } } return true; } return false; };
927 Объявляет — auto UpdateName = [this](UOptimusNodePin* InParentPin, FOptimusParameterBinding& InBinding, UOptimusNodePin* InPin) { if (InPin->GetFName() != InBinding.Name) { InBinding.Name = GetSanitizedNewPinName(InParentPin, InBinding.Name); SetPinName(InPin, InBinding.Name); } };
936 Объявляет — auto UpdatePinType = [this](UOptimusNodePin* , FOptimusParameterBinding& InBinding, UOptimusNodePin* InPin) { const FOptimusDataTypeHandle DataType = InBinding.DataType.Resolve(); if (InPin->GetDataType() != DataType) { SetPinDataType(InPin, DataType); } };
945 Объявляет — auto UpdatePinDataDomain = [this](UOptimusNodePin* , FOptimusParameterBinding& InBinding, UOptimusNodePin* InPin) { if (InPin->GetDataDomain() != InBinding.DataDomain) { SetPinDataDomain(InPin, InBinding.DataDomain); } };
953 Объявляет — auto UpdatePin = [&](UOptimusNodePin* InParentPin, FOptimusParameterBinding& InBinding, UOptimusNodePin* InPin) { UpdateName(InParentPin, InBinding, InPin); UpdatePinType(InParentPin, InBinding, InPin); UpdatePinDataDomain(InParentPin, InBinding, InPin); };
960 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(UOptimusNode_CustomComputeKernel, KernelName) && InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusValidatedName, Name))
964   Вызывает GetActionStack()->RunAction<FOptimusNodeAction_RenameNode>(this, FText::FromName(KernelName))
966   Вызывает UpdatePreamble()
968 Иначе
968   Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(UOptimusNode_CustomComputeKernel, SecondaryInputBindingGroups) && InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusValidatedName, Name))
972     Объявляет — int32 Index = 0;
973     Объявляет — bool bUpdatePreamble = false;
974     Перебор — for (UOptimusNodePin* GroupPin: GetPins())
976       Если (IsSecondaryGroupInputPin(GroupPin))
978         Объявляет — FOptimusSecondaryInputBindingsGroup& SecondaryGroup = SecondaryInputBindingGroups[Index++];
979         Если (GroupPin->GetFName() != SecondaryGroup.GroupName)
981           Записывает в SecondaryGroup.GroupName значение GetSanitizedNewPinName(nullptr, SecondaryGroup.GroupName)
982           Вызывает SetPinName(GroupPin, SecondaryGroup.GroupName)
983           Записывает в bUpdatePreamble значение true
988     Если (bUpdatePreamble || UpdateAllBindings(UpdateName))
990       Вызывает UpdatePreamble()
993   Иначе
993     Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusValidatedName, Name))
995       Если (UpdateAllBindings(UpdateName))
997         Вызывает UpdatePreamble()
998         Завершает вызов без значения
1001     Иначе
1001       Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusDataTypeRef, TypeName))
1003         Если (UpdateAllBindings(UpdatePinType))
1005           Вызывает UpdatePreamble()
1006           Завершает вызов без значения
1009       Иначе
1009         Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBinding, DataDomain))
1011           Если (UpdateAllBindings(UpdatePinDataDomain))
1013             Вызывает UpdatePreamble()
1014             Завершает вызов без значения
1017         Иначе
1017           Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBinding, bSupportAtomicIfCompatibleDataType))
1019             Вызывает UpdatePreamble()
1020             Завершает вызов без значения
1022           Иначе
1022             Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBinding, bSupportRead))
1024               Вызывает UpdatePreamble()
1025               Завершает вызов без значения
1027             Иначе
1027               Если ( InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray))
1030                 Если (UpdateAllBindings(UpdatePin))
1032                   Вызывает UpdatePreamble()
1033                   Завершает вызов без значения
```

<a id="sym-57583"></a>

## UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50b02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 878 · function

```
UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50b02( UOptimusNodePin* InParentPin, TArrayView<UOptimusNodePin* const> InPins, TFunction<bool(const UOptimusNodePin*)> InPinFilter, FOptimusParameterBindingArray &InBindings, TFunction<void(UOptimusNodePin*, FOptimusParameterBinding&, UOptimusNodePin*)> InApplyFunc )
```

Лямбда AST · строки 878–891

```
871 Захват лямбды — [this]
879 Объявляет — int32 Index = 0;
880 Перебор — for (UOptimusNodePin* Pin: InPins)
882   Если (InPinFilter(Pin))
884     Объявляет — FOptimusParameterBinding& Binding = InBindings[Index];
886     Вызывает InApplyFunc(InParentPin, Binding, Pin)
888     Операция — Index++
```

<a id="sym-57584"></a>

## UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50c02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 896 · function

```
bool UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50c02( TFunction<void(UOptimusNodePin*, FOptimusParameterBinding&, UOptimusNodePin*)> InApplyFunc )
```

Лямбда AST · строки 896–925

```
893 Захват лямбды — [&]
897 Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsName)
899   Объявляет — UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal();
900   Вызывает UpdatePinsFromBindings(PrimaryGroupPin, PrimaryGroupPin->GetSubPins(), IsConnectableInputDataPin, InputBindingArray, InApplyFunc)
901   Возвращает true
903 Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsName)
905   Вызывает UpdatePinsFromBindings(nullptr, GetPins(), IsConnectableOutputPin, OutputBindingArray, InApplyFunc)
906   Возвращает true
908 Если (InPropertyChangedEvent.GetMemberPropertyName() == ExtraInputBindingGroupsName)
910   Объявляет — int32 GroupIndex = 0;
911   Перебор — for (UOptimusNodePin* GroupPin: GetPins())
913     Если (IsSecondaryGroupInputPin(GroupPin))
915       Объявляет — FOptimusSecondaryInputBindingsGroup& BindingsGroup = SecondaryInputBindingGroups[GroupIndex];
916       Вызывает UpdatePinsFromBindings(GroupPin, GroupPin->GetSubPins(), IsConnectableInputDataPin, BindingsGroup.BindingArray, InApplyFunc)
918       Операция — GroupIndex++
921   Возвращает true
924 Возвращает false
```

<a id="sym-57585"></a>

## UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50d02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 928 · function

```
UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50d02(UOptimusNodePin* InParentPin, FOptimusParameterBinding& InBinding, UOptimusNodePin* InPin)
```

Лямбда AST · строки 928–934

```
927 Захват лямбды — [this]
929 Если (InPin->GetFName() != InBinding.Name)
931   Записывает в InBinding.Name значение GetSanitizedNewPinName(InParentPin, InBinding.Name)
932   Вызывает SetPinName(InPin, InBinding.Name)
```

<a id="sym-57586"></a>

## UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50e02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 937 · function

```
UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50e02(UOptimusNodePin* , FOptimusParameterBinding& InBinding, UOptimusNodePin* InPin)
```

Лямбда AST · строки 937–943

```
936 Захват лямбды — [this]
938 Объявляет — const FOptimusDataTypeHandle DataType = InBinding.DataType.Resolve();
939 Если (InPin->GetDataType() != DataType)
941   Вызывает SetPinDataType(InPin, DataType)
```

<a id="sym-57587"></a>

## UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50f02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 946 · function

```
UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b50f02(UOptimusNodePin* , FOptimusParameterBinding& InBinding, UOptimusNodePin* InPin)
```

Лямбда AST · строки 946–951

```
945 Захват лямбды — [this]
947 Если (InPin->GetDataDomain() != InBinding.DataDomain)
949   Вызывает SetPinDataDomain(InPin, InBinding.DataDomain)
```

<a id="sym-57588"></a>

## UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b51002

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 954 · function

```
UOptimusNode_CustomComputeKernel::PropertyValueChanged::__anon2f3019b51002(UOptimusNodePin* InParentPin, FOptimusParameterBinding& InBinding, UOptimusNodePin* InPin)
```

Лямбда AST · строки 954–958

```
953 Захват лямбды — [&]
955 Вызывает UpdateName(InParentPin, InBinding, InPin)
956 Вызывает UpdatePinType(InParentPin, InBinding, InPin)
957 Вызывает UpdatePinDataDomain(InParentPin, InBinding, InPin)
```

<a id="sym-57589"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemAdded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1039 · function

```
void UOptimusNode_CustomComputeKernel::PropertyArrayItemAdded(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1039–1215

```
1043 Объявляет — auto GetArrayIndex = [Event=InPropertyChangedEvent]( const FString& InArrayName, const auto& InArray ) -> int32 { int32 ArrayIndex = Event.GetArrayIndex(InArrayName); if (ArrayIndex == INDEX_NONE) { ArrayIndex = InArray.Num() - 1; } return ArrayIndex; };
1055 Объявляет — auto AddPinForBinding = [this]( FOptimusParameterBinding& InBinding, FName InName, EOptimusNodePinDirection InDirection, UOptimusNodePin* InBeforePin = nullptr, UOptimusNodePin* InGroupPin = nullptr ) -> void { InBinding.Name = GetSanitizedNewPinName(InGroupPin, InName); InBinding.DataType = FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass()); if (InDirection == EOptimusNodePinDirection::Input) { // Default to parameters for input bindings. InBinding.DataDomain = FOptimusDataDomain(); } else { // Pick a suitable fallback for output pins. if (ExecutionDomain.IsDefined()) { InBinding.DataDomain = FOptimusDataDomain(ExecutionDomain); } else { FName DomainName = NAME_None; if (TArray<FName> ExecutionDomains = GetExecutionDomains(); !ExecutionDomains.IsEmpty()) { DomainName = ExecutionDomains[0]; } else { // FIXME: There should be a generic mechanism to get the most suitable default. DomainName = UOptimusSkeletalMeshComponentSource::Domains::Vertex; } InBinding.DataDomain = FOptimusDataDomain(TArray<FName>({DomainName})); } } AddPin(InBinding.Name, InDirection, InBinding.DataDomain, InBinding.DataType, InBeforePin, InGroupPin); UpdatePreamble(); };
1100 Если (InPropertyChangedEvent.GetMemberPropertyName() == ExtraInputBindingGroupsName)
1102   Если (InPropertyChangedEvent.GetPropertyName() == ExtraInputBindingGroupsName)
1104     Объявляет — const int32 GroupIndex = InPropertyChangedEvent.GetArrayIndex(ExtraInputBindingGroupsName.ToString());
1105     Если (!ensure(GroupIndex != INDEX_NONE))
1107       Завершает вызов без значения
1112     Объявляет — UOptimusNodePin* BeforePin = nullptr;
1113     Если (GroupIndex < (SecondaryInputBindingGroups.Num() - 1))
1116       Записывает в BeforePin значение GetPins()[1 + OutputBindingArray.Num() + GroupIndex]
1119     Объявляет — const FName GroupName = GetSanitizedNewPinName(nullptr, DefaultGroupName);
1121     Вызывает AddGroupingPin(GroupName, EOptimusNodePinDirection::Input, BeforePin)
1123     Записывает в SecondaryInputBindingGroups[GroupIndex].GroupName значение GroupName
1125     Вызывает UpdatePreamble()
1127   Иначе
1127     Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FOptimusParameterBindingArray, InnerArray))
1131       Если (!ensure(!SecondaryInputBindingGroups.IsEmpty()))
1133         Завершает вызов без значения
1136       Объявляет — int32 GroupIndex = 0;
1137       Объявляет — UOptimusNodePin* GroupPin = nullptr;
1138       Перебор — for (UOptimusNodePin *Pin: GetPins())
1140         Если (IsSecondaryGroupInputPin(Pin))
1142           Если (SecondaryInputBindingGroups[GroupIndex].BindingArray.Num() == (Pin->GetSubPins().Num() + 1))
1144             Записывает в GroupPin значение Pin
1145             Выходит из ближайшего цикла или switch — break;
1147           Операция — GroupIndex++
1151       Если (!ensure(GroupPin))
1153         Завершает вызов без значения
1156       Объявляет — const int32 BindingIndex = InPropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray));
1158       Объявляет — FOptimusSecondaryInputBindingsGroup& BindingGroup = SecondaryInputBindingGroups[GroupIndex];
1160       Объявляет — UOptimusNodePin* BeforePin = nullptr;
1161       Если (BindingIndex < (BindingGroup.BindingArray.Num() - 1))
1163         Записывает в BeforePin значение GroupPin->GetSubPins()[BindingIndex]
1166       Вызывает AddPinForBinding(BindingGroup.BindingArray[BindingIndex], "Input", EOptimusNodePinDirection::Input, BeforePin, GroupPin)
1169       Вызывает GroupPin->SetIsExpanded(true)
1172 Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsName)
1174   Объявляет — const int32 BindingIndex = GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray), InputBindingArray);
1176   Объявляет — UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal();
1177   Объявляет — UOptimusNodePin* BeforePin = PrimaryGroupPin->GetSubPins().IsValidIndex(BindingIndex) ? PrimaryGroupPin->GetSubPins()[BindingIndex] : nullptr;
1179   Вызывает AddPinForBinding(InputBindingArray[BindingIndex], "Input", EOptimusNodePinDirection::Input, BeforePin, PrimaryGroupPin)
1181   Если (InputBindingArray.Num() > 0)
1183     Вызывает PrimaryGroupPin->SetIsExpanded(true)
1186 Иначе
1186   Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsName)
1188     Объявляет — const int32 BindingIndex = GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray), OutputBindingArray);
1190     Объявляет — UOptimusNodePin* BeforePin = nullptr;
1192     Объявляет — int32 PinCount = BindingIndex;
1193     Перебор — for (UOptimusNodePin *Pin: GetPins())
1196       Если (IsSecondaryGroupInputPin(Pin))
1198         Записывает в BeforePin значение Pin
1199         Выходит из ближайшего цикла или switch — break;
1203       Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
1205         Если (PinCount-- == 0)
1207           Записывает в BeforePin значение Pin
1208           Выходит из ближайшего цикла или switch — break;
1213     Вызывает AddPinForBinding(OutputBindingArray[BindingIndex], "Output", EOptimusNodePinDirection::Output, BeforePin)
```

<a id="sym-57590"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemAdded::__anon2f3019b51102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1047 · function

```
int32 UOptimusNode_CustomComputeKernel::PropertyArrayItemAdded::__anon2f3019b51102( const FString& InArrayName, const auto& InArray )
```

Лямбда AST · строки 1047–1054

```
1043 Захват лямбды — [Event=InPropertyChangedEvent]
1048 Объявляет — int32 ArrayIndex = Event.GetArrayIndex(InArrayName);
1049 Если (ArrayIndex == INDEX_NONE)
1051   Записывает в ArrayIndex значение InArray.Num() - 1
1053 Возвращает ArrayIndex
```

<a id="sym-57591"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemAdded::__anon2f3019b51202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1062 · function

```
void UOptimusNode_CustomComputeKernel::PropertyArrayItemAdded::__anon2f3019b51202( FOptimusParameterBinding& InBinding, FName InName, EOptimusNodePinDirection InDirection, UOptimusNodePin* InBeforePin = nullptr, UOptimusNodePin* InGroupPin = nullptr )
```

Лямбда AST · строки 1062–1097

```
1055 Захват лямбды — [this]
1063 Записывает в InBinding.Name значение GetSanitizedNewPinName(InGroupPin, InName)
1064 Записывает в InBinding.DataType значение FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass())
1065 Если (InDirection == EOptimusNodePinDirection::Input)
1068   Записывает в InBinding.DataDomain значение FOptimusDataDomain()
1070 Иначе
1073   Если (ExecutionDomain.IsDefined())
1075     Записывает в InBinding.DataDomain значение FOptimusDataDomain(ExecutionDomain)
1077   Иначе
1079     Объявляет — FName DomainName = NAME_None;
1080     Если (TArray<FName> ExecutionDomains = GetExecutionDomains(); !ExecutionDomains.IsEmpty())
1082       Записывает в DomainName значение ExecutionDomains[0]
1084     Иначе
1087       Записывает в DomainName значение UOptimusSkeletalMeshComponentSource::Domains::Vertex
1090     Записывает в InBinding.DataDomain значение FOptimusDataDomain(TArray<FName>({DomainName}))
1094 Вызывает AddPin(InBinding.Name, InDirection, InBinding.DataDomain, InBinding.DataType, InBeforePin, InGroupPin)
1096 Вызывает UpdatePreamble()
```

<a id="sym-57592"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1218 · function

```
void UOptimusNode_CustomComputeKernel::PropertyArrayItemRemoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1218–1347

```
1220 Объявляет — auto RemoveTopLevelPinByIndex = [this, Event=InPropertyChangedEvent](EOptimusNodePinDirection InPinDirection) { int32 PinIndex = Event.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray)); if (!ensure(PinIndex != INDEX_NONE)) { return; } for (UOptimusNodePin *Pin: GetPins()) { if (Pin->GetDirection() == InPinDirection && !Pin->IsGroupingPin()) { if (PinIndex-- == 0) { RemovePin(Pin); UpdatePreamble(); return; } } } };
1242 Если (InPropertyChangedEvent.GetMemberPropertyName() == ExtraInputBindingGroupsName)
1244   Если (InPropertyChangedEvent.GetPropertyName() == ExtraInputBindingGroupsName)
1246     Объявляет — int32 GroupIndex = InPropertyChangedEvent.GetArrayIndex(ExtraInputBindingGroupsName.ToString());
1247     Если (!ensure(GroupIndex != INDEX_NONE))
1249       Завершает вызов без значения
1252     Перебор — for (UOptimusNodePin *Pin: GetPins())
1254       Если (IsSecondaryGroupInputPin(Pin))
1256         Если (GroupIndex-- == 0)
1258           Вызывает RemovePin(Pin)
1259           Вызывает UpdatePreamble()
1260           Завершает вызов без значения
1265   Иначе
1265     Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FOptimusParameterBindingArray, InnerArray))
1269       Если (!ensure(!SecondaryInputBindingGroups.IsEmpty()))
1271         Завершает вызов без значения
1274       Объявляет — int32 GroupIndex = 0;
1275       Объявляет — UOptimusNodePin* GroupPin = nullptr;
1276       Перебор — for (UOptimusNodePin *Pin: GetPins())
1278         Если (IsSecondaryGroupInputPin(Pin))
1280           Если (SecondaryInputBindingGroups[GroupIndex].BindingArray.Num() == (Pin->GetSubPins().Num() - 1))
1282             Записывает в GroupPin значение Pin
1283             Выходит из ближайшего цикла или switch — break;
1285           Операция — GroupIndex++
1289       Если (!ensure(GroupPin))
1291         Завершает вызов без значения
1294       Если (SecondaryInputBindingGroups[GroupIndex].BindingArray.IsEmpty())
1297         Вызывает GroupPin->SetIsExpanded(false)
1300       Объявляет — const int32 BindingIndex = InPropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray));
1301       Если (ensure(GroupPin->GetSubPins().IsValidIndex(BindingIndex)))
1303         Вызывает RemovePin(GroupPin->GetSubPins()[BindingIndex])
1304         Вызывает UpdatePreamble()
1308 Иначе
1308   Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsName)
1310     Объявляет — UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal();
1312     Объявляет — int32 BindingIndex = InPropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray));
1314     Если (ensure(PrimaryGroupPin->GetSubPins().IsValidIndex(BindingIndex)))
1316       Вызывает RemovePin(PrimaryGroupPin->GetSubPins()[BindingIndex])
1317       Вызывает UpdatePreamble()
1320     Если (InputBindingArray.IsEmpty())
1322       Вызывает PrimaryGroupPin->SetIsExpanded(false)
1326   Иначе
1326     Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsName)
1328       Объявляет — int32 PinIndex = InPropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray));
1329       Если (!ensure(PinIndex != INDEX_NONE))
1331         Завершает вызов без значения
1334       Перебор — for (UOptimusNodePin *Pin: GetPins())
1336         Если (IsConnectableOutputPin(Pin))
1338           Если (PinIndex-- == 0)
1340             Вызывает RemovePin(Pin)
1341             Вызывает UpdatePreamble()
1342             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-57593"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemRemoved::__anon2f3019b51302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1221 · function

```
UOptimusNode_CustomComputeKernel::PropertyArrayItemRemoved::__anon2f3019b51302(EOptimusNodePinDirection InPinDirection)
```

Лямбда AST · строки 1221–1240

```
1220 Захват лямбды — [this, Event=InPropertyChangedEvent]
1222 Объявляет — int32 PinIndex = Event.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray));
1223 Если (!ensure(PinIndex != INDEX_NONE))
1225   Завершает вызов без значения
1228 Перебор — for (UOptimusNodePin *Pin: GetPins())
1230   Если (Pin->GetDirection() == InPinDirection && !Pin->IsGroupingPin())
1232     Если (PinIndex-- == 0)
1234       Вызывает RemovePin(Pin)
1235       Вызывает UpdatePreamble()
1236       Завершает вызов без значения
```

<a id="sym-57594"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayCleared

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1349 · function

```
void UOptimusNode_CustomComputeKernel::PropertyArrayCleared(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1349–1426

```
1353 Объявляет — auto RemoveAllPinsByPredicate = [this]( TArrayView<UOptimusNodePin* const> InPins, TFunction<bool(const UOptimusNodePin*)> InPredicate) { // Make a copy of the pins, since we're removing from the array represented by the view. for (UOptimusNodePin* Pin: TArray<UOptimusNodePin*>(InPins)) { if (InPredicate(Pin)) { RemovePin(Pin); } } UpdatePreamble(); };
1368 Если (InPropertyChangedEvent.GetMemberPropertyName() == ExtraInputBindingGroupsName)
1370   Если (InPropertyChangedEvent.GetPropertyName() == ExtraInputBindingGroupsName)
1372     Вызывает RemoveAllPinsByPredicate(GetPins(), IsSecondaryGroupInputPin)
1373     Вызывает UpdatePreamble()
1375   Иначе
1375     Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FOptimusParameterBindingArray, InnerArray))
1379       Если (!ensure(!SecondaryInputBindingGroups.IsEmpty()))
1381         Завершает вызов без значения
1384       Объявляет — int32 GroupIndex = 0;
1385       Объявляет — UOptimusNodePin* GroupPin = nullptr;
1386       Перебор — for (UOptimusNodePin *Pin: GetPins())
1388         Если (IsSecondaryGroupInputPin(Pin))
1391           Если (SecondaryInputBindingGroups[GroupIndex].BindingArray.IsEmpty() && !Pin->GetSubPins().IsEmpty())
1393             Записывает в GroupPin значение Pin
1394             Выходит из ближайшего цикла или switch — break;
1396           Операция — GroupIndex++
1400       Если (!ensure(GroupPin))
1402         Завершает вызов без значения
1406       Вызывает GroupPin->SetIsExpanded(false)
1408       Вызывает RemoveAllPinsByPredicate(GroupPin->GetSubPins(), IsConnectableInputDataPin)
1409       Вызывает UpdatePreamble()
1412 Иначе
1412   Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsName)
1414     Объявляет — UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal();
1415     Вызывает RemoveAllPinsByPredicate(PrimaryGroupPin->GetSubPins(), IsConnectableInputDataPin)
1417     Вызывает PrimaryGroupPin->SetIsExpanded(false)
1419     Вызывает UpdatePreamble()
1421   Иначе
1421     Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsName)
1423       Вызывает RemoveAllPinsByPredicate(GetPins(), IsConnectableOutputPin)
1424       Вызывает UpdatePreamble()
```

<a id="sym-57595"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayCleared::__anon2f3019b51402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1356 · function

```
UOptimusNode_CustomComputeKernel::PropertyArrayCleared::__anon2f3019b51402( TArrayView<UOptimusNodePin* const> InPins, TFunction<bool(const UOptimusNodePin*)> InPredicate)
```

Лямбда AST · строки 1356–1366

```
1353 Захват лямбды — [this]
1358 Перебор — for (UOptimusNodePin* Pin: TArray<UOptimusNodePin*>(InPins))
1360   Если (InPredicate(Pin))
1362     Вызывает RemovePin(Pin)
1365 Вызывает UpdatePreamble()
```

<a id="sym-57596"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1428 · function

```
void UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1428–1559

```
1432 Объявляет — auto FindMovedBindingAndMoveMatchingPin = [this]( TArrayView<UOptimusNodePin* const> InPins, const TArray<FName>& BindingNameArray, TFunction<bool(const UOptimusNodePin *)> InPinPredicate ) { TArray<FName> PinNames; for (const UOptimusNodePin* Pin: InPins) { if (InPinPredicate(Pin)) { PinNames.Add(Pin->GetFName()); } } FName PinName = NAME_None; FName NextPinName = NAME_None; if (Optimus::FindMovedItemInNameArray(PinNames, BindingNameArray, PinName, NextPinName)) { UOptimusNodePin* MovedPin = *InPins.FindByPredicate([PinName](const UOptimusNodePin* InPin) { return InPin->GetFName() == PinName; }); UOptimusNodePin* NextPin = nullptr; if (!NextPinName.IsNone()) { NextPin = *InPins.FindByPredicate([NextPinName](const UOptimusNodePin* InPin) { return InPin->GetFName() == NextPinName; }); } MovePin(MovedPin, NextPin); } };
1473 Объявляет — auto MakeBindingNameArray = [](const FOptimusParameterBindingArray& InBindings) -> TArray<FName> { TArray<FName> Result; for (const FOptimusParameterBinding& Binding: InBindings) { Result.Add(Binding.Name); } return Result; };
1483 Если (InPropertyChangedEvent.GetMemberPropertyName() == ExtraInputBindingGroupsName)
1485   Если (InPropertyChangedEvent.GetPropertyName() == ExtraInputBindingGroupsName)
1487     Объявляет — TArray<FName> GroupNames;
1488     Перебор — for (const FOptimusSecondaryInputBindingsGroup& BindingsGroup: SecondaryInputBindingGroups)
1490       Вызывает GroupNames.Add(BindingsGroup.GroupName)
1493     Вызывает FindMovedBindingAndMoveMatchingPin(GetPins(), GroupNames, IsSecondaryGroupInputPin)
1494     Вызывает UpdatePreamble()
1497   Иначе
1497     Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FOptimusParameterBindingArray, InnerArray))
1501       Если (!ensure(!SecondaryInputBindingGroups.IsEmpty()))
1503         Завершает вызов без значения
1506       Объявляет — auto PinsAndBindingsDiffer = [](const FOptimusParameterBindingArray& InBindings, TArrayView<UOptimusNodePin* const> InPins) { if (ensure(InBindings.Num() == InPins.Num())) { for (int32 Index = 0; Index < InBindings.Num(); Index++) { if (InBindings[Index].Name != InPins[Index]->GetFName()) { return true; } } } return false; };
1521       Объявляет — int32 GroupIndex = 0;
1522       Объявляет — UOptimusNodePin* GroupPin = nullptr;
1523       Перебор — for (UOptimusNodePin *Pin: GetPins())
1525         Если (IsSecondaryGroupInputPin(Pin))
1528           Если (PinsAndBindingsDiffer(SecondaryInputBindingGroups[GroupIndex].BindingArray, Pin->GetSubPins()))
1530             Записывает в GroupPin значение Pin
1531             Выходит из ближайшего цикла или switch — break;
1533           Операция — GroupIndex++
1537       Если (!ensure(GroupPin))
1539         Завершает вызов без значения
1542       Вызывает FindMovedBindingAndMoveMatchingPin( GroupPin->GetSubPins(), MakeBindingNameArray(SecondaryInputBindingGroups[GroupIndex].BindingArray), IsConnectableInputDataPin)
1545       Вызывает UpdatePreamble()
1548 Иначе
1548   Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsName)
1550     Объявляет — UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal();
1551     Вызывает FindMovedBindingAndMoveMatchingPin(PrimaryGroupPin->GetSubPins(), MakeBindingNameArray(InputBindingArray), IsConnectableInputDataPin)
1552     Вызывает UpdatePreamble()
1554   Иначе
1554     Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsName)
1556       Вызывает FindMovedBindingAndMoveMatchingPin(GetPins(), MakeBindingNameArray(OutputBindingArray), IsConnectableOutputPin)
1557       Вызывает UpdatePreamble()
```

<a id="sym-57597"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1437 · function

```
UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51502( TArrayView<UOptimusNodePin* const> InPins, const TArray<FName>& BindingNameArray, TFunction<bool(const UOptimusNodePin *)> InPinPredicate )
```

Лямбда AST · строки 1437–1471

```
1432 Захват лямбды — [this]
1438 Объявляет — TArray<FName> PinNames;
1440 Перебор — for (const UOptimusNodePin* Pin: InPins)
1442   Если (InPinPredicate(Pin))
1444     Вызывает PinNames.Add(Pin->GetFName())
1450 Объявляет — FName PinName = NAME_None;
1451 Объявляет — FName NextPinName = NAME_None;
1453 Если (Optimus::FindMovedItemInNameArray(PinNames, BindingNameArray, PinName, NextPinName))
1455   Объявляет — UOptimusNodePin* MovedPin = *InPins.FindByPredicate([PinName](const UOptimusNodePin* InPin) { return InPin->GetFName() == PinName; });
1460   Объявляет — UOptimusNodePin* NextPin = nullptr;
1461   Если (!NextPinName.IsNone())
1463     Записывает в NextPin значение *InPins.FindByPredicate([NextPinName](const UOptimusNodePin* InPin) { return InPin->GetFName() == NextPinName; })
1469   Вызывает MovePin(MovedPin, NextPin)
```

<a id="sym-57598"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51502::__anon2f3019b51602

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1456 · function

```
UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51502::__anon2f3019b51602(const UOptimusNodePin* InPin)
```

Лямбда AST · строки 1456–1458

```
1455 Захват лямбды — [PinName]
1457 Возвращает InPin->GetFName() == PinName
```

<a id="sym-57599"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51502::__anon2f3019b51702

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1464 · function

```
UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51502::__anon2f3019b51702(const UOptimusNodePin* InPin)
```

Лямбда AST · строки 1464–1466

```
1463 Захват лямбды — [NextPinName]
1465 Возвращает InPin->GetFName() == NextPinName
```

<a id="sym-57600"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51802

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1474 · function

```
TArray<FName> UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51802(const FOptimusParameterBindingArray& InBindings)
```

Лямбда AST · строки 1474–1481

```
1473 Захват лямбды — []
1475 Объявляет — TArray<FName> Result;
1476 Перебор — for (const FOptimusParameterBinding& Binding: InBindings)
1478   Вызывает Result.Add(Binding.Name)
1480 Возвращает Result
```

<a id="sym-57601"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51902

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1507 · function

```
UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved::__anon2f3019b51902(const FOptimusParameterBindingArray& InBindings, TArrayView<UOptimusNodePin* const> InPins)
```

Лямбда AST · строки 1507–1519

```
1506 Захват лямбды — []
1508 Если (ensure(InBindings.Num() == InPins.Num()))
1510   Цикл — for (int32 Index = 0; Index < InBindings.Num(); Index++)
1512     Если (InBindings[Index].Name != InPins[Index]->GetFName())
1514       Возвращает true
1518 Возвращает false
```

<a id="sym-57602"></a>

## UOptimusNode_CustomComputeKernel::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1564 · function

```
void UOptimusNode_CustomComputeKernel::ConstructNode()
```

AST · строки 1564–1592

```
1566 Вызывает SetDisplayName(FText::FromName(KernelName))
1571 Объявляет — UOptimusNodePin* PrimaryGroupPin = AddGroupingPinDirect(PrimaryGroupPinName, EOptimusNodePinDirection::Input);
1573 Перебор — for (const FOptimusParameterBinding& Binding: InputBindingArray)
1575   Вызывает AddPinDirect(Binding.Name, EOptimusNodePinDirection::Input, Binding.DataDomain, Binding.DataType, nullptr, PrimaryGroupPin)
1577 Перебор — for (const FOptimusParameterBinding& Binding: OutputBindingArray)
1579   Вызывает AddPinDirect(Binding.Name, EOptimusNodePinDirection::Output, Binding.DataDomain, Binding.DataType)
1583 Перебор — for (const FOptimusSecondaryInputBindingsGroup& InputGroup: SecondaryInputBindingGroups)
1585   Объявляет — UOptimusNodePin* GroupPin = AddGroupingPinDirect(InputGroup.GroupName, EOptimusNodePinDirection::Input);
1587   Перебор — for (const FOptimusParameterBinding& Binding: InputGroup.BindingArray)
1589     Вызывает AddPinDirect(Binding.Name, EOptimusNodePinDirection::Input, Binding.DataDomain, Binding.DataType, nullptr, GroupPin)
```

<a id="sym-57603"></a>

## UOptimusNode_CustomComputeKernel::ValidateConnection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1595 · function

```
bool UOptimusNode_CustomComputeKernel::ValidateConnection(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason) const
```

AST · строки 1595–1618

```
1601 Если (InThisNodesPin.GetDirection() == EOptimusNodePinDirection::Input)
1604   Если (InThisNodesPin.GetRootPin()->GetFName() != PrimaryGroupPinName)
1606     Если (!DoesSourceSupportUnifiedDispatch(InOtherNodesPin))
1608       Если (OutReason)
1610         Записывает в *OutReason значение TEXT("Can't link due to data interface not supporting unified dispatch, consider insert kernel inbetween")
1612       Возвращает false
1617 Возвращает true
```

<a id="sym-57604"></a>

## UOptimusNode_CustomComputeKernel::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1620 · function

```
TOptional<FText> UOptimusNode_CustomComputeKernel::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 1620–1627

```
1622 Если (TOptional<FText> Result = Super::ValidateForCompile(InContext); Result.IsSet())
1624   Возвращает Result
1626 Возвращает {}
```

<a id="sym-57605"></a>

## UOptimusNode_CustomComputeKernel::UpdatePreamble

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1630 · function

```
void UOptimusNode_CustomComputeKernel::UpdatePreamble()
```

AST · строки 1630–1772

```
1632 Объявляет — TSet<FString> StructsSeen;
1633 Объявляет — TArray<FString> Structs;
1635 Объявляет — auto CollectStructs = [&StructsSeen, &Structs](const auto& BindingArray) { for (const FOptimusParameterBinding &Binding: BindingArray) { if (Binding.DataType.IsValid() && Binding.DataType->ShaderValueType.IsValid()) { const FShaderValueType& ValueType = *Binding.DataType->ShaderValueType; if (ValueType.Type == EShaderFundamentalType::Struct) { TArray<FShaderValueTypeHandle> StructTypes = Binding.DataType->ShaderValueType->GetMemberStructTypes(); StructTypes.Add(Binding.DataType->ShaderValueType); TMap<FName, FName> FriendlyNameMap; for (const FShaderValueTypeHandle& TypeHandle : StructTypes ) { FOptimusDataTypeHandle DataTypeHandle = FOptimusDataTypeRegistry::Get().FindType(TypeHandle->Name); if (UUserDefinedStruct* Struct = Cast<UUserDefinedStruct>(DataTypeHandle->TypeObject)) { FriendlyNameMap.Add(TypeHandle->Name) = Optimus::GetTypeName(Struct, false); } } for (const FShaderValueTypeHandle& TypeHandle : StructTypes ) { const FString StructName = TypeHandle->ToString(); if (!StructsSeen.Contains(StructName)) { Structs.Add(TypeHandle->GetTypeDeclaration(FriendlyNameMap, true) + TEXT(";\n\n")); StructsSeen.Add(StructName); } } } } } };
1671 Вызывает CollectStructs(InputBindingArray)
1672 Вызывает CollectStructs(OutputBindingArray)
1673 Перебор — for (const FOptimusSecondaryInputBindingsGroup& InputGroup: SecondaryInputBindingGroups)
1675   Вызывает CollectStructs(InputGroup.BindingArray)
1678 Объявляет — TArray<FString> Declarations;
1681 Объявляет — auto ContextsPredicate = [](const FOptimusParameterBinding& A, const FOptimusParameterBinding &B) { for (int32 Index = 0; Index < FMath::Min(A.DataDomain.DimensionNames.Num(), B.DataDomain.DimensionNames.Num()); Index++) { if (A.DataDomain.DimensionNames[Index] != B.DataDomain.DimensionNames[Index]) { return FNameLexicalLess()(A.DataDomain.DimensionNames[Index], B.DataDomain.DimensionNames[Index]); } } return false; };
1693 Объявляет — TSet<TArray<FName>> SeenDataDomains;
1695 Объявляет — auto AddCountFunctionIfNeeded = [&Declarations, &SeenDataDomains](const TArray<FName>& InContextNames) { if (!InContextNames.IsEmpty() && !SeenDataDomains.Contains(InContextNames)) { FString CountNameInfix; for (FName ContextName: InContextNames) { CountNameInfix.Append(ContextName.ToString()); } Declarations.Add(FString::Printf(TEXT("uint Num%s();"), *CountNameInfix)); SeenDataDomains.Add(InContextNames); } };
1710 Объявляет — auto AddInputBindings = [&](const TArray<FOptimusParameterBinding>& InBindings) { for (const FOptimusParameterBinding& Binding: InBindings) { AddCountFunctionIfNeeded(Binding.DataDomain.DimensionNames); if (Binding.DataType.IsValid() && Binding.DataType->ShaderValueType.IsValid()) { Declarations.Add(GetDeclarationForBinding(Binding, true)); } else { Declarations.Add(FString::Printf(TEXT("// Error: Binding \"%s\" is not supported"), *Binding.Name.ToString()) ); } } };
1727 Объявляет — TArray<FOptimusParameterBinding> Bindings = InputBindingArray.InnerArray;
1728 Вызывает Bindings.StableSort(ContextsPredicate)
1729 Вызывает AddInputBindings(Bindings)
1731 Записывает в Bindings значение OutputBindingArray.InnerArray
1732 Вызывает Bindings.StableSort(ContextsPredicate)
1733 Перебор — for (const FOptimusParameterBinding& Binding: Bindings)
1735   Вызывает AddCountFunctionIfNeeded(Binding.DataDomain.DimensionNames)
1737   Объявляет — TArray<FString> Indexes;
1738   Перебор — for (FString IndexName: GetIndexNamesFromDataDomainLevels(Binding.DataDomain.DimensionNames))
1740     Вызывает Indexes.Add(FString::Printf(TEXT("uint %s"), *IndexName))
1743   Вызывает Declarations.Add(GetDeclarationForBinding(Binding, false))
1746 Перебор — for (const FOptimusSecondaryInputBindingsGroup& InputGroup: SecondaryInputBindingGroups)
1748   Записывает в Bindings значение InputGroup.BindingArray.InnerArray
1749   Если (!Bindings.IsEmpty())
1751     Вызывает Bindings.Sort(ContextsPredicate)
1752     Вызывает Declarations.Add(FString::Printf(TEXT("namespace %s {"), *InputGroup.GroupName.ToString()))
1753     Вызывает AddInputBindings(Bindings)
1754     Вызывает Declarations.Add("}")
1758 Вызывает ShaderSource.Declarations.Reset()
1759 Если (!Structs.IsEmpty())
1761   Обновляет ShaderSource.Declarations операцией += с TEXT("// Type declarations\n")
1762   Обновляет ShaderSource.Declarations операцией += с FString::Join(Structs, TEXT("\n")) + TEXT("\n")
1764 Если (!Declarations.IsEmpty())
1766   Обновляет ShaderSource.Declarations операцией += с TEXT("// Parameters and resource read/write functions\n")
1767   Обновляет ShaderSource.Declarations операцией += с FString::Join(Declarations, TEXT("\n"))
1769 Обновляет ShaderSource.Declarations операцией += с "\n// Resource Indexing\n"
1770 Обновляет ShaderSource.Declarations операцией += с "uint Index;	// From SV_DispatchThreadID.x\n"
1771 Обновляет ShaderSource.Declarations операцией += с "uint3 ReadNumThreads();\n"
```

<a id="sym-57606"></a>

## UOptimusNode_CustomComputeKernel::UpdatePreamble::__anon2f3019b51a02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1636 · function

```
UOptimusNode_CustomComputeKernel::UpdatePreamble::__anon2f3019b51a02(const auto& BindingArray)
```

Лямбда AST · строки 1636–1669

```
1635 Захват лямбды — [&StructsSeen, &Structs]
1637 Перебор — for (const FOptimusParameterBinding &Binding: BindingArray)
1639   Если (Binding.DataType.IsValid() && Binding.DataType->ShaderValueType.IsValid())
1641     Объявляет — const FShaderValueType& ValueType = *Binding.DataType->ShaderValueType;
1642     Если (ValueType.Type == EShaderFundamentalType::Struct)
1644       Объявляет — TArray<FShaderValueTypeHandle> StructTypes = Binding.DataType->ShaderValueType->GetMemberStructTypes();
1645       Вызывает StructTypes.Add(Binding.DataType->ShaderValueType)
1647       Объявляет — TMap<FName, FName> FriendlyNameMap;
1648       Перебор — for (const FShaderValueTypeHandle& TypeHandle : StructTypes )
1650         Объявляет — FOptimusDataTypeHandle DataTypeHandle = FOptimusDataTypeRegistry::Get().FindType(TypeHandle->Name);
1651         Если (UUserDefinedStruct* Struct = Cast<UUserDefinedStruct>(DataTypeHandle->TypeObject))
1653           Записывает в FriendlyNameMap.Add(TypeHandle->Name) значение Optimus::GetTypeName(Struct, false)
1657       Перебор — for (const FShaderValueTypeHandle& TypeHandle : StructTypes )
1659         Объявляет — const FString StructName = TypeHandle->ToString();
1660         Если (!StructsSeen.Contains(StructName))
1662           Вызывает Structs.Add(TypeHandle->GetTypeDeclaration(FriendlyNameMap, true) + TEXT(";\n\n"))
1663           Вызывает StructsSeen.Add(StructName)
```

<a id="sym-57607"></a>

## UOptimusNode_CustomComputeKernel::UpdatePreamble::__anon2f3019b51b02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1682 · function

```
UOptimusNode_CustomComputeKernel::UpdatePreamble::__anon2f3019b51b02(const FOptimusParameterBinding& A, const FOptimusParameterBinding &B)
```

Лямбда AST · строки 1682–1691

```
1681 Захват лямбды — []
1683 Цикл — for (int32 Index = 0; Index < FMath::Min(A.DataDomain.DimensionNames.Num(), B.DataDomain.DimensionNames.Num()); Index++)
1685   Если (A.DataDomain.DimensionNames[Index] != B.DataDomain.DimensionNames[Index])
1687     Возвращает FNameLexicalLess()(A.DataDomain.DimensionNames[Index], B.DataDomain.DimensionNames[Index])
1690 Возвращает false
```

<a id="sym-57608"></a>

## UOptimusNode_CustomComputeKernel::UpdatePreamble::__anon2f3019b51c02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1696 · function

```
UOptimusNode_CustomComputeKernel::UpdatePreamble::__anon2f3019b51c02(const TArray<FName>& InContextNames)
```

Лямбда AST · строки 1696–1708

```
1695 Захват лямбды — [&Declarations, &SeenDataDomains]
1697 Если (!InContextNames.IsEmpty() && !SeenDataDomains.Contains(InContextNames))
1699   Объявляет — FString CountNameInfix;
1701   Перебор — for (FName ContextName: InContextNames)
1703     Вызывает CountNameInfix.Append(ContextName.ToString())
1705   Вызывает Declarations.Add(FString::Printf(TEXT("uint Num%s();"), *CountNameInfix))
1706   Вызывает SeenDataDomains.Add(InContextNames)
```

<a id="sym-57609"></a>

## UOptimusNode_CustomComputeKernel::UpdatePreamble::__anon2f3019b51d02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1711 · function

```
UOptimusNode_CustomComputeKernel::UpdatePreamble::__anon2f3019b51d02(const TArray<FOptimusParameterBinding>& InBindings)
```

Лямбда AST · строки 1711–1725

```
1710 Захват лямбды — [&]
1712 Перебор — for (const FOptimusParameterBinding& Binding: InBindings)
1714   Вызывает AddCountFunctionIfNeeded(Binding.DataDomain.DimensionNames)
1716   Если (Binding.DataType.IsValid() && Binding.DataType->ShaderValueType.IsValid())
1718     Вызывает Declarations.Add(GetDeclarationForBinding(Binding, true))
1720   Иначе
1722     Вызывает Declarations.Add(FString::Printf(TEXT("// Error: Binding \"%s\" is not supported"), *Binding.Name.ToString()) )
```

<a id="sym-57610"></a>

## UOptimusNode_CustomComputeKernel::GetPrimaryGroupPin_Internal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1774 · function

```
UOptimusNodePin * UOptimusNode_CustomComputeKernel::GetPrimaryGroupPin_Internal() const
```

AST · строки 1774–1778

```
1777 Возвращает GetPins()[0]
```

<a id="sym-57611"></a>

## UOptimusNode_CustomComputeKernel::PostLoadExtractExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1781 · function

```
void UOptimusNode_CustomComputeKernel::PostLoadExtractExecutionDomain()
```

AST · строки 1781–1805

```
1783 Записывает в ExecutionDomain значение {}
1785 Объявляет — FOptimusDataTypeHandle IntVector3Type = FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FIntVector3>::Get());
1787 Перебор — for (UOptimusNodePin* Pin: GetPins())
1789   Если (Pin->GetDirection() == EOptimusNodePinDirection::Input && Pin->GetDataType() == IntVector3Type)
1791     Объявляет — TArray<FOptimusRoutedNodePin> ConnectedPins = Pin->GetConnectedPinsWithRouting();
1792     Если (ConnectedPins.Num() == 1)
1794       Если (const UOptimusNode_DataInterface* DataInterfaceNode = Cast<UOptimusNode_DataInterface>(ConnectedPins[0].NodePin->GetOwningNode()))
1796         Если (const IOptimusDeprecatedExecutionDataInterface* ExecDataInterface = Cast<IOptimusDeprecatedExecutionDataInterface>(DataInterfaceNode->GetDataInterface(GetTransientPackage())))
1798           Объявляет — FName Domain = ExecDataInterface->GetSelectedExecutionDomainName();
1799           Записывает в ExecutionDomain значение {Domain}
```

<a id="sym-57612"></a>

## UOptimusNode_CustomComputeKernel::PostLoadAddMissingPrimaryGroupPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1807 · function

```
void UOptimusNode_CustomComputeKernel::PostLoadAddMissingPrimaryGroupPin()
```

AST · строки 1807–1840

```
1810 Объявляет — TArray<UOptimusNodePin*> PrimaryGroupInputPins;
1811 Объявляет — UOptimusNodePin* BeforePin = nullptr;
1813 Перебор — for (UOptimusNodePin* Pin: GetPins())
1815   Если (IsConnectableInputDataPin(Pin))
1817     Вызывает PrimaryGroupInputPins.Add(Pin)
1819   Иначе
1819     Если (BeforePin == nullptr)
1821       Записывает в BeforePin значение Pin
1825 Объявляет — UOptimusNodePin* PrimaryGroupPin = AddGroupingPinDirect(PrimaryGroupPinName, EOptimusNodePinDirection::Input, BeforePin);
1827 Перебор — for (UOptimusNodePin* InputPin : PrimaryGroupInputPins)
1829   Вызывает MovePinToGroupPinDirect(InputPin, PrimaryGroupPin)
1833 Если (!ensure(GetPins()[0] == PrimaryGroupPin))
1835   Вызывает MovePinDirect(PrimaryGroupPin, GetPins()[0])
1838 Вызывает PrimaryGroupPin->SetIsExpanded(PrimaryGroupPin->GetSubPins().Num() > 0)
```

<a id="sym-57613"></a>

## UOptimusNode_CustomComputeKernel::PostLoadExtractAtomicModeFromConnectedResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1842 · function

```
void UOptimusNode_CustomComputeKernel::PostLoadExtractAtomicModeFromConnectedResource()
```

AST · строки 1842–1911

```
1844 Объявляет — FOptimusDataTypeHandle IntType = FOptimusDataTypeRegistry::Get().FindType(*FIntProperty::StaticClass());
1846 Объявляет — TArray<TPair<UOptimusNodePin*, EOptimusBufferWriteType>> PinsToProcess;
1848 Перебор — for (UOptimusNodePin* Pin: GetPins())
1850   Если (Pin->GetDirection() == EOptimusNodePinDirection::Output && Pin->GetDataType() == IntType)
1852     Объявляет — TArray<FOptimusRoutedNodePin> ConnectedPins = Pin->GetConnectedPinsWithRouting();
1854     Перебор — for (const FOptimusRoutedNodePin& ConnectedPin : ConnectedPins)
1856       Если (const UOptimusNode_ResourceAccessorBase* ResourceNode = Cast<UOptimusNode_ResourceAccessorBase>(ConnectedPin.NodePin->GetOwningNode()))
1858         Если (ResourceNode->GetDeprecatedBufferWriteType() != EOptimusBufferWriteType::Write)
1860           Если (FOptimusParameterBinding* Binding = OutputBindingArray.FindByPredicate([Pin](const FOptimusParameterBinding& InBinding) { return InBinding.Name == Pin->GetFName(); }))
1865             Записывает в Binding->bSupportAtomicIfCompatibleDataType значение true
1869             Если (ConnectedPins.Num() == 1)
1871               Вызывает PinsToProcess.Add({Pin, ResourceNode->GetDeprecatedBufferWriteType()})
1880 Если (!PinsToProcess.IsEmpty())
1882   Объявляет — TArray<FString> Statements;
1883   Вызывает ShaderSource.ShaderText.ParseIntoArray(Statements, TEXT(";"))
1885   Объявляет — bool bModified = false;
1886   Перебор — for (FString& Statement : Statements)
1888     Перебор — for (const TPair<UOptimusNodePin*, EOptimusBufferWriteType> PinInfo : PinsToProcess)
1891       Объявляет — FString OldName = FString::Printf(TEXT("Write%s"), *(PinInfo.Key->GetName()));
1891       Операция — ;
1893       Объявляет — FString NewName = GetAtomicWriteFunctionName(PinInfo.Value, PinInfo.Key->GetName());
1895       Объявляет — int32 NumReplaced = Statement.ReplaceInline(*OldName, *NewName, ESearchCase::CaseSensitive );
1896       Если (NumReplaced > 0)
1899         Записывает в bModified значение true
1900         Выходит из ближайшего цикла или switch — break;
1905   Если (bModified)
1907     Записывает в ShaderSource.ShaderText значение FString::Join(Statements, TEXT(";"))
1908     Вызывает UpdatePreamble()
```

<a id="sym-57614"></a>

## UOptimusNode_CustomComputeKernel::PostLoadExtractAtomicModeFromConnectedResource::__anon2f3019b51e02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1861 · function

```
UOptimusNode_CustomComputeKernel::PostLoadExtractAtomicModeFromConnectedResource::__anon2f3019b51e02(const FOptimusParameterBinding& InBinding)
```

Лямбда AST · строки 1861–1863

```
1860 Захват лямбды — [Pin]
1862 Возвращает InBinding.Name == Pin->GetFName()
```

<a id="sym-57615"></a>

## UOptimusNode_CustomComputeKernel::PostLoadRemoveDeprecatedNumThreadsPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1914 · function

```
bool UOptimusNode_CustomComputeKernel::PostLoadRemoveDeprecatedNumThreadsPin()
```

AST · строки 1914–1953

```
1917 Объявляет — const FName NumThreadsPinName = GetNumThreadsReservedName();
1919 Объявляет — UOptimusNodePin* PrimaryGroupPin = GetPrimaryGroupPin_Internal();
1921 Если (!ensure(InputBindingArray.InnerArray.Num() == PrimaryGroupPin->GetSubPins().Num()))
1923   Возвращает false
1926 Объявляет — bool bNodeChanged = false;
1927 Цикл — for (int32 BindingIndex = 0; BindingIndex < PrimaryGroupPin->GetSubPins().Num(); BindingIndex++)
1929   Объявляет — UOptimusNodePin* Pin = PrimaryGroupPin->GetSubPins()[BindingIndex];
1931   Если (Pin->GetFName() != NumThreadsPinName)
1933     Переходит к следующей итерации — continue;
1937   Если (!ensure(InputBindingArray.InnerArray[BindingIndex].Name == NumThreadsPinName))
1939     Переходит к следующей итерации — continue;
1942   Вызывает RemovePin(Pin)
1944   Вызывает InputBindingArray.InnerArray.RemoveAt(BindingIndex)
1945   Записывает в bNodeChanged значение true
1947   Выходит из ближайшего цикла или switch — break;
1950 Вызывает UpdatePreamble()
1952 Возвращает bNodeChanged
```

<a id="sym-57616"></a>

## UOptimusNode_CustomComputeKernel::GetDeclarationForBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.cpp, строка 1955 · function

```
FString UOptimusNode_CustomComputeKernel::GetDeclarationForBinding(const FOptimusParameterBinding & Binding,bool bIsInput)
```

AST · строки 1955–1994

```
1957 Объявляет — TArray<FString> Indexes;
1958 Перебор — for (FString IndexName: GetIndexNamesFromDataDomain(Binding.DataDomain))
1960   Вызывает Indexes.Add(FString::Printf(TEXT("uint %s"), *IndexName))
1963 Если (bIsInput)
1965   Возвращает FString::Printf(TEXT("%s Read%s(%s);"), *GetShaderValueTypeFriendlyName(Binding.DataType), *Binding.Name.ToString(), *FString::Join(Indexes, TEXT(", ")))
1968 Иначе
1970   Объявляет — TArray<FString> Declarations;
1971   Вызывает Declarations.Add(FString::Printf(TEXT("void Write%s(%s, %s Value);"), *Binding.Name.ToString(), *FString::Join(Indexes, TEXT(", ")), *GetShaderValueTypeFriendlyName(Binding.DataType)))
1974   Если (DoesBindingSupportAtomic(Binding))
1976     Цикл — for (uint8 WriteType = uint8(EOptimusBufferWriteType::Write) + 1; WriteType < uint8(EOptimusBufferWriteType::Count); WriteType++)
1978       Объявляет — FString FunctionName = GetAtomicWriteFunctionName((EOptimusBufferWriteType)WriteType, Binding.Name.ToString());
1980       Объявляет — FString TypeName = GetShaderValueTypeFriendlyName(Binding.DataType);
1981       Вызывает Declarations.Add(FString::Printf(TEXT("%s %s(%s, %s Value);"), *TypeName, *FunctionName, *FString::Join(Indexes, TEXT(", ")), *TypeName))
1986   Если (Binding.bSupportRead)
1988     Вызывает Declarations.Add(FString::Printf(TEXT("%s Read%s(%s);"), *GetShaderValueTypeFriendlyName(Binding.DataType), *Binding.Name.ToString(), *FString::Join(Indexes, TEXT(", "))))
1992   Возвращает FString::Join(Declarations, TEXT("\n"))
```

<a id="sym-57617"></a>

## UOptimusNode_CustomComputeKernel::UOptimusNode_CustomComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 45 · prototype

```
UOptimusNode_CustomComputeKernel::UOptimusNode_CustomComputeKernel()
```

[Разбор связанной реализации](symbols-0058.md#sym-57545)

<a id="sym-57618"></a>

## UOptimusNode_CustomComputeKernel::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 48 · function

```
FName UOptimusNode_CustomComputeKernel::GetNodeCategory() const
```

AST · строки 48–51

```
50 Возвращает CategoryName::Deformers
```

<a id="sym-57619"></a>

## UOptimusNode_CustomComputeKernel::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 53 · prototype

```
void UOptimusNode_CustomComputeKernel::OnDataTypeChanged(FName InTypeName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57575)

<a id="sym-57620"></a>

## UOptimusNode_CustomComputeKernel::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 54 · prototype

```
void UOptimusNode_CustomComputeKernel::PostLoadNodeSpecificData()
```

[Разбор связанной реализации](symbols-0058.md#sym-57576)

<a id="sym-57621"></a>

## UOptimusNode_CustomComputeKernel::GetKernelHlslName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 57 · prototype

```
FString UOptimusNode_CustomComputeKernel::GetKernelHlslName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57577)

Комментарий исходника

```
UOptimusNode_ComputeKernelBase overrides
```

<a id="sym-57622"></a>

## UOptimusNode_CustomComputeKernel::GetGroupSize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 58 · function

```
FIntVector UOptimusNode_CustomComputeKernel::GetGroupSize() const
```

AST · строки 58–58

```
58 Возвращает GroupSize
```

<a id="sym-57623"></a>

## UOptimusNode_CustomComputeKernel::GetKernelSourceText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 59 · prototype

```
FString UOptimusNode_CustomComputeKernel::GetKernelSourceText(bool bInIsUnifiedDispatch) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57546)

<a id="sym-57624"></a>

## UOptimusNode_CustomComputeKernel::GetAdditionalSources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 60 · function

```
TArray<TObjectPtr<UComputeSource>> UOptimusNode_CustomComputeKernel::GetAdditionalSources() const
```

AST · строки 60–60

```
60 Возвращает AdditionalSources
```

<a id="sym-57625"></a>

## UOptimusNode_CustomComputeKernel::GetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 63 · prototype

```
FOptimusExecutionDomain UOptimusNode_CustomComputeKernel::GetExecutionDomain() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57547)

Комментарий исходника

```
IOptimusComputeKernelProvider
```

<a id="sym-57626"></a>

## UOptimusNode_CustomComputeKernel::GetPrimaryGroupPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 64 · prototype

```
const UOptimusNodePin * UOptimusNode_CustomComputeKernel::GetPrimaryGroupPin() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57548)

<a id="sym-57627"></a>

## UOptimusNode_CustomComputeKernel::MakeKernelDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 65 · prototype

```
UComputeDataInterface * UOptimusNode_CustomComputeKernel::MakeKernelDataInterface(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57549)

<a id="sym-57628"></a>

## UOptimusNode_CustomComputeKernel::DoesOutputPinSupportAtomic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 66 · prototype

```
bool UOptimusNode_CustomComputeKernel::DoesOutputPinSupportAtomic(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57550)

<a id="sym-57629"></a>

## UOptimusNode_CustomComputeKernel::DoesOutputPinSupportRead

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 67 · prototype

```
bool UOptimusNode_CustomComputeKernel::DoesOutputPinSupportRead(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57552)

<a id="sym-57630"></a>

## UOptimusNode_CustomComputeKernel::GetNameForShaderTextEditor

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 71 · prototype

```
FString UOptimusNode_CustomComputeKernel::GetNameForShaderTextEditor() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57554)

Комментарий исходника

```
IOptimusShaderTextProvider overrides
```

<a id="sym-57631"></a>

## UOptimusNode_CustomComputeKernel::GetDeclarations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 72 · prototype

```
FString UOptimusNode_CustomComputeKernel::GetDeclarations() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57555)

<a id="sym-57632"></a>

## UOptimusNode_CustomComputeKernel::GetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 73 · prototype

```
FString UOptimusNode_CustomComputeKernel::GetShaderText() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57556)

<a id="sym-57633"></a>

## UOptimusNode_CustomComputeKernel::SetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 74 · prototype

```
void UOptimusNode_CustomComputeKernel::SetShaderText(const FString & NewText)
```

[Разбор связанной реализации](symbols-0058.md#sym-57557)

<a id="sym-57634"></a>

## UOptimusNode_CustomComputeKernel::IsShaderTextReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 75 · prototype

```
bool UOptimusNode_CustomComputeKernel::IsShaderTextReadOnly() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57558)

<a id="sym-57635"></a>

## UOptimusNode_CustomComputeKernel::GetBindingDeclaration

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 80 · prototype

```
FString UOptimusNode_CustomComputeKernel::GetBindingDeclaration(FName BindingName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57559)

Комментарий исходника

```
IOptimusParameterBindingProvider
```

<a id="sym-57636"></a>

## UOptimusNode_CustomComputeKernel::GetBindingSupportAtomicCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 81 · prototype

```
bool UOptimusNode_CustomComputeKernel::GetBindingSupportAtomicCheckBoxVisibility(FName BindingName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57561)

<a id="sym-57637"></a>

## UOptimusNode_CustomComputeKernel::GetBindingSupportReadCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 82 · prototype

```
bool UOptimusNode_CustomComputeKernel::GetBindingSupportReadCheckBoxVisibility(FName BindingName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57563)

<a id="sym-57638"></a>

## UOptimusNode_CustomComputeKernel::GetTypeUsageFlags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 83 · prototype

```
EOptimusDataTypeUsageFlags UOptimusNode_CustomComputeKernel::GetTypeUsageFlags(const FOptimusDataDomain & InDataDomain) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57565)

<a id="sym-57639"></a>

## UOptimusNode_CustomComputeKernel::GetAvailableAdderPinActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 86 · prototype

```
TArray<FAdderPinAction> UOptimusNode_CustomComputeKernel::GetAvailableAdderPinActions(const UOptimusNodePin * InSourcePin,EOptimusNodePinDirection InNewPinDirection,FString * OutReason=nullptr) const
```

Комментарий исходника

```
IOptimusNodeAdderPinProvider
```

<a id="sym-57640"></a>

## UOptimusNode_CustomComputeKernel::TryAddPinFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 92 · prototype

```
TArray<UOptimusNodePin * > UOptimusNode_CustomComputeKernel::TryAddPinFromPin(const FAdderPinAction & InSelectedAction,UOptimusNodePin * InSourcePin,FName InNameToUse)
```

[Разбор связанной реализации](symbols-0058.md#sym-57567)

<a id="sym-57641"></a>

## UOptimusNode_CustomComputeKernel::RemoveAddedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 98 · prototype

```
bool UOptimusNode_CustomComputeKernel::RemoveAddedPins(TConstArrayView<UOptimusNodePin * > InAddedPinsToRemove)
```

[Разбор связанной реализации](symbols-0058.md#sym-57569)

<a id="sym-57642"></a>

## UOptimusNode_CustomComputeKernel::GetExecutionDomains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 105 · prototype

```
TArray<FName> UOptimusNode_CustomComputeKernel::GetExecutionDomains() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57574)

Комментарий исходника

```
IOptimusExecutionDomainProvider
```

<a id="sym-57643"></a>

## UOptimusNode_CustomComputeKernel::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 168 · prototype

```
void UOptimusNode_CustomComputeKernel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57579)

<a id="sym-57644"></a>

## UOptimusNode_CustomComputeKernel::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 171 · prototype

```
void UOptimusNode_CustomComputeKernel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0058.md#sym-57578)

<a id="sym-57645"></a>

## UOptimusNode_CustomComputeKernel::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 175 · prototype

```
void UOptimusNode_CustomComputeKernel::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57602)

<a id="sym-57646"></a>

## UOptimusNode_CustomComputeKernel::ValidateConnection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 176 · prototype

```
bool UOptimusNode_CustomComputeKernel::ValidateConnection(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57603)

<a id="sym-57647"></a>

## UOptimusNode_CustomComputeKernel::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 177 · prototype

```
TOptional<FText> UOptimusNode_CustomComputeKernel::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57604)

<a id="sym-57648"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayPasted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 182 · prototype

```
void UOptimusNode_CustomComputeKernel::PropertyArrayPasted(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57580)

<a id="sym-57649"></a>

## UOptimusNode_CustomComputeKernel::PropertyValueChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 183 · prototype

```
void UOptimusNode_CustomComputeKernel::PropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57582)

<a id="sym-57650"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemAdded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 184 · prototype

```
void UOptimusNode_CustomComputeKernel::PropertyArrayItemAdded(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57589)

<a id="sym-57651"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 185 · prototype

```
void UOptimusNode_CustomComputeKernel::PropertyArrayItemRemoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57592)

<a id="sym-57652"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayCleared

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 186 · prototype

```
void UOptimusNode_CustomComputeKernel::PropertyArrayCleared(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57594)

<a id="sym-57653"></a>

## UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 187 · prototype

```
void UOptimusNode_CustomComputeKernel::PropertyArrayItemMoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57596)

<a id="sym-57654"></a>

## UOptimusNode_CustomComputeKernel::UpdatePreamble

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 190 · prototype

```
void UOptimusNode_CustomComputeKernel::UpdatePreamble()
```

[Разбор связанной реализации](symbols-0058.md#sym-57605)

<a id="sym-57655"></a>

## UOptimusNode_CustomComputeKernel::GetPrimaryGroupPin_Internal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 192 · prototype

```
UOptimusNodePin * UOptimusNode_CustomComputeKernel::GetPrimaryGroupPin_Internal() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57610)

<a id="sym-57656"></a>

## UOptimusNode_CustomComputeKernel::PostLoadExtractExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 193 · prototype

```
void UOptimusNode_CustomComputeKernel::PostLoadExtractExecutionDomain()
```

[Разбор связанной реализации](symbols-0058.md#sym-57611)

<a id="sym-57657"></a>

## UOptimusNode_CustomComputeKernel::PostLoadAddMissingPrimaryGroupPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 194 · prototype

```
void UOptimusNode_CustomComputeKernel::PostLoadAddMissingPrimaryGroupPin()
```

[Разбор связанной реализации](symbols-0058.md#sym-57612)

<a id="sym-57658"></a>

## UOptimusNode_CustomComputeKernel::PostLoadExtractAtomicModeFromConnectedResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 195 · prototype

```
void UOptimusNode_CustomComputeKernel::PostLoadExtractAtomicModeFromConnectedResource()
```

[Разбор связанной реализации](symbols-0058.md#sym-57613)

<a id="sym-57659"></a>

## UOptimusNode_CustomComputeKernel::PostLoadRemoveDeprecatedNumThreadsPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 198 · prototype

```
bool UOptimusNode_CustomComputeKernel::PostLoadRemoveDeprecatedNumThreadsPin()
```

[Разбор связанной реализации](symbols-0058.md#sym-57615)

Комментарий исходника

```
Called during UOptimusDeformer::PostLoad()
```

<a id="sym-57660"></a>

## UOptimusNode_CustomComputeKernel::GetSanitizedNewPinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 200 · prototype

```
FName UOptimusNode_CustomComputeKernel::GetSanitizedNewPinName(UOptimusNodePin * InParentPin,FName InPinName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57573)

<a id="sym-57661"></a>

## UOptimusNode_CustomComputeKernel::GetDeclarationForBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 205 · prototype

```
FString UOptimusNode_CustomComputeKernel::GetDeclarationForBinding(const FOptimusParameterBinding & Binding,bool bIsInput)
```

[Разбор связанной реализации](symbols-0058.md#sym-57616)

<a id="sym-57662"></a>

## UOptimusNode_CustomComputeKernel::DoesSourceSupportUnifiedDispatch

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_CustomComputeKernel.h, строка 207 · prototype

```
bool UOptimusNode_CustomComputeKernel::DoesSourceSupportUnifiedDispatch(const UOptimusNodePin & InOtherNodesPin)
```

[Разбор связанной реализации](symbols-0058.md#sym-57544)

<a id="sym-57663"></a>

## UOptimusNode_DataInterface::UOptimusNode_DataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 26 · function

```
UOptimusNode_DataInterface::UOptimusNode_DataInterface()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-57664"></a>

## UOptimusNode_DataInterface::ValidateConnection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 31 · function

```
bool UOptimusNode_DataInterface::ValidateConnection(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason) const
```

AST · строки 31–61

```
38 Если (!GetPins().IsEmpty() && &InThisNodesPin == GetPins()[0])
40   Объявляет — const UOptimusNode_ComponentSource* SourceNode = Cast<UOptimusNode_ComponentSource>(InOtherNodesPin.GetOwningNode());
41   Если (SourceNode)
43     Объявляет — const UOptimusComponentSource* ComponentSource = SourceNode->GetComponentBinding()->GetComponentSource();
44     Если (!IsComponentSourceCompatible(ComponentSource))
46       Если (OutReason)
48         Записывает в *OutReason значение FString::Printf(TEXT("This data interface requires a %s which is not a child class of %s from the Component Source."), *DataInterfaceData->GetRequiredComponentClass()->GetName(), *ComponentSource->GetComponentClass()->GetName())
52       Возвращает false
60 Возвращает true
```

<a id="sym-57665"></a>

## UOptimusNode_DataInterface::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 63 · function

```
TOptional<FText> UOptimusNode_DataInterface::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 63–106

```
65 Если (!DataInterfaceClass)
67   Возвращает LOCTEXT("NoAssociatedClass", "Node has none or invalid data interface class associated with it. Delete and re-create the node.")
70 Объявляет — UOptimusComponentSourceBinding* PrimaryBinding = GetComponentBinding(InContext);
71 Если (PrimaryBinding == nullptr)
73   Возвращает FText::Format(LOCTEXT("NoBindingConnected", "No component binding connected to the {0} pin"), FText::FromName(GetComponentPin()->GetUniqueName()))
77 Объявляет — const UOptimusNodeGraph* Graph = GetOwningGraph();
78 Перебор — for (const UOptimusNodePin* Pin: GetPins())
80   Если (Pin->GetDirection() == EOptimusNodePinDirection::Input && Pin != GetComponentPin())
82     Объявляет — TSet<UOptimusComponentSourceBinding*> Bindings = Graph->GetComponentSourceBindingsForPin(Pin, InContext);
83     Если (Bindings.Num() > 1)
85       Возвращает FText::Format(LOCTEXT("MultipleBindingsOnPin", "Multiple bindings found for pin {0}"), FText::FromName(Pin->GetUniqueName()))
88     Если (Bindings.Num() == 1 && !Bindings.Contains(PrimaryBinding))
90       Возвращает FText::Format(LOCTEXT("IncompatibleBinding", "Bindings for pin {0} are not the same as for the {1} pin"), FText::FromName(Pin->GetUniqueName()), FText::FromName(GetComponentPin()->GetUniqueName()))
96 Если (DataInterfaceData)
98   Объявляет — const TOptional<FText> ErrorIfDetected = DataInterfaceData->ValidateForCompile();
99   Если (ErrorIfDetected.IsSet())
101     Возвращает ErrorIfDetected
105 Возвращает {}
```

<a id="sym-57666"></a>

## UOptimusNode_DataInterface::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 108 · function

```
void UOptimusNode_DataInterface::PostLoadNodeSpecificData()
```

AST · строки 108–130

```
110 Вызывает Super::PostLoadNodeSpecificData()
113 Если (DataInterfaceClass && !DataInterfaceData)
115   Записывает в DataInterfaceData значение NewObject<UOptimusComputeDataInterface>(this, DataInterfaceClass)
116   Вызывает DataInterfaceData->SetFlags(RF_Transactional)
120 Если (GetLinkerCustomVersion(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::ComponentProviderSupport)
122   Вызывает CreateComponentPin()
126 Если (GetLinkerCustomVersion(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::PropertyPinSupport)
128   Вызывает CreatePropertyPinsFromDataInterface(DataInterfaceData, false)
```

<a id="sym-57667"></a>

## UOptimusNode_DataInterface::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 132 · function

```
void UOptimusNode_DataInterface::OnDataTypeChanged(FName InTypeName)
```

AST · строки 132–137

```
134 Вызывает Super::OnDataTypeChanged(InTypeName)
136 Вызывает DataInterfaceData->OnDataTypeChanged(InTypeName)
```

<a id="sym-57668"></a>

## UOptimusNode_DataInterface::GetTooltipText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 139 · function

```
FText UOptimusNode_DataInterface::GetTooltipText() const
```

AST · строки 139–146

```
141 Ветка препроцессора — #if WITH_EDITORONLY_DATA
142   Возвращает DataInterfaceData->GetClass()->GetToolTipText()
143   Ветка препроцессора — #else
144     Возвращает {}
```

<a id="sym-57669"></a>

## UOptimusNode_DataInterface::ExportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 148 · function

```
void UOptimusNode_DataInterface::ExportState(FArchive & Ar) const
```

AST · строки 148–154

```
150 Вызывает Super::ExportState(Ar)
152 Вызывает DataInterfaceData->ExportState(Ar)
```

<a id="sym-57670"></a>

## UOptimusNode_DataInterface::ImportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 156 · function

```
void UOptimusNode_DataInterface::ImportState(FArchive & Ar)
```

AST · строки 156–164

```
158 Вызывает Super::ImportState(Ar)
160 Записывает в DataInterfaceData значение NewObject<UOptimusComputeDataInterface>(this, DataInterfaceClass)
161 Вызывает DataInterfaceData->SetFlags(RF_Transactional)
163 Вызывает DataInterfaceData->ImportState(Ar)
```

<a id="sym-57671"></a>

## UOptimusNode_DataInterface::IsComponentSourceCompatible

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 166 · function

```
bool UOptimusNode_DataInterface::IsComponentSourceCompatible(const UOptimusComponentSource * InComponentSource) const
```

AST · строки 166–169

```
168 Возвращает InComponentSource && InComponentSource->GetComponentClass()->IsChildOf(DataInterfaceData->GetRequiredComponentClass())
```

<a id="sym-57672"></a>

## UOptimusNode_DataInterface::RecreatePinsFromPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 171 · function

```
void UOptimusNode_DataInterface::RecreatePinsFromPinDefinitions()
```

AST · строки 171–206

```
175 Объявляет — TMap<FName, TArray<UOptimusNodePin*>> ConnectedPinsMap;
177 Объявляет — TArray<UOptimusNodePin*> PinsToRemove;
179 Перебор — for (UOptimusNodePin* Pin : GetPins())
181   Если (Pin != GetComponentPin())
183     Записывает в ConnectedPinsMap.Add(Pin->GetFName()) значение Pin->GetConnectedPins()
184     Вызывает PinsToRemove.Add(Pin)
188 Перебор — for (UOptimusNodePin* Pin : PinsToRemove)
190   Вызывает RemovePin(Pin)
193 Вызывает CreatePropertyPinsFromDataInterface(DataInterfaceData, true)
194 Вызывает CreateShaderPinsFromDataInterface(DataInterfaceData, true)
196 Перебор — for (UOptimusNodePin* Pin : GetPins())
198   Если (TArray<UOptimusNodePin*>* ConnectedPins = ConnectedPinsMap.Find(Pin->GetFName()))
200     Перебор — for (UOptimusNodePin* ConnectedPin : *ConnectedPins)
202       Вызывает GetOwningGraph()->AddLink(Pin, ConnectedPin)
```

<a id="sym-57673"></a>

## UOptimusNode_DataInterface::RenamePinFromPinDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 208 · function

```
void UOptimusNode_DataInterface::RenamePinFromPinDefinition(FName InOld,FName InNew)
```

AST · строки 208–212

```
210 Объявляет — UOptimusNodePin* Pin = FindPin(InOld.ToString());
211 Вызывает SetPinName(Pin, InNew)
```

<a id="sym-57674"></a>

## UOptimusNode_DataInterface::UpdateDisplayNameFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 214 · function

```
void UOptimusNode_DataInterface::UpdateDisplayNameFromDataInterface()
```

AST · строки 214–220

```
216 Если (ensure(DataInterfaceData))
218   Вызывает SetDisplayName(FText::FromString(DataInterfaceData->GetDisplayName()))
```

<a id="sym-57675"></a>

## UOptimusNode_DataInterface::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 222 · function

```
void UOptimusNode_DataInterface::InitializeTransientData()
```

AST · строки 222–233

```
224 Если (ensure(DataInterfaceData))
226   Если (DataInterfaceData->CanPinDefinitionChange())
228     Вызывает EnableDynamicPins()
231   Вызывает DataInterfaceData->RegisterPropertyChangeDelegatesForOwningNode(this)
```

<a id="sym-57676"></a>

## UOptimusNode_DataInterface::InitializePinsDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 235 · function

```
void UOptimusNode_DataInterface::InitializePinsDisplayName()
```

AST · строки 235–250

```
237 Если (ensure(DataInterfaceData))
239   Перебор — for (const FOptimusCDIPinDefinition& Def : DataInterfaceData->GetPinDefinitions())
241     Если (ensure(!Def.PinName.IsNone()))
243       Если (UOptimusNodePin* Pin = GetPinByName(Def.PinName))
245         Вызывает Pin->SetDisplayName(Def.DisplayName)
```

<a id="sym-57677"></a>

## UOptimusNode_DataInterface::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 252 · function

```
void UOptimusNode_DataInterface::Serialize(FArchive & Ar)
```

AST · строки 252–256

```
254 Вызывает Super::Serialize(Ar)
255 Вызывает Ar.UsingCustomVersion(FOptimusObjectVersion::GUID)
```

<a id="sym-57678"></a>

## UOptimusNode_DataInterface::GetDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 259 · function

```
UOptimusComputeDataInterface * UOptimusNode_DataInterface::GetDataInterface(UObject * InOuter) const
```

AST · строки 259–275

```
262 Если (!DataInterfaceClass)
264   Возвращает nullptr
268 Если (DataInterfaceData == nullptr || !DataInterfaceData->IsA(DataInterfaceClass))
270   Возвращает NewObject<UOptimusComputeDataInterface>(InOuter, DataInterfaceClass)
273 Объявляет — FObjectDuplicationParameters DupParams = InitStaticDuplicateObjectParams(DataInterfaceData, InOuter);
274 Возвращает Cast<UOptimusComputeDataInterface>(StaticDuplicateObjectEx(DupParams))
```

<a id="sym-57679"></a>

## UOptimusNode_DataInterface::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 278 · function

```
int32 UOptimusNode_DataInterface::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

AST · строки 278–320

```
280 Если (!InPin || InPin->GetParentPin() != nullptr)
282   Возвращает INDEX_NONE
287 Объявляет — const TArray<FOptimusCDIPinDefinition> PinDefinitions = DataInterfaceData->GetPinDefinitions();
289 Объявляет — int32 PinIndex = INDEX_NONE;
290 Цикл — for (int32 Index = 0 ; Index < PinDefinitions.Num(); ++Index)
292   Если (InPin->GetUniqueName() == PinDefinitions[Index].PinName)
294     Записывает в PinIndex значение Index
295     Выходит из ближайшего цикла или switch — break;
298 Если (!ensure(PinIndex != INDEX_NONE))
300   Возвращает INDEX_NONE
303 Объявляет — const FString FunctionName = PinDefinitions[PinIndex].DataFunctionName;
305 Объявляет — TArray<FShaderFunctionDefinition> FunctionDefinitions;
306 Если (InPin->GetDirection() == EOptimusNodePinDirection::Input)
308   Вызывает DataInterfaceData->GetSupportedOutputs(FunctionDefinitions)
310 Иначе
312   Вызывает DataInterfaceData->GetSupportedInputs(FunctionDefinitions)
315 Возвращает FunctionDefinitions.IndexOfByPredicate( [FunctionName](const FShaderFunctionDefinition& InDef) { return InDef.Name == FunctionName; })
```

<a id="sym-57680"></a>

## UOptimusNode_DataInterface::GetDataFunctionIndexFromPin::__anona8b8dc670102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 317 · function

```
UOptimusNode_DataInterface::GetDataFunctionIndexFromPin::__anona8b8dc670102(const FShaderFunctionDefinition& InDef)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [FunctionName]
318 Возвращает InDef.Name == FunctionName
```

<a id="sym-57681"></a>

## UOptimusNode_DataInterface::SetDataInterfaceClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 323 · function

```
void UOptimusNode_DataInterface::SetDataInterfaceClass(TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass)
```

AST · строки 323–332

```
327 Записывает в DataInterfaceClass значение InDataInterfaceClass
328 Записывает в DataInterfaceData значение NewObject<UOptimusComputeDataInterface>(this, DataInterfaceClass)
330 Вызывает DataInterfaceData->SetFlags(RF_Transactional)
331 Вызывает DataInterfaceData->Initialize()
```

<a id="sym-57682"></a>

## UOptimusNode_DataInterface::GetComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 334 · function

```
UOptimusComponentSourceBinding * UOptimusNode_DataInterface::GetComponentBinding(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 334–364

```
336 Объявляет — const UOptimusNodeGraph* Graph = GetOwningGraph();
337 Объявляет — TSet<UOptimusComponentSourceBinding*> Bindings = Graph->GetComponentSourceBindingsForPin(GetComponentPin(), InContext);
339 Если (!Bindings.IsEmpty() && ensure(Bindings.Num() == 1))
341   Возвращает Bindings.Array()[0]
345 Если (Optimus::IsExecutionGraphType(Graph->GetGraphType()))
347   Объявляет — const UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(Graph->GetCollectionOwner());
348   Если (ensure(Deformer))
350     Возвращает Deformer->GetPrimaryComponentBinding()
353 Иначе
355   Объявляет — const UOptimusNodeSubGraph* SubGraph = Cast<UOptimusNodeSubGraph>(Graph);
356   Если (ensure(SubGraph))
358     Возвращает SubGraph->GetDefaultComponentBinding(InContext)
363 Возвращает nullptr
```

<a id="sym-57683"></a>

## UOptimusNode_DataInterface::GetOutputPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 366 · function

```
EOptimusPinMutability UOptimusNode_DataInterface::GetOutputPinMutability(const UOptimusNodePin * InPin) const
```

AST · строки 366–385

```
368 Объявляет — const TArray<FOptimusCDIPinDefinition> PinDefinitions = DataInterfaceData->GetPinDefinitions();
370 Объявляет — int32 PinDefinitionIndex = INDEX_NONE;
371 Цикл — for (int32 Index = 0 ; Index < PinDefinitions.Num(); ++Index)
373   Если (PinDefinitions[Index].PinName == InPin->GetUniqueName())
375     Записывает в PinDefinitionIndex значение Index
376     Выходит из ближайшего цикла или switch — break;
379 Если (!ensure(PinDefinitionIndex != INDEX_NONE))
381   Возвращает EOptimusPinMutability::Mutable
384 Возвращает PinDefinitions[PinDefinitionIndex].bMutable ? EOptimusPinMutability::Mutable : EOptimusPinMutability::Immutable
```

<a id="sym-57684"></a>

## UOptimusNode_DataInterface::GetPropertyPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 387 · function

```
TArray<UOptimusNodePin * > UOptimusNode_DataInterface::GetPropertyPins() const
```

AST · строки 387–404

```
389 Объявляет — const TArray<FOptimusCDIPropertyPinDefinition> PropertyPinDefinitions = DataInterfaceData->GetPropertyPinDefinitions();
391 Объявляет — TArray<UOptimusNodePin*> Result;
392 Перебор — for (const FOptimusCDIPropertyPinDefinition& Definition : PropertyPinDefinitions)
394   Объявляет — UOptimusNodePin* Pin = FindPinFromPath({Definition.PinName});
397   Если (Pin && Pin->GetDirection() == EOptimusNodePinDirection::Input)
399     Вызывает Result.Add(Pin)
403 Возвращает Result
```

<a id="sym-57685"></a>

## UOptimusNode_DataInterface::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 407 · function

```
void UOptimusNode_DataInterface::ConstructNode()
```

AST · строки 407–422

```
410 Если (ensure(DataInterfaceClass))
412   Если (!DataInterfaceData)
414     Записывает в DataInterfaceData значение NewObject<UOptimusComputeDataInterface>(this, DataInterfaceClass)
415     Вызывает DataInterfaceData->SetFlags(RF_Transactional)
417   Вызывает SetDisplayName(FText::FromString(DataInterfaceData->GetDisplayName()))
418   Вызывает CreateComponentPin()
419   Вызывает CreatePropertyPinsFromDataInterface(DataInterfaceData, false)
420   Вызывает CreateShaderPinsFromDataInterface(DataInterfaceData, false)
```

<a id="sym-57686"></a>

## UOptimusNode_DataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 424 · function

```
FText UOptimusNode_DataInterface::GetDisplayName() const
```

AST · строки 424–436

```
426 Объявляет — FText SerializedDisplayName = Super::GetDisplayName();
428 Если (DataInterfaceData && !DataInterfaceData->IsVisible())
430   Объявляет — FText OutdatedSuffix = LOCTEXT("OutdatedSuffix", "(Outdated)");
432   Возвращает FText::Join(FText::GetEmpty(), SerializedDisplayName, OutdatedSuffix)
435 Возвращает SerializedDisplayName
```

<a id="sym-57687"></a>

## UOptimusNode_DataInterface::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 439 · function

```
void UOptimusNode_DataInterface::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 439–443

```
441 Вызывает check(DataInterfaceData)
442 Вызывает check(DataInterfaceData->GetOuter() == this)
```

<a id="sym-57688"></a>

## UOptimusNode_DataInterface::CreateShaderPinsFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 446 · function

```
void UOptimusNode_DataInterface::CreateShaderPinsFromDataInterface(const UOptimusComputeDataInterface * InDataInterface,bool bSupportUndo)
```

AST · строки 446–479

```
452 Объявляет — const TArray<FOptimusCDIPinDefinition> PinDefinitions = InDataInterface->GetPinDefinitions();
454 Объявляет — TArray<FShaderFunctionDefinition> ReadFunctions;
455 Вызывает InDataInterface->GetSupportedInputs(ReadFunctions)
457 Объявляет — TMap<FString, const FShaderFunctionDefinition *> ReadFunctionMap;
458 Перебор — for (const FShaderFunctionDefinition& Def: ReadFunctions)
460   Вызывает ReadFunctionMap.Add(Def.Name, &Def)
463 Объявляет — TArray<FShaderFunctionDefinition> WriteFunctions;
464 Вызывает InDataInterface->GetSupportedOutputs(WriteFunctions)
466 Объявляет — TMap<FString, const FShaderFunctionDefinition *> WriteFunctionMap;
467 Перебор — for (const FShaderFunctionDefinition& Def: WriteFunctions)
469   Вызывает WriteFunctionMap.Add(Def.Name, &Def)
472 Перебор — for (const FOptimusCDIPinDefinition& Def: PinDefinitions)
474   Если (ensure(!Def.PinName.IsNone()))
476     Вызывает CreatePinFromDefinition(Def, ReadFunctionMap, WriteFunctionMap, bSupportUndo)
```

<a id="sym-57689"></a>

## UOptimusNode_DataInterface::CreatePinFromDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 481 · function

```
void UOptimusNode_DataInterface::CreatePinFromDefinition(const FOptimusCDIPinDefinition & InDefinition,const TMap<FString,const FShaderFunctionDefinition * > & InReadFunctionMap,const TMap<FString,const FShaderFunctionDefinition * > & InWriteFunctionMap,bool bSupportUndo)
```

AST · строки 481–610

```
483 Объявляет — const FOptimusDataTypeRegistry& TypeRegistry = FOptimusDataTypeRegistry::Get();
488 Если (InDefinition.DataDimensions.IsEmpty())
490   Если (!InReadFunctionMap.Contains(InDefinition.DataFunctionName))
492     Вызывает UE_LOGF(LogOptimusCore, Error, "Data function %ls given for pin %ls in %ls does not exist", *InDefinition.DataFunctionName, *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName())
494     Завершает вызов без значения
497   Объявляет — const FShaderFunctionDefinition* FuncDef = InReadFunctionMap[InDefinition.DataFunctionName];
498   Если (!FuncDef->bHasReturnType || FuncDef->ParamTypes.Num() != 1)
500     Вызывает UE_LOGF(LogOptimusCore, Error, "Data function %ls given for pin %ls in %ls does not return a single value", *InDefinition.DataFunctionName, *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName())
502     Завершает вызов без значения
505   Объявляет — const FShaderValueTypeHandle ValueTypeHandle = FuncDef->ParamTypes[0].ValueType;
506   Объявляет — const FOptimusDataTypeRef PinDataType = TypeRegistry.FindType(ValueTypeHandle);
507   Если (!PinDataType.IsValid())
509     Вызывает UE_LOGF(LogOptimusCore, Error, "Data function %ls given for pin %ls in %ls uses unsupported type '%ls'", *InDefinition.DataFunctionName, *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName(), *ValueTypeHandle->ToString())
512     Завершает вызов без значения
515   Если (bSupportUndo)
517     Вызывает AddPin(InDefinition.PinName, EOptimusNodePinDirection::Output, {}, PinDataType)
519   Иначе
521     Вызывает AddPinDirect(InDefinition.PinName, EOptimusNodePinDirection::Output, {}, PinDataType)
524 Иначе
524   Если (!InDefinition.DataFunctionName.IsEmpty())
527     Перебор — for (const FOptimusCDIPinDefinition::FDimensionInfo& ContextInfo: InDefinition.DataDimensions)
529       Если (!InReadFunctionMap.Contains(ContextInfo.CountFunctionName))
531         Вызывает UE_LOGF(LogOptimusCore, Error, "Count function %ls given for pin %ls in %ls does not exist", *ContextInfo.CountFunctionName, *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName())
533         Завершает вызов без значения
537     Объявляет — FShaderValueTypeHandle ValueTypeHandle;
538     Объявляет — EOptimusNodePinDirection PinDirection;
540     Если (InReadFunctionMap.Contains(InDefinition.DataFunctionName))
542       Записывает в PinDirection значение EOptimusNodePinDirection::Output
543       Объявляет — const FShaderFunctionDefinition* FuncDef = InReadFunctionMap[InDefinition.DataFunctionName];
546       Если (!FuncDef->bHasReturnType || FuncDef->ParamTypes.Num() != (1 + InDefinition.DataDimensions.Num()))
548         Вызывает UE_LOGF(LogOptimusCore, Error, "Data read function %ls given for pin %ls in %ls is not properly declared.", *InDefinition.DataFunctionName, *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName())
550         Завершает вызов без значения
554       Записывает в ValueTypeHandle значение FuncDef->ParamTypes[0].ValueType
556     Иначе
556       Если (InWriteFunctionMap.Contains(InDefinition.DataFunctionName))
558         Записывает в PinDirection значение EOptimusNodePinDirection::Input
560         Объявляет — const FShaderFunctionDefinition* FuncDef = InWriteFunctionMap[InDefinition.DataFunctionName];
563         Если (FuncDef->bHasReturnType || FuncDef->ParamTypes.Num() != (1 + InDefinition.DataDimensions.Num()))
565           Вызывает UE_LOGF(LogOptimusCore, Error, "Data write function %ls given for pin %ls in %ls is not properly declared.", *InDefinition.DataFunctionName, *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName())
567           Завершает вызов без значения
571         Записывает в ValueTypeHandle значение FuncDef->ParamTypes[1].ValueType
573       Иначе
575         Вызывает UE_LOGF(LogOptimusCore, Error, "Data function %ls given for pin %ls in %ls does not exist", *InDefinition.DataFunctionName, *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName())
577         Завершает вызов без значения
580     Объявляет — const FOptimusDataTypeRef PinDataType = TypeRegistry.FindType(ValueTypeHandle);
581     Если (!PinDataType.IsValid())
583       Вызывает UE_LOGF(LogOptimusCore, Error, "Data function %ls given for pin %ls in %ls uses unsupported type '%ls'", *InDefinition.DataFunctionName, *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName(), *ValueTypeHandle->ToString())
586       Завершает вызов без значения
589     Объявляет — TArray<FName> ContextNames;
590     Перебор — for (const FOptimusCDIPinDefinition::FDimensionInfo& ContextInfo: InDefinition.DataDimensions)
592       Вызывает ContextNames.Add(ContextInfo.ContextName)
595     Объявляет — const FOptimusDataDomain DataDomain{ContextNames, InDefinition.DomainMultiplier};
596     Если (bSupportUndo)
598       Вызывает AddPin(InDefinition.PinName, PinDirection, DataDomain, PinDataType)
600     Иначе
602       Вызывает AddPinDirect(InDefinition.PinName, PinDirection, DataDomain, PinDataType)
605   Иначе
607     Вызывает UE_LOGF(LogOptimusCore, Error, "No data function given for pin %ls in %ls", *InDefinition.PinName.ToString(), *DataInterfaceClass->GetName())
```

<a id="sym-57690"></a>

## UOptimusNode_DataInterface::CreatePropertyPinsFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 612 · function

```
void UOptimusNode_DataInterface::CreatePropertyPinsFromDataInterface(const UOptimusComputeDataInterface * InDataInterface,bool bSupportUndo)
```

AST · строки 612–639

```
614 Если (!InDataInterface)
616   Завершает вызов без значения
619 Объявляет — const TArray<FOptimusCDIPropertyPinDefinition> PropertyPinDefinitions = InDataInterface->GetPropertyPinDefinitions();
622 Объявляет — UOptimusNodePin* BeforePin =nullptr;
623 Если (GetPins().Num() > 1)
625   Записывает в BeforePin значение GetPins()[1]
628 Перебор — for (const FOptimusCDIPropertyPinDefinition& Definition : PropertyPinDefinitions)
630   Если (bSupportUndo)
632     Вызывает AddPin(Definition.PinName, EOptimusNodePinDirection::Input, FOptimusDataDomain(), Definition.DataType, BeforePin)
634   Иначе
636     Вызывает AddPinDirect(Definition.PinName, EOptimusNodePinDirection::Input, FOptimusDataDomain(), Definition.DataType, BeforePin)
```

<a id="sym-57691"></a>

## UOptimusNode_DataInterface::CreateComponentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 642 · function

```
void UOptimusNode_DataInterface::CreateComponentPin()
```

AST · строки 642–657

```
644 Объявляет — const FOptimusDataTypeRegistry& TypeRegistry = FOptimusDataTypeRegistry::Get();
645 Объявляет — FOptimusDataTypeRef ComponentSourceType = TypeRegistry.FindType(*UOptimusComponentSourceBinding::StaticClass());
647 Объявляет — const UOptimusComponentSource* ComponentSource = UOptimusComponentSource::GetSourceFromDataInterface(DataInterfaceData);
648 Если (ensure(ComponentSourceType.IsValid()) && ensure(ComponentSource))
653   Объявляет — UOptimusNodePin* BeforePin = GetPins().IsEmpty() ? nullptr : GetPins()[0];
655   Вызывает AddPinDirect(ComponentSource->GetBindingName(), EOptimusNodePinDirection::Input, {}, ComponentSourceType, BeforePin)
```

<a id="sym-57692"></a>

## UOptimusNode_DataInterface::GetComponentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.cpp, строка 659 · function

```
UOptimusNodePin * UOptimusNode_DataInterface::GetComponentPin() const
```

AST · строки 659–663

```
662 Возвращает GetPins()[0]
```

<a id="sym-57693"></a>

## UOptimusNode_DataInterface::UOptimusNode_DataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 31 · prototype

```
UOptimusNode_DataInterface::UOptimusNode_DataInterface()
```

[Разбор связанной реализации](symbols-0058.md#sym-57663)

<a id="sym-57694"></a>

## UOptimusNode_DataInterface::SetDataInterfaceClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 33 · prototype

```
void UOptimusNode_DataInterface::SetDataInterfaceClass(TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass)
```

[Разбор связанной реализации](symbols-0058.md#sym-57681)

<a id="sym-57695"></a>

## UOptimusNode_DataInterface::IsComponentSourceCompatible

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 34 · prototype

```
bool UOptimusNode_DataInterface::IsComponentSourceCompatible(const UOptimusComponentSource * InComponentSource) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57671)

<a id="sym-57696"></a>

## UOptimusNode_DataInterface::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 37 · function

```
FName UOptimusNode_DataInterface::GetNodeCategory() const
```

AST · строки 37–40

```
39 Возвращает CategoryName::DataInterfaces
```

<a id="sym-57697"></a>

## UOptimusNode_DataInterface::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 41 · prototype

```
void UOptimusNode_DataInterface::InitializeTransientData()
```

[Разбор связанной реализации](symbols-0058.md#sym-57675)

<a id="sym-57698"></a>

## UOptimusNode_DataInterface::RecreatePinsFromPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 42 · prototype

```
void UOptimusNode_DataInterface::RecreatePinsFromPinDefinitions()
```

[Разбор связанной реализации](symbols-0058.md#sym-57672)

<a id="sym-57699"></a>

## UOptimusNode_DataInterface::RenamePinFromPinDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 43 · prototype

```
void UOptimusNode_DataInterface::RenamePinFromPinDefinition(FName InOld,FName InNew)
```

[Разбор связанной реализации](symbols-0058.md#sym-57673)

<a id="sym-57700"></a>

## UOptimusNode_DataInterface::UpdateDisplayNameFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 44 · prototype

```
void UOptimusNode_DataInterface::UpdateDisplayNameFromDataInterface()
```

[Разбор связанной реализации](symbols-0058.md#sym-57674)

<a id="sym-57701"></a>

## UOptimusNode_DataInterface::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 47 · prototype

```
void UOptimusNode_DataInterface::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0058.md#sym-57677)

Комментарий исходника

```
-- UObject overrides
```

<a id="sym-57702"></a>

## UOptimusNode_DataInterface::GetDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 50 · prototype

```
UOptimusComputeDataInterface * UOptimusNode_DataInterface::GetDataInterface(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57678)

Комментарий исходника

```
-- IOptimusDataInterfaceProvider implementations
```

<a id="sym-57703"></a>

## UOptimusNode_DataInterface::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 51 · prototype

```
int32 UOptimusNode_DataInterface::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57679)

<a id="sym-57704"></a>

## UOptimusNode_DataInterface::GetComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 54 · prototype

```
UOptimusComponentSourceBinding * UOptimusNode_DataInterface::GetComponentBinding(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57682)

Комментарий исходника

```
-- IOptimusDataInterfaceProvider & IOptimusComponentBindingProvider
```

<a id="sym-57705"></a>

## UOptimusNode_DataInterface::GetOutputPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 57 · prototype

```
EOptimusPinMutability UOptimusNode_DataInterface::GetOutputPinMutability(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57683)

Комментарий исходника

```
-- IOptimusPinMutabilityDefiner
```

<a id="sym-57706"></a>

## UOptimusNode_DataInterface::GetPropertyPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 60 · prototype

```
TArray<UOptimusNodePin * > UOptimusNode_DataInterface::GetPropertyPins() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57684)

Комментарий исходника

```
-- IOptimusPropertyPinProvider
```

<a id="sym-57707"></a>

## UOptimusNode_DataInterface::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 63 · prototype

```
void UOptimusNode_DataInterface::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57685)

Комментарий исходника

```
-- UOptimusNode overrides
```

<a id="sym-57708"></a>

## UOptimusNode_DataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 64 · prototype

```
FText UOptimusNode_DataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57686)

<a id="sym-57709"></a>

## UOptimusNode_DataInterface::ValidateConnection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 65 · prototype

```
bool UOptimusNode_DataInterface::ValidateConnection(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57664)

<a id="sym-57710"></a>

## UOptimusNode_DataInterface::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 66 · prototype

```
TOptional<FText> UOptimusNode_DataInterface::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57665)

<a id="sym-57711"></a>

## UOptimusNode_DataInterface::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 67 · prototype

```
void UOptimusNode_DataInterface::PostLoadNodeSpecificData()
```

[Разбор связанной реализации](symbols-0058.md#sym-57666)

<a id="sym-57712"></a>

## UOptimusNode_DataInterface::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 68 · prototype

```
void UOptimusNode_DataInterface::OnDataTypeChanged(FName InTypeName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57667)

<a id="sym-57713"></a>

## UOptimusNode_DataInterface::GetTooltipText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 69 · prototype

```
FText UOptimusNode_DataInterface::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57668)

<a id="sym-57714"></a>

## UOptimusNode_DataInterface::ExportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 71 · prototype

```
void UOptimusNode_DataInterface::ExportState(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57669)

<a id="sym-57715"></a>

## UOptimusNode_DataInterface::ImportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 72 · prototype

```
void UOptimusNode_DataInterface::ImportState(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0058.md#sym-57670)

<a id="sym-57716"></a>

## UOptimusNode_DataInterface::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 75 · prototype

```
void UOptimusNode_DataInterface::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0058.md#sym-57687)

Комментарий исходника

```
-- UObject overrides
```

<a id="sym-57717"></a>

## UOptimusNode_DataInterface::CreateShaderPinsFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 78 · prototype

```
void UOptimusNode_DataInterface::CreateShaderPinsFromDataInterface(const UOptimusComputeDataInterface * InDataInterface,bool bSupportUndo)
```

[Разбор связанной реализации](symbols-0058.md#sym-57688)

<a id="sym-57718"></a>

## UOptimusNode_DataInterface::CreatePinFromDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 79 · prototype

```
void UOptimusNode_DataInterface::CreatePinFromDefinition(const FOptimusCDIPinDefinition & InDefinition,const TMap<FString,const FShaderFunctionDefinition * > & InReadFunctionMap,const TMap<FString,const FShaderFunctionDefinition * > & InWriteFunctionMap,bool bSupportUndo)
```

[Разбор связанной реализации](symbols-0058.md#sym-57689)

<a id="sym-57719"></a>

## UOptimusNode_DataInterface::CreatePropertyPinsFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 86 · prototype

```
void UOptimusNode_DataInterface::CreatePropertyPinsFromDataInterface(const UOptimusComputeDataInterface * InDataInterface,bool bSupportUndo)
```

[Разбор связанной реализации](symbols-0058.md#sym-57690)

<a id="sym-57720"></a>

## UOptimusNode_DataInterface::CreateComponentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 87 · prototype

```
void UOptimusNode_DataInterface::CreateComponentPin()
```

[Разбор связанной реализации](symbols-0058.md#sym-57691)

<a id="sym-57721"></a>

## UOptimusNode_DataInterface::InitializePinsDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 90 · prototype

```
void UOptimusNode_DataInterface::InitializePinsDisplayName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57676)

Комментарий исходника

```
Allows the node to initialize all the pins display names from the definitions
```

<a id="sym-57722"></a>

## UOptimusNode_DataInterface::GetComponentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_DataInterface.h, строка 99 · prototype

```
UOptimusNodePin * UOptimusNode_DataInterface::GetComponentPin() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57692)

Комментарий исходника

```
Accessor for the deformer object to connect this node automatically on backcomp and to unlink it as well
 if a component binding changes the source type.
```

<a id="sym-57723"></a>

## FOptimusFunctionGraphIdentifier::Resolve

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 18 · function

```
UOptimusFunctionNodeGraph * FOptimusFunctionGraphIdentifier::Resolve()
```

AST · строки 18–26

```
20 Если (Asset)
22   Возвращает Asset->FindFunctionByGuid(Guid)
25 Возвращает nullptr
```

<a id="sym-57724"></a>

## UOptimusNode_FunctionReference::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 28 · function

```
FName UOptimusNode_FunctionReference::GetNodeCategory() const
```

AST · строки 28–36

```
30 Если (ResolvedFunctionGraph.IsValid())
32   Возвращает ResolvedFunctionGraph->Category
35 Возвращает NAME_None
```

<a id="sym-57725"></a>

## UOptimusNode_FunctionReference::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 38 · function

```
FText UOptimusNode_FunctionReference::GetDisplayName() const
```

AST · строки 38–46

```
40 Если (ResolvedFunctionGraph.IsValid())
42   Возвращает FText::FromString(ResolvedFunctionGraph->GetNodeName())
45 Возвращает FText::FromString("<graph missing>")
```

<a id="sym-57726"></a>

## UOptimusNode_FunctionReference::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 49 · function

```
void UOptimusNode_FunctionReference::ConstructNode()
```

AST · строки 49–68

```
51 Если (ResolvedFunctionGraph.IsValid())
53   Объявляет — const FOptimusDataTypeRegistry& TypeRegistry = FOptimusDataTypeRegistry::Get();
54   Объявляет — FOptimusDataTypeRef ComponentSourceType = TypeRegistry.FindType(*UOptimusComponentSourceBinding::StaticClass());
55   Записывает в DefaultComponentPin значение AddPinDirect(UOptimusNodeSubGraph::GraphDefaultComponentPinName, EOptimusNodePinDirection::Input, {}, ComponentSourceType)
59   Перебор — for (const FOptimusParameterBinding& Binding: ResolvedFunctionGraph->InputBindings)
61     Вызывает AddPinDirect(Binding, EOptimusNodePinDirection::Input)
63   Перебор — for (const FOptimusParameterBinding& Binding: ResolvedFunctionGraph->OutputBindings)
65     Вызывает AddPinDirect(Binding, EOptimusNodePinDirection::Output)
```

<a id="sym-57727"></a>

## UOptimusNode_FunctionReference::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 71 · function

```
FOptimusRoutedNodePin UOptimusNode_FunctionReference::GetPinCounterpart(UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InTraversalContext) const
```

AST · строки 71–108

```
76 Если (!InNodePin || InNodePin->GetOwningNode() != this)
78   Возвращает {}
81 Если (!ResolvedFunctionGraph.IsValid())
83   Возвращает {}
86 Объявляет — UOptimusNode_GraphTerminal* CounterpartNode = nullptr;
87 Если (InNodePin->GetDirection() == EOptimusNodePinDirection::Input)
89   Записывает в CounterpartNode значение ResolvedFunctionGraph->GetTerminalNode(EOptimusTerminalType::Entry)
91 Иначе
91   Если (InNodePin->GetDirection() == EOptimusNodePinDirection::Output)
93     Записывает в CounterpartNode значение ResolvedFunctionGraph->GetTerminalNode(EOptimusTerminalType::Return)
96 Если (!ensure(CounterpartNode))
98   Возвращает {}
101 Объявляет — FOptimusRoutedNodePin Result{ CounterpartNode->FindPinFromPath(InNodePin->GetPinNamePath()), InTraversalContext };
105 Вызывает Result.TraversalContext.ReferenceNesting.Push(this)
107 Возвращает Result
```

<a id="sym-57728"></a>

## UOptimusNode_FunctionReference::GetNodeGraphToShow

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 110 · function

```
UOptimusNodeGraph * UOptimusNode_FunctionReference::GetNodeGraphToShow()
```

Возвращает результат ResolvedFunctionGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает ResolvedFunctionGraph.Get()
```

<a id="sym-57729"></a>

## UOptimusNode_FunctionReference::GetReferencedSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 115 · function

```
UOptimusNodeSubGraph * UOptimusNode_FunctionReference::GetReferencedSubGraph() const
```

Возвращает результат ResolvedFunctionGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает ResolvedFunctionGraph.Get()
```

<a id="sym-57730"></a>

## UOptimusNode_FunctionReference::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 120 · function

```
UOptimusComponentSourceBinding * UOptimusNode_FunctionReference::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

AST · строки 120–147

```
122 Если (!ensure(DefaultComponentPin.IsValid()))
124   Возвращает nullptr
127 Объявляет — const UOptimusNodeGraph* OwningGraph = GetOwningGraph();
128 Объявляет — TSet<UOptimusComponentSourceBinding*> Bindings = OwningGraph->GetComponentSourceBindingsForPin(DefaultComponentPin.Get(), InTraversalContext);
130 Если (!Bindings.IsEmpty() && ensure(Bindings.Num() == 1))
132   Возвращает Bindings.Array()[0]
136 Если (const UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(OwningGraph->GetCollectionOwner()))
138   Возвращает Deformer->GetPrimaryComponentBinding()
141 Если (const UOptimusNodeSubGraph* OwningSubGraph = Cast<UOptimusNodeSubGraph>(OwningGraph))
143   Возвращает OwningSubGraph->GetDefaultComponentBinding(InTraversalContext)
146 Возвращает nullptr
```

<a id="sym-57731"></a>

## UOptimusNode_FunctionReference::GetDefaultComponentBindingPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 149 · function

```
UOptimusNodePin * UOptimusNode_FunctionReference::GetDefaultComponentBindingPin() const
```

Возвращает результат DefaultComponentPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает DefaultComponentPin.Get()
```

<a id="sym-57732"></a>

## UOptimusNode_FunctionReference::SetReferencedFunctionGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 154 · function

```
void UOptimusNode_FunctionReference::SetReferencedFunctionGraph(const FOptimusFunctionGraphIdentifier & InGraphIdentifier)
```

Выполняет присваивание FunctionGraphIdentifier из InGraphIdentifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в FunctionGraphIdentifier значение InGraphIdentifier
```

<a id="sym-57733"></a>

## UOptimusNode_FunctionReference::GetReferencedFunctionGraphIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 159 · function

```
const FOptimusFunctionGraphIdentifier & UOptimusNode_FunctionReference::GetReferencedFunctionGraphIdentifier()
```

Границы Ctags · строки 159–162

```
161 Возвращает FunctionGraphIdentifier
```

<a id="sym-57734"></a>

## UOptimusNode_FunctionReference::UpdateDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 164 · function

```
void UOptimusNode_FunctionReference::UpdateDisplayName()
```

AST · строки 164–167

```
166 Вызывает SetDisplayName(GetDisplayName())
```

<a id="sym-57735"></a>

## UOptimusNode_FunctionReference::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 169 · function

```
void UOptimusNode_FunctionReference::PostLoadNodeSpecificData()
```

AST с фрагментами · строки 169–198

```
171 Вызывает Super::PostLoadNodeSpecificData()
173 Объявляет — FOptimusObjectVersion::Type ObjectVersion = static_cast<FOptimusObjectVersion::Type>(GetLinkerCustomVersion(FOptimusObjectVersion::GUID));
174 Если (ObjectVersion < FOptimusObjectVersion::FunctionGraphUseGuid)
176   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!FunctionGraph_DEPRECATED.IsNull())
181   Если (UOptimusFunctionNodeGraph* PartiallyLoadedGraph = FunctionGraph_DEPRECATED.LoadSynchronous())
183     Записывает в FunctionGraphIdentifier.Asset значение PartiallyLoadedGraph->GetTypedOuter<UOptimusDeformer>()
184     Записывает в FunctionGraphIdentifier.Guid значение UOptimusFunctionNodeGraph::GetGuidForGraphWithoutGuid(FunctionGraph_DEPRECATED)
186     Записывает в ResolvedFunctionGraph значение PartiallyLoadedGraph
188     Вызывает FunctionGraph_DEPRECATED.Reset()
191     Вызывает UE_LOGF(LogOptimusCore, Warning ,"Deformer Graph %ls should be resaved to improve loading performance", *GetPackage()->GetName())
192     Вызывает Modify()
196   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-57736"></a>

## UOptimusNode_FunctionReference::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.cpp, строка 200 · function

```
void UOptimusNode_FunctionReference::InitializeTransientData()
```

AST · строки 200–209

```
202 Вызывает Super::InitializeTransientData()
203 Если (!ResolvedFunctionGraph.IsValid())
205   Записывает в ResolvedFunctionGraph значение FunctionGraphIdentifier.Resolve()
208 Вызывает UpdateDisplayName()
```

<a id="sym-57737"></a>

## UOptimusNode_FunctionReference::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 26 · prototype

```
FName UOptimusNode_FunctionReference::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57724)

Комментарий исходника

```
UOptimusNode overrides
```

<a id="sym-57738"></a>

## UOptimusNode_FunctionReference::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 27 · prototype

```
FText UOptimusNode_FunctionReference::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57725)

<a id="sym-57739"></a>

## UOptimusNode_FunctionReference::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 28 · prototype

```
void UOptimusNode_FunctionReference::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57726)

<a id="sym-57740"></a>

## UOptimusNode_FunctionReference::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 31 · prototype

```
FOptimusRoutedNodePin UOptimusNode_FunctionReference::GetPinCounterpart(UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InTraversalContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57727)

Комментарий исходника

```
IOptimusNodePinRouter implementation
```

<a id="sym-57741"></a>

## UOptimusNode_FunctionReference::GetNodeGraphToShow

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 37 · prototype

```
UOptimusNodeGraph * UOptimusNode_FunctionReference::GetNodeGraphToShow()
```

[Разбор связанной реализации](symbols-0058.md#sym-57728)

Комментарий исходника

```
IOptimusNodeGraphProvider
```

<a id="sym-57742"></a>

## UOptimusNode_FunctionReference::GetReferencedSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 40 · prototype

```
UOptimusNodeSubGraph * UOptimusNode_FunctionReference::GetReferencedSubGraph() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57729)

Комментарий исходника

```
IOptimusNodeSubGraphReferencer
```

<a id="sym-57743"></a>

## UOptimusNode_FunctionReference::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 41 · prototype

```
UOptimusComponentSourceBinding * UOptimusNode_FunctionReference::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57730)

<a id="sym-57744"></a>

## UOptimusNode_FunctionReference::GetDefaultComponentBindingPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 42 · prototype

```
UOptimusNodePin * UOptimusNode_FunctionReference::GetDefaultComponentBindingPin() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57731)

<a id="sym-57745"></a>

## UOptimusNode_FunctionReference::SetReferencedFunctionGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 44 · prototype

```
void UOptimusNode_FunctionReference::SetReferencedFunctionGraph(const FOptimusFunctionGraphIdentifier & InGraphIdentifier)
```

[Разбор связанной реализации](symbols-0058.md#sym-57732)

<a id="sym-57746"></a>

## UOptimusNode_FunctionReference::GetReferencedFunctionGraphIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 45 · prototype

```
const FOptimusFunctionGraphIdentifier & UOptimusNode_FunctionReference::GetReferencedFunctionGraphIdentifier()
```

[Разбор связанной реализации](symbols-0058.md#sym-57733)

<a id="sym-57747"></a>

## UOptimusNode_FunctionReference::UpdateDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 46 · prototype

```
void UOptimusNode_FunctionReference::UpdateDisplayName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57734)

<a id="sym-57748"></a>

## UOptimusNode_FunctionReference::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 49 · prototype

```
void UOptimusNode_FunctionReference::PostLoadNodeSpecificData()
```

[Разбор связанной реализации](symbols-0058.md#sym-57735)

<a id="sym-57749"></a>

## UOptimusNode_FunctionReference::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_FunctionReference.h, строка 50 · prototype

```
void UOptimusNode_FunctionReference::InitializeTransientData()
```

[Разбор связанной реализации](symbols-0058.md#sym-57736)

<a id="sym-57750"></a>

## UOptimusNode_GetResource::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetResource.cpp, строка 12 · function

```
int32 UOptimusNode_GetResource::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

AST · строки 12–24

```
14 Если (!InPin || InPin->GetParentPin() != nullptr)
16   Возвращает INDEX_NONE
18 Если (!ensure(GetPins().Contains(InPin)))
20   Возвращает INDEX_NONE
23 Возвращает UOptimusRawBufferDataInterface::GetReadValueInputIndex(EOptimusBufferReadType::Default)
```

<a id="sym-57751"></a>

## UOptimusNode_GetResource::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetResource.cpp, строка 26 · function

```
void UOptimusNode_GetResource::ConstructNode()
```

AST · строки 26–37

```
28 Если (const UOptimusResourceDescription *Res = GetResourceDescription())
31   Вызывает AddPinDirect( GetResourcePinName(0), EOptimusNodePinDirection::Output, Res->DataDomain, Res->DataType)
```

<a id="sym-57752"></a>

## UOptimusNode_GetResource::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetResource.h, строка 20 · prototype

```
int32 UOptimusNode_GetResource::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57750)

Комментарий исходника

```
IOptimusDataInterfaceProvider implementations
```

<a id="sym-57753"></a>

## UOptimusNode_GetResource::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetResource.h, строка 23 · prototype

```
void UOptimusNode_GetResource::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57751)

<a id="sym-57754"></a>

## UOptimusNode_GetVariable::PreDuplicateRequirementActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 19 · function

```
void UOptimusNode_GetVariable::PreDuplicateRequirementActions(const UOptimusNodeGraph * InTargetGraph,FOptimusCompoundAction * InCompoundAction)
```

AST · строки 19–59

```
24 Если (DuplicationInfo.VariableName.IsNone())
26   Завершает вызов без значения
30 Объявляет — UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(InTargetGraph->GetCollectionRoot());
32 Перебор — for (const UOptimusVariableDescription* ExistingVariableDesc: Deformer->GetVariables())
34   Если (ExistingVariableDesc->VariableName == DuplicationInfo.VariableName && ExistingVariableDesc->DataType == DuplicationInfo.DataType)
38     Завершает вызов без значения
43 Объявляет — bool bFoundDuplicate = false;
44 Тело цикла — do
46   Записывает в bFoundDuplicate значение false
47   Перебор — for (const UOptimusVariableDescription* ExistingVariableDesc: Deformer->GetVariables())
49     Если (ExistingVariableDesc->VariableName == DuplicationInfo.VariableName)
51       Вызывает DuplicationInfo.VariableName.SetNumber(DuplicationInfo.VariableName.GetNumber() + 1)
52       Записывает в bFoundDuplicate значение true
44 Условие продолжения — (bFoundDuplicate)
58 Вызывает InCompoundAction->AddSubAction<FOptimusVariableAction_AddVariable>(DuplicationInfo.DataType, DuplicationInfo.VariableName)
```

<a id="sym-57755"></a>

## UOptimusNode_GetVariable::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 62 · function

```
void UOptimusNode_GetVariable::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 62–108

```
64 Вызывает Super::PostDuplicate(DuplicateMode)
66 Если (!GetOwningGraph())
68   Завершает вызов без значения
71 Объявляет — const UOptimusDeformer* NewDescOwner = Cast<UOptimusDeformer>(GetOwningGraph()->GetCollectionRoot());
72 Если (!NewDescOwner)
74   Завершает вызов без значения
77 Если (VariableDesc.IsValid())
79   Объявляет — const UOptimusDeformer* OldDescOwner = VariableDesc->GetOwningDeformer();
82   Если (OldDescOwner == NewDescOwner)
84     Завершает вызов без значения
88   Записывает в VariableDesc значение NewDescOwner->ResolveVariable(VariableDesc->GetFName())
90 Иначе
90   Если (!DuplicationInfo.VariableName.IsNone())
94     Записывает в VariableDesc значение NewDescOwner->ResolveVariable(DuplicationInfo.VariableName)
96     Если (VariableDesc.IsValid())
100       Вызывает check(GetPins().IsEmpty())
101       Вызывает ConstructNode()
105     Записывает в DuplicationInfo значение FOptimusNode_GetVariable_DuplicationInfo()
```

<a id="sym-57756"></a>

## UOptimusNode_GetVariable::ExportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 111 · function

```
void UOptimusNode_GetVariable::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 111–125

```
113 Если (const UOptimusVariableDescription* Var = VariableDesc.Get())
115   Вызывает Out.Logf(TEXT("%sCustomProperties VariableDefinition Name=\"%s\" Type=%s"), FCString::Spc(Indent), *Var->VariableName.ToString(), *Var->DataType->TypeName.ToString())
118   Если (Var->DefaultValueStruct.IsInitialized())
120     Объявляет — FString ValueStr = Var->DefaultValueStruct.GetValueAsString();
121     Вызывает Out.Logf(TEXT(" DefaultValue=\"%s\""), *ValueStr.ReplaceCharWithEscapedChar())
123   Вызывает Out.Logf(TEXT("\n"))
```

<a id="sym-57757"></a>

## UOptimusNode_GetVariable::ImportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 128 · function

```
void UOptimusNode_GetVariable::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST · строки 128–159

```
130 Если (FParse::Command(&SourceText, TEXT("VariableDefinition")))
132   Объявляет — FName VariableName;
133   Если (!FParse::Value(SourceText, TEXT("Name="), VariableName))
135     Завершает вызов без значения
138   Объявляет — FName DataTypeName;
139   Если (!FParse::Value(SourceText, TEXT("Type="), DataTypeName))
141     Завершает вызов без значения
144   Объявляет — const FOptimusDataTypeRef DataType = FOptimusDataTypeRegistry::Get().FindType(DataTypeName);
145   Если (!DataType.IsValid())
147     Завершает вызов без значения
150   Записывает в DuplicationInfo.VariableName значение VariableName
151   Записывает в DuplicationInfo.DataType значение DataType
153   Если (FParse::Value(SourceText, TEXT("DefaultValue="), DuplicationInfo.DefaultValue))
156     Вызывает DuplicationInfo.DefaultValue.ReplaceEscapedCharWithCharInline()
```

<a id="sym-57758"></a>

## UOptimusNode_GetVariable::SetVariableDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 162 · function

```
void UOptimusNode_GetVariable::SetVariableDescription(UOptimusVariableDescription * InVariableDesc)
```

AST · строки 162–177

```
164 Если (!ensure(InVariableDesc))
166   Завершает вызов без значения
169 Если (!EnumHasAnyFlags(InVariableDesc->DataType->UsageFlags, EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::Property))
171   Вызывает UE_LOGF(LogOptimusCore, Error, "Data type '%ls' is not usable in a variable", *InVariableDesc->DataType->TypeName.ToString())
173   Завершает вызов без значения
176 Записывает в VariableDesc значение InVariableDesc
```

<a id="sym-57759"></a>

## UOptimusNode_GetVariable::GetVariableDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 180 · function

```
UOptimusVariableDescription * UOptimusNode_GetVariable::GetVariableDescription() const
```

Возвращает результат VariableDesc.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает VariableDesc.Get()
```

<a id="sym-57760"></a>

## UOptimusNode_GetVariable::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 186 · function

```
TOptional<FText> UOptimusNode_GetVariable::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 186–195

```
188 Объявляет — const UOptimusVariableDescription* VariableDescription = GetVariableDescription();
189 Если (!VariableDescription)
191   Возвращает LOCTEXT("NoDescriptor", "No variable descriptor set on this node")
194 Возвращает {}
```

<a id="sym-57761"></a>

## UOptimusNode_GetVariable::GetValueIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 197 · function

```
FOptimusValueIdentifier UOptimusNode_GetVariable::GetValueIdentifier() const
```

AST · строки 197–205

```
199 Если (const UOptimusVariableDescription* Var = VariableDesc.Get())
201   Возвращает {EOptimusValueType::Variable, Var->VariableName}
204 Возвращает {}
```

<a id="sym-57762"></a>

## UOptimusNode_GetVariable::GetValueDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 208 · function

```
FOptimusDataTypeRef UOptimusNode_GetVariable::GetValueDataType() const
```

AST · строки 208–216

```
210 Если (const UOptimusVariableDescription* Var = VariableDesc.Get())
212   Возвращает Var->DataType
215 Возвращает {}
```

<a id="sym-57763"></a>

## UOptimusNode_GetVariable::GetValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 218 · function

```
FOptimusValueContainerStruct UOptimusNode_GetVariable::GetValue() const
```

AST · строки 218–226

```
220 Если (const UOptimusVariableDescription* Var = VariableDesc.Get())
222   Возвращает Var->DefaultValueStruct
225 Возвращает {}
```

<a id="sym-57764"></a>

## UOptimusNode_GetVariable::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.cpp, строка 229 · function

```
void UOptimusNode_GetVariable::ConstructNode()
```

AST · строки 229–239

```
231 Если (const UOptimusVariableDescription *Var = VariableDesc.Get())
233   Вызывает AddPinDirect( Var->VariableName, EOptimusNodePinDirection::Output, {}, Var->DataType)
```

<a id="sym-57765"></a>

## UOptimusNode_GetVariable::SetVariableDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 44 · prototype

```
void UOptimusNode_GetVariable::SetVariableDescription(UOptimusVariableDescription * InVariableDesc)
```

[Разбор связанной реализации](symbols-0058.md#sym-57758)

<a id="sym-57766"></a>

## UOptimusNode_GetVariable::GetVariableDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 46 · prototype

```
UOptimusVariableDescription * UOptimusNode_GetVariable::GetVariableDescription() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57759)

<a id="sym-57767"></a>

## UOptimusNode_GetVariable::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 49 · function

```
FName UOptimusNode_GetVariable::GetNodeCategory() const
```

AST · строки 49–52

```
51 Возвращает CategoryName::Variables
```

<a id="sym-57768"></a>

## UOptimusNode_GetVariable::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 54 · prototype

```
TOptional<FText> UOptimusNode_GetVariable::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57760)

<a id="sym-57769"></a>

## UOptimusNode_GetVariable::GetValueIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 57 · prototype

```
FOptimusValueIdentifier UOptimusNode_GetVariable::GetValueIdentifier() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57761)

Комментарий исходника

```
IOptimusValueProvider overrides
```

<a id="sym-57770"></a>

## UOptimusNode_GetVariable::GetValueDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 58 · prototype

```
FOptimusDataTypeRef UOptimusNode_GetVariable::GetValueDataType() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57762)

<a id="sym-57771"></a>

## UOptimusNode_GetVariable::GetValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 59 · prototype

```
FOptimusValueContainerStruct UOptimusNode_GetVariable::GetValue() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57763)

<a id="sym-57772"></a>

## UOptimusNode_GetVariable::GetOutputPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 62 · function

```
EOptimusPinMutability UOptimusNode_GetVariable::GetOutputPinMutability(const UOptimusNodePin * InPin) const
```

AST · строки 62–62

```
62 Возвращает EOptimusPinMutability::Mutable
```

<a id="sym-57773"></a>

## UOptimusNode_GetVariable::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 65 · prototype

```
void UOptimusNode_GetVariable::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57764)

<a id="sym-57774"></a>

## UOptimusNode_GetVariable::PreDuplicateRequirementActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 67 · prototype

```
void UOptimusNode_GetVariable::PreDuplicateRequirementActions(const UOptimusNodeGraph * InTargetGraph,FOptimusCompoundAction * InCompoundAction)
```

[Разбор связанной реализации](symbols-0058.md#sym-57754)

<a id="sym-57775"></a>

## UOptimusNode_GetVariable::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 70 · prototype

```
void UOptimusNode_GetVariable::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0058.md#sym-57755)

Комментарий исходника

```
UObject overrides
```

<a id="sym-57776"></a>

## UOptimusNode_GetVariable::ExportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 71 · prototype

```
void UOptimusNode_GetVariable::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57756)

<a id="sym-57777"></a>

## UOptimusNode_GetVariable::ImportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GetVariable.h, строка 72 · prototype

```
void UOptimusNode_GetVariable::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0058.md#sym-57757)

<a id="sym-57778"></a>

## UOptimusNode_GraphTerminal::UOptimusNode_GraphTerminal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 22 · function

```
UOptimusNode_GraphTerminal::UOptimusNode_GraphTerminal()
```

Передаёт управление EnableDynamicPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает EnableDynamicPins()
```

<a id="sym-57779"></a>

## UOptimusNode_GraphTerminal::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 27 · function

```
FText UOptimusNode_GraphTerminal::GetDisplayName() const
```

AST · строки 27–39

```
29 Выбор ветви — switch(TerminalType)
31   Ветка EOptimusTerminalType::Entry
32     Возвращает LOCTEXT("TerminalType_Entry", "Entry")
33   Ветка EOptimusTerminalType::Return
34     Возвращает LOCTEXT("TerminalType_Return", "Return")
35   Ветка EOptimusTerminalType::Unknown
36     Вызывает checkNoEntry()
38 Возвращает FText()
```

<a id="sym-57780"></a>

## UOptimusNode_GraphTerminal::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 42 · function

```
void UOptimusNode_GraphTerminal::ConstructNode()
```

AST · строки 42–79

```
44 Объявляет — UOptimusNodeSubGraph* Graph = OwningGraph.Get();
45 Если (!ensure(Graph))
47   Завершает вызов без значения
50 Выбор ветви — switch(TerminalType)
52   Ветка EOptimusTerminalType::Entry
54     Объявляет — const FOptimusDataTypeRegistry& TypeRegistry = FOptimusDataTypeRegistry::Get();
55     Объявляет — FOptimusDataTypeRef ComponentSourceType = TypeRegistry.FindType(*UOptimusComponentSourceBinding::StaticClass());
57     Записывает в DefaultComponentPin значение AddPinDirect(UOptimusNodeSubGraph::GraphDefaultComponentPinName, EOptimusNodePinDirection::Output, {}, ComponentSourceType)
61     Перебор — for (const FOptimusParameterBinding& Binding: Graph->InputBindings)
63       Вызывает AddPinDirect(Binding, EOptimusNodePinDirection::Output)
66     Выходит из ближайшего цикла или switch — break;
67   Ветка EOptimusTerminalType::Return
70     Перебор — for (const FOptimusParameterBinding& Binding: Graph->OutputBindings)
72       Вызывает AddPinDirect(Binding, EOptimusNodePinDirection::Input)
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EOptimusTerminalType::Unknown
77     Вызывает checkNoEntry()
```

<a id="sym-57781"></a>

## UOptimusNode_GraphTerminal::BeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 83 · function

```
void UOptimusNode_GraphTerminal::BeginDestroy()
```

AST · строки 83–88

```
85 Вызывает Super::BeginDestroy()
87 Вызывает UnsubscribeFromOwningGraph()
```

<a id="sym-57782"></a>

## UOptimusNode_GraphTerminal::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 91 · function

```
FOptimusRoutedNodePin UOptimusNode_GraphTerminal::GetPinCounterpart(UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InTraversalContext) const
```

AST · строки 91–119

```
96 Если (!InNodePin || InNodePin->GetOwningNode() != this)
98   Возвращает {}
101 Если (InTraversalContext.ReferenceNesting.IsEmpty())
103   Возвращает {}
106 Объявляет — const UOptimusNode* CounterpartNode = Cast<const UOptimusNode>(InTraversalContext.ReferenceNesting.Last());
107 Если (!ensure(CounterpartNode))
109   Возвращает {}
112 Объявляет — FOptimusRoutedNodePin Result{ CounterpartNode->FindPinFromPath(InNodePin->GetPinNamePath()), InTraversalContext };
116 Вызывает Result.TraversalContext.ReferenceNesting.Pop()
118 Возвращает Result
```

<a id="sym-57783"></a>

## UOptimusNode_GraphTerminal::GetObjectToShowWhenSelected

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 121 · function

```
UObject * UOptimusNode_GraphTerminal::GetObjectToShowWhenSelected() const
```

Возвращает результат OwningGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает OwningGraph.Get()
```

<a id="sym-57784"></a>

## UOptimusNode_GraphTerminal::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 126 · function

```
UOptimusComponentSourceBinding * UOptimusNode_GraphTerminal::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

AST · строки 126–143

```
128 Если (!ensure(DefaultComponentPin.IsValid()))
130   Возвращает nullptr
133 Объявляет — const FOptimusRoutedNodePin PinCounterpart = GetPinCounterpart(DefaultComponentPin.Get(), InTraversalContext);
135 Если (!PinCounterpart.NodePin)
137   Возвращает nullptr
140 Объявляет — const IOptimusNodeSubGraphReferencer* ReferenceNode = CastChecked<IOptimusNodeSubGraphReferencer>(PinCounterpart.NodePin->GetOwningNode());
142 Возвращает ReferenceNode->GetDefaultComponentBinding(PinCounterpart.TraversalContext)
```

<a id="sym-57785"></a>

## UOptimusNode_GraphTerminal::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 145 · function

```
void UOptimusNode_GraphTerminal::InitializeTransientData()
```

AST · строки 145–149

```
147 Записывает в OwningGraph значение Cast<UOptimusNodeSubGraph>(GetOwningGraph())
148 Вызывает SubscribeToOwningGraph()
```

<a id="sym-57786"></a>

## UOptimusNode_GraphTerminal::SubscribeToOwningGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 151 · function

```
void UOptimusNode_GraphTerminal::SubscribeToOwningGraph()
```

AST · строки 151–163

```
153 Если (ensure(OwningGraph.IsValid()) && ensure(!OwningGraph->GetOnBindingArrayPasted().IsBoundToObject(this)))
155   Вызывает OwningGraph->GetOnBindingArrayPasted().AddUObject(this, &UOptimusNode_GraphTerminal::RecreateBindingPins)
156   Вызывает OwningGraph->GetOnBindingValueChanged().AddUObject(this, &UOptimusNode_GraphTerminal::SyncPinsToBindings)
157   Вызывает OwningGraph->GetOnBindingArrayItemAdded().AddUObject(this, &UOptimusNode_GraphTerminal::AddPinForNewBinding)
158   Вызывает OwningGraph->GetOnBindingArrayItemRemoved().AddUObject(this, &UOptimusNode_GraphTerminal::RemoveStalePins)
159   Вызывает OwningGraph->GetOnBindingArrayCleared().AddUObject(this, &UOptimusNode_GraphTerminal::RemoveStalePins)
160   Вызывает OwningGraph->GetOnBindingArrayItemMoved().AddUObject(this, &UOptimusNode_GraphTerminal::OnBindingMoved)
```

<a id="sym-57787"></a>

## UOptimusNode_GraphTerminal::UnsubscribeFromOwningGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 165 · function

```
void UOptimusNode_GraphTerminal::UnsubscribeFromOwningGraph() const
```

AST · строки 165–178

```
169 Если (OwningGraph.IsValid())
171   Вызывает OwningGraph->GetOnBindingArrayPasted().RemoveAll(this)
172   Вызывает OwningGraph->GetOnBindingValueChanged().RemoveAll(this)
173   Вызывает OwningGraph->GetOnBindingArrayItemAdded().RemoveAll(this)
174   Вызывает OwningGraph->GetOnBindingArrayItemRemoved().RemoveAll(this)
175   Вызывает OwningGraph->GetOnBindingArrayCleared().RemoveAll(this)
176   Вызывает OwningGraph->GetOnBindingArrayItemMoved().RemoveAll(this)
```

<a id="sym-57788"></a>

## UOptimusNode_GraphTerminal::GetBindingPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 180 · function

```
TArray<UOptimusNodePin * > UOptimusNode_GraphTerminal::GetBindingPins()
```

AST · строки 180–196

```
182 Если (TerminalType == EOptimusTerminalType::Entry)
184   Объявляет — TArray<UOptimusNodePin*> BindingPins = GetPinsByDirection(EOptimusNodePinDirection::Output, false);
186   Вызывает BindingPins.RemoveAt(0)
188   Возвращает BindingPins
190 Иначе
190   Если (TerminalType == EOptimusTerminalType::Return)
192     Возвращает GetPinsByDirection(EOptimusNodePinDirection::Input, false)
195 Возвращает {}
```

<a id="sym-57789"></a>

## UOptimusNode_GraphTerminal::AddPinForNewBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 198 · function

```
void UOptimusNode_GraphTerminal::AddPinForNewBinding(FName InBindingArrayPropertyName)
```

AST · строки 198–219

```
200 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
201 Объявляет — EOptimusNodePinDirection NewPinDirection = EOptimusNodePinDirection::Unknown;
203 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName && TerminalType == EOptimusTerminalType::Entry)
205   Записывает в BindingArrayPtr значение &OwningGraph->InputBindings
206   Записывает в NewPinDirection значение EOptimusNodePinDirection::Output
208 Иначе
208   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName && TerminalType == EOptimusTerminalType::Return)
210     Записывает в BindingArrayPtr значение &OwningGraph->OutputBindings
211     Записывает в NewPinDirection значение EOptimusNodePinDirection::Input
214 Если (BindingArrayPtr)
216   Вызывает check(BindingArrayPtr->Num() > 0)
217   Вызывает AddPin(BindingArrayPtr->Last(), NewPinDirection, nullptr)
```

<a id="sym-57790"></a>

## UOptimusNode_GraphTerminal::RemoveStalePins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 221 · function

```
void UOptimusNode_GraphTerminal::RemoveStalePins(FName InBindingArrayPropertyName)
```

AST · строки 221–248

```
223 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
224 Объявляет — TArray<UOptimusNodePin*> PinsToCheck = GetBindingPins();
225 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName && TerminalType == EOptimusTerminalType::Entry)
227   Записывает в BindingArrayPtr значение &OwningGraph->InputBindings
229 Иначе
229   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName && TerminalType == EOptimusTerminalType::Return)
231     Записывает в BindingArrayPtr значение &OwningGraph->OutputBindings
234 Если (BindingArrayPtr)
236   Перебор — for (UOptimusNodePin* Pin : PinsToCheck)
238     Объявляет — int32 Index = BindingArrayPtr->IndexOfByPredicate([ PinName = Pin->GetFName()](const FOptimusParameterBinding& InBinding){ return InBinding.Name == PinName; });
242     Если (Index == INDEX_NONE)
244       Вызывает RemovePin(Pin)
```

<a id="sym-57791"></a>

## UOptimusNode_GraphTerminal::RemoveStalePins::__anonf60a65ca0102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 238 · function

```
UOptimusNode_GraphTerminal::RemoveStalePins::__anonf60a65ca0102(const FOptimusParameterBinding& InBinding)
```

Лямбда AST · строки 238–240

```
238 Захват лямбды — [ PinName = Pin->GetFName()]
239 Возвращает InBinding.Name == PinName
```

<a id="sym-57792"></a>

## UOptimusNode_GraphTerminal::OnBindingMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 250 · function

```
void UOptimusNode_GraphTerminal::OnBindingMoved(FName InBindingArrayPropertyName)
```

AST · строки 250–296

```
252 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
253 Объявляет — TArray<UOptimusNodePin*> PinsToCheck = GetBindingPins();
254 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName && TerminalType == EOptimusTerminalType::Entry)
256   Записывает в BindingArrayPtr значение &OwningGraph->InputBindings
258 Иначе
258   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName && TerminalType == EOptimusTerminalType::Return)
260     Записывает в BindingArrayPtr значение &OwningGraph->OutputBindings
263 Если (BindingArrayPtr)
265   Объявляет — TArray<FName> PinNames;
267   Перебор — for (UOptimusNodePin* Pin : PinsToCheck)
269     Вызывает PinNames.Add(Pin->GetFName())
272   Объявляет — TArray<FName> BindingNames;
273   Перебор — for (const FOptimusParameterBinding& Binding : *BindingArrayPtr)
275     Вызывает BindingNames.Add(Binding.Name)
278   Объявляет — FName PinName;
279   Объявляет — FName NextPinName;
280   Если (Optimus::FindMovedItemInNameArray(PinNames, BindingNames, PinName, NextPinName))
282     Объявляет — const int32 PinIndex = PinsToCheck.IndexOfByPredicate([PinName](const UOptimusNodePin* InPin) { return InPin->GetFName() == PinName; });
287     Объявляет — const int32 NextPinIndex = NextPinName == NAME_None ? INDEX_NONE : PinsToCheck.IndexOfByPredicate([NextPinName](const UOptimusNodePin* InPin) { return InPin->GetFName() == NextPinName; });
293     Вызывает MovePin(PinsToCheck[PinIndex], NextPinIndex != INDEX_NONE ? PinsToCheck[NextPinIndex] : nullptr)
```

<a id="sym-57793"></a>

## UOptimusNode_GraphTerminal::OnBindingMoved::__anonf60a65ca0202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 283 · function

```
UOptimusNode_GraphTerminal::OnBindingMoved::__anonf60a65ca0202(const UOptimusNodePin* InPin)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [PinName]
284 Возвращает InPin->GetFName() == PinName
```

<a id="sym-57794"></a>

## UOptimusNode_GraphTerminal::OnBindingMoved::__anonf60a65ca0302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 289 · function

```
UOptimusNode_GraphTerminal::OnBindingMoved::__anonf60a65ca0302(const UOptimusNodePin* InPin)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [NextPinName]
290 Возвращает InPin->GetFName() == NextPinName
```

<a id="sym-57795"></a>

## UOptimusNode_GraphTerminal::RecreateBindingPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 298 · function

```
void UOptimusNode_GraphTerminal::RecreateBindingPins(FName InBindingArrayPropertyName)
```

AST · строки 298–327

```
300 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
301 Объявляет — EOptimusNodePinDirection NewPinDirection = EOptimusNodePinDirection::Unknown;
302 Объявляет — TArray<UOptimusNodePin*> PinsToRemove = GetBindingPins();
304 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName && TerminalType == EOptimusTerminalType::Entry)
306   Записывает в BindingArrayPtr значение &OwningGraph->InputBindings
307   Записывает в NewPinDirection значение EOptimusNodePinDirection::Output
309 Иначе
309   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName && TerminalType == EOptimusTerminalType::Return)
311     Записывает в BindingArrayPtr значение &OwningGraph->OutputBindings
312     Записывает в NewPinDirection значение EOptimusNodePinDirection::Input
315 Если (BindingArrayPtr)
317   Перебор — for (UOptimusNodePin* Pin : PinsToRemove)
319     Вызывает RemovePin(Pin)
322   Перебор — for (const FOptimusParameterBinding& Binding : *BindingArrayPtr)
324     Вызывает AddPin(Binding, NewPinDirection, nullptr)
```

<a id="sym-57796"></a>

## UOptimusNode_GraphTerminal::SyncPinsToBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.cpp, строка 329 · function

```
void UOptimusNode_GraphTerminal::SyncPinsToBindings(FName InBindingArrayPropertyName)
```

AST · строки 329–364

```
331 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
333 Объявляет — TArray<UOptimusNodePin*> BindingPins = GetBindingPins();
334 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName && TerminalType == EOptimusTerminalType::Entry)
336   Записывает в BindingArrayPtr значение &OwningGraph->InputBindings
338 Иначе
338   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName && TerminalType == EOptimusTerminalType::Return)
340     Записывает в BindingArrayPtr значение &OwningGraph->OutputBindings
343 Если (BindingArrayPtr)
345   Вызывает check(BindingArrayPtr->Num() == BindingPins.Num())
346   Цикл — for (int32 Index = 0 ; Index < BindingArrayPtr->Num(); Index++)
348     Объявляет — UOptimusNodePin* BindingPin = BindingPins[Index];
349     Объявляет — const FOptimusParameterBinding& Binding = (*BindingArrayPtr)[Index];
350     Если (BindingPin->GetFName() != Binding.Name)
352       Вызывает SetPinName(BindingPin, Binding.Name)
354     Если (BindingPin->GetDataType() != Binding.DataType.Resolve())
356       Вызывает SetPinDataType(BindingPin, Binding.DataType)
358     Если (BindingPin->GetDataDomain() != Binding.DataDomain)
360       Вызывает SetPinDataDomain(BindingPin, Binding.DataDomain)
```

<a id="sym-57797"></a>

## UOptimusNode_GraphTerminal::UOptimusNode_GraphTerminal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 38 · prototype

```
UOptimusNode_GraphTerminal::UOptimusNode_GraphTerminal()
```

[Разбор связанной реализации](symbols-0058.md#sym-57778)

<a id="sym-57798"></a>

## UOptimusNode_GraphTerminal::CanUserDeleteNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 41 · function

```
bool UOptimusNode_GraphTerminal::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-57799"></a>

## UOptimusNode_GraphTerminal::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 42 · function

```
FName UOptimusNode_GraphTerminal::GetNodeCategory() const
```

AST · строки 42–42

```
42 Возвращает NAME_None
```

<a id="sym-57800"></a>

## UOptimusNode_GraphTerminal::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 43 · prototype

```
FText UOptimusNode_GraphTerminal::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57779)

<a id="sym-57801"></a>

## UOptimusNode_GraphTerminal::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 44 · prototype

```
void UOptimusNode_GraphTerminal::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57780)

<a id="sym-57802"></a>

## UOptimusNode_GraphTerminal::BeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 47 · prototype

```
void UOptimusNode_GraphTerminal::BeginDestroy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57781)

Комментарий исходника

```
UObject overrides
```

<a id="sym-57803"></a>

## UOptimusNode_GraphTerminal::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 50 · prototype

```
FOptimusRoutedNodePin UOptimusNode_GraphTerminal::GetPinCounterpart(UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InTraversalContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57782)

Комментарий исходника

```
IOptimusNodePinRouter implementation
```

<a id="sym-57804"></a>

## UOptimusNode_GraphTerminal::GetObjectToShowWhenSelected

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 56 · prototype

```
UObject * UOptimusNode_GraphTerminal::GetObjectToShowWhenSelected() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57783)

Комментарий исходника

```
IOptimusAlternativeSelectedObjectProvider
```

<a id="sym-57805"></a>

## UOptimusNode_GraphTerminal::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 58 · prototype

```
UOptimusComponentSourceBinding * UOptimusNode_GraphTerminal::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57784)

<a id="sym-57806"></a>

## UOptimusNode_GraphTerminal::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 64 · prototype

```
void UOptimusNode_GraphTerminal::InitializeTransientData()
```

[Разбор связанной реализации](symbols-0058.md#sym-57785)

<a id="sym-57807"></a>

## UOptimusNode_GraphTerminal::SubscribeToOwningGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 65 · prototype

```
void UOptimusNode_GraphTerminal::SubscribeToOwningGraph()
```

[Разбор связанной реализации](symbols-0058.md#sym-57786)

<a id="sym-57808"></a>

## UOptimusNode_GraphTerminal::UnsubscribeFromOwningGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 67 · prototype

```
void UOptimusNode_GraphTerminal::UnsubscribeFromOwningGraph() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57787)

<a id="sym-57809"></a>

## UOptimusNode_GraphTerminal::GetBindingPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 68 · prototype

```
TArray<UOptimusNodePin * > UOptimusNode_GraphTerminal::GetBindingPins()
```

[Разбор связанной реализации](symbols-0058.md#sym-57788)

<a id="sym-57810"></a>

## UOptimusNode_GraphTerminal::AddPinForNewBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 70 · prototype

```
void UOptimusNode_GraphTerminal::AddPinForNewBinding(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57789)

<a id="sym-57811"></a>

## UOptimusNode_GraphTerminal::RemoveStalePins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 71 · prototype

```
void UOptimusNode_GraphTerminal::RemoveStalePins(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57790)

<a id="sym-57812"></a>

## UOptimusNode_GraphTerminal::OnBindingMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 72 · prototype

```
void UOptimusNode_GraphTerminal::OnBindingMoved(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57792)

<a id="sym-57813"></a>

## UOptimusNode_GraphTerminal::RecreateBindingPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 73 · prototype

```
void UOptimusNode_GraphTerminal::RecreateBindingPins(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57795)

<a id="sym-57814"></a>

## UOptimusNode_GraphTerminal::SyncPinsToBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_GraphTerminal.h, строка 74 · prototype

```
void UOptimusNode_GraphTerminal::SyncPinsToBindings(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57796)

<a id="sym-57815"></a>

## GetHiddenPinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 16 · function

```
FName GetHiddenPinName(FName InBindingName)
```

AST · строки 16–19

```
18 Возвращает *(TEXT("(Hidden)") + InBindingName.ToString())
```

<a id="sym-57816"></a>

## UOptimusNode_LoopTerminal::UOptimusNode_LoopTerminal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 21 · function

```
UOptimusNode_LoopTerminal::UOptimusNode_LoopTerminal()
```

Передаёт управление EnableDynamicPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает EnableDynamicPins()
```

<a id="sym-57817"></a>

## UOptimusNode_LoopTerminal::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 26 · function

```
void UOptimusNode_LoopTerminal::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 26–60

```
28 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
30 Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet)
32   Если (CastField<FArrayProperty>(PropertyChangedEvent.Property) && PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.GetPropertyName().ToString()) == INDEX_NONE)
35     Вызывает PropertyArrayPasted(PropertyChangedEvent)
37   Иначе
39     Вызывает PropertyValueChanged(PropertyChangedEvent)
43 Иначе
43   Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayAdd)
45     Вызывает PropertyArrayItemAdded(PropertyChangedEvent)
47   Иначе
47     Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayRemove)
49       Вызывает PropertyArrayItemRemoved(PropertyChangedEvent)
51     Иначе
51       Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayClear)
53         Вызывает PropertyArrayCleared(PropertyChangedEvent)
55       Иначе
55         Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayMove)
57           Вызывает PropertyArrayItemMoved(PropertyChangedEvent)
```

<a id="sym-57818"></a>

## UOptimusNode_LoopTerminal::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 64 · function

```
FText UOptimusNode_LoopTerminal::GetDisplayName() const
```

AST · строки 64–76

```
66 Выбор ветви — switch(TerminalType)
68   Ветка EOptimusTerminalType::Entry
69     Возвращает LOCTEXT("LoopTerminalType_Entry", "Loop Entry")
70   Ветка EOptimusTerminalType::Return
71     Возвращает LOCTEXT("LoopTerminalType_Return", "Loop Return")
72   Ветка EOptimusTerminalType::Unknown
73     Вызывает checkNoEntry()
75 Возвращает FText()
```

<a id="sym-57819"></a>

## UOptimusNode_LoopTerminal::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 79 · function

```
void UOptimusNode_LoopTerminal::ConstructNode()
```

AST · строки 79–91

```
81 Вызывает check(GetPins().IsEmpty())
83 Если (TerminalType == EOptimusTerminalType::Entry)
85   Объявляет — FOptimusDataTypeHandle UintType = FOptimusDataTypeRegistry::Get().FindType(*FUInt32Property::StaticClass());
86   Записывает в IndexPin значение AddPinDirect(TEXT("Index"), EOptimusNodePinDirection::Output, FOptimusDataDomain(), UintType)
87   Записывает в CountPin значение AddPinDirect(TEXT("Count"), EOptimusNodePinDirection::Output, FOptimusDataDomain(), UintType)
90 Вызывает PinPairInfos.Reset()
```

<a id="sym-57820"></a>

## UOptimusNode_LoopTerminal::ValidateConnection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 93 · function

```
bool UOptimusNode_LoopTerminal::ValidateConnection(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason) const
```

AST · строки 93–111

```
95 Если (InThisNodesPin.GetDirection() == EOptimusNodePinDirection::Input)
97   Если (TerminalType == EOptimusTerminalType::Entry)
99     Если (InOtherNodesPin.GetOwningNode() == GetOtherTerminal())
101       Если (OutReason)
103         Записывает в *OutReason значение TEXT("Cannot connect output of return terminal to input of entry terminal")
105       Возвращает false
110 Возвращает true
```

<a id="sym-57821"></a>

## UOptimusNode_LoopTerminal::GetAvailableAdderPinActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 113 · function

```
TArray<IOptimusNodeAdderPinProvider::FAdderPinAction> UOptimusNode_LoopTerminal::GetAvailableAdderPinActions(const UOptimusNodePin * InSourcePin,EOptimusNodePinDirection InNewPinDirection,FString * OutReason) const
```

AST · строки 113–130

```
116 Если (InSourcePin->GetDataDomain().IsSingleton())
118   Если (OutReason)
120     Записывает в *OutReason значение TEXT("Can't add parameter pin ")
123   Возвращает {}
126 Объявляет — FAdderPinAction Action;
127 Записывает в Action.bCanAutoLink значение InSourcePin->GetDirection() != InNewPinDirection
128 Записывает в Action.NewPinDirection значение InNewPinDirection
129 Возвращает {Action}
```

<a id="sym-57822"></a>

## UOptimusNode_LoopTerminal::TryAddPinFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 132 · function

```
TArray<UOptimusNodePin * > UOptimusNode_LoopTerminal::TryAddPinFromPin(const FAdderPinAction & InSelectedAction,UOptimusNodePin * InSourcePin,FName InNameToUse)
```

AST · строки 132–168

```
134 Объявляет — FOptimusParameterBinding Binding;
135 Записывает в Binding.Name значение InNameToUse
136 Записывает в Binding.DataType значение {InSourcePin->GetDataType()}
137 Записывает в Binding.DataDomain значение InSourcePin->GetDataDomain()
139 Вызывает SanitizeBinding(Binding, NAME_None)
141 Вызывает check(GetLoopInfo())
142 Вызывает GetLoopInfo()->Bindings.InnerArray.Add(Binding)
144 Объявляет — TArray<UOptimusNodePin*> AddedPins = GetTerminalByType(EOptimusTerminalType::Entry)->AddPinPairsDirect(Binding);
145 Вызывает AddedPins.Append(GetTerminalByType(EOptimusTerminalType::Return)->AddPinPairsDirect(Binding))
148 Если (TerminalType == EOptimusTerminalType::Entry)
150   Если (InSelectedAction.NewPinDirection == EOptimusNodePinDirection::Input)
152     Вызывает AddedPins.Swap(0, 3)
154   Иначе
156     Вызывает AddedPins.Swap(1, 3)
159 Иначе
161   Если (InSelectedAction.NewPinDirection == EOptimusNodePinDirection::Input)
163     Вызывает AddedPins.Swap(2, 3)
167 Возвращает AddedPins
```

<a id="sym-57823"></a>

## UOptimusNode_LoopTerminal::RemoveAddedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 170 · function

```
bool UOptimusNode_LoopTerminal::RemoveAddedPins(TConstArrayView<UOptimusNodePin * > InAddedPinsToRemove)
```

AST · строки 170–190

```
172 Если (!ensure(!InAddedPinsToRemove.IsEmpty()))
174   Возвращает false
177 Объявляет — int32 PairIndex = GetPairIndex(InAddedPinsToRemove[0]);
179 Если (!ensure(PairIndex != INDEX_NONE))
181   Возвращает false
184 Вызывает GetTerminalByType(EOptimusTerminalType::Entry)->RemovePinPairDirect(PairIndex)
185 Вызывает GetTerminalByType(EOptimusTerminalType::Return)->RemovePinPairDirect(PairIndex)
186 Вызывает check(GetLoopInfo())
187 Вызывает GetLoopInfo()->Bindings.InnerArray.RemoveAt(PairIndex)
187 Операция — ;
189 Возвращает true
```

<a id="sym-57824"></a>

## UOptimusNode_LoopTerminal::IsPinNameHidden

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 192 · function

```
bool UOptimusNode_LoopTerminal::IsPinNameHidden(UOptimusNodePin * InPin) const
```

AST · строки 192–208

```
194 Если (!InPin->GetDataDomain().IsSingleton())
196   Если (TerminalType == EOptimusTerminalType::Entry && InPin->GetDirection() == EOptimusNodePinDirection::Output)
198     Возвращает true
201   Если (TerminalType == EOptimusTerminalType::Return && InPin->GetDirection() == EOptimusNodePinDirection::Input)
203     Возвращает true
207 Возвращает false
```

<a id="sym-57825"></a>

## UOptimusNode_LoopTerminal::GetNameForAdderPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 210 · function

```
FName UOptimusNode_LoopTerminal::GetNameForAdderPin(UOptimusNodePin * InPin) const
```

AST · строки 210–218

```
212 Если (IsPinNameHidden(InPin))
214   Возвращает GetPinCounterpart(InPin, TerminalType)->GetFName()
217 Возвращает InPin->GetFName()
```

<a id="sym-57826"></a>

## UOptimusNode_LoopTerminal::GetOutputPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 220 · function

```
EOptimusPinMutability UOptimusNode_LoopTerminal::GetOutputPinMutability(const UOptimusNodePin * InPin) const
```

AST · строки 220–228

```
222 Если (InPin == IndexPin || InPin == CountPin)
224   Возвращает EOptimusPinMutability::Immutable
227 Возвращает EOptimusPinMutability::Undefined
```

<a id="sym-57827"></a>

## UOptimusNode_LoopTerminal::PairToCounterpartNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 230 · function

```
void UOptimusNode_LoopTerminal::PairToCounterpartNode(const IOptimusNodePairProvider * NodePairProvider)
```

AST · строки 230–239

```
232 Если (FOptimusLoopTerminalInfo* LoopInfoPtr = GetLoopInfo(); ensure(LoopInfoPtr))
234   Перебор — for (const FOptimusParameterBinding& Binding : LoopInfoPtr->Bindings)
236     Вызывает AddPinPairsDirect(Binding)
```

<a id="sym-57828"></a>

## UOptimusNode_LoopTerminal::GetBindingDeclaration

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 241 · function

```
FString UOptimusNode_LoopTerminal::GetBindingDeclaration(FName BindingName) const
```

AST · строки 241–244

```
243 Возвращает {}
```

<a id="sym-57829"></a>

## UOptimusNode_LoopTerminal::GetBindingSupportAtomicCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 246 · function

```
bool UOptimusNode_LoopTerminal::GetBindingSupportAtomicCheckBoxVisibility(FName BindingName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–249

```
248 Возвращает false
```

<a id="sym-57830"></a>

## UOptimusNode_LoopTerminal::GetBindingSupportReadCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 251 · function

```
bool UOptimusNode_LoopTerminal::GetBindingSupportReadCheckBoxVisibility(FName BindingName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–254

```
253 Возвращает false
```

<a id="sym-57831"></a>

## UOptimusNode_LoopTerminal::GetTypeUsageFlags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 256 · function

```
EOptimusDataTypeUsageFlags UOptimusNode_LoopTerminal::GetTypeUsageFlags(const FOptimusDataDomain & InDataDomain) const
```

AST · строки 256–264

```
258 Если (ensure(!InDataDomain.IsSingleton()))
260   Возвращает EOptimusDataTypeUsageFlags::Resource
263 Возвращает EOptimusDataTypeUsageFlags::None
```

<a id="sym-57832"></a>

## UOptimusNode_LoopTerminal::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 266 · function

```
UOptimusNodePin * UOptimusNode_LoopTerminal::GetPinCounterpart(const UOptimusNodePin * InNodePin,EOptimusTerminalType InTerminalType,TOptional<EOptimusNodePinDirection> InDirection) const
```

AST · строки 266–283

```
268 Объявляет — const int32 PairIndex = GetPairIndex(InNodePin);
270 Объявляет — const UOptimusNode_LoopTerminal* Terminal = GetTerminalByType(InTerminalType);
271 Объявляет — TArray<UOptimusNodePin*> PairedPins = Terminal->GetPairedPins(Terminal->PinPairInfos[PairIndex]);
273 Объявляет — EOptimusNodePinDirection CounterpartDirection = InNodePin->GetDirection() == EOptimusNodePinDirection::Input ? EOptimusNodePinDirection::Output : EOptimusNodePinDirection::Input;
277 Если (InDirection)
279   Записывает в CounterpartDirection значение *InDirection
282 Возвращает CounterpartDirection == EOptimusNodePinDirection::Input ? PairedPins[0] : PairedPins[1]
```

<a id="sym-57833"></a>

## UOptimusNode_LoopTerminal::GetOtherTerminal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 285 · function

```
UOptimusNode_LoopTerminal * UOptimusNode_LoopTerminal::GetOtherTerminal() const
```

AST · строки 285–288

```
287 Возвращает Cast<UOptimusNode_LoopTerminal>(GetOwningGraph()->GetNodeCounterpart(this))
```

<a id="sym-57834"></a>

## UOptimusNode_LoopTerminal::GetLoopCount

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 290 · function

```
int32 UOptimusNode_LoopTerminal::GetLoopCount() const
```

AST · строки 290–294

```
292 Вызывает check(GetLoopInfo())
293 Возвращает GetLoopInfo()->Count
```

<a id="sym-57835"></a>

## UOptimusNode_LoopTerminal::GetTerminalType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 296 · function

```
EOptimusTerminalType UOptimusNode_LoopTerminal::GetTerminalType() const
```

AST · строки 296–299

```
298 Возвращает TerminalType
```

<a id="sym-57836"></a>

## UOptimusNode_LoopTerminal::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 301 · function

```
int32 UOptimusNode_LoopTerminal::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin)
```

AST · строки 301–320

```
303 Объявляет — TArray<FOptimusCDIPinDefinition> PinDefinitions = UOptimusLoopTerminalDataInterface::StaticClass()->GetDefaultObject<UOptimusLoopTerminalDataInterface>()->GetPinDefinitions();
304 Объявляет — int32 PinIndex = INDEX_NONE;
305 Цикл — for (int32 Index = 0 ; Index < PinDefinitions.Num(); ++Index)
307   Если (InPin->GetUniqueName() == PinDefinitions[Index].PinName)
309     Записывает в PinIndex значение Index
310     Выходит из ближайшего цикла или switch — break;
314 Если (!ensure(PinIndex != INDEX_NONE))
316   Возвращает INDEX_NONE
319 Возвращает PinIndex
```

<a id="sym-57837"></a>

## UOptimusNode_LoopTerminal::AddPinPairs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 322 · function

```
TArray<UOptimusNodePin * > UOptimusNode_LoopTerminal::AddPinPairs(const FOptimusParameterBinding & InBinding)
```

AST · строки 322–346

```
324 Объявляет — TArray<UOptimusNodePin*> AddedPins;
326 Объявляет — UOptimusNodePin* OutputBeforePin = nullptr;
327 Если (IndexPin)
329   Записывает в OutputBeforePin значение IndexPin
332 Объявляет — FName InputName = InBinding.Name;
333 Объявляет — FName OutputName = GetHiddenPinName(InBinding.Name);
335 Если (TerminalType == EOptimusTerminalType::Return)
337   Вызывает Swap(InputName, OutputName)
340 Вызывает AddedPins.Add(AddPin(InputName, EOptimusNodePinDirection::Input, InBinding.DataDomain, InBinding.DataType, nullptr))
341 Вызывает AddedPins.Add(AddPin(OutputName, EOptimusNodePinDirection::Output, InBinding.DataDomain, InBinding.DataType, OutputBeforePin, nullptr ))
343 Вызывает PinPairInfos.Add({AddedPins[0]->GetPinNamePath(), AddedPins[1]->GetPinNamePath()})
345 Возвращает AddedPins
```

<a id="sym-57838"></a>

## UOptimusNode_LoopTerminal::AddPinPairsDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 348 · function

```
TArray<UOptimusNodePin * > UOptimusNode_LoopTerminal::AddPinPairsDirect(const FOptimusParameterBinding & InBinding)
```

AST · строки 348–372

```
350 Объявляет — TArray<UOptimusNodePin*> AddedPins;
352 Объявляет — UOptimusNodePin* OutputBeforePin = nullptr;
353 Если (IndexPin)
355   Записывает в OutputBeforePin значение IndexPin
358 Объявляет — FName InputName = InBinding.Name;
359 Объявляет — FName OutputName = GetHiddenPinName(InBinding.Name);
361 Если (TerminalType == EOptimusTerminalType::Return)
363   Вызывает Swap(InputName, OutputName)
366 Вызывает AddedPins.Add(AddPinDirect(InputName, EOptimusNodePinDirection::Input, InBinding.DataDomain, InBinding.DataType, nullptr))
367 Вызывает AddedPins.Add(AddPinDirect(OutputName, EOptimusNodePinDirection::Output, InBinding.DataDomain, InBinding.DataType, OutputBeforePin, nullptr ))
369 Вызывает PinPairInfos.Add({AddedPins[0]->GetPinNamePath(), AddedPins[1]->GetPinNamePath()})
371 Возвращает AddedPins
```

<a id="sym-57839"></a>

## UOptimusNode_LoopTerminal::GetPairedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 375 · function

```
TArray<UOptimusNodePin * > UOptimusNode_LoopTerminal::GetPairedPins(const FOptimusPinPairInfo & InPair) const
```

AST · строки 375–378

```
377 Возвращает {FindPinFromPath(InPair.InputPinPath), FindPinFromPath(InPair.OutputPinPath)}
```

<a id="sym-57840"></a>

## UOptimusNode_LoopTerminal::GetPairIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 380 · function

```
int32 UOptimusNode_LoopTerminal::GetPairIndex(const UOptimusNodePin * Pin)
```

AST · строки 380–394

```
382 Объявляет — auto PinPairFilter = [Pin](const FOptimusPinPairInfo& InPinPair) { if (InPinPair.InputPinPath == Pin->GetPinNamePath() || InPinPair.OutputPinPath == Pin->GetPinNamePath()) { return true; } return false; };
391 Объявляет — const int32 PairIndex = CastChecked<UOptimusNode_LoopTerminal>(Pin->GetOwningNode())->PinPairInfos.IndexOfByPredicate(PinPairFilter);
393 Возвращает PairIndex
```

<a id="sym-57841"></a>

## UOptimusNode_LoopTerminal::GetPairIndex::__anon866b61b20102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 383 · function

```
UOptimusNode_LoopTerminal::GetPairIndex::__anon866b61b20102(const FOptimusPinPairInfo& InPinPair)
```

Лямбда AST · строки 383–389

```
382 Захват лямбды — [Pin]
384 Если (InPinPair.InputPinPath == Pin->GetPinNamePath() || InPinPair.OutputPinPath == Pin->GetPinNamePath())
386   Возвращает true
388 Возвращает false
```

<a id="sym-57842"></a>

## UOptimusNode_LoopTerminal::RemovePinPair

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 396 · function

```
void UOptimusNode_LoopTerminal::RemovePinPair(int32 InPairIndex)
```

AST · строки 396–409

```
398 Если (ensure(PinPairInfos.IsValidIndex(InPairIndex)))
400   Объявляет — FOptimusPinPairInfo PinPair = PinPairInfos[InPairIndex];
402   Перебор — for (UOptimusNodePin* Pin : GetPairedPins(PinPair))
404     Вызывает RemovePin(Pin)
407   Вызывает PinPairInfos.Remove(PinPair)
```

<a id="sym-57843"></a>

## UOptimusNode_LoopTerminal::RemovePinPairDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 411 · function

```
void UOptimusNode_LoopTerminal::RemovePinPairDirect(int32 InPairIndex)
```

AST · строки 411–424

```
413 Если (ensure(PinPairInfos.IsValidIndex(InPairIndex)))
415   Объявляет — FOptimusPinPairInfo PinPair = PinPairInfos[InPairIndex];
417   Перебор — for (UOptimusNodePin* Pin : GetPairedPins(PinPair))
419     Вызывает RemovePinDirect(Pin)
422   Вызывает PinPairInfos.Remove(PinPair)
```

<a id="sym-57844"></a>

## UOptimusNode_LoopTerminal::ClearPinPairs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 426 · function

```
void UOptimusNode_LoopTerminal::ClearPinPairs()
```

AST · строки 426–437

```
428 Перебор — for (const FOptimusPinPairInfo& Pair : PinPairInfos)
430   Перебор — for (UOptimusNodePin* Pin : GetPairedPins(Pair))
432     Вызывает RemovePin(Pin)
436 Вызывает PinPairInfos.Reset()
```

<a id="sym-57845"></a>

## UOptimusNode_LoopTerminal::MovePinPair

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 439 · function

```
void UOptimusNode_LoopTerminal::MovePinPair()
```

AST · строки 439–511

```
442 Объявляет — FOptimusParameterBindingArray& Bindings = GetLoopInfo()->Bindings;
444 Объявляет — TArray<FName> BindingNames;
445 Перебор — for (FOptimusParameterBinding& Binding : Bindings)
447   Вызывает BindingNames.Add(Binding.Name)
450 Вызывает check(PinPairInfos.Num() == Bindings.Num())
451 Объявляет — TArray<TArray<UOptimusNodePin*>> PinPairs;
453 Перебор — for (const FOptimusPinPairInfo& PinPairInfo : PinPairInfos)
455   Вызывает PinPairs.Add(GetPairedPins(PinPairInfo))
458 Объявляет — int32 NamedPinIndex = 0;
459 Если (TerminalType == EOptimusTerminalType::Return)
461   Записывает в NamedPinIndex значение 1
464 Объявляет — TArray<FName> PinNames;
466 Цикл — for (int32 Index = 0; Index < PinPairs.Num(); Index++)
468   Объявляет — const UOptimusNodePin* Pin = PinPairs[Index][NamedPinIndex];
469   Вызывает PinNames.Add({Pin->GetFName()})
473 Объявляет — FName PinName = NAME_None;
474 Объявляет — FName NextPinName = NAME_None;
476 Если (Optimus::FindMovedItemInNameArray(PinNames, BindingNames, PinName, NextPinName))
478   Объявляет — const int32 PinIndex = PinPairs.IndexOfByPredicate([PinName, NamedPinIndex](const TArray<UOptimusNodePin*>& InPinPair) { return InPinPair[NamedPinIndex]->GetFName() == PinName; });
483   Объявляет — int32 NextPinIndex = INDEX_NONE;
484   Если (!NextPinName.IsNone())
486     Записывает в NextPinIndex значение PinPairs.IndexOfByPredicate([NextPinName, NamedPinIndex](const TArray<UOptimusNodePin*>& InPinPair) { return InPinPair[NamedPinIndex]->GetFName() == NextPinName; })
492   Вызывает MovePin(PinPairs[PinIndex][0], NextPinIndex != INDEX_NONE ? PinPairs[NextPinIndex][0]: nullptr)
493   Вызывает MovePin(PinPairs[PinIndex][1], NextPinIndex != INDEX_NONE ? PinPairs[NextPinIndex][1]: ToRawPtr(IndexPin))
495   Объявляет — FOptimusPinPairInfo Pair = PinPairInfos[PinIndex];
497   Объявляет — FOptimusPinPairInfo PairBefore = NextPinIndex != INDEX_NONE ? PinPairInfos[NextPinIndex] : FOptimusPinPairInfo();
499   Вызывает PinPairInfos.RemoveAt(PinIndex)
501   Если (NextPinIndex != INDEX_NONE)
503     Объявляет — const int32 BeforeIndex = PinPairInfos.IndexOfByKey(PairBefore);
504     Вызывает PinPairInfos.Insert(Pair, BeforeIndex)
506   Иначе
508     Вызывает PinPairInfos.Add(Pair)
```

<a id="sym-57846"></a>

## UOptimusNode_LoopTerminal::MovePinPair::__anon866b61b20202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 479 · function

```
UOptimusNode_LoopTerminal::MovePinPair::__anon866b61b20202(const TArray<UOptimusNodePin*>& InPinPair)
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — [PinName, NamedPinIndex]
480 Возвращает InPinPair[NamedPinIndex]->GetFName() == PinName
```

<a id="sym-57847"></a>

## UOptimusNode_LoopTerminal::MovePinPair::__anon866b61b20302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 487 · function

```
UOptimusNode_LoopTerminal::MovePinPair::__anon866b61b20302(const TArray<UOptimusNodePin*>& InPinPair)
```

Лямбда AST · строки 487–489

```
486 Захват лямбды — [NextPinName, NamedPinIndex]
488 Возвращает InPinPair[NamedPinIndex]->GetFName() == NextPinName
```

<a id="sym-57848"></a>

## UOptimusNode_LoopTerminal::UpdatePinPairs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 513 · function

```
void UOptimusNode_LoopTerminal::UpdatePinPairs()
```

AST с фрагментами · строки 513–557

```
516 Объявляет — TArray<TArray<UOptimusNodePin*>> PinPairs;
518 Вызывает check(GetLoopInfo())
519 Объявляет — const FOptimusParameterBindingArray& Bindings = GetLoopInfo()->Bindings;
521 Вызывает check(Bindings.Num() == PinPairInfos.Num())
523 Перебор — for (const FOptimusPinPairInfo& PinPairInfo : PinPairInfos)
525   Вызывает PinPairs.Add(GetPairedPins(PinPairInfo))
528 Объявляет — int32 NamedPinIndex = 0;
529 Объявляет — int32 UnnamedPinIndex = 1;
530 Если (TerminalType == EOptimusTerminalType::Return)
532   Вызывает Swap(NamedPinIndex, UnnamedPinIndex)
536 Цикл — for (int32 Index = 0 ; Index < Bindings.Num(); Index++)
538   Если (Bindings[Index].Name != PinPairs[Index][NamedPinIndex]->GetFName())
540     Вызывает SetPinName(PinPairs[Index][NamedPinIndex], Bindings[Index].Name)
541     Вызывает SetPinName(PinPairs[Index][UnnamedPinIndex], GetHiddenPinName(Bindings[Index].Name))
542     Записывает в PinPairInfos[Index] значение {PinPairs[Index][0]->GetPinNamePath(), PinPairs[Index][1]->GetPinNamePath()}
545   Если (Bindings[Index].DataType.Resolve() != PinPairs[Index][0]->GetDataType())
547     Вызывает SetPinDataType(PinPairs[Index][0], Bindings[Index].DataType)
548     Вызывает SetPinDataType(PinPairs[Index][1], Bindings[Index].DataType)
551   Если (Bindings[Index].DataDomain != PinPairs[Index][0]->GetDataDomain())
553     Вызывает SetPinDataDomain(PinPairs[Index][0], Bindings[Index].DataDomain)
554     Вызывает SetPinDataDomain(PinPairs[Index][1], Bindings[Index].DataDomain)
```

<a id="sym-57849"></a>

## UOptimusNode_LoopTerminal::GetLoopInfo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 559 · function

```
FOptimusLoopTerminalInfo * UOptimusNode_LoopTerminal::GetLoopInfo()
```

AST · строки 559–572

```
561 Если (TerminalType == EOptimusTerminalType::Entry)
563   Возвращает &LoopInfo
566 Если (UOptimusNode_LoopTerminal* Entry = GetOtherTerminal())
568   Возвращает &Entry->LoopInfo
571 Возвращает nullptr
```

<a id="sym-57850"></a>

## UOptimusNode_LoopTerminal::GetLoopInfo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 574 · function

```
const FOptimusLoopTerminalInfo * UOptimusNode_LoopTerminal::GetLoopInfo() const
```

AST · строки 574–587

```
576 Если (TerminalType == EOptimusTerminalType::Entry)
578   Возвращает &LoopInfo
581 Если (UOptimusNode_LoopTerminal* Entry = GetOtherTerminal())
583   Возвращает &Entry->LoopInfo
586 Возвращает nullptr
```

<a id="sym-57851"></a>

## UOptimusNode_LoopTerminal::SanitizeBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 589 · function

```
void UOptimusNode_LoopTerminal::SanitizeBinding(FOptimusParameterBinding & InOutBinding,FName InOldName)
```

AST · строки 589–602

```
591 Записывает в InOutBinding.Name значение GetSanitizedBindingName(InOutBinding.Name, InOldName)
593 Если (!InOutBinding.DataType.IsValid())
595   Записывает в InOutBinding.DataType значение FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass())
595   Операция — ;
598 Если (InOutBinding.DataDomain.IsSingleton())
600   Записывает в InOutBinding.DataDomain значение FOptimusDataDomain(TArray<FName>({UOptimusSkeletalMeshComponentSource::Domains::Vertex}))
```

<a id="sym-57852"></a>

## UOptimusNode_LoopTerminal::GetTerminalByType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 604 · function

```
UOptimusNode_LoopTerminal * UOptimusNode_LoopTerminal::GetTerminalByType(EOptimusTerminalType InType)
```

AST · строки 604–617

```
606 Если (InType == EOptimusTerminalType::Unknown)
608   Возвращает nullptr
611 Если (TerminalType == InType)
613   Возвращает this
616 Возвращает GetOtherTerminal()
```

<a id="sym-57853"></a>

## UOptimusNode_LoopTerminal::GetTerminalByType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 619 · function

```
const UOptimusNode_LoopTerminal * UOptimusNode_LoopTerminal::GetTerminalByType(EOptimusTerminalType InType) const
```

AST · строки 619–632

```
621 Если (InType == EOptimusTerminalType::Unknown)
623   Возвращает nullptr
626 Если (TerminalType == InType)
628   Возвращает this
631 Возвращает GetOtherTerminal()
```

<a id="sym-57854"></a>

## UOptimusNode_LoopTerminal::PropertyArrayPasted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 634 · function

```
void UOptimusNode_LoopTerminal::PropertyArrayPasted(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 634–647

```
636 Вызывает GetOtherTerminal()->Modify()
638 Вызывает ClearPinPairs()
639 Вызывает GetOtherTerminal()->ClearPinPairs()
641 Перебор — for(FOptimusParameterBinding& Binding : LoopInfo.Bindings)
643   Вызывает SanitizeBinding(Binding, NAME_None)
644   Вызывает AddPinPairs(Binding)
645   Вызывает GetOtherTerminal()->AddPinPairs(Binding)
```

<a id="sym-57855"></a>

## UOptimusNode_LoopTerminal::PropertyValueChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 649 · function

```
void UOptimusNode_LoopTerminal::PropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 649–667

```
651 Если (InPropertyChangedEvent.Property == FOptimusLoopTerminalInfo::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FOptimusLoopTerminalInfo, Count)))
653   Завершает вызов без значения
656 Вызывает check(PinPairInfos.Num() == LoopInfo.Bindings.Num())
658 Цикл — for (int32 Index = 0; Index < LoopInfo.Bindings.Num(); Index++)
660   Объявляет — const FName OldName = GetPairedPins(PinPairInfos[Index])[0]->GetFName();
661   Вызывает SanitizeBinding(LoopInfo.Bindings[Index], OldName)
664 Вызывает UpdatePinPairs()
665 Вызывает GetOtherTerminal()->Modify()
666 Вызывает GetOtherTerminal()->UpdatePinPairs()
```

<a id="sym-57856"></a>

## UOptimusNode_LoopTerminal::PropertyArrayItemAdded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 669 · function

```
void UOptimusNode_LoopTerminal::PropertyArrayItemAdded(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 669–684

```
671 Объявляет — const int32 ArrayIndex = InPropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray));
674 Если (ensure(ArrayIndex == LoopInfo.Bindings.Num() - 1))
676   Объявляет — FOptimusParameterBinding& Binding = LoopInfo.Bindings[ArrayIndex];
678   Вызывает SanitizeBinding(Binding, NAME_None)
680   Вызывает AddPinPairs(Binding)
681   Вызывает GetOtherTerminal()->Modify()
682   Вызывает GetOtherTerminal()->AddPinPairs(Binding)
```

<a id="sym-57857"></a>

## UOptimusNode_LoopTerminal::PropertyArrayItemRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 686 · function

```
void UOptimusNode_LoopTerminal::PropertyArrayItemRemoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 686–693

```
688 Объявляет — const int32 ArrayIndex = InPropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(FOptimusParameterBindingArray, InnerArray));
690 Вызывает RemovePinPair(ArrayIndex)
691 Вызывает GetOtherTerminal()->Modify()
692 Вызывает GetOtherTerminal()->RemovePinPair(ArrayIndex)
```

<a id="sym-57858"></a>

## UOptimusNode_LoopTerminal::PropertyArrayCleared

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 695 · function

```
void UOptimusNode_LoopTerminal::PropertyArrayCleared(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 695–700

```
697 Вызывает ClearPinPairs()
698 Вызывает GetOtherTerminal()->Modify()
699 Вызывает GetOtherTerminal()->ClearPinPairs()
```

<a id="sym-57859"></a>

## UOptimusNode_LoopTerminal::PropertyArrayItemMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 702 · function

```
void UOptimusNode_LoopTerminal::PropertyArrayItemMoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 702–707

```
704 Вызывает MovePinPair()
705 Вызывает GetOtherTerminal()->Modify()
706 Вызывает GetOtherTerminal()->MovePinPair()
```

<a id="sym-57860"></a>

## UOptimusNode_LoopTerminal::GetSanitizedBindingName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.cpp, строка 710 · function

```
FName UOptimusNode_LoopTerminal::GetSanitizedBindingName(FName InNewName,FName InOldName)
```

AST · строки 710–727

```
712 Объявляет — FName Name = InNewName;
714 Если (Name == NAME_None)
716   Записывает в Name значение TEXT("EmptyName")
719 Записывает в Name значение Optimus::GetSanitizedNameForHlsl(Name)
721 Если (Name != InOldName)
723   Записывает в Name значение GetAvailablePinNameStable(this, Name)
726 Возвращает Name
```

<a id="sym-57861"></a>

## FOptimusPinPairInfo::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 32 · function

```
bool FOptimusPinPairInfo::operator ==(const FOptimusPinPairInfo & InOther) const
```

AST · строки 32–35

```
34 Возвращает InOther.InputPinPath == InputPinPath && InOther.OutputPinPath == OutputPinPath
```

<a id="sym-57862"></a>

## UOptimusNode_LoopTerminal::UOptimusNode_LoopTerminal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 63 · prototype

```
UE_API UOptimusNode_LoopTerminal::UOptimusNode_LoopTerminal()
```

[Разбор связанной реализации](symbols-0058.md#sym-57816)

<a id="sym-57863"></a>

## UOptimusNode_LoopTerminal::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 67 · prototype

```
UE_API void UOptimusNode_LoopTerminal::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57817)

Комментарий исходника

```
UObject overrides
```

<a id="sym-57864"></a>

## UOptimusNode_LoopTerminal::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 71 · function

```
FName UOptimusNode_LoopTerminal::GetNodeCategory() const
```

AST · строки 71–71

```
71 Возвращает NAME_None
```

<a id="sym-57865"></a>

## UOptimusNode_LoopTerminal::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 72 · prototype

```
UE_API FText UOptimusNode_LoopTerminal::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57818)

<a id="sym-57866"></a>

## UOptimusNode_LoopTerminal::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 73 · prototype

```
UE_API void UOptimusNode_LoopTerminal::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57819)

<a id="sym-57867"></a>

## UOptimusNode_LoopTerminal::ValidateConnection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 74 · prototype

```
UE_API bool UOptimusNode_LoopTerminal::ValidateConnection(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57820)

<a id="sym-57868"></a>

## UOptimusNode_LoopTerminal::GetAvailableAdderPinActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 77 · prototype

```
UE_API TArray<FAdderPinAction> UOptimusNode_LoopTerminal::GetAvailableAdderPinActions(const UOptimusNodePin * InSourcePin,EOptimusNodePinDirection InNewPinDirection,FString * OutReason) const
```

Комментарий исходника

```
IOptimusNodeAdderPinProvider
```

<a id="sym-57869"></a>

## UOptimusNode_LoopTerminal::TryAddPinFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 78 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNode_LoopTerminal::TryAddPinFromPin(const FAdderPinAction & InSelectedAction,UOptimusNodePin * InSourcePin,FName InNameToUse)
```

[Разбор связанной реализации](symbols-0058.md#sym-57822)

<a id="sym-57870"></a>

## UOptimusNode_LoopTerminal::RemoveAddedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 79 · prototype

```
UE_API bool UOptimusNode_LoopTerminal::RemoveAddedPins(TConstArrayView<UOptimusNodePin * > InAddedPinsToRemove)
```

[Разбор связанной реализации](symbols-0058.md#sym-57823)

<a id="sym-57871"></a>

## UOptimusNode_LoopTerminal::IsPinNameHidden

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 82 · prototype

```
UE_API bool UOptimusNode_LoopTerminal::IsPinNameHidden(UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57824)

Комментарий исходника

```
IOptimusUnnamedNodePinProvider
```

<a id="sym-57872"></a>

## UOptimusNode_LoopTerminal::GetNameForAdderPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 83 · prototype

```
UE_API FName UOptimusNode_LoopTerminal::GetNameForAdderPin(UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57825)

<a id="sym-57873"></a>

## UOptimusNode_LoopTerminal::GetOutputPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 86 · prototype

```
UE_API EOptimusPinMutability UOptimusNode_LoopTerminal::GetOutputPinMutability(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57826)

Комментарий исходника

```
IOptimusPinMutabilityDefiner
```

<a id="sym-57874"></a>

## UOptimusNode_LoopTerminal::PairToCounterpartNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 89 · prototype

```
UE_API void UOptimusNode_LoopTerminal::PairToCounterpartNode(const IOptimusNodePairProvider * NodePairProvider)
```

[Разбор связанной реализации](symbols-0058.md#sym-57827)

Комментарий исходника

```
IOptimusNodePairProvider
```

<a id="sym-57875"></a>

## UOptimusNode_LoopTerminal::GetBindingDeclaration

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 92 · prototype

```
UE_API FString UOptimusNode_LoopTerminal::GetBindingDeclaration(FName BindingName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57828)

Комментарий исходника

```
IOptimusParameterBindingProvider
```

<a id="sym-57876"></a>

## UOptimusNode_LoopTerminal::GetBindingSupportAtomicCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 93 · prototype

```
UE_API bool UOptimusNode_LoopTerminal::GetBindingSupportAtomicCheckBoxVisibility(FName BindingName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57829)

<a id="sym-57877"></a>

## UOptimusNode_LoopTerminal::GetBindingSupportReadCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 94 · prototype

```
UE_API bool UOptimusNode_LoopTerminal::GetBindingSupportReadCheckBoxVisibility(FName BindingName) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57830)

<a id="sym-57878"></a>

## UOptimusNode_LoopTerminal::GetTypeUsageFlags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 95 · prototype

```
UE_API EOptimusDataTypeUsageFlags UOptimusNode_LoopTerminal::GetTypeUsageFlags(const FOptimusDataDomain & InDataDomain) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57831)

<a id="sym-57879"></a>

## UOptimusNode_LoopTerminal::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 97 · prototype

```
UE_API UOptimusNodePin * UOptimusNode_LoopTerminal::GetPinCounterpart(const UOptimusNodePin * InNodePin,EOptimusTerminalType InTerminalType,TOptional<EOptimusNodePinDirection> InDirection={}) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57832)

<a id="sym-57880"></a>

## UOptimusNode_LoopTerminal::GetOtherTerminal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 98 · prototype

```
UE_API UOptimusNode_LoopTerminal * UOptimusNode_LoopTerminal::GetOtherTerminal() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57833)

<a id="sym-57881"></a>

## UOptimusNode_LoopTerminal::GetLoopCount

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 99 · prototype

```
UE_API int32 UOptimusNode_LoopTerminal::GetLoopCount() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57834)

<a id="sym-57882"></a>

## UOptimusNode_LoopTerminal::GetTerminalType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 100 · prototype

```
UE_API EOptimusTerminalType UOptimusNode_LoopTerminal::GetTerminalType() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57835)

<a id="sym-57883"></a>

## UOptimusNode_LoopTerminal::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 102 · prototype

```
UE_API int32 UOptimusNode_LoopTerminal::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin)
```

[Разбор связанной реализации](symbols-0058.md#sym-57836)

<a id="sym-57884"></a>

## UOptimusNode_LoopTerminal::PropertyArrayPasted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 126 · prototype

```
UE_API void UOptimusNode_LoopTerminal::PropertyArrayPasted(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57854)

<a id="sym-57885"></a>

## UOptimusNode_LoopTerminal::PropertyValueChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 127 · prototype

```
UE_API void UOptimusNode_LoopTerminal::PropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57855)

<a id="sym-57886"></a>

## UOptimusNode_LoopTerminal::PropertyArrayItemAdded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 128 · prototype

```
UE_API void UOptimusNode_LoopTerminal::PropertyArrayItemAdded(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57856)

<a id="sym-57887"></a>

## UOptimusNode_LoopTerminal::PropertyArrayItemRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 129 · prototype

```
UE_API void UOptimusNode_LoopTerminal::PropertyArrayItemRemoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57857)

<a id="sym-57888"></a>

## UOptimusNode_LoopTerminal::PropertyArrayCleared

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 130 · prototype

```
UE_API void UOptimusNode_LoopTerminal::PropertyArrayCleared(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57858)

<a id="sym-57889"></a>

## UOptimusNode_LoopTerminal::PropertyArrayItemMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 131 · prototype

```
UE_API void UOptimusNode_LoopTerminal::PropertyArrayItemMoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57859)

<a id="sym-57890"></a>

## UOptimusNode_LoopTerminal::AddPinPairs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 134 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNode_LoopTerminal::AddPinPairs(const FOptimusParameterBinding & InBinding)
```

[Разбор связанной реализации](symbols-0058.md#sym-57837)

<a id="sym-57891"></a>

## UOptimusNode_LoopTerminal::AddPinPairsDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 135 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNode_LoopTerminal::AddPinPairsDirect(const FOptimusParameterBinding & InBinding)
```

[Разбор связанной реализации](symbols-0058.md#sym-57838)

<a id="sym-57892"></a>

## UOptimusNode_LoopTerminal::GetPairedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 136 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNode_LoopTerminal::GetPairedPins(const FOptimusPinPairInfo & InPair) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57839)

<a id="sym-57893"></a>

## UOptimusNode_LoopTerminal::GetPairIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 137 · prototype

```
UE_API int32 UOptimusNode_LoopTerminal::GetPairIndex(const UOptimusNodePin * Pin)
```

[Разбор связанной реализации](symbols-0058.md#sym-57840)

<a id="sym-57894"></a>

## UOptimusNode_LoopTerminal::RemovePinPair

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 138 · prototype

```
UE_API void UOptimusNode_LoopTerminal::RemovePinPair(int32 InPairIndex)
```

[Разбор связанной реализации](symbols-0058.md#sym-57842)

<a id="sym-57895"></a>

## UOptimusNode_LoopTerminal::RemovePinPairDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 139 · prototype

```
UE_API void UOptimusNode_LoopTerminal::RemovePinPairDirect(int32 InPairIndex)
```

[Разбор связанной реализации](symbols-0058.md#sym-57843)

<a id="sym-57896"></a>

## UOptimusNode_LoopTerminal::ClearPinPairs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 140 · prototype

```
UE_API void UOptimusNode_LoopTerminal::ClearPinPairs()
```

[Разбор связанной реализации](symbols-0058.md#sym-57844)

<a id="sym-57897"></a>

## UOptimusNode_LoopTerminal::MovePinPair

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 141 · prototype

```
UE_API void UOptimusNode_LoopTerminal::MovePinPair()
```

[Разбор связанной реализации](symbols-0058.md#sym-57845)

<a id="sym-57898"></a>

## UOptimusNode_LoopTerminal::UpdatePinPairs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 142 · prototype

```
UE_API void UOptimusNode_LoopTerminal::UpdatePinPairs()
```

[Разбор связанной реализации](symbols-0058.md#sym-57848)

<a id="sym-57899"></a>

## UOptimusNode_LoopTerminal::GetLoopInfo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 143 · prototype

```
UE_API FOptimusLoopTerminalInfo * UOptimusNode_LoopTerminal::GetLoopInfo()
```

[Разбор связанной реализации](symbols-0058.md#sym-57849)

<a id="sym-57900"></a>

## UOptimusNode_LoopTerminal::GetLoopInfo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 144 · prototype

```
UE_API const FOptimusLoopTerminalInfo * UOptimusNode_LoopTerminal::GetLoopInfo() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57850)

<a id="sym-57901"></a>

## UOptimusNode_LoopTerminal::SanitizeBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 146 · prototype

```
UE_API void UOptimusNode_LoopTerminal::SanitizeBinding(FOptimusParameterBinding & InOutBinding,FName InOldName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57851)

<a id="sym-57902"></a>

## UOptimusNode_LoopTerminal::GetTerminalByType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 147 · prototype

```
UE_API UOptimusNode_LoopTerminal * UOptimusNode_LoopTerminal::GetTerminalByType(EOptimusTerminalType InType)
```

[Разбор связанной реализации](symbols-0058.md#sym-57852)

<a id="sym-57903"></a>

## UOptimusNode_LoopTerminal::GetTerminalByType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 148 · prototype

```
UE_API const UOptimusNode_LoopTerminal * UOptimusNode_LoopTerminal::GetTerminalByType(EOptimusTerminalType InType) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57853)

<a id="sym-57904"></a>

## UOptimusNode_LoopTerminal::GetSanitizedBindingName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_LoopTerminal.h, строка 150 · prototype

```
UE_API FName UOptimusNode_LoopTerminal::GetSanitizedBindingName(FName InNewName,FName InOldName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57860)

<a id="sym-57905"></a>

## UOptimusNode_Resource::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_Resource.cpp, строка 12 · function

```
int32 UOptimusNode_Resource::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

AST · строки 12–26

```
14 Если (!InPin || InPin->GetParentPin() != nullptr)
16   Возвращает INDEX_NONE
18 Если (!ensure(GetPins().Contains(InPin)))
20   Возвращает INDEX_NONE
23 Возвращает InPin->GetDirection() == EOptimusNodePinDirection::Output ? UOptimusRawBufferDataInterface::GetReadValueInputIndex(EOptimusBufferReadType::Default) : UOptimusRawBufferDataInterface::GetWriteValueOutputIndex(EOptimusBufferWriteType::Write)
```

<a id="sym-57906"></a>

## UOptimusNode_Resource::GetResourcePinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_Resource.cpp, строка 29 · function

```
FName UOptimusNode_Resource::GetResourcePinName(int32 InPinIndex,FName InNameOverride) const
```

AST · строки 29–46

```
31 Если (InNameOverride.IsNone())
33   Если (const UOptimusResourceDescription* Res = GetResourceDescription())
35     Записывает в InNameOverride значение Res->ResourceName
39 Если (ensure(InPinIndex >= 0 && InPinIndex < 2))
41   Объявляет — FString Suffix = InPinIndex == 0 ? TEXT("Set") : TEXT("Get");
42   Возвращает FName(Suffix + InNameOverride.ToString())
45 Возвращает {}
```

<a id="sym-57907"></a>

## UOptimusNode_Resource::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_Resource.cpp, строка 49 · function

```
void UOptimusNode_Resource::ConstructNode()
```

AST · строки 49–67

```
51 Если (const UOptimusResourceDescription* Res = GetResourceDescription())
53   Вызывает AddPinDirect( GetResourcePinName(0), EOptimusNodePinDirection::Input, Res->DataDomain, Res->DataType)
59   Объявляет — const FName GetterName("Get");
61   Вызывает AddPinDirect( GetResourcePinName(1), EOptimusNodePinDirection::Output, Res->DataDomain, Res->DataType)
```

<a id="sym-57908"></a>

## UOptimusNode_Resource::GetResourcePinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_Resource.h, строка 17 · prototype

```
FName UOptimusNode_Resource::GetResourcePinName(int32 InPinIndex,FName InNameOverride=NAME_None) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57906)

Комментарий исходника

```
UOptimusNode_Resource implementations
```

<a id="sym-57909"></a>

## UOptimusNode_Resource::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_Resource.h, строка 19 · prototype

```
int32 UOptimusNode_Resource::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57905)

Комментарий исходника

```
IOptimusDataInterfaceProvider implementations
```

<a id="sym-57910"></a>

## UOptimusNode_Resource::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_Resource.h, строка 22 · prototype

```
void UOptimusNode_Resource::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57907)

<a id="sym-57911"></a>

## UOptimusNode_ResourceAccessorBase::PreDuplicateRequirementActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 19 · function

```
void UOptimusNode_ResourceAccessorBase::PreDuplicateRequirementActions(const UOptimusNodeGraph * InTargetGraph,FOptimusCompoundAction * InCompoundAction)
```

AST · строки 19–60

```
24 Если (DuplicationInfo.ResourceName.IsNone())
26   Завершает вызов без значения
30 Объявляет — UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(InTargetGraph->GetCollectionRoot());
32 Перебор — for (const UOptimusResourceDescription* ExistingResourceDesc: Deformer->GetResources())
34   Если (ExistingResourceDesc->ResourceName == DuplicationInfo.ResourceName && ExistingResourceDesc->DataType == DuplicationInfo.DataType && ExistingResourceDesc->DataDomain == DuplicationInfo.DataDomain)
39     Завершает вызов без значения
44 Объявляет — bool bFoundDuplicate = false;
45 Тело цикла — do
47   Записывает в bFoundDuplicate значение false
48   Перебор — for (const UOptimusResourceDescription* ExistingResourceDesc: Deformer->GetResources())
50     Если (ExistingResourceDesc->ResourceName == DuplicationInfo.ResourceName)
52       Вызывает DuplicationInfo.ResourceName.SetNumber(DuplicationInfo.ResourceName.GetNumber() + 1)
53       Записывает в bFoundDuplicate значение true
45 Условие продолжения — (bFoundDuplicate)
59 Вызывает InCompoundAction->AddSubAction<FOptimusResourceAction_AddResource>(DuplicationInfo.DataType, DuplicationInfo.ResourceName, DuplicationInfo.DataDomain)
```

<a id="sym-57912"></a>

## UOptimusNode_ResourceAccessorBase::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 63 · function

```
void UOptimusNode_ResourceAccessorBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 63–107

```
65 Вызывает Super::PostDuplicate(DuplicateMode)
67 Если (!GetOwningGraph())
69   Завершает вызов без значения
72 Объявляет — const UOptimusDeformer* NewDescOwner = Cast<UOptimusDeformer>(GetOwningGraph()->GetCollectionRoot());
73 Если (!NewDescOwner)
75   Завершает вызов без значения
78 Если (ResourceDesc.IsValid())
81   Объявляет — const UOptimusDeformer* OldDescOwner = ResourceDesc->GetOwningDeformer();
84   Если (OldDescOwner == NewDescOwner)
86     Завершает вызов без значения
90   Записывает в ResourceDesc значение NewDescOwner->ResolveResource(ResourceDesc->GetFName())
92 Иначе
92   Если (!DuplicationInfo.ResourceName.IsNone())
94     Записывает в ResourceDesc значение NewDescOwner->ResolveResource(DuplicationInfo.ResourceName)
96     Если (ResourceDesc.IsValid())
100       Вызывает check(GetPins().IsEmpty())
101       Вызывает ConstructNode()
105     Записывает в DuplicationInfo значение FOptimusNode_ResourceAccessorBase_DuplicationInfo()
```

<a id="sym-57913"></a>

## UOptimusNode_ResourceAccessorBase::ExportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 110 · function

```
void UOptimusNode_ResourceAccessorBase::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 110–119

```
112 Если (const UOptimusResourceDescription* Res = ResourceDesc.Get())
114   Вызывает Out.Logf(TEXT("%sCustomProperties ResourceDefinition Name=\"%s\" Type=\"%s\" DataDomain=\"%s\"\n"), FCString::Spc(Indent), *Res->ResourceName.ToString(), *Res->DataType->TypeName.ToString(), *Res->DataDomain.ToString())
```

<a id="sym-57914"></a>

## UOptimusNode_ResourceAccessorBase::ImportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 122 · function

```
void UOptimusNode_ResourceAccessorBase::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST · строки 122–154

```
124 Если (FParse::Command(&SourceText, TEXT("ResourceDefinition")))
126   Объявляет — FName ResourceName;
127   Если (!FParse::Value(SourceText, TEXT("Name="), ResourceName))
129     Завершает вызов без значения
132   Объявляет — FName DataTypeName;
133   Если (!FParse::Value(SourceText, TEXT("Type="), DataTypeName))
135     Завершает вызов без значения
138   Объявляет — const FOptimusDataTypeRef DataType = FOptimusDataTypeRegistry::Get().FindType(DataTypeName);
139   Если (!DataType.IsValid())
141     Завершает вызов без значения
144   Объявляет — FString DataDomainStr;
145   Если (!FParse::Value(SourceText, TEXT("DataDomain="), DataDomainStr))
147     Завершает вызов без значения
150   Записывает в DuplicationInfo.ResourceName значение ResourceName
151   Записывает в DuplicationInfo.DataType значение DataType
152   Записывает в DuplicationInfo.DataDomain значение FOptimusDataDomain::FromString(DataDomainStr)
```

<a id="sym-57915"></a>

## UOptimusNode_ResourceAccessorBase::SetResourceDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 157 · function

```
void UOptimusNode_ResourceAccessorBase::SetResourceDescription(UOptimusResourceDescription * InResourceDesc)
```

AST · строки 157–171

```
159 Если (!ensure(InResourceDesc))
161   Завершает вызов без значения
164 Если (!EnumHasAnyFlags(InResourceDesc->DataType->UsageFlags, EOptimusDataTypeUsageFlags::Resource))
166   Вызывает UE_LOGF(LogOptimusCore, Error, "Data type '%ls' is not usable in a resource", *InResourceDesc->DataType->TypeName.ToString())
168   Завершает вызов без значения
170 Записывает в ResourceDesc значение InResourceDesc
```

<a id="sym-57916"></a>

## UOptimusNode_ResourceAccessorBase::GetResourceDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 174 · function

```
UOptimusResourceDescription * UOptimusNode_ResourceAccessorBase::GetResourceDescription() const
```

Возвращает результат ResourceDesc.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает ResourceDesc.Get()
```

<a id="sym-57917"></a>

## UOptimusNode_ResourceAccessorBase::GetResourcePinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 180 · function

```
FName UOptimusNode_ResourceAccessorBase::GetResourcePinName(int32 InPinIndex,FName InNameOverride) const
```

AST · строки 180–196

```
182 Если (InNameOverride.IsNone())
184   Объявляет — UOptimusResourceDescription const* Description = GetResourceDescription();
185   Если (!ensure(Description))
187     Возвращает {}
190   Возвращает Description->ResourceName
192 Иначе
194   Возвращает InNameOverride
```

<a id="sym-57918"></a>

## UOptimusNode_ResourceAccessorBase::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 199 · function

```
TOptional<FText> UOptimusNode_ResourceAccessorBase::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 199–213

```
201 Объявляет — const UOptimusResourceDescription* ResourceDescription = GetResourceDescription();
202 Если (!ResourceDescription)
204   Возвращает LOCTEXT("NoDescriptor", "No resource descriptor set on this node")
207 Если (!ResourceDescription->ComponentBinding.IsValid())
209   Возвращает FText::Format(LOCTEXT("NoComponentBinding", "No component binding set for resource '{0}'"), FText::FromName(ResourceDescription->ResourceName))
212 Возвращает {}
```

<a id="sym-57919"></a>

## UOptimusNode_ResourceAccessorBase::GetDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 215 · function

```
UOptimusComputeDataInterface * UOptimusNode_ResourceAccessorBase::GetDataInterface(UObject * InOuter) const
```

AST · строки 215–237

```
220 Объявляет — UOptimusResourceDescription* Description = ResourceDesc.Get();
221 Если (!ensure(Description))
223   Возвращает nullptr
226 Если (!Description->DataInterface)
228   Записывает в Description->DataInterface значение NewObject<UOptimusPersistentBufferDataInterface>(InOuter)
231 Записывает в Description->DataInterface->ResourceName значение Description->ResourceName
232 Записывает в Description->DataInterface->ValueType значение Description->DataType->ShaderValueType
233 Записывает в Description->DataInterface->DataDomain значение Description->DataDomain
234 Записывает в Description->DataInterface->ComponentSourceBinding значение Description->ComponentBinding
236 Возвращает Description->DataInterface
```

<a id="sym-57920"></a>

## UOptimusNode_ResourceAccessorBase::GetComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.cpp, строка 239 · function

```
UOptimusComponentSourceBinding * UOptimusNode_ResourceAccessorBase::GetComponentBinding(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 239–246

```
241 Если (const UOptimusResourceDescription* Description = ResourceDesc.Get())
243   Возвращает Description->ComponentBinding.Get()
245 Возвращает nullptr
```

<a id="sym-57921"></a>

## UOptimusNode_ResourceAccessorBase::SetResourceDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 46 · prototype

```
void UOptimusNode_ResourceAccessorBase::SetResourceDescription(UOptimusResourceDescription * InResourceDesc)
```

[Разбор связанной реализации](symbols-0058.md#sym-57915)

<a id="sym-57922"></a>

## UOptimusNode_ResourceAccessorBase::GetResourceDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 48 · prototype

```
UOptimusResourceDescription * UOptimusNode_ResourceAccessorBase::GetResourceDescription() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57916)

<a id="sym-57923"></a>

## UOptimusNode_ResourceAccessorBase::GetResourcePinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 51 · prototype

```
FName UOptimusNode_ResourceAccessorBase::GetResourcePinName(int32 InPinIndex,FName InNameOverride=NAME_None) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57917)

Комментарий исходника

```
Returns name to use when creating each pin on the node.
```

<a id="sym-57924"></a>

## UOptimusNode_ResourceAccessorBase::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 54 · function

```
FName UOptimusNode_ResourceAccessorBase::GetNodeCategory() const
```

AST · строки 54–57

```
56 Возвращает CategoryName::Resources
```

<a id="sym-57925"></a>

## UOptimusNode_ResourceAccessorBase::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 59 · prototype

```
TOptional<FText> UOptimusNode_ResourceAccessorBase::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57918)

<a id="sym-57926"></a>

## UOptimusNode_ResourceAccessorBase::GetDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 62 · prototype

```
UOptimusComputeDataInterface * UOptimusNode_ResourceAccessorBase::GetDataInterface(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57919)

Комментарий исходника

```
IOptimusDataInterfaceProvider implementations
```

<a id="sym-57927"></a>

## UOptimusNode_ResourceAccessorBase::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 63 · function

```
int32 UOptimusNode_ResourceAccessorBase::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

AST · строки 63–63

```
63 Возвращает INDEX_NONE
```

<a id="sym-57928"></a>

## UOptimusNode_ResourceAccessorBase::GetComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 65 · prototype

```
UOptimusComponentSourceBinding * UOptimusNode_ResourceAccessorBase::GetComponentBinding(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57920)

Комментарий исходника

```
Also IOptimusComponentBindingProvider implementation
```

<a id="sym-57929"></a>

## UOptimusNode_ResourceAccessorBase::GetDeprecatedBufferWriteType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 68 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EOptimusBufferWriteType UOptimusNode_ResourceAccessorBase::GetDeprecatedBufferWriteType() const
```

AST · строки 68–68

```
68 Возвращает WriteType_DEPRECATED
```

<a id="sym-57930"></a>

## UOptimusNode_ResourceAccessorBase::GetOutputPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 72 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EOptimusPinMutability UOptimusNode_ResourceAccessorBase::GetOutputPinMutability(const UOptimusNodePin * InPin) const
```

AST · строки 72–72

```
72 Возвращает EOptimusPinMutability::Mutable
```

<a id="sym-57931"></a>

## UOptimusNode_ResourceAccessorBase::PreDuplicateRequirementActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 75 · prototype

```
void UOptimusNode_ResourceAccessorBase::PreDuplicateRequirementActions(const UOptimusNodeGraph * InTargetGraph,FOptimusCompoundAction * InCompoundAction)
```

[Разбор связанной реализации](symbols-0058.md#sym-57911)

<a id="sym-57932"></a>

## UOptimusNode_ResourceAccessorBase::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 78 · prototype

```
void UOptimusNode_ResourceAccessorBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0058.md#sym-57912)

Комментарий исходника

```
UObject overrides
```

<a id="sym-57933"></a>

## UOptimusNode_ResourceAccessorBase::ExportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 79 · prototype

```
void UOptimusNode_ResourceAccessorBase::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57913)

<a id="sym-57934"></a>

## UOptimusNode_ResourceAccessorBase::ImportCustomProperties

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_ResourceAccessorBase.h, строка 80 · prototype

```
void UOptimusNode_ResourceAccessorBase::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0058.md#sym-57914)

<a id="sym-57935"></a>

## UOptimusNode_SetResource::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SetResource.cpp, строка 12 · function

```
int32 UOptimusNode_SetResource::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

AST · строки 12–24

```
14 Если (!InPin || InPin->GetParentPin() != nullptr)
16   Возвращает INDEX_NONE
18 Если (!ensure(GetPins().Contains(InPin)))
20   Возвращает INDEX_NONE
23 Возвращает UOptimusRawBufferDataInterface::GetWriteValueOutputIndex(EOptimusBufferWriteType::Write)
```

<a id="sym-57936"></a>

## UOptimusNode_SetResource::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SetResource.cpp, строка 27 · function

```
void UOptimusNode_SetResource::ConstructNode()
```

AST · строки 27–37

```
29 Если (const UOptimusResourceDescription* Res = GetResourceDescription())
31   Вызывает AddPinDirect( GetResourcePinName(0), EOptimusNodePinDirection::Input, Res->DataDomain, Res->DataType)
```

<a id="sym-57937"></a>

## UOptimusNode_SetResource::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SetResource.h, строка 17 · prototype

```
int32 UOptimusNode_SetResource::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57935)

Комментарий исходника

```
IOptimusDataInterfaceProvider implementations
```

<a id="sym-57938"></a>

## UOptimusNode_SetResource::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SetResource.h, строка 20 · prototype

```
void UOptimusNode_SetResource::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57936)

<a id="sym-57939"></a>

## UOptimusNode_SubGraphReference::UOptimusNode_SubGraphReference

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 17 · function

```
UOptimusNode_SubGraphReference::UOptimusNode_SubGraphReference()
```

Передаёт управление EnableDynamicPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EnableDynamicPins()
```

<a id="sym-57940"></a>

## UOptimusNode_SubGraphReference::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 22 · function

```
FText UOptimusNode_SubGraphReference::GetDisplayName() const
```

AST · строки 22–30

```
24 Если (SubGraph.Get())
26   Возвращает FText::FromString(SubGraph.Get()->GetName())
29 Возвращает FText::FromString("<graph missing>")
```

<a id="sym-57941"></a>

## UOptimusNode_SubGraphReference::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 33 · function

```
void UOptimusNode_SubGraphReference::ConstructNode()
```

AST · строки 33–52

```
35 Если (ensure(SubGraph.Get()))
37   Объявляет — const FOptimusDataTypeRegistry& TypeRegistry = FOptimusDataTypeRegistry::Get();
38   Объявляет — FOptimusDataTypeRef ComponentSourceType = TypeRegistry.FindType(*UOptimusComponentSourceBinding::StaticClass());
39   Записывает в DefaultComponentPin значение AddPinDirect(UOptimusNodeSubGraph::GraphDefaultComponentPinName, EOptimusNodePinDirection::Input, {}, ComponentSourceType)
43   Перебор — for (const FOptimusParameterBinding& Binding: SubGraph->InputBindings)
45     Вызывает AddPinDirect(Binding, EOptimusNodePinDirection::Input)
47   Перебор — for (const FOptimusParameterBinding& Binding: SubGraph->OutputBindings)
49     Вызывает AddPinDirect(Binding, EOptimusNodePinDirection::Output)
```

<a id="sym-57942"></a>

## UOptimusNode_SubGraphReference::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 54 · function

```
void UOptimusNode_SubGraphReference::InitializeTransientData()
```

AST · строки 54–59

```
56 Вызывает Super::InitializeTransientData()
58 Вызывает ResolveSubGraphPointerAndSubscribe()
```

<a id="sym-57943"></a>

## UOptimusNode_SubGraphReference::BeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 61 · function

```
void UOptimusNode_SubGraphReference::BeginDestroy()
```

AST · строки 61–66

```
63 Вызывает Super::BeginDestroy()
65 Вызывает UnsubscribeFromSubGraph()
```

<a id="sym-57944"></a>

## UOptimusNode_SubGraphReference::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 69 · function

```
FOptimusRoutedNodePin UOptimusNode_SubGraphReference::GetPinCounterpart(UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InTraversalContext) const
```

AST · строки 69–106

```
74 Если (!InNodePin || InNodePin->GetOwningNode() != this)
76   Возвращает {}
79 Если (!ensure(SubGraph.Get()))
81   Возвращает {}
84 Объявляет — UOptimusNode_GraphTerminal* CounterpartNode = nullptr;
85 Если (InNodePin->GetDirection() == EOptimusNodePinDirection::Input)
87   Записывает в CounterpartNode значение SubGraph->GetTerminalNode(EOptimusTerminalType::Entry)
89 Иначе
89   Если (InNodePin->GetDirection() == EOptimusNodePinDirection::Output)
91     Записывает в CounterpartNode значение SubGraph->GetTerminalNode(EOptimusTerminalType::Return)
94 Если (!ensure(CounterpartNode))
96   Возвращает {}
99 Объявляет — FOptimusRoutedNodePin Result{ CounterpartNode->FindPinFromPath(InNodePin->GetPinNamePath()), InTraversalContext };
103 Вызывает Result.TraversalContext.ReferenceNesting.Push(this)
105 Возвращает Result
```

<a id="sym-57945"></a>

## UOptimusNode_SubGraphReference::GetNodeGraphToShow

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 108 · function

```
UOptimusNodeGraph * UOptimusNode_SubGraphReference::GetNodeGraphToShow()
```

Возвращает результат SubGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает SubGraph.Get()
```

<a id="sym-57946"></a>

## UOptimusNode_SubGraphReference::GetReferencedSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 113 · function

```
UOptimusNodeSubGraph * UOptimusNode_SubGraphReference::GetReferencedSubGraph() const
```

Возвращает результат SubGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает SubGraph.Get()
```

<a id="sym-57947"></a>

## UOptimusNode_SubGraphReference::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 118 · function

```
UOptimusComponentSourceBinding * UOptimusNode_SubGraphReference::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

AST · строки 118–145

```
120 Если (!ensure(DefaultComponentPin.IsValid()))
122   Возвращает nullptr
125 Объявляет — const UOptimusNodeGraph* OwningGraph = GetOwningGraph();
126 Объявляет — TSet<UOptimusComponentSourceBinding*> Bindings = OwningGraph->GetComponentSourceBindingsForPin(DefaultComponentPin.Get(), InTraversalContext);
128 Если (!Bindings.IsEmpty() && ensure(Bindings.Num() == 1))
130   Возвращает Bindings.Array()[0]
134 Если (const UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(OwningGraph->GetCollectionOwner()))
136   Возвращает Deformer->GetPrimaryComponentBinding()
139 Если (const UOptimusNodeSubGraph* OwningSubGraph = Cast<UOptimusNodeSubGraph>(OwningGraph))
141   Возвращает OwningSubGraph->GetDefaultComponentBinding(InTraversalContext)
144 Возвращает nullptr
```

<a id="sym-57948"></a>

## UOptimusNode_SubGraphReference::GetDefaultComponentBindingPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 147 · function

```
UOptimusNodePin * UOptimusNode_SubGraphReference::GetDefaultComponentBindingPin() const
```

Возвращает результат DefaultComponentPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает DefaultComponentPin.Get()
```

<a id="sym-57949"></a>

## UOptimusNode_SubGraphReference::InitializeSerializedSubGraphName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 152 · function

```
void UOptimusNode_SubGraphReference::InitializeSerializedSubGraphName(FName InInitialSubGraphName)
```

Выполняет присваивание SubGraphName из InInitialSubGraphName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–156

```
154 Записывает в SubGraphName значение InInitialSubGraphName
```

<a id="sym-57950"></a>

## UOptimusNode_SubGraphReference::RefreshSerializedSubGraphName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 158 · function

```
void UOptimusNode_SubGraphReference::RefreshSerializedSubGraphName()
```

AST · строки 158–161

```
160 Записывает в SubGraphName значение SubGraph->GetFName()
```

<a id="sym-57951"></a>

## UOptimusNode_SubGraphReference::GetSerializedSubGraphName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 163 · function

```
FName UOptimusNode_SubGraphReference::GetSerializedSubGraphName() const
```

AST · строки 163–166

```
165 Возвращает SubGraphName
```

<a id="sym-57952"></a>

## UOptimusNode_SubGraphReference::ResolveSubGraphPointerAndSubscribe

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 168 · function

```
void UOptimusNode_SubGraphReference::ResolveSubGraphPointerAndSubscribe()
```

AST · строки 168–172

```
170 Записывает в SubGraph значение Cast<UOptimusNodeSubGraph>(GetOwningGraph()->FindGraphByName(GetSerializedSubGraphName()))
171 Вызывает SubscribeToSubGraph()
```

<a id="sym-57953"></a>

## UOptimusNode_SubGraphReference::SubscribeToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 174 · function

```
void UOptimusNode_SubGraphReference::SubscribeToSubGraph()
```

AST · строки 174–186

```
176 Если (ensure(SubGraph.IsValid() && !SubGraph->GetOnBindingArrayPasted().IsBoundToObject(this)))
178   Вызывает SubGraph->GetOnBindingArrayPasted().AddUObject(this, &UOptimusNode_SubGraphReference::RecreateBindingPins)
179   Вызывает SubGraph->GetOnBindingValueChanged().AddUObject(this, &UOptimusNode_SubGraphReference::SyncPinsToBindings)
180   Вызывает SubGraph->GetOnBindingArrayItemAdded().AddUObject(this, &UOptimusNode_SubGraphReference::AddPinForNewBinding)
181   Вызывает SubGraph->GetOnBindingArrayItemRemoved().AddUObject(this, &UOptimusNode_SubGraphReference::RemoveStalePins)
182   Вызывает SubGraph->GetOnBindingArrayCleared().AddUObject(this, &UOptimusNode_SubGraphReference::RemoveStalePins)
183   Вызывает SubGraph->GetOnBindingArrayItemMoved().AddUObject(this, &UOptimusNode_SubGraphReference::OnBindingMoved)
```

<a id="sym-57954"></a>

## UOptimusNode_SubGraphReference::UnsubscribeFromSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 188 · function

```
void UOptimusNode_SubGraphReference::UnsubscribeFromSubGraph() const
```

AST · строки 188–199

```
190 Если (SubGraph.IsValid())
192   Вызывает SubGraph->GetOnBindingArrayPasted().RemoveAll(this)
193   Вызывает SubGraph->GetOnBindingValueChanged().RemoveAll(this)
194   Вызывает SubGraph->GetOnBindingArrayItemAdded().RemoveAll(this)
195   Вызывает SubGraph->GetOnBindingArrayItemRemoved().RemoveAll(this)
196   Вызывает SubGraph->GetOnBindingArrayCleared().RemoveAll(this)
197   Вызывает SubGraph->GetOnBindingArrayItemMoved().RemoveAll(this)
```

<a id="sym-57955"></a>

## UOptimusNode_SubGraphReference::AddPinForNewBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 201 · function

```
void UOptimusNode_SubGraphReference::AddPinForNewBinding(FName InBindingArrayPropertyName)
```

AST · строки 201–227

```
203 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
204 Объявляет — EOptimusNodePinDirection NewPinDirection = EOptimusNodePinDirection::Unknown;
205 Объявляет — UOptimusNodePin* BeforePin = nullptr;
207 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName)
209   Записывает в BindingArrayPtr значение &SubGraph->InputBindings
210   Записывает в NewPinDirection значение EOptimusNodePinDirection::Input
211   Объявляет — TArray<UOptimusNodePin*> OutputPins = GetPinsByDirection(EOptimusNodePinDirection::Output, false);
212   Записывает в BeforePin значение OutputPins.Num() > 0 ? OutputPins[0] : nullptr
214 Иначе
214   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName)
216     Записывает в BindingArrayPtr значение &SubGraph->OutputBindings
217     Записывает в NewPinDirection значение EOptimusNodePinDirection::Output
218     Записывает в BeforePin значение nullptr
221 Если (BindingArrayPtr)
223   Вызывает check(BindingArrayPtr->Num() > 0)
224   Вызывает AddPin(BindingArrayPtr->Last(), NewPinDirection, BeforePin)
```

<a id="sym-57956"></a>

## UOptimusNode_SubGraphReference::RemoveStalePins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 229 · function

```
void UOptimusNode_SubGraphReference::RemoveStalePins(FName InBindingArrayPropertyName)
```

AST · строки 229–255

```
231 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
232 Объявляет — TArray<UOptimusNodePin*> PinsToCheck;
233 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName)
235   Записывает в BindingArrayPtr значение &SubGraph->InputBindings
236   Записывает в PinsToCheck значение GetBindingPinsByDirection(EOptimusNodePinDirection::Input)
238 Иначе
238   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName)
240     Записывает в BindingArrayPtr значение &SubGraph->OutputBindings
241     Записывает в PinsToCheck значение GetBindingPinsByDirection(EOptimusNodePinDirection::Output)
244 Перебор — for (UOptimusNodePin* Pin : PinsToCheck)
246   Объявляет — int32 Index = BindingArrayPtr->IndexOfByPredicate([ PinName = Pin->GetFName()](const FOptimusParameterBinding& InBinding){ return InBinding.Name == PinName; });
250   Если (Index == INDEX_NONE)
252     Вызывает RemovePin(Pin)
```

<a id="sym-57957"></a>

## UOptimusNode_SubGraphReference::RemoveStalePins::__anon5b639d270102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 246 · function

```
UOptimusNode_SubGraphReference::RemoveStalePins::__anon5b639d270102(const FOptimusParameterBinding& InBinding)
```

Лямбда AST · строки 246–248

```
246 Захват лямбды — [ PinName = Pin->GetFName()]
247 Возвращает InBinding.Name == PinName
```

<a id="sym-57958"></a>

## UOptimusNode_SubGraphReference::OnBindingMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 257 · function

```
void UOptimusNode_SubGraphReference::OnBindingMoved(FName InBindingArrayPropertyName)
```

AST · строки 257–305

```
259 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
260 Объявляет — TArray<UOptimusNodePin*> PinsToCheck;
261 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName)
263   Записывает в BindingArrayPtr значение &SubGraph->InputBindings
264   Записывает в PinsToCheck значение GetBindingPinsByDirection(EOptimusNodePinDirection::Input)
266 Иначе
266   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName)
268     Записывает в BindingArrayPtr значение &SubGraph->OutputBindings
269     Записывает в PinsToCheck значение GetBindingPinsByDirection(EOptimusNodePinDirection::Output)
272 Если (BindingArrayPtr)
274   Объявляет — TArray<FName> PinNames;
276   Перебор — for (UOptimusNodePin* Pin : PinsToCheck)
278     Вызывает PinNames.Add(Pin->GetFName())
281   Объявляет — TArray<FName> BindingNames;
282   Перебор — for (const FOptimusParameterBinding& Binding : *BindingArrayPtr)
284     Вызывает BindingNames.Add(Binding.Name)
287   Объявляет — FName PinName;
288   Объявляет — FName NextPinName;
289   Если (Optimus::FindMovedItemInNameArray(PinNames, BindingNames, PinName, NextPinName))
291     Объявляет — const int32 PinIndex = PinsToCheck.IndexOfByPredicate([PinName](const UOptimusNodePin* InPin) { return InPin->GetFName() == PinName; });
296     Объявляет — const int32 NextPinIndex = NextPinName == NAME_None ? INDEX_NONE : PinsToCheck.IndexOfByPredicate([NextPinName](const UOptimusNodePin* InPin) { return InPin->GetFName() == NextPinName; });
302     Вызывает MovePin(PinsToCheck[PinIndex], NextPinIndex != INDEX_NONE ? PinsToCheck[NextPinIndex] : nullptr)
```

<a id="sym-57959"></a>

## UOptimusNode_SubGraphReference::OnBindingMoved::__anon5b639d270202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 292 · function

```
UOptimusNode_SubGraphReference::OnBindingMoved::__anon5b639d270202(const UOptimusNodePin* InPin)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [PinName]
293 Возвращает InPin->GetFName() == PinName
```

<a id="sym-57960"></a>

## UOptimusNode_SubGraphReference::OnBindingMoved::__anon5b639d270302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 298 · function

```
UOptimusNode_SubGraphReference::OnBindingMoved::__anon5b639d270302(const UOptimusNodePin* InPin)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [NextPinName]
299 Возвращает InPin->GetFName() == NextPinName
```

<a id="sym-57961"></a>

## UOptimusNode_SubGraphReference::RecreateBindingPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 307 · function

```
void UOptimusNode_SubGraphReference::RecreateBindingPins(FName InBindingArrayPropertyName)
```

AST · строки 307–344

```
309 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
310 Объявляет — EOptimusNodePinDirection NewPinDirection = EOptimusNodePinDirection::Unknown;
311 Объявляет — TArray<UOptimusNodePin*> PinsToRemove;
312 Объявляет — UOptimusNodePin* BeforePin = nullptr;
314 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName)
316   Записывает в BindingArrayPtr значение &SubGraph->InputBindings
317   Записывает в NewPinDirection значение EOptimusNodePinDirection::Input
318   Записывает в PinsToRemove значение GetBindingPinsByDirection(EOptimusNodePinDirection::Input)
320   Объявляет — TArray<UOptimusNodePin*> OutputPins = GetPinsByDirection(EOptimusNodePinDirection::Output, false);
321   Записывает в BeforePin значение OutputPins.Num() > 0 ? OutputPins[0] : nullptr
323 Иначе
323   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName)
325     Записывает в BindingArrayPtr значение &SubGraph->OutputBindings
326     Записывает в NewPinDirection значение EOptimusNodePinDirection::Output
327     Записывает в PinsToRemove значение GetBindingPinsByDirection(EOptimusNodePinDirection::Output)
329     Записывает в BeforePin значение nullptr
332 Если (BindingArrayPtr)
334   Перебор — for (UOptimusNodePin* Pin : PinsToRemove)
336     Вызывает RemovePin(Pin)
339   Перебор — for (const FOptimusParameterBinding& Binding : *BindingArrayPtr)
341     Вызывает AddPin(Binding, NewPinDirection, BeforePin)
```

<a id="sym-57962"></a>

## UOptimusNode_SubGraphReference::SyncPinsToBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 346 · function

```
void UOptimusNode_SubGraphReference::SyncPinsToBindings(FName InBindingArrayPropertyName)
```

AST · строки 346–383

```
348 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
350 Объявляет — TArray<UOptimusNodePin*> BindingPins;
351 Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::InputBindingsPropertyName)
353   Записывает в BindingArrayPtr значение &SubGraph->InputBindings
354   Записывает в BindingPins значение GetBindingPinsByDirection(EOptimusNodePinDirection::Input)
356 Иначе
356   Если (InBindingArrayPropertyName == UOptimusNodeSubGraph::OutputBindingsPropertyName)
358     Записывает в BindingArrayPtr значение &SubGraph->OutputBindings
359     Записывает в BindingPins значение GetBindingPinsByDirection(EOptimusNodePinDirection::Output)
362 Если (BindingArrayPtr)
364   Вызывает check(BindingArrayPtr->Num() == BindingPins.Num())
365   Цикл — for (int32 Index = 0 ; Index < BindingArrayPtr->Num(); Index++)
367     Объявляет — UOptimusNodePin* BindingPin = BindingPins[Index];
368     Объявляет — const FOptimusParameterBinding& Binding = (*BindingArrayPtr)[Index];
369     Если (BindingPin->GetFName() != Binding.Name)
371       Вызывает SetPinName(BindingPin, Binding.Name)
373     Если (BindingPin->GetDataType() != Binding.DataType.Resolve())
375       Вызывает SetPinDataType(BindingPin, Binding.DataType)
377     Если (BindingPin->GetDataDomain() != Binding.DataDomain)
379       Вызывает SetPinDataDomain(BindingPin, Binding.DataDomain)
```

<a id="sym-57963"></a>

## UOptimusNode_SubGraphReference::GetBindingPinsByDirection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.cpp, строка 385 · function

```
TArray<UOptimusNodePin * > UOptimusNode_SubGraphReference::GetBindingPinsByDirection(EOptimusNodePinDirection InDirection)
```

AST · строки 385–392

```
387 Объявляет — TArray<UOptimusNodePin*> Results = GetPinsByDirection(InDirection, false);
389 Вызывает Results.Remove(DefaultComponentPin.Get())
391 Возвращает Results
```

<a id="sym-57964"></a>

## UOptimusNode_SubGraphReference::UOptimusNode_SubGraphReference

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 28 · prototype

```
UE_API UOptimusNode_SubGraphReference::UOptimusNode_SubGraphReference()
```

[Разбор связанной реализации](symbols-0058.md#sym-57939)

<a id="sym-57965"></a>

## UOptimusNode_SubGraphReference::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 31 · function

```
FName UOptimusNode_SubGraphReference::GetNodeCategory() const
```

AST · строки 31–31

```
31 Возвращает NAME_None
```

<a id="sym-57966"></a>

## UOptimusNode_SubGraphReference::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 32 · prototype

```
UE_API FText UOptimusNode_SubGraphReference::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57940)

<a id="sym-57967"></a>

## UOptimusNode_SubGraphReference::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 33 · prototype

```
UE_API void UOptimusNode_SubGraphReference::ConstructNode()
```

[Разбор связанной реализации](symbols-0058.md#sym-57941)

<a id="sym-57968"></a>

## UOptimusNode_SubGraphReference::BeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 36 · prototype

```
UE_API void UOptimusNode_SubGraphReference::BeginDestroy()
```

[Разбор связанной реализации](symbols-0058.md#sym-57943)

Комментарий исходника

```
UObject overrides
```

<a id="sym-57969"></a>

## UOptimusNode_SubGraphReference::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 39 · prototype

```
UE_API FOptimusRoutedNodePin UOptimusNode_SubGraphReference::GetPinCounterpart(UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InTraversalContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57944)

Комментарий исходника

```
IOptimusNodePinRouter implementation
```

<a id="sym-57970"></a>

## UOptimusNode_SubGraphReference::GetNodeGraphToShow

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 45 · prototype

```
UE_API UOptimusNodeGraph * UOptimusNode_SubGraphReference::GetNodeGraphToShow()
```

[Разбор связанной реализации](symbols-0058.md#sym-57945)

Комментарий исходника

```
IOptimusNodeGraphProvider
```

<a id="sym-57971"></a>

## UOptimusNode_SubGraphReference::GetReferencedSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 48 · prototype

```
UE_API UOptimusNodeSubGraph * UOptimusNode_SubGraphReference::GetReferencedSubGraph() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57946)

Комментарий исходника

```
IOptimusNodeSubGraphReferencer
```

<a id="sym-57972"></a>

## UOptimusNode_SubGraphReference::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 49 · prototype

```
UE_API UOptimusComponentSourceBinding * UOptimusNode_SubGraphReference::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

[Разбор связанной реализации](symbols-0058.md#sym-57947)

<a id="sym-57973"></a>

## UOptimusNode_SubGraphReference::GetDefaultComponentBindingPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 50 · prototype

```
UE_API UOptimusNodePin * UOptimusNode_SubGraphReference::GetDefaultComponentBindingPin() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57948)

<a id="sym-57974"></a>

## UOptimusNode_SubGraphReference::InitializeSerializedSubGraphName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 53 · prototype

```
UE_API void UOptimusNode_SubGraphReference::InitializeSerializedSubGraphName(FName InInitialSubGraphName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57949)

Комментарий исходника

```
Only used during node creation, cannot be used to reference a different graph once node is constructed
```

<a id="sym-57975"></a>

## UOptimusNode_SubGraphReference::RefreshSerializedSubGraphName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 54 · prototype

```
UE_API void UOptimusNode_SubGraphReference::RefreshSerializedSubGraphName()
```

[Разбор связанной реализации](symbols-0058.md#sym-57950)

<a id="sym-57976"></a>

## UOptimusNode_SubGraphReference::GetSerializedSubGraphName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 55 · prototype

```
UE_API FName UOptimusNode_SubGraphReference::GetSerializedSubGraphName() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57951)

<a id="sym-57977"></a>

## UOptimusNode_SubGraphReference::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 59 · prototype

```
UE_API void UOptimusNode_SubGraphReference::InitializeTransientData()
```

[Разбор связанной реализации](symbols-0058.md#sym-57942)

Комментарий исходника

```
UOptimusNode overrides
```

<a id="sym-57978"></a>

## UOptimusNode_SubGraphReference::ResolveSubGraphPointerAndSubscribe

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 61 · prototype

```
UE_API void UOptimusNode_SubGraphReference::ResolveSubGraphPointerAndSubscribe()
```

[Разбор связанной реализации](symbols-0058.md#sym-57952)

<a id="sym-57979"></a>

## UOptimusNode_SubGraphReference::SubscribeToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 62 · prototype

```
UE_API void UOptimusNode_SubGraphReference::SubscribeToSubGraph()
```

[Разбор связанной реализации](symbols-0058.md#sym-57953)

<a id="sym-57980"></a>

## UOptimusNode_SubGraphReference::UnsubscribeFromSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 63 · prototype

```
UE_API void UOptimusNode_SubGraphReference::UnsubscribeFromSubGraph() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57954)

<a id="sym-57981"></a>

## UOptimusNode_SubGraphReference::AddPinForNewBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 65 · prototype

```
UE_API void UOptimusNode_SubGraphReference::AddPinForNewBinding(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57955)

<a id="sym-57982"></a>

## UOptimusNode_SubGraphReference::RemoveStalePins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 66 · prototype

```
UE_API void UOptimusNode_SubGraphReference::RemoveStalePins(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57956)

<a id="sym-57983"></a>

## UOptimusNode_SubGraphReference::OnBindingMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 67 · prototype

```
UE_API void UOptimusNode_SubGraphReference::OnBindingMoved(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57958)

<a id="sym-57984"></a>

## UOptimusNode_SubGraphReference::RecreateBindingPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 68 · prototype

```
UE_API void UOptimusNode_SubGraphReference::RecreateBindingPins(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57961)

<a id="sym-57985"></a>

## UOptimusNode_SubGraphReference::SyncPinsToBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 69 · prototype

```
UE_API void UOptimusNode_SubGraphReference::SyncPinsToBindings(FName InBindingArrayPropertyName)
```

[Разбор связанной реализации](symbols-0058.md#sym-57962)

<a id="sym-57986"></a>

## UOptimusNode_SubGraphReference::GetBindingPinsByDirection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/Nodes/OptimusNode_SubGraphReference.h, строка 71 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNode_SubGraphReference::GetBindingPinsByDirection(EOptimusNodePinDirection InDirection)
```

[Разбор связанной реализации](symbols-0058.md#sym-57963)

<a id="sym-57987"></a>

## UOptimusActionStack::UOptimusActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 13 · function

```
UOptimusActionStack::UOptimusActionStack()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-57988"></a>

## UOptimusActionStack::RunAction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 19 · function

```
bool UOptimusActionStack::RunAction(TSharedPtr<FOptimusAction> InAction)
```

AST · строки 19–70

```
21 Если (!ensureMsgf(!bIsRunningAction, TEXT("RunAction is not re-entrant")))
23   Возвращает false
27 Объявляет — TGuardValue<bool> RunningActionScope(bIsRunningAction, true);
29 Если (ActionScopes.Num() == 0)
31   Объявляет — IOptimusPathResolver* Root = GetGraphCollectionRoot();
32   Если (!Root)
34     Возвращает false
37   Объявляет — const bool bTransacted = BeginScopeFunc && EndScopeFunc;
39   Если (!InAction->Do(Root))
41     Возвращает false
46   Вызывает Actions.SetNum(CurrentActionIndex)
48   Вызывает Actions.Add(InAction)
50   Если (bTransacted)
52     Операция — CurrentActionIndex++
57     Объявляет — int32 TransactionId = BeginScopeFunc(this, InAction->GetTitle());
59     Операция — TransactedActionIndex++
61     Вызывает EndScopeFunc(TransactionId)
64 Иначе
66   Вызывает ActionScopes.Last()->AddSubAction(InAction)
69 Возвращает true
```

<a id="sym-57989"></a>

## UOptimusActionStack::RunAction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 73 · function

```
bool UOptimusActionStack::RunAction(FOptimusAction * InAction)
```

AST · строки 73–76

```
75 Возвращает RunAction(TSharedPtr<FOptimusAction>(InAction))
```

<a id="sym-57990"></a>

## UOptimusActionStack::Redo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 79 · function

```
bool UOptimusActionStack::Redo()
```

AST · строки 79–88

```
81 Если (CurrentActionIndex == Actions.Num())
84   Возвращает false
87 Возвращает Actions[CurrentActionIndex++]->Do(GetGraphCollectionRoot())
```

<a id="sym-57991"></a>

## UOptimusActionStack::Undo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 91 · function

```
bool UOptimusActionStack::Undo()
```

AST · строки 91–100

```
93 Если (CurrentActionIndex == 0)
96   Возвращает false
99 Возвращает Actions[--CurrentActionIndex]->Undo(GetGraphCollectionRoot())
```

<a id="sym-57992"></a>

## UOptimusActionStack::PostTransacted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 104 · function

```
void UOptimusActionStack::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 104–130

```
106 Если (TransactionEvent.GetEventType() != ETransactionObjectEventType::UndoRedo)
108   Завершает вызов без значения
113 Цикл с условием — while (TransactedActionIndex < CurrentActionIndex)
115   Если (!Undo())
117     Завершает вызов без значения
123 Цикл с условием — while (TransactedActionIndex > CurrentActionIndex)
125   Если (!Redo())
127     Завершает вызов без значения
```

<a id="sym-57993"></a>

## UOptimusActionStack::OpenActionScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 134 · function

```
void UOptimusActionStack::OpenActionScope(const FString & InTitle)
```

AST · строки 134–137

```
136 Вызывает ActionScopes.Add(MakeShared<FOptimusCompoundAction>(InTitle))
```

<a id="sym-57994"></a>

## UOptimusActionStack::CloseActionScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 140 · function

```
bool UOptimusActionStack::CloseActionScope()
```

AST · строки 140–153

```
142 Если (ensure(ActionScopes.Num() > 0))
144   Объявляет — TSharedPtr<FOptimusCompoundAction> Action = ActionScopes.Pop();
146   Если (Action->HasSubActions())
148     Возвращает RunAction(Action)
152 Возвращает false
```

<a id="sym-57995"></a>

## UOptimusActionStack::GetGraphCollectionRoot

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 156 · function

```
IOptimusPathResolver * UOptimusActionStack::GetGraphCollectionRoot() const
```

AST · строки 156–159

```
158 Возвращает Cast<IOptimusPathResolver>(GetOuter())
```

<a id="sym-57996"></a>

## UOptimusActionStack::SetTransactionScopeFunctions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 162 · function

```
void UOptimusActionStack::SetTransactionScopeFunctions(TFunction<int (UObject * TransactObject,const FString & Title)> InBeginScopeFunc,TFunction<void (int InTransactionId)> InEndScopeFunc)
```

AST · строки 162–169

```
167 Записывает в BeginScopeFunc значение InBeginScopeFunc
168 Записывает в EndScopeFunc значение InEndScopeFunc
```

<a id="sym-57997"></a>

## FOptimusActionScope::FOptimusActionScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 172 · function

```
FOptimusActionScope::FOptimusActionScope(UOptimusActionStack & InActionStack,const FString & InTitle)
```

AST · строки 172–179

```
175 Инициализирует — : ActionStack(InActionStack)
178 Вызывает ActionStack.OpenActionScope(InTitle)
```

<a id="sym-57998"></a>

## FOptimusActionScope::~FOptimusActionScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 182 · function

```
FOptimusActionScope::~FOptimusActionScope()
```

Передаёт управление ActionStack.CloseActionScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает ActionStack.CloseActionScope()
```

<a id="sym-57999"></a>

## FOptimusActionScope::SetTitle

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusActionStack.cpp, строка 187 · function

```
void FOptimusActionScope::SetTitle(const FString & InTitle)
```

AST · строки 187–190

```
189 Вызывает ActionStack.ActionScopes.Last()->SetTitle(InTitle)
```

<a id="sym-58000"></a>

## UOptimusComponentSource::IsUsableAsPrimarySource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 13 · function

```
bool UOptimusComponentSource::IsUsableAsPrimarySource() const
```

AST · строки 13–16

```
15 Возвращает GetComponentClass()->IsChildOf<USkinnedMeshComponent>()
```


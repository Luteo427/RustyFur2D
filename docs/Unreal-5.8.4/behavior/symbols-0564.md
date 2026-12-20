# Записи 563001–564000

[По модулям](README.md) · [Предыдущий том](symbols-0563.md) · [Следующий том](symbols-0565.md)

<a id="sym-563001"></a>

## UPCGComputeDataInterface::SetOutputPin

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 37 · function

```
void UPCGComputeDataInterface::SetOutputPin(FName InOutputPinLabel,const FName * InOptionalOutputPinLabelAlias)
```

AST · строки 37–41

```
39 Записывает в OutputPinLabel значение InOutputPinLabel
40 Записывает в OutputPinLabelAlias значение InOptionalOutputPinLabelAlias ? *InOptionalOutputPinLabelAlias : InOutputPinLabel
```

<a id="sym-563002"></a>

## UPCGComputeDataInterface::SetProducerSettings

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 43 · function

```
void UPCGComputeDataInterface::SetProducerSettings(const UPCGSettings * InProducerSettings)
```

AST · строки 43–47

```
45 Записывает в ResolvedProducerSettings значение InProducerSettings
46 Записывает в ProducerSettings значение ResolvedProducerSettings
```

<a id="sym-563003"></a>

## UPCGComputeDataInterface::GetProducerSettings

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 49 · function

```
const UPCGSettings * UPCGComputeDataInterface::GetProducerSettings() const
```

AST · строки 49–58

```
51 Если (!ResolvedProducerSettings)
53   Объявляет — FGCScopeGuard Guard;
54   Записывает в ResolvedProducerSettings значение ProducerSettings.Get()
57 Возвращает ResolvedProducerSettings
```

<a id="sym-563004"></a>

## UPCGComputeDataInterface::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 60 · function

```
void UPCGComputeDataInterface::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 60–66

```
62 Вызывает Super::AddReferencedObjects(InThis, Collector)
64 Объявляет — UPCGComputeDataInterface* This = CastChecked<UPCGComputeDataInterface>(InThis);
65 Вызывает Collector.AddReferencedObject(This->ResolvedProducerSettings)
```

<a id="sym-563005"></a>

## UPCGComputeDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 68 · function

```
void UPCGComputeDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 68–91

```
70 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
73 Операция — ++GenerationCounter
75 Объявляет — const UPCGComputeDataInterface* DataInterface = CastChecked<UPCGComputeDataInterface>(InDataInterface);
76 Записывает в ProducerSettings значение DataInterface->GetProducerSettings()
77 Записывает в bProducedByCPU значение DataInterface->IsProducedByCPU()
78 Записывает в GraphBindingIndex значение DataInterface->GetGraphBindingIndex()
79 Записывает в ProducerKernel значение DataInterface->GetProducerKernel()
80 Записывает в DownstreamInputPinLabelAliases значение DataInterface->GetDownstreamInputPinLabelAliases()
83 Если (!bProducedByCPU)
86   Записывает в OutputPinLabel значение DataInterface->GetOutputPinLabel()
89   Записывает в OutputPinLabelAlias значение DataInterface->GetOutputPinLabelAlias()
```

<a id="sym-563006"></a>

## UPCGComputeDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 93 · function

```
void UPCGComputeDataProvider::Reset()
```

AST · строки 93–107

```
95 Вызывает Super::Reset()
98 Операция — ++GenerationCounter
100 Записывает в ProducerKernel значение nullptr
101 Записывает в ProducerSettings значение nullptr
102 Записывает в GraphBindingIndex значение INDEX_NONE
103 Записывает в OutputPinLabel значение NAME_None
104 Записывает в OutputPinLabelAlias значение NAME_None
105 Вызывает DownstreamInputPinLabelAliases.Empty()
106 Записывает в bProducedByCPU значение false
```

<a id="sym-563007"></a>

## UPCGComputeDataProvider::GetProducerSettings

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 109 · function

```
const UPCGSettings * UPCGComputeDataProvider::GetProducerSettings() const
```

AST · строки 109–112

```
111 Возвращает ProducerSettings
```

<a id="sym-563008"></a>

## UPCGComputeDataProvider::SetProducerSettings

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 114 · function

```
void UPCGComputeDataProvider::SetProducerSettings(const UPCGSettings * InSettings)
```

Выполняет присваивание ProducerSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в ProducerSettings значение InSettings
```

<a id="sym-563009"></a>

## UPCGComputeDataProvider::NotifyProducerUploadedData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 120 · function

```
void UPCGComputeDataProvider::NotifyProducerUploadedData(UPCGDataBinding * InBinding)
```

AST · строки 120–147

```
122 Объявляет — const UPCGSettings* LocalProducerSettings = GetProducerSettings();
124 Если (LocalProducerSettings && !LocalProducerSettings->ShouldExecuteOnGPU())
126   Объявляет — const UPCGNode* ProducerNode = Cast<UPCGNode>(LocalProducerSettings->GetOuter());
129   Если (!ProducerNode)
131     Если (const UPCGGraph* Graph = Cast<UPCGGraph>(LocalProducerSettings->GetOuter()))
133       Если (Graph->GetInputNode() && Graph->GetInputNode()->GetSettings() == LocalProducerSettings)
135         Записывает в ProducerNode значение Graph->GetInputNode()
140   Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
141   Объявляет — FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr;
142   Если (ProducerNode && Context && Context->GetStack() && Context->ExecutionSource.IsValid())
144     Вызывает Context->ExecutionSource->GetExecutionState().GetInspection().NotifyCPUToGPUUpload(ProducerNode, Context->GetStack())
```

<a id="sym-563010"></a>

## UPCGExportableDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 150 · function

```
void UPCGExportableDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 150–183

```
152 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
154 Объявляет — const UPCGExportableDataInterface* DataInterface = CastChecked<UPCGExportableDataInterface>(InDataInterface);
155 Записывает в Binding значение CastChecked<UPCGDataBinding>(InBinding)
157 Записывает в ExportMode значение DataInterface->GetRequiresExport() ? EPCGExportMode::ComputeGraphOutput : EPCGExportMode::NoExport
160 Если (!IsProducedByCPU())
162   Ветка препроцессора — #if WITH_EDITOR
164     Объявляет — const UPCGSettings* LocalProducerSettings = GetProducerSettings();
165     Объявляет — const bool bCanInspectOrDebug = LocalProducerSettings && (!GetProducerKernel() || !GetProducerKernel()->IsPinInternal(GetOutputPinLabel()) || PCGComputeDataInterfaceHelpers::CVarEnableInternalKernelPinInspection.GetValueOnAnyThread());
167     Если (bCanInspectOrDebug)
169       Объявляет — const IPCGGraphExecutionSource* ExecutionSource = Binding->GetExecutionSource();
171       Если (LocalProducerSettings->bIsInspecting && ExecutionSource && ExecutionSource->GetExecutionState().GetInspection().IsInspecting())
173         Обновляет ExportMode операцией |= с EPCGExportMode::Inspection
176       Если (LocalProducerSettings->bDebug)
178         Обновляет ExportMode операцией |= с EPCGExportMode::DebugVisualization
```

<a id="sym-563011"></a>

## UPCGExportableDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 185 · function

```
void UPCGExportableDataProvider::Reset()
```

AST · строки 185–193

```
187 Вызывает Super::Reset()
189 Записывает в ExportMode значение EPCGExportMode::NoExport
190 Записывает в OnDataExported значение {}
191 Вызывает Binding.Reset()
192 Записывает в PinDataDescription значение nullptr
```

<a id="sym-563012"></a>

## UPCGExportableDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 195 · function

```
bool UPCGExportableDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 195–210

```
197 Вызывает check(InBinding)
199 Если (!Super::PrepareForExecute_GameThread(InBinding))
201   Возвращает false
204 Если (!PinDataDescription)
206   Записывает в PinDataDescription значение InBinding->GetCachedKernelPinDataDesc(GetGraphBindingIndex())
209 Возвращает true
```

<a id="sym-563013"></a>

## PCGKernelParamsHelpers::WriteKernelParamValue

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 215 · function

```
void PCGKernelParamsHelpers::WriteKernelParamValue(uint8 * OutBuffer,uint32 InOffset,const FPCGKernelOverridableParam & InParam,const FPCGKernelParams & InKernelParams)
```

AST · строки 215–293

```
217 Выбор ветви — switch (InParam.UnderlyingType)
219   Ветка EPCGMetadataTypes::Boolean
221     Объявляет — const uint32 Value = InKernelParams.GetValueBool(InParam.Label) ? 1u : 0u;
222     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(uint32))
223     Выходит из ближайшего цикла или switch — break;
225   Ветка EPCGMetadataTypes::Enum
227     Объявляет — const uint32 Value = InKernelParams.GetValueEnumAsUint(InParam.Label);
228     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(uint32))
229     Выходит из ближайшего цикла или switch — break;
231   Ветка EPCGMetadataTypes::Integer32
232   Ветка EPCGMetadataTypes::Integer64
234     Объявляет — const int32 Value = InKernelParams.GetValueInt(InParam.Label);
235     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(int32))
236     Выходит из ближайшего цикла или switch — break;
238   Ветка EPCGMetadataTypes::Float
240     Объявляет — const float Value = InKernelParams.GetValueFloat(InParam.Label);
241     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(float))
242     Выходит из ближайшего цикла или switch — break;
244   Ветка EPCGMetadataTypes::Double
246     Объявляет — const float Value = static_cast<float>(InKernelParams.GetValueDouble(InParam.Label));
247     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(float))
248     Выходит из ближайшего цикла или switch — break;
250   Ветка EPCGMetadataTypes::Vector2
252     Объявляет — const FVector2f Value(InKernelParams.GetValueVector2D(InParam.Label));
253     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(FVector2f))
254     Выходит из ближайшего цикла или switch — break;
256   Ветка EPCGMetadataTypes::Vector
258     Объявляет — const FVector3f Value(InKernelParams.GetValueVector(InParam.Label));
259     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(FVector3f))
260     Выходит из ближайшего цикла или switch — break;
262   Ветка EPCGMetadataTypes::Rotator
265     Объявляет — const FRotator Rot = InKernelParams.GetValueRotator(InParam.Label);
266     Объявляет — const FVector3f Value(static_cast<float>(Rot.Pitch), static_cast<float>(Rot.Yaw), static_cast<float>(Rot.Roll));
267     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(FVector3f))
268     Выходит из ближайшего цикла или switch — break;
270   Ветка EPCGMetadataTypes::Vector4
272     Объявляет — const FVector4f Value(InKernelParams.GetValueVector4(InParam.Label));
273     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(FVector4f))
274     Выходит из ближайшего цикла или switch — break;
276   Ветка EPCGMetadataTypes::Quaternion
278     Объявляет — const FQuat Quat = InKernelParams.GetValueQuat(InParam.Label);
279     Объявляет — const FVector4f Value(static_cast<float>(Quat.X), static_cast<float>(Quat.Y), static_cast<float>(Quat.Z), static_cast<float>(Quat.W));
280     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(FVector4f))
281     Выходит из ближайшего цикла или switch — break;
283   Ветка EPCGMetadataTypes::Transform
285     Объявляет — const FMatrix44f Value(InKernelParams.GetValueTransform(InParam.Label).ToMatrixWithScale());
286     Вызывает FMemory::Memcpy(OutBuffer + InOffset, &Value, sizeof(FMatrix44f))
287     Выходит из ближайшего цикла или switch — break;
289   Ветка default
290     Вызывает ensureMsgf(false, TEXT("Unsupported EPCGMetadataTypes in kernel param value write."))
291     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-563014"></a>

## FPCGKernelParamLayout::Build

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 296 · function

```
FPCGKernelParamLayout FPCGKernelParamLayout::Build(const TArray<FPCGKernelOverridableParam> & InParams)
```

AST · строки 296–343

```
298 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGKernelParamLayout::Build)
299 Объявляет — FPCGKernelParamLayout Layout;
301 Если (InParams.IsEmpty())
303   Возвращает Layout
308 Объявляет — FShaderParametersMetadataBuilder TempBuilder;
309 Объявляет — TArray<FShaderParametersMetadata*> TempNestedStructs;
313 Объявляет — TArray<FString> TempNames;
314 Вызывает TempNames.Reserve(InParams.Num())
316 Перебор — for (const FPCGKernelOverridableParam& Param : InParams)
318   Вызывает TempNames.Add(Param.Label.ToString())
319   Объявляет — const FPCGKernelOverridableParamTypeInfo& TypeInfo = FPCGKernelOverridableParamTypeInfo::Get(Param.UnderlyingType);
320   Вызывает ComputeFramework::AddParamForType(TempBuilder, *TempNames.Last(), TypeInfo.GetShaderValueType(/*bForShaderParamStruct=*/true), TempNestedStructs)
323 Объявляет — FShaderParametersMetadata* TempMetadata = TempBuilder.Build(FShaderParametersMetadata::EUseCase::ShaderParameterStruct, TEXT("Temp"));
325 Объявляет — const TArray<FShaderParametersMetadata::FMember>& Members = TempMetadata->GetMembers();
326 Вызывает Layout.ParamOffsets.SetNum(Members.Num())
328 Цикл — for (int32 i = 0; i < Members.Num(); ++i)
330   Записывает в Layout.ParamOffsets[i] значение Members[i].GetOffset()
333 Записывает в Layout.BufferSize значение TempMetadata->GetSize()
336 Операция — delete TempMetadata
337 Перебор — for (FShaderParametersMetadata* Nested : TempNestedStructs)
339   Операция — delete Nested
342 Возвращает Layout
```

<a id="sym-563015"></a>

## UPCGKernelParamsDataInterface::GetKernelParamLayout

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 345 · function

```
const FPCGKernelParamLayout & UPCGKernelParamsDataInterface::GetKernelParamLayout() const
```

Границы Ctags · строки 345–356

```
347 Если (!CachedKernelParamLayout.IsValid())
349   Если (const UPCGComputeKernel* Kernel = GetProducerKernel())
351     Записывает в CachedKernelParamLayout значение FPCGKernelParamLayout::Build(Kernel->GetCachedOverridableParams())
355 Возвращает CachedKernelParamLayout
```

<a id="sym-563016"></a>

## UPCGKernelParamsDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 358 · function

```
UComputeDataProvider * UPCGKernelParamsDataInterface::CreateDataProvider() const
```

AST · строки 358–361

```
360 Возвращает NewObject<UPCGKernelParamsDataProvider>()
```

<a id="sym-563017"></a>

## UPCGKernelParamsDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 363 · function

```
void UPCGKernelParamsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 363–380

```
365 Ветка препроцессора — #if WITH_EDITOR
366   Если (GetProducerKernel())
368     Перебор — for (const FPCGKernelOverridableParam& OverridableParam : GetProducerKernel()->GetCachedOverridableParams())
370       Объявляет — const FPCGKernelOverridableParamTypeInfo& TypeInfo = FPCGKernelOverridableParamTypeInfo::Get(OverridableParam.UnderlyingType);
372       Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(FString::Format(TEXT("Get{0}Internal"), { OverridableParam.Label.ToString(), })) .AddReturnType(TypeInfo.GetShaderValueType())
377   Ветка препроцессора — #else
378     Вызывает checkf(false, TEXT("GetSupportedInputs should only be called during compute graph compilation, which is editor-only."))
```

<a id="sym-563018"></a>

## UPCGKernelParamsDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 382 · function

```
void UPCGKernelParamsDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

AST · строки 382–402

```
386 Если (const UPCGComputeKernel* Kernel = GetProducerKernel())
388   Если (!Kernel->GetCachedOverridableParams().IsEmpty())
390     Объявляет — FShaderParametersMetadataBuilder NestedBuilder;
391     Объявляет — TArray<FShaderParametersMetadata*> NestedStructs;
393     Вызывает AddKernelShaderParams(NestedBuilder, NestedStructs, InOutAllocations)
396     Объявляет — FShaderParametersMetadata* Metadata = NestedBuilder.Build(FShaderParametersMetadata::EUseCase::ShaderParameterStruct, UID);
397     Вызывает InOutAllocations.ShaderParameterMetadatas.Add(Metadata)
398     Вызывает InOutAllocations.ShaderParameterMetadatas.Append(NestedStructs)
399     Вызывает InOutBuilder.AddNestedStruct(UID, Metadata)
```

<a id="sym-563019"></a>

## UPCGKernelParamsDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 404 · function

```
void UPCGKernelParamsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 404–422

```
406 Ветка препроцессора — #if WITH_EDITOR
407   Если (GetProducerKernel())
409     Перебор — for (const FPCGKernelOverridableParam& OverridableParam : GetProducerKernel()->GetCachedOverridableParams())
411       Объявляет — const FPCGKernelOverridableParamTypeInfo& TypeInfo = FPCGKernelOverridableParamTypeInfo::Get(OverridableParam.UnderlyingType);
413       Обновляет OutHLSL операцией += с FString::Format(TEXT( "{2} {0}_{1};\n" "{2} Get{1}Internal_{0}() {{ return {0}_{1}; }}\n" ), { InDataInterfaceName, OverridableParam.Label.ToString(), TypeInfo.HLSLType })
419   Ветка препроцессора — #else
420     Вызывает checkf(false, TEXT("GetHLSL should only be called during compute graph compilation, which is editor-only."))
```

<a id="sym-563020"></a>

## UPCGKernelParamsDataInterface::AddKernelShaderParams

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 424 · function

```
void UPCGKernelParamsDataInterface::AddKernelShaderParams(FShaderParametersMetadataBuilder & InOutBuilder,TArray<FShaderParametersMetadata * > & InOutNestedStructs,FShaderParametersMetadataAllocations & InOutAllocations) const
```

AST · строки 424–441

```
426 Если (const UPCGComputeKernel* Kernel = GetProducerKernel())
431   Перебор — for (const FPCGKernelOverridableParam& Param : Kernel->GetCachedOverridableParams())
434     Объявляет — int32 NameIndex = InOutAllocations.Names.Add();
435     Записывает в InOutAllocations.Names[NameIndex] значение Param.Label.ToString()
437     Объявляет — const FPCGKernelOverridableParamTypeInfo& TypeInfo = FPCGKernelOverridableParamTypeInfo::Get(Param.UnderlyingType);
438     Вызывает ComputeFramework::AddParamForType(InOutBuilder, *InOutAllocations.Names[NameIndex], TypeInfo.GetShaderValueType(/*bForShaderParamStruct=*/true), InOutNestedStructs)
```

<a id="sym-563021"></a>

## UPCGKernelParamsDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 443 · function

```
void UPCGKernelParamsDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 443–449

```
445 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
447 Объявляет — const UPCGKernelParamsDataInterface* KernelParamsDI = CastChecked<UPCGKernelParamsDataInterface>(InDataInterface);
448 Записывает в CachedKernelParamLayout значение KernelParamsDI->GetKernelParamLayout()
```

<a id="sym-563022"></a>

## UPCGKernelParamsDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 451 · function

```
bool UPCGKernelParamsDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 451–463

```
453 Вызывает check(InBinding)
455 Если (!Super::PerformPreExecuteReadbacks_GameThread(InBinding))
457   Возвращает false
460 Записывает в CachedKernelParams значение InBinding->GetCachedKernelParams(GetProducerKernel())
462 Возвращает true
```

<a id="sym-563023"></a>

## UPCGKernelParamsDataProvider::WriteKernelParamValues

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 465 · function

```
void UPCGKernelParamsDataProvider::WriteKernelParamValues(uint8 * OutBuffer,const FPCGKernelParamLayout & InLayout) const
```

AST · строки 465–476

```
467 Вызывает check(GetProducerKernel())
468 Вызывает check(CachedKernelParams)
470 Объявляет — const TArray<FPCGKernelOverridableParam>& Params = GetProducerKernel()->GetCachedOverridableParams();
472 Цикл — for (int32 i = 0; i < Params.Num(); ++i)
474   Вызывает PCGKernelParamsHelpers::WriteKernelParamValue(OutBuffer, InLayout.ParamOffsets[i], Params[i], *CachedKernelParams)
```

<a id="sym-563024"></a>

## UPCGKernelParamsDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 478 · function

```
FComputeDataProviderRenderProxy * UPCGKernelParamsDataProvider::GetRenderProxy()
```

AST · строки 478–496

```
480 Если (!ensure(CachedKernelParams))
482   Возвращает new FPCGKernelParamsDataProviderProxy(TArray<uint8>(), /*InParameterStructSize=*/0)
485 Если (!ensure(CachedKernelParamLayout.IsValid()))
487   Возвращает new FPCGKernelParamsDataProviderProxy(TArray<uint8>(), /*InParameterStructSize=*/0)
490 Объявляет — TArray<uint8> ParameterData;
491 Вызывает ParameterData.SetNumZeroed(CachedKernelParamLayout.BufferSize)
493 Вызывает WriteKernelParamValues(ParameterData.GetData(), CachedKernelParamLayout)
495 Возвращает new FPCGKernelParamsDataProviderProxy(MoveTemp(ParameterData), CachedKernelParamLayout.BufferSize)
```

<a id="sym-563025"></a>

## UPCGKernelParamsDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 498 · function

```
void UPCGKernelParamsDataProvider::Reset()
```

AST · строки 498–503

```
500 Вызывает Super::Reset()
501 Записывает в CachedKernelParams значение nullptr
502 Записывает в CachedKernelParamLayout значение {}
```

<a id="sym-563026"></a>

## FPCGKernelParamsDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 505 · function

```
bool FPCGKernelParamsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 505–508

```
507 Возвращает ParameterStructSize == 0 || InValidationData.ParameterStructSize == static_cast<int32>(ParameterStructSize)
```

<a id="sym-563027"></a>

## FPCGKernelParamsDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 510 · function

```
void FPCGKernelParamsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 510–522

```
512 Если (ParameterData.IsEmpty())
514   Завершает вызов без значения
517 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InDispatchData.NumInvocations; ++InvocationIndex)
519   Объявляет — uint8* DestPtr = InDispatchData.ParameterBuffer + InDispatchData.ParameterBufferOffset + InvocationIndex * InDispatchData.ParameterBufferStride;
520   Вызывает FMemory::Memcpy(DestPtr, ParameterData.GetData(), ParameterData.Num())
```

<a id="sym-563028"></a>

## UPCGCustomKernelDataInterface::SetSettings

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 19 · function

```
void UPCGCustomKernelDataInterface::SetSettings(const UPCGSettings * InSettings)
```

AST · строки 19–23

```
21 Записывает в ResolvedSettings значение InSettings
22 Записывает в Settings значение ResolvedSettings
```

<a id="sym-563029"></a>

## UPCGCustomKernelDataInterface::GetSettings

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 25 · function

```
const UPCGSettings * UPCGCustomKernelDataInterface::GetSettings() const
```

AST · строки 25–34

```
27 Если (!ResolvedSettings)
29   Объявляет — FGCScopeGuard Guard;
30   Записывает в ResolvedSettings значение Settings.Get()
33 Возвращает ResolvedSettings
```

<a id="sym-563030"></a>

## UPCGCustomKernelDataInterface::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 36 · function

```
void UPCGCustomKernelDataInterface::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 36–42

```
38 Вызывает Super::AddReferencedObjects(InThis, Collector)
40 Объявляет — UPCGCustomKernelDataInterface* This = CastChecked<UPCGCustomKernelDataInterface>(InThis);
41 Вызывает Collector.AddReferencedObject(This->ResolvedSettings)
```

<a id="sym-563031"></a>

## UPCGCustomKernelDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 44 · function

```
void UPCGCustomKernelDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 44–74

```
46 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumThreads")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Uint, 3))
50 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetThreadCountMultiplier")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Uint))
54 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetSeed")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Uint))
58 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetSettingsSeed")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Uint))
62 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetComponentSeed")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Uint))
67 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetComponentBoundsMin")) .AddReturnType(EShaderFundamentalType::Float, 3)
71 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetComponentBoundsMax")) .AddReturnType(EShaderFundamentalType::Float, 3)
```

<a id="sym-563032"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 77 · function

```
FPCGCustomKernelDataInterfaceParameters, SHADER_PARAMETER(FUintVector3,NumThreads)
```

Границы Ctags · строки 77–89

```
88 Вызывает InOutBuilder.AddNestedStruct<FPCGCustomKernelDataInterfaceParameters>(UID)
```

<a id="sym-563033"></a>

## UPCGCustomKernelDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 91 · function

```
void UPCGCustomKernelDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 91–115

```
93 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
98 Обновляет OutHLSL операцией += с FString::Format(TEXT( "uint3 {DataInterfaceName}_NumThreads;\n" "uint {DataInterfaceName}_ThreadCountMultiplier;\n" "uint {DataInterfaceName}_Seed;\n" "uint {DataInterfaceName}_SeedSettings;\n" "uint {DataInterfaceName}_SeedComponent;\n" "float3 {DataInterfaceName}_ComponentBoundsMin;\n" "float3 {DataInterfaceName}_ComponentBoundsMax;\n" "\n" "uint3 GetNumThreads_{DataInterfaceName}()\n{\n\treturn {DataInterfaceName}_NumThreads;\n}\n\n" "uint GetThreadCountMultiplier_{DataInterfaceName}()\n{\n\treturn {DataInterfaceName}_ThreadCountMultiplier;\n}\n\n" "uint GetSeed_{DataInterfaceName}()\n{\n\treturn {DataInterfaceName}_Seed;\n}\n\n" "uint GetSettingsSeed_{DataInterfaceName}()\n{\n\treturn {DataInterfaceName}_SeedSettings;\n}\n\n" "uint GetComponentSeed_{DataInterfaceName}()\n{\n\treturn {DataInterfaceName}_SeedComponent;\n}\n\n" "float3 GetComponentBoundsMin_{DataInterfaceName}()\n{\n\treturn {DataInterfaceName}_ComponentBoundsMin;\n}\n\n" "float3 GetComponentBoundsMax_{DataInterfaceName}()\n{\n\treturn {DataInterfaceName}_ComponentBoundsMax;\n}\n\n"), TemplateArgs)
```

<a id="sym-563034"></a>

## UPCGCustomKernelDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 117 · function

```
UComputeDataProvider * UPCGCustomKernelDataInterface::CreateDataProvider() const
```

AST · строки 117–120

```
119 Возвращает NewObject<UPCGCustomComputeKernelDataProvider>()
```

<a id="sym-563035"></a>

## UPCGCustomComputeKernelDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 122 · function

```
void UPCGCustomComputeKernelDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 122–145

```
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCustomComputeKernelDataProvider::Initialize)
126 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
128 Объявляет — const UPCGCustomKernelDataInterface* DataInterface = CastChecked<UPCGCustomKernelDataInterface>(InDataInterface);
130 Объявляет — UPCGDataBinding* Binding = CastChecked<UPCGDataBinding>(InBinding);
131 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = Binding->GetExecutionSource();
132 Вызывает check(ExecutionSource)
134 Объявляет — const UPCGSettings* DataInterfaceSettings = DataInterface->GetSettings();
135 Вызывает check(DataInterfaceSettings)
136 Вызывает check(DataInterface->Kernel)
138 Записывает в Kernel значение DataInterface->Kernel
139 Записывает в ThreadCountMultiplier значение DataInterface->Kernel->GetThreadCountMultiplier()
140 Записывает в Seed значение static_cast<uint32>(DataInterfaceSettings->GetSeed(ExecutionSource))
141 Записывает в SeedSettings значение static_cast<uint32>(DataInterfaceSettings->Seed)
142 Записывает в SeedComponent значение static_cast<uint32>(ExecutionSource->GetExecutionState().GetSeed())
144 Записывает в SourceComponentBounds значение ExecutionSource->GetExecutionState().GetBounds()
```

<a id="sym-563036"></a>

## UPCGCustomComputeKernelDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 147 · function

```
bool UPCGCustomComputeKernelDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 147–151

```
149 Записывает в ThreadCount значение Kernel->ComputeThreadCount(InBinding)
150 Возвращает true
```

<a id="sym-563037"></a>

## UPCGCustomComputeKernelDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 153 · function

```
FComputeDataProviderRenderProxy * UPCGCustomComputeKernelDataProvider::GetRenderProxy()
```

AST · строки 153–156

```
155 Возвращает new FPCGCustomComputeKernelDataProviderProxy(ThreadCount, ThreadCountMultiplier, Seed, SeedSettings, SeedComponent, SourceComponentBounds)
```

<a id="sym-563038"></a>

## UPCGCustomComputeKernelDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 158 · function

```
void UPCGCustomComputeKernelDataProvider::Reset()
```

AST · строки 158–169

```
160 Записывает в Kernel значение nullptr
161 Записывает в ThreadCount значение -1
162 Записывает в ThreadCountMultiplier значение 0
163 Записывает в Seed значение 42
164 Записывает в SeedSettings значение 42
165 Записывает в SeedComponent значение 42
166 Записывает в SourceComponentBounds значение {}
168 Вызывает Super::Reset()
```

<a id="sym-563039"></a>

## FPCGCustomComputeKernelDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 171 · function

```
bool FPCGCustomComputeKernelDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 171–175

```
173 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters) && ThreadCount >= 0
```

<a id="sym-563040"></a>

## FPCGCustomComputeKernelDataProviderProxy::GetDispatchThreadCount

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 177 · function

```
int32 FPCGCustomComputeKernelDataProviderProxy::GetDispatchThreadCount(TArray<FIntVector> & InOutThreadCounts) const
```

AST · строки 177–182

```
180 Вызывает InOutThreadCounts.Emplace(FMath::Max(1, ThreadCount), 1, 1)
181 Возвращает InOutThreadCounts.Num()
```

<a id="sym-563041"></a>

## FPCGCustomComputeKernelDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.cpp, строка 184 · function

```
void FPCGCustomComputeKernelDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 184–207

```
186 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
187 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InDispatchData.NumInvocations; ++InvocationIndex)
189   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
193   Вызывает ensure(InDispatchData.bUnifiedDispatch || InDispatchData.NumInvocations == 1)
194   Записывает в Parameters.NumThreads.X значение static_cast<uint32>(ThreadCount)
195   Записывает в Parameters.NumThreads.Y значение Parameters.NumThreads.Z = 1u
196   Записывает в Parameters.ThreadCountMultiplier значение ThreadCountMultiplier
199   Записывает в Parameters.Seed значение Seed
200   Записывает в Parameters.SeedSettings значение SeedSettings
201   Записывает в Parameters.SeedComponent значение SeedComponent
204   Записывает в Parameters.ComponentBoundsMin значение (FVector3f)SourceComponentBounds.Min
205   Записывает в Parameters.ComponentBoundsMax значение (FVector3f)SourceComponentBounds.Max
```

<a id="sym-563042"></a>

## UPCGCustomKernelDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 26 · function

```
TCHAR const * UPCGCustomKernelDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGCustomKernel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("PCGCustomKernel")
```

<a id="sym-563043"></a>

## UPCGCustomKernelDataInterface::CanSupportUnifiedDispatch

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 27 · function

```
bool UPCGCustomKernelDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-563044"></a>

## UPCGCustomKernelDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 28 · prototype

```
UE_API void UPCGCustomKernelDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563031)

<a id="sym-563045"></a>

## UPCGCustomKernelDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 29 · prototype

```
UE_API void UPCGCustomKernelDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563046"></a>

## UPCGCustomKernelDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 30 · prototype

```
UE_API void UPCGCustomKernelDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563033)

<a id="sym-563047"></a>

## UPCGCustomKernelDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 31 · prototype

```
UE_API UComputeDataProvider * UPCGCustomKernelDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563034)

<a id="sym-563048"></a>

## UPCGCustomKernelDataInterface::IsExecutionInterface

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 33 · function

```
bool UPCGCustomKernelDataInterface::IsExecutionInterface() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-563049"></a>

## UPCGCustomKernelDataInterface::SetSettings

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 36 · prototype

```
void UPCGCustomKernelDataInterface::SetSettings(const UPCGSettings * InSettings)
```

[Разбор связанной реализации](symbols-0564.md#sym-563028)

<a id="sym-563050"></a>

## UPCGCustomKernelDataInterface::GetSettings

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 37 · prototype

```
const UPCGSettings * UPCGCustomKernelDataInterface::GetSettings() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563029)

<a id="sym-563051"></a>

## UPCGCustomKernelDataInterface::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 42 · prototype

```
void UPCGCustomKernelDataInterface::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0564.md#sym-563030)

<a id="sym-563052"></a>

## UPCGCustomComputeKernelDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 59 · prototype

```
bool UPCGCustomComputeKernelDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563036)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-563053"></a>

## UPCGCustomComputeKernelDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 63 · prototype

```
void UPCGCustomComputeKernelDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563035)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563054"></a>

## UPCGCustomComputeKernelDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 64 · prototype

```
FComputeDataProviderRenderProxy * UPCGCustomComputeKernelDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563037)

<a id="sym-563055"></a>

## UPCGCustomComputeKernelDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 65 · prototype

```
void UPCGCustomComputeKernelDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563038)

<a id="sym-563056"></a>

## FPCGCustomComputeKernelDataProviderProxy::FPCGCustomComputeKernelDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 84 · function

```
FPCGCustomComputeKernelDataProviderProxy::FPCGCustomComputeKernelDataProviderProxy(int32 InThreadCount,uint32 InThreadCountMultiplier,uint32 InSeed,uint32 InSeedSettings,uint32 InSeedComponent,const FBox & InSourceComponentBounds)
```

AST · строки 84–91

```
85 Инициализирует — : ThreadCount(InThreadCount) , ThreadCountMultiplier(InThreadCountMultiplier) , Seed(InSeed) , SeedSettings(InSeedSettings) , SeedComponent(InSeedComponent) , SourceComponentBounds(InSourceComponentBounds)
91 Пустое тело функции.
```

<a id="sym-563057"></a>

## FPCGCustomComputeKernelDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 94 · prototype

```
bool FPCGCustomComputeKernelDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563039)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563058"></a>

## FPCGCustomComputeKernelDataProviderProxy::GetDispatchThreadCount

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 95 · prototype

```
int32 FPCGCustomComputeKernelDataProviderProxy::GetDispatchThreadCount(TArray<FIntVector> & InOutThreadCounts) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563040)

<a id="sym-563059"></a>

## FPCGCustomComputeKernelDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGCustomKernelDataInterface.h, строка 96 · prototype

```
void FPCGCustomComputeKernelDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563041)

<a id="sym-563060"></a>

## PCGDataCollectionDataInterface::AddCommonFunctions

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 38 · function

```
void PCGDataCollectionDataInterface::AddCommonFunctions(TArray<FShaderFunctionDefinition> & OutFunctions)
```

AST · строки 38–47

```
40 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetElementCountMultiplier")) .AddReturnType(EShaderFundamentalType::Uint)
44 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetAllocatedNativePropertiesMask")) .AddReturnType(EShaderFundamentalType::Uint)
```

<a id="sym-563061"></a>

## PCGDataCollectionDataInterface::AddReadFunctions

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 50 · function

```
void PCGDataCollectionDataInterface::AddReadFunctions(TArray<FShaderFunctionDefinition> & OutFunctions,FMakeFunctionName MakeName)
```

AST · строки 50–291

```
53 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("LoadBufferInternal"))) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
59 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetNumData"))) .AddReturnType(EShaderFundamentalType::Uint)
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetDataNumAttributesInternal"))) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
68 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetNumElements"))) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
73 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetThreadData"))) .AddParam(EShaderFundamentalType::Uint) // InThreadIndex .AddParam(EShaderFundamentalType::Uint, 0, 0, EShaderParamModifier::Out) // OutDataIndex .AddParam(EShaderFundamentalType::Uint, 0, 0, EShaderParamModifier::Out) // OutElementIndex .AddReturnType(EShaderFundamentalType::Bool)
80 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetNumElements"))) .AddReturnType(EShaderFundamentalType::Uint)
84 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetElementAddressInternal"))) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Uint) // InElementIndex .AddParam(EShaderFundamentalType::Int)
91 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetElementAddressAndStrideInternal"))) .AddReturnType(EShaderFundamentalType::Uint, 2) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Uint) // InElementIndex .AddParam(EShaderFundamentalType::Int)
99 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetBool"))) .AddReturnType(EShaderFundamentalType::Bool) .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Uint)
106 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetInt"))) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
113 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFloat"))) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
120 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFloat2"))) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
127 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFloat3"))) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
134 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFloat4"))) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
141 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetRotator"))) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
148 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetQuat"))) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
155 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetTransform"))) .AddReturnType(EShaderFundamentalType::Float, 4, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
162 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetStringKey"))) .AddReturnType(EShaderFundamentalType::Int) // String key represented by int .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Uint)
169 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetName"))) .AddReturnType(EShaderFundamentalType::Int) // Name represented by int .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Uint)
177 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsBool"))) .AddReturnType(EShaderFundamentalType::Bool)
181 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsUint"))) .AddReturnType(EShaderFundamentalType::Uint)
185 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsInt"))) .AddReturnType(EShaderFundamentalType::Int)
189 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsFloat"))) .AddReturnType(EShaderFundamentalType::Float)
193 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsFloat2"))) .AddReturnType(EShaderFundamentalType::Float, 2)
197 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsFloat3"))) .AddReturnType(EShaderFundamentalType::Float, 3)
201 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsFloat4"))) .AddReturnType(EShaderFundamentalType::Float, 4)
205 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsRotator"))) .AddReturnType(EShaderFundamentalType::Float, 3)
209 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsQuat"))) .AddReturnType(EShaderFundamentalType::Float, 4)
213 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsTransform"))) .AddReturnType(EShaderFundamentalType::Float, 4, 4)
217 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsStringKey"))) .AddReturnType(EShaderFundamentalType::Int)
221 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetFirstAttributeAsName"))) .AddReturnType(EShaderFundamentalType::Int)
226 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetPosition"))) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint)
232 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetRotation"))) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
238 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetScale"))) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
244 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetBoundsMin"))) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
250 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetBoundsMax"))) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
256 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetColor"))) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
262 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetDensity"))) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
268 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetSeed"))) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
274 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetSteepness"))) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
280 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("IsPointRemoved"))) .AddReturnType(EShaderFundamentalType::Bool) .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint)
286 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("GetPointTransform"))) .AddReturnType(EShaderFundamentalType::Float, 4, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-563062"></a>

## PCGDataCollectionDataInterface::AddWriteFunctions

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 294 · function

```
void PCGDataCollectionDataInterface::AddWriteFunctions(TArray<FShaderFunctionDefinition> & OutFunctions,FMakeFunctionName MakeName)
```

AST · строки 294–477

```
297 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("StoreBufferInternal"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
303 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetAsExecutedInternal")))
307 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetBool"))) .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Uint) // AttributeId .AddParam(EShaderFundamentalType::Bool)
314 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetInt"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Int)
321 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetFloat"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
328 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetFloat2"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 2)
335 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetFloat3"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
342 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetFloat4"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4)
349 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetRotator"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
356 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetQuat"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4)
363 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetTransform"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4, 4)
370 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetStringKey"))) .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Uint) // AttributeId .AddParam(EShaderFundamentalType::Int)
377 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetName"))) .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Uint) // AttributeId .AddParam(EShaderFundamentalType::Int)
385 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("AtomicAddInt"))) .AddReturnType(EShaderFundamentalType::Int) // Value before it was incremented .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Int) // AttributeId .AddParam(EShaderFundamentalType::Int)
393 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("AtomicMaxUint"))) .AddReturnType(EShaderFundamentalType::Uint) // Value before max operation .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Int) // AttributeId .AddParam(EShaderFundamentalType::Uint)
402 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetPosition"))) .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint) // ElementIndex .AddParam(EShaderFundamentalType::Float, 3)
408 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetRotation"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4)
414 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetScale"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
420 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetBoundsMin"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
426 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetBoundsMax"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
432 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetColor"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4)
438 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetDensity"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
444 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetSeed"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Int)
450 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetSteepness"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
456 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("SetPointTransform"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4, 4)
463 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("RemovePoint"))) .AddParam(EShaderFundamentalType::Uint) // DataIndex .AddParam(EShaderFundamentalType::Uint)
468 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("InitializePoint"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
473 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(MakeName(TEXT("InitializeMetadata"))) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-563063"></a>

## UPCGDataCollectionDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 481 · function

```
void UPCGDataCollectionDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 481–497

```
483 Ветка препроцессора — #if WITH_EDITOR
484   Вызывает PCGDataCollectionDataInterface::AddCommonFunctions(OutFunctions)
486   Если (bLegacyAllowSettersOnInputs)
489     Вызывает PCGDataCollectionDataInterface::AddReadFunctions(OutFunctions, &PCGComputeHelpers::GetUAVFunction)
490     Вызывает PCGDataCollectionDataInterface::AddWriteFunctions(OutFunctions, &PCGComputeHelpers::GetUAVFunction)
492   Иначе
494     Вызывает PCGDataCollectionDataInterface::AddReadFunctions(OutFunctions, &PCGComputeHelpers::GetSRVFunction)
```

<a id="sym-563064"></a>

## UPCGDataCollectionDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 499 · function

```
void UPCGDataCollectionDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 499–506

```
501 Ветка препроцессора — #if WITH_EDITOR
502   Вызывает PCGDataCollectionDataInterface::AddCommonFunctions(OutFunctions)
503   Вызывает PCGDataCollectionDataInterface::AddReadFunctions(OutFunctions, &PCGComputeHelpers::GetUAVFunction)
504   Вызывает PCGDataCollectionDataInterface::AddWriteFunctions(OutFunctions, &PCGComputeHelpers::GetUAVFunction)
```

<a id="sym-563065"></a>

## SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 509 · function

```
FPCGDataCollectionDataInterfaceParameters, SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer,DataCollectionBufferSRV)
```

Границы Ctags · строки 509–522

```
521 Вызывает InOutBuilder.AddNestedStruct<FPCGDataCollectionDataInterfaceParameters>(UID)
```

<a id="sym-563066"></a>

## UPCGDataCollectionDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 526 · function

```
TCHAR const * UPCGDataCollectionDataInterface::GetShaderVirtualPath() const
```

AST · строки 526–529

```
528 Возвращает TemplateFilePath
```

<a id="sym-563067"></a>

## UPCGDataCollectionDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 531 · function

```
void UPCGDataCollectionDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 531–534

```
533 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-563068"></a>

## UPCGDataCollectionDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 536 · function

```
void UPCGDataCollectionDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 536–554

```
538 Ветка препроцессора — #if WITH_EDITOR
539   Объявляет — FString TemplateFile;
540   Если (!ensure(LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)))
542     Завершает вызов без значения
546   Объявляет — const FString ExpandedTemplate = PCGComputeHelpers::ExpandShaderTemplateForSRVUAV(TemplateFile);
548   Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
552   Обновляет OutHLSL операцией += с FString::Format(*ExpandedTemplate, TemplateArgs)
```

<a id="sym-563069"></a>

## UPCGDataCollectionDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 556 · function

```
void UPCGDataCollectionDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

AST · строки 556–582

```
558 Вызывает Super::GetDefines(OutDefinitionSet)
561 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_POSITION_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_POSITION_ATTRIBUTE_ID)))
562 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_ROTATION_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_ROTATION_ATTRIBUTE_ID)))
563 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_SCALE_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_SCALE_ATTRIBUTE_ID)))
564 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_BOUNDS_MIN_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_BOUNDS_MIN_ATTRIBUTE_ID)))
565 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_BOUNDS_MAX_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_BOUNDS_MAX_ATTRIBUTE_ID)))
566 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_COLOR_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_COLOR_ATTRIBUTE_ID)))
567 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_DENSITY_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_DENSITY_ATTRIBUTE_ID)))
568 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_SEED_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_SEED_ATTRIBUTE_ID)))
569 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_POINT_STEEPNESS_ID"), FString::FromInt(PCGDataCollectionPackingConstants::POINT_STEEPNESS_ATTRIBUTE_ID)))
572 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_DATA_COLLECTION_HEADER_SIZE_BYTES"), FString::FromInt(PCGDataCollectionPackingConstants::DATA_COLLECTION_HEADER_SIZE_BYTES)))
573 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_DATA_HEADER_SIZE_BYTES"), FString::FromInt(PCGDataCollectionPackingConstants::DATA_HEADER_SIZE_BYTES)))
574 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_ATTRIBUTE_HEADER_SIZE_BYTES"), FString::FromInt(PCGDataCollectionPackingConstants::ATTRIBUTE_HEADER_SIZE_BYTES)))
577 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_INVALID_DENSITY"), FString::Printf(TEXT("%f"), PCGDataCollectionPackingConstants::INVALID_DENSITY)))
578 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_NUM_RESERVED_ATTRS"), FString::FromInt(PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS)))
580 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_ATTRIBUTE_STRIDE_MASK"), FString::FromInt(PCGDataCollectionPackingConstants::AttributeStrideMask)))
581 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_ATTRIBUTE_ALLOCATED_MASK"), FString::FromInt(PCGDataCollectionPackingConstants::AttributeAllocatedMask)))
```

<a id="sym-563070"></a>

## UPCGDataCollectionDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 584 · function

```
UComputeDataProvider * UPCGDataCollectionDataInterface::CreateDataProvider() const
```

AST · строки 584–587

```
586 Возвращает NewObject<UPCGDataCollectionDataProvider>()
```

<a id="sym-563071"></a>

## UPCGDataCollectionDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 589 · function

```
void UPCGDataCollectionDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 589–604

```
591 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataCollectionDataProvider::Initialize)
593 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
596 Если (!IsProducedByCPU())
598   Объявляет — const UPCGDataCollectionDataInterface* DataInterface = CastChecked<UPCGDataCollectionDataInterface>(InDataInterface);
601   Записывает в bRequiresZeroInitialization значение DataInterface->bRequiresZeroInitialization
602   Записывает в ElementCountMultiplier значение DataInterface->ElementCountMultiplier
```

<a id="sym-563072"></a>

## UPCGDataCollectionDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 606 · function

```
bool UPCGDataCollectionDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 606–662

```
608 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataCollectionDataProvider::PrepareForExecute_GameThread)
609 Вызывает check(InBinding)
611 Если (!Super::PrepareForExecute_GameThread(InBinding))
613   Возвращает false
616 Если (!GetPinDescription())
618   Вызывает UE_LOGF(LogPCG, Warning, "UPCGDataCollectionDataProvider: missing kernel pin data description. Kernel='%ls', output pin label='%ls'", GetProducerKernel() ? *GetProducerKernel()->GetName() : TEXT("MISSING"), *GetOutputPinLabel().ToString())
622   Возвращает true
625 Если (!bBufferSizeValidated)
627   Записывает в SizeBytes значение PCGDataCollectionPackingHelpers::ComputePackedSizeBytes(GetPinDescription())
628   Записывает в bIsBufferSizeValid значение !PCGComputeHelpers::IsBufferSizeTooLarge(SizeBytes)
630   Если (!bIsBufferSizeValid)
632     Возвращает true
635   Записывает в bBufferSizeValidated значение true
638 Если (IsProducedByCPU())
640   Если (!DataAdaptor)
643     Вызывает check(!GetDownstreamInputPinLabelAliases().IsEmpty())
644     Записывает в DataAdaptor значение MakeShared<FPCGDataUploadAdaptor>(InBinding, GetPinDescription(), GetDownstreamInputPinLabelAliases()[0])
647   Объявляет — const bool bPreparationDone = !DataAdaptor || DataAdaptor->PrepareData_GameThread(GetProducerKernel(), GetProducerSettings());
649   Ветка препроцессора — #if WITH_EDITOR
650     Если (bPreparationDone && DataAdaptor && DataAdaptor->IsUploadingFromCPU())
652       Вызывает NotifyProducerUploadedData(InBinding)
656   Возвращает bPreparationDone
658 Иначе
660   Возвращает true
```

<a id="sym-563073"></a>

## UPCGDataCollectionDataProvider::ReleaseTransientResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 664 · function

```
void UPCGDataCollectionDataProvider::ReleaseTransientResources(const TCHAR * InReason)
```

AST · строки 664–674

```
666 Если (DataAdaptor)
668   Ветка препроцессора — #ifdef PCG_DATA_USAGE_LOGGING
669     Вызывает UE_LOGF(LogPCG, Warning, "%ls: Releasing resources due to %ls", *GetName(), InReason ? InReason : TEXT("NOREASON"))
672   Вызывает DataAdaptor.Reset()
```

<a id="sym-563074"></a>

## UPCGDataCollectionDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 676 · function

```
FComputeDataProviderRenderProxy * UPCGDataCollectionDataProvider::GetRenderProxy()
```

AST · строки 676–705

```
678 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataCollectionDataProvider::GetRenderProxy)
682 Объявляет — uint32 AllocatedNativePropertiesMaskValue = 0;
683 Если (TSharedPtr<const FPCGDataCollectionDesc> PinDescLocal = GetPinDescription())
685   Записывает в AllocatedNativePropertiesMaskValue значение (uint32)PinDescLocal->GetAllocatedPropertiesUnion()
688 Объявляет — FPCGDataCollectionDataProviderProxy::FSetupParams ProxyParams = { .DataProvider = this, .PinDesc = GetPinDescription(), .SizeBytes = SizeBytes, .bIsBufferSizeValid = bIsBufferSizeValid, .ExportMode = GetExportMode(), .bZeroInitialize = bRequiresZeroInitialization, .ElementCountMultiplier = ElementCountMultiplier, .AllocatedNativePropertiesMask = AllocatedNativePropertiesMaskValue, .OutputPinLabel = GetOutputPinLabel(), .OutputPinLabelAlias = GetOutputPinLabelAlias(), .bProducedByCPU = IsProducedByCPU(), .DataAdaptor = DataAdaptor, };
704 Возвращает new FPCGDataCollectionDataProviderProxy(ProxyParams)
```

<a id="sym-563075"></a>

## UPCGDataCollectionDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 707 · function

```
void UPCGDataCollectionDataProvider::Reset()
```

AST · строки 707–717

```
709 Вызывает Super::Reset()
711 Записывает в SizeBytes значение 0
712 Записывает в bIsBufferSizeValid значение false
713 Записывает в ElementCountMultiplier значение 0
714 Записывает в bRequiresZeroInitialization значение false
715 Вызывает DataAdaptor.Reset()
716 Записывает в bBufferSizeValidated значение false
```

<a id="sym-563076"></a>

## FPCGDataCollectionDataProviderProxy::FPCGDataCollectionDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 719 · function

```
FPCGDataCollectionDataProviderProxy::FPCGDataCollectionDataProviderProxy(const FSetupParams & InParams)
```

AST · строки 719–746

```
720 Инициализирует — : SizeBytes(InParams.SizeBytes) , bIsBufferSizeValid(InParams.bIsBufferSizeValid) , ExportMode(InParams.ExportMode) , bZeroInitialize(InParams.bZeroInitialize) , ElementCountMultiplier(InParams.ElementCountMultiplier) , AllocatedNativePropertiesMask(InParams.AllocatedNativePropertiesMask) , DataProviderWeakPtr(InParams.DataProvider) , OutputPinLabel(InParams.OutputPinLabel) , OutputPinLabelAlias(InParams.OutputPinLabelAlias) , bProducedByCPU(InParams.bProducedByCPU) , DataAdaptor(InParams.DataAdaptor)
732 Записывает в OriginatingGenerationCount значение DataProviderWeakPtr->GetGenerationCounter()
734 Если (InParams.PinDesc)
736   Записывает в PinDesc значение InParams.PinDesc
738   Перебор — for (const FPCGDataDesc& DataDesc : PinDesc->GetDataDescriptions())
740     Перебор — for (const FPCGKernelAttributeDesc& AttrDesc : DataDesc.GetAttributeDescriptions())
742       Записывает в LargestAttributeIndex значение FMath::Max(LargestAttributeIndex, PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId(AttrDesc.GetAttributeId()))
```

<a id="sym-563077"></a>

## FPCGDataCollectionDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 748 · function

```
bool FPCGDataCollectionDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 748–774

```
750 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
752   Возвращает false
755 Если (!bIsBufferSizeValid)
757   Вызывает UE_LOGF(LogPCG, Error, "FPCGDataCollectionDataProviderProxy invalid due to invalid buffer size.")
758   Возвращает false
761 Если (!PinDesc)
763   Вызывает UE_LOGF(LogPCG, Error, "FPCGDataCollectionDataProviderProxy invalid due to missing pin data description.")
764   Возвращает false
767 Если (bProducedByCPU && !DataAdaptor.IsValid())
769   Вызывает UE_LOGF(LogPCG, Warning, "FPCGDataProviderDataCollectionProxy invalid due to null DataAdaptor (and bRequiresUpload=true).")
770   Возвращает false
773 Возвращает true
```

<a id="sym-563078"></a>

## FPCGDataCollectionDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 776 · function

```
void FPCGDataCollectionDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 776–795

```
778 Вызывает check(BufferSRV)
779 Вызывает check(BufferUAV)
781 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
782 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
784   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
786   Записывает в Parameters.DataCollectionBufferSRV значение BufferSRV
787   Записывает в Parameters.DataCollectionBufferUAV значение BufferUAV
788   Записывает в Parameters.ElementCountMultiplier значение ElementCountMultiplier
789   Записывает в Parameters.AllocatedNativePropertiesMask значение AllocatedNativePropertiesMask
790   Записывает в Parameters.GraphToBufferAttributeId значение AttributeIdRemapSRV
791   Записывает в Parameters.FirstRemappedAttributeId значение FirstRemappedAttributeId
792   Записывает в Parameters.BufferToGraphStringKey значение BufferToGraphStringKeySRV
793   Записывает в Parameters.NumRemappedStringKeys значение NumRemappedStringKeys
```

<a id="sym-563079"></a>

## FPCGDataCollectionDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 797 · function

```
void FPCGDataCollectionDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST с фрагментами · строки 797–912

```
799 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDataCollectionDataProviderProxy::AllocateResources)
800 Вызывает LLM_SCOPE_BYTAG(PCG)
802 Если (!bProducedByCPU)
806   Вызывает check(SizeBytes > 0)
808   Записывает в AttributeIdRemapSRV значение GetAttributeIdRemapBufferSRV(GraphBuilder, FirstRemappedAttributeId)
810   Записывает в BufferToGraphStringKeySRV значение GetBufferToGraphStringKeySRV(GraphBuilder, NumRemappedStringKeys)
812   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateByteAddressDesc(SizeBytes);
813   Если (ExportMode != EPCGExportMode::NoExport)
816     Обновляет Desc.Usage операцией |= с BUF_SourceCopy
819   Записывает в Buffer значение GraphBuilder.CreateBuffer(Desc, TEXT("PCGDataCollection"))
820   Записывает в BufferSRV значение GraphBuilder.CreateSRV(Buffer)
821   Записывает в BufferUAV значение GraphBuilder.CreateUAV(Buffer)
825   Объявляет — TArray<uint32> PackedDataCollection;
826   Вызывает PackedDataCollection.Reserve(PCGDataCollectionPackingHelpers::ComputePackedHeaderSizeBytes(PinDesc))
827   Вызывает PCGDataCollectionPackingHelpers::WriteHeader(PinDesc, PackedDataCollection)
829   Если (bZeroInitialize)
831     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDataCollectionDataProviderProxy::AllocateResources::ZeroInitialize)
834     Вызывает PackedDataCollection.SetNumZeroed(SizeBytes / PackedDataCollection.GetTypeSize())
836   Ветка препроцессора — #if !UE_BUILD_SHIPPING
837     Объявляет — else if (PCGSystemSwitches::CVarFuzzGPUMemory.GetValueOnAnyThread())
840     Объявляет — const int NumBefore = PackedDataCollection.Num();
841     Вызывает PackedDataCollection.SetNumUninitialized(SizeBytes / PackedDataCollection.GetTypeSize())
843     Объявляет — FRandomStream Rand(GFrameCounter);
844     Цикл — for (int Index = NumBefore; Index < PackedDataCollection.Num(); ++Index)
846       Записывает в PackedDataCollection[Index] значение Rand.GetUnsignedInt()
851   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeConstArrayView(PackedDataCollection))
854   Если (ExportMode != EPCGExportMode::NoExport)
856     Объявляет — const TRefCountPtr<FRDGPooledBuffer> ExportedPooledBuffer = GraphBuilder.ConvertToExternalBuffer(Buffer);
857     Вызывает GraphBuilder.SetBufferAccessFinal(Buffer, ERHIAccess::CopySrc)
859     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ExportedPooledBuffer, DataProviderWeakPtr = DataProviderWeakPtr, PinDesc = PinDesc, OutputPinLabel = OutputPinLabel, SizeBytes = SizeBytes, ExportMode = ExportMode, OutputPinLabelAlias = OutputPinLabelAlias, GenerationCount = OriginatingGenerationCount]() { LLM_SCOPE_BYTAG(PCG); // Obtain objects. No ensures added because a graph cancellation could feasibly destroy some or all of these. UPCGDataCollectionDataProvider* DataProvider = DataProviderWeakPtr.Get(); if (!DataProvider) { UE_LOGF(LogPCG, Error, "Could not resolve UPCGDataCollectionDataProvider object to pass back buffer handle."); return; } if (DataProvider->GetGenerationCounter() != GenerationCount) { return; } if (!ensure(PinDesc)) { return; } UPCGDataBinding* Binding = DataProvider ? DataProvider->GetDataBinding() : nullptr; UPCGSubsystem* Subsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); if (Binding && Subsystem) { TSharedPtr<FPCGProxyForGPUDataCollection> DataCollectionOnGPU = MakeShared<FPCGProxyForGPUDataCollection>(ExportedPooledBuffer, SizeBytes, PinDesc, Binding->GetStringTable()); for (int DataIndex = 0; DataIndex < PinDesc->GetDataDescriptions().Num(); ++DataIndex) { UPCGProxyForGPUData* Proxy = NewObject<UPCGProxyForGPUData>(); Proxy->Initialize(DataCollectionOnGPU, DataIndex); // TODO - binding is doing a lot of work. Could store a context handle in the data provider instead? Binding->ReceiveDataFromGPU_GameThread(Proxy, DataProvider->GetProducerSettings(), ExportMode, OutputPinLabel, OutputPinLabelAlias, PinDesc->GetDataDescriptions()[DataIndex]); } DataProvider->OnDataExported_GameThread().Broadcast(); } })
902 Иначе
905   Записывает в Buffer значение DataAdaptor->GetBuffer_RenderThread(GraphBuilder, ExportMode)
906   Записывает в BufferSRV значение GraphBuilder.CreateSRV(Buffer)
907   Записывает в BufferUAV значение GraphBuilder.CreateUAV(Buffer)
909   Записывает в AttributeIdRemapSRV значение GetAttributeIdRemapBufferSRV(GraphBuilder, FirstRemappedAttributeId)
910   Записывает в BufferToGraphStringKeySRV значение GetBufferToGraphStringKeySRV(GraphBuilder, NumRemappedStringKeys)
```

<a id="sym-563080"></a>

## FPCGDataCollectionDataProviderProxy::AllocateResources::__anon5ae21de70102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 860 · function

```
FPCGDataCollectionDataProviderProxy::AllocateResources::__anon5ae21de70102()
```

Лямбда AST · строки 860–899

```
859 Захват лямбды — [ExportedPooledBuffer, DataProviderWeakPtr = DataProviderWeakPtr, PinDesc = PinDesc, OutputPinLabel = OutputPinLabel, SizeBytes = SizeBytes, ExportMode = ExportMode, OutputPinLabelAlias = OutputPinLabelAlias, GenerationCount = OriginatingGenerationCount]
861 Вызывает LLM_SCOPE_BYTAG(PCG)
864 Объявляет — UPCGDataCollectionDataProvider* DataProvider = DataProviderWeakPtr.Get();
865 Если (!DataProvider)
867   Вызывает UE_LOGF(LogPCG, Error, "Could not resolve UPCGDataCollectionDataProvider object to pass back buffer handle.")
868   Завершает вызов без значения
871 Если (DataProvider->GetGenerationCounter() != GenerationCount)
873   Завершает вызов без значения
876 Если (!ensure(PinDesc))
878   Завершает вызов без значения
881 Объявляет — UPCGDataBinding* Binding = DataProvider ? DataProvider->GetDataBinding() : nullptr;
882 Объявляет — UPCGSubsystem* Subsystem = UPCGSubsystem::GetSubsystemForCurrentWorld();
884 Если (Binding && Subsystem)
886   Объявляет — TSharedPtr<FPCGProxyForGPUDataCollection> DataCollectionOnGPU = MakeShared<FPCGProxyForGPUDataCollection>(ExportedPooledBuffer, SizeBytes, PinDesc, Binding->GetStringTable());
888   Цикл — for (int DataIndex = 0; DataIndex < PinDesc->GetDataDescriptions().Num(); ++DataIndex)
890     Объявляет — UPCGProxyForGPUData* Proxy = NewObject<UPCGProxyForGPUData>();
891     Вызывает Proxy->Initialize(DataCollectionOnGPU, DataIndex)
894     Вызывает Binding->ReceiveDataFromGPU_GameThread(Proxy, DataProvider->GetProducerSettings(), ExportMode, OutputPinLabel, OutputPinLabelAlias, PinDesc->GetDataDescriptions()[DataIndex])
897   Вызывает DataProvider->OnDataExported_GameThread().Broadcast()
```

<a id="sym-563081"></a>

## FPCGDataCollectionDataProviderProxy::GetAttributeIdRemapBufferSRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 914 · function

```
FRDGBufferSRVRef FPCGDataCollectionDataProviderProxy::GetAttributeIdRemapBufferSRV(FRDGBuilder & GraphBuilder,int32 & OutFirstRemappedAttributeId) const
```

AST · строки 914–927

```
916 Если (!bProducedByCPU || !DataAdaptor || !DataAdaptor->UsesAttributeIdRemap())
919   Записывает в OutFirstRemappedAttributeId значение PCGDataCollectionPackingConstants::MAX_NUM_ATTRS
921   Возвращает GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(int32))))
923 Иначе
925   Возвращает DataAdaptor->GetAttributeRemapBufferSRV(GraphBuilder, OutFirstRemappedAttributeId)
```

<a id="sym-563082"></a>

## FPCGDataCollectionDataProviderProxy::GetBufferToGraphStringKeySRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.cpp, строка 929 · function

```
FRDGBufferSRVRef FPCGDataCollectionDataProviderProxy::GetBufferToGraphStringKeySRV(FRDGBuilder & GraphBuilder,int32 & OutNumRemappedStringKeys) const
```

AST · строки 929–942

```
931 Если (!bProducedByCPU || !DataAdaptor || !DataAdaptor->UsesStringKeyRemap())
934   Записывает в OutNumRemappedStringKeys значение 0
936   Возвращает GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(int32))))
938 Иначе
940   Возвращает DataAdaptor->GetBufferToGraphStringKeySRV(GraphBuilder, OutNumRemappedStringKeys)
```

<a id="sym-563083"></a>

## UPCGDataCollectionDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 32 · function

```
TCHAR const * UPCGDataCollectionDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGDataCollection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("PCGDataCollection")
```

<a id="sym-563084"></a>

## UPCGDataCollectionDataInterface::CanSupportUnifiedDispatch

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 34 · function

```
bool UPCGDataCollectionDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-563085"></a>

## UPCGDataCollectionDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 35 · prototype

```
void UPCGDataCollectionDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563063)

<a id="sym-563086"></a>

## UPCGDataCollectionDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 36 · prototype

```
void UPCGDataCollectionDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563064)

<a id="sym-563087"></a>

## UPCGDataCollectionDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 37 · prototype

```
void UPCGDataCollectionDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563088"></a>

## UPCGDataCollectionDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 38 · prototype

```
TCHAR const * UPCGDataCollectionDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563066)

<a id="sym-563089"></a>

## UPCGDataCollectionDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 39 · prototype

```
void UPCGDataCollectionDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563067)

<a id="sym-563090"></a>

## UPCGDataCollectionDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 40 · prototype

```
void UPCGDataCollectionDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563068)

<a id="sym-563091"></a>

## UPCGDataCollectionDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 41 · prototype

```
void UPCGDataCollectionDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563069)

<a id="sym-563092"></a>

## UPCGDataCollectionDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 42 · prototype

```
UComputeDataProvider * UPCGDataCollectionDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563070)

<a id="sym-563093"></a>

## UPCGDataCollectionDataInterface::SetRequiresZeroInitialization

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 46 · function

```
void UPCGDataCollectionDataInterface::SetRequiresZeroInitialization(bool bInZeroInit)
```

Выполняет присваивание bRequiresZeroInitialization из bInZeroInit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в bRequiresZeroInitialization значение bInZeroInit
```

<a id="sym-563094"></a>

## UPCGDataCollectionDataInterface::SetElementCountMultiplier

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 49 · function

```
void UPCGDataCollectionDataInterface::SetElementCountMultiplier(uint32 InElementCountMultiplier)
```

Выполняет присваивание ElementCountMultiplier из InElementCountMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в ElementCountMultiplier значение InElementCountMultiplier
```

<a id="sym-563095"></a>

## UPCGDataCollectionDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 76 · prototype

```
bool UPCGDataCollectionDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563072)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-563096"></a>

## UPCGDataCollectionDataProvider::ReleaseTransientResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 77 · prototype

```
void UPCGDataCollectionDataProvider::ReleaseTransientResources(const TCHAR * InReason)
```

[Разбор связанной реализации](symbols-0564.md#sym-563073)

<a id="sym-563097"></a>

## UPCGDataCollectionDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 81 · prototype

```
void UPCGDataCollectionDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563071)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563098"></a>

## UPCGDataCollectionDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 82 · prototype

```
FComputeDataProviderRenderProxy * UPCGDataCollectionDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563074)

<a id="sym-563099"></a>

## UPCGDataCollectionDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 83 · prototype

```
void UPCGDataCollectionDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563075)

<a id="sym-563100"></a>

## FPCGDataCollectionDataProviderProxy::FPCGDataCollectionDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 121 · prototype

```
FPCGDataCollectionDataProviderProxy::FPCGDataCollectionDataProviderProxy(const FSetupParams & InParams)
```

[Разбор связанной реализации](symbols-0564.md#sym-563076)

<a id="sym-563101"></a>

## FPCGDataCollectionDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 124 · prototype

```
bool FPCGDataCollectionDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563077)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563102"></a>

## FPCGDataCollectionDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 125 · prototype

```
void FPCGDataCollectionDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563078)

<a id="sym-563103"></a>

## FPCGDataCollectionDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 126 · prototype

```
void FPCGDataCollectionDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563079)

<a id="sym-563104"></a>

## FPCGDataCollectionDataProviderProxy::GetAttributeIdRemapBufferSRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 130 · prototype

```
FRDGBufferSRVRef FPCGDataCollectionDataProviderProxy::GetAttributeIdRemapBufferSRV(FRDGBuilder & GraphBuilder,int32 & OutFirstRemappedAttributeId) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563081)

<a id="sym-563105"></a>

## FPCGDataCollectionDataProviderProxy::GetBufferToGraphStringKeySRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataCollectionDataInterface.h, строка 132 · prototype

```
FRDGBufferSRVRef FPCGDataCollectionDataProviderProxy::GetBufferToGraphStringKeySRV(FRDGBuilder & GraphBuilder,int32 & OutNumRemappedStringKeys) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563082)

<a id="sym-563106"></a>

## UPCGDataLabelResolverDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 22 · function

```
void UPCGDataLabelResolverDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 22–28

```
24 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetDataIndexFromIdInternal")) .AddReturnType(EShaderFundamentalType::Uint) // Index of data in input data collection .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-563107"></a>

## UPCGDataLabelResolverDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 30 · function

```
void UPCGDataLabelResolverDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

Передаёт управление GetSupportedInputs с аргументами OutFunctions. Сам вызов записан как отдельная инструкция.

AST · строки 30–34

```
33 Вызывает GetSupportedInputs(OutFunctions)
```

<a id="sym-563108"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 37 · function

```
FPCGDataLabelResolverDataInterfaceParameters, SHADER_PARAMETER(uint32,InNumData)
```

Границы Ctags · строки 37–44

```
43 Вызывает InOutBuilder.AddNestedStruct<FPCGDataLabelResolverDataInterfaceParameters>(UID)
```

<a id="sym-563109"></a>

## UPCGDataLabelResolverDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 46 · function

```
void UPCGDataLabelResolverDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 46–69

```
48 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
53 Обновляет OutHLSL операцией += с FString::Format(TEXT( "uint {DataInterfaceName}_InNumData;\n" "StructuredBuffer<int> {DataInterfaceName}_InDataIdToDataIndexMap;\n" "\n" "uint GetDataIndexFromIdInternal_{DataInterfaceName}(uint InDataId)\n" "{\n" "	if (InDataId >= {DataInterfaceName}_InNumData)\n" "	{\n" "		return 0;\n" "	}\n" "\n" "	// Data index could be -1 if the label was not resolved, so fall-back to data index 0 if necessary.\n" "	return (uint)max({DataInterfaceName}_InDataIdToDataIndexMap[InDataId], 0);\n" "}\n" "\n"), TemplateArgs)
```

<a id="sym-563110"></a>

## UPCGDataLabelResolverDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 71 · function

```
UComputeDataProvider * UPCGDataLabelResolverDataInterface::CreateDataProvider() const
```

AST · строки 71–74

```
73 Возвращает NewObject<UPCGDataLabelResolverDataProvider>()
```

<a id="sym-563111"></a>

## UPCGDataLabelResolverDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 76 · function

```
void UPCGDataLabelResolverDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 76–87

```
78 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataLabelResolverDataProvider::Initialize)
80 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
82 Объявляет — const UPCGDataLabelResolverDataInterface* DataInterface = CastChecked<UPCGDataLabelResolverDataInterface>(InDataInterface);
84 Записывает в Kernel значение DataInterface->Kernel
85 Записывает в PinLabel значение DataInterface->PinLabel
86 Записывает в bIsInput значение DataInterface->bIsInput
```

<a id="sym-563112"></a>

## UPCGDataLabelResolverDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 89 · function

```
bool UPCGDataLabelResolverDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 89–145

```
91 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataLabelResolverDataProvider::PrepareForExecute_GameThread)
92 Вызывает check(InBinding)
93 Вызывает check(Kernel)
95 Объявляет — const UPCGComputeGraph* ComputeGraph = InBinding->GetComputeGraph();
96 Вызывает check(ComputeGraph)
98 Объявляет — const TArray<FString>& StringTable = InBinding->GetStringTable();
100 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> PinDataDesc = InBinding->GetCachedKernelPinDataDesc(Kernel, PinLabel, bIsInput);
102 Если (!ensure(PinDataDesc))
104   Возвращает true
107 Объявляет — const FPCGPinDataLabels* FoundPinDataLabels = ComputeGraph->GetStaticDataLabelsTable().Find(Kernel->GetKernelIndex());
108 Если (const FPCGDataLabels* FoundLabels = FoundPinDataLabels ? FoundPinDataLabels->PinToDataLabels.Find(PinLabel) : nullptr)
110   Вызывает DataIdToDataIndexMap.SetNumUninitialized(FoundLabels->Labels.Num())
112   Цикл — for (int32 LabelIndex = 0; LabelIndex < FoundLabels->Labels.Num(); ++LabelIndex)
114     Объявляет — const FString& Label = FoundLabels->Labels[LabelIndex];
115     Объявляет — const FString PrefixedLabel = PCGComputeHelpers::GetPrefixedDataLabel(Label);
118     Записывает в DataIdToDataIndexMap[LabelIndex] значение INDEX_NONE
120     Цикл — for (int32 InputDataIndex = 0; InputDataIndex < PinDataDesc->GetDataDescriptions().Num(); ++InputDataIndex)
122       Перебор — for (const int32 TagStringKey : PinDataDesc->GetDataDescriptions()[InputDataIndex].GetTagStringKeys())
124         Если (StringTable[TagStringKey] == PrefixedLabel)
126           Записывает в DataIdToDataIndexMap[LabelIndex] значение InputDataIndex
127           Выходит из ближайшего цикла или switch — break;
132     Если (DataIdToDataIndexMap[LabelIndex] == INDEX_NONE)
134       Если (TSharedPtr<FPCGContextHandle> Context = InBinding->GetContextHandle().Pin())
136         Вызывает PCG_KERNEL_VALIDATION_ERR(Context->GetContext(), Kernel->GetSettings(), FText::Format( NSLOCTEXT("PCGDataLabelResolver", "LabelDoesNotExist", "Data label '{0}' was not present in the tags on the incoming data."), FText::FromString(Label)))
144 Возвращает true
```

<a id="sym-563113"></a>

## UPCGDataLabelResolverDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 147 · function

```
FComputeDataProviderRenderProxy * UPCGDataLabelResolverDataProvider::GetRenderProxy()
```

AST · строки 147–150

```
149 Возвращает new FPCGDataLabelResolverDataProviderProxy(DataIdToDataIndexMap)
```

<a id="sym-563114"></a>

## UPCGDataLabelResolverDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 152 · function

```
void UPCGDataLabelResolverDataProvider::Reset()
```

AST · строки 152–160

```
154 Записывает в Kernel значение nullptr
155 Записывает в PinLabel значение NAME_None
156 Записывает в bIsInput значение false
157 Вызывает DataIdToDataIndexMap.Empty()
159 Вызывает Super::Reset()
```

<a id="sym-563115"></a>

## FPCGDataLabelResolverDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 162 · function

```
bool FPCGDataLabelResolverDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 162–165

```
164 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters) && !Algo::AnyOf(DataIdToDataIndexMap, [](int32 InDataIndex) { return InDataIndex < 0; })
```

<a id="sym-563116"></a>

## FPCGDataLabelResolverDataProviderProxy::IsValid::__anonc7c3624d0102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 164 · function

```
FPCGDataLabelResolverDataProviderProxy::IsValid::__anonc7c3624d0102(int32 InDataIndex)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Возвращает InDataIndex < 0
```

<a id="sym-563117"></a>

## FPCGDataLabelResolverDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 167 · function

```
void FPCGDataLabelResolverDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 167–176

```
169 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
170 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InDispatchData.NumInvocations; ++InvocationIndex)
172   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
173   Записывает в Parameters.InNumData значение DataIdToDataIndexMap.Num()
174   Записывает в Parameters.InDataIdToDataIndexMap значение DataIdToDataIndexBufferSRV
```

<a id="sym-563118"></a>

## FPCGDataLabelResolverDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.cpp, строка 178 · function

```
void FPCGDataLabelResolverDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 178–195

```
180 Вызывает LLM_SCOPE_BYTAG(PCG)
182 Если (!DataIdToDataIndexMap.IsEmpty())
184   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(DataIdToDataIndexMap.GetTypeSize(), DataIdToDataIndexMap.Num());
186   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGDataLabelResolver_DataIdToDataIndexMap"));
187   Записывает в DataIdToDataIndexBufferSRV значение GraphBuilder.CreateSRV(Buffer)
189   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(DataIdToDataIndexMap))
191 Иначе
193   Записывает в DataIdToDataIndexBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, DataIdToDataIndexMap.GetTypeSize())))
```

<a id="sym-563119"></a>

## UPCGDataLabelResolverDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 24 · function

```
TCHAR const * UPCGDataLabelResolverDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGDataLabelResolver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("PCGDataLabelResolver")
```

<a id="sym-563120"></a>

## UPCGDataLabelResolverDataInterface::CanSupportUnifiedDispatch

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 25 · function

```
bool UPCGDataLabelResolverDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-563121"></a>

## UPCGDataLabelResolverDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 26 · prototype

```
UE_API void UPCGDataLabelResolverDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563106)

<a id="sym-563122"></a>

## UPCGDataLabelResolverDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 27 · prototype

```
UE_API void UPCGDataLabelResolverDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563107)

<a id="sym-563123"></a>

## UPCGDataLabelResolverDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 28 · prototype

```
UE_API void UPCGDataLabelResolverDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563124"></a>

## UPCGDataLabelResolverDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 29 · prototype

```
UE_API void UPCGDataLabelResolverDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563109)

<a id="sym-563125"></a>

## UPCGDataLabelResolverDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 30 · prototype

```
UE_API UComputeDataProvider * UPCGDataLabelResolverDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563110)

<a id="sym-563126"></a>

## UPCGDataLabelResolverDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 53 · prototype

```
bool UPCGDataLabelResolverDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563112)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-563127"></a>

## UPCGDataLabelResolverDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 57 · prototype

```
void UPCGDataLabelResolverDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563111)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563128"></a>

## UPCGDataLabelResolverDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 58 · prototype

```
FComputeDataProviderRenderProxy * UPCGDataLabelResolverDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563113)

<a id="sym-563129"></a>

## UPCGDataLabelResolverDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 59 · prototype

```
void UPCGDataLabelResolverDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563114)

<a id="sym-563130"></a>

## FPCGDataLabelResolverDataProviderProxy::FPCGDataLabelResolverDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 81 · function

```
FPCGDataLabelResolverDataProviderProxy::FPCGDataLabelResolverDataProviderProxy(const TArray<int32> & InDataIdToDataIndexMap)
```

AST · строки 81–83

```
82 Инициализирует — : DataIdToDataIndexMap(InDataIdToDataIndexMap)
83 Пустое тело функции.
```

<a id="sym-563131"></a>

## FPCGDataLabelResolverDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 86 · prototype

```
bool FPCGDataLabelResolverDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563115)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563132"></a>

## FPCGDataLabelResolverDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 87 · prototype

```
void FPCGDataLabelResolverDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563117)

<a id="sym-563133"></a>

## FPCGDataLabelResolverDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDataLabelResolverDataInterface.h, строка 88 · prototype

```
void FPCGDataLabelResolverDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563118)

<a id="sym-563134"></a>

## UPCGDebugDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 19 · function

```
void UPCGDebugDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 19–25

```
21 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName("WriteDebugValue") .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
```

<a id="sym-563135"></a>

## SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 28 · function

```
FPCGDebugDataInterfaceParameters, SHADER_PARAMETER_RDG_BUFFER_UAV(RWByteAddressBuffer,DebugBuffer)
```

Границы Ctags · строки 28–34

```
33 Вызывает InOutBuilder.AddNestedStruct<FPCGDebugDataInterfaceParameters>(UID)
```

<a id="sym-563136"></a>

## UPCGDebugDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 36 · function

```
void UPCGDebugDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 36–40

```
37 Пустое тело функции.
```

<a id="sym-563137"></a>

## UPCGDebugDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 42 · function

```
void UPCGDebugDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 42–59

```
44 Объявляет — const FString WriteDebugValueImpl = (DebugBufferSizeFloats > 0) ? FString::Format(TEXT( "\n{\n" "	if (Index >= 0 && Index < {0})\n" "	{\n" "		{1}_DebugBuffer.Store(Index * 4, asuint(Value));\n" "	}\n" "}\n"), { DebugBufferSizeFloats, *InDataInterfaceName }) : TEXT("{ /* No-Op */ }\n");
55 Обновляет OutHLSL операцией += с FString::Format(TEXT( "RWByteAddressBuffer {0}_DebugBuffer;\n" "void WriteDebugValue_{0}(uint Index, float Value) {1}"), { *InDataInterfaceName, WriteDebugValueImpl })
```

<a id="sym-563138"></a>

## UPCGDebugDataInterface::GetRequiresReadback

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 61 · function

```
bool UPCGDebugDataInterface::GetRequiresReadback() const
```

Результат определяет оператор > для левого операнда DebugBufferSizeFloats и правого операнда 0.

AST · строки 61–64

```
63 Возвращает DebugBufferSizeFloats > 0
```

<a id="sym-563139"></a>

## UPCGDebugDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 66 · function

```
UComputeDataProvider * UPCGDebugDataInterface::CreateDataProvider() const
```

AST · строки 66–69

```
68 Возвращает NewObject<UPCGDebugDataProvider>()
```

<a id="sym-563140"></a>

## UPCGDebugDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 71 · function

```
void UPCGDebugDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 71–80

```
73 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDebugDataProvider::Initialize)
75 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
77 Объявляет — const UPCGDebugDataInterface* DataInterface = CastChecked<UPCGDebugDataInterface>(InDataInterface);
79 Записывает в DebugBufferSizeFloats значение DataInterface->DebugBufferSizeFloats
```

<a id="sym-563141"></a>

## UPCGDebugDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 82 · function

```
FComputeDataProviderRenderProxy * UPCGDebugDataProvider::GetRenderProxy()
```

AST · строки 82–108

```
84 Объявляет — const UPCGSettings* Settings = GetProducerSettings();
85 Объявляет — const FString SettingsName = Settings ? Settings->GetName() : TEXT("MISSINGSETTINGS");
86 Объявляет — const FString KernelName = GetProducerKernel() ? GetProducerKernel()->GetName() : TEXT("MISSINGKERNEL");
88 Объявляет — auto ProcessReadbackData_RenderThread = [SettingsName=SettingsName, KernelName=KernelName](const void* InData, int InNumBytes) { if (!InData) { return; } LLM_SCOPE_BYTAG(PCG); const float* DataAsFloat = static_cast<const float*>(InData); UE_LOGF(LogPCG, Warning, "%ls - %ls", *SettingsName, *KernelName); for (int Index = 0; Index < InNumBytes / sizeof(float); ++Index) { UE_LOGF(LogPCG, Warning, "\t%d:\t%f", Index, DataAsFloat[Index]); } };
107 Возвращает new FPCGDebugDataProviderProxy(DebugBufferSizeFloats, MoveTemp(ProcessReadbackData_RenderThread))
```

<a id="sym-563142"></a>

## UPCGDebugDataProvider::GetRenderProxy::__anondee726e80102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 89 · function

```
UPCGDebugDataProvider::GetRenderProxy::__anondee726e80102(const void* InData, int InNumBytes)
```

Лямбда AST · строки 89–105

```
88 Захват лямбды — [SettingsName=SettingsName, KernelName=KernelName]
90 Если (!InData)
92   Завершает вызов без значения
95 Вызывает LLM_SCOPE_BYTAG(PCG)
97 Объявляет — const float* DataAsFloat = static_cast<const float*>(InData);
99 Вызывает UE_LOGF(LogPCG, Warning, "%ls - %ls", *SettingsName, *KernelName)
101 Цикл — for (int Index = 0; Index < InNumBytes / sizeof(float); ++Index)
103   Вызывает UE_LOGF(LogPCG, Warning, "\t%d:\t%f", Index, DataAsFloat[Index])
```

<a id="sym-563143"></a>

## UPCGDebugDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 110 · function

```
void UPCGDebugDataProvider::Reset()
```

AST · строки 110–115

```
112 Записывает в DebugBufferSizeFloats значение 0
114 Вызывает Super::Reset()
```

<a id="sym-563144"></a>

## FPCGDebugDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 117 · function

```
bool FPCGDebugDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 117–120

```
119 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-563145"></a>

## FPCGDebugDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 122 · function

```
void FPCGDebugDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 122–130

```
124 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
125 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InDispatchData.NumInvocations; ++InvocationIndex)
127   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
128   Записывает в Parameters.DebugBuffer значение DebugBufferUAV
```

<a id="sym-563146"></a>

## FPCGDebugDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 132 · function

```
void FPCGDebugDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 132–148

```
134 Вызывает LLM_SCOPE_BYTAG(PCG)
136 Объявляет — const uint32 NumFloats = FMath::Max(DebugBufferSizeFloats, 1u);
138 Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateByteAddressDesc(sizeof(float) * NumFloats);
139 Обновляет Desc.Usage операцией |= с BUF_SourceCopy
141 Записывает в DebugBuffer значение GraphBuilder.CreateBuffer(Desc, TEXT("PCGDebugBuffer"))
142 Записывает в DebugBufferUAV значение GraphBuilder.CreateUAV(DebugBuffer)
144 Объявляет — TArray<float> ZeroInitializedBuffer;
145 Вызывает ZeroInitializedBuffer.SetNumZeroed(NumFloats)
147 Вызывает GraphBuilder.QueueBufferUpload(DebugBuffer, MakeArrayView(ZeroInitializedBuffer))
```

<a id="sym-563147"></a>

## FPCGDebugDataProviderProxy::GetReadbackData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.cpp, строка 150 · function

```
void FPCGDebugDataProviderProxy::GetReadbackData(TArray<FReadbackData> & OutReadbackData) const
```

AST · строки 150–158

```
152 Объявляет — FReadbackData Data;
153 Записывает в Data.Buffer значение DebugBuffer
154 Записывает в Data.NumBytes значение DebugBufferSizeFloats * sizeof(float)
155 Записывает в Data.ReadbackCallback_RenderThread значение &AsyncReadbackCallback_RenderThread
157 Вызывает OutReadbackData.Add(MoveTemp(Data))
```

<a id="sym-563148"></a>

## UPCGDebugDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 23 · function

```
TCHAR const * UPCGDebugDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGKernelDebug". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("PCGKernelDebug")
```

<a id="sym-563149"></a>

## UPCGDebugDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 24 · prototype

```
UE_API void UPCGDebugDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563134)

<a id="sym-563150"></a>

## UPCGDebugDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 25 · prototype

```
UE_API void UPCGDebugDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563151"></a>

## UPCGDebugDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 26 · prototype

```
UE_API void UPCGDebugDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563136)

<a id="sym-563152"></a>

## UPCGDebugDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 27 · prototype

```
UE_API void UPCGDebugDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563137)

<a id="sym-563153"></a>

## UPCGDebugDataInterface::GetRequiresReadback

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 28 · prototype

```
UE_API bool UPCGDebugDataInterface::GetRequiresReadback() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563138)

<a id="sym-563154"></a>

## UPCGDebugDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 29 · prototype

```
UE_API UComputeDataProvider * UPCGDebugDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563139)

<a id="sym-563155"></a>

## UPCGDebugDataInterface::SetDebugBufferSize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 32 · function

```
void UPCGDebugDataInterface::SetDebugBufferSize(uint32 InDebugBufferSizeFloats)
```

Выполняет присваивание DebugBufferSizeFloats из InDebugBufferSizeFloats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в DebugBufferSizeFloats значение InDebugBufferSizeFloats
```

<a id="sym-563156"></a>

## UPCGDebugDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 47 · prototype

```
void UPCGDebugDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563140)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563157"></a>

## UPCGDebugDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 48 · prototype

```
FComputeDataProviderRenderProxy * UPCGDebugDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563141)

<a id="sym-563158"></a>

## UPCGDebugDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 49 · prototype

```
void UPCGDebugDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563143)

<a id="sym-563159"></a>

## FPCGDebugDataProviderProxy::FPCGDebugDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 59 · function

```
FPCGDebugDataProviderProxy::FPCGDebugDataProviderProxy(uint32 InDebugBufferSizeFloats,FReadbackCallback InAsyncReadbackCallback_RenderThread)
```

AST · строки 59–62

```
60 Инициализирует — : DebugBufferSizeFloats(InDebugBufferSizeFloats) , AsyncReadbackCallback_RenderThread(InAsyncReadbackCallback_RenderThread)
62 Пустое тело функции.
```

<a id="sym-563160"></a>

## FPCGDebugDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 65 · prototype

```
bool FPCGDebugDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563144)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563161"></a>

## FPCGDebugDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 66 · prototype

```
void FPCGDebugDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563145)

<a id="sym-563162"></a>

## FPCGDebugDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 67 · prototype

```
void FPCGDebugDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563146)

<a id="sym-563163"></a>

## FPCGDebugDataProviderProxy::GetReadbackData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGDebugDataInterface.h, строка 68 · prototype

```
void FPCGDebugDataProviderProxy::GetReadbackData(TArray<FReadbackData> & OutReadbackData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563147)

<a id="sym-563164"></a>

## UPCGExportToRayTracingDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.cpp, строка 22 · function

```
void UPCGExportToRayTracingDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

AST · строки 22–28

```
24 Вызывает Super::GetDefines(OutDefinitionSet)
26 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_RAY_CULLED"), FString::FromInt(PCGRaytraceConstants::RAY_CULLED)))
27 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_RAY_TRACE_PACKED_BUFFER_STRIDE_UINTS"), FString::FromInt(PCGRaytraceConstants::RAY_TRACE_PACKED_BUFFER_STRIDE_UINTS)))
```

<a id="sym-563165"></a>

## UPCGExportToRayTracingDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.cpp, строка 30 · function

```
UComputeDataProvider * UPCGExportToRayTracingDataInterface::CreateDataProvider() const
```

AST · строки 30–33

```
32 Возвращает NewObject<UPCGExportToRayTracingDataProvider>()
```

<a id="sym-563166"></a>

## UPCGExportToRayTracingDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.cpp, строка 35 · function

```
FComputeDataProviderRenderProxy * UPCGExportToRayTracingDataProvider::GetRenderProxy()
```

AST · строки 35–47

```
37 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGExportToRayTracingDataProvider::GetRenderProxy)
39 Объявляет — FPCGRawBufferDataProviderProxy::FParams RawBufferParams;
40 Записывает в RawBufferParams.SizeBytes значение SizeBytes
42 Объявляет — FPCGExportToRayTracingDataProviderProxy::FParams Params;
43 Записывает в Params.NumRays значение NumRays
44 Записывает в Params.TexCoordsChannelIndex значение TexCoordsChannelIndex
46 Возвращает new FPCGExportToRayTracingDataProviderProxy(RawBufferParams, Params)
```

<a id="sym-563167"></a>

## UPCGExportToRayTracingDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.cpp, строка 49 · function

```
void UPCGExportToRayTracingDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 49–55

```
51 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
53 Объявляет — const UPCGExportToRayTracingDataInterface* DataInterface = CastChecked<UPCGExportToRayTracingDataInterface>(InDataInterface);
54 Записывает в InputPointsPinLabel значение DataInterface->GetInputPointsPinLabel()
```

<a id="sym-563168"></a>

## UPCGExportToRayTracingDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.cpp, строка 57 · function

```
void UPCGExportToRayTracingDataProvider::Reset()
```

AST · строки 57–64

```
59 Записывает в InputPointsPinLabel значение NAME_None
60 Записывает в NumRays значение INDEX_NONE
61 Записывает в TexCoordsChannelIndex значение INDEX_NONE
63 Вызывает Super::Reset()
```

<a id="sym-563169"></a>

## UPCGExportToRayTracingDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.cpp, строка 66 · function

```
bool UPCGExportToRayTracingDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 66–88

```
68 Вызывает check(InBinding)
70 Если (!Super::PrepareForExecute_GameThread(InBinding))
72   Возвращает false
75 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> Desc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), InputPointsPinLabel, /*bInIsInput=*/true);
77 Если (!ensure(Desc))
79   Возвращает true
82 Записывает в NumRays значение Desc->ComputeTotalElementCount()
84 Объявляет — const UPCGWorldRaycastElementSettings* Settings = CastChecked<UPCGWorldRaycastElementSettings>(GetProducerKernel()->GetSettings());
85 Записывает в TexCoordsChannelIndex значение Settings->bGetTextureCoordinates ? Settings->TextureCoordinatesChannelIndex : INDEX_NONE
87 Возвращает true
```

<a id="sym-563170"></a>

## FPCGExportToRayTracingDataProviderProxy::PostSubmit

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.cpp, строка 90 · function

```
void FPCGExportToRayTracingDataProviderProxy::PostSubmit(FComputeContext & Context) const
```

AST · строки 90–104

```
92 Ветка препроцессора — #if RHI_RAYTRACING
93   Объявляет — FPCGRayTraceParams RayTraceParams;
94   Записывает в RayTraceParams.Scene значение Context.Scene
95   Записывает в RayTraceParams.View значение Context.View
96   Записывает в RayTraceParams.NumRays значение Params.NumRays
97   Записывает в RayTraceParams.bNeedsUVData значение Params.TexCoordsChannelIndex != INDEX_NONE
98   Записывает в RayTraceParams.TexCoordsChannelIndex значение Params.TexCoordsChannelIndex
99   Записывает в RayTraceParams.PackedDataUAV значение DataUAV
100   Вызывает PCGRayTrace::RenderPCGRayTraceInline(Context.GraphBuilder, RayTraceParams)
101   Ветка препроцессора — #else
102     Вызывает UE_LOGF(LogPCG, Error, "Failed to submit inline raytrace shader. Requires RHI ray tracing support.")
```

<a id="sym-563171"></a>

## UPCGExportToRayTracingDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 19 · prototype

```
void UPCGExportToRayTracingDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563164)

Комментарий исходника

```
~ Begin UComputeDataInterface Interface
```

<a id="sym-563172"></a>

## UPCGExportToRayTracingDataInterface::GetRequiresPostSubmitCall

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 20 · function

```
bool UPCGExportToRayTracingDataInterface::GetRequiresPostSubmitCall() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-563173"></a>

## UPCGExportToRayTracingDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 21 · prototype

```
UComputeDataProvider * UPCGExportToRayTracingDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563165)

<a id="sym-563174"></a>

## UPCGExportToRayTracingDataInterface::GetInputPointsPinLabel

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 24 · function

```
FName UPCGExportToRayTracingDataInterface::GetInputPointsPinLabel() const
```

AST · строки 24–24

```
24 Возвращает InputPointsPinLabel
```

<a id="sym-563175"></a>

## UPCGExportToRayTracingDataInterface::SetInputPointsPinLabel

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 25 · function

```
void UPCGExportToRayTracingDataInterface::SetInputPointsPinLabel(FName InInputPointsPinLabel)
```

Выполняет присваивание InputPointsPinLabel из InInputPointsPinLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в InputPointsPinLabel значение InInputPointsPinLabel
```

<a id="sym-563176"></a>

## UPCGExportToRayTracingDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 39 · prototype

```
FComputeDataProviderRenderProxy * UPCGExportToRayTracingDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563166)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563177"></a>

## UPCGExportToRayTracingDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 43 · prototype

```
void UPCGExportToRayTracingDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563167)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-563178"></a>

## UPCGExportToRayTracingDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 44 · prototype

```
void UPCGExportToRayTracingDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563168)

<a id="sym-563179"></a>

## UPCGExportToRayTracingDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 45 · prototype

```
bool UPCGExportToRayTracingDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563169)

<a id="sym-563180"></a>

## FPCGExportToRayTracingDataProviderProxy::FPCGExportToRayTracingDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 63 · function

```
FPCGExportToRayTracingDataProviderProxy::FPCGExportToRayTracingDataProviderProxy(const FPCGRawBufferDataProviderProxy::FParams & InRawBufferParams,const FParams & InParams)
```

AST · строки 63–66

```
64 Инициализирует — : FPCGRawBufferDataProviderProxy(InRawBufferParams) , Params(InParams)
66 Пустое тело функции.
```

<a id="sym-563181"></a>

## FPCGExportToRayTracingDataProviderProxy::PostSubmit

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGExportToRayTracingDataInterface.h, строка 69 · prototype

```
void FPCGExportToRayTracingDataProviderProxy::PostSubmit(FComputeContext & Context) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563170)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563182"></a>

## UPCGInstanceDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 60 · function

```
void UPCGInstanceDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 60–92

```
62 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("InstanceData_GetNumPrimitives")) .AddReturnType(EShaderFundamentalType::Uint)
66 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("InstanceData_GetNumInstancesAllPrimitives")) .AddReturnType(EShaderFundamentalType::Uint)
70 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("InstanceData_GetIndexToWriteTo")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint) // InPrimitiveIndex .AddParam(EShaderFundamentalType::Uint)
76 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("InstanceData_WriteInstanceLocalToWorld")) .AddParam(EShaderFundamentalType::Uint) // InInstanceIndex .AddParam(EShaderFundamentalType::Float, 4, 4)
81 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("InstanceData_WriteCustomFloat")) .AddParam(EShaderFundamentalType::Uint) // InInstanceIndex .AddParam(EShaderFundamentalType::Uint) // InCustomFloatIndex .AddParam(EShaderFundamentalType::Float)
87 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("InstanceData_WriteCustomFloatRaw")) .AddParam(EShaderFundamentalType::Uint) // InInstanceIndex .AddParam(EShaderFundamentalType::Uint) // InCustomFloatIndex .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-563183"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 95 · function

```
FPCGInstanceDataInterfaceParameters, SHADER_PARAMETER(uint32,NumPrimitives)
```

Границы Ctags · строки 95–108

```
107 Вызывает InOutBuilder.AddNestedStruct<FPCGInstanceDataInterfaceParameters>(UID)
```

<a id="sym-563184"></a>

## UPCGInstanceDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 112 · function

```
TCHAR const * UPCGInstanceDataInterface::GetShaderVirtualPath() const
```

AST · строки 112–115

```
114 Возвращает TemplateFilePath
```

<a id="sym-563185"></a>

## UPCGInstanceDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 117 · function

```
void UPCGInstanceDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 117–120

```
119 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-563186"></a>

## UPCGInstanceDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 122 · function

```
void UPCGInstanceDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 122–134

```
124 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
129 Объявляет — FString TemplateFile;
130 Если (ensure(LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)))
132   Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-563187"></a>

## UPCGInstanceDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 136 · function

```
void UPCGInstanceDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

AST · строки 136–141

```
138 Вызывает Super::GetDefines(OutDefinitionSet)
140 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_MAX_PRIMITIVES"), FString::FromInt(PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER)))
```

<a id="sym-563188"></a>

## UPCGInstanceDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 143 · function

```
UComputeDataProvider * UPCGInstanceDataInterface::CreateDataProvider() const
```

AST · строки 143–146

```
145 Возвращает NewObject<UPCGInstanceDataProvider>()
```

<a id="sym-563189"></a>

## UPCGInstanceDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 148 · function

```
void UPCGInstanceDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 148–156

```
150 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
152 Объявляет — const UPCGInstanceDataInterface* InstanceDI = CastChecked<UPCGInstanceDataInterface>(InDataInterface);
154 Объявляет — const FIntVector NumCullingCells = CastChecked<UPCGDataBinding>(InBinding)->GetMaxNumCullingCells(InstanceDI->GetCullingCellExtent());
155 Записывает в NumCullingCellsTotal значение NumCullingCells.X * NumCullingCells.Y * NumCullingCells.Z
```

<a id="sym-563190"></a>

## UPCGInstanceDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 158 · function

```
bool UPCGInstanceDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 158–208

```
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGInstanceDataProvider::PrepareForExecute_GameThread)
161 Объявляет — UPCGDataBinding* Binding = CastChecked<UPCGDataBinding>(InBinding);
163 Если (!Binding->IsMeshSpawnerKernelComplete(GetProducerKernel()))
166   Возвращает false
169 Объявляет — FPCGSpawnerPrimitives* FoundPrimitives = Binding->FindMeshSpawnerPrimitives(GetProducerKernel());
170 Если (!FoundPrimitives)
172   Возвращает true
175 Записывает в PrimitiveFactory значение FoundPrimitives->PrimitiveFactory
176 Если (!PrimitiveFactory)
179   Возвращает true
183 Если (!ensure(PrimitiveFactory->GetNumPrimitives() <= PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER))
185   Вызывает UE_LOGF(LogPCG, Error, "FPCGInstanceDataProvider: %d primitives provided which is more than the maximum limit (%d), instances will not be created.", PrimitiveFactory->GetNumPrimitives(), PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER)
187   Возвращает true
190 Если (!PrimitiveFactory->IsRenderStateCreated())
192   Вызывает UE_LOGF(LogPCG, Verbose, "FPCGInstanceDataProvider: One or more scene proxies were not ready. Will try again on the next tick.")
193   Возвращает false
196 Записывает в NumInstancesAllPrimitives значение 0
198 Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < PrimitiveFactory->GetNumPrimitives(); ++PrimitiveIndex)
200   Обновляет NumInstancesAllPrimitives операцией += с PrimitiveFactory->GetNumInstancesTotal(PrimitiveIndex)
203 Записывает в NumCustomFloatsPerInstance значение FoundPrimitives->NumCustomFloats
205 Записывает в ContextHandle значение InBinding->GetContextHandle()
207 Возвращает true
```

<a id="sym-563191"></a>

## UPCGInstanceDataProvider::PostExecute

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 210 · function

```
bool UPCGInstanceDataProvider::PostExecute(UPCGDataBinding * InBinding)
```

AST · строки 210–218

```
212 Если (!Super::PostExecute(InBinding))
214   Возвращает false
217 Возвращает bWroteInstances
```

<a id="sym-563192"></a>

## UPCGInstanceDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 220 · function

```
FComputeDataProviderRenderProxy * UPCGInstanceDataProvider::GetRenderProxy()
```

AST · строки 220–238

```
222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGInstanceDataProvider::GetRenderProxy)
224 Объявляет — const UPCGSettings* Settings = GetProducerKernel() ? GetProducerKernel()->GetSettings() : nullptr;
226 Объявляет — FPCGInstanceDataProviderProxy::FParams Params = { .PrimitiveFactory = PrimitiveFactory, .NumInstancesAllPrimitives = NumInstancesAllPrimitives, .NumCustomFloatsPerInstance = NumCustomFloatsPerInstance, .NumCullingCellsTotal = NumCullingCellsTotal, .Seed = Settings ? static_cast<uint32>(Settings->GetSeed()) : 42, .DataProvider = MakeWeakObjectPtr(this), .ContextHandle = ContextHandle, };
237 Возвращает new FPCGInstanceDataProviderProxy(Params)
```

<a id="sym-563193"></a>

## UPCGInstanceDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 240 · function

```
void UPCGInstanceDataProvider::Reset()
```

AST · строки 240–250

```
242 Вызывает Super::Reset()
244 Вызывает PrimitiveFactory.Reset()
245 Записывает в NumInstancesAllPrimitives значение 0
246 Записывает в NumCustomFloatsPerInstance значение 0
247 Записывает в NumCullingCellsTotal значение 1
248 Записывает в bWroteInstances значение false
249 Вызывает ContextHandle.Reset()
```

<a id="sym-563194"></a>

## FPCGInstanceDataProviderProxy::FPCGInstanceDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 252 · function

```
FPCGInstanceDataProviderProxy::FPCGInstanceDataProviderProxy(const FParams & InParams)
```

AST · строки 252–290

```
253 Инициализирует — : PrimitiveFactory(InParams.PrimitiveFactory) , NumInstancesAllPrimitives(InParams.NumInstancesAllPrimitives) , NumCustomFloatsPerInstance(InParams.NumCustomFloatsPerInstance) , NumCullingCellsTotal(InParams.NumCullingCellsTotal) , Seed(InParams.Seed) , DataProvider(InParams.DataProvider) , ContextHandle(InParams.ContextHandle)
261 Записывает в bIsValid значение true
263 Если (ensure(DataProvider.IsValid()))
265   Записывает в DataProviderGeneration значение DataProvider->GetGenerationCounter()
267   Если (NumInstancesAllPrimitives == 0)
269     Записывает в DataProvider->bWroteInstances значение true
272 Иначе
274   Вызывает UE_LOGF(LogPCG, Warning, "FPCGInstanceDataProviderProxy: Data provider missing, proxy is invalid, compute graph will not execute.")
275   Записывает в bIsValid значение false
278 Если (PrimitiveFactory)
280   Цикл — for (int32 Index = 0; Index < PrimitiveFactory->GetNumPrimitives(); ++Index)
282     Если (!PrimitiveFactory->GetSceneProxy(Index))
284       Вызывает UE_LOGF(LogPCG, Warning, "FPCGInstanceDataProviderProxy: One or more component proxies were invalid, compute graph will not execute.")
285       Записывает в bIsValid значение false
286       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-563195"></a>

## FPCGInstanceDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 292 · function

```
bool FPCGInstanceDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 292–295

```
294 Возвращает bIsValid && InValidationData.ParameterStructSize == sizeof(FParameters) && NumCullingCellsTotal > 0
```

<a id="sym-563196"></a>

## FPCGInstanceDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 297 · function

```
void FPCGInstanceDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 297–345

```
299 Вызывает LLM_SCOPE_BYTAG(PCG)
301 Объявляет — const uint32 StrideUint4s = 3;
302 Записывает в InstanceData значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(FUintVector4), FMath::Max(1u, NumInstancesAllPrimitives) * StrideUint4s), TEXT("PCGInstanceDataBuffer"))
303 Записывает в InstanceDataUAV значение GraphBuilder.CreateUAV(InstanceData)
305 Объявляет — const uint32 CustomFloatsRequired = FMath::Max(1u, NumInstancesAllPrimitives * NumCustomFloatsPerInstance);
306 Записывает в InstanceCustomFloatData значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), CustomFloatsRequired), TEXT("PCGInstanceCustomFloatDataBuffer"))
307 Записывает в InstanceCustomFloatDataUAV значение GraphBuilder.CreateUAV(InstanceCustomFloatData)
309 Объявляет — const int32 NumPrimitiveCells = FMath::Max(1u, PrimitiveFactory ? PrimitiveFactory->GetNumPrimitives() : 0u) * NumCullingCellsTotal;
311 Записывает в WriteCounters значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), NumPrimitiveCells), TEXT("PCGWriteCounters"))
312 Записывает в WriteCountersUAV значение GraphBuilder.CreateUAV(WriteCounters)
314 Объявляет — TArray<uint32, TInlineAllocator<128>> Zeroes;
315 Вызывает Zeroes.SetNumZeroed(NumPrimitiveCells)
316 Вызывает GraphBuilder.QueueBufferUpload(WriteCounters, MakeConstArrayView(Zeroes))
318 Объявляет — FRDGBufferRef PrimitiveParameters = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(FUintVector2), NumPrimitiveCells), TEXT("PCGPrimitiveParameters"));
319 Записывает в PrimitiveParametersSRV значение GraphBuilder.CreateSRV(PrimitiveParameters)
321 Если (PrimitiveFactory && PrimitiveFactory->GetNumPrimitives() > 0)
323   Объявляет — TArray<FUintVector2, TInlineAllocator<128>> PrimitiveParams;
324   Объявляет — uint32 CumulativeInstanceCount = 0;
326   Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < PrimitiveFactory->GetNumPrimitives(); ++PrimitiveIndex)
328     Цикл — for (int32 CellID = 0; CellID < NumCullingCellsTotal; ++CellID)
331       Объявляет — const uint32 InstanceCount = PrimitiveFactory->GetNumInstances(PrimitiveIndex, CellID);
333       Вызывает PrimitiveParams.Add(FUintVector2(InstanceCount, CumulativeInstanceCount))
335       Обновляет CumulativeInstanceCount операцией += с InstanceCount
339   Вызывает GraphBuilder.QueueBufferUpload(PrimitiveParameters, MakeConstArrayView(PrimitiveParams))
341 Иначе
343   Вызывает GraphBuilder.QueueBufferUpload(PrimitiveParameters, MakeConstArrayView(&FUintVector2::ZeroValue, 1))
```

<a id="sym-563197"></a>

## FPCGInstanceDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 347 · function

```
void FPCGInstanceDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 347–362

```
349 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
350 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
352   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
353   Записывает в Parameters.NumPrimitives значение PrimitiveFactory ? PrimitiveFactory->GetNumPrimitives() : 0
354   Записывает в Parameters.NumInstancesAllPrimitives значение NumInstancesAllPrimitives
355   Записывает в Parameters.NumCustomFloatsPerInstance значение NumCustomFloatsPerInstance
356   Записывает в Parameters.InstanceData значение InstanceDataUAV
357   Записывает в Parameters.InstanceCustomFloatData значение InstanceCustomFloatDataUAV
358   Записывает в Parameters.WriteCounters значение WriteCountersUAV
359   Записывает в Parameters.PrimitiveParameters значение PrimitiveParametersSRV
360   Записывает в Parameters.NumCullingCellsTotal значение NumCullingCellsTotal
```

<a id="sym-563198"></a>

## FPCGInstanceDataProviderProxy::PostSubmit

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 364 · function

```
void FPCGInstanceDataProviderProxy::PostSubmit(FComputeContext & Context) const
```

AST с фрагментами · строки 364–510

```
366 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGInstanceDataProviderProxy::PostSubmit)
368 Если (NumInstancesAllPrimitives == 0)
370   Завершает вызов без значения
373 Объявляет — const TRefCountPtr<FRDGPooledBuffer> InstanceDataExported = Context.GraphBuilder.ConvertToExternalBuffer(InstanceData);
374 Объявляет — const TRefCountPtr<FRDGPooledBuffer> InstanceCustomFloatDataExported = Context.GraphBuilder.ConvertToExternalBuffer(InstanceCustomFloatData);
375 Объявляет — const TRefCountPtr<FRDGPooledBuffer> WriteCountersExported = Context.GraphBuilder.ConvertToExternalBuffer(WriteCounters);
377 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("ApplyPrimitiveSceneUpdates"), /*InDelay=*/0.0f, [DataProviderWeak=DataProvider, DataProviderGeneration=DataProviderGeneration, InstanceDataExported, InstanceCustomFloatDataExported, WriteCountersExported, ContextHandle=ContextHandle, Seed=Seed, NumCullingCellsTotal=NumCullingCellsTotal](float) { UPCGInstanceDataProvider* DataProviderInner = DataProviderWeak.Get(); if (!DataProviderInner || DataProviderInner->GetGenerationCounter() != DataProviderGeneration) { UE_LOGF(LogPCG, Verbose, "Data provider object lost, GPU instancing will fail."); return false; } // All instance data is stored in a single buffer, so this is used to give the scene writer an index to the first primitive. int32 CumulativeInstanceCount = 0; FSceneInterface* Scene = nullptr; if (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin()) { if (FPCGContext* ContextPtr = SharedHandle->GetContext()) { if (UWorld* World = ContextPtr->ExecutionSource.IsValid() ? ContextPtr->ExecutionSource->GetExecutionState().GetWorld() : nullptr) { Scene = World->Scene; } } } if (!Scene) { UE_LOGF(LogPCG, Error, "Missing scene encountered during instancing, should not happen."); return false; } TSharedPtr<IPCGRuntimePrimitiveFactory> Factory = DataProviderInner->PrimitiveFactory; // Defer if any primitive is awaiting render state recreate - writes to the doomed scene proxy's GPU slot get orphaned. if (Factory->IsAnyRenderStateDirty()) { UE_LOGF(LogPCG, Verbose, "FPCGInstanceDataProvider: deferring instance write, primitive render state is dirty, awaiting recreate."); return true; } for (int32 PrimitiveIndex = 0; PrimitiveIndex < Factory->GetNumPrimitives(); ++PrimitiveIndex) { const int32 PrimitiveNumInstances = Factory->GetNumInstancesTotal(PrimitiveIndex); if (PrimitiveNumInstances <= 0) { UE_LOGF(LogPCG, Warning, "Primitive with 0 instances encountered during instancing, should not happen."); continue; } FPrimitiveSceneProxy* SceneProxy = Factory->GetSceneProxy(PrimitiveIndex); if (!SceneProxy) { if (!Factory->IsPrimitiveValid(PrimitiveIndex)) { UE_LOGF(LogPCG, Verbose, "Primitive component was destroyed, aborting instance write."); return false; } UE_LOGF(LogPCG, Verbose, "Scene proxy not ready, retrying next frame."); return true; } // todo_pcg: This is technically a race with the RT and we should try remove these conditions and get to the bottom of why it was needed. if (!ensure(SceneProxy->GetPrimitiveSceneInfo()->GetInstanceSceneDataOffset() >= 0)) { UE_LOGF(LogPCG, Verbose, "Primitive instances not allocated in GPU scene, retrying next frame."); return true; } #if UE_BUILD_SHIPPING const bool bTriggerCapture = false; #else const bool bTriggerCapture = (PCGInstanceDataInterface::TriggerGPUCaptureDispatchIndex > 0); PCGInstanceDataInterface::TriggerGPUCaptureDispatchIndex = FMath::Max(PCGInstanceDataInterface::TriggerGPUCaptureDispatchIndex - 1, 0); #endif // UE_BUILD_SHIPPING FPrimitiveSceneDesc PrimitiveSceneDesc; PrimitiveSceneDesc.SceneProxy = SceneProxy; Scene->UpdatePrimitiveInstancesFromCompute(&PrimitiveSceneDesc, FGPUSceneWriteDelegate::CreateLambda([PrimitiveIndex, PrimitiveNumInstances, CumulativeInstanceCount, Seed, bTriggerCapture, InstanceDataExported, InstanceCustomFloatDataExported, WriteCountersExported, NumCullingCellsTotal=NumCullingCellsTotal](FRDGBuilder& InGraphBuilder, const FGPUSceneWriteDelegateParams& Params) { RDG_EVENT_SCOPE(InGraphBuilder, "SceneComputeUpdateInterface->EnqueueUpdate"); check(Params.PersistentPrimitiveId != (uint32)INDEX_NONE); #if !UE_BUILD_SHIPPING RenderCaptureInterface::FScopedCapture RenderCapture(bTriggerCapture, InGraphBuilder, TEXT("SceneComputeUpdateInterface->EnqueueUpdate")); #endif // !UE_BUILD_SHIPPING FRDGBufferRef InstanceDataInner = InGraphBuilder.RegisterExternalBuffer(InstanceDataExported); FRDGBufferRef InstanceCustomFloatDataInner = InGraphBuilder.RegisterExternalBuffer(InstanceCustomFloatDataExported); FRDGBufferRef WriteCountersInner = InGraphBuilder.RegisterExternalBuffer(WriteCountersExported); // Write instances FPCGSceneWriterCS::FParameters* Parameters = InGraphBuilder.AllocParameters<FPCGSceneWriterCS::FParameters>(); Parameters->InPrimitiveIndex = PrimitiveIndex; Parameters->InNumInstancesAllocatedInGPUScene = PrimitiveNumInstances; Parameters->InInstanceOffset = CumulativeInstanceCount; Parameters->InInstanceData = InGraphBuilder.CreateSRV(InstanceDataInner); Parameters->InInstanceCustomFloatData = InGraphBuilder.CreateSRV(InstanceCustomFloatDataInner); Parameters->InWriteCounters = InGraphBuilder.CreateSRV(WriteCountersInner); Parameters->InPrimitiveId = Params.PersistentPrimitiveId; PRAGMA_DISABLE_DEPRECATION_WARNINGS Parameters->GPUSceneWriterParameters = Params.GPUWriteParams; PRAGMA_ENABLE_DEPRECATION_WARNINGS Parameters->InCustomDataCount = Params.NumCustomDataFloats; Parameters->InPayloadDataFlags = Params.PackedInstanceSceneDataFlags; Parameters->InSeed = Seed; Parameters->InNumCullingCellsTotal = NumCullingCellsTotal; #if PCG_INSTANCE_DATA_LOGGING UE_LOGF(LogPCG, Log, "\tScene writer delegate [%d]:\tPrimitive ID %u,\tsource instance offset %u,\tInstanceSceneDataOffset %u, num instances %u", Parameters->InPrimitiveIndex, Parameters->InPrimitiveId, Parameters->InInstanceOffset, Params.InstanceSceneDataOffset, Parameters->InNumInstancesAllocatedInGPUScene); #endif TShaderMapRef<FPCGSceneWriterCS> Shader(GetGlobalShaderMap(GMaxRHIFeatureLevel)); const FIntVector WrappedGroupCount = FComputeShaderUtils::GetGroupCountWrapped(FMath::DivideAndRoundUp<int>(PrimitiveNumInstances, FPCGSceneWriterCS::NumThreadsPerGroup)); FComputeShaderUtils::AddPass(InGraphBuilder, RDG_EVENT_NAME("PCGWriteInstanceData"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, Shader, Parameters, WrappedGroupCount); })); CumulativeInstanceCount += PrimitiveNumInstances; } DataProviderInner->bWroteInstances = true; return false; })
```

<a id="sym-563199"></a>

## FPCGInstanceDataProviderProxy::PostSubmit::__anon4eb325560102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 378 · function

```
FPCGInstanceDataProviderProxy::PostSubmit::__anon4eb325560102(float)
```

Лямбда AST с фрагментами · строки 378–509

```
377 Захват лямбды — [DataProviderWeak=DataProvider, DataProviderGeneration=DataProviderGeneration, InstanceDataExported, InstanceCustomFloatDataExported, WriteCountersExported, ContextHandle=ContextHandle, Seed=Seed, NumCullingCellsTotal=NumCullingCellsTotal]
379 Объявляет — UPCGInstanceDataProvider* DataProviderInner = DataProviderWeak.Get();
380 Если (!DataProviderInner || DataProviderInner->GetGenerationCounter() != DataProviderGeneration)
382   Вызывает UE_LOGF(LogPCG, Verbose, "Data provider object lost, GPU instancing will fail.")
383   Возвращает false
387 Объявляет — int32 CumulativeInstanceCount = 0;
389 Объявляет — FSceneInterface* Scene = nullptr;
391 Если (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin())
393   Если (FPCGContext* ContextPtr = SharedHandle->GetContext())
395     Если (UWorld* World = ContextPtr->ExecutionSource.IsValid() ? ContextPtr->ExecutionSource->GetExecutionState().GetWorld() : nullptr)
397       Записывает в Scene значение World->Scene
402 Если (!Scene)
404   Вызывает UE_LOGF(LogPCG, Error, "Missing scene encountered during instancing, should not happen.")
405   Возвращает false
408 Объявляет — TSharedPtr<IPCGRuntimePrimitiveFactory> Factory = DataProviderInner->PrimitiveFactory;
411 Если (Factory->IsAnyRenderStateDirty())
413   Вызывает UE_LOGF(LogPCG, Verbose, "FPCGInstanceDataProvider: deferring instance write, primitive render state is dirty, awaiting recreate.")
414   Возвращает true
417 Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < Factory->GetNumPrimitives(); ++PrimitiveIndex)
419   Объявляет — const int32 PrimitiveNumInstances = Factory->GetNumInstancesTotal(PrimitiveIndex);
421   Если (PrimitiveNumInstances <= 0)
423     Вызывает UE_LOGF(LogPCG, Warning, "Primitive with 0 instances encountered during instancing, should not happen.")
424     Переходит к следующей итерации — continue;
427   Объявляет — FPrimitiveSceneProxy* SceneProxy = Factory->GetSceneProxy(PrimitiveIndex);
428   Если (!SceneProxy)
430     Если (!Factory->IsPrimitiveValid(PrimitiveIndex))
432       Вызывает UE_LOGF(LogPCG, Verbose, "Primitive component was destroyed, aborting instance write.")
433       Возвращает false
436     Вызывает UE_LOGF(LogPCG, Verbose, "Scene proxy not ready, retrying next frame.")
437     Возвращает true
441   Если (!ensure(SceneProxy->GetPrimitiveSceneInfo()->GetInstanceSceneDataOffset() >= 0))
443     Вызывает UE_LOGF(LogPCG, Verbose, "Primitive instances not allocated in GPU scene, retrying next frame.")
444     Возвращает true
447   Ветка препроцессора — #if UE_BUILD_SHIPPING
448     Объявляет — const bool bTriggerCapture = false;
449     Ветка препроцессора — #else
450       Объявляет — const bool bTriggerCapture = (PCGInstanceDataInterface::TriggerGPUCaptureDispatchIndex > 0);
451       Записывает в PCGInstanceDataInterface::TriggerGPUCaptureDispatchIndex значение FMath::Max(PCGInstanceDataInterface::TriggerGPUCaptureDispatchIndex - 1, 0)
454   Объявляет — FPrimitiveSceneDesc PrimitiveSceneDesc;
455   Записывает в PrimitiveSceneDesc.SceneProxy значение SceneProxy
457   Вызывает Scene->UpdatePrimitiveInstancesFromCompute(&PrimitiveSceneDesc, FGPUSceneWriteDelegate::CreateLambda([PrimitiveIndex, PrimitiveNumInstances, CumulativeInstanceCount, Seed, bTriggerCapture, InstanceDataExported, InstanceCustomFloatDataExported, WriteCountersExported, NumCullingCellsTotal=NumCullingCellsTotal](FRDGBuilder& InGraphBuilder, const FGPUSceneWriteDelegateParams& Params) { RDG_EVENT_SCOPE(InGraphBuilder, "SceneComputeUpdateInterface->EnqueueUpdate"); check(Params.PersistentPrimitiveId != (uint32)INDEX_NONE); #if !UE_BUILD_SHIPPING RenderCaptureInterface::FScopedCapture RenderCapture(bTriggerCapture, InGraphBuilder, TEXT("SceneComputeUpdateInterface->EnqueueUpdate")); #endif // !UE_BUILD_SHIPPING FRDGBufferRef InstanceDataInner = InGraphBuilder.RegisterExternalBuffer(InstanceDataExported); FRDGBufferRef InstanceCustomFloatDataInner = InGraphBuilder.RegisterExternalBuffer(InstanceCustomFloatDataExported); FRDGBufferRef WriteCountersInner = InGraphBuilder.RegisterExternalBuffer(WriteCountersExported); // Write instances FPCGSceneWriterCS::FParameters* Parameters = InGraphBuilder.AllocParameters<FPCGSceneWriterCS::FParameters>(); Parameters->InPrimitiveIndex = PrimitiveIndex; Parameters->InNumInstancesAllocatedInGPUScene = PrimitiveNumInstances; Parameters->InInstanceOffset = CumulativeInstanceCount; Parameters->InInstanceData = InGraphBuilder.CreateSRV(InstanceDataInner); Parameters->InInstanceCustomFloatData = InGraphBuilder.CreateSRV(InstanceCustomFloatDataInner); Parameters->InWriteCounters = InGraphBuilder.CreateSRV(WriteCountersInner); Parameters->InPrimitiveId = Params.PersistentPrimitiveId; PRAGMA_DISABLE_DEPRECATION_WARNINGS Parameters->GPUSceneWriterParameters = Params.GPUWriteParams; PRAGMA_ENABLE_DEPRECATION_WARNINGS Parameters->InCustomDataCount = Params.NumCustomDataFloats; Parameters->InPayloadDataFlags = Params.PackedInstanceSceneDataFlags; Parameters->InSeed = Seed; Parameters->InNumCullingCellsTotal = NumCullingCellsTotal; #if PCG_INSTANCE_DATA_LOGGING UE_LOGF(LogPCG, Log, "\tScene writer delegate [%d]:\tPrimitive ID %u,\tsource instance offset %u,\tInstanceSceneDataOffset %u, num instances %u", Parameters->InPrimitiveIndex, Parameters->InPrimitiveId, Parameters->InInstanceOffset, Params.InstanceSceneDataOffset, Parameters->InNumInstancesAllocatedInGPUScene); #endif TShaderMapRef<FPCGSceneWriterCS> Shader(GetGlobalShaderMap(GMaxRHIFeatureLevel)); const FIntVector WrappedGroupCount = FComputeShaderUtils::GetGroupCountWrapped(FMath::DivideAndRoundUp<int>(PrimitiveNumInstances, FPCGSceneWriterCS::NumThreadsPerGroup)); FComputeShaderUtils::AddPass(InGraphBuilder, RDG_EVENT_NAME("PCGWriteInstanceData"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, Shader, Parameters, WrappedGroupCount); }))
503   Обновляет CumulativeInstanceCount операцией += с PrimitiveNumInstances
506 Записывает в DataProviderInner->bWroteInstances значение true
508 Возвращает false
```

<a id="sym-563200"></a>

## FPCGInstanceDataProviderProxy::PostSubmit::__anon4eb325560102::__anon4eb325560202

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.cpp, строка 458 · function

```
FPCGInstanceDataProviderProxy::PostSubmit::__anon4eb325560102::__anon4eb325560202(FRDGBuilder& InGraphBuilder, const FGPUSceneWriteDelegateParams& Params)
```

Лямбда AST с фрагментами · строки 458–501

```
457 Захват лямбды — [PrimitiveIndex, PrimitiveNumInstances, CumulativeInstanceCount, Seed, bTriggerCapture, InstanceDataExported, InstanceCustomFloatDataExported, WriteCountersExported, NumCullingCellsTotal=NumCullingCellsTotal]
459 Вызывает RDG_EVENT_SCOPE(InGraphBuilder, "SceneComputeUpdateInterface->EnqueueUpdate")
460 Вызывает check(Params.PersistentPrimitiveId != (uint32)INDEX_NONE)
462 Ветка препроцессора — #if !UE_BUILD_SHIPPING
463   Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(bTriggerCapture, InGraphBuilder, TEXT("SceneComputeUpdateInterface->EnqueueUpdate"));
466 Объявляет — FRDGBufferRef InstanceDataInner = InGraphBuilder.RegisterExternalBuffer(InstanceDataExported);
467 Объявляет — FRDGBufferRef InstanceCustomFloatDataInner = InGraphBuilder.RegisterExternalBuffer(InstanceCustomFloatDataExported);
468 Объявляет — FRDGBufferRef WriteCountersInner = InGraphBuilder.RegisterExternalBuffer(WriteCountersExported);
471 Объявляет — FPCGSceneWriterCS::FParameters* Parameters = InGraphBuilder.AllocParameters<FPCGSceneWriterCS::FParameters>();
472 Записывает в Parameters->InPrimitiveIndex значение PrimitiveIndex
473 Записывает в Parameters->InNumInstancesAllocatedInGPUScene значение PrimitiveNumInstances
474 Записывает в Parameters->InInstanceOffset значение CumulativeInstanceCount
475 Записывает в Parameters->InInstanceData значение InGraphBuilder.CreateSRV(InstanceDataInner)
476 Записывает в Parameters->InInstanceCustomFloatData значение InGraphBuilder.CreateSRV(InstanceCustomFloatDataInner)
477 Записывает в Parameters->InWriteCounters значение InGraphBuilder.CreateSRV(WriteCountersInner)
478 Записывает в Parameters->InPrimitiveId значение Params.PersistentPrimitiveId
479 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Parameters->GPUSceneWriterParameters = Params.GPUWriteParams;
481 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Parameters->InCustomDataCount = Params.NumCustomDataFloats;
483 Записывает в Parameters->InPayloadDataFlags значение Params.PackedInstanceSceneDataFlags
484 Записывает в Parameters->InSeed значение Seed
485 Записывает в Parameters->InNumCullingCellsTotal значение NumCullingCellsTotal
487 Ветка препроцессора — #if PCG_INSTANCE_DATA_LOGGING
488   Вызывает UE_LOGF(LogPCG, Log, "\tScene writer delegate [%d]:\tPrimitive ID %u,\tsource instance offset %u,\tInstanceSceneDataOffset %u, num instances %u", Parameters->InPrimitiveIndex, Parameters->InPrimitiveId, Parameters->InInstanceOffset, Params.InstanceSceneDataOffset, Parameters->InNumInstancesAllocatedInGPUScene)
496 Объявляет — TShaderMapRef<FPCGSceneWriterCS> Shader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
498 Объявляет — const FIntVector WrappedGroupCount = FComputeShaderUtils::GetGroupCountWrapped(FMath::DivideAndRoundUp<int>(PrimitiveNumInstances, FPCGSceneWriterCS::NumThreadsPerGroup));
500 Вызывает FComputeShaderUtils::AddPass(InGraphBuilder, RDG_EVENT_NAME("PCGWriteInstanceData"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, Shader, Parameters, WrappedGroupCount)
```

<a id="sym-563201"></a>

## UPCGInstanceDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 26 · function

```
TCHAR const * UPCGInstanceDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGInstanceData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("PCGInstanceData")
```

<a id="sym-563202"></a>

## UPCGInstanceDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 27 · prototype

```
void UPCGInstanceDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563182)

<a id="sym-563203"></a>

## UPCGInstanceDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 28 · prototype

```
void UPCGInstanceDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563204"></a>

## UPCGInstanceDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 29 · prototype

```
TCHAR const * UPCGInstanceDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563184)

<a id="sym-563205"></a>

## UPCGInstanceDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 30 · prototype

```
void UPCGInstanceDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563185)

<a id="sym-563206"></a>

## UPCGInstanceDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 31 · prototype

```
void UPCGInstanceDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563186)

<a id="sym-563207"></a>

## UPCGInstanceDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 32 · prototype

```
void UPCGInstanceDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563187)

<a id="sym-563208"></a>

## UPCGInstanceDataInterface::GetRequiresPostSubmitCall

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 33 · function

```
bool UPCGInstanceDataInterface::GetRequiresPostSubmitCall() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-563209"></a>

## UPCGInstanceDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 34 · prototype

```
UComputeDataProvider * UPCGInstanceDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563188)

<a id="sym-563210"></a>

## UPCGInstanceDataInterface::SetInputPinProvidingData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 37 · function

```
void UPCGInstanceDataInterface::SetInputPinProvidingData(FName InInputPinProvidingData)
```

Выполняет присваивание InputPinProvidingData из InInputPinProvidingData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в InputPinProvidingData значение InInputPinProvidingData
```

<a id="sym-563211"></a>

## UPCGInstanceDataInterface::GetCullingCellExtent

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 39 · function

```
int32 UPCGInstanceDataInterface::GetCullingCellExtent() const
```

AST · строки 39–39

```
39 Возвращает CullingCellExtent
```

<a id="sym-563212"></a>

## UPCGInstanceDataInterface::SetCullingCellExtent

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 40 · function

```
void UPCGInstanceDataInterface::SetCullingCellExtent(int32 InGridSize)
```

Выполняет присваивание CullingCellExtent из InGridSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в CullingCellExtent значение InGridSize
```

<a id="sym-563213"></a>

## UPCGInstanceDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 62 · prototype

```
void UPCGInstanceDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563189)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563214"></a>

## UPCGInstanceDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 63 · prototype

```
bool UPCGInstanceDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563190)

<a id="sym-563215"></a>

## UPCGInstanceDataProvider::PostExecute

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 64 · prototype

```
bool UPCGInstanceDataProvider::PostExecute(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563191)

<a id="sym-563216"></a>

## UPCGInstanceDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 65 · prototype

```
FComputeDataProviderRenderProxy * UPCGInstanceDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563192)

<a id="sym-563217"></a>

## UPCGInstanceDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 66 · prototype

```
void UPCGInstanceDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563193)

<a id="sym-563218"></a>

## FPCGInstanceDataProviderProxy::FPCGInstanceDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 97 · prototype

```
FPCGInstanceDataProviderProxy::FPCGInstanceDataProviderProxy(const FParams & InParams)
```

[Разбор связанной реализации](symbols-0564.md#sym-563194)

<a id="sym-563219"></a>

## FPCGInstanceDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 100 · prototype

```
bool FPCGInstanceDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563195)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563220"></a>

## FPCGInstanceDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 101 · prototype

```
void FPCGInstanceDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563196)

<a id="sym-563221"></a>

## FPCGInstanceDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 102 · prototype

```
void FPCGInstanceDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563197)

<a id="sym-563222"></a>

## FPCGInstanceDataProviderProxy::PostSubmit

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGInstanceDataInterface.h, строка 103 · prototype

```
void FPCGInstanceDataProviderProxy::PostSubmit(FComputeContext & Context) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563198)

<a id="sym-563223"></a>

## FPCGLandscapeTextureResource::FPCGLandscapeTextureResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 43 · function

```
FPCGLandscapeTextureResource::FPCGLandscapeTextureResource(const FIntPoint & InCellCount)
```

AST · строки 43–43

```
43 Инициализирует — : CellCount(InCellCount)
43 Пустое тело функции.
```

<a id="sym-563224"></a>

## FPCGLandscapeTextureResource::~FPCGLandscapeTextureResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 44 · prototype

```
FPCGLandscapeTextureResource::~FPCGLandscapeTextureResource()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-563225"></a>

## FPCGLandscapeTextureResource::FPCGLandscapeTextureResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 46 · prototype

```
FPCGLandscapeTextureResource::FPCGLandscapeTextureResource()
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-563226"></a>

## FPCGLandscapeTextureResource::FPCGLandscapeTextureResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 47 · prototype

```
FPCGLandscapeTextureResource::FPCGLandscapeTextureResource(const FPCGLandscapeTextureResource &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-563227"></a>

## FPCGLandscapeTextureResource::FPCGLandscapeTextureResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 48 · prototype

```
FPCGLandscapeTextureResource::FPCGLandscapeTextureResource(const FPCGLandscapeTextureResource &&)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-563228"></a>

## FPCGLandscapeTextureResource::InitRHI

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 50 · function

```
void FPCGLandscapeTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 50–59

```
52 Если (HeightValues.Num())
54   Объявляет — FResourceBulkDataArrayView BulkData(HeightValues);
55   Вызывает HeightTexture.Initialize(RHICmdList, TEXT("FLandscapeTextureResource_HeightTexture"), sizeof(float), CellCount.X, CellCount.Y, EPixelFormat::PF_R32_FLOAT, FTextureReadBuffer2D::DefaultTextureInitFlag, &BulkData)
58 Вызывает ReleaseSourceData()
```

<a id="sym-563229"></a>

## FPCGLandscapeTextureResource::ReleaseRHI

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 61 · function

```
void FPCGLandscapeTextureResource::ReleaseRHI()
```

Передаёт управление HeightTexture.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает HeightTexture.Release()
```

<a id="sym-563230"></a>

## FPCGLandscapeTextureResource::ReleaseSourceData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 62 · function

```
void FPCGLandscapeTextureResource::ReleaseSourceData()
```

Передаёт управление HeightValues.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает HeightValues.Empty()
```

<a id="sym-563231"></a>

## FPCGLandscapeTextureResource::GetHeightTexture

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 63 · function

```
FRHITexture * FPCGLandscapeTextureResource::GetHeightTexture() const
```

AST · строки 63–63

```
63 Возвращает HeightTexture.Buffer
```

<a id="sym-563232"></a>

## FPCGLandscapeTextureResource::GetDimensions

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 64 · function

```
FIntPoint FPCGLandscapeTextureResource::GetDimensions() const
```

AST · строки 64–64

```
64 Возвращает CellCount
```

<a id="sym-563233"></a>

## FPCGLandscapeTextureResource::EditHeightValues

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 66 · function

```
TArray<float> & FPCGLandscapeTextureResource::EditHeightValues(int32 SampleCount)
```

Границы Ctags · строки 66–73

```
68 Объявляет — const float DefaultHeight = 0.0f;
69 Вызывает HeightValues.Reset(SampleCount)
70 Вызывает HeightValues.Init(DefaultHeight, SampleCount)
72 Возвращает HeightValues
```

<a id="sym-563234"></a>

## FPCGLandscapeResource::FPCGLandscapeResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 82 · function

```
FPCGLandscapeResource::FPCGLandscapeResource(const FResourceKey & InKey)
```

AST · строки 82–142

```
83 Инициализирует — : ResourceKey(InKey)
85 Объявляет — const ULandscapeInfo* LandscapeInfo = ResourceKey.Source->GetLandscapeInfo();
86 Если (!LandscapeInfo)
88   Вызывает UE_LOGF(LogPCG, Warning, "FPCGLandscapeResource: Could not retrieve landscape info to setup landscape height data.")
89   Завершает вызов без значения
92 Объявляет — const int32 ComponentQuadCount = ResourceKey.Source->ComponentSizeQuads;
93 Объявляет — const FIntPoint RegionSpan = ResourceKey.MaxCaptureRegion - ResourceKey.MinCaptureRegion + FIntPoint(1, 1);
94 Объявляет — const FIntPoint CaptureQuadSpan = RegionSpan * ComponentQuadCount;
95 Объявляет — const FIntPoint CaptureVertexSpan = CaptureQuadSpan + FIntPoint(1, 1);
96 Объявляет — const int32 SampleCount = CaptureVertexSpan.X * CaptureVertexSpan.Y;
98 Записывает в LandscapeTexture значение new FPCGLandscapeTextureResource(CaptureVertexSpan)
100 Объявляет — TArray<float>* HeightValues = &LandscapeTexture->EditHeightValues(SampleCount);
102 Объявляет — const FIntPoint RegionVertexBase = ResourceKey.MinCaptureRegion * ComponentQuadCount;
104 Перебор — for (const FIntPoint& Region : ResourceKey.CapturedRegions)
106   Объявляет — auto FoundCollisionComponent = LandscapeInfo->XYtoCollisionComponentMap.Find(Region);
107   Вызывает check(FoundCollisionComponent)
109   Если (FoundCollisionComponent)
111     Если (const ULandscapeHeightfieldCollisionComponent* CollisionComponent = *FoundCollisionComponent)
113       Если (HeightValues)
115         Объявляет — const FIntPoint SectionBase = (Region - ResourceKey.MinCaptureRegion) * ComponentQuadCount;
116         Вызывает CollisionComponent->FillHeightTile(*HeightValues, SectionBase.X + SectionBase.Y * CaptureVertexSpan.X, CaptureVertexSpan.X)
123 Записывает в CellCount значение CaptureVertexSpan
126 Объявляет — FVector2D UVScale(1.0f / CaptureVertexSpan.X, 1.0f / CaptureVertexSpan.Y);
128 Записывает в UVScaleBias значение FVector4( UVScale.X, UVScale.Y, (0.5f - RegionVertexBase.X) * UVScale.X, (0.5f - RegionVertexBase.Y) * UVScale.Y)
134 Объявляет — FTransform LandscapeTransform = ResourceKey.Source->GetTransform();
135 Объявляет — FLargeWorldRenderPosition LandscapeTransformOrigin(LandscapeTransform.GetLocation());
137 Записывает в LandscapeLWCTile значение LandscapeTransformOrigin.GetTile()
138 Вызывает LandscapeTransform.SetLocation(FVector(LandscapeTransformOrigin.GetOffset()))
140 Записывает в ActorToWorldTransform значение LandscapeTransform.ToMatrixWithScale()
141 Записывает в WorldToActorTransform значение ActorToWorldTransform.Inverse()
```

<a id="sym-563235"></a>

## FPCGLandscapeResource::~FPCGLandscapeResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 144 · function

```
FPCGLandscapeResource::~FPCGLandscapeResource()
```

AST · строки 144–164

```
146 Если (LandscapeTexture)
149   Вызывает ENQUEUE_RENDER_COMMAND(BeginDestroyCommand)([RT_Resource = LandscapeTexture](FRHICommandListImmediate& RHICmdList) { check(RT_Resource); RT_Resource->ReleaseResource(); // On some RHIs textures will push data on the RHI thread // Therefore we are not 'released' until the RHI thread has processed all commands RHICmdList.EnqueueLambda([RT_Resource](FRHICommandListImmediate& RHICmdList) { delete RT_Resource; }); })
162   Записывает в LandscapeTexture значение nullptr
```

<a id="sym-563236"></a>

## FPCGLandscapeResource::~FPCGLandscapeResource::__anon4543d74c0102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 150 · function

```
FPCGLandscapeResource::~FPCGLandscapeResource::__anon4543d74c0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 150–160

```
149 Захват лямбды — [RT_Resource = LandscapeTexture]
151 Вызывает check(RT_Resource)
152 Вызывает RT_Resource->ReleaseResource()
156 Вызывает RHICmdList.EnqueueLambda([RT_Resource](FRHICommandListImmediate& RHICmdList) { delete RT_Resource; })
```

<a id="sym-563237"></a>

## FPCGLandscapeResource::~FPCGLandscapeResource::__anon4543d74c0102::__anon4543d74c0202

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 157 · function

```
FPCGLandscapeResource::~FPCGLandscapeResource::__anon4543d74c0102::__anon4543d74c0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [RT_Resource]
158 Операция — delete RT_Resource
```

<a id="sym-563238"></a>

## UPCGLandscapeDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 166 · function

```
void UPCGLandscapeDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 166–182

```
168 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetHeight")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Float, 3)
173 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNormal")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Float, 3)
178 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetBaseColor")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Float, 3)
```

<a id="sym-563239"></a>

## SHADER_PARAMETER_SRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 186 · function

```
FPCGLandscapeDataInterfaceParameters, SHADER_PARAMETER_SRV(Texture2D,HeightVirtualTexture)
```

Границы Ctags · строки 186–248

```
247 Вызывает InOutBuilder.AddNestedStruct<FPCGLandscapeDataInterfaceParameters>(UID)
```

<a id="sym-563240"></a>

## UPCGLandscapeDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 252 · function

```
TCHAR const * UPCGLandscapeDataInterface::GetShaderVirtualPath() const
```

AST · строки 252–255

```
254 Возвращает TemplateFilePath
```

<a id="sym-563241"></a>

## UPCGLandscapeDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 257 · function

```
void UPCGLandscapeDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 257–262

```
259 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
260 Вызывает GetShaderFileHash(TEXT("/Engine/Private/VirtualTextureCommon.ush"), EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
261 Вызывает GetShaderFileHash(TEXT("/Plugin/PCG/Private/PCGVirtualTextureCommon.ush"), EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-563242"></a>

## UPCGLandscapeDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 264 · function

```
void UPCGLandscapeDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 264–276

```
266 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
271 Объявляет — FString TemplateFile;
272 Если (ensure(LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)))
274   Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-563243"></a>

## UPCGLandscapeDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 278 · function

```
UComputeDataProvider * UPCGLandscapeDataInterface::CreateDataProvider() const
```

AST · строки 278–281

```
280 Возвращает NewObject<UPCGLandscapeDataProvider>()
```

<a id="sym-563244"></a>

## UPCGLandscapeDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 283 · function

```
void UPCGLandscapeDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 283–349

```
285 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeDataProvider::Initialize)
287 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
289 Объявляет — const UPCGLandscapeDataInterface* DataInterface = CastChecked<UPCGLandscapeDataInterface>(InDataInterface);
291 Объявляет — UPCGDataBinding* Binding = CastChecked<UPCGDataBinding>(InBinding);
293 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = Binding->GetExecutionSource();
294 Вызывает check(ExecutionSource)
296 Объявляет — const UWorld* World = ExecutionSource->GetExecutionState().GetWorld();
297 Объявляет — const FBox ComponentBounds = ExecutionSource->GetExecutionState().GetBounds();
298 Объявляет — const UPCGComponent* SourceComponent = Cast<UPCGComponent>(ExecutionSource);
301 Объявляет — const bool bCanSampleVirtualTextures = SourceComponent && SourceComponent->IsManagedByRuntimeGenSystem() && PCGLandscapeDataInterface::CVarEnableLandscapeVTSampling.GetValueOnAnyThread();
303 Объявляет — auto TestLandscape = [World, &ComponentBounds](const ALandscape* InLandscape) { if (InLandscape->GetWorld() == World) { if (const ULandscapeInfo* LandscapeInfo = InLandscape->GetLandscapeInfo()) { for (const auto& ComponentIt : LandscapeInfo->XYtoCollisionComponentMap) { if (ComponentBounds.IntersectXY(ComponentIt.Value->Bounds.GetBox())) { return true; } } } } return false; };
323 Вызывает check(!DataInterface->GetDownstreamInputPinLabelAliases().IsEmpty())
324 Объявляет — const TArray<FPCGTaggedData> TaggedDatas = Binding->GetInputDataCollection().GetInputsByPin(DataInterface->GetDownstreamInputPinLabelAliases()[0]);
326 Если (!TaggedDatas.IsEmpty())
328   Вызывает ensure(TaggedDatas.Num() == 1)
329   Вызывает ensure(TaggedDatas[0].Data->IsA<UPCGLandscapeData>())
331   Если (const UPCGLandscapeData* LandscapeData = Cast<UPCGLandscapeData>(TaggedDatas[0].Data))
333     Перебор — for (TSoftObjectPtr<ALandscapeProxy> LandscapeProxyPtr : LandscapeData->Landscapes)
335       Если (ALandscapeProxy* LandscapeProxy = LandscapeProxyPtr.Get())
337         Если (ALandscape* Landscape = LandscapeProxy->GetLandscapeActor())
339           Если (TestLandscape(Landscape))
341             Вызывает InitFromLandscape(Binding, Landscape, ComponentBounds, bCanSampleVirtualTextures && LandscapeData->CanSampleVirtualTextures(), LandscapeData->CanSampleVirtualTextureNormals())
342             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-563245"></a>

## UPCGLandscapeDataProvider::Initialize::__anon4543d74c0302

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 304 · function

```
UPCGLandscapeDataProvider::Initialize::__anon4543d74c0302(const ALandscape* InLandscape)
```

Лямбда AST · строки 304–320

```
303 Захват лямбды — [World, &ComponentBounds]
305 Если (InLandscape->GetWorld() == World)
307   Если (const ULandscapeInfo* LandscapeInfo = InLandscape->GetLandscapeInfo())
309     Перебор — for (const auto& ComponentIt : LandscapeInfo->XYtoCollisionComponentMap)
311       Если (ComponentBounds.IntersectXY(ComponentIt.Value->Bounds.GetBox()))
313         Возвращает true
319 Возвращает false
```

<a id="sym-563246"></a>

## UPCGLandscapeDataProvider::InitFromLandscape

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 351 · function

```
void UPCGLandscapeDataProvider::InitFromLandscape(UPCGDataBinding * InBinding,ALandscape * InLandscape,const FBox & Bounds,bool bAllowSampleVirtualTexture,bool bAllowSampleVirtualTextureNormal)
```

AST · строки 351–375

```
353 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeDataProvider::InitFromLandscape)
354 Вызывает check(IsInGameThread())
356 Если (!ensure(InLandscape))
358   Завершает вызов без значения
361 Записывает в LandscapeGridSize значение FVector2D(InLandscape->GetTransform().GetScale3D())
363 Если (bAllowSampleVirtualTexture)
365   Вызывает InitializeRuntimeVirtualTextures(InLandscape, bAllowSampleVirtualTextureNormal)
369 Если (!HeightVirtualTexture)
371   Вызывает UE_CLOGF(bAllowSampleVirtualTexture, LogPCG, Verbose, "UPCGLandscapeDataProvider: No runtime virtual texture found to use for landscape heights, falling back to uploading data from landscape collision components.")
373   Вызывает InitializeFromLandscapeCollision(InBinding, InLandscape, Bounds)
```

<a id="sym-563247"></a>

## UPCGLandscapeDataProvider::InitializeRuntimeVirtualTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 377 · function

```
void UPCGLandscapeDataProvider::InitializeRuntimeVirtualTextures(ALandscape * InLandscape,bool bAllowSampleVirtualTextureNormal)
```

AST · строки 377–453

```
379 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeDataProvider::InitializeRuntimeVirtualTextures)
380 Вызывает check(InLandscape)
382 Объявляет — int32 BaseColorVirtualTextureIndex = INDEX_NONE;
383 Объявляет — int32 HeightVirtualTextureIndex = INDEX_NONE;
384 Объявляет — int32 NormalVirtualTextureIndex = INDEX_NONE;
387 Если (UseVirtualTexturing(GMaxRHIShaderPlatform))
389   Объявляет — const int32 RuntimeVirtualTextureCount = InLandscape->RuntimeVirtualTextures.Num();
390   Цикл — for (int32 TextureIndex = 0; TextureIndex < RuntimeVirtualTextureCount; ++TextureIndex)
392     Если (const URuntimeVirtualTexture* RVT = InLandscape->RuntimeVirtualTextures[TextureIndex])
394       Объявляет — const ERuntimeVirtualTextureMaterialType VirtualMaterialType = RVT->GetMaterialType();
396       Выбор ветви — switch (VirtualMaterialType)
398         Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
399           Если (HeightVirtualTextureIndex == INDEX_NONE)
401             Записывает в HeightVirtualTextureIndex значение TextureIndex
403           Выходит из ближайшего цикла или switch — break;
404         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
405         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
406         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
407         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
408           Если (NormalVirtualTextureIndex == INDEX_NONE)
410             Записывает в NormalVirtualTextureIndex значение TextureIndex
411             Записывает в NormalVirtualTextureMode значение VirtualMaterialType
414         Ветка ERuntimeVirtualTextureMaterialType::BaseColor
415           Если (BaseColorVirtualTextureIndex == INDEX_NONE)
417             Записывает в BaseColorVirtualTextureIndex значение TextureIndex
419           Выходит из ближайшего цикла или switch — break;
422       Если (BaseColorVirtualTextureIndex == TextureIndex)
424         Записывает в bBaseColorSRGB значение RVT->IsLayerSRGB(0)
426         Если (RVT->IsLayerYCoCg(0))
428           Записывает в BaseColorVirtualTextureUnpackType значение PCGVirtualTextureCommon::EBaseColorUnpackType::YCoCgUnpack
430         Иначе
430           Если (VirtualMaterialType == ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness)
432             Записывает в BaseColorVirtualTextureUnpackType значение PCGVirtualTextureCommon::EBaseColorUnpackType::SRGBUnpack
439 Записывает в BaseColorVirtualTexture значение InLandscape->RuntimeVirtualTextures.IsValidIndex(BaseColorVirtualTextureIndex) ? BaseColorVirtualTexture = InLandscape->RuntimeVirtualTextures[BaseColorVirtualTextureIndex] : nullptr
443 Записывает в HeightVirtualTexture значение InLandscape->RuntimeVirtualTextures.IsValidIndex(HeightVirtualTextureIndex) ? InLandscape->RuntimeVirtualTextures[HeightVirtualTextureIndex] : nullptr
447 Если (bAllowSampleVirtualTextureNormal)
449   Записывает в NormalVirtualTexture значение InLandscape->RuntimeVirtualTextures.IsValidIndex(NormalVirtualTextureIndex) ? InLandscape->RuntimeVirtualTextures[NormalVirtualTextureIndex] : nullptr
```

<a id="sym-563248"></a>

## UPCGLandscapeDataProvider::InitializeFromLandscapeCollision

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 455 · function

```
void UPCGLandscapeDataProvider::InitializeFromLandscapeCollision(UPCGDataBinding * InBinding,ALandscape * InLandscape,const FBox & Bounds)
```

AST · строки 455–555

```
457 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeDataProvider::InitializeFromLandscapeCollision)
458 Вызывает check(InLandscape)
460 Объявляет — const ULandscapeInfo* LandscapeInfo = InLandscape->GetLandscapeInfo();
462 Если (!ensure(LandscapeInfo))
464   Завершает вызов без значения
468 Объявляет — const int32 MaxLandscapeRegionCount = LandscapeInfo->XYtoCollisionComponentMap.Num();
470 Объявляет — const FVector3f LWCTile(0, 0, 0);
471 Объявляет — const FVector LWCTileOffset = FVector(LWCTile) * FLargeWorldRenderScalar::GetTileSize();
472 Объявляет — FBox SystemWorldBounds = Bounds;
473 Обновляет SystemWorldBounds.Min операцией += с LWCTileOffset
475 Обновляет SystemWorldBounds.Max операцией += с LWCTileOffset + FVector(LandscapeGridSize.X, LandscapeGridSize.Y, 0.0)
477 Объявляет — const FTransform& LandscapeActorToWorld = InLandscape->LandscapeActorToWorld();
478 Объявляет — const FVector SystemMinInLandscape = LandscapeActorToWorld.InverseTransformPosition(SystemWorldBounds.Min);
479 Объявляет — const FVector SystemMaxInLandscape = LandscapeActorToWorld.InverseTransformPosition(SystemWorldBounds.Max);
481 Объявляет — FBox SystemBoundsInLandscape( SystemMinInLandscape.ComponentMin(SystemMaxInLandscape), SystemMinInLandscape.ComponentMax(SystemMaxInLandscape));
486 Объявляет — const double QuadSizeScaleFactor = 1.0 / ((double)InLandscape->ComponentSizeQuads);
487 Обновляет SystemBoundsInLandscape.Min операцией *= с QuadSizeScaleFactor
488 Обновляет SystemBoundsInLandscape.Max операцией *= с QuadSizeScaleFactor
491 Объявляет — const FVector MinIntValue = FVector(double(TNumericLimits<int32>::Min()));
492 Записывает в SystemBoundsInLandscape.Min значение SystemBoundsInLandscape.Min.ComponentMax(MinIntValue)
493 Записывает в SystemBoundsInLandscape.Max значение SystemBoundsInLandscape.Max.ComponentMax(MinIntValue)
495 Объявляет — const FVector MaxIntValue = FVector(double(TNumericLimits<int32>::Max()));
496 Записывает в SystemBoundsInLandscape.Min значение SystemBoundsInLandscape.Min.ComponentMin(MaxIntValue)
497 Записывает в SystemBoundsInLandscape.Max значение SystemBoundsInLandscape.Max.ComponentMin(MaxIntValue)
499 Объявляет — const FIntRect SystemRect = FIntRect( FIntPoint(FMath::FloorToInt(SystemBoundsInLandscape.Min.X), FMath::FloorToInt(SystemBoundsInLandscape.Min.Y)), FIntPoint(FMath::CeilToInt(SystemBoundsInLandscape.Max.X), FMath::CeilToInt(SystemBoundsInLandscape.Max.Y)));
504 Объявляет — const int32 MaxSystemWidth = FMath::Clamp<int32>(SystemRect.Max.X - SystemRect.Min.X, 0, MaxLandscapeRegionCount);
505 Объявляет — const int32 MaxSystemHeight = FMath::Clamp<int32>(SystemRect.Max.Y - SystemRect.Min.Y, 0, MaxLandscapeRegionCount);
507 Объявляет — const int64 MaxSystemRegionCount64 = int64(MaxSystemWidth) * int64(MaxSystemHeight);
508 Объявляет — const int32 MaxSystemRegionCount = int32(FMath::Min<int64>(int64(TNumericLimits<int32>::Max()), MaxSystemRegionCount64));
510 Объявляет — const int32 MaxRegionCount = FMath::Min(MaxSystemRegionCount, MaxLandscapeRegionCount);
512 Объявляет — FPCGLandscapeResource::FResourceKey Key;
513 Записывает в Key.Source значение InLandscape
514 Вызывает Key.CapturedRegions.Reserve(MaxRegionCount)
515 Записывает в Key.MinCaptureRegion значение FIntPoint(TNumericLimits<int32>::Max(), TNumericLimits<int32>::Max())
516 Записывает в Key.MaxCaptureRegion значение FIntPoint(TNumericLimits<int32>::Min(), TNumericLimits<int32>::Min())
518 Объявляет — auto AddRegion = [&](const FIntPoint& Region) { Key.CapturedRegions.Add(Region); Key.MinCaptureRegion = Key.MinCaptureRegion.ComponentMin(Region); Key.MaxCaptureRegion = Key.MaxCaptureRegion.ComponentMax(Region); };
525 Если (MaxSystemRegionCount > MaxLandscapeRegionCount)
527   Перебор — for (const auto& LandscapeComponent : LandscapeInfo->XYtoCollisionComponentMap)
529     Если (SystemRect.Contains(LandscapeComponent.Key))
531       Вызывает AddRegion(LandscapeComponent.Key)
535 Иначе
537   Цикл — for (int32 GridY = SystemRect.Min.Y; GridY < SystemRect.Max.Y; ++GridY)
539     Цикл — for (int32 GridX = SystemRect.Min.X; GridX < SystemRect.Max.X; ++GridX)
541       Объявляет — const FIntPoint CurrentRegion(GridX, GridY);
542       Если (LandscapeInfo->XYtoCollisionComponentMap.Contains(CurrentRegion))
544         Вызывает AddRegion(CurrentRegion)
550 Записывает в Resource значение MakeShared<FPCGLandscapeResource>(Key)
552 Ветка препроцессора — #if WITH_EDITOR
553   Вызывает NotifyProducerUploadedData(InBinding)
```

<a id="sym-563249"></a>

## UPCGLandscapeDataProvider::InitializeFromLandscapeCollision::__anon4543d74c0402

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 519 · function

```
UPCGLandscapeDataProvider::InitializeFromLandscapeCollision::__anon4543d74c0402(const FIntPoint& Region)
```

Лямбда AST · строки 519–523

```
518 Захват лямбды — [&]
520 Вызывает Key.CapturedRegions.Add(Region)
521 Записывает в Key.MinCaptureRegion значение Key.MinCaptureRegion.ComponentMin(Region)
522 Записывает в Key.MaxCaptureRegion значение Key.MaxCaptureRegion.ComponentMax(Region)
```

<a id="sym-563250"></a>

## UPCGLandscapeDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 557 · function

```
FComputeDataProviderRenderProxy * UPCGLandscapeDataProvider::GetRenderProxy()
```

AST · строки 557–568

```
559 Возвращает new FPCGLandscapeDataProviderProxy( Resource, BaseColorVirtualTexture, HeightVirtualTexture, NormalVirtualTexture, bBaseColorSRGB, BaseColorVirtualTextureUnpackType, NormalVirtualTextureMode, LandscapeGridSize)
```

<a id="sym-563251"></a>

## UPCGLandscapeDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 570 · function

```
void UPCGLandscapeDataProvider::Reset()
```

AST · строки 570–583

```
572 Записывает в BaseColorVirtualTexture значение nullptr
573 Записывает в HeightVirtualTexture значение nullptr
574 Записывает в NormalVirtualTexture значение nullptr
576 Вызывает Resource.Reset()
577 Записывает в bBaseColorSRGB значение false
578 Записывает в BaseColorVirtualTextureUnpackType значение PCGVirtualTextureCommon::EBaseColorUnpackType::None
579 Записывает в NormalVirtualTextureMode значение ERuntimeVirtualTextureMaterialType::Count
580 Записывает в LandscapeGridSize значение FVector2D(1.0f, 1.0f)
582 Вызывает Super::Reset()
```

<a id="sym-563252"></a>

## FPCGLandscapeDataProviderProxy::FPCGLandscapeDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 585 · function

```
FPCGLandscapeDataProviderProxy::FPCGLandscapeDataProviderProxy(TSharedPtr<const FPCGLandscapeResource> InResource,const URuntimeVirtualTexture * InBaseColorVirtualTexture,const URuntimeVirtualTexture * InHeightVirtualTexture,const URuntimeVirtualTexture * InNormalVirtualTexture,bool bInBaseColorSRGB,PCGVirtualTextureCommon::EBaseColorUnpackType InBaseColorVirtualTextureUnpackType,ERuntimeVirtualTextureMaterialType InNormalVirtualTextureMode,FVector2D InLandscapeGridSize)
```

AST · строки 585–603

```
594 Инициализирует — : Resource(InResource) , BaseColorVirtualTexture(InBaseColorVirtualTexture) , HeightVirtualTexture(InHeightVirtualTexture) , NormalVirtualTexture(InNormalVirtualTexture) , bBaseColorSRGB(bInBaseColorSRGB) , NormalVirtualTextureMode(InNormalVirtualTextureMode) , BaseColorVirtualTextureUnpackType(InBaseColorVirtualTextureUnpackType) , LandscapeGridSize(InLandscapeGridSize)
602 Пустое тело функции.
```

<a id="sym-563253"></a>

## FPCGLandscapeDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 605 · function

```
bool FPCGLandscapeDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 605–608

```
607 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-563254"></a>

## FPCGLandscapeDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 610 · function

```
void FPCGLandscapeDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 610–617

```
612 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
613 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
615   Вызывает SetShaderParameters(ParameterArray[InvocationIndex])
```

<a id="sym-563255"></a>

## FPCGLandscapeDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 619 · function

```
void FPCGLandscapeDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 619–676

```
621 Вызывает LLM_SCOPE_BYTAG(PCG)
623 Если (TStrongObjectPtr<const URuntimeVirtualTexture> BaseColorVT = BaseColorVirtualTexture.Pin())
625   Вызывает BaseColorVirtualLayer.Initialize(BaseColorVT.Get(), /*PageTableIndex=*/0, bBaseColorSRGB)
626   Вызывает BaseColorVirtualPage.Initialize(BaseColorVT.Get())
629 Если (TStrongObjectPtr<const URuntimeVirtualTexture> HeightVT = HeightVirtualTexture.Pin())
631   Вызывает HeightVirtualLayer.Initialize(HeightVT.Get(), /*PageTableIndex=*/0, /*bSRGB=*/false)
632   Вызывает HeightVirtualPage.Initialize(HeightVT.Get())
635 Если (TStrongObjectPtr<const URuntimeVirtualTexture> NormalVT = NormalVirtualTexture.Pin())
637   Объявляет — const URuntimeVirtualTexture* NormalVTPtr = NormalVT.Get();
639   Вызывает NormalVirtualPage.Initialize(NormalVTPtr)
641   Выбор ветви — switch (NormalVirtualTextureMode)
643     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
644       Вызывает NormalVirtualLayer0.Initialize(NormalVTPtr, /*PageTableIndex=*/0, /*bSRGB=*/false)
645       Вызывает NormalVirtualLayer1.Initialize(NormalVTPtr, /*PageTableIndex=*/1, /*bSRGB=*/false)
646       Записывает в NormalUnpackMode значение PCGVirtualTextureCommon::ENormalUnpackType::B5G6R5
647       Записывает в NormalPageTableLayers значение NormalVirtualPage.bSinglePhysicalSpace ? FUintVector2(0, 0) : FUintVector2(0, 1)
648       Выходит из ближайшего цикла или switch — break;
649     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
650       Вызывает NormalVirtualLayer0.Initialize(NormalVTPtr, /*PageTableIndex=*/0, /*bSRGB=*/false)
651       Вызывает NormalVirtualLayer1.Initialize(NormalVTPtr, /*PageTableIndex=*/1, /*bSRGB=*/false)
652       Записывает в NormalUnpackMode значение PCGVirtualTextureCommon::ENormalUnpackType::BC3BC3
653       Записывает в NormalPageTableLayers значение NormalVirtualPage.bSinglePhysicalSpace ? FUintVector2(0, 0) : FUintVector2(0, 1)
654       Выходит из ближайшего цикла или switch — break;
655     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
656     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
657       Вызывает NormalVirtualLayer0.Initialize(NormalVTPtr, /*PageTableIndex=*/1, /*bSRGB=*/false)
658       Вызывает NormalVirtualLayer1.Initialize(NormalVTPtr, /*PageTableIndex=*/2, /*bSRGB=*/false)
659       Записывает в NormalUnpackMode значение PCGVirtualTextureCommon::ENormalUnpackType::BC5BC1
660       Записывает в NormalPageTableLayers значение NormalVirtualPage.bSinglePhysicalSpace ? FUintVector2(0, 0) : FUintVector2(1, 2)
661       Выходит из ближайшего цикла или switch — break;
662     Ветка default
663       Вызывает NormalVirtualPage.Reset()
664       Вызывает NormalVirtualLayer0.Reset()
665       Вызывает NormalVirtualLayer1.Reset()
666       Записывает в NormalUnpackMode значение PCGVirtualTextureCommon::ENormalUnpackType::None
667       Записывает в NormalPageTableLayers значение FUintVector2(0, 0)
668       Выходит из ближайшего цикла или switch — break;
672 Если (Resource && Resource->LandscapeTexture)
674   Вызывает Resource->LandscapeTexture->InitResource(GraphBuilder.RHICmdList)
```

<a id="sym-563256"></a>

## FPCGLandscapeDataProviderProxy::SetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 678 · function

```
void FPCGLandscapeDataProviderProxy::SetShaderParameters(FParameters & OutShaderParameters)
```

AST · строки 678–720

```
680 Объявляет — FRHISamplerState* BilinearSamplerState = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI();
681 Объявляет — FRHISamplerState* PointClampedSampler = TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI();
683 Записывает в OutShaderParameters.BaseColorVirtualTextureSampler значение BilinearSamplerState
684 Записывает в OutShaderParameters.HeightVirtualTextureSampler значение BilinearSamplerState
685 Записывает в OutShaderParameters.NormalVirtualTexture0Sampler значение BilinearSamplerState
686 Записывает в OutShaderParameters.NormalVirtualTexture1Sampler значение BilinearSamplerState
687 Записывает в OutShaderParameters.CollisionHeightTextureSampler значение RHIPixelFormatHasCapabilities(EPixelFormat::PF_R32_FLOAT, EPixelFormatCapabilities::TextureFilterable) ? BilinearSamplerState : PointClampedSampler
689 Если (!SetBaseColorVirtualTextureParameters(OutShaderParameters))
691   Вызывает SetBaseColorVirtualTextureParameters_Default(OutShaderParameters)
694 Объявляет — const bool bSetHeightVT = SetHeightVirtualTextureParameters(OutShaderParameters);
696 Если (!bSetHeightVT)
698   Вызывает SetHeightVirtualTextureParameters_Default(OutShaderParameters)
701 Если (!SetNormalVirtualTextureParameters(OutShaderParameters))
703   Вызывает SetNormalVirtualTextureParameters_Default(OutShaderParameters)
706 Объявляет — const bool bSetCollisionHeightTexture = SetCollisionHeightTextureParameters(OutShaderParameters);
708 Если (!bSetCollisionHeightTexture)
710   Вызывает SetCollisionHeightTextureParameters_Defaults(OutShaderParameters)
713 Если (!bSetHeightVT && !bSetCollisionHeightTexture)
716   Вызывает UE_LOGF(LogPCG, Verbose, "PCGLandscapeDataInterface: No height texture initialized. If you are trying to use a virtual texture, make sure the RVT volumes are created. This may also occur when generating in areas where the landscape is not loaded.")
719 Записывает в OutShaderParameters.LandscapeGridSize значение (FVector2f)LandscapeGridSize
```

<a id="sym-563257"></a>

## FPCGLandscapeDataProviderProxy::SetBaseColorVirtualTextureParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 722 · function

```
bool FPCGLandscapeDataProviderProxy::SetBaseColorVirtualTextureParameters(FParameters & OutShaderParameters) const
```

AST · строки 722–750

```
724 Если (!BaseColorVirtualPage.IsValid() || !BaseColorVirtualLayer.IsValid())
726   Возвращает false
729 Записывает в OutShaderParameters.BaseColorVirtualTexture значение BaseColorVirtualLayer.TextureSRV
730 Записывает в OutShaderParameters.BaseColorVirtualTexturePageTable значение BaseColorVirtualPage.PageTableRef
731 Записывает в OutShaderParameters.BaseColorVirtualTexturePageTableIndirection значение BaseColorVirtualPage.PageTableIndirectionRef
732 Записывает в OutShaderParameters.BaseColorVirtualTextureAdaptive значение BaseColorVirtualPage.bIsAdaptive
734 Объявляет — FLargeWorldRenderPosition BaseColorVirtualTextureOrigin(BaseColorVirtualPage.WorldToUVParameters[0]);
735 Записывает в OutShaderParameters.BaseColorVirtualTextureLWCTile значение BaseColorVirtualTextureOrigin.GetTile()
737 Записывает в OutShaderParameters.BaseColorVirtualTextureWorldToUVTransform значение FMatrix44f( BaseColorVirtualTextureOrigin.GetOffset(), FVector3f((FVector4f)BaseColorVirtualPage.WorldToUVParameters[1]), FVector3f((FVector4f)BaseColorVirtualPage.WorldToUVParameters[2]), FVector3f(0, 0, 0))
742 Записывает в OutShaderParameters.BaseColorVirtualTextureUnpackSRGB значение BaseColorVirtualTextureUnpackType == PCGVirtualTextureCommon::EBaseColorUnpackType::SRGBUnpack
743 Записывает в OutShaderParameters.BaseColorVirtualTextureUnpackYCoCg значение BaseColorVirtualTextureUnpackType == PCGVirtualTextureCommon::EBaseColorUnpackType::YCoCgUnpack
744 Записывает в OutShaderParameters.BaseColorVirtualTextureEnabled значение 1
745 Записывает в OutShaderParameters.BaseColorVirtualTexturePackedUniform0 значение BaseColorVirtualPage.PageTableUniforms[0]
746 Записывает в OutShaderParameters.BaseColorVirtualTexturePackedUniform1 значение BaseColorVirtualPage.PageTableUniforms[1]
747 Записывает в OutShaderParameters.BaseColorVirtualTextureUniforms значение BaseColorVirtualLayer.TextureUniforms
749 Возвращает true
```

<a id="sym-563258"></a>

## FPCGLandscapeDataProviderProxy::SetHeightVirtualTextureParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 752 · function

```
bool FPCGLandscapeDataProviderProxy::SetHeightVirtualTextureParameters(FParameters & OutShaderParameters) const
```

AST · строки 752–779

```
754 Если (!HeightVirtualPage.IsValid() || !HeightVirtualLayer.IsValid())
756   Возвращает false
759 Записывает в OutShaderParameters.HeightVirtualTexture значение HeightVirtualLayer.TextureSRV
760 Записывает в OutShaderParameters.HeightVirtualTexturePageTable значение HeightVirtualPage.PageTableRef
761 Записывает в OutShaderParameters.HeightVirtualTexturePageTableIndirection значение HeightVirtualPage.PageTableIndirectionRef
762 Записывает в OutShaderParameters.HeightVirtualTextureAdaptive значение HeightVirtualPage.bIsAdaptive
764 Объявляет — FLargeWorldRenderPosition HeightVirtualTextureOrigin(HeightVirtualPage.WorldToUVParameters[0]);
765 Записывает в OutShaderParameters.HeightVirtualTextureLWCTile значение HeightVirtualTextureOrigin.GetTile()
767 Записывает в OutShaderParameters.HeightVirtualTextureWorldToUVTransform значение FMatrix44f( HeightVirtualTextureOrigin.GetOffset(), FVector3f((FVector4f)HeightVirtualPage.WorldToUVParameters[1]), FVector3f((FVector4f)HeightVirtualPage.WorldToUVParameters[2]), FVector3f((FVector4f)HeightVirtualPage.WorldToUVParameters[3]))
773 Записывает в OutShaderParameters.HeightVirtualTextureEnabled значение 1
774 Записывает в OutShaderParameters.HeightVirtualTexturePackedUniform0 значение HeightVirtualPage.PageTableUniforms[0]
775 Записывает в OutShaderParameters.HeightVirtualTexturePackedUniform1 значение HeightVirtualPage.PageTableUniforms[1]
776 Записывает в OutShaderParameters.HeightVirtualTextureUniforms значение HeightVirtualLayer.TextureUniforms
778 Возвращает true
```

<a id="sym-563259"></a>

## FPCGLandscapeDataProviderProxy::SetNormalVirtualTextureParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 781 · function

```
bool FPCGLandscapeDataProviderProxy::SetNormalVirtualTextureParameters(FParameters & OutShaderParameters) const
```

AST · строки 781–811

```
783 Если (!NormalVirtualPage.IsValid() || !NormalVirtualLayer0.IsValid() || !NormalVirtualLayer1.IsValid())
785   Возвращает false
788 Записывает в OutShaderParameters.NormalVirtualTexture0 значение NormalVirtualLayer0.TextureSRV
789 Записывает в OutShaderParameters.NormalVirtualTexture1 значение NormalVirtualLayer1.TextureSRV
790 Записывает в OutShaderParameters.NormalVirtualTexturePageTable значение NormalVirtualPage.PageTableRef
791 Записывает в OutShaderParameters.NormalVirtualTexturePageTableIndirection значение NormalVirtualPage.PageTableIndirectionRef
792 Записывает в OutShaderParameters.NormalVirtualTextureAdaptive значение NormalVirtualPage.bIsAdaptive
794 Объявляет — FLargeWorldRenderPosition NormalVirtualTextureOrigin(NormalVirtualPage.WorldToUVParameters[0]);
795 Записывает в OutShaderParameters.NormalVirtualTextureLWCTile значение NormalVirtualTextureOrigin.GetTile()
797 Записывает в OutShaderParameters.NormalVirtualTextureWorldToUVTransform значение FMatrix44f( FPlane4f(NormalVirtualTextureOrigin.GetOffset()), FPlane4f((FVector4f)NormalVirtualPage.WorldToUVParameters[1]), FPlane4f((FVector4f)NormalVirtualPage.WorldToUVParameters[2]), FPlane4f(0.0f, 0.0f, 0.0f, 1.0f))
803 Записывает в OutShaderParameters.NormalVirtualTextureEnabled значение 1
804 Записывает в OutShaderParameters.NormalVirtualTextureUnpackMode значение (int32)NormalUnpackMode
805 Записывает в OutShaderParameters.NormalVirtualTexturePackedUniform0 значение NormalVirtualPage.PageTableUniforms[0]
806 Записывает в OutShaderParameters.NormalVirtualTexturePackedUniform1 значение NormalVirtualPage.PageTableUniforms[1]
807 Записывает в OutShaderParameters.NormalVirtualTextureUniforms0 значение NormalVirtualLayer0.TextureUniforms
808 Записывает в OutShaderParameters.NormalVirtualTextureUniforms1 значение NormalVirtualLayer1.TextureUniforms
809 Записывает в OutShaderParameters.NormalVirtualTexturePageTableLayers значение NormalPageTableLayers
810 Возвращает true
```

<a id="sym-563260"></a>

## FPCGLandscapeDataProviderProxy::SetCollisionHeightTextureParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 813 · function

```
bool FPCGLandscapeDataProviderProxy::SetCollisionHeightTextureParameters(FParameters & OutShaderParameters) const
```

AST · строки 813–833

```
815 Объявляет — FRHITexture* CollisionHeightTexture = (Resource && Resource->LandscapeTexture) ? Resource->LandscapeTexture->GetHeightTexture() : nullptr;
817 Если (!CollisionHeightTexture)
819   Возвращает false
822 Объявляет — const FIntPoint TextureDimensions(Resource->LandscapeTexture->GetDimensions());
824 Записывает в OutShaderParameters.CollisionHeightTextureLWCTile значение Resource->LandscapeLWCTile
825 Записывает в OutShaderParameters.CollisionHeightTextureWorldToUVTransform значение (FMatrix44f)Resource->WorldToActorTransform
826 Записывает в OutShaderParameters.CollisionHeightTextureUVToWorldTransform значение (FMatrix44f)Resource->ActorToWorldTransform
827 Записывает в OutShaderParameters.CollisionHeightTextureUVScaleBias значение (FVector4f)Resource->UVScaleBias
828 Записывает в OutShaderParameters.CollisionHeightTexture значение CollisionHeightTexture
829 Записывает в OutShaderParameters.CollisionHeightTextureEnabled значение 1
830 Записывает в OutShaderParameters.CollisionHeightTextureDimension значение TextureDimensions
832 Возвращает true
```

<a id="sym-563261"></a>

## FPCGLandscapeDataProviderProxy::SetBaseColorVirtualTextureParameters_Default

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 835 · function

```
void FPCGLandscapeDataProviderProxy::SetBaseColorVirtualTextureParameters_Default(FParameters & OutShaderParameters)
```

AST · строки 835–851

```
837 Объявляет — const FUintVector4 DummyUint4(ForceInitToZero);
839 Записывает в OutShaderParameters.BaseColorVirtualTexture значение GBlackTextureWithSRV->ShaderResourceViewRHI
840 Записывает в OutShaderParameters.BaseColorVirtualTexturePageTable значение GBlackUintTexture->TextureRHI
841 Записывает в OutShaderParameters.BaseColorVirtualTexturePageTableIndirection значение GBlackUintTexture->TextureRHI
842 Записывает в OutShaderParameters.BaseColorVirtualTextureAdaptive значение 0
843 Записывает в OutShaderParameters.BaseColorVirtualTextureLWCTile значение FVector3f::ZeroVector
844 Записывает в OutShaderParameters.BaseColorVirtualTextureWorldToUVTransform значение FMatrix44f::Identity
845 Записывает в OutShaderParameters.BaseColorVirtualTextureUnpackSRGB значение 0
846 Записывает в OutShaderParameters.BaseColorVirtualTextureUnpackYCoCg значение 0
847 Записывает в OutShaderParameters.BaseColorVirtualTextureEnabled значение 0
848 Записывает в OutShaderParameters.BaseColorVirtualTexturePackedUniform0 значение DummyUint4
849 Записывает в OutShaderParameters.BaseColorVirtualTexturePackedUniform1 значение DummyUint4
850 Записывает в OutShaderParameters.BaseColorVirtualTextureUniforms значение DummyUint4
```

<a id="sym-563262"></a>

## FPCGLandscapeDataProviderProxy::SetHeightVirtualTextureParameters_Default

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 853 · function

```
void FPCGLandscapeDataProviderProxy::SetHeightVirtualTextureParameters_Default(FParameters & OutShaderParameters)
```

AST · строки 853–867

```
855 Объявляет — const FUintVector4 DummyUint4(ForceInitToZero);
857 Записывает в OutShaderParameters.HeightVirtualTexture значение GBlackTextureWithSRV->ShaderResourceViewRHI
858 Записывает в OutShaderParameters.HeightVirtualTexturePageTable значение GBlackUintTexture->TextureRHI
859 Записывает в OutShaderParameters.HeightVirtualTexturePageTableIndirection значение GBlackUintTexture->TextureRHI
860 Записывает в OutShaderParameters.HeightVirtualTextureAdaptive значение 0
861 Записывает в OutShaderParameters.HeightVirtualTextureLWCTile значение FVector3f::ZeroVector
862 Записывает в OutShaderParameters.HeightVirtualTextureWorldToUVTransform значение FMatrix44f::Identity
863 Записывает в OutShaderParameters.HeightVirtualTextureEnabled значение 0
864 Записывает в OutShaderParameters.HeightVirtualTexturePackedUniform0 значение DummyUint4
865 Записывает в OutShaderParameters.HeightVirtualTexturePackedUniform1 значение DummyUint4
866 Записывает в OutShaderParameters.HeightVirtualTextureUniforms значение DummyUint4
```

<a id="sym-563263"></a>

## FPCGLandscapeDataProviderProxy::SetNormalVirtualTextureParameters_Default

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 869 · function

```
void FPCGLandscapeDataProviderProxy::SetNormalVirtualTextureParameters_Default(FParameters & OutShaderParameters)
```

AST · строки 869–887

```
871 Объявляет — const FUintVector4 DummyUint4(ForceInitToZero);
873 Записывает в OutShaderParameters.NormalVirtualTexture0 значение GBlackTextureWithSRV->ShaderResourceViewRHI
874 Записывает в OutShaderParameters.NormalVirtualTexture1 значение GBlackTextureWithSRV->ShaderResourceViewRHI
875 Записывает в OutShaderParameters.NormalVirtualTexturePageTable значение GBlackUintTexture->TextureRHI
876 Записывает в OutShaderParameters.NormalVirtualTexturePageTableIndirection значение GBlackUintTexture->TextureRHI
877 Записывает в OutShaderParameters.NormalVirtualTextureAdaptive значение 0
878 Записывает в OutShaderParameters.NormalVirtualTexturePageTableLayers значение FUintVector2(0, 0)
879 Записывает в OutShaderParameters.NormalVirtualTextureLWCTile значение FVector3f::ZeroVector
880 Записывает в OutShaderParameters.NormalVirtualTextureWorldToUVTransform значение FMatrix44f::Identity
881 Записывает в OutShaderParameters.NormalVirtualTextureEnabled значение 0
882 Записывает в OutShaderParameters.NormalVirtualTextureUnpackMode значение (int32)PCGVirtualTextureCommon::ENormalUnpackType::None
883 Записывает в OutShaderParameters.NormalVirtualTexturePackedUniform0 значение DummyUint4
884 Записывает в OutShaderParameters.NormalVirtualTexturePackedUniform1 значение DummyUint4
885 Записывает в OutShaderParameters.NormalVirtualTextureUniforms0 значение DummyUint4
886 Записывает в OutShaderParameters.NormalVirtualTextureUniforms1 значение DummyUint4
```

<a id="sym-563264"></a>

## FPCGLandscapeDataProviderProxy::SetCollisionHeightTextureParameters_Defaults

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.cpp, строка 889 · function

```
void FPCGLandscapeDataProviderProxy::SetCollisionHeightTextureParameters_Defaults(FParameters & OutShaderParameters)
```

AST · строки 889–899

```
891 Объявляет — const FVector4f DummyVector4 = FVector4f::Zero();
893 Записывает в OutShaderParameters.CollisionHeightTexture значение GBlackTexture->TextureRHI
894 Записывает в OutShaderParameters.CollisionHeightTextureLWCTile значение FVector3f::ZeroVector
895 Записывает в OutShaderParameters.CollisionHeightTextureWorldToUVTransform значение FMatrix44f::Identity
896 Записывает в OutShaderParameters.CollisionHeightTextureUVToWorldTransform значение FMatrix44f::Identity
897 Записывает в OutShaderParameters.CollisionHeightTextureUVScaleBias значение DummyVector4
898 Записывает в OutShaderParameters.CollisionHeightTextureEnabled значение 0
```

<a id="sym-563265"></a>

## FPCGLandscapeResource::FPCGLandscapeResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 29 · prototype

```
FPCGLandscapeResource::FPCGLandscapeResource()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-563266"></a>

## FPCGLandscapeResource::FPCGLandscapeResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 30 · prototype

```
FPCGLandscapeResource::FPCGLandscapeResource(const FResourceKey & InKey)
```

[Разбор связанной реализации](symbols-0564.md#sym-563234)

<a id="sym-563267"></a>

## FPCGLandscapeResource::~FPCGLandscapeResource

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 31 · prototype

```
FPCGLandscapeResource::~FPCGLandscapeResource()
```

[Разбор связанной реализации](symbols-0564.md#sym-563235)

<a id="sym-563268"></a>

## UPCGLandscapeDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 52 · function

```
TCHAR const * UPCGLandscapeDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGLandscape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает TEXT("PCGLandscape")
```

<a id="sym-563269"></a>

## UPCGLandscapeDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 53 · prototype

```
void UPCGLandscapeDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563238)

<a id="sym-563270"></a>

## UPCGLandscapeDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 54 · prototype

```
void UPCGLandscapeDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563271"></a>

## UPCGLandscapeDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 55 · prototype

```
TCHAR const * UPCGLandscapeDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563240)

<a id="sym-563272"></a>

## UPCGLandscapeDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 56 · prototype

```
void UPCGLandscapeDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563241)

<a id="sym-563273"></a>

## UPCGLandscapeDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 57 · prototype

```
void UPCGLandscapeDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563242)

<a id="sym-563274"></a>

## UPCGLandscapeDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 58 · prototype

```
UComputeDataProvider * UPCGLandscapeDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563243)

<a id="sym-563275"></a>

## UPCGLandscapeDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 73 · prototype

```
void UPCGLandscapeDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563244)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563276"></a>

## UPCGLandscapeDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 74 · prototype

```
FComputeDataProviderRenderProxy * UPCGLandscapeDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563250)

<a id="sym-563277"></a>

## UPCGLandscapeDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 75 · prototype

```
void UPCGLandscapeDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563251)

<a id="sym-563278"></a>

## UPCGLandscapeDataProvider::InitFromLandscape

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 79 · prototype

```
void UPCGLandscapeDataProvider::InitFromLandscape(UPCGDataBinding * InBinding,ALandscape * InLandscape,const FBox & Bounds,bool bAllowSampleVirtualTexture,bool bAllowSampleVirtualTextureNormal)
```

[Разбор связанной реализации](symbols-0564.md#sym-563246)

<a id="sym-563279"></a>

## UPCGLandscapeDataProvider::InitializeRuntimeVirtualTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 80 · prototype

```
void UPCGLandscapeDataProvider::InitializeRuntimeVirtualTextures(ALandscape * InLandscape,bool bAllowSampleVirtualTextureNormal)
```

[Разбор связанной реализации](symbols-0564.md#sym-563247)

<a id="sym-563280"></a>

## UPCGLandscapeDataProvider::InitializeFromLandscapeCollision

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 81 · prototype

```
void UPCGLandscapeDataProvider::InitializeFromLandscapeCollision(UPCGDataBinding * InBinding,ALandscape * InLandscape,const FBox & Bounds)
```

[Разбор связанной реализации](symbols-0564.md#sym-563248)

<a id="sym-563281"></a>

## FPCGLandscapeDataProviderProxy::FPCGLandscapeDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 103 · prototype

```
FPCGLandscapeDataProviderProxy::FPCGLandscapeDataProviderProxy(TSharedPtr<const FPCGLandscapeResource> InResource,const URuntimeVirtualTexture * InBaseColorVirtualTexture,const URuntimeVirtualTexture * InHeightVirtualTexture,const URuntimeVirtualTexture * InNormalVirtualTexture,bool bBaseColorSRGB,PCGVirtualTextureCommon::EBaseColorUnpackType BaseColorVirtualTextureUnpackType,ERuntimeVirtualTextureMaterialType NormalVirtualTextureMode,FVector2D InWorldGridSize)
```

[Разбор связанной реализации](symbols-0564.md#sym-563252)

<a id="sym-563282"></a>

## FPCGLandscapeDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 113 · prototype

```
bool FPCGLandscapeDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563253)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563283"></a>

## FPCGLandscapeDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 114 · prototype

```
void FPCGLandscapeDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563254)

<a id="sym-563284"></a>

## FPCGLandscapeDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 115 · prototype

```
void FPCGLandscapeDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563255)

<a id="sym-563285"></a>

## FPCGLandscapeDataProviderProxy::SetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 122 · prototype

```
void FPCGLandscapeDataProviderProxy::SetShaderParameters(FParameters & OutShaderParameters)
```

[Разбор связанной реализации](symbols-0564.md#sym-563256)

Комментарий исходника

```
Sets all shader parameters.
```

<a id="sym-563286"></a>

## FPCGLandscapeDataProviderProxy::SetBaseColorVirtualTextureParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 125 · prototype

```
bool FPCGLandscapeDataProviderProxy::SetBaseColorVirtualTextureParameters(FParameters & OutShaderParameters) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563257)

Комментарий исходника

```
Set shader parameters for each texture.
```

<a id="sym-563287"></a>

## FPCGLandscapeDataProviderProxy::SetHeightVirtualTextureParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 126 · prototype

```
bool FPCGLandscapeDataProviderProxy::SetHeightVirtualTextureParameters(FParameters & OutShaderParameters) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563258)

<a id="sym-563288"></a>

## FPCGLandscapeDataProviderProxy::SetNormalVirtualTextureParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 127 · prototype

```
bool FPCGLandscapeDataProviderProxy::SetNormalVirtualTextureParameters(FParameters & OutShaderParameters) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563259)

<a id="sym-563289"></a>

## FPCGLandscapeDataProviderProxy::SetCollisionHeightTextureParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 128 · prototype

```
bool FPCGLandscapeDataProviderProxy::SetCollisionHeightTextureParameters(FParameters & OutShaderParameters) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563260)

<a id="sym-563290"></a>

## FPCGLandscapeDataProviderProxy::SetBaseColorVirtualTextureParameters_Default

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 131 · prototype

```
void FPCGLandscapeDataProviderProxy::SetBaseColorVirtualTextureParameters_Default(FParameters & OutShaderParameters)
```

[Разбор связанной реализации](symbols-0564.md#sym-563261)

Комментарий исходника

```
Set default values for shader parameters. Fallback in case the textures were invalid.
```

<a id="sym-563291"></a>

## FPCGLandscapeDataProviderProxy::SetHeightVirtualTextureParameters_Default

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 132 · prototype

```
void FPCGLandscapeDataProviderProxy::SetHeightVirtualTextureParameters_Default(FParameters & OutShaderParameters)
```

[Разбор связанной реализации](symbols-0564.md#sym-563262)

<a id="sym-563292"></a>

## FPCGLandscapeDataProviderProxy::SetNormalVirtualTextureParameters_Default

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 133 · prototype

```
void FPCGLandscapeDataProviderProxy::SetNormalVirtualTextureParameters_Default(FParameters & OutShaderParameters)
```

[Разбор связанной реализации](symbols-0564.md#sym-563263)

<a id="sym-563293"></a>

## FPCGLandscapeDataProviderProxy::SetCollisionHeightTextureParameters_Defaults

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGLandscapeDataInterface.h, строка 134 · prototype

```
void FPCGLandscapeDataProviderProxy::SetCollisionHeightTextureParameters_Defaults(FParameters & OutShaderParameters)
```

[Разбор связанной реализации](symbols-0564.md#sym-563264)

<a id="sym-563294"></a>

## UPCGPostRayTraceDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 21 · function

```
void UPCGPostRayTraceDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 21–30

```
23 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("PostRayTrace_GetTexCoordsAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
27 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("PostRayTrace_GetNormalsAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
```

<a id="sym-563295"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 33 · function

```
FPCGPostRayTraceDataInterfaceParameters, SHADER_PARAMETER(int32,TexCoordsAttributeId)
```

Границы Ctags · строки 33–40

```
39 Вызывает InOutBuilder.AddNestedStruct<FPCGPostRayTraceDataInterfaceParameters>(UID)
```

<a id="sym-563296"></a>

## UPCGPostRayTraceDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 42 · function

```
void UPCGPostRayTraceDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 42–63

```
44 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
49 Обновляет OutHLSL операцией += с FString::Format(TEXT( "int {DataInterfaceName}_TexCoordsAttributeId;\n" "int {DataInterfaceName}_NormalsAttributeId;\n" "\n" "int PostRayTrace_GetTexCoordsAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_TexCoordsAttributeId;\n" "}\n" "\n" "int PostRayTrace_GetNormalsAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NormalsAttributeId;\n" "}\n" ), TemplateArgs)
```

<a id="sym-563297"></a>

## UPCGPostRayTraceDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 65 · function

```
UComputeDataProvider * UPCGPostRayTraceDataInterface::CreateDataProvider() const
```

AST · строки 65–68

```
67 Возвращает NewObject<UPCGPostRayTraceDataProvider>()
```

<a id="sym-563298"></a>

## UPCGPostRayTraceDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 70 · function

```
FComputeDataProviderRenderProxy * UPCGPostRayTraceDataProvider::GetRenderProxy()
```

AST · строки 70–79

```
72 Объявляет — FPCGPostRayTraceProviderProxy::FData ProxyData = { .TexCoordsAttributeId = TexCoordsAttributeId, .NormalsAttributeId = NormalsAttributeId };
78 Возвращает new FPCGPostRayTraceProviderProxy(ProxyData)
```

<a id="sym-563299"></a>

## UPCGPostRayTraceDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 81 · function

```
void UPCGPostRayTraceDataProvider::Reset()
```

AST · строки 81–87

```
83 Записывает в TexCoordsAttributeId значение INDEX_NONE
84 Записывает в NormalsAttributeId значение INDEX_NONE
86 Вызывает Super::Reset()
```

<a id="sym-563300"></a>

## UPCGPostRayTraceDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 89 · function

```
bool UPCGPostRayTraceDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 89–104

```
91 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGPostRayTraceDataInterface::PrepareForExecute_GameThread)
92 Вызывает check(InBinding)
94 Если (!Super::PrepareForExecute_GameThread(InBinding))
96   Возвращает false
99 Объявляет — const UPCGWorldRaycastElementSettings* Settings = CastChecked<UPCGWorldRaycastElementSettings>(GetProducerKernel()->GetSettings());
100 Записывает в TexCoordsAttributeId значение Settings->bGetTextureCoordinates ? InBinding->GetAttributeId(PCGWorldQueryConstants::UVCoordAttribute, EPCGKernelAttributeType::Float2) : INDEX_NONE
101 Записывает в NormalsAttributeId значение Settings->bGetNormals ? InBinding->GetAttributeId(PCGWorldQueryConstants::ImpactNormalAttribute, EPCGKernelAttributeType::Float3) : INDEX_NONE
103 Возвращает true
```

<a id="sym-563301"></a>

## FPCGPostRayTraceProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 106 · function

```
bool FPCGPostRayTraceProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 106–109

```
108 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-563302"></a>

## FPCGPostRayTraceProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.cpp, строка 111 · function

```
void FPCGPostRayTraceProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 111–121

```
113 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
115 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
117   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
118   Записывает в Parameters.TexCoordsAttributeId значение Data.TexCoordsAttributeId
119   Записывает в Parameters.NormalsAttributeId значение Data.NormalsAttributeId
```

<a id="sym-563303"></a>

## UPCGPostRayTraceDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 19 · function

```
TCHAR const * UPCGPostRayTraceDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGPostRayTrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("PCGPostRayTrace")
```

<a id="sym-563304"></a>

## UPCGPostRayTraceDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 20 · prototype

```
void UPCGPostRayTraceDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563294)

<a id="sym-563305"></a>

## UPCGPostRayTraceDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 21 · prototype

```
void UPCGPostRayTraceDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563306"></a>

## UPCGPostRayTraceDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 22 · prototype

```
void UPCGPostRayTraceDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563296)

<a id="sym-563307"></a>

## UPCGPostRayTraceDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 23 · prototype

```
UComputeDataProvider * UPCGPostRayTraceDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563297)

<a id="sym-563308"></a>

## UPCGPostRayTraceDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 34 · prototype

```
FComputeDataProviderRenderProxy * UPCGPostRayTraceDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563298)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563309"></a>

## UPCGPostRayTraceDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 38 · prototype

```
void UPCGPostRayTraceDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563299)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-563310"></a>

## UPCGPostRayTraceDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 39 · prototype

```
bool UPCGPostRayTraceDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563300)

<a id="sym-563311"></a>

## FPCGPostRayTraceProviderProxy::FPCGPostRayTraceProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 56 · function

```
FPCGPostRayTraceProviderProxy::FPCGPostRayTraceProviderProxy(const FData & InData)
```

AST · строки 56–58

```
57 Инициализирует — : Data(InData)
58 Пустое тело функции.
```

<a id="sym-563312"></a>

## FPCGPostRayTraceProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 61 · prototype

```
bool FPCGPostRayTraceProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563301)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563313"></a>

## FPCGPostRayTraceProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGPostRayTraceDataInterface.h, строка 62 · prototype

```
void FPCGPostRayTraceProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563302)

<a id="sym-563314"></a>

## PCGRawBufferDataInterface::ComputePackedSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 23 · function

```
uint64 PCGRawBufferDataInterface::ComputePackedSizeBytes(const FPCGDataDesc & InDataDesc)
```

AST · строки 23–26

```
25 Возвращает InDataDesc.GetElementCount().X * sizeof(uint32)
```

<a id="sym-563315"></a>

## PCGRawBufferDataInterface::ComputePackedSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 29 · function

```
uint64 PCGRawBufferDataInterface::ComputePackedSizeBytes(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc)
```

AST · строки 29–44

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGRawBufferPacking::ComputePackedSizeBytes)
33 Объявляет — uint64 TotalDataSizeBytes = 0;
35 Если (InDataCollectionDesc)
37   Перебор — for (const FPCGDataDesc& DataDesc : InDataCollectionDesc->GetDataDescriptions())
39     Обновляет TotalDataSizeBytes операцией += с ComputePackedSizeBytes(DataDesc)
43 Возвращает TotalDataSizeBytes
```

<a id="sym-563316"></a>

## PCGRawBufferDataInterface::AddCommonFunctions

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 47 · function

```
void PCGRawBufferDataInterface::AddCommonFunctions(TArray<FShaderFunctionDefinition> & OutFunctions)
```

AST · строки 47–52

```
49 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumElements")) .AddReturnType(EShaderFundamentalType::Uint)
```

<a id="sym-563317"></a>

## UPCGRawBufferDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 55 · function

```
void UPCGRawBufferDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 55–70

```
57 Ветка препроцессора — #if WITH_EDITOR
58   Вызывает PCGRawBufferDataInterface::AddCommonFunctions(OutFunctions)
60   Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(PCGComputeHelpers::GetSRVFunction(TEXT("Load"))) .AddParam(EShaderFundamentalType::Uint) // InElementIndex .AddReturnType(EShaderFundamentalType::Uint)
65   Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(PCGComputeHelpers::GetSRVFunction(TEXT("Load4"))) .AddParam(EShaderFundamentalType::Uint) // InFirstElementIndex .AddReturnType(EShaderFundamentalType::Uint, 4)
```

<a id="sym-563318"></a>

## UPCGRawBufferDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 72 · function

```
void UPCGRawBufferDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 72–109

```
74 Ветка препроцессора — #if WITH_EDITOR
75   Вызывает PCGRawBufferDataInterface::AddCommonFunctions(OutFunctions)
77   Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(PCGComputeHelpers::GetUAVFunction(TEXT("Load"))) .AddParam(EShaderFundamentalType::Uint) // InElementIndex .AddReturnType(EShaderFundamentalType::Uint)
82   Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(PCGComputeHelpers::GetUAVFunction(TEXT("Load4"))) .AddParam(EShaderFundamentalType::Uint) // InFirstElementIndex .AddReturnType(EShaderFundamentalType::Uint, 4)
87   Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(PCGComputeHelpers::GetUAVFunction(TEXT("Store"))) .AddParam(EShaderFundamentalType::Uint) // InElementIndex .AddParam(EShaderFundamentalType::Uint)
92   Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(PCGComputeHelpers::GetUAVFunction(TEXT("Store4"))) .AddParam(EShaderFundamentalType::Uint) // InFirstElementIndex .AddParam(EShaderFundamentalType::Uint, 4)
97   Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(PCGComputeHelpers::GetUAVFunction(TEXT("AtomicAdd"))) .AddParam(EShaderFundamentalType::Uint) // InElementIndex .AddParam(EShaderFundamentalType::Uint) // InValueToAdd .AddReturnType(EShaderFundamentalType::Uint)
103   Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(PCGComputeHelpers::GetUAVFunction(TEXT("AtomicMax"))) .AddParam(EShaderFundamentalType::Uint) // InElementIndex .AddParam(EShaderFundamentalType::Uint) // InValueToMax .AddReturnType(EShaderFundamentalType::Uint)
```

<a id="sym-563319"></a>

## SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 112 · function

```
FPCGRawBufferDataInterfaceParameters, SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer,DataSRV)
```

Границы Ctags · строки 112–120

```
119 Вызывает InOutBuilder.AddNestedStruct<FPCGRawBufferDataInterfaceParameters>(UID)
```

<a id="sym-563320"></a>

## UPCGRawBufferDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 122 · function

```
TCHAR const * UPCGRawBufferDataInterface::GetShaderVirtualPath() const
```

AST · строки 122–125

```
124 Возвращает PCGRawBufferDataInterface::TemplateFilePath
```

<a id="sym-563321"></a>

## UPCGRawBufferDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 127 · function

```
void UPCGRawBufferDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 127–130

```
129 Вызывает GetShaderFileHash(PCGRawBufferDataInterface::TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-563322"></a>

## UPCGRawBufferDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 132 · function

```
void UPCGRawBufferDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 132–150

```
134 Ветка препроцессора — #if WITH_EDITOR
135   Объявляет — FString TemplateFile;
136   Если (!ensure(LoadShaderSourceFile(PCGRawBufferDataInterface::TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)))
138     Завершает вызов без значения
142   Объявляет — const FString ExpandedTemplate = PCGComputeHelpers::ExpandShaderTemplateForSRVUAV(TemplateFile);
144   Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
148   Обновляет OutHLSL операцией += с FString::Format(*ExpandedTemplate, TemplateArgs)
```

<a id="sym-563323"></a>

## UPCGRawBufferDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 152 · function

```
UComputeDataProvider * UPCGRawBufferDataInterface::CreateDataProvider() const
```

AST · строки 152–155

```
154 Возвращает NewObject<UPCGRawBufferDataProvider>()
```

<a id="sym-563324"></a>

## UPCGRawBufferDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 157 · function

```
void UPCGRawBufferDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 157–163

```
159 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
161 Объявляет — const UPCGRawBufferDataInterface* DataInterface = CastChecked<UPCGRawBufferDataInterface>(InDataInterface);
162 Записывает в bZeroInitialize значение DataInterface->GetRequiresZeroInitialization()
```

<a id="sym-563325"></a>

## UPCGRawBufferDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 165 · function

```
bool UPCGRawBufferDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 165–199

```
167 Если (!Super::PrepareForExecute_GameThread(InBinding))
169   Возвращает false
172 Если (const TSharedPtr<const FPCGDataCollectionDesc> ProducerPinDesc = InBinding->GetCachedKernelPinDataDesc(GetGraphBindingIndex()); ensure(ProducerPinDesc))
174   Объявляет — const uint64 PackedSizeBytes = PCGRawBufferDataInterface::ComputePackedSizeBytes(ProducerPinDesc);
176   Если (!PCGComputeHelpers::IsBufferSizeTooLarge(PackedSizeBytes))
178     Записывает в SizeBytes значение static_cast<uint32>(PackedSizeBytes)
182 Если (IsProducedByCPU())
184   Вызывает check(!GetDownstreamInputPinLabelAliases().IsEmpty())
186   Объявляет — const TArray<FPCGTaggedData> TaggedDatas = InBinding->GetInputDataCollection().GetInputsByPin(GetDownstreamInputPinLabelAliases()[0]);
188   Если (!TaggedDatas.IsEmpty())
190     Вызывает ensureMsgf(TaggedDatas.Num() == 1, TEXT("UPCGRawBufferDataProvider: Multi-data is not currently supported (received %d data items)."), TaggedDatas.Num())
192     Записывает в DataToUpload значение Cast<UPCGRawBufferData>(TaggedDatas[0].Data)
196 Записывает в ReadbackState значение MakeShared<FReadbackState>()
198 Возвращает true
```

<a id="sym-563326"></a>

## UPCGRawBufferDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 201 · function

```
FComputeDataProviderRenderProxy * UPCGRawBufferDataProvider::GetRenderProxy()
```

AST · строки 201–267

```
203 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGRawBufferDataProvider::GetRenderProxy)
205 Объявляет — TWeakObjectPtr<UPCGRawBufferDataProvider> ThisWeak = MakeWeakObjectPtr(this);
207 Объявляет — FPCGRawBufferDataProviderProxy::FParams Params = { .SizeBytes = SizeBytes, .bZeroInitialize = bZeroInitialize, .DataToUpload = DataToUpload, .ExportMode = GetExportMode(), .OutputPinLabel = GetOutputPinLabel(), .OutputPinLabelAlias = GetOutputPinLabelAlias(), .DataProviderWeakPtr = ThisWeak, };
218 Вызывает ensure(ReadbackState)
220 Объявляет — TSharedPtr<const FPCGDataCollectionDesc> PinDesc = GetPinDescription();
221 Вызывает ensure(PinDesc)
223 Записывает в Params.AsyncReadbackCallback_RenderThread значение [ReadbackState=ReadbackState, DataProviderWeakPtr=ThisWeak, GenerationCount=GetGenerationCounter(), ExportMode=GetExportMode(), OutputPinLabel=GetOutputPinLabel(), OutputPinLabelAlias = GetOutputPinLabelAlias(), BindingWeakPtr=TWeakObjectPtr<UPCGDataBinding>(GetDataBinding()), PinDesc](const void* InData, int InNumBytes) { if (!InData || !ReadbackState || !PinDesc || PinDesc->GetDataDescriptions().IsEmpty()) { return; } LLM_SCOPE_BYTAG(PCG); ReadbackState->Data.Append(static_cast<const uint32*>(InData), InNumBytes / sizeof(uint32)); ExecuteOnGameThread(UE_SOURCE_LOCATION, [ReadbackState, DataProviderWeakPtr, GenerationCount, ExportMode, OutputPinLabel, OutputPinLabelAlias, BindingWeakPtr, PinDesc]() { LLM_SCOPE_BYTAG(PCG); UPCGDataBinding* Binding = BindingWeakPtr.Get(); if (!Binding) { return; } UPCGRawBufferDataProvider* DataProvider = DataProviderWeakPtr.Get(); if (!DataProvider) { UE_LOGF(LogPCG, Error, "Could not resolve UPCGRawBufferDataProvider pointer to pass back buffer handle."); return; } if (DataProvider->GetGenerationCounter() != GenerationCount) { // Data provider was returned to the pool, possibly due to cancellation. Nothing to do here. return; } UPCGRawBufferData* RawBufferData = NewObject<UPCGRawBufferData>(); RawBufferData->SetData(MoveTemp(ReadbackState->Data)); Binding->ReceiveDataFromGPU_GameThread(RawBufferData, DataProvider->GetProducerSettings(), ExportMode, OutputPinLabel, OutputPinLabelAlias, PinDesc->GetDataDescriptions()[0]); DataProvider->OnDataExported_GameThread().Broadcast(); }); }
266 Возвращает new FPCGRawBufferDataProviderProxy(Params)
```

<a id="sym-563327"></a>

## UPCGRawBufferDataProvider::GetRenderProxy::__anon622ae5e50102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 224 · function

```
UPCGRawBufferDataProvider::GetRenderProxy::__anon622ae5e50102(const void* InData, int InNumBytes)
```

Лямбда AST · строки 224–264

```
223 Захват лямбды — [ReadbackState=ReadbackState, DataProviderWeakPtr=ThisWeak, GenerationCount=GetGenerationCounter(), ExportMode=GetExportMode(), OutputPinLabel=GetOutputPinLabel(), OutputPinLabelAlias = GetOutputPinLabelAlias(), BindingWeakPtr=TWeakObjectPtr<UPCGDataBinding>(GetDataBinding()), PinDesc]
225 Если (!InData || !ReadbackState || !PinDesc || PinDesc->GetDataDescriptions().IsEmpty())
227   Завершает вызов без значения
230 Вызывает LLM_SCOPE_BYTAG(PCG)
232 Вызывает ReadbackState->Data.Append(static_cast<const uint32*>(InData), InNumBytes / sizeof(uint32))
234 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ReadbackState, DataProviderWeakPtr, GenerationCount, ExportMode, OutputPinLabel, OutputPinLabelAlias, BindingWeakPtr, PinDesc]() { LLM_SCOPE_BYTAG(PCG); UPCGDataBinding* Binding = BindingWeakPtr.Get(); if (!Binding) { return; } UPCGRawBufferDataProvider* DataProvider = DataProviderWeakPtr.Get(); if (!DataProvider) { UE_LOGF(LogPCG, Error, "Could not resolve UPCGRawBufferDataProvider pointer to pass back buffer handle."); return; } if (DataProvider->GetGenerationCounter() != GenerationCount) { // Data provider was returned to the pool, possibly due to cancellation. Nothing to do here. return; } UPCGRawBufferData* RawBufferData = NewObject<UPCGRawBufferData>(); RawBufferData->SetData(MoveTemp(ReadbackState->Data)); Binding->ReceiveDataFromGPU_GameThread(RawBufferData, DataProvider->GetProducerSettings(), ExportMode, OutputPinLabel, OutputPinLabelAlias, PinDesc->GetDataDescriptions()[0]); DataProvider->OnDataExported_GameThread().Broadcast(); })
```

<a id="sym-563328"></a>

## UPCGRawBufferDataProvider::GetRenderProxy::__anon622ae5e50102::__anon622ae5e50202

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 235 · function

```
UPCGRawBufferDataProvider::GetRenderProxy::__anon622ae5e50102::__anon622ae5e50202()
```

Лямбда AST · строки 235–263

```
234 Захват лямбды — [ReadbackState, DataProviderWeakPtr, GenerationCount, ExportMode, OutputPinLabel, OutputPinLabelAlias, BindingWeakPtr, PinDesc]
236 Вызывает LLM_SCOPE_BYTAG(PCG)
238 Объявляет — UPCGDataBinding* Binding = BindingWeakPtr.Get();
239 Если (!Binding)
241   Завершает вызов без значения
244 Объявляет — UPCGRawBufferDataProvider* DataProvider = DataProviderWeakPtr.Get();
245 Если (!DataProvider)
247   Вызывает UE_LOGF(LogPCG, Error, "Could not resolve UPCGRawBufferDataProvider pointer to pass back buffer handle.")
248   Завершает вызов без значения
251 Если (DataProvider->GetGenerationCounter() != GenerationCount)
254   Завершает вызов без значения
257 Объявляет — UPCGRawBufferData* RawBufferData = NewObject<UPCGRawBufferData>();
258 Вызывает RawBufferData->SetData(MoveTemp(ReadbackState->Data))
260 Вызывает Binding->ReceiveDataFromGPU_GameThread(RawBufferData, DataProvider->GetProducerSettings(), ExportMode, OutputPinLabel, OutputPinLabelAlias, PinDesc->GetDataDescriptions()[0])
262 Вызывает DataProvider->OnDataExported_GameThread().Broadcast()
```

<a id="sym-563329"></a>

## UPCGRawBufferDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 269 · function

```
void UPCGRawBufferDataProvider::Reset()
```

AST · строки 269–277

```
271 Вызывает Super::Reset()
273 Записывает в SizeBytes значение INDEX_NONE
274 Записывает в bZeroInitialize значение false
275 Записывает в DataToUpload значение nullptr
276 Вызывает ReadbackState.Reset()
```

<a id="sym-563330"></a>

## FPCGRawBufferDataProviderProxy::FPCGRawBufferDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 279 · function

```
FPCGRawBufferDataProviderProxy::FPCGRawBufferDataProviderProxy(const FParams & InParams)
```

AST · строки 279–294

```
280 Инициализирует — : bZeroInitialize(InParams.bZeroInitialize) , ExportMode(InParams.ExportMode) , OutputPinLabel(InParams.OutputPinLabel) , OutputPinLabelAlias(InParams.OutputPinLabelAlias) , DataProviderWeakPtr(InParams.DataProviderWeakPtr) , AsyncReadbackCallback_RenderThread(InParams.AsyncReadbackCallback_RenderThread)
288 Записывает в SizeBytes значение FMath::Max(4, InParams.SizeBytes)
290 Если (InParams.DataToUpload)
292   Вызывает DataToUpload.Append(InParams.DataToUpload->GetConstData())
```

<a id="sym-563331"></a>

## FPCGRawBufferDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 296 · function

```
bool FPCGRawBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 296–305

```
298 Если ((SizeBytes % sizeof(uint32)) != 0)
300   Вызывает UE_LOGF(LogPCG, Warning, "FPCGRawBufferDataProviderProxy not valid due to invalid size: %d bytes.", SizeBytes)
301   Возвращает false
304 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-563332"></a>

## FPCGRawBufferDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 307 · function

```
void FPCGRawBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST с фрагментами · строки 307–346

```
309 Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateByteAddressDesc(SizeBytes);
311 Если (ExportMode != EPCGExportMode::NoExport)
314   Обновляет Desc.Usage операцией |= с BUF_SourceCopy
317 Записывает в Data значение GraphBuilder.CreateBuffer(Desc, TEXT("PCGRawBuffer"))
318 Записывает в DataSRV значение GraphBuilder.CreateSRV(Data)
319 Записывает в DataUAV значение GraphBuilder.CreateUAV(Data)
321 Если (!DataToUpload.IsEmpty())
323   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRawBufferDataProviderProxy::AllocateResources::UploadData)
324   Вызывает GraphBuilder.QueueBufferUpload(Data, MakeConstArrayView(DataToUpload))
326 Иначе
326   Если (bZeroInitialize)
328     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRawBufferDataProviderProxy::AllocateResources::UploadZeroes)
329     Вызывает DataToUpload.SetNumZeroed(SizeBytes / sizeof(uint32))
330     Вызывает GraphBuilder.QueueBufferUpload(Data, MakeConstArrayView(DataToUpload))
332 Ветка препроцессора — #if !UE_BUILD_SHIPPING
333   Объявляет — else if (PCGSystemSwitches::CVarFuzzGPUMemory.GetValueOnAnyThread())
335   Вызывает DataToUpload.SetNumUninitialized(SizeBytes / sizeof(uint32))
337   Объявляет — FRandomStream Rand(GFrameCounter);
338   Перебор — for (uint32& Value : DataToUpload)
340     Записывает в Value значение Rand.GetUnsignedInt()
343   Вызывает GraphBuilder.QueueBufferUpload(Data, MakeConstArrayView(DataToUpload))
```

<a id="sym-563333"></a>

## FPCGRawBufferDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 348 · function

```
void FPCGRawBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 348–360

```
350 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
351 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
353   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
356   Записывает в Parameters.DataSRV значение DataSRV
357   Записывает в Parameters.DataUAV значение DataUAV
358   Записывает в Parameters.SizeBytes значение SizeBytes
```

<a id="sym-563334"></a>

## FPCGRawBufferDataProviderProxy::GetReadbackData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGRawBufferDataInterface.cpp, строка 362 · function

```
void FPCGRawBufferDataProviderProxy::GetReadbackData(TArray<FReadbackData> & OutReadbackData) const
```

AST · строки 362–373

```
364 Если (ExportMode != EPCGExportMode::NoExport)
366   Объявляет — FReadbackData ReadbackData;
367   Записывает в ReadbackData.Buffer значение Data
368   Записывает в ReadbackData.NumBytes значение SizeBytes
369   Записывает в ReadbackData.ReadbackCallback_RenderThread значение &AsyncReadbackCallback_RenderThread
371   Вызывает OutReadbackData.Add(MoveTemp(ReadbackData))
```

<a id="sym-563335"></a>

## UPCGStaticMeshDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 23 · function

```
void UPCGStaticMeshDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 23–103

```
27 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumVertices")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Int)
32 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetVertex")) .AddParam(EShaderFundamentalType::Int) // DataIndex .AddParam(EShaderFundamentalType::Int) // VertexIndex .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out) // OutPosition .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out) // OutNormal .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out) // OutTangent .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out)
41 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetVertexColor")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Int) // DataIndex .AddParam(EShaderFundamentalType::Int)
47 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetVertexUV")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Int) // DataIndex .AddParam(EShaderFundamentalType::Int) // VertexIndex .AddParam(EShaderFundamentalType::Int)
57 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumTriangles")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Int)
62 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTriangleIndices")) .AddParam(EShaderFundamentalType::Int) // DataIndex .AddParam(EShaderFundamentalType::Int) // TriangleIndex .AddParam(EShaderFundamentalType::Int, 0, 0, EShaderParamModifier::Out) // OutIndex0 .AddParam(EShaderFundamentalType::Int, 0, 0, EShaderParamModifier::Out) // OutIndex1 .AddParam(EShaderFundamentalType::Int, 0, 0, EShaderParamModifier::Out)
70 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SampleTriangle")) .AddParam(EShaderFundamentalType::Int) // DataIndex .AddParam(EShaderFundamentalType::Int) // TriangleIndex .AddParam(EShaderFundamentalType::Float, 3) // BaryCoord .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out) // OutPosition .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out) // OutNormal .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out) // OutTangent .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out)
80 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SampleTriangleColor")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Int) // DataIndex .AddParam(EShaderFundamentalType::Int) // TriangleIndex .AddParam(EShaderFundamentalType::Float, 3)
87 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SampleTriangleUV")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Int) // DataIndex .AddParam(EShaderFundamentalType::Int) // TriangleIndex .AddParam(EShaderFundamentalType::Float, 3) // BaryCoord .AddParam(EShaderFundamentalType::Int)
98 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetMeshBoundsExtents")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Int)
```

<a id="sym-563336"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 107 · function

```
FPCGStaticMeshDataInterfaceParameters, SHADER_PARAMETER(int,NumVertices)
```

Границы Ctags · строки 107–122

```
121 Вызывает InOutBuilder.AddNestedStruct<FPCGStaticMeshDataInterfaceParameters>(UID)
```

<a id="sym-563337"></a>

## UPCGStaticMeshDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 126 · function

```
TCHAR const * UPCGStaticMeshDataInterface::GetShaderVirtualPath() const
```

AST · строки 126–129

```
128 Возвращает TemplateFilePath
```

<a id="sym-563338"></a>

## UPCGStaticMeshDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 131 · function

```
void UPCGStaticMeshDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 131–134

```
133 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-563339"></a>

## UPCGStaticMeshDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 136 · function

```
void UPCGStaticMeshDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 136–148

```
138 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
143 Объявляет — FString TemplateFile;
144 Если (ensure(LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)))
146   Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-563340"></a>

## UPCGStaticMeshDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 150 · function

```
UComputeDataProvider * UPCGStaticMeshDataInterface::CreateDataProvider() const
```

AST · строки 150–153

```
152 Возвращает NewObject<UPCGStaticMeshDataProvider>()
152 Операция — ;
```

<a id="sym-563341"></a>

## UPCGStaticMeshDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 155 · function

```
bool UPCGStaticMeshDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 155–191

```
157 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGStaticMeshDataProvider::PrepareForExecute_GameThread)
159 Если (!LoadHandle.IsValid())
162   Вызывает check(!GetDownstreamInputPinLabelAliases().IsEmpty())
164   Объявляет — const UPCGDataBinding* Binding = CastChecked<UPCGDataBinding>(InBinding);
165   Объявляет — const TArray<FPCGTaggedData> TaggedDatas = Binding->GetInputDataCollection().GetInputsByPin(GetDownstreamInputPinLabelAliases()[0]);
167   Если (!TaggedDatas.IsEmpty())
169     Объявляет — const UPCGStaticMeshResourceData* ResourceData = Cast<UPCGStaticMeshResourceData>(TaggedDatas[0].Data);
170     Вызывает ensure(TaggedDatas.Num() == 1)
172     Если (ensure(ResourceData))
174       Записывает в LoadHandle значение ResourceData->RequestResourceLoad()
179 Если (!LoadHandle.IsValid())
181   Возвращает true
184 Если (LoadHandle->HasLoadCompleted())
186   Записывает в LoadedStaticMesh значение Cast<UStaticMesh>(LoadHandle->GetLoadedAsset())
187   Возвращает true
190 Возвращает false
```

<a id="sym-563342"></a>

## UPCGStaticMeshDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 193 · function

```
FComputeDataProviderRenderProxy * UPCGStaticMeshDataProvider::GetRenderProxy()
```

AST · строки 193–196

```
195 Возвращает new FPCGStaticMeshDataProviderProxy(LoadedStaticMesh.Get())
```

<a id="sym-563343"></a>

## UPCGStaticMeshDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 198 · function

```
void UPCGStaticMeshDataProvider::Reset()
```

AST · строки 198–204

```
200 Записывает в LoadedStaticMesh значение nullptr
201 Вызывает LoadHandle.Reset()
203 Вызывает Super::Reset()
```

<a id="sym-563344"></a>

## FPCGStaticMeshDataProviderProxy::FPCGStaticMeshDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 206 · function

```
FPCGStaticMeshDataProviderProxy::FPCGStaticMeshDataProviderProxy(const UStaticMesh * InStaticMesh)
```

AST · строки 206–216

```
208 Объявляет — const FStaticMeshRenderData* RenderData = InStaticMesh ? InStaticMesh->GetRenderData() : nullptr;
210 Если (RenderData && !RenderData->LODResources.IsEmpty())
212   Записывает в MeshName значение InStaticMesh->GetFName()
213   Записывает в LODResources значение &RenderData->LODResources[0]
214   Записывает в Bounds значение RenderData->Bounds
```

<a id="sym-563345"></a>

## FPCGStaticMeshDataProviderProxy::~FPCGStaticMeshDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 218 · function

```
FPCGStaticMeshDataProviderProxy::~FPCGStaticMeshDataProviderProxy()
```

Передаёт управление IndexBufferSRV.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает IndexBufferSRV.SafeRelease()
```

<a id="sym-563346"></a>

## FPCGStaticMeshDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 223 · function

```
bool FPCGStaticMeshDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 223–227

```
225 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters) && LODResources
```

<a id="sym-563347"></a>

## FPCGStaticMeshDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 229 · function

```
void FPCGStaticMeshDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 229–254

```
231 Вызывает check(LODResources)
233 Объявляет — const FStaticMeshVertexBuffers& VertexBuffers = LODResources->VertexBuffers;
234 Объявляет — FShaderResourceViewRHIRef PositionBufferSRV = VertexBuffers.PositionVertexBuffer.GetSRV();
235 Объявляет — FShaderResourceViewRHIRef TangentBufferSRV = VertexBuffers.StaticMeshVertexBuffer.GetTangentsSRV();
236 Объявляет — FShaderResourceViewRHIRef UVBufferSRV = VertexBuffers.StaticMeshVertexBuffer.GetTexCoordsSRV();
237 Объявляет — FShaderResourceViewRHIRef ColorBufferSRV = VertexBuffers.ColorVertexBuffer.GetColorComponentsSRV();
239 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
240 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
242   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
243   Записывает в Parameters.NumTriangles значение IndexBufferSRV.IsValid() ? LODResources->IndexBuffer.GetNumIndices() / 3 : 0
244   Записывает в Parameters.NumVertices значение PositionBufferSRV.IsValid() ? VertexBuffers.PositionVertexBuffer.GetNumVertices() : 0
245   Записывает в Parameters.NumUVs значение UVBufferSRV.IsValid() ? VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() : 0
246   Записывает в Parameters.HasColors значение ColorBufferSRV.IsValid()
247   Записывает в Parameters.IndexBuffer значение IndexBufferSRV
248   Записывает в Parameters.PositionBuffer значение PositionBufferSRV
249   Записывает в Parameters.TangentBuffer значение TangentBufferSRV.IsValid() ? TangentBufferSRV : static_cast<FShaderResourceViewRHIRef>(PCGComputeDummies::GetDummyFloat4Buffer())
250   Записывает в Parameters.UVBuffer значение UVBufferSRV.IsValid() ? UVBufferSRV : static_cast<FShaderResourceViewRHIRef>(PCGComputeDummies::GetDummyFloat2Buffer())
251   Записывает в Parameters.ColorBuffer значение ColorBufferSRV.IsValid() ? ColorBufferSRV : static_cast<FShaderResourceViewRHIRef>(PCGComputeDummies::GetDummyFloat4Buffer())
252   Записывает в Parameters.BoundsExtents значение static_cast<FVector3f>(Bounds.BoxExtent)
```

<a id="sym-563348"></a>

## FPCGStaticMeshDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.cpp, строка 256 · function

```
void FPCGStaticMeshDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 256–283

```
258 Вызывает LLM_SCOPE_BYTAG(PCG)
260 Объявляет — FBufferRHIRef IndexBufferRHIRef = LODResources ? LODResources->IndexBuffer.IndexBufferRHI : nullptr;
261 Объявляет — const bool bAllowCPUAccess = LODResources? LODResources->IndexBuffer.GetAllowCPUAccess() : false;
262 Объявляет — const bool bCanCreateIndexSRV = IndexBufferRHIRef.IsValid() && ((IndexBufferRHIRef->GetUsage() & EBufferUsageFlags::ShaderResource) == EBufferUsageFlags::ShaderResource) && // Added just to keep old behavior, where whether the SRV should be created has been inferred from whether GPU Skin cache is enabled or not // Typically if GPU Skin Cache is enabled, the platform likely does not care about memory cost from extra SRVs // Individual systems can further decide what to do on platforms that don't support GPU Skin Cache (AreBufferSRVsAlwaysCreatedByDefault(GMaxRHIShaderPlatform) || bAllowCPUAccess);
270 Если (bCanCreateIndexSRV)
272   Записывает в IndexBufferSRV значение GraphBuilder.RHICmdList.CreateShaderResourceView(IndexBufferRHIRef, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(LODResources->IndexBuffer.Is32Bit() ? PF_R32_UINT : PF_R16_UINT))
277 Иначе
279   Вызывает UE_LOGF(LogPCG, Error, "PCGStaticMeshDataInterface used by PCG Graph but does not have SRV access on this platform. Mesh: '%ls'.", *MeshName.ToString())
```

<a id="sym-563349"></a>

## UPCGStaticMeshDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 26 · function

```
TCHAR const * UPCGStaticMeshDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGStaticMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("PCGStaticMesh")
```

<a id="sym-563350"></a>

## UPCGStaticMeshDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 27 · prototype

```
void UPCGStaticMeshDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563335)

<a id="sym-563351"></a>

## UPCGStaticMeshDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 28 · prototype

```
void UPCGStaticMeshDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563352"></a>

## UPCGStaticMeshDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 29 · prototype

```
TCHAR const * UPCGStaticMeshDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563337)

<a id="sym-563353"></a>

## UPCGStaticMeshDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 30 · prototype

```
void UPCGStaticMeshDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563338)

<a id="sym-563354"></a>

## UPCGStaticMeshDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 31 · prototype

```
void UPCGStaticMeshDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563339)

<a id="sym-563355"></a>

## UPCGStaticMeshDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 32 · prototype

```
UComputeDataProvider * UPCGStaticMeshDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563340)

<a id="sym-563356"></a>

## UPCGStaticMeshDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 47 · prototype

```
FComputeDataProviderRenderProxy * UPCGStaticMeshDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563342)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563357"></a>

## UPCGStaticMeshDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 48 · prototype

```
void UPCGStaticMeshDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563343)

<a id="sym-563358"></a>

## UPCGStaticMeshDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 52 · prototype

```
bool UPCGStaticMeshDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563341)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-563359"></a>

## FPCGStaticMeshDataProviderProxy::FPCGStaticMeshDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 64 · prototype

```
FPCGStaticMeshDataProviderProxy::FPCGStaticMeshDataProviderProxy(const UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0564.md#sym-563344)

<a id="sym-563360"></a>

## FPCGStaticMeshDataProviderProxy::~FPCGStaticMeshDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 65 · prototype

```
FPCGStaticMeshDataProviderProxy::~FPCGStaticMeshDataProviderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563345)

<a id="sym-563361"></a>

## FPCGStaticMeshDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 68 · prototype

```
bool FPCGStaticMeshDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563346)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563362"></a>

## FPCGStaticMeshDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 69 · prototype

```
void FPCGStaticMeshDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563347)

<a id="sym-563363"></a>

## FPCGStaticMeshDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGStaticMeshDataInterface.h, строка 70 · prototype

```
void FPCGStaticMeshDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563348)

<a id="sym-563364"></a>

## PCGTexture2DArrayDataInterfaceHelpers::GetSharedFunctions

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 22 · function

```
void PCGTexture2DArrayDataInterfaceHelpers::GetSharedFunctions(TArray<FShaderFunctionDefinition> & OutFunctions)
```

AST · строки 22–75

```
24 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumData")) .AddReturnType(EShaderFundamentalType::Uint)
28 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumElements")) .AddReturnType(EShaderFundamentalType::Uint, 3) .AddParam(EShaderFundamentalType::Uint)
33 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetResolution")) .AddReturnType(EShaderFundamentalType::Uint, 2) .AddParam(EShaderFundamentalType::Uint)
38 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetArraySize")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
43 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumMips")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
48 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetThreadData")) .AddReturnType(EShaderFundamentalType::Bool) .AddParam(EShaderFundamentalType::Uint) // InThreadIndex .AddParam(EShaderFundamentalType::Uint, 0, 0, EShaderParamModifier::Out) // OutDataIndex .AddParam(EShaderFundamentalType::Uint, 3, 0, EShaderParamModifier::Out)
55 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTexCoords")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Float, 3)
61 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTexelSize")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint)
66 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTexelSizeWorld")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint)
71 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTransform")) .AddReturnType(EShaderFundamentalType::Float, 4, 4) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-563365"></a>

## UPCGTexture2DArrayDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 78 · function

```
void UPCGTexture2DArrayDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 78–108

```
80 Вызывает PCGTexture2DArrayDataInterfaceHelpers::GetSharedFunctions(OutFunctions)
82 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Sample")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Float, 2) // InTextureUV .AddParam(EShaderFundamentalType::Uint)
89 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SampleWorldPos")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Float, 3) // WorldPos .AddParam(EShaderFundamentalType::Uint)
96 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Load")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Uint, 3)
102 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Load")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Uint, 3) // InElementIndex = (TexelIndex, SliceIndex) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-563366"></a>

## UPCGTexture2DArrayDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 110 · function

```
void UPCGTexture2DArrayDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 110–120

```
112 Вызывает PCGTexture2DArrayDataInterfaceHelpers::GetSharedFunctions(OutFunctions)
115 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Store")) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Uint, 3) // InElementIndex = (TexelIndex, SliceIndex) .AddParam(EShaderFundamentalType::Float, 4)
```

<a id="sym-563367"></a>

## SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 123 · function

```
FPCGTexture2DArrayDataInterfaceParameters, SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2DArray,TextureSRV)
```

Границы Ctags · строки 123–137

```
136 Вызывает InOutBuilder.AddNestedStruct<FPCGTexture2DArrayDataInterfaceParameters>(UID)
```

<a id="sym-563368"></a>

## UPCGTexture2DArrayDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 141 · function

```
TCHAR const * UPCGTexture2DArrayDataInterface::GetShaderVirtualPath() const
```

AST · строки 141–144

```
143 Возвращает TemplateFilePath
```

<a id="sym-563369"></a>

## UPCGTexture2DArrayDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 146 · function

```
void UPCGTexture2DArrayDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 146–149

```
148 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-563370"></a>

## UPCGTexture2DArrayDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 151 · function

```
void UPCGTexture2DArrayDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 151–163

```
153 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
158 Объявляет — FString TemplateFile;
159 Если (ensure(LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)))
161   Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-563371"></a>

## UPCGTexture2DArrayDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 165 · function

```
UComputeDataProvider * UPCGTexture2DArrayDataInterface::CreateDataProvider() const
```

AST · строки 165–168

```
167 Возвращает NewObject<UPCGTexture2DArrayDataProvider>()
```

<a id="sym-563372"></a>

## UPCGTexture2DArrayDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 170 · function

```
void UPCGTexture2DArrayDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 170–176

```
172 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
174 Объявляет — const UPCGTexture2DArrayDataInterface* DataInterface = CastChecked<UPCGTexture2DArrayDataInterface>(InDataInterface);
175 Записывает в bInitializeFromDataCollection значение DataInterface->GetInitializeFromDataCollection()
```

<a id="sym-563373"></a>

## UPCGTexture2DArrayDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 178 · function

```
FComputeDataProviderRenderProxy * UPCGTexture2DArrayDataProvider::GetRenderProxy()
```

AST · строки 178–190

```
180 Объявляет — FPCGTexture2DArrayDataProviderProxy::FData Data;
181 Записывает в Data.BindingInfo значение BindingInfo
182 Записывает в Data.ExportMode значение GetExportMode()
183 Записывает в Data.PinDesc значение GetPinDescription()
184 Записывает в Data.OutputPinLabel значение GetOutputPinLabel()
185 Записывает в Data.OutputPinLabelAlias значение GetOutputPinLabelAlias()
186 Записывает в Data.OriginatingGenerationCount значение GetGenerationCounter()
187 Записывает в Data.WeakDataProvider_GT значение this
189 Возвращает new FPCGTexture2DArrayDataProviderProxy(Data)
```

<a id="sym-563374"></a>

## UPCGTexture2DArrayDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 192 · function

```
void UPCGTexture2DArrayDataProvider::Reset()
```

AST · строки 192–198

```
194 Вызывает Super::Reset()
196 Записывает в bInitializeFromDataCollection значение false
197 Записывает в BindingInfo значение {}
```

<a id="sym-563375"></a>

## UPCGTexture2DArrayDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 200 · function

```
bool UPCGTexture2DArrayDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 200–221

```
202 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGTexture2DArrayDataProvider::PrepareForExecute_GameThread)
204 Вызывает check(InBinding)
206 Если (!Super::PrepareForExecute_GameThread(InBinding))
208   Возвращает false
211 Если (GetInitializeFromDataCollection())
213   Вызывает InitializeFromDataCollection(InBinding)
215 Иначе
217   Вызывает InitializeFromDataDescription(InBinding)
220 Возвращает true
```

<a id="sym-563376"></a>

## UPCGTexture2DArrayDataProvider::InitializeFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 223 · function

```
void UPCGTexture2DArrayDataProvider::InitializeFromDataCollection(UPCGDataBinding * InBinding)
```

AST · строки 223–249

```
225 Вызывает check(InBinding)
228 Вызывает check(!GetDownstreamInputPinLabelAliases().IsEmpty())
229 Объявляет — const TArray<FPCGTaggedData> InputTaggedData = InBinding->GetInputDataCollection().GetInputsByPin(GetDownstreamInputPinLabelAliases()[0]);
231 Если (InputTaggedData.IsEmpty())
233   Вызывает UE_LOGF(LogPCG, Warning, "UPCGTexture2DArrayDataProvider::InitializeFromDataCollection: No texture data found on pin '%ls' - upstream node may not have produced output.", *GetDownstreamInputPinLabelAliases()[0].ToString())
235 Иначе
237   Объявляет — const FPCGTaggedData& TaggedData = InputTaggedData[0];
238   Объявляет — const UPCGTexture2DArrayData* TextureData = Cast<UPCGTexture2DArrayData>(TaggedData.Data);
240   Если (ensure(TextureData))
242     Записывает в BindingInfo значение FPCGTextureBindingInfo(TextureData)
244   Иначе
246     Вызывает UE_LOGF(LogPCG, Error, "Unsupported data type encountered by Texture2DArray data interface: '%ls'", TaggedData.Data ? *TaggedData.Data->GetName() : TEXT("NULL"))
```

<a id="sym-563377"></a>

## UPCGTexture2DArrayDataProvider::InitializeFromDataDescription

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 251 · function

```
void UPCGTexture2DArrayDataProvider::InitializeFromDataDescription(UPCGDataBinding * InBinding)
```

AST · строки 251–269

```
253 Вызывает check(InBinding)
255 Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
256 Объявляет — FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr;
258 Если (!ensure(Context))
260   Завершает вызов без значения
263 Объявляет — TSharedPtr<const FPCGDataCollectionDesc> PinDesc = GetPinDescription();
265 Если (ensure(PinDesc) && !PinDesc->GetDataDescriptions().IsEmpty())
267   Записывает в BindingInfo значение FPCGTextureBindingInfo(PinDesc->GetDataDescriptions()[0])
```

<a id="sym-563378"></a>

## FPCGTexture2DArrayDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 271 · function

```
bool FPCGTexture2DArrayDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 271–291

```
273 Объявляет — FString* ReasonPtr = nullptr;
274 Ветка препроцессора — #if !NO_LOGGING
275   Объявляет — FString Reason;
276   Записывает в ReasonPtr значение &Reason
279 Если (!Data.BindingInfo.IsValid(ReasonPtr))
281   Вызывает UE_LOGF(LogPCG, Warning, "FPCGTexture2DArrayDataProviderProxy: Invalid due to invalid texture binding.")
282   Если (ReasonPtr)
284     Вызывает UE_LOGF(LogPCG, Warning, "FPCGTexture2DArrayDataProviderProxy: %ls.", **ReasonPtr)
287   Возвращает false
290 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-563379"></a>

## FPCGTexture2DArrayDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 293 · function

```
void FPCGTexture2DArrayDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 293–318

```
295 Объявляет — const FPCGTextureBindingInfo& BindingInfo = Data.BindingInfo;
296 Объявляет — const FMatrix44f Transform = FMatrix44f(BindingInfo.Transform.ToMatrixWithScale()).GetTransposed();
297 Объявляет — const FMatrix44f InverseTransform = !FMath::IsNearlyZero(BindingInfo.Transform.GetDeterminant()) ? FMatrix44f(BindingInfo.Transform.ToInverseMatrixWithScale().GetTransposed()) : FMatrix44f::Identity;
298 Объявляет — const FVector& TextureWorldScale = BindingInfo.Transform.GetScale3D();
299 Объявляет — const float TexelSizeWorldX = BindingInfo.Size.X != 0 ? (TextureWorldScale.X * 2.0) / BindingInfo.Size.X : 0.0f;
300 Объявляет — const float TexelSizeWorldY = BindingInfo.Size.Y != 0 ? (TextureWorldScale.Y * 2.0) / BindingInfo.Size.Y : 0.0f;
302 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
303 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
305   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
307   Записывает в Parameters.TextureSRV значение TextureSRV
308   Записывает в Parameters.TextureUAV значение TextureUAV
309   Записывает в Parameters.Sampler значение BindingInfo.Filter == EPCGTextureFilter::Point ? TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI() : TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
310   Записывает в Parameters.Resolution значение FUintVector2(BindingInfo.Size.X, BindingInfo.Size.Y)
311   Записывает в Parameters.ArraySize значение static_cast<uint32>(BindingInfo.ArraySize)
312   Записывает в Parameters.NumMips значение static_cast<uint32>(BindingInfo.NumMips)
313   Записывает в Parameters.TextureTransform значение Transform
314   Записывает в Parameters.TextureInverseTransform значение InverseTransform
315   Записывает в Parameters.TexelSizeWorld.X значение TexelSizeWorldX
316   Записывает в Parameters.TexelSizeWorld.Y значение TexelSizeWorldY
```

<a id="sym-563380"></a>

## FPCGTexture2DArrayDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 320 · function

```
void FPCGTexture2DArrayDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 320–326

```
322 Вызывает LLM_SCOPE_BYTAG(PCG)
324 Вызывает CreateDefaultTextures(GraphBuilder)
325 Вызывает CreateTextures(GraphBuilder)
```

<a id="sym-563381"></a>

## FPCGTexture2DArrayDataProviderProxy::CreateDefaultTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 328 · function

```
void FPCGTexture2DArrayDataProviderProxy::CreateDefaultTextures(FRDGBuilder & GraphBuilder)
```

AST · строки 328–337

```
330 Объявляет — FRDGTextureRef DummyTextureSRV = GSystemTextures.GetDefaultTexture(GraphBuilder, ETextureDimension::Texture2DArray, EPixelFormat::PF_G8, 0.0f);
331 Объявляет — FRDGTextureRef DummyTextureUAV = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2DArray(FIntPoint(1, 1), PF_G8, FClearValueBinding::Black, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV, /*ArraySize=*/1), TEXT("PCGTexture2DArrayDI_DummyUAV"));
335 Записывает в TextureSRV значение GraphBuilder.CreateSRV(DummyTextureSRV)
336 Записывает в TextureUAV значение GraphBuilder.CreateUAV(DummyTextureUAV)
```

<a id="sym-563382"></a>

## FPCGTexture2DArrayDataProviderProxy::CreateTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 339 · function

```
void FPCGTexture2DArrayDataProviderProxy::CreateTextures(FRDGBuilder & GraphBuilder)
```

AST · строки 339–381

```
341 Объявляет — FRDGTextureRef ExportableTexture = nullptr;
343 Объявляет — FRDGTextureRef Texture = nullptr;
344 Объявляет — bool bCanCreateUAV = false;
346 Если (Data.BindingInfo.ResourceType == EPCGTextureResourceType::TextureObject && Data.BindingInfo.Texture)
348   Записывает в Texture значение GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Data.BindingInfo.Texture, TEXT("PCGTexture2DArrayDI_SRV")))
350 Иначе
350   Если (Data.BindingInfo.ResourceType == EPCGTextureResourceType::ExportedTexture && Data.BindingInfo.ExportedTexture)
352     Записывает в Texture значение GraphBuilder.RegisterExternalTexture(Data.BindingInfo.ExportedTexture)
354   Иначе
356     Записывает в Texture значение GraphBuilder.CreateTexture( FRDGTextureDesc::Create2DArray( Data.BindingInfo.Size, Data.BindingInfo.Format, FClearValueBinding::Black, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV, Data.BindingInfo.ArraySize), TEXT("PCGTexture2DArrayDI_UAV"))
365     Записывает в bCanCreateUAV значение true
368 Записывает в TextureSRV значение GraphBuilder.CreateSRV(Texture)
370 Если (bCanCreateUAV)
372   Записывает в TextureUAV значение GraphBuilder.CreateUAV(Texture)
375 Записывает в ExportableTexture значение Texture
377 Если (Data.ExportMode != EPCGExportMode::NoExport)
379   Вызывает ExportTextureUAV(GraphBuilder.ConvertToExternalTexture(ExportableTexture))
```

<a id="sym-563383"></a>

## FPCGTexture2DArrayDataProviderProxy::ExportTextureUAV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 383 · function

```
void FPCGTexture2DArrayDataProviderProxy::ExportTextureUAV(TRefCountPtr<IPooledRenderTarget> ExportedTexture)
```

AST · строки 383–435

```
385 Вызывает LLM_SCOPE_BYTAG(PCG)
388 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Data = Data, ExportedTexture = ExportedTexture]() { LLM_SCOPE_BYTAG(PCG); // Obtain objects. No ensures added because a graph cancellation could feasibly destroy some or all of these. UPCGTexture2DArrayDataProvider* DataProvider = Data.WeakDataProvider_GT.Get(); if (!DataProvider) { UE_LOGF(LogPCG, Error, "Could not resolve UPCGTexture2DArrayDataProvider object to pass back buffer handle."); return; } if (DataProvider->GetGenerationCounter() != Data.OriginatingGenerationCount) { return; } if (DataProvider->GetInitializeFromDataCollection()) { DataProvider->OnDataExported_GameThread().Broadcast(); return; } if (!ensure(Data.PinDesc) || Data.PinDesc->GetDataDescriptions().IsEmpty()) { return; } if (UPCGDataBinding* Binding = DataProvider->GetDataBinding()) { const TArray<FString>& StringTable = Binding->GetStringTable(); FTransform TextureTransform = Data.BindingInfo.Transform; const FVector::FReal XSize = 2.0 * TextureTransform.GetScale3D().X; const FVector::FReal YSize = 2.0 * TextureTransform.GetScale3D().Y; const FVector2D TexelSize = FVector2D(XSize, YSize) / Data.BindingInfo.Size; FPCGTexture2DArrayDataInitParams InitParams; InitParams.Transform = MoveTemp(TextureTransform); UPCGTexture2DArrayData* ExportedData = NewObject<UPCGTexture2DArrayData>(); ExportedData->Initialize(ExportedTexture, InitParams); Binding->ReceiveDataFromGPU_GameThread(ExportedData, DataProvider->GetProducerSettings(), Data.ExportMode, Data.OutputPinLabel, Data.OutputPinLabelAlias, Data.PinDesc->GetDataDescriptions()[0]); } DataProvider->OnDataExported_GameThread().Broadcast(); })
```

<a id="sym-563384"></a>

## FPCGTexture2DArrayDataProviderProxy::ExportTextureUAV::__anon6d94c6c70102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.cpp, строка 389 · function

```
FPCGTexture2DArrayDataProviderProxy::ExportTextureUAV::__anon6d94c6c70102()
```

Лямбда AST · строки 389–434

```
388 Захват лямбды — [Data = Data, ExportedTexture = ExportedTexture]
390 Вызывает LLM_SCOPE_BYTAG(PCG)
393 Объявляет — UPCGTexture2DArrayDataProvider* DataProvider = Data.WeakDataProvider_GT.Get();
394 Если (!DataProvider)
396   Вызывает UE_LOGF(LogPCG, Error, "Could not resolve UPCGTexture2DArrayDataProvider object to pass back buffer handle.")
397   Завершает вызов без значения
400 Если (DataProvider->GetGenerationCounter() != Data.OriginatingGenerationCount)
402   Завершает вызов без значения
405 Если (DataProvider->GetInitializeFromDataCollection())
407   Вызывает DataProvider->OnDataExported_GameThread().Broadcast()
408   Завершает вызов без значения
411 Если (!ensure(Data.PinDesc) || Data.PinDesc->GetDataDescriptions().IsEmpty())
413   Завершает вызов без значения
416 Если (UPCGDataBinding* Binding = DataProvider->GetDataBinding())
418   Объявляет — const TArray<FString>& StringTable = Binding->GetStringTable();
419   Объявляет — FTransform TextureTransform = Data.BindingInfo.Transform;
420   Объявляет — const FVector::FReal XSize = 2.0 * TextureTransform.GetScale3D().X;
421   Объявляет — const FVector::FReal YSize = 2.0 * TextureTransform.GetScale3D().Y;
422   Объявляет — const FVector2D TexelSize = FVector2D(XSize, YSize) / Data.BindingInfo.Size;
424   Объявляет — FPCGTexture2DArrayDataInitParams InitParams;
425   Записывает в InitParams.Transform значение MoveTemp(TextureTransform)
427   Объявляет — UPCGTexture2DArrayData* ExportedData = NewObject<UPCGTexture2DArrayData>();
428   Вызывает ExportedData->Initialize(ExportedTexture, InitParams)
430   Вызывает Binding->ReceiveDataFromGPU_GameThread(ExportedData, DataProvider->GetProducerSettings(), Data.ExportMode, Data.OutputPinLabel, Data.OutputPinLabelAlias, Data.PinDesc->GetDataDescriptions()[0])
433 Вызывает DataProvider->OnDataExported_GameThread().Broadcast()
```

<a id="sym-563385"></a>

## UPCGTexture2DArrayDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 23 · function

```
TCHAR const * UPCGTexture2DArrayDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGTexture2DArray". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("PCGTexture2DArray")
```

<a id="sym-563386"></a>

## UPCGTexture2DArrayDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 24 · prototype

```
void UPCGTexture2DArrayDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563365)

<a id="sym-563387"></a>

## UPCGTexture2DArrayDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 25 · prototype

```
void UPCGTexture2DArrayDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563366)

<a id="sym-563388"></a>

## UPCGTexture2DArrayDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 26 · prototype

```
void UPCGTexture2DArrayDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563389"></a>

## UPCGTexture2DArrayDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 27 · prototype

```
TCHAR const * UPCGTexture2DArrayDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563368)

<a id="sym-563390"></a>

## UPCGTexture2DArrayDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 28 · prototype

```
void UPCGTexture2DArrayDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563369)

<a id="sym-563391"></a>

## UPCGTexture2DArrayDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 29 · prototype

```
void UPCGTexture2DArrayDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563370)

<a id="sym-563392"></a>

## UPCGTexture2DArrayDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 30 · prototype

```
UComputeDataProvider * UPCGTexture2DArrayDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563371)

<a id="sym-563393"></a>

## UPCGTexture2DArrayDataInterface::SetInitializeFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 33 · function

```
void UPCGTexture2DArrayDataInterface::SetInitializeFromDataCollection(bool bInInitializeFromDataCollection)
```

Выполняет присваивание bInitializeFromDataCollection из bInInitializeFromDataCollection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bInitializeFromDataCollection значение bInInitializeFromDataCollection
```

<a id="sym-563394"></a>

## UPCGTexture2DArrayDataInterface::GetInitializeFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 34 · function

```
bool UPCGTexture2DArrayDataInterface::GetInitializeFromDataCollection() const
```

AST · строки 34–34

```
34 Возвращает bInitializeFromDataCollection
```

<a id="sym-563395"></a>

## UPCGTexture2DArrayDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 52 · prototype

```
void UPCGTexture2DArrayDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563372)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563396"></a>

## UPCGTexture2DArrayDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 53 · prototype

```
FComputeDataProviderRenderProxy * UPCGTexture2DArrayDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563373)

<a id="sym-563397"></a>

## UPCGTexture2DArrayDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 54 · prototype

```
void UPCGTexture2DArrayDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563374)

<a id="sym-563398"></a>

## UPCGTexture2DArrayDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 58 · prototype

```
bool UPCGTexture2DArrayDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563375)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-563399"></a>

## UPCGTexture2DArrayDataProvider::GetInitializeFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 61 · function

```
bool UPCGTexture2DArrayDataProvider::GetInitializeFromDataCollection() const
```

AST · строки 61–61

```
61 Возвращает bInitializeFromDataCollection
```

<a id="sym-563400"></a>

## UPCGTexture2DArrayDataProvider::InitializeFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 64 · prototype

```
void UPCGTexture2DArrayDataProvider::InitializeFromDataCollection(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563376)

<a id="sym-563401"></a>

## UPCGTexture2DArrayDataProvider::InitializeFromDataDescription

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 65 · prototype

```
void UPCGTexture2DArrayDataProvider::InitializeFromDataDescription(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563377)

<a id="sym-563402"></a>

## FPCGTexture2DArrayDataProviderProxy::FPCGTexture2DArrayDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 93 · function

```
FPCGTexture2DArrayDataProviderProxy::FPCGTexture2DArrayDataProviderProxy(FData InData)
```

AST · строки 93–95

```
94 Инициализирует — : Data(MoveTemp(InData))
95 Пустое тело функции.
```

<a id="sym-563403"></a>

## FPCGTexture2DArrayDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 98 · prototype

```
bool FPCGTexture2DArrayDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563378)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563404"></a>

## FPCGTexture2DArrayDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 99 · prototype

```
void FPCGTexture2DArrayDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563379)

<a id="sym-563405"></a>

## FPCGTexture2DArrayDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 100 · prototype

```
void FPCGTexture2DArrayDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563380)

<a id="sym-563406"></a>

## FPCGTexture2DArrayDataProviderProxy::CreateDefaultTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 104 · prototype

```
void FPCGTexture2DArrayDataProviderProxy::CreateDefaultTextures(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0564.md#sym-563381)

<a id="sym-563407"></a>

## FPCGTexture2DArrayDataProviderProxy::CreateTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 105 · prototype

```
void FPCGTexture2DArrayDataProviderProxy::CreateTextures(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0564.md#sym-563382)

<a id="sym-563408"></a>

## FPCGTexture2DArrayDataProviderProxy::ExportTextureUAV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTexture2DArrayDataInterface.h, строка 106 · prototype

```
void FPCGTexture2DArrayDataProviderProxy::ExportTextureUAV(TRefCountPtr<IPooledRenderTarget> ExportedTexture)
```

[Разбор связанной реализации](symbols-0564.md#sym-563383)

<a id="sym-563409"></a>

## PCGTextureDataInterfaceHelpers::GetSharedFunctions

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 34 · function

```
void PCGTextureDataInterfaceHelpers::GetSharedFunctions(TArray<FShaderFunctionDefinition> & OutFunctions)
```

AST · строки 34–72

```
36 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumData")) .AddReturnType(EShaderFundamentalType::Uint)
40 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumElements")) .AddReturnType(EShaderFundamentalType::Uint, 2) .AddParam(EShaderFundamentalType::Uint)
45 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetThreadData")) .AddReturnType(EShaderFundamentalType::Bool) .AddParam(EShaderFundamentalType::Uint) // InThreadIndex .AddParam(EShaderFundamentalType::Uint, 0, 0, EShaderParamModifier::Out) // OutDataIndex .AddParam(EShaderFundamentalType::Uint, 2, 0, EShaderParamModifier::Out)
52 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTexCoords")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Float, 3)
58 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTexelSize")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint)
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTexelSizeWorld")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint)
68 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetNumMips")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-563410"></a>

## UPCGTextureDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 75 · function

```
void UPCGTextureDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 75–137

```
79 Вызывает PCGTextureDataInterfaceHelpers::GetSharedFunctions(OutFunctions)
81 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Sample")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Float, 2)
87 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SampleWorldPos")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Float, 3)
93 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Load")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Uint, 2)
99 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Load")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Uint, 2) // InElementIndex .AddParam(EShaderFundamentalType::Uint)
106 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTransform")) .AddReturnType(EShaderFundamentalType::Float, 4, 4) .AddParam(EShaderFundamentalType::Uint)
112 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Sample")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Float, 2)
118 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SampleWorldPos")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Float, 2)
124 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetTexCoords")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Float, 2) // WorldPos .AddParam(EShaderFundamentalType::Float, 2) // Min .AddParam(EShaderFundamentalType::Float, 2)
132 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SampleWorldPos")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Float, 2)
```

<a id="sym-563411"></a>

## UPCGTextureDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 139 · function

```
void UPCGTextureDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 139–150

```
141 Вызывает PCGTextureDataInterfaceHelpers::GetSharedFunctions(OutFunctions)
143 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("Store")) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Uint, 2) // InElementIndex .AddParam(EShaderFundamentalType::Float, 4)
```

<a id="sym-563412"></a>

## SHADER_PARAMETER_SAMPLER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 156 · function

```
SHADER_PARAMETER_SAMPLER(SamplerState,Sampler)
```

Границы Ctags · строки 156–166

```
165 Вызывает InOutBuilder.AddNestedStruct<FPCGTextureDataInterfaceParameters>(UID)
```

<a id="sym-563413"></a>

## UPCGTextureDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 170 · function

```
TCHAR const * UPCGTextureDataInterface::GetShaderVirtualPath() const
```

AST · строки 170–173

```
172 Возвращает TemplateFilePath
```

<a id="sym-563414"></a>

## UPCGTextureDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 175 · function

```
void UPCGTextureDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 175–178

```
177 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-563415"></a>

## UPCGTextureDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 180 · function

```
void UPCGTextureDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 180–193

```
182 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, { TEXT("EnableMultipleTextureObjects"), bSingleData ? 0 : 1 }, };
188 Объявляет — FString TemplateFile;
189 Если (ensure(LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)))
191   Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-563416"></a>

## UPCGTextureDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 195 · function

```
void UPCGTextureDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

AST · строки 195–201

```
197 Вызывает Super::GetDefines(OutDefinitionSet)
199 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_MAX_NUM_SRV_BINDINGS"), FString::FromInt(PCGTextureDataInterfaceConstants::MAX_NUM_SRV_BINDINGS)))
200 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_ENABLE_MULTIPLE_TEXTURE_OBJECTS"), FString::FromInt(bSingleData ? 0 : 1)))
```

<a id="sym-563417"></a>

## UPCGTextureDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 203 · function

```
UComputeDataProvider * UPCGTextureDataInterface::CreateDataProvider() const
```

AST · строки 203–206

```
205 Возвращает NewObject<UPCGTextureDataProvider>()
```

<a id="sym-563418"></a>

## UPCGTextureDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 208 · function

```
void UPCGTextureDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 208–215

```
210 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
212 Объявляет — const UPCGTextureDataInterface* DataInterface = CastChecked<UPCGTextureDataInterface>(InDataInterface);
213 Записывает в bInitializeFromDataCollection значение DataInterface->GetInitializeFromDataCollection()
214 Записывает в bSingleData значение DataInterface->GetSingleData()
```

<a id="sym-563419"></a>

## UPCGTextureDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 217 · function

```
FComputeDataProviderRenderProxy * UPCGTextureDataProvider::GetRenderProxy()
```

AST · строки 217–220

```
219 Возвращает new FPCGTextureDataProviderProxy(this)
```

<a id="sym-563420"></a>

## UPCGTextureDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 222 · function

```
void UPCGTextureDataProvider::Reset()
```

AST · строки 222–230

```
224 Вызывает Super::Reset()
226 Вызывает BindingInfos.Empty()
227 Вызывает TextureInfos.Empty()
228 Записывает в bInitializeFromDataCollection значение false
229 Записывает в bSingleData значение false
```

<a id="sym-563421"></a>

## UPCGTextureDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 232 · function

```
bool UPCGTextureDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 232–267

```
234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGTextureDataProvider::PrepareForExecute_GameThread)
236 Вызывает check(InBinding)
238 Если (!Super::PrepareForExecute_GameThread(InBinding))
240   Возвращает false
243 Если (bInitializeFromDataCollection)
245   Вызывает BuildInfosFromDataCollection(InBinding)
247 Иначе
249   Вызывает BuildInfosFromDataDescription(InBinding)
253 Если (!BindingInfos.IsEmpty())
255   Объявляет — const EPCGTextureFilter Filter = BindingInfos[0].Filter;
257   Цикл — for (int BindingIndex = 1; BindingIndex < BindingInfos.Num(); ++BindingIndex)
259     Если (BindingInfos[BindingIndex].Filter != Filter)
261       Вызывает UE_LOGF(LogPCG, Warning, "Encountered multiple unique texture filters on texture data interface: '%ls'. Only the first will be used.", *GetOutputPinLabel().ToString())
266 Возвращает true
```

<a id="sym-563422"></a>

## UPCGTextureDataProvider::BuildInfosFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 269 · function

```
void UPCGTextureDataProvider::BuildInfosFromDataCollection(UPCGDataBinding * InBinding)
```

AST · строки 269–317

```
271 Вызывает check(InBinding)
274 Вызывает check(!GetDownstreamInputPinLabelAliases().IsEmpty())
275 Объявляет — const TArray<FPCGTaggedData> InputTaggedData = InBinding->GetInputDataCollection().GetInputsByPin(GetDownstreamInputPinLabelAliases()[0]);
276 Объявляет — const int32 SRVCapacity = bSingleData ? 1 : PCGTextureDataInterfaceConstants::MAX_NUM_SRV_BINDINGS;
277 Объявляет — bool bWarnedOverflow = false;
279 Цикл — for (int I = 0; I < InputTaggedData.Num(); ++I)
281   Объявляет — const FPCGTaggedData& TaggedData = InputTaggedData[I];
282   Объявляет — const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(TaggedData.Data);
284   Если (!ensure(TextureData))
286     Вызывает UE_LOGF(LogPCG, Error, "Unsupported data type encountered by texture data interface: '%ls'", TaggedData.Data ? *TaggedData.Data->GetName() : TEXT("NULL"))
287     Переходит к следующей итерации — continue;
290   Объявляет — FPCGTextureBindingInfo BindingInfo(TextureData);
291   Объявляет — int32 BindingIndex = BindingInfos.Find(BindingInfo);
293   Если (BindingIndex == INDEX_NONE)
295     Если (BindingInfos.Num() < SRVCapacity)
297       Записывает в BindingIndex значение BindingInfos.Add(MoveTemp(BindingInfo))
299     Иначе
301       Если (!bWarnedOverflow)
303         Записывает в bWarnedOverflow значение true
304         Вызывает UE_LOGF(LogPCG, Warning, "Texture data interface on pin '%ls' received %d textures but binding capacity is %d; remaining textures ignored.", *GetDownstreamInputPinLabelAliases()[0].ToString(), InputTaggedData.Num(), SRVCapacity)
309       Переходит к следующей итерации — continue;
313   Объявляет — FPCGTextureInfo& TextureInfo = TextureInfos.Emplace_GetRef();
314   Записывает в TextureInfo.BindingIndex значение BindingIndex
315   Записывает в TextureInfo.SliceIndex значение TextureData->GetTextureSlice()
```

<a id="sym-563423"></a>

## UPCGTextureDataProvider::BuildInfosFromDataDescription

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 319 · function

```
void UPCGTextureDataProvider::BuildInfosFromDataDescription(UPCGDataBinding * InBinding)
```

AST · строки 319–357

```
321 Вызывает check(InBinding)
323 Объявляет — TSharedPtr<const FPCGDataCollectionDesc> PinDesc = GetPinDescription();
324 Вызывает check(PinDesc)
326 Объявляет — bool bWarnedOverflow = false;
328 Перебор — for (const FPCGDataDesc& DataDesc : PinDesc->GetDataDescriptions())
330   Объявляет — FPCGTextureBindingInfo BindingInfo(DataDesc);
331   Объявляет — int32 BindingIndex = BindingInfos.Find(BindingInfo);
333   Если (BindingIndex == INDEX_NONE)
335     Если (BindingInfos.Num() < PCGTextureDataInterfaceConstants::MAX_NUM_UAV_BINDINGS)
337       Записывает в BindingIndex значение BindingInfos.Add(MoveTemp(BindingInfo))
339     Иначе
341       Если (!bWarnedOverflow)
343         Записывает в bWarnedOverflow значение true
344         Вызывает UE_LOGF(LogPCG, Warning, "Texture data interface on pin '%ls' received %d texture UAVs but binding capacity is %u; remaining UAVs ignored.", *GetOutputPinLabel().ToString(), PinDesc->GetDataDescriptions().Num(), PCGTextureDataInterfaceConstants::MAX_NUM_UAV_BINDINGS)
349       Переходит к следующей итерации — continue;
353   Объявляет — FPCGTextureInfo& TextureInfo = TextureInfos.Emplace_GetRef();
354   Записывает в TextureInfo.BindingIndex значение BindingIndex
355   Записывает в TextureInfo.SliceIndex значение 0
```

<a id="sym-563424"></a>

## FPCGTextureDataProviderProxy::FPCGTextureDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 359 · function

```
FPCGTextureDataProviderProxy::FPCGTextureDataProviderProxy(TWeakObjectPtr<UPCGTextureDataProvider> InDataProvider)
```

AST · строки 359–373

```
361 Вызывает check(IsInGameThread())
362 Вызывает check(InDataProvider.IsValid())
364 Записывает в BindingInfos значение InDataProvider->GetBindingInfos()
365 Записывает в TextureInfos значение InDataProvider->GetTextureInfos()
366 Записывает в ExportMode значение InDataProvider->GetExportMode()
367 Записывает в OutputPinLabel значение InDataProvider->GetOutputPinLabel()
368 Записывает в OutputPinLabelAlias значение InDataProvider->GetOutputPinLabelAlias()
369 Записывает в OriginatingGenerationCount значение InDataProvider->GetGenerationCounter()
370 Записывает в bSingleData значение InDataProvider->GetSingleData()
371 Записывает в DataProviderWeakPtr_GT значение InDataProvider
372 Записывает в PinDesc значение InDataProvider->GetPinDescription()
```

<a id="sym-563425"></a>

## FPCGTextureDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 375 · function

```
bool FPCGTextureDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 375–406

```
377 Объявляет — FString* ReasonPtr = nullptr;
378 Ветка препроцессора — #if !NO_LOGGING
379   Объявляет — FString Reason;
380   Записывает в ReasonPtr значение &Reason
383 Перебор — for (const FPCGTextureBindingInfo& BindingInfo : BindingInfos)
385   Если (!BindingInfo.IsValid(ReasonPtr))
387     Вызывает UE_LOGF(LogPCG, Warning, "FPCGTextureDataProviderProxy invalid due to invalid texture binding.")
388     Если (ReasonPtr)
390       Вызывает UE_LOGF(LogPCG, Warning, "FPCGTextureDataProviderProxy: %ls.", **ReasonPtr)
392     Возвращает false
396 Перебор — for (const FPCGTextureInfo& TextureInfo : TextureInfos)
398   Если (!BindingInfos.IsValidIndex(TextureInfo.BindingIndex) || TextureInfo.SliceIndex < 0)
400     Вызывает UE_LOGF(LogPCG, Warning, "FPCGTextureDataProviderProxy invalid due to invalid binding indices.")
401     Возвращает false
405 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-563426"></a>

## FPCGTextureDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 408 · function

```
void FPCGTextureDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 408–444

```
410 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
411 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
413   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
415   Записывает в Parameters.Sampler значение (!BindingInfos.IsEmpty() && BindingInfos[0].Filter == EPCGTextureFilter::Point) ? TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI() : TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
418   Записывает в Parameters.NumTextureInfos значение TextureInfos.Num()
419   Записывает в Parameters.TextureInfos значение TextureInfosBufferSRV
421   Цикл — for (int BindingIndex = 0; BindingIndex < PCGTextureDataInterfaceConstants::MAX_NUM_SRV_BINDINGS; ++BindingIndex)
423     Записывает в Parameters.Texture[BindingIndex] значение TextureSRV[BindingIndex]
424     Записывает в Parameters.TextureArray[BindingIndex] значение TextureArraySRV[BindingIndex]
426     Если (BindingIndex < BindingInfos.Num())
428       Объявляет — const FTransform& Transform = BindingInfos[BindingIndex].Transform;
429       Записывает в Parameters.TextureTransforms[BindingIndex] значение FMatrix44f(Transform.ToMatrixWithScale()).GetTransposed()
430       Записывает в Parameters.TextureInverseTransforms[BindingIndex] значение !FMath::IsNearlyZero(Transform.GetDeterminant()) ? FMatrix44f(Transform.ToInverseMatrixWithScale()).GetTransposed() : FMatrix44f::Identity
432     Иначе
434       Записывает в Parameters.TextureTransforms[BindingIndex] значение FMatrix44f::Identity
435       Записывает в Parameters.TextureInverseTransforms[BindingIndex] значение FMatrix44f::Identity
439   Цикл — for (int BindingIndex = 0; BindingIndex < PCGTextureDataInterfaceConstants::MAX_NUM_UAV_BINDINGS; ++BindingIndex)
441     Записывает в Parameters.TextureUAV[BindingIndex] значение TextureUAV[BindingIndex]
```

<a id="sym-563427"></a>

## FPCGTextureDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 446 · function

```
void FPCGTextureDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 446–453

```
448 Вызывает LLM_SCOPE_BYTAG(PCG)
450 Вызывает CreateDefaultTextures(GraphBuilder)
451 Вызывает CreateTextures(GraphBuilder)
452 Вызывает PackTextureInfos(GraphBuilder)
```

<a id="sym-563428"></a>

## FPCGTextureDataProviderProxy::CreateDefaultTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 455 · function

```
void FPCGTextureDataProviderProxy::CreateDefaultTextures(FRDGBuilder & GraphBuilder)
```

AST · строки 455–476

```
457 Объявляет — FRDGTextureRef DummyTextureForSRV = GSystemTextures.GetDefaultTexture2D(GraphBuilder, EPixelFormat::PF_G8, 0.0f);
458 Объявляет — FRDGTextureRef DummyTextureArrayForSRV = GSystemTextures.GetDefaultTexture(GraphBuilder, ETextureDimension::Texture2DArray, EPixelFormat::PF_G8, 0.0f);
460 Объявляет — FRDGTextureRef DummyTextureForUAV = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D(FIntPoint(1, 1), PF_G8, FClearValueBinding::Black, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV), TEXT("PCGTextureDI_DummyTextureForUAV"));
466 Цикл — for (int BindingIndex = 0; BindingIndex < PCGTextureDataInterfaceConstants::MAX_NUM_SRV_BINDINGS; ++BindingIndex)
468   Записывает в TextureSRV[BindingIndex] значение GraphBuilder.CreateSRV(DummyTextureForSRV)
469   Записывает в TextureArraySRV[BindingIndex] значение GraphBuilder.CreateSRV(DummyTextureArrayForSRV)
472 Цикл — for (int BindingIndex = 0; BindingIndex < PCGTextureDataInterfaceConstants::MAX_NUM_UAV_BINDINGS; ++BindingIndex)
474   Записывает в TextureUAV[BindingIndex] значение GraphBuilder.CreateUAV(DummyTextureForUAV)
```

<a id="sym-563429"></a>

## FPCGTextureDataProviderProxy::CreateTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 478 · function

```
void FPCGTextureDataProviderProxy::CreateTextures(FRDGBuilder & GraphBuilder)
```

AST · строки 478–550

```
480 Объявляет — FRDGTextureRef ExportableTextures[PCGTextureDataInterfaceConstants::MAX_NUM_UAV_BINDINGS] = {};
482 Цикл — for (int BindingIndex = 0; BindingIndex < BindingInfos.Num(); ++BindingIndex)
484   Объявляет — FRDGTextureRef Texture = nullptr;
485   Объявляет — bool bCanCreateUAV = false;
487   Если (BindingInfos[BindingIndex].ResourceType == EPCGTextureResourceType::TextureObject && BindingInfos[BindingIndex].Texture)
489     Записывает в Texture значение GraphBuilder.RegisterExternalTexture(CreateRenderTarget(BindingInfos[BindingIndex].Texture, TEXT("PCGTextureDI_RenderTarget")))
491   Иначе
491     Если (BindingInfos[BindingIndex].ResourceType == EPCGTextureResourceType::ExportedTexture && BindingInfos[BindingIndex].ExportedTexture)
493       Записывает в Texture значение GraphBuilder.RegisterExternalTexture(BindingInfos[BindingIndex].ExportedTexture)
495     Иначе
495       Если (BindingIndex < PCGTextureDataInterfaceConstants::MAX_NUM_UAV_BINDINGS)
497         Записывает в Texture значение GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( BindingInfos[BindingIndex].Size, BindingInfos[BindingIndex].Format, FClearValueBinding::Black, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV), TEXT("PCGTextureDI_UAV"))
505         Записывает в bCanCreateUAV значение true
506         Записывает в ExportableTextures[BindingIndex] значение Texture
509   Если (!Texture)
511     Переходит к следующей итерации — continue;
514   Если (BindingInfos[BindingIndex].Dimension == ETextureDimension::Texture2D)
516     Записывает в TextureSRV[BindingIndex] значение GraphBuilder.CreateSRV(Texture)
518     Если (bCanCreateUAV)
520       Записывает в TextureUAV[BindingIndex] значение GraphBuilder.CreateUAV(Texture)
523   Иначе
523     Если (BindingInfos[BindingIndex].Dimension == ETextureDimension::Texture2DArray)
525       Записывает в TextureArraySRV[BindingIndex] значение GraphBuilder.CreateSRV(Texture)
527     Иначе
529       Вызывает checkNoEntry()
533 Если (ExportMode != EPCGExportMode::NoExport)
535   Объявляет — TArray<TRefCountPtr<IPooledRenderTarget>> ExportedTextures;
537   Перебор — for (const FPCGTextureInfo& TextureInfo : TextureInfos)
539     Если (ensure(TextureInfo.BindingIndex >= 0 && TextureInfo.BindingIndex < PCGTextureDataInterfaceConstants::MAX_NUM_UAV_BINDINGS))
541       Если (FRDGTextureRef ExportableTexture = ExportableTextures[TextureInfo.BindingIndex])
543         Вызывает ExportedTextures.Add(GraphBuilder.ConvertToExternalTexture(ExportableTexture))
548   Вызывает ExportTextureUAVs(ExportedTextures)
```

<a id="sym-563430"></a>

## FPCGTextureDataProviderProxy::ExportTextureUAVs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 552 · function

```
void FPCGTextureDataProviderProxy::ExportTextureUAVs(const TArray<TRefCountPtr<IPooledRenderTarget>> & ExportedTextures)
```

AST с фрагментами · строки 552–614

```
554 Вызывает LLM_SCOPE_BYTAG(PCG)
557 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ExportedTextures=ExportedTextures, DataProviderWeakPtr=DataProviderWeakPtr_GT, PinDesc=PinDesc, OutputPinLabel=OutputPinLabel, ExportMode=ExportMode, OutputPinLabelAlias=OutputPinLabelAlias, GenerationCount=OriginatingGenerationCount]() { LLM_SCOPE_BYTAG(PCG); // Obtain objects. No ensures added because a graph cancellation could feasibly destroy some or all of these. UPCGTextureDataProvider* DataProvider = DataProviderWeakPtr.Get(); if (!DataProvider) { UE_LOGF(LogPCG, Error, "Could not resolve UPCGTextureDataProvider object to pass back buffer handle."); return; } if (DataProvider->GetGenerationCounter() != GenerationCount) { return; } if (DataProvider->bInitializeFromDataCollection) { DataProvider->OnDataExported_GameThread().Broadcast(); return; } if (!ensure(PinDesc)) { return; } if (UPCGDataBinding* Binding = DataProvider->GetDataBinding()) { const TArray<FPCGTextureInfo>& TextureInfos_GT = DataProvider->GetTextureInfos(); const TArray<FPCGTextureBindingInfo>& BindingInfos_GT = DataProvider->GetBindingInfos(); for (int TextureDataIndex = 0; TextureDataIndex < TextureInfos_GT.Num(); ++TextureDataIndex) { const FPCGTextureInfo& TextureInfo = TextureInfos_GT[TextureDataIndex]; check(ExportedTextures.IsValidIndex(TextureDataIndex)); check(PinDesc->GetDataDescriptions().IsValidIndex(TextureDataIndex)) check(BindingInfos_GT.IsValidIndex(TextureInfo.BindingIndex)); const FPCGTextureBindingInfo& BindingInfo = BindingInfos_GT[TextureInfo.BindingIndex]; const FTransform TextureTransform = BindingInfos_GT[TextureInfo.BindingIndex].Transform; const FVector::FReal XSize = 2.0 * TextureTransform.GetScale3D().X; const FVector::FReal YSize = 2.0 * TextureTransform.GetScale3D().Y; const FVector2D TexelSize = FVector2D(XSize, YSize) / BindingInfo.Size; UPCGTextureData* ExportedData = NewObject<UPCGTextureData>(); ExportedData->TexelSize = TexelSize.GetMin(); ExportedData->Initialize(ExportedTextures[TextureDataIndex], TextureInfo.SliceIndex, TextureTransform); // @todo_pcg: Binding is doing a lot of work. Could store a context handle in the data provider instead? Binding->ReceiveDataFromGPU_GameThread(ExportedData, DataProvider->GetProducerSettings(), ExportMode, OutputPinLabel, OutputPinLabelAlias, PinDesc->GetDataDescriptions()[TextureDataIndex]); } } DataProvider->OnDataExported_GameThread().Broadcast(); })
```

<a id="sym-563431"></a>

## FPCGTextureDataProviderProxy::ExportTextureUAVs::__anon6c4ac8920102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 558 · function

```
FPCGTextureDataProviderProxy::ExportTextureUAVs::__anon6c4ac8920102()
```

Лямбда AST с фрагментами · строки 558–613

```
557 Захват лямбды — [ExportedTextures=ExportedTextures, DataProviderWeakPtr=DataProviderWeakPtr_GT, PinDesc=PinDesc, OutputPinLabel=OutputPinLabel, ExportMode=ExportMode, OutputPinLabelAlias=OutputPinLabelAlias, GenerationCount=OriginatingGenerationCount]
559 Вызывает LLM_SCOPE_BYTAG(PCG)
562 Объявляет — UPCGTextureDataProvider* DataProvider = DataProviderWeakPtr.Get();
563 Если (!DataProvider)
565   Вызывает UE_LOGF(LogPCG, Error, "Could not resolve UPCGTextureDataProvider object to pass back buffer handle.")
566   Завершает вызов без значения
569 Если (DataProvider->GetGenerationCounter() != GenerationCount)
571   Завершает вызов без значения
574 Если (DataProvider->bInitializeFromDataCollection)
576   Вызывает DataProvider->OnDataExported_GameThread().Broadcast()
577   Завершает вызов без значения
580 Если (!ensure(PinDesc))
582   Завершает вызов без значения
585 Если (UPCGDataBinding* Binding = DataProvider->GetDataBinding())
587   Объявляет — const TArray<FPCGTextureInfo>& TextureInfos_GT = DataProvider->GetTextureInfos();
588   Объявляет — const TArray<FPCGTextureBindingInfo>& BindingInfos_GT = DataProvider->GetBindingInfos();
590   Цикл — for (int TextureDataIndex = 0; TextureDataIndex < TextureInfos_GT.Num(); ++TextureDataIndex)
592     Объявляет — const FPCGTextureInfo& TextureInfo = TextureInfos_GT[TextureDataIndex];
593     Вызывает check(ExportedTextures.IsValidIndex(TextureDataIndex))
594     Вызывает check(PinDesc->GetDataDescriptions().IsValidIndex(TextureDataIndex))
595     Вызывает check(BindingInfos_GT.IsValidIndex(TextureInfo.BindingIndex))
597     Объявляет — const FPCGTextureBindingInfo& BindingInfo = BindingInfos_GT[TextureInfo.BindingIndex];
598     Объявляет — const FTransform TextureTransform = BindingInfos_GT[TextureInfo.BindingIndex].Transform;
599     Объявляет — const FVector::FReal XSize = 2.0 * TextureTransform.GetScale3D().X;
600     Объявляет — const FVector::FReal YSize = 2.0 * TextureTransform.GetScale3D().Y;
601     Объявляет — const FVector2D TexelSize = FVector2D(XSize, YSize) / BindingInfo.Size;
603     Объявляет — UPCGTextureData* ExportedData = NewObject<UPCGTextureData>();
604     Записывает в ExportedData->TexelSize значение TexelSize.GetMin()
605     Вызывает ExportedData->Initialize(ExportedTextures[TextureDataIndex], TextureInfo.SliceIndex, TextureTransform)
608     Вызывает Binding->ReceiveDataFromGPU_GameThread(ExportedData, DataProvider->GetProducerSettings(), ExportMode, OutputPinLabel, OutputPinLabelAlias, PinDesc->GetDataDescriptions()[TextureDataIndex])
612 Вызывает DataProvider->OnDataExported_GameThread().Broadcast()
```

<a id="sym-563432"></a>

## FPCGTextureDataProviderProxy::PackTextureInfos

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.cpp, строка 616 · function

```
void FPCGTextureDataProviderProxy::PackTextureInfos(FRDGBuilder & GraphBuilder)
```

AST · строки 616–660

```
632 Если (!TextureInfos.IsEmpty())
634   Объявляет — const FRDGBufferDesc TextureInfosDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(FUintVector4), TextureInfos.Num() * 2);
636   Объявляет — FRDGBufferRef TextureInfosBuffer = GraphBuilder.CreateBuffer(TextureInfosDesc, TEXT("PCGTextureDI_InfosBuffer"));
637   Записывает в TextureInfosBufferSRV значение GraphBuilder.CreateSRV(TextureInfosBuffer)
639   Объявляет — TArray<FUintVector4> TextureInfosPackedData;
640   Вызывает TextureInfosPackedData.SetNumUninitialized(TextureInfos.Num() * 2)
642   Цикл — for (int TextureInfoIndex = 0; TextureInfoIndex < TextureInfos.Num(); ++TextureInfoIndex)
644     Объявляет — const FPCGTextureInfo& TextureInfo = TextureInfos[TextureInfoIndex];
645     Объявляет — const FPCGTextureBindingInfo& BindingInfo = BindingInfos[TextureInfo.BindingIndex];
646     Объявляет — const FVector& TextureWorldScale = BindingInfo.Transform.GetScale3D();
647     Объявляет — const float TexelWorldSizeX = BindingInfo.Size.X != 0 ? (TextureWorldScale.X * 2.0) / BindingInfo.Size.X : 0.0f;
648     Объявляет — const float TexelWorldSizeY = BindingInfo.Size.Y != 0 ? (TextureWorldScale.Y * 2.0) / BindingInfo.Size.Y : 0.0f;
650     Записывает в TextureInfosPackedData[TextureInfoIndex * 2 + 0] значение FUintVector4(TextureInfo.BindingIndex, TextureInfo.SliceIndex, static_cast<uint32>(BindingInfo.Dimension), BindingInfo.NumMips)
651     Записывает в TextureInfosPackedData[TextureInfoIndex * 2 + 1] значение FUintVector4(BindingInfo.Size.X, BindingInfo.Size.Y, FMath::AsUInt(TexelWorldSizeX), FMath::AsUInt(TexelWorldSizeY))
654   Вызывает GraphBuilder.QueueBufferUpload(TextureInfosBuffer, MakeArrayView(TextureInfosPackedData))
656 Иначе
658   Записывает в TextureInfosBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FUintVector4))))
```

<a id="sym-563433"></a>

## UPCGTextureDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 37 · function

```
TCHAR const * UPCGTextureDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("PCGTexture")
```

<a id="sym-563434"></a>

## UPCGTextureDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 38 · prototype

```
void UPCGTextureDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563410)

<a id="sym-563435"></a>

## UPCGTextureDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 39 · prototype

```
void UPCGTextureDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563411)

<a id="sym-563436"></a>

## UPCGTextureDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 40 · prototype

```
void UPCGTextureDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563437"></a>

## UPCGTextureDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 41 · prototype

```
TCHAR const * UPCGTextureDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563413)

<a id="sym-563438"></a>

## UPCGTextureDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 42 · prototype

```
void UPCGTextureDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563414)

<a id="sym-563439"></a>

## UPCGTextureDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 43 · prototype

```
void UPCGTextureDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563415)

<a id="sym-563440"></a>

## UPCGTextureDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 44 · prototype

```
void UPCGTextureDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563416)

<a id="sym-563441"></a>

## UPCGTextureDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 45 · prototype

```
UComputeDataProvider * UPCGTextureDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563417)

<a id="sym-563442"></a>

## UPCGTextureDataInterface::SetInitializeFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 48 · function

```
void UPCGTextureDataInterface::SetInitializeFromDataCollection(bool bInInitializeFromDataCollection)
```

Выполняет присваивание bInitializeFromDataCollection из bInInitializeFromDataCollection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bInitializeFromDataCollection значение bInInitializeFromDataCollection
```

<a id="sym-563443"></a>

## UPCGTextureDataInterface::GetInitializeFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 49 · function

```
bool UPCGTextureDataInterface::GetInitializeFromDataCollection() const
```

AST · строки 49–49

```
49 Возвращает bInitializeFromDataCollection
```

<a id="sym-563444"></a>

## UPCGTextureDataInterface::SetSingleData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 51 · function

```
void UPCGTextureDataInterface::SetSingleData(bool bInSingleData)
```

Выполняет присваивание bSingleData из bInSingleData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в bSingleData значение bInSingleData
```

<a id="sym-563445"></a>

## UPCGTextureDataInterface::GetSingleData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 52 · function

```
bool UPCGTextureDataInterface::GetSingleData() const
```

AST · строки 52–52

```
52 Возвращает bSingleData
```

<a id="sym-563446"></a>

## UPCGTextureDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 74 · prototype

```
void UPCGTextureDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563418)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563447"></a>

## UPCGTextureDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 75 · prototype

```
FComputeDataProviderRenderProxy * UPCGTextureDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563419)

<a id="sym-563448"></a>

## UPCGTextureDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 76 · prototype

```
void UPCGTextureDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563420)

<a id="sym-563449"></a>

## UPCGTextureDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 80 · prototype

```
bool UPCGTextureDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563421)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-563450"></a>

## UPCGTextureDataProvider::GetBindingInfos

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 83 · function

```
const TArray<FPCGTextureBindingInfo> & UPCGTextureDataProvider::GetBindingInfos() const
```

Границы Ctags · строки 83–83

```
83 Возвращает BindingInfos
```

<a id="sym-563451"></a>

## UPCGTextureDataProvider::GetTextureInfos

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 84 · function

```
const TArray<FPCGTextureInfo> & UPCGTextureDataProvider::GetTextureInfos() const
```

Границы Ctags · строки 84–84

```
84 Возвращает TextureInfos
```

<a id="sym-563452"></a>

## UPCGTextureDataProvider::GetSingleData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 85 · function

```
bool UPCGTextureDataProvider::GetSingleData() const
```

AST · строки 85–85

```
85 Возвращает bSingleData
```

<a id="sym-563453"></a>

## UPCGTextureDataProvider::BuildInfosFromDataCollection

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 88 · prototype

```
void UPCGTextureDataProvider::BuildInfosFromDataCollection(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563422)

<a id="sym-563454"></a>

## UPCGTextureDataProvider::BuildInfosFromDataDescription

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 89 · prototype

```
void UPCGTextureDataProvider::BuildInfosFromDataDescription(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563423)

<a id="sym-563455"></a>

## FPCGTextureDataProviderProxy::FPCGTextureDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 101 · prototype

```
FPCGTextureDataProviderProxy::FPCGTextureDataProviderProxy(TWeakObjectPtr<UPCGTextureDataProvider> InDataProvider)
```

[Разбор связанной реализации](symbols-0564.md#sym-563424)

<a id="sym-563456"></a>

## FPCGTextureDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 104 · prototype

```
bool FPCGTextureDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563425)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563457"></a>

## FPCGTextureDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 105 · prototype

```
void FPCGTextureDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563426)

<a id="sym-563458"></a>

## FPCGTextureDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 106 · prototype

```
void FPCGTextureDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563427)

<a id="sym-563459"></a>

## FPCGTextureDataProviderProxy::CreateDefaultTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 109 · prototype

```
void FPCGTextureDataProviderProxy::CreateDefaultTextures(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0564.md#sym-563428)

<a id="sym-563460"></a>

## FPCGTextureDataProviderProxy::CreateTextures

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 110 · prototype

```
void FPCGTextureDataProviderProxy::CreateTextures(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0564.md#sym-563429)

<a id="sym-563461"></a>

## FPCGTextureDataProviderProxy::ExportTextureUAVs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 111 · prototype

```
void FPCGTextureDataProviderProxy::ExportTextureUAVs(const TArray<TRefCountPtr<IPooledRenderTarget>> & ExportedTextures)
```

[Разбор связанной реализации](symbols-0564.md#sym-563430)

<a id="sym-563462"></a>

## FPCGTextureDataProviderProxy::PackTextureInfos

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureDataInterface.h, строка 112 · prototype

```
void FPCGTextureDataProviderProxy::PackTextureInfos(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0564.md#sym-563432)

<a id="sym-563463"></a>

## FPCGTextureBindingInfo::FPCGTextureBindingInfo

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.cpp, строка 11 · function

```
FPCGTextureBindingInfo::FPCGTextureBindingInfo(const UPCGTexture2DSingleBaseData * InTextureData)
```

AST · строки 11–34

```
13 Вызывает check(InTextureData)
15 Записывает в ResourceType значение InTextureData->GetTextureResourceType()
16 Записывает в Texture значение InTextureData->GetTextureRHI()
17 Записывает в ExportedTexture значение InTextureData->GetRefCountedTexture()
18 Записывает в Transform значение InTextureData->GetTransform()
19 Записывает в Filter значение InTextureData->Filter
21 Если (Texture.IsValid())
23   Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
24   Записывает в Size значение Desc.Extent
25   Записывает в ArraySize значение Desc.ArraySize
26   Записывает в Dimension значение Desc.Dimension
27   Записывает в Format значение Desc.Format
28   Записывает в NumMips значение Desc.NumMips
30 Иначе
32   Вызывает UE_LOGF(LogPCG, Error, "PCGTextureDataInterface: Texture data '%ls' has an invalid texture.", InTextureData ? *InTextureData->GetName() : TEXT("NULL"))
```

<a id="sym-563464"></a>

## FPCGTextureBindingInfo::FPCGTextureBindingInfo

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.cpp, строка 36 · function

```
FPCGTextureBindingInfo::FPCGTextureBindingInfo(const UPCGTexture2DArrayData * InTextureData)
```

AST · строки 36–59

```
38 Вызывает check(InTextureData)
40 Записывает в ResourceType значение InTextureData->GetResourceType()
41 Записывает в Texture значение InTextureData->GetRHI()
42 Записывает в ExportedTexture значение InTextureData->GetRefCountedTexture()
43 Записывает в Filter значение InTextureData->GetFilter()
44 Записывает в Transform значение InTextureData->GetTransform()
46 Если (Texture.IsValid())
48   Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
49   Записывает в Size значение Desc.Extent
50   Записывает в ArraySize значение Desc.ArraySize
51   Записывает в Dimension значение Desc.Dimension
52   Записывает в Format значение Desc.Format
53   Записывает в NumMips значение Desc.NumMips
55 Иначе
57   Вызывает UE_LOGF(LogPCG, Error, "PCGTexture2DArrayDataInterface: Texture2DArray data '%ls' has an invalid texture.", InTextureData ? *InTextureData->GetName() : TEXT("NULL"))
```

<a id="sym-563465"></a>

## FPCGTextureBindingInfo::FPCGTextureBindingInfo

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.cpp, строка 61 · function

```
FPCGTextureBindingInfo::FPCGTextureBindingInfo(const FPCGDataDesc & InDataDesc)
```

AST · строки 61–70

```
63 Записывает в Size значение FIntPoint(FMath::Max(InDataDesc.GetElementCount().X, 1), FMath::Max(InDataDesc.GetElementCount().Y, 1))
64 Записывает в ArraySize значение InDataDesc.GetTextureArraySize()
65 Записывает в Dimension значение InDataDesc.GetType().IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()) ? ETextureDimension::Texture2DArray : ETextureDimension::Texture2D
66 Записывает в Format значение PCGComputeHelpers::GetPixelFormatFromPCGRenderTargetFormat(InDataDesc.GetRenderTargetFormat())
67 Записывает в Filter значение InDataDesc.GetTextureFilter()
68 Записывает в Transform значение InDataDesc.GetTextureTransform()
69 Записывает в NumMips значение InDataDesc.GetTextureNumMips()
```

<a id="sym-563466"></a>

## FPCGTextureBindingInfo::operator ==

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.cpp, строка 72 · function

```
bool FPCGTextureBindingInfo::operator ==(const FPCGTextureBindingInfo & Other) const
```

AST · строки 72–84

```
74 Возвращает ResourceType == Other.ResourceType && Texture == Other.Texture && ExportedTexture == Other.ExportedTexture && Size == Other.Size && ArraySize == Other.ArraySize && NumMips == Other.NumMips && Dimension == Other.Dimension && Format == Other.Format && Filter == Other.Filter && Transform.Equals(Other.Transform)
```

<a id="sym-563467"></a>

## FPCGTextureBindingInfo::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.cpp, строка 86 · function

```
bool FPCGTextureBindingInfo::IsValid(FString * OutInvalidReason) const
```

AST · строки 86–137

```
88 Объявляет — const int32 MaxTextureDimension = GetMax2DTextureDimension();
89 Объявляет — const int32 MaxTextureArrayLayers = GetMaxTextureArrayLayers();
91 Если (ResourceType == EPCGTextureResourceType::Invalid)
93   Если (OutInvalidReason)
95     Записывает в *OutInvalidReason значение TEXT("ResourceType is Invalid")
97   Возвращает false
100 Если (Size.X <= 0 || Size.Y <= 0)
102   Если (OutInvalidReason)
104     Записывает в *OutInvalidReason значение FString::Format(TEXT("Size ({0}) has zero or negative component (binding may not have been populated)"), { Size.ToString() })
106   Возвращает false
109 Если (Size.X > MaxTextureDimension || Size.Y > MaxTextureDimension)
111   Если (OutInvalidReason)
113     Записывает в *OutInvalidReason значение FString::Format(TEXT("Size ({0}) exceeds platform MaxTextureDimension ({1})"), { Size.ToString(), MaxTextureDimension })
115   Возвращает false
118 Если (Dimension == ETextureDimension::Texture2DArray && (ArraySize <= 0 || (int32)ArraySize > MaxTextureArrayLayers))
120   Если (OutInvalidReason)
122     Записывает в *OutInvalidReason значение FString::Format(TEXT("Texture2DArray ArraySize ({0}) out of valid range [1, {1}]"), { ArraySize, MaxTextureArrayLayers })
124   Возвращает false
127 Если (NumMips <= 0 || NumMips > MAX_TEXTURE_MIP_COUNT)
129   Если (OutInvalidReason)
131     Записывает в *OutInvalidReason значение FString::Format(TEXT("NumMips ({0}) out of valid range [1, {1}]"), { NumMips, MAX_TEXTURE_MIP_COUNT })
133   Возвращает false
136 Возвращает true
```

<a id="sym-563468"></a>

## FPCGTextureBindingInfo::FPCGTextureBindingInfo

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.h, строка 13 · prototype

```
FPCGTextureBindingInfo::FPCGTextureBindingInfo()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-563469"></a>

## FPCGTextureBindingInfo::FPCGTextureBindingInfo

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.h, строка 14 · prototype

```
FPCGTextureBindingInfo::FPCGTextureBindingInfo(const UPCGTexture2DSingleBaseData * InTextureData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563463)

<a id="sym-563470"></a>

## FPCGTextureBindingInfo::FPCGTextureBindingInfo

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.h, строка 15 · prototype

```
FPCGTextureBindingInfo::FPCGTextureBindingInfo(const UPCGTexture2DArrayData * InTextureData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563464)

<a id="sym-563471"></a>

## FPCGTextureBindingInfo::FPCGTextureBindingInfo

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.h, строка 16 · prototype

```
FPCGTextureBindingInfo::FPCGTextureBindingInfo(const FPCGDataDesc & InDataDesc)
```

[Разбор связанной реализации](symbols-0564.md#sym-563465)

<a id="sym-563472"></a>

## FPCGTextureBindingInfo::operator ==

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.h, строка 17 · prototype

```
bool FPCGTextureBindingInfo::operator ==(const FPCGTextureBindingInfo & Other) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563466)

<a id="sym-563473"></a>

## FPCGTextureBindingInfo::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGTextureInfo.h, строка 18 · prototype

```
bool FPCGTextureBindingInfo::IsValid(FString * OutInvalidReason=nullptr) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563467)

<a id="sym-563474"></a>

## UPCGVirtualTextureDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 27 · function

```
void UPCGVirtualTextureDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 27–42

```
29 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SampleVirtualTexture")) .AddParam(EShaderFundamentalType::Uint) // InDataIndex .AddParam(EShaderFundamentalType::Float, 3) // InWorldPos .AddParam(EShaderFundamentalType::Bool, 0, 0, EShaderParamModifier::Out) // bOutInsideVolume .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out) // OutBaseColor .AddParam(EShaderFundamentalType::Float, 0, 0, EShaderParamModifier::Out) // OutSpecular .AddParam(EShaderFundamentalType::Float, 0, 0, EShaderParamModifier::Out) // OutRoughness .AddParam(EShaderFundamentalType::Float, 0, 0, EShaderParamModifier::Out) // OutWorldHeight .AddParam(EShaderFundamentalType::Float, 3, 0, EShaderParamModifier::Out) // OutNormal .AddParam(EShaderFundamentalType::Float, 0, 0, EShaderParamModifier::Out) // OutDisplacement .AddParam(EShaderFundamentalType::Float, 0, 0, EShaderParamModifier::Out) // OutMask .AddParam(EShaderFundamentalType::Float, 4, 0, EShaderParamModifier::Out)
```

<a id="sym-563475"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 61 · function

```
SHADER_PARAMETER(uint32,NumVirtualTextures)
```

Границы Ctags · строки 61–68

```
67 Вызывает InOutBuilder.AddNestedStruct<FPCGVirtualTextureDataInterfaceParameters>(UID)
```

<a id="sym-563476"></a>

## UPCGVirtualTextureDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 72 · function

```
TCHAR const * UPCGVirtualTextureDataInterface::GetShaderVirtualPath() const
```

AST · строки 72–75

```
74 Возвращает TemplateFilePath
```

<a id="sym-563477"></a>

## UPCGVirtualTextureDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 77 · function

```
void UPCGVirtualTextureDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 77–82

```
79 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
80 Вызывает GetShaderFileHash(TEXT("/Engine/Private/VirtualTextureCommon.ush"), EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
81 Вызывает GetShaderFileHash(TEXT("/Plugin/PCG/Private/PCGVirtualTextureCommon.ush"), EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-563478"></a>

## UPCGVirtualTextureDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 84 · function

```
void UPCGVirtualTextureDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 84–96

```
86 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
91 Объявляет — FString TemplateFile;
92 Если (ensure(LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)))
94   Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-563479"></a>

## UPCGVirtualTextureDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 98 · function

```
void UPCGVirtualTextureDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

AST · строки 98–104

```
100 Вызывает Super::GetDefines(OutDefinitionSet)
102 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_MAX_NUM_BINDINGS"), FString::FromInt(PCGVirtualTextureDIConstants::MAX_NUM_BINDINGS)))
103 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_MAX_NUM_LAYERS"), FString::FromInt(PCGVirtualTextureDIConstants::MAX_NUM_LAYERS)))
```

<a id="sym-563480"></a>

## UPCGVirtualTextureDataInterface::GetPermutations

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 106 · function

```
void UPCGVirtualTextureDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

Передаёт управление OutPermutationVector.AddPermutation с аргументами EnableMultipleVirtualTexturePermutationName, /*NumValues=*/2. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает OutPermutationVector.AddPermutation(EnableMultipleVirtualTexturePermutationName, /*NumValues=*/2)
```

<a id="sym-563481"></a>

## UPCGVirtualTextureDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 111 · function

```
UComputeDataProvider * UPCGVirtualTextureDataInterface::CreateDataProvider() const
```

AST · строки 111–114

```
113 Возвращает NewObject<UPCGVirtualTextureDataProvider>()
```

<a id="sym-563482"></a>

## UPCGVirtualTextureDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 116 · function

```
void UPCGVirtualTextureDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 116–162

```
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGVirtualTextureDataProvider::Initialize)
120 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
122 Объявляет — const UPCGVirtualTextureDataInterface* DataInterface = CastChecked<UPCGVirtualTextureDataInterface>(InDataInterface);
123 Объявляет — UPCGDataBinding* Binding = CastChecked<UPCGDataBinding>(InBinding);
124 Объявляет — const IPCGGraphExecutionSource* Source = Cast<IPCGGraphExecutionSource>(Binding->GetExecutionSource());
127 Вызывает check(!DataInterface->GetDownstreamInputPinLabelAliases().IsEmpty())
128 Объявляет — const TArray<FPCGTaggedData> InputTaggedData = Binding->GetInputDataCollection().GetInputsByPin(DataInterface->GetDownstreamInputPinLabelAliases()[0]);
131 Если (!Source || !Source->GetExecutionState().IsManagedByRuntimeGenSystem())
133   Вызывает UE_LOGF(LogPCG, Error, "Virtual texture data interface on pin '%ls' failed to initialize. Virtual texture sampling is only supported for runtime generation.", *GetDownstreamInputPinLabelAliases()[0].ToString())
135   Завершает вызов без значения
138 Перебор — for (const FPCGTaggedData& TaggedData : InputTaggedData)
140   Объявляет — const UPCGVirtualTextureData* VirtualTextureData = Cast<UPCGVirtualTextureData>(TaggedData.Data);
142   Если (!ensure(VirtualTextureData))
144     Вызывает UE_LOGF(LogPCG, Error, "Virtual texture data interface on pin '%ls' receieved unsupported data type: '%ls'", *GetDownstreamInputPinLabelAliases()[0].ToString(), TaggedData.Data ? *TaggedData.Data->GetName() : TEXT("NULL"))
147     Переходит к следующей итерации — continue;
150   Если (VirtualTextures.Num() < PCGVirtualTextureDIConstants::MAX_NUM_BINDINGS)
152     Вызывает VirtualTextures.Add(VirtualTextureData->GetRuntimeVirtualTexture())
154   Иначе
156     Вызывает UE_LOGF(LogPCG, Warning, "Texture data interface on pin '%ls' received too many textures to bind. Only the first %d textures will be bound.", *GetDownstreamInputPinLabelAliases()[0].ToString(), PCGVirtualTextureDIConstants::MAX_NUM_BINDINGS)
159     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-563483"></a>

## UPCGVirtualTextureDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 164 · function

```
FComputeDataProviderRenderProxy * UPCGVirtualTextureDataProvider::GetRenderProxy()
```

AST · строки 164–167

```
166 Возвращает new FPCGVirtualTextureDataProviderProxy(VirtualTextures)
```

<a id="sym-563484"></a>

## UPCGVirtualTextureDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 169 · function

```
void UPCGVirtualTextureDataProvider::Reset()
```

AST · строки 169–174

```
171 Вызывает Super::Reset()
173 Вызывает VirtualTextures.Empty()
```

<a id="sym-563485"></a>

## FPCGVirtualTextureDataProviderProxy::FPCGVirtualTextureDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 176 · function

```
FPCGVirtualTextureDataProviderProxy::FPCGVirtualTextureDataProviderProxy(const TArray<TObjectPtr<const URuntimeVirtualTexture>> & InVirtualTextures)
```

AST · строки 176–182

```
178 Перебор — for (const TObjectPtr<const URuntimeVirtualTexture>& VirtualTexture : InVirtualTextures)
180   Вызывает VirtualTextures.Add(VirtualTexture)
```

<a id="sym-563486"></a>

## FPCGVirtualTextureDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 184 · function

```
void FPCGVirtualTextureDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 184–211

```
186 Цикл — for (int32 BindingIndex = 0; BindingIndex < PCGVirtualTextureDIConstants::MAX_NUM_BINDINGS; ++BindingIndex)
188   Записывает в MaterialTypes[BindingIndex] значение ERuntimeVirtualTextureMaterialType::Count
191 Цикл — for (int32 VirtualTextureIndex = 0; VirtualTextureIndex < VirtualTextures.Num(); ++VirtualTextureIndex)
193   Если (TStrongObjectPtr<const URuntimeVirtualTexture> VirtualTexture = VirtualTextures[VirtualTextureIndex].Pin())
195     Объявляет — const ERuntimeVirtualTextureMaterialType MaterialType = VirtualTexture->GetMaterialType();
196     Записывает в MaterialTypes[VirtualTextureIndex] значение MaterialType
198     Вызывает PageTables[VirtualTextureIndex].Initialize(VirtualTexture.Get())
200     Объявляет — const int32 NumVirtualTextureLayers = FMath::Min(URuntimeVirtualTexture::GetLayerCount(MaterialType), PCGVirtualTextureDIConstants::MAX_NUM_LAYERS);
201     Объявляет — const int32 PackedLayerBaseIndex = VirtualTextureIndex * PCGVirtualTextureDIConstants::MAX_NUM_LAYERS;
203     Цикл — for (int32 LayerIndex = 0; LayerIndex < NumVirtualTextureLayers; ++LayerIndex)
205       Объявляет — const int32 PackedLayerIndex = PackedLayerBaseIndex + LayerIndex;
206       Вызывает Layers[PackedLayerIndex].Initialize(VirtualTexture.Get(), LayerIndex, VirtualTexture->IsLayerSRGB(LayerIndex))
```

<a id="sym-563487"></a>

## FPCGVirtualTextureDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 213 · function

```
bool FPCGVirtualTextureDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 213–216

```
215 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-563488"></a>

## FPCGVirtualTextureDataInterfacePermutationIds::FPCGVirtualTextureDataInterfacePermutationIds

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 222 · function

```
FPCGVirtualTextureDataInterfacePermutationIds::FPCGVirtualTextureDataInterfacePermutationIds(const FComputeKernelPermutationVector & PermutationVector)
```

AST · строки 222–227

```
224 Объявляет — static FString Name(EnableMultipleVirtualTexturePermutationName);
225 Объявляет — static uint32 Hash = GetTypeHash(Name);
226 Записывает в EnableMultipleVirtualTextures значение PermutationVector.GetPermutationBits(Name, Hash, /*Value=*/1)
```

<a id="sym-563489"></a>

## FPCGVirtualTextureDataProviderProxy::GatherPermutations

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 230 · function

```
void FPCGVirtualTextureDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 230–237

```
232 Объявляет — FPCGVirtualTextureDataInterfacePermutationIds PermutationIds(InOutPermutationData.PermutationVector);
233 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InOutPermutationData.NumInvocations; ++InvocationIndex)
235   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (VirtualTextures.Num() > 1 ? PermutationIds.EnableMultipleVirtualTextures : 0)
```

<a id="sym-563490"></a>

## FPCGVirtualTextureDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.cpp, строка 239 · function

```
void FPCGVirtualTextureDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 239–324

```
241 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
242 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
244   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
245   Записывает в Parameters.NumVirtualTextures значение VirtualTextures.Num()
246   Записывает в Parameters.Sampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
248   Цикл — for (int32 BindingIndex = 0; BindingIndex < PCGVirtualTextureDIConstants::MAX_NUM_BINDINGS; ++BindingIndex)
250     Объявляет — const uint32 MaterialType = (uint32)MaterialTypes[BindingIndex];
251     Объявляет — const PCGVirtualTextureCommon::FVirtualTexturePageTable& PageTable = PageTables[BindingIndex];
253     Если (PageTable.IsValid())
255       Записывает в Parameters.PageTable[BindingIndex] значение PageTable.PageTableRef
256       Записывает в Parameters.PageTableIndirection[BindingIndex] значение PageTable.PageTableIndirectionRef
257       Записывает в Parameters.PageTableInfo[BindingIndex] значение FUintVector4(MaterialType, PageTable.bIsAdaptive ? 1 : 0, PageTable.bSinglePhysicalSpace ? 1 : 0, 0)
258       Записывает в Parameters.PageTableUniforms[BindingIndex * 2 + 0] значение PageTable.PageTableUniforms[0]
259       Записывает в Parameters.PageTableUniforms[BindingIndex * 2 + 1] значение PageTable.PageTableUniforms[1]
261       Объявляет — const FLargeWorldRenderPosition TextureOrigin(PageTable.WorldToUVParameters[0]);
262       Записывает в Parameters.LWCTiles[BindingIndex] значение TextureOrigin.GetTile()
263       Записывает в Parameters.WorldToUVTransforms[BindingIndex] значение FMatrix44f( TextureOrigin.GetOffset(), FVector3f((FVector4f)PageTable.WorldToUVParameters[1]), FVector3f((FVector4f)PageTable.WorldToUVParameters[2]), FVector3f((FVector4f)PageTable.WorldToUVParameters[3]))
269     Иначе
271       Записывает в Parameters.PageTable[BindingIndex] значение GBlackUintTexture->TextureRHI
272       Записывает в Parameters.PageTableIndirection[BindingIndex] значение GBlackUintTexture->TextureRHI
273       Записывает в Parameters.PageTableInfo[BindingIndex] значение FUintVector4(MaterialType, 0, 0, 0)
274       Записывает в Parameters.PageTableUniforms[BindingIndex * 2 + 0] значение FUintVector4::ZeroValue
275       Записывает в Parameters.PageTableUniforms[BindingIndex * 2 + 1] значение FUintVector4::ZeroValue
276       Записывает в Parameters.LWCTiles[BindingIndex] значение FVector3f::ZeroVector
277       Записывает в Parameters.WorldToUVTransforms[BindingIndex] значение FMatrix44f::Identity
280     Объявляет — const int32 PackedLayerBaseIndex = BindingIndex * PCGVirtualTextureDIConstants::MAX_NUM_LAYERS;
281     Объявляет — const PCGVirtualTextureCommon::FVirtualTextureLayer& Layer0 = Layers[PackedLayerBaseIndex + 0];
282     Объявляет — const PCGVirtualTextureCommon::FVirtualTextureLayer& Layer1 = Layers[PackedLayerBaseIndex + 1];
283     Объявляет — const PCGVirtualTextureCommon::FVirtualTextureLayer& Layer2 = Layers[PackedLayerBaseIndex + 2];
285     Записывает в Parameters.ValidLayerMasks[BindingIndex] значение FUintVector4::ZeroValue
287     Если (Layer0.IsValid())
289       Обновляет Parameters.ValidLayerMasks[BindingIndex].X операцией |= с 1
290       Записывает в Parameters.VirtualTexture0[BindingIndex] значение Layer0.TextureSRV
291       Записывает в Parameters.Uniforms[PackedLayerBaseIndex + 0] значение Layer0.TextureUniforms
293     Иначе
295       Записывает в Parameters.VirtualTexture0[BindingIndex] значение GBlackTextureWithSRV->ShaderResourceViewRHI
296       Записывает в Parameters.Uniforms[PackedLayerBaseIndex + 0] значение FUintVector4::ZeroValue
299     Если (Layer1.IsValid())
301       Обновляет Parameters.ValidLayerMasks[BindingIndex].X операцией |= с 2
302       Записывает в Parameters.VirtualTexture1[BindingIndex] значение Layer1.TextureSRV
303       Записывает в Parameters.Uniforms[PackedLayerBaseIndex + 1] значение Layer1.TextureUniforms
305     Иначе
307       Записывает в Parameters.VirtualTexture1[BindingIndex] значение GBlackTextureWithSRV->ShaderResourceViewRHI
308       Записывает в Parameters.Uniforms[PackedLayerBaseIndex + 1] значение FUintVector4::ZeroValue
311     Если (Layer2.IsValid())
313       Обновляет Parameters.ValidLayerMasks[BindingIndex].X операцией |= с 4
314       Записывает в Parameters.VirtualTexture2[BindingIndex] значение Layer2.TextureSRV
315       Записывает в Parameters.Uniforms[PackedLayerBaseIndex + 2] значение Layer2.TextureUniforms
317     Иначе
319       Записывает в Parameters.VirtualTexture2[BindingIndex] значение GBlackTextureWithSRV->ShaderResourceViewRHI
320       Записывает в Parameters.Uniforms[PackedLayerBaseIndex + 2] значение FUintVector4::ZeroValue
```

<a id="sym-563491"></a>

## UPCGVirtualTextureDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 37 · function

```
TCHAR const * UPCGVirtualTextureDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGVirtualTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("PCGVirtualTexture")
```

<a id="sym-563492"></a>

## UPCGVirtualTextureDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 38 · prototype

```
void UPCGVirtualTextureDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563474)

<a id="sym-563493"></a>

## UPCGVirtualTextureDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 39 · prototype

```
void UPCGVirtualTextureDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-563494"></a>

## UPCGVirtualTextureDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 40 · prototype

```
TCHAR const * UPCGVirtualTextureDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563476)

<a id="sym-563495"></a>

## UPCGVirtualTextureDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 41 · prototype

```
void UPCGVirtualTextureDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563477)

<a id="sym-563496"></a>

## UPCGVirtualTextureDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 42 · prototype

```
void UPCGVirtualTextureDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563478)

<a id="sym-563497"></a>

## UPCGVirtualTextureDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 43 · prototype

```
void UPCGVirtualTextureDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563479)

<a id="sym-563498"></a>

## UPCGVirtualTextureDataInterface::GetPermutations

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 44 · prototype

```
void UPCGVirtualTextureDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563480)

<a id="sym-563499"></a>

## UPCGVirtualTextureDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 45 · prototype

```
UComputeDataProvider * UPCGVirtualTextureDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563481)

<a id="sym-563500"></a>

## UPCGVirtualTextureDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 60 · prototype

```
void UPCGVirtualTextureDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563482)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-563501"></a>

## UPCGVirtualTextureDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 61 · prototype

```
FComputeDataProviderRenderProxy * UPCGVirtualTextureDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563483)

<a id="sym-563502"></a>

## UPCGVirtualTextureDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 62 · prototype

```
void UPCGVirtualTextureDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563484)

<a id="sym-563503"></a>

## FPCGVirtualTextureDataProviderProxy::FPCGVirtualTextureDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 73 · prototype

```
FPCGVirtualTextureDataProviderProxy::FPCGVirtualTextureDataProviderProxy(const TArray<TObjectPtr<const URuntimeVirtualTexture>> & InVirtualTextures)
```

[Разбор связанной реализации](symbols-0564.md#sym-563485)

<a id="sym-563504"></a>

## FPCGVirtualTextureDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 76 · prototype

```
bool FPCGVirtualTextureDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563487)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-563505"></a>

## FPCGVirtualTextureDataProviderProxy::GatherPermutations

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 77 · prototype

```
void FPCGVirtualTextureDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563489)

<a id="sym-563506"></a>

## FPCGVirtualTextureDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 78 · prototype

```
void FPCGVirtualTextureDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563490)

<a id="sym-563507"></a>

## FPCGVirtualTextureDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGVirtualTextureDataInterface.h, строка 79 · prototype

```
void FPCGVirtualTextureDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563486)

<a id="sym-563508"></a>

## PCGComputeGraphElementHelpers::GetSceneForCompute

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 43 · function

```
FSceneInterface * PCGComputeGraphElementHelpers::GetSceneForCompute(const FPCGContext * InContext)
```

AST · строки 43–67

```
45 Если (!InContext->ExecutionSource.IsValid())
47   Возвращает nullptr
50 Если (UWorld* World = InContext->ExecutionSource->GetExecutionState().GetWorld())
52   Возвращает World->Scene
55 Ветка препроцессора — #if WITH_EDITOR
57   Если (GEditor && Cast<UPCGDefaultExecutionSource>(InContext->ExecutionSource.Get()))
59     Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
61       Возвращает EditorWorld->Scene
66 Возвращает nullptr
```

<a id="sym-563509"></a>

## FPCGComputeGraphContext::~FPCGComputeGraphContext

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 98 · function

```
FPCGComputeGraphContext::~FPCGComputeGraphContext()
```

AST · строки 98–166

```
100 Объявляет — const FPCGStack* StackPtr = GetStack();
101 Объявляет — TWeakObjectPtr<const UPCGGraph> GraphWeak = StackPtr ? StackPtr->GetNearestNonInlinedGraphForCurrentFrame() : nullptr;
102 Объявляет — TWeakObjectPtr<UPCGDataBinding> DataBindingWeak = MakeWeakObjectPtr(DataBinding);
107 Операция — struct FProviderGCPinner : public FGCObject { TArray<TObjectPtr<UComputeDataProvider>> Providers; virtual void AddReferencedObjects(FReferenceCollector& Collector) override { Collector.AddReferencedObjects(Providers); } virtual FString GetReferencerName() const override { return TEXT("FPCGComputeGraphContext::FProviderGCPinner"); } }
122 Объявляет — TSharedPtr<FProviderGCPinner> GCPinner;
123 Если (CVarPCGFixProviderGCRaceOnDestroy.GetValueOnAnyThread() && ComputeGraphInstance.IsValid() && !IsInGameThread())
125   Записывает в GCPinner значение MakeShared<FProviderGCPinner>()
126   Записывает в GCPinner->Providers значение ComputeGraphInstance->GetDataProviders()
131 Вызывает PCGHelpers::ExecuteOnGameThread(TEXT("~FPCGComputeGraphContext"), [DataBindingWeak, GraphInstance=ComputeGraphInstance, bInstanceInitialized=bComputeGraphInstanceInitialized, GraphWeak, GridSize=GenerationGridSize, GraphIndex=ComputeGraphIndex, GCPinner] { LLM_SCOPE_BYTAG(PCG); if (DataBindingWeak.IsValid()) { DataBindingWeak->ReleaseTransientResources(); } if (GraphInstance.IsValid()) { for (TObjectPtr<UComputeDataProvider>& Provider : GraphInstance->GetDataProviders()) { if (UPCGComputeDataProvider* PCGDataProvider = Cast<UPCGComputeDataProvider>(Provider.Get())) { PCGDataProvider->ReleaseTransientResources(TEXT("~FPCGComputeGraphContext")); } } if (bInstanceInitialized) { GraphInstance->ResetDataProviders(); // Return instance to pool. if (ensure(GraphWeak.IsValid()) && GridSize != PCGHiGenGrid::UninitializedGridSize()) { const UPCGGraph::FComputeGraphInstanceKey Key = { GridSize, GraphIndex }; GraphWeak->ReturnComputeGraphInstanceToPool(Key, GraphInstance); } } } // GCPinner goes out of scope here - FGCObject unregisters and providers // are released back to GC naturally after this point. })
```

<a id="sym-563510"></a>

## FPCGComputeGraphContext::~FPCGComputeGraphContext::FProviderGCPinner::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 111 · function

```
void FPCGComputeGraphContext::~FPCGComputeGraphContext::FProviderGCPinner::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами Providers. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Collector.AddReferencedObjects(Providers)
```

<a id="sym-563511"></a>

## FPCGComputeGraphContext::~FPCGComputeGraphContext::FProviderGCPinner::GetReferencerName

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 116 · function

```
FString FPCGComputeGraphContext::~FPCGComputeGraphContext::FProviderGCPinner::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPCGComputeGraphContext::FProviderGCPinner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает TEXT("FPCGComputeGraphContext::FProviderGCPinner")
```

<a id="sym-563512"></a>

## FPCGComputeGraphContext::~FPCGComputeGraphContext::__anon5175ce6e0102

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 132 · function

```
FPCGComputeGraphContext::~FPCGComputeGraphContext::__anon5175ce6e0102
```

Лямбда AST · строки 132–165

```
131 Захват лямбды — [DataBindingWeak, GraphInstance=ComputeGraphInstance, bInstanceInitialized=bComputeGraphInstanceInitialized, GraphWeak, GridSize=GenerationGridSize, GraphIndex=ComputeGraphIndex, GCPinner]
133 Вызывает LLM_SCOPE_BYTAG(PCG)
135 Если (DataBindingWeak.IsValid())
137   Вызывает DataBindingWeak->ReleaseTransientResources()
140 Если (GraphInstance.IsValid())
142   Перебор — for (TObjectPtr<UComputeDataProvider>& Provider : GraphInstance->GetDataProviders())
144     Если (UPCGComputeDataProvider* PCGDataProvider = Cast<UPCGComputeDataProvider>(Provider.Get()))
146       Вызывает PCGDataProvider->ReleaseTransientResources(TEXT("~FPCGComputeGraphContext"))
150   Если (bInstanceInitialized)
152     Вызывает GraphInstance->ResetDataProviders()
155     Если (ensure(GraphWeak.IsValid()) && GridSize != PCGHiGenGrid::UninitializedGridSize())
157       Объявляет — const UPCGGraph::FComputeGraphInstanceKey Key = { GridSize, GraphIndex };
158       Вызывает GraphWeak->ReturnComputeGraphInstanceToPool(Key, GraphInstance)
```

<a id="sym-563513"></a>

## FPCGComputeGraphContext::HasPendingAsyncOperations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 168 · function

```
bool FPCGComputeGraphContext::HasPendingAsyncOperations() const
```

AST · строки 168–171

```
170 Возвращает !ProvidersWithBufferExports.IsEmpty()
```

<a id="sym-563514"></a>

## FPCGComputeGraphContext::ResolveComputeGraph

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 173 · function

```
bool FPCGComputeGraphContext::ResolveComputeGraph(const UPCGGraph * InGraph,uint32 GridSize,uint32 InComputeGraphIndex)
```

AST · строки 173–181

```
175 Если (TSharedPtr<FPCGGraphExecutor> Executor = GetGraphExecutor().Pin())
177   Записывает в ComputeGraph значение Executor->GetCompiler()->GetComputeGraph(InGraph, GridSize, InComputeGraphIndex)
180 Возвращает ComputeGraph != nullptr
```

<a id="sym-563515"></a>

## FPCGComputeGraphContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 183 · function

```
void FPCGComputeGraphContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 183–197

```
185 Если (bComputeGraphInstanceInitialized)
187   Вызывает Collector.AddPropertyReferences(FComputeGraphInstance::StaticStruct(), ComputeGraphInstance.Get())
190 Перебор — for (TObjectPtr<UComputeDataProvider>& Provider : ProvidersWithBufferExports)
192   Вызывает Collector.AddReferencedObject(Provider)
195 Вызывает Collector.AddReferencedObject(DataBinding)
196 Вызывает Collector.AddReferencedObject(ComputeGraph)
```

<a id="sym-563516"></a>

## FPCGComputeGraphElement::operator ==

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 200 · function

```
bool FPCGComputeGraphElement::operator ==(const FPCGComputeGraphElement & Other) const
```

Результат определяет оператор == для левого операнда ComputeGraphIndex и правого операнда Other.ComputeGraphIndex.

AST · строки 200–203

```
202 Возвращает ComputeGraphIndex == Other.ComputeGraphIndex
```

<a id="sym-563517"></a>

## FPCGComputeGraphElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 206 · function

```
bool FPCGComputeGraphElement::ExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 206–816

```
208 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGComputeGraphElement::ExecuteInternal)
209 Вызывает check(InContext)
211 Объявляет — FPCGComputeGraphContext* Context = static_cast<FPCGComputeGraphContext*>(InContext);
213 Вызывает PCG_COMPUTE_GRAPH_BREAKPOINT()
215 Если (!InContext->ExecutionSource.IsValid())
217   Вызывает UE_LOGF(LogPCG, Warning, "FPCGComputeGraphElement: Execution source lost, element execution halted.")
218   Возвращает true
221 Объявляет — FSceneInterface* Scene = PCGComputeGraphElementHelpers::GetSceneForCompute(InContext);
223 Если (!Scene)
225   Вызывает UE_LOGF(LogPCG, Error, "FPCGComputeGraphElement: Could not resolve a scene for compute dispatch.")
226   Возвращает true
229 Объявляет — auto SleepUntilNextFrame = [Context]() { Context->bIsPaused = true; FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = Context->GetOrCreateHandle()]() { if (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin()) { if (FPCGContext* ContextPtr = SharedHandle->GetContext()) { ContextPtr->bIsPaused = false; } } }); };
244 Выбор ветви — switch (Context->ExecutionSubPhase)
246   Ветка EPCGComputeGraphExecutionPhase::GetComputeGraph
248     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetComputeGraph)
250     Объявляет — const IPCGGraphExecutionSource* Source = InContext->ExecutionSource.Get();
251     Объявляет — const UPCGGraph* TopGraph = Source ? Source->GetExecutionState().GetGraph() : nullptr;
252     Если (!TopGraph)
254       Вызывает UE_LOGF(LogPCG, Error, "Graph was null, compute graph execution aborted.")
255       Возвращает true
258     Объявляет — const FPCGStack* StackPtr = Context->GetStack();
259     Если (!StackPtr)
261       Вызывает UE_LOGF(LogPCG, Error, "Stack information missing from context, compute graph execution aborted.")
262       Возвращает true
266     Объявляет — const UPCGGraph* DynamicSubgraph = StackPtr ? StackPtr->GetNearestDynamicSubgraphForCurrentFrame() : nullptr;
268     Если (TopGraph->IsHierarchicalGenerationEnabled() && !DynamicSubgraph)
270       Записывает в Context->GenerationGridSize значение Source->GetExecutionState().GetGenerationGridSize()
273     Если (!Context->ResolveComputeGraph(DynamicSubgraph ? DynamicSubgraph : TopGraph, Context->GenerationGridSize, ComputeGraphIndex))
275       Ветка препроцессора — #if WITH_EDITOR
277         Вызывает UE_LOGF(LogPCG, Warning, "Failed to obtain compute graph for %ls '%ls', grid size %u, compute graph index %d. Expected if graph compilation cache flushed mid-execution. Compute graph execution aborted.", DynamicSubgraph ? TEXT("dynamic subgraph") : TEXT("top graph"), DynamicSubgraph ? *DynamicSubgraph->GetName() : *TopGraph->GetName(), Context->GenerationGridSize, ComputeGraphIndex)
279         Ветка препроцессора — #else
281           Вызывает UE_LOGF(LogPCG, Error, "Failed to obtain compute graph for %ls '%ls', grid size %u, compute graph index %d. Either the graph compilation cache was flushed mid-execution, or the cook may have failed to produce the required compute graph. Compute graph execution aborted.", DynamicSubgraph ? TEXT("dynamic subgraph") : TEXT("top graph"), DynamicSubgraph ? *DynamicSubgraph->GetName() : *TopGraph->GetName(), Context->GenerationGridSize, ComputeGraphIndex)
285       Возвращает true
288     Вызывает PCG_COMPUTE_GRAPH_BREAKPOINT()
290     Записывает в Context->ComputeGraphIndex значение ComputeGraphIndex
292     Если (!Context->ComputeGraph->AreGraphSettingsValid(Context))
294       Возвращает true
297     Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::InitializeDataBindingAndComputeGraph
299     Если (Context->AsyncState.ShouldStop())
301       Возвращает false
304   Ветка EPCGComputeGraphExecutionPhase::InitializeDataBindingAndComputeGraph
306     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeDataBindingAndComputeGraph)
307     Вызывает ensure(!Context->DataBinding)
309     Объявляет — UPCGDataBinding* DataBinding = FPCGContext::NewObject_AnyThread<UPCGDataBinding>(Context);
310     Записывает в Context->DataBinding значение DataBinding
312     Вызывает DataBinding->Initialize(Context->ComputeGraph.Get(), Context)
315     Объявляет — UE::Tasks::TTask<void> InitializeBindingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [ContextHandle = Context->GetOrCreateHandle()]() { LLM_SCOPE_BYTAG(PCG); FPCGContext::FSharedContext<FPCGComputeGraphContext> SharedContext(ContextHandle); FPCGComputeGraphContext* Context = SharedContext.Get(); if (!Context) { return; } Context->DataBinding->InitializeTables(Context); });
328     Объявляет — const FPCGStack* StackPtr = Context->GetStack();
329     Объявляет — const UPCGGraph* Graph = StackPtr ? StackPtr->GetNearestNonInlinedGraphForCurrentFrame() : nullptr;
330     Объявляет — const UPCGGraph::FComputeGraphInstanceKey Key = { Context->GenerationGridSize, ComputeGraphIndex };
332     Если (!ensure(Graph))
334       Возвращает true
337     Объявляет — bool bNewInstance = false;
338     Записывает в Context->ComputeGraphInstance значение Graph->RetrieveComputeGraphInstanceFromPool(Key, bNewInstance)
342     Если (bNewInstance)
344       Вызывает Context->ComputeGraphInstance->CreateDataProviders(Context->ComputeGraph.Get(), 0, Context->DataBinding.Get())
346     Иначе
348       Вызывает Context->ComputeGraphInstance->InitializeDataProviders(Context->ComputeGraph.Get(), 0, Context->DataBinding.Get())
351     Ветка препроцессора — #if WITH_EDITOR
352       Вызывает Context->ComputeGraphInstance->SetRenderCapturesEnabled(Context->IsExecutingGraphInspected())
355     Записывает в Context->bComputeGraphInstanceInitialized значение true
358     Перебор — for (UComputeDataProvider* ComputeDataProvider : Context->ComputeGraphInstance->GetDataProviders())
360       Объявляет — UPCGExportableDataProvider* DataProvider = Cast<UPCGExportableDataProvider>(ComputeDataProvider);
361       Если (!DataProvider)
363         Переходит к следующей итерации — continue;
366       Если (DataProvider->IsExportRequired())
368         Вызывает Context->ProvidersWithBufferExports.Add(DataProvider)
370         Объявляет — TWeakObjectPtr<UPCGExportableDataProvider> DataProviderWeak = DataProvider;
372         Объявляет — const uint64 OriginatingGenerationCount = DataProvider->GetGenerationCounter();
374         Вызывает DataProvider->OnDataExported_GameThread().AddLambda([ContextHandle = Context->GetOrCreateHandle(), DataProviderWeak, GenerationCount = OriginatingGenerationCount]() { check(IsInGameThread()); TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin(); FPCGComputeGraphContext* ContextPtr = static_cast<FPCGComputeGraphContext*>(SharedHandle ? SharedHandle->GetContext() : nullptr); UPCGExportableDataProvider* DataProvider = DataProviderWeak.Get(); if (!DataProvider || !ContextPtr || GenerationCount != DataProvider->GetGenerationCounter()) { // Safe to just jump out. The GPU buffer is ref counted. return; } ContextPtr->ProvidersWithBufferExports.Remove(DataProvider); if (!ContextPtr->HasPendingAsyncOperations()) { ContextPtr->bIsPaused = false; } })
398     Вызывает InitializeBindingTask.Wait()
400     Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::InitializeKernelParams
402     Если (Context->AsyncState.ShouldStop())
404       Возвращает false
407   Ветка EPCGComputeGraphExecutionPhase::InitializeKernelParams
409     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeKernelParams)
411     Если (UPCGDataBinding* DataBinding = Context->DataBinding.Get(); ensure(DataBinding))
414       Если (!DataBinding->InitializeKernelParams(Context))
416         Вызывает SleepUntilNextFrame()
417         Возвращает false
421     Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::PreExecuteReadbacks
423     Если (Context->AsyncState.ShouldStop())
425       Возвращает false
428   Ветка EPCGComputeGraphExecutionPhase::PreExecuteReadbacks
430     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PreExecuteReadbacks)
432     Объявляет — bool bAllReady = true;
434     Перебор — for (UComputeDataProvider* ComputeDataProvider : Context->ComputeGraphInstance->GetDataProviders())
436       Если (UPCGComputeDataProvider* DataProvider = Cast<UPCGComputeDataProvider>(ComputeDataProvider))
438         Если (!DataProvider->PerformPreExecuteReadbacks_GameThread(Context->DataBinding.Get()))
440           Записывает в bAllReady значение false
445     Если (bAllReady)
447       Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::PrimeDataDescriptionsAndValidateData
449     Иначе
451       Вызывает SleepUntilNextFrame()
452       Возвращает false
455     Если (Context->AsyncState.ShouldStop())
457       Возвращает false
460   Ветка EPCGComputeGraphExecutionPhase::PrimeDataDescriptionsAndValidateData
464     Если (!Context->bDataDescrPrimeAndValidateScheduled)
466       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrimeDataDescriptionsAndValidateData)
468       Записывает в Context->bDataDescrPrimeAndValidateScheduled значение true
472       Записывает в Context->DataDescrPrimeAndValidateTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [ContextHandle = Context->GetOrCreateHandle()]() { TRACE_CPUPROFILER_EVENT_SCOPE(DataDescrPrimeAndValidateTask); LLM_SCOPE_BYTAG(PCG); FPCGContext::FSharedContext<FPCGComputeGraphContext> SharedContext(ContextHandle); FPCGComputeGraphContext* Context = SharedContext.Get(); if (!Context) { return; } Context->DataBinding->PrimeDataDescriptionCache(); // Graph data validation is currently allowed to depend on data descriptions, hence done serially here. Context->bGraphValid = Context->ComputeGraph->IsGraphDataValid(Context->DataBinding.Get(), Context); })
490       Возвращает false
493     Если (!ensure(Context->DataDescrPrimeAndValidateTask.IsValid()))
495       Возвращает true
498     Если (!Context->DataDescrPrimeAndValidateTask.IsCompleted())
500       Вызывает SleepUntilNextFrame()
501       Возвращает false
504     Вызывает Context->DataBinding->DebugLogDataDescriptions()
506     Если (!Context->bGraphValid)
508       Возвращает true
511     Вызывает Algo::Transform(Context->ComputeGraphInstance->GetDataProviders(), Context->DataProvidersPendingReadyForExecute, [](UComputeDataProvider* InProvider) { return Cast<UPCGComputeDataProvider>(InProvider); })
516     Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::PrepareForExecute
518     Если (Context->AsyncState.ShouldStop())
520       Возвращает false
523   Ветка EPCGComputeGraphExecutionPhase::PrepareForExecute
525     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrepareForExecute)
527     Цикл — for (int Index = Context->DataProvidersPendingReadyForExecute.Num() - 1; Index >= 0; --Index)
529       Объявляет — UPCGComputeDataProvider* DataProvider = Context->DataProvidersPendingReadyForExecute[Index];
531       Если (!DataProvider || DataProvider->PrepareForExecute_GameThread(Context->DataBinding.Get()))
533         Вызывает Context->DataProvidersPendingReadyForExecute.RemoveAtSwap(Index)
537     Если (Context->DataProvidersPendingReadyForExecute.IsEmpty())
539       Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::ValidateComputeGraphCompilation
541     Иначе
543       Вызывает SleepUntilNextFrame()
544       Возвращает false
547     Ветка препроцессора — #if PCG_PROFILING_ENABLED
549       Вызывает ComputeNodeOutputMemorySize(Context)
553     Вызывает Context->DataBinding->FlushDataDescriptionCache()
555     Если (Context->AsyncState.ShouldStop())
557       Возвращает false
560   Ветка EPCGComputeGraphExecutionPhase::ValidateComputeGraphCompilation
562     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ValidateComputeGraphCompilation)
564     Если (Context->ComputeGraph->HasKernelResourcesPendingShaderCompilation())
566       Вызывает UE_LOGF(LogPCG, Verbose, "Deferring until next frame as the kernel has pending shader compilations.")
567       Вызывает SleepUntilNextFrame()
568       Возвращает false
570     Иначе
570       Если (!Context->ComputeGraph->GetRenderProxy())
572         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Context->ComputeGraph->UpdateResources)
574         Вызывает Context->ComputeGraph->UpdateResources(/*bSync=*/!ComputeFramework::IsDeferredCompilation())
576         Вызывает SleepUntilNextFrame()
577         Возвращает false
579       Иначе
582         Ветка препроцессора — #if WITH_EDITOR
583           Вызывает LogCompilationMessages(Context)
587         Операция — using FNodeAndCompileMessages = const TPair<TObjectKey<const UPCGNode>, TArray<FComputeKernelCompileMessage>>;
588         Перебор — for (FNodeAndCompileMessages& NodeAndCompileMessages : Context->ComputeGraph->KernelToCompileMessages)
590           Перебор — for (const FComputeKernelCompileMessage& Message : NodeAndCompileMessages.Get<1>())
594             Если (Message.Type == FComputeKernelCompileMessage::EMessageType::Error || Message.Text.Contains(TEXT("failed"), ESearchCase::IgnoreCase))
596               Возвращает true
602     Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::ScheduleComputeGraph
604     Если (Context->AsyncState.ShouldStop())
606       Возвращает false
609   Ветка EPCGComputeGraphExecutionPhase::ScheduleComputeGraph
611     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ScheduleComputeGraph)
613     Ветка препроцессора — #if HAS_GPU_STATS
615       Вызывает Context->KernelTimingFutures.Reset()
616       Объявляет — const int32 NumKernels = Context->ComputeGraph->GetNumKernels();
617       Вызывает Context->KernelTimingFutures.Reserve(NumKernels)
618       Объявляет — TArray<TPromise<FComputeFrameworkKernelTiming>> KernelTimingPromises;
619       Вызывает KernelTimingPromises.Reserve(NumKernels)
620       Цикл — for (int32 KernelIndex = 0; KernelIndex < NumKernels; ++KernelIndex)
622         Объявляет — TPromise<FComputeFrameworkKernelTiming> Promise;
623         Вызывает Context->KernelTimingFutures.Add(Promise.GetFuture())
624         Вызывает KernelTimingPromises.Add(MoveTemp(Promise))
628     Объявляет — const bool bGraphEnqueued = Context->ComputeGraphInstance->EnqueueWork( Context->ComputeGraph.Get(), Scene, Context->ComputeGraph->GetRequiredExecutionGroup(), FName(*InContext->ExecutionSource->GetExecutionState().GetDebugName()), /*InFallbackDelegate=*/FSimpleDelegate::CreateLambda([ContextHandle = Context->GetOrCreateHandle()]() { // This render thread delegate will be executed if SubmitWork fails at any stage. FPCGContext::FSharedContext<FPCGComputeGraphContext> SharedContext(ContextHandle); FPCGComputeGraphContext* Context = SharedContext.Get(); if (!Context) { return; } // Wake up so that we can terminate execution of the ComputeGraphElement. Context->bIsPaused = false; Context->bGraphSubmitFailed = true; }), /*InOwnerPointer=*/Context->DataBinding // Use data binding as owner UObject as binding is created per-execution, and owner is needed if we abort the work. #if HAS_GPU_STATS , /*InGraphSortPriorityOffset=*/0, MoveTemp(KernelTimingPromises) #endif );
653     Если (!bGraphEnqueued)
655       Вызывает PCGE_LOG(Error, GraphAndLog, LOCTEXT("EnqueueFailed", "Compute graph enqueue failed, check log for errors."))
656       Вызывает ResetAsyncOperations(InContext)
657       Возвращает true
660     Ветка препроцессора — #ifdef PCG_GPU_KERNEL_PROFILING
661       Если (Context->ComputeGraph->ShouldRepeatDispatch())
663         Вызывает UE_LOGF(LogPCG, Log, "Repeating dispatch (graph execution will not complete).")
665       Фрагмент с неоднозначным синтаксисом — else
668     Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::WaitForExecutionComplete
671     Вызывает SleepUntilNextFrame()
673     Возвращает false
675   Ветка EPCGComputeGraphExecutionPhase::WaitForExecutionComplete
677     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForExecutionComplete)
679     Если (Context->bGraphSubmitFailed)
681       Вызывает UE_LOGF(LogPCG, Warning, "Submit of compute graph '%ls' failed.", *Context->ComputeGraph->GetName())
682       Возвращает true
685     Если (Context->HasPendingAsyncOperations())
688       Вызывает SleepUntilNextFrame()
690       Возвращает false
693     Записывает в Context->bExecutionSuccess значение true
695     Вызывает Context->DataProvidersPendingPostExecute.Reserve(Context->ComputeGraphInstance->GetNumDataProviders())
696     Перебор — for (UComputeDataProvider* Provider : Context->ComputeGraphInstance->GetDataProviders())
698       Объявляет — UPCGComputeDataProvider* PCGProvider = Cast<UPCGComputeDataProvider>(Provider);
699       Если (PCGProvider)
701         Вызывает Context->DataProvidersPendingPostExecute.Add(PCGProvider)
705     Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::PostExecute
707     Если (Context->AsyncState.ShouldStop())
709       Возвращает false
712   Ветка EPCGComputeGraphExecutionPhase::PostExecute
714     Цикл — for (int Index = Context->DataProvidersPendingPostExecute.Num() - 1; Index >= 0; --Index)
716       Объявляет — UPCGComputeDataProvider* DataProvider = Context->DataProvidersPendingPostExecute[Index];
718       Если (!DataProvider || DataProvider->PostExecute(Context->DataBinding.Get()))
720         Вызывает Context->DataProvidersPendingPostExecute.RemoveAtSwap(Index)
724     Если (!Context->DataProvidersPendingPostExecute.IsEmpty())
726       Вызывает SleepUntilNextFrame()
727       Возвращает false
731     Если (ensure(Context->bExecutionSuccess) && ensure(Context->DataBinding))
733       Записывает в Context->OutputData значение Context->DataBinding->GetOutputDataCollection()
736     Ветка препроцессора — #if WITH_EDITOR
737       Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::DebugAndInspection
739       Если (Context->AsyncState.ShouldStop())
741         Возвращает false
743       Ветка препроцессора — #elif HAS_GPU_STATS
744         Записывает в Context->ExecutionSubPhase значение Context->KernelTimingFutures.IsEmpty() ? EPCGComputeGraphExecutionPhase::Done : EPCGComputeGraphExecutionPhase::WaitForPerformanceData
745         Если (Context->ExecutionSubPhase == EPCGComputeGraphExecutionPhase::Done)
747           Возвращает true
750         Ветка препроцессора — #else
751           Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::Done
752           Возвращает true
755   Ветка EPCGComputeGraphExecutionPhase::DebugAndInspection
757     Ветка препроцессора — #if WITH_EDITOR
758       Вызывает CollectDebugDataPrepareActions(Context)
760       Объявляет — bool bAllReady = true;
762       Цикл — for (int32 Index = Context->DebugDataPrepareActions.Num() - 1; Index >= 0; --Index)
764         Объявляет — FPCGComputeGraphContext::FDebugDataPrepareAction Action = Context->DebugDataPrepareActions[Index];
765         Объявляет — const bool bActionIsDone = !Action.IsSet() || Action(Context);
767         Обновляет bAllReady операцией &= с bActionIsDone
769         Если (bActionIsDone)
771           Вызывает Context->DebugDataPrepareActions.RemoveAtSwap(Index)
775       Если (!bAllReady)
777         Вызывает SleepUntilNextFrame()
778         Возвращает false
781       Вызывает ExecuteDebugDraw(Context)
782       Вызывает StoreDataForInspection(Context)
784       Ветка препроцессора — #if HAS_GPU_STATS
785         Записывает в Context->ExecutionSubPhase значение Context->KernelTimingFutures.IsEmpty() ? EPCGComputeGraphExecutionPhase::Done : EPCGComputeGraphExecutionPhase::WaitForPerformanceData
786         Ветка препроцессора — #else
787           Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::Done
791   Ветка препроцессора — #if HAS_GPU_STATS
792     Ветка EPCGComputeGraphExecutionPhase::WaitForPerformanceData
794       Объявляет — bool bAllFuturesReady = true;
795       Перебор — for (const TFuture<FComputeFrameworkKernelTiming>& Future : Context->KernelTimingFutures)
797         Если (!Future.IsReady())
799           Записывает в bAllFuturesReady значение false
800           Выходит из ближайшего цикла или switch — break;
804       Если (!bAllFuturesReady)
806         Вызывает SleepUntilNextFrame()
807         Возвращает false
810       Записывает в Context->ExecutionSubPhase значение EPCGComputeGraphExecutionPhase::Done
815 Возвращает true
```

<a id="sym-563518"></a>

## FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0202

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 230 · function

```
FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0202()
```

Лямбда AST · строки 230–242

```
229 Захват лямбды — [Context]
231 Записывает в Context->bIsPaused значение true
232 Вызывает FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = Context->GetOrCreateHandle()]() { if (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin()) { if (FPCGContext* ContextPtr = SharedHandle->GetContext()) { ContextPtr->bIsPaused = false; } } })
```

<a id="sym-563519"></a>

## FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0202::__anon5175ce6e0302

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 233 · function

```
FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0202::__anon5175ce6e0302()
```

Лямбда AST · строки 233–241

```
232 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
234 Если (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin())
236   Если (FPCGContext* ContextPtr = SharedHandle->GetContext())
238     Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-563520"></a>

## FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0402

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 316 · function

```
FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0402()
```

Лямбда AST · строки 316–326

```
315 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
317 Вызывает LLM_SCOPE_BYTAG(PCG)
318 Объявляет — FPCGContext::FSharedContext<FPCGComputeGraphContext> SharedContext(ContextHandle);
319 Объявляет — FPCGComputeGraphContext* Context = SharedContext.Get();
320 Если (!Context)
322   Завершает вызов без значения
325 Вызывает Context->DataBinding->InitializeTables(Context)
```

<a id="sym-563521"></a>

## FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0502

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 375 · function

```
FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0502()
```

Лямбда AST · строки 375–394

```
374 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle(), DataProviderWeak, GenerationCount = OriginatingGenerationCount]
376 Вызывает check(IsInGameThread())
378 Объявляет — TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin();
379 Объявляет — FPCGComputeGraphContext* ContextPtr = static_cast<FPCGComputeGraphContext*>(SharedHandle ? SharedHandle->GetContext() : nullptr);
380 Объявляет — UPCGExportableDataProvider* DataProvider = DataProviderWeak.Get();
382 Если (!DataProvider || !ContextPtr || GenerationCount != DataProvider->GetGenerationCounter())
385   Завершает вызов без значения
388 Вызывает ContextPtr->ProvidersWithBufferExports.Remove(DataProvider)
390 Если (!ContextPtr->HasPendingAsyncOperations())
392   Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-563522"></a>

## FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0602

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 473 · function

```
FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0602()
```

Лямбда AST · строки 473–488

```
472 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
474 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DataDescrPrimeAndValidateTask)
475 Вызывает LLM_SCOPE_BYTAG(PCG)
477 Объявляет — FPCGContext::FSharedContext<FPCGComputeGraphContext> SharedContext(ContextHandle);
478 Объявляет — FPCGComputeGraphContext* Context = SharedContext.Get();
479 Если (!Context)
481   Завершает вызов без значения
484 Вызывает Context->DataBinding->PrimeDataDescriptionCache()
487 Записывает в Context->bGraphValid значение Context->ComputeGraph->IsGraphDataValid(Context->DataBinding.Get(), Context)
```

<a id="sym-563523"></a>

## FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0702

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 512 · function

```
FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0702(UComputeDataProvider* InProvider)
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — []
513 Возвращает Cast<UPCGComputeDataProvider>(InProvider)
```

<a id="sym-563524"></a>

## FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0802

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 634 · function

```
FPCGComputeGraphElement::ExecuteInternal::__anon5175ce6e0802()
```

Лямбда AST · строки 634–646

```
633 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
636 Объявляет — FPCGContext::FSharedContext<FPCGComputeGraphContext> SharedContext(ContextHandle);
637 Объявляет — FPCGComputeGraphContext* Context = SharedContext.Get();
638 Если (!Context)
640   Завершает вызов без значения
644 Записывает в Context->bIsPaused значение false
645 Записывает в Context->bGraphSubmitFailed значение true
```

<a id="sym-563525"></a>

## FPCGComputeGraphElement::PostExecuteInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 818 · function

```
void FPCGComputeGraphElement::PostExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 818–873

```
820 Ветка препроцессора — #if PCG_PROFILING_ENABLED
821   Вызывает check(InContext)
822   Объявляет — FPCGComputeGraphContext* Context = static_cast<FPCGComputeGraphContext*>(InContext);
823   Объявляет — const FPCGStack* Stack = Context->GetStack();
824   Если (!Context->DataBinding || !ensure(Stack))
826     Завершает вызов без значения
829   Если (Context->bExecutionSuccess)
831     Объявляет — IPCGGraphExecutionSource* ExecutionSource = Context->ExecutionSource.Get();
832     Объявляет — const TArray<TSoftObjectPtr<const UPCGNode>>& KernelToNode = Context->DataBinding->GetComputeGraph()->KernelToNode;
835     Объявляет — TMap<const UPCGNode*, PCGUtils::FCallTime> NodeTimers;
836     Вызывает NodeTimers.Reserve(KernelToNode.Num())
837     Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelToNode.Num(); ++KernelIndex)
839       Объявляет — const UPCGNode* Node = KernelToNode[KernelIndex].Get();
840       Если (!Node)
842         Переходит к следующей итерации — continue;
845       Объявляет — PCGUtils::FCallTime& Timer = NodeTimers.FindOrAdd(Node);
847       Если (const uint64* MemSize = Context->NodeOutputMemorySizes.Find(TObjectKey<const UPCGNode>(Node)))
849         Записывает в Timer.OutputGPUMemorySize значение *MemSize
852       Ветка препроцессора — #if HAS_GPU_STATS
853         Если (Context->KernelTimingFutures.IsValidIndex(KernelIndex) && Context->KernelTimingFutures[KernelIndex].IsReady())
855           Записывает в Timer.GPUTime значение Timer.GPUTime.Get(0.0) + Context->KernelTimingFutures[KernelIndex].Get().BusyMs / 1000.0
860     Если (ExecutionSource && Stack #if !WITH_EDITOR && PCGProfilingLog::IsEnabled() #endif )
866       Перебор — for (auto& [Node, Timer] : NodeTimers)
868         Вызывает ExecutionSource->GetExecutionState().GetInspection().NotifyNodeExecuted(Node, Stack, &Timer, /*bUsedCache*/false)
```

<a id="sym-563526"></a>

## FPCGComputeGraphElement::AbortInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 875 · function

```
void FPCGComputeGraphElement::AbortInternal(FPCGContext * InContext) const
```

AST · строки 875–887

```
877 Если (FPCGComputeGraphContext* Context = static_cast<FPCGComputeGraphContext*>(InContext))
879   Объявляет — FSceneInterface* ComputeScene = PCGComputeGraphElementHelpers::GetSceneForCompute(InContext);
880   Если (Context->ComputeGraphInstance && Context->DataBinding && ComputeScene)
882     Вызывает ComputeFramework::AbortWork(ComputeScene, Context->DataBinding)
886 Вызывает ResetAsyncOperations(InContext)
```

<a id="sym-563527"></a>

## FPCGComputeGraphElement::ResetAsyncOperations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 889 · function

```
void FPCGComputeGraphElement::ResetAsyncOperations(FPCGContext * InContext) const
```

AST · строки 889–898

```
891 Вызывает check(IsInGameThread())
893 Если (InContext)
895   Объявляет — FPCGComputeGraphContext* Context = static_cast<FPCGComputeGraphContext*>(InContext);
896   Вызывает Context->ProvidersWithBufferExports.Reset()
```

<a id="sym-563528"></a>

## FPCGComputeGraphElement::CollectDebugDataPrepareActions

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 901 · function

```
void FPCGComputeGraphElement::CollectDebugDataPrepareActions(FPCGComputeGraphContext * InContext) const
```

AST · строки 901–955

```
903 Если (!InContext || !InContext->DataBinding)
905   Завершает вызов без значения
908 Объявляет — const bool bReadbackTextureDataOnInspect = CVarReadbackTextureDataOnInspect.GetValueOnGameThread();
910 Объявляет — auto CollectDebugDataPrepareAction = [InContext, bReadbackTextureDataOnInspect](FPCGDataToDebug& DataToDebug, bool bInIsInspecting) { if (const UPCGProxyForGPUData* ProxyData = Cast<UPCGProxyForGPUData>(DataToDebug.Data.Get())) { InContext->DebugDataPrepareActions.Add([&DataToDebug](FPCGComputeGraphContext* InContext) { const UPCGProxyForGPUData* ProxyData = CastChecked<UPCGProxyForGPUData>(DataToDebug.Data.Get()); UPCGProxyForGPUData::FReadbackResult Readback = ProxyData->GetCPUData(InContext); return Readback.bComplete; }); } else if (const UPCGTextureData* TextureData = Cast<UPCGTextureData>(DataToDebug.Data.Get())) { InContext->DebugDataPrepareActions.Add([&DataToDebug, bInIsInspecting, bReadbackTextureDataOnInspect](FPCGComputeGraphContext* InContext) { if (bInIsInspecting && !bReadbackTextureDataOnInspect) { return true; } // Duplicate and CPU-initialize the debug texture data. const UPCGTextureData* TextureData = CastChecked<UPCGTextureData>(DataToDebug.Data.Get()); TObjectPtr<UPCGTextureData> DuplicateTextureData = Cast<UPCGTextureData>(DataToDebug.DataPendingInit); if (!DuplicateTextureData) { DuplicateTextureData = InContext->NewObject_AnyThread<UPCGTextureData>(InContext, GetTransientPackage()); DuplicateTextureData->TexelSize = TextureData->TexelSize; DataToDebug.DataPendingInit = DuplicateTextureData; } return DuplicateTextureData->Initialize(TextureData->GetRefCountedTexture(), TextureData->TextureIndex, TextureData->GetTransform()); }); } };
946 Перебор — for (FPCGDataToDebug& DataToDebug : InContext->DataBinding->GetDataToDebugMutable())
948   Вызывает CollectDebugDataPrepareAction(DataToDebug, /*bIsInspecting=*/false)
951 Перебор — for (FPCGDataToDebug& DataToDebug : InContext->DataBinding->GetDataToInspectMutable())
953   Вызывает CollectDebugDataPrepareAction(DataToDebug, /*bIsInspecting=*/true)
```

<a id="sym-563529"></a>

## FPCGComputeGraphElement::CollectDebugDataPrepareActions::__anon5175ce6e0902

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 911 · function

```
FPCGComputeGraphElement::CollectDebugDataPrepareActions::__anon5175ce6e0902(FPCGDataToDebug& DataToDebug, bool bInIsInspecting)
```

Лямбда AST · строки 911–944

```
910 Захват лямбды — [InContext, bReadbackTextureDataOnInspect]
912 Если (const UPCGProxyForGPUData* ProxyData = Cast<UPCGProxyForGPUData>(DataToDebug.Data.Get()))
914   Вызывает InContext->DebugDataPrepareActions.Add([&DataToDebug](FPCGComputeGraphContext* InContext) { const UPCGProxyForGPUData* ProxyData = CastChecked<UPCGProxyForGPUData>(DataToDebug.Data.Get()); UPCGProxyForGPUData::FReadbackResult Readback = ProxyData->GetCPUData(InContext); return Readback.bComplete; })
921 Иначе
921   Если (const UPCGTextureData* TextureData = Cast<UPCGTextureData>(DataToDebug.Data.Get()))
923     Вызывает InContext->DebugDataPrepareActions.Add([&DataToDebug, bInIsInspecting, bReadbackTextureDataOnInspect](FPCGComputeGraphContext* InContext) { if (bInIsInspecting && !bReadbackTextureDataOnInspect) { return true; } // Duplicate and CPU-initialize the debug texture data. const UPCGTextureData* TextureData = CastChecked<UPCGTextureData>(DataToDebug.Data.Get()); TObjectPtr<UPCGTextureData> DuplicateTextureData = Cast<UPCGTextureData>(DataToDebug.DataPendingInit); if (!DuplicateTextureData) { DuplicateTextureData = InContext->NewObject_AnyThread<UPCGTextureData>(InContext, GetTransientPackage()); DuplicateTextureData->TexelSize = TextureData->TexelSize; DataToDebug.DataPendingInit = DuplicateTextureData; } return DuplicateTextureData->Initialize(TextureData->GetRefCountedTexture(), TextureData->TextureIndex, TextureData->GetTransform()); })
```

<a id="sym-563530"></a>

## FPCGComputeGraphElement::CollectDebugDataPrepareActions::__anon5175ce6e0902::__anon5175ce6e0a02

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 915 · function

```
FPCGComputeGraphElement::CollectDebugDataPrepareActions::__anon5175ce6e0902::__anon5175ce6e0a02(FPCGComputeGraphContext* InContext)
```

Лямбда AST · строки 915–919

```
914 Захват лямбды — [&DataToDebug]
916 Объявляет — const UPCGProxyForGPUData* ProxyData = CastChecked<UPCGProxyForGPUData>(DataToDebug.Data.Get());
917 Объявляет — UPCGProxyForGPUData::FReadbackResult Readback = ProxyData->GetCPUData(InContext);
918 Возвращает Readback.bComplete
```

<a id="sym-563531"></a>

## FPCGComputeGraphElement::CollectDebugDataPrepareActions::__anon5175ce6e0902::__anon5175ce6e0b02

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 924 · function

```
FPCGComputeGraphElement::CollectDebugDataPrepareActions::__anon5175ce6e0902::__anon5175ce6e0b02(FPCGComputeGraphContext* InContext)
```

Лямбда AST · строки 924–942

```
923 Захват лямбды — [&DataToDebug, bInIsInspecting, bReadbackTextureDataOnInspect]
925 Если (bInIsInspecting && !bReadbackTextureDataOnInspect)
927   Возвращает true
931 Объявляет — const UPCGTextureData* TextureData = CastChecked<UPCGTextureData>(DataToDebug.Data.Get());
932 Объявляет — TObjectPtr<UPCGTextureData> DuplicateTextureData = Cast<UPCGTextureData>(DataToDebug.DataPendingInit);
934 Если (!DuplicateTextureData)
936   Записывает в DuplicateTextureData значение InContext->NewObject_AnyThread<UPCGTextureData>(InContext, GetTransientPackage())
937   Записывает в DuplicateTextureData->TexelSize значение TextureData->TexelSize
938   Записывает в DataToDebug.DataPendingInit значение DuplicateTextureData
941 Возвращает DuplicateTextureData->Initialize(TextureData->GetRefCountedTexture(), TextureData->TextureIndex, TextureData->GetTransform())
```

<a id="sym-563532"></a>

## FPCGComputeGraphElement::ExecuteDebugDraw

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 957 · function

```
void FPCGComputeGraphElement::ExecuteDebugDraw(FPCGComputeGraphContext * InContext) const
```

AST · строки 957–1001

```
959 Если (!InContext || !InContext->DataBinding)
961   Завершает вызов без значения
964 Объявляет — const FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetConstPCGDataVisualizationRegistry();
966 Объявляет — TArray<FPCGDataToDebug>& AllDataToDebug = InContext->DataBinding->GetDataToDebugMutable();
968 Цикл — for (int Index = AllDataToDebug.Num() - 1; Index >= 0; --Index)
970   Объявляет — FPCGDataToDebug& DataToDebug = AllDataToDebug[Index];
971   Объявляет — const UPCGData* DataToDisplay = nullptr;
973   Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(DataToDebug.Data.Get()))
975     Объявляет — UPCGProxyForGPUData::FReadbackResult Readback = Proxy->GetCPUData(InContext);
976     Вызывает ensure(Readback.bComplete)
978     Записывает в DataToDisplay значение Readback.TaggedData.Data.Get()
980   Иначе
980     Если (Cast<UPCGTextureData>(DataToDebug.Data.Get()))
982       Записывает в DataToDisplay значение DataToDebug.DataPendingInit
984     Иначе
984       Если (Cast<UPCGTexture2DArrayData>(DataToDebug.Data.Get()))
986         Записывает в DataToDisplay значение DataToDebug.Data
989   Вызывает AllDataToDebug.RemoveAtSwap(Index)
991   Объявляет — const UPCGSettings* ProducerSettings = DataToDebug.ProducerSettings.Get();
993   Если (DataToDisplay && ProducerSettings)
995     Если (const IPCGDataVisualization* DataVis = DataVisRegistry.GetDataVisualization(DataToDisplay->GetClass()))
997       Вызывает DataVis->ExecuteDebugDisplay(InContext, ProducerSettings, DataToDisplay, InContext->GetTypedExecutionTarget<AActor>())
```

<a id="sym-563533"></a>

## FPCGComputeGraphElement::StoreDataForInspection

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 1003 · function

```
void FPCGComputeGraphElement::StoreDataForInspection(FPCGComputeGraphContext * InContext) const
```

AST · строки 1003–1080

```
1005 Если (!InContext || !InContext->DataBinding || !InContext->ExecutionSource.IsValid())
1007   Завершает вызов без значения
1011 Объявляет — TMap<const UPCGSettings*, FPCGDataCollection> SettingsToDataCollection;
1013 Перебор — for (FPCGDataToDebug& DataToInspect : InContext->DataBinding->GetDataToInspectMutable())
1015   Если (const UPCGSettings* ProducerSettings = DataToInspect.ProducerSettings.Get())
1017     Объявляет — FPCGDataCollection& DataCollection = SettingsToDataCollection.FindOrAdd(ProducerSettings);
1019     Если (const UPCGProxyForGPUData* ProxyData = Cast<UPCGProxyForGPUData>(DataToInspect.Data.Get()))
1021       Объявляет — UPCGProxyForGPUData::FReadbackResult Readback = ProxyData->GetCPUData(InContext);
1022       Объявляет — FPCGTaggedData TaggedData = Readback.TaggedData;
1023       Записывает в TaggedData.Pin значение DataToInspect.PinLabel
1024       Вызывает TaggedData.Tags.Append(DataToInspect.Tags)
1025       Вызывает DataCollection.TaggedData.Add(TaggedData)
1027     Иначе
1027       Если (Cast<UPCGTextureData>(DataToInspect.Data.Get()))
1029         Объявляет — const bool bReadbackTextureDataOnInspect = CVarReadbackTextureDataOnInspect.GetValueOnGameThread();
1031         Объявляет — FPCGTaggedData TaggedData;
1032         Записывает в TaggedData.Data значение bReadbackTextureDataOnInspect ? DataToInspect.DataPendingInit : DataToInspect.Data
1033         Записывает в TaggedData.Pin значение DataToInspect.PinLabel
1034         Записывает в TaggedData.Tags значение DataToInspect.Tags
1035         Вызывает DataCollection.TaggedData.Add(TaggedData)
1037       Иначе
1037         Если (Cast<UPCGTexture2DArrayData>(DataToInspect.Data.Get()))
1039           Объявляет — FPCGTaggedData TaggedData;
1040           Записывает в TaggedData.Data значение DataToInspect.Data
1041           Записывает в TaggedData.Pin значение DataToInspect.PinLabel
1042           Записывает в TaggedData.Tags значение DataToInspect.Tags
1043           Вызывает DataCollection.TaggedData.Add(TaggedData)
1048 Перебор — for (TPair<const UPCGSettings*, FPCGDataCollection>& SettingsAndData : SettingsToDataCollection)
1051   Вызывает SettingsAndData.Value.ComputeCrcs(/*bFullDataCrc=*/false)
1054   Объявляет — const UPCGNode* Node = nullptr;
1055   Если (const UPCGComputeGraph* ComputeGraph = InContext->ComputeGraph.Get())
1057     Цикл — for (int32 KernelIndex = 0; KernelIndex < ComputeGraph->GetNumKernels(); ++KernelIndex)
1059       Если (const UPCGComputeKernel* Kernel = Cast<UPCGComputeKernel>(ComputeGraph->GetKernel(KernelIndex)))
1061         Если (Kernel->GetSettings() == SettingsAndData.Key)
1063           Записывает в Node значение Kernel->GetNode()
1064           Выходит из ближайшего цикла или switch — break;
1070   Если (!Node)
1072     Записывает в Node значение Cast<UPCGNode>(SettingsAndData.Key->GetOuter())
1076   Вызывает InContext->ExecutionSource->GetExecutionState().GetInspection().StoreInspectionData(InContext->GetStack(), Node, /*InTimer=*/nullptr, /*InInputData=*/{}, SettingsAndData.Get<1>(), /*bUsedCache*/false)
1079 Вызывает InContext->DataBinding->GetDataToInspectMutable().Empty()
```

<a id="sym-563534"></a>

## FPCGComputeGraphElement::LogCompilationMessages

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 1082 · function

```
void FPCGComputeGraphElement::LogCompilationMessages(FPCGComputeGraphContext * InContext) const
```

AST · строки 1082–1141

```
1084 Если (InContext->ExecutionSource.IsValid() && InContext->GetStack())
1086   Операция — using FNodeAndCompileMessages = const TPair<TObjectKey<const UPCGNode>, TArray<FComputeKernelCompileMessage>>;
1087   Перебор — for (FNodeAndCompileMessages& NodeAndCompileMessages : InContext->ComputeGraph->KernelToCompileMessages)
1089     Перебор — for (const FComputeKernelCompileMessage& Message : NodeAndCompileMessages.Get<1>())
1093       Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::All;
1094       Если (Message.Type == FComputeKernelCompileMessage::EMessageType::Warning)
1096         Записывает в Verbosity значение ELogVerbosity::Warning
1098       Иначе
1098         Если (Message.Type == FComputeKernelCompileMessage::EMessageType::Error)
1100           Записывает в Verbosity значение ELogVerbosity::Error
1102         Иначе
1102           Если (Message.Text.Contains(TEXT("failed"), ESearchCase::IgnoreCase))
1107             Записывает в Verbosity значение ELogVerbosity::Error
1110       Если (Verbosity < ELogVerbosity::Log)
1112         Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
1114           Объявляет — FPCGStack StackWithNode = *InContext->GetStack();
1115           Вызывает StackWithNode.PushFrame(NodeAndCompileMessages.Get<0>().ResolveObjectPtr())
1117           Объявляет — FText LogText;
1119           Если (Message.Line != INDEX_NONE)
1121             Если (Message.ColumnStart != INDEX_NONE)
1123               Записывает в LogText значение FText::Format(LOCTEXT("ErrorWithLineColFormat", "[{0},{1}] {2}"), Message.Line, Message.ColumnStart, FText::FromString(Message.Text))
1125             Иначе
1127               Записывает в LogText значение FText::Format(LOCTEXT("ErrorWithLineFormat", "[{0}] {1}"), Message.Line, FText::FromString(Message.Text))
1130           Иначе
1132             Записывает в LogText значение FText::FromString(Message.Text)
1135           Вызывает PCGEditorModule->GetNodeVisualLogsMutable().Log(StackWithNode, Verbosity, LogText)
```

<a id="sym-563535"></a>

## FPCGComputeGraphElement::ComputeNodeOutputMemorySize

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 1145 · function

```
void FPCGComputeGraphElement::ComputeNodeOutputMemorySize(FPCGComputeGraphContext * InContext) const
```

AST · строки 1145–1183

```
1147 Вызывает check(IsInGameThread())
1149 Если (!InContext)
1151   Завершает вызов без значения
1154 Объявляет — const UPCGComputeGraph* ComputeGraph = InContext->ComputeGraph;
1155 Если (!ComputeGraph || !InContext->DataBinding)
1157   Завершает вызов без значения
1160 Цикл — for (int32 KernelIndex = 0; KernelIndex < ComputeGraph->KernelToNode.Num(); ++KernelIndex)
1162   Объявляет — const UPCGComputeKernel* Kernel = Cast<UPCGComputeKernel>(ComputeGraph->GetKernel(KernelIndex));
1163   Объявляет — const UPCGNode* Node = ComputeGraph->KernelToNode[KernelIndex].Get();
1164   Если (!Kernel || !Node)
1166     Переходит к следующей итерации — continue;
1169   Объявляет — TArray<FPCGPinPropertiesGPU> OutputPins;
1170   Вызывает Kernel->GetOutputPins(OutputPins)
1172   Объявляет — uint64 KernelMemorySize = 0;
1173   Перебор — for (const FPCGPinPropertiesGPU& OutputPin : OutputPins)
1175     Если (TSharedPtr<const FPCGDataCollectionDesc> DataDesc = InContext->DataBinding->GetCachedKernelPinDataDesc(Kernel, OutputPin.Label, /*bIsInput=*/false))
1177       Обновляет KernelMemorySize операцией += с PCGComputeHelpers::ComputeSizeBytes(DataDesc)
1181   Обновляет InContext->NodeOutputMemorySizes.FindOrAdd(Node) операцией += с KernelMemorySize
```

<a id="sym-563536"></a>

## UPCGComputeGraphSettings::UPCGComputeGraphSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 1186 · function

```
UPCGComputeGraphSettings::UPCGComputeGraphSettings()
```

AST · строки 1186–1191

```
1188 Ветка препроцессора — #if WITH_EDITOR
1189   Записывает в bExposeToLibrary значение false
```

<a id="sym-563537"></a>

## UPCGComputeGraphSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.cpp, строка 1193 · function

```
FPCGElementPtr UPCGComputeGraphSettings::CreateElement() const
```

AST · строки 1193–1196

```
1195 Возвращает MakeShared<FPCGComputeGraphElement>(ComputeGraphIndex)
```

<a id="sym-563538"></a>

## FPCGComputeGraphContext::IsComputeContext

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 43 · function

```
bool FPCGComputeGraphContext::IsComputeContext() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-563539"></a>

## FPCGComputeGraphContext::~FPCGComputeGraphContext

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 44 · prototype

```
FPCGComputeGraphContext::~FPCGComputeGraphContext()
```

[Разбор связанной реализации](symbols-0564.md#sym-563509)

<a id="sym-563540"></a>

## FPCGComputeGraphContext::HasPendingAsyncOperations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 46 · prototype

```
bool FPCGComputeGraphContext::HasPendingAsyncOperations() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563513)

<a id="sym-563541"></a>

## FPCGComputeGraphContext::ResolveComputeGraph

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 49 · prototype

```
bool FPCGComputeGraphContext::ResolveComputeGraph(const UPCGGraph * InGraph,uint32 GridSize,uint32 InComputeGraphIndex)
```

[Разбор связанной реализации](symbols-0564.md#sym-563514)

Комментарий исходника

```
Resolves and assigns ComputeGraph from the executor's compiler cache. Returns true if the graph was found.
```

<a id="sym-563542"></a>

## FPCGComputeGraphContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 52 · prototype

```
void FPCGComputeGraphContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0564.md#sym-563515)

<a id="sym-563543"></a>

## FPCGComputeGraphElement::FPCGComputeGraphElement

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 112 · prototype

```
FPCGComputeGraphElement::FPCGComputeGraphElement()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-563544"></a>

## FPCGComputeGraphElement::FPCGComputeGraphElement

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 113 · function

```
FPCGComputeGraphElement::FPCGComputeGraphElement(int32 InComputeGraphIndex)
```

AST · строки 113–115

```
114 Инициализирует — : ComputeGraphIndex(InComputeGraphIndex)
115 Пустое тело функции.
```

<a id="sym-563545"></a>

## FPCGComputeGraphElement::IsComputeGraphElement

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 119 · function

```
bool FPCGComputeGraphElement::IsComputeGraphElement() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–119

```
119 Возвращает true
```

<a id="sym-563546"></a>

## FPCGComputeGraphElement::operator ==

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 123 · prototype

```
bool FPCGComputeGraphElement::operator ==(const FPCGComputeGraphElement & Other) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563516)

Комментарий исходника

```
Return true if the elements are identical, used for change detection.
```

<a id="sym-563547"></a>

## FPCGComputeGraphElement::CreateContext

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 131 · function

```
FPCGContext * FPCGComputeGraphElement::CreateContext()
```

AST · строки 131–131

```
131 Возвращает new FPCGComputeGraphContext()
```

<a id="sym-563548"></a>

## FPCGComputeGraphElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 132 · prototype

```
bool FPCGComputeGraphElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563517)

<a id="sym-563549"></a>

## FPCGComputeGraphElement::PostExecuteInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 133 · prototype

```
void FPCGComputeGraphElement::PostExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563525)

<a id="sym-563550"></a>

## FPCGComputeGraphElement::AbortInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 134 · prototype

```
void FPCGComputeGraphElement::AbortInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563526)

<a id="sym-563551"></a>

## FPCGComputeGraphElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 135 · function

```
bool FPCGComputeGraphElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–135

```
135 Возвращает true
```

<a id="sym-563552"></a>

## FPCGComputeGraphElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 136 · function

```
bool FPCGComputeGraphElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-563553"></a>

## FPCGComputeGraphElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 139 · function

```
bool FPCGComputeGraphElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-563554"></a>

## FPCGComputeGraphElement::IsCacheable

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 142 · function

```
bool FPCGComputeGraphElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-563555"></a>

## FPCGComputeGraphElement::ResetAsyncOperations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 144 · prototype

```
void FPCGComputeGraphElement::ResetAsyncOperations(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563527)

<a id="sym-563556"></a>

## FPCGComputeGraphElement::CollectDebugDataPrepareActions

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 147 · prototype

```
void FPCGComputeGraphElement::CollectDebugDataPrepareActions(FPCGComputeGraphContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563528)

<a id="sym-563557"></a>

## FPCGComputeGraphElement::ExecuteDebugDraw

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 151 · prototype

```
void FPCGComputeGraphElement::ExecuteDebugDraw(FPCGComputeGraphContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563532)

Комментарий исходника

```
TODO: Debug draw has a special path here because the compute graph element represents a set of original elements which do not themselves
execute. Review if this can be reconciled or unified with the normal debug draw path.
```

<a id="sym-563558"></a>

## FPCGComputeGraphElement::StoreDataForInspection

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 153 · prototype

```
void FPCGComputeGraphElement::StoreDataForInspection(FPCGComputeGraphContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563533)

<a id="sym-563559"></a>

## FPCGComputeGraphElement::LogCompilationMessages

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 155 · prototype

```
void FPCGComputeGraphElement::LogCompilationMessages(FPCGComputeGraphContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563534)

<a id="sym-563560"></a>

## FPCGComputeGraphElement::ComputeNodeOutputMemorySize

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 159 · prototype

```
void FPCGComputeGraphElement::ComputeNodeOutputMemorySize(FPCGComputeGraphContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563535)

<a id="sym-563561"></a>

## UPCGComputeGraphSettings::UPCGComputeGraphSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 169 · prototype

```
UPCGComputeGraphSettings::UPCGComputeGraphSettings()
```

[Разбор связанной реализации](symbols-0564.md#sym-563536)

<a id="sym-563562"></a>

## UPCGComputeGraphSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGComputeGraphElement.h, строка 172 · prototype

```
FPCGElementPtr UPCGComputeGraphSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563537)

<a id="sym-563563"></a>

## UPCGCullPointsOutsideActorBoundsKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.cpp, строка 17 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGCullPointsOutsideActorBoundsKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 17–29

```
19 Вызывает check(InBinding)
22 Если (!ensure(InOutputPinLabel == PCGPinConstants::DefaultOutputLabel))
24   Возвращает nullptr
27 Объявляет — const FPCGKernelPin SourceKernelPin(GetKernelIndex(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
28 Возвращает InBinding->ComputeKernelPinDataDesc(SourceKernelPin)
```

<a id="sym-563564"></a>

## UPCGCullPointsOutsideActorBoundsKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.cpp, строка 31 · function

```
int UPCGCullPointsOutsideActorBoundsKernel::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 31–35

```
33 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> OutputPinDesc = InBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultOutputLabel, /*bIsInput=*/false);
34 Возвращает ensure(OutputPinDesc) ? OutputPinDesc->ComputeTotalElementCount() : 0
```

<a id="sym-563565"></a>

## UPCGCullPointsOutsideActorBoundsKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.cpp, строка 38 · function

```
void UPCGCullPointsOutsideActorBoundsKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 38–46

```
40 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
42 Объявляет — TObjectPtr<UPCGCullPointsOutsideActorBoundsDataInterface> NodeDI = InOutContext.NewObject_AnyThread<UPCGCullPointsOutsideActorBoundsDataInterface>(InObjectOuter);
43 Вызывает NodeDI->SetProducerKernel(this)
45 Вызывает OutDataInterfaces.Add(NodeDI)
```

<a id="sym-563566"></a>

## UPCGCullPointsOutsideActorBoundsKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.cpp, строка 49 · function

```
void UPCGCullPointsOutsideActorBoundsKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultInputLabel, EPCGDataType::Point. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает OutPins.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point)
```

<a id="sym-563567"></a>

## UPCGCullPointsOutsideActorBoundsKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.cpp, строка 54 · function

```
void UPCGCullPointsOutsideActorBoundsKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает OutPins.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point)
```

<a id="sym-563568"></a>

## UPCGCullPointsOutsideActorBoundsKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.h, строка 18 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGCullPointsOutsideActorBoundsKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563563)

Комментарий исходника

```
~Begin UPCGComputeKernel interface
```

<a id="sym-563569"></a>

## UPCGCullPointsOutsideActorBoundsKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.h, строка 19 · prototype

```
int UPCGCullPointsOutsideActorBoundsKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563564)

<a id="sym-563570"></a>

## UPCGCullPointsOutsideActorBoundsKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.h, строка 21 · function

```
const TCHAR * UPCGCullPointsOutsideActorBoundsKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/Elements/PCGCullPointsOutsideActorBounds.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("/Plugin/PCG/Private/Elements/PCGCullPointsOutsideActorBounds.usf")
```

<a id="sym-563571"></a>

## UPCGCullPointsOutsideActorBoundsKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.h, строка 22 · function

```
FString UPCGCullPointsOutsideActorBoundsKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGCullPointsOutsideActorBoundsCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("PCGCullPointsOutsideActorBoundsCS")
```

<a id="sym-563572"></a>

## UPCGCullPointsOutsideActorBoundsKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.h, строка 23 · prototype

```
void UPCGCullPointsOutsideActorBoundsKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563565)

<a id="sym-563573"></a>

## UPCGCullPointsOutsideActorBoundsKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.h, строка 25 · prototype

```
void UPCGCullPointsOutsideActorBoundsKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563566)

<a id="sym-563574"></a>

## UPCGCullPointsOutsideActorBoundsKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCullPointsOutsideActorBoundsKernel.h, строка 26 · prototype

```
void UPCGCullPointsOutsideActorBoundsKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563567)

<a id="sym-563575"></a>

## UPCGCustomHLSLSettings::UPCGCustomHLSLSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 39 · function

```
UPCGCustomHLSLSettings::UPCGCustomHLSLSettings()
```

AST · строки 39–52

```
41 Записывает в bExecuteOnGPU значение true
43 Ветка препроцессора — #if WITH_EDITOR
44   Если (!HasAnyFlags(RF_ClassDefaultObject) && !FPCGContext::IsInitializingSettings())
46     Если (!UPCGComputeSource::OnModifiedDelegate.IsBoundToObject(this))
48       Вызывает UPCGComputeSource::OnModifiedDelegate.AddUObject(this, &UPCGCustomHLSLSettings::OnComputeSourceModified)
```

<a id="sym-563576"></a>

## UPCGCustomHLSLSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 55 · function

```
void UPCGCustomHLSLSettings::PostLoad()
```

AST · строки 55–93

```
57 Вызывает Super::PostLoad()
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (PointCount_DEPRECATED > 0)
62     Записывает в NumElements значение PointCount_DEPRECATED
63     Записывает в PointCount_DEPRECATED значение 0
66   Если (NumElements2D_DEPRECATED.X > 0 || NumElements2D_DEPRECATED.Y > 0)
68     Записывает в NumElementsX значение NumElements2D_DEPRECATED.X
69     Записывает в NumElementsY значение NumElements2D_DEPRECATED.Y
70     Записывает в NumElements2D_DEPRECATED значение FIntPoint(0, 0)
73   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGCustomHLSLAttributeCreationSettingsToggle)
77     Записывает в bPerPinAttributeCreationSettings значение false
78     Перебор — for (const FPCGPinPropertiesGPU& OutputPin : OutputPins)
80       Если (OutputPin.PropertiesGPU.CreatedKernelAttributeKeys.Num() > 0)
82         Записывает в bPerPinAttributeCreationSettings значение true
83         Выходит из ближайшего цикла или switch — break;
90 Вызывает UpdatePinSettings()
91 Вызывает UpdateAttributeKeys()
92 Вызывает UpdateDeclarations()
```

<a id="sym-563577"></a>

## UPCGCustomHLSLSettings::PostInitProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 95 · function

```
void UPCGCustomHLSLSettings::PostInitProperties()
```

AST · строки 95–111

```
97 Вызывает Super::PostInitProperties()
102 Если (PCGHelpers::IsNewObjectAndNotDefault(this))
104   Записывает в bUseLegacyDataCollectionAPI значение false
108 Вызывает UpdatePinSettings()
109 Вызывает UpdateAttributeKeys()
110 Вызывает UpdateDeclarations()
```

<a id="sym-563578"></a>

## UPCGCustomHLSLSettings::BeginDestroy

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 113 · function

```
void UPCGCustomHLSLSettings::BeginDestroy()
```

AST · строки 113–118

```
115 Вызывает UPCGComputeSource::OnModifiedDelegate.RemoveAll(this)
117 Вызывает Super::BeginDestroy()
```

<a id="sym-563579"></a>

## UPCGCustomHLSLSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 121 · function

```
TArray<FPCGPinProperties> UPCGCustomHLSLSettings::OutputPinProperties() const
```

AST · строки 121–126

```
123 Объявляет — TArray<FPCGPinProperties> PinProperties;
124 Вызывает Algo::Transform(OutputPins, PinProperties, [](const FPCGPinPropertiesGPU& InPropertiesGPU) { return InPropertiesGPU; })
125 Возвращает PinProperties
```

<a id="sym-563580"></a>

## UPCGCustomHLSLSettings::OutputPinProperties::__anon54038f830102

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 124 · function

```
UPCGCustomHLSLSettings::OutputPinProperties::__anon54038f830102(const FPCGPinPropertiesGPU& InPropertiesGPU)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Возвращает InPropertiesGPU
```

<a id="sym-563581"></a>

## UPCGCustomHLSLSettings::PreEditChange

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 129 · function

```
void UPCGCustomHLSLSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 129–140

```
131 Вызывает Super::PreEditChange(PropertyAboutToChange)
134 Если (PropertyAboutToChange && (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, Label) || PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, AllowedTypes)))
138   Записывает в InputPinsPreEditChange значение InputPins
```

<a id="sym-563582"></a>

## UPCGCustomHLSLSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 142 · function

```
void UPCGCustomHLSLSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 142–255

```
144 Объявляет — const FName MemberProperty = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
145 Объявляет — const FName Property = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
148 Если (Property == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, AllowedTypes))
150   Объявляет — const FPCGDataTypeIdentifier ElementType = GetElementType();
151   Объявляет — const bool bIsOutputPin = (MemberProperty == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, OutputPins));
152   Объявляет — const bool bInputForced = !bIsOutputPin && IsProcessorKernel() && !InputPins.IsEmpty() && InputPins[0].AllowedTypes != ElementType;
153   Объявляет — const bool bOutputForced = bIsOutputPin && (IsGeneratorKernel() || IsProcessorKernel()) && !OutputPins.IsEmpty() && OutputPins[0].AllowedTypes != ElementType;
155   Если (bInputForced || bOutputForced)
157     Объявляет — const FName PinLabel = bIsOutputPin ? OutputPins[0].Label : InputPins[0].Label;
158     Вызывает UE_LOGF(LogPCG, Warning, "Custom HLSL: cannot change pin '%ls' type. Kernel type '%ls' forces this pin to '%ls'. Switch the kernel type to 'Custom' to author primary pin types manually.", *PinLabel.ToString(), *UEnum::GetValueAsString(KernelType), *ElementType.ToString())
166 Вызывает UpdatePinSettings()
167 Вызывает UpdateAttributeKeys()
169 Если (MemberProperty == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, OutputPins) && Property == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, OutputPins) && PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
174   Если (const FPCGPinProperties* FirstInputPin = GetFirstInputPinProperties())
176     Вызывает check(!OutputPins.IsEmpty())
178     Объявляет — FPCGPinPropertiesGPU& PinProps = OutputPins.Last();
179     Вызывает PinProps.PropertiesGPU.PinsToInititalizeFrom.Add(FirstInputPin->Label)
182 Иначе
182   Если (MemberProperty == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, InputPins) && Property == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, AllowedTypes) && InputPinsPreEditChange.Num() == InputPins.Num())
188     Цикл — for (int32 PinIndex = 0; PinIndex < InputPins.Num(); ++PinIndex)
190       Объявляет — const bool bWasTexture = InputPinsPreEditChange[PinIndex].AllowedTypes.IsChildOf(EPCGDataType::BaseTexture);
191       Объявляет — const bool bIsTexture = InputPins[PinIndex].AllowedTypes.IsChildOf(EPCGDataType::BaseTexture);
192       Если (!bWasTexture && bIsTexture)
194         Записывает в InputPins[PinIndex].bAllowMultipleData значение false
198   Иначе
198     Если (MemberProperty == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, InputPins) && Property == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, Label) && InputPinsPreEditChange.Num() == InputPins.Num())
203       Цикл — for (int32 Index = 0; Index < InputPinsPreEditChange.Num(); ++Index)
205         Объявляет — const FName InputLabelBeforeChange = InputPinsPreEditChange[Index].Label;
206         Объявляет — const FName InputLabelAfterChange = InputPins[Index].Label;
208         Если (InputLabelBeforeChange != InputLabelAfterChange)
210           Перебор — for (FPCGPinPropertiesGPU& OutPinProps : OutputPins)
212             Перебор — for (FName& InitPinLabel : OutPinProps.PropertiesGPU.PinsToInititalizeFrom)
214               Если (InitPinLabel == InputLabelBeforeChange)
216                 Записывает в InitPinLabel значение InputLabelAfterChange
227 Если (Property == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, Label))
229   Объявляет — auto SanitizePinLabel = [](FPCGPinProperties& PinProps) { if (!PCGComputeHelpers::IsValidHLSLPinLabel(PinProps.Label)) { const FString OriginalLabel = PinProps.Label.ToString(); const FString SanitizedLabel = PCGComputeHelpers::SanitizePinLabelForHLSL(PinProps.Label); PinProps.Label = FName(SanitizedLabel); UE_LOGF(LogPCG, Warning, "Pin label '%ls' contained invalid HLSL characters and was sanitized to '%ls'.", *OriginalLabel, *SanitizedLabel); } };
241   Перебор — for (FPCGPinProperties& PinProps : InputPins)
243     Вызывает SanitizePinLabel(PinProps)
246   Перебор — for (FPCGPinPropertiesGPU& PinProps : OutputPins)
248     Вызывает SanitizePinLabel(PinProps)
252 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
254 Вызывает UpdateDeclarations()
```

<a id="sym-563583"></a>

## UPCGCustomHLSLSettings::PostEditChangeProperty::__anon54038f830202

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 230 · function

```
UPCGCustomHLSLSettings::PostEditChangeProperty::__anon54038f830202(FPCGPinProperties& PinProps)
```

Лямбда AST · строки 230–239

```
229 Захват лямбды — []
231 Если (!PCGComputeHelpers::IsValidHLSLPinLabel(PinProps.Label))
233   Объявляет — const FString OriginalLabel = PinProps.Label.ToString();
234   Объявляет — const FString SanitizedLabel = PCGComputeHelpers::SanitizePinLabelForHLSL(PinProps.Label);
235   Записывает в PinProps.Label значение FName(SanitizedLabel)
237   Вызывает UE_LOGF(LogPCG, Warning, "Pin label '%ls' contained invalid HLSL characters and was sanitized to '%ls'.", *OriginalLabel, *SanitizedLabel)
```

<a id="sym-563584"></a>

## UPCGCustomHLSLSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 258 · function

```
FPCGElementPtr UPCGCustomHLSLSettings::CreateElement() const
```

AST · строки 258–261

```
260 Возвращает MakeShared<FPCGCustomHLSLElement>()
```

<a id="sym-563585"></a>

## UPCGCustomHLSLSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 264 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGCustomHLSLSettings::GetPreconfiguredInfo() const
```

AST · строки 264–267

```
266 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EPCGKernelType>()
```

<a id="sym-563586"></a>

## UPCGCustomHLSLSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 269 · function

```
EPCGChangeType UPCGCustomHLSLSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 269–283

```
271 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName);
273 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, ShaderSource) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, ShaderFunctions))
276   Обновляет ChangeType операцией |= с EPCGChangeType::ShaderSource
280 Обновляет ChangeType операцией |= с EPCGChangeType::Structural
282 Возвращает ChangeType
```

<a id="sym-563587"></a>

## UPCGCustomHLSLSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 286 · function

```
bool UPCGCustomHLSLSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

AST · строки 286–329

```
288 Если (!Super::IsPinUsedByNodeExecution(InPin))
290   Возвращает false
293 Если (InPin)
295   Объявляет — const FName PinLabel = InPin->Properties.Label;
298   Если (IsProcessorKernel() && (PinLabel == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElements) || PinLabel == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsX) || PinLabel == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsY) || PinLabel == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsZ)))
304     Возвращает false
308   Если (IsGeneratorKernel())
310     Объявляет — const EPCGElementDimension Dim = GetElementDimension();
312     Если (PinLabel == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElements))
314       Возвращает Dim == EPCGElementDimension::One
316     Иначе
316       Если (PinLabel == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsX) || PinLabel == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsY))
319         Возвращает Dim > EPCGElementDimension::One
321       Иначе
321         Если (PinLabel == GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsZ))
323           Возвращает Dim > EPCGElementDimension::Two
328 Возвращает true
```

<a id="sym-563588"></a>

## UPCGCustomHLSLSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 331 · function

```
void UPCGCustomHLSLSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

AST · строки 331–367

```
333 Если (const UEnum* EnumPtr = StaticEnum<EPCGKernelType>())
335   Если (EnumPtr->IsValidEnumValue(PreconfiguredInfo.PreconfiguredIndex))
337     Записывает в KernelType значение EPCGKernelType(PreconfiguredInfo.PreconfiguredIndex)
340     Если (IsGeneratorKernel())
342       Вызывает InputPins.Empty()
345     Ветка препроцессора — #if WITH_EDITOR
346       Вызывает UpdatePinSettings()
350     Если (const FPCGPinProperties* FirstInputPin = GetFirstInputPinProperties())
352       Если (!OutputPins.IsEmpty())
354         Объявляет — FPCGPinPropertiesGPU& PinProps = OutputPins.Last();
355         Вызывает PinProps.PropertiesGPU.PinsToInititalizeFrom.Add(FirstInputPin->Label)
359     Ветка препроцессора — #if WITH_EDITOR
360       Вызывает UpdateDeclarations()
363       Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Structural)
```

<a id="sym-563589"></a>

## UPCGCustomHLSLSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 369 · function

```
FString UPCGCustomHLSLSettings::GetAdditionalTitleInformation() const
```

AST · строки 369–377

```
371 Если (const UEnum* EnumPtr = StaticEnum<EPCGKernelType>())
373   Возвращает EnumPtr->GetDisplayNameTextByValue(static_cast<int64>(KernelType)).ToString()
376 Возвращает FString()
```

<a id="sym-563590"></a>

## UPCGCustomHLSLSettings::GetFirstInputPinProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 379 · function

```
const FPCGPinProperties * UPCGCustomHLSLSettings::GetFirstInputPinProperties() const
```

AST · строки 379–382

```
381 Возвращает !InputPins.IsEmpty() ? &InputPins[0] : nullptr
```

<a id="sym-563591"></a>

## UPCGCustomHLSLSettings::GetFirstOutputPinProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 384 · function

```
const FPCGPinPropertiesGPU * UPCGCustomHLSLSettings::GetFirstOutputPinProperties() const
```

AST · строки 384–387

```
386 Возвращает !OutputPins.IsEmpty() ? &OutputPins[0] : nullptr
```

<a id="sym-563592"></a>

## UPCGCustomHLSLSettings::GetElementDimension

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 389 · function

```
EPCGElementDimension UPCGCustomHLSLSettings::GetElementDimension() const
```

AST · строки 389–409

```
391 Выбор ветви — switch (KernelType)
393   Ветка EPCGKernelType::PointGenerator
394   Ветка EPCGKernelType::PointProcessor
395   Ветка EPCGKernelType::AttributeSetProcessor
396   Ветка EPCGKernelType::AttributeSetGenerator
397   Ветка EPCGKernelType::Custom
398     Возвращает EPCGElementDimension::One
399   Ветка EPCGKernelType::TextureGenerator
400   Ветка EPCGKernelType::TextureProcessor
401     Возвращает EPCGElementDimension::Two
402   Ветка EPCGKernelType::TextureArrayGenerator
403   Ветка EPCGKernelType::TextureArrayProcessor
404     Возвращает EPCGElementDimension::Three
405   Ветка default
406     Вызывает checkNoEntry()
407     Возвращает EPCGElementDimension::One
```

<a id="sym-563593"></a>

## UPCGCustomHLSLSettings::GetElementType

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 411 · function

```
FPCGDataTypeIdentifier UPCGCustomHLSLSettings::GetElementType() const
```

AST · строки 411–431

```
413 Выбор ветви — switch (KernelType)
415   Ветка EPCGKernelType::PointGenerator
416   Ветка EPCGKernelType::PointProcessor
417     Возвращает FPCGDataTypeInfoPoint::AsId()
418   Ветка EPCGKernelType::TextureGenerator
419   Ветка EPCGKernelType::TextureProcessor
420     Возвращает FPCGDataTypeInfoTexture2DSingleBase::AsId()
421   Ветка EPCGKernelType::TextureArrayGenerator
422   Ветка EPCGKernelType::TextureArrayProcessor
423     Возвращает FPCGDataTypeInfoTexture2DArray::AsId()
424   Ветка EPCGKernelType::AttributeSetProcessor
425   Ветка EPCGKernelType::AttributeSetGenerator
426     Возвращает FPCGDataTypeInfoParam::AsId()
427   Ветка default
429     Возвращает EPCGDataType::None
```

<a id="sym-563594"></a>

## UPCGCustomHLSLSettings::GetDeclarationsText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 434 · function

```
FString UPCGCustomHLSLSettings::GetDeclarationsText() const
```

AST · строки 434–437

```
436 Возвращает InputDeclarations + TEXT("\n\n") + OutputDeclarations + TEXT("\n\n") + HelperDeclarations
```

<a id="sym-563595"></a>

## UPCGCustomHLSLSettings::GetFunctionsText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 439 · function

```
FString UPCGCustomHLSLSettings::GetFunctionsText() const
```

AST · строки 439–442

```
441 Возвращает ShaderFunctions
```

<a id="sym-563596"></a>

## UPCGCustomHLSLSettings::GetSourceText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 444 · function

```
FString UPCGCustomHLSLSettings::GetSourceText() const
```

AST · строки 444–447

```
446 Возвращает ShaderSource
```

<a id="sym-563597"></a>

## UPCGCustomHLSLSettings::SetFunctionsText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 449 · function

```
void UPCGCustomHLSLSettings::SetFunctionsText(const FString & InText)
```

AST · строки 449–465

```
451 Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, ShaderFunctions);
452 Объявляет — FProperty* Property = FindFProperty<FProperty>(StaticClass(), PropertyName);
453 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
456 Объявляет — FScopedTransaction Transaction(LOCTEXT("OnSetShaderFunctionsText", "Set Functions Text"));
458 Вызывает PreEditChange(Property)
459 Вызывает Modify()
460 Записывает в ShaderFunctions значение InText
461 Вызывает PostEditChangeProperty(PropertyChangedEvent)
464 Вызывает OnSettingsChangedDelegate.Broadcast(this, GetChangeTypeForProperty(PropertyName))
```

<a id="sym-563598"></a>

## UPCGCustomHLSLSettings::SetSourceText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 467 · function

```
void UPCGCustomHLSLSettings::SetSourceText(const FString & InText)
```

AST · строки 467–483

```
469 Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, ShaderSource);
470 Объявляет — FProperty* Property = FindFProperty<FProperty>(StaticClass(), PropertyName);
471 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
474 Объявляет — FScopedTransaction Transaction(LOCTEXT("OnSetShaderSourceText", "Set Source Text"));
476 Вызывает PreEditChange(Property)
477 Вызывает Modify()
478 Записывает в ShaderSource значение InText
479 Вызывает PostEditChangeProperty(PropertyChangedEvent)
482 Вызывает OnSettingsChangedDelegate.Broadcast(this, GetChangeTypeForProperty(PropertyName))
```

<a id="sym-563599"></a>

## UPCGCustomHLSLSettings::IsReadOnly

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 485 · function

```
bool UPCGCustomHLSLSettings::IsReadOnly() const
```

Результат определяет оператор != для левого операнда KernelSourceOverride и правого операнда nullptr.

AST · строки 485–488

```
487 Возвращает KernelSourceOverride != nullptr
```

<a id="sym-563600"></a>

## UPCGCustomHLSLSettings::SetKernelType

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 490 · function

```
void UPCGCustomHLSLSettings::SetKernelType(EPCGKernelType InKernelType)
```

AST · строки 490–502

```
492 Записывает в KernelType значение InKernelType
495 Если (IsGeneratorKernel())
497   Вызывает InputPins.Empty()
500 Вызывает UpdatePinSettings()
501 Вызывает UpdateDeclarations()
```

<a id="sym-563601"></a>

## UPCGCustomHLSLSettings::CreateKernels

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 504 · function

```
void UPCGCustomHLSLSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

AST · строки 504–523

```
506 Объявляет — PCGKernelHelpers::FCreateKernelParams CreateParams(InObjectOuter, this, InNode);
508 Вызывает CreateParams.NodeInputPinsToWire.Empty(InputPins.Num())
509 Вызывает Algo::Transform(InputPins, CreateParams.NodeInputPinsToWire, [](const FPCGPinProperties& InProps) { return InProps.Label; })
511 Вызывает CreateParams.NodeOutputPinsToWire.Empty(OutputPins.Num())
512 Вызывает Algo::Transform(OutputPins, CreateParams.NodeOutputPinsToWire, [](const FPCGPinProperties& InProps) { return InProps.Label; })
514 Объявляет — UPCGCustomHLSLKernel* Kernel = PCGKernelHelpers::CreateKernel<UPCGCustomHLSLKernel>(InOutContext, CreateParams, OutKernels, OutEdges);
516 Перебор — for (const FPCGPinPropertiesGPU& OutputPin : OutputPins)
518   Если (OutputPin.PropertiesGPU.bInitializeToZero)
520     Вызывает Kernel->SetOutputPinRequiresZeroInitialization(OutputPin.Label)
```

<a id="sym-563602"></a>

## UPCGCustomHLSLSettings::CreateKernels::__anon54038f830302

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 509 · function

```
UPCGCustomHLSLSettings::CreateKernels::__anon54038f830302(const FPCGPinProperties& InProps)
```

Лямбда AST · строки 509–509

```
509 Захват лямбды — []
509 Возвращает InProps.Label
```

<a id="sym-563603"></a>

## UPCGCustomHLSLSettings::CreateKernels::__anon54038f830402

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 512 · function

```
UPCGCustomHLSLSettings::CreateKernels::__anon54038f830402(const FPCGPinProperties& InProps)
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — []
512 Возвращает InProps.Label
```

<a id="sym-563604"></a>

## UPCGCustomHLSLSettings::GetAllowedInputTypes

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 525 · function

```
TArray<FPCGDataTypeIdentifier> UPCGCustomHLSLSettings::GetAllowedInputTypes()
```

Возвращает результат PCGComputeHelpers::GetAllowedInputTypesList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает PCGComputeHelpers::GetAllowedInputTypesList()
```

<a id="sym-563605"></a>

## UPCGCustomHLSLSettings::GetAllowedOutputTypes

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 530 · function

```
TArray<FPCGDataTypeIdentifier> UPCGCustomHLSLSettings::GetAllowedOutputTypes()
```

Возвращает результат PCGComputeHelpers::GetAllowedOutputTypesList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает PCGComputeHelpers::GetAllowedOutputTypesList()
```

<a id="sym-563606"></a>

## UPCGCustomHLSLSettings::GetOutputPinPropertiesGPU

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 536 · function

```
const FPCGPinPropertiesGPU * UPCGCustomHLSLSettings::GetOutputPinPropertiesGPU(const FName & InPinLabel) const
```

AST · строки 536–542

```
538 Возвращает OutputPins.FindByPredicate([InPinLabel](const FPCGPinPropertiesGPU& InProperties) { return InProperties.Label == InPinLabel; })
```

<a id="sym-563607"></a>

## UPCGCustomHLSLSettings::GetOutputPinPropertiesGPU::__anon54038f830502

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 539 · function

```
UPCGCustomHLSLSettings::GetOutputPinPropertiesGPU::__anon54038f830502(const FPCGPinPropertiesGPU& InProperties)
```

Лямбда AST · строки 539–541

```
538 Захват лямбды — [InPinLabel]
540 Возвращает InProperties.Label == InPinLabel
```

<a id="sym-563608"></a>

## UPCGCustomHLSLSettings::UpdateDeclarations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 545 · function

```
void UPCGCustomHLSLSettings::UpdateDeclarations()
```

AST · строки 545–553

```
548 Вызывает UpdateInputDeclarations()
549 Вызывает UpdateOutputDeclarations()
550 Вызывает UpdateHelperDeclarations()
```

<a id="sym-563609"></a>

## UPCGCustomHLSLSettings::UpdateInputDeclarations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 555 · function

```
void UPCGCustomHLSLSettings::UpdateInputDeclarations()
```

AST · строки 555–907

```
557 Вызывает InputDeclarations.Reset()
561 Если (IsGeneratorKernel())
563   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT CONSTANTS ***/\n\n")
565   Выбор ветви — switch (GetElementDimension())
567     Ветка EPCGElementDimension::One
568       Обновляет InputDeclarations операцией += с TEXT("const uint NumElements;\n\n")
569       Выходит из ближайшего цикла или switch — break;
570     Ветка EPCGElementDimension::Two
571       Обновляет InputDeclarations операцией += с TEXT("const uint2 NumElements;\n\n")
572       Выходит из ближайшего цикла или switch — break;
573     Ветка EPCGElementDimension::Three
574       Обновляет InputDeclarations операцией += с TEXT("const uint3 NumElements;\n\n")
575       Выходит из ближайшего цикла или switch — break;
576     Ветка EPCGElementDimension::Four
577       Обновляет InputDeclarations операцией += с TEXT("const uint4 NumElements;\n\n")
578       Выходит из ближайшего цикла или switch — break;
579     Ветка default
580       Вызывает checkNoEntry()
584 Обновляет InputDeclarations операцией += с TEXT("/*** INPUT PER-THREAD CONSTANTS ***/\n\n")
585 Обновляет InputDeclarations операцией += с TEXT("const uint ThreadIndex;\n")
587 Если (IsProcessorKernel())
589   Объявляет — const FPCGPinProperties* InputPin = GetFirstInputPinProperties();
590   Объявляет — const FPCGPinPropertiesGPU* OutputPin = GetFirstOutputPinProperties();
592   Если (InputPin && OutputPin)
594     Обновляет InputDeclarations операцией += с FString::Format(TEXT( "const uint {0}_DataIndex;\n" "const uint {1}_DataIndex;\n"), { InputPin->Label.ToString(), OutputPin->Label.ToString() })
600 Иначе
600   Если (IsGeneratorKernel())
602     Если (const FPCGPinPropertiesGPU* PointProcessingOutputPin = GetFirstOutputPinProperties())
604       Обновляет InputDeclarations операцией += с FString::Format( TEXT("const uint {0}_DataIndex;\n"), { PointProcessingOutputPin->Label.ToString() })
610 Если (!IsCustomKernel())
612   Выбор ветви — switch (GetElementDimension())
614     Ветка EPCGElementDimension::One
615       Обновляет InputDeclarations операцией += с TEXT("const uint ElementIndex;\n")
616       Выходит из ближайшего цикла или switch — break;
617     Ветка EPCGElementDimension::Two
618       Обновляет InputDeclarations операцией += с TEXT("const uint2 ElementIndex;\n")
619       Выходит из ближайшего цикла или switch — break;
620     Ветка EPCGElementDimension::Three
621       Обновляет InputDeclarations операцией += с TEXT("const uint3 ElementIndex;\n")
622       Выходит из ближайшего цикла или switch — break;
623     Ветка EPCGElementDimension::Four
624       Обновляет InputDeclarations операцией += с TEXT("const uint4 ElementIndex;\n")
625       Выходит из ближайшего цикла или switch — break;
626     Ветка default
627       Вызывает ensure(false)
628       Выходит из ближайшего цикла или switch — break;
632 Обновляет InputDeclarations операцией += с TEXT("\n")
635 Объявляет — TArray<FString> DataCollectionDataPins;
636 Объявляет — TArray<FString> PointDataPins;
637 Объявляет — TArray<FString> LandscapeDataPins;
638 Объявляет — TArray<FString> TextureDataPins;
639 Объявляет — TArray<FString> TextureArrayDataPins;
640 Объявляет — TArray<FString> VirtualTextureDataPins;
641 Объявляет — TArray<FString> RawBufferDataPins;
642 Объявляет — TArray<FString> StaticMeshDataPins;
644 Перебор — for (const FPCGPinProperties& Pin : InputPinProperties())
646   Если (PCGComputeHelpers::IsTypeAllowedInDataCollection(Pin.AllowedTypes))
648     Вызывает DataCollectionDataPins.Add(Pin.Label.ToString())
651   Если (!!(Pin.AllowedTypes & EPCGDataType::Point))
653     Вызывает PointDataPins.Add(Pin.Label.ToString())
656   Если (!!(Pin.AllowedTypes & EPCGDataType::Landscape))
658     Вызывает LandscapeDataPins.Add(Pin.Label.ToString())
661   Если (!!(Pin.AllowedTypes & EPCGDataType::BaseTexture))
663     Вызывает TextureDataPins.Add(Pin.Label.ToString())
666   Если (!!(Pin.AllowedTypes & FPCGDataTypeInfoTexture2DArray::AsId()))
668     Вызывает TextureArrayDataPins.Add(Pin.Label.ToString())
671   Если (!!(Pin.AllowedTypes & EPCGDataType::VirtualTexture))
673     Вызывает VirtualTextureDataPins.Add(Pin.Label.ToString())
676   Если (!!(Pin.AllowedTypes & FPCGDataTypeInfoRawBuffer::AsId()))
678     Вызывает RawBufferDataPins.Add(Pin.Label.ToString())
681   Если (!!(Pin.AllowedTypes & EPCGDataType::StaticMeshResource))
683     Вызывает StaticMeshDataPins.Add(Pin.Label.ToString())
687 Если (!DataCollectionDataPins.IsEmpty())
689   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT DATA FUNCTIONS ***/\n\n")
691   Объявляет — const bool bMultiPin = DataCollectionDataPins.Num() > 1;
693   Если (bMultiPin)
695     Обновляет InputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(DataCollectionDataPins, TEXT(", ")) + TEXT("\n")
698   Обновляет InputDeclarations операцией += с FString::Format(TEXT( "uint {0}_GetNumData();\n" "uint {0}_GetNumElements();\n" "uint {0}_GetNumElements(uint DataIndex);\n" "\n" "// Valid types: bool, int, float, float2, float3, float4, Rotator (float3), Quat (float4), Transform (float4x4), StringKey (int), Name (int)\n" "\n" "{type} {0}_Get{type}(uint DataIndex, uint ElementIndex, 'AttributeName');\n" "\n" "// Example: {0}_GetFloat({0}_DataIndex, ElementIndex, 'MyFloatAttr');\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : DataCollectionDataPins[0] })
710   Обновляет InputDeclarations операцией += с TEXT("\n")
713 Если (!PointDataPins.IsEmpty())
715   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT POINT DATA FUNCTIONS ***/\n\n")
717   Объявляет — const bool bMultiPin = PointDataPins.Num() > 1;
719   Если (bMultiPin)
721     Обновляет InputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(PointDataPins, TEXT(", ")) + TEXT("\n\n")
724   Обновляет InputDeclarations операцией += с FString::Format(TEXT( "float3 {0}_GetPosition(uint DataIndex, uint ElementIndex);\n" "float4 {0}_GetRotation(uint DataIndex, uint ElementIndex);\n" "float3 {0}_GetScale(uint DataIndex, uint ElementIndex);\n" "float3 {0}_GetBoundsMin(uint DataIndex, uint ElementIndex);\n" "float3 {0}_GetBoundsMax(uint DataIndex, uint ElementIndex);\n" "float4 {0}_GetColor(uint DataIndex, uint ElementIndex);\n" "float {0}_GetDensity(uint DataIndex, uint ElementIndex);\n" "int {0}_GetSeed(uint DataIndex, uint ElementIndex);\n" "float {0}_GetSteepness(uint DataIndex, uint ElementIndex);\n" "float4x4 {0}_GetPointTransform(uint DataIndex, uint ElementIndex);\n" "bool {0}_IsPointRemoved(uint DataIndex, uint ElementIndex);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : PointDataPins[0] })
738   Обновляет InputDeclarations операцией += с TEXT("\n")
741 Если (!LandscapeDataPins.IsEmpty())
743   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT LANDSCAPE DATA FUNCTIONS ***/\n\n")
745   Объявляет — const bool bMultiPin = LandscapeDataPins.Num() > 1;
747   Если (bMultiPin)
749     Обновляет InputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(LandscapeDataPins, TEXT(", ")) + TEXT("\n\n")
752   Обновляет InputDeclarations операцией += с FString::Format(TEXT( "float {0}_GetHeight(float3 WorldPos);\n" "float3 {0}_GetNormal(float3 WorldPos);\n" "float3 {0}_GetBaseColor(float3 WorldPos);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : LandscapeDataPins[0] })
758   Обновляет InputDeclarations операцией += с TEXT("\n")
761 Если (!TextureDataPins.IsEmpty())
763   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT TEXTURE 2D DATA FUNCTIONS ***/\n\n")
765   Объявляет — const bool bMultiPin = TextureDataPins.Num() > 1;
767   Если (bMultiPin)
769     Обновляет InputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(TextureDataPins, TEXT(", ")) + TEXT("\n\n")
772   Обновляет InputDeclarations операцией += с FString::Format(TEXT( "uint {0}_GetNumData();\n" "uint2 {0}_GetNumElements(uint DataIndex);\n" "// Computes an unclamped texture coordinate.\n" "float2 {0}_GetTexCoords(uint DataIndex, float3 WorldPos);\n" "float4 {0}_Sample(uint DataIndex, float2 TexCoords);\n" "// Computes sample coordinates of the WorldPos relative to the texture data's transform.\n" "float4 {0}_SampleWorldPos(uint DataIndex, float3 WorldPos);\n" "float4 {0}_Load(uint DataIndex, uint2 ElementIndex);\n" "float4 {0}_Load(uint DataIndex, uint2 ElementIndex, uint MipIndex);\n" "float2 {0}_GetTexelSize(uint DataIndex);\n" "float2 {0}_GetTexelSizeWorld(uint DataIndex);\n" "float4x4 {0}_GetTransform(uint DataIndex);\n" "uint {0}_GetNumMips(uint DataIndex);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : TextureDataPins[0] })
788   Обновляет InputDeclarations операцией += с TEXT("\n")
791 Если (!TextureArrayDataPins.IsEmpty())
793   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT TEXTURE 2D ARRAY DATA FUNCTIONS ***/\n\n")
795   Объявляет — const bool bMultiPin = TextureArrayDataPins.Num() > 1;
797   Если (bMultiPin)
799     Обновляет InputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(TextureArrayDataPins, TEXT(", ")) + TEXT("\n\n")
802   Обновляет InputDeclarations операцией += с FString::Format(TEXT( "uint {0}_GetNumData();\n" "// NumElements: Size in XY, ArraySize in Z.\n" "uint3 {0}_GetNumElements(uint DataIndex);\n" "uint2 {0}_GetResolution(uint DataIndex);\n" "uint {0}_GetArraySize(uint DataIndex);\n" "// Computes an unclamped texture coordinate.\n" "float2 {0}_GetTexCoords(uint DataIndex, float3 WorldPos);\n" "float4 {0}_Sample(uint DataIndex, float2 TexCoords, uint InSliceIndex);\n" "// Computes sample coordinates of the WorldPos relative to the texture data's transform.\n" "float4 {0}_SampleWorldPos(uint DataIndex, float3 WorldPos, uint InSliceIndex);\n" "float4 {0}_Load(uint DataIndex, uint3 ElementIndex);\n" "float4 {0}_Load(uint DataIndex, uint3 ElementIndex, uint MipIndex);\n" "float2 {0}_GetTexelSize(uint DataIndex);\n" "float2 {0}_GetTexelSizeWorld(uint DataIndex);\n" "float4x4 {0}_GetTransform(uint DataIndex);\n" "uint {0}_GetNumMips(uint DataIndex);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : TextureArrayDataPins[0] })
821   Обновляет InputDeclarations операцией += с TEXT("\n")
824 Если (!VirtualTextureDataPins.IsEmpty())
826   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT VIRTUAL TEXTURE DATA FUNCTIONS ***/\n\n")
828   Объявляет — const bool bMultiPin = VirtualTextureDataPins.Num() > 1;
830   Если (bMultiPin)
832     Обновляет InputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(VirtualTextureDataPins, TEXT(", ")) + TEXT("\n\n")
835   Обновляет InputDeclarations операцией += с FString::Format(TEXT( "// Samples a virtual texture and gets all values that are available. Otherwise returns default values.\n" "void {0}_SampleVirtualTexture(\n" "	uint InDataIndex,\n" "	float3 InWorldPos,\n" "	out bool bOutInsideVolume,\n" "	out float3 OutBaseColor,\n" "	out float OutSpecular,\n" "	out float OutRoughness,\n" "	out float OutWorldHeight,\n" "	out float3 OutNormal,\n" "	out float OutDisplacement,\n" "	out float OutMask,\n" "	out float4 OutMask4);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : VirtualTextureDataPins[0] })
851   Обновляет InputDeclarations операцией += с TEXT("\n")
854 Если (!RawBufferDataPins.IsEmpty())
856   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT BYTE ADDRESS BUFFER DATA FUNCTIONS ***/\n\n")
858   Объявляет — const bool bMultiPin = RawBufferDataPins.Num() > 1;
860   Если (bMultiPin)
862     Обновляет InputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(RawBufferDataPins, TEXT(", ")) + TEXT("\n\n")
865   Обновляет InputDeclarations операцией += с FString::Format(TEXT( "uint {0}_GetNumElements();\n" "uint {0}_Load(uint ElementIndex);\n" "uint4 {0}_Load4(uint FirstElementIndex);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : RawBufferDataPins[0] })
871   Обновляет InputDeclarations операцией += с TEXT("\n")
874 Если (!StaticMeshDataPins.IsEmpty())
876   Обновляет InputDeclarations операцией += с TEXT("/*** INPUT STATIC MESH DATA FUNCTIONS ***/\n\n")
878   Объявляет — const bool bMultiPin = StaticMeshDataPins.Num() > 1;
880   Если (bMultiPin)
882     Обновляет InputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(StaticMeshDataPins, TEXT(", ")) + TEXT("\n\n")
885   Обновляет InputDeclarations операцией += с FString::Format(TEXT( "// Vertex functions\n" "int {0}_GetNumVertices(int DataIndex);\n" "void {0}_GetVertex(int DataIndex, int VertexIndex, out float3 OutPosition, out float3 OutNormal, out float3 OutTangent, out float3 OutBitangent);\n" "float4 {0}_GetVertexColor(int DataIndex, int VertexIndex);\n" "float2 {0}_GetVertexUV(int DataIndex, int VertexIndex, int UVSet);\n" "\n" "// Triangle functions\n" "int {0}_GetNumTriangles(int DataIndex);\n" "void {0}_GetTriangleIndices(int DataIndex, int TriangleIndex, out int OutIndex0, out int OutIndex1, out int OutIndex2);\n" "void {0}_SampleTriangle(int DataIndex, int TriangleIndex, float3 BaryCoords, out float3 OutPosition, out float3 OutNormal, out float3 OutTangent, out float3 OutBitangent);\n" "float4 {0}_SampleTriangleColor(int DataIndex, int TriangleIndex, float3 BaryCoords);\n" "float2 {0}_SampleTriangleUV(int DataIndex, int TriangleIndex, float3 BaryCoords, int UVSet);\n" "\n" "// Get bounds extents of the static mesh.\n" "float3 {0}_GetMeshBoundsExtents(int DataIndex);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : StaticMeshDataPins[0] })
903   Обновляет InputDeclarations операцией += с TEXT("\n")
906 Вызывает InputDeclarations.TrimStartAndEndInline()
```

<a id="sym-563610"></a>

## UPCGCustomHLSLSettings::UpdateOutputDeclarations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 909 · function

```
void UPCGCustomHLSLSettings::UpdateOutputDeclarations()
```

AST · строки 909–1104

```
911 Вызывает OutputDeclarations.Reset()
913 Объявляет — TArray<FString> DataCollectionDataPins;
914 Объявляет — TArray<FString> PointDataPins;
915 Объявляет — TArray<FString> TextureDataPins;
916 Объявляет — TArray<FString> TextureArrayDataPins;
917 Объявляет — TArray<FString> RawBufferDataPins;
919 Перебор — for (const FPCGPinProperties& Pin : OutputPinProperties())
921   Если (PCGComputeHelpers::IsTypeAllowedInDataCollection(Pin.AllowedTypes))
923     Вызывает DataCollectionDataPins.Add(Pin.Label.ToString())
926   Если (!!(Pin.AllowedTypes & EPCGDataType::Point))
928     Вызывает PointDataPins.Add(Pin.Label.ToString())
931   Если (!!(Pin.AllowedTypes & EPCGDataType::BaseTexture))
933     Вызывает TextureDataPins.Add(Pin.Label.ToString())
936   Если (!!(Pin.AllowedTypes & FPCGDataTypeInfoTexture2DArray::AsId()))
938     Вызывает TextureArrayDataPins.Add(Pin.Label.ToString())
941   Если (!!(Pin.AllowedTypes & FPCGDataTypeInfoRawBuffer::AsId()))
943     Вызывает RawBufferDataPins.Add(Pin.Label.ToString())
947 Если (!DataCollectionDataPins.IsEmpty())
949   Обновляет OutputDeclarations операцией += с TEXT("/*** OUTPUT DATA FUNCTIONS ***/\n\n")
951   Объявляет — const bool bMultiPin = DataCollectionDataPins.Num() > 1;
953   Если (bMultiPin)
955     Обновляет OutputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(DataCollectionDataPins, TEXT(", ")) + TEXT("\n\n")
958   Обновляет OutputDeclarations операцией += с FString::Format(TEXT( "void {0}_GetElementCountMultiplier();\n" "void {0}_CopyElementFrom_{input_pin}(uint TargetDataIndex, uint TargetElementIndex, uint SourceDataIndex, uint SourceElementIndex);\n" "\n" "uint {0}_GetNumData();\n" "uint {0}_GetNumElements();\n" "uint {0}_GetNumElements(uint DataIndex);\n" "\n" "// Valid types: bool, int, float, float2, float3, float4, Rotator (float3), Quat (float4), Transform (float4x4), StringKey (int), Name (int)\n" "\n" "{type} {0}_Get{type}(uint DataIndex, uint ElementIndex, 'AttributeName');\n" "\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : DataCollectionDataPins[0] })
972   Обновляет OutputDeclarations операцией += с FString::Format(TEXT( "// Valid types: bool, int, float, float2, float3, float4, Rotator (float3), Quat (float4), Transform (float4x4), StringKey (int), Name (uint2)\n" "// Example: {0}_SetFloat({0}_DataIndex, ElementIndex, 'MyFloatAttr', MyValue);\n" "void {0}_Set{type}(uint DataIndex, uint ElementIndex, 'AttributeName', {type} Value);\n" "int {0}_AtomicAddInt(uint DataIndex, uint ElementIndex, 'IntAttributeName', int ValueToAdd); // Returns value before it was incremented.\n" "uint {0}_AtomicMaxUint(uint DataIndex, uint ElementIndex, 'IntAttributeName', uint ValueToMax); // Returns value before max operation.\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : DataCollectionDataPins[0] })
980   Обновляет OutputDeclarations операцией += с TEXT("\n")
983 Если (!PointDataPins.IsEmpty())
985   Обновляет OutputDeclarations операцией += с TEXT("/*** OUTPUT POINT DATA FUNCTIONS ***/\n\n")
987   Объявляет — const bool bMultiPin = PointDataPins.Num() > 1;
989   Если (bMultiPin)
991     Обновляет OutputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(PointDataPins, TEXT(", ")) + TEXT("\n\n")
994   Обновляет OutputDeclarations операцией += с FString::Format(TEXT( "float3 {0}_GetPosition(uint DataIndex, uint ElementIndex);\n" "float4 {0}_GetRotation(uint DataIndex, uint ElementIndex);\n" "float3 {0}_GetScale(uint DataIndex, uint ElementIndex);\n" "float3 {0}_GetBoundsMin(uint DataIndex, uint ElementIndex);\n" "float3 {0}_GetBoundsMax(uint DataIndex, uint ElementIndex);\n" "float4 {0}_GetColor(uint DataIndex, uint ElementIndex);\n" "float {0}_GetDensity(uint DataIndex, uint ElementIndex);\n" "int {0}_GetSeed(uint DataIndex, uint ElementIndex);\n" "float {0}_GetSteepness(uint DataIndex, uint ElementIndex);\n" "float4x4 {0}_GetPointTransform(uint DataIndex, uint ElementIndex);\n" "bool {0}_IsPointRemoved(uint DataIndex, uint ElementIndex);\n" "\n" "void {0}_InitializePoint(uint DataIndex, uint ElementIndex);\n" "bool {0}_RemovePoint(uint DataIndex, uint ElementIndex);\n" "\n" "void {0}_SetPosition(uint DataIndex, uint ElementIndex, float3 Position);\n" "void {0}_SetRotation(uint DataIndex, uint ElementIndex, float4 Rotation);\n" "void {0}_SetScale(uint DataIndex, uint ElementIndex, float3 Scale);\n" "void {0}_SetBoundsMin(uint DataIndex, uint ElementIndex, float3 BoundsMin);\n" "void {0}_SetBoundsMax(uint DataIndex, uint ElementIndex, float3 BoundsMax);\n" "void {0}_SetColor(uint DataIndex, uint ElementIndex, float4 Color);\n" "void {0}_SetDensity(uint DataIndex, uint ElementIndex, float Density);\n" "void {0}_SetSeed(uint DataIndex, uint ElementIndex, int Seed);\n" "void {0}_SetSteepness(uint DataIndex, uint ElementIndex, float Steepness);\n" "void {0}_SetPointTransform(uint DataIndex, uint ElementIndex, float4x4 Transform);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : PointDataPins[0] })
1022   Обновляет OutputDeclarations операцией += с TEXT("\n")
1025 Если (!TextureDataPins.IsEmpty())
1027   Обновляет OutputDeclarations операцией += с TEXT("/*** OUTPUT TEXTURE 2D DATA FUNCTIONS ***/\n\n")
1029   Объявляет — const bool bMultiPin = TextureDataPins.Num() > 1;
1031   Если (bMultiPin)
1033     Обновляет OutputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(TextureDataPins, TEXT(", ")) + TEXT("\n\n")
1036   Обновляет OutputDeclarations операцией += с FString::Format(TEXT( "uint {0}_GetNumData();\n" "uint2 {0}_GetNumElements(uint DataIndex);\n" "float2 {0}_GetTexCoords(uint DataIndex, float3 WorldPos);\n" "float2 {0}_GetTexelSize(uint DataIndex);\n" "float2 {0}_GetTexelSizeWorld(uint DataIndex);\n" "uint {0}_GetNumMips(uint DataIndex);\n" "float4x4 {0}_GetTransform(uint DataIndex);\n" "uint {0}_GetNumMips(uint DataIndex);\n" "void {0}_Store(uint DataIndex, uint2 ElementIndex, float4 Value);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : TextureDataPins[0] })
1048   Обновляет OutputDeclarations операцией += с TEXT("\n")
1051 Если (!TextureArrayDataPins.IsEmpty())
1053   Обновляет OutputDeclarations операцией += с TEXT("/*** OUTPUT TEXTURE 2D ARRAY DATA FUNCTIONS ***/\n\n")
1055   Объявляет — const bool bMultiPin = TextureArrayDataPins.Num() > 1;
1057   Если (bMultiPin)
1059     Обновляет OutputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(TextureArrayDataPins, TEXT(", ")) + TEXT("\n\n")
1062   Обновляет OutputDeclarations операцией += с FString::Format(TEXT( "uint {0}_GetNumData();\n" "// NumElements: Size in XY, ArraySize in Z.\n" "uint3 {0}_GetNumElements(uint DataIndex);\n" "uint2 {0}_GetSize(uint DataIndex);\n" "uint {0}_GetArraySize(uint DataIndex);\n" "float2 {0}_GetTexCoords(uint DataIndex, float3 WorldPos);\n" "float2 {0}_GetTexelSize(uint DataIndex);\n" "float2 {0}_GetTexelSizeWorld(uint DataIndex);\n" "float4x4 {0}_GetTransform(uint DataIndex);\n" "uint {0}_GetNumMips(uint DataIndex);\n" "void {0}_Store(uint DataIndex, uint3 ElementIndex, float4 Value);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : TextureArrayDataPins[0] })
1076   Обновляет OutputDeclarations операцией += с TEXT("\n")
1079 Если (!RawBufferDataPins.IsEmpty())
1081   Обновляет OutputDeclarations операцией += с TEXT("/*** OUTPUT BYTE ADDRESS BUFFER DATA FUNCTIONS ***/\n\n")
1083   Объявляет — const bool bMultiPin = RawBufferDataPins.Num() > 1;
1085   Если (bMultiPin)
1087     Обновляет OutputDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(RawBufferDataPins, TEXT(", ")) + TEXT("\n\n")
1090   Обновляет OutputDeclarations операцией += с FString::Format(TEXT( "uint {0}_GetNumElements();\n" "uint {0}_Load(uint ElementIndex);\n" "uint4 {0}_Load4(uint FirstElementIndex);\n" "void {0}_Store(uint ElementIndex, uint Value);\n" "void {0}_Store4(uint FirstElementIndex, uint4 Value);\n" "uint {0}_AtomicAdd(uint ElementIndex, uint ValueToAdd); // Returns value before add.\n" "uint {0}_AtomicMax(uint ElementIndex, uint ValueToMax); // Returns value before max operation.\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : RawBufferDataPins[0] })
1100   Обновляет OutputDeclarations операцией += с TEXT("\n")
1103 Вызывает OutputDeclarations.TrimStartAndEndInline()
```

<a id="sym-563611"></a>

## UPCGCustomHLSLSettings::UpdateHelperDeclarations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 1106 · function

```
void UPCGCustomHLSLSettings::UpdateHelperDeclarations()
```

AST · строки 1106–1242

```
1108 Вызывает HelperDeclarations.Reset()
1112 Обновляет HelperDeclarations операцией += с TEXT( "/*** HELPER FUNCTIONS ***/\n" "\n" "int3 GetNumThreads();\n" "uint GetThreadCountMultiplier();\n")
1120 Объявляет — TArray<FString> DataCollectionPinNames;
1121 Объявляет — TArray<FString> TextureDataPinNames;
1122 Объявляет — TArray<FString> TextureArrayDataPinNames;
1124 Перебор — for (const FPCGPinProperties& Properties : InputPinProperties())
1126   Если (PCGComputeHelpers::IsTypeAllowedInDataCollection(Properties.AllowedTypes))
1128     Вызывает DataCollectionPinNames.Add(Properties.Label.ToString())
1131   Если (!!(Properties.AllowedTypes & EPCGDataType::BaseTexture))
1133     Вызывает TextureDataPinNames.Add(Properties.Label.ToString())
1136   Если (!!(Properties.AllowedTypes & FPCGDataTypeInfoTexture2DArray::AsId()))
1138     Вызывает TextureArrayDataPinNames.Add(Properties.Label.ToString())
1142 Перебор — for (const FPCGPinProperties& Properties : OutputPinProperties())
1144   Если (PCGComputeHelpers::IsTypeAllowedInDataCollection(Properties.AllowedTypes))
1146     Вызывает DataCollectionPinNames.Add(Properties.Label.ToString())
1149   Если (!!(Properties.AllowedTypes & EPCGDataType::BaseTexture))
1151     Вызывает TextureDataPinNames.Add(Properties.Label.ToString())
1154   Если (!!(Properties.AllowedTypes & FPCGDataTypeInfoTexture2DArray::AsId()))
1156     Вызывает TextureArrayDataPinNames.Add(Properties.Label.ToString())
1160 Если (!DataCollectionPinNames.IsEmpty())
1162   Обновляет HelperDeclarations операцией += с TEXT("\n// Returns false if thread has no data to operate on.\n")
1164   Объявляет — const bool bMultiPin = DataCollectionPinNames.Num() > 1;
1166   Если (bMultiPin)
1168     Обновляет HelperDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(DataCollectionPinNames, TEXT(", ")) + TEXT("\n")
1171   Обновляет HelperDeclarations операцией += с FString::Format( TEXT("bool {0}_GetThreadData(uint ThreadIndex, out uint OutDataIndex, out uint OutElementIndex);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : DataCollectionPinNames[0] })
1175   Обновляет HelperDeclarations операцией += с TEXT("\n")
1178 Если (!TextureDataPinNames.IsEmpty())
1180   Обновляет HelperDeclarations операцией += с TEXT("\n// Returns false if thread has no data to operate on.\n")
1182   Объявляет — const bool bMultiPin = TextureDataPinNames.Num() > 1;
1184   Если (bMultiPin)
1186     Обновляет HelperDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(TextureDataPinNames, TEXT(", ")) + TEXT("\n")
1189   Обновляет HelperDeclarations операцией += с FString::Format( TEXT("bool {0}_GetThreadData(uint ThreadIndex, out uint OutDataIndex, out uint2 OutElementIndex);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : TextureDataPinNames[0] })
1193   Обновляет HelperDeclarations операцией += с TEXT("\n")
1196 Если (!TextureArrayDataPinNames.IsEmpty())
1198   Обновляет HelperDeclarations операцией += с TEXT("\n// Returns false if thread has no data to operate on.\n")
1200   Объявляет — const bool bMultiPin = TextureArrayDataPinNames.Num() > 1;
1202   Если (bMultiPin)
1204     Обновляет HelperDeclarations операцией += с TEXT("// Valid pins: ") + FString::Join(TextureArrayDataPinNames, TEXT(", ")) + TEXT("\n")
1207   Обновляет HelperDeclarations операцией += с FString::Format( TEXT("bool {0}_GetThreadData(uint ThreadIndex, out uint OutDataIndex, out uint3 OutElementIndex);\n"), { bMultiPin ? PCGHLSLElement::PinDeclTemplateStr : TextureArrayDataPinNames[0] })
1211   Обновляет HelperDeclarations операцией += с TEXT("\n")
1215 Обновляет HelperDeclarations операцией += с TEXT( "float3 GetComponentBoundsMin(); // World-space\n" "float3 GetComponentBoundsMax();\n" "uint GetSeed();\n" "\n" "float FRand(inout uint Seed); // Returns random float between 0 and 1.\n" "uint ComputeSeed(uint A, uint B);\n" "uint ComputeSeed(uint A, uint B, uint C);\n" "uint ComputeSeedFromPosition(float3 Position);\n" "\n" "// Returns the position of the Nth point in a 2D or 3D grid with the given constraints.\n" "float3 CreateGrid2D(uint ElementIndex, uint NumPoints, float3 Min, float3 Max);\n" "float3 CreateGrid2D(uint ElementIndex, uint NumPoints, uint NumX, float3 Min, float3 Max);\n" "float3 CreateGrid3D(uint ElementIndex, uint NumPoints, float3 Min, float3 Max);\n" "float3 CreateGrid3D(uint ElementIndex, uint NumPoints, uint NumX, uint NumY, float3 Min, float3 Max);\n")
1231 Если (bPrintShaderDebugValues)
1233   Обновляет HelperDeclarations операцией += с FString::Format(TEXT( "\n" "// Writes floats to the debug buffer array, which will be readback and logged in the console for inspection.\n" "void WriteDebugValue(uint Index, float Value); // Index in [0, {0}] (set from 'Debug Buffer Size' property)\n"), { DebugBufferSize - 1 })
1241 Вызывает HelperDeclarations.TrimStartAndEndInline()
```

<a id="sym-563612"></a>

## UPCGCustomHLSLSettings::UpdatePinSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 1244 · function

```
void UPCGCustomHLSLSettings::UpdatePinSettings()
```

AST · строки 1244–1379

```
1246 Если (IsProcessorKernel() && InputPins.IsEmpty())
1248   Если (FPCGDataTypeIdentifier ElementType = GetElementType(); ensure(ElementType != EPCGDataType::None))
1250     Вызывает InputPins.Emplace(PCGPinConstants::DefaultInputLabel, ElementType)
1255 Цикл — for (int PinIndex = 0; PinIndex < InputPins.Num(); ++PinIndex)
1257   Объявляет — FPCGPinProperties& Properties = InputPins[PinIndex];
1260   Если (Properties.AllowedTypes == EPCGDataType::Any)
1262     Записывает в Properties.AllowedTypes значение EPCGDataType::Point
1266   Если (PinIndex == 0 && IsProcessorKernel())
1268     Записывает в Properties.AllowedTypes значение GetElementType()
1270     Если (IsTextureKernel())
1273       Записывает в Properties.bAllowMultipleData значение false
1274       Записывает в Properties.bAllowEditMultipleData значение false
1279   Если (Properties.AllowedTypes.IsChildOf(FPCGDataTypeInfoLandscape::AsId()) || Properties.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()) || Properties.AllowedTypes.IsChildOf(FPCGDataTypeInfoRawBuffer::AsId()))
1283     Записывает в Properties.bAllowMultipleData значение false
1284     Записывает в Properties.bAllowEditMultipleData значение false
1286   Иначе
1286     Если (!(PinIndex == 0 && IsTextureKernel()))
1289       Записывает в Properties.bAllowEditMultipleData значение true
1294   Вызывает Properties.SetAllowMultipleConnections(false)
1296   Записывает в Properties.bAllowEditMultipleConnections значение false
1300 Цикл — for (int PinIndex = 0; PinIndex < OutputPins.Num(); ++PinIndex)
1302   Объявляет — FPCGPinPropertiesGPU& Properties = OutputPins[PinIndex];
1305   Если (Properties.AllowedTypes == EPCGDataType::Any)
1307     Записывает в Properties.AllowedTypes значение EPCGDataType::Point
1311   Объявляет — bool bInitModeDrivenByKernel = false;
1312   Если (PinIndex == 0)
1314     Если (!IsCustomKernel())
1316       Записывает в bInitModeDrivenByKernel значение true
1318       Если (FPCGDataTypeIdentifier ElementType = GetElementType(); ElementType != EPCGDataType::None)
1320         Записывает в Properties.AllowedTypes значение ElementType
1324     Записывает в Properties.bShowPropertiesGPU значение true
1328   Если (Properties.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DSingleBase::AsId()))
1330     Записывает в Properties.bAllowMultipleData значение false
1331     Записывает в Properties.bAllowEditMultipleData значение false
1332     Записывает в Properties.PropertiesGPU.bShowTexturePinSettings значение true
1335     Записывает в Properties.PropertiesGPU.bShowTextureArrayPinSettings значение false
1337   Иначе
1337     Если (Properties.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
1339       Записывает в Properties.bAllowMultipleData значение false
1340       Записывает в Properties.bAllowEditMultipleData значение false
1341       Записывает в Properties.PropertiesGPU.bShowTextureArrayPinSettings значение true
1344       Записывает в Properties.PropertiesGPU.bShowTexturePinSettings значение true
1346     Иначе
1346       Если (Properties.AllowedTypes.IsChildOf(FPCGDataTypeInfoRawBuffer::AsId()))
1348         Записывает в Properties.bAllowMultipleData значение false
1349         Записывает в Properties.bAllowEditMultipleData значение false
1350         Записывает в Properties.PropertiesGPU.bShowTexturePinSettings значение false
1351         Записывает в Properties.PropertiesGPU.bShowTextureArrayPinSettings значение false
1353       Иначе
1355         Записывает в Properties.PropertiesGPU.bShowTexturePinSettings значение false
1356         Записывает в Properties.PropertiesGPU.bShowTextureArrayPinSettings значение false
1359   Записывает в Properties.PropertiesGPU.bAllowEditInitMode значение !bInitModeDrivenByKernel
1360   Записывает в Properties.PropertiesGPU.bMultipleInitPins значение Properties.PropertiesGPU.PinsToInititalizeFrom.Num() > 1
1364   Записывает в Properties.bAllowEditMultipleConnections значение false
1366   Записывает в Properties.bAllowEditMultipleData значение true
1367   Записывает в Properties.PropertiesGPU.bAllowEditDataCount значение true
1370   Записывает в Properties.PropertiesGPU.bShowInitializeToZeroSetting значение !bInitModeDrivenByKernel && (!!(Properties.AllowedTypes & EPCGDataType::Point) || !!(Properties.AllowedTypes & EPCGDataType::Param))
1374   Записывает в Properties.PropertiesGPU.bShowAutoInitializeOutput значение bInitModeDrivenByKernel
1377   Записывает в Properties.PropertiesGPU.bShowCreatedAttributesSettings значение bPerPinAttributeCreationSettings
```

<a id="sym-563613"></a>

## UPCGCustomHLSLSettings::UpdateAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 1381 · function

```
void UPCGCustomHLSLSettings::UpdateAttributeKeys()
```

AST · строки 1381–1397

```
1385 Объявляет — bool bMarkedDirty = false;
1386 Перебор — for (FPCGPinPropertiesGPU& OutputPin : OutputPins)
1388   Перебор — for (FPCGKernelAttributeKey& AttributeKey : OutputPin.PropertiesGPU.CreatedKernelAttributeKeys)
1390     Если (AttributeKey.UpdateIdentifierFromSelector() && !bMarkedDirty)
1392       Записывает в bMarkedDirty значение true
1393       Вызывает MarkPackageDirty()
```

<a id="sym-563614"></a>

## UPCGCustomHLSLSettings::OnComputeSourceModified

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 1399 · function

```
void UPCGCustomHLSLSettings::OnComputeSourceModified(const UPCGComputeSource * InModifiedComputeSource)
```

AST · строки 1399–1437

```
1401 Объявляет — TArray<UComputeSource*> ComputeSourcesToVisit;
1402 Объявляет — TSet<UComputeSource*> VisitedComputeSources;
1404 Вызывает ComputeSourcesToVisit.Push(KernelSourceOverride)
1405 Вызывает ComputeSourcesToVisit.Append(AdditionalSources)
1408 Объявляет — bool bAnyMatch = false;
1410 Цикл с условием — while (!ComputeSourcesToVisit.IsEmpty())
1412   Если (UComputeSource* ComputeSource = ComputeSourcesToVisit.Pop())
1414     Если (ComputeSource == InModifiedComputeSource)
1416       Записывает в bAnyMatch значение true
1417       Выходит из ближайшего цикла или switch — break;
1420     Вызывает VisitedComputeSources.Add(ComputeSource)
1422     Перебор — for (UComputeSource* AdditionalSource : ComputeSource->AdditionalSources)
1424       Если (!VisitedComputeSources.Contains(AdditionalSource))
1426         Вызывает ComputeSourcesToVisit.Add(AdditionalSource)
1432 Если (bAnyMatch)
1435   Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::ShaderSource | EPCGChangeType::Structural)
```

<a id="sym-563615"></a>

## UPCGCustomHLSLSettings::GetInputPinNames

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 1439 · function

```
TArray<FName> UPCGCustomHLSLSettings::GetInputPinNames() const
```

AST · строки 1439–1449

```
1441 Объявляет — TArray<FName> PinNames;
1443 Перебор — for (const FPCGPinProperties& PinProps : InputPins)
1445   Вызывает PinNames.Add(PinProps.Label)
1448 Возвращает PinNames
```

<a id="sym-563616"></a>

## UPCGCustomHLSLSettings::GetInputPinNamesAndNone

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 1451 · function

```
TArray<FName> UPCGCustomHLSLSettings::GetInputPinNamesAndNone() const
```

AST · строки 1451–1457

```
1453 Объявляет — TArray<FName> PinNames = GetInputPinNames();
1454 Вызывает PinNames.Insert(NAME_None, 0)
1456 Возвращает PinNames
```

<a id="sym-563617"></a>

## FPCGCustomHLSLElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.cpp, строка 1460 · function

```
bool FPCGCustomHLSLElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 1460–1465

```
1463 Вызывает check(false)
1464 Возвращает true
```

<a id="sym-563618"></a>

## UPCGCustomHLSLSettings::UPCGCustomHLSLSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 52 · prototype

```
UPCGCustomHLSLSettings::UPCGCustomHLSLSettings()
```

[Разбор связанной реализации](symbols-0564.md#sym-563575)

<a id="sym-563619"></a>

## UPCGCustomHLSLSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 56 · prototype

```
void UPCGCustomHLSLSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0564.md#sym-563576)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-563620"></a>

## UPCGCustomHLSLSettings::PostInitProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 57 · prototype

```
void UPCGCustomHLSLSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0564.md#sym-563577)

<a id="sym-563621"></a>

## UPCGCustomHLSLSettings::BeginDestroy

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 58 · prototype

```
void UPCGCustomHLSLSettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563578)

<a id="sym-563622"></a>

## UPCGCustomHLSLSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 63 · function

```
TArray<FPCGPinProperties> UPCGCustomHLSLSettings::InputPinProperties() const
```

AST · строки 63–63

```
63 Возвращает InputPins
```

<a id="sym-563623"></a>

## UPCGCustomHLSLSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 64 · prototype

```
TArray<FPCGPinProperties> UPCGCustomHLSLSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563579)

<a id="sym-563624"></a>

## UPCGCustomHLSLSettings::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 65 · function

```
bool UPCGCustomHLSLSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-563625"></a>

## UPCGCustomHLSLSettings::UseSeed

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 66 · function

```
bool UPCGCustomHLSLSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-563626"></a>

## UPCGCustomHLSLSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 68 · function

```
FName UPCGCustomHLSLSettings::GetDefaultNodeName() const
```

AST · строки 68–68

```
68 Возвращает FName(TEXT("CustomHLSL"))
```

<a id="sym-563627"></a>

## UPCGCustomHLSLSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 69 · function

```
FText UPCGCustomHLSLSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCustomHLSLElement", "NodeTitle", "Custom HLSL". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает NSLOCTEXT("PCGCustomHLSLElement", "NodeTitle", "Custom HLSL")
```

<a id="sym-563628"></a>

## UPCGCustomHLSLSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 70 · function

```
FText UPCGCustomHLSLSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCustomHLSLElement", "NodeTooltip", "Produces a HLSL compute shader which will be executed on the GPU.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает NSLOCTEXT("PCGCustomHLSLElement", "NodeTooltip", "Produces a HLSL compute shader which will be executed on the GPU.")
```

<a id="sym-563629"></a>

## UPCGCustomHLSLSettings::GetType

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 71 · function

```
EPCGSettingsType UPCGCustomHLSLSettings::GetType() const
```

AST · строки 71–71

```
71 Возвращает EPCGSettingsType::GPU
```

<a id="sym-563630"></a>

## UPCGCustomHLSLSettings::CreateKernels

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 72 · prototype

```
void UPCGCustomHLSLSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563601)

<a id="sym-563631"></a>

## UPCGCustomHLSLSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 74 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGCustomHLSLSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563585)

<a id="sym-563632"></a>

## UPCGCustomHLSLSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 75 · function

```
bool UPCGCustomHLSLSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-563633"></a>

## UPCGCustomHLSLSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 78 · prototype

```
FString UPCGCustomHLSLSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563589)

<a id="sym-563634"></a>

## UPCGCustomHLSLSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 79 · prototype

```
void UPCGCustomHLSLSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0564.md#sym-563588)

<a id="sym-563635"></a>

## UPCGCustomHLSLSettings::PreEditChange

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 83 · prototype

```
void UPCGCustomHLSLSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0564.md#sym-563581)

<a id="sym-563636"></a>

## UPCGCustomHLSLSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 84 · prototype

```
void UPCGCustomHLSLSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0564.md#sym-563582)

<a id="sym-563637"></a>

## UPCGCustomHLSLSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 85 · prototype

```
EPCGChangeType UPCGCustomHLSLSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563586)

<a id="sym-563638"></a>

## UPCGCustomHLSLSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 87 · prototype

```
bool UPCGCustomHLSLSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563587)

<a id="sym-563639"></a>

## UPCGCustomHLSLSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 88 · prototype

```
FPCGElementPtr UPCGCustomHLSLSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563584)

<a id="sym-563640"></a>

## UPCGCustomHLSLSettings::GetSourceText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 94 · prototype

```
FString UPCGCustomHLSLSettings::GetSourceText() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563596)

Комментарий исходника

```
~Begin IPCGCodeEditorTextProvider interface
```

<a id="sym-563641"></a>

## UPCGCustomHLSLSettings::GetDeclarationsText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 95 · prototype

```
FString UPCGCustomHLSLSettings::GetDeclarationsText() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563594)

<a id="sym-563642"></a>

## UPCGCustomHLSLSettings::GetFunctionsText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 96 · prototype

```
FString UPCGCustomHLSLSettings::GetFunctionsText() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563595)

<a id="sym-563643"></a>

## UPCGCustomHLSLSettings::SetFunctionsText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 97 · prototype

```
void UPCGCustomHLSLSettings::SetFunctionsText(const FString & InText)
```

[Разбор связанной реализации](symbols-0564.md#sym-563597)

<a id="sym-563644"></a>

## UPCGCustomHLSLSettings::SetSourceText

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 98 · prototype

```
void UPCGCustomHLSLSettings::SetSourceText(const FString & InText)
```

[Разбор связанной реализации](symbols-0564.md#sym-563598)

<a id="sym-563645"></a>

## UPCGCustomHLSLSettings::IsReadOnly

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 99 · prototype

```
bool UPCGCustomHLSLSettings::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563599)

<a id="sym-563646"></a>

## UPCGCustomHLSLSettings::SetKernelType

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 103 · prototype

```
void UPCGCustomHLSLSettings::SetKernelType(EPCGKernelType InKernelType)
```

[Разбор связанной реализации](symbols-0564.md#sym-563600)

Комментарий исходника

```
Sets the kernel type and updates pin settings and declarations.
```

<a id="sym-563647"></a>

## UPCGCustomHLSLSettings::SetPerPinAttributeCreationSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 106 · function

```
void UPCGCustomHLSLSettings::SetPerPinAttributeCreationSettings(bool bInValue)
```

Выполняет присваивание bPerPinAttributeCreationSettings из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в bPerPinAttributeCreationSettings значение bInValue
```

<a id="sym-563648"></a>

## UPCGCustomHLSLSettings::SupportsComposition

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 111 · function

```
bool UPCGCustomHLSLSettings::SupportsComposition()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-563649"></a>

## UPCGCustomHLSLSettings::GetAllowedInputTypes

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 114 · prototype

```
TArray<FPCGDataTypeIdentifier> UPCGCustomHLSLSettings::GetAllowedInputTypes()
```

[Разбор связанной реализации](symbols-0564.md#sym-563604)

<a id="sym-563650"></a>

## UPCGCustomHLSLSettings::GetAllowedOutputTypes

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 117 · prototype

```
TArray<FPCGDataTypeIdentifier> UPCGCustomHLSLSettings::GetAllowedOutputTypes()
```

[Разбор связанной реализации](symbols-0564.md#sym-563605)

<a id="sym-563651"></a>

## UPCGCustomHLSLSettings::GetOutputPinPropertiesGPU

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 122 · prototype

```
const FPCGPinPropertiesGPU * UPCGCustomHLSLSettings::GetOutputPinPropertiesGPU(const FName & InPinLabel) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563606)

Комментарий исходника

```
Gets the GPU pin properties for the output pin with the given label.
```

<a id="sym-563652"></a>

## UPCGCustomHLSLSettings::UpdateDeclarations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 125 · prototype

```
void UPCGCustomHLSLSettings::UpdateDeclarations()
```

[Разбор связанной реализации](symbols-0564.md#sym-563608)

<a id="sym-563653"></a>

## UPCGCustomHLSLSettings::UpdateInputDeclarations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 126 · prototype

```
void UPCGCustomHLSLSettings::UpdateInputDeclarations()
```

[Разбор связанной реализации](symbols-0564.md#sym-563609)

<a id="sym-563654"></a>

## UPCGCustomHLSLSettings::UpdateOutputDeclarations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 127 · prototype

```
void UPCGCustomHLSLSettings::UpdateOutputDeclarations()
```

[Разбор связанной реализации](symbols-0564.md#sym-563610)

<a id="sym-563655"></a>

## UPCGCustomHLSLSettings::UpdateHelperDeclarations

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 128 · prototype

```
void UPCGCustomHLSLSettings::UpdateHelperDeclarations()
```

[Разбор связанной реализации](symbols-0564.md#sym-563611)

<a id="sym-563656"></a>

## UPCGCustomHLSLSettings::UpdatePinSettings

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 131 · prototype

```
void UPCGCustomHLSLSettings::UpdatePinSettings()
```

[Разбор связанной реализации](symbols-0564.md#sym-563612)

Комментарий исходника

```
Enforce required pin settings and set display toggles to drive UI.
```

<a id="sym-563657"></a>

## UPCGCustomHLSLSettings::UpdateAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 132 · prototype

```
void UPCGCustomHLSLSettings::UpdateAttributeKeys()
```

[Разбор связанной реализации](symbols-0564.md#sym-563613)

<a id="sym-563658"></a>

## UPCGCustomHLSLSettings::OnComputeSourceModified

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 135 · prototype

```
void UPCGCustomHLSLSettings::OnComputeSourceModified(const UPCGComputeSource * InModifiedComputeSource)
```

[Разбор связанной реализации](symbols-0564.md#sym-563614)

Комментарий исходника

```
Called when a compute source is modified to propagate graph refreshes.
```

<a id="sym-563659"></a>

## UPCGCustomHLSLSettings::GetInputPinNames

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 139 · prototype

```
TArray<FName> UPCGCustomHLSLSettings::GetInputPinNames() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563615)

Комментарий исходника

```
List of all non-advanced input pin names.
```

<a id="sym-563660"></a>

## UPCGCustomHLSLSettings::GetInputPinNamesAndNone

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 143 · prototype

```
TArray<FName> UPCGCustomHLSLSettings::GetInputPinNamesAndNone() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563616)

Комментарий исходника

```
List of all non-advanced input pin names, prepended with 'Name_NONE'.
```

<a id="sym-563661"></a>

## UPCGCustomHLSLSettings::GetFirstInputPinProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 146 · prototype

```
const FPCGPinProperties * UPCGCustomHLSLSettings::GetFirstInputPinProperties() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563590)

<a id="sym-563662"></a>

## UPCGCustomHLSLSettings::GetFirstOutputPinProperties

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 147 · prototype

```
const FPCGPinPropertiesGPU * UPCGCustomHLSLSettings::GetFirstOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563591)

<a id="sym-563663"></a>

## UPCGCustomHLSLSettings::IsThreadCountMultiplierInUse

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 150 · function

```
bool UPCGCustomHLSLSettings::IsThreadCountMultiplierInUse() const
```

AST · строки 150–150

```
150 Возвращает KernelType == EPCGKernelType::Custom && DispatchThreadCount != EPCGDispatchThreadCount::Fixed
```

<a id="sym-563664"></a>

## UPCGCustomHLSLSettings::IsProcessorKernel

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 152 · function

```
bool UPCGCustomHLSLSettings::IsProcessorKernel() const
```

AST · строки 152–152

```
152 Возвращает KernelType == EPCGKernelType::PointProcessor || KernelType == EPCGKernelType::TextureProcessor || KernelType == EPCGKernelType::AttributeSetProcessor || KernelType == EPCGKernelType::TextureArrayProcessor
```

<a id="sym-563665"></a>

## UPCGCustomHLSLSettings::IsGeneratorKernel

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 153 · function

```
bool UPCGCustomHLSLSettings::IsGeneratorKernel() const
```

AST · строки 153–153

```
153 Возвращает KernelType == EPCGKernelType::PointGenerator || KernelType == EPCGKernelType::TextureGenerator || KernelType == EPCGKernelType::AttributeSetGenerator || KernelType == EPCGKernelType::TextureArrayGenerator
```

<a id="sym-563666"></a>

## UPCGCustomHLSLSettings::GetElementDimension

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 156 · prototype

```
EPCGElementDimension UPCGCustomHLSLSettings::GetElementDimension() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563592)

Комментарий исходника

```
The dimensionality of the kernels processing. Custom kernel type is 1D.
```

<a id="sym-563667"></a>

## UPCGCustomHLSLSettings::GetElementType

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 159 · prototype

```
FPCGDataTypeIdentifier UPCGCustomHLSLSettings::GetElementType() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563593)

Комментарий исходника

```
Primary element data type of the kernel, if there is one (returns None for Custom kernel type).
```

<a id="sym-563668"></a>

## UPCGCustomHLSLSettings::IsTextureKernel

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 161 · function

```
bool UPCGCustomHLSLSettings::IsTextureKernel() const
```

AST · строки 161–161

```
161 Возвращает KernelType == EPCGKernelType::TextureGenerator || KernelType == EPCGKernelType::TextureProcessor || KernelType == EPCGKernelType::TextureArrayGenerator || KernelType == EPCGKernelType::TextureArrayProcessor
```

<a id="sym-563669"></a>

## UPCGCustomHLSLSettings::IsPointKernel

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 162 · function

```
bool UPCGCustomHLSLSettings::IsPointKernel() const
```

AST · строки 162–162

```
162 Возвращает GetElementType() == EPCGDataType::Point
```

<a id="sym-563670"></a>

## UPCGCustomHLSLSettings::IsAttributeSetKernel

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 163 · function

```
bool UPCGCustomHLSLSettings::IsAttributeSetKernel() const
```

AST · строки 163–163

```
163 Возвращает GetElementType() == EPCGDataType::Param
```

<a id="sym-563671"></a>

## UPCGCustomHLSLSettings::IsCustomKernel

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 164 · function

```
bool UPCGCustomHLSLSettings::IsCustomKernel() const
```

Результат определяет оператор == для левого операнда KernelType и правого операнда EPCGKernelType::Custom.

AST · строки 164–164

```
164 Возвращает KernelType == EPCGKernelType::Custom
```

<a id="sym-563672"></a>

## UPCGCustomHLSLSettings::DisplayNumElements1D

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 167 · function

```
bool UPCGCustomHLSLSettings::DisplayNumElements1D() const
```

AST · строки 167–167

```
167 Возвращает IsGeneratorKernel() && GetElementDimension() == EPCGElementDimension::One
```

<a id="sym-563673"></a>

## UPCGCustomHLSLSettings::DisplayNumElements2D

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 169 · function

```
bool UPCGCustomHLSLSettings::DisplayNumElements2D() const
```

AST · строки 169–169

```
169 Возвращает IsGeneratorKernel() && GetElementDimension() == EPCGElementDimension::Two
```

<a id="sym-563674"></a>

## UPCGCustomHLSLSettings::DisplayNumElements3D

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 171 · function

```
bool UPCGCustomHLSLSettings::DisplayNumElements3D() const
```

AST · строки 171–171

```
171 Возвращает IsGeneratorKernel() && GetElementDimension() == EPCGElementDimension::Three
```

<a id="sym-563675"></a>

## UPCGCustomHLSLSettings::GetUseLegacyDataCollectionAPI

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 245 · function

```
bool UPCGCustomHLSLSettings::GetUseLegacyDataCollectionAPI() const
```

AST · строки 245–245

```
245 Возвращает bUseLegacyDataCollectionAPI
```

<a id="sym-563676"></a>

## FPCGCustomHLSLElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSL.h, строка 290 · prototype

```
bool FPCGCustomHLSLElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563617)

Комментарий исходника

```
This will only be called if the custom HLSL node is not set up correctly (valid nodes are replaced with a compute graph element).
```

<a id="sym-563677"></a>

## PCGCustomHLSLKernel::ToHLSLFloat

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 61 · function

```
FString PCGCustomHLSLKernel::ToHLSLFloat(float InValue)
```

AST · строки 61–61

```
61 Возвращает FString::Printf(TEXT("%g"), InValue)
```

<a id="sym-563678"></a>

## PCGCustomHLSLKernel::ToHLSLInt

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 62 · function

```
FString PCGCustomHLSLKernel::ToHLSLInt(int32 InValue)
```

AST · строки 62–62

```
62 Возвращает FString::Printf(TEXT("%d"), InValue)
```

<a id="sym-563679"></a>

## PCGCustomHLSLKernel::ToHLSLVec3

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 63 · function

```
FString PCGCustomHLSLKernel::ToHLSLVec3(const FVector & InVector)
```

AST · строки 63–63

```
63 Возвращает FString::Printf(TEXT("float3(%g, %g, %g)"), InVector.X, InVector.Y, InVector.Z)
```

<a id="sym-563680"></a>

## PCGCustomHLSLKernel::ToHLSLVec4

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 64 · function

```
FString PCGCustomHLSLKernel::ToHLSLVec4(const FVector4 & InVector)
```

AST · строки 64–64

```
64 Возвращает FString::Printf(TEXT("float4(%g, %g, %g, %g)"), InVector.X, InVector.Y, InVector.Z, InVector.W)
```

<a id="sym-563681"></a>

## PCGCustomHLSLKernel::ToHLSLQuat

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 65 · function

```
FString PCGCustomHLSLKernel::ToHLSLQuat(const FQuat & InQuat)
```

AST · строки 65–65

```
65 Возвращает ToHLSLVec4(FVector4(InQuat.X, InQuat.Y, InQuat.Z, InQuat.W))
```

<a id="sym-563682"></a>

## PCGCustomHLSLKernel::AddMetadataInitPreamble

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 68 · function

```
void PCGCustomHLSLKernel::AddMetadataInitPreamble(FName InPinLabel,const FPCGKernelAttributeKeyList * AttrKeys,FString & OutPreamble)
```

AST · строки 68–79

```
70 Если (AttrKeys && !AttrKeys->Keys.IsEmpty())
72   Объявляет — const FString PinLabel = InPinLabel.ToString();
73   Обновляет OutPreamble операцией += с FString::Format(TEXT( "\n" "    // Initialize metadata attributes per-element.\n" "    {0}_InitializeMetadata({0}_DataIndex, ElementIndex);\n"), { PinLabel })
```

<a id="sym-563683"></a>

## PCGCustomHLSLKernel::AppendCVRBlock

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 102 · function

```
void PCGCustomHLSLKernel::AppendCVRBlock(int32 AllocProps,FString & OutCode,TFunctionRef<FString (const TCHAR *)> BuildLine)
```

AST · строки 102–124

```
104 Объявляет — FString Lines;
105 Перебор — for (const FPointPropertyEntry& Entry : PointPropertiesExceptDensity)
107   Если (!(AllocProps & static_cast<int32>(Entry.AllocBit)))
109     Обновляет Lines операцией += с BuildLine(Entry.Stem)
113 Если (!Lines.IsEmpty())
115   Обновляет OutCode операцией += с FString::Format(TEXT( "\n" "    // Initialize CVR native properties at element 0; one write covers all N elements.\n" "    if (ElementIndex == 0)\n" "    {\n" "{0}" "    }\n"), { Lines })
```

<a id="sym-563684"></a>

## PCGCustomHLSLKernel::AppendPerElementBlock

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 127 · function

```
void PCGCustomHLSLKernel::AppendPerElementBlock(int32 AllocProps,FString & OutCode,TFunctionRef<FString (const TCHAR *)> BuildLine)
```

AST · строки 127–142

```
129 Объявляет — FString Lines;
130 Перебор — for (const FPointPropertyEntry& Entry : PointPropertiesExceptDensity)
132   Если (AllocProps & static_cast<int32>(Entry.AllocBit))
134     Обновляет Lines операцией += с BuildLine(Entry.Stem)
139 Обновляет Lines операцией += с BuildLine(TEXT("Density"))
141 Обновляет OutCode операцией += с FString::Format(TEXT("\n{0}"), { Lines })
```

<a id="sym-563685"></a>

## PCGCustomHLSLKernel::AddPointGeneratorPreamble

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 145 · function

```
void PCGCustomHLSLKernel::AddPointGeneratorPreamble(FName InPinLabel,int32 AllocProps,FString & OutPreamble)
```

AST · строки 145–204

```
147 Объявляет — const FString PinLabel = InPinLabel.ToString();
148 Объявляет — const FPCGPoint DefaultPoint{};
150 Объявляет — auto DefaultValue = [&DefaultPoint](const TCHAR* Stem) -> FString { if (FStringView(Stem) == TEXTVIEW("Position")) { return ToHLSLVec3(DefaultPoint.Transform.GetTranslation()); } else if (FStringView(Stem) == TEXTVIEW("Rotation")) { return ToHLSLQuat(DefaultPoint.Transform.GetRotation()); } else if (FStringView(Stem) == TEXTVIEW("Scale")) { return ToHLSLVec3(DefaultPoint.Transform.GetScale3D()); } else if (FStringView(Stem) == TEXTVIEW("BoundsMin")) { return ToHLSLVec3(FVector(-50.0f)); // PCG GPU point default } else if (FStringView(Stem) == TEXTVIEW("BoundsMax")) { return ToHLSLVec3(FVector(50.0f)); // PCG GPU point default } else if (FStringView(Stem) == TEXTVIEW("Color")) { return ToHLSLVec4(DefaultPoint.Color); } else if (FStringView(Stem) == TEXTVIEW("Seed")) { return ToHLSLInt(PCGValueConstants::DefaultSeed); } else if (FStringView(Stem) == TEXTVIEW("Steepness")) { return ToHLSLFloat(DefaultPoint.Steepness); } else if (FStringView(Stem) == TEXTVIEW("Density")) { return ToHLSLFloat(DefaultPoint.Density); } else { checkNoEntry(); return {}; } };
195 Вызывает AppendCVRBlock(AllocProps, OutPreamble, [&PinLabel, &DefaultValue](const TCHAR* Stem) -> FString { return FString::Format(TEXT("        {0}_Set{1}({0}_DataIndex, 0, {2});\n"), { PinLabel, FString(Stem), DefaultValue(Stem) }); })
200 Вызывает AppendPerElementBlock(AllocProps, OutPreamble, [&PinLabel, &DefaultValue](const TCHAR* Stem) -> FString { return FString::Format(TEXT("    {0}_Set{1}({0}_DataIndex, ElementIndex, {2});\n"), { PinLabel, FString(Stem), DefaultValue(Stem) }); })
```

<a id="sym-563686"></a>

## PCGCustomHLSLKernel::AddPointGeneratorPreamble::__anonc650b4240102

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 151 · function

```
FString PCGCustomHLSLKernel::AddPointGeneratorPreamble::__anonc650b4240102(const TCHAR* Stem)
```

Лямбда AST · строки 151–193

```
150 Захват лямбды — [&DefaultPoint]
152 Если (FStringView(Stem) == TEXTVIEW("Position"))
154   Возвращает ToHLSLVec3(DefaultPoint.Transform.GetTranslation())
156 Иначе
156   Если (FStringView(Stem) == TEXTVIEW("Rotation"))
158     Возвращает ToHLSLQuat(DefaultPoint.Transform.GetRotation())
160   Иначе
160     Если (FStringView(Stem) == TEXTVIEW("Scale"))
162       Возвращает ToHLSLVec3(DefaultPoint.Transform.GetScale3D())
164     Иначе
164       Если (FStringView(Stem) == TEXTVIEW("BoundsMin"))
166         Возвращает ToHLSLVec3(FVector(-50.0f))
168       Иначе
168         Если (FStringView(Stem) == TEXTVIEW("BoundsMax"))
170           Возвращает ToHLSLVec3(FVector(50.0f))
172         Иначе
172           Если (FStringView(Stem) == TEXTVIEW("Color"))
174             Возвращает ToHLSLVec4(DefaultPoint.Color)
176           Иначе
176             Если (FStringView(Stem) == TEXTVIEW("Seed"))
178               Возвращает ToHLSLInt(PCGValueConstants::DefaultSeed)
180             Иначе
180               Если (FStringView(Stem) == TEXTVIEW("Steepness"))
182                 Возвращает ToHLSLFloat(DefaultPoint.Steepness)
184               Иначе
184                 Если (FStringView(Stem) == TEXTVIEW("Density"))
186                   Возвращает ToHLSLFloat(DefaultPoint.Density)
188                 Иначе
190                   Вызывает checkNoEntry()
191                   Возвращает {}
```

<a id="sym-563687"></a>

## PCGCustomHLSLKernel::AddPointGeneratorPreamble::__anonc650b4240202

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 196 · function

```
FString PCGCustomHLSLKernel::AddPointGeneratorPreamble::__anonc650b4240202(const TCHAR* Stem)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [&PinLabel, &DefaultValue]
197 Возвращает FString::Format(TEXT("        {0}_Set{1}({0}_DataIndex, 0, {2});\n"), { PinLabel, FString(Stem), DefaultValue(Stem) })
```

<a id="sym-563688"></a>

## PCGCustomHLSLKernel::AddPointGeneratorPreamble::__anonc650b4240302

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 201 · function

```
FString PCGCustomHLSLKernel::AddPointGeneratorPreamble::__anonc650b4240302(const TCHAR* Stem)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [&PinLabel, &DefaultValue]
202 Возвращает FString::Format(TEXT("    {0}_Set{1}({0}_DataIndex, ElementIndex, {2});\n"), { PinLabel, FString(Stem), DefaultValue(Stem) })
```

<a id="sym-563689"></a>

## PCGCustomHLSLKernel::AddTextureGeneratorPreamble

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 207 · function

```
void PCGCustomHLSLKernel::AddTextureGeneratorPreamble(FName InPinLabel,FString & OutPreamble)
```

AST · строки 207–215

```
209 Объявляет — const FString PinLabel = InPinLabel.ToString();
210 Обновляет OutPreamble операцией += с FString::Format(TEXT( "\n" "    // Zero-initialize for output pin {0}\n" "    {0}_Store({0}_DataIndex, ElementIndex, (float4)0.0f);\n"), { PinLabel })
```

<a id="sym-563690"></a>

## PCGCustomHLSLKernel::InitializeOutputDataPoint

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 229 · function

```
void PCGCustomHLSLKernel::InitializeOutputDataPoint(FName InInputLabel,FName InOutputLabel,int32 AllocProps,FString & OutPreamble)
```

AST с фрагментами · строки 229–265

```
231 Объявляет — const FString InputLabel = InInputLabel.ToString();
232 Объявляет — const FString OutputLabel = InOutputLabel.ToString();
235 Объявляет — FString CVRLines;
236 Перебор — for (const FPointPropertyEntry& Entry : PointPropertiesExceptDensity)
238   Если (!(AllocProps & static_cast<int32>(Entry.AllocBit)))
240     Обновляет CVRLines операцией += с FString::Format( TEXT("    if (ElementIndex == 0 || ({0}_GetAllocatedNativePropertiesMask() & {2}u))\n") TEXT("    {\n") TEXT("        {0}_Set{3}({0}_DataIndex, ElementIndex, {1}_Get{3}({1}_DataIndex, ElementIndex));\n") TEXT("    }\n"), { OutputLabel, InputLabel, FString::FromInt(static_cast<int32>(Entry.AllocBit)), FString(Entry.Stem) })
249 Если (!CVRLines.IsEmpty())
251   Обновляет OutPreamble операцией += с FString::Format(TEXT("\n    // Copy unwritten native properties; mask from C++ preserves CVR when output is 1-slot, copies per-element when N-slot.\n{0}"), { CVRLines })
254 Вызывает AppendPerElementBlock(AllocProps, OutPreamble, [&OutputLabel, &InputLabel](const TCHAR* Stem) -> FString { return FString::Format(TEXT("    {0}_Set{2}({0}_DataIndex, ElementIndex, {1}_Get{2}({1}_DataIndex, ElementIndex));\n"), { OutputLabel, InputLabel, FString(Stem) }); })
260 Обновляет OutPreamble операцией += с FString::Format(TEXT( "\n" "    // Copy metadata attributes from input.\n" "    PCG_COPY_METADATA_ATTRIBUTES_TO_OUTPUT({0}, {1}, {0}_DataIndex, ElementIndex, {1}_DataIndex, ElementIndex);\n"), { OutputLabel, InputLabel })
```

<a id="sym-563691"></a>

## PCGCustomHLSLKernel::InitializeOutputDataPoint::__anonc650b4240402

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 255 · function

```
FString PCGCustomHLSLKernel::InitializeOutputDataPoint::__anonc650b4240402(const TCHAR* Stem)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [&OutputLabel, &InputLabel]
256 Возвращает FString::Format(TEXT("    {0}_Set{2}({0}_DataIndex, ElementIndex, {1}_Get{2}({1}_DataIndex, ElementIndex));\n"), { OutputLabel, InputLabel, FString(Stem) })
```

<a id="sym-563692"></a>

## PCGCustomHLSLKernel::InitializeOutputDataAttributeSet

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 268 · function

```
void PCGCustomHLSLKernel::InitializeOutputDataAttributeSet(FName InInputLabel,FName InOutputLabel,FString & OutPreamble)
```

AST · строки 268–278

```
270 Объявляет — const FString InputLabel = InInputLabel.ToString();
271 Объявляет — const FString OutputLabel = InOutputLabel.ToString();
273 Обновляет OutPreamble операцией += с FString::Format(TEXT( "\n" "    // Processor always initializes outputs by copying input data elements.\n" "    PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT({1}, {0}, {1}_DataIndex, ElementIndex, {0}_DataIndex, ElementIndex);\n"), { InputLabel, OutputLabel })
```

<a id="sym-563693"></a>

## PCGCustomHLSLKernel::InitializeOutputDataTexture

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 281 · function

```
void PCGCustomHLSLKernel::InitializeOutputDataTexture(FName InInputLabel,FName InOutputLabel,FString & OutPreamble)
```

AST · строки 281–290

```
283 Объявляет — const FString InputLabel = InInputLabel.ToString();
284 Объявляет — const FString OutputLabel = InOutputLabel.ToString();
285 Обновляет OutPreamble операцией += с FString::Format(TEXT( "\n" "    // Processor always initializes outputs by copying the inputs.\n" "    {1}_Store({1}_DataIndex, ElementIndex, {0}_Load({0}_DataIndex, ElementIndex));\n"), { InputLabel, OutputLabel })
```

<a id="sym-563694"></a>

## PCGCustomHLSLKernel::GetDataTypeString

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 301 · function

```
FString PCGCustomHLSLKernel::GetDataTypeString(const FPCGDataTypeIdentifier & Type)
```

Возвращает результат Type.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает Type.ToString()
```

<a id="sym-563695"></a>

## PCGCustomHLSLKernel::ProcessTokenizedLine

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 307 · function

```
void PCGCustomHLSLKernel::ProcessTokenizedLine(const FString & InSourceString,const ISyntaxTokenizer::FTokenizedLine & InTokenizedLine,EParseState & InOutParseState,TArray<FPCGCustomHLSLParsedSource::FToken> & OutTokens)
```

AST · строки 307–408

```
309 Перебор — for (const ISyntaxTokenizer::FToken& Token : InTokenizedLine.Tokens)
311   Объявляет — FPCGCustomHLSLParsedSource::FToken& Run = OutTokens.Emplace_GetRef();
312   Записывает в Run.Range значение Token.Range
314   Объявляет — const FString TokenText = InSourceString.Mid(Token.Range.BeginIndex, Token.Range.Len());
315   Объявляет — const bool bIsWhitespace = TokenText.TrimEnd().IsEmpty();
317   Если (!bIsWhitespace)
319     Объявляет — bool bHasMatchedSyntax = false;
320     Если (Token.Type == ISyntaxTokenizer::ETokenType::Syntax)
322       Если (InOutParseState == EParseState::None && TokenText == TEXT("\""))
324         Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::DoubleQuotedString
325         Записывает в InOutParseState значение EParseState::LookingForDoubleQuotedString
326         Записывает в bHasMatchedSyntax значение true
328       Иначе
328         Если (InOutParseState == EParseState::LookingForDoubleQuotedString && TokenText == TEXT("\""))
330           Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Normal
331           Записывает в InOutParseState значение EParseState::None
333         Иначе
333           Если (InOutParseState == EParseState::None && TokenText == TEXT("\'"))
335             Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::SingleQuotedString
336             Записывает в InOutParseState значение EParseState::LookingForSingleQuotedString
337             Записывает в bHasMatchedSyntax значение true
339           Иначе
339             Если (InOutParseState == EParseState::LookingForSingleQuotedString && TokenText == TEXT("\'"))
341               Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Normal
342               Записывает в InOutParseState значение EParseState::None
344             Иначе
344               Если (InOutParseState == EParseState::None && TokenText.StartsWith(TEXT("#")))
346                 Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::PreProcessorKeyword
347                 Записывает в InOutParseState значение EParseState::None
349               Иначе
349                 Если (InOutParseState == EParseState::None && TokenText == TEXT("//"))
351                   Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Comment
352                   Записывает в InOutParseState значение EParseState::LookingForSingleLineComment
354                 Иначе
354                   Если (InOutParseState == EParseState::None && TokenText == TEXT("/*"))
356                     Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Comment
357                     Записывает в InOutParseState значение EParseState::LookingForMultiLineComment
359                   Иначе
359                     Если (InOutParseState == EParseState::LookingForMultiLineComment && TokenText == TEXT("*/"))
361                       Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Comment
362                       Записывает в InOutParseState значение EParseState::None
364                     Иначе
364                       Если (InOutParseState == EParseState::None && TChar<TCHAR>::IsIdentifier(TokenText[0]))
366                         Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Keyword
367                         Записывает в InOutParseState значение EParseState::None
369                       Иначе
369                         Если (InOutParseState == EParseState::None && !TChar<TCHAR>::IsIdentifier(TokenText[0]))
371                           Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Operator
372                           Записывает в InOutParseState значение EParseState::None
378     Если (Token.Type == ISyntaxTokenizer::ETokenType::Literal || !bHasMatchedSyntax)
380       Если (InOutParseState == EParseState::LookingForDoubleQuotedString)
382         Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::DoubleQuotedString
384       Иначе
384         Если (InOutParseState == EParseState::LookingForSingleQuotedString)
386           Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::SingleQuotedString
388         Иначе
388           Если (InOutParseState == EParseState::LookingForSingleLineComment)
390             Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Comment
392           Иначе
392             Если (InOutParseState == EParseState::LookingForMultiLineComment)
394               Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Comment
398   Иначе
400     Записывает в Run.Type значение FPCGCustomHLSLParsedSource::ETokenType::Whitespace
404 Если (InOutParseState != EParseState::LookingForMultiLineComment)
406   Записывает в InOutParseState значение EParseState::None
```

<a id="sym-563696"></a>

## PCGCustomHLSLKernel::ParseTokens

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 410 · function

```
void PCGCustomHLSLKernel::ParseTokens(const FString & InSourceString,const TArray<ISyntaxTokenizer::FTokenizedLine> & InTokenizedLines,TArray<FPCGCustomHLSLParsedSource::FToken> & OutTokens)
```

AST · строки 410–418

```
412 Объявляет — EParseState ParseState = EParseState::None;
414 Перебор — for(const ISyntaxTokenizer::FTokenizedLine& TokenizedLine : InTokenizedLines)
416   Вызывает ProcessTokenizedLine(InSourceString, TokenizedLine, ParseState, OutTokens)
```

<a id="sym-563697"></a>

## PCGCustomHLSLKernel::IsConstantValueExpression

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 425 · function

```
bool PCGCustomHLSLKernel::IsConstantValueExpression(const FString & Source,TArrayView<const FPCGCustomHLSLParsedSource::FToken> Tokens)
```

AST · строки 425–514

```
427 Операция — using ETokenType = FPCGCustomHLSLParsedSource::ETokenType;
428 Объявляет — static const TSet<FString> HLSLTypeConstructors = { TEXT("float"), TEXT("float1"), TEXT("float2"), TEXT("float3"), TEXT("float4"), TEXT("half"), TEXT("half1"), TEXT("half2"), TEXT("half3"), TEXT("half4"), TEXT("int"), TEXT("int1"), TEXT("int2"), TEXT("int3"), TEXT("int4"), TEXT("uint"), TEXT("uint1"), TEXT("uint2"), TEXT("uint3"), TEXT("uint4"), TEXT("double"), TEXT("bool"), };
436 Объявляет — bool bFoundNonWhitespace = false;
443 Объявляет — bool bPrevWasZero = false;
445 Перебор — for (const FPCGCustomHLSLParsedSource::FToken& Token : Tokens)
447   Выбор ветви — switch (Token.Type)
449     Ветка ETokenType::Whitespace
450       Записывает в bPrevWasZero значение false
451       Выходит из ближайшего цикла или switch — break;
452     Ветка ETokenType::Comment
453       Выходит из ближайшего цикла или switch — break;
454     Ветка ETokenType::Operator
455       Записывает в bFoundNonWhitespace значение true
456       Записывает в bPrevWasZero значение false
457       Выходит из ближайшего цикла или switch — break;
458     Ветка ETokenType::Keyword
460       Записывает в bFoundNonWhitespace значение true
461       Записывает в bPrevWasZero значение false
463       Объявляет — const FString Str = Source.Mid(Token.Range.BeginIndex, Token.Range.Len());
464       Если (!HLSLTypeConstructors.Contains(Str))
466         Возвращает false
469       Выходит из ближайшего цикла или switch — break;
471     Ветка ETokenType::Normal
473       Объявляет — const FString Str = Source.Mid(Token.Range.BeginIndex, Token.Range.Len());
474       Если (Str == TEXT(","))
476         Записывает в bPrevWasZero значение false
477         Выходит из ближайшего цикла или switch — break;
480       Записывает в bFoundNonWhitespace значение true
484       Объявляет — const bool bIsNumericStart = !Str.IsEmpty() && (FChar::IsDigit(Str[0]) || Str[0] == TEXT('.'));
485       Объявляет — const bool bIsLiteralSuffix = Str.Len() == 1 && (Str[0] == TEXT('f') || Str[0] == TEXT('F') || Str[0] == TEXT('h') || Str[0] == TEXT('H') || Str[0] == TEXT('u') || Str[0] == TEXT('U') || Str[0] == TEXT('l') || Str[0] == TEXT('L'));
489       Объявляет — bool bIsHexContinuation = false;
490       Если (bPrevWasZero && Str.Len() >= 2 && (Str[0] == TEXT('x') || Str[0] == TEXT('X')))
492         Записывает в bIsHexContinuation значение true
493         Цикл — for (int32 i = 1; i < Str.Len() && bIsHexContinuation; ++i)
495           Объявляет — const TCHAR c = Str[i];
496           Записывает в bIsHexContinuation значение FChar::IsDigit(c) || (c >= TEXT('a') && c <= TEXT('f')) || (c >= TEXT('A') && c <= TEXT('F'))
500       Если (!bIsNumericStart && !bIsLiteralSuffix && !bIsHexContinuation)
502         Возвращает false
505       Записывает в bPrevWasZero значение (Str == TEXT("0"))
506       Выходит из ближайшего цикла или switch — break;
508     Ветка default
509       Возвращает false
513 Возвращает bFoundNonWhitespace
```

<a id="sym-563698"></a>

## UPCGCustomHLSLKernel::InitializeInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 519 · function

```
void UPCGCustomHLSLKernel::InitializeInternal()
```

AST · строки 519–530

```
521 Вызывает Super::InitializeInternal()
523 Вызывает InitEntryPoint()
526 Вызывает ParseShaderSource()
529 Вызывает PopulateAttributeKeys()
```

<a id="sym-563699"></a>

## UPCGCustomHLSLKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 533 · function

```
bool UPCGCustomHLSLKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

AST · строки 533–561

```
535 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCustomHLSLKernel::IsKernelDataValid)
537 Если (!Super::IsKernelDataValid(InDataBinding, InContext))
539   Возвращает false
542 Если (InDataBinding)
544   Объявляет — FText* ErrorTextPtr = nullptr;
545   Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
546     Объявляет — FText ErrorText;
547     Записывает в ErrorTextPtr значение &ErrorText
550   Если (!AreAttributesValid(InDataBinding, InContext, ErrorTextPtr))
552     Если (ErrorTextPtr)
554       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), *ErrorTextPtr)
556     Возвращает false
560 Возвращает true
```

<a id="sym-563700"></a>

## UPCGCustomHLSLKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 563 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGCustomHLSLKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 563–837

```
565 Вызывает check(InBinding)
567 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
569 Объявляет — const FPCGPinPropertiesGPU* OutputPinProperties = CustomHLSLSettings->OutputPins.FindByPredicate([InOutputPinLabel](const FPCGPinPropertiesGPU& InProps) { return InProps.Label == InOutputPinLabel; });
570 Если (!OutputPinProperties)
572   Возвращает nullptr
575 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = nullptr;
576 Объявляет — const FName FirstOutputPinLabel = CustomHLSLSettings->OutputPins[0].Label;
579 Если (InOutputPinLabel == FirstOutputPinLabel && CustomHLSLSettings->IsProcessorKernel())
581   Если (const FPCGPinProperties* FirstInputPinProps = GetFirstInputPin())
583     Объявляет — const FPCGKernelPin FirstKernelPin(GetKernelIndex(), FirstInputPinProps->Label, /*bIsInput=*/true);
584     Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->ComputeKernelPinDataDesc(FirstKernelPin);
586     Если (ensure(InputDataDesc))
588       Записывает в OutDataDesc значение FPCGDataCollectionDesc::MakeSharedFrom(InputDataDesc)
590     Иначе
592       Вызывает UE_LOGF(LogPCG, Warning, "Kernel pin not registered in compute graph. May be due to unsupported pin type. KernelIndex=%d, PinLabel='%ls', Input=%d", FirstKernelPin.KernelIndex, *FirstKernelPin.PinLabel.ToString(), FirstKernelPin.bIsInput)
597       Возвращает nullptr
601 Иначе
601   Если (InOutputPinLabel == FirstOutputPinLabel && CustomHLSLSettings->IsGeneratorKernel() && CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::One)
603     Объявляет — const FPCGKernelParams* KernelParams = InBinding->GetCachedKernelParams(this);
605     Если (!ensure(KernelParams))
607       Возвращает nullptr
610     Записывает в OutDataDesc значение FPCGDataCollectionDesc::MakeShared()
613     Вызывает OutDataDesc->GetDataDescriptionsMutable().Emplace(CustomHLSLSettings->GetElementType(), KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElements)))
615   Иначе
615     Если (InOutputPinLabel == FirstOutputPinLabel && (CustomHLSLSettings->KernelType == EPCGKernelType::TextureGenerator || CustomHLSLSettings->KernelType == EPCGKernelType::TextureArrayGenerator))
617       Объявляет — const FPCGKernelParams* KernelParams = InBinding->GetCachedKernelParams(this);
619       Если (!ensure(KernelParams))
621         Возвращает nullptr
624       Записывает в OutDataDesc значение FPCGDataCollectionDesc::MakeShared()
626       Объявляет — const bool bIsArray = CustomHLSLSettings->KernelType == EPCGKernelType::TextureArrayGenerator;
627       Объявляет — const int NumElementsX = KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsX));
628       Объявляет — const int NumElementsY = KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsY));
629       Объявляет — const int NumElementsZ = bIsArray ? KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsZ)) : 0;
630       Объявляет — const EPCGRenderTargetFormat TextureFormat = KernelParams->GetValueEnum<EPCGRenderTargetFormat>(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, TextureFormat));
631       Объявляет — const EPCGTextureFilter TextureFilter = KernelParams->GetValueEnum<EPCGTextureFilter>(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, TextureFilter));
634       Объявляет — const FPCGDataTypeIdentifier DataType = bIsArray ? FPCGDataTypeInfoTexture2DArray::AsId() : FPCGDataTypeIdentifier(EPCGDataType::BaseTexture);
635       Вызывает OutDataDesc->GetDataDescriptionsMutable().Emplace(DataType, FIntVector4(NumElementsX, NumElementsY, NumElementsZ, 0))
636       Вызывает OutDataDesc->SetRenderTargetFormatForAllData(TextureFormat)
637       Вызывает OutDataDesc->SetTextureFilterForAllData(TextureFilter)
640       Если (bIsArray)
642         Вызывает OutDataDesc->SetTextureArraySizeForAllData(NumElementsZ)
645       Если (CustomHLSLSettings->bOverrideTextureTransform)
647         Вызывает OutDataDesc->SetTextureTransformForAllData(CustomHLSLSettings->TextureTransform)
649       Иначе
651         Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
652         Если (FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr)
654           Вызывает OutDataDesc->SetTextureTransformForAllData(UPCGTexture2DBaseData::ComputeTransform(Context->ExecutionSource.Get()))
658     Иначе
660       Записывает в OutDataDesc значение FPCGDataCollectionDesc::MakeShared()
662       Вызывает ComputeDataDescFromPinProperties(*OutputPinProperties, MakeArrayView(CustomHLSLSettings->InputPins), InBinding, OutDataDesc)
665 Если (!ensure(OutDataDesc))
667   Возвращает nullptr
672 Если (const FPCGKernelAttributeKeyList* CreatedKeyList = PinCreatedAttributeKeys.Find(InOutputPinLabel))
674   Перебор — for (const FPCGKernelAttributeKey& CreatedKey : CreatedKeyList->Keys)
676     Вызывает OutDataDesc->AddAttributeToAllData(CreatedKey, InBinding)
683 Объявляет — bool bOutputHasStringKeys = false;
685 Перебор — for (const FPCGDataDesc& DataDesc : OutDataDesc->GetDataDescriptions())
687   Объявляет — auto HasStringKey = [](const FPCGKernelAttributeDesc& InAttributeDesc) { return InAttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey || InAttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Name; };
692   Если (DataDesc.GetAttributeDescriptions().FindByPredicate(HasStringKey))
694     Записывает в bOutputHasStringKeys значение true
695     Выходит из ближайшего цикла или switch — break;
699 Если (bOutputHasStringKeys)
701   Объявляет — TArray<const TSharedPtr<const FPCGDataCollectionDesc>> RelevantInputDataDescs;
704   Перебор — for(const FPCGPinProperties& PinProps : CustomHLSLSettings->InputPins)
706     Объявляет — const FPCGKernelPin InputKernelPin(GetKernelIndex(), PinProps.Label, /*bIsInput=*/true);
707     Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputPinDesc = InBinding->ComputeKernelPinDataDesc(InputKernelPin);
709     Если (!ensure(InputPinDesc))
711       Переходит к следующей итерации — continue;
714     Объявляет — bool bFoundStringKeyAttribute = false;
716     Перебор — for (FPCGDataDesc& DataDesc : OutDataDesc->GetDataDescriptionsMutable())
718       Перебор — for (FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptionsMutable())
720         Обновляет bFoundStringKeyAttribute операцией |= с (AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey || AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Name)
724     Если (bFoundStringKeyAttribute)
726       Вызывает RelevantInputDataDescs.Add(InputPinDesc)
730   Если (!RelevantInputDataDescs.IsEmpty())
732     Перебор — for (FPCGDataDesc& DataDesc : OutDataDesc->GetDataDescriptionsMutable())
734       Перебор — for (FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptionsMutable())
736         Если (AttributeDesc.GetAttributeKey().GetType() != EPCGKernelAttributeType::StringKey && AttributeDesc.GetAttributeKey().GetType() != EPCGKernelAttributeType::Name)
738           Переходит к следующей итерации — continue;
741         Объявляет — bool bFoundMatchingAttribute = false;
743         Перебор — for (const TSharedPtr<const FPCGDataCollectionDesc>& InputPinDataDesc : RelevantInputDataDescs)
747           Перебор — for (const FPCGDataDesc& InputDataDesc : InputPinDataDesc->GetDataDescriptions())
749             Перебор — for (const FPCGKernelAttributeDesc& InputAttributeDesc : InputDataDesc.GetAttributeDescriptions())
751               Объявляет — const bool bIsString = InputAttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey || InputAttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Name;
752               Если (bIsString && InputAttributeDesc.GetAttributeKey().GetIdentifier() == AttributeDesc.GetAttributeKey().GetIdentifier())
754                 Вызывает AttributeDesc.AddUniqueStringKeys(InputAttributeDesc.GetUniqueStringKeys())
755                 Записывает в bFoundMatchingAttribute значение true
756                 Выходит из ближайшего цикла или switch — break;
762         Если (!bFoundMatchingAttribute)
766           Перебор — for (const TSharedPtr<const FPCGDataCollectionDesc>& InputPinDataDesc : RelevantInputDataDescs)
770             Перебор — for (const FPCGDataDesc& InputDataDesc : InputPinDataDesc->GetDataDescriptions())
772               Перебор — for (const FPCGKernelAttributeDesc& InputAttributeDesc : InputDataDesc.GetAttributeDescriptions())
774                 Если (InputAttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey || InputAttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Name)
776                   Вызывает AttributeDesc.AddUniqueStringKeys(InputAttributeDesc.GetUniqueStringKeys())
785   Иначе
789     Вызывает UE_LOGF(LogPCG, Warning, "No incoming attributes to obtain string keys from.")
795 Объявляет — int32 FullyAllocatedProps = 0;
796 Объявляет — int32 CVRProperties = 0;
799 Если (const int32* AllocatedProperties = PinToPropertiesWithSetters.Find(OutputPinProperties->Label))
801   Обновляет FullyAllocatedProps операцией |= с *AllocatedProperties
807 Если (const int32* ConstantOnlyProps = PinToPropertiesWithSingleConstantSetters.Find(OutputPinProperties->Label))
809   Если (!OutputPinProperties->PropertiesGPU.bAutoInitializeOutput)
811     Обновляет CVRProperties операцией |= с *ConstantOnlyProps
813   Иначе
815     Обновляет FullyAllocatedProps операцией |= с *ConstantOnlyProps
821 Если (CustomHLSLSettings->IsProcessorKernel() && !OutputPinProperties->PropertiesGPU.bAutoInitializeOutput)
823   Обновляет CVRProperties операцией |= с ~(PinToPropertiesWithSetters.FindRef(OutputPinProperties->Label) | PinToPropertiesWithSingleConstantSetters.FindRef(OutputPinProperties->Label))
826 Если (FullyAllocatedProps != 0)
828   Вызывает OutDataDesc->AllocatePropertiesForAllData(static_cast<EPCGPointNativeProperties>(FullyAllocatedProps))
830 Если (CVRProperties != 0)
832   Вызывает OutDataDesc->DeallocatePropertiesForAllData(static_cast<EPCGPointNativeProperties>(CVRProperties))
836 Возвращает OutDataDesc
```

<a id="sym-563701"></a>

## UPCGCustomHLSLKernel::ComputeOutputBindingDataDesc::__anonc650b4240502

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 569 · function

```
UPCGCustomHLSLKernel::ComputeOutputBindingDataDesc::__anonc650b4240502(const FPCGPinPropertiesGPU& InProps)
```

Лямбда AST · строки 569–569

```
569 Захват лямбды — [InOutputPinLabel]
569 Возвращает InProps.Label == InOutputPinLabel
```

<a id="sym-563702"></a>

## UPCGCustomHLSLKernel::ComputeOutputBindingDataDesc::__anonc650b4240602

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 688 · function

```
UPCGCustomHLSLKernel::ComputeOutputBindingDataDesc::__anonc650b4240602(const FPCGKernelAttributeDesc& InAttributeDesc)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — []
689 Возвращает InAttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey || InAttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Name
```

<a id="sym-563703"></a>

## UPCGCustomHLSLKernel::GetCookedSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 840 · function

```
FString UPCGCustomHLSLKernel::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

AST · строки 840–1024

```
842 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
843 Объявляет — FString ShaderPathName = CustomHLSLSettings->GetPathName();
844 Вызывает PCGComputeHelpers::ConvertObjectPathToShaderFilePath(ShaderPathName)
846 Объявляет — const FString Source = ProcessShaderSource(InOutContext, ParsedSources[0]);
847 Объявляет — const FString AdditionalSources = ProcessAdditionalShaderSources(InOutContext);
850 Объявляет — const FIntVector GroupSize(PCGComputeConstants::THREAD_GROUP_SIZE, 1, 1);
851 Объявляет — const FString KernelFunc = FString::Printf( TEXT("[numthreads(%d, %d, %d)]\nvoid %s(uint3 GroupId : SV_GroupID, uint GroupIndex : SV_GroupIndex)"), GroupSize.X, GroupSize.Y, GroupSize.Z, *GetEntryPoint());
855 Объявляет — const FString UnWrappedDispatchThreadId = FString::Printf( TEXT("GetUnWrappedDispatchThreadId(GroupId, GroupIndex, %d)"), GroupSize.X * GroupSize.Y * GroupSize.Z );
861 Объявляет — FString KernelSpecificPreamble = TEXT("    // Kernel preamble\n");
863 Объявляет — auto AddThreadInfoForPin = [&KernelSpecificPreamble](const FPCGPinProperties* InPin) { check(InPin); KernelSpecificPreamble += FString::Format(TEXT( "    uint {0}_DataIndex;\n" "    if (!{0}_GetThreadData(ThreadIndex, {0}_DataIndex, ElementIndex)) return;\n"), { InPin->Label.ToString() }); };
874 Вызывает ensure(CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::One || CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Two || CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Three)
878 Если (CustomHLSLSettings->IsProcessorKernel())
880   Объявляет — const FPCGPinProperties* InputPin = GetFirstInputPin();
881   Объявляет — const FPCGPinPropertiesGPU* OutputPin = GetFirstOutputPin();
883   Если (InputPin && OutputPin)
885     Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::One)
887       Обновляет KernelSpecificPreamble операцией += с TEXT("    uint ElementIndex; // Assumption - element index identical in input and output data for processor.\n")
889     Иначе
889       Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Two)
891         Обновляет KernelSpecificPreamble операцией += с TEXT("    uint2 ElementIndex; // Assumption - element index identical in input and output data.\n")
893       Иначе
893         Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Three)
895           Обновляет KernelSpecificPreamble операцией += с TEXT("    uint3 ElementIndex; // Assumption - element index identical in input and output data.\n")
898     Вызывает AddThreadInfoForPin(InputPin)
899     Вызывает AddThreadInfoForPin(OutputPin)
901     Если (CustomHLSLSettings->IsPointKernel())
903       Обновляет KernelSpecificPreamble операцией += с FString::Format(TEXT( "    if ({0}_IsPointRemoved({0}_DataIndex, ElementIndex))\n" "    {\n" "        {1}_RemovePoint({1}_DataIndex, ElementIndex);\n" "        return;\n" "    }\n"), { InputPin->Label.ToString(), OutputPin->Label.ToString() })
911       Если (OutputPin->PropertiesGPU.bAutoInitializeOutput)
913         Вызывает PCGCustomHLSLKernel::InitializeOutputDataPoint(InputPin->Label, OutputPin->Label, PinToPropertiesWithSetters.FindRef(OutputPin->Label), KernelSpecificPreamble)
916     Иначе
916       Если (CustomHLSLSettings->IsAttributeSetKernel() && OutputPin->PropertiesGPU.bAutoInitializeOutput)
918         Вызывает PCGCustomHLSLKernel::InitializeOutputDataAttributeSet(InputPin->Label, OutputPin->Label, KernelSpecificPreamble)
920       Иначе
920         Если (CustomHLSLSettings->IsTextureKernel() && OutputPin->PropertiesGPU.bAutoInitializeOutput)
922           Вызывает PCGCustomHLSLKernel::InitializeOutputDataTexture(InputPin->Label, OutputPin->Label, KernelSpecificPreamble)
926 Иначе
926   Если (CustomHLSLSettings->IsGeneratorKernel())
928     Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::One)
930       Обновляет KernelSpecificPreamble операцией += с TEXT("    const uint NumElements = NumElements_GetOverridableValue();\n")
932     Иначе
932       Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Two)
934         Обновляет KernelSpecificPreamble операцией += с TEXT("    const uint2 NumElements = uint2(NumElementsX_GetOverridableValue(), NumElementsY_GetOverridableValue());\n")
936       Иначе
936         Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Three)
938           Обновляет KernelSpecificPreamble операцией += с TEXT("    const uint3 NumElements = uint3(NumElementsX_GetOverridableValue(), NumElementsY_GetOverridableValue(), NumElementsZ_GetOverridableValue());\n")
941     Если (CustomHLSLSettings->IsPointKernel())
943       Обновляет KernelSpecificPreamble операцией += с TEXT( "    // NumPoints is deprecated.\n" "    const uint NumPoints = NumElements;\n")
948     Если (const FPCGPinPropertiesGPU* OutputPin = GetFirstOutputPin())
950       Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::One)
952         Обновляет KernelSpecificPreamble операцией += с TEXT("    uint ElementIndex; // Assumption - element index identical in input and output data.\n")
954       Иначе
954         Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Two)
956           Обновляет KernelSpecificPreamble операцией += с TEXT("    uint2 ElementIndex; // Assumption - element index identical in input and output data.\n")
958         Иначе
958           Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Three)
960             Обновляет KernelSpecificPreamble операцией += с TEXT("    uint3 ElementIndex; // Assumption - element index identical in input and output data.\n")
963       Вызывает AddThreadInfoForPin(OutputPin)
965       Если (CustomHLSLSettings->IsPointKernel() && OutputPin->PropertiesGPU.bAutoInitializeOutput)
971         Объявляет — const int32 AllocProps = PinToPropertiesWithSetters.FindRef(OutputPin->Label) | PinToPropertiesWithSingleConstantSetters.FindRef(OutputPin->Label);
972         Вызывает PCGCustomHLSLKernel::AddPointGeneratorPreamble(OutputPin->Label, AllocProps, KernelSpecificPreamble)
974       Иначе
974         Если (CustomHLSLSettings->IsTextureKernel() && OutputPin->PropertiesGPU.bAutoInitializeOutput)
976           Вызывает PCGCustomHLSLKernel::AddTextureGeneratorPreamble(OutputPin->Label, KernelSpecificPreamble)
979       Если (OutputPin->PropertiesGPU.bAutoInitializeOutput)
981         Объявляет — const FPCGKernelAttributeKeyList* AttrKeys = PinCreatedAttributeKeys.Find(OutputPin->Label);
982         Если (AttrKeys && !AttrKeys->Keys.IsEmpty())
984           Вызывает PCGCustomHLSLKernel::AddMetadataInitPreamble(OutputPin->Label, AttrKeys, KernelSpecificPreamble)
990 Объявляет — FString Result;
1010 Записывает в Result значение FString::Printf(TEXT( "%s\n\n" // AdditionalSources "%s\n" // KernelFunc "{\n" "	const uint ThreadIndex = %s;\n" // UnWrappedDispatchThreadId "	if (ThreadIndex >= GetNumThreads().x) return;\n" "%s\n" // KernelSpecificPreamble "#line 0 \"%s\"\n" // ShaderPathName "%s\n" // Source "}\n"), *AdditionalSources, *KernelFunc, *UnWrappedDispatchThreadId, *KernelSpecificPreamble, *ShaderPathName, *Source)
1023 Возвращает Result
```

<a id="sym-563704"></a>

## UPCGCustomHLSLKernel::GetCookedSource::__anonc650b4240702

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 864 · function

```
UPCGCustomHLSLKernel::GetCookedSource::__anonc650b4240702(const FPCGPinProperties* InPin)
```

Лямбда AST · строки 864–871

```
863 Захват лямбды — [&KernelSpecificPreamble]
865 Вызывает check(InPin)
867 Обновляет KernelSpecificPreamble операцией += с FString::Format(TEXT( "    uint {0}_DataIndex;\n" "    if (!{0}_GetThreadData(ThreadIndex, {0}_DataIndex, ElementIndex)) return;\n"), { InPin->Label.ToString() })
```

<a id="sym-563705"></a>

## UPCGCustomHLSLKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1026 · function

```
void UPCGCustomHLSLKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 1026–1034

```
1028 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
1030 Объявляет — TObjectPtr<UPCGCustomHLSLDataInterface> NodeDI = InOutContext.NewObject_AnyThread<UPCGCustomHLSLDataInterface>(InObjectOuter);
1031 Вызывает NodeDI->SetProducerKernel(this)
1033 Вызывает OutDataInterfaces.Add(NodeDI)
```

<a id="sym-563706"></a>

## UPCGCustomHLSLKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1037 · function

```
int UPCGCustomHLSLKernel::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 1037–1123

```
1039 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1040 Объявляет — int ThreadCount = 0;
1042 Объявляет — const FPCGKernelParams* KernelParams = InBinding->GetCachedKernelParams(this);
1044 Если (!ensure(KernelParams))
1046   Возвращает ThreadCount
1049 Если (CustomHLSLSettings->IsGeneratorKernel())
1052   Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::One)
1054     Записывает в ThreadCount значение KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElements))
1056   Иначе
1056     Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Two)
1058       Объявляет — const int NumElementsX = KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsX));
1059       Объявляет — const int NumElementsY = KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsY));
1062       Записывает в ThreadCount значение NumElementsX * NumElementsY
1064     Иначе
1064       Если (CustomHLSLSettings->GetElementDimension() == EPCGElementDimension::Three)
1066         Объявляет — const int NumElementsX = KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsX));
1067         Объявляет — const int NumElementsY = KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsY));
1068         Объявляет — const int NumElementsZ = KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsZ));
1071         Записывает в ThreadCount значение NumElementsX * NumElementsY * NumElementsZ
1073       Иначе
1076         Вызывает checkNoEntry()
1079 Иначе
1079   Если (CustomHLSLSettings->IsProcessorKernel())
1082     Если (const FPCGPinProperties* InputPin = GetFirstInputPin())
1084       Записывает в ThreadCount значение GetElementCountForInputPin(*InputPin, InBinding)
1087   Иначе
1087     Если (CustomHLSLSettings->KernelType == EPCGKernelType::Custom)
1089       Если (CustomHLSLSettings->DispatchThreadCount == EPCGDispatchThreadCount::FromFirstOutputPin)
1091         Если (const FPCGPinPropertiesGPU* OutputPin = CustomHLSLSettings->OutputPins.IsEmpty() ? nullptr : &CustomHLSLSettings->OutputPins[0])
1093           Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> Desc = InBinding->GetCachedKernelPinDataDesc(this, OutputPin->Label, /*bIsInput=*/false);
1094           Записывает в ThreadCount значение Desc ? Desc->ComputeTotalElementCount() : 0
1097       Иначе
1097         Если (CustomHLSLSettings->DispatchThreadCount == EPCGDispatchThreadCount::FromProductOfInputPins)
1099           Перебор — for (const FName& PinLabel : CustomHLSLSettings->ThreadCountInputPinLabels)
1101             Если (const FPCGPinProperties* InputPin = CustomHLSLSettings->InputPins.FindByPredicate([PinLabel](const FPCGPinProperties& InProps) { return InProps.Label == PinLabel; }))
1103               Записывает в ThreadCount значение FMath::Max(ThreadCount, 1) * GetElementCountForInputPin(*InputPin, InBinding)
1107         Иначе
1107           Если (CustomHLSLSettings->DispatchThreadCount == EPCGDispatchThreadCount::Fixed)
1109             Записывает в ThreadCount значение KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, FixedThreadCount))
1112     Иначе
1114       Вызывает checkNoEntry()
1117 Если (IsThreadCountMultiplierInUse())
1119   Обновляет ThreadCount операцией *= с KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, ThreadCountMultiplier))
1122 Возвращает ThreadCount
```

<a id="sym-563707"></a>

## UPCGCustomHLSLKernel::ComputeThreadCount::__anonc650b4240802

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1101 · function

```
UPCGCustomHLSLKernel::ComputeThreadCount::__anonc650b4240802(const FPCGPinProperties& InProps)
```

Лямбда AST · строки 1101–1101

```
1101 Захват лямбды — [PinLabel]
1101 Возвращает InProps.Label == PinLabel
```

<a id="sym-563708"></a>

## UPCGCustomHLSLKernel::GetDataLabels

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1125 · function

```
void UPCGCustomHLSLKernel::GetDataLabels(FName InPinLabel,TArray<FString> & OutDataLabels) const
```

AST · строки 1125–1131

```
1127 Если (const FPCGDataLabels* DataLabels = PinDataLabels.PinToDataLabels.Find(InPinLabel))
1129   Записывает в OutDataLabels значение DataLabels->Labels
```

<a id="sym-563709"></a>

## UPCGCustomHLSLKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1133 · function

```
void UPCGCustomHLSLKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

Передаёт управление OutKeys.Append с аргументами KernelAttributeKeys. Сам вызов записан как отдельная инструкция.

AST · строки 1133–1136

```
1135 Вызывает OutKeys.Append(KernelAttributeKeys)
```

<a id="sym-563710"></a>

## UPCGCustomHLSLKernel::GetThreadCountMultiplier

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1138 · function

```
uint32 UPCGCustomHLSLKernel::GetThreadCountMultiplier() const
```

AST · строки 1138–1142

```
1140 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1141 Возвращает CustomHLSLSettings->ThreadCountMultiplier
```

<a id="sym-563711"></a>

## UPCGCustomHLSLKernel::GetElementCountMultiplier

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1144 · function

```
uint32 UPCGCustomHLSLKernel::GetElementCountMultiplier(FName InOutputPinLabel) const
```

AST · строки 1144–1157

```
1146 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1148 Если (const FPCGPinPropertiesGPU* PinProps = CustomHLSLSettings->OutputPins.FindByPredicate([InOutputPinLabel](const FPCGPinPropertiesGPU& InProps) { return InProps.Label == InOutputPinLabel; }))
1150   Возвращает PinProps->GetElementCountMultiplier()
1152 Иначе
1154   Вызывает ensure(false)
1155   Возвращает 1u
```

<a id="sym-563712"></a>

## UPCGCustomHLSLKernel::GetElementCountMultiplier::__anonc650b4240902

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1148 · function

```
UPCGCustomHLSLKernel::GetElementCountMultiplier::__anonc650b4240902(const FPCGPinPropertiesGPU& InProps)
```

Лямбда AST · строки 1148–1148

```
1148 Захват лямбды — [InOutputPinLabel]
1148 Возвращает InProps.Label == InOutputPinLabel
```

<a id="sym-563713"></a>

## UPCGCustomHLSLKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1159 · function

```
void UPCGCustomHLSLKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 1159–1163

```
1161 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1162 Записывает в OutPins значение CustomHLSLSettings->InputPins
```

<a id="sym-563714"></a>

## UPCGCustomHLSLKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1165 · function

```
void UPCGCustomHLSLKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

AST · строки 1165–1169

```
1167 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1168 Записывает в OutPins значение CustomHLSLSettings->OutputPins
```

<a id="sym-563715"></a>

## UPCGCustomHLSLKernel::InitEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1172 · function

```
void UPCGCustomHLSLKernel::InitEntryPoint()
```

AST · строки 1172–1217

```
1174 Объявляет — const UPCGSettings* Settings = GetSettings();
1175 Вызывает check(Settings)
1178 Объявляет — const UPCGNode* Node = GetNode();
1179 Если (Node && Node->HasAuthoredTitle())
1181   Записывает в EntryPoint значение Node->GetAuthoredTitleName().ToString()
1183 Иначе
1185   Записывает в EntryPoint значение Settings->GetDefaultNodeTitle().ToString()
1193 Обновляет EntryPoint операцией += с TEXT("_") + GetFName().GetPlainNameString()
1199 Перебор — for (TCHAR& Char : EntryPoint)
1201   Объявляет — const bool bValidIdentifierChar = (Char >= TCHAR('a') && Char <= TCHAR('z')) || (Char >= TCHAR('A') && Char <= TCHAR('Z')) || (Char >= TCHAR('0') && Char <= TCHAR('9')) || (Char == TCHAR('_'));
1206   Если (!bValidIdentifierChar)
1208     Записывает в Char значение TCHAR('_')
1213 Если (!EntryPoint.IsEmpty() && EntryPoint[0] >= TCHAR('0') && EntryPoint[0] <= TCHAR('9'))
1215   Вызывает EntryPoint.InsertAt(0, TCHAR('_'))
```

<a id="sym-563716"></a>

## UPCGCustomHLSLKernel::PopulateAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1219 · function

```
void UPCGCustomHLSLKernel::PopulateAttributeKeys()
```

AST · строки 1219–1271

```
1221 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1223 Вызывает PinCreatedAttributeKeys.Reset()
1227 Если (CustomHLSLSettings->bPerPinAttributeCreationSettings)
1229   Перебор — for (const FPCGPinPropertiesGPU& OutputPin : CustomHLSLSettings->OutputPins)
1231     Перебор — for (const FPCGKernelAttributeKey& AuthoredKey : OutputPin.PropertiesGPU.CreatedKernelAttributeKeys)
1233       Если (AuthoredKey.IsValid())
1235         Вызывает KernelAttributeKeys.AddUnique(AuthoredKey)
1236         Вызывает PinCreatedAttributeKeys.FindOrAdd(OutputPin.Label).Keys.AddUnique(AuthoredKey)
1244 Перебор — for (const FPCGCustomHLSLParsedSource& ParsedSource : ParsedSources)
1246   Перебор — for (const FPCGParsedAttributeFunction& AttrFunc : ParsedSource.AttributeFunctions)
1248     Объявляет — const bool bIsSet = (AttrFunc.FunctionName == PCGCustomHLSLKernel::AttributeFunctionSetKeyword);
1249     Объявляет — const bool bIsAtomicAdd = (AttrFunc.FunctionName == PCGCustomHLSLKernel::AttributeFunctionAtomicAddKeyword);
1250     Если (!bIsSet && !bIsAtomicAdd)
1252       Переходит к следующей итерации — continue;
1255     Объявляет — const FPCGKernelAttributeKey InferredKey(FPCGAttributePropertySelector::CreateSelectorFromString(AttrFunc.AttributeName), static_cast<EPCGKernelAttributeType>(AttrFunc.AttributeType));
1256     Если (!InferredKey.IsValid())
1258       Переходит к следующей итерации — continue;
1261     Объявляет — const FName PinLabel(*AttrFunc.PinLabel);
1262     Объявляет — TArray<FPCGKernelAttributeKey>& PinKeys = PinCreatedAttributeKeys.FindOrAdd(PinLabel).Keys;
1263     Если (PinKeys.Contains(InferredKey))
1265       Переходит к следующей итерации — continue;
1268     Вызывает PinKeys.Add(InferredKey)
```

<a id="sym-563717"></a>

## UPCGCustomHLSLKernel::ParseShaderSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1273 · function

```
void UPCGCustomHLSLKernel::ParseShaderSource()
```

AST · строки 1273–1771

```
1275 Вызывает KernelAttributeKeys.Reset()
1276 Вызывает PinToPropertiesWithSetters.Empty()
1277 Вызывает PinToPropertiesWithSingleConstantSetters.Empty()
1278 Вызывает PinWrittenTransformSetters.Empty()
1280 Вызывает CreateParsedSources()
1282 Объявляет — static const TArray<FString> AttributeTypeStrings = { TEXT("Bool"), TEXT("Int"), TEXT("Uint"), TEXT("Float"), TEXT("Float2"), TEXT("Float3"), TEXT("Float4"), TEXT("Rotator"), TEXT("Quat"), TEXT("Transform"), TEXT("StringKey"), TEXT("Name"), };
1299 Объявляет — TArray<FString> AdditionalKeywords;
1300 Объявляет — TArray<FString> AttributeKeywords;
1301 Объявляет — TArray<FString> CopyElementKeywords;
1302 Объявляет — TArray<FString> InitializeKeywords;
1303 Объявляет — TArray<FString> PointPropertySetterKeywords;
1305 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1307 Перебор — for (const FPCGPinProperties& PinProps : CustomHLSLSettings->InputPins)
1309   Если (!!(PinProps.AllowedTypes & (EPCGDataType::Point | EPCGDataType::Param)))
1311     Перебор — for (const FString& AttributeTypeString : AttributeTypeStrings)
1313       Вызывает AttributeKeywords.Add(PinProps.Label.ToString() + "_" + PCGCustomHLSLKernel::AttributeFunctionGetKeyword + AttributeTypeString)
1318 Перебор — for (const FPCGPinProperties& PinProps : CustomHLSLSettings->OutputPins)
1320   Объявляет — const FString PinStr = PinProps.Label.ToString();
1322   Если (!!(PinProps.AllowedTypes & (EPCGDataType::Point | EPCGDataType::Param)))
1324     Перебор — for (const FString& AttributeTypeString : AttributeTypeStrings)
1326       Вызывает AttributeKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::AttributeFunctionSetKeyword + AttributeTypeString)
1329     Вызывает AttributeKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::AttributeFunctionAtomicAddKeyword + PCGCustomHLSLKernel::AttributeFunctionAtomicAddType)
1331     Перебор — for (const FPCGPinProperties& InputPinProps : CustomHLSLSettings->InputPins)
1333       Если (InputPinProps.AllowedTypes == PinProps.AllowedTypes)
1335         Вызывает CopyElementKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::CopyElementFunctionKeyword + TEXT("_") + InputPinProps.Label.ToString())
1339     Вызывает InitializeKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::InitializeFunctionKeyword)
1341   Иначе
1341     Если (!!(PinProps.AllowedTypes & EPCGDataType::BaseTexture) || PinProps.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
1343       Вызывает InitializeKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::StoreFunctionKeyword)
1345     Иначе
1345       Если (PinProps.AllowedTypes.IsChildOf(FPCGDataTypeInfoRawBuffer::AsId()))
1347         Вызывает InitializeKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::StoreFunctionKeyword)
1348         Вызывает InitializeKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::Store4FunctionKeyword)
1351   Если (!!(PinProps.AllowedTypes & EPCGDataType::Point))
1353     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetPositionKeyword)
1354     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetRotationKeyword)
1355     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetScaleKeyword)
1356     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetBoundsMinKeyword)
1357     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetBoundsMaxKeyword)
1358     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetColorKeyword)
1359     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetDensityKeyword)
1360     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetSteepnessKeyword)
1361     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetSeedKeyword)
1362     Вызывает PointPropertySetterKeywords.Add(PinStr + TEXT("_") + PCGCustomHLSLKernel::SetPointTransformKeyword)
1366 Вызывает AdditionalKeywords.Append(AttributeKeywords)
1367 Вызывает AdditionalKeywords.Append(CopyElementKeywords)
1368 Вызывает AdditionalKeywords.Append(InitializeKeywords)
1369 Вызывает AdditionalKeywords.Append(PointPropertySetterKeywords)
1371 Объявляет — FPCGSyntaxTokenizerParams TokenizerParams;
1372 Записывает в TokenizerParams.AdditionalKeywords значение MoveTemp(AdditionalKeywords)
1374 Объявляет — TSharedPtr<ISyntaxTokenizer> Tokenizer = MakeShared<FPCGHLSLSyntaxTokenizer>(TokenizerParams);
1375 Вызывает check(Tokenizer.IsValid())
1377 Объявляет — auto ParseHelper = [&](FPCGCustomHLSLParsedSource& InOutParsedSource) { TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines; Tokenizer->Process(TokenizedLines, InOutParsedSource.Source); PCGCustomHLSLKernel::ParseTokens(InOutParsedSource.Source, TokenizedLines, InOutParsedSource.Tokens); // Information about an attribute function looking for a match. struct FAttributeFunctionMatch { FString PinStr; FString FuncStr; FString TypeStr; FString NameStr; int32 MatchBeginning = INDEX_NONE; int32 EncounteredCommas = 0; const int32 RequiredCommas = 2; void Reset() { PinStr = ""; FuncStr = ""; TypeStr = ""; NameStr = ""; MatchBeginning = INDEX_NONE; EncounteredCommas = 0; } }; FAttributeFunctionMatch AttributeFunctionMatch; bool bLookingForAttributeFunctionMatch = false; FString SingleQuoteString = ""; bool bLookingForSingleQuoteMatch = false; struct FPropertySetterState { FString PinStr; EPCGPointNativeProperties PropertyFlag = EPCGPointNativeProperties::None; int32 TRSBit = 0; // Fine-grained TRS component bit (TRSPositionBit etc.), or 0 for non-TRS properties. int32 ParenDepth = 0; int32 ArgCommaCount = 0; bool bCollectingValueArg = false; int32 ValueArgStartTokenIndex = INDEX_NONE; }; FPropertySetterState PropertySetterState; bool bLookingForPropertySetterValueArg = false; // Tracks which fine-grained TRS sub-components (TRSPositionBit etc.) have been written with constant-only expressions per pin. Used to distinguish "Position then Rotation" (different sub-setters, both CVR-eligible) // from "Position then Position" (same sub-setter written twice, must demote to non-CVR). TMap<FName, int32> PinConstantTRSSetters; auto AddCompletedAttributeFunction = [&KernelAttributeKeys=KernelAttributeKeys, &AttributeFunctions=InOutParsedSource.AttributeFunctions](const FAttributeFunctionMatch& InAttributeFunction) { if (InAttributeFunction.EncounteredCommas != InAttributeFunction.RequiredCommas) { return; } // @todo_pcg: Validate NameStr in [a-zA-Z0-9 -_\/] ? const FString& PinStr = InAttributeFunction.PinStr; const FString& FuncStr = InAttributeFunction.FuncStr; const FString& TypeStr = InAttributeFunction.TypeStr; const FString& NameStr = InAttributeFunction.NameStr; const FString UsageString = PinStr + TEXT("_") + FuncStr + TypeStr; if (PinStr.IsEmpty() || FuncStr.IsEmpty() || TypeStr.IsEmpty() || NameStr.IsEmpty()) { UE_LOGF(LogPCG, Error, "Invalid attribute usage in shader source: '%ls' on attribute name '%ls'.", *UsageString, *NameStr); return; } const UEnum* AttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>(); check(AttributeTypeEnum); const int64 AttributeType = AttributeTypeEnum->GetValueByName(FName(*TypeStr)); if (AttributeType == INDEX_NONE) { UE_LOGF(LogPCG, Error, "Invalid attribute type in shader source: '%ls' on attribute name '%ls'.", *UsageString, *NameStr); return; } // Add the attribute if it hasn't already been referenced.
			const FPCGKernelAttributeKey Key(FPCGAttributePropertySelector::CreateSelectorFromString(NameStr), static_cast<EPCGKernelAttributeType>(AttributeType));

			if (Key.IsValid())
			{
				KernelAttributeKeys.AddUnique(Key);
				AttributeFunctions.Emplace(PinStr, FuncStr, AttributeType, NameStr, InAttributeFunction.MatchBeginning);
			}
		};

		const int32 NumTokens = InOutParsedSource.Tokens.Num();

		for (int32 TokenIndex = 0; TokenIndex < NumTokens; ++TokenIndex)
		{
			const FPCGCustomHLSLParsedSource::FToken& Token = InOutParsedSource.Tokens[TokenIndex];
			const FString TokenString = InOutParsedSource.Source.Mid(Token.Range.BeginIndex, Token.Range.Len());

			// Track paren depth and collect the value argument for property setter calls.
			if (bLookingForPropertySetterValueArg)
			{
				if (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::Operator)
				{
					if (TokenString == TEXT("("))
					{
						++PropertySetterState.ParenDepth;
					}
					else if (TokenString == TEXT(")"))
					{
						if (PropertySetterState.ParenDepth == 1)
						{
							// Closing paren of the setter call - evaluate the collected value tokens.
							if (PropertySetterState.bCollectingValueArg && PropertySetterState.ValueArgStartTokenIndex != INDEX_NONE)
							{
								const int32 ValueTokenCount = TokenIndex - PropertySetterState.ValueArgStartTokenIndex;
								TArrayView<const FPCGCustomHLSLParsedSource::FToken> ValueTokens(InOutParsedSource.Tokens.GetData() + PropertySetterState.ValueArgStartTokenIndex, ValueTokenCount);
								const bool bIsConstant = PCGCustomHLSLKernel::IsConstantValueExpression(InOutParsedSource.Source, ValueTokens);
								const FName PinName(PropertySetterState.PinStr);
								const int32 PropertyBit = static_cast<int32>(PropertySetterState.PropertyFlag);
								const int32 TRSBit = PropertySetterState.TRSBit;

								if (bIsConstant)
								{
									// Only track as constant if no non-constant setter has been seen for this property.
									if (!(PinToPropertiesWithSetters.FindRef(PinName) & PropertyBit))
									{
										// For TRS sub-setters (Position/Rotation/Scale), use a fine-grained bit to detect
										// duplicate writes. Position then Rotation both share Transform's PropertyBit, but // are different setters - both can remain CVR. Position then Position again must demote. // For non-TRS properties, the coarse PropertyBit is sufficient. const bool bAlreadySeen = (TRSBit != 0) ? (PinConstantTRSSetters.FindRef(PinName) & TRSBit) != 0 : (PinToPropertiesWithSingleConstantSetters.FindRef(PinName) & PropertyBit) != 0; if (bAlreadySeen) { // Second constant write to the same setter - values may differ per element. // Promote to non-constant so the buffer gets N slots. PinToPropertiesWithSingleConstantSetters.FindOrAdd(PinName) &= ~PropertyBit; PinToPropertiesWithSetters.FindOrAdd(PinName) |= PropertyBit; } else { PinToPropertiesWithSingleConstantSetters.FindOrAdd(PinName) |= PropertyBit; if (TRSBit != 0) { PinConstantTRSSetters.FindOrAdd(PinName) |= TRSBit; } } } } else { PinToPropertiesWithSetters.FindOrAdd(PinName) |= PropertyBit; // Non-constant (or conditional-constant) setter wins - remove from constant-only if previously marked. if (int32* ConstantProps = PinToPropertiesWithSingleConstantSetters.Find(PinName)) { *ConstantProps &= ~PropertyBit; } if (TRSBit != 0) { if (int32* TRSSetters = PinConstantTRSSetters.Find(PinName)) { *TRSSetters &= ~TRSBit; } } } } bLookingForPropertySetterValueArg = false; } else { --PropertySetterState.ParenDepth; } } } else if (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::Normal && TokenString == TEXT(",") && PropertySetterState.ParenDepth == 1) { ++PropertySetterState.ArgCommaCount; if (PropertySetterState.ArgCommaCount == 2) { // Third argument is the value - start collecting from the next token. PropertySetterState.bCollectingValueArg = true; PropertySetterState.ValueArgStartTokenIndex = TokenIndex + 1; } } // Do NOT continue here - attribute function matching (keyword detection, comma counting, single-quote parsing) must also run for tokens inside the setter's value argument.
				// Tokens inside the setter's value argument must reach the attribute-function path to handle nested attribute getters like: // Out_SetScale(..., CalculateScale(LayerData_GetFloat3(0u, 0u, 'Scale'))); // The depth-1 comma guard on ArgCommaCount above prevents double-counting. } if (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::Keyword) { if (AttributeKeywords.Contains(TokenString)) { AttributeFunctionMatch.Reset(); // Use the last underscore as a delimiter in case the pin name contains underscores. int32 DelimiterIndex = INDEX_NONE; TokenString.FindLastChar('_', DelimiterIndex); AttributeFunctionMatch.PinStr = TokenString.Left(DelimiterIndex); int32 TypeIndex = 0; for (; TypeIndex < AttributeTypeStrings.Num(); ++TypeIndex) { if (TokenString.EndsWith(AttributeTypeStrings[TypeIndex])) { break; } } if (TypeIndex == AttributeTypeStrings.Num()) { UE_LOGF(LogPCG, Error, "Invalid attribute type in shader source: '%ls'.", *TokenString); continue; } AttributeFunctionMatch.TypeStr = AttributeTypeStrings[TypeIndex]; AttributeFunctionMatch.FuncStr = TokenString.Mid(DelimiterIndex + 1, Token.Range.Len() - AttributeFunctionMatch.TypeStr.Len() - DelimiterIndex - 1); AttributeFunctionMatch.MatchBeginning = Token.Range.BeginIndex; bLookingForAttributeFunctionMatch = true; if (AttributeFunctionMatch.FuncStr == PCGCustomHLSLKernel::AttributeFunctionSetKeyword || AttributeFunctionMatch.FuncStr == PCGCustomHLSLKernel::AttributeFunctionAtomicAddKeyword) { InOutParsedSource.InitializedOutputPins.Add(AttributeFunctionMatch.PinStr); } } else if (CopyElementKeywords.Contains(TokenString)) { // Format: TargetPin_CopyElementFrom_SourcePin. Find the known middle keyword to split. const FString CopyKeyword = FString(TEXT("_")) + PCGCustomHLSLKernel::CopyElementFunctionKeyword + TEXT("_"); const int32 CopyKeywordIndex = TokenString.Find(CopyKeyword); FString TargetPin = TokenString.Left(CopyKeywordIndex); FString SourcePin = TokenString.RightChop(CopyKeywordIndex + CopyKeyword.Len()); InOutParsedSource.InitializedOutputPins.Add(TargetPin); InOutParsedSource.CopyElementFunctions.Emplace(MoveTemp(SourcePin), MoveTemp(TargetPin)); } else if (InitializeKeywords.Contains(TokenString)) { // Use the last underscore as a delimiter in case the pin name contains underscores. int32 DelimiterIndex = INDEX_NONE; TokenString.FindLastChar(TEXT('_'), DelimiterIndex); FString PinStr = TokenString.Left(DelimiterIndex); InOutParsedSource.InitializedOutputPins.Add(MoveTemp(PinStr)); } else if (PointPropertySetterKeywords.Contains(TokenString)) { // Use the last underscore as a delimiter in case the pin name contains underscores. int32 DelimiterIndex = INDEX_NONE; TokenString.FindLastChar(TEXT('_'), DelimiterIndex); const FString PinStr = TokenString.Left(DelimiterIndex); const FString PropertyStr = TokenString.RightChop(DelimiterIndex + 1); // Map the property keyword to its allocation flag. EPCGPointNativeProperties PropertyFlag = EPCGPointNativeProperties::None; if (PropertyStr == PCGCustomHLSLKernel::SetPositionKeyword || PropertyStr == PCGCustomHLSLKernel::SetRotationKeyword || PropertyStr == PCGCustomHLSLKernel::SetScaleKeyword || PropertyStr == PCGCustomHLSLKernel::SetPointTransformKeyword) { PropertyFlag = EPCGPointNativeProperties::Transform; // Record which specific TRS component was called for fine-grained smart init. // SetPointTransform marks all three. Separate from the coarse Transform bit used for allocation. int32 TRSBits = 0; if (PropertyStr == PCGCustomHLSLKernel::SetPositionKeyword) { TRSBits = PCGCustomHLSLKernel::TRSPositionBit; } else if (PropertyStr == PCGCustomHLSLKernel::SetRotationKeyword) { TRSBits = PCGCustomHLSLKernel::TRSRotationBit; } else if (PropertyStr == PCGCustomHLSLKernel::SetScaleKeyword) { TRSBits = PCGCustomHLSLKernel::TRSScaleBit; } else // SetPointTransform { TRSBits = PCGCustomHLSLKernel::TRSPositionBit | PCGCustomHLSLKernel::TRSRotationBit | PCGCustomHLSLKernel::TRSScaleBit; } PinWrittenTransformSetters.FindOrAdd(FName(PinStr)) |= TRSBits; PropertySetterState.TRSBit = TRSBits; } else if (PropertyStr == PCGCustomHLSLKernel::SetBoundsMinKeyword) { PropertyFlag = EPCGPointNativeProperties::BoundsMin; } else if (PropertyStr == PCGCustomHLSLKernel::SetBoundsMaxKeyword) { PropertyFlag = EPCGPointNativeProperties::BoundsMax; } else if (PropertyStr == PCGCustomHLSLKernel::SetColorKeyword) { PropertyFlag = EPCGPointNativeProperties::Color; } else if (PropertyStr == PCGCustomHLSLKernel::SetDensityKeyword) { PropertyFlag = EPCGPointNativeProperties::Density; } else if (PropertyStr == PCGCustomHLSLKernel::SetSteepnessKeyword) { PropertyFlag = EPCGPointNativeProperties::Steepness; } else if (PropertyStr == PCGCustomHLSLKernel::SetSeedKeyword) { PropertyFlag = EPCGPointNativeProperties::Seed; } else { ensure(false); } // Density always requires full allocation - it encodes the removed-point sentinel value. For all other properties, defer the allocation decision: only allocate if the value // argument is not a constant expression (detected by scanning tokens up to the closing paren). if (PropertyFlag == EPCGPointNativeProperties::Density) { PinToPropertiesWithSetters.FindOrAdd(FName(PinStr)) |= static_cast<int32>(PropertyFlag); } else if (PropertyFlag != EPCGPointNativeProperties::None) { PropertySetterState.PinStr = PinStr; PropertySetterState.PropertyFlag = PropertyFlag; // TRSBit is set above for TRS setters; reset to 0 here so non-TRS setters don't inherit a stale value.
						if (PropertyFlag != EPCGPointNativeProperties::Transform)
						{
							PropertySetterState.TRSBit = 0;
						}
						PropertySetterState.ParenDepth = 0;
						PropertySetterState.ArgCommaCount = 0;
						PropertySetterState.bCollectingValueArg = false;
						PropertySetterState.ValueArgStartTokenIndex = INDEX_NONE;
						bLookingForPropertySetterValueArg = true;
					}

					InOutParsedSource.InitializedOutputPins.Add(PinStr);
				}
			}
			else if (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::Normal)
			{
				if (bLookingForSingleQuoteMatch && TokenString == "\'")
				{
					if (bLookingForAttributeFunctionMatch && AttributeFunctionMatch.EncounteredCommas == AttributeFunctionMatch.RequiredCommas)
					{
						AttributeFunctionMatch.NameStr = SingleQuoteString;
						AddCompletedAttributeFunction(AttributeFunctionMatch);
						bLookingForAttributeFunctionMatch = false;
					}

					SingleQuoteString = "";
					bLookingForSingleQuoteMatch = false;
				}
				else if (bLookingForAttributeFunctionMatch && TokenString == ",")
				{
					++AttributeFunctionMatch.EncounteredCommas;

					if (AttributeFunctionMatch.EncounteredCommas > AttributeFunctionMatch.RequiredCommas)
					{
						AttributeFunctionMatch.Reset();
						bLookingForAttributeFunctionMatch = false;
					}
				}
			}
			else if (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::SingleQuotedString)
			{
				if (!bLookingForSingleQuoteMatch)
				{
					bLookingForSingleQuoteMatch = true;

					// Chop the leading single quote.
					SingleQuoteString = TokenString.RightChop(1);
				}
				else
				{
					SingleQuoteString += TokenString;
				}
			}
		}

		// @todo_pcg: Maybe this should also be parsed instead of regex'd, but it's not as trivial to create tokens to detect the data labels pattern. CollectDataLabels(InOutParsedSource); };
1767 Перебор — for (FPCGCustomHLSLParsedSource& ParsedSource : ParsedSources)
1769   Вызывает ParseHelper(ParsedSource)
```

<a id="sym-563718"></a>

## UPCGCustomHLSLKernel::ParseShaderSource::__anonc650b4240a02

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1378 · function

```
UPCGCustomHLSLKernel::ParseShaderSource::__anonc650b4240a02(FPCGCustomHLSLParsedSource& InOutParsedSource)
```

Лямбда AST · строки 1378–1765

```
1377 Захват лямбды — [&]
1379 Объявляет — TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines;
1380 Вызывает Tokenizer->Process(TokenizedLines, InOutParsedSource.Source)
1381 Вызывает PCGCustomHLSLKernel::ParseTokens(InOutParsedSource.Source, TokenizedLines, InOutParsedSource.Tokens)
1384 Операция — struct FAttributeFunctionMatch { FString PinStr; FString FuncStr; FString TypeStr; FString NameStr; int32 MatchBeginning = INDEX_NONE; int32 EncounteredCommas = 0; const int32 RequiredCommas = 2; void Reset() { PinStr = ""; FuncStr = ""; TypeStr = ""; NameStr = ""; MatchBeginning = INDEX_NONE; EncounteredCommas = 0; } }
1405 Объявляет — FAttributeFunctionMatch AttributeFunctionMatch;
1406 Объявляет — bool bLookingForAttributeFunctionMatch = false;
1408 Объявляет — FString SingleQuoteString = "";
1409 Объявляет — bool bLookingForSingleQuoteMatch = false;
1411 Операция — struct FPropertySetterState { FString PinStr; EPCGPointNativeProperties PropertyFlag = EPCGPointNativeProperties::None; int32 TRSBit = 0; // Fine-grained TRS component bit (TRSPositionBit etc.), or 0 for non-TRS properties. int32 ParenDepth = 0; int32 ArgCommaCount = 0; bool bCollectingValueArg = false; int32 ValueArgStartTokenIndex = INDEX_NONE; }
1421 Объявляет — FPropertySetterState PropertySetterState;
1422 Объявляет — bool bLookingForPropertySetterValueArg = false;
1426 Объявляет — TMap<FName, int32> PinConstantTRSSetters;
1428 Объявляет — auto AddCompletedAttributeFunction = [&KernelAttributeKeys=KernelAttributeKeys, &AttributeFunctions=InOutParsedSource.AttributeFunctions](const FAttributeFunctionMatch& InAttributeFunction) { if (InAttributeFunction.EncounteredCommas != InAttributeFunction.RequiredCommas) { return; } // @todo_pcg: Validate NameStr in [a-zA-Z0-9 -_\/] ? const FString& PinStr = InAttributeFunction.PinStr; const FString& FuncStr = InAttributeFunction.FuncStr; const FString& TypeStr = InAttributeFunction.TypeStr; const FString& NameStr = InAttributeFunction.NameStr; const FString UsageString = PinStr + TEXT("_") + FuncStr + TypeStr; if (PinStr.IsEmpty() || FuncStr.IsEmpty() || TypeStr.IsEmpty() || NameStr.IsEmpty()) { UE_LOGF(LogPCG, Error, "Invalid attribute usage in shader source: '%ls' on attribute name '%ls'.", *UsageString, *NameStr); return; } const UEnum* AttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>(); check(AttributeTypeEnum); const int64 AttributeType = AttributeTypeEnum->GetValueByName(FName(*TypeStr)); if (AttributeType == INDEX_NONE) { UE_LOGF(LogPCG, Error, "Invalid attribute type in shader source: '%ls' on attribute name '%ls'.", *UsageString, *NameStr); return; } // Add the attribute if it hasn't already been referenced. const FPCGKernelAttributeKey Key(FPCGAttributePropertySelector::CreateSelectorFromString(NameStr), static_cast<EPCGKernelAttributeType>(AttributeType)); if (Key.IsValid()) { KernelAttributeKeys.AddUnique(Key); AttributeFunctions.Emplace(PinStr, FuncStr, AttributeType, NameStr, InAttributeFunction.MatchBeginning); } };
1469 Объявляет — const int32 NumTokens = InOutParsedSource.Tokens.Num();
1471 Цикл — for (int32 TokenIndex = 0; TokenIndex < NumTokens; ++TokenIndex)
1473   Объявляет — const FPCGCustomHLSLParsedSource::FToken& Token = InOutParsedSource.Tokens[TokenIndex];
1474   Объявляет — const FString TokenString = InOutParsedSource.Source.Mid(Token.Range.BeginIndex, Token.Range.Len());
1477   Если (bLookingForPropertySetterValueArg)
1479     Если (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::Operator)
1481       Если (TokenString == TEXT("("))
1483         Операция — ++PropertySetterState.ParenDepth
1485       Иначе
1485         Если (TokenString == TEXT(")"))
1487           Если (PropertySetterState.ParenDepth == 1)
1490             Если (PropertySetterState.bCollectingValueArg && PropertySetterState.ValueArgStartTokenIndex != INDEX_NONE)
1492               Объявляет — const int32 ValueTokenCount = TokenIndex - PropertySetterState.ValueArgStartTokenIndex;
1493               Объявляет — TArrayView<const FPCGCustomHLSLParsedSource::FToken> ValueTokens(InOutParsedSource.Tokens.GetData() + PropertySetterState.ValueArgStartTokenIndex, ValueTokenCount);
1494               Объявляет — const bool bIsConstant = PCGCustomHLSLKernel::IsConstantValueExpression(InOutParsedSource.Source, ValueTokens);
1495               Объявляет — const FName PinName(PropertySetterState.PinStr);
1496               Объявляет — const int32 PropertyBit = static_cast<int32>(PropertySetterState.PropertyFlag);
1497               Объявляет — const int32 TRSBit = PropertySetterState.TRSBit;
1499               Если (bIsConstant)
1502                 Если (!(PinToPropertiesWithSetters.FindRef(PinName) & PropertyBit))
1508                   Объявляет — const bool bAlreadySeen = (TRSBit != 0) ? (PinConstantTRSSetters.FindRef(PinName) & TRSBit) != 0 : (PinToPropertiesWithSingleConstantSetters.FindRef(PinName) & PropertyBit) != 0;
1510                   Если (bAlreadySeen)
1514                     Обновляет PinToPropertiesWithSingleConstantSetters.FindOrAdd(PinName) операцией &= с ~PropertyBit
1515                     Обновляет PinToPropertiesWithSetters.FindOrAdd(PinName) операцией |= с PropertyBit
1517                   Иначе
1519                     Обновляет PinToPropertiesWithSingleConstantSetters.FindOrAdd(PinName) операцией |= с PropertyBit
1520                     Если (TRSBit != 0)
1522                       Обновляет PinConstantTRSSetters.FindOrAdd(PinName) операцией |= с TRSBit
1527               Иначе
1529                 Обновляет PinToPropertiesWithSetters.FindOrAdd(PinName) операцией |= с PropertyBit
1531                 Если (int32* ConstantProps = PinToPropertiesWithSingleConstantSetters.Find(PinName))
1533                   Обновляет *ConstantProps операцией &= с ~PropertyBit
1535                 Если (TRSBit != 0)
1537                   Если (int32* TRSSetters = PinConstantTRSSetters.Find(PinName))
1539                     Обновляет *TRSSetters операцией &= с ~TRSBit
1545             Записывает в bLookingForPropertySetterValueArg значение false
1547           Иначе
1549             Операция — --PropertySetterState.ParenDepth
1553     Иначе
1553       Если (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::Normal && TokenString == TEXT(",") && PropertySetterState.ParenDepth == 1)
1555         Операция — ++PropertySetterState.ArgCommaCount
1557         Если (PropertySetterState.ArgCommaCount == 2)
1560           Записывает в PropertySetterState.bCollectingValueArg значение true
1561           Записывает в PropertySetterState.ValueArgStartTokenIndex значение TokenIndex + 1
1571   Если (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::Keyword)
1573     Если (AttributeKeywords.Contains(TokenString))
1575       Вызывает AttributeFunctionMatch.Reset()
1578       Объявляет — int32 DelimiterIndex = INDEX_NONE;
1579       Вызывает TokenString.FindLastChar('_', DelimiterIndex)
1581       Записывает в AttributeFunctionMatch.PinStr значение TokenString.Left(DelimiterIndex)
1583       Объявляет — int32 TypeIndex = 0;
1584       Цикл — for (; TypeIndex < AttributeTypeStrings.Num(); ++TypeIndex)
1586         Если (TokenString.EndsWith(AttributeTypeStrings[TypeIndex]))
1588           Выходит из ближайшего цикла или switch — break;
1592       Если (TypeIndex == AttributeTypeStrings.Num())
1594         Вызывает UE_LOGF(LogPCG, Error, "Invalid attribute type in shader source: '%ls'.", *TokenString)
1595         Переходит к следующей итерации — continue;
1598       Записывает в AttributeFunctionMatch.TypeStr значение AttributeTypeStrings[TypeIndex]
1599       Записывает в AttributeFunctionMatch.FuncStr значение TokenString.Mid(DelimiterIndex + 1, Token.Range.Len() - AttributeFunctionMatch.TypeStr.Len() - DelimiterIndex - 1)
1600       Записывает в AttributeFunctionMatch.MatchBeginning значение Token.Range.BeginIndex
1601       Записывает в bLookingForAttributeFunctionMatch значение true
1603       Если (AttributeFunctionMatch.FuncStr == PCGCustomHLSLKernel::AttributeFunctionSetKeyword || AttributeFunctionMatch.FuncStr == PCGCustomHLSLKernel::AttributeFunctionAtomicAddKeyword)
1605         Вызывает InOutParsedSource.InitializedOutputPins.Add(AttributeFunctionMatch.PinStr)
1608     Иначе
1608       Если (CopyElementKeywords.Contains(TokenString))
1611         Объявляет — const FString CopyKeyword = FString(TEXT("_")) + PCGCustomHLSLKernel::CopyElementFunctionKeyword + TEXT("_");
1612         Объявляет — const int32 CopyKeywordIndex = TokenString.Find(CopyKeyword);
1613         Объявляет — FString TargetPin = TokenString.Left(CopyKeywordIndex);
1614         Объявляет — FString SourcePin = TokenString.RightChop(CopyKeywordIndex + CopyKeyword.Len());
1616         Вызывает InOutParsedSource.InitializedOutputPins.Add(TargetPin)
1617         Вызывает InOutParsedSource.CopyElementFunctions.Emplace(MoveTemp(SourcePin), MoveTemp(TargetPin))
1619       Иначе
1619         Если (InitializeKeywords.Contains(TokenString))
1622           Объявляет — int32 DelimiterIndex = INDEX_NONE;
1623           Вызывает TokenString.FindLastChar(TEXT('_'), DelimiterIndex)
1624           Объявляет — FString PinStr = TokenString.Left(DelimiterIndex);
1626           Вызывает InOutParsedSource.InitializedOutputPins.Add(MoveTemp(PinStr))
1628         Иначе
1628           Если (PointPropertySetterKeywords.Contains(TokenString))
1631             Объявляет — int32 DelimiterIndex = INDEX_NONE;
1632             Вызывает TokenString.FindLastChar(TEXT('_'), DelimiterIndex)
1633             Объявляет — const FString PinStr = TokenString.Left(DelimiterIndex);
1634             Объявляет — const FString PropertyStr = TokenString.RightChop(DelimiterIndex + 1);
1637             Объявляет — EPCGPointNativeProperties PropertyFlag = EPCGPointNativeProperties::None;
1638             Если (PropertyStr == PCGCustomHLSLKernel::SetPositionKeyword || PropertyStr == PCGCustomHLSLKernel::SetRotationKeyword || PropertyStr == PCGCustomHLSLKernel::SetScaleKeyword || PropertyStr == PCGCustomHLSLKernel::SetPointTransformKeyword)
1643               Записывает в PropertyFlag значение EPCGPointNativeProperties::Transform
1647               Объявляет — int32 TRSBits = 0;
1648               Если (PropertyStr == PCGCustomHLSLKernel::SetPositionKeyword)
1650                 Записывает в TRSBits значение PCGCustomHLSLKernel::TRSPositionBit
1652               Иначе
1652                 Если (PropertyStr == PCGCustomHLSLKernel::SetRotationKeyword)
1654                   Записывает в TRSBits значение PCGCustomHLSLKernel::TRSRotationBit
1656                 Иначе
1656                   Если (PropertyStr == PCGCustomHLSLKernel::SetScaleKeyword)
1658                     Записывает в TRSBits значение PCGCustomHLSLKernel::TRSScaleBit
1660                   Иначе
1662                     Записывает в TRSBits значение PCGCustomHLSLKernel::TRSPositionBit | PCGCustomHLSLKernel::TRSRotationBit | PCGCustomHLSLKernel::TRSScaleBit
1665               Обновляет PinWrittenTransformSetters.FindOrAdd(FName(PinStr)) операцией |= с TRSBits
1666               Записывает в PropertySetterState.TRSBit значение TRSBits
1668             Иначе
1668               Если (PropertyStr == PCGCustomHLSLKernel::SetBoundsMinKeyword)
1670                 Записывает в PropertyFlag значение EPCGPointNativeProperties::BoundsMin
1672               Иначе
1672                 Если (PropertyStr == PCGCustomHLSLKernel::SetBoundsMaxKeyword)
1674                   Записывает в PropertyFlag значение EPCGPointNativeProperties::BoundsMax
1676                 Иначе
1676                   Если (PropertyStr == PCGCustomHLSLKernel::SetColorKeyword)
1678                     Записывает в PropertyFlag значение EPCGPointNativeProperties::Color
1680                   Иначе
1680                     Если (PropertyStr == PCGCustomHLSLKernel::SetDensityKeyword)
1682                       Записывает в PropertyFlag значение EPCGPointNativeProperties::Density
1684                     Иначе
1684                       Если (PropertyStr == PCGCustomHLSLKernel::SetSteepnessKeyword)
1686                         Записывает в PropertyFlag значение EPCGPointNativeProperties::Steepness
1688                       Иначе
1688                         Если (PropertyStr == PCGCustomHLSLKernel::SetSeedKeyword)
1690                           Записывает в PropertyFlag значение EPCGPointNativeProperties::Seed
1692                         Иначе
1694                           Вызывает ensure(false)
1699             Если (PropertyFlag == EPCGPointNativeProperties::Density)
1701               Обновляет PinToPropertiesWithSetters.FindOrAdd(FName(PinStr)) операцией |= с static_cast<int32>(PropertyFlag)
1703             Иначе
1703               Если (PropertyFlag != EPCGPointNativeProperties::None)
1705                 Записывает в PropertySetterState.PinStr значение PinStr
1706                 Записывает в PropertySetterState.PropertyFlag значение PropertyFlag
1708                 Если (PropertyFlag != EPCGPointNativeProperties::Transform)
1710                   Записывает в PropertySetterState.TRSBit значение 0
1712                 Записывает в PropertySetterState.ParenDepth значение 0
1713                 Записывает в PropertySetterState.ArgCommaCount значение 0
1714                 Записывает в PropertySetterState.bCollectingValueArg значение false
1715                 Записывает в PropertySetterState.ValueArgStartTokenIndex значение INDEX_NONE
1716                 Записывает в bLookingForPropertySetterValueArg значение true
1719             Вызывает InOutParsedSource.InitializedOutputPins.Add(PinStr)
1722   Иначе
1722     Если (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::Normal)
1724       Если (bLookingForSingleQuoteMatch && TokenString == "\'")
1726         Если (bLookingForAttributeFunctionMatch && AttributeFunctionMatch.EncounteredCommas == AttributeFunctionMatch.RequiredCommas)
1728           Записывает в AttributeFunctionMatch.NameStr значение SingleQuoteString
1729           Вызывает AddCompletedAttributeFunction(AttributeFunctionMatch)
1730           Записывает в bLookingForAttributeFunctionMatch значение false
1733         Записывает в SingleQuoteString значение ""
1734         Записывает в bLookingForSingleQuoteMatch значение false
1736       Иначе
1736         Если (bLookingForAttributeFunctionMatch && TokenString == ",")
1738           Операция — ++AttributeFunctionMatch.EncounteredCommas
1740           Если (AttributeFunctionMatch.EncounteredCommas > AttributeFunctionMatch.RequiredCommas)
1742             Вызывает AttributeFunctionMatch.Reset()
1743             Записывает в bLookingForAttributeFunctionMatch значение false
1747     Иначе
1747       Если (Token.Type == FPCGCustomHLSLParsedSource::ETokenType::SingleQuotedString)
1749         Если (!bLookingForSingleQuoteMatch)
1751           Записывает в bLookingForSingleQuoteMatch значение true
1754           Записывает в SingleQuoteString значение TokenString.RightChop(1)
1756         Иначе
1758           Обновляет SingleQuoteString операцией += с TokenString
1764 Вызывает CollectDataLabels(InOutParsedSource)
```

<a id="sym-563719"></a>

## UPCGCustomHLSLKernel::ParseShaderSource::__anonc650b4240a02::FAttributeFunctionMatch::Reset

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1394 · function

```
void UPCGCustomHLSLKernel::ParseShaderSource::__anonc650b4240a02::FAttributeFunctionMatch::Reset()
```

AST · строки 1394–1402

```
1396 Записывает в PinStr значение ""
1397 Записывает в FuncStr значение ""
1398 Записывает в TypeStr значение ""
1399 Записывает в NameStr значение ""
1400 Записывает в MatchBeginning значение INDEX_NONE
1401 Записывает в EncounteredCommas значение 0
```

<a id="sym-563720"></a>

## UPCGCustomHLSLKernel::ParseShaderSource::__anonc650b4240a02::__anonc650b4240b02

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1429 · function

```
UPCGCustomHLSLKernel::ParseShaderSource::__anonc650b4240a02::__anonc650b4240b02(const FAttributeFunctionMatch& InAttributeFunction)
```

Лямбда AST · строки 1429–1467

```
1428 Захват лямбды — [&KernelAttributeKeys=KernelAttributeKeys, &AttributeFunctions=InOutParsedSource.AttributeFunctions]
1430 Если (InAttributeFunction.EncounteredCommas != InAttributeFunction.RequiredCommas)
1432   Завершает вызов без значения
1436 Объявляет — const FString& PinStr = InAttributeFunction.PinStr;
1437 Объявляет — const FString& FuncStr = InAttributeFunction.FuncStr;
1438 Объявляет — const FString& TypeStr = InAttributeFunction.TypeStr;
1439 Объявляет — const FString& NameStr = InAttributeFunction.NameStr;
1440 Объявляет — const FString UsageString = PinStr + TEXT("_") + FuncStr + TypeStr;
1442 Если (PinStr.IsEmpty() || FuncStr.IsEmpty() || TypeStr.IsEmpty() || NameStr.IsEmpty())
1444   Вызывает UE_LOGF(LogPCG, Error, "Invalid attribute usage in shader source: '%ls' on attribute name '%ls'.", *UsageString, *NameStr)
1445   Завершает вызов без значения
1448 Объявляет — const UEnum* AttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>();
1449 Вызывает check(AttributeTypeEnum)
1451 Объявляет — const int64 AttributeType = AttributeTypeEnum->GetValueByName(FName(*TypeStr));
1453 Если (AttributeType == INDEX_NONE)
1455   Вызывает UE_LOGF(LogPCG, Error, "Invalid attribute type in shader source: '%ls' on attribute name '%ls'.", *UsageString, *NameStr)
1456   Завершает вызов без значения
1460 Объявляет — const FPCGKernelAttributeKey Key(FPCGAttributePropertySelector::CreateSelectorFromString(NameStr), static_cast<EPCGKernelAttributeType>(AttributeType));
1462 Если (Key.IsValid())
1464   Вызывает KernelAttributeKeys.AddUnique(Key)
1465   Вызывает AttributeFunctions.Emplace(PinStr, FuncStr, AttributeType, NameStr, InAttributeFunction.MatchBeginning)
```

<a id="sym-563721"></a>

## UPCGCustomHLSLKernel::CreateParsedSources

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1773 · function

```
void UPCGCustomHLSLKernel::CreateParsedSources()
```

AST · строки 1773–1822

```
1775 Объявляет — TArray<TObjectPtr<UComputeSource>> AdditionalSources;
1776 Объявляет — TSet<TObjectPtr<UComputeSource>> VisitedAdditionalSources;
1778 Объявляет — auto TraverseAdditionalSources = [&AdditionalSources, &VisitedAdditionalSources](TObjectPtr<UComputeSource> AdditionalSource, auto&& RecursiveCall) { if (!AdditionalSource || VisitedAdditionalSources.Contains(AdditionalSource)) { return; } VisitedAdditionalSources.Add(AdditionalSource); // We do a postfix traversal of the nested additional sources because we need them to be pasted higher in the resulting HLSL, since presumably a source depends on its additional sources. for (TObjectPtr<UComputeSource> NestedSource : AdditionalSource->AdditionalSources) { RecursiveCall(NestedSource, RecursiveCall); } AdditionalSources.Add(AdditionalSource); };
1796 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1797 Объявляет — TArray<TObjectPtr<UComputeSource>> AdditionalSourcesToProcess = CustomHLSLSettings->AdditionalSources;
1799 Если (TObjectPtr<UComputeSource> KernelSourceOverride = CustomHLSLSettings->KernelSourceOverride)
1801   Вызывает ParsedSources.Emplace(KernelSourceOverride->GetSource())
1802   Вызывает VisitedAdditionalSources.Add(KernelSourceOverride)
1803   Вызывает AdditionalSourcesToProcess.Append(KernelSourceOverride->AdditionalSources)
1805 Иначе
1807   Вызывает ParsedSources.Emplace(CustomHLSLSettings->ShaderSource)
1808   Вызывает ParsedSources.Emplace(CustomHLSLSettings->ShaderFunctions)
1811 Перебор — for (TObjectPtr<UComputeSource> RootAdditionalSource : AdditionalSourcesToProcess)
1813   Вызывает TraverseAdditionalSources(RootAdditionalSource, TraverseAdditionalSources)
1817 Перебор — for (TObjectPtr<UComputeSource> AdditionalSource : AdditionalSources)
1819   Вызывает check(AdditionalSource)
1820   Вызывает ParsedSources.Emplace(AdditionalSource->GetSource())
```

<a id="sym-563722"></a>

## UPCGCustomHLSLKernel::CreateParsedSources::__anonc650b4240c02

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1779 · function

```
UPCGCustomHLSLKernel::CreateParsedSources::__anonc650b4240c02(TObjectPtr<UComputeSource> AdditionalSource, auto&& RecursiveCall)
```

Лямбда AST · строки 1779–1794

```
1778 Захват лямбды — [&AdditionalSources, &VisitedAdditionalSources]
1780 Если (!AdditionalSource || VisitedAdditionalSources.Contains(AdditionalSource))
1782   Завершает вызов без значения
1785 Вызывает VisitedAdditionalSources.Add(AdditionalSource)
1788 Перебор — for (TObjectPtr<UComputeSource> NestedSource : AdditionalSource->AdditionalSources)
1790   Вызывает RecursiveCall(NestedSource, RecursiveCall)
1793 Вызывает AdditionalSources.Add(AdditionalSource)
```

<a id="sym-563723"></a>

## UPCGCustomHLSLKernel::CollectDataLabels

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1824 · function

```
void UPCGCustomHLSLKernel::CollectDataLabels(const FPCGCustomHLSLParsedSource & InParsedSource)
```

AST · строки 1824–1854

```
1826 Объявляет — auto CollectDataLabelsForPin = [&InParsedSource=InParsedSource, &PinDataLabels=PinDataLabels](FName InPinLabel) { FPCGDataLabels& DataLabels = PinDataLabels.PinToDataLabels.FindOrAdd(InPinLabel); // Matches against {PinName}_AnyFunction('{DataLabel}'... const FString Pattern = FString::Format(TEXT("{0}_.*?[\\s]*?\\([\\s]*?'([a-zA-Z0-9_].*?)'"), { InPinLabel.ToString() }); // First capture: Data label (supports a - z, A - Z, 0 - 9, and underscores). constexpr int LabelCaptureGroup = 1; FRegexMatcher ModuleMatcher(FRegexPattern(Pattern), InParsedSource.Source); while (ModuleMatcher.FindNext()) { DataLabels.Labels.AddUnique(ModuleMatcher.GetCaptureGroup(LabelCaptureGroup)); } };
1843 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1845 Перебор — for (const FPCGPinProperties& PinProps : CustomHLSLSettings->InputPins)
1847   Вызывает CollectDataLabelsForPin(PinProps.Label)
1850 Перебор — for (const FPCGPinProperties& PinProps : CustomHLSLSettings->OutputPins)
1852   Вызывает CollectDataLabelsForPin(PinProps.Label)
```

<a id="sym-563724"></a>

## UPCGCustomHLSLKernel::CollectDataLabels::__anonc650b4240d02

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1827 · function

```
UPCGCustomHLSLKernel::CollectDataLabels::__anonc650b4240d02(FName InPinLabel)
```

Лямбда AST · строки 1827–1841

```
1826 Захват лямбды — [&InParsedSource=InParsedSource, &PinDataLabels=PinDataLabels]
1828 Объявляет — FPCGDataLabels& DataLabels = PinDataLabels.PinToDataLabels.FindOrAdd(InPinLabel);
1831 Объявляет — const FString Pattern = FString::Format(TEXT("{0}_.*?[\\s]*?\\([\\s]*?'([a-zA-Z0-9_].*?)'"), { InPinLabel.ToString() });
1834 Объявляет — constexpr int LabelCaptureGroup = 1;
1836 Объявляет — FRegexMatcher ModuleMatcher(FRegexPattern(Pattern), InParsedSource.Source);
1837 Цикл с условием — while (ModuleMatcher.FindNext())
1839   Вызывает DataLabels.Labels.AddUnique(ModuleMatcher.GetCaptureGroup(LabelCaptureGroup))
```

<a id="sym-563725"></a>

## UPCGCustomHLSLKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1856 · function

```
bool UPCGCustomHLSLKernel::PerformStaticValidation()
```

AST · строки 1856–2225

```
1858 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCustomHLSLKernel::PerformStaticValidation)
1860 Если (!Super::PerformStaticValidation())
1862   Возвращает false
1865 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
1867 Если (CustomHLSLSettings->OutputPins.IsEmpty())
1869   Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
1870     Вызывает AddStaticLogEntry(LOCTEXT("NoOutputs", "Custom HLSL nodes must have at least one output."), EPCGKernelLogVerbosity::Error)
1872   Возвращает false
1875 Объявляет — auto CheckPinLabel = [this, Settings=CustomHLSLSettings](FName PinLabel) { if (PinLabel == NAME_None) { #if PCG_KERNEL_LOGGING_ENABLED AddStaticLogEntry(LOCTEXT("InvalidPinLabelNone", "Pin label 'None' is not a valid pin label."), EPCGKernelLogVerbosity::Error); #endif return false; } bool bFoundPinLabel = false; auto IsAlreadyFound = [this, Settings, PinLabel, &bFoundPinLabel](const FPCGPinProperties PinProps) { if (PinProps.Label == PinLabel) { if (bFoundPinLabel) { #if PCG_KERNEL_LOGGING_ENABLED AddStaticLogEntry(FText::Format(LOCTEXT("DuplicatedPinLabels", "Duplicate pin label '{0}', all labels must be unique."), FText::FromName(PinLabel)), EPCGKernelLogVerbosity::Error); #endif return true; } bFoundPinLabel = true; } return false; }; for (const FPCGPinProperties& PinProps : Settings->InputPins) { if (IsAlreadyFound(PinProps)) { return false; } } for (const FPCGPinProperties& PinProps : Settings->OutputPins) { if (IsAlreadyFound(PinProps)) { return false; } } return true; };
1925 Объявляет — bool bIsFirstInputPin = true;
1926 Перебор — for (const FPCGPinProperties& Properties : CustomHLSLSettings->InputPins)
1928   Если (!CheckPinLabel(Properties.Label))
1930     Возвращает false
1933   Если (bIsFirstInputPin && CustomHLSLSettings->KernelType == EPCGKernelType::PointProcessor)
1935     Если (Properties.AllowedTypes != EPCGDataType::Point)
1937       Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
1938         Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidNonPointPrimaryInput", "'Point Processor' nodes require primary input pin to be of type 'Point', but found '{0}'."), FText::FromString(PCGCustomHLSLKernel::GetDataTypeString(Properties.AllowedTypes))), EPCGKernelLogVerbosity::Error)
1943       Возвращает false
1946   Иначе
1946     Если (bIsFirstInputPin && (CustomHLSLSettings->KernelType == EPCGKernelType::TextureProcessor || CustomHLSLSettings->KernelType == EPCGKernelType::TextureArrayProcessor))
1948       Если (!Properties.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DBase::AsId()))
1950         Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
1951           Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidNonTexturePrimaryInput", "Texture processor nodes require primary input pin to be a 2D texture type, but found '{0}'."), FText::FromString(PCGCustomHLSLKernel::GetDataTypeString(Properties.AllowedTypes))), EPCGKernelLogVerbosity::Error)
1956         Возвращает false
1959     Иначе
1959       Если (bIsFirstInputPin && CustomHLSLSettings->KernelType == EPCGKernelType::AttributeSetProcessor)
1961         Если (!(Properties.AllowedTypes & EPCGDataType::Param))
1963           Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
1964             Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidNonAttributeSetPrimaryInput", "'Attribute Set Processor' nodes require primary input pin to be of type 'Attribute Set', but found '{0}'."), FText::FromString(PCGCustomHLSLKernel::GetDataTypeString(Properties.AllowedTypes))), EPCGKernelLogVerbosity::Error)
1969           Возвращает false
1973   Если (!PCGComputeHelpers::IsTypeAllowedAsInput(Properties.AllowedTypes))
1975     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
1976       Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidInputType", "Unsupported input type '{0}', found on pin '{1}'."), FText::FromString(PCGCustomHLSLKernel::GetDataTypeString(Properties.AllowedTypes)), FText::FromName(Properties.Label)), EPCGKernelLogVerbosity::Error)
1982     Возвращает false
1985   Записывает в bIsFirstInputPin значение false
1989 Объявляет — bool bIsFirstOutputPin = true;
1990 Перебор — for (const FPCGPinPropertiesGPU& Properties : CustomHLSLSettings->OutputPins)
1992   Если (!CheckPinLabel(Properties.Label))
1994     Возвращает false
1997   Объявляет — const bool bPinIsDefinedByKernel = bIsFirstOutputPin && CustomHLSLSettings->KernelType != EPCGKernelType::Custom;
1999   Если (bIsFirstOutputPin && CustomHLSLSettings->IsPointKernel())
2001     Если (Properties.AllowedTypes != EPCGDataType::Point)
2003       Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2004         Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidNonPointPrimaryOutput", "'Point Processor' and 'Point Generator' nodes require primary output pin to be of type 'Point', but found '{0}'."), FText::FromString(PCGCustomHLSLKernel::GetDataTypeString(Properties.AllowedTypes))), EPCGKernelLogVerbosity::Error)
2009       Возвращает false
2012   Иначе
2012     Если (bIsFirstOutputPin && CustomHLSLSettings->IsTextureKernel())
2014       Если (!Properties.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DBase::AsId()))
2016         Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2017           Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidNonTexturePrimaryOutput", "Texture kernel nodes require primary output pin to be a 2D texture type, but found '{0}'."), FText::FromString(PCGCustomHLSLKernel::GetDataTypeString(Properties.AllowedTypes))), EPCGKernelLogVerbosity::Error)
2022         Возвращает false
2025     Иначе
2025       Если (bIsFirstOutputPin && CustomHLSLSettings->IsAttributeSetKernel())
2027         Если (!(Properties.AllowedTypes & EPCGDataType::Param))
2029           Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2030             Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidNonAttributeSetPrimaryOutput", "'Attribute Set Processor' and 'Attribute Set Generator' nodes require primary output pin to be of type 'Attribute Set', but found '{0}'."), FText::FromString(PCGCustomHLSLKernel::GetDataTypeString(Properties.AllowedTypes))), EPCGKernelLogVerbosity::Error)
2035           Возвращает false
2039   Если (!PCGComputeHelpers::IsTypeAllowedAsOutput(Properties.AllowedTypes))
2041     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2042       Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidOutputType", "Unsupported output type '{0}', found on pin '{1}'."), FText::FromString(PCGCustomHLSLKernel::GetDataTypeString(Properties.AllowedTypes)), FText::FromName(Properties.Label)), EPCGKernelLogVerbosity::Error)
2048     Возвращает false
2051   Если (!bPinIsDefinedByKernel)
2053     Объявляет — const FPCGPinPropertiesGPUStruct& Props = Properties.PropertiesGPU;
2055     Если (Props.InitializationMode == EPCGPinInitMode::FromInputPins)
2057       Если (Props.PinsToInititalizeFrom.IsEmpty())
2059         Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2060           Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InitFromEmptyPins", "Output pin '{0}' tried to initialize from input pins, but no pins were specified."), FText::FromName(Properties.Label)), EPCGKernelLogVerbosity::Error)
2065         Возвращает false
2068       Перебор — for (const FName InitPinName : Props.PinsToInititalizeFrom)
2070         Объявляет — const FPCGPinProperties* InitPinProps = CustomHLSLSettings->InputPins.FindByPredicate([InitPinName](const FPCGPinProperties& InPinProps) { return InPinProps.Label == InitPinName; });
2075         Если (InitPinProps)
2077           Если (!PCGComputeHelpers::IsTypeAllowedAsOutput(InitPinProps->AllowedTypes))
2079             Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2080               Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InitFromInvalidPinType", "Output pin '{0}' tried to initialize from input pin '{1}', but pin '{1}' has an invalid type."), FText::FromName(Properties.Label), FText::FromName(InitPinName)), EPCGKernelLogVerbosity::Error)
2086             Возвращает false
2089         Иначе
2091           Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2092             Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InitFromNonExistentPin", "Output pin '{0}' tried to initialize from non-existent input pin '{1}'."), FText::FromName(Properties.Label), FText::FromName(InitPinName)), EPCGKernelLogVerbosity::Error)
2098           Возвращает false
2105     Объявляет — const bool bUsingFixedDataCount = Props.InitializationMode == EPCGPinInitMode::Custom || Props.DataCountMode == EPCGDataCountMode::Fixed;
2107     Если (bUsingFixedDataCount)
2109       Если (Props.DataCount < 1)
2111         Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2112           Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidDataCount", "Invalid fixed data count {0} on output pin '{1}'. Must be greater than 0."), FText::AsNumber(Props.DataCount), FText::FromName(Properties.Label)), EPCGKernelLogVerbosity::Error)
2118         Возвращает false
2122     Объявляет — const bool bUsingFixedElemCount = Props.InitializationMode == EPCGPinInitMode::Custom || Props.ElementCountMode == EPCGElementCountMode::Fixed;
2124     Если (bUsingFixedElemCount)
2126       Если (Props.ElementCount < 1)
2128         Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2129           Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidElementCount", "Invalid fixed num elements {0} on output pin '{1}'. Must be greater than 0."), FText::AsNumber(Props.ElementCount), FText::FromName(Properties.Label)), EPCGKernelLogVerbosity::Error)
2135         Возвращает false
2138       Если (Props.NumElements2D.GetMin() < 1)
2140         Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2141           Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidElementCount2D", "Invalid fixed num elements ({0}, {1}) on output pin '{2}'. Must be greater than 0."), FText::AsNumber(Props.NumElements2D.X), FText::AsNumber(Props.NumElements2D.Y), FText::FromName(Properties.Label)), EPCGKernelLogVerbosity::Error)
2148         Возвращает false
2152     Если (Props.ElementCountMultiplier < 1)
2154       Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2155         Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidElementCountMultiplier", "Invalid element count multiplier {0} on output pin '{1}'. Must be greater than 0."), FText::AsNumber(Props.ElementCountMultiplier), FText::FromName(Properties.Label)), EPCGKernelLogVerbosity::Error)
2161       Возвращает false
2165   Записывает в bIsFirstOutputPin значение false
2168 Если (CustomHLSLSettings->KernelType == EPCGKernelType::Custom && CustomHLSLSettings->DispatchThreadCount == EPCGDispatchThreadCount::FromProductOfInputPins)
2170   Если (CustomHLSLSettings->ThreadCountInputPinLabels.IsEmpty())
2172     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2173       Вызывает AddStaticLogEntry(LOCTEXT("MissingThreadCountPins", "Dispatch thread count is based on input pins but no labels have been set in Input Pins array."), EPCGKernelLogVerbosity::Error)
2175     Возвращает false
2178   Перебор — for (const FName& Label : CustomHLSLSettings->ThreadCountInputPinLabels)
2180     Если (!CustomHLSLSettings->InputPins.FindByPredicate([Label](const FPCGPinProperties& InProps) { return InProps.Label == Label; }))
2182       Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2183         Вызывает AddStaticLogEntry(FText::Format(LOCTEXT("MissingThreadCountPin", "Invalid pin specified in Input Pins array: '{0}'."), FText::FromName(Label)), EPCGKernelLogVerbosity::Error)
2185       Возвращает false
2190 Если (IsThreadCountMultiplierInUse())
2192   Если (CustomHLSLSettings->ThreadCountMultiplier < 1)
2194     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2195       Вызывает AddStaticLogEntry(FText::Format(LOCTEXT("InvalidThreadCountMultiplier", "Thread Count Multiplier has invalid value ({0}). Must be greater than 0."), CustomHLSLSettings->ThreadCountMultiplier), EPCGKernelLogVerbosity::Error)
2197     Возвращает false
2201 Перебор — for (const FPCGKernelAttributeKey& AttributeKey : KernelAttributeKeys)
2203   Если (AttributeKey.GetType() == EPCGKernelAttributeType::Invalid)
2205     Объявляет — const UEnum* AttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>();
2206     Вызывает check(AttributeTypeEnum)
2208     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2209       Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("InvalidAttributeTypeNone", "Attribute '{0}' has invalid GPU attribute type '{1}', check the 'Attributes to Create' array on your pins."), FText::FromName(AttributeKey.GetIdentifier().Name), FText::FromString(AttributeTypeEnum->GetNameStringByValue(static_cast<int64>(AttributeKey.GetType())))), EPCGKernelLogVerbosity::Error)
2215     Возвращает false
2219 Если (!ValidateShaderSource())
2221   Возвращает false
2224 Возвращает true
```

<a id="sym-563726"></a>

## UPCGCustomHLSLKernel::PerformStaticValidation::__anonc650b4240e02

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1876 · function

```
UPCGCustomHLSLKernel::PerformStaticValidation::__anonc650b4240e02(FName PinLabel)
```

Лямбда AST · строки 1876–1922

```
1875 Захват лямбды — [this, Settings=CustomHLSLSettings]
1877 Если (PinLabel == NAME_None)
1879   Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
1880     Вызывает AddStaticLogEntry(LOCTEXT("InvalidPinLabelNone", "Pin label 'None' is not a valid pin label."), EPCGKernelLogVerbosity::Error)
1882   Возвращает false
1885 Объявляет — bool bFoundPinLabel = false;
1887 Объявляет — auto IsAlreadyFound = [this, Settings, PinLabel, &bFoundPinLabel](const FPCGPinProperties PinProps) { if (PinProps.Label == PinLabel) { if (bFoundPinLabel) { #if PCG_KERNEL_LOGGING_ENABLED AddStaticLogEntry(FText::Format(LOCTEXT("DuplicatedPinLabels", "Duplicate pin label '{0}', all labels must be unique."), FText::FromName(PinLabel)), EPCGKernelLogVerbosity::Error); #endif return true; } bFoundPinLabel = true; } return false; };
1905 Перебор — for (const FPCGPinProperties& PinProps : Settings->InputPins)
1907   Если (IsAlreadyFound(PinProps))
1909     Возвращает false
1913 Перебор — for (const FPCGPinProperties& PinProps : Settings->OutputPins)
1915   Если (IsAlreadyFound(PinProps))
1917     Возвращает false
1921 Возвращает true
```

<a id="sym-563727"></a>

## UPCGCustomHLSLKernel::PerformStaticValidation::__anonc650b4240e02::__anonc650b4240f02

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 1888 · function

```
UPCGCustomHLSLKernel::PerformStaticValidation::__anonc650b4240e02::__anonc650b4240f02(const FPCGPinProperties PinProps)
```

Лямбда AST · строки 1888–1903

```
1887 Захват лямбды — [this, Settings, PinLabel, &bFoundPinLabel]
1889 Если (PinProps.Label == PinLabel)
1891   Если (bFoundPinLabel)
1893     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
1894       Вызывает AddStaticLogEntry(FText::Format(LOCTEXT("DuplicatedPinLabels", "Duplicate pin label '{0}', all labels must be unique."), FText::FromName(PinLabel)), EPCGKernelLogVerbosity::Error)
1896     Возвращает true
1899   Записывает в bFoundPinLabel значение true
1902 Возвращает false
```

<a id="sym-563728"></a>

## UPCGCustomHLSLKernel::PerformStaticValidation::__anonc650b4241002

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2071 · function

```
UPCGCustomHLSLKernel::PerformStaticValidation::__anonc650b4241002(const FPCGPinProperties& InPinProps)
```

Лямбда AST · строки 2071–2073

```
2070 Захват лямбды — [InitPinName]
2072 Возвращает InPinProps.Label == InitPinName
```

<a id="sym-563729"></a>

## UPCGCustomHLSLKernel::PerformStaticValidation::__anonc650b4241102

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2180 · function

```
UPCGCustomHLSLKernel::PerformStaticValidation::__anonc650b4241102(const FPCGPinProperties& InProps)
```

Лямбда AST · строки 2180–2180

```
2180 Захват лямбды — [Label]
2180 Возвращает InProps.Label == Label
```

<a id="sym-563730"></a>

## UPCGCustomHLSLKernel::ValidateShaderSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2227 · function

```
bool UPCGCustomHLSLKernel::ValidateShaderSource()
```

AST · строки 2227–2239

```
2229 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
2231 Если (!CustomHLSLSettings->bMuteUnwrittenPinDataErrors && !AreAllOutputPinsWritten())
2233   Возвращает false
2238 Возвращает true
```

<a id="sym-563731"></a>

## UPCGCustomHLSLKernel::ProcessShaderSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2241 · function

```
FString UPCGCustomHLSLKernel::ProcessShaderSource(FPCGGPUCompilationContext & InOutContext,const FPCGCustomHLSLParsedSource & InParsedSource) const
```

AST · строки 2241–2339

```
2243 Объявляет — FString OutShaderSource = InParsedSource.Source;
2245 Объявляет — const FPCGKernelAttributeTable* StaticAttributeTable = InOutContext.GetStaticAttributeTable();
2247 Если (!ensure(StaticAttributeTable))
2249   Возвращает OutShaderSource
2254 Операция — using FReplacement = TTuple</*ReplacementString=*/FString, /*ReplaceStartIndex=*/int32, /*ReplaceEndIndex=*/int32>;
2255 Объявляет — TArray<FReplacement> Replacements;
2257 Объявляет — const UEnum* AttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>();
2258 Вызывает check(AttributeTypeEnum)
2263 Перебор — for (const FPCGParsedAttributeFunction& ParsedFunction : InParsedSource.AttributeFunctions)
2265   Объявляет — const int64 AttrType = ParsedFunction.AttributeType;
2267   Если (!ensure(AttrType != INDEX_NONE))
2269     Выходит из ближайшего цикла или switch — break;
2272   Объявляет — const FPCGKernelAttributeKey AttributeKey(FPCGAttributePropertySelector::CreateSelectorFromString(*ParsedFunction.AttributeName), static_cast<EPCGKernelAttributeType>(AttrType));
2273   Объявляет — const FString SourceDefinition = FString::Format(TEXT("'{0}'"), { ParsedFunction.AttributeName });
2275   Объявляет — const int32 AttributeIndex = StaticAttributeTable->GetAttributeId(AttributeKey);
2276   Объявляет — const int32 ReplaceStartIndex = OutShaderSource.Find(SourceDefinition, ESearchCase::CaseSensitive, ESearchDir::FromStart, ParsedFunction.MatchBeginning);
2277   Объявляет — const int32 ReplaceEndIndex = ReplaceStartIndex + SourceDefinition.Len();
2279   Вызывает Replacements.Emplace(FString::FromInt(AttributeIndex), ReplaceStartIndex, ReplaceEndIndex)
2283 Перебор — for (const TPair<FName, FPCGDataLabels>& Pair : PinDataLabels.PinToDataLabels)
2285   Объявляет — const FName PinLabel = Pair.Key;
2286   Объявляет — const TArray<FString>& DataLabels = Pair.Value.Labels;
2288   Цикл — for (int DataId = 0; DataId < DataLabels.Num(); ++DataId)
2290     Объявляет — const FString& DataLabel = DataLabels[DataId];
2291     Объявляет — const FString ReplacementStr = FString::Format(TEXT("{0}_GetDataIndexFromIdInternal(/*DataId=*/{1}u)"), { PCGComputeHelpers::GetDataLabelResolverName(PinLabel), FString::FromInt(DataId) });
2299     Объявляет — const FString Pattern = FString::Format(TEXT("{0}_.*?[\\s]*?\\([\\s]*?('{1}')"), { PinLabel.ToString(), DataLabel });
2300     Объявляет — FRegexMatcher ModuleMatcher(FRegexPattern(Pattern), OutShaderSource);
2302     Цикл с условием — while (ModuleMatcher.FindNext())
2304       Объявляет — const int32 DataLabelCharIndexStart = ModuleMatcher.GetCaptureGroupBeginning(1);
2305       Объявляет — const int32 DataLabelCharIndexEnd = ModuleMatcher.GetCaptureGroupEnding(1);
2307       Вызывает Replacements.Emplace(ReplacementStr, DataLabelCharIndexStart, DataLabelCharIndexEnd)
2314 Вызывает Algo::Sort(Replacements, [](const FReplacement& A, const FReplacement& B) { return A.Get<1>() < B.Get<1>(); })
2316 Цикл — for (int I = Replacements.Num() - 1; I >= 0; --I)
2318   Объявляет — const FString& ReplacementString = Replacements[I].Get<0>();
2319   Объявляет — const int32 ReplaceStartIndex = Replacements[I].Get<1>();
2320   Объявляет — const int32 ReplaceEndIndex = Replacements[I].Get<2>();
2322   Записывает в OutShaderSource значение OutShaderSource.Left(ReplaceStartIndex) + ReplacementString + OutShaderSource.RightChop(ReplaceEndIndex)
2326 Вызывает OutShaderSource.ReplaceInline(TEXT("\r"), TEXT(""))
2330 Перебор — for (const FPCGParsedCopyElementFunction& ParsedFunction : InParsedSource.CopyElementFunctions)
2332   Вызывает OutShaderSource.ReplaceInline( *FString::Format(TEXT("{2}_{0}_{1}("), { PCGCustomHLSLKernel::CopyElementFunctionKeyword, ParsedFunction.SourcePin, ParsedFunction.TargetPin }), *FString::Format(TEXT("PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT({1}, {0}, "), { ParsedFunction.SourcePin, ParsedFunction.TargetPin }) )
2338 Возвращает OutShaderSource
```

<a id="sym-563732"></a>

## UPCGCustomHLSLKernel::ProcessShaderSource::__anonc650b4241202

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2314 · function

```
UPCGCustomHLSLKernel::ProcessShaderSource::__anonc650b4241202(const FReplacement& A, const FReplacement& B)
```

Лямбда AST · строки 2314–2314

```
2314 Захват лямбды — []
2314 Возвращает A.Get<1>() < B.Get<1>()
```

<a id="sym-563733"></a>

## UPCGCustomHLSLKernel::ProcessAdditionalShaderSources

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2341 · function

```
FString UPCGCustomHLSLKernel::ProcessAdditionalShaderSources(FPCGGPUCompilationContext & InOutContext) const
```

AST · строки 2341–2353

```
2344 Объявляет — FString OutShaderSource;
2347 Цикл — for (int SourceIndex = 1; SourceIndex < ParsedSources.Num(); ++SourceIndex)
2349   Обновляет OutShaderSource операцией += с ProcessShaderSource(InOutContext, ParsedSources[SourceIndex]) + "\n\n"
2352 Возвращает OutShaderSource
```

<a id="sym-563734"></a>

## UPCGCustomHLSLKernel::AreAllOutputPinsWritten

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2355 · function

```
bool UPCGCustomHLSLKernel::AreAllOutputPinsWritten()
```

AST · строки 2355–2402

```
2357 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCustomHLSLKernel::AreAllOutputPinsWritten)
2359 Объявляет — auto IsPinInitializedBySource = [](const FPCGCustomHLSLParsedSource& InParsedSource, const FString& PinStr) { return InParsedSource.InitializedOutputPins.Contains(PinStr); };
2364 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
2367 Объявляет — const bool bSkipFirstPin = CustomHLSLSettings->IsProcessorKernel() || CustomHLSLSettings->IsGeneratorKernel();
2369 Цикл — for (int32 I = 0; I < CustomHLSLSettings->OutputPins.Num(); ++I)
2371   Если (I == 0 && bSkipFirstPin)
2373     Переходит к следующей итерации — continue;
2376   Объявляет — const FPCGPinPropertiesGPU& PinProps = CustomHLSLSettings->OutputPins[I];
2377   Объявляет — const FString PinStr = PinProps.Label.ToString();
2378   Объявляет — bool bInitializedByAnySource = false;
2380   Перебор — for (const FPCGCustomHLSLParsedSource& ParsedSource : ParsedSources)
2382     Если (IsPinInitializedBySource(ParsedSource, PinStr))
2384       Записывает в bInitializedByAnySource значение true
2385       Выходит из ближайшего цикла или switch — break;
2389   Если (!bInitializedByAnySource)
2391     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2392       Вызывает AddStaticLogEntry(FText::Format( LOCTEXT("PinMayNotBeWritten", "Data on pin '{0}' may be uninitialized. Add code to write to this data, or mute this error in the node settings."), { FText::FromString(PinStr) }), EPCGKernelLogVerbosity::Error)
2397     Возвращает false
2401 Возвращает true
```

<a id="sym-563735"></a>

## UPCGCustomHLSLKernel::AreAllOutputPinsWritten::__anonc650b4241302

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2360 · function

```
UPCGCustomHLSLKernel::AreAllOutputPinsWritten::__anonc650b4241302(const FPCGCustomHLSLParsedSource& InParsedSource, const FString& PinStr)
```

Лямбда AST · строки 2360–2362

```
2359 Захват лямбды — []
2361 Возвращает InParsedSource.InitializedOutputPins.Contains(PinStr)
```

<a id="sym-563736"></a>

## UPCGCustomHLSLKernel::IsThreadCountMultiplierInUse

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2405 · function

```
bool UPCGCustomHLSLKernel::IsThreadCountMultiplierInUse() const
```

AST · строки 2405–2409

```
2407 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
2408 Возвращает CustomHLSLSettings->KernelType == EPCGKernelType::Custom && CustomHLSLSettings->DispatchThreadCount != EPCGDispatchThreadCount::Fixed
```

<a id="sym-563737"></a>

## UPCGCustomHLSLKernel::AreAttributesValid

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2411 · function

```
bool UPCGCustomHLSLKernel::AreAttributesValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext,FText * OutErrorText) const
```

AST · строки 2411–2586

```
2413 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCustomHLSLKernel::AreAttributesValid)
2415 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
2417 Если (InDataBinding)
2419   Объявляет — TMap<FName, const TSharedPtr<const FPCGDataCollectionDesc>> InputPinDescs;
2420   Объявляет — TMap<FName, const TSharedPtr<const FPCGDataCollectionDesc>> OutputPinDescs;
2423   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCustomHLSLKernel::AreAttributesValid::GetCachedPinDataDescs)
2425   Перебор — for (const FPCGPinProperties& Pin : CustomHLSLSettings->InputPins)
2427     Если (const TSharedPtr<const FPCGDataCollectionDesc> DataDesc = InDataBinding->GetCachedKernelPinDataDesc(this, Pin.Label, /*bIsInputPin=*/true))
2429       Вызывает InputPinDescs.Add(Pin.Label, DataDesc)
2433   Перебор — for (const FPCGPinProperties& Pin : CustomHLSLSettings->OutputPins)
2435     Если (const TSharedPtr<const FPCGDataCollectionDesc> DataDesc = InDataBinding->GetCachedKernelPinDataDesc(this, Pin.Label, /*bIsInputPin=*/false))
2437       Вызывает OutputPinDescs.Add(Pin.Label, DataDesc)
2442   Объявляет — auto ValidateParsedAttributeFunctions = [&InputPinDescs, &OutputPinDescs, OutErrorText](const TArray<FPCGParsedAttributeFunction>& ParsedAttributeFunctions) { for (const auto& ParsedFunction : ParsedAttributeFunctions) { const UEnum* AttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>(); check(AttributeTypeEnum); const FString& PinLabelStr = ParsedFunction.PinLabel; const FString& FunctionName = ParsedFunction.FunctionName; const FString& AttributeName = ParsedFunction.AttributeName; const FString TypeStr = AttributeTypeEnum->GetNameStringByValue(ParsedFunction.AttributeType); const FName PinLabel = FName(*PinLabelStr); TSharedPtr<const FPCGDataCollectionDesc> PinDesc = nullptr; auto ConstructFunctionText = [&ParsedFunction, &TypeStr]() { return FText::FromString(ParsedFunction.PinLabel + TEXT("_") + ParsedFunction.FunctionName + TypeStr); }; if (FunctionName == PCGCustomHLSLKernel::AttributeFunctionSetKeyword || FunctionName == PCGCustomHLSLKernel::AttributeFunctionAtomicAddKeyword) { if (const TSharedPtr<const FPCGDataCollectionDesc>* PinDescPtr = OutputPinDescs.Find(PinLabel)) { PinDesc = *PinDescPtr; } if (!PinDesc && InputPinDescs.Find(PinLabel)) { #if PCG_KERNEL_LOGGING_ENABLED if (OutErrorText) { *OutErrorText = FText::Format( LOCTEXT("InvalidSetAttributeUsage", "Tried to call attribute function '{0}' on read-only input pin '{1}'."), ConstructFunctionText(), FText::FromName(PinLabel)); } #endif return false; } } else if (ensure(FunctionName == PCGCustomHLSLKernel::AttributeFunctionGetKeyword)) { if (const TSharedPtr<const FPCGDataCollectionDesc>* PinDescPtr = InputPinDescs.Find(PinLabel)) { PinDesc = *PinDescPtr; } } if (!PinDesc) { #if PCG_KERNEL_LOGGING_ENABLED if (OutErrorText) { *OutErrorText = FText::Format( LOCTEXT("InvalidAttributePinName", "Tried to call attribute function '{0}' on non-existent pin '{1}'."), ConstructFunctionText(), FText::FromName(PinLabel)); } #endif return false; } const int64 AttrType = AttributeTypeEnum->GetValueByName(FName(*TypeStr)); if (AttrType == INDEX_NONE) { #if PCG_KERNEL_LOGGING_ENABLED if (OutErrorText) { *OutErrorText = FText::Format( LOCTEXT("InvalidAttributePinType", "Tried to call attribute function '{0}' on non-existent type '{1}'."), ConstructFunctionText(), FText::FromString(TypeStr)); } #endif return false; } const FPCGKernelAttributeDesc* AttrDesc = nullptr; const FPCGKernelAttributeKey AttrKey(FPCGAttributePropertySelector::CreateSelectorFromString(AttributeName), static_cast<EPCGKernelAttributeType>(AttrType)); bool bFoundMatchingAttributeName = false; // Verify that the attribute exists on at least one data in pin data collection. for (const FPCGDataDesc& DataDesc : PinDesc->GetDataDescriptions()) { AttrDesc = DataDesc.GetAttributeDescriptions().FindByPredicate([&AttrKey, &bFoundMatchingAttributeName](const FPCGKernelAttributeDesc& Desc) { const bool bAttributeNameMatches = Desc.GetAttributeKey().GetIdentifier() == AttrKey.GetIdentifier(); bFoundMatchingAttributeName |= bAttributeNameMatches; return bAttributeNameMatches && Desc.GetAttributeKey().GetType() == AttrKey.GetType(); }); if (AttrDesc) { break; } } if (!AttrDesc && !PinDesc->GetDataDescriptions().IsEmpty()) { #if PCG_KERNEL_LOGGING_ENABLED if (OutErrorText) { if (bFoundMatchingAttributeName) { *OutErrorText = FText::Format( LOCTEXT("InvalidAttributeType", "Tried to call attribute function '{0}' on attribute '{1}' which is not of type '{2}'."), ConstructFunctionText(), FText::FromString(AttributeName), FText::FromString(TypeStr)); } else { *OutErrorText = FText::Format( LOCTEXT("InvalidAttributeDNE", "Tried to call attribute function '{0}' on attribute '{1}' which does not exist."), ConstructFunctionText(), FText::FromString(AttributeName), FText::FromString(TypeStr)); } } #endif return false; } } return true; };
2576   Перебор — for (const FPCGCustomHLSLParsedSource& ParsedSource : ParsedSources)
2578     Если (!ValidateParsedAttributeFunctions(ParsedSource.AttributeFunctions))
2580       Возвращает false
2585 Возвращает true
```

<a id="sym-563738"></a>

## UPCGCustomHLSLKernel::AreAttributesValid::__anonc650b4241402

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2443 · function

```
UPCGCustomHLSLKernel::AreAttributesValid::__anonc650b4241402(const TArray<FPCGParsedAttributeFunction>& ParsedAttributeFunctions)
```

Лямбда AST · строки 2443–2574

```
2442 Захват лямбды — [&InputPinDescs, &OutputPinDescs, OutErrorText]
2444 Перебор — for (const auto& ParsedFunction : ParsedAttributeFunctions)
2446   Объявляет — const UEnum* AttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>();
2447   Вызывает check(AttributeTypeEnum)
2449   Объявляет — const FString& PinLabelStr = ParsedFunction.PinLabel;
2450   Объявляет — const FString& FunctionName = ParsedFunction.FunctionName;
2451   Объявляет — const FString& AttributeName = ParsedFunction.AttributeName;
2452   Объявляет — const FString TypeStr = AttributeTypeEnum->GetNameStringByValue(ParsedFunction.AttributeType);
2454   Объявляет — const FName PinLabel = FName(*PinLabelStr);
2455   Объявляет — TSharedPtr<const FPCGDataCollectionDesc> PinDesc = nullptr;
2457   Объявляет — auto ConstructFunctionText = [&ParsedFunction, &TypeStr]() { return FText::FromString(ParsedFunction.PinLabel + TEXT("_") + ParsedFunction.FunctionName + TypeStr); };
2462   Если (FunctionName == PCGCustomHLSLKernel::AttributeFunctionSetKeyword || FunctionName == PCGCustomHLSLKernel::AttributeFunctionAtomicAddKeyword)
2464     Если (const TSharedPtr<const FPCGDataCollectionDesc>* PinDescPtr = OutputPinDescs.Find(PinLabel))
2466       Записывает в PinDesc значение *PinDescPtr
2469     Если (!PinDesc && InputPinDescs.Find(PinLabel))
2471       Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2472         Если (OutErrorText)
2474           Записывает в *OutErrorText значение FText::Format( LOCTEXT("InvalidSetAttributeUsage", "Tried to call attribute function '{0}' on read-only input pin '{1}'."), ConstructFunctionText(), FText::FromName(PinLabel))
2481       Возвращает false
2484   Иначе
2484     Если (ensure(FunctionName == PCGCustomHLSLKernel::AttributeFunctionGetKeyword))
2486       Если (const TSharedPtr<const FPCGDataCollectionDesc>* PinDescPtr = InputPinDescs.Find(PinLabel))
2488         Записывает в PinDesc значение *PinDescPtr
2492   Если (!PinDesc)
2494     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2495       Если (OutErrorText)
2497         Записывает в *OutErrorText значение FText::Format( LOCTEXT("InvalidAttributePinName", "Tried to call attribute function '{0}' on non-existent pin '{1}'."), ConstructFunctionText(), FText::FromName(PinLabel))
2504     Возвращает false
2508   Объявляет — const int64 AttrType = AttributeTypeEnum->GetValueByName(FName(*TypeStr));
2510   Если (AttrType == INDEX_NONE)
2512     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2513       Если (OutErrorText)
2515         Записывает в *OutErrorText значение FText::Format( LOCTEXT("InvalidAttributePinType", "Tried to call attribute function '{0}' on non-existent type '{1}'."), ConstructFunctionText(), FText::FromString(TypeStr))
2522     Возвращает false
2525   Объявляет — const FPCGKernelAttributeDesc* AttrDesc = nullptr;
2526   Объявляет — const FPCGKernelAttributeKey AttrKey(FPCGAttributePropertySelector::CreateSelectorFromString(AttributeName), static_cast<EPCGKernelAttributeType>(AttrType));
2527   Объявляет — bool bFoundMatchingAttributeName = false;
2530   Перебор — for (const FPCGDataDesc& DataDesc : PinDesc->GetDataDescriptions())
2532     Записывает в AttrDesc значение DataDesc.GetAttributeDescriptions().FindByPredicate([&AttrKey, &bFoundMatchingAttributeName](const FPCGKernelAttributeDesc& Desc) { const bool bAttributeNameMatches = Desc.GetAttributeKey().GetIdentifier() == AttrKey.GetIdentifier(); bFoundMatchingAttributeName |= bAttributeNameMatches; return bAttributeNameMatches && Desc.GetAttributeKey().GetType() == AttrKey.GetType(); })
2540     Если (AttrDesc)
2542       Выходит из ближайшего цикла или switch — break;
2546   Если (!AttrDesc && !PinDesc->GetDataDescriptions().IsEmpty())
2548     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
2549       Если (OutErrorText)
2551         Если (bFoundMatchingAttributeName)
2553           Записывает в *OutErrorText значение FText::Format( LOCTEXT("InvalidAttributeType", "Tried to call attribute function '{0}' on attribute '{1}' which is not of type '{2}'."), ConstructFunctionText(), FText::FromString(AttributeName), FText::FromString(TypeStr))
2559         Иначе
2561           Записывает в *OutErrorText значение FText::Format( LOCTEXT("InvalidAttributeDNE", "Tried to call attribute function '{0}' on attribute '{1}' which does not exist."), ConstructFunctionText(), FText::FromString(AttributeName), FText::FromString(TypeStr))
2569     Возвращает false
2573 Возвращает true
```

<a id="sym-563739"></a>

## UPCGCustomHLSLKernel::AreAttributesValid::__anonc650b4241402::__anonc650b4241502

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2458 · function

```
UPCGCustomHLSLKernel::AreAttributesValid::__anonc650b4241402::__anonc650b4241502()
```

Лямбда AST · строки 2458–2460

```
2457 Захват лямбды — [&ParsedFunction, &TypeStr]
2459 Возвращает FText::FromString(ParsedFunction.PinLabel + TEXT("_") + ParsedFunction.FunctionName + TypeStr)
```

<a id="sym-563740"></a>

## UPCGCustomHLSLKernel::AreAttributesValid::__anonc650b4241402::__anonc650b4241602

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2533 · function

```
UPCGCustomHLSLKernel::AreAttributesValid::__anonc650b4241402::__anonc650b4241602(const FPCGKernelAttributeDesc& Desc)
```

Лямбда AST · строки 2533–2538

```
2532 Захват лямбды — [&AttrKey, &bFoundMatchingAttributeName]
2534 Объявляет — const bool bAttributeNameMatches = Desc.GetAttributeKey().GetIdentifier() == AttrKey.GetIdentifier();
2535 Обновляет bFoundMatchingAttributeName операцией |= с bAttributeNameMatches
2537 Возвращает bAttributeNameMatches && Desc.GetAttributeKey().GetType() == AttrKey.GetType()
```

<a id="sym-563741"></a>

## UPCGCustomHLSLKernel::GetFirstInputPin

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2588 · function

```
const FPCGPinProperties * UPCGCustomHLSLKernel::GetFirstInputPin() const
```

AST · строки 2588–2592

```
2590 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
2591 Возвращает !CustomHLSLSettings->InputPins.IsEmpty() ? &CustomHLSLSettings->InputPins[0] : nullptr
```

<a id="sym-563742"></a>

## UPCGCustomHLSLKernel::GetFirstOutputPin

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2594 · function

```
const FPCGPinPropertiesGPU * UPCGCustomHLSLKernel::GetFirstOutputPin() const
```

AST · строки 2594–2598

```
2596 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = CastChecked<UPCGCustomHLSLSettings>(GetSettings());
2597 Возвращает !CustomHLSLSettings->OutputPins.IsEmpty() ? &CustomHLSLSettings->OutputPins[0] : nullptr
```

<a id="sym-563743"></a>

## UPCGCustomHLSLKernel::GetElementCountForInputPin

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.cpp, строка 2600 · function

```
int UPCGCustomHLSLKernel::GetElementCountForInputPin(const FPCGPinProperties & InInputPinProps,const UPCGDataBinding * InBinding) const
```

AST · строки 2600–2607

```
2602 Вызывает check(InBinding)
2604 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InBinding->GetCachedKernelPinDataDesc(this, InInputPinProps.Label, /*bIsInputPin=*/true);
2606 Возвращает InputDesc ? InputDesc->ComputeTotalElementCount() : 0
```

<a id="sym-563744"></a>

## FPCGParsedAttributeFunction::FPCGParsedAttributeFunction

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 29 · prototype

```
FPCGParsedAttributeFunction::FPCGParsedAttributeFunction()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-563745"></a>

## FPCGParsedAttributeFunction::FPCGParsedAttributeFunction

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 30 · function

```
FPCGParsedAttributeFunction::FPCGParsedAttributeFunction(const FString & InPinLabel,const FString & InFunctionName,int64 InAttributeType,const FString & InAttributeName,int32 InMatchBeginning)
```

AST · строки 30–36

```
31 Инициализирует — : PinLabel(InPinLabel) , FunctionName(InFunctionName) , AttributeType(InAttributeType) , AttributeName(InAttributeName) , MatchBeginning(InMatchBeginning)
36 Пустое тело функции.
```

<a id="sym-563746"></a>

## FPCGParsedCopyElementFunction::FPCGParsedCopyElementFunction

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 60 · prototype

```
FPCGParsedCopyElementFunction::FPCGParsedCopyElementFunction()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-563747"></a>

## FPCGParsedCopyElementFunction::FPCGParsedCopyElementFunction

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 61 · function

```
FPCGParsedCopyElementFunction::FPCGParsedCopyElementFunction(const FString & InSourcePin,const FString & InTargetPin)
```

AST · строки 61–64

```
62 Инициализирует — : SourcePin(InSourcePin) , TargetPin(InTargetPin)
64 Пустое тело функции.
```

<a id="sym-563748"></a>

## FPCGCustomHLSLParsedSource::FPCGCustomHLSLParsedSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 80 · prototype

```
FPCGCustomHLSLParsedSource::FPCGCustomHLSLParsedSource()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-563749"></a>

## FPCGCustomHLSLParsedSource::FPCGCustomHLSLParsedSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 83 · function

```
FPCGCustomHLSLParsedSource::FPCGCustomHLSLParsedSource(const FString & InSource)
```

AST · строки 83–85

```
84 Инициализирует — : Source(InSource)
85 Пустое тело функции.
```

<a id="sym-563750"></a>

## UPCGCustomHLSLKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 128 · prototype

```
bool UPCGCustomHLSLKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563699)

<a id="sym-563751"></a>

## UPCGCustomHLSLKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 129 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGCustomHLSLKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563700)

<a id="sym-563752"></a>

## UPCGCustomHLSLKernel::GetCookedSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 131 · prototype

```
FString UPCGCustomHLSLKernel::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563703)

<a id="sym-563753"></a>

## UPCGCustomHLSLKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 132 · function

```
FString UPCGCustomHLSLKernel::GetEntryPoint() const
```

AST · строки 132–132

```
132 Возвращает EntryPoint
```

<a id="sym-563754"></a>

## UPCGCustomHLSLKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 133 · prototype

```
void UPCGCustomHLSLKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563705)

<a id="sym-563755"></a>

## UPCGCustomHLSLKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 135 · prototype

```
int UPCGCustomHLSLKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563706)

<a id="sym-563756"></a>

## UPCGCustomHLSLKernel::GetDataLabels

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 136 · prototype

```
void UPCGCustomHLSLKernel::GetDataLabels(FName InPinLabel,TArray<FString> & OutDataLabels) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563708)

<a id="sym-563757"></a>

## UPCGCustomHLSLKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 137 · prototype

```
void UPCGCustomHLSLKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563709)

<a id="sym-563758"></a>

## UPCGCustomHLSLKernel::GetThreadCountMultiplier

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 138 · prototype

```
uint32 UPCGCustomHLSLKernel::GetThreadCountMultiplier() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563710)

<a id="sym-563759"></a>

## UPCGCustomHLSLKernel::GetElementCountMultiplier

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 139 · prototype

```
uint32 UPCGCustomHLSLKernel::GetElementCountMultiplier(FName InOutputPinLabel) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563711)

<a id="sym-563760"></a>

## UPCGCustomHLSLKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 140 · prototype

```
void UPCGCustomHLSLKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563713)

<a id="sym-563761"></a>

## UPCGCustomHLSLKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 141 · prototype

```
void UPCGCustomHLSLKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563714)

<a id="sym-563762"></a>

## UPCGCustomHLSLKernel::SetOutputPinRequiresZeroInitialization

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 143 · function

```
void UPCGCustomHLSLKernel::SetOutputPinRequiresZeroInitialization(FName InOutputPinLabel)
```

Передаёт управление PinsRequiringZeroInitialization.AddUnique с аргументами InOutputPinLabel. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает PinsRequiringZeroInitialization.AddUnique(InOutputPinLabel)
```

<a id="sym-563763"></a>

## UPCGCustomHLSLKernel::DoesOutputPinRequireZeroInitialization

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 144 · function

```
bool UPCGCustomHLSLKernel::DoesOutputPinRequireZeroInitialization(FName InOutputPinLabel) const
```

Возвращает результат PinsRequiringZeroInitialization.Contains с аргументами InOutputPinLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает PinsRequiringZeroInitialization.Contains(InOutputPinLabel)
```

<a id="sym-563764"></a>

## UPCGCustomHLSLKernel::InitializeInternal

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 148 · prototype

```
void UPCGCustomHLSLKernel::InitializeInternal()
```

[Разбор связанной реализации](symbols-0564.md#sym-563698)

<a id="sym-563765"></a>

## UPCGCustomHLSLKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 149 · prototype

```
bool UPCGCustomHLSLKernel::PerformStaticValidation()
```

[Разбор связанной реализации](symbols-0564.md#sym-563725)

<a id="sym-563766"></a>

## UPCGCustomHLSLKernel::InitEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 152 · prototype

```
void UPCGCustomHLSLKernel::InitEntryPoint()
```

[Разбор связанной реализации](symbols-0564.md#sym-563715)

<a id="sym-563767"></a>

## UPCGCustomHLSLKernel::PopulateAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 153 · prototype

```
void UPCGCustomHLSLKernel::PopulateAttributeKeys()
```

[Разбор связанной реализации](symbols-0564.md#sym-563716)

<a id="sym-563768"></a>

## UPCGCustomHLSLKernel::ParseShaderSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 154 · prototype

```
void UPCGCustomHLSLKernel::ParseShaderSource()
```

[Разбор связанной реализации](symbols-0564.md#sym-563717)

<a id="sym-563769"></a>

## UPCGCustomHLSLKernel::CreateParsedSources

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 155 · prototype

```
void UPCGCustomHLSLKernel::CreateParsedSources()
```

[Разбор связанной реализации](symbols-0564.md#sym-563721)

<a id="sym-563770"></a>

## UPCGCustomHLSLKernel::CollectDataLabels

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 156 · prototype

```
void UPCGCustomHLSLKernel::CollectDataLabels(const FPCGCustomHLSLParsedSource & InParsedSource)
```

[Разбор связанной реализации](symbols-0564.md#sym-563723)

<a id="sym-563771"></a>

## UPCGCustomHLSLKernel::ValidateShaderSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 157 · prototype

```
bool UPCGCustomHLSLKernel::ValidateShaderSource()
```

[Разбор связанной реализации](symbols-0564.md#sym-563730)

<a id="sym-563772"></a>

## UPCGCustomHLSLKernel::AreAllOutputPinsWritten

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 158 · prototype

```
bool UPCGCustomHLSLKernel::AreAllOutputPinsWritten()
```

[Разбор связанной реализации](symbols-0564.md#sym-563734)

<a id="sym-563773"></a>

## UPCGCustomHLSLKernel::ProcessShaderSource

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 161 · prototype

```
FString UPCGCustomHLSLKernel::ProcessShaderSource(FPCGGPUCompilationContext & InOutContext,const FPCGCustomHLSLParsedSource & InParsedSource) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563731)

Комментарий исходника

```
Apply any code gen/transformations/expansions to the shader source.
```

<a id="sym-563774"></a>

## UPCGCustomHLSLKernel::ProcessAdditionalShaderSources

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 162 · prototype

```
FString UPCGCustomHLSLKernel::ProcessAdditionalShaderSources(FPCGGPUCompilationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563733)

<a id="sym-563775"></a>

## UPCGCustomHLSLKernel::IsThreadCountMultiplierInUse

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 166 · prototype

```
bool UPCGCustomHLSLKernel::IsThreadCountMultiplierInUse() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563736)

Комментарий исходника

```
Will the ThreadCountMultiplier value be applied when calculating the dispatch thread count.
```

<a id="sym-563776"></a>

## UPCGCustomHLSLKernel::AreAttributesValid

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 167 · prototype

```
bool UPCGCustomHLSLKernel::AreAttributesValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext,FText * OutErrorText) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563737)

<a id="sym-563777"></a>

## UPCGCustomHLSLKernel::GetFirstInputPin

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 169 · prototype

```
const FPCGPinProperties * UPCGCustomHLSLKernel::GetFirstInputPin() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563741)

<a id="sym-563778"></a>

## UPCGCustomHLSLKernel::GetFirstOutputPin

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 170 · prototype

```
const FPCGPinPropertiesGPU * UPCGCustomHLSLKernel::GetFirstOutputPin() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563742)

<a id="sym-563779"></a>

## UPCGCustomHLSLKernel::GetElementCountForInputPin

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGCustomHLSLKernel.h, строка 172 · prototype

```
int UPCGCustomHLSLKernel::GetElementCountForInputPin(const FPCGPinProperties & InInputPinProps,const UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563743)

<a id="sym-563780"></a>

## UPCGNormalToDensityKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.cpp, строка 16 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGNormalToDensityKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 16–46

```
18 Вызывает check(InBinding)
21 Если (!ensure(InOutputPinLabel == PCGPinConstants::DefaultOutputLabel))
23   Возвращает nullptr
26 Объявляет — const FPCGKernelPin SourceKernelPin(GetKernelIndex(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
27 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InDataDesc = InBinding->ComputeKernelPinDataDesc(SourceKernelPin);
29 Если (!ensure(InDataDesc))
31   Возвращает nullptr
34 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeSharedFrom(InDataDesc);
37 Перебор — for (FPCGDataDesc& DataDesc : OutDataDesc->GetDataDescriptionsMutable())
39   Если (!!(DataDesc.GetAllocatedProperties() & EPCGPointNativeProperties::Transform))
41     Вызывает DataDesc.AllocateProperties(EPCGPointNativeProperties::Density)
45 Возвращает OutDataDesc
```

<a id="sym-563781"></a>

## UPCGNormalToDensityKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.cpp, строка 48 · function

```
int UPCGNormalToDensityKernel::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 48–52

```
50 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> OutputPinDesc = InBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultOutputLabel, /*bIsInput=*/false);
51 Возвращает ensure(OutputPinDesc) ? OutputPinDesc->ComputeTotalElementCount() : 0
```

<a id="sym-563782"></a>

## UPCGNormalToDensityKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.cpp, строка 55 · function

```
void UPCGNormalToDensityKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 55–63

```
57 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
59 Объявляет — TObjectPtr<UPCGNormalToDensityDataInterface> NodeDI = InOutContext.NewObject_AnyThread<UPCGNormalToDensityDataInterface>(InObjectOuter);
60 Вызывает NodeDI->SetProducerKernel(this)
62 Вызывает OutDataInterfaces.Add(NodeDI)
```

<a id="sym-563783"></a>

## UPCGNormalToDensityKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.cpp, строка 66 · function

```
void UPCGNormalToDensityKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultInputLabel, EPCGDataType::Point. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает OutPins.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point)
```

<a id="sym-563784"></a>

## UPCGNormalToDensityKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.cpp, строка 71 · function

```
void UPCGNormalToDensityKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает OutPins.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point)
```

<a id="sym-563785"></a>

## UPCGNormalToDensityKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.h, строка 18 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGNormalToDensityKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563780)

<a id="sym-563786"></a>

## UPCGNormalToDensityKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.h, строка 19 · prototype

```
int UPCGNormalToDensityKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563781)

<a id="sym-563787"></a>

## UPCGNormalToDensityKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.h, строка 22 · function

```
const TCHAR * UPCGNormalToDensityKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/Elements/PCGNormalToDensity.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("/Plugin/PCG/Private/Elements/PCGNormalToDensity.usf")
```

<a id="sym-563788"></a>

## UPCGNormalToDensityKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.h, строка 23 · function

```
FString UPCGNormalToDensityKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGNormalToDensityCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("PCGNormalToDensityCS")
```

<a id="sym-563789"></a>

## UPCGNormalToDensityKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.h, строка 24 · prototype

```
void UPCGNormalToDensityKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563782)

<a id="sym-563790"></a>

## UPCGNormalToDensityKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.h, строка 26 · prototype

```
void UPCGNormalToDensityKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563783)

<a id="sym-563791"></a>

## UPCGNormalToDensityKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGNormalToDensityKernel.h, строка 27 · prototype

```
void UPCGNormalToDensityKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563784)

<a id="sym-563792"></a>

## UPCGTransformPointsKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.cpp, строка 17 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGTransformPointsKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 17–50

```
19 Вызывает check(InBinding)
22 Если (!ensure(InOutputPinLabel == PCGPinConstants::DefaultOutputLabel))
24   Возвращает nullptr
27 Объявляет — const FPCGKernelPin SourceKernelPin(GetKernelIndex(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
28 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InDataDesc = InBinding->ComputeKernelPinDataDesc(SourceKernelPin);
30 Если (!ensure(InDataDesc))
32   Возвращает nullptr
35 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeSharedFrom(InDataDesc);
37 Объявляет — const UPCGTransformPointsSettings* Settings = CastChecked<UPCGTransformPointsSettings>(GetSettings());
38 Если (!ensure(Settings))
40   Возвращает nullptr
44 Перебор — for (FPCGDataDesc& DataDesc : OutDataDesc->GetDataDescriptionsMutable())
46   Вызывает DataDesc.AllocateProperties(Settings->GetPropertiesToAllocate())
49 Возвращает OutDataDesc
```

<a id="sym-563793"></a>

## UPCGTransformPointsKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.cpp, строка 52 · function

```
int UPCGTransformPointsKernel::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 52–56

```
54 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> OutputPinDesc = InBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultOutputLabel, /*bIsInput=*/false);
55 Возвращает ensure(OutputPinDesc) ? OutputPinDesc->ComputeTotalElementCount() : 0
```

<a id="sym-563794"></a>

## UPCGTransformPointsKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.cpp, строка 59 · function

```
void UPCGTransformPointsKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 59–67

```
61 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
63 Объявляет — TObjectPtr<UPCGTransformPointsDataInterface> NodeDI = InOutContext.NewObject_AnyThread<UPCGTransformPointsDataInterface>(InObjectOuter);
64 Вызывает NodeDI->SetProducerKernel(this)
66 Вызывает OutDataInterfaces.Add(NodeDI)
```

<a id="sym-563795"></a>

## UPCGTransformPointsKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.cpp, строка 70 · function

```
void UPCGTransformPointsKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultInputLabel, EPCGDataType::Point. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает OutPins.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point)
```

<a id="sym-563796"></a>

## UPCGTransformPointsKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.cpp, строка 75 · function

```
void UPCGTransformPointsKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает OutPins.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point)
```

<a id="sym-563797"></a>

## UPCGTransformPointsKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.h, строка 18 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGTransformPointsKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563792)

Комментарий исходника

```
~Begin UPCGComputeKernel interface
```

<a id="sym-563798"></a>

## UPCGTransformPointsKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.h, строка 19 · prototype

```
int UPCGTransformPointsKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563793)

<a id="sym-563799"></a>

## UPCGTransformPointsKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.h, строка 21 · function

```
const TCHAR * UPCGTransformPointsKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/Elements/PCGTransformPoints.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("/Plugin/PCG/Private/Elements/PCGTransformPoints.usf")
```

<a id="sym-563800"></a>

## UPCGTransformPointsKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.h, строка 22 · function

```
FString UPCGTransformPointsKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGTransformPointsCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("PCGTransformPointsCS")
```

<a id="sym-563801"></a>

## UPCGTransformPointsKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.h, строка 23 · prototype

```
void UPCGTransformPointsKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563794)

<a id="sym-563802"></a>

## UPCGTransformPointsKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.h, строка 25 · prototype

```
void UPCGTransformPointsKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563795)

<a id="sym-563803"></a>

## UPCGTransformPointsKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/Elements/PCGTransformPointsKernel.h, строка 26 · prototype

```
void UPCGTransformPointsKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563796)

<a id="sym-563804"></a>

## PCGComputeHelpers::GetElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 48 · function

```
FIntVector4 PCGComputeHelpers::GetElementCount(const UPCGData * InData)
```

AST · строки 48–86

```
50 Объявляет — FIntVector4 ElementCount = FIntVector4::ZeroValue;
52 Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InData))
54   Записывает в ElementCount.X значение PointData->GetNumPoints()
56 Иначе
56   Если (const UPCGParamData* ParamData = Cast<UPCGParamData>(InData))
58     Если (const UPCGMetadata* Metadata = ParamData->ConstMetadata())
60       Записывает в ElementCount.X значение Metadata->GetItemCountForChild()
63   Иначе
63     Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(InData))
65       Записывает в ElementCount значение Proxy->GetElementCount()
67     Иначе
67       Если (const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(InData))
69         Объявляет — const FIntPoint TextureSize = TextureData->GetResolution();
70         Записывает в ElementCount.X значение TextureSize.X
71         Записывает в ElementCount.Y значение TextureSize.Y
73       Иначе
73         Если (const UPCGTexture2DArrayData* Texture2DArrayData = Cast<UPCGTexture2DArrayData>(InData))
75           Объявляет — const FIntPoint TextureResolution = Texture2DArrayData->GetResolution();
76           Записывает в ElementCount.X значение TextureResolution.X
77           Записывает в ElementCount.Y значение TextureResolution.Y
78           Записывает в ElementCount.Z значение Texture2DArrayData->GetArraySize()
80         Иначе
80           Если (const UPCGRawBufferData* RawBufferData = Cast<UPCGRawBufferData>(InData))
82             Записывает в ElementCount.X значение RawBufferData->GetNumUint32s()
85 Возвращает ElementCount
```

<a id="sym-563805"></a>

## PCGComputeHelpers::GetElementDimension

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 88 · function

```
EPCGElementDimension PCGComputeHelpers::GetElementDimension(const UPCGData * InData)
```

AST · строки 88–91

```
90 Возвращает InData ? GetElementDimension(InData->GetDataTypeId()) : EPCGElementDimension::One
```

<a id="sym-563806"></a>

## PCGComputeHelpers::GetElementDimension

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 93 · function

```
EPCGElementDimension PCGComputeHelpers::GetElementDimension(const FPCGDataTypeIdentifier & InDataType)
```

AST · строки 93–105

```
95 Если (InDataType.IsChildOf(EPCGDataType::BaseTexture))
97   Возвращает EPCGElementDimension::Two
99 Иначе
99   Если (InDataType.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
101     Возвращает EPCGElementDimension::Three
104 Возвращает EPCGElementDimension::One
```

<a id="sym-563807"></a>

## PCGComputeHelpers::GetMaxOutputDataCount

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 107 · function

```
int32 PCGComputeHelpers::GetMaxOutputDataCount(const FPCGDataTypeIdentifier & InDataType)
```

AST · строки 107–119

```
109 Если (InDataType.IsChildOf(EPCGDataType::BaseTexture) || InDataType.IsChildOf(FPCGDataTypeInfoRawBuffer::AsId()) || InDataType.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
112   Возвращает 1
114 Иначе
117   Возвращает INT32_MAX
```

<a id="sym-563808"></a>

## PCGComputeHelpers::GetAllowedInputTypesList

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 121 · function

```
const TArray<FPCGDataTypeIdentifier> & PCGComputeHelpers::GetAllowedInputTypesList()
```

Границы Ctags · строки 121–137

```
123 Объявляет — static TArray<FPCGDataTypeIdentifier> AllowedTypes = { EPCGDataType::Point, EPCGDataType::Param, EPCGDataType::Landscape, EPCGDataType::BaseTexture, EPCGDataType::VirtualTexture, EPCGDataType::StaticMeshResource, EPCGDataType::ProxyForGPU, FPCGDataTypeInfoRawBuffer::AsId(), FPCGDataTypeInfoTexture2DArray::AsId() };
136 Возвращает AllowedTypes
```

<a id="sym-563809"></a>

## PCGComputeHelpers::GetAllowedOutputTypesList

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 139 · function

```
const TArray<FPCGDataTypeIdentifier> & PCGComputeHelpers::GetAllowedOutputTypesList()
```

Границы Ctags · строки 139–152

```
141 Объявляет — static TArray<FPCGDataTypeIdentifier> AllowedTypes = { EPCGDataType::Point, EPCGDataType::Param, EPCGDataType::ProxyForGPU, EPCGDataType::BaseTexture, FPCGDataTypeInfoRawBuffer::AsId(), FPCGDataTypeInfoTexture2DArray::AsId() };
151 Возвращает AllowedTypes
```

<a id="sym-563810"></a>

## PCGComputeHelpers::GetAllowedInputTypes

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 154 · function

```
const FPCGDataTypeIdentifier & PCGComputeHelpers::GetAllowedInputTypes()
```

Границы Ctags · строки 154–158

```
156 Объявляет — static FPCGDataTypeIdentifier Result = FPCGDataTypeIdentifier::Construct(GetAllowedInputTypesList());
157 Возвращает Result
```

<a id="sym-563811"></a>

## PCGComputeHelpers::GetAllowedOutputTypes

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 160 · function

```
const FPCGDataTypeIdentifier & PCGComputeHelpers::GetAllowedOutputTypes()
```

Границы Ctags · строки 160–164

```
162 Объявляет — static FPCGDataTypeIdentifier Result = FPCGDataTypeIdentifier::Construct(GetAllowedOutputTypesList());
163 Возвращает Result
```

<a id="sym-563812"></a>

## PCGComputeHelpers::GetAllowedDataCollectionTypes

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 167 · function

```
const FPCGDataTypeIdentifier & PCGComputeHelpers::GetAllowedDataCollectionTypes()
```

Границы Ctags · строки 167–172

```
170 Объявляет — static FPCGDataTypeIdentifier Result{ EPCGDataType::Point | EPCGDataType::Param | EPCGDataType::ProxyForGPU };
171 Возвращает Result
```

<a id="sym-563813"></a>

## PCGComputeHelpers::IsTypeAllowedAsInput

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 174 · function

```
bool PCGComputeHelpers::IsTypeAllowedAsInput(const FPCGDataTypeIdentifier & Type)
```

AST · строки 174–177

```
176 Возвращает GetAllowedInputTypes().Intersects(Type)
```

<a id="sym-563814"></a>

## PCGComputeHelpers::IsTypeAllowedAsOutput

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 179 · function

```
bool PCGComputeHelpers::IsTypeAllowedAsOutput(const FPCGDataTypeIdentifier & Type)
```

AST · строки 179–182

```
181 Возвращает GetAllowedOutputTypes().Intersects(Type)
```

<a id="sym-563815"></a>

## PCGComputeHelpers::IsTypeAllowedInDataCollection

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 184 · function

```
bool PCGComputeHelpers::IsTypeAllowedInDataCollection(const FPCGDataTypeIdentifier & Type)
```

AST · строки 184–187

```
186 Возвращает GetAllowedDataCollectionTypes().Intersects(Type)
```

<a id="sym-563816"></a>

## PCGComputeHelpers::ShouldImportAttributesFromData

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 189 · function

```
bool PCGComputeHelpers::ShouldImportAttributesFromData(const UPCGData * InData)
```

AST · строки 189–194

```
193 Возвращает InData && (InData->IsA<UPCGParamData>() || InData->IsA<UPCGBasePointData>())
```

<a id="sym-563817"></a>

## PCGComputeHelpers::LogKernelWarning

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 197 · function

```
void PCGComputeHelpers::LogKernelWarning(const FPCGContext * Context,const UPCGSettings * Settings,const FText & InText)
```

AST · строки 197–213

```
199 Ветка препроцессора — #if WITH_EDITOR
200   Если (Context && Settings)
202     Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
204       Объявляет — const FPCGStack* Stack = Context->GetStack();
205       Объявляет — FPCGStack StackWithNode = Stack ? *Stack : FPCGStack();
206       Вызывает StackWithNode.PushFrame(Settings->GetOuter())
208       Вызывает PCGEditorModule->GetNodeVisualLogsMutable().Log(StackWithNode, ELogVerbosity::Warning, InText)
212 Вызывает PCGE_LOG_C(Warning, LogOnly, Context, InText)
```

<a id="sym-563818"></a>

## PCGComputeHelpers::LogKernelError

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 215 · function

```
void PCGComputeHelpers::LogKernelError(const FPCGContext * Context,const UPCGSettings * Settings,const FText & InText)
```

AST · строки 215–230

```
217 Ветка препроцессора — #if WITH_EDITOR
218   Если (Context && Settings)
220     Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
222       Объявляет — FPCGStack StackWithNode = Context->GetStack() ? *Context->GetStack() : FPCGStack();
223       Вызывает StackWithNode.PushFrame(Settings->GetOuter())
225       Вызывает PCGEditorModule->GetNodeVisualLogsMutable().Log(StackWithNode, ELogVerbosity::Error, InText)
229 Вызывает PCGE_LOG_C(Error, LogOnly, Context, InText)
```

<a id="sym-563819"></a>

## PCGComputeHelpers::IsBufferSizeTooLarge

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 233 · function

```
bool PCGComputeHelpers::IsBufferSizeTooLarge(uint64 InBufferSizeBytes,bool bInLogError)
```

AST · строки 233–257

```
235 Объявляет — FTextureMemoryStats TextureMemStats;
236 Вызывает RHIGetTextureMemoryStats(TextureMemStats)
240 Объявляет — const uint64 GPUBudgetBytes = static_cast<uint64>(TextureMemStats.TotalGraphicsMemory) * static_cast<double>(CVarMaxGPUBufferSizeProportion.GetValueOnAnyThread());
244 Объявляет — const uint64 MaxBufferSize = TNumericLimits<uint32>::Max();
245 Объявляет — const uint64 BudgetBytes = FMath::Min(GPUBudgetBytes, MaxBufferSize);
247 Объявляет — const bool bBufferTooLarge = TextureMemStats.TotalGraphicsMemory > 0 && InBufferSizeBytes > BudgetBytes;
249 Если (bBufferTooLarge && bInLogError)
251   Вызывает UE_LOGF(LogPCG, Error, "Attempted to allocate a GPU buffer of size %llu bytes which is larger than the safety threshold (%llu bytes). Compute graph execution aborted.", InBufferSizeBytes, BudgetBytes)
256 Возвращает bBufferTooLarge
```

<a id="sym-563820"></a>

## PCGComputeHelpers::CanPackIntoDataCollection

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 259 · function

```
bool PCGComputeHelpers::CanPackIntoDataCollection(const FPCGDataCollectionDesc & InDataCollectionDesc)
```

AST · строки 259–282

```
261 Объявляет — TConstArrayView<FPCGDataDesc> DataDescs = InDataCollectionDesc.GetDataDescriptions();
262 Если (DataDescs.IsEmpty())
264   Возвращает true
267 Объявляет — const FPCGDataTypeIdentifier& FirstType = DataDescs[0].GetType();
268 Если (!IsTypeAllowedInDataCollection(FirstType))
270   Возвращает false
273 Цикл — for (int32 i = 1; i < DataDescs.Num(); ++i)
275   Если (!DataDescs[i].GetType().IsSameType(FirstType))
277     Возвращает false
281 Возвращает true
```

<a id="sym-563821"></a>

## PCGComputeHelpers::ComputeSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 284 · function

```
uint64 PCGComputeHelpers::ComputeSizeBytes(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc)
```

AST · строки 284–326

```
286 Если (!InDataCollectionDesc)
288   Возвращает 0
291 Если (CanPackIntoDataCollection(*InDataCollectionDesc))
293   Возвращает PCGDataCollectionPackingHelpers::ComputePackedSizeBytes(InDataCollectionDesc)
297 Объявляет — uint64 TotalSizeBytes = 0;
298 Перебор — for (const FPCGDataDesc& DataDesc : InDataCollectionDesc->GetDataDescriptions())
300   Объявляет — const FPCGDataTypeIdentifier& Type = DataDesc.GetType();
301   Объявляет — const FIntVector4 ElementCount = DataDesc.GetElementCount();
303   Если (Type.IsChildOf(FPCGDataTypeInfoTexture2DBase::AsId()))
306     Объявляет — const int64 Layers = (DataDesc.GetElementDimension() == EPCGElementDimension::Three) ? FMath::Max(ElementCount.Z, 1) : 1;
307     Объявляет — const EPixelFormat PixelFormat = GetPixelFormatFromPCGRenderTargetFormat(DataDesc.GetRenderTargetFormat());
308     Объявляет — const int64 BytesPerTexel = GPixelFormats[PixelFormat].BlockBytes;
309     Объявляет — int64 MipWidth = FMath::Max(ElementCount.X, 1);
310     Объявляет — int64 MipHeight = FMath::Max(ElementCount.Y, 1);
311     Цикл — for (int32 Mip = 0; Mip < DataDesc.GetTextureNumMips(); ++Mip)
313       Обновляет TotalSizeBytes операцией += с static_cast<uint64>(MipWidth * MipHeight * Layers * BytesPerTexel)
314       Записывает в MipWidth значение FMath::Max(MipWidth / 2, 1LL)
315       Записывает в MipHeight значение FMath::Max(MipHeight / 2, 1LL)
318   Иначе
318     Если (Type.IsChildOf(FPCGDataTypeInfoRawBuffer::AsId()))
321       Обновляет TotalSizeBytes операцией += с static_cast<uint64>(FMath::Max(ElementCount.X, 0)) * sizeof(uint32)
325 Возвращает TotalSizeBytes
```

<a id="sym-563822"></a>

## PCGComputeHelpers::GetAttributeIdFromMetadataAttributeIndex

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 328 · function

```
int32 PCGComputeHelpers::GetAttributeIdFromMetadataAttributeIndex(int32 InAttributeIndex)
```

AST · строки 328–331

```
330 Возвращает InAttributeIndex >= 0 ? (InAttributeIndex + PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS) : INDEX_NONE
```

<a id="sym-563823"></a>

## PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 333 · function

```
int32 PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId(int32 InAttributeId)
```

AST · строки 333–336

```
335 Возвращает InAttributeId >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS ? (InAttributeId - PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS) : INDEX_NONE
```

<a id="sym-563824"></a>

## PCGComputeHelpers::GetPrefixedDataLabel

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 338 · function

```
FString PCGComputeHelpers::GetPrefixedDataLabel(const FString & InLabel)
```

AST · строки 338–343

```
340 Объявляет — FString PrefixedLabel;
341 Вызывает GetPrefixedDataLabel(InLabel, PrefixedLabel)
342 Возвращает PrefixedLabel
```

<a id="sym-563825"></a>

## PCGComputeHelpers::GetPrefixedDataLabel

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 345 · function

```
void PCGComputeHelpers::GetPrefixedDataLabel(const FString & InLabel,FString & OutPrefixedLabel)
```

AST · строки 345–348

```
347 Записывает в OutPrefixedLabel значение FString::Format(TEXT("{0}:{1}"), { PCGComputeConstants::DataLabelTagPrefix, InLabel })
```

<a id="sym-563826"></a>

## PCGComputeHelpers::GetDataLabelResolverName

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 350 · function

```
FString PCGComputeHelpers::GetDataLabelResolverName(FName InPinLabel)
```

AST · строки 350–353

```
352 Возвращает FString::Format(TEXT("{0}_DataResolver"), { *InPinLabel.ToString() })
```

<a id="sym-563827"></a>

## PCGComputeHelpers::GetPixelFormatFromPCGRenderTargetFormat

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 355 · function

```
EPixelFormat PCGComputeHelpers::GetPixelFormatFromPCGRenderTargetFormat(EPCGRenderTargetFormat InRenderTargetFormat)
```

AST · строки 355–379

```
357 Выбор ветви — switch (InRenderTargetFormat)
360   Ветка EPCGRenderTargetFormat::R8
360     Возвращает PF_G8
361   Ветка EPCGRenderTargetFormat::RG8
361     Возвращает PF_R8G8
362   Ветка EPCGRenderTargetFormat::RGBA8
362     Возвращает PF_B8G8R8A8
365   Ветка EPCGRenderTargetFormat::R16f
365     Возвращает PF_R16F
366   Ветка EPCGRenderTargetFormat::RG16f
366     Возвращает PF_G16R16F
367   Ветка EPCGRenderTargetFormat::RGBA16f
367     Возвращает PF_FloatRGBA
370   Ветка EPCGRenderTargetFormat::R32f
370     Возвращает PF_R32_FLOAT
371   Ветка EPCGRenderTargetFormat::RG32f
371     Возвращает PF_G32R32F
372   Ветка EPCGRenderTargetFormat::RGBA32f
372     Возвращает PF_A32B32G32R32F
375 Вызывает UE_LOGF(LogPCG, Verbose, "No mapping from EPCGRenderTargetFormat to EPixelFormat is possible for entry %u, falling back to EPixelFormat::FloatRGBA.", (uint32)InRenderTargetFormat)
378 Возвращает PF_FloatRGBA
```

<a id="sym-563828"></a>

## PCGComputeHelpers::GetPCGRenderTargetFormatFromPixelFormat

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 381 · function

```
EPCGRenderTargetFormat PCGComputeHelpers::GetPCGRenderTargetFormatFromPixelFormat(EPixelFormat InPixelFormat)
```

AST · строки 381–433

```
383 Выбор ветви — switch (InPixelFormat)
386   Ветка EPixelFormat::PF_R8
387   Ветка EPixelFormat::PF_G8
387     Возвращает EPCGRenderTargetFormat::R8
388   Ветка EPixelFormat::PF_R8G8
388     Возвращает EPCGRenderTargetFormat::RG8
389   Ветка EPixelFormat::PF_B8G8R8A8
390   Ветка EPixelFormat::PF_R8G8B8A8
390     Возвращает EPCGRenderTargetFormat::RGBA8
393   Ветка EPixelFormat::PF_R16F
394   Ветка EPixelFormat::PF_G16
394     Возвращает EPCGRenderTargetFormat::R16f
395   Ветка EPixelFormat::PF_G16R16F
395     Возвращает EPCGRenderTargetFormat::RG16f
396   Ветка EPixelFormat::PF_FloatRGBA
397   Ветка EPixelFormat::PF_FloatRGB
398   Ветка EPixelFormat::PF_FloatR11G11B10
398     Возвращает EPCGRenderTargetFormat::RGBA16f
401   Ветка EPixelFormat::PF_R32_FLOAT
401     Возвращает EPCGRenderTargetFormat::R32f
402   Ветка EPixelFormat::PF_G32R32F
402     Возвращает EPCGRenderTargetFormat::RG32f
403   Ветка EPixelFormat::PF_A32B32G32R32F
404   Ветка EPixelFormat::PF_R32G32B32F
404     Возвращает EPCGRenderTargetFormat::RGBA32f
407 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[InPixelFormat];
409 Если (IsFloatFormat(InPixelFormat) || IsHDR(InPixelFormat))
411   Выбор ветви — switch (FormatInfo.NumComponents)
413     Ветка 1
413       Возвращает EPCGRenderTargetFormat::R16f
414     Ветка 2
414       Возвращает EPCGRenderTargetFormat::RG16f
415     Ветка 3
416     Ветка 4
416       Возвращает EPCGRenderTargetFormat::RGBA16f
419 Иначе
421   Выбор ветви — switch (FormatInfo.NumComponents)
423     Ветка 1
423       Возвращает EPCGRenderTargetFormat::R8
424     Ветка 2
424       Возвращает EPCGRenderTargetFormat::RG8
425     Ветка 3
426     Ветка 4
426       Возвращает EPCGRenderTargetFormat::RGBA8
430 Вызывает UE_LOGF(LogPCG, Verbose, "No mapping from EPixelFormat to EPCGRenderTargetFormat is possible for %ls, falling back to EPCGRenderTargetFormat::RGBA16f.", *UEnum::GetValueAsString<EPixelFormat>(InPixelFormat))
432 Возвращает EPCGRenderTargetFormat::RGBA16f
```

<a id="sym-563829"></a>

## PCGComputeHelpers::ConvertObjectPathToShaderFilePath

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 436 · function

```
void PCGComputeHelpers::ConvertObjectPathToShaderFilePath(FString & InOutPath)
```

AST · строки 436–443

```
440 Записывает в InOutPath значение FString::Printf(TEXT("/Engine/Generated/UObject%s.ush"), *InOutPath)
442 Вызывает InOutPath.ReplaceCharInline(TEXT(':'), TEXT('@'))
```

<a id="sym-563830"></a>

## PCGComputeHelpers::CreateOutputPinDataInterface

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 445 · function

```
UPCGComputeDataInterface * PCGComputeHelpers::CreateOutputPinDataInterface(const FCreateDataInterfaceParams & InParams)
```

AST · строки 445–520

```
447 Вызывает check(InParams.Context)
448 Вызывает check(InParams.PinProperties)
449 Вызывает check(InParams.ObjectOuter)
451 Объявляет — FPCGGPUCompilationContext& Context = *InParams.Context;
452 Объявляет — const FPCGPinProperties& PinProperties = *InParams.PinProperties;
454 Объявляет — UPCGComputeDataInterface* DataInterface = nullptr;
456 Если (PCGComputeHelpers::IsTypeAllowedInDataCollection(PinProperties.AllowedTypes))
458   Объявляет — UPCGDataCollectionDataInterface* DataInterfacePCGData = Context.NewObject_AnyThread<UPCGDataCollectionDataInterface>(InParams.ObjectOuter);
461   Вызывает ensureMsgf(!InParams.bRequiresExport || !InParams.bProducedByCPU, TEXT("Download from GPU only relevant for data produced on GPU."))
463   Вызывает DataInterfacePCGData->SetRequiresExport(InParams.bRequiresExport)
465   Вызывает DataInterfacePCGData->SetElementCountMultiplier(InParams.ProducerKernel ? InParams.ProducerKernel->GetElementCountMultiplier(PinProperties.Label) : 1)
466   Вызывает DataInterfacePCGData->SetRequiresZeroInitialization(InParams.ProducerKernel && InParams.ProducerKernel->DoesOutputPinRequireZeroInitialization(PinProperties.Label))
468   Записывает в DataInterface значение DataInterfacePCGData
470 Иначе
470   Если (PinProperties.AllowedTypes == EPCGDataType::VirtualTexture)
472     Записывает в DataInterface значение Context.NewObject_AnyThread<UPCGVirtualTextureDataInterface>(InParams.ObjectOuter)
474   Иначе
474     Если (PinProperties.AllowedTypes.Intersects(EPCGDataType::BaseTexture))
476       Объявляет — UPCGTextureDataInterface* TextureDataInterface = Context.NewObject_AnyThread<UPCGTextureDataInterface>(InParams.ObjectOuter);
477       Вызывает TextureDataInterface->SetRequiresExport(InParams.bRequiresExport)
478       Вызывает TextureDataInterface->SetInitializeFromDataCollection(InParams.bProducedByCPU)
479       Вызывает TextureDataInterface->SetSingleData(!PinProperties.bAllowMultipleData)
481       Записывает в DataInterface значение TextureDataInterface
483     Иначе
483       Если (PinProperties.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
485         Объявляет — UPCGTexture2DArrayDataInterface* TextureDataInterface = Context.NewObject_AnyThread<UPCGTexture2DArrayDataInterface>(InParams.ObjectOuter);
486         Вызывает TextureDataInterface->SetRequiresExport(InParams.bRequiresExport)
487         Вызывает TextureDataInterface->SetInitializeFromDataCollection(InParams.bProducedByCPU)
489         Записывает в DataInterface значение TextureDataInterface
491       Иначе
491         Если (PinProperties.AllowedTypes == EPCGDataType::Landscape)
493           Записывает в DataInterface значение Context.NewObject_AnyThread<UPCGLandscapeDataInterface>(InParams.ObjectOuter)
495         Иначе
495           Если (PinProperties.AllowedTypes == EPCGDataType::StaticMeshResource)
497             Записывает в DataInterface значение Context.NewObject_AnyThread<UPCGStaticMeshDataInterface>(InParams.ObjectOuter)
499           Иначе
499             Если (PinProperties.AllowedTypes == FPCGDataTypeInfoRawBuffer::AsId())
501               Объявляет — UPCGRawBufferDataInterface* DataInterfaceRawBuffer = Context.NewObject_AnyThread<UPCGRawBufferDataInterface>(InParams.ObjectOuter);
503               Вызывает DataInterfaceRawBuffer->SetRequiresExport(InParams.bRequiresExport)
504               Вызывает DataInterfaceRawBuffer->SetRequiresZeroInitialization(InParams.ProducerKernel && InParams.ProducerKernel->DoesOutputPinRequireZeroInitialization(PinProperties.Label))
508               Записывает в DataInterface значение DataInterfaceRawBuffer
510             Иначе
512               Вызывает UE_LOGF(LogPCG, Error, "Unsupported connected upstream pin '%ls' on node '%ls' with type %ls. Consider adding a conversion to a supported type such as Point.", *PinProperties.Label.ToString(), InParams.NodeForDebug ? *InParams.NodeForDebug->GetNodeTitle(EPCGNodeTitleType::ListView).ToString() : TEXT("MISSING"), *PinProperties.AllowedTypes.ToString() )
519 Возвращает DataInterface
```

<a id="sym-563831"></a>

## PCGComputeHelpers::NotifyHelper

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 522 · function

```
void PCGComputeHelpers::NotifyHelper(UPCGDataBinding * InBinding,const UPCGComputeKernel * InKernel,const UPCGSettings * InSettings,const TFunction<void (FPCGContext *,const UPCGNode *)> & InLambda)
```

AST · строки 522–548

```
524 Если (!ensure(InBinding))
526   Завершает вызов без значения
529 Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
530 Если (FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr)
532   Объявляет — const UPCGNode* IndicatorNode = nullptr;
534   Если (InKernel)
536     Записывает в IndicatorNode значение InBinding->GetComputeGraph() ? InBinding->GetComputeGraph()->GetKernelNode(InKernel) : nullptr
538   Иначе
538     Если (InSettings)
540       Записывает в IndicatorNode значение Cast<UPCGNode>(InSettings->GetOuter())
543   Если (IndicatorNode)
545     Вызывает InLambda(Context, IndicatorNode)
```

<a id="sym-563832"></a>

## PCGComputeHelpers::NotifyGPUToCPUReadback

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 550 · function

```
void PCGComputeHelpers::NotifyGPUToCPUReadback(UPCGDataBinding * InBinding,const UPCGComputeKernel * InKernel,const UPCGSettings * InSettings)
```

AST · строки 550–556

```
552 Вызывает NotifyHelper(InBinding, InKernel, InSettings, [](FPCGContext* InContext, const UPCGNode* InNode) { InContext->ExecutionSource->GetExecutionState().GetInspection().NotifyGPUToCPUReadback(InNode, InContext->GetStack()); })
```

<a id="sym-563833"></a>

## PCGComputeHelpers::NotifyGPUToCPUReadback::__anondbd339af0102

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 553 · function

```
PCGComputeHelpers::NotifyGPUToCPUReadback::__anondbd339af0102(FPCGContext* InContext, const UPCGNode* InNode)
```

Лямбда AST · строки 553–555

```
552 Захват лямбды — []
554 Вызывает InContext->ExecutionSource->GetExecutionState().GetInspection().NotifyGPUToCPUReadback(InNode, InContext->GetStack())
```

<a id="sym-563834"></a>

## PCGComputeHelpers::NotifyCPUToGPUUpload

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 558 · function

```
void PCGComputeHelpers::NotifyCPUToGPUUpload(UPCGDataBinding * InBinding,const UPCGComputeKernel * InKernel,const UPCGSettings * InSettings)
```

AST · строки 558–564

```
560 Вызывает NotifyHelper(InBinding, InKernel, InSettings, [](FPCGContext* InContext, const UPCGNode* InNode) { InContext->ExecutionSource->GetExecutionState().GetInspection().NotifyCPUToGPUUpload(InNode, InContext->GetStack()); })
```

<a id="sym-563835"></a>

## PCGComputeHelpers::NotifyCPUToGPUUpload::__anondbd339af0202

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 561 · function

```
PCGComputeHelpers::NotifyCPUToGPUUpload::__anondbd339af0202(FPCGContext* InContext, const UPCGNode* InNode)
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — []
562 Вызывает InContext->ExecutionSource->GetExecutionState().GetInspection().NotifyCPUToGPUUpload(InNode, InContext->GetStack())
```

<a id="sym-563836"></a>

## PCGComputeHelpers::SanitizePinLabelForHLSL

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 566 · function

```
FString PCGComputeHelpers::SanitizePinLabelForHLSL(FName InLabel)
```

AST · строки 566–592

```
568 Объявляет — FString Result = InLabel.ToString();
571 Перебор — for (TCHAR& Ch : Result)
573   Если (!FChar::IsAlpha(Ch) && !FChar::IsDigit(Ch) && Ch != TEXT('_'))
575     Записывает в Ch значение TEXT('_')
580 Объявляет — int32 FirstAlpha = 0;
581 Цикл с условием — while (FirstAlpha < Result.Len() && !FChar::IsAlpha(Result[FirstAlpha]))
583   Операция — ++FirstAlpha
586 Если (FirstAlpha > 0)
588   Вызывает Result.RightChopInline(FirstAlpha)
591 Возвращает Result
```

<a id="sym-563837"></a>

## PCGComputeHelpers::IsValidHLSLPinLabel

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 594 · function

```
bool PCGComputeHelpers::IsValidHLSLPinLabel(FName InLabel)
```

AST · строки 594–597

```
596 Возвращает SanitizePinLabelForHLSL(InLabel) == InLabel.ToString()
```

<a id="sym-563838"></a>

## PCGComputeHelpers::SRVUAVTemplate::ExpandDirective

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 617 · function

```
FString PCGComputeHelpers::SRVUAVTemplate::ExpandDirective(const FString & InTemplate,const FString & InBeginMarker,const FString & InEndMarker,TArrayView<const FVariant> InVariants)
```

AST · строки 617–664

```
619 Объявляет — auto FormatVariant = [](const FString& InRegion, const TCHAR* InNameSuffix, const TCHAR* InBufferSuffix) -> FString { TMap<FString, FStringFormatArg> Args; Args.Add(TEXT("NameSuffix"), FStringFormatArg(FString(InNameSuffix))); Args.Add(TEXT("BufferSuffix"), FStringFormatArg(FString(InBufferSuffix))); return FString::Format(*InRegion, Args); };
627 Объявляет — FString Result;
628 Объявляет — int32 SearchStart = 0;
630 Цикл с условием — while (true)
632   Объявляет — const int32 BeginIdx = InTemplate.Find(InBeginMarker, ESearchCase::CaseSensitive, ESearchDir::FromStart, SearchStart);
633   Если (BeginIdx == INDEX_NONE)
636     Обновляет Result операцией += с InTemplate.Mid(SearchStart)
637     Выходит из ближайшего цикла или switch — break;
640   Объявляет — const int32 EndIdx = InTemplate.Find(InEndMarker, ESearchCase::CaseSensitive, ESearchDir::FromStart, BeginIdx + InBeginMarker.Len());
641   Если (!ensureMsgf(EndIdx != INDEX_NONE, TEXT("Shader template has %s without matching %s; emitting remainder unchanged."), *InBeginMarker, *InEndMarker))
644     Обновляет Result операцией += с InTemplate.Mid(SearchStart)
645     Выходит из ближайшего цикла или switch — break;
649   Обновляет Result операцией += с InTemplate.Mid(SearchStart, BeginIdx - SearchStart)
652   Объявляет — const int32 RegionStart = BeginIdx + InBeginMarker.Len();
653   Объявляет — const FString Region = InTemplate.Mid(RegionStart, EndIdx - RegionStart);
654   Перебор — for (const FVariant& Variant : InVariants)
656     Обновляет Result операцией += с FormatVariant(Region, Variant.NameSuffix, Variant.BufferSuffix)
660   Записывает в SearchStart значение EndIdx + InEndMarker.Len()
663 Возвращает Result
```

<a id="sym-563839"></a>

## PCGComputeHelpers::SRVUAVTemplate::ExpandDirective::__anondbd339af0302

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 620 · function

```
FString PCGComputeHelpers::SRVUAVTemplate::ExpandDirective::__anondbd339af0302(const FString& InRegion, const TCHAR* InNameSuffix, const TCHAR* InBufferSuffix)
```

Лямбда AST · строки 620–625

```
619 Захват лямбды — []
621 Объявляет — TMap<FString, FStringFormatArg> Args;
622 Вызывает Args.Add(TEXT("NameSuffix"), FStringFormatArg(FString(InNameSuffix)))
623 Вызывает Args.Add(TEXT("BufferSuffix"), FStringFormatArg(FString(InBufferSuffix)))
624 Возвращает FString::Format(*InRegion, Args)
```

<a id="sym-563840"></a>

## PCGComputeHelpers::ExpandShaderTemplateForSRVUAV

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 667 · function

```
FString PCGComputeHelpers::ExpandShaderTemplateForSRVUAV(const FString & InTemplate)
```

AST · строки 667–688

```
669 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGComputeHelpers::ExpandShaderTemplateForSRVUAV)
671 Объявляет — using namespace SRVUAVTemplate;
674 Объявляет — const FVariant DuplicateVariants[] = { { SRVNameSuffix, SRVBufferSuffix }, { UAVNameSuffix, UAVBufferSuffix }, };
679 Объявляет — const FString AfterDuplicate = ExpandDirective(InTemplate, TEXT("{{BeginDuplicateForSRVUAV}}"), TEXT("{{EndDuplicateForSRVUAV}}"), DuplicateVariants);
683 Объявляет — const FVariant UAVOnlyVariants[] = { { UAVNameSuffix, UAVBufferSuffix }, };
687 Возвращает ExpandDirective(AfterDuplicate, TEXT("{{BeginUAVOnly}}"), TEXT("{{EndUAVOnly}}"), UAVOnlyVariants)
```

<a id="sym-563841"></a>

## PCGComputeHelpers::GetSRVFunction

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 690 · function

```
FString PCGComputeHelpers::GetSRVFunction(const TCHAR * InBaseName)
```

AST · строки 690–693

```
692 Возвращает FString::Printf(TEXT("%s_%s"), InBaseName, SRVUAVTemplate::SRVNameSuffix)
```

<a id="sym-563842"></a>

## PCGComputeHelpers::GetUAVFunction

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 695 · function

```
FString PCGComputeHelpers::GetUAVFunction(const TCHAR * InBaseName)
```

AST · строки 695–698

```
697 Возвращает FString::Printf(TEXT("%s_%s"), InBaseName, SRVUAVTemplate::UAVNameSuffix)
```

<a id="sym-563843"></a>

## PCGComputeHelpers::StripSRVUAVSuffix

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 700 · function

```
void PCGComputeHelpers::StripSRVUAVSuffix(FString & InOutName)
```

AST · строки 700–704

```
702 Вызывает InOutName.RemoveFromEnd(FString::Printf(TEXT("_%s"), SRVUAVTemplate::SRVNameSuffix))
703 Вызывает InOutName.RemoveFromEnd(FString::Printf(TEXT("_%s"), SRVUAVTemplate::UAVNameSuffix))
```

<a id="sym-563844"></a>

## PCGComputeDummies::FPCGEmptyBufferSRV::FPCGEmptyBufferSRV

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 713 · function

```
PCGComputeDummies::FPCGEmptyBufferSRV::FPCGEmptyBufferSRV(EPixelFormat InPixelFormat,const FString & InDebugName)
```

AST · строки 713–716

```
714 Инициализирует — : PixelFormat(InPixelFormat) , DebugName(InDebugName)
716 Пустое тело функции.
```

<a id="sym-563845"></a>

## PCGComputeDummies::FPCGEmptyBufferSRV::InitRHI

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 723 · function

```
void PCGComputeDummies::FPCGEmptyBufferSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 723–739

```
726 Объявляет — const uint32 NumBytes = GPixelFormats[PixelFormat].BlockBytes;
728 Объявляет — FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(*DebugName, NumBytes) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static) .DetermineInitialState();
733 Записывает в Buffer значение RHICmdList.CreateBuffer(CreateDesc.SetInitActionZeroData())
734 Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( Buffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PixelFormat))
```

<a id="sym-563846"></a>

## PCGComputeDummies::FPCGEmptyBufferSRV::ReleaseRHI

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 741 · function

```
void PCGComputeDummies::FPCGEmptyBufferSRV::ReleaseRHI()
```

AST · строки 741–745

```
743 Вызывает BufferSRV.SafeRelease()
744 Вызывает Buffer.SafeRelease()
```

<a id="sym-563847"></a>

## PCGComputeDummies::GetDummyFloatBuffer

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 748 · function

```
FRHIShaderResourceView * PCGComputeDummies::GetDummyFloatBuffer()
```

AST · строки 748–752

```
750 Объявляет — static TGlobalResource<FPCGEmptyBufferSRV> DummyFloatBuffer(PF_R32_FLOAT, TEXT("PCGDummyFloat"));
751 Возвращает DummyFloatBuffer.BufferSRV
```

<a id="sym-563848"></a>

## PCGComputeDummies::GetDummyFloat2Buffer

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 754 · function

```
FRHIShaderResourceView * PCGComputeDummies::GetDummyFloat2Buffer()
```

AST · строки 754–758

```
756 Объявляет — static TGlobalResource<FPCGEmptyBufferSRV> DummyFloat2Buffer(PF_G32R32F, TEXT("PCGDummyFloat2"));
757 Возвращает DummyFloat2Buffer.BufferSRV
```

<a id="sym-563849"></a>

## PCGComputeDummies::GetDummyFloat4Buffer

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 760 · function

```
FRHIShaderResourceView * PCGComputeDummies::GetDummyFloat4Buffer()
```

AST · строки 760–764

```
762 Объявляет — static TGlobalResource<FPCGEmptyBufferSRV> DummyFloat4Buffer(PF_A32B32G32R32F, TEXT("PCGDummyFloat4"));
763 Возвращает DummyFloat4Buffer.BufferSRV
```

<a id="sym-563850"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 767 · function

```
uint32 GetTypeHash(const FPCGPinReference & In)
```

AST · строки 767–770

```
769 Возвращает HashCombine(/*GetTypeHash(In.TaskId),*/ PointerHash(In.Kernel), GetTypeHash(In.Label))
```

<a id="sym-563851"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeCommon.cpp, строка 772 · function

```
uint32 GetTypeHash(const FPCGKernelPin & In)
```

AST · строки 772–775

```
774 Возвращает HashCombine(GetTypeHash(In.KernelIndex), GetTypeHash(In.PinLabel), GetTypeHash(In.bIsInput))
```

<a id="sym-563852"></a>

## ProcessCompilationMessage

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 26 · function

```
FPCGCompilerDiagnostic ProcessCompilationMessage(const FComputeKernelCompileMessage & InMessage)
```

AST · строки 26–68

```
28 Объявляет — FPCGCompilerDiagnostic Diagnostic;
30 Если (InMessage.Type == FComputeKernelCompileMessage::EMessageType::Error)
32   Записывает в Diagnostic.Level значение EPCGDiagnosticLevel::Error
34 Иначе
34   Если (InMessage.Type == FComputeKernelCompileMessage::EMessageType::Warning)
36     Записывает в Diagnostic.Level значение EPCGDiagnosticLevel::Warning
38   Иначе
38     Если (InMessage.Type == FComputeKernelCompileMessage::EMessageType::Info)
40       Записывает в Diagnostic.Level значение EPCGDiagnosticLevel::Info
43 Записывает в Diagnostic.Line значение InMessage.Line
44 Записывает в Diagnostic.ColumnStart значение InMessage.ColumnStart
45 Записывает в Diagnostic.ColumnEnd значение InMessage.ColumnEnd
47 Объявляет — FString Message;
48 Если (!InMessage.VirtualFilePath.IsEmpty())
50   Записывает в Message значение InMessage.VirtualFilePath
51   Если (InMessage.Line != -1)
53     Если (InMessage.ColumnStart == InMessage.ColumnEnd)
55       Обновляет Message операцией += с FString::Printf(TEXT(" (%d,%d)"), InMessage.Line, InMessage.ColumnStart)
57     Иначе
59       Обновляет Message операцией += с FString::Printf(TEXT(" (%d,%d-%d)"), InMessage.Line, InMessage.ColumnStart, InMessage.ColumnEnd)
62   Обновляет Message операцией += с TEXT(": ")
64 Обновляет Message операцией += с InMessage.Text
65 Записывает в Diagnostic.Message значение FText::FromString(Message)
67 Возвращает Diagnostic
```

<a id="sym-563853"></a>

## UPCGComputeGraph::OnKernelCompilationComplete

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 70 · function

```
void UPCGComputeGraph::OnKernelCompilationComplete(int32 InKernelIndex,FComputeKernelCompileResults const & InCompileResults)
```

AST · строки 70–99

```
72 Объявляет — const UPCGNode* Node = (KernelToNode.IsValidIndex(InKernelIndex) && KernelToNode[InKernelIndex].IsValid()) ? KernelToNode[InKernelIndex].Get() : nullptr;
74 Если (Node)
76   Записывает в KernelToCompileMessages.FindOrAdd(KernelToNode[InKernelIndex].Get()) значение InCompileResults.Messages
78   Объявляет — UPCGGraph* Graph = Cast<UPCGGraph>(Node->GetOuter());
79   Если (Graph)
81     Объявляет — FPCGCompilerDiagnostics Diagnostics;
82     Вызывает Diagnostics.Diagnostics.Reserve(InCompileResults.Messages.Num())
84     Вызывает Algo::Transform(InCompileResults.Messages, Diagnostics.Diagnostics, [](const FComputeKernelCompileMessage& InMessage) { return ProcessCompilationMessage(InMessage); })
89     Ветка препроцессора — #if WITH_EDITOR
90       Вызывает Graph->OnNodeSourceCompiledDelegate.Broadcast(Node, Diagnostics)
94 Иначе
97   Вызывает UE_LOGF(LogPCG, Verbose, "Compilation message ignored for kernel index %d which has no associated node.", InKernelIndex)
```

<a id="sym-563854"></a>

## UPCGComputeGraph::OnKernelCompilationComplete::__anone8fc90380102

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 85 · function

```
UPCGComputeGraph::OnKernelCompilationComplete::__anone8fc90380102(const FComputeKernelCompileMessage& InMessage)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Возвращает ProcessCompilationMessage(InMessage)
```

<a id="sym-563855"></a>

## UPCGComputeGraph::ComputeKernelBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 101 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGComputeGraph::ComputeKernelBindingDataDesc(int32 InBindingIndex,UPCGDataBinding * InBinding) const
```

AST · строки 101–137

```
103 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComputeGraph::ComputeKernelBindingDataDesc)
105 Объявляет — const FComputeGraphEdge& GraphEdge = GraphEdges[InBindingIndex];
107 Ветка препроцессора — #if PCG_DATA_DESCRIPTION_LOGGING
108   Вызывает UE_LOGF(LogPCG, Warning, "Computing data desc for kernel %d, DI '%ls', edge index %d (function '%ls'), %ls", GraphEdge.KernelIndex, *DataInterfaces[GraphEdge.DataInterfaceIndex]->GetName(), InBindingIndex, *GraphEdge.BindingFunctionNameOverride, GraphEdge.bKernelInput ? TEXT("INPUT") : TEXT("OUTPUT"))
117 Если (const FName* VirtualLabel = CPUDataBindingToVirtualPinLabel.Find(InBindingIndex))
120   Возвращает ComputeExternalPinDesc(*VirtualLabel, InBinding)
122 Иначе
122   Если (GraphEdge.bKernelInput)
124     Объявляет — const int32* UpstreamBindingIndex = DownstreamToUpstreamBinding.Find(InBindingIndex);
125     Возвращает ensure(UpstreamBindingIndex) ? InBinding->ComputeKernelBindingDataDesc(*UpstreamBindingIndex) : nullptr
127   Иначе
130     Вызывает check(KernelInvocations.IsValidIndex(GraphEdge.KernelIndex))
132     Объявляет — const UPCGComputeKernel* Kernel = CastChecked<UPCGComputeKernel>(KernelInvocations[GraphEdge.KernelIndex]);
133     Объявляет — const FName* OutputPinLabel = KernelBindingToPinLabel.Find(InBindingIndex);
135     Возвращает ensure(OutputPinLabel) ? Kernel->ComputeOutputBindingDataDesc(*OutputPinLabel, InBinding) : nullptr
```

<a id="sym-563856"></a>

## UPCGComputeGraph::GetBindingIndex

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 139 · function

```
int32 UPCGComputeGraph::GetBindingIndex(const FPCGKernelPin & InKernelPin) const
```

AST · строки 139–156

```
143 Если (const int32* BindingIndex = KernelPinToFirstBinding.Find(InKernelPin))
145   Возвращает *BindingIndex
147 Иначе
149   Вызывает UE_LOGF(LogPCG, Warning, "Kernel pin not registered in compute graph. May be due to unsupported pin type. KernelIndex=%d, PinLabel='%ls', Input=%d", InKernelPin.KernelIndex, *InKernelPin.PinLabel.ToString(), InKernelPin.bIsInput)
154   Возвращает INDEX_NONE
```

<a id="sym-563857"></a>

## UPCGComputeGraph::GetKernelPins

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 158 · function

```
void UPCGComputeGraph::GetKernelPins(TArray<FPCGKernelPin> & OutKernelPins) const
```

Передаёт управление KernelPinToFirstBinding.GenerateKeyArray с аргументами OutKernelPins. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает KernelPinToFirstBinding.GenerateKeyArray(OutKernelPins)
```

<a id="sym-563858"></a>

## UPCGComputeGraph::GetNumKernels

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 163 · function

```
int32 UPCGComputeGraph::GetNumKernels() const
```

Возвращает результат KernelInvocations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает KernelInvocations.Num()
```

<a id="sym-563859"></a>

## UPCGComputeGraph::GetKernel

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 168 · function

```
const UComputeKernel * UPCGComputeGraph::GetKernel(int32 InKernelIndex) const
```

AST · строки 168–171

```
170 Возвращает KernelInvocations.IsValidIndex(InKernelIndex) ? KernelInvocations[InKernelIndex] : nullptr
```

<a id="sym-563860"></a>

## UPCGComputeGraph::AreGraphSettingsValid

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 173 · function

```
bool UPCGComputeGraph::AreGraphSettingsValid(FPCGContext * InContext) const
```

AST · строки 173–186

```
175 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComputeGraph::AreGraphSettingsValid)
177 Объявляет — bool bAllKernelsValid = true;
180 Перебор — for (const UComputeKernel* Kernel : KernelInvocations)
182   Обновляет bAllKernelsValid операцией &= с CastChecked<UPCGComputeKernel>(Kernel)->AreKernelSettingsValid(InContext)
185 Возвращает bAllKernelsValid
```

<a id="sym-563861"></a>

## UPCGComputeGraph::IsGraphDataValid

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 188 · function

```
bool UPCGComputeGraph::IsGraphDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

AST · строки 188–201

```
190 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComputeGraph::IsGraphDataValid)
192 Объявляет — bool bAllKernelsValid = true;
195 Перебор — for (const UComputeKernel* Kernel : KernelInvocations)
197   Обновляет bAllKernelsValid операцией &= с CastChecked<UPCGComputeKernel>(Kernel)->IsKernelDataValid(InDataBinding, InContext)
200 Возвращает bAllKernelsValid
```

<a id="sym-563862"></a>

## UPCGComputeGraph::DebugLogDataDescriptions

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 203 · function

```
void UPCGComputeGraph::DebugLogDataDescriptions(const UPCGDataBinding * InBinding) const
```

AST · строки 203–357

```
205 Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
206   Объявляет — const UEnum* PCGKernelAttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>();
207   Вызывает check(PCGKernelAttributeTypeEnum)
209   Объявляет — auto LogDataDescription = [this, PCGKernelAttributeTypeEnum, InBinding](const TSharedPtr<const FPCGDataCollectionDesc> InDataDesc, const FPCGKernelPin& InKernelPin) { if (!InDataDesc) { return; } for (int32 DataIndex = 0; DataIndex < InDataDesc->GetDataDescriptions().Num(); ++DataIndex) { const FPCGDataDesc& DataDesc = InDataDesc->GetDataDescriptions()[DataIndex]; const FPCGDataTypeIdentifier& Type = DataDesc.GetType(); UE_LOGF(LogPCG, Display, "\t\tData Index %d", DataIndex); UE_LOGF(LogPCG, Display, "\t\t\tType: %ls", *Type.ToString()); UE_LOGF(LogPCG, Display, "\t\t\tNum Elements: %ls (%ls)", *DataDesc.GetElementCount().ToString(), *UEnum::GetValueAsString(DataDesc.GetElementDimension())); if (Type.IsChildOf(FPCGDataTypeInfoTexture2DSingleBase::AsId()) || Type.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId())) { UE_LOGF(LogPCG, Display, "\t\t\tFormat: %ls", *UEnum::GetValueAsString(DataDesc.GetRenderTargetFormat())); UE_LOGF(LogPCG, Display, "\t\t\tTransform: %ls", *DataDesc.GetTextureTransform().ToString()); UE_LOGF(LogPCG, Display, "\t\t\tFilter: %ls", *UEnum::GetValueAsString(DataDesc.GetTextureFilter())); UE_LOGF(LogPCG, Display, "\t\t\tNumMips: %d", DataDesc.GetTextureNumMips()); } else { UE_LOGF(LogPCG, Display, "\t\t\tAttributes (%d)", DataDesc.GetAttributeDescriptions().Num()); TSharedPtr<const FPCGProxyForGPUDataCollection> UpstreamDataCollectionInfo; if (const FName* VirtualLabel = GetVirtualPinLabelFromKernelInputPin(InKernelPin)) { TArray<FPCGTaggedData> PinInputs = InBinding->GetInputDataCollection().GetInputsByPin(*VirtualLabel); if (ensure(PinInputs.IsValidIndex(DataIndex))) { if (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(PinInputs[DataIndex].Data)) { UpstreamDataCollectionInfo = Proxy->GetGPUInfo(); } } } for (const FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptions()) { const bool bAllocated = DataDesc.IsAttributeAllocated(AttributeDesc); // If the data comes from an upstream / source buffer then look up its info. FString UniqueStringKeys; for (int32 GraphStringKey : AttributeDesc.GetUniqueStringKeys()) { UniqueStringKeys += TEXT(", "); UniqueStringKeys += FString::Format(TEXT("{0}"), { GraphStringKey }); if (const int32* UpstreamStringKey = UpstreamDataCollectionInfo ? InBinding->GetGraphToSourceBufferStringKey().Find({ UpstreamDataCollectionInfo->GetBuffer(), GraphStringKey }) : nullptr) { UniqueStringKeys += FString::Format(TEXT(" ({0})"), { *UpstreamStringKey }); } } // If attribute comes from an upstream GPU buffer, display the attribute ID in the upstream buffer. int32 SourceBufferAttributeId = INDEX_NONE; if (AttributeDesc.GetAttributeId() >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS && UpstreamDataCollectionInfo) { const int32 GraphAttributeIndex = PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId(AttributeDesc.GetAttributeId()); const int32* FoundIndex = InBinding->GetGraphAttributeToSourceBufferAttributeIndex().Find({ GraphAttributeIndex, UpstreamDataCollectionInfo->GetBuffer() }); SourceBufferAttributeId = PCGComputeHelpers::GetAttributeIdFromMetadataAttributeIndex(FoundIndex ? *FoundIndex : GraphAttributeIndex); } if (SourceBufferAttributeId == INDEX_NONE) { UE_LOGF(LogPCG, Display, "\t\t\t\tID: %d\t\tName: %ls\t\tType: %ls\t\tAllocated: %ls\t\tUniqueStringKeys%ls", AttributeDesc.GetAttributeId(), *AttributeDesc.GetAttributeKey().GetIdentifier().ToString(), *PCGKernelAttributeTypeEnum->GetDisplayNameTextByValue(static_cast<int64>(AttributeDesc.GetAttributeKey().GetType())).ToString(), bAllocated ? TEXT("true") : TEXT("false"), UniqueStringKeys.IsEmpty() ? TEXT(": ") : *UniqueStringKeys); } else { UE_LOGF(LogPCG, Display, "\t\t\t\tID: %d\t\tName: %ls\t\tType: %ls\t\tAllocated: %ls\t\tUniqueStringKeys%ls\t\tSource Buffer ID: %d", AttributeDesc.GetAttributeId(), *AttributeDesc.GetAttributeKey().GetIdentifier().ToString(), *PCGKernelAttributeTypeEnum->GetDisplayNameTextByValue(static_cast<int64>(AttributeDesc.GetAttributeKey().GetType())).ToString(), bAllocated ? TEXT("true") : TEXT("false"), UniqueStringKeys.IsEmpty() ? TEXT(": ") : *UniqueStringKeys, SourceBufferAttributeId); } } UE_LOGF(LogPCG, Display, "\t\t\tTags (%d)", DataDesc.GetTagStringKeys().Num()); FString TagStringKeys; for (int32 TagStringKey : DataDesc.GetTagStringKeys()) { TagStringKeys += TEXT(", "); TagStringKeys += FString::Format(TEXT("{0}"), { TagStringKey }); } UE_LOGF(LogPCG, Display, "\t\t\tTag String Keys%ls", *TagStringKeys); } } };
314   Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelInvocations.Num(); ++KernelIndex)
316     Объявляет — const UPCGComputeKernel* PCGKernel = Cast<UPCGComputeKernel>(KernelInvocations[KernelIndex]);
318     Если (PCGKernel && PCGKernel->GetLogDataDescriptions())
320       Объявляет — const UPCGSettings* Settings = PCGKernel->GetSettings();
322       Вызывает UE_LOGF(LogPCG, Display, "Settings: %ls", Settings ? *Settings->GetName() : TEXT("MISSINGSETTINGS"))
323       Вызывает UE_LOGF(LogPCG, Display, "Kernel: %ls", *PCGKernel->GetName())
325       Объявляет — TArray<FPCGPinProperties> InputPins;
326       Вызывает PCGKernel->GetInputPinsAndOverridablePins(InputPins)
327       Перебор — for (const FPCGPinProperties& Pin : InputPins)
329         Если (Pin.Label != NAME_None)
331           Если (const TSharedPtr<const FPCGDataCollectionDesc> DataDesc = InBinding->GetCachedKernelPinDataDesc(PCGKernel, Pin.Label, true))
333             Вызывает UE_LOGF(LogPCG, Display, "\tInput Pin: %ls (%d data)", *Pin.Label.ToString(), DataDesc->GetDataDescriptions().Num())
335             Вызывает LogDataDescription(DataDesc, FPCGKernelPin(KernelIndex, Pin.Label, true))
340       Объявляет — TArray<FPCGPinPropertiesGPU> OutputPins;
341       Вызывает PCGKernel->GetOutputPins(OutputPins)
342       Перебор — for (const FPCGPinPropertiesGPU& Pin : OutputPins)
344         Если (Pin.Label != NAME_None)
346           Если (const TSharedPtr<const FPCGDataCollectionDesc> DataDesc = InBinding->GetCachedKernelPinDataDesc(PCGKernel, Pin.Label, false))
348             Вызывает UE_LOGF(LogPCG, Display, "\tOutput Pin: %ls (%d data)", *Pin.Label.ToString(), DataDesc->GetDataDescriptions().Num())
350             Вызывает LogDataDescription(DataDesc, FPCGKernelPin(KernelIndex, Pin.Label, false))
```

<a id="sym-563863"></a>

## UPCGComputeGraph::DebugLogDataDescriptions::__anone8fc90380202

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 210 · function

```
UPCGComputeGraph::DebugLogDataDescriptions::__anone8fc90380202(const TSharedPtr<const FPCGDataCollectionDesc> InDataDesc, const FPCGKernelPin& InKernelPin)
```

Лямбда AST · строки 210–312

```
209 Захват лямбды — [this, PCGKernelAttributeTypeEnum, InBinding]
211 Если (!InDataDesc)
213   Завершает вызов без значения
216 Цикл — for (int32 DataIndex = 0; DataIndex < InDataDesc->GetDataDescriptions().Num(); ++DataIndex)
218   Объявляет — const FPCGDataDesc& DataDesc = InDataDesc->GetDataDescriptions()[DataIndex];
219   Объявляет — const FPCGDataTypeIdentifier& Type = DataDesc.GetType();
221   Вызывает UE_LOGF(LogPCG, Display, "\t\tData Index %d", DataIndex)
222   Вызывает UE_LOGF(LogPCG, Display, "\t\t\tType: %ls", *Type.ToString())
223   Вызывает UE_LOGF(LogPCG, Display, "\t\t\tNum Elements: %ls (%ls)", *DataDesc.GetElementCount().ToString(), *UEnum::GetValueAsString(DataDesc.GetElementDimension()))
225   Если (Type.IsChildOf(FPCGDataTypeInfoTexture2DSingleBase::AsId()) || Type.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
227     Вызывает UE_LOGF(LogPCG, Display, "\t\t\tFormat: %ls", *UEnum::GetValueAsString(DataDesc.GetRenderTargetFormat()))
228     Вызывает UE_LOGF(LogPCG, Display, "\t\t\tTransform: %ls", *DataDesc.GetTextureTransform().ToString())
229     Вызывает UE_LOGF(LogPCG, Display, "\t\t\tFilter: %ls", *UEnum::GetValueAsString(DataDesc.GetTextureFilter()))
230     Вызывает UE_LOGF(LogPCG, Display, "\t\t\tNumMips: %d", DataDesc.GetTextureNumMips())
232   Иначе
234     Вызывает UE_LOGF(LogPCG, Display, "\t\t\tAttributes (%d)", DataDesc.GetAttributeDescriptions().Num())
236     Объявляет — TSharedPtr<const FPCGProxyForGPUDataCollection> UpstreamDataCollectionInfo;
238     Если (const FName* VirtualLabel = GetVirtualPinLabelFromKernelInputPin(InKernelPin))
240       Объявляет — TArray<FPCGTaggedData> PinInputs = InBinding->GetInputDataCollection().GetInputsByPin(*VirtualLabel);
242       Если (ensure(PinInputs.IsValidIndex(DataIndex)))
244         Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(PinInputs[DataIndex].Data))
246           Записывает в UpstreamDataCollectionInfo значение Proxy->GetGPUInfo()
251     Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptions())
253       Объявляет — const bool bAllocated = DataDesc.IsAttributeAllocated(AttributeDesc);
256       Объявляет — FString UniqueStringKeys;
257       Перебор — for (int32 GraphStringKey : AttributeDesc.GetUniqueStringKeys())
259         Обновляет UniqueStringKeys операцией += с TEXT(", ")
260         Обновляет UniqueStringKeys операцией += с FString::Format(TEXT("{0}"), { GraphStringKey })
262         Если (const int32* UpstreamStringKey = UpstreamDataCollectionInfo ? InBinding->GetGraphToSourceBufferStringKey().Find({ UpstreamDataCollectionInfo->GetBuffer(), GraphStringKey }) : nullptr)
264           Обновляет UniqueStringKeys операцией += с FString::Format(TEXT(" ({0})"), { *UpstreamStringKey })
269       Объявляет — int32 SourceBufferAttributeId = INDEX_NONE;
271       Если (AttributeDesc.GetAttributeId() >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS && UpstreamDataCollectionInfo)
273         Объявляет — const int32 GraphAttributeIndex = PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId(AttributeDesc.GetAttributeId());
274         Объявляет — const int32* FoundIndex = InBinding->GetGraphAttributeToSourceBufferAttributeIndex().Find({ GraphAttributeIndex, UpstreamDataCollectionInfo->GetBuffer() });
276         Записывает в SourceBufferAttributeId значение PCGComputeHelpers::GetAttributeIdFromMetadataAttributeIndex(FoundIndex ? *FoundIndex : GraphAttributeIndex)
279       Если (SourceBufferAttributeId == INDEX_NONE)
281         Вызывает UE_LOGF(LogPCG, Display, "\t\t\t\tID: %d\t\tName: %ls\t\tType: %ls\t\tAllocated: %ls\t\tUniqueStringKeys%ls", AttributeDesc.GetAttributeId(), *AttributeDesc.GetAttributeKey().GetIdentifier().ToString(), *PCGKernelAttributeTypeEnum->GetDisplayNameTextByValue(static_cast<int64>(AttributeDesc.GetAttributeKey().GetType())).ToString(), bAllocated ? TEXT("true") : TEXT("false"), UniqueStringKeys.IsEmpty() ? TEXT(": ") : *UniqueStringKeys)
288       Иначе
290         Вызывает UE_LOGF(LogPCG, Display, "\t\t\t\tID: %d\t\tName: %ls\t\tType: %ls\t\tAllocated: %ls\t\tUniqueStringKeys%ls\t\tSource Buffer ID: %d", AttributeDesc.GetAttributeId(), *AttributeDesc.GetAttributeKey().GetIdentifier().ToString(), *PCGKernelAttributeTypeEnum->GetDisplayNameTextByValue(static_cast<int64>(AttributeDesc.GetAttributeKey().GetType())).ToString(), bAllocated ? TEXT("true") : TEXT("false"), UniqueStringKeys.IsEmpty() ? TEXT(": ") : *UniqueStringKeys, SourceBufferAttributeId)
300     Вызывает UE_LOGF(LogPCG, Display, "\t\t\tTags (%d)", DataDesc.GetTagStringKeys().Num())
302     Объявляет — FString TagStringKeys;
303     Перебор — for (int32 TagStringKey : DataDesc.GetTagStringKeys())
305       Обновляет TagStringKeys операцией += с TEXT(", ")
306       Обновляет TagStringKeys операцией += с FString::Format(TEXT("{0}"), { TagStringKey })
309     Вызывает UE_LOGF(LogPCG, Display, "\t\t\tTag String Keys%ls", *TagStringKeys)
```

<a id="sym-563864"></a>

## UPCGComputeGraph::GetKernelNode

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 359 · function

```
const UPCGNode * UPCGComputeGraph::GetKernelNode(const UComputeKernel * InKernel) const
```

AST · строки 359–363

```
361 Объявляет — const int FoundIndex = KernelInvocations.IndexOfByPredicate([InKernel](const TObjectPtr<UComputeKernel>& Kernel) { return Kernel.Get() == InKernel; });
362 Возвращает (FoundIndex != INDEX_NONE) ? KernelToNode[FoundIndex].Get() : nullptr
```

<a id="sym-563865"></a>

## UPCGComputeGraph::GetKernelNode::__anone8fc90380302

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 361 · function

```
UPCGComputeGraph::GetKernelNode::__anone8fc90380302(const TObjectPtr<UComputeKernel>& Kernel)
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [InKernel]
361 Возвращает Kernel.Get() == InKernel
```

<a id="sym-563866"></a>

## UPCGComputeGraph::ShouldRepeatDispatch

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 366 · function

```
bool UPCGComputeGraph::ShouldRepeatDispatch() const
```

AST · строки 366–378

```
368 Перебор — for (const UComputeKernel* Kernel : KernelInvocations)
370   Объявляет — const UPCGComputeKernel* PCGKernel = Cast<UPCGComputeKernel>(Kernel);
371   Если (PCGKernel && PCGKernel->ShouldRepeatDispatch())
373     Возвращает true
377 Возвращает false
```

<a id="sym-563867"></a>

## UPCGComputeGraph::GetRequiredExecutionGroup

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 381 · function

```
FName UPCGComputeGraph::GetRequiredExecutionGroup() const
```

AST · строки 381–395

```
383 Перебор — for (const TObjectPtr<UComputeKernel>& Kernel : KernelInvocations)
385   Если (const UPCGComputeKernel* PCGKernel = Cast<UPCGComputeKernel>(Kernel))
387     Если (PCGKernel->RequiresPostTLASBuildExecutionGroup())
389       Возвращает ComputeTaskExecutionGroup::PostTLASBuild
394 Возвращает ComputeTaskExecutionGroup::EndOfFrameUpdate
```

<a id="sym-563868"></a>

## UPCGComputeGraph::ComputeExternalPinDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 397 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGComputeGraph::ComputeExternalPinDesc(FName InVirtualLabel,UPCGDataBinding * InBinding) const
```

AST · строки 397–420

```
399 Вызывает check(InBinding)
401 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeShared();
403 Объявляет — const TArray<FPCGTaggedData> TaggedDatas = InBinding->GetInputDataCollection().GetInputsByPin(InVirtualLabel);
405 Перебор — for (const FPCGTaggedData& TaggedData : TaggedDatas)
407   Если (!TaggedData.Data || !PCGComputeHelpers::IsTypeAllowedAsInput(TaggedData.Data->GetDataTypeId()))
409     Переходит к следующей итерации — continue;
412   Объявляет — FPCGDataDesc DataDesc;
413   Если (ensure(ComputeTaggedDataPinDesc(TaggedData, InBinding, DataDesc)))
415     Вызывает OutDataDesc->GetDataDescriptionsMutable().Add(MoveTemp(DataDesc))
419 Возвращает OutDataDesc
```

<a id="sym-563869"></a>

## UPCGComputeGraph::ComputeTaggedDataPinDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.cpp, строка 422 · function

```
bool UPCGComputeGraph::ComputeTaggedDataPinDesc(const FPCGTaggedData & InTaggedData,const UPCGDataBinding * InBinding,FPCGDataDesc & OutDescription) const
```

AST · строки 422–494

```
424 Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(InTaggedData.Data))
426   Если (!Proxy->GetDescription(OutDescription))
428     Возвращает false
431   Если (TSharedPtr<const FPCGProxyForGPUDataCollection> DataGPU = Proxy->GetGPUInfo())
434     Перебор — for (FPCGKernelAttributeDesc& AttrDesc : OutDescription.GetAttributeDescriptionsMutable())
436       Объявляет — const int32 Index = PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId(AttrDesc.GetAttributeId());
437       Если (Index == INDEX_NONE)
439         Переходит к следующей итерации — continue;
443       Если (const int32* AttributeIndex = InBinding->GetSourceBufferAttributeToGraphAttributeIndex().Find(UPCGDataBinding::FSourceBufferAndAttributeIndex(DataGPU, Index)))
445         Объявляет — const int32 NewId = PCGComputeHelpers::GetAttributeIdFromMetadataAttributeIndex(*AttributeIndex);
447         Вызывает AttrDesc.SetAttributeId(NewId)
451       Если (!InBinding->GetSourceBufferToGraphStringKey().IsEmpty())
453         Объявляет — TArray<int32> GraphStringKeys;
454         Вызывает GraphStringKeys.Reserve(AttrDesc.GetUniqueStringKeys().Num())
455         Объявляет — bool bStringKeyRemapped = false;
457         Перебор — for (int32 SourceStringKey : AttrDesc.GetUniqueStringKeys())
459           Если (const int32* GraphStringKey = InBinding->GetSourceBufferToGraphStringKey().Find({ DataGPU->GetBuffer(), SourceStringKey }))
462             Вызывает GraphStringKeys.AddUnique(*GraphStringKey)
463             Записывает в bStringKeyRemapped значение true
465           Иначе
467             Вызывает GraphStringKeys.AddUnique(SourceStringKey)
471         Если (bStringKeyRemapped)
473           Вызывает AttrDesc.SetStringKeys(GraphStringKeys)
479   Перебор — for (const FString& Tag : InTaggedData.Tags)
481     Объявляет — const int32 Key = InBinding->GetStringTable().IndexOfByKey(Tag);
482     Если (ensure(Key != INDEX_NONE))
484       Вызывает OutDescription.AddUniqueTagStringKey(Key)
488 Иначе
490   Записывает в OutDescription значение FPCGDataDesc(InTaggedData, InBinding)
493 Возвращает true
```

<a id="sym-563870"></a>

## UPCGComputeGraph::OnKernelCompilationComplete

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 29 · prototype

```
void UPCGComputeGraph::OnKernelCompilationComplete(int32 InKernelIndex,FComputeKernelCompileResults const & InCompileResults)
```

[Разбор связанной реализации](symbols-0564.md#sym-563853)

Комментарий исходника

```
~Begin UComputeGraph interface
```

<a id="sym-563871"></a>

## UPCGComputeGraph::GetStaticAttributeTable

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 33 · function

```
const FPCGKernelAttributeTable & UPCGComputeGraph::GetStaticAttributeTable() const
```

Границы Ctags · строки 33–33

```
33 Возвращает StaticAttributeTable
```

<a id="sym-563872"></a>

## UPCGComputeGraph::GetStaticDataLabelsTable

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 36 · function

```
const TMap<int32,FPCGPinDataLabels> & UPCGComputeGraph::GetStaticDataLabelsTable() const
```

Границы Ctags · строки 36–36

```
36 Возвращает StaticDataLabelsTable
```

<a id="sym-563873"></a>

## UPCGComputeGraph::GetStaticStringTable

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 39 · function

```
const TArray<FString> & UPCGComputeGraph::GetStaticStringTable() const
```

Границы Ctags · строки 39–39

```
39 Возвращает StringTable
```

<a id="sym-563874"></a>

## UPCGComputeGraph::ComputeKernelBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 49 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGComputeGraph::ComputeKernelBindingDataDesc(int32 InBindingIndex,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563855)

Комментарий исходника

```
Computes a description of the data produced/consumed by a binding in the graph.

In compute graph, a binding is a single function that is exposed to a kernel.
In PCG, a pin is a data interface (multiple incident edges on an input pin will be merged using a DI).

A pin will have many bindings, but we arbitrarily use the first binding index to uniquely represent a pin.
```

<a id="sym-563875"></a>

## UPCGComputeGraph::GetBindingIndex

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 52 · prototype

```
int32 UPCGComputeGraph::GetBindingIndex(const FPCGKernelPin & InKernelPin) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563856)

Комментарий исходника

```
Get the first binding index, which uniquely identifies a kernel pin to the compute graph.
```

<a id="sym-563876"></a>

## UPCGComputeGraph::GetVirtualPinLabelFromKernelInputPin

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 55 · function

```
const FName * UPCGComputeGraph::GetVirtualPinLabelFromKernelInputPin(const FPCGKernelPin & InKernelPin) const
```

Возвращает результат KernelPinToVirtualPinLabel.Find с аргументами InKernelPin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает KernelPinToVirtualPinLabel.Find(InKernelPin)
```

<a id="sym-563877"></a>

## UPCGComputeGraph::GetVirtualInputPinType

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 58 · function

```
const FPCGDataTypeIdentifier * UPCGComputeGraph::GetVirtualInputPinType(FName InVirtualInputPinLabel) const
```

Возвращает результат VirtualInputPinToType.Find с аргументами InVirtualInputPinLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает VirtualInputPinToType.Find(InVirtualInputPinLabel)
```

<a id="sym-563878"></a>

## UPCGComputeGraph::GetKernelPins

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 61 · prototype

```
void UPCGComputeGraph::GetKernelPins(TArray<FPCGKernelPin> & OutKernelPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563857)

Комментарий исходника

```
Populates an array with all of the kernel pins in the compute graph.
```

<a id="sym-563879"></a>

## UPCGComputeGraph::GetNumKernels

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 63 · prototype

```
int32 UPCGComputeGraph::GetNumKernels() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563858)

<a id="sym-563880"></a>

## UPCGComputeGraph::GetKernel

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 64 · prototype

```
const UComputeKernel * UPCGComputeGraph::GetKernel(int32 InKernelIndex) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563859)

<a id="sym-563881"></a>

## UPCGComputeGraph::AreGraphSettingsValid

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 67 · prototype

```
bool UPCGComputeGraph::AreGraphSettingsValid(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563860)

Комментарий исходника

```
Validates and logs information about the graph known at compile time.
```

<a id="sym-563882"></a>

## UPCGComputeGraph::IsGraphDataValid

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 70 · prototype

```
bool UPCGComputeGraph::IsGraphDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext=nullptr) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563861)

Комментарий исходника

```
Validates and logs information about incoming data to the compute graph.
```

<a id="sym-563883"></a>

## UPCGComputeGraph::DebugLogDataDescriptions

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 73 · prototype

```
void UPCGComputeGraph::DebugLogDataDescriptions(const UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563862)

Комментарий исходника

```
Logs detailed data descriptions for all the kernels in the compute graph.
```

<a id="sym-563884"></a>

## UPCGComputeGraph::GetKernelNode

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 75 · prototype

```
const UPCGNode * UPCGComputeGraph::GetKernelNode(const UComputeKernel * InKernel) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563864)

<a id="sym-563885"></a>

## UPCGComputeGraph::ShouldRepeatDispatch

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 79 · prototype

```
bool UPCGComputeGraph::ShouldRepeatDispatch() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563866)

Комментарий исходника

```
Whether to repeatedly dispatch every frame. Helpful for profiling.
```

<a id="sym-563886"></a>

## UPCGComputeGraph::GetRequiredExecutionGroup

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 83 · prototype

```
FName UPCGComputeGraph::GetRequiredExecutionGroup() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563867)

Комментарий исходника

```
Returns the execution group required by this compute graph based on its kernels' requirements.
```

<a id="sym-563887"></a>

## UPCGComputeGraph::ComputeExternalPinDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 87 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGComputeGraph::ComputeExternalPinDesc(FName InVirtualLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563868)

Комментарий исходника

```
Compute the data description on a pin external to the compute graph.
```

<a id="sym-563888"></a>

## UPCGComputeGraph::ComputeTaggedDataPinDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeGraph.h, строка 90 · prototype

```
bool UPCGComputeGraph::ComputeTaggedDataPinDesc(const FPCGTaggedData & InTaggedData,const UPCGDataBinding * InBinding,FPCGDataDesc & OutDescription) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563869)

Комментарий исходника

```
Compute the data description of a tagged data.
```

<a id="sym-563889"></a>

## PCGComputeKernel::GetDefaultAdditionalSourcePaths

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 45 · function

```
TConstArrayView<FSoftObjectPath> PCGComputeKernel::GetDefaultAdditionalSourcePaths()
```

Возвращает результат MakeArrayView с аргументами DefaultAdditionalSourcePaths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает MakeArrayView(DefaultAdditionalSourcePaths)
```

<a id="sym-563890"></a>

## UPCGComputeKernel::Initialize

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 52 · function

```
void UPCGComputeKernel::Initialize(const FPCGComputeKernelParams & InParams)
```

AST · строки 52–90

```
54 Записывает в ResolvedSettings значение InParams.Settings
55 Записывает в SettingsPath значение ResolvedSettings
57 Записывает в ResolvedNode значение InParams.Node
58 Записывает в NodePath значение ResolvedNode
60 Если (InParams.bLogDescriptions)
62   Обновляет PCGKernelFlags операцией |= с EPCGComputeKernelFlags::LogDataDescriptions
65 Если (InParams.bRequiresOverridableParams && ResolvedSettings)
68   Перебор — for (const FPCGSettingsOverridableParam& OverridableParam : ResolvedSettings->OverridableParams())
70     Если (OverridableParam.bSupportsGPU)
72       Объявляет — FPCGKernelOverridableParam& KernelOverridableParam = CachedOverridableParams.Emplace_GetRef();
73       Записывает в KernelOverridableParam.Label значение OverridableParam.Label
74       Записывает в KernelOverridableParam.PropertiesNames значение OverridableParam.PropertiesNames
75       Записывает в KernelOverridableParam.bRequiresGPUReadback значение OverridableParam.bRequiresGPUReadback
76       Записывает в KernelOverridableParam.bIsPropertyOverriddenByPin значение ResolvedSettings->IsPropertyOverriddenByPin(OverridableParam.PropertiesNames)
77       Записывает в KernelOverridableParam.UnderlyingType значение OverridableParam.UnderlyingType
82 Записывает в bInitialized значение true
84 Вызывает InitializeInternal()
86 Если (!PerformStaticValidation())
88   Обновляет PCGKernelFlags операцией |= с EPCGComputeKernelFlags::HasStaticValidationErrors
```

<a id="sym-563891"></a>

## UPCGComputeKernel::GetSettings

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 93 · function

```
const UPCGSettings * UPCGComputeKernel::GetSettings() const
```

AST · строки 93–102

```
95 Если (!ResolvedSettings)
97   Объявляет — FGCScopeGuard Guard;
98   Записывает в ResolvedSettings значение SettingsPath.Get()
101 Возвращает ResolvedSettings
```

<a id="sym-563892"></a>

## UPCGComputeKernel::GetNode

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 104 · function

```
const UPCGNode * UPCGComputeKernel::GetNode() const
```

AST · строки 104–113

```
106 Если (!ResolvedNode)
108   Объявляет — FGCScopeGuard Guard;
109   Записывает в ResolvedNode значение NodePath.Get()
112 Возвращает ResolvedNode
```

<a id="sym-563893"></a>

## UPCGComputeKernel::RequiresPostTLASBuildExecutionGroup

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 115 · function

```
bool UPCGComputeKernel::RequiresPostTLASBuildExecutionGroup() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-563894"></a>

## UPCGComputeKernel::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 120 · function

```
void UPCGComputeKernel::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 120–127

```
122 Вызывает Super::AddReferencedObjects(InThis, Collector)
124 Объявляет — UPCGComputeKernel* This = CastChecked<UPCGComputeKernel>(InThis);
125 Вызывает Collector.AddReferencedObject(This->ResolvedSettings)
126 Вызывает Collector.AddReferencedObject(This->ResolvedNode)
```

<a id="sym-563895"></a>

## UPCGComputeKernel::AreKernelSettingsValid

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 129 · function

```
bool UPCGComputeKernel::AreKernelSettingsValid(FPCGContext * InContext) const
```

AST · строки 129–156

```
131 Если (!bInitialized)
133   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), LOCTEXT("UninitializeKernel", "Kernel was not initialized during compilation. Make sure to call Initialize() when creating your kernels."))
134   Возвращает false
137 Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
138   Перебор — for (const FPCGKernelLogEntry& StaticLogEntry : StaticLogEntries)
140     Если (StaticLogEntry.Verbosity == EPCGKernelLogVerbosity::Error)
142       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), StaticLogEntry.Message)
144     Иначе
144       Если (StaticLogEntry.Verbosity == EPCGKernelLogVerbosity::Warning)
146         Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, GetSettings(), StaticLogEntry.Message)
148       Иначе
150         Вызывает ensure(false)
155 Возвращает !HasStaticValidationErrors()
```

<a id="sym-563896"></a>

## UPCGComputeKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 158 · function

```
bool UPCGComputeKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

AST · строки 158–226

```
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComputeKernel::IsKernelDataValid)
162 Если (!InDataBinding)
164   Возвращает true
167 Объявляет — const UPCGSettings* Settings = CastChecked<UPCGSettings>(GetSettings());
168 Объявляет — const UPCGNode* Node = GetNode();
170 Если (InDataBinding && Node)
172   Объявляет — TArray<FPCGPinPropertiesGPU> OutputPins;
173   Вызывает GetOutputPins(OutputPins)
175   Перебор — for (const FPCGPinPropertiesGPU& Pin : OutputPins)
178     Если (Pin.PropertiesGPU.InitializationMode == EPCGPinInitMode::FromInputPins && Pin.PropertiesGPU.DataCountMode == EPCGDataCountMode::FromInputData && Pin.PropertiesGPU.DataMultiplicity == EPCGDataMultiplicity::Pairwise)
182       Объявляет — uint32 NumData = -1;
184       Перебор — for (FName InitPin : Pin.PropertiesGPU.PinsToInititalizeFrom)
189         Если (Node->GetInputPin(InitPin))
191           Если (const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InDataBinding->GetCachedKernelPinDataDesc(this, InitPin, /*bIsInputPin=*/true))
193             Объявляет — const uint32 InputNumData = InputDesc->GetDataDescriptions().Num();
196             Если (InputNumData > 1)
198               Если (NumData == -1)
200                 Записывает в NumData значение InputNumData
202               Иначе
202                 Если (InputNumData != NumData)
204                   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("NumDataMismatch", "Number of data found on input pin '{0}' ({1}), mismatches with number of data found on another input pin ({2}). Pairwise data multiplicity only supports N:N, 1:N and N:1 operation."), FText::FromName(InitPin), InputNumData, NumData))
210                   Возвращает false
213             Иначе
213               Если (InputNumData == 0)
216                 Выходит из ближайшего цикла или switch — break;
225 Возвращает true
```

<a id="sym-563897"></a>

## UPCGComputeKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 229 · function

```
bool UPCGComputeKernel::IsKernelDataValid(FPCGContext * InContext) const
```

AST · строки 229–238

```
231 Объявляет — const UPCGDataBinding* DataBinding = nullptr;
232 Если (InContext && InContext->IsComputeContext())
234   Записывает в DataBinding значение static_cast<FPCGComputeGraphContext*>(InContext)->DataBinding.Get()
237 Возвращает IsKernelDataValid(DataBinding, InContext)
```

<a id="sym-563898"></a>

## UPCGComputeKernel::GetCookedSource

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 241 · function

```
FString UPCGComputeKernel::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

AST · строки 241–246

```
243 Объявляет — FString SourceFile;
244 Вызывает ensure(LoadShaderSourceFile(GetSourceFilePath(), EShaderPlatform::SP_PCD3D_SM5, &SourceFile, nullptr))
245 Возвращает SourceFile
```

<a id="sym-563899"></a>

## UPCGComputeKernel::GatherAdditionalSources

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 248 · function

```
void UPCGComputeKernel::GatherAdditionalSources(TArray<TObjectPtr<UComputeSource>> & OutAdditionalSources) const
```

AST · строки 248–263

```
250 Перебор — for (const FSoftObjectPath& AdditionalSourcePath : PCGComputeKernel::DefaultAdditionalSourcePaths)
252   Объявляет — UPCGComputeSource* AdditionalSource = Cast<UPCGComputeSource>(AdditionalSourcePath.ResolveObject());
254   Если (ensure(AdditionalSource))
256     Вызывает OutAdditionalSources.Add(AdditionalSource)
258   Иначе
260     Вызывает UE_LOGF(LogPCG, Error, "Default additional compute source '%ls' could not be resolved for kernel '%ls'.", *AdditionalSourcePath.ToString(), *GetName())
```

<a id="sym-563900"></a>

## UPCGComputeKernel::CreateKernelParamsDataInterface

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 265 · function

```
void UPCGComputeKernel::CreateKernelParamsDataInterface(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & InOutDataInterfaces) const
```

AST · строки 265–284

```
267 Если (CachedOverridableParams.IsEmpty())
269   Завершает вызов без значения
273 Объявляет — const bool bAlreadyHasKernelParamsDI = InOutDataInterfaces.ContainsByPredicate([](const TObjectPtr<UComputeDataInterface>& DataInterface) { return DataInterface && DataInterface->IsA<UPCGKernelParamsDataInterface>(); });
278 Если (!bAlreadyHasKernelParamsDI)
280   Объявляет — TObjectPtr<UPCGKernelParamsDataInterface> KernelParamsDI = InOutContext.NewObject_AnyThread<UPCGKernelParamsDataInterface>(InObjectOuter);
281   Вызывает KernelParamsDI->SetProducerKernel(this)
282   Вызывает InOutDataInterfaces.Add(KernelParamsDI)
```

<a id="sym-563901"></a>

## UPCGComputeKernel::CreateKernelParamsDataInterface::__anon4216f6870102

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 274 · function

```
UPCGComputeKernel::CreateKernelParamsDataInterface::__anon4216f6870102(const TObjectPtr<UComputeDataInterface>& DataInterface)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — []
275 Возвращает DataInterface && DataInterface->IsA<UPCGKernelParamsDataInterface>()
```

<a id="sym-563902"></a>

## UPCGComputeKernel::SplitGraphAtInput

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 286 · function

```
bool UPCGComputeKernel::SplitGraphAtInput(FName InPinLabel) const
```

AST · строки 286–297

```
288 Перебор — for (const FPCGKernelOverridableParam& OverridableParam : CachedOverridableParams)
290   Если (OverridableParam.bRequiresGPUReadback && OverridableParam.Label == InPinLabel)
292     Возвращает true
296 Возвращает false
```

<a id="sym-563903"></a>

## UPCGComputeKernel::CreateOutputPinDataInterface

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 299 · function

```
UPCGComputeDataInterface * UPCGComputeKernel::CreateOutputPinDataInterface(const PCGComputeHelpers::FCreateDataInterfaceParams & InParams) const
```

Возвращает результат PCGComputeHelpers::CreateOutputPinDataInterface с аргументами InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает PCGComputeHelpers::CreateOutputPinDataInterface(InParams)
```

<a id="sym-563904"></a>

## UPCGComputeKernel::ComputeDataDescFromPinProperties

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 305 · function

```
void UPCGComputeKernel::ComputeDataDescFromPinProperties(const FPCGPinPropertiesGPU & OutputPinProps,const TArrayView<const FPCGPinProperties> & InInputPinProps,UPCGDataBinding * InBinding,TSharedPtr<FPCGDataCollectionDesc> OutPinDesc) const
```

AST · строки 305–704

```
307 Вызывает check(InBinding)
309 Объявляет — const FPCGPinPropertiesGPUStruct& Props = OutputPinProps.PropertiesGPU;
311 Объявляет — const int32 MaximumOutputDataCount = PCGComputeHelpers::GetMaxOutputDataCount(OutputPinProps.AllowedTypes);
313 Если (Props.InitializationMode == EPCGPinInitMode::FromInputPins)
315   Объявляет — TArray<FName> InitPins;
316   Объявляет — TArray<TSharedPtr<const FPCGDataCollectionDesc>> InputDescs;
318   Перебор — for (FName PinToInitFrom : Props.PinsToInititalizeFrom)
320     Если (const FPCGPinProperties* InputPinProps = InInputPinProps.FindByPredicate([PinToInitFrom](const FPCGPinProperties& InProps) { return InProps.Label == PinToInitFrom; }))
322       Вызывает InitPins.Emplace(PinToInitFrom)
324       Объявляет — const FPCGKernelPin KernelPin(KernelIndex, PinToInitFrom, /*bIsInput=*/true);
325       Объявляет — TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InBinding->ComputeKernelPinDataDesc(KernelPin);
327       Вызывает InputDescs.Add(InputDesc)
331   Объявляет — const int NumInitPins = InitPins.Num();
332   Вызывает check(NumInitPins == InputDescs.Num())
335   Объявляет — auto AddAttributesFromData = [](const FPCGDataDesc& InDataDesc, FPCGDataDesc& OutDataDesc) { TArray<FPCGKernelAttributeDesc>& OutAttributeDescs = OutDataDesc.GetAttributeDescriptionsMutable(); for (const FPCGKernelAttributeDesc& InAttrDesc : InDataDesc.GetAttributeDescriptions()) { if (InAttrDesc.GetAttributeId() >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS && !OutAttributeDescs.ContainsByPredicate([InAttrDesc](const FPCGKernelAttributeDesc& OutAttrDesc) { // Note: We shouldn't need to check for uniqueness of attr Index, since attributes should all have unique index via // the GlobalAttributeLookupTable return InAttrDesc.GetAttributeKey().GetIdentifier() == OutAttrDesc.GetAttributeKey().GetIdentifier(); })) { OutAttributeDescs.Emplace(InAttrDesc); } } };
355   Объявляет — auto AddDataPairwise = [&](int MaxDataCount) { for (int DataIndex = 0; DataIndex < MaxDataCount; ++DataIndex) { FIntVector4 InitialNumElements = FIntVector4::ZeroValue; // Total number of elements computed for this data index. // If the element count is a product, we have to start at 1 instead of 0 or we'll end up with 0! if (Props.ElementMultiplicity == EPCGElementMultiplicity::Product && NumInitPins > 0) { const EPCGElementDimension ElementDimension = PCGComputeHelpers::GetElementDimension(OutputPinProps.AllowedTypes); if (ElementDimension == EPCGElementDimension::One) { InitialNumElements.X = 1; } else if (ElementDimension == EPCGElementDimension::Two) { InitialNumElements.X = 1; InitialNumElements.Y = 1; } else if (ElementDimension == EPCGElementDimension::Three) { InitialNumElements.X = 1; InitialNumElements.Y = 1; InitialNumElements.Z = 1; } else if (ElementDimension == EPCGElementDimension::Four) { InitialNumElements.X = 1; InitialNumElements.Y = 1; InitialNumElements.Z = 1; InitialNumElements.W = 1; } } FPCGDataDesc& DataDesc = OutPinDesc->GetDataDescriptionsMutable().Emplace_GetRef(OutputPinProps.AllowedTypes, InitialNumElements); // For each data index, loop over all the pins and create the uber-data. for (int InputPinIndex = 0; InputPinIndex < NumInitPins; ++InputPinIndex) { const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InputDescs[InputPinIndex]; int ClampedDataIndex = DataIndex; // If this pin does not have the same number of data, clamp it to the last data. if (DataIndex >= InputDesc->GetDataDescriptions().Num()) { ClampedDataIndex = InputDesc->GetDataDescriptions().Num() - 1; } const FPCGDataDesc& InputDataDesc = InputDesc->GetDataDescriptions().IsValidIndex(ClampedDataIndex) ? InputDesc->GetDataDescriptions()[ClampedDataIndex] : FPCGDataDesc(FPCGDataTypeIdentifier{EPCGDataType::Any}, 0); const EPCGElementDimension SourceDimension = InputDataDesc.GetElementDimension(); if (Props.ElementCountMode == EPCGElementCountMode::FromInputData) { DataDesc.CombineElementCount(InputDataDesc, Props.ElementMultiplicity); } else if (Props.ElementCountMode == EPCGElementCountMode::Fixed) { const EPCGElementDimension ElementDimension = PCGComputeHelpers::GetElementDimension(OutputPinProps.AllowedTypes); if (ElementDimension == EPCGElementDimension::One) { DataDesc.AddElementCount(Props.ElementCount); } else if (ElementDimension == EPCGElementDimension::Two) { DataDesc.AddElementCount(Props.NumElements2D); } else { // Not supported yet. checkNoEntry(); } } else { checkNoEntry(); } if (Props.AttributeInheritanceMode == EPCGAttributeInheritanceMode::CopyAttributeSetup) { AddAttributesFromData(InputDataDesc, DataDesc); } // Add unique tags from this data. for (const int32 TagStringKey : InputDataDesc.GetTagStringKeys()) { DataDesc.AddUniqueTagStringKey(TagStringKey); } DataDesc.AllocateProperties(InputDataDesc.GetAllocatedProperties()); } } };
451   Если (Props.DataCountMode == EPCGDataCountMode::FromInputData)
454     Если (NumInitPins == 1)
456       Перебор — for (const FPCGDataDesc& InputDataDesc : InputDescs[0]->GetDataDescriptions())
458         Объявляет — FPCGDataDesc& DataDesc = OutPinDesc->GetDataDescriptionsMutable().Emplace_GetRef(OutputPinProps.AllowedTypes, /*InitialElementCount=*/0);
459         Вызывает DataDesc.CombineElementCount(InputDataDesc, EPCGElementMultiplicity::Sum)
461         Если (Props.AttributeInheritanceMode == EPCGAttributeInheritanceMode::CopyAttributeSetup)
463           Вызывает AddAttributesFromData(InputDataDesc, DataDesc)
466         Вызывает DataDesc.SetTagStringKeys(InputDataDesc.GetTagStringKeys())
467         Вызывает DataDesc.AllocateProperties(InputDataDesc.GetAllocatedProperties())
469         Если (OutPinDesc->GetDataDescriptions().Num() >= MaximumOutputDataCount)
471           Выходит из ближайшего цикла или switch — break;
476     Иначе
476       Если (Props.DataMultiplicity == EPCGDataMultiplicity::CartesianProduct)
478         Объявляет — bool bDone = false;
480         Цикл — for (int InputPinIndex = 0; InputPinIndex < NumInitPins && !bDone; ++InputPinIndex)
482           Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InputDescs[InputPinIndex];
484           Цикл — for (int OtherInputPinIndex = InputPinIndex + 1; OtherInputPinIndex < NumInitPins && !bDone; ++OtherInputPinIndex)
486             Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> OtherInputDesc = InputDescs[OtherInputPinIndex];
488             Перебор — for (const FPCGDataDesc& InputDataDesc : InputDesc->GetDataDescriptions())
490               Перебор — for (const FPCGDataDesc& OtherInputDataDesc : OtherInputDesc->GetDataDescriptions())
492                 Объявляет — FPCGDataDesc& DataDesc = OutPinDesc->GetDataDescriptionsMutable().Emplace_GetRef(OutputPinProps.AllowedTypes, /*InitialElementCount=*/0);
494                 Если (Props.ElementCountMode == EPCGElementCountMode::FromInputData)
496                   Вызывает DataDesc.CombineElementCount(FPCGDataDesc::CombineElementCount(InputDataDesc, OtherInputDataDesc, Props.ElementMultiplicity), EPCGElementMultiplicity::Sum)
498                 Иначе
498                   Если (Props.ElementCountMode == EPCGElementCountMode::Fixed)
500                     Объявляет — const EPCGElementDimension ElementDimension = PCGComputeHelpers::GetElementDimension(OutputPinProps.AllowedTypes);
502                     Если (ElementDimension == EPCGElementDimension::One)
504                       Вызывает DataDesc.AddElementCount(Props.ElementCount)
506                     Иначе
506                       Если (ElementDimension == EPCGElementDimension::Two)
508                         Вызывает DataDesc.AddElementCount(Props.NumElements2D)
510                       Иначе
513                         Вызывает checkNoEntry()
516                   Иначе
518                     Вызывает checkNoEntry()
521                 Если (Props.AttributeInheritanceMode == EPCGAttributeInheritanceMode::CopyAttributeSetup)
523                   Вызывает AddAttributesFromData(InputDataDesc, DataDesc)
524                   Вызывает AddAttributesFromData(OtherInputDataDesc, DataDesc)
528                 Перебор — for (const int32 TagStringKey : InputDataDesc.GetTagStringKeys())
530                   Вызывает DataDesc.AddUniqueTagStringKey(TagStringKey)
533                 Перебор — for (const int32 TagStringKey : OtherInputDataDesc.GetTagStringKeys())
535                   Вызывает DataDesc.AddUniqueTagStringKey(TagStringKey)
538                 Вызывает DataDesc.AllocateProperties(InputDataDesc.GetAllocatedProperties() | OtherInputDataDesc.GetAllocatedProperties())
540                 Записывает в bDone значение OutPinDesc->GetDataDescriptions().Num() >= MaximumOutputDataCount
541                 Если (bDone)
543                   Выходит из ближайшего цикла или switch — break;
547               Если (bDone)
549                 Выходит из ближайшего цикла или switch — break;
556       Иначе
556         Если (Props.DataMultiplicity == EPCGDataMultiplicity::Pairwise)
558           Объявляет — int MaxDataCount = 0;
561           Цикл — for (int I = 0; I < NumInitPins; ++I)
563             Объявляет — const int DataCount = InputDescs[I]->GetDataDescriptions().Num();
566             Если (DataCount == 0)
568               Записывает в MaxDataCount значение 0
569               Выходит из ближайшего цикла или switch — break;
572             Записывает в MaxDataCount значение FMath::Max(MaxDataCount, DataCount)
575           Вызывает AddDataPairwise(FMath::Min(MaxDataCount, MaximumOutputDataCount))
577         Иначе
579           Вызывает checkNoEntry()
582   Иначе
582     Если (Props.DataCountMode == EPCGDataCountMode::Fixed)
584       Вызывает AddDataPairwise(FMath::Min(Props.DataCount, MaximumOutputDataCount))
586     Иначе
588       Вызывает checkNoEntry()
592   Объявляет — const uint32 Multiplier = OutputPinProps.GetElementCountMultiplier();
593   Перебор — for (FPCGDataDesc& Desc : OutPinDesc->GetDataDescriptionsMutable())
595     Вызывает Desc.ScaleElementCount(Multiplier)
598   Если (OutputPinProps.AllowedTypes.IsChildOf(EPCGDataType::BaseTexture) || OutputPinProps.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
601     Вызывает ensure(MaximumOutputDataCount == 1)
602     Объявляет — const FPCGDataDesc* InputDesc = (!InputDescs.IsEmpty() && InputDescs[0] && !InputDescs[0]->GetDataDescriptions().IsEmpty()) ? &InputDescs[0]->GetDataDescriptions()[0] : nullptr;
604     Если (OutputPinProps.PropertiesGPU.TextureFormatInheritanceMode == EPCGPropertyInheritanceMode::FromInput && InputDesc)
606       Вызывает OutPinDesc->SetRenderTargetFormatForAllData(InputDesc->GetRenderTargetFormat())
608     Иначе
610       Вызывает OutPinDesc->SetRenderTargetFormatForAllData(OutputPinProps.PropertiesGPU.TextureFormat)
613     Если (OutputPinProps.PropertiesGPU.TextureFilterInheritanceMode == EPCGPropertyInheritanceMode::FromInput && InputDesc)
615       Вызывает OutPinDesc->SetTextureFilterForAllData(InputDesc->GetTextureFilter())
617     Иначе
619       Вызывает OutPinDesc->SetTextureFilterForAllData(OutputPinProps.PropertiesGPU.TextureFilter)
622     Если (OutputPinProps.PropertiesGPU.TextureArraySizeInheritanceMode == EPCGPropertyInheritanceMode::FromInput && InputDesc)
624       Вызывает OutPinDesc->SetTextureArraySizeForAllData(InputDesc->GetTextureArraySize())
626     Иначе
628       Вызывает OutPinDesc->SetTextureArraySizeForAllData(OutputPinProps.PropertiesGPU.TextureArraySize)
631     Если (OutputPinProps.PropertiesGPU.TextureTransformInheritanceMode == EPCGPropertyInheritanceMode::FromInput && InputDesc)
633       Вызывает OutPinDesc->SetTextureTransformForAllData(InputDesc->GetTextureTransform())
635     Иначе
635       Если (!OutputPinProps.PropertiesGPU.bInitializeTextureTransformFromGenerationVolume && OutputPinProps.PropertiesGPU.TextureTransformInheritanceMode == EPCGPropertyInheritanceMode::Custom)
637         Вызывает OutPinDesc->SetTextureTransformForAllData(OutputPinProps.PropertiesGPU.TextureTransform)
639       Иначе
641         Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
642         Если (FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr)
644           Вызывает OutPinDesc->SetTextureTransformForAllData(UPCGTexture2DBaseData::ComputeTransform(Context->ExecutionSource.Get()))
649 Иначе
649   Если (Props.InitializationMode == EPCGPinInitMode::Custom)
651     Объявляет — TArray<FPCGDataDesc>& DataDescriptions = OutPinDesc->GetDataDescriptionsMutable();
653     Объявляет — const int32 DataCount = FMath::Min(Props.DataCount, MaximumOutputDataCount);
655     Цикл — for (int I = 0; I < DataCount; ++I)
657       Объявляет — FPCGDataDesc* DataDesc = nullptr;
659       Объявляет — const EPCGElementDimension ElementDimension = PCGComputeHelpers::GetElementDimension(OutputPinProps.AllowedTypes);
661       Если (ElementDimension == EPCGElementDimension::One)
663         Записывает в DataDesc значение &OutPinDesc->GetDataDescriptionsMutable().Emplace_GetRef(OutputPinProps.AllowedTypes, Props.ElementCount)
665       Иначе
665         Если (ElementDimension == EPCGElementDimension::Two)
667           Записывает в DataDesc значение &OutPinDesc->GetDataDescriptionsMutable().Emplace_GetRef(OutputPinProps.AllowedTypes, Props.NumElements2D)
669         Иначе
669           Если (ElementDimension == EPCGElementDimension::Three && OutputPinProps.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
671             Записывает в DataDesc значение &OutPinDesc->GetDataDescriptionsMutable().Emplace_GetRef(OutputPinProps.AllowedTypes, FIntVector3(Props.NumElements2D.X, Props.NumElements2D.Y, Props.TextureArraySize))
673           Иначе
676             Вызывает checkNoEntry()
680     Если (OutputPinProps.AllowedTypes.IsChildOf(EPCGDataType::BaseTexture) || OutputPinProps.AllowedTypes.IsChildOf(FPCGDataTypeInfoTexture2DArray::AsId()))
682       Вызывает OutPinDesc->SetRenderTargetFormatForAllData(OutputPinProps.PropertiesGPU.TextureFormat)
683       Вызывает OutPinDesc->SetTextureFilterForAllData(OutputPinProps.PropertiesGPU.TextureFilter)
684       Вызывает OutPinDesc->SetTextureArraySizeForAllData(OutputPinProps.PropertiesGPU.TextureArraySize)
686       Если (OutputPinProps.PropertiesGPU.bInitializeTextureTransformFromGenerationVolume)
688         Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
689         Если (FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr)
691           Вызывает OutPinDesc->SetTextureTransformForAllData(UPCGTexture2DBaseData::ComputeTransform(Context->ExecutionSource.Get()))
694       Иначе
696         Вызывает OutPinDesc->SetTextureTransformForAllData(OutputPinProps.PropertiesGPU.TextureTransform)
700   Иначе
702     Вызывает checkNoEntry()
```

<a id="sym-563905"></a>

## UPCGComputeKernel::ComputeDataDescFromPinProperties::__anon4216f6870202

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 320 · function

```
UPCGComputeKernel::ComputeDataDescFromPinProperties::__anon4216f6870202(const FPCGPinProperties& InProps)
```

Лямбда AST · строки 320–320

```
320 Захват лямбды — [PinToInitFrom]
320 Возвращает InProps.Label == PinToInitFrom
```

<a id="sym-563906"></a>

## UPCGComputeKernel::ComputeDataDescFromPinProperties::__anon4216f6870302

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 336 · function

```
UPCGComputeKernel::ComputeDataDescFromPinProperties::__anon4216f6870302(const FPCGDataDesc& InDataDesc, FPCGDataDesc& OutDataDesc)
```

Лямбда AST · строки 336–352

```
335 Захват лямбды — []
337 Объявляет — TArray<FPCGKernelAttributeDesc>& OutAttributeDescs = OutDataDesc.GetAttributeDescriptionsMutable();
339 Перебор — for (const FPCGKernelAttributeDesc& InAttrDesc : InDataDesc.GetAttributeDescriptions())
341   Если (InAttrDesc.GetAttributeId() >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS && !OutAttributeDescs.ContainsByPredicate([InAttrDesc](const FPCGKernelAttributeDesc& OutAttrDesc) { // Note: We shouldn't need to check for uniqueness of attr Index, since attributes should all have unique index via // the GlobalAttributeLookupTable return InAttrDesc.GetAttributeKey().GetIdentifier() == OutAttrDesc.GetAttributeKey().GetIdentifier(); }))
349     Вызывает OutAttributeDescs.Emplace(InAttrDesc)
```

<a id="sym-563907"></a>

## UPCGComputeKernel::ComputeDataDescFromPinProperties::__anon4216f6870302::__anon4216f6870402

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 343 · function

```
UPCGComputeKernel::ComputeDataDescFromPinProperties::__anon4216f6870302::__anon4216f6870402(const FPCGKernelAttributeDesc& OutAttrDesc)
```

Лямбда AST · строки 343–347

```
342 Захват лямбды — [InAttrDesc]
346 Возвращает InAttrDesc.GetAttributeKey().GetIdentifier() == OutAttrDesc.GetAttributeKey().GetIdentifier()
```

<a id="sym-563908"></a>

## UPCGComputeKernel::ComputeDataDescFromPinProperties::__anon4216f6870502

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 356 · function

```
UPCGComputeKernel::ComputeDataDescFromPinProperties::__anon4216f6870502(int MaxDataCount)
```

Лямбда AST · строки 356–449

```
355 Захват лямбды — [&]
357 Цикл — for (int DataIndex = 0; DataIndex < MaxDataCount; ++DataIndex)
359   Объявляет — FIntVector4 InitialNumElements = FIntVector4::ZeroValue;
362   Если (Props.ElementMultiplicity == EPCGElementMultiplicity::Product && NumInitPins > 0)
364     Объявляет — const EPCGElementDimension ElementDimension = PCGComputeHelpers::GetElementDimension(OutputPinProps.AllowedTypes);
366     Если (ElementDimension == EPCGElementDimension::One)
368       Записывает в InitialNumElements.X значение 1
370     Иначе
370       Если (ElementDimension == EPCGElementDimension::Two)
372         Записывает в InitialNumElements.X значение 1
373         Записывает в InitialNumElements.Y значение 1
375       Иначе
375         Если (ElementDimension == EPCGElementDimension::Three)
377           Записывает в InitialNumElements.X значение 1
378           Записывает в InitialNumElements.Y значение 1
379           Записывает в InitialNumElements.Z значение 1
381         Иначе
381           Если (ElementDimension == EPCGElementDimension::Four)
383             Записывает в InitialNumElements.X значение 1
384             Записывает в InitialNumElements.Y значение 1
385             Записывает в InitialNumElements.Z значение 1
386             Записывает в InitialNumElements.W значение 1
390   Объявляет — FPCGDataDesc& DataDesc = OutPinDesc->GetDataDescriptionsMutable().Emplace_GetRef(OutputPinProps.AllowedTypes, InitialNumElements);
393   Цикл — for (int InputPinIndex = 0; InputPinIndex < NumInitPins; ++InputPinIndex)
395     Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InputDescs[InputPinIndex];
397     Объявляет — int ClampedDataIndex = DataIndex;
400     Если (DataIndex >= InputDesc->GetDataDescriptions().Num())
402       Записывает в ClampedDataIndex значение InputDesc->GetDataDescriptions().Num() - 1
405     Объявляет — const FPCGDataDesc& InputDataDesc = InputDesc->GetDataDescriptions().IsValidIndex(ClampedDataIndex) ? InputDesc->GetDataDescriptions()[ClampedDataIndex] : FPCGDataDesc(FPCGDataTypeIdentifier{EPCGDataType::Any}, 0);
406     Объявляет — const EPCGElementDimension SourceDimension = InputDataDesc.GetElementDimension();
408     Если (Props.ElementCountMode == EPCGElementCountMode::FromInputData)
410       Вызывает DataDesc.CombineElementCount(InputDataDesc, Props.ElementMultiplicity)
412     Иначе
412       Если (Props.ElementCountMode == EPCGElementCountMode::Fixed)
414         Объявляет — const EPCGElementDimension ElementDimension = PCGComputeHelpers::GetElementDimension(OutputPinProps.AllowedTypes);
416         Если (ElementDimension == EPCGElementDimension::One)
418           Вызывает DataDesc.AddElementCount(Props.ElementCount)
420         Иначе
420           Если (ElementDimension == EPCGElementDimension::Two)
422             Вызывает DataDesc.AddElementCount(Props.NumElements2D)
424           Иначе
427             Вызывает checkNoEntry()
430       Иначе
432         Вызывает checkNoEntry()
435     Если (Props.AttributeInheritanceMode == EPCGAttributeInheritanceMode::CopyAttributeSetup)
437       Вызывает AddAttributesFromData(InputDataDesc, DataDesc)
441     Перебор — for (const int32 TagStringKey : InputDataDesc.GetTagStringKeys())
443       Вызывает DataDesc.AddUniqueTagStringKey(TagStringKey)
446     Вызывает DataDesc.AllocateProperties(InputDataDesc.GetAllocatedProperties())
```

<a id="sym-563909"></a>

## UPCGComputeKernel::GetInputPinsAndOverridablePins

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 706 · function

```
void UPCGComputeKernel::GetInputPinsAndOverridablePins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 706–710

```
708 Вызывает GetInputPins(OutPins)
709 Вызывает GetOverridableParamPins(OutPins)
```

<a id="sym-563910"></a>

## UPCGComputeKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 713 · function

```
bool UPCGComputeKernel::PerformStaticValidation()
```

Возвращает результат ValidatePCGNode с аргументами StaticLogEntries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает ValidatePCGNode(StaticLogEntries)
```

<a id="sym-563911"></a>

## UPCGComputeKernel::ValidatePCGNode

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 718 · function

```
bool UPCGComputeKernel::ValidatePCGNode(TArray<FPCGKernelLogEntry> & OutLogEntries) const
```

AST · строки 718–760

```
720 Объявляет — const UPCGSettings* Settings = GetSettings();
721 Если (!Settings)
723   Возвращает true
726 Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
727   Если (PCGComputeKernel::CVarWarnOnOverridePinUsage.GetValueOnAnyThread())
733     Объявляет — const UPCGNode* Node = GetNode();
734     Объявляет — const UPCGPin* Pin = Node ? Node->GetInputPin(PCGPinConstants::DefaultParamsLabel) : nullptr;
736     Если (Pin && Pin->IsConnected())
738       Вызывает OutLogEntries.Emplace(FText::Format( LOCTEXT("InvalidOverridesPin", "Unsupported use of pin '{0}' on node '{1}'. Use a direct override pin instead."), FText::FromName(PCGPinConstants::DefaultParamsLabel), Node->GetNodeTitle(EPCGNodeTitleType::ListView)), EPCGKernelLogVerbosity::Warning)
745     Перебор — for (const FPCGSettingsOverridableParam& OverridableParam : Settings->OverridableParams())
747       Если (!OverridableParam.bSupportsGPU && Settings->IsPropertyOverriddenByPin(OverridableParam.PropertiesNames))
749         Вызывает OutLogEntries.Emplace(FText::Format( LOCTEXT("UnsupportedOverrideError", "Tried to override parameter '{0}', but this parameter does not support overrides when executing on the GPU at this time."), FText::FromName(OverridableParam.Label)), EPCGKernelLogVerbosity::Warning)
759 Возвращает AreInputEdgesValid(OutLogEntries)
```

<a id="sym-563912"></a>

## UPCGComputeKernel::AreInputEdgesValid

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 762 · function

```
bool UPCGComputeKernel::AreInputEdgesValid(TArray<FPCGKernelLogEntry> & OutLogEntries) const
```

AST · строки 762–796

```
764 Объявляет — bool bAllEdgesValid = true;
766 Если (const UPCGNode* Node = GetNode())
768   Перебор — for (const UPCGPin* InputPin : Node->GetInputPins())
770     Если (!InputPin)
772       Переходит к следующей итерации — continue;
775     Перебор — for (const UPCGEdge* InputEdge : InputPin->Edges)
777       Объявляет — const UPCGPin* UpstreamPin = InputEdge ? InputEdge->GetOtherPin(InputPin) : nullptr;
778       Если (UpstreamPin && !InputPin->IsCompatible(UpstreamPin))
780         Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
781           Вызывает OutLogEntries.Emplace(FText::Format( LOCTEXT("InvalidInputPinEdge", "Unsupported connected upstream pin '{0}' on node '{1}' with type {2}. Recreate the edge to add required conversion nodes."), FText::FromName(UpstreamPin->Properties.Label), Node->GetNodeTitle(EPCGNodeTitleType::ListView), FText::FromString(UpstreamPin->Properties.AllowedTypes.ToString())), EPCGKernelLogVerbosity::Error)
789         Записывает в bAllEdgesValid значение false
795 Возвращает bAllEdgesValid
```

<a id="sym-563913"></a>

## UPCGComputeKernel::GetOverridableParamPins

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernel.cpp, строка 799 · function

```
void UPCGComputeKernel::GetOverridableParamPins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 799–809

```
801 Перебор — for (const FPCGKernelOverridableParam& OverridableParam : CachedOverridableParams)
803   Если (OverridableParam.bIsPropertyOverriddenByPin)
805     Объявляет — FPCGPinProperties& ParamPin = OutPins.Emplace_GetRef(OverridableParam.Label, EPCGDataType::Param, /*bInAllowMultipleConnections=*/false, /*bAllowMultipleData=*/false);
806     Вызывает ParamPin.SetOverrideOrUserParamPin()
```

<a id="sym-563914"></a>

## UPCGComputeKernelSource::GetSource

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernelSource.h, строка 17 · function

```
FString UPCGComputeKernelSource::GetSource() const
```

AST · строки 17–20

```
19 Возвращает Source
```

<a id="sym-563915"></a>

## UPCGComputeKernelSource::SetSource

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeKernelSource.h, строка 23 · function

```
void UPCGComputeKernelSource::SetSource(FString const & InSource)
```

Выполняет присваивание Source из InSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в Source значение InSource
```

<a id="sym-563916"></a>

## UPCGComputeSource::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeSource.cpp, строка 12 · function

```
void UPCGComputeSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 12–17

```
14 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
16 Вызывает OnModifiedDelegate.Broadcast(this)
```

<a id="sym-563917"></a>

## UPCGComputeSource::PostEditUndo

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeSource.cpp, строка 19 · function

```
void UPCGComputeSource::PostEditUndo()
```

AST · строки 19–24

```
21 Вызывает Super::PostEditUndo()
23 Вызывает OnModifiedDelegate.Broadcast(this)
```

<a id="sym-563918"></a>

## UPCGComputeSource::GetSource

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeSource.cpp, строка 27 · function

```
FString UPCGComputeSource::GetSource() const
```

AST · строки 27–35

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Возвращает Source
31   Ветка препроцессора — #else
32     Вызывает ensure(false)
33     Возвращает ""
```

<a id="sym-563919"></a>

## UPCGComputeSource::GetVirtualPath

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeSource.cpp, строка 37 · function

```
FString UPCGComputeSource::GetVirtualPath() const
```

AST · строки 37–47

```
39 Ветка препроцессора — #if WITH_EDITOR
40   Объявляет — FString ShaderPathName = GetPathName();
41   Вызывает PCGComputeHelpers::ConvertObjectPathToShaderFilePath(ShaderPathName)
42   Возвращает ShaderPathName
43   Ветка препроцессора — #else
44     Вызывает ensure(false)
45     Возвращает ""
```

<a id="sym-563920"></a>

## UPCGComputeSource::SetSourceText

Plugins/PCG/Source/PCG/Private/Compute/PCGComputeSource.cpp, строка 50 · function

```
void UPCGComputeSource::SetSourceText(const FString & InText)
```

AST · строки 50–60

```
52 Если (!Source.Equals(InText, ESearchCase::CaseSensitive))
54   Вызывает Modify()
56   Записывает в Source значение InText
58   Вызывает OnModifiedDelegate.Broadcast(this)
```

<a id="sym-563921"></a>

## UPCGDataBinding::Initialize

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 22 · function

```
void UPCGDataBinding::Initialize(const UPCGComputeGraph * InComputeGraph,FPCGContext * InContext)
```

AST · строки 22–58

```
24 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataBinding::Initialize)
25 Вызывает check(InComputeGraph)
26 Вызывает check(InContext)
28 Записывает в Graph значение InComputeGraph
30 Записывает в ContextHandle значение InContext->GetOrCreateHandle()
33 Вызывает InputDataCollection.TaggedData.Reserve(InContext->InputData.TaggedData.Num())
34 Перебор — for (const FPCGTaggedData& InputData : InContext->InputData.TaggedData)
36   Если (!InputData.Data)
38     Переходит к следующей итерации — continue;
41   Если (!PCGComputeHelpers::IsTypeAllowedAsInput(FPCGDataTypeIdentifier{InputData.Data->GetDataTypeId()}))
43     Вызывает UE_LOGF(LogPCG, Warning, "Stripped input data '%ls' that is not currently supported by GPU execution.", *InputData.Data->GetName())
44     Переходит к следующей итерации — continue;
47   Объявляет — const FPCGDataTypeIdentifier* VirtualInputPinType = Graph->GetVirtualInputPinType(InputData.Pin);
48   Объявляет — const FPCGDataTypeIdentifier InputDataType = InputData.Data->GetUnderlyingDataTypeId();
50   Если (!VirtualInputPinType || !InputDataType.IsChildOf(*VirtualInputPinType))
52     Вызывает UE_LOGF(LogPCG, Warning, "Stripped input data '%ls' that is not the correct type for pin '%ls'.", *InputData.Data->GetName(), *InputData.Pin.ToString())
53     Переходит к следующей итерации — continue;
56   Вызывает InputDataCollection.TaggedData.Add(InputData)
```

<a id="sym-563922"></a>

## UPCGDataBinding::InitializeTables

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 60 · function

```
void UPCGDataBinding::InitializeTables(FPCGContext * InContext)
```

AST · строки 60–77

```
62 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataBinding::InitializeTables)
63 Вызывает check(InContext)
65 Записывает в AttributeTable значение Graph->GetStaticAttributeTable()
68 Записывает в StringTable значение { FString() }
69 Вызывает StringTable.Append(Graph->GetStaticStringTable())
72 Вызывает AddInputDataAttributesToTable()
73 Вызывает AddInputDataStringsToTable()
74 Вызывает AddInputDataTagsToTable()
76 Записывает в bTablesInitialized значение true
```

<a id="sym-563923"></a>

## UPCGDataBinding::ReleaseTransientResources

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 79 · function

```
void UPCGDataBinding::ReleaseTransientResources()
```

AST · строки 79–96

```
81 Вызывает KernelParamsCache.Reset()
82 Вызывает SourceBufferAttributeToGraphAttributeIndex.Empty()
83 Вызывает GraphAttributeToSourceBufferAttributeIndex.Empty()
84 Вызывает SourceBufferToGraphStringKey.Empty()
85 Вызывает GraphToSourceBufferStringKey.Empty()
86 Вызывает InputDataCollection.TaggedData.Empty()
87 Вызывает OutputDataCollection.TaggedData.Empty()
88 Вызывает MeshSpawnersToPrimitives.Empty()
89 Вызывает CompletedMeshSpawners.Empty()
90 Вызывает DataToDebug.Empty()
91 Вызывает DataToInspect.Empty()
92 Вызывает ContextHandle.Reset()
93 Вызывает DataDescriptionCache.Empty()
94 Вызывает AttributeTable.Empty()
95 Вызывает StringTable.Empty()
```

<a id="sym-563924"></a>

## UPCGDataBinding::PrimeDataDescriptionCache

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 98 · function

```
void UPCGDataBinding::PrimeDataDescriptionCache()
```

AST · строки 98–123

```
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataBinding::PrimeDataDescriptionCache)
102 Если (bIsDataDescriptionCachePrimed || !DataDescriptionCache.IsEmpty())
104   Вызывает ensureMsgf(false, TEXT("Attempted to prime the data description cache, but it was already populated."))
105   Завершает вызов без значения
108 Если (ensure(Graph))
110   Объявляет — TArray<FPCGKernelPin> KernelPins;
111   Вызывает Graph->GetKernelPins(KernelPins)
116   Перебор — for (const FPCGKernelPin& KernelPin : KernelPins)
118     Вызывает ComputeKernelPinDataDesc(KernelPin)
122 Записывает в bIsDataDescriptionCachePrimed значение true
```

<a id="sym-563925"></a>

## UPCGDataBinding::FlushDataDescriptionCache

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 125 · function

```
void UPCGDataBinding::FlushDataDescriptionCache()
```

AST · строки 125–130

```
127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataBinding::FlushDataDescriptionCache)
128 Вызывает DataDescriptionCache.Empty()
129 Записывает в bIsDataDescriptionCachePrimed значение false
```

<a id="sym-563926"></a>

## UPCGDataBinding::ComputeKernelPinDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 132 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataBinding::ComputeKernelPinDataDesc(const FPCGKernelPin & InKernelPin)
```

AST · строки 132–148

```
134 Если (!ensure(Graph))
136   Возвращает nullptr
139 Объявляет — const int32 GraphBindingIndex = Graph->GetBindingIndex(InKernelPin);
141 Если (GraphBindingIndex == -1)
143   Вызывает UE_LOGF(LogPCG, Error, "Failed to compute data description for kernel pin '%ls'.", *InKernelPin.PinLabel.ToString())
144   Возвращает nullptr
147 Возвращает ComputeKernelBindingDataDesc(GraphBindingIndex)
```

<a id="sym-563927"></a>

## UPCGDataBinding::ComputeKernelBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 150 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataBinding::ComputeKernelBindingDataDesc(int32 InGraphBindingIndex)
```

AST · строки 150–172

```
152 Вызывает ensure(bTablesInitialized)
154 Если (!ensure(Graph))
156   Возвращает nullptr
160 Если (const TSharedPtr<const FPCGDataCollectionDesc>* FoundDesc = DataDescriptionCache.Find(InGraphBindingIndex))
162   Возвращает *FoundDesc
165 Вызывает ensureMsgf(!bIsDataDescriptionCachePrimed, TEXT("Data description cache miss, investigate why the data description was not cached for this pin during priming."))
168 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> ComputedDesc = Graph->ComputeKernelBindingDataDesc(InGraphBindingIndex, this);
169 Вызывает DataDescriptionCache.Add(InGraphBindingIndex, ComputedDesc)
171 Возвращает ComputedDesc
```

<a id="sym-563928"></a>

## UPCGDataBinding::GetCachedKernelPinDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 174 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataBinding::GetCachedKernelPinDataDesc(const UPCGComputeKernel * InKernel,FName InPinLabel,bool bIsInput) const
```

AST · строки 174–196

```
176 Если (!ensure(Graph) || !ensure(InKernel))
178   Возвращает nullptr
181 Объявляет — const int32 GraphBindingIndex = Graph->GetBindingIndex(FPCGKernelPin(InKernel->GetKernelIndex(), InPinLabel, bIsInput));
183 Если (GraphBindingIndex != INDEX_NONE)
185   Возвращает GetCachedKernelPinDataDesc(GraphBindingIndex)
187 Иначе
189   Вызывает UE_LOGF(LogPCG, Error, "No binding index found for %s pin '%ls' of kernel '%ls'.", bIsInput ? "input" : "output", *InPinLabel.ToString(), *InKernel->GetName())
194   Возвращает nullptr
```

<a id="sym-563929"></a>

## UPCGDataBinding::GetCachedKernelPinDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 198 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataBinding::GetCachedKernelPinDataDesc(int32 InGraphBindingIndex) const
```

AST · строки 198–218

```
200 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataBinding::GetCachedKernelPinDataDesc)
202 Если (!ensure(bIsDataDescriptionCachePrimed))
204   Вызывает UE_LOGF(LogPCG, Error, "Tried to get a kernel pin data description before the data description cache was primed.")
205   Возвращает nullptr
208 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc>* FoundDescription = DataDescriptionCache.Find(InGraphBindingIndex);
210 Если (!FoundDescription)
213   Вызывает UE_LOGF(LogPCG, Error, "Cache miss while retrieving kernel pin data description for binding index (%d).", InGraphBindingIndex)
214   Возвращает nullptr
217 Возвращает *FoundDescription
```

<a id="sym-563930"></a>

## UPCGDataBinding::ReceiveDataFromGPU_GameThread

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 220 · function

```
void UPCGDataBinding::ReceiveDataFromGPU_GameThread(UPCGData * InData,const UPCGSettings * InProducerSettings,EPCGExportMode InExportMode,FName InPinLabel,FName InPinLabelAlias,const FPCGDataDesc & InDataDesc)
```

AST с фрагментами · строки 220–243

```
228 Вызывает check(IsInGameThread())
230 Объявляет — TSet<FString> Tags;
231 Перебор — for (int32 TagStringKey : InDataDesc.GetTagStringKeys())
233   Если (GetStringTable().IsValidIndex(TagStringKey) && TagStringKey > 0)
235     Вызывает Tags.Add(GetStringTable()[TagStringKey])
240 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ReceiveDataFromGPU_GameThread(InData, InProducerSettings, InExportMode, InPinLabel, InPinLabelAlias, Tags);
242 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-563931"></a>

## UPCGDataBinding::GetSourceBufferAttributeToGraphAttributeIndex

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 245 · function

```
const TMap<UPCGDataBinding::FSourceBufferAndAttributeIndex,int32> & UPCGDataBinding::GetSourceBufferAttributeToGraphAttributeIndex() const
```

Границы Ctags · строки 245–248

```
247 Возвращает SourceBufferAttributeToGraphAttributeIndex
```

<a id="sym-563932"></a>

## UPCGDataBinding::GetGraphAttributeToSourceBufferAttributeIndex

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 250 · function

```
const TMap<UPCGDataBinding::FGraphAttributeIndexAndSourceBuffer,int32> & UPCGDataBinding::GetGraphAttributeToSourceBufferAttributeIndex() const
```

Границы Ctags · строки 250–253

```
252 Возвращает GraphAttributeToSourceBufferAttributeIndex
```

<a id="sym-563933"></a>

## UPCGDataBinding::GetSourceBufferToGraphStringKey

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 255 · function

```
const TMap<UPCGDataBinding::FSourceBufferAndStringKey,int32> & UPCGDataBinding::GetSourceBufferToGraphStringKey() const
```

Границы Ctags · строки 255–258

```
257 Возвращает SourceBufferToGraphStringKey
```

<a id="sym-563934"></a>

## UPCGDataBinding::GetGraphToSourceBufferStringKey

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 260 · function

```
const TMap<UPCGDataBinding::FSourceBufferAndStringKey,int32> & UPCGDataBinding::GetGraphToSourceBufferStringKey() const
```

Границы Ctags · строки 260–263

```
262 Возвращает GraphToSourceBufferStringKey
```

<a id="sym-563935"></a>

## UPCGDataBinding::GetExecutionSource

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 265 · function

```
IPCGGraphExecutionSource * UPCGDataBinding::GetExecutionSource() const
```

AST · строки 265–276

```
267 Если (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin())
269   Если (FPCGContext* ContextPtr = SharedHandle->GetContext())
271     Возвращает ContextPtr->ExecutionSource.Get()
275 Возвращает nullptr
```

<a id="sym-563936"></a>

## UPCGDataBinding::GetFirstInputDataIndex

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 278 · function

```
int32 UPCGDataBinding::GetFirstInputDataIndex(const UPCGComputeKernel * InKernel,FName InPinLabel) const
```

AST · строки 278–291

```
280 Объявляет — int32 FirstDataIndex = INDEX_NONE;
282 Если (const FName* VirtualLabel = Graph->GetVirtualPinLabelFromKernelInputPin(FPCGKernelPin(InKernel->GetKernelIndex(), InPinLabel, /*bIsInput=*/true)))
284   Записывает в FirstDataIndex значение InputDataCollection.TaggedData.IndexOfByPredicate([VirtualLabel](const FPCGTaggedData& InData) { return InData.Pin == *VirtualLabel; })
290 Возвращает FirstDataIndex
```

<a id="sym-563937"></a>

## UPCGDataBinding::GetFirstInputDataIndex::__anon1a0eabbe0102

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 285 · function

```
UPCGDataBinding::GetFirstInputDataIndex::__anon1a0eabbe0102(const FPCGTaggedData& InData)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [VirtualLabel]
286 Возвращает InData.Pin == *VirtualLabel
```

<a id="sym-563938"></a>

## UPCGDataBinding::GetPinInputDataIndices

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 293 · function

```
TArray<int32> UPCGDataBinding::GetPinInputDataIndices(const UPCGComputeKernel * InKernel,FName InPinLabel) const
```

AST · строки 293–311

```
295 Объявляет — TArray<int32> PinDataIndices;
297 Если (const FName* VirtualLabel = Graph->GetVirtualPinLabelFromKernelInputPin(FPCGKernelPin(InKernel->GetKernelIndex(), InPinLabel, /*bIsInput=*/true)))
299   Вызывает PinDataIndices.Reserve(InputDataCollection.TaggedData.Num())
301   Цикл — for (int32 DataIndex = 0; DataIndex < InputDataCollection.TaggedData.Num(); ++DataIndex)
303     Если (InputDataCollection.TaggedData[DataIndex].Pin == *VirtualLabel)
305       Вызывает PinDataIndices.Add(DataIndex)
310 Возвращает PinDataIndices
```

<a id="sym-563939"></a>

## UPCGDataBinding::ReadbackInputDataToCPU

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 313 · function

```
bool UPCGDataBinding::ReadbackInputDataToCPU(int32 InInputDataIndex)
```

AST · строки 313–340

```
315 Объявляет — const UPCGProxyForGPUData* DataWithGPUSupport = InputDataCollection.TaggedData.IsValidIndex(InInputDataIndex) ? Cast<UPCGProxyForGPUData>(InputDataCollection.TaggedData[InInputDataIndex].Data) : nullptr;
317 Если (!DataWithGPUSupport)
320   Возвращает true
323 Объявляет — TSharedPtr<FPCGContextHandle> Context = ContextHandle.Pin();
325 Объявляет — UPCGProxyForGPUData::FReadbackResult Result = DataWithGPUSupport->GetCPUData(Context ? Context->GetContext() : nullptr);
327 Если (!Result.bComplete)
330   Возвращает false
333 Если (ensure(Result.TaggedData.Data))
335   Записывает в InputDataCollection.TaggedData[InInputDataIndex].Data значение Result.TaggedData.Data
336   Записывает в InputDataCollection.TaggedData[InInputDataIndex].Tags значение MoveTemp(Result.TaggedData.Tags)
339 Возвращает true
```

<a id="sym-563940"></a>

## UPCGDataBinding::InitializeKernelParams

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 342 · function

```
bool UPCGDataBinding::InitializeKernelParams(FPCGContext * InContext)
```

Возвращает результат KernelParamsCache.Initialize с аргументами InContext, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает KernelParamsCache.Initialize(InContext, this)
```

<a id="sym-563941"></a>

## UPCGDataBinding::GetCachedKernelParams

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 347 · function

```
const FPCGKernelParams * UPCGDataBinding::GetCachedKernelParams(const UPCGComputeKernel * InKernel) const
```

AST · строки 347–350

```
349 Возвращает InKernel ? GetCachedKernelParams(InKernel->GetKernelIndex()) : nullptr
```

<a id="sym-563942"></a>

## UPCGDataBinding::GetCachedKernelParams

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 352 · function

```
const FPCGKernelParams * UPCGDataBinding::GetCachedKernelParams(int32 InKernelIndex) const
```

Возвращает результат KernelParamsCache.GetCachedKernelParams с аргументами InKernelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает KernelParamsCache.GetCachedKernelParams(InKernelIndex)
```

<a id="sym-563943"></a>

## UPCGDataBinding::GetDataToDebugMutable

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 357 · function

```
TArray<FPCGDataToDebug> & UPCGDataBinding::GetDataToDebugMutable()
```

Границы Ctags · строки 357–360

```
359 Возвращает DataToDebug
```

<a id="sym-563944"></a>

## UPCGDataBinding::GetDataToInspectMutable

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 362 · function

```
TArray<FPCGDataToDebug> & UPCGDataBinding::GetDataToInspectMutable()
```

Границы Ctags · строки 362–365

```
364 Возвращает DataToInspect
```

<a id="sym-563945"></a>

## UPCGDataBinding::AddCompletedMeshSpawnerKernel

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 367 · function

```
void UPCGDataBinding::AddCompletedMeshSpawnerKernel(TObjectPtr<const UComputeKernel> InCompletedMeshSpawnerKernel)
```

Передаёт управление CompletedMeshSpawners.Add с аргументами InCompletedMeshSpawnerKernel. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает CompletedMeshSpawners.Add(InCompletedMeshSpawnerKernel)
```

<a id="sym-563946"></a>

## UPCGDataBinding::IsMeshSpawnerKernelComplete

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 372 · function

```
bool UPCGDataBinding::IsMeshSpawnerKernelComplete(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel) const
```

Возвращает результат CompletedMeshSpawners.Contains с аргументами InMeshSpawnerKernel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает CompletedMeshSpawners.Contains(InMeshSpawnerKernel)
```

<a id="sym-563947"></a>

## UPCGDataBinding::AddMeshSpawnerPrimitives

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 377 · function

```
void UPCGDataBinding::AddMeshSpawnerPrimitives(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel,const FPCGSpawnerPrimitives & Primitives)
```

Передаёт управление MeshSpawnersToPrimitives.Add с аргументами InMeshSpawnerKernel, Primitives. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает MeshSpawnersToPrimitives.Add(InMeshSpawnerKernel, Primitives)
```

<a id="sym-563948"></a>

## UPCGDataBinding::AddMeshSpawnerPrimitives

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 382 · function

```
void UPCGDataBinding::AddMeshSpawnerPrimitives(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel,FPCGSpawnerPrimitives && Primitives)
```

AST · строки 382–385

```
384 Вызывает MeshSpawnersToPrimitives.Add(InMeshSpawnerKernel, MoveTempIfPossible(Primitives))
```

<a id="sym-563949"></a>

## UPCGDataBinding::FindOrAddMeshSpawnerPrimitives

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 387 · function

```
FPCGSpawnerPrimitives & UPCGDataBinding::FindOrAddMeshSpawnerPrimitives(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel)
```

Возвращает результат MeshSpawnersToPrimitives.FindOrAdd с аргументами InMeshSpawnerKernel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 387–390

```
389 Возвращает MeshSpawnersToPrimitives.FindOrAdd(InMeshSpawnerKernel)
```

<a id="sym-563950"></a>

## UPCGDataBinding::FindMeshSpawnerPrimitives

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 392 · function

```
FPCGSpawnerPrimitives * UPCGDataBinding::FindMeshSpawnerPrimitives(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel)
```

Возвращает результат MeshSpawnersToPrimitives.Find с аргументами InMeshSpawnerKernel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает MeshSpawnersToPrimitives.Find(InMeshSpawnerKernel)
```

<a id="sym-563951"></a>

## UPCGDataBinding::GetComputeGraph

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 397 · function

```
const UPCGComputeGraph * UPCGDataBinding::GetComputeGraph() const
```

AST · строки 397–400

```
399 Возвращает Graph
```

<a id="sym-563952"></a>

## UPCGDataBinding::GetInputDataCollection

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 402 · function

```
const FPCGDataCollection & UPCGDataBinding::GetInputDataCollection() const
```

Границы Ctags · строки 402–405

```
404 Возвращает InputDataCollection
```

<a id="sym-563953"></a>

## UPCGDataBinding::GetInputDataCollectionMutable

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 407 · function

```
FPCGDataCollection & UPCGDataBinding::GetInputDataCollectionMutable()
```

Границы Ctags · строки 407–410

```
409 Возвращает InputDataCollection
```

<a id="sym-563954"></a>

## UPCGDataBinding::GetOutputDataCollection

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 412 · function

```
const FPCGDataCollection & UPCGDataBinding::GetOutputDataCollection() const
```

Границы Ctags · строки 412–415

```
414 Возвращает OutputDataCollection
```

<a id="sym-563955"></a>

## UPCGDataBinding::GetMaxNumCullingCells

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 417 · function

```
FIntVector UPCGDataBinding::GetMaxNumCullingCells(int32 InCullingCellExtent) const
```

AST · строки 417–435

```
419 Если (InCullingCellExtent <= 0)
421   Возвращает FIntVector(1, 1, 1)
424 Объявляет — const IPCGGraphExecutionSource* ExecSource = GetExecutionSource();
425 Если (!ExecSource)
427   Возвращает FIntVector(1, 1, 1)
430 Объявляет — const FBox Bounds = ExecSource->GetExecutionState().GetBounds();
431 Объявляет — const double CellExtent = static_cast<double>(InCullingCellExtent);
432 Объявляет — const FIntVector LowerLeft(FMath::Floor(Bounds.Min.X / CellExtent), FMath::Floor(Bounds.Min.Y / CellExtent), FMath::Floor(Bounds.Min.Z / CellExtent));
433 Объявляет — const FIntVector UpperRight(FMath::Floor(Bounds.Max.X / CellExtent), FMath::Floor(Bounds.Max.Y / CellExtent), FMath::Floor(Bounds.Max.Z / CellExtent));
434 Возвращает UpperRight - LowerLeft + FIntVector(1, 1, 1)
```

<a id="sym-563956"></a>

## UPCGDataBinding::AddInputDataAttributesToTable

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 437 · function

```
void UPCGDataBinding::AddInputDataAttributesToTable()
```

AST · строки 437–542

```
439 Если (InputDataCollection.TaggedData.IsEmpty())
441   Завершает вызов без значения
444 Вызывает AttributeTable.Reserve(16)
446 Объявляет — FPCGKernelAttributeTable::FAttributeKeyToIndexMap AttributeToGraphAttributeIndex = AttributeTable.GetAttributeKeyToIndex();
448 Перебор — for (const FPCGTaggedData& Data : InputDataCollection.TaggedData)
450   Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(Data.Data))
452     Объявляет — TSharedPtr<const FPCGProxyForGPUDataCollection> DataCollectionInfo = Proxy->GetGPUInfo();
454     Объявляет — FPCGDataDesc SourceDesc;
455     Если (DataCollectionInfo && Proxy->GetDescription(SourceDesc))
457       Перебор — for (const FPCGKernelAttributeDesc& SourceAttrDesc : SourceDesc.GetAttributeDescriptions())
460         Объявляет — const int32 SourceAttributeTableIndex = PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId(SourceAttrDesc.GetAttributeId());
461         Если (SourceAttributeTableIndex == INDEX_NONE)
464           Переходит к следующей итерации — continue;
467         Объявляет — int32 GraphAttributeIndex = INDEX_NONE;
468         Если (int32* FoundGraphAttributeIndex = AttributeToGraphAttributeIndex.Find(SourceAttrDesc.GetAttributeKey()))
470           Записывает в GraphAttributeIndex значение *FoundGraphAttributeIndex
472         Иначе
474           Записывает в GraphAttributeIndex значение AttributeTable.AddAttributeAssumeUnique(SourceAttrDesc.GetAttributeKey())
475           Вызывает AttributeToGraphAttributeIndex.Add(SourceAttrDesc.GetAttributeKey(), GraphAttributeIndex)
478         Если (GraphAttributeIndex == INDEX_NONE)
480           Вызывает UE_LOGF(LogPCG, Error, "Attribute table exceeded maximum size (%d), use the 'Dump Data Descriptions' setting on the GPU node(s) to list attributes that are present.", PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
481           Выходит из ближайшего цикла или switch — break;
484         Если (GraphAttributeIndex != SourceAttributeTableIndex)
486           Вызывает SourceBufferAttributeToGraphAttributeIndex.Add({ DataCollectionInfo, SourceAttributeTableIndex }, GraphAttributeIndex)
487           Вызывает GraphAttributeToSourceBufferAttributeIndex.Add({ GraphAttributeIndex, DataCollectionInfo->GetBuffer() }, SourceAttributeTableIndex)
492   Иначе
492     Если (const UPCGMetadata* Metadata = (Data.Data && PCGComputeHelpers::ShouldImportAttributesFromData(Data.Data)) ? Data.Data->ConstMetadata() : nullptr)
494       Объявляет — const FPCGMetadataDomainID MetadataDefaultDomainID = Metadata->GetConstDefaultMetadataDomain()->GetDomainID();
496       Объявляет — TArray<FPCGAttributeIdentifier> AttributeIdentifiers;
497       Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
498       Вызывает Metadata->GetAllAttributes(AttributeIdentifiers, AttributeTypes)
504       Цикл — for (int Index = 0; Index < AttributeIdentifiers.Num(); ++Index)
506         Объявляет — FPCGAttributeIdentifier AttributeIdentifier = AttributeIdentifiers[Index];
507         Если (AttributeIdentifier.MetadataDomain != PCGMetadataDomainID::Default && AttributeIdentifier.MetadataDomain != MetadataDefaultDomainID)
509           Переходит к следующей итерации — continue;
513         Если (AttributeIdentifier.MetadataDomain == MetadataDefaultDomainID)
515           Записывает в AttributeIdentifier.MetadataDomain значение PCGMetadataDomainID::Default
518         Объявляет — const EPCGKernelAttributeType AttributeType = PCGDataDescriptionHelpers::GetAttributeTypeFromMetadataType(AttributeTypes[Index]);
519         Объявляет — const FPCGKernelAttributeKey Key(AttributeIdentifier, AttributeType);
521         Если (!AttributeToGraphAttributeIndex.Contains(Key))
523           Объявляет — const int32 GraphAttributeIndex = AttributeTable.AddAttributeAssumeUnique(Key);
525           Если (GraphAttributeIndex != INDEX_NONE)
527             Вызывает AttributeToGraphAttributeIndex.Add(Key, GraphAttributeIndex)
529           Иначе
531             Вызывает UE_LOGF(LogPCG, Error, "Attribute table exceeded maximum size (%d), use the 'Dump Data Descriptions' setting on the GPU node(s) to list attributes that are present.", PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
532             Выходит из ближайшего цикла или switch — break;
539 Вызывает AttributeTable.Shrink()
541 Вызывает ensure(AttributeTable.Num() <= PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
```

<a id="sym-563957"></a>

## UPCGDataBinding::AddInputDataStringsToTable

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 544 · function

```
void UPCGDataBinding::AddInputDataStringsToTable()
```

AST · строки 544–643

```
546 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataBinding::AddInputDataStringsToTable)
547 Вызывает check(Graph)
550 Объявляет — TArray<TSharedPtr<const FPCGProxyForGPUDataCollection>> ProcessedBuffers;
552 Перебор — for (const FPCGTaggedData& Data : InputDataCollection.TaggedData)
555   Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(Data.Data))
557     Если (TSharedPtr<const FPCGProxyForGPUDataCollection> GPUInfo = Proxy->GetGPUInfo())
559       Если (ProcessedBuffers.Contains(GPUInfo))
561         Переходит к следующей итерации — continue;
564       Вызывает ProcessedBuffers.Add(GPUInfo)
569       Цикл — for (int SourceBufferStringKey = 1; SourceBufferStringKey < GPUInfo->GetStringTable().Num(); ++SourceBufferStringKey)
571         Объявляет — const int GraphStringKey = StringTable.AddUnique(GPUInfo->GetStringTable()[SourceBufferStringKey]);
573         Если (GraphStringKey != SourceBufferStringKey)
575           Вызывает SourceBufferToGraphStringKey.Add({ GPUInfo->GetBuffer(), SourceBufferStringKey}, GraphStringKey)
576           Вызывает GraphToSourceBufferStringKey.Add({ GPUInfo->GetBuffer(), GraphStringKey }, SourceBufferStringKey)
582   Иначе
584     Объявляет — const UPCGMetadata* Metadata = Data.Data ? Data.Data->ConstMetadata() : nullptr;
585     Если (!Metadata)
587       Переходит к следующей итерации — continue;
590     Объявляет — const FPCGMetadataDomainID MetadataDefaultDomainID = Metadata->GetConstDefaultMetadataDomain()->GetDomainID();
592     Объявляет — TArray<FPCGAttributeIdentifier> AttributeIdentifiers;
593     Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
594     Вызывает Metadata->GetAllAttributes(AttributeIdentifiers, AttributeTypes)
597     Объявляет — TMap<FPCGMetadataDomainID, TUniquePtr<const IPCGAttributeAccessorKeys>> AllKeys;
599     Цикл — for (int AttributeIndex = 0; AttributeIndex < AttributeIdentifiers.Num(); ++AttributeIndex)
604       Объявляет — FPCGAttributeIdentifier AttributeIdentifier = AttributeIdentifiers[AttributeIndex];
605       Если (AttributeIdentifier.MetadataDomain != PCGMetadataDomainID::Default && AttributeIdentifier.MetadataDomain != MetadataDefaultDomainID)
607         Переходит к следующей итерации — continue;
611       Если (AttributeIdentifier.MetadataDomain == MetadataDefaultDomainID)
613         Записывает в AttributeIdentifier.MetadataDomain значение PCGMetadataDomainID::Default
616       Объявляет — const EPCGKernelAttributeType AttributeType = PCGDataDescriptionHelpers::GetAttributeTypeFromMetadataType(AttributeTypes[AttributeIndex]);
618       Если (AttributeType == EPCGKernelAttributeType::StringKey || AttributeType == EPCGKernelAttributeType::Name)
620         Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(AttributeIdentifier.MetadataDomain);
621         Объявляет — const FPCGMetadataAttributeBase* AttributeBase = MetadataDomain->GetConstAttribute(AttributeIdentifier.Name);
622         Вызывает check(MetadataDomain && AttributeBase)
624         Объявляет — const TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(AttributeBase, MetadataDomain);
625         Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys>& Keys = AllKeys.FindOrAdd(AttributeIdentifier.MetadataDomain);
626         Если (!Keys.IsValid())
628           Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(AttributeIdentifier.Name);
629           Вызывает Data.Data->SetDomainFromDomainID(AttributeIdentifier.MetadataDomain, Selector)
630           Записывает в Keys значение PCGAttributeAccessorHelpers::CreateConstKeys(Data.Data, Selector)
633         Вызывает check(Accessor && Keys)
635         Вызывает PCGMetadataElementCommon::ApplyOnAccessor<FString>(*Keys, *Accessor, [&StringTable = StringTable](FString&& InValue, int32) { StringTable.AddUnique(std::move(InValue)); }, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
```

<a id="sym-563958"></a>

## UPCGDataBinding::AddInputDataStringsToTable::__anon1a0eabbe0202

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 636 · function

```
UPCGDataBinding::AddInputDataStringsToTable::__anon1a0eabbe0202(FString&& InValue, int32)
```

Лямбда AST · строки 636–638

```
635 Захват лямбды — [&StringTable = StringTable]
637 Вызывает StringTable.AddUnique(std::move(InValue))
```

<a id="sym-563959"></a>

## UPCGDataBinding::AddInputDataTagsToTable

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 645 · function

```
void UPCGDataBinding::AddInputDataTagsToTable()
```

AST · строки 645–654

```
647 Перебор — for (const FPCGTaggedData& Data : InputDataCollection.TaggedData)
649   Перебор — for (const FString& Tag : Data.Tags)
651     Вызывает StringTable.AddUnique(Tag)
```

<a id="sym-563960"></a>

## UPCGDataBinding::DebugLogDataDescriptions

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 656 · function

```
void UPCGDataBinding::DebugLogDataDescriptions() const
```

AST · строки 656–676

```
658 Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
659   Вызывает ensure(IsDataDescriptionCachePrimed())
661   Если (Graph && Graph->bLogDataDescriptions)
663     Вызывает UE_LOGF(LogPCG, Display, "\n### METADATA ATTRIBUTE TABLE ###")
664     Вызывает AttributeTable.DebugLog()
666     Вызывает UE_LOGF(LogPCG, Display, "\n### STRING TABLE ###")
667     Цикл — for (int32 i = 0; i < StringTable.Num(); ++i)
669       Вызывает UE_LOGF(LogPCG, Display, "\t%d: %ls", i, *StringTable[i])
672     Вызывает UE_LOGF(LogPCG, Display, "\n### INPUT PIN DATA DESCRIPTIONS ###")
673     Вызывает Graph->DebugLogDataDescriptions(this)
```

<a id="sym-563961"></a>

## UPCGDataBinding::ReceiveDataFromGPU_GameThread

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 679 · function

```
void UPCGDataBinding::ReceiveDataFromGPU_GameThread(UPCGData * InData,const UPCGSettings * InProducerSettings,EPCGExportMode InExportMode,FName InPinLabel,FName InPinLabelAlias)
```

AST с фрагментами · строки 679–684

```
681 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ReceiveDataFromGPU_GameThread(InData, InProducerSettings, InExportMode, InPinLabel, InPinLabelAlias, /*AdditionalTags*/TSet<FString>());
683 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-563962"></a>

## UPCGDataBinding::ReceiveDataFromGPU_GameThread

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 687 · function

```
void UPCGDataBinding::ReceiveDataFromGPU_GameThread(UPCGData * InData,const UPCGSettings * InProducerSettings,EPCGExportMode InExportMode,FName InPinLabel,FName InPinLabelAlias,const TSet<FString> & AdditionalTags)
```

AST · строки 687–715

```
689 Если (!!(InExportMode & EPCGExportMode::ComputeGraphOutput))
691   Объявляет — FPCGTaggedData& TaggedData = OutputDataCollection.TaggedData.Emplace_GetRef();
692   Записывает в TaggedData.Pin значение InPinLabelAlias
693   Записывает в TaggedData.Data значение InData
694   Записывает в TaggedData.Tags значение AdditionalTags
697 Объявляет — auto SetupDataToDebug = [&](FPCGDataToDebug& Data) { Data.Data = InData; Data.ProducerSettings = InProducerSettings; Data.PinLabel = InPinLabel; Data.PinLabelAlias = InPinLabelAlias; Data.Tags = AdditionalTags; };
706 Если (!!(InExportMode & EPCGExportMode::DebugVisualization))
708   Вызывает SetupDataToDebug(DataToDebug.Emplace_GetRef())
711 Если (!!(InExportMode & EPCGExportMode::Inspection))
713   Вызывает SetupDataToDebug(DataToInspect.Emplace_GetRef())
```

<a id="sym-563963"></a>

## UPCGDataBinding::ReceiveDataFromGPU_GameThread::__anon1a0eabbe0302

Plugins/PCG/Source/PCG/Private/Compute/PCGDataBinding.cpp, строка 698 · function

```
UPCGDataBinding::ReceiveDataFromGPU_GameThread::__anon1a0eabbe0302(FPCGDataToDebug& Data)
```

Лямбда AST · строки 698–704

```
697 Захват лямбды — [&]
699 Записывает в Data.Data значение InData
700 Записывает в Data.ProducerSettings значение InProducerSettings
701 Записывает в Data.PinLabel значение InPinLabel
702 Записывает в Data.PinLabelAlias значение InPinLabelAlias
703 Записывает в Data.Tags значение AdditionalTags
```

<a id="sym-563964"></a>

## PCGDataDescriptionHelpers::GetAttributeTypeFromMetadataType

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 36 · function

```
EPCGKernelAttributeType PCGDataDescriptionHelpers::GetAttributeTypeFromMetadataType(EPCGMetadataTypes MetadataType)
```

AST · строки 36–69

```
38 Выбор ветви — switch (MetadataType)
40   Ветка EPCGMetadataTypes::Boolean
41     Возвращает EPCGKernelAttributeType::Bool
42   Ветка EPCGMetadataTypes::Float
43   Ветка EPCGMetadataTypes::Double
44     Возвращает EPCGKernelAttributeType::Float
45   Ветка EPCGMetadataTypes::Integer32
46   Ветка EPCGMetadataTypes::Integer64
47     Возвращает EPCGKernelAttributeType::Int
48   Ветка EPCGMetadataTypes::Vector2
49     Возвращает EPCGKernelAttributeType::Float2
50   Ветка EPCGMetadataTypes::Vector
51     Возвращает EPCGKernelAttributeType::Float3
52   Ветка EPCGMetadataTypes::Rotator
53     Возвращает EPCGKernelAttributeType::Rotator
54   Ветка EPCGMetadataTypes::Vector4
55     Возвращает EPCGKernelAttributeType::Float4
56   Ветка EPCGMetadataTypes::Quaternion
57     Возвращает EPCGKernelAttributeType::Quat
58   Ветка EPCGMetadataTypes::Transform
59     Возвращает EPCGKernelAttributeType::Transform
60   Ветка EPCGMetadataTypes::SoftObjectPath
61   Ветка EPCGMetadataTypes::SoftClassPath
62   Ветка EPCGMetadataTypes::String
63     Возвращает EPCGKernelAttributeType::StringKey
64   Ветка EPCGMetadataTypes::Name
65     Возвращает EPCGKernelAttributeType::Name
66   Ветка default
67     Возвращает EPCGKernelAttributeType::Invalid
```

<a id="sym-563965"></a>

## PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 71 · function

```
int PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes(EPCGKernelAttributeType Type)
```

AST · строки 71–95

```
73 Выбор ветви — switch (Type)
75   Ветка EPCGKernelAttributeType::Bool
76   Ветка EPCGKernelAttributeType::Int
77   Ветка EPCGKernelAttributeType::Float
78   Ветка EPCGKernelAttributeType::StringKey
79   Ветка EPCGKernelAttributeType::Name
80     Возвращает 4
81   Ветка EPCGKernelAttributeType::Float2
82     Возвращает 8
83   Ветка EPCGKernelAttributeType::Float3
84   Ветка EPCGKernelAttributeType::Rotator
85     Возвращает 12
86   Ветка EPCGKernelAttributeType::Float4
87   Ветка EPCGKernelAttributeType::Quat
88     Возвращает 16
89   Ветка EPCGKernelAttributeType::Transform
90     Возвращает 64
91   Ветка default
92     Вызывает checkNoEntry()
93     Возвращает 0
```

<a id="sym-563966"></a>

## FPCGKernelAttributeKey::FPCGKernelAttributeKey

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 98 · function

```
FPCGKernelAttributeKey::FPCGKernelAttributeKey(const FPCGAttributePropertySelector & InSelector,EPCGKernelAttributeType InType)
```

AST · строки 98–102

```
99 Инициализирует — : Type(InType)
101 Вызывает SetSelector(InSelector)
```

<a id="sym-563967"></a>

## FPCGKernelAttributeKey::SetSelector

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 104 · function

```
void FPCGKernelAttributeKey::SetSelector(const FPCGAttributePropertySelector & InSelector)
```

AST · строки 104–108

```
106 Вызывает Name.ImportFromOtherSelector(InSelector)
107 Вызывает UpdateIdentifierFromSelector()
```

<a id="sym-563968"></a>

## FPCGKernelAttributeKey::UpdateIdentifierFromSelector

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 110 · function

```
bool FPCGKernelAttributeKey::UpdateIdentifierFromSelector()
```

AST · строки 110–138

```
114 Если (Name.GetSelection() != EPCGAttributePropertySelection::Attribute)
116   Вызывает UE_LOGF(LogPCG, Error, "While updating FPCGKernelAttributeKey with %ls, the selector was not targeting an attribute. Discarded.", *Name.ToString())
117   Записывает в Identifier.MetadataDomain значение PCGMetadataDomainID::Invalid
118   Возвращает true
121 Объявляет — const FName DomainName = Name.GetDomainName();
122 Если (DomainName != NAME_None)
125   Вызывает UE_LOGF(LogPCG, Error, "While updating FPCGKernelAttributeKey with %ls, the selector was targeting a domain which is unsupported at the moment. Discarded.", *Name.ToString())
126   Записывает в Identifier.MetadataDomain значение PCGMetadataDomainID::Invalid
127   Возвращает true
130 Объявляет — FPCGAttributeIdentifier NewIdentifier{Name.GetAttributeName(), DomainName == PCGDataConstants::DataDomainName ? PCGMetadataDomainID::Data : PCGMetadataDomainID::Default};
131 Объявляет — bool bHasChanged = NewIdentifier != Identifier;
132 Если (bHasChanged)
134   Записывает в Identifier значение std::move(NewIdentifier)
137 Возвращает bHasChanged
```

<a id="sym-563969"></a>

## FPCGKernelAttributeKey::IsValid

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 140 · function

```
bool FPCGKernelAttributeKey::IsValid() const
```

Возвращает результат Identifier.MetadataDomain.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает Identifier.MetadataDomain.IsValid()
```

<a id="sym-563970"></a>

## FPCGKernelAttributeKey::operator ==

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 145 · function

```
bool FPCGKernelAttributeKey::operator ==(const FPCGKernelAttributeKey & Other) const
```

AST · строки 145–148

```
147 Возвращает Type == Other.Type && Identifier == Other.Identifier
```

<a id="sym-563971"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 150 · function

```
uint32 GetTypeHash(const FPCGKernelAttributeKey & In)
```

AST · строки 150–153

```
152 Возвращает HashCombine(GetTypeHash(In.Type), GetTypeHash(In.Identifier))
```

<a id="sym-563972"></a>

## FPCGKernelAttributeTable::GetAttributeId

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 155 · function

```
int32 FPCGKernelAttributeTable::GetAttributeId(const FPCGKernelAttributeKey & InAttribute) const
```

AST · строки 155–168

```
157 Объявляет — const int TableIndex = AttributeTable.IndexOfByKey(InAttribute);
158 Если (TableIndex >= 0)
160   Возвращает PCGComputeHelpers::GetAttributeIdFromMetadataAttributeIndex(TableIndex)
162 Иначе
166   Возвращает INDEX_NONE
```

<a id="sym-563973"></a>

## FPCGKernelAttributeTable::GetAttributeId

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 170 · function

```
int32 FPCGKernelAttributeTable::GetAttributeId(FPCGAttributeIdentifier InIdentifier,EPCGKernelAttributeType InType) const
```

AST · строки 170–173

```
172 Возвращает GetAttributeId(FPCGKernelAttributeKey(InIdentifier, InType))
```

<a id="sym-563974"></a>

## FPCGKernelAttributeTable::AddAttribute

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 175 · function

```
int32 FPCGKernelAttributeTable::AddAttribute(const FPCGKernelAttributeKey & Key)
```

AST · строки 175–186

```
177 Объявляет — int32 Index = AttributeTable.Find(Key);
179 Если (Index == INDEX_NONE && AttributeTable.Num() < PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
181   Записывает в Index значение AttributeTable.Num()
182   Вызывает AttributeTable.Add(Key)
185 Возвращает Index
```

<a id="sym-563975"></a>

## FPCGKernelAttributeTable::AddAttribute

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 188 · function

```
int32 FPCGKernelAttributeTable::AddAttribute(FPCGAttributeIdentifier InIdentifier,EPCGKernelAttributeType InType)
```

AST · строки 188–191

```
190 Возвращает AddAttribute(FPCGKernelAttributeKey(InIdentifier, InType))
```

<a id="sym-563976"></a>

## FPCGKernelAttributeTable::AddAttributeAssumeUnique

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 193 · function

```
int32 FPCGKernelAttributeTable::AddAttributeAssumeUnique(const FPCGKernelAttributeKey & Key)
```

AST · строки 193–203

```
195 Если (AttributeTable.Num() < PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
197   Возвращает AttributeTable.Add(Key)
199 Иначе
201   Возвращает INDEX_NONE
```

<a id="sym-563977"></a>

## FPCGKernelAttributeTable::GetAttributeKeyToIndex

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 205 · function

```
FPCGKernelAttributeTable::FAttributeKeyToIndexMap FPCGKernelAttributeTable::GetAttributeKeyToIndex() const
```

AST · строки 205–216

```
207 Объявляет — FAttributeKeyToIndexMap AttributeToIndex;
208 Вызывает AttributeToIndex.Reserve(AttributeTable.Num())
210 Цикл — for (int Index = 0; Index < AttributeTable.Num(); ++Index)
212   Вызывает AttributeToIndex.Add(AttributeTable[Index], Index)
215 Возвращает AttributeToIndex
```

<a id="sym-563978"></a>

## FPCGKernelAttributeTable::DebugLog

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 219 · function

```
void FPCGKernelAttributeTable::DebugLog() const
```

AST · строки 219–230

```
221 Объявляет — const UEnum* PCGKernelAttributeTypeEnum = StaticEnum<EPCGKernelAttributeType>();
223 Перебор — for (const FPCGKernelAttributeKey& Attribute : AttributeTable)
225   Вызывает UE_LOGF(LogPCG, Display, "\tName: %ls\t\tID: %d\t\tType: %ls", *Attribute.GetIdentifier().ToString(), GetAttributeId(Attribute), *PCGKernelAttributeTypeEnum->GetDisplayNameTextByValue(static_cast<int64>(Attribute.GetType())).ToString())
```

<a id="sym-563979"></a>

## FPCGKernelAttributeDesc::SetAttributeId

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 233 · function

```
void FPCGKernelAttributeDesc::SetAttributeId(int32 InAttributeId)
```

Выполняет присваивание AttributeId из InAttributeId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в AttributeId значение InAttributeId
```

<a id="sym-563980"></a>

## FPCGKernelAttributeDesc::AddUniqueStringKeys

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 238 · function

```
void FPCGKernelAttributeDesc::AddUniqueStringKeys(const TArray<int32> & InOtherStringKeys)
```

AST · строки 238–244

```
240 Перебор — for (int32 OtherStringKey : InOtherStringKeys)
242   Вызывает UniqueStringKeys.AddUnique(OtherStringKey)
```

<a id="sym-563981"></a>

## FPCGKernelAttributeDesc::SetStringKeys

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 246 · function

```
void FPCGKernelAttributeDesc::SetStringKeys(const TConstArrayView<int32> & InStringKeys)
```

Выполняет присваивание UniqueStringKeys из InStringKeys. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в UniqueStringKeys значение InStringKeys
```

<a id="sym-563982"></a>

## FPCGKernelAttributeDesc::operator ==

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 251 · function

```
bool FPCGKernelAttributeDesc::operator ==(const FPCGKernelAttributeDesc & Other) const
```

AST · строки 251–254

```
253 Возвращает AttributeId == Other.AttributeId && AttributeKey == Other.AttributeKey
```

<a id="sym-563983"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 256 · function

```
FPCGDataDesc::FPCGDataDesc(FPCGDataTypeIdentifier InType,int32 InElementCount)
```

AST · строки 256–259

```
257 Инициализирует — : FPCGDataDesc(InType, FIntVector4(InElementCount, 0, 0, 0))
258 Пустое тело функции.
```

<a id="sym-563984"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 261 · function

```
FPCGDataDesc::FPCGDataDesc(FPCGDataTypeIdentifier InType,FIntPoint InElementCount)
```

AST · строки 261–264

```
262 Инициализирует — : FPCGDataDesc(InType, FIntVector4(InElementCount.X, InElementCount.Y, 0, 0))
263 Пустое тело функции.
```

<a id="sym-563985"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 266 · function

```
FPCGDataDesc::FPCGDataDesc(FPCGDataTypeIdentifier InType,FIntVector3 InElementCount)
```

AST · строки 266–269

```
267 Инициализирует — : FPCGDataDesc(InType, FIntVector4(InElementCount.X, InElementCount.Y, InElementCount.Z, 0))
268 Пустое тело функции.
```

<a id="sym-563986"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 271 · function

```
FPCGDataDesc::FPCGDataDesc(FPCGDataTypeIdentifier InType,FIntVector4 InElementCount)
```

AST · строки 271–278

```
272 Инициализирует — : Type(InType) , ElementCount(InElementCount)
275 Записывает в ElementDimension значение PCGComputeHelpers::GetElementDimension(InType)
277 Вызывает InitializeAttributeDescs(/*InData=*/nullptr, /*InBinding*/nullptr)
```

<a id="sym-563987"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 280 · function

```
FPCGDataDesc::FPCGDataDesc(const FPCGTaggedData & InTaggedData,const UPCGDataBinding * InBinding)
```

AST · строки 280–309

```
282 Вызывает check(InTaggedData.Data)
284 Записывает в Type значение InTaggedData.Data->GetDataTypeId()
285 Записывает в ElementCount значение PCGComputeHelpers::GetElementCount(InTaggedData.Data)
286 Записывает в ElementDimension значение PCGComputeHelpers::GetElementDimension(InTaggedData.Data)
289 Если (const UPCGTexture2DBaseData* TextureData = Cast<UPCGTexture2DBaseData>(InTaggedData.Data))
291   Вызывает SetTextureArraySize(TextureData->GetArraySize())
292   Вызывает SetRenderTargetFormat(PCGComputeHelpers::GetPCGRenderTargetFormatFromPixelFormat(TextureData->GetFormat()))
293   Вызывает SetTextureFilter(TextureData->GetFilter())
294   Вызывает SetTextureTransform(TextureData->GetTransform())
297 Вызывает TagStringKeys.Reserve(InTaggedData.Tags.Num())
299 Перебор — for (const FString& Tag : InTaggedData.Tags)
301   Объявляет — const int Index = InBinding->GetStringTable().IndexOfByKey(Tag);
302   Если (Index != INDEX_NONE)
304     Вызывает TagStringKeys.Add(Index)
308 Вызывает InitializeAttributeDescs(InTaggedData.Data, InBinding)
```

<a id="sym-563988"></a>

## FPCGDataDesc::DeallocateProperties

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 311 · function

```
void FPCGDataDesc::DeallocateProperties(EPCGPointNativeProperties InProperties)
```

AST · строки 311–315

```
314 Обновляет AllocatedPointProperties операцией &= с ~(InProperties & ~EPCGPointNativeProperties::Density)
```

<a id="sym-563989"></a>

## FPCGDataDesc::HasElementsMetadataDomainAttributes

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 317 · function

```
bool FPCGDataDesc::HasElementsMetadataDomainAttributes() const
```

AST · строки 317–323

```
319 Возвращает AttributeDescs.ContainsByPredicate([](const FPCGKernelAttributeDesc& AttributeDesc) { return AttributeDesc.GetAttributeId() >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS && AttributeDesc.GetAttributeKey().GetIdentifier().MetadataDomain != PCGMetadataDomainID::Data; })
```

<a id="sym-563990"></a>

## FPCGDataDesc::HasElementsMetadataDomainAttributes::__anon643cda670102

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 320 · function

```
FPCGDataDesc::HasElementsMetadataDomainAttributes::__anon643cda670102(const FPCGKernelAttributeDesc& AttributeDesc)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — []
321 Возвращает AttributeDesc.GetAttributeId() >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS && AttributeDesc.GetAttributeKey().GetIdentifier().MetadataDomain != PCGMetadataDomainID::Data
```

<a id="sym-563991"></a>

## FPCGDataDesc::ContainsAttribute

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 325 · function

```
bool FPCGDataDesc::ContainsAttribute(FPCGAttributeIdentifier InAttributeIdentifier) const
```

AST · строки 325–331

```
327 Возвращает AttributeDescs.ContainsByPredicate([InAttributeIdentifier](const FPCGKernelAttributeDesc& AttributeDesc) { return AttributeDesc.GetAttributeKey().GetIdentifier() == InAttributeIdentifier; })
```

<a id="sym-563992"></a>

## FPCGDataDesc::ContainsAttribute::__anon643cda670202

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 328 · function

```
FPCGDataDesc::ContainsAttribute::__anon643cda670202(const FPCGKernelAttributeDesc& AttributeDesc)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [InAttributeIdentifier]
329 Возвращает AttributeDesc.GetAttributeKey().GetIdentifier() == InAttributeIdentifier
```

<a id="sym-563993"></a>

## FPCGDataDesc::ContainsAttribute

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 333 · function

```
bool FPCGDataDesc::ContainsAttribute(FPCGAttributeIdentifier InAttributeIdentifier,EPCGKernelAttributeType InAttributeType) const
```

AST · строки 333–339

```
335 Возвращает AttributeDescs.ContainsByPredicate([InAttributeKey = FPCGKernelAttributeKey(InAttributeIdentifier, InAttributeType)](const FPCGKernelAttributeDesc& AttributeDesc) { return AttributeDesc.GetAttributeKey() == InAttributeKey; })
```

<a id="sym-563994"></a>

## FPCGDataDesc::ContainsAttribute::__anon643cda670302

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 336 · function

```
FPCGDataDesc::ContainsAttribute::__anon643cda670302(const FPCGKernelAttributeDesc& AttributeDesc)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [InAttributeKey = FPCGKernelAttributeKey(InAttributeIdentifier, InAttributeType)]
337 Возвращает AttributeDesc.GetAttributeKey() == InAttributeKey
```

<a id="sym-563995"></a>

## FPCGDataDesc::AddAttribute

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 341 · function

```
void FPCGDataDesc::AddAttribute(FPCGKernelAttributeKey InAttribute,const UPCGDataBinding * InBinding,const TArray<int32> * InOptionalUniqueStringKeys)
```

AST · строки 341–366

```
343 Вызывает check(InBinding)
345 Объявляет — const int32 AttributeId = InBinding->GetAttributeId(InAttribute);
347 Если (AttributeId == INDEX_NONE)
349   Завершает вызов без значения
355 Цикл — for (int AttributeIndex = AttributeDescs.Num() - 1; AttributeIndex >= 0; --AttributeIndex)
357   Объявляет — FPCGKernelAttributeDesc& ExistingAttributeDesc = AttributeDescs[AttributeIndex];
359   Если (ExistingAttributeDesc.GetAttributeKey().GetIdentifier() == InAttribute.GetIdentifier())
361     Вызывает AttributeDescs.RemoveAtSwap(AttributeIndex)
365 Вызывает AttributeDescs.Emplace(AttributeId, InAttribute.GetType(), InAttribute.GetIdentifier(), InOptionalUniqueStringKeys)
```

<a id="sym-563996"></a>

## FPCGDataDesc::GetElementCountForAttribute

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 368 · function

```
FIntVector4 FPCGDataDesc::GetElementCountForAttribute(const FPCGKernelAttributeDesc & AttributeDesc) const
```

AST · строки 368–380

```
372 Если (!IsAttributeAllocated(AttributeDesc) || AttributeDesc.GetAttributeKey().GetIdentifier().MetadataDomain == PCGMetadataDomainID::Data)
374   Возвращает FIntVector4(1, 0, 0, 0)
376 Иначе
378   Возвращает ElementCount
```

<a id="sym-563997"></a>

## FPCGDataDesc::ComputeTotalElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 382 · function

```
int32 FPCGDataDesc::ComputeTotalElementCount() const
```

AST · строки 382–396

```
384 Выбор ветви — switch (ElementDimension)
386   Ветка default
387   Ветка EPCGElementDimension::One
388     Возвращает ElementCount.X
389   Ветка EPCGElementDimension::Two
390     Возвращает ElementCount.X * ElementCount.Y
391   Ветка EPCGElementDimension::Three
392     Возвращает ElementCount.X * ElementCount.Y * ElementCount.Z
393   Ветка EPCGElementDimension::Four
394     Возвращает ElementCount.X * ElementCount.Y * ElementCount.Z * ElementCount.W
```

<a id="sym-563998"></a>

## FPCGDataDesc::AddElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 398 · function

```
void FPCGDataDesc::AddElementCount(int32 InElementCountToAdd)
```

AST · строки 398–402

```
400 Вызывает ensure(ElementDimension == EPCGElementDimension::One)
401 Обновляет ElementCount.X операцией += с InElementCountToAdd
```

<a id="sym-563999"></a>

## FPCGDataDesc::AddElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 404 · function

```
void FPCGDataDesc::AddElementCount(FIntPoint InElementCountToAdd)
```

AST · строки 404–409

```
406 Вызывает ensure(ElementDimension == EPCGElementDimension::Two)
407 Обновляет ElementCount.X операцией += с InElementCountToAdd.X
408 Обновляет ElementCount.Y операцией += с InElementCountToAdd.Y
```

<a id="sym-564000"></a>

## FPCGDataDesc::AddElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 411 · function

```
void FPCGDataDesc::AddElementCount(FIntVector3 InElementCountToAdd)
```

AST · строки 411–417

```
413 Вызывает ensure(ElementDimension == EPCGElementDimension::Three)
414 Обновляет ElementCount.X операцией += с InElementCountToAdd.X
415 Обновляет ElementCount.Y операцией += с InElementCountToAdd.Y
416 Обновляет ElementCount.Z операцией += с InElementCountToAdd.Z
```

